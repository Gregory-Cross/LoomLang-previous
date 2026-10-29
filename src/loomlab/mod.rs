//! Feature-gated research infrastructure for grounded representation studies.
//!
//! Rust types make this implementation safe. Loom-facing compatibility is
//! expressed through value spaces, structures, morphism signatures, evidence,
//! semantic schemas, and representation identities--never through a Loom
//! semantic primitive named `Type`.

pub mod error;
pub mod experiment;
pub mod fingerprint;
pub mod ids;
pub mod metrics;
pub mod representation;
pub mod sre_model;
pub mod tsp;

#[cfg(feature = "loomlab-atomic-metric-pilot")]
pub mod atomic_metric;

pub mod sre_study;

pub mod sre_search_work;

pub mod sre_study_identity;

pub mod sre_constrained_fit;

pub mod sre_search;

pub mod sre_study_checks;
