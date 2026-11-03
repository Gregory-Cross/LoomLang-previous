// SOURCE C-A source contract/entry-first frame controls. Conditional caller and G3-04 are separate.
use super::*;
use crate::lir::managed_group_transaction::source_boundary::{
    check_decided_call_arguments, check_decided_entry_first_call_consumption,
    check_decided_return_reading,
};
struct CallFixture {
    g: Group,
    id: LirFunctionId,
    protocol: crate::pcg::ids::CallableEntrySignatureId,
    call: Option<InstId>,
    entry_bundle: ValueBundleId,
    construction: Option<InstId>,
    extra: usize,
    entry_params: Vec<ValueId>,
}
fn owned_value(
    b: &mut LirFunctionBuilder<'_>,
    value: ValueId,
    source: OwnershipAtomSource,
    origin: OwnedOrigin,
) {
    let rep = b.function().values[value].representation;
    let atom = b
        .function_mut()
        .ownership_provenance
        .create_owned_atom(rep, source);
    b.set_value_ownership(value, ValueOwnership::Owned { origin });
    b.set_environment_origin(value, Some(EnvironmentOrigin::RcHeap));
    b.function_mut().values[value].ownership_atom = Some(atom).into();
    b.function_mut().ownership_provenance.record_bundle(
        smallvec::smallvec![value],
        rep,
        Some(atom),
    );
}
fn actual_call(
    b: &mut LirFunctionBuilder<'_>,
    entry: BlockId,
    id: LirFunctionId,
    abi: &AbiSignature,
    args: &[ValueId],
    trivial: &[bool],
) -> (InstId, Vec<ValueId>) {
    let values = b.append_instruction(
        entry,
        Instruction::CallStatic {
            function: id,
            args: args.iter().copied().collect(),
        },
        &abi.returns
            .iter()
            .map(|r| r.representation)
            .collect::<Vec<_>>(),
        &abi.returns.iter().map(|r| r.ty).collect::<Vec<_>>(),
        SourceAnchor::default(),
    );
    let inst = *b.function().blocks[entry].instructions.last().unwrap();
    let result = descriptor(abi, SumGroupBoundary::Result);
    record_decided_group(
        b.function_mut(),
        &values[result.logical_range.clone()],
        result.layout.representation,
        OwnershipAtomSource::CallResult,
        OwnedOrigin::CallResult,
        None,
        trivial,
    );
    for (index, (&value, r)) in values.iter().zip(&abi.returns).enumerate() {
        if !result.logical_range.contains(&index) && r.ownership == ResultOwnership::Produced {
            owned_value(
                b,
                value,
                OwnershipAtomSource::CallResult,
                OwnedOrigin::CallResult,
            );
        }
    }
    (inst, values.to_vec())
}
// SOURCE mode0 actual entry; mode1 actual owned-payload emit; mode2 actual first-call result.
fn fixture(mode: u8, with_call: bool) -> CallFixture {
    let value = Shape::Product(vec![
        sum(Shape::Product(vec![Shape::I64, Shape::F]), Shape::I64),
        Shape::F,
    ]);
    let mut g = group(value.clone());
    let (classified, definition) =
        crate::compiler::representation_classifier::managed_sum_p1_capture_tests::fixture(
            value, false, false,
        )
        .unwrap();
    let protocol = g.module.callable_signatures.by_definition[definition].unwrap();
    let signature = classified.module().definitions[definition]
        .signature
        .as_ref()
        .unwrap()
        .clone();
    g.abi.custody_profile = Some(Box::new(AbiCustodyProfile {
        version: 1,
        target: g.module.selected_target.native_identity().clone(),
        groups: g
            .abi
            .sum_groups
            .iter()
            .map(|d| AbiCustodyGroup {
                descriptor: d.clone(),
                ownership: if d.boundary == SumGroupBoundary::Parameter {
                    AbiCustodyOwnership::Consumed
                } else {
                    AbiCustodyOwnership::Produced
                },
            })
            .collect(),
    }));
    let abi_id = g.module.callable_signatures.abi(protocol).unwrap();
    g.module.abi_signatures[abi_id] = g.abi.clone();
    let parameter = descriptor(&g.abi, SumGroupBoundary::Parameter);
    let result = descriptor(&g.abi, SumGroupBoundary::Result);
    let trivial = parameter
        .logical
        .iter()
        .map(|l| {
            matches!(
                g.module.representations.ownership_shape(l.representation),
                crate::lir::module::OwnershipShape::Trivial
            )
        })
        .collect::<Vec<_>>();
    let extra = g
        .abi
        .params
        .iter()
        .enumerate()
        .find(|(i, p)| {
            !parameter.logical_range.contains(i) && p.ownership == ParameterOwnership::Consumed
        })
        .unwrap()
        .0;
    assert_eq!(
        g.abi.params[extra].representation, parameter.logical[2].representation,
        "SOURCE actual owned payload representation"
    );
    let id = g.module.functions.push(LirFunction::new_declared(
        definition,
        "ms12.call.source".into(),
        signature,
        g.abi.clone(),
        SourceAnchor::default(),
    ));
    let layout = g
        .module
        .materialized_sum_layouts
        .iter()
        .find(|(_, l)| **l == parameter.layout)
        .unwrap()
        .0;
    let scalar = g.module.representations.builtins.machine_i64;
    let f = &mut g.module.functions[id];
    let mut b = LirFunctionBuilder::new(f);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    let mut params = Vec::new();
    for (index, p) in g.abi.params.iter().enumerate() {
        let v = b.append_block_parameter(entry, p.representation, p.ty, SourceAnchor::default());
        params.push(v);
        if !parameter.logical_range.contains(&index) && p.ownership == ParameterOwnership::Consumed
        {
            owned_value(
                &mut b,
                v,
                OwnershipAtomSource::Parameter(index as u16),
                OwnedOrigin::Parameter(index as u16),
            );
        }
    }
    let entry_bundle = record_decided_group(
        b.function_mut(),
        &params[parameter.logical_range.clone()],
        parameter.layout.representation,
        OwnershipAtomSource::Parameter(parameter.tag_position as u16),
        OwnedOrigin::Parameter(parameter.tag_position as u16),
        None,
        &trivial,
    );
    let mut args = params.clone();
    let mut construction = None;
    if mode == 1 {
        let retained = b.append_instruction(
            entry,
            Instruction::Retain {
                value: params[extra],
            },
            &[g.abi.params[extra].representation],
            &[g.abi.params[extra].ty],
            SourceAnchor::default(),
        )[0];
        owned_value(
            &mut b,
            retained,
            OwnershipAtomSource::Retain,
            OwnedOrigin::Retain,
        );
        args[extra] = retained;
        let n = b.append_instruction(
            entry,
            Instruction::IConst { value: 129 },
            &[scalar],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        let leaf = b.function().values[params[extra]]
            .ownership_atom
            .expand()
            .unwrap();
        let input = b
            .function_mut()
            .ownership_provenance
            .record_bundle_with_field_atoms(
                smallvec::smallvec![n, params[extra]],
                parameter.layout.variant_regions[0].representation,
                Some(leaf),
                smallvec::smallvec![None.into(), Some(leaf).into()],
            );
        let specs = parameter
            .logical
            .iter()
            .map(|l| (l.ty, l.representation))
            .collect::<Vec<_>>();
        let (inst, tuple, _) = emit(
            &mut b,
            entry,
            &parameter.layout,
            &specs,
            layout,
            SumVariant::Left,
            &[n, params[extra]],
            input,
        );
        construction = Some(inst);
        args[parameter.logical_range.clone()].copy_from_slice(&tuple);
    } else if mode == 2 {
        let (_, values) = actual_call(&mut b, entry, id, &g.abi, &args, &trivial);
        args = values;
    }
    let (call, returned) = if with_call {
        let (inst, values) = actual_call(&mut b, entry, id, &g.abi, &args, &trivial);
        (Some(inst), values)
    } else {
        (None, args)
    };
    b.terminate(
        entry,
        Terminator::Return {
            values: returned.iter().copied().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    assert_eq!(parameter.logical_range, result.logical_range);
    CallFixture {
        g,
        id,
        protocol,
        call,
        entry_bundle,
        construction,
        extra,
        entry_params: params,
    }
}
fn check(
    f: &CallFixture,
) -> crate::lir::ownership_validator::profiled_whole_sum::DecidedCallArguments<'_> {
    check_decided_call_arguments(&f.g.module, f.id, f.call.unwrap(), f.id, f.protocol).unwrap()
}
#[test]
fn ms12_entry_group_consumes_one_tag_and_one_nongroup_in_lane_order() {
    let f = fixture(0, true);
    let r = check(&f);
    assert_eq!(r.group_count(), 1);
    assert!(r.source_bound());
    assert!(!r.runtime_custody_issued());
    let owner = f.g.module.functions[f.id].ownership_provenance.bundles[f.entry_bundle]
        .ownership_atom
        .expand()
        .unwrap();
    assert_eq!(r.group_owners(), vec![owner]);
    assert_eq!(r.consumed().len(), 2);
    assert_eq!(r.consumed()[0], (0, owner));
    assert_eq!(r.consumed()[1].0, f.extra);
    assert!(
        check_decided_entry_first_call_consumption(
            &f.g.module,
            f.id,
            f.call.unwrap(),
            f.id,
            f.protocol
        )
        .unwrap()
        .is_empty()
    );
}
#[test]
fn ms12_actual_owned_payload_construction_is_an_argument_not_a_borrowed_shape_claim() {
    let f = fixture(1, true);
    let r = check(&f);
    assert_eq!(r.group_count(), 1);
    assert_eq!(r.consumed().len(), 2);
    let fun = &f.g.module.functions[f.id];
    let ins = &fun.instructions[f.construction.unwrap()];
    let Instruction::ConstructSum { payload, .. } = &ins.operation else {
        panic!()
    };
    assert!(matches!(
        fun.values[payload[1]].ownership,
        ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(_)
        }
    ));
    assert_eq!(
        r.group_owners()[0],
        fun.values[ins.results[0]].ownership_atom.expand().unwrap()
    );
    assert_eq!(
        check_decided_entry_first_call_consumption(
            &f.g.module,
            f.id,
            f.call.unwrap(),
            f.id,
            f.protocol
        )
        .unwrap_err()
        .to_string(),
        "DecidedWholeSumCall: entry-frame consumption requires the actual first entry instruction"
    );
}
#[test]
fn ms12_actual_call_result_group_is_checked_against_its_real_producer() {
    let f = fixture(2, true);
    let r = check(&f);
    assert_eq!(r.group_count(), 1);
    assert_eq!(r.consumed().len(), 2);
    let fun = &f.g.module.functions[f.id];
    let Instruction::CallStatic { args, .. } = &fun.instructions[f.call.unwrap()].operation else {
        panic!()
    };
    assert_eq!(
        r.group_owners()[0],
        fun.values[args[0]].ownership_atom.expand().unwrap()
    );
}
#[test]
fn ms12_second_argument_rooted_at_the_tag_reaches_the_alias_guard() {
    let mut f = fixture(0, true);
    check(&f);
    let fun = &mut f.g.module.functions[f.id];
    let Instruction::CallStatic { args, .. } = &mut fun.instructions[f.call.unwrap()].operation
    else {
        panic!()
    };
    args[f.extra] = f.entry_params[2];
    let e = check_decided_call_arguments(&f.g.module, f.id, f.call.unwrap(), f.id, f.protocol)
        .unwrap_err();
    let typed = e
        .downcast_ref::<crate::lir::ownership_validator::LirOwnershipContractError>()
        .unwrap();
    assert!(
        matches!(typed,crate::lir::ownership_validator::LirOwnershipContractError::ConsumedCallArgumentAliased {first_index:0,second_index,..}if *second_index==f.extra)
    );
}
#[test]
fn ms12_per_lane_owned_group_is_an_intentional_negative() {
    let mut f = fixture(0, true);
    check(&f);
    let fun = &mut f.g.module.functions[f.id];
    let value = f.entry_params[2];
    let atom = fun.ownership_provenance.create_owned_atom(
        fun.values[value].representation,
        OwnershipAtomSource::Parameter(2),
    );
    fun.values[value].ownership = ValueOwnership::Owned {
        origin: OwnedOrigin::Parameter(2),
    };
    fun.values[value].ownership_atom = Some(atom).into();
    fun.ownership_provenance.bundles[f.entry_bundle].field_atoms[2] = Some(atom).into();
    let e = check_decided_call_arguments(&f.g.module, f.id, f.call.unwrap(), f.id, f.protocol)
        .unwrap_err();
    assert_eq!(
        e.to_string(),
        "DecidedWholeSum: every non-tag lane must be its own projection, not an owner"
    );
}
#[test]
fn ms12_actual_call_argument_cannot_swap_same_typed_group_lanes() {
    let mut f = fixture(0, true);
    check(&f);
    let fun = &mut f.g.module.functions[f.id];
    let Instruction::CallStatic { args, .. } = &mut fun.instructions[f.call.unwrap()].operation
    else {
        panic!()
    };
    args.swap(1, 3);
    let e = check_decided_call_arguments(&f.g.module, f.id, f.call.unwrap(), f.id, f.protocol)
        .unwrap_err();
    assert_eq!(
        e.to_string(),
        "DecidedWholeSumCall: argument is not the complete actual entry group"
    );
}
#[test]
fn ms12_owned_payload_emit_return_supplements_g9_shape_only_positive() {
    let f = fixture(1, false);
    let fun = &f.g.module.functions[f.id];
    let entry = fun.entry_block.unwrap();
    let Instruction::ConstructSum { payload, .. } =
        &fun.instructions[f.construction.unwrap()].operation
    else {
        panic!()
    };
    assert!(matches!(
        fun.values[payload[1]].ownership,
        ValueOwnership::Owned { .. }
    ));
    check_decided_return_reading(&f.g.module, f.id, f.protocol, entry).unwrap();
}
#[test]
fn ms12_default_t3_caller_error_and_old_final_call_predicate_are_not_replaced() {
    let c = caller_case_candidate(false, false);
    let id = c.f.p.w.declaration.function;
    let e = ordinary_after_shapes_probe(&c.f.p.w.module, id).unwrap_err();
    assert!(
        matches!(e.downcast_ref::<crate::lir::ownership_validator::LirOwnershipContractError>(),Some(crate::lir::ownership_validator::LirOwnershipContractError::CallArgumentOwnershipMismatch {instruction,index:2,value,expected:ParameterOwnership::Consumed,actual:ValueOwnership::Trivial})if *instruction==c.f.call&&*value==c.f.p.w.declaration.members[2])
    );
    let e = check_decided_call_arguments(&c.f.p.w.module, id, c.f.call, c.f.helper, c.f.protocol)
        .unwrap_err();
    assert_eq!(
        e.to_string(),
        "DecidedWholeSumCall: argument tag must carry an entry, construction or call-result owner; phi/per-lane forms unavailable"
    );
}

fn conditional(
    c: &CallerCaseCandidate,
) -> crate::lir::managed_group_transaction::source_boundary::DecidedConditionalCallSource<'_> {
    crate::lir::managed_group_transaction::source_boundary::analyze_decided_conditional_call_source(
        &c.f.p.w.module,
        pair_declaration(&c.f.p),
        c.f.helper,
        c.f.protocol,
        c.f.call,
    )
    .unwrap()
}
#[test]
fn ms12_actual_conditional_call_consumes_tag_or_verified_marker_with_both_orders() {
    for order in [false, true] {
        for source_order in [false, true] {
            let c = caller_case_candidate(order, source_order);
            let a = conditional(&c);
            assert!(std::ptr::eq(a.source_module(), &c.f.p.w.module));
            assert_eq!(a.histories().len(), 2);
            assert!(!a.post_call_examined());
            assert!(!a.runtime_custody_issued());
            assert_eq!(a.empty_source_bundle(), c.f.p.w.empty);
            let _relation = a.relation();
            let mut owned = 0;
            let mut empty = 0;
            for h in a.histories() {
                let before = h.before_cleanup();
                let after = h.after_argument_cleanup();
                assert!(h.source_cut() <= before.len());
                assert!(
                    pair_declaration(&c.f.p)
                        .incoming
                        .iter()
                        .any(|i| i.edge == h.edge())
                );
                if let Some(parent) = h.parent() {
                    owned += 1;
                    assert_eq!(h.variant(), SumVariant::Left);
                    assert!(!h.marker_transported());
                    let expected = before
                        .iter()
                        .copied()
                        .filter(|a| *a != CleanupAction::ReleaseAtom(parent))
                        .collect::<Vec<_>>();
                    assert_eq!(before.len(), after.len() + 1);
                    assert_eq!(after, expected);
                } else {
                    empty += 1;
                    assert_eq!(h.variant(), SumVariant::Right);
                    assert!(h.marker_transported());
                    assert_eq!(before, after);
                }
            }
            assert_eq!((owned, empty), (1, 1));
            assert_ne!(
                a.histories()[0].after_argument_cleanup(),
                a.histories()[1].after_argument_cleanup()
            );
        }
    }
}
#[test]
fn ms12_conditional_boundary_refuses_the_actual_old_input_tag_case() {
    let mut c = caller_case_candidate(false, false);
    conditional(&c);
    let f = &mut c.f.p.w.module.functions[c.f.p.w.declaration.function];
    let Terminator::Switch { discriminant, .. } = &mut f.blocks[c.f.p.w.declaration.destination]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        panic!()
    };
    *discriminant = c.f.p.w.declaration.members[0];
    let e=crate::lir::managed_group_transaction::source_boundary::analyze_decided_conditional_call_source(
        &c.f.p.w.module,pair_declaration(&c.f.p),c.f.helper,c.f.protocol,c.f.call).unwrap_err();
    assert!(
        e.to_string()
            .contains("actual result-tag Case binding differs")
    );
}
#[test]
fn ms12_conditional_boundary_binds_actual_complete_call_argument_positions() {
    let mut c = caller_case_candidate(false, false);
    conditional(&c);
    let f = &mut c.f.p.w.module.functions[c.f.p.w.declaration.function];
    let Instruction::CallStatic { args, .. } = &mut f.instructions[c.f.call].operation else {
        panic!()
    };
    args.swap(1, 3);
    let e=crate::lir::managed_group_transaction::source_boundary::analyze_decided_conditional_call_source(
        &c.f.p.w.module,pair_declaration(&c.f.p),c.f.helper,c.f.protocol,c.f.call).unwrap_err();
    assert!(
        e.to_string()
            .contains("actual complete joined call arguments differ")
    );
}
#[test]
fn ms12_conditional_boundary_refuses_a_real_callresult_token_alias() {
    let mut c = caller_case_candidate(false, false);
    conditional(&c);
    let h = result(&c.f).owner();
    let f = &mut c.f.p.w.module.functions[c.f.p.w.declaration.function];
    let duplicate = f.ownership_provenance.atoms[h];
    f.ownership_provenance.atoms.push(duplicate);
    let e=crate::lir::managed_group_transaction::source_boundary::analyze_decided_conditional_call_source(
        &c.f.p.w.module,pair_declaration(&c.f.p),c.f.helper,c.f.protocol,c.f.call).unwrap_err();
    assert_eq!(
        e.to_string(),
        "DecidedWholeSum: whole atom/token aliases another owner"
    );
}

