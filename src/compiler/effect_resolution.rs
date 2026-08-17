//! EA-3A callable resolution over frozen EA-2 and W1-CM authority.
//!
//! This checkpoint resolves nonrecursive direct calls, closed indirect
//! dispatch, and open protocol calls into a shared immutable arena. Recursive
//! SCC equations, traversal callbacks, Iterate, endpoint authority, and final
//! canonical program summaries remain later EA-3 checkpoints.

use crate::compiler::effect_audit::{
    FailureAndTotalitySummary, LocalOperationalFacts, OperationalSummary, OrderedFailureExpr,
    ResourceObservationExpr, SemanticEffectExpr, Totality,
};
use crate::compiler::effect_structure::{
    OperationalArmIdentity, OperationalOccurrenceExpr, OperationalOccurrenceKey,
    OperationalStructureExpr, StructuralEffectAudit, StructuralOperationalError,
    StructuralOperationalProgram, StructuralRegionIdentity,
};
use crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram;
use crate::pcg::callable_topology::{CallableEdge, CallableTopology};
use crate::pcg::ids::{CallableEntrySignatureId, CallableRecursionSccId, DefId};
use crate::pcg::module::MonoCatModule;
use cranelift_entity::{PrimaryMap, SecondaryMap, entity_impl};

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

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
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
    IndirectCandidate { ordinal: u32, definition: DefId },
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
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefinitionOperationalSummary {
    pub definition: DefId,
    pub root: ResolvedOperationalExprId,
    pub operational: OperationalSummary,
}

#[derive(Clone, Debug)]
pub struct CallResolvedOperationalProgram {
    arena: PrimaryMap<ResolvedOperationalExprId, ResolvedOperationalExprNode>,
    summaries: PrimaryMap<DefinitionOperationalSummaryId, DefinitionOperationalSummary>,
    by_definition: SecondaryMap<DefId, Option<DefinitionOperationalSummaryId>>,
    bounds: ProtocolOperationalBounds,
}

impl CallResolvedOperationalProgram {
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
    #[error("resolved operational arena exceeded the configured budget of {budget}")]
    OperationalResolutionBudgetExceeded { budget: usize },
    #[error("resolved summary projection references missing expression {0:?}")]
    MissingResolvedExpression(ResolvedOperationalExprId),
}

pub struct CallableResolution;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DefinitionResolutionState {
    Resolving,
    Resolved(DefinitionOperationalSummaryId),
}

struct Resolver<'a> {
    module: &'a MonoCatModule,
    topology: &'a CallableTopology,
    structural: &'a StructuralOperationalProgram,
    bounds: &'a ProtocolOperationalBounds,
    arena: PrimaryMap<ResolvedOperationalExprId, ResolvedOperationalExprNode>,
    projected: SecondaryMap<ResolvedOperationalExprId, Option<OperationalSummary>>,
    summaries: PrimaryMap<DefinitionOperationalSummaryId, DefinitionOperationalSummary>,
    by_definition: SecondaryMap<DefId, Option<DefinitionOperationalSummaryId>>,
    states: SecondaryMap<DefId, Option<DefinitionResolutionState>>,
    budget: usize,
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
        bounds,
        arena: PrimaryMap::new(),
        projected: SecondaryMap::new(),
        summaries: PrimaryMap::new(),
        by_definition: SecondaryMap::new(),
        states: SecondaryMap::new(),
        budget,
    };
    for definition in module.definitions.keys() {
        resolver.resolve_definition(definition)?;
    }
    Ok(CallResolvedOperationalProgram {
        arena: resolver.arena,
        summaries: resolver.summaries,
        by_definition: resolver.by_definition,
        bounds: bounds.clone(),
    })
}

