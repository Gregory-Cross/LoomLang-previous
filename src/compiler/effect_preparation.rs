//! EA-3P-A authority for explicit open-call operational contracts.
//!
//! This module is deliberately crate-private. It establishes canonical EA-1
//! interpretation identities and validates operational summaries, but it does
//! not resolve a program, select an EA-2 route, or publish an audited artifact.

use crate::compiler::effect_audit::{
    EffectAudit, LocalNodeSemanticsRule, LocalOperationalFacts, OperationalComposition,
    OperationalSummary, OrderedFailureExpr, RecoverableFailureIdentity, ResourceObservation,
    ResourceObservationExpr, SemanticEffectExpr, SemanticEffectIdentity, Totality,
};
use crate::compiler::effect_scc::{
    CanonicalCallEdgeKind, CanonicalSccOperationalAuthorityV2, CanonicalTraversalKind,
    OpenDependencyKind, OperationalSccAuthorityError, OperationalSccAuthorityLimits,
    OperationalSccId,
};
use crate::compiler::effect_structure::{
    OperationalOccurrenceKey, OperationalStructureExpr, StructuralEffectAudit,
    StructuralOperationalError, StructuralOperationalLimits, StructuralOperationalProgram,
    TraversalStructure,
};
use crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram;
use crate::pcg::callable_topology::{
    CallableCandidateKnowledge, CallableIteration, CallableTopology, CallableTopologyFingerprint,
    CallableTraversalInvocation, CanonicalCallableProtocolIdentity, CanonicalDefinitionIdentity,
};
use crate::pcg::ids::{CallableEntrySignatureId, CallableIterationId, MonoCatId};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;
use cranelift_entity::EntityRef;
use std::collections::{BTreeMap, BTreeSet};

#[path = "effect_control.rs"]
pub(super) mod effect_control;

#[path = "effect_private_v5_kernel.rs"]
pub(crate) mod private_v5_kernel;

const PRIMITIVE_REGISTRY_DOMAIN: &[u8] = b"loom.effect-audit.ea1.primitive-registry.v1";
const NODE_PROFILE_DOMAIN: &[u8] = b"loom.effect-audit.ea1.node-profile.v1";
const SUMMARY_SCHEMA_DOMAIN: &[u8] = b"loom.effect-audit.operational-summary-schema.v1";
const CLAIM_ORIGIN_SCHEMA_DOMAIN: &[u8] = b"loom.effect-audit.bound-claim-origin-schema.v1";
const SUMMARY_SCHEMA_PAYLOAD: &[u8] =
    b"exact-tree-order;recursive-schema;explicit-no-recursive-scc";
const CLAIM_ORIGIN_SCHEMA_PAYLOAD: &[u8] =
    b"declared;verified-certificate;trusted-primitive;imported-verified;admission";
