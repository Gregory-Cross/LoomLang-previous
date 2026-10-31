//! PROPOSED / NOT RUN: original-edge/value-path observations, no frame proof.
use super::*;
use crate::lir::function::BlockOrigin;
use crate::lir::ownership_validator::{
    CallResultTagState, SemanticCarrierFrameState, SemanticCarrierGap, SemanticCarrierLegRole,
    analyze_semantic_carrier_edges, analyze_sum_carrier_guards,
};
use crate::lir::provenance::CfgEdgeId;

struct Built {
    g: Group,
    id: LirFunctionId,
    entry: BlockId,
    via: Option<BlockId>,
    destination: BlockId,
    input: Vec<ValueId>,
    middle: Vec<ValueId>,
    parameters: Vec<ValueId>,
}

fn build(shape: Shape, through: bool) -> Built {
    let mut g = group(shape);
    if through {
        let (id, via, destination, input, middle, parameters) =
            super::p3b2b5_raw_parent_controls::trampoline(&mut g);
        let entry = g.module.functions[id].entry_block.unwrap();
        Built {
            g,
            id,
            entry,
            via: Some(via),
            destination,
            input,
            middle,
            parameters,
        }
    } else {
        let (id, destination, parameters) =
            super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
        let entry = g.module.functions[id].entry_block.unwrap();
        let Terminator::Jump { args, .. } = &g.module.functions[id].blocks[entry]
            .terminator
            .as_ref()
            .unwrap()
            .operation
        else {
            unreachable!()
        };
        let input = args.to_vec();
        Built {
            g,
            id,
            entry,
            via: None,
            destination,
            input,
            middle: Vec::new(),
            parameters,
        }
    }
}
fn plain(through: bool) -> Built {
    build(sum(Shape::I64, Shape::I64), through)
}
fn accepted(f: &Built) {
    OwnershipValidator::validate(&f.g.module).unwrap();
}
fn carrier_error(f: &Built, fragment: &str) {
    assert!(analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).is_ok());
    let error = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id])
        .err()
        .unwrap();
    let text = format!("{error:#}");
    assert!(text.contains("P3B2B5SemanticCarrierEdges: canonical edge provider:"));
    assert!(text.contains(fragment));
}
fn parallel_direct(f: &mut Built) {
    let d = descriptor(&f.g.abi, SumGroupBoundary::Result);
    let args: smallvec::SmallVec<[ValueId; 4]> = f.input.iter().copied().collect();
    f.g.module.functions[f.id].blocks[f.entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Switch {
        discriminant: f.input[0],
        arms: vec![
            SwitchArm {
                value: u64::from(d.layout.tag.left),
                target: f.destination,
                args: args.clone(),
            },
            SwitchArm {
                value: u64::from(d.layout.tag.right),
                target: f.destination,
                args: args.clone(),
            },
        ],
        default_target: f.destination,
        default_args: args,
    };
}
fn parallel_trampolines(f: &mut Built) {
    let d = descriptor(&f.g.abi, SumGroupBoundary::Result);
    let mut targets = vec![f.via.unwrap()];
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    for ordinal in [1, 2] {
        let via = b.create_block();
        let params = f
            .g
            .abi
            .returns
            .iter()
            .map(|r| b.append_block_parameter(via, r.representation, r.ty, SourceAnchor::default()))
            .collect::<Vec<_>>();
        b.function_mut().blocks[via].origin = BlockOrigin::OwnershipTrampoline {
            original_edge: CfgEdgeId {
                source: f.entry,
                successor_ordinal: ordinal,
            },
            destination: f.destination,
        };
        b.terminate(
            via,
            Terminator::Jump {
                target: f.destination,
                args: params.into_iter().collect(),
            },
            SourceAnchor::default(),
        )
        .unwrap();
        targets.push(via);
    }
    b.function_mut().blocks[f.entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Switch {
        discriminant: f.input[0],
        arms: vec![
            SwitchArm {
                value: u64::from(d.layout.tag.left),
                target: targets[0],
                args: f.input.iter().copied().collect(),
            },
            SwitchArm {
                value: u64::from(d.layout.tag.right),
                target: targets[1],
                args: f.input.iter().copied().collect(),
            },
        ],
        default_target: targets[2],
        default_args: f.input.iter().copied().collect(),
    };
    b.finish().unwrap();
}

#[test]
fn p3b2b5_direct_edge_keeps_its_original_identity_and_complete_value_path() {
    let f = plain(false);
    accepted(&f);
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert_eq!(a.edges().len(), 1);
    let edge = &a.edges()[0];
    assert_eq!(
        edge.original,
        CfgEdgeId {
            source: f.entry,
            successor_ordinal: 0
        }
    );
    assert_eq!(edge.destination, f.destination);
    assert!(edge.trampoline.is_none());
    assert!(!edge.paths.is_empty());
    assert!(
        a.paths()
            .iter()
            .all(|p| p.via_node.is_none() && p.forward_check.is_none())
    );
}

#[test]
fn p3b2b5_trampoline_collapses_to_one_original_edge_with_two_physical_legs() {
    // SOURCE: card0088 decision2/T1-T4: actual Retain/promotion and original-owner forwarding; no new compiler allowance.
    let mut f = plain(true);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut f.g, f.id, f.destination);
    accepted(&f);
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert_eq!(a.edges().len(), 1);
    assert_eq!(a.physical_legs().len(), 2);
    let edge = &a.edges()[0];
    assert_eq!(edge.original.source, f.entry);
    assert_eq!(edge.trampoline, f.via);
    assert_eq!(edge.physical_target, f.via.unwrap());
    assert_eq!(edge.destination, f.destination);
    assert!(edge.forward_leg.is_some());
    assert!(!edge.paths.is_empty());
    assert!(a.paths().iter().all(|p| p.via_node.is_some()));
}

#[test]
fn p3b2b5_every_physical_leg_has_one_explicit_original_or_forwarding_role() {
    let f = plain(true);
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(a.unmapped_physical_legs().is_empty());
    assert_eq!(
        a.physical_legs()
            .iter()
            .filter(|l| l.role == Some(SemanticCarrierLegRole::Original))
            .count(),
        1
    );
    assert_eq!(
        a.physical_legs()
            .iter()
            .filter(|l| l.role == Some(SemanticCarrierLegRole::TrampolineForward))
            .count(),
        1
    );
    assert!(a.physical_legs().iter().all(|l| l.semantic_edge == Some(0)));
}

#[test]
fn p3b2b5_parallel_direct_successor_ordinals_are_never_deduplicated_by_target() {
    let mut f = plain(false);
    parallel_direct(&mut f);
    accepted(&f);
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert_eq!(
        a.edges()
            .iter()
            .map(|e| e.original.successor_ordinal)
            .collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
    assert!(
        a.edges()
            .iter()
            .all(|e| e.destination == f.destination && !e.paths.is_empty())
    );
}

#[test]
fn p3b2b5_parallel_original_edges_use_their_own_trampolines_and_paths() {
    // SOURCE: card0088 decision2/T1-T4: actual Retain/promotion and original-owner forwarding; no new compiler allowance.
    let mut f = plain(true);
    parallel_trampolines(&mut f);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut f.g, f.id, f.destination);
    accepted(&f);
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert_eq!(a.edges().len(), 3);
    assert_eq!(a.physical_legs().len(), 6);
    assert!(a.unmapped_physical_legs().is_empty());
    assert!(a.edges().iter().all(|e| !e.paths.is_empty()));
    assert_eq!(
        a.edges()
            .iter()
            .map(|e| e.trampoline.unwrap())
            .collect::<std::collections::HashSet<_>>()
            .len(),
        3
    );
}

#[test]
fn p3b2b5_original_and_forwarded_argument_arrays_remain_distinct_and_exact() {
    let f = plain(true);
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let edge = &a.edges()[0];
    assert_eq!(edge.source_arguments, f.input);
    assert_eq!(edge.destination_arguments, f.middle);
    assert_ne!(edge.source_arguments, edge.destination_arguments);
    assert_ne!(
        a.source().operations()[a.physical_legs()[edge.first_leg].operation].values(),
        f.middle.as_slice()
    );
}

#[test]
fn p3b2b5_forwarding_leg_does_not_replace_the_original_cfg_edge_name() {
    let f = plain(true);
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let edge = &a.edges()[0];
    let forward = &a.physical_legs()[edge.forward_leg.unwrap()];
    assert_eq!(forward.predecessor, f.via.unwrap());
    assert_eq!(edge.original.source, f.entry);
    assert_ne!(edge.original.source, forward.predecessor);
}

#[test]
fn p3b2b5_loop_routes_are_finite_original_edge_records_not_iteration_owners() {
    let mut f = plain(false);
    f.g.module.functions[f.id].blocks[f.destination]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: f.destination,
        args: f.parameters.iter().copied().collect(),
    };
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert_eq!(a.edges().len(), 2);
    assert!(a.edges().iter().any(|e| e.original.source == f.destination
        && e.destination == f.destination
        && !e.paths.is_empty()));
}

