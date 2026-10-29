use super::{ModelError, finite, valid_identity, valid_name};
use std::collections::{BTreeMap, BTreeSet};

/// SOURCE: `Some` is optional support, not a negative or an optimum frequency.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeLabel {
    All,
    Some,
    No,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    AnyOptimalTour,
    EveryOptimalTour,
}

impl Target {
    pub fn response(self, label: EdgeLabel) -> Option<f64> {
        match label {
            EdgeLabel::Unknown => None,
            EdgeLabel::All => Some(1.0),
            EdgeLabel::No => Some(0.0),
            EdgeLabel::Some => Some(if self == Self::AnyOptimalTour {
                1.0
            } else {
                0.0
            }),
        }
    }
}

/// PROPOSED: Sibling variants share `base_instance`; `instance` identifies the
/// actual graph. Directed arcs retain orientation. For undirected data, the
/// producer uses its frozen canonical endpoint order. Self-edges are refused.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EdgeRow {
    pub base_instance: String,
    pub instance: String,
    pub from: u32,
    pub to: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Dataset {
    pub(crate) columns: Vec<String>,
    pub(crate) rows: Vec<EdgeRow>,
    pub(crate) values: Vec<f64>,
    pub(crate) labels: Vec<EdgeLabel>,
}

impl Dataset {
    /// PROPOSED: Dense row-major matrix. Missing optional features must have an
    /// explicit finite encoding and status columns chosen by the producer.
    pub fn new(
        columns: Vec<String>,
        rows: Vec<EdgeRow>,
        values: Vec<f64>,
        labels: Vec<EdgeLabel>,
    ) -> Result<Self, ModelError> {
        validate_columns(&columns)?;
        if rows.len().checked_mul(columns.len()) != Some(values.len()) || labels.len() != rows.len()
        {
            return Err(ModelError::InvalidData("matrix/label shape".into()));
        }
        let mut edges = BTreeSet::new();
        let mut bases = BTreeMap::new();
        for row in &rows {
            if !valid_identity(&row.base_instance)
                || !valid_identity(&row.instance)
                || row.from == row.to
            {
                return Err(ModelError::InvalidData("edge identity".into()));
            }
            if !edges.insert((&row.instance, row.from, row.to)) {
                return Err(ModelError::InvalidData("duplicate instance edge".into()));
            }
            if let Some(old) = bases.insert(&row.instance, &row.base_instance) {
                if old != &row.base_instance {
                    return Err(ModelError::InvalidData(
                        "instance has multiple bases".into(),
                    ));
                }
            }
        }
        if values.iter().any(|v| !v.is_finite()) {
            return Err(ModelError::InvalidData("nonfinite feature".into()));
        }
        Ok(Self {
            columns,
            rows,
            values,
            labels,
        })
    }

    pub fn columns(&self) -> &[String] {
        &self.columns
    }
    pub fn rows(&self) -> &[EdgeRow] {
        &self.rows
    }
    pub fn labels(&self) -> &[EdgeLabel] {
        &self.labels
    }
    pub fn values(&self) -> &[f64] {
        &self.values
    }
    pub fn row_values(&self, index: usize) -> Option<&[f64]> {
        if index >= self.rows.len() {
            return None;
        }
        let start = index * self.columns.len();
        Some(&self.values[start..start + self.columns.len()])
    }
    pub(crate) fn bases(&self) -> BTreeSet<String> {
        self.rows.iter().map(|r| r.base_instance.clone()).collect()
    }
}

