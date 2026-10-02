//! Producer-bound post-A census and origin containment, before B allocates.
//!
//! This is not an issuing interface for supplied F: the authenticated producer
//! owns the retained census and consumes it exactly once at this boundary.
use super::dimension_acquisition::b12::Retained;
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_origin::{
    CallableCandidateOriginV1, I2bOriginError,
};
use crate::compiler::source_entry_transport::TransportSeedV1;
use crate::pcg::ids::{DefId, MonoCatId};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;
use cranelift_entity::EntityRef;

#[cfg(test)]
#[path = "i2p_b12_boundary_tests.rs"]
mod tests;

fn observed(observer: &AuthorityObservationV1, error: I1Error) -> I2paErrorV1 {
    observed_i2pa_error(observer, error.into())
}

fn operation(observer: &AuthorityObservationV1, amount: usize) -> Result<(), I2paErrorV1> {
    observer
        .charge(AuthorityWorkV1::Operation, amount)
        .map_err(|e| observed(observer, e))
}

fn count_error(owner: Option<DefId>, mode: &'static str) -> I2paErrorV1 {
    I2paErrorV1::B12CountMismatch { owner, mode }
}

fn universe(owner: DefId, arm: u32, origin: usize) -> I2paErrorV1 {
    I2paErrorV1::ReservationUniverseViolation { owner, arm, origin }
}

fn child_count(node: &MonoCatNode) -> Result<usize, I2paErrorV1> {
    use MonoCatNode::*;
    Ok(match node {
        CatCompose { .. } | CatFanout { .. } | CatCase { .. } => 2,
        CatSelect { .. } | CatIf { .. } => 3,
        CatEval { arguments, .. } => arguments
            .len()
            .checked_add(1)
            .ok_or(I2paErrorV1::CanonicalLengthOverflow)?,
        CatApplyStatic { .. } | CatIterate { .. } | CatCaptureAccess { .. } | Metadata { .. } => 1,
        Drop { cascade, .. } | RcInc { cascade, .. } => 1 + usize::from(cascade.is_some()),
        CatIdentity
        | CatFst
        | CatSnd
        | CatUnit
        | CatInl
        | CatInr
        | CatPrimitive { .. }
        | CatEvidenceOperation { .. }
        | CatConstant(_)
        | CatCurry { .. }
        | CatUncurry { .. }
        | CatFix { .. }
        | CatCurrentClosure
        | CatTailRec { .. } => 0,
    })
}

fn occurrence<'a>(
    module: &'a MonoCatModule,
    owner: DefId,
    path: &[u16],
    observer: &AuthorityObservationV1,
    mode: &'static str,
) -> Result<&'a MonoCatNode, I2paErrorV1> {
    let mut node = module
        .definitions
        .get(owner)
        .ok_or(count_error(Some(owner), mode))?
        .root;
    for ordinal in path {
        observer
            .charge(AuthorityWorkV1::RecordVisit, 1)
            .map_err(|e| observed(observer, e))?;
        let value = module
            .graph
            .nodes
            .get(node)
            .ok_or(count_error(Some(owner), mode))?;
        let children = child_count(value)?;
        let amount = observer
            .add(children, 1)
            .map_err(|e| observed(observer, e))?;
        operation(observer, amount)?;
        let mut selected = None;
        let mut position = 0;
        value.visit_children(|child| {
            if position == usize::from(*ordinal) {
                selected = Some(child);
            }
            position += 1;
        });
        node = selected.ok_or(count_error(Some(owner), mode))?;
    }
    module
        .graph
        .nodes
        .get(node)
        .ok_or(count_error(Some(owner), mode))
}

