//! PROPOSED / NOT RUN: component observations only; no full validity/activation.
use super::*;
use crate::lir::function::ValueDefinition;
use crate::lir::ids::InstId;
use crate::lir::ownership_validator::{
    CallResultTagState, OperandRole, RenameLineageBlocker, RenameMappingProblem,
    RenamedUseDeferredReason, SumGroupRenameDefinition, analyze_renamed_tag_guards,
};
use smallvec::smallvec;

struct Built {
    g: Group,
    id: LirFunctionId,
    entry: BlockId,
    phi: BlockId,
    work: BlockId,
    read: InstId,
    params: Vec<ValueId>,
    values: Vec<ValueId>,
    alias: Option<ValueId>,
}

fn fixture_body(shape: Shape, mode: &str) -> Built {
    let mut g = group(shape);
    let d = descriptor(&g.abi, SumGroupBoundary::Result);
    let layout = layout_id(&g.module, &d);
    let (id, phi, params) = super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
    let f = &mut g.module.functions[id];
    let entry = f.entry_block.unwrap();
    let original_entry = f.blocks[entry].params.to_vec();
    let Terminator::Jump { args, .. } = &f.blocks[entry].terminator.as_ref().unwrap().operation
    else {
        unreachable!()
    };
    let values = args.to_vec();
    let mut args = args.clone();
    let mut b = LirFunctionBuilder::new(f);
    let mut alias = None;
    if mode == "spliced" {
        args.swap(1, 2);
    }
    if mode == "partial" {
        let rep = g.module.representations.builtins.machine_i64;
        args[1] = b.append_instruction(
            entry,
            Instruction::IConst { value: 7 },
            &[rep],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
    }
    if matches!(mode, "alias" | "changed" | "early_alias") {
        let (rep, ty) = if mode == "changed" {
            (g.module.representations.builtins.boolean, LirType::Bool)
        } else {
            (g.module.representations.builtins.machine_i64, LirType::I64)
        };
        let value = b.append_instruction(
            entry,
            Instruction::BorrowProjection { value: values[1] },
            &[rep],
            &[ty],
            SourceAnchor::default(),
        )[0];
        args[1] = value;
        alias = Some(value);
        if mode == "changed" {
            b.function_mut().values[params[1]].representation = rep;
            b.function_mut().values[params[1]].lir_type = ty;
        }
        if mode == "early_alias" {
            let inst = b.function_mut().blocks[entry].instructions.pop().unwrap();
            b.function_mut().blocks[entry].instructions.insert(0, inst);
        }
    }
    b.function_mut().blocks[entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = if mode == "foreign" {
        Terminator::Switch {
            discriminant: values[0],
            arms: vec![
                SwitchArm {
                    value: u64::from(d.layout.tag.left),
                    target: phi,
                    args: args.clone(),
                },
                SwitchArm {
                    value: u64::from(d.layout.tag.right),
                    target: phi,
                    args: original_entry.iter().copied().collect(),
                },
            ],
            default_target: phi,
            default_args: args,
        }
    } else {
        Terminator::Jump { target: phi, args }
    };
    let work = if matches!(mode, "unguarded" | "stale_loop") {
        phi
    } else {
        b.create_block()
    };
    if work != phi {
        let other = if mode == "merge" {
            work
        } else {
            b.create_block()
        };
        let invalid = b.create_block();
        let tag = if mode == "old_tag" {
            values[0]
        } else {
            params[0]
        };
        b.function_mut().blocks[phi]
            .terminator
            .as_mut()
            .unwrap()
            .operation = Terminator::Switch {
            discriminant: tag,
            arms: vec![
                SwitchArm {
                    value: u64::from(d.layout.tag.left),
                    target: if mode == "default" { other } else { work },
                    args: smallvec![],
                },
                SwitchArm {
                    value: u64::from(d.layout.tag.right),
                    target: other,
                    args: smallvec![],
                },
            ],
            default_target: if mode == "default" { work } else { invalid },
            default_args: smallvec![],
        };
        if other != work {
            b.terminate(
                other,
                Terminator::Return {
                    values: params.iter().copied().collect(),
                },
                SourceAnchor::default(),
            )
            .unwrap();
        }
        b.terminate(
            invalid,
            Terminator::AbortInvalidSumTag {
                layout,
                observed_tag: tag,
            },
            SourceAnchor::default(),
        )
        .unwrap();
    }
    let slot = if mode == "wrong" {
        d.layout.variant_regions[1].component_range.start
    } else {
        d.layout.variant_regions[0]
            .component_range
            .clone()
            .find(|n| g.abi.returns[*n].ty == LirType::EnvironmentRef)
            .unwrap_or(d.layout.variant_regions[0].component_range.start)
    };
    let operation = if g.abi.returns[slot].ty == LirType::EnvironmentRef {
        Instruction::LoadCapture {
            environment: params[slot],
            capture: 0,
        }
    } else {
        Instruction::IAddWrapping {
            lhs: params[slot],
            rhs: params[slot],
        }
    };
    let rep = g.module.representations.builtins.machine_i64;
    b.append_instruction(
        work,
        operation,
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    let read = *b.function().blocks[work].instructions.last().unwrap();
    let terminal = if mode == "stale_loop" {
        let back = b.create_block();
        let other = b.create_block();
        let invalid = b.create_block();
        b.terminate(
            back,
            Terminator::Jump {
                target: phi,
                args: params.iter().copied().collect(),
            },
            SourceAnchor::default(),
        )
        .unwrap();
        b.terminate(
            other,
            Terminator::Return {
                values: params.iter().copied().collect(),
            },
            SourceAnchor::default(),
        )
        .unwrap();
        b.terminate(
            invalid,
            Terminator::AbortInvalidSumTag {
                layout,
                observed_tag: params[0],
            },
            SourceAnchor::default(),
        )
        .unwrap();
        Terminator::Switch {
            discriminant: params[0],
            arms: vec![
                SwitchArm {
                    value: u64::from(d.layout.tag.left),
                    target: back,
                    args: smallvec![],
                },
                SwitchArm {
                    value: u64::from(d.layout.tag.right),
                    target: other,
                    args: smallvec![],
                },
            ],
            default_target: invalid,
            default_args: smallvec![],
        }
    } else if mode == "loop" {
        Terminator::Jump {
            target: phi,
            args: params.iter().copied().collect(),
        }
    } else {
        Terminator::Return {
            values: params.iter().copied().collect(),
        }
    };
    if work == phi {
        b.function_mut().blocks[phi]
            .terminator
            .as_mut()
            .unwrap()
            .operation = terminal;
    } else {
        b.terminate(work, terminal, SourceAnchor::default())
            .unwrap();
    }
    b.finish().unwrap();
    Built {
        g,
        id,
        entry,
        phi,
        work,
        read,
        params,
        values,
        alias,
    }
}

fn plain(mode: &str) -> Built {
    fixture_body(sum(Shape::I64, Shape::I64), mode)
}

#[test]
fn p3b2b2_phi_payload_requires_a_case_on_the_new_exact_tag() {
    for mode in ["unguarded", "old_tag", "merge", "default"] {
        let f = plain(mode);
        let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
        assert!(
            a.groups()
                .iter()
                .any(|g| g.members() == f.params.as_slice() && g.lineage_ready())
        );
        assert!(
            a.issues().iter().any(|i| i.role == OperandRole::ScalarRead
                && i.observed == CallResultTagState::Unrefined)
        );
    }
    let f = plain("guarded");
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(a.issues().is_empty());
}

#[test]
fn p3b2b2_matching_phi_case_refines_actual_environment_payload() {
    let f = fixture_body(sum(Shape::F, Shape::I64), "guarded");
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(a.issues().is_empty());
    let f = fixture_body(sum(Shape::F, Shape::I64), "unguarded");
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.issues()
            .iter()
            .any(|i| i.role == OperandRole::EnvironmentRead)
    );
}

#[test]
fn p3b2b2_wrong_phi_variant_cannot_use_the_other_payload() {
    let f = plain("wrong");
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(a.issues().iter().any(|i| i.required == SumVariant::Right
        && i.observed == CallResultTagState::Refined(SumVariant::Left)));
}

#[test]
fn p3b2b2_same_origin_loop_keeps_the_complete_equation_and_fresh_phi_case() {
    let f = plain("loop");
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let group = a
        .groups()
        .iter()
        .position(|g| g.members() == f.params.as_slice())
        .unwrap();
    assert!(a.groups()[group].lineage_ready());
    assert_eq!(a.incoming().iter().filter(|m| m.group == group).count(), 2);
    assert_eq!(
        a.state_at(group, f.phi),
        Some(CallResultTagState::Unrefined)
    );
    assert_eq!(
        a.state_at(group, f.work),
        Some(CallResultTagState::Refined(SumVariant::Left))
    );
    assert!(a.issues().is_empty());
}

#[test]
fn p3b2b2_phi_reexecution_does_not_reuse_a_previous_case() {
    let f = plain("stale_loop");
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.issues()
            .iter()
            .any(|i| i.observed == CallResultTagState::Unrefined)
    );
}

#[test]
fn p3b2b2_alias_composed_incoming_tuple_retains_exact_dependency_steps() {
    let f = plain("alias");
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.groups()
            .iter()
            .any(|g| g.members() == f.params.as_slice() && g.lineage_ready())
    );
    let operand = a
        .edges()
        .iter()
        .find(|e| e.predecessor == f.entry)
        .unwrap()
        .operands
        .get(1)
        .unwrap();
    assert_eq!(operand.value, f.alias.unwrap());
    assert_eq!(operand.base, f.values[1]);
    assert_eq!(operand.aliases.len(), 1);
    assert!(operand.ssa_available && !operand.changed_view);
    assert!(!operand.coordinates.is_empty());
    assert!(a.issues().is_empty());
    assert!(!a.source().source().issues().is_empty());
}

