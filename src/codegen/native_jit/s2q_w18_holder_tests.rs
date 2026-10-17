use super::*;
use std::mem::{align_of, size_of};

#[test]
fn obs_holder_component_layouts() {
    use crate::lir::types::P0S1Profile;
    let owner = (
        size_of::<NativePreparedS2<'static>>(),
        align_of::<NativePreparedS2<'static>>(),
    );
    let profile = (size_of::<P0S1Profile>(), align_of::<P0S1Profile>());
    let completion = (
        size_of::<NativeS2Completion>(),
        align_of::<NativeS2Completion>(),
    );
    let scalar = (size_of::<i64>(), align_of::<i64>());
    let ticket = (size_of::<Ticket>(), align_of::<Ticket>());
    let legacy = owner
        .0
        .checked_add(profile.0)
        .unwrap()
        .checked_add(completion.0)
        .unwrap()
        .checked_add(scalar.0)
        .unwrap();
    let l1 = owner
        .0
        .checked_add(profile.0)
        .unwrap()
        .checked_add(completion.0)
        .unwrap();
    eprintln!(
        "W18 OBS-HOLDER cfg(test) owner={owner:?} profile={profile:?} completion={completion:?} scalar={scalar:?} ticket={ticket:?} legacy_sum={legacy} l1_sum={l1} envelope={NATIVE_S2_HOLDER_ENVELOPE}"
    );
    // Literal repr(C) Ticket = usize8 + P0S2Token8 + bool1 + bool1 + reserved14.
    assert_eq!(ticket, (32, 8));
    assert_eq!(scalar, (8, 8));
    assert_eq!(NATIVE_S2_HOLDER_ENVELOPE, 384);
    assert!(
        legacy <= 384,
        "currently admitted legacy holder exceeds its source guard"
    );
    assert!(
        l1 <= 384,
        "currently admitted L1 holder exceeds its source guard"
    );
    // No production-layout, allocator-usable, peak or complete-U_N inference.
}
