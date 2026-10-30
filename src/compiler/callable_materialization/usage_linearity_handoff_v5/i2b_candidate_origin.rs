//! Private UL-CM-I2B-A origin-aware candidate replay.
//!
//! This module deliberately does not modify or feed production V4 candidate
//! recovery. It replays candidate flow from sealed MonoCat/CM predecessor
//! facts and retains the exact direct/construction origin set at each
//! structural traversal occurrence. Erasing the additional origin detail is
//! checked against published V4 candidate knowledge only after replay.

use super::*;
#[cfg(test)]
mod nd16_i1_nested_tests;
#[cfg(test)]
mod neutral_budget;

#[cfg(test)]
pub(super) fn neutral_error_info(
    error: &I2bOriginError,
) -> Option<neutral_diagnostic::ea_context::ErrorInfo> {
    neutral_budget::error_info(error)
}
#[cfg(test)]
use crate::compiler::callable_materialization::s4_probe;
use crate::pcg::primitive::PrimitiveId;
use std::collections::VecDeque;

#[cfg(test)]
mod owner_range_tests;

#[cfg(test)]
#[path = "i2b_candidate_origin_transport_lookup_tests.rs"]
mod transport_lookup_tests;

#[cfg(test)]
#[path = "i2b_candidate_origin_fms1_tests.rs"]
pub(super) mod fms1_tests;

#[cfg(test)]
#[path = "i2b_candidate_origin_ir_probe.rs"]
mod ir_probe;

/// Diagnostic lower bound on retained raw-A storage, independent of budget
/// event totals. This never measures finalization or claims a complete peak.
#[cfg(test)]
pub(super) fn ir1_raw_retained_measurements_for_test(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
) -> Result<Vec<serde_json::Value>, I2bOriginError> {
    let mut rows = Vec::new();
    for ordinary in [false, true] {
        for order in [TraversalOrder::Forward, TraversalOrder::Reverse] {
            let (result, peak) = ir_probe::measure(|| {
                if ordinary {
                    derive_native_ordinary_origin_replay_with_order(
                        module,
                        shadow,
                        I2bOriginLimits::default(),
                        order,
                    )
                    .map(|replay| replay.invocations.len())
                } else {
                    derive_native_origin_replay_with_order(
                        module,
                        shadow,
                        I2bOriginLimits::default(),
                        order,
                    )
                    .map(|replay| replay.invocations.len())
                }
            });
            let invocations = result?;
            rows.push(serde_json::json!({
                "mode": if ordinary { "ordinary" } else { "traversal" },
                "order": if order == TraversalOrder::Forward { "forward" } else { "reverse" },
                "invocations": invocations,
                "measurement": peak,
                "coverage": "sampled_retained_raw_lower_bound",
            }));
        }
    }
    Ok(rows)
}

/// Reconstruct the pre-C3 source/V4 weights independently of new catalogue
/// rows. Used only to form the old-weight input to the Python oracle.
#[cfg(test)]
pub(super) fn ir1_legacy_weights_for_test(
    module: &MonoCatModule,
) -> Result<Vec<serde_json::Value>, I2bOriginError> {
    use cranelift_entity::EntityRef;
    let topology = module
        .callable_topology
        .as_ref()
        .ok_or(I2bOriginError::MissingTopology)?;
    let mut helpers = vec![0usize; module.definitions.len()];
    let mut catalogue = helpers.clone();
    let mut lists = helpers.clone();
    let overflow = || I2bOriginError::ResourceCounterOverflow("IR legacy weights");
    for construction in topology.constructions().values() {
        let paths = topology
            .structural_occurrences()
            .at(construction.owner_definition, construction.value_node)
            .filter(|paths| !paths.is_empty())
            .ok_or(I2bOriginError::MissingConstructionOrigin)?;
        if construction.kind == CallableConstructionKind::CurrentClosure {
            continue;
        }
        let owner = construction.owner_definition.index();
        let helper = construction.helper_definition.index();
        let value = catalogue
            .get_mut(owner)
            .ok_or(I2bOriginError::MissingConstructionOrigin)?;
        *value = value.checked_add(paths.len()).ok_or_else(overflow)?;
        *lists
            .get_mut(owner)
            .ok_or(I2bOriginError::MissingConstructionOrigin)? = 1;
        let value = helpers
            .get_mut(helper)
            .ok_or(I2bOriginError::MissingConstructionOrigin)?;
        *value = value.checked_add(paths.len()).ok_or_else(overflow)?;
    }
    for construction in topology.constructions().values() {
        if construction.kind != CallableConstructionKind::CurrentClosure {
            continue;
        }
        let owner = construction.owner_definition.index();
        let inherited = *helpers
            .get(construction.helper_definition.index())
            .ok_or(I2bOriginError::MissingConstructionOrigin)?;
        let value = catalogue
            .get_mut(owner)
            .ok_or(I2bOriginError::MissingConstructionOrigin)?;
        *value = value.checked_add(inherited).ok_or_else(overflow)?;
        let value = lists
            .get_mut(owner)
            .ok_or(I2bOriginError::MissingConstructionOrigin)?;
        *value = (*value).max(inherited);
    }
    Ok(catalogue.into_iter().zip(lists).enumerate().map(|(key, (c, k))| {
        serde_json::json!({"key": key, "origin_catalogue": c, "max_origin_list": k})
    }).collect())
}

#[cfg(test)]
#[path = "i2b_candidate_origin_c3_tests.rs"]
mod c3_tests;

