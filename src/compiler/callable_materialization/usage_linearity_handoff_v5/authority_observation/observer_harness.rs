//! Actual AuthorityObservationV1 caller harnesses; no observer implementation copy.
//!
//! This child module is included only for native tests or Kani. Its scripted
//! callback is an adversarial stimulus, NOT the P meter/independent-census adapter.
//! Kani execution and support for Rc/RefCell/dynamic callbacks are still pending.

use super::{AuthorityObservationFailureV1 as Failure, AuthorityObservationV1 as Observer};
use super::{AuthorityWorkV1 as Work, I1Error};
use std::cell::RefCell;
use std::rc::Rc;

const TRACE_CAPACITY: usize = 8;
const PAYLOAD_CAPACITY: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Event {
    Charge {
        work: Work,
        amount: usize,
        accepted: bool,
    },
    CloneEntered {
        source: usize,
        bytes: usize,
    },
}

#[derive(Debug, PartialEq, Eq)]
struct Trace {
    events: [Option<Event>; TRACE_CAPACITY],
    len: usize,
    callbacks: usize,
    clones: usize,
    accepted_read: usize,
    accepted_write: usize,
}

impl Trace {
    fn new() -> Self {
        Self {
            events: [None; TRACE_CAPACITY],
            len: 0,
            callbacks: 0,
            clones: 0,
            accepted_read: 0,
            accepted_write: 0,
        }
    }

    fn push(&mut self, event: Event) {
        assert!(self.len < TRACE_CAPACITY, "ei16 trace capacity exceeded");
        self.events[self.len] = Some(event);
        self.len += 1;
    }
}

// This is a real Clone implementation on a real owned Vec. Entry is observed
// independently of the callback, before copying any of this value's bytes.
// It is not an observation of arbitrary allocations or arbitrary T::clone.
struct CloneProbe {
    canonical: Vec<u8>,
    source: usize,
    trace: Rc<RefCell<Trace>>,
}

impl Clone for CloneProbe {
    fn clone(&self) -> Self {
        {
            let mut trace = self.trace.borrow_mut();
            trace.push(Event::CloneEntered {
                source: self.source,
                bytes: self.canonical.len(),
            });
            trace.clones += 1;
        }
        Self {
            canonical: self.canonical.clone(),
            source: self.source,
            trace: Rc::clone(&self.trace),
        }
    }
}

fn failure(overflow: bool, limit: usize, second: bool) -> Failure {
    let resource = if second {
        "ei16 second callback"
    } else {
        "ei16 first callback"
    };
    if overflow {
        Failure::Overflow { resource }
    } else {
        Failure::Limit { resource, limit }
    }
}

fn charge_event(work: Work, amount: usize, accepted: bool) -> Option<Event> {
    Some(Event::Charge {
        work,
        amount,
        accepted,
    })
}

fn clone_event(source: usize, bytes: usize) -> Option<Event> {
    Some(Event::CloneEntered { source, bytes })
}

#[derive(Clone, Copy)]
struct CloneOutcome {
    first_ok: bool,
    second_ok: bool,
    calls: usize,
    clones: usize,
}

