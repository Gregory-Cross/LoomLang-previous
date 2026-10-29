//! PROPOSED: CP001-F04 host-boundary regressions and preservation controls.
use super::*;
use crate::compiler::linker::Linker;
use crate::compiler::storage_legalizer::legalize_storage;
use crate::lir::function::FunctionOrigin;
use crate::lir::validated::OwnershipValidatedLirModule;

fn make_adder_artifact() -> JitArtifact {
    let source = Linker::new()
        .link("tests/fixtures/lir/heap_make_adder.loom")
        .expect("CP001 exact fixture must lower through the test-only LIR route");
    // SOURCE: fixture identities, not display-name or ABI-shape discovery.
    assert!(matches!(
        source.functions[LirFunctionId::from_u32(0)].origin,
        FunctionOrigin::Source(_)
    ));
    for id in [1, 2] {
        assert!(matches!(
            source.functions[LirFunctionId::from_u32(id)].origin,
            FunctionOrigin::ClosureHelper { .. }
        ));
    }
    let target = source.selected_target.clone();
    let validated = OwnershipValidatedLirModule::validate(source).unwrap();
    let backend = legalize_storage(validated, &target).unwrap();
    crate::codegen::native_jit::compile(backend).unwrap()
}

fn returned_closure(outcome: NativeClosureOutcome) -> NativeClosureHandle {
    match outcome {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("CP001 control trapped: {trap:?}"),
    }
}

fn outer(artifact: &JitArtifact) -> NativeClosureHandle {
    returned_closure(
        artifact
            .create_closure(LirFunctionId::from_u32(0), &[])
            .unwrap(),
    )
}

#[test]
fn cp001_f04_callable_result_refused_without_native_allocation() {
    let artifact = make_adder_artifact();
    let outer = outer(&artifact);
    let before = artifact.runtime_state();
    let result = outer.invoke(&[NativeScalar::I64(22)]);
    assert!(matches!(result, Err(NativeJitError::InvalidInvocation(_))));
    let after = artifact.runtime_state();
    assert_eq!(
        after.live_objects, before.live_objects,
        "CP001-F04 native entry changed live_objects before rejecting callable results"
    );
    assert_eq!(after.live_roots, before.live_roots);
    assert_eq!(after.events, before.events);
}

#[test]
fn cp001_f04_callable_factory_route_preserved() {
    let artifact = make_adder_artifact();
    let outer = outer(&artifact);
    let inner = returned_closure(outer.invoke_closure(&[NativeScalar::I64(22)]).unwrap());
    assert_eq!(artifact.runtime_state().live_objects, 1);
    assert_eq!(
        artifact
            .invoke_closure(&inner, &[NativeScalar::I64(20)])
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(42)])
    );
    drop(inner);
    assert_eq!(artifact.runtime_state().live_objects, 0);
}

#[test]
fn cp001_f04_scalar_argument_refusal_preserves_live_objects() {
    let artifact = make_adder_artifact();
    let outer = outer(&artifact);
    let inner = returned_closure(outer.invoke_closure(&[NativeScalar::I64(22)]).unwrap());
    let before = artifact.runtime_state().live_objects;
    assert!(matches!(
        inner.invoke(&[]),
        Err(NativeJitError::InvalidInvocation(_))
    ));
    assert_eq!(artifact.runtime_state().live_objects, before);
    assert_eq!(
        inner.invoke(&[NativeScalar::I64(20)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(42)])
    );
    drop(inner);
    assert_eq!(artifact.runtime_state().live_objects, 0);
}

#[test]
fn cp001_f04_foreign_artifact_identity_precedes_result_shape() {
    let first = make_adder_artifact();
    let second = make_adder_artifact();
    let closure = outer(&first);
    let result = second.invoke_closure(&closure, &[NativeScalar::I64(22)]);
    assert!(
        matches!(result, Err(NativeJitError::InvalidInvocation(ref detail)) if detail.contains("different JIT artifact"))
    );
    assert_eq!(first.runtime_state().live_objects, 0);
    assert_eq!(second.runtime_state().live_objects, 0);
}
