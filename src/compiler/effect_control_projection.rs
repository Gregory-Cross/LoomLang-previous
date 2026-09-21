//! Shared conservative projection of the typed EA-3D equations.
//! These expressions deliberately do not encode callback selection or outcome
//! correlation. The paired equation must be retained by every caller.
use super::*;

/// One binding is established on entry, then reused by every callback in this
/// recurrence. Re-entry establishes a new binding; this is not a static cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BindingScope {
    PerDynamicTraversalEntry,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct VectorRule {
    pub allocation_attempts: u8,
    pub allocation_failure_cases: u8,
    pub status_partial_contributions: u8,
    pub exhausted_publication: ResourceObservation,
    pub recoverable_rollback: ResourceObservation,
    pub recoverable_publication: Option<ResourceObservation>,
    pub nonreturn_rollback: Option<ResourceObservation>,
    pub nonreturn_publication: Option<ResourceObservation>,
}
pub(crate) const VECTOR: VectorRule = VectorRule {
    allocation_attempts: 1,
    allocation_failure_cases: 1,
    status_partial_contributions: 1,
    exhausted_publication: ResourceObservation::ResultPublication,
    recoverable_rollback: ResourceObservation::InitializedPrefixRollback,
    recoverable_publication: None,
    nonreturn_rollback: None,
    nonreturn_publication: None,
};
pub(crate) const OPTION_SOME_INVOCATIONS: u8 = 1;

pub(crate) fn join<'a>(
    values: impl Iterator<Item = &'a OperationalSummary> + Clone,
) -> OperationalSummary {
    let n = values.clone().count();
    if n == 0 {
        return maximal_unknown_summary();
    }
    if n == 1 {
        return values.clone().next().unwrap().clone();
    }
    OperationalSummary {
        effects: SemanticEffectExpr::Choice(values.clone().map(|s| s.effects.clone()).collect()),
        failure: FailureAndTotalitySummary {
            totality: values.clone().fold(Totality::ProvenTotal, |t, s| {
                conservative_totality(t, s.failure.totality)
            }),
            ordered_failures: OrderedFailureExpr::Choice(
                values
                    .clone()
                    .map(|s| s.failure.ordered_failures.clone())
                    .collect(),
            ),
        },
        resources: ResourceObservationExpr::Choice(values.map(|s| s.resources.clone()).collect()),
    }
}

pub(crate) fn project(kind: ResolvedControlKind, value: &OperationalSummary) -> OperationalSummary {
    match kind {
        ResolvedControlKind::OptionMap => OperationalSummary {
            effects: SemanticEffectExpr::Choice(
                [SemanticEffectExpr::Empty, value.effects.clone()].into(),
            ),
            failure: FailureAndTotalitySummary {
                totality: conservative_totality(Totality::ProvenTotal, value.failure.totality),
                ordered_failures: OrderedFailureExpr::Choice(
                    [
                        OrderedFailureExpr::Empty,
                        value.failure.ordered_failures.clone(),
                    ]
                    .into(),
                ),
            },
            resources: ResourceObservationExpr::Choice(
                [ResourceObservationExpr::Empty, value.resources.clone()].into(),
            ),
        },
        ResolvedControlKind::VectorMap => OperationalSummary {
            effects: SemanticEffectExpr::Repeat(Box::new(value.effects.clone())),
            failure: FailureAndTotalitySummary {
                totality: conservative_totality(Totality::StatusPartial, value.failure.totality),
                ordered_failures: OrderedFailureExpr::Choice(
                    [
                        OrderedFailureExpr::Case(RecoverableFailureIdentity::AllocationFailure),
                        OrderedFailureExpr::Repeat(Box::new(
                            value.failure.ordered_failures.clone(),
                        )),
                    ]
                    .into(),
                ),
            },
            resources: ResourceObservationExpr::Seq(
                [
                    ResourceObservationExpr::Observe(
                        ResourceObservation::VectorDestinationAllocationAttempt,
                    ),
                    ResourceObservationExpr::Choice(
                        [
                            ResourceObservationExpr::Observe(
                                ResourceObservation::AllocationFailure,
                            ),
                            ResourceObservationExpr::Seq(
                                [
                                    ResourceObservationExpr::Repeat(Box::new(
                                        value.resources.clone(),
                                    )),
                                    ResourceObservationExpr::Choice(
                                        [
                                            ResourceObservationExpr::Observe(
                                                ResourceObservation::ResultPublication,
                                            ),
                                            ResourceObservationExpr::Observe(
                                                ResourceObservation::InitializedPrefixRollback,
                                            ),
                                            ResourceObservationExpr::Empty,
                                        ]
                                        .into(),
                                    ),
                                ]
                                .into(),
                            ),
                        ]
                        .into(),
                    ),
                ]
                .into(),
            ),
        },
        ResolvedControlKind::Iterate => iterate_owned(value.clone()),
    }
}

pub(crate) fn iterate_owned(value: OperationalSummary) -> OperationalSummary {
    OperationalSummary {
        effects: SemanticEffectExpr::Repeat(Box::new(value.effects)),
        failure: FailureAndTotalitySummary {
            totality: if value.failure.totality == Totality::Unknown {
                Totality::Unknown
            } else {
                Totality::GeneralRecursive
            },
            ordered_failures: OrderedFailureExpr::Repeat(Box::new(value.failure.ordered_failures)),
        },
        resources: ResourceObservationExpr::Repeat(Box::new(value.resources)),
    }
}
