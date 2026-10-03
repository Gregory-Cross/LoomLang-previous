//! Finite pure-sink lifecycle controls; these do not execute native EA hooks.
use super::*;

fn setup() -> (Owner, Handle) {
    let owner = Owner::new().unwrap();
    let h = owner.handle();
    h.begin(41, &[0; COORDINATES]);
    (owner, h)
}

fn failure() -> NativeFailure {
    NativeFailure {
        code: 7,
        resource: 3,
        limit: 1,
        amount: 2,
    }
}

fn start_ea(h: &Handle) {
    assert!(h.finish_p_expected_blocked(2));
    assert!(h.begin_ea(42));
}

fn complete_ea_controls(h: &Handle) {
    let epoch = h.window(77, 1, &[0], &[1], None).unwrap();
    for expectation in [4, 6, 9, 12] {
        let cause = h.local(epoch, &[0], &[0], Some(failure())).unwrap();
        let context = 100 + expectation;
        let cause = h.propagate(cause, 0, context).unwrap();
        h.handled(cause, context);
    }
    h.close(epoch, &[0]);
    // Inject the adapter's completed continuation masks for this sink-only
    // control. This is not evidence that the native FT assertions executed.
    h.with(|cells| {
        cells[FT_COMPLETED] = FT_REQUIRED_MASK;
        cells[FT_SUCCEEDED] = FT_SUCCESS_MASK;
        cells[FT_EXPECTED_ERRORS] = FT_ERROR_MASK;
        Ok(())
    })
    .unwrap();
}

fn rejected_without_slab_change(owner: &Owner, action: impl FnOnce()) {
    let before = owner.report().slab.unwrap();
    action();
    let after = owner.report();
    assert_eq!(after.slab.unwrap(), before);
    assert_ne!(after.invalid, 0);
    assert_eq!(after.compiler[0], 0);
}

#[test]
fn nd16_lifecycle_preserves_p_history_and_shares_bounded_ea_storage() {
    let (owner, h) = setup();
    let span = h.enter(7).unwrap();
    let mut actual = [0; COORDINATES];
    actual[1] = 3;
    actual[14] = 3;
    h.primitive(Primitive::Category(1), 3, &[0; COORDINATES], &actual, None);
    h.exit(span);
    let request = h.authority_request(3, 2).unwrap();
    h.request_operand(request, Primitive::Category(1), 2);
    h.primitive(Primitive::Category(1), 2, &actual, &actual, Some(failure()));
    let cause = h.finish_request(request, true).unwrap();
    h.handled(cause, h.origin_context(cause).unwrap());
    h.snapshot(9, &actual);
    let request = h.request_begin().unwrap();
    h.request_end(request);
    let initial = [1; MAX_LOCAL];
    let final_state = [2; MAX_LOCAL];
    let epoch = h.window(3, 9, &initial, &[5; MAX_LOCAL], None).unwrap();
    let cause = h
        .local(epoch, &initial, &final_state, Some(failure()))
        .unwrap();
    h.handled(cause, 0);
    h.close(epoch, &final_state);
    let p = owner.report();
    assert_eq!(p.invalid, 0);
    let p = p.slab.unwrap();
    assert_eq!(p[SNAPSHOTS + 18], 41);
    assert_eq!(p[SNAPSHOTS + 42], 41);
    assert_eq!(p[SNAPSHOTS + 48 + 18], 41);
    assert_eq!(p[CLOSED + 18], 41);
    assert!(h.finish_p_expected_blocked(2));
    assert!(h.begin_ea(42));
    let switched = owner.report().slab.unwrap();
    assert_eq!(&switched[2..96], &p[2..96]);
    assert_eq!(&switched[HEADER..], &p[HEADER..]);
    assert_eq!(switched[1], 42);
    assert_eq!(switched[P_TRANSACTION], 41);
    assert_eq!(switched[EA_TRANSACTION], 42);
    assert!(switched[P_CLOSE_SEQUENCE] > p[0]);
    assert!(switched[EA_START_SEQUENCE] > switched[P_CLOSE_SEQUENCE]);

    complete_ea_controls(&h);
    assert!(h.finish_ea(13, None));
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.compiler[0], 0);
    assert_eq!(report.scalar_bytes, 565_760);
    let cells = report.slab.unwrap();
    assert_eq!(&cells[INITIAL..96], &p[INITIAL..96]);
    assert_eq!(&cells[SNAPSHOTS..EPOCHS + 256], &p[SNAPSHOTS..EPOCHS + 256]);
    assert_eq!(
        &cells[DIMENSIONS..CAUSES + 2 * 96],
        &p[DIMENSIONS..CAUSES + 2 * 96]
    );
    assert_eq!(cells[2], p[2] + 1);
    assert_eq!(cells[10], p[10] + 4);
    assert_eq!(cells[9], p[9] + 4);
    assert_eq!(cells[LIFECYCLE], EA_CLOSED);
    assert_eq!(cells[EA_DISPOSITION], EXPECTED_EA_CONTROLS_COMPLETE);
    assert_eq!(cells[EA_TERMINAL_STAGE], 13);
    assert!(cells[EA_CLOSE_SEQUENCE] > switched[EA_START_SEQUENCE]);
    assert_eq!(cells[0], cells[EA_CLOSE_SEQUENCE]);
    assert_eq!(cells[CONTEXT_FOOTER], 0);
}