#[test]
fn p3b2b5_empty_variant_transport_never_manufactures_a_frame_cut_or_owner() {
    let f = build(sum(Shape::Unit, Shape::Unit), true);
    let count = f.g.module.functions[f.id].ownership_provenance.atoms.len();
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(!a.paths().is_empty());
    assert!(
        a.paths()
            .iter()
            .all(|p| p.frame_state == SemanticCarrierFrameState::Unexamined)
    );
    assert_eq!(
        count,
        f.g.module.functions[f.id].ownership_provenance.atoms.len()
    );
}

#[test]
fn p3b2b5_normal_ownership_report_and_source_labels_stay_unchanged() {
    // SOURCE: card0088 decision2/T1-T4: actual Retain/promotion and original-owner forwarding; no new compiler allowance.
    let mut f = plain(true);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut f.g, f.id, f.destination);
    let before = OwnershipValidator::validate(&f.g.module).unwrap();
    let labels = f.g.module.functions[f.id]
        .values
        .iter()
        .map(|(id, v)| (id, v.ownership))
        .collect::<Vec<_>>();
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.paths()
            .iter()
            .all(|p| p.frame_state == SemanticCarrierFrameState::Unexamined)
    );
    drop(a);
    let after = OwnershipValidator::validate(&f.g.module).unwrap();
    assert_eq!(format!("{before:?}"), format!("{after:?}"));
    assert_eq!(
        labels,
        f.g.module.functions[f.id]
            .values
            .iter()
            .map(|(id, v)| (id, v.ownership))
            .collect::<Vec<_>>()
    );
}

