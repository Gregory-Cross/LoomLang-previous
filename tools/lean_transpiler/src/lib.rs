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
// M1 is private until the separately reviewed trusted native entrances are joined in M2.
#[allow(dead_code)]
mod native_foreign;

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
