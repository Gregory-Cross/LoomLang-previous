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
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::module::LirModule;
use crate::lir::validated::OwnershipValidatedLirModule;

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

    pub fn categorical_egraph_config(&self) -> &CategoricalEGraphConfig {
        &self.categorical_egraph_config
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompilerPipelineStage {
    EvidenceValidation,
    SemanticSignatureDerivation,
    CategoricalOptimization,
    TargetSigning,
    RepresentationClassification,
    SsaLowering,
    FinalTargetVerification,
}

#[derive(Debug, thiserror::Error)]
pub enum CompilerPipelineError {
    #[error("Static evidence erasure boundary failed")]
    Evidence(#[source] EvidenceError),

    #[error("Semantic signature derivation failed")]
    SemanticSignature(#[source] anyhow::Error),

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
        let optimized = optimize_categorical_module_for_target(
            typed,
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
        let lowered = CompilerPipeline::new(&session)
            .lower_to_lir(empty_program())
            .unwrap();
        assert_eq!(
            lowered.optimization_reports().disposition(),
            EGraphOptimizationDisposition::Executed
        );
        assert_eq!(lowered.selected_target(), session.selected_target());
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
            .lower_to_lir(empty_program())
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
        assert!(!source.contains(concat!("fn lir_", "mut")));
        assert!(!source.contains(concat!("fn validated_lir_", "mut")));
        assert!(!source.contains(concat!("fn into_", "parts")));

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
