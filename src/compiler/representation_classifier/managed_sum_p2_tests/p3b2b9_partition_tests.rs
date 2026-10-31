//! PROPOSED / NOT RUN: actual API wiring with trivial/blocked group metadata.
use super::*;
use crate::lir::ownership_validator::{
    SourceGroupPartitionState, SourceOwnerRelation, SourcePartitionCandidateState,
    SourcePublicationPartitionState, SourceSelectionRelation, analyze_source_birth_acquisitions,
    analyze_source_owner_partitions,
};

fn direct(shape: Shape) -> (Group, LirFunctionId) {
    let mut g = group(shape);
    let (id, _, _) = super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
    (g, id)
}
#[test]
fn p3b2b9_all_source_acquisitions_and_both_variants_remain_present() {
    let (g, id) = direct(sum(Shape::I64, Shape::I64));
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_source_owner_partitions(&g.module, id).unwrap();
    assert_eq!(a.candidates().len(), a.source().acquisitions().len());
    assert_eq!(a.groups().len(), a.source().births().len());
    let mut seen = vec![false; a.source().acquisitions().len()];
    for group in a.groups() {
        for variant in [SumVariant::Left, SumVariant::Right] {
            assert!(
                group
                    .candidates()
                    .iter()
                    .any(|&c| a.candidates()[c].variant() == variant)
            );
        }
        for &c in group.candidates() {
            let row = &a.candidates()[c];
            assert_eq!(row.birth(), group.birth());
            assert!(!seen[row.acquisition()]);
            seen[row.acquisition()] = true;
        }
    }
    assert!(seen.iter().all(|item| *item));
}
#[test]
fn p3b2b9_empty_symbolic_variants_do_not_manufacture_ownership_markers() {
    let (g, id) = direct(sum(Shape::I64, Shape::I64));
    let a = analyze_source_owner_partitions(&g.module, id).unwrap();
    assert!(a.candidates().iter().all(|c| c.state()
        == SourcePartitionCandidateState::EmptyMarkerRequired
        && c.owners().is_empty()));
    assert!(
        a.groups()
            .iter()
            .all(|g| g.state() == SourceGroupPartitionState::EmptyMarkerRequired)
    );
    assert!(
        a.publications()
            .iter()
            .all(|p| p.state() == SourcePublicationPartitionState::EmptyMarkerRequired)
    );
    assert!(a.comparisons().iter().any(|p| p.selection()
        == SourceSelectionRelation::MutuallyExclusiveVariants
        && p.owners() == SourceOwnerRelation::EmptyMarkerRequired));
}
#[test]
fn p3b2b9_all_candidate_pairs_have_exactly_one_comparison() {
    let (g, id) = direct(Shape::Product(vec![
        sum(Shape::I64, Shape::Unit),
        sum(Shape::I64, Shape::Unit),
    ]));
    let a = analyze_source_owner_partitions(&g.module, id).unwrap();
    let n = a.candidates().len();
    assert_eq!(a.comparisons().len(), n * (n - 1) / 2);
    for first in 0..n {
        for second in first + 1..n {
            assert_eq!(
                a.comparisons()
                    .iter()
                    .filter(|c| c.first() == first && c.second() == second)
                    .count(),
                1
            );
        }
    }
}
#[test]
fn p3b2b9_product_groups_keep_independent_predicates_at_shared_publication() {
    let (g, id) = direct(Shape::Product(vec![
        sum(Shape::I64, Shape::Unit),
        sum(Shape::I64, Shape::Unit),
    ]));
    let a = analyze_source_owner_partitions(&g.module, id).unwrap();
    assert_eq!(a.groups().len(), 4);
    assert_eq!(a.publications().len(), 2);
    assert!(a.publications().iter().all(|p| p.groups().len() == 2));
    assert!(
        a.comparisons()
            .iter()
            .any(|p| p.selection() == SourceSelectionRelation::DistinctGroupsSamePublication)
    );
    for row in a.comparisons() {
        if a.candidates()[row.first()].birth() != a.candidates()[row.second()].birth() {
            assert_ne!(
                row.selection(),
                SourceSelectionRelation::MutuallyExclusiveVariants
            );
        }
    }
}
#[test]
fn p3b2b9_entry_and_call_are_distinct_publications_without_dynamic_relation() {
    let (g, id) = direct(sum(Shape::I64, Shape::I64));
    let a = analyze_source_owner_partitions(&g.module, id).unwrap();
    assert!(
        a.comparisons()
            .iter()
            .any(|p| p.selection() == SourceSelectionRelation::DifferentPublications)
    );
    assert!(!a.runtime_instances_examined() && !a.conditional_custody_examined());
}
#[test]
fn p3b2b9_trampoline_retains_entire_old_report_and_source_analysis() {
    // SOURCE: card0088 decision2/T1-T4: actual Retain/promotion and original-owner forwarding; no new compiler allowance.
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, _, destination, _, _, _) = super::p3b2b5_raw_parent_controls::trampoline(&mut g);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut g, id, destination);
    let before = OwnershipValidator::validate_with_report(&g.module).unwrap();
    let a = analyze_source_owner_partitions(&g.module, id).unwrap();
    assert_eq!(
        a.source().source().source().existing_report(),
        before.function(id)
    );
    let after = OwnershipValidator::validate_with_report(&g.module).unwrap();
    assert_eq!(before.function(id), after.function(id));
}
#[test]
fn p3b2b9_no_transport_function_still_retains_original_source_partitions() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, _, _) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_source_owner_partitions(&g.module, id).unwrap();
    assert!(a.source().source().paths().is_empty());
    assert_eq!(a.groups().len(), 2);
    assert_eq!(a.publications().len(), 2);
}
#[test]
fn p3b2b9_legacy_mixed_refusal_cannot_become_partition_authority() {
    let (g, id) = direct(sum(Shape::F, Shape::I64));
    let a = analyze_source_owner_partitions(&g.module, id).unwrap();
    assert!(!a.groups().is_empty());
    assert!(a.publications().is_empty());
    assert!(a.candidates().iter().all(|c| c.state()
        != SourcePartitionCandidateState::OrdinaryOwnersRecorded
        && !c.declaration_bound()));
    assert!(
        a.groups()
            .iter()
            .all(|g| g.state() == SourceGroupPartitionState::Unexamined)
    );
}
#[test]
fn p3b2b9_loop_does_not_turn_static_partition_into_live_instance_identity() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, destination, parameters) =
        super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
    g.module.functions[id].blocks[destination]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: destination,
        args: parameters.into_iter().collect(),
    };
    let a = analyze_source_owner_partitions(&g.module, id).unwrap();
    assert_eq!(a.groups().len(), a.source().births().len());
    assert!(!a.runtime_instances_examined());
    assert!(
        a.groups()
            .iter()
            .all(|g| g.state() == SourceGroupPartitionState::EmptyMarkerRequired)
    );
}
#[test]
fn p3b2b9_nongroup_function_has_no_vacuous_group_certificate() {
    let mut g = group(Shape::I64);
    let (id, _, _) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    let a = analyze_source_owner_partitions(&g.module, id).unwrap();
    assert!(
        a.groups().is_empty()
            && a.candidates().is_empty()
            && a.comparisons().is_empty()
            && a.publications().is_empty()
    );
    assert!(!a.runtime_instances_examined() && !a.conditional_custody_examined());
}
#[test]
fn p3b2b9_missing_function_preserves_exact_parent_failure() {
    let g = group(sum(Shape::I64, Shape::I64));
    let id = LirFunctionId::from_u32(100000);
    let old = analyze_source_birth_acquisitions(&g.module, id)
        .err()
        .unwrap();
    let new = analyze_source_owner_partitions(&g.module, id)
        .err()
        .unwrap();
    assert_eq!(format!("{old:#}"), format!("{new:#}"));
    assert_eq!(
        new.to_string(),
        "P3B2B6CanonicalCarrierFrames: function is missing"
    );
}
