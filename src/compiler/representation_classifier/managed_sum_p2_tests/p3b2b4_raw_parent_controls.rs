//! PROPOSED / NOT RUN: unchanged normal acceptance, not new guard authority.
use super::*;

#[test]
fn p3b2b4_parent_complete_result_rename_forwarding_stays_accepted() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
    OwnershipValidator::validate(&g.module).unwrap();
}

#[test]
fn p3b2b4_parent_unsafe_unguarded_phi_read_stays_accepted() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    super::p3b2b_raw_parent_controls::renamed_result(&mut g, true);
    OwnershipValidator::validate(&g.module).unwrap();
}
