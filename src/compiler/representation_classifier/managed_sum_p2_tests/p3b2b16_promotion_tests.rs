//! PROPOSED: checked ordered real-promotion cut relations; no activation.
use super::p3b2b16_raw_parent_controls as raw;
use super::*;
use crate::lir::ownership_validator::{
    CanonicalCarrierFrameStatus, analyze_promotion_cut_relations,
    analyze_source_acquisition_markers,
};
#[test]
fn p3b2b16_actual_bridge_records_both_empty_variants_without_an_owner() {
    let (f, via) = raw::single();
    OwnershipValidator::validate(&f.g.module).unwrap();
    let a = analyze_promotion_cut_relations(&f.g.module, f.id).unwrap();
    assert_eq!(a.relations().len(), 2);
    assert_eq!(a.attempts().len(), 2);
    for (r, variant) in a
        .relations()
        .iter()
        .zip([SumVariant::Left, SumVariant::Right])
    {
        assert_eq!(r.variant(), variant);
        assert_eq!(r.key().function(), f.id);
        let p = &r.incoming()[0];
        assert_eq!(r.incoming().len(), 1);
        assert_eq!(p.original().source, f.entry);
        assert_eq!(p.original().successor_ordinal, 0);
        assert_eq!(p.source_cut(), 1);
        assert_eq!(p.destination_cut(), 1);
        assert_eq!(p.source_cleanup().len(), 1);
        assert_eq!(p.destination_cleanup().len(), 2);
        assert_eq!(p.steps().len(), 1);
        assert_eq!(
            p.steps()[0].instruction(),
            f.g.module.functions[f.id].blocks[via].instructions[0]
        );
        assert_eq!(p.steps()[0].before_cleanup(), p.source_cleanup());
        assert_eq!(p.steps()[0].after_cleanup().len(), 2);
        assert_eq!(p.source_prefix_cleanup(), p.destination_prefix_cleanup());
    }
}
#[test]
fn p3b2b16_parallel_ordinals_require_all_three_real_incoming_relations() {
    let f = raw::parallel();
    OwnershipValidator::validate(&f.g.module).unwrap();
    let a = analyze_promotion_cut_relations(&f.g.module, f.id).unwrap();
    assert_eq!(a.relations().len(), 6);
    for r in a.relations() {
        assert_eq!(r.incoming().len(), 3);
        assert_eq!(
            r.incoming()
                .iter()
                .map(|p| p.original().successor_ordinal)
                .collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
        assert!(
            r.incoming()
                .iter()
                .all(|p| p.steps().len() == 1 && p.destination_cut() == 1)
        );
        assert!(
            r.incoming()
                .iter()
                .all(|p| p.destination_cleanup() == r.incoming()[0].destination_cleanup())
        );
        assert_ne!(
            r.incoming()[0].steps()[0].atom(),
            r.incoming()[1].steps()[0].atom()
        );
    }
}
#[test]
fn p3b2b16_ordinary_scalar_suffix_does_not_move_the_cut() {
    let (mut f, _) = raw::single();
    let entry = f.entry;
    super::p3b2b14_raw_parent_controls::constant(&mut f, entry);
    OwnershipValidator::validate(&f.g.module).unwrap();
    let a = analyze_promotion_cut_relations(&f.g.module, f.id).unwrap();
    assert_eq!(a.relations().len(), 2);
    assert!(
        a.relations()
            .iter()
            .all(|r| r.incoming()[0].source_cut() == 1)
    );
}
#[test]
fn p3b2b16_ordinary_comparison_suffix_keeps_its_source_role() {
    let (mut f, _) = raw::single();
    let entry = f.entry;
    let x = super::p3b2b14_raw_parent_controls::constant(&mut f, entry);
    super::p3b2b14_raw_parent_controls::compare(&mut f, entry, x, x);
    OwnershipValidator::validate(&f.g.module).unwrap();
    let a = analyze_promotion_cut_relations(&f.g.module, f.id).unwrap();
    assert_eq!(a.relations().len(), 2);
    assert!(!a.conditional_custody_examined() && !a.opposite_births_examined());
}
#[test]
fn p3b2b16_old_report_is_preserved_around_optional_analysis() {
    let (f, _) = raw::single();
    let before = OwnershipValidator::validate_with_report(&f.g.module).unwrap();
    let a = analyze_promotion_cut_relations(&f.g.module, f.id).unwrap();
    assert_eq!(a.relations().len(), 2);
    let after = OwnershipValidator::validate_with_report(&f.g.module).unwrap();
    assert_eq!(before.function(f.id), after.function(f.id));
}
#[test]
fn p3b2b16_b15_direct_only_hold_is_retained_inside_the_new_report() {
    let (f, _) = raw::single();
    let old = analyze_source_acquisition_markers(&f.g.module, f.id).unwrap();
    let a = analyze_promotion_cut_relations(&f.g.module, f.id).unwrap();
    assert_eq!(a.source().attempts().len(), old.attempts().len());
    assert!(a.source().markers().is_empty());
    assert!(a.source().attempts().iter().all(|x| x.receipt().is_none()));
    assert!(
        a.source()
            .attempts()
            .iter()
            .any(|x| x.problems().iter().any(|s| s.contains("direct-only proof")))
    );
    assert_eq!(a.relations().len(), 2);
    assert!(!a.runtime_custody_examined() && !a.loop_transport_examined());
}
#[test]
fn p3b2b16_direct_parent_receipts_are_not_reissued() {
    let f = super::p3b2b15_raw_parent_controls::after();
    OwnershipValidator::validate(&f.g.module).unwrap();
    let a = analyze_promotion_cut_relations(&f.g.module, f.id).unwrap();
    assert!(a.relations().is_empty() && a.attempts().is_empty());
    assert_eq!(a.source().markers().len(), 2);
}
#[test]
fn p3b2b16_changed_trampoline_origin_still_comes_from_the_old_provider() {
    let (mut f, via) = raw::single();
    f.g.module.functions[f.id].blocks[via].origin =
        crate::lir::function::BlockOrigin::OwnershipTrampoline {
            original_edge: crate::lir::provenance::CfgEdgeId {
                source: f.entry,
                successor_ordinal: 1,
            },
            destination: f.destination,
        };
    assert!(OwnershipValidator::validate(&f.g.module).is_err());
    assert!(analyze_promotion_cut_relations(&f.g.module, f.id).is_err());
}
#[test]
fn p3b2b16_scalar_in_trampoline_does_not_extend_t2() {
    let (mut f, via) = raw::single();
    super::p3b2b14_raw_parent_controls::constant(&mut f, via);
    assert!(OwnershipValidator::validate(&f.g.module).is_err());
    let a = analyze_promotion_cut_relations(&f.g.module, f.id).unwrap();
    assert!(a.relations().is_empty());
    let frames = a
        .source()
        .source()
        .source()
        .source()
        .source()
        .source()
        .source()
        .source()
        .source()
        .source();
    assert_eq!(
        frames.status(),
        CanonicalCarrierFrameStatus::ExistingOwnershipRejected
    );
}
#[test]
fn p3b2b16_unknown_function_error_is_the_unchanged_parent_error() {
    let (f, _) = raw::single();
    let missing = LirFunctionId::from_u32(999_999);
    let old = analyze_source_acquisition_markers(&f.g.module, missing)
        .err()
        .unwrap()
        .to_string();
    let new = analyze_promotion_cut_relations(&f.g.module, missing)
        .err()
        .unwrap()
        .to_string();
    assert_eq!(old, new);
}
