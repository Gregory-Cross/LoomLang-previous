//! PROPOSED: mixed-origin alternatives with exact semantic contexts, direct and
//! alias-dependent outer Case diagnostics, and symbolic owner-input expressions.
//! These expressions never acquire ownership or replace canonical liveness.
use super::renamed_group_guard::renamed_operand_queries;
use super::{
    CallResultTagState, EntryGuardSite, OperandRole, RenameLineageBlocker, RenamedTagGuardAnalysis,
    SumGroupRenameDefinition, SumGroupRenameOrigin, analyze_renamed_tag_guards, call_sum_group_abi,
    verified_sum_group_abi,
};
use crate::lir::function::{LirFunction, OwnedOrigin, ValueDefinition, ValueOwnership};
use crate::lir::ids::{BlockId, InstId, OwnershipAtomId, OwnershipTokenId, ValueBundleId, ValueId};
use crate::lir::inst::{Instruction, SumVariant, Terminator};
use crate::lir::module::LirModule;
use crate::lir::provenance::{OwnershipAtomOrigin, OwnershipAtomSource};
use crate::lir::types::SumGroupDescriptor;
use crate::pcg::callable_signature::SemanticObject;
use crate::pcg::ids::SemanticObjectId;
use anyhow::{Result, anyhow};
use std::collections::{HashMap, HashSet, VecDeque};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixedSumLocation {
    Call { instruction: InstId, block: BlockId },
    Parameters { block: BlockId, start: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixedSumBlocker {
    LayoutView,
    Unreachable,
    ExternalEntry,
    NoIncoming,
    Incoming { alternative: usize },
    SourceDependency { alternative: usize },
}

pub struct MixedSumNode {
    members: Vec<ValueId>,
    context_origin: usize,
    candidates: Vec<usize>,
    roots: Vec<usize>,
    location: MixedSumLocation,
    ready: bool,
    nested_context_pending: bool,
    blockers: Vec<MixedSumBlocker>,
}

impl MixedSumNode {
    pub fn members(&self) -> &[ValueId] {
        &self.members
    }
    pub fn parent_candidates(&self) -> &[usize] {
        &self.candidates
    }
    pub fn boundary_roots(&self) -> &[usize] {
        &self.roots
    }
    pub fn location(&self) -> MixedSumLocation {
        self.location
    }
    pub fn lineage_ready(&self) -> bool {
        self.ready
    }
    pub fn nested_context_pending(&self) -> bool {
        self.nested_context_pending
    }
    pub fn blockers(&self) -> &[MixedSumBlocker] {
        &self.blockers
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixedAlternativeProblem {
    ChangedView,
    UnavailableSource,
    IncompleteTuple,
    ContextMismatch,
}

pub struct MixedSumAlternative {
    pub destination: usize,
    pub edge: usize,
    pub arguments: Range<usize>,
    pub parent_maps: Vec<usize>,
    pub whole_parent_candidates: Vec<usize>,
    pub compatible_sources: Vec<usize>,
    pub source: Option<usize>,
    pub exact_case: Option<SumVariant>,
    pub problem: Option<MixedAlternativeProblem>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerInputProblem {
    BundleRepresentation,
    BundleWidth,
    InvalidManagedComponent,
    MissingAtom,
    AtomRepresentation,
    ValueNotOwned,
    AtomNotOwned,
    OriginMismatch,
    MissingToken,
    TokenSourceMismatch,
    RepeatedAtom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordedOwnerInput {
    pub member: usize,
    pub value: ValueId,
    pub atom: Option<OwnershipAtomId>,
    pub token: Option<OwnershipTokenId>,
}

pub struct OwnerBundleInput {
    pub bundle: ValueBundleId,
    pub inputs: Vec<RecordedOwnerInput>,
    pub problems: Vec<OwnerInputProblem>,
}

/// A projection of existing metadata, never live Own(g,t) authority. Every
/// exact bundle is retained; a whole-bundle summary atom is never substituted.
pub struct RootVariantOwnerInputs {
    pub node: usize,
    pub origin: usize,
    pub variant: SumVariant,
    pub managed_members: Vec<usize>,
    pub known_empty: bool,
    pub bundles: Vec<OwnerBundleInput>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerAlternativeStatus {
    UnresolvedLineage,
    AliasCustodyUnexamined,
    CanonicalFrameUnexamined,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConditionalOwnerAlternative {
    pub destination: usize,
    pub alternative: usize,
    pub source: Option<usize>,
    pub variant: SumVariant,
    pub status: OwnerAlternativeStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MixedTagGuardIssue {
    pub node: usize,
    pub site: EntryGuardSite,
    pub value: ValueId,
    pub role: OperandRole,
    pub required: SumVariant,
    pub observed: CallResultTagState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixedDeferredReason {
    UnresolvedLineage,
    NestedContext,
    ChangedView,
    Carrier,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeferredMixedUse {
    pub node: usize,
    pub site: EntryGuardSite,
    pub value: ValueId,
    pub role: OperandRole,
    pub reason: MixedDeferredReason,
}

struct Origin<'a> {
    descriptor: &'a SumGroupDescriptor,
    identity: SumGroupRenameOrigin,
    nested_context_pending: bool,
}

// The checked outer descriptor is insufficient authority for an inner Case.
// Callable signatures are representation leaves, not materialized children.
fn nested_context_pending(module: &LirModule, sum: SemanticObjectId) -> bool {
    let Some(SemanticObject::Sum(children)) = module.callable_signatures.objects.get(sum) else {
        return true;
    };
    let mut pending = children.to_vec();
    let mut seen = HashSet::new();
    while let Some(object) = pending.pop() {
        if !seen.insert(object) {
            continue;
        }
        match module.callable_signatures.objects.get(object) {
            Some(SemanticObject::Sum(_)) | None => return true,
            Some(SemanticObject::Product(fields)) => pending.extend(fields.iter().copied()),
            _ => {}
        }
    }
    false
}

/// Immutable source-bound partial analysis. Parent reports and all unresolved
/// alternatives/owner inputs remain. No empty list or ready flag validates LIR.
pub struct MixedTagGuardAnalysis<'a> {
    source: RenamedTagGuardAnalysis<'a>,
    origins: Vec<Origin<'a>>,
    nodes: Vec<MixedSumNode>,
    alternatives: Vec<MixedSumAlternative>,
    owner_inputs: Vec<RootVariantOwnerInputs>,
    owner_choices: Vec<ConditionalOwnerAlternative>,
    facts: Vec<Option<Vec<u8>>>,
    reachable: Vec<bool>,
    issues: Vec<MixedTagGuardIssue>,
    deferred: Vec<DeferredMixedUse>,
}

impl<'a> MixedTagGuardAnalysis<'a> {
    pub fn source(&self) -> &RenamedTagGuardAnalysis<'a> {
        &self.source
    }
    pub fn nodes(&self) -> &[MixedSumNode] {
        &self.nodes
    }
    pub fn alternatives(&self) -> &[MixedSumAlternative] {
        &self.alternatives
    }
    pub fn root_owner_inputs(&self) -> &[RootVariantOwnerInputs] {
        &self.owner_inputs
    }
    pub fn conditional_owner_alternatives(&self) -> &[ConditionalOwnerAlternative] {
        &self.owner_choices
    }
    pub fn issues(&self) -> &[MixedTagGuardIssue] {
        &self.issues
    }
    pub fn deferred_uses(&self) -> &[DeferredMixedUse] {
        &self.deferred
    }
    pub fn state_at(&self, node: usize, block: BlockId) -> Option<CallResultTagState> {
        let candidate = self.nodes.get(node)?;
        let facts = self.facts.get(node)?.as_ref()?;
        self.reachable.get(block.as_u32() as usize)?;
        Some(observed(candidate, facts, &self.reachable, block))
    }
}

fn invalid(reason: &str) -> anyhow::Error {
    anyhow!("P3B2B3MixedTagGuard: {reason}")
}

fn context_equal(a: &SumGroupDescriptor, b: &SumGroupDescriptor) -> bool {
    // Absolute ABI positions/boundary are transport locations. Full semantic
    // root, occurrence path and sum identity are mandatory, independently of
    // physical compatibility. Cross-context relocation remains unresolved.
    a.version == b.version
        && a.semantic_root == b.semantic_root
        && a.semantic_sum == b.semantic_sum
        && a.path == b.path
        && a.layout == b.layout
        && a.logical.len() == b.logical.len()
        && a.logical
            .iter()
            .zip(&b.logical)
            .all(|(x, y)| x.ty == y.ty && x.representation == y.representation)
}

fn block(location: MixedSumLocation) -> BlockId {
    match location {
        MixedSumLocation::Call { block, .. } | MixedSumLocation::Parameters { block, .. } => block,
    }
}

fn decode(bits: u8) -> CallResultTagState {
    if bits & 1 != 0 {
        return CallResultTagState::Unavailable;
    }
    match bits {
        2 => CallResultTagState::Refined(SumVariant::Left),
        4 => CallResultTagState::Refined(SumVariant::Right),
        6 => CallResultTagState::Unrefined,
        _ => CallResultTagState::Contradictory,
    }
}

fn observed(
    node: &MixedSumNode,
    facts: &[u8],
    reachable: &[bool],
    at: BlockId,
) -> CallResultTagState {
    if !reachable[at.as_u32() as usize] {
        return CallResultTagState::Unreachable;
    }
    decode(if block(node.location) == at {
        6
    } else {
        facts[at.as_u32() as usize]
    })
}

fn case_on_edge(
    function: &LirFunction,
    predecessor: BlockId,
    successor: usize,
) -> Option<(ValueId, u64)> {
    match &function.blocks[predecessor].terminator.as_ref()?.operation {
        Terminator::Switch {
            discriminant, arms, ..
        } => arms.get(successor).map(|arm| (*discriminant, arm.value)),
        _ => None,
    }
}

fn flow(
    analysis: &MixedTagGuardAnalysis<'_>,
    function: &LirFunction,
    adjacent: &[Vec<usize>],
    entry: BlockId,
    node: usize,
) -> Vec<u8> {
    let group = &analysis.nodes[node];
    let d = analysis.origins[group.context_origin].descriptor;
    let mut facts = vec![0; adjacent.len()];
    facts[entry.as_u32() as usize] = 1;
    let mut pending = VecDeque::from([entry]);
    while let Some(at) = pending.pop_front() {
        let output = if at == block(group.location) {
            6
        } else {
            facts[at.as_u32() as usize]
        };
        for edge in &adjacent[at.as_u32() as usize] {
            let edge = &analysis.source.edges()[*edge];
            let mask = match case_on_edge(function, edge.predecessor, edge.successor) {
                Some((tag, value))
                    if tag == group.members[0] && value == u64::from(d.layout.tag.left) =>
                {
                    3
                }
                Some((tag, value))
                    if tag == group.members[0] && value == u64::from(d.layout.tag.right) =>
                {
                    5
                }
                _ => 7,
            };
            let n = edge.target.as_u32() as usize;
            let joined = facts[n] | (output & mask);
            if joined != facts[n] {
                facts[n] = joined;
                pending.push_back(edge.target);
            }
        }
    }
    facts
}

fn root_owner_inputs(
    function: &LirFunction,
    node: usize,
    origin: usize,
    descriptor: &SumGroupDescriptor,
    members: &[ValueId],
    variant: SumVariant,
) -> RootVariantOwnerInputs {
    let managed = match variant {
        SumVariant::Left => &descriptor.layout.ownership.left.managed_components,
        SumVariant::Right => &descriptor.layout.ownership.right.managed_components,
    };
    // SOURCE: owned_components are relative to the active variant, whereas
    // members and descriptor.logical include the outer tag and prior variants.
    let region = &descriptor.layout.variant_regions[variant.ordinal()];
    let managed_members = managed
        .iter()
        .map(|n| {
            let relative = usize::from(*n);
            if relative < region.component_range.len() {
                region.component_range.start + relative
            } else {
                descriptor.logical.len()
            }
        })
        .collect::<Vec<_>>();
    let mut result = RootVariantOwnerInputs {
        node,
        origin,
        variant,
        known_empty: managed.is_empty(),
        managed_members,
        bundles: Vec::new(),
    };
    if result.known_empty {
        return result;
    }
    for (bundle_id, bundle) in function
        .ownership_provenance
        .bundles
        .iter()
        .filter(|(_, b)| b.values.as_slice() == members)
    {
        let mut binding = OwnerBundleInput {
            bundle: bundle_id,
            inputs: Vec::new(),
            problems: Vec::new(),
        };
        if bundle.representation != descriptor.layout.representation {
            binding
                .problems
                .push(OwnerInputProblem::BundleRepresentation);
        }
        if bundle.field_atoms.len() != members.len() {
            binding.problems.push(OwnerInputProblem::BundleWidth);
        }
        let mut seen = HashSet::new();
        for member in &result.managed_members {
            if *member == 0
                || !descriptor.layout.variant_regions[variant.ordinal()]
                    .component_range
                    .contains(member)
            {
                binding
                    .problems
                    .push(OwnerInputProblem::InvalidManagedComponent);
                continue;
            }
            let Some(value) = members.get(*member).copied() else {
                binding
                    .problems
                    .push(OwnerInputProblem::InvalidManagedComponent);
                continue;
            };
            let Some(expected) = descriptor.logical.get(*member) else {
                binding
                    .problems
                    .push(OwnerInputProblem::InvalidManagedComponent);
                continue;
            };
            let atom = bundle.field_atoms.get(*member).and_then(|a| a.expand());
            let mut token = None;
            match atom.and_then(|id| function.ownership_provenance.atoms.get(id).map(|a| (id, a))) {
                None => binding.problems.push(OwnerInputProblem::MissingAtom),
                Some((id, data)) => {
                    if !seen.insert(id) {
                        binding.problems.push(OwnerInputProblem::RepeatedAtom);
                    }
                    if data.representation != Some(expected.representation) {
                        binding.problems.push(OwnerInputProblem::AtomRepresentation);
                    }
                    let value_origin = match function.values[value].ownership {
                        ValueOwnership::Owned { origin } => Some(origin),
                        _ => {
                            binding.problems.push(OwnerInputProblem::ValueNotOwned);
                            None
                        }
                    };
                    match data.origin {
                        OwnershipAtomOrigin::Owned {
                            token: actual,
                            source,
                        } => {
                            token = Some(actual);
                            let compatible =
                                match (value_origin, source, &function.values[value].definition) {
                                    (
                                        Some(OwnedOrigin::CallResult),
                                        OwnershipAtomSource::CallResult,
                                        ValueDefinition::InstructionResult { instruction, .. },
                                    ) => matches!(
                                        function.instructions[*instruction].operation,
                                        Instruction::CallStatic { .. }
                                            | Instruction::CallIndirect { .. }
                                    ),
                                    (
                                        Some(OwnedOrigin::Parameter(a)),
                                        OwnershipAtomSource::Parameter(b),
                                        ValueDefinition::BlockParameter { index, .. },
                                    ) => a == b && a == *index,
                                    _ => false,
                                };
                            if !compatible {
                                binding.problems.push(OwnerInputProblem::OriginMismatch);
                            }
                            match function.ownership_provenance.tokens.get(actual) {
                                None => binding.problems.push(OwnerInputProblem::MissingToken),
                                Some(record) if record.source != source => binding
                                    .problems
                                    .push(OwnerInputProblem::TokenSourceMismatch),
                                _ => {}
                            }
                        }
                        _ => binding.problems.push(OwnerInputProblem::AtomNotOwned),
                    }
                }
            }
            binding.inputs.push(RecordedOwnerInput {
                member: *member,
                value,
                atom,
                token,
            });
        }
        result.bundles.push(binding);
    }
    result
}

/// Establish only same-semantic-context whole-tuple predecessor alternatives.
/// Context-changing transport, nested materialized sums and constructors lack
/// complete proof here. Owner expressions reference metadata, never a live frame.
pub fn analyze_mixed_tag_guards<'a>(
    module: &'a LirModule,
    function: &'a LirFunction,
) -> Result<MixedTagGuardAnalysis<'a>> {
    let source = analyze_renamed_tag_guards(module, function)?;
    let mut analysis = MixedTagGuardAnalysis {
        source,
        origins: Vec::new(),
        nodes: Vec::new(),
        alternatives: Vec::new(),
        owner_inputs: Vec::new(),
        owner_choices: Vec::new(),
        facts: Vec::new(),
        reachable: Vec::new(),
        issues: Vec::new(),
        deferred: Vec::new(),
    };
    let count = analysis
        .source
        .groups()
        .iter()
        .map(|g| g.origin() + 1)
        .max()
        .unwrap_or(0);
    if count == 0 {
        return Ok(analysis);
    }
    let entry = function
        .entry_block
        .ok_or_else(|| invalid("entry block is absent"))?;
    let mut instruction_blocks = HashMap::new();
    for (b, data) in function.blocks.iter() {
        for inst in &data.instructions {
            instruction_blocks.insert(*inst, b);
        }
    }
    for index in 0..count {
        let identity = analysis
            .source
            .source()
            .origin(index)
            .ok_or_else(|| invalid("origin is absent"))?;
        let descriptor = match identity {
            SumGroupRenameOrigin::Entry(id) => function.abi_signature.sum_groups.get(id.descriptor),
            SumGroupRenameOrigin::CallResult(id) => {
                let authority = call_sum_group_abi(module, function, id.instruction)
                    .ok_or_else(|| invalid("call authority is absent"))?;
                verified_sum_group_abi(module, authority)
                    .ok_or_else(|| invalid("call ABI is not checked"))?
                    .sum_groups
                    .get(id.descriptor)
            }
        }
        .ok_or_else(|| invalid("descriptor is absent"))?;
        let nested_context_pending = nested_context_pending(module, descriptor.semantic_sum);
        analysis.origins.push(Origin {
            descriptor,
            identity,
            nested_context_pending,
        });
    }
    let mut candidate_nodes = Vec::new();
    for (candidate, g) in analysis.source.groups().iter().enumerate() {
        let descriptor = analysis.origins[g.origin()].descriptor;
        let location = match g.definition() {
            SumGroupRenameDefinition::BlockParameters { block, start } => {
                MixedSumLocation::Parameters { block, start }
            }
            SumGroupRenameDefinition::Original => match analysis.origins[g.origin()].identity {
                SumGroupRenameOrigin::Entry(_) => MixedSumLocation::Parameters {
                    block: entry,
                    start: descriptor.logical_range.start,
                },
                SumGroupRenameOrigin::CallResult(id) => MixedSumLocation::Call {
                    instruction: id.instruction,
                    block: *instruction_blocks
                        .get(&id.instruction)
                        .ok_or_else(|| invalid("call is not attached"))?,
                },
            },
        };
        let existing = analysis.nodes.iter().position(|n| {
            n.members.as_slice() == g.members()
                && context_equal(analysis.origins[n.context_origin].descriptor, descriptor)
        });
        let node = match existing {
            Some(n) => n,
            None => {
                let n = analysis.nodes.len();
                analysis.nodes.push(MixedSumNode {
                    members: g.members().to_vec(),
                    context_origin: g.origin(),
                    candidates: Vec::new(),
                    roots: Vec::new(),
                    location,
                    ready: false,
                    nested_context_pending: analysis.origins[g.origin()].nested_context_pending,
                    blockers: Vec::new(),
                });
                n
            }
        };
        if analysis.nodes[node].location != location {
            return Err(invalid("one exact tuple has inconsistent definitions"));
        }
        analysis.nodes[node].candidates.push(candidate);
        if g.definition() == SumGroupRenameDefinition::Original
            && !analysis.nodes[node].roots.contains(&g.origin())
        {
            analysis.nodes[node].roots.push(g.origin());
        }
        candidate_nodes.push(node);
    }
    let mut adjacent = vec![Vec::new(); function.blocks.len()];
    for (edge, record) in analysis.source.edges().iter().enumerate() {
        adjacent[record.predecessor.as_u32() as usize].push(edge);
    }
    analysis.reachable = vec![false; adjacent.len()];
    let mut pending = VecDeque::from([entry]);
    while let Some(at) = pending.pop_front() {
        let n = at.as_u32() as usize;
        if analysis.reachable[n] {
            continue;
        }
        analysis.reachable[n] = true;
        for e in &adjacent[n] {
            pending.push_back(analysis.source.edges()[*e].target);
        }
    }
    for (node, group) in analysis.nodes.iter().enumerate() {
        let MixedSumLocation::Parameters { block, start } = group.location else {
            continue;
        };
        for (edge, actual) in analysis
            .source
            .edges()
            .iter()
            .enumerate()
            .filter(|(_, e)| e.target == block)
        {
            let arguments = start..start + group.members.len();
            let values = &actual.operands[arguments.clone()];
            let parent_maps = analysis
                .source
                .incoming()
                .iter()
                .enumerate()
                .filter(|(_, m)| group.candidates.contains(&m.group) && m.edge == edge)
                .map(|(n, _)| n)
                .collect::<Vec<_>>();
            let first = *parent_maps
                .first()
                .ok_or_else(|| invalid("incoming candidate map is absent"))?;
            let whole = analysis.source.incoming()[first].whole_candidates.clone();
            if parent_maps.iter().any(|m| {
                analysis.source.incoming()[*m].arguments != arguments
                    || analysis.source.incoming()[*m].whole_candidates != whole
            }) {
                return Err(invalid("equivalent tuple maps disagree"));
            }
            let mut compatible = whole
                .iter()
                .map(|c| candidate_nodes[*c])
                .filter(|s| {
                    context_equal(
                        analysis.origins[analysis.nodes[*s].context_origin].descriptor,
                        analysis.origins[group.context_origin].descriptor,
                    )
                })
                .collect::<Vec<_>>();
            compatible.sort_unstable();
            compatible.dedup();
            if compatible.len() > 1 {
                return Err(invalid("exact semantic source is ambiguous"));
            }
            let source = compatible.first().copied();
            let problem = if values.iter().any(|v| v.changed_view) {
                Some(MixedAlternativeProblem::ChangedView)
            } else if values.iter().any(|v| !v.ssa_available) {
                Some(MixedAlternativeProblem::UnavailableSource)
            } else if source.is_none() && whole.is_empty() {
                Some(MixedAlternativeProblem::IncompleteTuple)
            } else if source.is_none() {
                Some(MixedAlternativeProblem::ContextMismatch)
            } else {
                None
            };
            let exact_case = source.and_then(|source| {
                let n = &analysis.nodes[source];
                let d = analysis.origins[n.context_origin].descriptor;
                match case_on_edge(function, actual.predecessor, actual.successor) {
                    Some((tag, value))
                        if tag == n.members[0] && value == u64::from(d.layout.tag.left) =>
                    {
                        Some(SumVariant::Left)
                    }
                    Some((tag, value))
                        if tag == n.members[0] && value == u64::from(d.layout.tag.right) =>
                    {
                        Some(SumVariant::Right)
                    }
                    _ => None,
                }
            });
            analysis.alternatives.push(MixedSumAlternative {
                destination: node,
                edge,
                arguments,
                parent_maps,
                whole_parent_candidates: whole,
                compatible_sources: compatible,
                source,
                exact_case,
                problem,
            });
        }
    }
    for (node, group) in analysis.nodes.iter_mut().enumerate() {
        if group.candidates.iter().any(|c| {
            analysis.source.groups()[*c]
                .blockers()
                .contains(&RenameLineageBlocker::LayoutView)
        }) {
            group.blockers.push(MixedSumBlocker::LayoutView);
        }
        if !analysis.reachable[block(group.location).as_u32() as usize] {
            group.blockers.push(MixedSumBlocker::Unreachable);
        }
        if let MixedSumLocation::Parameters { block: b, .. } = group.location {
            if b == entry && group.roots.is_empty() {
                group.blockers.push(MixedSumBlocker::ExternalEntry);
            }
            let incoming = analysis
                .alternatives
                .iter()
                .enumerate()
                .filter(|(_, a)| a.destination == node)
                .collect::<Vec<_>>();
            if incoming.is_empty() && group.roots.is_empty() {
                group.blockers.push(MixedSumBlocker::NoIncoming);
            }
            for (alternative, a) in incoming {
                if a.problem.is_some() {
                    group
                        .blockers
                        .push(MixedSumBlocker::Incoming { alternative });
                }
            }
        }
        group.ready = group.blockers.is_empty();
    }
    loop {
        let mut changed = false;
        for (alternative, a) in analysis.alternatives.iter().enumerate() {
            if analysis.nodes[a.destination].ready
                && a.source.is_some_and(|n| !analysis.nodes[n].ready)
            {
                analysis.nodes[a.destination].ready = false;
                analysis.nodes[a.destination]
                    .blockers
                    .push(MixedSumBlocker::SourceDependency { alternative });
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    for (node, group) in analysis.nodes.iter().enumerate() {
        for origin in &group.roots {
            for variant in [SumVariant::Left, SumVariant::Right] {
                analysis.owner_inputs.push(root_owner_inputs(
                    function,
                    node,
                    *origin,
                    analysis.origins[*origin].descriptor,
                    &group.members,
                    variant,
                ));
            }
        }
    }
    for (alternative, a) in analysis.alternatives.iter().enumerate() {
        let status = if !analysis.nodes[a.destination].ready || a.source.is_none() {
            OwnerAlternativeStatus::UnresolvedLineage
        } else if analysis.source.edges()[a.edge].operands[a.arguments.clone()]
            .iter()
            .any(|v| !v.aliases.is_empty())
        {
            OwnerAlternativeStatus::AliasCustodyUnexamined
        } else {
            OwnerAlternativeStatus::CanonicalFrameUnexamined
        };
        for variant in [SumVariant::Left, SumVariant::Right] {
            analysis.owner_choices.push(ConditionalOwnerAlternative {
                destination: a.destination,
                alternative,
                source: a.source,
                variant,
                status,
            });
        }
    }
    for node in 0..analysis.nodes.len() {
        let facts = if analysis.nodes[node].ready
            && matches!(
                analysis.nodes[node].location,
                MixedSumLocation::Parameters { .. }
            ) {
            Some(flow(&analysis, function, &adjacent, entry, node))
        } else {
            None
        };
        analysis.facts.push(facts);
    }
    let queries = renamed_operand_queries(&analysis.source, module, function)?;
    for query in &queries {
        for (node, group) in analysis.nodes.iter().enumerate() {
            if !matches!(group.location, MixedSumLocation::Parameters { .. }) {
                continue;
            }
            let d = analysis.origins[group.context_origin].descriptor;
            for (member, value) in group.members.iter().enumerate() {
                if *value != query.source.base {
                    continue;
                }
                for required in [SumVariant::Left, SumVariant::Right] {
                    if !d.layout.variant_regions[required.ordinal()]
                        .component_range
                        .contains(&member)
                    {
                        continue;
                    }
                    let deferred = if !group.ready {
                        Some(MixedDeferredReason::UnresolvedLineage)
                    } else if group.nested_context_pending {
                        Some(MixedDeferredReason::NestedContext)
                    } else if query.source.changed_view {
                        Some(MixedDeferredReason::ChangedView)
                    } else if matches!(
                        query.role,
                        OperandRole::CallArgument { .. }
                            | OperandRole::ReturnValue { .. }
                            | OperandRole::EdgeArgument { .. }
                            | OperandRole::AggregateLane { .. }
                            | OperandRole::SumConsumeLane { .. }
                    ) {
                        Some(MixedDeferredReason::Carrier)
                    } else {
                        None
                    };
                    if let Some(reason) = deferred {
                        analysis.deferred.push(DeferredMixedUse {
                            node,
                            site: query.site,
                            value: query.source.value,
                            role: query.role,
                            reason,
                        });
                        continue;
                    }
                    let state = if !analysis.reachable[query.block.as_u32() as usize] {
                        CallResultTagState::Unreachable
                    } else if query.source.ssa_available {
                        observed(
                            group,
                            analysis.facts[node].as_ref().unwrap(),
                            &analysis.reachable,
                            query.block,
                        )
                    } else {
                        CallResultTagState::Unavailable
                    };
                    if state != CallResultTagState::Unreachable
                        && state != CallResultTagState::Refined(required)
                    {
                        analysis.issues.push(MixedTagGuardIssue {
                            node,
                            site: query.site,
                            value: query.source.value,
                            role: query.role,
                            required,
                            observed: state,
                        });
                    }
                }
            }
        }
    }
    Ok(analysis)
}

// PROPOSED: internal immutable bridge for carrier value/guard observations.
// It reuses the existing equations; it issues no ownership or read capability.
impl<'a> MixedTagGuardAnalysis<'a> {
    pub(super) fn carrier_context(&self, node: usize) -> Option<&'a SumGroupDescriptor> {
        Some(self.origins[self.nodes.get(node)?.context_origin].descriptor)
    }

    pub(super) fn carrier_facts(
        &self,
        function: &LirFunction,
    ) -> Result<(Vec<Option<Vec<u8>>>, Vec<bool>)> {
        if !std::ptr::eq(self.source.source().source().entry().function(), function) {
            return Err(invalid("carrier source differs"));
        }
        if self.nodes.is_empty() {
            return Ok((Vec::new(), Vec::new()));
        }
        let entry = function
            .entry_block
            .ok_or_else(|| invalid("carrier entry is absent"))?;
        let mut adjacent = vec![Vec::new(); function.blocks.len()];
        for (index, edge) in self.source.edges().iter().enumerate() {
            adjacent[edge.predecessor.as_u32() as usize].push(index);
        }
        let facts = self
            .nodes
            .iter()
            .enumerate()
            .map(|(node, group)| {
                group
                    .ready
                    .then(|| flow(self, function, &adjacent, entry, node))
            })
            .collect();
        Ok((facts, self.reachable.clone()))
    }
}

pub(super) fn carrier_context_equal(a: &SumGroupDescriptor, b: &SumGroupDescriptor) -> bool {
    context_equal(a, b)
}

// PROPOSED: metadata projections for actual renamed tuples, not new root or
// issuer declarations. The original-only parent owner-input table is unchanged.
impl<'a> MixedTagGuardAnalysis<'a> {
    pub(super) fn node_owner_inputs(
        &self,
        function: &LirFunction,
        node: usize,
    ) -> Result<Vec<RootVariantOwnerInputs>> {
        if !std::ptr::eq(self.source.source().source().entry().function(), function) {
            return Err(invalid("node owner-input source differs"));
        }
        let group = self
            .nodes
            .get(node)
            .ok_or_else(|| invalid("node owner-input node is absent"))?;
        let mut origins = Vec::new();
        for candidate in &group.candidates {
            let origin = self.source.groups()[*candidate].origin();
            if !context_equal(
                self.origins[group.context_origin].descriptor,
                self.origins[origin].descriptor,
            ) {
                return Err(invalid("node owner-input semantic context differs"));
            }
            if !origins.contains(&origin) {
                origins.push(origin);
            }
        }
        let mut inputs = Vec::new();
        for origin in origins {
            for variant in [SumVariant::Left, SumVariant::Right] {
                inputs.push(root_owner_inputs(
                    function,
                    node,
                    origin,
                    self.origins[origin].descriptor,
                    &group.members,
                    variant,
                ));
            }
        }
        Ok(inputs)
    }
}
