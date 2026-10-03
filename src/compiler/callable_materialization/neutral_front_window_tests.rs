//! Actual native path ledger controls; no original FT or topology bootstrap.
use super::super::super::StructuralPathBudget;
use super::*;
use std::cell::Cell;

#[test]
fn nd16_native_path_materialization_prefix_exact_refusal_and_overflow() {
    let (_, rows) = finite_control(|| {
        let mut native = StructuralPathBudget::new(3);
        let window = Guard::open(7, Site::PathOwner, key(&native), &[0], &[3]);
        let call = ControlCall::begin(Site::PathCopy);
        assert_eq!(native.copy(&[]).unwrap(), Vec::<u16>::new());
        call.success();
        let call = ControlCall::begin(Site::PathChild);
        assert_eq!(native.child(&[7], 8).unwrap(), [7, 8]);
        call.success();
        assert_eq!(native.used, 2);
        let entered = Cell::new(false);
        let call = ControlCall::begin(Site::PathMaterialize);
        let error = native.materialize(2, || entered.set(true)).unwrap_err();
        assert_eq!(
            error,
            CmError::CallableStructuralPathBudgetExceeded { budget: 3 }
        );
        assert!(!entered.get());
        assert_eq!(native.used, 2);
        call.cm_expected(Site::PathLimit, &error);
        let call = ControlCall::begin(Site::PathMaterialize);
        native.materialize(1, || entered.set(true)).unwrap();
        call.success();
        assert!(entered.get());
        assert_eq!(native.used, 3);
        let call = ControlCall::begin(Site::PathChild);
        let error = native.child(&[], usize::MAX).unwrap_err();
        assert_eq!(error, CmError::CanonicalLengthOverflow);
        assert_eq!(native.used, 3);
        call.cm_expected(Site::PathOrdinal, &error);
        window.finish(&[native.used as u64]);
        let mut overflow = StructuralPathBudget::new(usize::MAX);
        let window = Guard::open(7, Site::PathOwner, key(&overflow), &[0], &[u64::MAX]);
        let call = ControlCall::begin(Site::PathCharge);
        overflow.charge(usize::MAX).unwrap();
        call.success();
        let call = ControlCall::begin(Site::PathCharge);
        let error = overflow.charge(1).unwrap_err();
        assert_eq!(
            error,
            CmError::CallableStructuralPathBudgetExceeded { budget: usize::MAX }
        );
        assert_eq!(overflow.used, usize::MAX);
        call.cm_expected(Site::PathAddOverflow, &error);
        window.finish(&[overflow.used as u64]);
    });
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0][51], 3);
    assert_eq!(rows[0][121], 2);
    assert_eq!(rows[0][156], 2);
    assert_eq!(rows[1][51], u64::MAX);
    assert_eq!(rows[1][121], u64::MAX);
    assert_eq!(rows[1][156], u64::MAX);
}
