//! PROPOSED / NOT RUN: mixed-context/owner-input component observations.
use super::*;
use crate::lir::function::OwnedOrigin;
use crate::lir::ids::{OwnershipAtomId, ValueBundleId};
use crate::lir::ownership_validator::{
    CallResultTagState, MixedAlternativeProblem, MixedDeferredReason, MixedSumLocation,
    OperandRole, OwnerAlternativeStatus, OwnerInputProblem, analyze_mixed_tag_guards,
};
use crate::lir::provenance::{OwnershipAtomOrigin, OwnershipAtomSource};
use smallvec::smallvec;

struct Built {
    g: Group,
    id: LirFunctionId,
    entry: BlockId,
    phi: BlockId,
    work: BlockId,
    params: Vec<ValueId>,
    values: Vec<ValueId>,
}

fn build(shape: Shape, mode: &str) -> Built {
    let mut g = group(shape);
    let d = descriptor(&g.abi, SumGroupBoundary::Result);
    let layout = layout_id(&g.module, &d);
    let (id, phi, params) = super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
    let function = &mut g.module.functions[id];
    let entry = function.entry_block.unwrap();
    let entry_values = function.blocks[entry].params.to_vec();
    let Terminator::Jump { args, .. } = &function.blocks[entry]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    let values = args.to_vec();
    let mut right: smallvec::SmallVec<[ValueId; 4]> = entry_values.iter().copied().collect();
    let mut b = LirFunctionBuilder::new(function);
    if mode == "two_calls" {
        let call = b.function().blocks[entry].instructions[0];
        let operation = b.function().instructions[call].operation.clone();
        let reps = g
            .abi
            .returns
            .iter()
            .map(|r| r.representation)
            .collect::<Vec<_>>();
        let types = g.abi.returns.iter().map(|r| r.ty).collect::<Vec<_>>();
        right = b
            .append_instruction(entry, operation, &reps, &types, SourceAnchor::default())
            .iter()
            .copied()
            .collect();
    }
    if mode == "spliced" {
        right = values.iter().copied().collect();
        right.swap(1, 2);
    }
    if mode == "cross_path" {
        right = values.iter().copied().collect();
        right.swap(0, 2);
        right.swap(1, 3);
    }
    b.function_mut().blocks[entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Switch {
        discriminant: values[d.tag_position],
        arms: vec![
            SwitchArm {
                value: u64::from(d.layout.tag.left),
                target: phi,
                args: values.iter().copied().collect(),
            },
            SwitchArm {
                value: u64::from(d.layout.tag.right),
                target: phi,
                args: right,
            },
        ],
        default_target: phi,
        default_args: values.iter().copied().collect(),
    };
    let work = if mode == "unguarded" {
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
            values[d.tag_position]
        } else {
            params[d.tag_position]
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
    let variant = if mode == "wrong" { 1 } else { 0 };
    let slot = d.layout.variant_regions[variant]
        .component_range
        .clone()
        .find(|n| g.abi.returns[d.tag_position + *n].ty == LirType::EnvironmentRef)
        .or_else(|| {
            d.layout.variant_regions[variant]
                .component_range
                .clone()
                .find(|n| g.abi.returns[d.tag_position + *n].ty == LirType::I64)
        })
        .unwrap_or(d.layout.variant_regions[variant].component_range.start)
        + d.tag_position;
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
    let terminal = if mode == "loop" {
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
        params,
        values,
    }
}

fn plain(mode: &str) -> Built {
    build(sum(Shape::I64, Shape::I64), mode)
}

fn bind_call(f: &mut Built, summary_only: bool) -> (ValueBundleId, Vec<OwnershipAtomId>) {
    let d = descriptor(&f.g.abi, SumGroupBoundary::Result);
    let function = &mut f.g.module.functions[f.id];
    let mut fields = vec![None; f.values.len()];
    let mut atoms = Vec::new();
    for (profile, region) in [
        (&d.layout.ownership.left, &d.layout.variant_regions[0]),
        (&d.layout.ownership.right, &d.layout.variant_regions[1]),
    ] {
        for member in profile.managed_components.iter() {
            let index = region.component_range.start + usize::from(*member);
            let value = f.values[d.logical_range.start + index];
            let atom = function.ownership_provenance.create_owned_atom(
                d.logical[index].representation,
                OwnershipAtomSource::CallResult,
            );
            function.values[value].ownership = ValueOwnership::Owned {
                origin: OwnedOrigin::CallResult,
            };
            fields[d.logical_range.start + index] = Some(atom);
            atoms.push(atom);
        }
    }
    let summary = if summary_only {
        atoms.first().copied()
    } else {
        None
    };
    if summary_only {
        fields.fill(None);
    }
    let bundle = function
        .ownership_provenance
        .record_bundle_with_field_atoms(
            f.values.iter().copied().collect(),
            d.layout.representation,
            summary,
            fields.into_iter().map(Into::into).collect(),
        );
    (bundle, atoms)
}

#[test]
fn p3b2b3_entry_and_call_origins_form_one_explicit_phi_alternative_graph() {
    let f = plain("guarded");
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let node = a
        .nodes()
        .iter()
        .position(|n| n.members() == f.params.as_slice())
        .unwrap();
    assert!(a.nodes()[node].lineage_ready());
    assert_eq!(a.nodes()[node].parent_candidates().len(), 2);
    let alternatives = a
        .alternatives()
        .iter()
        .filter(|e| e.destination == node)
        .collect::<Vec<_>>();
    assert_eq!(alternatives.len(), 3);
    assert_ne!(alternatives[0].source, alternatives[1].source);
    assert!(
        alternatives
            .iter()
            .all(|e| e.problem.is_none() && e.compatible_sources.len() == 1)
    );
    assert_eq!(alternatives[0].exact_case, Some(SumVariant::Left));
    assert_eq!(alternatives[1].exact_case, None);
    assert!(a.issues().is_empty());
    assert!(
        a.source()
            .groups()
            .iter()
            .filter(|g| g.members() == f.params.as_slice())
            .all(|g| !g.lineage_ready())
    );
}

#[test]
fn p3b2b3_two_fresh_call_origins_keep_distinct_boundary_roots() {
    let f = plain("two_calls");
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let node = a
        .nodes()
        .iter()
        .position(|n| n.members() == f.params.as_slice())
        .unwrap();
    let sources = a
        .alternatives()
        .iter()
        .filter(|e| e.destination == node)
        .map(|e| e.source.unwrap())
        .collect::<Vec<_>>();
    assert_ne!(sources[0], sources[1]);
    assert!(
        sources
            .iter()
            .all(|n| matches!(a.nodes()[*n].location(), MixedSumLocation::Call { .. }))
    );
    assert!(a.nodes()[node].lineage_ready());
    assert!(a.issues().is_empty());
}

#[test]
fn p3b2b3_mixed_phi_still_needs_the_exact_new_case() {
    for mode in ["unguarded", "old_tag", "merge", "default"] {
        let f = plain(mode);
        let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
        assert!(
            a.nodes()
                .iter()
                .any(|n| n.members() == f.params.as_slice() && n.lineage_ready())
        );
        assert!(
            a.issues().iter().any(|i| i.role == OperandRole::ScalarRead
                && i.observed == CallResultTagState::Unrefined)
        );
    }
}

#[test]
fn p3b2b3_opposite_variant_is_not_authorized_by_a_left_case() {
    let f = plain("wrong");
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(a.issues().iter().any(|i| i.required == SumVariant::Right
        && i.observed == CallResultTagState::Refined(SumVariant::Left)));
}

#[test]
fn p3b2b3_mixed_loop_keeps_one_node_and_fresh_phi_binding() {
    let f = plain("loop");
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let node = a
        .nodes()
        .iter()
        .position(|n| n.members() == f.params.as_slice())
        .unwrap();
    assert!(a.nodes()[node].lineage_ready());
    assert_eq!(a.state_at(node, f.phi), Some(CallResultTagState::Unrefined));
    assert_eq!(
        a.state_at(node, f.work),
        Some(CallResultTagState::Refined(SumVariant::Left))
    );
    assert!(
        a.alternatives()
            .iter()
            .any(|e| e.destination == node && e.source == Some(node))
    );
    assert!(a.issues().is_empty());
}

#[test]
fn p3b2b3_spliced_edge_cannot_be_filled_from_independent_origins() {
    let f = plain("spliced");
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.alternatives()
            .iter()
            .any(|e| e.problem == Some(MixedAlternativeProblem::IncompleteTuple))
    );
    assert!(
        a.nodes()
            .iter()
            .filter(|n| n.members() == f.params.as_slice())
            .all(|n| !n.lineage_ready())
    );
    assert!(
        a.deferred_uses()
            .iter()
            .any(|u| u.reason == MixedDeferredReason::UnresolvedLineage)
    );
}

#[test]
fn p3b2b3_equal_sum_layouts_at_distinct_product_paths_stay_separate() {
    let f = build(
        Shape::Product(vec![
            sum(Shape::I64, Shape::Unit),
            sum(Shape::I64, Shape::Unit),
        ]),
        "cross_path",
    );
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.alternatives()
            .iter()
            .any(|e| e.problem == Some(MixedAlternativeProblem::ContextMismatch))
    );
    assert!(
        a.nodes()
            .iter()
            .filter(|n| n.members() == &f.params[0..2])
            .all(|n| !n.lineage_ready())
    );
}

