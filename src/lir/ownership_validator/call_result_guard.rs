//! PROPOSED: original call-result and Retain/BorrowProjection dependency diagnostics.
//! This is a bounded component, not complete K03/N2 or validated-LIR authority.
//! Phi/constructor roots, nested contexts, custody/liveness and activation remain.
use super::operand_uses::{OperandRole, visit_instruction, visit_terminator};
use super::{
    EntryGuardSite, EntryTagGuardAnalysis, SumGroupAbi, analyze_entry_tag_guards,
    call_sum_group_abi, semantic_successor_edges, verified_sum_group_abi,
};
use crate::lir::function::{LirFunction, ValueDefinition};
use crate::lir::ids::{BlockId, InstId, ValueId};
use crate::lir::inst::{Instruction, SumVariant, Terminator};
use crate::lir::module::LirModule;
use crate::lir::types::{SumGroupBoundary, SumGroupDescriptor};
use crate::pcg::ids::SemanticObjectId;
use anyhow::{Result, anyhow};
use std::collections::{HashMap, HashSet, VecDeque};

const ABSENT: u8 = 1;
const LEFT: u8 = 2;
const RIGHT: u8 = 4;
const UNKNOWN: u8 = LEFT | RIGHT;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallResultGroupIdentity {
    pub instruction: InstId,
    pub descriptor: usize,
    pub semantic_root: SemanticObjectId,
    pub semantic_sum: SemanticObjectId,
    pub tag: ValueId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallResultTagState {
    Unavailable,
    Unrefined,
    Refined(SumVariant),
    Contradictory,
    Unreachable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallResultAliasKind {
    Retain,
    BorrowProjection,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallResultAlias {
    pub value: ValueId,
    pub source: ValueId,
    pub instruction: InstId,
    pub kind: CallResultAliasKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallResultGuardIssue {
    pub site: EntryGuardSite,
    pub value: ValueId,
    pub role: OperandRole,
    pub group: CallResultGroupIdentity,
    pub required: SumVariant,
    pub observed: CallResultTagState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallResultDeferredReason {
    AggregateCarrier,
    SumConsumeCarrier,
    EdgeRename,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeferredCallResultUse {
    pub site: EntryGuardSite,
    pub value: ValueId,
    pub role: OperandRole,
    pub group: CallResultGroupIdentity,
    pub reason: CallResultDeferredReason,
}

#[derive(Clone, Copy)]
struct Position {
    block: BlockId,
    index: usize,
}

#[derive(Clone, Copy)]
struct Edge {
    target: BlockId,
    guard: Option<(ValueId, u64)>,
}

struct Root<'a> {
    identity: CallResultGroupIdentity,
    descriptor: &'a SumGroupDescriptor,
    members: Vec<ValueId>,
    birth: Position,
}

/// Immutable source-bound diagnostics. Empty issues do not cover other origins,
/// ownership transfer, liveness, deferred carriers or full function validity.
pub struct CallResultTagGuardAnalysis<'a> {
    entry: EntryTagGuardAnalysis<'a>,
    roots: Vec<Root<'a>>,
    facts: Vec<Vec<u8>>,
    reachable: Vec<bool>,
    positions: HashMap<InstId, Position>,
    aliases: Vec<CallResultAlias>,
    alias_views: Vec<CallResultAlias>,
    constructors: Vec<InstId>,
    issues: Vec<CallResultGuardIssue>,
    deferred: Vec<DeferredCallResultUse>,
}

impl<'a> CallResultTagGuardAnalysis<'a> {
    pub fn entry(&self) -> &EntryTagGuardAnalysis<'a> {
        &self.entry
    }
    pub fn group_count(&self) -> usize {
        self.roots.len()
    }
    pub fn group(&self, index: usize) -> Option<CallResultGroupIdentity> {
        self.roots.get(index).map(|root| root.identity)
    }
    pub fn members(&self, index: usize) -> Option<&[ValueId]> {
        self.roots.get(index).map(|root| root.members.as_slice())
    }
    pub fn aliases(&self) -> &[CallResultAlias] {
        &self.aliases
    }
    pub fn unexamined_alias_views(&self) -> &[CallResultAlias] {
        &self.alias_views
    }
    pub fn unexamined_constructors(&self) -> &[InstId] {
        &self.constructors
    }
    pub fn issues(&self) -> &[CallResultGuardIssue] {
        &self.issues
    }
    pub fn deferred_uses(&self) -> &[DeferredCallResultUse] {
        &self.deferred
    }
    pub fn state_before(&self, group: usize, instruction: InstId) -> Option<CallResultTagState> {
        let root = self.roots.get(group)?;
        let position = *self.positions.get(&instruction)?;
        Some(observed(
            root,
            &self.facts[group],
            &self.reachable,
            position,
        ))
    }
}

fn invalid(message: &str) -> anyhow::Error {
    anyhow!("P3B2CallResultTagGuard: {message}")
}

fn reachable_without(graph: &[Vec<Edge>], entry: BlockId, blocked: Option<BlockId>) -> Vec<bool> {
    let mut seen = vec![false; graph.len()];
    let mut pending = VecDeque::new();
    if blocked != Some(entry) {
        pending.push_back(entry);
    }
    while let Some(block) = pending.pop_front() {
        let index = block.as_u32() as usize;
        if seen[index] {
            continue;
        }
        seen[index] = true;
        for edge in &graph[index] {
            if blocked != Some(edge.target) {
                pending.push_back(edge.target);
            }
        }
    }
    seen
}

fn edge_fact(bits: u8, edge: &Edge, root: &Root<'_>) -> u8 {
    let required = match edge.guard {
        Some((tag, value))
            if tag == root.identity.tag && value == u64::from(root.descriptor.layout.tag.left) =>
        {
            Some(LEFT)
        }
        Some((tag, value))
            if tag == root.identity.tag && value == u64::from(root.descriptor.layout.tag.right) =>
        {
            Some(RIGHT)
        }
        _ => None,
    };
    required.map_or(bits, |required| bits & (ABSENT | required))
}

fn facts_for(graph: &[Vec<Edge>], entry: BlockId, root: &Root<'_>) -> Vec<u8> {
    let mut incoming = vec![0; graph.len()];
    incoming[entry.as_u32() as usize] = ABSENT;
    let mut pending = VecDeque::from([entry]);
    while let Some(block) = pending.pop_front() {
        // A fresh execution of this call kills facts about its prior execution,
        // including on a CFG backedge. No prior instance grants a new result.
        let output = if block == root.birth.block {
            UNKNOWN
        } else {
            incoming[block.as_u32() as usize]
        };
        for edge in &graph[block.as_u32() as usize] {
            let target = edge.target.as_u32() as usize;
            let joined = incoming[target] | edge_fact(output, edge, root);
            if joined != incoming[target] {
                incoming[target] = joined;
                pending.push_back(edge.target);
            }
        }
    }
    incoming
}

fn observed(
    root: &Root<'_>,
    facts: &[u8],
    reachable: &[bool],
    position: Position,
) -> CallResultTagState {
    let block = position.block.as_u32() as usize;
    if !reachable[block] {
        return CallResultTagState::Unreachable;
    }
    let bits = if position.block == root.birth.block {
        if position.index <= root.birth.index {
            ABSENT
        } else {
            UNKNOWN
        }
    } else {
        facts[block]
    };
    decode(bits)
}

fn decode(bits: u8) -> CallResultTagState {
    if bits & ABSENT != 0 {
        return CallResultTagState::Unavailable;
    }
    match bits {
        LEFT => CallResultTagState::Refined(SumVariant::Left),
        RIGHT => CallResultTagState::Refined(SumVariant::Right),
        UNKNOWN => CallResultTagState::Unrefined,
        _ => CallResultTagState::Contradictory,
    }
}

fn available(state: CallResultTagState) -> bool {
    matches!(
        state,
        CallResultTagState::Unrefined | CallResultTagState::Refined(_)
    )
}

fn complete_at(
    values: &[ValueId],
    index: usize,
    root: &Root<'_>,
    groups: &[SumGroupDescriptor],
    boundary: SumGroupBoundary,
) -> bool {
    groups.iter().any(|group| {
        group.boundary == boundary
            && group.logical_range.contains(&index)
            && group.semantic_sum == root.descriptor.semantic_sum
            && group.layout == root.descriptor.layout
            && values.get(group.logical_range.clone()) == Some(root.members.as_slice())
    })
}

fn edge_complete(values: &[ValueId], index: usize, root: &Root<'_>) -> bool {
    values
        .windows(root.members.len())
        .enumerate()
        .any(|(start, members)| {
            members == root.members.as_slice() && (start..start + members.len()).contains(&index)
        })
}

/// Analyze B1 entry roots plus original direct/indirect call-result groups and
/// exact SSA Retain/BorrowProjection dependencies of their conditional payloads.
/// Changed result views keep the condition but do not acquire conversion proof.
/// Whole-group edge renames are deferred, not mistaken for reads or new roots.
/// No current validator calls this API; it grants no read/owner capability.
pub fn analyze_call_result_tag_guards<'a>(
    module: &'a LirModule,
    function: &'a LirFunction,
) -> Result<CallResultTagGuardAnalysis<'a>> {
    let entry_analysis = analyze_entry_tag_guards(module, function)?;
    let mut positions = HashMap::new();
    let mut constructors = Vec::new();
    let mut roots = Vec::new();
    let mut requirements = HashMap::<ValueId, Vec<(usize, SumVariant)>>::new();
    for (block, data) in function.blocks.iter() {
        for (index, instruction) in data.instructions.iter().enumerate() {
            let position = Position { block, index };
            if positions.insert(*instruction, position).is_some() {
                return Err(invalid("instruction attached more than once"));
            }
            let data = function
                .instructions
                .get(*instruction)
                .ok_or_else(|| invalid("attached instruction is absent"))?;
            if matches!(data.operation, Instruction::ConstructSum { .. }) {
                constructors.push(*instruction);
            }
            if !matches!(
                data.operation,
                Instruction::CallStatic { .. } | Instruction::CallIndirect { .. }
            ) {
                continue;
            }
            let authority = call_sum_group_abi(module, function, *instruction)
                .ok_or_else(|| invalid("call authority is absent"))?;
            let abi = verified_sum_group_abi(module, authority)
                .ok_or_else(|| invalid("call ABI lacks checked semantic authority"))?;
            if !abi
                .sum_groups
                .iter()
                .any(|group| group.boundary == SumGroupBoundary::Result)
            {
                continue;
            }
            if data.results.len() != abi.returns.len() {
                return Err(invalid("call result tuple is incomplete"));
            }
            let mut unique = HashSet::new();
            for (slot, value) in data.results.iter().enumerate() {
                let actual = function
                    .values
                    .get(*value)
                    .ok_or_else(|| invalid("call result is absent"))?;
                let expected = &abi.returns[slot];
                if !unique.insert(*value)
                    || actual.lir_type != expected.ty
                    || actual.representation != expected.representation
                    || actual.definition
                        != (ValueDefinition::InstructionResult {
                            instruction: *instruction,
                            index: u16::try_from(slot)
                                .map_err(|_| invalid("result index exceeds its representation"))?,
                        })
                {
                    return Err(invalid(
                        "call result type/representation/SSA version differs from its ABI",
                    ));
                }
            }
            for (descriptor, group) in abi.sum_groups.iter().enumerate() {
                if group.boundary != SumGroupBoundary::Result {
                    continue;
                }
                let members = data
                    .results
                    .get(group.logical_range.clone())
                    .ok_or_else(|| invalid("result group is incomplete"))?
                    .to_vec();
                let tag = *data
                    .results
                    .get(group.tag_position)
                    .ok_or_else(|| invalid("result tag is absent"))?;
                if members.first() != Some(&tag) || group.layout.variant_regions.len() != 2 {
                    return Err(invalid("result tag/variants differ"));
                }
                let root = roots.len();
                for variant in [SumVariant::Left, SumVariant::Right] {
                    for slot in group.layout.variant_regions[variant.ordinal()]
                        .component_range
                        .clone()
                    {
                        let value = *members
                            .get(slot)
                            .ok_or_else(|| invalid("result payload member is absent"))?;
                        requirements.entry(value).or_default().push((root, variant));
                    }
                }
                roots.push(Root {
                    identity: CallResultGroupIdentity {
                        instruction: *instruction,
                        descriptor,
                        semantic_root: group.semantic_root,
                        semantic_sum: group.semantic_sum,
                        tag,
                    },
                    descriptor: group,
                    members,
                    birth: position,
                });
            }
        }
    }
    let mut analysis = CallResultTagGuardAnalysis {
        entry: entry_analysis,
        roots,
        facts: Vec::new(),
        reachable: Vec::new(),
        positions,
        aliases: Vec::new(),
        alias_views: Vec::new(),
        constructors,
        issues: Vec::new(),
        deferred: Vec::new(),
    };
    if analysis.roots.is_empty() {
        return Ok(analysis);
    }
    let current_abi = verified_sum_group_abi(module, SumGroupAbi::Function(function))
        .ok_or_else(|| invalid("current ABI lacks checked semantic authority"))?;
    let entry = function
        .entry_block
        .ok_or_else(|| invalid("entry block is absent"))?;
    if function.blocks.get(entry).is_none() {
        return Err(invalid("entry block is absent"));
    }
    let mut graph = vec![Vec::new(); function.blocks.len()];
    for (block, data) in function.blocks.iter() {
        let terminal = &data
            .terminator
            .as_ref()
            .ok_or_else(|| invalid("terminator is absent"))?
            .operation;
        if let Terminator::Switch { arms, .. } = terminal {
            let mut cases = HashSet::new();
            if arms.iter().any(|arm| !cases.insert(arm.value)) {
                return Err(invalid("duplicate Switch alternatives"));
            }
        }
        for (ordinal, (target, args)) in semantic_successor_edges(terminal).into_iter().enumerate()
        {
            let destination = function
                .blocks
                .get(target)
                .ok_or_else(|| invalid("edge target is absent"))?;
            if destination.params.len() != args.len()
                || args
                    .iter()
                    .any(|value| function.values.get(*value).is_none())
            {
                return Err(invalid("edge tuple is malformed"));
            }
            let guard = match terminal {
                Terminator::Switch {
                    discriminant, arms, ..
                } => arms.get(ordinal).map(|arm| (*discriminant, arm.value)),
                _ => None,
            };
            graph[block.as_u32() as usize].push(Edge { target, guard });
        }
    }
    analysis.reachable = reachable_without(&graph, entry, None);
    analysis.facts = analysis
        .roots
        .iter()
        .map(|root| facts_for(&graph, entry, root))
        .collect();
    let mut alias_locations = HashMap::<ValueId, Position>::new();
    loop {
        let mut changed = false;
        for (value, data) in function.values.iter() {
            if requirements.contains_key(&value) {
                continue;
            }
            let candidate = match &data.definition {
                ValueDefinition::OwnershipAlias { retain, source } => {
                    Some((*retain, *source, CallResultAliasKind::Retain))
                }
                ValueDefinition::InstructionResult { instruction, .. } => {
                    match function
                        .instructions
                        .get(*instruction)
                        .map(|data| &data.operation)
                    {
                        Some(Instruction::BorrowProjection { value }) => {
                            Some((*instruction, *value, CallResultAliasKind::BorrowProjection))
                        }
                        _ => None,
                    }
                }
                _ => None,
            };
            let Some((instruction, source, kind)) = candidate else {
                continue;
            };
            let Some(inherited) = requirements.get(&source).cloned() else {
                continue;
            };
            let operation = function
                .instructions
                .get(instruction)
                .ok_or_else(|| invalid("alias instruction is absent"))?;
            let source_data = function
                .values
                .get(source)
                .ok_or_else(|| invalid("alias source is absent"))?;
            let exact_operation = match (&operation.operation, kind) {
                (Instruction::Retain { value }, CallResultAliasKind::Retain)
                | (
                    Instruction::BorrowProjection { value },
                    CallResultAliasKind::BorrowProjection,
                ) => *value == source,
                _ => false,
            };
            let exact_definition = kind != CallResultAliasKind::BorrowProjection
                || data.definition
                    == (ValueDefinition::InstructionResult {
                        instruction,
                        index: 0,
                    });
            if !exact_operation
                || !exact_definition
                || operation.results.as_slice() != [value]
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
                return Err(invalid(
                    "alias is not the exact SSA Retain/BorrowProjection dependency",
                ));
            }
            let location = *analysis
                .positions
                .get(&instruction)
                .ok_or_else(|| invalid("alias instruction is not attached"))?;
            alias_locations.insert(value, location);
            requirements.insert(value, inherited);
            let alias = CallResultAlias {
                value,
                source,
                instruction,
                kind,
            };
            analysis.aliases.push(alias);
            if data.lir_type != source_data.lir_type
                || data.representation != source_data.representation
            {
                analysis.alias_views.push(alias);
            }
            changed = true;
        }
        if !changed {
            break;
        }
    }
    // Removing an alias's definition block identifies blocks it does not
    // dominate. Same-block uses additionally require the exact instruction order.
    let mut bypass = HashMap::<BlockId, Vec<bool>>::new();
    for position in alias_locations.values() {
        bypass
            .entry(position.block)
            .or_insert_with(|| reachable_without(&graph, entry, Some(position.block)));
    }
    let alias_available = |value: ValueId, position: Position| -> bool {
        match alias_locations.get(&value) {
            None => true,
            Some(definition) if definition.block == position.block => {
                definition.index < position.index
            }
            Some(definition) => !bypass[&definition.block][position.block.as_u32() as usize],
        }
    };
    for (block, data) in function.blocks.iter() {
        if !analysis.reachable[block.as_u32() as usize] {
            continue;
        }
        for (index, instruction) in data.instructions.iter().enumerate() {
            let position = Position { block, index };
            let operation = &function.instructions[*instruction].operation;
            let call = call_sum_group_abi(module, function, *instruction)
                .and_then(|authority| verified_sum_group_abi(module, authority));
            visit_instruction(operation, |value, role| {
                let Some(guards) = requirements.get(&value) else {
                    return;
                };
                for (group, required) in guards {
                    let root = &analysis.roots[*group];
                    let site = EntryGuardSite::Instruction {
                        block,
                        instruction: *instruction,
                    };
                    let reason = match role {
                        OperandRole::AggregateLane { .. } => {
                            Some(CallResultDeferredReason::AggregateCarrier)
                        }
                        OperandRole::SumConsumeLane { .. } => {
                            Some(CallResultDeferredReason::SumConsumeCarrier)
                        }
                        _ => None,
                    };
                    if let Some(reason) = reason {
                        analysis.deferred.push(DeferredCallResultUse {
                            site,
                            value,
                            role,
                            group: root.identity,
                            reason,
                        });
                        continue;
                    }
                    let state = if alias_available(value, position) {
                        observed(root, &analysis.facts[*group], &analysis.reachable, position)
                    } else {
                        CallResultTagState::Unavailable
                    };
                    let transport = available(state)
                        && match (role, operation) {
                            (
                                OperandRole::CallArgument { index },
                                Instruction::CallStatic { args, .. },
                            ) => call.is_some_and(|abi| {
                                complete_at(
                                    args,
                                    index,
                                    root,
                                    &abi.sum_groups,
                                    SumGroupBoundary::Parameter,
                                )
                            }),
                            (
                                OperandRole::CallArgument { index },
                                Instruction::CallIndirect { arguments, .. },
                            ) => call.is_some_and(|abi| {
                                complete_at(
                                    arguments,
                                    index,
                                    root,
                                    &abi.sum_groups,
                                    SumGroupBoundary::Parameter,
                                )
                            }),
                            _ => false,
                        };
                    if !transport && state != CallResultTagState::Refined(*required) {
                        analysis.issues.push(CallResultGuardIssue {
                            site,
                            value,
                            role,
                            group: root.identity,
                            required: *required,
                            observed: state,
                        });
                    }
                }
            });
        }
        let terminal = &data.terminator.as_ref().unwrap().operation;
        let successors = semantic_successor_edges(terminal);
        let position = Position {
            block,
            index: usize::MAX,
        };
        visit_terminator(terminal, |value, role| {
            let Some(guards) = requirements.get(&value) else {
                return;
            };
            for (group, required) in guards {
                let root = &analysis.roots[*group];
                let mut state = if alias_available(value, position) {
                    observed(root, &analysis.facts[*group], &analysis.reachable, position)
                } else {
                    CallResultTagState::Unavailable
                };
                let (site, transport) = match (role, terminal) {
                    (OperandRole::ReturnValue { index }, Terminator::Return { values }) => (
                        EntryGuardSite::Terminator { block },
                        available(state)
                            && complete_at(
                                values,
                                index,
                                root,
                                &current_abi.sum_groups,
                                SumGroupBoundary::Result,
                            ),
                    ),
                    (OperandRole::EdgeArgument { successor, index }, _) => {
                        let edge = &graph[block.as_u32() as usize][successor];
                        let bits = match state {
                            CallResultTagState::Unavailable => ABSENT,
                            CallResultTagState::Unrefined => UNKNOWN,
                            CallResultTagState::Refined(SumVariant::Left) => LEFT,
                            CallResultTagState::Refined(SumVariant::Right) => RIGHT,
                            _ => 0,
                        };
                        state = decode(edge_fact(bits, edge, root));
                        let site = EntryGuardSite::Edge { block, successor };
                        let transport =
                            available(state) && edge_complete(successors[successor].1, index, root);
                        analysis.deferred.push(DeferredCallResultUse {
                            site,
                            value,
                            role,
                            group: root.identity,
                            reason: CallResultDeferredReason::EdgeRename,
                        });
                        (site, transport)
                    }
                    _ => (EntryGuardSite::Terminator { block }, false),
                };
                if !transport && state != CallResultTagState::Refined(*required) {
                    analysis.issues.push(CallResultGuardIssue {
                        site,
                        value,
                        role,
                        group: root.identity,
                        required: *required,
                        observed: state,
                    });
                }
            }
        });
    }
    Ok(analysis)
}
