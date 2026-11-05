use crate::pcg::module::MonoCatModule;
use crate::structure_graph::StructureGraph;

/// Compiler-private payload shared by the implemented MonoCat typestates.
///
/// The module and its structure authority always move together. Constructing
/// or opening this payload requires a pass-specific capability; unrelated
/// compiler modules cannot split it and republish a later proof state.
#[derive(Clone)]
pub(crate) struct MonoCatArtifact {
    module: MonoCatModule,
    structures: StructureGraph,
}

impl MonoCatArtifact {
    fn new(module: MonoCatModule, structures: StructureGraph) -> Self {
        Self { module, structures }
    }

    pub(crate) fn module(&self) -> &MonoCatModule {
        &self.module
    }

    pub(crate) fn structures(&self) -> &StructureGraph {
        &self.structures
    }

    pub(crate) fn after_optimization(
        module: MonoCatModule,
        structures: StructureGraph,
        _certificate: crate::compiler::categorical_egraph::OptimizationCompletionCertificate,
    ) -> Self {
        Self::new(module, structures)
    }

    #[cfg(feature = "categorical-egraph-pilot")]
    pub(crate) fn after_candidate_validation(
        module: MonoCatModule,
        structures: StructureGraph,
        _certificate: crate::compiler::categorical_egraph::CandidateValidationCertificate,
    ) -> Self {
        Self::new(module, structures)
    }

    pub(crate) fn open_for_classification(
        self,
        _access: crate::compiler::representation_classifier::ClassificationPayloadAccess,
    ) -> (MonoCatModule, StructureGraph) {
        (self.module, self.structures)
    }
}

macro_rules! readonly_accessors {
    ($name:ident) => {
        impl $name {
            pub fn module(&self) -> &MonoCatModule {
                self.artifact.module()
            }

            pub fn structures(&self) -> &StructureGraph {
                self.artifact.structures()
            }
        }
    };
}

#[derive(Clone)]
pub struct MonomorphizedMonoCatProgram {
    artifact: MonoCatArtifact,
}

impl std::fmt::Debug for MonomorphizedMonoCatProgram {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MonomorphizedMonoCatProgram")
            .finish_non_exhaustive()
    }
}

readonly_accessors!(MonomorphizedMonoCatProgram);

impl MonomorphizedMonoCatProgram {
    /// Packages the earliest raw artifact. This establishes no evidence,
    /// semantic-signature, target, or representation proof.
    pub fn from_parts(module: MonoCatModule, structures: StructureGraph) -> Self {
        Self {
            artifact: MonoCatArtifact::new(module, structures),
        }
    }

    pub(crate) fn open_for_evidence_pass(
        self,
        _access: crate::compiler::evidence::EvidencePassAccess,
    ) -> (MonoCatModule, StructureGraph) {
        (self.artifact.module, self.artifact.structures)
    }
}

#[derive(Clone)]
pub struct EvidenceErasedMonoCatProgram {
    artifact: MonoCatArtifact,
}

impl std::fmt::Debug for EvidenceErasedMonoCatProgram {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EvidenceErasedMonoCatProgram")
            .finish_non_exhaustive()
    }
}

readonly_accessors!(EvidenceErasedMonoCatProgram);

impl EvidenceErasedMonoCatProgram {
    pub(crate) fn publish_validated(
        module: MonoCatModule,
        structures: StructureGraph,
        _certificate: crate::compiler::evidence::EvidenceValidationCertificate,
    ) -> Self {
        Self {
            artifact: MonoCatArtifact::new(module, structures),
        }
    }

    pub(crate) fn publish_rewritten(
        module: MonoCatModule,
        structures: StructureGraph,
        _certificate: crate::compiler::evidence::EvidenceRewriteCertificate,
    ) -> Self {
        Self {
            artifact: MonoCatArtifact::new(module, structures),
        }
    }

    pub(crate) fn open_for_semantic_pass(
        self,
        _access: crate::compiler::semantic_signature::SemanticPassAccess,
    ) -> (MonoCatModule, StructureGraph) {
        (self.artifact.module, self.artifact.structures)
    }
}

#[derive(Clone)]
pub struct SemanticallyTypedMonoCatProgram {
    artifact: MonoCatArtifact,
}

impl std::fmt::Debug for SemanticallyTypedMonoCatProgram {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SemanticallyTypedMonoCatProgram")
            .finish_non_exhaustive()
    }
}

readonly_accessors!(SemanticallyTypedMonoCatProgram);

impl SemanticallyTypedMonoCatProgram {
    /// Borrows the initializer's validated local entry, not callable authority.
    /// The view cannot outlive this sealed source or mutate its retained facts.
    pub(crate) fn initializer_entry(
        &self,
        definition: crate::pcg::ids::DefId,
    ) -> Option<crate::compiler::semantic_signature::ValidatedInitializerEntry<'_>> {
        crate::compiler::semantic_signature::validated_initializer_entry(self, definition)
    }

    pub(crate) fn publish_derived(
        module: MonoCatModule,
        structures: StructureGraph,
        _certificate: crate::compiler::semantic_signature::SemanticDerivationCertificate,
    ) -> Self {
        Self {
            artifact: MonoCatArtifact::new(module, structures),
        }
    }

    #[cfg(test)]
    pub(crate) fn publish_validated(
        module: MonoCatModule,
        structures: StructureGraph,
        _certificate: crate::compiler::semantic_signature::ExistingSemanticValidationCertificate,
    ) -> Self {
        Self {
            artifact: MonoCatArtifact::new(module, structures),
        }
    }

    pub(crate) fn open_for_callable_materialization(
        self,
        _access: crate::compiler::callable_materialization::CallableMaterializationAccess,
    ) -> (MonoCatModule, StructureGraph) {
        (self.artifact.module, self.artifact.structures)
    }

    pub(crate) fn restore_after_private_i2pa(
        module: MonoCatModule,
        structures: StructureGraph,
        _certificate: crate::compiler::callable_materialization::PrivateI2paSourceReturnCertificate,
    ) -> Self {
        Self {
            artifact: MonoCatArtifact::new(module, structures),
        }
    }
}

