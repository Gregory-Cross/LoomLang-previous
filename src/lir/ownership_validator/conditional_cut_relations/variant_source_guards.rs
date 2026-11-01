//! PROPOSED: exact-arm source-tag facts over already checked EMPTY cut inputs.
//! These scoped facts issue neither a managed owner nor runtime guard/custody.
use super::*;
use crate::lir::ids::ValueId;
use crate::lir::inst::Terminator;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceGuardKind {
    ExactNamedArm,
    UnrestrictedDefault,
    UnrestrictedDifferentTag,
    UnrestrictedNonSwitch,
    UnrestrictedUnnamedArm,
}

/// No public constructor accepts a tag, edge, variant or caller-made mask.
/// The containing analysis owns the immutable complete B16B1 proof backing.
pub struct SourceTagGuard {
    birth: usize,
    key: SourceBirthKey,
    original: CfgEdgeId,
    source_tag: ValueId,
    discriminant: Option<ValueId>,
    arm_value: Option<u64>,
    kind: SourceGuardKind,
    selected: Option<SumVariant>,
}
impl SourceTagGuard {
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn key(&self) -> SourceBirthKey {
        self.key
    }
    pub fn original(&self) -> CfgEdgeId {
        self.original
    }
    pub fn source_tag(&self) -> ValueId {
        self.source_tag
    }
    pub fn discriminant(&self) -> Option<ValueId> {
        self.discriminant
    }
    pub fn arm_value(&self) -> Option<u64> {
        self.arm_value
    }
    pub fn kind(&self) -> SourceGuardKind {
        self.kind
    }
    pub fn selected_variant(&self) -> Option<SumVariant> {
        self.selected
    }
    pub fn allows(&self, variant: SumVariant) -> bool {
        self.selected.is_none_or(|v| v == variant)
    }
}

/// Exact carrier member positions, not a canonical managed-leaf issuer.
/// Atom fields describe the actual values; they grant no entitlement/token.
pub struct CarrierMemberCorrespondence {
    member: usize,
    source: ValueId,
    intermediate: Option<ValueId>,
    destination: ValueId,
    source_atom: Option<OwnershipAtomId>,
    destination_atom: Option<OwnershipAtomId>,
}
impl CarrierMemberCorrespondence {
    pub fn member(&self) -> usize {
        self.member
    }
    pub fn source(&self) -> ValueId {
        self.source
    }
    pub fn intermediate(&self) -> Option<ValueId> {
        self.intermediate
    }
    pub fn destination(&self) -> ValueId {
        self.destination
    }
    pub fn source_atom(&self) -> Option<OwnershipAtomId> {
        self.source_atom
    }
    pub fn destination_atom(&self) -> Option<OwnershipAtomId> {
        self.destination_atom
    }
}
pub struct GuardedSourceIncoming {
    path: usize,
    guard: SourceTagGuard,
    members: Vec<CarrierMemberCorrespondence>,
}
impl GuardedSourceIncoming {
    pub fn path(&self) -> usize {
        self.path
    }
    pub fn guard(&self) -> &SourceTagGuard {
        &self.guard
    }
    pub fn members(&self) -> &[CarrierMemberCorrespondence] {
        &self.members
    }
}
pub struct GuardedSourceAttempt {
    destination: usize,
    incoming: Vec<GuardedSourceIncoming>,
    relation: Option<CompleteConditionalCutRelation>,
    problems: Vec<String>,
}
impl GuardedSourceAttempt {
    pub fn destination(&self) -> usize {
        self.destination
    }
    pub fn incoming(&self) -> &[GuardedSourceIncoming] {
        &self.incoming
    }
    pub fn relation(&self) -> Option<&CompleteConditionalCutRelation> {
        self.relation.as_ref()
    }
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
}
pub struct GuardedSourceRelationsAnalysis<'a> {
    source: ConditionalCutRelationsAnalysis<'a>,
    attempts: Vec<GuardedSourceAttempt>,
}
impl<'a> GuardedSourceRelationsAnalysis<'a> {
    pub fn source(&self) -> &ConditionalCutRelationsAnalysis<'a> {
        &self.source
    }
    pub fn attempts(&self) -> &[GuardedSourceAttempt] {
        &self.attempts
    }
    pub fn source_tag_guards_examined(&self) -> bool {
        true
    }
    pub fn mixed_issuers_examined(&self) -> bool {
        false
    }
    pub fn runtime_custody_examined(&self) -> bool {
        false
    }
    pub fn loop_transport_examined(&self) -> bool {
        false
    }
}

