//! Finite actual-native controls. These do not execute the original FT subject.
//! finish_control removes a quiescent route without claiming FT completion.
use super::*;
use neutral_native::nd;

fn observed<T>(body: impl FnOnce() -> T) -> (T, nd::Report) {
    let owner = nd::Owner::new().unwrap();
    let handle = owner.handle();
    handle.begin(1, &[0; 16]);
    assert!(handle.finish_p_expected_blocked(2)); // pure lifecycle control prelude
    assert!(handle.begin_ea(2));
    let context = context::ContextGuard::install(handle);
    let value = body(); // all native owners inside this closure die before teardown
    assert!(context.finish_control());
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.compiler[0], 0); // expected controls never publish native error
    let cells = report.slab.as_ref().unwrap();
    assert_eq!(cells[nd::LIFECYCLE], nd::EA_ACTIVE); // explicitly partial control
    assert_eq!(cells[nd::FT_COMPLETED], 0);
    assert_eq!(cells[nd::FT_EXPECTED_ERRORS], 0);
    assert_eq!(cells[nd::CONTEXT_FOOTER], 0);
    assert_eq!(cells[nd::ACTIVE_SCOPES], 0);
    assert_eq!(cells[nd::ACTIVE_BUDGETS], 0);
    assert_eq!(cells[nd::INVOCATION_DEPTH], 0);
    (value, report)
}

fn result<T>(
    site: Site,
    expected_origin: Option<Site>,
    native: impl FnOnce() -> Result<T>,
) -> Result<T> {
    let guard = context::operation(0, site as u64);
    let value = native();
    assert_eq!(value.is_err(), expected_origin.is_some());
    if let Err(error) = &value {
        guard.handle_expected(
            expected_origin.unwrap() as u64,
            neutral_native::classify(error),
            true,
        );
    } else {
        guard.finish(false);
    }
    value
}

fn scope(limits: Limits) -> Scope {
    result(Site::ScopeNew, None, || Scope::new(limits)).unwrap()
}
fn denied(resource: usize, prior: u64, amount: u64, limit: u64) -> Error {
    Error::Limit {
        lane: Lane::A,
        resource,
        prior,
        amount,
        limit,
    }
}
fn baseline_one() -> Accounting {
    let mut a = Accounting::default();
    a.work[0][VISIT] = 2;
    a.work[0][CLEANUP] = 2;
    a.combined = 4;
    a.live = METER_PAYLOAD + 1;
    a.peak = METER_PAYLOAD + 1;
    a
}
fn window(report: &nd::Report, kind: u64) -> &[u64] {
    let count = report.slab.as_ref().unwrap()[2] as usize;
    let mut rows = (0..count)
        .filter_map(|i| report.window(i))
        .filter(|r| r[191] == kind);
    let row = rows.next().expect("actual native epoch");
    assert!(rows.next().is_none());
    row
}

#[test]
fn nd16_ea_native_constructor_exact_and_four_atomic_refusals() {
    for short in 0..5 {
        let mut limits = Limits::default();
        limits.work[0][VISIT] = 1;
        limits.work[0][CLEANUP] = 1;
        limits.combined = 2;
        limits.live = METER_PAYLOAD;
        let expected = match short {
            0 => None,
            1 => {
                limits.work[0][VISIT] = 0;
                Some(denied(VISIT, 0, 1, 0))
            }
            2 => {
                limits.work[0][CLEANUP] = 0;
                Some(denied(CLEANUP, 0, 1, 0))
            }
            3 => {
                limits.combined = 1;
                Some(denied(7, 0, 2, 1))
            }
            _ => {
                limits.live = METER_PAYLOAD - 1;
                Some(denied(8, 0, METER_PAYLOAD, METER_PAYLOAD - 1))
            }
        };
        let plain = Scope::new(limits).map(|s| s.snapshot());
        let expected_origin = match short {
            0 => None,
            1 | 2 => Some(Site::ScopeResourceLimit),
            3 => Some(Site::ScopeCombinedLimit),
            _ => Some(Site::ScopeLiveLimit),
        };
        let (instrumented, report) = observed(|| {
            result(Site::ScopeNew, expected_origin, || Scope::new(limits)).map(|s| s.snapshot())
        });
        assert_eq!(instrumented, plain);
        let row = window(&report, 1);
        if let Some(error) = expected {
            assert_eq!(instrumented, Err(error));
            assert_eq!(&row[51..68], &[0; 17]);
            assert_eq!(&row[121..138], &[0; 17]);
            assert_eq!(&row[156..173], &[0; 17]);
            assert_eq!(row[192], 5); // actual stack Meter destructor, failed construction
            assert_eq!(row[10], 8);
            assert_eq!(row[15], neutral_native::classify(&error).failure.limit);
        } else {
            let mut expected = Accounting::default();
            expected.work[0][VISIT] = 1;
            expected.work[0][CLEANUP] = 1;
            expected.combined = 2;
            expected.live = METER_PAYLOAD;
            expected.peak = METER_PAYLOAD;
            assert_eq!(instrumented, Ok(expected));
            assert_eq!(&row[51..68], &neutral_native::scope_values(expected));
            assert_eq!(row[192], 4); // actual final Rc/Meter destructor
        }
    }
}

