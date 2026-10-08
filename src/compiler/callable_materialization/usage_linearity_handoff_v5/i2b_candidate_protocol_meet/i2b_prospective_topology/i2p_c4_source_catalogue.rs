//! Slice 2 source-only reservation inputs. All rows are private pricing data.
use super::super::super::transport;
use super::*;
use crate::compiler::callable_materialization as cm;
use crate::pcg::arena::CaptureSourceAuthority;
use crate::pcg::callable_topology::{CaptureModeRequirement, CaptureSource};
use crate::pcg::ids::CallableEntrySignatureId;

#[cfg(test)]
#[path = "i2p_c4_slice2_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "i2p_c4_evidence_tests.rs"]
mod evidence_tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Construction {
    owner: DefId,
    node: MonoCatId,
    helper: DefId,
    kind: CallableConstructionKind,
    protocol: Option<CallableEntrySignatureId>,
    captures: usize,
    paths: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Bounds {
    definitions: usize,
    nodes: usize,
    scalars: [usize; 6],
    local: usize,
    uses: usize,
    traversal: usize,
    seeds: usize,
}

impl Bounds {
    pub(super) fn query(
        acquired: &Acquired<'_>,
        observer: &AuthorityObservationV1,
    ) -> Result<Self, Error> {
        operation(observer, 32)?;
        let census = acquired.b12.as_ref().ok_or(Error::ExtentMismatch)?;
        let definitions = acquired.module.definitions.len();
        let selected = acquired.extents.transport.b12_kinds != [0; 3];
        let d = if selected { definitions } else { 0 };
        if census.local.len() != d
            || census.retained.trav.len() != d
            || census.retained.ord.len() != d
        {
            return Err(Error::ExtentMismatch);
        }
        operation(observer, mul(6, d)?)?;
        let local = census.local.iter().copied().try_fold(0, add)?;
        let traversal = census.retained.trav.iter().copied().try_fold(0, add)?;
        let ordinary = census.retained.ord.iter().copied().try_fold(0, add)?;
        if add(ordinary, traversal)? != census.retained.total {
            return Err(Error::ExtentMismatch);
        }
        Ok(Self {
            definitions,
            nodes: acquired.module.graph.nodes.len(),
            scalars: census.scalars.source_operands(),
            local,
            uses: census.retained.total,
            traversal,
            seeds: census.retained.seeds.len(),
        })
    }

