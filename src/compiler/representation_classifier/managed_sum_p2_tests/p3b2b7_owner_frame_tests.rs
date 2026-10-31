//! PROPOSED / NOT RUN: optional candidate/frame facts, never live Own.
use super::*;
use crate::lir::function::BlockOrigin;
use crate::lir::ownership_validator::{
    CallResultTagState, CanonicalCarrierFrameStatus as FrameStatus, OwnerFrameProblem,
    OwnerResidualRelation, OwnerSlotRelation, analyze_conditional_owner_frames,
};
use crate::lir::provenance::CfgEdgeId;

struct Built {
    g: Group,
    id: LirFunctionId,
    entry: BlockId,
    via: Option<BlockId>,
    destination: BlockId,
    input: Vec<ValueId>,
    parameters: Vec<ValueId>,
}
fn build(shape: Shape, through: bool) -> Built {
    let mut g = group(shape);
    if through {
        let (id, via, destination, input, _, parameters) =
            super::p3b2b5_raw_parent_controls::trampoline(&mut g);
        let entry = g.module.functions[id].entry_block.unwrap();
        Built {
            g,
            id,
            entry,
            via: Some(via),
            destination,
            input,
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
            parameters,
        }
    }
}
fn plain(through: bool) -> Built {
    build(sum(Shape::I64, Shape::I64), through)
}

