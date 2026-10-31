//! PROPOSED / NOT RUN: optional old-frame replay, never conditional custody.
use super::*;
use crate::lir::function::BlockOrigin;
use crate::lir::ownership_validator::{
    CanonicalCarrierFrameStatus as Status, CarrierPhysicalFrameCheck as Physical,
    SemanticCarrierFrameState, analyze_canonical_carrier_frames, analyze_semantic_carrier_edges,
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
fn recorded(f: &Built) {
    OwnershipValidator::validate(&f.g.module).unwrap();
    let a = analyze_canonical_carrier_frames(&f.g.module, f.id).unwrap();
    assert_eq!(
        a.status(),
        Status::ExistingFramesRecorded,
        "{:?}",
        a.failure()
    );
    assert!(a.failure().is_none());
    assert!(a.existing_report().is_some());
}

#[test]
fn p3b2b6_direct_frame_is_bound_to_original_edge_and_parent_paths() {
    let f = plain(false);
    recorded(&f);
    let a = analyze_canonical_carrier_frames(&f.g.module, f.id).unwrap();
    let row = a.frame_for_edge(0).unwrap();
    assert_eq!(row.carrier_edge(), 0);
    assert_eq!(
        row.original(),
        CfgEdgeId {
            source: f.entry,
            successor_ordinal: 0
        }
    );
    assert_eq!(row.physical_check(), Physical::Direct);
    assert!(!a.source().edges()[0].paths.is_empty());
    assert!(row.input_owned_order().is_empty() && row.output_owned_order().is_empty());
}

#[test]
fn p3b2b6_ordinary_trampoline_uses_existing_complete_physical_check() {
    // SOURCE: card0088 decision2/T1-T4: actual Retain/promotion and original-owner forwarding; no new compiler allowance.
    let mut f = plain(true);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut f.g, f.id, f.destination);
    recorded(&f);
    let a = analyze_canonical_carrier_frames(&f.g.module, f.id).unwrap();
    assert_eq!(a.frames().len(), 1);
    assert_eq!(
        a.frame_for_edge(0).unwrap().physical_check(),
        Physical::ExistingOrdinaryTrampolineCheck
    );
    assert_eq!(a.source().edges()[0].trampoline, f.via);
    assert_eq!(a.trampoline_cleanup_rows(), 2);
}

#[test]
fn p3b2b6_full_existing_report_is_byte_for_byte_structurally_preserved() {
    // SOURCE: card0088 decision2/T1-T4: actual Retain/promotion and original-owner forwarding; no new compiler allowance.
    let mut f = plain(true);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut f.g, f.id, f.destination);
    let before = OwnershipValidator::validate_with_report(&f.g.module).unwrap();
    let a = analyze_canonical_carrier_frames(&f.g.module, f.id).unwrap();
    assert_eq!(a.existing_report().unwrap(), before.function(f.id).unwrap());
    let after = OwnershipValidator::validate_with_report(&f.g.module).unwrap();
    assert_eq!(before.function(f.id), after.function(f.id));
    assert!(a.existing_report_row_counts().is_some());
}

#[test]
fn p3b2b6_recorded_existing_frames_do_not_mark_conditional_paths_examined() {
    let f = plain(true);
    let a = analyze_canonical_carrier_frames(&f.g.module, f.id).unwrap();
    assert!(
        a.frames()
            .iter()
            .all(|row| !row.conditional_ownership_examined())
    );
    assert!(
        a.source()
            .paths()
            .iter()
            .all(|p| p.frame_state == SemanticCarrierFrameState::Unexamined)
    );
}

#[test]
fn p3b2b6_parallel_ordinals_keep_separate_frame_rows_at_one_destination() {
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
    recorded(&f);
    let a = analyze_canonical_carrier_frames(&f.g.module, f.id).unwrap();
    assert_eq!(a.frames().len(), 3);
    assert_eq!(
        (0..3)
            .map(|i| a.frame_for_edge(i).unwrap().original().successor_ordinal)
            .collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
}

#[test]
fn p3b2b6_loop_replay_records_each_original_edge_once_without_iteration_owners() {
    let mut f = plain(false);
    f.g.module.functions[f.id].blocks[f.destination]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: f.destination,
        args: f.parameters.iter().copied().collect(),
    };
    recorded(&f);
    let a = analyze_canonical_carrier_frames(&f.g.module, f.id).unwrap();
    assert_eq!(a.frames().len(), 2);
    assert!(a.frames().iter().all(|r| r.output_owned_order().is_empty()));
}

#[test]
fn p3b2b6_dead_original_edge_has_no_frame_even_when_structurally_recorded() {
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
    let a = analyze_canonical_carrier_frames(&f.g.module, f.id).unwrap();
    assert_eq!(a.status(), Status::ExistingFramesRecorded);
    let index = a
        .source()
        .edges()
        .iter()
        .position(|e| e.original.source == dead)
        .unwrap();
    assert!(a.frame_for_edge(index).is_none());
    assert!(a.frames().iter().all(|r| r.original().source != dead));
}