#[test]
fn nd16_lifecycle_p_close_rejects_each_live_obligation_atomically() {
    for case in 0..17 {
        let (owner, h) = setup();
        match case {
            0 => {
                h.enter(7).unwrap();
            }
            1 => {
                h.request_begin().unwrap();
            }
            2 => {
                h.authority_request(3, 2).unwrap();
            }
            3 => {
                h.window(3, 1, &[0], &[1], None).unwrap();
            }
            4 | 5 => {
                let epoch = h.window(3, 1, &[0], &[1], None).unwrap();
                let cause = h.local(epoch, &[0], &[0], Some(failure())).unwrap();
                if case == 5 {
                    h.propagate(cause, 0, 7).unwrap();
                }
                h.close(epoch, &[0]);
            }
            _ => {
                let field = match case {
                    6 => 90,
                    7 => FT_OPERATION,
                    8 => FT_EXPECTATION,
                    9 => PENDING_SCOPE_EPOCH,
                    10 => PENDING_SCOPE_INVOCATION,
                    11 => INVOCATION_DEPTH,
                    12 => ACTIVE_SCOPES,
                    13 => ACTIVE_BUDGETS,
                    14 => TLS_INVALID,
                    15 => CONTEXT_FOOTER,
                    _ => 11,
                };
                h.with(|cells| {
                    cells[field] = 1;
                    Ok(())
                })
                .unwrap();
            }
        }
        rejected_without_slab_change(&owner, || {
            assert!(!h.finish_p_expected_blocked(2));
        });
        assert_eq!(owner.report().slab.unwrap()[LIFECYCLE], P_ACTIVE);
    }
}

#[test]
fn nd16_lifecycle_transitions_are_single_use_and_never_wrap() {
    for case in 0..10 {
        let (owner, h) = setup();
        match case {
            0 => rejected_without_slab_change(&owner, || h.begin(99, &[9; COORDINATES])),
            1 => rejected_without_slab_change(&owner, || {
                assert!(!h.finish_p_expected_blocked(3));
            }),
            2 => rejected_without_slab_change(&owner, || {
                assert!(!h.begin_ea(42));
            }),
            3 => {
                owner.slab.lock().unwrap()[0] = u64::MAX;
                rejected_without_slab_change(&owner, || {
                    assert!(!h.finish_p_expected_blocked(2));
                });
            }
            4 | 5 | 6 => {
                assert!(h.finish_p_expected_blocked(2));
                rejected_without_slab_change(&owner, || {
                    if case == 6 {
                        assert!(!h.finish_p_expected_blocked(2));
                    } else {
                        assert!(!h.begin_ea(if case == 4 { 0 } else { 41 }));
                    }
                });
            }
            7 => {
                assert!(h.finish_p_expected_blocked(2));
                owner.slab.lock().unwrap()[0] = u64::MAX;
                rejected_without_slab_change(&owner, || {
                    assert!(!h.begin_ea(42));
                });
            }
            8 => {
                start_ea(&h);
                rejected_without_slab_change(&owner, || {
                    assert!(!h.begin_ea(43));
                });
            }
            _ => {
                start_ea(&h);
                complete_ea_controls(&h);
                owner.slab.lock().unwrap()[0] = u64::MAX;
                rejected_without_slab_change(&owner, || {
                    assert!(!h.finish_ea(13, None));
                });
            }
        }
    }
    let (owner, h) = setup();
    let epoch = h.window(3, 1, &[0], &[1], None).unwrap();
    let cause = h.local(epoch, &[0], &[0], Some(failure())).unwrap();
    let cause = h.propagate(cause, 0, 7).unwrap();
    h.commit_failure(cause, 7, 2, 3);
    h.close(epoch, &[0]);
    let before = owner.report();
    assert_eq!(before.compiler[0], 2);
    assert!(!h.finish_p_expected_blocked(2));
    let after = owner.report();
    assert_eq!(after.slab, before.slab);
    assert_eq!(after.compiler, before.compiler);
    assert_ne!(after.invalid, 0);
}

