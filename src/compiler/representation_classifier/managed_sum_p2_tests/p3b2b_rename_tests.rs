//! PROPOSED / NOT RUN: potential-lineage component controls, not validity proofs.
use super::*;
use crate::lir::function::ValueDefinition;
use crate::lir::ownership_validator::{
    EntryGuardSite, OperandRole, SumGroupRenameDefinition, SumGroupRenameOrigin,
    analyze_sum_group_potential_renames,
};
use smallvec::smallvec;

fn fixture_body(mode: &str) -> (Group, LirFunctionId, BlockId, Vec<ValueId>) {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, target, parameters) = super::p3b2b_raw_parent_controls::renamed_result(&mut g, true);
    let f = &mut g.module.functions[id];
    let entry = f.entry_block.unwrap();
    let entry_values = f.blocks[entry].params.to_vec();
    let Terminator::Jump { args, .. } = &f.blocks[entry].terminator.as_ref().unwrap().operation
    else {
        unreachable!()
    };
    let values = args.clone();
    let mut b = LirFunctionBuilder::new(f);
    if mode == "chain" {
        let next = b.create_block();
        let renamed = g
            .abi
            .returns
            .iter()
            .map(|r| {
                b.append_block_parameter(next, r.representation, r.ty, SourceAnchor::default())
            })
            .collect::<Vec<_>>();
        b.function_mut().blocks[target]
            .terminator
            .as_mut()
            .unwrap()
            .operation = Terminator::Jump {
            target: next,
            args: parameters.iter().copied().collect(),
        };
        b.terminate(
            next,
            Terminator::Return {
                values: renamed.iter().copied().collect(),
            },
            SourceAnchor::default(),
        )
        .unwrap();
    } else if mode == "cycle" {
        b.function_mut().blocks[target]
            .terminator
            .as_mut()
            .unwrap()
            .operation = Terminator::Jump {
            target,
            args: parameters.iter().copied().collect(),
        };
    } else if matches!(mode, "duplicate" | "gap" | "foreign") {
        let mut other = values.clone();
        if mode == "gap" {
            other.swap(1, 2);
        }
        if mode == "foreign" {
            other = entry_values.iter().copied().collect();
        }
        b.function_mut().blocks[entry]
            .terminator
            .as_mut()
            .unwrap()
            .operation = Terminator::Switch {
            discriminant: values[0],
            arms: vec![
                SwitchArm {
                    value: 0,
                    target,
                    args: values.clone(),
                },
                SwitchArm {
                    value: 1,
                    target,
                    args: other,
                },
            ],
            default_target: target,
            default_args: values,
        };
    } else if mode == "entry" {
        b.function_mut().blocks[entry]
            .terminator
            .as_mut()
            .unwrap()
            .operation = Terminator::Jump {
            target,
            args: entry_values.iter().copied().collect(),
        };
    }
    b.finish().unwrap();
    (g, id, target, parameters)
}

#[test]
fn p3b2b_call_result_renames_get_exact_new_tag_and_duplicate_reads() {
    let (g, id, target, params) = fixture_body("jump");
    let a = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id]).unwrap();
    let (index, renamed) = a
        .groups()
        .iter()
        .enumerate()
        .find(|(_, group)| group.members() == params.as_slice())
        .unwrap();
    assert_eq!(renamed.tag(), params[0]);
    assert!(
        matches!(renamed.definition(), SumGroupRenameDefinition::BlockParameters { block, start: 0 } if block == target)
    );
    assert!(matches!(
        a.origin(renamed.origin()),
        Some(SumGroupRenameOrigin::CallResult(_))
    ));
    assert_eq!(
        a.occurrences()
            .iter()
            .filter(|o| o.group == index && o.role == OperandRole::ScalarRead)
            .count(),
        2
    );
    assert!(a.uncovered_incoming().is_empty());
    assert!(a.unmapped_edge_occurrences().is_empty());
}

#[test]
fn p3b2b_entry_renames_keep_entry_semantic_origin() {
    let (g, id, _, params) = fixture_body("entry");
    let a = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id]).unwrap();
    let renamed = a
        .groups()
        .iter()
        .find(|group| group.members() == params.as_slice())
        .unwrap();
    assert!(matches!(
        a.origin(renamed.origin()),
        Some(SumGroupRenameOrigin::Entry(_))
    ));
}

