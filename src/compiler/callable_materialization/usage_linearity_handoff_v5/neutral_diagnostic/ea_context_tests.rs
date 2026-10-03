use super::*;

fn reset_tls() {
    ROUTE.with(|cell| {
        let mut route = cell.borrow_mut();
        route.handle = None;
        route.words.fill(0);
        for frame in &mut route.frames {
            frame.fill(0);
        }
    });
    FAULTS.with(|faults| faults.set(0));
}

fn setup(ea: bool) -> (Owner, Handle, ContextGuard) {
    reset_tls();
    let owner = Owner::new().unwrap();
    let h = owner.handle();
    h.begin(1, &[0; 16]);
    if ea {
        assert!(h.finish_p_expected_blocked(2));
        assert!(h.begin_ea(2));
    }
    let context = ContextGuard::install(h.clone());
    (owner, h, context)
}

fn semantic(detail: u64) -> ErrorInfo {
    ErrorInfo {
        failure: NativeFailure {
            code: 9,
            resource: 0,
            limit: 0,
            amount: 0,
        },
        presence: 0,
        detail,
        lane: 0,
        prior: 0,
    }
}

fn p_error() -> ErrorInfo {
    ErrorInfo {
        failure: NativeFailure {
            code: 1,
            resource: 7,
            limit: 0,
            amount: 1,
        },
        presence: LIMIT | AMOUNT,
        detail: 0,
        lane: 0,
        prior: 0,
    }
}

#[test]
fn nd16_tls_no_context_is_inert_and_native_result_runs_once() {
    reset_tls();
    let executions = Cell::new(0);
    let classifications = Cell::new(0);
    let result: Result<u64, u64> = call(
        11,
        12,
        || {
            executions.set(executions.get() + 1);
            assert!(with_route(|_| 1).is_none());
            Err(73)
        },
        |_| {
            classifications.set(classifications.get() + 1);
            p_error()
        },
    );
    assert_eq!(result, Err(73));
    assert_eq!(executions.get(), 1);
    assert_eq!(classifications.get(), 1);
    ROUTE.with(|cell| assert!(cell.borrow().handle.is_none()));
    FAULTS.with(|faults| assert_eq!(faults.get(), 0));
}

#[test]
fn nd16_tls_double_install_and_reentry_retain_invalid_without_record_one() {
    let (owner, h, context) = setup(false);
    let rejected = ContextGuard::install(h.clone());
    drop(rejected);
    assert!(!context.finish_control());
    let report = owner.report();
    assert_ne!(report.invalid & (1 << Invalid::MismatchedState as u64), 0);
    assert_eq!(report.compiler[0], 0);

    let (owner, _, context) = setup(false);
    assert_eq!(with_route(|_| with_route(|_| 9)), Some(None));
    assert!(!context.finish_control());
    let report = owner.report();
    assert_ne!(report.invalid & (1 << Invalid::Busy as u64), 0);
    assert_eq!(report.diagnostic[4], Invalid::Busy as u64);
    assert_eq!(report.compiler[0], 0);
}

