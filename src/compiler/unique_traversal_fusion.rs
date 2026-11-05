//! Certified fusion of two consumed-unique, allocation-neutral traversals.
//!
//! This pilot operates only on the concrete unique I64 buffer substrate.  It
//! never treats an ordinary allocating map as equivalent under ordered OOM.

use crate::compiler::operational_semantics::ResourceFailureSemantics;
use crate::compiler::optimizer_fingerprint::{
    StableCandidateFingerprint, StableHashWriter, TraversalFusionEvidenceFingerprint,
};
use crate::compiler::traversal_fusion::{
    AllocationEquivalenceDisposition, TraversalAllocationProtocolKind,
    ValidatedTraversalFusionEvidence,
};
use crate::compiler::unique_traversal::{
    ConsumedUniqueTraversalReuseFingerprint, StableBufferIdentity, UniqueI64TraversalBuffer,
    UniqueTraversalReuseEvent, ValidatedConsumedUniqueTraversalReuse,
    execute_consumed_unique_i64_traversal,
};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum UniqueI64Transform {
    WrappingAdd(i64),
    WrappingMultiply(i64),
    BitXor(i64),
}

impl UniqueI64Transform {
    fn apply(self, value: i64) -> i64 {
        match self {
            Self::WrappingAdd(addend) => value.wrapping_add(addend),
            Self::WrappingMultiply(factor) => value.wrapping_mul(factor),
            Self::BitXor(mask) => value ^ mask,
        }
    }

