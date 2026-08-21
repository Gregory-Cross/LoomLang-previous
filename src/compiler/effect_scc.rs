//! EA-3B canonical recursion-component authority.
//!
//! W1-CM remains the sole owner of call topology and SCC membership. This
//! module validates that frozen authority, replaces arena-local membership and
//! edge coordinates with canonical identities/ordinals, collision-checks the
//! bytes-first SCC records, and publishes a deterministic condensation DAG.
//! It deliberately does not resolve recursive operational equations.

use crate::compiler::effect_audit::OperationalSccFingerprint;
use crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram;
use crate::pcg::callable_topology::{
    CallTopologyCompleteness, CallableCandidateKnowledge, CallableEdge, CallableTopology,
    CanonicalCallableProtocolIdentity, CanonicalDefinitionIdentity,
};
use crate::pcg::ids::{CallableRecursionSccId, DefId};
use crate::pcg::module::MonoCatModule;
use crate::pcg::primitive::PrimitiveId;
use cranelift_entity::{PrimaryMap, SecondaryMap, entity_impl};
use std::collections::{BTreeMap, BTreeSet};

const SCC_ENCODING_VERSION: u16 = 1;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OperationalSccId(u32);
entity_impl!(OperationalSccId, "operational-scc");

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CanonicalInvocationOccurrence {
    pub path: Box<[u16]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CanonicalCallEdgeKind {
    Direct,
    RecursiveCurrent,
    ClosedIndirectCandidate,
    ClosedTraversalCandidate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum OpenDependencyKind {
    IndirectCall,
    OptionTraversalCallback,
    VectorTraversalCallback,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanonicalSccMember {
    pub ordinal: u32,
    pub definition: CanonicalDefinitionIdentity,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CanonicalInternalSccEdge {
    pub source_member: u32,
    pub invocation: CanonicalInvocationOccurrence,
    pub edge_kind: CanonicalCallEdgeKind,
    pub target_member: u32,
    pub dispatch_arm: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CanonicalExternalDependency {
    pub source_member: u32,
    pub invocation: CanonicalInvocationOccurrence,
    pub edge_kind: CanonicalCallEdgeKind,
    pub target: CanonicalDefinitionIdentity,
    pub dispatch_arm: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CanonicalOpenDependency {
    pub source_member: u32,
    pub invocation: CanonicalInvocationOccurrence,
    pub protocol: CanonicalCallableProtocolIdentity,
    pub kind: OpenDependencyKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanonicalOperationalSccRecord {
    pub members: Box<[CanonicalSccMember]>,
    pub completeness: CallTopologyCompleteness,
    pub internal_edges: Box<[CanonicalInternalSccEdge]>,
    pub external_dependencies: Box<[CanonicalExternalDependency]>,
    pub open_dependencies: Box<[CanonicalOpenDependency]>,
    pub canonical_bytes: Box<[u8]>,
    pub fingerprint: OperationalSccFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CanonicalCondensationDependency {
    /// The SCC containing the caller.
    pub dependent: OperationalSccId,
    /// The SCC containing the callee.
    pub dependency: OperationalSccId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperationalSccAuthorityLimits {
    pub maximum_scc_count: usize,
    pub maximum_canonical_edge_records: usize,
    pub maximum_canonical_bytes: usize,
    pub maximum_condensation_dependencies: usize,
}

impl Default for OperationalSccAuthorityLimits {
    fn default() -> Self {
        Self {
            maximum_scc_count: 16_384,
            maximum_canonical_edge_records: 262_144,
            maximum_canonical_bytes: 64 * 1024 * 1024,
            maximum_condensation_dependencies: 262_144,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperationalSccAuthorityResource {
    SccCount,
    CanonicalEdgeRecords,
    CanonicalBytes,
    CondensationDependencies,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum OperationalSccAuthorityError {
    #[error("definition {0:?} has no canonical W1-CM identity")]
    MissingCanonicalDefinitionIdentity(DefId),
    #[error("callable protocol has no canonical W1-CM identity")]
    MissingCanonicalCallableProtocolIdentity,
    #[error("definition {0:?} has no frozen SCC membership")]
    MissingSccMembership(DefId),
    #[error("definition {0:?} occurs more than once in one frozen SCC")]
    DuplicateSccMember(DefId),
    #[error("definition {0:?} occurs in more than one frozen SCC")]
    DefinitionInMultipleSccs(DefId),
    #[error("definition {0:?} is absent from frozen SCC authority")]
    MissingDefinitionFromSccAuthority(DefId),
    #[error("call site in {0:?} has no structural occurrence authority")]
    MissingInvocationOccurrence(DefId),
    #[error("an internal SCC edge targets a definition outside the component")]
    InternalEdgeTargetOutsideScc,
    #[error("an external SCC edge targets a definition inside the component")]
    ExternalEdgeTargetInsideScc,
    #[error("a closed candidate dependency is duplicated or noncanonical")]
    ClosedCandidateMissingFromDependencyGraph,
    #[error("a traversal candidate dependency is duplicated or noncanonical")]
    TraversalCandidateMissingFromDependencyGraph,
    #[error("frozen SCC completeness disagrees with reconstructed open dependencies")]
    SccCompletenessMismatch,
    #[error("frozen W1-CM SCC authority disagrees with its concrete dependency graph")]
    SccAuthorityMismatch,
    #[error("the SCC condensation graph contains a cycle")]
    CondensationCycleDetected,
    #[error("canonical SCC member ordering is not stable-identity order")]
    NonCanonicalMemberOrder,
    #[error("canonical SCC dependency ordering is not deterministic")]
    NonCanonicalDependencyOrder,
    #[error("one SCC fingerprint identifies unequal canonical bytes")]
    CanonicalSccIdentityCollision,
    #[error("an arena-local identity entered canonical SCC encoding")]
    ArenaLocalIdentityInCanonicalEncoding,
    #[error("two frozen SCCs have identical canonical identity")]
    DuplicateCanonicalSccIdentity,
    #[error("canonical SCC encoding length exceeds u64")]
    CanonicalLengthOverflow,
    #[error("canonical SCC authority exceeded {resource:?} budget {budget}")]
    OperationalSccAuthorityBudgetExceeded {
        resource: OperationalSccAuthorityResource,
        budget: usize,
    },
}

#[derive(Clone, Debug)]
pub struct CanonicalSccOperationalAuthority {
    records: PrimaryMap<OperationalSccId, CanonicalOperationalSccRecord>,
    by_frozen_scc: SecondaryMap<CallableRecursionSccId, Option<OperationalSccId>>,
    by_definition: SecondaryMap<DefId, Option<OperationalSccId>>,
    condensation_dependencies: Box<[CanonicalCondensationDependency]>,
    /// Callees precede callers. EA-3C consumes this order.
    sink_first_resolution_order: Box<[OperationalSccId]>,
}

impl CanonicalSccOperationalAuthority {
    pub fn build(
        program: &CallableMaterializedMonoCatProgram,
    ) -> Result<Self, OperationalSccAuthorityError> {
        Self::build_with_limits(program, OperationalSccAuthorityLimits::default())
    }

    pub fn build_with_limits(
        program: &CallableMaterializedMonoCatProgram,
        limits: OperationalSccAuthorityLimits,
    ) -> Result<Self, OperationalSccAuthorityError> {
        build_authority(
            program.module(),
            program.callable_topology(),
            limits,
            operational_scc_fingerprint,
        )
    }

    pub fn record(&self, id: OperationalSccId) -> Option<&CanonicalOperationalSccRecord> {
        self.records.get(id)
    }

    pub fn records(&self) -> &PrimaryMap<OperationalSccId, CanonicalOperationalSccRecord> {
        &self.records
    }

    pub fn for_definition(&self, definition: DefId) -> Option<OperationalSccId> {
        self.by_definition.get(definition).and_then(|entry| *entry)
    }

    pub fn for_frozen_scc(&self, scc: CallableRecursionSccId) -> Option<OperationalSccId> {
        self.by_frozen_scc.get(scc).and_then(|entry| *entry)
    }

    pub fn condensation_dependencies(&self) -> &[CanonicalCondensationDependency] {
        &self.condensation_dependencies
    }

    pub fn sink_first_resolution_order(&self) -> &[OperationalSccId] {
        &self.sink_first_resolution_order
    }
}

struct StagedScc {
    frozen: CallableRecursionSccId,
    member_definitions: Box<[DefId]>,
    record: CanonicalOperationalSccRecord,
}

fn build_authority(
    module: &MonoCatModule,
    topology: &CallableTopology,
    limits: OperationalSccAuthorityLimits,
    fingerprint: fn(&[u8]) -> OperationalSccFingerprint,
) -> Result<CanonicalSccOperationalAuthority, OperationalSccAuthorityError> {
    if topology.recursion_sccs().len() > limits.maximum_scc_count {
        return Err(budget_error(
            OperationalSccAuthorityResource::SccCount,
            limits.maximum_scc_count,
        ));
    }

    let mut frozen_membership = SecondaryMap::new();
    let mut staged = Vec::with_capacity(topology.recursion_sccs().len());
    let mut total_edges = 0usize;
    let mut total_bytes = 0usize;

    for (frozen, scc) in topology.recursion_sccs().iter() {
        let mut members = Vec::with_capacity(scc.members.len());
        let mut member_seen = BTreeSet::new();
        for definition in &scc.members {
            if !member_seen.insert(*definition) {
                return Err(OperationalSccAuthorityError::DuplicateSccMember(
                    *definition,
                ));
            }
            if frozen_membership
                .get(*definition)
                .and_then(|entry| *entry)
                .is_some()
            {
                return Err(OperationalSccAuthorityError::DefinitionInMultipleSccs(
                    *definition,
                ));
            }
            if module.definitions.get(*definition).is_none() {
                return Err(
                    OperationalSccAuthorityError::MissingDefinitionFromSccAuthority(*definition),
                );
            }
            let identity = topology
                .canonical_definition_identity(*definition)
                .ok_or(
                    OperationalSccAuthorityError::MissingCanonicalDefinitionIdentity(*definition),
                )?
                .clone();
            members.push((*definition, identity));
            frozen_membership[*definition] = Some(frozen);
        }
        members.sort_by(|left, right| left.1.cmp(&right.1));
        if members.windows(2).any(|pair| pair[0].1 >= pair[1].1) {
            return Err(OperationalSccAuthorityError::NonCanonicalMemberOrder);
        }
        let member_ordinal = members
            .iter()
            .enumerate()
            .map(|(ordinal, (definition, _))| (*definition, ordinal as u32))
            .collect::<BTreeMap<_, _>>();

        let mut internal = Vec::new();
        let mut external = Vec::new();
        let mut open = Vec::new();
        for call in topology.call_sites().values() {
            let Some(&source_member) = member_ordinal.get(&call.owner_definition) else {
                continue;
            };
            let occurrences = topology
                .structural_occurrences()
                .at(call.owner_definition, call.node)
                .ok_or(OperationalSccAuthorityError::MissingInvocationOccurrence(
                    call.owner_definition,
                ))?;
            if occurrences.is_empty() {
                return Err(OperationalSccAuthorityError::MissingInvocationOccurrence(
                    call.owner_definition,
                ));
            }
            match &call.edge {
                CallableEdge::Direct(target) => {
                    for occurrence in occurrences {
                        push_concrete_edge(
                            topology,
                            frozen,
                            source_member,
                            occurrence,
                            CanonicalCallEdgeKind::Direct,
                            *target,
                            None,
                            &member_ordinal,
                            &mut internal,
                            &mut external,
                        )?;
                    }
                }
                CallableEdge::RecursiveCurrent(target) => {
                    for occurrence in occurrences {
                        push_concrete_edge(
                            topology,
                            frozen,
                            source_member,
                            occurrence,
                            CanonicalCallEdgeKind::RecursiveCurrent,
                            *target,
                            None,
                            &member_ordinal,
                            &mut internal,
                            &mut external,
                        )?;
                    }
                }
                CallableEdge::Indirect {
                    protocol,
                    closed_candidates: None,
                } => {
                    let protocol = topology
                        .canonical_protocol_identity(*protocol)
                        .ok_or(
                            OperationalSccAuthorityError::MissingCanonicalCallableProtocolIdentity,
                        )?
                        .clone();
                    for occurrence in occurrences {
                        open.push(CanonicalOpenDependency {
                            source_member,
                            invocation: occurrence_identity(occurrence),
                            protocol: protocol.clone(),
                            kind: OpenDependencyKind::IndirectCall,
                        });
                    }
                }
                CallableEdge::Indirect {
                    closed_candidates: Some(candidates),
                    ..
                } => {
                    let candidates = canonical_candidates(topology, candidates)?;
                    for occurrence in occurrences {
                        for (arm, (target, _)) in candidates.iter().enumerate() {
                            push_concrete_edge(
                                topology,
                                frozen,
                                source_member,
                                occurrence,
                                CanonicalCallEdgeKind::ClosedIndirectCandidate,
                                *target,
                                Some(arm as u32),
                                &member_ordinal,
                                &mut internal,
                                &mut external,
                            )?;
                        }
                    }
                }
            }
        }

        for traversal in topology.traversal_invocations() {
            let Some(&source_member) = member_ordinal.get(&traversal.owner_definition) else {
                continue;
            };
            match &traversal.candidates {
                CallableCandidateKnowledge::Closed { candidates } => {
                    let definitions = candidates
                        .iter()
                        .map(|candidate| candidate.definition)
                        .collect::<Vec<_>>();
                    let candidates = canonical_candidates(topology, &definitions).map_err(|error| {
                        match error {
                            OperationalSccAuthorityError::ClosedCandidateMissingFromDependencyGraph =>
                                OperationalSccAuthorityError::TraversalCandidateMissingFromDependencyGraph,
                            other => other,
                        }
                    })?;
                    for (arm, (target, _)) in candidates.iter().enumerate() {
                        push_concrete_edge(
                            topology,
                            frozen,
                            source_member,
                            &traversal.structural_occurrence,
                            CanonicalCallEdgeKind::ClosedTraversalCandidate,
                            *target,
                            Some(arm as u32),
                            &member_ordinal,
                            &mut internal,
                            &mut external,
                        )?;
                    }
                }
                CallableCandidateKnowledge::Open => {
                    let protocol = topology
                        .canonical_protocol_identity(traversal.callable_protocol)
                        .ok_or(
                            OperationalSccAuthorityError::MissingCanonicalCallableProtocolIdentity,
                        )?
                        .clone();
                    let kind = match traversal.primitive {
                        PrimitiveId::OptionMap => OpenDependencyKind::OptionTraversalCallback,
                        PrimitiveId::VectorMap => OpenDependencyKind::VectorTraversalCallback,
                        _ => return Err(OperationalSccAuthorityError::SccAuthorityMismatch),
                    };
                    open.push(CanonicalOpenDependency {
                        source_member,
                        invocation: occurrence_identity(&traversal.structural_occurrence),
                        protocol,
                        kind,
                    });
                }
            }
        }

        internal.sort();
        external.sort();
        open.sort();
        if has_duplicates(&internal) || has_duplicates(&external) || has_duplicates(&open) {
            return Err(OperationalSccAuthorityError::NonCanonicalDependencyOrder);
        }
        let reconstructed_completeness = if open.is_empty() {
            CallTopologyCompleteness::Closed
        } else {
            CallTopologyCompleteness::ContainsOpenIndirect
        };
        if reconstructed_completeness != scc.completeness {
            return Err(OperationalSccAuthorityError::SccCompletenessMismatch);
        }
        let reconstructed_recursive = scc.members.len() > 1 || !internal.is_empty();
        if reconstructed_recursive != scc.recursive {
            return Err(OperationalSccAuthorityError::SccAuthorityMismatch);
        }

        total_edges = total_edges
            .checked_add(internal.len())
            .and_then(|count| count.checked_add(external.len()))
            .and_then(|count| count.checked_add(open.len()))
            .ok_or_else(|| {
                budget_error(
                    OperationalSccAuthorityResource::CanonicalEdgeRecords,
                    limits.maximum_canonical_edge_records,
                )
            })?;
        if total_edges > limits.maximum_canonical_edge_records {
            return Err(budget_error(
                OperationalSccAuthorityResource::CanonicalEdgeRecords,
                limits.maximum_canonical_edge_records,
            ));
        }

        let canonical_members = members
            .iter()
            .enumerate()
            .map(|(ordinal, (_, definition))| CanonicalSccMember {
                ordinal: ordinal as u32,
                definition: definition.clone(),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let canonical_bytes = encode_scc(
            scc.completeness,
            &canonical_members,
            &internal,
            &external,
            &open,
        )?;
        total_bytes = total_bytes
            .checked_add(canonical_bytes.len())
            .ok_or_else(|| {
                budget_error(
                    OperationalSccAuthorityResource::CanonicalBytes,
                    limits.maximum_canonical_bytes,
                )
            })?;
        if total_bytes > limits.maximum_canonical_bytes {
            return Err(budget_error(
                OperationalSccAuthorityResource::CanonicalBytes,
                limits.maximum_canonical_bytes,
            ));
        }
        let fingerprint = fingerprint(&canonical_bytes);
        staged.push(StagedScc {
            frozen,
            member_definitions: members
                .into_iter()
                .map(|(definition, _)| definition)
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            record: CanonicalOperationalSccRecord {
                members: canonical_members,
                completeness: scc.completeness,
                internal_edges: internal.into_boxed_slice(),
                external_dependencies: external.into_boxed_slice(),
                open_dependencies: open.into_boxed_slice(),
                canonical_bytes: canonical_bytes.into_boxed_slice(),
                fingerprint,
            },
        });
    }

    for definition in module.definitions.keys() {
        if frozen_membership
            .get(definition)
            .and_then(|entry| *entry)
            .is_none()
        {
            return Err(
                OperationalSccAuthorityError::MissingDefinitionFromSccAuthority(definition),
            );
        }
        if topology.scc_for_definition(definition)
            != frozen_membership.get(definition).and_then(|entry| *entry)
        {
            return Err(OperationalSccAuthorityError::MissingSccMembership(
                definition,
            ));
        }
    }

    staged.sort_by(|left, right| {
        left.record
            .canonical_bytes
            .cmp(&right.record.canonical_bytes)
    });
    let mut fingerprints = BTreeMap::<OperationalSccFingerprint, Box<[u8]>>::new();
    let mut records = PrimaryMap::new();
    let mut by_frozen_scc = SecondaryMap::new();
    let mut by_definition = SecondaryMap::new();
    let mut definition_identity_to_scc = BTreeMap::new();
    for staged_record in staged {
        if let Some(previous) = fingerprints.get(&staged_record.record.fingerprint) {
            if previous.as_ref() != staged_record.record.canonical_bytes.as_ref() {
                return Err(OperationalSccAuthorityError::CanonicalSccIdentityCollision);
            }
            return Err(OperationalSccAuthorityError::DuplicateCanonicalSccIdentity);
        }
        fingerprints.insert(
            staged_record.record.fingerprint,
            staged_record.record.canonical_bytes.clone(),
        );
        let id = records.push(staged_record.record);
        by_frozen_scc[staged_record.frozen] = Some(id);
        for definition in staged_record.member_definitions {
            by_definition[definition] = Some(id);
            definition_identity_to_scc.insert(
                topology
                    .canonical_definition_identity(definition)
                    .ok_or(
                        OperationalSccAuthorityError::MissingCanonicalDefinitionIdentity(
                            definition,
                        ),
                    )?
                    .clone(),
                id,
            );
        }
    }

    let mut dependencies = BTreeSet::new();
    for (dependent, record) in records.iter() {
        for external in &record.external_dependencies {
            let dependency = definition_identity_to_scc
                .get(&external.target)
                .copied()
                .ok_or(OperationalSccAuthorityError::SccAuthorityMismatch)?;
            if dependent == dependency {
                return Err(OperationalSccAuthorityError::ExternalEdgeTargetInsideScc);
            }
            dependencies.insert(CanonicalCondensationDependency {
                dependent,
                dependency,
            });
        }
    }
    if dependencies.len() > limits.maximum_condensation_dependencies {
        return Err(budget_error(
            OperationalSccAuthorityResource::CondensationDependencies,
            limits.maximum_condensation_dependencies,
        ));
    }
    let sink_first_resolution_order = sink_first_order(&records, &dependencies)?;

    Ok(CanonicalSccOperationalAuthority {
        records,
        by_frozen_scc,
        by_definition,
        condensation_dependencies: dependencies.into_iter().collect(),
        sink_first_resolution_order,
    })
}

#[cfg(test)]
pub(crate) fn build_authority_for_test(
    module: &MonoCatModule,
    topology: &CallableTopology,
) -> Result<CanonicalSccOperationalAuthority, OperationalSccAuthorityError> {
    build_authority(
        module,
        topology,
        OperationalSccAuthorityLimits::default(),
        operational_scc_fingerprint,
    )
}

#[cfg(test)]
pub(crate) fn reverse_resolution_order_for_test(authority: &mut CanonicalSccOperationalAuthority) {
    authority.sink_first_resolution_order.reverse();
}

#[cfg(test)]
pub(crate) fn tamper_first_member_identity_for_test(
    authority: &mut CanonicalSccOperationalAuthority,
    scc: OperationalSccId,
) {
    if let Some(record) = authority.records.get_mut(scc)
        && let Some(member) = record.members.first_mut()
    {
        member.definition = CanonicalDefinitionIdentity::new(Box::from([0xEA, 0x3C]));
    }
}

#[cfg(test)]
pub(crate) fn tamper_first_internal_edge_kind_for_test(
    authority: &mut CanonicalSccOperationalAuthority,
) -> bool {
    for (_, record) in authority.records.iter_mut() {
        if let Some(edge) = record.internal_edges.first_mut() {
            edge.edge_kind = match edge.edge_kind {
                CanonicalCallEdgeKind::Direct => CanonicalCallEdgeKind::RecursiveCurrent,
                _ => CanonicalCallEdgeKind::Direct,
            };
            return true;
        }
    }
    false
}

#[cfg(test)]
pub(crate) fn tamper_first_internal_dispatch_arm_for_test(
    authority: &mut CanonicalSccOperationalAuthority,
) -> bool {
    for (_, record) in authority.records.iter_mut() {
        if let Some(edge) = record
            .internal_edges
            .iter_mut()
            .find(|edge| edge.dispatch_arm.is_some())
        {
            edge.dispatch_arm = Some(edge.dispatch_arm.unwrap() ^ 1);
            return true;
        }
    }
    false
}

#[cfg(test)]
pub(crate) fn tamper_first_internal_occurrence_for_test(
    authority: &mut CanonicalSccOperationalAuthority,
) -> bool {
    for (_, record) in authority.records.iter_mut() {
        if let Some(edge) = record.internal_edges.first_mut() {
            let mut path = edge.invocation.path.to_vec();
            path.push(u16::MAX);
            edge.invocation.path = path.into_boxed_slice();
            return true;
        }
    }
    false
}

#[cfg(test)]
pub(crate) fn tamper_first_internal_target_member_for_test(
    authority: &mut CanonicalSccOperationalAuthority,
) -> bool {
    for (_, record) in authority.records.iter_mut() {
        if let Some(edge) = record.internal_edges.first_mut() {
            edge.target_member ^= 1;
            return true;
        }
    }
    false
}

#[cfg(test)]
pub(crate) fn tamper_first_external_edge_kind_for_test(
    authority: &mut CanonicalSccOperationalAuthority,
) -> bool {
    for (_, record) in authority.records.iter_mut() {
        if let Some(edge) = record.external_dependencies.first_mut() {
            edge.edge_kind = match edge.edge_kind {
                CanonicalCallEdgeKind::Direct => CanonicalCallEdgeKind::RecursiveCurrent,
                _ => CanonicalCallEdgeKind::Direct,
            };
            return true;
        }
    }
    false
}

#[cfg(test)]
pub(crate) fn tamper_first_external_target_identity_for_test(
    authority: &mut CanonicalSccOperationalAuthority,
    replacement: CanonicalDefinitionIdentity,
) -> bool {
    for (_, record) in authority.records.iter_mut() {
        if let Some(edge) = record.external_dependencies.first_mut() {
            edge.target = replacement;
            return true;
        }
    }
    false
}

#[cfg(test)]
pub(crate) fn tamper_first_open_dependency_kind_for_test(
    authority: &mut CanonicalSccOperationalAuthority,
) -> bool {
    for (_, record) in authority.records.iter_mut() {
        if let Some(dependency) = record.open_dependencies.first_mut() {
            dependency.kind = match dependency.kind {
                OpenDependencyKind::IndirectCall => OpenDependencyKind::OptionTraversalCallback,
                _ => OpenDependencyKind::IndirectCall,
            };
            return true;
        }
    }
    false
}

#[allow(clippy::too_many_arguments)]
fn push_concrete_edge(
    topology: &CallableTopology,
    source_scc: CallableRecursionSccId,
    source_member: u32,
    occurrence: &[u16],
    edge_kind: CanonicalCallEdgeKind,
    target: DefId,
    dispatch_arm: Option<u32>,
    member_ordinal: &BTreeMap<DefId, u32>,
    internal: &mut Vec<CanonicalInternalSccEdge>,
    external: &mut Vec<CanonicalExternalDependency>,
) -> Result<(), OperationalSccAuthorityError> {
    let target_scc = topology
        .scc_for_definition(target)
        .ok_or(OperationalSccAuthorityError::MissingSccMembership(target))?;
    if target_scc == source_scc {
        let target_member = member_ordinal
            .get(&target)
            .copied()
            .ok_or(OperationalSccAuthorityError::InternalEdgeTargetOutsideScc)?;
        internal.push(CanonicalInternalSccEdge {
            source_member,
            invocation: occurrence_identity(occurrence),
            edge_kind,
            target_member,
            dispatch_arm,
        });
    } else {
        if member_ordinal.contains_key(&target) {
            return Err(OperationalSccAuthorityError::ExternalEdgeTargetInsideScc);
        }
        let target = topology
            .canonical_definition_identity(target)
            .ok_or(OperationalSccAuthorityError::MissingCanonicalDefinitionIdentity(target))?
            .clone();
        external.push(CanonicalExternalDependency {
            source_member,
            invocation: occurrence_identity(occurrence),
            edge_kind,
            target,
            dispatch_arm,
        });
    }
    Ok(())
}

fn canonical_candidates(
    topology: &CallableTopology,
    candidates: &[DefId],
) -> Result<Vec<(DefId, CanonicalDefinitionIdentity)>, OperationalSccAuthorityError> {
    if candidates.is_empty() {
        return Err(OperationalSccAuthorityError::ClosedCandidateMissingFromDependencyGraph);
    }
    let canonical = candidates
        .iter()
        .map(|candidate| {
            topology
                .canonical_definition_identity(*candidate)
                .cloned()
                .map(|identity| (*candidate, identity))
                .ok_or(OperationalSccAuthorityError::MissingCanonicalDefinitionIdentity(*candidate))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if canonical.windows(2).any(|pair| pair[0].1 >= pair[1].1) {
        return Err(OperationalSccAuthorityError::ClosedCandidateMissingFromDependencyGraph);
    }
    Ok(canonical)
}

fn occurrence_identity(path: &[u16]) -> CanonicalInvocationOccurrence {
    CanonicalInvocationOccurrence { path: path.into() }
}

fn has_duplicates<T: Ord>(values: &[T]) -> bool {
    values.windows(2).any(|pair| pair[0] == pair[1])
}

fn encode_scc(
    completeness: CallTopologyCompleteness,
    members: &[CanonicalSccMember],
    internal: &[CanonicalInternalSccEdge],
    external: &[CanonicalExternalDependency],
    open: &[CanonicalOpenDependency],
) -> Result<Vec<u8>, OperationalSccAuthorityError> {
    let mut bytes = b"LOOM\0EFFECT_AUDIT\0CANONICAL_OPERATIONAL_SCC\0".to_vec();
    bytes.extend_from_slice(&SCC_ENCODING_VERSION.to_le_bytes());
    bytes.push(match completeness {
        CallTopologyCompleteness::Closed => 0x01,
        CallTopologyCompleteness::ContainsOpenIndirect => 0x02,
    });
    write_len(&mut bytes, members.len())?;
    for member in members {
        bytes.push(0x10);
        bytes.extend_from_slice(&member.ordinal.to_le_bytes());
        write_bytes(&mut bytes, member.definition.canonical_bytes())?;
    }
    write_len(&mut bytes, internal.len())?;
    for edge in internal {
        bytes.push(0x20);
        bytes.extend_from_slice(&edge.source_member.to_le_bytes());
        write_occurrence(&mut bytes, &edge.invocation)?;
        bytes.push(call_edge_tag(edge.edge_kind));
        write_option_u32(&mut bytes, edge.dispatch_arm);
        bytes.extend_from_slice(&edge.target_member.to_le_bytes());
    }
    write_len(&mut bytes, external.len())?;
    for edge in external {
        bytes.push(0x30);
        bytes.extend_from_slice(&edge.source_member.to_le_bytes());
        write_occurrence(&mut bytes, &edge.invocation)?;
        bytes.push(call_edge_tag(edge.edge_kind));
        write_option_u32(&mut bytes, edge.dispatch_arm);
        write_bytes(&mut bytes, edge.target.canonical_bytes())?;
    }
    write_len(&mut bytes, open.len())?;
    for dependency in open {
        bytes.push(0x40);
        bytes.extend_from_slice(&dependency.source_member.to_le_bytes());
        write_occurrence(&mut bytes, &dependency.invocation)?;
        bytes.push(match dependency.kind {
            OpenDependencyKind::IndirectCall => 0x01,
            OpenDependencyKind::OptionTraversalCallback => 0x02,
            OpenDependencyKind::VectorTraversalCallback => 0x03,
        });
        write_bytes(&mut bytes, dependency.protocol.canonical_bytes())?;
    }
    Ok(bytes)
}

fn call_edge_tag(kind: CanonicalCallEdgeKind) -> u8 {
    match kind {
        CanonicalCallEdgeKind::Direct => 0x01,
        CanonicalCallEdgeKind::RecursiveCurrent => 0x02,
        CanonicalCallEdgeKind::ClosedIndirectCandidate => 0x03,
        CanonicalCallEdgeKind::ClosedTraversalCandidate => 0x04,
    }
}

fn write_occurrence(
    bytes: &mut Vec<u8>,
    occurrence: &CanonicalInvocationOccurrence,
) -> Result<(), OperationalSccAuthorityError> {
    write_len(bytes, occurrence.path.len())?;
    for component in &occurrence.path {
        bytes.extend_from_slice(&component.to_le_bytes());
    }
    Ok(())
}

fn write_option_u32(bytes: &mut Vec<u8>, value: Option<u32>) {
    match value {
        None => bytes.push(0x00),
        Some(value) => {
            bytes.push(0x01);
            bytes.extend_from_slice(&value.to_le_bytes());
        }
    }
}

fn write_len(bytes: &mut Vec<u8>, value: usize) -> Result<(), OperationalSccAuthorityError> {
    let value =
        u64::try_from(value).map_err(|_| OperationalSccAuthorityError::CanonicalLengthOverflow)?;
    bytes.extend_from_slice(&value.to_le_bytes());
    Ok(())
}

fn write_bytes(bytes: &mut Vec<u8>, value: &[u8]) -> Result<(), OperationalSccAuthorityError> {
    write_len(bytes, value.len())?;
    bytes.extend_from_slice(value);
    Ok(())
}

fn operational_scc_fingerprint(bytes: &[u8]) -> OperationalSccFingerprint {
    const OFFSETS: [u64; 4] = [
        0xcbf29ce484222325,
        0x84222325cbf29ce4,
        0x9e3779b185ebca87,
        0xd6e8feb86659fd93,
    ];
    const PRIME: u64 = 0x100000001b3;
    let mut lanes = OFFSETS;
    for (index, byte) in bytes.iter().enumerate() {
        for (lane_index, lane) in lanes.iter_mut().enumerate() {
            *lane ^= u64::from(*byte).wrapping_add((index as u64) << (lane_index + 1));
            *lane = lane.wrapping_mul(PRIME);
        }
    }
    OperationalSccFingerprint(lanes)
}

fn sink_first_order(
    records: &PrimaryMap<OperationalSccId, CanonicalOperationalSccRecord>,
    dependencies: &BTreeSet<CanonicalCondensationDependency>,
) -> Result<Box<[OperationalSccId]>, OperationalSccAuthorityError> {
    let mut remaining = records.keys().collect::<BTreeSet<_>>();
    let mut resolved = BTreeSet::new();
    let mut order = Vec::with_capacity(records.len());
    while !remaining.is_empty() {
        let mut ready = remaining
            .iter()
            .copied()
            .filter(|candidate| {
                dependencies
                    .iter()
                    .filter(|edge| edge.dependent == *candidate)
                    .all(|edge| resolved.contains(&edge.dependency))
            })
            .collect::<Vec<_>>();
        ready.sort_by(|left, right| {
            records[*left]
                .canonical_bytes
                .cmp(&records[*right].canonical_bytes)
        });
        if ready.is_empty() {
            return Err(OperationalSccAuthorityError::CondensationCycleDetected);
        }
        for scc in ready {
            remaining.remove(&scc);
            resolved.insert(scc);
            order.push(scc);
        }
    }
    Ok(order.into_boxed_slice())
}

fn budget_error(
    resource: OperationalSccAuthorityResource,
    budget: usize,
) -> OperationalSccAuthorityError {
    OperationalSccAuthorityError::OperationalSccAuthorityBudgetExceeded { resource, budget }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::callable_materialization::build_topology_for_test;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
    };
    use crate::pcg::ids::{CallableEntrySignatureId, MonoCatId, SemanticObjectId};
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
    use crate::pcg::mono_cat_node::MonoCatNode;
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

    fn authority(
        module: &MonoCatModule,
    ) -> Result<CanonicalSccOperationalAuthority, OperationalSccAuthorityError> {
        let topology = build_topology_for_test(module).unwrap();
        build_authority(
            module,
            &topology,
            OperationalSccAuthorityLimits::default(),
            operational_scc_fingerprint,
        )
    }

    fn record_for<'a>(
        authority: &'a CanonicalSccOperationalAuthority,
        definition: DefId,
    ) -> &'a CanonicalOperationalSccRecord {
        authority
            .record(authority.for_definition(definition).unwrap())
            .unwrap()
    }

    fn singleton(name: &str) -> (MonoCatModule, DefId) {
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let mut module = MonoCatModule::new(graph);
        let definition = add_definition(&mut module, name, DefinitionKind::Function, root);
        (module, definition)
    }

    fn direct_chain(
        reverse_definitions: bool,
        noise_nodes: usize,
        shared_occurrence: bool,
    ) -> (MonoCatModule, DefId, DefId) {
        let mut graph = MonoCatGraph::new();
        for _ in 0..noise_nodes {
            graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        }
        let callee_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let expected_callee = if reverse_definitions {
            DefId::new(1)
        } else {
            DefId::new(0)
        };
        let call = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: expected_callee,
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let caller_root = if shared_occurrence {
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
        let (callee, caller) = if reverse_definitions {
            let caller = add_definition(
                &mut module,
                "chain.caller",
                DefinitionKind::Function,
                caller_root,
            );
            let callee = add_definition(
                &mut module,
                "chain.callee",
                DefinitionKind::Function,
                callee_root,
            );
            (callee, caller)
        } else {
            let callee = add_definition(
                &mut module,
                "chain.callee",
                DefinitionKind::Function,
                callee_root,
            );
            let caller = add_definition(
                &mut module,
                "chain.caller",
                DefinitionKind::Function,
                caller_root,
            );
            (callee, caller)
        };
        (module, callee, caller)
    }

    fn self_recursive() -> (MonoCatModule, DefId) {
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(
            MonoCatNode::CatTailRec {
                func: DefId::new(0),
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let definition = add_definition(
            &mut module,
            "recursive.self",
            DefinitionKind::Function,
            root,
        );
        (module, definition)
    }

    fn mutual_recursion() -> (MonoCatModule, DefId, DefId) {
        let mut graph = MonoCatGraph::new();
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let a_root = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(1),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let b_root = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let a = add_definition(&mut module, "mutual.a", DefinitionKind::Function, a_root);
        let b = add_definition(&mut module, "mutual.b", DefinitionKind::Function, b_root);
        (module, a, b)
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
        let callback_value = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let owner_root = graph.add_node(
            MonoCatNode::CatEval {
                closure: callback_value,
                arguments: smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let callback = add_definition(
            &mut module,
            "closed.callback",
            DefinitionKind::Closure,
            callback_root,
        );
        let owner = add_definition(
            &mut module,
            "closed.owner",
            DefinitionKind::Function,
            owner_root,
        );
        let (protocol, object) = declare_i64_protocol(&mut module, &[callback, owner]);
        annotate_callable(&mut module, callback_value, protocol, object);
        (module, callback, owner)
    }

    fn open_indirect() -> (MonoCatModule, DefId) {
        let mut graph = MonoCatGraph::new();
        let closure = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let root = graph.add_node(
            MonoCatNode::CatEval {
                closure,
                arguments: smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(&mut module, "open.indirect", DefinitionKind::Function, root);
        let (protocol, object) = declare_i64_protocol(&mut module, &[owner]);
        annotate_callable(&mut module, closure, protocol, object);
        module.node_semantic_signatures[argument] = Some(SemanticMorphismSignature {
            source: object,
            target: object,
        });
        (module, owner)
    }

    fn open_traversal(primitive: PrimitiveId) -> (MonoCatModule, DefId) {
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(
            &mut module,
            "open.traversal",
            DefinitionKind::Function,
            root,
        );
        let (protocol, object) = declare_i64_protocol(&mut module, &[owner]);
        let callable = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        let input = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![callable, object]));
        module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
            source: input,
            target: object,
        });
        (module, owner)
    }

    #[test]
    fn acyclic_singleton_has_one_closed_record() {
        let (module, definition) = singleton("singleton");
        let authority = authority(&module).unwrap();
        let record = record_for(&authority, definition);
        assert_eq!(authority.records().len(), 1);
        assert_eq!(record.completeness, CallTopologyCompleteness::Closed);
        assert!(record.internal_edges.is_empty());
        assert!(record.external_dependencies.is_empty());
        assert!(record.open_dependencies.is_empty());
    }

    #[test]
    fn direct_self_recursion_uses_member_ordinal() {
        let (module, definition) = self_recursive();
        let authority = authority(&module).unwrap();
        let record = record_for(&authority, definition);
        assert_eq!(record.members.len(), 1);
        assert_eq!(record.internal_edges.len(), 1);
        assert_eq!(record.internal_edges[0].source_member, 0);
        assert_eq!(record.internal_edges[0].target_member, 0);
        assert_eq!(
            record.internal_edges[0].edge_kind,
            CanonicalCallEdgeKind::RecursiveCurrent
        );
    }

    #[test]
    fn mutual_recursion_has_stable_member_order_and_internal_edges() {
        let (module, a, b) = mutual_recursion();
        let authority = authority(&module).unwrap();
        assert_eq!(authority.for_definition(a), authority.for_definition(b));
        let record = record_for(&authority, a);
        assert_eq!(record.members.len(), 2);
        assert_eq!(record.internal_edges.len(), 2);
        assert!(
            record
                .members
                .windows(2)
                .all(|pair| pair[0].definition < pair[1].definition)
        );
    }

    #[test]
    fn definition_arena_reordering_preserves_each_scc_bytes() {
        let (first, first_callee, first_caller) = direct_chain(false, 0, false);
        let (second, second_callee, second_caller) = direct_chain(true, 0, false);
        let first = authority(&first).unwrap();
        let second = authority(&second).unwrap();
        assert_eq!(
            record_for(&first, first_callee).canonical_bytes,
            record_for(&second, second_callee).canonical_bytes
        );
        assert_eq!(
            record_for(&first, first_caller).canonical_bytes,
            record_for(&second, second_caller).canonical_bytes
        );
    }

    #[test]
    fn closed_candidate_and_backedge_share_one_scc() {
        let (module, callback, owner) = closed_candidate_cycle();
        let authority = authority(&module).unwrap();
        assert_eq!(
            authority.for_definition(callback),
            authority.for_definition(owner)
        );
        let record = record_for(&authority, owner);
        assert_eq!(record.internal_edges.len(), 2);
        assert!(record.internal_edges.iter().any(|edge| {
            edge.edge_kind == CanonicalCallEdgeKind::ClosedIndirectCandidate
                && edge.dispatch_arm == Some(0)
        }));
    }

    #[test]
    fn shared_call_node_produces_two_distinct_occurrence_edges() {
        let (module, _, caller) = direct_chain(false, 0, true);
        let authority = authority(&module).unwrap();
        let record = record_for(&authority, caller);
        assert_eq!(record.external_dependencies.len(), 2);
        assert_eq!(
            record.external_dependencies[0].invocation.path.as_ref(),
            [0]
        );
        assert_eq!(
            record.external_dependencies[1].invocation.path.as_ref(),
            [1]
        );
    }

    #[test]
    fn external_dependency_builds_one_condensation_edge_and_sink_first_order() {
        let (module, callee, caller) = direct_chain(false, 0, false);
        let authority = authority(&module).unwrap();
        let callee_scc = authority.for_definition(callee).unwrap();
        let caller_scc = authority.for_definition(caller).unwrap();
        assert_eq!(
            authority.condensation_dependencies(),
            &[CanonicalCondensationDependency {
                dependent: caller_scc,
                dependency: callee_scc,
            }]
        );
        assert_eq!(
            authority.sink_first_resolution_order(),
            &[callee_scc, caller_scc]
        );
    }

    #[test]
    fn changing_external_target_identity_changes_caller_bytes() {
        let (first_module, _, first_caller) = direct_chain(false, 0, false);
        let first = authority(&first_module).unwrap();
        let mut second_module = first_module.clone();
        second_module.definitions[DefId::new(0)].name = "different.callee".into();
        let second = authority(&second_module).unwrap();
        assert_ne!(
            record_for(&first, first_caller).canonical_bytes,
            record_for(&second, first_caller).canonical_bytes
        );
    }

    #[test]
    fn local_node_id_noise_does_not_change_scc_bytes() {
        let (first_module, first_callee, first_caller) = direct_chain(false, 0, false);
        let (second_module, second_callee, second_caller) = direct_chain(false, 11, false);
        let first = authority(&first_module).unwrap();
        let second = authority(&second_module).unwrap();
        assert_eq!(
            record_for(&first, first_callee).canonical_bytes,
            record_for(&second, second_callee).canonical_bytes
        );
        assert_eq!(
            record_for(&first, first_caller).canonical_bytes,
            record_for(&second, second_caller).canonical_bytes
        );
    }

    #[test]
    fn equal_topology_with_distinct_definition_identity_stays_distinct() {
        let (first_module, first_definition) = singleton("first");
        let (second_module, second_definition) = singleton("second");
        let first = authority(&first_module).unwrap();
        let second = authority(&second_module).unwrap();
        assert_ne!(
            record_for(&first, first_definition).canonical_bytes,
            record_for(&second, second_definition).canonical_bytes
        );
    }

    #[test]
    fn open_indirect_is_explicit_and_creates_no_condensation_node() {
        let (module, owner) = open_indirect();
        let authority = authority(&module).unwrap();
        let record = record_for(&authority, owner);
        assert_eq!(
            record.completeness,
            CallTopologyCompleteness::ContainsOpenIndirect
        );
        assert_eq!(record.open_dependencies.len(), 1);
        assert_eq!(
            record.open_dependencies[0].kind,
            OpenDependencyKind::IndirectCall
        );
        assert_eq!(authority.records().len(), 1);
        assert!(authority.condensation_dependencies().is_empty());
    }

    #[test]
    fn option_traversal_open_dependency_is_typed() {
        let (module, owner) = open_traversal(PrimitiveId::OptionMap);
        let authority = authority(&module).unwrap();
        assert_eq!(
            record_for(&authority, owner).open_dependencies[0].kind,
            OpenDependencyKind::OptionTraversalCallback
        );
    }

    #[test]
    fn vector_traversal_open_dependency_is_typed() {
        let (module, owner) = open_traversal(PrimitiveId::VectorMap);
        let authority = authority(&module).unwrap();
        assert_eq!(
            record_for(&authority, owner).open_dependencies[0].kind,
            OpenDependencyKind::VectorTraversalCallback
        );
    }

    #[test]
    fn parallel_external_occurrences_do_not_duplicate_condensation_edges() {
        let (module, _, caller) = direct_chain(false, 0, true);
        let authority = authority(&module).unwrap();
        assert_eq!(
            record_for(&authority, caller).external_dependencies.len(),
            2
        );
        assert_eq!(authority.condensation_dependencies().len(), 1);
    }

    #[test]
    fn edge_occurrence_and_candidate_arm_are_canonical_byte_authority() {
        let identity = CanonicalDefinitionIdentity::new(Box::from([1, 2, 3]));
        let members = vec![CanonicalSccMember {
            ordinal: 0,
            definition: identity.clone(),
        }];
        let base = CanonicalExternalDependency {
            source_member: 0,
            invocation: CanonicalInvocationOccurrence {
                path: Box::new([1]),
            },
            edge_kind: CanonicalCallEdgeKind::ClosedIndirectCandidate,
            target: identity,
            dispatch_arm: Some(0),
        };
        let first = encode_scc(
            CallTopologyCompleteness::Closed,
            &members,
            &[],
            &[base.clone()],
            &[],
        )
        .unwrap();
        let mut occurrence_changed = base.clone();
        occurrence_changed.invocation.path = Box::new([2]);
        let second = encode_scc(
            CallTopologyCompleteness::Closed,
            &members,
            &[],
            &[occurrence_changed],
            &[],
        )
        .unwrap();
        let mut arm_changed = base;
        arm_changed.dispatch_arm = Some(1);
        let third = encode_scc(
            CallTopologyCompleteness::Closed,
            &members,
            &[],
            &[arm_changed],
            &[],
        )
        .unwrap();
        assert_ne!(first, second);
        assert_ne!(first, third);
    }

    #[test]
    fn multiple_candidate_arms_remain_distinct_records() {
        let first_target = CanonicalDefinitionIdentity::new(Box::from([0x11]));
        let second_target = CanonicalDefinitionIdentity::new(Box::from([0x22]));
        let invocation = CanonicalInvocationOccurrence {
            path: Box::new([3, 1]),
        };
        let dependencies = [
            CanonicalExternalDependency {
                source_member: 0,
                invocation: invocation.clone(),
                edge_kind: CanonicalCallEdgeKind::ClosedIndirectCandidate,
                target: first_target,
                dispatch_arm: Some(0),
            },
            CanonicalExternalDependency {
                source_member: 0,
                invocation,
                edge_kind: CanonicalCallEdgeKind::ClosedIndirectCandidate,
                target: second_target,
                dispatch_arm: Some(1),
            },
        ];
        assert_ne!(dependencies[0], dependencies[1]);
        let members = [CanonicalSccMember {
            ordinal: 0,
            definition: CanonicalDefinitionIdentity::new(Box::from([0x01])),
        }];
        let bytes = encode_scc(
            CallTopologyCompleteness::Closed,
            &members,
            &[],
            &dependencies,
            &[],
        )
        .unwrap();
        assert!(!bytes.is_empty());
    }

    #[test]
    fn duplicate_closed_candidate_identity_fails_closed() {
        let (module, definition) = singleton("duplicate.candidate");
        let topology = build_topology_for_test(&module).unwrap();
        assert_eq!(
            canonical_candidates(&topology, &[definition, definition]).unwrap_err(),
            OperationalSccAuthorityError::ClosedCandidateMissingFromDependencyGraph
        );
    }

    #[test]
    fn reversed_closed_candidate_identity_order_is_rejected_not_repaired() {
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let mut module = MonoCatModule::new(graph);
        let first = add_definition(
            &mut module,
            "candidate.alpha",
            DefinitionKind::Function,
            root,
        );
        let second = add_definition(
            &mut module,
            "candidate.omega",
            DefinitionKind::Function,
            root,
        );
        let topology = build_topology_for_test(&module).unwrap();
        let mut candidates = vec![first, second];
        candidates.sort_by(|left, right| {
            topology
                .canonical_definition_identity(*left)
                .cmp(&topology.canonical_definition_identity(*right))
        });
        candidates.reverse();
        assert_eq!(
            canonical_candidates(&topology, &candidates).unwrap_err(),
            OperationalSccAuthorityError::ClosedCandidateMissingFromDependencyGraph
        );
    }

    #[test]
    fn member_ordinal_mutation_changes_canonical_bytes() {
        let identity = CanonicalDefinitionIdentity::new(Box::from([0x44]));
        let first = [CanonicalSccMember {
            ordinal: 0,
            definition: identity.clone(),
        }];
        let second = [CanonicalSccMember {
            ordinal: 1,
            definition: identity,
        }];
        assert_ne!(
            encode_scc(CallTopologyCompleteness::Closed, &first, &[], &[], &[]).unwrap(),
            encode_scc(CallTopologyCompleteness::Closed, &second, &[], &[], &[]).unwrap()
        );
    }

    #[test]
    fn fingerprint_reconstructs_from_complete_canonical_bytes() {
        let (module, definition) = singleton("fingerprint");
        let authority = authority(&module).unwrap();
        let record = record_for(&authority, definition);
        assert_eq!(
            record.fingerprint,
            operational_scc_fingerprint(&record.canonical_bytes)
        );
    }

    #[test]
    fn condensation_cycle_is_rejected_without_merging() {
        let (first_module, first_definition) = singleton("cycle.first");
        let first_topology = build_topology_for_test(&first_module).unwrap();
        let first_record = build_authority(
            &first_module,
            &first_topology,
            OperationalSccAuthorityLimits::default(),
            operational_scc_fingerprint,
        )
        .unwrap()
        .record(OperationalSccId::new(0))
        .unwrap()
        .clone();
        let (second_module, _) = singleton("cycle.second");
        let second_topology = build_topology_for_test(&second_module).unwrap();
        let second_record = build_authority(
            &second_module,
            &second_topology,
            OperationalSccAuthorityLimits::default(),
            operational_scc_fingerprint,
        )
        .unwrap()
        .record(OperationalSccId::new(0))
        .unwrap()
        .clone();
        let _ = first_definition;
        let mut records = PrimaryMap::new();
        let first = records.push(first_record);
        let second = records.push(second_record);
        let dependencies = BTreeSet::from([
            CanonicalCondensationDependency {
                dependent: first,
                dependency: second,
            },
            CanonicalCondensationDependency {
                dependent: second,
                dependency: first,
            },
        ]);
        assert_eq!(
            sink_first_order(&records, &dependencies),
            Err(OperationalSccAuthorityError::CondensationCycleDetected)
        );
    }

    #[test]
    fn forced_fingerprint_collision_fails_closed_on_unequal_bytes() {
        fn collide(_: &[u8]) -> OperationalSccFingerprint {
            OperationalSccFingerprint([7; 4])
        }
        let (module, _, _) = direct_chain(false, 0, false);
        let topology = build_topology_for_test(&module).unwrap();
        assert!(matches!(
            build_authority(
                &module,
                &topology,
                OperationalSccAuthorityLimits::default(),
                collide,
            ),
            Err(OperationalSccAuthorityError::CanonicalSccIdentityCollision)
        ));
    }

    #[test]
    fn each_resource_budget_is_analysis_only_and_fails_transactionally() {
        let (module, _, _) = direct_chain(false, 0, false);
        let topology = build_topology_for_test(&module).unwrap();
        for (limits, resource) in [
            (
                OperationalSccAuthorityLimits {
                    maximum_scc_count: 1,
                    ..Default::default()
                },
                OperationalSccAuthorityResource::SccCount,
            ),
            (
                OperationalSccAuthorityLimits {
                    maximum_canonical_edge_records: 0,
                    ..Default::default()
                },
                OperationalSccAuthorityResource::CanonicalEdgeRecords,
            ),
            (
                OperationalSccAuthorityLimits {
                    maximum_canonical_bytes: 0,
                    ..Default::default()
                },
                OperationalSccAuthorityResource::CanonicalBytes,
            ),
            (
                OperationalSccAuthorityLimits {
                    maximum_condensation_dependencies: 0,
                    ..Default::default()
                },
                OperationalSccAuthorityResource::CondensationDependencies,
            ),
        ] {
            assert!(matches!(
                build_authority(&module, &topology, limits, operational_scc_fingerprint),
                Err(OperationalSccAuthorityError::OperationalSccAuthorityBudgetExceeded {
                    resource: found,
                    ..
                }) if found == resource
            ));
        }
    }
}
