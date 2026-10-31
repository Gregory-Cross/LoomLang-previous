//! PROPOSED / NOT RUN: initial all-empty markers only; no runtime custody.
use super::*;
use crate::lir::ownership_validator::{
    SourceBirthSite, analyze_initial_empty_markers, analyze_source_owner_partitions,
};
use crate::lir::provenance::CfgEdgeId;
fn direct(shape: Shape) -> (Group, LirFunctionId, BlockId, Vec<ValueId>) {
    let mut g = group(shape);
    let (id, destination, values) = super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
    (g, id, destination, values)
}
#[test]
fn p3b2b10_initial_call_empty_markers_bind_real_birth_tags_and_original_edge() {
    let (g, id, _, _) = direct(sum(Shape::I64, Shape::I64));
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_initial_empty_markers(&g.module, id).unwrap();
    assert_eq!(a.markers().len(), 2);
    for marker in a.markers() {
        let birth = &a.source().source().births()[marker.birth()];
        assert!(matches!(birth.site(), Some(SourceBirthSite::Call { .. })));
        assert_eq!(birth.key(), Some(marker.key()));
        assert_eq!(birth.tag(), Some(marker.source_tag()));
        assert_eq!(
            marker.original(),
            CfgEdgeId {
                source: g.module.functions[id].entry_block.unwrap(),
                successor_ordinal: 0
            }
        );
        assert_ne!(marker.source_tag(), marker.destination_tag());
        assert!(marker.intermediate_tag().is_none());
        assert_eq!(a.cuts()[marker.cut()].position(), Some(0));
        assert!(!marker.runtime_custody_examined());
    }
}
#[test]
fn p3b2b10_trampoline_empty_marker_checks_both_fresh_tag_versions() {
    // SOURCE: card0088/T1-T4: a real bridge has a Retain and changes the residual;
    // no strict empty-instruction marker may be issued. Fresh SSA tags still differ.
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, via, destination, input, middle, parameters) =
        super::p3b2b5_raw_parent_controls::trampoline(&mut g);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut g, id, destination);
    // Put the independent projection before the source call so the call remains
    // the initial publication cut; this exposes the strict physical-bridge hold.
    let entry = g.module.functions[id].entry_block.unwrap();
    let projection = g.module.functions[id].blocks[entry]
        .instructions
        .pop()
        .unwrap();
    assert!(matches!(
        g.module.functions[id].instructions[projection].operation,
        Instruction::BorrowProjection { .. }
    ));
    g.module.functions[id].blocks[entry]
        .instructions
        .insert(0, projection);
    OwnershipValidator::validate(&g.module).unwrap();
    assert_ne!(input[0], middle[0]);
    assert_ne!(middle[0], parameters[0]);
    assert_ne!(input[0], parameters[0]);
    assert_eq!(g.module.functions[id].blocks[via].instructions.len(), 1);
    let a = analyze_initial_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert!(!a.attempts().is_empty());
    assert!(a.attempts().iter().all(|p| p.marker().is_none()));
    assert!(a.attempts().iter().any(|p| {
        p.problems()
            .iter()
            .any(|s| s.contains("trampoline needs an unchanged strict empty-instruction cut"))
    }));
}
#[test]
fn p3b2b10_parallel_original_ordinals_each_get_their_own_verified_marker() {
    let (mut g, id, destination, _) = direct(sum(Shape::I64, Shape::I64));
    let entry = g.module.functions[id].entry_block.unwrap();
    let Terminator::Jump { args, .. } = &g.module.functions[id].blocks[entry]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    let args = args.clone();
    let tag = descriptor(&g.abi, SumGroupBoundary::Result).layout.tag;
    g.module.functions[id].blocks[entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Switch {
        discriminant: args[0],
        arms: vec![
            SwitchArm {
                value: u64::from(tag.left),
                target: destination,
                args: args.clone(),
            },
            SwitchArm {
                value: u64::from(tag.right),
                target: destination,
                args: args.clone(),
            },
        ],
        default_target: destination,
        default_args: args,
    };
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_initial_empty_markers(&g.module, id).unwrap();
    assert_eq!(a.markers().len(), 6);
    for ordinal in 0..3 {
        assert_eq!(
            a.markers()
                .iter()
                .filter(|m| m.original().successor_ordinal == ordinal)
                .count(),
            2
        );
    }
}
#[test]
fn p3b2b10_entry_binding_can_issue_initial_marker_without_any_instruction() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let id = pass_through(&mut g);
    let entry = g.module.functions[id].entry_block.unwrap();
    let input = g.module.functions[id].blocks[entry].params.clone();
    let mut b = LirFunctionBuilder::new(&mut g.module.functions[id]);
    let destination = b.create_block();
    let values = g
        .abi
        .returns
        .iter()
        .map(|r| {
            b.append_block_parameter(destination, r.representation, r.ty, SourceAnchor::default())
        })
        .collect::<Vec<_>>();
    b.function_mut().blocks[entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: destination,
        args: input.into_iter().collect(),
    };
    b.terminate(
        destination,
        Terminator::Return {
            values: values.into_iter().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_initial_empty_markers(&g.module, id).unwrap();
    assert_eq!(a.markers().len(), 2);
    assert!(a.markers().iter().all(|m| a.source().source().births()[m.birth()].site() == Some(SourceBirthSite::Entry)));
}
#[test]
fn p3b2b10_instruction_after_birth_blocks_marker_even_with_unchanged_empty_frames() {
    let (mut g, id, _, _) = direct(sum(Shape::I64, Shape::I64));
    let entry = g.module.functions[id].entry_block.unwrap();
    let rep = g.module.representations.builtins.machine_i64;
    let mut b = LirFunctionBuilder::new(&mut g.module.functions[id]);
    b.append_instruction(
        entry,
        Instruction::IConst { value: 9 },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_initial_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.cuts().iter().any(|c| {
        c.problems()
            .iter()
            .any(|p| p.contains("not the final instruction"))
    }));
}
#[test]
fn p3b2b10_trampoline_instruction_needs_marker_movement_proof_despite_unchanged_frame() {
    // SOURCE: card0088 decision2/T1-T4: scalar work/calls violate Retain-only bridges.
    // Preserve the exact old refusal; diagnostic metadata is not a positive frame/snapshot/receipt.
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, via, destination, _, _, _) = super::p3b2b5_raw_parent_controls::trampoline(&mut g);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut g, id, destination);
    OwnershipValidator::validate(&g.module).unwrap();
    let rep = g.module.representations.builtins.machine_i64;
    let mut b = LirFunctionBuilder::new(&mut g.module.functions[id]);
    b.append_instruction(
        via,
        Instruction::IConst { value: 7 },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    let a = analyze_initial_empty_markers(&g.module, id).unwrap();
    super::p3b2b5_raw_parent_controls::assert_existing_refusal(
        &g,
        a.source().source().source().source(),
    );
    assert!(a.markers().is_empty());
    assert!(!a.attempts().is_empty());
    assert!(a.attempts().iter().all(|p| p.marker().is_none()));
}
#[test]
fn p3b2b10_destination_backedge_cannot_reuse_initial_marker_as_loop_version() {
    let (mut g, id, destination, values) = direct(sum(Shape::I64, Shape::I64));
    g.module.functions[id].blocks[destination]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: destination,
        args: values.into_iter().collect(),
    };
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_initial_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.attempts().iter().any(|c| {
        c.problems()
            .iter()
            .any(|p| p.contains("later incoming edge"))
    }));
    assert!(!a.loop_transport_examined());
}
#[test]
fn p3b2b10_mixed_managed_metadata_does_not_gain_an_empty_marker() {
    let (g, id, _, _) = direct(sum(Shape::F, Shape::I64));
    let a = analyze_initial_empty_markers(&g.module, id).unwrap();
    assert!(!a.cuts().is_empty());
    assert!(a.markers().is_empty());
    assert!(a.cuts().iter().all(|c| c.position().is_none()));
}
#[test]
fn p3b2b10_product_group_markers_retain_distinct_full_source_births() {
    let (g, id, _, _) = direct(Shape::Product(vec![
        sum(Shape::I64, Shape::Unit),
        sum(Shape::I64, Shape::Unit),
    ]));
    let a = analyze_initial_empty_markers(&g.module, id).unwrap();
    assert_eq!(a.markers().len(), 4);
    assert_eq!(a.cuts().len(), a.source().source().births().len());
    let mut origins = a.markers().iter().map(|m| m.birth()).collect::<Vec<_>>();
    origins.sort_unstable();
    origins.dedup();
    assert_eq!(origins.len(), 2);
}
#[test]
fn p3b2b10_source_cut_without_outgoing_path_is_no_transport_marker() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, _, _) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    let a = analyze_initial_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty() && a.attempts().is_empty());
    assert!(a.cuts().iter().any(|c| c.position().is_some()));
}
#[test]
fn p3b2b10_parent_marker_required_states_remain_unchanged_after_issuance() {
    let (g, id, _, _) = direct(sum(Shape::I64, Shape::I64));
    let a = analyze_initial_empty_markers(&g.module, id).unwrap();
    assert!(!a.markers().is_empty());
    assert!(a.source().candidates().iter().all(|c| c.state()
        == crate::lir::ownership_validator::SourcePartitionCandidateState::EmptyMarkerRequired));
    assert!(!a.conditional_custody_examined() && !a.loop_transport_examined());
}
#[test]
fn p3b2b10_full_legacy_report_is_preserved_and_normal_validation_stays_unchanged() {
    let (g, id, _, _) = direct(sum(Shape::I64, Shape::I64));
    let before = OwnershipValidator::validate_with_report(&g.module).unwrap();
    let a = analyze_initial_empty_markers(&g.module, id).unwrap();
    assert_eq!(
        a.source().source().source().source().existing_report(),
        before.function(id)
    );
    let after = OwnershipValidator::validate_with_report(&g.module).unwrap();
    assert_eq!(before.function(id), after.function(id));
}
#[test]
fn p3b2b10_unknown_function_preserves_exact_parent_failure() {
    let g = group(sum(Shape::I64, Shape::I64));
    let id = LirFunctionId::from_u32(100000);
    let old = analyze_source_owner_partitions(&g.module, id)
        .err()
        .unwrap();
    let new = analyze_initial_empty_markers(&g.module, id).err().unwrap();
    assert_eq!(format!("{old:#}"), format!("{new:#}"));
    assert_eq!(
        new.to_string(),
        "P3B2B6CanonicalCarrierFrames: function is missing"
    );
}
#[test]
fn p3b2b10_nongroup_function_has_no_marker_or_cut_certificate() {
    let mut g = group(Shape::I64);
    let (id, _, _) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    let a = analyze_initial_empty_markers(&g.module, id).unwrap();
    assert!(a.cuts().is_empty() && a.markers().is_empty() && a.attempts().is_empty());
    assert!(!a.conditional_custody_examined());
}
