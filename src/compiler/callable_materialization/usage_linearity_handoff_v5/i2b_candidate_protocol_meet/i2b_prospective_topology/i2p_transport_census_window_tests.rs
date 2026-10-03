//! Actual native census-step controls; raw reader fixtures imply no admission.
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
    census_step(occurrences, paths, depth, limits, window)
}

#[test]
fn nd16_transport_census_native_exact_one_short_priority_and_arithmetic() {
    use Expected::*;
    let cases = [
        Case {
            initial: [2, 1],
            depth: 2,
            limits: [3, 6],
            actual: [3, 3],
            expected: Success,
            origin: Site::TransportCensusSuccess,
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
            origin: Site::TransportCensusOccurrenceLimit,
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
            origin: Site::TransportCensusPathLimit,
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
            origin: Site::TransportCensusOccurrenceLimit,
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
            origin: Site::TransportCensusOccurrenceAdd,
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
            origin: Site::TransportCensusPathAdd,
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
            origin: Site::TransportCensusPathMultiply,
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
            origin: Site::TransportCensusOccurrenceLimit,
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
            origin: Site::TransportCensusPathAdd,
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
            origin: Site::TransportCensusSuccess,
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
            Site::TransportCensus,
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
                Site::TransportCensus,
                neutral_front_window::key(&actual),
                &[actual[0] as u64, actual[1] as u64],
                &[case.limits[0] as u64, case.limits[1] as u64],
            );
            let call = ControlCall::begin(Site::TransportCensus);
            let result = neutral_front_window::mapped_error(
                Site::TransportCensusCall,
                Site::TransportCensusReturn,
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
                                resource: "N1 transport census occurrences",
                                limit: case.limits[0],
                            },
                            70,
                            Some(case.limits[0]),
                        ),
                        Paths => (
                            Error::TransportLimit {
                                resource: "N1 transport census paths",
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
                            Site::TransportCensus,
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
        assert_eq!(row[3], Site::TransportCensus as u64);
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
fn nd16_transport_census_reused_native_address_has_distinct_epochs() {
    let (_, rows) = neutral_front_window::finite_control(|| {
        let mut actual = [0usize; 2];
        let key = neutral_front_window::key(&actual);
        for _ in 0..2 {
            actual = [0, 0];
            let window = Guard::open(7, Site::TransportCensus, key, &[0, 0], &[1, 0]);
            let call = ControlCall::begin(Site::TransportCensus);
            neutral_front_window::mapped_error(
                Site::TransportCensusCall,
                Site::TransportCensusReturn,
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
            .all(|row| row[3] == Site::TransportCensus as u64 && row[5] == 2)
    );
}