#[test]
fn p3b2b5_product_occurrence_contexts_keep_separate_value_paths() {
    let f = build(
        Shape::Product(vec![
            sum(Shape::I64, Shape::Unit),
            sum(Shape::I64, Shape::Unit),
        ]),
        true,
    );
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.paths()
            .iter()
            .any(|p| p.source_operands == (0..2) && p.destination_operands == (0..2))
    );
    assert!(
        a.paths()
            .iter()
            .any(|p| p.source_operands == (2..4) && p.destination_operands == (2..4))
    );
    assert!(
        a.paths()
            .iter()
            .all(|p| p.source_operands == p.destination_operands)
    );
}

#[test]
fn p3b2b5_whole_value_windows_can_move_without_sorting_an_ownership_frame() {
    let mut f = build(
        Shape::Product(vec![
            sum(Shape::I64, Shape::Unit),
            sum(Shape::I64, Shape::Unit),
        ]),
        true,
    );
    let via = f.via.unwrap();
    let values = vec![f.middle[2], f.middle[3], f.middle[0], f.middle[1]];
    f.g.module.functions[f.id].blocks[via]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: f.destination,
        args: values.into_iter().collect(),
    };
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.paths()
            .iter()
            .any(|p| p.source_operands == (0..2) && p.destination_operands == (2..4))
    );
    assert!(
        a.paths()
            .iter()
            .all(|p| p.frame_state == SemanticCarrierFrameState::Unexamined)
    );
}

