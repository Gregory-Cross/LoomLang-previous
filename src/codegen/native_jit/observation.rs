use super::{NativeJitError, NativeJitResult};

pub(crate) const EVENT_FUNCTION_ENTERED: u32 = 1;
pub(crate) const EVENT_FAILURE_SELECTED: u32 = 2;
pub(crate) const EVENT_CLEANUP_ACTION_STARTED: u32 = 3;
pub(crate) const EVENT_CLEANUP_CALL_ENTERED: u32 = 4;
pub(crate) const EVENT_CLEANUP_CALL_COMPLETED: u32 = 5;
pub(crate) const EVENT_PROOF_ONLY_BOUNDARY: u32 = 6;
pub(crate) const EVENT_RECURSION_ENTERED: u32 = 7;
pub(crate) const EVENT_RECURSION_LEFT: u32 = 8;
pub(crate) const EVENT_FAILURE_PROPAGATED: u32 = 9;
pub(crate) const EVENT_SUCCESS_RETURNED: u32 = 10;

const TRACE_PROTOCOL_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum NativeObservationMode {
    #[default]
    Disabled,
    CleanupTrace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NativeObserverFailure {
    BufferOverflow,
    InvalidEvent,
    CallbackPanicked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NativeCleanupRuntimeEvent {
    pub(crate) tag: u32,
    pub(crate) function: u32,
    pub(crate) first: u32,
    pub(crate) second: u32,
    pub(crate) third: u32,
}

pub(crate) struct FixedCapacityTraceBuffer {
    storage: Box<[Option<NativeCleanupRuntimeEvent>]>,
    length: usize,
}

impl FixedCapacityTraceBuffer {
    fn new(capacity: usize) -> NativeJitResult<Self> {
        if capacity == 0 {
            return Err(NativeJitError::CleanupObservation(
                "cleanup trace capacity must be nonzero".into(),
            ));
        }
        Ok(Self {
            storage: vec![None; capacity].into_boxed_slice(),
            length: 0,
        })
    }

    fn push(&mut self, event: NativeCleanupRuntimeEvent) -> Result<(), NativeObserverFailure> {
        let Some(slot) = self.storage.get_mut(self.length) else {
            return Err(NativeObserverFailure::BufferOverflow);
        };
        *slot = Some(event);
        self.length += 1;
        Ok(())
    }

    fn events(&self) -> &[Option<NativeCleanupRuntimeEvent>] {
        &self.storage[..self.length]
    }
}

pub(crate) struct NativeCleanupObserverContext {
    invocation_ordinal: u64,
    sequence_ordinal: u64,
    events: FixedCapacityTraceBuffer,
    failure: Option<NativeObserverFailure>,
    #[cfg(test)]
    panic_at_sequence: Option<u64>,
}

impl NativeCleanupObserverContext {
    pub(crate) fn new(invocation_ordinal: u64, capacity: usize) -> NativeJitResult<Box<Self>> {
        Ok(Box::new(Self {
            invocation_ordinal,
            sequence_ordinal: 0,
            events: FixedCapacityTraceBuffer::new(capacity)?,
            failure: None,
            #[cfg(test)]
            panic_at_sequence: None,
        }))
    }

    pub(crate) fn record_raw(
        &mut self,
        tag: u32,
        function: u32,
        first: u32,
        second: u32,
        third: u32,
    ) {
        if self.failure.is_some() {
            return;
        }
        #[cfg(test)]
        if self.panic_at_sequence == Some(self.sequence_ordinal) {
            panic!("injected invocation-local cleanup observer panic");
        }
        if !(EVENT_FUNCTION_ENTERED..=EVENT_SUCCESS_RETURNED).contains(&tag) {
            self.failure = Some(NativeObserverFailure::InvalidEvent);
            return;
        }
        let event = NativeCleanupRuntimeEvent {
            tag,
            function,
            first,
            second,
            third,
        };
        match self.events.push(event) {
            Ok(()) => {
                self.sequence_ordinal = match self.sequence_ordinal.checked_add(1) {
                    Some(next) => next,
                    None => {
                        self.failure = Some(NativeObserverFailure::BufferOverflow);
                        return;
                    }
                };
            }
            Err(failure) => self.failure = Some(failure),
        }
    }

    pub(crate) fn record_callback_panic(&mut self) {
        self.failure
            .get_or_insert(NativeObserverFailure::CallbackPanicked);
    }

    #[cfg(test)]
    pub(crate) fn inject_callback_panic_at(&mut self, sequence: u64) {
        self.panic_at_sequence = Some(sequence);
    }

    pub(crate) fn finish(self: Box<Self>) -> NativeJitResult<NativeCleanupTrace> {
        if let Some(failure) = self.failure {
            return Err(NativeJitError::CleanupObservation(format!(
                "observer failed: {failure:?}"
            )));
        }
        let events = self
            .events
            .events()
            .iter()
            .enumerate()
            .map(|(index, event)| {
                event.ok_or_else(|| {
                    NativeJitError::CleanupObservation(format!(
                        "trace prefix has an uninitialized slot at {index}"
                    ))
                })
            })
            .collect::<NativeJitResult<Vec<_>>>()?
            .into_boxed_slice();
        Ok(NativeCleanupTrace {
            invocation_ordinal: self.invocation_ordinal,
            events,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeCleanupTrace {
    pub(crate) invocation_ordinal: u64,
    pub(crate) events: Box<[NativeCleanupRuntimeEvent]>,
}

impl NativeCleanupTrace {
    pub(crate) fn canonical_bytes(&self) -> Box<[u8]> {
        let mut bytes = Vec::with_capacity(16 + self.events.len() * 20);
        bytes.extend_from_slice(b"LOOMNCTR");
        bytes.extend_from_slice(&TRACE_PROTOCOL_VERSION.to_le_bytes());
        bytes.extend_from_slice(&(self.events.len() as u64).to_le_bytes());
        for event in &self.events {
            bytes.extend_from_slice(&event.tag.to_le_bytes());
            bytes.extend_from_slice(&event.function.to_le_bytes());
            bytes.extend_from_slice(&event.first.to_le_bytes());
            bytes.extend_from_slice(&event.second.to_le_bytes());
            bytes.extend_from_slice(&event.third.to_le_bytes());
        }
        bytes.into_boxed_slice()
    }
}

pub(crate) fn validate_trace_shape(trace: &NativeCleanupTrace, status: i32) -> NativeJitResult<()> {
    let mut entered = 0usize;
    let mut recursion = 0isize;
    let mut selected = None;
    let mut propagated = None;
    let mut success = 0usize;
    for (index, event) in trace.events.iter().enumerate() {
        match event.tag {
            EVENT_FUNCTION_ENTERED => entered += 1,
            EVENT_FAILURE_SELECTED => selected = Some(event.first as i32),
            EVENT_RECURSION_ENTERED => recursion += 1,
            EVENT_RECURSION_LEFT => recursion -= 1,
            EVENT_FAILURE_PROPAGATED => propagated = Some(event.first as i32),
            EVENT_SUCCESS_RETURNED => success += 1,
            EVENT_CLEANUP_ACTION_STARTED
            | EVENT_CLEANUP_CALL_ENTERED
            | EVENT_CLEANUP_CALL_COMPLETED
            | EVENT_PROOF_ONLY_BOUNDARY => {}
            _ => {
                return Err(NativeJitError::CleanupObservation(format!(
                    "unknown cleanup trace tag at event {index}"
                )));
            }
        }
        if recursion < 0 {
            return Err(NativeJitError::CleanupObservation(format!(
                "recursion ledger underflow at event {index}"
            )));
        }
    }
    if entered == 0 || recursion != 0 {
        return Err(NativeJitError::CleanupObservation(
            "function-entry or recursion ledger is unbalanced".into(),
        ));
    }
    if status == 0 {
        if selected.is_some() || propagated.is_some() || success == 0 {
            return Err(NativeJitError::CleanupObservation(
                "successful trace contains failure authority or lacks success".into(),
            ));
        }
    } else if selected != Some(status) || propagated != Some(status) || success != 0 {
        return Err(NativeJitError::CleanupObservation(
            "failure trace changed status or published success".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn inactive_observer_storage_uses_only_safe_send_sync_composition() {
        assert_send_sync::<NativeCleanupObserverContext>();
    }

    #[test]
    fn fixed_trace_overflow_fails_closed_without_overwrite() {
        let mut context = NativeCleanupObserverContext::new(0, 1).unwrap();
        context.record_raw(EVENT_FUNCTION_ENTERED, 0, 0, 0, 0);
        context.record_raw(EVENT_SUCCESS_RETURNED, 0, 0, 0, 0);
        assert_eq!(context.failure, Some(NativeObserverFailure::BufferOverflow));
        assert_eq!(context.events.length, 1);
    }

    #[test]
    fn canonical_trace_excludes_invocation_and_pointer_identity() {
        let event = NativeCleanupRuntimeEvent {
            tag: EVENT_SUCCESS_RETURNED,
            function: 7,
            first: 0,
            second: 0,
            third: 0,
        };
        let left = NativeCleanupTrace {
            invocation_ordinal: 1,
            events: Box::new([event]),
        };
        let right = NativeCleanupTrace {
            invocation_ordinal: 99,
            events: Box::new([event]),
        };
        assert_eq!(left.canonical_bytes(), right.canonical_bytes());
    }

    #[test]
    fn callback_failure_is_reported_only_when_context_is_finished() {
        let mut context = NativeCleanupObserverContext::new(0, 4).unwrap();
        context.record_raw(EVENT_FUNCTION_ENTERED, 0, 0, 0, 0);
        context.record_callback_panic();
        assert!(matches!(
            context.finish(),
            Err(NativeJitError::CleanupObservation(_))
        ));
    }

    #[test]
    fn replay_shape_rejects_missing_recursion_leave_and_failure_success_mix() {
        let missing_leave = NativeCleanupTrace {
            invocation_ordinal: 0,
            events: Box::new([
                NativeCleanupRuntimeEvent {
                    tag: EVENT_FUNCTION_ENTERED,
                    function: 0,
                    first: 0,
                    second: 0,
                    third: 0,
                },
                NativeCleanupRuntimeEvent {
                    tag: EVENT_RECURSION_ENTERED,
                    function: 0,
                    first: 0,
                    second: 0,
                    third: 0,
                },
            ]),
        };
        assert!(validate_trace_shape(&missing_leave, 0).is_err());

        let failure_with_success = NativeCleanupTrace {
            invocation_ordinal: 0,
            events: Box::new([
                NativeCleanupRuntimeEvent {
                    tag: EVENT_FUNCTION_ENTERED,
                    function: 0,
                    first: 0,
                    second: 0,
                    third: 0,
                },
                NativeCleanupRuntimeEvent {
                    tag: EVENT_RECURSION_ENTERED,
                    function: 0,
                    first: 0,
                    second: 0,
                    third: 0,
                },
                NativeCleanupRuntimeEvent {
                    tag: EVENT_FAILURE_SELECTED,
                    function: 0,
                    first: 1,
                    second: 0,
                    third: 0,
                },
                NativeCleanupRuntimeEvent {
                    tag: EVENT_RECURSION_LEFT,
                    function: 0,
                    first: 0,
                    second: 0,
                    third: 0,
                },
                NativeCleanupRuntimeEvent {
                    tag: EVENT_FAILURE_PROPAGATED,
                    function: 0,
                    first: 1,
                    second: 0,
                    third: 0,
                },
                NativeCleanupRuntimeEvent {
                    tag: EVENT_SUCCESS_RETURNED,
                    function: 0,
                    first: 0,
                    second: 0,
                    third: 0,
                },
            ]),
        };
        assert!(validate_trace_shape(&failure_with_success, 1).is_err());
    }
}
