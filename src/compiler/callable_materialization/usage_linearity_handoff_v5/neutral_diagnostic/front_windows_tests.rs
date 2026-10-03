//! Bounded storage controls only; no compiler subject or capacity claim.
use super::*;
fn setup() -> (Owner, Handle) {
    let owner = Owner::new().unwrap();
    let h = owner.handle();
    h.begin(1, &[0; 16]);
    h.owner_event(2, 1); // explicit shared-meter-lifetime control
    (owner, h)
}

#[test]
fn front_reused_address_new_epoch_and_stale_token_cannot_mutate() {
    let (owner, h) = setup();
    let native = [0u64; 2];
    let key = &native as *const _ as usize as u64;
    let first = Guard::open(Some(h.clone()), 6, 0x6001, key, &native, &[8, 8]);
    let old = first.token.unwrap();
    first.observe(&native, &[1, 0], None, 0x6002);
    first.finish(&[1, 0]);
    let second = Guard::open(Some(h.clone()), 6, 0x6001, key, &native, &[8, 8]);
    let new = second.token.unwrap();
    assert_ne!(old.epoch, new.epoch);
    assert_ne!(old.generation, new.generation);
    second.observe(&native, &[2, 0], None, 0x6002);
    second.finish(&[2, 0]);
    let before = owner.report();
    assert_eq!(before.invalid, 0);
    assert_eq!(before.window(0).unwrap()[51], 1);
    assert_eq!(before.window(1).unwrap()[51], 2);
    assert!(h.front_event(old, &[1, 0], &[9, 0], None, 0x6002).is_none());
    let after = owner.report();
    assert_ne!(after.invalid & (1 << Invalid::MismatchedState as u64), 0);
    assert_eq!(after.window(0).unwrap()[51], 1);
    assert_eq!(after.window(1).unwrap()[51], 2);
}

#[test]
fn front_live_collision_and_retirement_are_not_silent_rebinding() {
    let (owner, h) = setup();
    let native = [0u64];
    let key = &native as *const _ as usize as u64;
    let first = Guard::open(Some(h.clone()), 7, 0x6010, key, &native, &[3]);
    let collision = Guard::open(Some(h.clone()), 7, 0x6010, key, &native, &[3]);
    assert!(collision.token.is_none());
    collision.finish(&native);
    first.finish(&native);
    assert_eq!(owner.report().slab.as_ref().unwrap()[2], 1);
    assert!(
        h.front_bound_event(7, key, &native, &[1], None, 0x6011)
            .is_none()
    );
    let report = owner.report();
    assert_ne!(report.invalid & (1 << Invalid::MismatchedState as u64), 0);
    assert_ne!(report.invalid & (1 << Invalid::Unavailable as u64), 0);
    assert_eq!(report.window(0).unwrap()[51], 0);
    assert_eq!(report.window(0).unwrap()[5], 2);
}

#[test]
fn front_actual_partial_state_and_native_failure_are_retained_without_publication() {
    let (owner, h) = setup();
    let native = [2u64, 4];
    let key = &native as *const _ as usize as u64;
    let guard = Guard::open(Some(h.clone()), 7, 0x6018, key, &native, &[2, 4]);
    let failed = [3, 4]; // actual assignment-before-cap-check control
    let cause = guard
        .observe(
            &native,
            &failed,
            Some(NativeFailure {
                code: 45,
                resource: 0,
                limit: 2,
                amount: 0,
            }),
            0x601c,
        )
        .unwrap();
    assert_eq!(h.propagate(cause, 0, 0x601c), Some(cause));
    h.handled(cause, 0x601c);
    guard.finish(&failed);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.compiler[0], 0);
    let row = report.window(0).unwrap();
    assert_eq!(&row[51..53], &failed);
    assert_eq!(&row[121..123], &native);
    assert_eq!(&row[156..158], &failed);
    assert_eq!(row[10], 45);
    assert_eq!(row[15], 2);
}

#[test]
fn front_pre_shared_meter_and_post_retirement_are_explicitly_unobserved() {
    let owner = Owner::new().unwrap();
    let h = owner.handle();
    h.begin(1, &[0; 16]);
    assert!(!h.front_active());
    let native = [0u64];
    let key = &native as *const _ as usize as u64;
    Guard::open(Some(h.clone()), 7, 0x6010, key, &native, &[3]).finish(&native);
    assert_eq!(owner.report().slab.as_ref().unwrap()[2], 0);
    h.owner_event(2, 1);
    assert!(h.front_active());
    Guard::open(Some(h.clone()), 7, 0x6010, key, &native, &[3]).finish(&native);
    h.owner_event(2, 2);
    assert!(!h.front_active());
    Guard::open(Some(h.clone()), 7, 0x6010, key, &native, &[3]).finish(&native);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.slab.as_ref().unwrap()[2], 1);
}