const CLAIM_ORIGIN_DOMAIN: &[u8] = b"loom.effect-audit.bound-claim-origin.v1";
const SEALED_BOUNDS_DOMAIN: &[u8] = b"loom.effect-audit.topology-bound-contracts.v1";
const IDENTITY_VERSION: u16 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct OperationalAuthorityFingerprint([u64; 4]);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrimitiveOperationalRegistryIdentity {
    canonical_bytes: Box<[u8]>,
    fingerprint: OperationalAuthorityFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LocalNodeSemanticsProfileIdentity {
    canonical_bytes: Box<[u8]>,
    fingerprint: OperationalAuthorityFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OperationalSummarySchemaIdentity {
    canonical_bytes: Box<[u8]>,
    fingerprint: OperationalAuthorityFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OperationalBoundClaimOriginSchemaIdentity {
    canonical_bytes: Box<[u8]>,
    fingerprint: OperationalAuthorityFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OperationalBoundClaimOriginKind {
    DeclaredProtocolContract,
    VerifiedCertificate,
    TrustedPrimitiveContract(PrimitiveId),
    ImportedVerifiedContract,
    ExplicitAdmission,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OperationalBoundClaimOrigin {
    kind: OperationalBoundClaimOriginKind,
    canonical_bytes: Box<[u8]>,
    fingerprint: OperationalAuthorityFingerprint,
    related_protocol: CanonicalCallableProtocolIdentity,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct TopologyBoundProtocolRef {
    local: CallableEntrySignatureId,
    canonical: CanonicalCallableProtocolIdentity,
    topology_ordinal: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TopologyBoundOperationalBoundId(u32);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TopologyBoundOperationalBoundRecord {
    protocol: TopologyBoundProtocolRef,
    contract: CanonicalOperationalSummary,
    origin: OperationalBoundClaimOrigin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OperationalBoundProfileIdentity {
    ExactOrMaximalUnknownV1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EffectAuditPreparationBudgets {
    pub expression: OperationalEncodingLimits,
    pub max_origin_bytes: usize,
    pub max_records: usize,
    pub max_aggregate_canonical_bytes: usize,
    pub max_lookup_work: usize,
    pub max_imported_bytes: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ea3pControlPreparationBudgets {
    pub structural: StructuralOperationalLimits,
    pub scc: OperationalSccAuthorityLimits,
    pub max_control_inventory_entries: usize,
    pub max_inventory_path_ordinals: usize,
    pub max_traversal_relation_work: usize,
    pub max_iteration_relation_work: usize,
    pub max_candidate_arm_relation_work: usize,
    pub max_scc_witness_bytes: usize,
    pub max_aggregate_preparation_work: usize,
}

impl Default for Ea3pControlPreparationBudgets {
    fn default() -> Self {
        Self {
            structural: StructuralOperationalLimits::default(),
            scc: OperationalSccAuthorityLimits::default(),
            max_control_inventory_entries: 65_536,
            max_inventory_path_ordinals: 4 * 65_536,
            max_traversal_relation_work: 262_144,
            max_iteration_relation_work: 262_144,
            max_candidate_arm_relation_work: 262_144,
            max_scc_witness_bytes: 64 * 1024 * 1024,
            max_aggregate_preparation_work: 2_293_760,
        }
    }
}

impl Default for EffectAuditPreparationBudgets {
    fn default() -> Self {
        Self {
            expression: OperationalEncodingLimits::default(),
            max_origin_bytes: 4_096,
            max_records: 4_096,
            max_aggregate_canonical_bytes: 4 << 20,
            max_lookup_work: 16_384,
            max_imported_bytes: 8 << 20,
        }
    }
}

pub(crate) struct EffectAuditPreparationSession {
    source: CallableMaterializedMonoCatProgram,
    ea1: SealedEa1LocalOperationalSemanticsAuthority,
    summary_schema: OperationalSummarySchemaIdentity,
    origin_schema: OperationalBoundClaimOriginSchemaIdentity,
    profile: OperationalBoundProfileIdentity,
    budgets: EffectAuditPreparationBudgets,
    #[cfg(test)]
    g2_meter: u64,
    staged_records: Vec<TopologyBoundOperationalBoundRecord>,
    failed_explicit_attempts: BTreeSet<u32>,
    sealed: Option<SealedTopologyBoundOperationalContracts>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Ea2OccurrenceRef {
    occurrence: OperationalOccurrenceKey,
    node: MonoCatId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PreparedTraversalKind {
    OptionMap,
    VectorMap,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum PreparedTraversalArmResolution {
    Internal {
        edge_ordinal: u32,
        target_scc: OperationalSccId,
        target_member: u32,
    },
    External {
        edge_ordinal: u32,
        target_scc: OperationalSccId,
        target: CanonicalDefinitionIdentity,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PreparedTraversalArm {
    ordinal: u32,
    candidate: CanonicalDefinitionIdentity,
    resolution: PreparedTraversalArmResolution,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum PreparedTraversalDisposition {
    Closed(Box<[PreparedTraversalArm]>),
    Open { dependency_ordinal: u32 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PreparedTraversalOccurrence {
    occurrence: Ea2OccurrenceRef,
    traversal_site_ordinal: u32,
    kind: PreparedTraversalKind,
    callback_component_path: Box<[u16]>,
    protocol: TopologyBoundProtocolRef,
    source_scc: OperationalSccId,
    source_member: u32,
    disposition: PreparedTraversalDisposition,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PreparedIterationOccurrence {
    occurrence: Ea2OccurrenceRef,
    iteration: CallableIterationId,
    step: Ea2OccurrenceRef,
    relative_step_path: Box<[u16]>,
    capture_components: u16,
}

#[derive(Debug)]
struct CompleteControlInventory {
    traversals: Box<[PreparedTraversalOccurrence]>,
    iterations: Box<[PreparedIterationOccurrence]>,
    retained_path_ordinals: usize,
}

#[derive(Debug)]
struct Ea3pStructuralAuthority {
    program: StructuralOperationalProgram,
    ea1: SealedEa1LocalOperationalSemanticsAuthority,
    source_topology_bytes: Box<[u8]>,
    source_topology_fingerprint: CallableTopologyFingerprint,
}

#[derive(Debug)]
struct Ea3pPreparedCommon {
    source: CallableMaterializedMonoCatProgram,
    structural: Ea3pStructuralAuthority,
    scc: CanonicalSccOperationalAuthorityV2,
    bounds: SealedTopologyBoundOperationalContracts,
}

/// Unforgeable publication witness for the complete, bidirectionally checked
/// absence of traversal and Iterate authority. Empty containers alone are not
/// sufficient to construct this value.
#[derive(Debug)]
struct ControlFreedomWitness {
    ea2_traversals: usize,
    ea2_iterations: usize,
    w1_traversals: usize,
    w1_iterations: usize,
    ea3b_traversal_internal: usize,
    ea3b_traversal_external: usize,
    ea3b_traversal_open: usize,
}

#[derive(Debug)]
pub(crate) struct Ea3pControlFreePrepared {
    common: Ea3pPreparedCommon,
    empty_inventory: CompleteControlInventory,
    control_freedom: ControlFreedomWitness,
}

#[derive(Debug)]
pub(crate) struct Ea3dPreparedOperationalProgram {
    common: Ea3pPreparedCommon,
    inventory: CompleteControlInventory,
}

#[derive(Debug)]
pub(crate) enum Ea3pPreparedControlRoute {
    ControlFree(Ea3pControlFreePrepared),
    RequiresControl(Ea3dPreparedOperationalProgram),
}

/// Final provisional EA-3 preparation result. Neither variant crosses the
/// complete EffectAudit boundary; only a future EffectAudited typestate may do
/// so.
#[derive(Debug)]
pub(crate) enum Ea3ResolutionOutcome {
    Complete(crate::compiler::effect_resolution::Ea3cReadyOperationalProgram),
    RequiresControlResolution(Ea3dPreparedOperationalProgram),
}

pub(crate) struct TopologyBoundOperationalBoundsBuilder<'session> {
    session: &'session mut EffectAuditPreparationSession,
}

#[derive(Clone, Debug)]
pub(crate) struct SealedTopologyBoundOperationalContracts {
    source_topology_bytes: Box<[u8]>,
    source_topology_fingerprint: CallableTopologyFingerprint,
    ea1: SealedEa1LocalOperationalSemanticsAuthority,
    summary_schema: OperationalSummarySchemaIdentity,
    origin_schema: OperationalBoundClaimOriginSchemaIdentity,
    profile: OperationalBoundProfileIdentity,
    records: Box<[TopologyBoundOperationalBoundRecord]>,
    by_local: BTreeMap<u32, TopologyBoundOperationalBoundId>,
    canonical_bytes: Box<[u8]>,
    fingerprint: OperationalAuthorityFingerprint,
    finalization_count: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ResolvedOpenProtocolAuthority {
    ExplicitBound(TopologyBoundOperationalBoundId),
    MaximalUnknown { protocol: TopologyBoundProtocolRef },
}

#[derive(Clone, Debug)]
pub(crate) struct SealedEa1LocalOperationalSemanticsAuthority {
    primitive_registry: PrimitiveOperationalRegistryIdentity,
    node_profile: LocalNodeSemanticsProfileIdentity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OperationalEncodingLimits {
    pub max_expression_depth: usize,
    pub max_expression_nodes: usize,
    pub max_canonical_bytes: usize,
}

impl Default for OperationalEncodingLimits {
    fn default() -> Self {
        Self {
            max_expression_depth: 256,
            max_expression_nodes: 16_384,
            max_canonical_bytes: 1 << 20,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum EffectPreparationError {
    #[error("EA-1 primitive registry omitted primitive {0}")]
    MissingPrimitive(PrimitiveId),
    #[error("EA-1 primitive registry contains duplicate primitive {0}")]
    DuplicatePrimitive(PrimitiveId),
    #[error("EA-1 node profile omitted rule {0:?}")]
    MissingNodeRule(LocalNodeSemanticsRule),
    #[error("EA-1 node profile contains duplicate rule {0:?}")]
    DuplicateNodeRule(LocalNodeSemanticsRule),
    #[error("EA-1 authority version does not match the supported version")]
    AuthorityVersionMismatch,
    #[error("matching authority digest names unequal canonical bytes")]
    CanonicalDigestCollision,
    #[error("the executable EA-1 rule disagrees with its canonical descriptor")]
    ExecutableRuleIdentityDrift,
    #[error("operational expression depth {actual} exceeds limit {limit}")]
    ExpressionDepthExceeded { actual: usize, limit: usize },
    #[error("operational expression node count {actual} exceeds limit {limit}")]
    ExpressionNodeBudgetExceeded { actual: usize, limit: usize },
    #[error("operational canonical bytes exceed limit {limit}")]
    CanonicalByteBudgetExceeded { limit: usize },
    #[error("explicit operational contracts cannot contain recursive-SCC expressions")]
    RecursiveSccNotAdmissible,
    #[error("the operational claim is weaker than its observed summary")]
    OperationalClaimExceeded,
    #[error("callable materialization topology failed independent reconstruction: {0}")]
    TopologyReconstruction(String),
    #[error("stored callable topology bytes or fingerprint do not match reconstruction")]
    TopologyAuthorityMismatch,
    #[error("callable protocol {0} has no canonical topology identity")]
    MissingCanonicalProtocol(u32),
    #[error("supplied canonical protocol identity does not match local protocol {0}")]
    ProtocolCoordinateMismatch(u32),
    #[error("canonical protocol identity resolves to no local protocol")]
    CanonicalProtocolNotFound,
    #[error("canonical protocol identity resolves to multiple local protocols")]
    AmbiguousCanonicalProtocol,
    #[error("the claim origin does not authorize this protocol")]
    ClaimOriginProtocolMismatch,
    #[error("claim-origin canonical bytes exceed limit {limit}")]
    ClaimOriginBudgetExceeded { limit: usize },
    #[error("claim-origin schema does not match the current preparation session")]
    ClaimOriginSchemaMismatch,
    #[error("protocol {0} already has an identical explicit operational bound")]
    DuplicateOperationalBound(u32),
    #[error("protocol {0} has a conflicting explicit operational bound or origin")]
    ConflictingOperationalBound(u32),
    #[error("operational-bound record count exceeds limit {limit}")]
    RecordBudgetExceeded { limit: usize },
    #[error("aggregate operational-bound canonical bytes exceed limit {limit}")]
    AggregateCanonicalBudgetExceeded { limit: usize },
    #[error("canonical protocol lookup work exceeds limit {limit}")]
    LookupBudgetExceeded { limit: usize },
    #[error("imported operational-bound bytes exceed limit {limit}")]
    ImportedByteBudgetExceeded { limit: usize },
    #[error("a failed explicit insertion cannot be reinterpreted as an absent bound")]
    RejectedExplicitInsertion(u32),
    #[error("the preparation session has already sealed its bound snapshot")]
    SessionAlreadySealed,
    #[error("the preparation session has not sealed its bound snapshot")]
    SnapshotNotSealed,
    #[error("matching sealed-bound digest names unequal canonical bytes")]
    SealedBoundsDigestCollision,
    #[error("imported sealed-bound authority does not match this preparation session")]
    ImportedAuthorityMismatch,
    #[error(transparent)]
    StructuralOperational(#[from] StructuralOperationalError),
    #[error(transparent)]
    CanonicalSccOperational(#[from] OperationalSccAuthorityError),
    #[error("EA-3P preparation requires a sealed topology-bound bounds snapshot")]
    BoundsSnapshotMissing,
    #[error("EA-3B V2 source witness exceeds byte budget {limit}")]
    SccWitnessByteBudgetExceeded { limit: usize },
    #[error("EA-3P control inventory exceeds entry budget {limit}")]
    ControlInventoryBudgetExceeded { limit: usize },
    #[error("EA-3P retained control paths exceed ordinal budget {limit}")]
    ControlPathOrdinalBudgetExceeded { limit: usize },
    #[error("EA-3P traversal relation exceeds work budget {limit}")]
    TraversalRelationWorkBudgetExceeded { limit: usize },
    #[error("EA-3P Iterate relation exceeds work budget {limit}")]
    IterationRelationWorkBudgetExceeded { limit: usize },
    #[error("EA-3P candidate-arm relation exceeds work budget {limit}")]
    CandidateArmRelationWorkBudgetExceeded { limit: usize },
    #[error("EA-3P aggregate preparation exceeds work budget {limit}")]
    AggregatePreparationWorkBudgetExceeded { limit: usize },
    #[error("control inventory contains a duplicate occurrence")]
    DuplicateControlOccurrence,
    #[error("EA-2 traversal occurrences and W1-CM traversal authority disagree")]
    TraversalOccurrenceSetMismatch,
    #[error("EA-2 traversal occurrence has no exact W1-CM traversal record")]
    MissingTraversalRelation,
    #[error("EA-2 traversal occurrence disagrees with W1-CM node, kind, path, or protocol")]
    TraversalAuthorityMismatch,
    #[error("EA-3B traversal-arm authority is incomplete, overlapping, or mismatched")]
    TraversalArmRelationMismatch,
    #[error("EA-3B open traversal dependency is missing, duplicated, or mismatched")]
    OpenTraversalRelationMismatch,
    #[error("EA-2 Iterate occurrences and W1-CM iteration authority disagree")]
    IterationOccurrenceSetMismatch,
    #[error("EA-2 Iterate occurrence has no exact W1-CM iteration site")]
    MissingIterationRelation,
    #[error("EA-2 Iterate nesting, step, or capture authority is mismatched")]
    IterationAuthorityMismatch,
    #[error("EA-3P stage failure injected after {0:?}")]
    InjectedControlPreparationFailure(Ea3pControlPreparationStage),
    #[error("sealed EA-3P control-freedom authority contradicts its retained sources")]
    PreparedControlFreedomViolation,
    #[error("EA-3C prepared-authority resolution failed: {0}")]
    PreparedEa3cResolution(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ea3pControlPreparationStage {
    BoundsFinalization,
    Ea2Construction,
    Ea3bConstruction,
    TopologyWitnessComparison,
    CompleteControlScan,
    TraversalRelationValidation,
    IterationRelationValidation,
    ControlFreeSealing,
    ControlBearingSealing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CanonicalOperationalSummary {
    summary: OperationalSummary,
    canonical_bytes: Box<[u8]>,
    fingerprint: OperationalAuthorityFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OperationalBoundProfileV1 {
    ExactOrMaximalUnknown,
}

impl PrimitiveOperationalRegistryIdentity {
    fn reconstruct() -> Result<Self, EffectPreparationError> {
        Self::reconstruct_from(PrimitiveId::ALL)
    }

    fn reconstruct_from(entries: &[PrimitiveId]) -> Result<Self, EffectPreparationError> {
        // Fixed census construction needs no allocator-private tree nodes.
        // Preserve first-duplicate/missing ordering and the exact old encoding.
        let mut bytes = census_header(PRIMITIVE_REGISTRY_DOMAIN, entries.len(), 47)?;
        put_len(&mut bytes, entries.len());
        for (index, primitive) in entries.iter().copied().enumerate() {
            if entries[..index].contains(&primitive) {
                return Err(EffectPreparationError::DuplicatePrimitive(primitive));
            }
            bytes.push(primitive_tag(primitive));
            bytes.extend_from_slice(&(primitive.semantic_arity() as u64).to_le_bytes());
            let facts = EffectAudit::local_facts(&MonoCatNode::CatPrimitive {
                primitive,
                arity: primitive.semantic_arity(),
            })
            .map_err(|_| EffectPreparationError::ExecutableRuleIdentityDrift)?;
            encode_local_facts(&facts, &mut bytes, OperationalEncodingLimits::default())?;
        }
        for primitive in PrimitiveId::ALL {
            if !entries.contains(primitive) {
                return Err(EffectPreparationError::MissingPrimitive(*primitive));
            }
        }
        Ok(Self::from_bytes(bytes.into_boxed_slice()))
    }

    fn from_bytes(canonical_bytes: Box<[u8]>) -> Self {
        let fingerprint = stable_fingerprint(PRIMITIVE_REGISTRY_DOMAIN, &canonical_bytes);
        Self {
            canonical_bytes,
            fingerprint,
        }
    }

    fn collision_checked_equal(&self, other: &Self) -> Result<bool, EffectPreparationError> {
        collision_checked_equal(
            self.fingerprint,
            &self.canonical_bytes,
            other.fingerprint,
            &other.canonical_bytes,
        )
    }
}

impl LocalNodeSemanticsProfileIdentity {
    fn reconstruct() -> Result<Self, EffectPreparationError> {
        Self::reconstruct_from(LocalNodeSemanticsRule::ALL)
    }

    fn reconstruct_from(
        entries: &[LocalNodeSemanticsRule],
    ) -> Result<Self, EffectPreparationError> {
        let mut bytes = census_header(NODE_PROFILE_DOMAIN, entries.len(), 5)?;
        put_len(&mut bytes, entries.len());
        for (index, rule) in entries.iter().copied().enumerate() {
            if entries[..index].contains(&rule) {
                return Err(EffectPreparationError::DuplicateNodeRule(rule));
            }
            encode_node_rule(rule, &mut bytes);
        }
        for rule in LocalNodeSemanticsRule::ALL {
            if !entries.contains(rule) {
                return Err(EffectPreparationError::MissingNodeRule(*rule));
            }
        }
        Ok(Self::from_bytes(bytes.into_boxed_slice()))
    }

    fn from_bytes(canonical_bytes: Box<[u8]>) -> Self {
        let fingerprint = stable_fingerprint(NODE_PROFILE_DOMAIN, &canonical_bytes);
        Self {
            canonical_bytes,
            fingerprint,
        }
    }

    fn collision_checked_equal(&self, other: &Self) -> Result<bool, EffectPreparationError> {
        collision_checked_equal(
            self.fingerprint,
            &self.canonical_bytes,
            other.fingerprint,
            &other.canonical_bytes,
        )
    }
}

impl OperationalSummarySchemaIdentity {
    fn current() -> Self {
        let mut bytes = authority_header(SUMMARY_SCHEMA_DOMAIN);
        bytes.extend_from_slice(SUMMARY_SCHEMA_PAYLOAD);
        let canonical_bytes = bytes.into_boxed_slice();
        let fingerprint = stable_fingerprint(SUMMARY_SCHEMA_DOMAIN, &canonical_bytes);
        Self {
            canonical_bytes,
            fingerprint,
        }
    }
}

impl OperationalBoundClaimOriginSchemaIdentity {
    fn current() -> Self {
        let mut bytes = authority_header(CLAIM_ORIGIN_SCHEMA_DOMAIN);
        bytes.extend_from_slice(CLAIM_ORIGIN_SCHEMA_PAYLOAD);
        let canonical_bytes = bytes.into_boxed_slice();
        let fingerprint = stable_fingerprint(CLAIM_ORIGIN_SCHEMA_DOMAIN, &canonical_bytes);
        Self {
            canonical_bytes,
            fingerprint,
        }
    }
}

impl OperationalBoundClaimOrigin {
    fn from_sealed_source(
        kind: OperationalBoundClaimOriginKind,
        related_protocol: &CanonicalCallableProtocolIdentity,
        max_bytes: usize,
    ) -> Result<Self, EffectPreparationError> {
        let mut bytes = authority_header(CLAIM_ORIGIN_DOMAIN);
        match kind {
            OperationalBoundClaimOriginKind::DeclaredProtocolContract => bytes.push(0x01),
            OperationalBoundClaimOriginKind::VerifiedCertificate => bytes.push(0x02),
            OperationalBoundClaimOriginKind::TrustedPrimitiveContract(primitive) => {
                bytes.push(0x03);
                bytes.push(primitive_tag(primitive));
            }
            OperationalBoundClaimOriginKind::ImportedVerifiedContract => bytes.push(0x04),
            OperationalBoundClaimOriginKind::ExplicitAdmission => bytes.push(0x05),
        }

        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::raw(6, 0, bytes.len());
        }
        if bytes.len() > max_bytes {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::refusal(
                    6,
                    0,
                    0,
                    0,
                    Some(bytes.len()),
                    max_bytes,
                    &(EffectPreparationError::ClaimOriginBudgetExceeded { limit: max_bytes }),
                );
            }

            return Err(EffectPreparationError::ClaimOriginBudgetExceeded { limit: max_bytes });
        }
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::sample(6, 0, bytes.len());
        }

        let canonical_bytes = bytes.into_boxed_slice();
        let fingerprint = stable_fingerprint(CLAIM_ORIGIN_DOMAIN, &canonical_bytes);
        Ok(Self {
            kind,
            canonical_bytes,
            fingerprint,
            related_protocol: related_protocol.clone(),
        })
    }

    fn validates_relation(&self, protocol: &TopologyBoundProtocolRef) -> bool {
        self.related_protocol == protocol.canonical
    }
}

impl EffectAuditPreparationSession {
    /// Borrow the actual selected preparation authority for the private paired
    /// harness. No reconstruction, new semantic choice, or publication.
    #[cfg(test)]
    pub(crate) fn i3d_comparison_profile(&self) -> ([&[u8]; 4], u8) {
        (
            [
                &self.ea1.primitive_registry.canonical_bytes,
                &self.ea1.node_profile.canonical_bytes,
                &self.summary_schema.canonical_bytes,
                &self.origin_schema.canonical_bytes,
            ],
            match self.profile {
                OperationalBoundProfileIdentity::ExactOrMaximalUnknownV1 => 1,
            },
        )
    }
    pub(crate) fn begin(
        source: CallableMaterializedMonoCatProgram,
        budgets: EffectAuditPreparationBudgets,
    ) -> Result<Self, EffectPreparationError> {
        let topology = source.callable_topology();
        let reconstructed = crate::compiler::callable_materialization::CallableMaterialization::verify_topology_preserved(
            source.module(),
        )
        .map_err(|error| EffectPreparationError::TopologyReconstruction(error.to_string()))?;
        if topology.fingerprint() != reconstructed.fingerprint()
            || topology.canonical_bytes() != reconstructed.canonical_bytes()
        {
            return Err(EffectPreparationError::TopologyAuthorityMismatch);
        }
        let ea1 = SealedEa1LocalOperationalSemanticsAuthority::reconstruct()?;
        ea1.validate_against_executable()?;
        #[cfg(test)]
        let g2_meter = crate::compiler::backend_regression::cap_attrib::table_meter(
            6,
            &[
                ("max_origin_bytes", budgets.max_origin_bytes),
                ("max_records", budgets.max_records),
                (
                    "max_aggregate_canonical_bytes",
                    budgets.max_aggregate_canonical_bytes,
                ),
                ("max_lookup_work", budgets.max_lookup_work),
                ("max_imported_bytes", budgets.max_imported_bytes),
            ],
        );
        Ok(Self {
            source,
            ea1,
            summary_schema: OperationalSummarySchemaIdentity::current(),
            origin_schema: OperationalBoundClaimOriginSchemaIdentity::current(),
            profile: OperationalBoundProfileIdentity::ExactOrMaximalUnknownV1,
            budgets,
            #[cfg(test)]
            g2_meter,
            staged_records: Vec::new(),
            failed_explicit_attempts: BTreeSet::new(),
            sealed: None,
        })
    }

    pub(crate) fn bounds_builder(&mut self) -> TopologyBoundOperationalBoundsBuilder<'_> {
        TopologyBoundOperationalBoundsBuilder { session: self }
    }

    pub(crate) fn bind_protocol(
        &self,
        local: CallableEntrySignatureId,
        supplied_canonical: &CanonicalCallableProtocolIdentity,
    ) -> Result<TopologyBoundProtocolRef, EffectPreparationError> {
        bind_protocol(self.source.callable_topology(), local, supplied_canonical)
    }

    pub(crate) fn bind_unique_canonical_protocol(
        &self,
        canonical: &CanonicalCallableProtocolIdentity,
    ) -> Result<TopologyBoundProtocolRef, EffectPreparationError> {
        #[cfg(test)]
        let _g2_session = crate::compiler::backend_regression::cap_attrib::enter_meter(
            6,
            self.g2_meter,
            "ea3:bind-canonical-protocol",
        );

        let topology = self.source.callable_topology();
        let mut found = None;
        let mut work = 0usize;
        for (ordinal, (local, candidate)) in topology.canonical_protocol_identities().enumerate() {
            work = work.saturating_add(1);

            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::raw(6, 3, work);
            }
            if work > self.budgets.max_lookup_work {
                #[cfg(test)]
                {
                    crate::compiler::backend_regression::cap_attrib::refusal(
                        6,
                        3,
                        0,
                        0,
                        Some(work),
                        self.budgets.max_lookup_work,
                        &(EffectPreparationError::LookupBudgetExceeded {
                            limit: self.budgets.max_lookup_work,
                        }),
                    );
                }

                return Err(EffectPreparationError::LookupBudgetExceeded {
                    limit: self.budgets.max_lookup_work,
                });
            }
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::sample(6, 3, work);
            }

            if candidate == canonical {
                if found.is_some() {
                    return Err(EffectPreparationError::AmbiguousCanonicalProtocol);
                }
                found = Some(TopologyBoundProtocolRef {
                    local,
                    canonical: candidate.clone(),
                    topology_ordinal: u32::try_from(ordinal).map_err(|_| {
                        EffectPreparationError::LookupBudgetExceeded {
                            limit: self.budgets.max_lookup_work,
                        }
                    })?,
                });
            }
        }
        found.ok_or(EffectPreparationError::CanonicalProtocolNotFound)
    }

    pub(crate) fn seal_bounds(
        &mut self,
    ) -> Result<&SealedTopologyBoundOperationalContracts, EffectPreparationError> {
        #[cfg(test)]
        let _g2_session = crate::compiler::backend_regression::cap_attrib::enter_meter(
            6,
            self.g2_meter,
            "ea3:seal-bounds",
        );

        if self.sealed.is_some() {
            return Err(EffectPreparationError::SessionAlreadySealed);
        }
        if let Some(local) = self.failed_explicit_attempts.iter().next().copied() {
            return Err(EffectPreparationError::RejectedExplicitInsertion(local));
        }

        let topology = self.source.callable_topology();
        let mut records = self.staged_records.clone();
        records.sort_by(|left, right| {
            left.protocol
                .canonical
                .canonical_bytes()
                .cmp(right.protocol.canonical.canonical_bytes())
                .then_with(|| {
                    left.protocol
                        .topology_ordinal
                        .cmp(&right.protocol.topology_ordinal)
                })
        });
        let canonical_bytes = encode_sealed_bounds(
            topology,
            &self.ea1,
            &self.summary_schema,
            &self.origin_schema,
            self.profile,
            &records,
            self.budgets.max_aggregate_canonical_bytes,
        )?;
        let fingerprint = stable_fingerprint(SEALED_BOUNDS_DOMAIN, &canonical_bytes);
        let mut by_local = BTreeMap::new();
        for (ordinal, record) in records.iter().enumerate() {
            let id = TopologyBoundOperationalBoundId(u32::try_from(ordinal).map_err(|_| {
                EffectPreparationError::RecordBudgetExceeded {
                    limit: self.budgets.max_records,
                }
            })?);
            by_local.insert(record.protocol.local.index() as u32, id);
        }
        self.sealed = Some(SealedTopologyBoundOperationalContracts {
            source_topology_bytes: topology.canonical_bytes().into(),
            source_topology_fingerprint: topology.fingerprint(),
            ea1: self.ea1.clone(),
            summary_schema: self.summary_schema.clone(),
            origin_schema: self.origin_schema.clone(),
            profile: self.profile,
            records: records.into_boxed_slice(),
            by_local,
            canonical_bytes,
            fingerprint,
            finalization_count: 1,
        });
        Ok(self.sealed.as_ref().expect("snapshot was just installed"))
    }

    pub(crate) fn lookup_bound_authority(
        &self,
        local: CallableEntrySignatureId,
    ) -> Result<ResolvedOpenProtocolAuthority, EffectPreparationError> {
        let local_key = local.index() as u32;
        if self.failed_explicit_attempts.contains(&local_key) {
            return Err(EffectPreparationError::RejectedExplicitInsertion(local_key));
        }
        let sealed = self
            .sealed
            .as_ref()
            .ok_or(EffectPreparationError::SnapshotNotSealed)?;
        if let Some(id) = sealed.by_local.get(&local_key) {
            return Ok(ResolvedOpenProtocolAuthority::ExplicitBound(*id));
        }
        let canonical = self
            .source
            .callable_topology()
            .canonical_protocol_identity(local)
            .ok_or(EffectPreparationError::MissingCanonicalProtocol(local_key))?;
        Ok(ResolvedOpenProtocolAuthority::MaximalUnknown {
            protocol: self.bind_protocol(local, canonical)?,
        })
    }

    pub(crate) fn validate_imported_snapshot(
        &self,
        imported: &SealedTopologyBoundOperationalContracts,
    ) -> Result<(), EffectPreparationError> {
        #[cfg(test)]
        let _g2_session = crate::compiler::backend_regression::cap_attrib::enter_meter(
            6,
            self.g2_meter,
            "ea3:validate-imported-snapshot",
        );

        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::raw(
                6,
                4,
                imported.canonical_bytes.len(),
            );
        }
        if imported.canonical_bytes.len() > self.budgets.max_imported_bytes {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::refusal(
                    6,
                    4,
                    0,
                    0,
                    Some(imported.canonical_bytes.len()),
                    self.budgets.max_imported_bytes,
                    &(EffectPreparationError::ImportedByteBudgetExceeded {
                        limit: self.budgets.max_imported_bytes,
                    }),
                );
            }

            return Err(EffectPreparationError::ImportedByteBudgetExceeded {
                limit: self.budgets.max_imported_bytes,
            });
        }
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::sample(
                6,
                4,
                imported.canonical_bytes.len(),
            );
        }

        let topology = self.source.callable_topology();
        validate_authority_header(
            &imported.ea1.primitive_registry.canonical_bytes,
            PRIMITIVE_REGISTRY_DOMAIN,
        )?;
        validate_authority_header(
            &imported.ea1.node_profile.canonical_bytes,
            NODE_PROFILE_DOMAIN,
        )?;
        validate_authority_header(
            &imported.summary_schema.canonical_bytes,
            SUMMARY_SCHEMA_DOMAIN,
        )?;
        validate_authority_header(
            &imported.origin_schema.canonical_bytes,
            CLAIM_ORIGIN_SCHEMA_DOMAIN,
        )?;
        if imported.origin_schema != self.origin_schema {
            return Err(EffectPreparationError::ClaimOriginSchemaMismatch);
        }
        if imported.source_topology_fingerprint != topology.fingerprint()
            || imported.source_topology_bytes.as_ref() != topology.canonical_bytes()
            || !imported
                .ea1
                .primitive_registry
                .collision_checked_equal(&self.ea1.primitive_registry)?
            || !imported
                .ea1
                .node_profile
                .collision_checked_equal(&self.ea1.node_profile)?
            || imported.summary_schema != self.summary_schema
            || imported.origin_schema != self.origin_schema
            || imported.profile != self.profile
        {
            return Err(EffectPreparationError::ImportedAuthorityMismatch);
        }

        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::raw(6, 1, imported.records.len());
        }
        if imported.records.len() > self.budgets.max_records {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::refusal(
                    6,
                    1,
                    0,
                    0,
                    Some(imported.records.len()),
                    self.budgets.max_records,
                    &(EffectPreparationError::RecordBudgetExceeded {
                        limit: self.budgets.max_records,
                    }),
                );
            }

            return Err(EffectPreparationError::RecordBudgetExceeded {
                limit: self.budgets.max_records,
            });
        }
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::sample(6, 1, imported.records.len());
        }

        let mut reconstructed_records = Vec::with_capacity(imported.records.len());
        for record in imported.records.iter() {
            let protocol =
                bind_protocol(topology, record.protocol.local, &record.protocol.canonical)?;
            if protocol.topology_ordinal != record.protocol.topology_ordinal {
                return Err(EffectPreparationError::ImportedAuthorityMismatch);
            }
            let contract = CanonicalOperationalSummary::explicit_contract(
                record.contract.summary(),
                self.budgets.expression,
            )?;
            if contract.canonical_bytes != record.contract.canonical_bytes
                || contract.fingerprint != record.contract.fingerprint
            {
                return Err(EffectPreparationError::ImportedAuthorityMismatch);
            }
            let origin = OperationalBoundClaimOrigin::from_sealed_source(
                record.origin.kind,
                &protocol.canonical,
                self.budgets.max_origin_bytes,
            )?;
            if origin != record.origin || !origin.validates_relation(&protocol) {
                return Err(EffectPreparationError::ImportedAuthorityMismatch);
            }
            reconstructed_records.push(TopologyBoundOperationalBoundRecord {
                protocol,
                contract,
                origin,
            });
        }
        reconstructed_records.sort_by(|left, right| {
            left.protocol
                .canonical
                .canonical_bytes()
                .cmp(right.protocol.canonical.canonical_bytes())
                .then_with(|| {
                    left.protocol
                        .topology_ordinal
                        .cmp(&right.protocol.topology_ordinal)
                })
        });
        if reconstructed_records.as_slice() != imported.records.as_ref() {
            return Err(EffectPreparationError::ImportedAuthorityMismatch);
        }
        let reconstructed_bytes = encode_sealed_bounds(
            topology,
            &self.ea1,
            &self.summary_schema,
            &self.origin_schema,
            self.profile,
            &reconstructed_records,
            self.budgets.max_aggregate_canonical_bytes,
        )?;
        let expected = stable_fingerprint(SEALED_BOUNDS_DOMAIN, &reconstructed_bytes);
        if expected == imported.fingerprint && reconstructed_bytes != imported.canonical_bytes {
            return Err(EffectPreparationError::SealedBoundsDigestCollision);
        }
        if expected != imported.fingerprint || reconstructed_bytes != imported.canonical_bytes {
            return Err(EffectPreparationError::ImportedAuthorityMismatch);
        }
        let reconstructed_by_local = reconstructed_records
            .iter()
            .enumerate()
            .map(|(ordinal, record)| {
                (
                    record.protocol.local.index() as u32,
                    TopologyBoundOperationalBoundId(ordinal as u32),
                )
            })
            .collect::<BTreeMap<_, _>>();
        if reconstructed_by_local != imported.by_local {
            return Err(EffectPreparationError::ImportedAuthorityMismatch);
        }
        Ok(())
    }

    pub(crate) fn prepare_control_route(
        self,
        budgets: Ea3pControlPreparationBudgets,
    ) -> Result<Ea3pPreparedControlRoute, EffectPreparationError> {
        self.prepare_control_route_internal(budgets, None)
    }

    fn prepare_control_route_internal(
        mut self,
        budgets: Ea3pControlPreparationBudgets,
        injected_failure: Option<Ea3pControlPreparationStage>,
    ) -> Result<Ea3pPreparedControlRoute, EffectPreparationError> {
        #[cfg(test)]
        let _g2 = crate::compiler::backend_regression::cap_attrib::scope(
            7,
            "ea3p:prepare-control-route",
            &[
                (
                    "max_control_inventory_entries",
                    budgets.max_control_inventory_entries,
                ),
                (
                    "max_inventory_path_ordinals",
                    budgets.max_inventory_path_ordinals,
                ),
                (
                    "max_traversal_relation_work",
                    budgets.max_traversal_relation_work,
                ),
                (
                    "max_iteration_relation_work",
                    budgets.max_iteration_relation_work,
                ),
                (
                    "max_candidate_arm_relation_work",
                    budgets.max_candidate_arm_relation_work,
                ),
                ("max_scc_witness_bytes", budgets.max_scc_witness_bytes),
                (
                    "max_aggregate_preparation_work",
                    budgets.max_aggregate_preparation_work,
                ),
            ],
        );

        #[cfg(test)]
        let _g2_session = crate::compiler::backend_regression::cap_attrib::enter_meter(
            6,
            self.g2_meter,
            "ea3:session-control-route",
        );

        if self.sealed.is_none() {
            self.seal_bounds()?;
        }
        fail_after(
            injected_failure,
            Ea3pControlPreparationStage::BoundsFinalization,
        )?;

        let structural_program = StructuralEffectAudit::build_with_authority(
            &self.source,
            &self.ea1,
            budgets.structural,
        )?;
        fail_after(
            injected_failure,
            Ea3pControlPreparationStage::Ea2Construction,
        )?;

        let scc = CanonicalSccOperationalAuthorityV2::build_with_limits(&self.source, budgets.scc)?;
        fail_after(
            injected_failure,
            Ea3pControlPreparationStage::Ea3bConstruction,
        )?;

        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::raw(
                7,
                5,
                scc.source_topology_bytes().len(),
            );
        }
        if scc.source_topology_bytes().len() > budgets.max_scc_witness_bytes {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::refusal(
                    7,
                    5,
                    0,
                    0,
                    Some(scc.source_topology_bytes().len()),
                    budgets.max_scc_witness_bytes,
                    &(EffectPreparationError::SccWitnessByteBudgetExceeded {
                        limit: budgets.max_scc_witness_bytes,
                    }),
                );
            }

            return Err(EffectPreparationError::SccWitnessByteBudgetExceeded {
                limit: budgets.max_scc_witness_bytes,
            });
        }
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::sample(
                7,
                5,
                scc.source_topology_bytes().len(),
            );
        }

        scc.validate_source(&self.source)?;
        scc.validate_against(&self.source)?;
        if scc.source_topology_bytes() != self.source.callable_topology().canonical_bytes()
            || scc.source_topology_fingerprint() != self.source.callable_topology().fingerprint()
        {
            return Err(EffectPreparationError::TopologyAuthorityMismatch);
        }
        fail_after(
            injected_failure,
            Ea3pControlPreparationStage::TopologyWitnessComparison,
        )?;

        let raw = scan_control_occurrences(&self.source, &structural_program, budgets)?;
        fail_after(
            injected_failure,
            Ea3pControlPreparationStage::CompleteControlScan,
        )?;
        let inventory = build_and_validate_control_inventory(
            &self.source,
            &structural_program,
            &scc,
            raw,
            budgets,
            injected_failure,
        )?;

        let bounds = self
            .sealed
            .take()
            .ok_or(EffectPreparationError::BoundsSnapshotMissing)?;
        let structural = Ea3pStructuralAuthority {
            program: structural_program,
            ea1: self.ea1,
            source_topology_bytes: self.source.callable_topology().canonical_bytes().into(),
            source_topology_fingerprint: self.source.callable_topology().fingerprint(),
        };
        let common = Ea3pPreparedCommon {
            source: self.source,
            structural,
            scc,
            bounds,
        };
        if common.structural.source_topology_bytes.as_ref()
            != common.source.callable_topology().canonical_bytes()
            || common.structural.source_topology_fingerprint
                != common.source.callable_topology().fingerprint()
        {
            return Err(EffectPreparationError::TopologyAuthorityMismatch);
        }

        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::raw(
                7,
                1,
                inventory.retained_path_ordinals,
            );
        }
        if inventory.retained_path_ordinals > budgets.max_inventory_path_ordinals {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::refusal(
                    7,
                    1,
                    0,
                    0,
                    Some(inventory.retained_path_ordinals),
                    budgets.max_inventory_path_ordinals,
                    &(EffectPreparationError::ControlPathOrdinalBudgetExceeded {
                        limit: budgets.max_inventory_path_ordinals,
                    }),
                );
            }

            return Err(EffectPreparationError::ControlPathOrdinalBudgetExceeded {
                limit: budgets.max_inventory_path_ordinals,
            });
        }
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::sample(
                7,
                1,
                inventory.retained_path_ordinals,
            );
        }

        if inventory.traversals.is_empty() && inventory.iterations.is_empty() {
            let control_freedom = build_control_freedom_witness(
                &common.source,
                &common.structural.program,
                &common.scc,
                budgets,
            )?;
            fail_after(
                injected_failure,
                Ea3pControlPreparationStage::ControlFreeSealing,
            )?;
            Ok(Ea3pPreparedControlRoute::ControlFree(
                Ea3pControlFreePrepared {
                    common,
                    empty_inventory: inventory,
                    control_freedom,
                },
            ))
        } else {
            fail_after(
                injected_failure,
                Ea3pControlPreparationStage::ControlBearingSealing,
            )?;
            Ok(Ea3pPreparedControlRoute::RequiresControl(
                Ea3dPreparedOperationalProgram { common, inventory },
            ))
        }
    }

    /// Completes the single owning EA-3P transition. EA-3P-B is the sole
    /// snapshot-finalization owner; this method invokes it exactly once and
    /// dispatches only on the sealed move-only route that it returns.
    pub(crate) fn resolve(self) -> Result<Ea3ResolutionOutcome, EffectPreparationError> {
        match self.prepare_control_route(Ea3pControlPreparationBudgets::default())? {
            Ea3pPreparedControlRoute::ControlFree(prepared) => {
                let ready =
                    crate::compiler::effect_resolution::resolve_ea3c_from_prepared(prepared)
                        .map_err(|error| {
                            EffectPreparationError::PreparedEa3cResolution(error.to_string())
                        })?;
                Ok(Ea3ResolutionOutcome::Complete(ready))
            }
            Ea3pPreparedControlRoute::RequiresControl(prepared) => {
                Ok(Ea3ResolutionOutcome::RequiresControlResolution(prepared))
            }
        }
    }

    /// Completes the combined EA-3C/EA-3D operational-resolution boundary.
    ///
    /// The session remains the sole owning production entry. Control-free
    /// programs retain the already-published EA-3C artifact, while
    /// control-bearing programs enter the paired callable/control resolver.
    pub(crate) fn resolve_ea3d(
        self,
    ) -> Result<
        crate::compiler::effect_resolution::Ea3dReadyOperationalProgram,
        EffectPreparationError,
    > {
        let outcome = self.resolve()?;
        crate::compiler::effect_resolution::resolve_ea3d_outcome(outcome)
            .map_err(|error| EffectPreparationError::PreparedEa3cResolution(error.to_string()))
    }

    #[cfg(test)]
    fn prepare_control_route_with_failure_for_test(
        self,
        budgets: Ea3pControlPreparationBudgets,
        stage: Ea3pControlPreparationStage,
    ) -> Result<Ea3pPreparedControlRoute, EffectPreparationError> {
        self.prepare_control_route_internal(budgets, Some(stage))
    }
}

fn build_control_freedom_witness(
    source: &CallableMaterializedMonoCatProgram,
    structural: &StructuralOperationalProgram,
    scc: &CanonicalSccOperationalAuthorityV2,
    budgets: Ea3pControlPreparationBudgets,
) -> Result<ControlFreedomWitness, EffectPreparationError> {
    let reconstructed = scan_control_occurrences(source, structural, budgets)?;
    let topology = source.callable_topology();
    let mut internal = 0usize;
    let mut external = 0usize;
    let mut open = 0usize;
    for (_, record) in scc.records().iter() {
        internal = internal
            .checked_add(
                record
                    .internal_edges
                    .iter()
                    .filter(|edge| {
                        matches!(
                            edge.edge_kind,
                            CanonicalCallEdgeKind::ClosedTraversalCandidate { .. }
                        )
                    })
                    .count(),
            )
            .ok_or(EffectPreparationError::PreparedControlFreedomViolation)?;
        external = external
            .checked_add(
                record
                    .external_dependencies
                    .iter()
                    .filter(|edge| {
                        matches!(
                            edge.edge_kind,
                            CanonicalCallEdgeKind::ClosedTraversalCandidate { .. }
                        )
                    })
                    .count(),
            )
            .ok_or(EffectPreparationError::PreparedControlFreedomViolation)?;
        open = open
            .checked_add(
                record
                    .open_dependencies
                    .iter()
                    .filter(|dependency| {
                        matches!(
                            dependency.kind,
                            OpenDependencyKind::OptionTraversalCallback
                                | OpenDependencyKind::VectorTraversalCallback
                        )
                    })
                    .count(),
            )
            .ok_or(EffectPreparationError::PreparedControlFreedomViolation)?;
    }
    let witness = ControlFreedomWitness {
        ea2_traversals: reconstructed.traversals.len(),
        ea2_iterations: reconstructed.iterations.len(),
        w1_traversals: topology.traversal_invocations().len(),
        w1_iterations: topology.iterations().len(),
        ea3b_traversal_internal: internal,
        ea3b_traversal_external: external,
        ea3b_traversal_open: open,
    };
    if !witness.is_empty() {
        return Err(EffectPreparationError::PreparedControlFreedomViolation);
    }
    Ok(witness)
}

impl ControlFreedomWitness {
    fn is_empty(&self) -> bool {
        self.ea2_traversals == 0
            && self.ea2_iterations == 0
            && self.w1_traversals == 0
            && self.w1_iterations == 0
            && self.ea3b_traversal_internal == 0
            && self.ea3b_traversal_external == 0
            && self.ea3b_traversal_open == 0
    }
}

impl Ea3pControlFreePrepared {
    pub(crate) fn source(&self) -> &CallableMaterializedMonoCatProgram {
        &self.common.source
    }

    pub(crate) fn structural(&self) -> &StructuralOperationalProgram {
        &self.common.structural.program
    }

    pub(crate) fn scc(&self) -> &CanonicalSccOperationalAuthorityV2 {
        &self.common.scc
    }

    pub(crate) fn bounds(&self) -> &SealedTopologyBoundOperationalContracts {
        &self.common.bounds
    }

    pub(crate) fn validate_control_freedom(&self) -> Result<(), EffectPreparationError> {
        if !self.empty_inventory.traversals.is_empty()
            || !self.empty_inventory.iterations.is_empty()
            || !self.control_freedom.is_empty()
            || self.common.structural.source_topology_bytes.as_ref()
                != self.common.source.callable_topology().canonical_bytes()
            || self.common.structural.source_topology_fingerprint
                != self.common.source.callable_topology().fingerprint()
            || self.common.scc.source_topology_bytes()
                != self.common.source.callable_topology().canonical_bytes()
            || self.common.scc.source_topology_fingerprint()
                != self.common.source.callable_topology().fingerprint()
        {
            return Err(EffectPreparationError::PreparedControlFreedomViolation);
        }
        Ok(())
    }
}

impl Ea3dPreparedOperationalProgram {
    pub(crate) fn validate_sealed(&self) -> Result<(), EffectPreparationError> {
        if self.inventory.traversals.is_empty() && self.inventory.iterations.is_empty() {
            return Err(EffectPreparationError::PreparedControlFreedomViolation);
        }
        if self.common.scc.source_topology_bytes()
            != self.common.source.callable_topology().canonical_bytes()
            || self.common.scc.source_topology_fingerprint()
                != self.common.source.callable_topology().fingerprint()
        {
            return Err(EffectPreparationError::TopologyAuthorityMismatch);
        }
        Ok(())
    }

    pub(crate) fn control_counts(&self) -> (usize, usize) {
        (
            self.inventory.traversals.len(),
            self.inventory.iterations.len(),
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RawTraversalOccurrence {
    occurrence: Ea2OccurrenceRef,
    kind: PreparedTraversalKind,
    protocol: CallableEntrySignatureId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RawIterationOccurrence {
    occurrence: Ea2OccurrenceRef,
    iteration: CallableIterationId,
    step: Ea2OccurrenceRef,
}

#[derive(Debug)]
struct RawControlInventory {
    traversals: Vec<RawTraversalOccurrence>,
    iterations: Vec<RawIterationOccurrence>,
}

fn scan_control_occurrences(
    source: &CallableMaterializedMonoCatProgram,
    structural: &StructuralOperationalProgram,
    budgets: Ea3pControlPreparationBudgets,
) -> Result<RawControlInventory, EffectPreparationError> {
    #[cfg(test)]
    let _g2 = crate::compiler::backend_regression::cap_attrib::scope(
        7,
        "ea3p:scan-control-occurrences",
        &[
            (
                "max_control_inventory_entries",
                budgets.max_control_inventory_entries,
            ),
            (
                "max_inventory_path_ordinals",
                budgets.max_inventory_path_ordinals,
            ),
            (
                "max_traversal_relation_work",
                budgets.max_traversal_relation_work,
            ),
            (
                "max_iteration_relation_work",
                budgets.max_iteration_relation_work,
            ),
            (
                "max_candidate_arm_relation_work",
                budgets.max_candidate_arm_relation_work,
            ),
            ("max_scc_witness_bytes", budgets.max_scc_witness_bytes),
            (
                "max_aggregate_preparation_work",
                budgets.max_aggregate_preparation_work,
            ),
        ],
    );

    let mut traversals = Vec::new();
    let mut iterations = Vec::new();
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::arithmetic_attempt(
            7,
            6,
            structural.construction_work(),
            &[structural.path_ordinal_count()],
            budgets.max_aggregate_preparation_work,
            &EffectPreparationError::AggregatePreparationWorkBudgetExceeded {
                limit: budgets.max_aggregate_preparation_work,
            },
        );
    }
    let mut aggregate_work = structural
        .construction_work()
        .checked_add(structural.path_ordinal_count())
        .ok_or(
            EffectPreparationError::AggregatePreparationWorkBudgetExceeded {
                limit: budgets.max_aggregate_preparation_work,
            },
        )?;

    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::raw(7, 6, aggregate_work);
    }
    if aggregate_work > budgets.max_aggregate_preparation_work {
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::refusal(
                7,
                6,
                0,
                0,
                Some(aggregate_work),
                budgets.max_aggregate_preparation_work,
                &(EffectPreparationError::AggregatePreparationWorkBudgetExceeded {
                    limit: budgets.max_aggregate_preparation_work,
                }),
            );
        }

        return Err(
            EffectPreparationError::AggregatePreparationWorkBudgetExceeded {
                limit: budgets.max_aggregate_preparation_work,
            },
        );
    }
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::sample(7, 6, aggregate_work);
    }

    for definition in source.module().definitions.keys() {
        let root = structural
            .definition(definition)
            .ok_or(StructuralOperationalError::MissingDefinition(definition))?;
        let mut stack = vec![root];
        while let Some(occurrence) = stack.pop() {
            aggregate_work =
                checked_work(aggregate_work, 1, budgets.max_aggregate_preparation_work)?;
            let reference = Ea2OccurrenceRef {
                occurrence: occurrence.occurrence.clone(),
                node: occurrence.node,
            };
            match &occurrence.structure {
                OperationalStructureExpr::Leaf => {}
                OperationalStructureExpr::Seq(children) => {
                    stack.extend(children.iter().rev());
                }
                OperationalStructureExpr::Choice { arms, .. } => {
                    stack.extend(arms.iter().rev().map(|arm| arm.body.as_ref()));
                }
                OperationalStructureExpr::ConditionThenChoice {
                    condition, arms, ..
                } => {
                    stack.extend(arms.iter().rev().map(|arm| arm.body.as_ref()));
                    stack.push(condition);
                }
                OperationalStructureExpr::EvaluateThenCall { evaluated, .. } => {
                    stack.extend(evaluated.iter().rev());
                }
                OperationalStructureExpr::Traversal(structure) => {
                    let (kind, protocol) = match structure {
                        TraversalStructure::OptionMap { callback, .. } => {
                            (PreparedTraversalKind::OptionMap, callback.callable_protocol)
                        }
                        TraversalStructure::VectorMap { callback, .. } => {
                            (PreparedTraversalKind::VectorMap, callback.callable_protocol)
                        }
                    };
                    traversals.push(RawTraversalOccurrence {
                        occurrence: reference,
                        kind,
                        protocol,
                    });
                }
                OperationalStructureExpr::Iterate {
                    iteration, step, ..
                } => {
                    iterations.push(RawIterationOccurrence {
                        occurrence: reference,
                        iteration: *iteration,
                        step: Ea2OccurrenceRef {
                            occurrence: step.occurrence.clone(),
                            node: step.node,
                        },
                    });
                    stack.push(step);
                }
            }
            let entries = traversals.len().checked_add(iterations.len()).ok_or(
                EffectPreparationError::ControlInventoryBudgetExceeded {
                    limit: budgets.max_control_inventory_entries,
                },
            )?;

            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::raw(7, 0, entries);
            }
            if entries > budgets.max_control_inventory_entries {
                #[cfg(test)]
                {
                    crate::compiler::backend_regression::cap_attrib::refusal(
                        7,
                        0,
                        0,
                        0,
                        Some(entries),
                        budgets.max_control_inventory_entries,
                        &(EffectPreparationError::ControlInventoryBudgetExceeded {
                            limit: budgets.max_control_inventory_entries,
                        }),
                    );
                }

                return Err(EffectPreparationError::ControlInventoryBudgetExceeded {
                    limit: budgets.max_control_inventory_entries,
                });
            }
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::sample(7, 0, entries);
            }
        }
    }
    traversals.sort_by(|left, right| left.occurrence.cmp(&right.occurrence));
    iterations.sort_by(|left, right| left.occurrence.cmp(&right.occurrence));
    if traversals
        .windows(2)
        .any(|pair| pair[0].occurrence == pair[1].occurrence)
        || iterations
            .windows(2)
            .any(|pair| pair[0].occurrence == pair[1].occurrence)
    {
        return Err(EffectPreparationError::DuplicateControlOccurrence);
    }
    Ok(RawControlInventory {
        traversals,
        iterations,
    })
}

fn build_and_validate_control_inventory(
    source: &CallableMaterializedMonoCatProgram,
    structural: &StructuralOperationalProgram,
    scc: &CanonicalSccOperationalAuthorityV2,
    raw: RawControlInventory,
    budgets: Ea3pControlPreparationBudgets,
    injected_failure: Option<Ea3pControlPreparationStage>,
) -> Result<CompleteControlInventory, EffectPreparationError> {
    #[cfg(test)]
    let _g2 = crate::compiler::backend_regression::cap_attrib::scope(
        7,
        "ea3p:build-control-inventory",
        &[
            (
                "max_control_inventory_entries",
                budgets.max_control_inventory_entries,
            ),
            (
                "max_inventory_path_ordinals",
                budgets.max_inventory_path_ordinals,
            ),
            (
                "max_traversal_relation_work",
                budgets.max_traversal_relation_work,
            ),
            (
                "max_iteration_relation_work",
                budgets.max_iteration_relation_work,
            ),
            (
                "max_candidate_arm_relation_work",
                budgets.max_candidate_arm_relation_work,
            ),
            ("max_scc_witness_bytes", budgets.max_scc_witness_bytes),
            (
                "max_aggregate_preparation_work",
                budgets.max_aggregate_preparation_work,
            ),
        ],
    );

    let topology = source.callable_topology();
    let raw_traversal_keys = raw
        .traversals
        .iter()
        .map(|entry| entry.occurrence.clone())
        .collect::<BTreeSet<_>>();
    let w1_traversal_keys = topology
        .traversal_invocations()
        .iter()
        .map(|entry| Ea2OccurrenceRef {
            occurrence: OperationalOccurrenceKey {
                owner_definition: entry.owner_definition,
                structural_path: entry.structural_occurrence.clone(),
            },
            node: entry.primitive_node,
        })
        .collect::<BTreeSet<_>>();
    if raw_traversal_keys != w1_traversal_keys
        || raw_traversal_keys.len() != raw.traversals.len()
        || w1_traversal_keys.len() != topology.traversal_invocations().len()
    {
        return Err(EffectPreparationError::TraversalOccurrenceSetMismatch);
    }

    let mut traversal_work = 0usize;
    let mut arm_work = 0usize;
    let mut retained_path_ordinals = 0usize;
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::sample(7, 2, traversal_work);
        crate::compiler::backend_regression::cap_attrib::sample(7, 4, arm_work);
        crate::compiler::backend_regression::cap_attrib::sample(7, 1, retained_path_ordinals);
    }
    let mut traversals = Vec::with_capacity(raw.traversals.len());
    for raw_entry in &raw.traversals {
        traversal_work = checked_traversal_work(traversal_work, 1, budgets)?;
        let matches = topology
            .traversal_invocations()
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                entry.owner_definition == raw_entry.occurrence.occurrence.owner_definition
                    && entry.primitive_node == raw_entry.occurrence.node
                    && entry.structural_occurrence
                        == raw_entry.occurrence.occurrence.structural_path
            })
            .collect::<Vec<_>>();
        let [(site_ordinal, w1)] = matches.as_slice() else {
            return Err(EffectPreparationError::MissingTraversalRelation);
        };
        let expected_kind = prepared_traversal_kind(w1)?;
        if expected_kind != raw_entry.kind || w1.callable_protocol != raw_entry.protocol {
            return Err(EffectPreparationError::TraversalAuthorityMismatch);
        }
        let canonical_protocol = topology
            .canonical_protocol_identity(w1.callable_protocol)
            .ok_or(EffectPreparationError::MissingCanonicalProtocol(
                w1.callable_protocol.index() as u32,
            ))?;
        let protocol = bind_protocol(topology, w1.callable_protocol, canonical_protocol)?;
        let source_scc = scc
            .for_definition(w1.owner_definition)
            .ok_or(EffectPreparationError::TraversalArmRelationMismatch)?;
        let source_record = scc
            .record(source_scc)
            .ok_or(EffectPreparationError::TraversalArmRelationMismatch)?;
        let source_identity = topology
            .canonical_definition_identity(w1.owner_definition)
            .ok_or(EffectPreparationError::TraversalArmRelationMismatch)?;
        let source_member = source_record
            .members
            .iter()
            .find(|member| &member.definition == source_identity)
            .map(|member| member.ordinal)
            .ok_or(EffectPreparationError::TraversalArmRelationMismatch)?;
        let disposition = prepare_traversal_disposition(
            source,
            scc,
            source_scc,
            source_member,
            w1,
            &mut traversal_work,
            &mut arm_work,
            budgets,
        )?;
        retained_path_ordinals = checked_path_ordinals(
            retained_path_ordinals,
            raw_entry
                .occurrence
                .occurrence
                .structural_path
                .len()
                .checked_add(w1.callback_component_path.len())
                .ok_or(EffectPreparationError::ControlPathOrdinalBudgetExceeded {
                    limit: budgets.max_inventory_path_ordinals,
                })?,
            budgets,
        )?;
        traversals.push(PreparedTraversalOccurrence {
            occurrence: raw_entry.occurrence.clone(),
            traversal_site_ordinal: u32::try_from(*site_ordinal).map_err(|_| {
                EffectPreparationError::ControlInventoryBudgetExceeded {
                    limit: budgets.max_control_inventory_entries,
                }
            })?,
            kind: expected_kind,
            callback_component_path: w1.callback_component_path.clone(),
            protocol,
            source_scc,
            source_member,
            disposition,
        });
    }
    fail_after(
        injected_failure,
        Ea3pControlPreparationStage::TraversalRelationValidation,
    )?;

    let mut iteration_work = 0usize;
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::sample(7, 3, iteration_work);
    }
    let raw_iteration_sites = raw
        .iterations
        .iter()
        .map(|entry| {
            (
                entry.occurrence.occurrence.owner_definition,
                entry.occurrence.node,
            )
        })
        .collect::<BTreeSet<_>>();
    let w1_iteration_sites = topology
        .iterations()
        .values()
        .map(|entry| (entry.owner_definition, entry.node))
        .collect::<BTreeSet<_>>();
    if raw_iteration_sites != w1_iteration_sites {
        return Err(EffectPreparationError::IterationOccurrenceSetMismatch);
    }
    let mut iterations = Vec::with_capacity(raw.iterations.len());
    for raw_entry in &raw.iterations {
        iteration_work = checked_iteration_work(iteration_work, 1, budgets)?;
        let w1_id = topology
            .iteration_at(
                raw_entry.occurrence.occurrence.owner_definition,
                raw_entry.occurrence.node,
            )
            .ok_or(EffectPreparationError::MissingIterationRelation)?;
        if w1_id != raw_entry.iteration {
            return Err(EffectPreparationError::IterationAuthorityMismatch);
        }
        let w1 = topology
            .iterations()
            .get(w1_id)
            .ok_or(EffectPreparationError::MissingIterationRelation)?;
        validate_iteration_relation(raw_entry, w1)?;
        let relative = raw_entry
            .step
            .occurrence
            .structural_path
            .strip_prefix(raw_entry.occurrence.occurrence.structural_path.as_ref())
            .ok_or(EffectPreparationError::IterationAuthorityMismatch)?;
        if relative.is_empty() {
            return Err(EffectPreparationError::IterationAuthorityMismatch);
        }
        retained_path_ordinals = checked_path_ordinals(
            retained_path_ordinals,
            raw_entry
                .occurrence
                .occurrence
                .structural_path
                .len()
                .checked_add(raw_entry.step.occurrence.structural_path.len())
                .and_then(|value| value.checked_add(relative.len()))
                .ok_or(EffectPreparationError::ControlPathOrdinalBudgetExceeded {
                    limit: budgets.max_inventory_path_ordinals,
                })?,
            budgets,
        )?;
        iterations.push(PreparedIterationOccurrence {
            occurrence: raw_entry.occurrence.clone(),
            iteration: w1_id,
            step: raw_entry.step.clone(),
            relative_step_path: relative.into(),
            capture_components: w1.capture_components,
        });
    }
    for (_, w1) in topology.iterations().iter() {
        iteration_work = checked_iteration_work(iteration_work, 1, budgets)?;
        if !raw.iterations.iter().any(|entry| {
            entry.occurrence.occurrence.owner_definition == w1.owner_definition
                && entry.occurrence.node == w1.node
        }) {
            return Err(EffectPreparationError::IterationOccurrenceSetMismatch);
        }
    }
    fail_after(
        injected_failure,
        Ea3pControlPreparationStage::IterationRelationValidation,
    )?;

    // Independent publication check: rescan EA-2 and compare complete expected
    // occurrence keys in both directions rather than trusting the inventory.
    let reconstructed = scan_control_occurrences(source, structural, budgets)?;
    if reconstructed.traversals != raw.traversals
        || reconstructed.iterations != raw.iterations
        || traversals
            .iter()
            .map(|entry| entry.occurrence.clone())
            .collect::<BTreeSet<_>>()
            != raw_traversal_keys
        || iterations
            .iter()
            .map(|entry| entry.occurrence.clone())
            .collect::<BTreeSet<_>>()
            != raw
                .iterations
                .iter()
                .map(|entry| entry.occurrence.clone())
                .collect()
    {
        return Err(EffectPreparationError::DuplicateControlOccurrence);
    }

    let aggregate = checked_work(
        structural.construction_work(),
        structural.path_ordinal_count(),
        budgets.max_aggregate_preparation_work,
    )?;
    let aggregate = checked_work(
        aggregate,
        structural.occurrence_count(),
        budgets.max_aggregate_preparation_work,
    )?;
    let aggregate = checked_work(
        aggregate,
        traversal_work,
        budgets.max_aggregate_preparation_work,
    )?;
    let aggregate = checked_work(
        aggregate,
        iteration_work,
        budgets.max_aggregate_preparation_work,
    )?;
    let aggregate = checked_work(aggregate, arm_work, budgets.max_aggregate_preparation_work)?;
    let aggregate = checked_work(
        aggregate,
        retained_path_ordinals,
        budgets.max_aggregate_preparation_work,
    )?;
    let _aggregate = checked_work(
        aggregate,
        scc.source_topology_bytes().len(),
        budgets.max_aggregate_preparation_work,
    )?;

    Ok(CompleteControlInventory {
        traversals: traversals.into_boxed_slice(),
        iterations: iterations.into_boxed_slice(),
        retained_path_ordinals,
    })
}

#[allow(clippy::too_many_arguments)]
fn prepare_traversal_disposition(
    source: &CallableMaterializedMonoCatProgram,
    scc: &CanonicalSccOperationalAuthorityV2,
    source_scc: OperationalSccId,
    source_member: u32,
    w1: &CallableTraversalInvocation,
    traversal_work: &mut usize,
    arm_work: &mut usize,
    budgets: Ea3pControlPreparationBudgets,
) -> Result<PreparedTraversalDisposition, EffectPreparationError> {
    let topology = source.callable_topology();
    let record = scc
        .record(source_scc)
        .ok_or(EffectPreparationError::TraversalArmRelationMismatch)?;
    let scc_kind = match prepared_traversal_kind(w1)? {
        PreparedTraversalKind::OptionMap => CanonicalTraversalKind::OptionMap,
        PreparedTraversalKind::VectorMap => CanonicalTraversalKind::VectorMap,
    };
    let invocation_matches = |path: &[u16], callback: &[u16]| {
        path == w1.structural_occurrence.as_ref() && callback == w1.callback_component_path.as_ref()
    };
    let relevant_internal = record
        .internal_edges
        .iter()
        .enumerate()
        .filter(|(_, edge)| {
            edge.source_member == source_member
                && invocation_matches(
                    &edge.invocation.path,
                    &edge.invocation.callback_component_path,
                )
                && matches!(
                    edge.edge_kind,
                    CanonicalCallEdgeKind::ClosedTraversalCandidate { .. }
                )
        })
        .collect::<Vec<_>>();
    let relevant_external = record
        .external_dependencies
        .iter()
        .enumerate()
        .filter(|(_, edge)| {
            edge.source_member == source_member
                && invocation_matches(
                    &edge.invocation.path,
                    &edge.invocation.callback_component_path,
                )
                && matches!(
                    edge.edge_kind,
                    CanonicalCallEdgeKind::ClosedTraversalCandidate { .. }
                )
        })
        .collect::<Vec<_>>();
    let relevant_open = record
        .open_dependencies
        .iter()
        .enumerate()
        .filter(|(_, dependency)| {
            dependency.source_member == source_member
                && invocation_matches(
                    &dependency.invocation.path,
                    &dependency.invocation.callback_component_path,
                )
                && matches!(
                    dependency.kind,
                    OpenDependencyKind::OptionTraversalCallback
                        | OpenDependencyKind::VectorTraversalCallback
                )
        })
        .collect::<Vec<_>>();
    *traversal_work = checked_traversal_work(
        *traversal_work,
        relevant_internal
            .len()
            .checked_add(relevant_external.len())
            .and_then(|value| value.checked_add(relevant_open.len()))
            .ok_or(
                EffectPreparationError::TraversalRelationWorkBudgetExceeded {
                    limit: budgets.max_traversal_relation_work,
                },
            )?,
        budgets,
    )?;

    match &w1.candidates {
        CallableCandidateKnowledge::Open => {
            if !relevant_internal.is_empty()
                || !relevant_external.is_empty()
                || relevant_open.len() != 1
            {
                return Err(EffectPreparationError::OpenTraversalRelationMismatch);
            }
            let (ordinal, dependency) = relevant_open[0];
            let expected_kind = match scc_kind {
                CanonicalTraversalKind::OptionMap => OpenDependencyKind::OptionTraversalCallback,
                CanonicalTraversalKind::VectorMap => OpenDependencyKind::VectorTraversalCallback,
            };
            let canonical_protocol = topology
                .canonical_protocol_identity(w1.callable_protocol)
                .ok_or(EffectPreparationError::OpenTraversalRelationMismatch)?;
            if dependency.kind != expected_kind || &dependency.protocol != canonical_protocol {
                return Err(EffectPreparationError::OpenTraversalRelationMismatch);
            }
            Ok(PreparedTraversalDisposition::Open {
                dependency_ordinal: u32::try_from(ordinal)
                    .map_err(|_| EffectPreparationError::OpenTraversalRelationMismatch)?,
            })
        }
        CallableCandidateKnowledge::Closed { candidates } => {
            if !relevant_open.is_empty()
                || relevant_internal.len() + relevant_external.len() != candidates.len()
            {
                return Err(EffectPreparationError::TraversalArmRelationMismatch);
            }
            let mut arms = Vec::with_capacity(candidates.len());
            let mut seen = BTreeSet::new();
            for (expected_ordinal, candidate) in candidates.iter().enumerate() {
                *arm_work = checked_arm_work(*arm_work, 1, budgets)?;
                if candidate.ordinal != expected_ordinal as u32 || !seen.insert(candidate.ordinal) {
                    return Err(EffectPreparationError::TraversalArmRelationMismatch);
                }
                if source
                    .module()
                    .callable_signatures
                    .by_definition
                    .get(candidate.definition)
                    .and_then(|entry| *entry)
                    != Some(w1.callable_protocol)
                {
                    return Err(EffectPreparationError::TraversalArmRelationMismatch);
                }
                let candidate_identity = topology
                    .canonical_definition_identity(candidate.definition)
                    .cloned()
                    .ok_or(EffectPreparationError::TraversalArmRelationMismatch)?;
                let target_scc = scc
                    .for_definition(candidate.definition)
                    .ok_or(EffectPreparationError::TraversalArmRelationMismatch)?;
                let target_record = scc
                    .record(target_scc)
                    .ok_or(EffectPreparationError::TraversalArmRelationMismatch)?;
                let target_member = target_record
                    .members
                    .iter()
                    .find(|member| member.definition == candidate_identity)
                    .map(|member| member.ordinal)
                    .ok_or(EffectPreparationError::TraversalArmRelationMismatch)?;

                let internal = relevant_internal
                    .iter()
                    .filter(|(_, edge)| {
                        edge.edge_kind
                            == CanonicalCallEdgeKind::ClosedTraversalCandidate { kind: scc_kind }
                            && edge.dispatch_arm == Some(candidate.ordinal)
                            && edge.target_member == target_member
                    })
                    .collect::<Vec<_>>();
                let external = relevant_external
                    .iter()
                    .filter(|(_, edge)| {
                        edge.edge_kind
                            == CanonicalCallEdgeKind::ClosedTraversalCandidate { kind: scc_kind }
                            && edge.dispatch_arm == Some(candidate.ordinal)
                            && edge.target == candidate_identity
                    })
                    .collect::<Vec<_>>();
                let resolution = match (internal.as_slice(), external.as_slice()) {
                    ([(edge_ordinal, _)], []) if target_scc == source_scc => {
                        PreparedTraversalArmResolution::Internal {
                            edge_ordinal: u32::try_from(*edge_ordinal).map_err(|_| {
                                EffectPreparationError::TraversalArmRelationMismatch
                            })?,
                            target_scc,
                            target_member,
                        }
                    }
                    ([], [(edge_ordinal, _)]) if target_scc != source_scc => {
                        PreparedTraversalArmResolution::External {
                            edge_ordinal: u32::try_from(*edge_ordinal).map_err(|_| {
                                EffectPreparationError::TraversalArmRelationMismatch
                            })?,
                            target_scc,
                            target: candidate_identity.clone(),
                        }
                    }
                    _ => return Err(EffectPreparationError::TraversalArmRelationMismatch),
                };
                arms.push(PreparedTraversalArm {
                    ordinal: candidate.ordinal,
                    candidate: candidate_identity,
                    resolution,
                });
            }
            if seen.len() != candidates.len() {
                return Err(EffectPreparationError::TraversalArmRelationMismatch);
            }
            Ok(PreparedTraversalDisposition::Closed(
                arms.into_boxed_slice(),
            ))
        }
    }
}

fn validate_iteration_relation(
    raw: &RawIterationOccurrence,
    w1: &CallableIteration,
) -> Result<(), EffectPreparationError> {
    if w1.owner_definition != raw.occurrence.occurrence.owner_definition
        || w1.node != raw.occurrence.node
        || w1.step != raw.step.node
        || raw.step.occurrence.owner_definition != w1.owner_definition
        || !raw
            .step
            .occurrence
            .structural_path
            .starts_with(raw.occurrence.occurrence.structural_path.as_ref())
    {
        return Err(EffectPreparationError::IterationAuthorityMismatch);
    }
    Ok(())
}

fn prepared_traversal_kind(
    invocation: &CallableTraversalInvocation,
) -> Result<PreparedTraversalKind, EffectPreparationError> {
    match invocation.primitive {
        PrimitiveId::OptionMap => Ok(PreparedTraversalKind::OptionMap),
        PrimitiveId::VectorMap => Ok(PreparedTraversalKind::VectorMap),
        _ => Err(EffectPreparationError::TraversalAuthorityMismatch),
    }
}

fn checked_work(
    current: usize,
    added: usize,
    limit: usize,
) -> Result<usize, EffectPreparationError> {
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::arithmetic_attempt(
            7,
            6,
            current,
            &[added],
            limit,
            &EffectPreparationError::AggregatePreparationWorkBudgetExceeded { limit: limit },
        );
    }

    let next = current
        .checked_add(added)
        .ok_or(EffectPreparationError::AggregatePreparationWorkBudgetExceeded { limit })?;

    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::raw(7, 6, next);
    }
    if next > limit {
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::refusal(
                7,
                6,
                current,
                added,
                Some(next),
                limit,
                &(EffectPreparationError::AggregatePreparationWorkBudgetExceeded { limit }),
            );
        }

        return Err(EffectPreparationError::AggregatePreparationWorkBudgetExceeded { limit });
    }
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::sample(7, 6, next);
    }

    Ok(next)
}

fn checked_traversal_work(
    current: usize,
    added: usize,
    budgets: Ea3pControlPreparationBudgets,
) -> Result<usize, EffectPreparationError> {
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::arithmetic_attempt(
            7,
            2,
            current,
            &[added],
            budgets.max_traversal_relation_work,
            &EffectPreparationError::TraversalRelationWorkBudgetExceeded {
                limit: budgets.max_traversal_relation_work,
            },
        );
    }

    let next = current.checked_add(added).ok_or(
        EffectPreparationError::TraversalRelationWorkBudgetExceeded {
            limit: budgets.max_traversal_relation_work,
        },
    )?;

    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::raw(7, 2, next);
    }
    if next > budgets.max_traversal_relation_work {
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::refusal(
                7,
                2,
                0,
                0,
                Some(next),
                budgets.max_traversal_relation_work,
                &(EffectPreparationError::TraversalRelationWorkBudgetExceeded {
                    limit: budgets.max_traversal_relation_work,
                }),
            );
        }

        return Err(
            EffectPreparationError::TraversalRelationWorkBudgetExceeded {
                limit: budgets.max_traversal_relation_work,
            },
        );
    }
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::sample(7, 2, next);
    }

    Ok(next)
}