#[test]
fn p3b2b_indirect_result_rename_keeps_the_checked_call_identity() {
    let (mut g, id, _, params) = fixture_body("jump");
    let protocol = g.module.callable_signatures.by_definition[g.definition].unwrap();
    let signature = g.module.callable_signatures.abi(protocol).unwrap();
    let f = &mut g.module.functions[id];
    let entry = f.entry_block.unwrap();
    let call = f.blocks[entry].instructions[0];
    let Instruction::CallStatic { function, args } = f.instructions[call].operation.clone() else {
        unreachable!()
    };
    let mut b = LirFunctionBuilder::new(f);
    let callee = b.append_instruction(
        entry,
        Instruction::FunctionRef { function },
        &[g.module.representations.builtins.function_ref],
        &[LirType::FunctionRef],
        SourceAnchor::default(),
    )[0];
    let reference = b.function_mut().blocks[entry].instructions.pop().unwrap();
    b.function_mut().blocks[entry]
        .instructions
        .insert(0, reference);
    b.function_mut().instructions[call].operation = Instruction::CallIndirect {
        callee,
        signature,
        arguments: args,
    };
    b.finish().unwrap();
    let a = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id]).unwrap();
    let renamed = a
        .groups()
        .iter()
        .find(|group| group.members() == params.as_slice())
        .unwrap();
    assert!(
        matches!(a.origin(renamed.origin()), Some(SumGroupRenameOrigin::CallResult(origin)) if origin.instruction == call)
    );
}

#[test]
fn p3b2b_boolean_branch_edges_remain_separate_without_granting_case_facts() {
    let (mut g, id, target, _) = fixture_body("jump");
    let f = &mut g.module.functions[id];
    let entry = f.entry_block.unwrap();
    let Terminator::Jump { args, .. } = &f.blocks[entry].terminator.as_ref().unwrap().operation
    else {
        unreachable!()
    };
    let args = args.clone();
    let mut b = LirFunctionBuilder::new(f);
    let rep = g.module.representations.builtins.boolean;
    let condition = b.append_instruction(
        entry,
        Instruction::ICmp {
            cond: crate::lir::inst::IntCondition::Eq,
            lhs: args[1],
            rhs: args[1],
        },
        &[rep],
        &[LirType::Bool],
        SourceAnchor::default(),
    )[0];
    b.function_mut().blocks[entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Branch {
        condition,
        then_target: target,
        then_args: args.clone(),
        else_target: target,
        else_args: args,
    };
    b.finish().unwrap();
    let a = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id]).unwrap();
    assert_eq!(
        a.edges()
            .iter()
            .map(|edge| edge.successor)
            .collect::<Vec<_>>(),
        vec![0, 1]
    );
    assert!(!a.source().issues().is_empty());
}

#[test]
fn p3b2b_single_lane_alias_is_not_a_complete_group_rename() {
    let (mut g, id, target, _) = fixture_body("jump");
    let f = &mut g.module.functions[id];
    let entry = f.entry_block.unwrap();
    let Terminator::Jump { args, .. } = &f.blocks[entry].terminator.as_ref().unwrap().operation
    else {
        unreachable!()
    };
    let mut args = args.clone();
    let original = args[1];
    let mut b = LirFunctionBuilder::new(f);
    let rep = g.module.representations.builtins.machine_i64;
    args[1] = b.append_instruction(
        entry,
        Instruction::BorrowProjection { value: original },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    b.function_mut().blocks[entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump { target, args };
    b.finish().unwrap();
    let a = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id]).unwrap();
    assert!(a.edges().is_empty());
    assert_eq!(a.source().aliases().len(), 1);
    assert_eq!(a.unmapped_edge_occurrences().len(), 2);
}

#[test]
fn p3b2b_chained_renames_reach_a_fixed_point_without_fabricating_origins() {
    let (g, id, _, _) = fixture_body("chain");
    let a = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id]).unwrap();
    assert_eq!(a.edges().len(), 2);
    assert_eq!(
        a.groups()
            .iter()
            .filter(|group| matches!(
                group.definition(),
                SumGroupRenameDefinition::BlockParameters { .. }
            ))
            .count(),
        2
    );
    assert_eq!(a.edges()[0].destination, a.edges()[1].source);
}

