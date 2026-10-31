//! PROPOSED: potential whole-group SSA rename graph and occurrence ledger.
//! Syntactic lineage only: no availability, Case, conversion, custody or liveness
//! proof is issued. In particular, coverage of incoming edges is not validation.
use super::operand_uses::{visit_instruction, visit_terminator};
use super::{
    CallResultGroupIdentity, CallResultTagGuardAnalysis, EntryGroupIdentity, EntryGuardSite,
    OperandRole, analyze_call_result_tag_guards, call_sum_group_abi, semantic_successor_edges,
    verified_sum_group_abi,
};
use crate::lir::function::{LirFunction, ValueDefinition};
use crate::lir::ids::{BlockId, ValueId};
use crate::lir::inst::SumVariant;
use crate::lir::module::LirModule;
use crate::lir::types::{SumGroupBoundary, SumGroupDescriptor};
use anyhow::{Result, anyhow};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SumGroupRenameOrigin {
    Entry(EntryGroupIdentity),
    CallResult(CallResultGroupIdentity),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SumGroupRenameDefinition {
    Original,
    BlockParameters { block: BlockId, start: usize },
}

/// A possible complete tuple, never a must-fact or a new semantic origin.
pub struct PotentialSumGroup {
    origin: usize,
    definition: SumGroupRenameDefinition,
    members: Vec<ValueId>,
}

impl PotentialSumGroup {
    pub fn origin(&self) -> usize {
        self.origin
    }
    pub fn definition(&self) -> SumGroupRenameDefinition {
        self.definition
    }
    pub fn members(&self) -> &[ValueId] {
        &self.members
    }
    pub fn tag(&self) -> ValueId {
        self.members[0]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SumGroupRenameEdge {
    pub predecessor: BlockId,
    pub successor: usize,
    pub target: BlockId,
    pub arguments: Range<usize>,
    pub source: usize,
    pub destination: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UncoveredSumGroupIncoming {
    pub group: usize,
    pub predecessor: BlockId,
    pub successor: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SumGroupRenameOccurrence {
    pub group: usize,
    pub member: usize,
    pub value: ValueId,
    pub site: EntryGuardSite,
    pub role: OperandRole,
    pub required: Option<SumVariant>,
}

struct Origin<'a> {
    identity: SumGroupRenameOrigin,
    descriptor: &'a SumGroupDescriptor,
    parameter_block: Option<BlockId>,
}

struct Edge<'a> {
    predecessor: BlockId,
    successor: usize,
    target: BlockId,
    arguments: &'a [ValueId],
}

/// Source-borrowed, deliberately incomplete diagnostics, including every
/// syntactic predecessor (also unreachable ones) and duplicate edge occurrence.
/// No empty list in this report is a complete-function acceptance condition.
pub struct SumGroupPotentialRenames<'a> {
    source: CallResultTagGuardAnalysis<'a>,
    origins: Vec<Origin<'a>>,
    groups: Vec<PotentialSumGroup>,
    edges: Vec<SumGroupRenameEdge>,
    uncovered: Vec<UncoveredSumGroupIncoming>,
    occurrences: Vec<SumGroupRenameOccurrence>,
    unmapped_edge_occurrences: Vec<usize>,
}

impl<'a> SumGroupPotentialRenames<'a> {
    pub fn source(&self) -> &CallResultTagGuardAnalysis<'a> {
        &self.source
    }
    pub fn origin(&self, index: usize) -> Option<SumGroupRenameOrigin> {
        self.origins.get(index).map(|origin| origin.identity)
    }
    pub fn groups(&self) -> &[PotentialSumGroup] {
        &self.groups
    }
    pub fn edges(&self) -> &[SumGroupRenameEdge] {
        &self.edges
    }
    pub fn uncovered_incoming(&self) -> &[UncoveredSumGroupIncoming] {
        &self.uncovered
    }
    pub fn occurrences(&self) -> &[SumGroupRenameOccurrence] {
        &self.occurrences
    }
    pub fn unmapped_edge_occurrences(&self) -> &[usize] {
        &self.unmapped_edge_occurrences
    }
}

fn invalid(reason: &str) -> anyhow::Error {
    anyhow!("P3B2BSumGroupRename: {reason}")
}

fn exact_parameters(function: &LirFunction, block: BlockId, values: &[ValueId]) -> Result<()> {
    for (index, value) in values.iter().enumerate() {
        let data = function
            .values
            .get(*value)
            .ok_or_else(|| invalid("destination value is absent"))?;
        if data.definition
            != (ValueDefinition::BlockParameter {
                block,
                index: u16::try_from(index)
                    .map_err(|_| invalid("parameter index exceeds its representation"))?,
            })
        {
            return Err(invalid("destination parameter SSA version is not exact"));
        }
    }
    Ok(())
}

fn record(
    analysis: &mut SumGroupPotentialRenames<'_>,
    value: ValueId,
    site: EntryGuardSite,
    role: OperandRole,
) {
    for (group, tuple) in analysis.groups.iter().enumerate() {
        for (member, candidate) in tuple.members.iter().enumerate() {
            if *candidate != value {
                continue;
            }
            let layout = &analysis.origins[tuple.origin].descriptor.layout;
            let required = [SumVariant::Left, SumVariant::Right]
                .into_iter()
                .find(|variant| {
                    layout.variant_regions[variant.ordinal()]
                        .component_range
                        .contains(&member)
                });
            let occurrence = analysis.occurrences.len();
            analysis.occurrences.push(SumGroupRenameOccurrence {
                group,
                member,
                value,
                site,
                role,
                required,
            });
            if let (
                EntryGuardSite::Edge { block, successor },
                OperandRole::EdgeArgument { index, .. },
            ) = (site, role)
            {
                if !analysis.edges.iter().any(|edge| {
                    edge.source == group
                        && edge.predecessor == block
                        && edge.successor == successor
                        && edge.arguments.contains(&index)
                }) {
                    analysis.unmapped_edge_occurrences.push(occurrence);
                }
            }
        }
    }
}

/// Enumerate potential whole-group renames from already checked entry/call
/// origins. New tag SSA versions come only from exact ordered edge-to-parameter
/// tuples. Different semantic origins remain separate even at the same phi.
/// Alias-composed tuples, constructors, partial tuples, nested contexts, dynamic
/// instances, edge feasibility, guard facts and carrier legality remain open.
/// All operand occurrences are recorded, including aggregate/sum-consume lanes;
/// recording a lane does not resolve its plan, variant or ownership obligations.
pub fn analyze_sum_group_potential_renames<'a>(
    module: &'a LirModule,
    function: &'a LirFunction,
) -> Result<SumGroupPotentialRenames<'a>> {
    let source = analyze_call_result_tag_guards(module, function)?;
    let mut analysis = SumGroupPotentialRenames {
        source,
        origins: Vec::new(),
        groups: Vec::new(),
        edges: Vec::new(),
        uncovered: Vec::new(),
        occurrences: Vec::new(),
        unmapped_edge_occurrences: Vec::new(),
    };
    for index in 0..analysis.source.entry().group_count() {
        let identity = analysis.source.entry().group(index).unwrap();
        let descriptor = function
            .abi_signature
            .sum_groups
            .get(identity.descriptor)
            .ok_or_else(|| invalid("entry descriptor is absent"))?;
        let entry = function
            .entry_block
            .ok_or_else(|| invalid("entry block is absent"))?;
        let parameters = &function
            .blocks
            .get(entry)
            .ok_or_else(|| invalid("entry block is absent"))?
            .params;
        let members = parameters
            .get(descriptor.logical_range.clone())
            .ok_or_else(|| invalid("entry tuple is absent"))?
            .to_vec();
        let origin = analysis.origins.len();
        analysis.origins.push(Origin {
            identity: SumGroupRenameOrigin::Entry(identity),
            descriptor,
            parameter_block: Some(entry),
        });
        analysis.groups.push(PotentialSumGroup {
            origin,
            definition: SumGroupRenameDefinition::Original,
            members,
        });
    }
    for index in 0..analysis.source.group_count() {
        let identity = analysis.source.group(index).unwrap();
        let authority = call_sum_group_abi(module, function, identity.instruction)
            .ok_or_else(|| invalid("call authority is absent"))?;
        let abi = verified_sum_group_abi(module, authority)
            .ok_or_else(|| invalid("call ABI is not checked"))?;
        let descriptor = abi
            .sum_groups
            .get(identity.descriptor)
            .ok_or_else(|| invalid("call descriptor is absent"))?;
        if descriptor.boundary != SumGroupBoundary::Result {
            return Err(invalid("call descriptor is not a result"));
        }
        let members = analysis
            .source
            .members(index)
            .ok_or_else(|| invalid("call members are absent"))?
            .to_vec();
        let origin = analysis.origins.len();
        analysis.origins.push(Origin {
            identity: SumGroupRenameOrigin::CallResult(identity),
            descriptor,
            parameter_block: None,
        });
        analysis.groups.push(PotentialSumGroup {
            origin,
            definition: SumGroupRenameDefinition::Original,
            members,
        });
    }
    if analysis.groups.is_empty() {
        return Ok(analysis);
    }
    let mut graph = Vec::new();
    for (block, data) in function.blocks.iter() {
        let terminal = &data
            .terminator
            .as_ref()
            .ok_or_else(|| invalid("terminator is absent"))?
            .operation;
        for (successor, (target, arguments)) in
            semantic_successor_edges(terminal).into_iter().enumerate()
        {
            let parameters = &function
                .blocks
                .get(target)
                .ok_or_else(|| invalid("edge target is absent"))?
                .params;
            if parameters.len() != arguments.len() {
                return Err(invalid("edge arity differs"));
            }
            exact_parameters(function, target, parameters)?;
            for (value, parameter) in arguments.iter().zip(parameters) {
                let value = function
                    .values
                    .get(*value)
                    .ok_or_else(|| invalid("edge argument is absent"))?;
                let parameter = &function.values[*parameter];
                if value.lir_type != parameter.lir_type
                    || value.representation != parameter.representation
                {
                    return Err(invalid("edge type or representation differs"));
                }
                if module
                    .representations
                    .entries
                    .get(value.representation)
                    .is_none()
                {
                    return Err(invalid("edge representation is absent"));
                }
            }
            graph.push(Edge {
                predecessor: block,
                successor,
                target,
                arguments,
            });
        }
    }
    // Each origin can label only its original tuple or a finite contiguous
    // block-parameter window. Linear dedup keeps roots separate; the growing
    // vector is an index worklist, so each candidate is scanned exactly once.
    let mut source = 0;
    while source < analysis.groups.len() {
        let origin = analysis.groups[source].origin;
        let width = analysis.groups[source].members.len();
        if width == 0 {
            return Err(invalid("empty group tuple"));
        }
        for edge in &graph {
            for (start, window) in edge.arguments.windows(width).enumerate() {
                if window != analysis.groups[source].members.as_slice() {
                    continue;
                }
                let members = function.blocks[edge.target].params[start..start + width].to_vec();
                let destination = match analysis
                    .groups
                    .iter()
                    .position(|group| group.origin == origin && group.members == members)
                {
                    Some(existing) => existing,
                    None => {
                        let index = analysis.groups.len();
                        analysis.groups.push(PotentialSumGroup {
                            origin,
                            definition: SumGroupRenameDefinition::BlockParameters {
                                block: edge.target,
                                start,
                            },
                            members,
                        });
                        index
                    }
                };
                analysis.edges.push(SumGroupRenameEdge {
                    predecessor: edge.predecessor,
                    successor: edge.successor,
                    target: edge.target,
                    arguments: start..start + width,
                    source,
                    destination,
                });
            }
        }
        source += 1;
    }
    for (group, tuple) in analysis.groups.iter().enumerate() {
        let target = match tuple.definition {
            SumGroupRenameDefinition::BlockParameters { block, .. } => Some(block),
            SumGroupRenameDefinition::Original => analysis.origins[tuple.origin].parameter_block,
        };
        let Some(target) = target else {
            continue;
        };
        for edge in graph.iter().filter(|edge| edge.target == target) {
            if !analysis.edges.iter().any(|rename| {
                rename.destination == group
                    && rename.predecessor == edge.predecessor
                    && rename.successor == edge.successor
            }) {
                analysis.uncovered.push(UncoveredSumGroupIncoming {
                    group,
                    predecessor: edge.predecessor,
                    successor: edge.successor,
                });
            }
        }
    }
    for (block, data) in function.blocks.iter() {
        for instruction in &data.instructions {
            let operation = &function
                .instructions
                .get(*instruction)
                .ok_or_else(|| invalid("attached instruction is absent"))?
                .operation;
            visit_instruction(operation, |value, role| {
                record(
                    &mut analysis,
                    value,
                    EntryGuardSite::Instruction {
                        block,
                        instruction: *instruction,
                    },
                    role,
                )
            });
        }
        let terminal = &data.terminator.as_ref().unwrap().operation;
        visit_terminator(terminal, |value, role| {
            let site = match role {
                OperandRole::EdgeArgument { successor, .. } => {
                    EntryGuardSite::Edge { block, successor }
                }
                _ => EntryGuardSite::Terminator { block },
            };
            record(&mut analysis, value, site, role);
        });
    }
    Ok(analysis)
}