#[test]
fn p3b2b3_same_view_phi_aliases_keep_the_conditional_read_requirement() {
    let mut f = plain("guarded");
    let rep = f.g.module.representations.builtins.machine_i64;
    let function = &mut f.g.module.functions[f.id];
    let mut b = LirFunctionBuilder::new(function);
    let read = b.function().blocks[f.work].instructions[0];
    let value = b.append_instruction(
        f.work,
        Instruction::BorrowProjection { value: f.params[1] },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    let alias = b.function_mut().blocks[f.work].instructions.pop().unwrap();
    b.function_mut().blocks[f.work]
        .instructions
        .insert(0, alias);
    b.function_mut().instructions[read].operation = Instruction::IAddWrapping {
        lhs: value,
        rhs: value,
    };
    b.finish().unwrap();
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(a.issues().is_empty());
}

#[test]
fn p3b2b3_actual_environment_lane_is_guarded_across_mixed_origins() {
    for mode in ["guarded", "unguarded"] {
        let f = build(sum(Shape::F, Shape::I64), mode);
        let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
        if mode == "guarded" {
            assert!(a.issues().is_empty());
        } else {
            assert!(
                a.issues()
                    .iter()
                    .any(|i| i.role == OperandRole::EnvironmentRead)
            );
        }
    }
}

#[test]
fn p3b2b3_owner_inputs_use_only_ordered_active_field_atoms() {
    let mut f = build(
        sum(Shape::Product(vec![Shape::F, Shape::F]), Shape::I64),
        "guarded",
    );
    let (_, atoms) = bind_call(&mut f, false);
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let leaf = a
        .nodes()
        .iter()
        .position(|n| n.members() == f.values.as_slice())
        .unwrap();
    let left = a
        .root_owner_inputs()
        .iter()
        .find(|o| o.node == leaf && o.variant == SumVariant::Left)
        .unwrap();
    assert!(!left.known_empty);
    assert_eq!(left.bundles.len(), 1);
    assert!(left.bundles[0].problems.is_empty());
    assert_eq!(
        left.bundles[0]
            .inputs
            .iter()
            .map(|i| i.atom.unwrap())
            .collect::<Vec<_>>(),
        atoms
    );
    assert!(
        left.bundles[0]
            .inputs
            .iter()
            .all(|i| i.member > 0 && i.token.is_some())
    );
    let right = a
        .root_owner_inputs()
        .iter()
        .find(|o| o.node == leaf && o.variant == SumVariant::Right)
        .unwrap();
    assert!(right.known_empty && right.managed_members.is_empty() && right.bundles.is_empty());
}

#[test]
fn p3b2b3_unknown_tag_keeps_variant_conditional_owner_edges() {
    let f = build(sum(Shape::F, Shape::F), "guarded");
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert_eq!(
        a.conditional_owner_alternatives().len(),
        2 * a.alternatives().len()
    );
    for edge in 0..a.alternatives().len() {
        let variants = a
            .conditional_owner_alternatives()
            .iter()
            .filter(|c| c.alternative == edge)
            .map(|c| c.variant)
            .collect::<Vec<_>>();
        assert_eq!(variants, vec![SumVariant::Left, SumVariant::Right]);
    }
}

#[test]
fn p3b2b3_bundle_summary_atom_never_replaces_missing_field_owners() {
    let mut f = build(sum(Shape::F, Shape::I64), "guarded");
    bind_call(&mut f, true);
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let leaf = a
        .nodes()
        .iter()
        .position(|n| n.members() == f.values.as_slice())
        .unwrap();
    let own = a
        .root_owner_inputs()
        .iter()
        .find(|o| o.node == leaf && o.variant == SumVariant::Left)
        .unwrap();
    assert!(
        own.bundles[0]
            .problems
            .contains(&OwnerInputProblem::MissingAtom)
    );
    assert!(own.bundles[0].inputs.iter().all(|i| i.atom.is_none()));
}

#[test]
fn p3b2b3_duplicate_bundle_bindings_are_all_retained() {
    let mut f = build(sum(Shape::F, Shape::I64), "guarded");
    let (_, first) = bind_call(&mut f, false);
    let (_, second) = bind_call(&mut f, false);
    assert_ne!(first, second);
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let leaf = a
        .nodes()
        .iter()
        .position(|n| n.members() == f.values.as_slice())
        .unwrap();
    let own = a
        .root_owner_inputs()
        .iter()
        .find(|o| o.node == leaf && o.variant == SumVariant::Left)
        .unwrap();
    assert_eq!(own.bundles.len(), 2);
    assert_eq!(own.bundles[0].inputs[0].atom, Some(first[0]));
    assert_eq!(own.bundles[1].inputs[0].atom, Some(second[0]));
}

#[test]
fn p3b2b3_repeated_atom_cannot_count_as_two_active_owners() {
    let mut f = build(
        sum(Shape::Product(vec![Shape::F, Shape::F]), Shape::I64),
        "guarded",
    );
    let (bundle, atoms) = bind_call(&mut f, false);
    let d = descriptor(&f.g.abi, SumGroupBoundary::Result);
    let second = d.layout.variant_regions[0].component_range.start
        + usize::from(d.layout.ownership.left.managed_components[1]);
    f.g.module.functions[f.id].ownership_provenance.bundles[bundle].field_atoms[second] =
        Some(atoms[0]).into();
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.root_owner_inputs()
            .iter()
            .flat_map(|o| &o.bundles)
            .any(|b| b.problems.contains(&OwnerInputProblem::RepeatedAtom))
    );
}