#[test]
fn p3b2b2_alias_before_its_source_is_an_incoming_availability_blocker() {
    let f = plain("early_alias");
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.incoming()
            .iter()
            .any(|m| m.problem == Some(RenameMappingProblem::UnavailableSource))
    );
    assert!(
        a.groups()
            .iter()
            .filter(|g| g.members() == f.params.as_slice())
            .all(|g| !g.lineage_ready())
    );
}

#[test]
fn p3b2b2_changed_edge_view_is_reported_and_never_establishes_lineage() {
    let f = plain("changed");
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.incoming()
            .iter()
            .any(|m| m.problem == Some(RenameMappingProblem::ChangedView))
    );
    assert!(a.groups().iter().any(|g| g.members() == f.params.as_slice()
        && g.blockers().contains(&RenameLineageBlocker::LayoutView)));
    assert!(
        a.groups()
            .iter()
            .filter(|g| g.members() == f.params.as_slice())
            .all(|g| !g.lineage_ready())
    );
}

#[test]
fn p3b2b2_all_spliced_incoming_edges_still_have_explicit_candidate_maps() {
    let f = plain("spliced");
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.incoming()
            .iter()
            .any(|m| m.problem == Some(RenameMappingProblem::Spliced))
    );
    assert!(
        a.groups()
            .iter()
            .any(|g| g.members() == f.params.as_slice() && !g.lineage_ready())
    );
    assert!(
        a.deferred_uses()
            .iter()
            .any(|u| u.reason == RenamedUseDeferredReason::UnresolvedLineage)
    );
}

