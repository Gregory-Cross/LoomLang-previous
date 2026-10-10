//! Exact logical associations, with no invented encoder or trusted context.
//! `compare_logical` proves only equality of the caller's two descriptions.
//! It cannot authenticate them or grant receiver authority. Delivery is held.
use crate::meter::Meter;
use crate::model::{Check, Failure, Inconclusive, Rejected};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum SemanticField {
    Schema,
    Encoding,
    Origin,
    Request,
    Experiment,
    Epoch,
    Task,
    Occurrence,
    Attempt,
    Program,
    Policy,
    StateSchema,
    PendingVersion,
    Recipient,
    Generation,
    Transition,
    Original,
    Domain,
    Cities,
    Matrix,
    Objective,
    Units,
    ClaimKind,
    ClaimScope,
    Certificate,
    Auxiliary,
    BoundState,
    RetainedUpper,
    ConsumerMap,
    Receiver,
    Discovery,
    SupplyLedger,
    CheckerRegistration,
    CheckerConfig,
    ToolProfile,
    Limits,
}
pub const SEMANTIC_FIELDS: [SemanticField; 36] = [
    SemanticField::Schema,
    SemanticField::Encoding,
    SemanticField::Origin,
    SemanticField::Request,
    SemanticField::Experiment,
    SemanticField::Epoch,
    SemanticField::Task,
    SemanticField::Occurrence,
    SemanticField::Attempt,
    SemanticField::Program,
    SemanticField::Policy,
    SemanticField::StateSchema,
    SemanticField::PendingVersion,
    SemanticField::Recipient,
    SemanticField::Generation,
    SemanticField::Transition,
    SemanticField::Original,
    SemanticField::Domain,
    SemanticField::Cities,
    SemanticField::Matrix,
    SemanticField::Objective,
    SemanticField::Units,
    SemanticField::ClaimKind,
    SemanticField::ClaimScope,
    SemanticField::Certificate,
    SemanticField::Auxiliary,
    SemanticField::BoundState,
    SemanticField::RetainedUpper,
    SemanticField::ConsumerMap,
    SemanticField::Receiver,
    SemanticField::Discovery,
    SemanticField::SupplyLedger,
    SemanticField::CheckerRegistration,
    SemanticField::CheckerConfig,
    SemanticField::ToolProfile,
    SemanticField::Limits,
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Presence {
    Absent,
    Bytes(Vec<u8>),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogicalBinding {
    pub fields: Vec<(SemanticField, Presence)>,
    /// Opaque bytes supplied by the caller, NOT verified hash preimages/digests.
    pub core: Vec<u8>,
    pub image: Vec<u8>,
    pub envelope: Vec<u8>,
    pub core_identity: Vec<u8>,
    pub image_identity: Vec<u8>,
    pub envelope_identity: Vec<u8>,
}
fn shape(binding: &LogicalBinding, meter: &mut Meter) -> Check<()> {
    meter.step("logical-binding-shape-header")?;
    if binding.fields.len() != SEMANTIC_FIELDS.len() {
        return Err(Failure::reject(Rejected::Malformed));
    }
    let mut seen = [false; 36];
    for (field, _) in &binding.fields {
        meter.step("logical-binding-field")?;
        let index = *field as usize;
        if seen[index] {
            return Err(Failure::reject(Rejected::Malformed));
        }
        seen[index] = true;
    }
    Ok(())
}
fn same_bytes(a: &[u8], b: &[u8], meter: &mut Meter) -> Check<bool> {
    meter.step("logical-binding-length")?;
    if a.len() != b.len() {
        return Ok(false);
    }
    for (x, y) in a.iter().zip(b) {
        meter.step("logical-binding-byte")?;
        if x != y {
            return Ok(false);
        }
    }
    Ok(true)
}
pub fn compare_logical(
    expected: &LogicalBinding,
    actual: &LogicalBinding,
    meter: &mut Meter,
) -> Check<()> {
    shape(expected, meter)?;
    shape(actual, meter)?;
    for field in SEMANTIC_FIELDS {
        let a = &expected
            .fields
            .iter()
            .find(|(f, _)| *f == field)
            .ok_or_else(|| Failure::reject(Rejected::Malformed))?
            .1;
        let b = &actual
            .fields
            .iter()
            .find(|(f, _)| *f == field)
            .ok_or_else(|| Failure::reject(Rejected::Malformed))?
            .1;
        match (a, b) {
            (Presence::Absent, Presence::Absent) => (),
            (Presence::Bytes(x), Presence::Bytes(y)) if same_bytes(x, y, meter)? => (),
            _ => return Err(Failure::reject(Rejected::SubjectMismatch)),
        }
    }
    for (a, b) in [
        (&expected.core, &actual.core),
        (&expected.image, &actual.image),
        (&expected.envelope, &actual.envelope),
        (&expected.core_identity, &actual.core_identity),
        (&expected.image_identity, &actual.image_identity),
        (&expected.envelope_identity, &actual.envelope_identity),
    ] {
        if !same_bytes(a, b, meter)? {
            return Err(Failure::reject(Rejected::SubjectMismatch));
        }
    }
    Ok(())
}

/// No producer-provided boolean, name or hash can release this missing channel.
pub fn require_trusted_delivery(_self_declared_checker: &[u8]) -> Check<()> {
    Err(Failure::inconclusive(Inconclusive::HeldTrustChannel))
}
pub fn require_tool_profile() -> Check<()> {
    Err(Failure::inconclusive(Inconclusive::HeldToolProfile))
}
pub fn require_operational_reserves() -> Check<()> {
    Err(Failure::inconclusive(Inconclusive::HeldResourceAccount))
}
pub fn require_receiver() -> Check<()> {
    Err(Failure::inconclusive(Inconclusive::HeldReceiver))
}
pub fn require_cache() -> Check<()> {
    Err(Failure::inconclusive(Inconclusive::HeldCache))
}
pub fn require_discovery() -> Check<()> {
    Err(Failure::inconclusive(Inconclusive::HeldDiscovery))
}
pub fn require_exposure_ledger() -> Check<()> {
    Err(Failure::inconclusive(Inconclusive::HeldExposureLedger))
}

pub fn check_response_is_fact(has_directive: bool) -> Check<()> {
    if has_directive {
        Err(Failure::reject(Rejected::Malformed))
    } else {
        Ok(())
    }
}