fn relation<'a>(
    shadow: &'a ShadowCallableUsageAuthorityV1,
    construction: &StableCallableConstructionIdentityV5,
    observer: &AuthorityObservationV1,
    owner: DefId,
    arm: u32,
    origin: usize,
) -> Result<&'a ConstructionRelationV1, I2paErrorV1> {
    let values = &shadow.relations.constructions;
    let mut lo = 0;
    let mut hi = values.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        operation(observer, 1)?;
        observer
            .precharge_canonical_ordering_comparison(
                construction.canonical_bytes().len(),
                values[mid].construction.canonical_bytes().len(),
            )
            .map_err(|e| observed(observer, e))?;
        if values[mid].construction.canonical_bytes() < construction.canonical_bytes() {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    if lo == values.len() {
        return Err(universe(owner, arm, origin));
    }
    observer
        .precharge_structural_equality(
            construction.canonical_bytes().len(),
            values[lo].construction.canonical_bytes().len(),
        )
        .map_err(|e| observed(observer, e))?;
    if values[lo].construction.canonical_bytes() != construction.canonical_bytes() {
        return Err(universe(owner, arm, origin));
    }
    Ok(&values[lo])
}

fn seed_prefix(seed: &TransportSeedV1) -> (DefId, DefId, DefId, MonoCatId) {
    (
        seed.dest_owner,
        seed.helper,
        seed.origin_owner,
        seed.origin_node,
    )
}

fn seed<'a>(
    values: &'a [TransportSeedV1],
    key: (DefId, DefId, DefId, MonoCatId),
    observer: &AuthorityObservationV1,
    owner: DefId,
    arm: u32,
    origin: usize,
) -> Result<&'a TransportSeedV1, I2paErrorV1> {
    let mut lo = 0;
    let mut hi = values.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        operation(observer, 5)?;
        if seed_prefix(&values[mid]) < key {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    if lo == values.len() {
        return Err(universe(owner, arm, origin));
    }
    operation(observer, 4)?;
    if seed_prefix(&values[lo]) != key {
        return Err(universe(owner, arm, origin));
    }
    Ok(&values[lo])
}

fn containment(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    census: &Retained,
    owner: DefId,
    candidates: &OriginAwareCandidateKnowledgeV1,
    observer: &AuthorityObservationV1,
) -> Result<(), I2paErrorV1> {
    let OriginAwareCandidateKnowledgeV1::Closed { arms } = candidates else {
        return Ok(());
    };
    for arm in arms.iter() {
        for (origin_index, origin) in arm.origins.iter().enumerate() {
            let CallableCandidateOriginV1::Construction {
                construction,
                produced_definition,
                ..
            } = origin
            else {
                return Err(universe(owner, arm.ordinal, origin_index));
            };
            let r = relation(
                shadow,
                construction,
                observer,
                owner,
                arm.ordinal,
                origin_index,
            )?;
            let produced = i2b_candidate_origin::transport_map_get_observed(
                &shadow.owners,
                &r.helper,
                observer,
            )
            .map_err(|error| {
                let frozen = match error {
                    I2bOriginError::Identity(error) => error.into(),
                    I2bOriginError::ResourceCounterOverflow(resource) => {
                        I2paErrorV1::ResourceCounterOverflow(resource)
                    }
                    _ => universe(owner, arm.ordinal, origin_index),
                };
                observed_i2pa_error(observer, frozen)
            })?
            .ok_or(universe(owner, arm.ordinal, origin_index))?;
            if !observer
                .compare_bytes(
                    produced_definition.canonical_bytes(),
                    produced.canonical_bytes(),
                )
                .map_err(|e| observed(observer, e))?
            {
                return Err(universe(owner, arm.ordinal, origin_index));
            }
            operation(observer, 1)?;
            if r.helper != arm.definition {
                return Err(universe(owner, arm.ordinal, origin_index));
            }
            operation(observer, 1)?;
            if r.owner == owner {
                continue;
            }
            operation(observer, 3)?;
            if census.current.get(owner.index()).copied().unwrap_or(0) != 0
                && r.helper == owner
                && (r.kind == CallableConstructionKind::Fix
                    || (r.kind == CallableConstructionKind::Curry
                        && module
                            .recursive_callable_sites
                            .get(r.node)
                            .copied()
                            .unwrap_or(false)))
            {
                continue;
            }
            operation(observer, 1)?;
            if r.kind != CallableConstructionKind::Curry || !r.path.is_empty() {
                return Err(universe(owner, arm.ordinal, origin_index));
            }
            let transported = seed(
                &census.seeds,
                (owner, r.helper, r.owner, r.node),
                observer,
                owner,
                arm.ordinal,
                origin_index,
            )?;
            operation(observer, 1)?;
            if transported.protocol != r.protocol_ref.local {
                return Err(universe(owner, arm.ordinal, origin_index));
            }
        }
    }
    Ok(())
}

