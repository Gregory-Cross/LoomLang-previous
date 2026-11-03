//! Lean import tooling.
//!
//! - [`ndjson`]: lossless decoder and encoder for the lean4export NDJSON format 3.1.0 (G2).
//! - [`normalized`]: the `LeanNormalizedDeclarationV1` view of a decoded export (G2).
//! - [`g3`]: the metered G3 entrance and source census for MG-COMP-1 literal extraction (G3 R1).
//! - [`structure_gen`]: the earlier placeholder generated-structure types, unchanged.

pub mod g3;
pub mod json;
pub mod m1;
pub mod m2;
pub mod m2b;
pub mod m2c;
pub mod m3;
pub mod m4;
pub mod m5;
// The original scoped M1 dead-code allowance is retained; M2 exports only typed trusted entries.
#[allow(dead_code)]
pub mod native_foreign;

pub mod ndjson;
pub mod normalized;
pub mod pa;

pub mod structure_gen {
    pub struct LoomField {
        pub ty: String,
    }
    pub struct LoomOperation {}
    pub struct LoomLaw {}
}

pub mod m6;

/// PROPOSED: bounded, quarantined Bool core-instance receiver; no ordinary admission.
pub mod two_model;