    fn construction_capacity(self) -> Result<usize, Error> {
        add(self.local, self.scalars[5])
    }
    fn arm_capacity(self) -> Result<usize, Error> {
        add_many([self.local, self.seeds, self.definitions])
    }
    pub(super) fn storage(self) -> Result<usize, Error> {
        add_many([
            size_of::<Catalogue>(),
            mul(self.definitions, size_of::<DefinitionInput>())?,
            mul(self.definitions, 2 * size_of::<u64>())?, // recursion and max capture access
            mul(self.nodes, 4 * size_of::<usize>())?,     // stamp, ordinal, site, current helper
            mul(self.construction_capacity()?, size_of::<Construction>())?,
            mul(
                self.scalars[3],
                size_of::<DirectKey>() + size_of::<DirectInput>(),
            )?,
            mul(self.uses, size_of::<OwnedUse>())?,
            mul(add(self.definitions, 1)?, size_of::<usize>())?,
            mul(self.arm_capacity()?, size_of::<ProtocolArmInput>())?,
        ])
    }
}

fn scratch(needed: usize, allowance: Allowance) -> Result<(), Error> {
    if needed > allowance.scratch_bytes {
        Err(Error::ScratchAllowance)
    } else {
        Ok(())
    }
}

fn zeros<T: Copy>(n: usize, value: T) -> Result<Vec<T>, Error> {
    let mut rows = reserve(n)?;
    rows.resize(n, value);
    Ok(rows)
}

fn construction(
    module: &MonoCatModule,
    owner: DefId,
    node: MonoCatId,
    value: &MonoCatNode,
    observer: &AuthorityObservationV1,
) -> Result<Option<Construction>, Error> {
    operation(observer, 40)?; // source branch, scalar accesses, checked target/protocol association
    let (helper, kind, captures) = match value {
        MonoCatNode::CatCurry { func, captures } => {
            // Full source capture list, including duplicate and missing-authority refusals.
            // BTreeMap access is bounded by its stored population, before every access.
            for (i, binder) in captures.iter().enumerate() {
                operation(
                    observer,
                    add_many([8, i, module.capture_source_authorities.len()])?,
                )?;
                if captures[..i].contains(binder)
                    || !module
                        .capture_source_authorities
                        .contains_key(&(node, *binder))
                {
                    return Err(Error::ExtentMismatch);
                }
            }
            (*func, CallableConstructionKind::Curry, captures.len())
        }
        MonoCatNode::CatFix { func } => (*func, CallableConstructionKind::Fix, 0),
        MonoCatNode::CatUncurry { func } => (*func, CallableConstructionKind::Uncurry, 0),
        // The global current association is checked after all source owners are scanned.
        MonoCatNode::CatCurrentClosure => (owner, CallableConstructionKind::CurrentClosure, 0),
        MonoCatNode::CatConstant(_) => {
            let Some(declaration) = module.static_definition_targets.get(node).and_then(|x| *x)
            else {
                return Ok(None);
            };
            (
                cm::static_callable_target(module, declaration)
                    .map_err(|_| Error::ExtentMismatch)?,
                CallableConstructionKind::StaticDefinitionReference,
                0,
            )
        }
        _ => return Ok(None),
    };
    let protocol = if kind == CallableConstructionKind::CurrentClosure {
        None
    } else {
        let protocol =
            cm::definition_protocol(module, helper).map_err(|_| Error::ExtentMismatch)?;
        if cm::protocol_for_node(module, owner, node)
            .map_err(|_| Error::ExtentMismatch)?
            .is_some_and(|actual| actual != protocol)
        {
            return Err(Error::ExtentMismatch);
        }
        Some(protocol)
    };
    Ok(Some(Construction {
        owner,
        node,
        helper,
        kind,
        protocol,
        captures,
        paths: 1,
    }))
}

pub(super) struct Parts {
    pub(super) definitions: Vec<DefinitionInput>,
    pub(super) recursive: Vec<u64>,
    pub(super) constructions: Vec<Construction>,
    pub(super) direct_keys: Vec<DirectKey>,
    pub(super) direct: Vec<DirectInput>,
    pub(super) uses: Vec<OwnedUse>,
    pub(super) offsets: Vec<usize>,
    pub(super) arms: Vec<ProtocolArmInput>,
    pub(super) noncurrent: u64,
    pub(super) captures: u64,
    pub(super) weighted_captures: u64,
    pub(super) candidate_edges: u64,
    pub(super) iterations: u64,
}

pub(super) fn scan(
    acquired: &Acquired<'_>,
    reverse: bool,
    bounds: Bounds,
    max_product_width: u64,
    observer: &AuthorityObservationV1,
    allowance: Allowance,
    retained: usize,
) -> Result<Parts, Error> {
    #[cfg(test)]
    let _evidence_scope = evidence_tests::scan_scope();
    operation(observer, 64)?; // bound arithmetic and all request/header lifetimes
    let storage = bounds.storage()?;
    scratch(add(retained, storage)?, allowance)?;
    // Initialization and disposal of all scalar arrays are paid before allocation.
    operation(
        observer,
        add(mul(16, bounds.nodes)?, mul(40, bounds.definitions)?)?,
    )?;
    operation(
        observer,
        add_many([
            bounds.construction_capacity()?,
            mul(2, bounds.scalars[3])?,
            bounds.uses,
            add(bounds.definitions, 1)?,
            bounds.arm_capacity()?,
        ])?,
    )?;
    let module = acquired.module;
    let census = acquired.b12.as_ref().ok_or(Error::ExtentMismatch)?;
    let mut definitions = reserve(bounds.definitions)?;
    for (key, def) in module.definitions.iter() {
        definitions.push(DefinitionInput {
            key: u64_from(key.index())?,
            structural_occurrences: 0,
            fanouts: 0,
            amplifying_fanouts: 0,
            injections: 0,
            callable_leaf_max: u64_from(acquired.extents.consulted_leaf_maximum.max(1))?,
            origin_catalogue: 0,
            max_origin_list: 0,
            transported_distinct: 0,
            transported_seeds: 0,
            profile_arity: definition_arity(def.kind, def.user_parameter_count),
            noncurrent_constructions: 0,
            current_closures: 0,
            traversal_active: false,
            ordinary_active: false,
        });
    }
    let mut recursive = zeros(bounds.definitions, 0u64)?;
    let mut captures_required = zeros(bounds.definitions, 0u64)?;
    let mut stamps = zeros(bounds.nodes, usize::MAX)?;
    let mut ordinals = zeros(bounds.nodes, 0usize)?;
    let mut sites = zeros(bounds.nodes, usize::MAX)?;
    let mut current_helpers = zeros(bounds.nodes, usize::MAX)?;
    let mut constructions: Vec<Construction> = reserve(bounds.construction_capacity()?)?;
    let mut direct_keys = reserve(bounds.scalars[3])?;
    let mut direct = reserve(bounds.scalars[3])?;
    let mut uses = reserve(bounds.uses)?;
    let mut frontier = transport::Pending::default();
    let mut scalars = [0usize; 6];
    let mut traversal_base = if reverse { bounds.traversal } else { 0 };
    let mut owners = module.definitions.iter();
    while let Some((owner, def)) = if reverse {
        owners.next_back()
    } else {
        owners.next()
    } {
        operation(observer, 12)?;
        let owner_traversals = census
            .retained
            .trav
            .get(owner.index())
            .copied()
            .unwrap_or(0);
        if reverse {
            traversal_base = traversal_base
                .checked_sub(owner_traversals)
                .ok_or(Error::ExtentMismatch)?;
        }
        let mut traversal_ordinal = 0usize;
        frontier.ensure(1, add(retained, storage)?, allowance, observer)?;
        frontier.frames.push(transport::PendingFrame {
            node: def.root,
            depth: 0,
        });
        while let Some(frame) = frontier.frames.last().copied() {
            #[cfg(test)]
            evidence_tests::begin_occurrence(
                owner,
                frame.node,
                frontier.frames.len(),
                scalars,
                &stamps,
                &ordinals,
                &sites,
                &current_helpers,
                &definitions,
                constructions.len(),
                uses.len(),
            );
            transport::visit(observer, 1)?;
            // Per path: scalar checks/updates, generation/ordinal/site accesses,
            // row counters, direct/use discrimination, bounded 32-node fanout query,
            // and one dispatch of the independent static-Evidence source guard.
            operation(observer, 193)?;
            frontier.frames.pop();
            scalars[0] = add(scalars[0], 1)?;
            scalars[1] = add(scalars[1], frame.depth)?;
            scalars[2] = scalars[2].max(frame.depth);
            #[cfg(test)]
            evidence_tests::popped(frontier.frames.len(), scalars);
            if scalars[0] > bounds.scalars[0]
                || scalars[1] > bounds.scalars[1]
                || scalars[2] > bounds.scalars[2]
            {
                return Err(Error::ExtentMismatch);
            }
            let value = module
                .graph
                .nodes
                .get(frame.node)
                .ok_or(Error::MissingObject)?;
            let evidence_survived = matches!(value, MonoCatNode::CatEvidenceOperation { .. });
            #[cfg(test)]
            evidence_tests::read_and_checked();
            if evidence_survived {
                return Err(Error::Observed(
                    super::super::super::super::c4_static_evidence_survived(
                        observer, owner, frame.node,
                    ),
                ));
            }
            let node = frame.node.index();
            let stamp = stamps.get_mut(node).ok_or(Error::MissingObject)?;
            if *stamp != owner.index() {
                *stamp = owner.index();
                ordinals[node] = 0;
                sites[node] = usize::MAX;
            }
            let ordinal = ordinals[node];
            ordinals[node] = add(ordinal, 1)?;
            let owner_row = row_mut(&mut definitions, owner)?;
            add_u64(&mut owner_row.structural_occurrences, 1)?;
            #[cfg(test)]
            evidence_tests::protected(
                stamps[node],
                ordinals[node],
                sites[node],
                current_helpers[node],
                owner_row.structural_occurrences,
            );
            match value {
                MonoCatNode::CatFanout { left, right } => {
                    add_u64(&mut owner_row.fanouts, 1)?;
                    if !(zero_leaf_branch(module, *left) && zero_leaf_branch(module, *right)) {
                        add_u64(&mut owner_row.amplifying_fanouts, 1)?;
                    }
                }
                MonoCatNode::CatInl | MonoCatNode::CatInr => add_u64(&mut owner_row.injections, 1)?,
                MonoCatNode::CatIterate { .. } => scalars[4] = add(scalars[4], 1)?,
                MonoCatNode::CatCurrentClosure => scalars[5] = add(scalars[5], 1)?,
                MonoCatNode::CatCaptureAccess { capture_index, .. } => {
                    captures_required[owner.index()] =
                        captures_required[owner.index()].max(u64_from(add(*capture_index, 1)?)?);
                }
                _ => {}
            }
            if ordinal == 0 {
                if let Some(site) = construction(module, owner, frame.node, value, observer)? {
                    if constructions.len() >= bounds.construction_capacity()? {
                        return Err(Error::ExtentMismatch);
                    }
                    operation(observer, 1)?;
                    sites[node] = constructions.len();
                    constructions.push(site);
                }
            } else if sites[node] != usize::MAX {
                let site = constructions
                    .get_mut(sites[node])
                    .ok_or(Error::ExtentMismatch)?;
                site.paths = add(site.paths, 1)?;
            }
            if let MonoCatNode::CatFix { func } | MonoCatNode::CatCurry { func, .. } = value {
                if matches!(value, MonoCatNode::CatFix { .. })
                    || module
                        .recursive_callable_sites
                        .get(frame.node)
                        .copied()
                        .unwrap_or(false)
                {
                    let r = recursive
                        .get_mut(func.index())
                        .ok_or(Error::ExtentMismatch)?;
                    add_u64(r, 1)?;
                }
            }
            let direct_source = match value {
                MonoCatNode::CatApplyStatic { callee, .. } => {
                    if module
                        .definitions
                        .get(*callee)
                        .ok_or(Error::ExtentMismatch)?
                        .kind
                        == DefinitionKind::Closure
                    {
                        return Err(Error::ExtentMismatch);
                    }
                    Some((DirectKind::ApplyStatic, *callee, None))
                }
                MonoCatNode::CatTailRec { func } => Some((
                    if *func == owner {
                        DirectKind::TailSelf
                    } else {
                        DirectKind::TailDefinition
                    },
                    *func,
                    Some(definition_arity(def.kind, def.user_parameter_count)),
                )),
                MonoCatNode::CatEval { closure, .. }
                    if matches!(
                        module.graph.nodes.get(*closure),
                        Some(MonoCatNode::CatCurrentClosure)
                    ) =>
                {
                    Some((DirectKind::CurrentClosure, owner, None))
                }
                _ => None,
            };
            if let Some((kind, target, known_arguments)) = direct_source {
                scalars[3] = add(scalars[3], 1)?;
                if direct.len() >= bounds.scalars[3] {
                    return Err(Error::ExtentMismatch);
                }
                let arguments = if kind == DirectKind::CurrentClosure {
                    // Raw nonhelper occurrences are omitted by the existing V4
                    // rule. Do not demand their unused application authority.
                    0
                } else {
                    match known_arguments {
                        Some(n) => n,
                        None => u64_from(
                            module
                                .graph
                                .application_argument_counts
                                .get(frame.node)
                                .and_then(|x| *x)
                                .ok_or(Error::ExtentMismatch)?,
                        )?,
                    }
                };
                let target_row = row(&definitions, target)?;
                #[cfg(test)]
                observer.operation_boundary("c4 direct row", false);
                operation(observer, 2)?;
                direct_keys.push(DirectKey {
                    owner,
                    node: frame.node,
                    path_ordinal: ordinal,
                    kind,
                });
                direct.push(DirectInput {
                    profile_arity: target_row.profile_arity,
                    arguments,
                    inherited_current: 0,
                    max_product_width,
                });
                #[cfg(test)]
                observer.operation_boundary("c4 direct row", true);
            } else {
                let key = match value {
                    MonoCatNode::CatEval { .. } => Some(UseKey::Ordinary {
                        owner,
                        node: frame.node,
                        path_ordinal: ordinal,
                    }),
                    MonoCatNode::CatPrimitive {
                        primitive: PrimitiveId::OptionMap | PrimitiveId::VectorMap,
                        ..
                    } => {
                        cm::traversal_callable_protocol(module, owner, frame.node)
                            .map_err(|_| Error::ExtentMismatch)?;
                        let key = UseKey::Traversal {
                            invocation_ordinal: add(traversal_base, traversal_ordinal)?,
                        };
                        traversal_ordinal = add(traversal_ordinal, 1)?;
                        Some(key)
                    }
                    _ => None,
                };
                if let Some(key) = key {
                    if uses.len() >= bounds.uses {
                        return Err(Error::ExtentMismatch);
                    }
                    let row = row_mut(&mut definitions, owner)?;
                    row.ordinary_active = true;
                    row.traversal_active |= matches!(key, UseKey::Traversal { .. });
                    operation(observer, 1)?;
                    uses.push(OwnedUse::Potential {
                        key,
                        owner,
                        node: frame.node,
                        path_ordinal: ordinal,
                    });
                }
            }
            let children = transport::child_count(value)?;
            if children > usize::from(u16::MAX) + 1 {
                return Err(Error::ExtentMismatch);
            }
            if children != 0 {
                let start = frontier.frames.len();
                frontier.ensure(
                    add(start, children)?,
                    add(retained, storage)?,
                    allowance,
                    observer,
                )?;
                transport::visit(observer, mul(2, children)?)?;
                operation(observer, mul(4, children)?)?;
                let depth = add(frame.depth, 1)?;
                let mut actual = 0;
                value.visit_children(|node| {
                    if actual < children {
                        frontier
                            .frames
                            .push(transport::PendingFrame { node, depth });
                    }
                    actual += 1;
                });
                if actual != children {
                    return Err(Error::ExtentMismatch);
                }
                operation(observer, add(1, mul(8, children / 2)?)?)?;
                frontier.frames[start..].reverse(); // smallest child ordinal is popped first
            }
        }
        if traversal_ordinal != owner_traversals {
            return Err(Error::ExtentMismatch);
        }
        if !reverse {
            traversal_base = add(traversal_base, owner_traversals)?;
        }
    }
    operation(observer, 8)?;
    if scalars != bounds.scalars
        || uses.len() != bounds.uses
        || traversal_base != if reverse { 0 } else { bounds.traversal }
    {
        return Err(Error::ExtentMismatch);
    }
    // The global CurrentClosure relation is source-derived, including owners
    // which reach a current node without being the selected recursive helper.
    operation(observer, mul(64, constructions.len())?)?;
    for site in &constructions {
        if site.kind == CallableConstructionKind::CurrentClosure
            && recursive[site.owner.index()] != 0
        {
            let slot = &mut current_helpers[site.node.index()];
            if *slot != usize::MAX && *slot != site.owner.index() {
                return Err(Error::ExtentMismatch);
            }
            *slot = site.owner.index();
        }
    }
    for site in &constructions {
        if site.kind == CallableConstructionKind::CurrentClosure
            && current_helpers[site.node.index()] == usize::MAX
        {
            return Err(Error::ExtentMismatch);
        }
    }
    constructions.retain(|site| {
        site.kind != CallableConstructionKind::CurrentClosure
            || current_helpers[site.node.index()] == site.owner.index()
    });
    operation(observer, mul(32, direct.len())?)?;
    let mut kept = 0;
    for i in 0..direct.len() {
        let key = direct_keys[i];
        if key.kind == DirectKind::CurrentClosure {
            let MonoCatNode::CatEval { closure, .. } = &module.graph.nodes[key.node] else {
                return Err(Error::ExtentMismatch);
            };
            let helper = current_helpers[closure.index()];
            if helper == usize::MAX {
                return Err(Error::ExtentMismatch);
            }
            if helper != key.owner.index() {
                continue;
            }
            direct[i].arguments = u64_from(
                module
                    .graph
                    .application_argument_counts
                    .get(key.node)
                    .and_then(|x| *x)
                    .ok_or(Error::ExtentMismatch)?,
            )?;
            direct[i].inherited_current = recursive[helper];
        }
        direct_keys[kept] = key;
        direct[kept] = direct[i];
        kept += 1;
    }
    direct_keys.truncate(kept);
    direct.truncate(kept);
    let (mut noncurrent, mut captures, mut weighted_captures) = (0u64, 0u64, 0u64);
    operation(observer, mul(96, constructions.len())?)?; // complete protocol/capture and population fold
    for site in &mut constructions {
        let protocol =
            cm::definition_protocol(module, site.helper).map_err(|_| Error::ExtentMismatch)?;
        if site.protocol.is_some_and(|p| p != protocol)
            || cm::protocol_for_node(module, site.owner, site.node)
                .map_err(|_| Error::ExtentMismatch)?
                .is_some_and(|p| p != protocol)
            || captures_required[site.helper.index()] > u64_from(site.captures)?
        {
            return Err(Error::ExtentMismatch);
        }
        site.protocol = Some(protocol);
        add_u64(&mut captures, site.captures)?;
        if site.kind == CallableConstructionKind::CurrentClosure {
            add_u64(
                &mut row_mut(&mut definitions, site.helper)?.current_closures,
                site.paths,
            )?;
        } else {
            add_u64(&mut noncurrent, site.paths)?;
            add_u64(&mut weighted_captures, mul(site.paths, site.captures)?)?;
            add_u64(
                &mut row_mut(&mut definitions, site.owner)?.origin_catalogue,
                site.paths,
            )?;
            add_u64(
                &mut row_mut(&mut definitions, site.helper)?.noncurrent_constructions,
                site.paths,
            )?;
        }
    }
    operation(observer, mul(24, bounds.definitions)?)?;
    shadow_local_marginals(acquired, &definitions)?;
    operation(observer, mul(24, constructions.len())?)?; // inherited-current source fold
    for site in &constructions {
        if site.kind == CallableConstructionKind::CurrentClosure {
            let inherited = row(&definitions, site.helper)?.noncurrent_constructions;
            let row = row_mut(&mut definitions, site.owner)?;
            row.origin_catalogue = row
                .origin_catalogue
                .checked_add(inherited)
                .ok_or_else(arithmetic)?;
        }
    }
    drop(frontier);
    drop(stamps);
    drop(ordinals);
    drop(sites);
    drop(current_helpers);
    drop(captures_required);
    weights(
        acquired,
        &mut definitions,
        &mut constructions,
        reverse,
        observer,
    )?;
    let (offsets, arms) = helper_union(acquired, &definitions, &constructions, bounds, observer)?;
    operation(observer, mul(12, uses.len())?)?;
    let mut candidate_edges = 0u64;
    for use_ in &uses {
        let OwnedUse::Potential { owner, .. } = use_ else {
            return Err(Error::ExtentMismatch);
        };
        add_u64(
            &mut candidate_edges,
            offsets[owner.index() + 1] - offsets[owner.index()],
        )?;
    }
    #[cfg(test)]
    observer.operation_boundary("c4 source sort", false);
    operation(
        observer,
        reservation_interval::index_sort_work_bound(constructions.len(), 2)
            .ok_or_else(arithmetic)?,
    )?;
    reservation_interval::sort_index_by_key(&mut constructions, |s| (s.owner, s.node));
    #[cfg(test)]
    observer.operation_boundary("c4 source sort", true);
    #[cfg(test)]
    evidence_tests::parts_returned();
    Ok(Parts {
        definitions,
        recursive,
        constructions,
        direct_keys,
        direct,
        uses,
        offsets,
        arms,
        noncurrent,
        captures,
        weighted_captures,
        candidate_edges,
        iterations: u64_from(scalars[4])?,
    })
}

fn weights(
    acquired: &Acquired<'_>,
    definitions: &mut [DefinitionInput],
    local: &mut [Construction],
    reverse: bool,
    observer: &AuthorityObservationV1,
) -> Result<(), Error> {
    let seeds = &acquired
        .b12
        .as_ref()
        .ok_or(Error::ExtentMismatch)?
        .retained
        .seeds;
    operation(
        observer,
        add_many([
            64,
            mul(64, definitions.len())?,
            mul(128, local.len())?,
            mul(128, seeds.len())?,
            reservation_interval::index_sort_work_bound(local.len(), 3).ok_or_else(arithmetic)?,
        ])?,
    )?;
    observer
        .charge(AuthorityWorkV1::Ordering, local.len())
        .map_err(|e| {
            Error::Observed(super::super::super::observed_i2pa_error(observer, e.into()))
        })?;
    reservation_interval::sort_index_by_key(local, |s| (s.owner, s.helper, s.node));
    if seeds
        .windows(2)
        .any(|s| (seed_group(&s[0]), seed_origin(&s[0])) > (seed_group(&s[1]), seed_origin(&s[1])))
    {
        return Err(Error::ExtentMismatch);
    }
    for row in definitions.iter_mut() {
        row.max_origin_list = if row.current_closures != 0 {
            row.noncurrent_constructions
        } else {
            0
        };
    }
    // Independent scan order, source rows and checked seeds; no forward grouped
    // weights or CSR are input to the reverse construction.
    let (mut l, mut s) = if reverse {
        (local.len(), seeds.len())
    } else {
        (0, 0)
    };
    loop {
        let lp = if reverse {
            l.checked_sub(1)
        } else {
            (l < local.len()).then_some(l)
        };
        let sp = if reverse {
            s.checked_sub(1)
        } else {
            (s < seeds.len()).then_some(s)
        };
        let lg = lp.map(|i| (local[i].owner, local[i].helper));
        let sg = sp.map(|i| seed_group(&seeds[i]));
        let group = match (lg, sg) {
            (None, None) => break,
            (Some(g), None) | (None, Some(g)) => g,
            (Some(a), Some(b)) => {
                if reverse {
                    a.max(b)
                } else {
                    a.min(b)
                }
            }
        };
        let mut local_weight = 0u64;
        loop {
            let i = if reverse {
                l.checked_sub(1)
            } else {
                (l < local.len()).then_some(l)
            };
            let Some(i) = i else {
                break;
            };
            if (local[i].owner, local[i].helper) != group {
                break;
            }
            if local[i].kind != CallableConstructionKind::CurrentClosure {
                add_u64(&mut local_weight, local[i].paths)?;
            }
            if reverse {
                l -= 1;
            } else {
                l += 1;
            }
        }
        let (mut distinct, mut count, mut previous) = (0u64, 0u64, None);
        loop {
            let i = if reverse {
                s.checked_sub(1)
            } else {
                (s < seeds.len()).then_some(s)
            };
            let Some(i) = i else {
                break;
            };
            let seed = &seeds[i];
            if seed_group(seed) != group {
                break;
            }
            if seed.origin_owner == seed.dest_owner {
                return Err(Error::ExtentMismatch);
            }
            let origin = seed_origin(seed);
            if previous != Some(origin) {
                add_u64(&mut distinct, 1)?;
                previous = Some(origin);
            }
            add_u64(&mut count, 1)?;
            if reverse {
                s -= 1;
            } else {
                s += 1;
            }
        }
        finish_weight_cell(definitions, group.0, group.1, local_weight, distinct, count)?;
    }
    if definitions
        .iter()
        .any(|r| r.max_origin_list > r.origin_catalogue)
    {
        return Err(Error::ExtentMismatch);
    }
    Ok(())
}

fn helper_union(
    acquired: &Acquired<'_>,
    definitions: &[DefinitionInput],
    constructions: &[Construction],
    bounds: Bounds,
    observer: &AuthorityObservationV1,
) -> Result<(Vec<usize>, Vec<ProtocolArmInput>), Error> {
    let seeds = &acquired
        .b12
        .as_ref()
        .ok_or(Error::ExtentMismatch)?
        .retained
        .seeds;
    operation(
        observer,
        add_many([
            16,
            mul(32, definitions.len())?,
            mul(32, constructions.len())?,
            mul(48, seeds.len())?,
        ])?,
    )?;
    let mut offsets = reserve(add(definitions.len(), 1)?)?;
    let mut arms = reserve(bounds.arm_capacity()?)?;
    offsets.push(0);
    let (mut left, mut right) = (0usize, 0usize);
    for (owner, definition) in definitions.iter().enumerate() {
        let owner = DefId::new(owner);
        let mut current = (definition.current_closures != 0).then_some(owner);
        let mut previous = None;
        loop {
            let a = constructions
                .get(left)
                .filter(|s| s.owner == owner)
                .map(|s| s.helper);
            let b = seeds
                .get(right)
                .filter(|s| s.dest_owner == owner)
                .map(|s| s.helper);
            let Some(helper) = [a, b, current].into_iter().flatten().min() else {
                break;
            };
            row(definitions, helper)?;
            let protocol = cm::definition_protocol(acquired.module, helper)
                .map_err(|_| Error::ExtentMismatch)?;
            if a == Some(helper) {
                left += 1;
            }
            if b == Some(helper) {
                if seeds[right].protocol != protocol {
                    return Err(Error::ExtentMismatch);
                }
                right += 1;
            }
            if current == Some(helper) {
                current = None;
            }
            if previous != Some(helper) {
                if arms.len() >= bounds.arm_capacity()? {
                    return Err(Error::ExtentMismatch);
                }
                arms.push(ProtocolArmInput {
                    definition_key: u64_from(helper.index())?,
                });
                previous = Some(helper);
            }
        }
        offsets.push(arms.len());
    }
    if left != constructions.len() || right != seeds.len() {
        return Err(Error::ExtentMismatch);
    }
    Ok((offsets, arms))
}

// A borrowed, sorted view prices exact lookup without treating a BTreeMap
// access as one scalar operation. It retains no canonical byte or path copies.
// The marker proves construction/iteration site uniqueness independently of
// V4 row visitation order. Calls consume their own exact Direct/Use indexes.
type PathRow<'a> = ((DefId, MonoCatId), &'a [Box<[u16]>], bool);