#[test]
fn nd16_ea_native_policy_refusal_has_no_fake_scope_window() {
    let mut limits = Limits::default();
    limits.owners += 1;
    let plain = Scope::new(limits).map(|s| s.snapshot());
    let (instrumented, report) = observed(|| {
        result(Site::ScopeNew, Some(Site::ScopePolicy), || {
            Scope::new(limits)
        })
        .map(|s| s.snapshot())
    });
    assert_eq!(plain, Err(Error::Policy));
    assert_eq!(instrumented, plain);
    assert_eq!(report.slab.as_ref().unwrap()[2], 0);
}

fn unknown_case(
    allowance: usize,
    read_limit: Option<u64>,
    repeat: bool,
) -> (Result<()>, Option<Result<()>>, Accounting, [u64; 30]) {
    let mut limits = Limits::default();
    if let Some(limit) = read_limit {
        limits.work[0][READ] = limit;
    }
    let s = scope(limits);
    let guard = context::operation(0, Site::BudgetNew as u64);
    let (mut marker, mut budget) = Budget::diagnostic_new(
        Ea4aBudgets::default().with_limit(Resource::MaximalUnknownObservations, allowance),
        1,
    )
    .unwrap();
    guard.finish(false);
    let guard = context::operation(0, Site::UnknownRecord as u64);
    marker.select();
    let first = unknown_record(&s, &mut budget, b"a", b"b", b"c");
    let first_result = first.as_ref().map(|_| ()).map_err(|e| *e);
    match &first {
        Ok(_) => {
            guard.finish(false);
        }
        Err(e) => {
            guard.handle_expected(
                if allowance == 0 {
                    Site::BudgetLimit
                } else {
                    Site::ScopeResourceLimit
                } as u64,
                neutral_native::classify(e),
                true,
            );
        }
    }
    drop(first); // success identity releases its native payload
    let second = if repeat {
        let guard = context::operation(0, Site::UnknownRecord as u64);
        marker.select();
        let next = unknown_record(&s, &mut budget, b"a", b"b", b"c");
        let result = next.as_ref().map(|_| ()).map_err(|e| *e);
        match &next {
            Ok(_) => {
                guard.finish(false);
            }
            Err(e) => {
                guard.handle_expected(Site::BudgetLimit as u64, neutral_native::classify(e), true);
            }
        }
        drop(next);
        Some(result)
    } else {
        None
    };
    let counts = budget.diagnostic_values();
    marker.final_snapshot(&counts, Site::BudgetFinal as u64);
    (first_result, second, s.snapshot(), counts)
}

#[test]
fn nd16_ea_native_budget_allowance_zero_one_reuse_and_late_encoding_failure() {
    for (allowance, read_limit, repeat) in [
        (1, None, true),
        (0, None, false),
        (1, Some(233), false),
        (1, Some(234), false),
    ] {
        let plain = unknown_case(allowance, read_limit, repeat);
        let (actual, report) = observed(|| unknown_case(allowance, read_limit, repeat));
        assert_eq!(actual, plain);
        let budget = window(&report, 2);
        assert_eq!(&budget[51..81], &actual.3);
        assert_eq!(budget[192], 4);
        assert!(budget[198] > budget[197]); // final snapshot follows actual final use
        assert!(budget[199] > budget[198]);
        if allowance == 0 {
            assert_eq!(
                actual.0,
                Err(Error::FinalizationLimit {
                    resource: Resource::MaximalUnknownObservations,
                    limit: 0
                })
            );
            assert_eq!(actual.3, [0; 30]);
            assert_eq!(actual.2.work[0][VISIT], 1);
            assert_eq!(actual.2.combined, 2);
        } else {
            assert_eq!(actual.3[Resource::MaximalUnknownObservations.index()], 1);
            assert_eq!(actual.3[Resource::AggregateWork.index()], 1);
            assert_eq!(actual.2.work[0][WRITE], 117);
            assert_eq!(actual.2.work[0][CLEANUP], 3);
            assert_eq!(actual.2.work[0][VISIT], 2);
            assert_eq!(actual.2.live, METER_PAYLOAD);
            assert_eq!(actual.2.peak, METER_PAYLOAD + 132);
            if read_limit == Some(233) {
                assert_eq!(actual.0, Err(denied(READ, 117, 117, 233)));
                assert_eq!(actual.2.work[0][READ], 117);
                assert_eq!(actual.2.combined, 239);
                // The earlier accepted Budget prefix survives encoding refusal.
                assert_eq!(budget[8], 0);
                assert_eq!(window(&report, 1)[10], 8);
            } else {
                assert_eq!(actual.0, Ok(()));
                assert_eq!(actual.2.work[0][READ], 234);
                assert_eq!(actual.2.combined, 356);
                if repeat {
                    assert_eq!(
                        actual.1,
                        Some(Err(Error::FinalizationLimit {
                            resource: Resource::MaximalUnknownObservations,
                            limit: 1
                        }))
                    );
                }
            }
        }
    }
}

