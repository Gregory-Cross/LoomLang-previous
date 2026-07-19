// src/egraph/mod.rs

pub mod language;
pub mod optimizer;

#[cfg(feature = "categorical-egraph-pilot")]
pub mod typed_pilot;