#[test]
fn p3b2b7_direct_paths_keep_both_variant_rows_and_empty_owners_without_cut() {
    let f = plain(false);
    OwnershipValidator::validate(&f.g.module).unwrap();
    let a = analyze_conditional_owner_frames(&f.g.module, f.id).unwrap();
    assert!(!a.paths().is_empty());
    assert!(
        a.paths()
            .iter()
            .all(|p| p.missing_source_inputs.is_empty() && p.missing_destination_inputs.is_empty())
    );
    assert!(a.pairs().iter().any(|p| p.variant == SumVariant::Left));
    assert!(a.pairs().iter().any(|p| p.variant == SumVariant::Right));
    assert!(
        a.pairs()
            .iter()
            .all(|p| p.slots == OwnerSlotRelation::EmptyOwnersNoCut
                && p.residual == OwnerResidualRelation::Equal
                && !p.custody_examined())
    );
    assert!(
        a.candidates()
            .iter()
            .all(|c| c.known_empty && c.atoms.is_empty() && c.problems.is_empty())
    );
    let semantic = a.source().source();
    let mixed = semantic.source().source();
    for path in semantic.paths() {
        assert!(
            mixed
                .root_owner_inputs()
                .iter()
                .all(|root| root.node != path.destination_node)
        );
        assert!(
            a.owner_inputs()
                .iter()
                .any(|root| root.node == path.destination_node)
        );
    }
}
#[test]
fn p3b2b7_trampoline_keeps_intermediate_ownership_and_all_parent_paths_unexamined() {
    let f = plain(true);
    let a = analyze_conditional_owner_frames(&f.g.module, f.id).unwrap();
    assert!(!a.paths().is_empty());
    assert!(
        a.paths()
            .iter()
            .all(|p| p.intermediate_owner_frame_unexamined)
    );
    assert!(
        a.source().source().paths().iter().all(|p| p.frame_state
            == crate::lir::ownership_validator::SemanticCarrierFrameState::Unexamined)
    );
    assert!(
        a.source()
            .frames()
            .iter()
            .all(|f| !f.conditional_ownership_examined())
    );
}
#[test]
fn p3b2b7_old_report_and_source_ownership_labels_stay_exact() {
    // SOURCE: card0088 decision2/T1-T4: actual Retain/promotion and original-owner forwarding; no new compiler allowance.
    let mut f = plain(true);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut f.g, f.id, f.destination);
    let before = OwnershipValidator::validate_with_report(&f.g.module).unwrap();
    let labels = f.g.module.functions[f.id]
        .values
        .iter()
        .map(|(id, data)| (id, data.ownership, data.ownership_atom))
        .collect::<Vec<_>>();
    let a = analyze_conditional_owner_frames(&f.g.module, f.id).unwrap();
    assert_eq!(a.source().existing_report(), before.function(f.id));
    assert_eq!(
        labels,
        f.g.module.functions[f.id]
            .values
            .iter()
            .map(|(id, data)| (id, data.ownership, data.ownership_atom))
            .collect::<Vec<_>>()
    );
}
#[test]
fn p3b2b7_guard_issues_are_not_cleared_by_empty_candidate_or_frame_facts() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, _, _) = super::p3b2b_raw_parent_controls::renamed_result(&mut g, true);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_conditional_owner_frames(&g.module, id).unwrap();
    assert_eq!(a.source().status(), FrameStatus::ExistingFramesRecorded);
    assert!(!a.source().source().source().source().issues().is_empty());
    assert!(a.pairs().iter().all(|p| !p.custody_examined()));
}
#[test]
fn p3b2b7_mixed_metadata_keeps_old_rejection_and_frame_unavailability() {
    let f = build(sum(Shape::F, Shape::I64), false);
    assert!(OwnershipValidator::validate_with_report(&f.g.module).is_err());
    let prior =
        crate::lir::ownership_validator::analyze_canonical_carrier_frames(&f.g.module, f.id)
            .unwrap();
    assert_eq!(prior.status(), FrameStatus::ExistingOwnershipRejected);
    let a = analyze_conditional_owner_frames(&f.g.module, f.id).unwrap();
    assert_eq!(a.source().status(), FrameStatus::ExistingOwnershipRejected);
    assert_eq!(a.source().failure(), prior.failure());
    assert!(!a.candidates().is_empty());
    assert!(
        a.candidates()
            .iter()
            .all(|c| c.problems.contains(&OwnerFrameProblem::FrameUnavailable))
    );
    assert!(
        a.candidates()
            .iter()
            .any(|c| !c.known_empty && c.problems.contains(&OwnerFrameProblem::MissingBundle))
    );
    assert!(
        a.pairs()
            .iter()
            .all(|p| p.slots == OwnerSlotRelation::Unexamined && !p.custody_examined())
    );
}
#[test]
fn p3b2b7_duplicate_bundle_candidates_form_all_pairs_without_first_selection() {
    let mut f = build(sum(Shape::F, Shape::I64), false);
    let d = descriptor(&f.g.abi, SumGroupBoundary::Result);
    for (values, copies) in [(&f.input, 2), (&f.parameters, 3)] {
        for _ in 0..copies {
            f.g.module.functions[f.id]
                .ownership_provenance
                .record_bundle_with_field_atoms(
                    values.iter().copied().collect(),
                    d.layout.representation,
                    None,
                    values.iter().map(|_| None.into()).collect(),
                );
        }
    }
    // Deliberately incomplete owner metadata: candidate multiplicity only.
    let a = analyze_conditional_owner_frames(&f.g.module, f.id).unwrap();
    assert!(!a.paths().is_empty());
    assert!(a.paths().iter().any(|row| {
        row.pairs
            .iter()
            .filter(|index| a.pairs()[**index].variant == SumVariant::Left)
            .count()
            == 6
    }));
    assert!(a.candidates().iter().filter(|c| !c.known_empty).all(|c| {
        c.bundle.is_some()
            && c.problems
                .iter()
                .any(|p| matches!(p, OwnerFrameProblem::ParentMetadata { .. }))
    }));
    assert!(a.pairs().iter().all(|p| !p.custody_examined()));
}
#[test]
fn p3b2b7_loop_observations_do_not_allocate_iteration_owners() {
    let mut f = plain(false);
    f.g.module.functions[f.id].blocks[f.destination]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: f.destination,
        args: f.parameters.iter().copied().collect(),
    };
    let atoms = f.g.module.functions[f.id].ownership_provenance.atoms.len();
    let a = analyze_conditional_owner_frames(&f.g.module, f.id).unwrap();
    assert_eq!(a.source().status(), FrameStatus::ExistingFramesRecorded);
    assert_eq!(a.paths().len(), a.source().source().paths().len());
    assert_eq!(
        f.g.module.functions[f.id].ownership_provenance.atoms.len(),
        atoms
    );
    assert!(a.pairs().iter().all(|p| !p.custody_examined()));
}
#[test]
fn p3b2b7_parallel_ordinals_keep_their_own_paths_and_candidate_pairs() {
    let mut f = plain(false);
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
    let a = analyze_conditional_owner_frames(&f.g.module, f.id).unwrap();
    for ordinal in [0, 1, 2] {
        assert!(a.paths().iter().any(|p| {
            a.source().source().edges()[a.source().source().paths()[p.path].edge]
                .original
                .successor_ordinal
                == ordinal
                && !p.pairs.is_empty()
        }));
    }
    for row in a.paths() {
        assert!(
            row.pairs
                .iter()
                .all(|index| a.pairs()[*index].path == row.path)
        );
    }
}
#[test]
fn p3b2b7_source_case_and_fresh_forward_observations_stay_distinct() {
    let mut f = plain(true);
    let d = descriptor(&f.g.abi, SumGroupBoundary::Result);
    let mut targets = vec![f.via.unwrap()];
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    for ordinal in [1, 2] {
        let via = b.create_block();
        let values = f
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
                args: values.into_iter().collect(),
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
    let a = analyze_conditional_owner_frames(&f.g.module, f.id).unwrap();
    assert!(a.paths().iter().any(|p| p.source_observed
        == CallResultTagState::Refined(SumVariant::Left)
        && p.forward_observed == Some(CallResultTagState::Unrefined)));
    assert!(a.pairs().iter().any(|p| p.variant == SumVariant::Right));
}
#[test]
fn p3b2b7_nested_context_hold_survives_an_empty_new_pair_list() {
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
#[test]
fn p3b2b7_no_carrier_preserves_parent_status_without_candidate_or_cut() {
    let mut g = group(Shape::I64);
    let (id, _, _) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    let a = analyze_conditional_owner_frames(&g.module, id).unwrap();
    assert_eq!(a.source().status(), FrameStatus::NoCarrierObservation);
    assert!(a.paths().is_empty() && a.candidates().is_empty() && a.pairs().is_empty());
}
#[test]
fn p3b2b7_missing_function_preserves_the_specific_parent_error() {
    let g = group(sum(Shape::I64, Shape::I64));
    let error = analyze_conditional_owner_frames(&g.module, LirFunctionId::from_u32(100000))
        .err()
        .unwrap();
    assert_eq!(
        error.to_string(),
        "P3B2B6CanonicalCarrierFrames: function is missing"
    );
}
