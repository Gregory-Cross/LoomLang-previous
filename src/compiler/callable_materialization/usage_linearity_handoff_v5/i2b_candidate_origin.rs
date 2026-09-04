//! Private UL-CM-I2B-A origin-aware candidate replay.
//!
//! This module deliberately does not modify or feed production V4 candidate
//! recovery. It replays candidate flow from sealed MonoCat/CM predecessor
//! facts and retains the exact direct/construction origin set at each
//! structural traversal occurrence. Erasing the additional origin detail is
//! checked against published V4 candidate knowledge only after replay.

use super::*;
use crate::pcg::primitive::PrimitiveId;
use std::collections::VecDeque;

const MAX_ORIGIN_FLOW_COORDINATES: usize = 262_144;
const MAX_ORIGIN_FLOW_WORK: usize = 1_048_576;
const MAX_ORIGIN_MEMBERSHIPS: usize = 1_048_576;
const MAX_ORIGIN_PATH_ORDINALS: usize = 4_194_304;
const MAX_ORIGINS_PER_CANDIDATE: usize = 16_384;
const MAX_ORIGIN_CANONICAL_BYTES: usize = 67_108_864;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum I2bOriginError {
    MissingTopology,
    PredecessorReplayFailure,
    MissingOccurrenceState,
    CandidateFlowShapeMismatch,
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
}

