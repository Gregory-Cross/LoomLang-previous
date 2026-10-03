//! Actual subject budget state. Owning wrappers capture scalar/aggregate helpers once.
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::{
    Cause, Invalid, NativeFailure, Window,
};

impl I2bSubjectBudget {
    pub(super) fn neutral_values(&self) -> [u64; 6] {
        let c = self.counters;
        [
            c.requirements as u64,
            c.origin_bindings as u64,
            c.projections as u64,
            c.cross_field_work as u64,
            c.canonical_bytes as u64,
            c.aggregate as u64,
        ]
    }
    fn neutral_limits(&self) -> [u64; 6] {
        let l = self.limits;
        [
            l.requirements as u64,
            l.origin_bindings as u64,
            l.projections as u64,
            l.cross_field_work as u64,
            l.canonical_bytes as u64,
            l.aggregate as u64,
        ]
    }
    pub(super) fn neutral_attach(&mut self, observation: &AuthorityObservationV1) {
        self.neutral_window = Window::open(
            observation,
            3,
            301,
            &self.neutral_values(),
            &self.neutral_limits(),
        );
    }
    pub(super) fn neutral_observe(
        &mut self,
        before: &[u64; 6],
        amount: usize,
        result: &Result<(), I2bSubjectError>,
    ) {
        let failure = match result {
            Ok(()) => None,
            Err(I2bSubjectError::ResourceLimitExceeded { resource, limit }) => {
                Some(NativeFailure {
                    code: 1,
                    resource: resource_id(resource),
                    limit: *limit as u64,
                    amount: amount as u64,
                })
            }
            Err(I2bSubjectError::ResourceCounterOverflow(resource)) => Some(NativeFailure {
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
        result: &Result<T, I2bSubjectError>,
        site: u64,
    ) {
        let Err(error) = result else { return };
        let cause = match error {
            I2bSubjectError::ResourceLimitExceeded { .. }
            | I2bSubjectError::ResourceCounterOverflow(_) => self.take_neutral_cause(),
            I2bSubjectError::Identity(_) => session.and_then(I1Session::take_neutral_cause),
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
        "subject requirements" => 1,
        "origin requirement bindings" => 2,
        "traversal protocol projections" => 3,
        "cross-field validation work" => 4,
        "subject canonical bytes" => 5,
        "aggregate subject-requirement work" => 6,
        _ => 0,
    }
}

pub(super) fn error_info(error: &I2bSubjectError)
-> Option<crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::ea_context::ErrorInfo>{
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::ea_context::ErrorInfo;
    let (code, resource, limit, presence) = match error {
        I2bSubjectError::ResourceLimitExceeded { resource, limit } => {
            (1, resource_id(resource), *limit as u64, 1)
        }
        I2bSubjectError::ResourceCounterOverflow(resource) => (2, resource_id(resource), 0, 0),
        I2bSubjectError::Identity(error) => return Window::i1_error_info(error),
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

impl Drop for I2bSubjectBudget {
    fn drop(&mut self) {
        self.neutral_window.close(&self.neutral_values());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::Owner;

    #[test]
    fn native_subject_independent_epochs_keep_category_and_aggregate_refusals() {
        let owner = Owner::new().unwrap();
        let handle = owner.handle();
        handle.begin(1, &[0; 16]);
        let observer = AuthorityObservationV1::new(|_, _| Ok(())).with_neutral(handle.clone());
        for category in [true, false] {
            let mut limits = I2bSubjectLimits::default();
            if category {
                limits.requirements = 0;
            } else {
                limits.aggregate = 0;
            }
            let mut budget = I2bSubjectBudget::new(limits);
            budget.neutral_attach(&observer);
            assert!(budget.requirement().is_err());
            assert_eq!(budget.counters.requirements, 1);
            assert_eq!(budget.counters.aggregate, usize::from(!category));
            handle.handled(budget.take_neutral_cause().unwrap(), 0);
        }
        let report = owner.report();
        assert_eq!(report.invalid, 0);
        assert_eq!(report.slab.as_ref().unwrap()[2], 2);
        for index in 0..2 {
            assert_eq!(report.window(index).unwrap()[5], 2);
        }
    }
}

/// Forward only this exact nested owner at its actual Identity Err.
/// An absent token leaves any already-linked child cause untouched.
pub(super) fn nested_i1_return<T>(
    session: &mut I1Session,
    result: &Result<T, I2bSubjectError>,
    site: u64,
) {
    if !matches!(result, Err(I2bSubjectError::Identity(_))) {
        return;
    }
    if let Some(cause) = session.take_neutral_cause() {
        Window::returned(cause, site);
    }
}