impl Resolver<'_> {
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
        let operational = self.project(resolved_root)?;
        let id = self.summaries.push(DefinitionOperationalSummary {
            definition,
            root: resolved_root,
            operational,
        });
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
            OperationalStructureExpr::Traversal(_) => {
                Err(CallableResolutionError::TraversalResolutionDeferred {
                    occurrence: source.occurrence.clone(),
                })
            }
            OperationalStructureExpr::Iterate { .. } => {
                Err(CallableResolutionError::IterateResolutionDeferred {
                    occurrence: source.occurrence.clone(),
                })
            }
        }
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
            CallableEdge::Direct(target) => {
                self.resolve_exact_invocation(owner, *target, &call.occurrence, None)
            }
            CallableEdge::RecursiveCurrent(target) => {
                let source_scc = self.require_scc(owner)?;
                let target_scc = self.require_scc(*target)?;
                if source_scc != target_scc {
                    return Err(CallableResolutionError::SccAuthorityMismatch {
                        caller: owner,
                        target: *target,
                    });
                }
                Err(CallableResolutionError::RecursiveResolutionDeferred { scc: source_scc })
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
                let target = self
                    .bounds
                    .get(*protocol)
                    .map(|(id, _)| ResolvedInvocationTarget::ProtocolBound(id))
                    .unwrap_or(ResolvedInvocationTarget::UnknownOpenProtocol(*protocol));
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
        if candidates.is_empty() || candidates.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err(CallableResolutionError::InvalidClosedCandidateSet {
                occurrence: occurrence.clone(),
            });
        }
        let mut arms = Vec::with_capacity(candidates.len());
        for (ordinal, candidate) in candidates.iter().copied().enumerate() {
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
            let invocation =
                self.resolve_exact_invocation(owner, candidate, occurrence, Some(ordinal))?;
            if let Some((_, bound)) = self.bounds.get(protocol) {
                let summary_id = self
                    .by_definition
                    .get(candidate)
                    .and_then(|entry| *entry)
                    .ok_or(CallableResolutionError::UnresolvedExternalCallee {
                        caller: owner,
                        target: candidate,
                    })?;
                if !summary_within_bound(&self.summaries[summary_id].operational, &bound.maximum) {
                    return Err(
                        CallableResolutionError::CandidateOperationalBoundViolation {
                            candidate,
                            protocol,
                        },
                    );
                }
            }
            arms.push(ResolvedOperationalArm {
                identity: ResolvedOperationalArmIdentity::IndirectCandidate {
                    ordinal,
                    definition: candidate,
                },
                body: invocation,
            });
        }
        self.push(ResolvedOperationalExprNode::Choice {
            region: ResolvedOperationalRegionIdentity::IndirectDispatch(occurrence.clone()),
            arms: arms.into_boxed_slice(),
        })
    }

    fn resolve_exact_invocation(
        &mut self,
        owner: DefId,
        target: DefId,
        occurrence: &OperationalOccurrenceKey,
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
            return Err(CallableResolutionError::RecursiveResolutionDeferred { scc: source_scc });
        }
        let summary = self.resolve_definition(target)?;
        self.push(ResolvedOperationalExprNode::Invocation {
            invocation: invocation_region(owner, occurrence, dispatch_arm),
            target: ResolvedInvocationTarget::Definition(summary),
        })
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
            return Err(
                CallableResolutionError::OperationalResolutionBudgetExceeded {
                    budget: self.budget,
                },
            );
        }
        Ok(self.arena.push(node))
    }

    fn project(
        &mut self,
        id: ResolvedOperationalExprId,
    ) -> Result<OperationalSummary, CallableResolutionError> {
        if let Some(summary) = self.projected.get(id).and_then(Option::as_ref) {
            return Ok(summary.clone());
        }
        let node = self
            .arena
            .get(id)
            .ok_or(CallableResolutionError::MissingResolvedExpression(id))?
            .clone();
        let summary = match node {
            ResolvedOperationalExprNode::Local { facts, .. } => facts.intrinsic,
            ResolvedOperationalExprNode::Seq(children) => {
                let mut summaries = Vec::with_capacity(children.len());
                for child in children.iter().copied() {
                    summaries.push(self.project(child)?);
                }
                sequence_summaries(&summaries)
            }
            ResolvedOperationalExprNode::Choice { arms, .. } => {
                let mut summaries = Vec::with_capacity(arms.len());
                for arm in arms.iter() {
                    summaries.push(self.project(arm.body)?);
                }
                choice_summaries(&summaries)
            }
            ResolvedOperationalExprNode::Invocation { target, .. } => match target {
                ResolvedInvocationTarget::Definition(summary) => {
                    self.summaries[summary].operational.clone()
                }
                ResolvedInvocationTarget::ProtocolBound(bound) => self
                    .bounds
                    .record(bound)
                    .ok_or(CallableResolutionError::MissingProtocolOperationalBoundRecord(bound))?
                    .maximum
                    .clone(),
                ResolvedInvocationTarget::UnknownOpenProtocol(_) => unknown_summary(),
            },
        };
        self.projected[id] = Some(summary.clone());
        Ok(summary)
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

fn is_empty_summary(summary: &OperationalSummary) -> bool {
    summary == &OperationalSummary::total_and_observation_free()
}

fn unknown_summary() -> OperationalSummary {
    OperationalSummary {
        effects: SemanticEffectExpr::UnknownOrdered,
        failure: FailureAndTotalitySummary {
            totality: Totality::Unknown,
            ordered_failures: OrderedFailureExpr::UnknownOrdered,
        },
        resources: ResourceObservationExpr::UnknownOrdered,
    }
}

fn sequence_summaries(summaries: &[OperationalSummary]) -> OperationalSummary {
    OperationalSummary {
        effects: sequence_effects(summaries.iter().map(|summary| summary.effects.clone())),
        failure: FailureAndTotalitySummary {
            totality: summaries
                .iter()
                .fold(Totality::ProvenTotal, |totality, summary| {
                    join_totality(totality, summary.failure.totality)
                }),
            ordered_failures: sequence_failures(
                summaries
                    .iter()
                    .map(|summary| summary.failure.ordered_failures.clone()),
            ),
        },
        resources: sequence_resources(summaries.iter().map(|summary| summary.resources.clone())),
    }
}

fn choice_summaries(summaries: &[OperationalSummary]) -> OperationalSummary {
    OperationalSummary {
        effects: choice_effects(summaries.iter().map(|summary| summary.effects.clone())),
        failure: FailureAndTotalitySummary {
            totality: summaries
                .iter()
                .fold(Totality::ProvenTotal, |totality, summary| {
                    join_totality(totality, summary.failure.totality)
                }),
            ordered_failures: choice_failures(
                summaries
                    .iter()
                    .map(|summary| summary.failure.ordered_failures.clone()),
            ),
        },
        resources: choice_resources(summaries.iter().map(|summary| summary.resources.clone())),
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
    use crate::compiler::callable_materialization::build_topology_for_test;
    use crate::compiler::effect_audit::RecoverableFailureIdentity;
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
        }
    }

    #[test]
    fn direct_pure_call_uses_one_shared_definition_summary() {
        let (module, callee, caller) = direct_fixture(false, false);
        let program = build(&module, &ProtocolOperationalBounds::new()).unwrap();
        let (callee_summary, _) = program.summary_for_definition(callee).unwrap();
        let (_, caller_summary) = program.summary_for_definition(caller).unwrap();
        let mut calls = Vec::new();
        collect_invocations(&program, caller_summary.root, &mut calls);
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
        let (_, caller_summary) = program.summary_for_definition(caller).unwrap();
        let mut calls = Vec::new();
        collect_invocations(&program, caller_summary.root, &mut calls);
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
        let (_, caller_summary) = program.summary_for_definition(caller).unwrap();
        let mut calls = Vec::new();
        collect_invocations(&program, caller_summary.root, &mut calls);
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
            bounds: &bounds,
            arena: PrimaryMap::new(),
            projected: SecondaryMap::new(),
            summaries: PrimaryMap::new(),
            by_definition: SecondaryMap::new(),
            states: SecondaryMap::new(),
            budget: MAX_RESOLVED_EXPRESSIONS,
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
                definition: first,
            }
        );
        assert_eq!(
            arms[1].identity,
            ResolvedOperationalArmIdentity::IndirectCandidate {
                ordinal: 1,
                definition: second,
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
    }

    #[test]
    fn open_indirect_without_bound_is_maximally_unknown() {
        let (module, caller, protocol) = open_indirect_fixture();
        let program = build(&module, &ProtocolOperationalBounds::new()).unwrap();
        let (_, summary) = program.summary_for_definition(caller).unwrap();
        assert_eq!(summary.operational, unknown_summary());
        let mut calls = Vec::new();
        collect_invocations(&program, summary.root, &mut calls);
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
        let (_, summary) = program.summary_for_definition(caller).unwrap();
        assert_eq!(
            summary.operational,
            OperationalSummary::total_and_observation_free()
        );
        let mut calls = Vec::new();
        collect_invocations(&program, summary.root, &mut calls);
        assert_eq!(
            calls[0].1,
            ResolvedInvocationTarget::ProtocolBound(bound_id)
        );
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
