//! D's generic native debit and its additional record wrapper transition.
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::{
    Cause, Invalid, LocalEvent, NativeFailure, Window,
};

impl I2bDTopologyBudget {
    pub(super) fn neutral_values(&self) -> [u64; 35] {
        let c = self.counters;
        let mut values = [0; 35];
        values[..11].copy_from_slice(&[
            c.records as u64,
            c.path_components as u64,
            c.graph_edges as u64,
            c.scc_vertices as u64,
            c.scc_edges as u64,
            c.canonical_bytes as u64,
            c.aggregate_work as u64,
            c.reconstruction_work as u64,
            c.v4_comparison_work as u64,
            c.total_records_minted as u64,
            c.peak_live_authority_records as u64,
        ]);
        for (dest, value) in values[11..].iter_mut().zip(c.family_work.0) {
            *dest = value as u64;
        }
        values
    }
    fn neutral_limits(&self) -> [u64; 34] {
        let l = self.limits;
        let mut limits = [0; 34];
        limits[..10].copy_from_slice(&[
            l.records as u64,
            l.path_components as u64,
            l.graph_edges as u64,
            l.scc_vertices as u64,
            l.scc_edges as u64,
            l.canonical_bytes as u64,
            l.aggregate_work as u64,
            l.reconstruction_work as u64,
            l.v4_comparison_work as u64,
            l.peak_live_authority_records as u64,
        ]);
        for (dest, value) in limits[10..].iter_mut().zip(l.family_work.0) {
            *dest = value as u64;
        }
        limits
    }
    pub(super) fn neutral_attach(&mut self, observation: &AuthorityObservationV1) {
        self.neutral_window = Window::open(
            observation,
            5,
            501,
            &self.neutral_values(),
            &self.neutral_limits(),
        );
    }
    pub(super) fn neutral_observe(
        &mut self,
        operation: u64,
        before: &[u64; 35],
        amount: usize,
        result: &Result<(), I2bDTopologyError>,
        parent: Option<LocalEvent>,
    ) {
        let failure = match result {
            Ok(()) => None,
            Err(I2bDTopologyError::ResourceLimitExceeded { resource, limit }) => {
                Some(NativeFailure {
                    code: 1,
                    resource: resource_id(resource),
                    limit: *limit as u64,
                    amount: amount as u64,
                })
            }
            Err(I2bDTopologyError::ResourceCounterOverflow(resource)) => Some(NativeFailure {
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
            .observe(operation, before, &self.neutral_values(), failure, parent);
    }
    pub(super) fn take_neutral_cause(&mut self) -> Option<Cause> {
        self.neutral_window.take_cause()
    }
    pub(super) fn neutral_return<T>(
        &mut self,
        session: Option<&mut I1Session>,
        result: &Result<T, I2bDTopologyError>,
        site: u64,
    ) {
        let Err(error) = result else { return };
        let cause = match error {
            I2bDTopologyError::ResourceLimitExceeded { .. }
            | I2bDTopologyError::ResourceCounterOverflow(_) => self.take_neutral_cause(),
            I2bDTopologyError::Identity(_) => session.and_then(I1Session::take_neutral_cause),
            _ => None,
        };
        if let Some(cause) = cause {
            Window::returned(cause, site);
        }
    }
}

fn resource_id(resource: &str) -> u64 {
    // Labels classify this exact typed result; they never select a Cause.
    let scalar = match resource {
        "I2B-D records" => 1,
        "I2B-D path components" => 2,
        "I2B-D graph edges" => 3,
        "I2B-D SCC vertices" => 4,
        "I2B-D SCC edges" => 5,
        "I2B-D canonical bytes" => 6,
        "I2B-D aggregate work" => 7,
        "I2B-D reconstruction work" => 8,
        "I2B-D V4 comparison work" => 9,
        "I2B-D peak live authority records" => 11,
        _ => 0,
    };
    if scalar != 0 {
        return scalar;
    }
    I2B_D_RESOURCE_FAMILIES
        .iter()
        .position(|family| family.label() == resource)
        .map_or(0, |index| index as u64 + 12)
}

pub(super) fn error_info(error: &I2bDTopologyError)
-> Option<crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::ea_context::ErrorInfo>{
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::ea_context::ErrorInfo;
    let (code, resource, limit, presence) = match error {
        I2bDTopologyError::ResourceLimitExceeded { resource, limit } => {
            (1, resource_id(resource), *limit as u64, 1)
        }
        I2bDTopologyError::ResourceCounterOverflow(resource) => (2, resource_id(resource), 0, 0),
        I2bDTopologyError::Identity(error) => return Window::i1_error_info(error),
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

impl Clone for I2bDTopologyBudget {
    fn clone(&self) -> Self {
        Self {
            limits: self.limits,
            counters: self.counters,
            neutral_window: self
                .neutral_window
                .fork(&self.neutral_values(), &self.neutral_limits()),
        }
    }
}

impl Drop for I2bDTopologyBudget {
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
    fn native_d_record_generic_denial_precedes_minted_peak_wrapper() {
        let owner = Owner::new().unwrap();
        let observer = observer(&owner);
        let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits {
            records: 0,
            ..I2bDTopologyLimits::default()
        });
        budget.neutral_attach(&observer);
        assert!(matches!(
            budget.records(1),
            Err(I2bDTopologyError::ResourceLimitExceeded {
                resource: "I2B-D records",
                limit: 0
            })
        ));
        assert_eq!(
            (
                budget.counters.records,
                budget.counters.aggregate_work,
                budget.counters.total_records_minted,
                budget.counters.peak_live_authority_records
            ),
            (1, 0, 0, 0)
        );
        owner
            .handle()
            .handled(budget.take_neutral_cause().unwrap(), 0);
        drop(budget);
        let report = owner.report();
        assert_eq!(report.invalid, 0);
        let row = report.window(0).unwrap();
        assert_eq!((row[6], row[7]), (35, 34));
        assert_eq!((row[211], row[212]), (0, 1));
    }

    #[test]
    fn native_d_peak_denial_links_disjoint_wrapper_without_second_debit() {
        let owner = Owner::new().unwrap();
        let observer = observer(&owner);
        let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits {
            peak_live_authority_records: 0,
            ..I2bDTopologyLimits::default()
        });
        budget.neutral_attach(&observer);
        assert!(matches!(
            budget.records(1),
            Err(I2bDTopologyError::ResourceLimitExceeded {
                resource: "I2B-D peak live authority records",
                limit: 0
            })
        ));
        assert_eq!(
            (
                budget.counters.records,
                budget.counters.aggregate_work,
                budget.counters.total_records_minted,
                budget.counters.peak_live_authority_records
            ),
            (1, 1, 1, 1)
        );
        owner
            .handle()
            .handled(budget.take_neutral_cause().unwrap(), 0);
        drop(budget);
        let report = owner.report();
        assert_eq!(report.invalid, 0);
        let row = report.window(0).unwrap();
        assert_eq!((row[211], row[212]), (1, 1));
        assert!(row[210] > 0 && row[210] < row[208]);
        assert_eq!(row[121], 1); // wrapper before already includes generic record
        assert_eq!(row[121 + 9], 0);
        assert_eq!(row[156 + 9], 1);
        assert_eq!(row[11], 11);
    }

    #[test]
    fn native_d_families_and_reconstruction_have_independent_partial_updates() {
        for mode in 0..3 {
            let owner = Owner::new().unwrap();
            let observer = observer(&owner);
            let mut limits = I2bDTopologyLimits::default();
            let family = I2bDResourceFamilyV1::ArgumentRelations;
            if mode == 0 {
                limits.family_work.set(family, 0);
            }
            if mode == 1 {
                limits.reconstruction_work = 0;
            }
            if mode == 2 {
                limits.v4_comparison_work = 0;
            }
            let mut budget = I2bDTopologyBudget::new(limits);
            budget.neutral_attach(&observer);
            let result = match mode {
                0 => budget.family(family, 1),
                1 => budget.reconstruction(1),
                _ => budget.v4_comparison(1),
            };
            assert!(result.is_err());
            assert_eq!(budget.counters.aggregate_work, 0);
            let actual = match mode {
                0 => budget.counters.family_work.get(family),
                1 => budget.counters.reconstruction_work,
                _ => budget.counters.v4_comparison_work,
            };
            assert_eq!(actual, 1);
            owner
                .handle()
                .handled(budget.take_neutral_cause().unwrap(), 0);
            drop(budget);
            assert_eq!(owner.report().invalid, 0);
        }
    }

    #[test]
    fn native_d_clone_opens_fresh_epoch_from_copied_current_state() {
        let owner = Owner::new().unwrap();
        let observer = observer(&owner);
        let mut parent = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
        parent.neutral_attach(&observer);
        parent.records(1).unwrap();
        let mut child = parent.clone();
        assert_eq!(parent.counters, child.counters);
        child
            .family(I2bDResourceFamilyV1::ArgumentRelations, 1)
            .unwrap();
        assert_eq!(parent.counters.aggregate_work, 1);
        assert_eq!(child.counters.aggregate_work, 2);
        drop(child);
        drop(parent);
        let report = owner.report();
        assert_eq!(report.invalid, 0);
        let first = report.window(0).unwrap();
        let second = report.window(1).unwrap();
        assert_eq!((first[5], second[5]), (2, 2));
        assert_eq!(second[1], first[0]);
        assert_eq!(second[16], 1);
        assert_eq!(second[51 + 6], 2);
    }
}
