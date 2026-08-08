use crate::codegen::CodegenConfig;
use crate::lir::backend_legal::BackendLegalLirModule;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AotBackendAvailability {
    HistoricalRecoveryRequired,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum AotBackendError {
    #[error(
        "AOT object emission is not implemented in this repository state; historical backend/runtime recovery is required"
    )]
    HistoricalRecoveryRequired,
}

/// Explicit unavailable boundary for the historical AOT lane.
///
/// A recovered implementation must consume the same backend-legal authority as
/// the JIT. This checkpoint deliberately performs no object emission, linking,
/// execution, or JIT fallback.
pub struct AotBackend {
    _config: CodegenConfig,
}

impl AotBackend {
    pub fn new(config: CodegenConfig) -> Self {
        Self { _config: config }
    }

    pub fn availability(&self) -> AotBackendAvailability {
        AotBackendAvailability::HistoricalRecoveryRequired
    }

    pub fn compile_to_object(
        &self,
        _module: &BackendLegalLirModule,
        _output_path: &Path,
    ) -> Result<(), AotBackendError> {
        Err(AotBackendError::HistoricalRecoveryRequired)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::storage_legalizer::legalize_storage;
    use crate::lir::LirModule;
    use crate::lir::validated::OwnershipValidatedLirModule;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn backend_legal_fixture() -> BackendLegalLirModule {
        let module = LirModule::new();
        let target = module.selected_target.clone();
        legalize_storage(
            OwnershipValidatedLirModule::validate(module).unwrap(),
            &target,
        )
        .unwrap()
    }

    #[test]
    fn aot_is_explicitly_unavailable_and_creates_no_output() {
        let backend = AotBackend::new(CodegenConfig::default());
        assert_eq!(
            backend.availability(),
            AotBackendAvailability::HistoricalRecoveryRequired
        );

        let path = std::env::temp_dir().join(format!(
            "loom-aot-unavailable-{}-{}.o",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_file(&path);
        let result = backend.compile_to_object(&backend_legal_fixture(), &path);
        assert_eq!(result, Err(AotBackendError::HistoricalRecoveryRequired));
        assert!(!path.exists());
    }

    #[test]
    fn aot_source_rejects_raw_lir_and_jit_fallback_architecture() {
        let source = include_str!("aot_backend.rs");
        let production = source.split_once("#[cfg(test)]").unwrap().0;
        assert!(production.contains("_module: &BackendLegalLirModule"));
        assert!(!production.contains("module::LirModule"));
        assert!(!production.contains("_module: &LirModule"));
        assert!(!production.contains("native_jit"));
        assert!(!production.contains("JitArtifact"));
        assert!(!production.contains("AotArtifact"));
        assert!(!production.contains("impl Backend for AotBackend"));
        assert!(!production.contains("std::fs"));
    }
}
