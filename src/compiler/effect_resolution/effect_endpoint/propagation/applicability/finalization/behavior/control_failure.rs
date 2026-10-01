//! EA-4-B-only control failure dependencies. The EA-3E source closure is unchanged.

use super::*;
use crate::compiler::effect_preparation::effect_control::{
    CurrentIterateManifest, CurrentTraversalCallbackContext, ResolvedTraversalCandidateArm,
    ResolvedTraversalSymbolicTarget,
};
use crate::compiler::effect_scc::{
    CanonicalCallEdgeKind, CanonicalOperationalSccRecord, CanonicalTraversalKind, OperationalSccId,
};

type SccRows = [(OperationalSccId, CanonicalOperationalSccRecord)];

fn work(meter: &mut Ea4bMeter, amount: usize) -> Result<(), Ea4bError> {
    meter.charge(Ea4bResource::ReconstructionWork, amount)
}

fn overflow() -> Ea4bError {
    Ea4bError::BudgetArithmeticOverflow(Ea4bResource::ReconstructionWork)
}

fn mismatch() -> Ea4bError {
    Ea4bError::MayFailureIndexMismatch
}

pub(super) fn sized_work(count: usize, unit: usize, fixed: usize) -> Result<usize, Ea4bError> {
    count
        .checked_mul(unit)
        .and_then(|n| n.checked_add(fixed))
        .ok_or_else(overflow)
}

pub(super) fn equal_bytes(
    left: &[u8],
    right: &[u8],
    meter: &mut Ea4bMeter,
) -> Result<bool, Ea4bError> {
    let amount = left
        .len()
        .checked_add(right.len())
        .and_then(|n| n.checked_add(1))
        .ok_or_else(overflow)?;
    work(meter, amount)?;
    Ok(left == right)
}

fn equal_path(left: &[u16], right: &[u16], meter: &mut Ea4bMeter) -> Result<bool, Ea4bError> {
    let cells = left.len().checked_add(right.len()).ok_or_else(overflow)?;
    work(meter, sized_work(cells, 2, 1)?)?;
    Ok(left == right)
}

// This bounded census uses scalar map keys. Canonical-byte equality stays
// explicit so every comparison, including a rejected duplicate, is precharged.
// Pairwise scanning is bounded by ReconstructionWork, not a capacity claim.
pub(super) fn definition_identities(
    snapshot: &crate::compiler::effect_resolution::effect_endpoint::Ea3dSemanticSnapshot,
    meter: &mut Ea4bMeter,
) -> Result<BTreeMap<DefId, Box<[u8]>>, Ea4bError> {
    let mut result: BTreeMap<DefId, Box<[u8]>> = BTreeMap::new();
    for (_, summary) in snapshot.definition_summaries.iter() {
        work(meter, 2)?; // Summary visit and scalar definition lookup.
        if result.contains_key(&summary.definition) {
            return Err(mismatch());
        }
        let identity = summary.identity.canonical_bytes();
        for prior in result.values() {
            work(meter, 1)?;
            if equal_bytes(prior, identity, meter)? {
                return Err(mismatch());
            }
        }
        // Read the source and write the owned identity, then retain the entry.
        work(meter, sized_work(identity.len(), 2, 1)?)?;
        result.insert(summary.definition, identity.into());
    }
    work(meter, 1)?;
    if result.len() != snapshot.source_definition_identities.len() {
        return Err(mismatch());
    }
    Ok(result)
}

pub(super) fn step_access_path(
    iterate: &CurrentIterateManifest,
    definitions: &BTreeMap<DefId, Box<[u8]>>,
    meter: &mut Ea4bMeter,
) -> Result<Box<[u8]>, Ea4bError> {
    work(meter, 1)?; // The map lookup precedes the path writer.
    let owner = definitions
        .get(&iterate.occurrence.owner_definition)
        .ok_or_else(mismatch)?;
    let domain = super::super::super::super::super::EXPRESSION_ACCESS_DOMAIN;
    // put_bytes(domain), version, tag, put_bytes(owner), path count and cells,
    // then relative-step count and cells: exactly the existing writer's output.
    let framed = sized_work(4, 8, domain.len())?;
    let fixed = framed
        .checked_add(2 + 1)
        .and_then(|n| n.checked_add(owner.len()))
        .ok_or_else(overflow)?;
    let paths = iterate
        .occurrence
        .structural_path
        .len()
        .checked_add(iterate.relative_step_path.len())
        .ok_or_else(overflow)?;
    let amount = sized_work(paths, 2, fixed.checked_add(1).ok_or_else(overflow)?)?;
    work(meter, amount)?;
    super::super::super::super::iterate_root_path(iterate, definitions).map_err(|_| mismatch())
}

