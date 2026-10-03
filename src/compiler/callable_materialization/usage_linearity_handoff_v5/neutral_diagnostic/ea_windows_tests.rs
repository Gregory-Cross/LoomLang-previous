use super::*;

fn setup_ea() -> (Owner, Handle) {
    let owner = Owner::new().unwrap();
    let h = owner.handle();
    h.begin(1, &[0; 16]);
    assert!(h.finish_p_expected_blocked(2));
    assert!(h.begin_ea(2));
    (owner, h)
}

#[test]
fn nd16_ea_window_pending_moving_live_retirement_and_address_reuse() {
    let (owner, h) = setup_ea();
    let values = [0; 17];
    let a = h.ea_scope_pending(101, 1, &values, &[100; 21]).unwrap();
    assert_eq!(h.ea_scope_lookup(101), Some(a));
    h.ea_scope_moving(a);
    h.ea_scope_publish(a, 201);
    assert_eq!(h.ea_scope_lookup(201), Some(a));
    let mut after = values;
    after[3] = 1;
    after[14] = 1;
    assert!(h.ea_scope_observe(a, 201, &values, &after, None).is_none());
    h.ea_scope_retire(a, 201, &after, false);
    h.ea_constructor_finished(a, false); // A published construction is not a failed constructor.
    assert_ne!(owner.report().invalid, 0);

    let (owner, h) = setup_ea();
    let a = h.ea_scope_pending(101, 1, &values, &[100; 21]).unwrap();
    h.ea_scope_moving(a);
    h.ea_scope_publish(a, 201);
    h.ea_constructor_finished(a, true);
    h.ea_scope_retire(a, 201, &values, false);
    let first = owner.report().window(0).unwrap().to_vec();
    let b = h.ea_scope_pending(101, 1, &values, &[100; 21]).unwrap();
    h.ea_scope_moving(b);
    h.ea_scope_publish(b, 201);
    h.ea_constructor_finished(b, true);
    assert_ne!(a.epoch, b.epoch);
    assert_ne!(a.generation, b.generation);
    assert_eq!(h.ea_scope_lookup(201), Some(b));
    h.ea_scope_retire(b, 201, &values, false);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.window(0).unwrap(), first);
    assert_eq!(report.window(1).unwrap()[192], 4);
    let cells = report.slab.unwrap();
    assert!(cells[OWNERS..CAUSES].iter().all(|x| *x == 0));
    assert_eq!(cells[117], 0);
}

#[test]
fn nd16_ea_window_constructor_denial_closes_only_exact_pending_owner() {
    let (owner, h) = setup_ea();
    let values = [0; 17];
    let a = h.ea_scope_pending(101, 1, &values, &[100; 21]).unwrap();
    let cause = h
        .ea_scope_observe(
            a,
            101,
            &values,
            &values,
            Some(NativeFailure {
                code: 8,
                resource: 8,
                limit: 99,
                amount: 100,
            }),
        )
        .unwrap();
    h.ea_scope_retire(a, 101, &values, false);
    h.ea_constructor_finished(a, false);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    let row = report.window(0).unwrap();
    assert_eq!(row[5], 2);
    assert_eq!(row[192], 5);
    assert_eq!(row[10], 8);
    assert_eq!(row[11], 8);
    assert_eq!(row[12], 100);
    assert_eq!(row[15], 99);
    assert_eq!(&row[121..138], &values);
    assert_eq!(&row[156..173], &values);
    assert_eq!(cause.epoch, a.epoch.0);
    assert_eq!(report.compiler[0], 0);
    assert_eq!(report.slab.unwrap()[117], 0);
}

#[test]
fn nd16_ea_window_key_collision_and_missing_destructor_do_not_retire_another() {
    for operation in 0..3 {
        let (owner, h) = setup_ea();
        let values = [0; 17];
        let a = h.ea_scope_pending(101, 1, &values, &[100; 21]).unwrap();
        h.ea_scope_moving(a);
        h.ea_scope_publish(a, 201);
        let before = owner.report().window(0).unwrap().to_vec();
        match operation {
            0 => {
                assert!(h.ea_scope_pending(201, 2, &values, &[100; 21]).is_none());
            }
            1 => h.ea_scope_retire(a, 202, &values, false),
            _ => {
                let mut stale = a;
                stale.generation += 1;
                h.ea_scope_publish(stale, 202);
            }
        }
        let report = owner.report();
        assert_ne!(report.invalid, 0);
        assert_eq!(report.window(0).unwrap(), before);
        assert_eq!(report.slab.unwrap()[117], 1);
    }
}

