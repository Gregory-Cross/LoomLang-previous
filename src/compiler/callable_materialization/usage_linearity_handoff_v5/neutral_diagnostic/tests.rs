use super::*;

fn setup() -> (Owner, Handle) {
    let owner = Owner::new().unwrap();
    let handle = owner.handle();
    handle.begin(1, &[0; 16]);
    (owner, handle)
}

fn failure(limit: u64) -> NativeFailure {
    NativeFailure {
        code: 7,
        resource: 3,
        limit,
        amount: 1,
    }
}

#[test]
fn nd16_core_fixed_layout_and_full_width_local_state() {
    let (owner, h) = setup();
    assert_eq!(SCALAR_BYTES, 565_760);
    let values = std::array::from_fn::<_, 35, _>(|i| i as u64 + 1);
    let limits = [100; 35];
    let epoch = h.window(3, 4, &values, &limits, None).unwrap();
    h.close(epoch, &values);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    let cells = report.slab.unwrap();
    assert_eq!(&cells[EPOCHS + 16..EPOCHS + 51], &values);
    assert_eq!(&cells[EPOCHS + 51..EPOCHS + 86], &values);
    assert_eq!(&cells[EPOCHS + 86..EPOCHS + 121], &limits);
    assert_eq!(cells[EPOCHS + 5], 2);
}

#[test]
fn nd16_core_emergency_publication_is_one_time_and_partial_is_unavailable() {
    let record = FixedFailure::new();
    record.cells[0].store(1, Ordering::Release);
    record.cells[4].store(999, Ordering::Relaxed);
    let partial = record.read();
    assert_eq!(partial[0], 1);
    assert!(partial[1..].iter().all(|v| *v == 0));
    record.publish(&[7], &[11, 19], &[11, 19]);
    assert_eq!(record.read(), partial);

    let complete = FixedFailure::new();
    complete.publish(&[1, 7, 3, 5], &[11, 19], &[11, 19]);
    let first = complete.read();
    complete.publish(&[1, 8, 4, 6], &[12, 20], &[12, 20]);
    assert_eq!(complete.read(), first);
    assert_eq!(first[0], 2);
    assert_eq!(&first[4..8], &[1, 7, 3, 5]);
    assert_eq!(&first[20..22], &[11, 19]);
    assert_eq!(&first[55..57], &[11, 19]);
}

#[test]
fn nd16_core_all_primitive_shapes_and_denials() {
    for resource in 0..14 {
        let (owner, h) = setup();
        let mut after = [0; 16];
        after[resource] = 3;
        after[14] = 3;
        h.primitive(Primitive::Category(resource), 3, &[0; 16], &after, None);
        h.primitive(
            Primitive::Category(resource),
            1,
            &after,
            &after,
            Some(failure(3)),
        );
        h.snapshot(1, &after);
        let report = owner.report();
        assert_eq!(report.invalid, 0);
        let cells = report.slab.unwrap();
        assert_eq!(&cells[CURRENT..CURRENT + 16], &after);
        assert_eq!(&cells[ACCEPTED..ACCEPTED + 16], &after);
    }
    let (owner, h) = setup();
    let mut after = [0; 16];
    after[14] = 3;
    h.primitive(Primitive::AggregateOnly, 3, &[0; 16], &after, None);
    let before = after;
    after[15] = 9;
    h.primitive(Primitive::Peak, 9, &before, &after, None);
    h.primitive(Primitive::Peak, 4, &after, &after, None);
    let cells = owner.report().slab.unwrap();
    assert_eq!(cells[CURRENT + 14], 3);
    assert_eq!(cells[CURRENT + 15], 9);
    assert_eq!(cells[ACCEPTED + 15], 0);
}

