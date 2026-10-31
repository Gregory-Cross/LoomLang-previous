//! PROPOSED: actual incoming dependency maps and same-origin phi Case diagnostics.
//! Not complete K03/K04, conversion/carrier/custody/liveness or activation proof.
use super::operand_uses::{visit_instruction, visit_terminator};
use super::{
    CallResultTagState, EntryGuardSite, OperandRole, SumGroupPotentialRenames,
    SumGroupRenameDefinition, SumGroupRenameOrigin, analyze_sum_group_potential_renames,
    call_sum_group_abi, semantic_successor_edges, verified_sum_group_abi,
};
use crate::lir::function::{LirFunction, ValueDefinition};
use crate::lir::ids::{BlockId, InstId, ValueId};
use crate::lir::inst::{Instruction, SumVariant, Terminator};
use crate::lir::module::LirModule;
use crate::lir::types::SumGroupDescriptor;
use anyhow::{Result, anyhow};
use std::collections::{HashMap, HashSet, VecDeque};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenameAliasStep {
    pub value: ValueId,
    pub source: ValueId,
    pub instruction: InstId,
}

/// Exact dependency links only. These flags are computed observations, not
/// caller assertions, valid conversions, owner state or a read capability.
#[derive(Clone, Debug)]
pub struct RenameOperandSource {
    pub value: ValueId,
    pub base: ValueId,
    pub aliases: Vec<RenameAliasStep>,
    pub changed_view: bool,
    pub ssa_available: bool,
    pub coordinates: Vec<RenameCoordinate>,
}