const MAX_ORIGIN_FLOW_COORDINATES: usize = 262_144;
const MAX_ORIGIN_FLOW_WORK: usize = 1_048_576;
const MAX_ORIGIN_MEMBERSHIPS: usize = 1_048_576;
const MAX_ORIGIN_PATH_ORDINALS: usize = 4_194_304;
const MAX_ORIGINS_PER_CANDIDATE: usize = 16_384;
const MAX_ORIGIN_CANONICAL_BYTES: usize = 67_108_864;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum I2bOriginError {
    MissingTopology,
    InvalidSourceTransport(&'static str),
    PredecessorReplayFailure,
    UnsupportedProjectionBody,
    MissingOccurrenceState,
    CandidateFlowShapeMismatch,
    CaptureEnvironmentShapeMismatch,
    CandidateFlowProtocolMismatch,
    OrdinaryCandidateFlowProtocolMismatch,
    OrdinaryProtocolReferenceMismatch,
    AmbiguousOrdinaryProtocolDeclaration,
    MissingConstructionOrigin,
    MissingRecursiveCurrentOrigin,
    MissingOrdinaryCallSite,
    UnexpectedOrdinaryCallEdge,
    DuplicateCandidateOrigin,
    EmptyClosedCandidateOriginSet,
    UnsupportedTraversalPrimitive,
    V4ProjectionMismatch,
    ReconstructionMismatch,
    CanonicalLengthOverflow,
    ResourceCounterOverflow(&'static str),
    ResourceLimitExceeded {
        resource: &'static str,
        limit: usize,
    },
    Identity(I1Error),
    /// C4 Slice 3: A's source scan refused a guard or its reconciliation.
    SourceScanMismatch {
        check: super::c4_source_scan::ScanCheck,
        field: super::c4_source_scan::ScanField,
    },
}

impl From<I1Error> for I2bOriginError {
    fn from(value: I1Error) -> Self {
        Self::Identity(value)
    }
}

impl From<super::c4_source_scan::ScanFailure> for I2bOriginError {
    fn from(failure: super::c4_source_scan::ScanFailure) -> Self {
        use super::c4_source_scan::ScanFailure;
        match failure {
            ScanFailure::Observed(error) => Self::Identity(error),
            ScanFailure::Limit { resource, limit } => {
                Self::ResourceLimitExceeded { resource, limit }
            }
            ScanFailure::Mismatch { check, field } => Self::SourceScanMismatch { check, field },
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct I2bOriginReadiness {
    pub(super) coordinates: usize,
    pub(super) work: usize,
    pub(super) memberships: usize,
    pub(super) path_ordinals: usize,
    pub(super) canonical_bytes: usize,
    pub(super) aggregate: usize,
}

#[derive(Clone, Copy, Debug)]
struct I2bOriginLimits {
    coordinates: usize,
    work: usize,
    memberships: usize,
    path_ordinals: usize,
    origins_per_candidate: usize,
    canonical_bytes: usize,
    aggregate: usize,
}

impl Default for I2bOriginLimits {
    fn default() -> Self {
        Self {
            coordinates: MAX_ORIGIN_FLOW_COORDINATES,
            work: MAX_ORIGIN_FLOW_WORK,
            memberships: MAX_ORIGIN_MEMBERSHIPS,
            path_ordinals: MAX_ORIGIN_PATH_ORDINALS,
            origins_per_candidate: MAX_ORIGINS_PER_CANDIDATE,
            canonical_bytes: MAX_ORIGIN_CANONICAL_BYTES,
            aggregate: MAX_AGGREGATE_WORK,
        }
    }
}

struct I2bOriginBudget {
    limits: I2bOriginLimits,
    counters: I2bOriginReadiness,
    #[cfg(test)]
    neutral_window: neutral_diagnostic::Window,
}

impl I2bOriginBudget {
    fn new(limits: I2bOriginLimits) -> Self {
        Self {
            limits,
            counters: I2bOriginReadiness::default(),
            #[cfg(test)]
            neutral_window: neutral_diagnostic::Window::default(),
        }
    }

    fn charge(
        value: &mut usize,
        amount: usize,
        resource: &'static str,
        limit: usize,
    ) -> Result<(), I2bOriginError> {
        *value = value
            .checked_add(amount)
            .ok_or(I2bOriginError::ResourceCounterOverflow(resource))?;
        if *value > limit {
            return Err(I2bOriginError::ResourceLimitExceeded { resource, limit });
        }
        Ok(())
    }

    fn coordinate(&mut self) -> Result<(), I2bOriginError> {
        #[cfg(test)]
        let before = self.neutral_values();
        let result = self.coordinate_native();
        #[cfg(test)]
        self.neutral_observe(&before, 1, &result);
        result
    }

    fn coordinate_native(&mut self) -> Result<(), I2bOriginError> {
        Self::charge(
            &mut self.counters.coordinates,
            1,
            "origin-flow coordinates",
            self.limits.coordinates,
        )?;
        self.aggregate(1)
    }

    fn work(&mut self) -> Result<(), I2bOriginError> {
        #[cfg(test)]
        let before = self.neutral_values();
        let result = self.work_native();
        #[cfg(test)]
        self.neutral_observe(&before, 1, &result);
        result
    }

    fn work_native(&mut self) -> Result<(), I2bOriginError> {
        Self::charge(
            &mut self.counters.work,
            1,
            "origin-flow work",
            self.limits.work,
        )?;
        self.aggregate(1)
    }

    fn memberships(&mut self, amount: usize) -> Result<(), I2bOriginError> {
        #[cfg(test)]
        let before = self.neutral_values();
        let result = self.memberships_native(amount);
        #[cfg(test)]
        self.neutral_observe(&before, amount, &result);
        result
    }

    fn memberships_native(&mut self, amount: usize) -> Result<(), I2bOriginError> {
        Self::charge(
            &mut self.counters.memberships,
            amount,
            "origin memberships",
            self.limits.memberships,
        )?;
        self.aggregate(amount)
    }

    fn path_ordinals(&mut self, amount: usize) -> Result<(), I2bOriginError> {
        #[cfg(test)]
        let before = self.neutral_values();
        let result = self.path_ordinals_native(amount);
        #[cfg(test)]
        self.neutral_observe(&before, amount, &result);
        result
    }

    fn path_ordinals_native(&mut self, amount: usize) -> Result<(), I2bOriginError> {
        Self::charge(
            &mut self.counters.path_ordinals,
            amount,
            "origin structural-path ordinals",
            self.limits.path_ordinals,
        )?;
        self.aggregate(amount)
    }

    fn canonical_bytes(&mut self, amount: usize) -> Result<(), I2bOriginError> {
        #[cfg(test)]
        let before = self.neutral_values();
        let result = self.canonical_bytes_native(amount);
        #[cfg(test)]
        self.neutral_observe(&before, amount, &result);
        result
    }

    fn canonical_bytes_native(&mut self, amount: usize) -> Result<(), I2bOriginError> {
        Self::charge(
            &mut self.counters.canonical_bytes,
            amount,
            "origin canonical bytes",
            self.limits.canonical_bytes,
        )?;
        self.aggregate(amount)
    }

    fn aggregate(&mut self, amount: usize) -> Result<(), I2bOriginError> {
        Self::charge(
            &mut self.counters.aggregate,
            amount,
            "aggregate origin-replay work",
            self.limits.aggregate,
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum CallableCandidateOriginV1 {
    DirectDefinition {
        definition: StableCallableOwnerDefinitionIdentityV5,
        identity: StableCallableCandidateOriginIdentityV1,
    },
    Construction {
        construction: StableCallableConstructionIdentityV5,
        produced_definition: StableCallableOwnerDefinitionIdentityV5,
        identity: StableCallableCandidateOriginIdentityV1,
    },
}

impl CallableCandidateOriginV1 {
    fn direct(
        definition: StableCallableOwnerDefinitionIdentityV5,
        session: &mut I1Session,
        budget: &mut I2bOriginBudget,
    ) -> Result<Self, I2bOriginError> {
        let mut payload = vec![1];
        write_bytes(&mut payload, definition.canonical_bytes())?;
        budget.canonical_bytes(
            StableCallableCandidateOriginIdentityV1::DOMAIN.len() + payload.len(),
        )?;
        let identity = StableCallableCandidateOriginIdentityV1::mint(session, payload)?;
        Ok(Self::DirectDefinition {
            definition,
            identity,
        })
    }

    fn construction(
        construction: StableCallableConstructionIdentityV5,
        produced_definition: StableCallableOwnerDefinitionIdentityV5,
        session: &mut I1Session,
        budget: &mut I2bOriginBudget,
    ) -> Result<Self, I2bOriginError> {
        let mut payload = vec![2];
        write_bytes(&mut payload, construction.canonical_bytes())?;
        write_bytes(&mut payload, produced_definition.canonical_bytes())?;
        budget.canonical_bytes(
            StableCallableCandidateOriginIdentityV1::DOMAIN.len() + payload.len(),
        )?;
        let identity = StableCallableCandidateOriginIdentityV1::mint(session, payload)?;
        Ok(Self::Construction {
            construction,
            produced_definition,
            identity,
        })
    }

    pub(super) fn identity(&self) -> &StableCallableCandidateOriginIdentityV1 {
        match self {
            Self::DirectDefinition { identity, .. } | Self::Construction { identity, .. } => {
                identity
            }
        }
    }
}

/// AR-1: why a callable leaf is Open. Only `CallableParameter` names a callback
/// parameter; the other seeds stay Open without that reason.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum OpenReasonV1 {
    /// A leaf of `owner`'s root input: a parameter, or (for a closure) a
    /// captured value, which keeps the input's parameter reason.
    CallableParameter {
        owner: DefId,
        leaf_path: Box<[u16]>,
    },
    TargetFallback,
    ProjectionResult,
    InexactCapture,
}

#[derive(Clone, Copy, Debug)]
enum OpenSeedV1 {
    Parameter(DefId),
    TargetFallback,
    ProjectionResult,
}

impl OpenSeedV1 {
    fn reason(self, leaf_path: &[u16]) -> OpenReasonV1 {
        match self {
            Self::Parameter(owner) => OpenReasonV1::CallableParameter {
                owner,
                leaf_path: leaf_path.into(),
            },
            Self::TargetFallback => OpenReasonV1::TargetFallback,
            Self::ProjectionResult => OpenReasonV1::ProjectionResult,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum OriginKnowledgeState {
    NoFlowYet,
    Closed(BTreeMap<DefId, BTreeSet<CallableCandidateOriginV1>>),
    Open(BTreeSet<OpenReasonV1>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum OriginFlowTree {
    NonCallable,
    Callable {
        protocol: CallableEntrySignatureId,
        knowledge: OriginKnowledgeState,
    },
    Product(Box<[OriginFlowTree]>),
    Sum(Box<[OriginFlowTree]>),
}

impl OriginFlowTree {
    /// A field index that does not fit a u16 path step is refused, so two
    /// distinct leaves never share one `CallableParameter` path.
    fn from_predecessor_shape(
        shape: &CandidateFlowTree,
        seed: OpenSeedV1,
    ) -> Result<Self, I2bOriginError> {
        fn walk(
            shape: &CandidateFlowTree,
            seed: OpenSeedV1,
            path: &mut Vec<u16>,
        ) -> Result<OriginFlowTree, I2bOriginError> {
            let fields = match shape {
                CandidateFlowTree::NonCallable => return Ok(OriginFlowTree::NonCallable),
                CandidateFlowTree::Callable { protocol, .. } => {
                    return Ok(OriginFlowTree::Callable {
                        protocol: *protocol,
                        // The predecessor's collapsed candidate set is intentionally
                        // not imported as provenance authority.
                        knowledge: OriginKnowledgeState::Open(BTreeSet::from([seed.reason(path)])),
                    });
                }
                CandidateFlowTree::Product(fields) | CandidateFlowTree::Sum(fields) => fields,
            };
            let mut walked = Vec::with_capacity(fields.len());
            for (index, field) in fields.iter().enumerate() {
                let step =
                    u16::try_from(index).map_err(|_| I2bOriginError::CanonicalLengthOverflow)?;
                path.push(step);
                walked.push(walk(field, seed, path)?);
                path.pop();
            }
            let walked = walked.into_boxed_slice();
            Ok(match shape {
                CandidateFlowTree::Sum(_) => OriginFlowTree::Sum(walked),
                _ => OriginFlowTree::Product(walked),
            })
        }
        walk(shape, seed, &mut Vec::new())
    }

    fn closed(
        protocol: CallableEntrySignatureId,
        definition: DefId,
        origins: BTreeSet<CallableCandidateOriginV1>,
    ) -> Result<Self, I2bOriginError> {
        if origins.is_empty() {
            return Err(I2bOriginError::EmptyClosedCandidateOriginSet);
        }
        Ok(Self::Callable {
            protocol,
            knowledge: OriginKnowledgeState::Closed(BTreeMap::from([(definition, origins)])),
        })
    }

    fn product(fields: Vec<Self>) -> Self {
        Self::Product(fields.into_boxed_slice())
    }

    fn product_fields(&self) -> Option<&[Self]> {
        match self {
            Self::Product(fields) => Some(fields),
            Self::NonCallable | Self::Callable { .. } | Self::Sum(_) => None,
        }
    }

    fn sum_fields(&self) -> Option<&[Self]> {
        match self {
            Self::Sum(fields) => Some(fields),
            Self::NonCallable | Self::Callable { .. } | Self::Product(_) => None,
        }
    }

    fn open_callable_leaves(&self) -> Self {
        match self {
            Self::NonCallable => Self::NonCallable,
            Self::Callable {
                protocol,
                knowledge,
            } => Self::Callable {
                protocol: *protocol,
                // An already-Open leaf keeps its reasons (a captured parameter
                // stays a parameter); anything else opens as an inexact capture.
                knowledge: match knowledge {
                    OriginKnowledgeState::Open(reasons) => {
                        OriginKnowledgeState::Open(reasons.clone())
                    }
                    OriginKnowledgeState::NoFlowYet | OriginKnowledgeState::Closed(_) => {
                        OriginKnowledgeState::Open(BTreeSet::from([OpenReasonV1::InexactCapture]))
                    }
                },
            },
            Self::Product(fields) => Self::Product(
                fields
                    .iter()
                    .map(Self::open_callable_leaves)
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            Self::Sum(fields) => Self::Sum(
                fields
                    .iter()
                    .map(Self::open_callable_leaves)
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
        }
    }

    fn open_flattened_product_suffix(
        &self,
        capture_components: usize,
    ) -> Result<Self, I2bOriginError> {
        fn rewrite(
            flow: &OriginFlowTree,
            capture_components: usize,
            leaf: &mut usize,
        ) -> Result<OriginFlowTree, I2bOriginError> {
            match flow {
                OriginFlowTree::Product(fields) => Ok(OriginFlowTree::Product(
                    fields
                        .iter()
                        .map(|field| rewrite(field, capture_components, leaf))
                        .collect::<Result<Vec<_>, _>>()?
                        .into_boxed_slice(),
                )),
                value => {
                    let exact = *leaf < capture_components;
                    *leaf = leaf
                        .checked_add(1)
                        .ok_or(I2bOriginError::ResourceCounterOverflow(
                            "origin-flow flattened leaves",
                        ))?;
                    Ok(if exact {
                        value.clone()
                    } else {
                        value.open_callable_leaves()
                    })
                }
            }
        }
        if !matches!(self, Self::Product(_)) {
            return Err(I2bOriginError::CandidateFlowShapeMismatch);
        }
        let mut leaves = 0;
        let result = rewrite(self, capture_components, &mut leaves)?;
        if leaves <= capture_components {
            return Err(I2bOriginError::CandidateFlowShapeMismatch);
        }
        Ok(result)
    }
}

#[derive(Clone, Debug, Default)]
struct OriginOccurrenceState {
    input: Option<OriginFlowTree>,
    output: Option<OriginFlowTree>,
}

fn join_origin_flows(
    left: &OriginFlowTree,
    right: &OriginFlowTree,
    budget: &mut I2bOriginBudget,
) -> Result<OriginFlowTree, I2bOriginError> {
    join_origin_flows_observed(left, right, budget, &AuthorityObservationV1::disabled())
}

fn join_origin_flows_observed(
    left: &OriginFlowTree,
    right: &OriginFlowTree,
    budget: &mut I2bOriginBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<OriginFlowTree, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.work()?;
    match (left, right) {
        (OriginFlowTree::NonCallable, OriginFlowTree::NonCallable) => {
            Ok(OriginFlowTree::NonCallable)
        }
        (
            OriginFlowTree::Callable {
                protocol: left_protocol,
                knowledge: left_knowledge,
            },
            OriginFlowTree::Callable {
                protocol: right_protocol,
                knowledge: right_knowledge,
            },
        ) => {
            if left_protocol != right_protocol {
                return Err(I2bOriginError::CandidateFlowProtocolMismatch);
            }
            let knowledge = match (left_knowledge, right_knowledge) {
                (OriginKnowledgeState::Open(left), OriginKnowledgeState::Open(right)) => {
                    let mut joined = left.clone();
                    for reason in right {
                        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                        joined.insert(reason.clone());
                    }
                    OriginKnowledgeState::Open(joined)
                }
                (OriginKnowledgeState::Open(reasons), _)
                | (_, OriginKnowledgeState::Open(reasons)) => {
                    OriginKnowledgeState::Open(reasons.clone())
                }
                (OriginKnowledgeState::NoFlowYet, right) => right.clone(),
                (left, OriginKnowledgeState::NoFlowYet) => left.clone(),
                (OriginKnowledgeState::Closed(left), OriginKnowledgeState::Closed(right)) => {
                    let mut joined = left.clone();
                    for (candidate, origins) in right {
                        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                        let destination = joined.entry(*candidate).or_default();
                        for origin in origins {
                            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                            destination.insert(origin.clone());
                        }
                        if destination.len() > budget.limits.origins_per_candidate {
                            let error = I2bOriginError::ResourceLimitExceeded {
                                resource: "origins per candidate",
                                limit: budget.limits.origins_per_candidate,
                            };
                            #[cfg(test)]
                            budget.neutral_origins_failure(202, destination.len(), &error);
                            return Err(error);
                        }
                    }
                    OriginKnowledgeState::Closed(joined)
                }
            };
            Ok(OriginFlowTree::Callable {
                protocol: *left_protocol,
                knowledge,
            })
        }
        _ => Err(I2bOriginError::CandidateFlowShapeMismatch),
    }
}

fn join_origin_flows_exact(
    left: &OriginFlowTree,
    right: &OriginFlowTree,
    budget: &mut I2bOriginBudget,
) -> Result<OriginFlowTree, I2bOriginError> {
    join_origin_flows_exact_observed(left, right, budget, &AuthorityObservationV1::disabled())
}

fn join_origin_flows_exact_observed(
    left: &OriginFlowTree,
    right: &OriginFlowTree,
    budget: &mut I2bOriginBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<OriginFlowTree, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    match (left, right) {
        (OriginFlowTree::Product(left_fields), OriginFlowTree::Product(right_fields)) => {
            budget.work()?;
            if left_fields.len() != right_fields.len() {
                return Err(I2bOriginError::CandidateFlowShapeMismatch);
            }
            Ok(OriginFlowTree::Product(
                left_fields
                    .iter()
                    .zip(right_fields)
                    .map(|(left, right)| {
                        join_origin_flows_exact_observed(left, right, budget, authority_observer)
                    })
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice(),
            ))
        }
        (OriginFlowTree::Sum(left_fields), OriginFlowTree::Sum(right_fields)) => {
            budget.work()?;
            if left_fields.len() != right_fields.len() {
                return Err(I2bOriginError::CandidateFlowShapeMismatch);
            }
            Ok(OriginFlowTree::Sum(
                left_fields
                    .iter()
                    .zip(right_fields)
                    .map(|(left, right)| {
                        join_origin_flows_exact_observed(left, right, budget, authority_observer)
                    })
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice(),
            ))
        }
        _ => join_origin_flows_observed(left, right, budget, authority_observer),
    }
}

fn origin_memberships(flow: &OriginFlowTree) -> Result<usize, I2bOriginError> {
    origin_memberships_observed(flow, &AuthorityObservationV1::disabled())
}

fn origin_memberships_observed(
    flow: &OriginFlowTree,
    authority_observer: &AuthorityObservationV1,
) -> Result<usize, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut total = 0usize;
    let mut pending = vec![flow];
    while let Some(flow) = pending.pop() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        match flow {
            OriginFlowTree::Callable {
                knowledge: OriginKnowledgeState::Closed(candidates),
                ..
            } => {
                for origins in candidates.values() {
                    authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    total = total.checked_add(origins.len()).ok_or(
                        I2bOriginError::ResourceCounterOverflow("origin memberships"),
                    )?;
                }
            }
            OriginFlowTree::Product(fields) | OriginFlowTree::Sum(fields) => {
                pending.extend(fields.iter());
            }
            OriginFlowTree::NonCallable
            | OriginFlowTree::Callable {
                knowledge: OriginKnowledgeState::NoFlowYet | OriginKnowledgeState::Open(_),
                ..
            } => {}
        }
    }
    Ok(total)
}

fn merge_origin_slot(
    slot: &mut Option<OriginFlowTree>,
    incoming: OriginFlowTree,
    budget: &mut I2bOriginBudget,
) -> Result<bool, I2bOriginError> {
    merge_origin_slot_observed(slot, incoming, budget, &AuthorityObservationV1::disabled())
}

fn merge_origin_slot_observed(
    slot: &mut Option<OriginFlowTree>,
    incoming: OriginFlowTree,
    budget: &mut I2bOriginBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<bool, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let merged = match slot.as_ref() {
        Some(existing) => {
            join_origin_flows_exact_observed(existing, &incoming, budget, authority_observer)?
        }
        None => incoming,
    };
    if slot.as_ref() == Some(&merged) {
        return Ok(false);
    }
    budget.memberships(origin_memberships_observed(&merged, authority_observer)?)?;
    *slot = Some(merged);
    Ok(true)
}

fn assign_origin_input(
    states: &mut BTreeMap<Vec<u16>, OriginOccurrenceState>,
    pending: &mut VecDeque<Vec<u16>>,
    budget: &mut I2bOriginBudget,
    child_path: Vec<u16>,
    incoming: OriginFlowTree,
) -> Result<(), I2bOriginError> {
    assign_origin_input_observed(
        states,
        pending,
        budget,
        child_path,
        incoming,
        &AuthorityObservationV1::disabled(),
    )
}

fn assign_origin_input_observed(
    states: &mut BTreeMap<Vec<u16>, OriginOccurrenceState>,
    pending: &mut VecDeque<Vec<u16>>,
    budget: &mut I2bOriginBudget,
    child_path: Vec<u16>,
    incoming: OriginFlowTree,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let state = states
        .get_mut(&child_path)
        .ok_or(I2bOriginError::MissingOccurrenceState)?;
    if merge_origin_slot_observed(&mut state.input, incoming, budget, authority_observer)? {
        pending.push_back(child_path);
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CandidateOriginArmV1 {
    pub(super) ordinal: u32,
    pub(super) definition: DefId,
    pub(super) occurrence: StableCallableFlowOccurrenceIdentityV1,
    pub(super) candidate: StableCallableOwnerDefinitionIdentityV5,
    pub(super) origins: Box<[CallableCandidateOriginV1]>,
    pub(super) identity: StableCallableCandidateOriginSetIdentityV1,
}

/// AR-1: one callable-parameter leaf an Open invocation's callee flows from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OpenParameterOriginV1 {
    pub(super) owner: StableCallableOwnerDefinitionIdentityV5,
    pub(super) leaf_path: Box<[u16]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum OriginAwareCandidateKnowledgeV1 {
    Closed { arms: Box<[CandidateOriginArmV1]> },
    Open,
}

#[derive(Clone, Debug)]
pub(super) struct OriginAwareTraversalInvocationV1 {
    pub(super) owner_definition: DefId,
    pub(super) structural_occurrence: Box<[u16]>,
    pub(super) callback_component_path: Box<[u16]>,
    pub(super) primitive: PrimitiveId,
    pub(super) local_protocol: CallableEntrySignatureId,
    pub(super) semantic_protocol: CallableSemanticProtocolIdentity,
    pub(super) candidates: OriginAwareCandidateKnowledgeV1,
    /// AR-1: the callable-parameter leaves an Open callee flows from, in
    /// canonical (owner bytes, leaf path) order; empty when Closed.
    pub(super) open_parameters: Box<[OpenParameterOriginV1]>,
    pub(super) identity: StableOriginAwareInvocationIdentityV1,
}

impl PartialEq for OriginAwareTraversalInvocationV1 {
    fn eq(&self, other: &Self) -> bool {
        self.owner_definition == other.owner_definition
            && self.structural_occurrence == other.structural_occurrence
            && self.callback_component_path == other.callback_component_path
            && self.primitive == other.primitive
            && self.semantic_protocol == other.semantic_protocol
            && self.candidates == other.candidates
            && self.open_parameters == other.open_parameters
            && self.identity == other.identity
    }
}

impl Eq for OriginAwareTraversalInvocationV1 {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PrivateCandidateOriginReplayV1 {
    pub(super) invocations: Box<[OriginAwareTraversalInvocationV1]>,
    pub(super) root: StableCandidateOriginReplayIdentityV1,
    pub(super) readiness: I2bOriginReadiness,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OrdinaryProtocolUseDeclarationV1 {
    /// A closed invocation has candidate-origin declarations, but no exact
    /// use-site declaration may be selected until the later meet slice.
    PendingClosedMeetDeclaration,
    /// An open invocation has neither closed candidate provenance nor
    /// authority to manufacture a declaration before admission.
    OpenAdmissionRequired,
}

impl OrdinaryProtocolUseDeclarationV1 {
    fn tag(self) -> u8 {
        match self {
            Self::PendingClosedMeetDeclaration => 1,
            Self::OpenAdmissionRequired => 2,
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct OriginAwareOrdinaryInvocationV1 {
    pub(super) owner_definition: DefId,
    pub(super) structural_occurrence: Box<[u16]>,
    pub(super) local_protocol: CallableEntrySignatureId,
    pub(super) protocol_use_declaration: OrdinaryProtocolUseDeclarationV1,
    pub(super) candidate_origin_declarations: Box<[StableCallableProtocolDeclarationIdentity]>,
    pub(super) semantic_protocol: CallableSemanticProtocolIdentity,
    pub(super) candidates: OriginAwareCandidateKnowledgeV1,
    /// AR-1: as on the traversal invocation.
    pub(super) open_parameters: Box<[OpenParameterOriginV1]>,
    pub(super) identity: StableOrdinaryOriginInvocationIdentityV1,
}

impl PartialEq for OriginAwareOrdinaryInvocationV1 {
    fn eq(&self, other: &Self) -> bool {
        self.owner_definition == other.owner_definition
            && self.structural_occurrence == other.structural_occurrence
            && self.protocol_use_declaration == other.protocol_use_declaration
            && self.candidate_origin_declarations == other.candidate_origin_declarations
            && self.semantic_protocol == other.semantic_protocol
            && self.candidates == other.candidates
            && self.open_parameters == other.open_parameters
            && self.identity == other.identity
    }
}

impl Eq for OriginAwareOrdinaryInvocationV1 {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PrivateOrdinaryOriginReplayV1 {
    pub(super) invocations: Box<[OriginAwareOrdinaryInvocationV1]>,
    pub(super) root: StableOrdinaryOriginReplayIdentityV1,
    pub(super) readiness: I2bOriginReadiness,
}

fn traversal_primitive_tag(primitive: PrimitiveId) -> Result<u8, I2bOriginError> {
    traversal_primitive_tag_observed(primitive, &AuthorityObservationV1::disabled())
}

fn traversal_primitive_tag_observed(
    primitive: PrimitiveId,
    authority_observer: &AuthorityObservationV1,
) -> Result<u8, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    match primitive {
        PrimitiveId::OptionMap => Ok(1),
        PrimitiveId::VectorMap => Ok(2),
        _ => Err(I2bOriginError::UnsupportedTraversalPrimitive),
    }
}

#[derive(Clone, Debug)]
struct RawOriginInvocation {
    owner_definition: DefId,
    structural_occurrence: Box<[u16]>,
    callback_component_path: Box<[u16]>,
    primitive: PrimitiveId,
    callable_protocol: CallableEntrySignatureId,
    candidates: OriginKnowledgeState,
}

#[derive(Clone, Debug)]
struct RawOrdinaryOriginInvocation {
    owner_definition: DefId,
    structural_occurrence: Box<[u16]>,
    callable_protocol: CallableEntrySignatureId,
    candidates: OriginKnowledgeState,
}

#[derive(Default)]
struct RawOriginReplays {
    traversals: Vec<RawOriginInvocation>,
    ordinary: Vec<RawOrdinaryOriginInvocation>,
}

fn open_source_shape(
    module: &MonoCatModule,
    definition: DefId,
    node: MonoCatId,
) -> Result<OriginFlowTree, I2bOriginError> {
    open_source_shape_observed(
        module,
        definition,
        node,
        &AuthorityObservationV1::disabled(),
    )
}

fn open_source_shape_observed(
    module: &MonoCatModule,
    definition: DefId,
    node: MonoCatId,

    authority_observer: &AuthorityObservationV1,
) -> Result<OriginFlowTree, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let shape = candidate_source_flow(module, definition, node)
        .map_err(|_| I2bOriginError::PredecessorReplayFailure)?;
    OriginFlowTree::from_predecessor_shape(&shape, OpenSeedV1::Parameter(definition))
}

fn open_target_shape(
    module: &MonoCatModule,
    node: MonoCatId,
) -> Result<OriginFlowTree, I2bOriginError> {
    open_target_shape_observed(module, None, node, &AuthorityObservationV1::disabled())
}

fn open_target_shape_observed(
    module: &MonoCatModule,
    projection_definition: Option<DefId>,
    node: MonoCatId,

    authority_observer: &AuthorityObservationV1,
) -> Result<OriginFlowTree, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if let Some(definition) = projection_definition {
        if let Some(shape) =
            projection_shape_observed(module, definition, node, false, authority_observer)?
        {
            return Ok(shape);
        }
    }
    let shape = candidate_target_flow(module, node)
        .map_err(|_| I2bOriginError::PredecessorReplayFailure)?;
    OriginFlowTree::from_predecessor_shape(&shape, OpenSeedV1::TargetFallback)
}

fn projection_shape_observed(
    module: &MonoCatModule,
    definition: DefId,
    node: MonoCatId,
    input: bool,
    observer: &AuthorityObservationV1,
) -> Result<Option<OriginFlowTree>, I2bOriginError> {
    observer.charge(
        AuthorityWorkV1::Operation,
        module.projection_bodies.lookup_work(),
    )?;
    let body = module
        .projection_bodies
        .body(module, definition)
        .map_err(|_| I2bOriginError::PredecessorReplayFailure)?;
    let Some(body) = body else { return Ok(None) };
    let object = if input {
        if node != body.root() {
            return Err(I2bOriginError::PredecessorReplayFailure);
        }
        body.input()
    } else {
        observer.charge(AuthorityWorkV1::Operation, body.result_lookup_work())?;
        body.result(node)
            .ok_or(I2bOriginError::PredecessorReplayFailure)?
    };
    // The root input of a closure is its parameters and captures; a projection
    // result is not a parameter.
    let seed = if input {
        OpenSeedV1::Parameter(definition)
    } else {
        OpenSeedV1::ProjectionResult
    };
    let shape = CandidateFlowTree::from_object_open(module, object)
        .map_err(|_| I2bOriginError::PredecessorReplayFailure)?;
    OriginFlowTree::from_predecessor_shape(&shape, seed).map(Some)
}

#[cfg(test)]
pub(super) fn projection_open_protocols_for_test(module: &MonoCatModule) -> usize {
    fn check(module: &MonoCatModule, object: SemanticObjectId, flow: &OriginFlowTree) -> usize {
        match (&module.callable_signatures.objects[object], flow) {
            (
                SemanticObject::Callable(expected),
                OriginFlowTree::Callable {
                    protocol,
                    knowledge,
                },
            ) => {
                assert_eq!(protocol, expected);
                assert!(matches!(knowledge, OriginKnowledgeState::Open(_)));
                1
            }
            (SemanticObject::Product(objects), OriginFlowTree::Product(flows))
            | (SemanticObject::Sum(objects), OriginFlowTree::Sum(flows)) => {
                assert_eq!(objects.len(), flows.len());
                objects
                    .iter()
                    .zip(flows.iter())
                    .map(|(o, f)| check(module, *o, f))
                    .sum()
            }
            (
                SemanticObject::Unit | SemanticObject::I64 | SemanticObject::Bool,
                OriginFlowTree::NonCallable,
            ) => 0,
            _ => panic!("projection scaffold/protocol mismatch"),
        }
    }
    let observer = AuthorityObservationV1::disabled();
    let mut callable_leaves = 0;
    for (definition, _) in module.definitions.iter() {
        if let Some(body) = module.projection_bodies.body(module, definition).unwrap() {
            for input in [true, false] {
                let object = if input {
                    body.input()
                } else {
                    body.result(body.root()).unwrap()
                };
                let flow =
                    projection_shape_observed(module, definition, body.root(), input, &observer)
                        .unwrap()
                        .unwrap();
                callable_leaves += check(module, object, &flow);
            }
        }
    }
    callable_leaves
}

fn child_path(path: &[u16], ordinal: usize) -> Result<Vec<u16>, I2bOriginError> {
    child_path_observed(path, ordinal, &AuthorityObservationV1::disabled())
}

fn child_path_observed(
    path: &[u16],
    ordinal: usize,
    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u16>, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    append_occurrence(path, ordinal).map_err(|_| I2bOriginError::CanonicalLengthOverflow)
}

fn construction_origins(
    topology: &CallableTopology,
    shadow: &ShadowCallableUsageAuthorityV1,
    owner: DefId,
    node: MonoCatId,
    path: &[u16],
    session: &mut I1Session,
    budget: &mut I2bOriginBudget,
) -> Result<
    Option<(
        CallableEntrySignatureId,
        DefId,
        BTreeSet<CallableCandidateOriginV1>,
    )>,
    I2bOriginError,
> {
    construction_origins_observed(
        topology,
        shadow,
        owner,
        node,
        path,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn construction_origins_observed(
    topology: &CallableTopology,
    shadow: &ShadowCallableUsageAuthorityV1,
    owner: DefId,
    node: MonoCatId,
    path: &[u16],
    session: &mut I1Session,
    budget: &mut I2bOriginBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<
    Option<(
        CallableEntrySignatureId,
        DefId,
        BTreeSet<CallableCandidateOriginV1>,
    )>,
    I2bOriginError,
> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let Some(construction_id) = topology.construction_at(owner, node) else {
        return Ok(None);
    };
    let construction = &topology.constructions()[construction_id];
    let produced = shadow
        .owners
        .get(&construction.helper_definition)
        .ok_or(I2bOriginError::MissingConstructionOrigin)?
        .clone();
    let stable_origins = if construction.kind == CallableConstructionKind::CurrentClosure {
        shadow
            .recursive_current
            .iter()
            .find(|authority| authority.helper == construction.helper_definition)
            .ok_or(I2bOriginError::MissingRecursiveCurrentOrigin)?
            .origins
            .to_vec()
    } else {
        vec![
            shadow
                .relations
                .constructions
                .iter()
                .find(|relation| {
                    relation.owner == owner
                        && relation.node == node
                        && relation.path.as_ref() == path
                        && relation.helper == construction.helper_definition
                        && relation.kind == construction.kind
                })
                .ok_or(I2bOriginError::MissingConstructionOrigin)?
                .construction
                .clone(),
        ]
    };
    // Construction replay contributes only the exact construction subjects
    // proven at this occurrence.  The produced definition identifies the
    // candidate arm separately; it does not prove a DirectDefinition flow
    // origin.  A direct origin may participate only when some sealed flow
    // producer proves that exact origin independently.
    let mut origins = BTreeSet::new();
    for stable in stable_origins {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let origin =
            CallableCandidateOriginV1::construction(stable, produced.clone(), session, budget)?;
        if !origins.insert(origin) {
            return Err(I2bOriginError::DuplicateCandidateOrigin);
        }
    }
    Ok(Some((
        construction.protocol,
        construction.helper_definition,
        origins,
    )))
}

/// C4 Slice 3 A-1: construction facts from the source site rule, not from V4.
/// Operation 1 per replay visit stays. At a construction node the site rule
/// costs Operation 40. A noncurrent site then finds its I1 relation by the
/// existing linear search, now precharged at |rel| * (5 + ceil(|p| / 4)). A
/// CurrentClosure is a site only in an owner with recursive authority; that
/// search is precharged at |recursive_current| + 1. Any other node is not a
/// site, and the node match refuses it exactly as when V4 held no site there.
/// The produced-definition and origin clones are the existing unmetered ones.
#[allow(clippy::too_many_arguments)]
fn source_construction_origins_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    owner: DefId,
    node: MonoCatId,
    path: &[u16],
    session: &mut I1Session,
    budget: &mut I2bOriginBudget,
    authority_observer: &AuthorityObservationV1,
) -> Result<
    Option<(
        CallableEntrySignatureId,
        DefId,
        BTreeSet<CallableCandidateOriginV1>,
    )>,
    I2bOriginError,
> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let value = module
        .graph
        .nodes
        .get(node)
        .ok_or(I2bOriginError::MissingOccurrenceState)?;
    let (protocol, helper, stable_origins) = if matches!(value, MonoCatNode::CatCurrentClosure) {
        super::c4_source_scan::named_charge(
            authority_observer,
            "c4 current site",
            AuthorityWorkV1::Operation,
            40,
        )?;
        let search = authority_observer.add(shadow.recursive_current.len(), 1)?;
        super::c4_source_scan::named_charge(
            authority_observer,
            "c4 recursive search",
            AuthorityWorkV1::Operation,
            search,
        )?;
        let Some(authority) = shadow
            .recursive_current
            .iter()
            .find(|authority| authority.helper == owner)
        else {
            return Ok(None);
        };
        let protocol =
            crate::compiler::callable_materialization::definition_protocol(module, owner)
                .map_err(|_| I2bOriginError::MissingRecursiveCurrentOrigin)?;
        (protocol, owner, authority.origins.to_vec())
    } else {
        let Some(site) =
            super::c4_source_scan::noncurrent_site(module, owner, node, value, authority_observer)?
        else {
            return Ok(None);
        };
        let per_relation = authority_observer.add(5, path.len().div_ceil(4))?;
        let search = shadow
            .relations
            .constructions
            .len()
            .checked_mul(per_relation)
            .ok_or(I2bOriginError::ResourceCounterOverflow(
                "origin construction relation search",
            ))?;
        super::c4_source_scan::named_charge(
            authority_observer,
            "c4 relation search",
            AuthorityWorkV1::Operation,
            search,
        )?;
        let relation = shadow
            .relations
            .constructions
            .iter()
            .find(|relation| {
                relation.owner == owner
                    && relation.node == node
                    && relation.path.as_ref() == path
                    && relation.helper == site.helper
                    && relation.kind == site.kind
            })
            .ok_or(I2bOriginError::MissingConstructionOrigin)?;
        (
            relation.protocol_ref.local,
            site.helper,
            vec![relation.construction.clone()],
        )
    };
    let produced = shadow
        .owners
        .get(&helper)
        .ok_or(I2bOriginError::MissingConstructionOrigin)?
        .clone();
    let mut origins = BTreeSet::new();
    for stable in stable_origins {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let origin =
            CallableCandidateOriginV1::construction(stable, produced.clone(), session, budget)?;
        if !origins.insert(origin) {
            return Err(I2bOriginError::DuplicateCandidateOrigin);
        }
    }
    Ok(Some((protocol, helper, origins)))
}

fn validate_occurrence_index(
    topology: &CallableTopology,
    occurrences: &BTreeMap<(DefId, MonoCatId), Vec<Box<[u16]>>>,
) -> Result<(), I2bOriginError> {
    validate_occurrence_index_observed(topology, occurrences, &AuthorityObservationV1::disabled())
}

fn validate_occurrence_index_observed(
    topology: &CallableTopology,
    occurrences: &BTreeMap<(DefId, MonoCatId), Vec<Box<[u16]>>>,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    for ((owner, node), paths) in occurrences {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let stored = topology
            .structural_occurrences()
            .at(*owner, *node)
            .ok_or(I2bOriginError::MissingOccurrenceState)?;
        if stored.as_ref() != paths.as_slice() {
            return Err(I2bOriginError::ReconstructionMismatch);
        }
    }
    Ok(())
}

fn owner_nodes_by_path_observed(
    occurrences: &BTreeMap<(DefId, MonoCatId), Vec<Box<[u16]>>>,
    definition: DefId,
    budget: &mut I2bOriginBudget,
    observer: &AuthorityObservationV1,
) -> Result<BTreeMap<Vec<u16>, MonoCatId>, I2bOriginError> {
    // Operation is the existing logical bound for BTree lookup mechanics.
    // Borrow the same independently collected map: no new index or V4 cache.
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    let first = (definition, MonoCatId::from_u32(0));
    // Entity IDs reserve u32::MAX; MAX-1 is the largest valid node key.
    let last = (definition, MonoCatId::from_u32(u32::MAX - 1));
    let mut nodes = BTreeMap::new();
    for ((_, node), paths) in occurrences.range(first..=last) {
        observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        for path in paths {
            observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            budget.coordinate()?;
            // Preserve the complete indexed path corpus and its existing
            // constant-factor replay-copy allowance, including inactive owners.
            budget.path_ordinals(path.len())?;
            if nodes.insert(path.to_vec(), *node).is_some() {
                return Err(I2bOriginError::MissingOccurrenceState);
            }
        }
    }
    Ok(nodes)
}

// An absent child output is unfinished flow. Once available, exact slot joins
// preserve its shape, so neither an invalid shape nor an index can later heal.
fn capture_environment_output(
    output: Option<&OriginFlowTree>,
    capture_index: usize,
) -> Result<Option<OriginFlowTree>, I2bOriginError> {
    let Some(output) = output else {
        return Ok(None);
    };
    let fields = output
        .product_fields()
        .ok_or(I2bOriginError::CaptureEnvironmentShapeMismatch)?;
    let selected = fields
        .get(capture_index)
        .ok_or(I2bOriginError::CaptureEnvironmentShapeMismatch)?;
    Ok(Some(selected.clone()))
}

fn replay_raw_origins(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bOriginBudget,
    order: TraversalOrder,
    include_ordinary: bool,
) -> Result<RawOriginReplays, I2bOriginError> {
    replay_raw_origins_observed(
        module,
        shadow,
        session,
        budget,
        order,
        include_ordinary,
        None,
        &AuthorityObservationV1::disabled(),
    )
}

/// C4 Slice 3: A replays from source. Each owner's path map comes from one
/// source scan per call, with the existing per-path charges, for every owner
/// before its activity test. CM's unmetered occurrence scan and the V4 index
/// comparison (A-2) are gone. With checked totals the scan reconciles after
/// the owner loop. V4 is read only by A-3b, the None route with a bootstrap.
#[allow(clippy::too_many_arguments)]
fn replay_raw_origins_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bOriginBudget,
    order: TraversalOrder,
    include_ordinary: bool,
    totals: Option<&super::c4_source_scan::ScanTotals>,
    authority_observer: &AuthorityObservationV1,
) -> Result<RawOriginReplays, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    #[allow(unused_mut)]
    let mut native = || {
        #[allow(unused_mut)]
        let mut native_transport = || {
            crate::compiler::source_entry_transport::reconstruct(module, &mut |work, amount| {
                use crate::compiler::source_entry_transport::TransportWork;
                let kind = match work {
                    TransportWork::Visit => AuthorityWorkV1::RecordVisit,
                    TransportWork::Operation => AuthorityWorkV1::Operation,
                    TransportWork::Reserve => AuthorityWorkV1::RecordReservation,
                };
                authority_observer.charge(kind, amount).map_err(|_| {
                    #[cfg(test)]
                    if let Some(cause) = authority_observer.neutral_cause() {
                        neutral_diagnostic::ea_context::attach_selected_observer(
                            cause,
                            neutral_front_window::Site::OriginObserverReturn as u64,
                        );
                    }
                })
            })
        };
        #[cfg(test)]
        let result = neutral_front_window::transport_child(
            neutral_front_window::Site::TransportCaller,
            native_transport,
        );
        #[cfg(not(test))]
        let result = native_transport();
        result.map_err(|error| match error {
            crate::compiler::source_entry_transport::TransportError::ObservationInterrupted => {
                I2bOriginError::Identity(I1Error::ObservationInterrupted)
            }
            crate::compiler::source_entry_transport::TransportError::Invalid(reason) => {
                I2bOriginError::InvalidSourceTransport(reason)
            }
            _ => I2bOriginError::InvalidSourceTransport("transport resource limit"),
        })
    };
    #[cfg(test)]
    let source_transports = neutral_front_window::mapped_error(
        neutral_front_window::Site::OriginTransportCall,
        neutral_front_window::Site::OriginTransportReturn,
        native,
    )?;
    #[cfg(not(test))]
    let source_transports = native()?;
    let mut scan =
        super::c4_source_scan::SourceScan::new(module, authority_observer, totals, order)?;
    let mut invocations = BTreeMap::<(DefId, Vec<u16>), RawOriginInvocation>::new();
    let mut ordinary = BTreeMap::<(DefId, Vec<u16>), RawOrdinaryOriginInvocation>::new();

    for definition in ordered(module.definitions.keys().collect(), order) {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let data = &module.definitions[definition];
        let mut node_by_path = BTreeMap::<Vec<u16>, MonoCatId>::new();
        scan.owner(definition, |visit| -> Result<(), I2bOriginError> {
            // The existing per-path charges, including inactive owners.
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            budget.coordinate()?;
            budget.path_ordinals(visit.path.len())?;
            if node_by_path
                .insert(visit.path.to_vec(), visit.node)
                .is_some()
            {
                return Err(I2bOriginError::MissingOccurrenceState);
            }
            Ok(())
        })?;
        let has_traversal = node_by_path.values().any(|node| {
            matches!(
                module.graph.nodes[*node],
                MonoCatNode::CatPrimitive {
                    primitive: PrimitiveId::OptionMap | PrimitiveId::VectorMap,
                    ..
                }
            )
        });
        let has_ordinary = include_ordinary
            && node_by_path.values().any(|node| {
                matches!(
                    &module.graph.nodes[*node],
                    MonoCatNode::CatEval { closure, .. }
                        if !matches!(module.graph.nodes[*closure], MonoCatNode::CatCurrentClosure)
                )
            });
        if !has_traversal && !has_ordinary {
            continue;
        }
        let root_path = Vec::new();
        let projection_definition = (shadow.root.mode() == EntryDerivationModeV1::EntryV1
            && data.kind == DefinitionKind::Closure
            && module
                .node_semantic_signatures
                .get(data.root)
                .and_then(Option::as_ref)
                .is_none())
        .then_some(definition);
        let root_input = if projection_definition.is_some() {
            projection_shape_observed(module, definition, data.root, true, authority_observer)?
                .ok_or(I2bOriginError::UnsupportedProjectionBody)?
        } else {
            open_source_shape_observed(module, definition, data.root, authority_observer)?
        };
        let root = node_by_path
            .contains_key(&root_path)
            .then_some(())
            .ok_or(I2bOriginError::MissingOccurrenceState)?;
        let _ = root;
        let mut states = node_by_path
            .keys()
            .cloned()
            .map(|path| (path, OriginOccurrenceState::default()))
            .collect::<BTreeMap<_, _>>();
        merge_origin_slot_observed(
            &mut states
                .get_mut(&root_path)
                .ok_or(I2bOriginError::MissingOccurrenceState)?
                .input,
            root_input,
            budget,
            authority_observer,
        )?;
        let mut pending = VecDeque::from([root_path]);

        while let Some(path) = {
            #[cfg(test)]
            ir_probe::sample(&states, &invocations, &ordinary);
            match order {
                TraversalOrder::Forward => pending.pop_front(),
                TraversalOrder::Reverse => pending.pop_back(),
            }
        } {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            budget.work()?;
            let node = *node_by_path
                .get(&path)
                .ok_or(I2bOriginError::MissingOccurrenceState)?;
            let Some(input) = states.get(&path).and_then(|state| state.input.clone()) else {
                continue;
            };

            macro_rules! assign {
                ($ordinal:expr, $incoming:expr) => {{
                    let child = child_path_observed(&path, $ordinal, authority_observer)?;
                    assign_origin_input_observed(
                        &mut states,
                        &mut pending,
                        budget,
                        child,
                        $incoming,
                        authority_observer,
                    )?;
                }};
            }

            let output = if let Some((protocol, helper, origins)) =
                source_construction_origins_observed(
                    module,
                    shadow,
                    definition,
                    node,
                    &path,
                    session,
                    budget,
                    authority_observer,
                )? {
                Some(OriginFlowTree::closed(protocol, helper, origins)?)
            } else if let Some(residual) =
                transport_map_get_observed(&source_transports.uses, &node, authority_observer)?
            {
                // This is the actual parameter-read occurrence authenticated by
                // the complete generated-helper ingress census. Other input
                // leaves retain Open; no signature-compatible input is promoted.
                Some(transport_origin_observed(
                    shadow,
                    *residual,
                    session,
                    budget,
                    authority_observer,
                )?)
            } else {
                match module
                    .graph
                    .nodes
                    .get(node)
                    .ok_or(I2bOriginError::MissingOccurrenceState)?
                {
                    MonoCatNode::CatIdentity => Some(input.clone()),
                    MonoCatNode::CatCompose { .. } => {
                        let inner = child_path_observed(&path, 1, authority_observer)?;
                        assign_origin_input_observed(
                            &mut states,
                            &mut pending,
                            budget,
                            inner.clone(),
                            input.clone(),
                            authority_observer,
                        )?;
                        if let Some(inner_output) =
                            states.get(&inner).and_then(|state| state.output.clone())
                        {
                            let outer = child_path_observed(&path, 0, authority_observer)?;
                            assign_origin_input_observed(
                                &mut states,
                                &mut pending,
                                budget,
                                outer.clone(),
                                inner_output,
                                authority_observer,
                            )?;
                            states.get(&outer).and_then(|state| state.output.clone())
                        } else {
                            None
                        }
                    }
                    MonoCatNode::CatFanout { .. } => {
                        let left = child_path_observed(&path, 0, authority_observer)?;
                        let right = child_path_observed(&path, 1, authority_observer)?;
                        assign_origin_input_observed(
                            &mut states,
                            &mut pending,
                            budget,
                            left.clone(),
                            input.clone(),
                            authority_observer,
                        )?;
                        assign_origin_input_observed(
                            &mut states,
                            &mut pending,
                            budget,
                            right.clone(),
                            input.clone(),
                            authority_observer,
                        )?;
                        match (
                            states.get(&left).and_then(|state| state.output.clone()),
                            states.get(&right).and_then(|state| state.output.clone()),
                        ) {
                            (Some(left), Some(right)) => {
                                Some(OriginFlowTree::product(vec![left, right]))
                            }
                            _ => None,
                        }
                    }
                    MonoCatNode::CatFst => Some(
                        input
                            .product_fields()
                            .and_then(|fields| fields.first())
                            .cloned()
                            .ok_or(I2bOriginError::CandidateFlowShapeMismatch)?,
                    ),
                    MonoCatNode::CatSnd => Some(
                        input
                            .product_fields()
                            .and_then(|fields| fields.get(1))
                            .cloned()
                            .ok_or(I2bOriginError::CandidateFlowShapeMismatch)?,
                    ),
                    MonoCatNode::CatUnit => Some(OriginFlowTree::NonCallable),
                    MonoCatNode::CatInl | MonoCatNode::CatInr => {
                        let mut target = open_target_shape_observed(
                            module,
                            projection_definition,
                            node,
                            authority_observer,
                        )?;
                        let OriginFlowTree::Sum(fields) = &mut target else {
                            return Err(I2bOriginError::CandidateFlowShapeMismatch);
                        };
                        let selected =
                            usize::from(matches!(module.graph.nodes[node], MonoCatNode::CatInr));
                        *fields
                            .get_mut(selected)
                            .ok_or(I2bOriginError::CandidateFlowShapeMismatch)? = input.clone();
                        Some(target)
                    }
                    MonoCatNode::CatCase { .. } => {
                        let fields = input
                            .sum_fields()
                            .ok_or(I2bOriginError::CandidateFlowShapeMismatch)?;
                        let [left_input, right_input] = fields else {
                            return Err(I2bOriginError::CandidateFlowShapeMismatch);
                        };
                        let left = child_path_observed(&path, 0, authority_observer)?;
                        let right = child_path_observed(&path, 1, authority_observer)?;
                        assign_origin_input_observed(
                            &mut states,
                            &mut pending,
                            budget,
                            left.clone(),
                            left_input.clone(),
                            authority_observer,
                        )?;
                        assign_origin_input_observed(
                            &mut states,
                            &mut pending,
                            budget,
                            right.clone(),
                            right_input.clone(),
                            authority_observer,
                        )?;
                        match (
                            states.get(&left).and_then(|state| state.output.clone()),
                            states.get(&right).and_then(|state| state.output.clone()),
                        ) {
                            (Some(left), Some(right)) => Some(join_origin_flows_exact_observed(
                                &left,
                                &right,
                                budget,
                                authority_observer,
                            )?),
                            _ => None,
                        }
                    }
                    MonoCatNode::CatSelect { .. } | MonoCatNode::CatIf { .. } => {
                        assign!(0, input.clone());
                        let then_path = child_path_observed(&path, 1, authority_observer)?;
                        let else_path = child_path_observed(&path, 2, authority_observer)?;
                        assign_origin_input_observed(
                            &mut states,
                            &mut pending,
                            budget,
                            then_path.clone(),
                            input.clone(),
                            authority_observer,
                        )?;
                        assign_origin_input_observed(
                            &mut states,
                            &mut pending,
                            budget,
                            else_path.clone(),
                            input.clone(),
                            authority_observer,
                        )?;
                        match (
                            states
                                .get(&then_path)
                                .and_then(|state| state.output.clone()),
                            states
                                .get(&else_path)
                                .and_then(|state| state.output.clone()),
                        ) {
                            (Some(left), Some(right)) => Some(join_origin_flows_exact_observed(
                                &left,
                                &right,
                                budget,
                                authority_observer,
                            )?),
                            _ => None,
                        }
                    }
                    MonoCatNode::CatPrimitive { primitive, .. }
                        if matches!(primitive, PrimitiveId::OptionMap | PrimitiveId::VectorMap) =>
                    {
                        let protocol = traversal_callable_protocol(module, definition, node)
                            .map_err(|_| I2bOriginError::PredecessorReplayFailure)?;
                        let fields = input
                            .product_fields()
                            .ok_or(I2bOriginError::CandidateFlowShapeMismatch)?;
                        let [callback, _argument] = fields else {
                            return Err(I2bOriginError::CandidateFlowShapeMismatch);
                        };
                        let OriginFlowTree::Callable {
                            protocol: actual_protocol,
                            knowledge,
                        } = callback
                        else {
                            return Err(I2bOriginError::CandidateFlowShapeMismatch);
                        };
                        if *actual_protocol != protocol {
                            return Err(I2bOriginError::CandidateFlowProtocolMismatch);
                        }
                        invocations.insert(
                            (definition, path.clone()),
                            RawOriginInvocation {
                                owner_definition: definition,
                                structural_occurrence: path.clone().into_boxed_slice(),
                                callback_component_path: Box::new([0]),
                                primitive: *primitive,
                                callable_protocol: protocol,
                                candidates: knowledge.clone(),
                            },
                        );
                        // The published private record retains both paths.
                        // Charge those ordinals separately from the working
                        // occurrence index above.
                        budget.path_ordinals(path.len().checked_add(1).ok_or(
                            I2bOriginError::ResourceCounterOverflow(
                                "origin structural-path ordinals",
                            ),
                        )?)?;
                        Some(open_target_shape_observed(
                            module,
                            projection_definition,
                            node,
                            authority_observer,
                        )?)
                    }
                    MonoCatNode::CatPrimitive { .. } | MonoCatNode::CatConstant(_) => {
                        Some(open_target_shape_observed(
                            module,
                            projection_definition,
                            node,
                            authority_observer,
                        )?)
                    }
                    MonoCatNode::CatEvidenceOperation { .. } => {
                        return Err(I2bOriginError::PredecessorReplayFailure);
                    }
                    MonoCatNode::CatCurry { .. }
                    | MonoCatNode::CatFix { .. }
                    | MonoCatNode::CatUncurry { .. }
                    | MonoCatNode::CatCurrentClosure => {
                        return Err(I2bOriginError::MissingConstructionOrigin);
                    }
                    MonoCatNode::CatEval { closure, arguments } => {
                        let closure_path = child_path_observed(&path, 0, authority_observer)?;
                        assign_origin_input_observed(
                            &mut states,
                            &mut pending,
                            budget,
                            closure_path.clone(),
                            input.clone(),
                            authority_observer,
                        )?;
                        for index in 0..arguments.len() {
                            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                            assign!(index + 1, input.clone());
                        }
                        if include_ordinary
                            && !matches!(
                                module.graph.nodes[*closure],
                                MonoCatNode::CatCurrentClosure
                            )
                        {
                            #[cfg(test)]
                            s4_probe::ordinary_use_enter(definition, &path, node, *closure);
                            // A-3a: the first declared protocol, read natively.
                            let declared = declared_ordinary_protocol_observed(
                                module,
                                &source_transports,
                                definition,
                                node,
                                *closure,
                                authority_observer,
                            )?;
                            #[cfg(test)]
                            s4_probe::declared_returned(declared);
                            #[cfg(test)]
                            s4_probe::attempt(s4_probe::UseStage::Bootstrap);
                            // A-3b (N-a): with no declared protocol and a bootstrap,
                            // the existing V4 call and edge lookups, in their place.
                            let expected = match declared {
                                Some(protocol) => Some(protocol),
                                None => match module.callable_topology.as_ref() {
                                    Some(topology) => {
                                        let call = topology
                                            .call_at(definition, node)
                                            .ok_or(I2bOriginError::MissingOrdinaryCallSite)?;
                                        let call = topology
                                            .call_sites()
                                            .get(call)
                                            .ok_or(I2bOriginError::MissingOrdinaryCallSite)?;
                                        let CallableEdge::Indirect { protocol, .. } = &call.edge
                                        else {
                                            return Err(I2bOriginError::UnexpectedOrdinaryCallEdge);
                                        };
                                        Some(*protocol)
                                    }
                                    None => None,
                                },
                            };
                            #[cfg(test)]
                            s4_probe::ordinary_expected(
                                declared.is_some(),
                                module.callable_topology.is_some(),
                                expected,
                            );
                            #[cfg(test)]
                            s4_probe::attempt(s4_probe::UseStage::Flow);
                            let Some(closure_output) = states
                                .get(&closure_path)
                                .and_then(|state| state.output.as_ref())
                            else {
                                #[cfg(test)]
                                s4_probe::ordinary_no_closure_output();
                                continue;
                            };
                            let OriginFlowTree::Callable {
                                protocol: actual_protocol,
                                knowledge,
                            } = closure_output
                            else {
                                return Err(I2bOriginError::CandidateFlowShapeMismatch);
                            };
                            // With no declared protocol and no bootstrap, the
                            // flow's protocol is recorded and nothing is compared.
                            let protocol = expected.unwrap_or(*actual_protocol);
                            if *actual_protocol != protocol {
                                return Err(I2bOriginError::OrdinaryCandidateFlowProtocolMismatch);
                            }
                            #[cfg(test)]
                            s4_probe::attempt(s4_probe::UseStage::Record);
                            ordinary.insert(
                                (definition, path.clone()),
                                RawOrdinaryOriginInvocation {
                                    owner_definition: definition,
                                    structural_occurrence: path.clone().into_boxed_slice(),
                                    callable_protocol: protocol,
                                    candidates: knowledge.clone(),
                                },
                            );
                            budget.path_ordinals(path.len())?;
                            #[cfg(test)]
                            s4_probe::ordinary_recorded(protocol, || s4_knowledge(knowledge));
                        }
                        if let Some(residual) = transport_map_get_observed(
                            &source_transports.results,
                            &node,
                            authority_observer,
                        )? {
                            Some(transport_origin_observed(
                                shadow,
                                *residual,
                                session,
                                budget,
                                authority_observer,
                            )?)
                        } else {
                            // Every unassociated returned callable remains Open.
                            Some(open_target_shape_observed(
                                module,
                                projection_definition,
                                node,
                                authority_observer,
                            )?)
                        }
                    }
                    MonoCatNode::CatApplyStatic { .. } => {
                        assign!(0, input.clone());
                        Some(open_target_shape_observed(
                            module,
                            projection_definition,
                            node,
                            authority_observer,
                        )?)
                    }
                    MonoCatNode::CatTailRec { .. } => Some(open_target_shape_observed(
                        module,
                        projection_definition,
                        node,
                        authority_observer,
                    )?),
                    MonoCatNode::CatIterate {
                        capture_components, ..
                    } => {
                        let step_input = input
                            .open_flattened_product_suffix(usize::from(*capture_components))?;
                        assign!(0, step_input);
                        Some(open_target_shape_observed(
                            module,
                            projection_definition,
                            node,
                            authority_observer,
                        )?)
                    }
                    MonoCatNode::CatCaptureAccess { capture_index, .. } => {
                        let environment = child_path_observed(&path, 0, authority_observer)?;
                        assign_origin_input_observed(
                            &mut states,
                            &mut pending,
                            budget,
                            environment.clone(),
                            input.clone(),
                            authority_observer,
                        )?;
                        capture_environment_output(
                            states
                                .get(&environment)
                                .and_then(|state| state.output.as_ref()),
                            *capture_index,
                        )?
                    }
                    MonoCatNode::Drop { cascade, .. } => {
                        assign!(0, input.clone());
                        if cascade.is_some() {
                            assign!(1, input.clone());
                        }
                        Some(open_target_shape_observed(
                            module,
                            projection_definition,
                            node,
                            authority_observer,
                        )?)
                    }
                    MonoCatNode::RcInc { cascade, .. } => {
                        let value = child_path_observed(&path, 0, authority_observer)?;
                        assign_origin_input_observed(
                            &mut states,
                            &mut pending,
                            budget,
                            value.clone(),
                            input.clone(),
                            authority_observer,
                        )?;
                        if cascade.is_some() {
                            assign!(1, input.clone());
                        }
                        states.get(&value).and_then(|state| state.output.clone())
                    }
                    MonoCatNode::Metadata { .. } => {
                        let target = child_path_observed(&path, 0, authority_observer)?;
                        assign_origin_input_observed(
                            &mut states,
                            &mut pending,
                            budget,
                            target.clone(),
                            input.clone(),
                            authority_observer,
                        )?;
                        states.get(&target).and_then(|state| state.output.clone())
                    }
                }
            };

            if let Some(output) = output {
                let changed = merge_origin_slot_observed(
                    &mut states
                        .get_mut(&path)
                        .ok_or(I2bOriginError::MissingOccurrenceState)?
                        .output,
                    output,
                    budget,
                    authority_observer,
                )?;
                if changed && !path.is_empty() {
                    pending.push_back(path[..path.len() - 1].to_vec());
                }
            }
        }
    }
    // Six-field reconciliation after every owner was scanned (checked runs only).
    scan.reconcile_full()?;
    drop(scan);
    Ok(RawOriginReplays {
        traversals: invocations.into_values().collect(),
        ordinary: ordinary.into_values().collect(),
    })
}

/// C4 Slice 3 A-3a: the first declared protocol of an ordinary use, in V4's
/// precedence without its inference: the transport call's helper, else a
/// construction at the closure, else the closure's node signature. Base
/// Operation 16; the transport probe at its existing lookup rate; then
/// Operation 4 for the helper's protocol, the site rule's 40 for a
/// construction at the closure, or 4 for the node signature. None means all
/// three are absent: the None route.
fn declared_ordinary_protocol_observed(
    module: &MonoCatModule,
    transports: &crate::compiler::source_entry_transport::CheckedSourceTransports,
    owner: DefId,
    eval: MonoCatId,
    closure: MonoCatId,
    authority_observer: &AuthorityObservationV1,
) -> Result<Option<CallableEntrySignatureId>, I2bOriginError> {
    #[cfg(test)]
    s4_probe::attempt(s4_probe::UseStage::Base);
    super::c4_source_scan::named_charge(
        authority_observer,
        "c4 protocol base",
        AuthorityWorkV1::Operation,
        16,
    )?;
    // The transport probe's one debit is the existing lookup rate; test builds
    // mark the call so a control can bound exactly that request.
    #[cfg(test)]
    s4_probe::attempt(s4_probe::UseStage::TransportProbe);
    #[cfg(test)]
    authority_observer.operation_boundary("c4 protocol probe", false);
    let probed = transport_map_get_observed(&transports.calls, &eval, authority_observer)?;
    #[cfg(test)]
    authority_observer.operation_boundary("c4 protocol probe", true);
    #[cfg(test)]
    s4_probe::declared_transport(probed.copied());
    if let Some(helper) = probed {
        #[cfg(test)]
        s4_probe::attempt(s4_probe::UseStage::TransportProtocol);
        super::c4_source_scan::named_charge(
            authority_observer,
            "c4 protocol hit",
            AuthorityWorkV1::Operation,
            4,
        )?;
        return crate::compiler::callable_materialization::definition_protocol(module, *helper)
            .map(Some)
            .map_err(|_| I2bOriginError::PredecessorReplayFailure);
    }
    #[cfg(test)]
    s4_probe::attempt(s4_probe::UseStage::ClosureValue);
    let value = module
        .graph
        .nodes
        .get(closure)
        .ok_or(I2bOriginError::MissingOccurrenceState)?;
    // A construction at the closure: the site rule's one debit, marked here
    // as A-3a's construction boundary.
    #[cfg(test)]
    s4_probe::attempt(s4_probe::UseStage::Construction);
    #[cfg(test)]
    authority_observer.operation_boundary("c4 protocol construction", false);
    let site =
        super::c4_source_scan::noncurrent_site(module, owner, closure, value, authority_observer)?;
    #[cfg(test)]
    authority_observer.operation_boundary("c4 protocol construction", true);
    #[cfg(test)]
    s4_probe::declared_construction(site.map(|site| (site.helper, site.protocol)));
    if let Some(site) = site {
        return Ok(Some(site.protocol));
    }
    #[cfg(test)]
    s4_probe::attempt(s4_probe::UseStage::NodeProtocol);
    super::c4_source_scan::named_charge(
        authority_observer,
        "c4 protocol node",
        AuthorityWorkV1::Operation,
        4,
    )?;
    crate::compiler::callable_materialization::protocol_for_node(module, owner, closure)
        .map_err(|_| I2bOriginError::PredecessorReplayFailure)
}

/// S4-PROBE-01: a copy-only summary of the candidate knowledge at a use.
#[cfg(test)]
fn s4_knowledge(knowledge: &OriginKnowledgeState) -> s4_probe::Knowledge {
    match knowledge {
        OriginKnowledgeState::NoFlowYet => s4_probe::Knowledge::NoFlowYet,
        OriginKnowledgeState::Closed(owners) => s4_probe::Knowledge::closed(owners.keys().copied()),
        OriginKnowledgeState::Open(_) => s4_probe::Knowledge::Open,
    }
}

fn finalize_invocation(
    raw: RawOriginInvocation,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bOriginBudget,
) -> Result<OriginAwareTraversalInvocationV1, I2bOriginError> {
    finalize_invocation_observed(
        raw,
        shadow,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn finalize_invocation_observed(
    raw: RawOriginInvocation,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bOriginBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<OriginAwareTraversalInvocationV1, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let owner = shadow
        .owners
        .get(&raw.owner_definition)
        .ok_or(I2bOriginError::MissingConstructionOrigin)?;
    let semantic = shadow
        .semantic
        .protocols
        .get(&raw.callable_protocol)
        .ok_or(I2bOriginError::CandidateFlowProtocolMismatch)?
        .clone();
    let primitive_tag = traversal_primitive_tag_observed(raw.primitive, authority_observer)?;
    let mut open_reasons = BTreeSet::new();
    let candidates = match raw.candidates {
        OriginKnowledgeState::NoFlowYet => {
            return Err(I2bOriginError::EmptyClosedCandidateOriginSet);
        }
        OriginKnowledgeState::Open(reasons) => {
            open_reasons = reasons;
            OriginAwareCandidateKnowledgeV1::Open
        }
        OriginKnowledgeState::Closed(candidates) => {
            if candidates.is_empty() {
                return Err(I2bOriginError::EmptyClosedCandidateOriginSet);
            }
            let mut ordered = candidates.into_iter().collect::<Vec<_>>();
            authority_observer.charge(AuthorityWorkV1::Ordering, ordered.len())?;
            ordered.sort_by(|(left, _), (right, _)| {
                shadow.owners[left]
                    .canonical_bytes()
                    .cmp(shadow.owners[right].canonical_bytes())
            });
            let mut arms = Vec::with_capacity(ordered.len());
            for (ordinal, (definition, origins)) in ordered.into_iter().enumerate() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                if origins.is_empty() {
                    return Err(I2bOriginError::EmptyClosedCandidateOriginSet);
                }
                if origins.len() > budget.limits.origins_per_candidate {
                    let error = I2bOriginError::ResourceLimitExceeded {
                        resource: "origins per candidate",
                        limit: budget.limits.origins_per_candidate,
                    };
                    #[cfg(test)]
                    budget.neutral_origins_failure(203, origins.len(), &error);
                    return Err(error);
                }
                let ordinal =
                    u32::try_from(ordinal).map_err(|_| I2bOriginError::CanonicalLengthOverflow)?;
                let candidate = shadow
                    .owners
                    .get(&definition)
                    .ok_or(I2bOriginError::MissingConstructionOrigin)?
                    .clone();
                let mut occurrence_payload = Vec::new();
                write_bytes_observed(
                    &mut occurrence_payload,
                    owner.canonical_bytes(),
                    authority_observer,
                )?;
                write_path_observed(
                    &mut occurrence_payload,
                    &raw.structural_occurrence,
                    authority_observer,
                )?;
                authority_observation::emit_canonical_bytes(
                    &mut occurrence_payload,
                    &[primitive_tag],
                    authority_observer,
                )?;
                write_path_observed(
                    &mut occurrence_payload,
                    &raw.callback_component_path,
                    authority_observer,
                )?;
                authority_observation::emit_canonical_bytes(
                    &mut occurrence_payload,
                    &ordinal.to_le_bytes(),
                    authority_observer,
                )?;
                budget.canonical_bytes(
                    StableCallableFlowOccurrenceIdentityV1::DOMAIN.len() + occurrence_payload.len(),
                )?;
                let occurrence =
                    StableCallableFlowOccurrenceIdentityV1::mint(session, occurrence_payload)?;

                let mut origins = origins.into_iter().collect::<Vec<_>>();
                authority_observer.charge(AuthorityWorkV1::Ordering, origins.len())?;
                origins.sort_by(|left, right| {
                    left.identity()
                        .canonical_bytes()
                        .cmp(right.identity().canonical_bytes())
                });
                let mut seen = BTreeSet::new();
                for origin in &origins {
                    authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    origin.identity().validate_observed(authority_observer)?;
                    let origin_key = authority_observer
                        .copy_source_canonical_bytes(origin.identity().canonical_bytes())?;
                    if !seen.insert(origin_key) {
                        return Err(I2bOriginError::DuplicateCandidateOrigin);
                    }
                    let produced = match origin {
                        CallableCandidateOriginV1::DirectDefinition { definition, .. } => {
                            definition
                        }
                        CallableCandidateOriginV1::Construction {
                            produced_definition,
                            ..
                        } => produced_definition,
                    };
                    if !authority_observer
                        .compare_bytes(produced.canonical_bytes(), candidate.canonical_bytes())?
                    {
                        return Err(I2bOriginError::MissingConstructionOrigin);
                    }
                }
                let mut origin_set_payload = Vec::new();
                write_bytes_observed(
                    &mut origin_set_payload,
                    occurrence.canonical_bytes(),
                    authority_observer,
                )?;
                write_bytes_observed(
                    &mut origin_set_payload,
                    candidate.canonical_bytes(),
                    authority_observer,
                )?;
                write_len_observed(&mut origin_set_payload, origins.len(), authority_observer)?;
                for origin in &origins {
                    authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    write_bytes_observed(
                        &mut origin_set_payload,
                        origin.identity().canonical_bytes(),
                        authority_observer,
                    )?;
                }
                budget.canonical_bytes(
                    StableCallableCandidateOriginSetIdentityV1::DOMAIN.len()
                        + origin_set_payload.len(),
                )?;
                let identity =
                    StableCallableCandidateOriginSetIdentityV1::mint(session, origin_set_payload)?;
                arms.push(CandidateOriginArmV1 {
                    ordinal,
                    definition,
                    occurrence,
                    candidate,
                    origins: origins.into_boxed_slice(),
                    identity,
                });
            }
            OriginAwareCandidateKnowledgeV1::Closed {
                arms: arms.into_boxed_slice(),
            }
        }
    };

    let mut payload = Vec::new();
    write_bytes_observed(&mut payload, owner.canonical_bytes(), authority_observer)?;
    write_path_observed(&mut payload, &raw.structural_occurrence, authority_observer)?;
    authority_observation::emit_canonical_bytes(
        &mut payload,
        &[primitive_tag],
        authority_observer,
    )?;
    write_path_observed(
        &mut payload,
        &raw.callback_component_path,
        authority_observer,
    )?;
    write_bytes_observed(&mut payload, semantic.canonical_bytes(), authority_observer)?;
    match &candidates {
        OriginAwareCandidateKnowledgeV1::Open => {
            authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
        }
        OriginAwareCandidateKnowledgeV1::Closed { arms } => {
            authority_observation::emit_canonical_bytes(&mut payload, &[2], authority_observer)?;
            write_len_observed(&mut payload, arms.len(), authority_observer)?;
            for arm in arms.iter() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                write_bytes_observed(
                    &mut payload,
                    arm.identity.canonical_bytes(),
                    authority_observer,
                )?;
            }
        }
    }
    let open_parameters =
        open_parameter_origins_observed(&open_reasons, shadow, authority_observer)?;
    write_open_parameters_observed(&mut payload, &open_parameters, authority_observer)?;
    budget.canonical_bytes(StableOriginAwareInvocationIdentityV1::DOMAIN.len() + payload.len())?;
    let identity = StableOriginAwareInvocationIdentityV1::mint(session, payload)?;
    Ok(OriginAwareTraversalInvocationV1 {
        owner_definition: raw.owner_definition,
        structural_occurrence: raw.structural_occurrence,
        callback_component_path: raw.callback_component_path,
        primitive: raw.primitive,
        local_protocol: raw.callable_protocol,
        semantic_protocol: semantic,
        candidates,
        open_parameters,
        identity,
    })
}

/// AR-1: the callable-parameter reasons, as owner identities in canonical
/// (owner bytes, leaf path) order. Other Open reasons record nothing here.
fn open_parameter_origins_observed(
    reasons: &BTreeSet<OpenReasonV1>,
    shadow: &ShadowCallableUsageAuthorityV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<Box<[OpenParameterOriginV1]>, I2bOriginError> {
    // A Closed invocation has no reasons and does no work here.
    if reasons.is_empty() {
        return Ok(Box::default());
    }
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut parameters = Vec::new();
    for reason in reasons {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let OpenReasonV1::CallableParameter { owner, leaf_path } = reason else {
            continue;
        };
        let owner = shadow
            .owners
            .get(owner)
            .ok_or(I2bOriginError::MissingConstructionOrigin)?;
        parameters.push(OpenParameterOriginV1 {
            owner: authority_observer
                .clone_source_canonical(owner, owner.canonical_bytes().len())?,
            leaf_path: leaf_path.clone(),
        });
    }
    authority_observer.charge(AuthorityWorkV1::Ordering, parameters.len())?;
    parameters.sort_by(|left, right| {
        (left.owner.canonical_bytes(), &left.leaf_path)
            .cmp(&(right.owner.canonical_bytes(), &right.leaf_path))
    });
    // No dedup: the reasons are a set keyed by (DefId, leaf path), and each
    // DefId has its own owner identity, so no two entries are equal.
    Ok(parameters.into_boxed_slice())
}

/// AR-1: appended only when non-empty, so every invocation without a
/// callable-parameter reason keeps its identity bytes.
fn write_open_parameters_observed(
    payload: &mut Vec<u8>,
    parameters: &[OpenParameterOriginV1],
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bOriginError> {
    if parameters.is_empty() {
        return Ok(());
    }
    authority_observation::emit_canonical_bytes(payload, &[3], authority_observer)?;
    write_len_observed(payload, parameters.len(), authority_observer)?;
    for parameter in parameters {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(
            payload,
            parameter.owner.canonical_bytes(),
            authority_observer,
        )?;
        write_path_observed(payload, &parameter.leaf_path, authority_observer)?;
    }
    Ok(())
}

fn direct_declaration_bytes(
    definition: &StableCallableOwnerDefinitionIdentityV5,
) -> Result<Vec<u8>, I2bOriginError> {
    direct_declaration_bytes_observed(definition, &AuthorityObservationV1::disabled())
}

fn direct_declaration_bytes_observed(
    definition: &StableCallableOwnerDefinitionIdentityV5,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bOriginError> {
    direct_declaration_bytes_with_i1_limits_observed(
        definition,
        I1Limits::default(),
        authority_observer,
    )
}

fn direct_declaration_bytes_with_i1_limits_observed(
    definition: &StableCallableOwnerDefinitionIdentityV5,

    limits: I1Limits,
    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut session = I1Session::observed(limits, authority_observer);
    let result: Result<Vec<u8>, I2bOriginError> = (|| {
        let producer = producer_identity_observed(
            &mut session,
            GeneratedCallableRuleV1::DirectDefinition,
            authority_observer,
        )?;
        let mut payload = Vec::new();
        authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
        write_bytes_observed(
            &mut payload,
            definition.canonical_bytes(),
            authority_observer,
        )?;
        write_bytes_observed(&mut payload, producer.canonical_bytes(), authority_observer)?;
        let declaration = StableCallableProtocolDeclarationIdentity::mint(&mut session, payload)?;
        Ok(authority_observer.copy_source_canonical_bytes(declaration.canonical_bytes())?)
    })();
    #[cfg(test)]
    neutral_budget::nested_i1_return(&mut session, &result, 0x7401);
    result
}

fn declarations_for_candidates(
    shadow: &ShadowCallableUsageAuthorityV1,
    local: CallableEntrySignatureId,
    candidates: &OriginAwareCandidateKnowledgeV1,
) -> Result<Box<[StableCallableProtocolDeclarationIdentity]>, I2bOriginError> {
    declarations_for_candidates_observed(
        shadow,
        local,
        candidates,
        &AuthorityObservationV1::disabled(),
    )
}

fn declarations_for_candidates_observed(
    shadow: &ShadowCallableUsageAuthorityV1,
    local: CallableEntrySignatureId,
    candidates: &OriginAwareCandidateKnowledgeV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<Box<[StableCallableProtocolDeclarationIdentity]>, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let OriginAwareCandidateKnowledgeV1::Closed { arms } = candidates else {
        return Ok(Box::new([]));
    };
    let mut declarations = Vec::new();
    for arm in arms.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        for origin in arm.origins.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            let declaration = match origin {
                CallableCandidateOriginV1::DirectDefinition { definition, .. } => {
                    let expected =
                        direct_declaration_bytes_observed(definition, authority_observer)?;
                    shadow
                        .relations
                        .references
                        .iter()
                        .find(|reference| {
                            reference.local == local
                                && reference.declaration.canonical_bytes() == expected
                        })
                        .map(|reference| reference.declaration.clone())
                        .ok_or(I2bOriginError::OrdinaryProtocolReferenceMismatch)?
                }
                CallableCandidateOriginV1::Construction { construction, .. } => shadow
                    .relations
                    .constructions
                    .iter()
                    .find(|relation| {
                        relation.protocol_ref.local == local
                            && relation.construction.canonical_bytes()
                                == construction.canonical_bytes()
                    })
                    .map(|relation| relation.protocol_ref.declaration.clone())
                    .ok_or(I2bOriginError::OrdinaryProtocolReferenceMismatch)?,
            };
            declarations.push(declaration);
        }
    }
    authority_observer.charge(AuthorityWorkV1::Ordering, declarations.len())?;
    declarations.sort_by(|left, right| left.canonical_bytes().cmp(right.canonical_bytes()));
    declarations.dedup_by(|left, right| left.canonical_bytes() == right.canonical_bytes());
    if declarations.is_empty() {
        return Err(I2bOriginError::OrdinaryProtocolReferenceMismatch);
    }
    Ok(declarations.into_boxed_slice())
}

#[cfg(test)]
pub(super) fn unique_candidate_origin_declaration_for_semantic_for_test(
    invocation: &OriginAwareOrdinaryInvocationV1,
) -> Result<&StableCallableProtocolDeclarationIdentity, I2bOriginError> {
    let [declaration] = invocation.candidate_origin_declarations.as_ref() else {
        return Err(I2bOriginError::AmbiguousOrdinaryProtocolDeclaration);
    };
    Ok(declaration)
}

fn finalize_ordinary_invocation(
    raw: RawOrdinaryOriginInvocation,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bOriginBudget,
) -> Result<OriginAwareOrdinaryInvocationV1, I2bOriginError> {
    finalize_ordinary_invocation_observed(
        raw,
        shadow,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn finalize_ordinary_invocation_observed(
    raw: RawOrdinaryOriginInvocation,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bOriginBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<OriginAwareOrdinaryInvocationV1, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let owner = shadow
        .owners
        .get(&raw.owner_definition)
        .ok_or(I2bOriginError::MissingConstructionOrigin)?;
    let semantic = shadow
        .semantic
        .protocols
        .get(&raw.callable_protocol)
        .ok_or(I2bOriginError::OrdinaryProtocolReferenceMismatch)?
        .clone();
    let mut open_reasons = BTreeSet::new();
    let candidates = match raw.candidates {
        OriginKnowledgeState::NoFlowYet => {
            return Err(I2bOriginError::EmptyClosedCandidateOriginSet);
        }
        OriginKnowledgeState::Open(reasons) => {
            open_reasons = reasons;
            OriginAwareCandidateKnowledgeV1::Open
        }
        OriginKnowledgeState::Closed(candidates) => {
            if candidates.is_empty() {
                return Err(I2bOriginError::EmptyClosedCandidateOriginSet);
            }
            let mut ordered = candidates.into_iter().collect::<Vec<_>>();
            authority_observer.charge(AuthorityWorkV1::Ordering, ordered.len())?;
            ordered.sort_by(|(left, _), (right, _)| {
                shadow.owners[left]
                    .canonical_bytes()
                    .cmp(shadow.owners[right].canonical_bytes())
            });
            let mut arms = Vec::with_capacity(ordered.len());
            for (ordinal, (definition, origins)) in ordered.into_iter().enumerate() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                if origins.is_empty() {
                    return Err(I2bOriginError::EmptyClosedCandidateOriginSet);
                }
                if origins.len() > budget.limits.origins_per_candidate {
                    let error = I2bOriginError::ResourceLimitExceeded {
                        resource: "origins per candidate",
                        limit: budget.limits.origins_per_candidate,
                    };
                    #[cfg(test)]
                    budget.neutral_origins_failure(204, origins.len(), &error);
                    return Err(error);
                }
                let ordinal =
                    u32::try_from(ordinal).map_err(|_| I2bOriginError::CanonicalLengthOverflow)?;
                let candidate = shadow
                    .owners
                    .get(&definition)
                    .ok_or(I2bOriginError::MissingConstructionOrigin)?
                    .clone();
                let mut occurrence_payload = Vec::new();
                write_bytes_observed(
                    &mut occurrence_payload,
                    owner.canonical_bytes(),
                    authority_observer,
                )?;
                write_path_observed(
                    &mut occurrence_payload,
                    &raw.structural_occurrence,
                    authority_observer,
                )?;
                authority_observation::emit_canonical_bytes(
                    &mut occurrence_payload,
                    &[0x80],
                    authority_observer,
                )?;
                authority_observation::emit_canonical_bytes(
                    &mut occurrence_payload,
                    &ordinal.to_le_bytes(),
                    authority_observer,
                )?;
                budget.canonical_bytes(
                    StableCallableFlowOccurrenceIdentityV1::DOMAIN.len() + occurrence_payload.len(),
                )?;
                let occurrence =
                    StableCallableFlowOccurrenceIdentityV1::mint(session, occurrence_payload)?;

                let mut origins = origins.into_iter().collect::<Vec<_>>();
                authority_observer.charge(AuthorityWorkV1::Ordering, origins.len())?;
                origins.sort_by(|left, right| {
                    left.identity()
                        .canonical_bytes()
                        .cmp(right.identity().canonical_bytes())
                });
                let mut previous = None::<&[u8]>;
                for origin in &origins {
                    authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    origin.identity().validate_observed(authority_observer)?;
                    if previous.is_some_and(|bytes| bytes >= origin.identity().canonical_bytes()) {
                        return Err(I2bOriginError::DuplicateCandidateOrigin);
                    }
                    let produced = match origin {
                        CallableCandidateOriginV1::DirectDefinition { definition, .. } => {
                            definition
                        }
                        CallableCandidateOriginV1::Construction {
                            produced_definition,
                            ..
                        } => produced_definition,
                    };
                    if produced.canonical_bytes() != candidate.canonical_bytes() {
                        return Err(I2bOriginError::MissingConstructionOrigin);
                    }
                    previous = Some(origin.identity().canonical_bytes());
                }
                let mut origin_set_payload = Vec::new();
                write_bytes_observed(
                    &mut origin_set_payload,
                    occurrence.canonical_bytes(),
                    authority_observer,
                )?;
                write_bytes_observed(
                    &mut origin_set_payload,
                    candidate.canonical_bytes(),
                    authority_observer,
                )?;
                write_len_observed(&mut origin_set_payload, origins.len(), authority_observer)?;
                for origin in &origins {
                    authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    write_bytes_observed(
                        &mut origin_set_payload,
                        origin.identity().canonical_bytes(),
                        authority_observer,
                    )?;
                }
                budget.canonical_bytes(
                    StableCallableCandidateOriginSetIdentityV1::DOMAIN.len()
                        + origin_set_payload.len(),
                )?;
                let identity =
                    StableCallableCandidateOriginSetIdentityV1::mint(session, origin_set_payload)?;
                arms.push(CandidateOriginArmV1 {
                    ordinal,
                    definition,
                    occurrence,
                    candidate,
                    origins: origins.into_boxed_slice(),
                    identity,
                });
            }
            OriginAwareCandidateKnowledgeV1::Closed {
                arms: arms.into_boxed_slice(),
            }
        }
    };
    let protocol_use_declaration = match &candidates {
        OriginAwareCandidateKnowledgeV1::Closed { .. } => {
            OrdinaryProtocolUseDeclarationV1::PendingClosedMeetDeclaration
        }
        OriginAwareCandidateKnowledgeV1::Open => {
            OrdinaryProtocolUseDeclarationV1::OpenAdmissionRequired
        }
    };
    let candidate_origin_declarations = declarations_for_candidates_observed(
        shadow,
        raw.callable_protocol,
        &candidates,
        authority_observer,
    )?;

    let mut payload = Vec::new();
    write_bytes_observed(&mut payload, owner.canonical_bytes(), authority_observer)?;
    write_path_observed(&mut payload, &raw.structural_occurrence, authority_observer)?;
    authority_observation::emit_canonical_bytes(
        &mut payload,
        &[protocol_use_declaration.tag()],
        authority_observer,
    )?;
    write_len_observed(
        &mut payload,
        candidate_origin_declarations.len(),
        authority_observer,
    )?;
    for declaration in candidate_origin_declarations.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(
            &mut payload,
            declaration.canonical_bytes(),
            authority_observer,
        )?;
    }
    write_bytes_observed(&mut payload, semantic.canonical_bytes(), authority_observer)?;
    match &candidates {
        OriginAwareCandidateKnowledgeV1::Open => {
            authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
        }
        OriginAwareCandidateKnowledgeV1::Closed { arms } => {
            authority_observation::emit_canonical_bytes(&mut payload, &[2], authority_observer)?;
            write_len_observed(&mut payload, arms.len(), authority_observer)?;
            for arm in arms.iter() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                write_bytes_observed(
                    &mut payload,
                    arm.identity.canonical_bytes(),
                    authority_observer,
                )?;
            }
        }
    }
    let open_parameters =
        open_parameter_origins_observed(&open_reasons, shadow, authority_observer)?;
    write_open_parameters_observed(&mut payload, &open_parameters, authority_observer)?;
    budget
        .canonical_bytes(StableOrdinaryOriginInvocationIdentityV1::DOMAIN.len() + payload.len())?;
    let identity = StableOrdinaryOriginInvocationIdentityV1::mint(session, payload)?;
    Ok(OriginAwareOrdinaryInvocationV1 {
        owner_definition: raw.owner_definition,
        structural_occurrence: raw.structural_occurrence,
        local_protocol: raw.callable_protocol,
        protocol_use_declaration,
        candidate_origin_declarations,
        semantic_protocol: semantic,
        candidates,
        open_parameters,
        identity,
    })
}

pub(super) fn compare_v4_projection(
    topology: &CallableTopology,
    shadow: &ShadowCallableUsageAuthorityV1,
    replay: &[OriginAwareTraversalInvocationV1],
) -> Result<(), I2bOriginError> {
    compare_v4_projection_observed(
        topology,
        shadow,
        replay,
        &AuthorityObservationV1::disabled(),
    )
}

pub(super) fn compare_v4_projection_observed(
    topology: &CallableTopology,
    shadow: &ShadowCallableUsageAuthorityV1,
    replay: &[OriginAwareTraversalInvocationV1],

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if topology.traversal_invocations().len() != replay.len() {
        return Err(I2bOriginError::V4ProjectionMismatch);
    }
    for invocation in replay {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let predecessor = topology
            .traversal_invocations()
            .iter()
            .find(|candidate| {
                candidate.owner_definition == invocation.owner_definition
                    && candidate.structural_occurrence == invocation.structural_occurrence
                    && candidate.callback_component_path == invocation.callback_component_path
                    && candidate.primitive == invocation.primitive
            })
            .ok_or(I2bOriginError::V4ProjectionMismatch)?;
        match (&predecessor.candidates, &invocation.candidates) {
            (CallableCandidateKnowledge::Open, OriginAwareCandidateKnowledgeV1::Open) => {}
            (
                CallableCandidateKnowledge::Closed { candidates },
                OriginAwareCandidateKnowledgeV1::Closed { arms },
            ) if candidates.len() == arms.len() => {
                // V4 and V5 have independent canonical orderings. Validate
                // the legacy V4 sequence in its own domain, then bridge every
                // V4 definition to exactly one V5 arm through the sealed I2A
                // owner identity. Numeric ordinals are never compared across
                // the two domains.
                let mut v5_by_definition = BTreeMap::new();
                let mut previous_v5_owner = None::<&[u8]>;
                for (v5_position, arm) in arms.iter().enumerate() {
                    authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    let expected_v5_ordinal = u32::try_from(v5_position)
                        .map_err(|_| I2bOriginError::CanonicalLengthOverflow)?;
                    let expected_owner = shadow
                        .owners
                        .get(&arm.definition)
                        .ok_or(I2bOriginError::V4ProjectionMismatch)?;
                    if arm.ordinal != expected_v5_ordinal
                        || arm.candidate.canonical_bytes() != expected_owner.canonical_bytes()
                        || previous_v5_owner
                            .is_some_and(|previous| previous >= arm.candidate.canonical_bytes())
                        || v5_by_definition
                            .insert(arm.definition, v5_position)
                            .is_some()
                    {
                        return Err(I2bOriginError::V4ProjectionMismatch);
                    }
                    previous_v5_owner = Some(arm.candidate.canonical_bytes());
                }
                let mut seen_v4_definitions = BTreeSet::new();
                let mut previous_v4_identity = None::<&[u8]>;
                for (v4_position, candidate) in candidates.iter().enumerate() {
                    authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    let expected_v4_ordinal = u32::try_from(v4_position)
                        .map_err(|_| I2bOriginError::CanonicalLengthOverflow)?;
                    let v4_identity = topology
                        .canonical_definition_identity(candidate.definition)
                        .ok_or(I2bOriginError::V4ProjectionMismatch)?
                        .canonical_bytes();
                    if candidate.ordinal != expected_v4_ordinal
                        || previous_v4_identity.is_some_and(|previous| previous >= v4_identity)
                        || !seen_v4_definitions.insert(candidate.definition)
                        || !v5_by_definition.contains_key(&candidate.definition)
                    {
                        return Err(I2bOriginError::V4ProjectionMismatch);
                    }
                    previous_v4_identity = Some(v4_identity);
                }
            }
            _ => return Err(I2bOriginError::V4ProjectionMismatch),
        }
    }
    Ok(())
}

fn canonical_replay_payload(
    invocations: &[OriginAwareTraversalInvocationV1],
) -> Result<Vec<u8>, I2bOriginError> {
    canonical_replay_payload_observed(invocations, &AuthorityObservationV1::disabled())
}

fn canonical_replay_payload_observed(
    invocations: &[OriginAwareTraversalInvocationV1],

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut identities = invocations
        .iter()
        .map(|invocation| {
            authority_observer
                .copy_source_canonical_bytes(invocation.identity.canonical_bytes())
                .map_err(I2bOriginError::from)
        })
        .collect::<Result<Vec<_>, I2bOriginError>>()?;
    authority_observer.charge(AuthorityWorkV1::Ordering, identities.len())?;
    identities.sort();
    let mut payload = Vec::new();
    write_len_observed(&mut payload, identities.len(), authority_observer)?;
    for identity in identities {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(&mut payload, &identity, authority_observer)?;
    }
    Ok(payload)
}

fn ordinary_call_for_occurrence<'a>(
    topology: &'a CallableTopology,
    invocation: &OriginAwareOrdinaryInvocationV1,
) -> Result<&'a CallableCallSite, I2bOriginError> {
    ordinary_call_for_occurrence_observed(topology, invocation, &AuthorityObservationV1::disabled())
}

fn ordinary_call_for_occurrence_observed<'a>(
    topology: &'a CallableTopology,
    invocation: &OriginAwareOrdinaryInvocationV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<&'a CallableCallSite, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut matching = topology.call_sites().values().filter(|call| {
        call.owner_definition == invocation.owner_definition
            && matches!(call.edge, CallableEdge::Indirect { .. })
            && topology
                .structural_occurrences()
                .at(call.owner_definition, call.node)
                .is_some_and(|paths| {
                    paths
                        .iter()
                        .any(|path| path.as_ref() == invocation.structural_occurrence.as_ref())
                })
    });
    let result = matching
        .next()
        .ok_or(I2bOriginError::MissingOrdinaryCallSite)?;
    if matching.next().is_some() {
        return Err(I2bOriginError::MissingOrdinaryCallSite);
    }
    Ok(result)
}

pub(super) fn compare_ordinary_v4_projection(
    topology: &CallableTopology,
    shadow: &ShadowCallableUsageAuthorityV1,
    replay: &[OriginAwareOrdinaryInvocationV1],
) -> Result<(), I2bOriginError> {
    compare_ordinary_v4_projection_observed(
        topology,
        shadow,
        replay,
        &AuthorityObservationV1::disabled(),
    )
}

pub(super) fn compare_ordinary_v4_projection_observed(
    topology: &CallableTopology,
    shadow: &ShadowCallableUsageAuthorityV1,
    replay: &[OriginAwareOrdinaryInvocationV1],

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let expected = topology
        .call_sites()
        .values()
        .filter(|call| matches!(call.edge, CallableEdge::Indirect { .. }))
        .try_fold(0usize, |count, call| {
            let occurrences = topology
                .structural_occurrences()
                .at(call.owner_definition, call.node)
                .ok_or(I2bOriginError::V4ProjectionMismatch)?;
            count
                .checked_add(occurrences.len())
                .ok_or(I2bOriginError::ResourceCounterOverflow(
                    "ordinary invocation count",
                ))
        })?;
    if expected != replay.len() {
        return Err(I2bOriginError::V4ProjectionMismatch);
    }
    for invocation in replay {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let call = ordinary_call_for_occurrence_observed(topology, invocation, authority_observer)?;
        let CallableEdge::Indirect {
            protocol,
            closed_candidates,
        } = &call.edge
        else {
            return Err(I2bOriginError::UnexpectedOrdinaryCallEdge);
        };
        let semantic = shadow
            .semantic
            .protocols
            .get(protocol)
            .ok_or(I2bOriginError::V4ProjectionMismatch)?;
        if !authority_observer.compare_bytes(
            semantic.canonical_bytes(),
            invocation.semantic_protocol.canonical_bytes(),
        )? {
            return Err(I2bOriginError::V4ProjectionMismatch);
        }
        match (closed_candidates, &invocation.candidates) {
            (None, OriginAwareCandidateKnowledgeV1::Open) => {}
            (Some(v4), OriginAwareCandidateKnowledgeV1::Closed { arms })
                if v4.len() == arms.len() =>
            {
                // The legacy and V5 sequences are independently canonical.
                // Bridge by exact DefId -> sealed I2A owner authority; never
                // compare ordinals across the two identity domains.
                let mut v5_by_definition = BTreeMap::new();
                let mut previous_v5_owner = None::<&[u8]>;
                for (position, arm) in arms.iter().enumerate() {
                    authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    let ordinal = u32::try_from(position)
                        .map_err(|_| I2bOriginError::CanonicalLengthOverflow)?;
                    let owner = shadow
                        .owners
                        .get(&arm.definition)
                        .ok_or(I2bOriginError::V4ProjectionMismatch)?;
                    if arm.ordinal != ordinal
                        || owner.canonical_bytes() != arm.candidate.canonical_bytes()
                        || previous_v5_owner
                            .is_some_and(|value| value >= arm.candidate.canonical_bytes())
                        || v5_by_definition.insert(arm.definition, position).is_some()
                    {
                        return Err(I2bOriginError::V4ProjectionMismatch);
                    }
                    previous_v5_owner = Some(arm.candidate.canonical_bytes());
                }
                let mut previous_v4_identity = None::<&[u8]>;
                let mut seen_v4_definitions = BTreeSet::new();
                for definition in v4.iter().copied() {
                    authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    let v4_identity = topology
                        .canonical_definition_identity(definition)
                        .ok_or(I2bOriginError::V4ProjectionMismatch)?
                        .canonical_bytes();
                    if previous_v4_identity.is_some_and(|previous| previous >= v4_identity)
                        || !seen_v4_definitions.insert(definition)
                        || !v5_by_definition.contains_key(&definition)
                    {
                        return Err(I2bOriginError::V4ProjectionMismatch);
                    }
                    previous_v4_identity = Some(v4_identity);
                }
            }
            _ => return Err(I2bOriginError::V4ProjectionMismatch),
        }
        let expected_use_declaration = match invocation.candidates {
            OriginAwareCandidateKnowledgeV1::Closed { .. } => {
                OrdinaryProtocolUseDeclarationV1::PendingClosedMeetDeclaration
            }
            OriginAwareCandidateKnowledgeV1::Open => {
                OrdinaryProtocolUseDeclarationV1::OpenAdmissionRequired
            }
        };
        if invocation.protocol_use_declaration != expected_use_declaration
            || declarations_for_candidates_observed(
                shadow,
                *protocol,
                &invocation.candidates,
                authority_observer,
            )? != invocation.candidate_origin_declarations
        {
            return Err(I2bOriginError::V4ProjectionMismatch);
        }
    }
    Ok(())
}

fn canonical_ordinary_replay_payload(
    invocations: &[OriginAwareOrdinaryInvocationV1],
) -> Result<Vec<u8>, I2bOriginError> {
    canonical_ordinary_replay_payload_observed(invocations, &AuthorityObservationV1::disabled())
}

fn canonical_ordinary_replay_payload_observed(
    invocations: &[OriginAwareOrdinaryInvocationV1],

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut identities = invocations
        .iter()
        .map(|invocation| {
            authority_observer
                .copy_source_canonical_bytes(invocation.identity.canonical_bytes())
                .map_err(I2bOriginError::from)
        })
        .collect::<Result<Vec<_>, I2bOriginError>>()?;
    authority_observer.charge(AuthorityWorkV1::Ordering, identities.len())?;
    identities.sort();
    let mut payload = Vec::new();
    write_len_observed(&mut payload, identities.len(), authority_observer)?;
    for identity in identities {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(&mut payload, &identity, authority_observer)?;
    }
    Ok(payload)
}

fn derive_native_origin_replay_with_order(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    limits: I2bOriginLimits,
    order: TraversalOrder,
) -> Result<PrivateCandidateOriginReplayV1, I2bOriginError> {
    derive_native_origin_replay_with_order_observed(
        module,
        shadow,
        limits,
        order,
        &AuthorityObservationV1::disabled(),
    )
}

fn derive_native_origin_replay_with_order_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    limits: I2bOriginLimits,
    order: TraversalOrder,

    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateCandidateOriginReplayV1, I2bOriginError> {
    derive_native_origin_replay_with_totals_observed(
        module,
        shadow,
        limits,
        order,
        None,
        authority_observer,
    )
}

/// C4 Slice 3: the native traversal replay reads no V4; its gate retires.
fn derive_native_origin_replay_with_totals_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    limits: I2bOriginLimits,
    order: TraversalOrder,
    totals: Option<&super::c4_source_scan::ScanTotals>,
    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateCandidateOriginReplayV1, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut identity_session = I1Session::observed(I1Limits::default(), authority_observer);
    let mut budget = I2bOriginBudget::new(limits);
    #[cfg(test)]
    budget.neutral_attach(authority_observer);
    let result: Result<PrivateCandidateOriginReplayV1, I2bOriginError> = (|| {
        let raw = replay_raw_origins_observed(
            module,
            shadow,
            &mut identity_session,
            &mut budget,
            order,
            false,
            totals,
            authority_observer,
        )?;
        let mut invocations = raw
            .traversals
            .into_iter()
            .map(|invocation| {
                finalize_invocation_observed(
                    invocation,
                    shadow,
                    &mut identity_session,
                    &mut budget,
                    authority_observer,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        authority_observer.charge(AuthorityWorkV1::Ordering, invocations.len())?;
        invocations.sort_by(|left, right| {
            left.identity
                .canonical_bytes()
                .cmp(right.identity.canonical_bytes())
        });
        let payload = canonical_replay_payload_observed(&invocations, authority_observer)?;
        budget
            .canonical_bytes(StableCandidateOriginReplayIdentityV1::DOMAIN.len() + payload.len())?;
        let root = StableCandidateOriginReplayIdentityV1::mint(&mut identity_session, payload)?;
        Ok(PrivateCandidateOriginReplayV1 {
            invocations: invocations.into_boxed_slice(),
            root,
            readiness: budget.counters,
        })
    })();
    #[cfg(test)]
    budget.neutral_return(Some(&mut identity_session), &result, 211);
    result
}

fn derive_origin_replay_with_order(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    limits: I2bOriginLimits,
    order: TraversalOrder,
) -> Result<PrivateCandidateOriginReplayV1, I2bOriginError> {
    derive_origin_replay_with_order_observed(
        module,
        shadow,
        limits,
        order,
        &AuthorityObservationV1::disabled(),
    )
}

fn derive_origin_replay_with_order_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    limits: I2bOriginLimits,
    order: TraversalOrder,

    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateCandidateOriginReplayV1, I2bOriginError> {
    derive_origin_replay_with_totals_observed(
        module,
        shadow,
        limits,
        order,
        None,
        authority_observer,
    )
}

fn derive_origin_replay_with_totals_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    limits: I2bOriginLimits,
    order: TraversalOrder,
    totals: Option<&super::c4_source_scan::ScanTotals>,
    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateCandidateOriginReplayV1, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    // Seal the complete V5-safe replay before consulting V4 candidate
    // knowledge.  V4 is a terminal regression oracle only: neither its
    // candidate ordinals nor its canonical definition bytes can participate
    // in occurrence, origin-set, invocation, or replay-root identity.
    let replay = derive_native_origin_replay_with_totals_observed(
        module,
        shadow,
        limits,
        order,
        totals,
        authority_observer,
    )?;
    let topology = module
        .callable_topology
        .as_ref()
        .ok_or(I2bOriginError::MissingTopology)?;
    compare_v4_projection_observed(topology, shadow, &replay.invocations, authority_observer)?;
    Ok(replay)
}

// Test-only access to the existing native producers, preserving the explicit
// direction and checked source census. No terminal V4 consultation is enabled.
#[cfg(test)]
pub(super) fn c4_r2_native_origin_pair_for_test(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    order: TraversalOrder,
    totals: &super::c4_source_scan::ScanTotals,
) -> (
    Result<PrivateCandidateOriginReplayV1, I2bOriginError>,
    Result<PrivateOrdinaryOriginReplayV1, I2bOriginError>,
) {
    let off = AuthorityObservationV1::disabled();
    (
        derive_native_origin_replay_with_totals_observed(
            module,
            shadow,
            I2bOriginLimits::default(),
            order,
            Some(totals),
            &off,
        ),
        derive_native_ordinary_origin_replay_with_totals_observed(
            module,
            shadow,
            I2bOriginLimits::default(),
            order,
            Some(totals),
            &off,
        ),
    )
}

#[cfg(test)]
pub(super) fn derive_native_origin_replay_for_test(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
) -> Result<PrivateCandidateOriginReplayV1, I2bOriginError> {
    derive_native_origin_replay_with_order(
        module,
        shadow,
        I2bOriginLimits::default(),
        TraversalOrder::Forward,
    )
}

#[cfg(test)]
pub(super) fn direct_origin_for_test(
    definition: StableCallableOwnerDefinitionIdentityV5,
) -> Result<CallableCandidateOriginV1, I2bOriginError> {
    CallableCandidateOriginV1::direct(
        definition,
        &mut I1Session::new(I1Limits::default()),
        &mut I2bOriginBudget::new(I2bOriginLimits::default()),
    )
}

#[cfg(test)]
pub(super) fn compare_v4_projection_for_test(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    replay: &PrivateCandidateOriginReplayV1,
) -> Result<(), I2bOriginError> {
    compare_v4_projection(
        module
            .callable_topology
            .as_ref()
            .ok_or(I2bOriginError::MissingTopology)?,
        shadow,
        &replay.invocations,
    )
}

pub(super) fn derive_origin_replay(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
) -> Result<PrivateCandidateOriginReplayV1, I2bOriginError> {
    derive_origin_replay_observed(module, shadow, &AuthorityObservationV1::disabled())
}

pub(super) fn derive_origin_replay_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateCandidateOriginReplayV1, I2bOriginError> {
    derive_origin_replay_totals_observed(module, shadow, None, authority_observer)
}

/// The P route's forward traversal replay; `totals` are the authenticated ones.
pub(super) fn derive_origin_replay_totals_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    totals: Option<&super::c4_source_scan::ScanTotals>,
    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateCandidateOriginReplayV1, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    derive_origin_replay_with_totals_observed(
        module,
        shadow,
        I2bOriginLimits::default(),
        TraversalOrder::Forward,
        totals,
        authority_observer,
    )
}

#[cfg(test)]
pub(super) fn derive_origin_replay_with_limits_for_test(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    readiness: I2bOriginReadiness,
    origins_per_candidate: usize,
) -> Result<PrivateCandidateOriginReplayV1, I2bOriginError> {
    derive_origin_replay_with_order(
        module,
        shadow,
        I2bOriginLimits {
            coordinates: readiness.coordinates,
            work: readiness.work,
            memberships: readiness.memberships,
            path_ordinals: readiness.path_ordinals,
            origins_per_candidate,
            canonical_bytes: readiness.canonical_bytes,
            aggregate: readiness.aggregate,
        },
        TraversalOrder::Forward,
    )
}

pub(super) fn independently_reconstruct_origin_replay(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stored: &PrivateCandidateOriginReplayV1,
) -> Result<(), I2bOriginError> {
    independently_reconstruct_origin_replay_observed(
        module,
        shadow,
        stored,
        &AuthorityObservationV1::disabled(),
    )
}

pub(super) fn independently_reconstruct_origin_replay_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stored: &PrivateCandidateOriginReplayV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bOriginError> {
    independently_reconstruct_origin_replay_totals_observed(
        module,
        shadow,
        stored,
        None,
        authority_observer,
    )
}

/// The P route's reverse traversal replay; `totals` are the authenticated ones.
pub(super) fn independently_reconstruct_origin_replay_totals_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stored: &PrivateCandidateOriginReplayV1,
    totals: Option<&super::c4_source_scan::ScanTotals>,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let reconstructed = derive_origin_replay_with_totals_observed(
        module,
        shadow,
        I2bOriginLimits::default(),
        TraversalOrder::Reverse,
        totals,
        authority_observer,
    )?;
    authority_observer.precharge_structural_equality(
        stored.readiness.canonical_bytes,
        reconstructed.readiness.canonical_bytes,
    )?;
    if stored.invocations != reconstructed.invocations
        || stored.root != reconstructed.root
        || canonical_replay_payload_observed(&stored.invocations, authority_observer)?
            != canonical_replay_payload_observed(&reconstructed.invocations, authority_observer)?
    {
        return Err(I2bOriginError::ReconstructionMismatch);
    }
    stored.root.validate_observed(authority_observer)?;
    for invocation in &stored.invocations {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let semantic = shadow
            .semantic
            .protocols
            .get(&invocation.local_protocol)
            .ok_or(I2bOriginError::CandidateFlowProtocolMismatch)?;
        if !authority_observer.compare_bytes(
            semantic.canonical_bytes(),
            invocation.semantic_protocol.canonical_bytes(),
        )? {
            return Err(I2bOriginError::CandidateFlowProtocolMismatch);
        }
    }
    Ok(())
}

/// Reconstructs traversal origin authority without running the terminal V4
/// correspondence check.  Prospective V5 assembly uses this after A has
/// sealed; the legacy ordering oracle is consulted only after the complete
/// native D artifact exists.
pub(super) fn independently_reconstruct_native_origin_replay(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stored: &PrivateCandidateOriginReplayV1,
) -> Result<(), I2bOriginError> {
    independently_reconstruct_native_origin_replay_observed(
        module,
        shadow,
        stored,
        &AuthorityObservationV1::disabled(),
    )
}

pub(super) fn independently_reconstruct_native_origin_replay_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stored: &PrivateCandidateOriginReplayV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let reconstructed = derive_native_origin_replay_with_order_observed(
        module,
        shadow,
        I2bOriginLimits::default(),
        TraversalOrder::Reverse,
        authority_observer,
    )?;
    authority_observer.precharge_structural_equality(
        stored.readiness.canonical_bytes,
        reconstructed.readiness.canonical_bytes,
    )?;
    if stored.invocations != reconstructed.invocations
        || stored.root != reconstructed.root
        || canonical_replay_payload_observed(&stored.invocations, authority_observer)?
            != canonical_replay_payload_observed(&reconstructed.invocations, authority_observer)?
    {
        return Err(I2bOriginError::ReconstructionMismatch);
    }
    stored.root.validate_observed(authority_observer)?;
    for invocation in &stored.invocations {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let semantic = shadow
            .semantic
            .protocols
            .get(&invocation.local_protocol)
            .ok_or(I2bOriginError::CandidateFlowProtocolMismatch)?;
        if !authority_observer.compare_bytes(
            semantic.canonical_bytes(),
            invocation.semantic_protocol.canonical_bytes(),
        )? {
            return Err(I2bOriginError::CandidateFlowProtocolMismatch);
        }
    }
    Ok(())
}

fn derive_native_ordinary_origin_replay_with_order(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    limits: I2bOriginLimits,
    order: TraversalOrder,
) -> Result<PrivateOrdinaryOriginReplayV1, I2bOriginError> {
    derive_native_ordinary_origin_replay_with_order_observed(
        module,
        shadow,
        limits,
        order,
        &AuthorityObservationV1::disabled(),
    )
}

fn derive_native_ordinary_origin_replay_with_order_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    limits: I2bOriginLimits,
    order: TraversalOrder,

    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateOrdinaryOriginReplayV1, I2bOriginError> {
    derive_native_ordinary_origin_replay_with_totals_observed(
        module,
        shadow,
        limits,
        order,
        None,
        authority_observer,
    )
}

/// C4 Slice 3: the native ordinary replay reads V4 only for A-3b; its gate
/// retires.
fn derive_native_ordinary_origin_replay_with_totals_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    limits: I2bOriginLimits,
    order: TraversalOrder,
    totals: Option<&super::c4_source_scan::ScanTotals>,
    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateOrdinaryOriginReplayV1, I2bOriginError> {
    #[cfg(test)]
    s4_probe::ordinary_run_enter(matches!(order, TraversalOrder::Reverse), totals.is_some());
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    #[cfg(test)]
    s4_probe::ordinary_run_entry_charged();
    let mut identity_session = I1Session::observed(I1Limits::default(), authority_observer);
    let mut budget = I2bOriginBudget::new(limits);
    #[cfg(test)]
    budget.neutral_attach(authority_observer);
    let result: Result<PrivateOrdinaryOriginReplayV1, I2bOriginError> = (|| {
        let raw = replay_raw_origins_observed(
            module,
            shadow,
            &mut identity_session,
            &mut budget,
            order,
            true,
            totals,
            authority_observer,
        )?;
        let mut invocations = raw
            .ordinary
            .into_iter()
            .map(|invocation| {
                finalize_ordinary_invocation_observed(
                    invocation,
                    shadow,
                    &mut identity_session,
                    &mut budget,
                    authority_observer,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        authority_observer.charge(AuthorityWorkV1::Ordering, invocations.len())?;
        invocations.sort_by(|left, right| {
            left.identity
                .canonical_bytes()
                .cmp(right.identity.canonical_bytes())
        });
        let payload = canonical_ordinary_replay_payload_observed(&invocations, authority_observer)?;
        budget
            .canonical_bytes(StableOrdinaryOriginReplayIdentityV1::DOMAIN.len() + payload.len())?;
        let root = StableOrdinaryOriginReplayIdentityV1::mint(&mut identity_session, payload)?;
        Ok(PrivateOrdinaryOriginReplayV1 {
            invocations: invocations.into_boxed_slice(),
            root,
            readiness: budget.counters,
        })
    })();
    #[cfg(test)]
    budget.neutral_return(Some(&mut identity_session), &result, 212);
    #[cfg(test)]
    s4_probe::ordinary_run_exit(&result, |replay| replay.invocations.len());
    result
}

fn derive_ordinary_origin_replay_with_order(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    limits: I2bOriginLimits,
    order: TraversalOrder,
) -> Result<PrivateOrdinaryOriginReplayV1, I2bOriginError> {
    derive_ordinary_origin_replay_with_order_observed(
        module,
        shadow,
        limits,
        order,
        &AuthorityObservationV1::disabled(),
    )
}

fn derive_ordinary_origin_replay_with_order_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    limits: I2bOriginLimits,
    order: TraversalOrder,

    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateOrdinaryOriginReplayV1, I2bOriginError> {
    derive_ordinary_origin_replay_with_totals_observed(
        module,
        shadow,
        limits,
        order,
        None,
        authority_observer,
    )
}

fn derive_ordinary_origin_replay_with_totals_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    limits: I2bOriginLimits,
    order: TraversalOrder,
    totals: Option<&super::c4_source_scan::ScanTotals>,
    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateOrdinaryOriginReplayV1, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    // Seal the complete ordinary V5 replay before consulting legacy V4.
    // Candidate declarations remain plural provenance evidence and cannot be
    // promoted to the singular use-site declaration by this adapter.
    let replay = derive_native_ordinary_origin_replay_with_totals_observed(
        module,
        shadow,
        limits,
        order,
        totals,
        authority_observer,
    )?;
    let topology = module
        .callable_topology
        .as_ref()
        .ok_or(I2bOriginError::MissingTopology)?;
    compare_ordinary_v4_projection_observed(
        topology,
        shadow,
        &replay.invocations,
        authority_observer,
    )?;
    Ok(replay)
}

pub(super) fn derive_ordinary_origin_replay(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
) -> Result<PrivateOrdinaryOriginReplayV1, I2bOriginError> {
    derive_ordinary_origin_replay_observed(module, shadow, &AuthorityObservationV1::disabled())
}

pub(super) fn derive_ordinary_origin_replay_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateOrdinaryOriginReplayV1, I2bOriginError> {
    derive_ordinary_origin_replay_totals_observed(module, shadow, None, authority_observer)
}

/// The P route's forward ordinary replay; `totals` are the authenticated ones.
pub(super) fn derive_ordinary_origin_replay_totals_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    totals: Option<&super::c4_source_scan::ScanTotals>,
    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateOrdinaryOriginReplayV1, I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    derive_ordinary_origin_replay_with_totals_observed(
        module,
        shadow,
        I2bOriginLimits::default(),
        TraversalOrder::Forward,
        totals,
        authority_observer,
    )
}

#[cfg(test)]
pub(super) fn derive_native_ordinary_origin_replay_for_test(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
) -> Result<PrivateOrdinaryOriginReplayV1, I2bOriginError> {
    derive_native_ordinary_origin_replay_with_order(
        module,
        shadow,
        I2bOriginLimits::default(),
        TraversalOrder::Forward,
    )
}

#[cfg(test)]
pub(super) fn compare_ordinary_v4_projection_for_test(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    replay: &PrivateOrdinaryOriginReplayV1,
) -> Result<(), I2bOriginError> {
    compare_ordinary_v4_projection(
        module
            .callable_topology
            .as_ref()
            .ok_or(I2bOriginError::MissingTopology)?,
        shadow,
        &replay.invocations,
    )
}

#[cfg(test)]
pub(super) fn derive_ordinary_origin_replay_with_limits_for_test(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    readiness: I2bOriginReadiness,
    origins_per_candidate: usize,
) -> Result<PrivateOrdinaryOriginReplayV1, I2bOriginError> {
    derive_ordinary_origin_replay_with_order(
        module,
        shadow,
        I2bOriginLimits {
            coordinates: readiness.coordinates,
            work: readiness.work,
            memberships: readiness.memberships,
            path_ordinals: readiness.path_ordinals,
            origins_per_candidate,
            canonical_bytes: readiness.canonical_bytes,
            aggregate: readiness.aggregate,
        },
        TraversalOrder::Forward,
    )
}

pub(super) fn independently_reconstruct_ordinary_origin_replay(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stored: &PrivateOrdinaryOriginReplayV1,
) -> Result<(), I2bOriginError> {
    independently_reconstruct_ordinary_origin_replay_observed(
        module,
        shadow,
        stored,
        &AuthorityObservationV1::disabled(),
    )
}

pub(super) fn independently_reconstruct_ordinary_origin_replay_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stored: &PrivateOrdinaryOriginReplayV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bOriginError> {
    independently_reconstruct_ordinary_origin_replay_totals_observed(
        module,
        shadow,
        stored,
        None,
        authority_observer,
    )
}

/// The P route's reverse ordinary replay; `totals` are the authenticated ones.
pub(super) fn independently_reconstruct_ordinary_origin_replay_totals_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stored: &PrivateOrdinaryOriginReplayV1,
    totals: Option<&super::c4_source_scan::ScanTotals>,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let reconstructed = derive_ordinary_origin_replay_with_totals_observed(
        module,
        shadow,
        I2bOriginLimits::default(),
        TraversalOrder::Reverse,
        totals,
        authority_observer,
    )?;
    authority_observer.precharge_structural_equality(
        stored.readiness.canonical_bytes,
        reconstructed.readiness.canonical_bytes,
    )?;
    if stored.invocations != reconstructed.invocations
        || stored.root != reconstructed.root
        || canonical_ordinary_replay_payload_observed(&stored.invocations, authority_observer)?
            != canonical_ordinary_replay_payload_observed(
                &reconstructed.invocations,
                authority_observer,
            )?
    {
        return Err(I2bOriginError::ReconstructionMismatch);
    }
    stored.root.validate_observed(authority_observer)?;
    for invocation in &stored.invocations {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let semantic = shadow
            .semantic
            .protocols
            .get(&invocation.local_protocol)
            .ok_or(I2bOriginError::OrdinaryCandidateFlowProtocolMismatch)?;
        if !authority_observer.compare_bytes(
            semantic.canonical_bytes(),
            invocation.semantic_protocol.canonical_bytes(),
        )? {
            return Err(I2bOriginError::OrdinaryCandidateFlowProtocolMismatch);
        }
        invocation.identity.validate_observed(authority_observer)?;
        for declaration in invocation.candidate_origin_declarations.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            declaration.validate_observed(authority_observer)?;
        }
        invocation
            .semantic_protocol
            .validate_observed(authority_observer)?;
    }
    Ok(())
}

/// Reconstructs ordinary origin authority without running the terminal V4
/// correspondence check.  It otherwise performs the same canonical and
/// semantic validation as the frozen ordinary predecessor validator.
pub(super) fn independently_reconstruct_native_ordinary_origin_replay(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stored: &PrivateOrdinaryOriginReplayV1,
) -> Result<(), I2bOriginError> {
    independently_reconstruct_native_ordinary_origin_replay_observed(
        module,
        shadow,
        stored,
        &AuthorityObservationV1::disabled(),
    )
}

pub(super) fn independently_reconstruct_native_ordinary_origin_replay_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stored: &PrivateOrdinaryOriginReplayV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bOriginError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let reconstructed = derive_native_ordinary_origin_replay_with_order_observed(
        module,
        shadow,
        I2bOriginLimits::default(),
        TraversalOrder::Reverse,
        authority_observer,
    )?;
    authority_observer.precharge_structural_equality(
        stored.readiness.canonical_bytes,
        reconstructed.readiness.canonical_bytes,
    )?;
    if stored.invocations != reconstructed.invocations
        || stored.root != reconstructed.root
        || canonical_ordinary_replay_payload_observed(&stored.invocations, authority_observer)?
            != canonical_ordinary_replay_payload_observed(
                &reconstructed.invocations,
                authority_observer,
            )?
    {
        return Err(I2bOriginError::ReconstructionMismatch);
    }
    stored.root.validate_observed(authority_observer)?;
    for invocation in &stored.invocations {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let semantic = shadow
            .semantic
            .protocols
            .get(&invocation.local_protocol)
            .ok_or(I2bOriginError::OrdinaryCandidateFlowProtocolMismatch)?;
        if !authority_observer.compare_bytes(
            semantic.canonical_bytes(),
            invocation.semantic_protocol.canonical_bytes(),
        )? {
            return Err(I2bOriginError::OrdinaryCandidateFlowProtocolMismatch);
        }
        invocation.identity.validate_observed(authority_observer)?;
        for declaration in invocation.candidate_origin_declarations.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            declaration.validate_observed(authority_observer)?;
        }
        invocation
            .semantic_protocol
            .validate_observed(authority_observer)?;
    }
    Ok(())
}

fn transport_lookup_work(entries: usize) -> Result<usize, I2bOriginError> {
    entries
        .checked_add(1)
        .ok_or(I2bOriginError::ResourceCounterOverflow(
            "source transport map lookup",
        ))
}

// Operation owns the bounded BTree comparison mechanics, including a miss.
// These maps are borrowed; no canonical key or authority record is copied.
pub(super) fn transport_map_get_observed<'a, K: Ord, V>(
    entries: &'a BTreeMap<K, V>,
    key: &K,
    observer: &AuthorityObservationV1,
) -> Result<Option<&'a V>, I2bOriginError> {
    let work = transport_lookup_work(entries.len())?;
    observer.charge(AuthorityWorkV1::Operation, work)?;
    Ok(entries.get(key))
}

/// Read the exact residual Curry's own I1 construction authority. No V4
/// candidate population or protocol-equality target search enters this path.
fn transport_origin_observed(
    shadow: &ShadowCallableUsageAuthorityV1,
    residual: crate::compiler::source_entry_transport::ResidualConstruction,
    session: &mut I1Session,
    budget: &mut I2bOriginBudget,
    observer: &AuthorityObservationV1,
) -> Result<OriginFlowTree, I2bOriginError> {
    let mut selected = None;
    for relation in &shadow.relations.constructions {
        observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if relation.owner == residual.owner && relation.node == residual.node {
            if selected.is_some()
                || relation.helper != residual.helper
                || !relation.path.is_empty()
                || relation.kind != CallableConstructionKind::Curry
            {
                return Err(I2bOriginError::InvalidSourceTransport(
                    "residual construction association",
                ));
            }
            selected = Some(&relation.construction);
        }
    }
    let construction = selected.ok_or(I2bOriginError::MissingConstructionOrigin)?;
    let produced = transport_map_get_observed(&shadow.owners, &residual.helper, observer)?
        .ok_or(I2bOriginError::MissingConstructionOrigin)?;
    let construction =
        observer.clone_source_canonical(construction, construction.canonical_bytes().len())?;
    let produced_definition =
        observer.clone_source_canonical(produced, produced.canonical_bytes().len())?;
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, &[2], observer)?;
    write_bytes_observed(&mut payload, construction.canonical_bytes(), observer)?;
    write_bytes_observed(
        &mut payload,
        produced_definition.canonical_bytes(),
        observer,
    )?;
    let full = StableCallableCandidateOriginIdentityV1::DOMAIN
        .len()
        .checked_add(payload.len())
        .ok_or(I2bOriginError::CanonicalLengthOverflow)?;
    budget.canonical_bytes(full)?;
    let identity = StableCallableCandidateOriginIdentityV1::mint(session, payload)?;
    observer.charge(AuthorityWorkV1::RecordReservation, 4)?;
    budget.memberships(1)?;
    OriginFlowTree::closed(
        residual.protocol,
        residual.helper,
        BTreeSet::from([CallableCandidateOriginV1::Construction {
            construction,
            produced_definition,
            identity,
        }]),
    )
}

/// RC1 R3 (Q's R2-1): the last u16 field index is a path step; the next is refused.
#[cfg(test)]
mod ar1_leaf_path_tests {
    use super::*;
    use crate::compiler::callable_materialization::CandidateKnowledgeState;
    use cranelift_entity::EntityRef;

    fn wide_product(fields: usize) -> CandidateFlowTree {
        let mut shape = vec![CandidateFlowTree::NonCallable; fields - 1];
        shape.push(CandidateFlowTree::Callable {
            protocol: CallableEntrySignatureId::new(0),
            knowledge: CandidateKnowledgeState::Open,
        });
        CandidateFlowTree::Product(shape.into_boxed_slice())
    }

    #[test]
    fn ar1_leaf_index_u16_max_is_a_path_step() {
        let definition = DefId::new(0);
        let flow = OriginFlowTree::from_predecessor_shape(
            &wide_product(usize::from(u16::MAX) + 1),
            OpenSeedV1::Parameter(definition),
        )
        .unwrap();
        let OriginFlowTree::Product(fields) = flow else {
            panic!("a product stays a product")
        };
        let OriginFlowTree::Callable {
            knowledge: OriginKnowledgeState::Open(reasons),
            ..
        } = &fields[usize::from(u16::MAX)]
        else {
            panic!("the last field is the Open callable leaf")
        };
        assert_eq!(
            reasons.iter().collect::<Vec<_>>(),
            [&OpenReasonV1::CallableParameter {
                owner: definition,
                leaf_path: vec![u16::MAX].into_boxed_slice(),
            }]
        );
    }

    #[test]
    fn ar1_leaf_index_past_u16_is_refused() {
        let refused = OriginFlowTree::from_predecessor_shape(
            &wide_product(usize::from(u16::MAX) + 2),
            OpenSeedV1::Parameter(DefId::new(0)),
        );
        assert!(matches!(
            refused,
            Err(I2bOriginError::CanonicalLengthOverflow)
        ));
    }
}