#[test]
fn nd16_tls_exact_nested_err_and_cleanup_ok_keep_one_origin_and_handle_it() {
    let (owner, h, context) = setup(true);
    let operation = super::operation(0, 11);
    let operation_context = operation.context();
    let executions = Cell::new(0);
    let classifications = Cell::new(0);
    let expected = semantic(2);
    let result: Result<(), ErrorInfo> = call(
        21,
        211,
        || {
            executions.set(executions.get() + 1);
            call(
                31,
                311,
                || {
                    executions.set(executions.get() + 1);
                    ROUTE.with(|cell| assert!(cell.try_borrow_mut().is_ok()));
                    assert!(h.slab.upgrade().unwrap().try_lock().is_ok());
                    assert!(origin(32, OriginKind::Semantic, expected, None).is_some());
                    Err(expected)
                },
                |error| {
                    classifications.set(classifications.get() + 1);
                    *error
                },
            )
        },
        |error| {
            classifications.set(classifications.get() + 1);
            *error
        },
    );
    assert_eq!(result, Err(expected));
    let cleanup: Result<(), ErrorInfo> = call(
        41,
        411,
        || {
            executions.set(executions.get() + 1);
            Ok(())
        },
        |error| *error,
    );
    assert!(cleanup.is_ok());
    let cause = operation
        .handle_expected(32, expected, result == Err(expected))
        .unwrap();
    assert_eq!(executions.get(), 3);
    assert_eq!(classifications.get(), 2);
    assert!(context.finish_control());
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.compiler[0], 0);
    let cells = report.slab.unwrap();
    assert_eq!(cells[10], 1);
    assert_eq!(cells[9], 1);
    let row = CAUSES + (cause.row as usize - 1) * 96;
    assert_eq!(cells[row + 4], 3);
    assert_eq!(cells[row + 5], operation_context);
    assert_ne!(cells[row + 14], operation_context);
    assert_eq!(cells[row + 91], 32);
    assert_eq!(cells[row + 90], 0);
    assert_eq!(cells[FT_COMPLETED], 0);
    assert_eq!(cells[FT_EXPECTED_ERRORS], 0);
    assert_eq!(cells[CONTEXT_FOOTER], 0);
    assert_eq!(cells[LIFECYCLE], EA_ACTIVE);
}

#[test]
fn nd16_tls_origin_presence_may_exceed_native_return_and_wrong_detail_is_invalid() {
    let (owner, h, context) = setup(true);
    let operation = super::operation(0, 51);
    let mut marker = BudgetMarker::open(52, 1, &[0; 30], &[100; 14]);
    let token = marker.token().unwrap();
    let origin_info = ErrorInfo {
        failure: NativeFailure {
            code: 4,
            resource: 9,
            limit: 1,
            amount: 2,
        },
        presence: LIMIT | AMOUNT,
        detail: 0,
        lane: 0,
        prior: 0,
    };
    let mut returned = origin_info;
    returned.failure.amount = 0;
    returned.presence = LIMIT;
    let result: Result<(), ErrorInfo> = call(
        53,
        531,
        || {
            marker.select();
            let cause =
                with_route(|h| h.local(token.epoch, &[0; 30], &[0; 30], Some(origin_info.failure)))
                    .flatten();
            assert!(origin(54, OriginKind::Budget, origin_info, cause).is_some());
            Err(returned)
        },
        |error| *error,
    );
    assert_eq!(result, Err(returned));
    assert!(current_budget().is_none());
    marker.final_snapshot(&[0; 30], 55);
    drop(marker);
    assert!(operation.handle_expected(54, returned, true).is_some());
    assert!(context.finish_control());
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.window(0).unwrap()[192], 4);
    assert_eq!(report.compiler[0], 0);

    let (owner, _, context) = setup(true);
    let operation = super::operation(0, 61);
    let result: Result<(), ErrorInfo> = call(
        62,
        621,
        || {
            origin(63, OriginKind::Semantic, semantic(2), None);
            Err(semantic(3))
        },
        |error| *error,
    );
    assert_eq!(result, Err(semantic(3)));
    drop(operation);
    assert!(!context.finish_control());
    let report = owner.report();
    assert_ne!(report.invalid & (1 << Invalid::CauseLink as u64), 0);
    assert_eq!(report.compiler[0], 0);
    assert_eq!(report.slab.unwrap()[CAUSES + 4], 1);
}

