//! Native budget mirrors. These hooks never authorize or recover native state.
//! Offsets 208..212 are reserved for native kinds 2..7, with EA association slot 191 zero.
use super::*;

const LAST_EVENT: usize = 208;
const LAST_OPERATION: usize = 209;
const WRAPPER_PARENT: usize = 210;
const WRAPPER_COUNT: usize = 211;
const GENERIC_COUNT: usize = 212;

fn i1_resource_id(resource: &str) -> u64 {
    match resource {
        "protocol declarations" => 1,
        "protocol references" => 2,
        "parameter entries" => 3,
        "capture records" => 4,
        "canonical identity work" => 5,
        "aggregate handoff work" => 6,
        "canonical bytes" => 7,
        _ => 0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) struct LocalEvent {
    namespace: u64,
    transaction: u64,
    epoch: Epoch,
    sequence: u64,
    cause: Option<Cause>,
}

/// Transient diagnostic metadata only; no native limits or counters are stored.
#[derive(Debug, Default)]
pub(in super::super) struct Window {
    handle: Option<Handle>,
    epoch: Option<Epoch>,
    kind: u64,
    site: u64,
    cause: Option<Cause>,
    event: Option<LocalEvent>,
}

impl Window {
    pub(in super::super) fn i1_error_info(
        error: &super::super::I1Error,
    ) -> Option<super::ea_context::ErrorInfo> {
        use super::super::I1Error;
        let (code, resource, limit, presence) = match error {
            I1Error::ResourceLimitExceeded { resource, limit } => {
                let resource = i1_resource_id(resource);
                (1, resource, *limit as u64, 1)
            }
            I1Error::ResourceCounterOverflow(resource) => (2, i1_resource_id(resource), 0, 0),
            I1Error::CanonicalLengthOverflow => (3, 7, 0, 0),
            I1Error::SemanticDepthExceeded(limit) => (4, 8, *limit as u64, 1),
            _ => return None,
        };
        if resource == 0 {
            return None;
        }
        Some(super::ea_context::ErrorInfo {
            failure: NativeFailure {
                code,
                resource,
                limit,
                amount: 0,
            },
            presence,
            detail: 0,
            lane: 0,
            prior: 0,
        })
    }
    pub(in super::super) fn open(
        observation: &super::super::AuthorityObservationV1,
        kind: u64,
        site: u64,
        initial: &[u64],
        limits: &[u64],
    ) -> Self {
        Self::open_handle(
            observation.neutral_handle().cloned(),
            kind,
            site,
            initial,
            limits,
        )
    }

    /// Root-owned CM bridges can provide the weak route without an AO callback.
    pub(in super::super) fn open_handle(
        handle: Option<Handle>,
        kind: u64,
        site: u64,
        initial: &[u64],
        limits: &[u64],
    ) -> Self {
        let epoch = handle
            .as_ref()
            .and_then(|h| h.window(kind, site, initial, limits, None));
        Self {
            handle,
            epoch,
            kind,
            site,
            cause: None,
            event: None,
        }
    }

    /// Same native copies, fresh child epoch. A failed sink never blocks cloning.
    pub(in super::super) fn fork(&self, actual: &[u64], limits: &[u64]) -> Self {
        let handle = self.handle.clone();
        let epoch = handle
            .as_ref()
            .and_then(|h| h.window(self.kind, self.site, actual, limits, self.epoch));
        Self {
            handle,
            epoch,
            kind: self.kind,
            site: self.site,
            cause: None,
            event: None,
        }
    }

    pub(in super::super) fn observe(
        &mut self,
        operation: u64,
        before: &[u64],
        after: &[u64],
        failure: Option<NativeFailure>,
        parent: Option<LocalEvent>,
    ) -> Option<LocalEvent> {
        // These slots refer only to the operation just returned by native code.
        self.cause = None;
        self.event = None;
        let Some(handle) = &self.handle else {
            return None;
        };
        let Some(epoch) = self.epoch else {
            handle.invalidate(Invalid::Unavailable);
            return None;
        };
        let event = handle.native_local_event(epoch, operation, before, after, failure, parent);
        if let Some(event) = event {
            self.cause = event.cause;
            self.event = Some(event);
        }
        event
    }

    pub(in super::super) fn event(&self) -> Option<LocalEvent> {
        self.event
    }
    pub(in super::super) fn take_cause(&mut self) -> Option<Cause> {
        self.cause.take()
    }

    /// Called only at the selected callee's actual Err return, before its owners
    /// drop. The caller frame is explicit; no previous/nearby cause is searched.
    pub(in super::super) fn returned(cause: Cause, site: u64) -> Option<Cause> {
        super::ea_context::link_cause(cause, 0, site)
    }

    pub(in super::super) fn invalidate(&self, why: Invalid) {
        if let Some(handle) = &self.handle {
            handle.invalidate(why);
        }
    }

    pub(in super::super) fn close(&self, actual: &[u64]) {
        if let Some(handle) = &self.handle {
            if let Some(epoch) = self.epoch {
                handle.close(epoch, actual);
            } else {
                handle.invalidate(Invalid::Unavailable);
            }
        }
    }
}

impl Handle {
    /// One primitive copy transaction; success also returns an exact event token.
    /// Linked wrappers update only their additional fields and add no P debit.
    pub(in super::super) fn native_local_event(
        &self,
        epoch: Epoch,
        operation: u64,
        before: &[u64],
        after: &[u64],
        failure: Option<NativeFailure>,
        parent: Option<LocalEvent>,
    ) -> Option<LocalEvent> {
        self.with(|cells| {
            check_p_active(cells)?;
            let base = epoch_base(cells, epoch)?;
            if !(2..=7).contains(&cells[base + 2]) || cells[base + 191] != 0 || operation == 0 {
                return Err(Invalid::Shape);
            }
            if let Some(parent) = parent {
                if parent.namespace != cells[NAMESPACE]
                    || parent.transaction != cells[1]
                    || parent.epoch != epoch
                    || parent.sequence != cells[base + LAST_EVENT]
                    || parent.cause.is_some()
                    || cells[base + LAST_OPERATION] != 1
                    || operation != 2
                    || cells[base + 2] != 5
                    || before.len() != 35
                    || after.len() != 35
                {
                    return Err(Invalid::CauseLink);
                }
                // The D record wrapper does not repeat any generic update.
                if before
                    .iter()
                    .zip(after)
                    .enumerate()
                    .any(|(i, (a, b))| i != 9 && i != 10 && a != b)
                {
                    return Err(Invalid::MismatchedState);
                }
            } else if operation == 2 {
                return Err(Invalid::CauseLink);
            }
            let cause = local_event(cells, epoch, before, after, failure)?;
            let sequence = cells[0];
            cells[base + LAST_EVENT] = sequence;
            cells[base + LAST_OPERATION] = operation;
            if let Some(parent) = parent {
                cells[base + WRAPPER_PARENT] = parent.sequence;
                cells[base + WRAPPER_COUNT] = plus(cells[base + WRAPPER_COUNT], 1)?;
            }
            if operation == 1 {
                cells[base + GENERIC_COUNT] = plus(cells[base + GENERIC_COUNT], 1)?;
            }
            Ok(LocalEvent {
                namespace: cells[NAMESPACE],
                transaction: cells[1],
                epoch,
                sequence,
                cause,
            })
        })
    }
}
