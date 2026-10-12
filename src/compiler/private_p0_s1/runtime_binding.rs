//! The first private target consumer retains and checks the exact v2 bytes.
//! This boundary does not publish LIR or a whole-program ownership capability.
use super::semantic::{PrivateMaterializedProgram, PrivateSolvedProgram};
use crate::compiler::runtime_contract::PRIVATE_P0_S1_PROTOCOL_VERSION;
use crate::compiler::target_layout::SelectedTarget;
use anyhow::{Result, ensure};

pub(crate) struct PrivateRuntimeBoundProgram {
    materialized: PrivateMaterializedProgram,
    target: SelectedTarget,
    runtime_bytes: Box<[u8]>,
    target_bytes: Box<[u8]>,
}

impl PrivateRuntimeBoundProgram {
    pub(crate) fn bind(solved: PrivateSolvedProgram, target: SelectedTarget) -> Result<Self> {
        // Refuse before physical materialization or any backend publication.
        target.validate_integrity()?;
        ensure!(
            target
                .runtime_abi_identity()
                .supports_private_p0_s1(PRIVATE_P0_S1_PROTOCOL_VERSION),
            "private source requires the complete private P0-S1 runtime v2 identity"
        );
        ensure!(target.primitive_semantics_identity() == crate::compiler::primitive_semantics::PrimitiveSemanticsIdentity::current_profile(), "private solved source requires its exact core primitive semantics profile");
        solved.validate()?;
        let runtime_bytes = target.runtime_abi_identity().canonical_encoding().into();
        let target_bytes = target.native_identity().canonical_encoding().into();
        let materialized = PrivateMaterializedProgram::from_solved(solved)?;
        let result = Self {
            materialized,
            target,
            runtime_bytes,
            target_bytes,
        };
        result.validate_target(result.target())?;
        Ok(result)
    }
    pub(crate) fn materialized(&self) -> &PrivateMaterializedProgram {
        &self.materialized
    }
    pub(crate) fn target(&self) -> &SelectedTarget {
        &self.target
    }
    pub(crate) fn runtime_bytes(&self) -> &[u8] {
        &self.runtime_bytes
    }
    pub(crate) fn validate_target(&self, target: &SelectedTarget) -> Result<()> {
        target.validate_integrity()?;
        ensure!(
            target
                .runtime_abi_identity()
                .supports_private_p0_s1(PRIVATE_P0_S1_PROTOCOL_VERSION)
                && target.runtime_abi_identity().canonical_encoding()
                    == self.runtime_bytes.as_ref()
                && target.native_identity().canonical_encoding() == self.target_bytes.as_ref(),
            "private runtime consumer target differs from complete retained v2/native identity"
        );
        self.materialized.validate()?;
        Ok(())
    }
}
