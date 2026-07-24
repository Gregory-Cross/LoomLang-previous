//! Observable resource-failure policy and traversal execution contracts.
//!
//! These policies are semantic compiler inputs. They never become Loom runtime
//! values, but they participate in specialization, optimization certificates,
//! planning-cache identity, and benchmark baselines.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceFailureObservability {
    OrderedObservable,
    ObservableWithoutOrdering,
    OutsideContextualEquivalence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct ResourceFailureSemantics {
    pub allocation_failure: ResourceFailureObservability,
    pub recursion_limit: ResourceFailureObservability,
    pub stack_limit: ResourceFailureObservability,
}

impl ResourceFailureSemantics {
    pub const EXACT: Self = Self {
        allocation_failure: ResourceFailureObservability::OrderedObservable,
        recursion_limit: ResourceFailureObservability::OrderedObservable,
        stack_limit: ResourceFailureObservability::OrderedObservable,
    };
}

impl Default for ResourceFailureSemantics {
    fn default() -> Self {
        Self::EXACT
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TraversalOrder {
    LeftToRight,
    RightToLeft,
    Unspecified,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TraversalEagerness {
    Eager,
    Lazy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ResultPublication {
    AfterCompleteSuccess,
    IncrementallyVisible,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PartialInitializationPolicy {
    NoPartialState,
    TrackedInitializedPrefix,
    Untracked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TraversalFailureCleanup {
    NoInitializedState,
    DestroyInitializedPrefix,
    Unspecified,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct TraversalExecutionContract {
    pub order: TraversalOrder,
    pub eagerness: TraversalEagerness,
    pub result_publication: ResultPublication,
    pub partial_initialization: PartialInitializationPolicy,
    pub failure_cleanup: TraversalFailureCleanup,
}

impl TraversalExecutionContract {
    pub const STRICT_EAGER: Self = Self {
        order: TraversalOrder::LeftToRight,
        eagerness: TraversalEagerness::Eager,
        result_publication: ResultPublication::AfterCompleteSuccess,
        partial_initialization: PartialInitializationPolicy::TrackedInitializedPrefix,
        failure_cleanup: TraversalFailureCleanup::DestroyInitializedPrefix,
    };

    pub const ALLOCATION_NEUTRAL_OPTION: Self = Self {
        order: TraversalOrder::LeftToRight,
        eagerness: TraversalEagerness::Eager,
        result_publication: ResultPublication::AfterCompleteSuccess,
        partial_initialization: PartialInitializationPolicy::NoPartialState,
        failure_cleanup: TraversalFailureCleanup::NoInitializedState,
    };

    pub const ALLOCATION_NEUTRAL_IN_PLACE: Self = Self {
        order: TraversalOrder::LeftToRight,
        eagerness: TraversalEagerness::Eager,
        result_publication: ResultPublication::AfterCompleteSuccess,
        partial_initialization: PartialInitializationPolicy::NoPartialState,
        failure_cleanup: TraversalFailureCleanup::NoInitializedState,
    };
}

impl Default for TraversalExecutionContract {
    fn default() -> Self {
        Self::STRICT_EAGER
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize)]
pub struct OperationalSemanticPolicy {
    pub resource_failures: ResourceFailureSemantics,
    pub traversal: TraversalExecutionContract,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TraversalContractError {
    #[error("tracked partial initialization requires initialized-prefix cleanup")]
    MissingInitializedPrefixCleanup,
    #[error("a traversal with no partial state cannot destroy an initialized prefix")]
    SpuriousInitializedPrefixCleanup,
    #[error("untracked partial initialization is incompatible with hidden result publication")]
    UntrackedHiddenPartialState,
}

/// Implements `impl:OPT-RESOURCE-FAILURE-SEMANTICS`.
/// Implements `impl:OPT-RESOURCE-FAILURE-SEMANTICS-VALIDATOR`.
/// Requirement: `OPT-RESOURCE-FAILURE-SEMANTICS-001`.
pub fn validate_resource_failure_semantics(_semantics: ResourceFailureSemantics) {
    // Every combination is explicit and therefore well formed. Transformation
    // validators decide which combinations authorize a particular change.
}

/// Implements `impl:OPT-TRAVERSAL-CONTRACT`.
/// Implements `impl:OPT-TRAVERSAL-CONTRACT-VALIDATOR`.
/// Requirement: `OPT-TRAVERSAL-CONTRACT-001`.
pub fn validate_traversal_contract(
    contract: TraversalExecutionContract,
) -> Result<(), TraversalContractError> {
    match (contract.partial_initialization, contract.failure_cleanup) {
        (
            PartialInitializationPolicy::TrackedInitializedPrefix,
            TraversalFailureCleanup::DestroyInitializedPrefix,
        )
        | (
            PartialInitializationPolicy::NoPartialState,
            TraversalFailureCleanup::NoInitializedState,
        ) => {}
        (
            PartialInitializationPolicy::TrackedInitializedPrefix,
            TraversalFailureCleanup::NoInitializedState | TraversalFailureCleanup::Unspecified,
        ) => return Err(TraversalContractError::MissingInitializedPrefixCleanup),
        (
            PartialInitializationPolicy::NoPartialState,
            TraversalFailureCleanup::DestroyInitializedPrefix,
        ) => return Err(TraversalContractError::SpuriousInitializedPrefixCleanup),
        (PartialInitializationPolicy::NoPartialState, TraversalFailureCleanup::Unspecified) => {}
        (PartialInitializationPolicy::Untracked, _) => {
            if contract.result_publication == ResultPublication::AfterCompleteSuccess {
                return Err(TraversalContractError::UntrackedHiddenPartialState);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_resource_failure_semantics_are_the_default() {
        assert_eq!(
            ResourceFailureSemantics::default(),
            ResourceFailureSemantics::EXACT
        );
        assert_eq!(
            ResourceFailureSemantics::EXACT.allocation_failure,
            ResourceFailureObservability::OrderedObservable
        );
    }

    #[test]
    fn strict_eager_traversal_requires_initialized_prefix_cleanup() {
        assert!(validate_traversal_contract(TraversalExecutionContract::STRICT_EAGER).is_ok());
        let invalid = TraversalExecutionContract {
            failure_cleanup: TraversalFailureCleanup::NoInitializedState,
            ..TraversalExecutionContract::STRICT_EAGER
        };
        assert_eq!(
            validate_traversal_contract(invalid),
            Err(TraversalContractError::MissingInitializedPrefixCleanup)
        );
    }

    #[test]
    fn allocation_neutral_option_contract_has_no_partial_state() {
        assert!(
            validate_traversal_contract(TraversalExecutionContract::ALLOCATION_NEUTRAL_OPTION)
                .is_ok()
        );
    }
}
