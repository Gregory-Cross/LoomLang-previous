//! No canonical byte format/hash profile is adopted by CW4B R2/B140.
//! Reject operational use rather than inventing JSON/bincode/SHA choices.
use crate::association::LogicalBinding;
use crate::model::{Check, Failure, Inconclusive};

pub fn decode(_untrusted_bytes: &[u8]) -> Check<LogicalBinding> {
    Err(Failure::inconclusive(Inconclusive::HeldEncoding))
}
pub fn encode(_logical: &LogicalBinding) -> Check<Vec<u8>> {
    Err(Failure::inconclusive(Inconclusive::HeldEncoding))
}
pub fn verify_core_image_envelope(_logical: &LogicalBinding) -> Check<()> {
    Err(Failure::inconclusive(Inconclusive::HeldEncoding))
}