pub(crate) fn validate_columns(columns: &[String]) -> Result<(), ModelError> {
    let mut names = BTreeSet::new();
    if columns.is_empty() || columns.iter().any(|n| !valid_name(n) || !names.insert(n)) {
        return Err(ModelError::InvalidData(
            "empty/invalid/duplicate columns".into(),
        ));
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Interaction {
    pub name: String,
    pub left: String,
    pub right: String,
}

pub(crate) fn resolve_interactions(
    columns: &[String],
    interactions: &[Interaction],
) -> Result<Vec<(usize, usize)>, ModelError> {
    validate_columns(columns)?;
    let mut names: BTreeSet<&str> = columns.iter().map(String::as_str).collect();
    let mut products = BTreeSet::new();
    let mut indices = Vec::with_capacity(interactions.len());
    for term in interactions {
        if !valid_name(&term.name) || !names.insert(&term.name) {
            return Err(ModelError::InvalidConfiguration("interaction name".into()));
        }
        let left = columns.iter().position(|n| n == &term.left);
        let right = columns.iter().position(|n| n == &term.right);
        let (Some(a), Some(b)) = (left, right) else {
            return Err(ModelError::InvalidConfiguration(
                "interaction needs original columns".into(),
            ));
        };
        if !products.insert((a.min(b), a.max(b))) {
            return Err(ModelError::InvalidConfiguration("duplicate product".into()));
        }
        indices.push((a, b));
    }
    Ok(indices)
}

pub(crate) fn expand(raw: &[f64], products: &[(usize, usize)]) -> Result<Vec<f64>, ModelError> {
    let mut values = raw.to_vec();
    for &(a, b) in products {
        values.push(finite(raw[a] * raw[b])?);
    }
    Ok(values)
}

/// PROPOSED: Explicit arbitrary partition names; no train/test ratio, family
/// selection or evaluation convention is imposed. All siblings of a base share
/// one assignment. A plan covers exactly the bases in the supplied dataset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitPlan {
    assignments: BTreeMap<String, String>,
}

impl SplitPlan {
    pub fn new(data: &Dataset, assignments: Vec<(String, String)>) -> Result<Self, ModelError> {
        let mut map = BTreeMap::new();
        for (base, partition) in assignments {
            if !valid_identity(&base)
                || !valid_name(&partition)
                || map.insert(base, partition).is_some()
            {
                return Err(ModelError::InvalidSplit(
                    "invalid/duplicate assignment".into(),
                ));
            }
        }
        let result = Self { assignments: map };
        result.validate(data)?;
        Ok(result)
    }

    /// PROPOSED: Optional deterministic balanced base-count partitioning. Sort
    /// by seeded FNV-1a hash (then base name), assign round-robin. Not stratified;
    /// explicit assignments should be used for preregistered family/size holds.
    pub fn balanced(data: &Dataset, partitions: &[String], seed: u64) -> Result<Self, ModelError> {
        let mut seen = BTreeSet::new();
        if partitions.is_empty() || partitions.iter().any(|p| !valid_name(p) || !seen.insert(p)) {
            return Err(ModelError::InvalidSplit("invalid partition names".into()));
        }
        let hash = |s: &str| {
            s.bytes().fold(0xcbf29ce484222325_u64 ^ seed, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
            })
        };
        let mut bases: Vec<_> = data.bases().into_iter().collect();
        bases.sort_by_key(|b| (hash(b), b.clone()));
        Self::new(
            data,
            bases
                .into_iter()
                .enumerate()
                .map(|(i, b)| (b, partitions[i % partitions.len()].clone()))
                .collect(),
        )
    }

    pub fn assignments(&self) -> &BTreeMap<String, String> {
        &self.assignments
    }

    pub fn row_indices(&self, data: &Dataset, partition: &str) -> Result<Vec<usize>, ModelError> {
        self.validate(data)?;
        if !self.assignments.values().any(|p| p == partition) {
            return Err(ModelError::InvalidSplit("partition absent".into()));
        }
        Ok(data
            .rows
            .iter()
            .enumerate()
            .filter_map(|(i, row)| (self.assignments[&row.base_instance] == partition).then_some(i))
            .collect())
    }

    fn validate(&self, data: &Dataset) -> Result<(), ModelError> {
        if self.assignments.keys().cloned().collect::<BTreeSet<_>>() != data.bases() {
            return Err(ModelError::InvalidSplit(
                "plan must cover exactly these bases".into(),
            ));
        }
        Ok(())
    }
}