fn checked_iteration_work(
    current: usize,
    added: usize,
    budgets: Ea3pControlPreparationBudgets,
) -> Result<usize, EffectPreparationError> {
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::arithmetic_attempt(
            7,
            3,
            current,
            &[added],
            budgets.max_iteration_relation_work,
            &EffectPreparationError::IterationRelationWorkBudgetExceeded {
                limit: budgets.max_iteration_relation_work,
            },
        );
    }

    let next = current.checked_add(added).ok_or(
        EffectPreparationError::IterationRelationWorkBudgetExceeded {
            limit: budgets.max_iteration_relation_work,
        },
    )?;

    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::raw(7, 3, next);
    }
    if next > budgets.max_iteration_relation_work {
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::refusal(
                7,
                3,
                0,
                0,
                Some(next),
                budgets.max_iteration_relation_work,
                &(EffectPreparationError::IterationRelationWorkBudgetExceeded {
                    limit: budgets.max_iteration_relation_work,
                }),
            );
        }

        return Err(
            EffectPreparationError::IterationRelationWorkBudgetExceeded {
                limit: budgets.max_iteration_relation_work,
            },
        );
    }
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::sample(7, 3, next);
    }

    Ok(next)
}

fn checked_arm_work(
    current: usize,
    added: usize,
    budgets: Ea3pControlPreparationBudgets,
) -> Result<usize, EffectPreparationError> {
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::arithmetic_attempt(
            7,
            4,
            current,
            &[added],
            budgets.max_candidate_arm_relation_work,
            &EffectPreparationError::CandidateArmRelationWorkBudgetExceeded {
                limit: budgets.max_candidate_arm_relation_work,
            },
        );
    }

    let next = current.checked_add(added).ok_or(
        EffectPreparationError::CandidateArmRelationWorkBudgetExceeded {
            limit: budgets.max_candidate_arm_relation_work,
        },
    )?;

    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::raw(7, 4, next);
    }
    if next > budgets.max_candidate_arm_relation_work {
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::refusal(
                7,
                4,
                0,
                0,
                Some(next),
                budgets.max_candidate_arm_relation_work,
                &(EffectPreparationError::CandidateArmRelationWorkBudgetExceeded {
                    limit: budgets.max_candidate_arm_relation_work,
                }),
            );
        }

        return Err(
            EffectPreparationError::CandidateArmRelationWorkBudgetExceeded {
                limit: budgets.max_candidate_arm_relation_work,
            },
        );
    }
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::sample(7, 4, next);
    }

    Ok(next)
}

