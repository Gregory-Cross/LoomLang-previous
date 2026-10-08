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
    CallableTopologyFingerprint, CanonicalCallableProtocolIdentity, CanonicalDefinitionIdentity,
};
use crate::pcg::ids::{CallableRecursionSccId, DefId};
use crate::pcg::module::MonoCatModule;
use crate::pcg::primitive::PrimitiveId;
use cranelift_entity::{PrimaryMap, SecondaryMap, entity_impl};
use std::collections::{BTreeMap, BTreeSet};

const SCC_ENCODING_DOMAIN: &[u8] = b"LOOM\0EFFECT_AUDIT\0CANONICAL_OPERATIONAL_SCC\0";
const SCC_ENCODING_VERSION: u16 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OperationalSccId(u32);
entity_impl!(OperationalSccId, "operational-scc");

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CanonicalInvocationOccurrence {
    pub path: Box<[u16]>,
    /// Exact W1-CM V4 callable-component coordinate. Ordinary calls use the
    /// empty path; traversal callbacks retain the published component path.
    pub callback_component_path: Box<[u16]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CanonicalTraversalKind {
    OptionMap,
    VectorMap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CanonicalCallEdgeKind {
    Direct,
    RecursiveCurrent,
    ClosedIndirectCandidate,
    ClosedTraversalCandidate { kind: CanonicalTraversalKind },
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
    pub maximum_reconstruction_work: usize,
}

impl Default for OperationalSccAuthorityLimits {
    fn default() -> Self {
        Self {
            maximum_scc_count: 16_384,
            maximum_canonical_edge_records: 262_144,
            maximum_canonical_bytes: 64 * 1024 * 1024,
            maximum_condensation_dependencies: 262_144,
            maximum_reconstruction_work: 1_048_576,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperationalSccAuthorityResource {
    SccCount,
    CanonicalEdgeRecords,
    CanonicalBytes,
    CondensationDependencies,
    ReconstructionWork,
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
    #[error("a traversal candidate arm ordinal is not the dense W1-CM dispatch ordinal")]
    TraversalCandidateArmMismatch,
    #[error("a closed candidate does not implement the invocation protocol")]
    CandidateProtocolMismatch,
    #[error("EA-3B V2 authority is paired with a different W1-CM V4 topology")]
    SourceTopologyMismatch,
    #[error("independent EA-3B V2 reconstruction disagrees with stored authority")]
    IndependentReconstructionMismatch,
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

/// EA-3B V2 authority is inseparably bound to the complete W1-CM V4 source
/// bytes. The topology fingerprint is retained only as a checked lookup hint.
#[derive(Clone, Debug)]
pub struct ExactCallableTopologyWitness {
    canonical_bytes: Box<[u8]>,
    fingerprint: CallableTopologyFingerprint,
}

#[derive(Clone, Debug)]
pub struct CanonicalSccOperationalAuthorityV2 {
    source_topology: ExactCallableTopologyWitness,
    records: PrimaryMap<OperationalSccId, CanonicalOperationalSccRecord>,
    by_frozen_scc: SecondaryMap<CallableRecursionSccId, Option<OperationalSccId>>,
    by_definition: SecondaryMap<DefId, Option<OperationalSccId>>,
    condensation_dependencies: Box<[CanonicalCondensationDependency]>,
    /// Callees precede callers. EA-3C consumes this order.
    sink_first_resolution_order: Box<[OperationalSccId]>,
}

/// Compatibility spelling for already-implemented EA-3C code. There is no V1
/// constructor or runtime upgrade path; this alias always denotes V2.
pub type CanonicalSccOperationalAuthority = CanonicalSccOperationalAuthorityV2;

impl CanonicalSccOperationalAuthorityV2 {
    pub fn build(
        program: &CallableMaterializedMonoCatProgram,
    ) -> Result<Self, OperationalSccAuthorityError> {
        Self::build_with_limits(program, OperationalSccAuthorityLimits::default())
    }

    pub fn build_with_limits(
        program: &CallableMaterializedMonoCatProgram,
        limits: OperationalSccAuthorityLimits,
    ) -> Result<Self, OperationalSccAuthorityError> {
        let authority = build_authority(
            program.module(),
            program.callable_topology(),
            limits,
            operational_scc_fingerprint,
        )?;
        authority.validate_reconstruction(program.module(), program.callable_topology(), limits)?;
        Ok(authority)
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

    pub fn source_topology_bytes(&self) -> &[u8] {
        &self.source_topology.canonical_bytes
    }

    pub fn source_topology_fingerprint(&self) -> CallableTopologyFingerprint {
        self.source_topology.fingerprint
    }

    pub fn validate_source(
        &self,
        program: &CallableMaterializedMonoCatProgram,
    ) -> Result<(), OperationalSccAuthorityError> {
        self.validate_source_topology(program.callable_topology())
    }

    fn validate_source_topology(
        &self,
        topology: &CallableTopology,
    ) -> Result<(), OperationalSccAuthorityError> {
        if self.source_topology.canonical_bytes.as_ref() != topology.canonical_bytes() {
            return Err(OperationalSccAuthorityError::SourceTopologyMismatch);
        }
        if self.source_topology.fingerprint != topology.fingerprint() {
            return Err(OperationalSccAuthorityError::SourceTopologyMismatch);
        }
        Ok(())
    }

    /// Reconstructs V2 authority from the frozen W1-CM topology, without
    /// trusting any stored V2 record, index, byte string, or condensation
    /// order, and compares the complete result.
    pub fn validate_against(
        &self,
        program: &CallableMaterializedMonoCatProgram,
    ) -> Result<(), OperationalSccAuthorityError> {
        self.validate_source(program)?;
        self.validate_reconstruction(
            program.module(),
            program.callable_topology(),
            OperationalSccAuthorityLimits::default(),
        )
    }

    fn validate_reconstruction(
        &self,
        module: &MonoCatModule,
        topology: &CallableTopology,
        limits: OperationalSccAuthorityLimits,
    ) -> Result<(), OperationalSccAuthorityError> {
        #[cfg(test)]
        let _g2 = crate::compiler::backend_regression::cap_attrib::scope(
            5,
            "ea3:scc:validate-reconstruction",
            &[
                ("maximum_scc_count", limits.maximum_scc_count),
                (
                    "maximum_canonical_edge_records",
                    limits.maximum_canonical_edge_records,
                ),
                ("maximum_canonical_bytes", limits.maximum_canonical_bytes),
                (
                    "maximum_condensation_dependencies",
                    limits.maximum_condensation_dependencies,
                ),
                (
                    "maximum_reconstruction_work",
                    limits.maximum_reconstruction_work,
                ),
            ],
        );

        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::arithmetic_attempt(
                5,
                4,
                topology.recursion_sccs().len(),
                &[
                    module.definitions.len(),
                    topology.call_sites().len(),
                    topology.traversal_invocations().len(),
                    self.condensation_dependencies.len(),
                ],
                limits.maximum_reconstruction_work,
                &OperationalSccAuthorityError::OperationalSccAuthorityBudgetExceeded {
                    resource: OperationalSccAuthorityResource::ReconstructionWork,
                    budget: limits.maximum_reconstruction_work,
                },
            );
        }
        let work = topology
            .recursion_sccs()
            .len()
            .checked_add(module.definitions.len())
            .and_then(|value| value.checked_add(topology.call_sites().len()))
            .and_then(|value| value.checked_add(topology.traversal_invocations().len()))
            .and_then(|value| value.checked_add(self.condensation_dependencies.len()))
            .ok_or_else(|| {
                budget_error(
                    OperationalSccAuthorityResource::ReconstructionWork,
                    limits.maximum_reconstruction_work,
                )
            })?;

        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::raw(5, 4, work);
        }
        if work > limits.maximum_reconstruction_work {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::refusal(
                    5,
                    4,
                    0,
                    0,
                    Some(work),
                    limits.maximum_reconstruction_work,
                    &(budget_error(
                        OperationalSccAuthorityResource::ReconstructionWork,
                        limits.maximum_reconstruction_work,
                    )),
                );
            }

            return Err(budget_error(
                OperationalSccAuthorityResource::ReconstructionWork,
                limits.maximum_reconstruction_work,
            ));
        }
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::sample(5, 4, work);
        }

        validate_stored_against_topology(self, module, topology)
    }
}

fn validate_stored_against_topology(
    authority: &CanonicalSccOperationalAuthorityV2,
    module: &MonoCatModule,
    topology: &CallableTopology,
) -> Result<(), OperationalSccAuthorityError> {
    if authority.source_topology.canonical_bytes.as_ref() != topology.canonical_bytes()
        || authority.source_topology.fingerprint != topology.fingerprint()
        || authority.records.len() != topology.recursion_sccs().len()
    {
        return Err(OperationalSccAuthorityError::IndependentReconstructionMismatch);
    }

    let mut seen_operational = BTreeSet::new();
    let mut identity_to_operational = BTreeMap::new();
    let mut reconstructed_external = Vec::new();

    for (frozen, scc) in topology.recursion_sccs().iter() {
        let operational = authority
            .for_frozen_scc(frozen)
            .ok_or(OperationalSccAuthorityError::IndependentReconstructionMismatch)?;
        if !seen_operational.insert(operational) {
            return Err(OperationalSccAuthorityError::IndependentReconstructionMismatch);
        }
        let stored = authority
            .record(operational)
            .ok_or(OperationalSccAuthorityError::IndependentReconstructionMismatch)?;

        let mut members = scc
            .members
            .iter()
            .map(|definition| {
                topology
                    .canonical_definition_identity(*definition)
                    .cloned()
                    .map(|identity| (*definition, identity))
                    .ok_or(
                        OperationalSccAuthorityError::MissingCanonicalDefinitionIdentity(
                            *definition,
                        ),
                    )
            })
            .collect::<Result<Vec<_>, _>>()?;
        members.sort_by(|left, right| left.1.cmp(&right.1));
        if members.windows(2).any(|pair| pair[0].1 >= pair[1].1) {
            return Err(OperationalSccAuthorityError::NonCanonicalMemberOrder);
        }
        let canonical_members = members
            .iter()
            .enumerate()
            .map(|(ordinal, (_, identity))| CanonicalSccMember {
                ordinal: ordinal as u32,
                definition: identity.clone(),
            })
            .collect::<Vec<_>>();
        if stored.members.as_ref() != canonical_members {
            return Err(OperationalSccAuthorityError::IndependentReconstructionMismatch);
        }
        let member_ordinal = members
            .iter()
            .enumerate()
            .map(|(ordinal, (definition, identity))| {
                identity_to_operational.insert(identity.clone(), operational);
                if authority.for_definition(*definition) != Some(operational) {
                    return Err(OperationalSccAuthorityError::IndependentReconstructionMismatch);
                }
                Ok((*definition, ordinal as u32))
            })
            .collect::<Result<BTreeMap<_, _>, _>>()?;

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
            for occurrence in occurrences {
                match &call.edge {
                    CallableEdge::Direct(target) => reconstruct_concrete_edge(
                        topology,
                        frozen,
                        source_member,
                        occurrence,
                        &[],
                        CanonicalCallEdgeKind::Direct,
                        *target,
                        None,
                        &member_ordinal,
                        &mut internal,
                        &mut external,
                    )?,
                    CallableEdge::RecursiveCurrent(target) => reconstruct_concrete_edge(
                        topology,
                        frozen,
                        source_member,
                        occurrence,
                        &[],
                        CanonicalCallEdgeKind::RecursiveCurrent,
                        *target,
                        None,
                        &member_ordinal,
                        &mut internal,
                        &mut external,
                    )?,
                    CallableEdge::Indirect {
                        protocol,
                        closed_candidates: None,
                    } => open.push(CanonicalOpenDependency {
                        source_member,
                        invocation: occurrence_identity(occurrence, &[]),
                        protocol: topology
                            .canonical_protocol_identity(*protocol)
                            .cloned()
                            .ok_or(
                            OperationalSccAuthorityError::MissingCanonicalCallableProtocolIdentity,
                        )?,
                        kind: OpenDependencyKind::IndirectCall,
                    }),
                    CallableEdge::Indirect {
                        protocol,
                        closed_candidates: Some(candidates),
                    } => {
                        let candidates = canonical_candidates(topology, candidates)?;
                        for (arm, (target, _)) in candidates.iter().enumerate() {
                            if module.callable_signatures.by_definition[*target] != Some(*protocol)
                            {
                                return Err(
                                    OperationalSccAuthorityError::CandidateProtocolMismatch,
                                );
                            }
                            reconstruct_concrete_edge(
                                topology,
                                frozen,
                                source_member,
                                occurrence,
                                &[],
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
                CallableCandidateKnowledge::Open => open.push(CanonicalOpenDependency {
                    source_member,
                    invocation: occurrence_identity(
                        &traversal.structural_occurrence,
                        &traversal.callback_component_path,
                    ),
                    protocol: topology
                        .canonical_protocol_identity(traversal.callable_protocol)
                        .cloned()
                        .ok_or(
                            OperationalSccAuthorityError::MissingCanonicalCallableProtocolIdentity,
                        )?,
                    kind: match traversal_kind(traversal.primitive)? {
                        CanonicalTraversalKind::OptionMap => {
                            OpenDependencyKind::OptionTraversalCallback
                        }
                        CanonicalTraversalKind::VectorMap => {
                            OpenDependencyKind::VectorTraversalCallback
                        }
                    },
                }),
                CallableCandidateKnowledge::Closed { candidates } => {
                    let definitions = candidates
                        .iter()
                        .enumerate()
                        .map(|(arm, candidate)| {
                            if candidate.ordinal != arm as u32 {
                                return Err(
                                    OperationalSccAuthorityError::TraversalCandidateArmMismatch,
                                );
                            }
                            if module.callable_signatures.by_definition[candidate.definition]
                                != Some(traversal.callable_protocol)
                            {
                                return Err(
                                    OperationalSccAuthorityError::CandidateProtocolMismatch,
                                );
                            }
                            Ok(candidate.definition)
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    let candidates = canonical_candidates(topology, &definitions).map_err(|error| {
                        match error {
                            OperationalSccAuthorityError::ClosedCandidateMissingFromDependencyGraph => OperationalSccAuthorityError::TraversalCandidateMissingFromDependencyGraph,
                            other => other,
                        }
                    })?;
                    let kind = traversal_kind(traversal.primitive)?;
                    for (arm, (target, _)) in candidates.iter().enumerate() {
                        reconstruct_concrete_edge(
                            topology,
                            frozen,
                            source_member,
                            &traversal.structural_occurrence,
                            &traversal.callback_component_path,
                            CanonicalCallEdgeKind::ClosedTraversalCandidate { kind },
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

        internal.sort();
        external.sort();
        open.sort();
        if stored.completeness != scc.completeness
            || stored.internal_edges.as_ref() != internal
            || stored.external_dependencies.as_ref() != external
            || stored.open_dependencies.as_ref() != open
        {
            return Err(OperationalSccAuthorityError::IndependentReconstructionMismatch);
        }
        let canonical_bytes = encode_scc(
            scc.completeness,
            &canonical_members,
            &internal,
            &external,
            &open,
        )?;
        if stored.canonical_bytes.as_ref() != canonical_bytes
            || stored.fingerprint != operational_scc_fingerprint(&canonical_bytes)
        {
            return Err(OperationalSccAuthorityError::IndependentReconstructionMismatch);
        }
        reconstructed_external.push((operational, external));
    }

    if seen_operational.len() != authority.records.len() {
        return Err(OperationalSccAuthorityError::IndependentReconstructionMismatch);
    }
    let mut condensation = BTreeSet::new();
    for (dependent, external) in reconstructed_external {
        for edge in external {
            let dependency = identity_to_operational
                .get(&edge.target)
                .copied()
                .ok_or(OperationalSccAuthorityError::IndependentReconstructionMismatch)?;
            if dependent == dependency {
                return Err(OperationalSccAuthorityError::IndependentReconstructionMismatch);
            }
            condensation.insert(CanonicalCondensationDependency {
                dependent,
                dependency,
            });
        }
    }
    if authority.condensation_dependencies.as_ref()
        != condensation.iter().copied().collect::<Vec<_>>()
        || authority.sink_first_resolution_order.as_ref()
            != sink_first_order(&authority.records, &condensation)?.as_ref()
    {
        return Err(OperationalSccAuthorityError::IndependentReconstructionMismatch);
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn reconstruct_concrete_edge(
    topology: &CallableTopology,
    source_scc: CallableRecursionSccId,
    source_member: u32,
    occurrence: &[u16],
    callback_component_path: &[u16],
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
        internal.push(CanonicalInternalSccEdge {
            source_member,
            invocation: occurrence_identity(occurrence, callback_component_path),
            edge_kind,
            target_member: member_ordinal
                .get(&target)
                .copied()
                .ok_or(OperationalSccAuthorityError::InternalEdgeTargetOutsideScc)?,
            dispatch_arm,
        });
    } else {
        external.push(CanonicalExternalDependency {
            source_member,
            invocation: occurrence_identity(occurrence, callback_component_path),
            edge_kind,
            target: topology
                .canonical_definition_identity(target)
                .cloned()
                .ok_or(OperationalSccAuthorityError::MissingCanonicalDefinitionIdentity(target))?,
            dispatch_arm,
        });
    }
    Ok(())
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
    #[cfg(test)]
    let _g2 = crate::compiler::backend_regression::cap_attrib::scope(
        5,
        "ea3:scc:build-authority",
        &[
            ("maximum_scc_count", limits.maximum_scc_count),
            (
                "maximum_canonical_edge_records",
                limits.maximum_canonical_edge_records,
            ),
            ("maximum_canonical_bytes", limits.maximum_canonical_bytes),
            (
                "maximum_condensation_dependencies",
                limits.maximum_condensation_dependencies,
            ),
            (
                "maximum_reconstruction_work",
                limits.maximum_reconstruction_work,
            ),
        ],
    );

    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::raw(5, 0, topology.recursion_sccs().len());
    }
    if topology.recursion_sccs().len() > limits.maximum_scc_count {
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::refusal(
                5,
                0,
                0,
                0,
                Some(topology.recursion_sccs().len()),
                limits.maximum_scc_count,
                &(budget_error(
                    OperationalSccAuthorityResource::SccCount,
                    limits.maximum_scc_count,
                )),
            );
        }

        return Err(budget_error(
            OperationalSccAuthorityResource::SccCount,
            limits.maximum_scc_count,
        ));
    }
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::sample(
            5,
            0,
            topology.recursion_sccs().len(),
        );
    }

    let mut frozen_membership = SecondaryMap::new();
    let mut staged = Vec::with_capacity(topology.recursion_sccs().len());
    let mut total_edges = 0usize;
    let mut total_bytes = 0usize;
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::sample(5, 1, total_edges);
        crate::compiler::backend_regression::cap_attrib::sample(5, 2, total_bytes);
    }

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
                            &[],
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
                            &[],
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
                            invocation: occurrence_identity(occurrence, &[]),
                            protocol: protocol.clone(),
                            kind: OpenDependencyKind::IndirectCall,
                        });
                    }
                }
                CallableEdge::Indirect {
                    protocol,
                    closed_candidates: Some(candidates),
                } => {
                    let candidates = canonical_candidates(topology, candidates)?;
                    for occurrence in occurrences {
                        for (arm, (target, _)) in candidates.iter().enumerate() {
                            if module.callable_signatures.by_definition[*target] != Some(*protocol)
                            {
                                return Err(
                                    OperationalSccAuthorityError::CandidateProtocolMismatch,
                                );
                            }
                            push_concrete_edge(
                                topology,
                                frozen,
                                source_member,
                                occurrence,
                                &[],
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
                        .enumerate()
                        .map(|(ordinal, candidate)| {
                            if candidate.ordinal != ordinal as u32 {
                                return Err(
                                    OperationalSccAuthorityError::TraversalCandidateArmMismatch,
                                );
                            }
                            if module.callable_signatures.by_definition[candidate.definition]
                                != Some(traversal.callable_protocol)
                            {
                                return Err(
                                    OperationalSccAuthorityError::CandidateProtocolMismatch,
                                );
                            }
                            Ok(candidate.definition)
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    let candidates = canonical_candidates(topology, &definitions).map_err(|error| {
                        match error {
                            OperationalSccAuthorityError::ClosedCandidateMissingFromDependencyGraph =>
                                OperationalSccAuthorityError::TraversalCandidateMissingFromDependencyGraph,
                            other => other,
                        }
                    })?;
                    let traversal_kind = traversal_kind(traversal.primitive)?;
                    for (arm, (target, _)) in candidates.iter().enumerate() {
                        push_concrete_edge(
                            topology,
                            frozen,
                            source_member,
                            &traversal.structural_occurrence,
                            &traversal.callback_component_path,
                            CanonicalCallEdgeKind::ClosedTraversalCandidate {
                                kind: traversal_kind,
                            },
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
                        invocation: occurrence_identity(
                            &traversal.structural_occurrence,
                            &traversal.callback_component_path,
                        ),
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

        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::arithmetic_attempt(
                5,
                1,
                total_edges,
                &[internal.len(), external.len(), open.len()],
                limits.maximum_canonical_edge_records,
                &OperationalSccAuthorityError::OperationalSccAuthorityBudgetExceeded {
                    resource: OperationalSccAuthorityResource::CanonicalEdgeRecords,
                    budget: limits.maximum_canonical_edge_records,
                },
            );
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

        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::raw(5, 1, total_edges);
        }
        if total_edges > limits.maximum_canonical_edge_records {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::refusal(
                    5,
                    1,
                    0,
                    0,
                    Some(total_edges),
                    limits.maximum_canonical_edge_records,
                    &(budget_error(
                        OperationalSccAuthorityResource::CanonicalEdgeRecords,
                        limits.maximum_canonical_edge_records,
                    )),
                );
            }

            return Err(budget_error(
                OperationalSccAuthorityResource::CanonicalEdgeRecords,
                limits.maximum_canonical_edge_records,
            ));
        }
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::sample(5, 1, total_edges);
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
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::arithmetic_attempt(
                5,
                2,
                total_bytes,
                &[canonical_bytes.len()],
                limits.maximum_canonical_bytes,
                &OperationalSccAuthorityError::OperationalSccAuthorityBudgetExceeded {
                    resource: OperationalSccAuthorityResource::CanonicalBytes,
                    budget: limits.maximum_canonical_bytes,
                },
            );
        }
        total_bytes = total_bytes
            .checked_add(canonical_bytes.len())
            .ok_or_else(|| {
                budget_error(
                    OperationalSccAuthorityResource::CanonicalBytes,
                    limits.maximum_canonical_bytes,
                )
            })?;

        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::raw(5, 2, total_bytes);
        }
        if total_bytes > limits.maximum_canonical_bytes {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::refusal(
                    5,
                    2,
                    0,
                    0,
                    Some(total_bytes),
                    limits.maximum_canonical_bytes,
                    &(budget_error(
                        OperationalSccAuthorityResource::CanonicalBytes,
                        limits.maximum_canonical_bytes,
                    )),
                );
            }

            return Err(budget_error(
                OperationalSccAuthorityResource::CanonicalBytes,
                limits.maximum_canonical_bytes,
            ));
        }
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::sample(5, 2, total_bytes);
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

    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::raw(5, 3, dependencies.len());
    }
    if dependencies.len() > limits.maximum_condensation_dependencies {
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::refusal(
                5,
                3,
                0,
                0,
                Some(dependencies.len()),
                limits.maximum_condensation_dependencies,
                &(budget_error(
                    OperationalSccAuthorityResource::CondensationDependencies,
                    limits.maximum_condensation_dependencies,
                )),
            );
        }

        return Err(budget_error(
            OperationalSccAuthorityResource::CondensationDependencies,
            limits.maximum_condensation_dependencies,
        ));
    }
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::sample(5, 3, dependencies.len());
    }

    let sink_first_resolution_order = sink_first_order(&records, &dependencies)?;

    Ok(CanonicalSccOperationalAuthorityV2 {
        source_topology: ExactCallableTopologyWitness {
            canonical_bytes: topology.canonical_bytes().into(),
            fingerprint: topology.fingerprint(),
        },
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
pub(crate) fn tamper_source_topology_bytes_for_test(
    authority: &mut CanonicalSccOperationalAuthorityV2,
) {
    let mut bytes = authority.source_topology.canonical_bytes.to_vec();
    bytes.push(0xEA);
    authority.source_topology.canonical_bytes = bytes.into_boxed_slice();
}

#[cfg(test)]
pub(crate) fn tamper_source_topology_fingerprint_for_test(
    authority: &mut CanonicalSccOperationalAuthorityV2,
) {
    authority.source_topology.fingerprint.0[0] ^= 1;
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
    callback_component_path: &[u16],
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
            invocation: occurrence_identity(occurrence, callback_component_path),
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
            invocation: occurrence_identity(occurrence, callback_component_path),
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

fn occurrence_identity(
    path: &[u16],
    callback_component_path: &[u16],
) -> CanonicalInvocationOccurrence {
    CanonicalInvocationOccurrence {
        path: path.into(),
        callback_component_path: callback_component_path.into(),
    }
}

fn traversal_kind(
    primitive: PrimitiveId,
) -> Result<CanonicalTraversalKind, OperationalSccAuthorityError> {
    match primitive {
        PrimitiveId::OptionMap => Ok(CanonicalTraversalKind::OptionMap),
        PrimitiveId::VectorMap => Ok(CanonicalTraversalKind::VectorMap),
        _ => Err(OperationalSccAuthorityError::SccAuthorityMismatch),
    }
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
    let mut bytes = SCC_ENCODING_DOMAIN.to_vec();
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
        write_call_edge_kind(&mut bytes, edge.edge_kind);
        write_option_u32(&mut bytes, edge.dispatch_arm);
        bytes.extend_from_slice(&edge.target_member.to_le_bytes());
    }
    write_len(&mut bytes, external.len())?;
    for edge in external {
        bytes.push(0x30);
        bytes.extend_from_slice(&edge.source_member.to_le_bytes());
        write_occurrence(&mut bytes, &edge.invocation)?;
        write_call_edge_kind(&mut bytes, edge.edge_kind);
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
        CanonicalCallEdgeKind::ClosedTraversalCandidate { .. } => 0x04,
    }
}

fn write_call_edge_kind(bytes: &mut Vec<u8>, kind: CanonicalCallEdgeKind) {
    bytes.push(call_edge_tag(kind));
    if let CanonicalCallEdgeKind::ClosedTraversalCandidate { kind } = kind {
        bytes.push(match kind {
            CanonicalTraversalKind::OptionMap => 0x01,
            CanonicalTraversalKind::VectorMap => 0x02,
        });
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
    write_len(bytes, occurrence.callback_component_path.len())?;
    for component in &occurrence.callback_component_path {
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
    let mut unresolved_dependencies = SecondaryMap::<OperationalSccId, usize>::new();
    let mut dependents_by_dependency =
        SecondaryMap::<OperationalSccId, Vec<OperationalSccId>>::new();
    for scc in records.keys() {
        unresolved_dependencies[scc] = 0;
        dependents_by_dependency[scc] = Vec::new();
    }
    for edge in dependencies {
        unresolved_dependencies[edge.dependent] = unresolved_dependencies[edge.dependent]
            .checked_add(1)
            .ok_or(OperationalSccAuthorityError::CanonicalLengthOverflow)?;
        dependents_by_dependency[edge.dependency].push(edge.dependent);
    }
    for dependents in dependents_by_dependency.values_mut() {
        dependents.sort_by(|left, right| {
            records[*left]
                .canonical_bytes
                .cmp(&records[*right].canonical_bytes)
        });
        dependents.dedup();
    }
    let mut ready = BTreeSet::<(Box<[u8]>, OperationalSccId)>::new();
    for scc in records.keys() {
        if unresolved_dependencies[scc] == 0 {
            ready.insert((records[scc].canonical_bytes.clone(), scc));
        }
    }
    let mut order = Vec::with_capacity(records.len());
    while let Some((bytes, scc)) = ready.pop_first() {
        let _ = bytes;
        order.push(scc);
        for dependent in dependents_by_dependency[scc].iter().copied() {
            let remaining = unresolved_dependencies[dependent]
                .checked_sub(1)
                .ok_or(OperationalSccAuthorityError::SccAuthorityMismatch)?;
            unresolved_dependencies[dependent] = remaining;
            if remaining == 0 {
                ready.insert((records[dependent].canonical_bytes.clone(), dependent));
            }
        }
    }
    if order.len() != records.len() {
        return Err(OperationalSccAuthorityError::CondensationCycleDetected);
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

    fn annotate_traversal(
        module: &mut MonoCatModule,
        node: MonoCatId,
        protocol: CallableEntrySignatureId,
        value_object: SemanticObjectId,
    ) {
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

    fn closed_traversal(
        primitive: PrimitiveId,
        callback_calls_owner: bool,
    ) -> (MonoCatModule, DefId, DefId) {
        let mut graph = MonoCatGraph::new();
        let helper_argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let helper_root = if callback_calls_owner {
            graph.add_node(
                MonoCatNode::CatApplyStatic {
                    callee: DefId::new(1),
                    args: helper_argument,
                },
                SourceAnchor::Synthetic,
            )
        } else {
            helper_argument
        };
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
                arity: 2,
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
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "ea3b.v2.traversal.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let owner = add_definition(
            &mut module,
            "ea3b.v2.traversal.owner",
            DefinitionKind::Function,
            root,
        );
        let (protocol, object) = declare_i64_protocol(&mut module, &[helper, owner]);
        annotate_callable(&mut module, callback, protocol, object);
        annotate_traversal(&mut module, traversal, protocol, object);
        (module, owner, helper)
    }

    fn mixed_traversal() -> (MonoCatModule, DefId, [DefId; 2]) {
        let mut graph = MonoCatGraph::new();
        let internal_argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let internal_root = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(2),
                args: internal_argument,
            },
            SourceAnchor::Synthetic,
        );
        let external_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let external_callback = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(1),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let internal_callback = graph.add_node(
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
                then_branch: external_callback,
                else_branch: internal_callback,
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
                arity: 2,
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
        let mut module = MonoCatModule::new(graph);
        let internal = add_definition(
            &mut module,
            "z-internal-candidate",
            DefinitionKind::Closure,
            internal_root,
        );
        let external = add_definition(
            &mut module,
            "a-external-candidate",
            DefinitionKind::Closure,
            external_root,
        );
        let owner = add_definition(
            &mut module,
            "mixed.traversal.owner",
            DefinitionKind::Function,
            owner_root,
        );
        let (protocol, object) = declare_i64_protocol(&mut module, &[internal, external, owner]);
        annotate_callable(&mut module, external_callback, protocol, object);
        annotate_callable(&mut module, internal_callback, protocol, object);
        annotate_traversal(&mut module, traversal, protocol, object);
        (module, owner, [internal, external])
    }

    fn parallel_direct_and_traversal() -> (MonoCatModule, DefId, DefId) {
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
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let traversal_call = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: traversal_input,
            },
            SourceAnchor::Synthetic,
        );
        let direct = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatFanout {
                left: direct,
                right: traversal_call,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "parallel.edge.helper",
            DefinitionKind::Function,
            helper_root,
        );
        let owner = add_definition(
            &mut module,
            "parallel.edge.owner",
            DefinitionKind::Function,
            root,
        );
        let (protocol, object) = declare_i64_protocol(&mut module, &[helper, owner]);
        annotate_callable(&mut module, callback, protocol, object);
        annotate_traversal(&mut module, traversal, protocol, object);
        (module, owner, helper)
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
    fn option_traversal_internal_closed_candidate_carries_v2_kind_and_component_path() {
        let (module, owner, _) = closed_traversal(PrimitiveId::OptionMap, true);
        let authority = authority(&module).unwrap();
        let record = record_for(&authority, owner);
        let edge = record
            .internal_edges
            .iter()
            .find(|edge| {
                matches!(
                    edge.edge_kind,
                    CanonicalCallEdgeKind::ClosedTraversalCandidate {
                        kind: CanonicalTraversalKind::OptionMap
                    }
                )
            })
            .expect("closed OptionMap edge");
        assert_eq!(edge.dispatch_arm, Some(0));
        assert_eq!(edge.invocation.callback_component_path.as_ref(), [0]);
        assert!(record.external_dependencies.is_empty());
    }

    #[test]
    fn vector_traversal_internal_closed_candidate_carries_v2_kind() {
        let (module, owner, _) = closed_traversal(PrimitiveId::VectorMap, true);
        let authority = authority(&module).unwrap();
        assert!(
            record_for(&authority, owner)
                .internal_edges
                .iter()
                .any(|edge| {
                    matches!(
                        edge.edge_kind,
                        CanonicalCallEdgeKind::ClosedTraversalCandidate {
                            kind: CanonicalTraversalKind::VectorMap
                        }
                    )
                })
        );
    }

    #[test]
    fn option_traversal_external_closed_candidate_carries_v2_kind() {
        let (module, owner, _) = closed_traversal(PrimitiveId::OptionMap, false);
        let authority = authority(&module).unwrap();
        let record = record_for(&authority, owner);
        assert_eq!(record.external_dependencies.len(), 1);
        assert_eq!(
            record.external_dependencies[0].edge_kind,
            CanonicalCallEdgeKind::ClosedTraversalCandidate {
                kind: CanonicalTraversalKind::OptionMap
            }
        );
        assert_eq!(authority.condensation_dependencies().len(), 1);
    }

    #[test]
    fn vector_traversal_external_closed_candidate_carries_v2_kind() {
        let (module, owner, _) = closed_traversal(PrimitiveId::VectorMap, false);
        let authority = authority(&module).unwrap();
        assert_eq!(
            record_for(&authority, owner).external_dependencies[0].edge_kind,
            CanonicalCallEdgeKind::ClosedTraversalCandidate {
                kind: CanonicalTraversalKind::VectorMap
            }
        );
    }

    #[test]
    fn mixed_internal_external_dispatch_preserves_global_arm_ordinals() {
        let (module, owner, _) = mixed_traversal();
        let topology = build_topology_for_test(&module).unwrap();
        let authority = build_authority_for_test(&module, &topology).unwrap();
        let record = record_for(&authority, owner);
        assert_eq!(
            record.internal_edges.len(),
            2,
            "backedge plus traversal arm"
        );
        assert_eq!(record.external_dependencies.len(), 1);
        let mut traversal_arms = record
            .internal_edges
            .iter()
            .filter_map(|edge| {
                matches!(
                    edge.edge_kind,
                    CanonicalCallEdgeKind::ClosedTraversalCandidate { .. }
                )
                .then(|| edge.dispatch_arm.unwrap())
            })
            .chain(record.external_dependencies.iter().filter_map(|edge| {
                matches!(
                    edge.edge_kind,
                    CanonicalCallEdgeKind::ClosedTraversalCandidate { .. }
                )
                .then(|| edge.dispatch_arm.unwrap())
            }))
            .collect::<Vec<_>>();
        traversal_arms.sort_unstable();
        assert_eq!(traversal_arms, [0, 1]);
        assert!(
            record
                .internal_edges
                .iter()
                .filter(|edge| matches!(
                    edge.edge_kind,
                    CanonicalCallEdgeKind::ClosedTraversalCandidate { .. }
                ))
                .all(|edge| matches!(
                    edge.edge_kind,
                    CanonicalCallEdgeKind::ClosedTraversalCandidate {
                        kind: CanonicalTraversalKind::VectorMap
                    }
                ))
        );
        assert!(record.external_dependencies.iter().all(|edge| matches!(
            edge.edge_kind,
            CanonicalCallEdgeKind::ClosedTraversalCandidate {
                kind: CanonicalTraversalKind::VectorMap
            }
        )));
    }

    #[test]
    fn traversal_candidate_order_and_dense_ordinals_are_rejected_not_repaired() {
        let (module, _, _) = mixed_traversal();
        let mut reversed = build_topology_for_test(&module).unwrap();
        assert!(reversed.reverse_first_closed_traversal_candidates_for_test());
        assert!(matches!(
            build_authority_for_test(&module, &reversed),
            Err(OperationalSccAuthorityError::TraversalCandidateArmMismatch)
                | Err(OperationalSccAuthorityError::TraversalCandidateMissingFromDependencyGraph)
        ));

        let mut ordinal = build_topology_for_test(&module).unwrap();
        assert!(ordinal.change_first_traversal_ordinal_for_test());
        assert_eq!(
            build_authority_for_test(&module, &ordinal).unwrap_err(),
            OperationalSccAuthorityError::TraversalCandidateArmMismatch
        );
    }

    #[test]
    fn option_vector_source_substitution_is_rejected() {
        let (option_module, _, _) = closed_traversal(PrimitiveId::OptionMap, false);
        let (vector_module, _, _) = closed_traversal(PrimitiveId::VectorMap, false);
        let original = build_topology_for_test(&option_module).unwrap();
        let changed = build_topology_for_test(&vector_module).unwrap();
        let authority = build_authority_for_test(&option_module, &original).unwrap();
        assert_eq!(
            authority.validate_source_topology(&changed),
            Err(OperationalSccAuthorityError::SourceTopologyMismatch)
        );
    }

    #[test]
    fn both_false_closed_and_false_open_completeness_are_rejected() {
        let (closed_module, _) = singleton("closed.completeness");
        let mut false_open = build_topology_for_test(&closed_module).unwrap();
        assert!(false_open.flip_first_scc_completeness_for_test());
        assert_eq!(
            build_authority_for_test(&closed_module, &false_open).unwrap_err(),
            OperationalSccAuthorityError::SccCompletenessMismatch
        );

        let (open_module, _) = open_traversal(PrimitiveId::OptionMap);
        let mut false_closed = build_topology_for_test(&open_module).unwrap();
        assert!(false_closed.flip_first_scc_completeness_for_test());
        assert_eq!(
            build_authority_for_test(&open_module, &false_closed).unwrap_err(),
            OperationalSccAuthorityError::SccCompletenessMismatch
        );
    }

    #[test]
    fn traversal_kind_and_callback_path_are_v2_byte_authority() {
        let (option_module, option_owner, _) = closed_traversal(PrimitiveId::OptionMap, false);
        let (vector_module, vector_owner, _) = closed_traversal(PrimitiveId::VectorMap, false);
        let option = authority(&option_module).unwrap();
        let vector = authority(&vector_module).unwrap();
        assert_ne!(
            record_for(&option, option_owner).canonical_bytes,
            record_for(&vector, vector_owner).canonical_bytes
        );

        let base = record_for(&option, option_owner).external_dependencies[0].clone();
        let members = record_for(&option, option_owner).members.clone();
        let original = encode_scc(
            CallTopologyCompleteness::Closed,
            &members,
            &[],
            std::slice::from_ref(&base),
            &[],
        )
        .unwrap();
        let mut changed = base;
        changed.invocation.callback_component_path = Box::new([1]);
        let changed = encode_scc(
            CallTopologyCompleteness::Closed,
            &members,
            &[],
            &[changed],
            &[],
        )
        .unwrap();
        assert_ne!(original, changed);
    }

    #[test]
    fn v2_authority_rejects_cross_artifact_source_substitution() {
        let (first_module, first_definition) = singleton("source.first");
        let (second_module, _) = singleton("source.second");
        assert_eq!(first_definition, DefId::new(0));
        let first_topology = build_topology_for_test(&first_module).unwrap();
        let mut second_topology = build_topology_for_test(&second_module).unwrap();
        let second_bytes: Box<[u8]> = second_topology.canonical_bytes().into();
        second_topology.force_collision_for_test(first_topology.fingerprint(), second_bytes);
        let authority = build_authority_for_test(&first_module, &first_topology).unwrap();
        assert_eq!(
            authority.validate_source_topology(&second_topology),
            Err(OperationalSccAuthorityError::SourceTopologyMismatch)
        );
    }

    #[test]
    fn independent_reconstruction_rejects_traversal_kind_tamper() {
        let (module, owner, _) = closed_traversal(PrimitiveId::OptionMap, false);
        let topology = build_topology_for_test(&module).unwrap();
        let mut authority = build_authority_for_test(&module, &topology).unwrap();
        let record = authority
            .records
            .get_mut(authority.for_definition(owner).unwrap())
            .unwrap();
        let edge = record.external_dependencies.first_mut().unwrap();
        edge.edge_kind = CanonicalCallEdgeKind::ClosedTraversalCandidate {
            kind: CanonicalTraversalKind::VectorMap,
        };
        assert_eq!(
            authority.validate_reconstruction(
                &module,
                &topology,
                OperationalSccAuthorityLimits::default(),
            ),
            Err(OperationalSccAuthorityError::IndependentReconstructionMismatch)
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
    fn parallel_direct_and_traversal_edges_remain_distinct_but_condensation_deduplicates() {
        let (module, owner, _) = parallel_direct_and_traversal();
        let authority = authority(&module).unwrap();
        let record = record_for(&authority, owner);
        assert_eq!(record.external_dependencies.len(), 2);
        assert!(
            record
                .external_dependencies
                .iter()
                .any(|edge| edge.edge_kind == CanonicalCallEdgeKind::Direct)
        );
        assert!(record.external_dependencies.iter().any(|edge| matches!(
            edge.edge_kind,
            CanonicalCallEdgeKind::ClosedTraversalCandidate {
                kind: CanonicalTraversalKind::OptionMap
            }
        )));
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
                callback_component_path: Box::new([]),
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

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    #[test]
    fn v2_canonical_grammar_golden_vectors() {
        let members = [CanonicalSccMember {
            ordinal: 0,
            definition: CanonicalDefinitionIdentity::new(Box::new([0xa0])),
        }];
        let occurrence = |path: u16, callback: &[u16]| CanonicalInvocationOccurrence {
            path: Box::new([path]),
            callback_component_path: callback.into(),
        };
        let direct = encode_scc(
            CallTopologyCompleteness::Closed,
            &members,
            &[CanonicalInternalSccEdge {
                source_member: 0,
                invocation: occurrence(1, &[]),
                edge_kind: CanonicalCallEdgeKind::Direct,
                target_member: 0,
                dispatch_arm: None,
            }],
            &[],
            &[],
        )
        .unwrap();
        let indirect = encode_scc(
            CallTopologyCompleteness::Closed,
            &members,
            &[],
            &[CanonicalExternalDependency {
                source_member: 0,
                invocation: occurrence(2, &[]),
                edge_kind: CanonicalCallEdgeKind::ClosedIndirectCandidate,
                target: CanonicalDefinitionIdentity::new(Box::new([0xb0])),
                dispatch_arm: Some(7),
            }],
            &[],
        )
        .unwrap();
        let option = encode_scc(
            CallTopologyCompleteness::Closed,
            &members,
            &[],
            &[CanonicalExternalDependency {
                source_member: 0,
                invocation: occurrence(3, &[0]),
                edge_kind: CanonicalCallEdgeKind::ClosedTraversalCandidate {
                    kind: CanonicalTraversalKind::OptionMap,
                },
                target: CanonicalDefinitionIdentity::new(Box::new([0xc0])),
                dispatch_arm: Some(2),
            }],
            &[],
        )
        .unwrap();
        let open_vector = encode_scc(
            CallTopologyCompleteness::ContainsOpenIndirect,
            &members,
            &[],
            &[],
            &[CanonicalOpenDependency {
                source_member: 0,
                invocation: occurrence(4, &[0]),
                protocol: CanonicalCallableProtocolIdentity::new(Box::new([0xd0])),
                kind: OpenDependencyKind::VectorTraversalCallback,
            }],
        )
        .unwrap();
        assert_eq!(
            hex(&direct),
            "4c4f4f4d004546464543545f41554449540043414e4f4e4943414c5f4f5045524154494f4e414c5f53434300020001010000000000000010000000000100000000000000a00100000000000000200000000001000000000000000100000000000000000001000000000000000000000000000000000000000000"
        );
        assert_eq!(
            hex(&indirect),
            "4c4f4f4d004546464543545f41554449540043414e4f4e4943414c5f4f5045524154494f4e414c5f53434300020001010000000000000010000000000100000000000000a00000000000000000010000000000000030000000000100000000000000020000000000000000000301070000000100000000000000b00000000000000000"
        );
        assert_eq!(
            hex(&option),
            "4c4f4f4d004546464543545f41554449540043414e4f4e4943414c5f4f5045524154494f4e414c5f53434300020001010000000000000010000000000100000000000000a00000000000000000010000000000000030000000000100000000000000030001000000000000000000040101020000000100000000000000c00000000000000000"
        );
        assert_eq!(
            hex(&open_vector),
            "4c4f4f4d004546464543545f41554449540043414e4f4e4943414c5f4f5045524154494f4e414c5f53434300020002010000000000000010000000000100000000000000a000000000000000000000000000000000010000000000000040000000000100000000000000040001000000000000000000030100000000000000d0"
        );
    }

    #[test]
    fn v1_and_v2_domains_are_not_interchangeable() {
        let member = [CanonicalSccMember {
            ordinal: 0,
            definition: CanonicalDefinitionIdentity::new(Box::new([0x01])),
        }];
        let v2 = encode_scc(CallTopologyCompleteness::Closed, &member, &[], &[], &[]).unwrap();
        assert_eq!(
            &v2[SCC_ENCODING_DOMAIN.len()..SCC_ENCODING_DOMAIN.len() + 2],
            &2u16.to_le_bytes()
        );
        let mut v1 = v2.clone();
        v1[SCC_ENCODING_DOMAIN.len()..SCC_ENCODING_DOMAIN.len() + 2]
            .copy_from_slice(&1u16.to_le_bytes());
        assert_ne!(v1, v2);
        assert_ne!(
            operational_scc_fingerprint(&v1),
            operational_scc_fingerprint(&v2)
        );
    }

    #[test]
    fn multiple_candidate_arms_remain_distinct_records() {
        let first_target = CanonicalDefinitionIdentity::new(Box::from([0x11]));
        let second_target = CanonicalDefinitionIdentity::new(Box::from([0x22]));
        let invocation = CanonicalInvocationOccurrence {
            path: Box::new([3, 1]),
            callback_component_path: Box::new([]),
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
    fn long_condensation_chain_is_iterative_on_bounded_stack() {
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| {
                let mut records = PrimaryMap::new();
                for ordinal in 0..16_384u32 {
                    let canonical_bytes = ordinal.to_be_bytes().to_vec().into_boxed_slice();
                    records.push(CanonicalOperationalSccRecord {
                        members: Box::new([]),
                        completeness: CallTopologyCompleteness::Closed,
                        internal_edges: Box::new([]),
                        external_dependencies: Box::new([]),
                        open_dependencies: Box::new([]),
                        fingerprint: operational_scc_fingerprint(&canonical_bytes),
                        canonical_bytes,
                    });
                }
                let dependencies = (1..16_384u32)
                    .map(|ordinal| CanonicalCondensationDependency {
                        dependent: OperationalSccId::new(ordinal as usize),
                        dependency: OperationalSccId::new((ordinal - 1) as usize),
                    })
                    .collect::<BTreeSet<_>>();
                let order = sink_first_order(&records, &dependencies).unwrap();
                assert_eq!(order.len(), 16_384);
                assert_eq!(order[0], OperationalSccId::new(0));
                assert_eq!(order[16_383], OperationalSccId::new(16_383));
            })
            .unwrap()
            .join()
            .unwrap();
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
            (
                OperationalSccAuthorityLimits {
                    maximum_reconstruction_work: 0,
                    ..Default::default()
                },
                OperationalSccAuthorityResource::ReconstructionWork,
            ),
        ] {
            let result = if resource == OperationalSccAuthorityResource::ReconstructionWork {
                let authority = build_authority(
                    &module,
                    &topology,
                    OperationalSccAuthorityLimits::default(),
                    operational_scc_fingerprint,
                )
                .unwrap();
                authority
                    .validate_reconstruction(&module, &topology, limits)
                    .map(|_| authority)
            } else {
                build_authority(&module, &topology, limits, operational_scc_fingerprint)
            };
            assert!(matches!(
                result,
                Err(OperationalSccAuthorityError::OperationalSccAuthorityBudgetExceeded {
                    resource: found,
                    ..
                }) if found == resource
            ));
        }
    }
}