#[test]
fn p3b2b2_partial_origin_is_not_completed_with_a_scalar_lookalike() {
    let f = plain("partial");
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.incoming()
            .iter()
            .any(|m| m.problem == Some(RenameMappingProblem::Partial))
    );
    assert!(
        a.groups()
            .iter()
            .filter(|g| g.members() == f.params.as_slice())
            .all(|g| !g.lineage_ready())
    );
}

#[test]
fn p3b2b2_mixed_foreign_origins_keep_all_physical_incoming_alternatives() {
    let f = plain("foreign");
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let groups = a
        .groups()
        .iter()
        .enumerate()
        .filter(|(_, g)| g.members() == f.params.as_slice())
        .collect::<Vec<_>>();
    assert_eq!(groups.len(), 2);
    assert!(groups.iter().all(|(_, g)| !g.lineage_ready()));
    for (group, _) in groups {
        assert_eq!(a.incoming().iter().filter(|m| m.group == group).count(), 3);
    }
    assert!(
        a.incoming()
            .iter()
            .any(|m| m.problem == Some(RenameMappingProblem::ForeignOrigin))
    );
}

#[test]
fn p3b2b2_changed_view_of_a_ready_phi_member_stays_a_deferred_use() {
    let mut f = plain("guarded");
    let function = &mut f.g.module.functions[f.id];
    let mut b = LirFunctionBuilder::new(function);
    let rep = f.g.module.representations.builtins.boolean;
    let alias = b.append_instruction(
        f.work,
        Instruction::BorrowProjection { value: f.params[1] },
        &[rep],
        &[LirType::Bool],
        SourceAnchor::default(),
    )[0];
    let alias_inst = b.function_mut().blocks[f.work].instructions.pop().unwrap();
    b.function_mut().blocks[f.work]
        .instructions
        .insert(0, alias_inst);
    b.function_mut().instructions[f.read].operation = Instruction::IAddWrapping {
        lhs: alias,
        rhs: alias,
    };
    b.finish().unwrap();
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.deferred_uses()
            .iter()
            .any(|u| u.reason == RenamedUseDeferredReason::ChangedView && u.value == alias)
    );
}

