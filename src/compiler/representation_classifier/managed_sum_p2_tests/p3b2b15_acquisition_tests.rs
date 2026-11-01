//! PROPOSED: actual ordinary-source acquisition cuts, direct edges only.
use super::p3b2b15_raw_parent_controls as raw;
use super::*;
use crate::lir::ownership_validator::{
    SourceAcquisitionMarkerReference, SourceAcquisitionMarkerStepKind,
    analyze_comparison_empty_markers, analyze_source_acquisition_markers,
};
fn accepted(f: &raw::Built) {
    OwnershipValidator::validate(&f.g.module).unwrap();
}
#[test]
fn p3b2b15_source_retain_after_birth_keeps_the_real_earlier_cut() {
    let f = raw::after();
    accepted(&f);
    let a = analyze_source_acquisition_markers(&f.g.module, f.id).unwrap();
    assert_eq!(a.markers().len(), 2);
    assert!(a.source().markers().is_empty());
    let atom = f.g.module.functions[f.id].values[f.retained[0]]
        .ownership_atom
        .expand()
        .unwrap();
    for m in a.markers() {
        let p = &a.births()[m.birth()];
        assert_eq!(p.position(), Some(1));
        let t = p.trace().unwrap();
        assert_eq!(t.steps().len(), 2);
        assert_eq!(t.projection_count(), 1);
        assert_eq!(
            t.steps()[0].kind(),
            SourceAcquisitionMarkerStepKind::BorrowProjection
        );
        assert_eq!(t.steps()[1].kind(), SourceAcquisitionMarkerStepKind::Retain);
        assert_eq!(t.steps()[1].appended_owners(), &[atom]);
        assert_eq!(t.cleanup(2).unwrap().len(), 2);
    }
}
#[test]
fn p3b2b15_source_retain_before_birth_uses_actual_later_publication() {
    let f = raw::before();
    accepted(&f);
    let a = analyze_source_acquisition_markers(&f.g.module, f.id).unwrap();
    assert!(a.markers().is_empty());
    assert_eq!(
        a.attempts()
            .iter()
            .filter(|p| matches!(
                p.receipt(),
                Some(SourceAcquisitionMarkerReference::InitialParent(_))
            ))
            .count(),
        2
    );
    assert!(a.births().iter().any(|p| {
        p.problems().is_empty()
            && p.position() == Some(2)
            && p.prelude_complete()
            && p.prelude()
                .is_some_and(|t| t.steps()[1].kind() == SourceAcquisitionMarkerStepKind::Retain)
    }));
}
#[test]
fn p3b2b15_before_and_after_acquisition_cuts_are_not_commuted() {
    let before = raw::before();
    let after = raw::after();
    accepted(&before);
    accepted(&after);
    let a = analyze_source_acquisition_markers(&before.g.module, before.id).unwrap();
    let b = analyze_source_acquisition_markers(&after.g.module, after.id).unwrap();
    let ac = a
        .births()
        .iter()
        .filter(|p| p.problems().is_empty())
        .filter_map(|p| p.position())
        .collect::<Vec<_>>();
    let bc = b
        .births()
        .iter()
        .filter(|p| p.problems().is_empty())
        .filter_map(|p| p.position())
        .collect::<Vec<_>>();
    assert_eq!(ac, vec![2]);
    assert_eq!(bc, vec![1]);
}
#[test]
fn p3b2b15_complete_projection_prelude_can_feed_same_source_retain() {
    let mut f = raw::direct();
    let owner = f.owner;
    let p = raw::projection(&mut f, owner);
    f.g.module.functions[f.id].blocks[f.entry]
        .instructions
        .rotate_right(1);
    raw::retain(&mut f, p);
    raw::cleanup(&mut f);
    accepted(&f);
    let a = analyze_source_acquisition_markers(&f.g.module, f.id).unwrap();
    assert_eq!(a.markers().len(), 2);
    for m in a.markers() {
        let p = &a.births()[m.birth()];
        assert!(p.prelude_complete());
        assert_eq!(p.seed_projection_count(), 1);
        assert_eq!(
            p.trace().unwrap().steps()[0].kind(),
            SourceAcquisitionMarkerStepKind::Retain
        );
    }
}
#[test]
fn p3b2b15_failed_partial_prelude_exports_no_projection_receipt() {
    let mut f = raw::direct();
    raw::partial(&mut f);
    let borrow = f.g.module.functions[f.id].blocks[f.entry].instructions[0];
    let p = f.g.module.functions[f.id].instructions[borrow].results[0];
    raw::retain(&mut f, p);
    raw::cleanup(&mut f);
    accepted(&f);
    let a = analyze_source_acquisition_markers(&f.g.module, f.id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.births().iter().any(|p| {
        !p.prelude_complete()
            && p.seed_projection_count() == 0
            && p.prelude().is_some_and(|t| t.projection_count() == 1)
            && p.problems()
                .iter()
                .any(|s| s.contains("no earlier complete source projection receipt"))
    }));
}
#[test]
fn p3b2b15_failed_optional_prelude_preserves_independent_source_acquisition() {
    let mut f = raw::direct();
    raw::partial(&mut f);
    let owner = f.owner;
    let p = raw::projection(&mut f, owner);
    raw::retain(&mut f, p);
    raw::cleanup(&mut f);
    accepted(&f);
    let a = analyze_source_acquisition_markers(&f.g.module, f.id).unwrap();
    assert_eq!(a.markers().len(), 2);
    for m in a.markers() {
        let p = &a.births()[m.birth()];
        assert!(!p.prelude_complete());
        assert_eq!(p.seed_projection_count(), 0);
        assert!(!p.seed_problems().is_empty());
        assert!(p.problems().is_empty());
    }
}
#[test]
fn p3b2b15_each_source_retain_appends_its_distinct_real_atom() {
    let mut f = raw::direct();
    let owner = f.owner;
    let p = raw::projection(&mut f, owner);
    let x = raw::retain(&mut f, p);
    let y = raw::retain(&mut f, p);
    raw::cleanup(&mut f);
    accepted(&f);
    let ax = f.g.module.functions[f.id].values[x]
        .ownership_atom
        .expand()
        .unwrap();
    let ay = f.g.module.functions[f.id].values[y]
        .ownership_atom
        .expand()
        .unwrap();
    assert_ne!(ax, ay);
    let a = analyze_source_acquisition_markers(&f.g.module, f.id).unwrap();
    assert_eq!(a.markers().len(), 2);
    for m in a.markers() {
        let t = a.births()[m.birth()].trace().unwrap();
        assert_eq!(t.steps()[1].appended_owners(), &[ax]);
        assert_eq!(t.steps()[2].appended_owners(), &[ay]);
        assert_eq!(t.cleanup(3).unwrap().len(), 3);
    }
}
#[test]
fn p3b2b15_retained_owner_can_root_a_later_actual_projection() {
    let mut f = raw::direct();
    let owner = f.owner;
    let p = raw::projection(&mut f, owner);
    let x = raw::retain(&mut f, p);
    let q = raw::projection(&mut f, x);
    raw::retain(&mut f, q);
    raw::cleanup(&mut f);
    accepted(&f);
    let a = analyze_source_acquisition_markers(&f.g.module, f.id).unwrap();
    assert_eq!(a.markers().len(), 2);
    assert!(
        a.markers()
            .iter()
            .all(|m| a.births()[m.birth()].trace().unwrap().projection_count() == 2)
    );
}
#[test]
fn p3b2b15_comparison_receipts_and_source_acquisitions_keep_separate_roles() {
    let mut f = raw::after();
    let x = raw::constant(&mut f);
    raw::compare(&mut f, x);
    accepted(&f);
    let a = analyze_source_acquisition_markers(&f.g.module, f.id).unwrap();
    assert_eq!(a.markers().len(), 2);
    for m in a.markers() {
        let t = a.births()[m.birth()].trace().unwrap();
        assert_eq!(
            t.steps().last().unwrap().kind(),
            SourceAcquisitionMarkerStepKind::Comparison
        );
        assert_eq!(t.fresh_scalars().len(), 1);
        assert_eq!(t.projection_count(), 1);
    }
}
#[test]
fn p3b2b15_parallel_direct_edges_bind_both_actual_ordinals() {
    let mut f = raw::after();
    let x = raw::constant(&mut f);
    let b = raw::compare(&mut f, x);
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
    let a = analyze_source_acquisition_markers(&f.g.module, f.id).unwrap();
    assert_eq!(a.markers().len(), 4);
    let mut ord = a
        .markers()
        .iter()
        .map(|m| m.original().successor_ordinal)
        .collect::<Vec<_>>();
    ord.sort();
    ord.dedup();
    assert_eq!(ord, vec![0, 1]);
    assert!(a.markers().iter().all(|m| m.incoming().len() == 2));
}
#[test]
fn p3b2b15_owned_source_retain_without_projection_receipt_stays_held() {
    let mut f = raw::direct();
    let owner = f.owner;
    raw::retain(&mut f, owner);
    raw::cleanup(&mut f);
    accepted(&f);
    let a = analyze_source_acquisition_markers(&f.g.module, f.id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.births().iter().any(|p| {
        p.problems()
            .iter()
            .any(|s| s.contains("no earlier complete source projection receipt"))
    }));
}
#[test]
fn p3b2b15_source_release_needs_a_separate_movement_proof() {
    let mut f = raw::direct();
    let owner = f.owner;
    let borrowed = raw::projection(&mut f, owner);
    let retained = raw::retain(&mut f, borrowed);
    assert_eq!(f.retained.pop(), Some(retained));
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    b.append_instruction(
        f.entry,
        Instruction::Release { value: retained },
        &[],
        &[],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    raw::cleanup(&mut f);
    accepted(&f);
    let a = analyze_source_acquisition_markers(&f.g.module, f.id).unwrap();
    assert!(a.markers().is_empty());
    assert!(a.births().iter().any(|p| {
        p.problems()
            .iter()
            .any(|s| s.contains("instruction needs a separate marker movement proof"))
    }));
}
#[test]
fn p3b2b15_all_five_ancestor_tables_reference_without_second_issuance() {
    for mode in 0..5 {
        let mut f = raw::direct();
        match mode {
            0 => {}
            1 => {
                raw::constant(&mut f);
            }
            2 => {
                let x = raw::constant(&mut f);
                raw::add(&mut f, x);
            }
            3 => {
                let x = raw::constant(&mut f);
                f.g.module.functions[f.id].blocks[f.entry]
                    .instructions
                    .rotate_right(1);
                raw::add(&mut f, x);
            }
            4 => {
                let x = raw::constant(&mut f);
                raw::compare(&mut f, x);
            }
            _ => unreachable!(),
        };
        raw::cleanup(&mut f);
        accepted(&f);
        let a = analyze_source_acquisition_markers(&f.g.module, f.id).unwrap();
        assert!(a.markers().is_empty());
        let r = a
            .attempts()
            .iter()
            .filter_map(|a| a.receipt())
            .collect::<Vec<_>>();
        assert_eq!(r.len(), 2);
        assert!(r.iter().all(|r| matches!(
            (mode, r),
            (0, SourceAcquisitionMarkerReference::InitialParent(_))
                | (1, SourceAcquisitionMarkerReference::StationaryParent(_))
                | (2, SourceAcquisitionMarkerReference::ScalarParent(_))
                | (3, SourceAcquisitionMarkerReference::PreludeParent(_))
                | (4, SourceAcquisitionMarkerReference::ComparisonParent(_))
        )));
    }
}
#[test]
fn p3b2b15_old_report_and_missing_id_error_remain_exact() {
    let f = raw::after();
    let before = OwnershipValidator::validate_with_report(&f.g.module).unwrap();
    let a = analyze_source_acquisition_markers(&f.g.module, f.id).unwrap();
    assert_eq!(a.markers().len(), 2);
    let after = OwnershipValidator::validate_with_report(&f.g.module).unwrap();
    assert_eq!(before.function(f.id), after.function(f.id));
    let bad = LirFunctionId::from_u32(100000);
    let old = analyze_comparison_empty_markers(&f.g.module, bad)
        .err()
        .unwrap();
    let new = analyze_source_acquisition_markers(&f.g.module, bad)
        .err()
        .unwrap();
    assert_eq!(format!("{old:#}"), format!("{new:#}"));
    assert_eq!(
        new.to_string(),
        "P3B2B6CanonicalCarrierFrames: function is missing"
    );
    assert!(!a.runtime_custody_examined() && !a.loop_transport_examined());
}
#[test]
fn p3b2b15_nongroup_has_no_vacuous_acquisition_marker() {
    let mut f = raw::direct_shape(Shape::I64);
    let owner = f.owner;
    let p = raw::projection(&mut f, owner);
    raw::retain(&mut f, p);
    raw::cleanup(&mut f);
    accepted(&f);
    let a = analyze_source_acquisition_markers(&f.g.module, f.id).unwrap();
    assert!(a.births().is_empty() && a.markers().is_empty() && a.attempts().is_empty());
}
#[test]
fn p3b2b15_real_promotion_bridge_is_explicitly_outside_the_direct_domain() {
    let (f, _) = super::p3b2b14_raw_parent_controls::bridge();
    OwnershipValidator::validate(&f.g.module).unwrap();
    let a = analyze_source_acquisition_markers(&f.g.module, f.id).unwrap();
    assert!(a.markers().is_empty());
    assert!(!a.attempts().is_empty());
    assert!(a.attempts().iter().all(|p| p.receipt().is_none()));
    assert!(a.attempts().iter().any(|p| p.problems().iter().any(|s| {
        s.contains("real promotion movement needs its own ordered relation; direct-only proof")
    })));
}
