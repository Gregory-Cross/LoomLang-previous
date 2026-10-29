//! PROPOSED: R12 exact shortest-path proxy and distinct-triple tour shift.
//! Original C remains the objective; neither view grants pruning authority.
use super::raw::{Error, NUMERIC_VERSION, Rational, RawContext};
use super::registry::{COLUMNS, Column, PROTOCOL_SHA256, SCHEMA_VERSION};
use crate::loomlab::tsp::restricted_mask::{Digest, OriginalCosts, original_costs_digest};
use std::time::{Duration, Instant};

pub const ALGORITHM: &str = "floyd-warshall-and-all-distinct-triples";
pub const VERSION: &str = "sre-study-proxy5-r12-v1";
pub const INPUT_ENCODING: &str = "loomlab-r10-symmetric-costs-v1: n and full row-major u64 LE";
pub const COLUMNS_PROXY: [Column; 5] = [
    COLUMNS[42],
    COLUMNS[43],
    COLUMNS[44],
    COLUMNS[45],
    COLUMNS[46],
];
const PARAMETERS: &str = "original positive symmetric C; all k,i,j Floyd relaxations; K=max(0,max distinct i,j,k Cij-Cik-Ckj); every w!=u,v for signed slack and strict bad fraction; s=original unordered median";
const RELATIONSHIP: &str = "Dsp is the exact positive shortest-path metric closure, generally an approximate reconstruction of C and able to change tour order. C+K off diagonal is metric and adds exactly n*K to every Hamiltonian tour. Original C remains the objective; no pruning authority.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewStatus {
    Complete,
    Failed,
}

/// SOURCE: These are explicitly defined algorithm counters, not a WORK-v2 account.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PrimitiveCounts {
    pub input_cost_words: usize,
    pub closure_relaxations: u64,
    pub closure_updates: u64,
    pub distinct_triples: u64,
    pub edge_anchor_visits: u64,
    pub anchor_sort_comparisons: u64,
    pub emitted_edges: usize,
    pub emitted_values: usize,
}

#[derive(Clone, Debug)]
pub struct ViewProvenance {
    /// None only if the existing canonical identity validator itself refuses.
    pub input_digest: Option<Digest>,
    pub input_encoding: &'static str,
    pub algorithm: &'static str,
    pub version: &'static str,
    pub schema: &'static str,
    pub protocol_sha256: &'static str,
    pub numeric_version: &'static str,
    pub parameters: &'static str,
    pub n: usize,
    pub original_scale: Rational,
    pub counts: PrimitiveCounts,
    pub relationship: &'static str,
    pub status: ViewStatus,
    /// Whole synchronous build, including identity, computation and failed cleanup.
    pub elapsed: Duration,
}

#[derive(Clone, Debug)]
pub struct ViewFailure {
    pub cause: Error,
    pub provenance: ViewProvenance,
}

pub(crate) fn start(
    raw: &RawContext,
    algorithm: &'static str,
    version: &'static str,
    parameters: &'static str,
    relationship: &'static str,
) -> Result<(Instant, ViewProvenance), ViewFailure> {
    let now = Instant::now();
    let mut receipt = ViewProvenance {
        input_digest: None,
        input_encoding: INPUT_ENCODING,
        algorithm,
        version,
        schema: SCHEMA_VERSION,
        protocol_sha256: PROTOCOL_SHA256,
        numeric_version: NUMERIC_VERSION,
        parameters,
        n: raw.costs().n(),
        original_scale: raw.scale(),
        counts: PrimitiveCounts {
            input_cost_words: raw.costs().original().len(),
            ..PrimitiveCounts::default()
        },
        relationship,
        status: ViewStatus::Failed,
        elapsed: Duration::ZERO,
    };
    match original_costs_digest(OriginalCosts {
        n: raw.costs().n(),
        row_major: raw.costs().original(),
    }) {
        Ok(digest) => {
            receipt.input_digest = Some(digest);
            Ok((now, receipt))
        }
        Err(_) => {
            receipt.elapsed = now.elapsed();
            Err(ViewFailure {
                cause: Error::Arithmetic,
                provenance: receipt,
            })
        }
    }
}

pub(crate) fn space<T>(n: usize) -> Result<Vec<T>, Error> {
    let mut out = Vec::new();
    out.try_reserve_exact(n).map_err(|_| Error::Allocation)?;
    Ok(out)
}

pub(crate) fn edge_index(n: usize, u: usize, v: usize) -> Result<usize, Error> {
    if u >= n || v >= n || u == v {
        return Err(Error::Edge);
    }
    let (u, v) = if u < v { (u, v) } else { (v, u) };
    Ok(u * (2 * n - u - 1) / 2 + v - u - 1)
}

pub(crate) fn checked_path_sum(a: u64, b: u64) -> Result<u64, Error> {
    a.checked_add(b).ok_or(Error::Arithmetic)
}