#[test]
fn p3b2b2_phi_alias_result_index_uses_its_exact_error_phase() {
    let mut f = plain("guarded");
    let function = &mut f.g.module.functions[f.id];
    let mut b = LirFunctionBuilder::new(function);
    let rep = f.g.module.representations.builtins.machine_i64;
    let alias = b.append_instruction(
        f.work,
        Instruction::BorrowProjection { value: f.params[1] },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    let alias_inst = b.function_mut().blocks[f.work].instructions.pop().unwrap();
    b.function_mut().blocks[f.work]
        .instructions
        .insert(0, alias_inst);
    b.function_mut().values[alias].definition = ValueDefinition::InstructionResult {
        instruction: alias_inst,
        index: 1,
    };
    b.function_mut().instructions[f.read].operation = Instruction::IAddWrapping {
        lhs: alias,
        rhs: alias,
    };
    b.finish().unwrap();
    let error = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id])
        .err()
        .unwrap();
    assert!(
        error
            .to_string()
            .contains("P3B2B2RenamedTagGuard: borrow result index is not zero")
    );
}

#[test]
fn p3b2b2_phi_alias_cycle_cannot_bootstrap_a_dependency() {
    let mut f = plain("guarded");
    let function = &mut f.g.module.functions[f.id];
    let mut b = LirFunctionBuilder::new(function);
    let rep = f.g.module.representations.builtins.machine_i64;
    let alias = b.append_instruction(
        f.work,
        Instruction::BorrowProjection { value: f.params[1] },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    let inst = b.function_mut().blocks[f.work].instructions.pop().unwrap();
    b.function_mut().blocks[f.work].instructions.insert(0, inst);
    b.function_mut().instructions[inst].operation = Instruction::BorrowProjection { value: alias };
    b.function_mut().instructions[f.read].operation = Instruction::IAddWrapping {
        lhs: alias,
        rhs: alias,
    };
    b.finish().unwrap();
    let error = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id])
        .err()
        .unwrap();
    assert!(
        error
            .to_string()
            .contains("P3B2B2RenamedTagGuard: alias dependency cycle")
    );
}

