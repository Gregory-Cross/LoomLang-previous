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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WeightField {
    Presence,
    CatalogueExtent,
    ListExtent,
    ArmOrigins,
    UseOrigins,
}

fn weight_error(
    field: WeightField,
    owner: Option<DefId>,
    ordinary: bool,
    use_ordinal: Option<usize>,
    arm: Option<u32>,
    expected: u64,
    actual: u64,
) -> I2paErrorV1 {
    #[cfg(test)]
    {
        use neutral_front_window::{Site, predicate_refusal};
        let selector = match field {
            WeightField::Presence => 1,
            WeightField::CatalogueExtent => 2,
            WeightField::ListExtent => 3,
            WeightField::ArmOrigins => 4,
            WeightField::UseOrigins => 5,
        };
        let payload = [
            selector,
            u64::from(owner.is_some()),
            owner.map(|id| id.index() as u64).unwrap_or(0),
            u64::from(ordinary),
            u64::from(use_ordinal.is_some()),
            use_ordinal.unwrap_or(0) as u64,
            u64::from(arm.is_some()),
            arm.unwrap_or(0) as u64,
            expected,
            actual,
        ];
        predicate_refusal(
            Site::B12WeightViolation,
            73,
            selector,
            &payload,
            Some(expected),
            Some(actual),
        );
    }
    I2paErrorV1::B12WeightViolation {
        field,
        owner,
        ordinary,
        use_ordinal,
        arm,
        expected,
        actual,
    }
}

fn checked_weight_extents(
    census: &Retained,
    observer: &AuthorityObservationV1,
) -> Result<(), I2paErrorV1> {
    // One presence test, three length reads/conversions, two comparisons,
    // and a bounded seven-field error plus its tag. Prepay before access.
    operation(observer, 1 + 6 + 2 + 8)?;
    let weights = census
        .weights
        .as_ref()
        .ok_or_else(|| weight_error(WeightField::Presence, None, false, None, None, 1, 0))?;
    let expected =
        u64::try_from(census.ord.len()).map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?;
    let catalogue = u64::try_from(weights.origin_catalogue.len())
        .map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?;
    let maximum = u64::try_from(weights.max_origin_list.len())
        .map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?;
    if catalogue != expected {
        return Err(weight_error(
            WeightField::CatalogueExtent,
            None,
            false,
            None,
            None,
            expected,
            catalogue,
        ));
    }
    if maximum != expected {
        return Err(weight_error(
            WeightField::ListExtent,
            None,
            false,
            None,
            None,
            expected,
            maximum,
        ));
    }
    Ok(())
}

fn weights_for_use(
    weights: &super::dimension_acquisition::b12::CheckedWeights,
    owner: DefId,
    ordinary: bool,
    use_ordinal: usize,
    candidates: &OriginAwareCandidateKnowledgeV1,
    observer: &AuthorityObservationV1,
) -> Result<(), I2paErrorV1> {
    operation(observer, 1)?;
    let OriginAwareCandidateKnowledgeV1::Closed { arms } = candidates else {
        return Ok(()); // Open is not an empty closed origin population.
    };
    // Owner index, two indexed reads, two scalar copies, zero accumulator,
    // bounded diagnostic fields, and the one reached diagnostic arm-ordinal
    // read. The preceding extent check is retained.
    operation(observer, 1 + 2 + 2 + 1 + 8 + 1)?;
    let index = owner.index();
    let c = weights
        .origin_catalogue
        .get(index)
        .copied()
        .ok_or_else(|| {
            weight_error(
                WeightField::CatalogueExtent,
                Some(owner),
                ordinary,
                Some(use_ordinal),
                None,
                1,
                0,
            )
        })?;
    let k = weights.max_origin_list.get(index).copied().ok_or_else(|| {
        weight_error(
            WeightField::ListExtent,
            Some(owner),
            ordinary,
            Some(use_ordinal),
            None,
            1,
            0,
        )
    })?;
    let mut origins = 0u64;
    for arm in arms.iter() {
        // Length read, checked width conversion, K comparison, checked sum,
        // and accumulator assignment. No unpriced inner origin scan or set.
        operation(observer, 5)?;
        let amount =
            u64::try_from(arm.origins.len()).map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?;
        if amount > k {
            return Err(weight_error(
                WeightField::ArmOrigins,
                Some(owner),
                ordinary,
                Some(use_ordinal),
                Some(arm.ordinal),
                k,
                amount,
            ));
        }
        origins = origins
            .checked_add(amount)
            .ok_or(I2paErrorV1::CanonicalLengthOverflow)?;
    }
    operation(observer, 1)?;
    if origins > c {
        return Err(weight_error(
            WeightField::UseOrigins,
            Some(owner),
            ordinary,
            Some(use_ordinal),
            None,
            c,
            origins,
        ));
    }
    Ok(())
}