// Two protected caller attempts. deny_at is a structural callback ordinal:
// 0 means all accepted; 1..=4 rejects exactly that attempted authorization.
// No assumption establishes authorization order, latching, or byte preservation.
fn check_clone_sequence(
    bytes: [[u8; PAYLOAD_CAPACITY]; 2],
    lengths: [usize; 2],
    deny_at: usize,
    denial: Failure,
    retry_amount: usize,
) -> CloneOutcome {
    assert!(lengths[0] <= PAYLOAD_CAPACITY && lengths[1] <= PAYLOAD_CAPACITY);
    assert!(deny_at <= 4);
    let trace = Rc::new(RefCell::new(Trace::new()));
    let callback_trace = Rc::clone(&trace);
    let observer = Observer::new(move |work, amount| {
        let mut trace = callback_trace.borrow_mut();
        trace.callbacks += 1;
        let accepted = trace.callbacks != deny_at;
        trace.push(Event::Charge {
            work,
            amount,
            accepted,
        });
        if !accepted {
            return Err(denial);
        }
        match work {
            Work::CanonicalByteRead => trace.accepted_read += amount,
            Work::CanonicalByteWrite => trace.accepted_write += amount,
            _ => panic!("ei16 unexpected clone authorization category"),
        }
        Ok(())
    });
    // The pre-existing clone must see the same real Rc<RefCell> failure state.
    let shared = observer.clone();
    let first_source = CloneProbe {
        canonical: bytes[0][..lengths[0]].to_vec(),
        source: 0,
        trace: Rc::clone(&trace),
    };
    let second_source = CloneProbe {
        canonical: bytes[1][..lengths[1]].to_vec(),
        source: 1,
        trace: Rc::clone(&trace),
    };

    let first = observer.clone_source_canonical(&first_source, first_source.canonical.len());
    // Retain the first owned result through the second attempt.
    let second = shared.clone_source_canonical(&second_source, second_source.canonical.len());
    let first_ok = deny_at == 0 || deny_at >= 3;
    let second_ok = deny_at == 0;
    match &first {
        Ok(value) => {
            assert!(first_ok, "ei16 rejected first caller returned success");
            assert_eq!(value.canonical.as_slice(), &bytes[0][..lengths[0]]);
            assert_eq!(value.source, 0);
        }
        Err(error) => {
            assert!(!first_ok, "ei16 authorized first caller rejected");
            assert_eq!(*error, I1Error::ObservationInterrupted);
        }
    }
    match &second {
        Ok(value) => {
            assert!(second_ok, "ei16 rejected second caller returned success");
            assert_eq!(value.canonical.as_slice(), &bytes[1][..lengths[1]]);
            assert_eq!(value.source, 1);
        }
        Err(error) => {
            assert!(!second_ok, "ei16 authorized second caller rejected");
            assert_eq!(*error, I1Error::ObservationInterrupted);
        }
    }
    assert_eq!(first_source.canonical.as_slice(), &bytes[0][..lengths[0]]);
    assert_eq!(second_source.canonical.as_slice(), &bytes[1][..lengths[1]]);

    let r0 = charge_event(Work::CanonicalByteRead, lengths[0], true);
    let w0 = charge_event(Work::CanonicalByteWrite, lengths[0], true);
    let c0 = clone_event(0, lengths[0]);
    let r1 = charge_event(Work::CanonicalByteRead, lengths[1], true);
    let w1 = charge_event(Work::CanonicalByteWrite, lengths[1], true);
    let c1 = clone_event(1, lengths[1]);
    // Independent, finite expected event roster, not a call to the target.
    let (events, calls, clones, read, write) = match deny_at {
        0 => (
            [r0, w0, c0, r1, w1, c1, None, None],
            4,
            2,
            lengths[0] + lengths[1],
            lengths[0] + lengths[1],
        ),
        1 => (
            [
                charge_event(Work::CanonicalByteRead, lengths[0], false),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
            ],
            1,
            0,
            0,
            0,
        ),
        2 => (
            [
                r0,
                charge_event(Work::CanonicalByteWrite, lengths[0], false),
                None,
                None,
                None,
                None,
                None,
                None,
            ],
            2,
            0,
            lengths[0],
            0,
        ),
        3 => (
            [
                r0,
                w0,
                c0,
                charge_event(Work::CanonicalByteRead, lengths[1], false),
                None,
                None,
                None,
                None,
            ],
            3,
            1,
            lengths[0],
            lengths[0],
        ),
        4 => (
            [
                r0,
                w0,
                c0,
                r1,
                charge_event(Work::CanonicalByteWrite, lengths[1], false),
                None,
                None,
                None,
            ],
            4,
            1,
            lengths[0] + lengths[1],
            lengths[0],
        ),
        _ => unreachable!(),
    };
    let expected_failure = if deny_at == 0 { None } else { Some(denial) };
    assert_eq!(observer.failure(), expected_failure);
    assert_eq!(shared.failure(), expected_failure);
    {
        let actual = trace.borrow();
        assert_eq!(
            actual.events, events,
            "ei16 authorization/Clone event order"
        );
        assert_eq!(actual.len, calls + clones);
        assert_eq!(actual.callbacks, calls);
        assert_eq!(actual.clones, clones);
        assert_eq!(actual.accepted_read, read);
        assert_eq!(actual.accepted_write, write);
    }

    if expected_failure.is_some() {
        // This explicit charging retry is separate from the two Clone callers.
        assert_eq!(
            shared.charge(Work::Operation, retry_amount),
            Err(I1Error::ObservationInterrupted)
        );
        assert_eq!(
            shared.charge(Work::CanonicalByteWrite, 0),
            Err(I1Error::ObservationInterrupted)
        );
        // Later arithmetic failure must not overwrite the callback's first error.
        assert_eq!(
            observer.add(usize::MAX, 1),
            Err(I1Error::CanonicalLengthOverflow)
        );
        // These real fast paths do NOT consult the charge latch.
        assert_eq!(shared.add(2, 3), Ok(5));
        assert_eq!(shared.compare_bytes(&[1], &[]), Ok(false));
        // Equal empty slices do charge even with zero amount.
        assert_eq!(
            shared.compare_bytes(&[], &[]),
            Err(I1Error::ObservationInterrupted)
        );
        assert_eq!(observer.failure(), expected_failure);
        assert_eq!(shared.failure(), expected_failure);
        let actual = trace.borrow();
        assert_eq!(
            actual.events, events,
            "ei16 callback was retried after failure"
        );
        assert_eq!(actual.callbacks, calls);
        assert_eq!(actual.accepted_read, read);
        assert_eq!(actual.accepted_write, write);
        assert_eq!(actual.clones, clones);
    }
    CloneOutcome {
        first_ok: first.is_ok(),
        second_ok: second.is_ok(),
        calls,
        clones,
    }
}