#[test]
fn nd16_tls_sixteen_frame_bound_and_sequence_overflow_do_not_skip_native_body() {
    fn nested(level: u64, count: &Cell<u64>) {
        let guard = CallGuard::begin(100 + level);
        count.set(count.get() + 1);
        if level < 17 {
            nested(level + 1, count);
        }
        guard.finish(false);
    }
    let (owner, _, context) = setup(false);
    let count = Cell::new(0);
    nested(1, &count);
    assert_eq!(count.get(), 17);
    assert!(!context.finish_control());
    let report = owner.report();
    assert_ne!(report.invalid & (1 << Invalid::Capacity as u64), 0);
    assert_eq!(report.compiler[0], 0);

    let (owner, h, context) = setup(false);
    h.with(|cells| {
        cells[0] = u64::MAX;
        Ok(())
    });
    let count = Cell::new(0);
    let result: Result<u64, ErrorInfo> = call(
        201,
        202,
        || {
            count.set(count.get() + 1);
            Ok(88)
        },
        |error| *error,
    );
    assert_eq!(result, Ok(88));
    assert_eq!(count.get(), 1);
    assert!(!context.finish_control());
    let report = owner.report();
    assert_ne!(report.invalid & (1 << Invalid::Arithmetic as u64), 0);
    assert_eq!(report.slab.unwrap()[0], u64::MAX);
}

#[test]
fn nd16_tls_constructor_scope_publication_and_pre_meter_policy_are_explicit() {
    let (owner, h, context) = setup(true);
    let operation = super::operation(0, 301);
    let mut constructor = ConstructorGuard::new(301);
    let token = constructor
        .pending(1001, 301, &[0; 17], &[100; 21])
        .unwrap();
    assert_eq!(current_scope(1001), Some(token));
    constructor.moving();
    constructor.publish(2001);
    assert_eq!(current_scope(2001), Some(token));
    constructor.finish(true);
    h.ea_scope_retire(token, 2001, &[0; 17], false);
    assert!(operation.finish(false).is_none());
    assert!(context.finish_control());
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.window(0).unwrap()[193], 2001);
    assert_eq!(report.window(0).unwrap()[192], 4);
    assert!(
        report.slab.unwrap()[OWNERS..CAUSES]
            .iter()
            .all(|value| *value == 0)
    );

    let (owner, _, context) = setup(true);
    let operation = super::operation(0, 311);
    let constructor = ConstructorGuard::new(311);
    let info = ErrorInfo {
        failure: NativeFailure {
            code: 2,
            resource: 0,
            limit: 0,
            amount: 0,
        },
        presence: 0,
        detail: 0,
        lane: 0,
        prior: 0,
    };
    assert!(origin(312, OriginKind::Policy, info, None).is_some());
    constructor.finish(false);
    assert!(operation.handle_expected(312, info, true).is_some());
    assert!(context.finish_control());
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.slab.unwrap()[2], 0);
}

#[test]
fn nd16_tls_p_permit_preserves_history_and_commits_only_its_exact_pending_return() {
    let (owner, h, context) = setup(false);
    h.snapshot(401, &[0; 16]);
    let epoch = h.window(10, 402, &[0], &[1], None).unwrap();
    h.close(epoch, &[0]);
    let before = owner.report().window(0).unwrap().to_vec();
    prepare_return().unwrap().finish_expected();
    assert_eq!(owner.report().compiler[0], 0);
    assert!(h.finish_p_expected_blocked(2));
    assert!(context.begin_ea(2));
    assert!(context.finish_control());
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.window(0).unwrap(), before);
    assert_eq!(report.slab.unwrap()[SNAPSHOTS + 2 * 24 + 18], 1);

    let (owner, _, context) = setup(false);
    let permit = context.prepare_return().unwrap();
    let expected = p_error();
    let result: Result<(), ErrorInfo> = call(
        411,
        412,
        || {
            origin(413, OriginKind::POrigin, expected, None);
            Err(expected)
        },
        |error| *error,
    );
    assert_eq!(result, Err(expected));
    let cause = permit.cause().unwrap();
    let root = permit.context();
    let cleanup: Result<(), ErrorInfo> = call(414, 415, || Ok(()), |error| *error);
    assert!(cleanup.is_ok());
    assert_eq!(permit.cause(), Some(cause));
    permit.unexpected(2, 17, Some(cause), root);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.compiler[0], 2);
    assert_eq!(&report.compiler[7..14], &[1, 7, 1, 0, root, 2, 17]);
    assert_eq!(report.slab.unwrap()[CAUSES + 4], 4);
    assert!(!context.finish_control());
}

