//! PROPOSED: optional actual constructor facts; raw controls use no new API.
use super::p3b2b16c_constructor_raw_controls::{build, valid};
use super::*;
use crate::lir::ownership_validator::{
    ConstructorComponentRole as Role, ConstructorPublicationState as State,
    analyze_constructor_source_publications as analyze,
};
use crate::lir::provenance::{CleanupAction as Action, OwnershipAtomOrigin, OwnershipAtomSource};

#[test]
fn constructor_both_actual_origins_keep_opposite_cuts() {
    let b = build(true);
    valid(&b);
    let a = analyze(&b.g.module, b.function).unwrap();
    assert!(a.problems().is_empty());
    let p = a.publications();
    assert_eq!(p.len(), 2);
    assert_eq!(
        (p[0].state(), p[1].state()),
        (State::RecordedEmptySource, State::RecordedOwnedSource)
    );
    assert_eq!((p[0].position(), p[1].position()), (Some(2), Some(0)));
    assert_ne!(p[0].layout(), p[1].layout());
    assert_ne!(p[0].instruction(), p[1].instruction());
    assert_ne!(p[0].tag(), p[1].tag());
    assert!(p.iter().all(|p| p.problems().is_empty()));
}
#[test]
fn constructor_reverse_origins_keep_actual_empty_cut() {
    let b = build(false);
    valid(&b);
    let a = analyze(&b.g.module, b.function).unwrap();
    let p = a.publications();
    assert_eq!(
        (p[0].state(), p[1].state()),
        (State::RecordedOwnedSource, State::RecordedEmptySource)
    );
    assert_eq!((p[0].position(), p[1].position()), (Some(0), Some(3)));
    assert_eq!(p[1].before_cleanup(), p[1].after_cleanup());
}
#[test]
fn constructor_full_before_residual_after_preserves_unrelated_retain() {
    let b = build(true);
    let a = analyze(&b.g.module, b.function).unwrap();
    let p = &a.publications()[1];
    let whole = p.whole_owner().unwrap().0;
    assert_eq!(
        p.before_cleanup(),
        vec![
            Action::ReleaseAtom(b.retained_atom),
            Action::ReleaseAtom(b.other_atom),
            Action::ReleaseAtom(b.input_atom)
        ]
    );
    assert_eq!(
        p.residual_cleanup().unwrap(),
        vec![
            Action::ReleaseAtom(b.retained_atom),
            Action::ReleaseAtom(b.other_atom)
        ]
    );
    assert_eq!(
        p.after_cleanup(),
        vec![
            Action::ReleaseAtom(b.retained_atom),
            Action::ReleaseAtom(b.other_atom),
            Action::ReleaseAtom(whole)
        ]
    );
    assert_eq!(a.final_cleanup().unwrap(), p.after_cleanup());
    assert!(p.active_roots_preserved());
}
#[test]
fn constructor_empty_has_no_runtime_owner_or_leaf() {
    let b = build(true);
    let a = analyze(&b.g.module, b.function).unwrap();
    let p = &a.publications()[0];
    assert_eq!(p.state(), State::RecordedEmptySource);
    assert!(p.whole_owner().is_none());
    assert!(p.owners().is_empty());
    assert_eq!(p.before_cleanup(), p.residual_cleanup().unwrap());
    assert_eq!(p.before_cleanup(), p.after_cleanup());
    assert!(!p.group_marker_issued());
    assert!(!p.runtime_custody_issued());
}
#[test]
fn constructor_canonical_active_leaf_binds_source_result_token_and_position() {
    let b = build(true);
    let a = analyze(&b.g.module, b.function).unwrap();
    let p = &a.publications()[1];
    let owners = p.owners();
    assert_eq!(owners.len(), 1);
    let o = &owners[0];
    assert_eq!(o.component(), 1);
    assert_eq!(o.atom(), b.input_atom);
    assert_eq!(o.position(), 0);
    let f = &b.g.module.functions[b.function];
    assert_eq!(o.source(), f.blocks[b.entry].params[2]);
    assert_eq!(o.result(), b.values[1][2]);
    assert!(
        matches!(f.ownership_provenance.atoms[o.atom()].origin,OwnershipAtomOrigin::Owned {token,..}if token==o.token())
    );
    assert_ne!(o.token(), p.whole_owner().unwrap().1);
}
#[test]
fn constructor_complete_components_include_unmanaged_and_all_inactive_lanes() {
    let b = build(true);
    let a = analyze(&b.g.module, b.function).unwrap();
    let p = &a.publications()[1];
    assert_eq!(
        p.components().iter().map(|c| c.role()).collect::<Vec<_>>(),
        vec![
            Role::Tag,
            Role::ActiveUnmanaged,
            Role::ActiveOwned,
            Role::Inactive
        ]
    );
    for (i, c) in p.components().iter().enumerate() {
        assert_eq!(c.index(), i);
        assert_eq!(c.result(), b.values[1][i]);
        assert_eq!(
            c.representation(),
            b.g.module.functions[b.function].values[c.result()].representation
        );
    }
    assert!(p.components()[1].source().is_some());
    assert!(p.components()[1].atom().is_none());
    assert!(p.components()[3].source().is_none());
    assert!(p.components()[3].atom().is_none());
}
#[test]
fn constructor_whole_source_is_actual_sum_construction_and_bundle() {
    let b = build(true);
    let a = analyze(&b.g.module, b.function).unwrap();
    let p = &a.publications()[1];
    let f = &b.g.module.functions[b.function];
    assert_eq!(p.bundle(), Some(b.bundles[1]));
    assert_eq!(p.instruction(), b.constructors[1]);
    assert_eq!(p.variant(), SumVariant::Left);
    assert!(
        matches!(f.ownership_provenance.atoms[p.whole_owner().unwrap().0].origin,OwnershipAtomOrigin::Owned {source:OwnershipAtomSource::SumConstruction {layout,variant:SumVariant::Left},..}if layout==b.layout)
    );
    assert_eq!(
        a.layout_for(1).unwrap(),
        &b.g.module.materialized_sum_layouts[b.layout]
    );
    assert!(a.layout_for(2).is_none());
}
#[test]
fn constructor_mutating_frame_view_cannot_change_facts() {
    let b = build(true);
    let a = analyze(&b.g.module, b.function).unwrap();
    let p = &a.publications()[1];
    let expected = p.after_cleanup();
    let mut view = p.after_cleanup();
    view.reverse();
    view.clear();
    assert_eq!(p.after_cleanup(), expected);
    assert_eq!(a.function(), b.function);
    assert_eq!(p.function(), b.function);
    assert_eq!(p.block(), b.entry);
}
#[test]
fn constructor_no_conditional_custody_or_loop_activation() {
    let b = build(true);
    let a = analyze(&b.g.module, b.function).unwrap();
    assert!(!a.conditional_transport_examined());
    assert!(!a.runtime_custody_examined());
    assert!(!a.loop_versions_examined());
    assert!(
        a.publications()
            .iter()
            .all(|p| !p.group_marker_issued() && !p.runtime_custody_issued())
    );
    valid(&b);
}
#[test]
fn constructor_missing_bundle_is_held_without_changing_legacy_acceptance() {
    let mut b = build(true);
    valid(&b);
    let bundle = &mut b.g.module.functions[b.function]
        .ownership_provenance
        .bundles[b.bundles[0]];
    bundle.values.clear();
    bundle.field_atoms.clear();
    // This particular metadata is legacy-accepted: the optional fact requires more.
    OwnershipValidator::validate(&b.g.module).unwrap();
    let a = analyze(&b.g.module, b.function).unwrap();
    let p = &a.publications()[0];
    assert_eq!(p.state(), State::Held);
    assert!(
        p.problems()
            .iter()
            .any(|p| p.contains("exact whole constructor bundle absent or ambiguous"))
    );
    assert!(p.position().is_none());
}
#[test]
fn constructor_wrong_inactive_ownership_retains_upstream_refusal() {
    let mut b = build(true);
    valid(&b);
    b.g.module.functions[b.function].values[b.values[1][3]].ownership = ValueOwnership::Trivial;
    let old = OwnershipValidator::validate(&b.g.module).unwrap_err();
    assert!(format!("{old:#}").contains("inactive materialized-sum result is not semantic poison"));
    let new = match analyze(&b.g.module, b.function) {
        Ok(_) => panic!("upstream poison refusal bypassed"),
        Err(e) => e,
    };
    assert_eq!(format!("{new:#}"), format!("{old:#}"));
}
#[test]
fn constructor_wrong_whole_token_source_retains_upstream_refusal() {
    // SOURCE: historical initial selector; actual legacy validator accepts this
    // token metadata. New optional owner facts must hold it, not reject LIR.
    let mut b = build(true);
    valid(&b);
    let f = &mut b.g.module.functions[b.function];
    let atom = f.values[b.values[1][0]].ownership_atom.expand().unwrap();
    let OwnershipAtomOrigin::Owned { token, .. } = f.ownership_provenance.atoms[atom].origin else {
        panic!()
    };
    f.ownership_provenance.tokens[token].source = OwnershipAtomSource::Retain;
    OwnershipValidator::validate(&b.g.module).unwrap();
    let a = analyze(&b.g.module, b.function).unwrap();
    let row = &a.publications()[1];
    assert_eq!(row.state(), State::Held);
    assert!(
        row.problems()
            .iter()
            .any(|s| s.contains("actual owner token/source differs"))
    );
}

