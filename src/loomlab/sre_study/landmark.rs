//! PROPOSED: R12 LANDMARK4 from every other vertex of original C.
//! These are input-profile features; no metric or strict separation is claimed.
use super::proxy::{ViewFailure, ViewProvenance, ViewStatus, edge_index, space, start};
use super::raw::{Error, Rational, RawContext};
use super::registry::{COLUMNS, Column};

pub const ALGORITHM: &str = "all-other-vertices-absolute-original-cost-differences";
pub const VERSION: &str = "sre-study-landmark4-r12-v1";
pub const COLUMNS_LANDMARK: [Column; 4] = [COLUMNS[47], COLUMNS[48], COLUMNS[49], COLUMNS[50]];
const PARAMETERS: &str = "all n-2 anchors w!=u,v in ascending vertex ID; abs(original Cuw-Cvw); mean, exact even median, max, max-min; each divided by original unordered median s; no sampled or generator coordinates";
const RELATIONSHIP: &str = "Exact reductions of input-derived absolute cost-profile differences. These features are generally an approximate representation of C, may fail pair separation, and have no claimed metric reconstruction, tour-order equivalence, label or pruning authority. Original C remains the objective.";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnchorDifference {
    pub vertex: usize,
    pub absolute_difference: u64,
}

/// Checked exact reduction shared by the production build and finite overflow control.
pub(crate) fn reduce_anchors(
    values: &mut [u64],
    scale: Rational,
    comparisons: &mut u64,
) -> Result<[Rational; 4], Error> {
    if values.is_empty() {
        return Err(Error::Arithmetic);
    }
    let mut sum = 0_u64;
    for &x in values.iter() {
        sum = sum.checked_add(x).ok_or(Error::Arithmetic)?;
    }
    for i in 1..values.len() {
        let mut j = i;
        while j > 0 {
            *comparisons = comparisons.checked_add(1).ok_or(Error::Arithmetic)?;
            if values[j - 1] <= values[j] {
                break;
            }
            values.swap(j - 1, j);
            j -= 1;
        }
    }
    let n = values.len();
    let median = if n % 2 == 0 {
        Rational::new(
            i128::from(
                values[n / 2 - 1]
                    .checked_add(values[n / 2])
                    .ok_or(Error::Arithmetic)?,
            ),
            2,
        )?
    } else {
        Rational::integer(values[n / 2])
    };
    Ok([
        Rational::new(i128::from(sum), n as i128)?.div(scale)?,
        median.div(scale)?,
        Rational::integer(values[n - 1]).div(scale)?,
        Rational::integer(values[n - 1] - values[0]).div(scale)?,
    ])
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Landmark4 {
    endpoints: [usize; 2],
    values: [Rational; 4],
    anchors: [AnchorDifference; 18],
    anchor_count: usize,
}
impl Landmark4 {
    pub fn endpoints(&self) -> [usize; 2] {
        self.endpoints
    }
    pub fn exact(&self) -> &[Rational; 4] {
        &self.values
    }
    pub fn anchors(&self) -> &[AnchorDifference] {
        &self.anchors[..self.anchor_count]
    }
    pub fn columns(&self) -> &'static [Column; 4] {
        &COLUMNS_LANDMARK
    }
    pub fn observations(&self) -> Result<[f64; 4], Error> {
        let mut values = [0.0; 4];
        for (i, value) in self.values.iter().enumerate() {
            values[i] = value.finite()?;
        }
        Ok(values)
    }
}

/// Only complete groups are published; anchors and exact values stay immutable.
#[derive(Debug)]
pub struct LandmarkView {
    n: usize,
    rows: Vec<Landmark4>,
    provenance: ViewProvenance,
}
impl LandmarkView {
    pub fn build(raw: &RawContext) -> Result<Self, ViewFailure> {
        let (started, mut receipt) = start(raw, ALGORITHM, VERSION, PARAMETERS, RELATIONSHIP)?;
        let work = (|| -> Result<_, Error> {
            let n = raw.costs().n();
            let mut rows = space(n * (n - 1) / 2)?;
            for u in 0..n {
                for v in u + 1..n {
                    let mut anchors = [AnchorDifference::default(); 18];
                    let mut values = [0_u64; 18];
                    let mut at = 0;
                    for w in 0..n {
                        if w == u || w == v {
                            continue;
                        }
                        let difference = raw.costs().cost(u, w)?.abs_diff(raw.costs().cost(v, w)?);
                        anchors[at] = AnchorDifference {
                            vertex: w,
                            absolute_difference: difference,
                        };
                        values[at] = difference;
                        at += 1;
                        receipt.counts.edge_anchor_visits = receipt
                            .counts
                            .edge_anchor_visits
                            .checked_add(1)
                            .ok_or(Error::Arithmetic)?;
                    }
                    let exact = reduce_anchors(
                        &mut values[..at],
                        raw.scale(),
                        &mut receipt.counts.anchor_sort_comparisons,
                    )?;
                    rows.push(Landmark4 {
                        endpoints: [u, v],
                        values: exact,
                        anchors,
                        anchor_count: at,
                    });
                }
            }
            Ok(rows)
        })();
        match work {
            Ok(rows) => {
                receipt.counts.emitted_edges = rows.len();
                receipt.counts.emitted_values = rows.len() * 4;
                receipt.status = ViewStatus::Complete;
                receipt.elapsed = started.elapsed();
                Ok(Self {
                    n: raw.costs().n(),
                    rows,
                    provenance: receipt,
                })
            }
            Err(cause) => {
                receipt.elapsed = started.elapsed();
                Err(ViewFailure {
                    cause,
                    provenance: receipt,
                })
            }
        }
    }
    pub fn edge(&self, u: usize, v: usize) -> Result<&Landmark4, Error> {
        Ok(&self.rows[edge_index(self.n, u, v)?])
    }
    pub fn rows(&self) -> &[Landmark4] {
        &self.rows
    }
    pub fn provenance(&self) -> &ViewProvenance {
        &self.provenance
    }
}