fn path_lookup_index<'a>(
    index: &[PathRow<'a>],
    owner: DefId,
    node: MonoCatId,
    observer: &AuthorityObservationV1,
) -> Result<(usize, &'a [Box<[u16]>]), Error> {
    let depth = if index.len() <= 1 {
        1
    } else {
        1 + usize::BITS as usize - (index.len() - 1).leading_zeros() as usize
    };
    operation(observer, add(17, mul(8, depth)?)?)?; // includes returned index
    let found = index
        .binary_search_by_key(&(owner, node), |r| r.0)
        .map_err(|_| Error::ExtentMismatch)?;
    let paths = index[found].1;
    if paths.is_empty() {
        return Err(Error::ExtentMismatch);
    }
    Ok((found, paths))
}

fn path_lookup<'a>(
    index: &[PathRow<'a>],
    owner: DefId,
    node: MonoCatId,
    observer: &AuthorityObservationV1,
) -> Result<&'a [Box<[u16]>], Error> {
    path_lookup_index(index, owner, node, observer).map(|(_, paths)| paths)
}

fn claim_site(
    index: &mut [PathRow<'_>],
    found: usize,
    observer: &AuthorityObservationV1,
) -> Result<(), Error> {
    // Length read, range comparison, checked-result branch, slot selection,
    // marker read, duplicate branch, marker write, return. Charge before access.
    operation(observer, 8)?;
    let row = index.get_mut(found).ok_or(Error::ExtentMismatch)?;
    if row.2 {
        return Err(Error::ExtentMismatch);
    }
    row.2 = true;
    Ok(())
}

/// V4 is a separately charged terminal operand. No field read in this pass
/// supplies native source populations, row capacities or helper universes.
pub(super) fn terminal(
    acquired: &Acquired<'_>,
    parts: &Parts,
    reverse: bool,
    observer: &AuthorityObservationV1,
    allowance: Allowance,
    retained: usize,
) -> Result<TerminalInput, Error> {
    let topology = acquired
        .module
        .callable_topology
        .as_ref()
        .ok_or(Error::ExtentMismatch)?;
    operation(observer, 64)?; // terminal headers, checked size queries and cleanup
    let path_rows = acquired.extents.fresh[15];
    let index_bytes = add_many([
        mul(parts.direct.len(), size_of::<KeyedIndex<DirectKey>>())?,
        mul(parts.uses.len(), size_of::<KeyedIndex<UseKey>>())?,
        mul(path_rows, size_of::<PathRow<'_>>())?,
    ])?;
    scratch(add(retained, index_bytes)?, allowance)?;
    operation(
        observer,
        add_many([
            reservation_interval::index_sort_work_bound(parts.direct.len(), 4)
                .ok_or_else(arithmetic)?,
            reservation_interval::index_sort_work_bound(parts.uses.len(), 4)
                .ok_or_else(arithmetic)?,
            mul(8, add(parts.direct.len(), parts.uses.len())?)?,
            mul(32, topology.constructions().len())?,
        ])?,
    )?;
    operation(observer, add(8, mul(9, path_rows)?)?)?; // includes each false marker write
    let mut path_index = reserve(path_rows)?;
    for (key, paths) in topology.structural_occurrences().acquisition_rows() {
        operation(observer, 16)?;
        if path_index.len() >= path_rows || paths.is_empty() {
            return Err(Error::ExtentMismatch);
        }
        let mut previous: Option<&[u16]> = None;
        for path in paths.iter() {
            // Each component may be read in this and the following comparison.
            operation(observer, add(8, mul(2, path.len())?)?)?;
            if previous.is_some_and(|p| p >= path.as_ref()) {
                return Err(Error::ExtentMismatch);
            }
            previous = Some(path);
        }
        path_index.push((*key, paths.as_ref(), false));
    }
    if path_index.len() != path_rows {
        return Err(Error::ExtentMismatch);
    }
    let mut direct_index = checked_key_index(parts.direct_keys.iter().copied())?;
    let mut use_index = checked_key_index(parts.uses.iter().map(OwnedUse::key))?;
    let lookup = |len: usize| -> Result<usize, Error> {
        add(
            1,
            if len <= 1 {
                0
            } else {
                usize::BITS as usize - (len - 1).leading_zeros() as usize
            },
        )
    };
    let mut actual_direct = 0u64;
    let mut candidates = 0u64;
    let mut call_paths = 0u64;
    let mut ordinary_max = 0u64;
    let mut actual_uses = 0usize;
    let mut calls = topology.call_sites().values();
    while let Some(call) = if reverse {
        calls.next_back()
    } else {
        calls.next()
    } {
        operation(observer, 32)?;
        let paths = path_lookup(&path_index, call.owner_definition, call.node, observer)?;
        add_u64(&mut call_paths, paths.len())?;
        for path_ordinal in 0..paths.len() {
            operation(
                observer,
                add(
                    48,
                    mul(8, lookup(direct_index.len().max(use_index.len()))?)?,
                )?,
            )?;
            if let Some((kind, target, arguments)) = classify_direct(
                acquired.module,
                call.owner_definition,
                call.node,
                &call.edge,
            )? {
                let key = DirectKey {
                    owner: call.owner_definition,
                    node: call.node,
                    path_ordinal,
                    kind,
                };
                let found = direct_index
                    .binary_search_by_key(&key, |r| r.key)
                    .map_err(|_| Error::ExtentMismatch)?;
                let row_index = direct_index[found].row;
                if row_index == usize::MAX {
                    return Err(Error::ExtentMismatch);
                }
                let got = parts.direct[row_index];
                direct_index[found].row = usize::MAX;
                let expected = DirectInput {
                    profile_arity: row(&parts.definitions, target)?.profile_arity,
                    arguments,
                    inherited_current: if kind == DirectKind::CurrentClosure {
                        parts.recursive[target.index()]
                    } else {
                        0
                    },
                    max_product_width: got.max_product_width,
                };
                if got != expected {
                    return Err(Error::ExtentMismatch);
                }
                add_u64(&mut actual_direct, 1)?;
            } else {
                let key = UseKey::Ordinary {
                    owner: call.owner_definition,
                    node: call.node,
                    path_ordinal,
                };
                let found = use_index
                    .binary_search_by_key(&key, |r| r.key)
                    .map_err(|_| Error::ExtentMismatch)?;
                let row_index = use_index[found].row;
                if row_index == usize::MAX {
                    return Err(Error::ExtentMismatch);
                }
                use_index[found].row = usize::MAX;
                let OwnedUse::Potential {
                    owner,
                    node,
                    path_ordinal: native_path,
                    ..
                } = parts.uses[row_index]
                else {
                    return Err(Error::ExtentMismatch);
                };
                if (owner, node, native_path) != (call.owner_definition, call.node, path_ordinal) {
                    return Err(Error::ExtentMismatch);
                }
                actual_uses = add(actual_uses, 1)?;
                let CallableEdge::Indirect {
                    closed_candidates, ..
                } = &call.edge
                else {
                    return Err(Error::ExtentMismatch);
                };
                if let Some(arms) = closed_candidates {
                    operation(observer, add(8, mul(arms.len(), add(4, arms.len())?)?)?)?;
                    for (i, arm) in arms.iter().enumerate() {
                        if arms[..i].contains(arm) {
                            return Err(Error::ExtentMismatch);
                        }
                    }
                    ordinary_max = ordinary_max.max(u64_from(arms.len())?);
                    add_u64(&mut candidates, arms.len())?;
                    check_containment(parts, owner, arms.iter().copied(), observer)?;
                }
            }
        }
    }
    for (ordinal, invocation) in topology.traversal_invocations().iter().enumerate() {
        operation(observer, add(48, mul(8, lookup(use_index.len())?)?)?)?;
        let key = UseKey::Traversal {
            invocation_ordinal: ordinal,
        };
        let found = use_index
            .binary_search_by_key(&key, |r| r.key)
            .map_err(|_| Error::ExtentMismatch)?;
        let row_index = use_index[found].row;
        if row_index == usize::MAX {
            return Err(Error::ExtentMismatch);
        }
        use_index[found].row = usize::MAX;
        let OwnedUse::Potential {
            owner,
            node,
            path_ordinal,
            ..
        } = parts.uses[row_index]
        else {
            return Err(Error::ExtentMismatch);
        };
        let paths = path_lookup(&path_index, owner, node, observer)?;
        operation(
            observer,
            add(8, mul(2, invocation.structural_occurrence.len())?)?,
        )?;
        if invocation.callback_component_path.as_ref() != [0]
            || owner != invocation.owner_definition
            || node != invocation.primitive_node
            || paths.get(path_ordinal).map(|p| p.as_ref())
                != Some(invocation.structural_occurrence.as_ref())
        {
            return Err(Error::ExtentMismatch);
        }
        actual_uses = add(actual_uses, 1)?;
        if let CallableCandidateKnowledge::Closed { candidates: arms } = &invocation.candidates {
            operation(observer, add(8, mul(arms.len(), add(8, arms.len())?)?)?)?;
            for (i, arm) in arms.iter().enumerate() {
                if arms[..i].iter().any(|old| old.definition == arm.definition) {
                    return Err(Error::ExtentMismatch);
                }
            }
            if arms
                .iter()
                .enumerate()
                .any(|(i, arm)| usize::try_from(arm.ordinal).ok() != Some(i))
            {
                return Err(Error::ExtentMismatch);
            }
            add_u64(&mut candidates, arms.len())?;
            check_containment(parts, owner, arms.iter().map(|a| a.definition), observer)?;
        }
    }
    let (mut noncurrent, mut captures) = (0u64, 0u64);
    let mut sites = topology.constructions().values();
    while let Some(site) = if reverse {
        sites.next_back()
    } else {
        sites.next()
    } {
        operation(
            observer,
            add(32, mul(8, lookup(parts.constructions.len())?)?)?,
        )?;
        let index = parts
            .constructions
            .binary_search_by_key(&(site.owner_definition, site.value_node), |s| {
                (s.owner, s.node)
            })
            .map_err(|_| Error::ExtentMismatch)?;
        let native = parts.constructions[index];
        let (found, paths) = path_lookup_index(
            &path_index,
            site.owner_definition,
            site.value_node,
            observer,
        )?;
        claim_site(&mut path_index, found, observer)?;
        if native.helper != site.helper_definition
            || native.kind != site.kind
            || native.protocol != Some(site.protocol)
            || native.captures != site.ordered_logical_captures.len()
            || native.paths != paths.len()
        {
            return Err(Error::ExtentMismatch);
        }
        let source_captures = match &acquired.module.graph.nodes[site.value_node] {
            MonoCatNode::CatCurry { captures, .. } => captures.as_slice(),
            _ => &[],
        };
        if source_captures.len() != site.ordered_logical_captures.len() {
            return Err(Error::ExtentMismatch);
        }
        for (binder, capture) in source_captures
            .iter()
            .zip(site.ordered_logical_captures.iter())
        {
            operation(
                observer,
                add(32, acquired.module.capture_source_authorities.len())?,
            )?;
            let expected = match acquired
                .module
                .capture_source_authorities
                .get(&(site.value_node, *binder))
                .ok_or(Error::ExtentMismatch)?
            {
                CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal } => {
                    CaptureSource::LocalLexicalBinder {
                        lexical_ordinal: *lexical_ordinal,
                    }
                }
                CaptureSourceAuthority::CurrentEnvironmentSlot { capture_ordinal } => {
                    CaptureSource::CurrentEnvironmentSlot {
                        capture_ordinal: *capture_ordinal,
                    }
                }
            };
            if capture.owner_definition != site.owner_definition
                || capture.source_binder != *binder
                || capture.source != expected
                || !capture.projections.is_empty()
                || capture.mode != CaptureModeRequirement::ByValue
            {
                return Err(Error::ExtentMismatch);
            }
        }
        add_u64(&mut captures, site.ordered_logical_captures.len())?;
        if site.kind != CallableConstructionKind::CurrentClosure {
            add_u64(&mut noncurrent, paths.len())?;
        }
    }
    let mut iterations = 0u64;
    let mut values = topology.iterations().values();
    while let Some(value) = if reverse {
        values.next_back()
    } else {
        values.next()
    } {
        operation(observer, 32)?;
        if !matches!(acquired.module.graph.nodes.get(value.node), Some(MonoCatNode::CatIterate { step, capture_components }) if *step == value.step && *capture_components == value.capture_components)
        {
            return Err(Error::ExtentMismatch);
        }
        let (found, paths) =
            path_lookup_index(&path_index, value.owner_definition, value.node, observer)?;
        claim_site(&mut path_index, found, observer)?;
        add_u64(&mut iterations, paths.len())?;
    }
    operation(observer, 24)?;
    if actual_direct != u64_from(parts.direct.len())?
        || actual_uses != parts.uses.len()
        || candidates > parts.candidate_edges
        || noncurrent != parts.noncurrent
        || iterations != parts.iterations
        || captures != parts.captures
        || parts.constructions.len() != topology.constructions().len()
        || parts.constructions.len() != acquired.extents.fresh[3]
        || captures != u64_from(acquired.extents.fresh[9])?
    {
        return Err(Error::ExtentMismatch);
    }
    Ok(TerminalInput {
        native_direct_edges: u64_from(parts.direct.len())?,
        native_candidate_edges: parts.candidate_edges,
        v4_call_paths_and_traversals: call_paths
            .checked_add(u64_from(topology.traversal_invocations().len())?)
            .ok_or_else(arithmetic)?,
        v4_candidate_slots: candidates,
        v4_iteration_paths: iterations,
        v4_construction_paths: noncurrent,
        v4_sccs: u64_from(acquired.extents.fresh[8])?,
        v4_scc_members: u64_from(acquired.extents.fresh[11])?,
        v4_max_ordinary_candidates: ordinary_max,
    })
}

fn check_containment(
    parts: &Parts,
    owner: DefId,
    helpers: impl ExactSizeIterator<Item = DefId>,
    observer: &AuthorityObservationV1,
) -> Result<(), Error> {
    operation(observer, 24)?; // both offsets and range/depth/error checks, before access
    let start = *parts
        .offsets
        .get(owner.index())
        .ok_or(Error::ExtentMismatch)?;
    let end = *parts
        .offsets
        .get(add(owner.index(), 1)?)
        .ok_or(Error::ExtentMismatch)?;
    let arms = parts.arms.get(start..end).ok_or(Error::ExtentMismatch)?;
    let depth = if arms.len() <= 1 {
        1
    } else {
        1 + usize::BITS as usize - (arms.len() - 1).leading_zeros() as usize
    };
    operation(
        observer,
        add(8, mul(helpers.len(), add(8, mul(4, depth)?)?)?)?,
    )?;
    if helpers.len() == 0 {
        return Err(Error::ExtentMismatch);
    }
    for helper in helpers {
        let key = u64_from(helper.index())?;
        if arms
            .binary_search_by_key(&key, |a| a.definition_key)
            .is_err()
        {
            return Err(Error::ExtentMismatch);
        }
    }
    Ok(())
}

#[cfg(test)]
mod c4_m2_binding_layout_tests {
    use super::*;

    fn row<T>(id: &str) {
        let size = std::mem::size_of::<T>();
        let align = std::mem::align_of::<T>();
        assert!(align.is_power_of_two());
        assert_eq!(size % align, 0);
        println!(
            "C4S4_M2_LAYOUT id={id} rust_type={} size={size} align={align} vec_header={} box_slice_header={} cfg=test",
            std::any::type_name::<T>(),
            std::mem::size_of::<Vec<T>>(),
            std::mem::size_of::<Box<[T]>>(),
        );
    }

    #[test]
    fn c4s4_m2_scan_missing_actual_layouts() {
        row::<DefinitionInput>("SCAN::DefinitionInput");
        row::<u64>("SCAN::u64");
        row::<usize>("SCAN::usize");
        row::<Construction>("SCAN::Construction");
        row::<DirectKey>("SCAN::DirectKey");
        row::<DirectInput>("SCAN::DirectInput");
        row::<OwnedUse>("SCAN::OwnedUse");
        row::<transport::PendingFrame>("SCAN::PendingFrame");
        row::<Parts>("SCAN::Parts");
        row::<Bounds>("SCAN::Bounds");
        row::<Result<Parts, Error>>("SCAN::scan_result");
        row::<Result<Option<Construction>, Error>>("SCAN::construction_result");
        println!(
            "C4S4_M2_LAYOUT_SCOPE cfg=test; backing/capacity/allocator and cfg-not-test layout UNKNOWN; allocation probes HELD GAP-LINK"
        );
    }
}