#[test]
fn p3b2b3_owner_token_source_and_representation_are_exact_metadata() {
    let mut f = build(sum(Shape::F, Shape::I64), "guarded");
    let (_, atoms) = bind_call(&mut f, false);
    let function = &mut f.g.module.functions[f.id];
    let OwnershipAtomOrigin::Owned { token, .. } =
        function.ownership_provenance.atoms[atoms[0]].origin
    else {
        unreachable!()
    };
    function.ownership_provenance.tokens[token].source = OwnershipAtomSource::Retain;
    function.ownership_provenance.atoms[atoms[0]].representation =
        Some(f.g.module.representations.builtins.machine_i64);
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.root_owner_inputs()
            .iter()
            .flat_map(|o| &o.bundles)
            .any(
                |b| b.problems.contains(&OwnerInputProblem::TokenSourceMismatch)
                    && b.problems.contains(&OwnerInputProblem::AtomRepresentation)
            )
    );
}

#[test]
fn p3b2b3_empty_trivial_alternatives_need_no_dummy_bundle_or_owner() {
    let f = plain("guarded");
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(!a.root_owner_inputs().is_empty());
    assert!(
        a.root_owner_inputs()
            .iter()
            .all(|o| o.known_empty && o.managed_members.is_empty() && o.bundles.is_empty())
    );
}