fn census_case(which: usize) -> (Result<()>, Accounting, u8) {
    let mut limits = Limits::default();
    match which {
        0 => limits.work[0][READ] = 0,
        1 => limits.work[0][COMPARE] = 0,
        3 => limits.work[0][LOOKUP] = 0,
        4 => limits.work[0][READ] = 0,
        5 => limits.work[0][LOOKUP] = 1,
        6 => limits.work[0][VISIT] = 2,
        7 => limits.work[0][WRITE] = 0,
        _ => {}
    }
    let s = scope(limits);
    let mut seen = result(Site::Zeros, None, || zeros(&s, 1)).unwrap();
    assert_eq!(s.snapshot(), baseline_one());
    let outcome = if which <= 2 {
        result(
            Site::Complete,
            Some(if which == 2 {
                Site::IncompleteOccurrenceCensus
            } else {
                Site::ScopeResourceLimit
            }),
            || complete(&s, &seen),
        )
    } else {
        let first = result(
            Site::Mark,
            (which != 8).then_some(Site::ScopeResourceLimit),
            || mark(&s, &mut seen, 0),
        );
        if which == 8 {
            assert_eq!(first, Ok(()));
            result(Site::Mark, Some(Site::DuplicateOccurrence), || {
                mark(&s, &mut seen, 0)
            })
        } else {
            first
        }
    };
    (outcome, s.snapshot(), seen[0])
}

#[test]
fn nd16_ea_native_complete_and_mark_precise_debit_refusal_and_semantics() {
    for which in 0..9 {
        let plain = census_case(which);
        let (actual, report) = observed(|| census_case(which));
        assert_eq!(actual, plain);
        let mut expected = baseline_one();
        let error = match which {
            0 => denied(READ, 0, 1, 0),
            1 => {
                expected.work[0][READ] = 1;
                expected.combined += 1;
                denied(COMPARE, 0, 1, 0)
            }
            2 => {
                expected.work[0][READ] = 1;
                expected.work[0][COMPARE] = 1;
                expected.combined += 2;
                Error::Malformed("EA-4-A incomplete occurrence census")
            }
            3 => denied(LOOKUP, 0, 1, 0),
            4 => {
                expected.work[0][LOOKUP] = 1;
                expected.combined += 1;
                denied(READ, 0, 1, 0)
            }
            5 => {
                expected.work[0][LOOKUP] = 1;
                expected.combined += 1;
                denied(LOOKUP, 1, 1, 1)
            }
            6 => {
                expected.work[0][LOOKUP] = 1;
                expected.combined += 1;
                denied(VISIT, 2, 1, 2)
            }
            7 => {
                expected.work[0][LOOKUP] = 2;
                expected.work[0][READ] = 1;
                expected.work[0][VISIT] = 3;
                expected.combined = 8;
                denied(WRITE, 0, 1, 0)
            }
            _ => {
                expected.work[0][LOOKUP] = 4;
                expected.work[0][READ] = 2;
                expected.work[0][WRITE] = 1;
                expected.work[0][VISIT] = 4;
                expected.combined = 13;
                Error::Malformed("EA-4-A duplicate occurrence")
            }
        };
        assert_eq!(actual.0, Err(error));
        assert_eq!(actual.1, expected);
        assert_eq!(actual.2, u8::from(which == 8));
        let row = window(&report, 1);
        let mut final_accounting = expected;
        final_accounting.live = METER_PAYLOAD; // seen's actual destructor ran
        assert_eq!(
            &row[51..68],
            &neutral_native::scope_values(final_accounting)
        );
        if matches!(which, 2 | 8) {
            assert_eq!(row[8], 0); // semantic origin has no fabricated Scope refusal
        } else {
            assert_eq!(row[10], 8);
            assert_eq!(row[11], neutral_native::classify(&error).failure.resource);
        }
    }
}

