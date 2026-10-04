use crate::pcg::ids::{
    BoundId, CallableCallSiteId, CallableConstructionId, CallableEntrySignatureId,
    CallableIterationId, CallableRecursionSccId, DefId, MonoCatId,
};
use cranelift_entity::{PrimaryMap, SecondaryMap};
use std::collections::BTreeMap;

use crate::pcg::primitive::PrimitiveId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InvocationMultiplicity {
    AtMostOnce,
    Multiple,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnvironmentConsumption {
    Borrowed,
    Consumed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CaptureModeRequirement {
    ByValue,
    Borrowed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CaptureLifetimeClass {
    NoCaptures,
    CapturedEnvironment,
    Static,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CallableEscapePolicy {
    CallBound,
    MayEscape,
}

/// Interface-level requirements known before UsageLinearityAudit. These are
/// not the capture-derived duplicable/discardable result.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CallableProtocolRequirement {
    pub invocation_multiplicity: InvocationMultiplicity,
    pub environment_consumption: EnvironmentConsumption,
    pub capture_mode_requirements: Box<[CaptureModeRequirement]>,
    pub capture_lifetime_class: CaptureLifetimeClass,
    pub escape_policy: CallableEscapePolicy,
    pub required_duplicable: bool,
    pub required_discardable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LogicalCapturePath {
    pub owner_definition: DefId,
    pub source_binder: BoundId,
    /// Owner-relative lexical position. This is the canonical capture-source
    /// identity; the snapshot-local BoundId is diagnostic/runtime authority.
    pub source: CaptureSource,
    pub projections: Box<[u16]>,
    pub mode: CaptureModeRequirement,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CaptureSource {
    LocalLexicalBinder { lexical_ordinal: u32 },
    CurrentEnvironmentSlot { capture_ordinal: u32 },
}

pub type StructuralOccurrenceSet = Box<[Box<[u16]>]>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructuralOccurrenceIndex {
    by_node: BTreeMap<(DefId, MonoCatId), StructuralOccurrenceSet>,
}

impl StructuralOccurrenceIndex {
    pub(crate) fn new(by_node: BTreeMap<(DefId, MonoCatId), StructuralOccurrenceSet>) -> Self {
        Self { by_node }
    }

    pub fn at(&self, owner: DefId, node: MonoCatId) -> Option<&StructuralOccurrenceSet> {
        self.by_node.get(&(owner, node))
    }

    /// EI25 borrows definition-relative occurrence lists; it must count each
    /// path, not merely each key. No identities or paths are copied here.
    pub(crate) fn acquisition_rows(
        &self,
    ) -> impl DoubleEndedIterator<Item = (&(DefId, MonoCatId), &StructuralOccurrenceSet)> {
        self.by_node.iter()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CallableConstructionKind {
    Curry,
    Uncurry,
    Fix,
    CurrentClosure,
    StaticDefinitionReference,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallableConstruction {
    pub owner_definition: DefId,
    pub value_node: MonoCatId,
    pub helper_definition: DefId,
    pub protocol: CallableEntrySignatureId,
    pub kind: CallableConstructionKind,
    pub ordered_logical_captures: Box<[LogicalCapturePath]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallableEdge {
    Direct(DefId),
    RecursiveCurrent(DefId),
    Indirect {
        protocol: CallableEntrySignatureId,
        closed_candidates: Option<Box<[DefId]>>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallableCallSite {
    pub owner_definition: DefId,
    pub node: MonoCatId,
    pub edge: CallableEdge,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallableIteration {
    pub owner_definition: DefId,
    pub node: MonoCatId,
    pub step: MonoCatId,
    pub capture_components: u16,
}

/// One implicit callable invocation performed by a traversal primitive.
///
/// The structural occurrence is authoritative because one shared primitive
/// node may occur at multiple execution sites. EffectAudit consumes this
/// topology; it must not rediscover the callable protocol from argument types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallableTraversalInvocation {
    pub owner_definition: DefId,
    pub primitive_node: MonoCatId,
    pub structural_occurrence: Box<[u16]>,
    pub callback_component_path: Box<[u16]>,
    pub primitive: PrimitiveId,
    pub callable_protocol: CallableEntrySignatureId,
    pub candidates: CallableCandidateKnowledge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TraversalCandidateArm {
    pub ordinal: u32,
    pub definition: DefId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallableCandidateKnowledge {
    Closed {
        /// Finite exhaustive upper bound in canonical definition-identity
        /// order. It may be non-minimal when no accepted unreachable-arm
        /// authority exists, but it may never omit a possible runtime target.
        candidates: Box<[TraversalCandidateArm]>,
    },
    Open,
}

impl CallableCandidateKnowledge {
    pub fn closed_candidates(&self) -> Option<impl ExactSizeIterator<Item = DefId> + '_> {
        match self {
            Self::Closed { candidates } => {
                Some(candidates.iter().map(|candidate| candidate.definition))
            }
            Self::Open => None,
        }
    }

    pub fn is_open(&self) -> bool {
        matches!(self, Self::Open)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallableRecursionScc {
    pub members: Box<[DefId]>,
    pub recursive: bool,
    pub completeness: CallTopologyCompleteness,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CallTopologyCompleteness {
    Closed,
    ContainsOpenIndirect,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CallableValueOrigin {
    Construction(CallableConstructionId),
    InvocationResult(CallableCallSiteId),
    Derived,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallableValueSite {
    pub owner_definition: DefId,
    pub node: MonoCatId,
    pub protocol: CallableEntrySignatureId,
    pub origin: CallableValueOrigin,
}

/// Complete canonical bytes are authoritative. The four-lane digest is an
/// index hint and is always collision-checked against these bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CallableTopologyFingerprint(pub [u64; 4]);

/// Stable, bytes-first identity of one callable definition. The bytes are
/// produced by W1-CM's canonical topology encoder and contain no arena-local
/// `DefId`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CanonicalDefinitionIdentity(Box<[u8]>);

impl CanonicalDefinitionIdentity {
    pub(crate) fn new(bytes: Box<[u8]>) -> Self {
        Self(bytes)
    }

    pub fn canonical_bytes(&self) -> &[u8] {
        &self.0
    }
}

/// Stable, bytes-first identity of one semantic callable protocol. This is
/// structural W1-CM authority, not a physical ABI signature.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CanonicalCallableProtocolIdentity(Box<[u8]>);

impl CanonicalCallableProtocolIdentity {
    pub(crate) fn new(bytes: Box<[u8]>) -> Self {
        Self(bytes)
    }

    pub fn canonical_bytes(&self) -> &[u8] {
        &self.0
    }
}

#[derive(Clone, Debug)]
pub struct CallableTopology {
    protocol_requirements:
        SecondaryMap<CallableEntrySignatureId, Option<CallableProtocolRequirement>>,
    constructions: PrimaryMap<CallableConstructionId, CallableConstruction>,
    call_sites: PrimaryMap<CallableCallSiteId, CallableCallSite>,
    iterations: PrimaryMap<CallableIterationId, CallableIteration>,
    traversal_invocations: Box<[CallableTraversalInvocation]>,
    values: Box<[CallableValueSite]>,
    recursion_sccs: PrimaryMap<CallableRecursionSccId, CallableRecursionScc>,
    scc_by_definition: SecondaryMap<DefId, Option<CallableRecursionSccId>>,
    construction_by_site: BTreeMap<(DefId, MonoCatId), CallableConstructionId>,
    call_by_site: BTreeMap<(DefId, MonoCatId), CallableCallSiteId>,
    iteration_by_site: BTreeMap<(DefId, MonoCatId), CallableIterationId>,
    structural_occurrences: StructuralOccurrenceIndex,
    canonical_definition_identities: SecondaryMap<DefId, Option<CanonicalDefinitionIdentity>>,
    canonical_protocol_identities:
        SecondaryMap<CallableEntrySignatureId, Option<CanonicalCallableProtocolIdentity>>,
    canonical_bytes: Box<[u8]>,
    fingerprint: CallableTopologyFingerprint,
}

impl CallableTopology {
    /// Private reservation borrowed extent query. q,d,p,k,c,i,v,w,s,h,a,m,j,z,
    /// structural occurrence-list entries, structural by-node keys. Scalar path
    /// components are an explicit conservative allowance, not canonical records.
    /// Every inspected slot/path is authorized before reading; no topology clone.
    pub(crate) fn acquisition_extents<E>(
        &self,
        reverse: bool,
        charge: &mut impl FnMut(usize) -> Result<(), E>,
        overflow: impl Fn() -> E,
    ) -> Result<[usize; 16], E> {
        // Exhaustive owning-field classification: a schema addition requires
        // an explicit accounting decision. This is a tripwire, not a proof of
        // the decisions or an independent second census.
        let Self {
            protocol_requirements: _,           // q
            canonical_definition_identities: _, // d
            canonical_protocol_identities: _,   // p
            constructions: _,                   // k plus captures h
            call_sites: _,                      // c plus ordinary candidate slots a
            iterations: _,                      // i
            traversal_invocations: _,           // 2v plus traversal candidate slots a
            values: _,                          // w
            recursion_sccs: _,                  // s plus member slots m
            scc_by_definition: _,               // j, occupied slots only
            construction_by_site: _,            // j
            call_by_site: _,                    // j
            iteration_by_site: _,               // j
            structural_occurrences: _,          // second aggregate, j and conservative z
            canonical_bytes: _,                 // bytes, not typed logical authority records
            fingerprint: _,                     // scalar embedded hint, not another record
        } = self;
        let mut out = [0usize; 16];
        macro_rules! add {
            ($slot:expr, $value:expr) => {
                out[$slot] = out[$slot].checked_add($value).ok_or_else(&overflow)?;
            };
        }
        macro_rules! slots {
            ($iter:expr, $slot:expr) => {
                if reverse {
                    for (_, value) in $iter.rev() {
                        charge(1)?;
                        add!($slot, usize::from(value.is_some()));
                    }
                } else {
                    for (_, value) in $iter {
                        charge(1)?;
                        add!($slot, usize::from(value.is_some()));
                    }
                }
            };
        }
        charge(1)?;
        slots!(self.protocol_requirements.iter(), 0);
        slots!(self.canonical_definition_identities.iter(), 1);
        slots!(self.canonical_protocol_identities.iter(), 2);
        slots!(self.scc_by_definition.iter(), 12);
        out[3] = self.constructions.len();
        out[4] = self.call_sites.len();
        out[5] = self.iterations.len();
        out[6] = self.traversal_invocations.len();
        out[7] = self.values.len();
        out[8] = self.recursion_sccs.len();
        add!(12, self.construction_by_site.len());
        add!(12, self.call_by_site.len());
        add!(12, self.iteration_by_site.len());
        add!(12, self.structural_occurrences.by_node.len());
        out[15] = self.structural_occurrences.by_node.len();
        // These folds inspect different stored populations; neither relies on
        // source correspondence of an arbitrary separately retained topology.
        for (_, record) in self.constructions.iter() {
            charge(1)?;
            add!(9, record.ordered_logical_captures.len());
        }
        for (_, record) in self.call_sites.iter() {
            charge(1)?;
            if let CallableEdge::Indirect {
                closed_candidates: Some(values),
                ..
            } = &record.edge
            {
                add!(10, values.len());
            }
        }
        for record in &self.traversal_invocations {
            charge(1)?;
            if let CallableCandidateKnowledge::Closed { candidates } = &record.candidates {
                add!(10, candidates.len());
            }
        }
        for (_, record) in self.recursion_sccs.iter() {
            charge(1)?;
            add!(11, record.members.len());
        }
        for paths in self.structural_occurrences.by_node.values() {
            charge(1)?;
            add!(14, paths.len());
            for path in paths.iter() {
                charge(1)?;
                add!(13, path.len());
            }
        }
        Ok(out)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        protocol_requirements: SecondaryMap<
            CallableEntrySignatureId,
            Option<CallableProtocolRequirement>,
        >,
        constructions: PrimaryMap<CallableConstructionId, CallableConstruction>,
        call_sites: PrimaryMap<CallableCallSiteId, CallableCallSite>,
        iterations: PrimaryMap<CallableIterationId, CallableIteration>,
        traversal_invocations: Box<[CallableTraversalInvocation]>,
        values: Box<[CallableValueSite]>,
        recursion_sccs: PrimaryMap<CallableRecursionSccId, CallableRecursionScc>,
        scc_by_definition: SecondaryMap<DefId, Option<CallableRecursionSccId>>,
        construction_by_site: BTreeMap<(DefId, MonoCatId), CallableConstructionId>,
        call_by_site: BTreeMap<(DefId, MonoCatId), CallableCallSiteId>,
        iteration_by_site: BTreeMap<(DefId, MonoCatId), CallableIterationId>,
        structural_occurrences: StructuralOccurrenceIndex,
        canonical_definition_identities: SecondaryMap<DefId, Option<CanonicalDefinitionIdentity>>,
        canonical_protocol_identities: SecondaryMap<
            CallableEntrySignatureId,
            Option<CanonicalCallableProtocolIdentity>,
        >,
        canonical_bytes: Box<[u8]>,
        fingerprint: CallableTopologyFingerprint,
    ) -> Self {
        Self {
            protocol_requirements,
            constructions,
            call_sites,
            iterations,
            traversal_invocations,
            values,
            recursion_sccs,
            scc_by_definition,
            construction_by_site,
            call_by_site,
            iteration_by_site,
            structural_occurrences,
            canonical_definition_identities,
            canonical_protocol_identities,
            canonical_bytes,
            fingerprint,
        }
    }

    pub fn protocol_requirement(
        &self,
        protocol: CallableEntrySignatureId,
    ) -> Option<&CallableProtocolRequirement> {
        self.protocol_requirements
            .get(protocol)
            .and_then(Option::as_ref)
    }

    pub fn constructions(&self) -> &PrimaryMap<CallableConstructionId, CallableConstruction> {
        &self.constructions
    }

    pub fn call_sites(&self) -> &PrimaryMap<CallableCallSiteId, CallableCallSite> {
        &self.call_sites
    }

    pub fn iterations(&self) -> &PrimaryMap<CallableIterationId, CallableIteration> {
        &self.iterations
    }

    pub fn traversal_invocations(&self) -> &[CallableTraversalInvocation] {
        &self.traversal_invocations
    }

    pub fn values(&self) -> &[CallableValueSite] {
        &self.values
    }

    pub fn recursion_sccs(&self) -> &PrimaryMap<CallableRecursionSccId, CallableRecursionScc> {
        &self.recursion_sccs
    }

    pub fn scc_for_definition(&self, definition: DefId) -> Option<CallableRecursionSccId> {
        self.scc_by_definition
            .get(definition)
            .and_then(|value| *value)
    }

    pub fn construction_at(&self, owner: DefId, node: MonoCatId) -> Option<CallableConstructionId> {
        self.construction_by_site.get(&(owner, node)).copied()
    }

    pub fn call_at(&self, owner: DefId, node: MonoCatId) -> Option<CallableCallSiteId> {
        self.call_by_site.get(&(owner, node)).copied()
    }

    pub fn iteration_at(&self, owner: DefId, node: MonoCatId) -> Option<CallableIterationId> {
        self.iteration_by_site.get(&(owner, node)).copied()
    }

    pub fn structural_occurrences(&self) -> &StructuralOccurrenceIndex {
        &self.structural_occurrences
    }

    pub fn canonical_definition_identity(
        &self,
        definition: DefId,
    ) -> Option<&CanonicalDefinitionIdentity> {
        self.canonical_definition_identities
            .get(definition)
            .and_then(Option::as_ref)
    }

    pub fn canonical_protocol_identity(
        &self,
        protocol: CallableEntrySignatureId,
    ) -> Option<&CanonicalCallableProtocolIdentity> {
        self.canonical_protocol_identities
            .get(protocol)
            .and_then(Option::as_ref)
    }

    /// Iterates every published local/canonical protocol pair. Consumers must
    /// retain both coordinates: the local ID selects within this exact
    /// topology while the canonical bytes provide stable semantic authority.
    pub(crate) fn canonical_protocol_identities(
        &self,
    ) -> impl Iterator<Item = (CallableEntrySignatureId, &CanonicalCallableProtocolIdentity)> {
        self.canonical_protocol_identities
            .iter()
            .filter_map(|(local, identity)| identity.as_ref().map(|identity| (local, identity)))
    }

    pub fn canonical_bytes(&self) -> &[u8] {
        &self.canonical_bytes
    }

    pub fn fingerprint(&self) -> CallableTopologyFingerprint {
        self.fingerprint
    }

    #[cfg(test)]
    pub(crate) fn reverse_first_closed_traversal_candidates_for_test(&mut self) -> bool {
        let Some(invocation) = self.traversal_invocations.first_mut() else {
            return false;
        };
        let CallableCandidateKnowledge::Closed { candidates } = &mut invocation.candidates else {
            return false;
        };
        candidates.reverse();
        true
    }

    #[cfg(test)]
    pub(crate) fn substitute_first_direct_target_for_test(&mut self, target: DefId) -> bool {
        let Some(call) = self
            .call_sites
            .values_mut()
            .find(|call| matches!(call.edge, CallableEdge::Direct(_)))
        else {
            return false;
        };
        call.edge = CallableEdge::Direct(target);
        true
    }

    #[cfg(test)]
    pub(crate) fn remove_all_call_sites_for_test(&mut self) -> bool {
        if self.call_sites.is_empty() {
            return false;
        }
        self.call_sites = PrimaryMap::new();
        true
    }

    /// Exact S3-E malformed-shadow control: retain every other traversal row.
    #[cfg(test)]
    pub(crate) fn remove_first_traversal_invocation_for_test(&mut self) -> bool {
        if self.traversal_invocations.is_empty() {
            return false;
        }
        self.traversal_invocations = self.traversal_invocations[1..].to_vec().into_boxed_slice();
        true
    }

    /// Exact S3-E malformed-shadow control. Reindex surviving call rows so
    /// a stale call_by_site ID cannot preempt the intended owning refusal.
    #[cfg(test)]
    pub(crate) fn remove_first_indirect_call_for_test(&mut self) -> bool {
        let Some(deleted) = self.call_sites.iter().find_map(|(id, call)| {
            matches!(call.edge, CallableEdge::Indirect { .. }).then_some(id)
        }) else {
            return false;
        };
        let previous = std::mem::replace(&mut self.call_sites, PrimaryMap::new());
        self.call_by_site.clear();
        for (id, call) in previous.iter() {
            if id == deleted {
                continue;
            }
            let fresh = self.call_sites.push(call.clone());
            self.call_by_site
                .insert((call.owner_definition, call.node), fresh);
        }
        true
    }

    /// C4 terminal-bijection corruption: cardinality and row field widths stay.
    #[cfg(test)]
    pub(crate) fn c4_alias_second_row_for_test(&mut self, construction: bool) -> bool {
        if construction {
            let Some(first) = self.constructions.values().next().cloned() else {
                return false;
            };
            let Some(second) = self.constructions.values_mut().nth(1) else {
                return false;
            };
            *second = first;
        } else {
            let Some(first) = self.call_sites.values().next().cloned() else {
                return false;
            };
            let Some(second) = self.call_sites.values_mut().nth(1) else {
                return false;
            };
            *second = first;
        }
        true
    }

    /// C4 iteration population corruption: duplicate one site and omit another.
    #[cfg(test)]
    pub(crate) fn c4_alias_second_iteration_for_test(&mut self) -> bool {
        let Some(first) = self.iterations.values().next().cloned() else {
            return false;
        };
        let Some(second) = self.iterations.values_mut().nth(1) else {
            return false;
        };
        *second = first;
        true
    }

    #[cfg(test)]
    pub(crate) fn duplicate_first_call_site_for_test(&mut self) -> bool {
        let Some(call) = self.call_sites.values().next().cloned() else {
            return false;
        };
        self.call_sites.push(call);
        true
    }

    #[cfg(test)]
    pub(crate) fn remove_all_iterations_for_test(&mut self) -> bool {
        if self.iterations.is_empty() {
            return false;
        }
        self.iterations = PrimaryMap::new();
        true
    }

    #[cfg(test)]
    pub(crate) fn duplicate_first_iteration_for_test(&mut self) -> bool {
        let Some(iteration) = self.iterations.values().next().cloned() else {
            return false;
        };
        self.iterations.push(iteration);
        true
    }

    #[cfg(test)]
    pub(crate) fn change_first_traversal_ordinal_for_test(&mut self) -> bool {
        let Some(invocation) = self.traversal_invocations.first_mut() else {
            return false;
        };
        let CallableCandidateKnowledge::Closed { candidates } = &mut invocation.candidates else {
            return false;
        };
        let Some(first) = candidates.first_mut() else {
            return false;
        };
        first.ordinal = first.ordinal.saturating_add(1);
        true
    }

    #[cfg(test)]
    pub(crate) fn set_first_indirect_candidates_for_test(
        &mut self,
        candidates: Box<[DefId]>,
    ) -> bool {
        let Some(call) = self
            .call_sites
            .values_mut()
            .find(|call| matches!(call.edge, CallableEdge::Indirect { .. }))
        else {
            return false;
        };
        let CallableEdge::Indirect {
            closed_candidates, ..
        } = &mut call.edge
        else {
            return false;
        };
        *closed_candidates = Some(candidates);
        true
    }

    #[cfg(test)]
    pub(crate) fn reverse_first_indirect_candidates_for_test(&mut self) -> bool {
        let Some(call) = self
            .call_sites
            .values_mut()
            .find(|call| matches!(call.edge, CallableEdge::Indirect { .. }))
        else {
            return false;
        };
        let CallableEdge::Indirect {
            closed_candidates: Some(candidates),
            ..
        } = &mut call.edge
        else {
            return false;
        };
        candidates.reverse();
        true
    }

    #[cfg(test)]
    pub(crate) fn force_all_sccs_closed_for_test(&mut self) -> bool {
        if self.recursion_sccs.is_empty() {
            return false;
        }
        for (_, scc) in self.recursion_sccs.iter_mut() {
            scc.completeness = CallTopologyCompleteness::Closed;
        }
        true
    }

    #[cfg(test)]
    pub(crate) fn flip_first_scc_completeness_for_test(&mut self) -> bool {
        let Some((_, scc)) = self.recursion_sccs.iter_mut().next() else {
            return false;
        };
        scc.completeness = match scc.completeness {
            CallTopologyCompleteness::Closed => CallTopologyCompleteness::ContainsOpenIndirect,
            CallTopologyCompleteness::ContainsOpenIndirect => CallTopologyCompleteness::Closed,
        };
        true
    }

    #[cfg(test)]
    pub(crate) fn force_collision_for_test(
        &mut self,
        fingerprint: CallableTopologyFingerprint,
        canonical_bytes: Box<[u8]>,
    ) {
        self.fingerprint = fingerprint;
        self.canonical_bytes = canonical_bytes;
    }
}
