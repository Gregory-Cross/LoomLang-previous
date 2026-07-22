//! Operational authorization for traversal fusion.
//!
//! This module validates evidence only. It neither discovers nor rewrites a
//! traversal. A future fusion pass may consume only registry entries produced
//! by `validate_traversal_fusion_evidence`.

use crate::compiler::evidence::{EvidencePolicy, EvidenceRegistry, ResolvedOperation};
use crate::compiler::operational_semantics::{
    PartialInitializationPolicy, ResourceFailureObservability, ResourceFailureSemantics,
    ResultPublication, TraversalEagerness, TraversalExecutionContract, TraversalFailureCleanup,
    TraversalOrder, validate_traversal_contract,
};
use crate::compiler::optimizer_fingerprint::{
    EvidenceSemanticFingerprint, ModelSemanticFingerprint, ResolvedOperationFingerprint,
    StableHashWriter, TraversalFusionEvidenceFingerprint, fingerprint_evidence, fingerprint_model,
    fingerprint_resolved_operation, fingerprint_structure,
};
use crate::egraph::typed_pilot::LawId;
use crate::pcg::ids::{EvidenceId, ModelId, TraversalFusionEvidenceId};
use crate::structure_graph::StructureGraph;
use cranelift_entity::PrimaryMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ElementwisePurity {
    PureTotalNonTrapping,
    Effectful,
    PartialOrTrapping,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CardinalityBehavior {
    Preserved,
    MayChange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OperationalEquivalence {
    Exact,
    Unproved,
    Incompatible,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TraversalAllocationBehavior {
    AllocationNeutral,
    SameOrderedAllocations,
    RemovesIntermediateAllocation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraversalFusionEvidence {
    pub functor_model: ModelId,
    pub map_operation_ordinal: u16,
    pub map_operation: ResolvedOperation,
    pub map_operation_fingerprint: ResolvedOperationFingerprint,
    pub functor_composition_law: LawId,
    pub functor_composition_evidence: EvidenceId,
    pub evidence_policy: EvidencePolicy,
    pub source_contract: TraversalExecutionContract,
    pub fused_contract: TraversalExecutionContract,
    pub elementwise_purity: ElementwisePurity,
    pub cardinality: CardinalityBehavior,
    pub status_equivalence: OperationalEquivalence,
    pub trap_equivalence: OperationalEquivalence,
    pub allocation_behavior: TraversalAllocationBehavior,
    pub ownership_equivalence: OperationalEquivalence,
    pub destruction_order_equivalence: OperationalEquivalence,
    pub resource_failure_semantics: ResourceFailureSemantics,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedTraversalFusionEvidence {
    pub evidence: TraversalFusionEvidence,
    pub model_fingerprint: ModelSemanticFingerprint,
    pub evidence_fingerprint: EvidenceSemanticFingerprint,
    pub fingerprint: TraversalFusionEvidenceFingerprint,
}

#[derive(Clone, Debug, Default)]
pub struct TraversalFusionEvidenceRegistry {
    entries: PrimaryMap<TraversalFusionEvidenceId, ValidatedTraversalFusionEvidence>,
}

impl TraversalFusionEvidenceRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(
        &mut self,
        evidence: ValidatedTraversalFusionEvidence,
    ) -> TraversalFusionEvidenceId {
        self.entries.push(evidence)
    }

    pub fn get(&self, id: TraversalFusionEvidenceId) -> Option<&ValidatedTraversalFusionEvidence> {
        self.entries.get(id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TraversalFusionAuthorizationError {
    #[error("the selected model, evidence, or map operation does not match")]
    ModelEvidenceOrOperationMismatch,
    #[error("the selected theory does not declare the functor composition law")]
    MissingFunctorCompositionLaw,
    #[error("the functor composition law does not satisfy the active evidence policy")]
    InsufficientEvidenceQuality,
    #[error("the source or fused traversal contract is invalid")]
    InvalidTraversalContract,
    #[error("fusion requires pure, total, nontrapping element transformations")]
    ElementwiseBehaviorIncompatible,
    #[error("fusion changes traversal cardinality")]
    CardinalityMismatch,
    #[error("status, trap, ownership, or destruction-order equivalence is unproved")]
    OperationalEquivalenceUnproved,
    #[error("ordered-observable allocation failure forbids removing an intermediate allocation")]
    OrderedAllocationFailureMismatch,
    #[error("the candidate contains a stale operation fingerprint")]
    OperationFingerprintMismatch,
}

/// Implements `impl:OPT-TRAVERSAL-FUSION-EVIDENCE`.
/// Implements `impl:OPT-TRAVERSAL-FUSION-EVIDENCE-VALIDATOR`.
/// Requirement: `OPT-TRAVERSAL-FUSION-EVIDENCE-001`.
pub fn validate_traversal_fusion_evidence(
    candidate: TraversalFusionEvidence,
    algebra: &EvidenceRegistry,
    structures: &StructureGraph,
) -> Result<ValidatedTraversalFusionEvidence, TraversalFusionAuthorizationError> {
    let model = algebra
        .model(candidate.functor_model)
        .map_err(|_| TraversalFusionAuthorizationError::ModelEvidenceOrOperationMismatch)?;
    let theory = algebra
        .theory(model.theory)
        .map_err(|_| TraversalFusionAuthorizationError::ModelEvidenceOrOperationMismatch)?;
    let evidence = algebra
        .evidence(candidate.functor_composition_evidence)
        .map_err(|_| TraversalFusionAuthorizationError::ModelEvidenceOrOperationMismatch)?;
    let mapped = model
        .operations
        .get(usize::from(candidate.map_operation_ordinal))
        .ok_or(TraversalFusionAuthorizationError::ModelEvidenceOrOperationMismatch)?;
    if evidence.model != candidate.functor_model
        || model.evidence != candidate.functor_composition_evidence
        || mapped != &candidate.map_operation
    {
        return Err(TraversalFusionAuthorizationError::ModelEvidenceOrOperationMismatch);
    }
    let actual_operation_fingerprint =
        fingerprint_resolved_operation(&candidate.map_operation, structures);
    if candidate.map_operation_fingerprint != actual_operation_fingerprint {
        return Err(TraversalFusionAuthorizationError::OperationFingerprintMismatch);
    }
    if candidate.functor_composition_law != LawId::FunctorComposition {
        return Err(TraversalFusionAuthorizationError::MissingFunctorCompositionLaw);
    }
    let law_index = theory
        .laws
        .iter()
        .position(|law| law.name == "functor_composition")
        .ok_or(TraversalFusionAuthorizationError::MissingFunctorCompositionLaw)?;
    let status = evidence
        .law_statuses
        .get(law_index)
        .copied()
        .ok_or(TraversalFusionAuthorizationError::MissingFunctorCompositionLaw)?;
    if !candidate.evidence_policy.accepts(status) {
        return Err(TraversalFusionAuthorizationError::InsufficientEvidenceQuality);
    }
    validate_traversal_contract(candidate.source_contract)
        .and_then(|_| validate_traversal_contract(candidate.fused_contract))
        .map_err(|_| TraversalFusionAuthorizationError::InvalidTraversalContract)?;
    if candidate.elementwise_purity != ElementwisePurity::PureTotalNonTrapping {
        return Err(TraversalFusionAuthorizationError::ElementwiseBehaviorIncompatible);
    }
    if candidate.cardinality != CardinalityBehavior::Preserved {
        return Err(TraversalFusionAuthorizationError::CardinalityMismatch);
    }
    if [
        candidate.status_equivalence,
        candidate.trap_equivalence,
        candidate.ownership_equivalence,
        candidate.destruction_order_equivalence,
    ]
    .iter()
    .any(|equivalence| *equivalence != OperationalEquivalence::Exact)
    {
        return Err(TraversalFusionAuthorizationError::OperationalEquivalenceUnproved);
    }
    if candidate.resource_failure_semantics.allocation_failure
        == ResourceFailureObservability::OrderedObservable
        && candidate.allocation_behavior
            == TraversalAllocationBehavior::RemovesIntermediateAllocation
    {
        return Err(TraversalFusionAuthorizationError::OrderedAllocationFailureMismatch);
    }

    let sorts = model
        .sort_mapping
        .iter()
        .map(|sort| fingerprint_structure(*sort, structures))
        .collect::<Vec<_>>();
    let model_fingerprint = fingerprint_model(&theory.name, &model.name, &sorts, &model.operations);
    let laws = theory
        .laws
        .iter()
        .zip(evidence.law_statuses.iter())
        .map(|(law, status)| (law.name.as_str(), *status))
        .collect::<Vec<_>>();
    let evidence_fingerprint = fingerprint_evidence(model_fingerprint, &laws);
    let fingerprint =
        fingerprint_traversal_fusion_evidence(&candidate, model_fingerprint, evidence_fingerprint);
    Ok(ValidatedTraversalFusionEvidence {
        evidence: candidate,
        model_fingerprint,
        evidence_fingerprint,
        fingerprint,
    })
}

fn fingerprint_traversal_fusion_evidence(
    candidate: &TraversalFusionEvidence,
    model: ModelSemanticFingerprint,
    evidence: EvidenceSemanticFingerprint,
) -> TraversalFusionEvidenceFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.traversal-fusion-evidence");
    model.0.write_canonical(&mut writer);
    evidence.0.write_canonical(&mut writer);
    candidate
        .map_operation_fingerprint
        .0
        .write_canonical(&mut writer);
    writer.write_u16(candidate.map_operation_ordinal);
    writer.write_u8(match candidate.evidence_policy {
        EvidencePolicy::Bootstrap => 0,
        EvidencePolicy::Standard => 1,
        EvidencePolicy::Certified => 2,
        EvidencePolicy::FullyVerified => 3,
    });
    write_contract(candidate.source_contract, &mut writer);
    write_contract(candidate.fused_contract, &mut writer);
    writer.write_u8(match candidate.allocation_behavior {
        TraversalAllocationBehavior::AllocationNeutral => 0,
        TraversalAllocationBehavior::SameOrderedAllocations => 1,
        TraversalAllocationBehavior::RemovesIntermediateAllocation => 2,
    });
    for item in [
        candidate.resource_failure_semantics.allocation_failure,
        candidate.resource_failure_semantics.recursion_limit,
        candidate.resource_failure_semantics.stack_limit,
    ] {
        writer.write_u8(match item {
            ResourceFailureObservability::OrderedObservable => 0,
            ResourceFailureObservability::ObservableWithoutOrdering => 1,
            ResourceFailureObservability::OutsideContextualEquivalence => 2,
        });
    }
    TraversalFusionEvidenceFingerprint(writer.finish())
}

fn write_contract(contract: TraversalExecutionContract, writer: &mut StableHashWriter) {
    writer.write_u8(match contract.order {
        TraversalOrder::LeftToRight => 0,
        TraversalOrder::RightToLeft => 1,
        TraversalOrder::Unspecified => 2,
    });
    writer.write_u8(match contract.eagerness {
        TraversalEagerness::Eager => 0,
        TraversalEagerness::Lazy => 1,
    });
    writer.write_u8(match contract.result_publication {
        ResultPublication::AfterCompleteSuccess => 0,
        ResultPublication::IncrementallyVisible => 1,
    });
    writer.write_u8(match contract.partial_initialization {
        PartialInitializationPolicy::NoPartialState => 0,
        PartialInitializationPolicy::TrackedInitializedPrefix => 1,
        PartialInitializationPolicy::Untracked => 2,
    });
    writer.write_u8(match contract.failure_cleanup {
        TraversalFailureCleanup::NoInitializedState => 0,
        TraversalFailureCleanup::DestroyInitializedPrefix => 1,
        TraversalFailureCleanup::Unspecified => 2,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::evidence::{AlgebraicTheory, EvidenceStatus, TheoryLaw, TheoryOperation};
    use crate::lir::types::ConcreteMorphismSignature;
    use crate::pcg::primitive::PrimitiveId;
    use crate::structure_graph::{ConcreteStructure, ScalarStructure};

    struct Fixture {
        registry: EvidenceRegistry,
        structures: StructureGraph,
        model: ModelId,
        operation: ResolvedOperation,
    }

    fn fixture(status: EvidenceStatus) -> Fixture {
        let mut structures = StructureGraph::new();
        let carrier = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
        let signature = ConcreteMorphismSignature {
            source: carrier,
            target: carrier,
        };
        let operation = ResolvedOperation::Intrinsic {
            primitive: PrimitiveId::I64Neg,
            signature: signature.clone(),
            arity: 1,
        };
        let mut registry = EvidenceRegistry::new();
        let theory = registry.register_theory(AlgebraicTheory {
            name: "OptionFunctor".into(),
            sort_count: 1,
            operations: Box::new([TheoryOperation {
                name: "map".into(),
                signature,
            }]),
            laws: Box::new([TheoryLaw {
                name: "functor_composition".into(),
            }]),
        });
        let model = registry
            .register_model(
                "OptionFunctorI64",
                theory,
                Box::new([carrier]),
                Box::new([operation.clone()]),
                true,
                status,
            )
            .unwrap();
        Fixture {
            registry,
            structures,
            model,
            operation,
        }
    }

    fn candidate(fixture: &Fixture) -> TraversalFusionEvidence {
        TraversalFusionEvidence {
            functor_model: fixture.model,
            map_operation_ordinal: 0,
            map_operation: fixture.operation.clone(),
            map_operation_fingerprint: fingerprint_resolved_operation(
                &fixture.operation,
                &fixture.structures,
            ),
            functor_composition_law: LawId::FunctorComposition,
            functor_composition_evidence: fixture.registry.model(fixture.model).unwrap().evidence,
            evidence_policy: EvidencePolicy::Certified,
            source_contract: TraversalExecutionContract::ALLOCATION_NEUTRAL_OPTION,
            fused_contract: TraversalExecutionContract::ALLOCATION_NEUTRAL_OPTION,
            elementwise_purity: ElementwisePurity::PureTotalNonTrapping,
            cardinality: CardinalityBehavior::Preserved,
            status_equivalence: OperationalEquivalence::Exact,
            trap_equivalence: OperationalEquivalence::Exact,
            allocation_behavior: TraversalAllocationBehavior::AllocationNeutral,
            ownership_equivalence: OperationalEquivalence::Exact,
            destruction_order_equivalence: OperationalEquivalence::Exact,
            resource_failure_semantics: ResourceFailureSemantics::EXACT,
        }
    }

    #[test]
    fn allocation_neutral_option_traversal_evidence_is_validated() {
        let fixture = fixture(crate::compiler::evidence::EvidenceStatus::CertificateChecked);
        let validated = validate_traversal_fusion_evidence(
            candidate(&fixture),
            &fixture.registry,
            &fixture.structures,
        )
        .unwrap();
        let mut registry = TraversalFusionEvidenceRegistry::new();
        let id = registry.register(validated.clone());
        assert_eq!(registry.get(id), Some(&validated));
    }

    #[test]
    fn ordered_oom_rejects_intermediate_allocation_removal() {
        let fixture = fixture(crate::compiler::evidence::EvidenceStatus::CertificateChecked);
        let mut evidence = candidate(&fixture);
        evidence.allocation_behavior = TraversalAllocationBehavior::RemovesIntermediateAllocation;
        assert_eq!(
            validate_traversal_fusion_evidence(evidence, &fixture.registry, &fixture.structures,),
            Err(TraversalFusionAuthorizationError::OrderedAllocationFailureMismatch)
        );
    }

    #[test]
    fn impure_partial_and_insufficient_evidence_fail_closed() {
        let fixture = fixture(crate::compiler::evidence::EvidenceStatus::TestedOnly);
        let mut evidence = candidate(&fixture);
        assert_eq!(
            validate_traversal_fusion_evidence(
                evidence.clone(),
                &fixture.registry,
                &fixture.structures,
            ),
            Err(TraversalFusionAuthorizationError::InsufficientEvidenceQuality)
        );
        evidence.evidence_policy = EvidencePolicy::Bootstrap;
        evidence.elementwise_purity = ElementwisePurity::Effectful;
        assert_eq!(
            validate_traversal_fusion_evidence(evidence, &fixture.registry, &fixture.structures,),
            Err(TraversalFusionAuthorizationError::ElementwiseBehaviorIncompatible)
        );
    }

    #[test]
    fn operation_fingerprint_tampering_is_rejected() {
        let fixture = fixture(crate::compiler::evidence::EvidenceStatus::CertificateChecked);
        let mut evidence = candidate(&fixture);
        evidence.map_operation_fingerprint = ResolvedOperationFingerprint(
            crate::compiler::optimizer_fingerprint::StableCandidateFingerprint([9; 4]),
        );
        assert_eq!(
            validate_traversal_fusion_evidence(evidence, &fixture.registry, &fixture.structures,),
            Err(TraversalFusionAuthorizationError::OperationFingerprintMismatch)
        );
    }
}