#[test]
fn nd16_ea_native_scope_views_owned_payload_and_temporary_budget_lifetime() {
    let (_, report) = observed(|| {
        let s = scope(Limits::default());
        let independent = s.independent();
        let clone = s.clone();
        let guard = context::operation(0, Site::UnknownRecord as u64);
        let identity = BudgetTemporary::new(Ea4aBudgets::default(), 3)
            .unwrap()
            .unknown(&s, b"a", b"b", b"c")
            .unwrap();
        // Temporary Budget died at the native full statement boundary.
        guard.finish(false);
        drop(s);
        assert_eq!(clone.snapshot(), independent.snapshot());
        drop(clone); // independent and identity still keep the same Meter alive
        assert_eq!(independent.snapshot().live, METER_PAYLOAD + 88);
        drop(independent);
        drop(identity); // final native Owned/Scope causes actual Meter destructor
    });
    let row = window(&report, 1);
    assert_eq!(row[192], 4);
    assert_eq!(row[51 + 15], METER_PAYLOAD);
    let budget = window(&report, 2);
    assert_eq!(budget[202], 3);
    assert!(budget[199] < row[199]);
}

#[test]
fn nd16_ea_native_overflow_before_allocation_preserves_scope_and_owned_prefix() {
    let plain = {
        let s = scope(Limits::default());
        let before = s.snapshot();
        let outcome = Owned::<u8>::with_capacity(&s, usize::MAX).map(|v| v.len());
        (outcome, before, s.snapshot())
    };
    let (actual, report) = observed(|| {
        let s = scope(Limits::default());
        let before = s.snapshot();
        let outcome = result(
            Site::OwnedWithCapacity,
            Some(Site::ScopeLiveOverflow),
            || Owned::<u8>::with_capacity(&s, usize::MAX),
        )
        .map(|v| v.len());
        (outcome, before, s.snapshot())
    });
    assert_eq!(actual, plain);
    // This native Windows x64 branch checks live addition before any Vec allocation.
    assert_eq!(actual.0, Err(Error::Overflow));
    assert_eq!(actual.1, actual.2);
    let row = window(&report, 1);
    assert_eq!(row[10], 1);
    assert_eq!(&row[121..138], &row[156..173]);
}

#[test]
fn nd16_ea_native_budget_scope_refusal_is_child_cause_without_false_budget_failure() {
    let (_, report) = observed(|| {
        let mut limits = Limits::default();
        limits.work[0][VISIT] = 1;
        let s = scope(limits);
        let guard = context::operation(0, Site::BudgetNew as u64);
        let (mut marker, mut budget) = Budget::diagnostic_new(Ea4aBudgets::default(), 1).unwrap();
        guard.finish(false);
        let before = s.snapshot();
        let guard = context::operation(0, Site::UnknownRecord as u64);
        marker.select();
        let failed = unknown_record(&s, &mut budget, b"a", b"b", b"c");
        let expected = denied(VISIT, 1, 1, 1);
        assert_eq!(failed.as_ref().map(|_| ()).map_err(|e| *e), Err(expected));
        assert_eq!(s.snapshot(), before);
        assert_eq!(budget.diagnostic_values(), [0; 30]);
        guard.handle_expected(
            Site::ScopeResourceLimit as u64,
            neutral_native::classify(&expected),
            true,
        );
        marker.final_snapshot(&budget.diagnostic_values(), Site::BudgetFinal as u64);
    });
    assert_eq!(window(&report, 2)[8], 0);
    assert_eq!(window(&report, 1)[10], 8);
    assert_eq!(window(&report, 1)[11], VISIT as u64);
}

#[test]
fn nd16_ea_native_independent_budget_uses_actual_three_adds_and_same_scope() {
    let (_, report) = observed(|| {
        let s = scope(Limits::default());
        let independent = s.independent();
        let guard = context::operation(0, Site::BudgetNew as u64);
        let (mut marker, mut budget) = Budget::diagnostic_new(Ea4aBudgets::default(), 1).unwrap();
        guard.finish(false);
        let guard = context::operation(0, Site::UnknownRecord as u64);
        marker.select();
        let identity = unknown_record(&independent, &mut budget, b"a", b"b", b"c").unwrap();
        guard.finish(false);
        let actual = budget.diagnostic_values();
        assert_eq!(&actual[..14], &[0; 14]);
        assert_eq!(actual[14 + Resource::MaximalUnknownObservations.index()], 1);
        assert_eq!(
            actual[14 + Resource::IndependentReconstructionWork.index()],
            1
        );
        assert_eq!(actual[14 + Resource::AggregateWork.index()], 1);
        assert_eq!(s.snapshot(), independent.snapshot());
        assert_eq!(s.snapshot().work[1][VISIT], 1);
        marker.final_snapshot(&actual, Site::BudgetFinal as u64);
        drop(identity);
    });
    assert_eq!(window(&report, 2)[8], 0);
}
