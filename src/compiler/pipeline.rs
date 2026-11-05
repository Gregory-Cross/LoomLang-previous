use crate::codegen::native_jit::{
    self, JitArtifact, NativeArtifactAuthorityError, NativeCleanupEmissionReport, NativeJitError,
};
#[cfg(test)]
use crate::compiler::categorical_egraph::optimize_categorical_module_for_target;
use crate::compiler::categorical_egraph::{
    CategoricalEGraphConfig, EGraphIntegrationError, EGraphOptimizationReports,
};
use crate::compiler::effect_preparation::{
    EffectAuditPreparationBudgets, EffectAuditPreparationSession,
};
use crate::compiler::effect_resolution::{
    EffectAuditFinalization, EffectAuditedMonoCatProgram, resolve_ea3d_outcome, resolve_ea3e,
};
use crate::compiler::errors::{ClassificationError, LoweringError};
use crate::compiler::evidence::EvidenceError;
use crate::compiler::mono_cat_phase::{EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram};
use crate::compiler::representation_classifier::{
    RepresentationClassifier, TargetSignedMonoCatProgram,
};
use crate::compiler::ssa_lowerer::SSALowerer;
use crate::compiler::usage_lattice::{
    ProtocolGuaranteePolicy, UsageAuditReport as UsageSpikeReport,
    UsageLinearityRefusal as UsageSpikeRefusal,
};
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

/// Exact stage of the target-independent semantic audit driver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectAuditPipelineStage {
    EvidenceValidation,
    SemanticSignatureDerivation,
    CallableMaterialization,
    EffectPreparation,
    CallableResolution,
    EndpointResolution,
    Finalization,
}

/// Structured failure from the canonical target-independent audit driver.
#[derive(Debug, thiserror::Error)]
#[error("effect-audit pipeline failed during {stage:?}: {detail}")]
pub struct EffectAuditPipelineError {
    stage: EffectAuditPipelineStage,
    detail: String,
}

impl EffectAuditPipelineError {
    fn at(stage: EffectAuditPipelineStage, error: impl fmt::Display) -> Self {
        Self {
            stage,
            detail: format!("{error:#}"),
        }
    }

    pub fn stage(&self) -> EffectAuditPipelineStage {
        self.stage
    }
}

/// Public, immutable result of the currently complete semantic pipeline.
///
/// Its proof-bearing payload remains sealed inside the compiler. The stable
/// identities and bounded census are observable without exposing raw tables or
/// an optimizer-opening capability.
///
/// The physical regression driver is not part of an external non-test build:
///
/// ```compile_fail
/// // EA4C_FIREWALL_BACKEND_REGRESSION_PIPELINE
/// use Loom::compiler::pipeline::BackendRegressionPipeline;
/// ```
///
/// Callable materialization cannot be opened directly for optimization:
///
/// ```compile_fail
/// // EA4C_FIREWALL_OPEN_FOR_OPTIMIZATION
/// use Loom::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram;
/// fn bypass(program: CallableMaterializedMonoCatProgram) {
///     let _ = program.open_for_optimization();
/// }
/// ```
///
/// The old linker-to-LIR routes do not exist for external consumers:
///
/// ```compile_fail
/// // EA4C_FIREWALL_OLD_LINKER_LIR_ROUTE
/// use Loom::compiler::linker::Linker;
/// use Loom::compiler::pipeline::CompilationSession;
/// fn bypass() {
///     let _ = Linker::new().link_compilation("fixture.loom", &CompilationSession::host_default());
/// }
/// ```
///
/// Layout translation is test-only:
///
/// ```compile_fail
/// // EA4C_FIREWALL_LAYOUT_TRANSLATOR
/// use Loom::compiler::layout_translator::translate;
/// ```
///
/// The raw materialized-to-optimizer entry is test-only under every feature:
///
/// ```compile_fail
/// // EA4C_FIREWALL_RAW_OPTIMIZER_ENTRY
/// use Loom::compiler::categorical_egraph::optimize_categorical_module;
/// ```
///
/// Physical regression fixtures are private and test-only:
///
/// ```compile_fail
/// // EA4C_FIREWALL_PRIVATE_BACKEND_FIXTURES
/// use Loom::compiler::backend_regression::native_jit;
/// ```
#[must_use]
#[derive(Debug)]
pub struct EffectAuditedCompilation {
    audited: EffectAuditedMonoCatProgram,
}

impl EffectAuditedCompilation {
    pub fn program_identity_bytes(&self) -> &[u8] {
        self.audited.program_identity_bytes()
    }

    pub fn evidence_manifest_bytes(&self) -> &[u8] {
        self.audited.evidence_manifest_bytes()
    }