#[test]
fn p3b2b2_a_missing_source_group_blocks_downstream_whole_phis() {
    let mut f = plain("spliced");
    let function = &mut f.g.module.functions[f.id];
    let mut b = LirFunctionBuilder::new(function);
    let next = b.create_block();
    let params = f
        .g
        .abi
        .returns
        .iter()
        .map(|r| b.append_block_parameter(next, r.representation, r.ty, SourceAnchor::default()))
        .collect::<Vec<_>>();
    b.function_mut().blocks[f.work]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: next,
        args: f.params.iter().copied().collect(),
    };
    b.terminate(
        next,
        Terminator::Return {
            values: params.iter().copied().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(a.groups().iter().any(|g| {
        g.members() == params.as_slice()
            && g.blockers()
                .iter()
                .any(|b| matches!(b, RenameLineageBlocker::SourceDependency { .. }))
    }));
}

#[test]
fn p3b2b2_boundary_and_consume_roles_remain_explicit_carrier_work() {
    let mut f = plain("guarded");
    let function = &mut f.g.module.functions[f.id];
    let mut b = LirFunctionBuilder::new(function);
    b.append_instruction(
        f.work,
        Instruction::ConsumeAggregate {
            consume: crate::lir::ids::AggregateConsumeId::from_u32(0),
            values: smallvec![f.params[1]],
        },
        &[],
        &[],
        SourceAnchor::default(),
    );
    b.append_instruction(
        f.work,
        Instruction::ConsumeSumVariant {
            consume: crate::lir::ids::SumConsumeId::from_u32(0),
            values: smallvec![f.params[1]],
        },
        &[],
        &[],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    for role in [
        OperandRole::AggregateLane { index: 0 },
        OperandRole::SumConsumeLane { index: 0 },
        OperandRole::ReturnValue { index: 1 },
    ] {
        assert!(
            a.deferred_uses()
                .iter()
                .any(|u| u.role == role && u.reason == RenamedUseDeferredReason::Carrier)
        );
    }
}

#[test]
fn p3b2b2_constructor_ids_and_parent_findings_are_never_discharged() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let id = helper(&mut g, SumVariant::Left, &[0, 1, 2]);
    let a = analyze_renamed_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert_eq!(a.source().source().unexamined_constructors().len(), 2);
    assert!(
        a.groups()
            .iter()
            .all(|g| g.definition() == SumGroupRenameDefinition::Original)
    );
}

#[test]
fn p3b2b2_new_guard_diagnostics_preserve_current_acceptance_and_provenance() {
    let f = plain("unguarded");
    OwnershipValidator::validate(&f.g.module).unwrap();
    let before = f.g.module.functions[f.id].ownership_provenance.clone();
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(!a.issues().is_empty());
    assert_eq!(f.g.module.functions[f.id].ownership_provenance, before);
    OwnershipValidator::validate(&f.g.module).unwrap();
}

#[test]
fn p3b2b2_call_result_must_exist_on_the_actual_incoming_edge() {
    let mut f = plain("guarded");
    let function = &mut f.g.module.functions[f.id];
    let call = function.blocks[f.entry].instructions.remove(0);
    function.blocks[f.work].instructions.insert(0, call);
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.incoming()
            .iter()
            .any(|m| m.problem == Some(RenameMappingProblem::UnavailableSource))
    );
    assert!(
        a.groups()
            .iter()
            .filter(|g| g.members() == f.params.as_slice())
            .all(|g| !g.lineage_ready())
    );
}

