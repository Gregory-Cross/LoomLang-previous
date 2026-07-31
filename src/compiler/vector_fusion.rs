//! Certified fusion for the live language-level `Vector<I64>` map.

use crate::compiler::evidence::{EvidencePolicy, EvidenceRegistry};
use crate::compiler::operational_semantics::{
    ResourceFailureSemantics, TraversalExecutionContract,
};
use crate::compiler::optimizer_fingerprint::{
    EvidenceSemanticFingerprint, ModelSemanticFingerprint, RepresentationSemanticFingerprint,
    StableCandidateFingerprint, StableHashWriter, TraversalFusionEvidenceFingerprint,
    fingerprint_resolved_operation,
};
use crate::compiler::traversal_fusion::{
    AllocationEquivalenceDisposition, CardinalityBehavior, ElementwisePurity,
    OperationalEquivalence, TraversalAllocationBehavior, TraversalAllocationProtocol,
    TraversalFusionEvidence, ValidatedTraversalFusionEvidence, validate_traversal_fusion_evidence,
};
use crate::compiler::unique_traversal::ValidatedConsumedUniqueTraversalReuse;
use crate::compiler::vector_i64::{
    NativeVectorHandle, RegisteredVectorFunctorModel, VectorI64ElementCallable,
    VectorI64PrimitiveCallable, VectorMapError, VectorMapExecution, VectorMapLirPlan,
    certify_vector_i64_unique_reuse, execute_consumed_vector_i64_map_native,
    interpret_vector_map_cat, interpret_vector_map_lir, lower_consumed_vector_i64_map,
};
use crate::egraph::typed_pilot::LawId;
use crate::structure_graph::StructureGraph;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum VectorFusionCandidateKind {
    OriginalTwoPass,
    FusedOnePass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct VectorFusionCandidate {
    pub kind: VectorFusionCandidateKind,
    pub fingerprint: StableCandidateFingerprint,
    pub traversal_passes: u32,
    pub loop_backedges: u32,
    pub allocation_points: u32,
}

#[derive(Clone, Debug)]
pub struct LiveVectorFusionPlan {
    pub inner: VectorMapLirPlan,
    pub outer: VectorMapLirPlan,
    pub fused: VectorMapLirPlan,
    pub reuse: ValidatedConsumedUniqueTraversalReuse,
    pub evidence: ValidatedTraversalFusionEvidence,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LiveVectorFusionCertificate {
    pub source: StableCandidateFingerprint,
    pub target: StableCandidateFingerprint,
    pub model: ModelSemanticFingerprint,
    pub evidence: EvidenceSemanticFingerprint,
    pub operation: crate::compiler::optimizer_fingerprint::ResolvedOperationFingerprint,
    pub representation: RepresentationSemanticFingerprint,
    pub traversal_evidence: TraversalFusionEvidenceFingerprint,
    pub reuse: crate::compiler::unique_traversal::ConsumedUniqueTraversalReuseFingerprint,
    pub resource_failures: ResourceFailureSemantics,
    pub source_passes: u32,
    pub target_passes: u32,
}

#[derive(Debug)]
pub struct LiveVectorFusionExecution {
    pub map: VectorMapExecution,
    pub candidate: VectorFusionCandidateKind,
    pub traversal_passes: u32,
    pub physical_audit: crate::codegen::native_jit::NativeVectorI64KernelAudit,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LiveVectorFusionError {
    #[error("the vector map plans do not bind the same exact model, operation, and representation")]
    PlanMismatch,
    #[error("the fused callable is not the ordered composition of the source callables")]
    CompositionMismatch,
    #[error("the operational traversal evidence is invalid: {0}")]
    Evidence(String),
    #[error("the live vector fusion certificate failed independent replay")]
    CertificateMismatch,
    #[error(transparent)]
    Map(#[from] VectorMapError),
}

fn primitive(
    callable: VectorI64ElementCallable,
) -> Result<VectorI64PrimitiveCallable, LiveVectorFusionError> {
    match callable {
        VectorI64ElementCallable::WrappingAdd(value) => {
            Ok(VectorI64PrimitiveCallable::WrappingAdd(value))
        }
        VectorI64ElementCallable::WrappingMultiply(value) => {
            Ok(VectorI64PrimitiveCallable::WrappingMultiply(value))
        }
        VectorI64ElementCallable::BitXor(value) => Ok(VectorI64PrimitiveCallable::BitXor(value)),
        VectorI64ElementCallable::Composed { .. } => {
            Err(LiveVectorFusionError::CompositionMismatch)
        }
    }
}

fn write_callable(callable: VectorI64ElementCallable, writer: &mut StableHashWriter) {
    match callable {
        VectorI64ElementCallable::WrappingAdd(value) => {
            writer.write_u8(0);
            writer.write_i64(value);
        }
        VectorI64ElementCallable::WrappingMultiply(value) => {
            writer.write_u8(1);
            writer.write_i64(value);
        }
        VectorI64ElementCallable::BitXor(value) => {
            writer.write_u8(2);
            writer.write_i64(value);
        }
        VectorI64ElementCallable::Composed { inner, outer } => {
            writer.write_u8(3);
            write_primitive(inner, writer);
            write_primitive(outer, writer);
        }
    }
}

fn write_primitive(callable: VectorI64PrimitiveCallable, writer: &mut StableHashWriter) {
    match callable {
        VectorI64PrimitiveCallable::WrappingAdd(value) => {
            writer.write_u8(0);
            writer.write_i64(value);
        }
        VectorI64PrimitiveCallable::WrappingMultiply(value) => {
            writer.write_u8(1);
            writer.write_i64(value);
        }
        VectorI64PrimitiveCallable::BitXor(value) => {
            writer.write_u8(2);
            writer.write_i64(value);
        }
    }
}

fn candidate_fingerprint(
    plan: &LiveVectorFusionPlan,
    kind: VectorFusionCandidateKind,
) -> StableCandidateFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.live-vector-i64-fusion");
    plan.evidence
        .model_fingerprint
        .0
        .write_canonical(&mut writer);
    plan.evidence
        .evidence_fingerprint
        .0
        .write_canonical(&mut writer);
    plan.evidence.fingerprint.0.write_canonical(&mut writer);
    plan.reuse.fingerprint.0.write_canonical(&mut writer);
    plan.inner.representation.0.write_canonical(&mut writer);
    write_callable(plan.inner.callable, &mut writer);
    write_callable(plan.outer.callable, &mut writer);
    writer.write_u8(match kind {
        VectorFusionCandidateKind::OriginalTwoPass => 0,
        VectorFusionCandidateKind::FusedOnePass => 1,
    });
    writer.finish()
}

/// Implements `impl:OPT-VECTOR-FUSION-AUTHORIZATION`.
/// Requirements: `OPT-VECTOR-FUSION-001`,
/// `OPT-VECTOR-FUSION-RESOURCE-PARITY-001`.
pub fn authorize_live_vector_fusion(
    handle: &NativeVectorHandle,
    model: RegisteredVectorFunctorModel,
    inner: VectorMapLirPlan,
    outer: VectorMapLirPlan,
    algebra: &EvidenceRegistry,
    structures: &StructureGraph,
) -> Result<LiveVectorFusionPlan, LiveVectorFusionError> {
    if inner.model != model.model
        || outer.model != model.model
        || inner.operation != model.operation
        || outer.operation != model.operation
        || inner.representation != outer.representation
        || inner.summary != outer.summary
    {
        return Err(LiveVectorFusionError::PlanMismatch);
    }
    let fused_callable = VectorI64ElementCallable::Composed {
        inner: primitive(inner.callable)?,
        outer: primitive(outer.callable)?,
    };
    let fused = lower_consumed_vector_i64_map(
        model,
        handle.artifact_representation(),
        fused_callable,
        inner.summary,
    )?;
    if fused.representation != inner.representation {
        return Err(LiveVectorFusionError::PlanMismatch);
    }
    let reuse = certify_vector_i64_unique_reuse(handle, &fused)?;
    let operation = algebra
        .model(model.model)
        .map_err(|error| LiveVectorFusionError::Evidence(error.to_string()))?
        .operations[0]
        .clone();
    let operation_fingerprint = fingerprint_resolved_operation(&operation, structures);
    let protocol = TraversalAllocationProtocol::reuse_consumed_input(
        reuse.evidence.buffer.0,
        reuse.fingerprint.0,
    );
    let evidence = validate_traversal_fusion_evidence(
        TraversalFusionEvidence {
            functor_model: model.model,
            map_operation_ordinal: 0,
            map_operation: operation,
            map_operation_fingerprint: operation_fingerprint,
            functor_composition_law: LawId::FunctorComposition,
            functor_composition_evidence: model.evidence,
            evidence_policy: EvidencePolicy::Certified,
            source_contract: TraversalExecutionContract::ALLOCATION_NEUTRAL_IN_PLACE,
            fused_contract: TraversalExecutionContract::ALLOCATION_NEUTRAL_IN_PLACE,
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
        algebra,
        structures,
    )
    .map_err(|error| LiveVectorFusionError::Evidence(error.to_string()))?;
    Ok(LiveVectorFusionPlan {
        inner,
        outer,
        fused,
        reuse,
        evidence,
    })
}

pub fn live_vector_fusion_candidates(
    plan: &LiveVectorFusionPlan,
) -> ([VectorFusionCandidate; 2], LiveVectorFusionCertificate) {
    let source = candidate_fingerprint(plan, VectorFusionCandidateKind::OriginalTwoPass);
    let target = candidate_fingerprint(plan, VectorFusionCandidateKind::FusedOnePass);
    let certificate = LiveVectorFusionCertificate {
        source,
        target,
        model: plan.evidence.model_fingerprint,
        evidence: plan.evidence.evidence_fingerprint,
        operation: plan.evidence.evidence.map_operation_fingerprint,
        representation: plan.inner.representation,
        traversal_evidence: plan.evidence.fingerprint,
        reuse: plan.reuse.fingerprint,
        resource_failures: plan.evidence.evidence.resource_failure_semantics,
        source_passes: 2,
        target_passes: 1,
    };
    (
        [
            VectorFusionCandidate {
                kind: VectorFusionCandidateKind::OriginalTwoPass,
                fingerprint: source,
                traversal_passes: 2,
                loop_backedges: 2,
                allocation_points: 0,
            },
            VectorFusionCandidate {
                kind: VectorFusionCandidateKind::FusedOnePass,
                fingerprint: target,
                traversal_passes: 1,
                loop_backedges: 1,
                allocation_points: 0,
            },
        ],
        certificate,
    )
}

/// Implements `impl:OPT-VECTOR-FUSION-CERTIFICATE-CHECKER`.
/// Requirement: `OPT-VECTOR-FUSION-CERTIFICATE-001`.
pub fn verify_live_vector_fusion_certificate(
    plan: &LiveVectorFusionPlan,
    certificate: &LiveVectorFusionCertificate,
) -> Result<(), LiveVectorFusionError> {
    let (_, expected) = live_vector_fusion_candidates(plan);
    if &expected != certificate {
        return Err(LiveVectorFusionError::CertificateMismatch);
    }
    Ok(())
}

pub fn interpret_live_vector_fusion_cat(
    values: &[i64],
    plan: &LiveVectorFusionPlan,
    kind: VectorFusionCandidateKind,
) -> Vec<i64> {
    match kind {
        VectorFusionCandidateKind::OriginalTwoPass => {
            let inner = interpret_vector_map_cat(values, plan.inner.callable);
            interpret_vector_map_cat(&inner, plan.outer.callable)
        }
        VectorFusionCandidateKind::FusedOnePass => {
            interpret_vector_map_cat(values, plan.fused.callable)
        }
    }
}

pub fn interpret_live_vector_fusion_lir(
    values: &[i64],
    plan: &LiveVectorFusionPlan,
    kind: VectorFusionCandidateKind,
) -> Result<Vec<i64>, LiveVectorFusionError> {
    Ok(match kind {
        VectorFusionCandidateKind::OriginalTwoPass => {
            let inner = interpret_vector_map_lir(values, &plan.inner)?;
            interpret_vector_map_lir(&inner, &plan.outer)?
        }
        VectorFusionCandidateKind::FusedOnePass => interpret_vector_map_lir(values, &plan.fused)?,
    })
}

pub fn execute_live_vector_fusion_native(
    handle: &NativeVectorHandle,
    plan: &LiveVectorFusionPlan,
    kind: VectorFusionCandidateKind,
) -> Result<LiveVectorFusionExecution, LiveVectorFusionError> {
    let planned = certify_vector_i64_unique_reuse(handle, &plan.fused)?;
    if planned.fingerprint != plan.reuse.fingerprint {
        return Err(LiveVectorFusionError::PlanMismatch);
    }
    let consumed = handle.consume().map_err(|_| VectorMapError::NotUnique)?;
    let (map, physical_audit) = match kind {
        VectorFusionCandidateKind::OriginalTwoPass => {
            let inner = execute_consumed_vector_i64_map_native(consumed, &plan.inner)?;
            let inner_audit = inner.audit.clone();
            let outer = execute_consumed_vector_i64_map_native(
                inner
                    .handle
                    .consume()
                    .map_err(|_| VectorMapError::NotUnique)?,
                &plan.outer,
            )?;
            let mut aggregate = outer.audit.clone();
            aggregate.loop_condition_checks += inner_audit.loop_condition_checks;
            aggregate.traversal_element_loads += inner_audit.traversal_element_loads;
            aggregate.traversal_element_stores += inner_audit.traversal_element_stores;
            aggregate.traversal_element_bounds_checks +=
                inner_audit.traversal_element_bounds_checks;
            aggregate.heap_allocations += inner_audit.heap_allocations;
            aggregate.retains += inner_audit.retains;
            aggregate.releases += inner_audit.releases;
            aggregate.loop_backedges += inner_audit.loop_backedges;
            aggregate.native_code_bytes += inner_audit.native_code_bytes;
            (outer, aggregate)
        }
        VectorFusionCandidateKind::FusedOnePass => {
            let fused = execute_consumed_vector_i64_map_native(consumed, &plan.fused)?;
            let audit = fused.audit.clone();
            (fused, audit)
        }
    };
    Ok(LiveVectorFusionExecution {
        map,
        candidate: kind,
        traversal_passes: match kind {
            VectorFusionCandidateKind::OriginalTwoPass => 2,
            VectorFusionCandidateKind::FusedOnePass => 1,
        },
        physical_audit,
    })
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
    use std::collections::BTreeMap;

    /// Implements `impl:OPT-LAMINAR-VECTOR-FUSION`.
    /// Requirement: `OPT-LAMINAR-VECTOR-FUSION-001`.
    pub fn vector_fusion_site_alternative(
        function: DefId,
        source_root: MonoCatId,
        replacement_root: MonoCatId,
        source_region: StableCandidateFingerprint,
        plan: &LiveVectorFusionPlan,
    ) -> SiteOptimizationAlternative {
        let (candidates, certificate) = live_vector_fusion_candidates(plan);
        let site = OptimizationSiteId {
            function,
            source_region: StableSourceRegionFingerprint(source_region),
            operation: OptimizationOperationFingerprint(certificate.traversal_evidence.0),
        };
        let candidate = stable_site_ground_element_fingerprint(site, candidates[1].fingerprint);
        let mut footprint = SiteSsaFootprint::default();
        footprint.internal_nodes.insert(source_region);
        footprint.boundary_inputs = Box::new([BoundaryValueUse {
            value: plan.reuse.evidence.buffer.0,
            class: BoundaryValueClass::ManagedOwned,
        }]);
        footprint.recognition_root = Some(source_region);
        footprint.abi_before = Some(plan.inner.representation.0);
        footprint.abi_after = footprint.abi_before;
        SiteOptimizationAlternative {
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
                planning_context: plan.reuse.evidence.planning_context,
            },
            certificate: SiteOptimizationAlternativeCertificate {
                origin: OptimizationAlternativeOrigin::TraversalFusion,
                semantic_certificate: certificate.target,
                source_site: stable_optimization_site_fingerprint(site),
            },
            footprint,
            modularity: ModularityEvidence::ProvenCompositional(certificate.target),
        }
    }

    pub fn select_vector_fusion_sites(
        alternatives: Vec<SiteOptimizationAlternative>,
        function_names: &BTreeMap<DefId, String>,
        budget: &LaminarOptimizationBudget,
    ) -> Result<LaminarBudgetSelectionReport, LaminarBudgetError> {
        let certified = certify_site_alternatives(alternatives)?;
        select_laminar_optimization_budget(&certified, function_names, budget)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::evidence::EvidenceRegistry;
    use crate::compiler::target_layout::SelectedTarget;
    use crate::compiler::vector_i64::{
        VectorArtifact, VectorI64CallableSummary, register_vector_functor_model,
        register_vector_i64,
    };
    use crate::lir::module::RepresentationTable;
    use crate::pcg::ids::CallableEntrySignatureId;
    struct Fixture {
        artifact: VectorArtifact,
        algebra: EvidenceRegistry,
        structures: StructureGraph,
        model: RegisteredVectorFunctorModel,
        inner: VectorMapLirPlan,
        outer: VectorMapLirPlan,
    }

    fn fixture() -> Fixture {
        let target = SelectedTarget::bootstrap_host();
        let mut structures = StructureGraph::new();
        let mut representations = RepresentationTable::bootstrap(target.layout()).unwrap();
        let (identity, representation, _) =
            register_vector_i64(&mut structures, &mut representations, &target).unwrap();
        let entry = CallableEntrySignatureId::from_u32(0);
        let mut algebra = EvidenceRegistry::new();
        let model =
            register_vector_functor_model(&mut algebra, &mut structures, identity, entry).unwrap();
        let summary = VectorI64CallableSummary::eligible(entry);
        let inner = lower_consumed_vector_i64_map(
            model,
            representation.clone(),
            VectorI64ElementCallable::WrappingAdd(1),
            summary,
        )
        .unwrap();
        let outer = lower_consumed_vector_i64_map(
            model,
            representation.clone(),
            VectorI64ElementCallable::WrappingMultiply(2),
            summary,
        )
        .unwrap();
        Fixture {
            artifact: VectorArtifact::new(target, representation),
            algebra,
            structures,
            model,
            inner,
            outer,
        }
    }

    fn plan_for(fixture: &Fixture, handle: &NativeVectorHandle) -> LiveVectorFusionPlan {
        authorize_live_vector_fusion(
            handle,
            fixture.model,
            fixture.inner.clone(),
            fixture.outer.clone(),
            &fixture.algebra,
            &fixture.structures,
        )
        .unwrap()
    }

    #[test]
    fn live_vector_fusion_reduces_two_native_traversals_to_one_with_exact_parity() {
        let fixture = fixture();
        let (original_handle, _) = fixture.artifact.construct_i64(&[1, 2, 3, 4], true).unwrap();
        let original_plan = plan_for(&fixture, &original_handle);
        let original_pointer = original_handle.allocation_identity().unwrap();
        let original = execute_live_vector_fusion_native(
            &original_handle,
            &original_plan,
            VectorFusionCandidateKind::OriginalTwoPass,
        )
        .unwrap();

        let (fused_handle, _) = fixture.artifact.construct_i64(&[1, 2, 3, 4], true).unwrap();
        let fused_plan = plan_for(&fixture, &fused_handle);
        let fused_pointer = fused_handle.allocation_identity().unwrap();
        let fused = execute_live_vector_fusion_native(
            &fused_handle,
            &fused_plan,
            VectorFusionCandidateKind::FusedOnePass,
        )
        .unwrap();

        let expected = vec![4, 6, 8, 10];
        assert_eq!(original.map.handle.snapshot_i64().unwrap(), expected);
        assert_eq!(fused.map.handle.snapshot_i64().unwrap(), expected);
        assert_eq!(original.map.owner_identity_after, original_pointer);
        assert_eq!(fused.map.owner_identity_after, fused_pointer);
        assert_eq!((original.traversal_passes, fused.traversal_passes), (2, 1));
        assert_eq!(original.map.audit.heap_allocations, 0);
        assert_eq!(fused.map.audit.heap_allocations, 0);
        assert_eq!(fused.map.audit.traversal_element_bounds_checks, 0);

        for kind in [
            VectorFusionCandidateKind::OriginalTwoPass,
            VectorFusionCandidateKind::FusedOnePass,
        ] {
            let cat = interpret_live_vector_fusion_cat(&[1, 2, 3, 4], &fused_plan, kind);
            let lir = interpret_live_vector_fusion_lir(&[1, 2, 3, 4], &fused_plan, kind).unwrap();
            assert_eq!(cat, expected);
            assert_eq!(lir, expected);
        }
    }

    #[test]
    fn empty_vector_and_certificate_tampering_are_checked() {
        let fixture = fixture();
        let (handle, _) = fixture.artifact.construct_i64(&[], true).unwrap();
        let plan = plan_for(&fixture, &handle);
        let (_, mut certificate) = live_vector_fusion_candidates(&plan);
        verify_live_vector_fusion_certificate(&plan, &certificate).unwrap();
        certificate.target = certificate.source;
        assert_eq!(
            verify_live_vector_fusion_certificate(&plan, &certificate),
            Err(LiveVectorFusionError::CertificateMismatch)
        );
        let execution = execute_live_vector_fusion_native(
            &handle,
            &plan,
            VectorFusionCandidateKind::FusedOnePass,
        )
        .unwrap();
        assert!(execution.map.handle.snapshot_i64().unwrap().is_empty());
    }

    #[cfg(feature = "laminar-matroid-pilot")]
    #[test]
    fn laminar_vector_fusion_budget_selects_real_independent_sites() {
        use crate::compiler::laminar_budget::LaminarOptimizationBudget;
        use crate::pcg::ids::{DefId, MonoCatId};
        use std::collections::BTreeMap;

        let fixture = fixture();
        let mut alternatives = Vec::new();
        for site in 0..5 {
            let (handle, _) = fixture
                .artifact
                .construct_i64(&[site as i64], true)
                .unwrap();
            let plan = plan_for(&fixture, &handle);
            alternatives.push(laminar::vector_fusion_site_alternative(
                DefId::from_u32((site >= 3) as u32),
                MonoCatId::from_u32((site * 2) as u32),
                MonoCatId::from_u32((site * 2 + 1) as u32),
                StableCandidateFingerprint([100 + site as u64, 0, 0, 0]),
                &plan,
            ));
        }
        let names = BTreeMap::from([
            (DefId::from_u32(0), "three_vectors".to_string()),
            (DefId::from_u32(1), "two_vectors".to_string()),
        ]);
        let report = laminar::select_vector_fusion_sites(
            alternatives,
            &names,
            &LaminarOptimizationBudget {
                module_capacity: 2,
                default_function_capacity: 1,
                function_capacities: BTreeMap::new(),
            },
        )
        .unwrap();
        assert_eq!(report.certificate.accepted.len(), 2);
        assert_eq!(report.certificate.total_weight, 2);
    }
}
