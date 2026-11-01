//! SOURCE / PROPOSED: raw shared ABI declarations only. No issuer or validator.
use super::SumGroupDescriptor;
use crate::compiler::target_layout::NativeTargetIdentity;

/// A separately versioned custody declaration, distinct from VERSION1 metadata.
/// The version is identity data; this type declares no supported wire version.
/// Presence is not validation, admission, a loan, or a runtime entitlement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbiCustodyProfile {
    pub version: u16,
    /// Full native identity; a layout fingerprint alone is not ABI identity.
    pub target: NativeTargetIdentity,
    pub groups: Vec<AbiCustodyGroup>,
}

/// Complete semantic, layout, role and lane identity stays in descriptor.
/// All backing is owned; no function-local atom, capability or pointer is stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbiCustodyGroup {
    pub descriptor: SumGroupDescriptor,
    pub ownership: AbiCustodyOwnership,
}

/// Unchecked boundary contract. Future validation must check role and issuers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbiCustodyOwnership {
    Consumed,
    Produced,
    BorrowedFrom(AbiCustodyBorrowSource),
}

/// Shared ABI roots, not local ownership identities or an issued loan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbiCustodyBorrowSource {
    Static,
    /// Index of the complete parameter group in this ABI's sum_groups table.
    ParameterGroup {
        index: usize,
    },
    HiddenEnvironment,
}
