//! PROPOSED: direct-entry conditional-read analysis, not validated-LIR authority.
//! Activation, renamed/returned/constructed roots and custody Transferred state
//! remain separate. In particular, an empty issue list is not a safety token.
use super::operand_uses::{OperandRole, visit_instruction, visit_terminator};
use super::{SumGroupAbi, call_sum_group_abi, semantic_successor_edges, verified_sum_group_abi};
use crate::lir::function::{LirFunction, ValueDefinition};
use crate::lir::ids::{BlockId, InstId, ValueId};
use crate::lir::inst::{Instruction, SumVariant, Terminator};
use crate::lir::module::LirModule;
use crate::lir::types::{SumGroupBoundary, SumGroupDescriptor};
use crate::pcg::ids::SemanticObjectId;
use anyhow::{Result, anyhow};
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryGroupIdentity {
    pub descriptor: usize,
    pub semantic_root: SemanticObjectId,
    pub semantic_sum: SemanticObjectId,
    pub tag: ValueId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryTagState {
    Unrefined,
    Refined(SumVariant),
    Contradictory,
    Unreachable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryGuardSite {
    Instruction { block: BlockId, instruction: InstId },
    Terminator { block: BlockId },
    Edge { block: BlockId, successor: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryGuardIssue {
    pub site: EntryGuardSite,
    pub value: ValueId,
    pub role: OperandRole,
    pub group: EntryGroupIdentity,
    pub required: SumVariant,
    pub observed: EntryTagState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeferredEntryUse {
    pub site: EntryGuardSite,
    pub value: ValueId,
    pub role: OperandRole,
    pub group: EntryGroupIdentity,
}

struct Root<'a> {
    identity: EntryGroupIdentity,
    descriptor: &'a SumGroupDescriptor,
    members: Vec<ValueId>,
}

#[derive(Clone, Copy)]
struct Edge {
    target: BlockId,
    guard: Option<(ValueId, u64)>,
}

/// Read-only direct-entry report. Its immutable source borrow prevents report
/// reuse across mutation of that function. It supplies no owner/read capability.
pub struct EntryTagGuardAnalysis<'a> {
    module: &'a LirModule,
    function: &'a LirFunction,
    roots: Vec<Root<'a>>,
    states: Vec<Vec<EntryTagState>>,
    issues: Vec<EntryGuardIssue>,
    deferred: Vec<DeferredEntryUse>,
}

impl<'a> EntryTagGuardAnalysis<'a> {
    pub fn module(&self) -> &'a LirModule {
        self.module
    }
    pub fn function(&self) -> &'a LirFunction {
        self.function
    }
    pub fn group_count(&self) -> usize {
        self.roots.len()
    }
    pub fn group(&self, index: usize) -> Option<EntryGroupIdentity> {
        self.roots.get(index).map(|root| root.identity)
    }
    pub fn state_at(&self, group: usize, block: BlockId) -> Option<EntryTagState> {
        self.states
            .get(group)?
            .get(block.as_u32() as usize)
            .copied()
    }
    pub fn issues(&self) -> &[EntryGuardIssue] {
        &self.issues
    }
    pub fn deferred_uses(&self) -> &[DeferredEntryUse] {
        &self.deferred
    }
}

fn invalid(reason: &str) -> anyhow::Error {
    anyhow!("P3BEntryTagGuard: {reason}")
}

fn walk(graph: &[Vec<Edge>], entry: BlockId, cut: Option<(ValueId, u64)>) -> Vec<bool> {
    let mut seen = vec![false; graph.len()];
    let mut queue = VecDeque::from([entry]);
    while let Some(block) = queue.pop_front() {
        let index = block.as_u32() as usize;
        if seen[index] {
            continue;
        }
        seen[index] = true;
        for edge in &graph[index] {
            if cut.is_some() && edge.guard == cut {
                continue;
            }
            queue.push_back(edge.target);
        }
    }
    seen
}

fn state(reachable: bool, without_left: bool, without_right: bool) -> EntryTagState {
    if !reachable {
        return EntryTagState::Unreachable;
    }
    match (!without_left, !without_right) {
        (false, false) => EntryTagState::Unrefined,
        (true, false) => EntryTagState::Refined(SumVariant::Left),
        (false, true) => EntryTagState::Refined(SumVariant::Right),
        (true, true) => EntryTagState::Contradictory,
    }
}

fn on_edge(
    current: EntryTagState,
    guard: Option<(ValueId, u64)>,
    root: &Root<'_>,
) -> EntryTagState {
    let variant = match guard {
        Some((tag, value))
            if tag == root.identity.tag && value == u64::from(root.descriptor.layout.tag.left) =>
        {
            Some(SumVariant::Left)
        }
        Some((tag, value))
            if tag == root.identity.tag && value == u64::from(root.descriptor.layout.tag.right) =>
        {
            Some(SumVariant::Right)
        }
        _ => None,
    };
    match (current, variant) {
        (EntryTagState::Unreachable, _) => EntryTagState::Unreachable,
        (EntryTagState::Unrefined, Some(variant)) => EntryTagState::Refined(variant),
        (EntryTagState::Refined(old), Some(new)) if old != new => EntryTagState::Contradictory,
        _ => current,
    }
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

/// Analyze only occurrences of original parameter-group SSA values. New phi,
/// ownership-alias, constructor and call-result roots require the successor
/// part; this API must not be used as a complete function validation result.
pub fn analyze_entry_tag_guards<'a>(
    module: &'a LirModule,
    function: &'a LirFunction,
) -> Result<EntryTagGuardAnalysis<'a>> {
    let mut analysis = EntryTagGuardAnalysis {
        module,
        function,
        roots: Vec::new(),
        states: Vec::new(),
        issues: Vec::new(),
        deferred: Vec::new(),
    };
    if !function
        .abi_signature
        .sum_groups
        .iter()
        .any(|group| group.boundary == SumGroupBoundary::Parameter)
    {
        return Ok(analysis);
    }
    let abi = verified_sum_group_abi(module, SumGroupAbi::Function(function))
        .ok_or_else(|| invalid("entry descriptors lack checked semantic authority"))?;
    let entry = function
        .entry_block
        .ok_or_else(|| invalid("entry block is absent"))?;
    let parameters = &function
        .blocks
        .get(entry)
        .ok_or_else(|| invalid("entry block is absent"))?
        .params;
    let mut requirements = HashMap::<ValueId, Vec<(usize, SumVariant)>>::new();
    for (descriptor, group) in abi.sum_groups.iter().enumerate() {
        if group.boundary != SumGroupBoundary::Parameter {
            continue;
        }
        let members = parameters
            .get(group.logical_range.clone())
            .ok_or_else(|| invalid("entry group is incomplete"))?
            .to_vec();
        let tag = *parameters
            .get(group.tag_position)
            .ok_or_else(|| invalid("tag is absent"))?;
        if members.first() != Some(&tag) || group.layout.variant_regions.len() != 2 {
            return Err(invalid("entry group tag or variants differ"));
        }
        for (offset, value) in members.iter().enumerate() {
            let expected = group.logical_range.start + offset;
            let data = function
                .values
                .get(*value)
                .ok_or_else(|| invalid("entry value is absent"))?;
            let parameter = abi
                .params
                .get(expected)
                .ok_or_else(|| invalid("ABI parameter is absent"))?;
            if data.lir_type != parameter.ty || data.representation != parameter.representation {
                return Err(invalid(
                    "entry value type or representation differs from its ABI",
                ));
            }
            if data.definition
                != (ValueDefinition::BlockParameter {
                    block: entry,
                    index: u16::try_from(expected)
                        .map_err(|_| invalid("parameter index exceeds its representation"))?,
                })
            {
                return Err(invalid("entry SSA version is not exact"));
            }
        }
        let index = analysis.roots.len();
        for variant in [SumVariant::Left, SumVariant::Right] {
            for position in group.layout.variant_regions[variant.ordinal()]
                .component_range
                .clone()
            {
                let value = *members
                    .get(position)
                    .ok_or_else(|| invalid("variant member is absent"))?;
                requirements
                    .entry(value)
                    .or_default()
                    .push((index, variant));
            }
        }
        analysis.roots.push(Root {
            identity: EntryGroupIdentity {
                descriptor,
                semantic_root: group.semantic_root,
                semantic_sum: group.semantic_sum,
                tag,
            },
            descriptor: group,
            members,
        });
    }
    let mut graph = vec![Vec::new(); function.blocks.len()];
    for (block, data) in function.blocks.iter() {
        let terminal = &data
            .terminator
            .as_ref()
            .ok_or_else(|| invalid("terminator is absent"))?
            .operation;
        if let Terminator::Switch { arms, .. } = terminal {
            let mut values = HashSet::new();
            if arms.iter().any(|arm| !values.insert(arm.value)) {
                return Err(invalid("duplicate Switch alternatives"));
            }
        }
        for (ordinal, (target, arguments)) in
            semantic_successor_edges(terminal).into_iter().enumerate()
        {
            let destination = function
                .blocks
                .get(target)
                .ok_or_else(|| invalid("edge target is absent"))?;
            if destination.params.len() != arguments.len()
                || arguments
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
    let reachable = walk(&graph, entry, None);
    for root in &analysis.roots {
        let left = walk(
            &graph,
            entry,
            Some((
                root.identity.tag,
                u64::from(root.descriptor.layout.tag.left),
            )),
        );
        let right = walk(
            &graph,
            entry,
            Some((
                root.identity.tag,
                u64::from(root.descriptor.layout.tag.right),
            )),
        );
        analysis.states.push(
            (0..graph.len())
                .map(|index| state(reachable[index], left[index], right[index]))
                .collect(),
        );
    }
    for (block, data) in function.blocks.iter() {
        if !reachable[block.as_u32() as usize] {
            continue;
        }
        for instruction in &data.instructions {
            let operation = &function
                .instructions
                .get(*instruction)
                .ok_or_else(|| invalid("instruction is absent"))?
                .operation;
            let call = call_sum_group_abi(module, function, *instruction)
                .and_then(|authority| verified_sum_group_abi(module, authority));
            visit_instruction(operation, |value, role| {
                let Some(guards) = requirements.get(&value) else {
                    return;
                };
                for (group, required) in guards {
                    let root = &analysis.roots[*group];
                    if matches!(
                        role,
                        OperandRole::AggregateLane { .. } | OperandRole::SumConsumeLane { .. }
                    ) {
                        analysis.deferred.push(DeferredEntryUse {
                            site: EntryGuardSite::Instruction {
                                block,
                                instruction: *instruction,
                            },
                            value,
                            role,
                            group: root.identity,
                        });
                        continue;
                    }
                    let transport = match (role, operation) {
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
                    let observed = analysis.states[*group][block.as_u32() as usize];
                    if !transport && observed != EntryTagState::Refined(*required) {
                        analysis.issues.push(EntryGuardIssue {
                            site: EntryGuardSite::Instruction {
                                block,
                                instruction: *instruction,
                            },
                            value,
                            role,
                            group: root.identity,
                            required: *required,
                            observed,
                        });
                    }
                }
            });
        }
        let terminal = &data.terminator.as_ref().unwrap().operation;
        let successors = semantic_successor_edges(terminal);
        visit_terminator(terminal, |value, role| {
            let Some(guards) = requirements.get(&value) else {
                return;
            };
            for (group, required) in guards {
                let root = &analysis.roots[*group];
                let mut observed = analysis.states[*group][block.as_u32() as usize];
                let (site, transport) = match (role, terminal) {
                    (OperandRole::ReturnValue { index }, Terminator::Return { values }) => (
                        EntryGuardSite::Terminator { block },
                        complete_at(
                            values,
                            index,
                            root,
                            &abi.sum_groups,
                            SumGroupBoundary::Result,
                        ),
                    ),
                    (OperandRole::EdgeArgument { successor, index }, _) => {
                        let edge = &graph[block.as_u32() as usize][successor];
                        observed = on_edge(observed, edge.guard, root);
                        (
                            EntryGuardSite::Edge { block, successor },
                            edge_complete(successors[successor].1, index, root),
                        )
                    }
                    _ => (EntryGuardSite::Terminator { block }, false),
                };
                if !transport && observed != EntryTagState::Refined(*required) {
                    analysis.issues.push(EntryGuardIssue {
                        site,
                        value,
                        role,
                        group: root.identity,
                        required: *required,
                        observed,
                    });
                }
            }
        });
    }
    Ok(analysis)
}
