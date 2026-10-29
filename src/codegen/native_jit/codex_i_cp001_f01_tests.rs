//! SOURCE: CP001-F01 author regressions for the validated Rust LIR route.
use crate::codegen::native_jit::{
    self, ExecutionOutcome, JitArtifact, NativeClosureHandle, NativeClosureOutcome, NativeJitError,
    NativeRootDisposition, NativeScalar,
};
use crate::compiler::linker::Linker;
use crate::compiler::storage_legalizer::legalize_storage;
use crate::lir::function::FunctionOrigin;
use crate::lir::ids::LirFunctionId;
use crate::lir::validated::OwnershipValidatedLirModule;

fn fixture() -> JitArtifact {
    let source = Linker::new()
        .link("tests/fixtures/lir/heap_make_adder.loom")
        .unwrap();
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
    native_jit::compile(
        legalize_storage(
            OwnershipValidatedLirModule::validate(source).unwrap(),
            &target,
        )
        .unwrap(),
    )
    .unwrap()
}
fn returned(value: NativeClosureOutcome) -> NativeClosureHandle {
    match value {
        NativeClosureOutcome::Returned(handle) => handle,
        NativeClosureOutcome::Trapped(trap) => panic!("unexpected closure trap: {trap:?}"),
    }
}
fn outer(a: &JitArtifact) -> NativeClosureHandle {
    returned(a.create_closure(LirFunctionId::from_u32(0), &[]).unwrap())
}

#[test]
fn cp001_f01_capturing_helper_host_invoke_refused() {
    const NAME: &str = "cp001_f01_capturing_helper_host_invoke_refused";
    if std::env::var("LOOM_I_F01_CHILD").ok().as_deref() != Some(NAME) {
        let full = format!("codegen::native_jit::declarations::codex_i_cp001_f01_tests::{NAME}");
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &full, "--nocapture", "--test-threads=1"])
            .env("LOOM_I_F01_CHILD", NAME)
            .output()
            .unwrap();
        println!(
            "F01_CHILD exit={:?} stdout={} stderr={}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            output.status.success(),
            "capturing-helper refusal regression failed in child"
        );
        return;
    }
    let a = fixture();
    let id = LirFunctionId::from_u32(2);
    let before = a.runtime_state();
    println!("F01 invoking typed capturing-helper id2; no fixed old result is assumed");
    let result = a.invoke(id, &[NativeScalar::I64(20)]);
    println!("F01 direct helper outcome={result:?}");
    assert!(
        matches!(result,Err(NativeJitError::InvalidInvocation(ref text)) if text.contains("no host export wrapper")),
        "capturing helper was not refused before native entry"
    );
    let after = a.runtime_state();
    assert_eq!(after.live_objects, before.live_objects);
    assert_eq!(after.live_roots, before.live_roots);
    assert_eq!(after.events, before.events);
}
#[test]
fn cp001_f01_schema_empty_forwarding_helper_host_factory_refused() {
    let a = fixture();
    let before = a.runtime_state();
    let result = a.create_closure(LirFunctionId::from_u32(1), &[NativeScalar::I64(22)]);
    assert!(
        matches!(result,Err(NativeJitError::InvalidInvocation(ref text)) if text.contains("no host export wrapper")),
        "schema-empty forwarding helper must not receive the static hidden context"
    );
    let after = a.runtime_state();
    assert_eq!(after.live_objects, before.live_objects);
    assert_eq!(after.live_roots, before.live_roots);
    assert_eq!(after.events, before.events);
}
#[test]
fn cp001_f01_source_factory_preserved() {
    let a = fixture();
    let h = outer(&a);
    assert_eq!(h.disposition(), NativeRootDisposition::ImmortalStatic);
    assert_eq!(a.runtime_state().live_objects, 0);
    drop(h);
    assert_eq!(a.runtime_state().live_objects, 0);
}
#[test]
fn cp001_f01_actual_environment_factory_and_scalar_preserved() {
    let a = fixture();
    let root = outer(&a);
    let inner = returned(
        a.invoke_closure_factory(&root, &[NativeScalar::I64(22)])
            .unwrap(),
    );
    assert_eq!(inner.disposition(), NativeRootDisposition::OwnedRcHeap);
    assert_eq!(a.runtime_state().live_objects, 1);
    assert_eq!(
        inner.invoke(&[NativeScalar::I64(20)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(42)])
    );
    drop(inner);
    assert_eq!(a.runtime_state().live_objects, 0);
}
#[test]
fn cp001_f01_helper_host_entry_absent_internal_code_retained() {
    let a = fixture();
    for id in [1, 2] {
        let helper = LirFunctionId::from_u32(id);
        assert!(a.audit(helper).unwrap().verified);
        assert!(
            a.clif(helper).is_some(),
            "internal helper code must still be emitted"
        );
        let direct = a.create_closure(helper, &[NativeScalar::I64(22)]);
        assert!(
            matches!(direct,Err(NativeJitError::InvalidInvocation(ref text)) if text.contains("no host export wrapper")),
            "internal helper code remains, but direct host exports must be absent"
        );
    }
    let root = outer(&a);
    let inner = returned(root.invoke_closure(&[NativeScalar::I64(22)]).unwrap());
    assert_eq!(
        a.invoke_closure(&inner, &[NativeScalar::I64(20)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(42)])
    );
    drop(inner);
    assert_eq!(a.runtime_state().live_objects, 0);
}
#[test]
fn cp001_f01_actual_environment_bad_arguments_leave_handle_usable() {
    let a = fixture();
    let root = outer(&a);
    let inner = returned(root.invoke_closure(&[NativeScalar::I64(22)]).unwrap());
    let before = a.runtime_state();
    assert!(matches!(
        inner.invoke(&[]),
        Err(NativeJitError::InvalidInvocation(_))
    ));
    let after = a.runtime_state();
    assert_eq!(after.live_objects, before.live_objects);
    assert_eq!(after.events, before.events);
    assert_eq!(
        inner.invoke(&[NativeScalar::I64(20)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(42)])
    );
    drop(inner);
    assert_eq!(a.runtime_state().live_objects, 0);
}