#[test]
fn nd16_core_exclusive_spans_do_not_add_children_twice() {
    let (owner, h) = setup();
    let outer = h.enter(10).unwrap();
    let mut counters = [0; 16];
    let mut debit = |kind: Primitive, amount| {
        let before = counters;
        match kind {
            Primitive::Category(index) => {
                counters[index] += amount;
                counters[14] += amount;
            }
            Primitive::AggregateOnly => counters[14] += amount,
            Primitive::Peak => counters[15] = counters[15].max(amount),
        }
        h.primitive(kind, amount, &before, &counters, None);
    };
    debit(Primitive::Category(1), 2);
    let child = h.enter(20).unwrap();
    debit(Primitive::Category(1), 3);
    debit(Primitive::AggregateOnly, 5);
    h.exit(child);
    debit(Primitive::Category(11), 7);
    h.exit(outer);
    debit(Primitive::Category(13), 11);
    debit(Primitive::Peak, 9);
    debit(Primitive::Peak, 4);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    let cells = report.slab.unwrap();
    assert_eq!(cells[CURRENT + 1], 5);
    assert_eq!(cells[CURRENT + 11], 7);
    assert_eq!(cells[CURRENT + 13], 11);
    assert_eq!(cells[CURRENT + 14], 28);
    assert_eq!(cells[CLOSED + 2 + 14], 8);
    assert_eq!(cells[CLOSED + 56 + 2 + 14], 9);
    assert_eq!(cells[UNATTRIBUTED + 14], 11);
    assert_eq!(cells[CURRENT + 15], 9);
}

#[test]
fn nd16_core_handled_failure_then_success_is_not_a_transaction_failure() {
    let (owner, h) = setup();
    let epoch = h.window(1, 3, &[2], &[2], None).unwrap();
    let cause = h.local(epoch, &[2], &[3], Some(failure(2))).unwrap();
    assert_eq!(owner.report().compiler[0], 0);
    h.handled(cause, 0);
    h.close(epoch, &[3]);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.compiler[0], 0);
    assert_eq!(report.slab.unwrap()[9], 1);
}

#[test]
fn nd16_core_distinct_propagated_cause_retains_native_partial_update() {
    let (owner, h) = setup();
    let first = h.window(1, 3, &[2], &[2], None).unwrap();
    let handled = h.local(first, &[2], &[3], Some(failure(2))).unwrap();
    h.handled(handled, 0);
    let second = h.window(1, 4, &[4], &[4], None).unwrap();
    let actual = h.local(second, &[4], &[5], Some(failure(4))).unwrap();
    let actual = h.propagate(actual, 0, 50).unwrap();
    let actual = h.propagate(actual, 50, 90).unwrap();
    h.commit_failure(actual, 90, 8, 15);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.compiler[0], 2);
    assert_eq!(report.compiler[5], second.0);
    assert_eq!(report.compiler[6], actual.sequence);
    assert_eq!(report.compiler[10], 4);
    assert_eq!(report.compiler[20], 4);
    assert_eq!(report.compiler[55], 5);
}

#[test]
fn nd16_core_bad_link_preserves_outer_failure_without_guessing_origin() {
    let (owner, h) = setup();
    let epoch = h.window(1, 3, &[4], &[4], None).unwrap();
    let cause = h.local(epoch, &[4], &[5], Some(failure(4))).unwrap();
    assert!(h.propagate(cause, 99, 100).is_none());
    h.unknown_failure(1, 9, 11);
    let report = owner.report();
    assert_ne!(report.invalid, 0);
    assert_eq!(report.compiler[0], 2);
    assert_eq!(report.compiler[5], 0);
    assert_eq!(report.compiler[12], 9);
    assert_eq!(report.compiler[13], 11);
}

#[test]
fn nd16_core_epoch_exhaustion_keeps_both_emergency_records() {
    let (owner, h) = setup();
    let first = h.window(1, 3, &[4], &[4], None).unwrap();
    let cause = h.local(first, &[4], &[5], Some(failure(4))).unwrap();
    for _ in 1..256 {
        assert!(h.window(1, 3, &[0], &[4], None).is_some());
    }
    assert!(h.window(1, 3, &[0], &[4], None).is_none());
    let cause = h.propagate(cause, 0, 50).unwrap();
    h.commit_failure(cause, 50, 9, 11);
    let report = owner.report();
    assert_eq!(report.compiler[0], 2);
    assert_eq!(report.diagnostic[0], 2);
    assert_eq!(report.diagnostic[4], Invalid::Capacity as u64);
    assert_eq!(report.slab.unwrap()[2], 256);
}

