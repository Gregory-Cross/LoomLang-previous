//! Nonsemantic, transaction-local instrumentation for frozen authority work.
//!
//! No observer is retained by a semantic record. Existing entry points use the
//! disabled handle; an observing caller owns both its policy and its failure.
//! There is no global, thread-local, raw-pointer, or ambient accounting state.

use super::I1Error;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AuthorityWorkV1 {
    RecordVisit,
    CanonicalByteRead,
    CanonicalByteWrite,
    Operation,
    /// Frozen C1 defines this as the deterministic logical comparison-work
    /// bound for canonical ordering. It intentionally subsumes comparator
    /// implementation reads performed by `Ord`; charging those byte loads
    /// again would make the proof depend on the standard-library sort.
    Ordering,
    PathMember,
    RecordReservation,
}

// Likewise, `Operation` is the logical bound for BTree lookup/insertion
// mechanics. Canonical bytes explicitly materialized as owned keys are still
// charged through `copy_source_canonical_bytes`, and explicit semantic byte
// equality remains charged through `compare_bytes`; internal tree comparator
// loads are not separately counted.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AuthorityObservationFailureV1 {
    Limit {
        resource: &'static str,
        limit: usize,
    },
    Overflow {
        resource: &'static str,
    },
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DiagnosticScanKindV1 {
    Family,
    Scc,
}