#[test]
fn cp001_f01_capture_free_helper_host_invoke_preserved() {
    let source = Linker::new()
        .link("tests/fixtures/lir/double_plus_one.loom")
        .unwrap();
    let helper = source
        .functions
        .iter()
        .find_map(|(id, function)| {
            matches!(function.origin, FunctionOrigin::ClosureHelper { .. }).then_some(id)
        })
        .unwrap();
    let FunctionOrigin::ClosureHelper { helper: definition } = source.functions[helper].origin
    else {
        unreachable!()
    };
    assert!(
        source
            .closure_planning
            .helper_schema(definition)
            .unwrap()
            .fields
            .is_empty()
    );
    let target = source.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(source).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    assert_eq!(
        artifact.invoke(helper, &[NativeScalar::I64(4)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(9)])
    );
    assert_eq!(artifact.runtime_state().live_objects, 0);
}

#[test]
fn cp001_f01_stale_safe_helper_environment_use_refused() {
    use crate::lir::backend_legal::BackendInstruction;
    let source = Linker::new()
        .link("tests/fixtures/lir/double_plus_one.loom")
        .unwrap();
    let helper = source
        .functions
        .iter()
        .find_map(|(id, function)| {
            matches!(function.origin, FunctionOrigin::ClosureHelper { .. }).then_some(id)
        })
        .unwrap();
    let target = source.selected_target.clone();
    let mut legal = legalize_storage(
        OwnershipValidatedLirModule::validate(source).unwrap(),
        &target,
    )
    .unwrap();
    let function = &mut legal.functions[helper];
    let environment = function.blocks[function.entry_block.unwrap()].params[0];
    let (_, instruction) = function.instructions.iter_mut().next().unwrap();
    instruction.operation = BackendInstruction::BorrowProjection { value: environment };
    let error = legal.validate_native_callable_authority().unwrap_err();
    assert!(
        format!("{error:#}").contains("helper environment differs from trusted storage result")
    );
    assert!(native_jit::compile(legal).is_err());
}

#[test]
fn cp001_f01_empty_schema_forwarding_helper_is_not_exported() {
    let source = Linker::new()
        .link("tests/fixtures/lir/heap_make_adder.loom")
        .unwrap();
    let helper = LirFunctionId::from_u32(1);
    let FunctionOrigin::ClosureHelper { helper: definition } = source.functions[helper].origin
    else {
        panic!("expected closure helper")
    };
    assert!(
        source
            .closure_planning
            .helper_schema(definition)
            .unwrap()
            .fields
            .is_empty()
    );
    let target = source.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(source).unwrap(),
        &target,
    )
    .unwrap();
    let a = native_jit::compile(legal).unwrap();
    assert!(matches!(a.create_closure(helper, &[NativeScalar::I64(22)]),
        Err(NativeJitError::InvalidInvocation(ref message)) if message.contains("no host export wrapper")));
    let root = outer(&a);
    let inner = returned(root.invoke_closure(&[NativeScalar::I64(22)]).unwrap());
    assert_eq!(
        inner.invoke(&[NativeScalar::I64(20)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(42)])
    );
    drop(inner);
    assert_eq!(a.runtime_state().live_objects, 0);
}

fn source_initializer(source: &crate::lir::LirModule) -> LirFunctionId {
    source
        .functions
        .iter()
        .find_map(|(id, function)| {
            (matches!(function.origin, FunctionOrigin::Source(_))
                && function.abi_signature.params.is_empty())
            .then_some(id)
        })
        .unwrap()
}

