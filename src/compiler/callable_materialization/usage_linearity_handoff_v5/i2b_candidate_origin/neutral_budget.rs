//! Actual origin budget state, including the seventh set-length limit.
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::{
    Cause, Invalid, NativeFailure, Window,
};

impl I2bOriginBudget {
    pub(super) fn neutral_values(&self) -> [u64; 6] {
        let c = self.counters;
        [
            c.coordinates as u64,
            c.work as u64,
            c.memberships as u64,
            c.path_ordinals as u64,
            c.canonical_bytes as u64,
            c.aggregate as u64,
        ]
    }
    fn neutral_limits(&self) -> [u64; 7] {
        let l = self.limits;
        [
            l.coordinates as u64,
            l.work as u64,
            l.memberships as u64,
            l.path_ordinals as u64,
            l.canonical_bytes as u64,
            l.aggregate as u64,
            l.origins_per_candidate as u64,
        ]
    }
    pub(super) fn neutral_attach(&mut self, observation: &AuthorityObservationV1) {
        self.neutral_window = Window::open(
            observation,
            2,
            201,
            &self.neutral_values(),
            &self.neutral_limits(),
        );
    }
    pub(super) fn neutral_observe(
        &mut self,
        before: &[u64; 6],
        amount: usize,
        result: &Result<(), I2bOriginError>,
    ) {
        let failure = match result {
            Ok(()) => None,
            Err(I2bOriginError::ResourceLimitExceeded { resource, limit }) => Some(NativeFailure {
                code: 1,
                resource: resource_id(resource),
                limit: *limit as u64,
                amount: amount as u64,
            }),
            Err(I2bOriginError::ResourceCounterOverflow(resource)) => Some(NativeFailure {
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
    pub(super) fn neutral_origins_failure(
        &mut self,
        site: u64,
        amount: usize,
        error: &I2bOriginError,
    ) {
        let actual = self.neutral_values();
        let failure = match error {
            I2bOriginError::ResourceLimitExceeded {
                resource: "origins per candidate",
                limit,
            } => Some(NativeFailure {
                code: 1,
                resource: 7,
                limit: *limit as u64,
                amount: amount as u64,
            }),
            _ => {
                self.neutral_window.invalidate(Invalid::Shape);
                None
            }
        };
        // This limit reads the actual set length; it mutates no readiness field.
        self.neutral_window
            .observe(site, &actual, &actual, failure, None);
    }
    pub(super) fn take_neutral_cause(&mut self) -> Option<Cause> {
        self.neutral_window.take_cause()
    }
    pub(super) fn neutral_return<T>(
        &mut self,
        session: Option<&mut I1Session>,
        result: &Result<T, I2bOriginError>,
        site: u64,
    ) {
        let Err(error) = result else { return };
        // Every budget Err in these selected bodies leaves through `?`; none
        // is handled then replaced by another native operation's error.
        let cause = match error {
            I2bOriginError::ResourceLimitExceeded { .. }
            | I2bOriginError::ResourceCounterOverflow(_) => self.take_neutral_cause(),
            I2bOriginError::Identity(_) => session.and_then(I1Session::take_neutral_cause),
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
        "origin-flow coordinates" => 1,
        "origin-flow work" => 2,
        "origin memberships" => 3,
        "origin structural-path ordinals" => 4,
        "origin canonical bytes" => 5,
        "aggregate origin-replay work" => 6,
        "origins per candidate" => 7,
        _ => 0,
    }
}

pub(super) fn error_info(error: &I2bOriginError)
-> Option<crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::ea_context::ErrorInfo>{
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::ea_context::ErrorInfo;
    let (code, resource, limit, presence) = match error {
        I2bOriginError::ResourceLimitExceeded { resource, limit } => {
            (1, resource_id(resource), *limit as u64, 1)
        }
        I2bOriginError::ResourceCounterOverflow(resource) => (2, resource_id(resource), 0, 0),
        I2bOriginError::Identity(error) => return Window::i1_error_info(error),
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

impl Drop for I2bOriginBudget {
    fn drop(&mut self) {
        self.neutral_window.close(&self.neutral_values());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::Owner;

    fn observer(owner: &Owner) -> AuthorityObservationV1 {
        let handle = owner.handle();
        handle.begin(1, &[0; 16]);
        AuthorityObservationV1::new(|_, _| Ok(())).with_neutral(handle)
    }

    #[test]
    fn native_origin_category_aggregate_and_overflow_preserve_partial_state() {
        for mode in 0..3 {
            let owner = Owner::new().unwrap();
            let observer = observer(&owner);
            let mut limits = I2bOriginLimits::default();
            if mode == 0 {
                limits.coordinates = 0;
            }
            if mode == 1 {
                limits.aggregate = 0;
            }
            let mut budget = I2bOriginBudget::new(limits);
            if mode == 2 {
                budget.counters.coordinates = usize::MAX;
            }
            budget.neutral_attach(&observer);
            let result = budget.coordinate();
            assert!(result.is_err());
            assert_eq!(
                budget.counters.coordinates,
                if mode == 2 { usize::MAX } else { 1 }
            );
            assert_eq!(budget.counters.aggregate, usize::from(mode == 1));
            let cause = budget.take_neutral_cause().unwrap();
            assert!(budget.take_neutral_cause().is_none());
            owner.handle().handled(cause, 0);
            drop(budget);
            let report = owner.report();
            assert_eq!(report.invalid, 0);
            let row = report.window(0).unwrap();
            assert_eq!(row[5], 2);
            assert_eq!(row[11], if mode == 1 { 6 } else { 1 });
        }
    }

    #[test]
    fn native_origin_set_limit_uses_actual_length_and_no_readiness_debit() {
        let owner = Owner::new().unwrap();
        let observer = observer(&owner);
        let mut budget = I2bOriginBudget::new(I2bOriginLimits::default());
        budget.neutral_attach(&observer);
        let before = budget.neutral_values();
        let actual = budget.limits.origins_per_candidate + 1;
        let error = I2bOriginError::ResourceLimitExceeded {
            resource: "origins per candidate",
            limit: budget.limits.origins_per_candidate,
        };
        budget.neutral_origins_failure(202, actual, &error);
        assert_eq!(budget.neutral_values(), before);
        owner
            .handle()
            .handled(budget.take_neutral_cause().unwrap(), 0);
        drop(budget);
        let report = owner.report();
        assert_eq!(report.invalid, 0);
        let row = report.window(0).unwrap();
        assert_eq!(row[6], 6);
        assert_eq!(row[7], 7);
        assert_eq!(row[11], 7);
        assert_eq!(row[12], actual as u64);
    }
}

/// Forward only this exact nested owner at its actual Identity Err.
/// An absent token leaves any already-linked child cause untouched.
pub(super) fn nested_i1_return<T>(
    session: &mut I1Session,
    result: &Result<T, I2bOriginError>,
    site: u64,
) {
    if !matches!(result, Err(I2bOriginError::Identity(_))) {
        return;
    }
    if let Some(cause) = session.take_neutral_cause() {
        Window::returned(cause, site);
    }
}