#[test]
fn nd16_lifecycle_stale_p_producers_cannot_write_ea_ledgers_or_record1() {
    for case in 0..22 {
        let (owner, h) = setup();
        let span = h.enter(7).unwrap();
        h.exit(span);
        let generic = h.request_begin().unwrap();
        h.request_end(generic);
        let request = h.authority_request(1, 0).unwrap();
        h.request_operand(request, Primitive::Category(0), 0);
        h.primitive(
            Primitive::Category(0),
            0,
            &[0; COORDINATES],
            &[0; COORDINATES],
            None,
        );
        h.finish_request(request, false);
        let epoch = h.window(3, 1, &[0], &[1], None).unwrap();
        let cause = h.local(epoch, &[0], &[0], Some(failure())).unwrap();
        h.handled(cause, 0);
        h.close(epoch, &[0]);
        start_ea(&h);
        rejected_without_slab_change(&owner, || match case {
            0 | 1 => {
                let mut after = [0; COORDINATES];
                if case == 0 {
                    after[0] = 1;
                    after[14] = 1;
                }
                h.primitive(
                    Primitive::Category(0),
                    1,
                    &[0; COORDINATES],
                    &after,
                    if case == 1 { Some(failure()) } else { None },
                );
            }
            2 => h.snapshot(1, &[0; COORDINATES]),
            3 => {
                assert!(h.enter(7).is_none());
            }
            4 => h.exit(span),
            5 => {
                assert!(h.request_begin().is_none());
            }
            6 => h.request_end(generic),
            7 => {
                assert!(h.authority_request(1, 0).is_none());
            }
            8 => {
                assert!(h.active_request(1, 0).is_none());
            }
            9 => h.request_operand(request, Primitive::Category(0), 0),
            10 => h.normalization_failure(request, failure(), &[0; COORDINATES]),
            11 => h.mirror_failure(request, failure(), &[0; 6], &[0; 6]),
            12 => {
                assert!(h.finish_request(request, false).is_none());
            }
            13 => {
                assert!(h.addition_failure(u64::MAX, 1).is_none());
            }
            14 => h.suppressed(),
            15 => {
                assert!(h.window(3, 1, &[0], &[1], Some(epoch)).is_none());
            }
            16 => {
                assert!(h.local(epoch, &[0], &[0], None).is_none());
            }
            17 => h.close(epoch, &[0]),
            18 => h.handled(cause, 0),
            19 => {
                assert!(h.propagate(cause, 0, 7).is_none());
            }
            20 => h.commit_failure(cause, 0, 2, 3),
            _ => h.unknown_failure(41, 2, 3),
        });
    }
}

