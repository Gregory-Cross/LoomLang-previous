//! PROPOSED / NOT RUN: trivial group fixtures, empty residuals, no runtime credit.
use super::*;
use crate::lir::ownership_validator::{
    ScalarMarkerReference, ScalarMarkerStepKind, analyze_scalar_empty_markers,
    analyze_stationary_empty_markers,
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
fn chain(g: &mut Group, id: LirFunctionId, block: BlockId) {
    let x = constant(g, id, block);
    let y = constant(g, id, block);
    let z = add(g, id, block, x, y);
    let z = scalar_call(g, id, block, z);
    add(g, id, block, z, x);
}
#[test]
fn p3b2b12_initial_parent_receipts_are_referenced_once() {
    let (g, id, _, _) = direct();
    let a = analyze_scalar_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert_eq!(
        a.attempts()
            .iter()
            .filter(|a| matches!(a.receipt(), Some(ScalarMarkerReference::InitialParent(_))))
            .count(),
        2
    );
}
#[test]
fn p3b2b12_stationary_parent_receipts_are_referenced_once() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    constant(&mut g, id, entry);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_scalar_empty_markers(&g.module, id).unwrap();
    assert_eq!(a.source().markers().len(), 2);
    assert!(a.markers().is_empty());
    assert_eq!(
        a.attempts()
            .iter()
            .filter(|a| matches!(
                a.receipt(),
                Some(ScalarMarkerReference::StationaryParent(_))
            ))
            .count(),
        2
    );
}
#[test]
fn p3b2b12_source_scalar_chain_has_actual_prior_result_receipts() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    chain(&mut g, id, entry);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_scalar_empty_markers(&g.module, id).unwrap();
    assert!(a.source().markers().is_empty());
    assert_eq!(a.markers().len(), 2);
    for marker in a.markers() {
        let t = a.births()[marker.birth()].trace().unwrap();
        assert_eq!(t.steps().len(), 5);
        assert_eq!(t.fresh_scalars().len(), 5);
        assert_eq!(t.steps()[2].kind(), ScalarMarkerStepKind::WrappingAdd);
        assert_eq!(
            t.steps()[3].kind(),
            ScalarMarkerStepKind::FreshScalarStaticCall
        );
    }
}
#[test]
fn p3b2b12_physical_scalar_chain_has_independent_full_trace() {
    // SOURCE: card0088 decision2/T1-T4: scalar work/calls violate Retain-only bridges.
    // Preserve the exact old refusal; diagnostic metadata is not a positive frame/snapshot/receipt.
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, via, destination, _, _, _) = super::p3b2b5_raw_parent_controls::trampoline(&mut g);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut g, id, destination);
    OwnershipValidator::validate(&g.module).unwrap();
    chain(&mut g, id, via);
    let a = analyze_scalar_empty_markers(&g.module, id).unwrap();
    super::p3b2b5_raw_parent_controls::assert_existing_refusal(
        &g,
        a.source().source().source().source().source().source(),
    );
    assert!(a.markers().is_empty());
    assert!(!a.attempts().is_empty());
    assert!(a.attempts().iter().all(|p| p.receipt().is_none()));
}
#[test]
fn p3b2b12_same_fresh_scalar_can_be_used_twice_without_group_authority() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    let x = constant(&mut g, id, entry);
    add(&mut g, id, entry, x, x);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_scalar_empty_markers(&g.module, id).unwrap();
    assert_eq!(a.markers().len(), 2);
}
#[test]
fn p3b2b12_group_member_cannot_be_arithmetic_input_even_with_equal_frame() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    let call = g.module.functions[id].blocks[entry].instructions[0];
    let member = g.module.functions[id].instructions[call].results[1];
    let x = constant(&mut g, id, entry);
    add(&mut g, id, entry, member, x);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_scalar_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.tracked_members().contains(&member));
    assert!(a.births().iter().any(|p| {
        p.problems()
            .iter()
            .any(|p| p.contains("tracked group member"))
    }));
}
#[test]
fn p3b2b12_group_member_cannot_be_passed_to_nongroup_scalar_abi() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    let call = g.module.functions[id].blocks[entry].instructions[0];
    let member = g.module.functions[id].instructions[call].results[1];
    scalar_call(&mut g, id, entry, member);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_scalar_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.births().iter().any(|p| {
        p.problems()
            .iter()
            .any(|p| p.contains("tracked group member"))
    }));
}
#[test]
fn p3b2b12_prepublication_scalar_does_not_gain_fresh_suffix_receipt() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    let x = constant(&mut g, id, entry);
    let instruction = g.module.functions[id].blocks[entry]
        .instructions
        .pop()
        .unwrap();
    g.module.functions[id].blocks[entry]
        .instructions
        .insert(0, instruction);
    let y = constant(&mut g, id, entry);
    add(&mut g, id, entry, x, y);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_scalar_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.births().iter().any(|p| {
        p.problems()
            .iter()
            .any(|p| p.contains("no earlier fresh scalar receipt"))
    }));
}
#[test]
fn p3b2b12_physical_trace_does_not_import_source_scalar_receipts() {
    // SOURCE: card0088 decision2/T1-T4: scalar work/calls violate Retain-only bridges.
    // Preserve the exact old refusal; diagnostic metadata is not a positive frame/snapshot/receipt.
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, via, destination, _, _, _) = super::p3b2b5_raw_parent_controls::trampoline(&mut g);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut g, id, destination);
    OwnershipValidator::validate(&g.module).unwrap();
    let entry = g.module.functions[id].entry_block.unwrap();
    let x = constant(&mut g, id, entry);
    let y = constant(&mut g, id, via);
    add(&mut g, id, via, x, y);
    let a = analyze_scalar_empty_markers(&g.module, id).unwrap();
    super::p3b2b5_raw_parent_controls::assert_existing_refusal(
        &g,
        a.source().source().source().source().source().source(),
    );
    assert!(a.markers().is_empty());
    assert!(!a.attempts().is_empty());
    assert!(a.attempts().iter().all(|p| p.receipt().is_none()));
}
#[test]
fn p3b2b12_unsupported_operation_keeps_partial_scalar_trace_but_no_receipt() {
    let (mut g, id, _, _) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    let x = constant(&mut g, id, entry);
    let y = constant(&mut g, id, entry);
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
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_scalar_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.births().iter().any(|p| {
        !p.problems().is_empty()
            && p.trace()
                .is_some_and(|t| t.steps().len() == 2 && t.fresh_scalars().len() == 2)
    }));
}
#[test]
fn p3b2b12_parallel_ordinals_each_require_all_scalar_bridges() {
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
    chain(&mut g, id, via);
    let a = analyze_scalar_empty_markers(&g.module, id).unwrap();
    super::p3b2b5_raw_parent_controls::assert_existing_refusal(
        &g,
        a.source().source().source().source().source().source(),
    );
    assert!(a.markers().is_empty());
    assert!(!a.attempts().is_empty());
    assert!(a.attempts().iter().all(|p| p.receipt().is_none()));
}
#[test]
fn p3b2b12_one_bad_parallel_trace_blocks_every_destination_receipt() {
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
        arms: vec![SwitchArm {
            value: u64::from(tag.left),
            target: via,
            args: args.clone(),
        }],
        default_target: destination,
        default_args: args,
    };
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut g, id, destination);
    OwnershipValidator::validate(&g.module).unwrap();
    let x = constant(&mut g, id, via);
    let params = g.module.functions[id].blocks[via].params.clone();
    add(&mut g, id, via, params[1], x);
    let a = analyze_scalar_empty_markers(&g.module, id).unwrap();
    super::p3b2b5_raw_parent_controls::assert_existing_refusal(
        &g,
        a.source().source().source().source().source().source(),
    );
    assert!(a.markers().is_empty());
    assert!(!a.attempts().is_empty());
    assert!(a.attempts().iter().all(|p| p.receipt().is_none()));
}
#[test]
fn p3b2b12_loop_version_and_mixed_owning_births_stay_held() {
    let (mut g, id, destination, values) = direct();
    let entry = g.module.functions[id].entry_block.unwrap();
    chain(&mut g, id, entry);
    g.module.functions[id].blocks[destination]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: destination,
        args: values.into_iter().collect(),
    };
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_scalar_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert!(!a.loop_transport_examined());
    let mut g = group(sum(Shape::F, Shape::I64));
    let (id, _, _) = super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
    let a = analyze_scalar_empty_markers(&g.module, id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.births().iter().all(|p| !p.problems().is_empty()));
}
#[test]
fn p3b2b12_old_report_and_entire_stationary_parent_are_preserved() {
    let (g, id, _, _) = direct();
    let before = OwnershipValidator::validate_with_report(&g.module).unwrap();
    let parent = analyze_stationary_empty_markers(&g.module, id).unwrap();
    let a = analyze_scalar_empty_markers(&g.module, id).unwrap();
    assert_eq!(a.source().markers().len(), parent.markers().len());
    assert_eq!(
        a.source().source().markers().len(),
        parent.source().markers().len()
    );
    let after = OwnershipValidator::validate_with_report(&g.module).unwrap();
    assert_eq!(before.function(id), after.function(id));
    assert!(!a.runtime_custody_examined());
}
#[test]
fn p3b2b12_missing_function_preserves_exact_stationary_error() {
    let g = group(sum(Shape::I64, Shape::I64));
    let id = LirFunctionId::from_u32(100000);
    let old = analyze_stationary_empty_markers(&g.module, id)
        .err()
        .unwrap();
    let new = analyze_scalar_empty_markers(&g.module, id).err().unwrap();
    assert_eq!(format!("{old:#}"), format!("{new:#}"));
    assert_eq!(
        new.to_string(),
        "P3B2B6CanonicalCarrierFrames: function is missing"
    );
}
#[test]
fn p3b2b12_nongroup_function_has_no_vacuous_marker_receipt() {
    let mut g = group(Shape::I64);
    let (id, _, _) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    let a = analyze_scalar_empty_markers(&g.module, id).unwrap();
    assert!(a.births().is_empty() && a.attempts().is_empty() && a.markers().is_empty());
}