#[test]
fn constructor_managed_empty_propagates_exact_existing_gate() {
    let b = super::p3b2b16c_constructor_raw_controls::build_with_empty_layout(true, true);
    let old = OwnershipValidator::validate(&b.g.module).unwrap_err();
    let new = match analyze(&b.g.module, b.function) {
        Ok(_) => panic!("existing gate bypassed"),
        Err(e) => e,
    };
    assert_eq!(format!("{new:#}"), format!("{old:#}"));
    assert!(matches!(
        new.downcast_ref::<crate::lir::provenance::ProvenanceError>(),
        Some(crate::lir::provenance::ProvenanceError::ManagedBundleHasNoAtom(_))
    ));
}

#[test]
fn constructor_two_real_owned_origins_keep_tokens_and_physical_positions() {
    let b = super::p3b2b16c_constructor_raw_controls::build_two_owned();
    valid(&b);
    let a = analyze(&b.g.module, b.function).unwrap();
    let p = a.publications();
    assert_eq!(p.len(), 2);
    assert!(
        p.iter()
            .all(|p| p.state() == State::RecordedOwnedSource && p.problems().is_empty())
    );
    assert_eq!(p[0].layout(), p[1].layout());
    assert_ne!(p[0].instruction(), p[1].instruction());
    assert_eq!((p[0].position(), p[1].position()), (Some(0), Some(2)));
    assert_ne!(p[0].whole_owner().unwrap().0, p[1].whole_owner().unwrap().0);
    assert_ne!(p[0].whole_owner().unwrap().1, p[1].whole_owner().unwrap().1);
    assert_eq!(p[1].after_cleanup().len(), 4);
    assert_eq!(p[1].residual_cleanup().unwrap().len(), 3);
}

#[test]
fn constructor_whole_token_alias_to_unrelated_live_owner_is_held() {
    let mut b = super::p3b2b16c_constructor_raw_controls::build_two_owned();
    valid(&b);
    let f = &mut b.g.module.functions[b.function];
    let first = f.values[b.values[0][0]].ownership_atom.expand().unwrap();
    let second = f.values[b.values[1][0]].ownership_atom.expand().unwrap();
    let OwnershipAtomOrigin::Owned {
        token: old_token, ..
    } = f.ownership_provenance.atoms[first].origin
    else {
        panic!()
    };
    let OwnershipAtomOrigin::Owned { token: _, source } =
        f.ownership_provenance.atoms[second].origin
    else {
        panic!()
    };
    f.ownership_provenance.atoms[second].origin = OwnershipAtomOrigin::Owned {
        token: old_token,
        source,
    };
    OwnershipValidator::validate(&b.g.module).unwrap();
    let a = analyze(&b.g.module, b.function).unwrap();
    let p = &a.publications()[1];
    assert_eq!(p.state(), State::Held);
    assert!(
        p.problems()
            .iter()
            .any(|p| p.contains("whole token already live before publication"))
    );
    assert!(p.position().is_none());
}