    fn write_canonical(self, writer: &mut StableHashWriter) {
        match self {
            Self::WrappingAdd(value) => {
                writer.write_u8(0);
                writer.write_i64(value);
            }
            Self::WrappingMultiply(value) => {
                writer.write_u8(1);
                writer.write_i64(value);
            }
            Self::BitXor(value) => {
                writer.write_u8(2);
                writer.write_i64(value);
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsumedUniqueTraversalFusionPlan {
    pub inner: UniqueI64Transform,
    pub outer: UniqueI64Transform,
    pub inner_reuse: ValidatedConsumedUniqueTraversalReuse,
    pub outer_reuse: ValidatedConsumedUniqueTraversalReuse,
    pub fused_reuse: ValidatedConsumedUniqueTraversalReuse,
    pub fusion_evidence: ValidatedTraversalFusionEvidence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum ConsumedUniqueFusionCandidateKind {
    OriginalTwoPass,
    FusedOnePass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ConsumedUniqueFusionCandidate {
    pub kind: ConsumedUniqueFusionCandidateKind,
    pub fingerprint: StableCandidateFingerprint,
    pub traversal_passes: u32,
    pub allocation_points: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ConsumedUniqueTraversalFusionCertificate {
    pub source: StableCandidateFingerprint,
    pub target: StableCandidateFingerprint,
    pub buffer: StableBufferIdentity,
    pub inner: UniqueI64Transform,
    pub outer: UniqueI64Transform,
    pub reuse_evidence: ConsumedUniqueTraversalReuseFingerprint,
    pub fusion_evidence: TraversalFusionEvidenceFingerprint,
    pub resource_failures: ResourceFailureSemantics,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConsumedUniqueFusionError {
    #[error("source and target traversals do not reuse the same unique buffer")]
    BufferMismatch,
    #[error("source and target reuse evidence or planning contexts differ")]
    ReuseEvidenceMismatch,
    #[error("fusion evidence does not describe the exact consumed-buffer protocol")]
    AllocationProtocolMismatch,
    #[error("fusion certificate replay failed")]
    CertificateMismatch,
}

fn candidate_fingerprint(
    plan: &ConsumedUniqueTraversalFusionPlan,
    kind: ConsumedUniqueFusionCandidateKind,
) -> StableCandidateFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.consumed-unique-traversal-fusion");
    plan.inner.write_canonical(&mut writer);
    plan.outer.write_canonical(&mut writer);
    plan.inner_reuse
        .evidence
        .buffer
        .0
        .write_canonical(&mut writer);
    plan.inner_reuse.fingerprint.0.write_canonical(&mut writer);
    plan.fusion_evidence
        .fingerprint
        .0
        .write_canonical(&mut writer);
    writer.write_u8(match kind {
        ConsumedUniqueFusionCandidateKind::OriginalTwoPass => 0,
        ConsumedUniqueFusionCandidateKind::FusedOnePass => 1,
    });
    writer.finish()
}

/// Implements `impl:OPT-UNIQUE-HEAP-FUSION`.
/// Implements `impl:OPT-UNIQUE-HEAP-FUSION-VALIDATOR`.
/// Requirements: `OPT-UNIQUE-HEAP-FUSION-001`,
/// `OPT-UNIQUE-HEAP-FUSION-OWNERSHIP-001`,
/// `OPT-UNIQUE-HEAP-FUSION-FAILURE-001`.
pub fn validate_consumed_unique_fusion_plan(
    plan: &ConsumedUniqueTraversalFusionPlan,
) -> Result<(), ConsumedUniqueFusionError> {
    let buffer = plan.inner_reuse.evidence.buffer;
    if plan.outer_reuse.evidence.buffer != buffer || plan.fused_reuse.evidence.buffer != buffer {
        return Err(ConsumedUniqueFusionError::BufferMismatch);
    }
    if plan.inner_reuse.fingerprint != plan.outer_reuse.fingerprint
        || plan.inner_reuse.fingerprint != plan.fused_reuse.fingerprint
        || plan.inner_reuse.evidence.planning_context != plan.outer_reuse.evidence.planning_context
        || plan.inner_reuse.evidence.planning_context != plan.fused_reuse.evidence.planning_context
    {
        return Err(ConsumedUniqueFusionError::ReuseEvidenceMismatch);
    }
    let evidence = &plan.fusion_evidence.evidence;
    let expected = (buffer.0, plan.inner_reuse.fingerprint.0);
    let protocol_matches =
        |protocol: &crate::compiler::traversal_fusion::TraversalAllocationProtocol| {
            matches!(
                protocol.kind,
                TraversalAllocationProtocolKind::ReuseConsumedInput {
                    buffer,
                    reuse_evidence,
                } if (buffer, reuse_evidence) == expected
            ) && protocol.allocation_points.is_empty()
        };
    if !protocol_matches(&evidence.source_allocation_protocol)
        || !protocol_matches(&evidence.fused_allocation_protocol)
        || evidence.allocation_equivalence
            != AllocationEquivalenceDisposition::ExactProtocolEquivalent
        || evidence.resource_failure_semantics
            != plan
                .inner_reuse
                .evidence
                .planning_context
                .resource_failure_semantics
    {
        return Err(ConsumedUniqueFusionError::AllocationProtocolMismatch);
    }
    Ok(())
}

pub fn consumed_unique_fusion_candidates(
    plan: &ConsumedUniqueTraversalFusionPlan,
) -> Result<
    (
        [ConsumedUniqueFusionCandidate; 2],
        ConsumedUniqueTraversalFusionCertificate,
    ),
    ConsumedUniqueFusionError,
> {
    validate_consumed_unique_fusion_plan(plan)?;
    let source = candidate_fingerprint(plan, ConsumedUniqueFusionCandidateKind::OriginalTwoPass);
    let target = candidate_fingerprint(plan, ConsumedUniqueFusionCandidateKind::FusedOnePass);
    let certificate = ConsumedUniqueTraversalFusionCertificate {
        source,
        target,
        buffer: plan.inner_reuse.evidence.buffer,
        inner: plan.inner,
        outer: plan.outer,
        reuse_evidence: plan.inner_reuse.fingerprint,
        fusion_evidence: plan.fusion_evidence.fingerprint,
        resource_failures: plan.fusion_evidence.evidence.resource_failure_semantics,
    };
    Ok((
        [
            ConsumedUniqueFusionCandidate {
                kind: ConsumedUniqueFusionCandidateKind::OriginalTwoPass,
                fingerprint: source,
                traversal_passes: 2,
                allocation_points: 0,
            },
            ConsumedUniqueFusionCandidate {
                kind: ConsumedUniqueFusionCandidateKind::FusedOnePass,
                fingerprint: target,
                traversal_passes: 1,
                allocation_points: 0,
            },
        ],
        certificate,
    ))
}

/// Implements `impl:OPT-UNIQUE-HEAP-FUSION-CERTIFICATE-CHECKER`.
pub fn verify_consumed_unique_fusion_certificate(
    plan: &ConsumedUniqueTraversalFusionPlan,
    certificate: &ConsumedUniqueTraversalFusionCertificate,
) -> Result<(), ConsumedUniqueFusionError> {
    let (_, expected) = consumed_unique_fusion_candidates(plan)?;
    if certificate != &expected {
        return Err(ConsumedUniqueFusionError::CertificateMismatch);
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsumedUniqueFusionExecution {
    pub buffer: UniqueI64TraversalBuffer,
    pub events: Vec<UniqueTraversalReuseEvent>,
    pub traversal_passes: u32,
    pub allocation_points: u32,
}

pub fn execute_consumed_unique_fusion_candidate(
    buffer: UniqueI64TraversalBuffer,
    plan: &ConsumedUniqueTraversalFusionPlan,
    kind: ConsumedUniqueFusionCandidateKind,
) -> Result<ConsumedUniqueFusionExecution, ConsumedUniqueFusionError> {
    validate_consumed_unique_fusion_plan(plan)?;
    match kind {
        ConsumedUniqueFusionCandidateKind::OriginalTwoPass => {
            let (buffer, mut first) =
                execute_consumed_unique_i64_traversal(buffer, plan.inner_reuse, |value| {
                    plan.inner.apply(value)
                });
            let (buffer, second) =
                execute_consumed_unique_i64_traversal(buffer, plan.outer_reuse, |value| {
                    plan.outer.apply(value)
                });
            first.extend(second);
            Ok(ConsumedUniqueFusionExecution {
                buffer,
                events: first,
                traversal_passes: 2,
                allocation_points: 0,
            })
        }
        ConsumedUniqueFusionCandidateKind::FusedOnePass => {
            let (buffer, events) =
                execute_consumed_unique_i64_traversal(buffer, plan.fused_reuse, |value| {
                    plan.outer.apply(plan.inner.apply(value))
                });
            Ok(ConsumedUniqueFusionExecution {
                buffer,
                events,
                traversal_passes: 1,
                allocation_points: 0,
            })
        }
    }
}

#[cfg(all(feature = "laminar-matroid-pilot", feature = "traversal-fusion-pilot"))]
pub mod laminar {
    use super::*;
    use crate::compiler::categorical_egraph::PhysicalPlanCost;
    use crate::compiler::certified_matroid::MatroidWeight;
    use crate::compiler::laminar_budget::{
        LaminarBudgetError, LaminarBudgetSelectionReport, LaminarOptimizationBudget,
        select_laminar_optimization_budget,
    };
    use crate::compiler::matroid_budget::OptimizationAlternativeOrigin;
    use crate::compiler::site_accounting::{
        BoundaryValueClass, BoundaryValueUse, CertifiedModularMetric, CertifiedSiteWeight,
        OptimizationOperationFingerprint, OptimizationSiteId, SiteSsaFootprint,
        StableSourceRegionFingerprint, stable_optimization_site_fingerprint,
    };
    use crate::compiler::site_alternatives::{
        ModularityEvidence, SiteOptimizationAlternative, SiteOptimizationAlternativeCertificate,
        certify_site_alternatives, stable_site_ground_element_fingerprint,
    };
    use crate::pcg::ids::{DefId, MonoCatId};
    use std::collections::{BTreeMap, BTreeSet};

    pub fn unique_fusion_site_alternative(
        function: DefId,
        source_root: MonoCatId,
        replacement_root: MonoCatId,
        source_region: StableCandidateFingerprint,
        plan: &ConsumedUniqueTraversalFusionPlan,
    ) -> Result<SiteOptimizationAlternative, ConsumedUniqueFusionError> {
        let (candidates, certificate) = consumed_unique_fusion_candidates(plan)?;
        verify_consumed_unique_fusion_certificate(plan, &certificate)?;
        let site = OptimizationSiteId {
            function,
            source_region: StableSourceRegionFingerprint(source_region),
            operation: OptimizationOperationFingerprint(certificate.fusion_evidence.0),
        };
        let candidate = stable_site_ground_element_fingerprint(site, candidates[1].fingerprint);
        let site_fingerprint = stable_optimization_site_fingerprint(site);
        let mut footprint = SiteSsaFootprint::default();
        footprint.internal_nodes.insert(source_region);
        footprint.boundary_inputs = Box::new([BoundaryValueUse {
            value: plan.inner_reuse.evidence.buffer.0,
            class: BoundaryValueClass::ManagedOwned,
        }]);
        footprint.recognition_root = Some(source_region);
        footprint.abi_before = Some(plan.inner_reuse.evidence.collection_representation.0);
        footprint.abi_after = footprint.abi_before;
        Ok(SiteOptimizationAlternative {
            site,
            function,
            candidate,
            source_root,
            replacement_root,
            origin: OptimizationAlternativeOrigin::TraversalFusion,
            local_physical_cost: PhysicalPlanCost {
                heap_allocations: 0,
                stable_tiebreak: candidates[1].fingerprint.tie_break(),
                ..PhysicalPlanCost::default()
            },
            modular_weight: CertifiedSiteWeight {
                site,
                metric: CertifiedModularMetric::TraversalPassReduction,
                delta: MatroidWeight(1),
                original_region: StableSourceRegionFingerprint(candidates[0].fingerprint),
                replacement_region: StableSourceRegionFingerprint(candidates[1].fingerprint),
                original_metric: 2,
                replacement_metric: 1,
                planning_context: plan.inner_reuse.evidence.planning_context,
            },
            certificate: SiteOptimizationAlternativeCertificate {
                origin: OptimizationAlternativeOrigin::TraversalFusion,
                semantic_certificate: certificate.target,
                source_site: site_fingerprint,
            },
            footprint,
            modularity: ModularityEvidence::ProvenCompositional(certificate.target),
        })
    }

    /// Implements `impl:OPT-LAMINAR-HEAP-FUSION`.
    pub fn select_unique_fusion_sites(
        alternatives: Vec<SiteOptimizationAlternative>,
        function_names: &BTreeMap<DefId, String>,
        budget: &LaminarOptimizationBudget,
    ) -> Result<LaminarBudgetSelectionReport, LaminarBudgetError> {
        let certified = certify_site_alternatives(alternatives)?;
        let report = select_laminar_optimization_budget(&certified, function_names, budget)?;
        Ok(report)
    }

    pub fn selected_candidates(
        report: &LaminarBudgetSelectionReport,
    ) -> BTreeSet<StableCandidateFingerprint> {
        report.certificate.accepted.iter().copied().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::evidence::{
        AlgebraicTheory, EvidencePolicy, EvidenceRegistry, EvidenceStatus, ResolvedOperation,
        TheoryLaw, TheoryOperation,
    };
    use crate::compiler::operational_semantics::TraversalExecutionContract;
    use crate::compiler::optimizer_fingerprint::{
        FloatingPointOptimizationPolicy, PlanningSemanticContextFingerprint,
        RepresentationSemanticFingerprint, fingerprint_resolved_operation,
    };
    use crate::compiler::target_layout::SelectedTarget;
    use crate::compiler::traversal_fusion::{
        AllocationEquivalenceDisposition, CardinalityBehavior, ElementwisePurity,
        OperationalEquivalence, TraversalAllocationBehavior, TraversalAllocationProtocol,
        TraversalFusionEvidence, validate_traversal_fusion_evidence,
    };
    use crate::compiler::unique_traversal::{
        ConsumedUniqueTraversalReuseEvidence, ElementRepresentationReuse,
        UniqueElementTransformContract, UniqueOwnershipProof,
        validate_consumed_unique_traversal_reuse,
    };
    use crate::egraph::typed_pilot::LawId;
    use crate::lir::types::ConcreteMorphismSignature;
    use crate::pcg::primitive::PrimitiveId;
    use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};

    fn fp(value: u64) -> StableCandidateFingerprint {
        StableCandidateFingerprint([value, 0, 0, 0])
    }

    fn fixture(buffer_seed: u64) -> ConsumedUniqueTraversalFusionPlan {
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
        let mut algebra = EvidenceRegistry::new();
        let theory = algebra.register_theory(AlgebraicTheory {
            name: "UniqueBufferFunctor".into(),
            sort_count: 1,
            operations: Box::new([TheoryOperation {
                name: "map_unique".into(),
                signature,
            }]),
            laws: Box::new([TheoryLaw {
                name: "functor_composition".into(),
            }]),
        });
        let model = algebra
            .register_model(
                "UniqueBufferI64",
                theory,
                Box::new([carrier]),
                Box::new([operation.clone()]),
                true,
                EvidenceStatus::CertificateChecked,
            )
            .unwrap();
        let context = PlanningSemanticContextFingerprint::new(
            &SelectedTarget::bootstrap_host(),
            EvidencePolicy::Certified,
            FloatingPointOptimizationPolicy::STRICT_IEEE,
        );
        let representation = RepresentationSemanticFingerprint(fp(7));
        let reuse_candidate = ConsumedUniqueTraversalReuseEvidence {
            buffer: StableBufferIdentity(fp(buffer_seed)),
            collection_representation: RepresentationSemanticFingerprint(fp(5)),
            element_representation: ElementRepresentationReuse {
                source: representation,
                target: representation,
                source_size: 8,
                target_size: 8,
                source_alignment: 8,
                target_alignment: 8,
                source_stride: 8,
                target_stride: 8,
            },
            length: 4,
            capacity: 4,
            ownership: UniqueOwnershipProof {
                owner_atom: 9,
                owned_root_count: 1,
                retained_alias_count: 0,
                active_borrow_count: 0,
                owner_is_consumed: true,
            },
            transform: UniqueElementTransformContract {
                pure: true,
                total: true,
                nontrapping: true,
                allocation_neutral: true,
                ownership_neutral: true,
                has_managed_capture: false,
            },
            planning_context: context,
        };
        let reuse = validate_consumed_unique_traversal_reuse(reuse_candidate).unwrap();
        let protocol = TraversalAllocationProtocol::reuse_consumed_input(
            reuse.evidence.buffer.0,
            reuse.fingerprint.0,
        );
        let fusion = validate_traversal_fusion_evidence(
            TraversalFusionEvidence {
                functor_model: model,
                map_operation_ordinal: 0,
                map_operation: operation.clone(),
                map_operation_fingerprint: fingerprint_resolved_operation(&operation, &structures),
                functor_composition_law: LawId::FunctorComposition,
                functor_composition_evidence: algebra.model(model).unwrap().evidence,
                evidence_policy: EvidencePolicy::Certified,
                source_contract: TraversalExecutionContract::ALLOCATION_NEUTRAL_OPTION,
                fused_contract: TraversalExecutionContract::ALLOCATION_NEUTRAL_OPTION,
                elementwise_purity: ElementwisePurity::PureTotalNonTrapping,
                cardinality: CardinalityBehavior::Preserved,
                status_equivalence: OperationalEquivalence::Exact,
                trap_equivalence: OperationalEquivalence::Exact,
                allocation_behavior: TraversalAllocationBehavior::AllocationNeutral,
                source_allocation_protocol: protocol.clone(),
                fused_allocation_protocol: protocol,
                allocation_equivalence: AllocationEquivalenceDisposition::ExactProtocolEquivalent,
                prefix_cleanup_equivalence: OperationalEquivalence::Exact,
                publication_equivalence: OperationalEquivalence::Exact,
                failure_order_equivalence: OperationalEquivalence::Exact,
                ownership_equivalence: OperationalEquivalence::Exact,
                destruction_order_equivalence: OperationalEquivalence::Exact,
                resource_failure_semantics: ResourceFailureSemantics::EXACT,
            },
            &algebra,
            &structures,
        )
        .unwrap();
        ConsumedUniqueTraversalFusionPlan {
            inner: UniqueI64Transform::WrappingAdd(3),
            outer: UniqueI64Transform::WrappingMultiply(2),
            inner_reuse: reuse,
            outer_reuse: reuse,
            fused_reuse: reuse,
            fusion_evidence: fusion,
        }
    }

    #[test]
    fn original_and_fused_unique_traversals_preserve_result_owner_and_allocation_protocol() {
        let plan = fixture(4);
        let (_, certificate) = consumed_unique_fusion_candidates(&plan).unwrap();
        verify_consumed_unique_fusion_certificate(&plan, &certificate).unwrap();
        let original_buffer = UniqueI64TraversalBuffer::new(vec![1, 2, 3, 4], 9);
        let original_identity = original_buffer.allocation_identity();
        let fused_buffer = original_buffer.clone();
        let original = execute_consumed_unique_fusion_candidate(
            original_buffer,
            &plan,
            ConsumedUniqueFusionCandidateKind::OriginalTwoPass,
        )
        .unwrap();
        let fused = execute_consumed_unique_fusion_candidate(
            fused_buffer,
            &plan,
            ConsumedUniqueFusionCandidateKind::FusedOnePass,
        )
        .unwrap();
        assert_eq!(original.buffer.values(), fused.buffer.values());
        assert_eq!(original.buffer.values(), &[8, 10, 12, 14]);
        assert_eq!(original.buffer.allocation_identity(), original_identity);
        assert_eq!(original.allocation_points, 0);
        assert_eq!(fused.allocation_points, 0);
        assert_eq!((original.traversal_passes, fused.traversal_passes), (2, 1));
    }

    #[test]
    fn protocol_and_certificate_tampering_fail_closed() {
        let mut plan = fixture(4);
        plan.fused_reuse.evidence.buffer = StableBufferIdentity(fp(99));
        assert_eq!(
            validate_consumed_unique_fusion_plan(&plan),
            Err(ConsumedUniqueFusionError::BufferMismatch)
        );
        let plan = fixture(4);
        let (_, mut certificate) = consumed_unique_fusion_candidates(&plan).unwrap();
        certificate.outer = UniqueI64Transform::BitXor(7);
        assert_eq!(
            verify_consumed_unique_fusion_certificate(&plan, &certificate),
            Err(ConsumedUniqueFusionError::CertificateMismatch)
        );
    }

    #[cfg(feature = "laminar-matroid-pilot")]
    #[test]
    fn laminar_caps_select_consumed_unique_fusion_sites_by_traversal_pass_reduction() {
        use crate::compiler::laminar_budget::LaminarOptimizationBudget;
        use crate::pcg::ids::{DefId, MonoCatId};
        use cranelift_entity::EntityRef;
        use std::collections::BTreeMap;

        let alternatives = (0..3)
            .map(|site| {
                let plan = fixture(4 + site as u64);
                laminar::unique_fusion_site_alternative(
                    DefId::from_u32(0),
                    MonoCatId::new(site * 2),
                    MonoCatId::new(site * 2 + 1),
                    fp(100 + site as u64),
                    &plan,
                )
                .unwrap()
            })
            .collect::<Vec<_>>();
        let names = BTreeMap::from([(DefId::from_u32(0), "unique_maps".to_string())]);
        for capacity in 0..=3 {
            let report = laminar::select_unique_fusion_sites(
                alternatives.clone(),
                &names,
                &LaminarOptimizationBudget {
                    module_capacity: capacity,
                    default_function_capacity: capacity,
                    function_capacities: BTreeMap::new(),
                },
            )
            .unwrap();
            assert_eq!(report.certificate.accepted.len(), capacity as usize);
            assert_eq!(report.certificate.total_weight, i128::from(capacity));
        }
    }
}
