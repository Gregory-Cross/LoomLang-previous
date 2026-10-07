//! EA-3 callable resolution over frozen EA-2 and W1-CM authority.
//!
//! This checkpoint resolves nonrecursive direct calls, closed indirect
//! dispatch, open protocol calls, and finite recursive SCC equations into a
//! shared immutable arena. EA-3C-R1 adds all-definition conservative
//! may-failure authority, explicit projection completeness, complete dependency
//! comparison, and a sealed ready typestate. Traversal callbacks, Iterate,
//! endpoint authority, and final canonical program summaries remain later
//! checkpoints.

use crate::compiler::effect_audit::{
    FailureAndTotalitySummary, LocalOperationalFacts, OperationalSummary, OrderedFailureExpr,
    ResourceObservationExpr, SemanticEffectExpr, Totality,
};
use crate::compiler::effect_preparation::effect_control::{
    CallbackBehavior, ControlResolutionResource, ControlResolutionTransaction,
    CurrentControlManifest, CurrentControlProjection, CurrentOperationalEquationRequirement,
    CurrentTraversalCallbackContext, CurrentTraversalDisposition, CurrentTraversalManifest,
    DefinitionOperationalSummaryCompleteness, Ea3dAInjectedFailureStage,
    Ea3dControlResolutionLimits, ResolvedControlEquationId, ResolvedControlKind,
    ResolvedTraversalCallbackBindingId, ResolvedTraversalCandidateArm,
    ResolvedTraversalSymbolicTarget, SealedCallbackBehaviorProvider,
};
use crate::compiler::effect_preparation::{
    Ea3ResolutionOutcome, Ea3dPreparedOperationalProgram, Ea3pControlFreePrepared,
    ResolvedOpenProtocolAuthority, SealedTopologyBoundOperationalContracts,
    TopologyBoundOperationalBoundId, TopologyBoundProtocolRef,
};
use crate::compiler::effect_scc::{
    CanonicalCallEdgeKind, CanonicalSccOperationalAuthority, CanonicalTraversalKind,
    OpenDependencyKind, OperationalSccAuthorityError, OperationalSccId,
};
use crate::compiler::effect_structure::{
    OperationalArmIdentity, OperationalOccurrenceExpr, OperationalOccurrenceKey,
    OperationalStructureExpr, StructuralEffectAudit, StructuralOperationalError,
    StructuralOperationalProgram, StructuralRegionIdentity,
};
use crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram;
use crate::pcg::callable_topology::{
    CallableCandidateKnowledge, CallableEdge, CallableTopology, CanonicalCallableProtocolIdentity,
    CanonicalDefinitionIdentity,
};
use crate::pcg::ids::{CallableEntrySignatureId, CallableRecursionSccId, DefId};
use crate::pcg::module::MonoCatModule;
use cranelift_entity::{PrimaryMap, SecondaryMap, entity_impl};
use std::collections::{BTreeMap, BTreeSet};

#[allow(dead_code)]
mod effect_endpoint;
pub(crate) use effect_endpoint::rules as endpoint_rules;

#[allow(dead_code)]
pub(crate) mod finalization_rules;
pub(crate) mod publication_rules;

#[allow(dead_code)]
pub(crate) mod completed_behavior;

#[cfg(test)]
pub(crate) mod operational_comparison;

// EA-3E publishes this provisional authority for EA-4; no downstream consumer
// is permitted until that separately reviewed transition exists.
#[allow(unused_imports)]
pub(crate) use effect_endpoint::{
    Ea3eReadyOperationalProgram, EffectAuditFinalization, EffectAuditFinalizationError,
    EffectAuditedMonoCatProgram, resolve_ea3e,
};

const MAX_RESOLVED_EXPRESSIONS: usize = 65_536;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ResolvedOperationalExprId(u32);
entity_impl!(ResolvedOperationalExprId, "resolved-op");

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DefinitionOperationalSummaryId(u32);
entity_impl!(DefinitionOperationalSummaryId, "definition-op");

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProtocolOperationalBoundId(u32);
entity_impl!(ProtocolOperationalBoundId, "protocol-op-bound");

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OperationalSccEquationSetId(u32);
entity_impl!(OperationalSccEquationSetId, "operational-scc-equations");

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProtocolOperationalBound {
    pub protocol: CallableEntrySignatureId,
    pub maximum: OperationalSummary,
}

/// EffectAudit-owned conservative bounds for open callable protocols.
///
/// W1-CM owns callable shape and usage requirements. It does not own these
/// operational bounds. Missing open-call bounds deliberately resolve to the
/// maximal unknown operational result in EA-3A.
#[derive(Clone, Debug, Default)]
pub struct ProtocolOperationalBounds {
    records: PrimaryMap<ProtocolOperationalBoundId, ProtocolOperationalBound>,
    by_protocol: SecondaryMap<CallableEntrySignatureId, Option<ProtocolOperationalBoundId>>,
}

impl ProtocolOperationalBounds {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(
        &mut self,
        bound: ProtocolOperationalBound,
    ) -> Result<ProtocolOperationalBoundId, CallableResolutionError> {
        if self
            .by_protocol
            .get(bound.protocol)
            .and_then(|entry| *entry)
            .is_some()
        {
            return Err(CallableResolutionError::DuplicateProtocolOperationalBound(
                bound.protocol,
            ));
        }
        let protocol = bound.protocol;
        let id = self.records.push(bound);
        self.by_protocol[protocol] = Some(id);
        Ok(id)
    }

    pub fn get(
        &self,
        protocol: CallableEntrySignatureId,
    ) -> Option<(ProtocolOperationalBoundId, &ProtocolOperationalBound)> {
        let id = self.by_protocol.get(protocol).and_then(|entry| *entry)?;
        Some((id, &self.records[id]))
    }

