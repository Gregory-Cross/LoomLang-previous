use Loom::compiler::evidence::EvidenceRegistry;
use Loom::compiler::laminar_budget::{
    LaminarOptimizationBudget, stable_function_budget_fingerprint,
};
use Loom::compiler::target_layout::SelectedTarget;
use Loom::compiler::vector_fusion::laminar::{
    select_vector_fusion_sites, vector_fusion_site_alternative,
};
use Loom::compiler::vector_fusion::{
    VectorFusionCandidateKind, authorize_live_vector_fusion, execute_live_vector_fusion_native,
};
use Loom::compiler::vector_i64::{
    VectorArtifact, VectorI64CallableSummary, VectorI64ElementCallable,
    lower_consumed_vector_i64_map, register_vector_functor_model, register_vector_i64,
};
use Loom::lir::module::RepresentationTable;
use Loom::pcg::ids::{CallableEntrySignatureId, DefId, MonoCatId};
use Loom::structure_graph::StructureGraph;
use cranelift_entity::EntityRef;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::time::Instant;

#[derive(Serialize)]
struct CandidateReport {
    schedule: &'static str,
    traversal_passes: u32,
    loop_backedges: u32,
    loop_condition_sites: u32,
    per_element_bounds_checks: u32,
    heap_allocations: u32,
    retains: u32,
    releases: u32,
    native_code_bytes: usize,
    elapsed_micros: u128,
    selected: bool,
}

#[derive(Serialize)]
struct BenchmarkReport {
    schema_version: u32,
    target: String,
    carrier: &'static str,
    element: &'static str,
    input: Vec<i64>,
    result: Vec<i64>,
    original: CandidateReport,
    fused: CandidateReport,
    results_equal: bool,
    owner_identity_preserved: bool,
    matroid_metric: &'static str,
    laminar_selected_sites: usize,
    laminar_total_weight: i128,
}

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let output = args
        .windows(2)
        .find_map(|pair| (pair[0] == "--output").then(|| pair[1].clone()))
        .unwrap_or_else(|| "target/vector-i64-benchmark.json".into());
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
    let artifact = VectorArtifact::new(target.clone(), representation);
    let input = vec![1, 2, 3, 4];

    let (original_handle, _) = artifact.construct_i64(&input, true).unwrap();
    let original_pointer = original_handle.allocation_identity().unwrap();
    let original_plan = authorize_live_vector_fusion(
        &original_handle,
        model,
        inner.clone(),
        outer.clone(),
        &algebra,
        &structures,
    )
    .unwrap();
    let start = Instant::now();
    let original = execute_live_vector_fusion_native(
        &original_handle,
        &original_plan,
        VectorFusionCandidateKind::OriginalTwoPass,
    )
    .unwrap();
    let original_elapsed = start.elapsed().as_micros();

    let (fused_handle, _) = artifact.construct_i64(&input, true).unwrap();
    let fused_pointer = fused_handle.allocation_identity().unwrap();
    let fused_plan = authorize_live_vector_fusion(
        &fused_handle,
        model,
        inner.clone(),
        outer.clone(),
        &algebra,
        &structures,
    )
    .unwrap();
    let start = Instant::now();
    let fused = execute_live_vector_fusion_native(
        &fused_handle,
        &fused_plan,
        VectorFusionCandidateKind::FusedOnePass,
    )
    .unwrap();
    let fused_elapsed = start.elapsed().as_micros();

    let mut alternatives = Vec::new();
    for site in 0..3 {
        let (handle, _) = artifact.construct_i64(&[site as i64], true).unwrap();
        let plan = authorize_live_vector_fusion(
            &handle,
            model,
            inner.clone(),
            outer.clone(),
            &algebra,
            &structures,
        )
        .unwrap();
        alternatives.push(vector_fusion_site_alternative(
            DefId::from_u32(0),
            MonoCatId::new(site * 2),
            MonoCatId::new(site * 2 + 1),
            Loom::compiler::optimizer_fingerprint::StableCandidateFingerprint([
                100 + site as u64,
                0,
                0,
                0,
            ]),
            &plan,
        ));
    }
    let names = BTreeMap::from([(DefId::from_u32(0), "vector_maps".to_string())]);
    let function = stable_function_budget_fingerprint("vector_maps");
    let laminar = select_vector_fusion_sites(
        alternatives,
        &names,
        &LaminarOptimizationBudget {
            module_capacity: 2,
            default_function_capacity: 3,
            function_capacities: BTreeMap::from([(function, 2)]),
        },
    )
    .unwrap();
    let original_result = original.map.handle.snapshot_i64().unwrap();
    let fused_result = fused.map.handle.snapshot_i64().unwrap();
    let report = BenchmarkReport {
        schema_version: 1,
        target: target.triple().0.clone(),
        carrier: "Vector",
        element: "I64",
        input,
        result: fused_result.clone(),
        original: CandidateReport {
            schedule: "original_two_pass",
            traversal_passes: original.traversal_passes,
            loop_backedges: original.physical_audit.loop_backedges,
            loop_condition_sites: original.physical_audit.loop_condition_checks,
            per_element_bounds_checks: original.physical_audit.traversal_element_bounds_checks,
            heap_allocations: original.physical_audit.heap_allocations,
            retains: original.physical_audit.retains,
            releases: original.physical_audit.releases,
            native_code_bytes: original.physical_audit.native_code_bytes,
            elapsed_micros: original_elapsed,
            selected: false,
        },
        fused: CandidateReport {
            schedule: "fused_one_pass",
            traversal_passes: fused.traversal_passes,
            loop_backedges: fused.physical_audit.loop_backedges,
            loop_condition_sites: fused.physical_audit.loop_condition_checks,
            per_element_bounds_checks: fused.physical_audit.traversal_element_bounds_checks,
            heap_allocations: fused.physical_audit.heap_allocations,
            retains: fused.physical_audit.retains,
            releases: fused.physical_audit.releases,
            native_code_bytes: fused.physical_audit.native_code_bytes,
            elapsed_micros: fused_elapsed,
            selected: true,
        },
        results_equal: original_result == fused_result,
        owner_identity_preserved: original.map.owner_identity_after == original_pointer
            && fused.map.owner_identity_after == fused_pointer,
        matroid_metric: "TraversalPassReduction",
        laminar_selected_sites: laminar.certificate.accepted.len(),
        laminar_total_weight: laminar.certificate.total_weight,
    };
    if let Some(parent) = std::path::Path::new(&output).parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(output, serde_json::to_vec_pretty(&report).unwrap()).unwrap();
}
