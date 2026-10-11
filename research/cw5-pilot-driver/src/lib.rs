//! Typed, development-only driver. No D5 scoring or Loom receiving.
#![forbid(unsafe_code)]
pub mod bindings;
pub mod cases;
pub mod driver;
pub mod observation;
pub mod profile;

pub use driver::{AttemptReport, BatchReport, RunFailure, run_attempt, run_batch};
pub use observation::{Host, HostSample, NotObserved, StdHost};
pub use profile::{Profile, ProfileFailure, RunKind};

pub mod digest;
pub mod evidence;

#[cfg(test)]
mod tests;

pub mod launch;
pub mod qualification;
pub mod trace;
