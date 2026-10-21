//! J-1 author controls. Expected values never come from the emitted LIR.
use super::*;
use crate::lir::interpreter::{Interpreter, InterpreterLimits, RuntimeValue};
use crate::lir::types::P0S1Profile;
const CLAMP: &str = "fn{m2_fn0,{m2_arg0},if{<{m2_arg0,100},add{mul{m2_arg0,m2_arg0},1},m2_arg0}}";
const OLD: &str = "private executable CFG ownership joins/stack frame plans remain unfinished";
fn link(source: &str, root: &str) -> anyhow::Result<crate::lir::module::LirModule> {
    let file = SourceFile::new(source);
    Linker::new().link_p0_s1_executable_lir_for_target(
        file.path(),
        SourceCompilationIdentityContextV1::new(vec!["j1".into()], vec![root.into()], vec![])
            .unwrap(),
        SelectedTarget::bootstrap_host()
            .with_private_p0_s1_runtime()
            .unwrap(),
        super::super::sequence_ownership::PrivateSequenceAnalysisLimits {
            path_states: 16_384,
            steps: 65_536,
        },
    )
}
fn run(source: &str, root: &str, rows: &[(i64, Vec<i64>)], overflow: bool) {
    let module = link(source, root).unwrap();
    let private = module.private_p0_s1.as_ref().unwrap();
    private.validate_module_structure(&module).unwrap();
    assert!(private.has_acyclic_scalar_joins().unwrap());
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    for (n, expected) in rows {
        let profile = executable_fund_setup(
            &interpreter,
            entry,
            P0S1Profile {
                root_records: 1,
                setup_request_bytes: P0S1Profile::setup_request(1).unwrap(),
                payload_request_bytes: 0,
                initialization_words: 0,
                terminal_records: 1,
            },
        );
        let result = interpreter.execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(*n)],
            profile,
        );
        if overflow {
            assert_eq!(
                result.as_ref().err().map(String::as_str),
                Some("Integer overflow")
            );
            println!("J1 FIRST_STATUS Integer overflow");
        } else {
            assert_eq!(
                result
                    .unwrap()
                    .iter()
                    .map(|v| v.as_i64().unwrap())
                    .collect::<Vec<_>>(),
                *expected,
                "n={n}"
            );
        }
        let receipt = interpreter.p0_s1_receipt().unwrap();
        assert_eq!(
            (
                receipt.published_roots,
                receipt.released_roots,
                receipt.live_roots
            ),
            (0, 0, 0)
        );
        assert_eq!(receipt.backing_allocations, receipt.backing_deallocations);
        assert_eq!(
            receipt.metadata_request_bytes,
            receipt.metadata_released_bytes
        );
        let state = interpreter.p0_s1_entry_state_for_test();
        assert_eq!(state.2, 0);
        if overflow {
            assert_eq!(state.5, 1);
        }
        println!("J1 CLEANUP n={n} receipt={receipt:?} state={state:?}");
    }
    executable_finish(&mut interpreter, &environment);
    println!("J1 TERMINAL caller root released after cleanup; finish clean");
}
fn refuse(source: &str) {
    let error = link(source, "main").err().expect("outside J-1 must refuse");
    assert_eq!(format!("{error:#}"), OLD);
}
#[test]
fn j1_clamp_sq_256() {
    let expected = (0i64..256)
        .map(|n| (n, vec![if n < 100 { n * n + 1 } else { n }]))
        .collect::<Vec<_>>();
    run(CLAMP, "m2_fn0", &expected, false);
}
#[test]
fn j1_nested_ifs() {
    run(
        "fn{main,{n},if{<{n,10},1,if{<{n,100},2,3}}}",
        "main",
        &[
            (0, vec![1]),
            (9, vec![1]),
            (10, vec![2]),
            (99, vec![2]),
            (100, vec![3]),
            (255, vec![3]),
        ],
        false,
    );
}
#[test]
fn j1_product_join_preserves_components() {
    run(
        "fn{main,{n},if{eq{n,0},{n,1},{1,n}}}",
        "main",
        &[(0, vec![0, 1]), (7, vec![1, 7])],
        false,
    );
}
#[test]
fn j1_bool_join_selects_outer_arm() {
    run(
        "fn{main,{n},if{if{<{n,10},eq{n,0},eq{n,20}},7,9}}",
        "main",
        &[(0, vec![7]), (3, vec![9]), (20, vec![7]), (21, vec![9])],
        false,
    );
}
#[test]
fn j1_arena_join_stays_refused() {
    refuse("fn{main,{n},p0_drop{if{eq{n,0},p0_zero{0},p0_zero{n}}}}");
}
#[test]
fn j1_call_in_arm_stays_refused() {
    refuse("fn{main,{n},if{eq{n,0},f{n},n}}\nfn{f,{x},add{x,1}}");
}
#[test]
fn j1_closure_in_arm_stays_refused() {
    refuse("fn{main,{n},if{eq{n,0},fn{f,{x},x},fn{g,{x},add{x,n}}}}");
}
#[test]
fn j1_taken_overflow_first_status_cleanup_terminal() {
    run(
        "fn{main,{n},if{eq{n,1},add{9223372036854775807,n},37}}",
        "main",
        &[(1, vec![])],
        true,
    );
}
#[test]
fn j1_untaken_overflow_is_not_evaluated() {
    run(
        "fn{main,{n},if{eq{n,0},add{9223372036854775807,n},37}}",
        "main",
        &[(1, vec![37])],
        false,
    );
}
#[test]
fn j1_native_is_held_before_artifact() {
    let module = link(CLAMP, "m2_fn0").unwrap();
    let target = module.selected_target.clone();
    let validated = crate::lir::validated::OwnershipValidatedLirModule::validate(module).unwrap();
    let legal =
        crate::compiler::storage_legalizer::legalize_private_p0_s1_storage(validated, &target)
            .unwrap();
    let error = match crate::codegen::native_jit::compile(legal) {
        Ok(_) => panic!("J-1 native artifact must not exist"),
        Err(e) => e,
    };
    let expected = "native HELD: J-1 scalar acyclic join (contract section 2.2b)";
    assert_eq!(
        error.to_string(),
        format!("generated Cranelift cleanup/status validation failed: native L1 maps: {expected}")
    );
    println!("J1 HELD native: {error}");
}
#[test]
fn j1_prepared_s2_is_held_before_preparation() {
    let module = link(
        concat!(
            "fn{main,{n},helper{add{p0_task_read{p0_import{0},0},n}}}\n",
            "fn{helper,{n},if{<{n,100},add{mul{n,n},1},n}}"
        ),
        "main",
    )
    .unwrap();
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
    let initialized = interpreter
        .initialize_p0_s1_root(
            initializer,
            executable_fund_setup(&interpreter, initializer, P0S1Profile::single(0).unwrap()),
        )
        .unwrap();
    let [
        RuntimeValue::Function(entry),
        environment @ RuntimeValue::Environment(_),
    ] = initialized.as_slice()
    else {
        panic!("root")
    };
    let (entry, environment) = (*entry, environment.clone());
    let error = interpreter
        .execute_with_p0_s2_tasks(
            entry,
            &[environment.clone(), RuntimeValue::I64(1)],
            P0S1Profile {
                root_records: 3,
                setup_request_bytes: 4096,
                payload_request_bytes: 24,
                initialization_words: 5,
                terminal_records: 3,
            },
            &[&[1], &[1]],
        )
        .unwrap_err();
    assert_eq!(
        error,
        "P0-S2 HELD: J-1 scalar acyclic join on the prepared route"
    );
    executable_finish(&mut interpreter, &environment);
}