// Full-width request forwarding is a different subject from bounded Vec cloning.
// Callback acceptance is scripted; no meter/aggregate-budget semantics are claimed.
fn check_direct_charge(
    amounts: [usize; 2],
    reject: [bool; 2],
    overflow: [bool; 2],
    limits: [usize; 2],
) {
    let events = Rc::new(RefCell::new([None; 2]));
    let count = Rc::new(RefCell::new(0usize));
    let captured_events = Rc::clone(&events);
    let captured_count = Rc::clone(&count);
    let failures = [
        failure(overflow[0], limits[0], false),
        failure(overflow[1], limits[1], true),
    ];
    let observer = Observer::new(move |work, amount| {
        let mut count = captured_count.borrow_mut();
        assert!(*count < 2, "ei16 excess direct callback");
        captured_events.borrow_mut()[*count] = charge_event(work, amount, !reject[*count]);
        let outcome = if reject[*count] {
            Err(failures[*count])
        } else {
            Ok(())
        };
        *count += 1;
        outcome
    });
    let shared = observer.clone();
    let first = observer.charge(Work::Operation, amounts[0]);
    let second = shared.charge(Work::RecordVisit, amounts[1]);
    assert_eq!(
        first,
        if reject[0] {
            Err(I1Error::ObservationInterrupted)
        } else {
            Ok(())
        }
    );
    assert_eq!(
        second,
        if reject[0] || reject[1] {
            Err(I1Error::ObservationInterrupted)
        } else {
            Ok(())
        }
    );
    let expected = if reject[0] {
        Some(failures[0])
    } else if reject[1] {
        Some(failures[1])
    } else {
        None
    };
    assert_eq!(observer.failure(), expected);
    assert_eq!(shared.failure(), expected);
    assert_eq!(*count.borrow(), if reject[0] { 1 } else { 2 });
    assert_eq!(
        *events.borrow(),
        [
            charge_event(Work::Operation, amounts[0], !reject[0]),
            if reject[0] {
                None
            } else {
                charge_event(Work::RecordVisit, amounts[1], !reject[1])
            },
        ]
    );
}