// Each lookup authorizes its scalar traversal and complete-path comparisons.
// A later refusal retains earlier debits and leaves the edge output unchanged.
pub(super) fn push_edge(
    anchors: &failure_closure::CoordinateIndex<'_>,
    edges: &mut Vec<(usize, usize)>,
    source: PropagatedLocalAnchor,
    target: PropagatedLocalAnchor,
    meter: &mut Ea4bMeter,
) -> Result<(), Ea4bError> {
    let source = anchors
        .get(&source, &mut |amount| work(meter, amount))
        .map_err(failure_error)?;
    let target = anchors
        .get(&target, &mut |amount| work(meter, amount))
        .map_err(failure_error)?;
    work(meter, 1)?;
    edges
        .try_reserve(1)
        .map_err(|_| Ea4bError::CanonicalEncodingOverflow)?;
    edges.push((source, target));
    Ok(())
}

fn scc_record<'a>(
    rows: &'a SccRows,
    id: OperationalSccId,
    meter: &mut Ea4bMeter,
) -> Result<&'a CanonicalOperationalSccRecord, Ea4bError> {
    let mut found = None;
    for (candidate, record) in rows {
        work(meter, 1)?;
        if *candidate == id {
            if found.replace(record).is_some() {
                return Err(mismatch());
            }
        }
    }
    found.ok_or_else(mismatch)
}

fn member_ordinal(
    record: &CanonicalOperationalSccRecord,
    identity: &CanonicalDefinitionIdentity,
    meter: &mut Ea4bMeter,
) -> Result<Option<u32>, Ea4bError> {
    let mut found = None;
    for member in record.members.iter() {
        work(meter, 1)?;
        if equal_bytes(
            member.definition.canonical_bytes(),
            identity.canonical_bytes(),
            meter,
        )? {
            if found.replace(member.ordinal).is_some() {
                return Err(mismatch());
            }
        }
    }
    Ok(found)
}

fn owning_scc(
    rows: &SccRows,
    identity: &CanonicalDefinitionIdentity,
    meter: &mut Ea4bMeter,
) -> Result<OperationalSccId, Ea4bError> {
    let mut found = None;
    for (id, record) in rows {
        work(meter, 1)?;
        if member_ordinal(record, identity, meter)?.is_some() && found.replace(*id).is_some() {
            return Err(mismatch());
        }
    }
    found.ok_or_else(mismatch)
}

fn validate_target(
    rows: &SccRows,
    owner: &CanonicalDefinitionIdentity,
    candidate: &CanonicalDefinitionIdentity,
    context: &CurrentTraversalCallbackContext,
    arm: &ResolvedTraversalCandidateArm,
    meter: &mut Ea4bMeter,
) -> Result<(), Ea4bError> {
    let source_scc = owning_scc(rows, owner, meter)?;
    let source_record = scc_record(rows, source_scc, meter)?;
    let source_member = member_ordinal(source_record, owner, meter)?.ok_or_else(mismatch)?;
    let kind = match context.kind {
        ResolvedControlKind::OptionMap => CanonicalTraversalKind::OptionMap,
        ResolvedControlKind::VectorMap => CanonicalTraversalKind::VectorMap,
        ResolvedControlKind::Iterate => return Err(mismatch()),
    };
    let expected_kind = CanonicalCallEdgeKind::ClosedTraversalCandidate { kind };
    match &arm.target {
        ResolvedTraversalSymbolicTarget::RecursiveMember {
            source_scc: stated_source,
            target_scc,
            target_member,
        } => {
            work(meter, 1)?;
            if *stated_source != source_scc || *target_scc != source_scc {
                return Err(mismatch());
            }
            if member_ordinal(source_record, candidate, meter)? != Some(*target_member) {
                return Err(mismatch());
            }
        }
        ResolvedTraversalSymbolicTarget::ExternalDefinition { target_scc, target } => {
            work(meter, 1)?;
            if *target_scc == source_scc
                || !equal_bytes(target.canonical_bytes(), candidate.canonical_bytes(), meter)?
            {
                return Err(mismatch());
            }
            if member_ordinal(scc_record(rows, *target_scc, meter)?, candidate, meter)?.is_none() {
                return Err(mismatch());
            }
        }
    }

    // The symbolic target alone is insufficient: it must name the one frozen
    // call edge at this owner, occurrence, callback path and dispatch arm.
    let mut matching_sites = 0usize;
    for edge in source_record.internal_edges.iter() {
        work(meter, 2)?;
        if edge.source_member != source_member || edge.dispatch_arm != Some(arm.ordinal) {
            continue;
        }
        if equal_path(
            &edge.invocation.path,
            &context.occurrence.structural_path,
            meter,
        )? && equal_path(
            &edge.invocation.callback_component_path,
            &context.callback_component_path,
            meter,
        )? {
            matching_sites = matching_sites.checked_add(1).ok_or_else(overflow)?;
            work(meter, 2)?;
            if edge.edge_kind != expected_kind
                || !matches!(&arm.target, ResolvedTraversalSymbolicTarget::RecursiveMember { target_member, .. } if edge.target_member == *target_member)
            {
                return Err(mismatch());
            }
        }
    }
    for edge in source_record.external_dependencies.iter() {
        work(meter, 2)?;
        if edge.source_member != source_member || edge.dispatch_arm != Some(arm.ordinal) {
            continue;
        }
        if equal_path(
            &edge.invocation.path,
            &context.occurrence.structural_path,
            meter,
        )? && equal_path(
            &edge.invocation.callback_component_path,
            &context.callback_component_path,
            meter,
        )? {
            matching_sites = matching_sites.checked_add(1).ok_or_else(overflow)?;
            work(meter, 2)?;
            if edge.edge_kind != expected_kind
                || !matches!(
                    &arm.target,
                    ResolvedTraversalSymbolicTarget::ExternalDefinition { .. }
                )
                || !equal_bytes(
                    edge.target.canonical_bytes(),
                    candidate.canonical_bytes(),
                    meter,
                )?
            {
                return Err(mismatch());
            }
        }
    }
    work(meter, 1)?;
    if matching_sites != 1 {
        return Err(mismatch());
    }
    Ok(())
}