    pub fn completed_component_count(&self) -> usize {
        self.audited.completed_component_count()
    }

    pub fn definition_binding_count(&self) -> usize {
        self.audited.definition_binding_count()
    }

    pub fn final_record_count(&self) -> usize {
        self.audited.final_record_count()
    }

    pub fn readiness_counts(&self) -> &[usize; 12] {
        self.audited.readiness_counts()
    }

    pub fn aggregate_work(&self) -> usize {
        self.audited.aggregate_work()
    }

    /// Runs the prototype usage-lattice audit over the exact predecessor this
    /// effect audit sealed, without consuming the result.
    pub fn usage_report(
        &self,
    ) -> Result<crate::compiler::usage_lattice::UsageAuditReport, crate::compiler::usage_lattice::UsageLinearityRefusal>
    {
        self.usage_report_with_policy(crate::compiler::usage_lattice::ProtocolGuaranteePolicy::RequiredFlags)
    }

    /// The same audit under an explicit protocol-guarantee policy (census).
    pub fn usage_report_with_policy(
        &self,
        policy: crate::compiler::usage_lattice::ProtocolGuaranteePolicy,
    ) -> Result<crate::compiler::usage_lattice::UsageAuditReport, crate::compiler::usage_lattice::UsageLinearityRefusal>
    {
        let predecessor = self.audited.usage_predecessor();
        crate::compiler::usage_lattice::audit_module(
            predecessor.module(),
            predecessor.structures(),
            predecessor.callable_topology(),
            policy,
        )
    }

    #[cfg(test)]
    pub(crate) fn debug_predecessor(
        &self,
    ) -> &crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram {
        self.audited.usage_predecessor()
    }

    /// The UsageLinearityAudit position (TARGET-PIPE-009): consumes the
    /// effect-audited compilation. The accepted result is qualified to the
    /// prototype profile and cannot authorize target signing; production
    /// lowering keeps its `UsageLinearityAuditUnavailable` stop.
    pub fn audit_usage_lattice(self) -> Result<LatticeUsageAuditedCompilation, LatticeUsageAuditRefused> {
        match self.usage_report() {
            Ok(report) => Ok(LatticeUsageAuditedCompilation {
                effect_audited: self,
                report,
            }),
            Err(refusal) => Err(LatticeUsageAuditRefused {
                effect_audited: self,
                refusal,
            }),
        }
    }
}

/// A usage-audited compilation qualified to
/// [`crate::compiler::usage_lattice::USAGE_PROFILE_IDENTITY`]. It has no
/// conversion to target signing or lowering.
#[must_use]
#[derive(Debug)]
pub struct LatticeUsageAuditedCompilation {
    effect_audited: EffectAuditedCompilation,
    report: crate::compiler::usage_lattice::UsageAuditReport,
}

impl LatticeUsageAuditedCompilation {
    pub fn report(&self) -> &crate::compiler::usage_lattice::UsageAuditReport {
        &self.report
    }

    pub fn effect_audited(&self) -> &EffectAuditedCompilation {
        &self.effect_audited
    }
}

/// A refused usage audit, retaining the completed effect-audit result.
#[derive(Debug)]
pub struct LatticeUsageAuditRefused {
    effect_audited: EffectAuditedCompilation,
    refusal: crate::compiler::usage_lattice::UsageLinearityRefusal,
}

impl LatticeUsageAuditRefused {
    pub fn refusal(&self) -> &crate::compiler::usage_lattice::UsageLinearityRefusal {
        &self.refusal
    }

    pub fn effect_audited(&self) -> &EffectAuditedCompilation {
        &self.effect_audited
    }
}

/// SPIKE (throwaway branch `cloud/first-native-run-spike-1`): the result of the
/// spike UsageLinearity audit. It owns the exact EffectAudited result it
/// audited, and its claim is qualified to `SPIKE_USAGE_PROFILE` alone.
#[must_use]
#[derive(Debug)]
pub struct UsageAuditedCompilation {
    effect_audited: EffectAuditedCompilation,
    report: UsageSpikeReport,
}

impl UsageAuditedCompilation {
    pub fn report(&self) -> &UsageSpikeReport {
        &self.report
    }

    pub fn effect_audited(&self) -> &EffectAuditedCompilation {
        &self.effect_audited
    }
}

/// SPIKE: a refusal hands back the untouched EffectAudited result.
#[derive(Debug)]
pub struct UsageAuditRefusal {
    pub effect_audited: EffectAuditedCompilation,
    pub refusal: UsageSpikeRefusal,
}

/// Sole production driver from monomorphized structure to final effect audit.
pub struct EffectAuditPipeline;