// SOURCE each semantic control starts with an accepted actual owned emit query.
// The sole mutation is its semantic-layout relation. An equal fallback layout
// keeps T2's ABI descriptor valid while the ACTUAL constructor id loses its root
// or is rebound. Wrong-root swaps two cells; no producer/profile/ABI byte changes.
fn construction_reading(f: &CallFixture, argument: bool) -> anyhow::Result<()> {
    if argument {
        check_decided_call_arguments(&f.g.module, f.id, f.call.unwrap(), f.id, f.protocol)
            .map(|_| ())
    } else {
        check_decided_return_reading(
            &f.g.module,
            f.id,
            f.protocol,
            f.g.module.functions[f.id].entry_block.unwrap(),
        )
    }
}
fn semantic_guard_control(argument: bool, kind: u8) {
    let mut f = fixture(1, argument);
    let descriptor = descriptor(&f.g.abi, SumGroupBoundary::Parameter);
    let root = descriptor.semantic_sum;
    let layout = f.g.module.sum_layout_by_semantic[root].unwrap();
    assert_eq!(
        f.g.module.materialized_sum_layouts[layout],
        descriptor.layout
    );
    let object = f.g.module.callable_signatures.objects[root].clone();
    let other = f.g.module.callable_signatures.objects.push(object);
    assert_ne!(root, other);
    let fallback =
        f.g.module
            .materialized_sum_layouts
            .push(descriptor.layout.clone());
    assert_ne!(layout, fallback);
    // SOURCE the group's semantic ABI still reconstructs after the mutation:
    // both candidate layout objects are physically equal, but only the actual
    // ConstructSum layout id needs the unique semantic authority checked here.
    f.g.module.sum_layout_by_semantic[other] = Some(fallback);
    construction_reading(&f, argument).unwrap();
    let mut changed = f.g.module.sum_layout_by_semantic.clone();
    match kind {
        0 => changed[root] = Some(fallback),
        1 => changed[other] = Some(layout),
        2 => {
            changed[root] = Some(fallback);
            changed[other] = Some(layout);
        }
        _ => panic!("unknown semantic mutation"),
    }
    // SOURCE one table-field replacement; kind2 transposes two root edges.
    f.g.module.sum_layout_by_semantic = changed;
    assert_eq!(
        f.g.module.materialized_sum_layouts[layout],
        descriptor.layout
    );
    let e = construction_reading(&f, argument).unwrap_err();
    println!("SOURCE G10-02 actual first diagnostic argument={argument} kind={kind}: {e:#}");
    let prefix = if argument {
        "DecidedWholeSumCall"
    } else {
        "DecidedWholeSum"
    };
    assert_eq!(
        e.to_string(),
        format!("{prefix}: construction semantic sum root absent or ambiguous")
    );
}
#[test]
fn g10_02_argument_missing_semantic_sum_reaches_shared_guard() {
    semantic_guard_control(true, 0);
}
#[test]
fn g10_02_argument_two_semantic_sums_reach_shared_guard() {
    semantic_guard_control(true, 1);
}
#[test]
fn g10_02_argument_physically_equal_wrong_semantic_sum_reaches_shared_guard() {
    semantic_guard_control(true, 2);
}
#[test]
fn g10_02_return_missing_semantic_sum_reaches_shared_guard() {
    semantic_guard_control(false, 0);
}
#[test]
fn g10_02_return_two_semantic_sums_reach_shared_guard() {
    semantic_guard_control(false, 1);
}
#[test]
fn g10_02_return_physically_equal_wrong_semantic_sum_reaches_shared_guard() {
    semantic_guard_control(false, 2);
}
#[test]
fn g10_01_both_readings_refuse_a_borrowed_managed_payload_after_valid_owned_emit() {
    for argument in [true, false] {
        let mut f = fixture(1, argument);
        construction_reading(&f, argument).unwrap();
        let fun = &mut f.g.module.functions[f.id];
        let Instruction::ConstructSum { payload, .. } =
            &fun.instructions[f.construction.unwrap()].operation
        else {
            panic!()
        };
        let value = payload[1];
        fun.values[value].ownership = ValueOwnership::Borrowed {
            source: BorrowSource::Projection,
        };
        let e = construction_reading(&f, argument).unwrap_err();
        println!("SOURCE G10-01 actual first diagnostic argument={argument}: {e:#}");
        let prefix = if argument {
            "DecidedWholeSumCall"
        } else {
            "DecidedWholeSum"
        };
        assert_eq!(
            e.to_string(),
            format!("{prefix}: owned construction requires actual owned managed payload sources")
        );
    }
}
#[test]
fn g10_03_classifier_two_structurally_identical_semantic_sums_record_layout_ids() {
    let s = sum(Shape::Product(vec![Shape::I64, Shape::F]), Shape::I64);
    let g = group(Shape::Product(vec![s.clone(), s]));
    let groups = g
        .abi
        .sum_groups
        .iter()
        .filter(|d| d.boundary == SumGroupBoundary::Parameter)
        .collect::<Vec<_>>();
    assert_eq!(groups.len(), 2);
    let a = groups[0].semantic_sum;
    let b = groups[1].semantic_sum;
    assert_ne!(a, b);
    let left = g.module.sum_layout_by_semantic[a].unwrap();
    let right = g.module.sum_layout_by_semantic[b].unwrap();
    println!(
        "SOURCE G10-03 actual classifier observation roots={a:?},{b:?} layout_ids={left:?},{right:?} shared_id={} physical_layout_equal={}",
        left == right,
        g.module.materialized_sum_layouts[left] == g.module.materialized_sum_layouts[right]
    );
    // SOURCE if an actual classifier version shares this id, the six controls
    // above demonstrate that the unchanged unique-root predicate refuses it.
    if left == right {
        let count = g
            .module
            .sum_layout_by_semantic
            .iter()
            .filter(|(_, id)| **id == Some(left))
            .count();
        assert!(count >= 2);
        println!(
            "SOURCE G10-03 capability gap: actual shared layout has {count} semantic candidates; unique-root guard stays fail-closed"
        );
    }
}
