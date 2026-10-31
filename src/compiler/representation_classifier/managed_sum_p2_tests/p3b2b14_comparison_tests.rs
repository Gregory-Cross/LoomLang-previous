//! PROPOSED: ordinary-I64 comparisons for unchanged cuts; no group-use/custody activation.
use super::p3b2b14_raw_parent_controls as raw;
use super::*;
use crate::lir::inst::IntCondition;
use crate::lir::ownership_validator::{
    ComparisonMarkerReference, ComparisonMarkerStepKind, analyze_comparison_empty_markers,
    analyze_prelude_empty_markers,
};
fn accepted(f: &raw::Built) {
    OwnershipValidator::validate(&f.g.module).unwrap();
}
fn compare_pair(f: &mut raw::Built) -> ValueId {
    let e = f.entry;
    let x = raw::constant(f, e);
    let y = raw::constant(f, e);
    raw::compare(f, e, x, y)
}
#[test]
fn p3b2b14_all_six_i64_conditions_keep_the_complete_cut() {
    for cond in [
        IntCondition::Eq,
        IntCondition::Ne,
        IntCondition::Lt,
        IntCondition::Le,
        IntCondition::Gt,
        IntCondition::Ge,
    ] {
        let mut f = raw::direct();
        let result = compare_pair(&mut f);
        let inst = *f.g.module.functions[f.id].blocks[f.entry]
            .instructions
            .last()
            .unwrap();
        let Instruction::ICmp { cond: actual, .. } =
            &mut f.g.module.functions[f.id].instructions[inst].operation
        else {
            unreachable!()
        };
        *actual = cond;
        accepted(&f);
        let a = analyze_comparison_empty_markers(&f.g.module, f.id).unwrap();
        assert!(a.source().markers().is_empty());
        assert_eq!(a.markers().len(), 2);
        for m in a.markers() {
            let p = &a.births()[m.birth()];
            let t = p.trace().unwrap();
            assert!(p.problems().is_empty());
            assert_eq!(t.steps()[2].kind(), ComparisonMarkerStepKind::Comparison);
            assert!(t.steps()[2].appended_owners().is_empty());
            assert_eq!(t.fresh_scalars().len(), 2);
            assert!(!t.fresh_scalars().contains(&result));
        }
    }
}
#[test]
fn p3b2b14_comparison_can_reuse_actual_arithmetic_results() {
    let mut f = raw::direct();
    let e = f.entry;
    let x = raw::constant(&mut f, e);
    let y = raw::add(&mut f, e, x, x);
    raw::compare(&mut f, e, x, y);
    accepted(&f);
    let a = analyze_comparison_empty_markers(&f.g.module, f.id).unwrap();
    assert_eq!(a.markers().len(), 2);
    for m in a.markers() {
        let t = a.births()[m.birth()].trace().unwrap();
        assert_eq!(t.steps()[1].kind(), ComparisonMarkerStepKind::WrappingAdd);
        assert_eq!(t.steps()[2].kind(), ComparisonMarkerStepKind::Comparison);
    }
}
#[test]
fn p3b2b14_complete_prelude_supplies_actual_i64_comparison_operands() {
    let mut f = raw::direct();
    let e = f.entry;
    let x = raw::prefix(&mut f);
    raw::compare(&mut f, e, x, x);
    accepted(&f);
    let a = analyze_comparison_empty_markers(&f.g.module, f.id).unwrap();
    assert_eq!(a.markers().len(), 2);
    for m in a.markers() {
        let p = &a.births()[m.birth()];
        assert!(p.prelude_complete());
        assert_eq!(p.seed_count(), 3);
        assert!(p.seed_problems().is_empty());
        assert_eq!(
            p.trace().unwrap().steps()[0].kind(),
            ComparisonMarkerStepKind::Comparison
        );
    }
}
#[test]
fn p3b2b14_all_four_ancestor_tables_reference_once() {
    for mode in 0..4 {
        let mut f = raw::direct();
        let e = f.entry;
        match mode {
            0 => {}
            1 => {
                raw::constant(&mut f, e);
            }
            2 => {
                let x = raw::constant(&mut f, e);
                raw::add(&mut f, e, x, x);
            }
            3 => {
                let x = raw::prefix(&mut f);
                raw::add(&mut f, e, x, x);
            }
            _ => unreachable!(),
        };
        accepted(&f);
        let a = analyze_comparison_empty_markers(&f.g.module, f.id).unwrap();
        assert!(a.markers().is_empty());
        let refs = a
            .attempts()
            .iter()
            .filter_map(|p| p.receipt())
            .collect::<Vec<_>>();
        assert_eq!(refs.len(), 2);
        assert!(refs.iter().all(|r| matches!(
            (mode, r),
            (0, ComparisonMarkerReference::InitialParent(_))
                | (1, ComparisonMarkerReference::StationaryParent(_))
                | (2, ComparisonMarkerReference::ScalarParent(_))
                | (3, ComparisonMarkerReference::PreludeParent(_))
        )));
    }
}
#[test]
fn p3b2b14_payload_is_not_an_ordinary_comparison_receipt() {
    // SOURCE: intentional unchecked old-API payload observation, no safety credit.
    let mut f = raw::direct();
    let e = f.entry;
    let p = f.source[1];
    raw::compare(&mut f, e, p, p);
    accepted(&f);
    let a = analyze_comparison_empty_markers(&f.g.module, f.id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.births().iter().any(|p| {
        p.problems()
            .iter()
            .any(|s| s.contains("tracked group member is not a scalar operand witness"))
    }));
}
#[test]
fn p3b2b14_another_birth_payload_is_not_a_local_comparison_receipt() {
    // SOURCE: intentional raw cross-birth payload use, held by the dependent proof.
    let mut f = raw::direct();
    let e = f.entry;
    let other = f.g.module.functions[f.id].blocks[e].params[1];
    assert_ne!(other, f.source[1]);
    raw::compare(&mut f, e, other, other);
    accepted(&f);
    let a = analyze_comparison_empty_markers(&f.g.module, f.id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.births().iter().any(|p| {
        p.problems()
            .iter()
            .any(|s| s.contains("tracked group member is not a scalar operand witness"))
    }));
}
#[test]
fn p3b2b14_boolean_comparison_result_is_not_an_i64_call_receipt() {
    let mut f = raw::direct();
    let b = compare_pair(&mut f);
    raw::scalar_call(&mut f, b);
    accepted(&f);
    let a = analyze_comparison_empty_markers(&f.g.module, f.id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.births().iter().any(|p| {
        p.problems()
            .iter()
            .any(|s| s.contains("no earlier fresh scalar receipt"))
    }));
}
#[test]
fn p3b2b14_comparison_can_follow_a_checked_trivial_i64_call() {
    let mut f = raw::direct();
    let e = f.entry;
    let x = raw::constant(&mut f, e);
    let y = raw::scalar_call(&mut f, x);
    raw::compare(&mut f, e, x, y);
    accepted(&f);
    let a = analyze_comparison_empty_markers(&f.g.module, f.id).unwrap();
    assert_eq!(a.markers().len(), 2);
    for m in a.markers() {
        let t = a.births()[m.birth()].trace().unwrap();
        assert_eq!(
            t.steps()[1].kind(),
            ComparisonMarkerStepKind::FreshScalarStaticCall
        );
        assert_eq!(t.steps()[2].kind(), ComparisonMarkerStepKind::Comparison);
    }
}
#[test]
fn p3b2b14_real_retaining_bridge_preserves_the_exact_complete_frame_hold() {
    let (mut f, _) = raw::bridge();
    compare_pair(&mut f);
    accepted(&f);
    let a = analyze_comparison_empty_markers(&f.g.module, f.id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.births().iter().any(|p| p.problems().is_empty()
        && p.trace().is_some_and(|t| {
            t.steps()
                .iter()
                .any(|s| s.kind() == ComparisonMarkerStepKind::Comparison)
        })));
    assert!(!a.attempts().is_empty());
    assert!(a.attempts().iter().all(|p| p.receipt().is_none()));
    assert!(a.attempts().iter().any(|p| {
        p.problems()
            .iter()
            .any(|s| s.contains("complete residual frame changed"))
    }));
}
#[test]
fn p3b2b14_boolean_branch_binds_both_real_parallel_ordinals() {
    let mut f = raw::direct();
    let b = compare_pair(&mut f);
    f.g.module.functions[f.id].blocks[f.entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Branch {
        condition: b,
        then_target: f.destination,
        then_args: f.source.iter().copied().collect(),
        else_target: f.destination,
        else_args: f.source.iter().copied().collect(),
    };
    accepted(&f);
    let a = analyze_comparison_empty_markers(&f.g.module, f.id).unwrap();
    assert_eq!(a.markers().len(), 4);
    let mut ordinals = a
        .markers()
        .iter()
        .map(|m| m.original().successor_ordinal)
        .collect::<Vec<_>>();
    ordinals.sort();
    ordinals.dedup();
    assert_eq!(ordinals, vec![0, 1]);
    assert!(a.markers().iter().all(|m| m.incoming().len() == 2));
}
#[test]
fn p3b2b14_loop_transport_is_not_inferred_from_a_comparison() {
    let mut f = raw::direct();
    compare_pair(&mut f);
    f.g.module.functions[f.id].blocks[f.destination]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: f.destination,
        args: f.output.iter().copied().collect(),
    };
    accepted(&f);
    let a = analyze_comparison_empty_markers(&f.g.module, f.id).unwrap();
    assert!(a.markers().is_empty());
    assert!(!a.loop_transport_examined());
    assert!(!a.runtime_custody_examined());
}
#[test]
fn p3b2b14_old_report_and_missing_id_errors_are_exact() {
    let mut f = raw::direct();
    compare_pair(&mut f);
    let before = OwnershipValidator::validate_with_report(&f.g.module).unwrap();
    let a = analyze_comparison_empty_markers(&f.g.module, f.id).unwrap();
    assert_eq!(a.markers().len(), 2);
    let after = OwnershipValidator::validate_with_report(&f.g.module).unwrap();
    assert_eq!(before.function(f.id), after.function(f.id));
    let missing = LirFunctionId::from_u32(100000);
    let old = analyze_prelude_empty_markers(&f.g.module, missing)
        .err()
        .unwrap();
    let new = analyze_comparison_empty_markers(&f.g.module, missing)
        .err()
        .unwrap();
    assert_eq!(format!("{old:#}"), format!("{new:#}"));
    assert_eq!(
        new.to_string(),
        "P3B2B6CanonicalCarrierFrames: function is missing"
    );
}
#[test]
fn p3b2b14_nongroup_has_no_vacuous_comparison_marker() {
    let mut g = group(Shape::I64);
    let (id, _, _) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_comparison_empty_markers(&g.module, id).unwrap();
    assert!(a.births().is_empty() && a.attempts().is_empty() && a.markers().is_empty());
}
#[test]
fn p3b2b14_failed_optional_prelude_supplies_no_comparison_seed() {
    let mut f = raw::direct();
    let e = f.entry;
    let x = raw::constant(&mut f, e);
    let rep = f.g.module.representations.builtins.machine_i64;
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    b.append_instruction(
        e,
        Instruction::ISubWrapping { lhs: x, rhs: x },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    f.g.module.functions[f.id].blocks[e]
        .instructions
        .rotate_right(2);
    raw::compare(&mut f, e, x, x);
    accepted(&f);
    let a = analyze_comparison_empty_markers(&f.g.module, f.id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.births().iter().any(|p| {
        !p.prelude_complete()
            && p.seed_count() == 0
            && !p.seed_problems().is_empty()
            && p.problems()
                .iter()
                .any(|s| s.contains("no earlier fresh scalar receipt"))
    }));
}
#[test]
fn p3b2b14_comparison_in_retaining_bridge_keeps_exact_legacy_refusal() {
    let (mut f, via) = raw::bridge();
    accepted(&f);
    let x = f.g.module.functions[f.id].blocks[via].params[1];
    raw::compare(&mut f, via, x, x);
    let a = analyze_comparison_empty_markers(&f.g.module, f.id).unwrap();
    super::p3b2b5_raw_parent_controls::assert_existing_refusal(
        &f.g,
        a.source()
            .source()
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
fn p3b2b14_prelude_boolean_result_supplies_no_scalar_seed() {
    let mut f = raw::direct();
    let b = compare_pair(&mut f);
    f.g.module.functions[f.id].blocks[f.entry]
        .instructions
        .rotate_right(3);
    raw::scalar_call(&mut f, b);
    accepted(&f);
    let a = analyze_comparison_empty_markers(&f.g.module, f.id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.births().iter().any(|p| {
        p.prelude_complete()
            && p.seed_count() == 2
            && p.seed_problems().is_empty()
            && p.problems()
                .iter()
                .any(|s| s.contains("no earlier fresh scalar receipt"))
    }));
}
#[test]
fn p3b2b14_complete_comparison_prelude_reuses_initial_receipts() {
    let mut f = raw::direct();
    compare_pair(&mut f);
    f.g.module.functions[f.id].blocks[f.entry]
        .instructions
        .rotate_right(3);
    accepted(&f);
    let a = analyze_comparison_empty_markers(&f.g.module, f.id).unwrap();
    assert!(a.markers().is_empty());
    let refs = a
        .attempts()
        .iter()
        .filter_map(|p| p.receipt())
        .collect::<Vec<_>>();
    assert_eq!(refs.len(), 2);
    assert!(
        refs.iter()
            .all(|r| matches!(r, ComparisonMarkerReference::InitialParent(_)))
    );
    assert!(a.births().iter().any(|p| {
        p.prelude_complete()
            && p.seed_count() == 2
            && p.prelude()
                .is_some_and(|t| t.steps()[2].kind() == ComparisonMarkerStepKind::Comparison)
    }));
}
#[test]
fn p3b2b14_boolean_result_never_replaces_the_semantic_source_tag() {
    let mut f = raw::direct();
    let original = f.source.clone();
    let tag = original[0];
    let result = compare_pair(&mut f);
    accepted(&f);
    let parent = analyze_prelude_empty_markers(&f.g.module, f.id).unwrap();
    let a = analyze_comparison_empty_markers(&f.g.module, f.id).unwrap();
    assert_eq!(a.source().attempts().len(), parent.attempts().len());
    assert_eq!(a.source().tracked_members(), parent.tracked_members());
    assert_eq!(a.markers().len(), 2);
    assert_ne!(result, tag);
    assert_eq!(f.g.module.functions[f.id].values[tag].lir_type, LirType::I8);
    assert_eq!(
        f.g.module.functions[f.id].values[result].lir_type,
        LirType::Bool
    );
    assert!(
        a.markers()
            .iter()
            .all(|m| m.source_tag() == tag && m.destination_tag() == f.output[0])
    );
    let Terminator::Jump { args, .. } = &f.g.module.functions[f.id].blocks[f.entry]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    assert_eq!(args.as_slice(), original.as_slice());
}