#[test]
fn p3b2b5_spliced_forwarding_tuple_keeps_coverage_gaps_and_parent_issues() {
    let mut f = plain(true);
    let via = f.via.unwrap();
    let mut values = f.middle.clone();
    values.swap(1, 2);
    f.g.module.functions[f.id].blocks[via]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: f.destination,
        args: values.into_iter().collect(),
    };
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(a.paths().is_empty());
    assert!(!a.edges()[0].gaps.is_empty());
    assert!(!a.source().issues().is_empty());
}

fn alias_forward(f: &mut Built, changed: bool, roundtrip: bool) {
    let via = f.via.unwrap();
    let representation = f.g.abi.returns[1].representation;
    let other = f.g.module.representations.builtins.sum_tag;
    assert_ne!(other, representation);
    assert_eq!(
        f.g.module.representations.entries[other]
            .components
            .as_slice(),
        &[LirType::I8]
    );
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    let first = b.append_instruction(
        via,
        Instruction::BorrowProjection { value: f.middle[1] },
        &[if changed { other } else { representation }],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    let last = if roundtrip {
        b.append_instruction(
            via,
            Instruction::BorrowProjection { value: first },
            &[representation],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0]
    } else {
        first
    };
    let mut values = f.middle.clone();
    values[1] = last;
    // SOURCE: preserve the provider's exact edge arg/parameter physical view.
    // The changed-view conversion itself remains explicitly unproved.
    if changed && !roundtrip {
        let destination_value = b.function().blocks[f.destination].params[1];
        b.function_mut().values[destination_value].representation = other;
    }
    b.function_mut().blocks[via]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: f.destination,
        args: values.into_iter().collect(),
    };
    b.finish().unwrap();
}

#[test]
fn p3b2b5_same_view_value_path_keeps_parent_alias_guard_and_custody_holds() {
    let mut f = plain(true);
    alias_forward(&mut f, false, false);
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(!a.paths().is_empty());
    assert!(!a.source().source().issues().is_empty());
    assert!(
        a.source()
            .source()
            .conditional_owner_alternatives()
            .iter()
            .any(|c| c.status
                == crate::lir::ownership_validator::OwnerAlternativeStatus::AliasCustodyUnexamined)
    );
}

#[test]
fn p3b2b5_changed_view_cannot_be_promoted_by_trampoline_correlation() {
    let mut f = plain(true);
    alias_forward(&mut f, true, false);
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(a.paths().is_empty());
    assert!(
        a.edges()[0]
            .gaps
            .iter()
            .any(|g| matches!(g, SemanticCarrierGap::ForwardPending { .. }))
    );
}

#[test]
fn p3b2b5_equal_endpoint_round_trip_still_has_unclosed_conversion_evidence() {
    let mut f = plain(true);
    alias_forward(&mut f, true, true);
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(a.paths().is_empty());
    assert!(
        a.source()
            .views()
            .iter()
            .filter(|v| v.status
                == crate::lir::ownership_validator::CarrierViewStatus::ConversionProofMissing)
            .count()
            >= 2
    );
}

#[test]
fn p3b2b5_forged_original_edge_identity_refuses_at_the_existing_provider() {
    let mut f = plain(true);
    let via = f.via.unwrap();
    f.g.module.functions[f.id].blocks[via].origin = BlockOrigin::OwnershipTrampoline {
        original_edge: CfgEdgeId {
            source: f.entry,
            successor_ordinal: 1,
        },
        destination: f.destination,
    };
    carrier_error(&f, "malformed ownership trampoline identity or input shape");
}