fn checked_path_ordinals(
    current: usize,
    added: usize,
    budgets: Ea3pControlPreparationBudgets,
) -> Result<usize, EffectPreparationError> {
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::arithmetic_attempt(
            7,
            1,
            current,
            &[added],
            budgets.max_inventory_path_ordinals,
            &EffectPreparationError::ControlPathOrdinalBudgetExceeded {
                limit: budgets.max_inventory_path_ordinals,
            },
        );
    }

    let next = current.checked_add(added).ok_or(
        EffectPreparationError::ControlPathOrdinalBudgetExceeded {
            limit: budgets.max_inventory_path_ordinals,
        },
    )?;

    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::raw(7, 1, next);
    }
    if next > budgets.max_inventory_path_ordinals {
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::refusal(
                7,
                1,
                current,
                added,
                Some(next),
                budgets.max_inventory_path_ordinals,
                &(EffectPreparationError::ControlPathOrdinalBudgetExceeded {
                    limit: budgets.max_inventory_path_ordinals,
                }),
            );
        }

        return Err(EffectPreparationError::ControlPathOrdinalBudgetExceeded {
            limit: budgets.max_inventory_path_ordinals,
        });
    }
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::sample(7, 1, next);
    }

    Ok(next)
}

fn fail_after(
    injected: Option<Ea3pControlPreparationStage>,
    stage: Ea3pControlPreparationStage,
) -> Result<(), EffectPreparationError> {
    if injected == Some(stage) {
        Err(EffectPreparationError::InjectedControlPreparationFailure(
            stage,
        ))
    } else {
        Ok(())
    }
}

impl TopologyBoundOperationalBoundsBuilder<'_> {
    pub(crate) fn insert_declared_contract(
        &mut self,
        local: CallableEntrySignatureId,
        supplied_canonical: &CanonicalCallableProtocolIdentity,
        summary: &OperationalSummary,
    ) -> Result<TopologyBoundOperationalBoundId, EffectPreparationError> {
        self.insert(
            local,
            supplied_canonical,
            summary,
            OperationalBoundClaimOriginKind::DeclaredProtocolContract,
        )
    }

    #[cfg(test)]
    pub(crate) fn insert_fixture_contract_with_origin(
        &mut self,
        local: CallableEntrySignatureId,
        supplied_canonical: &CanonicalCallableProtocolIdentity,
        summary: &OperationalSummary,
        origin_kind: OperationalBoundClaimOriginKind,
    ) -> Result<TopologyBoundOperationalBoundId, EffectPreparationError> {
        TopologyBoundOperationalBoundsBuilder::insert(
            self,
            local,
            supplied_canonical,
            summary,
            origin_kind,
        )
    }

    fn insert(
        &mut self,
        local: CallableEntrySignatureId,
        supplied_canonical: &CanonicalCallableProtocolIdentity,
        summary: &OperationalSummary,
        origin_kind: OperationalBoundClaimOriginKind,
    ) -> Result<TopologyBoundOperationalBoundId, EffectPreparationError> {
        #[cfg(test)]
        let _g2_session = crate::compiler::backend_regression::cap_attrib::enter_meter(
            6,
            self.session.g2_meter,
            "ea3:insert-bound-record",
        );

        let local_key = local.index() as u32;
        let result = self.prepare_record(local, supplied_canonical, summary, origin_kind);
        let record = match result {
            Ok(record) => record,
            Err(error) => {
                self.session.failed_explicit_attempts.insert(local_key);
                return Err(error);
            }
        };

        if let Some((_, previous)) = self
            .session
            .staged_records
            .iter()
            .enumerate()
            .find(|(_, previous)| previous.protocol.local == local)
        {
            self.session.failed_explicit_attempts.insert(local_key);
            if previous == &record {
                return Err(EffectPreparationError::DuplicateOperationalBound(local_key));
            }
            return Err(EffectPreparationError::ConflictingOperationalBound(
                local_key,
            ));
        }

        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::raw(
                6,
                1,
                self.session.staged_records.len(),
            );
        }
        if self.session.staged_records.len() >= self.session.budgets.max_records {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::refusal(
                    6,
                    1,
                    self.session.staged_records.len(),
                    1,
                    Some(self.session.staged_records.len()),
                    self.session.budgets.max_records,
                    &(EffectPreparationError::RecordBudgetExceeded {
                        limit: self.session.budgets.max_records,
                    }),
                );
            }

            self.session.failed_explicit_attempts.insert(local_key);
            return Err(EffectPreparationError::RecordBudgetExceeded {
                limit: self.session.budgets.max_records,
            });
        }
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::sample(
                6,
                1,
                self.session.staged_records.len(),
            );
        }

        let id = TopologyBoundOperationalBoundId(
            u32::try_from(self.session.staged_records.len()).map_err(|_| {
                EffectPreparationError::RecordBudgetExceeded {
                    limit: self.session.budgets.max_records,
                }
            })?,
        );
        self.session.staged_records.push(record);
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::sample(
                6,
                1,
                self.session.staged_records.len(),
            );
        }

        self.session.failed_explicit_attempts.remove(&local_key);
        Ok(id)
    }

    fn prepare_record(
        &self,
        local: CallableEntrySignatureId,
        supplied_canonical: &CanonicalCallableProtocolIdentity,
        summary: &OperationalSummary,
        origin_kind: OperationalBoundClaimOriginKind,
    ) -> Result<TopologyBoundOperationalBoundRecord, EffectPreparationError> {
        #[cfg(test)]
        let _g2_session = crate::compiler::backend_regression::cap_attrib::enter_meter(
            6,
            self.session.g2_meter,
            "ea3:prepare-bound-record",
        );

        if self.session.sealed.is_some() {
            return Err(EffectPreparationError::SessionAlreadySealed);
        }
        let protocol = bind_protocol(
            self.session.source.callable_topology(),
            local,
            supplied_canonical,
        )?;
        let origin = OperationalBoundClaimOrigin::from_sealed_source(
            origin_kind,
            &protocol.canonical,
            self.session.budgets.max_origin_bytes,
        )?;
        if !origin.validates_relation(&protocol) {
            return Err(EffectPreparationError::ClaimOriginProtocolMismatch);
        }
        let contract = CanonicalOperationalSummary::explicit_contract(
            summary,
            self.session.budgets.expression,
        )?;
        let projected = self
            .session
            .staged_records
            .iter()
            .map(record_canonical_size)
            .sum::<usize>()
            .saturating_add(record_canonical_size_parts(&protocol, &contract, &origin));

        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::raw(6, 2, projected);
        }
        if projected > self.session.budgets.max_aggregate_canonical_bytes {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::refusal(
                    6,
                    2,
                    0,
                    0,
                    Some(projected),
                    self.session.budgets.max_aggregate_canonical_bytes,
                    &(EffectPreparationError::AggregateCanonicalBudgetExceeded {
                        limit: self.session.budgets.max_aggregate_canonical_bytes,
                    }),
                );
            }

            return Err(EffectPreparationError::AggregateCanonicalBudgetExceeded {
                limit: self.session.budgets.max_aggregate_canonical_bytes,
            });
        }
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::sample(6, 2, projected);
        }

        Ok(TopologyBoundOperationalBoundRecord {
            protocol,
            contract,
            origin,
        })
    }
}

fn bind_protocol(
    topology: &CallableTopology,
    local: CallableEntrySignatureId,
    supplied_canonical: &CanonicalCallableProtocolIdentity,
) -> Result<TopologyBoundProtocolRef, EffectPreparationError> {
    let local_key = local.index() as u32;
    let actual = topology
        .canonical_protocol_identity(local)
        .ok_or(EffectPreparationError::MissingCanonicalProtocol(local_key))?;
    if actual != supplied_canonical {
        return Err(EffectPreparationError::ProtocolCoordinateMismatch(
            local_key,
        ));
    }
    let ordinal = topology
        .canonical_protocol_identities()
        .position(|(candidate, _)| candidate == local)
        .ok_or(EffectPreparationError::MissingCanonicalProtocol(local_key))?;
    Ok(TopologyBoundProtocolRef {
        local,
        canonical: actual.clone(),
        topology_ordinal: u32::try_from(ordinal)
            .map_err(|_| EffectPreparationError::MissingCanonicalProtocol(local_key))?,
    })
}

fn encode_sealed_bounds(
    topology: &CallableTopology,
    ea1: &SealedEa1LocalOperationalSemanticsAuthority,
    summary_schema: &OperationalSummarySchemaIdentity,
    origin_schema: &OperationalBoundClaimOriginSchemaIdentity,
    profile: OperationalBoundProfileIdentity,
    records: &[TopologyBoundOperationalBoundRecord],
    max_bytes: usize,
) -> Result<Box<[u8]>, EffectPreparationError> {
    let mut bytes = authority_header(SEALED_BOUNDS_DOMAIN);
    put_bytes(&mut bytes, topology.canonical_bytes());
    put_fingerprint(&mut bytes, topology.fingerprint().0);
    put_bytes(&mut bytes, &ea1.primitive_registry.canonical_bytes);
    put_bytes(&mut bytes, &ea1.node_profile.canonical_bytes);
    put_bytes(&mut bytes, &summary_schema.canonical_bytes);
    put_bytes(&mut bytes, &origin_schema.canonical_bytes);
    bytes.push(match profile {
        OperationalBoundProfileIdentity::ExactOrMaximalUnknownV1 => 0x01,
    });
    put_len(&mut bytes, records.len());
    for record in records {
        bytes.push(0xc1);
        bytes.extend_from_slice(&record.protocol.topology_ordinal.to_le_bytes());
        put_bytes(&mut bytes, record.protocol.canonical.canonical_bytes());
        put_bytes(&mut bytes, &record.contract.canonical_bytes);
        put_bytes(&mut bytes, &record.origin.canonical_bytes);
        bytes.push(0x1c);

        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::raw(6, 2, bytes.len());
        }
        if bytes.len() > max_bytes {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::refusal(
                    6,
                    2,
                    0,
                    0,
                    Some(bytes.len()),
                    max_bytes,
                    &(EffectPreparationError::AggregateCanonicalBudgetExceeded {
                        limit: max_bytes,
                    }),
                );
            }

            return Err(EffectPreparationError::AggregateCanonicalBudgetExceeded {
                limit: max_bytes,
            });
        }
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::sample(6, 2, bytes.len());
        }
    }
    // The header contributes bytes even when there are no explicit records.
    // Keep the per-record checks above and check the complete snapshot as well.
    if bytes.len() > max_bytes {
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::raw(6, 2, bytes.len());
            crate::compiler::backend_regression::cap_attrib::refusal(
                6,
                2,
                0,
                0,
                Some(bytes.len()),
                max_bytes,
                &(EffectPreparationError::AggregateCanonicalBudgetExceeded { limit: max_bytes }),
            );
        }

        return Err(EffectPreparationError::AggregateCanonicalBudgetExceeded { limit: max_bytes });
    }
    Ok(bytes.into_boxed_slice())
}

fn record_canonical_size(record: &TopologyBoundOperationalBoundRecord) -> usize {
    record_canonical_size_parts(&record.protocol, &record.contract, &record.origin)
}

fn record_canonical_size_parts(
    protocol: &TopologyBoundProtocolRef,
    contract: &CanonicalOperationalSummary,
    origin: &OperationalBoundClaimOrigin,
) -> usize {
    2 + 4
        + 8
        + protocol.canonical.canonical_bytes().len()
        + 8
        + contract.canonical_bytes.len()
        + 8
        + origin.canonical_bytes.len()
}

fn put_fingerprint(bytes: &mut Vec<u8>, lanes: [u64; 4]) {
    for lane in lanes {
        bytes.extend_from_slice(&lane.to_le_bytes());
    }
}

impl SealedEa1LocalOperationalSemanticsAuthority {
    pub(crate) fn reconstruct() -> Result<Self, EffectPreparationError> {
        Ok(Self {
            primitive_registry: PrimitiveOperationalRegistryIdentity::reconstruct()?,
            node_profile: LocalNodeSemanticsProfileIdentity::reconstruct()?,
        })
    }

    pub(crate) fn primitive_registry(&self) -> &PrimitiveOperationalRegistryIdentity {
        &self.primitive_registry
    }

    pub(crate) fn primitive_registry_canonical_bytes(&self) -> &[u8] {
        &self.primitive_registry.canonical_bytes
    }

    pub(crate) fn node_profile(&self) -> &LocalNodeSemanticsProfileIdentity {
        &self.node_profile
    }

    pub(crate) fn validate_against_executable(&self) -> Result<(), EffectPreparationError> {
        let reconstructed = Self::reconstruct()?;
        if !self
            .primitive_registry
            .collision_checked_equal(&reconstructed.primitive_registry)?
            || !self
                .node_profile
                .collision_checked_equal(&reconstructed.node_profile)?
        {
            return Err(EffectPreparationError::ExecutableRuleIdentityDrift);
        }
        Ok(())
    }

    /// Derives one occurrence's local facts through the same exhaustive
    /// executable dispatch represented by this sealed authority. Callers must
    /// validate the complete paired authority before beginning a transaction.
    pub(crate) fn derive_local_facts(
        &self,
        node: &MonoCatNode,
    ) -> Result<LocalOperationalFacts, crate::compiler::effect_audit::LocalOperationalFactError>
    {
        EffectAudit::local_facts(node)
    }
}

impl CanonicalOperationalSummary {
    pub(crate) fn explicit_contract(
        summary: &OperationalSummary,
        limits: OperationalEncodingLimits,
    ) -> Result<Self, EffectPreparationError> {
        reject_recursive_scc(summary)?;
        let mut bytes = authority_header(SUMMARY_SCHEMA_DOMAIN);
        encode_summary(summary, &mut bytes, limits)?;
        let canonical_bytes = bytes.into_boxed_slice();
        let fingerprint = stable_fingerprint(SUMMARY_SCHEMA_DOMAIN, &canonical_bytes);
        Ok(Self {
            summary: summary.clone(),
            canonical_bytes,
            fingerprint,
        })
    }

    pub(crate) fn summary(&self) -> &OperationalSummary {
        &self.summary
    }

    pub(crate) fn canonical_bytes(&self) -> &[u8] {
        &self.canonical_bytes
    }
}

impl OperationalBoundProfileV1 {
    pub(crate) fn accepts(
        self,
        claim: &OperationalSummary,
        observed: &OperationalSummary,
    ) -> Result<(), EffectPreparationError> {
        let effect_ok = matches!(claim.effects, SemanticEffectExpr::UnknownOrdered)
            || claim.effects == observed.effects;
        let failure_ok = matches!(
            claim.failure.ordered_failures,
            OrderedFailureExpr::UnknownOrdered
        ) || claim.failure.ordered_failures == observed.failure.ordered_failures;
        let resource_ok = matches!(claim.resources, ResourceObservationExpr::UnknownOrdered)
            || claim.resources == observed.resources;
        let totality_ok = match claim.failure.totality {
            Totality::Unknown => true,
            Totality::ProvenTotal => observed.failure.totality == Totality::ProvenTotal,
            Totality::StatusPartial => matches!(
                observed.failure.totality,
                Totality::ProvenTotal | Totality::StatusPartial
            ),
            Totality::GeneralRecursive => matches!(
                observed.failure.totality,
                Totality::ProvenTotal | Totality::StatusPartial | Totality::GeneralRecursive
            ),
        };
        if effect_ok && failure_ok && resource_ok && totality_ok {
            Ok(())
        } else {
            Err(EffectPreparationError::OperationalClaimExceeded)
        }
    }
}

impl TopologyBoundProtocolRef {
    pub(crate) fn local(&self) -> CallableEntrySignatureId {
        self.local
    }

    pub(crate) fn canonical(&self) -> &CanonicalCallableProtocolIdentity {
        &self.canonical
    }

    pub(crate) fn topology_ordinal(&self) -> u32 {
        self.topology_ordinal
    }
}

impl TopologyBoundOperationalBoundId {
    pub(crate) fn index(self) -> u32 {
        self.0
    }
}

impl TopologyBoundOperationalBoundRecord {
    pub(crate) fn protocol(&self) -> &TopologyBoundProtocolRef {
        &self.protocol
    }

    pub(crate) fn contract(&self) -> &CanonicalOperationalSummary {
        &self.contract
    }

    pub(crate) fn origin(&self) -> &OperationalBoundClaimOrigin {
        &self.origin
    }
}

impl OperationalBoundClaimOrigin {
    pub(crate) fn kind(&self) -> OperationalBoundClaimOriginKind {
        self.kind
    }

    pub(crate) fn canonical_bytes(&self) -> &[u8] {
        &self.canonical_bytes
    }
}

impl SealedTopologyBoundOperationalContracts {
    pub(crate) fn records(
        &self,
    ) -> impl ExactSizeIterator<
        Item = (
            TopologyBoundOperationalBoundId,
            &TopologyBoundOperationalBoundRecord,
        ),
    > {
        self.records.iter().enumerate().map(|(index, record)| {
            (
                TopologyBoundOperationalBoundId(
                    u32::try_from(index)
                        .expect("sealed bounds count was checked before publication"),
                ),
                record,
            )
        })
    }

    pub(crate) fn canonical_bytes(&self) -> &[u8] {
        &self.canonical_bytes
    }

    pub(crate) fn summary_schema_bytes(&self) -> &[u8] {
        &self.summary_schema.canonical_bytes
    }

    pub(crate) fn claim_origin_schema_bytes(&self) -> &[u8] {
        &self.origin_schema.canonical_bytes
    }

    pub(crate) fn ea1(&self) -> &SealedEa1LocalOperationalSemanticsAuthority {
        &self.ea1
    }

    pub(crate) fn record(
        &self,
        id: TopologyBoundOperationalBoundId,
    ) -> Option<&TopologyBoundOperationalBoundRecord> {
        self.records.get(id.0 as usize)
    }

    pub(crate) fn profile(&self) -> OperationalBoundProfileV1 {
        match self.profile {
            OperationalBoundProfileIdentity::ExactOrMaximalUnknownV1 => {
                OperationalBoundProfileV1::ExactOrMaximalUnknown
            }
        }
    }

    pub(crate) fn finalization_count(&self) -> u8 {
        self.finalization_count
    }

    pub(crate) fn validate_source(
        &self,
        source: &CallableMaterializedMonoCatProgram,
    ) -> Result<(), EffectPreparationError> {
        if self.source_topology_bytes.as_ref() != source.callable_topology().canonical_bytes()
            || self.source_topology_fingerprint != source.callable_topology().fingerprint()
        {
            return Err(EffectPreparationError::TopologyAuthorityMismatch);
        }
        self.ea1.validate_against_executable()?;
        Ok(())
    }