#[test]
fn nd16_tls_p_permit_unknown_busy_expired_and_stale_never_invent_origin() {
    let (owner, _, context) = setup(false);
    let permit = prepare_return().unwrap();
    let lock = owner.slab.try_lock().unwrap();
    permit.unexpected(2, 31, None, 0);
    drop(lock);
    let report = owner.report();
    assert_eq!(report.compiler[0], 2);
    assert_eq!(&report.compiler[4..14], &[1, 0, 0, 0, 0, 0, 0, 0, 2, 31]);
    assert_ne!(report.invalid & (1 << Invalid::Busy as u64), 0);
    assert!(!context.finish_control());

    let (owner, h, context) = setup(false);
    let permit = prepare_return().unwrap();
    drop(owner);
    permit.unexpected(2, 31, None, 0);
    assert_eq!(h.emergency.compiler.read()[0], 2);
    assert_ne!(
        h.emergency.invalid.load(Ordering::Relaxed) & (1 << Invalid::Unavailable as u64),
        0
    );
    assert!(!context.finish_control());

    let (owner, h, context) = setup(false);
    let permit = prepare_return().unwrap();
    assert!(!h.finish_p_expected_blocked(2)); // The live frame is a real switch barrier.
    permit.finish_expected();
    assert_eq!(owner.report().compiler[0], 0);
    assert!(!context.finish_control());

    let (owner, h, context) = setup(false);
    let permit = prepare_return().unwrap();
    // Fault injection: a stale P capability against a readable EA namespace.
    h.with(|cells| {
        cells[1] = 2;
        cells[EA_TRANSACTION] = 2;
        cells[LIFECYCLE] = EA_ACTIVE;
        Ok(())
    });
    permit.unexpected(2, 31, None, 0);
    let report = owner.report();
    assert_eq!(report.compiler[0], 0);
    assert_ne!(
        report.invalid & (1 << Invalid::UnexpectedProducer as u64),
        0
    );
    assert!(!context.finish_control());
}

#[test]
fn nd16_tls_p_erased_conversion_retains_typed_origin_without_fabricated_error() {
    let (owner, _, context) = setup(false);
    let operation = super::operation(0, 501);
    let info = p_error();
    let result: Result<(), u64> = call_mapped_erased(502, 503, || {
        let native: Result<(), ErrorInfo> = call(
            504,
            505,
            || {
                origin(506, OriginKind::PMeet, info, None);
                Err(info)
            },
            |error| *error,
        );
        native.map_err(|_| 99)
    });
    assert_eq!(result, Err(99));
    let cause = operation.handle_expected(506, info, true).unwrap();
    assert!(context.finish_control());
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.compiler[0], 0);
    let cells = report.slab.unwrap();
    let row = CAUSES + (cause.row as usize - 1) * 96;
    assert_eq!(cells[row + 6], 1);
    assert_eq!(cells[row + 7], 7);
    assert_eq!(cells[row + 13], OriginKind::PMeet as u64);
    assert_eq!(cells[LAST_EXPECTED_EA_CAUSE], 0);
    assert_eq!(cells[P_DISPOSITION], 0);
    assert_eq!(cells[LIFECYCLE], P_ACTIVE);
}