fn bind_guard(
    function: &LirFunction,
    incoming: &ConditionalCutIncoming,
    edge: &super::super::SemanticCarrierEdge,
    source_tag: ValueId,
    left: u64,
    right: u64,
) -> Result<SourceTagGuard> {
    if left == right || incoming.transport.original() != edge.original {
        return Err(invalid("guard layout/original edge differs"));
    }
    let mut out = SourceTagGuard {
        birth: incoming.source.birth,
        key: incoming.source.key,
        original: edge.original,
        source_tag,
        discriminant: None,
        arm_value: None,
        kind: SourceGuardKind::UnrestrictedNonSwitch,
        selected: None,
    };
    let term = function.blocks[edge.original.source]
        .terminator
        .as_ref()
        .ok_or_else(|| invalid("source guard terminator missing"))?;
    let Terminator::Switch {
        discriminant,
        arms,
        default_target,
        default_args,
    } = &term.operation
    else {
        return Ok(out);
    };
    out.discriminant = Some(*discriminant);
    let ordinal = usize::from(edge.original.successor_ordinal);
    if ordinal == arms.len() {
        if *default_target != edge.physical_target
            || default_args.as_slice() != edge.source_arguments
        {
            return Err(invalid("actual default edge/complete arguments differ"));
        }
        // No closed-tag/default-unreachability assumption follows from VERSION1.
        out.kind = SourceGuardKind::UnrestrictedDefault;
        return Ok(out);
    }
    let arm = arms
        .get(ordinal)
        .ok_or_else(|| invalid("source arm ordinal missing"))?;
    if arm.target != edge.physical_target || arm.args.as_slice() != edge.source_arguments {
        return Err(invalid("actual source arm/complete arguments differ"));
    }
    out.arm_value = Some(arm.value);
    if *discriminant != source_tag {
        out.kind = SourceGuardKind::UnrestrictedDifferentTag;
        return Ok(out);
    }
    // SOURCE: the unchanged parent rejects duplicate Switch alternatives
    // before any B16B1 input exists; no new duplicate-arm branch is issued.
    out.selected = if arm.value == left {
        Some(SumVariant::Left)
    } else if arm.value == right {
        Some(SumVariant::Right)
    } else {
        None
    };
    out.kind = if out.selected.is_some() {
        SourceGuardKind::ExactNamedArm
    } else {
        SourceGuardKind::UnrestrictedUnnamedArm
    };
    Ok(out)
}

fn complete_members(
    function: &LirFunction,
    source: &[ValueId],
    intermediate: Option<&[ValueId]>,
    destination: &[ValueId],
) -> Result<Vec<CarrierMemberCorrespondence>> {
    if source.is_empty()
        || source.len() != destination.len()
        || intermediate.is_some_and(|v| v.len() != source.len())
    {
        return Err(invalid("complete carrier member arity differs"));
    }
    let mut out = Vec::new();
    for (member, (&a, &b)) in source.iter().zip(destination).enumerate() {
        let first = function
            .values
            .get(a)
            .ok_or_else(|| invalid("source member missing"))?;
        let last = function
            .values
            .get(b)
            .ok_or_else(|| invalid("destination member missing"))?;
        if first.representation != last.representation || first.lir_type != last.lir_type {
            return Err(invalid("complete member representation/type differs"));
        }
        let via = intermediate.map(|v| v[member]);
        if let Some(v) = via {
            let middle = function
                .values
                .get(v)
                .ok_or_else(|| invalid("intermediate member missing"))?;
            if middle.representation != first.representation || middle.lir_type != first.lir_type {
                return Err(invalid(
                    "complete intermediate member representation/type differs",
                ));
            }
        }
        out.push(CarrierMemberCorrespondence {
            member,
            source: a,
            intermediate: via,
            destination: b,
            source_atom: first.ownership_atom.expand(),
            destination_atom: last.ownership_atom.expand(),
        });
    }
    Ok(out)
}

