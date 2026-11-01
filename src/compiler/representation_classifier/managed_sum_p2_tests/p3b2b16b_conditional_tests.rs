//! PROPOSED: actual source origins/cuts; mixed kernel models stay separate.
use super::p3b2b16b_raw_parent_controls as raw;
use super::*;
use crate::lir::ownership_validator::analyze_conditional_cut_relations;
#[test]
fn p3b2b16b_same_cut_binds_both_real_origins_and_all_parallel_edges() {
    let f = raw::build(false);
    OwnershipValidator::validate(&f.g.module).unwrap();
    let a = analyze_conditional_cut_relations(&f.g.module, f.id).unwrap();
    let rows = a
        .attempts()
        .iter()
        .filter(|x| x.relation().is_some())
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 1);
    let x = rows[0];
    assert_eq!(x.incoming().len(), 3);
    let mut keys = x
        .incoming()
        .iter()
        .map(|i| i.source().key())
        .collect::<Vec<_>>();
    keys.dedup();
    assert!(keys.len() >= 2);
    assert_eq!(
        x.incoming()
            .iter()
            .map(|i| i.transport().original().successor_ordinal)
            .collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
    let r = x.relation().unwrap();
    assert_eq!(r.origins().len(), 6);
    for variant in [SumVariant::Left, SumVariant::Right] {
        assert_eq!(r.alternative(variant).group_position(), Some(2));
        assert!(r.alternative(variant).group_owners().is_empty());
        assert_eq!(r.alternative(variant).residual_cleanup().len(), 3);
    }
}
#[test]
fn p3b2b16b_opposite_real_birth_cuts_are_recorded_without_commuting() {
    let f = raw::build(true);
    OwnershipValidator::validate(&f.g.module).unwrap();
    let a = analyze_conditional_cut_relations(&f.g.module, f.id).unwrap();
    let x = a
        .attempts()
        .iter()
        .find(|x| x.incoming().len() == 3)
        .unwrap();
    assert!(x.relation().is_none());
    assert!(
        x.problems()
            .iter()
            .any(|s| s.contains("actual cut differs"))
    );
    assert_eq!(
        x.incoming()
            .iter()
            .map(|i| i.source().position())
            .collect::<Vec<_>>(),
        vec![1, 2, 1]
    );
    assert_eq!(
        x.incoming()
            .iter()
            .map(|i| i.transport().destination_cut())
            .collect::<Vec<_>>(),
        vec![1, 2, 1]
    );
    assert_ne!(
        x.incoming()[0].source().key(),
        x.incoming()[1].source().key()
    );
    assert_eq!(
        x.incoming()[0].transport().destination_cleanup(),
        x.incoming()[1].transport().destination_cleanup()
    );
}
#[test]
fn p3b2b16b_first_origin_replays_the_other_actual_group_birth() {
    let f = raw::build(false);
    let a = analyze_conditional_cut_relations(&f.g.module, f.id).unwrap();
    let x = a
        .attempts()
        .iter()
        .find(|x| x.relation().is_some())
        .unwrap();
    assert!(
        x.incoming()[0]
            .source()
            .instructions()
            .contains(&f.calls[1])
    );
    for i in x.incoming() {
        assert_eq!(
            i.source()
                .cleanup(i.source().instructions().len())
                .unwrap()
                .len(),
            2
        );
        assert_eq!(i.transport().steps().len(), 1);
    }
}
#[test]
fn p3b2b16b_parent_same_birth_limit_is_not_rewritten() {
    let f = raw::build(false);
    let a = analyze_conditional_cut_relations(&f.g.module, f.id).unwrap();
    assert!(a.source().relations().is_empty());
    assert!(a.attempts().iter().any(|x| x.relation().is_some()));
    assert!(
        !a.mixed_issuers_examined()
            && !a.runtime_custody_examined()
            && !a.loop_transport_examined()
    );
}
#[test]
fn p3b2b16b_old_report_and_acceptance_are_unchanged() {
    let f = raw::build(true);
    let before = OwnershipValidator::validate_with_report(&f.g.module).unwrap();
    let _a = analyze_conditional_cut_relations(&f.g.module, f.id).unwrap();
    let after = OwnershipValidator::validate_with_report(&f.g.module).unwrap();
    assert_eq!(before.function(f.id), after.function(f.id));
}
#[test]
fn p3b2b16b_direct_source_receipt_has_a_complete_two_case_map() {
    let f = super::p3b2b15_raw_parent_controls::after();
    OwnershipValidator::validate(&f.g.module).unwrap();
    let a = analyze_conditional_cut_relations(&f.g.module, f.id).unwrap();
    let x = a
        .attempts()
        .iter()
        .find(|x| x.relation().is_some())
        .unwrap();
    assert_eq!(x.incoming().len(), 1);
    assert!(x.incoming()[0].transport().steps().is_empty());
    assert_eq!(x.relation().unwrap().origins().len(), 2);
}
#[test]
fn p3b2b16b_missing_id_error_remains_the_parent_error() {
    let f = raw::build(false);
    let id = LirFunctionId::from_u32(999999);
    let old = crate::lir::ownership_validator::analyze_promotion_cut_relations(&f.g.module, id)
        .err()
        .unwrap()
        .to_string();
    let new = analyze_conditional_cut_relations(&f.g.module, id)
        .err()
        .unwrap()
        .to_string();
    assert_eq!(old, new);
}
#[test]
fn p3b2b16b_nongroup_has_no_vacuous_conditional_relation() {
    let mut f = super::p3b2b15_raw_parent_controls::direct_shape(Shape::I64);
    super::p3b2b15_raw_parent_controls::cleanup(&mut f);
    OwnershipValidator::validate(&f.g.module).unwrap();
    let a = analyze_conditional_cut_relations(&f.g.module, f.id).unwrap();
    assert!(a.attempts().is_empty());
}
