//! SOURCE: K2 producer-shaped single-entry same-layout observations.
//! Both live constructor parent and every unrelated owner remain in their real
//! physical frame through the terminal. No edge, join, Case or transport added.
use super::p3b2b16c_constructor_raw_controls::{self as raw, Built};
use super::*;
use crate::lir::ownership_validator::{
    ConstructorPublicationState as State, MixedConstructorSourceOrder as Order,
    analyze_mixed_constructor_origins as analyze,
};
use crate::lir::provenance::{
    CleanupAction as Action, OwnershipAtomOrigin, OwnershipAtomSource, ProvenanceError,
};

fn built(empty_first: bool) -> Built {
    raw::build_with_empty_layout(empty_first, true)
}
fn gate(b: &Built) -> String {
    let e = crate::lir::validator::LirValidator::validate(&b.g.module).unwrap_err();
    assert!(
        matches!(
            e.downcast_ref::<ProvenanceError>(),
            Some(ProvenanceError::ManagedBundleHasNoAtom(_))
        ),
        "{e:#}"
    );
    format!("{e:#}")
}
#[test]
fn k2_owned_then_empty_same_layout_keeps_actual_births_and_cuts() {
    let b = built(false);
    gate(&b);
    let a = analyze(&b.g.module, b.function).unwrap();
    assert_eq!(a.function(), b.function);
    assert_eq!(a.pair_count(), 1);
    assert_eq!(a.known_empty_marker_count(), 1);
    assert!(a.unavailable().is_empty());
    let p = a.pair(0).unwrap();
    assert_eq!(p.source_order(), Order::OwnedThenEmpty);
    assert_eq!(
        (p.owned_instruction_ordinal(), p.empty_instruction_ordinal()),
        (1, 3)
    );
    assert_eq!((p.owned_cut_at_birth(), p.empty_cut_at_birth()), (0, 3));
    assert_eq!(p.owned_source().instruction(), b.constructors[0]);
    assert_eq!(p.empty_source().instruction(), b.constructors[1]);
    assert_eq!(p.owned_source().layout(), b.layout);
    assert_eq!(p.empty_source().layout(), b.layout);
    assert_eq!(p.marker().layout(), b.layout);
    println!(
        "SOURCE owned-before-empty; same managed layout; actual source cuts0/3; no order commuted"
    );
}
#[test]
fn k2_empty_then_owned_keeps_empty_cut_and_distinguishes_birth_chronology() {
    let b = built(true);
    gate(&b);
    let a = analyze(&b.g.module, b.function).unwrap();
    let p = a.pair(0).unwrap();
    assert_eq!(p.source_order(), Order::EmptyThenOwned);
    assert_eq!(
        (p.owned_instruction_ordinal(), p.empty_instruction_ordinal()),
        (3, 1)
    );
    assert_eq!((p.owned_cut_at_birth(), p.empty_cut_at_birth()), (0, 2));
    // SOURCE: a later parent replaces its earlier payload obligation at0;
    // chronological order must never be inferred by sorting cut integers.
    assert!(p.owned_instruction_ordinal() > p.empty_instruction_ordinal());
    assert!(p.owned_cut_at_birth() < p.empty_cut_at_birth());
    assert_eq!(p.marker().instruction(), b.constructors[0]);
    assert_eq!(p.marker().bundle(), b.bundles[0]);
    println!(
        "SOURCE empty-before-owned; empty cut2 stays at its own birth snapshot, owned replacement cut0"
    );
}
#[test]
fn k2_both_orders_bind_complete_tuples_real_parent_token_and_leaf_recipe() {
    for first in [false, true] {
        let b = built(first);
        let a = analyze(&b.g.module, b.function).unwrap();
        let p = a.pair(0).unwrap();
        let owned = usize::from(first);
        let empty = usize::from(!first);
        assert_eq!(p.owned_source().state(), State::RecordedOwnedSource);
        assert_eq!(p.empty_source().state(), State::RecordedEmptySource);
        assert_eq!(p.owned_source().bundle(), Some(b.bundles[owned]));
        assert_eq!(p.empty_source().bundle(), Some(b.bundles[empty]));
        assert_eq!(p.marker().values(), b.values[empty]);
        assert_eq!(
            p.owned_source()
                .components()
                .iter()
                .map(|c| c.result())
                .collect::<Vec<_>>(),
            b.values[owned]
        );
        let (parent, token) = p.owned_source().whole_owner().unwrap();
        let leaves = p.owned_source().owners();
        assert_eq!(leaves.len(), 1);
        assert_eq!(leaves[0].atom(), b.input_atom);
        assert_ne!(leaves[0].atom(), parent);
        assert_ne!(leaves[0].token(), token);
        assert_eq!(leaves[0].position(), 0);
        let f = &b.g.module.functions[b.function];
        assert!(
            matches!(f.ownership_provenance.atoms[parent].origin,OwnershipAtomOrigin::Owned{token:actual,source:OwnershipAtomSource::SumConstruction{layout,variant:SumVariant::Left}}if actual==token&&layout==b.layout)
        );
        assert!(p.empty_source().whole_owner().is_none());
        assert!(p.empty_source().owners().is_empty());
    }
}
#[test]
fn k2_owned_first_preserves_unrelated_retained_owner_in_complete_frames() {
    let b = built(false);
    let a = analyze(&b.g.module, b.function).unwrap();
    let p = a.pair(0).unwrap();
    let s = p.owned_source().whole_owner().unwrap().0;
    assert_eq!(
        p.owned_source().before_cleanup(),
        vec![
            Action::ReleaseAtom(b.other_atom),
            Action::ReleaseAtom(b.input_atom)
        ]
    );
    assert_eq!(
        p.owned_source().residual_cleanup().unwrap(),
        vec![Action::ReleaseAtom(b.other_atom)]
    );
    assert_eq!(
        p.owned_source().after_cleanup(),
        vec![Action::ReleaseAtom(b.other_atom), Action::ReleaseAtom(s)]
    );
    assert_eq!(
        p.empty_source().before_cleanup(),
        vec![
            Action::ReleaseAtom(b.retained_atom),
            Action::ReleaseAtom(b.other_atom),
            Action::ReleaseAtom(s)
        ]
    );
    assert_eq!(
        p.empty_source().before_cleanup(),
        p.empty_source().after_cleanup()
    );
    assert_eq!(a.final_cleanup().unwrap(), p.empty_source().after_cleanup());
}
#[test]
fn k2_empty_first_preserves_early_zero_width_snapshot_and_later_replacement() {
    let b = built(true);
    let a = analyze(&b.g.module, b.function).unwrap();
    let p = a.pair(0).unwrap();
    let s = p.owned_source().whole_owner().unwrap().0;
    assert_eq!(
        p.empty_source().before_cleanup(),
        vec![
            Action::ReleaseAtom(b.other_atom),
            Action::ReleaseAtom(b.input_atom)
        ]
    );
    assert_eq!(
        p.empty_source().before_cleanup(),
        p.empty_source().after_cleanup()
    );
    assert_eq!(
        p.owned_source().before_cleanup(),
        vec![
            Action::ReleaseAtom(b.retained_atom),
            Action::ReleaseAtom(b.other_atom),
            Action::ReleaseAtom(b.input_atom)
        ]
    );
    assert_eq!(
        p.owned_source().residual_cleanup().unwrap(),
        vec![
            Action::ReleaseAtom(b.retained_atom),
            Action::ReleaseAtom(b.other_atom)
        ]
    );
    assert_eq!(
        p.owned_source().after_cleanup(),
        vec![
            Action::ReleaseAtom(b.retained_atom),
            Action::ReleaseAtom(b.other_atom),
            Action::ReleaseAtom(s)
        ]
    );
    assert_eq!(p.marker().position(), 2);
    assert_eq!(a.final_cleanup().unwrap(), p.owned_source().after_cleanup());
}
#[test]
fn k2_marker_adds_no_owner_token_or_cleanup_and_preserves_all_source_roots() {
    for first in [false, true] {
        let b = built(first);
        let f = &b.g.module.functions[b.function];
        let counts = (
            f.ownership_provenance.atoms.len(),
            f.ownership_provenance.tokens.len(),
        );
        let a = analyze(&b.g.module, b.function).unwrap();
        let p = a.pair(0).unwrap();
        assert_eq!(
            counts,
            (
                f.ownership_provenance.atoms.len(),
                f.ownership_provenance.tokens.len()
            )
        );
        assert_eq!(
            p.empty_source().before_cleanup(),
            p.empty_source().after_cleanup()
        );
        assert!(p.empty_source().active_roots_preserved());
        assert!(p.owned_source().active_roots_preserved());
        assert!(!a.join_examined());
        assert!(!a.marker_transport_examined());
        assert!(!a.runtime_custody_issued());
        assert_eq!(f.blocks.len(), 1);
        assert!(f.blocks[b.entry].terminator.is_some());
    }
}
#[test]
fn k2_both_orders_keep_exact_ordinary_validation_interpreter_and_storage_gate() {
    for first in [false, true] {
        let b = built(first);
        let old = gate(&b);
        let a = analyze(&b.g.module, b.function).unwrap();
        assert!(matches!(
            a.ordinary_validation_refuses(),
            Some(ProvenanceError::ManagedBundleHasNoAtom(_))
        ));
        drop(a);
        assert_eq!(gate(&b), old);
        let e = OwnershipValidator::validate(&b.g.module).unwrap_err();
        assert_eq!(format!("{e:#}"), old);
        let e = match crate::lir::interpreter::Interpreter::validate(&b.g.module) {
            Ok(_) => panic!("ordinary admission"),
            Err(e) => e,
        };
        assert_eq!(
            e,
            format!("LIR validation failed before interpretation: {old}")
        );
        let e =
            crate::lir::validated::OwnershipValidatedLirModule::validate(b.g.module).unwrap_err();
        assert_eq!(format!("{e:#}"), old);
    }
}
#[test]
fn k2_different_layout_trivial_empty_source_is_unavailable_not_a_mixed_pair() {
    let b = raw::build(false);
    raw::valid(&b);
    let a = analyze(&b.g.module, b.function).unwrap();
    assert_ne!(a.publications()[0].layout(), a.publications()[1].layout());
    assert_eq!(a.known_empty_marker_count(), 0);
    assert_eq!(a.pair_count(), 0);
    assert_eq!(
        a.unavailable(),
        ["K2Unavailable: no direct known-empty managed construction".to_string()]
    );
    assert!(a.ordinary_validation_refuses().is_none());
}
#[test]
fn k2_held_same_layout_owned_origin_cannot_be_paired_with_a_real_empty_marker() {
    let mut b = built(false);
    let before = analyze(&b.g.module, b.function).unwrap();
    assert_eq!(before.pair_count(), 1);
    drop(before);
    let f = &mut b.g.module.functions[b.function];
    let parent = f.ownership_provenance.bundles[b.bundles[0]]
        .ownership_atom
        .expand()
        .unwrap();
    let OwnershipAtomOrigin::Owned { token, .. } = f.ownership_provenance.atoms[parent].origin
    else {
        panic!()
    };
    let source = OwnershipAtomSource::SumConstruction {
        layout: b.layout,
        variant: SumVariant::Right,
    };
    f.ownership_provenance.atoms[parent].origin = OwnershipAtomOrigin::Owned { token, source };
    f.ownership_provenance.tokens[token].source = source;
    let a = analyze(&b.g.module, b.function).unwrap();
    assert_eq!(a.known_empty_marker_count(), 1);
    assert_eq!(a.pair_count(), 0);
    assert_eq!(a.publications()[0].state(), State::Held);
    assert_eq!(
        a.publications()[0].problems(),
        ["P3ConstructorSource: actual construction whole owner/token/origin differs".to_string()]
    );
    assert!(a.unavailable()[0].contains("no same-layout recorded-owned source"));
    println!(
        "SOURCE real K1empty marker retained, mismatched owned origin Held; no pair or invented owner proof"
    );
}
#[test]
fn k2_malformed_inactive_lane_propagates_exact_upstream_missing_atom_reason() {
    let mut b = built(true);
    let a = analyze(&b.g.module, b.function).unwrap();
    assert_eq!(a.pair_count(), 1);
    drop(a);
    b.g.module.functions[b.function].values[b.values[0][1]].ownership = ValueOwnership::Trivial;
    let old = gate(&b);
    let e = match analyze(&b.g.module, b.function) {
        Ok(_) => panic!("malformed empty origin paired"),
        Err(e) => e,
    };
    assert_eq!(format!("{e:#}"), old);
}
#[test]
fn k2_two_real_owned_sources_without_known_empty_remain_ordinary_and_unavailable() {
    let b = raw::build_two_owned();
    raw::valid(&b);
    let a = analyze(&b.g.module, b.function).unwrap();
    assert_eq!(
        a.publications()
            .iter()
            .filter(|p| p.state() == State::RecordedOwnedSource)
            .count(),
        2
    );
    assert_eq!(a.pair_count(), 0);
    assert_eq!(a.known_empty_marker_count(), 0);
    assert!(!a.unavailable().is_empty());
    assert!(a.ordinary_validation_refuses().is_none());
}
#[test]
fn k2_repeated_views_are_same_birth_facts_and_mutating_cleanup_copies_changes_nothing() {
    let b = built(true);
    let a = analyze(&b.g.module, b.function).unwrap();
    let p = a.pair(0).unwrap();
    let q = a.pair(0).unwrap();
    assert_eq!(p.marker().bundle(), q.marker().bundle());
    assert_eq!(p.marker().instruction(), q.marker().instruction());
    assert_eq!(p.owned_cut_at_birth(), q.owned_cut_at_birth());
    let expected = p.owned_source().after_cleanup();
    let mut copy = p.owned_source().after_cleanup();
    copy.clear();
    assert_eq!(q.owned_source().after_cleanup(), expected);
    assert!(a.pair(1).is_none());
    assert!(a.pair(usize::MAX).is_none());
    assert_eq!(a.pair_count(), 1);
}
