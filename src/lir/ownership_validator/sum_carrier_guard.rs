//! PROPOSED: whole-tuple transport and selected/fragment carrier guard evidence.
//! Complete parent reports remain; these observations never issue custody,
//! conversion authority, a payload-read permit or validated executable LIR.
use super::mixed_origin_guard::carrier_context_equal;
use super::renamed_group_guard::{RenamedOperandQuery, renamed_operand_queries};
use super::{
    CallResultTagState, EntryGuardSite, MixedSumLocation, MixedTagGuardAnalysis, OperandRole,
    SumGroupAbi, analyze_mixed_tag_guards, call_sum_group_abi, verified_sum_group_abi,
};
use crate::compiler::lowering_plan::RepresentationId;
use crate::lir::function::LirFunction;
use crate::lir::ids::{AggregateConsumeId, InstId, SumConsumeId, ValueId};
use crate::lir::inst::{Instruction, SumVariant, Terminator};
use crate::lir::module::LirModule;
use crate::lir::types::{AbiSignature, SumGroupBoundary};
use anyhow::{Result, anyhow};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SumCarrierKind {
    CallArguments,
    ReturnValues,
    EdgeArguments,
    Aggregate(AggregateConsumeId),
    SumConsume(SumConsumeId, SumVariant),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarrierGuardMode {
    OpaqueWholeTuple,
    SelectedSumVariant,
    ActivePayload,
    UnexaminedAggregate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarrierPending {
    UnresolvedLineage,
    ConversionProofMissing,
    UnavailableSource,
    NestedContext,
    AbiContextUnresolved,
    EdgeMapUnresolved,
    AggregateProjectionUnexamined,
    SumContextUnresolved,
    InfeasibleTagPath,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarrierViewStatus {
    SameViewDependency,
    ConversionProofMissing,
}

pub struct CarrierViewStep {
    pub operation: usize,
    pub operand: usize,
    pub value: ValueId,
    pub source: ValueId,
    pub instruction: InstId,
    pub source_representation: RepresentationId,
    pub result_representation: RepresentationId,
    pub status: CarrierViewStatus,
}

pub struct SumCarrierOperation<'a> {
    pub site: EntryGuardSite,
    pub kind: SumCarrierKind,
    values: &'a [ValueId],
    abi: Option<&'a AbiSignature>,
    boundary: Option<SumGroupBoundary>,
    edge: Option<usize>,
}

impl SumCarrierOperation<'_> {
    pub fn values(&self) -> &[ValueId] {
        self.values
    }
}

/// Every matching whole window is retained. Empty pending means only that the
/// stated outer value/guard observation completed, never that custody is valid.
pub struct SumCarrierCheck {
    pub operation: usize,
    pub node: usize,
    pub operands: Range<usize>,
    pub mode: CarrierGuardMode,
    pub required: Option<SumVariant>,
    pub observed: CallResultTagState,
    pub target_descriptors: Vec<usize>,
    pub destination_nodes: Vec<usize>,
    pub pending: Vec<CarrierPending>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SumCarrierGuardIssue {
    pub check: usize,
    pub required: SumVariant,
    pub observed: CallResultTagState,
}

pub struct SumCarrierGuardAnalysis<'a> {
    source: MixedTagGuardAnalysis<'a>,
    operations: Vec<SumCarrierOperation<'a>>,
    facts: Vec<Option<Vec<u8>>>,
    reachable: Vec<bool>,
    views: Vec<CarrierViewStep>,
    checks: Vec<SumCarrierCheck>,
    issues: Vec<SumCarrierGuardIssue>,
}

impl<'a> SumCarrierGuardAnalysis<'a> {
    pub fn source(&self) -> &MixedTagGuardAnalysis<'a> {
        &self.source
    }
    pub fn operations(&self) -> &[SumCarrierOperation<'a>] {
        &self.operations
    }
    pub fn views(&self) -> &[CarrierViewStep] {
        &self.views
    }
    pub fn checks(&self) -> &[SumCarrierCheck] {
        &self.checks
    }
    pub fn issues(&self) -> &[SumCarrierGuardIssue] {
        &self.issues
    }
}

fn invalid(reason: &str) -> anyhow::Error {
    anyhow!("P3B2B4SumCarrierGuard: {reason}")
}

