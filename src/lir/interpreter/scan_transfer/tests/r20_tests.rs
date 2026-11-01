//! R20 ordinary Bool-edge reconciliation; all controls NOT RUN.
//! Ordinary validated LIR is a finite baseline, never SCAN source authority.
use super::*;
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiResult, ParameterOwnership, ResultOwnership,
};
use crate::lir::validator::LirValidator;

fn scalar_fixture(switch: bool, value: i64) -> Fixture {
    let module = LirModule::new();
    let (ty, repr) = if switch {
        (LirType::I64, module.representations.builtins.machine_i64)
    } else {
        (LirType::Bool, module.representations.builtins.boolean)
    };
    let mut function = LirFunction::new_runtime_shim(
        "r20-scalar-component".into(),
        AbiSignature {
            params: smallvec![AbiParameter {
                ty,
                representation: repr,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial
            }],
            returns: smallvec![AbiResult {
                ty,
                representation: repr,
                ownership: ResultOwnership::Trivial
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::Synthetic,
    );
    // A scalar runtime component has no hidden closure environment.
    function.calling_convention = crate::lir::function::LirCallingConvention::RuntimeCallback;
    let (entry, target, arg, param) = {
        let mut b = LirFunctionBuilder::new(&mut function);
        let entry = b.create_block();
        let target = b.create_block();
        b.set_entry_block(entry).unwrap();
        let arg = b.append_block_parameter(entry, repr, ty, SourceAnchor::Synthetic);
        let param = b.append_block_parameter(target, repr, ty, SourceAnchor::Synthetic);
        let term = if switch {
            Terminator::Switch {
                discriminant: arg,
                arms: vec![crate::lir::inst::SwitchArm {
                    value: 1,
                    target,
                    args: smallvec![arg],
                }],
                default_target: target,
                default_args: smallvec![arg],
            }
        } else {
            Terminator::Branch {
                condition: arg,
                then_target: target,
                then_args: smallvec![arg],
                else_target: target,
                else_args: smallvec![arg],
            }
        };
        b.terminate(entry, term, SourceAnchor::Synthetic).unwrap();
        b.terminate(
            target,
            Terminator::Return {
                values: smallvec![param],
            },
            SourceAnchor::Synthetic,
        )
        .unwrap();
        (entry, target, arg, param)
    };
    // P0S1Profile forbids root_records=0. Fund one unused metadata slot
    // and the existing 8-byte prepared wrapper; no payload or owner is minted.
    let profile = P0S1Profile {
        root_records: 1,
        setup_request_bytes: P0S1Profile::setup_request(1).unwrap() + 8,
        payload_request_bytes: 0,
        initialization_words: 0,
        terminal_records: 1,
    };
    let store = P0S2PreparedBacking::prepare(profile, &[]).ok().unwrap();
    let mut frame = InterpreterFrame::new(FrameId::from_u32(0), LirFunctionId::from_u32(0));
    frame.values = SecondaryMap::from(vec![None; function.values.len()]);
    frame.owned_values = SecondaryMap::from(Vec::<Option<ValueId>>::new());
    frame.values[arg] = Some(RuntimeValue::I64(value));
    let edge = CfgEdgeId {
        source: entry,
        successor_ordinal: if switch {
            if value == 1 { 0 } else { 1 }
        } else {
            if value != 0 { 0 } else { 1 }
        },
    };
    Fixture {
        function,
        edge,
        target,
        args: vec![arg],
        params: vec![param],
        from: Vec::new(),
        to: Vec::new(),
        frame,
        words: Vec::with_capacity(1),
        store,
    }
}
fn direct_commit(f: &mut Fixture) {
    CheckedScanEdgeTransfer::prepare(
        &f.function,
        f.edge,
        f.target,
        &f.args,
        &mut f.frame,
        &mut f.words,
        &f.store,
    )
    .unwrap()
    .commit();
}
fn direct_refusal(f: &mut Fixture, expected: Failure) {
    let before = snapshot(f);
    let ids = identities(f);
    assert_eq!(
        CheckedScanEdgeTransfer::prepare(
            &f.function,
            f.edge,
            f.target,
            &f.args,
            &mut f.frame,
            &mut f.words,
            &f.store
        )
        .err(),
        Some(expected)
    );
    assert_eq!(snapshot(f), before);
    assert_eq!(identities(f), ids);
}
fn assert_ordinary_valid(f: &mut Fixture) {
    let mut module = LirModule::new();
    // The function is independently checked against an ordinary module, not a
    // fabricated proof report. This diagnostic issues no private source seal.
    let placeholder = LirFunction::new_runtime_shim(
        "validation-placeholder".into(),
        AbiSignature {
            params: SmallVec::new(),
            returns: SmallVec::new(),
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::Synthetic,
    );
    let id = module.functions.push(placeholder);
    std::mem::swap(&mut f.function, &mut module.functions[id]);
    let result = LirValidator::validate(&module);
    std::mem::swap(&mut f.function, &mut module.functions[id]);
    result.unwrap();
}
#[test]
fn scan_r20_ordinary_validated_bool_branch_transports_false_true_and_nonzero() {
    for value in [0, 1, -3, i64::MAX] {
        let mut f = scalar_fixture(false, value);
        assert_ordinary_valid(&mut f);
        let ids = identities(&f);
        let input = f.frame.values[f.args[0]].clone();
        direct_commit(&mut f);
        assert_eq!(f.frame.values[f.args[0]], input);
        assert_eq!(f.frame.values[f.params[0]], input);
        assert!(f.words.is_empty());
        assert_eq!(identities(&f), ids);
    }
}
#[test]
fn scan_r20_ordinary_validated_switch_preserves_match_and_signed_default() {
    for value in [1, 0, -1, i64::MAX] {
        let mut f = scalar_fixture(true, value);
        assert_ordinary_valid(&mut f);
        let ids = identities(&f);
        direct_commit(&mut f);
        assert_eq!(f.frame.values[f.params[0]], Some(RuntimeValue::I64(value)));
        assert_eq!(identities(&f), ids);
    }
}
#[test]
fn scan_r20_bool_branch_wrong_selected_ordinal_refuses_same_target_and_args() {
    for value in [0, 1] {
        let mut f = scalar_fixture(false, value);
        assert_ordinary_valid(&mut f);
        f.edge.successor_ordinal ^= 1;
        direct_refusal(&mut f, Failure::InterpreterPlanNonpass);
    }
}
#[test]
fn scan_r20_i64_branch_and_bool_switch_refuse_without_fixture_adapter() {
    for switch in [false, true] {
        let mut f = scalar_fixture(switch, 1);
        let reprs = LirModule::new().representations.builtins;
        // Coherent input/output corruption leaves every batch type/representation
        // equality intact; only the actual terminator's selector-kind check
        // distinguishes this from an otherwise transferable scalar batch.
        for id in [f.args[0], f.params[0]] {
            f.function.values[id].lir_type = if switch { LirType::Bool } else { LirType::I64 };
            f.function.values[id].representation = if switch {
                reprs.boolean
            } else {
                reprs.machine_i64
            };
        }
        direct_refusal(&mut f, Failure::InterpreterPlanNonpass);
    }
}
#[test]
fn scan_r20_bool_selector_missing_wrong_runtime_and_atom_refuse() {
    let changes: [fn(&mut Fixture); 4] = [
        |f| f.frame.values[f.args[0]] = None,
        |f| f.frame.values[f.args[0]] = Some(RuntimeValue::Unit),
        |f| {
            f.function.values[f.args[0]].ownership = ValueOwnership::Owned {
                origin: OwnedOrigin::Retain,
            }
        },
        |f| f.function.values[f.args[0]].ownership_atom = Some(OwnershipAtomId::from_u32(0)).into(),
    ];
    for change in changes {
        let mut f = scalar_fixture(false, 1);
        change(&mut f);
        direct_refusal(&mut f, Failure::InterpreterPlanNonpass);
    }
}
#[test]
fn scan_r20_bool_output_type_representation_atom_and_dirty_cell_refuse() {
    let changes: [fn(&mut Fixture); 5] = [
        |f| f.function.values[f.params[0]].lir_type = LirType::I64,
        |f| {
            f.function.values[f.params[0]].representation =
                LirModule::new().representations.builtins.machine_i64
        },
        |f| {
            f.function.values[f.params[0]].ownership_atom =
                Some(OwnershipAtomId::from_u32(0)).into()
        },
        |f| f.frame.values[f.params[0]] = Some(RuntimeValue::Unit),
        |f| {
            f.function.values[f.params[0]].definition = ValueDefinition::BlockParameter {
                block: f.target,
                index: 1,
            }
        },
    ];
    for change in changes {
        let mut f = scalar_fixture(false, 1);
        assert_ordinary_valid(&mut f);
        change(&mut f);
        direct_refusal(&mut f, Failure::InterpreterPlanNonpass);
    }
}
#[test]
fn scan_r20_bool_dropped_guard_preserves_predecessor_and_secured_storage() {
    let mut f = scalar_fixture(false, 1);
    assert_ordinary_valid(&mut f);
    let before = snapshot(&f);
    let ids = identities(&f);
    {
        let _guard = CheckedScanEdgeTransfer::prepare(
            &f.function,
            f.edge,
            f.target,
            &f.args,
            &mut f.frame,
            &mut f.words,
            &f.store,
        )
        .unwrap();
    }
    assert_eq!(snapshot(&f), before);
    assert_eq!(identities(&f), ids);
}
#[test]
fn scan_r20_bool_with_owned_phi_keeps_generation_and_payload_exact() {
    for value in [0, 1] {
        let mut f = fixture(1, false);
        let boolean = LirModule::new().representations.builtins.boolean;
        for id in [f.args[1], f.params[1]] {
            f.function.values[id].lir_type = LirType::Bool;
            f.function.values[id].representation = boolean;
        }
        let args: SmallVec<[ValueId; 4]> = f.args.iter().copied().collect();
        f.function.blocks[f.edge.source]
            .terminator
            .as_mut()
            .unwrap()
            .operation = Terminator::Branch {
            condition: f.args[1],
            then_target: f.target,
            then_args: args.clone(),
            else_target: f.target,
            else_args: args,
        };
        f.edge.successor_ordinal = if value == 0 { 1 } else { 0 };
        f.function.ownership_provenance.edge_plans[0].edge = f.edge;
        for phi in f.function.ownership_provenance.phis.values_mut() {
            phi.incoming[0].edge = f.edge;
        }
        f.frame.values[f.args[1]] = Some(RuntimeValue::I64(value));
        let Some(RuntimeValue::P0S2Owner(token)) = f.frame.values[f.args[0]] else {
            unreachable!()
        };
        let payload = f.store.source_payload_identity_for_test(token).unwrap();
        let ids = identities(&f);
        direct_commit(&mut f);
        assert_eq!(f.frame.values[f.args[0]], None);
        assert_eq!(f.frame.owned_values[f.from[0]], None);
        assert_eq!(
            f.frame.values[f.params[0]],
            Some(RuntimeValue::P0S2Owner(token))
        );
        assert_eq!(f.frame.values[f.params[1]], Some(RuntimeValue::I64(value)));
        assert_eq!(f.frame.owned_values[f.to[0]], Some(f.params[0]));
        assert_eq!(
            f.store.source_payload_identity_for_test(token).unwrap(),
            payload
        );
        assert_eq!(identities(&f), ids);
    }
}
#[test]
fn scan_r20_bool_actual_edge_hook_preserves_first_status_and_non_scan_path() {
    let mut f = scalar_fixture(false, 1);
    assert_ordinary_valid(&mut f);
    let mut module = LirModule::new();
    let id = module.functions.push(f.function);
    let function = &module.functions[id];
    let mut interpreter = Interpreter::validate(&module).unwrap();
    assert!(
        interpreter
            .scan_edge_transfer(function, f.edge, f.target, &f.args, &mut f.frame)
            .is_none()
    );
    let plan = derive_scan_frame_map_plan(&module, 1).unwrap();
    interpreter.p0_scan_frames =
        Some(acquire_scan_frame_pool(&module, 1, plan, plan.requested, &mut None).unwrap());
    interpreter.p0_l1_transfer = Some(f.words);
    interpreter.p0_s2_prepared = Some(f.store);
    assert!(
        interpreter
            .scan_edge_transfer(function, f.edge, f.target, &f.args, &mut f.frame)
            .unwrap()
            .is_ok()
    );
    assert_eq!(f.frame.values[f.params[0]], Some(RuntimeValue::I64(1)));
    interpreter.p0_s2_first_failure = Some(Failure::Index);
    let before = f.frame.values.values().cloned().collect::<Vec<_>>();
    f.frame.values[f.args[0]] = Some(RuntimeValue::Unit);
    let failed_before = f.frame.values.values().cloned().collect::<Vec<_>>();
    assert_ne!(before, failed_before);
    assert!(
        interpreter
            .scan_edge_transfer(function, f.edge, f.target, &f.args, &mut f.frame)
            .unwrap()
            .is_err()
    );
    assert_eq!(interpreter.p0_s2_first_failure, Some(Failure::Index));
    assert_eq!(
        f.frame.values.values().cloned().collect::<Vec<_>>(),
        failed_before
    );
    assert!(interpreter.p0_l1_transfer.as_ref().unwrap().is_empty());
}
