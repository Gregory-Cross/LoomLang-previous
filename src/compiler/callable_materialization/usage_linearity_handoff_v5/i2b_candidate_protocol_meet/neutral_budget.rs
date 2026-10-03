//! Actual meet budget state. Compatibility borrows are not diagnostic payload.
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::{
    Cause, Invalid, NativeFailure, Window,
};

impl I2bCandidateMeetBudget<'_> {
    pub(super) fn neutral_values(&self) -> [u64; 21] {
        let c = self.counters;
        [
            c.use_sites as u64,
            c.declaration_producers as u64,
            c.closed_declarations as u64,
            c.relations as u64,
            c.candidate_meets as u64,
            c.subject_memberships as u64,
            c.declaration_memberships as u64,
            c.candidate_no_common as u64,
            c.closed_use_no_common as u64,
            c.mismatch_facts as u64,
            c.mismatch_observations as u64,
            c.protocol_meets as u64,
            c.candidate_memberships as u64,
            c.prospective_ordinary as u64,
            c.prospective_traversal as u64,
            c.open_outcomes as u64,
            c.satisfaction_work as u64,
            c.field_disposition_work as u64,
            c.reconstruction_work as u64,
            c.canonical_bytes as u64,
            c.aggregate as u64,
        ]
    }
    fn neutral_limits(&self) -> [u64; 21] {
        let l = self.limits;
        [
            l.use_sites as u64,
            l.declaration_producers as u64,
            l.closed_declarations as u64,
            l.relations as u64,
            l.candidate_meets as u64,
            l.subject_memberships as u64,
            l.declaration_memberships as u64,
            l.candidate_no_common as u64,
            l.closed_use_no_common as u64,
            l.mismatch_facts as u64,
            l.mismatch_observations as u64,
            l.protocol_meets as u64,
            l.candidate_memberships as u64,
            l.prospective_ordinary as u64,
            l.prospective_traversal as u64,
            l.open_outcomes as u64,
            l.satisfaction_work as u64,
            l.field_disposition_work as u64,
            l.reconstruction_work as u64,
            l.canonical_bytes as u64,
            l.aggregate as u64,
        ]
    }
    pub(super) fn neutral_attach(&mut self, observation: &AuthorityObservationV1) {
        self.neutral_window = Window::open(
            observation,
            4,
            401,
            &self.neutral_values(),
            &self.neutral_limits(),
        );
    }
    pub(super) fn neutral_observe(
        &mut self,
        before: &[u64; 21],
        amount: usize,
        result: &Result<(), I2bCandidateMeetError>,
    ) {
        let failure = match result {
            Ok(()) => None,
            Err(I2bCandidateMeetError::ResourceLimitExceeded { resource, limit }) => {
                Some(NativeFailure {
                    code: 1,
                    resource: resource_id(resource),
                    limit: *limit as u64,
                    amount: amount as u64,
                })
            }
            Err(I2bCandidateMeetError::ResourceCounterOverflow(resource)) => Some(NativeFailure {
                code: 2,
                resource: resource_id(resource),
                limit: 0,
                amount: amount as u64,
            }),
            Err(_) => {
                self.neutral_window.invalidate(Invalid::Shape);
                None
            }
        };
        if failure.is_some_and(|f| f.resource == 0) {
            self.neutral_window.invalidate(Invalid::Shape);
        }
        self.neutral_window
            .observe(3, before, &self.neutral_values(), failure, None);
    }
    pub(super) fn take_neutral_cause(&mut self) -> Option<Cause> {
        self.neutral_window.take_cause()
    }
    pub(super) fn neutral_return<T>(
        &mut self,
        session: Option<&mut I1Session>,
        result: &Result<T, I2bCandidateMeetError>,
        site: u64,
    ) {
        let Err(error) = result else { return };
        let cause = match error {
            I2bCandidateMeetError::ResourceLimitExceeded { .. }
            | I2bCandidateMeetError::ResourceCounterOverflow(_) => self.take_neutral_cause(),
            I2bCandidateMeetError::Identity(_) => session.and_then(I1Session::take_neutral_cause),
            _ => None,
        };
        if let Some(cause) = cause {
            Window::returned(cause, site);
        }
    }
}