#[test]
fn nd16_ea_window_failed_pending_constructor_cannot_close_live_scope() {
    let (owner, h) = setup_ea();
    let z = [0; 17];
    let live = h.ea_scope_pending(101, 1, &z, &[100; 21]).unwrap();
    h.ea_scope_moving(live);
    h.ea_scope_publish(live, 201);
    let pending = h.ea_scope_pending(102, 2, &z, &[100; 21]).unwrap();
    h.ea_scope_retire(pending, 102, &z, true);
    h.ea_constructor_finished(pending, false);
    assert_eq!(h.ea_scope_lookup(201), Some(live));
    h.ea_scope_retire(live, 201, &z, false);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.window(0).unwrap()[192], 4);
    assert_eq!(report.window(1).unwrap()[192], 5);
}

#[test]
fn nd16_ea_window_budget_final_snapshot_and_retirement_keep_full_native_values() {
    let (owner, h) = setup_ea();
    let mut before = [0; 30];
    before[28] = 7;
    before[29] = 11;
    let a = h.ea_budget_open(4, 1, &before, &[100; 14]).unwrap();
    let mut after = before;
    after[0] = 1;
    after[13] = 1;
    h.local(a.epoch, &before, &after, None);
    let final_seq = h.ea_budget_final(a, &after, 4).unwrap();
    h.ea_budget_retire(a, 4, final_seq);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    let row = report.window(0).unwrap();
    assert_eq!(row[5], 2);
    assert_eq!(&row[16..46], &before);
    assert_eq!(&row[51..81], &after);
    assert_eq!(row[202], 1);
    assert_eq!(report.slab.unwrap()[118], 0);
}

#[test]
fn nd16_ea_window_budget_wrong_final_snapshot_or_site_cannot_close() {
    for mismatch in 0..3 {
        let (owner, h) = setup_ea();
        let z = [0; 30];
        let a = h.ea_budget_open(4, 2, &z, &[100; 14]).unwrap();
        match mismatch {
            0 => h.ea_budget_retire(a, 4, 1),
            1 => {
                let mut bad = z;
                bad[29] = 1;
                h.ea_budget_final(a, &bad, 4);
            }
            _ => {
                let seq = h.ea_budget_final(a, &z, 4).unwrap();
                h.ea_budget_retire(a, 5, seq);
            }
        }
        let report = owner.report();
        assert_ne!(report.invalid, 0);
        assert_eq!(report.window(0).unwrap()[5], 1);
        assert_eq!(report.slab.unwrap()[118], 1);
    }
}

#[test]
fn nd16_ea_window_capacity_preserves_owner_rows_and_emergency_record() {
    let (owner, h) = setup_ea();
    let z = [0; 17];
    for i in 0..256 {
        let a = h.ea_scope_pending(101, i + 1, &z, &[100; 21]).unwrap();
        h.ea_scope_moving(a);
        h.ea_scope_publish(a, 201);
        h.ea_constructor_finished(a, true);
        h.ea_scope_retire(a, 201, &z, false);
    }
    let before = owner.report().slab.unwrap();
    assert!(h.ea_scope_pending(101, 257, &z, &[100; 21]).is_none());
    let report = owner.report();
    assert_eq!(report.diagnostic[4], Invalid::Capacity as u64);
    assert_eq!(report.slab.unwrap(), before);
    assert!(before[OWNERS..CAUSES].iter().all(|x| *x == 0));
    assert_eq!(report.compiler[0], 0);
}

#[test]
fn nd16_ea_window_stale_or_foreign_scope_token_cannot_touch_reused_address() {
    for operation in 0..3 {
        let (owner, h) = setup_ea();
        let z = [0; 17];
        let old = h.ea_scope_pending(101, 1, &z, &[100; 21]).unwrap();
        h.ea_scope_moving(old);
        h.ea_scope_publish(old, 201);
        h.ea_scope_retire(old, 201, &z, false);
        let new = h.ea_scope_pending(101, 1, &z, &[100; 21]).unwrap();
        h.ea_scope_moving(new);
        h.ea_scope_publish(new, 201);
        let (_foreign_owner, foreign) = setup_ea();
        let token = foreign.ea_scope_pending(101, 1, &z, &[100; 21]).unwrap();
        let before = owner.report().slab.unwrap();
        match operation {
            0 => h.ea_scope_retire(old, 201, &z, false),
            1 => {
                h.ea_scope_observe(old, 201, &z, &z, None);
            }
            _ => h.ea_scope_retire(token, 201, &z, false),
        }
        let after = owner.report();
        assert_ne!(after.invalid, 0);
        assert_eq!(after.slab.unwrap(), before);
        assert_eq!(h.ea_scope_lookup(201), Some(new));
    }
}