#[test]
fn nd16_core_clone_epoch_has_own_nonzero_initial_and_final_state() {
    let (owner, h) = setup();
    let initial = [1, 2, 3, 4, 5, 15, 6, 7];
    let parent = h.window(1, 3, &initial, &[32; 8], None).unwrap();
    let child = h.window(1, 3, &initial, &[32; 8], Some(parent)).unwrap();
    assert_ne!(parent, child);
    let final_child = [2, 2, 3, 4, 5, 16, 6, 7];
    assert!(h.local(child, &initial, &final_child, None).is_none());
    h.close(parent, &initial);
    h.close(child, &final_child);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    let cells = report.slab.unwrap();
    assert_eq!(&cells[EPOCHS + 51..EPOCHS + 59], &initial);
    assert_eq!(&cells[EPOCHS + 256 + 51..EPOCHS + 256 + 59], &final_child);
    assert_eq!(cells[EPOCHS + 256 + 1], parent.0);
    assert_eq!(&cells[ACCEPTED..ACCEPTED + 16], &[0; 16]);
}

#[test]
fn nd16_core_busy_and_lost_sink_are_nonpanicking_invalidity() {
    let (owner, h) = setup();
    {
        let _guard = owner.slab.lock().unwrap();
        h.snapshot(1, &[0; 16]);
    }
    let report = owner.report();
    assert_eq!(report.diagnostic[4], Invalid::Busy as u64);
    drop(owner);
    h.snapshot(2, &[0; 16]);
    assert_ne!(
        h.emergency.invalid.load(Ordering::Acquire) & (1 << Invalid::Unavailable as u64),
        0
    );
    assert_eq!(h.emergency.diagnostic.read(), report.diagnostic);
}

#[test]
fn nd16_core_poison_and_worker_unwind_leave_parent_evidence() {
    let (owner, h) = setup();
    let poisoned = Arc::clone(&owner.slab);
    assert!(
        std::thread::spawn(move || {
            let _guard = poisoned.lock().unwrap();
            panic!("intentional diagnostic-only poison");
        })
        .join()
        .is_err()
    );
    h.snapshot(1, &[0; 16]);
    let report = owner.report();
    assert!(report.slab.is_none());
    assert_eq!(report.diagnostic[4], Invalid::Busy as u64);

    let (owner, h) = setup();
    assert!(
        std::thread::spawn(move || {
            h.snapshot(7, &[0; 16]);
            panic!("intentional worker unwind");
        })
        .join()
        .is_err()
    );
    assert_eq!(owner.report().slab.unwrap()[SNAPSHOTS + 48], 7);
}

#[test]
fn nd16_core_request_reentry_is_not_a_second_native_event() {
    let (owner, h) = setup();
    let token = h.request_begin().unwrap();
    assert!(h.request_begin().is_none());
    h.request_end(token);
    h.suppressed();
    let report = owner.report();
    assert_eq!(report.diagnostic[4], Invalid::RequestLink as u64);
    let cells = report.slab.unwrap();
    assert_eq!(cells[5], 0);
    assert_eq!(cells[8], 1);
    assert_eq!(&cells[ACCEPTED..ACCEPTED + 16], &[0; 16]);
}

#[test]
fn nd16_core_sequence_overflow_does_not_wrap_or_reuse_zero() {
    let (owner, h) = setup();
    owner.slab.lock().unwrap()[0] = u64::MAX - 1;
    let last = h.request_begin().unwrap();
    assert_eq!(last.0, u64::MAX);
    h.request_end(last);
    assert!(h.request_begin().is_none());
    let report = owner.report();
    assert_eq!(report.diagnostic[4], Invalid::Arithmetic as u64);
    assert_eq!(report.slab.unwrap()[0], u64::MAX);
}

#[test]
fn nd16_core_span_and_snapshot_caps_never_grow() {
    let (owner, h) = setup();
    for _ in 0..8 {
        assert!(h.enter(2).is_some());
    }
    assert!(h.enter(2).is_none());
    let report = owner.report();
    assert_eq!(report.slab.unwrap()[3], 8);
    let (owner, h) = setup();
    for site in 1..=6 {
        h.snapshot(site, &[0; 16]);
    }
    h.snapshot(7, &[0; 16]);
    let report = owner.report();
    assert_eq!(report.diagnostic[4], Invalid::Capacity as u64);
    assert_eq!(report.slab.unwrap()[6], 8);
}

#[test]
fn nd16_core_propagated_cause_then_handled_then_success() {
    let (owner, h) = setup();
    let epoch = h.window(1, 3, &[2], &[2], None).unwrap();
    let cause = h.local(epoch, &[2], &[3], Some(failure(2))).unwrap();
    let mapped = h.propagate(cause, 0, 77).unwrap();
    h.handled(mapped, 77);
    h.close(epoch, &[3]);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.compiler[0], 0);
    assert_eq!(report.slab.unwrap()[9], 1);
}

