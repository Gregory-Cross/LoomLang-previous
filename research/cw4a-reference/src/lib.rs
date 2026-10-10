//! Bounded, proposal-only reference preparation for CW4A / W2-08.
//!
//! No independent verifier, receipt issuer, accepted reference mode, Loom ticket,
//! source authority or campaign launcher is provided by this crate.
#![forbid(unsafe_code)]

mod budget;
mod experiment;
mod kernel;
mod model;

pub use budget::{Counters, Failure, KernelBudget, Meter, Stage};
pub use experiment::{
    Acquisition, Arm, CheckedResult, DraftReport, Holds, MatchedPlan, Policy, TrialPhase,
    TrialProposal, prepare_arm,
};
pub use kernel::{BoundProposal, Edge, TourProposal, produce_bound, produce_tour};
pub use model::{
    Cut, Instance, NumericProfile, PreparedInequality, Rational, SuppliedInequality,
    prepare_inequality,
};