    pub fn record(&self, id: ProtocolOperationalBoundId) -> Option<&ProtocolOperationalBound> {
        self.records.get(id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InvocationRegionIdentity {
    pub caller_definition: DefId,
    pub call_occurrence_path: Box<[u16]>,
    pub dispatch_arm: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ResolvedOperationalRegionIdentity {
    Structural(StructuralRegionIdentity),
    IndirectDispatch(OperationalOccurrenceKey),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ResolvedOperationalArmIdentity {
    Structural(OperationalArmIdentity),
    IndirectCandidate {
        ordinal: u32,
        definition: CanonicalDefinitionIdentity,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedOperationalArm {
    pub identity: ResolvedOperationalArmIdentity,
    pub body: ResolvedOperationalExprId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResolvedInvocationTarget {
    Definition(DefinitionOperationalSummaryId),
    ProtocolBound(ProtocolOperationalBoundId),
    TopologyBound(TopologyBoundOperationalBoundId),
    UnknownOpenProtocol(CallableEntrySignatureId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResolvedOperationalExprNode {
    Local {
        occurrence: OperationalOccurrenceKey,
        facts: LocalOperationalFacts,
    },
    Seq(Box<[ResolvedOperationalExprId]>),
    Choice {
        region: ResolvedOperationalRegionIdentity,
        arms: Box<[ResolvedOperationalArm]>,
    },
    Invocation {
        invocation: InvocationRegionIdentity,
        target: ResolvedInvocationTarget,
    },
    RecursiveMemberInvocation {
        scc: OperationalSccId,
        target_member: u32,
        invocation: InvocationRegionIdentity,
    },
    Control {
        occurrence: OperationalOccurrenceKey,
        equation: ResolvedControlEquationId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefinitionOperationalBody {
    Acyclic {
        root: ResolvedOperationalExprId,
    },
    RecursiveEntry {
        scc: OperationalSccId,
        equation_set: OperationalSccEquationSetId,
        entry_member: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefinitionOperationalSummary {
    pub definition: DefId,
    pub identity: CanonicalDefinitionIdentity,
    pub body: DefinitionOperationalBody,
    pub operational: OperationalSummary,
    pub projection_completeness: OperationalProjectionCompleteness,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OperationalEquationEntry {
    pub equation_set: OperationalSccEquationSetId,
    pub entry_member: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OperationalProjectionCompleteness {
    ExactAcyclic,
    RecursiveEquationBacked {
        required_entries: Box<[OperationalEquationEntry]>,
        required_control_equations: Box<[ResolvedControlEquationId]>,
        contains_conservative_unknown: bool,
    },
    ConservativeUnknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct OperationalProjection {
    summary: OperationalSummary,
    completeness: OperationalProjectionCompleteness,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationalMemberEquation {
    pub member_ordinal: u32,
    pub definition: CanonicalDefinitionIdentity,
    pub root: ResolvedOperationalExprId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationalSccEquationSet {
    pub scc: OperationalSccId,
    pub members: Box<[OperationalMemberEquation]>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct InternalOperationalDependency {
    pub source_scc: OperationalSccId,
    pub source_member: u32,
    pub invocation: InvocationRegionIdentity,
    pub edge_kind: CanonicalCallEdgeKind,
    pub target_member: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ExternalOperationalDependency {
    pub source_scc: OperationalSccId,
    pub source_member: u32,
    pub invocation: InvocationRegionIdentity,
    pub edge_kind: CanonicalCallEdgeKind,
    pub target_identity: CanonicalDefinitionIdentity,
    pub target_summary: DefinitionOperationalSummaryId,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ProtocolOperationalDependency {
    pub source_scc: OperationalSccId,
    pub source_member: u32,
    pub invocation: InvocationRegionIdentity,
    pub kind: OpenDependencyKind,
    pub protocol: CanonicalCallableProtocolIdentity,
    pub bound: Option<ProtocolOperationalBoundId>,
    pub(crate) topology_bound: Option<TopologyBoundOperationalBoundId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefinitionMayFailureIndex {
    pub known_cases: Box<[crate::compiler::effect_audit::RecoverableFailureIdentity]>,
    pub contains_unknown: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PendingOperationalBoundCheck {
    pub candidate: CanonicalDefinitionIdentity,
    pub candidate_summary: DefinitionOperationalSummaryId,
    pub protocol: CanonicalCallableProtocolIdentity,
    pub bound: ProtocolOperationalBoundId,
    pub required_equation_entries: Box<[OperationalEquationEntry]>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct TraversalOperationalObligationContext {
    occurrence: OperationalOccurrenceKey,
    callback_component_path: Box<[u16]>,
    candidate_arm: Option<u32>,
    candidate_definition: Option<DefId>,
    control_kind: ResolvedControlKind,
    control_equation: ResolvedControlEquationId,
    callback_binding: ResolvedTraversalCallbackBindingId,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum PendingOperationalBoundObligation {
    KnownCandidateConformance {
        candidate_definition: DefId,
        candidate: CanonicalDefinitionIdentity,
        candidate_summary: DefinitionOperationalSummaryId,
        explicit_bound: TopologyBoundOperationalBoundId,
        required_equation_entries: Box<[OperationalEquationEntry]>,
        required_control_equations: Box<[ResolvedControlEquationId]>,
        originating_invocation: InvocationRegionIdentity,
        traversal: Option<TraversalOperationalObligationContext>,
    },
    OpenProtocolProvenance {
        protocol: TopologyBoundProtocolRef,
        explicit_bound: TopologyBoundOperationalBoundId,
        claim_origin: Box<[u8]>,
        originating_invocation: InvocationRegionIdentity,
        traversal: Option<TraversalOperationalObligationContext>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecursiveOperationalResolutionLimits {
    pub maximum_resolved_expressions: usize,
    pub maximum_equation_members: usize,
    pub maximum_recursive_references: usize,
    pub maximum_external_dependencies: usize,
    pub maximum_protocol_dependencies: usize,
}

impl Default for RecursiveOperationalResolutionLimits {
    fn default() -> Self {
        Self {
            maximum_resolved_expressions: MAX_RESOLVED_EXPRESSIONS,
            maximum_equation_members: 65_536,
            maximum_recursive_references: 262_144,
            maximum_external_dependencies: 262_144,
            maximum_protocol_dependencies: 262_144,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecursiveOperationalResolutionResource {
    ResolvedExpressions,
    EquationMembers,
    RecursiveReferences,
    ExternalDependencies,
    ProtocolDependencies,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PreparedEa3cResolutionLimits {
    pub recursive: RecursiveOperationalResolutionLimits,
    pub maximum_pending_obligations: usize,
    pub maximum_validation_work: usize,
    pub maximum_aggregate_work: usize,
}

impl Default for PreparedEa3cResolutionLimits {
    fn default() -> Self {
        Self {
            recursive: RecursiveOperationalResolutionLimits::default(),
            maximum_pending_obligations: 262_144,
            maximum_validation_work: 1_048_576,
            maximum_aggregate_work: 2_097_152,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreparedEa3cResolutionResource {
    PendingObligations,
    ValidationWork,
    AggregateWork,
}

#[derive(Clone, Debug)]
pub struct RecursivelyResolvedOperationalProgram {
    arena: PrimaryMap<ResolvedOperationalExprId, ResolvedOperationalExprNode>,
    summaries: PrimaryMap<DefinitionOperationalSummaryId, DefinitionOperationalSummary>,
    by_definition: SecondaryMap<DefId, Option<DefinitionOperationalSummaryId>>,
    bounds: ProtocolOperationalBounds,
    scc_authority: Option<CanonicalSccOperationalAuthority>,
    equation_sets: PrimaryMap<OperationalSccEquationSetId, OperationalSccEquationSet>,
    equation_set_by_scc: SecondaryMap<OperationalSccId, Option<OperationalSccEquationSetId>>,
    internal_dependencies: Box<[InternalOperationalDependency]>,
    external_dependencies: Box<[ExternalOperationalDependency]>,
    protocol_dependencies: Box<[ProtocolOperationalDependency]>,
    definition_may_failure_indexes: SecondaryMap<DefId, Option<DefinitionMayFailureIndex>>,
    pending_operational_bound_checks: Box<[PendingOperationalBoundCheck]>,
    pending_operational_bound_obligations: Box<[PendingOperationalBoundObligation]>,
    control_dependencies: Box<[CurrentControlManifest]>,
}

pub type CallResolvedOperationalProgram = RecursivelyResolvedOperationalProgram;

#[derive(Clone, Debug)]
pub struct LegacyEa3cFixtureProgram {
    resolved: RecursivelyResolvedOperationalProgram,
}

#[derive(Debug)]
pub(crate) struct Ea3cReadyOperationalProgram {
    prepared: Ea3pControlFreePrepared,
    resolved: RecursivelyResolvedOperationalProgram,
}

#[derive(Debug)]
pub(crate) struct Ea3dReadyOperationalProgram {
    authority: Ea3dResolvedAuthority,
    readiness: Ea3dReadinessWitness,
}

#[derive(Debug)]
enum Ea3dResolvedAuthority {
    PassThrough(Ea3cReadyOperationalProgram),
    ControlBearing(ControlResolvedOperationalProgram),
}

#[derive(Debug)]
struct ControlResolvedOperationalProgram {
    resolved: RecursivelyResolvedOperationalProgram,
    control: ControlResolutionTransaction,
}

#[derive(Debug)]
struct Ea3dReadinessWitness {
    definition_summaries: usize,
    control_equations: usize,
    pending_obligations: usize,
    pass_through: bool,
}

impl Ea3dReadyOperationalProgram {
    pub(crate) fn resolved(&self) -> &RecursivelyResolvedOperationalProgram {
        match &self.authority {
            Ea3dResolvedAuthority::PassThrough(ready) => &ready.resolved,
            Ea3dResolvedAuthority::ControlBearing(ready) => &ready.resolved,
        }
    }

    pub(crate) fn is_pass_through(&self) -> bool {
        self.readiness.pass_through
    }

    pub(crate) fn control_equation_count(&self) -> usize {
        self.readiness.control_equations
    }

    pub(crate) fn definition_summary_count(&self) -> usize {
        self.readiness.definition_summaries
    }

    pub(crate) fn pending_obligation_count(&self) -> usize {
        self.readiness.pending_obligations
    }

    pub(crate) fn control_dependency_count(&self) -> usize {
        self.resolved().control_dependencies.len()
    }

    #[cfg(test)]
    pub(crate) fn control_resource_usage(
        &self,
        resource: ControlResolutionResource,
    ) -> Option<usize> {
        match &self.authority {
            Ea3dResolvedAuthority::PassThrough(_) => None,
            Ea3dResolvedAuthority::ControlBearing(value) => {
                Some(value.control.resource_usage(resource))
            }
        }
    }
}

impl RecursivelyResolvedOperationalProgram {
    pub fn expression(
        &self,
        id: ResolvedOperationalExprId,
    ) -> Option<&ResolvedOperationalExprNode> {
        self.arena.get(id)
    }

    pub fn summary(
        &self,
        id: DefinitionOperationalSummaryId,
    ) -> Option<&DefinitionOperationalSummary> {
        self.summaries.get(id)
    }

    pub fn summary_for_definition(
        &self,
        definition: DefId,
    ) -> Option<(
        DefinitionOperationalSummaryId,
        &DefinitionOperationalSummary,
    )> {
        let id = self
            .by_definition
            .get(definition)
            .and_then(|entry| *entry)?;
        Some((id, &self.summaries[id]))
    }

    pub fn protocol_bound(
        &self,
        id: ProtocolOperationalBoundId,
    ) -> Option<&ProtocolOperationalBound> {
        self.bounds.record(id)
    }

    pub fn expression_count(&self) -> usize {
        self.arena.len()
    }

    pub fn equation_set(
        &self,
        id: OperationalSccEquationSetId,
    ) -> Option<&OperationalSccEquationSet> {
        self.equation_sets.get(id)
    }

    pub fn equation_set_for_scc(
        &self,
        scc: OperationalSccId,
    ) -> Option<(OperationalSccEquationSetId, &OperationalSccEquationSet)> {
        let id = self.equation_set_by_scc.get(scc).and_then(|entry| *entry)?;
        Some((id, &self.equation_sets[id]))
    }

    pub fn scc_authority(&self) -> Option<&CanonicalSccOperationalAuthority> {
        self.scc_authority.as_ref()
    }

    pub fn external_dependencies(&self) -> &[ExternalOperationalDependency] {
        &self.external_dependencies
    }

    pub fn internal_dependencies(&self) -> &[InternalOperationalDependency] {
        &self.internal_dependencies
    }

    pub fn protocol_dependencies(&self) -> &[ProtocolOperationalDependency] {
        &self.protocol_dependencies
    }

    pub fn definition_may_failure_index(
        &self,
        definition: DefId,
    ) -> Option<&DefinitionMayFailureIndex> {
        self.definition_may_failure_indexes
            .get(definition)
            .and_then(Option::as_ref)
    }

    pub fn pending_operational_bound_checks(&self) -> &[PendingOperationalBoundCheck] {
        &self.pending_operational_bound_checks
    }

    pub(crate) fn pending_operational_bound_obligations(
        &self,
    ) -> &[PendingOperationalBoundObligation] {
        &self.pending_operational_bound_obligations
    }

    pub fn summary_root(
        &self,
        summary: DefinitionOperationalSummaryId,
    ) -> Option<ResolvedOperationalExprId> {
        match &self.summaries.get(summary)?.body {
            DefinitionOperationalBody::Acyclic { root } => Some(*root),
            DefinitionOperationalBody::RecursiveEntry {
                equation_set,
                entry_member,
                ..
            } => self
                .equation_sets
                .get(*equation_set)?
                .members
                .get(*entry_member as usize)
                .map(|member| member.root),
        }
    }
}

impl LegacyEa3cFixtureProgram {
    pub fn resolved(&self) -> &RecursivelyResolvedOperationalProgram {
        &self.resolved
    }

    pub fn scc_authority(&self) -> &CanonicalSccOperationalAuthority {
        self.resolved
            .scc_authority
            .as_ref()
            .expect("EA-3C-ready construction validates SCC authority")
    }
}

impl Ea3cReadyOperationalProgram {
    pub(crate) fn resolved(&self) -> &RecursivelyResolvedOperationalProgram {
        &self.resolved
    }

    pub(crate) fn prepared_source(&self) -> &CallableMaterializedMonoCatProgram {
        self.prepared.source()
    }

    pub(crate) fn scc_authority(&self) -> &CanonicalSccOperationalAuthority {
        self.prepared.scc()
    }

    pub(crate) fn definition_summary_count(&self) -> usize {
        self.resolved.summaries.len()
    }

    pub(crate) fn equation_set_count(&self) -> usize {
        self.resolved.equation_sets.len()
    }

    pub(crate) fn pending_obligation_counts(&self) -> (usize, usize) {
        self.resolved
            .pending_operational_bound_obligations
            .iter()
            .fold(
                (0usize, 0usize),
                |(known, open), obligation| match obligation {
                    PendingOperationalBoundObligation::KnownCandidateConformance { .. } => {
                        (known + 1, open)
                    }
                    PendingOperationalBoundObligation::OpenProtocolProvenance { .. } => {
                        (known, open + 1)
                    }
                },
            )
    }

    pub(crate) fn bounds_finalization_count(&self) -> u8 {
        self.prepared.bounds().finalization_count()
    }
}

#[cfg(test)]
pub(crate) fn prepared_ea3c_invocation_count_for_test() -> usize {
    PREPARED_EA3C_INVOCATIONS.with(std::cell::Cell::get)
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CallableResolutionError {
    #[error(transparent)]
    Structural(#[from] StructuralOperationalError),
    #[error("definition {0:?} has no EA-2 structural summary")]
    MissingDefinitionOperationalSummary(DefId),
    #[error("definition {0:?} has no frozen W1-CM SCC authority")]
    MissingSccAuthority(DefId),
    #[error("call authority at {occurrence:?} disagrees with frozen W1-CM")]
    MissingCallableInvocationAuthority {
        occurrence: OperationalOccurrenceKey,
    },
    #[error("call target {target:?} from {caller:?} is unresolved")]
    UnresolvedExternalCallee { caller: DefId, target: DefId },
    #[error("closed indirect candidate set at {occurrence:?} is empty or noncanonical")]
    InvalidClosedCandidateSet {
        occurrence: OperationalOccurrenceKey,
    },
    #[error("candidate {candidate:?} violates operational bound for {protocol:?}")]
    CandidateOperationalBoundViolation {
        candidate: DefId,
        protocol: CallableEntrySignatureId,
    },
    #[error("candidate {candidate:?} does not implement callable protocol {protocol:?}")]
    CandidateProtocolMismatch {
        candidate: DefId,
        protocol: CallableEntrySignatureId,
    },
    #[error("protocol operational bound is duplicated for {0:?}")]
    DuplicateProtocolOperationalBound(CallableEntrySignatureId),
    #[error("protocol operational bound references unknown protocol {0:?}")]
    UnknownProtocolOperationalBound(CallableEntrySignatureId),
    #[error("resolved invocation references missing protocol operational bound {0:?}")]
    MissingProtocolOperationalBoundRecord(ProtocolOperationalBoundId),
    #[error("call references unknown callable protocol {0:?}")]
    UnknownCallableProtocol(CallableEntrySignatureId),
    #[error("frozen SCC authority is inconsistent for edge {caller:?} -> {target:?}")]
    SccAuthorityMismatch { caller: DefId, target: DefId },
    #[error("recursive SCC {scc:?} is deferred to EA-3B/EA-3C")]
    RecursiveResolutionDeferred { scc: CallableRecursionSccId },
    #[error("traversal resolution at {occurrence:?} is deferred to EA-3D")]
    TraversalResolutionDeferred {
        occurrence: OperationalOccurrenceKey,
    },
    #[error("Iterate resolution at {occurrence:?} is deferred to EA-3D")]
    IterateResolutionDeferred {
        occurrence: OperationalOccurrenceKey,
    },
    #[error("combined EA-3C/EA-3D control resolution failed: {0}")]
    CombinedControlResolution(String),
    #[error("resolved operational arena exceeded the configured budget of {budget}")]
    OperationalResolutionBudgetExceeded { budget: usize },
    #[error("resolved summary projection references missing expression {0:?}")]
    MissingResolvedExpression(ResolvedOperationalExprId),
    #[error(transparent)]
    CanonicalScc(#[from] OperationalSccAuthorityError),
    #[error("definition {0:?} has no canonical EA-3B SCC authority")]
    MissingCanonicalSccAuthority(DefId),
    #[error("canonical EA-3B SCC record {0:?} is missing")]
    MissingCanonicalSccRecord(OperationalSccId),
    #[error(
        "SCC resolution order references an unresolved external target {target:?} from {caller:?}"
    )]
    SccResolutionOrderViolation { caller: DefId, target: DefId },
    #[error("active SCC has no reserved member for definition {0:?}")]
    MissingSccMemberReservation(DefId),
    #[error("active SCC reserves definition {0:?} more than once")]
    DuplicateSccMemberReservation(DefId),
    #[error("canonical SCC member identity disagrees with definition {0:?}")]
    SccMemberDefinitionMismatch(DefId),
    #[error("external operational dependency identity disagrees with target {0:?}")]
    ExternalDependencyIdentityMismatch(DefId),
    #[error("resolved external dependency manifest disagrees with SCC {0:?}")]
    ExternalDependencyManifestMismatch(OperationalSccId),
    #[error("resolved internal dependency manifest disagrees with SCC {0:?}")]
    InternalDependencyManifestMismatch(OperationalSccId),
    #[error("resolved protocol dependency manifest disagrees with SCC {0:?}")]
    ProtocolDependencyManifestMismatch(OperationalSccId),
    #[error("internal target {0:?} is not in the active SCC")]
    InternalTargetNotInActiveScc(DefId),
    #[error("external target {0:?} unexpectedly belongs to the active SCC")]
    ExternalTargetUnexpectedlyInActiveScc(DefId),
    #[error("recursive invocation scope disagrees with frozen occurrence authority")]
    InvocationScopeMismatch,
    #[error("recursive expression references SCC {actual:?} while projecting SCC {expected:?}")]
    ForeignRecursiveSccReference {
        expected: OperationalSccId,
        actual: OperationalSccId,
    },
    #[error("recursive SCC equation set is incomplete")]
    RecursiveEquationSetIncomplete,
    #[error("recursive entry member is missing")]
    RecursiveMemberEntryMissing,
    #[error("definition {0:?} has no conservative may-failure index")]
    MissingDefinitionMayFailureIndex(DefId),
    #[error("protocol dependency has no canonical identity")]
    MissingProtocolOperationalDependency,
    #[error("protocol dependency bound identity is inconsistent")]
    ProtocolBoundIdentityMismatch,
    #[error("recursive resolution exceeded {resource:?} budget {budget}")]
    RecursiveOperationalResolutionBudgetExceeded {
        resource: RecursiveOperationalResolutionResource,
        budget: usize,
    },
    #[error("a partial SCC equation set attempted to publish")]
    PartialSccPublicationAttempted,
    #[error("EA-3C readiness validation failed")]
    Ea3cReadinessIncomplete,
    #[error("prepared control-free authority contradicts retained EA-2, W1-CM, or EA-3B authority")]
    PreparedControlFreedomViolation,
    #[error("a prepared operational-bound obligation is incomplete or relationally mismatched")]
    PendingOperationalBoundObligationMismatch,
    #[error("a prepared operational-bound obligation is duplicated")]
    DuplicatePendingOperationalBoundObligation,
    #[error("EA-3C prepared-resolution failure injected after resolved authority construction")]
    InjectedPreparedResolutionFailure,
    #[error("prepared EA-3C exceeded {resource:?} budget {budget}")]
    PreparedResolutionBudgetExceeded {
        resource: PreparedEa3cResolutionResource,
        budget: usize,
    },
}

pub struct CallableResolution;

pub struct RecursiveCallableResolution;

impl CallableResolution {
    pub fn resolve(
        program: &CallableMaterializedMonoCatProgram,
        bounds: &ProtocolOperationalBounds,
    ) -> Result<CallResolvedOperationalProgram, CallableResolutionError> {
        let structural = StructuralEffectAudit::build(program)?;
        resolve_program(
            program.module(),
            program.callable_topology(),
            &structural,
            bounds,
            MAX_RESOLVED_EXPRESSIONS,
        )
    }
}

impl RecursiveCallableResolution {
    pub fn resolve(
        program: &CallableMaterializedMonoCatProgram,
        bounds: &ProtocolOperationalBounds,
    ) -> Result<LegacyEa3cFixtureProgram, CallableResolutionError> {
        Self::resolve_with_limits(
            program,
            bounds,
            RecursiveOperationalResolutionLimits::default(),
        )
    }

    pub fn resolve_with_limits(
        program: &CallableMaterializedMonoCatProgram,
        bounds: &ProtocolOperationalBounds,
        limits: RecursiveOperationalResolutionLimits,
    ) -> Result<LegacyEa3cFixtureProgram, CallableResolutionError> {
        let structural = StructuralEffectAudit::build(program)?;
        let authority = CanonicalSccOperationalAuthority::build(program)?;
        let resolved = resolve_recursive_program(
            program.module(),
            program.callable_topology(),
            &structural,
            bounds,
            authority,
            limits,
        )?;
        validate_ea3c_ready(program.module(), program.callable_topology(), resolved)
    }
}

/// Sole production EA-3C publication route. It consumes the sealed control-free
/// preparation object and never rebuilds EA-2, EA-3B, topology, or bounds.
pub(crate) fn resolve_ea3c_from_prepared(
    prepared: Ea3pControlFreePrepared,
) -> Result<Ea3cReadyOperationalProgram, CallableResolutionError> {
    resolve_ea3c_from_prepared_internal(prepared, PreparedEa3cResolutionLimits::default(), false)
}

/// Sole EA-3D publication boundary. Route A is validated and wrapped without
/// invoking EA-3C again; Route B uses the same recursive resolver core with one
/// live, owning control transaction and publishes only after both authorities
/// pass independent reconstruction.
pub(crate) fn resolve_ea3d_outcome(
    outcome: Ea3ResolutionOutcome,
) -> Result<Ea3dReadyOperationalProgram, CallableResolutionError> {
    resolve_ea3d_outcome_internal(outcome, None, None)
}

fn resolve_ea3d_outcome_internal(
    outcome: Ea3ResolutionOutcome,
    limits: Option<Ea3dControlResolutionLimits>,
    injected: Option<Ea3dAInjectedFailureStage>,
) -> Result<Ea3dReadyOperationalProgram, CallableResolutionError> {
    match outcome {
        Ea3ResolutionOutcome::Complete(ready) => {
            validate_prepared_ea3c_ready(
                &ready.prepared,
                &ready.resolved,
                PreparedEa3cResolutionLimits::default().maximum_validation_work,
            )?;
            if injected == Some(Ea3dAInjectedFailureStage::PassThroughValidation) {
                return Err(CallableResolutionError::CombinedControlResolution(
                    "injected EA-3D-C failure after PassThroughValidation".into(),
                ));
            }
            let witness = Ea3dReadinessWitness {
                definition_summaries: ready.resolved.summaries.len(),
                control_equations: 0,
                pending_obligations: ready.resolved.pending_operational_bound_obligations.len(),
                pass_through: true,
            };
            Ok(Ea3dReadyOperationalProgram {
                authority: Ea3dResolvedAuthority::PassThrough(ready),
                readiness: witness,
            })
        }
        Ea3ResolutionOutcome::RequiresControlResolution(prepared) => {
            resolve_control_bearing_ea3d(prepared, limits, injected)
        }
    }
}

#[cfg(test)]
fn resolve_ea3d_outcome_for_test(
    outcome: Ea3ResolutionOutcome,
    limits: Ea3dControlResolutionLimits,
    injected: Option<Ea3dAInjectedFailureStage>,
) -> Result<Ea3dReadyOperationalProgram, CallableResolutionError> {
    resolve_ea3d_outcome_internal(outcome, Some(limits), injected)
}

fn resolve_control_bearing_ea3d(
    prepared: Ea3dPreparedOperationalProgram,
    limits: Option<Ea3dControlResolutionLimits>,
    injected: Option<Ea3dAInjectedFailureStage>,
) -> Result<Ea3dReadyOperationalProgram, CallableResolutionError> {
    let control = match limits {
        Some(limits) => {
            ControlResolutionTransaction::begin_combined_configured(prepared, limits, injected)
        }
        None => ControlResolutionTransaction::begin_combined(prepared),
    }
    .map_err(|error| CallableResolutionError::CombinedControlResolution(error.to_string()))?;

    // The live transaction retains the exact owned prepared artifact. These
    // immutable clones are resolution views only; they are compared against
    // that retained authority before publication and are not stored twice.
    let source = control.source().clone();
    let structural = control.structural().clone();
    let scc = control.scc().clone();
    let bounds = control.bounds().clone();
    bounds
        .validate_source(&source)
        .map_err(|_| CallableResolutionError::ProtocolBoundIdentityMismatch)?;
    scc.validate_source(&source)?;
    scc.validate_against(&source)?;

    let (resolved, control) = resolve_recursive_program_with_optional_control(
        source.module(),
        source.callable_topology(),
        &structural,
        ResolverBounds::Prepared(&bounds),
        ProtocolOperationalBounds::new(),
        scc,
        RecursiveOperationalResolutionLimits::default(),
        Some(Box::new(control)),
    )?;
    let mut control = *control.ok_or(CallableResolutionError::Ea3cReadinessIncomplete)?;
    control
        .fail_if_injected(Ea3dAInjectedFailureStage::CombinedCallableEquation)
        .map_err(|error| CallableResolutionError::CombinedControlResolution(error.to_string()))?;
    validate_combined_ea3d_ready(&source, &resolved, &mut control)?;
    let witness = Ea3dReadinessWitness {
        definition_summaries: resolved.summaries.len(),
        control_equations: control.control_count(),
        pending_obligations: resolved.pending_operational_bound_obligations.len(),
        pass_through: false,
    };
    control
        .fail_if_injected(Ea3dAInjectedFailureStage::FinalReadySealing)
        .map_err(|error| CallableResolutionError::CombinedControlResolution(error.to_string()))?;
    Ok(Ea3dReadyOperationalProgram {
        authority: Ea3dResolvedAuthority::ControlBearing(ControlResolvedOperationalProgram {
            resolved,
            control,
        }),
        readiness: witness,
    })
}

fn validate_combined_ea3d_ready(
    source: &CallableMaterializedMonoCatProgram,
    resolved: &RecursivelyResolvedOperationalProgram,
    control: &mut ControlResolutionTransaction,
) -> Result<(), CallableResolutionError> {
    control
        .charge_combined(
            ControlResolutionResource::PendingObligations,
            resolved.pending_operational_bound_obligations.len(),
        )
        .map_err(|error| CallableResolutionError::CombinedControlResolution(error.to_string()))?;
    control
        .fail_if_injected(Ea3dAInjectedFailureStage::ObligationConstruction)
        .map_err(|error| CallableResolutionError::CombinedControlResolution(error.to_string()))?;
    control
        .validate_combined_complete()
        .map_err(|error| CallableResolutionError::CombinedControlResolution(error.to_string()))?;
    control
        .fail_if_injected(Ea3dAInjectedFailureStage::ControlCompletion)
        .map_err(|error| CallableResolutionError::CombinedControlResolution(error.to_string()))?;
    if control.source().callable_topology().canonical_bytes()
        != source.callable_topology().canonical_bytes()
        || control.source().callable_topology().fingerprint()
            != source.callable_topology().fingerprint()
        || control.control_count() == 0
    {
        return Err(CallableResolutionError::Ea3cReadinessIncomplete);
    }
    let mut control_ids = BTreeSet::new();
    for (_, node) in resolved.arena.iter() {
        control
            .charge_combined(ControlResolutionResource::ReadinessReconstructionWork, 1)
            .map_err(|error| {
                CallableResolutionError::CombinedControlResolution(error.to_string())
            })?;
        if let ResolvedOperationalExprNode::Control {
            occurrence: _,
            equation,
        } = node
        {
            if !control_ids.insert(*equation) {
                return Err(CallableResolutionError::Ea3cReadinessIncomplete);
            }
            control.current_projection(*equation).map_err(|error| {
                CallableResolutionError::CombinedControlResolution(error.to_string())
            })?;
        }
    }
    if control_ids.len() != control.control_count() {
        return Err(CallableResolutionError::Ea3cReadinessIncomplete);
    }
    if resolved.control_dependencies.len() != control.control_count()
        || resolved
            .control_dependencies
            .windows(2)
            .any(|pair| pair[0].equation() >= pair[1].equation())
    {
        return Err(CallableResolutionError::Ea3cReadinessIncomplete);
    }
    for stored in resolved.control_dependencies.iter() {
        control
            .charge_combined(ControlResolutionResource::ReadinessReconstructionWork, 1)
            .map_err(|error| {
                CallableResolutionError::CombinedControlResolution(error.to_string())
            })?;
        if !control_ids.contains(&stored.equation())
            || control.current_control_manifest(stored.equation()).as_ref() != Ok(stored)
        {
            return Err(CallableResolutionError::Ea3cReadinessIncomplete);
        }
    }
    let authority = resolved
        .scc_authority
        .as_ref()
        .ok_or(CallableResolutionError::Ea3cReadinessIncomplete)?;
    for definition in source.module().definitions.keys() {
        control
            .charge_combined(ControlResolutionResource::ReadinessReconstructionWork, 1)
            .map_err(|error| {
                CallableResolutionError::CombinedControlResolution(error.to_string())
            })?;
        let (_, summary) = resolved
            .summary_for_definition(definition)
            .ok_or(CallableResolutionError::Ea3cReadinessIncomplete)?;
        if summary.definition != definition
            || resolved.definition_may_failure_index(definition).is_none()
            || authority.for_definition(definition).is_none()
            || resolved
                .summary_root(
                    resolved.by_definition[definition]
                        .ok_or(CallableResolutionError::Ea3cReadinessIncomplete)?,
                )
                .is_none()
        {
            return Err(CallableResolutionError::Ea3cReadinessIncomplete);
        }
        if let OperationalProjectionCompleteness::RecursiveEquationBacked {
            required_entries,
            required_control_equations,
            ..
        } = &summary.projection_completeness
        {
            if required_entries.windows(2).any(|pair| pair[0] >= pair[1])
                || required_control_equations
                    .windows(2)
                    .any(|pair| pair[0] >= pair[1])
                || required_control_equations
                    .iter()
                    .any(|equation| !control_ids.contains(equation))
            {
                return Err(CallableResolutionError::Ea3cReadinessIncomplete);
            }
        }
    }
    control
        .fail_if_injected(Ea3dAInjectedFailureStage::SummaryProjection)
        .map_err(|error| CallableResolutionError::CombinedControlResolution(error.to_string()))?;
    control
        .fail_if_injected(Ea3dAInjectedFailureStage::MayFailureIndexing)
        .map_err(|error| CallableResolutionError::CombinedControlResolution(error.to_string()))?;
    if resolved
        .pending_operational_bound_obligations
        .windows(2)
        .any(|pair| pending_obligation_cmp(&pair[0], &pair[1]).is_ge())
    {
        return Err(CallableResolutionError::Ea3cReadinessIncomplete);
    }
    validate_combined_pending_obligations(source, resolved, control)?;
    control
        .fail_if_injected(Ea3dAInjectedFailureStage::PendingObligationValidation)
        .map_err(|error| CallableResolutionError::CombinedControlResolution(error.to_string()))?;
    control
        .fail_if_injected(Ea3dAInjectedFailureStage::ReadinessReconstruction)
        .map_err(|error| CallableResolutionError::CombinedControlResolution(error.to_string()))?;
    Ok(())
}

fn validate_combined_pending_obligations(
    source: &CallableMaterializedMonoCatProgram,
    resolved: &RecursivelyResolvedOperationalProgram,
    control: &mut ControlResolutionTransaction,
) -> Result<(), CallableResolutionError> {
    let topology = source.callable_topology();
    let mut seen = Vec::new();
    for pending in resolved.pending_operational_bound_obligations.iter() {
        control
            .charge_combined(ControlResolutionResource::ObligationValidationWork, 1)
            .map_err(|error| {
                CallableResolutionError::CombinedControlResolution(error.to_string())
            })?;
        if seen.contains(pending) {
            return Err(CallableResolutionError::DuplicatePendingOperationalBoundObligation);
        }
        seen.push(pending.clone());
        match pending {
            PendingOperationalBoundObligation::KnownCandidateConformance {
                candidate_definition,
                candidate,
                candidate_summary,
                explicit_bound,
                required_equation_entries,
                required_control_equations,
                originating_invocation,
                traversal,
            } => {
                let summary = resolved
                    .summary(*candidate_summary)
                    .ok_or(CallableResolutionError::PendingOperationalBoundObligationMismatch)?;
                let bound = control
                    .bounds()
                    .record(*explicit_bound)
                    .ok_or(CallableResolutionError::PendingOperationalBoundObligationMismatch)?;
                if summary.definition != *candidate_definition
                    || summary.identity != *candidate
                    || topology.canonical_definition_identity(*candidate_definition)
                        != Some(candidate)
                {
                    return Err(CallableResolutionError::PendingOperationalBoundObligationMismatch);
                }
                if required_equation_entries
                    .windows(2)
                    .any(|pair| pair[0] >= pair[1])
                    || required_control_equations
                        .windows(2)
                        .any(|pair| pair[0] >= pair[1])
                {
                    return Err(CallableResolutionError::PendingOperationalBoundObligationMismatch);
                }
                for entry in required_equation_entries.iter() {
                    if resolved
                        .equation_set(entry.equation_set)
                        .and_then(|set| set.members.get(entry.entry_member as usize))
                        .is_none()
                    {
                        return Err(
                            CallableResolutionError::PendingOperationalBoundObligationMismatch,
                        );
                    }
                }
                for equation in required_control_equations.iter().copied() {
                    control.current_projection(equation).map_err(|_| {
                        CallableResolutionError::PendingOperationalBoundObligationMismatch
                    })?;
                }
                if let Some(context) = traversal {
                    if context.candidate_definition != Some(*candidate_definition)
                        || context.candidate_arm != originating_invocation.dispatch_arm
                        || context.occurrence.owner_definition
                            != originating_invocation.caller_definition
                        || context.occurrence.structural_path
                            != originating_invocation.call_occurrence_path
                        || !required_control_equations.contains(&context.control_equation)
                    {
                        return Err(
                            CallableResolutionError::PendingOperationalBoundObligationMismatch,
                        );
                    }
                    let manifest = control
                        .current_traversal_manifest(context.control_equation)
                        .map_err(|_| {
                            CallableResolutionError::PendingOperationalBoundObligationMismatch
                        })?;
                    if !traversal_context_matches_manifest(context, &manifest)
                        || manifest.context.protocol != *bound.protocol()
                        || !traversal_candidate_matches(
                            topology,
                            &manifest,
                            *candidate_definition,
                            context.candidate_arm,
                        )
                    {
                        return Err(
                            CallableResolutionError::PendingOperationalBoundObligationMismatch,
                        );
                    }
                } else if !required_control_equations.is_empty()
                    || !resolved_candidate_occurrence_matches(
                        resolved,
                        originating_invocation,
                        candidate,
                    )
                    || !w1_candidate_occurrence_matches(
                        topology,
                        originating_invocation,
                        candidate,
                        bound.protocol().local(),
                    )
                {
                    return Err(CallableResolutionError::PendingOperationalBoundObligationMismatch);
                }
            }
            PendingOperationalBoundObligation::OpenProtocolProvenance {
                protocol,
                explicit_bound,
                claim_origin,
                originating_invocation,
                traversal,
            } => {
                let bound = control
                    .bounds()
                    .record(*explicit_bound)
                    .ok_or(CallableResolutionError::PendingOperationalBoundObligationMismatch)?;
                if bound.protocol() != protocol
                    || bound.origin().canonical_bytes() != claim_origin.as_ref()
                {
                    return Err(CallableResolutionError::PendingOperationalBoundObligationMismatch);
                }
                if let Some(context) = traversal {
                    let manifest = control
                        .current_traversal_manifest(context.control_equation)
                        .map_err(|_| {
                            CallableResolutionError::PendingOperationalBoundObligationMismatch
                        })?;
                    if context.candidate_definition.is_some()
                        || context.candidate_arm.is_some()
                        || context.occurrence.owner_definition
                            != originating_invocation.caller_definition
                        || context.occurrence.structural_path
                            != originating_invocation.call_occurrence_path
                        || !traversal_context_matches_manifest(context, &manifest)
                        || manifest.context.protocol != *protocol
                        || !matches!(
                            manifest.disposition,
                            CurrentTraversalDisposition::OpenExplicit {
                                bound: manifest_bound,
                                ref claim_origin,
                            } if manifest_bound == *explicit_bound
                                && claim_origin.as_ref() == bound.origin().canonical_bytes()
                        )
                    {
                        return Err(
                            CallableResolutionError::PendingOperationalBoundObligationMismatch,
                        );
                    }
                } else if !resolved_open_occurrence_matches(
                    resolved,
                    originating_invocation,
                    *explicit_bound,
                ) || !w1_open_occurrence_matches(
                    topology,
                    originating_invocation,
                    protocol.local(),
                ) {
                    return Err(CallableResolutionError::PendingOperationalBoundObligationMismatch);
                }
            }
        }
    }
    Ok(())
}

fn traversal_context_matches_manifest(
    context: &TraversalOperationalObligationContext,
    manifest: &CurrentTraversalManifest,
) -> bool {
    context.occurrence == manifest.context.occurrence
        && context.callback_component_path == manifest.context.callback_component_path
        && context.control_kind == manifest.context.kind
        && context.control_equation == manifest.context.equation
        && context.callback_binding == manifest.context.binding
}

fn traversal_candidate_matches(
    topology: &CallableTopology,
    manifest: &CurrentTraversalManifest,
    candidate: DefId,
    arm: Option<u32>,
) -> bool {
    let Some(arm) = arm else {
        return false;
    };
    let CurrentTraversalDisposition::Closed(arms) = &manifest.disposition else {
        return false;
    };
    if arms
        .get(arm as usize)
        .is_none_or(|entry| entry.ordinal != arm || entry.candidate_definition != candidate)
    {
        return false;
    }
    topology.traversal_invocations().iter().any(|site| {
        site.owner_definition == manifest.context.occurrence.owner_definition
            && site.structural_occurrence.as_ref()
                == manifest.context.occurrence.structural_path.as_ref()
            && site.callback_component_path.as_ref()
                == manifest.context.callback_component_path.as_ref()
            && matches!(
                &site.candidates,
                CallableCandidateKnowledge::Closed { candidates }
                    if candidates.get(arm as usize).is_some_and(|entry| {
                        entry.ordinal == arm && entry.definition == candidate
                    })
            )
    })
}

fn resolve_ea3c_from_prepared_internal(
    prepared: Ea3pControlFreePrepared,
    limits: PreparedEa3cResolutionLimits,
    fail_after_resolution: bool,
) -> Result<Ea3cReadyOperationalProgram, CallableResolutionError> {
    prepared
        .validate_control_freedom()
        .map_err(|_| CallableResolutionError::PreparedControlFreedomViolation)?;
    prepared
        .bounds()
        .validate_source(prepared.source())
        .map_err(|_| CallableResolutionError::ProtocolBoundIdentityMismatch)?;
    prepared.scc().validate_source(prepared.source())?;
    prepared.scc().validate_against(prepared.source())?;

    #[cfg(test)]
    PREPARED_EA3C_INVOCATIONS.with(|count| count.set(count.get() + 1));

    let resolved = resolve_recursive_program_with_bounds(
        prepared.source().module(),
        prepared.source().callable_topology(),
        prepared.structural(),
        ResolverBounds::Prepared(prepared.bounds()),
        ProtocolOperationalBounds::new(),
        prepared.scc().clone(),
        limits.recursive,
    )?;
    let pending_count = resolved.pending_operational_bound_obligations.len();
    if pending_count > limits.maximum_pending_obligations {
        return Err(CallableResolutionError::PreparedResolutionBudgetExceeded {
            resource: PreparedEa3cResolutionResource::PendingObligations,
            budget: limits.maximum_pending_obligations,
        });
    }
    let aggregate_work = resolved
        .arena
        .len()
        .checked_add(resolved.summaries.len())
        .and_then(|work| work.checked_add(resolved.equation_sets.len()))
        .and_then(|work| work.checked_add(pending_count))
        .ok_or(CallableResolutionError::PreparedResolutionBudgetExceeded {
            resource: PreparedEa3cResolutionResource::AggregateWork,
            budget: limits.maximum_aggregate_work,
        })?;
    if aggregate_work > limits.maximum_aggregate_work {
        return Err(CallableResolutionError::PreparedResolutionBudgetExceeded {
            resource: PreparedEa3cResolutionResource::AggregateWork,
            budget: limits.maximum_aggregate_work,
        });
    }
    if fail_after_resolution {
        return Err(CallableResolutionError::InjectedPreparedResolutionFailure);
    }
    validate_prepared_ea3c_ready(&prepared, &resolved, limits.maximum_validation_work)?;
    Ok(Ea3cReadyOperationalProgram { prepared, resolved })
}

#[cfg(test)]
pub(crate) fn resolve_ea3c_from_prepared_with_late_failure_for_test(
    prepared: Ea3pControlFreePrepared,
) -> Result<Ea3cReadyOperationalProgram, CallableResolutionError> {
    resolve_ea3c_from_prepared_internal(prepared, PreparedEa3cResolutionLimits::default(), true)
}

#[cfg(test)]
pub(crate) fn resolve_ea3c_from_prepared_with_limits_for_test(
    prepared: Ea3pControlFreePrepared,
    limits: PreparedEa3cResolutionLimits,
) -> Result<Ea3cReadyOperationalProgram, CallableResolutionError> {
    resolve_ea3c_from_prepared_internal(prepared, limits, false)
}

#[cfg(test)]
thread_local! {
    static PREPARED_EA3C_INVOCATIONS: std::cell::Cell<usize> = const {
        std::cell::Cell::new(0)
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DefinitionResolutionState {
    Resolving,
    Resolved(DefinitionOperationalSummaryId),
}

struct Resolver<'a> {
    module: &'a MonoCatModule,
    topology: &'a CallableTopology,
    structural: &'a StructuralOperationalProgram,
    bounds: ResolverBounds<'a>,
    arena: PrimaryMap<ResolvedOperationalExprId, ResolvedOperationalExprNode>,
    projected: SecondaryMap<ResolvedOperationalExprId, Option<OperationalProjection>>,
    summaries: PrimaryMap<DefinitionOperationalSummaryId, DefinitionOperationalSummary>,
    by_definition: SecondaryMap<DefId, Option<DefinitionOperationalSummaryId>>,
    states: SecondaryMap<DefId, Option<DefinitionResolutionState>>,
    budget: usize,
    scc_authority: Option<&'a CanonicalSccOperationalAuthority>,
    active_scc: Option<ActiveScc>,
    equation_sets: PrimaryMap<OperationalSccEquationSetId, OperationalSccEquationSet>,
    equation_set_by_scc: SecondaryMap<OperationalSccId, Option<OperationalSccEquationSetId>>,
    internal_dependencies: Vec<InternalOperationalDependency>,
    external_dependencies: Vec<ExternalOperationalDependency>,
    protocol_dependencies: Vec<ProtocolOperationalDependency>,
    definition_may_failure_indexes: SecondaryMap<DefId, Option<DefinitionMayFailureIndex>>,
    pending_operational_bound_checks: Vec<PendingOperationalBoundCheck>,
    pending_operational_bound_obligations: Vec<PendingOperationalBoundObligation>,
    control_dependencies: Vec<CurrentControlManifest>,
    recursive_limits: RecursiveOperationalResolutionLimits,
    recursive_reference_count: usize,
    equation_member_count: usize,
    deferred_candidate_contracts: Vec<DeferredCandidateContract>,
    control: Option<Box<ControlResolutionTransaction>>,
}

#[derive(Clone, Copy)]
enum ResolverBounds<'a> {
    Legacy(&'a ProtocolOperationalBounds),
    Prepared(&'a SealedTopologyBoundOperationalContracts),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ResolverBoundId {
    Legacy(ProtocolOperationalBoundId),
    Prepared(TopologyBoundOperationalBoundId),
}

#[derive(Clone)]
struct ResolverBoundRecord {
    id: ResolverBoundId,
    protocol: CallableEntrySignatureId,
    canonical_protocol: CanonicalCallableProtocolIdentity,
    maximum: OperationalSummary,
    origin: Option<Box<[u8]>>,
    prepared_protocol: Option<TopologyBoundProtocolRef>,
}

#[derive(Clone)]
struct DeferredCandidateContract {
    candidate: DefId,
    protocol: CallableEntrySignatureId,
    originating_invocation: InvocationRegionIdentity,
    traversal: Option<TraversalOperationalObligationContext>,
}

#[derive(Clone, Debug)]
struct ActiveScc {
    scc: OperationalSccId,
    members: BTreeMap<DefId, u32>,
}

struct LiveControlCallbackProvider<'resolver, 'program> {
    resolver: std::cell::RefCell<&'resolver mut Resolver<'program>>,
    owner: DefId,
    occurrence: OperationalOccurrenceKey,
    traversal_kind: CanonicalTraversalKind,
}

impl SealedCallbackBehaviorProvider for LiveControlCallbackProvider<'_, '_> {
    fn behavior_for(
        &self,
        context: &CurrentTraversalCallbackContext,
        arm: &ResolvedTraversalCandidateArm,
    ) -> Result<CallbackBehavior, super::effect_preparation::effect_control::ControlResolutionError>
    {
        if context.occurrence != self.occurrence
            || context.kind
                != match self.traversal_kind {
                    CanonicalTraversalKind::OptionMap => ResolvedControlKind::OptionMap,
                    CanonicalTraversalKind::VectorMap => ResolvedControlKind::VectorMap,
                }
            || context.protocol.local()
                != self
                    .resolver
                    .borrow()
                    .module
                    .callable_signatures
                    .by_definition
                    .get(arm.candidate_definition)
                    .and_then(|entry| *entry)
                    .ok_or(super::effect_preparation::effect_control::ControlResolutionError::CallbackBehaviorUnavailable)?
        {
            return Err(
                super::effect_preparation::effect_control::ControlResolutionError::CallbackBehaviorUnavailable,
            );
        }
        let mut resolver = self.resolver.borrow_mut();
        let expression = resolver
            .resolve_exact_invocation(
                self.owner,
                arm.candidate_definition,
                &self.occurrence,
                CanonicalCallEdgeKind::ClosedTraversalCandidate {
                    kind: self.traversal_kind,
                },
                Some(arm.ordinal),
            )
            .map_err(|_| {
                super::effect_preparation::effect_control::ControlResolutionError::CurrentCallbackInvocationUnavailable
            })?;
        let projection = resolver.project(expression).map_err(|_| {
            super::effect_preparation::effect_control::ControlResolutionError::CurrentCallbackProjectionUnavailable
        })?;
        if resolver
            .topology
            .canonical_definition_identity(arm.candidate_definition)
            != Some(&arm.canonical_definition)
        {
            return Err(
                super::effect_preparation::effect_control::ControlResolutionError::CurrentCallbackIdentityMismatch,
            );
        }
        match (&arm.target, resolver.arena.get(expression)) {
            (
                ResolvedTraversalSymbolicTarget::RecursiveMember {
                    target_scc,
                    target_member,
                    ..
                },
                Some(ResolvedOperationalExprNode::RecursiveMemberInvocation {
                    scc,
                    target_member: actual_member,
                    ..
                }),
            ) => {
                if target_scc != scc || target_member != actual_member {
                    return Err(
                        super::effect_preparation::effect_control::ControlResolutionError::CurrentCallbackMemberMismatch {
                            expected_scc: *target_scc,
                            expected_member: *target_member,
                            actual_scc: *scc,
                            actual_member: *actual_member,
                        },
                    );
                }
            }
            (
                ResolvedTraversalSymbolicTarget::ExternalDefinition { target, .. },
                Some(ResolvedOperationalExprNode::Invocation {
                    target: ResolvedInvocationTarget::Definition(summary),
                    ..
                }),
            ) if resolver
                .summaries
                .get(*summary)
                .is_some_and(|record| &record.identity == target) => {}
            _ => return Err(
                super::effect_preparation::effect_control::ControlResolutionError::CurrentCallbackTargetShapeMismatch,
            ),
        }
        if let Some(bound) = resolver
            .bounds
            .get(resolver.topology, context.protocol.local())
            .map_err(|_| {
                super::effect_preparation::effect_control::ControlResolutionError::CurrentCallbackBoundLookupUnavailable
            })?
        {
            let originating_invocation =
                invocation_region(self.owner, &self.occurrence, Some(arm.ordinal));
            let traversal = TraversalOperationalObligationContext {
                occurrence: context.occurrence.clone(),
                callback_component_path: context.callback_component_path.clone(),
                candidate_arm: Some(arm.ordinal),
                candidate_definition: Some(arm.candidate_definition),
                control_kind: context.kind,
                control_equation: context.equation,
                callback_binding: context.binding,
            };
            if let Some(summary_id) = resolver
                .by_definition
                .get(arm.candidate_definition)
                .and_then(|entry| *entry)
            {
                resolver.validate_or_defer_candidate_bound(
                    arm.candidate_definition,
                    summary_id,
                    context.protocol.local(),
                    bound,
                    originating_invocation,
                    Some(traversal),
                )
                .map_err(|_| {
                    super::effect_preparation::effect_control::ControlResolutionError::CurrentCallbackBoundValidationFailed
                })?;
            } else if resolver.active_scc.as_ref().is_some_and(|active| {
                active.members.contains_key(&arm.candidate_definition)
            }) {
                resolver.deferred_candidate_contracts.push(DeferredCandidateContract {
                    candidate: arm.candidate_definition,
                    protocol: context.protocol.local(),
                    originating_invocation,
                    traversal: Some(traversal),
                });
            } else {
                return Err(
                    super::effect_preparation::effect_control::ControlResolutionError::CallbackBehaviorUnavailable,
                );
            }
        }
        Ok(CallbackBehavior {
            summary: projection.summary,
            completeness: operational_completeness_to_control(projection.completeness),
        })
    }
}

fn operational_completeness_to_control(
    completeness: OperationalProjectionCompleteness,
) -> DefinitionOperationalSummaryCompleteness {
    match completeness {
        OperationalProjectionCompleteness::ExactAcyclic => {
            DefinitionOperationalSummaryCompleteness::Complete
        }
        OperationalProjectionCompleteness::ConservativeUnknown => {
            DefinitionOperationalSummaryCompleteness::ConservativeUnknown
        }
        OperationalProjectionCompleteness::RecursiveEquationBacked {
            required_entries,
            required_control_equations,
            contains_conservative_unknown,
        } => {
            let mut requirements = required_entries
                .iter()
                .copied()
                .map(super::effect_preparation::effect_control::OperationalEquationRequirement::CurrentCallableMember)
                .collect::<Vec<_>>();
            requirements.extend(required_control_equations.iter().copied().map(
                super::effect_preparation::effect_control::OperationalEquationRequirement::CurrentControl,
            ));
            requirements.sort();
            requirements.dedup();
            DefinitionOperationalSummaryCompleteness::EquationDependent {
                required_equations: requirements.into_boxed_slice(),
                contains_conservative_unknown,
            }
        }
    }
}

fn current_control_projection_to_operational(
    projection: CurrentControlProjection,
) -> OperationalProjection {
    let mut required_entries = BTreeSet::new();
    let mut required_control_equations = BTreeSet::new();
    for requirement in projection.requirements.iter() {
        match requirement {
            CurrentOperationalEquationRequirement::Callable(entry) => {
                required_entries.insert(*entry);
            }
            CurrentOperationalEquationRequirement::Control(equation) => {
                required_control_equations.insert(*equation);
            }
        }
    }
    let completeness = if required_entries.is_empty() && required_control_equations.is_empty() {
        if projection.contains_conservative_unknown {
            OperationalProjectionCompleteness::ConservativeUnknown
        } else {
            OperationalProjectionCompleteness::ExactAcyclic
        }
    } else {
        OperationalProjectionCompleteness::RecursiveEquationBacked {
            required_entries: required_entries.into_iter().collect(),
            required_control_equations: required_control_equations.into_iter().collect(),
            contains_conservative_unknown: projection.contains_conservative_unknown,
        }
    };
    OperationalProjection {
        summary: projection.summary,
        completeness,
    }
}

impl ResolverBounds<'_> {
    fn get(
        self,
        topology: &CallableTopology,
        protocol: CallableEntrySignatureId,
    ) -> Result<Option<ResolverBoundRecord>, CallableResolutionError> {
        let canonical_protocol = topology
            .canonical_protocol_identity(protocol)
            .ok_or(CallableResolutionError::UnknownCallableProtocol(protocol))?
            .clone();
        match self {
            ResolverBounds::Legacy(bounds) => {
                let Some((id, record)) = bounds.get(protocol) else {
                    return Ok(None);
                };
                if record.protocol != protocol {
                    return Err(CallableResolutionError::ProtocolBoundIdentityMismatch);
                }
                Ok(Some(ResolverBoundRecord {
                    id: ResolverBoundId::Legacy(id),
                    protocol,
                    canonical_protocol,
                    maximum: record.maximum.clone(),
                    origin: None,
                    prepared_protocol: None,
                }))
            }
            ResolverBounds::Prepared(bounds) => {
                let ordinal = topology
                    .canonical_protocol_identities()
                    .enumerate()
                    .find_map(|(ordinal, (local, _))| (local == protocol).then_some(ordinal))
                    .ok_or(CallableResolutionError::UnknownCallableProtocol(protocol))?;
                let ordinal = u32::try_from(ordinal)
                    .map_err(|_| CallableResolutionError::UnknownCallableProtocol(protocol))?;
                match bounds
                    .lookup_with_canonical(protocol, &canonical_protocol, ordinal)
                    .map_err(|_| CallableResolutionError::ProtocolBoundIdentityMismatch)?
                {
                    ResolvedOpenProtocolAuthority::ExplicitBound(id) => {
                        let record = bounds
                            .record(id)
                            .ok_or(CallableResolutionError::ProtocolBoundIdentityMismatch)?;
                        Ok(Some(ResolverBoundRecord {
                            id: ResolverBoundId::Prepared(id),
                            protocol,
                            canonical_protocol,
                            maximum: record.contract().summary().clone(),
                            origin: Some(record.origin().canonical_bytes().into()),
                            prepared_protocol: Some(record.protocol().clone()),
                        }))
                    }
                    ResolvedOpenProtocolAuthority::MaximalUnknown {
                        protocol: authority,
                    } => {
                        if authority.local() != protocol
                            || authority.canonical() != &canonical_protocol
                        {
                            return Err(CallableResolutionError::ProtocolBoundIdentityMismatch);
                        }
                        Ok(None)
                    }
                }
            }
        }
    }

    fn record(
        self,
        topology: &CallableTopology,
        id: ResolverBoundId,
    ) -> Result<ResolverBoundRecord, CallableResolutionError> {
        match (self, id) {
            (ResolverBounds::Legacy(bounds), ResolverBoundId::Legacy(id)) => {
                let record = bounds
                    .record(id)
                    .ok_or(CallableResolutionError::MissingProtocolOperationalBoundRecord(id))?;
                let canonical_protocol = topology
                    .canonical_protocol_identity(record.protocol)
                    .ok_or(CallableResolutionError::UnknownCallableProtocol(
                        record.protocol,
                    ))?
                    .clone();
                Ok(ResolverBoundRecord {
                    id: ResolverBoundId::Legacy(id),
                    protocol: record.protocol,
                    canonical_protocol,
                    maximum: record.maximum.clone(),
                    origin: None,
                    prepared_protocol: None,
                })
            }
            (ResolverBounds::Prepared(bounds), ResolverBoundId::Prepared(id)) => {
                let record = bounds
                    .record(id)
                    .ok_or(CallableResolutionError::ProtocolBoundIdentityMismatch)?;
                Ok(ResolverBoundRecord {
                    id: ResolverBoundId::Prepared(id),
                    protocol: record.protocol().local(),
                    canonical_protocol: record.protocol().canonical().clone(),
                    maximum: record.contract().summary().clone(),
                    origin: Some(record.origin().canonical_bytes().into()),
                    prepared_protocol: Some(record.protocol().clone()),
                })
            }
            _ => Err(CallableResolutionError::ProtocolBoundIdentityMismatch),
        }
    }
}

fn pending_obligation_cmp(
    left: &PendingOperationalBoundObligation,
    right: &PendingOperationalBoundObligation,
) -> std::cmp::Ordering {
    left.cmp(right)
}

fn resolve_program(
    module: &MonoCatModule,
    topology: &CallableTopology,
    structural: &StructuralOperationalProgram,
    bounds: &ProtocolOperationalBounds,
    budget: usize,
) -> Result<CallResolvedOperationalProgram, CallableResolutionError> {
    for (_, bound) in bounds.records.iter() {
        if module.callable_signatures.semantic(bound.protocol).is_err() {
            return Err(CallableResolutionError::UnknownProtocolOperationalBound(
                bound.protocol,
            ));
        }
    }
    let mut resolver = Resolver {
        module,
        topology,
        structural,
        bounds: ResolverBounds::Legacy(bounds),
        arena: PrimaryMap::new(),
        projected: SecondaryMap::new(),
        summaries: PrimaryMap::new(),
        by_definition: SecondaryMap::new(),
        states: SecondaryMap::new(),
        budget,
        scc_authority: None,
        active_scc: None,
        equation_sets: PrimaryMap::new(),
        equation_set_by_scc: SecondaryMap::new(),
        internal_dependencies: Vec::new(),
        external_dependencies: Vec::new(),
        protocol_dependencies: Vec::new(),
        definition_may_failure_indexes: SecondaryMap::new(),
        pending_operational_bound_checks: Vec::new(),
        pending_operational_bound_obligations: Vec::new(),
        control_dependencies: Vec::new(),
        recursive_limits: RecursiveOperationalResolutionLimits {
            maximum_resolved_expressions: budget,
            ..RecursiveOperationalResolutionLimits::default()
        },
        recursive_reference_count: 0,
        equation_member_count: 0,
        deferred_candidate_contracts: Vec::new(),
        control: None,
    };
    for definition in module.definitions.keys() {
        resolver.resolve_definition(definition)?;
    }
    Ok(RecursivelyResolvedOperationalProgram {
        arena: resolver.arena,
        summaries: resolver.summaries,
        by_definition: resolver.by_definition,
        bounds: bounds.clone(),
        scc_authority: None,
        equation_sets: resolver.equation_sets,
        equation_set_by_scc: resolver.equation_set_by_scc,
        internal_dependencies: Box::new([]),
        external_dependencies: Box::new([]),
        protocol_dependencies: Box::new([]),
        definition_may_failure_indexes: resolver.definition_may_failure_indexes,
        pending_operational_bound_checks: resolver
            .pending_operational_bound_checks
            .into_boxed_slice(),
        pending_operational_bound_obligations: resolver
            .pending_operational_bound_obligations
            .into_boxed_slice(),
        control_dependencies: Box::new([]),
    })
}

fn resolve_recursive_program(
    module: &MonoCatModule,
    topology: &CallableTopology,
    structural: &StructuralOperationalProgram,
    bounds: &ProtocolOperationalBounds,
    authority: CanonicalSccOperationalAuthority,
    limits: RecursiveOperationalResolutionLimits,
) -> Result<RecursivelyResolvedOperationalProgram, CallableResolutionError> {
    for (_, bound) in bounds.records.iter() {
        if module.callable_signatures.semantic(bound.protocol).is_err() {
            return Err(CallableResolutionError::UnknownProtocolOperationalBound(
                bound.protocol,
            ));
        }
    }
    resolve_recursive_program_with_bounds(
        module,
        topology,
        structural,
        ResolverBounds::Legacy(bounds),
        bounds.clone(),
        authority,
        limits,
    )
}

fn resolve_recursive_program_with_bounds(
    module: &MonoCatModule,
    topology: &CallableTopology,
    structural: &StructuralOperationalProgram,
    bounds: ResolverBounds<'_>,
    legacy_bounds: ProtocolOperationalBounds,
    authority: CanonicalSccOperationalAuthority,
    limits: RecursiveOperationalResolutionLimits,
) -> Result<RecursivelyResolvedOperationalProgram, CallableResolutionError> {
    let (resolved, control) = resolve_recursive_program_with_optional_control(
        module,
        topology,
        structural,
        bounds,
        legacy_bounds,
        authority,
        limits,
        None,
    )?;
    if control.is_some() {
        return Err(CallableResolutionError::Ea3cReadinessIncomplete);
    }
    Ok(resolved)
}

#[allow(clippy::too_many_arguments)]
fn resolve_recursive_program_with_optional_control(
    module: &MonoCatModule,
    topology: &CallableTopology,
    structural: &StructuralOperationalProgram,
    bounds: ResolverBounds<'_>,
    legacy_bounds: ProtocolOperationalBounds,
    authority: CanonicalSccOperationalAuthority,
    limits: RecursiveOperationalResolutionLimits,
    control: Option<Box<ControlResolutionTransaction>>,
) -> Result<
    (
        RecursivelyResolvedOperationalProgram,
        Option<Box<ControlResolutionTransaction>>,
    ),
    CallableResolutionError,
> {
    let (
        arena,
        summaries,
        by_definition,
        equation_sets,
        equation_set_by_scc,
        mut internal_dependencies,
        mut external_dependencies,
        mut protocol_dependencies,
        definition_may_failure_indexes,
        mut pending_operational_bound_checks,
        mut pending_operational_bound_obligations,
        mut control_dependencies,
        control,
    ) = {
        let mut resolver = Resolver {
            module,
            topology,
            structural,
            bounds,
            arena: PrimaryMap::new(),
            projected: SecondaryMap::new(),
            summaries: PrimaryMap::new(),
            by_definition: SecondaryMap::new(),
            states: SecondaryMap::new(),
            budget: limits.maximum_resolved_expressions,
            scc_authority: Some(&authority),
            active_scc: None,
            equation_sets: PrimaryMap::new(),
            equation_set_by_scc: SecondaryMap::new(),
            internal_dependencies: Vec::new(),
            external_dependencies: Vec::new(),
            protocol_dependencies: Vec::new(),
            definition_may_failure_indexes: SecondaryMap::new(),
            pending_operational_bound_checks: Vec::new(),
            pending_operational_bound_obligations: Vec::new(),
            control_dependencies: Vec::new(),
            recursive_limits: limits,
            recursive_reference_count: 0,
            equation_member_count: 0,
            deferred_candidate_contracts: Vec::new(),
            control,
        };
        for scc in authority.sink_first_resolution_order() {
            resolver.resolve_canonical_scc(*scc)?;
        }
        for definition in module.definitions.keys() {
            if resolver
                .by_definition
                .get(definition)
                .and_then(|entry| *entry)
                .is_none()
            {
                return Err(CallableResolutionError::RecursiveEquationSetIncomplete);
            }
            if resolver
                .definition_may_failure_indexes
                .get(definition)
                .and_then(Option::as_ref)
                .is_none()
            {
                return Err(CallableResolutionError::MissingDefinitionMayFailureIndex(
                    definition,
                ));
            }
        }
        if let Some(control) = resolver.control.as_mut() {
            control.validate_combined_complete().map_err(|error| {
                CallableResolutionError::CombinedControlResolution(error.to_string())
            })?;
        }
        (
            resolver.arena,
            resolver.summaries,
            resolver.by_definition,
            resolver.equation_sets,
            resolver.equation_set_by_scc,
            resolver.internal_dependencies,
            resolver.external_dependencies,
            resolver.protocol_dependencies,
            resolver.definition_may_failure_indexes,
            resolver.pending_operational_bound_checks,
            resolver.pending_operational_bound_obligations,
            resolver.control_dependencies,
            resolver.control,
        )
    };
    internal_dependencies.sort();
    external_dependencies.sort();
    protocol_dependencies.sort();
    pending_operational_bound_checks.sort();
    pending_operational_bound_obligations.sort_by(pending_obligation_cmp);
    control_dependencies.sort_by_key(CurrentControlManifest::equation);
    Ok((
        RecursivelyResolvedOperationalProgram {
            arena,
            summaries,
            by_definition,
            bounds: legacy_bounds,
            scc_authority: Some(authority),
            equation_sets,
            equation_set_by_scc,
            internal_dependencies: internal_dependencies.into_boxed_slice(),
            external_dependencies: external_dependencies.into_boxed_slice(),
            protocol_dependencies: protocol_dependencies.into_boxed_slice(),
            definition_may_failure_indexes,
            pending_operational_bound_checks: pending_operational_bound_checks.into_boxed_slice(),
            pending_operational_bound_obligations: pending_operational_bound_obligations
                .into_boxed_slice(),
            control_dependencies: control_dependencies.into_boxed_slice(),
        },
        control,
    ))
}

fn validate_ea3c_ready(
    module: &MonoCatModule,
    topology: &CallableTopology,
    resolved: RecursivelyResolvedOperationalProgram,
) -> Result<LegacyEa3cFixtureProgram, CallableResolutionError> {
    let authority = resolved
        .scc_authority
        .as_ref()
        .ok_or(CallableResolutionError::Ea3cReadinessIncomplete)?;
    for definition in module.definitions.keys() {
        let (summary_id, summary) = resolved
            .summary_for_definition(definition)
            .ok_or(CallableResolutionError::Ea3cReadinessIncomplete)?;
        if summary.definition != definition
            || resolved.definition_may_failure_index(definition).is_none()
            || authority.for_definition(definition).is_none()
        {
            return Err(CallableResolutionError::Ea3cReadinessIncomplete);
        }
        if let DefinitionOperationalBody::RecursiveEntry {
            scc,
            equation_set,
            entry_member,
        } = summary.body
        {
            if authority.for_definition(definition) != Some(scc)
                || resolved
                    .equation_set_by_scc
                    .get(scc)
                    .and_then(|entry| *entry)
                    != Some(equation_set)
                || resolved
                    .equation_sets
                    .get(equation_set)
                    .and_then(|set| set.members.get(entry_member as usize))
                    .is_none_or(|member| member.definition != summary.identity)
            {
                return Err(CallableResolutionError::Ea3cReadinessIncomplete);
            }
        }
        if resolved.summaries.get(summary_id).is_none() {
            return Err(CallableResolutionError::Ea3cReadinessIncomplete);
        }
    }
    for pending in resolved.pending_operational_bound_checks.iter() {
        let summary = resolved
            .summaries
            .get(pending.candidate_summary)
            .ok_or(CallableResolutionError::Ea3cReadinessIncomplete)?;
        let bound_record = resolved
            .bounds
            .record(pending.bound)
            .ok_or(CallableResolutionError::Ea3cReadinessIncomplete)?;
        if summary.identity != pending.candidate
            || pending.required_equation_entries.is_empty()
            || is_maximal_unknown_summary(&bound_record.maximum)
            || topology.canonical_protocol_identity(bound_record.protocol)
                != Some(&pending.protocol)
        {
            return Err(CallableResolutionError::Ea3cReadinessIncomplete);
        }
        for entry in pending.required_equation_entries.iter() {
            if resolved
                .equation_sets
                .get(entry.equation_set)
                .and_then(|set| set.members.get(entry.entry_member as usize))
                .is_none()
            {
                return Err(CallableResolutionError::Ea3cReadinessIncomplete);
            }
        }
    }
    Ok(LegacyEa3cFixtureProgram { resolved })
}

fn validate_prepared_ea3c_ready(
    prepared: &Ea3pControlFreePrepared,
    resolved: &RecursivelyResolvedOperationalProgram,
    maximum_validation_work: usize,
) -> Result<(), CallableResolutionError> {
    prepared
        .validate_control_freedom()
        .map_err(|_| CallableResolutionError::PreparedControlFreedomViolation)?;
    let module = prepared.source().module();
    let topology = prepared.source().callable_topology();
    let authority = prepared.scc();
    let pending_relational_work = resolved
        .arena
        .len()
        .checked_add(topology.call_sites().len())
        .and_then(|per_obligation| {
            per_obligation.checked_mul(resolved.pending_operational_bound_obligations.len())
        })
        .ok_or(CallableResolutionError::PreparedResolutionBudgetExceeded {
            resource: PreparedEa3cResolutionResource::ValidationWork,
            budget: maximum_validation_work,
        })?;
    let equation_entry_work = resolved
        .pending_operational_bound_obligations
        .iter()
        .try_fold(0usize, |work, obligation| {
            let entries = match obligation {
                PendingOperationalBoundObligation::KnownCandidateConformance {
                    required_equation_entries,
                    required_control_equations,
                    ..
                } => required_equation_entries
                    .len()
                    .checked_add(required_control_equations.len()),
                PendingOperationalBoundObligation::OpenProtocolProvenance { .. } => Some(0),
            };
            work.checked_add(entries?)
        })
        .ok_or(CallableResolutionError::PreparedResolutionBudgetExceeded {
            resource: PreparedEa3cResolutionResource::ValidationWork,
            budget: maximum_validation_work,
        })?;
    let validation_work = module
        .definitions
        .len()
        .checked_add(pending_relational_work)
        .and_then(|work| work.checked_add(equation_entry_work))
        .ok_or(CallableResolutionError::PreparedResolutionBudgetExceeded {
            resource: PreparedEa3cResolutionResource::ValidationWork,
            budget: maximum_validation_work,
        })?;
    if validation_work > maximum_validation_work {
        return Err(CallableResolutionError::PreparedResolutionBudgetExceeded {
            resource: PreparedEa3cResolutionResource::ValidationWork,
            budget: maximum_validation_work,
        });
    }
    for definition in module.definitions.keys() {
        let (summary_id, summary) = resolved
            .summary_for_definition(definition)
            .ok_or(CallableResolutionError::Ea3cReadinessIncomplete)?;
        if summary.definition != definition
            || resolved.summaries.get(summary_id).is_none()
            || resolved.definition_may_failure_index(definition).is_none()
            || authority.for_definition(definition).is_none()
        {
            return Err(CallableResolutionError::Ea3cReadinessIncomplete);
        }
        if let DefinitionOperationalBody::RecursiveEntry {
            scc,
            equation_set,
            entry_member,
        } = summary.body
            && (authority.for_definition(definition) != Some(scc)
                || resolved
                    .equation_sets
                    .get(equation_set)
                    .and_then(|set| set.members.get(entry_member as usize))
                    .is_none_or(|member| member.definition != summary.identity))
        {
            return Err(CallableResolutionError::Ea3cReadinessIncomplete);
        }
    }

    let mut seen = Vec::<PendingOperationalBoundObligation>::new();
    for pending in resolved.pending_operational_bound_obligations.iter() {
        if seen.contains(pending) {
            return Err(CallableResolutionError::DuplicatePendingOperationalBoundObligation);
        }
        seen.push(pending.clone());
        match pending {
            PendingOperationalBoundObligation::KnownCandidateConformance {
                candidate_definition,
                candidate,
                candidate_summary,
                explicit_bound,
                required_equation_entries,
                required_control_equations,
                originating_invocation,
                traversal,
            } => {
                let summary = resolved
                    .summary(*candidate_summary)
                    .ok_or(CallableResolutionError::PendingOperationalBoundObligationMismatch)?;
                let bound = prepared
                    .bounds()
                    .record(*explicit_bound)
                    .ok_or(CallableResolutionError::PendingOperationalBoundObligationMismatch)?;
                if summary.definition != *candidate_definition
                    || &summary.identity != candidate
                    || topology.canonical_definition_identity(summary.definition) != Some(candidate)
                    || bound.protocol().canonical()
                        != topology
                            .canonical_protocol_identity(bound.protocol().local())
                            .ok_or(
                                CallableResolutionError::PendingOperationalBoundObligationMismatch,
                            )?
                    || !resolved_candidate_occurrence_matches(
                        resolved,
                        originating_invocation,
                        candidate,
                    )
                    || !w1_candidate_occurrence_matches(
                        topology,
                        originating_invocation,
                        candidate,
                        bound.protocol().local(),
                    )
                {
                    return Err(CallableResolutionError::PendingOperationalBoundObligationMismatch);
                }
                for entry in required_equation_entries.iter() {
                    if resolved
                        .equation_set(entry.equation_set)
                        .and_then(|set| set.members.get(entry.entry_member as usize))
                        .is_none()
                    {
                        return Err(
                            CallableResolutionError::PendingOperationalBoundObligationMismatch,
                        );
                    }
                }
                if !required_control_equations.is_empty() || traversal.is_some() {
                    return Err(CallableResolutionError::PendingOperationalBoundObligationMismatch);
                }
            }
            PendingOperationalBoundObligation::OpenProtocolProvenance {
                protocol,
                explicit_bound,
                claim_origin,
                originating_invocation,
                traversal,
            } => {
                let bound = prepared
                    .bounds()
                    .record(*explicit_bound)
                    .ok_or(CallableResolutionError::PendingOperationalBoundObligationMismatch)?;
                if traversal.is_some()
                    || bound.protocol() != protocol
                    || bound.origin().canonical_bytes() != claim_origin.as_ref()
                    || !resolved_open_occurrence_matches(
                        resolved,
                        originating_invocation,
                        *explicit_bound,
                    )
                    || !w1_open_occurrence_matches(
                        topology,
                        originating_invocation,
                        protocol.local(),
                    )
                {
                    return Err(CallableResolutionError::PendingOperationalBoundObligationMismatch);
                }
            }
        }
    }
    Ok(())
}

fn resolved_candidate_occurrence_matches(
    resolved: &RecursivelyResolvedOperationalProgram,
    invocation: &InvocationRegionIdentity,
    candidate: &CanonicalDefinitionIdentity,
) -> bool {
    let Some(arm) = invocation.dispatch_arm else {
        return false;
    };
    resolved.arena.values().any(|node| {
        matches!(
            node,
            ResolvedOperationalExprNode::Choice {
                region: ResolvedOperationalRegionIdentity::IndirectDispatch(occurrence),
                arms,
            } if occurrence.owner_definition == invocation.caller_definition
                && occurrence.structural_path == invocation.call_occurrence_path
                && arms.iter().any(|candidate_arm| matches!(
                    &candidate_arm.identity,
                    ResolvedOperationalArmIdentity::IndirectCandidate { ordinal, definition }
                        if *ordinal == arm && definition == candidate
                ))
        )
    })
}

fn resolved_open_occurrence_matches(
    resolved: &RecursivelyResolvedOperationalProgram,
    invocation: &InvocationRegionIdentity,
    bound: TopologyBoundOperationalBoundId,
) -> bool {
    resolved.arena.values().any(|node| {
        matches!(
            node,
            ResolvedOperationalExprNode::Invocation {
                invocation: actual,
                target: ResolvedInvocationTarget::TopologyBound(actual_bound),
            } if actual == invocation && *actual_bound == bound
        )
    })
}

fn w1_candidate_occurrence_matches(
    topology: &CallableTopology,
    invocation: &InvocationRegionIdentity,
    candidate: &CanonicalDefinitionIdentity,
    protocol: CallableEntrySignatureId,
) -> bool {
    let Some(arm) = invocation.dispatch_arm else {
        return false;
    };
    let mut matches = topology.call_sites().values().filter(|site| {
        site.owner_definition == invocation.caller_definition
            && topology
                .structural_occurrences()
                .at(site.owner_definition, site.node)
                .is_some_and(|paths| {
                    paths
                        .iter()
                        .any(|path| path.as_ref() == invocation.call_occurrence_path.as_ref())
                })
    });
    let Some(site) = matches.next() else {
        return false;
    };
    if matches.next().is_some() {
        return false;
    }
    let CallableEdge::Indirect {
        protocol: actual_protocol,
        closed_candidates: Some(candidates),
    } = &site.edge
    else {
        return false;
    };
    if *actual_protocol != protocol {
        return false;
    }
    candidates
        .get(arm as usize)
        .and_then(|definition| topology.canonical_definition_identity(*definition))
        == Some(candidate)
}

fn w1_open_occurrence_matches(
    topology: &CallableTopology,
    invocation: &InvocationRegionIdentity,
    protocol: CallableEntrySignatureId,
) -> bool {
    if invocation.dispatch_arm.is_some() {
        return false;
    }
    let mut matches = topology.call_sites().values().filter(|site| {
        site.owner_definition == invocation.caller_definition
            && topology
                .structural_occurrences()
                .at(site.owner_definition, site.node)
                .is_some_and(|paths| {
                    paths
                        .iter()
                        .any(|path| path.as_ref() == invocation.call_occurrence_path.as_ref())
                })
    });
    let Some(site) = matches.next() else {
        return false;
    };
    if matches.next().is_some() {
        return false;
    }
    matches!(
        &site.edge,
        CallableEdge::Indirect {
            protocol: actual,
            closed_candidates: None,
        } if *actual == protocol
    )
}

impl Resolver<'_> {
    fn resolve_canonical_scc(
        &mut self,
        scc: OperationalSccId,
    ) -> Result<(), CallableResolutionError> {
        if self.active_scc.is_some() {
            return Err(CallableResolutionError::PartialSccPublicationAttempted);
        }
        let authority = self
            .scc_authority
            .ok_or(CallableResolutionError::RecursiveMemberEntryMissing)?;
        let record = authority
            .record(scc)
            .ok_or(CallableResolutionError::RecursiveMemberEntryMissing)?
            .clone();
        let mut members = self
            .module
            .definitions
            .keys()
            .filter_map(|definition| {
                (authority.for_definition(definition) == Some(scc)).then(|| {
                    self.topology
                        .canonical_definition_identity(definition)
                        .cloned()
                        .map(|identity| (definition, identity))
                        .ok_or(CallableResolutionError::MissingCanonicalSccAuthority(
                            definition,
                        ))
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        members.sort_by(|left, right| left.1.cmp(&right.1));
        if members.len() != record.members.len() {
            return Err(CallableResolutionError::RecursiveEquationSetIncomplete);
        }
        let mut member_map = BTreeMap::new();
        for (ordinal, ((definition, identity), canonical)) in
            members.iter().zip(record.members.iter()).enumerate()
        {
            let ordinal = u32::try_from(ordinal).map_err(|_| {
                recursive_budget_error(
                    RecursiveOperationalResolutionResource::EquationMembers,
                    self.recursive_limits.maximum_equation_members,
                )
            })?;
            if canonical.ordinal != ordinal || canonical.definition != *identity {
                return Err(CallableResolutionError::SccMemberDefinitionMismatch(
                    *definition,
                ));
            }
            if member_map.insert(*definition, ordinal).is_some() {
                return Err(CallableResolutionError::DuplicateSccMemberReservation(
                    *definition,
                ));
            }
        }
        if self.equation_member_count + members.len()
            > self.recursive_limits.maximum_equation_members
        {
            return Err(recursive_budget_error(
                RecursiveOperationalResolutionResource::EquationMembers,
                self.recursive_limits.maximum_equation_members,
            ));
        }
        self.equation_member_count += members.len();
        self.active_scc = Some(ActiveScc {
            scc,
            members: member_map,
        });
        let recursive = !record.internal_edges.is_empty();
        // Reserve the callable equation coordinate before resolving any member
        // body. A traversal callback can target another member of this SCC
        // while the bodies are still being built; its current-artifact
        // projection must retain the exact future equation/member coordinate
        // rather than fabricating a summary or waiting for a detached pass.
        let equation_set = if recursive {
            let id = self.equation_sets.push(OperationalSccEquationSet {
                scc,
                members: Box::new([]),
            });
            self.equation_set_by_scc[scc] = Some(id);
            Some(id)
        } else {
            None
        };
        let internal_start = self.internal_dependencies.len();
        let external_start = self.external_dependencies.len();
        let protocol_start = self.protocol_dependencies.len();
        let contract_start = self.deferred_candidate_contracts.len();
        let result = (|| {
            let mut roots = Vec::with_capacity(members.len());
            for (definition, identity) in &members {
                let structural = self.structural.definition(*definition).ok_or(
                    CallableResolutionError::MissingDefinitionOperationalSummary(*definition),
                )?;
                let root = self.resolve_occurrence(*definition, structural)?;
                roots.push((*definition, identity.clone(), root));
            }
            if let Some(equation_set) = equation_set {
                let equations = roots
                    .iter()
                    .enumerate()
                    .map(|(ordinal, (_, identity, root))| OperationalMemberEquation {
                        member_ordinal: ordinal as u32,
                        definition: identity.clone(),
                        root: *root,
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice();
                self.equation_sets[equation_set].members = equations;
            } else {
                if roots.len() != 1 {
                    return Err(CallableResolutionError::RecursiveEquationSetIncomplete);
                }
            }
            for (ordinal, (definition, identity, root)) in roots.iter().enumerate() {
                let projection = self.project(*root)?;
                let body = match equation_set {
                    Some(equation_set) => DefinitionOperationalBody::RecursiveEntry {
                        scc,
                        equation_set,
                        entry_member: ordinal as u32,
                    },
                    None => DefinitionOperationalBody::Acyclic { root: *root },
                };
                let summary = self.summaries.push(DefinitionOperationalSummary {
                    definition: *definition,
                    identity: identity.clone(),
                    body,
                    operational: projection.summary,
                    projection_completeness: projection.completeness,
                });
                self.by_definition[*definition] = Some(summary);
                self.states[*definition] = Some(DefinitionResolutionState::Resolved(summary));
            }
            let deferred_contracts = self.deferred_candidate_contracts[contract_start..].to_vec();
            for deferred in deferred_contracts {
                let candidate = deferred.candidate;
                let protocol = deferred.protocol;
                let summary = self
                    .by_definition
                    .get(candidate)
                    .and_then(|entry| *entry)
                    .ok_or(CallableResolutionError::UnresolvedExternalCallee {
                        caller: candidate,
                        target: candidate,
                    })?;
                let bound = self
                    .bounds
                    .get(self.topology, protocol)?
                    .ok_or(CallableResolutionError::ProtocolBoundIdentityMismatch)?;
                self.validate_or_defer_candidate_bound(
                    candidate,
                    summary,
                    protocol,
                    bound,
                    deferred.originating_invocation,
                    deferred.traversal,
                )?;
            }
            self.validate_scc_dependencies(scc, internal_start, external_start, protocol_start)?;
            self.compute_definition_may_failure_indexes(Some(scc), &roots)?;
            Ok(())
        })();
        self.active_scc = None;
        result
    }

    fn validate_scc_dependencies(
        &self,
        scc: OperationalSccId,
        internal_start: usize,
        external_start: usize,
        protocol_start: usize,
    ) -> Result<(), CallableResolutionError> {
        let record = self
            .scc_authority
            .and_then(|authority| authority.record(scc))
            .ok_or(CallableResolutionError::MissingCanonicalSccRecord(scc))?;
        let mut expected_internal = record
            .internal_edges
            .iter()
            .map(|dependency| {
                (
                    dependency.source_member,
                    dependency.invocation.path.clone(),
                    dependency.dispatch_arm,
                    dependency.edge_kind,
                    dependency.target_member,
                )
            })
            .collect::<Vec<_>>();
        let mut actual_internal = self.internal_dependencies[internal_start..]
            .iter()
            .map(|dependency| {
                (
                    dependency.source_member,
                    dependency.invocation.call_occurrence_path.clone(),
                    dependency.invocation.dispatch_arm,
                    dependency.edge_kind,
                    dependency.target_member,
                )
            })
            .collect::<Vec<_>>();
        expected_internal.sort();
        actual_internal.sort();
        if expected_internal != actual_internal {
            return Err(CallableResolutionError::InternalDependencyManifestMismatch(
                scc,
            ));
        }

        let mut expected_external = record
            .external_dependencies
            .iter()
            .map(|dependency| {
                (
                    dependency.source_member,
                    dependency.invocation.path.clone(),
                    dependency.dispatch_arm,
                    dependency.edge_kind,
                    dependency.target.clone(),
                )
            })
            .collect::<Vec<_>>();
        let mut actual_external = self.external_dependencies[external_start..]
            .iter()
            .map(|dependency| {
                (
                    dependency.source_member,
                    dependency.invocation.call_occurrence_path.clone(),
                    dependency.invocation.dispatch_arm,
                    dependency.edge_kind,
                    dependency.target_identity.clone(),
                )
            })
            .collect::<Vec<_>>();
        expected_external.sort();
        actual_external.sort();
        if expected_external != actual_external {
            return Err(CallableResolutionError::ExternalDependencyManifestMismatch(
                scc,
            ));
        }

        let mut expected_protocol = record
            .open_dependencies
            .iter()
            .map(|dependency| {
                (
                    dependency.source_member,
                    dependency.invocation.path.clone(),
                    dependency.kind,
                    dependency.protocol.clone(),
                )
            })
            .collect::<Vec<_>>();
        let mut actual_protocol = self.protocol_dependencies[protocol_start..]
            .iter()
            .map(|dependency| {
                (
                    dependency.source_member,
                    dependency.invocation.call_occurrence_path.clone(),
                    dependency.kind,
                    dependency.protocol.clone(),
                )
            })
            .collect::<Vec<_>>();
        expected_protocol.sort();
        actual_protocol.sort();
        if expected_protocol != actual_protocol {
            return Err(CallableResolutionError::ProtocolDependencyManifestMismatch(
                scc,
            ));
        }
        for dependency in &self.protocol_dependencies[protocol_start..] {
            if let Some(bound) = dependency.bound {
                let record = self
                    .bounds
                    .record(self.topology, ResolverBoundId::Legacy(bound))?;
                if record.canonical_protocol != dependency.protocol {
                    return Err(CallableResolutionError::ProtocolBoundIdentityMismatch);
                }
            }
            if let Some(bound) = dependency.topology_bound {
                let record = self
                    .bounds
                    .record(self.topology, ResolverBoundId::Prepared(bound))?;
                if record.canonical_protocol != dependency.protocol {
                    return Err(CallableResolutionError::ProtocolBoundIdentityMismatch);
                }
            }
        }
        Ok(())
    }

    fn compute_definition_may_failure_indexes(
        &mut self,
        active_scc: Option<OperationalSccId>,
        roots: &[(
            DefId,
            CanonicalDefinitionIdentity,
            ResolvedOperationalExprId,
        )],
    ) -> Result<(), CallableResolutionError> {
        let mut cases =
            Vec::<BTreeSet<crate::compiler::effect_audit::RecoverableFailureIdentity>>::new();
        let mut unknown = Vec::new();
        let mut edges = Vec::<BTreeSet<u32>>::new();
        for (_, _, root) in roots {
            let mut member_cases = BTreeSet::new();
            let mut member_unknown = false;
            let mut member_edges = BTreeSet::new();
            self.collect_reachable_failures(
                *root,
                active_scc,
                &mut member_cases,
                &mut member_unknown,
                &mut member_edges,
            )?;
            cases.push(member_cases);
            unknown.push(member_unknown);
            edges.push(member_edges);
        }
        loop {
            let previous_cases = cases.clone();
            let previous_unknown = unknown.clone();
            let mut changed = false;
            for member in 0..roots.len() {
                for target in &edges[member] {
                    let target = usize::try_from(*target)
                        .map_err(|_| CallableResolutionError::RecursiveMemberEntryMissing)?;
                    let target_cases = previous_cases
                        .get(target)
                        .ok_or(CallableResolutionError::RecursiveMemberEntryMissing)?;
                    let before = cases[member].len();
                    cases[member].extend(target_cases.iter().copied());
                    changed |= cases[member].len() != before;
                    if *previous_unknown
                        .get(target)
                        .ok_or(CallableResolutionError::RecursiveMemberEntryMissing)?
                        && !unknown[member]
                    {
                        unknown[member] = true;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        for (ordinal, (definition, _, _)) in roots.iter().enumerate() {
            self.definition_may_failure_indexes[*definition] = Some(DefinitionMayFailureIndex {
                known_cases: cases[ordinal]
                    .iter()
                    .copied()
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                contains_unknown: unknown[ordinal],
            });
        }
        Ok(())
    }

    fn collect_reachable_failures(
        &self,
        expression: ResolvedOperationalExprId,
        active_scc: Option<OperationalSccId>,
        cases: &mut BTreeSet<crate::compiler::effect_audit::RecoverableFailureIdentity>,
        unknown: &mut bool,
        recursive_targets: &mut BTreeSet<u32>,
    ) -> Result<(), CallableResolutionError> {
        let node = self.arena.get(expression).ok_or(
            CallableResolutionError::MissingResolvedExpression(expression),
        )?;
        match node {
            ResolvedOperationalExprNode::Local { facts, .. } => {
                collect_failure_expression(
                    &facts.intrinsic.failure.ordered_failures,
                    cases,
                    unknown,
                );
            }
            ResolvedOperationalExprNode::Seq(children) => {
                // EA-3C has no sealed nonreturning endpoint authority. Every
                // sequential child is therefore an operationally possible
                // prefix/suffix and remains in the may-failure index.
                for child in children {
                    self.collect_reachable_failures(
                        *child,
                        active_scc,
                        cases,
                        unknown,
                        recursive_targets,
                    )?;
                }
            }
            ResolvedOperationalExprNode::Choice { arms, .. } => {
                for arm in arms {
                    self.collect_reachable_failures(
                        arm.body,
                        active_scc,
                        cases,
                        unknown,
                        recursive_targets,
                    )?;
                }
            }
            ResolvedOperationalExprNode::Invocation { target, .. } => match target {
                ResolvedInvocationTarget::Definition(summary) => {
                    let summary = self
                        .summaries
                        .get(*summary)
                        .ok_or(CallableResolutionError::RecursiveEquationSetIncomplete)?;
                    let index = self
                        .definition_may_failure_indexes
                        .get(summary.definition)
                        .and_then(Option::as_ref)
                        .ok_or(CallableResolutionError::MissingDefinitionMayFailureIndex(
                            summary.definition,
                        ))?;
                    cases.extend(index.known_cases.iter().copied());
                    *unknown |= index.contains_unknown;
                }
                ResolvedInvocationTarget::ProtocolBound(bound) => {
                    let bound = self
                        .bounds
                        .record(self.topology, ResolverBoundId::Legacy(*bound))?;
                    collect_failure_expression(
                        &bound.maximum.failure.ordered_failures,
                        cases,
                        unknown,
                    );
                }
                ResolvedInvocationTarget::TopologyBound(bound) => {
                    let bound = self
                        .bounds
                        .record(self.topology, ResolverBoundId::Prepared(*bound))?;
                    collect_failure_expression(
                        &bound.maximum.failure.ordered_failures,
                        cases,
                        unknown,
                    );
                }
                ResolvedInvocationTarget::UnknownOpenProtocol(_) => *unknown = true,
            },
            ResolvedOperationalExprNode::RecursiveMemberInvocation {
                scc, target_member, ..
            } => {
                if Some(*scc) != active_scc {
                    return Err(CallableResolutionError::ForeignRecursiveSccReference {
                        expected: active_scc
                            .ok_or(CallableResolutionError::RecursiveMemberEntryMissing)?,
                        actual: *scc,
                    });
                }
                recursive_targets.insert(*target_member);
            }
            ResolvedOperationalExprNode::Control { .. } => {
                let projection = self
                    .projected
                    .get(expression)
                    .and_then(Option::as_ref)
                    .ok_or(CallableResolutionError::Ea3cReadinessIncomplete)?;
                collect_failure_expression(
                    &projection.summary.failure.ordered_failures,
                    cases,
                    unknown,
                );
            }
        }
        Ok(())
    }

    fn resolve_definition(
        &mut self,
        definition: DefId,
    ) -> Result<DefinitionOperationalSummaryId, CallableResolutionError> {
        if let Some(state) = self.states.get(definition).and_then(|entry| *entry) {
            return match state {
                DefinitionResolutionState::Resolved(id) => Ok(id),
                DefinitionResolutionState::Resolving => {
                    let scc = self.require_scc(definition)?;
                    Err(CallableResolutionError::SccAuthorityMismatch {
                        caller: definition,
                        target: self.topology.recursion_sccs()[scc].members[0],
                    })
                }
            };
        }
        let scc = self.require_scc(definition)?;
        if self.topology.recursion_sccs()[scc].recursive {
            return Err(CallableResolutionError::RecursiveResolutionDeferred { scc });
        }
        self.states[definition] = Some(DefinitionResolutionState::Resolving);
        let root = self
            .structural
            .definition(definition)
            .ok_or(CallableResolutionError::MissingDefinitionOperationalSummary(definition))?;
        let resolved_root = self.resolve_occurrence(definition, root)?;
        let projection = self.project(resolved_root)?;
        let identity = self
            .topology
            .canonical_definition_identity(definition)
            .ok_or(CallableResolutionError::MissingCanonicalSccAuthority(
                definition,
            ))?
            .clone();
        let id = self.summaries.push(DefinitionOperationalSummary {
            definition,
            identity: identity.clone(),
            body: DefinitionOperationalBody::Acyclic {
                root: resolved_root,
            },
            operational: projection.summary,
            projection_completeness: projection.completeness,
        });
        self.compute_definition_may_failure_indexes(
            None,
            &[(definition, identity, resolved_root)],
        )?;
        self.by_definition[definition] = Some(id);
        self.states[definition] = Some(DefinitionResolutionState::Resolved(id));
        Ok(id)
    }

    fn require_scc(
        &self,
        definition: DefId,
    ) -> Result<CallableRecursionSccId, CallableResolutionError> {
        self.topology
            .scc_for_definition(definition)
            .ok_or(CallableResolutionError::MissingSccAuthority(definition))
    }

    fn resolve_occurrence(
        &mut self,
        owner: DefId,
        source: &OperationalOccurrenceExpr,
    ) -> Result<ResolvedOperationalExprId, CallableResolutionError> {
        match &source.structure {
            OperationalStructureExpr::Leaf => self.push(ResolvedOperationalExprNode::Local {
                occurrence: source.occurrence.clone(),
                facts: source.local.clone(),
            }),
            OperationalStructureExpr::Seq(children) => {
                let mut resolved = Vec::with_capacity(children.len());
                for child in children {
                    resolved.push(self.resolve_occurrence(owner, child)?);
                }
                self.prepend_local_if_needed(source, resolved)
            }
            OperationalStructureExpr::Choice { region, arms } => {
                let mut resolved = Vec::with_capacity(arms.len());
                for arm in arms {
                    resolved.push(ResolvedOperationalArm {
                        identity: ResolvedOperationalArmIdentity::Structural(arm.identity),
                        body: self.resolve_occurrence(owner, &arm.body)?,
                    });
                }
                let choice = self.push(ResolvedOperationalExprNode::Choice {
                    region: ResolvedOperationalRegionIdentity::Structural(region.clone()),
                    arms: resolved.into_boxed_slice(),
                })?;
                self.prepend_local_if_needed(source, vec![choice])
            }
            OperationalStructureExpr::ConditionThenChoice {
                condition,
                region,
                arms,
            } => {
                let condition = self.resolve_occurrence(owner, condition)?;
                let mut resolved = Vec::with_capacity(arms.len());
                for arm in arms {
                    resolved.push(ResolvedOperationalArm {
                        identity: ResolvedOperationalArmIdentity::Structural(arm.identity),
                        body: self.resolve_occurrence(owner, &arm.body)?,
                    });
                }
                let choice = self.push(ResolvedOperationalExprNode::Choice {
                    region: ResolvedOperationalRegionIdentity::Structural(region.clone()),
                    arms: resolved.into_boxed_slice(),
                })?;
                self.prepend_local_if_needed(source, vec![condition, choice])
            }
            OperationalStructureExpr::EvaluateThenCall { evaluated, call } => {
                let mut resolved = Vec::with_capacity(evaluated.len() + 1);
                for child in evaluated {
                    resolved.push(self.resolve_occurrence(owner, child)?);
                }
                resolved.push(self.resolve_call(owner, call)?);
                self.prepend_local_if_needed(source, resolved)
            }
            OperationalStructureExpr::Traversal(traversal) => {
                self.resolve_traversal_control(owner, source, traversal)
            }
            OperationalStructureExpr::Iterate { step, .. } => {
                self.resolve_iterate_control(owner, source, step)
            }
        }
    }

    // Keep control-specific temporaries out of every recursive structural
    // resolver frame. Route-A programs can be structurally deep even though
    // these helpers are never entered, and their established 512 KiB stack
    // bound must not depend on the size of the EA-3D control transaction.
    fn resolve_traversal_control(
        &mut self,
        owner: DefId,
        source: &OperationalOccurrenceExpr,
        traversal: &crate::compiler::effect_structure::TraversalStructure,
    ) -> Result<ResolvedOperationalExprId, CallableResolutionError> {
        let traversal_kind = match traversal {
            crate::compiler::effect_structure::TraversalStructure::OptionMap { .. } => {
                CanonicalTraversalKind::OptionMap
            }
            crate::compiler::effect_structure::TraversalStructure::VectorMap { .. } => {
                CanonicalTraversalKind::VectorMap
            }
        };
        let Some(mut control) = self.control.take() else {
            return Err(CallableResolutionError::TraversalResolutionDeferred {
                occurrence: source.occurrence.clone(),
            });
        };
        let result = {
            let provider = LiveControlCallbackProvider {
                resolver: std::cell::RefCell::new(self),
                owner,
                occurrence: source.occurrence.clone(),
                traversal_kind,
            };
            control.resolve_traversal_occurrence(&source.occurrence, &provider)
        };
        self.control = Some(control);
        let (equation, projection) = result.map_err(|error| {
            CallableResolutionError::CombinedControlResolution(error.to_string())
        })?;
        let manifest = self
            .control
            .as_ref()
            .ok_or(CallableResolutionError::Ea3cReadinessIncomplete)?
            .current_traversal_manifest(equation)
            .map_err(|error| {
                CallableResolutionError::CombinedControlResolution(error.to_string())
            })?;
        self.integrate_current_traversal_manifest(owner, &manifest)?;
        self.control_dependencies
            .push(CurrentControlManifest::Traversal(manifest));
        self.push_control_projection(source, equation, projection)
    }

    fn resolve_iterate_control(
        &mut self,
        owner: DefId,
        source: &OperationalOccurrenceExpr,
        step: &OperationalOccurrenceExpr,
    ) -> Result<ResolvedOperationalExprId, CallableResolutionError> {
        let step_expression = self.resolve_occurrence(owner, step)?;
        let step_projection = self.project(step_expression)?;
        let step_behavior = CallbackBehavior {
            summary: step_projection.summary,
            completeness: operational_completeness_to_control(step_projection.completeness),
        };
        let Some(mut control) = self.control.take() else {
            return Err(CallableResolutionError::IterateResolutionDeferred {
                occurrence: source.occurrence.clone(),
            });
        };
        let result =
            control.resolve_iterate_occurrence(&source.occurrence, step_expression, step_behavior);
        self.control = Some(control);
        let (equation, projection) = result.map_err(|error| {
            CallableResolutionError::CombinedControlResolution(error.to_string())
        })?;
        let manifest = self
            .control
            .as_ref()
            .ok_or(CallableResolutionError::Ea3cReadinessIncomplete)?
            .current_control_manifest(equation)
            .map_err(|error| {
                CallableResolutionError::CombinedControlResolution(error.to_string())
            })?;
        if !matches!(manifest, CurrentControlManifest::Iterate(_)) {
            return Err(CallableResolutionError::Ea3cReadinessIncomplete);
        }
        self.control_dependencies.push(manifest);
        self.push_control_projection(source, equation, projection)
    }

    fn push_control_projection(
        &mut self,
        source: &OperationalOccurrenceExpr,
        equation: ResolvedControlEquationId,
        projection: CurrentControlProjection,
    ) -> Result<ResolvedOperationalExprId, CallableResolutionError> {
        let expression = self.push(ResolvedOperationalExprNode::Control {
            occurrence: source.occurrence.clone(),
            equation,
        })?;
        self.projected[expression] = Some(current_control_projection_to_operational(projection));
        self.control
            .as_ref()
            .ok_or(CallableResolutionError::Ea3cReadinessIncomplete)?
            .fail_if_injected(Ea3dAInjectedFailureStage::CombinedOperationalExpression)
            .map_err(|error| {
                CallableResolutionError::CombinedControlResolution(error.to_string())
            })?;
        Ok(expression)
    }

    fn integrate_current_traversal_manifest(
        &mut self,
        owner: DefId,
        manifest: &CurrentTraversalManifest,
    ) -> Result<(), CallableResolutionError> {
        match &manifest.disposition {
            CurrentTraversalDisposition::Closed(arms) => {
                if arms
                    .iter()
                    .enumerate()
                    .any(|(ordinal, arm)| arm.ordinal != ordinal as u32)
                {
                    return Err(CallableResolutionError::Ea3cReadinessIncomplete);
                }
            }
            CurrentTraversalDisposition::OpenExplicit {
                bound,
                claim_origin,
            } => {
                let record = self
                    .bounds
                    .record(self.topology, ResolverBoundId::Prepared(*bound))?;
                if record.prepared_protocol.as_ref() != Some(&manifest.context.protocol)
                    || record.origin.as_deref() != Some(claim_origin.as_ref())
                {
                    return Err(CallableResolutionError::ProtocolBoundIdentityMismatch);
                }
                self.record_traversal_protocol_dependency(owner, manifest, Some(record.clone()))?;
                let traversal = TraversalOperationalObligationContext {
                    occurrence: manifest.context.occurrence.clone(),
                    callback_component_path: manifest.context.callback_component_path.clone(),
                    candidate_arm: None,
                    candidate_definition: None,
                    control_kind: manifest.context.kind,
                    control_equation: manifest.context.equation,
                    callback_binding: manifest.context.binding,
                };
                let pending = PendingOperationalBoundObligation::OpenProtocolProvenance {
                    protocol: manifest.context.protocol.clone(),
                    explicit_bound: *bound,
                    claim_origin: claim_origin.clone(),
                    originating_invocation: invocation_region(
                        owner,
                        &manifest.context.occurrence,
                        None,
                    ),
                    traversal: Some(traversal),
                };
                if self
                    .pending_operational_bound_obligations
                    .contains(&pending)
                {
                    return Err(
                        CallableResolutionError::DuplicatePendingOperationalBoundObligation,
                    );
                }
                self.pending_operational_bound_obligations.push(pending);
            }
            CurrentTraversalDisposition::MaximalUnknown => {
                self.record_traversal_protocol_dependency(owner, manifest, None)?;
            }
        }
        Ok(())
    }

    fn record_traversal_protocol_dependency(
        &mut self,
        owner: DefId,
        manifest: &CurrentTraversalManifest,
        bound: Option<ResolverBoundRecord>,
    ) -> Result<(), CallableResolutionError> {
        let Some((source_scc, source_member)) = self.active_source(owner)? else {
            return Err(CallableResolutionError::InvocationScopeMismatch);
        };
        if self.protocol_dependencies.len() >= self.recursive_limits.maximum_protocol_dependencies {
            return Err(recursive_budget_error(
                RecursiveOperationalResolutionResource::ProtocolDependencies,
                self.recursive_limits.maximum_protocol_dependencies,
            ));
        }
        let kind = match manifest.context.kind {
            ResolvedControlKind::OptionMap => OpenDependencyKind::OptionTraversalCallback,
            ResolvedControlKind::VectorMap => OpenDependencyKind::VectorTraversalCallback,
            ResolvedControlKind::Iterate => {
                return Err(CallableResolutionError::Ea3cReadinessIncomplete);
            }
        };
        let topology_bound = bound.as_ref().and_then(|record| match record.id {
            ResolverBoundId::Prepared(id) => Some(id),
            ResolverBoundId::Legacy(_) => None,
        });
        self.protocol_dependencies
            .push(ProtocolOperationalDependency {
                source_scc,
                source_member,
                invocation: invocation_region(owner, &manifest.context.occurrence, None),
                kind,
                protocol: manifest.context.protocol.canonical().clone(),
                bound: None,
                topology_bound,
            });
        Ok(())
    }

    fn prepend_local_if_needed(
        &mut self,
        source: &OperationalOccurrenceExpr,
        mut control: Vec<ResolvedOperationalExprId>,
    ) -> Result<ResolvedOperationalExprId, CallableResolutionError> {
        if !is_empty_summary(&source.local.intrinsic) {
            let local = self.push(ResolvedOperationalExprNode::Local {
                occurrence: source.occurrence.clone(),
                facts: source.local.clone(),
            })?;
            control.insert(0, local);
        }
        match control.as_slice() {
            [single] => Ok(*single),
            _ => self.push(ResolvedOperationalExprNode::Seq(control.into_boxed_slice())),
        }
    }

    fn resolve_call(
        &mut self,
        owner: DefId,
        call: &crate::compiler::effect_structure::SymbolicCallRef,
    ) -> Result<ResolvedOperationalExprId, CallableResolutionError> {
        let site = self
            .topology
            .call_sites()
            .get(call.call_site)
            .ok_or_else(
                || CallableResolutionError::MissingCallableInvocationAuthority {
                    occurrence: call.occurrence.clone(),
                },
            )?;
        let occurrence_matches_site = self
            .topology
            .structural_occurrences()
            .at(owner, site.node)
            .is_some_and(|paths| {
                paths
                    .binary_search(&call.occurrence.structural_path)
                    .is_ok()
            });
        if call.occurrence.owner_definition != owner
            || site.owner_definition != owner
            || site.edge != call.edge
            || !occurrence_matches_site
        {
            return Err(
                CallableResolutionError::MissingCallableInvocationAuthority {
                    occurrence: call.occurrence.clone(),
                },
            );
        }
        match &call.edge {
            CallableEdge::Direct(target) => self.resolve_exact_invocation(
                owner,
                *target,
                &call.occurrence,
                CanonicalCallEdgeKind::Direct,
                None,
            ),
            CallableEdge::RecursiveCurrent(target) => {
                let source_scc = self.require_scc(owner)?;
                let target_scc = self.require_scc(*target)?;
                if source_scc != target_scc {
                    return Err(CallableResolutionError::SccAuthorityMismatch {
                        caller: owner,
                        target: *target,
                    });
                }
                self.resolve_exact_invocation(
                    owner,
                    *target,
                    &call.occurrence,
                    CanonicalCallEdgeKind::RecursiveCurrent,
                    None,
                )
            }
            CallableEdge::Indirect {
                protocol,
                closed_candidates: Some(candidates),
            } => {
                self.require_protocol(*protocol)?;
                self.resolve_closed_candidates(owner, *protocol, candidates, &call.occurrence)
            }
            CallableEdge::Indirect {
                protocol,
                closed_candidates: None,
            } => {
                self.require_protocol(*protocol)?;
                let bound = self.bounds.get(self.topology, *protocol)?;
                self.record_protocol_dependency(
                    owner,
                    &call.occurrence,
                    None,
                    *protocol,
                    OpenDependencyKind::IndirectCall,
                    bound.clone(),
                )?;
                let target = match bound.map(|record| record.id) {
                    Some(ResolverBoundId::Legacy(id)) => {
                        ResolvedInvocationTarget::ProtocolBound(id)
                    }
                    Some(ResolverBoundId::Prepared(id)) => {
                        ResolvedInvocationTarget::TopologyBound(id)
                    }
                    None => ResolvedInvocationTarget::UnknownOpenProtocol(*protocol),
                };
                self.push(ResolvedOperationalExprNode::Invocation {
                    invocation: invocation_region(owner, &call.occurrence, None),
                    target,
                })
            }
        }
    }

    fn resolve_closed_candidates(
        &mut self,
        owner: DefId,
        protocol: CallableEntrySignatureId,
        candidates: &[DefId],
        occurrence: &OperationalOccurrenceKey,
    ) -> Result<ResolvedOperationalExprId, CallableResolutionError> {
        if candidates.is_empty() {
            return Err(CallableResolutionError::InvalidClosedCandidateSet {
                occurrence: occurrence.clone(),
            });
        }
        let candidates = candidates
            .iter()
            .map(|candidate| {
                self.topology
                    .canonical_definition_identity(*candidate)
                    .cloned()
                    .map(|identity| (*candidate, identity))
                    .ok_or(CallableResolutionError::MissingCanonicalSccAuthority(
                        *candidate,
                    ))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if candidates.windows(2).any(|pair| pair[0].1 >= pair[1].1) {
            return Err(CallableResolutionError::InvalidClosedCandidateSet {
                occurrence: occurrence.clone(),
            });
        }
        let mut arms = Vec::with_capacity(candidates.len());
        for (ordinal, (candidate, candidate_identity)) in candidates.into_iter().enumerate() {
            if self
                .module
                .callable_signatures
                .by_definition
                .get(candidate)
                .and_then(|entry| *entry)
                != Some(protocol)
            {
                return Err(CallableResolutionError::CandidateProtocolMismatch {
                    candidate,
                    protocol,
                });
            }
            let ordinal = u32::try_from(ordinal).map_err(|_| {
                CallableResolutionError::OperationalResolutionBudgetExceeded {
                    budget: self.budget,
                }
            })?;
            let invocation = self.resolve_exact_invocation(
                owner,
                candidate,
                occurrence,
                CanonicalCallEdgeKind::ClosedIndirectCandidate,
                Some(ordinal),
            )?;
            if let Some(bound) = self.bounds.get(self.topology, protocol)? {
                let originating_invocation = invocation_region(owner, occurrence, Some(ordinal));
                if let Some(summary_id) = self.by_definition.get(candidate).and_then(|entry| *entry)
                {
                    self.validate_or_defer_candidate_bound(
                        candidate,
                        summary_id,
                        protocol,
                        bound,
                        originating_invocation,
                        None,
                    )?;
                } else if self
                    .active_scc
                    .as_ref()
                    .is_some_and(|active| active.members.contains_key(&candidate))
                {
                    self.deferred_candidate_contracts
                        .push(DeferredCandidateContract {
                            candidate,
                            protocol,
                            originating_invocation,
                            traversal: None,
                        });
                } else {
                    return Err(CallableResolutionError::UnresolvedExternalCallee {
                        caller: owner,
                        target: candidate,
                    });
                }
            }
            arms.push(ResolvedOperationalArm {
                identity: ResolvedOperationalArmIdentity::IndirectCandidate {
                    ordinal,
                    definition: candidate_identity,
                },
                body: invocation,
            });
        }
        self.push(ResolvedOperationalExprNode::Choice {
            region: ResolvedOperationalRegionIdentity::IndirectDispatch(occurrence.clone()),
            arms: arms.into_boxed_slice(),
        })
    }

    fn validate_or_defer_candidate_bound(
        &mut self,
        candidate: DefId,
        candidate_summary: DefinitionOperationalSummaryId,
        protocol: CallableEntrySignatureId,
        bound: ResolverBoundRecord,
        originating_invocation: InvocationRegionIdentity,
        traversal: Option<TraversalOperationalObligationContext>,
    ) -> Result<(), CallableResolutionError> {
        if bound.protocol != protocol {
            return Err(CallableResolutionError::ProtocolBoundIdentityMismatch);
        }
        if is_maximal_unknown_summary(&bound.maximum) {
            return Ok(());
        }
        let summary = self
            .summaries
            .get(candidate_summary)
            .ok_or(CallableResolutionError::MissingDefinitionOperationalSummary(candidate))?;
        match &summary.projection_completeness {
            OperationalProjectionCompleteness::RecursiveEquationBacked {
                required_entries,
                required_control_equations,
                ..
            } => {
                let mut current_controls = required_control_equations.to_vec();
                if let Some(context) = traversal.as_ref() {
                    current_controls.push(context.control_equation);
                }
                current_controls.sort();
                current_controls.dedup();
                match bound.id {
                    ResolverBoundId::Legacy(legacy_bound) => {
                        let pending = PendingOperationalBoundCheck {
                            candidate: summary.identity.clone(),
                            candidate_summary,
                            protocol: bound.canonical_protocol.clone(),
                            bound: legacy_bound,
                            required_equation_entries: required_entries.clone(),
                        };
                        if !self.pending_operational_bound_checks.contains(&pending) {
                            self.pending_operational_bound_checks.push(pending);
                        }
                    }
                    ResolverBoundId::Prepared(explicit_bound) => {
                        let pending =
                            PendingOperationalBoundObligation::KnownCandidateConformance {
                                candidate_definition: candidate,
                                candidate: summary.identity.clone(),
                                candidate_summary,
                                explicit_bound,
                                required_equation_entries: required_entries.clone(),
                                required_control_equations: current_controls.into_boxed_slice(),
                                originating_invocation,
                                traversal,
                            };
                        if !self
                            .pending_operational_bound_obligations
                            .contains(&pending)
                        {
                            self.pending_operational_bound_obligations.push(pending);
                        }
                    }
                }
                Ok(())
            }
            OperationalProjectionCompleteness::ConservativeUnknown
                if matches!(bound.id, ResolverBoundId::Prepared(_)) =>
            {
                let ResolverBoundId::Prepared(explicit_bound) = bound.id else {
                    unreachable!()
                };
                let pending = PendingOperationalBoundObligation::KnownCandidateConformance {
                    candidate_definition: candidate,
                    candidate: summary.identity.clone(),
                    candidate_summary,
                    explicit_bound,
                    required_equation_entries: Box::new([]),
                    required_control_equations: traversal
                        .as_ref()
                        .map(|context| vec![context.control_equation].into_boxed_slice())
                        .unwrap_or_default(),
                    originating_invocation,
                    traversal,
                };
                if !self
                    .pending_operational_bound_obligations
                    .contains(&pending)
                {
                    self.pending_operational_bound_obligations.push(pending);
                }
                Ok(())
            }
            OperationalProjectionCompleteness::ExactAcyclic
            | OperationalProjectionCompleteness::ConservativeUnknown => {
                let accepted = match bound.id {
                    ResolverBoundId::Prepared(_) => match self.bounds {
                        ResolverBounds::Prepared(bounds) => bounds
                            .profile()
                            .accepts(&bound.maximum, &summary.operational)
                            .is_ok(),
                        ResolverBounds::Legacy(_) => false,
                    },
                    ResolverBoundId::Legacy(_) => {
                        summary_within_bound(&summary.operational, &bound.maximum)
                    }
                };
                if accepted {
                    Ok(())
                } else {
                    Err(
                        CallableResolutionError::CandidateOperationalBoundViolation {
                            candidate,
                            protocol,
                        },
                    )
                }
            }
        }
    }

    fn resolve_exact_invocation(
        &mut self,
        owner: DefId,
        target: DefId,
        occurrence: &OperationalOccurrenceKey,
        edge_kind: CanonicalCallEdgeKind,
        dispatch_arm: Option<u32>,
    ) -> Result<ResolvedOperationalExprId, CallableResolutionError> {
        if self.module.definitions.get(target).is_none() {
            return Err(CallableResolutionError::UnresolvedExternalCallee {
                caller: owner,
                target,
            });
        }
        let source_scc = self.require_scc(owner)?;
        let target_scc = self.require_scc(target)?;
        if source_scc == target_scc {
            if !self.topology.recursion_sccs()[source_scc].recursive {
                return Err(CallableResolutionError::SccAuthorityMismatch {
                    caller: owner,
                    target,
                });
            }
            let Some(active) = &self.active_scc else {
                return Err(CallableResolutionError::RecursiveResolutionDeferred {
                    scc: source_scc,
                });
            };
            if self
                .scc_authority
                .and_then(|authority| authority.for_definition(owner))
                != Some(active.scc)
            {
                return Err(CallableResolutionError::InvocationScopeMismatch);
            }
            let active_scc = active.scc;
            let source_member = active
                .members
                .get(&owner)
                .copied()
                .ok_or(CallableResolutionError::MissingSccMemberReservation(owner))?;
            let target_member = active.members.get(&target).copied().ok_or(
                CallableResolutionError::InternalTargetNotInActiveScc(target),
            )?;
            self.bump_recursive_reference()?;
            self.internal_dependencies
                .push(InternalOperationalDependency {
                    source_scc: active_scc,
                    source_member,
                    invocation: invocation_region(owner, occurrence, dispatch_arm),
                    edge_kind,
                    target_member,
                });
            return self.push(ResolvedOperationalExprNode::RecursiveMemberInvocation {
                scc: active_scc,
                target_member,
                invocation: invocation_region(owner, occurrence, dispatch_arm),
            });
        }
        let summary = if self.scc_authority.is_some() {
            self.by_definition
                .get(target)
                .and_then(|entry| *entry)
                .ok_or(CallableResolutionError::SccResolutionOrderViolation {
                    caller: owner,
                    target,
                })?
        } else {
            self.resolve_definition(target)?
        };
        self.record_external_dependency(
            owner,
            occurrence,
            dispatch_arm,
            edge_kind,
            target,
            summary,
        )?;
        self.push(ResolvedOperationalExprNode::Invocation {
            invocation: invocation_region(owner, occurrence, dispatch_arm),
            target: ResolvedInvocationTarget::Definition(summary),
        })
    }

    fn active_source(
        &self,
        owner: DefId,
    ) -> Result<Option<(OperationalSccId, u32)>, CallableResolutionError> {
        let Some(active) = &self.active_scc else {
            return Ok(None);
        };
        let member = active
            .members
            .get(&owner)
            .copied()
            .ok_or(CallableResolutionError::MissingSccMemberReservation(owner))?;
        Ok(Some((active.scc, member)))
    }

    fn record_external_dependency(
        &mut self,
        owner: DefId,
        occurrence: &OperationalOccurrenceKey,
        dispatch_arm: Option<u32>,
        edge_kind: CanonicalCallEdgeKind,
        target: DefId,
        target_summary: DefinitionOperationalSummaryId,
    ) -> Result<(), CallableResolutionError> {
        let Some((source_scc, source_member)) = self.active_source(owner)? else {
            return Ok(());
        };
        if self.external_dependencies.len() >= self.recursive_limits.maximum_external_dependencies {
            return Err(recursive_budget_error(
                RecursiveOperationalResolutionResource::ExternalDependencies,
                self.recursive_limits.maximum_external_dependencies,
            ));
        }
        let target_identity = self
            .topology
            .canonical_definition_identity(target)
            .ok_or(CallableResolutionError::ExternalDependencyIdentityMismatch(
                target,
            ))?
            .clone();
        if self.summaries[target_summary].identity != target_identity {
            return Err(CallableResolutionError::ExternalDependencyIdentityMismatch(
                target,
            ));
        }
        self.external_dependencies
            .push(ExternalOperationalDependency {
                source_scc,
                source_member,
                invocation: invocation_region(owner, occurrence, dispatch_arm),
                edge_kind,
                target_identity,
                target_summary,
            });
        Ok(())
    }

    fn record_protocol_dependency(
        &mut self,
        owner: DefId,
        occurrence: &OperationalOccurrenceKey,
        dispatch_arm: Option<u32>,
        protocol: CallableEntrySignatureId,
        kind: OpenDependencyKind,
        bound: Option<ResolverBoundRecord>,
    ) -> Result<(), CallableResolutionError> {
        let Some((source_scc, source_member)) = self.active_source(owner)? else {
            return Ok(());
        };
        if self.protocol_dependencies.len() >= self.recursive_limits.maximum_protocol_dependencies {
            return Err(recursive_budget_error(
                RecursiveOperationalResolutionResource::ProtocolDependencies,
                self.recursive_limits.maximum_protocol_dependencies,
            ));
        }
        if bound
            .as_ref()
            .is_some_and(|record| record.protocol != protocol)
        {
            return Err(CallableResolutionError::ProtocolBoundIdentityMismatch);
        }
        let protocol_identity = self
            .topology
            .canonical_protocol_identity(protocol)
            .ok_or(CallableResolutionError::MissingProtocolOperationalDependency)?
            .clone();
        let legacy_bound = bound.as_ref().and_then(|record| match record.id {
            ResolverBoundId::Legacy(id) => Some(id),
            ResolverBoundId::Prepared(_) => None,
        });
        let topology_bound = bound.as_ref().and_then(|record| match record.id {
            ResolverBoundId::Prepared(id) => Some(id),
            ResolverBoundId::Legacy(_) => None,
        });
        if let Some(record) = bound.as_ref()
            && let ResolverBoundId::Prepared(explicit_bound) = record.id
        {
            let claim_origin = record
                .origin
                .clone()
                .ok_or(CallableResolutionError::ProtocolBoundIdentityMismatch)?;
            let pending = PendingOperationalBoundObligation::OpenProtocolProvenance {
                protocol: record
                    .prepared_protocol
                    .clone()
                    .ok_or(CallableResolutionError::ProtocolBoundIdentityMismatch)?,
                explicit_bound,
                claim_origin,
                originating_invocation: invocation_region(owner, occurrence, dispatch_arm),
                traversal: None,
            };
            if !self
                .pending_operational_bound_obligations
                .contains(&pending)
            {
                self.pending_operational_bound_obligations.push(pending);
            }
        }
        self.protocol_dependencies
            .push(ProtocolOperationalDependency {
                source_scc,
                source_member,
                invocation: invocation_region(owner, occurrence, dispatch_arm),
                kind,
                protocol: protocol_identity,
                bound: legacy_bound,
                topology_bound,
            });
        Ok(())
    }

    fn bump_recursive_reference(&mut self) -> Result<(), CallableResolutionError> {
        if self.recursive_reference_count >= self.recursive_limits.maximum_recursive_references {
            return Err(recursive_budget_error(
                RecursiveOperationalResolutionResource::RecursiveReferences,
                self.recursive_limits.maximum_recursive_references,
            ));
        }
        self.recursive_reference_count += 1;
        Ok(())
    }

    fn require_protocol(
        &self,
        protocol: CallableEntrySignatureId,
    ) -> Result<(), CallableResolutionError> {
        self.module
            .callable_signatures
            .semantic(protocol)
            .map(|_| ())
            .map_err(|_| CallableResolutionError::UnknownCallableProtocol(protocol))
    }

    fn push(
        &mut self,
        node: ResolvedOperationalExprNode,
    ) -> Result<ResolvedOperationalExprId, CallableResolutionError> {
        if self.arena.len() >= self.budget {
            return Err(if self.scc_authority.is_some() {
                recursive_budget_error(
                    RecursiveOperationalResolutionResource::ResolvedExpressions,
                    self.budget,
                )
            } else {
                CallableResolutionError::OperationalResolutionBudgetExceeded {
                    budget: self.budget,
                }
            });
        }
        Ok(self.arena.push(node))
    }

    fn project(
        &mut self,
        id: ResolvedOperationalExprId,
    ) -> Result<OperationalProjection, CallableResolutionError> {
        if let Some(projection) = self.projected.get(id).and_then(Option::as_ref) {
            return Ok(projection.clone());
        }
        let node = self
            .arena
            .get(id)
            .ok_or(CallableResolutionError::MissingResolvedExpression(id))?
            .clone();
        let projection = match node {
            ResolvedOperationalExprNode::Local { facts, .. } => OperationalProjection {
                summary: facts.intrinsic,
                completeness: OperationalProjectionCompleteness::ExactAcyclic,
            },
            ResolvedOperationalExprNode::Seq(children) => {
                let mut projections = Vec::with_capacity(children.len());
                for child in children.iter().copied() {
                    projections.push(self.project(child)?);
                }
                OperationalProjection {
                    summary: sequence_summaries(
                        &projections
                            .iter()
                            .map(|projection| projection.summary.clone())
                            .collect::<Vec<_>>(),
                    ),
                    completeness: combine_projection_completeness(&projections),
                }
            }
            ResolvedOperationalExprNode::Choice { arms, .. } => {
                let mut projections = Vec::with_capacity(arms.len());
                for arm in arms.iter() {
                    projections.push(self.project(arm.body)?);
                }
                OperationalProjection {
                    summary: choice_summaries(
                        &projections
                            .iter()
                            .map(|projection| projection.summary.clone())
                            .collect::<Vec<_>>(),
                    ),
                    completeness: combine_projection_completeness(&projections),
                }
            }
            ResolvedOperationalExprNode::Invocation { target, .. } => match target {
                ResolvedInvocationTarget::Definition(summary) => OperationalProjection {
                    summary: self.summaries[summary].operational.clone(),
                    completeness: self.summaries[summary].projection_completeness.clone(),
                },
                ResolvedInvocationTarget::ProtocolBound(bound) => OperationalProjection {
                    summary: self
                        .bounds
                        .record(self.topology, ResolverBoundId::Legacy(bound))?
                        .maximum,
                    completeness: OperationalProjectionCompleteness::ExactAcyclic,
                },
                ResolvedInvocationTarget::TopologyBound(bound) => OperationalProjection {
                    summary: self
                        .bounds
                        .record(self.topology, ResolverBoundId::Prepared(bound))?
                        .maximum,
                    completeness: OperationalProjectionCompleteness::ExactAcyclic,
                },
                ResolvedInvocationTarget::UnknownOpenProtocol(_) => OperationalProjection {
                    summary: unknown_summary(),
                    completeness: OperationalProjectionCompleteness::ConservativeUnknown,
                },
            },
            ResolvedOperationalExprNode::RecursiveMemberInvocation {
                scc, target_member, ..
            } => self.recursive_marker_summary(scc, target_member)?,
            ResolvedOperationalExprNode::Control { equation, .. } => {
                let control = self
                    .control
                    .as_ref()
                    .ok_or(CallableResolutionError::Ea3cReadinessIncomplete)?;
                current_control_projection_to_operational(
                    control.current_projection(equation).map_err(|error| {
                        CallableResolutionError::CombinedControlResolution(error.to_string())
                    })?,
                )
            }
        };
        self.projected[id] = Some(projection.clone());
        Ok(projection)
    }

    fn recursive_marker_summary(
        &self,
        scc: OperationalSccId,
        target_member: u32,
    ) -> Result<OperationalProjection, CallableResolutionError> {
        let authority = self
            .scc_authority
            .ok_or(CallableResolutionError::RecursiveMemberEntryMissing)?;
        let record = authority
            .record(scc)
            .ok_or(CallableResolutionError::RecursiveMemberEntryMissing)?;
        let equation_set = self
            .equation_set_by_scc
            .get(scc)
            .and_then(|entry| *entry)
            .ok_or(CallableResolutionError::RecursiveEquationSetIncomplete)?;
        Ok(OperationalProjection {
            summary: recursive_projection(record.fingerprint),
            completeness: OperationalProjectionCompleteness::RecursiveEquationBacked {
                required_entries: Box::new([OperationalEquationEntry {
                    equation_set,
                    entry_member: target_member,
                }]),
                required_control_equations: Box::new([]),
                contains_conservative_unknown: false,
            },
        })
    }
}

fn invocation_region(
    owner: DefId,
    occurrence: &OperationalOccurrenceKey,
    dispatch_arm: Option<u32>,
) -> InvocationRegionIdentity {
    InvocationRegionIdentity {
        caller_definition: owner,
        call_occurrence_path: occurrence.structural_path.clone(),
        dispatch_arm,
    }
}

fn recursive_budget_error(
    resource: RecursiveOperationalResolutionResource,
    budget: usize,
) -> CallableResolutionError {
    CallableResolutionError::RecursiveOperationalResolutionBudgetExceeded { resource, budget }
}

fn collect_failure_expression(
    expression: &OrderedFailureExpr,
    cases: &mut BTreeSet<crate::compiler::effect_audit::RecoverableFailureIdentity>,
    unknown: &mut bool,
) {
    match expression {
        OrderedFailureExpr::Empty => {}
        OrderedFailureExpr::Case(case) => {
            cases.insert(*case);
        }
        OrderedFailureExpr::PrioritizedCases(found) => {
            cases.extend(found.iter().copied());
        }
        OrderedFailureExpr::Seq(children) | OrderedFailureExpr::Choice(children) => {
            for child in children {
                collect_failure_expression(child, cases, unknown);
            }
        }
        OrderedFailureExpr::Repeat(child)
        | OrderedFailureExpr::RecursiveScc { body: child, .. } => {
            collect_failure_expression(child, cases, unknown);
        }
        OrderedFailureExpr::UnknownOrdered => *unknown = true,
    }
}

fn combine_projection_completeness(
    projections: &[OperationalProjection],
) -> OperationalProjectionCompleteness {
    let mut required_entries = BTreeSet::new();
    let mut required_control_equations = BTreeSet::new();
    let mut contains_conservative_unknown = false;
    for projection in projections {
        match &projection.completeness {
            OperationalProjectionCompleteness::ExactAcyclic => {}
            OperationalProjectionCompleteness::ConservativeUnknown => {
                contains_conservative_unknown = true;
            }
            OperationalProjectionCompleteness::RecursiveEquationBacked {
                required_entries: entries,
                required_control_equations: controls,
                contains_conservative_unknown: nested_unknown,
            } => {
                required_entries.extend(entries.iter().copied());
                required_control_equations.extend(controls.iter().copied());
                contains_conservative_unknown |= *nested_unknown;
            }
        }
    }
    if required_entries.is_empty() && required_control_equations.is_empty() {
        if contains_conservative_unknown {
            OperationalProjectionCompleteness::ConservativeUnknown
        } else {
            OperationalProjectionCompleteness::ExactAcyclic
        }
    } else {
        OperationalProjectionCompleteness::RecursiveEquationBacked {
            required_entries: required_entries.into_iter().collect(),
            required_control_equations: required_control_equations.into_iter().collect(),
            contains_conservative_unknown,
        }
    }
}

fn is_empty_summary(summary: &OperationalSummary) -> bool {
    summary == &OperationalSummary::total_and_observation_free()
}

pub(crate) fn unknown_summary() -> OperationalSummary {
    OperationalSummary {
        effects: SemanticEffectExpr::UnknownOrdered,
        failure: FailureAndTotalitySummary {
            totality: Totality::Unknown,
            ordered_failures: OrderedFailureExpr::UnknownOrdered,
        },
        resources: ResourceObservationExpr::UnknownOrdered,
    }
}

fn is_maximal_unknown_summary(summary: &OperationalSummary) -> bool {
    summary.effects == SemanticEffectExpr::UnknownOrdered
        && summary.failure.totality == Totality::Unknown
        && summary.failure.ordered_failures == OrderedFailureExpr::UnknownOrdered
        && summary.resources == ResourceObservationExpr::UnknownOrdered
}

fn sequence_summaries(summaries: &[OperationalSummary]) -> OperationalSummary {
    combine_summaries(summaries.iter(), false)
}

fn choice_summaries(summaries: &[OperationalSummary]) -> OperationalSummary {
    combine_summaries(summaries.iter(), true)
}

/// Shared semantic composition, independent of a V4/V5 owning adapter or its
/// calculation schedule. The iterator is always in *execution* order.
pub(crate) fn combine_summaries<'a>(
    summaries: impl Iterator<Item = &'a OperationalSummary> + Clone,
    choice: bool,
) -> OperationalSummary {
    let effects = summaries.clone().map(|summary| summary.effects.clone());
    let failures = summaries
        .clone()
        .map(|summary| summary.failure.ordered_failures.clone());
    let resources = summaries.clone().map(|summary| summary.resources.clone());
    OperationalSummary {
        effects: if choice {
            choice_effects(effects)
        } else {
            sequence_effects(effects)
        },
        failure: FailureAndTotalitySummary {
            totality: summaries.fold(Totality::ProvenTotal, |totality, summary| {
                join_totality(totality, summary.failure.totality)
            }),
            ordered_failures: if choice {
                choice_failures(failures)
            } else {
                sequence_failures(failures)
            },
        },
        resources: if choice {
            choice_resources(resources)
        } else {
            sequence_resources(resources)
        },
    }
}

/// This is an equation-backed projection, never a termination certificate.
/// Callers must retain the checked complete SCC identity and member equation.
pub(crate) fn recursive_projection(
    scc: crate::compiler::effect_audit::OperationalSccFingerprint,
) -> OperationalSummary {
    OperationalSummary {
        effects: SemanticEffectExpr::RecursiveScc {
            scc,
            body: Box::new(SemanticEffectExpr::Empty),
        },
        failure: FailureAndTotalitySummary {
            totality: Totality::GeneralRecursive,
            ordered_failures: OrderedFailureExpr::RecursiveScc {
                scc,
                body: Box::new(OrderedFailureExpr::Empty),
            },
        },
        resources: ResourceObservationExpr::RecursiveScc {
            scc,
            body: Box::new(ResourceObservationExpr::Empty),
        },
    }
}

fn join_totality(left: Totality, right: Totality) -> Totality {
    use Totality::*;
    match (left, right) {
        (Unknown, _) | (_, Unknown) => Unknown,
        (GeneralRecursive, _) | (_, GeneralRecursive) => GeneralRecursive,
        (StatusPartial, _) | (_, StatusPartial) => StatusPartial,
        (ProvenTotal, ProvenTotal) => ProvenTotal,
    }
}

fn sequence_effects(items: impl IntoIterator<Item = SemanticEffectExpr>) -> SemanticEffectExpr {
    let items = items
        .into_iter()
        .filter(|item| *item != SemanticEffectExpr::Empty)
        .collect::<Vec<_>>();
    match items.as_slice() {
        [] => SemanticEffectExpr::Empty,
        [single] => single.clone(),
        _ => SemanticEffectExpr::Seq(items.into_boxed_slice()),
    }
}

fn choice_effects(items: impl IntoIterator<Item = SemanticEffectExpr>) -> SemanticEffectExpr {
    let items = items.into_iter().collect::<Vec<_>>();
    if items.iter().all(|item| *item == SemanticEffectExpr::Empty) {
        return SemanticEffectExpr::Empty;
    }
    match items.as_slice() {
        [] => SemanticEffectExpr::Empty,
        [single] => single.clone(),
        _ => SemanticEffectExpr::Choice(items.into_boxed_slice()),
    }
}

fn sequence_failures(items: impl IntoIterator<Item = OrderedFailureExpr>) -> OrderedFailureExpr {
    let items = items
        .into_iter()
        .filter(|item| *item != OrderedFailureExpr::Empty)
        .collect::<Vec<_>>();
    match items.as_slice() {
        [] => OrderedFailureExpr::Empty,
        [single] => single.clone(),
        _ => OrderedFailureExpr::Seq(items.into_boxed_slice()),
    }
}

fn choice_failures(items: impl IntoIterator<Item = OrderedFailureExpr>) -> OrderedFailureExpr {
    let items = items.into_iter().collect::<Vec<_>>();
    if items.iter().all(|item| *item == OrderedFailureExpr::Empty) {
        return OrderedFailureExpr::Empty;
    }
    match items.as_slice() {
        [] => OrderedFailureExpr::Empty,
        [single] => single.clone(),
        _ => OrderedFailureExpr::Choice(items.into_boxed_slice()),
    }
}

fn sequence_resources(
    items: impl IntoIterator<Item = ResourceObservationExpr>,
) -> ResourceObservationExpr {
    let items = items
        .into_iter()
        .filter(|item| *item != ResourceObservationExpr::Empty)
        .collect::<Vec<_>>();
    match items.as_slice() {
        [] => ResourceObservationExpr::Empty,
        [single] => single.clone(),
        _ => ResourceObservationExpr::Seq(items.into_boxed_slice()),
    }
}

fn choice_resources(
    items: impl IntoIterator<Item = ResourceObservationExpr>,
) -> ResourceObservationExpr {
    let items = items.into_iter().collect::<Vec<_>>();
    if items
        .iter()
        .all(|item| *item == ResourceObservationExpr::Empty)
    {
        return ResourceObservationExpr::Empty;
    }
    match items.as_slice() {
        [] => ResourceObservationExpr::Empty,
        [single] => single.clone(),
        _ => ResourceObservationExpr::Choice(items.into_boxed_slice()),
    }
}

fn summary_within_bound(actual: &OperationalSummary, bound: &OperationalSummary) -> bool {
    effect_within_bound(&actual.effects, &bound.effects)
        && failure_within_bound(
            &actual.failure.ordered_failures,
            &bound.failure.ordered_failures,
        )
        && totality_within_bound(actual.failure.totality, bound.failure.totality)
        && resource_within_bound(&actual.resources, &bound.resources)
}

fn effect_within_bound(actual: &SemanticEffectExpr, bound: &SemanticEffectExpr) -> bool {
    *bound == SemanticEffectExpr::UnknownOrdered || actual == bound
}

fn failure_within_bound(actual: &OrderedFailureExpr, bound: &OrderedFailureExpr) -> bool {
    *bound == OrderedFailureExpr::UnknownOrdered || actual == bound
}

fn resource_within_bound(
    actual: &ResourceObservationExpr,
    bound: &ResourceObservationExpr,
) -> bool {
    *bound == ResourceObservationExpr::UnknownOrdered || actual == bound
}

fn totality_within_bound(actual: Totality, bound: Totality) -> bool {
    use Totality::*;
    matches!(
        (actual, bound),
        (_, Unknown)
            | (ProvenTotal, ProvenTotal | StatusPartial | GeneralRecursive)
            | (StatusPartial, StatusPartial | GeneralRecursive)
            | (GeneralRecursive, GeneralRecursive)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::callable_materialization::{
        build_topology_for_test, publish_pretyped_fixture_for_effect_audit,
    };
    use crate::compiler::effect_audit::RecoverableFailureIdentity;
    use crate::compiler::effect_preparation::{
        Ea3ResolutionOutcome, Ea3pControlPreparationBudgets, Ea3pPreparedControlRoute,
        EffectAuditPreparationBudgets, EffectAuditPreparationSession,
    };
    use crate::compiler::effect_structure::build_structural_program_for_test;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
    };
    use crate::pcg::ids::{MonoCatId, SemanticObjectId};
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
    use crate::pcg::mono_cat_node::MonoCatNode;
    use crate::pcg::primitive::PrimitiveId;
    use cranelift_entity::EntityRef;
    use smallvec::smallvec;

    fn add_definition(
        module: &mut MonoCatModule,
        name: &str,
        kind: DefinitionKind,
        root: MonoCatId,
    ) -> DefId {
        module.definitions.push(MonoCatDefinition {
            name: name.into(),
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
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        for definition in definitions {
            module.callable_signatures.by_definition[*definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[*definition] = Some(i64_object);
        }
        (protocol, i64_object)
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

    fn build(
        module: &MonoCatModule,
        bounds: &ProtocolOperationalBounds,
    ) -> Result<CallResolvedOperationalProgram, CallableResolutionError> {
        let topology = build_topology_for_test(module).unwrap();
        let structural = build_structural_program_for_test(module, &topology).unwrap();
        resolve_program(
            module,
            &topology,
            &structural,
            bounds,
            MAX_RESOLVED_EXPRESSIONS,
        )
    }

    fn pure_bound(protocol: CallableEntrySignatureId) -> ProtocolOperationalBound {
        ProtocolOperationalBound {
            protocol,
            maximum: OperationalSummary::total_and_observation_free(),
        }
    }

    fn materialize_test_module(module: MonoCatModule) -> CallableMaterializedMonoCatProgram {
        publish_pretyped_fixture_for_effect_audit(module).unwrap()
    }

    fn checked_leaf(graph: &mut MonoCatGraph) -> MonoCatId {
        graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64AddChecked,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        )
    }

    fn direct_fixture(checked: bool, shared: bool) -> (MonoCatModule, DefId, DefId) {
        let mut graph = MonoCatGraph::new();
        let callee_root = if checked {
            checked_leaf(&mut graph)
        } else {
            graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic)
        };
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let call = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let caller_root = if shared {
            graph.add_node(
                MonoCatNode::CatFanout {
                    left: call,
                    right: call,
                },
                SourceAnchor::Synthetic,
            )
        } else {
            call
        };
        let mut module = MonoCatModule::new(graph);
        let callee = add_definition(
            &mut module,
            "direct.callee",
            DefinitionKind::Function,
            callee_root,
        );
        let caller = add_definition(
            &mut module,
            "direct.caller",
            DefinitionKind::Function,
            caller_root,
        );
        (module, callee, caller)
    }

    fn closed_indirect_fixture(
        checked: bool,
    ) -> (MonoCatModule, DefId, DefId, CallableEntrySignatureId) {
        let mut graph = MonoCatGraph::new();
        let helper_root = if checked {
            checked_leaf(&mut graph)
        } else {
            graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic)
        };
        let closure = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let eval = graph.add_node(
            MonoCatNode::CatEval {
                closure,
                arguments: smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "indirect.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let caller = add_definition(
            &mut module,
            "indirect.caller",
            DefinitionKind::Function,
            eval,
        );
        let (protocol, i64_object) = declare_i64_protocol(&mut module, &[helper, caller]);
        annotate_callable(&mut module, closure, protocol, i64_object);
        (module, helper, caller, protocol)
    }

    fn open_indirect_fixture() -> (MonoCatModule, DefId, CallableEntrySignatureId) {
        let mut graph = MonoCatGraph::new();
        let closure = graph.add_node(
            MonoCatNode::CatConstant("opaque.callback".into()),
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let eval = graph.add_node(
            MonoCatNode::CatEval {
                closure,
                arguments: smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let caller = add_definition(&mut module, "open.caller", DefinitionKind::Function, eval);
        let (protocol, i64_object) = declare_i64_protocol(&mut module, &[caller]);
        annotate_callable(&mut module, closure, protocol, i64_object);
        (module, caller, protocol)
    }

    fn prepared_open() -> Ea3pControlFreePrepared {
        let (module, _, protocol) = open_indirect_fixture();
        let materialized = materialize_test_module(module);
        let canonical = materialized
            .callable_topology()
            .canonical_protocol_identity(protocol)
            .unwrap()
            .clone();
        let mut session = EffectAuditPreparationSession::begin(
            materialized,
            EffectAuditPreparationBudgets::default(),
        )
        .unwrap();
        session
            .bounds_builder()
            .insert_declared_contract(
                protocol,
                &canonical,
                &OperationalSummary::total_and_observation_free(),
            )
            .unwrap();
        let Ea3pPreparedControlRoute::ControlFree(prepared) = session
            .prepare_control_route(Ea3pControlPreparationBudgets::default())
            .unwrap()
        else {
            panic!("open indirect fixture is control-free");
        };
        prepared
    }

    fn collect_invocations(
        program: &CallResolvedOperationalProgram,
        root: ResolvedOperationalExprId,
        output: &mut Vec<(InvocationRegionIdentity, ResolvedInvocationTarget)>,
    ) {
        match program.expression(root).unwrap() {
            ResolvedOperationalExprNode::Local { .. } => {}
            ResolvedOperationalExprNode::Seq(children) => {
                for child in children.iter().copied() {
                    collect_invocations(program, child, output);
                }
            }
            ResolvedOperationalExprNode::Choice { arms, .. } => {
                for arm in arms.iter() {
                    collect_invocations(program, arm.body, output);
                }
            }
            ResolvedOperationalExprNode::Invocation { invocation, target } => {
                output.push((invocation.clone(), target.clone()));
            }
            ResolvedOperationalExprNode::RecursiveMemberInvocation { .. } => {}
            ResolvedOperationalExprNode::Control { .. } => {}
        }
    }

    #[test]
    fn direct_pure_call_uses_one_shared_definition_summary() {
        let (module, callee, caller) = direct_fixture(false, false);
        let program = build(&module, &ProtocolOperationalBounds::new()).unwrap();
        let (callee_summary, _) = program.summary_for_definition(callee).unwrap();
        let (caller_summary_id, caller_summary) = program.summary_for_definition(caller).unwrap();
        let mut calls = Vec::new();
        collect_invocations(
            &program,
            program.summary_root(caller_summary_id).unwrap(),
            &mut calls,
        );
        assert_eq!(calls.len(), 1);
        assert_eq!(
            calls[0].1,
            ResolvedInvocationTarget::Definition(callee_summary)
        );
        assert_eq!(
            caller_summary.operational,
            OperationalSummary::total_and_observation_free()
        );
    }

    #[test]
    fn direct_checked_failure_is_preserved_in_the_caller_summary() {
        let (module, _, caller) = direct_fixture(true, false);
        let program = build(&module, &ProtocolOperationalBounds::new()).unwrap();
        let (_, summary) = program.summary_for_definition(caller).unwrap();
        assert_eq!(
            summary.operational.failure.totality,
            Totality::StatusPartial
        );
        assert_eq!(
            summary.operational.failure.ordered_failures,
            OrderedFailureExpr::PrioritizedCases(Box::new([
                RecoverableFailureIdentity::IntegerOverflow
            ]))
        );
    }

    #[test]
    fn same_callee_at_two_occurrences_has_distinct_scopes_and_one_summary() {
        let (module, callee, caller) = direct_fixture(false, true);
        let program = build(&module, &ProtocolOperationalBounds::new()).unwrap();
        let (callee_summary, _) = program.summary_for_definition(callee).unwrap();
        let (caller_summary_id, _) = program.summary_for_definition(caller).unwrap();
        let mut calls = Vec::new();
        collect_invocations(
            &program,
            program.summary_root(caller_summary_id).unwrap(),
            &mut calls,
        );
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].0.call_occurrence_path.as_ref(), [0]);
        assert_eq!(calls[1].0.call_occurrence_path.as_ref(), [1]);
        assert_ne!(calls[0].0, calls[1].0);
        assert!(calls.iter().all(|(_, target)| {
            *target == ResolvedInvocationTarget::Definition(callee_summary)
        }));
    }

    #[test]
    fn closed_single_candidate_keeps_dispatch_and_invocation_scope() {
        let (module, helper, caller, _) = closed_indirect_fixture(false);
        let program = build(&module, &ProtocolOperationalBounds::new()).unwrap();
        let (helper_summary, _) = program.summary_for_definition(helper).unwrap();
        let (caller_summary_id, _) = program.summary_for_definition(caller).unwrap();
        let mut calls = Vec::new();
        collect_invocations(
            &program,
            program.summary_root(caller_summary_id).unwrap(),
            &mut calls,
        );
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].0.dispatch_arm, Some(0));
        assert_eq!(
            calls[0].1,
            ResolvedInvocationTarget::Definition(helper_summary)
        );
    }

    #[test]
    fn closed_multi_candidate_dispatch_uses_shared_summaries_and_unique_arms() {
        let mut graph = MonoCatGraph::new();
        let first_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let second_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let owner_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let mut module = MonoCatModule::new(graph);
        let first = add_definition(
            &mut module,
            "multi.first",
            DefinitionKind::Function,
            first_root,
        );
        let second = add_definition(
            &mut module,
            "multi.second",
            DefinitionKind::Function,
            second_root,
        );
        let owner = add_definition(
            &mut module,
            "multi.owner",
            DefinitionKind::Function,
            owner_root,
        );
        let (protocol, _) = declare_i64_protocol(&mut module, &[first, second, owner]);
        let topology = build_topology_for_test(&module).unwrap();
        let structural = build_structural_program_for_test(&module, &topology).unwrap();
        let bounds = ProtocolOperationalBounds::new();
        let mut resolver = Resolver {
            module: &module,
            topology: &topology,
            structural: &structural,
            bounds: ResolverBounds::Legacy(&bounds),
            arena: PrimaryMap::new(),
            projected: SecondaryMap::new(),
            summaries: PrimaryMap::new(),
            by_definition: SecondaryMap::new(),
            states: SecondaryMap::new(),
            budget: MAX_RESOLVED_EXPRESSIONS,
            scc_authority: None,
            active_scc: None,
            equation_sets: PrimaryMap::new(),
            equation_set_by_scc: SecondaryMap::new(),
            internal_dependencies: Vec::new(),
            external_dependencies: Vec::new(),
            protocol_dependencies: Vec::new(),
            definition_may_failure_indexes: SecondaryMap::new(),
            pending_operational_bound_checks: Vec::new(),
            pending_operational_bound_obligations: Vec::new(),
            control_dependencies: Vec::new(),
            recursive_limits: RecursiveOperationalResolutionLimits::default(),
            recursive_reference_count: 0,
            equation_member_count: 0,
            deferred_candidate_contracts: Vec::new(),
            control: None,
        };
        let occurrence = OperationalOccurrenceKey {
            owner_definition: owner,
            structural_path: Box::new([]),
        };
        let choice = resolver
            .resolve_closed_candidates(owner, protocol, &[first, second], &occurrence)
            .unwrap();
        let ResolvedOperationalExprNode::Choice { arms, .. } = &resolver.arena[choice] else {
            panic!("closed candidates must remain a dispatch choice");
        };
        assert_eq!(arms.len(), 2);
        assert_eq!(
            arms[0].identity,
            ResolvedOperationalArmIdentity::IndirectCandidate {
                ordinal: 0,
                definition: topology
                    .canonical_definition_identity(first)
                    .unwrap()
                    .clone(),
            }
        );
        assert_eq!(
            arms[1].identity,
            ResolvedOperationalArmIdentity::IndirectCandidate {
                ordinal: 1,
                definition: topology
                    .canonical_definition_identity(second)
                    .unwrap()
                    .clone(),
            }
        );
        let first_summary = resolver.by_definition[first].unwrap();
        let second_summary = resolver.by_definition[second].unwrap();
        assert!(matches!(
            resolver.arena[arms[0].body],
            ResolvedOperationalExprNode::Invocation {
                target: ResolvedInvocationTarget::Definition(id),
                ..
            } if id == first_summary
        ));
        assert!(matches!(
            resolver.arena[arms[1].body],
            ResolvedOperationalExprNode::Invocation {
                target: ResolvedInvocationTarget::Definition(id),
                ..
            } if id == second_summary
        ));
        assert_eq!(
            resolver
                .resolve_closed_candidates(owner, protocol, &[second, first], &occurrence)
                .unwrap_err(),
            CallableResolutionError::InvalidClosedCandidateSet {
                occurrence: occurrence.clone(),
            }
        );
    }

    #[test]
    fn open_indirect_without_bound_is_maximally_unknown() {
        let (module, caller, protocol) = open_indirect_fixture();
        let program = build(&module, &ProtocolOperationalBounds::new()).unwrap();
        let (summary_id, summary) = program.summary_for_definition(caller).unwrap();
        assert_eq!(summary.operational, unknown_summary());
        let mut calls = Vec::new();
        collect_invocations(
            &program,
            program.summary_root(summary_id).unwrap(),
            &mut calls,
        );
        assert_eq!(
            calls[0].1,
            ResolvedInvocationTarget::UnknownOpenProtocol(protocol)
        );
    }

    #[test]
    fn open_indirect_with_bound_uses_exact_effectaudit_authority() {
        let (module, caller, protocol) = open_indirect_fixture();
        let mut bounds = ProtocolOperationalBounds::new();
        let bound_id = bounds.insert(pure_bound(protocol)).unwrap();
        let program = build(&module, &bounds).unwrap();
        let (summary_id, summary) = program.summary_for_definition(caller).unwrap();
        assert_eq!(
            summary.operational,
            OperationalSummary::total_and_observation_free()
        );
        let mut calls = Vec::new();
        collect_invocations(
            &program,
            program.summary_root(summary_id).unwrap(),
            &mut calls,
        );
        assert_eq!(
            calls[0].1,
            ResolvedInvocationTarget::ProtocolBound(bound_id)
        );
    }

    #[test]
    fn prepared_open_bound_publishes_occurrence_bound_provenance() {
        let (module, _, protocol) = open_indirect_fixture();
        let materialized = materialize_test_module(module);
        let canonical = materialized
            .callable_topology()
            .canonical_protocol_identity(protocol)
            .unwrap()
            .clone();
        let mut session = EffectAuditPreparationSession::begin(
            materialized,
            EffectAuditPreparationBudgets::default(),
        )
        .unwrap();
        session
            .bounds_builder()
            .insert_declared_contract(
                protocol,
                &canonical,
                &OperationalSummary::total_and_observation_free(),
            )
            .unwrap();
        let outcome = session.resolve().unwrap();
        let Ea3ResolutionOutcome::Complete(ready) = outcome else {
            panic!("open indirect calls are control-free EA-3C inputs");
        };
        assert_eq!(ready.pending_obligation_counts(), (0, 1));
        assert_eq!(
            ready
                .resolved()
                .protocol_dependencies()
                .iter()
                .filter(|dependency| dependency.topology_bound.is_some())
                .count(),
            1
        );
        let [
            PendingOperationalBoundObligation::OpenProtocolProvenance {
                originating_invocation,
                ..
            },
        ] = ready.resolved().pending_operational_bound_obligations()
        else {
            panic!("expected one fresh occurrence-bound provenance obligation");
        };
        assert!(originating_invocation.dispatch_arm.is_none());
    }

    #[test]
    fn prepared_pending_budget_accepts_exact_charge_and_rejects_one_less() {
        let exact = PreparedEa3cResolutionLimits {
            maximum_pending_obligations: 1,
            ..PreparedEa3cResolutionLimits::default()
        };
        assert!(resolve_ea3c_from_prepared_with_limits_for_test(prepared_open(), exact).is_ok());
        let one_less = PreparedEa3cResolutionLimits {
            maximum_pending_obligations: 0,
            ..PreparedEa3cResolutionLimits::default()
        };
        assert_eq!(
            resolve_ea3c_from_prepared_with_limits_for_test(prepared_open(), one_less).unwrap_err(),
            CallableResolutionError::PreparedResolutionBudgetExceeded {
                resource: PreparedEa3cResolutionResource::PendingObligations,
                budget: 0,
            }
        );
    }

    #[test]
    fn prepared_resolution_budgets_cover_exact_validation_and_aggregate_work() {
        let ready = resolve_ea3c_from_prepared(prepared_open()).unwrap();
        let pending = ready.resolved.pending_operational_bound_obligations.len();
        let validation_work = ready.prepared.source().module().definitions.len()
            + (ready.resolved.arena.len()
                + ready
                    .prepared
                    .source()
                    .callable_topology()
                    .call_sites()
                    .len())
                * pending;
        let aggregate_work = ready.resolved.arena.len()
            + ready.resolved.summaries.len()
            + ready.resolved.equation_sets.len()
            + pending;

        assert!(
            resolve_ea3c_from_prepared_with_limits_for_test(
                prepared_open(),
                PreparedEa3cResolutionLimits {
                    maximum_validation_work: validation_work,
                    maximum_aggregate_work: aggregate_work,
                    ..PreparedEa3cResolutionLimits::default()
                },
            )
            .is_ok()
        );
        assert_eq!(
            resolve_ea3c_from_prepared_with_limits_for_test(
                prepared_open(),
                PreparedEa3cResolutionLimits {
                    maximum_validation_work: validation_work - 1,
                    ..PreparedEa3cResolutionLimits::default()
                },
            )
            .unwrap_err(),
            CallableResolutionError::PreparedResolutionBudgetExceeded {
                resource: PreparedEa3cResolutionResource::ValidationWork,
                budget: validation_work - 1,
            }
        );
        assert_eq!(
            resolve_ea3c_from_prepared_with_limits_for_test(
                prepared_open(),
                PreparedEa3cResolutionLimits {
                    maximum_aggregate_work: aggregate_work - 1,
                    ..PreparedEa3cResolutionLimits::default()
                },
            )
            .unwrap_err(),
            CallableResolutionError::PreparedResolutionBudgetExceeded {
                resource: PreparedEa3cResolutionResource::AggregateWork,
                budget: aggregate_work - 1,
            }
        );
    }

    #[test]
    fn prepared_ready_validation_rejects_tampered_and_duplicate_obligations() {
        let mut tampered = resolve_ea3c_from_prepared(prepared_open()).unwrap();
        let PendingOperationalBoundObligation::OpenProtocolProvenance { claim_origin, .. } =
            &mut tampered.resolved.pending_operational_bound_obligations[0]
        else {
            panic!("expected open-protocol provenance");
        };
        *claim_origin = Box::from([0xff]);
        assert_eq!(
            validate_prepared_ea3c_ready(&tampered.prepared, &tampered.resolved, usize::MAX,)
                .unwrap_err(),
            CallableResolutionError::PendingOperationalBoundObligationMismatch
        );

        let mut duplicated = resolve_ea3c_from_prepared(prepared_open()).unwrap();
        let mut obligations = duplicated
            .resolved
            .pending_operational_bound_obligations
            .to_vec();
        obligations.push(obligations[0].clone());
        duplicated.resolved.pending_operational_bound_obligations = obligations.into_boxed_slice();
        assert_eq!(
            validate_prepared_ea3c_ready(&duplicated.prepared, &duplicated.resolved, usize::MAX,)
                .unwrap_err(),
            CallableResolutionError::DuplicatePendingOperationalBoundObligation
        );
    }

    #[test]
    fn prepared_complete_acyclic_candidate_is_checked_immediately() {
        let (module, _, _, protocol) = closed_indirect_fixture(false);
        let materialized = materialize_test_module(module);
        let canonical = materialized
            .callable_topology()
            .canonical_protocol_identity(protocol)
            .unwrap()
            .clone();
        let mut session = EffectAuditPreparationSession::begin(
            materialized,
            EffectAuditPreparationBudgets::default(),
        )
        .unwrap();
        session
            .bounds_builder()
            .insert_declared_contract(
                protocol,
                &canonical,
                &OperationalSummary::total_and_observation_free(),
            )
            .unwrap();
        let Ea3ResolutionOutcome::Complete(ready) = session.resolve().unwrap() else {
            panic!("ordinary closed indirect call must be control-free");
        };
        assert_eq!(ready.pending_obligation_counts(), (0, 0));
    }

    #[test]
    fn prepared_acyclic_bound_violation_rejects_publication() {
        let (module, _, _, protocol) = closed_indirect_fixture(true);
        let materialized = materialize_test_module(module);
        let canonical = materialized
            .callable_topology()
            .canonical_protocol_identity(protocol)
            .unwrap()
            .clone();
        let mut session = EffectAuditPreparationSession::begin(
            materialized,
            EffectAuditPreparationBudgets::default(),
        )
        .unwrap();
        session
            .bounds_builder()
            .insert_declared_contract(
                protocol,
                &canonical,
                &OperationalSummary::total_and_observation_free(),
            )
            .unwrap();
        assert!(matches!(
            session.resolve(),
            Err(
                crate::compiler::effect_preparation::EffectPreparationError::PreparedEa3cResolution(
                    _
                )
            )
        ));
    }

    #[test]
    fn closed_candidate_that_exceeds_protocol_bound_fails_closed() {
        let (module, helper, _, protocol) = closed_indirect_fixture(true);
        let mut bounds = ProtocolOperationalBounds::new();
        bounds.insert(pure_bound(protocol)).unwrap();
        assert_eq!(
            build(&module, &bounds).unwrap_err(),
            CallableResolutionError::CandidateOperationalBoundViolation {
                candidate: helper,
                protocol,
            }
        );
    }

    #[test]
    fn acyclic_chain_resolves_each_definition_once() {
        let mut graph = MonoCatGraph::new();
        let leaf = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let middle_call = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let outer_call = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(1),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let first = add_definition(&mut module, "chain.first", DefinitionKind::Function, leaf);
        let middle = add_definition(
            &mut module,
            "chain.middle",
            DefinitionKind::Function,
            middle_call,
        );
        let outer = add_definition(
            &mut module,
            "chain.outer",
            DefinitionKind::Function,
            outer_call,
        );
        let program = build(&module, &ProtocolOperationalBounds::new()).unwrap();
        assert!(program.summary_for_definition(first).is_some());
        assert!(program.summary_for_definition(middle).is_some());
        assert!(program.summary_for_definition(outer).is_some());
        assert_eq!(program.summaries.len(), 3);
    }

    #[test]
    fn definition_invocation_fails_closed_when_target_may_failure_index_is_missing() {
        let (module, callee, caller) = direct_fixture(false, false);
        let topology = build_topology_for_test(&module).unwrap();
        let structural = build_structural_program_for_test(&module, &topology).unwrap();
        let bounds = ProtocolOperationalBounds::new();
        let mut resolver = Resolver {
            module: &module,
            topology: &topology,
            structural: &structural,
            bounds: ResolverBounds::Legacy(&bounds),
            arena: PrimaryMap::new(),
            projected: SecondaryMap::new(),
            summaries: PrimaryMap::new(),
            by_definition: SecondaryMap::new(),
            states: SecondaryMap::new(),
            budget: MAX_RESOLVED_EXPRESSIONS,
            scc_authority: None,
            active_scc: None,
            equation_sets: PrimaryMap::new(),
            equation_set_by_scc: SecondaryMap::new(),
            internal_dependencies: Vec::new(),
            external_dependencies: Vec::new(),
            protocol_dependencies: Vec::new(),
            definition_may_failure_indexes: SecondaryMap::new(),
            pending_operational_bound_checks: Vec::new(),
            pending_operational_bound_obligations: Vec::new(),
            control_dependencies: Vec::new(),
            recursive_limits: RecursiveOperationalResolutionLimits::default(),
            recursive_reference_count: 0,
            equation_member_count: 0,
            deferred_candidate_contracts: Vec::new(),
            control: None,
        };
        resolver.resolve_definition(callee).unwrap();
        resolver.definition_may_failure_indexes[callee] = None;
        assert_eq!(
            resolver.resolve_definition(caller).unwrap_err(),
            CallableResolutionError::MissingDefinitionMayFailureIndex(callee)
        );
    }

    #[test]
    fn recursive_scc_is_not_guessed_before_equation_authority() {
        let mut graph = MonoCatGraph::new();
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let self_call = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        add_definition(
            &mut module,
            "recursive",
            DefinitionKind::Function,
            self_call,
        );
        let error = build(&module, &ProtocolOperationalBounds::new()).unwrap_err();
        assert!(matches!(
            error,
            CallableResolutionError::RecursiveResolutionDeferred { .. }
        ));
    }

    #[test]
    fn ea3a_rejects_traversal_and_iterate_until_their_control_contracts_land() {
        let mut traversal_graph = MonoCatGraph::new();
        let traversal = traversal_graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::OptionMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let mut traversal_module = MonoCatModule::new(traversal_graph);
        let owner = add_definition(
            &mut traversal_module,
            "traversal",
            DefinitionKind::Function,
            traversal,
        );
        let (protocol, i64_object) = declare_i64_protocol(&mut traversal_module, &[owner]);
        let callable = traversal_module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        let source = traversal_module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![callable, i64_object]));
        traversal_module.node_semantic_signatures[traversal] = Some(SemanticMorphismSignature {
            source,
            target: i64_object,
        });
        assert!(matches!(
            build(&traversal_module, &ProtocolOperationalBounds::new()),
            Err(CallableResolutionError::TraversalResolutionDeferred { .. })
        ));

        let mut iterate_graph = MonoCatGraph::new();
        let step = iterate_graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let iterate = iterate_graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components: 0,
            },
            SourceAnchor::Synthetic,
        );
        let mut iterate_module = MonoCatModule::new(iterate_graph);
        add_definition(
            &mut iterate_module,
            "iterate",
            DefinitionKind::Function,
            iterate,
        );
        assert!(matches!(
            build(&iterate_module, &ProtocolOperationalBounds::new()),
            Err(CallableResolutionError::IterateResolutionDeferred { .. })
        ));
    }

    #[test]
    fn resolution_budget_is_independent_and_transactional() {
        let (module, _, _) = direct_fixture(false, false);
        let topology = build_topology_for_test(&module).unwrap();
        let structural = build_structural_program_for_test(&module, &topology).unwrap();
        assert_eq!(
            resolve_program(
                &module,
                &topology,
                &structural,
                &ProtocolOperationalBounds::new(),
                0,
            )
            .unwrap_err(),
            CallableResolutionError::OperationalResolutionBudgetExceeded { budget: 0 }
        );
    }
}

#[cfg(test)]
mod recursive_tests {
    use super::*;
    use crate::compiler::callable_materialization::{
        CallableMaterialization, build_topology_for_test, publish_pretyped_fixture_for_effect_audit,
    };
    use crate::compiler::effect_audit::{
        RecoverableFailureIdentity, ResourceObservation, SemanticEffectIdentity,
    };
    use crate::compiler::effect_preparation::{
        Ea3ResolutionOutcome, EffectAuditPreparationBudgets, EffectAuditPreparationSession,
    };
    use crate::compiler::effect_scc::{
        build_authority_for_test, reverse_resolution_order_for_test,
        tamper_first_external_edge_kind_for_test, tamper_first_external_target_identity_for_test,
        tamper_first_internal_dispatch_arm_for_test, tamper_first_internal_edge_kind_for_test,
        tamper_first_internal_occurrence_for_test, tamper_first_internal_target_member_for_test,
        tamper_first_member_identity_for_test, tamper_first_open_dependency_kind_for_test,
    };
    use crate::compiler::effect_structure::build_structural_program_for_test;
    use crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
    };
    use crate::pcg::ids::{MonoCatId, SemanticObjectId};
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
    use crate::pcg::mono_cat_node::MonoCatNode;
    use crate::pcg::primitive::PrimitiveId;
    use crate::structure_graph::StructureGraph;
    use cranelift_entity::EntityRef;
    use smallvec::smallvec;

    fn add_definition(
        module: &mut MonoCatModule,
        name: &str,
        kind: DefinitionKind,
        root: MonoCatId,
    ) -> DefId {
        module.definitions.push(MonoCatDefinition {
            name: name.into(),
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

    fn resolve(
        module: &MonoCatModule,
        bounds: &ProtocolOperationalBounds,
    ) -> Result<RecursivelyResolvedOperationalProgram, CallableResolutionError> {
        resolve_with_limits(
            module,
            bounds,
            RecursiveOperationalResolutionLimits::default(),
        )
    }

    fn resolve_with_limits(
        module: &MonoCatModule,
        bounds: &ProtocolOperationalBounds,
        limits: RecursiveOperationalResolutionLimits,
    ) -> Result<RecursivelyResolvedOperationalProgram, CallableResolutionError> {
        let topology = build_topology_for_test(module).unwrap();
        let structural = build_structural_program_for_test(module, &topology).unwrap();
        let authority = build_authority_for_test(module, &topology).unwrap();
        resolve_recursive_program(module, &topology, &structural, bounds, authority, limits)
    }

    fn resolve_with_authority(
        module: &MonoCatModule,
        bounds: &ProtocolOperationalBounds,
        authority: CanonicalSccOperationalAuthority,
    ) -> Result<RecursivelyResolvedOperationalProgram, CallableResolutionError> {
        let topology = build_topology_for_test(module).unwrap();
        let structural = build_structural_program_for_test(module, &topology).unwrap();
        resolve_recursive_program(
            module,
            &topology,
            &structural,
            bounds,
            authority,
            RecursiveOperationalResolutionLimits::default(),
        )
    }

    pub(super) fn self_recursive(
        prefix: Option<PrimitiveId>,
        duplicate_call: bool,
        noise: usize,
    ) -> (MonoCatModule, DefId) {
        let mut graph = MonoCatGraph::new();
        for _ in 0..noise {
            graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        }
        let tail = graph.add_node(
            MonoCatNode::CatTailRec {
                func: DefId::new(0),
            },
            SourceAnchor::Synthetic,
        );
        let tail = if duplicate_call {
            graph.add_node(
                MonoCatNode::CatFanout {
                    left: tail,
                    right: tail,
                },
                SourceAnchor::Synthetic,
            )
        } else {
            tail
        };
        let root = if let Some(primitive) = prefix {
            let local = graph.add_node(
                MonoCatNode::CatPrimitive {
                    primitive,
                    arity: primitive.semantic_arity(),
                },
                SourceAnchor::Synthetic,
            );
            graph.add_node(
                MonoCatNode::CatCompose {
                    outer: tail,
                    inner: local,
                },
                SourceAnchor::Synthetic,
            )
        } else {
            tail
        };
        let mut module = MonoCatModule::new(graph);
        let definition = add_definition(
            &mut module,
            "ea3c.recursive.self",
            DefinitionKind::Function,
            root,
        );
        (module, definition)
    }

    pub(super) fn mutual_recursive(
        first_prefix: Option<PrimitiveId>,
        second_prefix: Option<PrimitiveId>,
        noise: usize,
    ) -> (MonoCatModule, DefId, DefId) {
        let mut graph = MonoCatGraph::new();
        for _ in 0..noise {
            graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        }
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let first_call = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(1),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let second_call = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let mut with_prefix = |call, prefix| {
            if let Some(primitive) = prefix {
                let local = graph.add_node(
                    MonoCatNode::CatPrimitive {
                        primitive,
                        arity: primitive.semantic_arity(),
                    },
                    SourceAnchor::Synthetic,
                );
                graph.add_node(
                    MonoCatNode::CatCompose {
                        outer: call,
                        inner: local,
                    },
                    SourceAnchor::Synthetic,
                )
            } else {
                call
            }
        };
        let first_root = with_prefix(first_call, first_prefix);
        let second_root = with_prefix(second_call, second_prefix);
        let mut module = MonoCatModule::new(graph);
        let first = add_definition(
            &mut module,
            "ea3c.mutual.first",
            DefinitionKind::Function,
            first_root,
        );
        let second = add_definition(
            &mut module,
            "ea3c.mutual.second",
            DefinitionKind::Function,
            second_root,
        );
        (module, first, second)
    }

    fn recursive_with_external() -> (MonoCatModule, DefId, DefId) {
        let mut graph = MonoCatGraph::new();
        let callee_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let external = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let tail = graph.add_node(
            MonoCatNode::CatTailRec {
                func: DefId::new(1),
            },
            SourceAnchor::Synthetic,
        );
        let owner_root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: tail,
                inner: external,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let callee = add_definition(
            &mut module,
            "ea3c.external.callee",
            DefinitionKind::Function,
            callee_root,
        );
        let owner = add_definition(
            &mut module,
            "ea3c.external.recursive",
            DefinitionKind::Function,
            owner_root,
        );
        (module, callee, owner)
    }

    fn open_recursive(
        prefix: Option<PrimitiveId>,
    ) -> (MonoCatModule, DefId, CallableEntrySignatureId) {
        let mut graph = MonoCatGraph::new();
        let closure = graph.add_node(
            MonoCatNode::CatConstant("ea3c.opaque.callback".into()),
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let eval = graph.add_node(
            MonoCatNode::CatEval {
                closure,
                arguments: smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let prefix = if let Some(primitive) = prefix {
            let local = graph.add_node(
                MonoCatNode::CatPrimitive {
                    primitive,
                    arity: primitive.semantic_arity(),
                },
                SourceAnchor::Synthetic,
            );
            graph.add_node(
                MonoCatNode::CatCompose {
                    outer: eval,
                    inner: local,
                },
                SourceAnchor::Synthetic,
            )
        } else {
            eval
        };
        let tail = graph.add_node(
            MonoCatNode::CatTailRec {
                func: DefId::new(0),
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: tail,
                inner: prefix,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(
            &mut module,
            "ea3c.open.recursive",
            DefinitionKind::Function,
            root,
        );
        let (protocol, object) = declare_i64_protocol(&mut module, &[owner]);
        annotate_callable(&mut module, closure, protocol, object);
        (module, owner, protocol)
    }

    fn closed_candidate_cycle() -> (MonoCatModule, DefId, DefId) {
        let mut graph = MonoCatGraph::new();
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let callback_root = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(1),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let closure = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let owner_root = graph.add_node(
            MonoCatNode::CatEval {
                closure,
                arguments: smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let callback = add_definition(
            &mut module,
            "ea3c.closed.callback",
            DefinitionKind::Closure,
            callback_root,
        );
        let owner = add_definition(
            &mut module,
            "ea3c.closed.owner",
            DefinitionKind::Function,
            owner_root,
        );
        let (protocol, object) = declare_i64_protocol(&mut module, &[callback, owner]);
        annotate_callable(&mut module, closure, protocol, object);
        (module, callback, owner)
    }

    fn chain_three() -> (MonoCatModule, DefId, DefId, DefId) {
        let mut graph = MonoCatGraph::new();
        let leaf = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let middle_root = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let outer_root = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(1),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let first = add_definition(&mut module, "ea3c.chain.s1", DefinitionKind::Function, leaf);
        let second = add_definition(
            &mut module,
            "ea3c.chain.s2",
            DefinitionKind::Function,
            middle_root,
        );
        let third = add_definition(
            &mut module,
            "ea3c.chain.s3",
            DefinitionKind::Function,
            outer_root,
        );
        (module, first, second, third)
    }

    fn recursive_failure_through_wrappers() -> (MonoCatModule, Box<[DefId]>, DefId, DefId) {
        let mut graph = MonoCatGraph::new();
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let call_b = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(1),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let call_a = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let checked = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64AddChecked,
                arity: PrimitiveId::I64AddChecked.semantic_arity(),
            },
            SourceAnchor::Synthetic,
        );
        let b_root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: call_a,
                inner: checked,
            },
            SourceAnchor::Synthetic,
        );
        let w1_root = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let w2_root = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(2),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let w3_root = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(3),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let call_w3 = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(4),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let tail = graph.add_node(
            MonoCatNode::CatTailRec {
                func: DefId::new(5),
            },
            SourceAnchor::Synthetic,
        );
        let d_root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: tail,
                inner: call_w3,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let a = add_definition(&mut module, "ea3c.wrap.a", DefinitionKind::Function, call_b);
        let b = add_definition(&mut module, "ea3c.wrap.b", DefinitionKind::Function, b_root);
        let w1 = add_definition(
            &mut module,
            "ea3c.wrap.w1",
            DefinitionKind::Function,
            w1_root,
        );
        let w2 = add_definition(
            &mut module,
            "ea3c.wrap.w2",
            DefinitionKind::Function,
            w2_root,
        );
        let w3 = add_definition(
            &mut module,
            "ea3c.wrap.w3",
            DefinitionKind::Function,
            w3_root,
        );
        let d = add_definition(&mut module, "ea3c.wrap.d", DefinitionKind::Function, d_root);
        (module, Box::new([a, b, w1, w2, w3, d]), w1, d)
    }

    fn recursive_candidate_with_other_member_failure()
    -> (MonoCatModule, DefId, CallableEntrySignatureId) {
        let mut graph = MonoCatGraph::new();
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let callback_root = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(1),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let closure = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let eval = graph.add_node(
            MonoCatNode::CatEval {
                closure,
                arguments: smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let checked = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64AddChecked,
                arity: PrimitiveId::I64AddChecked.semantic_arity(),
            },
            SourceAnchor::Synthetic,
        );
        let owner_root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: eval,
                inner: checked,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let callback = add_definition(
            &mut module,
            "ea3c.bound.callback",
            DefinitionKind::Closure,
            callback_root,
        );
        let owner = add_definition(
            &mut module,
            "ea3c.bound.owner",
            DefinitionKind::Function,
            owner_root,
        );
        let (protocol, object) = declare_i64_protocol(&mut module, &[callback, owner]);
        annotate_callable(&mut module, closure, protocol, object);
        (module, callback, protocol)
    }

    fn recursive_nodes(
        program: &RecursivelyResolvedOperationalProgram,
        root: ResolvedOperationalExprId,
        output: &mut Vec<(OperationalSccId, u32, InvocationRegionIdentity)>,
    ) {
        match program.expression(root).unwrap() {
            ResolvedOperationalExprNode::Local { .. }
            | ResolvedOperationalExprNode::Invocation { .. }
            | ResolvedOperationalExprNode::Control { .. } => {}
            ResolvedOperationalExprNode::Seq(children) => {
                for child in children.iter().copied() {
                    recursive_nodes(program, child, output);
                }
            }
            ResolvedOperationalExprNode::Choice { arms, .. } => {
                for arm in arms {
                    recursive_nodes(program, arm.body, output);
                }
            }
            ResolvedOperationalExprNode::RecursiveMemberInvocation {
                scc,
                target_member,
                invocation,
            } => output.push((*scc, *target_member, invocation.clone())),
        }
    }

    fn definition_invocations(
        program: &RecursivelyResolvedOperationalProgram,
        root: ResolvedOperationalExprId,
        output: &mut Vec<DefinitionOperationalSummaryId>,
    ) {
        match program.expression(root).unwrap() {
            ResolvedOperationalExprNode::Local { .. }
            | ResolvedOperationalExprNode::RecursiveMemberInvocation { .. }
            | ResolvedOperationalExprNode::Control { .. } => {}
            ResolvedOperationalExprNode::Seq(children) => {
                for child in children.iter().copied() {
                    definition_invocations(program, child, output);
                }
            }
            ResolvedOperationalExprNode::Choice { arms, .. } => {
                for arm in arms {
                    definition_invocations(program, arm.body, output);
                }
            }
            ResolvedOperationalExprNode::Invocation {
                target: ResolvedInvocationTarget::Definition(summary),
                ..
            } => output.push(*summary),
            ResolvedOperationalExprNode::Invocation { .. } => {}
        }
    }

    fn summary_root(
        program: &RecursivelyResolvedOperationalProgram,
        definition: DefId,
    ) -> ResolvedOperationalExprId {
        let (summary, _) = program.summary_for_definition(definition).unwrap();
        program.summary_root(summary).unwrap()
    }

    #[test]
    fn ea3c_direct_self_recursion_is_one_finite_equation() {
        let (module, definition) = self_recursive(None, false, 0);
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        let scc = program
            .scc_authority()
            .unwrap()
            .for_definition(definition)
            .unwrap();
        let (_, equations) = program.equation_set_for_scc(scc).unwrap();
        assert_eq!(equations.members.len(), 1);
        let mut recursive = Vec::new();
        recursive_nodes(&program, equations.members[0].root, &mut recursive);
        assert_eq!(recursive.len(), 1);
        assert_eq!(recursive[0].1, 0);
    }

    #[test]
    fn ea3c_public_entry_returns_only_the_ready_typestate() {
        let mut graph = MonoCatGraph::new();
        let condition = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::BoolNot,
                arity: 1,
            },
            SourceAnchor::Synthetic,
        );
        let recursive = graph.add_node(
            MonoCatNode::CatTailRec {
                func: DefId::new(0),
            },
            SourceAnchor::Synthetic,
        );
        let completed = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::BoolNot,
                arity: 1,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatIf {
                cond: condition,
                then_branch: recursive,
                else_branch: completed,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let definition = add_definition(
            &mut module,
            "ea3c.public.derived.recursive",
            DefinitionKind::Function,
            root,
        );
        let erased = EvidenceErasedMonoCatProgram::validate(
            crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram::from_parts(
                module,
                StructureGraph::new(),
            ),
        )
        .unwrap();
        let typed = crate::compiler::semantic_signature::derive(erased).unwrap();
        let materialized = CallableMaterialization::run(typed).unwrap();
        let ready =
            RecursiveCallableResolution::resolve(&materialized, &ProtocolOperationalBounds::new())
                .unwrap();
        let resolved = ready.resolved();
        assert!(ready.scc_authority().for_definition(definition).is_some());
        assert!(resolved.summary_for_definition(definition).is_some());
        assert!(resolved.definition_may_failure_index(definition).is_some());
    }

    #[test]
    fn ea3c_mutual_recursion_has_two_member_equations() {
        let (module, first, second) = mutual_recursive(None, None, 0);
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        let first_scc = program
            .scc_authority()
            .unwrap()
            .for_definition(first)
            .unwrap();
        assert_eq!(
            Some(first_scc),
            program.scc_authority().unwrap().for_definition(second)
        );
        assert_eq!(
            program
                .equation_set_for_scc(first_scc)
                .unwrap()
                .1
                .members
                .len(),
            2
        );
    }

    #[test]
    fn ea3c_recursive_body_is_not_cloned_or_expanded() {
        let (module, definition) = self_recursive(None, false, 0);
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        assert!(program.expression_count() < 8);
        let mut recursive = Vec::new();
        recursive_nodes(&program, summary_root(&program, definition), &mut recursive);
        assert_eq!(recursive.len(), 1);
    }

    #[test]
    fn ea3c_member_order_is_independent_of_graph_arena_noise() {
        let (first, _, _) = mutual_recursive(None, None, 0);
        let (second, _, _) = mutual_recursive(None, None, 9);
        let first = resolve(&first, &ProtocolOperationalBounds::new()).unwrap();
        let second = resolve(&second, &ProtocolOperationalBounds::new()).unwrap();
        let first_equations = first.equation_sets.values().next().unwrap();
        let second_equations = second.equation_sets.values().next().unwrap();
        assert_eq!(
            first_equations
                .members
                .iter()
                .map(|member| &member.definition)
                .collect::<Vec<_>>(),
            second_equations
                .members
                .iter()
                .map(|member| &member.definition)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn ea3c_pure_self_recursion_is_general_recursive_without_failures() {
        let (module, definition) = self_recursive(None, false, 0);
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        let (_, summary) = program.summary_for_definition(definition).unwrap();
        assert_eq!(
            summary.operational.failure.totality,
            Totality::GeneralRecursive
        );
        let index = program.definition_may_failure_index(definition).unwrap();
        assert!(index.known_cases.is_empty());
        assert!(!index.contains_unknown);
    }

    #[test]
    fn ea3c_checked_add_before_recursion_preserves_overflow() {
        let (module, definition) = self_recursive(Some(PrimitiveId::I64AddChecked), false, 0);
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        let (_, summary) = program.summary_for_definition(definition).unwrap();
        assert_eq!(
            summary.operational.failure.totality,
            Totality::GeneralRecursive
        );
        assert_eq!(
            program
                .definition_may_failure_index(definition)
                .unwrap()
                .known_cases
                .as_ref(),
            [RecoverableFailureIdentity::IntegerOverflow]
        );
    }

    #[test]
    fn ea3c_recursive_division_preserves_prioritized_failure_cases() {
        let (module, definition) = self_recursive(Some(PrimitiveId::I64DivChecked), false, 0);
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        assert_eq!(
            program
                .definition_may_failure_index(definition)
                .unwrap()
                .known_cases
                .as_ref(),
            [
                RecoverableFailureIdentity::IntegerOverflow,
                RecoverableFailureIdentity::IntegerDivisionByZero,
            ]
        );
        let (_, summary) = program.summary_for_definition(definition).unwrap();
        let OrderedFailureExpr::Seq(parts) = &summary.operational.failure.ordered_failures else {
            panic!("checked division followed by recursion must remain ordered");
        };
        assert_eq!(
            parts.first(),
            Some(&OrderedFailureExpr::PrioritizedCases(Box::new([
                RecoverableFailureIdentity::IntegerDivisionByZero,
                RecoverableFailureIdentity::IntegerOverflow,
            ])))
        );
        assert!(matches!(
            parts.get(1),
            Some(OrderedFailureExpr::RecursiveScc { .. })
        ));
    }

    #[test]
    fn ea3c_failure_projection_retains_recursive_equation_authority() {
        let (module, definition) = self_recursive(Some(PrimitiveId::I64AddChecked), false, 0);
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        let (_, summary) = program.summary_for_definition(definition).unwrap();
        let OrderedFailureExpr::Seq(parts) = &summary.operational.failure.ordered_failures else {
            panic!("recursive checked failure must remain an ordered equation projection");
        };
        assert!(
            parts
                .iter()
                .any(|part| matches!(part, OrderedFailureExpr::RecursiveScc { .. }))
        );
    }

    #[test]
    fn ea3c_open_unknown_keeps_known_failure_index() {
        let (module, definition, _) = open_recursive(Some(PrimitiveId::I64AddChecked));
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        let index = program.definition_may_failure_index(definition).unwrap();
        assert_eq!(
            index.known_cases.as_ref(),
            [RecoverableFailureIdentity::IntegerOverflow]
        );
        assert!(index.contains_unknown);
        assert_eq!(
            program
                .summary_for_definition(definition)
                .unwrap()
                .1
                .operational
                .failure
                .totality,
            Totality::Unknown
        );
    }

    #[test]
    fn ea3c_may_failure_index_crosses_arbitrary_acyclic_wrappers() {
        let (module, definitions, first_wrapper, outer_recursive) =
            recursive_failure_through_wrappers();
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        for definition in definitions.iter().copied() {
            let index = program.definition_may_failure_index(definition).unwrap();
            assert_eq!(
                index.known_cases.as_ref(),
                [RecoverableFailureIdentity::IntegerOverflow]
            );
            assert!(!index.contains_unknown);
        }
        assert!(matches!(
            program
                .summary_for_definition(first_wrapper)
                .unwrap()
                .1
                .body,
            DefinitionOperationalBody::Acyclic { .. }
        ));
        for wrapper in definitions[2..5].iter().copied() {
            assert!(matches!(
                program
                    .summary_for_definition(wrapper)
                    .unwrap()
                    .1
                    .projection_completeness,
                OperationalProjectionCompleteness::RecursiveEquationBacked { .. }
            ));
        }
        assert!(matches!(
            program
                .summary_for_definition(outer_recursive)
                .unwrap()
                .1
                .body,
            DefinitionOperationalBody::RecursiveEntry { .. }
        ));
    }

    #[test]
    fn ea3c_recursive_candidate_exact_bound_is_deferred_to_equation_authority() {
        let (module, callback, protocol) = recursive_candidate_with_other_member_failure();
        let topology = build_topology_for_test(&module).unwrap();
        let structural = build_structural_program_for_test(&module, &topology).unwrap();
        let authority = build_authority_for_test(&module, &topology).unwrap();
        let scc = authority.for_definition(callback).unwrap();
        let fingerprint = authority.record(scc).unwrap().fingerprint;
        let marker_only_bound = OperationalSummary {
            effects: SemanticEffectExpr::RecursiveScc {
                scc: fingerprint,
                body: Box::new(SemanticEffectExpr::Empty),
            },
            failure: FailureAndTotalitySummary {
                totality: Totality::GeneralRecursive,
                ordered_failures: OrderedFailureExpr::RecursiveScc {
                    scc: fingerprint,
                    body: Box::new(OrderedFailureExpr::Empty),
                },
            },
            resources: ResourceObservationExpr::RecursiveScc {
                scc: fingerprint,
                body: Box::new(ResourceObservationExpr::Empty),
            },
        };
        let mut bounds = ProtocolOperationalBounds::new();
        let bound = bounds
            .insert(ProtocolOperationalBound {
                protocol,
                maximum: marker_only_bound,
            })
            .unwrap();
        let program = resolve_recursive_program(
            &module,
            &topology,
            &structural,
            &bounds,
            authority,
            RecursiveOperationalResolutionLimits::default(),
        )
        .unwrap();
        let pending = program.pending_operational_bound_checks();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].bound, bound);
        assert_eq!(
            pending[0].candidate,
            topology
                .canonical_definition_identity(callback)
                .unwrap()
                .clone()
        );
        assert!(!pending[0].required_equation_entries.is_empty());
        assert_eq!(
            program
                .definition_may_failure_index(callback)
                .unwrap()
                .known_cases
                .as_ref(),
            [RecoverableFailureIdentity::IntegerOverflow]
        );
    }

    #[test]
    fn prepared_recursive_candidate_binds_current_equation_and_occurrence() {
        let (module, callback, protocol) = recursive_candidate_with_other_member_failure();
        let materialized = publish_pretyped_fixture_for_effect_audit(module).unwrap();
        let canonical = materialized
            .callable_topology()
            .canonical_protocol_identity(protocol)
            .unwrap()
            .clone();
        let expected_candidate = materialized
            .callable_topology()
            .canonical_definition_identity(callback)
            .unwrap()
            .clone();
        let mut session = EffectAuditPreparationSession::begin(
            materialized,
            EffectAuditPreparationBudgets::default(),
        )
        .unwrap();
        session
            .bounds_builder()
            .insert_declared_contract(
                protocol,
                &canonical,
                &OperationalSummary::total_and_observation_free(),
            )
            .unwrap();
        let Ea3ResolutionOutcome::Complete(ready) = session.resolve().unwrap() else {
            panic!("closed recursive candidate remains on the control-free route");
        };
        assert_eq!(ready.pending_obligation_counts(), (1, 0));
        let [
            PendingOperationalBoundObligation::KnownCandidateConformance {
                candidate,
                candidate_summary,
                required_equation_entries,
                originating_invocation,
                ..
            },
        ] = ready.resolved().pending_operational_bound_obligations()
        else {
            panic!("expected one current-artifact candidate obligation");
        };
        assert_eq!(candidate, &expected_candidate);
        assert_eq!(
            ready
                .resolved()
                .summary(*candidate_summary)
                .unwrap()
                .identity,
            expected_candidate
        );
        assert!(!required_equation_entries.is_empty());
        assert!(originating_invocation.dispatch_arm.is_some());
    }

    #[test]
    fn ea3c_maximal_unknown_bound_needs_no_recursive_exactness_claim() {
        let (module, _, protocol) = recursive_candidate_with_other_member_failure();
        let mut bounds = ProtocolOperationalBounds::new();
        bounds
            .insert(ProtocolOperationalBound {
                protocol,
                maximum: unknown_summary(),
            })
            .unwrap();
        let program = resolve(&module, &bounds).unwrap();
        assert!(program.pending_operational_bound_checks().is_empty());
    }

    #[test]
    fn ea3c_synthetic_effect_prefix_stays_before_recursion() {
        let prefix = OperationalSummary {
            effects: SemanticEffectExpr::Event(SemanticEffectIdentity::StandardOutputWrite),
            ..OperationalSummary::total_and_observation_free()
        };
        let recursive = OperationalSummary {
            effects: SemanticEffectExpr::RecursiveScc {
                scc: crate::compiler::effect_audit::OperationalSccFingerprint([0xEA3C; 4]),
                body: Box::new(SemanticEffectExpr::Empty),
            },
            failure: FailureAndTotalitySummary {
                totality: Totality::GeneralRecursive,
                ordered_failures: OrderedFailureExpr::Empty,
            },
            resources: ResourceObservationExpr::Empty,
        };
        assert_eq!(
            sequence_summaries(&[prefix, recursive]).effects,
            SemanticEffectExpr::Seq(Box::new([
                SemanticEffectExpr::Event(SemanticEffectIdentity::StandardOutputWrite),
                SemanticEffectExpr::RecursiveScc {
                    scc: crate::compiler::effect_audit::OperationalSccFingerprint([0xEA3C; 4]),
                    body: Box::new(SemanticEffectExpr::Empty),
                },
            ]))
        );
    }

    #[test]
    fn ea3c_callable_environment_resource_prefix_stays_visible() {
        let resource = OperationalSummary {
            resources: ResourceObservationExpr::Observe(
                ResourceObservation::CallableEnvironmentConstruction { capture_count: 1 },
            ),
            ..OperationalSummary::total_and_observation_free()
        };
        let recursive = OperationalSummary {
            resources: ResourceObservationExpr::RecursiveScc {
                scc: crate::compiler::effect_audit::OperationalSccFingerprint([0xEA3C; 4]),
                body: Box::new(ResourceObservationExpr::Empty),
            },
            failure: FailureAndTotalitySummary {
                totality: Totality::GeneralRecursive,
                ordered_failures: OrderedFailureExpr::Empty,
            },
            effects: SemanticEffectExpr::Empty,
        };
        let summary = sequence_summaries(&[resource, recursive]);
        assert_eq!(summary.failure.totality, Totality::GeneralRecursive);
        assert!(matches!(summary.resources, ResourceObservationExpr::Seq(_)));
    }

    #[test]
    fn ea3c_resources_do_not_imply_termination_or_publication() {
        let summary = OperationalSummary {
            resources: ResourceObservationExpr::Observe(
                ResourceObservation::CallableEnvironmentConstruction { capture_count: 2 },
            ),
            failure: FailureAndTotalitySummary {
                totality: Totality::GeneralRecursive,
                ordered_failures: OrderedFailureExpr::Empty,
            },
            effects: SemanticEffectExpr::Empty,
        };
        assert_eq!(summary.failure.totality, Totality::GeneralRecursive);
        assert!(!matches!(
            summary.resources,
            ResourceObservationExpr::Observe(ResourceObservation::ResultPublication)
        ));
    }

    #[test]
    fn ea3c_recursive_current_targets_the_reserved_member() {
        let (module, definition) = self_recursive(None, false, 0);
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        let mut recursive = Vec::new();
        recursive_nodes(&program, summary_root(&program, definition), &mut recursive);
        assert_eq!(recursive[0].1, 0);
    }

    #[test]
    fn ea3c_closed_internal_candidate_is_a_recursive_choice_arm() {
        let (module, callback, owner) = closed_candidate_cycle();
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        let root = summary_root(&program, owner);
        let ResolvedOperationalExprNode::Seq(parts) = program.expression(root).unwrap() else {
            panic!("eval structure must preserve closure/argument/call sequence");
        };
        assert!(parts.iter().any(|part| matches!(
            program.expression(*part),
            Some(ResolvedOperationalExprNode::Choice { arms, .. })
                if arms.iter().any(|arm| matches!(
                    program.expression(arm.body),
                    Some(ResolvedOperationalExprNode::RecursiveMemberInvocation { .. })
                ))
        )));
        assert_eq!(
            program.scc_authority().unwrap().for_definition(callback),
            program.scc_authority().unwrap().for_definition(owner)
        );
    }

    #[test]
    fn ea3c_external_call_uses_one_shared_completed_summary() {
        let (module, callee, owner) = recursive_with_external();
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        let (callee_summary, _) = program.summary_for_definition(callee).unwrap();
        assert_eq!(program.external_dependencies().len(), 1);
        assert_eq!(
            program.external_dependencies()[0].target_summary,
            callee_summary
        );
        assert_eq!(program.external_dependencies()[0].source_member, 0);
        assert!(program.summary_for_definition(owner).is_some());
    }

    #[test]
    fn ea3c_heterogeneous_choice_arms_share_one_dispatch_region() {
        let mut arena: PrimaryMap<ResolvedOperationalExprId, ResolvedOperationalExprNode> =
            PrimaryMap::new();
        let recursive = arena.push(ResolvedOperationalExprNode::RecursiveMemberInvocation {
            scc: OperationalSccId::new(0),
            target_member: 1,
            invocation: InvocationRegionIdentity {
                caller_definition: DefId::new(0),
                call_occurrence_path: Box::new([2]),
                dispatch_arm: Some(0),
            },
        });
        let external = arena.push(ResolvedOperationalExprNode::Invocation {
            invocation: InvocationRegionIdentity {
                caller_definition: DefId::new(0),
                call_occurrence_path: Box::new([2]),
                dispatch_arm: Some(1),
            },
            target: ResolvedInvocationTarget::Definition(DefinitionOperationalSummaryId::new(0)),
        });
        let arms = [recursive, external];
        assert!(matches!(
            arena[arms[0]],
            ResolvedOperationalExprNode::RecursiveMemberInvocation { .. }
        ));
        assert!(matches!(
            arena[arms[1]],
            ResolvedOperationalExprNode::Invocation { .. }
        ));
    }

    #[test]
    fn ea3c_two_recursive_occurrences_keep_distinct_scopes() {
        let (module, definition) = self_recursive(None, true, 0);
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        let mut recursive = Vec::new();
        recursive_nodes(&program, summary_root(&program, definition), &mut recursive);
        assert_eq!(recursive.len(), 2);
        assert_ne!(recursive[0].2, recursive[1].2);
        assert_eq!(recursive[0].2.call_occurrence_path.as_ref(), [0]);
        assert_eq!(recursive[1].2.call_occurrence_path.as_ref(), [1]);
    }

    #[test]
    fn ea3c_recursive_scc_records_exact_direct_external_dependency() {
        let (module, callee, _) = recursive_with_external();
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        assert_eq!(program.external_dependencies().len(), 1);
        assert_eq!(
            &program.external_dependencies()[0].target_identity,
            program
                .scc_authority()
                .unwrap()
                .record(
                    program
                        .scc_authority()
                        .unwrap()
                        .for_definition(callee)
                        .unwrap()
                )
                .unwrap()
                .members
                .first()
                .map(|member| &member.definition)
                .unwrap()
        );
    }

    #[test]
    fn ea3c_acyclic_caller_enters_exact_recursive_member_summary() {
        let (mut module, recursive) = self_recursive(None, false, 0);
        let argument = module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let call = module.graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: recursive,
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let caller = add_definition(
            &mut module,
            "ea3c.external.entry",
            DefinitionKind::Function,
            call,
        );
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        let (recursive_summary, recursive_record) =
            program.summary_for_definition(recursive).unwrap();
        assert!(matches!(
            recursive_record.body,
            DefinitionOperationalBody::RecursiveEntry {
                entry_member: 0,
                ..
            }
        ));
        let root = summary_root(&program, caller);
        let mut calls = Vec::new();
        definition_invocations(&program, root, &mut calls);
        assert!(calls.contains(&recursive_summary));
    }

    #[test]
    fn ea3c_external_target_identity_change_changes_manifest_authority() {
        let (first_module, _, _) = recursive_with_external();
        let mut second_module = first_module.clone();
        second_module.definitions[DefId::new(0)].name = "ea3c.external.changed".into();
        let first = resolve(&first_module, &ProtocolOperationalBounds::new()).unwrap();
        let second = resolve(&second_module, &ProtocolOperationalBounds::new()).unwrap();
        assert_ne!(
            first.external_dependencies()[0].target_identity,
            second.external_dependencies()[0].target_identity
        );
    }

    #[test]
    fn ea3c_rejects_non_callee_first_resolution_order() {
        let (module, _, _) = recursive_with_external();
        let topology = build_topology_for_test(&module).unwrap();
        let mut authority = build_authority_for_test(&module, &topology).unwrap();
        reverse_resolution_order_for_test(&mut authority);
        assert!(matches!(
            resolve_with_authority(&module, &ProtocolOperationalBounds::new(), authority),
            Err(CallableResolutionError::SccResolutionOrderViolation { .. })
        ));
    }

    #[test]
    fn ea3c_bounded_open_call_records_exact_bound_dependency() {
        let (module, definition, protocol) = open_recursive(None);
        let mut bounds = ProtocolOperationalBounds::new();
        let bound = bounds
            .insert(ProtocolOperationalBound {
                protocol,
                maximum: OperationalSummary::total_and_observation_free(),
            })
            .unwrap();
        let program = resolve(&module, &bounds).unwrap();
        assert_eq!(program.protocol_dependencies().len(), 1);
        assert_eq!(program.protocol_dependencies()[0].bound, Some(bound));
        assert_eq!(
            program
                .summary_for_definition(definition)
                .unwrap()
                .1
                .operational
                .failure
                .totality,
            Totality::GeneralRecursive
        );
    }

    #[test]
    fn ea3c_unbounded_open_call_is_conservative_unknown() {
        let (module, definition, protocol) = open_recursive(None);
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        assert_eq!(program.protocol_dependencies().len(), 1);
        assert_eq!(program.protocol_dependencies()[0].bound, None);
        assert!(
            program
                .definition_may_failure_index(definition)
                .unwrap()
                .contains_unknown
        );
        assert!(matches!(
            program.expression(summary_root(&program, definition)),
            Some(ResolvedOperationalExprNode::Seq(_))
        ));
        assert!(program.protocol_dependencies().iter().all(|dependency| {
            dependency.protocol
                == program
                    .scc_authority()
                    .unwrap()
                    .record(
                        program
                            .scc_authority()
                            .unwrap()
                            .for_definition(definition)
                            .unwrap(),
                    )
                    .unwrap()
                    .open_dependencies[0]
                    .protocol
        }));
        let _ = protocol;
    }

    #[test]
    fn ea3c_open_call_creates_no_fake_member_or_scc() {
        let (module, definition, _) = open_recursive(None);
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        assert_eq!(program.scc_authority().unwrap().records().len(), 1);
        let scc = program
            .scc_authority()
            .unwrap()
            .for_definition(definition)
            .unwrap();
        assert_eq!(
            program
                .scc_authority()
                .unwrap()
                .record(scc)
                .unwrap()
                .members
                .len(),
            1
        );
    }

    #[test]
    fn ea3c_member_failure_aborts_without_publishing_a_program() {
        let mut graph = MonoCatGraph::new();
        let tail = graph.add_node(
            MonoCatNode::CatTailRec {
                func: DefId::new(0),
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::OptionMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: tail,
                inner: traversal,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(&mut module, "ea3c.abort", DefinitionKind::Function, root);
        let (protocol, object) = declare_i64_protocol(&mut module, &[owner]);
        let callable = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        let source = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![callable, object]));
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: source,
            codomain: object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.node_semantic_signatures[traversal] = Some(SemanticMorphismSignature {
            source,
            target: object,
        });
        assert!(matches!(
            resolve(&module, &ProtocolOperationalBounds::new()),
            Err(CallableResolutionError::TraversalResolutionDeferred { .. })
        ));
    }

    #[test]
    fn ea3c_recursive_reference_budget_fails_analysis_only() {
        let (module, _) = self_recursive(None, false, 0);
        let limits = RecursiveOperationalResolutionLimits {
            maximum_recursive_references: 0,
            ..RecursiveOperationalResolutionLimits::default()
        };
        assert_eq!(
            resolve_with_limits(&module, &ProtocolOperationalBounds::new(), limits).unwrap_err(),
            CallableResolutionError::RecursiveOperationalResolutionBudgetExceeded {
                resource: RecursiveOperationalResolutionResource::RecursiveReferences,
                budget: 0,
            }
        );
    }

    #[test]
    fn ea3c_tampered_scc_membership_is_rejected() {
        let (module, definition) = self_recursive(None, false, 0);
        let topology = build_topology_for_test(&module).unwrap();
        let mut authority = build_authority_for_test(&module, &topology).unwrap();
        let scc = authority.for_definition(definition).unwrap();
        tamper_first_member_identity_for_test(&mut authority, scc);
        assert!(matches!(
            resolve_with_authority(&module, &ProtocolOperationalBounds::new(), authority),
            Err(CallableResolutionError::SccMemberDefinitionMismatch(_))
        ));
    }

    #[test]
    fn ea3c_tampered_internal_edge_kind_is_rejected() {
        let (module, _, _) = mutual_recursive(None, None, 0);
        let topology = build_topology_for_test(&module).unwrap();
        let mut authority = build_authority_for_test(&module, &topology).unwrap();
        assert!(tamper_first_internal_edge_kind_for_test(&mut authority));
        assert!(matches!(
            resolve_with_authority(&module, &ProtocolOperationalBounds::new(), authority),
            Err(CallableResolutionError::InternalDependencyManifestMismatch(
                _
            ))
        ));
    }

    #[test]
    fn ea3c_tampered_dispatch_arm_is_rejected() {
        let (module, _, _) = closed_candidate_cycle();
        let topology = build_topology_for_test(&module).unwrap();
        let mut authority = build_authority_for_test(&module, &topology).unwrap();
        assert!(tamper_first_internal_dispatch_arm_for_test(&mut authority));
        assert!(matches!(
            resolve_with_authority(&module, &ProtocolOperationalBounds::new(), authority),
            Err(CallableResolutionError::InternalDependencyManifestMismatch(
                _
            ))
        ));
    }

    #[test]
    fn ea3c_tampered_occurrence_path_is_rejected() {
        let (module, _, _) = mutual_recursive(None, None, 0);
        let topology = build_topology_for_test(&module).unwrap();
        let mut authority = build_authority_for_test(&module, &topology).unwrap();
        assert!(tamper_first_internal_occurrence_for_test(&mut authority));
        assert!(matches!(
            resolve_with_authority(&module, &ProtocolOperationalBounds::new(), authority),
            Err(CallableResolutionError::InternalDependencyManifestMismatch(
                _
            ))
        ));
    }

    #[test]
    fn ea3c_tampered_internal_target_member_is_rejected() {
        let (module, _, _) = mutual_recursive(None, None, 0);
        let topology = build_topology_for_test(&module).unwrap();
        let mut authority = build_authority_for_test(&module, &topology).unwrap();
        assert!(tamper_first_internal_target_member_for_test(&mut authority));
        assert!(matches!(
            resolve_with_authority(&module, &ProtocolOperationalBounds::new(), authority),
            Err(CallableResolutionError::InternalDependencyManifestMismatch(
                _
            ))
        ));
    }

    #[test]
    fn ea3c_tampered_external_edge_kind_is_rejected() {
        let (module, _, _) = recursive_with_external();
        let topology = build_topology_for_test(&module).unwrap();
        let mut authority = build_authority_for_test(&module, &topology).unwrap();
        assert!(tamper_first_external_edge_kind_for_test(&mut authority));
        assert!(matches!(
            resolve_with_authority(&module, &ProtocolOperationalBounds::new(), authority),
            Err(CallableResolutionError::ExternalDependencyManifestMismatch(
                _
            ))
        ));
    }

    #[test]
    fn ea3c_tampered_external_target_identity_is_rejected() {
        let (mut module, _, _) = recursive_with_external();
        let alternate_root = module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let alternate = add_definition(
            &mut module,
            "ea3c.external.alternate",
            DefinitionKind::Function,
            alternate_root,
        );
        let topology = build_topology_for_test(&module).unwrap();
        let alternate_identity = topology
            .canonical_definition_identity(alternate)
            .unwrap()
            .clone();
        let mut authority = build_authority_for_test(&module, &topology).unwrap();
        assert!(tamper_first_external_target_identity_for_test(
            &mut authority,
            alternate_identity
        ));
        assert!(matches!(
            resolve_with_authority(&module, &ProtocolOperationalBounds::new(), authority),
            Err(CallableResolutionError::ExternalDependencyManifestMismatch(
                _
            ))
        ));
    }

    #[test]
    fn ea3c_tampered_open_dependency_kind_is_rejected() {
        let (module, _, _) = open_recursive(None);
        let topology = build_topology_for_test(&module).unwrap();
        let mut authority = build_authority_for_test(&module, &topology).unwrap();
        assert!(tamper_first_open_dependency_kind_for_test(&mut authority));
        assert!(matches!(
            resolve_with_authority(&module, &ProtocolOperationalBounds::new(), authority),
            Err(CallableResolutionError::ProtocolDependencyManifestMismatch(
                _
            ))
        ));
    }

    #[test]
    fn ea3c_tampered_protocol_bound_identity_is_rejected() {
        let (mut module, _, protocol) = open_recursive(None);
        let (other_protocol, _) = declare_i64_protocol(&mut module, &[]);
        let mut bounds = ProtocolOperationalBounds::new();
        bounds
            .insert(ProtocolOperationalBound {
                protocol,
                maximum: OperationalSummary::total_and_observation_free(),
            })
            .unwrap();
        let other_bound = bounds
            .insert(ProtocolOperationalBound {
                protocol: other_protocol,
                maximum: OperationalSummary::total_and_observation_free(),
            })
            .unwrap();
        bounds.by_protocol[protocol] = Some(other_bound);
        assert!(matches!(
            resolve(&module, &bounds),
            Err(CallableResolutionError::ProtocolBoundIdentityMismatch)
        ));
    }

    #[test]
    fn ea3c_traversal_and_iterate_remain_exact_deferrals() {
        let mut traversal_graph = MonoCatGraph::new();
        let tail = traversal_graph.add_node(
            MonoCatNode::CatTailRec {
                func: DefId::new(0),
            },
            SourceAnchor::Synthetic,
        );
        let traversal = traversal_graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::OptionMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let root = traversal_graph.add_node(
            MonoCatNode::CatCompose {
                outer: tail,
                inner: traversal,
            },
            SourceAnchor::Synthetic,
        );
        let mut traversal_module = MonoCatModule::new(traversal_graph);
        let owner = add_definition(
            &mut traversal_module,
            "ea3c.defer.traversal",
            DefinitionKind::Function,
            root,
        );
        let (protocol, object) = declare_i64_protocol(&mut traversal_module, &[owner]);
        let callable = traversal_module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        let source = traversal_module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![callable, object]));
        let owner_protocol = traversal_module
            .callable_signatures
            .declare(CallableEntrySignature {
                domain: source,
                codomain: object,
                parameter_ownership: OwnershipConvention::Consumed,
                result_ownership: OwnershipConvention::Produced,
                effects: traversal_module.callable_signatures.pure_effects,
            });
        traversal_module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        traversal_module.node_semantic_signatures[traversal] = Some(SemanticMorphismSignature {
            source,
            target: object,
        });
        assert!(matches!(
            resolve(&traversal_module, &ProtocolOperationalBounds::new()),
            Err(CallableResolutionError::TraversalResolutionDeferred { .. })
        ));

        let mut iterate_graph = MonoCatGraph::new();
        let step = iterate_graph.add_node(
            MonoCatNode::CatTailRec {
                func: DefId::new(0),
            },
            SourceAnchor::Synthetic,
        );
        let iterate = iterate_graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components: 0,
            },
            SourceAnchor::Synthetic,
        );
        let mut iterate_module = MonoCatModule::new(iterate_graph);
        add_definition(
            &mut iterate_module,
            "ea3c.defer.iterate",
            DefinitionKind::Function,
            iterate,
        );
        assert!(matches!(
            resolve(&iterate_module, &ProtocolOperationalBounds::new()),
            Err(CallableResolutionError::IterateResolutionDeferred { .. })
        ));
    }

    #[test]
    fn ea3c_direct_dependency_manifest_is_not_transitive() {
        let (module, first, second, third) = chain_three();
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        let first_summary = program.summary_for_definition(first).unwrap().0;
        let second_summary = program.summary_for_definition(second).unwrap().0;
        let third_scc = program
            .scc_authority()
            .unwrap()
            .for_definition(third)
            .unwrap();
        let third_dependencies = program
            .external_dependencies()
            .iter()
            .filter(|dependency| dependency.source_scc == third_scc)
            .collect::<Vec<_>>();
        assert_eq!(third_dependencies.len(), 1);
        assert_eq!(third_dependencies[0].target_summary, second_summary);
        assert_ne!(third_dependencies[0].target_summary, first_summary);
    }

    #[test]
    fn ea3c_mutual_failure_fixed_point_reaches_both_entries() {
        let (module, first, second) = mutual_recursive(
            Some(PrimitiveId::I64AddChecked),
            Some(PrimitiveId::I64ModChecked),
            0,
        );
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        let expected = [
            RecoverableFailureIdentity::IntegerOverflow,
            RecoverableFailureIdentity::IntegerDivisionByZero,
        ];
        assert_eq!(
            program
                .definition_may_failure_index(first)
                .unwrap()
                .known_cases
                .as_ref(),
            expected
        );
        assert_eq!(
            program
                .definition_may_failure_index(second)
                .unwrap()
                .known_cases
                .as_ref(),
            expected
        );
    }

    #[test]
    fn ea3c_mutual_entries_select_their_own_canonical_member() {
        let (module, first, second) = mutual_recursive(None, None, 0);
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        let first_body = &program.summary_for_definition(first).unwrap().1.body;
        let second_body = &program.summary_for_definition(second).unwrap().1.body;
        let DefinitionOperationalBody::RecursiveEntry {
            entry_member: first_entry,
            ..
        } = first_body
        else {
            panic!("first mutual member must have an entry projection");
        };
        let DefinitionOperationalBody::RecursiveEntry {
            entry_member: second_entry,
            ..
        } = second_body
        else {
            panic!("second mutual member must have an entry projection");
        };
        assert_ne!(first_entry, second_entry);
    }

    #[test]
    fn ea3c_external_callers_select_both_mutual_member_entries() {
        let (mut module, first, second) = mutual_recursive(None, None, 0);
        let argument = module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let first_call = module.graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: first,
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let second_call = module.graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: second,
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let first_caller = add_definition(
            &mut module,
            "ea3c.entry.first",
            DefinitionKind::Function,
            first_call,
        );
        let second_caller = add_definition(
            &mut module,
            "ea3c.entry.second",
            DefinitionKind::Function,
            second_call,
        );
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        let (first_summary, first_record) = program.summary_for_definition(first).unwrap();
        let (second_summary, second_record) = program.summary_for_definition(second).unwrap();
        let (
            DefinitionOperationalBody::RecursiveEntry {
                equation_set: first_set,
                entry_member: first_entry,
                ..
            },
            DefinitionOperationalBody::RecursiveEntry {
                equation_set: second_set,
                entry_member: second_entry,
                ..
            },
        ) = (&first_record.body, &second_record.body)
        else {
            panic!("both mutual definitions must retain explicit entries");
        };
        assert_eq!(first_set, second_set);
        assert_ne!(first_entry, second_entry);
        for (caller, expected_summary) in [
            (first_caller, first_summary),
            (second_caller, second_summary),
        ] {
            let mut calls = Vec::new();
            definition_invocations(&program, summary_root(&program, caller), &mut calls);
            assert_eq!(calls, [expected_summary]);
        }
        assert_ne!(
            program.summary_root(first_summary),
            program.summary_root(second_summary)
        );
    }

    #[test]
    fn ea3c_equation_authority_is_distinct_from_scc_fingerprint() {
        let (module, definition) = self_recursive(None, false, 0);
        let program = resolve(&module, &ProtocolOperationalBounds::new()).unwrap();
        let DefinitionOperationalBody::RecursiveEntry {
            scc,
            equation_set,
            entry_member,
        } = program.summary_for_definition(definition).unwrap().1.body
        else {
            panic!("recursive definition must retain explicit equation authority");
        };
        assert_eq!(entry_member, 0);
        assert_eq!(program.equation_set(equation_set).unwrap().scc, scc);
        assert_ne!(
            program
                .scc_authority()
                .unwrap()
                .record(scc)
                .unwrap()
                .canonical_bytes
                .len(),
            0
        );
    }

    pub(super) fn materialized_ea3d_identity_program() -> CallableMaterializedMonoCatProgram {
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        graph.mark_as_root(root);
        let mut module = MonoCatModule::new(graph);
        let definition = add_definition(
            &mut module,
            "ea3d-c.pass-through",
            DefinitionKind::Function,
            root,
        );
        module.exports.push(definition);
        module.entry_point = Some(definition);
        let (_, object) = declare_i64_protocol(&mut module, &[definition]);
        module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
            source: object,
            target: object,
        });
        publish_pretyped_fixture_for_effect_audit(module).unwrap()
    }

    /// `count` independent exported pass-through definitions: a synthetic flat
    /// shape for the G2 retained-memory growth control.
    pub(super) fn materialized_ea3d_flat_program(
        count: usize,
    ) -> CallableMaterializedMonoCatProgram {
        let mut graph = MonoCatGraph::new();
        let mut roots = Vec::with_capacity(count);
        for _ in 0..count {
            let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
            graph.mark_as_root(root);
            roots.push(root);
        }
        let mut module = MonoCatModule::new(graph);
        let mut definitions = Vec::with_capacity(count);
        for (index, root) in roots.iter().copied().enumerate() {
            definitions.push(add_definition(
                &mut module,
                &format!("ea3d-c.flat-{index}"),
                DefinitionKind::Function,
                root,
            ));
        }
        module.exports.extend(definitions.iter().copied());
        module.entry_point = definitions.first().copied();
        let (_, object) = declare_i64_protocol(&mut module, &definitions);
        for root in roots {
            module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
                source: object,
                target: object,
            });
        }
        publish_pretyped_fixture_for_effect_audit(module).unwrap()
    }

    pub(super) fn materialized_ea3d_equal_canonical_protocol_program() -> (
        CallableMaterializedMonoCatProgram,
        CallableEntrySignatureId,
        CallableEntrySignatureId,
    ) {
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        graph.mark_as_root(root);
        let mut module = MonoCatModule::new(graph);
        let definition = add_definition(
            &mut module,
            "ea3d-c.equal-protocols",
            DefinitionKind::Function,
            root,
        );
        module.exports.push(definition);
        module.entry_point = Some(definition);
        let (first, object) = declare_i64_protocol(&mut module, &[definition]);
        let (second, _) = declare_i64_protocol(&mut module, &[]);
        module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
            source: object,
            target: object,
        });
        (
            publish_pretyped_fixture_for_effect_audit(module).unwrap(),
            first,
            second,
        )
    }

    pub(super) fn materialized_ea3d_equal_canonical_protocol_use_program(
        include_second_use: bool,
    ) -> (
        CallableMaterializedMonoCatProgram,
        CallableEntrySignatureId,
        CallableEntrySignatureId,
    ) {
        let mut graph = MonoCatGraph::new();
        let first_closure = graph.add_node(
            MonoCatNode::CatConstant("ea3d-c.equal-protocols.first".into()),
            SourceAnchor::Synthetic,
        );
        let first_argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let first_eval = graph.add_node(
            MonoCatNode::CatEval {
                closure: first_closure,
                arguments: smallvec![first_argument],
            },
            SourceAnchor::Synthetic,
        );
        let second_closure = graph.add_node(
            MonoCatNode::CatConstant("ea3d-c.equal-protocols.second".into()),
            SourceAnchor::Synthetic,
        );
        let second_argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let second_eval = graph.add_node(
            MonoCatNode::CatEval {
                closure: second_closure,
                arguments: smallvec![second_argument],
            },
            SourceAnchor::Synthetic,
        );
        let root = if include_second_use {
            graph.add_node(
                MonoCatNode::CatFanout {
                    left: first_eval,
                    right: second_eval,
                },
                SourceAnchor::Synthetic,
            )
        } else {
            first_eval
        };
        graph.mark_as_root(root);
        let mut module = MonoCatModule::new(graph);
        let definition = add_definition(
            &mut module,
            "ea3d-c.equal-protocol-uses",
            DefinitionKind::Function,
            root,
        );
        module.exports.push(definition);
        module.entry_point = Some(definition);
        let (first, first_object) = declare_i64_protocol(&mut module, &[definition]);
        let (second, second_object) = declare_i64_protocol(&mut module, &[]);
        annotate_callable(&mut module, first_closure, first, first_object);
        annotate_callable(&mut module, second_closure, second, second_object);
        (
            publish_pretyped_fixture_for_effect_audit(module).unwrap(),
            first,
            second,
        )
    }

    pub(super) fn materialized_ea3d_open_invocation_program()
    -> (CallableMaterializedMonoCatProgram, CallableEntrySignatureId) {
        materialized_ea3d_open_invocation_named(None)
    }

    pub(super) fn materialized_ea3d_open_invocation_named(
        name: Option<&str>,
    ) -> (CallableMaterializedMonoCatProgram, CallableEntrySignatureId) {
        let (mut module, owner, protocol) = open_recursive(None);
        if let Some(name) = name {
            module.definitions[owner].name = name.into();
        }
        module.graph.mark_as_root(module.definitions[owner].root);
        module.exports.push(owner);
        module.entry_point = Some(owner);
        (
            publish_pretyped_fixture_for_effect_audit(module).unwrap(),
            protocol,
        )
    }

    pub(super) fn materialized_ea3d_closed_invocation_candidate_program()
    -> (CallableMaterializedMonoCatProgram, CallableEntrySignatureId) {
        let (mut module, callback, owner) = closed_candidate_cycle();
        module.graph.mark_as_root(module.definitions[callback].root);
        module.graph.mark_as_root(module.definitions[owner].root);
        module.exports.extend([callback, owner]);
        module.entry_point = Some(owner);
        let protocol = module.callable_signatures.by_definition[callback]
            .expect("closed candidate fixture declares its callable protocol");
        (
            publish_pretyped_fixture_for_effect_audit(module).unwrap(),
            protocol,
        )
    }

    pub(super) fn materialized_ea3d_traversal_program(
        primitive: PrimitiveId,
    ) -> CallableMaterializedMonoCatProgram {
        materialized_ea3d_traversal_program_with_callback(primitive, None)
    }

    fn materialized_ea3d_traversal_program_with_callback(
        primitive: PrimitiveId,
        callback_primitive: Option<PrimitiveId>,
    ) -> CallableMaterializedMonoCatProgram {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(
            callback_primitive.map_or(MonoCatNode::CatIdentity, |primitive| {
                MonoCatNode::CatPrimitive {
                    primitive,
                    arity: primitive.semantic_arity(),
                }
            }),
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
        let helper = add_definition(
            &mut module,
            "ea3d-c.traversal.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let owner = add_definition(
            &mut module,
            "ea3d-c.traversal.owner",
            DefinitionKind::Function,
            owner_root,
        );
        module.exports.extend([helper, owner]);
        module.entry_point = Some(owner);
        let (protocol, object) = declare_i64_protocol(&mut module, &[helper, owner]);
        annotate_callable(&mut module, callback, protocol, object);
        let callable = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        let traversal_source = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![callable, object]));
        module.node_semantic_signatures[traversal] = Some(SemanticMorphismSignature {
            source: traversal_source,
            target: object,
        });
        publish_pretyped_fixture_for_effect_audit(module).unwrap()
    }

    pub(super) fn materialized_ea3d_traversal_program_for_bound_test(
        primitive: PrimitiveId,
        callback_primitive: Option<PrimitiveId>,
    ) -> CallableMaterializedMonoCatProgram {
        materialized_ea3d_traversal_program_with_callback(primitive, callback_primitive)
    }

    pub(super) fn materialized_ea3d_open_traversal_program(
        primitive: PrimitiveId,
    ) -> (
        CallableMaterializedMonoCatProgram,
        CallableEntrySignatureId,
        DefId,
    ) {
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
        let owner = add_definition(
            &mut module,
            "ea3d-c.traversal.open-owner",
            DefinitionKind::Function,
            traversal,
        );
        module.exports.push(owner);
        module.entry_point = Some(owner);
        let value = module.callable_signatures.objects.push(SemanticObject::I64);
        let callback_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: value,
            codomain: value,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let callable = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(callback_protocol));
        let traversal_source = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![callable, value]));
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: traversal_source,
            codomain: value,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(value);
        module.node_semantic_signatures[traversal] = Some(SemanticMorphismSignature {
            source: traversal_source,
            target: value,
        });
        (
            publish_pretyped_fixture_for_effect_audit(module).unwrap(),
            callback_protocol,
            owner,
        )
    }

    pub(super) fn materialized_ea3d_recursive_traversal_candidate_program()
    -> (CallableMaterializedMonoCatProgram, CallableEntrySignatureId) {
        let mut graph = MonoCatGraph::new();
        let recursive_argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let helper_root = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(1),
                args: recursive_argument,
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
                primitive: PrimitiveId::OptionMap,
                arity: PrimitiveId::OptionMap.semantic_arity(),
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
        let helper = add_definition(
            &mut module,
            "ea3d-c.traversal.recursive-helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let owner = add_definition(
            &mut module,
            "ea3d-c.traversal.recursive-owner",
            DefinitionKind::Function,
            owner_root,
        );
        module.exports.extend([helper, owner]);
        module.entry_point = Some(owner);
        let (protocol, value) = declare_i64_protocol(&mut module, &[helper, owner]);
        annotate_callable(&mut module, callback, protocol, value);
        let callable = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        let traversal_source = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![callable, value]));
        module.node_semantic_signatures[traversal] = Some(SemanticMorphismSignature {
            source: traversal_source,
            target: value,
        });
        (
            publish_pretyped_fixture_for_effect_audit(module).unwrap(),
            protocol,
        )
    }

    pub(super) fn materialized_ea3d_iterate_program(
        shared_occurrence: bool,
    ) -> CallableMaterializedMonoCatProgram {
        let mut graph = MonoCatGraph::new();
        let step = graph.add_node(MonoCatNode::CatInr, SourceAnchor::Synthetic);
        let iterate = graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components: 0,
            },
            SourceAnchor::Synthetic,
        );
        let root = if shared_occurrence {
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
        let owner = add_definition(
            &mut module,
            "ea3d-c.iterate.owner",
            DefinitionKind::Function,
            root,
        );
        module.exports.push(owner);
        module.entry_point = Some(owner);
        let (_, state) = declare_i64_protocol(&mut module, &[owner]);
        let step_result = module
            .callable_signatures
            .objects
            .push(SemanticObject::Sum(smallvec![state, state]));
        module.node_semantic_signatures[step] = Some(SemanticMorphismSignature {
            source: state,
            target: step_result,
        });
        module.node_semantic_signatures[iterate] = Some(SemanticMorphismSignature {
            source: state,
            target: state,
        });
        publish_pretyped_fixture_for_effect_audit(module).unwrap()
    }

    pub(super) fn materialized_ea3d_nested_traversal_iterate_program()
    -> CallableMaterializedMonoCatProgram {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let callback = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let state = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let initial = graph.add_node(
            MonoCatNode::CatFanout {
                left: callback,
                right: state,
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
        let iterate = graph.add_node(
            MonoCatNode::CatIterate {
                step: traversal,
                capture_components: 1,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: iterate,
                inner: initial,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(helper_root);
        graph.mark_as_root(root);
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "ea3d-c.nested.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let owner = add_definition(
            &mut module,
            "ea3d-c.nested.iterate-owner",
            DefinitionKind::Function,
            root,
        );
        module.exports.extend([helper, owner]);
        module.entry_point = Some(owner);
        let (protocol, value) = declare_i64_protocol(&mut module, &[helper, owner]);
        annotate_callable(&mut module, callback, protocol, value);
        let callable = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        let iterate_input = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![callable, value]));
        let step_result = module
            .callable_signatures
            .objects
            .push(SemanticObject::Sum(smallvec![value, value]));
        module.node_semantic_signatures[traversal] = Some(SemanticMorphismSignature {
            source: iterate_input,
            target: step_result,
        });
        module.node_semantic_signatures[iterate] = Some(SemanticMorphismSignature {
            source: iterate_input,
            target: value,
        });
        publish_pretyped_fixture_for_effect_audit(module).unwrap()
    }

    fn materialized_ea3d_capture_iterate_program(
        capture_components: u16,
        wrong_right_payload: bool,
    ) -> (
        Result<
            CallableMaterializedMonoCatProgram,
            crate::compiler::callable_materialization::CallableMaterializationError,
        >,
        SemanticObjectId,
        SemanticObjectId,
    ) {
        let mut graph = MonoCatGraph::new();
        let step = graph.add_node(MonoCatNode::CatInr, SourceAnchor::Synthetic);
        let iterate = graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(iterate);
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(
            &mut module,
            "ea3d-c.iterate.capture-owner",
            DefinitionKind::Function,
            iterate,
        );
        module.exports.push(owner);
        module.entry_point = Some(owner);
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let bool_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Bool);
        let nested_capture = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![i64_object, bool_object]));
        let iterate_input = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![
                nested_capture,
                i64_object
            ]));
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: iterate_input,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[owner] = Some(protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
        let right = if wrong_right_payload {
            bool_object
        } else {
            i64_object
        };
        let step_result = module
            .callable_signatures
            .objects
            .push(SemanticObject::Sum(smallvec![i64_object, right]));
        module.node_semantic_signatures[step] = Some(SemanticMorphismSignature {
            source: iterate_input,
            target: step_result,
        });
        module.node_semantic_signatures[iterate] = Some(SemanticMorphismSignature {
            source: iterate_input,
            target: i64_object,
        });
        (
            publish_pretyped_fixture_for_effect_audit(module),
            i64_object,
            bool_object,
        )
    }

    pub(super) fn resolve_ea3d_fixture(
        source: CallableMaterializedMonoCatProgram,
    ) -> Result<
        Ea3dReadyOperationalProgram,
        crate::compiler::effect_preparation::EffectPreparationError,
    > {
        EffectAuditPreparationSession::begin(source, EffectAuditPreparationBudgets::default())?
            .resolve_ea3d()
    }

    pub(super) fn prepare_ea3d_outcome_with_bound(
        source: CallableMaterializedMonoCatProgram,
        protocol: CallableEntrySignatureId,
        bound: Option<&OperationalSummary>,
    ) -> Ea3ResolutionOutcome {
        let canonical = source
            .callable_topology()
            .canonical_protocol_identity(protocol)
            .unwrap()
            .clone();
        let mut session =
            EffectAuditPreparationSession::begin(source, EffectAuditPreparationBudgets::default())
                .unwrap();
        if let Some(bound) = bound {
            session
                .bounds_builder()
                .insert_declared_contract(protocol, &canonical, bound)
                .unwrap();
        }
        session.resolve().unwrap()
    }

    fn prepare_ea3d_resource_fixture(resource: ControlResolutionResource) -> Ea3ResolutionOutcome {
        if resource == ControlResolutionResource::CandidateSummaryReferences {
            EffectAuditPreparationSession::begin(
                materialized_ea3d_traversal_program(PrimitiveId::VectorMap),
                EffectAuditPreparationBudgets::default(),
            )
            .unwrap()
            .resolve()
            .unwrap()
        } else if matches!(
            resource,
            ControlResolutionResource::PendingObligations
                | ControlResolutionResource::ObligationValidationWork
        ) {
            let (source, protocol, _) =
                materialized_ea3d_open_traversal_program(PrimitiveId::VectorMap);
            prepare_ea3d_outcome_with_bound(
                source,
                protocol,
                Some(&OperationalSummary::total_and_observation_free()),
            )
        } else {
            EffectAuditPreparationSession::begin(
                materialized_ea3d_nested_traversal_iterate_program(),
                EffectAuditPreparationBudgets::default(),
            )
            .unwrap()
            .resolve()
            .unwrap()
        }
    }

    #[test]
    fn ea3d_c_control_free_route_passes_through_without_second_ea3c_resolution() {
        let before = prepared_ea3c_invocation_count_for_test();
        let ready = resolve_ea3d_fixture(materialized_ea3d_identity_program()).unwrap();
        assert!(ready.is_pass_through());
        assert_eq!(ready.control_equation_count(), 0);
        assert_eq!(ready.definition_summary_count(), 1);
        assert_eq!(prepared_ea3c_invocation_count_for_test(), before + 1);
    }

    #[test]
    fn ea3d_c_closed_option_and_vector_traversals_use_paired_control_equations() {
        for primitive in [PrimitiveId::OptionMap, PrimitiveId::VectorMap] {
            let ready = resolve_ea3d_fixture(materialized_ea3d_traversal_program(primitive))
                .unwrap_or_else(|error| panic!("{primitive:?} must resolve: {error}"));
            assert!(!ready.is_pass_through());
            assert_eq!(ready.control_equation_count(), 1);
            assert_eq!(ready.control_dependency_count(), 1);
            assert_eq!(ready.definition_summary_count(), 2);
            assert_eq!(ready.pending_obligation_count(), 0);
            assert_eq!(
                ready
                    .resolved()
                    .arena
                    .iter()
                    .filter(|(_, node)| matches!(node, ResolvedOperationalExprNode::Control { .. }))
                    .count(),
                1
            );
        }
    }

    #[test]
    fn ea3d_c_iterate_equations_are_occurrence_sensitive() {
        let single = resolve_ea3d_fixture(materialized_ea3d_iterate_program(false)).unwrap();
        assert_eq!(single.control_equation_count(), 1);
        assert_eq!(single.control_dependency_count(), 1);
        assert!(!single.is_pass_through());

        let shared = resolve_ea3d_fixture(materialized_ea3d_iterate_program(true)).unwrap();
        assert_eq!(shared.control_equation_count(), 2);
        assert_eq!(shared.control_dependency_count(), 2);
        let mut occurrences = shared
            .resolved()
            .arena
            .iter()
            .filter_map(|(_, node)| match node {
                ResolvedOperationalExprNode::Control { occurrence, .. } => {
                    Some(occurrence.structural_path.clone())
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        occurrences.sort();
        occurrences.dedup();
        assert_eq!(occurrences.len(), 2);
    }

    #[test]
    fn ea3d_c_nested_traversal_remains_inside_iterate_recurrence() {
        let ready =
            resolve_ea3d_fixture(materialized_ea3d_nested_traversal_iterate_program()).unwrap();
        assert_eq!(ready.control_equation_count(), 2);
        assert_eq!(ready.control_dependency_count(), 2);
        let (_, owner) = ready
            .resolved()
            .summary_for_definition(DefId::new(1))
            .unwrap();
        assert_eq!(
            owner.operational.failure.totality,
            Totality::GeneralRecursive
        );
        assert!(matches!(
            owner.operational.effects,
            SemanticEffectExpr::Repeat(_)
        ));
        let OperationalProjectionCompleteness::RecursiveEquationBacked {
            required_control_equations,
            ..
        } = &owner.projection_completeness
        else {
            panic!("nested traversal and Iterate must retain paired equation authority");
        };
        assert_eq!(required_control_equations.len(), 2);
    }

    #[test]
    fn ea3d_c_iterate_flattens_capture_prefix_and_retains_state_suffix() {
        let (source, i64_object, bool_object) = materialized_ea3d_capture_iterate_program(2, false);
        let ready = resolve_ea3d_fixture(source.unwrap()).unwrap();
        let [CurrentControlManifest::Iterate(manifest)] =
            ready.resolved().control_dependencies.as_ref()
        else {
            panic!("expected one Iterate manifest");
        };
        assert_eq!(manifest.capture_components, 2);
        assert_eq!(
            manifest.capture_authority.as_ref(),
            [i64_object, bool_object]
        );
        assert_eq!(manifest.state_components.as_ref(), [i64_object]);
        assert_eq!(manifest.result_authority, i64_object);
        assert_eq!(manifest.right_continue_authority, i64_object);
        assert!(!manifest.relative_step_path.is_empty());
    }

    #[test]
    fn ea3d_c_iterate_rejects_empty_state_and_wrong_continue_payload() {
        let (empty_state, _, _) = materialized_ea3d_capture_iterate_program(3, false);
        assert!(resolve_ea3d_fixture(empty_state.unwrap()).is_err());

        let (wrong_right, _, _) = materialized_ea3d_capture_iterate_program(2, true);
        assert!(resolve_ea3d_fixture(wrong_right.unwrap()).is_err());
    }

    #[test]
    fn ea3d_c_open_explicit_and_maximal_unknown_retain_exact_authority() {
        let (explicit_source, explicit_protocol, explicit_owner) =
            materialized_ea3d_open_traversal_program(PrimitiveId::VectorMap);
        let explicit = resolve_ea3d_outcome(prepare_ea3d_outcome_with_bound(
            explicit_source,
            explicit_protocol,
            Some(&OperationalSummary::total_and_observation_free()),
        ))
        .unwrap();
        assert_eq!(explicit.control_equation_count(), 1);
        assert_eq!(explicit.pending_obligation_count(), 1);
        let [
            PendingOperationalBoundObligation::OpenProtocolProvenance {
                traversal: Some(context),
                ..
            },
        ] = explicit.resolved().pending_operational_bound_obligations()
        else {
            panic!("open explicit traversal must retain one occurrence-bound provenance");
        };
        assert_eq!(context.occurrence.owner_definition, explicit_owner);
        assert_eq!(context.candidate_arm, None);
        assert_eq!(context.candidate_definition, None);
        assert_eq!(explicit.resolved().protocol_dependencies().len(), 1);

        let (unknown_source, unknown_protocol, unknown_owner) =
            materialized_ea3d_open_traversal_program(PrimitiveId::VectorMap);
        let unknown = resolve_ea3d_outcome(prepare_ea3d_outcome_with_bound(
            unknown_source,
            unknown_protocol,
            None,
        ))
        .unwrap();
        assert_eq!(unknown.control_equation_count(), 1);
        assert_eq!(unknown.pending_obligation_count(), 0);
        let failure = unknown
            .resolved()
            .definition_may_failure_index(unknown_owner)
            .unwrap();
        assert_eq!(
            failure.known_cases.as_ref(),
            [RecoverableFailureIdentity::AllocationFailure]
        );
        assert!(failure.contains_unknown);
    }

    #[test]
    fn ea3d_c_complete_closed_candidate_bound_accepts_or_rejects_immediately() {
        let accepted_source = materialized_ea3d_traversal_program(PrimitiveId::OptionMap);
        let accepted_protocol =
            accepted_source.callable_topology().traversal_invocations()[0].callable_protocol;
        let accepted = resolve_ea3d_outcome(prepare_ea3d_outcome_with_bound(
            accepted_source,
            accepted_protocol,
            Some(&OperationalSummary::total_and_observation_free()),
        ))
        .unwrap();
        assert_eq!(accepted.pending_obligation_count(), 0);

        let rejected_source = materialized_ea3d_traversal_program_with_callback(
            PrimitiveId::OptionMap,
            Some(PrimitiveId::I64NegChecked),
        );
        let rejected_protocol =
            rejected_source.callable_topology().traversal_invocations()[0].callable_protocol;
        assert!(
            resolve_ea3d_outcome(prepare_ea3d_outcome_with_bound(
                rejected_source,
                rejected_protocol,
                Some(&OperationalSummary::total_and_observation_free()),
            ))
            .is_err()
        );
    }

    #[test]
    fn ea3d_c_recursive_traversal_candidate_obligation_binds_callable_and_control() {
        let (source, protocol) = materialized_ea3d_recursive_traversal_candidate_program();
        let ready = resolve_ea3d_outcome(prepare_ea3d_outcome_with_bound(
            source,
            protocol,
            Some(&OperationalSummary::total_and_observation_free()),
        ))
        .unwrap();
        let [
            PendingOperationalBoundObligation::KnownCandidateConformance {
                candidate_definition,
                candidate_summary,
                required_equation_entries,
                required_control_equations,
                traversal: Some(context),
                ..
            },
        ] = ready.resolved().pending_operational_bound_obligations()
        else {
            panic!("recursive traversal callback must retain one fresh known-candidate obligation");
        };
        assert_eq!(*candidate_definition, DefId::new(0));
        assert_eq!(
            ready
                .resolved()
                .summary(*candidate_summary)
                .unwrap()
                .definition,
            *candidate_definition
        );
        assert!(!required_equation_entries.is_empty());
        assert_eq!(
            required_control_equations.as_ref(),
            [context.control_equation]
        );
        assert_eq!(context.candidate_definition, Some(*candidate_definition));
        assert_eq!(context.candidate_arm, Some(0));
        assert_eq!(ready.pending_obligation_count(), 1);
    }

    #[test]
    fn ea3d_c_independent_readiness_rejects_obligation_and_typed_edge_tampering() {
        let recursive_ready = || {
            let (source, protocol) = materialized_ea3d_recursive_traversal_candidate_program();
            resolve_ea3d_outcome(prepare_ea3d_outcome_with_bound(
                source,
                protocol,
                Some(&OperationalSummary::total_and_observation_free()),
            ))
            .unwrap()
        };

        let mut wrong_arm = recursive_ready();
        let Ea3dResolvedAuthority::ControlBearing(value) = &mut wrong_arm.authority else {
            panic!("expected control-bearing authority");
        };
        let source = value.control.source().clone();
        let PendingOperationalBoundObligation::KnownCandidateConformance {
            traversal: Some(context),
            ..
        } = &mut value.resolved.pending_operational_bound_obligations[0]
        else {
            panic!("expected traversal candidate obligation");
        };
        context.candidate_arm = Some(1);
        assert!(
            validate_combined_ea3d_ready(&source, &value.resolved, &mut value.control).is_err()
        );

        let mut wrong_control = recursive_ready();
        let Ea3dResolvedAuthority::ControlBearing(value) = &mut wrong_control.authority else {
            panic!("expected control-bearing authority");
        };
        let source = value.control.source().clone();
        let PendingOperationalBoundObligation::KnownCandidateConformance {
            required_control_equations,
            ..
        } = &mut value.resolved.pending_operational_bound_obligations[0]
        else {
            panic!("expected traversal candidate obligation");
        };
        *required_control_equations = Box::new([ResolvedControlEquationId::new(999)]);
        assert!(
            validate_combined_ea3d_ready(&source, &value.resolved, &mut value.control).is_err()
        );

        let (source, protocol, _) =
            materialized_ea3d_open_traversal_program(PrimitiveId::OptionMap);
        let mut wrong_origin = resolve_ea3d_outcome(prepare_ea3d_outcome_with_bound(
            source,
            protocol,
            Some(&OperationalSummary::total_and_observation_free()),
        ))
        .unwrap();
        let Ea3dResolvedAuthority::ControlBearing(value) = &mut wrong_origin.authority else {
            panic!("expected control-bearing authority");
        };
        let source = value.control.source().clone();
        let PendingOperationalBoundObligation::OpenProtocolProvenance { claim_origin, .. } =
            &mut value.resolved.pending_operational_bound_obligations[0]
        else {
            panic!("expected open-protocol obligation");
        };
        *claim_origin = Box::from([0xff]);
        assert!(
            validate_combined_ea3d_ready(&source, &value.resolved, &mut value.control).is_err()
        );

        let mut wrong_edge =
            resolve_ea3d_fixture(materialized_ea3d_iterate_program(false)).unwrap();
        let Ea3dResolvedAuthority::ControlBearing(value) = &mut wrong_edge.authority else {
            panic!("expected control-bearing authority");
        };
        let source = value.control.source().clone();
        let (_, node) = value
            .resolved
            .arena
            .iter_mut()
            .find(|(_, node)| matches!(node, ResolvedOperationalExprNode::Control { .. }))
            .unwrap();
        let ResolvedOperationalExprNode::Control { equation, .. } = node else {
            unreachable!();
        };
        *equation = ResolvedControlEquationId::new(999);
        assert!(
            validate_combined_ea3d_ready(&source, &value.resolved, &mut value.control).is_err()
        );
    }

    #[test]
    fn ea3d_c_independent_resource_limits_match_measured_combined_work() {
        let resources = [
            ControlResolutionResource::IterateEquations,
            ControlResolutionResource::IterateSemanticComponents,
            ControlResolutionResource::IterateRecurrenceReferences,
            ControlResolutionResource::IterateProjectionWork,
            ControlResolutionResource::IterateReconstructionWork,
            ControlResolutionResource::CombinedEquationWork,
            ControlResolutionResource::CandidateSummaryReferences,
            ControlResolutionResource::PendingObligations,
            ControlResolutionResource::ObligationValidationWork,
            ControlResolutionResource::ReadinessReconstructionWork,
        ];
        for resource in resources {
            let measured = resolve_ea3d_outcome_for_test(
                prepare_ea3d_resource_fixture(resource),
                Ea3dControlResolutionLimits::default(),
                None,
            )
            .unwrap()
            .control_resource_usage(resource)
            .unwrap();
            assert!(measured > 0, "{resource:?} fixture must charge work");

            let exact =
                Ea3dControlResolutionLimits::default().with_resource_limit(resource, measured);
            assert!(
                resolve_ea3d_outcome_for_test(
                    prepare_ea3d_resource_fixture(resource),
                    exact,
                    None,
                )
                .is_ok(),
                "{resource:?} must pass at its measured charge"
            );

            let one_less =
                Ea3dControlResolutionLimits::default().with_resource_limit(resource, measured - 1);
            let error = resolve_ea3d_outcome_for_test(
                prepare_ea3d_resource_fixture(resource),
                one_less,
                None,
            )
            .unwrap_err()
            .to_string();
            assert!(
                error.contains(&format!("{resource:?}")),
                "{resource:?} must fail through its own structured limit: {error}"
            );
        }
    }

    #[test]
    fn ea3d_c_every_combined_injected_stage_publishes_no_object() {
        let nested_stages = [
            Ea3dAInjectedFailureStage::FirstIterateEquation,
            Ea3dAInjectedFailureStage::IterateCaptureStateValidation,
            Ea3dAInjectedFailureStage::IterateNestedRelation,
            Ea3dAInjectedFailureStage::CombinedOperationalExpression,
            Ea3dAInjectedFailureStage::CombinedCallableEquation,
            Ea3dAInjectedFailureStage::ControlCompletion,
            Ea3dAInjectedFailureStage::SummaryProjection,
            Ea3dAInjectedFailureStage::MayFailureIndexing,
            Ea3dAInjectedFailureStage::ReadinessReconstruction,
            Ea3dAInjectedFailureStage::FinalReadySealing,
        ];
        for stage in nested_stages {
            let outcome = EffectAuditPreparationSession::begin(
                materialized_ea3d_nested_traversal_iterate_program(),
                EffectAuditPreparationBudgets::default(),
            )
            .unwrap()
            .resolve()
            .unwrap();
            assert!(
                resolve_ea3d_outcome_for_test(
                    outcome,
                    Ea3dControlResolutionLimits::default(),
                    Some(stage),
                )
                .is_err(),
                "{stage:?} must abort before publication"
            );
        }

        let provider = Ea3dAInjectedFailureStage::ProductionProviderBinding;
        assert!(
            resolve_ea3d_outcome_for_test(
                prepare_ea3d_resource_fixture(
                    ControlResolutionResource::CandidateSummaryReferences,
                ),
                Ea3dControlResolutionLimits::default(),
                Some(provider),
            )
            .is_err()
        );

        for stage in [
            Ea3dAInjectedFailureStage::ObligationConstruction,
            Ea3dAInjectedFailureStage::PendingObligationValidation,
        ] {
            assert!(
                resolve_ea3d_outcome_for_test(
                    prepare_ea3d_resource_fixture(ControlResolutionResource::PendingObligations),
                    Ea3dControlResolutionLimits::default(),
                    Some(stage),
                )
                .is_err(),
                "{stage:?} must abort before publication"
            );
        }

        let pass_through = EffectAuditPreparationSession::begin(
            materialized_ea3d_identity_program(),
            EffectAuditPreparationBudgets::default(),
        )
        .unwrap()
        .resolve()
        .unwrap();
        assert!(
            resolve_ea3d_outcome_for_test(
                pass_through,
                Ea3dControlResolutionLimits::default(),
                Some(Ea3dAInjectedFailureStage::PassThroughValidation),
            )
            .is_err()
        );
    }

    #[test]
    fn ea3d_c_combined_ready_and_late_failure_drop_on_512k_stack() {
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| {
                let ready = resolve_ea3d_outcome_for_test(
                    prepare_ea3d_resource_fixture(
                        ControlResolutionResource::CandidateSummaryReferences,
                    ),
                    Ea3dControlResolutionLimits::default(),
                    None,
                )
                .unwrap();
                drop(ready);
                assert!(
                    resolve_ea3d_outcome_for_test(
                        prepare_ea3d_resource_fixture(
                            ControlResolutionResource::CandidateSummaryReferences,
                        ),
                        Ea3dControlResolutionLimits::default(),
                        Some(Ea3dAInjectedFailureStage::FinalReadySealing),
                    )
                    .is_err()
                );
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn ea3d_c_ready_authority_has_no_downstream_consumer_or_partial_typestate() {
        for source in [
            include_str!("pipeline.rs"),
            include_str!("representation_classifier.rs"),
            include_str!("ssa_lowerer.rs"),
            include_str!("mono_cat_phase.rs"),
            include_str!("ownership.rs"),
        ] {
            assert!(!source.contains("Ea3dReadyOperationalProgram"));
        }
        let control = include_str!("effect_control.rs");
        let production = control.split("#[cfg(test)]\nmod tests").next().unwrap();
        assert!(!production.contains("struct Ea3dAReady"));
        assert!(!production.contains("struct Ea3dBReady"));
        assert!(!production.contains("EffectAuditedMonoCatProgram"));
    }
}