#[test]
fn nd16_core_same_epoch_later_cause_preserves_first_native_failure() {
    let (owner, h) = setup();
    let epoch = h.window(1, 3, &[2], &[2], None).unwrap();
    let first = h.local(epoch, &[2], &[3], Some(failure(2))).unwrap();
    h.handled(first, 0);
    let second = h.local(epoch, &[3], &[4], Some(failure(3))).unwrap();
    let mapped = h.propagate(second, 0, 77).unwrap();
    h.commit_failure(mapped, 77, 8, 12);
    h.commit_failure(mapped, 77, 8, 12); // same final annotation is idempotent
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    let cells = report.slab.unwrap();
    assert_eq!(cells[EPOCHS + 8], first.sequence);
    assert_eq!(cells[EPOCHS + 15], 2);
    assert_eq!(cells[EPOCHS + 121], 2);
    assert_eq!(cells[EPOCHS + 156], 3);
    assert_eq!(cells[EPOCHS + 51], 4);
    assert_eq!(report.compiler[6], second.sequence);
    assert_eq!(report.compiler[10], 3);
    assert_eq!(report.compiler[20], 3);
    assert_eq!(report.compiler[55], 4);
    assert_eq!(cells[9], 1);
}

#[test]
fn nd16_core_fork_changed_limits_is_invalid() {
    let (owner, h) = setup();
    let epoch = h.window(1, 3, &[2], &[8], None).unwrap();
    assert!(h.window(1, 3, &[2], &[9], Some(epoch)).is_none());
    assert!(h.window(1, 3, &[2], &[], Some(epoch)).is_none());
    assert_eq!(
        owner.report().diagnostic[4],
        Invalid::MismatchedState as u64
    );
    assert_eq!(owner.report().slab.unwrap()[2], 1);
}

#[test]
fn nd16_core_cause_capacity_preserves_window_and_emergency_evidence() {
    let (owner, h) = setup();
    let epoch = h.window(1, 3, &[0], &[0], None).unwrap();
    for value in 0..16 {
        let cause = h
            .local(epoch, &[value], &[value + 1], Some(failure(value)))
            .unwrap();
        h.handled(cause, 0);
    }
    assert!(h.local(epoch, &[16], &[17], Some(failure(16))).is_none());
    h.unknown_failure(1, 9, 20);
    let report = owner.report();
    assert_eq!(report.diagnostic[4], Invalid::Capacity as u64);
    assert_eq!(report.compiler[0], 2);
    let cells = report.slab.unwrap();
    assert_eq!(cells[EPOCHS + 121], 0);
    assert_eq!(cells[EPOCHS + 156], 1);
    assert_eq!(cells[EPOCHS + 51], 17);
    assert_eq!(cells[10], 16);
}

#[test]
fn nd16_core_parent_storage_and_small_worker_keep_the_stack_boundary() {
    let (owner, h) = setup();
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(move || {
            let epoch = h.window(1, 3, &[2], &[2], None).unwrap();
            let cause = h.local(epoch, &[2], &[3], Some(failure(2))).unwrap();
            let mapped = h.propagate(cause, 0, 77).unwrap();
            h.commit_failure(mapped, 77, 8, 12);
            h.close(epoch, &[3]);
        })
        .unwrap()
        .join()
        .unwrap();
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.compiler[0], 2);
    assert_eq!(report.scalar_bytes, 565_760);
    // This finite core control is not the full compiler's stack/capacity result.
}

#[test]
fn nd16_core_foreign_epoch_rejected_even_with_different_transactions() {
    let (a, ah) = setup();
    let b = Owner::new().unwrap();
    let bh = b.handle();
    bh.begin(2, &[0; 16]);
    let ae = ah.window(1, 3, &[2], &[2], None).unwrap();
    let be = bh.window(1, 3, &[2], &[2], None).unwrap();
    assert_eq!(ae.0, be.0);
    assert_ne!(ae.1, be.1);
    assert!(bh.local(ae, &[2], &[3], Some(failure(2))).is_none());
    bh.close(ae, &[2]);
    assert!(bh.window(1, 3, &[2], &[2], Some(ae)).is_none());
    let report = b.report();
    assert_ne!(report.invalid, 0);
    let cells = report.slab.unwrap();
    assert_eq!(cells[EPOCHS + 5], 1);
    assert_eq!(cells[EPOCHS + 51], 2);
    assert_eq!(cells[10], 0);
    let same = ah.clone();
    let cause = same.local(ae, &[2], &[3], Some(failure(2))).unwrap();
    let cause = ah.propagate(cause, 0, 77).unwrap();
    same.commit_failure(cause, 77, 8, 12);
    ah.close(ae, &[3]);
    assert_eq!(a.report().invalid, 0);
    assert_eq!(a.report().compiler[0], 2);
}

