//! PROPOSED / NOT RUN: old-validator acceptance witnesses, no new API.
use super::*;
#[test]
fn p3b2b2_parent_complete_phi_forwarding_is_still_accepted() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
    OwnershipValidator::validate(&g.module).unwrap();
}
#[test]
fn p3b2b2_parent_unguarded_phi_read_is_still_accepted() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    super::p3b2b_raw_parent_controls::renamed_result(&mut g, true);
    OwnershipValidator::validate(&g.module).unwrap();
}