fn check_add(left: usize, right: usize, initial: Option<Failure>) -> bool {
    let calls = Rc::new(RefCell::new(0usize));
    let captured = Rc::clone(&calls);
    let callback_failure = initial.unwrap_or(failure(false, 0, false));
    let observer = Observer::new(move |_, _| {
        *captured.borrow_mut() += 1;
        Err(callback_failure)
    });
    if initial.is_some() {
        assert_eq!(
            observer.charge(Work::Operation, 0),
            Err(I1Error::ObservationInterrupted)
        );
    }
    let shared = observer.clone();
    // Independent overflow predicate; the specification does not call checked_add.
    let overflows = left > usize::MAX - right;
    let result = observer.add(left, right);
    if overflows {
        assert_eq!(result, Err(I1Error::CanonicalLengthOverflow));
    } else {
        assert_eq!(result, Ok(left + right));
    }
    let expected = initial.or(if overflows {
        Some(Failure::Overflow {
            resource: "authority observation",
        })
    } else {
        None
    });
    assert_eq!(observer.failure(), expected);
    assert_eq!(shared.failure(), expected);
    assert_eq!(*calls.borrow(), usize::from(initial.is_some()));
    assert_eq!(shared.add(0, 0), Ok(0));
    assert_eq!(shared.compare_bytes(&[0], &[]), Ok(false));
    if expected.is_some() {
        assert_eq!(
            shared.charge(Work::Operation, usize::MAX),
            Err(I1Error::ObservationInterrupted)
        );
    }
    assert_eq!(observer.failure(), expected);
    assert_eq!(*calls.borrow(), usize::from(initial.is_some()));
    overflows
}

fn check_disabled(bytes: [u8; PAYLOAD_CAPACITY], len: usize) {
    assert!(len <= PAYLOAD_CAPACITY);
    let trace = Rc::new(RefCell::new(Trace::new()));
    let value = CloneProbe {
        canonical: bytes[..len].to_vec(),
        source: 0,
        trace: Rc::clone(&trace),
    };
    let observer = Observer::disabled();
    let cloned = observer
        .clone_source_canonical(&value, value.canonical.len())
        .unwrap();
    assert_eq!(cloned.canonical.as_slice(), &bytes[..len]);
    assert_eq!(trace.borrow().clones, 1);
    assert_eq!(trace.borrow().callbacks, 0);
    assert_eq!(
        trace.borrow().events,
        [
            clone_event(0, len),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ]
    );
    assert_eq!(
        observer.add(usize::MAX, 1),
        Err(I1Error::CanonicalLengthOverflow)
    );
    assert_eq!(observer.failure(), None);
    assert_eq!(observer.charge(Work::Operation, usize::MAX), Ok(()));
}

// Two helper calls, on distinct observer states; the failed state's shared
// handle is retried only through charge(0). No process-global isolation premise.
fn check_isolation(bytes: [u8; PAYLOAD_CAPACITY], len: usize, denial: Failure) {
    assert!(len <= PAYLOAD_CAPACITY);
    let rejected_trace = Rc::new(RefCell::new(Trace::new()));
    let rejected_callback = Rc::clone(&rejected_trace);
    let rejected = Observer::new(move |work, amount| {
        let mut trace = rejected_callback.borrow_mut();
        trace.callbacks += 1;
        trace.push(Event::Charge {
            work,
            amount,
            accepted: false,
        });
        Err(denial)
    });
    let shared = rejected.clone();
    let source = CloneProbe {
        canonical: bytes[..len].to_vec(),
        source: 0,
        trace: Rc::clone(&rejected_trace),
    };
    assert!(matches!(
        rejected.clone_source_canonical(&source, source.canonical.len()),
        Err(I1Error::ObservationInterrupted)
    ));
    assert_eq!(
        shared.charge(Work::Operation, 0),
        Err(I1Error::ObservationInterrupted)
    );

    let independent_trace = Rc::new(RefCell::new(Trace::new()));
    let independent_callback = Rc::clone(&independent_trace);
    let independent = Observer::new(move |work, amount| {
        let mut trace = independent_callback.borrow_mut();
        trace.callbacks += 1;
        trace.push(Event::Charge {
            work,
            amount,
            accepted: true,
        });
        Ok(())
    });
    assert_eq!(independent.failure(), None);
    let independent_source = CloneProbe {
        canonical: bytes[..len].to_vec(),
        source: 1,
        trace: Rc::clone(&independent_trace),
    };
    let copied = independent
        .clone_source_canonical(&independent_source, independent_source.canonical.len())
        .unwrap();
    assert_eq!(copied.canonical.as_slice(), &bytes[..len]);
    assert_eq!(source.canonical.as_slice(), &bytes[..len]);
    assert_eq!(independent_source.canonical.as_slice(), &bytes[..len]);
    assert_eq!(independent.failure(), None);
    assert_eq!(rejected.failure(), Some(denial));
    assert_eq!(shared.failure(), Some(denial));
    assert_eq!(rejected_trace.borrow().callbacks, 1);
    assert_eq!(rejected_trace.borrow().clones, 0);
    assert_eq!(
        rejected_trace.borrow().events,
        [
            charge_event(Work::CanonicalByteRead, len, false),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ]
    );
    assert_eq!(independent_trace.borrow().callbacks, 2);
    assert_eq!(independent_trace.borrow().clones, 1);
    assert_eq!(
        independent_trace.borrow().events,
        [
            charge_event(Work::CanonicalByteRead, len, true),
            charge_event(Work::CanonicalByteWrite, len, true),
            clone_event(1, len),
            None,
            None,
            None,
            None,
            None,
        ]
    );
}