#[test]
fn p3b2b6_existing_rejection_is_observation_and_keeps_complete_parent() {
    let mut f = plain(false);
    f.g.module.functions[f.id].blocks[f.destination]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Return {
        values: smallvec::smallvec![],
    };
    let prior = analyze_semantic_carrier_edges(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let error = OwnershipValidator::validate_with_report(&f.g.module).unwrap_err();
    assert!(matches!(error.downcast_ref::<crate::lir::ownership_validator::LirOwnershipContractError>(),
        Some(crate::lir::ownership_validator::LirOwnershipContractError::ReturnOwnershipArityInvariant { .. })));
    // Deliberately malformed return: component rejection retention only.
    let a = analyze_canonical_carrier_frames(&f.g.module, f.id).unwrap();
    assert_eq!(a.status(), Status::ExistingOwnershipRejected);
    assert!(
        a.failure()
            .unwrap()
            .starts_with("P3B2B6CanonicalCarrierFrames: existing ownership:")
    );
    assert!(
        a.failure()
            .unwrap()
            .contains(&error.root_cause().to_string())
    );
    assert!(a.frames().is_empty());
    assert!(a.existing_report().is_none());
    assert_eq!(a.source().edges().len(), prior.edges().len());
    assert_eq!(a.source().paths().len(), prior.paths().len());
}

#[test]
fn p3b2b6_guard_issues_survive_successful_old_frame_replay() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, _, _) = super::p3b2b_raw_parent_controls::renamed_result(&mut g, true);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_canonical_carrier_frames(&g.module, id).unwrap();
    assert_eq!(a.status(), Status::ExistingFramesRecorded);
    assert!(!a.source().source().source().issues().is_empty());
    assert!(
        a.frames()
            .iter()
            .all(|r| !r.conditional_ownership_examined())
    );
}

#[test]
fn p3b2b6_empty_payload_still_has_no_new_acquisition_cut_or_custody() {
    let f = build(sum(Shape::Unit, Shape::Unit), false);
    let atoms = f.g.module.functions[f.id].ownership_provenance.atoms.len();
    let a = analyze_canonical_carrier_frames(&f.g.module, f.id).unwrap();
    assert_eq!(a.status(), Status::ExistingFramesRecorded);
    assert!(a.frames().iter().all(|r| r.input_cleanup().is_empty()
        && r.output_cleanup().is_empty()
        && !r.conditional_ownership_examined()));
    assert_eq!(
        f.g.module.functions[f.id].ownership_provenance.atoms.len(),
        atoms
    );
}

#[test]
fn p3b2b6_physical_instruction_rows_are_kept_before_forward_renaming() {
    // SOURCE: card0088 decision2/T1-T4: scalar work/calls violate Retain-only bridges.
    // Preserve the exact old refusal; diagnostic metadata is not a positive frame/snapshot/receipt.
    let mut f = plain(true);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut f.g, f.id, f.destination);
    OwnershipValidator::validate(&f.g.module).unwrap();
    let via = f.via.unwrap();
    let rep = f.g.module.representations.builtins.machine_i64;
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    b.append_instruction(
        via,
        Instruction::IConst { value: 42 },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    let a = analyze_canonical_carrier_frames(&f.g.module, f.id).unwrap();
    super::p3b2b5_raw_parent_controls::assert_existing_refusal(&f.g, &a);
    assert_eq!(a.trampoline_cleanup_rows(), 0);
}

#[test]
fn p3b2b6_no_carrier_status_is_distinct_from_empty_successful_frame() {
    let mut g = group(Shape::I64);
    let (id, _, _) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    let a = analyze_canonical_carrier_frames(&g.module, id).unwrap();
    assert_eq!(a.status(), Status::NoCarrierObservation);
    assert!(
        a.frames().is_empty() && a.existing_report_row_counts().is_none() && a.failure().is_none()
    );
}

#[test]
fn p3b2b6_unknown_function_id_has_specific_error() {
    let g = group(sum(Shape::I64, Shape::I64));
    let error = analyze_canonical_carrier_frames(&g.module, LirFunctionId::from_u32(100000))
        .err()
        .unwrap();
    assert_eq!(
        error.to_string(),
        "P3B2B6CanonicalCarrierFrames: function is missing"
    );
}

#[test]
fn p3b2b6_out_of_range_edge_lookup_is_not_vacuous_frame_evidence() {
    let f = plain(false);
    let a = analyze_canonical_carrier_frames(&f.g.module, f.id).unwrap();
    assert!(a.frame_for_edge(a.source().edges().len()).is_none());
    assert!(a.frame_for_edge(usize::MAX).is_none());
}

#[test]
fn p3b2b6_trampoline_origin_errors_still_come_from_parent_provider() {
    let mut f = plain(true);
    f.g.module.functions[f.id].blocks[f.via.unwrap()].origin = BlockOrigin::OwnershipTrampoline {
        original_edge: CfgEdgeId {
            source: f.entry,
            successor_ordinal: 1,
        },
        destination: f.destination,
    };
    let error = analyze_canonical_carrier_frames(&f.g.module, f.id)
        .err()
        .unwrap();
    assert!(format!("{error:#}").contains("P3B2B5SemanticCarrierEdges: canonical edge provider:"));
    assert!(
        format!("{error:#}").contains("malformed ownership trampoline identity or input shape")
    );
}
