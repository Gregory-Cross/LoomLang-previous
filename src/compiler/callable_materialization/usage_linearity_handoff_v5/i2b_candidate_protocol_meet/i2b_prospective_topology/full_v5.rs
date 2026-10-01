//! Borrowed full I3-D V5 records. This file is included below `comparison`.
//! Identity digests only locate checked retained records; they never enter a
//! semantic key or value. A gap records an operand whose cross-version grammar
//! has not yet been established.
use super::*;
use crate::compiler::effect_audit::{
    OperationalComposition, OperationalSccFingerprint, OperationalSummary, OrderedFailureExpr,
    ResourceObservation, ResourceObservationExpr, SemanticEffectExpr, Totality,
};
use crate::compiler::effect_structure::{OperationalArmIdentity, StructuralRegionKind};
use crate::pcg::callable_signature::{
    CallableEntrySignature, EffectSignature, OwnershipConvention, SemanticObject,
};
use crate::pcg::ids::{CallableEntrySignatureId, SemanticObjectId};
use c::Source as _;
use c::full::{self, Channel, Encoder, Projection};
use std::mem::size_of;
#[path = "requirements_v5.rs"]
mod requirements_v5;

#[derive(Clone, Copy)]
enum EquationTask {
    Node(usize),
    Local(usize),
    StructuralChoice {
        row: usize,
        first: usize,
    },
    StructuralArm {
        row: usize,
        child: usize,
        arm: OperationalArmIdentity,
    },
    Call(usize),
    CandidateArm {
        row: usize,
        target: usize,
    },
}
#[derive(Clone, Copy)]
enum TypeTask {
    Enter(SemanticObjectId),
    Leave(SemanticObjectId),
}

fn observation(value: ResourceObservation, out: &mut Encoder, m: &mut c::Meter) -> c::Result<()> {
    m.read::<ResourceObservation>()?;
    match value {
        ResourceObservation::CallableEnvironmentConstruction { capture_count } => {
            out.tag(1, m)?;
            out.u64(u64::from(capture_count), m)
        }
        ResourceObservation::VectorDestinationAllocationAttempt => out.tag(2, m),
        ResourceObservation::AllocationFailure => out.tag(3, m),
        ResourceObservation::ResultPublication => out.tag(4, m),
        ResourceObservation::InitializedPrefixRollback => out.tag(5, m),
    }
}
fn optional_observation(
    value: Option<ResourceObservation>,
    out: &mut Encoder,
    m: &mut c::Meter,
) -> c::Result<()> {
    m.read::<Option<ResourceObservation>>()?;
    out.bool(value.is_some(), m)?;
    if let Some(value) = value {
        observation(value, out, m)?;
    }
    Ok(())
}

struct Occurrence<'a> {
    owner: &'a [u8],
    path_len: usize,
    path_bytes: &'a [u8],
    kind: u8,
    role: u8,
    arm: Option<u32>,
}
fn occurrence<'a>(bytes: &'a [u8], m: &mut c::Meter) -> c::Result<Occurrence<'a>> {
    let mut cursor = full::Cursor::new(bytes);
    let owner = cursor.framed(m)?;
    let (path_len, path_bytes) = cursor.path(m)?;
    let kind = cursor.byte(m)?;
    let role = cursor.byte(m)?;
    let arm = match cursor.byte(m)? {
        0 => None,
        1 => Some(cursor.u32(m)?),
        _ => return Err(c::Error::DifferentUniverse("V5 occurrence arm flag")),
    };
    cursor.end(m)?;
    Ok(Occurrence {
        owner,
        path_len,
        path_bytes,
        kind,
        role,
        arm,
    })
}
fn path_bytes_equal(path: &[u16], n: usize, raw: &[u8], m: &mut c::Meter) -> c::Result<bool> {
    if path.len() != n || raw.len() != n.checked_mul(2).ok_or(c::Error::Overflow)? {
        return Ok(false);
    }
    m.charge(
        c::Resource::ComparedBytes,
        raw.len().checked_mul(2).ok_or(c::Error::Overflow)?,
    )?;
    Ok(path
        .iter()
        .zip(raw.chunks_exact(2))
        .all(|(a, b)| a.to_le_bytes() == [b[0], b[1]]))
}
fn paths_equal(a: &[u16], b: &[u16], m: &mut c::Meter) -> c::Result<bool> {
    m.charge(
        c::Resource::ComparedBytes,
        a.len()
            .checked_add(b.len())
            .and_then(|n| n.checked_mul(2))
            .ok_or(c::Error::Overflow)?,
    )?;
    Ok(a == b)
}

fn retained_equal(a: &[u8], b: &[u8], m: &mut c::Meter) -> c::Result<bool> {
    m.charge(
        c::Resource::SourceBytes,
        a.len().checked_add(b.len()).ok_or(c::Error::Overflow)?,
    )?;
    m.bytes_equal(a, b)
}

fn empty_intrinsic(summary: &OperationalSummary) -> bool {
    matches!(summary.effects, SemanticEffectExpr::Empty)
        && matches!(summary.failure.ordered_failures, OrderedFailureExpr::Empty)
        && summary.failure.totality == Totality::ProvenTotal
        && matches!(summary.resources, ResourceObservationExpr::Empty)
}

fn composition_tag(value: OperationalComposition) -> u8 {
    match value {
        OperationalComposition::Leaf => 1,
        OperationalComposition::InnerThenOuter => 2,
        OperationalComposition::LeftThenRight => 3,
        OperationalComposition::SelectedBranch => 4,
        OperationalComposition::ConditionThenSelectedBranch => 5,
        OperationalComposition::TransparentChild => 6,
        OperationalComposition::EvaluateClosureAndArgumentsThenIndirectCall => 7,
        OperationalComposition::EvaluateArgumentsThenDirectCall => 8,
        OperationalComposition::CallableConstruction => 9,
        OperationalComposition::RecursiveCallableConstruction => 10,
        OperationalComposition::TailCall => 11,
        OperationalComposition::RepeatStep => 12,
        OperationalComposition::OptionTraversal => 13,
        OperationalComposition::VectorTraversal => 14,
        OperationalComposition::OwnershipBookkeeping => 15,
    }
}

fn region_tag(value: StructuralRegionKind) -> u8 {
    match value {
        StructuralRegionKind::Case => 1,
        StructuralRegionKind::Decision => 2,
        StructuralRegionKind::OptionTraversal => 3,
        StructuralRegionKind::VectorTraversal => 4,
    }
}

fn arm_tag(value: OperationalArmIdentity) -> u8 {
    match value {
        OperationalArmIdentity::CaseLeft => 1,
        OperationalArmIdentity::CaseRight => 2,
        OperationalArmIdentity::DecisionTrue => 3,
        OperationalArmIdentity::DecisionFalse => 4,
        OperationalArmIdentity::OptionNone => 5,
        OperationalArmIdentity::OptionSome => 6,
    }
}

fn encode_local(
    row: &Record,
    out: &mut Encoder,
    m: &mut c::Meter,
    scc: &mut impl FnMut(OperationalSccFingerprint, &mut Encoder, &mut c::Meter) -> c::Result<()>,
) -> c::Result<()> {
    m.read::<crate::compiler::effect_audit::LocalOperationalFacts>()?;
    out.tag(0, m)?;
    out.tag(composition_tag(row.facts.composition), m)?;
    let summary = &row.facts.intrinsic;
    full::effects(&summary.effects, out, m, &mut *scc)?;
    full::failures(&summary.failure.ordered_failures, out, m, &mut *scc)?;
    full::resources(&summary.resources, out, m, &mut *scc)?;
    full::totality(summary.failure.totality, out, m)
}

fn sort_bytes(items: &mut Vec<&[u8]>, m: &mut c::Meter) -> c::Result<()> {
    for i in 1..items.len() {
        let mut j = i;
        while j > 0 && full::cmp(items[j - 1], items[j], m)?.is_gt() {
            m.charge(c::Resource::Records, 2 * size_of::<&[u8]>())?;
            items.swap(j - 1, j);
            j -= 1;
        }
    }
    for pair in items.windows(2) {
        if full::cmp(pair[0], pair[1], m)?.is_eq() {
            return Err(c::Error::Duplicate("V5 SCC member owner"));
        }
    }
    Ok(())
}

fn write_member_owners(
    members: &[usize],
    owners: &[StableCallableOwnerDefinitionIdentityV5],
    out: &mut Encoder,
    m: &mut c::Meter,
) -> c::Result<()> {
    let mut sorted = Vec::new();
    for &index in members {
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<StableCallableOwnerDefinitionIdentityV5>()?;
        let owner = owners.get(index).ok_or(c::Error::Missing("V5 SCC owner"))?;
        full::push(&mut sorted, owner.canonical_bytes(), m)?;
    }
    sort_bytes(&mut sorted, m)?;
    out.count(sorted.len(), m)?;
    for owner in sorted {
        out.bytes(owner, m)?;
    }
    Ok(())
}

fn call_kind(tag: u8) -> c::Result<u8> {
    match tag {
        1 | 2 => Ok(1), // direct definition
        3 | 4 => Ok(2), // current recursive callable
        5 => Ok(3),     // ordinary indirect
        6 => Ok(4),     // Option callback
        7 => Ok(5),     // Vector callback
        _ => Err(c::Error::DifferentUniverse("V5 call kind")),
    }
}

fn edge_kind(kind: kernel::EdgeKind) -> u8 {
    match kind {
        kernel::EdgeKind::DirectStaticCall => 1,
        kernel::EdgeKind::RecursiveCurrentCall => 2,
        kernel::EdgeKind::ClosedIndirectCandidateArm => 3,
        kernel::EdgeKind::DefinitionToControlOccurrence => 4,
        kernel::EdgeKind::OptionMapCallbackCandidate => 5,
        kernel::EdgeKind::VectorMapCallbackCandidate => 6,
        kernel::EdgeKind::IterateStepRelation => 7,
        kernel::EdgeKind::IterateRecurrenceBackedge => 8,
        kernel::EdgeKind::NestedControlRelation => 9,
        kernel::EdgeKind::CallableMemberRequirement => 10,
        kernel::EdgeKind::ControlEquationRequirement => 11,
        kernel::EdgeKind::OpenExplicitProtocolTerminal => 12,
        kernel::EdgeKind::MaximalUnknownProtocolTerminal => 13,
    }
}

fn completeness(value: kernel::Completeness, out: &mut Encoder, m: &mut c::Meter) -> c::Result<()> {
    match value {
        kernel::Completeness::ExactAcyclic => {
            out.tag(1, m)?;
            out.bool(false, m)
        }
        kernel::Completeness::ComponentBacked { unknown } => {
            out.tag(2, m)?;
            out.bool(unknown, m)
        }
        kernel::Completeness::ConservativeUnknown => {
            out.tag(3, m)?;
            out.bool(true, m)
        }
    }
}

