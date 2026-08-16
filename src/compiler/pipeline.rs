use crate::codegen::native_jit::{
    self, JitArtifact, NativeArtifactAuthorityError, NativeCleanupEmissionReport, NativeJitError,
};
use crate::compiler::categorical_egraph::{
    CategoricalEGraphConfig, EGraphIntegrationError, EGraphOptimizationReports,
    optimize_categorical_module_for_target,
};
use crate::compiler::errors::{ClassificationError, LoweringError};
use crate::compiler::evidence::EvidenceError;
use crate::compiler::mono_cat_phase::{EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram};
use crate::compiler::representation_classifier::{
    RepresentationClassifier, TargetSignedMonoCatProgram,
};
use crate::compiler::ssa_lowerer::SSALowerer;
use crate::compiler::storage_legalizer::{LegalizationError, legalize_storage};
use crate::compiler::target_layout::{NativeTargetIdentity, SelectedTarget};
use crate::compiler::{
    primitive_semantics::PrimitiveSemanticsIdentity, runtime_contract::RuntimeAbiIdentity,
};
use crate::lir::backend_legal::{BackendCleanupValidationReport, BackendLegalLirModule};
use crate::lir::module::LirModule;
use crate::lir::ownership_validator::OwnershipValidationReport;
use crate::lir::validated::OwnershipValidatedLirModule;
use std::fmt;

/// Immutable policy authority for one or more independent MonoCat compilations.
#[derive(Clone, Debug)]
pub struct CompilationSession {
    selected_target: SelectedTarget,
    categorical_egraph_config: CategoricalEGraphConfig,
}

impl CompilationSession {
    pub fn new(
        selected_target: SelectedTarget,
        categorical_egraph_config: CategoricalEGraphConfig,
    ) -> Self {
        Self {
            selected_target,
            categorical_egraph_config,
        }
    }

    pub fn for_target(selected_target: SelectedTarget) -> Self {
        Self::new(selected_target, CategoricalEGraphConfig::default())
    }

    pub fn host_default() -> Self {
        Self::for_target(SelectedTarget::bootstrap_host())
    }

    pub fn selected_target(&self) -> &SelectedTarget {
        &self.selected_target
    }

    pub fn runtime_abi_identity(&self) -> &RuntimeAbiIdentity {
        self.selected_target.runtime_abi_identity()
    }

    pub fn primitive_semantics_identity(&self) -> PrimitiveSemanticsIdentity {
        self.selected_target.primitive_semantics_identity()
    }