#[test]
fn nd16_core_foreign_cause_cannot_select_matching_local_row() {
    let (a, ah) = setup();
    let (b, bh) = setup();
    let ae = ah.window(1, 3, &[2], &[2], None).unwrap();
    let be = bh.window(1, 3, &[2], &[2], None).unwrap();
    let ac = ah.local(ae, &[2], &[3], Some(failure(2))).unwrap();
    let bc = bh.local(be, &[2], &[3], Some(failure(7))).unwrap();
    assert_eq!(
        (ac.transaction, ac.row, ac.sequence),
        (bc.transaction, bc.row, bc.sequence)
    );
    assert_ne!(ac.namespace, bc.namespace);
    assert!(bh.propagate(ac, 0, 77).is_none());
    bh.handled(ac, 0);
    bh.commit_failure(ac, 77, 8, 12);
    let report = b.report();
    assert_eq!(report.diagnostic[4], Invalid::CauseLink as u64);
    assert_eq!(report.compiler[0], 0);
    assert_eq!(report.slab.unwrap()[CAUSES + 4], 1);
    ah.handled(ac, 0);
    assert_eq!(a.report().invalid, 0);
}

#[test]
fn nd16_core_foreign_span_and_request_cannot_close_local_state() {
    let (a, ah) = setup();
    let (b, bh) = setup();
    let aspan = ah.enter(1).unwrap();
    let bspan = bh.enter(1).unwrap();
    assert_eq!(aspan.0, bspan.0);
    bh.exit(aspan);
    assert_eq!(b.report().slab.unwrap()[3], 1);
    bh.exit(bspan);
    let ar = ah.request_begin().unwrap();
    let br = bh.request_begin().unwrap();
    assert_eq!(ar.0, br.0);
    bh.request_end(ar);
    assert_eq!(b.report().slab.unwrap()[5], br.0);
    bh.request_end(br);
    ah.request_end(ar);
    ah.exit(aspan);
    assert_eq!(a.report().invalid, 0);
    assert_ne!(b.report().invalid, 0);
    assert_eq!(b.report().slab.unwrap()[5], 0);
}

#[test]
fn nd16_core_namespace_exhaustion_never_wraps_or_reuses_zero() {
    let counter = AtomicU64::new(u64::MAX - 1);
    assert_eq!(next_namespace(&counter), Some(u64::MAX - 1));
    assert_eq!(next_namespace(&counter), None);
    assert_eq!(counter.load(Ordering::Relaxed), u64::MAX);
    let zero = AtomicU64::new(0);
    assert_eq!(next_namespace(&zero), None);
}

#[test]
fn nd16_core_wrong_handling_and_conflicting_final_annotations_preserve_first() {
    for conflict in 0..4 {
        let (owner, h) = setup();
        let epoch = h.window(1, 3, &[2], &[2], None).unwrap();
        let cause = h.local(epoch, &[2], &[3], Some(failure(2))).unwrap();
        let cause = h.propagate(cause, 0, 77).unwrap();
        if conflict == 0 {
            h.handled(cause, 78);
            assert_eq!(owner.report().compiler[0], 0);
            assert_eq!(owner.report().slab.as_ref().unwrap()[CAUSES + 4], 2);
        } else {
            h.commit_failure(cause, 77, 8, 12);
            let before = owner.report().compiler;
            h.commit_failure(
                cause,
                if conflict == 1 { 78 } else { 77 },
                if conflict == 2 { 9 } else { 8 },
                if conflict == 3 { 13 } else { 12 },
            );
            assert_eq!(owner.report().compiler, before);
        }
        assert_eq!(owner.report().diagnostic[4], Invalid::CauseLink as u64);
    }
}
