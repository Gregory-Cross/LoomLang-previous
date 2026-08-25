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
use crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram;
use crate::pcg::callable_topology::{
    CallableTopology, CallableTopologyFingerprint, CanonicalCallableProtocolIdentity,
};
use crate::pcg::ids::CallableEntrySignatureId;
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;
use cranelift_entity::EntityRef;
use std::collections::{BTreeMap, BTreeSet};

const PRIMITIVE_REGISTRY_DOMAIN: &[u8] = b"loom.effect-audit.ea1.primitive-registry.v1";
const NODE_PROFILE_DOMAIN: &[u8] = b"loom.effect-audit.ea1.node-profile.v1";
const SUMMARY_SCHEMA_DOMAIN: &[u8] = b"loom.effect-audit.operational-summary-schema.v1";
const CLAIM_ORIGIN_SCHEMA_DOMAIN: &[u8] = b"loom.effect-audit.bound-claim-origin-schema.v1";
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TopologyBoundProtocolRef {
    local: CallableEntrySignatureId,
    canonical: CanonicalCallableProtocolIdentity,
    topology_ordinal: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TopologyBoundOperationalBoundId(u32);

#[derive(Clone, Debug, PartialEq, Eq)]
struct TopologyBoundOperationalBoundRecord {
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
    staged_records: Vec<TopologyBoundOperationalBoundRecord>,
    failed_explicit_attempts: BTreeSet<u32>,
    sealed: Option<SealedTopologyBoundOperationalContracts>,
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
        let mut seen = std::collections::BTreeSet::new();
        let mut bytes = authority_header(PRIMITIVE_REGISTRY_DOMAIN);
        put_len(&mut bytes, entries.len());
        for primitive in entries.iter().copied() {
            if !seen.insert(primitive) {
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
            if !seen.contains(primitive) {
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
        let mut seen = std::collections::BTreeSet::new();
        let mut bytes = authority_header(NODE_PROFILE_DOMAIN);
        put_len(&mut bytes, entries.len());
        for rule in entries.iter().copied() {
            if !seen.insert(rule) {
                return Err(EffectPreparationError::DuplicateNodeRule(rule));
            }
            encode_node_rule(rule, &mut bytes);
        }
        for rule in LocalNodeSemanticsRule::ALL {
            if !seen.contains(rule) {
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
        bytes.extend_from_slice(b"exact-tree-order;recursive-schema;explicit-no-recursive-scc");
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
        bytes.extend_from_slice(
            b"declared;verified-certificate;trusted-primitive;imported-verified;admission",
        );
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
        if bytes.len() > max_bytes {
            return Err(EffectPreparationError::ClaimOriginBudgetExceeded { limit: max_bytes });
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
        Ok(Self {
            source,
            ea1,
            summary_schema: OperationalSummarySchemaIdentity::current(),
            origin_schema: OperationalBoundClaimOriginSchemaIdentity::current(),
            profile: OperationalBoundProfileIdentity::ExactOrMaximalUnknownV1,
            budgets,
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
        let topology = self.source.callable_topology();
        let mut found = None;
        let mut work = 0usize;
        for (ordinal, (local, candidate)) in topology.canonical_protocol_identities().enumerate() {
            work = work.saturating_add(1);
            if work > self.budgets.max_lookup_work {
                return Err(EffectPreparationError::LookupBudgetExceeded {
                    limit: self.budgets.max_lookup_work,
                });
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
        if imported.canonical_bytes.len() > self.budgets.max_imported_bytes {
            return Err(EffectPreparationError::ImportedByteBudgetExceeded {
                limit: self.budgets.max_imported_bytes,
            });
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
        if imported.records.len() > self.budgets.max_records {
            return Err(EffectPreparationError::RecordBudgetExceeded {
                limit: self.budgets.max_records,
            });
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

    pub(crate) fn insert(
        &mut self,
        local: CallableEntrySignatureId,
        supplied_canonical: &CanonicalCallableProtocolIdentity,
        summary: &OperationalSummary,
        origin_kind: OperationalBoundClaimOriginKind,
    ) -> Result<TopologyBoundOperationalBoundId, EffectPreparationError> {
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
        if self.session.staged_records.len() >= self.session.budgets.max_records {
            self.session.failed_explicit_attempts.insert(local_key);
            return Err(EffectPreparationError::RecordBudgetExceeded {
                limit: self.session.budgets.max_records,
            });
        }
        let id = TopologyBoundOperationalBoundId(
            u32::try_from(self.session.staged_records.len()).map_err(|_| {
                EffectPreparationError::RecordBudgetExceeded {
                    limit: self.session.budgets.max_records,
                }
            })?,
        );
        self.session.staged_records.push(record);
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
        if projected > self.session.budgets.max_aggregate_canonical_bytes {
            return Err(EffectPreparationError::AggregateCanonicalBudgetExceeded {
                limit: self.session.budgets.max_aggregate_canonical_bytes,
            });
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
        if bytes.len() > max_bytes {
            return Err(EffectPreparationError::AggregateCanonicalBudgetExceeded {
                limit: max_bytes,
            });
        }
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

fn authority_header(domain: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(domain.len() + 16);
    put_bytes(&mut bytes, domain);
    bytes.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    bytes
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
    bytes.push(0xb0);
    encode_effect_expr(&summary.effects, bytes, limits)?;
    bytes.push(totality_tag(summary.failure.totality));
    encode_failure_expr(&summary.failure.ordered_failures, bytes, limits)?;
    encode_resource_expr(&summary.resources, bytes, limits)?;
    bytes.push(0x0b);
    if bytes.len() > limits.max_canonical_bytes {
        return Err(EffectPreparationError::CanonicalByteBudgetExceeded {
            limit: limits.max_canonical_bytes,
        });
    }
    Ok(())
}

fn encode_effect_expr(
    root: &SemanticEffectExpr,
    bytes: &mut Vec<u8>,
    limits: OperationalEncodingLimits,
) -> Result<(), EffectPreparationError> {
    let mut stack = vec![(root, 1usize)];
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
    let mut stack = vec![(root, 1usize)];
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
    let mut stack = vec![(root, 1usize)];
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
    if depth > limits.max_expression_depth {
        return Err(EffectPreparationError::ExpressionDepthExceeded {
            actual: depth,
            limit: limits.max_expression_depth,
        });
    }
    *nodes = nodes.saturating_add(1);
    if *nodes > limits.max_expression_nodes {
        return Err(EffectPreparationError::ExpressionNodeBudgetExceeded {
            actual: *nodes,
            limit: limits.max_expression_nodes,
        });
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
    use crate::pcg::ids::{BoundId, DefId, EvidenceId, MonoCatId};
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
    fn architecture_exposes_no_raw_or_resolver_bypass() {
        let source = include_str!("effect_preparation.rs");
        for forbidden in [
            concat!("pub struct Ea3", "ResolutionOutcome"),
            concat!("pub struct Ea3d", "PreparedOperationalProgram"),
            concat!("pub fn res", "olve("),
            concat!("from_legacy", "_bounds"),
            concat!("from_raw", "_parts"),
            concat!("impl Serialize for EffectAudit", "PreparationSession"),
        ] {
            assert!(
                !source.contains(forbidden),
                "forbidden EA-3P-A API: {forbidden}"
            );
        }
    }
}
