//! Private EA-3E-B source-wide propagation and operational projections.
//!
//! This module deliberately exposes no compiler typestate. It consumes the
//! frozen EA-3E-A private transaction, derives all B authority from the
//! retained EA-3D snapshot, and stops before bound-use applicability.

use super::*;
use crate::compiler::effect_audit::{
    FailureAndTotalitySummary, OperationalSummary, OrderedFailureExpr, RecoverableFailureIdentity,
    ResourceObservationExpr, SemanticEffectExpr, Totality,
};
use crate::compiler::effect_preparation::effect_control::{
    CurrentControlManifest, ResolvedControlKind,
};
use crate::compiler::effect_structure::StructuralRegionKind;
use crate::pcg::ids::DefId;
use std::collections::{BTreeMap, BTreeSet};

mod applicability;
mod failure_closure;

pub(crate) use applicability::{
    Ea3eReadyOperationalProgram, EffectAuditFinalization, EffectAuditFinalizationError,
    EffectAuditedMonoCatProgram, resolve_ea3e,
};

const B_COORDINATE_DOMAIN: &[u8] = b"loom.effect-audit.ea3e-b.coordinate";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct PropagatedCoordinateId(u32);

impl PropagatedCoordinateId {
    fn new(index: usize) -> Result<Self, EndpointPropagationError> {
        Ok(Self(u32::try_from(index).map_err(|_| {
            EndpointPropagationError::CoordinateCountOverflow
        })?))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum PropagatedCoordinateKind {
    DefinitionEntry,
    ExpressionOccurrence,
    SequenceChild,
    ChoiceRegion,
    ChoiceArm,
    Invocation,
    RecursiveInvocation,
    CallableScc,
    CallableMember,
    ControlEquation,
    ControlOutcome,
    EndpointOutcomeProjection,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum StableControlOutcomeKind {
    OptionNone,
    OptionSomeCallback,
    VectorAllocationFailure,
    VectorExhaustedSuccess,
    VectorCallbackSuccess,
    VectorCallbackRecoverableFailure,
    VectorCallbackNonreturn,
    VectorPublication,
    IterateLeftExit,
    IterateRightRecurrence,
    IterateStep,
}

impl StableControlOutcomeKind {
    fn tag(self) -> u8 {
        match self {
            Self::OptionNone => 0x01,
            Self::OptionSomeCallback => 0x02,
            Self::VectorAllocationFailure => 0x03,
            Self::VectorExhaustedSuccess => 0x04,
            Self::VectorCallbackSuccess => 0x05,
            Self::VectorCallbackRecoverableFailure => 0x06,
            Self::VectorCallbackNonreturn => 0x07,
            Self::VectorPublication => 0x08,
            Self::IterateLeftExit => 0x09,
            Self::IterateRightRecurrence => 0x0a,
            Self::IterateStep => 0x0b,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum PropagatedLocalAnchor {
    Definition(DefId),
    Expression {
        expression: super::super::ResolvedOperationalExprId,
        access_path: Box<[u8]>,
    },
    SequenceChild {
        expression: super::super::ResolvedOperationalExprId,
        access_path: Box<[u8]>,
        ordinal: u32,
    },
    ChoiceRegion {
        expression: super::super::ResolvedOperationalExprId,
        access_path: Box<[u8]>,
    },
    ChoiceArm {
        expression: super::super::ResolvedOperationalExprId,
        access_path: Box<[u8]>,
        ordinal: u32,
    },
    Invocation {
        expression: super::super::ResolvedOperationalExprId,
        access_path: Box<[u8]>,
    },
    RecursiveInvocation {
        expression: super::super::ResolvedOperationalExprId,
        access_path: Box<[u8]>,
    },
    CallableScc(crate::compiler::effect_scc::OperationalSccId),
    CallableMember {
        equation_set: super::super::OperationalSccEquationSetId,
        member: u32,
    },
    ControlEquation(crate::compiler::effect_preparation::effect_control::ResolvedControlEquationId),
    ControlOutcome {
        equation: crate::compiler::effect_preparation::effect_control::ResolvedControlEquationId,
        outcome: StableControlOutcomeKind,
    },
    EndpointOutcomeProjection(DefId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PropagatedCoordinate {
    kind: PropagatedCoordinateKind,
    local: PropagatedLocalAnchor,
    stable: StableEndpointCoordinate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PredecessorRelation {
    predecessor: PropagatedCoordinateId,
    successor: PropagatedCoordinateId,
    requires_continuation: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SequenceRelation {
    sequence: PropagatedCoordinateId,
    ordered_slots: Box<[PropagatedCoordinateId]>,
    ordered_children: Box<[PropagatedCoordinateId]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ChoiceRelation {
    expression: PropagatedCoordinateId,
    region: PropagatedCoordinateId,
    ordered_arms: Box<[PropagatedCoordinateId]>,
    ordered_bodies: Box<[PropagatedCoordinateId]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum InvocationTargetRelation {
    Definition(PropagatedCoordinateId),
    RecursiveMember(PropagatedCoordinateId),
    OpenExplicit,
    MaximalUnknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct InvocationRelation {
    expression: PropagatedCoordinateId,
    invocation: PropagatedCoordinateId,
    target: InvocationTargetRelation,
    // Private, source-reconstructed metadata for this exact occurrence. Full
    // topology equality validates it; historical canonical path bytes omit it.
    root_kind: ExpressionRootKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ControlRelation {
    expression: Option<PropagatedCoordinateId>,
    equation: PropagatedCoordinateId,
    ordered_outcomes: Box<[PropagatedCoordinateId]>,
    kind: ResolvedControlKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DefinitionRelation {
    entry: PropagatedCoordinateId,
    root: PropagatedCoordinateId,
    projection: PropagatedCoordinateId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PropagationTopology {
    coordinates: Box<[PropagatedCoordinate]>,
    predecessors: Box<[PredecessorRelation]>,
    sequences: Box<[SequenceRelation]>,
    choices: Box<[ChoiceRelation]>,
    invocations: Box<[InvocationRelation]>,
    controls: Box<[ControlRelation]>,
    definitions: Box<[DefinitionRelation]>,
    canonical_bytes: CanonicalByteParts,
}

/// Canonical bytes held as consecutive parts. A coordinate's shared binding
/// buffer is referenced, not copied, so a topology's canonical bytes stay
/// linear in program size. Equality is over the concatenated bytes.
#[derive(Clone)]
struct CanonicalByteParts {
    parts: Vec<CanonicalBytePart>,
}

#[derive(Clone)]
enum CanonicalBytePart {
    Owned(Box<[u8]>),
    Shared(Arc<[u8]>),
}

impl CanonicalBytePart {
    fn bytes(&self) -> &[u8] {
        match self {
            Self::Owned(bytes) => bytes,
            Self::Shared(bytes) => bytes,
        }
    }
}

impl CanonicalByteParts {
    fn slices(&self) -> Vec<&[u8]> {
        self.parts.iter().map(CanonicalBytePart::bytes).collect()
    }

    fn len(&self) -> usize {
        self.parts.iter().map(|part| part.bytes().len()).sum()
    }

    /// The canonical bytes as one buffer; transient use only.
    fn to_vec(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.len());
        for part in self.parts.iter() {
            bytes.extend_from_slice(part.bytes());
        }
        bytes
    }
}

impl PartialEq for CanonicalByteParts {
    fn eq(&self, other: &Self) -> bool {
        let aligned = self.parts.len() == other.parts.len()
            && self
                .parts
                .iter()
                .zip(other.parts.iter())
                .all(|pair| match pair {
                    (CanonicalBytePart::Shared(left), CanonicalBytePart::Shared(right)) => {
                        Arc::ptr_eq(left, right) || left == right
                    }
                    (left, right) => left.bytes() == right.bytes(),
                });
        aligned
            || (self.len() == other.len()
                && compare_byte_parts(&self.slices(), &other.slices()) == std::cmp::Ordering::Equal)
    }
}

impl Eq for CanonicalByteParts {}

impl std::fmt::Debug for CanonicalByteParts {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self.to_vec().as_slice(), formatter)
    }
}

#[derive(Default)]
struct CanonicalBytePartsBuilder {
    parts: Vec<CanonicalBytePart>,
    owned: Vec<u8>,
}

impl CanonicalBytePartsBuilder {
    /// `put_bytes` of the coordinate's canonical bytes, sharing its binding buffer.
    fn put_coordinate(
        &mut self,
        coordinate: &StableEndpointCoordinate,
    ) -> Result<(), EndpointPropagationError> {
        put_len(&mut self.owned, coordinate.canonical_len())?;
        self.owned.extend_from_slice(&coordinate.head);
        if !coordinate.shared.is_empty() {
            let owned = std::mem::take(&mut self.owned);
            if !owned.is_empty() {
                self.parts
                    .push(CanonicalBytePart::Owned(owned.into_boxed_slice()));
            }
            self.parts
                .push(CanonicalBytePart::Shared(Arc::clone(&coordinate.shared)));
        }
        self.owned.extend_from_slice(&coordinate.tail);
        Ok(())
    }

    fn finish(self) -> CanonicalByteParts {
        let Self { mut parts, owned } = self;
        if !owned.is_empty() {
            parts.push(CanonicalBytePart::Owned(owned.into_boxed_slice()));
        }
        CanonicalByteParts { parts }
    }
}

#[derive(Clone, Debug)]
struct OccurrenceRecord {
    owner: DefId,
    expression: super::super::ResolvedOperationalExprId,
    access_path: Box<[u8]>,
    root_kind: ExpressionRootKind,
}

// A binding and the prefix memo its coordinates may read, if any.
type CoordinateSource<'a> = (&'a EndpointSourceBinding, Option<&'a CoordinatePrefixCache>);

#[cfg(test)]
fn propagated_coordinate(
    binding: &EndpointSourceBinding,
    kind: PropagatedCoordinateKind,
    payload: &[u8],
) -> Result<StableEndpointCoordinate, EndpointPropagationError> {
    propagated_coordinate_from(
        (binding, Some(&binding.coordinate_prefix_cache)),
        kind,
        payload,
    )
}

fn propagated_coordinate_from(
    (binding, memo): CoordinateSource<'_>,
    kind: PropagatedCoordinateKind,
    payload: &[u8],
) -> Result<StableEndpointCoordinate, EndpointPropagationError> {
    // The payload is `B_COORDINATE_DOMAIN ‖ version ‖ framed binding identity ‖
    // kind ‖ framed payload`, with the binding identity shared, not copied.
    let mut prefix = Vec::new();
    put_bytes(&mut prefix, B_COORDINATE_DOMAIN)?;
    prefix.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    put_len(&mut prefix, binding.identity.canonical_bytes().len())?;
    let mut bytes = Vec::new();
    bytes.push(match kind {
        PropagatedCoordinateKind::DefinitionEntry => 0x01,
        PropagatedCoordinateKind::ExpressionOccurrence => 0x02,
        PropagatedCoordinateKind::SequenceChild => 0x03,
        PropagatedCoordinateKind::ChoiceRegion => 0x04,
        PropagatedCoordinateKind::ChoiceArm => 0x05,
        PropagatedCoordinateKind::Invocation => 0x06,
        PropagatedCoordinateKind::RecursiveInvocation => 0x07,
        PropagatedCoordinateKind::CallableScc => 0x08,
        PropagatedCoordinateKind::CallableMember => 0x09,
        PropagatedCoordinateKind::ControlEquation => 0x0a,
        PropagatedCoordinateKind::ControlOutcome => 0x0b,
        PropagatedCoordinateKind::EndpointOutcomeProjection => 0x0c,
    });
    put_bytes(&mut bytes, payload)?;
    Ok(StableEndpointCoordinate::from_shared_payload_with_cache(
        SharedCoordinatePayload {
            prefix,
            shared: binding.identity.shared_canonical_bytes(),
            suffix: bytes,
        },
        memo,
    )?)
}

fn definition_root_path(identity: &[u8]) -> Result<Box<[u8]>, EndpointPropagationError> {
    Ok(RootedExpressionPath::definition(identity)?.bytes)
}

fn iterate_root_path(
    iterate: &crate::compiler::effect_preparation::effect_control::CurrentIterateManifest,
    definitions: &BTreeMap<DefId, Box<[u8]>>,
) -> Result<Box<[u8]>, EndpointPropagationError> {
    Ok(RootedExpressionPath::iterate_step(iterate, definitions)?.bytes)
}

fn expression_occurrences(
    snapshot: &Ea3dSemanticSnapshot,
    definitions: &BTreeMap<DefId, Box<[u8]>>,
    meter: &mut PropagationBudgetMeter,
) -> Result<Box<[OccurrenceRecord]>, EndpointPropagationError> {
    let expressions = snapshot
        .resolved_expressions
        .iter()
        .map(|(id, node)| (*id, node))
        .collect::<BTreeMap<_, _>>();
    let equation_sets = snapshot
        .equation_sets
        .iter()
        .map(|(id, set)| (*id, set))
        .collect::<BTreeMap<_, _>>();
    let mut pending = Vec::new();
    for (_, summary) in snapshot.definition_summaries.iter() {
        let identity = definitions
            .get(&summary.definition)
            .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
        let root = match summary.body {
            super::super::DefinitionOperationalBody::Acyclic { root } => root,
            super::super::DefinitionOperationalBody::RecursiveEntry {
                equation_set,
                entry_member,
                ..
            } => equation_sets
                .get(&equation_set)
                .and_then(|set| set.members.get(entry_member as usize))
                .map(|member| member.root)
                .ok_or(EndpointPropagationError::SourceTopologyMismatch)?,
        };
        pending.push((
            summary.definition,
            root,
            RootedExpressionPath::definition(identity)?,
        ));
    }
    // Closed traversal candidates and other control-owned invocations can be
    // retained as current invocation occurrences without being children of a
    // definition's structural root. Their exact invocation occurrence is a
    // canonical root, not an arena-ordinal fallback.
    for (expression, node) in expressions.iter() {
        let invocation = match node {
            super::super::ResolvedOperationalExprNode::Invocation { invocation, .. }
            | super::super::ResolvedOperationalExprNode::RecursiveMemberInvocation {
                invocation,
                ..
            } => Some(invocation),
            _ => None,
        };
        if let Some(invocation) = invocation {
            let owner = definitions
                .get(&invocation.caller_definition)
                .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
            pending.push((
                invocation.caller_definition,
                *expression,
                RootedExpressionPath::detached_invocation(owner, invocation)?,
            ));
        }
    }
    for manifest in snapshot.control_dependencies.iter() {
        if let CurrentControlManifest::Iterate(iterate) = manifest {
            pending.push((
                iterate.occurrence.owner_definition,
                iterate.step_expression,
                RootedExpressionPath::iterate_step(iterate, definitions)?,
            ));
        }
    }
    pending.sort_by(|left, right| left.2.bytes.cmp(&right.2.bytes));
    let mut work = pending.into_iter().rev().collect::<Vec<_>>();
    let mut seen = BTreeMap::new();
    let mut result = Vec::new();
    while let Some((owner, expression, path)) = work.pop() {
        meter.charge(PropagationResource::CoordinateInventory, 1)?;
        if let Some(previous) = seen.insert((expression, path.bytes.clone()), path.root_kind) {
            if previous != path.root_kind {
                return Err(EndpointPropagationError::SourceTopologyMismatch);
            }
            continue;
        }
        let node = expressions
            .get(&expression)
            .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
        result.push(OccurrenceRecord {
            owner,
            expression,
            access_path: path.bytes.clone(),
            root_kind: path.root_kind,
        });
        match node {
            super::super::ResolvedOperationalExprNode::Seq(children) => {
                for (ordinal, child) in children.iter().copied().enumerate().rev() {
                    work.push((owner, child, path.child(0x10, ordinal, None)?));
                }
            }
            super::super::ResolvedOperationalExprNode::Choice { arms, .. } => {
                for (ordinal, arm) in arms.iter().enumerate().rev() {
                    let identity = encode_resolved_arm_identity(&arm.identity)?;
                    work.push((owner, arm.body, path.child(0x20, ordinal, Some(&identity))?));
                }
            }
            super::super::ResolvedOperationalExprNode::Local { .. }
            | super::super::ResolvedOperationalExprNode::Invocation { .. }
            | super::super::ResolvedOperationalExprNode::RecursiveMemberInvocation { .. }
            | super::super::ResolvedOperationalExprNode::Control { .. } => {}
        }
    }
    let covered = result
        .iter()
        .map(|record| record.expression)
        .collect::<BTreeSet<_>>();
    if covered.len() != expressions.len() {
        return Err(EndpointPropagationError::IncompleteCoordinateInventory);
    }
    result.sort_by(|left, right| left.access_path.cmp(&right.access_path));
    Ok(result.into_boxed_slice())
}

fn encode_region_identity(
    bytes: &mut Vec<u8>,
    region: &super::super::ResolvedOperationalRegionIdentity,
    definitions: &BTreeMap<DefId, Box<[u8]>>,
) -> Result<(), EndpointPropagationError> {
    match region {
        super::super::ResolvedOperationalRegionIdentity::Structural(region) => {
            bytes.push(0x01);
            encode_occurrence_coordinate(bytes, &region.occurrence, definitions)?;
            bytes.push(match region.kind {
                StructuralRegionKind::Case => 0x01,
                StructuralRegionKind::Decision => 0x02,
                StructuralRegionKind::OptionTraversal => 0x03,
                StructuralRegionKind::VectorTraversal => 0x04,
            });
        }
        super::super::ResolvedOperationalRegionIdentity::IndirectDispatch(occurrence) => {
            bytes.push(0x02);
            encode_occurrence_coordinate(bytes, occurrence, definitions)?;
        }
    }
    Ok(())
}

fn encode_invocation_identity(
    invocation: &super::super::InvocationRegionIdentity,
    definitions: &BTreeMap<DefId, Box<[u8]>>,
) -> Result<Box<[u8]>, EndpointPropagationError> {
    let mut bytes = Vec::new();
    let owner = definitions
        .get(&invocation.caller_definition)
        .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
    put_bytes(&mut bytes, owner)?;
    put_len(&mut bytes, invocation.call_occurrence_path.len())?;
    for component in invocation.call_occurrence_path.iter() {
        bytes.extend_from_slice(&component.to_le_bytes());
    }
    match invocation.dispatch_arm {
        None => bytes.push(0x00),
        Some(arm) => {
            bytes.push(0x01);
            bytes.extend_from_slice(&arm.to_le_bytes());
        }
    }
    Ok(bytes.into_boxed_slice())
}

fn control_outcomes(manifest: &CurrentControlManifest) -> Box<[StableControlOutcomeKind]> {
    match manifest {
        CurrentControlManifest::Traversal(value) => match value.context.kind {
            ResolvedControlKind::OptionMap => Box::new([
                StableControlOutcomeKind::OptionNone,
                StableControlOutcomeKind::OptionSomeCallback,
            ]),
            ResolvedControlKind::VectorMap => Box::new([
                StableControlOutcomeKind::VectorAllocationFailure,
                StableControlOutcomeKind::VectorExhaustedSuccess,
                StableControlOutcomeKind::VectorCallbackSuccess,
                StableControlOutcomeKind::VectorCallbackRecoverableFailure,
                StableControlOutcomeKind::VectorCallbackNonreturn,
                StableControlOutcomeKind::VectorPublication,
            ]),
            ResolvedControlKind::Iterate => Box::new([]),
        },
        CurrentControlManifest::Iterate(_) => Box::new([
            StableControlOutcomeKind::IterateLeftExit,
            StableControlOutcomeKind::IterateRightRecurrence,
            StableControlOutcomeKind::IterateStep,
        ]),
    }
}

fn push_coordinate(
    pending: &mut Vec<PropagatedCoordinate>,
    source: CoordinateSource<'_>,
    kind: PropagatedCoordinateKind,
    local: PropagatedLocalAnchor,
    payload: &[u8],
) -> Result<(), EndpointPropagationError> {
    pending.push(PropagatedCoordinate {
        kind,
        local,
        stable: propagated_coordinate_from(source, kind, payload)?,
    });
    Ok(())
}

fn build_topology(
    binding: &EndpointSourceBinding,
    meter: &mut PropagationBudgetMeter,
) -> Result<PropagationTopology, EndpointPropagationError> {
    build_topology_from(binding, Some(&binding.coordinate_prefix_cache), meter)
}

fn build_topology_from(
    binding: &EndpointSourceBinding,
    memo: Option<&CoordinatePrefixCache>,
    meter: &mut PropagationBudgetMeter,
) -> Result<PropagationTopology, EndpointPropagationError> {
    let snapshot = &binding.snapshot;
    let binding: CoordinateSource<'_> = (binding, memo);
    let definitions = stable_definition_identities(snapshot)?;
    let occurrences = expression_occurrences(snapshot, &definitions, meter)?;
    let expressions = snapshot
        .resolved_expressions
        .iter()
        .map(|(id, node)| (*id, node))
        .collect::<BTreeMap<_, _>>();
    let summaries = snapshot
        .definition_summaries
        .iter()
        .map(|(id, summary)| (*id, summary))
        .collect::<BTreeMap<_, _>>();
    let equation_sets = snapshot
        .equation_sets
        .iter()
        .map(|(id, set)| (*id, set))
        .collect::<BTreeMap<_, _>>();
    let scc_records = snapshot
        .scc_records
        .iter()
        .map(|(id, record)| (*id, record))
        .collect::<BTreeMap<_, _>>();

    let mut pending = Vec::new();
    for (_, summary) in snapshot.definition_summaries.iter() {
        let identity = definitions
            .get(&summary.definition)
            .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
        push_coordinate(
            &mut pending,
            binding,
            PropagatedCoordinateKind::DefinitionEntry,
            PropagatedLocalAnchor::Definition(summary.definition),
            identity,
        )?;
        let mut projection_payload = Vec::new();
        put_bytes(&mut projection_payload, identity)?;
        projection_payload.push(0x01);
        push_coordinate(
            &mut pending,
            binding,
            PropagatedCoordinateKind::EndpointOutcomeProjection,
            PropagatedLocalAnchor::EndpointOutcomeProjection(summary.definition),
            &projection_payload,
        )?;
    }
    for occurrence in occurrences.iter() {
        push_coordinate(
            &mut pending,
            binding,
            PropagatedCoordinateKind::ExpressionOccurrence,
            PropagatedLocalAnchor::Expression {
                expression: occurrence.expression,
                access_path: occurrence.access_path.clone(),
            },
            &occurrence.access_path,
        )?;
        let node = expressions
            .get(&occurrence.expression)
            .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
        match node {
            super::super::ResolvedOperationalExprNode::Seq(children) => {
                for ordinal in 0..children.len() {
                    let ordinal = u32::try_from(ordinal)
                        .map_err(|_| EndpointPropagationError::CoordinateCountOverflow)?;
                    let mut payload = occurrence.access_path.to_vec();
                    payload.push(0x31);
                    payload.extend_from_slice(&ordinal.to_le_bytes());
                    push_coordinate(
                        &mut pending,
                        binding,
                        PropagatedCoordinateKind::SequenceChild,
                        PropagatedLocalAnchor::SequenceChild {
                            expression: occurrence.expression,
                            access_path: occurrence.access_path.clone(),
                            ordinal,
                        },
                        &payload,
                    )?;
                }
            }
            super::super::ResolvedOperationalExprNode::Choice { region, arms } => {
                let mut region_payload = occurrence.access_path.to_vec();
                region_payload.push(0x41);
                encode_region_identity(&mut region_payload, region, &definitions)?;
                push_coordinate(
                    &mut pending,
                    binding,
                    PropagatedCoordinateKind::ChoiceRegion,
                    PropagatedLocalAnchor::ChoiceRegion {
                        expression: occurrence.expression,
                        access_path: occurrence.access_path.clone(),
                    },
                    &region_payload,
                )?;
                for (ordinal, arm) in arms.iter().enumerate() {
                    let ordinal = u32::try_from(ordinal)
                        .map_err(|_| EndpointPropagationError::CoordinateCountOverflow)?;
                    let mut arm_payload = region_payload.clone();
                    arm_payload.push(0x42);
                    arm_payload.extend_from_slice(&ordinal.to_le_bytes());
                    put_bytes(
                        &mut arm_payload,
                        &encode_resolved_arm_identity(&arm.identity)?,
                    )?;
                    push_coordinate(
                        &mut pending,
                        binding,
                        PropagatedCoordinateKind::ChoiceArm,
                        PropagatedLocalAnchor::ChoiceArm {
                            expression: occurrence.expression,
                            access_path: occurrence.access_path.clone(),
                            ordinal,
                        },
                        &arm_payload,
                    )?;
                }
            }
            super::super::ResolvedOperationalExprNode::Invocation { invocation, .. } => {
                let mut payload = occurrence.access_path.to_vec();
                payload.push(0x51);
                put_bytes(
                    &mut payload,
                    &encode_invocation_identity(invocation, &definitions)?,
                )?;
                push_coordinate(
                    &mut pending,
                    binding,
                    PropagatedCoordinateKind::Invocation,
                    PropagatedLocalAnchor::Invocation {
                        expression: occurrence.expression,
                        access_path: occurrence.access_path.clone(),
                    },
                    &payload,
                )?;
            }
            super::super::ResolvedOperationalExprNode::RecursiveMemberInvocation {
                scc,
                target_member,
                invocation,
            } => {
                let record = scc_records
                    .get(scc)
                    .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
                let mut payload = occurrence.access_path.to_vec();
                payload.push(0x52);
                put_bytes(
                    &mut payload,
                    &encode_invocation_identity(invocation, &definitions)?,
                )?;
                put_bytes(&mut payload, &record.canonical_bytes)?;
                payload.extend_from_slice(&target_member.to_le_bytes());
                push_coordinate(
                    &mut pending,
                    binding,
                    PropagatedCoordinateKind::RecursiveInvocation,
                    PropagatedLocalAnchor::RecursiveInvocation {
                        expression: occurrence.expression,
                        access_path: occurrence.access_path.clone(),
                    },
                    &payload,
                )?;
            }
            super::super::ResolvedOperationalExprNode::Local { .. }
            | super::super::ResolvedOperationalExprNode::Control { .. } => {}
        }
    }
    for (scc, record) in snapshot.scc_records.iter() {
        push_coordinate(
            &mut pending,
            binding,
            PropagatedCoordinateKind::CallableScc,
            PropagatedLocalAnchor::CallableScc(*scc),
            &record.canonical_bytes,
        )?;
    }
    for (equation_set, set) in snapshot.equation_sets.iter() {
        let record = scc_records
            .get(&set.scc)
            .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
        for (ordinal, member) in set.members.iter().enumerate() {
            let ordinal = u32::try_from(ordinal)
                .map_err(|_| EndpointPropagationError::CoordinateCountOverflow)?;
            if ordinal != member.member_ordinal {
                return Err(EndpointPropagationError::SourceTopologyMismatch);
            }
            let mut payload = Vec::new();
            put_bytes(&mut payload, &record.canonical_bytes)?;
            payload.extend_from_slice(&member.member_ordinal.to_le_bytes());
            put_bytes(&mut payload, member.definition.canonical_bytes())?;
            push_coordinate(
                &mut pending,
                binding,
                PropagatedCoordinateKind::CallableMember,
                PropagatedLocalAnchor::CallableMember {
                    equation_set: *equation_set,
                    member: ordinal,
                },
                &payload,
            )?;
        }
    }
    for manifest in snapshot.control_dependencies.iter() {
        let mut payload = Vec::new();
        encode_control_manifest_coordinate(&mut payload, manifest, &definitions)?;
        push_coordinate(
            &mut pending,
            binding,
            PropagatedCoordinateKind::ControlEquation,
            PropagatedLocalAnchor::ControlEquation(manifest.equation()),
            &payload,
        )?;
        for outcome in control_outcomes(manifest) {
            let mut outcome_payload = payload.clone();
            outcome_payload.push(0x61);
            outcome_payload.push(outcome.tag());
            push_coordinate(
                &mut pending,
                binding,
                PropagatedCoordinateKind::ControlOutcome,
                PropagatedLocalAnchor::ControlOutcome {
                    equation: manifest.equation(),
                    outcome,
                },
                &outcome_payload,
            )?;
        }
    }
    meter.charge(PropagationResource::EndpointCoordinates, pending.len())?;
    pending.sort_by(|left, right| left.stable.cmp(&right.stable));
    if pending
        .windows(2)
        .any(|pair| pair[0].stable == pair[1].stable)
    {
        return Err(EndpointPropagationError::DuplicateCoordinate);
    }
    let coordinates = pending.into_boxed_slice();
    let mut by_anchor = BTreeMap::new();
    for (index, coordinate) in coordinates.iter().enumerate() {
        let id = PropagatedCoordinateId::new(index)?;
        if by_anchor.insert(coordinate.local.clone(), id).is_some() {
            return Err(EndpointPropagationError::DuplicateCoordinate);
        }
    }
    let lookup = |anchor: &PropagatedLocalAnchor| {
        by_anchor
            .get(anchor)
            .copied()
            .ok_or(EndpointPropagationError::IncompleteCoordinateInventory)
    };

    let mut predecessors = Vec::new();
    let mut sequences = Vec::new();
    let mut choices = Vec::new();
    let mut invocations = Vec::new();
    let mut controls = Vec::new();
    let mut definition_relations = Vec::new();
    for (_, summary) in snapshot.definition_summaries.iter() {
        let identity = definitions
            .get(&summary.definition)
            .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
        let root = match summary.body {
            super::super::DefinitionOperationalBody::Acyclic { root } => root,
            super::super::DefinitionOperationalBody::RecursiveEntry {
                equation_set,
                entry_member,
                ..
            } => equation_sets
                .get(&equation_set)
                .and_then(|set| set.members.get(entry_member as usize))
                .map(|member| member.root)
                .ok_or(EndpointPropagationError::SourceTopologyMismatch)?,
        };
        let root_path = definition_root_path(identity)?;
        let entry = lookup(&PropagatedLocalAnchor::Definition(summary.definition))?;
        let root = lookup(&PropagatedLocalAnchor::Expression {
            expression: root,
            access_path: root_path,
        })?;
        let projection = lookup(&PropagatedLocalAnchor::EndpointOutcomeProjection(
            summary.definition,
        ))?;
        predecessors.push(PredecessorRelation {
            predecessor: entry,
            successor: root,
            requires_continuation: false,
        });
        definition_relations.push(DefinitionRelation {
            entry,
            root,
            projection,
        });
    }
    let summary_definitions = summaries
        .iter()
        .map(|(id, summary)| (*id, summary.definition))
        .collect::<BTreeMap<_, _>>();
    let equation_by_scc = equation_sets
        .iter()
        .map(|(id, set)| (set.scc, *id))
        .collect::<BTreeMap<_, _>>();
    for occurrence in occurrences.iter() {
        let expression_coordinate = lookup(&PropagatedLocalAnchor::Expression {
            expression: occurrence.expression,
            access_path: occurrence.access_path.clone(),
        })?;
        let node = expressions
            .get(&occurrence.expression)
            .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
        match node {
            super::super::ResolvedOperationalExprNode::Seq(children) => {
                let mut slots = Vec::new();
                let mut bodies = Vec::new();
                for (ordinal, child) in children.iter().copied().enumerate() {
                    let ordinal_u32 = u32::try_from(ordinal)
                        .map_err(|_| EndpointPropagationError::CoordinateCountOverflow)?;
                    let slot = lookup(&PropagatedLocalAnchor::SequenceChild {
                        expression: occurrence.expression,
                        access_path: occurrence.access_path.clone(),
                        ordinal: ordinal_u32,
                    })?;
                    let child_path =
                        extend_expression_path(&occurrence.access_path, 0x10, ordinal, None)?;
                    let body = lookup(&PropagatedLocalAnchor::Expression {
                        expression: child,
                        access_path: child_path,
                    })?;
                    predecessors.push(PredecessorRelation {
                        predecessor: if ordinal == 0 {
                            expression_coordinate
                        } else {
                            bodies[ordinal - 1]
                        },
                        successor: slot,
                        requires_continuation: ordinal != 0,
                    });
                    predecessors.push(PredecessorRelation {
                        predecessor: slot,
                        successor: body,
                        requires_continuation: false,
                    });
                    slots.push(slot);
                    bodies.push(body);
                }
                sequences.push(SequenceRelation {
                    sequence: expression_coordinate,
                    ordered_slots: slots.into_boxed_slice(),
                    ordered_children: bodies.into_boxed_slice(),
                });
            }
            super::super::ResolvedOperationalExprNode::Choice { arms, .. } => {
                let region = lookup(&PropagatedLocalAnchor::ChoiceRegion {
                    expression: occurrence.expression,
                    access_path: occurrence.access_path.clone(),
                })?;
                predecessors.push(PredecessorRelation {
                    predecessor: expression_coordinate,
                    successor: region,
                    requires_continuation: false,
                });
                let mut arm_coordinates = Vec::new();
                let mut body_coordinates = Vec::new();
                for (ordinal, arm) in arms.iter().enumerate() {
                    let arm_coordinate = lookup(&PropagatedLocalAnchor::ChoiceArm {
                        expression: occurrence.expression,
                        access_path: occurrence.access_path.clone(),
                        ordinal: u32::try_from(ordinal)
                            .map_err(|_| EndpointPropagationError::CoordinateCountOverflow)?,
                    })?;
                    let identity = encode_resolved_arm_identity(&arm.identity)?;
                    let body_path = extend_expression_path(
                        &occurrence.access_path,
                        0x20,
                        ordinal,
                        Some(&identity),
                    )?;
                    let body_coordinate = lookup(&PropagatedLocalAnchor::Expression {
                        expression: arm.body,
                        access_path: body_path,
                    })?;
                    predecessors.push(PredecessorRelation {
                        predecessor: region,
                        successor: arm_coordinate,
                        requires_continuation: false,
                    });
                    predecessors.push(PredecessorRelation {
                        predecessor: arm_coordinate,
                        successor: body_coordinate,
                        requires_continuation: false,
                    });
                    arm_coordinates.push(arm_coordinate);
                    body_coordinates.push(body_coordinate);
                }
                choices.push(ChoiceRelation {
                    expression: expression_coordinate,
                    region,
                    ordered_arms: arm_coordinates.into_boxed_slice(),
                    ordered_bodies: body_coordinates.into_boxed_slice(),
                });
            }
            super::super::ResolvedOperationalExprNode::Invocation { target, .. } => {
                let invocation = lookup(&PropagatedLocalAnchor::Invocation {
                    expression: occurrence.expression,
                    access_path: occurrence.access_path.clone(),
                })?;
                predecessors.push(PredecessorRelation {
                    predecessor: expression_coordinate,
                    successor: invocation,
                    requires_continuation: false,
                });
                let target = match target {
                    super::super::ResolvedInvocationTarget::Definition(summary) => {
                        let definition = summary_definitions
                            .get(summary)
                            .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
                        InvocationTargetRelation::Definition(lookup(
                            &PropagatedLocalAnchor::Definition(*definition),
                        )?)
                    }
                    super::super::ResolvedInvocationTarget::ProtocolBound(_)
                    | super::super::ResolvedInvocationTarget::TopologyBound(_) => {
                        InvocationTargetRelation::OpenExplicit
                    }
                    super::super::ResolvedInvocationTarget::UnknownOpenProtocol(_) => {
                        InvocationTargetRelation::MaximalUnknown
                    }
                };
                invocations.push(InvocationRelation {
                    expression: expression_coordinate,
                    invocation,
                    target,
                    root_kind: occurrence.root_kind,
                });
            }
            super::super::ResolvedOperationalExprNode::RecursiveMemberInvocation {
                scc,
                target_member,
                ..
            } => {
                let invocation = lookup(&PropagatedLocalAnchor::RecursiveInvocation {
                    expression: occurrence.expression,
                    access_path: occurrence.access_path.clone(),
                })?;
                predecessors.push(PredecessorRelation {
                    predecessor: expression_coordinate,
                    successor: invocation,
                    requires_continuation: false,
                });
                let equation_set = equation_by_scc
                    .get(scc)
                    .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
                invocations.push(InvocationRelation {
                    expression: expression_coordinate,
                    invocation,
                    target: InvocationTargetRelation::RecursiveMember(lookup(
                        &PropagatedLocalAnchor::CallableMember {
                            equation_set: *equation_set,
                            member: *target_member,
                        },
                    )?),
                    root_kind: occurrence.root_kind,
                });
            }
            super::super::ResolvedOperationalExprNode::Control {
                occurrence: control_occurrence,
                equation,
            } => {
                let equation_coordinate =
                    lookup(&PropagatedLocalAnchor::ControlEquation(*equation))?;
                predecessors.push(PredecessorRelation {
                    predecessor: expression_coordinate,
                    successor: equation_coordinate,
                    requires_continuation: false,
                });
                let manifest = snapshot
                    .control_dependencies
                    .iter()
                    .find(|manifest| manifest.equation() == *equation)
                    .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
                if let CurrentControlManifest::Iterate(iterate) = manifest {
                    if control_occurrence != &iterate.occurrence
                        || occurrence.owner != iterate.occurrence.owner_definition
                    {
                        return Err(EndpointPropagationError::SourceTopologyMismatch);
                    }
                    let step = lookup(&PropagatedLocalAnchor::Expression {
                        expression: iterate.step_expression,
                        access_path: iterate_root_path(iterate, &definitions)?,
                    })?;
                    // The step runs on entry to this occurrence, before the
                    // control can choose its exit or recurrence outcome.
                    predecessors.push(PredecessorRelation {
                        predecessor: expression_coordinate,
                        successor: step,
                        requires_continuation: false,
                    });
                }
                let outcomes = control_outcomes(manifest)
                    .iter()
                    .map(|outcome| {
                        lookup(&PropagatedLocalAnchor::ControlOutcome {
                            equation: *equation,
                            outcome: *outcome,
                        })
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                for outcome in outcomes.iter().copied() {
                    predecessors.push(PredecessorRelation {
                        predecessor: equation_coordinate,
                        successor: outcome,
                        requires_continuation: false,
                    });
                }
                let kind = match manifest {
                    CurrentControlManifest::Traversal(value) => value.context.kind,
                    CurrentControlManifest::Iterate(_) => ResolvedControlKind::Iterate,
                };
                controls.push(ControlRelation {
                    expression: Some(expression_coordinate),
                    equation: equation_coordinate,
                    ordered_outcomes: outcomes.into_boxed_slice(),
                    kind,
                });
            }
            super::super::ResolvedOperationalExprNode::Local { .. } => {}
        }
    }
    for (equation_set, set) in equation_sets.iter() {
        for member in set.members.iter() {
            let member_coordinate = lookup(&PropagatedLocalAnchor::CallableMember {
                equation_set: *equation_set,
                member: member.member_ordinal,
            })?;
            let definition = summaries
                .values()
                .find(|summary| summary.identity == member.definition)
                .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
            let identity = definitions
                .get(&definition.definition)
                .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
            let root = lookup(&PropagatedLocalAnchor::Expression {
                expression: member.root,
                access_path: definition_root_path(identity)?,
            })?;
            predecessors.push(PredecessorRelation {
                predecessor: member_coordinate,
                successor: root,
                requires_continuation: false,
            });
        }
    }
    meter.charge(PropagationResource::PredecessorEdges, predecessors.len())?;
    meter.charge(PropagationResource::SequenceRelations, sequences.len())?;
    meter.charge(PropagationResource::RegionArmRelations, choices.len())?;
    meter.charge(PropagationResource::InvocationRelations, invocations.len())?;
    meter.charge(PropagationResource::ControlRelations, controls.len())?;
    predecessors.sort_by_key(|edge| (edge.predecessor, edge.successor, edge.requires_continuation));
    sequences.sort_by_key(|relation| relation.sequence);
    choices.sort_by_key(|relation| relation.region);
    invocations.sort_by_key(|relation| relation.invocation);
    controls.sort_by_key(|relation| relation.equation);
    definition_relations.sort_by_key(|relation| relation.entry);
    if predecessors.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(EndpointPropagationError::DuplicateRelation);
    }
    let canonical_bytes = encode_topology_authority(
        &coordinates,
        &predecessors,
        &sequences,
        &choices,
        &invocations,
        &controls,
        &definition_relations,
    )?;
    Ok(PropagationTopology {
        coordinates,
        predecessors: predecessors.into_boxed_slice(),
        sequences: sequences.into_boxed_slice(),
        choices: choices.into_boxed_slice(),
        invocations: invocations.into_boxed_slice(),
        controls: controls.into_boxed_slice(),
        definitions: definition_relations.into_boxed_slice(),
        canonical_bytes,
    })
}

#[allow(clippy::too_many_arguments)]
fn encode_topology_authority(
    coordinates: &[PropagatedCoordinate],
    predecessors: &[PredecessorRelation],
    sequences: &[SequenceRelation],
    choices: &[ChoiceRelation],
    invocations: &[InvocationRelation],
    controls: &[ControlRelation],
    definitions: &[DefinitionRelation],
) -> Result<CanonicalByteParts, EndpointPropagationError> {
    let stable = |id: PropagatedCoordinateId| {
        coordinates
            .get(id.index())
            .map(|coordinate| &coordinate.stable)
            .ok_or(EndpointPropagationError::SourceTopologyMismatch)
    };
    let mut bytes = CanonicalBytePartsBuilder::default();
    put_bytes(&mut bytes.owned, b"loom.effect-audit.ea3e-b.topology")?;
    bytes
        .owned
        .extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    put_len(&mut bytes.owned, coordinates.len())?;
    for coordinate in coordinates {
        bytes.put_coordinate(&coordinate.stable)?;
    }
    put_len(&mut bytes.owned, predecessors.len())?;
    for edge in predecessors {
        bytes.owned.push(0x11);
        bytes.put_coordinate(stable(edge.predecessor)?)?;
        bytes.put_coordinate(stable(edge.successor)?)?;
        bytes.owned.push(u8::from(edge.requires_continuation));
    }
    put_len(&mut bytes.owned, sequences.len())?;
    for sequence in sequences {
        bytes.owned.push(0x12);
        bytes.put_coordinate(stable(sequence.sequence)?)?;
        put_len(&mut bytes.owned, sequence.ordered_slots.len())?;
        for slot in sequence.ordered_slots.iter().copied() {
            bytes.put_coordinate(stable(slot)?)?;
        }
        put_len(&mut bytes.owned, sequence.ordered_children.len())?;
        for child in sequence.ordered_children.iter().copied() {
            bytes.put_coordinate(stable(child)?)?;
        }
    }
    put_len(&mut bytes.owned, choices.len())?;
    for choice in choices {
        bytes.owned.push(0x13);
        bytes.put_coordinate(stable(choice.expression)?)?;
        bytes.put_coordinate(stable(choice.region)?)?;
        put_len(&mut bytes.owned, choice.ordered_arms.len())?;
        for arm in choice.ordered_arms.iter().copied() {
            bytes.put_coordinate(stable(arm)?)?;
        }
        put_len(&mut bytes.owned, choice.ordered_bodies.len())?;
        for body in choice.ordered_bodies.iter().copied() {
            bytes.put_coordinate(stable(body)?)?;
        }
    }
    put_len(&mut bytes.owned, invocations.len())?;
    for invocation in invocations {
        bytes.owned.push(0x14);
        bytes.put_coordinate(stable(invocation.expression)?)?;
        bytes.put_coordinate(stable(invocation.invocation)?)?;
        match invocation.target {
            InvocationTargetRelation::Definition(target) => {
                bytes.owned.push(0x01);
                bytes.put_coordinate(stable(target)?)?;
            }
            InvocationTargetRelation::RecursiveMember(target) => {
                bytes.owned.push(0x02);
                bytes.put_coordinate(stable(target)?)?;
            }
            InvocationTargetRelation::OpenExplicit => bytes.owned.push(0x03),
            InvocationTargetRelation::MaximalUnknown => bytes.owned.push(0x04),
        }
    }
    put_len(&mut bytes.owned, controls.len())?;
    for control in controls {
        bytes.owned.push(0x15);
        match control.expression {
            Some(expression) => {
                bytes.owned.push(0x01);
                bytes.put_coordinate(stable(expression)?)?;
            }
            None => bytes.owned.push(0x00),
        }
        bytes.put_coordinate(stable(control.equation)?)?;
        bytes.owned.push(match control.kind {
            ResolvedControlKind::OptionMap => 0x01,
            ResolvedControlKind::VectorMap => 0x02,
            ResolvedControlKind::Iterate => 0x03,
        });
        put_len(&mut bytes.owned, control.ordered_outcomes.len())?;
        for outcome in control.ordered_outcomes.iter().copied() {
            bytes.put_coordinate(stable(outcome)?)?;
        }
    }
    put_len(&mut bytes.owned, definitions.len())?;
    for definition in definitions {
        bytes.owned.push(0x16);
        bytes.put_coordinate(stable(definition.entry)?)?;
        bytes.put_coordinate(stable(definition.root)?)?;
        bytes.put_coordinate(stable(definition.projection)?)?;
    }
    Ok(bytes.finish())
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum PropagatedReachability {
    Unknown,
    MayExecute,
    ProvenUnreachable(EndpointConclusionKey),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum PropagatedContinuation {
    Unknown,
    MayContinue,
    ProvenNoContinuation(EndpointConclusionKey),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PropagatedFactRecord {
    coordinate: StableEndpointCoordinate,
    reachability: PropagatedReachability,
    continuation: PropagatedContinuation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PropagatedFactTable {
    records: Box<[PropagatedFactRecord]>,
}

#[derive(Debug)]
struct SelectedPropagationProof {
    conclusion: EndpointConclusionKey,
    proof: EndpointProofArena,
}

fn unreachable_key(coordinate: &StableEndpointCoordinate) -> EndpointConclusionKey {
    EndpointConclusionKey {
        domain: EndpointFactDomain::Reachability,
        subject: EndpointConclusionSubject::ProvenUnreachable,
        occurrence_or_region: coordinate.clone(),
        control_outcome: None,
    }
}

fn no_continuation_key(coordinate: &StableEndpointCoordinate) -> EndpointConclusionKey {
    EndpointConclusionKey {
        domain: EndpointFactDomain::Continuation,
        subject: EndpointConclusionSubject::ProvenNoContinuation,
        occurrence_or_region: coordinate.clone(),
        control_outcome: None,
    }
}

fn set_reachability(
    record: &mut PropagatedFactRecord,
    next: PropagatedReachability,
) -> Result<bool, EndpointPropagationError> {
    if record.reachability == next {
        return Ok(false);
    }
    match (&record.reachability, &next) {
        (PropagatedReachability::Unknown, _) => {
            record.reachability = next;
            Ok(true)
        }
        (PropagatedReachability::MayExecute, PropagatedReachability::ProvenUnreachable(_))
        | (PropagatedReachability::ProvenUnreachable(_), PropagatedReachability::MayExecute) => {
            Err(EndpointPropagationError::ConflictingReachability)
        }
        (
            PropagatedReachability::ProvenUnreachable(left),
            PropagatedReachability::ProvenUnreachable(right),
        ) if left != right => Err(EndpointPropagationError::ConflictingReachability),
        _ => Ok(false),
    }
}

fn set_continuation(
    record: &mut PropagatedFactRecord,
    next: PropagatedContinuation,
) -> Result<bool, EndpointPropagationError> {
    if record.continuation == next {
        return Ok(false);
    }
    match (&record.continuation, &next) {
        (PropagatedContinuation::Unknown, _) => {
            record.continuation = next;
            Ok(true)
        }
        (PropagatedContinuation::MayContinue, PropagatedContinuation::ProvenNoContinuation(_))
        | (PropagatedContinuation::ProvenNoContinuation(_), PropagatedContinuation::MayContinue) => {
            Err(EndpointPropagationError::ConflictingContinuation)
        }
        (
            PropagatedContinuation::ProvenNoContinuation(left),
            PropagatedContinuation::ProvenNoContinuation(right),
        ) if left != right => Err(EndpointPropagationError::ConflictingContinuation),
        _ => Ok(false),
    }
}

fn add_support_edge(edges: &mut Vec<EndpointSupportHyperedge>, edge: EndpointSupportHyperedge) {
    if !edges.iter().any(|existing| existing == &edge) {
        edges.push(edge);
    }
}

fn initialize_facts(
    topology: &PropagationTopology,
    binding: &EndpointSourceBinding,
    witnesses: &EndpointWitnessRegistry,
    meter: &mut PropagationBudgetMeter,
) -> Result<(Vec<PropagatedFactRecord>, Vec<EndpointSupportHyperedge>), EndpointPropagationError> {
    let expressions = binding
        .snapshot
        .resolved_expressions
        .iter()
        .map(|(id, node)| (*id, node))
        .collect::<BTreeMap<_, _>>();
    let mut facts = topology
        .coordinates
        .iter()
        .map(|coordinate| PropagatedFactRecord {
            coordinate: coordinate.stable.clone(),
            reachability: PropagatedReachability::Unknown,
            continuation: PropagatedContinuation::Unknown,
        })
        .collect::<Vec<_>>();
    let witnessed_no_continuation = witnesses
        .canonical_order
        .iter()
        .filter_map(|id| witnesses.get(*id))
        .filter(|witness| {
            witness.conclusion.domain == EndpointFactDomain::Continuation
                && witness.conclusion.subject == EndpointConclusionSubject::ProvenNoContinuation
        })
        .map(|witness| witness.conclusion.occurrence_or_region.clone())
        .collect::<BTreeSet<_>>();
    for relation in topology.definitions.iter() {
        set_reachability(
            &mut facts[relation.entry.index()],
            PropagatedReachability::MayExecute,
        )?;
    }
    for (id, coordinate) in topology.coordinates.iter().enumerate() {
        match &coordinate.local {
            PropagatedLocalAnchor::Expression { expression, .. } => {
                if matches!(
                    expressions.get(expression),
                    Some(super::super::ResolvedOperationalExprNode::Local { .. })
                ) && !witnessed_no_continuation.contains(&coordinate.stable)
                {
                    set_continuation(&mut facts[id], PropagatedContinuation::MayContinue)?;
                }
            }
            PropagatedLocalAnchor::ControlEquation(_) => {
                // Every current V1 control has a retained normal route: None,
                // empty/exhausted Vector, or Iterate's left exit.
                if !witnessed_no_continuation.contains(&coordinate.stable) {
                    set_continuation(&mut facts[id], PropagatedContinuation::MayContinue)?;
                }
            }
            PropagatedLocalAnchor::ControlOutcome { outcome, .. }
                if rules::normal_control_continuation(outcome.tag()) =>
            {
                if !witnessed_no_continuation.contains(&coordinate.stable) {
                    set_continuation(&mut facts[id], PropagatedContinuation::MayContinue)?;
                }
            }
            _ => {}
        }
    }
    let mut support = Vec::new();
    for witness_id in witnesses.canonical_order.iter().copied() {
        let witness = witnesses
            .get(witness_id)
            .ok_or(EndpointPropagationError::MissingWitness)?;
        let coordinate = topology
            .coordinates
            .iter()
            .position(|coordinate| coordinate.stable == witness.conclusion.occurrence_or_region)
            .ok_or(EndpointPropagationError::ForeignWitnessCoordinate)?;
        match (&witness.conclusion.domain, &witness.conclusion.subject) {
            (EndpointFactDomain::Reachability, EndpointConclusionSubject::ProvenUnreachable) => {
                set_reachability(
                    &mut facts[coordinate],
                    PropagatedReachability::ProvenUnreachable(witness.conclusion.clone()),
                )?;
            }
            (EndpointFactDomain::Continuation, EndpointConclusionSubject::ProvenNoContinuation) => {
                set_continuation(
                    &mut facts[coordinate],
                    PropagatedContinuation::ProvenNoContinuation(witness.conclusion.clone()),
                )?;
            }
            (EndpointFactDomain::EndpointOutcome, EndpointConclusionSubject::ProcessFatal(_))
            | (EndpointFactDomain::EndpointOutcome, EndpointConclusionSubject::ProvenDivergence) => {
            }
            _ => return Err(EndpointPropagationError::WitnessDomainMismatch),
        }
        add_support_edge(
            &mut support,
            EndpointSupportHyperedge {
                conclusion: witness.conclusion.clone(),
                derivation: EndpointDerivationRule::BaseWitness(witness_id),
                premises: Box::new([]),
            },
        );
    }
    meter.charge(
        PropagationResource::GeneratedSupportHyperedges,
        support.len(),
    )?;
    Ok((facts, support))
}

fn propagate_facts(
    topology: &PropagationTopology,
    binding: &EndpointSourceBinding,
    witnesses: &EndpointWitnessRegistry,
    meter: &mut PropagationBudgetMeter,
) -> Result<(PropagatedFactTable, Vec<EndpointSupportHyperedge>), EndpointPropagationError> {
    #[cfg(test)]
    let _g2_span = crate::compiler::backend_regression::cap_attrib::span(
        "native-v4:propagate_facts",
        binding as *const _ as usize,
    );
    let (mut facts, mut support) = initialize_facts(topology, binding, witnesses, meter)?;
    #[cfg(test)]
    let mut _g2_round = 0;
    let mut changed = true;
    while changed {
        changed = false;
        #[cfg(test)]
        {
            _g2_round = crate::compiler::backend_regression::cap_attrib::next_round(_g2_round);
        }
        for relation in topology.predecessors.iter() {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::propagation_visit(
                    "predecessor-forward",
                    _g2_round,
                );
            }
            meter.charge(PropagationResource::FixedPointQueueOperations, 1)?;
            let predecessor = &facts[relation.predecessor.index()];
            let next = rules::predecessor(
                matches!(predecessor.reachability, PropagatedReachability::MayExecute),
                matches!(
                    predecessor.continuation,
                    PropagatedContinuation::MayContinue
                ),
                relation.requires_continuation,
            )
            .then_some(PropagatedReachability::MayExecute);
            if let Some(next) = next {
                if !matches!(
                    facts[relation.successor.index()].reachability,
                    PropagatedReachability::ProvenUnreachable(_)
                ) && set_reachability(&mut facts[relation.successor.index()], next)?
                {
                    #[cfg(test)]
                    {
                        crate::compiler::backend_regression::cap_attrib::propagation_change();
                    }
                    meter.charge(PropagationResource::FactRefinements, 1)?;
                    changed = true;
                }
            }
            if let PropagatedReachability::ProvenUnreachable(premise) =
                facts[relation.predecessor.index()].reachability.clone()
            {
                let key = unreachable_key(&topology.coordinates[relation.successor.index()].stable);
                if set_reachability(
                    &mut facts[relation.successor.index()],
                    PropagatedReachability::ProvenUnreachable(key.clone()),
                )? {
                    #[cfg(test)]
                    {
                        crate::compiler::backend_regression::cap_attrib::propagation_change();
                    }
                    meter.charge(PropagationResource::FactRefinements, 1)?;
                    changed = true;
                }
                add_support_edge(
                    &mut support,
                    EndpointSupportHyperedge {
                        conclusion: key,
                        derivation: EndpointDerivationRule::SequenceSuffixUnreachable(
                            topology.coordinates[relation.predecessor.index()]
                                .stable
                                .clone(),
                        ),
                        premises: Box::new([premise]),
                    },
                );
            }
        }
        for sequence in topology.sequences.iter() {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::propagation_visit(
                    "sequence", _g2_round,
                );
            }
            meter.charge(PropagationResource::FixedPointQueueOperations, 1)?;
            if sequence.ordered_children.is_empty() {
                if set_continuation(
                    &mut facts[sequence.sequence.index()],
                    PropagatedContinuation::MayContinue,
                )? {
                    #[cfg(test)]
                    {
                        crate::compiler::backend_regression::cap_attrib::propagation_change();
                    }
                    meter.charge(PropagationResource::FactRefinements, 1)?;
                    changed = true;
                }
                continue;
            }
            for ordinal in 1..sequence.ordered_children.len() {
                let prefix = sequence.ordered_children[ordinal - 1];
                let suffix_slot = sequence.ordered_slots[ordinal];
                if let PropagatedContinuation::ProvenNoContinuation(barrier) =
                    facts[prefix.index()].continuation.clone()
                {
                    let key = unreachable_key(&topology.coordinates[suffix_slot.index()].stable);
                    if set_reachability(
                        &mut facts[suffix_slot.index()],
                        PropagatedReachability::ProvenUnreachable(key.clone()),
                    )? {
                        #[cfg(test)]
                        {
                            crate::compiler::backend_regression::cap_attrib::propagation_change();
                        }
                        meter.charge(PropagationResource::FactRefinements, 1)?;
                        changed = true;
                    }
                    add_support_edge(
                        &mut support,
                        EndpointSupportHyperedge {
                            conclusion: key,
                            derivation: EndpointDerivationRule::SequenceSuffixUnreachable(
                                topology.coordinates[sequence.sequence.index()]
                                    .stable
                                    .clone(),
                            ),
                            premises: Box::new([barrier]),
                        },
                    );
                }
            }
            let last = *sequence
                .ordered_children
                .last()
                .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
            let next = facts[last.index()].continuation.clone();
            if set_continuation(&mut facts[sequence.sequence.index()], next)? {
                #[cfg(test)]
                {
                    crate::compiler::backend_regression::cap_attrib::propagation_change();
                }
                meter.charge(PropagationResource::FactRefinements, 1)?;
                changed = true;
            }
            for (slot, child) in sequence
                .ordered_slots
                .iter()
                .zip(sequence.ordered_children.iter())
            {
                let next = facts[child.index()].continuation.clone();
                if set_continuation(&mut facts[slot.index()], next)? {
                    #[cfg(test)]
                    {
                        crate::compiler::backend_regression::cap_attrib::propagation_change();
                    }
                    meter.charge(PropagationResource::FactRefinements, 1)?;
                    changed = true;
                }
            }
        }
        for choice in topology.choices.iter() {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::propagation_visit(
                    "choice", _g2_round,
                );
            }
            meter.charge(PropagationResource::FixedPointQueueOperations, 1)?;
            for (arm, body) in choice.ordered_arms.iter().zip(choice.ordered_bodies.iter()) {
                let next = facts[body.index()].continuation.clone();
                if set_continuation(&mut facts[arm.index()], next)? {
                    #[cfg(test)]
                    {
                        crate::compiler::backend_regression::cap_attrib::propagation_change();
                    }
                    meter.charge(PropagationResource::FactRefinements, 1)?;
                    changed = true;
                }
            }
            let remaining = choice
                .ordered_bodies
                .iter()
                .copied()
                .filter(|body| {
                    !matches!(
                        facts[body.index()].reachability,
                        PropagatedReachability::ProvenUnreachable(_)
                    )
                })
                .collect::<Vec<_>>();
            let decision =
                rules::choice(remaining.iter().map(
                    |body| match facts[body.index()].continuation {
                        PropagatedContinuation::MayContinue => rules::Continuation::May,
                        PropagatedContinuation::Unknown => rules::Continuation::Unknown,
                        PropagatedContinuation::ProvenNoContinuation(_) => {
                            rules::Continuation::ProvenNo
                        }
                    },
                ));
            if decision == rules::Choice::NoRemaining && !choice.ordered_bodies.is_empty() {
                let premises = choice
                    .ordered_bodies
                    .iter()
                    .filter_map(|body| match &facts[body.index()].reachability {
                        PropagatedReachability::ProvenUnreachable(key) => Some(key.clone()),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                if premises.len() != choice.ordered_bodies.len() {
                    return Err(EndpointPropagationError::IncompleteAggregatePremises);
                }
                let key = unreachable_key(&topology.coordinates[choice.region.index()].stable);
                if set_reachability(
                    &mut facts[choice.region.index()],
                    PropagatedReachability::ProvenUnreachable(key.clone()),
                )? {
                    #[cfg(test)]
                    {
                        crate::compiler::backend_regression::cap_attrib::propagation_change();
                    }
                    meter.charge(PropagationResource::FactRefinements, 1)?;
                    changed = true;
                }
                add_support_edge(
                    &mut support,
                    EndpointSupportHyperedge {
                        conclusion: key,
                        derivation: EndpointDerivationRule::RegionUnreachable(
                            topology.coordinates[choice.region.index()].stable.clone(),
                        ),
                        premises: premises.into_boxed_slice(),
                    },
                );
            } else if decision == rules::Choice::May {
                if set_continuation(
                    &mut facts[choice.region.index()],
                    PropagatedContinuation::MayContinue,
                )? {
                    #[cfg(test)]
                    {
                        crate::compiler::backend_regression::cap_attrib::propagation_change();
                    }
                    meter.charge(PropagationResource::FactRefinements, 1)?;
                    changed = true;
                }
            } else if decision == rules::Choice::RequiresProof {
                let premises = remaining
                    .iter()
                    .map(|body| match &facts[body.index()].continuation {
                        PropagatedContinuation::ProvenNoContinuation(key) => Ok(key.clone()),
                        _ => Err(EndpointPropagationError::IncompleteAggregatePremises),
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let key = no_continuation_key(&topology.coordinates[choice.region.index()].stable);
                if set_continuation(
                    &mut facts[choice.region.index()],
                    PropagatedContinuation::ProvenNoContinuation(key.clone()),
                )? {
                    #[cfg(test)]
                    {
                        crate::compiler::backend_regression::cap_attrib::propagation_change();
                    }
                    meter.charge(PropagationResource::FactRefinements, 1)?;
                    changed = true;
                }
                add_support_edge(
                    &mut support,
                    EndpointSupportHyperedge {
                        conclusion: key,
                        derivation: EndpointDerivationRule::ChoiceNoContinuation(
                            topology.coordinates[choice.region.index()].stable.clone(),
                        ),
                        premises: premises.into_boxed_slice(),
                    },
                );
            }
            let region_continuation = facts[choice.region.index()].continuation.clone();
            if set_continuation(&mut facts[choice.expression.index()], region_continuation)? {
                #[cfg(test)]
                {
                    crate::compiler::backend_regression::cap_attrib::propagation_change();
                }
                meter.charge(PropagationResource::FactRefinements, 1)?;
                changed = true;
            }
        }
        for invocation in topology.invocations.iter() {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::propagation_visit(
                    "invocation",
                    _g2_round,
                );
            }
            meter.charge(PropagationResource::FixedPointQueueOperations, 1)?;
            let target = match invocation.target {
                InvocationTargetRelation::Definition(target)
                | InvocationTargetRelation::RecursiveMember(target) => {
                    facts[target.index()].continuation.clone()
                }
                InvocationTargetRelation::OpenExplicit
                | InvocationTargetRelation::MaximalUnknown => PropagatedContinuation::Unknown,
            };
            let invocation_next = match target {
                PropagatedContinuation::ProvenNoContinuation(premise) => {
                    let key = no_continuation_key(
                        &topology.coordinates[invocation.invocation.index()].stable,
                    );
                    add_support_edge(
                        &mut support,
                        EndpointSupportHyperedge {
                            conclusion: key.clone(),
                            derivation: EndpointDerivationRule::CallPropagation(
                                topology.coordinates[invocation.invocation.index()]
                                    .stable
                                    .clone(),
                            ),
                            premises: Box::new([premise]),
                        },
                    );
                    PropagatedContinuation::ProvenNoContinuation(key)
                }
                other => other,
            };
            if set_continuation(
                &mut facts[invocation.invocation.index()],
                invocation_next.clone(),
            )? {
                #[cfg(test)]
                {
                    crate::compiler::backend_regression::cap_attrib::propagation_change();
                }
                meter.charge(PropagationResource::FactRefinements, 1)?;
                changed = true;
            }
            if set_continuation(&mut facts[invocation.expression.index()], invocation_next)? {
                #[cfg(test)]
                {
                    crate::compiler::backend_regression::cap_attrib::propagation_change();
                }
                meter.charge(PropagationResource::FactRefinements, 1)?;
                changed = true;
            }
        }
        for control in topology.controls.iter() {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::propagation_visit(
                    "control", _g2_round,
                );
            }
            meter.charge(PropagationResource::FixedPointQueueOperations, 1)?;
            if let Some(expression) = control.expression {
                let next = facts[control.equation.index()].continuation.clone();
                if set_continuation(&mut facts[expression.index()], next)? {
                    #[cfg(test)]
                    {
                        crate::compiler::backend_regression::cap_attrib::propagation_change();
                    }
                    meter.charge(PropagationResource::FactRefinements, 1)?;
                    changed = true;
                }
            }
        }
        for definition in topology.definitions.iter() {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::propagation_visit(
                    "definition",
                    _g2_round,
                );
            }
            meter.charge(PropagationResource::FixedPointQueueOperations, 1)?;
            let next = facts[definition.root.index()].continuation.clone();
            if set_continuation(&mut facts[definition.entry.index()], next)? {
                #[cfg(test)]
                {
                    crate::compiler::backend_regression::cap_attrib::propagation_change();
                }
                meter.charge(PropagationResource::FactRefinements, 1)?;
                changed = true;
            }
        }
        for relation in topology.predecessors.iter() {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::propagation_visit(
                    "predecessor-callable-return",
                    _g2_round,
                );
            }
            if topology.coordinates[relation.predecessor.index()].kind
                == PropagatedCoordinateKind::CallableMember
            {
                let next = facts[relation.successor.index()].continuation.clone();
                if set_continuation(&mut facts[relation.predecessor.index()], next)? {
                    #[cfg(test)]
                    {
                        crate::compiler::backend_regression::cap_attrib::propagation_change();
                    }
                    meter.charge(PropagationResource::FactRefinements, 1)?;
                    changed = true;
                }
            }
        }
    }
    meter.charge(
        PropagationResource::GeneratedSupportHyperedges,
        support.len(),
    )?;
    Ok((
        PropagatedFactTable {
            records: facts.into_boxed_slice(),
        },
        support,
    ))
}

fn select_propagation_proofs(
    facts: &PropagatedFactTable,
    witnesses: &EndpointWitnessRegistry,
    graph: &EndpointSupportHypergraph,
    meter: &mut PropagationBudgetMeter,
) -> Result<Box<[SelectedPropagationProof]>, EndpointPropagationError> {
    let mut conclusions = BTreeSet::new();
    for record in facts.records.iter() {
        if let PropagatedReachability::ProvenUnreachable(key) = &record.reachability {
            conclusions.insert(key.clone());
        }
        if let PropagatedContinuation::ProvenNoContinuation(key) = &record.continuation {
            conclusions.insert(key.clone());
        }
    }
    for witness_id in witnesses.canonical_order.iter().copied() {
        let witness = witnesses
            .get(witness_id)
            .ok_or(EndpointPropagationError::MissingWitness)?;
        if witness.conclusion.domain == EndpointFactDomain::EndpointOutcome {
            conclusions.insert(witness.conclusion.clone());
        }
    }
    let mut selected = Vec::with_capacity(conclusions.len());
    for conclusion in conclusions {
        meter.charge(PropagationResource::PropagationProofWork, 1)?;
        let proof = EndpointProofArena::select(
            &conclusion,
            graph,
            witnesses,
            &mut EndpointBudgetMeter::new(EndpointAnalysisBudgets::default()),
        )?;
        selected.push(SelectedPropagationProof { conclusion, proof });
    }
    Ok(selected.into_boxed_slice())
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum PropagatedEndpointOutcome {
    NormalReturn,
    RecoverableFailure(RecoverableFailureIdentity),
    ProcessFatal(EndpointConclusionKey),
    ProvenDivergence(EndpointConclusionKey),
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PropagatedOutcomeRecord {
    coordinate: StableEndpointCoordinate,
    ordered_outcomes: Box<[PropagatedEndpointOutcome]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PropagatedOutcomeProjection {
    records: Box<[PropagatedOutcomeRecord]>,
}

fn collect_ordered_failures_iterative(
    expression: &OrderedFailureExpr,
) -> Vec<RecoverableFailureIdentity> {
    let mut result = Vec::new();
    let mut pending = vec![expression];
    while let Some(current) = pending.pop() {
        match current {
            OrderedFailureExpr::Empty => {}
            OrderedFailureExpr::Case(case) => result.push(*case),
            OrderedFailureExpr::PrioritizedCases(cases) => {
                result.extend(cases.iter().copied());
            }
            OrderedFailureExpr::Seq(children) | OrderedFailureExpr::Choice(children) => {
                pending.extend(children.iter().rev());
            }
            OrderedFailureExpr::Repeat(child)
            | OrderedFailureExpr::RecursiveScc { body: child, .. } => pending.push(child),
            OrderedFailureExpr::UnknownOrdered => {}
        }
    }
    result
}

fn build_outcome_projection(
    topology: &PropagationTopology,
    binding: &EndpointSourceBinding,
    witnesses: &EndpointWitnessRegistry,
    meter: &mut PropagationBudgetMeter,
) -> Result<PropagatedOutcomeProjection, EndpointPropagationError> {
    let summaries_by_definition = binding
        .snapshot
        .definition_summaries
        .iter()
        .map(|(_, summary)| (summary.definition, summary))
        .collect::<BTreeMap<_, _>>();
    let mut records = Vec::with_capacity(topology.coordinates.len());
    for coordinate in topology.coordinates.iter() {
        meter.charge(PropagationResource::EndpointOutcomeConstruction, 1)?;
        let mut outcomes = Vec::new();
        match &coordinate.local {
            PropagatedLocalAnchor::EndpointOutcomeProjection(definition) => {
                let summary = summaries_by_definition
                    .get(definition)
                    .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
                outcomes.push(PropagatedEndpointOutcome::NormalReturn);
                outcomes.extend(
                    collect_ordered_failures_iterative(
                        &summary.operational.failure.ordered_failures,
                    )
                    .into_iter()
                    .map(PropagatedEndpointOutcome::RecoverableFailure),
                );
                if summary.operational.failure.totality == Totality::Unknown {
                    outcomes.push(PropagatedEndpointOutcome::Unknown);
                }
            }
            PropagatedLocalAnchor::ControlOutcome { outcome, .. } => {
                outcomes.push(if rules::normal_control_outcome(outcome.tag()) {
                    PropagatedEndpointOutcome::NormalReturn
                } else {
                    PropagatedEndpointOutcome::Unknown
                });
            }
            _ => {}
        }
        for witness_id in witnesses.canonical_order.iter().copied() {
            let witness = witnesses
                .get(witness_id)
                .ok_or(EndpointPropagationError::MissingWitness)?;
            if witness.conclusion.occurrence_or_region != coordinate.stable {
                continue;
            }
            match &witness.conclusion.subject {
                EndpointConclusionSubject::ProcessFatal(_) => outcomes.push(
                    PropagatedEndpointOutcome::ProcessFatal(witness.conclusion.clone()),
                ),
                EndpointConclusionSubject::ProvenDivergence => outcomes.push(
                    PropagatedEndpointOutcome::ProvenDivergence(witness.conclusion.clone()),
                ),
                EndpointConclusionSubject::ProvenUnreachable
                | EndpointConclusionSubject::ProvenNoContinuation => {}
            }
        }
        records.push(PropagatedOutcomeRecord {
            coordinate: coordinate.stable.clone(),
            ordered_outcomes: outcomes.into_boxed_slice(),
        });
    }
    Ok(PropagatedOutcomeProjection {
        records: records.into_boxed_slice(),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RefinedDefinitionProjection {
    definition: DefId,
    operational: OperationalSummary,
    completeness: super::super::OperationalProjectionCompleteness,
    may_failure: super::super::DefinitionMayFailureIndex,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RefinedOperationalProjections {
    definitions: Box<[RefinedDefinitionProjection]>,
}

fn empty_projection() -> super::super::OperationalProjection {
    super::super::OperationalProjection {
        summary: OperationalSummary::total_and_observation_free(),
        completeness: super::super::OperationalProjectionCompleteness::ExactAcyclic,
    }
}

fn control_projection(
    base: &EndpointRefinementTransaction,
    equation: crate::compiler::effect_preparation::effect_control::ResolvedControlEquationId,
) -> Result<super::super::OperationalProjection, EndpointPropagationError> {
    match &base.source.authority {
        super::super::Ea3dResolvedAuthority::ControlBearing(ready) => {
            let projection = ready
                .control
                .current_projection(equation)
                .map_err(|_| EndpointPropagationError::SourceTopologyMismatch)?;
            Ok(super::super::current_control_projection_to_operational(
                projection,
            ))
        }
        super::super::Ea3dResolvedAuthority::PassThrough(_) => {
            Err(EndpointPropagationError::SourceTopologyMismatch)
        }
    }
}

fn topology_bound_summary(
    base: &EndpointRefinementTransaction,
    bound: crate::compiler::effect_preparation::TopologyBoundOperationalBoundId,
) -> Result<OperationalSummary, EndpointPropagationError> {
    let record = match &base.source.authority {
        super::super::Ea3dResolvedAuthority::PassThrough(ready) => {
            ready.prepared.bounds().record(bound)
        }
        super::super::Ea3dResolvedAuthority::ControlBearing(ready) => {
            ready.control.bounds().record(bound)
        }
    }
    .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
    Ok(record.contract().summary().clone())
}

fn recursive_marker_projection(
    binding: &EndpointSourceBinding,
    scc: crate::compiler::effect_scc::OperationalSccId,
    target_member: u32,
) -> Result<super::super::OperationalProjection, EndpointPropagationError> {
    let record = binding
        .snapshot
        .scc_records
        .iter()
        .find(|(candidate, _)| *candidate == scc)
        .map(|(_, record)| record)
        .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
    let equation_set = binding
        .snapshot
        .equation_sets
        .iter()
        .find(|(_, set)| set.scc == scc)
        .map(|(id, _)| *id)
        .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
    Ok(super::super::OperationalProjection {
        summary: OperationalSummary {
            effects: SemanticEffectExpr::RecursiveScc {
                scc: record.fingerprint,
                body: Box::new(SemanticEffectExpr::Empty),
            },
            failure: FailureAndTotalitySummary {
                totality: Totality::GeneralRecursive,
                ordered_failures: OrderedFailureExpr::RecursiveScc {
                    scc: record.fingerprint,
                    body: Box::new(OrderedFailureExpr::Empty),
                },
            },
            resources: ResourceObservationExpr::RecursiveScc {
                scc: record.fingerprint,
                body: Box::new(ResourceObservationExpr::Empty),
            },
        },
        completeness: super::super::OperationalProjectionCompleteness::RecursiveEquationBacked {
            required_entries: Box::new([super::super::OperationalEquationEntry {
                equation_set,
                entry_member: target_member,
            }]),
            required_control_equations: Box::new([]),
            contains_conservative_unknown: false,
        },
    })
}

fn project_occurrence(
    base: &EndpointRefinementTransaction,
    topology: &PropagationTopology,
    facts: &PropagatedFactTable,
    root_expression: super::super::ResolvedOperationalExprId,
    root_path: Box<[u8]>,
    meter: &mut PropagationBudgetMeter,
) -> Result<super::super::OperationalProjection, EndpointPropagationError> {
    let expressions = base
        .source_binding
        .snapshot
        .resolved_expressions
        .iter()
        .map(|(id, node)| (*id, node))
        .collect::<BTreeMap<_, _>>();
    let coordinate_by_anchor = topology
        .coordinates
        .iter()
        .enumerate()
        .map(|(index, coordinate)| (coordinate.local.clone(), index))
        .collect::<BTreeMap<_, _>>();
    let mut pending = vec![(root_expression, root_path.clone(), false)];
    let mut projected = BTreeMap::<
        (super::super::ResolvedOperationalExprId, Box<[u8]>),
        super::super::OperationalProjection,
    >::new();
    while let Some((expression, path, expanded)) = pending.pop() {
        meter.charge(PropagationResource::EffectProjection, 1)?;
        meter.charge(PropagationResource::FailureProjection, 1)?;
        meter.charge(PropagationResource::ResourceProjection, 1)?;
        meter.charge(PropagationResource::TotalityProjection, 1)?;
        meter.charge(PropagationResource::CompletenessProjection, 1)?;
        let key = (expression, path.clone());
        if projected.contains_key(&key) {
            continue;
        }
        let coordinate = *coordinate_by_anchor
            .get(&PropagatedLocalAnchor::Expression {
                expression,
                access_path: path.clone(),
            })
            .ok_or(EndpointPropagationError::IncompleteCoordinateInventory)?;
        if matches!(
            facts.records[coordinate].reachability,
            PropagatedReachability::ProvenUnreachable(_)
        ) {
            projected.insert(key, empty_projection());
            continue;
        }
        let node = expressions
            .get(&expression)
            .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
        if !expanded {
            pending.push((expression, path.clone(), true));
            match node {
                super::super::ResolvedOperationalExprNode::Seq(children) => {
                    for (ordinal, child) in children.iter().copied().enumerate().rev() {
                        pending.push((
                            child,
                            extend_expression_path(&path, 0x10, ordinal, None)?,
                            false,
                        ));
                    }
                }
                super::super::ResolvedOperationalExprNode::Choice { arms, .. } => {
                    for (ordinal, arm) in arms.iter().enumerate().rev() {
                        let identity = encode_resolved_arm_identity(&arm.identity)?;
                        pending.push((
                            arm.body,
                            extend_expression_path(&path, 0x20, ordinal, Some(&identity))?,
                            false,
                        ));
                    }
                }
                _ => {}
            }
            continue;
        }
        let projection = match node {
            super::super::ResolvedOperationalExprNode::Local { facts, .. } => {
                super::super::OperationalProjection {
                    summary: facts.intrinsic.clone(),
                    completeness: super::super::OperationalProjectionCompleteness::ExactAcyclic,
                }
            }
            super::super::ResolvedOperationalExprNode::Seq(children) => {
                let children = children
                    .iter()
                    .copied()
                    .enumerate()
                    .map(|(ordinal, child)| {
                        projected
                            .get(&(child, extend_expression_path(&path, 0x10, ordinal, None)?))
                            .cloned()
                            .ok_or(EndpointPropagationError::ProjectionNotReady)
                    })
                    .collect::<Result<Vec<_>, EndpointPropagationError>>()?;
                super::super::OperationalProjection {
                    summary: super::super::sequence_summaries(
                        &children
                            .iter()
                            .map(|projection| projection.summary.clone())
                            .collect::<Vec<_>>(),
                    ),
                    completeness: super::super::combine_projection_completeness(&children),
                }
            }
            super::super::ResolvedOperationalExprNode::Choice { arms, .. } => {
                let arms = arms
                    .iter()
                    .enumerate()
                    .map(|(ordinal, arm)| {
                        let identity = encode_resolved_arm_identity(&arm.identity)?;
                        projected
                            .get(&(
                                arm.body,
                                extend_expression_path(&path, 0x20, ordinal, Some(&identity))?,
                            ))
                            .cloned()
                            .ok_or(EndpointPropagationError::ProjectionNotReady)
                    })
                    .collect::<Result<Vec<_>, EndpointPropagationError>>()?;
                super::super::OperationalProjection {
                    summary: super::super::choice_summaries(
                        &arms
                            .iter()
                            .map(|projection| projection.summary.clone())
                            .collect::<Vec<_>>(),
                    ),
                    completeness: super::super::combine_projection_completeness(&arms),
                }
            }
            super::super::ResolvedOperationalExprNode::Invocation { target, .. } => match target {
                super::super::ResolvedInvocationTarget::Definition(summary) => {
                    let summary = base
                        .source_binding
                        .snapshot
                        .definition_summaries
                        .iter()
                        .find(|(id, _)| id == summary)
                        .map(|(_, summary)| summary)
                        .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
                    super::super::OperationalProjection {
                        summary: summary.operational.clone(),
                        completeness: summary.projection_completeness.clone(),
                    }
                }
                super::super::ResolvedInvocationTarget::ProtocolBound(bound) => {
                    let bound = base
                        .source_binding
                        .snapshot
                        .protocol_bounds
                        .iter()
                        .find(|(id, _)| id == bound)
                        .map(|(_, bound)| bound)
                        .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
                    super::super::OperationalProjection {
                        summary: bound.maximum.clone(),
                        completeness: super::super::OperationalProjectionCompleteness::ExactAcyclic,
                    }
                }
                super::super::ResolvedInvocationTarget::TopologyBound(bound) => {
                    super::super::OperationalProjection {
                        summary: topology_bound_summary(base, *bound)?,
                        completeness: super::super::OperationalProjectionCompleteness::ExactAcyclic,
                    }
                }
                super::super::ResolvedInvocationTarget::UnknownOpenProtocol(_) => {
                    super::super::OperationalProjection {
                        summary: super::super::unknown_summary(),
                        completeness:
                            super::super::OperationalProjectionCompleteness::ConservativeUnknown,
                    }
                }
            },
            super::super::ResolvedOperationalExprNode::RecursiveMemberInvocation {
                scc,
                target_member,
                ..
            } => recursive_marker_projection(&base.source_binding, *scc, *target_member)?,
            super::super::ResolvedOperationalExprNode::Control { equation, .. } => {
                control_projection(base, *equation)?
            }
        };
        projected.insert(key, projection);
    }
    projected
        .remove(&(root_expression, root_path))
        .ok_or(EndpointPropagationError::ProjectionNotReady)
}

fn build_refined_projections(
    base: &EndpointRefinementTransaction,
    topology: &PropagationTopology,
    facts: &PropagatedFactTable,
    meter: &mut PropagationBudgetMeter,
) -> Result<RefinedOperationalProjections, EndpointPropagationError> {
    let closure = failure_closure::reconstruct(base, topology, facts, false, &mut |amount| {
        meter.charge(PropagationResource::MayFailureProjection, amount)
    })
    .map_err(|error| match error {
        failure_closure::Error::Source(error) | failure_closure::Error::Work(error) => error,
        failure_closure::Error::ArithmeticOverflow => {
            EndpointPropagationError::BudgetArithmeticOverflow(
                PropagationResource::MayFailureProjection,
            )
        }
    })?;
    let definitions = stable_definition_identities(&base.source_binding.snapshot)?;
    let equation_sets = base
        .source_binding
        .snapshot
        .equation_sets
        .iter()
        .map(|(id, set)| (*id, set))
        .collect::<BTreeMap<_, _>>();
    let mut result = Vec::new();
    for (_, summary) in base.source_binding.snapshot.definition_summaries.iter() {
        let projection = match summary.body {
            super::super::DefinitionOperationalBody::Acyclic { root } => project_occurrence(
                base,
                topology,
                facts,
                root,
                definition_root_path(
                    definitions
                        .get(&summary.definition)
                        .ok_or(EndpointPropagationError::SourceTopologyMismatch)?,
                )?,
                meter,
            )?,
            super::super::DefinitionOperationalBody::RecursiveEntry {
                equation_set,
                entry_member,
                ..
            } => {
                meter.charge(PropagationResource::CallableEquationReferences, 1)?;
                let set = equation_sets
                    .get(&equation_set)
                    .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
                let member = set
                    .members
                    .get(entry_member as usize)
                    .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
                // Visit the finite member equation exactly once. Recursive
                // invocations remain marker projections in project_occurrence,
                // so occurrence filtering is compositional without unfolding
                // the SCC or expanding a recursive body.
                project_occurrence(
                    base,
                    topology,
                    facts,
                    member.root,
                    definition_root_path(
                        definitions
                            .get(&summary.definition)
                            .ok_or(EndpointPropagationError::SourceTopologyMismatch)?,
                    )?,
                    meter,
                )?
            }
        };
        let may_failure = closure
            .index(
                &PropagatedLocalAnchor::Definition(summary.definition),
                &mut |amount| meter.charge(PropagationResource::MayFailureProjection, amount),
            )
            .map_err(|error| match error {
                failure_closure::Error::Source(error) | failure_closure::Error::Work(error) => {
                    error
                }
                failure_closure::Error::ArithmeticOverflow => {
                    EndpointPropagationError::BudgetArithmeticOverflow(
                        PropagationResource::MayFailureProjection,
                    )
                }
            })?;
        result.push(RefinedDefinitionProjection {
            definition: summary.definition,
            operational: projection.summary,
            completeness: projection.completeness,
            may_failure,
        });
    }
    result
        .sort_by(|left, right| definitions[&left.definition].cmp(&definitions[&right.definition]));
    Ok(RefinedOperationalProjections {
        definitions: result.into_boxed_slice(),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PropagationFailureStage {
    CoordinateInventory,
    PredecessorConstruction,
    SequenceConstruction,
    ChoiceConstruction,
    InvocationConstruction,
    ControlConstruction,
    FixedPointInitialization,
    FirstFactRefinement,
    SupportGeneration,
    ProofExtraction,
    OutcomeProjection,
    SummaryProjection,
    MayFailureProjection,
    ProductionIdentityComparison,
    IndependentReconstruction,
    PrivateFinalValidation,
}

fn fail_after(
    injected: Option<PropagationFailureStage>,
    stage: PropagationFailureStage,
) -> Result<(), EndpointPropagationError> {
    if injected == Some(stage) {
        Err(EndpointPropagationError::InjectedFailure(stage))
    } else {
        Ok(())
    }
}

#[derive(Debug)]
struct EndpointPropagationTransaction {
    base: EndpointRefinementTransaction,
    profile: EndpointSemanticsProfileIdentity,
    witnesses: EndpointWitnessRegistry,
    topology: PropagationTopology,
    facts: PropagatedFactTable,
    support: EndpointSupportHypergraph,
    proofs: Box<[SelectedPropagationProof]>,
    outcomes: PropagatedOutcomeProjection,
    refined: RefinedOperationalProjections,
    pruned_observations: usize,
    meter: PropagationBudgetMeter,
}

impl EndpointPropagationTransaction {
    fn production(
        source: super::super::Ea3dReadyOperationalProgram,
        endpoint_budgets: EndpointAnalysisBudgets,
        propagation_budgets: PropagationBudgets,
    ) -> Result<Self, EndpointPropagationError> {
        Self::production_internal(source, endpoint_budgets, propagation_budgets, None)
    }

    #[cfg(test)]
    fn production_with_injected_failure(
        source: super::super::Ea3dReadyOperationalProgram,
        endpoint_budgets: EndpointAnalysisBudgets,
        propagation_budgets: PropagationBudgets,
        injected: PropagationFailureStage,
    ) -> Result<Self, EndpointPropagationError> {
        Self::production_internal(
            source,
            endpoint_budgets,
            propagation_budgets,
            Some(injected),
        )
    }

    fn production_internal(
        source: super::super::Ea3dReadyOperationalProgram,
        endpoint_budgets: EndpointAnalysisBudgets,
        propagation_budgets: PropagationBudgets,
        injected: Option<PropagationFailureStage>,
    ) -> Result<Self, EndpointPropagationError> {
        let base = EndpointRefinementTransaction::production(source, endpoint_budgets)?;
        let profile = base.profile.clone();
        let witnesses = EndpointWitnessRegistry::production(
            profile.clone(),
            base.source_binding.identity.clone(),
        )?;
        Self::finish(
            base,
            profile,
            witnesses,
            propagation_budgets,
            injected,
            true,
        )
    }

    #[cfg(test)]
    fn fixture<F>(
        source: super::super::Ea3dReadyOperationalProgram,
        propagation_budgets: PropagationBudgets,
        conclusions: F,
    ) -> Result<Self, EndpointPropagationError>
    where
        F: FnOnce(&PropagationTopology) -> Vec<EndpointConclusionKey>,
    {
        let base =
            EndpointRefinementTransaction::production(source, EndpointAnalysisBudgets::default())?;
        let mut topology_meter = PropagationBudgetMeter::new(propagation_budgets);
        let topology = build_topology(&base.source_binding, &mut topology_meter)?;
        let conclusions = conclusions(&topology);
        let mut endpoint_meter = EndpointBudgetMeter::new(EndpointAnalysisBudgets::default());
        let producer = FixtureEndpointProducerIdentity::from_payload(b"ea3e-b.live-fixture")?;
        let profile = EndpointSemanticsProfileIdentity::fixture_v1(
            UncheckedFixtureEndpointCapability::for_test(),
            vec![producer],
            &mut endpoint_meter,
        )?;
        let witnesses = conclusions
            .into_iter()
            .enumerate()
            .map(|(ordinal, conclusion)| {
                Ok(EndpointWitness {
                    conclusion,
                    evidence_origin: EndpointEvidenceOriginIdentity::from_payload(
                        format!("ea3e-b.fixture-origin.{ordinal}").as_bytes(),
                    )?,
                    evidence_bytes: format!("ea3e-b.fixture-evidence.{ordinal}")
                        .into_bytes()
                        .into_boxed_slice(),
                    source: base.source_binding.identity.clone(),
                    profile_fingerprint: profile.fingerprint,
                    profile_bytes: profile.canonical_bytes.clone(),
                })
            })
            .collect::<Result<Vec<_>, EndpointAnalysisError>>()?;
        let registry = EndpointWitnessRegistry::fixture(
            profile.clone(),
            base.source_binding.identity.clone(),
            witnesses,
            &mut endpoint_meter,
        )?;
        Self::finish_with_topology(
            base,
            profile,
            registry,
            topology,
            topology_meter,
            None,
            false,
        )
    }

    fn finish(
        base: EndpointRefinementTransaction,
        profile: EndpointSemanticsProfileIdentity,
        witnesses: EndpointWitnessRegistry,
        propagation_budgets: PropagationBudgets,
        injected: Option<PropagationFailureStage>,
        production: bool,
    ) -> Result<Self, EndpointPropagationError> {
        let mut meter = PropagationBudgetMeter::new(propagation_budgets);
        let topology = build_topology(&base.source_binding, &mut meter)?;
        fail_after(injected, PropagationFailureStage::CoordinateInventory)?;
        fail_after(injected, PropagationFailureStage::PredecessorConstruction)?;
        fail_after(injected, PropagationFailureStage::SequenceConstruction)?;
        fail_after(injected, PropagationFailureStage::ChoiceConstruction)?;
        fail_after(injected, PropagationFailureStage::InvocationConstruction)?;
        fail_after(injected, PropagationFailureStage::ControlConstruction)?;
        Self::finish_with_topology(
            base, profile, witnesses, topology, meter, injected, production,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn finish_with_topology(
        base: EndpointRefinementTransaction,
        profile: EndpointSemanticsProfileIdentity,
        witnesses: EndpointWitnessRegistry,
        topology: PropagationTopology,
        mut meter: PropagationBudgetMeter,
        injected: Option<PropagationFailureStage>,
        production: bool,
    ) -> Result<Self, EndpointPropagationError> {
        fail_after(injected, PropagationFailureStage::FixedPointInitialization)?;
        let (facts, support_edges) =
            propagate_facts(&topology, &base.source_binding, &witnesses, &mut meter)?;
        fail_after(injected, PropagationFailureStage::FirstFactRefinement)?;
        let support = EndpointSupportHypergraph::seal(
            &profile,
            &base.source_binding.identity,
            &witnesses,
            support_edges,
            &mut EndpointBudgetMeter::new(EndpointAnalysisBudgets::default()),
        )?;
        fail_after(injected, PropagationFailureStage::SupportGeneration)?;
        let proofs = select_propagation_proofs(&facts, &witnesses, &support, &mut meter)?;
        fail_after(injected, PropagationFailureStage::ProofExtraction)?;
        let outcomes =
            build_outcome_projection(&topology, &base.source_binding, &witnesses, &mut meter)?;
        fail_after(injected, PropagationFailureStage::OutcomeProjection)?;
        let refined = build_refined_projections(&base, &topology, &facts, &mut meter)?;
        fail_after(injected, PropagationFailureStage::SummaryProjection)?;
        fail_after(injected, PropagationFailureStage::MayFailureProjection)?;
        let pruned_observations = facts
            .records
            .iter()
            .filter(|record| {
                matches!(
                    record.reachability,
                    PropagatedReachability::ProvenUnreachable(_)
                )
            })
            .count();
        if production {
            validate_production_identity(&base, &witnesses, &support, &proofs, &facts, &refined)?;
        }
        fail_after(
            injected,
            PropagationFailureStage::ProductionIdentityComparison,
        )?;
        let transaction = Self {
            base,
            profile,
            witnesses,
            topology,
            facts,
            support,
            proofs,
            outcomes,
            refined,
            pruned_observations,
            meter,
        };
        transaction.validate_independent(production)?;
        fail_after(injected, PropagationFailureStage::IndependentReconstruction)?;
        transaction.validate_private(production)?;
        fail_after(injected, PropagationFailureStage::PrivateFinalValidation)?;
        Ok(transaction)
    }

    fn validate_independent(&self, production: bool) -> Result<(), EndpointPropagationError> {
        let mut meter = PropagationBudgetMeter::new(self.meter.budgets);
        // No memo here: earlier builds filled it, and this rebuild checks them.
        let topology = build_topology_from(&self.base.source_binding, None, &mut meter)?;
        meter.charge(
            PropagationResource::ReconstructionWork,
            topology.coordinates.len(),
        )?;
        if topology != self.topology {
            return Err(EndpointPropagationError::TopologyReconstructionMismatch);
        }
        let (facts, support_edges) = propagate_facts(
            &topology,
            &self.base.source_binding,
            &self.witnesses,
            &mut meter,
        )?;
        validate_reconstructed_facts(&self.facts, &facts)?;
        let support = EndpointSupportHypergraph::seal(
            &self.profile,
            &self.base.source_binding.identity,
            &self.witnesses,
            support_edges,
            &mut EndpointBudgetMeter::new(EndpointAnalysisBudgets::default()),
        )?;
        if support.canonical_bytes != self.support.canonical_bytes
            || support.fingerprint != self.support.fingerprint
        {
            return Err(EndpointPropagationError::SupportReconstructionMismatch);
        }
        let proofs = select_propagation_proofs(&facts, &self.witnesses, &support, &mut meter)?;
        if proof_authority_bytes(&proofs)? != proof_authority_bytes(&self.proofs)? {
            return Err(EndpointPropagationError::ProofReconstructionMismatch);
        }
        let outcomes = build_outcome_projection(
            &topology,
            &self.base.source_binding,
            &self.witnesses,
            &mut meter,
        )?;
        if outcomes != self.outcomes {
            return Err(EndpointPropagationError::OutcomeReconstructionMismatch);
        }
        let refined = build_refined_projections(&self.base, &topology, &facts, &mut meter)?;
        if refined != self.refined {
            return Err(EndpointPropagationError::ProjectionReconstructionMismatch);
        }
        if production {
            validate_production_identity(
                &self.base,
                &self.witnesses,
                &self.support,
                &self.proofs,
                &self.facts,
                &self.refined,
            )?;
        }
        Ok(())
    }

    fn validate_private(&self, production: bool) -> Result<(), EndpointPropagationError> {
        self.base.validate_private()?;
        self.witnesses.validate()?;
        self.support.validate(
            &self.profile,
            &self.base.source_binding.identity,
            &self.witnesses,
        )?;
        if self.facts.records.len() != self.topology.coordinates.len()
            || self.outcomes.records.len() != self.topology.coordinates.len()
            || self
                .facts
                .records
                .iter()
                .zip(self.topology.coordinates.iter())
                .any(|(fact, coordinate)| fact.coordinate != coordinate.stable)
        {
            return Err(EndpointPropagationError::FactReconstructionMismatch);
        }
        if production {
            validate_production_identity(
                &self.base,
                &self.witnesses,
                &self.support,
                &self.proofs,
                &self.facts,
                &self.refined,
            )?;
            if self.pruned_observations != 0 {
                return Err(EndpointPropagationError::ProductionSemanticDrift);
            }
        }
        Ok(())
    }
}

fn proof_authority_bytes(
    proofs: &[SelectedPropagationProof],
) -> Result<Box<[u8]>, EndpointPropagationError> {
    let mut records = Vec::with_capacity(proofs.len());
    for selected in proofs {
        let mut bytes = Vec::new();
        put_bytes(&mut bytes, &selected.conclusion.canonical_bytes()?)?;
        bytes.extend_from_slice(
            &u64::try_from(selected.proof.rank.derivation_height)
                .map_err(|_| EndpointPropagationError::CoordinateCountOverflow)?
                .to_le_bytes(),
        );
        bytes.extend_from_slice(
            &u64::try_from(selected.proof.rank.canonical_proof_node_count)
                .map_err(|_| EndpointPropagationError::CoordinateCountOverflow)?
                .to_le_bytes(),
        );
        put_bytes(
            &mut bytes,
            &selected.proof.rank.complete_canonical_proof_bytes,
        )?;
        records.push(bytes);
    }
    records.sort();
    let mut output = Vec::new();
    put_len(&mut output, records.len())?;
    for record in records {
        put_bytes(&mut output, &record)?;
    }
    Ok(output.into_boxed_slice())
}

fn validate_production_identity(
    base: &EndpointRefinementTransaction,
    witnesses: &EndpointWitnessRegistry,
    support: &EndpointSupportHypergraph,
    proofs: &[SelectedPropagationProof],
    facts: &PropagatedFactTable,
    refined: &RefinedOperationalProjections,
) -> Result<(), EndpointPropagationError> {
    if witnesses.len() != 0 || !support.edges.is_empty() || !proofs.is_empty() {
        return Err(EndpointPropagationError::ProductionPositiveAuthority);
    }
    if facts.records.iter().any(|record| {
        matches!(
            record.reachability,
            PropagatedReachability::ProvenUnreachable(_)
        ) || matches!(
            record.continuation,
            PropagatedContinuation::ProvenNoContinuation(_)
        )
    }) {
        return Err(EndpointPropagationError::ProductionPositiveAuthority);
    }
    let source_summaries = base
        .source_binding
        .snapshot
        .definition_summaries
        .iter()
        .map(|(_, summary)| (summary.definition, summary))
        .collect::<BTreeMap<_, _>>();
    let source_failures = base
        .source_binding
        .snapshot
        .may_failure_by_definition
        .iter()
        .filter_map(|(definition, index)| index.as_ref().map(|index| (*definition, index)))
        .collect::<BTreeMap<_, _>>();
    if refined.definitions.len() != source_summaries.len() {
        return Err(EndpointPropagationError::ProductionSemanticDrift);
    }
    for definition in refined.definitions.iter() {
        let source = source_summaries
            .get(&definition.definition)
            .ok_or(EndpointPropagationError::ProductionSemanticDrift)?;
        let failure = source_failures
            .get(&definition.definition)
            .ok_or(EndpointPropagationError::ProductionSemanticDrift)?;
        if definition.operational != source.operational
            || definition.completeness != source.projection_completeness
            || &definition.may_failure != *failure
        {
            return Err(EndpointPropagationError::ProductionSemanticDrift);
        }
    }
    if base
        .source_binding
        .snapshot
        .pending_bound_obligations
        .as_ref()
        != base
            .source
            .resolved()
            .pending_operational_bound_obligations()
    {
        return Err(EndpointPropagationError::ProductionSemanticDrift);
    }
    Ok(())
}

fn validate_reconstructed_facts(
    stored: &PropagatedFactTable,
    reconstructed: &PropagatedFactTable,
) -> Result<(), EndpointPropagationError> {
    if stored != reconstructed {
        return Err(EndpointPropagationError::FactReconstructionMismatch);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum PropagationResource {
    CoordinateInventory,
    EndpointCoordinates,
    PredecessorEdges,
    SequenceRelations,
    RegionArmRelations,
    InvocationRelations,
    CallableEquationReferences,
    ControlRelations,
    FixedPointQueueOperations,
    FactRefinements,
    GeneratedSupportHyperedges,
    PropagationProofWork,
    EndpointOutcomeConstruction,
    EffectProjection,
    FailureProjection,
    ResourceProjection,
    TotalityProjection,
    CompletenessProjection,
    MayFailureProjection,
    ReconstructionWork,
    AggregateWork,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PropagationBudgets {
    coordinate_inventory: usize,
    endpoint_coordinates: usize,
    predecessor_edges: usize,
    sequence_relations: usize,
    region_arm_relations: usize,
    invocation_relations: usize,
    callable_equation_references: usize,
    control_relations: usize,
    fixed_point_queue_operations: usize,
    fact_refinements: usize,
    generated_support_hyperedges: usize,
    propagation_proof_work: usize,
    endpoint_outcome_construction: usize,
    effect_projection: usize,
    failure_projection: usize,
    resource_projection: usize,
    totality_projection: usize,
    completeness_projection: usize,
    may_failure_projection: usize,
    reconstruction_work: usize,
    aggregate_work: usize,
}

impl Default for PropagationBudgets {
    fn default() -> Self {
        Self {
            coordinate_inventory: 262_144,
            endpoint_coordinates: 262_144,
            predecessor_edges: 1_048_576,
            sequence_relations: 262_144,
            region_arm_relations: 262_144,
            invocation_relations: 262_144,
            callable_equation_references: 262_144,
            control_relations: 262_144,
            fixed_point_queue_operations: 4_194_304,
            fact_refinements: 2_097_152,
            generated_support_hyperedges: 1_048_576,
            propagation_proof_work: 4_194_304,
            endpoint_outcome_construction: 1_048_576,
            effect_projection: 2_097_152,
            failure_projection: 2_097_152,
            resource_projection: 2_097_152,
            totality_projection: 2_097_152,
            completeness_projection: 2_097_152,
            may_failure_projection: 2_097_152,
            reconstruction_work: 4_194_304,
            aggregate_work: 64 * 1024 * 1024,
        }
    }
}

impl PropagationBudgets {
    pub(super) fn limit(self, resource: PropagationResource) -> usize {
        match resource {
            PropagationResource::CoordinateInventory => self.coordinate_inventory,
            PropagationResource::EndpointCoordinates => self.endpoint_coordinates,
            PropagationResource::PredecessorEdges => self.predecessor_edges,
            PropagationResource::SequenceRelations => self.sequence_relations,
            PropagationResource::RegionArmRelations => self.region_arm_relations,
            PropagationResource::InvocationRelations => self.invocation_relations,
            PropagationResource::CallableEquationReferences => self.callable_equation_references,
            PropagationResource::ControlRelations => self.control_relations,
            PropagationResource::FixedPointQueueOperations => self.fixed_point_queue_operations,
            PropagationResource::FactRefinements => self.fact_refinements,
            PropagationResource::GeneratedSupportHyperedges => self.generated_support_hyperedges,
            PropagationResource::PropagationProofWork => self.propagation_proof_work,
            PropagationResource::EndpointOutcomeConstruction => self.endpoint_outcome_construction,
            PropagationResource::EffectProjection => self.effect_projection,
            PropagationResource::FailureProjection => self.failure_projection,
            PropagationResource::ResourceProjection => self.resource_projection,
            PropagationResource::TotalityProjection => self.totality_projection,
            PropagationResource::CompletenessProjection => self.completeness_projection,
            PropagationResource::MayFailureProjection => self.may_failure_projection,
            PropagationResource::ReconstructionWork => self.reconstruction_work,
            PropagationResource::AggregateWork => self.aggregate_work,
        }
    }

    #[cfg(test)]
    fn with_resource_limit(mut self, resource: PropagationResource, limit: usize) -> Self {
        match resource {
            PropagationResource::CoordinateInventory => self.coordinate_inventory = limit,
            PropagationResource::EndpointCoordinates => self.endpoint_coordinates = limit,
            PropagationResource::PredecessorEdges => self.predecessor_edges = limit,
            PropagationResource::SequenceRelations => self.sequence_relations = limit,
            PropagationResource::RegionArmRelations => self.region_arm_relations = limit,
            PropagationResource::InvocationRelations => self.invocation_relations = limit,
            PropagationResource::CallableEquationReferences => {
                self.callable_equation_references = limit
            }
            PropagationResource::ControlRelations => self.control_relations = limit,
            PropagationResource::FixedPointQueueOperations => {
                self.fixed_point_queue_operations = limit
            }
            PropagationResource::FactRefinements => self.fact_refinements = limit,
            PropagationResource::GeneratedSupportHyperedges => {
                self.generated_support_hyperedges = limit
            }
            PropagationResource::PropagationProofWork => self.propagation_proof_work = limit,
            PropagationResource::EndpointOutcomeConstruction => {
                self.endpoint_outcome_construction = limit
            }
            PropagationResource::EffectProjection => self.effect_projection = limit,
            PropagationResource::FailureProjection => self.failure_projection = limit,
            PropagationResource::ResourceProjection => self.resource_projection = limit,
            PropagationResource::TotalityProjection => self.totality_projection = limit,
            PropagationResource::CompletenessProjection => self.completeness_projection = limit,
            PropagationResource::MayFailureProjection => self.may_failure_projection = limit,
            PropagationResource::ReconstructionWork => self.reconstruction_work = limit,
            PropagationResource::AggregateWork => self.aggregate_work = limit,
        }
        self
    }
}

#[derive(Clone, Debug)]
struct PropagationBudgetMeter {
    budgets: PropagationBudgets,
    usage: BTreeMap<PropagationResource, usize>,
}

impl PropagationBudgetMeter {
    fn new(budgets: PropagationBudgets) -> Self {
        Self {
            budgets,
            usage: BTreeMap::new(),
        }
    }

    fn charge(
        &mut self,
        resource: PropagationResource,
        amount: usize,
    ) -> Result<(), EndpointPropagationError> {
        let current = self.usage.get(&resource).copied().unwrap_or(0);
        let attempted = current
            .checked_add(amount)
            .ok_or(EndpointPropagationError::BudgetArithmeticOverflow(resource))?;
        let budget = self.budgets.limit(resource);
        if attempted > budget {
            return Err(EndpointPropagationError::BudgetExceeded {
                resource,
                budget,
                attempted,
            });
        }
        if resource != PropagationResource::AggregateWork {
            let aggregate = self
                .usage
                .get(&PropagationResource::AggregateWork)
                .copied()
                .unwrap_or(0)
                .checked_add(amount)
                .ok_or(EndpointPropagationError::BudgetArithmeticOverflow(
                    PropagationResource::AggregateWork,
                ))?;
            if aggregate > self.budgets.aggregate_work {
                return Err(EndpointPropagationError::BudgetExceeded {
                    resource: PropagationResource::AggregateWork,
                    budget: self.budgets.aggregate_work,
                    attempted: aggregate,
                });
            }
            self.usage
                .insert(PropagationResource::AggregateWork, aggregate);
        }
        self.usage.insert(resource, attempted);
        Ok(())
    }

    #[cfg(test)]
    fn usage(&self, resource: PropagationResource) -> usize {
        self.usage.get(&resource).copied().unwrap_or(0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
enum EndpointPropagationError {
    #[error(transparent)]
    Endpoint(#[from] EndpointAnalysisError),
    #[error("EA-3E-B endpoint-coordinate count exceeds u32")]
    CoordinateCountOverflow,
    #[error("EA-3E-B source-wide coordinate inventory is incomplete")]
    IncompleteCoordinateInventory,
    #[error("EA-3E-B source topology disagrees with retained EA-3D authority")]
    SourceTopologyMismatch,
    #[error("EA-3E-B contains a duplicate stable endpoint coordinate")]
    DuplicateCoordinate,
    #[error("EA-3E-B contains a duplicate topology relation")]
    DuplicateRelation,
    #[error("EA-3E-B reachability facts conflict")]
    ConflictingReachability,
    #[error("EA-3E-B continuation facts conflict")]
    ConflictingContinuation,
    #[error("EA-3E-B witness references a coordinate outside the live EA-3D topology")]
    ForeignWitnessCoordinate,
    #[error("EA-3E-B fixture witness has the wrong fact domain")]
    WitnessDomainMismatch,
    #[error("EA-3E-B fixture witness registry is incomplete")]
    MissingWitness,
    #[error("EA-3E-B aggregate support omits a required ordered premise")]
    IncompleteAggregatePremises,
    #[error("EA-3E-B operational projection dependency is not ready")]
    ProjectionNotReady,
    #[error("EA-3E-B topology failed independent reconstruction")]
    TopologyReconstructionMismatch,
    #[error("EA-3E-B fact table failed independent reconstruction")]
    FactReconstructionMismatch,
    #[error("EA-3E-B support authority failed independent reconstruction")]
    SupportReconstructionMismatch,
    #[error("EA-3E-B proof authority failed independent reconstruction")]
    ProofReconstructionMismatch,
    #[error("EA-3E-B endpoint outcomes failed independent reconstruction")]
    OutcomeReconstructionMismatch,
    #[error("EA-3E-B refined projections failed independent reconstruction")]
    ProjectionReconstructionMismatch,
    #[error("EA-3E-B production analysis attempted to publish positive authority")]
    ProductionPositiveAuthority,
    #[error("EA-3E-B production projections differ from retained EA-3D authority")]
    ProductionSemanticDrift,
    #[error("EA-3E-B failure injected after {0:?}")]
    InjectedFailure(PropagationFailureStage),
    #[error("EA-3E-B {resource:?} exceeded budget {budget} at charge {attempted}")]
    BudgetExceeded {
        resource: PropagationResource,
        budget: usize,
        attempted: usize,
    },
    #[error("EA-3E-B {0:?} budget arithmetic overflow")]
    BudgetArithmeticOverflow(PropagationResource),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::callable_materialization::publish_pretyped_fixture_for_effect_audit;
    use crate::compiler::effect_preparation::effect_control::ResolvedControlKind;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
    };
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
    use crate::pcg::mono_cat_node::MonoCatNode;
    use crate::pcg::primitive::PrimitiveId;

    fn production_ready() -> super::super::super::Ea3dReadyOperationalProgram {
        super::super::super::recursive_tests::resolve_ea3d_fixture(
            super::super::super::recursive_tests::materialized_ea3d_identity_program(),
        )
        .unwrap()
    }

    fn production_transaction() -> EndpointPropagationTransaction {
        EndpointPropagationTransaction::production(
            production_ready(),
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap()
    }

    #[test]
    fn ei76_root_writers_preserve_v1_bytes_and_iterate_occurrences() {
        // Frozen wire-format oracle: use literal framing, not the root writers.
        fn frame(bytes: &mut Vec<u8>, value: &[u8]) {
            bytes.extend_from_slice(&(value.len() as u64).to_le_bytes());
            bytes.extend_from_slice(value);
        }
        fn prefix() -> Vec<u8> {
            let mut bytes = Vec::new();
            frame(&mut bytes, b"loom.effect-audit.ea3e.expression-access");
            bytes.extend_from_slice(&1_u16.to_le_bytes());
            bytes
        }
        for length in [257, 258, 259, 513, 514, 515] {
            let identity = vec![0x41; length];
            let mut expected = prefix();
            frame(&mut expected, &identity);
            let root = RootedExpressionPath::definition(&identity).unwrap();
            assert_eq!(root.bytes.as_ref(), expected);
            assert_eq!(root.root_kind, ExpressionRootKind::Definition);
            expected.push(0x10);
            expected.extend_from_slice(&2_u64.to_le_bytes());
            expected.push(0);
            let child = root.child(0x10, 2, None).unwrap();
            assert_eq!(child.bytes.as_ref(), expected);
            assert_eq!(child.root_kind, ExpressionRootKind::Definition);
        }
        let (source, _) =
            super::super::super::recursive_tests::materialized_ea3d_open_invocation_program();
        let ready = super::super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap();
        let transaction = EndpointPropagationTransaction::production(
            ready,
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        let snapshot = &transaction.base.source_binding.snapshot;
        let definitions = stable_definition_identities(snapshot).unwrap();
        let mut detached_count = 0;
        for (_, node) in snapshot.resolved_expressions.iter() {
            let invocation = match node {
                super::super::super::ResolvedOperationalExprNode::Invocation {
                    invocation, ..
                }
                | super::super::super::ResolvedOperationalExprNode::RecursiveMemberInvocation {
                    invocation,
                    ..
                } => invocation,
                _ => continue,
            };
            let caller = &definitions[&invocation.caller_definition];
            let mut expected = prefix();
            expected.push(2);
            frame(&mut expected, caller);
            expected
                .extend_from_slice(&(invocation.call_occurrence_path.len() as u64).to_le_bytes());
            for component in invocation.call_occurrence_path.iter() {
                expected.extend_from_slice(&component.to_le_bytes());
            }
            match invocation.dispatch_arm {
                None => expected.push(0),
                Some(arm) => {
                    expected.push(1);
                    expected.extend_from_slice(&arm.to_le_bytes());
                }
            }
            let root = RootedExpressionPath::detached_invocation(caller, invocation).unwrap();
            assert_eq!(root.bytes.as_ref(), expected);
            assert_eq!(root.root_kind, ExpressionRootKind::DetachedInvocation);
            detached_count += 1;
        }
        assert!(detached_count > 0);
        let transaction = EndpointPropagationTransaction::production(
            shared_iterate_choice_ready(),
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        let snapshot = &transaction.base.source_binding.snapshot;
        let definitions = stable_definition_identities(snapshot).unwrap();
        let occurrences = expression_occurrences(
            snapshot,
            &definitions,
            &mut PropagationBudgetMeter::new(PropagationBudgets::default()),
        )
        .unwrap();
        let paths = stable_expression_access_paths(snapshot, &definitions).unwrap();
        let mut iterate_roots = BTreeSet::new();
        for manifest in snapshot.control_dependencies.iter() {
            let CurrentControlManifest::Iterate(iterate) = manifest else {
                continue;
            };
            let mut expected = prefix();
            expected.push(3);
            frame(
                &mut expected,
                &definitions[&iterate.occurrence.owner_definition],
            );
            expected.extend_from_slice(
                &(iterate.occurrence.structural_path.len() as u64).to_le_bytes(),
            );
            for component in iterate.occurrence.structural_path.iter() {
                expected.extend_from_slice(&component.to_le_bytes());
            }
            expected.extend_from_slice(&(iterate.relative_step_path.len() as u64).to_le_bytes());
            for component in iterate.relative_step_path.iter() {
                expected.extend_from_slice(&component.to_le_bytes());
            }
            assert!(iterate_roots.insert(expected.clone()));
            let selected = occurrences
                .iter()
                .filter(|record| {
                    record.expression == iterate.step_expression
                        && record.access_path.as_ref() == expected
                })
                .collect::<Vec<_>>();
            assert_eq!(selected.len(), 1);
            assert_eq!(selected[0].root_kind, ExpressionRootKind::IterateStep);
        }
        assert_eq!(iterate_roots.len(), 2);
        let mut observed = BTreeMap::<_, BTreeSet<_>>::new();
        for record in occurrences.iter() {
            observed
                .entry(record.expression)
                .or_default()
                .insert(record.access_path.clone());
        }
        assert_eq!(observed.len(), paths.len());
        for (expression, expected) in paths {
            assert_eq!(
                observed[&expression],
                expected.into_vec().into_iter().collect()
            );
        }
        println!(
            "EI76_WIRE definition_lengths=6 detached_roots={detached_count} distinct_iterate_roots=2 invocation_relation_bytes={}",
            std::mem::size_of::<InvocationRelation>()
        );
    }

    fn control_transaction(primitive: PrimitiveId) -> EndpointPropagationTransaction {
        let source =
            super::super::super::recursive_tests::materialized_ea3d_traversal_program(primitive);
        let ready = super::super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap();
        EndpointPropagationTransaction::production(
            ready,
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap()
    }

    fn sequence_ready_with_order(
        reverse_allocation: bool,
    ) -> super::super::super::Ea3dReadyOperationalProgram {
        let mut graph = MonoCatGraph::new();
        let (first, second) = if reverse_allocation {
            let second = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
            let first = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
            (first, second)
        } else {
            let first = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
            let second = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
            (first, second)
        };
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: second,
                inner: first,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(root);
        let mut module = MonoCatModule::new(graph);
        let definition = module.definitions.push(MonoCatDefinition {
            name: "ea3e-b.sequence".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        module.exports.push(definition);
        module.entry_point = Some(definition);
        let object = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: object,
            codomain: object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[definition] = Some(protocol);
        module.callable_signatures.outputs_by_definition[definition] = Some(object);
        for node in [first, second, root] {
            module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
                source: object,
                target: object,
            });
        }
        let source = publish_pretyped_fixture_for_effect_audit(module).unwrap();
        super::super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap()
    }

    fn sequence_ready() -> super::super::super::Ea3dReadyOperationalProgram {
        sequence_ready_with_order(false)
    }

    fn direct_call_ready() -> (super::super::super::Ea3dReadyOperationalProgram, DefId) {
        direct_call_ready_with_checked_suffix(false)
    }

    fn direct_call_ready_with_checked_suffix(
        checked: bool,
    ) -> (super::super::super::Ea3dReadyOperationalProgram, DefId) {
        let mut graph = MonoCatGraph::new();
        let barrier = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let checked_suffix = checked.then(|| {
            graph.add_node(
                MonoCatNode::CatPrimitive {
                    primitive: PrimitiveId::I64NegChecked,
                    arity: PrimitiveId::I64NegChecked.semantic_arity(),
                },
                SourceAnchor::Synthetic,
            )
        });
        let callee_root = checked_suffix
            .map(|suffix| {
                graph.add_node(
                    MonoCatNode::CatCompose {
                        outer: suffix,
                        inner: barrier,
                    },
                    SourceAnchor::Synthetic,
                )
            })
            .unwrap_or(barrier);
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
        let callee = module.definitions.push(MonoCatDefinition {
            name: "ea3e-b.callee".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root: callee_root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        let caller = module.definitions.push(MonoCatDefinition {
            name: "ea3e-b.caller".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root: call,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        module.exports.extend([callee, caller]);
        module.entry_point = Some(caller);
        let object = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: object,
            codomain: object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        for definition in [callee, caller] {
            module.callable_signatures.by_definition[definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(object);
        }
        for node in [callee_root, barrier, argument, call]
            .into_iter()
            .chain(checked_suffix)
        {
            module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
                source: object,
                target: object,
            });
        }
        let source = publish_pretyped_fixture_for_effect_audit(module).unwrap();
        (
            super::super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap(),
            callee,
        )
    }

    fn choice_ready() -> super::super::super::Ea3dReadyOperationalProgram {
        let mut graph = MonoCatGraph::new();
        let left = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let right = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let root = graph.add_node(
            MonoCatNode::CatCase { left, right },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(root);
        let mut module = MonoCatModule::new(graph);
        let definition = module.definitions.push(MonoCatDefinition {
            name: "ea3e-b.choice".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        module.exports.push(definition);
        module.entry_point = Some(definition);
        let item = module.callable_signatures.objects.push(SemanticObject::I64);
        let sum = module
            .callable_signatures
            .objects
            .push(SemanticObject::Sum(smallvec::smallvec![item, item]));
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: sum,
            codomain: item,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[definition] = Some(protocol);
        module.callable_signatures.outputs_by_definition[definition] = Some(item);
        for node in [left, right] {
            module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
                source: item,
                target: item,
            });
        }
        module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
            source: sum,
            target: item,
        });
        let source = publish_pretyped_fixture_for_effect_audit(module).unwrap();
        super::super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap()
    }

    fn checked_sequence_ready() -> super::super::super::Ea3dReadyOperationalProgram {
        let mut graph = MonoCatGraph::new();
        let divide = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64DivChecked,
                arity: PrimitiveId::I64DivChecked.semantic_arity(),
            },
            SourceAnchor::Synthetic,
        );
        let negate = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64NegChecked,
                arity: PrimitiveId::I64NegChecked.semantic_arity(),
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: negate,
                inner: divide,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(root);
        let mut module = MonoCatModule::new(graph);
        let definition = module.definitions.push(MonoCatDefinition {
            name: "ea3e-b.checked-sequence".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        module.exports.push(definition);
        module.entry_point = Some(definition);
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let pair = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                i64_object, i64_object
            ]));
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: pair,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[definition] = Some(protocol);
        module.callable_signatures.outputs_by_definition[definition] = Some(i64_object);
        module.node_semantic_signatures[divide] = Some(SemanticMorphismSignature {
            source: pair,
            target: i64_object,
        });
        for node in [negate, root] {
            module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
                source: i64_object,
                target: i64_object,
            });
        }
        module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
            source: pair,
            target: i64_object,
        });
        let source = publish_pretyped_fixture_for_effect_audit(module).unwrap();
        super::super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap()
    }

    fn open_control_transaction(explicit: bool) -> EndpointPropagationTransaction {
        let (source, protocol, _) =
            super::super::super::recursive_tests::materialized_ea3d_open_traversal_program(
                PrimitiveId::VectorMap,
            );
        let bound = explicit.then(OperationalSummary::total_and_observation_free);
        let outcome = super::super::super::recursive_tests::prepare_ea3d_outcome_with_bound(
            source,
            protocol,
            bound.as_ref(),
        );
        let ready = super::super::super::resolve_ea3d_outcome(outcome).unwrap();
        EndpointPropagationTransaction::production(
            ready,
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap()
    }

    fn fixture_no_continuation_at<F>(
        source: super::super::super::Ea3dReadyOperationalProgram,
        select: F,
    ) -> EndpointPropagationTransaction
    where
        F: FnOnce(&PropagationTopology) -> PropagatedCoordinateId,
    {
        EndpointPropagationTransaction::fixture(source, PropagationBudgets::default(), |topology| {
            let coordinate = select(topology);
            vec![no_continuation_key(
                &topology.coordinates[coordinate.index()].stable,
            )]
        })
        .unwrap()
    }

    fn sequence_fixture_transaction() -> EndpointPropagationTransaction {
        fixture_no_continuation_at(sequence_ready(), |topology| {
            topology.sequences[0].ordered_children[0]
        })
    }

    fn shared_iterate_choice_ready() -> super::super::super::Ea3dReadyOperationalProgram {
        let mut graph = MonoCatGraph::new();
        let step = graph.add_node(MonoCatNode::CatInr, SourceAnchor::Synthetic);
        let iterate = graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components: 0,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCase {
                left: iterate,
                right: iterate,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(root);
        let mut module = MonoCatModule::new(graph);
        let definition = module.definitions.push(MonoCatDefinition {
            name: "ei67.shared-iterate-choice".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        module.exports.push(definition);
        module.entry_point = Some(definition);
        let state = module.callable_signatures.objects.push(SemanticObject::I64);
        let choice_input = module
            .callable_signatures
            .objects
            .push(SemanticObject::Sum(smallvec::smallvec![state, state]));
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: choice_input,
            codomain: state,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[definition] = Some(protocol);
        module.callable_signatures.outputs_by_definition[definition] = Some(state);
        module.node_semantic_signatures[step] = Some(SemanticMorphismSignature {
            source: state,
            target: choice_input,
        });
        module.node_semantic_signatures[iterate] = Some(SemanticMorphismSignature {
            source: state,
            target: state,
        });
        module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
            source: choice_input,
            target: state,
        });
        let source = publish_pretyped_fixture_for_effect_audit(module).unwrap();
        super::super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap()
    }

    fn prefixed_iterate_ready() -> super::super::super::Ea3dReadyOperationalProgram {
        let mut graph = MonoCatGraph::new();
        let prefix = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let step = graph.add_node(MonoCatNode::CatInr, SourceAnchor::Synthetic);
        let iterate = graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components: 0,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: iterate,
                inner: prefix,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(root);
        let mut module = MonoCatModule::new(graph);
        let definition = module.definitions.push(MonoCatDefinition {
            name: "ei67.prefixed-iterate".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        module.exports.push(definition);
        module.entry_point = Some(definition);
        let state = module.callable_signatures.objects.push(SemanticObject::I64);
        let step_result = module
            .callable_signatures
            .objects
            .push(SemanticObject::Sum(smallvec::smallvec![state, state]));
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: state,
            codomain: state,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[definition] = Some(protocol);
        module.callable_signatures.outputs_by_definition[definition] = Some(state);
        module.node_semantic_signatures[prefix] = Some(SemanticMorphismSignature {
            source: state,
            target: state,
        });
        module.node_semantic_signatures[step] = Some(SemanticMorphismSignature {
            source: state,
            target: step_result,
        });
        for node in [iterate, root] {
            module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
                source: state,
                target: state,
            });
        }
        let source = publish_pretyped_fixture_for_effect_audit(module).unwrap();
        super::super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap()
    }

    fn iterate_step_coordinate(
        transaction: &EndpointPropagationTransaction,
        control: &ControlRelation,
    ) -> PropagatedCoordinateId {
        let PropagatedLocalAnchor::ControlEquation(equation) =
            &transaction.topology.coordinates[control.equation.index()].local
        else {
            panic!("expected Iterate equation coordinate");
        };
        let manifest = transaction
            .base
            .source_binding
            .snapshot
            .control_dependencies
            .iter()
            .find_map(|manifest| match manifest {
                CurrentControlManifest::Iterate(iterate) if iterate.equation == *equation => {
                    Some(iterate)
                }
                _ => None,
            })
            .unwrap();
        let definitions =
            stable_definition_identities(&transaction.base.source_binding.snapshot).unwrap();
        let path = iterate_root_path(manifest, &definitions).unwrap();
        let index = transaction
            .topology
            .coordinates
            .iter()
            .position(|coordinate| {
                matches!(
                    &coordinate.local,
                    PropagatedLocalAnchor::Expression {
                        expression,
                        access_path,
                    } if *expression == manifest.step_expression && access_path == &path
                )
            })
            .unwrap();
        PropagatedCoordinateId::new(index).unwrap()
    }

    fn recursive_ready(mutual: bool) -> super::super::super::Ea3dReadyOperationalProgram {
        let module = if mutual {
            let (module, _, _) =
                super::super::super::recursive_tests::mutual_recursive(None, None, 0);
            module
        } else {
            let (module, _) = super::super::super::recursive_tests::self_recursive(None, false, 0);
            module
        };
        let source = publish_pretyped_fixture_for_effect_audit(module).unwrap();
        super::super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap()
    }

    fn recursive_choice_ready() -> super::super::super::Ea3dReadyOperationalProgram {
        let mut graph = MonoCatGraph::new();
        let recursive_argument = graph.add_node(MonoCatNode::CatInl, SourceAnchor::Synthetic);
        let recursive_call = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: recursive_argument,
            },
            SourceAnchor::Synthetic,
        );
        let barrier = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let checked = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64NegChecked,
                arity: PrimitiveId::I64NegChecked.semantic_arity(),
            },
            SourceAnchor::Synthetic,
        );
        let terminal = graph.add_node(
            MonoCatNode::CatCompose {
                outer: checked,
                inner: barrier,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCase {
                left: recursive_call,
                right: terminal,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(root);
        let mut module = MonoCatModule::new(graph);
        let definition = module.definitions.push(MonoCatDefinition {
            name: "ea3e-b.recursive-choice".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        module.exports.push(definition);
        module.entry_point = Some(definition);
        let item = module.callable_signatures.objects.push(SemanticObject::I64);
        let sum = module
            .callable_signatures
            .objects
            .push(SemanticObject::Sum(smallvec::smallvec![item, item]));
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: sum,
            codomain: item,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[definition] = Some(protocol);
        module.callable_signatures.outputs_by_definition[definition] = Some(item);
        module.node_semantic_signatures[recursive_argument] = Some(SemanticMorphismSignature {
            source: item,
            target: sum,
        });
        for node in [recursive_call, barrier, checked, terminal] {
            module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
                source: item,
                target: item,
            });
        }
        module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
            source: sum,
            target: item,
        });
        let source = publish_pretyped_fixture_for_effect_audit(module).unwrap();
        super::super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap()
    }

    fn shared_choice_ready() -> super::super::super::Ea3dReadyOperationalProgram {
        let mut graph = MonoCatGraph::new();
        let shared = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let root = graph.add_node(
            MonoCatNode::CatCase {
                left: shared,
                right: shared,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(root);
        let mut module = MonoCatModule::new(graph);
        let definition = module.definitions.push(MonoCatDefinition {
            name: "ea3e-b.shared-choice".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        module.exports.push(definition);
        module.entry_point = Some(definition);
        let item = module.callable_signatures.objects.push(SemanticObject::I64);
        let sum = module
            .callable_signatures
            .objects
            .push(SemanticObject::Sum(smallvec::smallvec![item, item]));
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: sum,
            codomain: item,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[definition] = Some(protocol);
        module.callable_signatures.outputs_by_definition[definition] = Some(item);
        module.node_semantic_signatures[shared] = Some(SemanticMorphismSignature {
            source: item,
            target: item,
        });
        module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
            source: sum,
            target: item,
        });
        let source = publish_pretyped_fixture_for_effect_audit(module).unwrap();
        super::super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap()
    }

    fn shared_occurrence_binding() -> EndpointSourceBinding {
        let base = EndpointRefinementTransaction::production(
            shared_choice_ready(),
            EndpointAnalysisBudgets::default(),
        )
        .unwrap();
        let mut binding = base.source_binding.clone();
        let super::super::super::DefinitionOperationalBody::Acyclic { root } =
            binding.snapshot.definition_summaries[0].1.body
        else {
            panic!("shared choice fixture must remain acyclic");
        };
        let (_, node) = binding
            .snapshot
            .resolved_expressions
            .iter_mut()
            .find(|(expression, _)| *expression == root)
            .unwrap();
        let super::super::super::ResolvedOperationalExprNode::Choice { arms, .. } = node else {
            panic!("shared choice fixture root must remain a choice");
        };
        let orphaned_body = arms[1].body;
        arms[1].body = arms[0].body;
        binding.snapshot.resolved_expressions = binding
            .snapshot
            .resolved_expressions
            .iter()
            .filter(|(expression, _)| *expression != orphaned_body)
            .cloned()
            .collect::<Vec<_>>()
            .into_boxed_slice();
        binding.identity = super::source_identity(&binding.snapshot).unwrap();
        binding
    }

    fn known_candidate_transaction() -> EndpointPropagationTransaction {
        let (source, protocol) =
            super::super::super::recursive_tests::materialized_ea3d_recursive_traversal_candidate_program();
        let outcome = super::super::super::recursive_tests::prepare_ea3d_outcome_with_bound(
            source,
            protocol,
            Some(&OperationalSummary::total_and_observation_free()),
        );
        let ready = super::super::super::resolve_ea3d_outcome(outcome).unwrap();
        EndpointPropagationTransaction::production(
            ready,
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap()
    }

    fn nested_iterate_transaction() -> EndpointPropagationTransaction {
        let source =
            super::super::super::recursive_tests::materialized_ea3d_nested_traversal_iterate_program();
        let ready = super::super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap();
        EndpointPropagationTransaction::production(
            ready,
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap()
    }

    fn assert_production_matrix_case(transaction: &EndpointPropagationTransaction) {
        validate_production_identity(
            &transaction.base,
            &transaction.witnesses,
            &transaction.support,
            &transaction.proofs,
            &transaction.facts,
            &transaction.refined,
        )
        .unwrap();
        assert_eq!(transaction.witnesses.len(), 0);
        assert!(transaction.support.edges.is_empty());
        assert!(transaction.proofs.is_empty());
        assert_eq!(transaction.pruned_observations, 0);
        assert!(transaction.facts.records.iter().all(|record| {
            !matches!(
                record.reachability,
                PropagatedReachability::ProvenUnreachable(_)
            ) && !matches!(
                record.continuation,
                PropagatedContinuation::ProvenNoContinuation(_)
            )
        }));
        assert!(transaction.outcomes.records.iter().all(|record| {
            record.ordered_outcomes.iter().all(|outcome| {
                !matches!(
                    outcome,
                    PropagatedEndpointOutcome::ProcessFatal(_)
                        | PropagatedEndpointOutcome::ProvenDivergence(_)
                )
            })
        }));
    }

    pub(super) fn ea3e_b_production_identity_inputs()
    -> Vec<super::super::super::Ea3dReadyOperationalProgram> {
        let (direct, _) = direct_call_ready();
        let iterate = super::super::super::recursive_tests::resolve_ea3d_fixture(
            super::super::super::recursive_tests::materialized_ea3d_iterate_program(false),
        )
        .unwrap();
        vec![
            direct,
            recursive_ready(false),
            recursive_ready(true),
            control_transaction(PrimitiveId::OptionMap).base.source,
            control_transaction(PrimitiveId::VectorMap).base.source,
            iterate,
            nested_iterate_transaction().base.source,
            open_control_transaction(true).base.source,
            open_control_transaction(false).base.source,
            known_candidate_transaction().base.source,
            open_control_transaction(true).base.source,
        ]
    }

    #[test]
    fn ea3e_b_001_production_builds_complete_private_propagation() {
        let transaction = production_transaction();
        assert!(!transaction.topology.coordinates.is_empty());
        assert_eq!(
            transaction.topology.coordinates.len(),
            transaction.facts.records.len()
        );
        assert_eq!(transaction.witnesses.len(), 0);
        assert!(transaction.support.edges.is_empty());
        assert!(transaction.proofs.is_empty());
        assert_eq!(transaction.pruned_observations, 0);
        transaction.validate_private(true).unwrap();
    }

    #[test]
    fn ea3e_b_002_definition_entries_are_may_execute() {
        let transaction = production_transaction();
        for definition in transaction.topology.definitions.iter() {
            assert_eq!(
                transaction.facts.records[definition.entry.index()].reachability,
                PropagatedReachability::MayExecute
            );
        }
    }

    #[test]
    fn ea3e_b_003_source_wide_coordinates_are_canonical_and_unique() {
        let transaction = production_transaction();
        assert!(
            transaction
                .topology
                .coordinates
                .windows(2)
                .all(|pair| pair[0].stable.to_canonical_bytes()
                    < pair[1].stable.to_canonical_bytes())
        );
    }

    #[test]
    fn ea3e_b_004_option_map_preserves_none_continuation() {
        let transaction = control_transaction(PrimitiveId::OptionMap);
        let control = transaction
            .topology
            .controls
            .iter()
            .find(|control| control.kind == ResolvedControlKind::OptionMap)
            .unwrap();
        assert_eq!(
            transaction.facts.records[control.equation.index()].continuation,
            PropagatedContinuation::MayContinue
        );
        assert_eq!(control.ordered_outcomes.len(), 2);
    }

    #[test]
    fn ea3e_b_005_vector_map_preserves_all_causal_outcomes() {
        let transaction = control_transaction(PrimitiveId::VectorMap);
        let control = transaction
            .topology
            .controls
            .iter()
            .find(|control| control.kind == ResolvedControlKind::VectorMap)
            .unwrap();
        assert_eq!(control.ordered_outcomes.len(), 6);
        assert_eq!(
            transaction.facts.records[control.equation.index()].continuation,
            PropagatedContinuation::MayContinue
        );
    }

    #[test]
    fn ea3e_b_006_iterate_preserves_left_exit_and_recurrence() {
        let source = super::super::super::recursive_tests::materialized_ea3d_iterate_program(false);
        let ready = super::super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap();
        let transaction = EndpointPropagationTransaction::production(
            ready,
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        let control = transaction
            .topology
            .controls
            .iter()
            .find(|control| control.kind == ResolvedControlKind::Iterate)
            .unwrap();
        assert_eq!(control.ordered_outcomes.len(), 3);
        assert_eq!(
            transaction.facts.records[control.equation.index()].continuation,
            PropagatedContinuation::MayContinue
        );
    }

    #[test]
    fn ea3e_b_007_self_recursion_does_not_fabricate_divergence() {
        let (module, _) = super::super::super::recursive_tests::self_recursive(None, false, 0);
        let source =
            crate::compiler::callable_materialization::publish_pretyped_fixture_for_effect_audit(
                module,
            )
            .unwrap();
        let ready = super::super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap();
        let transaction = EndpointPropagationTransaction::production(
            ready,
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        assert!(transaction.proofs.is_empty());
        assert!(transaction.outcomes.records.iter().all(|record| {
            !record
                .ordered_outcomes
                .iter()
                .any(|outcome| matches!(outcome, PropagatedEndpointOutcome::ProvenDivergence(_)))
        }));
    }

    #[test]
    fn ea3e_b_008_independent_reconstruction_rejects_tampered_predecessor() {
        let mut transaction = production_transaction();
        transaction.topology.predecessors[0].requires_continuation =
            !transaction.topology.predecessors[0].requires_continuation;
        assert_eq!(
            transaction.validate_independent(true),
            Err(EndpointPropagationError::TopologyReconstructionMismatch)
        );
    }

    #[test]
    fn ea3e_b_009_independent_reconstruction_rejects_tampered_projection() {
        let mut transaction = production_transaction();
        transaction.refined.definitions[0].operational = super::super::super::unknown_summary();
        assert_eq!(
            transaction.validate_independent(true),
            Err(EndpointPropagationError::ProjectionReconstructionMismatch)
        );
    }

    #[test]
    fn ea3e_b_010_production_pending_obligations_remain_exact() {
        let transaction = production_transaction();
        assert_eq!(
            transaction
                .base
                .source_binding
                .snapshot
                .pending_bound_obligations
                .as_ref(),
            transaction
                .base
                .source
                .resolved()
                .pending_operational_bound_obligations()
        );
    }

    #[test]
    fn ea3e_b_011_fixture_sequence_barrier_prunes_only_suffix() {
        let transaction = EndpointPropagationTransaction::fixture(
            sequence_ready(),
            PropagationBudgets::default(),
            |topology| {
                let sequence = &topology.sequences[0];
                vec![no_continuation_key(
                    &topology.coordinates[sequence.ordered_children[0].index()].stable,
                )]
            },
        )
        .unwrap();
        let sequence = &transaction.topology.sequences[0];
        assert!(matches!(
            transaction.facts.records[sequence.ordered_children[0].index()].reachability,
            PropagatedReachability::MayExecute
        ));
        assert!(matches!(
            transaction.facts.records[sequence.ordered_children[1].index()].reachability,
            PropagatedReachability::ProvenUnreachable(_)
        ));
        assert!(transaction.pruned_observations >= 2);
        assert!(transaction.proofs.len() >= 3);
        transaction.validate_private(false).unwrap();
    }

    #[test]
    fn ea3e_b_012_fixture_support_is_derived_from_live_sequence() {
        let transaction = EndpointPropagationTransaction::fixture(
            sequence_ready(),
            PropagationBudgets::default(),
            |topology| {
                let sequence = &topology.sequences[0];
                vec![no_continuation_key(
                    &topology.coordinates[sequence.ordered_children[0].index()].stable,
                )]
            },
        )
        .unwrap();
        assert!(transaction.support.edges.iter().any(|edge| matches!(
            edge.derivation,
            EndpointDerivationRule::SequenceSuffixUnreachable(_)
        )));
        assert_eq!(transaction.witnesses.len(), 1);
        assert_ne!(transaction.profile.kind, EndpointProfileKind::ProductionV1);
    }

    #[test]
    fn ea3e_b_013_topology_bytes_ignore_local_allocation_order() {
        let left = EndpointPropagationTransaction::production(
            sequence_ready_with_order(false),
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        let right = EndpointPropagationTransaction::production(
            sequence_ready_with_order(true),
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        assert_eq!(
            left.topology.canonical_bytes,
            right.topology.canonical_bytes
        );
        assert_eq!(
            left.topology
                .coordinates
                .iter()
                .map(|coordinate| coordinate.stable.to_canonical_bytes())
                .collect::<Vec<_>>(),
            right
                .topology
                .coordinates
                .iter()
                .map(|coordinate| coordinate.stable.to_canonical_bytes())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn ea3e_b_014_direct_call_propagates_exact_no_continuation() {
        let (ready, callee) = direct_call_ready();
        let transaction = EndpointPropagationTransaction::fixture(
            ready,
            PropagationBudgets::default(),
            move |topology| {
                let definition = topology
                    .definitions
                    .iter()
                    .find(|relation| {
                        topology.coordinates[relation.entry.index()].local
                            == PropagatedLocalAnchor::Definition(callee)
                    })
                    .unwrap();
                vec![no_continuation_key(
                    &topology.coordinates[definition.root.index()].stable,
                )]
            },
        )
        .unwrap();
        assert!(
            transaction
                .topology
                .invocations
                .iter()
                .any(|invocation| matches!(
                    transaction.facts.records[invocation.invocation.index()].continuation,
                    PropagatedContinuation::ProvenNoContinuation(_)
                ))
        );
        assert!(
            transaction
                .support
                .edges
                .iter()
                .any(|edge| matches!(edge.derivation, EndpointDerivationRule::CallPropagation(_)))
        );
    }

    #[test]
    fn ea3e_b_015_one_unreachable_choice_arm_does_not_remove_sibling() {
        let transaction = EndpointPropagationTransaction::fixture(
            choice_ready(),
            PropagationBudgets::default(),
            |topology| {
                let choice = &topology.choices[0];
                vec![unreachable_key(
                    &topology.coordinates[choice.ordered_bodies[0].index()].stable,
                )]
            },
        )
        .unwrap();
        let choice = &transaction.topology.choices[0];
        assert!(matches!(
            transaction.facts.records[choice.ordered_bodies[0].index()].reachability,
            PropagatedReachability::ProvenUnreachable(_)
        ));
        assert!(matches!(
            transaction.facts.records[choice.ordered_bodies[1].index()].reachability,
            PropagatedReachability::MayExecute
        ));
        assert_eq!(
            transaction.facts.records[choice.region.index()].continuation,
            PropagatedContinuation::MayContinue
        );
    }

    #[test]
    fn ea3e_b_016_all_unreachable_choice_arms_have_complete_aggregate_support() {
        let transaction = EndpointPropagationTransaction::fixture(
            choice_ready(),
            PropagationBudgets::default(),
            |topology| {
                topology.choices[0]
                    .ordered_bodies
                    .iter()
                    .map(|body| unreachable_key(&topology.coordinates[body.index()].stable))
                    .collect()
            },
        )
        .unwrap();
        let choice = &transaction.topology.choices[0];
        assert!(matches!(
            transaction.facts.records[choice.region.index()].reachability,
            PropagatedReachability::ProvenUnreachable(_)
        ));
        assert!(transaction.support.edges.iter().any(|edge| {
            matches!(
                edge.derivation,
                EndpointDerivationRule::RegionUnreachable(_)
            ) && edge.premises.len() == 2
        }));
    }

    #[test]
    fn ea3e_b_017_process_fatal_is_not_recoverable_failure() {
        let production = EndpointPropagationTransaction::production(
            sequence_ready(),
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        let fatal = FatalEndpointIdentity::from_payload(b"ea3e-b.fixture-fatal").unwrap();
        let transaction = EndpointPropagationTransaction::fixture(
            sequence_ready(),
            PropagationBudgets::default(),
            move |topology| {
                let coordinate = topology.coordinates
                    [topology.sequences[0].ordered_children[0].index()]
                .stable
                .clone();
                vec![EndpointConclusionKey {
                    domain: EndpointFactDomain::EndpointOutcome,
                    subject: EndpointConclusionSubject::ProcessFatal(fatal),
                    occurrence_or_region: coordinate,
                    control_outcome: None,
                }]
            },
        )
        .unwrap();
        assert!(transaction.outcomes.records.iter().any(|record| {
            record
                .ordered_outcomes
                .iter()
                .any(|outcome| matches!(outcome, PropagatedEndpointOutcome::ProcessFatal(_)))
        }));
        assert_eq!(
            transaction
                .refined
                .definitions
                .iter()
                .map(|definition| &definition.may_failure)
                .collect::<Vec<_>>(),
            production
                .refined
                .definitions
                .iter()
                .map(|definition| &definition.may_failure)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn ea3e_b_018_each_charged_budget_fails_one_below_measured_usage() {
        let transaction = production_transaction();
        for resource in [
            PropagationResource::CoordinateInventory,
            PropagationResource::EndpointCoordinates,
            PropagationResource::PredecessorEdges,
            PropagationResource::FixedPointQueueOperations,
            PropagationResource::FactRefinements,
            PropagationResource::EndpointOutcomeConstruction,
            PropagationResource::EffectProjection,
            PropagationResource::FailureProjection,
            PropagationResource::ResourceProjection,
            PropagationResource::TotalityProjection,
            PropagationResource::CompletenessProjection,
            PropagationResource::MayFailureProjection,
            PropagationResource::ReconstructionWork,
        ] {
            let used = transaction.meter.usage(resource);
            if used == 0 {
                continue;
            }
            let result = EndpointPropagationTransaction::production(
                production_ready(),
                EndpointAnalysisBudgets::default(),
                PropagationBudgets::default().with_resource_limit(resource, used - 1),
            );
            assert!(matches!(
                result,
                Err(EndpointPropagationError::BudgetExceeded {
                    resource: rejected,
                    ..
                }) if rejected == resource
            ));
        }
    }

    #[test]
    fn ea3e_b_019_every_failure_boundary_is_transactional() {
        for stage in [
            PropagationFailureStage::CoordinateInventory,
            PropagationFailureStage::PredecessorConstruction,
            PropagationFailureStage::SequenceConstruction,
            PropagationFailureStage::ChoiceConstruction,
            PropagationFailureStage::InvocationConstruction,
            PropagationFailureStage::ControlConstruction,
            PropagationFailureStage::FixedPointInitialization,
            PropagationFailureStage::FirstFactRefinement,
            PropagationFailureStage::SupportGeneration,
            PropagationFailureStage::ProofExtraction,
            PropagationFailureStage::OutcomeProjection,
            PropagationFailureStage::SummaryProjection,
            PropagationFailureStage::MayFailureProjection,
            PropagationFailureStage::ProductionIdentityComparison,
            PropagationFailureStage::IndependentReconstruction,
            PropagationFailureStage::PrivateFinalValidation,
        ] {
            assert_eq!(
                EndpointPropagationTransaction::production_with_injected_failure(
                    production_ready(),
                    EndpointAnalysisBudgets::default(),
                    PropagationBudgets::default(),
                    stage,
                )
                .unwrap_err(),
                EndpointPropagationError::InjectedFailure(stage)
            );
        }
    }

    #[test]
    fn ea3e_b_020_success_and_late_failure_are_stack_safe() {
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| drop(production_transaction()))
            .unwrap()
            .join()
            .unwrap();
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| {
                assert!(matches!(
                    EndpointPropagationTransaction::production_with_injected_failure(
                        production_ready(),
                        EndpointAnalysisBudgets::default(),
                        PropagationBudgets::default(),
                        PropagationFailureStage::PrivateFinalValidation,
                    ),
                    Err(EndpointPropagationError::InjectedFailure(
                        PropagationFailureStage::PrivateFinalValidation
                    ))
                ));
            })
            .unwrap()
            .join()
            .unwrap();
    }

    fn private_firewall_forbidden_reference(source: &str) -> Option<String> {
        let (_, source) = source
            .split_once("const B_COORDINATE_DOMAIN")
            .expect("B coordinate domain must be present");
        let (source, _) = source
            .split_once("#[cfg(test)]\n    fn production_with_injected_failure(")
            .expect("the historical production boundary must be present");
        [
            ["pub struct ", "EndpointPropagationTransaction"].concat(),
            ["Ea3e", "ReadyOperationalProgram"].concat(),
            ["Effect", "AuditedMonoCatProgram"].concat(),
            ["ExplicitBound", "UseSet"].concat(),
            ["KnownCandidate", "Conformance reconstruction"].concat(),
            ["crate::", "lir"].concat(),
            ["native", "_jit"].concat(),
            ["Compiler", "Pipeline"].concat(),
        ]
        .into_iter()
        .find(|forbidden| source.contains(forbidden.as_str()))
    }

    #[test]
    fn ea3e_b_021_private_firewall_has_no_c_or_downstream_authority() {
        let source = include_str!("propagation.rs");
        assert_eq!(private_firewall_forbidden_reference(source), None);
    }

    #[test]
    fn g2_reader_firewall_rejects_forbidden_reference_after_probe_hook() {
        let source = include_str!("propagation.rs");
        let hook = source.find("let _g2_span =").unwrap();
        let target = source.find("fn select_propagation_proofs(").unwrap();
        assert!(hook < target, "the mutation must follow the probe hook");
        let mut mutant = source.to_owned();
        mutant.insert_str(target, &["use crate::", "lir;\n"].concat());
        assert_eq!(
            private_firewall_forbidden_reference(&mutant),
            Some(["crate::", "lir"].concat())
        );
    }

    #[test]
    fn ea3e_b_022_unknown_never_prunes_a_production_coordinate() {
        let transaction = production_transaction();
        assert!(transaction.facts.records.iter().all(|record| !matches!(
            record.reachability,
            PropagatedReachability::ProvenUnreachable(_)
        )));
        assert_eq!(transaction.pruned_observations, 0);
    }

    #[test]
    fn ea3e_b_023_status_partial_keeps_the_following_sequence_child() {
        let transaction = EndpointPropagationTransaction::production(
            checked_sequence_ready(),
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        let sequence = &transaction.topology.sequences[0];
        assert!(matches!(
            transaction.facts.records[sequence.ordered_children[1].index()].reachability,
            PropagatedReachability::MayExecute
        ));
    }

    #[test]
    fn ea3e_b_024_general_recursive_sccs_remain_conservative() {
        for ready in [recursive_ready(false), recursive_ready(true)] {
            let transaction = EndpointPropagationTransaction::production(
                ready,
                EndpointAnalysisBudgets::default(),
                PropagationBudgets::default(),
            )
            .unwrap();
            assert!(transaction.proofs.is_empty());
            assert_eq!(transaction.pruned_observations, 0);
            assert!(transaction.facts.records.iter().all(|record| !matches!(
                record.continuation,
                PropagatedContinuation::ProvenNoContinuation(_)
            )));
        }
    }

    #[test]
    fn ea3e_b_025_ordinary_scalar_identity_has_no_endpoint_authority() {
        let transaction = production_transaction();
        assert!(transaction.outcomes.records.iter().all(|record| {
            record.ordered_outcomes.iter().all(|outcome| {
                !matches!(
                    outcome,
                    PropagatedEndpointOutcome::ProcessFatal(_)
                        | PropagatedEndpointOutcome::ProvenDivergence(_)
                )
            })
        }));
    }

    #[test]
    fn ea3e_b_026_production_zero_root_has_no_support_or_proof() {
        let transaction = production_transaction();
        assert_eq!(transaction.witnesses.len(), 0);
        assert!(transaction.support.edges.is_empty());
        assert!(transaction.proofs.is_empty());
    }

    #[test]
    fn ea3e_b_027_open_explicit_is_nonpositive_and_retains_obligation() {
        let transaction = open_control_transaction(true);
        assert_eq!(
            transaction
                .base
                .source
                .resolved()
                .pending_operational_bound_obligations()
                .len(),
            1
        );
        assert!(transaction.proofs.is_empty());
        assert_eq!(transaction.pruned_observations, 0);
    }

    #[test]
    fn ea3e_b_028_maximal_unknown_is_nonpositive_and_stays_unknown() {
        let transaction = open_control_transaction(false);
        assert!(transaction.proofs.is_empty());
        assert!(
            transaction
                .refined
                .definitions
                .iter()
                .any(|definition| definition.may_failure.contains_unknown)
        );
    }

    #[test]
    fn ea3e_b_029_every_production_projection_is_exactly_ea3d_equal() {
        for transaction in [
            production_transaction(),
            control_transaction(PrimitiveId::OptionMap),
            control_transaction(PrimitiveId::VectorMap),
            open_control_transaction(true),
            open_control_transaction(false),
        ] {
            validate_production_identity(
                &transaction.base,
                &transaction.witnesses,
                &transaction.support,
                &transaction.proofs,
                &transaction.facts,
                &transaction.refined,
            )
            .unwrap();
        }
    }

    #[test]
    fn ea3e_b_030_prefix_failures_survive_a_sequence_barrier() {
        let production = EndpointPropagationTransaction::production(
            checked_sequence_ready(),
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        let fixture = fixture_no_continuation_at(checked_sequence_ready(), |topology| {
            topology.sequences[0].ordered_children[0]
        });
        let before = collect_ordered_failures_iterative(
            &production.refined.definitions[0]
                .operational
                .failure
                .ordered_failures,
        );
        let after = collect_ordered_failures_iterative(
            &fixture.refined.definitions[0]
                .operational
                .failure
                .ordered_failures,
        );
        assert!(after.len() < before.len());
        assert!(after.contains(&RecoverableFailureIdentity::IntegerDivisionByZero));
        assert!(after.contains(&RecoverableFailureIdentity::IntegerOverflow));
    }

    #[test]
    fn ea3e_b_031_exact_suffix_failure_is_removed_from_ordered_projection() {
        let transaction = fixture_no_continuation_at(checked_sequence_ready(), |topology| {
            topology.sequences[0].ordered_children[0]
        });
        let failures = collect_ordered_failures_iterative(
            &transaction.refined.definitions[0]
                .operational
                .failure
                .ordered_failures,
        );
        assert_eq!(failures.len(), 2);
    }

    #[test]
    fn ea3e_b_032_duplicate_failure_identity_survives_one_pruned_occurrence() {
        let transaction = fixture_no_continuation_at(checked_sequence_ready(), |topology| {
            topology.sequences[0].ordered_children[0]
        });
        assert!(
            transaction.refined.definitions[0]
                .may_failure
                .known_cases
                .contains(&RecoverableFailureIdentity::IntegerOverflow)
        );
    }

    #[test]
    fn ea3e_b_033_unknown_prefix_retains_its_suffix() {
        let transaction = EndpointPropagationTransaction::production(
            sequence_ready(),
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        let sequence = &transaction.topology.sequences[0];
        assert!(!matches!(
            transaction.facts.records[sequence.ordered_children[1].index()].reachability,
            PropagatedReachability::ProvenUnreachable(_)
        ));
    }

    #[test]
    fn ea3e_b_034_process_fatal_outcome_alone_does_not_prune_a_suffix() {
        let fatal = FatalEndpointIdentity::from_payload(b"ea3e-b.scoped-fatal").unwrap();
        let transaction = EndpointPropagationTransaction::fixture(
            sequence_ready(),
            PropagationBudgets::default(),
            move |topology| {
                vec![EndpointConclusionKey {
                    domain: EndpointFactDomain::EndpointOutcome,
                    subject: EndpointConclusionSubject::ProcessFatal(fatal),
                    occurrence_or_region: topology.coordinates
                        [topology.sequences[0].ordered_children[0].index()]
                    .stable
                    .clone(),
                    control_outcome: None,
                }]
            },
        )
        .unwrap();
        let sequence = &transaction.topology.sequences[0];
        assert!(matches!(
            transaction.facts.records[sequence.ordered_children[1].index()].reachability,
            PropagatedReachability::MayExecute
        ));
    }

    #[test]
    fn ea3e_b_035_choice_arm_order_and_region_identity_are_stable() {
        let transaction = EndpointPropagationTransaction::production(
            choice_ready(),
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        let choice = &transaction.topology.choices[0];
        assert_eq!(choice.ordered_arms.len(), 2);
        assert_ne!(
            transaction.topology.coordinates[choice.ordered_arms[0].index()].stable,
            transaction.topology.coordinates[choice.ordered_arms[1].index()].stable
        );
    }

    #[test]
    fn ea3e_b_036_choice_no_continuation_requires_every_reachable_arm() {
        let transaction = EndpointPropagationTransaction::fixture(
            choice_ready(),
            PropagationBudgets::default(),
            |topology| {
                topology.choices[0]
                    .ordered_bodies
                    .iter()
                    .map(|body| no_continuation_key(&topology.coordinates[body.index()].stable))
                    .collect()
            },
        )
        .unwrap();
        let choice = &transaction.topology.choices[0];
        assert!(matches!(
            transaction.facts.records[choice.region.index()].continuation,
            PropagatedContinuation::ProvenNoContinuation(_)
        ));
        let edge = transaction
            .support
            .edges
            .iter()
            .find(|edge| {
                matches!(
                    edge.derivation,
                    EndpointDerivationRule::ChoiceNoContinuation(_)
                )
            })
            .unwrap();
        assert_eq!(edge.premises.len(), 2);
    }

    #[test]
    fn ea3e_b_037_one_choice_proof_cannot_escape_to_its_sibling() {
        let transaction = fixture_no_continuation_at(choice_ready(), |topology| {
            topology.choices[0].ordered_bodies[0]
        });
        let choice = &transaction.topology.choices[0];
        assert_eq!(
            transaction.facts.records[choice.ordered_bodies[1].index()].continuation,
            PropagatedContinuation::MayContinue
        );
    }

    #[test]
    fn ea3e_b_038_acyclic_call_wrapper_preserves_callee_authority() {
        let (ready, callee) = direct_call_ready();
        let transaction = EndpointPropagationTransaction::fixture(
            ready,
            PropagationBudgets::default(),
            move |topology| {
                let root = topology
                    .definitions
                    .iter()
                    .find(|definition| {
                        topology.coordinates[definition.entry.index()].local
                            == PropagatedLocalAnchor::Definition(callee)
                    })
                    .unwrap()
                    .root;
                vec![no_continuation_key(
                    &topology.coordinates[root.index()].stable,
                )]
            },
        )
        .unwrap();
        assert!(
            transaction
                .topology
                .invocations
                .iter()
                .all(|invocation| matches!(
                    transaction.facts.records[invocation.invocation.index()].continuation,
                    PropagatedContinuation::ProvenNoContinuation(_)
                ))
        );
    }

    #[test]
    fn ei63_private_callee_suffix_pruning_preserves_conservative_ordered_view() {
        let (ready, callee) = direct_call_ready_with_checked_suffix(true);
        let transaction = EndpointPropagationTransaction::fixture(
            ready,
            PropagationBudgets::default(),
            |topology| {
                let root = topology
                    .definitions
                    .iter()
                    .find(|definition| {
                        topology.coordinates[definition.entry.index()].local
                            == PropagatedLocalAnchor::Definition(callee)
                    })
                    .unwrap()
                    .root;
                let sequence = topology
                    .sequences
                    .iter()
                    .find(|value| value.sequence == root)
                    .unwrap();
                vec![no_continuation_key(
                    &topology.coordinates[sequence.ordered_children[0].index()].stable,
                )]
            },
        )
        .unwrap();
        for refined in transaction.refined.definitions.iter() {
            assert!(refined.may_failure.known_cases.is_empty());
            assert!(!refined.may_failure.contains_unknown);
            let original = transaction
                .base
                .source_binding
                .snapshot
                .definition_summaries
                .iter()
                .find(|(_, value)| value.definition == refined.definition)
                .unwrap();
            assert!(
                collect_ordered_failures_iterative(
                    &original.1.operational.failure.ordered_failures
                )
                .contains(&RecoverableFailureIdentity::IntegerOverflow)
            );
            if refined.definition == callee {
                assert!(
                    collect_ordered_failures_iterative(
                        &refined.operational.failure.ordered_failures
                    )
                    .is_empty()
                );
            } else {
                // Existing call projection is deliberately conservative here:
                // its ordered summary retains the source callee expression.
                // Complete refined membership uses the admitted endpoint facts.
                assert_eq!(refined.operational, original.1.operational);
            }
        }
        transaction.validate_private(false).unwrap();
        assert!(transaction.validate_private(true).is_err());
    }

    #[test]
    fn ea3e_b_039_recursive_propagation_is_finite_and_does_not_unfold_bodies() {
        for ready in [recursive_ready(false), recursive_ready(true)] {
            let transaction = EndpointPropagationTransaction::production(
                ready,
                EndpointAnalysisBudgets::default(),
                PropagationBudgets::default(),
            )
            .unwrap();
            assert!(transaction.topology.coordinates.len() < 256);
            assert!(
                transaction
                    .meter
                    .usage(PropagationResource::FixedPointQueueOperations)
                    < 4096
            );
        }
    }

    #[test]
    fn ea3e_b_040_witness_free_recursive_scc_remains_nonpositive() {
        let transaction = EndpointPropagationTransaction::production(
            recursive_ready(true),
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        assert!(transaction.support.edges.is_empty());
        assert!(transaction.proofs.is_empty());
    }

    #[test]
    fn ea3e_b_041_option_some_nonreturn_does_not_eliminate_none() {
        let transaction = fixture_no_continuation_at(
            super::super::super::recursive_tests::resolve_ea3d_fixture(
                super::super::super::recursive_tests::materialized_ea3d_traversal_program(
                    PrimitiveId::OptionMap,
                ),
            )
            .unwrap(),
            |topology| {
                topology.controls[0]
                    .ordered_outcomes
                    .iter()
                    .copied()
                    .find(|coordinate| {
                        matches!(
                            topology.coordinates[coordinate.index()].local,
                            PropagatedLocalAnchor::ControlOutcome {
                                outcome: StableControlOutcomeKind::OptionSomeCallback,
                                ..
                            }
                        )
                    })
                    .unwrap()
            },
        );
        let control = &transaction.topology.controls[0];
        assert_eq!(
            transaction.facts.records[control.equation.index()].continuation,
            PropagatedContinuation::MayContinue
        );
    }

    #[test]
    fn ea3e_b_042_vector_callback_nonreturn_preserves_exhausted_success() {
        let ready = super::super::super::recursive_tests::resolve_ea3d_fixture(
            super::super::super::recursive_tests::materialized_ea3d_traversal_program(
                PrimitiveId::VectorMap,
            ),
        )
        .unwrap();
        let transaction = fixture_no_continuation_at(ready, |topology| {
            topology.controls[0]
                .ordered_outcomes
                .iter()
                .copied()
                .find(|coordinate| {
                    matches!(
                        topology.coordinates[coordinate.index()].local,
                        PropagatedLocalAnchor::ControlOutcome {
                            outcome: StableControlOutcomeKind::VectorCallbackNonreturn,
                            ..
                        }
                    )
                })
                .unwrap()
        });
        let control = &transaction.topology.controls[0];
        assert_eq!(
            transaction.facts.records[control.equation.index()].continuation,
            PropagatedContinuation::MayContinue
        );
        assert!(control.ordered_outcomes.iter().any(|coordinate| matches!(
            topology_local(&transaction, *coordinate),
            PropagatedLocalAnchor::ControlOutcome {
                outcome: StableControlOutcomeKind::VectorExhaustedSuccess,
                ..
            }
        )));
    }

    #[test]
    fn ea3e_b_043_vector_allocation_failure_remains_recoverable() {
        let transaction = control_transaction(PrimitiveId::VectorMap);
        assert!(transaction.refined.definitions.iter().any(|definition| {
            definition
                .may_failure
                .known_cases
                .contains(&RecoverableFailureIdentity::AllocationFailure)
        }));
    }

    #[test]
    fn ea3e_b_044_vector_publication_route_remains_normal() {
        let transaction = control_transaction(PrimitiveId::VectorMap);
        let publication = transaction.topology.controls[0]
            .ordered_outcomes
            .iter()
            .copied()
            .find(|coordinate| {
                matches!(
                    topology_local(&transaction, *coordinate),
                    PropagatedLocalAnchor::ControlOutcome {
                        outcome: StableControlOutcomeKind::VectorPublication,
                        ..
                    }
                )
            })
            .unwrap();
        assert_eq!(
            transaction.outcomes.records[publication.index()]
                .ordered_outcomes
                .as_ref(),
            [PropagatedEndpointOutcome::NormalReturn]
        );
    }

    #[test]
    fn ea3e_b_045_iterate_step_nonreturn_does_not_eliminate_left_exit() {
        let ready = super::super::super::recursive_tests::resolve_ea3d_fixture(
            super::super::super::recursive_tests::materialized_ea3d_iterate_program(false),
        )
        .unwrap();
        let transaction = fixture_no_continuation_at(ready, |topology| {
            topology.controls[0]
                .ordered_outcomes
                .iter()
                .copied()
                .find(|coordinate| {
                    matches!(
                        topology.coordinates[coordinate.index()].local,
                        PropagatedLocalAnchor::ControlOutcome {
                            outcome: StableControlOutcomeKind::IterateStep,
                            ..
                        }
                    )
                })
                .unwrap()
        });
        assert_eq!(
            transaction.facts.records[transaction.topology.controls[0].equation.index()]
                .continuation,
            PropagatedContinuation::MayContinue
        );
        let control = &transaction.topology.controls[0];
        let step = iterate_step_coordinate(&transaction, control);
        assert_eq!(
            transaction.facts.records[step.index()].reachability,
            PropagatedReachability::MayExecute
        );
        let step_outcome = control
            .ordered_outcomes
            .iter()
            .copied()
            .find(|coordinate| {
                matches!(
                    topology_local(&transaction, *coordinate),
                    PropagatedLocalAnchor::ControlOutcome {
                        outcome: StableControlOutcomeKind::IterateStep,
                        ..
                    }
                )
            })
            .unwrap();
        assert_ne!(step, step_outcome);
        assert!(matches!(
            transaction.facts.records[step_outcome.index()].continuation,
            PropagatedContinuation::ProvenNoContinuation(_)
        ));
    }

    #[test]
    fn ea3e_b_046_iterate_left_exit_is_explicit_and_normal() {
        let source = super::super::super::recursive_tests::materialized_ea3d_iterate_program(false);
        let ready = super::super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap();
        let transaction = EndpointPropagationTransaction::production(
            ready,
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        let left = transaction.topology.controls[0]
            .ordered_outcomes
            .iter()
            .copied()
            .find(|coordinate| {
                matches!(
                    topology_local(&transaction, *coordinate),
                    PropagatedLocalAnchor::ControlOutcome {
                        outcome: StableControlOutcomeKind::IterateLeftExit,
                        ..
                    }
                )
            })
            .unwrap();
        assert_eq!(
            transaction.outcomes.records[left.index()]
                .ordered_outcomes
                .as_ref(),
            [PropagatedEndpointOutcome::NormalReturn]
        );
    }

    #[test]
    fn ea3e_b_047_shared_control_occurrences_keep_distinct_paths() {
        let source = super::super::super::recursive_tests::materialized_ea3d_iterate_program(true);
        let ready = super::super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap();
        let transaction = EndpointPropagationTransaction::production(
            ready,
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        assert_eq!(transaction.topology.controls.len(), 2);
        let left = transaction.topology.controls[0].equation;
        let right = transaction.topology.controls[1].equation;
        assert_ne!(
            transaction.topology.coordinates[left.index()].stable,
            transaction.topology.coordinates[right.index()].stable
        );
        let expression_paths = transaction
            .topology
            .coordinates
            .iter()
            .filter_map(|coordinate| match &coordinate.local {
                PropagatedLocalAnchor::Expression { access_path, .. } => Some(access_path),
                _ => None,
            })
            .collect::<BTreeSet<_>>();
        assert!(expression_paths.len() >= 3);
    }

    #[test]
    fn ei67_iterate_step_entry_follows_exact_control_occurrence() {
        let ready = super::super::super::recursive_tests::resolve_ea3d_fixture(
            super::super::super::recursive_tests::materialized_ea3d_iterate_program(false),
        )
        .unwrap();
        let transaction = EndpointPropagationTransaction::production(
            ready,
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        let control = transaction
            .topology
            .controls
            .iter()
            .find(|control| control.kind == ResolvedControlKind::Iterate)
            .unwrap();
        let entry = control.expression.unwrap();
        let step = iterate_step_coordinate(&transaction, control);
        assert_eq!(
            transaction
                .topology
                .predecessors
                .iter()
                .filter(|edge| {
                    edge.predecessor == entry
                        && edge.successor == step
                        && !edge.requires_continuation
                })
                .count(),
            1
        );
        assert_eq!(
            transaction.facts.records[step.index()].reachability,
            PropagatedReachability::MayExecute
        );
        let step_outcome = control
            .ordered_outcomes
            .iter()
            .copied()
            .find(|coordinate| {
                matches!(
                    topology_local(&transaction, *coordinate),
                    PropagatedLocalAnchor::ControlOutcome {
                        outcome: StableControlOutcomeKind::IterateStep,
                        ..
                    }
                )
            })
            .unwrap();
        assert_ne!(step, step_outcome);
    }

    #[test]
    fn ei67_shared_iterate_steps_follow_distinct_reachable_paths() {
        let transaction = EndpointPropagationTransaction::fixture(
            shared_iterate_choice_ready(),
            PropagationBudgets::default(),
            |topology| {
                let choice = topology
                    .choices
                    .iter()
                    .find(|choice| {
                        choice.ordered_bodies.len() == 2
                            && choice.ordered_bodies.iter().all(|body| {
                                topology.controls.iter().any(|control| {
                                    control.kind == ResolvedControlKind::Iterate
                                        && control.expression == Some(*body)
                                })
                            })
                    })
                    .unwrap();
                vec![unreachable_key(
                    &topology.coordinates[choice.ordered_arms[1].index()].stable,
                )]
            },
        )
        .unwrap();
        let choice = transaction
            .topology
            .choices
            .iter()
            .find(|choice| {
                choice.ordered_bodies.len() == 2
                    && choice.ordered_bodies.iter().all(|body| {
                        transaction.topology.controls.iter().any(|control| {
                            control.kind == ResolvedControlKind::Iterate
                                && control.expression == Some(*body)
                        })
                    })
            })
            .unwrap();
        let controls = choice
            .ordered_bodies
            .iter()
            .map(|body| {
                transaction
                    .topology
                    .controls
                    .iter()
                    .find(|control| control.expression == Some(*body))
                    .unwrap()
            })
            .collect::<Vec<_>>();
        let left_step = iterate_step_coordinate(&transaction, controls[0]);
        let right_step = iterate_step_coordinate(&transaction, controls[1]);
        assert_ne!(
            transaction.topology.coordinates[left_step.index()].stable,
            transaction.topology.coordinates[right_step.index()].stable
        );
        assert!(transaction.topology.predecessors.iter().any(|edge| {
            edge.predecessor == choice.ordered_bodies[0]
                && edge.successor == left_step
                && !edge.requires_continuation
        }));
        assert!(transaction.topology.predecessors.iter().any(|edge| {
            edge.predecessor == choice.ordered_bodies[1]
                && edge.successor == right_step
                && !edge.requires_continuation
        }));
        assert_eq!(
            transaction.facts.records[left_step.index()].reachability,
            PropagatedReachability::MayExecute
        );
        assert!(matches!(
            transaction.facts.records[right_step.index()].reachability,
            PropagatedReachability::ProvenUnreachable(_)
        ));
        transaction.validate_private(false).unwrap();
    }

    #[test]
    fn ei67_blocked_input_does_not_seed_iterate_step() {
        let transaction = fixture_no_continuation_at(prefixed_iterate_ready(), |topology| {
            topology
                .sequences
                .iter()
                .find(|sequence| {
                    sequence.ordered_children.len() >= 2
                        && topology.controls.iter().any(|control| {
                            control.kind == ResolvedControlKind::Iterate
                                && control.expression == sequence.ordered_children.last().copied()
                        })
                })
                .unwrap()
                .ordered_children[0]
        });
        let control = transaction
            .topology
            .controls
            .iter()
            .find(|control| control.kind == ResolvedControlKind::Iterate)
            .unwrap();
        let step = iterate_step_coordinate(&transaction, control);
        assert!(matches!(
            transaction.facts.records[control.expression.unwrap().index()].reachability,
            PropagatedReachability::ProvenUnreachable(_)
        ));
        assert!(matches!(
            transaction.facts.records[step.index()].reachability,
            PropagatedReachability::ProvenUnreachable(_)
        ));
        transaction.validate_private(false).unwrap();
    }

    #[test]
    fn ei67_iterate_entry_edge_is_charged_once_and_refused_at_boundary() {
        let ready = super::super::super::recursive_tests::resolve_ea3d_fixture(
            super::super::super::recursive_tests::materialized_ea3d_iterate_program(false),
        )
        .unwrap();
        let accepted = EndpointPropagationTransaction::production(
            ready,
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        let edges = accepted.topology.predecessors.len();
        assert_eq!(
            accepted.meter.usage(PropagationResource::PredecessorEdges),
            edges
        );
        assert!(
            accepted
                .meter
                .usage(PropagationResource::FixedPointQueueOperations)
                >= edges
        );
        let ready = super::super::super::recursive_tests::resolve_ea3d_fixture(
            super::super::super::recursive_tests::materialized_ea3d_iterate_program(false),
        )
        .unwrap();
        let result = EndpointPropagationTransaction::production(
            ready,
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default()
                .with_resource_limit(PropagationResource::PredecessorEdges, edges - 1),
        );
        assert!(matches!(
            result,
            Err(EndpointPropagationError::BudgetExceeded {
                resource: PropagationResource::PredecessorEdges,
                budget,
                attempted,
            }) if budget == edges - 1 && attempted == edges
        ));
    }

    #[test]
    fn ea3e_b_048_ordered_failures_preserve_ea3d_causal_order() {
        let transaction = EndpointPropagationTransaction::production(
            checked_sequence_ready(),
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        let source = &transaction
            .base
            .source_binding
            .snapshot
            .definition_summaries[0]
            .1
            .operational;
        assert_eq!(
            transaction.refined.definitions[0].operational.failure,
            source.failure
        );
    }

    #[test]
    fn ea3e_b_049_resource_observations_preserve_control_causal_order() {
        let transaction = control_transaction(PrimitiveId::VectorMap);
        let source = &transaction
            .base
            .source_binding
            .snapshot
            .definition_summaries
            .iter()
            .find(|(_, summary)| {
                summary.definition == transaction.refined.definitions[0].definition
            })
            .unwrap()
            .1
            .operational;
        assert_eq!(
            transaction.refined.definitions[0].operational.resources,
            source.resources
        );
    }

    #[test]
    fn ea3e_b_050_unknown_sources_preserve_contains_unknown() {
        let transaction = open_control_transaction(false);
        assert!(
            transaction
                .refined
                .definitions
                .iter()
                .any(|definition| definition.may_failure.contains_unknown)
        );
    }

    #[test]
    fn ea3e_b_051_reachable_source_requirements_remain_byte_exact() {
        let transaction = open_control_transaction(true);
        assert_eq!(
            transaction
                .base
                .source_binding
                .snapshot
                .pending_bound_obligations
                .as_ref(),
            transaction
                .base
                .source
                .resolved()
                .pending_operational_bound_obligations()
        );
    }

    #[test]
    fn ea3e_b_052_tampered_coordinate_inventory_is_rejected() {
        let mut transaction = production_transaction();
        transaction.topology.coordinates.swap(0, 1);
        assert_eq!(
            transaction.validate_independent(true),
            Err(EndpointPropagationError::TopologyReconstructionMismatch)
        );
    }

    #[test]
    fn ea3e_b_053_tampered_sequence_order_is_rejected() {
        let mut transaction = EndpointPropagationTransaction::production(
            sequence_ready(),
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        transaction.topology.sequences[0]
            .ordered_children
            .swap(0, 1);
        assert_eq!(
            transaction.validate_independent(true),
            Err(EndpointPropagationError::TopologyReconstructionMismatch)
        );
    }

    #[test]
    fn ea3e_b_054_tampered_choice_arm_is_rejected() {
        let mut transaction = EndpointPropagationTransaction::production(
            choice_ready(),
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        transaction.topology.choices[0].ordered_arms.swap(0, 1);
        assert_eq!(
            transaction.validate_independent(true),
            Err(EndpointPropagationError::TopologyReconstructionMismatch)
        );
    }

    #[test]
    fn ea3e_b_055_tampered_invocation_target_is_rejected() {
        let (ready, _) = direct_call_ready();
        let mut transaction = EndpointPropagationTransaction::production(
            ready,
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        transaction.topology.invocations[0].target = InvocationTargetRelation::MaximalUnknown;
        assert_eq!(
            transaction.validate_independent(true),
            Err(EndpointPropagationError::TopologyReconstructionMismatch)
        );
    }

    #[test]
    fn ea3e_b_056_tampered_recursive_member_is_rejected() {
        let mut transaction = EndpointPropagationTransaction::production(
            recursive_ready(false),
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        transaction.topology.invocations[0].target = InvocationTargetRelation::OpenExplicit;
        assert_eq!(
            transaction.validate_independent(true),
            Err(EndpointPropagationError::TopologyReconstructionMismatch)
        );
    }

    #[test]
    fn ea3e_b_057_tampered_control_outcome_is_rejected() {
        let mut transaction = control_transaction(PrimitiveId::VectorMap);
        transaction.topology.controls[0].ordered_outcomes.swap(0, 1);
        assert_eq!(
            transaction.validate_independent(true),
            Err(EndpointPropagationError::TopologyReconstructionMismatch)
        );
    }

    #[test]
    fn ea3e_b_058_fabricated_support_authority_is_rejected() {
        let mut transaction = sequence_fixture_transaction();
        transaction.support.canonical_bytes[0] ^= 1;
        assert_eq!(
            transaction.validate_independent(false),
            Err(EndpointPropagationError::SupportReconstructionMismatch)
        );
    }

    #[test]
    fn ea3e_b_059_tampered_selected_proof_is_rejected() {
        let mut transaction = sequence_fixture_transaction();
        transaction.proofs[0]
            .proof
            .rank
            .complete_canonical_proof_bytes[0] ^= 1;
        assert_eq!(
            transaction.validate_independent(false),
            Err(EndpointPropagationError::ProofReconstructionMismatch)
        );
    }

    #[test]
    fn ea3e_b_060_tampered_endpoint_outcome_is_rejected() {
        let mut transaction = production_transaction();
        transaction.outcomes.records[0].ordered_outcomes =
            Box::new([PropagatedEndpointOutcome::Unknown]);
        assert_eq!(
            transaction.validate_independent(true),
            Err(EndpointPropagationError::OutcomeReconstructionMismatch)
        );
    }

    #[test]
    fn ea3e_b_061_tampered_may_failure_view_is_rejected() {
        let mut transaction = production_transaction();
        transaction.refined.definitions[0]
            .may_failure
            .contains_unknown = true;
        assert_eq!(
            transaction.validate_independent(true),
            Err(EndpointPropagationError::ProjectionReconstructionMismatch)
        );
    }

    #[test]
    fn ea3e_b_062_every_budget_accepts_exact_direct_charge_and_rejects_one_more() {
        for resource in [
            PropagationResource::CoordinateInventory,
            PropagationResource::EndpointCoordinates,
            PropagationResource::PredecessorEdges,
            PropagationResource::SequenceRelations,
            PropagationResource::RegionArmRelations,
            PropagationResource::InvocationRelations,
            PropagationResource::CallableEquationReferences,
            PropagationResource::ControlRelations,
            PropagationResource::FixedPointQueueOperations,
            PropagationResource::FactRefinements,
            PropagationResource::GeneratedSupportHyperedges,
            PropagationResource::PropagationProofWork,
            PropagationResource::EndpointOutcomeConstruction,
            PropagationResource::EffectProjection,
            PropagationResource::FailureProjection,
            PropagationResource::ResourceProjection,
            PropagationResource::TotalityProjection,
            PropagationResource::CompletenessProjection,
            PropagationResource::MayFailureProjection,
            PropagationResource::ReconstructionWork,
        ] {
            let budgets = PropagationBudgets::default().with_resource_limit(resource, 3);
            let mut meter = PropagationBudgetMeter::new(budgets);
            meter.charge(resource, 3).unwrap();
            assert!(
                matches!(meter.charge(resource, 1), Err(EndpointPropagationError::BudgetExceeded { resource: rejected, .. }) if rejected == resource)
            );
        }
        let budgets = PropagationBudgets::default()
            .with_resource_limit(PropagationResource::AggregateWork, 3);
        let mut meter = PropagationBudgetMeter::new(budgets);
        meter
            .charge(PropagationResource::CoordinateInventory, 3)
            .unwrap();
        assert!(matches!(
            meter.charge(PropagationResource::CoordinateInventory, 1),
            Err(EndpointPropagationError::BudgetExceeded {
                resource: PropagationResource::AggregateWork,
                ..
            })
        ));
    }

    #[test]
    fn ea3e_b_063_reconstruction_budget_is_measured_and_enforced() {
        let transaction = production_transaction();
        let exact = transaction.topology.coordinates.len();
        EndpointPropagationTransaction::production(
            production_ready(),
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default()
                .with_resource_limit(PropagationResource::ReconstructionWork, exact),
        )
        .unwrap();
        assert!(matches!(
            EndpointPropagationTransaction::production(
                production_ready(),
                EndpointAnalysisBudgets::default(),
                PropagationBudgets::default()
                    .with_resource_limit(PropagationResource::ReconstructionWork, exact - 1),
            ),
            Err(EndpointPropagationError::BudgetExceeded {
                resource: PropagationResource::ReconstructionWork,
                ..
            })
        ));
    }

    #[test]
    fn ea3e_b_064_canonical_conclusion_support_and_proof_bytes_ignore_local_ids() {
        let left = sequence_fixture_transaction();
        let right = fixture_no_continuation_at(sequence_ready_with_order(true), |topology| {
            topology.sequences[0].ordered_children[0]
        });
        assert_eq!(left.support.canonical_bytes, right.support.canonical_bytes);
        assert_eq!(
            proof_authority_bytes(&left.proofs).unwrap(),
            proof_authority_bytes(&right.proofs).unwrap()
        );
        assert_eq!(
            left.proofs
                .iter()
                .map(|proof| proof.conclusion.canonical_bytes().unwrap())
                .collect::<Vec<_>>(),
            right
                .proofs
                .iter()
                .map(|proof| proof.conclusion.canonical_bytes().unwrap())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn ea3e_b_065_production_profiles_stay_zero_positive_across_topologies() {
        for transaction in [
            production_transaction(),
            control_transaction(PrimitiveId::OptionMap),
            control_transaction(PrimitiveId::VectorMap),
            open_control_transaction(true),
            open_control_transaction(false),
        ] {
            assert_eq!(transaction.profile.kind, EndpointProfileKind::ProductionV1);
            assert_eq!(transaction.witnesses.len(), 0);
            assert!(transaction.support.edges.is_empty());
            assert!(transaction.proofs.is_empty());
            assert_eq!(transaction.pruned_observations, 0);
        }
    }

    #[test]
    fn ea3e_b_066_downstream_modules_do_not_consume_private_b_authority() {
        for source in [
            include_str!("../../pipeline.rs"),
            include_str!("../../ssa_lowerer.rs"),
            include_str!("../../../lir/mod.rs"),
        ] {
            assert!(!source.contains("EndpointPropagationTransaction"));
            assert!(!source.contains("PropagationTopology"));
            assert!(!source.contains("PropagatedFactTable"));
        }
    }

    #[test]
    fn ea3e_b_067_recursive_choice_refines_one_finite_member_without_unfolding() {
        let transaction = EndpointPropagationTransaction::fixture(
            recursive_choice_ready(),
            PropagationBudgets::default(),
            |topology| {
                let terminal = topology.choices[0].ordered_bodies[1];
                let sequence = topology
                    .sequences
                    .iter()
                    .find(|sequence| sequence.sequence == terminal)
                    .unwrap();
                vec![no_continuation_key(
                    &topology.coordinates[sequence.ordered_children[0].index()].stable,
                )]
            },
        )
        .unwrap();

        let choice = &transaction.topology.choices[0];
        let terminal = choice.ordered_bodies[1];
        let sequence = transaction
            .topology
            .sequences
            .iter()
            .find(|sequence| sequence.sequence == terminal)
            .unwrap();
        assert!(matches!(
            transaction.facts.records[choice.ordered_bodies[0].index()].reachability,
            PropagatedReachability::MayExecute
        ));
        assert!(transaction.topology.invocations.iter().any(|invocation| {
            matches!(
                invocation.target,
                InvocationTargetRelation::RecursiveMember(_)
            ) && matches!(
                transaction.facts.records[invocation.expression.index()].reachability,
                PropagatedReachability::MayExecute
            )
        }));
        assert!(matches!(
            transaction.facts.records[sequence.ordered_children[1].index()].reachability,
            PropagatedReachability::ProvenUnreachable(_)
        ));
        assert!(matches!(
            transaction.refined.definitions[0].completeness,
            super::super::super::OperationalProjectionCompleteness::RecursiveEquationBacked {
                ref required_entries,
                ..
            } if !required_entries.is_empty()
        ));
        let before = collect_ordered_failures_iterative(
            &transaction
                .base
                .source_binding
                .snapshot
                .definition_summaries[0]
                .1
                .operational
                .failure
                .ordered_failures,
        );
        let after = collect_ordered_failures_iterative(
            &transaction.refined.definitions[0]
                .operational
                .failure
                .ordered_failures,
        );
        assert!(before.contains(&RecoverableFailureIdentity::IntegerOverflow));
        assert!(!after.contains(&RecoverableFailureIdentity::IntegerOverflow));
        assert!(transaction.topology.coordinates.len() < 256);
        assert!(
            transaction
                .meter
                .usage(PropagationResource::FixedPointQueueOperations)
                < 4096
        );
    }

    #[test]
    fn ea3e_b_068_shared_expression_occurrences_are_path_isolated() {
        let binding = shared_occurrence_binding();
        let mut propagation_meter = PropagationBudgetMeter::new(PropagationBudgets::default());
        let topology = build_topology(&binding, &mut propagation_meter).unwrap();
        let choice = &topology.choices[0];
        let left = &topology.coordinates[choice.ordered_bodies[0].index()];
        let right = &topology.coordinates[choice.ordered_bodies[1].index()];
        let (
            PropagatedLocalAnchor::Expression {
                expression: left_expression,
                access_path: left_path,
            },
            PropagatedLocalAnchor::Expression {
                expression: right_expression,
                access_path: right_path,
            },
        ) = (&left.local, &right.local)
        else {
            panic!("choice bodies must be expression occurrences");
        };
        assert_eq!(left_expression, right_expression);
        assert_ne!(left_path, right_path);
        assert_ne!(left.stable, right.stable);

        let mut endpoint_meter = EndpointBudgetMeter::new(EndpointAnalysisBudgets::default());
        let producer =
            FixtureEndpointProducerIdentity::from_payload(b"ea3e-b.shared-occurrence").unwrap();
        let profile = EndpointSemanticsProfileIdentity::fixture_v1(
            UncheckedFixtureEndpointCapability::for_test(),
            vec![producer],
            &mut endpoint_meter,
        )
        .unwrap();
        let registry = EndpointWitnessRegistry::fixture(
            profile.clone(),
            binding.identity.clone(),
            vec![EndpointWitness {
                conclusion: unreachable_key(&left.stable),
                evidence_origin: EndpointEvidenceOriginIdentity::from_payload(
                    b"ea3e-b.shared-occurrence.origin",
                )
                .unwrap(),
                evidence_bytes: b"ea3e-b.shared-occurrence.evidence"
                    .to_vec()
                    .into_boxed_slice(),
                source: binding.identity.clone(),
                profile_fingerprint: profile.fingerprint,
                profile_bytes: profile.canonical_bytes.clone(),
            }],
            &mut endpoint_meter,
        )
        .unwrap();
        let (facts, support_edges) =
            propagate_facts(&topology, &binding, &registry, &mut propagation_meter).unwrap();
        let support = EndpointSupportHypergraph::seal(
            &profile,
            &binding.identity,
            &registry,
            support_edges,
            &mut endpoint_meter,
        )
        .unwrap();
        let proofs =
            select_propagation_proofs(&facts, &registry, &support, &mut propagation_meter).unwrap();
        assert_eq!(
            facts.records[choice.ordered_bodies[0].index()].reachability,
            PropagatedReachability::ProvenUnreachable(unreachable_key(&left.stable))
        );
        assert_eq!(
            facts.records[choice.ordered_bodies[1].index()].reachability,
            PropagatedReachability::MayExecute
        );
        assert_eq!(
            facts.records[choice.region.index()].continuation,
            PropagatedContinuation::MayContinue
        );
        assert!(
            support
                .edges
                .iter()
                .any(|edge| { edge.conclusion.occurrence_or_region == left.stable })
        );
        assert!(
            support
                .edges
                .iter()
                .all(|edge| { edge.conclusion.occurrence_or_region != right.stable })
        );
        assert!(
            proofs
                .iter()
                .any(|proof| { proof.conclusion.occurrence_or_region == left.stable })
        );
        assert!(
            proofs
                .iter()
                .all(|proof| { proof.conclusion.occurrence_or_region != right.stable })
        );

        let mut tampered = facts.clone();
        tampered.records.swap(
            choice.ordered_bodies[0].index(),
            choice.ordered_bodies[1].index(),
        );
        let mut reconstruction_meter = PropagationBudgetMeter::new(PropagationBudgets::default());
        let rebuilt_topology = build_topology(&binding, &mut reconstruction_meter).unwrap();
        let (rebuilt_facts, _) = propagate_facts(
            &rebuilt_topology,
            &binding,
            &registry,
            &mut reconstruction_meter,
        )
        .unwrap();
        assert_eq!(rebuilt_topology, topology);
        assert_eq!(
            validate_reconstructed_facts(&tampered, &rebuilt_facts),
            Err(EndpointPropagationError::FactReconstructionMismatch)
        );
    }

    #[test]
    fn ea3e_b_069_full_production_identity_matrix_is_zero_positive_and_exact() {
        let (direct, _) = direct_call_ready();
        let iterate = super::super::super::recursive_tests::resolve_ea3d_fixture(
            super::super::super::recursive_tests::materialized_ea3d_iterate_program(false),
        )
        .unwrap();
        let transactions = [
            EndpointPropagationTransaction::production(
                direct,
                EndpointAnalysisBudgets::default(),
                PropagationBudgets::default(),
            )
            .unwrap(),
            EndpointPropagationTransaction::production(
                recursive_ready(false),
                EndpointAnalysisBudgets::default(),
                PropagationBudgets::default(),
            )
            .unwrap(),
            EndpointPropagationTransaction::production(
                recursive_ready(true),
                EndpointAnalysisBudgets::default(),
                PropagationBudgets::default(),
            )
            .unwrap(),
            control_transaction(PrimitiveId::OptionMap),
            control_transaction(PrimitiveId::VectorMap),
            EndpointPropagationTransaction::production(
                iterate,
                EndpointAnalysisBudgets::default(),
                PropagationBudgets::default(),
            )
            .unwrap(),
            nested_iterate_transaction(),
            open_control_transaction(true),
            open_control_transaction(false),
            known_candidate_transaction(),
            open_control_transaction(true),
        ];
        let carrier_names = [
            "control-free-direct-call",
            "direct-recursion",
            "mutual-recursion",
            "option-map",
            "vector-map",
            "iterate",
            "nested-traversal-inside-iterate",
            "open-explicit",
            "maximal-unknown",
            "known-candidate-conformance",
            "open-protocol-provenance",
        ];
        for (carrier, transaction) in carrier_names.iter().zip(&transactions) {
            assert_production_matrix_case(transaction);
            let reachability =
                transaction
                    .facts
                    .records
                    .iter()
                    .fold([0usize; 3], |mut counts, record| {
                        counts[match record.reachability {
                            PropagatedReachability::Unknown => 0,
                            PropagatedReachability::MayExecute => 1,
                            PropagatedReachability::ProvenUnreachable(_) => 2,
                        }] += 1;
                        counts
                    });
            let continuation =
                transaction
                    .facts
                    .records
                    .iter()
                    .fold([0usize; 3], |mut counts, record| {
                        counts[match record.continuation {
                            PropagatedContinuation::Unknown => 0,
                            PropagatedContinuation::MayContinue => 1,
                            PropagatedContinuation::ProvenNoContinuation(_) => 2,
                        }] += 1;
                        counts
                    });
            eprintln!(
                "EA-3E-B matrix {carrier}: coordinates={}, reachability(unknown/may/proven)={reachability:?}, continuation(unknown/may/proven)={continuation:?}",
                transaction.topology.coordinates.len()
            );
        }
        assert!(transactions[9]
            .base
            .source
            .resolved()
            .pending_operational_bound_obligations()
            .iter()
            .any(|obligation| matches!(
                obligation,
                super::super::super::PendingOperationalBoundObligation::KnownCandidateConformance { .. }
            )));
        assert!(transactions[10]
            .base
            .source
            .resolved()
            .pending_operational_bound_obligations()
            .iter()
            .any(|obligation| matches!(
                obligation,
                super::super::super::PendingOperationalBoundObligation::OpenProtocolProvenance { .. }
            )));
    }

    #[test]
    fn ea3e_b_070_coordinate_kind_and_payload_framing_are_domain_separated() {
        let transaction = production_transaction();
        let binding = &transaction.base.source_binding;
        let expression = propagated_coordinate(
            binding,
            PropagatedCoordinateKind::ExpressionOccurrence,
            b"same-payload",
        )
        .unwrap();
        let invocation = propagated_coordinate(
            binding,
            PropagatedCoordinateKind::Invocation,
            b"same-payload",
        )
        .unwrap();
        let shorter = propagated_coordinate(
            binding,
            PropagatedCoordinateKind::ExpressionOccurrence,
            b"same",
        )
        .unwrap();
        assert_ne!(
            expression.to_canonical_bytes(),
            invocation.to_canonical_bytes()
        );
        assert_ne!(
            expression.to_canonical_bytes(),
            shorter.to_canonical_bytes()
        );
    }

    #[test]
    fn prefix_cache_independent_rebuild_reads_no_memo() {
        let transaction = production_transaction();
        let binding = &transaction.base.source_binding;
        {
            let mut entries = binding.coordinate_prefix_cache.entries.lock().unwrap();
            assert!(!entries.is_empty());
            for entry in entries.iter_mut() {
                entry.state.lanes[0] ^= 1;
            }
        }
        // Control: a build that reads the damaged memo no longer matches.
        let mut meter = PropagationBudgetMeter::new(transaction.meter.budgets);
        assert!(build_topology(binding, &mut meter).unwrap() != transaction.topology);
        assert_eq!(transaction.validate_independent(true), Ok(()));
    }

    fn topology_local(
        transaction: &EndpointPropagationTransaction,
        coordinate: PropagatedCoordinateId,
    ) -> &PropagatedLocalAnchor {
        &transaction.topology.coordinates[coordinate.index()].local
    }
}
