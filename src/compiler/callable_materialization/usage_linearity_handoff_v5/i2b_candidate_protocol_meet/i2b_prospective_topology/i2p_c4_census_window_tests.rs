//! Checker native-step diagnostic controls. NOT RUN in this draft.
//! Raw counter cases imply no source admission or full-P custody.
use super::*;
use crate::compiler::callable_materialization::TopologyLimits;
use neutral_front_window::{ControlCall, Guard, Site};

#[derive(Clone, Copy)]
enum Expected {
    Success,
    Occurrences,
    Paths,
    Arithmetic,
}
#[derive(Clone, Copy)]
struct Case {
    initial: [usize; 2],
    depth: usize,
    limits: [usize; 2],
    actual: [usize; 2],
    expected: Expected,
    origin: Site,
    operand_state: u64,
    operand: Option<usize>,
    resource: u64,
    amount: Option<usize>,
}

fn limits(values: [usize; 2]) -> TopologyLimits {
    let mut limits = TopologyLimits::default();
    limits.structural_occurrences = values[0];
    limits.structural_path_ordinals = values[1];
    limits
}

fn native(
    window: &Guard,
    state: &mut [usize; 2],
    depth: usize,
    limits: &TopologyLimits,
) -> Result<(), Error> {
    let [occurrences, paths] = state;
    independent_census_step(occurrences, paths, depth, limits, window)
}