#[test]
fn p3b2b3_nested_materialized_sum_hold_remains_named() {
    let error = fixture(sum(sum(Shape::F, Shape::I64), Shape::Unit), false, false)
        .err()
        .unwrap();
    assert!(format!("{error:#}").contains("P1UnsupportedNestedMaterializedSum"));
}

#[test]
fn p3b2b3_constructor_ids_still_require_a_semantic_producer_binding() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let id = helper(&mut g, SumVariant::Left, &[0, 1, 2]);
    let a = analyze_mixed_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert_eq!(
        a.source().source().source().unexamined_constructors().len(),
        2
    );
    assert!(
        a.nodes()
            .iter()
            .all(|n| !matches!(n.location(), MixedSumLocation::Call { .. }))
    );
}

#[test]
fn p3b2b3_new_analysis_preserves_current_acceptance_and_provenance() {
    let f = plain("unguarded");
    OwnershipValidator::validate(&f.g.module).unwrap();
    let before = f.g.module.functions[f.id].ownership_provenance.clone();
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(!a.issues().is_empty());
    assert_eq!(f.g.module.functions[f.id].ownership_provenance, before);
    OwnershipValidator::validate(&f.g.module).unwrap();
}

#[test]
fn p3b2b3_changed_phi_alias_view_remains_explicitly_deferred() {
    let mut f = plain("guarded");
    let rep = f.g.module.representations.builtins.boolean;
    let function = &mut f.g.module.functions[f.id];
    let mut b = LirFunctionBuilder::new(function);
    let read = b.function().blocks[f.work].instructions[0];
    let alias = b.append_instruction(
        f.work,
        Instruction::BorrowProjection { value: f.params[1] },
        &[rep],
        &[LirType::Bool],
        SourceAnchor::default(),
    )[0];
    let inst = b.function_mut().blocks[f.work].instructions.pop().unwrap();
    b.function_mut().blocks[f.work].instructions.insert(0, inst);
    b.function_mut().instructions[read].operation = Instruction::IAddWrapping {
        lhs: alias,
        rhs: alias,
    };
    b.finish().unwrap();
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.deferred_uses()
            .iter()
            .any(|u| u.value == alias && u.reason == MixedDeferredReason::ChangedView)
    );
}

