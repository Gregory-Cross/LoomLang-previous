//! PROPOSED / NOT RUN: exact parent acceptance witnesses, no new API dependency.
use super::*;

#[test]
fn p3b_parent_complete_trivial_entry_forwarding_is_accepted() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let _ = pass_through(&mut g);
    OwnershipValidator::validate(&g.module).unwrap();
}

#[test]
fn p3b_parent_guarded_parameter_helper_is_accepted() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let _ = helper(&mut g, SumVariant::Left, &[0, 1, 2]);
    OwnershipValidator::validate(&g.module).unwrap();
}
