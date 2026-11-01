//! PROPOSED / NOT RUN: full API on trivial groups; no runtime custody.
use super::*;
use crate::lir::ownership_validator::{
    StationaryMarkerReference, StationaryMarkerStepKind, analyze_initial_empty_markers,
    analyze_stationary_empty_markers,
};
use crate::lir::types::{AbiResult, ResultOwnership};
fn direct() -> (Group, LirFunctionId, BlockId, Vec<ValueId>) {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, destination, values) = super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
    (g, id, destination, values)
}
fn constant(g: &mut Group, id: LirFunctionId, block: BlockId) -> ValueId {
    let rep = g.module.representations.builtins.machine_i64;
    let mut b = LirFunctionBuilder::new(&mut g.module.functions[id]);
    let value = b.append_instruction(
        block,
        Instruction::IConst { value: 42 },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    b.finish().unwrap();
    value
}
fn call(g: &mut Group, id: LirFunctionId, block: BlockId) {
    let rep = g.module.representations.builtins.machine_i64;
    let abi = AbiSignature {
        params: smallvec::smallvec![],
        returns: smallvec::smallvec![AbiResult {
            ty: LirType::I64,
            representation: rep,
            ownership: ResultOwnership::Trivial
        }],
        sum_groups: Vec::new(),
        custody_profile: None,
    };
    let mut target =
        LirFunction::new_runtime_shim("stationary.nongroup".into(), abi, SourceAnchor::default());
    let mut b = LirFunctionBuilder::new(&mut target);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    let value = b.append_instruction(
        entry,
        Instruction::IConst { value: 11 },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    b.terminate(
        entry,
        Terminator::Return {
            values: smallvec::smallvec![value],
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    let target = g.module.functions.push(target);
    let mut b = LirFunctionBuilder::new(&mut g.module.functions[id]);
    b.append_instruction(
        block,
        Instruction::CallStatic {
            function: target,
            args: smallvec::smallvec![],
        },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
}
#[test]
fn p3b2b11_unchanged_parent_receipts_are_referenced_without_second_issuance() {
    let (g, id, _, _) = direct();
    let a = analyze_stationary_empty_markers(&g.module, id).unwrap();
    assert_eq!(a.source().markers().len(), 2);
    assert!(a.markers().is_empty());
    assert_eq!(
        a.attempts()
            .iter()
            .filter(|r| matches!(r.receipt(), Some(StationaryMarkerReference::Parent(_))))
            .count(),
        2
    );
}
#[test]
fn p3b2b11_source_constant_keeps_checked_cut_stationary() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    constant(&mut g, id, entry);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_stationary_empty_markers(&g.module, id).unwrap();
    assert!(a.source().markers().is_empty());
    assert_eq!(a.markers().len(), 2);
    for marker in a.markers() {
        let proof = &a.births()[marker.birth()];
        assert_eq!(proof.trace().unwrap().steps().len(), 1);
        assert_eq!(
            proof.trace().unwrap().steps()[0].kind(),
            StationaryMarkerStepKind::Constant
        );
    }
}
#[test]
fn p3b2b11_zeroarg_nongroup_call_is_checked_at_real_source_suffix() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    call(&mut g, id, entry);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_stationary_empty_markers(&g.module, id).unwrap();
    assert_eq!(a.markers().len(), 2);
    assert!(
        a.markers()
            .iter()
            .all(|m| a.births()[m.birth()].trace().unwrap().steps()[0].kind()
                == StationaryMarkerStepKind::ZeroArgumentStaticCall)
    );
}
#[test]
fn p3b2b11_trampoline_constant_has_full_physical_trace() {
    // SOURCE: card0088 decision2/T1-T4: scalar work/calls violate Retain-only bridges.
    // Preserve the exact old refusal; diagnostic metadata is not a positive frame/snapshot/receipt.
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, via, destination, _, _, _) = super::p3b2b5_raw_parent_controls::trampoline(&mut g);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut g, id, destination);
    OwnershipValidator::validate(&g.module).unwrap();
    constant(&mut g, id, via);
    let a = analyze_stationary_empty_markers(&g.module, id).unwrap();
    super::p3b2b5_raw_parent_controls::assert_existing_refusal(
        &g,
        a.source().source().source().source().source(),
    );
    assert!(a.markers().is_empty());
    assert!(!a.attempts().is_empty());
    assert!(a.attempts().iter().all(|p| p.receipt().is_none()));
}
#[test]
fn p3b2b11_trampoline_zeroarg_nongroup_call_preserves_complete_output() {
    // SOURCE: card0088 decision2/T1-T4: scalar work/calls violate Retain-only bridges.
    // Preserve the exact old refusal; diagnostic metadata is not a positive frame/snapshot/receipt.
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, via, destination, _, _, _) = super::p3b2b5_raw_parent_controls::trampoline(&mut g);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut g, id, destination);
    OwnershipValidator::validate(&g.module).unwrap();
    call(&mut g, id, via);
    let a = analyze_stationary_empty_markers(&g.module, id).unwrap();
    super::p3b2b5_raw_parent_controls::assert_existing_refusal(
        &g,
        a.source().source().source().source().source(),
    );
    assert!(a.markers().is_empty());
    assert!(!a.attempts().is_empty());
    assert!(a.attempts().iter().all(|p| p.receipt().is_none()));
}
#[test]
fn p3b2b11_parallel_ordinals_all_require_the_instruction_bearing_bridge() {
    // SOURCE: card0088 decision2/T1-T4: scalar work/calls violate Retain-only bridges.
    // Preserve the exact old refusal; diagnostic metadata is not a positive frame/snapshot/receipt.
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, via, destination, input, _, _) = super::p3b2b5_raw_parent_controls::trampoline(&mut g);
    let entry = g.module.functions[id].entry_block.unwrap();
    let args: smallvec::SmallVec<[ValueId; 4]> = input.iter().copied().collect();
    let tag = descriptor(&g.abi, SumGroupBoundary::Result).layout.tag;
    g.module.functions[id].blocks[entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Switch {
        discriminant: input[0],
        arms: vec![
            SwitchArm {
                value: u64::from(tag.left),
                target: via,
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
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut g, id, destination);
    OwnershipValidator::validate(&g.module).unwrap();
    constant(&mut g, id, via);
    let a = analyze_stationary_empty_markers(&g.module, id).unwrap();
    super::p3b2b5_raw_parent_controls::assert_existing_refusal(
        &g,
        a.source().source().source().source().source(),
    );
    assert!(a.markers().is_empty());
    assert!(!a.attempts().is_empty());
    assert!(a.attempts().iter().all(|p| p.receipt().is_none()));
}
#[test]
fn p3b2b11_source_entry_constant_does_not_require_invented_new_birth() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let id = pass_through(&mut g);
    let entry = g.module.functions[id].entry_block.unwrap();
    let input = g.module.functions[id].blocks[entry].params.clone();
    constant(&mut g, id, entry);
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
    let a = analyze_stationary_empty_markers(&g.module, id).unwrap();
    assert_eq!(a.markers().len(), 2);
    assert!(a.source().markers().is_empty());
}
#[test]
fn p3b2b11_group_arguments_stay_blocked_even_when_ordinary_frames_are_empty() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    let original = g.module.functions[id].blocks[entry].instructions[0];
    let Instruction::CallStatic {
        function: target, ..
    } = g.module.functions[id].instructions[original].operation
    else {
        unreachable!()
    };
    let args = g.module.functions[id].instructions[original]
        .results
        .iter()
        .copied()
        .collect();
    let reps = g
        .abi
        .returns
        .iter()
        .map(|r| r.representation)
        .collect::<Vec<_>>();
    let types = g.abi.returns.iter().map(|r| r.ty).collect::<Vec<_>>();
    let mut b = LirFunctionBuilder::new(&mut g.module.functions[id]);
    b.append_instruction(
        entry,
        Instruction::CallStatic {
            function: target,
            args,
        },
        &reps,
        &types,
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_stationary_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.births().iter().any(|p| {
        p.problems()
            .iter()
            .any(|s| s.contains("group-use/transfer proof"))
    }));
}
#[test]
fn p3b2b11_partial_source_trace_cannot_publish_after_unsupported_operation() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    let x = constant(&mut g, id, entry);
    let y = constant(&mut g, id, entry);
    let rep = g.module.representations.builtins.machine_i64;
    let mut b = LirFunctionBuilder::new(&mut g.module.functions[id]);
    b.append_instruction(
        entry,
        Instruction::IAddWrapping { lhs: x, rhs: y },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_stationary_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert!(
        a.births()
            .iter()
            .any(|p| !p.problems().is_empty() && p.trace().is_some_and(|t| t.steps().len() == 2))
    );
}
#[test]
fn p3b2b11_loop_version_cannot_reuse_stationary_initial_marker() {
    let (mut g, id, destination, values) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    constant(&mut g, id, entry);
    g.module.functions[id].blocks[destination]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: destination,
        args: values.into_iter().collect(),
    };
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_stationary_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert!(!a.loop_transport_examined());
    assert!(a.attempts().iter().any(|p| {
        p.problems()
            .iter()
            .any(|s| s.contains("later incoming edge"))
    }));
}
#[test]
fn p3b2b11_full_old_report_and_parent_markers_are_preserved() {
    let (g, id, _, _) = direct();
    let before = OwnershipValidator::validate_with_report(&g.module).unwrap();
    let parent = analyze_initial_empty_markers(&g.module, id).unwrap();
    let a = analyze_stationary_empty_markers(&g.module, id).unwrap();
    assert_eq!(a.source().markers().len(), parent.markers().len());
    assert_eq!(
        a.source()
            .source()
            .source()
            .source()
            .source()
            .existing_report(),
        before.function(id)
    );
    let after = OwnershipValidator::validate_with_report(&g.module).unwrap();
    assert_eq!(before.function(id), after.function(id));
}
#[test]
fn p3b2b11_old_mixed_metadata_refusal_does_not_gain_stationary_marker() {
    let mut g = group(sum(Shape::F, Shape::I64));
    let (id, _, _) = super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
    let a = analyze_stationary_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.births().iter().all(|p| !p.problems().is_empty()));
}
#[test]
fn p3b2b11_missing_function_preserves_exact_parent_error() {
    let g = group(sum(Shape::I64, Shape::I64));
    let id = LirFunctionId::from_u32(100000);
    let old = analyze_initial_empty_markers(&g.module, id).err().unwrap();
    let new = analyze_stationary_empty_markers(&g.module, id)
        .err()
        .unwrap();
    assert_eq!(format!("{old:#}"), format!("{new:#}"));
    assert_eq!(
        new.to_string(),
        "P3B2B6CanonicalCarrierFrames: function is missing"
    );
}
#[test]
fn p3b2b11_nongroup_function_has_no_vacuous_marker_reference() {
    let mut g = group(Shape::I64);
    let (id, _, _) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    let a = analyze_stationary_empty_markers(&g.module, id).unwrap();
    assert!(a.births().is_empty() && a.markers().is_empty() && a.attempts().is_empty());
    assert!(!a.runtime_custody_examined());
}
