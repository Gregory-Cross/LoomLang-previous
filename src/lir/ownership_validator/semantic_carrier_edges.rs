//! PROPOSED: source-bound original-CFG-edge / physical-carrier correlation.
//! Value paths are not canonical ownership transfers or frame/custody proofs.
use super::mixed_origin_guard::carrier_context_equal;
use super::{
    CarrierGuardMode, EntryGuardSite, MixedSumLocation, SumCarrierGuardAnalysis, SumCarrierKind,
    analyze_sum_carrier_guards, semantic_ownership_edges,
};
use crate::lir::function::LirFunction;
use crate::lir::ids::{BlockId, ValueId};
use crate::lir::module::LirModule;
use crate::lir::provenance::CfgEdgeId;
use anyhow::{Result, anyhow};
use std::collections::HashMap;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SemanticCarrierLegRole {
    Original,
    TrampolineForward,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SemanticCarrierFrameState {
    Unexamined,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SemanticCarrierGap {
    NoWholeSource,
    SourcePending { check: usize },
    NoSourceDestination { check: usize },
    WrongParameterBinding { node: usize },
    NoWholeForward { via: usize },
    ForwardPending { check: usize },
    NoForwardDestination { check: usize },
    ContextMismatch { source: usize, destination: usize },
}

pub struct PhysicalCarrierLeg {
    pub predecessor: BlockId,
    pub successor: usize,
    pub target: BlockId,
    pub operation: usize,
    pub checks: Vec<usize>,
    pub semantic_edge: Option<usize>,
    pub role: Option<SemanticCarrierLegRole>,
}

pub struct SemanticCarrierEdge {
    pub original: CfgEdgeId,
    pub physical_target: BlockId,
    pub destination: BlockId,
    pub trampoline: Option<BlockId>,
    pub source_arguments: Vec<ValueId>,
    pub destination_arguments: Vec<ValueId>,
    pub first_leg: usize,
    pub forward_leg: Option<usize>,
    pub paths: Vec<usize>,
    pub gaps: Vec<SemanticCarrierGap>,
}

/// All matching source/intermediate/destination classes remain. This records
/// value correspondence only; it never renames or sorts an ownership frame.
pub struct SemanticCarrierPath {
    pub edge: usize,
    pub source_node: usize,
    pub via_node: Option<usize>,
    pub destination_node: usize,
    pub first_check: usize,
    pub forward_check: Option<usize>,
    pub source_operands: Range<usize>,
    pub destination_operands: Range<usize>,
    pub frame_state: SemanticCarrierFrameState,
}

pub struct SemanticCarrierEdgesAnalysis<'a> {
    source: SumCarrierGuardAnalysis<'a>,
    physical: Vec<PhysicalCarrierLeg>,
    edges: Vec<SemanticCarrierEdge>,
    paths: Vec<SemanticCarrierPath>,
    unmapped_physical: Vec<usize>,
}

impl<'a> SemanticCarrierEdgesAnalysis<'a> {
    pub fn source(&self) -> &SumCarrierGuardAnalysis<'a> {
        &self.source
    }
    pub fn physical_legs(&self) -> &[PhysicalCarrierLeg] {
        &self.physical
    }
    pub fn edges(&self) -> &[SemanticCarrierEdge] {
        &self.edges
    }
    pub fn paths(&self) -> &[SemanticCarrierPath] {
        &self.paths
    }
    pub fn unmapped_physical_legs(&self) -> &[usize] {
        &self.unmapped_physical
    }
}

fn invalid(reason: &str) -> anyhow::Error {
    anyhow!("P3B2B5SemanticCarrierEdges: {reason}")
}

fn node_at(
    source: &SumCarrierGuardAnalysis<'_>,
    function: &LirFunction,
    node: usize,
    block: BlockId,
    range: &Range<usize>,
) -> bool {
    let Some(group) = source.source().nodes().get(node) else {
        return false;
    };
    matches!(group.location(), MixedSumLocation::Parameters { block: at, start } if at == block && start == range.start)
        && function
            .blocks
            .get(block)
            .and_then(|data| data.params.get(range.clone()))
            .is_some_and(|members| members == group.members())
}

fn context_equal(source: &SumCarrierGuardAnalysis<'_>, a: usize, b: usize) -> bool {
    match (
        source.source().carrier_context(a),
        source.source().carrier_context(b),
    ) {
        (Some(a), Some(b)) => carrier_context_equal(a, b),
        _ => false,
    }
}

fn assign_leg(
    legs: &mut [PhysicalCarrierLeg],
    leg: usize,
    edge: usize,
    role: SemanticCarrierLegRole,
) -> Result<()> {
    let record = &mut legs[leg];
    if record.semantic_edge.replace(edge).is_some() {
        return Err(invalid("physical leg belongs to multiple semantic edges"));
    }
    record.role = Some(role);
    Ok(())
}

