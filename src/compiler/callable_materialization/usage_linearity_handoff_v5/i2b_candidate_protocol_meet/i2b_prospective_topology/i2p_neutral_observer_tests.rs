//! Real observer/meter/census controls with literal, independent operands.
use super::*;

fn i1_pair(limits: I1Limits) -> (nd::Owner, I1Session, I1Session) {
    let (owner, _, _, observer) = setup(
        I2paLimitsV1::default(),
        Default::default(),
        Default::default(),
    );
    let traced = I1Session::observed(limits, &observer);
    assert_i1_snapshot(&owner, &traced, 0, "constructor");
    (owner, traced, I1Session::new(limits))
}

fn assert_i1_snapshot(owner: &nd::Owner, session: &I1Session, index: usize, step: &str) {
    let report = owner.report();
    let row = report.window(index).unwrap();
    assert_eq!(
        report.invalid,
        0,
        "{step}: native={:?}, row={row:?}, diagnostic={:?}",
        session.neutral_values(),
        report.diagnostic
    );
    assert_eq!(&row[51..59], &session.neutral_values(), "{step}");
}

#[test]
fn nd16_i1_category_and_aggregate_refusals_keep_native_prefix() {
    for aggregate in [false, true] {
        let mut limits = I1Limits::default();
        if aggregate {
            limits.aggregate_work = 2;
        } else {
            limits.protocol_references = 2;
        }
        let (owner, mut traced, mut plain) = i1_pair(limits);
        for amount in [2, 1] {
            assert_eq!(
                traced.charge(ResourceKind::ProtocolReference, amount),
                plain.charge(ResourceKind::ProtocolReference, amount)
            );
            assert_eq!(traced.counters, plain.counters);
            assert_i1_snapshot(&owner, &traced, 0, "charge");
        }
        let expected = [0, 3, 0, 0, 0, if aggregate { 3 } else { 2 }, 0, 0];
        assert_eq!(traced.neutral_values(), expected);
        assert!(traced.take_neutral_cause().is_some());
        drop(traced);
        let report = owner.report();
        assert_eq!(report.invalid, 0);
        let row = report.window(0).unwrap();
        assert_eq!(row[5], 2);
        assert_eq!(&row[51..59], &expected);
        assert_eq!(&row[121..129], &[0, 2, 0, 0, 0, 2, 0, 0]);
        assert_eq!(&row[156..164], &expected);
        assert_eq!(report.compiler[0], 0);
    }
}

#[test]
fn nd16_i1_canonical_byte_exact_and_short_do_not_replay_charge() {
    for allowance in [3, 2] {
        let mut limits = I1Limits::default();
        limits.canonical_bytes = allowance;
        let (owner, mut traced, mut plain) = i1_pair(limits);
        let actual = traced.mint(b"D", vec![1, 2]);
        assert_eq!(actual, plain.mint(b"D", vec![1, 2]));
        assert_eq!(actual.is_ok(), allowance == 3);
        assert_eq!(traced.counters, plain.counters);
        assert_eq!(traced.collision_index, plain.collision_index);
        assert_i1_snapshot(&owner, &traced, 0, "mint");
        assert_eq!(traced.neutral_values(), [0, 0, 0, 0, 1, 1, 3, 0]);
        drop(traced);
        let report = owner.report();
        assert_eq!(report.invalid, 0);
        let row = report.window(0).unwrap();
        assert_eq!(&row[51..59], &[0, 0, 0, 0, 1, 1, 3, 0]);
        if allowance == 2 {
            assert_eq!(&row[121..129], &[0, 0, 0, 0, 1, 1, 0, 0]);
            assert_eq!(row[11], 7);
            assert_eq!(row[12], 3);
        }
    }
}