    pub fn categorical_egraph_config(&self) -> &CategoricalEGraphConfig {
        &self.categorical_egraph_config
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompilerPipelineStage {
    EvidenceValidation,
    SemanticSignatureDerivation,
    CallableMaterialization,
    CategoricalOptimization,
    TargetSigning,
    RepresentationClassification,
    SsaLowering,
    FinalTargetVerification,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendPipelineStage {
    MonoCatToLir,
    LirValidation,
    StorageLegalization,
    FinalTargetVerification,
}

#[derive(Debug, thiserror::Error)]
pub enum CompilerPipelineError {
    #[error("Static evidence erasure boundary failed")]
    Evidence(#[source] EvidenceError),

    #[error("Semantic signature derivation failed")]
    SemanticSignature(#[source] anyhow::Error),
    #[error("callable materialization failed")]
    CallableMaterialization(
        #[source] crate::compiler::callable_materialization::CallableMaterializationError,
    ),

    #[error("Categorical e-graph integration failed")]
    Optimization(#[source] EGraphIntegrationError),

    #[error("Semantic signature validation failed")]
    TargetSigning(#[source] ClassificationError),

    #[error("Representation Classification failed")]
    RepresentationClassification(#[source] ClassificationError),

    #[error("LIR Lowering failed")]
    SsaLowering(#[source] LoweringError),

    #[error("lowered module target differs from the compilation session target")]
    TargetMismatch {
        expected: SelectedTarget,
        found: SelectedTarget,
    },
}

impl CompilerPipelineError {
    pub fn stage(&self) -> CompilerPipelineStage {
        match self {
            Self::Evidence(_) => CompilerPipelineStage::EvidenceValidation,
            Self::SemanticSignature(_) => CompilerPipelineStage::SemanticSignatureDerivation,
            Self::CallableMaterialization(_) => CompilerPipelineStage::CallableMaterialization,
            Self::Optimization(_) => CompilerPipelineStage::CategoricalOptimization,
            Self::TargetSigning(_) => CompilerPipelineStage::TargetSigning,
            Self::RepresentationClassification(_) => {
                CompilerPipelineStage::RepresentationClassification
            }
            Self::SsaLowering(_) => CompilerPipelineStage::SsaLowering,
            Self::TargetMismatch { .. } => CompilerPipelineStage::FinalTargetVerification,
        }
    }
}

/// Successfully generated LIR plus the exact diagnostics emitted by its
/// categorical optimization transition.
pub struct LoweredCompilation {
    lir: LirModule,
    optimization_reports: EGraphOptimizationReports,
}

impl LoweredCompilation {
    pub fn lir(&self) -> &LirModule {
        &self.lir
    }

    pub fn optimization_reports(&self) -> &EGraphOptimizationReports {
        &self.optimization_reports
    }

    pub fn selected_target(&self) -> &SelectedTarget {
        &self.lir.selected_target
    }

    /// Returns the generated LIR and intentionally discards the separately
    /// retained categorical optimization reports.
    pub fn into_lir(self) -> LirModule {
        self.lir
    }

    pub fn validate_lir(self) -> Result<ValidatedCompilation, LirValidationTransitionError> {
        let validated_lir = OwnershipValidatedLirModule::validate(self.lir)
            .map_err(LirValidationTransitionError::Validation)?;
        Ok(ValidatedCompilation {
            validated_lir,
            optimization_reports: self.optimization_reports,
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum LirValidationTransitionError {
    #[error("LIR validation failed")]
    Validation(#[source] anyhow::Error),
}

#[must_use]
pub struct ValidatedCompilation {
    validated_lir: OwnershipValidatedLirModule,
    optimization_reports: EGraphOptimizationReports,
}

impl ValidatedCompilation {
    pub fn validated_lir(&self) -> &OwnershipValidatedLirModule {
        &self.validated_lir
    }

    pub fn lir(&self) -> &LirModule {
        self.validated_lir.module()
    }

    pub fn optimization_reports(&self) -> &EGraphOptimizationReports {
        &self.optimization_reports
    }

    pub fn selected_target(&self) -> &SelectedTarget {
        self.validated_lir.selected_target()
    }

    /// Returns the sealed LIR proof and intentionally discards the separately
    /// retained categorical optimization reports.
    pub fn into_validated_lir(self) -> OwnershipValidatedLirModule {
        self.validated_lir
    }

    /// Consumes the exact validated LIR proof and publishes one backend-neutral
    /// storage-legal compilation result. Target authority is inherited from
    /// the validated artifact rather than supplied by the caller.
    pub fn legalize(self) -> Result<LegalizedCompilation, LegalizationTransitionError> {
        let expected_target = self.validated_lir.selected_target().clone();
        let backend_legal_lir = legalize_storage(self.validated_lir, &expected_target)
            .map_err(|source| LegalizationTransitionError::StorageLegalization { source })?;
        verify_legalized_target(&expected_target, &backend_legal_lir.selected_target)?;

        Ok(LegalizedCompilation {
            backend_legal_lir,
            optimization_reports: self.optimization_reports,
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum LegalizationTransitionError {
    #[error("storage legalization failed")]
    StorageLegalization {
        #[source]
        source: LegalizationError,
    },

    #[error("storage legalization changed target identity: expected {expected:?}, found {found:?}")]
    TargetMismatch {
        expected: NativeTargetIdentity,
        found: NativeTargetIdentity,
    },
}

impl LegalizationTransitionError {
    pub fn stage(&self) -> BackendPipelineStage {
        match self {
            Self::StorageLegalization { .. } => BackendPipelineStage::StorageLegalization,
            Self::TargetMismatch { .. } => BackendPipelineStage::FinalTargetVerification,
        }
    }
}

fn verify_legalized_target(
    expected: &SelectedTarget,
    found: &SelectedTarget,
) -> Result<(), LegalizationTransitionError> {
    if expected == found {
        Ok(())
    } else {
        Err(LegalizationTransitionError::TargetMismatch {
            expected: expected.native_identity().clone(),
            found: found.native_identity().clone(),
        })
    }
}

/// Backend-neutral result of the canonical validation and storage-legalization
/// proof chain. Native and AOT backends may consume this authority in later
/// transitions, but this result itself contains no backend execution state.
#[must_use]
pub struct LegalizedCompilation {
    backend_legal_lir: BackendLegalLirModule,
    optimization_reports: EGraphOptimizationReports,
}

impl LegalizedCompilation {
    pub fn backend_legal_lir(&self) -> &BackendLegalLirModule {
        &self.backend_legal_lir
    }

    pub fn optimization_reports(&self) -> &EGraphOptimizationReports {
        &self.optimization_reports
    }

    pub fn selected_target(&self) -> &SelectedTarget {
        &self.backend_legal_lir.selected_target
    }

    #[allow(dead_code)] // retained for P2B.3B's canonical native result transition
    pub(crate) fn ownership_report(&self) -> &OwnershipValidationReport {
        self.backend_legal_lir.logical_ownership_report()
    }

    #[allow(dead_code)] // retained for P2B.3B's canonical native result transition
    pub(crate) fn backend_cleanup_report(&self) -> &BackendCleanupValidationReport {
        self.backend_legal_lir.cleanup_validation_report()
    }

    /// Consumes the backend-neutral authority and invokes the ordinary,
    /// unobserved production JIT compiler exactly once.
    pub fn compile_jit(self) -> Result<NativeCompilation, NativeCompilationTransitionError> {
        let expected_target = self.backend_legal_lir.selected_target.clone();
        let jit_artifact = native_jit::compile(self.backend_legal_lir)
            .map_err(|source| NativeCompilationTransitionError::NativeJit { source })?;
        verify_native_target(&expected_target, jit_artifact.target())?;
        jit_artifact
            .validate_retained_authority()
            .map_err(
                |source| NativeCompilationTransitionError::FinalAuthorityVerification { source },
            )?;
        Ok(NativeCompilation {
            jit_artifact,
            optimization_reports: self.optimization_reports,
        })
    }
}

impl fmt::Debug for LegalizedCompilation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LegalizedCompilation")
            .field("selected_target", self.selected_target())
            .field("function_count", &self.backend_legal_lir.functions.len())
            .field(
                "optimization_disposition",
                &self.optimization_reports.disposition(),
            )
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCompilationStage {
    NativeJitCompilation,
    FinalTargetVerification,
    FinalAuthorityVerification,
}

#[derive(Debug, thiserror::Error)]
pub enum NativeCompilationTransitionError {
    #[error("native JIT compilation failed")]
    NativeJit {
        #[source]
        source: NativeJitError,
    },
    #[error("native JIT changed target identity: expected {expected:?}, found {found:?}")]
    FinalTargetVerification {
        expected: NativeTargetIdentity,
        found: NativeTargetIdentity,
    },
    #[error("native artifact proof reports are inconsistent")]
    FinalAuthorityVerification {
        #[source]
        source: NativeArtifactAuthorityError,
    },
}

impl NativeCompilationTransitionError {
    pub fn stage(&self) -> NativeCompilationStage {
        match self {
            Self::NativeJit { .. } => NativeCompilationStage::NativeJitCompilation,
            Self::FinalTargetVerification { .. } => NativeCompilationStage::FinalTargetVerification,
            Self::FinalAuthorityVerification { .. } => {
                NativeCompilationStage::FinalAuthorityVerification
            }
        }
    }
}

fn verify_native_target(
    expected: &SelectedTarget,
    found: &SelectedTarget,
) -> Result<(), NativeCompilationTransitionError> {
    if expected == found {
        Ok(())
    } else {
        Err(NativeCompilationTransitionError::FinalTargetVerification {
            expected: expected.native_identity().clone(),
            found: found.native_identity().clone(),
        })
    }
}

/// Canonical result of one unobserved native compilation transaction.
/// Per-invocation recoverable traces and fatal subprocess evidence remain
/// separate results and are never stored here.
#[must_use]
pub struct NativeCompilation {
    jit_artifact: JitArtifact,
    optimization_reports: EGraphOptimizationReports,
}

impl NativeCompilation {
    pub fn jit_artifact(&self) -> &JitArtifact {
        &self.jit_artifact
    }

    pub fn optimization_reports(&self) -> &EGraphOptimizationReports {
        &self.optimization_reports
    }

    pub fn selected_target(&self) -> &SelectedTarget {
        self.jit_artifact.target()
    }

    #[allow(dead_code)] // canonical compiler report inspection
    pub(crate) fn ownership_report(&self) -> &OwnershipValidationReport {
        self.jit_artifact.logical_ownership_report()
    }

    #[allow(dead_code)] // canonical compiler report inspection
    pub(crate) fn backend_cleanup_report(&self) -> &BackendCleanupValidationReport {
        self.jit_artifact.backend_cleanup_report()
    }

    #[allow(dead_code)] // canonical compiler report inspection
    pub(crate) fn native_cleanup_emission_report(&self) -> &NativeCleanupEmissionReport {
        self.jit_artifact.cleanup_emission_report()
    }
}

impl fmt::Debug for NativeCompilation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("NativeCompilation")
            .field("selected_target", self.selected_target())
            .field(
                "optimization_disposition",
                &self.optimization_reports.disposition(),
            )
            .finish_non_exhaustive()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum BackendCompilationPipelineError {
    #[error("MonoCat-to-LIR compilation failed")]
    MonoCatToLir(#[source] CompilerPipelineError),

    #[error("LIR validation failed")]
    LirValidation(#[source] LirValidationTransitionError),

    #[error("storage legalization failed")]
    Legalization(#[source] LegalizationTransitionError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCompilerPipelineStage {
    MonoCatToLir,
    LirValidation,
    StorageLegalization,
    NativeJitCompilation,
    FinalTargetVerification,
    FinalAuthorityVerification,
}

#[derive(Debug, thiserror::Error)]
pub enum NativeCompilerPipelineError {
    #[error("backend-neutral compilation failed")]
    BackendLegal(#[source] BackendCompilationPipelineError),
    #[error("native compilation failed")]
    Native(#[source] NativeCompilationTransitionError),
}

impl NativeCompilerPipelineError {
    pub fn stage(&self) -> NativeCompilerPipelineStage {
        match self {
            Self::BackendLegal(error) => match error.stage() {
                BackendPipelineStage::MonoCatToLir => NativeCompilerPipelineStage::MonoCatToLir,
                BackendPipelineStage::LirValidation => NativeCompilerPipelineStage::LirValidation,
                BackendPipelineStage::StorageLegalization => {
                    NativeCompilerPipelineStage::StorageLegalization
                }
                BackendPipelineStage::FinalTargetVerification => {
                    NativeCompilerPipelineStage::FinalTargetVerification
                }
            },
            Self::Native(error) => match error.stage() {
                NativeCompilationStage::NativeJitCompilation => {
                    NativeCompilerPipelineStage::NativeJitCompilation
                }
                NativeCompilationStage::FinalTargetVerification => {
                    NativeCompilerPipelineStage::FinalTargetVerification
                }
                NativeCompilationStage::FinalAuthorityVerification => {
                    NativeCompilerPipelineStage::FinalAuthorityVerification
                }
            },
        }
    }
}

impl BackendCompilationPipelineError {
    pub fn stage(&self) -> BackendPipelineStage {
        match self {
            Self::MonoCatToLir(_) => BackendPipelineStage::MonoCatToLir,
            Self::LirValidation(_) => BackendPipelineStage::LirValidation,
            Self::Legalization(error) => error.stage(),
        }
    }
}

pub struct CompilerPipeline<'session> {
    session: &'session CompilationSession,
}

impl<'session> CompilerPipeline<'session> {
    pub fn new(session: &'session CompilationSession) -> Self {
        Self { session }
    }

    /// Executes the complete currently implemented MonoCat-to-LIR proof chain.
    pub fn lower_to_lir(
        &self,
        program: MonomorphizedMonoCatProgram,
    ) -> Result<LoweredCompilation, CompilerPipelineError> {
        let erased = EvidenceErasedMonoCatProgram::validate(program)
            .map_err(CompilerPipelineError::Evidence)?;
        let typed = crate::compiler::semantic_signature::derive(erased)
            .map_err(CompilerPipelineError::SemanticSignature)?;
        let materialized =
            crate::compiler::callable_materialization::CallableMaterialization::run(typed)
                .map_err(CompilerPipelineError::CallableMaterialization)?;
        let optimized = optimize_categorical_module_for_target(
            materialized,
            self.session.selected_target().clone(),
            self.session.categorical_egraph_config(),
        )
        .map_err(CompilerPipelineError::Optimization)?;
        let optimization_reports = optimized.optimization_reports().clone();
        let signed = TargetSignedMonoCatProgram::validate(optimized)
            .map_err(CompilerPipelineError::TargetSigning)?;
        let classified = RepresentationClassifier::classify(signed)
            .map_err(CompilerPipelineError::RepresentationClassification)?;
        let lir = SSALowerer::lower(classified).map_err(CompilerPipelineError::SsaLowering)?;

        if &lir.selected_target != self.session.selected_target() {
            return Err(CompilerPipelineError::TargetMismatch {
                expected: self.session.selected_target().clone(),
                found: lir.selected_target,
            });
        }

        Ok(LoweredCompilation {
            lir,
            optimization_reports,
        })
    }

    /// Executes each currently implemented transition exactly once and stops
    /// at the backend-neutral, storage-legal authority boundary.
    pub fn compile_to_backend_legal(
        &self,
        program: MonomorphizedMonoCatProgram,
    ) -> Result<LegalizedCompilation, BackendCompilationPipelineError> {
        self.lower_to_lir(program)
            .map_err(BackendCompilationPipelineError::MonoCatToLir)?
            .validate_lir()
            .map_err(BackendCompilationPipelineError::LirValidation)?
            .legalize()
            .map_err(BackendCompilationPipelineError::Legalization)
    }

    /// Runs the canonical lower/validate/legalize chain and then consumes its
    /// result through ordinary unobserved native compilation.
    pub fn compile_jit(
        &self,
        program: MonomorphizedMonoCatProgram,
    ) -> Result<NativeCompilation, NativeCompilerPipelineError> {
        self.compile_to_backend_legal(program)
            .map_err(NativeCompilerPipelineError::BackendLegal)?
            .compile_jit()
            .map_err(NativeCompilerPipelineError::Native)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::categorical_egraph::EGraphOptimizationDisposition;
    use crate::compiler::target_layout::TargetTriple;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::ids::EvidenceId;
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
    use crate::pcg::mono_cat_node::MonoCatNode;
    use crate::structure_graph::StructureGraph;

    fn empty_program() -> MonomorphizedMonoCatProgram {
        MonomorphizedMonoCatProgram::from_parts(
            MonoCatModule::new(MonoCatGraph::new()),
            StructureGraph::new(),
        )
    }

    fn disabled_session(target: SelectedTarget) -> CompilationSession {
        CompilationSession::new(
            target,
            CategoricalEGraphConfig {
                enabled: false,
                ..Default::default()
            },
        )
    }

    #[test]
    fn disabled_pipeline_preserves_target_reports_and_into_lir() {
        let target = SelectedTarget::bootstrap_host();
        let session = disabled_session(target.clone());
        let lowered = CompilerPipeline::new(&session)
            .lower_to_lir(empty_program())
            .unwrap();

        assert_eq!(lowered.selected_target(), &target);
        assert_eq!(
            lowered.optimization_reports().disposition(),
            EGraphOptimizationDisposition::DisabledPassThrough
        );
        assert!(lowered.optimization_reports().functions().is_empty());
        let lir = lowered.into_lir();
        assert_eq!(lir.selected_target, target);
    }

    #[cfg(feature = "categorical-egraph-pilot")]
    #[test]
    fn enabled_pipeline_preserves_executed_optimizer_reports() {
        let config = CategoricalEGraphConfig::default();
        assert!(config.enabled);
        let session = CompilationSession::new(SelectedTarget::bootstrap_host(), config);
        let native = CompilerPipeline::new(&session)
            .compile_jit(empty_program())
            .unwrap();
        assert_eq!(
            native.optimization_reports().disposition(),
            EGraphOptimizationDisposition::Executed
        );
        assert_eq!(native.selected_target(), session.selected_target());
    }

    #[test]
    fn canonical_native_compilation_retains_exact_authority_and_reports() {
        let target = SelectedTarget::bootstrap_host();
        let session = disabled_session(target.clone());
        let native = CompilerPipeline::new(&session)
            .compile_jit(empty_program())
            .unwrap();

        assert_eq!(native.selected_target(), &target);
        assert_eq!(
            native.optimization_reports().disposition(),
            EGraphOptimizationDisposition::DisabledPassThrough
        );
        assert!(native.optimization_reports().functions().is_empty());
        assert_eq!(native.ownership_report().function_count(), 0);
        assert_eq!(
            native
                .backend_cleanup_report()
                .functions
                .values()
                .filter(|report| report.is_some())
                .count(),
            0
        );
        assert_eq!(
            native
                .native_cleanup_emission_report()
                .functions
                .values()
                .filter(|report| report.is_some())
                .count(),
            0
        );
        native.jit_artifact().validate_retained_authority().unwrap();

        let debug = format!("{native:?}");
        assert!(debug.contains("NativeCompilation"));
        assert!(!debug.contains("logical_ownership_report"));
        assert!(!debug.contains("cleanup_emission_report"));
    }

    #[test]
    fn one_session_compiles_independent_native_results_without_report_leakage() {
        let session = disabled_session(SelectedTarget::bootstrap_host());
        let pipeline = CompilerPipeline::new(&session);
        let first = pipeline.compile_jit(empty_program()).unwrap();
        let second = pipeline.compile_jit(empty_program()).unwrap();

        assert_eq!(first.selected_target(), second.selected_target());
        assert_eq!(first.ownership_report().function_count(), 0);
        assert_eq!(second.ownership_report().function_count(), 0);
        assert!(first.optimization_reports().functions().is_empty());
        assert!(second.optimization_reports().functions().is_empty());
    }

    #[test]
    fn native_target_verification_uses_exact_identity_not_equal_layout() {
        let host = SelectedTarget::bootstrap_host();
        let synthetic = SelectedTarget::new(
            TargetTriple("synthetic-native-result-target".into()),
            host.layout().clone(),
            host.default_calling_convention(),
        )
        .unwrap();
        assert_eq!(host.layout(), synthetic.layout());

        let error = verify_native_target(&host, &synthetic).unwrap_err();
        assert_eq!(
            error.stage(),
            NativeCompilationStage::FinalTargetVerification
        );
        match error {
            NativeCompilationTransitionError::FinalTargetVerification { expected, found } => {
                assert_eq!(&expected, host.native_identity());
                assert_eq!(&found, synthetic.native_identity());
                assert_ne!(expected, found);
            }
            other => panic!("expected exact native target mismatch, found {other:?}"),
        }
    }

    #[test]
    fn runtime_and_primitive_profile_mismatches_fail_target_verification() {
        let host = SelectedTarget::bootstrap_host();
        let different_runtime = SelectedTarget::new_with_execution_contract(
            host.triple().clone(),
            host.layout().clone(),
            host.default_calling_convention(),
            RuntimeAbiIdentity::synthetic_mismatch(),
            host.primitive_semantics_identity(),
        )
        .unwrap();
        let different_primitives = SelectedTarget::new_with_execution_contract(
            host.triple().clone(),
            host.layout().clone(),
            host.default_calling_convention(),
            host.runtime_abi_identity().clone(),
            PrimitiveSemanticsIdentity::SyntheticCheckedI64V1,
        )
        .unwrap();

        for mismatch in [&different_runtime, &different_primitives] {
            assert_eq!(host.layout(), mismatch.layout());
            assert_eq!(host.compact_fingerprint(), mismatch.compact_fingerprint());
            assert!(matches!(
                verify_native_target(&host, mismatch),
                Err(NativeCompilationTransitionError::FinalTargetVerification { .. })
            ));
            assert!(matches!(
                verify_legalized_target(&host, mismatch),
                Err(LegalizationTransitionError::TargetMismatch { .. })
            ));
        }
    }

    #[test]
    fn non_host_native_failure_is_structured_and_does_not_poison_host_session() {
        let host = SelectedTarget::bootstrap_host();
        let synthetic = SelectedTarget::new(
            TargetTriple("synthetic-native-compile-target".into()),
            host.layout().clone(),
            host.default_calling_convention(),
        )
        .unwrap();
        let synthetic_session = disabled_session(synthetic);
        let error = CompilerPipeline::new(&synthetic_session)
            .compile_jit(empty_program())
            .unwrap_err();
        assert_eq!(
            error.stage(),
            NativeCompilerPipelineStage::NativeJitCompilation
        );
        assert!(std::error::Error::source(&error).is_some());

        let host_session = disabled_session(host);
        let _ = CompilerPipeline::new(&host_session)
            .compile_jit(empty_program())
            .unwrap();
    }

    #[test]
    fn one_session_reuses_only_target_and_policy_authority() {
        let session = disabled_session(SelectedTarget::bootstrap_host());
        let pipeline = CompilerPipeline::new(&session);
        let first = pipeline.lower_to_lir(empty_program()).unwrap();
        let second = pipeline.lower_to_lir(empty_program()).unwrap();

        assert_eq!(first.selected_target(), second.selected_target());
        assert_eq!(first.lir().functions.len(), 0);
        assert_eq!(second.lir().functions.len(), 0);
        assert!(first.optimization_reports().functions().is_empty());
        assert!(second.optimization_reports().functions().is_empty());
    }

    #[test]
    fn validation_transition_preserves_target_and_optimizer_reports() {
        let target = SelectedTarget::bootstrap_host();
        let lowered = CompilerPipeline::new(&disabled_session(target.clone()))
            .lower_to_lir(empty_program())
            .unwrap();
        let validated = lowered.validate_lir().unwrap();

        assert_eq!(validated.selected_target(), &target);
        assert_eq!(validated.lir().functions.len(), 0);
        assert_eq!(
            validated.optimization_reports().disposition(),
            EGraphOptimizationDisposition::DisabledPassThrough
        );
        assert_eq!(
            validated
                .validated_lir()
                .ownership_report()
                .function_count(),
            0
        );
        let sealed = validated.into_validated_lir();
        assert_eq!(sealed.selected_target(), &target);
        assert_eq!(sealed.ownership_report().function_count(), 0);
    }

    #[test]
    fn legalization_transition_retains_target_reports_and_backend_authority() {
        let target = SelectedTarget::bootstrap_host();
        let legalized = CompilerPipeline::new(&disabled_session(target.clone()))
            .lower_to_lir(empty_program())
            .unwrap()
            .validate_lir()
            .unwrap()
            .legalize()
            .unwrap();

        assert_eq!(legalized.selected_target(), &target);
        assert_eq!(
            legalized.optimization_reports().disposition(),
            EGraphOptimizationDisposition::DisabledPassThrough
        );
        assert!(legalized.optimization_reports().functions().is_empty());
        assert_eq!(legalized.ownership_report().function_count(), 0);
        assert_eq!(
            legalized
                .backend_cleanup_report()
                .functions
                .values()
                .filter(|report| report.is_some())
                .count(),
            0
        );
        legalized
            .backend_legal_lir()
            .validate_for_target(&target)
            .unwrap();

        let debug = format!("{legalized:?}");
        assert!(debug.contains("LegalizedCompilation"));
        assert!(debug.contains("function_count"));
        assert!(!debug.contains("logical_ownership_report"));
        assert!(!debug.contains("cleanup_validation_report"));
    }

    #[test]
    fn canonical_backend_composition_runs_each_transition_once() {
        let target = SelectedTarget::bootstrap_host();
        let session = disabled_session(target.clone());
        let legalized = CompilerPipeline::new(&session)
            .compile_to_backend_legal(empty_program())
            .unwrap();

        assert_eq!(legalized.selected_target(), &target);
        assert_eq!(legalized.ownership_report().function_count(), 0);
        assert_eq!(
            legalized
                .backend_cleanup_report()
                .functions
                .values()
                .filter(|report| report.is_some())
                .count(),
            0
        );
    }

    #[test]
    fn one_session_legalizes_independent_programs_without_report_leakage() {
        let session = disabled_session(SelectedTarget::bootstrap_host());
        let pipeline = CompilerPipeline::new(&session);
        let first = pipeline.compile_to_backend_legal(empty_program()).unwrap();
        let second = pipeline.compile_to_backend_legal(empty_program()).unwrap();

        assert_eq!(first.selected_target(), second.selected_target());
        assert_eq!(first.backend_legal_lir().functions.len(), 0);
        assert_eq!(second.backend_legal_lir().functions.len(), 0);
        assert!(first.optimization_reports().functions().is_empty());
        assert!(second.optimization_reports().functions().is_empty());
        assert_eq!(first.ownership_report().function_count(), 0);
        assert_eq!(second.ownership_report().function_count(), 0);
    }

    #[test]
    fn legalize_rejects_equal_layout_with_different_target_identity() {
        let host = SelectedTarget::bootstrap_host();
        let synthetic = SelectedTarget::new(
            TargetTriple("synthetic-legalization-target".into()),
            host.layout().clone(),
            host.default_calling_convention(),
        )
        .unwrap();
        assert_eq!(host.layout(), synthetic.layout());

        let error = verify_legalized_target(&host, &synthetic).unwrap_err();
        assert_eq!(error.stage(), BackendPipelineStage::FinalTargetVerification);
        match error {
            LegalizationTransitionError::TargetMismatch { expected, found } => {
                assert_eq!(&expected, host.native_identity());
                assert_eq!(&found, synthetic.native_identity());
                assert_ne!(expected, found);
            }
            other => panic!("expected exact target mismatch, found {other:?}"),
        }
    }

    #[test]
    fn backend_pipeline_errors_retain_exact_stage_and_source() {
        let validation = BackendCompilationPipelineError::LirValidation(
            LirValidationTransitionError::Validation(anyhow::anyhow!("fixture")),
        );
        assert_eq!(validation.stage(), BackendPipelineStage::LirValidation);

        let storage = LegalizationTransitionError::StorageLegalization {
            source: LegalizationError::TargetMismatch,
        };
        assert_eq!(storage.stage(), BackendPipelineStage::StorageLegalization);
        let pipeline = BackendCompilationPipelineError::Legalization(storage);
        assert_eq!(pipeline.stage(), BackendPipelineStage::StorageLegalization);
        assert!(std::error::Error::source(&pipeline).is_some());
    }

    #[test]
    fn equal_layouts_with_distinct_target_identities_remain_distinct() {
        let host = SelectedTarget::bootstrap_host();
        let synthetic = SelectedTarget::new(
            TargetTriple("synthetic-equal-layout-target".into()),
            host.layout().clone(),
            host.default_calling_convention(),
        )
        .unwrap();
        assert_eq!(host.layout(), synthetic.layout());
        assert_ne!(host.native_identity(), synthetic.native_identity());

        let host_result = CompilerPipeline::new(&disabled_session(host.clone()))
            .lower_to_lir(empty_program())
            .unwrap();
        let synthetic_result = CompilerPipeline::new(&disabled_session(synthetic.clone()))
            .lower_to_lir(empty_program())
            .unwrap();
        assert_eq!(host_result.selected_target(), &host);
        assert_eq!(synthetic_result.selected_target(), &synthetic);
        assert_ne!(
            host_result.selected_target().native_identity(),
            synthetic_result.selected_target().native_identity()
        );
    }

    #[test]
    fn failed_compilation_does_not_contaminate_reused_session() {
        let session = disabled_session(SelectedTarget::bootstrap_host());
        let mut graph = MonoCatGraph::new();
        graph.add_node(
            MonoCatNode::CatEvidenceOperation {
                evidence: EvidenceId::from_u32(0),
                operation: 0,
            },
            SourceAnchor::Synthetic,
        );
        let error = match CompilerPipeline::new(&session).lower_to_lir(
            MonomorphizedMonoCatProgram::from_parts(
                MonoCatModule::new(graph),
                StructureGraph::new(),
            ),
        ) {
            Ok(_) => panic!("surviving static evidence must fail"),
            Err(error) => error,
        };
        assert_eq!(error.stage(), CompilerPipelineStage::EvidenceValidation);

        let success = CompilerPipeline::new(&session)
            .compile_to_backend_legal(empty_program())
            .unwrap();
        assert_eq!(success.selected_target(), session.selected_target());
    }

    #[test]
    fn underconstrained_semantics_report_the_derivation_stage() {
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let mut module = MonoCatModule::new(graph);
        module.definitions.push(MonoCatDefinition {
            name: "underconstrained".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        let error = match CompilerPipeline::new(&disabled_session(SelectedTarget::bootstrap_host()))
            .lower_to_lir(MonomorphizedMonoCatProgram::from_parts(
                module,
                StructureGraph::new(),
            )) {
            Ok(_) => panic!("underconstrained semantics must fail"),
            Err(error) => error,
        };
        assert_eq!(
            error.stage(),
            CompilerPipelineStage::SemanticSignatureDerivation
        );
    }

    #[test]
    fn every_structured_error_maps_to_its_exact_stage() {
        let target = SelectedTarget::bootstrap_host();
        let cases = [
            (
                CompilerPipelineError::SemanticSignature(anyhow::anyhow!("fixture")),
                CompilerPipelineStage::SemanticSignatureDerivation,
            ),
            (
                CompilerPipelineError::CallableMaterialization(
                    crate::compiler::callable_materialization::CallableMaterializationError::MissingPublishedTopology,
                ),
                CompilerPipelineStage::CallableMaterialization,
            ),
            (
                CompilerPipelineError::Optimization(EGraphIntegrationError::Internal(
                    "fixture".into(),
                )),
                CompilerPipelineStage::CategoricalOptimization,
            ),
            (
                CompilerPipelineError::TargetSigning(ClassificationError::MissingSignature(
                    crate::pcg::ids::DefId::from_u32(0),
                )),
                CompilerPipelineStage::TargetSigning,
            ),
            (
                CompilerPipelineError::RepresentationClassification(
                    ClassificationError::MissingSignature(crate::pcg::ids::DefId::from_u32(0)),
                ),
                CompilerPipelineStage::RepresentationClassification,
            ),
            (
                CompilerPipelineError::SsaLowering(LoweringError::Internal("fixture".into())),
                CompilerPipelineStage::SsaLowering,
            ),
            (
                CompilerPipelineError::TargetMismatch {
                    expected: target.clone(),
                    found: target,
                },
                CompilerPipelineStage::FinalTargetVerification,
            ),
        ];
        for (error, expected) in cases {
            assert_eq!(error.stage(), expected);
        }
    }

    #[test]
    fn pipeline_source_seals_session_result_and_phase_order() {
        let source = include_str!("pipeline.rs");
        let session = source
            .split_once("pub struct CompilationSession {")
            .unwrap()
            .1
            .split_once("\n}")
            .unwrap()
            .0;
        assert!(session.lines().all(|line| !line.trim().starts_with("pub ")));
        let result = source
            .split_once("pub struct LoweredCompilation {")
            .unwrap()
            .1
            .split_once("\n}")
            .unwrap()
            .0;
        assert!(result.lines().all(|line| !line.trim().starts_with("pub ")));
        let validated_result = source
            .split_once("pub struct ValidatedCompilation {")
            .unwrap()
            .1
            .split_once("\n}")
            .unwrap()
            .0;
        assert!(
            validated_result
                .lines()
                .all(|line| !line.trim().starts_with("pub "))
        );
        let legalized_result = source
            .split_once("pub struct LegalizedCompilation {")
            .unwrap()
            .1
            .split_once("\n}")
            .unwrap()
            .0;
        assert!(
            legalized_result
                .lines()
                .all(|line| !line.trim().starts_with("pub "))
        );
        assert!(legalized_result.contains("backend_legal_lir: BackendLegalLirModule"));
        assert!(legalized_result.contains("optimization_reports: EGraphOptimizationReports"));
        assert!(!legalized_result.contains("OwnershipValidationReport"));
        assert!(!legalized_result.contains("BackendCleanupValidationReport"));
        assert!(!legalized_result.contains("JitArtifact"));
        assert!(!legalized_result.contains("cranelift"));
        let native_result = source
            .split_once("pub struct NativeCompilation {")
            .unwrap()
            .1
            .split_once("\n}")
            .unwrap()
            .0;
        assert!(
            native_result
                .lines()
                .all(|line| !line.trim().starts_with("pub "))
        );
        assert!(native_result.contains("jit_artifact: JitArtifact"));
        assert!(native_result.contains("optimization_reports: EGraphOptimizationReports"));
        assert!(!native_result.contains("execution"));
        assert!(!native_result.contains("observation"));
        assert!(!native_result.contains("proof"));
        assert!(!source.contains(concat!("fn lir_", "mut")));
        assert!(!source.contains(concat!("fn validated_lir_", "mut")));
        assert!(!source.contains(concat!("fn backend_legal_lir_", "mut")));
        assert!(!source.contains(concat!("fn optimization_reports_", "mut")));
        assert!(!source.contains(concat!("fn into_", "parts")));
        assert!(!source.contains(concat!("fn from_", "parts")));

        let legalize = source
            .split_once("pub fn legalize(self)")
            .unwrap()
            .1
            .split_once("\n    }")
            .unwrap()
            .0;
        assert_eq!(legalize.matches("legalize_storage(").count(), 1);
        assert!(!legalize.contains("bootstrap_host"));
        assert!(!legalize.contains("target: "));

        let backend_driver = source
            .split_once("pub fn compile_to_backend_legal(")
            .unwrap()
            .1
            .split_once("\n    }")
            .unwrap()
            .0;
        assert_eq!(backend_driver.matches("self.lower_to_lir(").count(), 1);
        assert_eq!(backend_driver.matches(".validate_lir()").count(), 1);
        assert_eq!(backend_driver.matches(".legalize()").count(), 1);
        assert!(!backend_driver.contains("bootstrap_host"));
        assert!(!backend_driver.contains("native_jit"));
        assert!(!backend_driver.contains("AotBackend"));

        let native_transition = source
            .split_once("pub fn compile_jit(self)")
            .unwrap()
            .1
            .split_once("\n    }")
            .unwrap()
            .0;
        assert_eq!(native_transition.matches("native_jit::compile(").count(), 1);
        assert!(!native_transition.contains("compile_observed"));
        assert!(!native_transition.contains("invoke"));
        assert!(!native_transition.contains("bootstrap_host"));

        let production = source.split_once("#[cfg(test)]").unwrap().0;
        let native_driver = production
            .rsplit_once("pub fn compile_jit(")
            .unwrap()
            .1
            .split_once("\n    }")
            .unwrap()
            .0;
        assert_eq!(
            native_driver
                .matches("self.compile_to_backend_legal(")
                .count(),
            1
        );
        assert_eq!(native_driver.matches(".compile_jit()").count(), 1);
        assert!(!native_driver.contains("native_jit::compile"));
        assert!(!native_driver.contains("bootstrap_host"));

        let lower = source
            .split_once("pub fn lower_to_lir(")
            .unwrap()
            .1
            .split_once("\n    }\n}")
            .unwrap()
            .0;
        let phases = [
            "EvidenceErasedMonoCatProgram::validate",
            "semantic_signature::derive",
            "optimize_categorical_module_for_target",
            "TargetSignedMonoCatProgram::validate",
            "RepresentationClassifier::classify",
            "SSALowerer::lower",
        ];
        let mut cursor = 0;
        for phase in phases {
            let position = lower[cursor..]
                .find(phase)
                .expect("phase in canonical driver");
            cursor += position + phase.len();
            assert_eq!(lower.matches(phase).count(), 1);
        }
        assert!(!lower.contains("bootstrap_host"));

        let forbidden_orchestration = [
            concat!("EvidenceErasedMonoCatProgram", "::validate"),
            concat!("semantic_signature", "::derive"),
            concat!("optimize_categorical_module", "_for_target"),
            concat!("TargetSignedMonoCatProgram", "::validate"),
            concat!("RepresentationClassifier", "::classify"),
            concat!("SSALowerer", "::lower"),
        ];
        let linker = include_str!("linker.rs");
        assert!(linker.contains("self.link_compilation(entry_file, &session)"));
        assert_eq!(
            linker
                .matches("self.link_compilation(entry_file, &session)")
                .count(),
            2
        );
        for forbidden in forbidden_orchestration {
            assert!(!linker.contains(forbidden));
        }

        let translator = include_str!("layout_translator.rs");
        assert!(translator.contains("CompilerPipeline::new(&session)"));
        for forbidden in forbidden_orchestration {
            assert!(!translator.contains(forbidden));
        }
    }
}
