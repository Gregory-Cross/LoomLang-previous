//! Independent CW4B mathematical checks, not an authenticated Loom receiver.
//!
//! The typed mathematical API operates on caller-owned explicit test inputs.
//! Success means mathematical support, never a wire VERIFIED receipt. Canonical encoders,
//! protected transport, tools/profiles and publication remain unbound, so the
//! wire entry refuses without decoding, allocation or claiming a fact.
#![forbid(unsafe_code)]

pub mod association;
pub mod atom;
pub mod codec;
pub mod meter;
pub mod model;
pub mod one_tree;
pub mod tour;

use meter::Meter;
use model::{Check, Claim, Failure, Inconclusive, MathematicalValue, Matrix, Scope};

/// Scope validation precedes proof-profile work. No receiver is called.
pub fn check_mathematics(
    matrix: &Matrix,
    scope: Scope,
    claim: &Claim,
    meter: &mut Meter,
) -> Check<MathematicalValue> {
    meter.scoped(|meter| {
        meter.step("scope")?;
        if scope != Scope::GlobalOriginal {
            return Err(Failure::reject(model::Rejected::ScopeMismatch));
        }
        match claim {
            Claim::Tour(certificate) => {
                tour::check(matrix, certificate, meter).map(MathematicalValue::TourUpper)
            }
            Claim::Atom(certificate) => {
                atom::check(matrix, certificate, meter).map(MathematicalValue::AtomInequality)
            }
            Claim::OneTree(certificate) => {
                one_tree::check(matrix, certificate, meter).map(MathematicalValue::RootOneTreeLower)
            }
        }
    })
}

/// No concrete canonical wire/profile was selected by B140. Fail closed.
/// Even valid-looking bytes cannot obtain a verified answer via this entry.
pub fn verify_wire(_untrusted_bytes: &[u8]) -> Check<MathematicalValue> {
    Err(Failure::inconclusive(Inconclusive::HeldEncoding))
}
