//! Draft child module of source_entry_transport; primary integrates and runs.
//! Expected API: private CensusIndex::{new,record_occurrence,append_incoming,
//! occurrence,incoming_is}. No index representation or implementation constants
//! are used to calculate the expected operands below.

use super::*;

const WORK_LIMIT: usize = 8_388_608;
const RESERVE_LIMIT: usize = 1_048_576;
type Event = (TransportWork, usize);
type Edge = (DefId, MonoCatId, usize);

fn metered<T>(
    visits: usize,
    records: usize,
    refuse_event: Option<usize>,
    run: impl FnOnce(&mut Meter<'_>) -> T,
) -> (T, usize, usize, Vec<Event>) {
    let mut events = Vec::new();
    let (answer, visits, records) = {
        let mut observer = |work, amount| {
            let ordinal = events.len();
            events.push((work, amount));
            if refuse_event == Some(ordinal) {
                Err(())
            } else {
                Ok(())
            }
        };
        let mut meter = Meter {
            observer: &mut observer,
            visits,
            records,
        };
        let answer = run(&mut meter);
        (answer, meter.visits, meter.records)
    };
    (answer, visits, records, events)
}

fn observer_budget<T>(
    work: TransportWork,
    limit: usize,
    run: impl FnOnce(&mut Meter<'_>) -> T,
) -> (T, usize, usize, usize, Vec<Event>) {
    let mut events = Vec::new();
    let mut accepted = 0usize;
    let (answer, visits, records) = {
        let mut observer = |actual, amount| {
            events.push((actual, amount));
            if actual == work {
                let next = accepted.checked_add(amount).ok_or(())?;
                if next > limit {
                    return Err(());
                }
                accepted = next;
            }
            Ok(())
        };
        let mut meter = Meter {
            observer: &mut observer,
            visits: 11,
            records: 13,
        };
        let answer = run(&mut meter);
        (answer, meter.visits, meter.records)
    };
    (answer, visits, records, accepted, events)
}

fn fresh() -> CensusIndex {
    let (answer, visits, records, events) = metered(0, 0, None, |m| CensusIndex::new(3, m));
    // Three slots, seven logical fields each, three owner fields; storage pays
    // materialization and disposal. Initialization pays seven operations/slot.
    assert_eq!((visits, records), (16 + 7 * 3, 2 * (7 * 3 + 3)));
    assert_eq!(
        events,
        vec![
            (TransportWork::Operation, 16),
            (TransportWork::Reserve, 48),
            (TransportWork::Operation, 21),
        ]
    );
    answer.unwrap_or_else(|e| panic!("three-slot setup: {e:?}"))
}

#[test]
fn n1_index_occurrence_count_overflow_preserves_existing_slot() {
    let mut index = fresh();
    let node = MonoCatId::from_u32(1);
    let previous = Some((Some(DefId::from_u32(0)), usize::MAX));
    index.slots[1].occurrence = previous;
    let (answer, visits, records, events) = metered(11, 13, None, |meter| {
        index.record_occurrence(node, DefId::from_u32(1), meter)
    });
    assert_eq!(answer, Err(TransportError::Limit));
    assert_eq!((visits, records), (27, 13));
    assert_eq!(events, vec![(TransportWork::Operation, 16)]);
    assert_eq!(index.slots[1].occurrence, previous);
    assert!(index.slots[1].incoming.is_empty());
}

fn facts(
    index: &CensusIndex,
    node: MonoCatId,
    occurrence: Option<(Option<DefId>, usize)>,
    edge: Option<Edge>,
) {
    let (answer, visits, records, events) = metered(0, 0, None, |m| {
        let actual = index.occurrence(node, m)?;
        let singleton = index.incoming_is(
            node,
            edge.unwrap_or((DefId::from_u32(0), MonoCatId::from_u32(0), 0)),
            m,
        )?;
        Ok::<_, TransportError>((actual, singleton))
    });
    assert_eq!(answer.unwrap(), (occurrence, edge.is_some()));
    assert_eq!((visits, records), (32, 0));
    assert_eq!(events, vec![(TransportWork::Operation, 16); 2]);
}

#[test]
fn n1_index_setup_exact_and_local_one_short_operands() {
    use TransportWork::{Operation, Reserve};
    // Independently specified contract operands for N=3: setup 16, owner/slot
    // storage 2*(3+7*3)=48, initialization 7*3=21.
    let expected = vec![(Operation, 16), (Reserve, 48), (Operation, 21)];
    let (answer, visits, records, events) =
        metered(WORK_LIMIT - 37, RESERVE_LIMIT - 48, None, |m| {
            CensusIndex::new(3, m)
        });
    assert!(answer.is_ok());
    assert_eq!((visits, records), (WORK_LIMIT, RESERVE_LIMIT));
    assert_eq!(events, expected);
    drop(answer);

    let cases = [
        // One short at setup: no event is sent to the observer.
        (
            WORK_LIMIT - 15,
            11,
            WORK_LIMIT - 15,
            11,
            0,
            TransportQuota::Work,
        ),
        // One short at storage: setup remains spent; initialization is absent.
        (
            13,
            RESERVE_LIMIT - 47,
            29,
            RESERVE_LIMIT - 47,
            1,
            TransportQuota::Reserve,
        ),
        // One short at initialization: both prior debits remain spent.
        (
            WORK_LIMIT - 36,
            11,
            WORK_LIMIT - 20,
            59,
            2,
            TransportQuota::Work,
        ),
    ];
    for (before_w, before_r, after_w, after_r, accepted_events, quota) in cases {
        let (answer, visits, records, events) =
            metered(before_w, before_r, None, |m| CensusIndex::new(3, m));
        assert!(matches!(answer, Err(TransportError::QuotaExceeded(denied)) if denied == quota));
        assert_eq!((visits, records), (after_w, after_r));
        assert_eq!(events, expected[..accepted_events]);
        // A refused constructor publishes no index. The fresh retry pays all
        // three operands again and starts with no occurrence/incoming fact.
        facts(&fresh(), MonoCatId::from_u32(0), None, None);
    }
}

#[test]
fn n1_index_setup_observer_refusal_preserves_prior_debits() {
    use TransportWork::{Operation, Reserve};
    let expected = vec![(Operation, 16), (Reserve, 48), (Operation, 21)];
    for (refused, after_w, after_r) in [(0, 11, 13), (1, 27, 13), (2, 27, 61)] {
        let (answer, visits, records, events) =
            metered(11, 13, Some(refused), |m| CensusIndex::new(3, m));
        assert!(matches!(
            answer,
            Err(TransportError::ObservationInterrupted)
        ));
        assert_eq!((visits, records), (after_w, after_r));
        // The external observer sees its refused event; the local counter does
        // not accept it and the constructor returns no usable index.
        assert_eq!(events, expected[..=refused]);
        facts(&fresh(), MonoCatId::from_u32(0), None, None);
    }
}

#[test]
fn n1_index_observer_exact_and_one_short_setup_access_and_append_operands() {
    use TransportWork::{Operation, Reserve};
    let expected = vec![(Operation, 16), (Reserve, 48), (Operation, 21)];
    for (work, exact) in [(Operation, 37), (Reserve, 48)] {
        let (answer, visits, records, accepted, events) =
            observer_budget(work, exact, |m| CensusIndex::new(3, m));
        assert!(answer.is_ok());
        assert_eq!((visits, records, accepted), (48, 61, exact));
        assert_eq!(events, expected);
    }
    for (work, short, visits, records, accepted, prefix) in [
        (Operation, 15, 11, 13, 0, 1),
        (Reserve, 47, 27, 13, 0, 2),
        (Operation, 36, 27, 61, 16, 3),
    ] {
        let (answer, actual_w, actual_r, actual_accepted, events) =
            observer_budget(work, short, |m| CensusIndex::new(3, m));
        assert!(matches!(
            answer,
            Err(TransportError::ObservationInterrupted)
        ));
        assert_eq!(
            (actual_w, actual_r, actual_accepted),
            (visits, records, accepted)
        );
        assert_eq!(events, expected[..prefix]);
    }
    let node = MonoCatId::from_u32(0);
    let owner = DefId::from_u32(0);
    let edge = (owner, MonoCatId::from_u32(1), 0);
    for operation in 0..4 {
        for exact in [false, true] {
            let mut index = fresh();
            let work = if operation == 3 { Reserve } else { Operation };
            let amount = if operation == 3 { 8 } else { 16 };
            let (answer, visits, records, accepted, events) = observer_budget(
                work,
                if exact { amount } else { amount - 1 },
                |m| match operation {
                    0 => index.occurrence(node, m).map(|_| ()),
                    1 => index.incoming_is(node, edge, m).map(|_| ()),
                    2 => index.record_occurrence(node, owner, m),
                    3 => index.append_incoming(node, edge, m),
                    _ => unreachable!(),
                },
            );
            assert_eq!(answer.is_ok(), exact);
            if !exact {
                assert!(matches!(
                    answer,
                    Err(TransportError::ObservationInterrupted)
                ));
            }
            assert_eq!(accepted, if exact { amount } else { 0 });
            assert_eq!(
                (visits, records),
                if exact {
                    (27, 13 + if operation == 3 { 8 } else { 0 })
                } else if operation == 3 {
                    (27, 13)
                } else {
                    (11, 13)
                }
            );
            assert_eq!(
                events,
                if operation == 3 {
                    vec![(Operation, 16), (Reserve, 8)]
                } else {
                    vec![(Operation, 16)]
                }
            );
            facts(
                &index,
                node,
                (exact && operation == 2).then_some((Some(owner), 1)),
                (exact && operation == 3).then_some(edge),
            );
        }
    }
}

#[test]
fn n1_index_setup_arithmetic_overflow_precedes_storage_and_initialization() {
    // N=usize::MAX cannot represent 7*N+3 or 14*N+6. It must fail without
    // attempting either a storage debit or a Vec allocation/initialization.
    let (answer, visits, records, events) =
        metered(11, 13, None, |m| CensusIndex::new(usize::MAX, m));
    assert!(matches!(answer, Err(TransportError::Limit)));
    assert_eq!((visits, records), (27, 13));
    assert_eq!(events, vec![(TransportWork::Operation, 16)]);
}

#[test]
fn n1_index_read_exact_and_one_short_local_and_observer_operands() {
    let index = fresh();
    let node = MonoCatId::from_u32(0);
    let edge = (DefId::from_u32(0), MonoCatId::from_u32(1), 0);
    let (answer, visits, records, events) =
        metered(WORK_LIMIT - 16, 23, None, |m| index.occurrence(node, m));
    assert_eq!(answer.unwrap(), None);
    assert_eq!((visits, records), (WORK_LIMIT, 23));
    assert_eq!(events, vec![(TransportWork::Operation, 16)]);
    let (answer, visits, records, events) = metered(WORK_LIMIT - 16, 23, None, |m| {
        index.incoming_is(node, edge, m)
    });
    assert!(!answer.unwrap());
    assert_eq!((visits, records), (WORK_LIMIT, 23));
    assert_eq!(events, vec![(TransportWork::Operation, 16)]);
    for incoming in [false, true] {
        let access = |m: &mut Meter<'_>| -> Result<(), TransportError> {
            if incoming {
                index.incoming_is(node, edge, m).map(|_| ())
            } else {
                index.occurrence(node, m).map(|_| ())
            }
        };
        let (answer, visits, records, events) = metered(WORK_LIMIT - 15, 23, None, access);
        assert!(matches!(
            answer,
            Err(TransportError::QuotaExceeded(TransportQuota::Work))
        ));
        assert_eq!((visits, records), (WORK_LIMIT - 15, 23));
        assert!(events.is_empty());
        let (answer, visits, records, events) = metered(19, 23, Some(0), access);
        assert!(matches!(
            answer,
            Err(TransportError::ObservationInterrupted)
        ));
        assert_eq!((visits, records), (19, 23));
        assert_eq!(events, vec![(TransportWork::Operation, 16)]);
    }
    facts(&index, node, None, None);
}

#[test]
fn n1_index_occurrence_refusal_preserves_vacant_and_existing_summary() {
    let node = MonoCatId::from_u32(0);
    let first = DefId::from_u32(0);
    let other = DefId::from_u32(1);
    for occupied in [false, true] {
        for observer_refuses in [false, true] {
            let mut index = fresh();
            if occupied {
                let (answer, ..) = metered(0, 0, None, |m| index.record_occurrence(node, first, m));
                answer.unwrap();
            }
            let before = if occupied {
                Some((Some(first), 1))
            } else {
                None
            };
            let seed_w = if observer_refuses {
                19
            } else {
                WORK_LIMIT - 15
            };
            let (answer, visits, records, events) =
                metered(seed_w, 23, observer_refuses.then_some(0), |m| {
                    index.record_occurrence(node, other, m)
                });
            assert!(
                matches!(
                    answer,
                    Err(TransportError::QuotaExceeded(TransportQuota::Work))
                ) == !observer_refuses
            );
            assert!(
                matches!(answer, Err(TransportError::ObservationInterrupted)) == observer_refuses
            );
            assert_eq!((visits, records), (seed_w, 23));
            assert_eq!(
                events,
                if observer_refuses {
                    vec![(TransportWork::Operation, 16)]
                } else {
                    vec![]
                }
            );
            facts(&index, node, before, None);
        }
    }
    let mut index = fresh();
    let (answer, visits, records, events) = metered(WORK_LIMIT - 16, 23, None, |m| {
        index.record_occurrence(node, first, m)
    });
    answer.unwrap();
    assert_eq!((visits, records), (WORK_LIMIT, 23));
    assert_eq!(events, vec![(TransportWork::Operation, 16)]);
    facts(&index, node, Some((Some(first), 1)), None);
    let (answer, ..) = metered(0, 0, None, |m| index.record_occurrence(node, first, m));
    answer.unwrap();
    facts(&index, node, Some((Some(first), 2)), None);
    let (answer, ..) = metered(0, 0, None, |m| index.record_occurrence(node, other, m));
    answer.unwrap();
    facts(&index, node, Some((None, 3)), None);
    let (answer, ..) = metered(0, 0, None, |m| index.record_occurrence(node, first, m));
    answer.unwrap();
    facts(&index, node, Some((None, 4)), None);
}

#[test]
fn n1_index_append_exact_and_one_short_local_and_observer_operands() {
    let node = MonoCatId::from_u32(0);
    let edge = (DefId::from_u32(0), MonoCatId::from_u32(1), 0);
    let mut index = fresh();
    let (answer, visits, records, events) =
        metered(WORK_LIMIT - 16, RESERVE_LIMIT - 8, None, |m| {
            index.append_incoming(node, edge, m)
        });
    answer.unwrap();
    assert_eq!((visits, records), (WORK_LIMIT, RESERVE_LIMIT));
    assert_eq!(
        events,
        vec![(TransportWork::Operation, 16), (TransportWork::Reserve, 8)]
    );
    facts(&index, node, None, Some(edge));

    // An existing singleton makes a refused second append observable: it must
    // remain a singleton. Repeat the same cases against an empty bucket too.
    for occupied in [false, true] {
        for (seed_w, seed_r, refused, after_w, after_r, visible, quota) in [
            (
                WORK_LIMIT - 15,
                31,
                None,
                WORK_LIMIT - 15,
                31,
                0,
                Some(TransportQuota::Work),
            ),
            (
                31,
                RESERVE_LIMIT - 7,
                None,
                47,
                RESERVE_LIMIT - 7,
                1,
                Some(TransportQuota::Reserve),
            ),
            (31, 37, Some(0), 31, 37, 1, None),
            (31, 37, Some(1), 47, 37, 2, None),
        ] {
            let mut index = fresh();
            if occupied {
                let (answer, ..) = metered(0, 0, None, |m| index.append_incoming(node, edge, m));
                answer.unwrap();
            }
            let next = (edge.0, edge.1, 1);
            let (answer, visits, records, events) = metered(seed_w, seed_r, refused, |m| {
                index.append_incoming(node, next, m)
            });
            assert_eq!(
                answer.clone().err(),
                quota
                    .map(TransportError::QuotaExceeded)
                    .or(refused.map(|_| { TransportError::ObservationInterrupted })),
            );
            assert!(
                matches!(answer, Err(TransportError::ObservationInterrupted)) == refused.is_some()
            );
            assert_eq!((visits, records), (after_w, after_r));
            let expected = [(TransportWork::Operation, 16), (TransportWork::Reserve, 8)];
            assert_eq!(events, expected[..visible]);
            facts(&index, node, None, occupied.then_some(edge));
        }
    }
}

#[test]
fn n1_index_duplicate_incoming_triples_are_not_a_singleton() {
    let node = MonoCatId::from_u32(0);
    let edge = (DefId::from_u32(0), MonoCatId::from_u32(1), 0);
    let mut index = fresh();
    for count in 1..=2 {
        let (answer, visits, records, events) =
            metered(0, 0, None, |m| index.append_incoming(node, edge, m));
        answer.unwrap();
        assert_eq!((visits, records), (16, 8));
        assert_eq!(
            events,
            vec![(TransportWork::Operation, 16), (TransportWork::Reserve, 8)]
        );
        let (answer, ..) = metered(0, 0, None, |m| index.incoming_is(node, edge, m));
        assert_eq!(
            answer.unwrap(),
            count == 1,
            "duplicate tuple must retain its second occurrence"
        );
    }
    let (answer, ..) = metered(0, 0, None, |m| {
        index.incoming_is(node, (edge.0, edge.1, 1), m)
    });
    assert!(
        !answer.unwrap(),
        "different ordinal cannot select a duplicate bucket"
    );
}

#[test]
fn n1_index_pending_child_refusal_keeps_preceding_row_debit_spent() {
    let node = MonoCatId::from_u32(0);
    let edge = (DefId::from_u32(0), MonoCatId::from_u32(1), 0);
    for (seed_w, seed_r, refused, after_w, after_r, prefix, complete) in [
        (
            WORK_LIMIT - 16,
            RESERVE_LIMIT - 10,
            None,
            WORK_LIMIT,
            RESERVE_LIMIT,
            3,
            true,
        ),
        (31, RESERVE_LIMIT - 9, None, 47, RESERVE_LIMIT - 1, 2, false),
        (31, 37, Some(2), 47, 45, 3, false),
    ] {
        let mut index = fresh();
        let mut pending = Vec::new();
        let (answer, visits, records, events) = metered(seed_w, seed_r, refused, |m| {
            index.append_incoming(node, edge, m)?;
            // Existing pending-child authorization remains outside the index.
            m.store(1)?;
            pending.push(node);
            Ok::<_, TransportError>(())
        });
        assert_eq!(answer.is_ok(), complete);
        if !complete {
            assert!(matches!(
                answer,
                Err(TransportError::QuotaExceeded(TransportQuota::Reserve)
                    | TransportError::ObservationInterrupted)
            ));
        }
        assert_eq!((visits, records), (after_w, after_r));
        let expected = [
            (TransportWork::Operation, 16),
            (TransportWork::Reserve, 8),
            (TransportWork::Reserve, 2),
        ];
        assert_eq!(events, expected[..prefix]);
        assert_eq!(pending, if complete { vec![node] } else { vec![] });
        facts(&index, node, None, Some(edge));
        // Dropping the local index and retrying cannot recover an old partial
        // output. This fresh owner starts empty and must buy the row anew.
        drop(index);
        facts(&fresh(), node, None, None);
    }
}

#[test]
fn n1_index_out_of_range_access_is_metered_and_structured() {
    let valid = MonoCatId::from_u32(0);
    let owner = DefId::from_u32(0);
    let edge = (owner, MonoCatId::from_u32(1), 0);
    // Avoid the entity type's reserved u32::MAX sentinel.
    for invalid in [MonoCatId::from_u32(3), MonoCatId::from_u32(u32::MAX - 1)] {
        let mut index = fresh();
        for operation in 0..4 {
            let (answer, visits, records, events) = metered(19, 23, None, |m| match operation {
                0 => index.occurrence(invalid, m).map(|_| ()),
                1 => index.incoming_is(invalid, edge, m).map(|_| ()),
                2 => index.record_occurrence(invalid, owner, m),
                3 => index.append_incoming(invalid, edge, m),
                _ => unreachable!(),
            });
            assert!(
                matches!(answer, Err(TransportError::Invalid(_))),
                "operation={operation}"
            );
            assert_eq!((visits, records), (35, 23));
            assert_eq!(events, vec![(TransportWork::Operation, 16)]);
            facts(&index, valid, None, None);
        }
    }
}