/// Consuming the retained source census keeps it out of B/C/reverse F/D.
/// A is the sole origin producer at this call site; raw-F validation is separate.
pub(super) fn check(
    mut census: Retained,
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    observer: &AuthorityObservationV1,
) -> Result<(), I2paErrorV1> {
    if census.ord.is_empty() && census.trav.is_empty() && census.current.is_empty() {
        return if census.total == 0
            && census.seeds.is_empty()
            && traversal.invocations.is_empty()
            && ordinary.invocations.is_empty()
        {
            Ok(())
        } else {
            Err(count_error(None, "empty"))
        };
    }
    let definitions = module.definitions.len();
    if census.ord.len() != definitions
        || census.trav.len() != definitions
        || census.current.len() != definitions
    {
        return Err(count_error(None, "extent"));
    }
    for record in traversal.invocations.iter() {
        observer
            .charge(AuthorityWorkV1::RecordVisit, 1)
            .map_err(|e| observed(observer, e))?;
        operation(observer, 2)?;
        let slot = census
            .trav
            .get_mut(record.owner_definition.index())
            .ok_or(count_error(Some(record.owner_definition), "traversal"))?;
        if *slot == 0 {
            return Err(count_error(Some(record.owner_definition), "traversal"));
        }
        *slot -= 1;
        let at = occurrence(
            module,
            record.owner_definition,
            &record.structural_occurrence,
            observer,
            "traversal",
        )?;
        if !matches!(at, MonoCatNode::CatPrimitive { primitive, .. }
            if matches!(primitive, PrimitiveId::OptionMap | PrimitiveId::VectorMap) && *primitive == record.primitive)
            || record.callback_component_path.as_ref() != [0]
        {
            return Err(count_error(
                Some(record.owner_definition),
                "traversal membership",
            ));
        }
    }
    for record in ordinary.invocations.iter() {
        observer
            .charge(AuthorityWorkV1::RecordVisit, 1)
            .map_err(|e| observed(observer, e))?;
        operation(observer, 2)?;
        let slot = census
            .ord
            .get_mut(record.owner_definition.index())
            .ok_or(count_error(Some(record.owner_definition), "ordinary"))?;
        if *slot == 0 {
            return Err(count_error(Some(record.owner_definition), "ordinary"));
        }
        *slot -= 1;
        let at = occurrence(
            module,
            record.owner_definition,
            &record.structural_occurrence,
            observer,
            "ordinary",
        )?;
        if !matches!(at, MonoCatNode::CatEval { closure, .. }
            if module.graph.nodes.get(*closure).is_some_and(|value| !matches!(value, MonoCatNode::CatCurrentClosure)))
        {
            return Err(count_error(
                Some(record.owner_definition),
                "ordinary membership",
            ));
        }
    }
    let completion = observer
        .add(definitions, definitions)
        .map_err(|e| observed(observer, e))?;
    operation(observer, completion)?;
    for (owner, remaining) in census.trav.iter().enumerate() {
        if *remaining != 0 {
            return Err(count_error(Some(DefId::new(owner)), "traversal completion"));
        }
    }
    for (owner, remaining) in census.ord.iter().enumerate() {
        if *remaining != 0 {
            return Err(count_error(Some(DefId::new(owner)), "ordinary completion"));
        }
    }
    // Complete the independent occurrence census before any origin-universe
    // comparison. Both A products remain borrowed, and no view is allocated.
    for record in traversal.invocations.iter() {
        containment(
            module,
            shadow,
            &census,
            record.owner_definition,
            &record.candidates,
            observer,
        )?;
    }
    for record in ordinary.invocations.iter() {
        containment(
            module,
            shadow,
            &census,
            record.owner_definition,
            &record.candidates,
            observer,
        )?;
    }
    Ok(())
}