pub struct RenameIncomingEdge {
    pub predecessor: BlockId,
    pub successor: usize,
    pub target: BlockId,
    pub operands: Vec<RenameOperandSource>,
    guard: Option<(ValueId, u64)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenameCoordinate {
    pub group: usize,
    pub member: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenameMappingProblem {
    Untracked,
    Partial,
    Spliced,
    ForeignOrigin,
    ChangedView,
    UnavailableSource,
}

pub struct RenameIncomingMap {
    pub group: usize,
    pub edge: usize,
    pub arguments: Range<usize>,
    pub source: Option<usize>,
    pub whole_candidates: Vec<usize>,
    pub coordinates: Vec<Vec<RenameCoordinate>>,
    pub problem: Option<RenameMappingProblem>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenameLineageBlocker {
    Incoming { mapping: usize },
    SourceDependency { mapping: usize },
    LayoutView,
    ExternalEntry,
    NoIncoming,
    UnreachableDefinition,
}

pub struct CheckedRenameCandidate {
    origin: usize,
    definition: SumGroupRenameDefinition,
    block: BlockId,
    start: Option<usize>,
    members: Vec<ValueId>,
    lineage_ready: bool,
    blockers: Vec<RenameLineageBlocker>,
}

impl CheckedRenameCandidate {
    pub fn origin(&self) -> usize {
        self.origin
    }
    pub fn definition(&self) -> SumGroupRenameDefinition {
        self.definition
    }
    pub fn members(&self) -> &[ValueId] {
        &self.members
    }
    pub fn lineage_ready(&self) -> bool {
        self.lineage_ready
    }
    pub fn blockers(&self) -> &[RenameLineageBlocker] {
        &self.blockers
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenamedTagGuardIssue {
    pub group: usize,
    pub site: EntryGuardSite,
    pub value: ValueId,
    pub role: OperandRole,
    pub required: SumVariant,
    pub observed: CallResultTagState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenamedUseDeferredReason {
    UnresolvedLineage,
    ChangedView,
    Carrier,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeferredRenamedUse {
    pub group: usize,
    pub site: EntryGuardSite,
    pub value: ValueId,
    pub role: OperandRole,
    pub reason: RenamedUseDeferredReason,
}

struct Origin<'a> {
    descriptor: &'a SumGroupDescriptor,
}
#[derive(Clone, Copy)]
struct Position {
    block: BlockId,
    index: usize,
}

/// All parent diagnostics remain. lineage_ready means only that this exact
/// same-origin whole-tuple equation passed, under existing full LIR prerequisites.
/// It is never complete function/type/owner/read or validator authority.
pub struct RenamedTagGuardAnalysis<'a> {
    source: SumGroupPotentialRenames<'a>,
    origins: Vec<Origin<'a>>,
    groups: Vec<CheckedRenameCandidate>,
    edges: Vec<RenameIncomingEdge>,
    incoming: Vec<RenameIncomingMap>,
    facts: Vec<Option<Vec<u8>>>,
    reachable: Vec<bool>,
    issues: Vec<RenamedTagGuardIssue>,
    deferred: Vec<DeferredRenamedUse>,
}

impl<'a> RenamedTagGuardAnalysis<'a> {
    pub fn source(&self) -> &SumGroupPotentialRenames<'a> {
        &self.source
    }
    pub fn groups(&self) -> &[CheckedRenameCandidate] {
        &self.groups
    }
    pub fn edges(&self) -> &[RenameIncomingEdge] {
        &self.edges
    }
    pub fn incoming(&self) -> &[RenameIncomingMap] {
        &self.incoming
    }
    pub fn issues(&self) -> &[RenamedTagGuardIssue] {
        &self.issues
    }
    pub fn deferred_uses(&self) -> &[DeferredRenamedUse] {
        &self.deferred
    }
    pub fn state_at(&self, group: usize, block: BlockId) -> Option<CallResultTagState> {
        let candidate = self.groups.get(group)?;
        let facts = self.facts.get(group)?.as_ref()?;
        self.reachable.get(block.as_u32() as usize)?;
        Some(observed(candidate, facts, &self.reachable, block))
    }
}

fn invalid(reason: &str) -> anyhow::Error {
    anyhow!("P3B2B2RenamedTagGuard: {reason}")
}

fn trace(
    function: &LirFunction,
    module: &LirModule,
    value: ValueId,
) -> Result<RenameOperandSource> {
    let mut current = value;
    let mut seen = HashSet::new();
    let mut result = RenameOperandSource {
        value,
        base: value,
        aliases: Vec::new(),
        changed_view: false,
        ssa_available: false,
        coordinates: Vec::new(),
    };
    loop {
        let data = function
            .values
            .get(current)
            .ok_or_else(|| invalid("operand is absent"))?;
        let candidate = match data.definition {
            ValueDefinition::OwnershipAlias { retain, source } => Some((retain, source, false)),
            ValueDefinition::InstructionResult { instruction, index } => match function
                .instructions
                .get(instruction)
                .map(|data| &data.operation)
            {
                Some(Instruction::BorrowProjection { value }) => {
                    if index != 0 {
                        return Err(invalid("borrow result index is not zero"));
                    }
                    Some((instruction, *value, true))
                }
                _ => None,
            },
            _ => None,
        };
        let Some((instruction, source, borrow)) = candidate else {
            result.base = current;
            break;
        };
        if !seen.insert(current) {
            return Err(invalid("alias dependency cycle"));
        }
        let operation = function
            .instructions
            .get(instruction)
            .ok_or_else(|| invalid("alias instruction is absent"))?;
        let source_data = function
            .values
            .get(source)
            .ok_or_else(|| invalid("alias source is absent"))?;
        let exact = match (&operation.operation, borrow) {
            (Instruction::BorrowProjection { value }, true)
            | (Instruction::Retain { value }, false) => *value == source,
            _ => false,
        };
        if !exact
            || operation.results.as_slice() != [current]
            || module
                .representations
                .entries
                .get(data.representation)
                .is_none()
            || module
                .representations
                .entries
                .get(source_data.representation)
                .is_none()
        {
            return Err(invalid("alias dependency is not exact"));
        }
        result.changed_view |= data.lir_type != source_data.lir_type
            || data.representation != source_data.representation;
        result.aliases.push(RenameAliasStep {
            value: current,
            source,
            instruction,
        });
        current = source;
    }
    Ok(result)
}

fn walk(
    edges: &[RenameIncomingEdge],
    adjacent: &[Vec<usize>],
    entry: BlockId,
    blocked: Option<BlockId>,
) -> Vec<bool> {
    let mut seen = vec![false; adjacent.len()];
    let mut pending = VecDeque::new();
    if blocked != Some(entry) {
        pending.push_back(entry);
    }
    while let Some(block) = pending.pop_front() {
        let n = block.as_u32() as usize;
        if seen[n] {
            continue;
        }
        seen[n] = true;
        for edge in &adjacent[n] {
            let target = edges[*edge].target;
            if blocked != Some(target) {
                pending.push_back(target);
            }
        }
    }
    seen
}

fn value_position(
    function: &LirFunction,
    value: ValueId,
    positions: &HashMap<InstId, Position>,
) -> Option<(Position, bool)> {
    let data = function.values.get(value)?;
    match data.definition {
        ValueDefinition::BlockParameter { block, index } => {
            (function.blocks.get(block)?.params.get(usize::from(index)) == Some(&value))
                .then_some((Position { block, index: 0 }, true))
        }
        ValueDefinition::InstructionResult { instruction, index } => (function
            .instructions
            .get(instruction)?
            .results
            .get(usize::from(index))
            == Some(&value))
        .then(|| positions.get(&instruction).copied().map(|p| (p, false)))
        .flatten(),
        ValueDefinition::OwnershipAlias { retain, .. } => {
            (function.instructions.get(retain)?.results.as_slice() == [value])
                .then(|| positions.get(&retain).copied().map(|p| (p, false)))
                .flatten()
        }
    }
}

fn available(
    function: &LirFunction,
    value: ValueId,
    at: Position,
    positions: &HashMap<InstId, Position>,
    edges: &[RenameIncomingEdge],
    adjacent: &[Vec<usize>],
    entry: BlockId,
    reachable: &[bool],
    bypass: &mut HashMap<BlockId, Vec<bool>>,
) -> bool {
    if !reachable[at.block.as_u32() as usize] {
        return false;
    }
    let Some((definition, parameter)) = value_position(function, value, positions) else {
        return false;
    };
    if !reachable[definition.block.as_u32() as usize] {
        return false;
    }
    if definition.block == at.block {
        return parameter || definition.index < at.index;
    }
    let without = bypass
        .entry(definition.block)
        .or_insert_with(|| walk(edges, adjacent, entry, Some(definition.block)));
    !without[at.block.as_u32() as usize]
}

fn trace_available(
    trace: &RenameOperandSource,
    function: &LirFunction,
    at: Position,
    positions: &HashMap<InstId, Position>,
    edges: &[RenameIncomingEdge],
    adjacent: &[Vec<usize>],
    entry: BlockId,
    reachable: &[bool],
    bypass: &mut HashMap<BlockId, Vec<bool>>,
) -> bool {
    if !available(
        function,
        trace.value,
        at,
        positions,
        edges,
        adjacent,
        entry,
        reachable,
        bypass,
    ) {
        return false;
    }
    trace.aliases.iter().all(|step| {
        positions.get(&step.instruction).is_some_and(|position| {
            available(
                function,
                step.source,
                *position,
                positions,
                edges,
                adjacent,
                entry,
                reachable,
                bypass,
            )
        })
    })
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

fn facts_for(
    analysis: &RenamedTagGuardAnalysis<'_>,
    adjacent: &[Vec<usize>],
    entry: BlockId,
    group: usize,
) -> Vec<u8> {
    let candidate = &analysis.groups[group];
    let descriptor = analysis.origins[candidate.origin].descriptor;
    let tag = candidate.members[0];
    let mut facts = vec![0; adjacent.len()];
    facts[entry.as_u32() as usize] = 1;
    let mut pending = VecDeque::from([entry]);
    while let Some(block) = pending.pop_front() {
        // Every phi execution binds a fresh complete tuple. Previous execution
        // refinements do not authorize this execution's payloads.
        let output = if block == candidate.block {
            6
        } else {
            facts[block.as_u32() as usize]
        };
        for edge in &adjacent[block.as_u32() as usize] {
            let edge = &analysis.edges[*edge];
            let mask = match edge.guard {
                Some((value, case))
                    if value == tag && case == u64::from(descriptor.layout.tag.left) =>
                {
                    3
                }
                Some((value, case))
                    if value == tag && case == u64::from(descriptor.layout.tag.right) =>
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

fn observed(
    group: &CheckedRenameCandidate,
    facts: &[u8],
    reachable: &[bool],
    block: BlockId,
) -> CallResultTagState {
    let index = block.as_u32() as usize;
    if !reachable[index] {
        return CallResultTagState::Unreachable;
    }
    decode(if group.block == block {
        6
    } else {
        facts[index]
    })
}

fn use_value(
    analysis: &mut RenamedTagGuardAnalysis<'_>,
    function: &LirFunction,
    module: &LirModule,
    value: ValueId,
    role: OperandRole,
    site: EntryGuardSite,
    at: Position,
    positions: &HashMap<InstId, Position>,
    adjacent: &[Vec<usize>],
    entry: BlockId,
    bypass: &mut HashMap<BlockId, Vec<bool>>,
) -> Result<()> {
    let traced = trace(function, module, value)?;
    let ssa = trace_available(
        &traced,
        function,
        at,
        positions,
        &analysis.edges,
        adjacent,
        entry,
        &analysis.reachable,
        bypass,
    );
    for (group, candidate) in analysis.groups.iter().enumerate() {
        if candidate.definition == SumGroupRenameDefinition::Original {
            continue;
        }
        for (member, source) in candidate.members.iter().enumerate() {
            if *source != traced.base {
                continue;
            }
            let layout = &analysis.origins[candidate.origin].descriptor.layout;
            for required in [SumVariant::Left, SumVariant::Right] {
                if !layout.variant_regions[required.ordinal()]
                    .component_range
                    .contains(&member)
                {
                    continue;
                }
                let deferred = if !candidate.lineage_ready {
                    Some(RenamedUseDeferredReason::UnresolvedLineage)
                } else if traced.changed_view {
                    Some(RenamedUseDeferredReason::ChangedView)
                } else if matches!(
                    role,
                    OperandRole::CallArgument { .. }
                        | OperandRole::ReturnValue { .. }
                        | OperandRole::EdgeArgument { .. }
                        | OperandRole::AggregateLane { .. }
                        | OperandRole::SumConsumeLane { .. }
                ) {
                    Some(RenamedUseDeferredReason::Carrier)
                } else {
                    None
                };
                if let Some(reason) = deferred {
                    analysis.deferred.push(DeferredRenamedUse {
                        group,
                        site,
                        value,
                        role,
                        reason,
                    });
                    continue;
                }
                let state = if ssa {
                    observed(
                        candidate,
                        analysis.facts[group].as_ref().unwrap(),
                        &analysis.reachable,
                        at.block,
                    )
                } else {
                    CallResultTagState::Unavailable
                };
                if !matches!(state, CallResultTagState::Unreachable)
                    && state != CallResultTagState::Refined(required)
                {
                    analysis.issues.push(RenamedTagGuardIssue {
                        group,
                        site,
                        value,
                        role,
                        required,
                        observed: state,
                    });
                }
            }
        }
    }
    Ok(())
}

/// Same-origin complete-tuple lineage plus renamed-tag Case diagnostics only.
/// All origins/candidate hypotheses come from checked original ABI groups;
/// member-coordinate discovery is not a semantic/owner grant. Every actual
/// incoming edge must map one complete source tuple with the same origin.
/// General mixed-origin K04, constructors, nested contexts, view conversion,
/// carrier semantics, Transferred/liveness and activation remain deferred.
pub fn analyze_renamed_tag_guards<'a>(
    module: &'a LirModule,
    function: &'a LirFunction,
) -> Result<RenamedTagGuardAnalysis<'a>> {
    let source = analyze_sum_group_potential_renames(module, function)?;
    let mut analysis = RenamedTagGuardAnalysis {
        source,
        origins: Vec::new(),
        groups: Vec::new(),
        edges: Vec::new(),
        incoming: Vec::new(),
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
    let mut positions = HashMap::new();
    for (block, data) in function.blocks.iter() {
        for (index, instruction) in data.instructions.iter().enumerate() {
            if positions
                .insert(*instruction, Position { block, index })
                .is_some()
            {
                return Err(invalid("instruction attached more than once"));
            }
        }
    }
    for origin in 0..count {
        let descriptor = match analysis
            .source
            .origin(origin)
            .ok_or_else(|| invalid("origin is absent"))?
        {
            SumGroupRenameOrigin::Entry(identity) => {
                function.abi_signature.sum_groups.get(identity.descriptor)
            }
            SumGroupRenameOrigin::CallResult(identity) => {
                let authority = call_sum_group_abi(module, function, identity.instruction)
                    .ok_or_else(|| invalid("call authority is absent"))?;
                verified_sum_group_abi(module, authority)
                    .ok_or_else(|| invalid("call ABI is not checked"))?
                    .sum_groups
                    .get(identity.descriptor)
            }
        }
        .ok_or_else(|| invalid("origin descriptor is absent"))?;
        analysis.origins.push(Origin { descriptor });
    }
    for group in analysis.source.groups() {
        let (block, start) = match group.definition() {
            SumGroupRenameDefinition::BlockParameters { block, start } => (block, Some(start)),
            SumGroupRenameDefinition::Original => {
                match analysis.source.origin(group.origin()).unwrap() {
                    SumGroupRenameOrigin::Entry(identity) => (
                        entry,
                        Some(
                            function.abi_signature.sum_groups[identity.descriptor]
                                .logical_range
                                .start,
                        ),
                    ),
                    SumGroupRenameOrigin::CallResult(identity) => (
                        positions
                            .get(&identity.instruction)
                            .ok_or_else(|| invalid("call is not attached"))?
                            .block,
                        None,
                    ),
                }
            }
        };
        analysis.groups.push(CheckedRenameCandidate {
            origin: group.origin(),
            definition: group.definition(),
            block,
            start,
            members: group.members().to_vec(),
            lineage_ready: false,
            blockers: Vec::new(),
        });
    }
    let mut adjacent = vec![Vec::new(); function.blocks.len()];
    for (block, data) in function.blocks.iter() {
        let terminal = &data
            .terminator
            .as_ref()
            .ok_or_else(|| invalid("terminator is absent"))?
            .operation;
        for (successor, (target, args)) in
            semantic_successor_edges(terminal).into_iter().enumerate()
        {
            let parameters = &function
                .blocks
                .get(target)
                .ok_or_else(|| invalid("edge target is absent"))?
                .params;
            if parameters.len() != args.len() {
                return Err(invalid("edge arity differs"));
            }
            let mut operands = Vec::new();
            for (index, (argument, parameter)) in args.iter().zip(parameters).enumerate() {
                let actual = function
                    .values
                    .get(*argument)
                    .ok_or_else(|| invalid("edge argument is absent"))?;
                let expected = function
                    .values
                    .get(*parameter)
                    .ok_or_else(|| invalid("edge parameter is absent"))?;
                if expected.definition
                    != (ValueDefinition::BlockParameter {
                        block: target,
                        index: u16::try_from(index)
                            .map_err(|_| invalid("parameter index exceeds its representation"))?,
                    })
                    || actual.lir_type != expected.lir_type
                    || actual.representation != expected.representation
                {
                    return Err(invalid("edge SSA/type/representation differs"));
                }
                operands.push(trace(function, module, *argument)?);
            }
            let guard = match terminal {
                Terminator::Switch {
                    discriminant, arms, ..
                } => arms.get(successor).map(|arm| (*discriminant, arm.value)),
                _ => None,
            };
            adjacent[block.as_u32() as usize].push(analysis.edges.len());
            analysis.edges.push(RenameIncomingEdge {
                predecessor: block,
                successor,
                target,
                operands,
                guard,
            });
        }
    }
    analysis.reachable = walk(&analysis.edges, &adjacent, entry, None);
    let mut bypass = HashMap::new();
    for edge in 0..analysis.edges.len() {
        let at = Position {
            block: analysis.edges[edge].predecessor,
            index: usize::MAX,
        };
        for slot in 0..analysis.edges[edge].operands.len() {
            let ready = trace_available(
                &analysis.edges[edge].operands[slot],
                function,
                at,
                &positions,
                &analysis.edges,
                &adjacent,
                entry,
                &analysis.reachable,
                &mut bypass,
            );
            analysis.edges[edge].operands[slot].ssa_available = ready;
        }
    }
    // Enumerate every coordinate-supported window, including all-bad splices.
    // These are hypotheses only; no first member can establish a group.
    let mut cursor = 0;
    while cursor < analysis.groups.len() {
        let origin = analysis.groups[cursor].origin;
        let source_members = analysis.groups[cursor].members.clone();
        let width = source_members.len();
        if width == 0 {
            return Err(invalid("empty group tuple"));
        }
        for edge in &analysis.edges {
            for (argument, operand) in edge.operands.iter().enumerate() {
                for (member, value) in source_members.iter().enumerate() {
                    if operand.base != *value || argument < member {
                        continue;
                    }
                    let start = argument - member;
                    let Some(members) = function.blocks[edge.target]
                        .params
                        .get(start..start.saturating_add(width))
                    else {
                        continue;
                    };
                    if !analysis
                        .groups
                        .iter()
                        .any(|g| g.origin == origin && g.members.as_slice() == members)
                    {
                        analysis.groups.push(CheckedRenameCandidate {
                            origin,
                            definition: SumGroupRenameDefinition::BlockParameters {
                                block: edge.target,
                                start,
                            },
                            block: edge.target,
                            start: Some(start),
                            members: members.to_vec(),
                            lineage_ready: false,
                            blockers: Vec::new(),
                        });
                    }
                }
            }
        }
        cursor += 1;
    }
    for edge in &mut analysis.edges {
        for operand in &mut edge.operands {
            let base = operand.base;
            operand.coordinates = analysis
                .groups
                .iter()
                .enumerate()
                .flat_map(|(group, g)| {
                    g.members
                        .iter()
                        .enumerate()
                        .filter_map(move |(member, value)| {
                            (*value == base).then_some(RenameCoordinate { group, member })
                        })
                })
                .collect();
        }
    }
    for (group, candidate) in analysis.groups.iter().enumerate() {
        let Some(start) = candidate.start else {
            continue;
        };
        for (edge, incoming) in analysis
            .edges
            .iter()
            .enumerate()
            .filter(|(_, edge)| edge.target == candidate.block)
        {
            let arguments = start..start + candidate.members.len();
            let values = &incoming.operands[arguments.clone()];
            let whole_candidates = analysis
                .groups
                .iter()
                .enumerate()
                .filter(|(_, g)| {
                    g.members.len() == values.len()
                        && values.iter().zip(&g.members).all(|(v, m)| v.base == *m)
                })
                .map(|(n, _)| n)
                .collect::<Vec<_>>();
            let sources = whole_candidates
                .iter()
                .copied()
                .filter(|n| analysis.groups[*n].origin == candidate.origin)
                .collect::<Vec<_>>();
            if sources.len() > 1 {
                return Err(invalid("same-origin complete tuple is ambiguous"));
            }
            let coordinates = values
                .iter()
                .map(|value| value.coordinates.clone())
                .collect::<Vec<_>>();
            let problem = if values.iter().any(|v| v.changed_view) {
                Some(RenameMappingProblem::ChangedView)
            } else if values.iter().any(|v| !v.ssa_available) {
                Some(RenameMappingProblem::UnavailableSource)
            } else if sources.is_empty() && !whole_candidates.is_empty() {
                Some(RenameMappingProblem::ForeignOrigin)
            } else if sources.is_empty() && coordinates.iter().all(Vec::is_empty) {
                Some(RenameMappingProblem::Untracked)
            } else if sources.is_empty() && coordinates.iter().any(Vec::is_empty) {
                Some(RenameMappingProblem::Partial)
            } else if sources.is_empty() {
                Some(RenameMappingProblem::Spliced)
            } else {
                None
            };
            analysis.incoming.push(RenameIncomingMap {
                group,
                edge,
                arguments,
                source: sources.first().copied(),
                whole_candidates,
                coordinates,
                problem,
            });
        }
    }
    for (group, candidate) in analysis.groups.iter_mut().enumerate() {
        let descriptor = analysis.origins[candidate.origin].descriptor;
        if candidate.members.len() != descriptor.logical.len()
            || candidate
                .members
                .iter()
                .zip(&descriptor.logical)
                .any(|(v, expected)| {
                    let actual = &function.values[*v];
                    actual.lir_type != expected.ty
                        || actual.representation != expected.representation
                })
        {
            candidate.blockers.push(RenameLineageBlocker::LayoutView);
        }
        if !analysis.reachable[candidate.block.as_u32() as usize] {
            candidate
                .blockers
                .push(RenameLineageBlocker::UnreachableDefinition);
        }
        if candidate.definition != SumGroupRenameDefinition::Original && candidate.block == entry {
            candidate.blockers.push(RenameLineageBlocker::ExternalEntry);
        }
        let incoming = analysis
            .incoming
            .iter()
            .enumerate()
            .filter(|(_, map)| map.group == group)
            .collect::<Vec<_>>();
        if candidate.definition != SumGroupRenameDefinition::Original && incoming.is_empty() {
            candidate.blockers.push(RenameLineageBlocker::NoIncoming);
        }
        for (mapping, map) in incoming {
            if map.problem.is_some() {
                candidate
                    .blockers
                    .push(RenameLineageBlocker::Incoming { mapping });
            }
        }
        candidate.lineage_ready = candidate.blockers.is_empty();
    }
    // Greatest closed subset. Availability/dominance prevents an undefined
    // cyclic bootstrap; each real execution starts from an ABI birth or an
    // earlier complete parameter binding. This supplies no Own(g,t) proof.
    loop {
        let mut changed = false;
        for (mapping, map) in analysis.incoming.iter().enumerate() {
            if analysis.groups[map.group].lineage_ready
                && map
                    .source
                    .is_some_and(|source| !analysis.groups[source].lineage_ready)
            {
                analysis.groups[map.group].lineage_ready = false;
                analysis.groups[map.group]
                    .blockers
                    .push(RenameLineageBlocker::SourceDependency { mapping });
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    for group in 0..analysis.groups.len() {
        let facts = if analysis.groups[group].lineage_ready
            && analysis.groups[group].definition != SumGroupRenameDefinition::Original
        {
            Some(facts_for(&analysis, &adjacent, entry, group))
        } else {
            None
        };
        analysis.facts.push(facts);
    }
    for (block, data) in function.blocks.iter() {
        for (index, instruction) in data.instructions.iter().enumerate() {
            let operation = &function
                .instructions
                .get(*instruction)
                .ok_or_else(|| invalid("attached instruction is absent"))?
                .operation;
            let mut outcome = Ok(());
            visit_instruction(operation, |value, role| {
                if outcome.is_ok() {
                    outcome = use_value(
                        &mut analysis,
                        function,
                        module,
                        value,
                        role,
                        EntryGuardSite::Instruction {
                            block,
                            instruction: *instruction,
                        },
                        Position { block, index },
                        &positions,
                        &adjacent,
                        entry,
                        &mut bypass,
                    );
                }
            });
            outcome?;
        }
        let terminal = &data.terminator.as_ref().unwrap().operation;
        let mut outcome = Ok(());
        visit_terminator(terminal, |value, role| {
            if outcome.is_ok() {
                let site = match role {
                    OperandRole::EdgeArgument { successor, .. } => {
                        EntryGuardSite::Edge { block, successor }
                    }
                    _ => EntryGuardSite::Terminator { block },
                };
                outcome = use_value(
                    &mut analysis,
                    function,
                    module,
                    value,
                    role,
                    site,
                    Position {
                        block,
                        index: usize::MAX,
                    },
                    &positions,
                    &adjacent,
                    entry,
                    &mut bypass,
                );
            }
        });
        outcome?;
    }
    Ok(analysis)
}

// PROPOSED: internal source-bound query adapter for the mixed-origin successor.
pub(super) struct RenamedOperandQuery {
    pub site: EntryGuardSite,
    pub role: OperandRole,
    pub block: BlockId,
    pub source: RenameOperandSource,
}

pub(super) fn renamed_operand_queries(
    analysis: &RenamedTagGuardAnalysis<'_>,
    module: &LirModule,
    function: &LirFunction,
) -> Result<Vec<RenamedOperandQuery>> {
    if !std::ptr::eq(analysis.source.source().entry().module(), module)
        || !std::ptr::eq(analysis.source.source().entry().function(), function)
    {
        return Err(invalid("operand query source differs"));
    }
    if analysis.groups.is_empty() {
        return Ok(Vec::new());
    }
    let entry = function
        .entry_block
        .ok_or_else(|| invalid("entry block is absent"))?;
    let mut positions = HashMap::new();
    for (block, data) in function.blocks.iter() {
        for (index, instruction) in data.instructions.iter().enumerate() {
            if positions
                .insert(*instruction, Position { block, index })
                .is_some()
            {
                return Err(invalid("instruction attached more than once"));
            }
        }
    }
    let mut adjacent = vec![Vec::new(); function.blocks.len()];
    for (index, edge) in analysis.edges.iter().enumerate() {
        adjacent[edge.predecessor.as_u32() as usize].push(index);
    }
    let mut bypass = HashMap::new();
    let mut queries = Vec::new();
    for (block, data) in function.blocks.iter() {
        for (index, instruction) in data.instructions.iter().enumerate() {
            let operation = &function
                .instructions
                .get(*instruction)
                .ok_or_else(|| invalid("attached instruction is absent"))?
                .operation;
            let mut result: Result<()> = Ok(());
            visit_instruction(operation, |value, role| {
                if result.is_err() {
                    return;
                }
                result = (|| {
                    let mut source = trace(function, module, value)?;
                    source.ssa_available = trace_available(
                        &source,
                        function,
                        Position { block, index },
                        &positions,
                        &analysis.edges,
                        &adjacent,
                        entry,
                        &analysis.reachable,
                        &mut bypass,
                    );
                    queries.push(RenamedOperandQuery {
                        site: EntryGuardSite::Instruction {
                            block,
                            instruction: *instruction,
                        },
                        role,
                        block,
                        source,
                    });
                    Ok(())
                })();
            });
            result?;
        }
        let terminal = &data
            .terminator
            .as_ref()
            .ok_or_else(|| invalid("terminator is absent"))?
            .operation;
        let mut result: Result<()> = Ok(());
        visit_terminator(terminal, |value, role| {
            if result.is_err() {
                return;
            }
            result = (|| {
                let mut source = trace(function, module, value)?;
                source.ssa_available = trace_available(
                    &source,
                    function,
                    Position {
                        block,
                        index: usize::MAX,
                    },
                    &positions,
                    &analysis.edges,
                    &adjacent,
                    entry,
                    &analysis.reachable,
                    &mut bypass,
                );
                let site = match role {
                    OperandRole::EdgeArgument { successor, .. } => {
                        EntryGuardSite::Edge { block, successor }
                    }
                    _ => EntryGuardSite::Terminator { block },
                };
                queries.push(RenamedOperandQuery {
                    site,
                    role,
                    block,
                    source,
                });
                Ok(())
            })();
        });
        result?;
    }
    Ok(queries)
}
