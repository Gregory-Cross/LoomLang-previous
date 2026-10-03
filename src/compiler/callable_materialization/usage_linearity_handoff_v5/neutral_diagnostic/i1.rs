//! I1's actual local counters, separate from observer/P accounting.
//! No native state is recovered from a diagnostic row.
use super::super::{I1Error, I1Session};
use super::{Cause, Epoch, Invalid, NativeFailure};

impl I1Session {
    pub(in super::super) fn neutral_values(&self) -> [u64; 8] {
        let c = self.counters;
        [
            c.protocol_declarations as u64,
            c.protocol_references as u64,
            c.parameter_entries as u64,
            c.capture_records as u64,
            c.canonical_identity_work as u64,
            c.aggregate_work as u64,
            c.canonical_bytes as u64,
            c.peak_semantic_depth as u64,
        ]
    }

    pub(in super::super) fn neutral_open(mut self, parent: Option<Epoch>) -> Self {
        if let Some(h) = self.observation.neutral_handle() {
            let l = self.limits;
            let limits = [
                l.protocol_declarations as u64,
                l.protocol_references as u64,
                l.parameter_entries as u64,
                l.capture_records as u64,
                l.canonical_identity_work as u64,
                l.aggregate_work as u64,
                l.canonical_bytes as u64,
                l.semantic_depth as u64,
            ];
            self.neutral_epoch = h.window(1, 1, &self.neutral_values(), &limits, parent);
        }
        self
    }

    pub(in super::super) fn neutral_observe(
        &mut self,
        before: &[u64; 8],
        amount: usize,
        result: &Result<(), I1Error>,
    ) {
        let Some(h) = self.observation.neutral_handle() else {
            return;
        };
        let Some(epoch) = self.neutral_epoch else {
            h.invalidate(Invalid::Unavailable);
            return;
        };
        // The return slot describes this operation only. Older provisional
        // causes remain in the sink and must still be explicitly disposed of.
        self.neutral_cause = None;
        // An AO refusal is already linked to its request. It is not a second
        // I1 native refusal; observe the unchanged local state without a Cause.
        let failure = match result {
            Ok(()) | Err(I1Error::ObservationInterrupted) => None,
            Err(I1Error::ResourceLimitExceeded { resource, limit }) => Some(NativeFailure {
                code: 1,
                resource: resource_id(resource),
                limit: *limit as u64,
                amount: amount as u64,
            }),
            Err(I1Error::ResourceCounterOverflow(resource)) => Some(NativeFailure {
                code: 2,
                resource: resource_id(resource),
                limit: 0,
                amount: amount as u64,
            }),
            Err(I1Error::CanonicalLengthOverflow) => Some(NativeFailure {
                code: 3,
                resource: 7,
                limit: 0,
                amount: amount as u64,
            }),
            Err(I1Error::SemanticDepthExceeded(limit)) => Some(NativeFailure {
                code: 4,
                resource: 8,
                limit: *limit as u64,
                amount: amount as u64,
            }),
            Err(_) => {
                h.invalidate(Invalid::Shape);
                None
            }
        };
        if failure.is_some_and(|f| f.resource == 0) {
            h.invalidate(Invalid::Shape);
        }
        let observed = h.local(epoch, before, &self.neutral_values(), failure);
        if let Some(cause) = observed {
            // Publication requires an actual Err-path consumer to take this
            // exact token. Never infer propagation from the latest event.
            self.neutral_cause = Some(cause);
        }
    }

    pub(in super::super) fn take_neutral_cause(&mut self) -> Option<Cause> {
        self.neutral_cause.take()
    }
}

fn resource_id(resource: &str) -> u64 {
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

impl Clone for I1Session {
    fn clone(&self) -> Self {
        // The same native clone operations as the original derive. Diagnostic
        // failure does not stop or alter any of these copies.
        let value = Self {
            observation: self.observation.clone(),
            limits: self.limits,
            counters: self.counters,
            collision_index: self.collision_index.clone(),
            force_digest: self.force_digest,
            neutral_epoch: None,
            neutral_cause: None,
        };
        value.neutral_open(self.neutral_epoch)
    }
}

impl Drop for I1Session {
    fn drop(&mut self) {
        if let (Some(h), Some(epoch)) = (self.observation.neutral_handle(), self.neutral_epoch) {
            h.close(epoch, &self.neutral_values());
        }
    }
}