fn resource_id(resource: &str) -> u64 {
    // Labels classify this exact typed result; they never select a Cause.
    match resource {
        "use sites" => 1,
        "declaration producers" => 2,
        "closed declarations" => 3,
        "relations" => 4,
        "candidate meets" => 5,
        "subject memberships" => 6,
        "declaration memberships" => 7,
        "candidate no-common records" => 8,
        "closed-use no-common records" => 9,
        "mismatch facts" => 10,
        "mismatch observations" => 11,
        "protocol meets" => 12,
        "candidate memberships" => 13,
        "prospective ordinary records" => 14,
        "prospective traversal records" => 15,
        "open outcomes" => 16,
        "satisfaction work" => 17,
        "field/disposition work" => 18,
        "reconstruction work" => 19,
        "I2B-C canonical bytes" => 20,
        "aggregate I2B-C work" => 21,
        _ => 0,
    }
}

pub(super) fn error_info(error: &I2bCandidateMeetError)
-> Option<crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::ea_context::ErrorInfo>{
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::ea_context::ErrorInfo;
    let (code, resource, limit, presence) = match error {
        I2bCandidateMeetError::ResourceLimitExceeded { resource, limit } => {
            (1, resource_id(resource), *limit as u64, 1)
        }
        I2bCandidateMeetError::ResourceCounterOverflow(resource) => {
            (2, resource_id(resource), 0, 0)
        }
        I2bCandidateMeetError::Identity(error) => return Window::i1_error_info(error),
        _ => return None,
    };
    if resource == 0 {
        return None;
    }
    Some(ErrorInfo {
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

impl Drop for I2bCandidateMeetBudget<'_> {
    fn drop(&mut self) {
        self.neutral_window.close(&self.neutral_values());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::Owner;

    #[test]
    fn native_meet_category_aggregate_and_overflow_use_exact_counter_owner() {
        for mode in 0..3 {
            let owner = Owner::new().unwrap();
            let handle = owner.handle();
            handle.begin(1, &[0; 16]);
            let observer = AuthorityObservationV1::new(|_, _| Ok(())).with_neutral(handle.clone());
            let mut limits = I2bCandidateMeetLimits::default();
            if mode == 0 {
                limits.use_sites = 0;
            }
            if mode == 1 {
                limits.aggregate = 0;
            }
            let mut budget = I2bCandidateMeetBudget::new(limits);
            if mode == 2 {
                budget.counters.use_sites = usize::MAX;
            }
            budget.neutral_attach(&observer);
            assert!(budget.count("use sites", 1).is_err());
            assert_eq!(
                budget.counters.use_sites,
                if mode == 2 { usize::MAX } else { 1 }
            );
            assert_eq!(budget.counters.aggregate, usize::from(mode == 1));
            handle.handled(budget.take_neutral_cause().unwrap(), 0);
            drop(budget);
            let report = owner.report();
            assert_eq!(report.invalid, 0);
            let row = report.window(0).unwrap();
            assert_eq!((row[6], row[7]), (21, 21));
            assert_eq!(row[11], if mode == 1 { 21 } else { 1 });
            assert_eq!(row[5], 2);
        }
    }
}

/// Forward only this exact nested owner at its actual Identity Err.
/// An absent token leaves any already-linked child cause untouched.
pub(super) fn nested_i1_return<T>(
    session: &mut I1Session,
    result: &Result<T, I2bCandidateMeetError>,
    site: u64,
) {
    if !matches!(result, Err(I2bCandidateMeetError::Identity(_))) {
        return;
    }
    if let Some(cause) = session.take_neutral_cause() {
        Window::returned(cause, site);
    }
}