impl From<I1Error> for I2bOriginError {
    fn from(value: I1Error) -> Self {
        Self::Identity(value)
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
}

impl I2bOriginBudget {
    fn new(limits: I2bOriginLimits) -> Self {
        Self {
            limits,
            counters: I2bOriginReadiness::default(),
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
        Self::charge(
            &mut self.counters.coordinates,
            1,
            "origin-flow coordinates",
            self.limits.coordinates,
        )?;
        self.aggregate(1)
    }

    fn work(&mut self) -> Result<(), I2bOriginError> {
        Self::charge(
            &mut self.counters.work,
            1,
            "origin-flow work",
            self.limits.work,
        )?;
        self.aggregate(1)
    }

    fn memberships(&mut self, amount: usize) -> Result<(), I2bOriginError> {
        Self::charge(
            &mut self.counters.memberships,
            amount,
            "origin memberships",
            self.limits.memberships,
        )?;
        self.aggregate(amount)
    }

    fn path_ordinals(&mut self, amount: usize) -> Result<(), I2bOriginError> {
        Self::charge(
            &mut self.counters.path_ordinals,
            amount,
            "origin structural-path ordinals",
            self.limits.path_ordinals,
        )?;
        self.aggregate(amount)
    }

    fn canonical_bytes(&mut self, amount: usize) -> Result<(), I2bOriginError> {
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

#[derive(Clone, Debug, PartialEq, Eq)]
enum OriginKnowledgeState {
    NoFlowYet,
    Closed(BTreeMap<DefId, BTreeSet<CallableCandidateOriginV1>>),
    Open,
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
    fn from_predecessor_shape(shape: &CandidateFlowTree) -> Self {
        match shape {
            CandidateFlowTree::NonCallable => Self::NonCallable,
            CandidateFlowTree::Callable { protocol, .. } => Self::Callable {
                protocol: *protocol,
                // The predecessor's collapsed candidate set is intentionally
                // not imported as provenance authority.
                knowledge: OriginKnowledgeState::Open,
            },
            CandidateFlowTree::Product(fields) => Self::Product(
                fields
                    .iter()
                    .map(Self::from_predecessor_shape)
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            CandidateFlowTree::Sum(fields) => Self::Sum(
                fields
                    .iter()
                    .map(Self::from_predecessor_shape)
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
        }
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
            Self::Callable { protocol, .. } => Self::Callable {
                protocol: *protocol,
                knowledge: OriginKnowledgeState::Open,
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
                (OriginKnowledgeState::Open, _) | (_, OriginKnowledgeState::Open) => {
                    OriginKnowledgeState::Open
                }
                (OriginKnowledgeState::NoFlowYet, right) => right.clone(),
                (left, OriginKnowledgeState::NoFlowYet) => left.clone(),
                (OriginKnowledgeState::Closed(left), OriginKnowledgeState::Closed(right)) => {
                    let mut joined = left.clone();
                    for (candidate, origins) in right {
                        let destination = joined.entry(*candidate).or_default();
                        for origin in origins {
                            destination.insert(origin.clone());
                        }
                        if destination.len() > budget.limits.origins_per_candidate {
                            return Err(I2bOriginError::ResourceLimitExceeded {
                                resource: "origins per candidate",
                                limit: budget.limits.origins_per_candidate,
                            });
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
                    .map(|(left, right)| join_origin_flows_exact(left, right, budget))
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
                    .map(|(left, right)| join_origin_flows_exact(left, right, budget))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice(),
            ))
        }
        _ => join_origin_flows(left, right, budget),
    }
}

fn origin_memberships(flow: &OriginFlowTree) -> Result<usize, I2bOriginError> {
    let mut total = 0usize;
    let mut pending = vec![flow];
    while let Some(flow) = pending.pop() {
        match flow {
            OriginFlowTree::Callable {
                knowledge: OriginKnowledgeState::Closed(candidates),
                ..
            } => {
                for origins in candidates.values() {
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
                knowledge: OriginKnowledgeState::NoFlowYet | OriginKnowledgeState::Open,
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
    let merged = match slot.as_ref() {
        Some(existing) => join_origin_flows_exact(existing, &incoming, budget)?,
        None => incoming,
    };
    if slot.as_ref() == Some(&merged) {
        return Ok(false);
    }
    budget.memberships(origin_memberships(&merged)?)?;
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
    let state = states
        .get_mut(&child_path)
        .ok_or(I2bOriginError::MissingOccurrenceState)?;
    if merge_origin_slot(&mut state.input, incoming, budget)? {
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
    candidate_source_flow(module, definition, node)
        .map(|shape| OriginFlowTree::from_predecessor_shape(&shape))
        .map_err(|_| I2bOriginError::PredecessorReplayFailure)
}

fn open_target_shape(
    module: &MonoCatModule,
    node: MonoCatId,
) -> Result<OriginFlowTree, I2bOriginError> {
    candidate_target_flow(module, node)
        .map(|shape| OriginFlowTree::from_predecessor_shape(&shape))
        .map_err(|_| I2bOriginError::PredecessorReplayFailure)
}

fn child_path(path: &[u16], ordinal: usize) -> Result<Vec<u16>, I2bOriginError> {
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

fn validate_occurrence_index(
    topology: &CallableTopology,
    occurrences: &BTreeMap<(DefId, MonoCatId), Vec<Box<[u16]>>>,
) -> Result<(), I2bOriginError> {
    for ((owner, node), paths) in occurrences {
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

fn replay_raw_origins(
    module: &MonoCatModule,
    topology: &CallableTopology,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bOriginBudget,
    order: TraversalOrder,
    include_ordinary: bool,
) -> Result<RawOriginReplays, I2bOriginError> {
    let occurrence_paths =
        collect_occurrence_paths(module).map_err(|_| I2bOriginError::PredecessorReplayFailure)?;
    validate_occurrence_index(topology, &occurrence_paths)?;
    let mut invocations = BTreeMap::<(DefId, Vec<u16>), RawOriginInvocation>::new();
    let mut ordinary = BTreeMap::<(DefId, Vec<u16>), RawOrdinaryOriginInvocation>::new();

    for definition in ordered(module.definitions.keys().collect(), order) {
        let data = &module.definitions[definition];
        let mut node_by_path = BTreeMap::<Vec<u16>, MonoCatId>::new();
        for ((owner, node), paths) in &occurrence_paths {
            if *owner != definition {
                continue;
            }
            for path in paths {
                budget.coordinate()?;
                // Charge the complete indexed path corpus once. The replay's
                // maps and worklist may hold constant-factor copies of these
                // already bounded coordinates, but no uncharged longer path
                // can enter the replay.
                budget.path_ordinals(path.len())?;
                if node_by_path.insert(path.to_vec(), *node).is_some() {
                    return Err(I2bOriginError::MissingOccurrenceState);
                }
            }
        }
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
                topology.call_at(definition, *node).is_some_and(|call| {
                    matches!(
                        topology.call_sites()[call].edge,
                        CallableEdge::Indirect { .. }
                    )
                })
            });
        if !has_traversal && !has_ordinary {
            continue;
        }
        let root_path = Vec::new();
        let root_input = open_source_shape(module, definition, data.root)?;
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
        merge_origin_slot(
            &mut states
                .get_mut(&root_path)
                .ok_or(I2bOriginError::MissingOccurrenceState)?
                .input,
            root_input,
            budget,
        )?;
        let mut pending = VecDeque::from([root_path]);

        while let Some(path) = match order {
            TraversalOrder::Forward => pending.pop_front(),
            TraversalOrder::Reverse => pending.pop_back(),
        } {
            budget.work()?;
            let node = *node_by_path
                .get(&path)
                .ok_or(I2bOriginError::MissingOccurrenceState)?;
            let Some(input) = states.get(&path).and_then(|state| state.input.clone()) else {
                continue;
            };

            macro_rules! assign {
                ($ordinal:expr, $incoming:expr) => {{
                    let child = child_path(&path, $ordinal)?;
                    assign_origin_input(&mut states, &mut pending, budget, child, $incoming)?;
                }};
            }

            let output = if let Some((protocol, helper, origins)) =
                construction_origins(topology, shadow, definition, node, &path, session, budget)?
            {
                Some(OriginFlowTree::closed(protocol, helper, origins)?)
            } else {
                match module
                    .graph
                    .nodes
                    .get(node)
                    .ok_or(I2bOriginError::MissingOccurrenceState)?
                {
                    MonoCatNode::CatIdentity => Some(input.clone()),
                    MonoCatNode::CatCompose { .. } => {
                        let inner = child_path(&path, 1)?;
                        assign_origin_input(
                            &mut states,
                            &mut pending,
                            budget,
                            inner.clone(),
                            input.clone(),
                        )?;
                        if let Some(inner_output) =
                            states.get(&inner).and_then(|state| state.output.clone())
                        {
                            let outer = child_path(&path, 0)?;
                            assign_origin_input(
                                &mut states,
                                &mut pending,
                                budget,
                                outer.clone(),
                                inner_output,
                            )?;
                            states.get(&outer).and_then(|state| state.output.clone())
                        } else {
                            None
                        }
                    }
                    MonoCatNode::CatFanout { .. } => {
                        let left = child_path(&path, 0)?;
                        let right = child_path(&path, 1)?;
                        assign_origin_input(
                            &mut states,
                            &mut pending,
                            budget,
                            left.clone(),
                            input.clone(),
                        )?;
                        assign_origin_input(
                            &mut states,
                            &mut pending,
                            budget,
                            right.clone(),
                            input.clone(),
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
                        let mut target = open_target_shape(module, node)?;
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
                        let left = child_path(&path, 0)?;
                        let right = child_path(&path, 1)?;
                        assign_origin_input(
                            &mut states,
                            &mut pending,
                            budget,
                            left.clone(),
                            left_input.clone(),
                        )?;
                        assign_origin_input(
                            &mut states,
                            &mut pending,
                            budget,
                            right.clone(),
                            right_input.clone(),
                        )?;
                        match (
                            states.get(&left).and_then(|state| state.output.clone()),
                            states.get(&right).and_then(|state| state.output.clone()),
                        ) {
                            (Some(left), Some(right)) => {
                                Some(join_origin_flows_exact(&left, &right, budget)?)
                            }
                            _ => None,
                        }
                    }
                    MonoCatNode::CatSelect { .. } | MonoCatNode::CatIf { .. } => {
                        assign!(0, input.clone());
                        let then_path = child_path(&path, 1)?;
                        let else_path = child_path(&path, 2)?;
                        assign_origin_input(
                            &mut states,
                            &mut pending,
                            budget,
                            then_path.clone(),
                            input.clone(),
                        )?;
                        assign_origin_input(
                            &mut states,
                            &mut pending,
                            budget,
                            else_path.clone(),
                            input.clone(),
                        )?;
                        match (
                            states
                                .get(&then_path)
                                .and_then(|state| state.output.clone()),
                            states
                                .get(&else_path)
                                .and_then(|state| state.output.clone()),
                        ) {
                            (Some(left), Some(right)) => {
                                Some(join_origin_flows_exact(&left, &right, budget)?)
                            }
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
                        Some(open_target_shape(module, node)?)
                    }
                    MonoCatNode::CatPrimitive { .. } | MonoCatNode::CatConstant(_) => {
                        Some(open_target_shape(module, node)?)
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
                    MonoCatNode::CatEval { arguments, .. } => {
                        let closure_path = child_path(&path, 0)?;
                        assign_origin_input(
                            &mut states,
                            &mut pending,
                            budget,
                            closure_path.clone(),
                            input.clone(),
                        )?;
                        for index in 0..arguments.len() {
                            assign!(index + 1, input.clone());
                        }
                        if include_ordinary {
                            let call = topology
                                .call_at(definition, node)
                                .ok_or(I2bOriginError::MissingOrdinaryCallSite)?;
                            if let CallableEdge::Indirect { protocol, .. } =
                                &topology.call_sites()[call].edge
                            {
                                let Some(closure_output) = states
                                    .get(&closure_path)
                                    .and_then(|state| state.output.as_ref())
                                else {
                                    continue;
                                };
                                let OriginFlowTree::Callable {
                                    protocol: actual_protocol,
                                    knowledge,
                                } = closure_output
                                else {
                                    return Err(I2bOriginError::CandidateFlowShapeMismatch);
                                };
                                if actual_protocol != protocol {
                                    return Err(
                                        I2bOriginError::OrdinaryCandidateFlowProtocolMismatch,
                                    );
                                }
                                ordinary.insert(
                                    (definition, path.clone()),
                                    RawOrdinaryOriginInvocation {
                                        owner_definition: definition,
                                        structural_occurrence: path.clone().into_boxed_slice(),
                                        callable_protocol: *protocol,
                                        candidates: knowledge.clone(),
                                    },
                                );
                                budget.path_ordinals(path.len())?;
                            }
                        }
                        // Call results carry no exact returned-origin contract
                        // in current CM, so every callable leaf remains Open.
                        Some(open_target_shape(module, node)?)
                    }
                    MonoCatNode::CatApplyStatic { .. } => {
                        assign!(0, input.clone());
                        Some(open_target_shape(module, node)?)
                    }
                    MonoCatNode::CatTailRec { .. } => Some(open_target_shape(module, node)?),
                    MonoCatNode::CatIterate {
                        capture_components, ..
                    } => {
                        let step_input = input
                            .open_flattened_product_suffix(usize::from(*capture_components))?;
                        assign!(0, step_input);
                        Some(open_target_shape(module, node)?)
                    }
                    MonoCatNode::CatCaptureAccess { capture_index, .. } => {
                        let environment = child_path(&path, 0)?;
                        assign_origin_input(
                            &mut states,
                            &mut pending,
                            budget,
                            environment.clone(),
                            input.clone(),
                        )?;
                        states
                            .get(&environment)
                            .and_then(|state| state.output.as_ref())
                            .and_then(OriginFlowTree::product_fields)
                            .and_then(|fields| fields.get(*capture_index))
                            .cloned()
                    }
                    MonoCatNode::Drop { cascade, .. } => {
                        assign!(0, input.clone());
                        if cascade.is_some() {
                            assign!(1, input.clone());
                        }
                        Some(open_target_shape(module, node)?)
                    }
                    MonoCatNode::RcInc { cascade, .. } => {
                        let value = child_path(&path, 0)?;
                        assign_origin_input(
                            &mut states,
                            &mut pending,
                            budget,
                            value.clone(),
                            input.clone(),
                        )?;
                        if cascade.is_some() {
                            assign!(1, input.clone());
                        }
                        states.get(&value).and_then(|state| state.output.clone())
                    }
                    MonoCatNode::Metadata { .. } => {
                        let target = child_path(&path, 0)?;
                        assign_origin_input(
                            &mut states,
                            &mut pending,
                            budget,
                            target.clone(),
                            input.clone(),
                        )?;
                        states.get(&target).and_then(|state| state.output.clone())
                    }
                }
            };

            if let Some(output) = output {
                let changed = merge_origin_slot(
                    &mut states
                        .get_mut(&path)
                        .ok_or(I2bOriginError::MissingOccurrenceState)?
                        .output,
                    output,
                    budget,
                )?;
                if changed && !path.is_empty() {
                    pending.push_back(path[..path.len() - 1].to_vec());
                }
            }
        }
    }
    Ok(RawOriginReplays {
        traversals: invocations.into_values().collect(),
        ordinary: ordinary.into_values().collect(),
    })
}

fn finalize_invocation(
    raw: RawOriginInvocation,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bOriginBudget,
) -> Result<OriginAwareTraversalInvocationV1, I2bOriginError> {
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
    let primitive_tag = traversal_primitive_tag(raw.primitive)?;
    let candidates = match raw.candidates {
        OriginKnowledgeState::NoFlowYet => {
            return Err(I2bOriginError::EmptyClosedCandidateOriginSet);
        }
        OriginKnowledgeState::Open => OriginAwareCandidateKnowledgeV1::Open,
        OriginKnowledgeState::Closed(candidates) => {
            if candidates.is_empty() {
                return Err(I2bOriginError::EmptyClosedCandidateOriginSet);
            }
            let mut ordered = candidates.into_iter().collect::<Vec<_>>();
            ordered.sort_by(|(left, _), (right, _)| {
                shadow.owners[left]
                    .canonical_bytes()
                    .cmp(shadow.owners[right].canonical_bytes())
            });
            let mut arms = Vec::with_capacity(ordered.len());
            for (ordinal, (definition, origins)) in ordered.into_iter().enumerate() {
                if origins.is_empty() {
                    return Err(I2bOriginError::EmptyClosedCandidateOriginSet);
                }
                if origins.len() > budget.limits.origins_per_candidate {
                    return Err(I2bOriginError::ResourceLimitExceeded {
                        resource: "origins per candidate",
                        limit: budget.limits.origins_per_candidate,
                    });
                }
                let ordinal =
                    u32::try_from(ordinal).map_err(|_| I2bOriginError::CanonicalLengthOverflow)?;
                let candidate = shadow
                    .owners
                    .get(&definition)
                    .ok_or(I2bOriginError::MissingConstructionOrigin)?
                    .clone();
                let mut occurrence_payload = Vec::new();
                write_bytes(&mut occurrence_payload, owner.canonical_bytes())?;
                write_path(&mut occurrence_payload, &raw.structural_occurrence)?;
                occurrence_payload.push(primitive_tag);
                write_path(&mut occurrence_payload, &raw.callback_component_path)?;
                occurrence_payload.extend_from_slice(&ordinal.to_le_bytes());
                budget.canonical_bytes(
                    StableCallableFlowOccurrenceIdentityV1::DOMAIN.len() + occurrence_payload.len(),
                )?;
                let occurrence =
                    StableCallableFlowOccurrenceIdentityV1::mint(session, occurrence_payload)?;

                let mut origins = origins.into_iter().collect::<Vec<_>>();
                origins.sort_by(|left, right| {
                    left.identity()
                        .canonical_bytes()
                        .cmp(right.identity().canonical_bytes())
                });
                let mut seen = BTreeSet::new();
                for origin in &origins {
                    origin.identity().validate()?;
                    if !seen.insert(origin.identity().canonical_bytes().to_vec()) {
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
                }
                let mut origin_set_payload = Vec::new();
                write_bytes(&mut origin_set_payload, occurrence.canonical_bytes())?;
                write_bytes(&mut origin_set_payload, candidate.canonical_bytes())?;
                write_len(&mut origin_set_payload, origins.len())?;
                for origin in &origins {
                    write_bytes(&mut origin_set_payload, origin.identity().canonical_bytes())?;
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
    write_bytes(&mut payload, owner.canonical_bytes())?;
    write_path(&mut payload, &raw.structural_occurrence)?;
    payload.push(primitive_tag);
    write_path(&mut payload, &raw.callback_component_path)?;
    write_bytes(&mut payload, semantic.canonical_bytes())?;
    match &candidates {
        OriginAwareCandidateKnowledgeV1::Open => payload.push(1),
        OriginAwareCandidateKnowledgeV1::Closed { arms } => {
            payload.push(2);
            write_len(&mut payload, arms.len())?;
            for arm in arms.iter() {
                write_bytes(&mut payload, arm.identity.canonical_bytes())?;
            }
        }
    }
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
        identity,
    })
}

fn direct_declaration_bytes(
    definition: &StableCallableOwnerDefinitionIdentityV5,
) -> Result<Vec<u8>, I2bOriginError> {
    let mut session = I1Session::new(I1Limits::default());
    let producer = producer_identity(&mut session, GeneratedCallableRuleV1::DirectDefinition)?;
    let mut payload = vec![1];
    write_bytes(&mut payload, definition.canonical_bytes())?;
    write_bytes(&mut payload, producer.canonical_bytes())?;
    Ok(
        StableCallableProtocolDeclarationIdentity::mint(&mut session, payload)?
            .canonical_bytes()
            .to_vec(),
    )
}

fn declarations_for_candidates(
    shadow: &ShadowCallableUsageAuthorityV1,
    local: CallableEntrySignatureId,
    candidates: &OriginAwareCandidateKnowledgeV1,
) -> Result<Box<[StableCallableProtocolDeclarationIdentity]>, I2bOriginError> {
    let OriginAwareCandidateKnowledgeV1::Closed { arms } = candidates else {
        return Ok(Box::new([]));
    };
    let mut declarations = Vec::new();
    for arm in arms.iter() {
        for origin in arm.origins.iter() {
            let declaration = match origin {
                CallableCandidateOriginV1::DirectDefinition { definition, .. } => {
                    let expected = direct_declaration_bytes(definition)?;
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
    let candidates = match raw.candidates {
        OriginKnowledgeState::NoFlowYet => {
            return Err(I2bOriginError::EmptyClosedCandidateOriginSet);
        }
        OriginKnowledgeState::Open => OriginAwareCandidateKnowledgeV1::Open,
        OriginKnowledgeState::Closed(candidates) => {
            if candidates.is_empty() {
                return Err(I2bOriginError::EmptyClosedCandidateOriginSet);
            }
            let mut ordered = candidates.into_iter().collect::<Vec<_>>();
            ordered.sort_by(|(left, _), (right, _)| {
                shadow.owners[left]
                    .canonical_bytes()
                    .cmp(shadow.owners[right].canonical_bytes())
            });
            let mut arms = Vec::with_capacity(ordered.len());
            for (ordinal, (definition, origins)) in ordered.into_iter().enumerate() {
                if origins.is_empty() {
                    return Err(I2bOriginError::EmptyClosedCandidateOriginSet);
                }
                if origins.len() > budget.limits.origins_per_candidate {
                    return Err(I2bOriginError::ResourceLimitExceeded {
                        resource: "origins per candidate",
                        limit: budget.limits.origins_per_candidate,
                    });
                }
                let ordinal =
                    u32::try_from(ordinal).map_err(|_| I2bOriginError::CanonicalLengthOverflow)?;
                let candidate = shadow
                    .owners
                    .get(&definition)
                    .ok_or(I2bOriginError::MissingConstructionOrigin)?
                    .clone();
                let mut occurrence_payload = Vec::new();
                write_bytes(&mut occurrence_payload, owner.canonical_bytes())?;
                write_path(&mut occurrence_payload, &raw.structural_occurrence)?;
                occurrence_payload.push(0x80);
                occurrence_payload.extend_from_slice(&ordinal.to_le_bytes());
                budget.canonical_bytes(
                    StableCallableFlowOccurrenceIdentityV1::DOMAIN.len() + occurrence_payload.len(),
                )?;
                let occurrence =
                    StableCallableFlowOccurrenceIdentityV1::mint(session, occurrence_payload)?;

                let mut origins = origins.into_iter().collect::<Vec<_>>();
                origins.sort_by(|left, right| {
                    left.identity()
                        .canonical_bytes()
                        .cmp(right.identity().canonical_bytes())
                });
                let mut previous = None::<&[u8]>;
                for origin in &origins {
                    origin.identity().validate()?;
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
                write_bytes(&mut origin_set_payload, occurrence.canonical_bytes())?;
                write_bytes(&mut origin_set_payload, candidate.canonical_bytes())?;
                write_len(&mut origin_set_payload, origins.len())?;
                for origin in &origins {
                    write_bytes(&mut origin_set_payload, origin.identity().canonical_bytes())?;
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
    let candidate_origin_declarations =
        declarations_for_candidates(shadow, raw.callable_protocol, &candidates)?;

    let mut payload = Vec::new();
    write_bytes(&mut payload, owner.canonical_bytes())?;
    write_path(&mut payload, &raw.structural_occurrence)?;
    payload.push(protocol_use_declaration.tag());
    write_len(&mut payload, candidate_origin_declarations.len())?;
    for declaration in candidate_origin_declarations.iter() {
        write_bytes(&mut payload, declaration.canonical_bytes())?;
    }
    write_bytes(&mut payload, semantic.canonical_bytes())?;
    match &candidates {
        OriginAwareCandidateKnowledgeV1::Open => payload.push(1),
        OriginAwareCandidateKnowledgeV1::Closed { arms } => {
            payload.push(2);
            write_len(&mut payload, arms.len())?;
            for arm in arms.iter() {
                write_bytes(&mut payload, arm.identity.canonical_bytes())?;
            }
        }
    }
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
        identity,
    })
}

pub(super) fn compare_v4_projection(
    topology: &CallableTopology,
    shadow: &ShadowCallableUsageAuthorityV1,
    replay: &[OriginAwareTraversalInvocationV1],
) -> Result<(), I2bOriginError> {
    if topology.traversal_invocations().len() != replay.len() {
        return Err(I2bOriginError::V4ProjectionMismatch);
    }
    for invocation in replay {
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
    let mut identities = invocations
        .iter()
        .map(|invocation| invocation.identity.canonical_bytes().to_vec())
        .collect::<Vec<_>>();
    identities.sort();
    let mut payload = Vec::new();
    write_len(&mut payload, identities.len())?;
    for identity in identities {
        write_bytes(&mut payload, &identity)?;
    }
    Ok(payload)
}

fn ordinary_call_for_occurrence<'a>(
    topology: &'a CallableTopology,
    invocation: &OriginAwareOrdinaryInvocationV1,
) -> Result<&'a CallableCallSite, I2bOriginError> {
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
        let call = ordinary_call_for_occurrence(topology, invocation)?;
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
        if semantic.canonical_bytes() != invocation.semantic_protocol.canonical_bytes() {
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
            || declarations_for_candidates(shadow, *protocol, &invocation.candidates)?
                != invocation.candidate_origin_declarations
        {
            return Err(I2bOriginError::V4ProjectionMismatch);
        }
    }
    Ok(())
}

fn canonical_ordinary_replay_payload(
    invocations: &[OriginAwareOrdinaryInvocationV1],
) -> Result<Vec<u8>, I2bOriginError> {
    let mut identities = invocations
        .iter()
        .map(|invocation| invocation.identity.canonical_bytes().to_vec())
        .collect::<Vec<_>>();
    identities.sort();
    let mut payload = Vec::new();
    write_len(&mut payload, identities.len())?;
    for identity in identities {
        write_bytes(&mut payload, &identity)?;
    }
    Ok(payload)
}

fn derive_native_origin_replay_with_order(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    limits: I2bOriginLimits,
    order: TraversalOrder,
) -> Result<PrivateCandidateOriginReplayV1, I2bOriginError> {
    let topology = module
        .callable_topology
        .as_ref()
        .ok_or(I2bOriginError::MissingTopology)?;
    let mut identity_session = I1Session::new(I1Limits::default());
    let mut budget = I2bOriginBudget::new(limits);
    let raw = replay_raw_origins(
        module,
        topology,
        shadow,
        &mut identity_session,
        &mut budget,
        order,
        false,
    )?;
    let mut invocations = raw
        .traversals
        .into_iter()
        .map(|invocation| {
            finalize_invocation(invocation, shadow, &mut identity_session, &mut budget)
        })
        .collect::<Result<Vec<_>, _>>()?;
    invocations.sort_by(|left, right| {
        left.identity
            .canonical_bytes()
            .cmp(right.identity.canonical_bytes())
    });
    let payload = canonical_replay_payload(&invocations)?;
    budget.canonical_bytes(StableCandidateOriginReplayIdentityV1::DOMAIN.len() + payload.len())?;
    let root = StableCandidateOriginReplayIdentityV1::mint(&mut identity_session, payload)?;
    Ok(PrivateCandidateOriginReplayV1 {
        invocations: invocations.into_boxed_slice(),
        root,
        readiness: budget.counters,
    })
}

fn derive_origin_replay_with_order(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    limits: I2bOriginLimits,
    order: TraversalOrder,
) -> Result<PrivateCandidateOriginReplayV1, I2bOriginError> {
    // Seal the complete V5-safe replay before consulting V4 candidate
    // knowledge.  V4 is a terminal regression oracle only: neither its
    // candidate ordinals nor its canonical definition bytes can participate
    // in occurrence, origin-set, invocation, or replay-root identity.
    let replay = derive_native_origin_replay_with_order(module, shadow, limits, order)?;
    let topology = module
        .callable_topology
        .as_ref()
        .ok_or(I2bOriginError::MissingTopology)?;
    compare_v4_projection(topology, shadow, &replay.invocations)?;
    Ok(replay)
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
    derive_origin_replay_with_order(
        module,
        shadow,
        I2bOriginLimits::default(),
        TraversalOrder::Forward,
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
    let reconstructed = derive_origin_replay_with_order(
        module,
        shadow,
        I2bOriginLimits::default(),
        TraversalOrder::Reverse,
    )?;
    if stored.invocations != reconstructed.invocations
        || stored.root != reconstructed.root
        || canonical_replay_payload(&stored.invocations)?
            != canonical_replay_payload(&reconstructed.invocations)?
    {
        return Err(I2bOriginError::ReconstructionMismatch);
    }
    stored.root.validate()?;
    for invocation in &stored.invocations {
        let semantic = shadow
            .semantic
            .protocols
            .get(&invocation.local_protocol)
            .ok_or(I2bOriginError::CandidateFlowProtocolMismatch)?;
        if semantic.canonical_bytes() != invocation.semantic_protocol.canonical_bytes() {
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
    let reconstructed = derive_native_origin_replay_with_order(
        module,
        shadow,
        I2bOriginLimits::default(),
        TraversalOrder::Reverse,
    )?;
    if stored.invocations != reconstructed.invocations
        || stored.root != reconstructed.root
        || canonical_replay_payload(&stored.invocations)?
            != canonical_replay_payload(&reconstructed.invocations)?
    {
        return Err(I2bOriginError::ReconstructionMismatch);
    }
    stored.root.validate()?;
    for invocation in &stored.invocations {
        let semantic = shadow
            .semantic
            .protocols
            .get(&invocation.local_protocol)
            .ok_or(I2bOriginError::CandidateFlowProtocolMismatch)?;
        if semantic.canonical_bytes() != invocation.semantic_protocol.canonical_bytes() {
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
    let topology = module
        .callable_topology
        .as_ref()
        .ok_or(I2bOriginError::MissingTopology)?;
    let mut identity_session = I1Session::new(I1Limits::default());
    let mut budget = I2bOriginBudget::new(limits);
    let raw = replay_raw_origins(
        module,
        topology,
        shadow,
        &mut identity_session,
        &mut budget,
        order,
        true,
    )?;
    let mut invocations = raw
        .ordinary
        .into_iter()
        .map(|invocation| {
            finalize_ordinary_invocation(invocation, shadow, &mut identity_session, &mut budget)
        })
        .collect::<Result<Vec<_>, _>>()?;
    invocations.sort_by(|left, right| {
        left.identity
            .canonical_bytes()
            .cmp(right.identity.canonical_bytes())
    });
    let payload = canonical_ordinary_replay_payload(&invocations)?;
    budget.canonical_bytes(StableOrdinaryOriginReplayIdentityV1::DOMAIN.len() + payload.len())?;
    let root = StableOrdinaryOriginReplayIdentityV1::mint(&mut identity_session, payload)?;
    Ok(PrivateOrdinaryOriginReplayV1 {
        invocations: invocations.into_boxed_slice(),
        root,
        readiness: budget.counters,
    })
}

fn derive_ordinary_origin_replay_with_order(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    limits: I2bOriginLimits,
    order: TraversalOrder,
) -> Result<PrivateOrdinaryOriginReplayV1, I2bOriginError> {
    // Seal the complete ordinary V5 replay before consulting legacy V4.
    // Candidate declarations remain plural provenance evidence and cannot be
    // promoted to the singular use-site declaration by this adapter.
    let replay = derive_native_ordinary_origin_replay_with_order(module, shadow, limits, order)?;
    let topology = module
        .callable_topology
        .as_ref()
        .ok_or(I2bOriginError::MissingTopology)?;
    compare_ordinary_v4_projection(topology, shadow, &replay.invocations)?;
    Ok(replay)
}

pub(super) fn derive_ordinary_origin_replay(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
) -> Result<PrivateOrdinaryOriginReplayV1, I2bOriginError> {
    derive_ordinary_origin_replay_with_order(
        module,
        shadow,
        I2bOriginLimits::default(),
        TraversalOrder::Forward,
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
    let reconstructed = derive_ordinary_origin_replay_with_order(
        module,
        shadow,
        I2bOriginLimits::default(),
        TraversalOrder::Reverse,
    )?;
    if stored.invocations != reconstructed.invocations
        || stored.root != reconstructed.root
        || canonical_ordinary_replay_payload(&stored.invocations)?
            != canonical_ordinary_replay_payload(&reconstructed.invocations)?
    {
        return Err(I2bOriginError::ReconstructionMismatch);
    }
    stored.root.validate()?;
    for invocation in &stored.invocations {
        let semantic = shadow
            .semantic
            .protocols
            .get(&invocation.local_protocol)
            .ok_or(I2bOriginError::OrdinaryCandidateFlowProtocolMismatch)?;
        if semantic.canonical_bytes() != invocation.semantic_protocol.canonical_bytes() {
            return Err(I2bOriginError::OrdinaryCandidateFlowProtocolMismatch);
        }
        invocation.identity.validate()?;
        for declaration in invocation.candidate_origin_declarations.iter() {
            declaration.validate()?;
        }
        invocation.semantic_protocol.validate()?;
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
    let reconstructed = derive_native_ordinary_origin_replay_with_order(
        module,
        shadow,
        I2bOriginLimits::default(),
        TraversalOrder::Reverse,
    )?;
    if stored.invocations != reconstructed.invocations
        || stored.root != reconstructed.root
        || canonical_ordinary_replay_payload(&stored.invocations)?
            != canonical_ordinary_replay_payload(&reconstructed.invocations)?
    {
        return Err(I2bOriginError::ReconstructionMismatch);
    }
    stored.root.validate()?;
    for invocation in &stored.invocations {
        let semantic = shadow
            .semantic
            .protocols
            .get(&invocation.local_protocol)
            .ok_or(I2bOriginError::OrdinaryCandidateFlowProtocolMismatch)?;
        if semantic.canonical_bytes() != invocation.semantic_protocol.canonical_bytes() {
            return Err(I2bOriginError::OrdinaryCandidateFlowProtocolMismatch);
        }
        invocation.identity.validate()?;
        for declaration in invocation.candidate_origin_declarations.iter() {
            declaration.validate()?;
        }
        invocation.semantic_protocol.validate()?;
    }
    Ok(())
}