#[test]
fn nd16_i1_depth_retains_the_excessive_native_maximum() {
    let mut limits = I1Limits::default();
    limits.semantic_depth = 2;
    let (owner, mut traced, mut plain) = i1_pair(limits);
    for depth in [2, 3] {
        assert_eq!(traced.observe_depth(depth), plain.observe_depth(depth));
        assert_eq!(traced.counters, plain.counters);
        assert_i1_snapshot(&owner, &traced, 0, "depth");
    }
    drop(traced);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    let row = report.window(0).unwrap();
    assert_eq!(&row[51..59], &[0, 0, 0, 0, 0, 0, 0, 3]);
    assert_eq!(row[10], 4);
    assert_eq!(row[11], 8);
}

#[test]
fn nd16_i1_observer_refusal_is_not_a_second_local_refusal() {
    let mut limits = I2paLimitsV1::default();
    limits.source_records = 0;
    let (owner, _, _, observer) = setup(limits, Default::default(), Default::default());
    let mut session = I1Session::observed(I1Limits::default(), &observer);
    assert_eq!(
        session.charge(ResourceKind::ProtocolReference, 1),
        Err(I1Error::ObservationInterrupted)
    );
    assert_eq!(session.neutral_values(), [0; 8]);
    assert!(session.take_neutral_cause().is_none());
    assert!(observer.neutral_cause().is_some());
    drop(session);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.window(0).unwrap()[8], 0);
    assert_eq!(report.compiler[0], 0);
}

#[test]
fn nd16_i1_clone_forks_nonzero_state_and_native_collision_index() {
    let (owner, mut traced, _) = i1_pair(I1Limits::default());
    traced.mint(b"D", vec![1, 2]).unwrap();
    assert_i1_snapshot(&owner, &traced, 0, "parent mint");
    let mut child = traced.clone();
    assert_i1_snapshot(&owner, &child, 1, "child clone");
    assert_eq!(child.collision_index, traced.collision_index);
    assert_eq!(child.counters, traced.counters);
    child.charge(ResourceKind::ProtocolReference, 2).unwrap();
    assert_eq!(traced.counters.protocol_references, 0);
    drop(child);
    drop(traced);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    let parent = report.window(0).unwrap();
    let child = report.window(1).unwrap();
    assert_eq!(child[1], parent[0]);
    assert_eq!(&child[16..24], &[0, 0, 0, 0, 1, 1, 3, 0]);
    assert_eq!(&child[51..59], &[0, 2, 0, 0, 1, 3, 3, 0]);
    assert_eq!(child[5], 2);
    assert_eq!(parent[5], 2);
}

#[test]
fn nd16_i1_invalid_sink_keeps_errors_and_output_unchanged() {
    let (owner, mut traced, mut plain) = i1_pair(I1Limits::default());
    drop(owner);
    assert_eq!(traced.mint(b"D", vec![1, 2]), plain.mint(b"D", vec![1, 2]));
    assert_eq!(traced.counters, plain.counters);
    assert_eq!(traced.collision_index, plain.collision_index);
}

fn setup(
    limits: I2paLimitsV1,
    initial: I2paReadinessCountersV1,
    census: I2paFrozenObservationCensusV1,
) -> (
    nd::Owner,
    Rc<RefCell<I2paMeterV1>>,
    Rc<RefCell<I2paFrozenObservationCensusV1>>,
    AuthorityObservationV1,
) {
    let (owner, meter) = traced(limits, initial);
    let meter = Rc::new(RefCell::new(meter));
    let census = Rc::new(RefCell::new(census));
    let observer = i2pa_authority_observer(&meter, &census);
    (owner, meter, census, observer)
}

fn read_refusal() -> (
    nd::Owner,
    Rc<RefCell<I2paMeterV1>>,
    Rc<RefCell<I2paFrozenObservationCensusV1>>,
    AuthorityObservationV1,
) {
    let mut limits = I2paLimitsV1::default();
    limits.source_canonical_bytes = 5;
    limits.aggregate_work = 32;
    let state = setup(limits, Default::default(), Default::default());
    state
        .3
        .charge(AuthorityWorkV1::CanonicalByteRead, 2)
        .unwrap();
    assert_eq!(
        state.3.charge(AuthorityWorkV1::CanonicalByteRead, 4),
        Err(I1Error::ObservationInterrupted)
    );
    state
}