#[test]
fn nd16_lifecycle_ea_finish_requires_exact_expectations_and_quiescent_footer() {
    for case in 0..21 {
        let (owner, h) = setup();
        start_ea(&h);
        complete_ea_controls(&h);
        match case {
            0..=12 => {
                h.with(|cells| {
                    match case {
                        0 => cells[FT_COMPLETED] &= !(1 << 13),
                        1 => cells[FT_SUCCEEDED] |= 1 << 4,
                        2 => cells[FT_EXPECTED_ERRORS] &= !(1 << 9),
                        3 => cells[FT_OPERATION] = 1,
                        4 => cells[FT_EXPECTATION] = 1,
                        5 => cells[PENDING_SCOPE_EPOCH] = 1,
                        6 => cells[PENDING_SCOPE_INVOCATION] = 1,
                        7 => cells[INVOCATION_DEPTH] = 1,
                        8 => cells[ACTIVE_SCOPES] = 1,
                        9 => cells[ACTIVE_BUDGETS] = 1,
                        10 => cells[TLS_INVALID] = 1,
                        11 => cells[CONTEXT_INSTALL] = 91,
                        _ => cells[CONTEXT_FOOTER] = 1,
                    }
                    Ok(())
                })
                .unwrap();
            }
            13 => {
                h.window(77, 1, &[0], &[1], None).unwrap();
            }
            14 => {
                let epoch = h.window(77, 1, &[0], &[1], None).unwrap();
                h.local(epoch, &[0], &[0], Some(failure())).unwrap();
                h.close(epoch, &[0]);
            }
            15 => {
                h.with(|cells| {
                    cells[CONTEXT_INSTALL] = 91;
                    Ok(())
                })
                .unwrap();
            }
            16 => h.invalidate(Invalid::Busy),
            17 => {
                h.with(|cells| {
                    cells[LAST_EXPECTED_EA_CAUSE] = 0;
                    Ok(())
                })
                .unwrap();
            }
            18 => {
                h.with(|cells| {
                    cells[LAST_EXPECTED_EA_CONTEXT] += 1;
                    Ok(())
                })
                .unwrap();
            }
            _ => {}
        }
        rejected_without_slab_change(&owner, || {
            let stage = if case == 19 { 12 } else { 13 };
            let footer = match case {
                15 => Some(92),
                20 => Some(0),
                _ => None,
            };
            assert!(!h.finish_ea(stage, footer));
        });
    }
    let (owner, h) = setup();
    start_ea(&h);
    complete_ea_controls(&h);
    h.with(|cells| {
        cells[CONTEXT_INSTALL] = 91;
        Ok(())
    })
    .unwrap();
    assert!(h.finish_ea(13, Some(91)));
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.compiler[0], 0);
    let cells = report.slab.unwrap();
    assert_eq!(cells[CONTEXT_FOOTER], cells[EA_CLOSE_SEQUENCE]);
    assert_ne!(cells[CONTEXT_FOOTER], 0);
    rejected_without_slab_change(&owner, || {
        assert!(!h.finish_ea(13, Some(91)));
    });
}

#[test]
fn nd16_lifecycle_ea_causes_stay_provisional_until_handled_and_close_tokens_expire() {
    let (owner, h) = setup();
    start_ea(&h);
    let epoch = h.window(77, 1, &[0], &[1], None).unwrap();
    let cause = h.local(epoch, &[0], &[0], Some(failure())).unwrap();
    let provisional = owner.report();
    assert_eq!(provisional.invalid, 0);
    assert_eq!(provisional.compiler[0], 0);
    assert_eq!(provisional.slab.unwrap()[CAUSES + 4], 1);
    let cause = h.propagate(cause, 0, 91).unwrap();
    h.handled(cause, 91);
    h.close(epoch, &[0]);
    let handled = owner.report();
    assert_eq!(handled.invalid, 0);
    assert_eq!(handled.compiler[0], 0);
    assert_eq!(handled.slab.unwrap()[CAUSES + 4], 3);
    complete_ea_controls(&h);
    assert!(h.finish_ea(13, None));
    rejected_without_slab_change(&owner, || {
        assert!(h.local(epoch, &[0], &[0], None).is_none());
        assert!(h.propagate(cause, 91, 92).is_none());
        h.handled(cause, 91);
        h.close(epoch, &[0]);
        assert!(h.window(77, 1, &[0], &[1], None).is_none());
        h.commit_failure(cause, 91, 13, 3);
        h.unknown_failure(42, 13, 3);
    });
}
