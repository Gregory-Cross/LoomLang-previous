//! Raw physical components; no source seal, complete report or SCAN admission.
//! All setup, kernel calls and assertions are NOT RUN by this author.
use super::super::FrameId;
use super::*;
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::OwnedOrigin;
use crate::lir::ids::{LirFunctionId, ValueBundleId};
use crate::lir::module::{OwnershipClass, RepresentationKind};
use crate::lir::provenance::OwnershipAtomSource;
use crate::lir::types::p0_s2::P0S2BackingSpec;
use crate::lir::types::{AbiSignature, P0S1Profile, P0S2Token};
use crate::pcg::arena::SourceAnchor;
use cranelift_entity::SecondaryMap;
use smallvec::{SmallVec, smallvec};
super::super::scan_storage::preparation_functions!();
struct Fixture {
    module: LirModule,
    function: LirFunction,
    instruction: InstId,
    source: ValueBundleId,
    owner: ValueId,
    scalar: ValueId,
    remainder: ValueId,
    results: SmallVec<[ValueId; 2]>,
    root: OwnershipAtomId,
    region: BorrowRegionId,
    token: P0S2Token,
    frame: InterpreterFrame,
    store: P0S2PreparedBacking,
}
fn fixture(whole: bool, boolean: bool, field: u16) -> Fixture {
    assert!(field < 2);
    let mut module = LirModule::new();
    let mut table = module.representations.to_builder();
    let scalar_repr = if boolean {
        table.builtins.boolean
    } else {
        table.builtins.machine_i64
    };
    let scalar_ty = if boolean { LirType::Bool } else { LirType::I64 };
    let rest_repr = table.builtins.machine_i64;
    let mut nominal = table.entries[table.builtins.managed_environment].clone();
    nominal.kind = RepresentationKind::P0_I64_SEQUENCE;
    let owner_repr = table.entries.push(nominal);
    let selected = if whole {
        owner_repr
    } else {
        table
            .push_p0_logical_aggregate(
                smallvec![LirType::EnvironmentRef, scalar_ty],
                &[owner_repr, scalar_repr],
                OwnershipClass::Managed,
                module.selected_target.layout(),
            )
            .unwrap()
    };
    let components: SmallVec<[LirType; 4]> = if field == 0 {
        if whole {
            smallvec![LirType::EnvironmentRef, LirType::I64]
        } else {
            smallvec![LirType::EnvironmentRef, scalar_ty, LirType::I64]
        }
    } else if whole {
        smallvec![LirType::I64, LirType::EnvironmentRef]
    } else {
        smallvec![LirType::I64, LirType::EnvironmentRef, scalar_ty]
    };
    let fields = if field == 0 {
        [selected, rest_repr]
    } else {
        [rest_repr, selected]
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
    let mut function = LirFunction::new_runtime_shim(
        "borrow-component".into(),
        AbiSignature {
            params: SmallVec::new(),
            returns: SmallVec::new(),
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::Synthetic,
    );
    let (block, owner, scalar, remainder) = {
        let mut b = LirFunctionBuilder::new(&mut function);
        let block = b.create_block();
        b.set_entry_block(block).unwrap();
        let owner = b.append_block_parameter(
            block,
            owner_repr,
            LirType::EnvironmentRef,
            SourceAnchor::Synthetic,
        );
        let scalar =
            b.append_block_parameter(block, scalar_repr, scalar_ty, SourceAnchor::Synthetic);
        let rest =
            b.append_block_parameter(block, rest_repr, LirType::I64, SourceAnchor::Synthetic);
        (block, owner, scalar, rest)
    };
    let root = function
        .ownership_provenance
        .create_owned_atom(owner_repr, OwnershipAtomSource::Parameter(0));
    function.values[owner].ownership = ValueOwnership::Owned {
        origin: OwnedOrigin::Parameter(0),
    };
    function.values[owner].ownership_atom = Some(root).into();
    let mut selected_values: SmallVec<[ValueId; 4]> = smallvec![owner];
    if !whole {
        selected_values.push(scalar);
    }
    let mut all = selected_values.clone();
    if field == 0 {
        all.push(remainder);
    } else {
        all.insert(0, remainder);
    }
    let atoms = all
        .iter()
        .map(|v| function.values[*v].ownership_atom)
        .collect();
    let source = function
        .ownership_provenance
        .record_bundle_with_field_atoms(all, schema, Some(root), atoms);
    let shapes: Vec<_> = selected_values
        .iter()
        .map(|v| {
            (
                function.values[*v].representation,
                function.values[*v].lir_type,
            )
        })
        .collect();
    let reprs: Vec<_> = shapes.iter().map(|v| v.0).collect();
    let types: Vec<_> = shapes.iter().map(|v| v.1).collect();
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
            values: selected_values,
            owner: None,
        },
        &reprs,
        &types,
        SourceAnchor::Synthetic,
    );
    let ValueDefinition::InstructionResult { instruction, .. } =
        function.values[results[0]].definition
    else {
        unreachable!()
    };
    let alias = function.ownership_provenance.create_borrowed_atom(
        owner_repr,
        BorrowRoot::OwnedAtom(root),
        None,
        BorrowOrigin::Projection {
            source,
            component: if field == 0 { 0 } else { 1 },
        },
    );
    function.values[results[0]].ownership = ValueOwnership::Borrowed {
        source: BorrowSource::Projection,
    };
    function.values[results[0]].ownership_atom = Some(alias).into();
    let OwnershipAtomOrigin::Borrowed { region } =
        function.ownership_provenance.atoms[alias].origin
    else {
        unreachable!()
    };
    let profile = P0S1Profile {
        root_records: 1,
        setup_request_bytes: P0S1Profile::setup_request(1).unwrap() + 8,
        payload_request_bytes: 16,
        initialization_words: 2,
        terminal_records: 1,
    };
    let mut store = P0S2PreparedBacking::prepare(profile, &[P0S2BackingSpec::arena(2)])
        .ok()
        .unwrap();
    let token = store.source_new_zero(2).unwrap();
    let mut frame = InterpreterFrame::new(FrameId::from_u32(0), LirFunctionId::from_u32(0));
    frame.values = SecondaryMap::from(vec![None; function.values.len()]);
    frame.owned_values = SecondaryMap::from(vec![None; function.ownership_provenance.atoms.len()]);
    frame.values[owner] = Some(RuntimeValue::P0S2Owner(token));
    frame.values[scalar] = Some(RuntimeValue::I64(if boolean { 1 } else { 37 }));
    frame.values[remainder] = Some(RuntimeValue::I64(71));
    frame.owned_values[root] = Some(owner);
    Fixture {
        module,
        function,
        instruction,
        source,
        owner,
        scalar,
        remainder,
        results,
        root,
        region,
        token,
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
fn identity(f: &Fixture) -> (usize, usize, usize, usize) {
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
        &f.function,
        f.instruction,
        &mut f.frame,
        &f.store,
    )
    .unwrap()
    .commit();
}
fn refuses(f: &mut Fixture, error: Failure) {
    let before = snapshot(f);
    let ids = identity(f);
    let payload = f.store.source_payload_identity_for_test(f.token).ok();
    let length = f.store.source_length(f.token);
    assert_eq!(
        preflight(&f.module, &f.function, f.instruction, &f.frame, &f.store),
        Err(error)
    );
    assert_eq!(
        CheckedScanBorrowPublication::prepare(
            &f.module,
            &f.function,
            f.instruction,
            &mut f.frame,
            &f.store
        )
        .err(),
        Some(error)
    );
    assert_eq!(snapshot(f), before);
    assert_eq!(identity(f), ids);
    assert_eq!(
        f.store.source_payload_identity_for_test(f.token).ok(),
        payload
    );
    assert_eq!(f.store.source_length(f.token), length);
}
fn append_from_alias(
    f: &mut Fixture,
    take: bool,
) -> (InstId, SmallVec<[ValueId; 2]>, OwnershipAtomId) {
    let schema = f.function.ownership_provenance.bundles[f.source].representation;
    let all: SmallVec<[ValueId; 4]> = smallvec![f.results[0], f.results[1], f.remainder];
    let atoms = all
        .iter()
        .map(|v| f.function.values[*v].ownership_atom)
        .collect();
    let source = f
        .function
        .ownership_provenance
        .record_bundle_with_field_atoms(all, schema, Some(f.root), atoms);
    let reprs = [
        f.function.values[f.results[0]].representation,
        f.function.values[f.results[1]].representation,
    ];
    let types = [LirType::EnvironmentRef, LirType::I64];
    let block = f.function.entry_block.unwrap();
    let results = LirFunctionBuilder::new(&mut f.function).append_instruction(
        block,
        Instruction::P0Project {
            source,
            schema,
            primitive: if take {
                PrivateP0S1Operation::TakeField0
            } else {
                PrivateP0S1Operation::BorrowField0
            },
            field: 0,
            values: f.results.iter().copied().collect(),
            owner: if take { Some(f.owner) } else { None },
        },
        &reprs,
        &types,
        SourceAnchor::Synthetic,
    );
    let ValueDefinition::InstructionResult { instruction, .. } =
        f.function.values[results[0]].definition
    else {
        unreachable!()
    };
    let atom = if take {
        f.function
            .ownership_provenance
            .create_owned_atom(reprs[0], OwnershipAtomSource::CallResult)
    } else {
        f.function.ownership_provenance.create_borrowed_atom(
            reprs[0],
            BorrowRoot::OwnedAtom(f.root),
            Some(f.region),
            BorrowOrigin::Projection {
                source,
                component: 0,
            },
        )
    };
    f.function.values[results[0]].ownership = if take {
        ValueOwnership::Owned {
            origin: OwnedOrigin::CallResult,
        }
    } else {
        ValueOwnership::Borrowed {
            source: BorrowSource::Projection,
        }
    };
    f.function.values[results[0]].ownership_atom = Some(atom).into();
    for id in &results {
        f.frame.values[*id] = None;
    }
    f.frame.owned_values[atom] = None;
    (instruction, results, atom)
}
#[test]
fn scan_r21_borrow_keeps_current_owner_generation_payload_and_storage() {
    let mut f = fixture(false, false, 0);
    let before = snapshot(&f);
    let ids = identity(&f);
    let payload = f.store.source_payload_identity_for_test(f.token).unwrap();
    commit(&mut f);
    assert_eq!(
        f.frame.values[f.owner],
        Some(RuntimeValue::P0S2Owner(f.token))
    );
    assert_eq!(f.frame.owned_values[f.root], Some(f.owner));
    assert_eq!(
        f.frame.values[f.results[0]],
        Some(RuntimeValue::P0S2Owner(f.token))
    );
    assert_eq!(f.frame.values[f.results[1]], Some(RuntimeValue::I64(37)));
    assert_eq!(
        f.frame.owned_values.values().copied().collect::<Vec<_>>(),
        before.1
    );
    assert_eq!(
        f.store.source_payload_identity_for_test(f.token).unwrap(),
        payload
    );
    assert_eq!(identity(&f), ids);
    assert_eq!(f.store.source_read(f.token, false, 0).unwrap(), 0);
}
#[test]
fn scan_r21_dropped_guard_leaves_every_predecessor_cell_exact() {
    let mut f = fixture(false, false, 0);
    let before = snapshot(&f);
    let ids = identity(&f);
    {
        let _guard = CheckedScanBorrowPublication::prepare(
            &f.module,
            &f.function,
            f.instruction,
            &mut f.frame,
            &f.store,
        )
        .unwrap();
    }
    assert_eq!(snapshot(&f), before);
    assert_eq!(identity(&f), ids);
    assert_eq!(f.store.source_length(f.token).unwrap(), 2);
}
#[test]
fn scan_r21_whole_fields_both_offsets_and_bool_companions_publish_complete() {
    for whole in [false, true] {
        for boolean in [false, true] {
            for field in [0, 1] {
                let mut f = fixture(whole, boolean, field);
                let ids = identity(&f);
                commit(&mut f);
                assert_eq!(
                    f.frame.values[f.results[0]],
                    Some(RuntimeValue::P0S2Owner(f.token))
                );
                if !whole {
                    assert_eq!(
                        f.frame.values[f.results[1]],
                        Some(RuntimeValue::I64(if boolean { 1 } else { 37 }))
                    );
                }
                assert_eq!(f.frame.owned_values[f.root], Some(f.owner));
                assert_eq!(identity(&f), ids);
            }
        }
    }
}
#[test]
fn scan_r21_reborrow_joins_exact_parent_root_and_source_component() {
    let mut f = fixture(false, false, 0);
    commit(&mut f);
    let (instruction, results, _) = append_from_alias(&mut f, false);
    let ids = identity(&f);
    CheckedScanBorrowPublication::prepare(
        &f.module,
        &f.function,
        instruction,
        &mut f.frame,
        &f.store,
    )
    .unwrap()
    .commit();
    assert_eq!(
        f.frame.values[results[0]],
        Some(RuntimeValue::P0S2Owner(f.token))
    );
    assert_eq!(f.frame.values[results[1]], Some(RuntimeValue::I64(37)));
    assert_eq!(f.frame.owned_values[f.root], Some(f.owner));
    assert_eq!(identity(&f), ids);
}
#[test]
fn scan_r21_output_origin_root_parent_cycle_and_kind_corruptions_refuse() {
    let changes: [fn(&mut Fixture); 6] = [
        |f| {
            f.function.ownership_provenance.regions[f.region].origin = BorrowOrigin::Projection {
                source: f.source,
                component: 1,
            }
        },
        |f| {
            f.function.ownership_provenance.regions[f.region].root =
                BorrowRoot::ExternalParameter { parameter: 0 }
        },
        |f| f.function.ownership_provenance.regions[f.region].parent = Some(f.region).into(),
        |f| {
            f.function.values[f.results[0]].ownership = ValueOwnership::Owned {
                origin: OwnedOrigin::CallResult,
            }
        },
        |f| f.function.values[f.results[0]].ownership_atom = Some(f.root).into(),
        |f| {
            let atom = f.function.values[f.results[0]]
                .ownership_atom
                .expand()
                .unwrap();
            f.function.ownership_provenance.atoms[atom].representation = None;
        },
    ];
    for change in changes {
        let mut f = fixture(false, false, 0);
        change(&mut f);
        refuses(&mut f, Failure::InterpreterPlanNonpass);
    }
}
#[test]
fn scan_r21_source_primitive_field_and_complete_census_corruptions_refuse() {
    let changes: [fn(&mut Fixture); 5] = [
        |f| {
            if let Instruction::P0Project { field, .. } =
                &mut f.function.instructions[f.instruction].operation
            {
                *field = 1;
            }
        },
        |f| {
            if let Instruction::P0Project { primitive, .. } =
                &mut f.function.instructions[f.instruction].operation
            {
                *primitive = PrivateP0S1Operation::TakeField0;
            }
        },
        |f| {
            if let Instruction::P0Project { values, .. } =
                &mut f.function.instructions[f.instruction].operation
            {
                values.pop();
            }
        },
        |f| {
            f.function.ownership_provenance.bundles[f.source]
                .field_atoms
                .pop();
        },
        |f| {
            let rest = f.remainder;
            f.function.ownership_provenance.bundles[f.source].values[1] = rest;
        },
    ];
    for change in changes {
        let mut f = fixture(false, false, 0);
        change(&mut f);
        refuses(&mut f, Failure::InterpreterPlanNonpass);
    }
}
#[test]
fn scan_r21_late_input_and_output_refusal_never_partially_publish() {
    let changes: [fn(&mut Fixture); 4] = [
        |f| f.frame.values[f.scalar] = None,
        |f| f.frame.values[f.scalar] = Some(RuntimeValue::Unit),
        |f| f.frame.values[f.results[1]] = Some(RuntimeValue::Unit),
        |f| {
            f.function.values[f.results[1]].definition = ValueDefinition::InstructionResult {
                instruction: f.instruction,
                index: 0,
            }
        },
    ];
    for change in changes {
        let mut f = fixture(false, false, 0);
        change(&mut f);
        refuses(&mut f, Failure::InterpreterPlanNonpass);
    }
}
#[test]
fn scan_r21_duplicate_alias_and_unselected_input_destinations_refuse() {
    let mut f = fixture(false, false, 0);
    f.function.instructions[f.instruction].results[1] = f.results[0];
    refuses(&mut f, Failure::InterpreterPlanNonpass);
    let mut f = fixture(false, false, 0);
    f.function.instructions[f.instruction].results[1] = f.remainder;
    refuses(&mut f, Failure::InterpreterPlanNonpass);
    let mut f = fixture(false, false, 0);
    f.frame.owned_values[f.root] = Some(f.results[0]);
    refuses(&mut f, Failure::InterpreterPlanNonpass);
}
#[test]
fn scan_r21_stale_generation_and_missing_root_binding_preserve_actual_owner() {
    let mut f = fixture(false, false, 0);
    let current = f.store.source_transfer(f.token).unwrap();
    refuses(&mut f, Failure::StaleOwner);
    assert_eq!(f.store.source_length(current).unwrap(), 2);
    let mut f = fixture(false, false, 0);
    f.frame.owned_values[f.root] = None;
    refuses(&mut f, Failure::InterpreterPlanNonpass);
}
#[test]
fn scan_r21_live_read_loan_and_wrong_store_mode_refuse_without_publication() {
    let mut f = fixture(false, false, 0);
    f.store
        .source_frame_loan_count_for_test(f.token, 1)
        .unwrap();
    refuses(&mut f, Failure::NotExclusive);
    f.store
        .source_frame_loan_count_for_test(f.token, 0)
        .unwrap();
    assert_eq!(f.store.source_length(f.token).unwrap(), 2);
    let mut f = fixture(false, false, 0);
    let profile = P0S1Profile {
        root_records: 1,
        setup_request_bytes: P0S1Profile::setup_request(1).unwrap() + 8,
        payload_request_bytes: 16,
        initialization_words: 4,
        terminal_records: 1,
    };
    f.store = P0S2PreparedBacking::prepare(profile, &[P0S2BackingSpec::task(2)])
        .ok()
        .unwrap();
    f.store.source_import(&[3, 4]).unwrap();
    f.token = f.store.source_task(0).unwrap();
    f.frame.values[f.owner] = Some(RuntimeValue::P0S2Owner(f.token));
    refuses(&mut f, Failure::WrongMode);
}
#[test]
fn scan_r21_borrow_then_existing_take_publishes_one_successor() {
    let mut f = fixture(false, false, 0);
    commit(&mut f);
    let (instruction, results, atom) = append_from_alias(&mut f, true);
    let payload = f.store.source_payload_identity_for_test(f.token).unwrap();
    let next = super::super::scan_project::CheckedScanTakePublication::prepare(
        &f.module,
        &f.function,
        instruction,
        &mut f.frame,
        &mut f.store,
    )
    .unwrap()
    .commit(false)
    .unwrap();
    assert_eq!(next.generation(), f.token.generation() + 1);
    assert_eq!(f.frame.values[f.owner], None);
    assert_eq!(f.frame.owned_values[f.root], None);
    assert_eq!(f.frame.owned_values[atom], Some(results[0]));
    assert_eq!(
        f.frame.values[results[0]],
        Some(RuntimeValue::P0S2Owner(next))
    );
    let successor_payload = f.store.source_payload_identity_for_test(next).unwrap();
    assert_eq!(successor_payload.0, payload.0);
    assert_eq!(successor_payload.1, payload.1 + 1);
    assert_eq!(successor_payload.1, next.generation());
    assert_eq!(f.store.source_length(f.token), Err(Failure::StaleOwner));
    // Stale raw aliases are not a second current root; no source-level loan-end
    // or complete cleanup result is claimed by this component sequence.
    assert_eq!(
        preflight(&f.module, &f.function, f.instruction, &f.frame, &f.store),
        Err(Failure::InterpreterPlanNonpass)
    );
}
#[test]
fn scan_r21_reborrow_parent_cycle_refuses_in_bounded_chain() {
    let mut f = fixture(false, false, 0);
    commit(&mut f);
    let (instruction, _, _) = append_from_alias(&mut f, false);
    f.instruction = instruction;
    f.function.ownership_provenance.regions[f.region].parent = Some(f.region).into();
    refuses(&mut f, Failure::InterpreterPlanNonpass);
}
#[test]
fn scan_r21_actual_instruction_hook_keeps_non_scan_path_and_first_status() {
    let mut f = fixture(false, false, 0);
    let empty = LirModule::new();
    let mut interpreter = Interpreter::validate(&empty).unwrap();
    assert!(
        interpreter
            .scan_borrow(&f.function, f.instruction, &mut f.frame)
            .is_none()
    );
    let id = f.module.functions.push(f.function);
    let function = &f.module.functions[id];
    let plan = derive_scan_frame_map_plan(&f.module, 1).unwrap();
    interpreter.module = &f.module;
    interpreter.p0_scan_frames =
        Some(acquire_scan_frame_pool(&f.module, 1, plan, plan.requested, &mut None).unwrap());
    interpreter.p0_s2_prepared = Some(f.store);
    interpreter
        .execute_instruction(function, f.instruction, &mut f.frame)
        .unwrap();
    assert_eq!(
        f.frame.values[f.results[0]],
        Some(RuntimeValue::P0S2Owner(f.token))
    );
    assert_eq!(f.frame.owned_values[f.root], Some(f.owner));
    interpreter.p0_s2_first_failure = Some(Failure::Index);
    f.frame.values[f.scalar] = None;
    let before = f.frame.values.values().cloned().collect::<Vec<_>>();
    assert!(
        interpreter
            .execute_instruction(function, f.instruction, &mut f.frame)
            .is_err()
    );
    assert_eq!(interpreter.p0_s2_first_failure, Some(Failure::Index));
    assert_eq!(f.frame.values.values().cloned().collect::<Vec<_>>(), before);
}