#[test]
fn nd16_ao_normalized_exact_and_one_short_keep_literal_amounts() {
    for allowance in [9, 8] {
        let mut limits = I2paLimitsV1::default();
        limits.canonical_ordering_work = allowance;
        limits.aggregate_work = 9;
        let (owner, meter, census, observer) =
            setup(limits, Default::default(), Default::default());
        let result = observer.charge(AuthorityWorkV1::Ordering, 3);
        let mut expected = [0; 16];
        let mut c = [0; 6];
        if allowance == 9 {
            assert_eq!(result, Ok(()));
            expected[12] = 9;
            expected[14] = 9;
            c[3] = 9;
            c[5] = 9;
        } else {
            assert_eq!(result, Err(I1Error::ObservationInterrupted));
        }
        assert_eq!(vector(meter.borrow().counters), expected);
        assert_eq!(census_vector(*census.borrow()), c);
        assert_eq!(owner.report().invalid, 0);
        assert_eq!(owner.report().slab.unwrap()[5], 0);
        assert_eq!(owner.report().compiler[0], 0);
    }
}

#[test]
fn nd16_ao_read_refusal_is_provisional_and_preserves_prefix() {
    let (owner, meter, census, observer) = read_refusal();
    let mut expected = [0; 16];
    expected[1] = 2;
    expected[14] = 2;
    assert_eq!(vector(meter.borrow().counters), expected);
    assert_eq!(census_vector(*census.borrow()), [0, 2, 0, 0, 0, 2]);
    assert_eq!(
        observer.failure(),
        Some(AuthorityObservationFailureV1::Limit {
            resource: "I2-P-A source canonical bytes",
            limit: 5
        })
    );
    assert!(observer.neutral_cause().is_some());
    assert_eq!(owner.report().invalid, 0);
    assert_eq!(owner.report().compiler[0], 0);
}

#[test]
fn nd16_ao_aggregate_refusal_keeps_the_other_category() {
    let mut limits = I2paLimitsV1::default();
    limits.aggregate_work = 5;
    let (owner, meter, census, observer) = setup(limits, Default::default(), Default::default());
    observer
        .charge(AuthorityWorkV1::CanonicalByteWrite, 2)
        .unwrap();
    assert_eq!(
        observer.charge(AuthorityWorkV1::CanonicalByteRead, 4),
        Err(I1Error::ObservationInterrupted)
    );
    let mut p = [0; 16];
    p[11] = 2;
    p[14] = 2;
    assert_eq!(vector(meter.borrow().counters), p);
    assert_eq!(census_vector(*census.borrow()), [0, 0, 2, 0, 0, 2]);
    assert_eq!(
        observer.failure(),
        Some(AuthorityObservationFailureV1::Limit {
            resource: "I2-P-A aggregate work",
            limit: 5
        })
    );
    assert_eq!(owner.report().invalid, 0);
}

#[test]
fn nd16_ao_normalization_overflow_has_no_primitive_or_denial() {
    let initial = I2paReadinessCountersV1 {
        reconstruction_work: 3,
        aggregate_work: 3,
        ..Default::default()
    };
    let c = I2paFrozenObservationCensusV1 {
        reconstruction_work: 3,
        aggregate_work: 3,
        ..Default::default()
    };
    let (owner, meter, census, observer) = setup(Default::default(), initial, c);
    assert_eq!(
        observer.charge(AuthorityWorkV1::Ordering, usize::MAX),
        Err(I1Error::ObservationInterrupted)
    );
    assert_eq!(
        observer.failure(),
        Some(AuthorityObservationFailureV1::Overflow {
            resource: "I2-P-A canonical ordering work"
        })
    );
    assert_eq!(meter.borrow().counters, initial);
    assert_eq!(*census.borrow(), c);
    let h = owner.handle();
    let cause = observer.neutral_cause().unwrap();
    let context = h.origin_context(cause).unwrap();
    let cause = h.propagate(cause, context, 700).unwrap();
    h.commit_failure(cause, 700, 9, 10);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.slab.unwrap()[80], 0);
    assert_eq!(report.compiler[14], 2);
    assert_eq!(report.compiler[16], 0);
    assert_eq!(&report.compiler[20..36], &vector(initial));
    assert_eq!(&report.compiler[55..71], &vector(initial));
}