fn validate_control_relations(
    ea3e: &Ea3eReadyOperationalProgram,
    manifest: &CurrentControlManifest,
    source: usize,
    meter: &mut Ea4bMeter,
) -> Result<(), Ea4bError> {
    let p = &ea3e.propagation;
    let snapshot = &p.base.source_binding.snapshot;
    let (kind, expected) = match manifest {
        CurrentControlManifest::Traversal(value) => (value.context.kind, &value.context.occurrence),
        CurrentControlManifest::Iterate(value) => (ResolvedControlKind::Iterate, &value.occurrence),
    };
    let mut seen_expressions = BTreeSet::new();
    for relation in p.topology.controls.iter() {
        work(meter, 1)?;
        if relation.equation.index() != source {
            continue;
        }
        work(meter, 2)?;
        if relation.kind != kind {
            return Err(mismatch());
        }
        let expression = relation.expression.ok_or_else(mismatch)?;
        work(meter, 2)?;
        if !seen_expressions.insert(expression.index()) {
            return Err(mismatch());
        }
        let coordinate = p
            .topology
            .coordinates
            .get(expression.index())
            .ok_or_else(mismatch)?;
        let PropagatedLocalAnchor::Expression { expression: id, .. } = &coordinate.local else {
            return Err(mismatch());
        };
        let mut found = false;
        for (candidate, node) in snapshot.resolved_expressions.iter() {
            work(meter, 1)?;
            if candidate != id {
                continue;
            }
            if found {
                return Err(mismatch());
            }
            found = true;
            let ResolvedOperationalExprNode::Control {
                occurrence,
                equation,
            } = node
            else {
                return Err(mismatch());
            };
            work(meter, 2)?;
            if *equation != manifest.equation()
                || occurrence.owner_definition != expected.owner_definition
                || !equal_path(
                    &occurrence.structural_path,
                    &expected.structural_path,
                    meter,
                )?
            {
                return Err(mismatch());
            }
        }
        if !found {
            return Err(mismatch());
        }
    }
    work(meter, 1)?;
    if seen_expressions.is_empty() {
        return Err(mismatch());
    }
    Ok(())
}

