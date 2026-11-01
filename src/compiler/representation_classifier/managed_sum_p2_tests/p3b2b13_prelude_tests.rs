//! PROPOSED / NOT RUN: same-entry scalar prelude witnesses on trivial empty-frame groups.
use super::*;
use crate::lir::ownership_validator::{
    PreludeMarkerReference, PreludeMarkerStepKind, analyze_prelude_empty_markers,
    analyze_scalar_empty_markers,
};
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiResult, ParameterOwnership, ResultOwnership,
};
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
fn add(g: &mut Group, id: LirFunctionId, block: BlockId, lhs: ValueId, rhs: ValueId) -> ValueId {
    let rep = g.module.representations.builtins.machine_i64;
    let mut b = LirFunctionBuilder::new(&mut g.module.functions[id]);
    let value = b.append_instruction(
        block,
        Instruction::IAddWrapping { lhs, rhs },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    b.finish().unwrap();
    value
}
fn scalar_call(g: &mut Group, id: LirFunctionId, block: BlockId, value: ValueId) -> ValueId {
    let rep = g.module.representations.builtins.machine_i64;
    let abi = AbiSignature {
        params: smallvec::smallvec![AbiParameter {
            ty: LirType::I64,
            representation: rep,
            role: AbiParameterRole::User,
            ownership: ParameterOwnership::Trivial
        }],
        returns: smallvec::smallvec![AbiResult {
            ty: LirType::I64,
            representation: rep,
            ownership: ResultOwnership::Trivial
        }],
        sum_groups: Vec::new(),
        custody_profile: None,
    };
    let mut target = LirFunction::new_runtime_shim(
        "marker.scalar.identity".into(),
        abi,
        SourceAnchor::default(),
    );
    let mut b = LirFunctionBuilder::new(&mut target);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    let parameter = b.append_block_parameter(entry, rep, LirType::I64, SourceAnchor::default());
    b.terminate(
        entry,
        Terminator::Return {
            values: smallvec::smallvec![parameter],
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    let target = g.module.functions.push(target);
    let mut b = LirFunctionBuilder::new(&mut g.module.functions[id]);
    let result = b.append_instruction(
        block,
        Instruction::CallStatic {
            function: target,
            args: smallvec::smallvec![value],
        },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    b.finish().unwrap();
    result
}
fn move_prefix(g: &mut Group, id: LirFunctionId, entry: BlockId, count: usize) {
    let instructions = &mut g.module.functions[id].blocks[entry].instructions;
    instructions.rotate_right(count);
}
fn prefix(g: &mut Group, id: LirFunctionId, entry: BlockId) -> ValueId {
    let x = constant(g, id, entry);
    let y = constant(g, id, entry);
    let z = add(g, id, entry, x, y);
    let z = scalar_call(g, id, entry, z);
    move_prefix(g, id, entry, 4);
    z
}
fn partial(g: &mut Group, id: LirFunctionId, entry: BlockId) -> ValueId {
    let x = constant(g, id, entry);
    let y = constant(g, id, entry);
    let rep = g.module.representations.builtins.machine_i64;
    let mut b = LirFunctionBuilder::new(&mut g.module.functions[id]);
    b.append_instruction(
        entry,
        Instruction::ISubWrapping { lhs: x, rhs: y },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    move_prefix(g, id, entry, 3);
    x
}
#[test]
fn p3b2b13_complete_prelude_supplies_actual_same_entry_scalar_results() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    let x = prefix(&mut g, id, entry);
    let y = constant(&mut g, id, entry);
    let z = add(&mut g, id, entry, x, y);
    scalar_call(&mut g, id, entry, z);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_prelude_empty_markers(&g.module, id).unwrap();
    assert!(a.source().markers().is_empty());
    assert_eq!(a.markers().len(), 2);
    for m in a.markers() {
        let p = &a.births()[m.birth()];
        assert!(p.prelude_complete() && p.seed_problems().is_empty());
        assert_eq!(p.seed_count(), 4);
        assert_eq!(p.prelude().unwrap().steps().len(), 4);
        assert_eq!(p.trace().unwrap().steps().len(), 3);
        assert_eq!(p.trace().unwrap().fresh_scalars().len(), 7);
        assert_eq!(
            p.trace().unwrap().steps()[1].kind(),
            PreludeMarkerStepKind::WrappingAdd
        );
    }
}
#[test]
fn p3b2b13_prior_scalar_can_be_reused_as_trivial_call_argument() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    let x = prefix(&mut g, id, entry);
    let y = scalar_call(&mut g, id, entry, x);
    add(&mut g, id, entry, x, y);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_prelude_empty_markers(&g.module, id).unwrap();
    assert_eq!(a.markers().len(), 2);
    assert!(
        a.markers()
            .iter()
            .all(|m| a.births()[m.birth()].trace().unwrap().steps()[0].kind()
                == PreludeMarkerStepKind::FreshScalarStaticCall)
    );
}
#[test]
fn p3b2b13_initial_ancestor_is_referenced_without_new_issuance() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    prefix(&mut g, id, entry);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_prelude_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert_eq!(
        a.attempts()
            .iter()
            .filter(|a| matches!(a.receipt(), Some(PreludeMarkerReference::InitialParent(_))))
            .count(),
        2
    );
}
#[test]
fn p3b2b13_scalar_ancestor_is_referenced_without_new_issuance() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    let x = constant(&mut g, id, entry);
    add(&mut g, id, entry, x, x);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_prelude_empty_markers(&g.module, id).unwrap();
    assert_eq!(a.source().markers().len(), 2);
    assert!(a.markers().is_empty());
    assert_eq!(
        a.attempts()
            .iter()
            .filter(|a| matches!(a.receipt(), Some(PreludeMarkerReference::ScalarParent(_))))
            .count(),
        2
    );
}
#[test]
fn p3b2b13_partial_prelude_results_supply_no_suffix_witness() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    let x = partial(&mut g, id, entry);
    let y = constant(&mut g, id, entry);
    add(&mut g, id, entry, x, y);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_prelude_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.births().iter().any(|p| {
        !p.prelude_complete()
            && p.seed_count() == 0
            && p.prelude()
                .is_some_and(|t| t.steps().len() == 2 && t.fresh_scalars().len() == 2)
            && !p.seed_problems().is_empty()
            && p.problems()
                .iter()
                .any(|s| s.contains("no earlier fresh scalar receipt"))
    }));
}
#[test]
fn p3b2b13_failed_optional_prelude_preserves_independent_parent_receipts() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    partial(&mut g, id, entry);
    let x = constant(&mut g, id, entry);
    add(&mut g, id, entry, x, x);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_prelude_empty_markers(&g.module, id).unwrap();
    assert_eq!(a.source().markers().len(), 2);
    assert!(a.markers().is_empty());
    assert_eq!(
        a.attempts()
            .iter()
            .filter(|a| matches!(a.receipt(), Some(PreludeMarkerReference::ScalarParent(_))))
            .count(),
        2
    );
    assert!(a.births().iter().any(|p| !p.prelude_complete()
        && p.seed_count() == 0
        && !p.seed_problems().is_empty()
        && p.problems().is_empty()));
}
#[test]
fn p3b2b13_complete_prelude_does_not_authorize_a_tracked_payload_use() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    let source = g.module.functions[id].blocks[entry].instructions[0];
    let member = g.module.functions[id].instructions[source].results[1];
    let x = prefix(&mut g, id, entry);
    add(&mut g, id, entry, member, x);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_prelude_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.births().iter().any(|p| {
        p.prelude_complete()
            && p.problems()
                .iter()
                .any(|s| s.contains("tracked group member"))
    }));
}
#[test]
fn p3b2b13_physical_bridge_cannot_import_source_prelude_receipts() {
    // SOURCE: card0088 decision2/T1-T4: scalar work/calls violate Retain-only bridges.
    // Preserve the exact old refusal; diagnostic metadata is not a positive frame/snapshot/receipt.
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, via, destination, _, _, _) = super::p3b2b5_raw_parent_controls::trampoline(&mut g);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut g, id, destination);
    OwnershipValidator::validate(&g.module).unwrap();
    let entry = g.module.functions[id].entry_block.unwrap();
    let x = prefix(&mut g, id, entry);
    let y = constant(&mut g, id, via);
    add(&mut g, id, via, x, y);
    let a = analyze_prelude_empty_markers(&g.module, id).unwrap();
    super::p3b2b5_raw_parent_controls::assert_existing_refusal(
        &g,
        a.source()
            .source()
            .source()
            .source()
            .source()
            .source()
            .source(),
    );
    assert!(a.markers().is_empty());
    assert!(!a.attempts().is_empty());
    assert!(a.attempts().iter().all(|p| p.receipt().is_none()));
}
#[test]
fn p3b2b13_parallel_edges_share_no_physical_scalar_seed() {
    // SOURCE: card0088 decision2/T1-T4: scalar work/calls violate Retain-only bridges.
    // Preserve the exact old refusal; diagnostic metadata is not a positive frame/snapshot/receipt.
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, via, destination, input, _, _) = super::p3b2b5_raw_parent_controls::trampoline(&mut g);
    let entry = g.module.functions[id].entry_block.unwrap();
    let x = prefix(&mut g, id, entry);
    scalar_call(&mut g, id, entry, x);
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
    let y = constant(&mut g, id, via);
    add(&mut g, id, via, y, y);
    let a = analyze_prelude_empty_markers(&g.module, id).unwrap();
    super::p3b2b5_raw_parent_controls::assert_existing_refusal(
        &g,
        a.source()
            .source()
            .source()
            .source()
            .source()
            .source()
            .source(),
    );
    assert!(a.markers().is_empty());
    assert!(!a.attempts().is_empty());
    assert!(a.attempts().iter().all(|p| p.receipt().is_none()));
}
#[test]
fn p3b2b13_old_report_and_missing_id_error_are_preserved() {
    let (g, id, _, _) = direct();
    let before = OwnershipValidator::validate_with_report(&g.module).unwrap();
    let parent = analyze_scalar_empty_markers(&g.module, id).unwrap();
    let a = analyze_prelude_empty_markers(&g.module, id).unwrap();
    assert_eq!(a.source().markers().len(), parent.markers().len());
    let after = OwnershipValidator::validate_with_report(&g.module).unwrap();
    assert_eq!(before.function(id), after.function(id));
    assert!(!a.runtime_custody_examined());
    let id = LirFunctionId::from_u32(100000);
    let old = analyze_scalar_empty_markers(&g.module, id).err().unwrap();
    let new = analyze_prelude_empty_markers(&g.module, id).err().unwrap();
    assert_eq!(format!("{old:#}"), format!("{new:#}"));
    assert_eq!(
        new.to_string(),
        "P3B2B6CanonicalCarrierFrames: function is missing"
    );
}
#[test]
fn p3b2b13_loop_versions_and_mixed_owning_births_stay_held() {
    let (mut g, id, destination, values) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    let x = prefix(&mut g, id, entry);
    scalar_call(&mut g, id, entry, x);
    g.module.functions[id].blocks[destination]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: destination,
        args: values.into_iter().collect(),
    };
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_prelude_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert!(!a.loop_transport_examined());
    let mut g = group(sum(Shape::F, Shape::I64));
    let (id, _, _) = super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
    let a = analyze_prelude_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
}
#[test]
fn p3b2b13_nongroup_function_has_no_vacuous_prelude_marker() {
    let mut g = group(Shape::I64);
    let (id, _, _) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    let a = analyze_prelude_empty_markers(&g.module, id).unwrap();
    assert!(a.births().is_empty() && a.markers().is_empty() && a.attempts().is_empty());
}