#[test]
fn p3b2b5_shared_trampoline_cannot_stand_for_two_original_predecessors() {
    let mut f = plain(true);
    let via = f.via.unwrap();
    let d = descriptor(&f.g.abi, SumGroupBoundary::Result);
    f.g.module.functions[f.id].blocks[f.entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Switch {
        discriminant: f.input[0],
        arms: vec![SwitchArm {
            value: u64::from(d.layout.tag.left),
            target: via,
            args: f.input.iter().copied().collect(),
        }],
        default_target: via,
        default_args: f.input.iter().copied().collect(),
    };
    carrier_error(&f, "malformed ownership trampoline identity or input shape");
}

#[test]
fn p3b2b5_declared_destination_must_equal_the_actual_forwarding_target() {
    let mut f = plain(true);
    let via = f.via.unwrap();
    f.g.module.functions[f.id].blocks[via].origin = BlockOrigin::OwnershipTrampoline {
        original_edge: CfgEdgeId {
            source: f.entry,
            successor_ordinal: 0,
        },
        destination: f.entry,
    };
    carrier_error(
        &f,
        "ownership trampoline destination or output shape differs",
    );
}

#[test]
fn p3b2b5_multiple_forwarding_successors_are_not_one_semantic_leg() {
    let mut f = plain(true);
    let via = f.via.unwrap();
    f.g.module.functions[f.id].blocks[via]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Branch {
        condition: f.middle[0],
        then_target: f.destination,
        then_args: f.middle.iter().copied().collect(),
        else_target: f.destination,
        else_args: f.middle.iter().copied().collect(),
    };
    carrier_error(&f, "ownership trampoline is not single-successor");
}

#[test]
fn p3b2b5_orphan_trampoline_is_not_silently_removed_from_the_inventory() {
    let mut f = plain(false);
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    let orphan = b.create_block();
    b.function_mut().blocks[orphan].origin = BlockOrigin::OwnershipTrampoline {
        original_edge: CfgEdgeId {
            source: f.entry,
            successor_ordinal: 0,
        },
        destination: f.destination,
    };
    b.terminate(
        orphan,
        Terminator::Jump {
            target: f.destination,
            args: f.input.iter().copied().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    carrier_error(&f, "is not the physical target of its semantic edge");
}

#[test]
fn p3b2b5_no_tracked_group_fast_path_preserves_the_complete_parent() {
    let mut g = group(Shape::I64);
    let (id, _, _) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    let a = analyze_semantic_carrier_edges(&g.module, &g.module.functions[id]).unwrap();
    assert!(a.source().source().nodes().is_empty());
    assert!(a.edges().is_empty());
    assert!(a.paths().is_empty());
}

#[test]
fn p3b2b5_original_case_observation_is_not_reused_as_a_fresh_trampoline_tag_fact() {
    let mut f = plain(true);
    parallel_trampolines(&mut f);
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let edge = &a.edges()[0];
    let path = &a.paths()[edge.paths[0]];
    assert_eq!(
        a.source().checks()[path.first_check].observed,
        CallResultTagState::Refined(SumVariant::Left)
    );
    assert_eq!(
        a.source().checks()[path.forward_check.unwrap()].observed,
        CallResultTagState::Unrefined
    );
}

#[test]
fn p3b2b5_dead_physical_edges_keep_structural_identity_without_inventing_paths() {
    let mut f = plain(false);
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    let dead = b.create_block();
    b.terminate(
        dead,
        Terminator::Jump {
            target: f.destination,
            args: f.input.iter().copied().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    let a = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.edges()
            .iter()
            .any(|e| e.original.source == dead && e.paths.is_empty() && !e.gaps.is_empty())
    );
}

#[test]
fn p3b2b5_nested_context_and_constructor_origin_gaps_are_not_closed_here() {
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