pub(super) fn reconstruct<'a>(
    ea3e: &'a Ea3eReadyOperationalProgram,
    meter: &mut Ea4bMeter,
    reverse: bool,
) -> Result<Option<failure_closure::Closure<'a>>, Ea4bError> {
    let p = &ea3e.propagation;
    let snapshot = &p.base.source_binding.snapshot;
    work(meter, 1)?;
    if snapshot.control_dependencies.is_empty() {
        return Ok(None);
    }

    let anchors =
        failure_closure::CoordinateIndex::build(&p.topology, &mut |amount| work(meter, amount))
            .map_err(failure_error)?;

    // This owned map is needed only for the exact EA-3E Iterate occurrence key.
    let needs_iterate =
        snapshot
            .control_dependencies
            .iter()
            .try_fold(false, |seen, manifest| {
                work(meter, 1)?;
                Ok::<_, Ea4bError>(seen || matches!(manifest, CurrentControlManifest::Iterate(_)))
            })?;
    let definitions = if needs_iterate {
        Some(definition_identities(snapshot, meter)?)
    } else {
        None
    };

    let mut seen_equations = BTreeSet::new();
    let mut edges = Vec::new();
    for manifest in snapshot.control_dependencies.iter() {
        work(meter, 2)?;
        if !seen_equations.insert(manifest.equation()) {
            return Err(mismatch());
        }
        let source = PropagatedLocalAnchor::ControlEquation(manifest.equation());
        let source_index = anchors
            .get(&source, &mut |amount| work(meter, amount))
            .map_err(failure_error)?;
        validate_control_relations(ea3e, manifest, source_index, meter)?;
        match manifest {
            CurrentControlManifest::Traversal(traversal) => {
                work(meter, 1)?;
                if !matches!(
                    traversal.context.kind,
                    ResolvedControlKind::OptionMap | ResolvedControlKind::VectorMap
                ) {
                    return Err(mismatch());
                }
                let CurrentTraversalDisposition::Closed(arms) = &traversal.disposition else {
                    // OpenExplicit and MaximalUnknown remain opaque local-summary seeds.
                    continue;
                };
                let mut owner = None;
                for (_, summary) in snapshot.definition_summaries.iter() {
                    work(meter, 1)?;
                    if summary.definition == traversal.context.occurrence.owner_definition {
                        if owner.replace(&summary.identity).is_some() {
                            return Err(mismatch());
                        }
                    }
                }
                let owner = owner.ok_or_else(mismatch)?;
                for (ordinal, arm) in arms.iter().enumerate() {
                    work(meter, 2)?;
                    if usize::try_from(arm.ordinal).map_err(|_| mismatch())? != ordinal {
                        return Err(mismatch());
                    }
                    let mut candidate = None;
                    for (_, summary) in snapshot.definition_summaries.iter() {
                        work(meter, 1)?;
                        if summary.definition == arm.candidate_definition {
                            if candidate.replace(&summary.identity).is_some() {
                                return Err(mismatch());
                            }
                        }
                    }
                    let candidate = candidate.ok_or_else(mismatch)?;
                    if !equal_bytes(
                        candidate.canonical_bytes(),
                        arm.canonical_definition.canonical_bytes(),
                        meter,
                    )? {
                        return Err(mismatch());
                    }
                    validate_target(
                        &snapshot.scc_records,
                        owner,
                        candidate,
                        &traversal.context,
                        arm,
                        meter,
                    )?;
                    push_edge(
                        &anchors,
                        &mut edges,
                        source.clone(),
                        PropagatedLocalAnchor::Definition(arm.candidate_definition),
                        meter,
                    )?;
                }
            }
            CurrentControlManifest::Iterate(iterate) => {
                let parent = iterate.occurrence.structural_path.as_ref();
                let step = iterate.step_occurrence.structural_path.as_ref();
                let cells = step
                    .len()
                    .checked_mul(2)
                    .and_then(|n| n.checked_add(parent.len()))
                    .and_then(|n| n.checked_add(iterate.relative_step_path.len()))
                    .ok_or_else(overflow)?;
                work(meter, sized_work(cells, 2, 3)?)?;
                if iterate.step_occurrence.owner_definition != iterate.occurrence.owner_definition
                    || iterate.relative_step_path.is_empty()
                    || step.strip_prefix(parent) != Some(iterate.relative_step_path.as_ref())
                {
                    return Err(mismatch());
                }
                let access_path =
                    step_access_path(iterate, definitions.as_ref().ok_or_else(mismatch)?, meter)?;
                push_edge(
                    &anchors,
                    &mut edges,
                    source,
                    PropagatedLocalAnchor::Expression {
                        expression: iterate.step_expression,
                        access_path,
                    },
                    meter,
                )?;
            }
        }
    }

    failure_closure::reconstruct_with_dependencies(
        &p.base,
        anchors,
        &p.facts,
        &edges,
        reverse,
        &mut |amount| work(meter, amount),
    )
    .map(Some)
    .map_err(failure_error)
}
