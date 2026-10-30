//! PROPOSED: Preregistered study primitives. This module supplies no study/readiness authorization.
pub mod raw;
pub mod registry;

#[cfg(test)]
#[path = "tests/raw.rs"]
mod tests;

pub mod reached;

pub mod landmark;
pub mod proxy;

#[cfg(test)]
#[path = "tests/views.rs"]
mod views;

pub mod tree;

#[cfg(test)]
#[path = "tests/tree.rs"]
mod tree_tests;

pub mod features;

pub mod deploy;

pub mod variants;

#[cfg(test)]
#[path = "tests/variants.rs"]
mod variants_tests;

pub mod cv;

pub mod deployment;
pub mod prediction;

#[cfg(test)]
#[path = "tests/integration.rs"]
mod integration_tests;
