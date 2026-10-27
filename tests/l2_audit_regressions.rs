//! Owning controls for L2-AUDIT-01/02. Malformed layouts never execute native code.
#![cfg(feature = "heap-vector-pilot")]

use Loom::codegen::native_jit::{NativeVectorI64Transform, compile_vector_i64_kernel};
use Loom::compiler::target_layout::SelectedTarget;
use Loom::compiler::vector_element_layout::VectorElementOwnershipProfile;
use Loom::compiler::vector_i64::{
    VectorArtifact, VectorI64RepresentationPlan, VectorStatus, register_vector_i64,
};
use Loom::compiler::vector_pair_i64::{
    PairVectorArtifact, VectorPairI64RepresentationPlan, register_vector_pair_i64,
};
use Loom::lir::module::RepresentationTable;
use Loom::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};

fn i64_plan() -> (SelectedTarget, VectorI64RepresentationPlan) {
    let target = SelectedTarget::bootstrap_host();
    let mut graph = StructureGraph::new();
    let mut representations = RepresentationTable::bootstrap(target.layout()).unwrap();
    let (_, plan, _) = register_vector_i64(&mut graph, &mut representations, &target).unwrap();
    (target, plan)
}

fn pair_plan() -> (SelectedTarget, VectorPairI64RepresentationPlan) {
    let target = SelectedTarget::bootstrap_host();
    let mut graph = StructureGraph::new();
    let mut representations = RepresentationTable::bootstrap(target.layout()).unwrap();
    let (_, plan, _) = register_vector_pair_i64(&mut graph, &mut representations, &target).unwrap();
    (target, plan)
}

fn reject_i64(plan: VectorI64RepresentationPlan, target: SelectedTarget) {
    // This preimage path only constructs an ordinary Rust Vec; it never runs
    // the malformed JIT. The postimage must reject before publishing a root.
    let artifact = VectorArtifact::new(target, plan);
    let result = artifact.construct_i64(&[4, 9], true);
    assert!(matches!(result, Err(VectorStatus::RepresentationMismatch)));
    assert_eq!(artifact.live_roots(), 0);
}

fn reject_pair(plan: VectorPairI64RepresentationPlan, target: SelectedTarget) {
    // Compilation alone is safe even on the preimage: do not construct or
    // retrieve a pair with this malformed geometry.
    assert!(matches!(
        PairVectorArtifact::new(target, plan),
        Err(VectorStatus::RepresentationMismatch)
    ));
}

#[test]
fn l2_audit_02_i64_stale_offset_rejects_before_publication() {
    let (target, mut plan) = i64_plan();
    let identity = plan.semantic_fingerprint();
    plan.element_layout.components[0].offset = 8;
    assert_eq!(identity, plan.semantic_fingerprint());
    reject_i64(plan, target);
}

#[test]
fn l2_audit_02_i64_cold_cached_offset_rejects_before_publication() {
    use Loom::compiler::vector_element_layout::VectorElementLayoutCache;
    let (target, mut plan) = i64_plan();
    plan.element_layout.components[0].offset = 8;
    let mut cache = VectorElementLayoutCache::default();
    plan.element_layout = (*cache.intern(plan.element_layout.clone()).unwrap()).clone();
    reject_i64(plan, target);
}

#[test]
fn l2_audit_02_i64_direct_compiler_rejects_stale_offset() {
    let (target, mut plan) = i64_plan();
    plan.element_layout.components[0].offset = 8;
    assert!(
        compile_vector_i64_kernel(
            &target,
            &plan.element_layout,
            NativeVectorI64Transform::WrappingAdd(1),
        )
        .is_err()
    );
}

#[test]
fn l2_audit_02_i64_stale_stride_rejects_before_publication() {
    let (target, mut plan) = i64_plan();
    plan.element_layout.stride = 16;
    reject_i64(plan, target);
}

#[test]
fn l2_audit_02_i64_stale_alignment_rejects_before_publication() {
    let (target, mut plan) = i64_plan();
    plan.element_layout.alignment = 16;
    reject_i64(plan, target);
}

#[test]
fn l2_audit_02_i64_wrong_semantic_path_rejects_before_publication() {
    let (target, mut plan) = i64_plan();
    plan.element_layout.components[0].path.push(0);
    reject_i64(plan, target);
}

#[test]
fn l2_audit_02_i64_wrong_component_alignment_rejects_before_publication() {
    let (target, mut plan) = i64_plan();
    plan.element_layout.components[0].alignment = 4;
    reject_i64(plan, target);
}

#[test]
fn l2_audit_02_i64_duplicate_component_rejects_before_publication() {
    let (target, mut plan) = i64_plan();
    let component = plan.element_layout.components[0].clone();
    plan.element_layout.components = vec![component.clone(), component].into_boxed_slice();
    reject_i64(plan, target);
}

#[test]
fn l2_audit_02_i64_wrong_ownership_rejects_before_publication() {
    let (target, mut plan) = i64_plan();
    plan.element_layout.ownership = VectorElementOwnershipProfile::ManagedDirect {
        managed_component_count: 1,
    };
    reject_i64(plan, target);
}