#[test]
fn nd16_c4_independent_census_native_exact_one_short_priority_and_arithmetic() {
    use Expected::*;
    let cases = [
        Case {
            initial: [2, 1],
            depth: 2,
            limits: [3, 6],
            actual: [3, 3],
            expected: Success,
            origin: Site::B12IndependentCensusSuccess,
            operand_state: 1,
            operand: Some(6),
            resource: 0,
            amount: None,
        },
        Case {
            initial: [2, 1],
            depth: 2,
            limits: [2, 6],
            actual: [3, 3],
            expected: Occurrences,
            origin: Site::B12IndependentCensusOccurrenceLimit,
            operand_state: 0,
            operand: None,
            resource: 1,
            amount: Some(3),
        },
        Case {
            initial: [2, 1],
            depth: 2,
            limits: [3, 5],
            actual: [3, 3],
            expected: Paths,
            origin: Site::B12IndependentCensusPathLimit,
            operand_state: 1,
            operand: Some(6),
            resource: 3,
            amount: Some(6),
        },
        Case {
            initial: [2, 1],
            depth: 2,
            limits: [2, 5],
            actual: [3, 3],
            expected: Occurrences,
            origin: Site::B12IndependentCensusOccurrenceLimit,
            operand_state: 0,
            operand: None,
            resource: 1,
            amount: Some(3),
        },
        Case {
            initial: [usize::MAX, usize::MAX],
            depth: 1,
            limits: [usize::MAX; 2],
            actual: [usize::MAX; 2],
            expected: Arithmetic,
            origin: Site::B12IndependentCensusOccurrenceAdd,
            operand_state: 0,
            operand: None,
            resource: 1,
            amount: Some(1),
        },
        Case {
            initial: [0, usize::MAX],
            depth: 1,
            limits: [usize::MAX; 2],
            actual: [1, usize::MAX],
            expected: Arithmetic,
            origin: Site::B12IndependentCensusPathAdd,
            operand_state: 0,
            operand: None,
            resource: 2,
            amount: Some(1),
        },
        Case {
            initial: [0, usize::MAX / 2],
            depth: 1,
            limits: [usize::MAX; 2],
            actual: [1, usize::MAX / 2 + 1],
            expected: Arithmetic,
            origin: Site::B12IndependentCensusPathMultiply,
            operand_state: 2,
            operand: None,
            resource: 3,
            amount: None,
        },
        // Occurrence refusal wins; the overflowing multiplication is not reached.
        Case {
            initial: [0, usize::MAX / 2],
            depth: 1,
            limits: [0, usize::MAX],
            actual: [1, usize::MAX / 2 + 1],
            expected: Occurrences,
            origin: Site::B12IndependentCensusOccurrenceLimit,
            operand_state: 0,
            operand: None,
            resource: 1,
            amount: Some(1),
        },
        // Path addition occurs before the occurrence limit comparison.
        Case {
            initial: [0, usize::MAX],
            depth: 1,
            limits: [0, usize::MAX],
            actual: [1, usize::MAX],
            expected: Arithmetic,
            origin: Site::B12IndependentCensusPathAdd,
            operand_state: 0,
            operand: None,
            resource: 2,
            amount: Some(1),
        },
        Case {
            initial: [0, 0],
            depth: 0,
            limits: [1, 0],
            actual: [1, 0],
            expected: Success,
            origin: Site::B12IndependentCensusSuccess,
            operand_state: 1,
            operand: Some(0),
            resource: 0,
            amount: None,
        },
    ];
    for case in cases {
        // No installed route: the same native helper and native mutations run.
        let mut plain = case.initial;
        let window = Guard::open(
            7,
            Site::B12IndependentCensus,
            neutral_front_window::key(&plain),
            &[plain[0] as u64, plain[1] as u64],
            &[case.limits[0] as u64, case.limits[1] as u64],
        );
        let plain_result = native(&window, &mut plain, case.depth, &limits(case.limits));
        window.finish(&[plain[0] as u64, plain[1] as u64]);
        let ((result, actual), rows) = neutral_front_window::finite_control(|| {
            let mut actual = case.initial;
            let window = Guard::open(
                7,
                Site::B12IndependentCensus,
                neutral_front_window::key(&actual),
                &[actual[0] as u64, actual[1] as u64],
                &[case.limits[0] as u64, case.limits[1] as u64],
            );
            let call = ControlCall::begin(Site::B12IndependentCensus);
            let result = neutral_front_window::mapped_error(
                Site::B12IndependentCensusCall,
                Site::B12IndependentCensusReturn,
                || native(&window, &mut actual, case.depth, &limits(case.limits)),
            );
            match case.expected {
                Success => {
                    assert_eq!(result, Ok(()));
                    call.success();
                }
                Occurrences | Paths | Arithmetic => {
                    let (error, code, limit) = match case.expected {
                        Occurrences => (
                            Error::TransportLimit {
                                resource: "B12-S structural occurrences",
                                limit: case.limits[0],
                            },
                            70,
                            Some(case.limits[0]),
                        ),
                        Paths => (
                            Error::TransportLimit {
                                resource: "B12-S structural paths",
                                limit: case.limits[1],
                            },
                            70,
                            Some(case.limits[1]),
                        ),
                        Arithmetic => (Error::Arithmetic, 71, None),
                        Success => unreachable!(),
                    };
                    assert_eq!(result, Err(error)); // Native error identity checked before cause handling.
                    call.census_expected(
                        case.origin,
                        neutral_front_window::census_info(
                            Site::B12IndependentCensus,
                            code,
                            case.resource,
                            limit,
                            case.amount,
                        ),
                    );
                }
            }
            assert_eq!(actual, case.actual);
            window.finish(&[actual[0] as u64, actual[1] as u64]);
            (result, actual)
        });
        assert_eq!(plain_result, result);
        assert_eq!(plain, actual);
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row[2], 7);
        assert_eq!(row[3], Site::B12IndependentCensus as u64);
        assert_eq!(row[5], 2); // Closed before the test route and owner disappear.
        assert_eq!(row[6], 2);
        assert_eq!(
            &row[16..18],
            &[case.initial[0] as u64, case.initial[1] as u64]
        );
        assert_eq!(
            &row[51..53],
            &[case.actual[0] as u64, case.actual[1] as u64]
        );
        assert_eq!(
            &row[86..88],
            &[case.limits[0] as u64, case.limits[1] as u64]
        );
        assert_eq!(row[209], case.origin as u64);
        assert_eq!(row[213], case.operand_state);
        assert_eq!(
            row[214],
            case.operand.map_or(u64::MAX, |value| value as u64)
        );
        if !matches!(case.expected, Success) {
            assert_ne!(row[8], 0);
            assert_eq!(
                &row[121..123],
                &[case.initial[0] as u64, case.initial[1] as u64]
            );
            assert_eq!(
                &row[156..158],
                &[case.actual[0] as u64, case.actual[1] as u64]
            );
        }
    }
}