fn operations<'a>(
    module: &'a LirModule,
    function: &'a LirFunction,
) -> Result<Vec<SumCarrierOperation<'a>>> {
    let current = verified_sum_group_abi(module, SumGroupAbi::Function(function))
        .ok_or_else(|| invalid("current ABI metadata does not verify"))?;
    let mut rows = Vec::new();
    for (block, data) in function.blocks.iter() {
        for inst in &data.instructions {
            let operation = &function
                .instructions
                .get(*inst)
                .ok_or_else(|| invalid("attached instruction is absent"))?
                .operation;
            let site = EntryGuardSite::Instruction {
                block,
                instruction: *inst,
            };
            let (kind, values, abi, boundary) = match operation {
                Instruction::CallStatic { args, .. }
                | Instruction::CallIndirect {
                    arguments: args, ..
                } => {
                    let authority = call_sum_group_abi(module, function, *inst)
                        .ok_or_else(|| invalid("call authority is absent"))?;
                    let abi = verified_sum_group_abi(module, authority)
                        .ok_or_else(|| invalid("call ABI metadata does not verify"))?;
                    (
                        SumCarrierKind::CallArguments,
                        args.as_slice(),
                        Some(abi),
                        Some(SumGroupBoundary::Parameter),
                    )
                }
                Instruction::ConsumeAggregate { consume, values } => {
                    let plan = function
                        .ownership_provenance
                        .aggregate_consumes
                        .get(*consume)
                        .ok_or_else(|| invalid("aggregate consume record is absent"))?;
                    let bundle = function
                        .ownership_provenance
                        .bundles
                        .get(plan.source_bundle)
                        .ok_or_else(|| invalid("aggregate source bundle is absent"))?;
                    if bundle.values.as_slice() != values.as_slice() {
                        return Err(invalid("aggregate source tuple differs"));
                    }
                    (
                        SumCarrierKind::Aggregate(*consume),
                        values.as_slice(),
                        None,
                        None,
                    )
                }
                Instruction::ConsumeSumVariant { consume, values } => {
                    let plan = function
                        .ownership_provenance
                        .sum_consumes
                        .get(*consume)
                        .ok_or_else(|| invalid("sum consume record is absent"))?;
                    let bundle = function
                        .ownership_provenance
                        .bundles
                        .get(plan.source_bundle)
                        .ok_or_else(|| invalid("sum source bundle is absent"))?;
                    let layout = module
                        .materialized_sum_layouts
                        .get(plan.layout)
                        .ok_or_else(|| invalid("sum consume layout is absent"))?;
                    if bundle.values.as_slice() != values.as_slice()
                        || bundle.representation != layout.representation
                    {
                        return Err(invalid("sum source tuple or representation differs"));
                    }
                    (
                        SumCarrierKind::SumConsume(*consume, plan.variant),
                        values.as_slice(),
                        None,
                        None,
                    )
                }
                _ => continue,
            };
            rows.push(SumCarrierOperation {
                site,
                kind,
                values,
                abi,
                boundary,
                edge: None,
            });
        }
        let terminal = &data
            .terminator
            .as_ref()
            .ok_or_else(|| invalid("terminator is absent"))?
            .operation;
        if let Terminator::Return { values } = terminal {
            rows.push(SumCarrierOperation {
                site: EntryGuardSite::Terminator { block },
                kind: SumCarrierKind::ReturnValues,
                values,
                abi: Some(current),
                boundary: Some(SumGroupBoundary::Result),
                edge: None,
            });
        }
    }
    Ok(rows)
}

fn operand_index(role: OperandRole) -> Option<usize> {
    match role {
        OperandRole::CallArgument { index }
        | OperandRole::ReturnValue { index }
        | OperandRole::EdgeArgument { index, .. }
        | OperandRole::AggregateLane { index }
        | OperandRole::SumConsumeLane { index } => Some(index),
        _ => None,
    }
}

fn case_mask(
    function: &LirFunction,
    site: EntryGuardSite,
    tag: ValueId,
    left: u64,
    right: u64,
) -> u8 {
    let EntryGuardSite::Edge { block, successor } = site else {
        return 7;
    };
    match &function.blocks[block]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    {
        Terminator::Switch {
            discriminant, arms, ..
        } if *discriminant == tag => match arms.get(successor) {
            Some(arm) if arm.value == left => 3,
            Some(arm) if arm.value == right => 5,
            _ => 7,
        },
        _ => 7,
    }
}