#[test]
fn nd16_ao_mirror_failure_keeps_accepted_work_and_partial_census() {
    let c = I2paFrozenObservationCensusV1 {
        aggregate_work: usize::MAX,
        ..Default::default()
    };
    let (owner, meter, census, observer) = setup(Default::default(), Default::default(), c);
    assert_eq!(
        observer.charge(AuthorityWorkV1::CanonicalByteRead, 7),
        Err(I1Error::ObservationInterrupted)
    );
    let mut p = [0; 16];
    p[1] = 7;
    p[14] = 7;
    assert_eq!(vector(meter.borrow().counters), p);
    assert_eq!(census_vector(*census.borrow()), [0, 7, 0, 0, 0, u64::MAX]);
    assert_eq!(
        observer.failure(),
        Some(AuthorityObservationFailureV1::Overflow {
            resource: "I2-P-A frozen observation aggregate"
        })
    );
    let h = owner.handle();
    let cause = observer.neutral_cause().unwrap();
    let context = h.origin_context(cause).unwrap();
    let cause = h.propagate(cause, context, 700).unwrap();
    h.commit_failure(cause, 700, 9, 10);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.slab.unwrap()[80], 0);
    assert_eq!(report.compiler[14], 3);
    assert_ne!(report.compiler[16], 0);
    assert_eq!(&report.compiler[20..26], &[0, 0, 0, 0, 0, u64::MAX]);
    assert_eq!(&report.compiler[55..61], &[0, 7, 0, 0, 0, u64::MAX]);
}

#[test]
fn nd16_ao_sticky_clones_and_add_keep_the_original_cause() {
    let (owner, meter, census, observer) = read_refusal();
    let old = observer.neutral_cause();
    let clone = observer.clone();
    assert_eq!(
        clone.charge(AuthorityWorkV1::Ordering, usize::MAX),
        Err(I1Error::ObservationInterrupted)
    );
    assert_eq!(
        clone.charge(AuthorityWorkV1::Operation, 0),
        Err(I1Error::ObservationInterrupted)
    );
    assert_eq!(
        clone.add(usize::MAX, 1),
        Err(I1Error::CanonicalLengthOverflow)
    );
    assert_eq!(clone.add(2, 3), Ok(5));
    assert_eq!(clone.neutral_cause(), old);
    assert_eq!(observer.neutral_cause(), old);
    assert_eq!(meter.borrow().counters.source_canonical_bytes, 2);
    assert_eq!(census.borrow().source_canonical_bytes, 2);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    let cells = report.slab.unwrap();
    assert_eq!(cells[8], 2);
    assert_eq!(cells[10], 1);
    assert_eq!(cells[5], 0);
}

#[test]
fn nd16_ao_add_overflow_is_distinct_and_never_enters_callback() {
    let (owner, meter, census, observer) =
        setup(Default::default(), Default::default(), Default::default());
    assert_eq!(observer.add(usize::MAX, 0), Ok(usize::MAX));
    assert_eq!(
        observer.add(usize::MAX, 1),
        Err(I1Error::CanonicalLengthOverflow)
    );
    assert_eq!(
        observer.clone().charge(AuthorityWorkV1::Operation, 0),
        Err(I1Error::ObservationInterrupted)
    );
    assert_eq!(observer.add(2, 3), Ok(5));
    assert_eq!(vector(meter.borrow().counters), [0; 16]);
    assert_eq!(census_vector(*census.borrow()), [0; 6]);
    let h = owner.handle();
    let cause = observer.neutral_cause().unwrap();
    let context = h.origin_context(cause).unwrap();
    let cause = h.propagate(cause, context, 700).unwrap();
    h.commit_failure(cause, 700, 9, 10);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.compiler[14], 4);
    assert_eq!(&report.compiler[20..22], &[u64::MAX, 1]);
    assert_eq!(&report.compiler[55..57], &[u64::MAX, 1]);
    assert_eq!(report.slab.unwrap()[80], 0);
}

