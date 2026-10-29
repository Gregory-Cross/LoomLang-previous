//! PROPOSED: Research-only edge guidance, never an exact pruning certificate.
//!
//! Callers supply input-only finite features, explicit label targets, split
//! assignments, interactions and fitting settings. Unknown labels never enter
//! fitting or fitted scales. The feature producer must audit its own dependency
//! closure; column names cannot certify absence of oracle leakage.
//!
//! Products use raw named columns, then each expanded column is standardized
//! independently on known training rows. Products of two original columns
//! (including a square) are allowed; nested and duplicate products are refused.
//! The caller is responsible for the scientific meaning, units and missingness
//! masks of those products. No interactions or evaluation policy are selected
//! automatically. Scores describe the chosen binary support target, not the
//! frequency of an edge among uniformly sampled optimal tours.
//!
//! PROPOSED: `preprocess` is the separately versioned M-R1 bridge. It fits
//! equal-base observed moments, products of standardized observed parents and
//! frozen missingness/drop rules. It passes its final design to the generic
//! fitter without further scaling/products. Generic v0 conventions above stay
//! explicit; their artifacts are not interchangeable with this bridge.

mod data;
mod fit;
pub mod fit_control;
mod model;
pub mod preprocess;

pub use data::{Dataset, EdgeLabel, EdgeRow, Interaction, SplitPlan, Target};
pub use fit::{
    FitConfig, FitReport, FitResult, ObservationWeighting, Scaling, fit, fit_controlled,
};
pub use model::{Coefficient, EdgeScore, ImportLimits, Model};

/// SOURCE: Errors are explicit; invalid/unknown inputs do not become negatives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    InvalidData(String),
    InvalidSplit(String),
    InvalidConfiguration(String),
    InvalidModel(String),
    NumericOverflow,
    FitCancelled,
    FitDeadline,
    NoTrainingRows,
    MissingClass,
}

impl std::fmt::Display for ModelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ModelError {}

pub(crate) fn finite(value: f64) -> Result<f64, ModelError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(ModelError::NumericOverflow)
    }
}

pub(crate) fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 256
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_.:-".contains(&c))
}

/// PROPOSED: Opaque base/instance identity; preserve exact bytes and ASCII order.
/// Feature, partition, protocol and group names keep valid_name semantics.
pub(crate) fn valid_identity(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 256
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_.:-|".contains(&c))
}

pub(crate) fn sigmoid(x: f64) -> f64 {
    if x >= 0.0 {
        1.0 / (1.0 + (-x).exp())
    } else {
        let e = x.exp();
        e / (1.0 + e)
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod preprocess_tests;

#[cfg(test)]
mod g08_06_tests;
