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
    StableCandidateFingerprint, StableHashWriter, TraversalFusionEvidenceFingerprint,
    fingerprint_evidence, fingerprint_model, fingerprint_resolved_operation, fingerprint_structure,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TraversalAllocationPoint {
    pub ordinal: u16,
    pub descriptor: StableCandidateFingerprint,
    pub size_bytes: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TraversalPublicationPoint {
    pub ordinal: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TraversalFailureCleanupProtocol {
    NoInitializedState,
    DestroyInitializedPrefix,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TraversalAllocationProtocolKind {
    NoAllocation,
    ReuseConsumedInput {
        buffer: StableCandidateFingerprint,
        reuse_evidence: StableCandidateFingerprint,
    },
    AllocateDestinations,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TraversalAllocationProtocol {
    pub kind: TraversalAllocationProtocolKind,
    pub allocation_points: Box<[TraversalAllocationPoint]>,
    pub publication_points: Box<[TraversalPublicationPoint]>,
    pub failure_cleanup: TraversalFailureCleanupProtocol,
}

impl TraversalAllocationProtocol {
    pub fn no_allocation() -> Self {
        Self {
            kind: TraversalAllocationProtocolKind::NoAllocation,
            allocation_points: Box::new([]),
            publication_points: Box::new([]),
            failure_cleanup: TraversalFailureCleanupProtocol::NoInitializedState,
        }
    }

    pub fn reuse_consumed_input(
        buffer: StableCandidateFingerprint,
        reuse_evidence: StableCandidateFingerprint,
    ) -> Self {
        Self {
            kind: TraversalAllocationProtocolKind::ReuseConsumedInput {
                buffer,
                reuse_evidence,
            },
            allocation_points: Box::new([]),
            publication_points: Box::new([TraversalPublicationPoint { ordinal: 0 }]),
            failure_cleanup: TraversalFailureCleanupProtocol::NoInitializedState,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AllocationEquivalenceDisposition {
    ExactProtocolEquivalent,
    IntermediateAlreadyEliminated {
        evidence: StableCandidateFingerprint,
    },
    AllocationInfallibleUnderBound {
        evidence: StableCandidateFingerprint,
    },
    NotEquivalent,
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
    pub source_allocation_protocol: TraversalAllocationProtocol,
    pub fused_allocation_protocol: TraversalAllocationProtocol,
    pub allocation_equivalence: AllocationEquivalenceDisposition,
    pub prefix_cleanup_equivalence: OperationalEquivalence,
    pub publication_equivalence: OperationalEquivalence,
    pub failure_order_equivalence: OperationalEquivalence,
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
    #[error("the source or fused allocation protocol is internally invalid")]
    InvalidAllocationProtocol,
    #[error("the declared allocation-equivalence disposition does not prove protocol parity")]
    AllocationProtocolMismatch,
    #[error("the candidate contains a stale operation fingerprint")]
    OperationFingerprintMismatch,
}

/// Implements `impl:OPT-TRAVERSAL-FUSION-EVIDENCE`.
/// Implements `impl:OPT-TRAVERSAL-FUSION-EVIDENCE-VALIDATOR`.
/// Implements `impl:OPT-HEAP-FUSION-EVIDENCE`.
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
        candidate.prefix_cleanup_equivalence,
        candidate.publication_equivalence,
        candidate.failure_order_equivalence,
        candidate.ownership_equivalence,
        candidate.destruction_order_equivalence,
    ]
    .iter()
    .any(|equivalence| *equivalence != OperationalEquivalence::Exact)
    {
        return Err(TraversalFusionAuthorizationError::OperationalEquivalenceUnproved);
    }
    validate_allocation_protocol(&candidate.source_allocation_protocol)?;
    validate_allocation_protocol(&candidate.fused_allocation_protocol)?;
    validate_allocation_equivalence(&candidate)?;

    let sorts = model
        .sort_mapping
        .iter()
        .map(|sort| fingerprint_structure(*sort, structures))
        .collect::<Vec<_>>();
    let model_fingerprint = fingerprint_model(&theory.name, &model.name, &sorts, &model.operations)
        .map_err(|_| TraversalFusionAuthorizationError::ModelEvidenceOrOperationMismatch)?;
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
    write_allocation_protocol(&candidate.source_allocation_protocol, &mut writer);
    write_allocation_protocol(&candidate.fused_allocation_protocol, &mut writer);
    match candidate.allocation_equivalence {
        AllocationEquivalenceDisposition::ExactProtocolEquivalent => writer.write_u8(0),
        AllocationEquivalenceDisposition::IntermediateAlreadyEliminated { evidence } => {
            writer.write_u8(1);
            evidence.write_canonical(&mut writer);
        }
        AllocationEquivalenceDisposition::AllocationInfallibleUnderBound { evidence } => {
            writer.write_u8(2);
            evidence.write_canonical(&mut writer);
        }
        AllocationEquivalenceDisposition::NotEquivalent => writer.write_u8(3),
    }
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

fn validate_allocation_protocol(
    protocol: &TraversalAllocationProtocol,
) -> Result<(), TraversalFusionAuthorizationError> {
    let mut previous = None;
    for point in protocol.allocation_points.iter() {
        if previous.is_some_and(|previous| point.ordinal <= previous) || point.size_bytes == 0 {
            return Err(TraversalFusionAuthorizationError::InvalidAllocationProtocol);
        }
        previous = Some(point.ordinal);
    }
    let mut previous = None;
    for point in protocol.publication_points.iter() {
        if previous.is_some_and(|previous| point.ordinal <= previous) {
            return Err(TraversalFusionAuthorizationError::InvalidAllocationProtocol);
        }
        previous = Some(point.ordinal);
    }
    match &protocol.kind {
        TraversalAllocationProtocolKind::NoAllocation
        | TraversalAllocationProtocolKind::ReuseConsumedInput { .. }
            if !protocol.allocation_points.is_empty() =>
        {
            Err(TraversalFusionAuthorizationError::InvalidAllocationProtocol)
        }
        TraversalAllocationProtocolKind::AllocateDestinations
            if protocol.allocation_points.is_empty() =>
        {
            Err(TraversalFusionAuthorizationError::InvalidAllocationProtocol)
        }
        _ => Ok(()),
    }
}

/// Implements `impl:OPT-HEAP-ALLOCATION-PROTOCOL-VALIDATOR`.
/// Implements `impl:OPT-HEAP-FUSION-EVIDENCE-VALIDATOR`.
/// Requirements: `OPT-HEAP-ALLOCATION-PROTOCOL-001`,
/// `OPT-HEAP-FUSION-RESOURCE-PARITY-001`.
fn validate_allocation_equivalence(
    candidate: &TraversalFusionEvidence,
) -> Result<(), TraversalFusionAuthorizationError> {
    let exact = candidate.source_allocation_protocol == candidate.fused_allocation_protocol;
    match candidate.allocation_equivalence {
        AllocationEquivalenceDisposition::ExactProtocolEquivalent if exact => Ok(()),
        AllocationEquivalenceDisposition::IntermediateAlreadyEliminated { evidence }
        | AllocationEquivalenceDisposition::AllocationInfallibleUnderBound { evidence }
            if evidence != StableCandidateFingerprint([0; 4]) =>
        {
            Ok(())
        }
        AllocationEquivalenceDisposition::NotEquivalent
            if candidate.resource_failure_semantics.allocation_failure
                == ResourceFailureObservability::OrderedObservable =>
        {
            Err(TraversalFusionAuthorizationError::OrderedAllocationFailureMismatch)
        }
        _ => Err(TraversalFusionAuthorizationError::AllocationProtocolMismatch),
    }
}

fn write_allocation_protocol(
    protocol: &TraversalAllocationProtocol,
    writer: &mut StableHashWriter,
) {
    match &protocol.kind {
        TraversalAllocationProtocolKind::NoAllocation => writer.write_u8(0),
        TraversalAllocationProtocolKind::ReuseConsumedInput {
            buffer,
            reuse_evidence,
        } => {
            writer.write_u8(1);
            buffer.write_canonical(writer);
            reuse_evidence.write_canonical(writer);
        }
        TraversalAllocationProtocolKind::AllocateDestinations => writer.write_u8(2),
    }
    writer.write_len(protocol.allocation_points.len());
    for point in protocol.allocation_points.iter() {
        writer.write_u16(point.ordinal);
        point.descriptor.write_canonical(writer);
        writer.write_u64(point.size_bytes);
    }
    writer.write_len(protocol.publication_points.len());
    for point in protocol.publication_points.iter() {
        writer.write_u16(point.ordinal);
    }
    writer.write_u8(match protocol.failure_cleanup {
        TraversalFailureCleanupProtocol::NoInitializedState => 0,
        TraversalFailureCleanupProtocol::DestroyInitializedPrefix => 1,
    });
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
        let carrier = structures.push_realized(
            ConcreteStructure::Scalar(ScalarStructure::I64),
            crate::structure_graph::MachineScalar::MachineI64,
        );
        let signature = ConcreteMorphismSignature {
            source: carrier,
            target: carrier,
        };
        let operation = ResolvedOperation::Intrinsic {
            primitive: PrimitiveId::I64NegWrapping,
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
            source_allocation_protocol: TraversalAllocationProtocol::no_allocation(),
            fused_allocation_protocol: TraversalAllocationProtocol::no_allocation(),
            allocation_equivalence: AllocationEquivalenceDisposition::ExactProtocolEquivalent,
            prefix_cleanup_equivalence: OperationalEquivalence::Exact,
            publication_equivalence: OperationalEquivalence::Exact,
            failure_order_equivalence: OperationalEquivalence::Exact,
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
        evidence.source_allocation_protocol = TraversalAllocationProtocol {
            kind: TraversalAllocationProtocolKind::AllocateDestinations,
            allocation_points: Box::new([
                TraversalAllocationPoint {
                    ordinal: 0,
                    descriptor: StableCandidateFingerprint([1; 4]),
                    size_bytes: 64,
                },
                TraversalAllocationPoint {
                    ordinal: 1,
                    descriptor: StableCandidateFingerprint([2; 4]),
                    size_bytes: 64,
                },
            ]),
            publication_points: Box::new([
                TraversalPublicationPoint { ordinal: 0 },
                TraversalPublicationPoint { ordinal: 1 },
            ]),
            failure_cleanup: TraversalFailureCleanupProtocol::DestroyInitializedPrefix,
        };
        evidence.fused_allocation_protocol = TraversalAllocationProtocol {
            kind: TraversalAllocationProtocolKind::AllocateDestinations,
            allocation_points: Box::new([TraversalAllocationPoint {
                ordinal: 0,
                descriptor: StableCandidateFingerprint([2; 4]),
                size_bytes: 64,
            }]),
            publication_points: Box::new([TraversalPublicationPoint { ordinal: 0 }]),
            failure_cleanup: TraversalFailureCleanupProtocol::DestroyInitializedPrefix,
        };
        evidence.allocation_equivalence = AllocationEquivalenceDisposition::NotEquivalent;
        assert_eq!(
            validate_traversal_fusion_evidence(evidence, &fixture.registry, &fixture.structures,),
            Err(TraversalFusionAuthorizationError::OrderedAllocationFailureMismatch)
        );
    }

    #[test]
    fn exact_consumed_unique_reuse_protocol_is_accepted() {
        let fixture = fixture(crate::compiler::evidence::EvidenceStatus::CertificateChecked);
        let mut evidence = candidate(&fixture);
        let protocol = TraversalAllocationProtocol::reuse_consumed_input(
            StableCandidateFingerprint([21; 4]),
            StableCandidateFingerprint([22; 4]),
        );
        evidence.source_allocation_protocol = protocol.clone();
        evidence.fused_allocation_protocol = protocol;
        let validated =
            validate_traversal_fusion_evidence(evidence, &fixture.registry, &fixture.structures)
                .unwrap();
        assert!(matches!(
            validated.evidence.allocation_equivalence,
            AllocationEquivalenceDisposition::ExactProtocolEquivalent
        ));
    }

    #[test]
    fn tampered_allocation_protocol_and_disposition_fail_closed() {
        let fixture = fixture(crate::compiler::evidence::EvidenceStatus::CertificateChecked);
        let mut evidence = candidate(&fixture);
        evidence.source_allocation_protocol = TraversalAllocationProtocol::reuse_consumed_input(
            StableCandidateFingerprint([31; 4]),
            StableCandidateFingerprint([32; 4]),
        );
        evidence.fused_allocation_protocol = TraversalAllocationProtocol::reuse_consumed_input(
            StableCandidateFingerprint([33; 4]),
            StableCandidateFingerprint([32; 4]),
        );
        assert_eq!(
            validate_traversal_fusion_evidence(
                evidence.clone(),
                &fixture.registry,
                &fixture.structures,
            ),
            Err(TraversalFusionAuthorizationError::AllocationProtocolMismatch)
        );
        evidence.source_allocation_protocol = TraversalAllocationProtocol {
            kind: TraversalAllocationProtocolKind::NoAllocation,
            allocation_points: Box::new([TraversalAllocationPoint {
                ordinal: 0,
                descriptor: StableCandidateFingerprint([1; 4]),
                size_bytes: 8,
            }]),
            publication_points: Box::new([]),
            failure_cleanup: TraversalFailureCleanupProtocol::NoInitializedState,
        };
        assert_eq!(
            validate_traversal_fusion_evidence(evidence, &fixture.registry, &fixture.structures),
            Err(TraversalFusionAuthorizationError::InvalidAllocationProtocol)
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