/// C4 Slice 3: no two records of one A product share (owner, path). A product
/// of fewer than two records is trivially unique: no fold, index, sort,
/// comparison or debit. Otherwise, each before its effect: Operation len for
/// the longest-path fold; Operation len for the u32 index and its prepaid
/// disposal; the reviewed sort bound with w = 1 + ceil(m / 4) key words; and
/// Operation (len - 1) * w for the adjacent comparisons.
fn unique_coordinates<'a>(
    len: usize,
    key: impl Fn(usize) -> (DefId, &'a [u16]),
    observer: &AuthorityObservationV1,
    mode: &'static str,
) -> Result<(), I2paErrorV1> {
    if len < 2 {
        return Ok(());
    }
    operation(observer, len)?;
    let longest = (0..len).map(|index| key(index).1.len()).max().unwrap_or(0);
    let width = observer
        .add(1, longest.div_ceil(4))
        .map_err(|e| observed(observer, e))?;
    operation(observer, len)?;
    let mut index = (0..len)
        .map(|position| u32::try_from(position).map_err(|_| I2paErrorV1::CanonicalLengthOverflow))
        .collect::<Result<Vec<u32>, _>>()?;
    #[cfg(test)]
    crate::compiler::callable_materialization::usage_linearity_handoff_v5::c4_source_scan::hooks::tap(
        crate::compiler::callable_materialization::usage_linearity_handoff_v5::c4_source_scan::hooks::Event::Index {
            entries: index.len(),
        },
    );
    let sort = super::dimension_acquisition::complete::boundary_index_sort_work_bound(len, width)
        .ok_or(I2paErrorV1::CanonicalLengthOverflow)?;
    operation(observer, sort)?;
    super::dimension_acquisition::complete::boundary_sort_index_by_key(&mut index, |position| {
        key(*position as usize)
    });
    let compare = (len - 1)
        .checked_mul(width)
        .ok_or(I2paErrorV1::CanonicalLengthOverflow)?;
    operation(observer, compare)?;
    for pair in index.windows(2) {
        let (left, right) = (key(pair[0] as usize), key(pair[1] as usize));
        if left == right {
            return Err(count_error(Some(left.0), mode));
        }
    }
    // K2: the index's disposal was prepaid with its Operation len; its release
    // spends and refunds nothing.
    #[cfg(test)]
    observer.operation_boundary("c4 uniqueness index release", false);
    drop(index);
    #[cfg(test)]
    observer.operation_boundary("c4 uniqueness index release", true);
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
    #[cfg(test)]
    let mut census =
        dimension_acquisition::b12::release_owner(census, observer, "c4 retained release");
    if census.ord.is_empty() && census.trav.is_empty() && census.current.is_empty() {
        if census.total != 0
            || !census.seeds.is_empty()
            || !traversal.invocations.is_empty()
            || !ordinary.invocations.is_empty()
        {
            return Err(count_error(None, "empty"));
        }
        // Preserve the existing empty-population refusal before new checks.
        checked_weight_extents(&census, observer)?;
        return Ok(());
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
    // C4 Slice 3, D-C4-6(b'): counts, membership and completion leave only
    // repeated coordinates. Check each product with one charged borrowed index
    // at a time; it is dropped before the next product and before containment.
    unique_coordinates(
        traversal.invocations.len(),
        |index| {
            let record = &traversal.invocations[index];
            (record.owner_definition, &*record.structural_occurrence)
        },
        observer,
        "traversal uniqueness",
    )?;
    unique_coordinates(
        ordinary.invocations.len(),
        |index| {
            let record = &ordinary.invocations[index];
            (record.owner_definition, &*record.structural_occurrence)
        },
        observer,
        "ordinary uniqueness",
    )?;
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
    // Keep all existing count, membership, completion and containment checks
    // ahead of the added weight phase, including their refusal precedence.
    checked_weight_extents(&census, observer)?;
    // Origin sets are unique within each arm, arms have distinct definitions,
    // and containment just proved each origin's one produced definition agrees
    // with that arm. Therefore summing arm lengths counts distinct use origins.
    // This is the actual A producer route; no raw supplied replay is admitted.
    operation(observer, 1)?;
    let weights = census
        .weights
        .as_ref()
        .ok_or_else(|| weight_error(WeightField::Presence, None, false, None, None, 1, 0))?;
    for (ordinal, record) in traversal.invocations.iter().enumerate() {
        operation(observer, 2)?; // owner read and candidate borrow before call
        weights_for_use(
            weights,
            record.owner_definition,
            false,
            ordinal,
            &record.candidates,
            observer,
        )?;
    }
    for (ordinal, record) in ordinary.invocations.iter().enumerate() {
        operation(observer, 2)?; // owner read and candidate borrow before call
        weights_for_use(
            weights,
            record.owner_definition,
            true,
            ordinal,
            &record.candidates,
            observer,
        )?;
    }
    Ok(())
}