// R2: a unary owner parameter avoids the two-parameter Curry capture.
// ABI preparation must succeed, and the bound transport must have precisely
// the owner/CFG shape whose emitter guard is under test.
fn owner_guard(source: &str, non_scalar_join: bool) {
    use super::super::transport::{
        PrivateComponent as C, PrivateOperation as Op, PrivateTerminator as T,
    };
    let file = SourceFile::new(source);
    let abi = Linker::new()
        .link_p0_s1_lir_abi_for_target(
            file.path(),
            SourceCompilationIdentityContextV1::new(vec!["j1".into()], vec!["main".into()], vec![])
                .unwrap(),
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
            super::super::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states: 16_384,
                steps: 65_536,
            },
        )
        .expect("complete source must pass C1, transport, sequence and ABI preparation");
    let inputs = abi.compiler_inputs();
    assert!(inputs.report().loop_edges.is_empty());
    let raw = inputs.transport().transport();
    let candidates = raw
        .functions
        .values()
        .filter(|f| f.blocks.len() > 1)
        .collect::<Vec<_>>();
    assert_eq!(candidates.len(), 1);
    let f = candidates[0];
    assert_eq!(f.blocks.len(), 4);
    assert!(
        raw.representations[f.contract.input_representation as usize]
            .components
            .contains(&C::SequenceOwner)
    );
    assert!(f.instructions.iter().all(|i| matches!(
        i.operation,
        Op::Unit | Op::Constant(_) | Op::Product | Op::LogicalField(_) | Op::Core(_)
    )));
    let Some(T::Branch {
        then_block,
        else_block,
        ..
    }) = &f.blocks[0].terminator
    else {
        panic!("entry must branch")
    };
    assert_ne!(then_block, else_block);
    assert_ne!(*then_block, 0);
    assert_ne!(*else_block, 0);
    let join = |arm: u32| match &f.blocks[arm as usize].terminator {
        Some(T::Jump { target, .. }) => *target,
        _ => panic!("arm must jump to join"),
    };
    let target = join(*then_block);
    assert_eq!(target, join(*else_block));
    assert!(![0, *then_block, *else_block].contains(&target));
    assert!(matches!(
        f.blocks[target as usize].terminator,
        Some(T::Return(_))
    ));
    let parameter = f.blocks[target as usize].parameter.expect("join parameter");
    let components =
        &raw.representations[f.values[parameter.0 as usize].representation as usize].components;
    if non_scalar_join {
        assert_eq!(&components[..], &[C::SequenceOwner]);
    } else {
        assert_eq!(&components[..], &[C::I64]);
    }
    println!(
        "J1_R2_ABI_PASS owner_parameter=true acyclic=true scalar_instructions=true non_scalar_join={non_scalar_join}"
    );
    refuse(source);
}

// C304-01a R2: the owner reaches a non-scalar join, with no Curry capture.
#[test]
fn j1_owner_parameter_non_scalar_join_keeps_full_refusal() {
    owner_guard(
        "fn{main,{n},p0_drop{f{p0_zero{n}}}}\nfn{f,{b},if{eq{0,0},b,b}}",
        true,
    );
}

// C304-01b R2: the join is scalar, so the still-live entry owner hits Branch.
#[test]
fn j1_owner_parameter_live_at_branch_keeps_full_refusal() {
    owner_guard(
        "fn{main,{n},p0_drop{p0_take{f{p0_zero{n}},0}}}\nfn{f,{b},{b,if{eq{0,0},7,9}}}",
        false,
    );
}
