use super::super::FrameId;
use super::*;
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::ids::{LirFunctionId, ValueBundleId};
use crate::lir::module::{OwnershipClass, RepresentationKind};
use crate::lir::types::p0_s2::P0S2BackingSpec;
use crate::lir::types::{AbiSignature, P0S1Profile};
use crate::pcg::arena::SourceAnchor;
use cranelift_entity::SecondaryMap;
use smallvec::{SmallVec, smallvec};
super::super::scan_storage::preparation_functions!();

// Deliberately raw physical components. Neither this builder nor Interpreter's
// empty baseline supplies private source authority, ownership reports or SCAN
// admission. No test or fixture acquisition was run by this author.
struct Fixture {
    module: LirModule,
    function: LirFunction,
    instruction: InstId,
    source: ValueBundleId,
    owner: ValueId,
    scalar: ValueId,
    results: SmallVec<[ValueId; 2]>,
    owner_atom: OwnershipAtomId,
    result_atom: OwnershipAtomId,
    frame: InterpreterFrame,
    store: P0S2PreparedBacking,
    token: P0S2Token,
}
fn fixture() -> Fixture {
    let mut module = LirModule::new();
    let mut table = module.representations.to_builder();
    let scalar_repr = table.builtins.machine_i64;
    let mut nominal = table.entries[table.builtins.managed_environment].clone();
    nominal.kind = RepresentationKind::P0_I64_SEQUENCE;
    let owner_repr = table.entries.push(nominal);
    let pair = table
        .push_p0_logical_aggregate(
            smallvec![LirType::EnvironmentRef, LirType::I64],
            &[owner_repr, scalar_repr],
            OwnershipClass::Managed,
            module.selected_target.layout(),
        )
        .unwrap();
    let schema = table
        .push_p0_logical_aggregate(
            smallvec![LirType::EnvironmentRef, LirType::I64, LirType::I64],
            &[pair, scalar_repr],
            OwnershipClass::Managed,
            module.selected_target.layout(),
        )
        .unwrap();
    module.representations = table.freeze().unwrap();
    let mut function = LirFunction::new_runtime_shim(
        "take-publication-component".into(),
        AbiSignature {
            params: SmallVec::new(),
            returns: SmallVec::new(),
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::Synthetic,
    );
    let (block, owner, scalar, remainder) = {
        let mut builder = LirFunctionBuilder::new(&mut function);
        let block = builder.create_block();
        builder.set_entry_block(block).unwrap();
        let owner = builder.append_block_parameter(
            block,
            owner_repr,
            LirType::EnvironmentRef,
            SourceAnchor::Synthetic,
        );
        let scalar = builder.append_block_parameter(
            block,
            scalar_repr,
            LirType::I64,
            SourceAnchor::Synthetic,
        );
        let remainder = builder.append_block_parameter(
            block,
            scalar_repr,
            LirType::I64,
            SourceAnchor::Synthetic,
        );
        (block, owner, scalar, remainder)
    };
    let owner_atom = function
        .ownership_provenance
        .create_owned_atom(owner_repr, OwnershipAtomSource::Parameter(0));
    function.values[owner].ownership = ValueOwnership::Owned {
        origin: OwnedOrigin::Parameter(0),
    };
    function.values[owner].ownership_atom = Some(owner_atom).into();
    let source = function
        .ownership_provenance
        .record_bundle_with_field_atoms(
            smallvec![owner, scalar, remainder],
            schema,
            Some(owner_atom),
            smallvec![Some(owner_atom).into(), None.into(), None.into()],
        );
    let results = LirFunctionBuilder::new(&mut function).append_instruction(
        block,
        Instruction::P0Project {
            source,
            schema,
            primitive: PrivateP0S1Operation::TakeField0,
            field: 0,
            values: smallvec![owner, scalar],
            owner: Some(owner),
        },
        &[owner_repr, scalar_repr],
        &[LirType::EnvironmentRef, LirType::I64],
        SourceAnchor::Synthetic,
    );
    let ValueDefinition::InstructionResult { instruction, .. } =
        function.values[results[0]].definition
    else {
        panic!("component result");
    };
    let result_atom = function
        .ownership_provenance
        .create_owned_atom(owner_repr, OwnershipAtomSource::CallResult);
    function.values[results[0]].ownership = ValueOwnership::Owned {
        origin: OwnedOrigin::CallResult,
    };
    function.values[results[0]].ownership_atom = Some(result_atom).into();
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
    frame.values[scalar] = Some(RuntimeValue::I64(37));
    frame.values[remainder] = Some(RuntimeValue::I64(71));
    frame.owned_values[owner_atom] = Some(owner);
    Fixture {
        module,
        function,
        instruction,
        source,
        owner,
        scalar,
        results,
        owner_atom,
        result_atom,
        frame,
        store,
        token,
    }
}
fn snapshot(frame: &InterpreterFrame) -> (Vec<Option<RuntimeValue>>, Vec<Option<ValueId>>) {
    (
        frame.values.values().cloned().collect(),
        frame.owned_values.values().copied().collect(),
    )
}
fn identity(frame: &InterpreterFrame) -> (usize, usize, usize, usize) {
    (
        frame.values.values().as_slice().as_ptr() as usize,
        frame.values.capacity(),
        frame.owned_values.values().as_slice().as_ptr() as usize,
        frame.owned_values.capacity(),
    )
}
fn plan_refuses(f: &mut Fixture) {
    let before = snapshot(&f.frame);
    let maps = identity(&f.frame);
    let backing = f.store.source_payload_identity_for_test(f.token).unwrap();
    assert_eq!(
        preflight(&f.module, &f.function, f.instruction, &f.frame, &f.store),
        Err(Failure::InterpreterPlanNonpass)
    );
    assert_eq!(
        CheckedScanTakePublication::prepare(
            &f.module,
            &f.function,
            f.instruction,
            &mut f.frame,
            &mut f.store
        )
        .err()
        .unwrap(),
        Failure::InterpreterPlanNonpass
    );
    assert_eq!(snapshot(&f.frame), before);
    assert_eq!(identity(&f.frame), maps);
    assert_eq!(
        f.store.source_payload_identity_for_test(f.token).unwrap(),
        backing
    );
    assert_eq!(f.store.source_read(f.token, false, 0).unwrap(), 0);
}
#[test]
fn scan_r19_dropped_take_guard_preserves_owner_generation_and_every_output() {
    let mut f = fixture();
    let before = snapshot(&f.frame);
    let maps = identity(&f.frame);
    {
        let _guard = CheckedScanTakePublication::prepare(
            &f.module,
            &f.function,
            f.instruction,
            &mut f.frame,
            &mut f.store,
        )
        .unwrap();
    }
    assert_eq!(snapshot(&f.frame), before);
    assert_eq!(identity(&f.frame), maps);
    assert_eq!(f.store.source_length(f.token).unwrap(), 2);
}
#[test]
fn scan_r19_take_single_commit_publishes_complete_field_without_map_growth() {
    let mut f = fixture();
    let maps = identity(&f.frame);
    let before = f.store.source_payload_identity_for_test(f.token).unwrap();
    let next = CheckedScanTakePublication::prepare(
        &f.module,
        &f.function,
        f.instruction,
        &mut f.frame,
        &mut f.store,
    )
    .unwrap()
    .commit(false)
    .unwrap();
    assert_eq!(next.ordinal(), f.token.ordinal());
    assert_eq!(next.generation(), f.token.generation() + 1);
    assert_eq!(f.frame.values[f.owner], None);
    assert_eq!(f.frame.owned_values[f.owner_atom], None);
    assert_eq!(
        f.frame.values[f.results[0]],
        Some(RuntimeValue::P0S2Owner(next))
    );
    assert_eq!(f.frame.values[f.results[1]], Some(RuntimeValue::I64(37)));
    assert_eq!(f.frame.owned_values[f.result_atom], Some(f.results[0]));
    assert_eq!(identity(&f.frame), maps);
    assert_eq!(
        f.store.source_payload_identity_for_test(next).unwrap(),
        (before.0, before.1 + 1)
    );
    assert_eq!(f.store.source_length(f.token), Err(Failure::StaleOwner));
}
#[test]
fn scan_r19_late_missing_input_refuses_before_transfer_or_first_output() {
    let mut f = fixture();
    f.frame.values[f.scalar] = None;
    plan_refuses(&mut f);
    let mut f = fixture();
    f.frame.values[f.scalar] = Some(RuntimeValue::Unit);
    plan_refuses(&mut f);
}
#[test]
fn scan_r19_late_missing_output_cell_refuses_before_transfer_without_growth() {
    let mut f = fixture();
    let n = f.results[1].as_u32() as usize;
    f.frame.values =
        SecondaryMap::from(f.frame.values.values().take(n).cloned().collect::<Vec<_>>());
    plan_refuses(&mut f);
}
#[test]
fn scan_r19_missing_or_live_result_atom_refuses_before_transfer() {
    let mut f = fixture();
    f.frame.owned_values = SecondaryMap::from(
        f.frame
            .owned_values
            .values()
            .take(f.result_atom.as_u32() as usize)
            .copied()
            .collect::<Vec<_>>(),
    );
    plan_refuses(&mut f);
    let mut f = fixture();
    f.frame.owned_values[f.result_atom] = Some(f.results[0]);
    plan_refuses(&mut f);
}
#[test]
fn scan_r19_complete_population_and_result_producer_corruptions_refuse() {
    let changes: [fn(&mut Fixture); 6] = [
        |f| {
            f.function.values[f.results[1]].definition = ValueDefinition::InstructionResult {
                instruction: f.instruction,
                index: 0,
            }
        },
        |f| {
            f.function.values[f.results[1]].ownership = ValueOwnership::Owned {
                origin: OwnedOrigin::CallResult,
            }
        },
        |f| {
            f.function.ownership_provenance.bundles[f.source]
                .field_atoms
                .pop()
                .map(|_| ())
                .unwrap()
        },
        |f| {
            if let Instruction::P0Project { values, .. } =
                &mut f.function.instructions[f.instruction].operation
            {
                values.pop();
            }
        },
        |f| {
            if let Instruction::P0Project { field, .. } =
                &mut f.function.instructions[f.instruction].operation
            {
                *field = 1;
            }
        },
        |f| f.function.ownership_provenance.atoms[f.result_atom].representation = None,
    ];
    for change in changes {
        let mut f = fixture();
        change(&mut f);
        plan_refuses(&mut f);
    }
}
#[test]
fn scan_r19_output_aliases_and_dirty_late_scalar_refuse_before_first_publication() {
    let mut f = fixture();
    f.frame.values[f.results[1]] = Some(RuntimeValue::P0S2Owner(f.token));
    plan_refuses(&mut f);
    let mut f = fixture();
    f.function.instructions[f.instruction].results[1] = f.results[0];
    plan_refuses(&mut f);
    let mut f = fixture();
    f.function.instructions[f.instruction].results[1] = f.scalar;
    plan_refuses(&mut f);
}
#[test]
fn scan_r19_loaned_current_owner_refuses_before_transfer_and_all_publication() {
    let mut f = fixture();
    f.store
        .source_frame_loan_count_for_test(f.token, 1)
        .unwrap();
    let before = snapshot(&f.frame);
    let maps = identity(&f.frame);
    assert_eq!(
        CheckedScanTakePublication::prepare(
            &f.module,
            &f.function,
            f.instruction,
            &mut f.frame,
            &mut f.store
        )
        .err()
        .unwrap(),
        Failure::NotExclusive
    );
    assert_eq!(snapshot(&f.frame), before);
    assert_eq!(identity(&f.frame), maps);
    f.store
        .source_frame_loan_count_for_test(f.token, 0)
        .unwrap();
    assert_eq!(f.store.source_length(f.token).unwrap(), 2);
}
#[test]
fn scan_r19_stale_current_owner_refuses_before_publication() {
    let mut f = fixture();
    let current = f.store.source_transfer(f.token).unwrap();
    let before = snapshot(&f.frame);
    assert_eq!(
        CheckedScanTakePublication::prepare(
            &f.module,
            &f.function,
            f.instruction,
            &mut f.frame,
            &mut f.store
        )
        .err()
        .unwrap(),
        Failure::StaleOwner
    );
    assert_eq!(snapshot(&f.frame), before);
    assert_eq!(f.store.source_length(current).unwrap(), 2);
}
#[test]
fn scan_r19_exhausted_kernel_transfer_preserves_predecessor_and_complete_outputs() {
    let mut f = fixture();
    let before = snapshot(&f.frame);
    let maps = identity(&f.frame);
    let result = CheckedScanTakePublication::prepare(
        &f.module,
        &f.function,
        f.instruction,
        &mut f.frame,
        &mut f.store,
    )
    .unwrap()
    .commit(true);
    assert!(result.is_err());
    assert_eq!(snapshot(&f.frame), before);
    assert_eq!(identity(&f.frame), maps);
    assert_eq!(f.store.source_length(f.token).unwrap(), 2);
}
#[test]
fn scan_r19_actual_instruction_hook_commits_complete_result_and_preserves_first_status() {
    let f = fixture();
    let mut module = f.module;
    let id = module.functions.push(f.function);
    let function = &module.functions[id];
    let empty = LirModule::new();
    let mut interpreter = Interpreter::validate(&empty).unwrap();
    let mut frame = f.frame;
    assert!(
        interpreter
            .scan_project_preflight(function, f.instruction, &frame)
            .is_none()
    );
    let plan = derive_scan_frame_map_plan(&module, 1).unwrap();
    interpreter.p0_scan_frames =
        Some(acquire_scan_frame_pool(&module, 1, plan, plan.requested, &mut None).unwrap());
    interpreter.p0_s2_prepared = Some(f.store);
    interpreter.module = &module;
    assert_eq!(
        interpreter.scan_project_preflight(function, f.instruction, &frame),
        Some(Ok(()))
    );
    assert!(
        interpreter
            .execute_instruction(function, f.instruction, &mut frame)
            .is_ok()
    );
    assert_eq!(frame.values[f.owner], None);
    assert_eq!(frame.values[f.results[1]], Some(RuntimeValue::I64(37)));
    assert_eq!(frame.owned_values[f.result_atom], Some(f.results[0]));
    interpreter.p0_s2_first_failure = Some(Failure::Index);
    assert!(
        interpreter
            .scan_project(function, f.instruction, &mut frame)
            .unwrap()
            .is_err()
    );
    assert_eq!(interpreter.p0_s2_first_failure, Some(Failure::Index));
}
#[test]
fn scan_r19_dead_prior_iteration_destination_alias_can_be_reused_without_a_live_atom() {
    let mut f = fixture();
    let old = f.token;
    let current = f.store.source_transfer(old).unwrap();
    f.token = current;
    f.frame.values[f.owner] = Some(RuntimeValue::P0S2Owner(current));
    f.frame.values[f.results[0]] = Some(RuntimeValue::P0S2Owner(old));
    let next = CheckedScanTakePublication::prepare(
        &f.module,
        &f.function,
        f.instruction,
        &mut f.frame,
        &mut f.store,
    )
    .unwrap()
    .commit(false)
    .unwrap();
    assert_eq!(next.generation(), current.generation() + 1);
    assert_eq!(f.frame.owned_values[f.result_atom], Some(f.results[0]));
}