#[test]
fn nd16_c4_independent_census_reused_native_address_has_distinct_epochs() {
    let (_, rows) = neutral_front_window::finite_control(|| {
        let mut actual = [0usize; 2];
        let key = neutral_front_window::key(&actual);
        for _ in 0..2 {
            actual = [0, 0];
            let window = Guard::open(7, Site::B12IndependentCensus, key, &[0, 0], &[1, 0]);
            let call = ControlCall::begin(Site::B12IndependentCensus);
            neutral_front_window::mapped_error(
                Site::B12IndependentCensusCall,
                Site::B12IndependentCensusReturn,
                || native(&window, &mut actual, 0, &limits([1, 0])),
            )
            .unwrap();
            call.success();
            window.finish(&[actual[0] as u64, actual[1] as u64]);
        }
    });
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0][203], rows[1][203]);
    assert_ne!(rows[0][0], rows[1][0]);
    assert_ne!(rows[0][204], rows[1][204]);
    assert!(
        rows.iter()
            .all(|row| row[3] == Site::B12IndependentCensus as u64 && row[5] == 2)
    );
}
fn exhausted_nested_census_keeps_native_error(exhaust_epochs: bool) {
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic as nd;
    use nd::ea_context::ContextGuard;
    let expected = Error::TransportLimit {
        resource: "B12-S structural occurrences",
        limit: 2,
    };
    let mut plain = [2, 1];
    let window = Guard::open(
        7,
        Site::B12IndependentCensus,
        neutral_front_window::key(&plain),
        &[2, 1],
        &[2, 6],
    );
    let plain_result = native(&window, &mut plain, 2, &limits([2, 6]));
    window.finish(&[plain[0] as u64, plain[1] as u64]);
    assert_eq!(plain_result, Err(expected));
    assert_eq!(plain, [3, 3]);

    let owner = nd::Owner::new().unwrap();
    let h = owner.handle();
    h.begin(1, &[0; 16]);
    h.owner_event(2, 1);
    let context = ContextGuard::install(h.clone());
    let permit = context.prepare_return().unwrap();
    if exhaust_epochs {
        for _ in 0..256 {
            let epoch = h.window(7, 0x7510, &[0], &[1], None).unwrap();
            h.close(epoch, &[0]);
        }
    } else {
        let epoch = h.window(7, 0x7511, &[0], &[0], None).unwrap();
        for _ in 0..16 {
            assert!(
                h.local(
                    epoch,
                    &[0],
                    &[0],
                    Some(nd::NativeFailure {
                        code: 70,
                        resource: 1,
                        limit: 0,
                        amount: 1,
                    })
                )
                .is_some()
            );
        }
        h.close(epoch, &[0]);
    }
    let mut actual = [2, 1];
    let window = Guard::open(
        7,
        Site::B12IndependentCensus,
        neutral_front_window::key(&actual),
        &[2, 1],
        &[2, 6],
    );
    // This is the same mapped native census step as acquisition, with the actual
    // partial mutations. Diagnostic exhaustion cannot select or replace its Err.
    let result = neutral_front_window::mapped_error(
        Site::B12IndependentCensusCall,
        Site::B12IndependentCensusReturn,
        || native(&window, &mut actual, 2, &limits([2, 6])),
    );
    window.finish(&[actual[0] as u64, actual[1] as u64]);
    h.owner_event(2, 2);
    assert_eq!(result, plain_result);
    assert_eq!(actual, plain);
    assert!(permit.cause().is_none());
    // Test's actual outer return classification; no fabricated local cause.
    permit.unexpected(9, 70, None, 0);
    let report = owner.report();
    assert_eq!(report.compiler[0], 2);
    assert_eq!(&report.compiler[4..14], &[1, 0, 0, 0, 0, 0, 0, 0, 9, 70]);
    assert_eq!(&report.compiler[2..4], &[0, 0]);
    assert_eq!(report.diagnostic[0], 2);
    assert_ne!(report.invalid & (1 << nd::Invalid::Capacity as u64), 0);
    assert_ne!(report.invalid & (1 << nd::Invalid::CauseLink as u64), 0);
    if !exhaust_epochs {
        let row = report.window(1).unwrap();
        assert_eq!(row[3], Site::B12IndependentCensus as u64);
        assert_eq!(row[5], 2);
        assert_eq!(&row[121..123], &[2, 1]);
        assert_eq!(&row[156..158], &[3, 3]);
        assert_eq!(&row[51..53], &[3, 3]);
    }
    assert!(!context.finish_control()); // Invalid is retained; the route is cleared.
    let owner2 = nd::Owner::new().unwrap();
    let h2 = owner2.handle();
    h2.begin(1, &[0; 16]);
    let context2 = ContextGuard::install(h2);
    context2.prepare_return().unwrap().finish_expected();
    assert!(context2.finish_control());
}

#[test]
fn nd16_c4_independent_nested_census_epoch_exhaustion_preserves_outer_failure() {
    exhausted_nested_census_keeps_native_error(true);
}

#[test]
fn nd16_c4_independent_nested_census_cause_exhaustion_preserves_outer_failure() {
    exhausted_nested_census_keeps_native_error(false);
}
