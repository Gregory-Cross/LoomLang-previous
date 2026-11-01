//! PROPOSED: real source Switch arms and whole authoritative Retain tuples.
use super::*;
use crate::lir::provenance::EdgeOwnershipAction;

pub(super) fn build(foreign_tag: bool) -> super::p3b2b16b_raw_parent_controls::Built {
    let mut f = super::p3b2b16b_raw_parent_controls::build(false);
    let function = &mut f.g.module.functions[f.id];
    let source_bundle = function
        .ownership_provenance
        .edge_plans
        .iter()
        .find(|p| p.edge.source == f.entry && p.edge.successor_ordinal == 0)
        .unwrap()
        .actions
        .iter()
        .find_map(|a| match a {
            EdgeOwnershipAction::PromoteBorrowToOwned { source_bundle, .. } => Some(*source_bundle),
            _ => None,
        })
        .unwrap();
    let other_tag = function.instructions[f.calls[1]].results[0];
    let Terminator::Switch {
        discriminant, arms, ..
    } = &mut function.blocks[f.entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    // Every group and live ordinary owner is forwarded through the SAME complete
    // tuple. Reuse only its already authoritative identical aggregate/fields.
    arms[1].args = arms[0].args.clone();
    if foreign_tag {
        *discriminant = other_tag;
    }
    for action in &mut function
        .ownership_provenance
        .edge_plans
        .iter_mut()
        .find(|p| p.edge.source == f.entry && p.edge.successor_ordinal == 1)
        .unwrap()
        .actions
    {
        if let EdgeOwnershipAction::PromoteBorrowToOwned {
            source_bundle: bundle,
            ..
        } = action
        {
            *bundle = source_bundle;
        }
    }
    f
}

#[test]
fn p3b2b16b_source_parent_actual_own_tag_switch_full_forwarding_is_accepted() {
    let f = build(false);
    OwnershipValidator::validate(&f.g.module).unwrap();
    assert_eq!(
        f.g.module.functions[f.id].blocks[f.destination]
            .params
            .len(),
        6
    );
}

#[test]
fn p3b2b16b_source_parent_foreign_tag_switch_keeps_ordinary_acceptance() {
    let f = build(true);
    OwnershipValidator::validate(&f.g.module).unwrap();
}