#[test]
fn p3b2b_cycles_terminate_and_keep_the_backedge_occurrence() {
    let (g, id, target, _) = fixture_body("cycle");
    let a = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id]).unwrap();
    assert_eq!(a.edges().len(), 2);
    assert!(a.uncovered_incoming().is_empty());
    assert!(
        a.edges()
            .iter()
            .any(|edge| edge.predecessor == target && edge.source == edge.destination)
    );
}

#[test]
fn p3b2b_same_target_switch_arms_and_default_are_distinct_occurrences() {
    let (g, id, _, _) = fixture_body("duplicate");
    let a = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id]).unwrap();
    assert_eq!(
        a.edges()
            .iter()
            .map(|edge| edge.successor)
            .collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
    assert_eq!(a.edges()[0].destination, a.edges()[2].destination);
}

#[test]
fn p3b2b_spliced_payload_is_unmapped_and_an_incoming_gap() {
    let (g, id, _, _) = fixture_body("gap");
    let a = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id]).unwrap();
    assert_eq!(a.edges().len(), 2);
    assert_eq!(a.uncovered_incoming().len(), 1);
    assert_eq!(a.uncovered_incoming()[0].successor, 1);
    assert_eq!(a.unmapped_edge_occurrences().len(), 3);
}

#[test]
fn p3b2b_equal_shape_foreign_origins_stay_separate_at_the_same_phi() {
    let (g, id, _, params) = fixture_body("foreign");
    let a = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id]).unwrap();
    let alternatives = a
        .groups()
        .iter()
        .filter(|group| group.members() == params.as_slice())
        .collect::<Vec<_>>();
    assert_eq!(alternatives.len(), 2);
    assert_ne!(alternatives[0].origin(), alternatives[1].origin());
    assert_eq!(a.uncovered_incoming().len(), 3);
    assert!(
        a.occurrences()
            .iter()
            .filter(|o| o.role == OperandRole::ScalarRead)
            .count()
            == 4
    );
}

#[test]
fn p3b2b_destination_ssa_index_and_type_are_checked() {
    let (mut g, id, target, params) = fixture_body("jump");
    g.module.functions[id].values[params[1]].definition = ValueDefinition::BlockParameter {
        block: target,
        index: 2,
    };
    let error = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id])
        .err()
        .unwrap();
    assert!(
        error
            .to_string()
            .contains("P3B2BSumGroupRename: destination parameter SSA version is not exact")
    );
    let (mut g, id, _, params) = fixture_body("jump");
    g.module.functions[id].values[params[1]].lir_type = LirType::Bool;
    let error = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id])
        .err()
        .unwrap();
    assert!(
        error
            .to_string()
            .contains("P3B2BSumGroupRename: edge type or representation differs")
    );
}

#[test]
fn p3b2b_destination_representation_and_arity_are_checked() {
    let (mut g, id, _, params) = fixture_body("jump");
    g.module.functions[id].values[params[1]].representation =
        g.module.representations.builtins.boolean;
    let error = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id])
        .err()
        .unwrap();
    assert!(
        error
            .to_string()
            .contains("P3B2BSumGroupRename: edge type or representation differs")
    );
    let (mut g, id, target, _) = fixture_body("jump");
    g.module.functions[id].blocks[target].params.pop();
    let error = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id])
        .err()
        .unwrap();
    // The inherited entry pass rejects arity before the new rename pass runs.
    assert!(
        error
            .to_string()
            .contains("P3BEntryTagGuard: edge tuple is malformed")
    );
}

#[test]
fn p3b2b_duplicate_complete_windows_preserve_argument_positions() {
    let (mut g, id, target, params) = fixture_body("jump");
    let f = &mut g.module.functions[id];
    let entry = f.entry_block.unwrap();
    let Terminator::Jump { args, .. } = &f.blocks[entry].terminator.as_ref().unwrap().operation
    else {
        unreachable!()
    };
    let mut args = args.clone();
    let copy = args.clone();
    args.extend(copy);
    let mut b = LirFunctionBuilder::new(f);
    for result in &g.abi.returns {
        b.append_block_parameter(
            target,
            result.representation,
            result.ty,
            SourceAnchor::default(),
        );
    }
    b.function_mut().blocks[entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump { target, args };
    b.finish().unwrap();
    let a = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id]).unwrap();
    assert_eq!(a.edges().len(), 2);
    assert_eq!(a.edges()[0].arguments, 0..params.len());
    assert_eq!(a.edges()[1].arguments, params.len()..2 * params.len());
    assert_ne!(a.edges()[0].destination, a.edges()[1].destination);
}