fn populate(
    function: &LirFunction,
    parent: &ConditionalCutRelationsAnalysis<'_>,
    old: &ConditionalCutAttempt,
    out: &mut GuardedSourceAttempt,
) -> Result<()> {
    let promotion = parent.source();
    let initial = promotion
        .source()
        .source()
        .source()
        .source()
        .source()
        .source();
    let births = initial.source().source();
    let frames = births.source().source();
    if frames.status() != CanonicalCarrierFrameStatus::ExistingFramesRecorded {
        return Err(invalid(
            "guard relation needs complete checked physical frames",
        ));
    }
    let semantic = frames.source();
    let mixed = semantic.source().source();
    let super::super::MixedSumLocation::Parameters { block, .. } =
        mixed.nodes()[out.destination].location()
    else {
        return Err(invalid(
            "guard relation destination is not a parameter group",
        ));
    };
    let expected: Vec<_> = semantic
        .edges()
        .iter()
        .enumerate()
        .filter(|(_, e)| e.destination == block)
        .collect();
    if expected.is_empty() || expected.len() != old.incoming.len() {
        return Err(invalid(
            "every actual incoming needs its own checked source cut",
        ));
    }
    let mut originals = HashSet::new();
    let mut cases = Vec::new();
    for (edge_index, edge) in expected {
        if !originals.insert(edge.original) {
            return Err(invalid("guard relation repeats an original edge"));
        }
        let matching: Vec<_> = old
            .incoming
            .iter()
            .filter(|i| {
                semantic.paths().get(i.path).is_some_and(|p| {
                    p.edge == edge_index
                        && p.destination_node == out.destination
                        && i.transport.original() == edge.original
                })
            })
            .collect();
        if matching.len() != 1 {
            return Err(invalid("incoming path binding missing/duplicated"));
        }
        let incoming = matching[0];
        let path = &semantic.paths()[incoming.path];
        let birth = births
            .births()
            .get(incoming.source.birth)
            .ok_or_else(|| invalid("actual source birth missing"))?;
        if birth.node() != path.source_node || birth.key() != Some(incoming.source.key) {
            return Err(invalid("actual source birth/key differs"));
        }
        let source = mixed.nodes()[path.source_node].members();
        let destination = mixed.nodes()[path.destination_node].members();
        let intermediate = path.via_node.map(|n| mixed.nodes()[n].members());
        let source_tag = birth
            .tag()
            .ok_or_else(|| invalid("actual source tag version missing"))?;
        if source.first() != Some(&source_tag) {
            return Err(invalid("source tag is not this complete source tuple"));
        }
        let descriptor = birth
            .descriptor()
            .ok_or_else(|| invalid("source descriptor missing"))?;
        let guard = bind_guard(
            function,
            incoming,
            edge,
            source_tag,
            u64::from(descriptor.layout.tag.left),
            u64::from(descriptor.layout.tag.right),
        )?;
        let members = complete_members(function, source, intermediate, destination)?;
        let (prefix, frame) = incoming.transport.bound_destination_frames();
        for variant in [SumVariant::Left, SumVariant::Right] {
            if guard.allows(variant) {
                // B16B1 private input was independently checked EMPTY-only.
                // No owner is inferred from a guard, metadata or member index.
                let normalized = normalize(
                    frame,
                    out.destination,
                    &[],
                    &[],
                    prefix.acquisition_order.len(),
                )?;
                cases.push((
                    ConditionalAlternativeOrigin {
                        birth: incoming.source.birth,
                        original: edge.original,
                        variant,
                        cut: prefix.acquisition_order.len(),
                    },
                    normalized,
                ));
            }
        }
        out.incoming.push(GuardedSourceIncoming {
            path: incoming.path,
            guard,
            members,
        });
    }
    // Full same-variant residual order/root agreement and BOTH cases required.
    // Different source cuts are retained, never moved or silently discarded.
    out.relation = Some(assemble(out.destination, &cases)?);
    Ok(())
}

/// Optional source-bound exact-arm refinement. Ordinary unknown/default/foreign
/// tags retain BOTH alternatives. Full managed/canonical-leaf issuers stay held.
/// No normal validation, payload read, runtime custody or loop gate is changed.
pub fn analyze_guarded_source_relations(
    module: &LirModule,
    id: LirFunctionId,
) -> Result<GuardedSourceRelationsAnalysis<'_>> {
    let source = analyze_conditional_cut_relations(module, id)?;
    let function = &module.functions[id];
    let mut attempts = Vec::new();
    for old in source.attempts() {
        let mut out = GuardedSourceAttempt {
            destination: old.destination,
            incoming: Vec::new(),
            relation: None,
            problems: Vec::new(),
        };
        if let Err(e) = populate(function, &source, old, &mut out) {
            out.relation = None;
            out.problems.push(format!("{e:#}"));
        }
        attempts.push(out);
    }
    Ok(GuardedSourceRelationsAnalysis { source, attempts })
}