#[test]
fn p3b2b2_alias_definition_must_dominate_the_guarded_payload_use() {
    for bypass in [false, true] {
        let mut f = plain("guarded");
        let definition = if bypass {
            let Terminator::Switch { arms, .. } = &f.g.module.functions[f.id].blocks[f.phi]
                .terminator
                .as_ref()
                .unwrap()
                .operation
            else {
                unreachable!()
            };
            arms[1].target
        } else {
            f.work
        };
        let function = &mut f.g.module.functions[f.id];
        let mut b = LirFunctionBuilder::new(function);
        let rep = f.g.module.representations.builtins.machine_i64;
        let alias = b.append_instruction(
            definition,
            Instruction::BorrowProjection { value: f.params[1] },
            &[rep],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        let inst = b.function_mut().blocks[definition]
            .instructions
            .pop()
            .unwrap();
        b.function_mut().blocks[definition]
            .instructions
            .insert(0, inst);
        b.function_mut().instructions[f.read].operation = Instruction::IAddWrapping {
            lhs: alias,
            rhs: alias,
        };
        b.finish().unwrap();
        let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
        if bypass {
            assert!(
                a.issues()
                    .iter()
                    .any(|i| i.value == alias && i.observed == CallResultTagState::Unavailable)
            );
        } else {
            assert!(a.issues().is_empty());
        }
    }
}

#[test]
fn p3b2b2_entry_backedges_cannot_invent_an_external_origin_binding() {
    let mut f = plain("guarded");
    let mut args = f.params.clone();
    args.swap(1, 2);
    f.g.module.functions[f.id].blocks[f.work]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: f.entry,
        args: args.iter().copied().collect(),
    };
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.groups()
            .iter()
            .any(|g| g.blockers().contains(&RenameLineageBlocker::ExternalEntry))
    );
    let entry_values = f.g.module.functions[f.id].blocks[f.entry].params.as_slice();
    assert!(a.groups().iter().any(|g| g.members() == entry_values
        && g.definition() == SumGroupRenameDefinition::Original
        && !g.lineage_ready()));
}

#[test]
fn p3b2b2_unit_alternatives_keep_the_real_tag_without_payload_owners() {
    let mut g = group(sum(Shape::Unit, Shape::Unit));
    let (id, phi, params) = super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
    let a = analyze_renamed_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    let group = a
        .groups()
        .iter()
        .position(|g| g.members() == params.as_slice())
        .unwrap();
    assert_eq!(params.len(), 1);
    assert!(a.groups()[group].lineage_ready());
    assert_eq!(a.state_at(group, phi), Some(CallResultTagState::Unrefined));
    assert!(a.issues().is_empty());
}

#[test]
fn p3b2b2_duplicate_windows_keep_distinct_tags_and_actual_argument_ranges() {
    let mut f = plain("guarded");
    let function = &mut f.g.module.functions[f.id];
    let mut b = LirFunctionBuilder::new(function);
    let extra = f
        .g
        .abi
        .returns
        .iter()
        .map(|r| b.append_block_parameter(f.phi, r.representation, r.ty, SourceAnchor::default()))
        .collect::<Vec<_>>();
    let args = f.values.iter().chain(&f.values).copied().collect();
    b.function_mut().blocks[f.entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: f.phi,
        args,
    };
    b.function_mut().instructions[f.read].operation = Instruction::IAddWrapping {
        lhs: extra[1],
        rhs: extra[1],
    };
    b.finish().unwrap();
    let a = analyze_renamed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let group = a
        .groups()
        .iter()
        .position(|g| g.members() == extra.as_slice())
        .unwrap();
    assert!(a.groups()[group].lineage_ready());
    assert!(
        a.incoming()
            .iter()
            .any(|m| m.group == group && m.arguments == (3..6))
    );
    assert!(
        a.issues()
            .iter()
            .any(|i| i.group == group && i.observed == CallResultTagState::Unrefined)
    );
}