// Five bounded Kani harnesses. Unwind 16 is a proposed completeness budget,
// not an assumption of completion: retain unwinding assertions in the actual run.
#[cfg(kani)]
#[kani::proof]
#[kani::unwind(16)]
fn i2pa_kani_observer_clone_sequences() {
    let lengths: [usize; 2] = kani::any();
    let deny_at: usize = kani::any();
    kani::assume(lengths[0] <= PAYLOAD_CAPACITY && lengths[1] <= PAYLOAD_CAPACITY);
    kani::assume(deny_at <= 4);
    let overflow: bool = kani::any();
    let limit: usize = kani::any();
    let outcome = check_clone_sequence(
        kani::any(),
        lengths,
        deny_at,
        failure(overflow, limit, false),
        kani::any(),
    );
    kani::cover!(
        outcome.first_ok && outcome.second_ok && outcome.clones == 2,
        "both Clone callers succeed"
    );
    kani::cover!(
        deny_at == 1 && outcome.calls == 1 && outcome.clones == 0,
        "first read denied and retry suppressed"
    );
    kani::cover!(
        deny_at == 2 && outcome.calls == 2 && outcome.clones == 0,
        "read accepted write denied"
    );
    kani::cover!(
        deny_at == 3 && outcome.first_ok && !outcome.second_ok,
        "first effect retained second read denied"
    );
    kani::cover!(
        deny_at == 4 && outcome.first_ok && !outcome.second_ok,
        "first effect retained second write denied"
    );
    kani::cover!(
        lengths == [0, 0] && deny_at == 2,
        "zero byte write still authorized"
    );
    kani::cover!(
        lengths == [2, 2] && deny_at == 0,
        "maximum structural payload"
    );
    kani::cover!(
        deny_at == 2 && !overflow && limit == usize::MAX,
        "full width limit payload retained"
    );
    kani::cover!(
        deny_at == 2 && overflow,
        "callback overflow variant retained"
    );
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(16)]
fn i2pa_kani_observer_direct_charge() {
    let amounts: [usize; 2] = kani::any();
    let reject: [bool; 2] = kani::any();
    let overflow: [bool; 2] = kani::any();
    let limits: [usize; 2] = kani::any();
    check_direct_charge(amounts, reject, overflow, limits);
    kani::cover!(
        !reject[0] && !reject[1] && amounts == [usize::MAX, usize::MAX],
        "full width forwarding without budget claim"
    );
    kani::cover!(
        reject[0] && !overflow[0] && limits[0] == usize::MAX,
        "first full width limit error"
    );
    kani::cover!(
        !reject[0] && reject[1] && overflow[1],
        "distinct second callback failure"
    );
    kani::cover!(
        reject[0] && reject[1] && overflow[0] != overflow[1],
        "first of distinct configured failures retained"
    );
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(16)]
fn i2pa_kani_observer_add() {
    let left: usize = kani::any();
    let right: usize = kani::any();
    let seeded: bool = kani::any();
    let overflow_failure: bool = kani::any();
    let initial = if seeded {
        Some(failure(overflow_failure, kani::any(), false))
    } else {
        None
    };
    let overflow = check_add(left, right, initial);
    kani::cover!(
        overflow && !seeded,
        "arithmetic overflow establishes failure"
    );
    kani::cover!(
        overflow && seeded && !overflow_failure,
        "arithmetic overflow preserves prior limit failure"
    );
    kani::cover!(
        overflow && seeded && overflow_failure,
        "arithmetic overflow preserves prior callback overflow"
    );
    kani::cover!(
        !overflow && seeded,
        "successful arithmetic is not globally terminal"
    );
    kani::cover!(
        left == usize::MAX && right == 0 && !seeded,
        "full width exact addition"
    );
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(16)]
fn i2pa_kani_observer_disabled() {
    let len: usize = kani::any();
    kani::assume(len <= PAYLOAD_CAPACITY);
    check_disabled(kani::any(), len);
    kani::cover!(len == 0, "disabled empty Clone");
    kani::cover!(len == PAYLOAD_CAPACITY, "disabled maximum payload Clone");
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(16)]
fn i2pa_kani_observer_isolation() {
    let len: usize = kani::any();
    kani::assume(len <= PAYLOAD_CAPACITY);
    check_isolation(kani::any(), len, failure(kani::any(), kani::any(), false));
    kani::cover!(
        len == 0,
        "shared zero request remains latched but independent empty Clone succeeds"
    );
    kani::cover!(
        len == PAYLOAD_CAPACITY,
        "independent observer retains nonempty Clone behavior"
    );
}