#[test]
fn nd16_tls_selected_observer_empty_same_and_collision_use_explicit_tokens() {
    fn captured_observer(h: &Handle, site: u64) -> (Epoch, Cause) {
        let epoch = h.window(1, site, &[0], &[1], None).unwrap();
        let cause = h.local(epoch, &[0], &[0], Some(p_error().failure)).unwrap();
        // Pure sink control of the old AO metadata, not a native-hook receipt.
        h.with(|cells| {
            let row = cause_base(cells, cause)?;
            cells[row + 13] = 1;
            cells[row + 14] = site;
            cells[row + 15] = cause.sequence;
            Ok(())
        });
        (epoch, cause)
    }
    let (owner, h, context) = setup(false);
    let operation = super::operation(0, 601);
    let invocation = operation.context();
    let (epoch, selected) = captured_observer(&h, 602);
    assert_eq!(attach_selected_observer(selected, 603), Some(selected));
    assert_eq!(attach_selected_observer(selected, 603), Some(selected));
    h.close(epoch, &[0]);
    assert_eq!(
        operation.handle_expected(603, p_error(), true),
        Some(selected)
    );
    assert!(context.finish_control());
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    let cells = report.slab.unwrap();
    assert_eq!(cells[10], 1);
    assert_eq!(cells[CAUSES + 5], invocation);
    assert_eq!(cells[CAUSES + 13], 1);
    assert_eq!(cells[CAUSES + 14], 602);

    let (owner, h, context) = setup(false);
    let operation = super::operation(0, 611);
    let local = origin(612, OriginKind::PDerivation, p_error(), None).unwrap();
    let (_, selected) = captured_observer(&h, 613);
    assert!(attach_selected_observer(selected, 614).is_none());
    let report = owner.report();
    assert_ne!(report.invalid & (1 << Invalid::CauseLink as u64), 0);
    assert_eq!(report.compiler[0], 0);
    let cells = report.slab.unwrap();
    let own_row = CAUSES + (local.row as usize - 1) * 96;
    let selected_row = CAUSES + (selected.row as usize - 1) * 96;
    assert_eq!(cells[own_row + 4], 1);
    assert_eq!(cells[own_row + 5], operation.context());
    assert_eq!(cells[selected_row + 4], 1);
    assert_eq!(cells[selected_row + 5], 0);
    drop(operation);
    assert!(!context.finish_control());
}

#[test]
fn nd16_tls_direct_primitive_requires_invocation_and_consistent_request_header() {
    for inconsistent in [false, true] {
        let (owner, h, context) = setup(false);
        if inconsistent {
            h.with(|cells| {
                cells[12] = 1;
                Ok(())
            });
        }
        observe_primitive(
            &h,
            Primitive::Category(0),
            1,
            &[0; 16],
            &[0; 16],
            Some(NativeFailure {
                code: 1,
                resource: 1,
                limit: 0,
                amount: 1,
            }),
            0x5521,
        );
        let report = owner.report();
        assert_ne!(
            report.invalid
                & (1 << if inconsistent {
                    Invalid::RequestLink as u64
                } else {
                    Invalid::CauseLink as u64
                }),
            0
        );
        assert_eq!(report.slab.as_ref().unwrap()[10], 0);
        assert_eq!(report.compiler[0], 0);
        assert!(!context.finish_control());
    }
}