#[test]
fn l2_audit_02_i64_foreign_valid_identity_rejects_before_publication() {
    let (target, mut plan) = i64_plan();
    let (_, other) = pair_plan();
    plan.element_layout.canonical_encoding = other.element_layout.canonical_encoding;
    plan.element_layout.stable_fingerprint = other.element_layout.stable_fingerprint;
    assert!(plan.element_layout.validate_stable_identity().is_ok());
    reject_i64(plan, target);
}

#[test]
fn l2_audit_02_pair_overlapping_offsets_reject_before_native_access() {
    let (target, mut plan) = pair_plan();
    plan.element_layout
        .components
        .iter_mut()
        .find(|c| c.path.as_slice() == [1])
        .unwrap()
        .offset = 0;
    reject_pair(plan, target);
}

#[test]
fn l2_audit_02_pair_swapped_semantic_offsets_reject_before_native_access() {
    let (target, mut plan) = pair_plan();
    for component in &mut plan.element_layout.components {
        component.offset = 8 - component.offset;
    }
    reject_pair(plan, target);
}

#[test]
fn l2_audit_02_pair_misaligned_offset_rejects_before_native_access() {
    let (target, mut plan) = pair_plan();
    plan.element_layout.components[0].offset = 1;
    reject_pair(plan, target);
}

#[test]
fn l2_audit_02_pair_foreign_valid_identity_rejects_before_native_access() {
    let (target, mut plan) = pair_plan();
    let (_, other) = i64_plan();
    plan.element_layout.canonical_encoding = other.element_layout.canonical_encoding;
    plan.element_layout.stable_fingerprint = other.element_layout.stable_fingerprint;
    assert!(plan.element_layout.validate_stable_identity().is_ok());
    reject_pair(plan, target);
}

#[test]
fn l2_audit_preserve_canonical_i64_raw_transform_and_bounds() {
    let (target, plan) = i64_plan();
    let mut cache = Loom::compiler::vector_element_layout::VectorElementLayoutCache::default();
    let cold = cache.intern(plan.element_layout.clone()).unwrap();
    let warm = cache.intern(plan.element_layout.clone()).unwrap();
    assert!(std::sync::Arc::ptr_eq(&cold, &warm));
    let kernel = compile_vector_i64_kernel(
        &target,
        &plan.element_layout,
        NativeVectorI64Transform::WrappingAdd(1),
    )
    .unwrap();
    let mut values = [4_i64, 9];
    // SAFETY: this array is initialized, aligned, exclusively borrowed and
    // covers the entire validated contiguous I64 payload for this live kernel.
    unsafe { kernel.run(values.as_mut_ptr(), values.len()) };
    assert_eq!(values, [5, 10]);
    let artifact = VectorArtifact::new(target, plan);
    let (handle, _) = artifact.construct_i64(&values, true).unwrap();
    let mut output = 77;
    assert_eq!(
        handle.get_into_audited(2, &mut output).0,
        Err(VectorStatus::IndexOutOfBounds)
    );
    assert_eq!(output, 77);
    drop(handle);
    assert_eq!(artifact.live_roots(), 0);
}

#[test]
fn l2_audit_preserve_pair_roundtrip_and_component_order() {
    let (target, mut plan) = pair_plan();
    plan.element_layout.components.reverse();
    let artifact = PairVectorArtifact::new(target, plan.clone()).unwrap();
    let (handle, _) = artifact.construct_pairs(&[(4, 9), (-3, 12)], true).unwrap();
    assert_eq!(
        handle.vector_get(0).unwrap().into_rust_pair().unwrap(),
        (4, 9)
    );
    assert_eq!(
        handle.copy_i64_pairs(&plan.element_layout).unwrap(),
        [(4, 9), (-3, 12)]
    );
    assert_eq!(handle.vector_get(2), Err(VectorStatus::IndexOutOfBounds));
    drop(handle);
    assert_eq!(artifact.live_roots(), 0);
}

#[test]
fn l2_audit_preserve_empty_vectors_and_allocation_refusal() {
    let (target, plan) = i64_plan();
    let artifact = VectorArtifact::new(target, plan);
    assert!(matches!(
        artifact.construct_i64(&[4], false),
        Err(VectorStatus::OutOfMemory)
    ));
    let (handle, _) = artifact.construct_i64(&[], true).unwrap();
    assert_eq!(handle.snapshot_i64().unwrap(), Vec::<i64>::new());
    let (target, plan) = pair_plan();
    let artifact = PairVectorArtifact::new(target, plan).unwrap();
    let (handle, _) = artifact.construct_pairs(&[], true).unwrap();
    assert_eq!(handle.vector_get(0), Err(VectorStatus::IndexOutOfBounds));
}

#[test]
fn l2_audit_preserve_snapshot_local_ids_are_not_physical_authority() {
    let target = SelectedTarget::bootstrap_host();
    let mut graph = StructureGraph::new();
    graph
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::Bool));
    graph
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::I64));
    let mut representations = RepresentationTable::bootstrap(target.layout()).unwrap();
    let (_, plan, _) = register_vector_i64(&mut graph, &mut representations, &target).unwrap();
    let artifact = VectorArtifact::new(target, plan);
    assert_eq!(
        artifact
            .construct_i64(&[4, 9], true)
            .unwrap()
            .0
            .snapshot_i64()
            .unwrap(),
        [4, 9]
    );
}
