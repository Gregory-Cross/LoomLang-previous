//! Raw component controls only. All setup, assertions and kernel calls are
//! NOT RUN by this author. No source seal, global lifetime or SCAN admission.
use super::super::FrameId;
use super::*;
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::OwnedOrigin;
use crate::lir::ids::{LirFunctionId, ValueBundleId};
use crate::lir::module::{OwnershipClass, RepresentationKind};
use crate::lir::provenance::OwnershipAtomSource;
use crate::lir::types::p0_s2::P0S2BackingSpec;
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiSignature, P0S1Profile, P0S2Operation, P0S2Token,
    ParameterOwnership,
};
use crate::pcg::arena::SourceAnchor;
use cranelift_entity::SecondaryMap;
use smallvec::{SmallVec, smallvec};
super::super::scan_storage::preparation_functions!();

struct Fixture {
    module: LirModule,
    function: LirFunctionId,
    instruction: InstId,
    import: Option<InstId>,
    slot: ValueId,
    task: ValueId,
    owner: ValueId,
    scalar: ValueId,
    source: ValueBundleId,
    results: SmallVec<[ValueId; 2]>,
    task_region: BorrowRegionId,
    out_region: BorrowRegionId,
    root: OwnershipAtomId,
    token: P0S2Token,
    owner_token: P0S2Token,
    frame: InterpreterFrame,
    store: P0S2PreparedBacking,
}
fn fixture(imported: bool, field: u16) -> Fixture {
    assert!(field < 2);
    let mut module = LirModule::new();
    let mut table = module.representations.to_builder();
    let scalar_repr = table.builtins.machine_i64;
    let mut owner = table.entries[table.builtins.managed_environment].clone();
    owner.kind = RepresentationKind::P0_I64_SEQUENCE;
    let owner_repr = table.entries.push(owner.clone());
    owner.ownership = OwnershipClass::BorrowableReference;
    let task_repr = table.entries.push(owner);
    let selected = table
        .push_p0_logical_aggregate(
            smallvec![LirType::EnvironmentRef, LirType::EnvironmentRef],
            &[task_repr, owner_repr],
            OwnershipClass::Managed,
            module.selected_target.layout(),
        )
        .unwrap();
    let fields = if field == 0 {
        [selected, scalar_repr]
    } else {
        [scalar_repr, selected]
    };
    let components = if field == 0 {
        smallvec![
            LirType::EnvironmentRef,
            LirType::EnvironmentRef,
            LirType::I64
        ]
    } else {
        smallvec![
            LirType::I64,
            LirType::EnvironmentRef,
            LirType::EnvironmentRef
        ]
    };
    let schema = table
        .push_p0_logical_aggregate(
            components,
            &fields,
            OwnershipClass::Managed,
            module.selected_target.layout(),
        )
        .unwrap();
    module.representations = table.freeze().unwrap();
    let parameter = |ty, representation, ownership| AbiParameter {
        ty,
        representation,
        ownership,
        role: AbiParameterRole::User,
    };
    let signature = AbiSignature {
        params: smallvec![
            parameter(
                if imported {
                    LirType::I64
                } else {
                    LirType::EnvironmentRef
                },
                if imported { scalar_repr } else { task_repr },
                if imported {
                    ParameterOwnership::Trivial
                } else {
                    ParameterOwnership::Borrowed
                }
            ),
            parameter(
                LirType::EnvironmentRef,
                owner_repr,
                ParameterOwnership::Consumed
            ),
            parameter(LirType::I64, scalar_repr, ParameterOwnership::Trivial)
        ],
        returns: SmallVec::new(),
        sum_groups: Vec::new(),
        custody_profile: None,
    };
    let mut function = LirFunction::new_runtime_shim(
        "task-borrow-component".into(),
        signature,
        SourceAnchor::Synthetic,
    );
    let (block, slot, arena, scalar) = {
        let mut b = LirFunctionBuilder::new(&mut function);
        let block = b.create_block();
        b.set_entry_block(block).unwrap();
        let slot = b.append_block_parameter(
            block,
            if imported { scalar_repr } else { task_repr },
            if imported {
                LirType::I64
            } else {
                LirType::EnvironmentRef
            },
            SourceAnchor::Synthetic,
        );
        let arena = b.append_block_parameter(
            block,
            owner_repr,
            LirType::EnvironmentRef,
            SourceAnchor::Synthetic,
        );
        let scalar =
            b.append_block_parameter(block, scalar_repr, LirType::I64, SourceAnchor::Synthetic);
        (block, slot, arena, scalar)
    };
    let root = function
        .ownership_provenance
        .create_owned_atom(owner_repr, OwnershipAtomSource::Parameter(1));
    function.values[arena].ownership = ValueOwnership::Owned {
        origin: OwnedOrigin::Parameter(1),
    };
    function.values[arena].ownership_atom = Some(root).into();
    let (task, import) = if imported {
        let value = LirFunctionBuilder::new(&mut function).append_instruction(
            block,
            Instruction::P0S2 {
                operation: P0S2Operation::Import,
                operands: smallvec![slot],
            },
            &[task_repr],
            &[LirType::EnvironmentRef],
            SourceAnchor::Synthetic,
        )[0];
        let ValueDefinition::InstructionResult { instruction, .. } =
            function.values[value].definition
        else {
            unreachable!()
        };
        let atom = function.ownership_provenance.create_borrowed_atom(
            task_repr,
            BorrowRoot::P0TaskImport { instruction },
            None,
            BorrowOrigin::P0TaskImport { instruction },
        );
        function.values[value].ownership = ValueOwnership::Borrowed {
            source: BorrowSource::Projection,
        };
        function.values[value].ownership_atom = Some(atom).into();
        (value, Some(instruction))
    } else {
        LirFunctionBuilder::new(&mut function)
            .annotate_declared_borrowed_entry_parameter(block, 0)
            .unwrap();
        (slot, None)
    };
    let task_atom = function.values[task].ownership_atom.expand().unwrap();
    let OwnershipAtomOrigin::Borrowed {
        region: task_region,
    } = function.ownership_provenance.atoms[task_atom].origin
    else {
        unreachable!()
    };
    let task_root = function.ownership_provenance.regions[task_region].root;
    let all = if field == 0 {
        smallvec![task, arena, scalar]
    } else {
        smallvec![scalar, task, arena]
    };
    let atoms = all
        .iter()
        .map(|id| function.values[*id].ownership_atom)
        .collect();
    let source = function
        .ownership_provenance
        .record_bundle_with_field_atoms(all, schema, Some(root), atoms);
    let results = LirFunctionBuilder::new(&mut function).append_instruction(
        block,
        Instruction::P0Project {
            source,
            schema,
            primitive: if field == 0 {
                PrivateP0S1Operation::BorrowField0
            } else {
                PrivateP0S1Operation::BorrowField1
            },
            field,
            values: smallvec![task, arena],
            owner: None,
        },
        &[task_repr, owner_repr],
        &[LirType::EnvironmentRef, LirType::EnvironmentRef],
        SourceAnchor::Synthetic,
    );
    let ValueDefinition::InstructionResult { instruction, .. } =
        function.values[results[0]].definition
    else {
        unreachable!()
    };
    let offset = if field == 0 { 0 } else { 1 };
    let out = function.ownership_provenance.create_borrowed_atom(
        task_repr,
        task_root,
        Some(task_region),
        BorrowOrigin::Projection {
            source,
            component: offset,
        },
    );
    let alias = function.ownership_provenance.create_borrowed_atom(
        owner_repr,
        BorrowRoot::OwnedAtom(root),
        None,
        BorrowOrigin::Projection {
            source,
            component: offset + 1,
        },
    );
    for (id, atom) in [(results[0], out), (results[1], alias)] {
        function.values[id].ownership = ValueOwnership::Borrowed {
            source: BorrowSource::Projection,
        };
        function.values[id].ownership_atom = Some(atom).into();
    }
    let OwnershipAtomOrigin::Borrowed { region: out_region } =
        function.ownership_provenance.atoms[out].origin
    else {
        unreachable!()
    };
    let profile = P0S1Profile {
        root_records: 2,
        setup_request_bytes: P0S1Profile::setup_request(2).unwrap() + 8,
        payload_request_bytes: 32,
        // Two task words are zeroed and copied; two arena words are zeroed.
        initialization_words: 2 * 2 + 2,
        terminal_records: 2,
    };
    let mut store = P0S2PreparedBacking::prepare(
        profile,
        &[P0S2BackingSpec::task(2), P0S2BackingSpec::arena(2)],
    )
    .ok()
    .unwrap();
    store.source_import(&[5, 8]).unwrap();
    let token = store.source_task(0).unwrap();
    let owner_token = store.source_new_zero(2).unwrap();
    let id = module.functions.push(function);
    let mut frame = InterpreterFrame::new(FrameId::from_u32(0), id);
    frame.values = SecondaryMap::from(vec![None; module.functions[id].values.len()]);
    frame.owned_values =
        SecondaryMap::from(vec![
            None;
            module.functions[id].ownership_provenance.atoms.len()
        ]);
    frame.values[task] = Some(RuntimeValue::P0S2Task(token));
    if imported {
        frame.values[slot] = Some(RuntimeValue::I64(0));
    }
    frame.values[arena] = Some(RuntimeValue::P0S2Owner(owner_token));
    frame.values[scalar] = Some(RuntimeValue::I64(71));
    frame.owned_values[root] = Some(arena);
    Fixture {
        module,
        function: id,
        instruction,
        import,
        slot,
        task,
        owner: arena,
        scalar,
        source,
        results,
        task_region,
        out_region,
        root,
        token,
        owner_token,
        frame,
        store,
    }
}
fn snapshot(f: &Fixture) -> (Vec<Option<RuntimeValue>>, Vec<Option<ValueId>>) {
    (
        f.frame.values.values().cloned().collect(),
        f.frame.owned_values.values().copied().collect(),
    )
}
fn maps(f: &Fixture) -> (usize, usize, usize, usize) {
    (
        f.frame.values.values().as_slice().as_ptr() as usize,
        f.frame.values.capacity(),
        f.frame.owned_values.values().as_slice().as_ptr() as usize,
        f.frame.owned_values.capacity(),
    )
}
fn commit(f: &mut Fixture) {
    CheckedScanBorrowPublication::prepare(
        &f.module,
        &f.module.functions[f.function],
        f.instruction,
        &mut f.frame,
        &f.store,
    )
    .unwrap()
    .commit();
}
fn refuses(f: &mut Fixture, expected: Failure) {
    let before = snapshot(f);
    let ids = maps(f);
    let identity = f.store.source_task_payload_identity_for_test(f.token).ok();
    let owner = f.store.source_payload_identity_for_test(f.owner_token).ok();
    assert_eq!(
        preflight(
            &f.module,
            &f.module.functions[f.function],
            f.instruction,
            &f.frame,
            &f.store
        ),
        Err(expected)
    );
    assert_eq!(
        CheckedScanBorrowPublication::prepare(
            &f.module,
            &f.module.functions[f.function],
            f.instruction,
            &mut f.frame,
            &f.store
        )
        .err(),
        Some(expected)
    );
    assert_eq!(snapshot(f), before);
    assert_eq!(maps(f), ids);
    assert_eq!(
        f.store.source_task_payload_identity_for_test(f.token).ok(),
        identity
    );
    assert_eq!(
        f.store.source_payload_identity_for_test(f.owner_token).ok(),
        owner
    );
}
#[test]
fn scan_r23_task_parameter_and_import_mix_with_arena_in_both_fields() {
    for imported in [false, true] {
        for field in [0, 1] {
            let mut f = fixture(imported, field);
            let ids = maps(&f);
            let token = f.token;
            let owner = f.owner_token;
            let identity = f.store.source_task_payload_identity_for_test(token).unwrap();
            commit(&mut f);
            assert_eq!(
                f.frame.values[f.results[0]],
                Some(RuntimeValue::P0S2Task(token))
            );
            assert_eq!(
                f.frame.values[f.results[1]],
                Some(RuntimeValue::P0S2Owner(owner))
            );
            assert_eq!(f.frame.values[f.task], Some(RuntimeValue::P0S2Task(token)));
            assert_eq!(f.frame.owned_values[f.root], Some(f.owner));
            assert_eq!(maps(&f), ids);
            assert_eq!(
                f.store.source_task_payload_identity_for_test(token).unwrap(),
                identity
            );
            assert_eq!(f.store.source_read(token, true, 0).unwrap(), 5);
            assert_eq!(f.store.source_read(owner, false, 0).unwrap(), 0);
        }
    }
}
#[test]
fn scan_r23_dropped_task_guard_has_no_publication_or_root_effect() {
    let mut f = fixture(false, 0);
    let before = snapshot(&f);
    let ids = maps(&f);
    {
        let _guard = CheckedScanBorrowPublication::prepare(
            &f.module,
            &f.module.functions[f.function],
            f.instruction,
            &mut f.frame,
            &f.store,
        )
        .unwrap();
    }
    assert_eq!(snapshot(&f), before);
    assert_eq!(maps(&f), ids);
    assert_eq!(f.store.source_read(f.token, true, 1).unwrap(), 8);
}
#[test]
fn scan_r23_parameter_abi_root_and_definition_corruptions_refuse() {
    for mutation in 0..8 {
        let mut f = fixture(false, 0);
        let fun = &mut f.module.functions[f.function];
        match mutation {
            0 => fun.abi_signature.params[0].ownership = ParameterOwnership::Consumed,
            1 => fun.abi_signature.params[0].role = AbiParameterRole::HiddenEnvironment,
            2 => fun.abi_signature.params[0].representation = fun.values[f.owner].representation,
            3 => {
                fun.values[f.task].definition = ValueDefinition::BlockParameter {
                    block: fun.entry_block.unwrap(),
                    index: 1,
                }
            }
            4 => {
                fun.ownership_provenance.regions[f.task_region].root =
                    BorrowRoot::ExternalParameter { parameter: 1 }
            }
            5 => {
                fun.ownership_provenance.regions[f.task_region].origin =
                    BorrowOrigin::Parameter { parameter: 1 }
            }
            6 => {
                fun.ownership_provenance.regions[f.task_region].parent = Some(f.task_region).into()
            }
            _ => {
                fun.values[f.task].ownership = ValueOwnership::Borrowed {
                    source: BorrowSource::HiddenEnvironment,
                }
            }
        }
        refuses(&mut f, Failure::InterpreterPlanNonpass);
    }
}
#[test]
fn scan_r23_import_producer_mode_slot_and_arity_are_exact() {
    for mutation in 0..7 {
        let mut f = fixture(true, 0);
        let fun = &mut f.module.functions[f.function];
        let import = f.import.unwrap();
        match mutation {
            0 => {
                fun.ownership_provenance.regions[f.task_region].root = BorrowRoot::P0TaskImport {
                    instruction: f.instruction,
                }
            }
            1 => {
                fun.values[f.task].definition = ValueDefinition::InstructionResult {
                    instruction: import,
                    index: 1,
                }
            }
            2 => {
                fun.instructions[import].operation = Instruction::P0S2 {
                    operation: P0S2Operation::ReadTask,
                    operands: smallvec![f.slot, f.slot],
                }
            }
            3 => {
                fun.instructions[import].results.clear();
            }
            4 => f.frame.values[f.slot] = Some(RuntimeValue::Unit),
            5 => fun.values[f.slot].ownership_atom = Some(f.root).into(),
            _ => {
                fun.ownership_provenance.regions[f.task_region].origin =
                    BorrowOrigin::P0TaskImport {
                        instruction: f.instruction,
                    }
            }
        }
        refuses(&mut f, Failure::InterpreterPlanNonpass);
    }
    let mut f = fixture(true, 0);
    f.frame.values[f.slot] = Some(RuntimeValue::I64(1));
    refuses(&mut f, Failure::Index);
}
#[test]
fn scan_r23_output_root_parent_origin_and_nominal_class_corruptions_refuse() {
    for mutation in 0..6 {
        let mut f = fixture(false, 0);
        let fun = &mut f.module.functions[f.function];
        match mutation {
            0 => {
                fun.ownership_provenance.regions[f.out_region].root = BorrowRoot::OwnedAtom(f.root)
            }
            1 => fun.ownership_provenance.regions[f.out_region].parent = None.into(),
            2 => {
                fun.ownership_provenance.regions[f.out_region].origin = BorrowOrigin::Projection {
                    source: f.source,
                    component: 1,
                }
            }
            3 => {
                fun.values[f.results[0]].ownership = ValueOwnership::Owned {
                    origin: OwnedOrigin::CallResult,
                }
            }
            4 => fun.values[f.results[0]].representation = fun.values[f.owner].representation,
            _ => {
                fun.ownership_provenance.regions[f.out_region].origin =
                    BorrowOrigin::Parameter { parameter: 0 }
            }
        }
        refuses(&mut f, Failure::InterpreterPlanNonpass);
    }
}
#[test]
fn scan_r23_actual_module_function_frame_association_is_required() {
    let mut f = fixture(false, 0);
    f.frame.function = LirFunctionId::from_u32(7);
    refuses(&mut f, Failure::InterpreterPlanNonpass);
    let f = fixture(false, 0);
    let other = fixture(false, 0);
    let before = snapshot(&f);
    assert_eq!(
        preflight(
            &f.module,
            &other.module.functions[other.function],
            f.instruction,
            &f.frame,
            &f.store
        ),
        Err(Failure::InterpreterPlanNonpass)
    );
    assert_eq!(snapshot(&f), before);
}
#[test]
fn scan_r23_stale_unknown_root_wrong_mode_and_active_read_loan_refuse() {
    let mut f = fixture(false, 0);
    f.frame.values[f.task] = Some(RuntimeValue::P0S2Task(P0S2Token::new(
        f.token.ordinal(),
        f.token.generation() + 1,
    )));
    refuses(&mut f, Failure::StaleOwner);
    let mut f = fixture(false, 0);
    f.frame.values[f.task] = Some(RuntimeValue::P0S2Task(P0S2Token::new(99, 1)));
    refuses(&mut f, Failure::StaleOwner);
    let mut f = fixture(false, 0);
    f.frame.values[f.task] = Some(RuntimeValue::P0S2Task(f.owner_token));
    refuses(&mut f, Failure::WrongMode);
    let mut f = fixture(false, 0);
    f.store
        .source_frame_loan_count_for_test(f.token, 1)
        .unwrap();
    refuses(&mut f, Failure::NotExclusive);
    f.store
        .source_frame_loan_count_for_test(f.token, 0)
        .unwrap();
    commit(&mut f);
}
#[test]
fn scan_r23_late_dirty_or_absent_result_does_not_partially_publish_task() {
    let mut f = fixture(false, 0);
    f.frame.values[f.results[1]] = Some(RuntimeValue::Unit);
    refuses(&mut f, Failure::InterpreterPlanNonpass);
    let mut f = fixture(false, 0);
    f.frame.values = SecondaryMap::from(
        f.frame
            .values
            .values()
            .take(f.results[1].as_u32() as usize)
            .cloned()
            .collect::<Vec<_>>(),
    );
    refuses(&mut f, Failure::InterpreterPlanNonpass);
    let mut f = fixture(false, 0);
    f.frame.values[f.results[0]] = Some(RuntimeValue::P0S2Owner(f.owner_token));
    refuses(&mut f, Failure::InterpreterPlanNonpass);
}
fn reborrow(f: &mut Fixture) -> (InstId, SmallVec<[ValueId; 2]>, BorrowRegionId) {
    // Fixture setup may grow maps; no allocation/no-growth claim includes setup.
    let fun = &mut f.module.functions[f.function];
    let schema = fun.ownership_provenance.bundles[f.source].representation;
    let all = smallvec![f.results[0], f.results[1], f.scalar];
    let atoms = all.iter().map(|v| fun.values[*v].ownership_atom).collect();
    let source =
        fun.ownership_provenance
            .record_bundle_with_field_atoms(all, schema, Some(f.root), atoms);
    let reprs = [
        fun.values[f.task].representation,
        fun.values[f.owner].representation,
    ];
    let block = fun.entry_block.unwrap();
    let result = LirFunctionBuilder::new(fun).append_instruction(
        block,
        Instruction::P0Project {
            source,
            schema,
            primitive: PrivateP0S1Operation::BorrowField0,
            field: 0,
            values: f.results.clone().into_iter().collect(),
            owner: None,
        },
        &reprs,
        &[LirType::EnvironmentRef, LirType::EnvironmentRef],
        SourceAnchor::Synthetic,
    );
    let ValueDefinition::InstructionResult { instruction, .. } = fun.values[result[0]].definition
    else {
        unreachable!()
    };
    let owner_alias = fun.values[f.results[1]].ownership_atom.expand().unwrap();
    let OwnershipAtomOrigin::Borrowed {
        region: owner_region,
    } = fun.ownership_provenance.atoms[owner_alias].origin
    else {
        unreachable!()
    };
    let root = fun.ownership_provenance.regions[f.out_region].root;
    let task_alias = fun.ownership_provenance.create_borrowed_atom(
        reprs[0],
        root,
        Some(f.out_region),
        BorrowOrigin::Projection {
            source,
            component: 0,
        },
    );
    let arena_alias = fun.ownership_provenance.create_borrowed_atom(
        reprs[1],
        BorrowRoot::OwnedAtom(f.root),
        Some(owner_region),
        BorrowOrigin::Projection {
            source,
            component: 1,
        },
    );
    for (value, atom) in [(result[0], task_alias), (result[1], arena_alias)] {
        fun.values[value].ownership = ValueOwnership::Borrowed {
            source: BorrowSource::Projection,
        };
        fun.values[value].ownership_atom = Some(atom).into();
    }
    let OwnershipAtomOrigin::Borrowed { region } =
        fun.ownership_provenance.atoms[task_alias].origin
    else {
        unreachable!()
    };
    let mut values = f.frame.values.values().cloned().collect::<Vec<_>>();
    values.resize(fun.values.len(), None);
    f.frame.values = SecondaryMap::from(values);
    let mut atoms = f.frame.owned_values.values().copied().collect::<Vec<_>>();
    atoms.resize(fun.ownership_provenance.atoms.len(), None);
    f.frame.owned_values = SecondaryMap::from(atoms);
    (instruction, result, region)
}
#[test]
fn scan_r23_reborrow_checks_the_actual_producer_and_parent_chain() {
    for imported in [false, true] {
        let mut f = fixture(imported, 0);
        commit(&mut f);
        let (instruction, results, _) = reborrow(&mut f);
        CheckedScanBorrowPublication::prepare(
            &f.module,
            &f.module.functions[f.function],
            instruction,
            &mut f.frame,
            &f.store,
        )
        .unwrap()
        .commit();
        assert_eq!(
            f.frame.values[results[0]],
            Some(RuntimeValue::P0S2Task(f.token))
        );
        assert_eq!(f.frame.owned_values[f.root], Some(f.owner));
    }
}
#[test]
fn scan_r23_reborrow_parent_cycle_and_wrong_producer_refuse_boundedly() {
    for mutation in 0..4 {
        let mut f = fixture(false, 0);
        commit(&mut f);
        let (instruction, _, _) = reborrow(&mut f);
        f.instruction = instruction;
        let fun = &mut f.module.functions[f.function];
        match mutation {
            0 => fun.ownership_provenance.regions[f.out_region].parent = Some(f.out_region).into(),
            1 => {
                fun.values[f.results[0]].definition = ValueDefinition::InstructionResult {
                    instruction,
                    index: 0,
                }
            }
            2 => {
                fun.ownership_provenance.regions[f.out_region].origin = BorrowOrigin::Projection {
                    source: f.source,
                    component: 1,
                }
            }
            _ => fun.values[f.results[0]].representation = fun.values[f.owner].representation,
        }
        refuses(&mut f, Failure::InterpreterPlanNonpass);
    }
}
#[test]
fn scan_r23_actual_instruction_hook_preserves_prior_first_status() {
    let mut f = fixture(false, 0);
    let empty = LirModule::new();
    let mut interpreter = Interpreter::validate(&empty).unwrap();
    assert!(
        interpreter
            .scan_borrow(&f.module.functions[f.function], f.instruction, &mut f.frame)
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
    assert_eq!(
        f.frame.values[f.results[0]],
        Some(RuntimeValue::P0S2Task(f.token))
    );
    interpreter.p0_s2_first_failure = Some(Failure::Index);
    f.frame.values[f.task] = Some(RuntimeValue::Unit);
    let before = f.frame.values.values().cloned().collect::<Vec<_>>();
    assert!(
        interpreter
            .execute_instruction(&f.module.functions[f.function], f.instruction, &mut f.frame)
            .is_err()
    );
    assert_eq!(interpreter.p0_s2_first_failure, Some(Failure::Index));
    assert_eq!(f.frame.values.values().cloned().collect::<Vec<_>>(), before);
}

#[path = "r24_tests.rs"]
mod r24_tests;