#[test]
fn nd16_ea_window_bad_before_snapshot_cannot_annotate_a_different_event() {
    let (owner, h) = setup_ea();
    let z = [0; 17];
    let a = h.ea_scope_pending(101, 1, &z, &[100; 21]).unwrap();
    h.ea_scope_moving(a);
    h.ea_scope_publish(a, 201);
    let before = owner.report().slab.unwrap();
    assert!(
        h.ea_scope_observe(a, 201, &[1; 17], &[2; 17], None)
            .is_none()
    );
    let after = owner.report();
    assert_ne!(after.invalid, 0);
    assert_eq!(after.slab.unwrap(), before);
}

#[test]
fn nd16_ea_window_budget_late_native_event_cannot_use_earlier_final_snapshot() {
    // Even an accepted zero-delta event after the declared final use is later work.
    for change in [false, true] {
        let (owner, h) = setup_ea();
        let z = [0; 30];
        let a = h.ea_budget_open(4, 1, &z, &[100; 14]).unwrap();
        let seq = h.ea_budget_final(a, &z, 4).unwrap();
        let mut later = z;
        if change {
            later[29] = 1;
        }
        h.local(a.epoch, &z, &later, None);
        let before = owner.report();
        assert_eq!(before.invalid, 0);
        assert_eq!(&before.window(0).unwrap()[51..81], &later);
        h.ea_budget_retire(a, 4, seq);
        let after = owner.report();
        assert_ne!(after.invalid, 0);
        assert_eq!(after.slab, before.slab);
        assert_eq!(after.window(0).unwrap()[5], 1);
    }
}

#[test]
fn nd16_ea_window_budget_final_and_constructor_bindings_are_not_interchangeable() {
    for action in 0..5 {
        let (owner, h) = setup_ea();
        let z = [0; 30];
        let a = h.ea_budget_open(4, 1, &z, &[100; 14]).unwrap();
        let seq = h.ea_budget_final(a, &z, 4).unwrap();
        let before = owner.report().slab.unwrap();
        match action {
            0 => {
                assert!(h.ea_budget_final(a, &z, 4).is_none());
            }
            1 => h.ea_budget_retire(a, 4, seq + 1),
            2 => h.ea_constructor_finished(a, true),
            3 => h.close(a.epoch, &z),
            _ => {
                assert!(h.ea_budget_open(4, 1, &z, &[100; 14]).is_none());
            }
        }
        let after = owner.report();
        assert_ne!(after.invalid, 0);
        assert_eq!(after.slab.unwrap(), before);
    }
    let (owner, h) = setup_ea();
    let z = [0; 30];
    let a = h.ea_budget_open(4, 1, &z, &[100; 14]).unwrap();
    let seq = h.ea_budget_final(a, &z, 4).unwrap();
    h.ea_budget_retire(a, 4, seq);
    let before = owner.report().slab.unwrap();
    assert!(h.ea_budget_open(4, 1, &z, &[100; 14]).is_none());
    assert_eq!(owner.report().slab.unwrap(), before);
}

#[test]
fn nd16_ea_window_budget_admission_overflow_publishes_no_orphan() {
    for field in [0, 118] {
        let (owner, h) = setup_ea();
        owner.slab.lock().unwrap()[field] = u64::MAX;
        let before = owner.report().slab.unwrap();
        assert!(h.ea_budget_open(4, 1, &[0; 30], &[100; 14]).is_none());
        let report = owner.report();
        assert_eq!(report.diagnostic[4], Invalid::Arithmetic as u64);
        assert_eq!(report.slab.unwrap(), before);
    }
}

#[test]
fn nd16_ea_window_pending_destructor_needs_actual_denial_or_unwind() {
    let (owner, h) = setup_ea();
    let z = [0; 17];
    let a = h.ea_scope_pending(101, 1, &z, &[100; 21]).unwrap();
    let before = owner.report().slab.unwrap();
    h.ea_scope_retire(a, 101, &z, false);
    assert_eq!(owner.report().slab.unwrap(), before);
    assert_ne!(owner.report().invalid, 0);

    let (owner, h) = setup_ea();
    let a = h.ea_scope_pending(101, 1, &z, &[100; 21]).unwrap();
    h.ea_scope_retire(a, 101, &z, true);
    h.ea_constructor_finished(a, false);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.window(0).unwrap()[200], 4);
    assert_eq!(report.window(0).unwrap()[8], 0); // no invented resource denial
}
