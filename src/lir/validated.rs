use crate::lir::module::LirModule;
use crate::lir::validator::LirValidator;

/// Consuming proof that structural and ownership validation succeeded.
///
/// The payload is deliberately private: storage legalization is the only pass
/// allowed to unwrap this state, so no caller can manufacture the proof or
/// continue mutating the validated LIR behind the legalizer's back.
pub struct OwnershipValidatedLirModule(LirModule);

impl OwnershipValidatedLirModule {
    pub fn validate(module: LirModule) -> anyhow::Result<Self> {
        LirValidator::validate(&module)?;
        Ok(Self(module))
    }

    pub(crate) fn module(&self) -> &LirModule {
        &self.0
    }

    pub(crate) fn into_inner(self) -> LirModule {
        self.0
    }
}