#[derive(Clone)]
pub struct CallableMaterializedMonoCatProgram {
    artifact: MonoCatArtifact,
}

impl std::fmt::Debug for CallableMaterializedMonoCatProgram {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CallableMaterializedMonoCatProgram")
            .finish_non_exhaustive()
    }
}

readonly_accessors!(CallableMaterializedMonoCatProgram);

impl CallableMaterializedMonoCatProgram {
    pub fn callable_topology(&self) -> &crate::pcg::callable_topology::CallableTopology {
        self.artifact
            .module()
            .callable_topology
            .as_ref()
            .expect("callable-materialized typestate must contain callable topology")
    }

    pub(crate) fn publish_materialized(
        module: MonoCatModule,
        structures: StructureGraph,
        _certificate: crate::compiler::callable_materialization::CallableMaterializationCertificate,
    ) -> Self {
        debug_assert!(module.callable_topology.is_some());
        Self {
            artifact: MonoCatArtifact::new(module, structures),
        }
    }

    #[cfg(test)]
    pub(crate) fn open_for_optimization(
        self,
        _access: crate::compiler::categorical_egraph::OptimizationPassAccess,
    ) -> (MonoCatModule, StructureGraph) {
        (self.artifact.module, self.artifact.structures)
    }

    /// SPIKE (throwaway): the non-test opener for the O0 OriginalRetained
    /// boundary. Like `open_for_optimization`, it needs the optimizer's private
    /// pass-access token, so only `categorical_egraph` can call it.
    pub(crate) fn open_for_original_retention(
        self,
        _access: crate::compiler::categorical_egraph::OptimizationPassAccess,
    ) -> (MonoCatModule, StructureGraph) {
        (self.artifact.module, self.artifact.structures)
    }
}

#[cfg(test)]
mod authority_tests {
    #[test]
    fn initializer_entry_accessor_rechecks_test_only_source_tampering() {
        use super::{EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram};
        use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
        use crate::pcg::ids::MonoCatId;
        use crate::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
        use crate::pcg::mono_cat_node::MonoCatNode;
        use crate::structure_graph::StructureGraph;

        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(
            MonoCatNode::CatConstant("7".into()),
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let definition = module.definitions.push(MonoCatDefinition {
            name: "sealed_initializer".into(),
            kind: DefinitionKind::GlobalInitializer,
            user_parameter_count: 3,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        let source = crate::compiler::semantic_signature::derive(
            EvidenceErasedMonoCatProgram::validate(MonomorphizedMonoCatProgram::from_parts(
                module,
                StructureGraph::new(),
            ))
            .unwrap(),
        )
        .unwrap();
        assert!(source.initializer_entry(definition).is_some());
        for mutation in 0..5 {
            // No mutation or raw sealing hook is exposed outside this test.
            let mut changed = source.clone();
            let module = &mut changed.artifact.module;
            match mutation {
                0 => module.definitions[definition].kind = DefinitionKind::Function,
                1 => module.definitions[definition].root = MonoCatId::from_u32(9999),
                2 => module.callable_signatures.outputs_by_definition[definition] = None,
                3 => module.node_semantic_signatures[root] = None,
                4 => {
                    let entry = module.node_semantic_signatures[root].as_mut().unwrap();
                    entry.source = entry.target;
                }
                _ => unreachable!(),
            }
            assert!(
                changed.initializer_entry(definition).is_none(),
                "mutation {mutation}"
            );
        }
        assert!(source.initializer_entry(definition).is_some());
    }

    #[test]
    fn production_phase_source_has_no_generic_proof_minting_or_mutation_api() {
        let phase_source = include_str!("mono_cat_phase.rs");
        for forbidden in [
            concat!("fn from_", "artifact"),
            concat!("fn into_", "artifact"),
            concat!("fn module_", "mut"),
            concat!("fn parts_", "mut"),
            concat!("fn into_", "parts"),
        ] {
            assert!(
                !phase_source.contains(forbidden),
                "MonoCat phase authority reintroduced forbidden API {forbidden}"
            );
        }
        assert_eq!(
            phase_source
                .matches(concat!("pub fn from_", "parts"))
                .count(),
            1
        );

        let optimizer_source = include_str!("categorical_egraph.rs");
        assert!(!optimizer_source.contains(concat!("fn into_signing_", "parts")));
        assert!(
            !optimizer_source.contains(concat!("EGraphOptimizedMonoCatProgram::from_", "parts"))
        );
        assert!(optimizer_source.contains("CertifiedOptimizerCandidate"));

        let classifier_source = include_str!("representation_classifier.rs");
        assert!(!classifier_source.contains(concat!("fn into_", "parts")));
        assert!(classifier_source.contains("classify_optimizer_candidate"));
    }
}