/// Test-only observations of real operands and phase boundaries, not charges.
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub(super) enum AuthorityDiagnosticEventV1 {
    FunctionEntered(DiagnosticScanKindV1),
    ScanEntered(DiagnosticScanKindV1),
    PairReached {
        kind: DiagnosticScanKindV1,
        left_bytes: usize,
        right_bytes: usize,
    },
    PhaseEntered(&'static str),
    PhaseExited(&'static str, bool),
    IndexSpanEntered {
        name: &'static str,
        kind: u8,
    },
    IndexSpanExited(bool),
    CoreSpanEntered {
        name: &'static str,
        builder: bool,
    },
    CoreSpanExited(bool),
    IndexScc {
        members: usize,
        identity_bytes: usize,
        member_bytes: usize,
        owner_min: usize,
        owner_max: usize,
    },
    IndexEntry {
        kind: u8,
        key_bytes: usize,
        value_bytes: usize,
    },
}

/// A diagnostic child interval. Early returns record incomplete work, including
/// accepted charges before a later authorization fails. No charge or byte copy.
#[cfg(test)]
pub(super) struct DiagnosticIndexSpanV1 {
    observer: AuthorityObservationV1,
    completed: bool,
}

#[cfg(test)]
impl DiagnosticIndexSpanV1 {
    pub(super) fn complete(mut self) {
        self.completed = true;
    }
}

#[cfg(test)]
impl Drop for DiagnosticIndexSpanV1 {
    fn drop(&mut self) {
        self.observer
            .diagnostic(AuthorityDiagnosticEventV1::IndexSpanExited(self.completed));
    }
}

/// Core intervals have their own event stack, preserving index-root semantics.
/// The guard also records partial work on every early return from a child/root.
#[cfg(test)]
pub(super) struct DiagnosticCoreSpanV1 {
    observer: AuthorityObservationV1,
    completed: bool,
}

#[cfg(test)]
impl DiagnosticCoreSpanV1 {
    pub(super) fn complete(mut self) {
        self.completed = true;
    }
}

#[cfg(test)]
impl Drop for DiagnosticCoreSpanV1 {
    fn drop(&mut self) {
        self.observer
            .diagnostic(AuthorityDiagnosticEventV1::CoreSpanExited(self.completed));
    }
}

struct ObservationStateV1 {
    callback: Box<dyn FnMut(AuthorityWorkV1, usize) -> Result<(), AuthorityObservationFailureV1>>,
    failure: Option<AuthorityObservationFailureV1>,
    #[cfg(test)]
    operation_boundary: Option<Box<dyn FnMut(&'static str, bool)>>,
    #[cfg(test)]
    diagnostic: Option<Box<dyn FnMut(AuthorityDiagnosticEventV1)>>,
}

/// Clones share only a caller-owned accounting sink, never semantic authority.
/// The handle does not enter any canonical encoding or frozen readiness record.
#[derive(Clone, Default)]
pub(super) struct AuthorityObservationV1(Option<Rc<RefCell<ObservationStateV1>>>);

impl std::fmt::Debug for AuthorityObservationV1 {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AuthorityObservationV1")
            .field("enabled", &self.0.is_some())
            .finish()
    }
}

impl AuthorityObservationV1 {
    pub(super) fn disabled() -> Self {
        Self(None)
    }

    pub(super) fn new(
        callback: impl FnMut(AuthorityWorkV1, usize) -> Result<(), AuthorityObservationFailureV1>
        + 'static,
    ) -> Self {
        Self(Some(Rc::new(RefCell::new(ObservationStateV1 {
            callback: Box::new(callback),
            failure: None,
            #[cfg(test)]
            operation_boundary: None,
            #[cfg(test)]
            diagnostic: None,
        }))))
    }

    pub(super) fn failure(&self) -> Option<AuthorityObservationFailureV1> {
        self.0.as_ref().and_then(|state| state.borrow().failure)
    }

    /// Test-only markers identify the actual operation under test. They neither
    /// charge work nor alter semantic decisions, and are absent in production.
    #[cfg(test)]
    pub(super) fn with_operation_boundary(
        self,
        callback: impl FnMut(&'static str, bool) + 'static,
    ) -> Self {
        self.0
            .as_ref()
            .expect("enabled test observer")
            .borrow_mut()
            .operation_boundary = Some(Box::new(callback));
        self
    }

    #[cfg(test)]
    pub(super) fn operation_boundary(&self, name: &'static str, completed: bool) {
        if let Some(state) = &self.0 {
            if let Some(callback) = state.borrow_mut().operation_boundary.as_mut() {
                callback(name, completed);
            }
        }
    }

    #[cfg(test)]
    pub(super) fn with_diagnostic(
        self,
        callback: impl FnMut(AuthorityDiagnosticEventV1) + 'static,
    ) -> Self {
        self.0
            .as_ref()
            .expect("enabled test observer")
            .borrow_mut()
            .diagnostic = Some(Box::new(callback));
        self
    }

    #[cfg(test)]
    pub(super) fn diagnostic(&self, event: AuthorityDiagnosticEventV1) {
        if let Some(state) = &self.0 {
            if let Some(callback) = state.borrow_mut().diagnostic.as_mut() {
                callback(event);
            }
        }
    }

    #[cfg(test)]
    pub(super) fn index_span(&self, name: &'static str, kind: u8) -> DiagnosticIndexSpanV1 {
        self.diagnostic(AuthorityDiagnosticEventV1::IndexSpanEntered { name, kind });
        DiagnosticIndexSpanV1 {
            observer: self.clone(),
            completed: false,
        }
    }

    #[cfg(test)]
    pub(super) fn core_span(&self, name: &'static str, builder: bool) -> DiagnosticCoreSpanV1 {
        self.diagnostic(AuthorityDiagnosticEventV1::CoreSpanEntered { name, builder });
        DiagnosticCoreSpanV1 {
            observer: self.clone(),
            completed: false,
        }
    }

    /// Must be called before the operation it authorizes. On rejection, the
    /// frozen implementation propagates an interruption; the observing entry
    /// boundary returns the caller's resource error, not a semantic decision.
    pub(super) fn charge(&self, work: AuthorityWorkV1, amount: usize) -> Result<(), I1Error> {
        let Some(state) = &self.0 else {
            return Ok(());
        };
        let mut state = state.borrow_mut();
        if state.failure.is_some() {
            return Err(I1Error::ObservationInterrupted);
        }
        if let Err(failure) = (state.callback)(work, amount) {
            state.failure = Some(failure);
            return Err(I1Error::ObservationInterrupted);
        }
        Ok(())
    }

    pub(super) fn add(&self, left: usize, right: usize) -> Result<usize, I1Error> {
        left.checked_add(right).ok_or_else(|| {
            if let Some(state) = &self.0 {
                state
                    .borrow_mut()
                    .failure
                    .get_or_insert(AuthorityObservationFailureV1::Overflow {
                        resource: "authority observation",
                    });
            }
            I1Error::CanonicalLengthOverflow
        })
    }

    pub(super) fn compare_bytes(&self, left: &[u8], right: &[u8]) -> Result<bool, I1Error> {
        if self.0.is_none() {
            return Ok(left == right);
        }
        if left.len() != right.len() {
            return Ok(false);
        }
        self.charge(AuthorityWorkV1::CanonicalByteRead, left.len())?;
        // One logical byte comparison per pair, including the complete payload.
        // A mismatch never silently abbreviates the charged comparison.
        let difference = left
            .iter()
            .zip(right)
            .fold(0u8, |acc, (a, b)| acc | (a ^ b));
        Ok(difference == 0)
    }

    /// Preauthorizes the complete byte-pair traversal that an immediately
    /// following frozen structural equality may perform. The original equality
    /// remains the semantic authority; this is accounting only.
    pub(super) fn precharge_structural_equality(
        &self,
        left_canonical_bound: usize,
        right_canonical_bound: usize,
    ) -> Result<(), I1Error> {
        self.charge(
            AuthorityWorkV1::CanonicalByteRead,
            left_canonical_bound.max(right_canonical_bound),
        )
    }

    /// Complete logical canonical byte-pair allowance for one immediately
    /// following explicit ordering comparison, not physical read telemetry.
    /// Preserve the original comparator (including its fixed identity fields).
    /// Unlike Ordering, this amount is not a collection length for sort_work.
    pub(super) fn precharge_canonical_ordering_comparison(
        &self,
        left_canonical_bound: usize,
        right_canonical_bound: usize,
    ) -> Result<(), I1Error> {
        self.charge(
            AuthorityWorkV1::CanonicalByteRead,
            left_canonical_bound.max(right_canonical_bound),
        )
    }

    /// Accounts for retaining an existing canonical payload in a second owned
    /// byte buffer. The source was already produced in this transaction, so the
    /// copy creates canonical output without reclassifying it as predecessor
    /// source authority.
    pub(super) fn retain_canonical_copy(&self, bytes: usize) -> Result<(), I1Error> {
        self.charge(AuthorityWorkV1::CanonicalByteWrite, bytes)
    }

    /// Clones an already transaction-local value whose `Clone` implementation
    /// allocates a second owned canonical buffer. The authorization precedes
    /// the clone; the original buffer was already accounted in this
    /// transaction and is not reclassified as predecessor input.
    pub(super) fn clone_retained_canonical<T: Clone>(
        &self,
        value: &T,
        canonical_bytes: usize,
    ) -> Result<T, I1Error> {
        self.retain_canonical_copy(canonical_bytes)?;
        Ok(value.clone())
    }

    /// Clones predecessor/source authority containing one or more owned
    /// canonical buffers. The caller supplies the checked total size of the
    /// buffers actually copied by `Clone`; both authorizations precede the
    /// unchanged clone operation.
    pub(super) fn clone_source_canonical<T: Clone>(
        &self,
        value: &T,
        canonical_bytes: usize,
    ) -> Result<T, I1Error> {
        self.charge(AuthorityWorkV1::CanonicalByteRead, canonical_bytes)?;
        self.charge(AuthorityWorkV1::CanonicalByteWrite, canonical_bytes)?;
        Ok(value.clone())
    }

    /// Copies predecessor/source canonical authority into a newly retained
    /// transaction-local key or payload. Both authorizations precede the copy.
    pub(super) fn copy_source_canonical_bytes(&self, bytes: &[u8]) -> Result<Vec<u8>, I1Error> {
        self.charge(AuthorityWorkV1::CanonicalByteRead, bytes.len())?;
        self.charge(AuthorityWorkV1::CanonicalByteWrite, bytes.len())?;
        Ok(bytes.to_vec())
    }

    /// Materializes a freshly encoded canonical scalar or tag as an owned
    /// transaction-local byte value. No predecessor bytes are read.
    pub(super) fn emit_fresh_canonical_bytes(&self, bytes: &[u8]) -> Result<Vec<u8>, I1Error> {
        self.charge(AuthorityWorkV1::CanonicalByteWrite, bytes.len())?;
        Ok(bytes.to_vec())
    }
}

/// Copies retained/source canonical authority into a newly encoded payload.
/// The source bytes are visited and the destination bytes are emitted.
pub(super) fn append_canonical_bytes(
    target: &mut Vec<u8>,
    bytes: &[u8],
    observation: &AuthorityObservationV1,
) -> Result<(), I1Error> {
    observation.charge(AuthorityWorkV1::CanonicalByteRead, bytes.len())?;
    observation.charge(AuthorityWorkV1::CanonicalByteWrite, bytes.len())?;
    target.extend_from_slice(bytes);
    Ok(())
}

/// Emits bytes that were freshly encoded by the current operation. These are
/// canonical output only; they are not predecessor/source authority reads.
pub(super) fn emit_canonical_bytes(
    target: &mut Vec<u8>,
    bytes: &[u8],
    observation: &AuthorityObservationV1,
) -> Result<(), I1Error> {
    observation.charge(AuthorityWorkV1::CanonicalByteWrite, bytes.len())?;
    target.extend_from_slice(bytes);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn observed_append_is_raw_and_frozen_framing_is_unchanged() {
        let observation = AuthorityObservationV1::new(|_, _| Ok(()));
        let mut raw = vec![0xaa];
        append_canonical_bytes(&mut raw, &[1, 2, 3], &observation).unwrap();
        assert_eq!(raw, [0xaa, 1, 2, 3]); // No implicit length or domain framing.

        let mut ordinary = Vec::new();
        let mut observed = Vec::new();
        super::super::write_bytes(&mut ordinary, b"abc").unwrap();
        super::super::write_bytes_observed(&mut observed, b"abc", &observation).unwrap();
        assert_eq!(ordinary, observed);
        assert_eq!(observed, [3, 0, 0, 0, 0, 0, 0, 0, b'a', b'b', b'c']);

        let mut ordinary = super::super::I1Session::new(super::super::I1Limits::default());
        let mut observed =
            super::super::I1Session::observed(super::super::I1Limits::default(), &observation);
        let before = ordinary.mint(b"FROZEN", vec![4, 5, 6]).unwrap();
        let after = observed.mint(b"FROZEN", vec![4, 5, 6]).unwrap();
        assert_eq!(before, after);
        assert_eq!(before.canonical_bytes(), after.canonical_bytes());
        assert_eq!(ordinary.counters, observed.counters);
        assert_eq!(ordinary.collision_index, observed.collision_index);
        after.validate_observed(b"FROZEN", &observation).unwrap();
    }

    #[test]
    fn source_copy_and_fresh_emission_have_distinct_events_but_identical_bytes() {
        let source_counts = Rc::new(RefCell::new([0usize; 2]));
        let captured = Rc::clone(&source_counts);
        let observation = AuthorityObservationV1::new(move |work, amount| {
            let mut counts = captured.borrow_mut();
            match work {
                AuthorityWorkV1::CanonicalByteRead => counts[0] += amount,
                AuthorityWorkV1::CanonicalByteWrite => counts[1] += amount,
                _ => {}
            }
            Ok(())
        });
        let mut copied = Vec::new();
        append_canonical_bytes(&mut copied, b"abc", &observation).unwrap();
        assert_eq!(*source_counts.borrow(), [3, 3]);

        let emission_counts = Rc::new(RefCell::new([0usize; 2]));
        let captured = Rc::clone(&emission_counts);
        let observation = AuthorityObservationV1::new(move |work, amount| {
            let mut counts = captured.borrow_mut();
            match work {
                AuthorityWorkV1::CanonicalByteRead => counts[0] += amount,
                AuthorityWorkV1::CanonicalByteWrite => counts[1] += amount,
                _ => {}
            }
            Ok(())
        });
        let mut emitted = Vec::new();
        emit_canonical_bytes(&mut emitted, b"abc", &observation).unwrap();
        assert_eq!(*emission_counts.borrow(), [0, 3]);
        assert_eq!(copied, emitted);
    }

    #[test]
    fn canonical_clone_authorization_precedes_the_clone() {
        #[derive(Debug, PartialEq, Eq)]
        struct CloneProbe(Rc<RefCell<usize>>);
        impl Clone for CloneProbe {
            fn clone(&self) -> Self {
                *self.0.borrow_mut() += 1;
                Self(Rc::clone(&self.0))
            }
        }

        let clone_count = Rc::new(RefCell::new(0usize));
        let probe = CloneProbe(Rc::clone(&clone_count));
        let reject = AuthorityObservationV1::new(|work, _| {
            if work == AuthorityWorkV1::CanonicalByteWrite {
                Err(AuthorityObservationFailureV1::Limit {
                    resource: "test canonical output",
                    limit: 0,
                })
            } else {
                Ok(())
            }
        });
        assert_eq!(
            reject.clone_source_canonical(&probe, 1),
            Err(I1Error::ObservationInterrupted)
        );
        assert_eq!(*clone_count.borrow(), 0);

        let counts = Rc::new(RefCell::new([0usize; 2]));
        let captured = Rc::clone(&counts);
        let observation = AuthorityObservationV1::new(move |work, amount| {
            match work {
                AuthorityWorkV1::CanonicalByteRead => captured.borrow_mut()[0] += amount,
                AuthorityWorkV1::CanonicalByteWrite => captured.borrow_mut()[1] += amount,
                _ => {}
            }
            Ok(())
        });
        observation.clone_source_canonical(&probe, 7).unwrap();
        observation.clone_retained_canonical(&probe, 5).unwrap();
        assert_eq!(*clone_count.borrow(), 2);
        assert_eq!(*counts.borrow(), [7, 12]);
    }

    #[test]
    fn retained_key_copy_charges_read_and_write_before_copy() {
        let events = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let observed_events = events.clone();
        let observation = AuthorityObservationV1::new(move |work, amount| {
            observed_events.borrow_mut().push((work, amount));
            Ok(())
        });
        let copied = observation
            .copy_source_canonical_bytes(&[1, 2, 3, 4])
            .unwrap();
        assert_eq!(copied, [1, 2, 3, 4]);
        assert_eq!(
            events.borrow().as_slice(),
            [
                (AuthorityWorkV1::CanonicalByteRead, 4),
                (AuthorityWorkV1::CanonicalByteWrite, 4),
            ]
        );
    }

    #[test]
    fn structural_equality_is_precharged_before_the_frozen_comparison() {
        let observed = Rc::new(RefCell::new(Vec::new()));
        let captured = Rc::clone(&observed);
        let observer = AuthorityObservationV1::new(move |work, amount| {
            captured.borrow_mut().push((work, amount));
            Ok(())
        });
        observer.precharge_structural_equality(3, 7).unwrap();
        assert_eq!(
            observed.borrow().as_slice(),
            &[(AuthorityWorkV1::CanonicalByteRead, 7)]
        );
        assert_eq!([1u8, 2, 3], [1u8, 2, 3]);
    }

    #[test]
    fn observer_failure_stops_before_work_and_stays_transaction_local() {
        let counter = Rc::new(RefCell::new(0usize));
        let captured = counter.clone();
        let observer = AuthorityObservationV1::new(move |_, amount| {
            let mut value = captured.borrow_mut();
            if amount > 3 - *value {
                return Err(AuthorityObservationFailureV1::Limit {
                    resource: "test visits",
                    limit: 3,
                });
            }
            *value += amount;
            Ok(())
        });
        assert!(
            observer
                .compare_bytes(b"abc", b"abd")
                .is_ok_and(|same| !same)
        );
        assert_eq!(*counter.borrow(), 3);
        assert_eq!(
            observer.compare_bytes(b"x", b"x"),
            Err(I1Error::ObservationInterrupted)
        );
        assert_eq!(*counter.borrow(), 3);
        assert_eq!(
            observer.clone().charge(AuthorityWorkV1::Operation, 0),
            Err(I1Error::ObservationInterrupted)
        );
        assert!(
            AuthorityObservationV1::disabled()
                .compare_bytes(b"abc", b"abc")
                .unwrap()
        );
    }
}