/// Every candidate addition is checked, including candidates that do not improve.
pub(crate) fn closure(
    n: usize,
    costs: &[u64],
    counts: &mut PrimitiveCounts,
) -> Result<Vec<u64>, Error> {
    let cells = n.checked_mul(n).ok_or(Error::Arithmetic)?;
    if costs.len() != cells {
        return Err(Error::Shape);
    }
    let mut distances = space(cells)?;
    distances.extend_from_slice(costs);
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                let candidate = checked_path_sum(distances[i * n + k], distances[k * n + j])?;
                counts.closure_relaxations = counts
                    .closure_relaxations
                    .checked_add(1)
                    .ok_or(Error::Arithmetic)?;
                if candidate < distances[i * n + j] {
                    distances[i * n + j] = candidate;
                    counts.closure_updates = counts
                        .closure_updates
                        .checked_add(1)
                        .ok_or(Error::Arithmetic)?;
                }
            }
        }
    }
    Ok(distances)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Proxy5 {
    endpoints: [usize; 2],
    values: [Rational; 5],
}
impl Proxy5 {
    pub fn endpoints(&self) -> [usize; 2] {
        self.endpoints
    }
    pub fn exact(&self) -> &[Rational; 5] {
        &self.values
    }
    pub fn columns(&self) -> &'static [Column; 5] {
        &COLUMNS_PROXY
    }
    pub fn observations(&self) -> Result<[f64; 5], Error> {
        let mut values = [0.0; 5];
        for (i, value) in self.values.iter().enumerate() {
            values[i] = value.finite()?;
        }
        Ok(values)
    }
}

/// No partial rows escape: build computes every unordered edge before publishing.
#[derive(Debug)]
pub struct ProxyView {
    n: usize,
    distances: Vec<u64>,
    shift: u64,
    rows: Vec<Proxy5>,
    provenance: ViewProvenance,
}
impl ProxyView {
    pub fn build(raw: &RawContext) -> Result<Self, ViewFailure> {
        let (started, mut receipt) = start(raw, ALGORITHM, VERSION, PARAMETERS, RELATIONSHIP)?;
        let work = (|| -> Result<_, Error> {
            let n = raw.costs().n();
            let distances = closure(n, raw.costs().original(), &mut receipt.counts)?;
            let mut shift = 0_u64;
            for i in 0..n {
                for j in 0..n {
                    if i == j {
                        continue;
                    }
                    for k in 0..n {
                        if k == i || k == j {
                            continue;
                        }
                        let via =
                            checked_path_sum(raw.costs().cost(i, k)?, raw.costs().cost(k, j)?)?;
                        let deficit = i128::from(raw.costs().cost(i, j)?) - i128::from(via);
                        if deficit > i128::from(shift) {
                            shift = u64::try_from(deficit).map_err(|_| Error::Arithmetic)?;
                        }
                        receipt.counts.distinct_triples = receipt
                            .counts
                            .distinct_triples
                            .checked_add(1)
                            .ok_or(Error::Arithmetic)?;
                    }
                }
            }
            let mut rows = space(n * (n - 1) / 2)?;
            for u in 0..n {
                for v in u + 1..n {
                    let c = raw.costs().cost(u, v)?;
                    let mut minimum = i128::MAX;
                    let mut bad = 0_u64;
                    for w in 0..n {
                        if w == u || w == v {
                            continue;
                        }
                        let via =
                            checked_path_sum(raw.costs().cost(u, w)?, raw.costs().cost(w, v)?)?;
                        let slack = i128::from(via) - i128::from(c);
                        minimum = minimum.min(slack);
                        if slack < 0 {
                            bad = bad.checked_add(1).ok_or(Error::Arithmetic)?;
                        }
                        receipt.counts.edge_anchor_visits = receipt
                            .counts
                            .edge_anchor_visits
                            .checked_add(1)
                            .ok_or(Error::Arithmetic)?;
                    }
                    let d = distances[u * n + v];
                    let residual = c.checked_sub(d).ok_or(Error::Arithmetic)?;
                    rows.push(Proxy5 {
                        endpoints: [u, v],
                        values: [
                            Rational::integer(residual).div(raw.scale())?,
                            Rational::new(i128::from(d), i128::from(c))?,
                            Rational::integer(shift).div(raw.scale())?,
                            Rational::new(minimum, 1)?.div(raw.scale())?,
                            Rational::new(i128::from(bad), (n - 2) as i128)?,
                        ],
                    });
                }
            }
            Ok((distances, shift, rows))
        })();
        match work {
            Ok((distances, shift, rows)) => {
                receipt.counts.emitted_edges = rows.len();
                receipt.counts.emitted_values = rows.len() * 5;
                receipt.status = ViewStatus::Complete;
                receipt.elapsed = started.elapsed();
                Ok(Self {
                    n: raw.costs().n(),
                    distances,
                    shift,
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
    pub fn edge(&self, u: usize, v: usize) -> Result<&Proxy5, Error> {
        Ok(&self.rows[edge_index(self.n, u, v)?])
    }
    pub fn rows(&self) -> &[Proxy5] {
        &self.rows
    }
    pub fn distance(&self, u: usize, v: usize) -> Result<u64, Error> {
        if u >= self.n || v >= self.n {
            return Err(Error::Edge);
        }
        Ok(self.distances[u * self.n + v])
    }
    pub fn global_shift(&self) -> u64 {
        self.shift
    }
    pub fn provenance(&self) -> &ViewProvenance {
        &self.provenance
    }
}