impl V5View<'_> {
    fn validate_scc_reference(
        &self,
        source_component: usize,
        source_owner: &[u8],
        occurrence: &StableLanguageCallOccurrenceIdentityV5,
        kind: CallableLanguageCallSiteKindV5,
        arm: Option<u32>,
        target_owner: &[u8],
        internal: bool,
        seen: &mut Vec<(usize, usize, usize)>,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let ea2 = &self
            .owner
            .predecessor
            .predecessor
            .predecessor
            .predecessor
            .predecessor;
        let resolved = &self.owner.predecessor.predecessor.predecessor.predecessor;
        let prepared = &ea2.preparation.inputs.predecessor;
        let witness = &prepared.candidate.behavior_witness;
        let mut call_index = None;
        for (index, call) in witness.occurrences.iter().enumerate() {
            m.read::<BehaviorCallOccurrenceV1>()?;
            if !retained_equal(
                call.source_identity.canonical_bytes(),
                occurrence.canonical_bytes(),
                m,
            )? {
                continue;
            }
            m.charge(
                c::Resource::ComparedBytes,
                2 * size_of::<CallableLanguageCallSiteKindV5>(),
            )?;
            if call.kind != kind
                || !retained_equal(call.source_owner.canonical_bytes(), source_owner, m)?
                || call_index.replace(index).is_some()
            {
                return Err(c::Error::DifferentUniverse("V5 SCC reference occurrence"));
            }
        }
        let call_index = call_index.ok_or(c::Error::Missing("V5 SCC reference occurrence"))?;
        let mut matched = None;
        for (d, definition) in ea2.definitions.iter().enumerate() {
            m.read::<Definition>()?;
            if !retained_equal(&definition.owner, source_owner, m)? {
                continue;
            }
            for (r, row) in definition.records.iter().enumerate() {
                m.read::<Record>()?;
                let Symbolic::Call {
                    occurrence: row_call,
                    ..
                } = row.symbolic
                else {
                    continue;
                };
                m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
                if row_call != call_index {
                    continue;
                }
                m.charge(c::Resource::Lookups, 3)?;
                m.read::<ResolvedDefinition>()?;
                m.read::<Row>()?;
                m.read::<BehaviorCallOccurrenceV1>()?;
                let resolved_row = resolved
                    .product
                    .definitions
                    .get(d)
                    .and_then(|definition| definition.as_ref())
                    .and_then(|definition| definition.rows.get(r))
                    .and_then(|row| row.as_ref())
                    .ok_or(c::Error::Missing("V5 SCC reference row"))?;
                let call = witness
                    .occurrences
                    .get(call_index)
                    .ok_or(c::Error::Missing("V5 SCC reference typed call"))?;
                m.charge(
                    c::Resource::SourceBytes,
                    row.path
                        .len()
                        .checked_add(call.structural_path.len())
                        .and_then(|n| n.checked_mul(size_of::<u16>()))
                        .ok_or(c::Error::Overflow)?,
                )?;
                if !paths_equal(&row.path, &call.structural_path, m)? {
                    return Err(c::Error::DifferentUniverse("V5 SCC reference call path"));
                }
                for (t, target) in resolved_row.targets.iter().enumerate() {
                    m.read::<Target>()?;
                    let Target::Body {
                        definition: callee,
                        entry,
                        recursive,
                        arm: target_arm,
                    } = target
                    else {
                        continue;
                    };
                    m.charge(
                        c::Resource::ComparedBytes,
                        2 * size_of::<Option<u32>>()
                            + 2 * size_of::<bool>()
                            + 2 * size_of::<usize>(),
                    )?;
                    if *target_arm != arm
                        || *recursive != internal
                        || (entry.component == source_component) != internal
                    {
                        continue;
                    }
                    m.charge(c::Resource::Lookups, 4)?;
                    m.read::<Definition>()?;
                    let callee_owner = &ea2
                        .definitions
                        .get(*callee)
                        .ok_or(c::Error::Missing("V5 SCC reference callee"))?
                        .owner;
                    m.read::<records::Local>()?;
                    let component = prepared
                        .operational
                        .records
                        .get(entry.component)
                        .ok_or(c::Error::Missing("V5 SCC reference target component"))?;
                    m.read::<usize>()?;
                    let member = *component
                        .members
                        .get(entry.member)
                        .ok_or(c::Error::Missing("V5 SCC reference target member"))?;
                    m.read::<StableCallableOwnerDefinitionIdentityV5>()?;
                    let member_owner = witness
                        .owners
                        .get(member)
                        .ok_or(c::Error::Missing("V5 SCC reference target member owner"))?;
                    if !retained_equal(callee_owner, target_owner, m)?
                        || !retained_equal(member_owner.canonical_bytes(), target_owner, m)?
                    {
                        continue;
                    }
                    if matched.replace((d, r, t)).is_some() {
                        return Err(c::Error::Duplicate("V5 SCC reference target"));
                    }
                }
            }
        }
        let point = matched.ok_or(c::Error::Missing("V5 SCC reference target"))?;
        m.charge(
            c::Resource::ComparedBytes,
            size_of::<bool>() + size_of::<Option<u32>>(),
        )?;
        if kind.direct() == arm.is_some() {
            return Err(c::Error::DifferentUniverse("V5 SCC reference call class"));
        }
        let mut relation_count = 0usize;
        if let Some(ordinal) = arm {
            for relation in witness.candidate_relations.iter() {
                m.read::<BehaviorCandidateRelationV1>()?;
                m.charge(c::Resource::ComparedBytes, 2 * size_of::<u32>())?;
                if relation.ordinal == ordinal
                    && retained_equal(
                        relation.occurrence.canonical_bytes(),
                        occurrence.canonical_bytes(),
                        m,
                    )?
                    && retained_equal(relation.source_owner.canonical_bytes(), source_owner, m)?
                    && retained_equal(relation.target_owner.canonical_bytes(), target_owner, m)?
                {
                    relation_count = relation_count.checked_add(1).ok_or(c::Error::Overflow)?;
                }
            }
        } else {
            for relation in witness.direct_relations.iter() {
                m.read::<BehaviorDirectRelationV1>()?;
                if retained_equal(
                    relation.occurrence.canonical_bytes(),
                    occurrence.canonical_bytes(),
                    m,
                )? && retained_equal(relation.source_owner.canonical_bytes(), source_owner, m)?
                    && retained_equal(relation.target_owner.canonical_bytes(), target_owner, m)?
                {
                    relation_count = relation_count.checked_add(1).ok_or(c::Error::Overflow)?;
                }
            }
        }
        m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
        if relation_count != 1 {
            return Err(c::Error::DifferentUniverse("V5 SCC reference relation"));
        }
        for prior in seen.iter() {
            m.read::<(usize, usize, usize)>()?;
            m.charge(c::Resource::ComparedBytes, 6 * size_of::<usize>())?;
            if *prior == point {
                return Err(c::Error::Duplicate("V5 SCC reference body"));
            }
        }
        full::push(seen, point, m)
    }

    fn contains_callable_type(&self, root: SemanticObjectId, m: &mut c::Meter) -> c::Result<bool> {
        let ea2 = &self
            .owner
            .predecessor
            .predecessor
            .predecessor
            .predecessor
            .predecessor;
        let module = ea2.preparation.inputs.predecessor.candidate.source.module();
        let mut pending = Vec::new();
        let mut active = Vec::new();
        full::push(&mut pending, TypeTask::Enter(root), m)?;
        while !pending.is_empty() {
            m.charge(c::Resource::Records, size_of::<TypeTask>())?;
            let task = pending
                .pop()
                .ok_or(c::Error::Missing("V5 protocol type task"))?;
            match task {
                TypeTask::Leave(id) => {
                    m.charge(c::Resource::Records, size_of::<SemanticObjectId>())?;
                    if active.pop() != Some(id) {
                        return Err(c::Error::DifferentUniverse("V5 protocol type stack"));
                    }
                }
                TypeTask::Enter(id) => {
                    m.charge(
                        c::Resource::ComparedBytes,
                        active
                            .len()
                            .checked_mul(size_of::<SemanticObjectId>())
                            .ok_or(c::Error::Overflow)?,
                    )?;
                    if active.contains(&id) {
                        return Err(c::Error::DifferentUniverse("V5 cyclic protocol type"));
                    }
                    m.charge(c::Resource::Lookups, 1)?;
                    m.read::<SemanticObject>()?;
                    let object = module
                        .callable_signatures
                        .objects
                        .get(id)
                        .ok_or(c::Error::Missing("V5 protocol type"))?;
                    match object {
                        SemanticObject::Callable(_) => return Ok(true),
                        SemanticObject::Product(fields) | SemanticObject::Sum(fields) => {
                            m.charge(
                                c::Resource::SourceBytes,
                                fields
                                    .len()
                                    .checked_mul(size_of::<SemanticObjectId>())
                                    .ok_or(c::Error::Overflow)?,
                            )?;
                            full::push(&mut active, id, m)?;
                            full::push(&mut pending, TypeTask::Leave(id), m)?;
                            for child in fields.iter().rev() {
                                m.read::<SemanticObjectId>()?;
                                full::push(&mut pending, TypeTask::Enter(*child), m)?;
                            }
                        }
                        SemanticObject::Unit | SemanticObject::I64 | SemanticObject::Bool => (),
                    }
                }
            }
        }
        Ok(false)
    }

    fn typed_protocol(
        &self,
        local: CallableEntrySignatureId,
        out: &mut Encoder,
        m: &mut c::Meter,
    ) -> c::Result<bool> {
        let ea2 = &self
            .owner
            .predecessor
            .predecessor
            .predecessor
            .predecessor
            .predecessor;
        let module = ea2.preparation.inputs.predecessor.candidate.source.module();
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<CallableEntrySignature>()?;
        let signature = module
            .callable_signatures
            .semantic(local)
            .map_err(|_| c::Error::Missing("V5 local protocol signature"))?;
        if self.contains_callable_type(signature.domain, m)?
            || self.contains_callable_type(signature.codomain, m)?
        {
            return Ok(false);
        }
        for id in [signature.domain, signature.codomain] {
            let mut tree = Encoder::new();
            self.semantic_type(id, &mut tree, m)?;
            out.bytes(tree.as_slice(), m)?;
        }
        let ownership = |value: OwnershipConvention| match value {
            OwnershipConvention::Trivial => 1,
            OwnershipConvention::Borrowed => 2,
            OwnershipConvention::Consumed => 3,
            OwnershipConvention::Produced => 4,
        };
        m.read::<OwnershipConvention>()?;
        out.tag(ownership(signature.parameter_ownership), m)?;
        m.read::<OwnershipConvention>()?;
        out.tag(ownership(signature.result_ownership), m)?;
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<EffectSignature>()?;
        match module
            .callable_signatures
            .effects
            .get(signature.effects)
            .ok_or(c::Error::Missing("V5 protocol effect"))?
        {
            EffectSignature::Pure => out.tag(1, m)?,
        }
        Ok(true)
    }

    fn semantic_type(
        &self,
        root: SemanticObjectId,
        out: &mut Encoder,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let ea2 = &self
            .owner
            .predecessor
            .predecessor
            .predecessor
            .predecessor
            .predecessor;
        let candidate = &ea2.preparation.inputs.predecessor.candidate;
        let module = candidate.source.module();
        let protocols = &candidate
            .callable_source
            .core
            .predecessor
            .shadow
            .semantic
            .protocols;
        let mut pending = Vec::new();
        let mut active = Vec::new();
        full::push(&mut pending, TypeTask::Enter(root), m)?;
        while !pending.is_empty() {
            m.charge(c::Resource::Records, size_of::<TypeTask>())?;
            let task = pending
                .pop()
                .ok_or(c::Error::Missing("V5 semantic type task"))?;
            match task {
                TypeTask::Leave(id) => {
                    m.charge(c::Resource::Records, size_of::<SemanticObjectId>())?;
                    if active.pop() != Some(id) {
                        return Err(c::Error::DifferentUniverse("V5 semantic type stack"));
                    }
                }
                TypeTask::Enter(id) => {
                    m.charge(
                        c::Resource::ComparedBytes,
                        active
                            .len()
                            .checked_mul(size_of::<SemanticObjectId>())
                            .ok_or(c::Error::Overflow)?,
                    )?;
                    if active.contains(&id) {
                        return Err(c::Error::DifferentUniverse("V5 cyclic semantic type"));
                    }
                    m.charge(c::Resource::Lookups, 1)?;
                    m.read::<SemanticObject>()?;
                    let object = module
                        .callable_signatures
                        .objects
                        .get(id)
                        .ok_or(c::Error::Missing("V5 semantic type"))?;
                    match object {
                        SemanticObject::Unit => out.tag(1, m)?,
                        SemanticObject::I64 => out.tag(2, m)?,
                        SemanticObject::Bool => out.tag(3, m)?,
                        SemanticObject::Callable(local) => {
                            out.tag(4, m)?;
                            m.charge(
                                c::Resource::Lookups,
                                protocols.len().checked_add(1).ok_or(c::Error::Overflow)?,
                            )?;
                            m.read::<CallableSemanticProtocolIdentity>()?;
                            let protocol = protocols
                                .get(local)
                                .ok_or(c::Error::Missing("V5 callable semantic protocol"))?;
                            out.bytes(protocol.canonical_bytes(), m)?;
                        }
                        SemanticObject::Product(fields) | SemanticObject::Sum(fields) => {
                            out.tag(
                                if matches!(object, SemanticObject::Product(_)) {
                                    5
                                } else {
                                    6
                                },
                                m,
                            )?;
                            out.count(fields.len(), m)?;
                            m.charge(
                                c::Resource::SourceBytes,
                                fields
                                    .len()
                                    .checked_mul(size_of::<SemanticObjectId>())
                                    .ok_or(c::Error::Overflow)?,
                            )?;
                            full::push(&mut active, id, m)?;
                            full::push(&mut pending, TypeTask::Leave(id), m)?;
                            for &child in fields.iter().rev() {
                                full::push(&mut pending, TypeTask::Enter(child), m)?;
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Every completed channel is marked only after its retained population was
    /// visited. The current selected profile has no explicit claims or final
    /// records; both empty populations are checked before being certified.
    pub(crate) fn full_projection(
        &self,
        map: &full::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<Projection> {
        let mut out = Projection::new();
        let b = &self.owner.predecessor;
        let p = &b.projection;
        let endpoint = &b.predecessor.predecessor;
        let resolved = &endpoint.predecessor;
        let ea2 = &resolved.predecessor;
        let prepared = &ea2.preparation.inputs.predecessor;
        let witness = &prepared.candidate.behavior_witness;

        // Definition association is checked in the existing V5 source view.
        for d in 0..self.definition_count(m)? {
            let definition = self.definition(d, m)?;
            let owner = definition
                .stable_owner
                .ok_or(c::Error::Missing("V5 stable owner"))?;
            let mapped = map.owner(definition.historical, m)?;
            if !m.bytes_equal(owner, mapped)? {
                return Err(c::Error::DifferentUniverse("V5 full correspondence"));
            }
            out.add(
                Channel::Definitions,
                full::coordinate(owner, &[], 0, m)?,
                Encoder::new(),
                m,
            )?;
        }
        out.complete(Channel::Definitions);

        // I3-A topology SCCs. The fingerprint is used below only for lookup.
        for record in prepared.operational.records.iter() {
            m.read::<records::Local>()?;
            let mut key = Encoder::new();
            key.tag(1, m)?;
            write_member_owners(&record.members, &witness.owners, &mut key, m)?;
            let mut value = Encoder::new();
            value.tag(if record.rows[3].is_empty() { 1 } else { 2 }, m)?;
            out.add(Channel::Scc, key, value, m)?;
        }

        // The same checked I3-A record resolves RecursiveScc to its actual
        // stable-owner member set, irrespective of V3 component numbering.
        let mut encode_scc =
            |fingerprint: crate::compiler::effect_audit::OperationalSccFingerprint,
             bytes: &mut Encoder,
             meter: &mut c::Meter|
             -> c::Result<()> {
                let mut found = None;
                for record in prepared.operational.records.iter() {
                    meter.read::<records::Local>()?;
                    meter.charge(c::Resource::ComparedBytes, 64)?;
                    if record.record.digest.0 == fingerprint.0 {
                        if found.replace(record).is_some() {
                            return Err(c::Error::Duplicate("V5 operational SCC fingerprint"));
                        }
                    }
                }
                let record = found.ok_or(c::Error::Missing("V5 operational SCC fingerprint"))?;
                write_member_owners(&record.members, &witness.owners, bytes, meter)
            };

        for i in 0..self.vertex_count(m)? {
            let (d, r, kind, cases, unknown) = p.comparison_vertex(i, m)?;
            m.charge(c::Resource::Lookups, 3)?;
            m.read::<Definition>()?;
            m.read::<Record>()?;
            m.read::<RowView>()?;
            let definition = ea2
                .definitions
                .get(d)
                .ok_or(c::Error::Missing("V5 vertex definition"))?;
            let row = definition
                .records
                .get(r)
                .ok_or(c::Error::Missing("V5 vertex row"))?;
            let view = endpoint
                .overlay
                .definitions
                .get(d)
                .and_then(|def| def.rows.get(r))
                .ok_or(c::Error::Missing("V5 endpoint row"))?;
            let role = match kind {
                kernel::VertexKind::Callable => 0,
                kernel::VertexKind::Control => {
                    let resolved_row = resolved
                        .product
                        .definitions
                        .get(d)
                        .and_then(|def| def.as_ref())
                        .and_then(|def| def.rows.get(r))
                        .and_then(|row| row.as_ref())
                        .ok_or(c::Error::Missing("V5 control row"))?;
                    match resolved_row
                        .control
                        .as_ref()
                        .ok_or(c::Error::Missing("V5 control equation"))?
                        .kind()
                    {
                        control::Kind::OptionMap => 1,
                        control::Kind::VectorMap => 2,
                        control::Kind::Iterate => 3,
                    }
                }
            };
            let path = if role == 0 {
                &[][..]
            } else {
                row.path.as_ref()
            };
            let key = full::coordinate(&definition.owner, path, role, m)?;
            let summary = &view.value.summary;
            let mut effects = Encoder::new();
            full::effects(&summary.effects, &mut effects, m, &mut encode_scc)?;
            out.add(
                Channel::Effects,
                full::coordinate(&definition.owner, path, role, m)?,
                effects,
                m,
            )?;
            let mut failures = Encoder::new();
            full::failures(
                &summary.failure.ordered_failures,
                &mut failures,
                m,
                &mut encode_scc,
            )?;
            out.add(
                Channel::OrderedFailures,
                full::coordinate(&definition.owner, path, role, m)?,
                failures,
                m,
            )?;
            let mut resources = Encoder::new();
            full::resources(&summary.resources, &mut resources, m, &mut encode_scc)?;
            out.add(
                Channel::Resources,
                full::coordinate(&definition.owner, path, role, m)?,
                resources,
                m,
            )?;
            let mut totality = Encoder::new();
            full::totality(summary.failure.totality, &mut totality, m)?;
            out.add(
                Channel::Totality,
                full::coordinate(&definition.owner, path, role, m)?,
                totality,
                m,
            )?;
            m.read::<kernel::Vertex<'_>>()?;
            let projected = kernel::Source::vertex(p, i);
            let mut complete = Encoder::new();
            completeness(projected.completeness, &mut complete, m)?;
            out.add(
                Channel::Completeness,
                full::coordinate(&definition.owner, path, role, m)?,
                complete,
                m,
            )?;

            let mut bits = 0u8;
            for &case in cases {
                m.read::<u8>()?;
                if !(1..=4).contains(&case) || bits & (1 << (case - 1)) != 0 {
                    return Err(c::Error::InvalidCases);
                }
                bits |= 1 << (case - 1);
            }
            let mut membership = Encoder::new();
            membership.tag(bits, m)?;
            membership.bool(unknown, m)?;
            out.add(Channel::Membership, key, membership, m)?;
        }
        for channel in [
            Channel::Effects,
            Channel::OrderedFailures,
            Channel::Resources,
            Channel::Totality,
            Channel::Completeness,
            Channel::Membership,
        ] {
            out.complete(channel);
        }

        // Call records use the retained EA-2 symbolic occurrence and checked
        // EA-3 target. Candidate ordinals are routing checks, never key data.
        for (d, definition) in ea2.definitions.iter().enumerate() {
            for (r, row) in definition.records.iter().enumerate() {
                m.read::<Record>()?;
                let Symbolic::Call { occurrence, .. } = row.symbolic else {
                    continue;
                };
                m.charge(c::Resource::Lookups, 2)?;
                m.read::<BehaviorCallOccurrenceV1>()?;
                m.read::<Row>()?;
                let call = witness
                    .occurrences
                    .get(occurrence)
                    .ok_or(c::Error::Missing("V5 call occurrence"))?;
                if !m.bytes_equal(call.source_owner.canonical_bytes(), &definition.owner)? {
                    return Err(c::Error::DifferentUniverse("V5 call source owner"));
                }
                let resolved_row = resolved
                    .product
                    .definitions
                    .get(d)
                    .and_then(|def| def.as_ref())
                    .and_then(|def| def.rows.get(r))
                    .and_then(|row| row.as_ref())
                    .ok_or(c::Error::Missing("V5 call row"))?;
                m.charge(
                    c::Resource::SourceBytes,
                    resolved_row
                        .targets
                        .len()
                        .checked_mul(size_of::<Target>())
                        .ok_or(c::Error::Overflow)?,
                )?;
                m.read::<Row>()?;
                let candidate_count = resolved_row
                    .targets
                    .iter()
                    .filter(|target| matches!(target, Target::Body { arm: Some(_), .. }))
                    .count();
                if candidate_count > 1 {
                    // The summary Choice has no owner labels. It is safe to
                    // compare its retained order unchanged when every arm's
                    // retained projected expression is identical: permutation
                    // then cannot change any of the three ordered channels.
                    // Otherwise keep the association gap; sorting an arbitrary
                    // Choice would erase a genuine ordered-expression change.
                    let mut recursive_component = None;
                    let mut external_summary: Option<Vec<u8>> = None;
                    let mut uniform = true;
                    for target in resolved_row.targets.iter() {
                        m.read::<Target>()?;
                        let Target::Body {
                            definition: callee,
                            entry,
                            recursive,
                            arm: Some(_),
                        } = target
                        else {
                            uniform = false;
                            continue;
                        };
                        if *recursive {
                            if external_summary.is_some() {
                                uniform = false;
                                continue;
                            }
                            m.charge(c::Resource::Lookups, 4)?;
                            m.read::<records::Local>()?;
                            let component = prepared
                                .operational
                                .records
                                .get(entry.component)
                                .ok_or(c::Error::Missing("V5 candidate recursive component"))?;
                            m.read::<usize>()?;
                            let member = *component
                                .members
                                .get(entry.member)
                                .ok_or(c::Error::Missing("V5 candidate recursive member"))?;
                            m.read::<StableCallableOwnerDefinitionIdentityV5>()?;
                            let retained_owner = witness
                                .owners
                                .get(member)
                                .ok_or(c::Error::Missing("V5 candidate recursive owner"))?;
                            m.read::<Definition>()?;
                            let callee_owner = &ea2
                                .definitions
                                .get(*callee)
                                .ok_or(c::Error::Missing("V5 candidate recursive definition"))?
                                .owner;
                            m.charge(
                                c::Resource::SourceBytes,
                                retained_owner
                                    .canonical_bytes()
                                    .len()
                                    .checked_add(callee_owner.len())
                                    .ok_or(c::Error::Overflow)?,
                            )?;
                            if !m.bytes_equal(retained_owner.canonical_bytes(), callee_owner)? {
                                return Err(c::Error::DifferentUniverse(
                                    "V5 candidate recursive target",
                                ));
                            }
                            if let Some(first) = recursive_component {
                                m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
                                if first != entry.component {
                                    uniform = false;
                                    continue;
                                }
                            } else {
                                recursive_component = Some(entry.component);
                            }
                        } else {
                            if recursive_component.is_some() {
                                uniform = false;
                                continue;
                            }
                            m.charge(c::Resource::Lookups, 3)?;
                            m.read::<ResolvedDefinition>()?;
                            m.read::<Row>()?;
                            m.read::<OperationalSummary>()?;
                            let summary = &resolved
                                .product
                                .definitions
                                .get(*callee)
                                .and_then(|def| def.as_ref())
                                .and_then(|def| def.rows.get(0))
                                .and_then(|row| row.as_ref())
                                .ok_or(c::Error::Missing("V5 candidate root summary"))?
                                .value
                                .summary;
                            let mut encoded = Encoder::new();
                            let mut effects = Encoder::new();
                            full::effects(&summary.effects, &mut effects, m, &mut encode_scc)?;
                            encoded.bytes(effects.as_slice(), m)?;
                            let mut failures = Encoder::new();
                            full::failures(
                                &summary.failure.ordered_failures,
                                &mut failures,
                                m,
                                &mut encode_scc,
                            )?;
                            encoded.bytes(failures.as_slice(), m)?;
                            let mut resources = Encoder::new();
                            full::resources(
                                &summary.resources,
                                &mut resources,
                                m,
                                &mut encode_scc,
                            )?;
                            encoded.bytes(resources.as_slice(), m)?;
                            full::totality(summary.failure.totality, &mut encoded, m)?;
                            if let Some(first) = &external_summary {
                                if !m.bytes_equal(first, encoded.as_slice())? {
                                    uniform = false;
                                    continue;
                                }
                            } else {
                                external_summary = Some(encoded.into_bytes());
                            }
                        }
                    }
                    if !uniform {
                        for channel in [
                            Channel::Effects,
                            Channel::OrderedFailures,
                            Channel::Resources,
                        ] {
                            out.gap(
                                channel,
                                "V5 nonuniform candidate summary arm association",
                                full::coordinate(&definition.owner, &[], 0, m)?,
                                m,
                            )?;
                        }
                    }
                }
                if resolved_row.targets.is_empty() {
                    let mut gap = full::coordinate(&definition.owner, &row.path, 4, m)?;
                    gap.tag(call_kind(call.kind.tag())?, m)?;
                    out.gap(Channel::Calls, "V5 call without a retained target", gap, m)?;
                }
                for target in resolved_row.targets.iter() {
                    m.read::<Target>()?;
                    let mut key = full::coordinate(&definition.owner, &row.path, 4, m)?;
                    key.tag(call_kind(call.kind.tag())?, m)?;
                    key.path(call.callback_component_path.as_deref().unwrap_or(&[]), m)?;
                    match target {
                        Target::Body {
                            definition: callee,
                            arm,
                            ..
                        } => {
                            m.charge(c::Resource::Lookups, 1)?;
                            m.read::<Definition>()?;
                            let owner = &ea2
                                .definitions
                                .get(*callee)
                                .ok_or(c::Error::Missing("V5 target definition"))?
                                .owner;
                            let mut value = Encoder::new();
                            if arm.is_some() {
                                key.bytes(owner, m)?;
                                value.tag(2, m)?;
                            } else {
                                value.tag(1, m)?;
                            }
                            value.bytes(owner, m)?;
                            out.add(Channel::Calls, key, value, m)?;
                        }
                        Target::Open { .. } => {
                            out.gap(Channel::Calls, "unadmitted V5 open call", key, m)?
                        }
                    }
                }
            }
        }
        out.complete(Channel::Calls);

        let emit_invocation = |target: &Target,
                               row: &Record,
                               bytes: &mut Encoder,
                               meter: &mut c::Meter|
         -> c::Result<()> {
            let Target::Body {
                definition: callee,
                entry,
                recursive,
                ..
            } = target
            else {
                return Err(c::Error::DifferentUniverse("V5 open equation target"));
            };
            meter.charge(c::Resource::Lookups, 1)?;
            meter.read::<Definition>()?;
            let target_owner = &ea2
                .definitions
                .get(*callee)
                .ok_or(c::Error::Missing("V5 equation target owner"))?
                .owner;
            bytes.tag(if *recursive { 4 } else { 3 }, meter)?;
            bytes.path(&row.path, meter)?;
            if *recursive {
                meter.charge(c::Resource::Lookups, 2)?;
                meter.read::<records::Local>()?;
                let component = prepared
                    .operational
                    .records
                    .get(entry.component)
                    .ok_or(c::Error::Missing("V5 recursive component"))?;
                meter.read::<usize>()?;
                let member = *component
                    .members
                    .get(entry.member)
                    .ok_or(c::Error::Missing("V5 recursive member"))?;
                meter.read::<StableCallableOwnerDefinitionIdentityV5>()?;
                let owner = witness
                    .owners
                    .get(member)
                    .ok_or(c::Error::Missing("V5 recursive member owner"))?;
                if !meter.bytes_equal(owner.canonical_bytes(), target_owner)? {
                    return Err(c::Error::DifferentUniverse("V5 recursive member target"));
                }
                write_member_owners(&component.members, &witness.owners, bytes, meter)?;
            }
            bytes.bytes(target_owner, meter)
        };
        for (d, definition) in ea2.definitions.iter().enumerate() {
            m.read::<usize>()?;
            if definition.records.is_empty() {
                return Err(c::Error::Missing("V5 callable root row"));
            }
            let mut roots = Vec::new();
            full::push(&mut roots, (0usize, None::<usize>), m)?;
            for r in 0..definition.records.len() {
                m.charge(c::Resource::Lookups, 2)?;
                m.read::<Row>()?;
                let resolved_row = resolved
                    .product
                    .definitions
                    .get(d)
                    .and_then(|def| def.as_ref())
                    .and_then(|def| def.rows.get(r))
                    .and_then(|row| row.as_ref())
                    .ok_or(c::Error::Missing("V5 step equation census"))?;
                if let Some(control::Equation::Iterate { step, .. }) = &resolved_row.control {
                    full::push(&mut roots, (*step, Some(r)), m)?;
                }
            }
            while !roots.is_empty() {
                m.charge(c::Resource::Records, size_of::<(usize, Option<usize>)>())?;
                let (start, control_at) = roots
                    .pop()
                    .ok_or(c::Error::Missing("V5 equation root task"))?;
                let mut bytes = Encoder::new();
                let mut pending = Vec::new();
                full::push(&mut pending, EquationTask::Node(start), m)?;
                while !pending.is_empty() {
                    m.charge(c::Resource::Records, size_of::<EquationTask>())?;
                    let task = pending
                        .pop()
                        .ok_or(c::Error::Missing("V5 equation work item"))?;
                    let row_index = match task {
                        EquationTask::Node(r)
                        | EquationTask::Local(r)
                        | EquationTask::Call(r)
                        | EquationTask::StructuralChoice { row: r, .. }
                        | EquationTask::StructuralArm { row: r, .. }
                        | EquationTask::CandidateArm { row: r, .. } => r,
                    };
                    m.charge(c::Resource::Lookups, 1)?;
                    m.read::<Record>()?;
                    let row = definition
                        .records
                        .get(row_index)
                        .ok_or(c::Error::Missing("V5 equation structural row"))?;
                    match task {
                        EquationTask::Local(_) => {
                            encode_local(row, &mut bytes, m, &mut encode_scc)?
                        }
                        EquationTask::Node(_) => {
                            let prefix = !empty_intrinsic(&row.facts.intrinsic);
                            match row.kind {
                                plan::Kind::Leaf => {
                                    encode_local(row, &mut bytes, m, &mut encode_scc)?
                                }
                                plan::Kind::Seq => {
                                    let n = row
                                        .children
                                        .len()
                                        .checked_add(usize::from(prefix))
                                        .ok_or(c::Error::Overflow)?;
                                    if n != 1 {
                                        bytes.tag(1, m)?;
                                        bytes.count(n, m)?;
                                    }
                                    for link in row.children.iter().rev() {
                                        m.read::<Link>()?;
                                        full::push(
                                            &mut pending,
                                            EquationTask::Node(link.record),
                                            m,
                                        )?;
                                    }
                                    if prefix {
                                        full::push(
                                            &mut pending,
                                            EquationTask::Local(row_index),
                                            m,
                                        )?;
                                    }
                                }
                                plan::Kind::Choice { .. } => {
                                    if row.children.len() != 2 {
                                        return Err(c::Error::DifferentUniverse("V5 choice arity"));
                                    }
                                    if prefix {
                                        bytes.tag(1, m)?;
                                        bytes.count(2, m)?;
                                    }
                                    full::push(
                                        &mut pending,
                                        EquationTask::StructuralChoice {
                                            row: row_index,
                                            first: 0,
                                        },
                                        m,
                                    )?;
                                    if prefix {
                                        full::push(
                                            &mut pending,
                                            EquationTask::Local(row_index),
                                            m,
                                        )?;
                                    }
                                }
                                plan::Kind::Decision { .. } => {
                                    if row.children.len() != 3 {
                                        return Err(c::Error::DifferentUniverse(
                                            "V5 decision arity",
                                        ));
                                    }
                                    bytes.tag(1, m)?;
                                    bytes.count(2 + usize::from(prefix), m)?;
                                    full::push(
                                        &mut pending,
                                        EquationTask::StructuralChoice {
                                            row: row_index,
                                            first: 1,
                                        },
                                        m,
                                    )?;
                                    full::push(
                                        &mut pending,
                                        EquationTask::Node(row.children[0].record),
                                        m,
                                    )?;
                                    if prefix {
                                        full::push(
                                            &mut pending,
                                            EquationTask::Local(row_index),
                                            m,
                                        )?;
                                    }
                                }
                                plan::Kind::Call(_) => {
                                    let n = row
                                        .children
                                        .len()
                                        .checked_add(1)
                                        .and_then(|n| n.checked_add(usize::from(prefix)))
                                        .ok_or(c::Error::Overflow)?;
                                    if n != 1 {
                                        bytes.tag(1, m)?;
                                        bytes.count(n, m)?;
                                    }
                                    full::push(&mut pending, EquationTask::Call(row_index), m)?;
                                    for link in row.children.iter().rev() {
                                        m.read::<Link>()?;
                                        full::push(
                                            &mut pending,
                                            EquationTask::Node(link.record),
                                            m,
                                        )?;
                                    }
                                    if prefix {
                                        full::push(
                                            &mut pending,
                                            EquationTask::Local(row_index),
                                            m,
                                        )?;
                                    }
                                }
                                plan::Kind::Traversal(_) | plan::Kind::Iterate { .. } => {
                                    m.charge(c::Resource::Lookups, 1)?;
                                    m.read::<Row>()?;
                                    let resolved_row = resolved
                                        .product
                                        .definitions
                                        .get(d)
                                        .and_then(|def| def.as_ref())
                                        .and_then(|def| def.rows.get(row_index))
                                        .and_then(|row| row.as_ref())
                                        .ok_or(c::Error::Missing("V5 equation control row"))?;
                                    let equation = resolved_row
                                        .control
                                        .as_ref()
                                        .ok_or(c::Error::Missing("V5 equation control"))?;
                                    let role = match equation.kind() {
                                        control::Kind::OptionMap => 1,
                                        control::Kind::VectorMap => 2,
                                        control::Kind::Iterate => 3,
                                    };
                                    bytes.tag(5, m)?;
                                    bytes.path(&row.path, m)?;
                                    bytes.tag(role, m)?;
                                }
                            }
                        }
                        EquationTask::StructuralChoice { first, .. } => {
                            let (region, arms) = match row.kind {
                                plan::Kind::Choice { region, arms }
                                | plan::Kind::Decision { region, arms } => (region, arms),
                                _ => {
                                    return Err(c::Error::DifferentUniverse(
                                        "V5 structural choice",
                                    ));
                                }
                            };
                            bytes.tag(2, m)?;
                            bytes.tag(region_tag(region), m)?;
                            bytes.path(&row.path, m)?;
                            bytes.count(2, m)?;
                            for offset in (0..2).rev() {
                                m.charge(c::Resource::Lookups, 1)?;
                                m.read::<Link>()?;
                                let link = row
                                    .children
                                    .get(first + offset)
                                    .ok_or(c::Error::Missing("V5 structural arm"))?;
                                full::push(
                                    &mut pending,
                                    EquationTask::StructuralArm {
                                        row: row_index,
                                        child: link.record,
                                        arm: arms[offset],
                                    },
                                    m,
                                )?;
                            }
                        }
                        EquationTask::StructuralArm { child, arm, .. } => {
                            bytes.tag(arm_tag(arm), m)?;
                            full::push(&mut pending, EquationTask::Node(child), m)?;
                        }
                        EquationTask::Call(_) => {
                            m.charge(c::Resource::Lookups, 1)?;
                            m.read::<Row>()?;
                            let resolved_row = resolved
                                .product
                                .definitions
                                .get(d)
                                .and_then(|def| def.as_ref())
                                .and_then(|def| def.rows.get(row_index))
                                .and_then(|row| row.as_ref())
                                .ok_or(c::Error::Missing("V5 equation call row"))?;
                            let targets = &resolved_row.targets;
                            m.read::<usize>()?;
                            if targets.is_empty() {
                                return Err(c::Error::Missing("V5 equation call target"));
                            }
                            m.charge(
                                c::Resource::SourceBytes,
                                targets
                                    .len()
                                    .checked_mul(size_of::<Target>())
                                    .ok_or(c::Error::Overflow)?,
                            )?;
                            let candidate = targets
                                .iter()
                                .any(|target| matches!(target, Target::Body { arm: Some(_), .. }));
                            if candidate {
                                let mut order = Vec::new();
                                for (i, target) in targets.iter().enumerate() {
                                    if !matches!(target, Target::Body { arm: Some(_), .. }) {
                                        return Err(c::Error::DifferentUniverse(
                                            "V5 candidate target",
                                        ));
                                    }
                                    full::push(&mut order, i, m)?;
                                }
                                for i in 1..order.len() {
                                    let mut j = i;
                                    while j > 0 {
                                        let target_owner = |index: usize,
                                        meter: &mut c::Meter| -> c::Result<&[u8]> {
                                        meter.charge(c::Resource::Lookups, 2)?;
                                        meter.read::<Target>()?;
                                        let Some(Target::Body { definition, .. }) = targets.get(index) else {
                                            return Err(c::Error::DifferentUniverse("V5 candidate owner"));
                                        };
                                        meter.read::<Definition>()?;
                                        Ok(&ea2.definitions.get(*definition)
                                            .ok_or(c::Error::Missing("V5 candidate owner"))?.owner)
                                    };
                                        let left = target_owner(order[j - 1], m)?;
                                        let right = target_owner(order[j], m)?;
                                        if !full::cmp(left, right, m)?.is_gt() {
                                            break;
                                        }
                                        m.charge(c::Resource::Records, 2 * size_of::<usize>())?;
                                        order.swap(j - 1, j);
                                        j -= 1;
                                    }
                                }
                                bytes.tag(2, m)?;
                                bytes.tag(5, m)?; // IndirectDispatch
                                bytes.path(&row.path, m)?;
                                bytes.count(order.len(), m)?;
                                for &i in order.iter().rev() {
                                    full::push(
                                        &mut pending,
                                        EquationTask::CandidateArm {
                                            row: row_index,
                                            target: i,
                                        },
                                        m,
                                    )?;
                                }
                            } else {
                                if targets.len() != 1 {
                                    return Err(c::Error::DifferentUniverse(
                                        "V5 direct call arity",
                                    ));
                                }
                                emit_invocation(&targets[0], row, &mut bytes, m)?;
                            }
                        }
                        EquationTask::CandidateArm { target, .. } => {
                            m.charge(c::Resource::Lookups, 3)?;
                            m.read::<Row>()?;
                            let resolved_row = resolved
                                .product
                                .definitions
                                .get(d)
                                .and_then(|def| def.as_ref())
                                .and_then(|def| def.rows.get(row_index))
                                .and_then(|row| row.as_ref())
                                .ok_or(c::Error::Missing("V5 candidate row"))?;
                            m.read::<Target>()?;
                            let target = resolved_row
                                .targets
                                .get(target)
                                .ok_or(c::Error::Missing("V5 candidate target"))?;
                            let Target::Body {
                                definition: callee, ..
                            } = target
                            else {
                                return Err(c::Error::DifferentUniverse("V5 open candidate"));
                            };
                            m.read::<Definition>()?;
                            let owner = &ea2
                                .definitions
                                .get(*callee)
                                .ok_or(c::Error::Missing("V5 candidate definition"))?
                                .owner;
                            bytes.tag(7, m)?;
                            bytes.bytes(owner, m)?;
                            emit_invocation(target, row, &mut bytes, m)?;
                        }
                    }
                }
                if let Some(control_row) = control_at {
                    m.charge(c::Resource::Lookups, 1)?;
                    m.read::<Record>()?;
                    let row = definition
                        .records
                        .get(control_row)
                        .ok_or(c::Error::Missing("V5 step owner control"))?;
                    let mut key = full::coordinate(&definition.owner, &row.path, 3, m)?;
                    key.tag(1, m)?;
                    out.add(Channel::ControlEquations, key, bytes, m)?;
                } else {
                    out.add(
                        Channel::CallableEquations,
                        full::coordinate(&definition.owner, &[], 0, m)?,
                        bytes,
                        m,
                    )?;
                }
            }
        }
        out.complete(Channel::CallableEquations);

        // B-completed graph membership uses typed source vertices. Its member
        // order is normalized independently of versioned component order.
        for component in b.completed.components.iter() {
            m.charge(c::Resource::SourceBytes, std::mem::size_of_val(component))?;
            let mut key = Encoder::new();
            key.tag(2, m)?;
            let mut members = Vec::new();
            for member in component.members.iter() {
                m.charge(c::Resource::SourceBytes, std::mem::size_of_val(member))?;
                let index =
                    usize::try_from(member.source_vertex).map_err(|_| c::Error::Overflow)?;
                let vertex = self.vertex(index, m)?;
                let owner = map.owner(vertex.definition, m)?;
                let coordinate = full::coordinate(owner, vertex.path, vertex.role, m)?.into_bytes();
                full::push(&mut members, coordinate, m)?;
            }
            // Owned complete coordinates are sorted independently of B's
            // versioned component/member order.
            for i in 1..members.len() {
                let mut j = i;
                while j > 0 && full::cmp(&members[j - 1], &members[j], m)?.is_gt() {
                    m.charge(c::Resource::Records, 2 * size_of::<Vec<u8>>())?;
                    members.swap(j - 1, j);
                    j -= 1;
                }
            }
            key.count(members.len(), m)?;
            for member in members {
                key.bytes(&member, m)?;
            }
            out.add(Channel::Scc, key, Encoder::new(), m)?;
        }
        out.complete(Channel::Scc);

        // Control equations are borrowed from retained EA3 rows. Traversal
        // protocol and candidate owners are cross-checked against the sealed
        // prospective meet; Iterate semantic objects are read from source.
        for (d, definition) in ea2.definitions.iter().enumerate() {
            for (r, row) in definition.records.iter().enumerate() {
                m.read::<Record>()?;
                m.charge(c::Resource::Lookups, 2)?;
                m.read::<Row>()?;
                let resolved_row = resolved
                    .product
                    .definitions
                    .get(d)
                    .and_then(|def| def.as_ref())
                    .and_then(|def| def.rows.get(r))
                    .and_then(|row| row.as_ref())
                    .ok_or(c::Error::Missing("V5 equation row"))?;
                if let Some(equation) = &resolved_row.control {
                    m.read::<control::Equation>()?;
                    let role = match equation.kind() {
                        control::Kind::OptionMap => 1,
                        control::Kind::VectorMap => 2,
                        control::Kind::Iterate => 3,
                    };
                    let mut value = Encoder::new();
                    // The coordinate role remains Iterate=3. This wire tag
                    // distinguishes hidden captures without changing legacy rows.
                    let wire_role = match equation {
                        control::Equation::Iterate { capture_kind: crate::compiler::semantic_signature::IterateCaptureKind::HiddenClosureEnvironment, .. } => 4,
                        _ => role,
                    };
                    value.tag(wire_role, m)?;
                    let mut unmapped_protocol = false;
                    match equation {
                        control::Equation::Option { binding, .. }
                        | control::Equation::Vector { binding, .. } => {
                            match binding {
                                crate::compiler::effect_preparation::effect_control::projection::BindingScope::PerDynamicTraversalEntry =>
                                    value.tag(1, m)?,
                            }
                            let Symbolic::Call {
                                occurrence,
                                role: CallRole::ProtocolUse,
                            } = row.symbolic
                            else {
                                return Err(c::Error::DifferentUniverse("V5 traversal binding"));
                            };
                            m.charge(c::Resource::Lookups, 1)?;
                            m.read::<BehaviorCallOccurrenceV1>()?;
                            let call = witness
                                .occurrences
                                .get(occurrence)
                                .ok_or(c::Error::Missing("V5 traversal occurrence"))?;
                            let callback = call
                                .callback_component_path
                                .as_deref()
                                .ok_or(c::Error::Missing("V5 traversal callback path"))?;
                            let meets = &prepared.candidate.callable_source.core.predecessor.meets;
                            let mut retained = None;
                            for index in 0..meets.traversal.len() {
                                m.charge(c::Resource::Lookups, 1)?;
                                m.read::<ProspectiveTraversalProtocolUseV1>()?;
                                let use_record = meets
                                    .traversal
                                    .get(index)
                                    .ok_or(c::Error::Missing("V5 traversal use"))?;
                                if !m.bytes_equal(
                                    use_record.site.owner.canonical_bytes(),
                                    &definition.owner,
                                )? || !paths_equal(
                                    &use_record.site.structural_occurrence,
                                    &row.path,
                                    m,
                                )? {
                                    continue;
                                }
                                let (expected_kind, expected_primitive) = match equation.kind() {
                                    control::Kind::OptionMap => (
                                        ProtocolUseKindV1::OptionTraversalCallback,
                                        PrimitiveId::OptionMap,
                                    ),
                                    control::Kind::VectorMap => (
                                        ProtocolUseKindV1::VectorTraversalCallback,
                                        PrimitiveId::VectorMap,
                                    ),
                                    control::Kind::Iterate => {
                                        return Err(c::Error::DifferentUniverse(
                                            "V5 traversal kind",
                                        ));
                                    }
                                };
                                m.charge(
                                    c::Resource::ComparedBytes,
                                    size_of::<ProtocolUseKindV1>()
                                        .checked_add(size_of::<PrimitiveId>())
                                        .ok_or(c::Error::Overflow)?,
                                )?;
                                if use_record.site.kind != expected_kind
                                    || use_record.primitive != expected_primitive
                                    || !paths_equal(
                                        &use_record.site.callback_component_path,
                                        callback,
                                        m,
                                    )?
                                {
                                    return Err(c::Error::DifferentUniverse("V5 traversal site"));
                                }
                                let ProspectiveUseOutcomeV1::Closed {
                                    relation,
                                    candidates,
                                    ..
                                } = &use_record.outcome
                                else {
                                    return Err(c::Error::DifferentUniverse("V5 open traversal"));
                                };
                                if retained.replace((relation, candidates.as_ref())).is_some() {
                                    return Err(c::Error::Duplicate("V5 traversal use"));
                                }
                            }
                            let (relation, candidates) =
                                retained.ok_or(c::Error::Missing("V5 traversal protocol"))?;
                            m.read::<PrivateCallableProtocolUseRelationV1>()?;
                            let local = match relation {
                                PrivateCallableProtocolUseRelationV1::Closed {
                                    local_lookup_coordinate,
                                    ..
                                } => *local_lookup_coordinate,
                                PrivateCallableProtocolUseRelationV1::OpenUnresolved { .. } => {
                                    return Err(c::Error::DifferentUniverse(
                                        "V5 closed traversal relation",
                                    ));
                                }
                            };
                            let protocols = &prepared
                                .candidate
                                .callable_source
                                .core
                                .predecessor
                                .shadow
                                .semantic
                                .protocols;
                            m.charge(
                                c::Resource::Lookups,
                                protocols.len().checked_add(1).ok_or(c::Error::Overflow)?,
                            )?;
                            m.read::<CallableSemanticProtocolIdentity>()?;
                            let checked = protocols
                                .get(&local)
                                .ok_or(c::Error::Missing("V5 traversal semantic protocol"))?;
                            m.charge(
                                c::Resource::SourceBytes,
                                checked
                                    .canonical_bytes()
                                    .len()
                                    .checked_add(relation.semantic().canonical_bytes().len())
                                    .ok_or(c::Error::Overflow)?,
                            )?;
                            if !m.bytes_equal(
                                checked.canonical_bytes(),
                                relation.semantic().canonical_bytes(),
                            )? {
                                return Err(c::Error::DifferentUniverse(
                                    "V5 traversal semantic binding",
                                ));
                            }
                            value.path(callback, m)?;
                            let mut typed = Encoder::new();
                            if self.typed_protocol(local, &mut typed, m)? {
                                value.bytes(typed.as_slice(), m)?;
                            } else {
                                unmapped_protocol = true;
                            }
                            let mut source_component = None;
                            for &(owner_index, component, member) in
                                prepared.operational.owner_members.iter()
                            {
                                m.read::<(usize, usize, usize)>()?;
                                m.charge(c::Resource::Lookups, 1)?;
                                m.read::<StableCallableOwnerDefinitionIdentityV5>()?;
                                let candidate_owner = witness
                                    .owners
                                    .get(owner_index)
                                    .ok_or(c::Error::Missing("V5 traversal source owner index"))?;
                                if !m.bytes_equal(
                                    candidate_owner.canonical_bytes(),
                                    &definition.owner,
                                )? {
                                    continue;
                                }
                                m.charge(c::Resource::Lookups, 2)?;
                                m.read::<records::Local>()?;
                                let component_record =
                                    prepared.operational.records.get(component).ok_or(
                                        c::Error::Missing("V5 traversal source component"),
                                    )?;
                                m.read::<usize>()?;
                                m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
                                if component_record.members.get(member) != Some(&owner_index)
                                    || source_component.replace(component).is_some()
                                {
                                    return Err(c::Error::DifferentUniverse(
                                        "V5 traversal source membership",
                                    ));
                                }
                            }
                            let source_component = source_component
                                .ok_or(c::Error::Missing("V5 traversal source component"))?;
                            let mut owners = Vec::new();
                            m.charge(
                                c::Resource::SourceBytes,
                                resolved_row
                                    .targets
                                    .len()
                                    .checked_mul(size_of::<Target>())
                                    .ok_or(c::Error::Overflow)?,
                            )?;
                            for target in resolved_row.targets.iter() {
                                m.read::<Target>()?;
                                let Target::Body {
                                    definition: callee,
                                    entry,
                                    recursive,
                                    arm: Some(ordinal),
                                } = target
                                else {
                                    return Err(c::Error::DifferentUniverse(
                                        "V5 open traversal target",
                                    ));
                                };
                                m.charge(c::Resource::Lookups, 1)?;
                                m.read::<Definition>()?;
                                let owner = &ea2
                                    .definitions
                                    .get(*callee)
                                    .ok_or(c::Error::Missing("V5 traversal target"))?
                                    .owner;
                                m.charge(c::Resource::Lookups, 3)?;
                                m.read::<records::Local>()?;
                                let component =
                                    prepared.operational.records.get(entry.component).ok_or(
                                        c::Error::Missing("V5 traversal target component"),
                                    )?;
                                m.read::<usize>()?;
                                let member = *component
                                    .members
                                    .get(entry.member)
                                    .ok_or(c::Error::Missing("V5 traversal target member"))?;
                                m.read::<StableCallableOwnerDefinitionIdentityV5>()?;
                                let member_owner = witness
                                    .owners
                                    .get(member)
                                    .ok_or(c::Error::Missing("V5 traversal target member owner"))?;
                                m.charge(
                                    c::Resource::ComparedBytes,
                                    size_of::<bool>() + 2 * size_of::<usize>(),
                                )?;
                                if !m.bytes_equal(member_owner.canonical_bytes(), owner)?
                                    || *recursive != (entry.component == source_component)
                                {
                                    return Err(c::Error::DifferentUniverse(
                                        "V5 traversal target entry",
                                    ));
                                }
                                m.charge(c::Resource::Lookups, 1)?;
                                m.read::<CandidateArmOutcomeV1>()?;
                                let retained_arm = candidates
                                    .get(
                                        usize::try_from(*ordinal)
                                            .map_err(|_| c::Error::Overflow)?,
                                    )
                                    .ok_or(c::Error::Missing("V5 traversal candidate ordinal"))?;
                                m.charge(c::Resource::ComparedBytes, size_of::<u32>())?;
                                if retained_arm.ordinal != *ordinal
                                    || !m.bytes_equal(
                                        retained_arm.candidate.canonical_bytes(),
                                        owner,
                                    )?
                                {
                                    return Err(c::Error::DifferentUniverse(
                                        "V5 traversal candidate arm",
                                    ));
                                }
                                let mut witnessed = false;
                                for relation in witness.candidate_relations.iter() {
                                    m.read::<BehaviorCandidateRelationV1>()?;
                                    m.charge(c::Resource::ComparedBytes, size_of::<u32>())?;
                                    if relation.ordinal != *ordinal
                                        || !m.bytes_equal(
                                            relation.occurrence.canonical_bytes(),
                                            call.source_identity.canonical_bytes(),
                                        )?
                                        || !m.bytes_equal(
                                            relation.source_owner.canonical_bytes(),
                                            &definition.owner,
                                        )?
                                        || !m.bytes_equal(
                                            relation.target_owner.canonical_bytes(),
                                            owner,
                                        )?
                                    {
                                        continue;
                                    }
                                    if witnessed {
                                        return Err(c::Error::Duplicate(
                                            "V5 traversal candidate relation",
                                        ));
                                    }
                                    witnessed = true;
                                }
                                if !witnessed {
                                    return Err(c::Error::Missing(
                                        "V5 traversal candidate relation",
                                    ));
                                }
                                full::push(&mut owners, owner.as_ref(), m)?;
                            }
                            sort_bytes(&mut owners, m)?;
                            let mut retained_owners = Vec::new();
                            m.charge(
                                c::Resource::SourceBytes,
                                candidates
                                    .len()
                                    .checked_mul(size_of::<CandidateArmOutcomeV1>())
                                    .ok_or(c::Error::Overflow)?,
                            )?;
                            for candidate in candidates.iter() {
                                full::push(
                                    &mut retained_owners,
                                    candidate.candidate.canonical_bytes(),
                                    m,
                                )?;
                            }
                            sort_bytes(&mut retained_owners, m)?;
                            m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
                            if owners.len() != retained_owners.len() {
                                return Err(c::Error::DifferentUniverse(
                                    "V5 traversal target census",
                                ));
                            }
                            for (actual, retained) in owners.iter().zip(retained_owners.iter()) {
                                if !m.bytes_equal(actual, retained)? {
                                    return Err(c::Error::DifferentUniverse(
                                        "V5 traversal target association",
                                    ));
                                }
                            }
                            value.count(owners.len(), m)?;
                            for owner in owners {
                                value.bytes(owner, m)?;
                            }
                            match equation {
                                control::Equation::Option {
                                    some_invocations, ..
                                } => {
                                    value.tag(*some_invocations, m)?;
                                }
                                control::Equation::Vector { rule, .. } => {
                                    value.tag(rule.allocation_attempts, m)?;
                                    value.tag(rule.allocation_failure_cases, m)?;
                                    value.tag(rule.status_partial_contributions, m)?;
                                    observation(rule.exhausted_publication, &mut value, m)?;
                                    observation(rule.recoverable_rollback, &mut value, m)?;
                                    optional_observation(
                                        rule.recoverable_publication,
                                        &mut value,
                                        m,
                                    )?;
                                    optional_observation(rule.nonreturn_rollback, &mut value, m)?;
                                    optional_observation(
                                        rule.nonreturn_publication,
                                        &mut value,
                                        m,
                                    )?;
                                }
                                _ => {
                                    return Err(c::Error::DifferentUniverse(
                                        "V5 traversal equation",
                                    ));
                                }
                            }
                        }
                        control::Equation::Iterate {
                            step,
                            capture_count,
                            capture_kind,
                            components,
                            result,
                            state,
                        } => {
                            m.charge(c::Resource::Lookups, 1)?;
                            m.read::<Record>()?;
                            let step_row = definition
                                .records
                                .get(*step)
                                .ok_or(c::Error::Missing("V5 iterate equation step"))?;
                            m.charge(
                                c::Resource::ComparedBytes,
                                step_row
                                    .path
                                    .len()
                                    .checked_add(row.path.len())
                                    .and_then(|n| n.checked_mul(2))
                                    .ok_or(c::Error::Overflow)?,
                            )?;
                            m.charge(
                                c::Resource::SourceBytes,
                                step_row
                                    .path
                                    .len()
                                    .checked_add(row.path.len())
                                    .and_then(|n| n.checked_mul(size_of::<u16>()))
                                    .ok_or(c::Error::Overflow)?,
                            )?;
                            m.charge(
                                c::Resource::ComparedBytes,
                                2 * (size_of::<usize>()
                                    + size_of::<
                                        crate::compiler::semantic_signature::IterateCaptureKind,
                                    >()
                                    + size_of::<u16>()),
                            )?;
                            if !step_row.path.starts_with(&row.path)
                                || components.len() <= usize::from(*capture_count)
                                || (*capture_kind == crate::compiler::semantic_signature::IterateCaptureKind::HiddenClosureEnvironment && *capture_count != 1)
                            {
                                return Err(c::Error::DifferentUniverse(
                                    "V5 iterate equation shape",
                                ));
                            }
                            value.path(&step_row.path, m)?;
                            value.path(&step_row.path[row.path.len()..], m)?;
                            let n = usize::from(*capture_count);
                            m.charge(
                                c::Resource::SourceBytes,
                                components
                                    .len()
                                    .checked_mul(size_of::<SemanticObjectId>())
                                    .ok_or(c::Error::Overflow)?,
                            )?;
                            value.u64(u64::from(*capture_count), m)?;
                            value.count(n, m)?;
                            for id in components[..n].iter() {
                                m.read::<SemanticObjectId>()?;
                                let id = *id;
                                if self.contains_callable_type(id, m)? {
                                    unmapped_protocol = true;
                                } else {
                                    let mut tree = Encoder::new();
                                    self.semantic_type(id, &mut tree, m)?;
                                    value.bytes(tree.as_slice(), m)?;
                                }
                            }
                            value.count(components.len() - n, m)?;
                            for id in components[n..].iter() {
                                m.read::<SemanticObjectId>()?;
                                let id = *id;
                                if self.contains_callable_type(id, m)? {
                                    unmapped_protocol = true;
                                } else {
                                    let mut tree = Encoder::new();
                                    self.semantic_type(id, &mut tree, m)?;
                                    value.bytes(tree.as_slice(), m)?;
                                }
                            }
                            for id in [*result, *state] {
                                m.read::<SemanticObjectId>()?;
                                if self.contains_callable_type(id, m)? {
                                    unmapped_protocol = true;
                                } else {
                                    let mut tree = Encoder::new();
                                    self.semantic_type(id, &mut tree, m)?;
                                    value.bytes(tree.as_slice(), m)?;
                                }
                            }
                        }
                    }
                    let key = full::coordinate(&definition.owner, &row.path, role, m)?;
                    if unmapped_protocol {
                        out.gap(
                            Channel::ControlEquations,
                            "V5 nested callable control type lacks common encoding",
                            key,
                            m,
                        )?;
                    } else {
                        out.add(Channel::ControlEquations, key, value, m)?;
                    }
                }
                let endpoint_row = endpoint
                    .overlay
                    .definitions
                    .get(d)
                    .and_then(|def| def.rows.get(r))
                    .ok_or(c::Error::Missing("V5 endpoint census row"))?;
                let mut fact_key = full::coordinate(&definition.owner, &row.path, 4, m)?;
                fact_key.tag(1, m)?;
                let mut fact = Encoder::new();
                fact.tag(u8::from(endpoint_row.fact.may_execute), m)?;
                fact.tag(u8::from(endpoint_row.fact.may_continue), m)?;
                out.add(Channel::Endpoints, fact_key, fact, m)?;
                m.read::<Option<Fact>>()?;
                match (
                    matches!(row.kind, plan::Kind::Call(_)),
                    endpoint_row.invocation,
                ) {
                    (true, Some(phase)) => {
                        let mut key = full::coordinate(&definition.owner, &row.path, 4, m)?;
                        key.tag(7, m)?;
                        let mut value = Encoder::new();
                        value.bool(phase.may_execute, m)?;
                        value.bool(phase.may_continue, m)?;
                        out.add(Channel::Endpoints, key, value, m)?;
                    }
                    (false, None) => (),
                    _ => {
                        return Err(c::Error::DifferentUniverse(
                            "V5 retained invocation phase role",
                        ));
                    }
                }
                for (n, outcome) in endpoint_row.outcomes.iter().enumerate() {
                    m.read::<Outcome>()?;
                    let mut key = full::coordinate(&definition.owner, &row.path, 4, m)?;
                    key.tag(2, m)?;
                    key.count(n, m)?;
                    let mut value = Encoder::new();
                    value.tag(outcome.tag, m)?;
                    value.bool(outcome.fact.may_execute, m)?;
                    value.bool(outcome.fact.may_continue, m)?;
                    value.bool(outcome.normal, m)?;
                    out.add(Channel::Endpoints, key, value, m)?;
                }
                if matches!(row.kind, plan::Kind::Iterate { .. }) {
                    m.read::<usize>()?;
                    if row.children.len() != 1 {
                        return Err(c::Error::DifferentUniverse("V5 iterate step arity"));
                    }
                    m.charge(c::Resource::Lookups, 3)?;
                    m.read::<Link>()?;
                    let step_link = row
                        .children
                        .get(0)
                        .ok_or(c::Error::Missing("V5 iterate step link"))?;
                    if step_link.edge != 0 {
                        return Err(c::Error::DifferentUniverse("V5 iterate step edge"));
                    }
                    m.read::<Record>()?;
                    let step = definition
                        .records
                        .get(step_link.record)
                        .ok_or(c::Error::Missing("V5 iterate step row"))?;
                    m.read::<RowView>()?;
                    let step_view = endpoint
                        .overlay
                        .definitions
                        .get(d)
                        .and_then(|def| def.rows.get(step_link.record))
                        .ok_or(c::Error::Missing("V5 iterate step endpoint"))?;
                    let mut step_key = full::coordinate(&definition.owner, &step.path, 4, m)?;
                    step_key.tag(6, m)?;
                    let mut step_fact = Encoder::new();
                    step_fact.bool(step_view.fact.may_execute, m)?;
                    step_fact.bool(step_view.fact.may_continue, m)?;
                    out.add(Channel::Endpoints, step_key, step_fact, m)?;
                }
            }
            m.charge(c::Resource::Lookups, 1)?;
            m.read::<DefinitionView>()?;
            let def_view = endpoint
                .overlay
                .definitions
                .get(d)
                .ok_or(c::Error::Missing("V5 endpoint definition"))?;
            for (ordinal, case) in def_view.ordered_failures.iter().enumerate() {
                m.read::<crate::compiler::effect_audit::RecoverableFailureIdentity>()?;
                let mut key = full::coordinate(&definition.owner, &[], 0, m)?;
                key.tag(3, m)?;
                key.count(ordinal, m)?;
                let mut value = Encoder::new();
                value.tag(full::failure_tag(*case), m)?;
                out.add(Channel::Endpoints, key, value, m)?;
            }
            let mut key = full::coordinate(&definition.owner, &[], 0, m)?;
            key.tag(4, m)?;
            let mut value = Encoder::new();
            value.bool(def_view.unknown_outcome, m)?;
            out.add(Channel::Endpoints, key, value, m)?;
        }
        out.complete(Channel::ControlEquations);
        out.complete(Channel::Endpoints);

        m.read::<usize>()?;
        let edge_count = kernel::Source::edge_count(p);
        for i in 0..edge_count {
            m.charge(c::Resource::Lookups, 1)?;
            m.read::<kernel::Edge<'_>>()?;
            let edge = kernel::Source::edge(p, i);
            let source = self.vertex(edge.source, m)?;
            let owner = map.owner(source.definition, m)?;
            let source_key = full::coordinate(owner, source.path, source.role, m)?;
            let parsed = occurrence(edge.occurrence, m)?;
            if !m.bytes_equal(parsed.owner, owner)? {
                return Err(c::Error::DifferentUniverse(
                    "V5 completed edge source owner",
                ));
            }
            let mut definition_index = None;
            for d in 0..ea2.definitions.len() {
                m.charge(c::Resource::Lookups, 1)?;
                m.read::<Definition>()?;
                let definition = ea2
                    .definitions
                    .get(d)
                    .ok_or(c::Error::Missing("V5 completed owner scan"))?;
                if m.bytes_equal(&definition.owner, parsed.owner)? {
                    if definition_index.replace(d).is_some() {
                        return Err(c::Error::Duplicate("V5 completed edge owner"));
                    }
                }
            }
            let d = definition_index.ok_or(c::Error::Missing("V5 completed edge owner"))?;
            m.charge(c::Resource::Lookups, 1)?;
            m.read::<Definition>()?;
            let definition = ea2
                .definitions
                .get(d)
                .ok_or(c::Error::Missing("V5 completed edge definition"))?;
            let mut row_index = None;
            for r in 0..definition.records.len() {
                m.charge(c::Resource::Lookups, 1)?;
                m.read::<Record>()?;
                let row = definition
                    .records
                    .get(r)
                    .ok_or(c::Error::Missing("V5 completed path scan"))?;
                if path_bytes_equal(&row.path, parsed.path_len, parsed.path_bytes, m)? {
                    if row_index.replace(r).is_some() {
                        return Err(c::Error::Duplicate("V5 completed edge path"));
                    }
                }
            }
            let r = row_index.ok_or(c::Error::Missing("V5 completed edge path"))?;
            m.charge(c::Resource::Lookups, 1)?;
            m.read::<Record>()?;
            let row = definition
                .records
                .get(r)
                .ok_or(c::Error::Missing("V5 completed edge row"))?;
            m.charge(c::Resource::Lookups, 1)?;
            m.read::<Row>()?;
            let resolved_row = resolved
                .product
                .definitions
                .get(d)
                .and_then(|def| def.as_ref())
                .and_then(|def| def.rows.get(r))
                .and_then(|row| row.as_ref())
                .ok_or(c::Error::Missing("V5 completed edge resolved row"))?;
            match edge.target {
                kernel::EdgeTarget::Vertex(target) => {
                    let target = self.vertex(target, m)?;
                    let target_owner = map.owner(target.definition, m)?;
                    let target_key = full::coordinate(target_owner, target.path, target.role, m)?;
                    if matches!(
                        edge.kind,
                        kernel::EdgeKind::CallableMemberRequirement
                            | kernel::EdgeKind::ControlEquationRequirement
                    ) {
                        out.gap(
                            Channel::Dependencies,
                            "unexpected V5 completed requirement edge",
                            source_key,
                            m,
                        )?;
                    } else {
                        if matches!(
                            edge.kind,
                            kernel::EdgeKind::DefinitionToControlOccurrence
                                | kernel::EdgeKind::NestedControlRelation
                                | kernel::EdgeKind::IterateRecurrenceBackedge
                        ) {
                            let equation = resolved_row
                                .control
                                .as_ref()
                                .ok_or(c::Error::Missing("V5 completed control edge"))?;
                            let role = match equation.kind() {
                                control::Kind::OptionMap => 1,
                                control::Kind::VectorMap => 2,
                                control::Kind::Iterate => 3,
                            };
                            if parsed.kind != role
                                || parsed.role != 0
                                || parsed.arm.is_some()
                                || target.role != role
                                || !m.bytes_equal(target_owner, parsed.owner)?
                                || !paths_equal(target.path, &row.path, m)?
                            {
                                return Err(c::Error::DifferentUniverse(
                                    "V5 completed control edge",
                                ));
                            }
                            match edge.kind {
                                kernel::EdgeKind::DefinitionToControlOccurrence
                                    if source.role == 0 && edge.callback_path.is_empty() => {}
                                kernel::EdgeKind::NestedControlRelation
                                    if source.role != 0 && edge.callback_path.is_empty() => {}
                                kernel::EdgeKind::IterateRecurrenceBackedge => {
                                    let control::Equation::Iterate { step, .. } = equation else {
                                        return Err(c::Error::DifferentUniverse(
                                            "V5 recurrence kind",
                                        ));
                                    };
                                    let step = definition
                                        .records
                                        .get(*step)
                                        .ok_or(c::Error::Missing("V5 recurrence step"))?;
                                    m.charge(
                                        c::Resource::ComparedBytes,
                                        step.path
                                            .len()
                                            .checked_add(row.path.len())
                                            .and_then(|n| n.checked_mul(2))
                                            .ok_or(c::Error::Overflow)?,
                                    )?;
                                    if source.role != 3
                                        || !paths_equal(source.path, &row.path, m)?
                                        || !step.path.starts_with(&row.path)
                                        || !paths_equal(
                                            edge.callback_path,
                                            &step.path[row.path.len()..],
                                            m,
                                        )?
                                    {
                                        return Err(c::Error::DifferentUniverse(
                                            "V5 recurrence edge",
                                        ));
                                    }
                                }
                                _ => {
                                    return Err(c::Error::DifferentUniverse(
                                        "V5 control edge kind",
                                    ));
                                }
                            }
                        } else {
                            let Symbolic::Call {
                                occurrence: call_index,
                                role,
                            } = row.symbolic
                            else {
                                return Err(c::Error::DifferentUniverse("V5 completed call edge"));
                            };
                            m.charge(c::Resource::Lookups, 1)?;
                            let call = witness
                                .occurrences
                                .get(call_index)
                                .ok_or(c::Error::Missing("V5 completed call occurrence"))?;
                            let role_tag = match role {
                                CallRole::Invocation => 1,
                                CallRole::InitializerEntry => 2,
                                CallRole::ProtocolUse => 3,
                            };
                            let callback = if role_tag == 3 {
                                call.callback_component_path.as_deref().unwrap_or(&[])
                            } else {
                                &[][..]
                            };
                            if parsed.kind != call.kind.tag()
                                || parsed.role != role_tag
                                || !paths_equal(edge.callback_path, callback, m)?
                                || target.role != 0
                            {
                                return Err(c::Error::DifferentUniverse(
                                    "V5 completed call descriptor",
                                ));
                            }
                            let mut matches = 0usize;
                            for target_index in 0..resolved_row.targets.len() {
                                m.charge(c::Resource::Lookups, 1)?;
                                m.read::<Target>()?;
                                let candidate = resolved_row
                                    .targets
                                    .get(target_index)
                                    .ok_or(c::Error::Missing("V5 completed target scan"))?;
                                let Target::Body {
                                    definition: callee,
                                    recursive,
                                    arm,
                                    ..
                                } = candidate
                                else {
                                    return Err(c::Error::DifferentUniverse(
                                        "V5 completed open target",
                                    ));
                                };
                                m.charge(c::Resource::Lookups, 1)?;
                                let actual_owner = &ea2
                                    .definitions
                                    .get(*callee)
                                    .ok_or(c::Error::Missing("V5 completed target definition"))?
                                    .owner;
                                let expected = match (
                                    resolved_row.control.as_ref().map(|x| x.kind()),
                                    source.role,
                                    *arm,
                                    *recursive,
                                ) {
                                    (Some(control::Kind::OptionMap), _, _, _) => {
                                        kernel::EdgeKind::OptionMapCallbackCandidate
                                    }
                                    (Some(control::Kind::VectorMap), _, _, _) => {
                                        kernel::EdgeKind::VectorMapCallbackCandidate
                                    }
                                    (_, nonzero, _, _) if nonzero != 0 => {
                                        kernel::EdgeKind::IterateStepRelation
                                    }
                                    (_, _, _, true) => kernel::EdgeKind::RecursiveCurrentCall,
                                    (_, _, Some(_), _) => {
                                        kernel::EdgeKind::ClosedIndirectCandidateArm
                                    }
                                    _ => kernel::EdgeKind::DirectStaticCall,
                                };
                                if *arm == parsed.arm
                                    && expected == edge.kind
                                    && m.bytes_equal(actual_owner, target_owner)?
                                {
                                    matches = matches.checked_add(1).ok_or(c::Error::Overflow)?;
                                }
                            }
                            if matches != 1 {
                                return Err(c::Error::DifferentUniverse(
                                    "V5 completed target association",
                                ));
                            }
                            if let Some(arm) = parsed.arm {
                                let mut associations = 0usize;
                                for candidate_index in 0..witness.candidate_relations.len() {
                                    m.charge(c::Resource::Lookups, 1)?;
                                    m.read::<BehaviorCandidateRelationV1>()?;
                                    let candidate = witness
                                        .candidate_relations
                                        .get(candidate_index)
                                        .ok_or(c::Error::Missing("V5 candidate relation scan"))?;
                                    if candidate.ordinal == arm
                                        && m.bytes_equal(
                                            candidate.occurrence.canonical_bytes(),
                                            call.source_identity.canonical_bytes(),
                                        )?
                                        && m.bytes_equal(
                                            candidate.target_owner.canonical_bytes(),
                                            target_owner,
                                        )?
                                    {
                                        associations = associations
                                            .checked_add(1)
                                            .ok_or(c::Error::Overflow)?;
                                    }
                                }
                                if associations != 1 {
                                    return Err(c::Error::DifferentUniverse(
                                        "V5 candidate arm association",
                                    ));
                                }
                            }
                        }
                        let mut key = Encoder::new();
                        key.tag(1, m)?;
                        key.bytes(source_key.as_slice(), m)?;
                        key.tag(edge_kind(edge.kind), m)?;
                        key.bytes(parsed.owner, m)?;
                        key.count(parsed.path_len, m)?;
                        key.raw(parsed.path_bytes, m)?;
                        key.path(edge.callback_path, m)?;
                        key.tag(1, m)?;
                        key.bytes(target_key.as_slice(), m)?;
                        key.bool(parsed.arm.is_some(), m)?;
                        out.add(Channel::Dependencies, key, Encoder::new(), m)?;
                    }
                }
                kernel::EdgeTarget::OpenProtocol { .. } => out.gap(
                    Channel::Dependencies,
                    "unadmitted V5 open dependency",
                    source_key,
                    m,
                )?,
            }
        }
        for &(dependent, dependency) in prepared.operational.condensation.iter() {
            m.read::<(usize, usize)>()?;
            m.charge(c::Resource::Lookups, 2)?;
            m.read::<records::Local>()?;
            m.read::<records::Local>()?;
            let source = prepared
                .operational
                .records
                .get(dependent)
                .ok_or(c::Error::Missing("V5 source condensation component"))?;
            let target = prepared
                .operational
                .records
                .get(dependency)
                .ok_or(c::Error::Missing("V5 target condensation component"))?;
            let mut source_key = Encoder::new();
            source_key.tag(1, m)?;
            write_member_owners(&source.members, &witness.owners, &mut source_key, m)?;
            let mut target_key = Encoder::new();
            target_key.tag(1, m)?;
            write_member_owners(&target.members, &witness.owners, &mut target_key, m)?;
            let mut key = Encoder::new();
            key.tag(3, m)?;
            key.bytes(source_key.as_slice(), m)?;
            key.bytes(target_key.as_slice(), m)?;
            out.add(Channel::Dependencies, key, Encoder::new(), m)?;
        }
        // The retained V5 SCC-reference tables are a second owning census of
        // exactly the call bodies projected above. Join every row to its EA3
        // target and the independent I3-A component; then prove the converse.
        // These records are aliases of compared Calls/completed edges, so they
        // add no second version-specific dependency value.
        let mut seen_scc_targets = Vec::new();
        let mut seen_scc_components = Vec::new();
        for scc in prepared
            .candidate
            .callable_source
            .core
            .scc_authority
            .records
            .iter()
        {
            m.read::<CanonicalCallableSccRecordV5>()?;
            m.charge(c::Resource::Lookups, 1)?;
            m.read::<StableCallableOwnerDefinitionIdentityV5>()?;
            let first = scc
                .members
                .first()
                .ok_or(c::Error::Missing("V5 SCC reference source member"))?;
            let mut component_index = None;
            for owner_member in prepared.operational.owner_members.iter() {
                m.read::<(usize, usize, usize)>()?;
                let (owner_index, component, _) = *owner_member;
                m.charge(c::Resource::Lookups, 1)?;
                m.read::<StableCallableOwnerDefinitionIdentityV5>()?;
                let owner = witness
                    .owners
                    .get(owner_index)
                    .ok_or(c::Error::Missing("V5 SCC reference owner index"))?;
                if retained_equal(owner.canonical_bytes(), first.canonical_bytes(), m)? {
                    if component_index.replace(component).is_some() {
                        return Err(c::Error::Duplicate("V5 SCC reference component"));
                    }
                }
            }
            let component_index =
                component_index.ok_or(c::Error::Missing("V5 SCC reference component"))?;
            m.charge(c::Resource::Lookups, 1)?;
            m.read::<records::Local>()?;
            let component = prepared
                .operational
                .records
                .get(component_index)
                .ok_or(c::Error::Missing("V5 SCC reference local component"))?;
            for previous in seen_scc_components.iter() {
                m.read::<usize>()?;
                m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
                if *previous == component_index {
                    return Err(c::Error::Duplicate("V5 SCC reference component census"));
                }
            }
            full::push(&mut seen_scc_components, component_index, m)?;
            m.charge(
                c::Resource::ComparedBytes,
                2 * size_of::<CallTopologyCompletenessV5>() + 2 * size_of::<usize>(),
            )?;
            let retained_closed = matches!(scc.completeness, CallTopologyCompletenessV5::Closed);
            let component_closed = component.rows[3].is_empty();
            if retained_closed != component_closed {
                return Err(c::Error::DifferentUniverse(
                    "V5 SCC reference completeness association",
                ));
            }
            if !retained_closed || !scc.open_references.is_empty() {
                return Err(c::Error::DifferentUniverse(
                    "V5 SCC reference closed completeness",
                ));
            }
            m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
            if component.members.len() != scc.members.len() {
                return Err(c::Error::DifferentUniverse(
                    "V5 SCC reference member census",
                ));
            }
            for member in scc.members.iter() {
                m.read::<StableCallableOwnerDefinitionIdentityV5>()?;
                let mut matches = 0usize;
                for index in component.members.iter() {
                    m.read::<usize>()?;
                    let index = *index;
                    m.charge(c::Resource::Lookups, 1)?;
                    m.read::<StableCallableOwnerDefinitionIdentityV5>()?;
                    let candidate = witness
                        .owners
                        .get(index)
                        .ok_or(c::Error::Missing("V5 SCC reference local owner"))?;
                    if retained_equal(candidate.canonical_bytes(), member.canonical_bytes(), m)? {
                        matches = matches.checked_add(1).ok_or(c::Error::Overflow)?;
                    }
                }
                m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
                if matches != 1 {
                    return Err(c::Error::DifferentUniverse(
                        "V5 SCC reference member association",
                    ));
                }
            }
            for index in component.members.iter() {
                m.read::<usize>()?;
                m.charge(c::Resource::Lookups, 1)?;
                m.read::<StableCallableOwnerDefinitionIdentityV5>()?;
                let local = witness
                    .owners
                    .get(*index)
                    .ok_or(c::Error::Missing("V5 SCC reference reverse member"))?;
                let mut matches = 0usize;
                for member in scc.members.iter() {
                    m.read::<StableCallableOwnerDefinitionIdentityV5>()?;
                    if retained_equal(local.canonical_bytes(), member.canonical_bytes(), m)? {
                        matches = matches.checked_add(1).ok_or(c::Error::Overflow)?;
                    }
                }
                m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
                if matches != 1 {
                    return Err(c::Error::DifferentUniverse(
                        "V5 SCC reference reverse member census",
                    ));
                }
            }
            for reference in scc.internal_references.iter() {
                m.read::<InternalCallableSccReferenceV5>()?;
                m.charge(c::Resource::Lookups, 2)?;
                m.read::<StableCallableOwnerDefinitionIdentityV5>()?;
                let source = scc
                    .members
                    .get(usize::try_from(reference.source_member).map_err(|_| c::Error::Overflow)?)
                    .ok_or(c::Error::Missing("V5 internal source member"))?;
                m.read::<StableCallableOwnerDefinitionIdentityV5>()?;
                let target = scc
                    .members
                    .get(usize::try_from(reference.target_member).map_err(|_| c::Error::Overflow)?)
                    .ok_or(c::Error::Missing("V5 internal target member"))?;
                self.validate_scc_reference(
                    component_index,
                    source.canonical_bytes(),
                    &reference.occurrence,
                    reference.kind,
                    reference.candidate_ordinal,
                    target.canonical_bytes(),
                    true,
                    &mut seen_scc_targets,
                    m,
                )?;
            }
            for reference in scc.external_references.iter() {
                m.read::<ExternalCallableSccReferenceV5>()?;
                m.charge(c::Resource::ComparedBytes, size_of::<u32>())?;
                if reference.target_entry_ordinal != 0 {
                    return Err(c::Error::DifferentUniverse("V5 external target entry"));
                }
                m.charge(c::Resource::Lookups, 1)?;
                m.read::<StableCallableOwnerDefinitionIdentityV5>()?;
                let source = scc
                    .members
                    .get(usize::try_from(reference.source_member).map_err(|_| c::Error::Overflow)?)
                    .ok_or(c::Error::Missing("V5 external source member"))?;
                for member in scc.members.iter() {
                    m.read::<StableCallableOwnerDefinitionIdentityV5>()?;
                    if retained_equal(
                        member.canonical_bytes(),
                        reference.target_owner.canonical_bytes(),
                        m,
                    )? {
                        return Err(c::Error::DifferentUniverse(
                            "V5 external target in source SCC",
                        ));
                    }
                }
                self.validate_scc_reference(
                    component_index,
                    source.canonical_bytes(),
                    &reference.occurrence,
                    reference.kind,
                    reference.candidate_ordinal,
                    reference.target_owner.canonical_bytes(),
                    false,
                    &mut seen_scc_targets,
                    m,
                )?;
            }
        }
        m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
        if seen_scc_components.len() != prepared.operational.records.len() {
            return Err(c::Error::DifferentUniverse(
                "V5 SCC reference component count",
            ));
        }
        for (component_index, _) in prepared.operational.records.iter().enumerate() {
            m.read::<records::Local>()?;
            let mut matches = 0usize;
            for seen in seen_scc_components.iter() {
                m.read::<usize>()?;
                m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
                if *seen == component_index {
                    matches = matches.checked_add(1).ok_or(c::Error::Overflow)?;
                }
            }
            m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
            if matches != 1 {
                return Err(c::Error::DifferentUniverse(
                    "V5 SCC reference reverse component census",
                ));
            }
        }
        let mut body_count = 0usize;
        for (d, definition) in ea2.definitions.iter().enumerate() {
            m.read::<Definition>()?;
            for (r, row) in definition.records.iter().enumerate() {
                m.read::<Record>()?;
                m.charge(c::Resource::Lookups, 2)?;
                m.read::<ResolvedDefinition>()?;
                m.read::<Row>()?;
                let resolved_row = resolved
                    .product
                    .definitions
                    .get(d)
                    .and_then(|definition| definition.as_ref())
                    .and_then(|definition| definition.rows.get(r))
                    .and_then(|row| row.as_ref())
                    .ok_or(c::Error::Missing("V5 SCC reverse row"))?;
                for (t, target) in resolved_row.targets.iter().enumerate() {
                    m.read::<Target>()?;
                    if !matches!(target, Target::Body { .. }) {
                        continue;
                    }
                    if !matches!(row.symbolic, Symbolic::Call { .. }) {
                        return Err(c::Error::DifferentUniverse("V5 SCC reverse call body"));
                    }
                    body_count = body_count.checked_add(1).ok_or(c::Error::Overflow)?;
                    let mut matches = 0usize;
                    for point in seen_scc_targets.iter() {
                        m.read::<(usize, usize, usize)>()?;
                        m.charge(c::Resource::ComparedBytes, 6 * size_of::<usize>())?;
                        if *point == (d, r, t) {
                            matches = matches.checked_add(1).ok_or(c::Error::Overflow)?;
                        }
                    }
                    m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
                    if matches != 1 {
                        return Err(c::Error::DifferentUniverse("V5 SCC reverse target census"));
                    }
                }
            }
        }
        m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
        if seen_scc_targets.len() != body_count {
            return Err(c::Error::DifferentUniverse("V5 SCC reference bijection"));
        }
        out.complete(Channel::Dependencies);
        self.emit_requirement_correspondence(&mut out, m)?;

        m.charge(
            c::Resource::SourceBytes,
            endpoint.overlay.readiness.populations[7..]
                .len()
                .checked_mul(size_of::<usize>())
                .ok_or(c::Error::Overflow)?,
        )?;
        if ea2.preparation.inputs.rejected_explicit
            || endpoint.overlay.readiness.populations[7..]
                .iter()
                .any(|n| *n != 0)
        {
            return Err(c::Error::DifferentUniverse(
                "V5 explicit applicability profile",
            ));
        }
        out.complete(Channel::Applicability);
        if b.predecessor.core.calls != witness.occurrences.len()
            || !b.predecessor.core.maximal_unknown.is_empty()
            || !witness.open_dependencies.is_empty()
            || !self.owner.core.final_records.is_empty()
        {
            return Err(c::Error::DifferentUniverse("V5 final record profile"));
        }
        if self.owner.core.bindings.len() != ea2.definitions.len() {
            return Err(c::Error::DifferentUniverse("V5 final binding population"));
        }
        for definition in ea2.definitions.iter() {
            let mut seen = 0usize;
            for binding in self.owner.core.bindings.iter() {
                m.read::<Binding>()?;
                let vertex = self.vertex(binding.source_vertex, m)?;
                let owner = map.owner(vertex.definition, m)?;
                if vertex.role == 0 && m.bytes_equal(owner, &definition.owner)? {
                    seen = seen.checked_add(1).ok_or(c::Error::Overflow)?;
                }
            }
            if seen != 1 {
                return Err(c::Error::DifferentUniverse("V5 final binding join"));
            }
        }
        out.complete(Channel::FinalDisposition);
        Ok(out)
    }
}