fn correlate(
    source: &SumCarrierGuardAnalysis<'_>,
    function: &LirFunction,
    edge_index: usize,
    edge: &mut SemanticCarrierEdge,
    physical: &[PhysicalCarrierLeg],
    paths: &mut Vec<SemanticCarrierPath>,
) {
    let checks = source.checks();
    let mut whole_source = false;
    for first_index in &physical[edge.first_leg].checks {
        let first = &checks[*first_index];
        if first.mode != CarrierGuardMode::OpaqueWholeTuple {
            continue;
        }
        whole_source = true;
        if !first.pending.is_empty() {
            edge.gaps.push(SemanticCarrierGap::SourcePending {
                check: *first_index,
            });
            continue;
        }
        if first.destination_nodes.is_empty() {
            edge.gaps.push(SemanticCarrierGap::NoSourceDestination {
                check: *first_index,
            });
            continue;
        }
        for middle in &first.destination_nodes {
            if !node_at(
                source,
                function,
                *middle,
                edge.physical_target,
                &first.operands,
            ) {
                edge.gaps
                    .push(SemanticCarrierGap::WrongParameterBinding { node: *middle });
                continue;
            }
            if !context_equal(source, first.node, *middle) {
                edge.gaps.push(SemanticCarrierGap::ContextMismatch {
                    source: first.node,
                    destination: *middle,
                });
                continue;
            }
            let Some(forward_leg) = edge.forward_leg else {
                let path = paths.len();
                paths.push(SemanticCarrierPath {
                    edge: edge_index,
                    source_node: first.node,
                    via_node: None,
                    destination_node: *middle,
                    first_check: *first_index,
                    forward_check: None,
                    source_operands: first.operands.clone(),
                    destination_operands: first.operands.clone(),
                    frame_state: SemanticCarrierFrameState::Unexamined,
                });
                edge.paths.push(path);
                continue;
            };
            let mut whole_forward = false;
            for forward_index in &physical[forward_leg].checks {
                let forward = &checks[*forward_index];
                if forward.mode != CarrierGuardMode::OpaqueWholeTuple || forward.node != *middle {
                    continue;
                }
                whole_forward = true;
                if !forward.pending.is_empty() {
                    edge.gaps.push(SemanticCarrierGap::ForwardPending {
                        check: *forward_index,
                    });
                    continue;
                }
                if forward.destination_nodes.is_empty() {
                    edge.gaps.push(SemanticCarrierGap::NoForwardDestination {
                        check: *forward_index,
                    });
                    continue;
                }
                for destination in &forward.destination_nodes {
                    if !node_at(
                        source,
                        function,
                        *destination,
                        edge.destination,
                        &forward.operands,
                    ) {
                        edge.gaps
                            .push(SemanticCarrierGap::WrongParameterBinding { node: *destination });
                        continue;
                    }
                    if !context_equal(source, first.node, *destination)
                        || !context_equal(source, *middle, *destination)
                    {
                        edge.gaps.push(SemanticCarrierGap::ContextMismatch {
                            source: first.node,
                            destination: *destination,
                        });
                        continue;
                    }
                    let path = paths.len();
                    paths.push(SemanticCarrierPath {
                        edge: edge_index,
                        source_node: first.node,
                        via_node: Some(*middle),
                        destination_node: *destination,
                        first_check: *first_index,
                        forward_check: Some(*forward_index),
                        source_operands: first.operands.clone(),
                        destination_operands: forward.operands.clone(),
                        frame_state: SemanticCarrierFrameState::Unexamined,
                    });
                    edge.paths.push(path);
                }
            }
            if !whole_forward {
                edge.gaps
                    .push(SemanticCarrierGap::NoWholeForward { via: *middle });
            }
        }
    }
    if !whole_source {
        edge.gaps.push(SemanticCarrierGap::NoWholeSource);
    }
}