    pub(crate) fn lookup_with_canonical(
        &self,
        local: CallableEntrySignatureId,
        canonical: &CanonicalCallableProtocolIdentity,
        topology_ordinal: u32,
    ) -> Result<ResolvedOpenProtocolAuthority, EffectPreparationError> {
        if let Some(id) = self.by_local.get(&(local.index() as u32)).copied() {
            let record = self
                .record(id)
                .ok_or(EffectPreparationError::ImportedAuthorityMismatch)?;
            if record.protocol.local != local
                || &record.protocol.canonical != canonical
                || record.protocol.topology_ordinal != topology_ordinal
            {
                return Err(EffectPreparationError::ProtocolCoordinateMismatch(
                    local.index() as u32,
                ));
            }
            Ok(ResolvedOpenProtocolAuthority::ExplicitBound(id))
        } else {
            Ok(ResolvedOpenProtocolAuthority::MaximalUnknown {
                protocol: TopologyBoundProtocolRef {
                    local,
                    canonical: canonical.clone(),
                    topology_ordinal,
                },
            })
        }
    }
}

fn authority_header(domain: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(domain.len() + 16);
    put_bytes(&mut bytes, domain);
    bytes.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    bytes
}

fn census_header(
    domain: &[u8],
    count: usize,
    row_bound: usize,
) -> Result<Vec<u8>, EffectPreparationError> {
    let capacity = count
        .checked_mul(row_bound)
        .and_then(|n| n.checked_add(domain.len()))
        .and_then(|n| n.checked_add(18))
        .ok_or(EffectPreparationError::CanonicalByteBudgetExceeded { limit: usize::MAX })?;
    let mut bytes = Vec::with_capacity(capacity);
    put_bytes(&mut bytes, domain);
    bytes.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    Ok(bytes)
}

fn validate_authority_header(
    bytes: &[u8],
    expected_domain: &[u8],
) -> Result<(), EffectPreparationError> {
    let domain_len = bytes
        .get(..8)
        .and_then(|encoded| encoded.try_into().ok())
        .map(u64::from_le_bytes)
        .and_then(|len| usize::try_from(len).ok())
        .ok_or(EffectPreparationError::AuthorityVersionMismatch)?;
    let domain_end = 8usize
        .checked_add(domain_len)
        .ok_or(EffectPreparationError::AuthorityVersionMismatch)?;
    let version_end = domain_end
        .checked_add(2)
        .ok_or(EffectPreparationError::AuthorityVersionMismatch)?;
    if bytes.get(8..domain_end) != Some(expected_domain) {
        return Err(EffectPreparationError::AuthorityVersionMismatch);
    }
    let version = bytes
        .get(domain_end..version_end)
        .and_then(|encoded| encoded.try_into().ok())
        .map(u16::from_le_bytes)
        .ok_or(EffectPreparationError::AuthorityVersionMismatch)?;
    if version != IDENTITY_VERSION {
        return Err(EffectPreparationError::AuthorityVersionMismatch);
    }
    Ok(())
}

fn primitive_tag(primitive: PrimitiveId) -> u8 {
    match primitive {
        PrimitiveId::I64AddChecked => 0x01,
        PrimitiveId::I64AddWrapping => 0x02,
        PrimitiveId::I64AddSaturating => 0x03,
        PrimitiveId::I64SubChecked => 0x04,
        PrimitiveId::I64SubWrapping => 0x05,
        PrimitiveId::I64SubSaturating => 0x06,
        PrimitiveId::I64MulChecked => 0x07,
        PrimitiveId::I64MulWrapping => 0x08,
        PrimitiveId::I64MulSaturating => 0x09,
        PrimitiveId::I64NegChecked => 0x0a,
        PrimitiveId::I64NegWrapping => 0x0b,
        PrimitiveId::I64NegSaturating => 0x0c,
        PrimitiveId::I64DivChecked => 0x0d,
        PrimitiveId::I64ModChecked => 0x0e,
        PrimitiveId::I64ShiftLeftChecked => 0x0f,
        PrimitiveId::I64ShiftRightChecked => 0x10,
        PrimitiveId::I64Eq => 0x11,
        PrimitiveId::I64Ne => 0x12,
        PrimitiveId::I64Lt => 0x13,
        PrimitiveId::I64Le => 0x14,
        PrimitiveId::I64Gt => 0x15,
        PrimitiveId::I64Ge => 0x16,
        PrimitiveId::BoolAnd => 0x17,
        PrimitiveId::BoolOr => 0x18,
        PrimitiveId::BoolNot => 0x19,
        PrimitiveId::OptionMap => 0x1a,
        PrimitiveId::VectorMap => 0x1b,
    }
}

fn encode_node_rule(rule: LocalNodeSemanticsRule, bytes: &mut Vec<u8>) {
    bytes.push(0xa1);
    bytes.push(rule.canonical_tag());
    let (composition, parameter) = match rule {
        LocalNodeSemanticsRule::Identity
        | LocalNodeSemanticsRule::Fst
        | LocalNodeSemanticsRule::Snd
        | LocalNodeSemanticsRule::Unit
        | LocalNodeSemanticsRule::Inl
        | LocalNodeSemanticsRule::Inr
        | LocalNodeSemanticsRule::Constant
        | LocalNodeSemanticsRule::CurrentClosure => (OperationalComposition::Leaf, 0x00),
        LocalNodeSemanticsRule::Compose => (OperationalComposition::InnerThenOuter, 0x00),
        LocalNodeSemanticsRule::Fanout => (OperationalComposition::LeftThenRight, 0x00),
        LocalNodeSemanticsRule::Case => (OperationalComposition::SelectedBranch, 0x00),
        LocalNodeSemanticsRule::Select | LocalNodeSemanticsRule::If => {
            (OperationalComposition::ConditionThenSelectedBranch, 0x00)
        }
        LocalNodeSemanticsRule::Primitive => (OperationalComposition::Leaf, 0x01),
        LocalNodeSemanticsRule::EvidenceOperation => (OperationalComposition::Leaf, 0xff),
        LocalNodeSemanticsRule::Curry => (OperationalComposition::CallableConstruction, 0x02),
        LocalNodeSemanticsRule::Uncurry => (OperationalComposition::CallableConstruction, 0x00),
        LocalNodeSemanticsRule::Eval => (
            OperationalComposition::EvaluateClosureAndArgumentsThenIndirectCall,
            0x00,
        ),
        LocalNodeSemanticsRule::ApplyStatic => (
            OperationalComposition::EvaluateArgumentsThenDirectCall,
            0x00,
        ),
        LocalNodeSemanticsRule::Fix => {
            (OperationalComposition::RecursiveCallableConstruction, 0x00)
        }
        LocalNodeSemanticsRule::TailRec => (OperationalComposition::TailCall, 0x00),
        LocalNodeSemanticsRule::Iterate => (OperationalComposition::RepeatStep, 0x03),
        LocalNodeSemanticsRule::CaptureAccess | LocalNodeSemanticsRule::Metadata => {
            (OperationalComposition::TransparentChild, 0x00)
        }
        LocalNodeSemanticsRule::Drop | LocalNodeSemanticsRule::RcInc => {
            (OperationalComposition::OwnershipBookkeeping, 0x00)
        }
    };
    bytes.push(composition_tag(composition));
    bytes.push(parameter);
    bytes.push(0x1a);
}

fn encode_local_facts(
    facts: &LocalOperationalFacts,
    bytes: &mut Vec<u8>,
    limits: OperationalEncodingLimits,
) -> Result<(), EffectPreparationError> {
    bytes.push(composition_tag(facts.composition));
    encode_summary(&facts.intrinsic, bytes, limits)
}

fn composition_tag(composition: OperationalComposition) -> u8 {
    match composition {
        OperationalComposition::Leaf => 0x01,
        OperationalComposition::InnerThenOuter => 0x02,
        OperationalComposition::LeftThenRight => 0x03,
        OperationalComposition::SelectedBranch => 0x04,
        OperationalComposition::ConditionThenSelectedBranch => 0x05,
        OperationalComposition::TransparentChild => 0x06,
        OperationalComposition::EvaluateClosureAndArgumentsThenIndirectCall => 0x07,
        OperationalComposition::EvaluateArgumentsThenDirectCall => 0x08,
        OperationalComposition::CallableConstruction => 0x09,
        OperationalComposition::RecursiveCallableConstruction => 0x0a,
        OperationalComposition::TailCall => 0x0b,
        OperationalComposition::RepeatStep => 0x0c,
        OperationalComposition::OptionTraversal => 0x0d,
        OperationalComposition::VectorTraversal => 0x0e,
        OperationalComposition::OwnershipBookkeeping => 0x0f,
    }
}

fn encode_summary(
    summary: &OperationalSummary,
    bytes: &mut Vec<u8>,
    limits: OperationalEncodingLimits,
) -> Result<(), EffectPreparationError> {
    #[cfg(test)]
    let _g2 = crate::compiler::backend_regression::cap_attrib::scope(
        8,
        "ea3:encode-summary",
        &[
            ("max_expression_depth", limits.max_expression_depth),
            ("max_expression_nodes", limits.max_expression_nodes),
            ("max_canonical_bytes", limits.max_canonical_bytes),
        ],
    );

    bytes.push(0xb0);
    encode_effect_expr(&summary.effects, bytes, limits)?;
    bytes.push(totality_tag(summary.failure.totality));
    encode_failure_expr(&summary.failure.ordered_failures, bytes, limits)?;
    encode_resource_expr(&summary.resources, bytes, limits)?;
    bytes.push(0x0b);

    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::raw(8, 2, bytes.len());
    }
    if bytes.len() > limits.max_canonical_bytes {
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::refusal(
                8,
                2,
                0,
                0,
                Some(bytes.len()),
                limits.max_canonical_bytes,
                &(EffectPreparationError::CanonicalByteBudgetExceeded {
                    limit: limits.max_canonical_bytes,
                }),
            );
        }

        return Err(EffectPreparationError::CanonicalByteBudgetExceeded {
            limit: limits.max_canonical_bytes,
        });
    }
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::sample(8, 2, bytes.len());
    }

    Ok(())
}

fn encode_effect_expr(
    root: &SemanticEffectExpr,
    bytes: &mut Vec<u8>,
    limits: OperationalEncodingLimits,
) -> Result<(), EffectPreparationError> {
    #[cfg(test)]
    let _g2 = crate::compiler::backend_regression::cap_attrib::scope(
        8,
        "ea3:encode-effect-expression",
        &[
            ("max_expression_depth", limits.max_expression_depth),
            ("max_expression_nodes", limits.max_expression_nodes),
            ("max_canonical_bytes", limits.max_canonical_bytes),
        ],
    );

    let mut stack = Vec::with_capacity(4);
    stack.push((root, 1usize));
    let mut nodes = 0usize;
    while let Some((expr, depth)) = stack.pop() {
        check_node_budget(&mut nodes, depth, limits)?;
        match expr {
            SemanticEffectExpr::Empty => bytes.push(0x01),
            SemanticEffectExpr::Event(event) => {
                bytes.push(0x02);
                bytes.push(effect_tag(*event));
            }
            SemanticEffectExpr::Seq(children) | SemanticEffectExpr::Choice(children) => {
                bytes.push(if matches!(expr, SemanticEffectExpr::Seq(_)) {
                    0x03
                } else {
                    0x04
                });
                put_len(bytes, children.len());
                for child in children.iter().rev() {
                    stack.push((child, depth + 1));
                }
            }
            SemanticEffectExpr::Repeat(body) => {
                bytes.push(0x05);
                stack.push((body, depth + 1));
            }
            SemanticEffectExpr::RecursiveScc { scc, body } => {
                bytes.push(0x06);
                put_scc(bytes, scc.0);
                stack.push((body, depth + 1));
            }
            SemanticEffectExpr::UnknownOrdered => bytes.push(0x07),
        }
    }
    Ok(())
}

fn encode_failure_expr(
    root: &OrderedFailureExpr,
    bytes: &mut Vec<u8>,
    limits: OperationalEncodingLimits,
) -> Result<(), EffectPreparationError> {
    #[cfg(test)]
    let _g2 = crate::compiler::backend_regression::cap_attrib::scope(
        8,
        "ea3:encode-failure-expression",
        &[
            ("max_expression_depth", limits.max_expression_depth),
            ("max_expression_nodes", limits.max_expression_nodes),
            ("max_canonical_bytes", limits.max_canonical_bytes),
        ],
    );

    let mut stack = Vec::with_capacity(4);
    stack.push((root, 1usize));
    let mut nodes = 0usize;
    while let Some((expr, depth)) = stack.pop() {
        check_node_budget(&mut nodes, depth, limits)?;
        match expr {
            OrderedFailureExpr::Empty => bytes.push(0x11),
            OrderedFailureExpr::Case(case) => {
                bytes.push(0x12);
                bytes.push(failure_tag(*case));
            }
            OrderedFailureExpr::PrioritizedCases(cases) => {
                bytes.push(0x13);
                put_len(bytes, cases.len());
                for case in cases.iter().copied() {
                    bytes.push(failure_tag(case));
                }
            }
            OrderedFailureExpr::Seq(children) | OrderedFailureExpr::Choice(children) => {
                bytes.push(if matches!(expr, OrderedFailureExpr::Seq(_)) {
                    0x14
                } else {
                    0x15
                });
                put_len(bytes, children.len());
                for child in children.iter().rev() {
                    stack.push((child, depth + 1));
                }
            }
            OrderedFailureExpr::Repeat(body) => {
                bytes.push(0x16);
                stack.push((body, depth + 1));
            }
            OrderedFailureExpr::RecursiveScc { scc, body } => {
                bytes.push(0x17);
                put_scc(bytes, scc.0);
                stack.push((body, depth + 1));
            }
            OrderedFailureExpr::UnknownOrdered => bytes.push(0x18),
        }
    }
    Ok(())
}

fn encode_resource_expr(
    root: &ResourceObservationExpr,
    bytes: &mut Vec<u8>,
    limits: OperationalEncodingLimits,
) -> Result<(), EffectPreparationError> {
    #[cfg(test)]
    let _g2 = crate::compiler::backend_regression::cap_attrib::scope(
        8,
        "ea3:encode-resource-expression",
        &[
            ("max_expression_depth", limits.max_expression_depth),
            ("max_expression_nodes", limits.max_expression_nodes),
            ("max_canonical_bytes", limits.max_canonical_bytes),
        ],
    );

    let mut stack = Vec::with_capacity(4);
    stack.push((root, 1usize));
    let mut nodes = 0usize;
    while let Some((expr, depth)) = stack.pop() {
        check_node_budget(&mut nodes, depth, limits)?;
        match expr {
            ResourceObservationExpr::Empty => bytes.push(0x21),
            ResourceObservationExpr::Observe(observation) => {
                bytes.push(0x22);
                encode_observation(*observation, bytes);
            }
            ResourceObservationExpr::Seq(children) | ResourceObservationExpr::Choice(children) => {
                bytes.push(if matches!(expr, ResourceObservationExpr::Seq(_)) {
                    0x23
                } else {
                    0x24
                });
                put_len(bytes, children.len());
                for child in children.iter().rev() {
                    stack.push((child, depth + 1));
                }
            }
            ResourceObservationExpr::Repeat(body) => {
                bytes.push(0x25);
                stack.push((body, depth + 1));
            }
            ResourceObservationExpr::RecursiveScc { scc, body } => {
                bytes.push(0x26);
                put_scc(bytes, scc.0);
                stack.push((body, depth + 1));
            }
            ResourceObservationExpr::UnknownOrdered => bytes.push(0x27),
        }
    }
    Ok(())
}

fn reject_recursive_scc(summary: &OperationalSummary) -> Result<(), EffectPreparationError> {
    let mut effects = vec![&summary.effects];
    while let Some(expr) = effects.pop() {
        match expr {
            SemanticEffectExpr::RecursiveScc { .. } => {
                return Err(EffectPreparationError::RecursiveSccNotAdmissible);
            }
            SemanticEffectExpr::Seq(children) | SemanticEffectExpr::Choice(children) => {
                effects.extend(children.iter());
            }
            SemanticEffectExpr::Repeat(body) => effects.push(body),
            SemanticEffectExpr::Empty
            | SemanticEffectExpr::Event(_)
            | SemanticEffectExpr::UnknownOrdered => {}
        }
    }
    let mut failures = vec![&summary.failure.ordered_failures];
    while let Some(expr) = failures.pop() {
        match expr {
            OrderedFailureExpr::RecursiveScc { .. } => {
                return Err(EffectPreparationError::RecursiveSccNotAdmissible);
            }
            OrderedFailureExpr::Seq(children) | OrderedFailureExpr::Choice(children) => {
                failures.extend(children.iter());
            }
            OrderedFailureExpr::Repeat(body) => failures.push(body),
            OrderedFailureExpr::Empty
            | OrderedFailureExpr::Case(_)
            | OrderedFailureExpr::PrioritizedCases(_)
            | OrderedFailureExpr::UnknownOrdered => {}
        }
    }
    let mut resources = vec![&summary.resources];
    while let Some(expr) = resources.pop() {
        match expr {
            ResourceObservationExpr::RecursiveScc { .. } => {
                return Err(EffectPreparationError::RecursiveSccNotAdmissible);
            }
            ResourceObservationExpr::Seq(children) | ResourceObservationExpr::Choice(children) => {
                resources.extend(children.iter())
            }
            ResourceObservationExpr::Repeat(body) => resources.push(body),
            ResourceObservationExpr::Empty
            | ResourceObservationExpr::Observe(_)
            | ResourceObservationExpr::UnknownOrdered => {}
        }
    }
    Ok(())
}

fn check_node_budget(
    nodes: &mut usize,
    depth: usize,
    limits: OperationalEncodingLimits,
) -> Result<(), EffectPreparationError> {
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::raw(8, 0, depth);
    }
    if depth > limits.max_expression_depth {
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::refusal(
                8,
                0,
                0,
                0,
                Some(depth),
                limits.max_expression_depth,
                &(EffectPreparationError::ExpressionDepthExceeded {
                    actual: depth,
                    limit: limits.max_expression_depth,
                }),
            );
        }

        return Err(EffectPreparationError::ExpressionDepthExceeded {
            actual: depth,
            limit: limits.max_expression_depth,
        });
    }
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::sample(8, 0, depth);
    }

    #[cfg(test)]
    {}
    #[cfg(test)]
    let _g2_nodes_prior = *nodes;
    *nodes = nodes.saturating_add(1);

    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::raw(8, 1, *nodes);
    }
    if *nodes > limits.max_expression_nodes {
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::refusal(
                8,
                1,
                _g2_nodes_prior,
                1,
                Some(*nodes),
                limits.max_expression_nodes,
                &(EffectPreparationError::ExpressionNodeBudgetExceeded {
                    actual: *nodes,
                    limit: limits.max_expression_nodes,
                }),
            );
        }

        return Err(EffectPreparationError::ExpressionNodeBudgetExceeded {
            actual: *nodes,
            limit: limits.max_expression_nodes,
        });
    }
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::sample(8, 1, *nodes);
    }

    Ok(())
}

fn effect_tag(effect: SemanticEffectIdentity) -> u8 {
    match effect {
        SemanticEffectIdentity::StandardOutputWrite => 0x01,
        SemanticEffectIdentity::StandardErrorWrite => 0x02,
        SemanticEffectIdentity::ExternalInputRead => 0x03,
        SemanticEffectIdentity::ExternalStateMutation => 0x04,
    }
}

fn failure_tag(failure: RecoverableFailureIdentity) -> u8 {
    match failure {
        RecoverableFailureIdentity::IntegerOverflow => 0x01,
        RecoverableFailureIdentity::IntegerDivisionByZero => 0x02,
        RecoverableFailureIdentity::InvalidBounds => 0x03,
        RecoverableFailureIdentity::AllocationFailure => 0x04,
    }
}

fn totality_tag(totality: Totality) -> u8 {
    match totality {
        Totality::ProvenTotal => 0x01,
        Totality::StatusPartial => 0x02,
        Totality::GeneralRecursive => 0x03,
        Totality::Unknown => 0x04,
    }
}

fn encode_observation(observation: ResourceObservation, bytes: &mut Vec<u8>) {
    match observation {
        ResourceObservation::CallableEnvironmentConstruction { capture_count } => {
            bytes.push(0x01);
            bytes.extend_from_slice(&capture_count.to_le_bytes());
        }
        ResourceObservation::VectorDestinationAllocationAttempt => bytes.push(0x02),
        ResourceObservation::AllocationFailure => bytes.push(0x03),
        ResourceObservation::ResultPublication => bytes.push(0x04),
        ResourceObservation::InitializedPrefixRollback => bytes.push(0x05),
    }
}

fn put_scc(bytes: &mut Vec<u8>, lanes: [u64; 4]) {
    for lane in lanes {
        bytes.extend_from_slice(&lane.to_le_bytes());
    }
}

fn put_len(bytes: &mut Vec<u8>, len: usize) {
    bytes.extend_from_slice(&(len as u64).to_le_bytes());
}

fn put_bytes(bytes: &mut Vec<u8>, value: &[u8]) {
    put_len(bytes, value.len());
    bytes.extend_from_slice(value);
}

fn stable_fingerprint(domain: &[u8], bytes: &[u8]) -> OperationalAuthorityFingerprint {
    const OFFSETS: [u64; 4] = [
        0xcbf29ce484222325,
        0x84222325cbf29ce4,
        0x9e3779b185ebca87,
        0xd6e8feb86659fd93,
    ];
    const PRIME: u64 = 0x100000001b3;
    let mut lanes = OFFSETS;
    for (index, byte) in domain.iter().chain(bytes).enumerate() {
        for (lane_index, lane) in lanes.iter_mut().enumerate() {
            *lane ^= u64::from(*byte).wrapping_add((index as u64) << (lane_index + 1));
            *lane = lane.wrapping_mul(PRIME);
        }
    }
    OperationalAuthorityFingerprint(lanes)
}