#[test]
fn p3b2b3_missing_bundle_and_consumed_value_never_become_empty_ownership() {
    let mut f = build(sum(Shape::F, Shape::I64), "guarded");
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let leaf = a
        .nodes()
        .iter()
        .position(|n| n.members() == f.values.as_slice())
        .unwrap();
    assert!(a.root_owner_inputs().iter().any(|o| o.node == leaf
        && o.variant == SumVariant::Left
        && !o.known_empty
        && o.bundles.is_empty()));
    drop(a);
    bind_call(&mut f, false);
    let d = descriptor(&f.g.abi, SumGroupBoundary::Result);
    let member = d.layout.variant_regions[0].component_range.start
        + usize::from(d.layout.ownership.left.managed_components[0]);
    f.g.module.functions[f.id].values[f.values[member]].ownership = ValueOwnership::Consumed;
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.root_owner_inputs()
            .iter()
            .flat_map(|o| &o.bundles)
            .any(|b| b.problems.contains(&OwnerInputProblem::ValueNotOwned))
    );
}

#[test]
fn p3b2b3_product_occurrence_guards_form_an_exact_path_conjunction() {
    let shape = Shape::Product(vec![
        sum(Shape::I64, Shape::Unit),
        sum(Shape::I64, Shape::Unit),
    ]);
    let mut f = build(shape, "guarded");
    let read = f.g.module.functions[f.id].blocks[f.work].instructions[0];
    f.g.module.functions[f.id].instructions[read].operation = Instruction::IAddWrapping {
        lhs: f.params[1],
        rhs: f.params[3],
    };
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.issues()
            .iter()
            .any(|i| i.value == f.params[3] && i.observed == CallResultTagState::Unrefined)
    );
    drop(a);
    let second =
        f.g.abi
            .sum_groups
            .iter()
            .find(|d| d.boundary == SumGroupBoundary::Result && d.tag_position == 2)
            .unwrap()
            .clone();
    let layout = layout_id(&f.g.module, &second);
    let function = &mut f.g.module.functions[f.id];
    let mut b = LirFunctionBuilder::new(function);
    let joint = b.create_block();
    let other = b.create_block();
    let invalid = b.create_block();
    b.function_mut().blocks[f.work].instructions.remove(0);
    b.function_mut().blocks[joint].instructions.push(read);
    b.function_mut().blocks[f.work]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Switch {
        discriminant: f.params[2],
        arms: vec![
            SwitchArm {
                value: u64::from(second.layout.tag.left),
                target: joint,
                args: smallvec![],
            },
            SwitchArm {
                value: u64::from(second.layout.tag.right),
                target: other,
                args: smallvec![],
            },
        ],
        default_target: invalid,
        default_args: smallvec![],
    };
    for block in [joint, other] {
        b.terminate(
            block,
            Terminator::Return {
                values: f.params.iter().copied().collect(),
            },
            SourceAnchor::default(),
        )
        .unwrap();
    }
    b.terminate(
        invalid,
        Terminator::AbortInvalidSumTag {
            layout,
            observed_tag: f.params[2],
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(a.issues().is_empty());
}

#[test]
fn p3b2b3_alias_composed_edge_keeps_its_owner_custody_unexamined() {
    let mut f = plain("guarded");
    let rep = f.g.module.representations.builtins.machine_i64;
    let function = &mut f.g.module.functions[f.id];
    let mut b = LirFunctionBuilder::new(function);
    let alias = b.append_instruction(
        f.entry,
        Instruction::BorrowProjection { value: f.values[1] },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    let Terminator::Switch { arms, .. } = &mut b.function_mut().blocks[f.entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    arms[0].args[1] = alias;
    b.finish().unwrap();
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.nodes()
            .iter()
            .any(|n| n.members() == f.params.as_slice() && n.lineage_ready())
    );
    assert!(
        a.conditional_owner_alternatives()
            .iter()
            .any(|c| c.status == OwnerAlternativeStatus::AliasCustodyUnexamined)
    );
    assert!(
        a.conditional_owner_alternatives()
            .iter()
            .any(|c| c.status == OwnerAlternativeStatus::CanonicalFrameUnexamined)
    );
}

#[test]
fn p3b2b3_unreachable_use_is_not_a_new_guard_failure() {
    let mut f = plain("guarded");
    let rep = f.g.module.representations.builtins.machine_i64;
    let function = &mut f.g.module.functions[f.id];
    let mut b = LirFunctionBuilder::new(function);
    let dead = b.create_block();
    b.append_instruction(
        dead,
        Instruction::IAddWrapping {
            lhs: f.params[1],
            rhs: f.params[1],
        },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    b.terminate(dead, Terminator::Unreachable, SourceAnchor::default())
        .unwrap();
    b.finish().unwrap();
    let a = analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let node = a
        .nodes()
        .iter()
        .position(|n| n.members() == f.params.as_slice())
        .unwrap();
    assert_eq!(
        a.state_at(node, dead),
        Some(CallResultTagState::Unreachable)
    );
    assert!(a.issues().is_empty());
}

#[test]
fn p3b2b3_trivial_nested_context_is_explicitly_deferred_after_outer_case() {
    // SOURCE: card0088 decision3/N1-N4: the classifier refuses before any P3 entry or positive result exists.
    let candidate = fixture(sum(sum(Shape::I64, Shape::I64), Shape::I64), false, false);
    assert!(
        candidate.is_err(),
        "no classified nested artifact may be handed to P3"
    );
    let error = candidate.err().unwrap();
    assert_eq!(
        error.to_string(),
        "invalid aggregate layout: sum field is missing, non-scalar, duplicated, or misaligned"
    );
}