#[cfg(test)]
mod native {
    use super::*;

    #[test]
    fn i2pa_kani_native_clone_sequence_matrix() {
        for first_len in 0..=2 {
            for second_len in 0..=2 {
                for deny_at in 0..=4 {
                    for overflow in [false, true] {
                        for limit in [0, usize::MAX] {
                            check_clone_sequence(
                                [[0, 255], [128, 1]],
                                [first_len, second_len],
                                deny_at,
                                failure(overflow, limit, false),
                                usize::MAX,
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn i2pa_kani_native_later_write_denial_retains_first_clone() {
        let outcome = check_clone_sequence(
            [[2, 3], [5, 7]],
            [2, 2],
            4,
            failure(false, usize::MAX, false),
            0,
        );
        assert!(outcome.first_ok && !outcome.second_ok);
        assert_eq!((outcome.calls, outcome.clones), (4, 1));
    }

    #[test]
    fn i2pa_kani_native_zero_length_denial_still_latches() {
        let outcome = check_clone_sequence([[0; 2]; 2], [0, 0], 2, failure(true, 0, false), 0);
        assert!(!outcome.first_ok && !outcome.second_ok);
        assert_eq!((outcome.calls, outcome.clones), (2, 0));
    }

    #[test]
    fn i2pa_kani_native_direct_charge_full_width() {
        for first in [0, 1, usize::MAX - 1, usize::MAX] {
            for second in [0, 1, usize::MAX - 1, usize::MAX] {
                for reject in [[false, false], [true, false], [false, true], [true, true]] {
                    check_direct_charge([first, second], reject, [false, true], [usize::MAX, 0]);
                    check_direct_charge([first, second], reject, [true, false], [0, usize::MAX]);
                }
            }
        }
    }

    #[test]
    fn i2pa_kani_native_add_full_width_and_first_error() {
        for left in [0, 1, usize::MAX - 1, usize::MAX] {
            for right in [0, 1, usize::MAX - 1, usize::MAX] {
                for initial in [
                    None,
                    Some(failure(false, usize::MAX, false)),
                    Some(failure(true, 0, false)),
                ] {
                    check_add(left, right, initial);
                }
            }
        }
    }

    #[test]
    fn i2pa_kani_native_shared_and_independent_observers() {
        for len in 0..=2 {
            for overflow in [false, true] {
                check_isolation([0, 255], len, failure(overflow, usize::MAX, false));
            }
        }
    }

    #[test]
    fn i2pa_kani_native_disabled_observer() {
        for len in 0..=2 {
            check_disabled([0, 255], len);
        }
    }
}
