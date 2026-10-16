//! Raw component controls; fixture setup may allocate. Author execution NOT RUN.
//! No source admission, global task lifetime or TAKE-chain authority is claimed.
use super::*;
use crate::lir::interpreter::scan_project::{
    CheckedScanTakePublication, preflight as take_preflight,
};

fn make_take(f: &mut Fixture, from_alias: bool) -> OwnershipAtomId {
    // Reuse the independently retained R23 ABI/import/bundle fixture. A real
    // borrow is published first only in the explicit Borrow->TAKE controls.
    if from_alias {
        commit(f);
        let (instruction, results, region) = reborrow(f);
        f.instruction = instruction;
        f.results = results;
        f.out_region = region;
    }
    let fun = &mut f.module.functions[f.function];
    let Instruction::P0Project {
        primitive,
        field,
        owner,
        ..
    } = &mut fun.instructions[f.instruction].operation
    else {
        unreachable!()
    };
    *primitive = if *field == 0 {
        PrivateP0S1Operation::TakeField0
    } else {
        PrivateP0S1Operation::TakeField1
    };
    *owner = Some(f.owner);
    let result = f.results[1]; // The owner is deliberately a later component.
    let atom = fun.ownership_provenance.create_owned_atom(
        fun.values[result].representation,
        OwnershipAtomSource::CallResult,
    );
    fun.values[result].ownership = ValueOwnership::Owned {
        origin: OwnedOrigin::CallResult,
    };
    fun.values[result].ownership_atom = Some(atom).into();
    // All growth is fixture preparation, before the measured guard scope.
    f.frame.owned_values[atom] = None;
    atom
}
fn take_commit(f: &mut Fixture, exhausted: bool) -> Result<P0S2Token, Failure> {
    CheckedScanTakePublication::prepare(
        &f.module,
        &f.module.functions[f.function],
        f.instruction,
        &mut f.frame,
        &mut f.store,
    )?
    .commit(exhausted)
}
fn take_refuses(f: &mut Fixture, failure: Failure) {
    let before = snapshot(f);
    let ids = maps(f);
    let owner = f
        .store
        .source_payload_identity_for_test(f.owner_token)
        .unwrap();
    let task = f
        .store
        .source_task_payload_identity_for_test(f.token)
        .unwrap();
    assert_eq!(
        take_preflight(
            &f.module,
            &f.module.functions[f.function],
            f.instruction,
            &f.frame,
            &f.store
        ),
        Err(failure)
    );
    assert_eq!(
        CheckedScanTakePublication::prepare(
            &f.module,
            &f.module.functions[f.function],
            f.instruction,
            &mut f.frame,
            &mut f.store
        )
        .err()
        .unwrap(),
        failure
    );
    assert_eq!(snapshot(f), before);
    assert_eq!(maps(f), ids);
    assert_eq!(
        f.store
            .source_payload_identity_for_test(f.owner_token)
            .unwrap(),
        owner
    );
    assert_eq!(
        f.store
            .source_task_payload_identity_for_test(f.token)
            .unwrap(),
        task
    );
}
#[test]
fn scan_r24_take_keeps_task_and_advances_only_the_later_arena_in_both_fields() {
    for imported in [false, true] {
        for field in [0, 1] {
            let mut f = fixture(imported, field);
            let atom = make_take(&mut f, false);
            let ids = maps(&f);
            let owner = f
                .store
                .source_payload_identity_for_test(f.owner_token)
                .unwrap();
            let task = f
                .store
                .source_task_payload_identity_for_test(f.token)
                .unwrap();
            take_preflight(
                &f.module,
                &f.module.functions[f.function],
                f.instruction,
                &f.frame,
                &f.store,
            )
            .unwrap();
            let next = take_commit(&mut f, false).unwrap();
            assert_eq!(next.ordinal(), f.owner_token.ordinal());
            assert_eq!(next.generation(), f.owner_token.generation() + 1);
            let after = f.store.source_payload_identity_for_test(next).unwrap();
            assert_eq!(after.0, owner.0);
            assert_eq!(after.1, owner.1 + 1);
            assert_eq!(after.1, next.generation());
            assert_eq!(
                f.store
                    .source_task_payload_identity_for_test(f.token)
                    .unwrap(),
                task
            );
            assert_eq!(f.store.source_task(0).unwrap(), f.token);
            assert_eq!(
                f.frame.values[f.task],
                Some(RuntimeValue::P0S2Task(f.token))
            );
            assert_eq!(
                f.frame.values[f.results[0]],
                Some(RuntimeValue::P0S2Task(f.token))
            );
            assert_eq!(
                f.frame.values[f.results[1]],
                Some(RuntimeValue::P0S2Owner(next))
            );
            assert_eq!(f.frame.values[f.owner], None);
            assert_eq!(f.frame.owned_values[f.root], None);
            assert_eq!(f.frame.owned_values[atom], Some(f.results[1]));
            assert_eq!(maps(&f), ids);
            assert_eq!(
                f.store.source_length(f.owner_token),
                Err(Failure::StaleOwner)
            );
            assert_eq!(f.store.source_read(f.token, true, 1).unwrap(), 8);
        }
    }
}
#[test]
fn scan_r24_borrow_then_take_preserves_task_and_retires_current_owner_once() {
    for imported in [false, true] {
        let mut f = fixture(imported, 0);
        let old = f.results.clone();
        let atom = make_take(&mut f, true);
        let ids = maps(&f);
        let before = f
            .store
            .source_payload_identity_for_test(f.owner_token)
            .unwrap();
        let next = take_commit(&mut f, false).unwrap();
        let after = f.store.source_payload_identity_for_test(next).unwrap();
        assert_eq!(after.0, before.0);
        assert_eq!(after.1, before.1 + 1);
        assert_eq!(after.1, next.generation());
        assert_eq!(
            f.frame.values[old[0]],
            Some(RuntimeValue::P0S2Task(f.token))
        );
        assert_eq!(
            f.frame.values[old[1]],
            Some(RuntimeValue::P0S2Owner(f.owner_token))
        );
        assert_eq!(
            f.frame.values[f.results[0]],
            Some(RuntimeValue::P0S2Task(f.token))
        );
        assert_eq!(
            f.frame.values[f.results[1]],
            Some(RuntimeValue::P0S2Owner(next))
        );
        assert_eq!(f.frame.owned_values[f.root], None);
        assert_eq!(f.frame.owned_values[atom], Some(f.results[1]));
        assert_eq!(maps(&f), ids);
        assert_eq!(
            f.store.source_length(f.owner_token),
            Err(Failure::StaleOwner)
        );
        // Raw old aliases remain stale, not a second current root. A repeated
        // TAKE is refused before a second generation or publication.
        let snap = snapshot(&f);
        assert_eq!(
            take_preflight(
                &f.module,
                &f.module.functions[f.function],
                f.instruction,
                &f.frame,
                &f.store
            ),
            Err(Failure::InterpreterPlanNonpass)
        );
        assert_eq!(snapshot(&f), snap);
        assert_eq!(f.store.source_read(f.token, true, 0).unwrap(), 5);
    }
}
#[test]
fn scan_r24_dropped_mixed_take_guard_preserves_every_cell_and_both_generations() {
    let mut f = fixture(true, 1);
    make_take(&mut f, false);
    let before = snapshot(&f);
    let ids = maps(&f);
    let task = f
        .store
        .source_task_payload_identity_for_test(f.token)
        .unwrap();
    let owner = f
        .store
        .source_payload_identity_for_test(f.owner_token)
        .unwrap();
    {
        let _guard = CheckedScanTakePublication::prepare(
            &f.module,
            &f.module.functions[f.function],
            f.instruction,
            &mut f.frame,
            &mut f.store,
        )
        .unwrap();
    }
    assert_eq!(snapshot(&f), before);
    assert_eq!(maps(&f), ids);
    assert_eq!(
        f.store
            .source_task_payload_identity_for_test(f.token)
            .unwrap(),
        task
    );
    assert_eq!(
        f.store
            .source_payload_identity_for_test(f.owner_token)
            .unwrap(),
        owner
    );
}
#[test]
fn scan_r24_task_root_abi_and_output_corruption_precede_transfer() {
    for mutation in 0..9 {
        let mut f = fixture(false, 0);
        make_take(&mut f, false);
        let fun = &mut f.module.functions[f.function];
        match mutation {
            0 => fun.abi_signature.params[0].ownership = ParameterOwnership::Consumed,
            1 => fun.abi_signature.params[0].role = AbiParameterRole::HiddenEnvironment,
            2 => {
                fun.ownership_provenance.regions[f.task_region].parent = Some(f.task_region).into()
            }
            3 => fun.ownership_provenance.regions[f.out_region].parent = None.into(),
            4 => {
                fun.ownership_provenance.regions[f.out_region].root = BorrowRoot::OwnedAtom(f.root)
            }
            5 => {
                fun.ownership_provenance.regions[f.out_region].origin = BorrowOrigin::Projection {
                    source: f.source,
                    component: 1,
                }
            }
            6 => {
                fun.values[f.results[0]].ownership = ValueOwnership::Owned {
                    origin: OwnedOrigin::CallResult,
                }
            }
            7 => fun.values[f.task].representation = fun.values[f.owner].representation,
            _ => {
                fun.values[f.task].definition = ValueDefinition::BlockParameter {
                    block: fun.entry_block.unwrap(),
                    index: 1,
                }
            }
        }
        take_refuses(&mut f, Failure::InterpreterPlanNonpass);
    }
}
#[test]
fn scan_r24_import_association_is_requeried_before_take() {
    for mutation in 0..4 {
        let mut f = fixture(true, 0);
        make_take(&mut f, false);
        let fun = &mut f.module.functions[f.function];
        let import = f.import.unwrap();
        match mutation {
            0 => {
                fun.instructions[import].operation = Instruction::P0S2 {
                    operation: P0S2Operation::ReadTask,
                    operands: smallvec![f.slot, f.slot],
                }
            }
            1 => fun.instructions[import].results.clear(),
            2 => {
                fun.ownership_provenance.regions[f.task_region].origin =
                    BorrowOrigin::P0TaskImport {
                        instruction: f.instruction,
                    }
            }
            _ => f.frame.values[f.slot] = Some(RuntimeValue::I64(-1)),
        }
        take_refuses(
            &mut f,
            if mutation == 3 {
                Failure::Index
            } else {
                Failure::InterpreterPlanNonpass
            },
        );
    }
}
#[test]
fn scan_r24_task_generation_mode_and_read_loan_refuse_without_owner_effect() {
    for mutation in 0..4 {
        let mut f = fixture(false, 0);
        make_take(&mut f, false);
        let failure = match mutation {
            0 => {
                f.frame.values[f.task] = Some(RuntimeValue::P0S2Task(P0S2Token::new(
                    f.token.ordinal(),
                    f.token.generation() + 1,
                )));
                Failure::StaleOwner
            }
            1 => {
                f.frame.values[f.task] = Some(RuntimeValue::P0S2Task(P0S2Token::new(99, 1)));
                Failure::StaleOwner
            }
            2 => {
                f.frame.values[f.task] = Some(RuntimeValue::P0S2Task(f.owner_token));
                Failure::WrongMode
            }
            _ => {
                f.store
                    .source_frame_loan_count_for_test(f.token, 1)
                    .unwrap();
                Failure::NotExclusive
            }
        };
        take_refuses(&mut f, failure);
        if mutation == 3 {
            f.store
                .source_frame_loan_count_for_test(f.token, 0)
                .unwrap();
        }
    }
}
#[test]
fn scan_r24_late_output_and_complete_population_fail_before_task_publication() {
    for mutation in 0..6 {
        let mut f = fixture(false, 0);
        make_take(&mut f, false);
        let fun = &mut f.module.functions[f.function];
        match mutation {
            0 => f.frame.values[f.results[1]] = Some(RuntimeValue::Unit),
            1 => {
                f.frame.values = SecondaryMap::from(
                    f.frame
                        .values
                        .values()
                        .take(f.results[1].as_u32() as usize)
                        .cloned()
                        .collect::<Vec<_>>(),
                );
            }
            2 => fun.instructions[f.instruction].results[1] = f.results[0],
            3 => fun.instructions[f.instruction].results[1] = f.owner,
            4 => f.frame.values[f.results[0]] = Some(RuntimeValue::P0S2Owner(f.owner_token)),
            _ => {
                f.frame.owned_values[f.root] = Some(f.results[0]);
            }
        }
        take_refuses(&mut f, Failure::InterpreterPlanNonpass);
    }
}
#[test]
fn scan_r24_kernel_exhaustion_preserves_task_predecessor_and_complete_outputs() {
    let mut f = fixture(true, 0);
    make_take(&mut f, false);
    let before = snapshot(&f);
    let ids = maps(&f);
    let owner = f
        .store
        .source_payload_identity_for_test(f.owner_token)
        .unwrap();
    let task = f
        .store
        .source_task_payload_identity_for_test(f.token)
        .unwrap();
    assert!(take_commit(&mut f, true).is_err());
    assert_eq!(snapshot(&f), before);
    assert_eq!(maps(&f), ids);
    assert_eq!(
        f.store
            .source_payload_identity_for_test(f.owner_token)
            .unwrap(),
        owner
    );
    assert_eq!(
        f.store
            .source_task_payload_identity_for_test(f.token)
            .unwrap(),
        task
    );
    take_commit(&mut f, false).unwrap();
}
#[test]
fn scan_r24_actual_take_hook_preserves_first_failure_after_checked_mixed_commit() {
    let mut f = fixture(true, 0);
    let atom = make_take(&mut f, false);
    let empty = LirModule::new();
    let mut interpreter = Interpreter::validate(&empty).unwrap();
    assert!(
        interpreter
            .scan_project_preflight(&f.module.functions[f.function], f.instruction, &f.frame)
            .is_none()
    );
    let plan = derive_scan_frame_map_plan(&f.module, 1).unwrap();
    interpreter.module = &f.module;
    interpreter.p0_scan_frames =
        Some(acquire_scan_frame_pool(&f.module, 1, plan, plan.requested, &mut None).unwrap());
    interpreter.p0_s2_prepared = Some(f.store);
    interpreter
        .execute_instruction(&f.module.functions[f.function], f.instruction, &mut f.frame)
        .unwrap();
    let Some(RuntimeValue::P0S2Owner(next)) = f.frame.values[f.results[1]] else {
        unreachable!()
    };
    assert_eq!(next.generation(), f.owner_token.generation() + 1);
    assert_eq!(f.frame.owned_values[atom], Some(f.results[1]));
    assert_eq!(
        f.frame.values[f.results[0]],
        Some(RuntimeValue::P0S2Task(f.token))
    );
    interpreter.p0_s2_first_failure = Some(Failure::Index);
    let before = (
        f.frame.values.values().cloned().collect::<Vec<_>>(),
        f.frame.owned_values.values().copied().collect::<Vec<_>>(),
    );
    assert!(
        interpreter
            .execute_instruction(&f.module.functions[f.function], f.instruction, &mut f.frame)
            .is_err()
    );
    assert_eq!(interpreter.p0_s2_first_failure, Some(Failure::Index));
    assert_eq!(
        (
            f.frame.values.values().cloned().collect::<Vec<_>>(),
            f.frame.owned_values.values().copied().collect::<Vec<_>>()
        ),
        before
    );
}