#[test]
fn cp001_f01_legacy_fixture_export_admission_census() {
    use crate::lir::interpreter::{Interpreter, RuntimeValue};
    for (case, expected_export) in [
        ("double_plus_one", true),
        ("native_sum_case", true),
        ("iterate_countdown", false),
        ("recursive_factorial", false),
        ("recursive_failure", false),
        ("native_division", true),
        ("native_division_by_zero", true),
        ("native_division_overflow", true),
        ("foundation_host_result_pair", true),
        ("native_remainder_overflow", true),
        ("native_less_than", true),
    ] {
        let source = Linker::new()
            .link(&format!("tests/fixtures/lir/{case}.loom"))
            .unwrap();
        let initializer = source_initializer(&source);
        let mut interpreter = Interpreter::validate(&source).unwrap();
        let initialized = interpreter.call(initializer, &[]).unwrap();
        let RuntimeValue::Environment(environment) = initialized[0] else {
            panic!("initializer")
        };
        let RuntimeValue::Function(entry) = interpreter.heap.environments[environment].captures[0]
        else {
            panic!("callable code")
        };
        drop(interpreter);
        assert!(
            source.functions[entry]
                .abi_signature
                .params
                .iter()
                .any(|p| p.role == crate::lir::types::AbiParameterRole::User)
        );
        let target = source.selected_target.clone();
        let legal = legalize_storage(
            OwnershipValidatedLirModule::validate(source).unwrap(),
            &target,
        )
        .unwrap();
        let artifact = native_jit::compile(legal).unwrap();
        let before = artifact.runtime_state();
        // Missing user arguments force pre-entry refusal even on the old build.
        let error = artifact.invoke(entry, &[]).unwrap_err();
        let NativeJitError::InvalidInvocation(message) = error else {
            panic!("unexpected refusal {error:?}")
        };
        let export_present = !message.contains("no host export wrapper");
        println!(
            "F01_ADMISSION fixture={case} helper={} export_present={export_present} expected={expected_export}",
            entry.as_u32()
        );
        assert_eq!(export_present, expected_export, "{case}: {message}");
        assert_eq!(artifact.runtime_state(), before);
    }
}

#[test]
fn cp001_f01_forwarding_loop_and_recursive_handles_preserved() {
    use crate::codegen::native_jit::NativeTrapCode;
    for (case, argument, expected) in [
        (
            "iterate_countdown",
            5,
            ExecutionOutcome::Returned(vec![NativeScalar::I64(0)]),
        ),
        (
            "recursive_factorial",
            5,
            ExecutionOutcome::Returned(vec![NativeScalar::I64(120)]),
        ),
        (
            "recursive_failure",
            12,
            ExecutionOutcome::Trapped(NativeTrapCode::IntegerDivisionByZero),
        ),
    ] {
        let source = Linker::new()
            .link(&format!("tests/fixtures/lir/{case}.loom"))
            .unwrap();
        let initializer = source_initializer(&source);
        let target = source.selected_target.clone();
        let legal = legalize_storage(
            OwnershipValidatedLirModule::validate(source).unwrap(),
            &target,
        )
        .unwrap();
        let artifact = native_jit::compile(legal).unwrap();
        let handle = returned(artifact.create_closure(initializer, &[]).unwrap());
        assert_eq!(
            handle.invoke(&[NativeScalar::I64(argument)]).unwrap(),
            expected,
            "{case}"
        );
        if case == "recursive_failure" {
            assert_eq!(
                artifact.runtime_state().maximum_observed_recursion_depth,
                13
            );
        }
        drop(handle);
        assert_eq!(artifact.runtime_state().live_objects, 0);
        assert_eq!(artifact.runtime_state().live_roots, 0);
    }
}

#[test]
fn cp001_f01_nonempty_schema_unused_environment_has_no_host_export() {
    use crate::lir::inst::Instruction;
    let mut source = Linker::new()
        .link("tests/fixtures/lir/heap_make_adder.loom")
        .unwrap();
    let helper = LirFunctionId::from_u32(2);
    let FunctionOrigin::ClosureHelper { helper: definition } = source.functions[helper].origin
    else {
        panic!("expected capturing helper")
    };
    assert!(
        !source
            .closure_planning
            .helper_schema(definition)
            .unwrap()
            .fields
            .is_empty()
    );
    let mut replaced = 0;
    for instruction in source.functions[helper].instructions.values_mut() {
        if matches!(instruction.operation, Instruction::LoadCapture { .. }) {
            instruction.operation = Instruction::IConst { value: 22 };
            replaced += 1;
        }
    }
    assert_eq!(replaced, 1, "own fixture must remove its capture read");
    let target = source.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(source).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let before = artifact.runtime_state();
    let result = artifact.invoke(helper, &[NativeScalar::I64(20)]);
    println!("F01_NONEMPTY_UNUSED outcome={result:?}");
    assert!(
        matches!(result, Err(NativeJitError::InvalidInvocation(ref message))
        if message.contains("no host export wrapper")),
        "nonempty semantic schema must forbid the flat host export even without a load"
    );
    assert_eq!(artifact.runtime_state(), before);
}