#[test]
fn nd16_ao_handled_first_denial_does_not_replace_later_propagated_cause() {
    let (owner, meter, census, observer) = read_refusal();
    let h = owner.handle();
    let first = observer.neutral_cause().unwrap();
    let context = h.origin_context(first).unwrap();
    let first = h.propagate(first, context, 700).unwrap();
    h.handled(first, 700);
    assert_eq!(owner.report().compiler[0], 0);
    let second_observer = i2pa_authority_observer(&meter, &census);
    assert_eq!(
        second_observer.charge(AuthorityWorkV1::CanonicalByteRead, 5),
        Err(I1Error::ObservationInterrupted)
    );
    let second = second_observer.neutral_cause().unwrap();
    assert_ne!(first, second);
    let context = h.origin_context(second).unwrap();
    let second = h.propagate(second, context, 701).unwrap();
    let second = h.propagate(second, 701, 702).unwrap();
    h.commit_failure(second, 702, 9, 10);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.compiler[9], 5);
    assert_eq!(report.compiler[10], 5);
    let cells = report.slab.unwrap();
    assert_eq!(cells[85], 4);
    assert_eq!(cells[9], 1);
    assert_eq!(cells[2], 0);
}

#[test]
fn nd16_ao_wrong_propagation_context_cannot_publish() {
    let (owner, _, _, observer) = read_refusal();
    let h = owner.handle();
    let cause = observer.neutral_cause().unwrap();
    let context = h.origin_context(cause).unwrap();
    let cause = h.propagate(cause, context, 700).unwrap();
    assert!(h.propagate(cause, 701, 702).is_none());
    h.commit_failure(cause, 701, 9, 10);
    assert_eq!(owner.report().diagnostic[4], nd::Invalid::CauseLink as u64);
    assert_eq!(owner.report().compiler[0], 0);
}

#[test]
fn nd16_ao_legacy_denial_callback_runs_after_native_borrows_end() {
    use std::cell::Cell;
    for mode in 0..3 {
        let mut limits = I2paLimitsV1::default();
        limits.source_canonical_bytes = 3;
        let c = I2paFrozenObservationCensusV1 {
            aggregate_work: if mode == 2 { usize::MAX } else { 0 },
            ..Default::default()
        };
        let (owner, meter, census, observer) = setup(limits, Default::default(), c);
        let checked = Rc::new(Cell::new(0));
        let flag = Rc::clone(&checked);
        let m = Rc::clone(&meter);
        let c = Rc::clone(&census);
        let observer = observer.with_denied_authorization(move |_, _, _, _| {
            let available = m.try_borrow().is_ok() && c.try_borrow().is_ok();
            flag.set(if available { flag.get() + 1 } else { 100 });
        });
        let (work, amount) = match mode {
            0 => (AuthorityWorkV1::CanonicalByteRead, 4),
            1 => (AuthorityWorkV1::Ordering, usize::MAX),
            _ => (AuthorityWorkV1::CanonicalByteRead, 2),
        };
        assert_eq!(
            observer.charge(work, amount),
            Err(I1Error::ObservationInterrupted)
        );
        assert_eq!(checked.get(), 1);
        assert_eq!(owner.report().invalid, 0);
        assert_eq!(owner.report().slab.unwrap()[5], 0);
    }
}
