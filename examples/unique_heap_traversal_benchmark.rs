use Loom::compiler::evidence::{
    AlgebraicTheory, EvidencePolicy, EvidenceRegistry, EvidenceStatus, ResolvedOperation,
    TheoryLaw, TheoryOperation,
};
use Loom::compiler::laminar_budget::{
    LaminarOptimizationBudget, stable_function_budget_fingerprint,
};
use Loom::compiler::operational_semantics::{ResourceFailureSemantics, TraversalExecutionContract};
use Loom::compiler::optimizer_fingerprint::{
    FloatingPointOptimizationPolicy, PlanningSemanticContextFingerprint,
    RepresentationSemanticFingerprint, StableCandidateFingerprint, fingerprint_resolved_operation,
};
use Loom::compiler::target_layout::SelectedTarget;
use Loom::compiler::traversal_fusion::{
    AllocationEquivalenceDisposition, CardinalityBehavior, ElementwisePurity,
    OperationalEquivalence, TraversalAllocationBehavior, TraversalAllocationProtocol,
    TraversalFusionEvidence, validate_traversal_fusion_evidence,
};
use Loom::compiler::unique_traversal::{
    ConsumedUniqueTraversalReuseEvidence, ElementRepresentationReuse, StableBufferIdentity,
    UniqueElementTransformContract, UniqueI64TraversalBuffer, UniqueOwnershipProof,
    validate_consumed_unique_traversal_reuse,
};
use Loom::compiler::unique_traversal_fusion::laminar::{
    select_unique_fusion_sites, unique_fusion_site_alternative,
};
use Loom::compiler::unique_traversal_fusion::{
    ConsumedUniqueFusionCandidateKind, ConsumedUniqueTraversalFusionPlan, UniqueI64Transform,
    execute_consumed_unique_fusion_candidate,
};
use Loom::egraph::typed_pilot::LawId;
use Loom::lir::types::ConcreteMorphismSignature;
use Loom::pcg::ids::{DefId, MonoCatId};
use Loom::pcg::primitive::PrimitiveId;
use Loom::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
use cranelift_entity::EntityRef;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::time::Instant;

fn fp(value: u64) -> StableCandidateFingerprint {
    StableCandidateFingerprint([value, 0, 0, 0])
}

fn plan(buffer_seed: u64) -> ConsumedUniqueTraversalFusionPlan {
    let mut structures = StructureGraph::new();
    let carrier = structures.push_realized(
        ConcreteStructure::Scalar(ScalarStructure::I64),
        Loom::structure_graph::MachineScalar::MachineI64,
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
    let reuse = validate_consumed_unique_traversal_reuse(ConsumedUniqueTraversalReuseEvidence {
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
        length: 8,
        capacity: 8,
        ownership: UniqueOwnershipProof {
            owner_atom: buffer_seed,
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
    })
    .unwrap();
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

#[derive(Serialize)]
struct CandidateReport {
    traversal_passes: u32,
    allocation_points: u32,
    elapsed_micros: u128,
}

#[derive(Serialize)]
struct BenchmarkReport {
    iterations: u32,
    resource_failure_semantics: ResourceFailureSemantics,
    original: CandidateReport,
    fused: CandidateReport,
    results_equal: bool,
    same_buffer_reused: bool,
    shared_heap_map_fusion_rejected: bool,
    borrowed_heap_map_fusion_rejected: bool,
    laminar_selected_sites: usize,
    laminar_total_weight: i128,
}

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let iterations = args
        .windows(2)
        .find_map(|pair| {
            (pair[0] == "--iterations")
                .then(|| pair[1].parse().ok())
                .flatten()
        })
        .unwrap_or(1_000);
    let output = args
        .windows(2)
        .find_map(|pair| (pair[0] == "--output").then(|| pair[1].clone()))
        .unwrap_or_else(|| "target/unique-heap-traversal.json".into());
    let base_plan = plan(11);
    let input = vec![1, 2, 3, 4, 5, 6, 7, 8];
    let original_start = Instant::now();
    let mut original_result = None;
    let mut original_identity = None;
    for _ in 0..iterations {
        let buffer = UniqueI64TraversalBuffer::new(input.clone(), 11);
        original_identity = Some(buffer.allocation_identity());
        original_result = Some(
            execute_consumed_unique_fusion_candidate(
                buffer,
                &base_plan,
                ConsumedUniqueFusionCandidateKind::OriginalTwoPass,
            )
            .unwrap(),
        );
    }
    let original_elapsed = original_start.elapsed().as_micros();
    let fused_start = Instant::now();
    let mut fused_result = None;
    let mut fused_identity = None;
    for _ in 0..iterations {
        let buffer = UniqueI64TraversalBuffer::new(input.clone(), 11);
        fused_identity = Some(buffer.allocation_identity());
        fused_result = Some(
            execute_consumed_unique_fusion_candidate(
                buffer,
                &base_plan,
                ConsumedUniqueFusionCandidateKind::FusedOnePass,
            )
            .unwrap(),
        );
    }
    let fused_elapsed = fused_start.elapsed().as_micros();
    let original_result = original_result.unwrap();
    let fused_result = fused_result.unwrap();

    let alternatives = (0..3)
        .map(|site| {
            let plan = plan(20 + site as u64);
            unique_fusion_site_alternative(
                DefId::from_u32(0),
                MonoCatId::new(site * 2),
                MonoCatId::new(site * 2 + 1),
                fp(100 + site as u64),
                &plan,
            )
            .unwrap()
        })
        .collect::<Vec<_>>();
    let names = BTreeMap::from([(DefId::from_u32(0), "unique_heap_maps".to_string())]);
    let function = stable_function_budget_fingerprint("unique_heap_maps");
    let laminar = select_unique_fusion_sites(
        alternatives,
        &names,
        &LaminarOptimizationBudget {
            module_capacity: 2,
            default_function_capacity: 3,
            function_capacities: BTreeMap::from([(function, 2)]),
        },
    )
    .unwrap();

    let mut shared = base_plan.inner_reuse.evidence;
    shared.ownership.owned_root_count = 2;
    let mut borrowed = base_plan.inner_reuse.evidence;
    borrowed.ownership.active_borrow_count = 1;
    let report = BenchmarkReport {
        iterations,
        resource_failure_semantics: ResourceFailureSemantics::EXACT,
        original: CandidateReport {
            traversal_passes: original_result.traversal_passes,
            allocation_points: original_result.allocation_points,
            elapsed_micros: original_elapsed,
        },
        fused: CandidateReport {
            traversal_passes: fused_result.traversal_passes,
            allocation_points: fused_result.allocation_points,
            elapsed_micros: fused_elapsed,
        },
        results_equal: original_result.buffer.values() == fused_result.buffer.values(),
        same_buffer_reused: original_result.buffer.allocation_identity()
            == original_identity.unwrap()
            && fused_result.buffer.allocation_identity() == fused_identity.unwrap(),
        shared_heap_map_fusion_rejected: validate_consumed_unique_traversal_reuse(shared).is_err(),
        borrowed_heap_map_fusion_rejected: validate_consumed_unique_traversal_reuse(borrowed)
            .is_err(),
        laminar_selected_sites: laminar.certificate.accepted.len(),
        laminar_total_weight: laminar.certificate.total_weight,
    };
    fs::write(&output, serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    println!("wrote {output}");
}