fn collision_checked_equal(
    left_fingerprint: OperationalAuthorityFingerprint,
    left_bytes: &[u8],
    right_fingerprint: OperationalAuthorityFingerprint,
    right_bytes: &[u8],
) -> Result<bool, EffectPreparationError> {
    if left_fingerprint != right_fingerprint {
        return Ok(false);
    }
    if left_bytes != right_bytes {
        return Err(EffectPreparationError::CanonicalDigestCollision);
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::callable_materialization::CallableMaterialization;
    use crate::compiler::effect_audit::FailureAndTotalitySummary;
    use crate::compiler::mono_cat_phase::{
        EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram,
    };
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
    };
    use crate::pcg::ids::{BoundId, DefId, EvidenceId, MonoCatId, SemanticObjectId};
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
    use crate::structure_graph::StructureGraph;
    use smallvec::smallvec;

    fn partial(failure: OrderedFailureExpr) -> OperationalSummary {
        OperationalSummary {
            effects: SemanticEffectExpr::Empty,
            failure: FailureAndTotalitySummary {
                totality: Totality::StatusPartial,
                ordered_failures: failure,
            },
            resources: ResourceObservationExpr::Empty,
        }
    }

    fn materialized_primitive_program() -> CallableMaterializedMonoCatProgram {
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64AddChecked,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(root);
        let mut module = MonoCatModule::new(graph);
        let definition = module.definitions.push(MonoCatDefinition {
            name: "ea3p_fixture.add".to_owned(),
            kind: DefinitionKind::Function,
            user_parameter_count: 2,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        module.exports.push(definition);
        module.entry_point = Some(definition);
        let monomorphized = MonomorphizedMonoCatProgram::from_parts(module, StructureGraph::new());
        let erased = EvidenceErasedMonoCatProgram::validate(monomorphized).unwrap();
        let typed = crate::compiler::semantic_signature::derive(erased).unwrap();
        CallableMaterialization::run(typed).unwrap()
    }

    fn materialized_two_protocol_program() -> CallableMaterializedMonoCatProgram {
        let mut graph = MonoCatGraph::new();
        let add = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64AddChecked,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let not = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::BoolNot,
                arity: 1,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(add);
        graph.mark_as_root(not);
        let mut module = MonoCatModule::new(graph);
        for (name, root, parameter_count) in
            [("ea3p_fixture.add", add, 2), ("ea3p_fixture.not", not, 1)]
        {
            let definition = module.definitions.push(MonoCatDefinition {
                name: name.to_owned(),
                kind: DefinitionKind::Function,
                user_parameter_count: parameter_count,
                root,
                signature: None,
                provenance: SourceAnchor::Synthetic,
            });
            module.exports.push(definition);
        }
        let erased = EvidenceErasedMonoCatProgram::validate(
            MonomorphizedMonoCatProgram::from_parts(module, StructureGraph::new()),
        )
        .unwrap();
        CallableMaterialization::run(crate::compiler::semantic_signature::derive(erased).unwrap())
            .unwrap()
    }

    fn materialize_module(module: MonoCatModule) -> CallableMaterializedMonoCatProgram {
        let erased = EvidenceErasedMonoCatProgram::validate(
            MonomorphizedMonoCatProgram::from_parts(module, StructureGraph::new()),
        )
        .unwrap();
        CallableMaterialization::run(crate::compiler::semantic_signature::derive(erased).unwrap())
            .unwrap()
    }

    fn add_fixture_definition(
        module: &mut MonoCatModule,
        name: &str,
        kind: DefinitionKind,
        root: MonoCatId,
    ) -> DefId {
        module.definitions.push(MonoCatDefinition {
            name: name.to_owned(),
            kind,
            user_parameter_count: 1,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        })
    }

    fn declare_i64_protocol(
        module: &mut MonoCatModule,
        definitions: &[DefId],
    ) -> (CallableEntrySignatureId, SemanticObjectId) {
        let object = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: object,
            codomain: object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        for definition in definitions {
            module.callable_signatures.by_definition[*definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[*definition] = Some(object);
        }
        (protocol, object)
    }

    fn annotate_callable(
        module: &mut MonoCatModule,
        node: MonoCatId,
        protocol: CallableEntrySignatureId,
        source: SemanticObjectId,
    ) {
        let target = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        module.node_semantic_signatures[node] = Some(SemanticMorphismSignature { source, target });
    }

    fn annotate_traversal(
        module: &mut MonoCatModule,
        node: MonoCatId,
        protocol: CallableEntrySignatureId,
        value_object: SemanticObjectId,
    ) -> SemanticObjectId {
        let callable = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        let source = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![callable, value_object]));
        module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
            source,
            target: value_object,
        });
        source
    }

    pub(super) fn materialized_closed_traversal_program(
        primitive: PrimitiveId,
    ) -> CallableMaterializedMonoCatProgram {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let callback = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let traversal_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: callback,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive,
                arity: primitive.semantic_arity(),
            },
            SourceAnchor::Synthetic,
        );
        let owner_root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: traversal_input,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(helper_root);
        graph.mark_as_root(owner_root);
        let mut module = MonoCatModule::new(graph);
        let helper = add_fixture_definition(
            &mut module,
            "ea3p-b.traversal.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let owner = add_fixture_definition(
            &mut module,
            "ea3p-b.traversal.owner",
            DefinitionKind::Function,
            owner_root,
        );
        module.exports.extend([helper, owner]);
        module.entry_point = Some(owner);
        let (protocol, object) = declare_i64_protocol(&mut module, &[helper, owner]);
        annotate_callable(&mut module, callback, protocol, object);
        let _ = annotate_traversal(&mut module, traversal, protocol, object);
        crate::compiler::callable_materialization::publish_pretyped_fixture_for_effect_audit(module)
            .unwrap()
    }

    pub(super) fn materialized_internal_closed_traversal_program()
    -> CallableMaterializedMonoCatProgram {
        materialized_internal_closed_traversal_program_for(PrimitiveId::OptionMap)
    }

    pub(super) fn materialized_internal_closed_vector_traversal_program()
    -> CallableMaterializedMonoCatProgram {
        materialized_internal_closed_traversal_program_for(PrimitiveId::VectorMap)
    }

    fn materialized_internal_closed_traversal_program_for(
        primitive: PrimitiveId,
    ) -> CallableMaterializedMonoCatProgram {
        let mut graph = MonoCatGraph::new();
        let helper_argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let helper_root = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(1),
                args: helper_argument,
            },
            SourceAnchor::Synthetic,
        );
        let callback = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let traversal_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: callback,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive,
                arity: primitive.semantic_arity(),
            },
            SourceAnchor::Synthetic,
        );
        let owner_root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: traversal_input,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(helper_root);
        graph.mark_as_root(owner_root);
        let mut module = MonoCatModule::new(graph);
        let helper = add_fixture_definition(
            &mut module,
            "ea3d-a.traversal.internal-helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let owner = add_fixture_definition(
            &mut module,
            "ea3d-a.traversal.internal-owner",
            DefinitionKind::Function,
            owner_root,
        );
        module.exports.extend([helper, owner]);
        module.entry_point = Some(owner);
        let (protocol, object) = declare_i64_protocol(&mut module, &[helper, owner]);
        annotate_callable(&mut module, callback, protocol, object);
        let _ = annotate_traversal(&mut module, traversal, protocol, object);
        crate::compiler::callable_materialization::publish_pretyped_fixture_for_effect_audit(module)
            .unwrap()
    }

    pub(super) fn materialized_open_traversal_program(
        primitive: PrimitiveId,
    ) -> CallableMaterializedMonoCatProgram {
        let mut graph = MonoCatGraph::new();
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive,
                arity: primitive.semantic_arity(),
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(traversal);
        let mut module = MonoCatModule::new(graph);
        let owner = add_fixture_definition(
            &mut module,
            "ea3p-b.traversal.open",
            DefinitionKind::Function,
            traversal,
        );
        module.exports.push(owner);
        module.entry_point = Some(owner);
        let value_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let callback_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: value_object,
            codomain: value_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let traversal_source =
            annotate_traversal(&mut module, traversal, callback_protocol, value_object);
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: traversal_source,
            codomain: value_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(value_object);
        crate::compiler::callable_materialization::publish_pretyped_fixture_for_effect_audit(module)
            .unwrap()
    }

    pub(super) fn materialized_shared_closed_traversal_program(
        primitive: PrimitiveId,
    ) -> CallableMaterializedMonoCatProgram {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let callback = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let traversal_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: callback,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive,
                arity: primitive.semantic_arity(),
            },
            SourceAnchor::Synthetic,
        );
        let application = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: traversal_input,
            },
            SourceAnchor::Synthetic,
        );
        let owner_root = graph.add_node(
            MonoCatNode::CatFanout {
                left: application,
                right: application,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(helper_root);
        graph.mark_as_root(owner_root);
        let mut module = MonoCatModule::new(graph);
        let helper = add_fixture_definition(
            &mut module,
            "ea3p-b.traversal.shared.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let owner = add_fixture_definition(
            &mut module,
            "ea3p-b.traversal.shared.owner",
            DefinitionKind::Function,
            owner_root,
        );
        module.exports.extend([helper, owner]);
        module.entry_point = Some(owner);
        let (protocol, object) = declare_i64_protocol(&mut module, &[helper, owner]);
        annotate_callable(&mut module, callback, protocol, object);
        let _ = annotate_traversal(&mut module, traversal, protocol, object);
        crate::compiler::callable_materialization::publish_pretyped_fixture_for_effect_audit(module)
            .unwrap()
    }

    pub(super) fn materialized_multi_candidate_vector_program(
        first_calls_owner: bool,
    ) -> CallableMaterializedMonoCatProgram {
        let mut graph = MonoCatGraph::new();
        let first_argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let first_root = if first_calls_owner {
            graph.add_node(
                MonoCatNode::CatApplyStatic {
                    callee: DefId::new(2),
                    args: first_argument,
                },
                SourceAnchor::Synthetic,
            )
        } else {
            first_argument
        };
        let second_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let first_callback = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(1),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let second_callback = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let condition = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let choice = graph.add_node(
            MonoCatNode::CatSelect {
                cond: condition,
                then_branch: first_callback,
                else_branch: second_callback,
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let traversal_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: choice,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::VectorMap,
                arity: PrimitiveId::VectorMap.semantic_arity(),
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: traversal_input,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(first_root);
        graph.mark_as_root(second_root);
        graph.mark_as_root(root);
        let mut module = MonoCatModule::new(graph);
        let first = add_fixture_definition(
            &mut module,
            "z-ea3d-b-first",
            DefinitionKind::Closure,
            first_root,
        );
        let second = add_fixture_definition(
            &mut module,
            "a-ea3d-b-second",
            DefinitionKind::Closure,
            second_root,
        );
        let owner = add_fixture_definition(
            &mut module,
            "ea3d-b.vector.multi-owner",
            DefinitionKind::Function,
            root,
        );
        module.exports.extend([first, second, owner]);
        module.entry_point = Some(owner);
        let (protocol, object) = declare_i64_protocol(&mut module, &[first, second, owner]);
        annotate_callable(&mut module, first_callback, protocol, object);
        annotate_callable(&mut module, second_callback, protocol, object);
        let _ = annotate_traversal(&mut module, traversal, protocol, object);
        crate::compiler::callable_materialization::publish_pretyped_fixture_for_effect_audit(module)
            .unwrap()
    }

    pub(super) fn materialized_traversal_and_iterate_program() -> CallableMaterializedMonoCatProgram
    {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let callback = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let traversal_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: callback,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::OptionMap,
                arity: PrimitiveId::OptionMap.semantic_arity(),
            },
            SourceAnchor::Synthetic,
        );
        let application = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: traversal_input,
            },
            SourceAnchor::Synthetic,
        );
        let step = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let iterate = graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components: 0,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(helper_root);
        graph.mark_as_root(application);
        graph.mark_as_root(iterate);
        let mut module = MonoCatModule::new(graph);
        let helper = add_fixture_definition(
            &mut module,
            "ea3p-b.mixed.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let traversal_owner = add_fixture_definition(
            &mut module,
            "ea3p-b.mixed.traversal-owner",
            DefinitionKind::Function,
            application,
        );
        let iterate_owner = add_fixture_definition(
            &mut module,
            "ea3p-b.mixed.iterate-owner",
            DefinitionKind::Function,
            iterate,
        );
        module
            .exports
            .extend([helper, traversal_owner, iterate_owner]);
        module.entry_point = Some(traversal_owner);
        let (protocol, object) =
            declare_i64_protocol(&mut module, &[helper, traversal_owner, iterate_owner]);
        annotate_callable(&mut module, callback, protocol, object);
        let _ = annotate_traversal(&mut module, traversal, protocol, object);
        crate::compiler::callable_materialization::publish_pretyped_fixture_for_effect_audit(module)
            .unwrap()
    }

    fn materialized_static_call_program(recursive: bool) -> CallableMaterializedMonoCatProgram {
        let mut graph = MonoCatGraph::new();
        let callee_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let call = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(callee_root);
        graph.mark_as_root(call);
        let mut module = MonoCatModule::new(graph);
        if recursive {
            let owner = add_fixture_definition(
                &mut module,
                "ea3p-b.direct.recursive",
                DefinitionKind::Function,
                call,
            );
            module.exports.push(owner);
            module.entry_point = Some(owner);
        } else {
            let callee = add_fixture_definition(
                &mut module,
                "ea3p-b.direct.callee",
                DefinitionKind::Function,
                callee_root,
            );
            let owner = add_fixture_definition(
                &mut module,
                "ea3p-b.direct.owner",
                DefinitionKind::Function,
                call,
            );
            module.exports.extend([callee, owner]);
            module.entry_point = Some(owner);
        }
        crate::compiler::callable_materialization::publish_pretyped_fixture_for_effect_audit(module)
            .unwrap()
    }

    fn materialized_empty_program() -> CallableMaterializedMonoCatProgram {
        crate::compiler::callable_materialization::publish_pretyped_fixture_for_effect_audit(
            MonoCatModule::new(MonoCatGraph::new()),
        )
        .unwrap()
    }

    pub(super) fn materialized_iterate_program(shared: bool) -> CallableMaterializedMonoCatProgram {
        let mut graph = MonoCatGraph::new();
        let step = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let iterate = graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components: 0,
            },
            SourceAnchor::Synthetic,
        );
        let root = if shared {
            graph.add_node(
                MonoCatNode::CatFanout {
                    left: iterate,
                    right: iterate,
                },
                SourceAnchor::Synthetic,
            )
        } else {
            iterate
        };
        graph.mark_as_root(root);
        let mut module = MonoCatModule::new(graph);
        let definition = add_fixture_definition(
            &mut module,
            "ea3p-b.iterate",
            DefinitionKind::Function,
            root,
        );
        module.exports.push(definition);
        module.entry_point = Some(definition);
        crate::compiler::callable_materialization::publish_pretyped_fixture_for_effect_audit(module)
            .unwrap()
    }

    fn materialized_deep_metadata_program(depth: usize) -> CallableMaterializedMonoCatProgram {
        let mut graph = MonoCatGraph::new();
        let mut root = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::BoolNot,
                arity: PrimitiveId::BoolNot.semantic_arity(),
            },
            SourceAnchor::Synthetic,
        );
        for ordinal in 0..depth.saturating_sub(1) {
            root = graph.add_node(
                MonoCatNode::Metadata {
                    target: root,
                    key: "depth".to_owned(),
                    value: ordinal.to_string(),
                },
                SourceAnchor::Synthetic,
            );
        }
        graph.mark_as_root(root);
        let mut module = MonoCatModule::new(graph);
        let definition =
            add_fixture_definition(&mut module, "ea3p-b.deep", DefinitionKind::Function, root);
        module.exports.push(definition);
        module.entry_point = Some(definition);
        materialize_module(module)
    }

    fn first_protocol(
        program: &CallableMaterializedMonoCatProgram,
    ) -> (CallableEntrySignatureId, CanonicalCallableProtocolIdentity) {
        program
            .callable_topology()
            .canonical_protocol_identities()
            .next()
            .map(|(local, canonical)| (local, canonical.clone()))
            .expect("fixture publishes one callable protocol")
    }

    #[test]
    fn ea1_authority_is_complete_and_reconstructable() {
        let authority = SealedEa1LocalOperationalSemanticsAuthority::reconstruct().unwrap();
        authority.validate_against_executable().unwrap();
        assert_eq!(PrimitiveId::ALL.len(), 27);
        assert_eq!(LocalNodeSemanticsRule::ALL.len(), 26);
        assert!(!authority.primitive_registry().canonical_bytes.is_empty());
        assert!(!authority.node_profile().canonical_bytes.is_empty());
    }

    #[test]
    fn ea1_reconstruction_rejects_omissions_and_duplicates() {
        assert_eq!(
            PrimitiveOperationalRegistryIdentity::reconstruct_from(&PrimitiveId::ALL[..26]),
            Err(EffectPreparationError::MissingPrimitive(
                PrimitiveId::VectorMap
            ))
        );
        let mut primitives = PrimitiveId::ALL.to_vec();
        primitives.push(PrimitiveId::BoolNot);
        assert_eq!(
            PrimitiveOperationalRegistryIdentity::reconstruct_from(&primitives),
            Err(EffectPreparationError::DuplicatePrimitive(
                PrimitiveId::BoolNot
            ))
        );
        assert_eq!(
            LocalNodeSemanticsProfileIdentity::reconstruct_from(&LocalNodeSemanticsRule::ALL[..25]),
            Err(EffectPreparationError::MissingNodeRule(
                LocalNodeSemanticsRule::Metadata
            ))
        );
        let mut rules = LocalNodeSemanticsRule::ALL.to_vec();
        rules.push(LocalNodeSemanticsRule::Identity);
        assert_eq!(
            LocalNodeSemanticsProfileIdentity::reconstruct_from(&rules),
            Err(EffectPreparationError::DuplicateNodeRule(
                LocalNodeSemanticsRule::Identity
            ))
        );
    }

    #[test]
    fn executable_node_dispatch_covers_every_rule_once() {
        let node = MonoCatId::new(0);
        let definition = DefId::new(0);
        let representatives = vec![
            MonoCatNode::CatIdentity,
            MonoCatNode::CatCompose {
                outer: node,
                inner: node,
            },
            MonoCatNode::CatFanout {
                left: node,
                right: node,
            },
            MonoCatNode::CatFst,
            MonoCatNode::CatSnd,
            MonoCatNode::CatUnit,
            MonoCatNode::CatInl,
            MonoCatNode::CatInr,
            MonoCatNode::CatCase {
                left: node,
                right: node,
            },
            MonoCatNode::CatSelect {
                cond: node,
                then_branch: node,
                else_branch: node,
            },
            MonoCatNode::CatIf {
                cond: node,
                then_branch: node,
                else_branch: node,
            },
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::BoolNot,
                arity: 1,
            },
            MonoCatNode::CatEvidenceOperation {
                evidence: EvidenceId::new(0),
                operation: 0,
            },
            MonoCatNode::CatConstant("0".to_owned()),
            MonoCatNode::CatCurry {
                func: definition,
                captures: smallvec![],
            },
            MonoCatNode::CatUncurry { func: definition },
            MonoCatNode::CatEval {
                closure: node,
                arguments: smallvec![],
            },
            MonoCatNode::CatApplyStatic {
                callee: definition,
                args: node,
            },
            MonoCatNode::CatFix { func: definition },
            MonoCatNode::CatCurrentClosure,
            MonoCatNode::CatTailRec { func: definition },
            MonoCatNode::CatIterate {
                step: node,
                capture_components: 0,
            },
            MonoCatNode::CatCaptureAccess {
                env: node,
                capture_index: 0,
            },
            MonoCatNode::Drop {
                value: node,
                cascade: None,
            },
            MonoCatNode::RcInc {
                value: node,
                cascade: None,
            },
            MonoCatNode::Metadata {
                target: node,
                key: String::new(),
                value: String::new(),
            },
        ];
        let actual = representatives
            .iter()
            .map(LocalNodeSemanticsRule::for_node)
            .collect::<BTreeSet<_>>();
        assert_eq!(
            actual,
            LocalNodeSemanticsRule::ALL.iter().copied().collect()
        );
    }

    #[test]
    fn primitive_delegation_and_parameterized_rules_remain_coherent() {
        let checked = EffectAudit::local_facts(&MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64AddChecked,
            arity: 2,
        })
        .unwrap();
        assert_eq!(checked.intrinsic.failure.totality, Totality::StatusPartial);
        let ordinary = EffectAudit::local_facts(&MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::BoolAnd,
            arity: 2,
        })
        .unwrap();
        assert_eq!(
            ordinary.intrinsic,
            OperationalSummary::total_and_observation_free()
        );
        let option_map = EffectAudit::local_facts(&MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::OptionMap,
            arity: 2,
        })
        .unwrap();
        assert_eq!(
            option_map.composition,
            OperationalComposition::OptionTraversal
        );
        let vector_map = EffectAudit::local_facts(&MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::VectorMap,
            arity: 2,
        })
        .unwrap();
        assert_eq!(
            vector_map.composition,
            OperationalComposition::VectorTraversal
        );
        assert_ne!(
            vector_map.intrinsic,
            OperationalSummary::total_and_observation_free()
        );

        let empty_curry = MonoCatNode::CatCurry {
            func: DefId::new(0),
            captures: smallvec![],
        };
        let captured_curry = MonoCatNode::CatCurry {
            func: DefId::new(0),
            captures: smallvec![BoundId::new(7), BoundId::new(11)],
        };
        assert_eq!(
            LocalNodeSemanticsRule::for_node(&empty_curry),
            LocalNodeSemanticsRule::for_node(&captured_curry)
        );
        assert_ne!(
            EffectAudit::local_facts(&empty_curry).unwrap(),
            EffectAudit::local_facts(&captured_curry).unwrap()
        );
    }

    #[test]
    fn ea1_digest_collision_is_not_identity() {
        let left = PrimitiveOperationalRegistryIdentity::from_bytes(Box::from([1]));
        let mut right = PrimitiveOperationalRegistryIdentity::from_bytes(Box::from([2]));
        right.fingerprint = left.fingerprint;
        assert_eq!(
            left.collision_checked_equal(&right),
            Err(EffectPreparationError::CanonicalDigestCollision)
        );
    }

    #[test]
    fn authority_version_and_domain_are_checked_explicitly() {
        let authority = PrimitiveOperationalRegistryIdentity::reconstruct().unwrap();
        validate_authority_header(&authority.canonical_bytes, PRIMITIVE_REGISTRY_DOMAIN).unwrap();
        let mut wrong_version = authority.canonical_bytes.to_vec();
        let version_offset = 8 + PRIMITIVE_REGISTRY_DOMAIN.len();
        wrong_version[version_offset] = 2;
        assert_eq!(
            validate_authority_header(&wrong_version, PRIMITIVE_REGISTRY_DOMAIN),
            Err(EffectPreparationError::AuthorityVersionMismatch)
        );
        assert_eq!(
            validate_authority_header(&authority.canonical_bytes, NODE_PROFILE_DOMAIN),
            Err(EffectPreparationError::AuthorityVersionMismatch)
        );
    }

    #[test]
    fn canonical_summary_preserves_tree_shape_and_order() {
        let first = partial(OrderedFailureExpr::Seq(Box::new([
            OrderedFailureExpr::Case(RecoverableFailureIdentity::IntegerOverflow),
            OrderedFailureExpr::Case(RecoverableFailureIdentity::InvalidBounds),
        ])));
        let second = partial(OrderedFailureExpr::Seq(Box::new([
            OrderedFailureExpr::Case(RecoverableFailureIdentity::InvalidBounds),
            OrderedFailureExpr::Case(RecoverableFailureIdentity::IntegerOverflow),
        ])));
        let nested = partial(OrderedFailureExpr::Seq(Box::new([
            OrderedFailureExpr::Seq(Box::new([OrderedFailureExpr::Case(
                RecoverableFailureIdentity::IntegerOverflow,
            )])),
            OrderedFailureExpr::Case(RecoverableFailureIdentity::InvalidBounds),
        ])));
        let limits = OperationalEncodingLimits::default();
        let first = CanonicalOperationalSummary::explicit_contract(&first, limits).unwrap();
        let second = CanonicalOperationalSummary::explicit_contract(&second, limits).unwrap();
        let nested = CanonicalOperationalSummary::explicit_contract(&nested, limits).unwrap();
        assert_ne!(first.canonical_bytes(), second.canonical_bytes());
        assert_ne!(first.canonical_bytes(), nested.canonical_bytes());
    }

    #[test]
    fn explicit_contract_rejects_recursive_scc_in_each_dimension() {
        let scc = crate::compiler::effect_audit::OperationalSccFingerprint([7; 4]);
        let mut summary = OperationalSummary::total_and_observation_free();
        summary.effects = SemanticEffectExpr::RecursiveScc {
            scc,
            body: Box::new(SemanticEffectExpr::Empty),
        };
        assert_eq!(
            CanonicalOperationalSummary::explicit_contract(
                &summary,
                OperationalEncodingLimits::default()
            ),
            Err(EffectPreparationError::RecursiveSccNotAdmissible)
        );
        summary.effects = SemanticEffectExpr::Empty;
        summary.failure.ordered_failures = OrderedFailureExpr::RecursiveScc {
            scc,
            body: Box::new(OrderedFailureExpr::Empty),
        };
        assert_eq!(
            CanonicalOperationalSummary::explicit_contract(
                &summary,
                OperationalEncodingLimits::default()
            ),
            Err(EffectPreparationError::RecursiveSccNotAdmissible)
        );
        summary.failure.ordered_failures = OrderedFailureExpr::Empty;
        summary.resources = ResourceObservationExpr::RecursiveScc {
            scc,
            body: Box::new(ResourceObservationExpr::Empty),
        };
        assert_eq!(
            CanonicalOperationalSummary::explicit_contract(
                &summary,
                OperationalEncodingLimits::default()
            ),
            Err(EffectPreparationError::RecursiveSccNotAdmissible)
        );
    }

    #[test]
    fn exact_or_maximal_unknown_profile_orders_totality_and_dimensions_independently() {
        let observed = partial(OrderedFailureExpr::Case(
            RecoverableFailureIdentity::IntegerOverflow,
        ));
        let mut claim = observed.clone();
        claim.effects = SemanticEffectExpr::UnknownOrdered;
        claim.failure.ordered_failures = OrderedFailureExpr::UnknownOrdered;
        claim.resources = ResourceObservationExpr::UnknownOrdered;
        claim.failure.totality = Totality::GeneralRecursive;
        OperationalBoundProfileV1::ExactOrMaximalUnknown
            .accepts(&claim, &observed)
            .unwrap();

        claim.failure.totality = Totality::ProvenTotal;
        assert_eq!(
            OperationalBoundProfileV1::ExactOrMaximalUnknown.accepts(&claim, &observed),
            Err(EffectPreparationError::OperationalClaimExceeded)
        );
        claim.failure.totality = Totality::Unknown;
        OperationalBoundProfileV1::ExactOrMaximalUnknown
            .accepts(&claim, &observed)
            .unwrap();
    }

    #[test]
    fn totality_profile_matches_the_complete_v1_matrix() {
        let totalities = [
            Totality::ProvenTotal,
            Totality::StatusPartial,
            Totality::GeneralRecursive,
            Totality::Unknown,
        ];
        for claim in totalities {
            for observed in totalities {
                let mut claimed = OperationalSummary::total_and_observation_free();
                claimed.failure.totality = claim;
                let mut actual = OperationalSummary::total_and_observation_free();
                actual.failure.totality = observed;
                let expected = match claim {
                    Totality::Unknown => true,
                    Totality::ProvenTotal => observed == Totality::ProvenTotal,
                    Totality::StatusPartial => {
                        matches!(observed, Totality::ProvenTotal | Totality::StatusPartial)
                    }
                    Totality::GeneralRecursive => !matches!(observed, Totality::Unknown),
                };
                assert_eq!(
                    OperationalBoundProfileV1::ExactOrMaximalUnknown
                        .accepts(&claimed, &actual)
                        .is_ok(),
                    expected,
                    "claim={claim:?}, observed={observed:?}"
                );
            }
        }
    }

    #[test]
    fn general_summary_schema_encodes_every_recursive_variant_without_normalization() {
        let scc = crate::compiler::effect_audit::OperationalSccFingerprint([1, 2, 3, 4]);
        let summary = OperationalSummary {
            effects: SemanticEffectExpr::Choice(Box::new([
                SemanticEffectExpr::Event(SemanticEffectIdentity::StandardOutputWrite),
                SemanticEffectExpr::Seq(Box::new([
                    SemanticEffectExpr::Repeat(Box::new(SemanticEffectExpr::Empty)),
                    SemanticEffectExpr::RecursiveScc {
                        scc,
                        body: Box::new(SemanticEffectExpr::UnknownOrdered),
                    },
                ])),
            ])),
            failure: FailureAndTotalitySummary {
                totality: Totality::GeneralRecursive,
                ordered_failures: OrderedFailureExpr::Choice(Box::new([
                    OrderedFailureExpr::PrioritizedCases(Box::new([
                        RecoverableFailureIdentity::IntegerDivisionByZero,
                        RecoverableFailureIdentity::IntegerOverflow,
                    ])),
                    OrderedFailureExpr::Repeat(Box::new(OrderedFailureExpr::RecursiveScc {
                        scc,
                        body: Box::new(OrderedFailureExpr::UnknownOrdered),
                    })),
                ])),
            },
            resources: ResourceObservationExpr::Choice(Box::new([
                ResourceObservationExpr::Observe(
                    ResourceObservation::CallableEnvironmentConstruction { capture_count: 3 },
                ),
                ResourceObservationExpr::Seq(Box::new([
                    ResourceObservationExpr::Repeat(Box::new(ResourceObservationExpr::Empty)),
                    ResourceObservationExpr::RecursiveScc {
                        scc,
                        body: Box::new(ResourceObservationExpr::UnknownOrdered),
                    },
                ])),
            ])),
        };
        let mut first = Vec::new();
        encode_summary(&summary, &mut first, OperationalEncodingLimits::default()).unwrap();
        let mut second = Vec::new();
        encode_summary(&summary, &mut second, OperationalEncodingLimits::default()).unwrap();
        assert_eq!(first, second);
        assert!(matches!(
            CanonicalOperationalSummary::explicit_contract(
                &summary,
                OperationalEncodingLimits::default()
            ),
            Err(EffectPreparationError::RecursiveSccNotAdmissible)
        ));
    }

    #[test]
    fn depth_and_node_budgets_fail_closed() {
        let summary = OperationalSummary {
            effects: SemanticEffectExpr::Repeat(Box::new(SemanticEffectExpr::Repeat(Box::new(
                SemanticEffectExpr::Empty,
            )))),
            ..OperationalSummary::total_and_observation_free()
        };
        assert_eq!(
            CanonicalOperationalSummary::explicit_contract(
                &summary,
                OperationalEncodingLimits {
                    max_expression_depth: 2,
                    ..OperationalEncodingLimits::default()
                }
            ),
            Err(EffectPreparationError::ExpressionDepthExceeded {
                actual: 3,
                limit: 2
            })
        );
    }

    #[test]
    fn summary_schema_identity_is_versioned_and_stable() {
        let left = OperationalSummarySchemaIdentity::current();
        let right = OperationalSummarySchemaIdentity::current();
        assert_eq!(left, right);
        assert!(left.canonical_bytes.windows(2).any(|bytes| bytes == [1, 0]));
    }

    #[test]
    fn session_binds_both_protocol_coordinates_and_seals_explicit_authority() {
        let program = materialized_primitive_program();
        let (local, canonical) = first_protocol(&program);
        let mut session =
            EffectAuditPreparationSession::begin(program, EffectAuditPreparationBudgets::default())
                .unwrap();
        let bound = session.bind_protocol(local, &canonical).unwrap();
        assert_eq!(bound.local, local);
        assert_eq!(bound.canonical, canonical);
        assert_eq!(
            bound,
            session.bind_unique_canonical_protocol(&canonical).unwrap()
        );

        session
            .bounds_builder()
            .insert_declared_contract(
                local,
                &canonical,
                &OperationalSummary::total_and_observation_free(),
            )
            .unwrap();
        assert_eq!(session.seal_bounds().unwrap().records.len(), 1);
        assert!(matches!(
            session.lookup_bound_authority(local).unwrap(),
            ResolvedOpenProtocolAuthority::ExplicitBound(_)
        ));
    }

    #[test]
    fn wrong_protocol_coordinate_fails_without_a_record_or_unknown_fallback() {
        let program = materialized_primitive_program();
        let (local, _) = first_protocol(&program);
        let wrong = CanonicalCallableProtocolIdentity::new(Box::from([0xff]));
        let mut session =
            EffectAuditPreparationSession::begin(program, EffectAuditPreparationBudgets::default())
                .unwrap();
        assert_eq!(
            session.bounds_builder().insert_declared_contract(
                local,
                &wrong,
                &OperationalSummary::total_and_observation_free(),
            ),
            Err(EffectPreparationError::ProtocolCoordinateMismatch(
                local.index() as u32
            ))
        );
        assert!(session.staged_records.is_empty());
        assert!(matches!(
            session.seal_bounds(),
            Err(EffectPreparationError::RejectedExplicitInsertion(_))
        ));
    }

    #[test]
    fn absent_contract_is_maximal_unknown_only_after_successful_sealing() {
        let program = materialized_primitive_program();
        let (local, canonical) = first_protocol(&program);
        let mut session =
            EffectAuditPreparationSession::begin(program, EffectAuditPreparationBudgets::default())
                .unwrap();
        session.seal_bounds().unwrap();
        assert_eq!(
            session.lookup_bound_authority(local).unwrap(),
            ResolvedOpenProtocolAuthority::MaximalUnknown {
                protocol: session.bind_protocol(local, &canonical).unwrap()
            }
        );
    }

    #[test]
    fn snapshot_identity_is_independent_of_contract_insertion_order() {
        fn sealed_bytes(reverse: bool) -> Box<[u8]> {
            let program = materialized_two_protocol_program();
            let mut protocols = program
                .callable_topology()
                .canonical_protocol_identities()
                .map(|(local, canonical)| (local, canonical.clone()))
                .collect::<Vec<_>>();
            assert_eq!(protocols.len(), 2);
            if reverse {
                protocols.reverse();
            }
            let mut session = EffectAuditPreparationSession::begin(
                program,
                EffectAuditPreparationBudgets::default(),
            )
            .unwrap();
            for (local, canonical) in protocols {
                session
                    .bounds_builder()
                    .insert_declared_contract(
                        local,
                        &canonical,
                        &OperationalSummary::total_and_observation_free(),
                    )
                    .unwrap();
            }
            session.seal_bounds().unwrap().canonical_bytes.clone()
        }
        assert_eq!(sealed_bytes(false), sealed_bytes(true));
    }

    #[test]
    fn canonical_only_lookup_fails_closed_when_no_protocol_matches() {
        let program = materialized_primitive_program();
        let session =
            EffectAuditPreparationSession::begin(program, EffectAuditPreparationBudgets::default())
                .unwrap();
        assert_eq!(
            session.bind_unique_canonical_protocol(&CanonicalCallableProtocolIdentity::new(
                Box::from([0x99])
            )),
            Err(EffectPreparationError::CanonicalProtocolNotFound)
        );
    }

    #[test]
    fn duplicate_and_conflicting_insertions_fail_closed() {
        let program = materialized_primitive_program();
        let (local, canonical) = first_protocol(&program);
        let mut session =
            EffectAuditPreparationSession::begin(program, EffectAuditPreparationBudgets::default())
                .unwrap();
        let summary = OperationalSummary::total_and_observation_free();
        session
            .bounds_builder()
            .insert_declared_contract(local, &canonical, &summary)
            .unwrap();
        assert_eq!(
            session
                .bounds_builder()
                .insert_declared_contract(local, &canonical, &summary),
            Err(EffectPreparationError::DuplicateOperationalBound(
                local.index() as u32
            ))
        );
        assert_eq!(session.staged_records.len(), 1);

        let program = materialized_primitive_program();
        let (local, canonical) = first_protocol(&program);
        let mut session =
            EffectAuditPreparationSession::begin(program, EffectAuditPreparationBudgets::default())
                .unwrap();
        session
            .bounds_builder()
            .insert_declared_contract(local, &canonical, &summary)
            .unwrap();
        assert_eq!(
            session.bounds_builder().insert(
                local,
                &canonical,
                &summary,
                OperationalBoundClaimOriginKind::VerifiedCertificate,
            ),
            Err(EffectPreparationError::ConflictingOperationalBound(
                local.index() as u32
            ))
        );
        assert_eq!(session.staged_records.len(), 1);
    }

    #[test]
    fn record_budget_failure_is_transactional() {
        let program = materialized_primitive_program();
        let (local, canonical) = first_protocol(&program);
        let mut session = EffectAuditPreparationSession::begin(
            program,
            EffectAuditPreparationBudgets {
                max_records: 0,
                ..EffectAuditPreparationBudgets::default()
            },
        )
        .unwrap();
        assert_eq!(
            session.bounds_builder().insert_declared_contract(
                local,
                &canonical,
                &OperationalSummary::total_and_observation_free(),
            ),
            Err(EffectPreparationError::RecordBudgetExceeded { limit: 0 })
        );
        assert!(session.staged_records.is_empty());
    }

    #[test]
    fn every_sealed_origin_kind_has_domain_separated_stable_identity() {
        let program = materialized_primitive_program();
        let (_, canonical) = first_protocol(&program);
        let kinds = [
            OperationalBoundClaimOriginKind::DeclaredProtocolContract,
            OperationalBoundClaimOriginKind::VerifiedCertificate,
            OperationalBoundClaimOriginKind::TrustedPrimitiveContract(PrimitiveId::BoolAnd),
            OperationalBoundClaimOriginKind::ImportedVerifiedContract,
            OperationalBoundClaimOriginKind::ExplicitAdmission,
        ];
        let origins = kinds
            .into_iter()
            .map(|kind| {
                OperationalBoundClaimOrigin::from_sealed_source(kind, &canonical, 4_096).unwrap()
            })
            .collect::<Vec<_>>();
        assert_eq!(
            origins
                .iter()
                .map(|origin| origin.canonical_bytes.as_ref())
                .collect::<BTreeSet<_>>()
                .len(),
            origins.len()
        );
        assert!(origins.iter().all(|origin| {
            origin
                .canonical_bytes
                .windows(4)
                .all(|window| window != [0xde, 0xad, 0xbe, 0xef])
        }));
    }

    #[test]
    fn cross_artifact_local_id_does_not_override_canonical_identity() {
        let first = materialized_primitive_program();
        let (local, canonical) = first_protocol(&first);

        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::BoolNot,
                arity: 1,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(root);
        let mut module = MonoCatModule::new(graph);
        let definition = module.definitions.push(MonoCatDefinition {
            name: "ea3p_fixture.not".to_owned(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        module.exports.push(definition);
        let erased = EvidenceErasedMonoCatProgram::validate(
            MonomorphizedMonoCatProgram::from_parts(module, StructureGraph::new()),
        )
        .unwrap();
        let second = CallableMaterialization::run(
            crate::compiler::semantic_signature::derive(erased).unwrap(),
        )
        .unwrap();
        let (second_local, second_canonical) = first_protocol(&second);
        assert_eq!(local.index(), second_local.index());
        assert_ne!(canonical, second_canonical);
        let session =
            EffectAuditPreparationSession::begin(second, EffectAuditPreparationBudgets::default())
                .unwrap();
        assert!(matches!(
            session.bind_protocol(second_local, &canonical),
            Err(EffectPreparationError::ProtocolCoordinateMismatch(_))
        ));
    }

    #[test]
    fn bounded_expression_lifecycle_is_stack_safe_at_the_configured_ceiling() {
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| {
                let depth = OperationalEncodingLimits::default().max_expression_depth;
                let mut effect = SemanticEffectExpr::Empty;
                for _ in 1..depth {
                    effect = SemanticEffectExpr::Repeat(Box::new(effect));
                }
                let summary = OperationalSummary {
                    effects: effect,
                    ..OperationalSummary::total_and_observation_free()
                };
                let limits = OperationalEncodingLimits {
                    max_expression_depth: depth,
                    ..OperationalEncodingLimits::default()
                };
                let canonical =
                    CanonicalOperationalSummary::explicit_contract(&summary, limits).unwrap();
                let cloned = canonical.clone();
                assert_eq!(canonical, cloned);

                let mut too_deep = summary;
                too_deep.effects = SemanticEffectExpr::Repeat(Box::new(too_deep.effects));
                assert!(matches!(
                    CanonicalOperationalSummary::explicit_contract(&too_deep, limits),
                    Err(EffectPreparationError::ExpressionDepthExceeded { .. })
                ));
                drop(too_deep);
                drop(cloned);
                drop(canonical);
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn imported_snapshot_requires_exact_topology_and_authorities() {
        let first_program = materialized_primitive_program();
        let (local, canonical) = first_protocol(&first_program);
        let mut first = EffectAuditPreparationSession::begin(
            first_program,
            EffectAuditPreparationBudgets::default(),
        )
        .unwrap();
        first
            .bounds_builder()
            .insert_declared_contract(
                local,
                &canonical,
                &OperationalSummary::total_and_observation_free(),
            )
            .unwrap();
        first.seal_bounds().unwrap();
        let imported = first.sealed.as_ref().unwrap().clone();

        let second_program = materialized_primitive_program();
        let second = EffectAuditPreparationSession::begin(
            second_program,
            EffectAuditPreparationBudgets::default(),
        )
        .unwrap();
        second.validate_imported_snapshot(&imported).unwrap();

        let mut tampered = imported;
        tampered.summary_schema.canonical_bytes[0] ^= 1;
        assert_eq!(
            second.validate_imported_snapshot(&tampered),
            Err(EffectPreparationError::AuthorityVersionMismatch)
        );

        let mut wrong_origin_schema = first.sealed.as_ref().unwrap().clone();
        let last = wrong_origin_schema.origin_schema.canonical_bytes.len() - 1;
        wrong_origin_schema.origin_schema.canonical_bytes[last] ^= 1;
        wrong_origin_schema.origin_schema.fingerprint = stable_fingerprint(
            CLAIM_ORIGIN_SCHEMA_DOMAIN,
            &wrong_origin_schema.origin_schema.canonical_bytes,
        );
        assert_eq!(
            second.validate_imported_snapshot(&wrong_origin_schema),
            Err(EffectPreparationError::ClaimOriginSchemaMismatch)
        );

        let mut collision = first.sealed.as_ref().unwrap().clone();
        let last = collision.canonical_bytes.len() - 1;
        collision.canonical_bytes[last] ^= 1;
        assert_eq!(
            second.validate_imported_snapshot(&collision),
            Err(EffectPreparationError::SealedBoundsDigestCollision)
        );
    }

    #[test]
    fn control_free_preparation_binds_fresh_ea2_ea3b_and_the_exact_snapshot() {
        let source = materialized_primitive_program();
        let expected_topology = source.callable_topology().canonical_bytes().to_vec();
        let mut session =
            EffectAuditPreparationSession::begin(source, EffectAuditPreparationBudgets::default())
                .unwrap();
        let (expected_snapshot_bytes, expected_snapshot_fingerprint) = {
            let sealed = session.seal_bounds().unwrap();
            (sealed.canonical_bytes.clone(), sealed.fingerprint)
        };
        let route = session
            .prepare_control_route(Ea3pControlPreparationBudgets::default())
            .unwrap();
        let Ea3pPreparedControlRoute::ControlFree(prepared) = route else {
            panic!("primitive fixture must be control-free");
        };
        assert!(prepared.empty_inventory.traversals.is_empty());
        assert!(prepared.empty_inventory.iterations.is_empty());
        assert_eq!(
            prepared.common.structural.source_topology_bytes.as_ref(),
            expected_topology
        );
        assert_eq!(
            prepared.common.scc.source_topology_bytes(),
            expected_topology
        );
        assert_eq!(
            prepared.common.bounds.source_topology_bytes.as_ref(),
            expected_topology
        );
        assert_eq!(
            prepared.common.bounds.canonical_bytes,
            expected_snapshot_bytes
        );
        assert_eq!(
            prepared.common.bounds.fingerprint,
            expected_snapshot_fingerprint
        );
        assert!(
            prepared
                .common
                .structural
                .ea1
                .primitive_registry
                .collision_checked_equal(&prepared.common.bounds.ea1.primitive_registry)
                .unwrap()
        );
        assert!(
            prepared
                .common
                .structural
                .ea1
                .node_profile
                .collision_checked_equal(&prepared.common.bounds.ea1.node_profile)
                .unwrap()
        );
        assert_eq!(prepared.common.structural.program.occurrence_count(), 1);
    }

    #[test]
    fn fresh_ea2_rejects_a_mismatched_paired_node_profile() {
        let source = materialized_primitive_program();
        let mut session =
            EffectAuditPreparationSession::begin(source, EffectAuditPreparationBudgets::default())
                .unwrap();
        session.ea1.node_profile.canonical_bytes[0] ^= 1;
        assert_eq!(
            session
                .prepare_control_route(Ea3pControlPreparationBudgets::default())
                .unwrap_err(),
            EffectPreparationError::StructuralOperational(
                StructuralOperationalError::Ea1AuthorityMismatch
            )
        );
    }

    #[test]
    fn fresh_ea3b_rejects_unequal_source_bytes_even_with_equal_fingerprint() {
        let source = materialized_primitive_program();
        let mut bytes_tampered = CanonicalSccOperationalAuthorityV2::build(&source).unwrap();
        crate::compiler::effect_scc::tamper_source_topology_bytes_for_test(&mut bytes_tampered);
        assert_eq!(
            bytes_tampered.validate_source(&source).unwrap_err(),
            OperationalSccAuthorityError::SourceTopologyMismatch
        );

        let mut fingerprint_tampered = CanonicalSccOperationalAuthorityV2::build(&source).unwrap();
        crate::compiler::effect_scc::tamper_source_topology_fingerprint_for_test(
            &mut fingerprint_tampered,
        );
        assert_eq!(
            fingerprint_tampered.validate_source(&source).unwrap_err(),
            OperationalSccAuthorityError::SourceTopologyMismatch
        );
    }

    #[test]
    fn empty_direct_and_recursive_traversal_free_programs_are_control_free() {
        for source in [
            materialized_empty_program(),
            materialized_static_call_program(false),
            materialized_static_call_program(true),
        ] {
            let route = EffectAuditPreparationSession::begin(
                source,
                EffectAuditPreparationBudgets::default(),
            )
            .unwrap()
            .prepare_control_route(Ea3pControlPreparationBudgets::default())
            .unwrap();
            let Ea3pPreparedControlRoute::ControlFree(prepared) = route else {
                panic!("traversal-free fixture must remain control-free");
            };
            assert!(prepared.empty_inventory.traversals.is_empty());
            assert!(prepared.empty_inventory.iterations.is_empty());
        }
    }

    #[test]
    fn ea3p_c_control_free_route_invokes_prepared_ea3c_once_and_publishes_complete() {
        let before = crate::compiler::effect_resolution::prepared_ea3c_invocation_count_for_test();
        for source in [
            materialized_empty_program(),
            materialized_static_call_program(false),
            materialized_static_call_program(true),
        ] {
            let expected_definitions = source.module().definitions.len();
            let outcome = EffectAuditPreparationSession::begin(
                source,
                EffectAuditPreparationBudgets::default(),
            )
            .unwrap()
            .resolve()
            .unwrap();
            let Ea3ResolutionOutcome::Complete(ready) = outcome else {
                panic!("control-free fixture must publish Complete");
            };
            assert_eq!(ready.definition_summary_count(), expected_definitions);
            assert_eq!(ready.pending_obligation_counts(), (0, 0));
            assert_eq!(ready.bounds_finalization_count(), 1);
            assert_eq!(
                ready
                    .prepared_source()
                    .callable_topology()
                    .canonical_bytes(),
                ready.scc_authority().source_topology_bytes()
            );
            if expected_definitions == 0 {
                assert_eq!(ready.equation_set_count(), 0);
            }
        }
        let after = crate::compiler::effect_resolution::prepared_ea3c_invocation_count_for_test();
        assert_eq!(after - before, 3);
    }

    #[test]
    fn ea3p_c_control_bearing_route_wraps_prepared_authority_without_ea3c() {
        for source in [
            materialized_closed_traversal_program(PrimitiveId::OptionMap),
            materialized_open_traversal_program(PrimitiveId::VectorMap),
            materialized_iterate_program(false),
            materialized_traversal_and_iterate_program(),
        ] {
            let before =
                crate::compiler::effect_resolution::prepared_ea3c_invocation_count_for_test();
            let outcome = EffectAuditPreparationSession::begin(
                source,
                EffectAuditPreparationBudgets::default(),
            )
            .unwrap()
            .resolve()
            .unwrap();
            let Ea3ResolutionOutcome::RequiresControlResolution(prepared) = outcome else {
                panic!("control-bearing fixture must remain unresolved");
            };
            prepared.validate_sealed().unwrap();
            let (traversals, iterations) = prepared.control_counts();
            assert!(traversals > 0 || iterations > 0);
            assert_eq!(
                crate::compiler::effect_resolution::prepared_ea3c_invocation_count_for_test(),
                before
            );
        }
    }

    #[test]
    fn ea3p_c_provisional_authority_has_no_downstream_consumer() {
        let later_phase_sources = [
            include_str!("pipeline.rs"),
            include_str!("representation_classifier.rs"),
            include_str!("ssa_lowerer.rs"),
            include_str!("mono_cat_phase.rs"),
            include_str!("ownership.rs"),
        ];
        for source in later_phase_sources {
            assert!(!source.contains("Ea3ResolutionOutcome"));
            assert!(!source.contains("Ea3cReadyOperationalProgram"));
            assert!(!source.contains("Ea3dPreparedOperationalProgram"));
        }
        let resolution = include_str!("effect_resolution.rs");
        let production = resolution
            .split("#[cfg(test)]\nmod tests")
            .next()
            .expect("production source prefix");
        assert!(production.contains("resolve_ea3c_from_prepared"));
        assert!(!production.contains(concat!(
            "RecursiveCallable",
            "Resolution::resolve(\n        prepared"
        )));
    }

    #[test]
    fn closed_option_and_vector_traversals_select_control_without_ea3c() {
        for primitive in [PrimitiveId::OptionMap, PrimitiveId::VectorMap] {
            let mut session = EffectAuditPreparationSession::begin(
                materialized_closed_traversal_program(primitive),
                EffectAuditPreparationBudgets::default(),
            )
            .unwrap();
            let (expected_snapshot_bytes, expected_snapshot_fingerprint) = {
                let sealed = session.seal_bounds().unwrap();
                (sealed.canonical_bytes.clone(), sealed.fingerprint)
            };
            let route = session
                .prepare_control_route(Ea3pControlPreparationBudgets::default())
                .unwrap();
            let Ea3pPreparedControlRoute::RequiresControl(prepared) = route else {
                panic!("traversal fixture must require control resolution");
            };
            assert_eq!(prepared.inventory.traversals.len(), 1);
            assert!(prepared.inventory.iterations.is_empty());
            assert_eq!(
                prepared.common.bounds.canonical_bytes,
                expected_snapshot_bytes
            );
            assert_eq!(
                prepared.common.bounds.fingerprint,
                expected_snapshot_fingerprint
            );
            let traversal = &prepared.inventory.traversals[0];
            assert_eq!(
                traversal.kind,
                match primitive {
                    PrimitiveId::OptionMap => PreparedTraversalKind::OptionMap,
                    PrimitiveId::VectorMap => PreparedTraversalKind::VectorMap,
                    _ => unreachable!(),
                }
            );
            let PreparedTraversalDisposition::Closed(arms) = &traversal.disposition else {
                panic!("fixture must have closed W1 candidate authority");
            };
            assert_eq!(arms.len(), 1);
            assert_eq!(arms[0].ordinal, 0);
            assert_eq!(prepared.common.structural.program.occurrence_count(), 6);
        }
    }

    #[test]
    fn open_option_and_vector_traversals_select_typed_open_control() {
        for primitive in [PrimitiveId::OptionMap, PrimitiveId::VectorMap] {
            let route = EffectAuditPreparationSession::begin(
                materialized_open_traversal_program(primitive),
                EffectAuditPreparationBudgets::default(),
            )
            .unwrap()
            .prepare_control_route(Ea3pControlPreparationBudgets::default())
            .unwrap();
            let Ea3pPreparedControlRoute::RequiresControl(prepared) = route else {
                panic!("open traversal must select the private control route");
            };
            let [traversal] = prepared.inventory.traversals.as_ref() else {
                panic!("expected one complete traversal occurrence");
            };
            assert!(matches!(
                traversal.disposition,
                PreparedTraversalDisposition::Open { .. }
            ));
            assert_eq!(
                traversal.kind,
                match primitive {
                    PrimitiveId::OptionMap => PreparedTraversalKind::OptionMap,
                    PrimitiveId::VectorMap => PreparedTraversalKind::VectorMap,
                    _ => unreachable!(),
                }
            );
            assert!(prepared.inventory.iterations.is_empty());
        }
    }

    #[test]
    fn one_shared_traversal_node_produces_two_occurrence_records() {
        let source = materialized_shared_closed_traversal_program(PrimitiveId::OptionMap);
        assert_eq!(source.callable_topology().traversal_invocations().len(), 2);
        let route =
            EffectAuditPreparationSession::begin(source, EffectAuditPreparationBudgets::default())
                .unwrap()
                .prepare_control_route(Ea3pControlPreparationBudgets::default())
                .unwrap();
        let Ea3pPreparedControlRoute::RequiresControl(prepared) = route else {
            panic!("shared traversal must select the private control route");
        };
        assert_eq!(prepared.inventory.traversals.len(), 2);
        assert_eq!(
            prepared.inventory.traversals[0].occurrence.node,
            prepared.inventory.traversals[1].occurrence.node
        );
        assert_ne!(
            prepared.inventory.traversals[0]
                .occurrence
                .occurrence
                .structural_path,
            prepared.inventory.traversals[1]
                .occurrence
                .occurrence
                .structural_path
        );
    }

    #[test]
    fn traversal_and_iterate_are_both_inventoried_before_route_selection() {
        let route = EffectAuditPreparationSession::begin(
            materialized_traversal_and_iterate_program(),
            EffectAuditPreparationBudgets::default(),
        )
        .unwrap()
        .prepare_control_route(Ea3pControlPreparationBudgets::default())
        .unwrap();
        let Ea3pPreparedControlRoute::RequiresControl(prepared) = route else {
            panic!("mixed control fixture must select the private control route");
        };
        assert_eq!(prepared.inventory.traversals.len(), 1);
        assert_eq!(prepared.inventory.iterations.len(), 1);
        assert!(matches!(
            prepared.inventory.traversals[0].disposition,
            PreparedTraversalDisposition::Closed(_)
        ));
        assert_eq!(
            prepared.inventory.iterations[0].relative_step_path.as_ref(),
            [0]
        );
    }

    #[test]
    fn one_iteration_site_expands_to_two_occurrence_records() {
        let session = EffectAuditPreparationSession::begin(
            materialized_iterate_program(true),
            EffectAuditPreparationBudgets::default(),
        )
        .unwrap();
        let route = session
            .prepare_control_route(Ea3pControlPreparationBudgets::default())
            .unwrap();
        let Ea3pPreparedControlRoute::RequiresControl(prepared) = route else {
            panic!("Iterate fixture must require control resolution");
        };
        assert_eq!(
            prepared
                .common
                .source
                .callable_topology()
                .iterations()
                .len(),
            1
        );
        assert_eq!(prepared.inventory.iterations.len(), 2);
        assert_eq!(
            prepared.inventory.iterations[0].iteration,
            prepared.inventory.iterations[1].iteration
        );
        assert_ne!(
            prepared.inventory.iterations[0]
                .occurrence
                .occurrence
                .structural_path,
            prepared.inventory.iterations[1]
                .occurrence
                .occurrence
                .structural_path
        );
        for iteration in &prepared.inventory.iterations {
            assert_eq!(iteration.relative_step_path.as_ref(), [0]);
            assert_eq!(iteration.capture_components, 0);
            assert!(
                iteration
                    .step
                    .occurrence
                    .structural_path
                    .starts_with(iteration.occurrence.occurrence.structural_path.as_ref())
            );
        }
    }

    #[test]
    fn traversal_and_iteration_relations_fail_closed_when_drafts_are_tampered() {
        let source = materialized_closed_traversal_program(PrimitiveId::OptionMap);
        let ea1 = SealedEa1LocalOperationalSemanticsAuthority::reconstruct().unwrap();
        let structural = StructuralEffectAudit::build_with_authority(
            &source,
            &ea1,
            StructuralOperationalLimits::default(),
        )
        .unwrap();
        let scc = CanonicalSccOperationalAuthorityV2::build(&source).unwrap();
        let mut raw = scan_control_occurrences(
            &source,
            &structural,
            Ea3pControlPreparationBudgets::default(),
        )
        .unwrap();
        raw.traversals[0].kind = PreparedTraversalKind::VectorMap;
        assert_eq!(
            build_and_validate_control_inventory(
                &source,
                &structural,
                &scc,
                raw,
                Ea3pControlPreparationBudgets::default(),
                None,
            )
            .unwrap_err(),
            EffectPreparationError::TraversalAuthorityMismatch
        );

        let mut missing = scan_control_occurrences(
            &source,
            &structural,
            Ea3pControlPreparationBudgets::default(),
        )
        .unwrap();
        missing.traversals.clear();
        assert_eq!(
            build_and_validate_control_inventory(
                &source,
                &structural,
                &scc,
                missing,
                Ea3pControlPreparationBudgets::default(),
                None,
            )
            .unwrap_err(),
            EffectPreparationError::TraversalOccurrenceSetMismatch
        );

        let mut duplicate = scan_control_occurrences(
            &source,
            &structural,
            Ea3pControlPreparationBudgets::default(),
        )
        .unwrap();
        duplicate.traversals.push(duplicate.traversals[0].clone());
        assert_eq!(
            build_and_validate_control_inventory(
                &source,
                &structural,
                &scc,
                duplicate,
                Ea3pControlPreparationBudgets::default(),
                None,
            )
            .unwrap_err(),
            EffectPreparationError::TraversalOccurrenceSetMismatch
        );

        let iterate_source = materialized_iterate_program(false);
        let structural = StructuralEffectAudit::build_with_authority(
            &iterate_source,
            &ea1,
            StructuralOperationalLimits::default(),
        )
        .unwrap();
        let scc = CanonicalSccOperationalAuthorityV2::build(&iterate_source).unwrap();
        let mut raw = scan_control_occurrences(
            &iterate_source,
            &structural,
            Ea3pControlPreparationBudgets::default(),
        )
        .unwrap();
        raw.iterations[0].step.occurrence.structural_path = Box::new([]);
        assert_eq!(
            build_and_validate_control_inventory(
                &iterate_source,
                &structural,
                &scc,
                raw,
                Ea3pControlPreparationBudgets::default(),
                None,
            )
            .unwrap_err(),
            EffectPreparationError::IterationAuthorityMismatch
        );

        let mut missing = scan_control_occurrences(
            &iterate_source,
            &structural,
            Ea3pControlPreparationBudgets::default(),
        )
        .unwrap();
        missing.iterations.clear();
        assert_eq!(
            build_and_validate_control_inventory(
                &iterate_source,
                &structural,
                &scc,
                missing,
                Ea3pControlPreparationBudgets::default(),
                None,
            )
            .unwrap_err(),
            EffectPreparationError::IterationOccurrenceSetMismatch
        );

        let mut wrong_step = scan_control_occurrences(
            &iterate_source,
            &structural,
            Ea3pControlPreparationBudgets::default(),
        )
        .unwrap();
        wrong_step.iterations[0].step.node = wrong_step.iterations[0].occurrence.node;
        assert_eq!(
            build_and_validate_control_inventory(
                &iterate_source,
                &structural,
                &scc,
                wrong_step,
                Ea3pControlPreparationBudgets::default(),
                None,
            )
            .unwrap_err(),
            EffectPreparationError::IterationAuthorityMismatch
        );
    }

    #[test]
    fn every_private_preparation_stage_fails_transactionally() {
        for stage in [
            Ea3pControlPreparationStage::BoundsFinalization,
            Ea3pControlPreparationStage::Ea2Construction,
            Ea3pControlPreparationStage::Ea3bConstruction,
            Ea3pControlPreparationStage::TopologyWitnessComparison,
            Ea3pControlPreparationStage::CompleteControlScan,
            Ea3pControlPreparationStage::TraversalRelationValidation,
            Ea3pControlPreparationStage::IterationRelationValidation,
            Ea3pControlPreparationStage::ControlFreeSealing,
        ] {
            let session = EffectAuditPreparationSession::begin(
                materialized_primitive_program(),
                EffectAuditPreparationBudgets::default(),
            )
            .unwrap();
            assert_eq!(
                session
                    .prepare_control_route_with_failure_for_test(
                        Ea3pControlPreparationBudgets::default(),
                        stage,
                    )
                    .unwrap_err(),
                EffectPreparationError::InjectedControlPreparationFailure(stage)
            );
        }
        let session = EffectAuditPreparationSession::begin(
            materialized_closed_traversal_program(PrimitiveId::OptionMap),
            EffectAuditPreparationBudgets::default(),
        )
        .unwrap();
        assert_eq!(
            session
                .prepare_control_route_with_failure_for_test(
                    Ea3pControlPreparationBudgets::default(),
                    Ea3pControlPreparationStage::ControlBearingSealing,
                )
                .unwrap_err(),
            EffectPreparationError::InjectedControlPreparationFailure(
                Ea3pControlPreparationStage::ControlBearingSealing
            )
        );
    }

    #[test]
    fn ea2_lifecycle_is_bounded_before_recursive_tree_construction() {
        const DEPTH_LIMIT: usize = 64;
        assert_eq!(
            StructuralOperationalLimits::default().maximum_depth,
            DEPTH_LIMIT
        );
        let exact = materialized_deep_metadata_program(DEPTH_LIMIT);
        let fail_after_ea2 = materialized_deep_metadata_program(DEPTH_LIMIT);
        let path_over = materialized_deep_metadata_program(16);
        let one_over = materialized_deep_metadata_program(DEPTH_LIMIT + 1);
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(move || {
                let session = EffectAuditPreparationSession::begin(
                    exact,
                    EffectAuditPreparationBudgets::default(),
                )
                .unwrap();
                let mut budgets = Ea3pControlPreparationBudgets::default();
                budgets.structural.maximum_depth = DEPTH_LIMIT;
                let route = session.prepare_control_route(budgets).unwrap();
                let Ea3pPreparedControlRoute::ControlFree(prepared) = route else {
                    panic!("metadata chain must remain control-free");
                };
                assert_eq!(
                    prepared.common.structural.program.maximum_depth(),
                    DEPTH_LIMIT
                );
                let definition = prepared
                    .common
                    .source
                    .module()
                    .definitions
                    .keys()
                    .next()
                    .expect("deep fixture definition");
                let root = prepared
                    .common
                    .structural
                    .program
                    .definition(definition)
                    .expect("deep fixture EA-2 root");
                let cloned_root = root.clone();
                assert_eq!(root, &cloned_root);
                drop(cloned_root);
                drop(prepared);

                let session = EffectAuditPreparationSession::begin(
                    fail_after_ea2,
                    EffectAuditPreparationBudgets::default(),
                )
                .unwrap();
                assert_eq!(
                    session
                        .prepare_control_route_with_failure_for_test(
                            Ea3pControlPreparationBudgets::default(),
                            Ea3pControlPreparationStage::Ea2Construction,
                        )
                        .unwrap_err(),
                    EffectPreparationError::InjectedControlPreparationFailure(
                        Ea3pControlPreparationStage::Ea2Construction
                    )
                );

                let session = EffectAuditPreparationSession::begin(
                    path_over,
                    EffectAuditPreparationBudgets::default(),
                )
                .unwrap();
                let mut budgets = Ea3pControlPreparationBudgets::default();
                budgets.structural.maximum_path_ordinals = 119;
                assert_eq!(
                    session.prepare_control_route(budgets).unwrap_err(),
                    EffectPreparationError::StructuralOperational(
                        StructuralOperationalError::OperationalPathOrdinalBudgetExceeded {
                            budget: 119,
                        }
                    )
                );

                let session = EffectAuditPreparationSession::begin(
                    one_over,
                    EffectAuditPreparationBudgets::default(),
                )
                .unwrap();
                let mut budgets = Ea3pControlPreparationBudgets::default();
                budgets.structural.maximum_depth = DEPTH_LIMIT;
                assert_eq!(
                    session.prepare_control_route(budgets).unwrap_err(),
                    EffectPreparationError::StructuralOperational(
                        StructuralOperationalError::OperationalDepthBudgetExceeded {
                            actual: DEPTH_LIMIT + 1,
                            budget: DEPTH_LIMIT,
                        }
                    )
                );
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn ea3p_c_full_route_a_lifecycle_and_late_cleanup_are_bounded_stack_safe() {
        const DEPTH_LIMIT: usize = 64;
        let success = materialized_deep_metadata_program(DEPTH_LIMIT);
        let late_failure = materialized_deep_metadata_program(DEPTH_LIMIT);
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(move || {
                let outcome = EffectAuditPreparationSession::begin(
                    success,
                    EffectAuditPreparationBudgets::default(),
                )
                .unwrap()
                .resolve()
                .unwrap();
                let Ea3ResolutionOutcome::Complete(ready) = outcome else {
                    panic!("deep metadata chain must remain control-free");
                };
                assert_eq!(ready.definition_summary_count(), 1);
                drop(ready);

                let route = EffectAuditPreparationSession::begin(
                    late_failure,
                    EffectAuditPreparationBudgets::default(),
                )
                .unwrap()
                .prepare_control_route(Ea3pControlPreparationBudgets::default())
                .unwrap();
                let Ea3pPreparedControlRoute::ControlFree(prepared) = route else {
                    panic!("deep metadata chain must remain control-free");
                };
                assert_eq!(
                    crate::compiler::effect_resolution::resolve_ea3c_from_prepared_with_late_failure_for_test(
                        prepared,
                    )
                    .unwrap_err(),
                    crate::compiler::effect_resolution::CallableResolutionError::InjectedPreparedResolutionFailure
                );
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn new_control_preparation_budgets_fail_at_the_boundary() {
        let source = materialized_closed_traversal_program(PrimitiveId::OptionMap);
        let mut budgets = Ea3pControlPreparationBudgets::default();
        budgets.max_control_inventory_entries = 0;
        let session =
            EffectAuditPreparationSession::begin(source, EffectAuditPreparationBudgets::default())
                .unwrap();
        assert_eq!(
            session.prepare_control_route(budgets).unwrap_err(),
            EffectPreparationError::ControlInventoryBudgetExceeded { limit: 0 }
        );

        let source = materialized_closed_traversal_program(PrimitiveId::OptionMap);
        let mut budgets = Ea3pControlPreparationBudgets::default();
        budgets.max_candidate_arm_relation_work = 0;
        let session =
            EffectAuditPreparationSession::begin(source, EffectAuditPreparationBudgets::default())
                .unwrap();
        assert_eq!(
            session.prepare_control_route(budgets).unwrap_err(),
            EffectPreparationError::CandidateArmRelationWorkBudgetExceeded { limit: 0 }
        );
    }

    #[test]
    fn control_preparation_limits_accept_the_exact_boundary_and_reject_one_less() {
        let source = materialized_closed_traversal_program(PrimitiveId::OptionMap);
        let ea1 = SealedEa1LocalOperationalSemanticsAuthority::reconstruct().unwrap();
        let structural = StructuralEffectAudit::build_with_authority(
            &source,
            &ea1,
            StructuralOperationalLimits::default(),
        )
        .unwrap();
        let scc_bytes = CanonicalSccOperationalAuthorityV2::build(&source)
            .unwrap()
            .source_topology_bytes()
            .len();
        let traversal_work = 2usize;
        let arm_work = 1usize;
        let retained_paths = 2usize;
        let aggregate = structural
            .construction_work()
            .checked_add(structural.path_ordinal_count())
            .and_then(|value| value.checked_add(structural.occurrence_count()))
            .and_then(|value| value.checked_add(traversal_work))
            .and_then(|value| value.checked_add(arm_work))
            .and_then(|value| value.checked_add(retained_paths))
            .and_then(|value| value.checked_add(scc_bytes))
            .unwrap();

        let exact = Ea3pControlPreparationBudgets {
            max_control_inventory_entries: 1,
            max_inventory_path_ordinals: retained_paths,
            max_traversal_relation_work: traversal_work,
            max_candidate_arm_relation_work: arm_work,
            max_scc_witness_bytes: scc_bytes,
            max_aggregate_preparation_work: aggregate,
            ..Ea3pControlPreparationBudgets::default()
        };
        assert!(
            EffectAuditPreparationSession::begin(
                materialized_closed_traversal_program(PrimitiveId::OptionMap),
                EffectAuditPreparationBudgets::default(),
            )
            .unwrap()
            .prepare_control_route(exact)
            .is_ok()
        );

        for (budgets, expected) in [
            (
                Ea3pControlPreparationBudgets {
                    max_control_inventory_entries: 0,
                    ..Ea3pControlPreparationBudgets::default()
                },
                EffectPreparationError::ControlInventoryBudgetExceeded { limit: 0 },
            ),
            (
                Ea3pControlPreparationBudgets {
                    max_inventory_path_ordinals: retained_paths - 1,
                    ..Ea3pControlPreparationBudgets::default()
                },
                EffectPreparationError::ControlPathOrdinalBudgetExceeded {
                    limit: retained_paths - 1,
                },
            ),
            (
                Ea3pControlPreparationBudgets {
                    max_traversal_relation_work: traversal_work - 1,
                    ..Ea3pControlPreparationBudgets::default()
                },
                EffectPreparationError::TraversalRelationWorkBudgetExceeded {
                    limit: traversal_work - 1,
                },
            ),
            (
                Ea3pControlPreparationBudgets {
                    max_candidate_arm_relation_work: arm_work - 1,
                    ..Ea3pControlPreparationBudgets::default()
                },
                EffectPreparationError::CandidateArmRelationWorkBudgetExceeded {
                    limit: arm_work - 1,
                },
            ),
            (
                Ea3pControlPreparationBudgets {
                    max_scc_witness_bytes: scc_bytes - 1,
                    ..Ea3pControlPreparationBudgets::default()
                },
                EffectPreparationError::SccWitnessByteBudgetExceeded {
                    limit: scc_bytes - 1,
                },
            ),
            (
                Ea3pControlPreparationBudgets {
                    max_aggregate_preparation_work: aggregate - 1,
                    ..Ea3pControlPreparationBudgets::default()
                },
                EffectPreparationError::AggregatePreparationWorkBudgetExceeded {
                    limit: aggregate - 1,
                },
            ),
        ] {
            assert_eq!(
                EffectAuditPreparationSession::begin(
                    materialized_closed_traversal_program(PrimitiveId::OptionMap),
                    EffectAuditPreparationBudgets::default(),
                )
                .unwrap()
                .prepare_control_route(budgets)
                .unwrap_err(),
                expected
            );
        }

        let exact_iteration = Ea3pControlPreparationBudgets {
            max_iteration_relation_work: 2,
            ..Ea3pControlPreparationBudgets::default()
        };
        assert!(
            EffectAuditPreparationSession::begin(
                materialized_iterate_program(false),
                EffectAuditPreparationBudgets::default(),
            )
            .unwrap()
            .prepare_control_route(exact_iteration)
            .is_ok()
        );
        let one_less = Ea3pControlPreparationBudgets {
            max_iteration_relation_work: 1,
            ..Ea3pControlPreparationBudgets::default()
        };
        assert_eq!(
            EffectAuditPreparationSession::begin(
                materialized_iterate_program(false),
                EffectAuditPreparationBudgets::default(),
            )
            .unwrap()
            .prepare_control_route(one_less)
            .unwrap_err(),
            EffectPreparationError::IterationRelationWorkBudgetExceeded { limit: 1 }
        );
    }

    #[test]
    fn architecture_exposes_no_raw_or_resolver_bypass() {
        let source = include_str!("effect_preparation.rs");
        let production = source
            .split("#[cfg(test)]\nmod tests")
            .next()
            .expect("production source prefix");
        for forbidden in [
            concat!("pub struct Ea3", "ResolutionOutcome"),
            concat!("pub struct Ea3d", "PreparedOperationalProgram"),
            concat!("pub fn res", "olve("),
            concat!("from_legacy", "_bounds"),
            concat!("from_raw", "_parts"),
            concat!("impl Serialize for EffectAudit", "PreparationSession"),
            concat!("OperationalBoundClaimOrigin::", "new"),
            concat!("impl Clone for Ea3p", "ControlFreePrepared"),
            concat!("impl Clone for Ea3d", "PreparedOperationalProgram"),
            concat!("RecursiveCallable", "Resolution::resolve"),
            concat!("TraversalResolution", "Deferred"),
            concat!("IterateResolution", "Deferred"),
        ] {
            assert!(
                !source.contains(forbidden),
                "forbidden EA-3P preparation API: {forbidden}"
            );
        }
        assert!(!source.contains("#[derive(Clone)]\npub(crate) struct Ea3pControlFreePrepared"));
        assert!(
            !source.contains("#[derive(Clone)]\npub(crate) struct Ea3dPreparedOperationalProgram")
        );
        assert!(production.contains("pub(crate) enum Ea3ResolutionOutcome"));
        assert!(production.contains("resolve_ea3c_from_prepared"));
        assert!(!production.contains(concat!("RecursiveCallable", "Resolution::resolve")));
        assert!(
            !production.contains(
                "pub(crate) fn prepare_control_route(\n        self,\n        structural"
            )
        );
        assert!(
            !production
                .contains("pub(crate) fn prepare_control_route(\n        self,\n        scc")
        );

        let route_start = production
            .find("struct Ea3pPreparedCommon")
            .expect("private prepared route definitions");
        let route_end = production[route_start..]
            .find("pub(crate) struct TopologyBoundOperationalBoundsBuilder")
            .map(|offset| route_start + offset)
            .expect("end of private prepared route definitions");
        let routes = &production[route_start..route_end];
        for forbidden in [
            "summary",
            "equation",
            "may_failure",
            "readiness",
            "pending",
            "resolved_arena",
        ] {
            assert!(
                !routes.contains(forbidden),
                "EA-3P-B route prematurely contains {forbidden} authority"
            );
        }

        let iteration_start = production
            .find("struct PreparedIterationOccurrence")
            .expect("prepared Iterate occurrence schema");
        let iteration_end = production[iteration_start..]
            .find("struct CompleteControlInventory")
            .map(|offset| iteration_start + offset)
            .expect("end of prepared Iterate occurrence schema");
        let iteration_schema = &production[iteration_start..iteration_end];
        assert!(!iteration_schema.contains("OperationalOccurrenceExpr"));
        assert!(!iteration_schema.contains("OperationalStructureExpr"));
    }
}

#[cfg(test)]
mod s1_r8_production_pair_tests {
    use super::*;

    #[test]
    fn production_27_registry_and_26_rules_match_complete_frozen_bytes() {
        fn from_hex(hex: &str) -> Vec<u8> {
            assert_eq!(hex.len() % 2, 0);
            (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                .collect()
        }
        // Frozen independent F0045 paper model, not bytes produced by this test.
        let registry = from_hex(
            "2b000000000000006c6f6f6d2e6566666563742d61756469742e6561312e7072696d69746976652d72656769737472792e763101001b0000000000000001020000000000000001b0010213010000000000000001210b02020000000000000001b0010111210b03020000000000000001b0010111210b04020000000000000001b0010213010000000000000001210b05020000000000000001b0010111210b06020000000000000001b0010111210b07020000000000000001b0010213010000000000000001210b08020000000000000001b0010111210b09020000000000000001b0010111210b0a010000000000000001b0010213010000000000000001210b0b010000000000000001b0010111210b0c010000000000000001b0010111210b0d020000000000000001b001021302000000000000000201210b0e020000000000000001b0010213010000000000000002210b0f020000000000000001b0010213010000000000000003210b10020000000000000001b0010213010000000000000003210b11020000000000000001b0010111210b12020000000000000001b0010111210b13020000000000000001b0010111210b14020000000000000001b0010111210b15020000000000000001b0010111210b16020000000000000001b0010111210b17020000000000000001b0010111210b18020000000000000001b0010111210b19010000000000000001b0010111210b1a02000000000000000db0010111210b1b02000000000000000eb001021301000000000000000423020000000000000022022402000000000000002203210b",
        );
        let node_profile = from_hex(
            "25000000000000006c6f6f6d2e6566666563742d61756469742e6561312e6e6f64652d70726f66696c652e763101001a00000000000000a10101001aa10202001aa10303001aa10401001aa10501001aa10601001aa10701001aa10801001aa10904001aa10a05001aa10b05001aa10c01011aa10d01ff1aa10e01001aa10f09021aa11009001aa11107001aa11208001aa1130a001aa11401001aa1150b001aa1160c031aa11706001aa1180f001aa1190f001aa11a06001a",
        );
        assert_eq!((registry.len(), node_profile.len()), (597, 185));
        assert_eq!(
            (PrimitiveId::ALL.len(), LocalNodeSemanticsRule::ALL.len()),
            (27, 26)
        );
        let authority = SealedEa1LocalOperationalSemanticsAuthority::reconstruct().unwrap();
        authority.validate_against_executable().unwrap();
        assert_eq!(
            authority.primitive_registry().canonical_bytes.as_ref(),
            registry.as_slice()
        );
        assert_eq!(
            authority.node_profile().canonical_bytes.as_ref(),
            node_profile.as_slice()
        );
    }
}

#[cfg(test)]
#[path = "g080_f02_tests.rs"]
mod g080_f02_tests;