/// Correlates the existing canonical provider's original edge identities and
/// complete argument arrays with every checked physical carrier leg. Ordinary
/// trampoline instruction effects, complete frames/order/loans and live Own
/// remain unexamined. An empty paths/gaps list is never a validation token.
pub fn analyze_semantic_carrier_edges<'a>(
    module: &'a LirModule,
    function: &'a LirFunction,
) -> Result<SemanticCarrierEdgesAnalysis<'a>> {
    let source = analyze_sum_carrier_guards(module, function)?;
    let mut analysis = SemanticCarrierEdgesAnalysis {
        source,
        physical: Vec::new(),
        edges: Vec::new(),
        paths: Vec::new(),
        unmapped_physical: Vec::new(),
    };
    if analysis.source.source().nodes().is_empty() {
        return Ok(analysis);
    }
    let raw = analysis.source.source().source().edges();
    let mut physical_index = HashMap::new();
    for (index, edge) in raw.iter().enumerate() {
        if physical_index
            .insert((edge.predecessor, edge.successor), index)
            .is_some()
        {
            return Err(invalid("physical predecessor/ordinal repeated"));
        }
    }
    let mut operations = vec![None; raw.len()];
    for (operation, row) in analysis.source.operations().iter().enumerate() {
        if row.kind != SumCarrierKind::EdgeArguments {
            continue;
        }
        let EntryGuardSite::Edge { block, successor } = row.site else {
            return Err(invalid("carrier edge site differs"));
        };
        let index = *physical_index
            .get(&(block, successor))
            .ok_or_else(|| invalid("carrier operation lacks physical edge"))?;
        if operations[index].replace(operation).is_some() {
            return Err(invalid("physical edge has multiple carrier operations"));
        }
        if row.values().len() != raw[index].operands.len()
            || !row
                .values()
                .iter()
                .zip(&raw[index].operands)
                .all(|(value, input)| *value == input.value)
        {
            return Err(invalid("physical carrier input array differs"));
        }
    }
    for (index, edge) in raw.iter().enumerate() {
        analysis.physical.push(PhysicalCarrierLeg {
            predecessor: edge.predecessor,
            successor: edge.successor,
            target: edge.target,
            operation: operations[index]
                .ok_or_else(|| invalid("physical edge lacks carrier operation"))?,
            checks: Vec::new(),
            semantic_edge: None,
            role: None,
        });
    }
    for (index, check) in analysis.source.checks().iter().enumerate() {
        let operation = &analysis.source.operations()[check.operation];
        if let EntryGuardSite::Edge { block, successor } = operation.site {
            let leg = *physical_index
                .get(&(block, successor))
                .ok_or_else(|| invalid("carrier check lacks physical edge"))?;
            analysis.physical[leg].checks.push(index);
        }
    }
    let canonical = semantic_ownership_edges(function).map_err(|error| {
        anyhow!("P3B2B5SemanticCarrierEdges: canonical edge provider: {error:#}")
    })?;
    for canonical in canonical {
        let first = *physical_index
            .get(&(
                canonical.id.source,
                usize::from(canonical.id.successor_ordinal),
            ))
            .ok_or_else(|| invalid("original semantic edge lacks physical leg"))?;
        let first_leg = &analysis.physical[first];
        let first_operation = &analysis.source.operations()[first_leg.operation];
        if first_leg.target != canonical.physical_target
            || first_operation.values() != canonical.source_arguments.as_slice()
        {
            return Err(invalid("original semantic source array or target differs"));
        }
        let forward = if let Some(trampoline) = canonical.trampoline {
            let index = *physical_index
                .get(&(trampoline, 0))
                .ok_or_else(|| invalid("trampoline forwarding leg is absent"))?;
            let leg = &analysis.physical[index];
            if leg.target != canonical.destination
                || analysis.source.operations()[leg.operation].values()
                    != canonical.destination_arguments.as_slice()
            {
                return Err(invalid("semantic forwarding array or destination differs"));
            }
            Some(index)
        } else {
            if canonical.physical_target != canonical.destination
                || first_operation.values() != canonical.destination_arguments.as_slice()
            {
                return Err(invalid("direct semantic destination differs"));
            }
            None
        };
        let edge_index = analysis.edges.len();
        assign_leg(
            &mut analysis.physical,
            first,
            edge_index,
            SemanticCarrierLegRole::Original,
        )?;
        if let Some(leg) = forward {
            assign_leg(
                &mut analysis.physical,
                leg,
                edge_index,
                SemanticCarrierLegRole::TrampolineForward,
            )?;
        }
        let mut edge = SemanticCarrierEdge {
            original: canonical.id,
            physical_target: canonical.physical_target,
            destination: canonical.destination,
            trampoline: canonical.trampoline,
            source_arguments: canonical.source_arguments,
            destination_arguments: canonical.destination_arguments,
            first_leg: first,
            forward_leg: forward,
            paths: Vec::new(),
            gaps: Vec::new(),
        };
        correlate(
            &analysis.source,
            function,
            edge_index,
            &mut edge,
            &analysis.physical,
            &mut analysis.paths,
        );
        analysis.edges.push(edge);
    }
    for (index, leg) in analysis.physical.iter().enumerate() {
        if leg.semantic_edge.is_none() {
            analysis.unmapped_physical.push(index);
        }
    }
    Ok(analysis)
}