#[test]
fn nd16_tls_observer_selection_requires_completed_explicit_request() {
    let mut info = p_error();
    info.failure.resource = 1;
    // Valid completed request retains its original sequence, then joins this
    // invocation exactly once. Re-selecting that same cause is idempotent.
    let (owner, h, context) = setup(false);
    let operation = super::operation(0, 621);
    let request = h.authority_request(1, 1).unwrap();
    h.request_operand(request, Primitive::Category(0), 1);
    h.primitive(
        Primitive::Category(0),
        1,
        &[0; 16],
        &[0; 16],
        Some(info.failure),
    );
    let cause = h.finish_request(request, true).unwrap();
    assert_eq!(attach_selected_observer(cause, 622), Some(cause));
    assert_eq!(attach_selected_observer(cause, 622), Some(cause));
    assert_eq!(operation.handle_expected(622, info, true), Some(cause));
    assert!(context.finish_control());
    assert_eq!(owner.report().invalid, 0);

    // The explicit cause exists during a live request but cannot leave it.
    let (owner, h, context) = setup(false);
    let operation = super::operation(0, 631);
    let request = h.authority_request(1, 1).unwrap();
    h.request_operand(request, Primitive::Category(0), 1);
    h.primitive(
        Primitive::Category(0),
        1,
        &[0; 16],
        &[0; 16],
        Some(info.failure),
    );
    let cause = h
        .with(|cells| {
            let row = cells[11];
            let base = CAUSES + (row as usize - 1) * 96;
            Ok(Cause {
                namespace: cells[NAMESPACE],
                transaction: cells[1],
                epoch: 0,
                sequence: cells[base + 3],
                row,
            })
        })
        .unwrap();
    assert!(attach_selected_observer(cause, 632).is_none());
    assert_eq!(h.finish_request(request, true), Some(cause));
    assert_ne!(owner.report().invalid & (1 << Invalid::CauseLink as u64), 0);
    assert_eq!(owner.report().compiler[0], 0);
    drop(operation);
    assert!(!context.finish_control());
}
#[test]
fn nd16_tls_unknown_nested_error_keeps_outer_failure_and_cleans_only_current_root() {
    let (owner, _, context) = setup(false);
    let permit = context.prepare_return().unwrap();
    let native: Result<(), u64> = call_mapped_erased(0x7501, 0x7502, || Err(91));
    assert_eq!(native, Err(91));
    assert!(permit.cause().is_none());
    permit.unexpected(7, 91, None, 0);
    let report = owner.report();
    assert_eq!(report.compiler[0], 2);
    assert_eq!(&report.compiler[4..14], &[1, 0, 0, 0, 0, 0, 0, 0, 7, 91]);
    assert_eq!(&report.compiler[2..4], &[0, 0]);
    assert_eq!(report.diagnostic[0], 2);
    assert_ne!(report.invalid & (1 << Invalid::CauseLink as u64), 0);
    assert_eq!(report.slab.unwrap()[INVOCATION_DEPTH], 0);
    ROUTE.with(|cell| {
        let tls = cell.borrow();
        assert_eq!(tls.words[DEPTH], 0);
        assert!(tls.frames.iter().all(|frame| frame.iter().all(|v| *v == 0)));
    });
    assert!(!context.finish_control());

    // A stale permit cannot claim a same-depth root belonging to another install.
    let (owner, _, context) = setup(false);
    let permit = context.prepare_return().unwrap();
    ROUTE.with(|cell| cell.borrow_mut().words[2] += 1);
    permit.unexpected(7, 91, None, 0);
    assert_eq!(owner.report().compiler[0], 0);
    assert_ne!(owner.report().invalid, 0);
    drop(context);
    reset_tls();
}

#[test]
fn nd16_tls_unknown_child_fallback_preserves_the_first_fixed_failure() {
    let (owner, h, context) = setup(false);
    let permit = context.prepare_return().unwrap();
    h.unknown_failure(1, 5, 88);
    let first = owner.report().compiler;
    let native: Result<(), u64> = call_mapped_erased(0x7503, 0x7504, || Err(91));
    assert_eq!(native, Err(91));
    permit.unexpected(7, 91, None, 0);
    assert_eq!(owner.report().compiler, first);
    assert!(!context.finish_control());
}
#[test]
fn nd16_tls_stale_p_permit_cannot_publish_or_retire_another_owner_root() {
    let (old_owner, _, old_context) = setup(false);
    let stale = old_context.prepare_return().unwrap();
    drop(old_context); // Retires routing but cannot confer authority on stale.
    let (owner, _, context) = setup(false);
    let current = context.prepare_return().unwrap();
    let expected_root = current.context();
    stale.unexpected(7, 91, None, 0);
    assert_eq!(old_owner.report().compiler[0], 0);
    assert_eq!(owner.report().compiler[0], 0);
    ROUTE.with(|cell| {
        let tls = cell.borrow();
        assert_eq!(tls.words[DEPTH], 1);
        assert_eq!(tls.frames[0][0], expected_root);
    });
    current.finish_expected();
    assert!(context.finish_control());
}