impl EffectAuditPipeline {
    pub fn run(
        program: MonomorphizedMonoCatProgram,
    ) -> Result<EffectAuditedCompilation, EffectAuditPipelineError> {
        let erased = EvidenceErasedMonoCatProgram::validate(program).map_err(|error| {
            EffectAuditPipelineError::at(EffectAuditPipelineStage::EvidenceValidation, error)
        })?;
        let typed = crate::compiler::semantic_signature::derive(erased).map_err(|error| {
            EffectAuditPipelineError::at(
                EffectAuditPipelineStage::SemanticSignatureDerivation,
                error,
            )
        })?;
        Self::finish_typed(typed)
    }

    fn finish_typed(
        typed: crate::compiler::mono_cat_phase::SemanticallyTypedMonoCatProgram,
    ) -> Result<EffectAuditedCompilation, EffectAuditPipelineError> {
        #[cfg(test)]
        let _g2_span =
            crate::compiler::backend_regression::cap_attrib::span("pipeline:effect-audit", 0);
        let materialized =
            crate::compiler::callable_materialization::CallableMaterialization::run(typed)
                .map_err(|error| {
                    EffectAuditPipelineError::at(
                        EffectAuditPipelineStage::CallableMaterialization,
                        error,
                    )
                })?;
        let preparation = EffectAuditPreparationSession::begin(
            materialized,
            EffectAuditPreparationBudgets::default(),
        )
        .map_err(|error| {
            EffectAuditPipelineError::at(EffectAuditPipelineStage::EffectPreparation, error)
        })?;
        let outcome = preparation.resolve().map_err(|error| {
            EffectAuditPipelineError::at(EffectAuditPipelineStage::EffectPreparation, error)
        })?;
        let ea3d = resolve_ea3d_outcome(outcome).map_err(|error| {
            EffectAuditPipelineError::at(EffectAuditPipelineStage::CallableResolution, error)
        })?;
        let ea3e = resolve_ea3e(ea3d).map_err(|error| {
            EffectAuditPipelineError::at(EffectAuditPipelineStage::EndpointResolution, error)
        })?;
        let audited = EffectAuditFinalization::run(ea3e).map_err(|error| {
            EffectAuditPipelineError::at(EffectAuditPipelineStage::Finalization, error)
        })?;
        Ok(EffectAuditedCompilation { audited })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompilerPipelineStage {
    EvidenceValidation,
    SemanticSignatureDerivation,
    CallableMaterialization,
    EffectAudit,
    UsageLinearityAudit,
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

    #[error("Effect audit failed")]
    EffectAudit(#[source] EffectAuditPipelineError),

    #[error("UsageLinearity audit is not implemented; compilation stopped after EffectAudited")]
    UsageLinearityAuditUnavailable {
        effect_audited: EffectAuditedCompilation,
    },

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
            Self::EffectAudit(_) => CompilerPipelineStage::EffectAudit,
            Self::UsageLinearityAuditUnavailable { .. } => {
                CompilerPipelineStage::UsageLinearityAudit
            }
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

impl CompilerPipelineError {
    pub fn effect_audited(&self) -> Option<&EffectAuditedCompilation> {
        match self {
            Self::UsageLinearityAuditUnavailable { effect_audited } => Some(effect_audited),
            _ => None,
        }
    }

    pub fn into_effect_audited(self) -> Option<EffectAuditedCompilation> {
        match self {
            Self::UsageLinearityAuditUnavailable { effect_audited } => Some(effect_audited),
            _ => None,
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
    usage_policy: ProtocolGuaranteePolicy,
}

impl<'session> CompilerPipeline<'session> {
    pub fn new(session: &'session CompilationSession) -> Self {
        Self {
            session,
            usage_policy: ProtocolGuaranteePolicy::RequiredFlags,
        }
    }

    /// LATTICE ROUTE (throwaway): selects the usage-lattice audit's protocol
    /// guarantee policy. The default is today's record.
    pub fn with_usage_policy(mut self, policy: ProtocolGuaranteePolicy) -> Self {
        self.usage_policy = policy;
        self
    }

    /// Executes the canonical target-independent semantic chain and stops at
    /// the final EffectAudited authority boundary.
    pub fn audit_effects(
        &self,
        program: MonomorphizedMonoCatProgram,
    ) -> Result<EffectAuditedCompilation, CompilerPipelineError> {
        EffectAuditPipeline::run(program).map_err(CompilerPipelineError::EffectAudit)
    }

    /// SPIKE: runs the spike UsageLinearity audit on one EffectAudited result.
    /// It admits only its narrow profile and refuses everything else.
    pub fn audit_usage(
        &self,
        effect_audited: EffectAuditedCompilation,
    ) -> Result<UsageAuditedCompilation, UsageAuditRefusal> {
        // LATTICE ROUTE: the usage-lattice audit replaces the spike's audit.
        match effect_audited.usage_report_with_policy(self.usage_policy) {
            Ok(report) => Ok(UsageAuditedCompilation {
                effect_audited,
                report,
            }),
            Err(refusal) => Err(UsageAuditRefusal {
                effect_audited,
                refusal,
            }),
        }
    }

    /// SPIKE: EffectAudit, then the spike UsageLinearity audit, then the
    /// usage-audited lowering. A refused program stops exactly as before, with
    /// `UsageLinearityAuditUnavailable` and its EffectAudited result retained.
    pub fn lower_to_lir(
        &self,
        program: MonomorphizedMonoCatProgram,
    ) -> Result<LoweredCompilation, CompilerPipelineError> {
        let effect_audited = self.audit_effects(program)?;
        match self.audit_usage(effect_audited) {
            Ok(usage_audited) => self.lower_usage_audited(usage_audited),
            Err(refused) => Err(CompilerPipelineError::UsageLinearityAuditUnavailable {
                effect_audited: refused.effect_audited,
            }),
        }
    }

    /// SPIKE: the ordinary downstream chain, entered only from a usage-audited
    /// result: the O0 OriginalRetained optimization boundary, target signing,
    /// representation classification and SSA lowering. No check is skipped;
    /// each stage runs its own validation exactly as on the test route.
    pub fn lower_usage_audited(
        &self,
        usage_audited: UsageAuditedCompilation,
    ) -> Result<LoweredCompilation, CompilerPipelineError> {
        if self.session.categorical_egraph_config().enabled {
            return Err(CompilerPipelineError::Optimization(
                EGraphIntegrationError::Internal(
                    "SPIKE: the public route supports only the O0 OriginalRetained disposition"
                        .into(),
                ),
            ));
        }
        // The exact program the audit admitted, read from the owned,
        // immutable EffectAudited authority.
        let materialized = usage_audited
            .effect_audited
            .audited
            .usage_spike_retained_materialized()
            .clone();
        let optimized = crate::compiler::categorical_egraph::retain_original_for_target(
            materialized,
            self.session.selected_target().clone(),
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

    #[cfg(test)]
    pub(crate) fn lower_to_lir_for_backend_regression(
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

/// In-crate-only driver for regression tests of physical mechanisms that were
/// implemented before UsageLinearity. It is absent from non-test builds and
/// cannot publish production authority.
#[cfg(test)]
pub(crate) struct BackendRegressionPipeline<'session> {
    production: CompilerPipeline<'session>,
}

#[cfg(test)]
impl<'session> BackendRegressionPipeline<'session> {
    pub(crate) fn new(session: &'session CompilationSession) -> Self {
        Self {
            production: CompilerPipeline::new(session),
        }
    }

    pub(crate) fn lower_to_lir(
        &self,
        program: MonomorphizedMonoCatProgram,
    ) -> Result<LoweredCompilation, CompilerPipelineError> {
        self.production.lower_to_lir_for_backend_regression(program)
    }

    pub(crate) fn compile_to_backend_legal(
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

    pub(crate) fn compile_jit(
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
    use std::sync::atomic::{AtomicU64, Ordering};

    struct SourceFixture {
        directory: std::path::PathBuf,
        source: std::path::PathBuf,
    }

    impl SourceFixture {
        fn identity() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let directory = std::env::temp_dir().join(format!(
                "loom_ea4c_pipeline_{}_{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(&directory).unwrap();
            let source = directory.join("main.loom");
            std::fs::write(&source, "fn{main, {}, 42}").unwrap();
            Self { directory, source }
        }

        fn program(&self) -> MonomorphizedMonoCatProgram {
            crate::compiler::linker::Linker::new()
                .link_unclassified(self.source.to_str().unwrap())
                .unwrap()
        }

        fn program_with_source_authority(&self) -> MonomorphizedMonoCatProgram {
            let context = crate::pcg::source_identity::SourceCompilationIdentityContextV1::new(
                vec!["LoomRegression".into()],
                vec!["Main".into()],
                Vec::new(),
            )
            .unwrap();
            crate::compiler::linker::Linker::new()
                .link_unclassified_with_source_identity(self.source.to_str().unwrap(), context)
                .unwrap()
        }
    }

    impl Drop for SourceFixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.directory);
        }
    }

    type CompilerPipeline<'session> = super::BackendRegressionPipeline<'session>;

    fn textual_root_length_boundaries(base: usize) -> Option<[usize; 6]> {
        let lower = base.checked_add(1)?;
        let first = lower.checked_add((258 - lower % 256) % 256)?;
        Some([
            first.checked_sub(1)?,
            first,
            first.checked_add(1)?,
            first.checked_add(255)?,
            first.checked_add(256)?,
            first.checked_add(257)?,
        ])
    }

    #[test]
    fn ei77_textual_root_boundaries_are_reachable_and_checked() {
        assert_eq!(
            textual_root_length_boundaries(257),
            Some([257, 258, 259, 513, 514, 515])
        );
        assert_eq!(
            textual_root_length_boundaries(300),
            Some([513, 514, 515, 769, 770, 771])
        );
        assert_eq!(textual_root_length_boundaries(usize::MAX), None);
        assert_eq!(textual_root_length_boundaries(usize::MAX - 257), None);
        for base in 0..1024 {
            let lengths = textual_root_length_boundaries(base).unwrap();
            assert!(lengths[0] >= base);
            assert_eq!(lengths.map(|n| n % 256), [1, 2, 3, 1, 2, 3]);
            assert_eq!(lengths[3] - lengths[0], 256);
            assert!(lengths.windows(2).all(|pair| pair[0] < pair[1]));
        }
    }

    #[test]
    fn ei76_textual_forward_call_accepts_ambiguous_root_lengths_and_neighbors() {
        let fixture = SourceFixture::identity();
        let write_source = |relay: &str| {
            std::fs::write(
                &fixture.source,
                format!(
                    "fn{{main, {{x}}, {relay}{{x}}}}\n\
                     fn{{{relay}, {{x}}, forward_target{{x, 2}}}}\n\
                     fn{{forward_target, {{a, b}}, add{{a, b}}}}\n"
                ),
            )
            .unwrap();
        };
        let invoking_census = |relay: &str| {
            let erased = EvidenceErasedMonoCatProgram::validate(fixture.program()).unwrap();
            let typed = crate::compiler::semantic_signature::derive(erased).unwrap();
            let source =
                crate::compiler::callable_materialization::CallableMaterialization::run(typed)
                    .unwrap();
            // Fixture selection only: production authority still uses exact definition IDs.
            let (_, initializer) = source
                .module()
                .definitions
                .iter()
                .find(|(_, definition)| definition.name == relay)
                .unwrap();
            // The initializer constructs the body closure; the exact closure
            // DefId, not the initializer, owns forward_target{x, 2}.
            let MonoCatNode::CatCurry { func: owner, .. } =
                source.module().graph.nodes[initializer.root]
            else {
                panic!("relay initializer does not construct its body closure");
            };
            assert_eq!(
                source
                    .callable_topology()
                    .call_sites()
                    .values()
                    .filter(|site| site.owner_definition == owner)
                    .count(),
                1,
                "relay body closure must own the fixture's one forward invocation"
            );
            let length = source
                .callable_topology()
                .canonical_definition_identity(owner)
                .unwrap()
                .canonical_bytes()
                .len();
            (length, source.module().definitions.len())
        };
        write_source("r");
        let (base_length, base_definitions) = invoking_census("r");
        let lengths = textual_root_length_boundaries(base_length)
            .expect("reachable owner-relative root boundaries without overflow");
        for length in lengths {
            let relay = format!("r{}", "x".repeat(length.checked_sub(base_length).unwrap()));
            write_source(&relay);
            let (actual_length, definitions) = invoking_census(&relay);
            assert_eq!(actual_length, length);
            assert_eq!(definitions, base_definitions);
            // Acquire again: do not publish a mutated materialized owner.
            let finalized = EffectAuditPipeline::run(fixture.program()).unwrap();
            assert_eq!(finalized.definition_binding_count(), definitions);
            if length % 256 == 2 {
                finalized
                    .audited
                    .ei77_check_detached_pool_excludes_ambiguous_definitions_for_test();
            }
            println!(
                "EI76_TEXTUAL invoking_identity_length={length} residue={} definitions={definitions} finalization=PASS",
                length % 256
            );
        }
    }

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
    fn effect_audit_pipeline_is_target_independent() {
        let fixture = SourceFixture::identity();
        let host = SelectedTarget::bootstrap_host();
        let synthetic = SelectedTarget::new(
            TargetTriple("synthetic-ea4c-target-independence".into()),
            host.layout().clone(),
            host.default_calling_convention(),
        )
        .unwrap();
        let host = super::CompilerPipeline::new(&disabled_session(host))
            .audit_effects(fixture.program())
            .unwrap();
        let synthetic = super::CompilerPipeline::new(&disabled_session(synthetic))
            .audit_effects(fixture.program())
            .unwrap();
        assert_eq!(
            host.program_identity_bytes(),
            synthetic.program_identity_bytes()
        );
        assert_eq!(
            host.evidence_manifest_bytes(),
            synthetic.evidence_manifest_bytes()
        );
    }

    #[test]
    fn private_v5_usage_shadow_preserves_effect_audit_and_cutoff_authority() {
        let fixture = SourceFixture::identity();
        let session = disabled_session(SelectedTarget::bootstrap_host());
        let baseline = super::CompilerPipeline::new(&session)
            .audit_effects(fixture.program())
            .unwrap();

        let erased = EvidenceErasedMonoCatProgram::validate(fixture.program()).unwrap();
        let typed = crate::compiler::semantic_signature::derive(erased).unwrap();
        let materialized =
            crate::compiler::callable_materialization::CallableMaterialization::run(typed).unwrap();
        crate::compiler::callable_materialization::validate_private_v5_usage_authority_shadow(
            &materialized,
        )
        .unwrap();

        let after = super::CompilerPipeline::new(&session)
            .audit_effects(fixture.program())
            .unwrap();
        assert_eq!(
            baseline.program_identity_bytes(),
            after.program_identity_bytes()
        );
        assert_eq!(
            baseline.evidence_manifest_bytes(),
            after.evidence_manifest_bytes()
        );
        assert_eq!(
            baseline.completed_component_count(),
            after.completed_component_count()
        );
        assert_eq!(
            baseline.definition_binding_count(),
            after.definition_binding_count()
        );
        assert_eq!(baseline.final_record_count(), after.final_record_count());
        assert_eq!(baseline.readiness_counts(), after.readiness_counts());
        assert_eq!(baseline.aggregate_work(), after.aggregate_work());

        let cutoff = match super::CompilerPipeline::new(&session).lower_to_lir(fixture.program()) {
            Ok(_) => panic!("private V5 shadow must not reopen production LIR"),
            Err(error) => error,
        };
        assert_eq!(cutoff.stage(), CompilerPipelineStage::UsageLinearityAudit);
        let cutoff_audit = cutoff.into_effect_audited().unwrap();
        assert_eq!(
            baseline.program_identity_bytes(),
            cutoff_audit.program_identity_bytes()
        );
        assert_eq!(
            baseline.evidence_manifest_bytes(),
            cutoff_audit.evidence_manifest_bytes()
        );
    }

    #[test]
    fn private_i2pa_validation_preserves_production_v4_and_effect_audit_authority() {
        let fixture = SourceFixture::identity();
        let baseline = EffectAuditPipeline::run(fixture.program_with_source_authority()).unwrap();

        let erased =
            EvidenceErasedMonoCatProgram::validate(fixture.program_with_source_authority())
                .unwrap();
        let typed = crate::compiler::semantic_signature::derive(erased).unwrap();
        assert!(typed.module().has_source_declaration_authority());
        assert!(typed.module().callable_topology.is_none());
        let typed =
            crate::compiler::callable_materialization::production_i2pa_roundtrip_for_test(typed)
                .unwrap();
        assert!(typed.module().has_source_declaration_authority());
        assert!(typed.module().callable_topology.is_none());
        let after = EffectAuditPipeline::finish_typed(typed).unwrap();

        assert_eq!(
            baseline.program_identity_bytes(),
            after.program_identity_bytes()
        );
        assert_eq!(
            baseline.evidence_manifest_bytes(),
            after.evidence_manifest_bytes()
        );
        assert_eq!(
            baseline.completed_component_count(),
            after.completed_component_count()
        );
        assert_eq!(
            baseline.definition_binding_count(),
            after.definition_binding_count()
        );
        assert_eq!(baseline.final_record_count(), after.final_record_count());
        assert_eq!(baseline.readiness_counts(), after.readiness_counts());
        assert_eq!(baseline.aggregate_work(), after.aggregate_work());
    }

    #[test]
    fn production_lir_request_returns_completed_effect_audit() {
        let fixture = SourceFixture::identity();
        let session = disabled_session(SelectedTarget::bootstrap_host());
        let error = match super::CompilerPipeline::new(&session).lower_to_lir(fixture.program()) {
            Ok(_) => panic!("production LIR must stop after EffectAudited"),
            Err(error) => error,
        };
        assert_eq!(
            error.stage(),
            CompilerPipelineStage::UsageLinearityAudit,
            "{error:?}"
        );
        let audited = error.into_effect_audited().unwrap();
        assert!(!audited.program_identity_bytes().is_empty());
        assert!(!audited.evidence_manifest_bytes().is_empty());
    }

    #[test]
    fn production_backend_and_jit_requests_cannot_bypass_usage_linearity() {
        let fixture = SourceFixture::identity();
        let session = disabled_session(SelectedTarget::bootstrap_host());
        let backend = super::CompilerPipeline::new(&session)
            .compile_to_backend_legal(fixture.program())
            .unwrap_err();
        assert_eq!(backend.stage(), BackendPipelineStage::MonoCatToLir);
        assert!(matches!(
            backend,
            BackendCompilationPipelineError::MonoCatToLir(
                CompilerPipelineError::UsageLinearityAuditUnavailable { .. }
            )
        ));

        let native = super::CompilerPipeline::new(&session)
            .compile_jit(fixture.program())
            .unwrap_err();
        assert_eq!(native.stage(), NativeCompilerPipelineStage::MonoCatToLir);
        assert!(matches!(
            native,
            NativeCompilerPipelineError::BackendLegal(
                BackendCompilationPipelineError::MonoCatToLir(
                    CompilerPipelineError::UsageLinearityAuditUnavailable { .. }
                )
            )
        ));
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

        let native_driver = source
            .split_once("/// Runs the canonical lower/validate/legalize chain")
            .unwrap()
            .1
            .split_once("pub fn compile_jit(")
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

        let audit_driver = source
            .split_once("impl EffectAuditPipeline {")
            .unwrap()
            .1
            .split_once("\n}\n\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum CompilerPipelineStage")
            .unwrap()
            .0;
        let phases = [
            "EvidenceErasedMonoCatProgram::validate",
            "semantic_signature::derive",
            "CallableMaterialization::run",
            "EffectAuditPreparationSession::begin",
            ".resolve()",
            "resolve_ea3d_outcome",
            "resolve_ea3e",
            "EffectAuditFinalization::run",
        ];
        let mut cursor = 0;
        for phase in phases {
            let position = audit_driver[cursor..]
                .find(phase)
                .expect("phase in canonical driver");
            cursor += position + phase.len();
            assert_eq!(audit_driver.matches(phase).count(), 1);
        }
        for forbidden in [
            "SelectedTarget",
            "optimize_categorical_module_for_target",
            "TargetSignedMonoCatProgram",
            "RepresentationClassifier",
            "SSALowerer",
            "LirModule",
            "native_jit",
            "bootstrap_host",
        ] {
            assert!(!audit_driver.contains(forbidden), "{forbidden}");
        }

        let lower = source
            .split_once("pub fn lower_to_lir(")
            .unwrap()
            .1
            .split_once("\n    }")
            .unwrap()
            .0;
        assert_eq!(lower.matches("self.audit_effects(program)").count(), 1);
        assert_eq!(
            lower
                .matches("CompilerPipelineError::UsageLinearityAuditUnavailable")
                .count(),
            1
        );
        for forbidden in [
            "optimize_categorical_module_for_target",
            "TargetSignedMonoCatProgram",
            "RepresentationClassifier",
            "SSALowerer",
            "LirModule",
        ] {
            assert!(!lower.contains(forbidden), "{forbidden}");
        }

        let linker = include_str!("linker.rs");
        assert_eq!(linker.matches("pub fn link_effect_audited(").count(), 1);
        let canonical_link = linker
            .split_once("pub fn link_effect_audited(")
            .unwrap()
            .1
            .split_once("\n    }")
            .unwrap()
            .0;
        assert_eq!(canonical_link.matches("self.link_unclassified(").count(), 1);
        assert_eq!(
            canonical_link.matches("EffectAuditPipeline::run(").count(),
            1
        );
        for forbidden in [
            "CompilerPipeline::new",
            "lower_to_lir",
            "optimize_categorical_module_for_target",
            "RepresentationClassifier",
            "SSALowerer",
            "LirModule",
        ] {
            assert!(!canonical_link.contains(forbidden), "{forbidden}");
        }
        for legacy in ["fn link(", "fn link_for_target(", "fn link_compilation("] {
            let prefix = linker.split_once(legacy).unwrap().0;
            assert!(prefix.ends_with("#[cfg(test)]\n    pub(crate) "));
        }

        let translator = include_str!("layout_translator.rs");
        assert!(translator.starts_with("#![cfg(test)]"));

        let optimizer = include_str!("categorical_egraph.rs");
        assert!(
            optimizer
                .contains("#[cfg(test)]\npub(crate) fn optimize_categorical_module_for_target(")
        );
        assert!(!optimizer.contains("pub fn optimize_categorical_module_for_target("));

        let phases = include_str!("mono_cat_phase.rs");
        assert!(phases.contains("#[cfg(test)]\n    pub(crate) fn open_for_optimization("));
    }

    // F-PRE closes the previously observed Iterate authority refusal. Both
    // subjects must reach the existing UsageLinearity stop; neither publishes LIR.
    #[test]
    fn n1_unary_countdown_production_boundary_without_match() {
        use crate::pcg::source_entry::SourceEntryRealizationV1;
        use crate::pcg::source_identity::independently_validate_module_source_authority;

        std::thread::Builder::new()
            .name("n1_countdown_production_boundary".into())
            .stack_size(64 * 1024 * 1024)
            .spawn(|| {
                let subjects = [
                    (
                        "nonrecursive",
                        false,
                        "fn{main, {}, countdown{2}}\nfn{countdown, {n}, if{eq{n, 0}, 0, sub{n, 1}}}\n",
                        "e02b4898e43daed09b8320166c27d15e09f8dd3d9a265a6fd4630c27a561012f",
                    ),
                    (
                        "recursive",
                        true,
                        "fn{main, {}, countdown{2}}\nfn{countdown, {n}, if{eq{n, 0}, 0, countdown{sub{n, 1}}}}\n",
                        "9ea3ccc064371f248237396306474cc7550dd957a20883cb569ae2f6268c4168",
                    ),
                ];
                assert_eq!(subjects.len(), 2);
                for (label, recursive, text, fixture_sha256) in subjects {
                    let fixture = SourceFixture::identity();
                    std::fs::write(&fixture.source, text.as_bytes()).unwrap();
                    assert_eq!(std::fs::read(&fixture.source).unwrap(), text.as_bytes());
                    // Fresh linked owner per subject; no sealed owner clone.
                    let program = fixture.program_with_source_authority();
                    assert_eq!(std::fs::read(&fixture.source).unwrap(), text.as_bytes());
                    independently_validate_module_source_authority(program.module()).unwrap();
                    assert!(program.module().source_identity_context.is_some());
                    let unary_iterate_entries = program
                        .module()
                        .source_entries
                        .values()
                        .filter(|entry| {
                            entry.realization == SourceEntryRealizationV1::SaturatedUnaryIterate
                        })
                        .count();
                    let iterate_nodes = program
                        .module()
                        .graph
                        .nodes
                        .values()
                        .filter(|node| matches!(node, MonoCatNode::CatIterate { .. }))
                        .count();
                    let tail_transfers = program.module().source_tail_transfers.len();
                    println!(
                        "N1_COUNTDOWN_SOURCE {}",
                        serde_json::json!({
                            "case": label,
                            "fixture_sha256": fixture_sha256,
                            "stage": "Monomorphized",
                            "unary_iterate_entries": unary_iterate_entries,
                            "iterate_nodes": iterate_nodes,
                            "tail_transfers": tail_transfers,
                            "text": text,
                        })
                    );
                    let expected_iterates = usize::from(recursive);
                    assert_eq!(unary_iterate_entries, expected_iterates, "{label}");
                    assert_eq!(iterate_nodes, expected_iterates, "{label}");
                    assert_eq!(tail_transfers, expected_iterates, "{label}");
                    let session = disabled_session(SelectedTarget::bootstrap_host());
                    // This tests the real production driver, despite the existing
                    // module-local CompilerPipeline alias naming the test driver.
                    let error = match super::CompilerPipeline::new(&session).lower_to_lir(program) {
                        Ok(_) => panic!("{label}: production unexpectedly published LIR"),
                        Err(error) => error,
                    };
                    let (inner_stage, inner_detail) = match &error {
                        CompilerPipelineError::EffectAudit(inner) => (
                            Some(format!("{:?}", inner.stage())),
                            Some(inner.detail.as_str()),
                        ),
                        _ => (None, None),
                    };
                    // Emit the actual refusal before any assertion can fail.
                    println!(
                        "N1_COUNTDOWN_OBSERVATION {}",
                        serde_json::json!({
                            "case": label,
                            "fixture_sha256": fixture_sha256,
                            "outer_stage": format!("{:?}", error.stage()),
                            "inner_stage": inner_stage,
                            "inner_detail": inner_detail,
                            "display": error.to_string(),
                            "lir_published": false,
                            "native_execution": false,
                        })
                    );
                    let observation = match &error {
                        CompilerPipelineError::UsageLinearityAuditUnavailable { effect_audited } => {
                            assert_eq!(error.stage(), CompilerPipelineStage::UsageLinearityAudit);
                            assert!(!effect_audited.program_identity_bytes().is_empty());
                            assert!(!effect_audited.evidence_manifest_bytes().is_empty());
                            "usage_linearity_cutoff_effect_audit_retained"
                        }
                        _ => panic!("{label}: unrelated production failure: {error:?}"),
                    };
                    println!(
                        "N1_COUNTDOWN_CLASSIFICATION {}",
                        serde_json::json!({
                            "case": label,
                            "fixture_sha256": fixture_sha256,
                            "observation": observation,
                            "diagnostic_only": true,
                            "production_completion": false,
                        })
                    );
                }
            })
            .unwrap()
            .join()
            .unwrap();
    }
}
