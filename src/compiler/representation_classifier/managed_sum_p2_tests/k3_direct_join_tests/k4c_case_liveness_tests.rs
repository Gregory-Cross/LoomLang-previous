//! SOURCE: actual post-Case use sites, legacy lexical projections and first errors.
use super::*;
use crate::lir::ownership_validator::analyze_case_liveness as live;
use crate::lir::provenance::BorrowRoot;
fn valid_live(order: bool) -> TransferWitness {
    let t = valid_transfer(order);
    baseline(&t.c.p.w);
    assert_eq!(
        live(&t.c.p.w.module, pair_declaration(&t.c.p))
            .unwrap()
            .paths()
            .len(),
        2
    );
    t
}
fn refused_live(t: &TransferWitness, message: &str) {
    baseline(&t.c.p.w);
    let e = live(&t.c.p.w.module, pair_declaration(&t.c.p))
        .err()
        .unwrap();
    assert!(
        e.to_string().contains(message),
        "SOURCE wrong actual path: {e:#}"
    );
}
fn scalar_result(t: &TransferWitness) -> ValueId {
    let f = &t.c.p.w.module.functions[t.c.p.w.declaration.function];
    *f.instructions[t.instruction]
        .results
        .iter()
        .find(|v| f.values[**v].lir_type == LirType::I64)
        .unwrap()
}
fn old_leaf(t: &TransferWitness) -> ValueId {
    let f = &t.c.p.w.module.functions[t.c.p.w.declaration.function];
    *t.c.p
        .w
        .declaration
        .members
        .iter()
        .find(|v| f.values[**v].lir_type == LirType::EnvironmentRef)
        .unwrap()
}
fn add_scalar(t: &mut TransferWitness, block: BlockId, lhs: ValueId, rhs: ValueId, checked: bool) {
    let rep = t.c.p.w.module.representations.builtins.machine_i64;
    let f = &mut t.c.p.w.module.functions[t.c.p.w.declaration.function];
    let mut b = LirFunctionBuilder::new(f);
    let op = if checked {
        Instruction::IAddChecked { lhs, rhs }
    } else {
        Instruction::IAddWrapping { lhs, rhs }
    };
    b.append_instruction(block, op, &[rep], &[LirType::I64], SourceAnchor::default());
    b.finish().unwrap();
}
fn projection(t: &mut TransferWitness, block: BlockId, input: ValueId) -> (InstId, ValueId) {
    let function = t.c.p.w.declaration.function;
    let rep = t.c.p.w.module.functions[function].values[input].representation;
    let signature = t.c.p.w.module.representations.entries[rep]
        .kind
        .callable_signature()
        .unwrap();
    let mut representations = t.c.p.w.module.representations.to_builder();
    let borrowed = representations
        .push_borrowed_callable(signature, t.c.p.w.module.selected_target.layout())
        .unwrap();
    t.c.p.w.module.representations = representations.freeze().unwrap();
    let f = &t.c.p.w.module.functions[function];
    let input_atom = f.values[input].ownership_atom.expand().unwrap();
    let (root, parent) = match f.ownership_provenance.atoms[input_atom].origin {
        OwnershipAtomOrigin::Owned { .. } => (BorrowRoot::OwnedAtom(input_atom), None),
        OwnershipAtomOrigin::Borrowed { region } => {
            (f.ownership_provenance.regions[region].root, Some(region))
        }
        _ => panic!("actual bounded projection must have an owned lexical root"),
    };
    let (source, component) = f
        .ownership_provenance
        .bundles
        .iter()
        .find_map(|(id, bundle)| {
            bundle
                .values
                .iter()
                .position(|v| *v == input)
                .filter(|index| bundle.field_atoms[*index].expand() == Some(input_atom))
                .map(|index| (id, index as u16))
        })
        .unwrap();
    let origin = f.values[input].environment_origin;
    let mut b = LirFunctionBuilder::new(&mut t.c.p.w.module.functions[function]);
    let result = b.append_instruction(
        block,
        Instruction::BorrowProjection { value: input },
        &[borrowed],
        &[LirType::EnvironmentRef],
        SourceAnchor::default(),
    )[0];
    let instruction = *b.function().blocks[block].instructions.last().unwrap();
    let atom = b
        .function_mut()
        .ownership_provenance
        .create_projection_borrowed_atom(borrowed, root, parent, source, component);
    b.set_value_ownership(
        result,
        ValueOwnership::Borrowed {
            source: crate::lir::types::BorrowSource::Projection,
        },
    );
    b.set_environment_origin(result, origin);
    b.function_mut().values[result].ownership_atom = Some(atom).into();
    b.function_mut().ownership_provenance.record_bundle(
        smallvec::smallvec![result],
        borrowed,
        Some(atom),
    );
    b.finish().unwrap();
    (instruction, result)
}
fn projection_region(t: &TransferWitness, value: ValueId) -> crate::lir::ids::BorrowRegionId {
    let f = &t.c.p.w.module.functions[t.c.p.w.declaration.function];
    match f.ownership_provenance.atoms[f.values[value].ownership_atom.expand().unwrap()].origin {
        OwnershipAtomOrigin::Borrowed { region } => region,
        _ => panic!("actual projection is borrowed"),
    }
}
fn release(t: &mut TransferWitness, block: BlockId, value: ValueId) {
    let mut b =
        LirFunctionBuilder::new(&mut t.c.p.w.module.functions[t.c.p.w.declaration.function]);
    b.append_instruction(
        block,
        Instruction::Release { value },
        &[],
        &[],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
}
fn second_case(t: &mut TransferWitness, reuse: bool) {
    let function = t.c.p.w.declaration.function;
    let (source_bundle, layout) = {
        let original = &t.c.p.w.module.functions[function]
            .ownership_provenance
            .sum_consumes[t.consume];
        (original.source_bundle, original.layout)
    };
    let schema = t.c.p.w.module.materialized_sum_layouts[layout].clone();
    let region = &schema.variant_regions[0];
    let values = t.c.p.w.declaration.members[region.component_range.clone()].to_vec();
    let reps = values
        .iter()
        .map(|v| t.c.p.w.module.functions[function].values[*v].representation)
        .collect::<Vec<_>>();
    let types = values
        .iter()
        .map(|v| t.c.p.w.module.functions[function].values[*v].lir_type)
        .collect::<Vec<_>>();
    let consume = if reuse {
        t.consume
    } else {
        t.c.p.w.module.functions[function]
            .ownership_provenance
            .declare_sum_consume(
                source_bundle,
                layout,
                SumVariant::Left,
                t.c.p.w.whole,
                &reps,
                &t.c.p.w.module.representations,
            )
            .unwrap()
    };
    let plans = t.c.p.w.module.functions[function]
        .ownership_provenance
        .sum_consumes[consume]
        .results
        .to_vec();
    let mut b = LirFunctionBuilder::new(&mut t.c.p.w.module.functions[function]);
    let results = b.append_instruction(
        t.c.left,
        Instruction::ConsumeSumVariant {
            consume,
            values: values.iter().copied().collect(),
        },
        &reps,
        &types,
        SourceAnchor::default(),
    );
    let mut fields = smallvec::SmallVec::new();
    let mut child = None;
    for (&value, plan) in results.iter().zip(&plans) {
        match plan.ownership {
            AggregateResultOwnership::Trivial => fields.push(None.into()),
            AggregateResultOwnership::Transferred { result_atom, .. } => {
                b.set_value_ownership(
                    value,
                    ValueOwnership::Owned {
                        origin: OwnedOrigin::SumCase {
                            source: t.c.p.w.whole,
                            variant: SumVariant::Left,
                            field: plan.field,
                        },
                    },
                );
                b.set_environment_origin(value, Some(EnvironmentOrigin::RcHeap));
                b.function_mut().values[value].ownership_atom = Some(result_atom).into();
                fields.push(Some(result_atom).into());
                child = Some(result_atom);
            }
            _ => panic!("actual classifier child shape"),
        }
    }
    b.function_mut()
        .ownership_provenance
        .record_bundle_with_field_atoms(
            results.iter().copied().collect(),
            region.representation,
            child,
            fields,
        );
    b.finish().unwrap();
}
#[test]
fn k4c_both_actual_paths_preserve_complete_child_and_survivor_frames() {
    for order in [false, true] {
        let t = valid_live(order);
        let a = live(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        assert!(a.bounded_paths_examined());
        assert!(a.bounded_old_group_reuse_examined());
        assert!(a.child_and_survivors_live_to_boundary());
        assert!(a.one_case_issuance_examined());
        assert!(!a.all_aliases_b3_examined());
        assert!(!a.full_function_liveness_examined());
        assert!(!a.full_function_ownership_examined());
        assert!(!a.runtime_custody_issued());
        for p in a.paths() {
            assert_eq!(
                p.required_live_owners(),
                if p.variant() == SumVariant::Left {
                    vec![t.child, t.c.p.w.phi, t.c.p.vphi]
                } else {
                    vec![t.c.p.vphi, t.c.p.w.phi]
                }
            );
            assert!(!p.required_live_owners().contains(&t.c.p.w.whole));
            assert!(p.lexical_projections().is_empty());
        }
    }
}
#[test]
fn k4c_child_u_and_v_have_real_lexical_views_on_each_path() {
    for order in [false, true] {
        let mut t = valid_live(order);
        let left = t.c.left;
        let right = t.c.right;
        let child = t.child_value;
        let u = t.c.p.w.declaration.unrelated;
        let v = t.c.p.v;
        projection(&mut t, left, child);
        projection(&mut t, left, u);
        projection(&mut t, left, v);
        projection(&mut t, right, u);
        projection(&mut t, right, v);
        baseline(&t.c.p.w);
        let a = live(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        assert_eq!(
            a.paths()
                .iter()
                .map(|p| p.lexical_projections().len())
                .sum::<usize>(),
            5
        );
    }
}
#[test]
fn k4c_actual_projection_descendants_keep_one_live_child_root() {
    for order in [false, true] {
        let mut t = valid_live(order);
        let block = t.c.left;
        let input = t.child_value;
        let (_, a) = projection(&mut t, block, input);
        let (_, b) = projection(&mut t, block, a);
        projection(&mut t, block, b);
        baseline(&t.c.p.w);
        let a = live(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        assert_eq!(
            a.paths()
                .iter()
                .find(|p| p.variant() == SumVariant::Left)
                .unwrap()
                .lexical_projections()
                .len(),
            3
        );
    }
}
#[test]
fn k4c_actual_switch_reversal_does_not_change_path_authority() {
    for order in [false, true] {
        let mut t = valid_live(order);
        let f = &mut t.c.p.w.module.functions[t.c.p.w.declaration.function];
        if let Terminator::Switch { arms, .. } = &mut f.blocks[t.c.p.w.declaration.destination]
            .terminator
            .as_mut()
            .unwrap()
            .operation
        {
            arms.reverse()
        } else {
            unreachable!()
        };
        baseline(&t.c.p.w);
        let a = live(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        assert_eq!(a.paths()[0].variant(), SumVariant::Right);
    }
}
#[test]
fn k4c_old_tag_use_after_owned_case_is_refused() {
    for order in [false, true] {
        let mut t = valid_live(order);
        let b = t.c.left;
        let tag = t.c.p.w.declaration.members[0];
        let scalar = scalar_result(&t);
        add_scalar(&mut t, b, tag, scalar, false);
        refused_live(&t, "consumed group tag/tuple/leaf reused");
    }
}
#[test]
fn k4c_old_tag_use_after_empty_logical_case_is_refused() {
    for order in [false, true] {
        let mut t = valid_live(order);
        let b = t.c.right;
        let tag = t.c.p.w.declaration.members[0];
        let scalar = t.c.right_value;
        add_scalar(&mut t, b, scalar, tag, false);
        refused_live(&t, "consumed group tag/tuple/leaf reused");
    }
}
#[test]
fn k4c_old_managed_leaf_release_is_not_a_live_child_use() {
    for order in [false, true] {
        let mut t = valid_live(order);
        let b = t.c.left;
        let leaf = old_leaf(&t);
        release(&mut t, b, leaf);
        refused_live(&t, "consumed group tag/tuple/leaf reused");
    }
}
#[test]
fn k4c_projection_metadata_cannot_launder_an_old_joined_leaf() {
    for order in [false, true] {
        let mut t = valid_live(order);
        let b = t.c.left;
        let value = t.child_value;
        let (i, _) = projection(&mut t, b, value);
        baseline(&t.c.p.w);
        live(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        let leaf = old_leaf(&t);
        t.c.p.w.module.functions[t.c.p.w.declaration.function].instructions[i].operation =
            Instruction::BorrowProjection { value: leaf };
        refused_live(&t, "consumed group tag/tuple/leaf reused");
    }
}
#[test]
fn k4c_same_record_cannot_issue_the_whole_transfer_twice() {
    for order in [false, true] {
        let mut t = valid_live(order);
        second_case(&mut t, true);
        refused_live(&t, "second whole-group Case consumption");
    }
}
#[test]
fn k4c_fresh_record_cannot_consume_the_old_parent_and_tuple_again() {
    for order in [false, true] {
        let mut t = valid_live(order);
        second_case(&mut t, false);
        refused_live(&t, "second whole-group Case consumption");
    }
}
#[test]
fn k4c_projection_root_is_bound_to_the_actual_operand() {
    for order in [false, true] {
        let mut t = valid_live(order);
        let b = t.c.left;
        let value = t.child_value;
        let (i, _) = projection(&mut t, b, value);
        baseline(&t.c.p.w);
        live(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        let u = t.c.p.w.declaration.unrelated;
        t.c.p.w.module.functions[t.c.p.w.declaration.function].instructions[i].operation =
            Instruction::BorrowProjection { value: u };
        refused_live(&t, "projection root does not match actual input");
    }
}
#[test]
fn k4c_projection_parent_cannot_skip_its_actual_input_region() {
    for order in [false, true] {
        let mut t = valid_live(order);
        let b = t.c.left;
        let input = t.child_value;
        let (_, a) = projection(&mut t, b, input);
        let (_, v) = projection(&mut t, b, a);
        baseline(&t.c.p.w);
        live(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        let r = projection_region(&t, v);
        t.c.p.w.module.functions[t.c.p.w.declaration.function]
            .ownership_provenance
            .regions[r]
            .parent = None.into();
        refused_live(&t, "projection parent does not follow actual input");
    }
}
#[test]
fn k4c_projection_parent_cycle_uses_the_legacy_lineage_refusal() {
    for order in [false, true] {
        let mut t = valid_live(order);
        let b = t.c.left;
        let input = t.child_value;
        let (_, v) = projection(&mut t, b, input);
        baseline(&t.c.p.w);
        live(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        let r = projection_region(&t, v);
        t.c.p.w.module.functions[t.c.p.w.declaration.function]
            .ownership_provenance
            .regions[r]
            .parent = Some(r).into();
        refused_live(&t, "projection borrow lineage invalid");
    }
}
#[test]
fn k4c_child_cleanup_stops_for_the_transaction_driver() {
    for order in [false, true] {
        let mut t = valid_live(order);
        let b = t.c.left;
        let value = t.child_value;
        release(&mut t, b, value);
        refused_live(&t, "cleanup cut needs T/E and the private driver");
    }
}
#[test]
fn k4c_survivor_cleanup_is_also_a_held_cut_on_both_paths() {
    for order in [false, true] {
        for right in [false, true] {
            let mut t = valid_live(order);
            let b = if right { t.c.right } else { t.c.left };
            let value = t.c.p.w.declaration.unrelated;
            release(&mut t, b, value);
            refused_live(&t, "cleanup cut needs T/E and the private driver");
        }
    }
}
#[test]
fn k4c_fallible_scalar_step_stops_before_legacy_effect_application() {
    for order in [false, true] {
        let mut t = valid_live(order);
        let b = t.c.left;
        let scalar = scalar_result(&t);
        add_scalar(&mut t, b, scalar, scalar, true);
        refused_live(&t, "call/fallible/publication or unsupported cut needs T/E");
    }
}
#[test]
fn k4c_return_is_a_held_observation_boundary() {
    for order in [false, true] {
        let mut t = valid_live(order);
        t.c.p.w.module.functions[t.c.p.w.declaration.function].blocks[t.c.left]
            .terminator
            .as_mut()
            .unwrap()
            .operation = Terminator::Return {
            values: smallvec::smallvec![],
        };
        refused_live(&t, "return cut needs T/E and the private driver");
    }
}
#[test]
fn k4c_report_queries_do_not_issue_or_consume_runtime_authority() {
    let t = valid_live(false);
    let a = live(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
    let first = a.source().transitions()[0].cleanup_after();
    let mut copy = first.clone();
    copy.clear();
    assert_eq!(a.source().transitions()[0].cleanup_after(), first);
    assert!(!a.runtime_custody_issued());
    let b = live(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
    assert_eq!(
        b.paths()[0].required_live_owners(),
        a.paths()[0].required_live_owners()
    );
    assert!(!b.runtime_custody_issued());
}

#[path = "k4d_case_terminal_tests.rs"]
mod k4d_case_terminal_tests;