#[test]
fn p3b2b_unreachable_predecessors_remain_explicit() {
    let (mut g, id, target, params) = fixture_body("jump");
    let f = &mut g.module.functions[id];
    let mut b = LirFunctionBuilder::new(f);
    let unreachable = b.create_block();
    b.terminate(
        unreachable,
        Terminator::Jump {
            target,
            args: params.iter().copied().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    let a = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id]).unwrap();
    assert!(a.edges().iter().any(|edge| edge.predecessor == unreachable));
}

#[test]
fn p3b2b_aggregate_and_sum_consume_lanes_are_occurrences_without_plan_authority() {
    let (mut g, id, target, params) = fixture_body("jump");
    let f = &mut g.module.functions[id];
    let mut b = LirFunctionBuilder::new(f);
    b.append_instruction(
        target,
        Instruction::ConsumeAggregate {
            consume: crate::lir::ids::AggregateConsumeId::from_u32(0),
            values: smallvec![params[1], params[1]],
        },
        &[],
        &[],
        SourceAnchor::default(),
    );
    b.append_instruction(
        target,
        Instruction::ConsumeSumVariant {
            consume: crate::lir::ids::SumConsumeId::from_u32(0),
            values: smallvec![params[2]],
        },
        &[],
        &[],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    let a = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id]).unwrap();
    let lanes = a
        .occurrences()
        .iter()
        .filter(|o| {
            matches!(
                o.role,
                OperandRole::AggregateLane { .. } | OperandRole::SumConsumeLane { .. }
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(lanes.len(), 3);
    assert_eq!(lanes[0].required, Some(SumVariant::Left));
    assert_eq!(lanes[2].required, Some(SumVariant::Right));
}

#[test]
fn p3b2b_constructor_ids_and_parent_reports_remain_visible() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let id = helper(&mut g, SumVariant::Left, &[0, 1, 2]);
    let a = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id]).unwrap();
    assert_eq!(a.source().unexamined_constructors().len(), 2);
    assert!(a.groups().iter().all(|group| matches!(
        a.origin(group.origin()),
        Some(SumGroupRenameOrigin::Entry(_))
    )));
}

#[test]
fn p3b2b_unit_alternatives_still_rename_the_nonempty_tag_tuple() {
    let mut g = group(sum(Shape::Unit, Shape::Unit));
    let (id, _, params) = super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
    assert_eq!(params.len(), 1);
    let a = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id]).unwrap();
    let renamed = a
        .groups()
        .iter()
        .find(|group| group.members() == params.as_slice())
        .unwrap();
    assert_eq!(renamed.tag(), params[0]);
    assert_eq!(a.edges().len(), 1);
    assert!(
        a.occurrences()
            .iter()
            .all(|occurrence| occurrence.required.is_none())
    );
}

#[test]
fn p3b2b_partial_payload_edge_does_not_invent_a_destination_group() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, _, values) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    let f = &mut g.module.functions[id];
    let entry = f.entry_block.unwrap();
    let mut b = LirFunctionBuilder::new(f);
    let target = b.create_block();
    let rep = g.module.representations.builtins.machine_i64;
    b.append_block_parameter(target, rep, LirType::I64, SourceAnchor::default());
    b.function_mut().blocks[entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target,
        args: smallvec![values[1]],
    };
    b.terminate(
        target,
        Terminator::Return {
            values: values.iter().copied().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    let a = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id]).unwrap();
    assert!(a.edges().is_empty());
    assert_eq!(a.unmapped_edge_occurrences().len(), 1);
    assert!(
        a.groups()
            .iter()
            .all(|group| group.definition() == SumGroupRenameDefinition::Original)
    );
}

#[test]
fn p3b2b_occurrence_ledger_preserves_current_acceptance_and_provenance() {
    let (g, id, _, _) = fixture_body("jump");
    OwnershipValidator::validate(&g.module).unwrap();
    let before = g.module.functions[id].ownership_provenance.clone();
    let a = analyze_sum_group_potential_renames(&g.module, &g.module.functions[id]).unwrap();
    assert!(
        a.occurrences()
            .iter()
            .any(|o| o.role == OperandRole::ScalarRead
                && matches!(o.site, EntryGuardSite::Instruction { .. }))
    );
    assert_eq!(g.module.functions[id].ownership_provenance, before);
    OwnershipValidator::validate(&g.module).unwrap();
}