fn state(
    analysis: &SumCarrierGuardAnalysis<'_>,
    function: &LirFunction,
    node: usize,
    site: EntryGuardSite,
) -> CallResultTagState {
    let at = match site {
        EntryGuardSite::Instruction { block, .. }
        | EntryGuardSite::Terminator { block }
        | EntryGuardSite::Edge { block, .. } => block,
    };
    if !analysis.reachable[at.as_u32() as usize] {
        return CallResultTagState::Unreachable;
    }
    let birth = match analysis.source.nodes()[node].location() {
        MixedSumLocation::Call { block, .. } | MixedSumLocation::Parameters { block, .. } => block,
    };
    let Some(facts) = &analysis.facts[node] else {
        return CallResultTagState::Unavailable;
    };
    let d = analysis.source.carrier_context(node).unwrap();
    let bits = (if at == birth {
        6
    } else {
        facts[at.as_u32() as usize]
    }) & case_mask(
        function,
        site,
        analysis.source.nodes()[node].members()[0],
        u64::from(d.layout.tag.left),
        u64::from(d.layout.tag.right),
    );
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

fn append_check(analysis: &mut SumCarrierGuardAnalysis<'_>, mut check: SumCarrierCheck) {
    if check.observed == CallResultTagState::Contradictory {
        check.pending.push(CarrierPending::InfeasibleTagPath);
    }
    if check.pending.is_empty()
        && check.observed != CallResultTagState::Unreachable
        && let Some(required) = check.required
        && check.observed != CallResultTagState::Refined(required)
    {
        analysis.issues.push(SumCarrierGuardIssue {
            check: analysis.checks.len(),
            required,
            observed: check.observed,
        });
    }
    analysis.checks.push(check);
}

fn pending_for(
    analysis: &SumCarrierGuardAnalysis<'_>,
    node: usize,
    queries: &[&RenamedOperandQuery],
) -> Vec<CarrierPending> {
    let mut pending = Vec::new();
    let group = &analysis.source.nodes()[node];
    if !group.lineage_ready() {
        pending.push(CarrierPending::UnresolvedLineage);
    }
    if group.nested_context_pending() {
        pending.push(CarrierPending::NestedContext);
    }
    if queries.iter().any(|q| q.source.changed_view) {
        pending.push(CarrierPending::ConversionProofMissing);
    }
    if queries.iter().any(|q| !q.source.ssa_available) {
        pending.push(CarrierPending::UnavailableSource);
    }
    pending
}

/// Outer value/guard observations only. A complete tuple transports inactive
/// lanes opaquely; selecting a sum variant or an isolated payload needs its
/// exact Case. Canonical owners, semantic edge moves, projection plans,
/// conversion issuers and all parent obligations remain separate requirements.
pub fn analyze_sum_carrier_guards<'a>(
    module: &'a LirModule,
    function: &'a LirFunction,
) -> Result<SumCarrierGuardAnalysis<'a>> {
    let source = analyze_mixed_tag_guards(module, function)?;
    let operations = operations(module, function)?;
    let (facts, reachable) = source.carrier_facts(function)?;
    let mut analysis = SumCarrierGuardAnalysis {
        source,
        operations,
        facts,
        reachable,
        views: Vec::new(),
        checks: Vec::new(),
        issues: Vec::new(),
    };
    if analysis.source.nodes().is_empty() {
        return Ok(analysis);
    }
    for (edge, record) in analysis.source.source().edges().iter().enumerate() {
        let args = super::semantic_successor_edges(
            &function.blocks[record.predecessor]
                .terminator
                .as_ref()
                .unwrap()
                .operation,
        );
        let values = args
            .get(record.successor)
            .ok_or_else(|| invalid("edge ordinal is absent"))?
            .1;
        analysis.operations.push(SumCarrierOperation {
            site: EntryGuardSite::Edge {
                block: record.predecessor,
                successor: record.successor,
            },
            kind: SumCarrierKind::EdgeArguments,
            values,
            abi: None,
            boundary: None,
            edge: Some(edge),
        });
    }
    let queries = renamed_operand_queries(analysis.source.source(), module, function)?;
    for operation in 0..analysis.operations.len() {
        let (site, kind, values, abi, boundary, edge) = {
            let op = &analysis.operations[operation];
            (op.site, op.kind, op.values, op.abi, op.boundary, op.edge)
        };
        let mut indexed = vec![None; values.len()];
        for query in &queries {
            if query.site != site {
                continue;
            }
            let Some(index) = operand_index(query.role) else {
                continue;
            };
            if index >= indexed.len() || query.source.value != values[index] {
                return Err(invalid("operand visitor binding differs"));
            }
            if indexed[index].replace(query).is_some() {
                return Err(invalid("operand visitor index repeated"));
            }
        }
        let indexed = indexed
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| invalid("operand visitor index missing"))?;
        for (operand, query) in indexed.iter().enumerate() {
            for step in &query.source.aliases {
                let before = &function.values[step.source];
                let after = &function.values[step.value];
                analysis.views.push(CarrierViewStep {
                    operation,
                    operand,
                    value: step.value,
                    source: step.source,
                    instruction: step.instruction,
                    source_representation: before.representation,
                    result_representation: after.representation,
                    status: if before.representation == after.representation
                        && before.lir_type == after.lir_type
                    {
                        CarrierViewStatus::SameViewDependency
                    } else {
                        CarrierViewStatus::ConversionProofMissing
                    },
                });
            }
        }
        for node in 0..analysis.source.nodes().len() {
            let group = &analysis.source.nodes()[node];
            let d = analysis.source.carrier_context(node).unwrap();
            let width = group.members().len();
            let members = group.members().to_vec();
            let mut covered = vec![false; indexed.len()];
            let observed = state(&analysis, function, node, site);
            if width <= indexed.len() {
                for start in 0..=indexed.len() - width {
                    if !indexed[start..start + width]
                        .iter()
                        .zip(&members)
                        .all(|(q, value)| q.source.base == *value)
                    {
                        continue;
                    }
                    let range = start..start + width;
                    covered[range.clone()].fill(true);
                    let mut pending = pending_for(&analysis, node, &indexed[range.clone()]);
                    let mut targets = Vec::new();
                    let mut destinations = Vec::new();
                    let (mode, required) = match kind {
                        SumCarrierKind::CallArguments | SumCarrierKind::ReturnValues => {
                            for (index, target) in abi.unwrap().sum_groups.iter().enumerate() {
                                if Some(target.boundary) == boundary
                                    && target.logical_range == range
                                    && carrier_context_equal(d, target)
                                {
                                    targets.push(index);
                                }
                            }
                            if targets.is_empty() {
                                pending.push(CarrierPending::AbiContextUnresolved);
                            }
                            (CarrierGuardMode::OpaqueWholeTuple, None)
                        }
                        SumCarrierKind::EdgeArguments => {
                            for alternative in analysis.source.alternatives() {
                                if Some(alternative.edge) == edge
                                    && alternative.arguments == range
                                    && alternative.source == Some(node)
                                    && alternative.problem.is_none()
                                    && analysis.source.nodes()[alternative.destination]
                                        .lineage_ready()
                                {
                                    destinations.push(alternative.destination);
                                }
                            }
                            if destinations.is_empty() {
                                pending.push(CarrierPending::EdgeMapUnresolved);
                            }
                            (CarrierGuardMode::OpaqueWholeTuple, None)
                        }
                        SumCarrierKind::Aggregate(_) => {
                            pending.push(CarrierPending::AggregateProjectionUnexamined);
                            (CarrierGuardMode::UnexaminedAggregate, None)
                        }
                        SumCarrierKind::SumConsume(consume, variant) => {
                            let plan = &function.ownership_provenance.sum_consumes[consume];
                            if range != (0..indexed.len())
                                || module.materialized_sum_layouts[plan.layout] != d.layout
                            {
                                pending.push(CarrierPending::SumContextUnresolved);
                            }
                            (CarrierGuardMode::SelectedSumVariant, Some(variant))
                        }
                    };
                    append_check(
                        &mut analysis,
                        SumCarrierCheck {
                            operation,
                            node,
                            operands: range,
                            mode,
                            required,
                            observed,
                            target_descriptors: targets,
                            destination_nodes: destinations,
                            pending,
                        },
                    );
                }
            }
            for (index, query) in indexed.iter().enumerate() {
                if covered[index] {
                    continue;
                }
                for (member, value) in members.iter().enumerate() {
                    if query.source.base != *value {
                        continue;
                    }
                    for variant in [SumVariant::Left, SumVariant::Right] {
                        if !d.layout.variant_regions[variant.ordinal()]
                            .component_range
                            .contains(&member)
                        {
                            continue;
                        }
                        let mut pending = pending_for(&analysis, node, &[*query]);
                        let mode = if matches!(kind, SumCarrierKind::Aggregate(_)) {
                            pending.push(CarrierPending::AggregateProjectionUnexamined);
                            CarrierGuardMode::UnexaminedAggregate
                        } else {
                            CarrierGuardMode::ActivePayload
                        };
                        append_check(
                            &mut analysis,
                            SumCarrierCheck {
                                operation,
                                node,
                                operands: index..index + 1,
                                mode,
                                required: Some(variant),
                                observed,
                                target_descriptors: Vec::new(),
                                destination_nodes: Vec::new(),
                                pending,
                            },
                        );
                    }
                }
            }
        }
    }
    Ok(analysis)
}

// SOURCE: narrow optional-K4 bridge; original Case-mask behavior/body unchanged.
pub(super) fn direct_case_edge_mask(
    function: &LirFunction,
    site: EntryGuardSite,
    tag: ValueId,
    left: u64,
    right: u64,
) -> u8 {
    case_mask(function, site, tag, left, right)
}
