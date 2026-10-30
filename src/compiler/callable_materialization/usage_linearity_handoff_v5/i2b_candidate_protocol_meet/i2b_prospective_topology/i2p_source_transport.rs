//! Source-entry association projection for the private P exact-source witness.
//! This binds a checked projection; it grants no callable origins. The added
//! transport account remains separate from the independently closed root costs.
//! Raw BoundId/DefId/MonoCatId values are NEVER serialized.

use super::{ConstructionRelationV1, StableCallableOwnerDefinitionIdentityV5};
use crate::compiler::callable_materialization::TopologyLimits;
#[cfg(test)]
use crate::compiler::callable_materialization::neutral_front_window;
use crate::compiler::source_entry_transport::{self, TransportWork};
use crate::pcg::ids::{BoundId, DefId, MonoCatId};
use crate::pcg::module::{DefinitionKind, MonoCatModule};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::source_entry::SourceEntryRealizationV1;
use std::collections::{BTreeMap, BTreeSet};

const HEADER: &[u8] = b"LOOM\0SOURCE_ENTRY_TRANSPORT_PROJECTION\0V1";
const C2_HEADER: &[u8] = b"LOOM\0SOURCE_ENTRY_TRANSPORT_PROJECTION\0V2";

#[derive(Clone, Copy, Debug)]
pub(super) enum BindingWork {
    RecordVisit,
    Operation,
    RecordReservation,
    PathMember,
    CanonicalByteRead,
    CanonicalByteWrite,
    Ordering,
}

#[derive(Debug)]
pub(super) enum BindingError {
    Invalid(&'static str),
    Overflow,
    LocalLimit(&'static str),
    ObservationInterrupted,
    Transport(source_entry_transport::TransportError),
}
type Result<T> = std::result::Result<T, BindingError>;
type Observe<'a> = dyn FnMut(BindingWork, usize) -> std::result::Result<(), ()> + 'a;

fn add(a: usize, b: usize) -> Result<usize> {
    a.checked_add(b).ok_or(BindingError::Overflow)
}
fn mul(a: usize, b: usize) -> Result<usize> {
    a.checked_mul(b).ok_or(BindingError::Overflow)
}
fn require(ok: bool, why: &'static str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(BindingError::Invalid(why))
    }
}

struct Meter<'a> {
    observe: &'a mut Observe<'a>,
    limits: TopologyLimits,
    occurrences: usize,
    traversal_steps: usize,
    owned_path_ordinals: usize,
}
impl Meter<'_> {
    fn event(&mut self, w: BindingWork, n: usize) -> Result<()> {
        (self.observe)(w, n).map_err(|_| BindingError::ObservationInterrupted)
    }
    fn visit(&mut self) -> Result<()> {
        self.event(BindingWork::RecordVisit, 1)
    }
    fn lookup(&mut self, n: usize) -> Result<()> {
        self.event(BindingWork::Operation, add(n, 1)?)
    }
    fn reserve(&mut self, n: usize) -> Result<()> {
        self.event(BindingWork::RecordReservation, n)
    }
    fn step(&mut self, n: usize) -> Result<()> {
        let next = add(self.traversal_steps, n)?;
        if next > self.limits.traversal_work_steps {
            return Err(BindingError::LocalLimit("occurrence work"));
        }
        self.event(BindingWork::Operation, n)?;
        self.traversal_steps = next;
        Ok(())
    }
    fn path_copy(&mut self, path: &[u16], child: Option<usize>) -> Result<Vec<u16>> {
        let len = add(path.len(), usize::from(child.is_some()))?;
        let next = add(self.owned_path_ordinals, len)?;
        if next > self.limits.structural_path_ordinals {
            return Err(BindingError::LocalLimit("owned path ordinals"));
        }
        let edge = child
            .map(u16::try_from)
            .transpose()
            .map_err(|_| BindingError::Invalid("child ordinal"))?;
        self.event(BindingWork::PathMember, len)?;
        self.reserve(add(1, len)?)?;
        self.owned_path_ordinals = next;
        let mut out = Vec::with_capacity(len);
        out.extend_from_slice(path);
        if let Some(edge) = edge {
            out.push(edge);
        }
        Ok(out)
    }
    fn fresh(&mut self, out: &mut Vec<u8>, bytes: &[u8]) -> Result<()> {
        if add(out.len(), bytes.len())? > self.limits.canonical_bytes {
            return Err(BindingError::LocalLimit("canonical buffer"));
        }
        self.event(BindingWork::CanonicalByteWrite, bytes.len())?;
        out.extend_from_slice(bytes);
        Ok(())
    }
    fn tag(&mut self, out: &mut Vec<u8>, tag: u8) -> Result<()> {
        self.fresh(out, &[tag])
    }
    fn len(&mut self, out: &mut Vec<u8>, n: usize) -> Result<()> {
        self.fresh(
            out,
            &u64::try_from(n)
                .map_err(|_| BindingError::Overflow)?
                .to_le_bytes(),
        )
    }
    fn predecessor_bytes(&mut self, out: &mut Vec<u8>, bytes: &[u8]) -> Result<()> {
        // Authorization before framing or copying existing authenticated bytes.
        self.event(BindingWork::CanonicalByteRead, bytes.len())?;
        self.retained_bytes(out, bytes)
    }
    fn retained_bytes(&mut self, out: &mut Vec<u8>, bytes: &[u8]) -> Result<()> {
        self.len(out, bytes.len())?;
        self.fresh(out, bytes)
    }
    fn sort_unique(&mut self, rows: &mut Vec<Vec<u8>>) -> Result<()> {
        let mut width = 0;
        for row in rows.iter() {
            self.visit()?;
            width = add(width, row.len())?;
        }
        self.event(BindingWork::Ordering, rows.len())?;
        // Conservative complete comparator allowance, independent of std sort.
        self.event(BindingWork::CanonicalByteRead, mul(width, rows.len())?)?;
        self.reserve(rows.len())?; // Upper bound for the sort's scratch slots.
        rows.sort();
        for pair in rows.windows(2) {
            self.event(
                BindingWork::CanonicalByteRead,
                pair[0].len().max(pair[1].len()),
            )?;
            require(pair[0] != pair[1], "duplicate canonical association")?;
        }
        Ok(())
    }
}

struct Coordinate {
    owner: DefId,
    path: Vec<u16>,
}
type Occurrences = BTreeMap<MonoCatId, Vec<Coordinate>>;
struct Frame {
    node: MonoCatId,
    path: Vec<u16>,
    children: Vec<MonoCatId>,
    next: usize,
    entered: bool,
}

// Exhaustive, constant-time arity inspection. This makes visit_children safe to
// call only AFTER authorizing its whole callback traversal and scratch storage.
fn child_count(node: &MonoCatNode) -> Result<usize> {
    use MonoCatNode::*;
    Ok(match node {
        CatCompose { .. } | CatFanout { .. } | CatCase { .. } => 2,
        CatSelect { .. } | CatIf { .. } => 3,
        CatEval { arguments, .. } => add(1, arguments.len())?,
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

fn collect_observed(module: &MonoCatModule, m: &mut Meter<'_>) -> Result<Occurrences> {
    let mut result = Occurrences::new();
    for (owner, data) in module.definitions.iter() {
        m.visit()?;
        m.reserve(1)?;
        let mut stack = vec![Frame {
            node: data.root,
            path: Vec::new(),
            children: Vec::new(),
            next: 0,
            entered: false,
        }];
        let mut active = BTreeSet::new();
        while !stack.is_empty() {
            m.step(1)?;
            let frame = stack.last_mut().expect("checked nonempty");
            if !frame.entered {
                m.lookup(active.len())?;
                m.reserve(1)?;
                require(active.insert(frame.node), "structural graph cycle")?;
                m.visit()?;
                let node = module
                    .graph
                    .nodes
                    .get(frame.node)
                    .ok_or(BindingError::Invalid("missing node"))?;
                let count = add(m.occurrences, 1)?;
                if count > m.limits.structural_occurrences {
                    return Err(BindingError::LocalLimit("structural occurrences"));
                }
                m.occurrences = count;
                let path = m.path_copy(&frame.path, None)?;
                m.lookup(result.len())?;
                m.reserve(3)?;
                result
                    .entry(frame.node)
                    .or_default()
                    .push(Coordinate { owner, path });
                let children = child_count(node)?;
                require(
                    children <= usize::from(u16::MAX) + 1,
                    "child ordinal extent",
                )?;
                m.step(children)?;
                m.event(BindingWork::RecordVisit, children)?;
                m.reserve(children)?;
                frame.children = Vec::with_capacity(children);
                node.visit_children(|id| frame.children.push(id));
                require(frame.children.len() == children, "child arity mirror")?;
                frame.entered = true;
            } else if frame.next < frame.children.len() {
                let ordinal = frame.next;
                let child = frame.children[ordinal];
                frame.next += 1;
                let path = m.path_copy(&frame.path, Some(ordinal))?;
                m.reserve(1)?;
                stack.push(Frame {
                    node: child,
                    path,
                    children: Vec::new(),
                    next: 0,
                    entered: false,
                });
            } else {
                let node = frame.node;
                m.lookup(active.len())?;
                require(active.remove(&node), "active walk accounting")?;
                stack.pop();
            }
        }
    }
    Ok(result)
}

fn unique<'a>(all: &'a Occurrences, node: MonoCatId, m: &mut Meter<'_>) -> Result<&'a Coordinate> {
    m.lookup(all.len())?;
    let rows = all
        .get(&node)
        .ok_or(BindingError::Invalid("unreachable association coordinate"))?;
    require(rows.len() == 1, "ambiguous association occurrence")?;
    Ok(&rows[0])
}

fn owner_bytes<'a>(
    owners: &'a BTreeMap<DefId, StableCallableOwnerDefinitionIdentityV5>,
    owner: DefId,
    m: &mut Meter<'_>,
) -> Result<&'a [u8]> {
    m.lookup(owners.len())?;
    Ok(owners
        .get(&owner)
        .ok_or(BindingError::Invalid("missing stable owner"))?
        .canonical_bytes())
}
fn owner(
    out: &mut Vec<u8>,
    id: DefId,
    owners: &BTreeMap<DefId, StableCallableOwnerDefinitionIdentityV5>,
    m: &mut Meter<'_>,
) -> Result<()> {
    let bytes = owner_bytes(owners, id, m)?;
    m.predecessor_bytes(out, bytes)
}
fn coordinate(
    out: &mut Vec<u8>,
    c: &Coordinate,
    owners: &BTreeMap<DefId, StableCallableOwnerDefinitionIdentityV5>,
    m: &mut Meter<'_>,
) -> Result<()> {
    owner(out, c.owner, owners, m)?;
    m.event(BindingWork::PathMember, c.path.len())?;
    m.len(out, c.path.len())?;
    for ordinal in &c.path {
        m.fresh(out, &ordinal.to_le_bytes())?;
    }
    Ok(())
}

struct Index<'a> {
    occurrences: Occurrences,
    root_by_binder: BTreeMap<BoundId, DefId>,
    // Missing means unknown; None means multiple possible source ancestors.
    // Ambiguity is rejected only when a selected association consumes the owner.
    source_root_by_owner: BTreeMap<DefId, Option<DefId>>,
    constructions: BTreeMap<(DefId, MonoCatId), Vec<&'a ConstructionRelationV1>>,
}

// Called only after reconstruct() has checked every source association on the
// same immutable module. Re-read its exact declared-reference operand instead
// of retaining the checked output across the projector's scratch interval.
// A declared reference reuses stage zero; its real Curry owns that helper.
// The reference remains in the construction index and the canonical projection.
fn checked_declared_reference_reuses_helper(
    module: &MonoCatModule,
    relation: &ConstructionRelationV1,
    m: &mut Meter<'_>,
) -> Result<bool> {
    if relation.kind
        != crate::pcg::callable_topology::CallableConstructionKind::StaticDefinitionReference
    {
        return Ok(false);
    }
    m.lookup(module.source_entry_references.len())?;
    let Some(target) = module.source_entry_references.get(&relation.node) else {
        return Ok(false);
    };
    m.lookup(module.source_entries.len())?;
    let first = module
        .source_entries
        .get(target)
        .and_then(|entry| entry.stages.first())
        .ok_or(BindingError::Invalid(
            "declared reference has no checked first stage",
        ))?;
    require(
        first.helper == relation.helper,
        "declared reference construction helper mismatch",
    )?;
    Ok(true)
}

fn indexes<'a>(
    module: &MonoCatModule,
    relations: &'a [ConstructionRelationV1],
    m: &mut Meter<'_>,
) -> Result<Index<'a>> {
    let occurrences = collect_observed(module, m)?;
    let mut root_by_binder = BTreeMap::new();
    let mut source_root_by_owner = BTreeMap::new();
    // Complete source-authorized root mapping, including nonselected callers.
    for (id, binder) in &module.source_root_binders {
        m.visit()?;
        require(
            module
                .definitions
                .get(*id)
                .is_some_and(|d| d.kind != DefinitionKind::Closure),
            "root binder definition",
        )?;
        require(
            module
                .source_definition_origins
                .get(*id)
                .and_then(Option::as_ref)
                .is_some(),
            "root binder source authority",
        )?;
        m.lookup(module.source_definition_authority_required.len())?;
        require(
            module.source_definition_authority_required.contains(id),
            "surplus root binder",
        )?;
        m.lookup(root_by_binder.len())?;
        m.reserve(2)?;
        require(
            root_by_binder.insert(*binder, *id).is_none(),
            "duplicate root binder",
        )?;
        m.lookup(source_root_by_owner.len())?;
        m.reserve(2)?;
        source_root_by_owner.insert(*id, Some(*id));
    }
    for id in &module.source_definition_authority_required {
        m.visit()?;
        m.lookup(module.source_root_binders.len())?;
        require(
            module.source_root_binders.contains_key(id),
            "missing source root binder",
        )?;
    }
    let mut constructions: BTreeMap<(DefId, MonoCatId), Vec<&ConstructionRelationV1>> =
        BTreeMap::new();
    for relation in relations {
        m.visit()?;
        if relation.kind == crate::pcg::callable_topology::CallableConstructionKind::CurrentClosure
        {
            continue;
        }
        m.lookup(constructions.len())?;
        m.reserve(3)?;
        constructions
            .entry((relation.owner, relation.node))
            .or_default()
            .push(relation);
    }
    // Propagate lexical source ownership through ACTUAL owning constructions.
    // Checked declared references reuse a helper whose Curry already owns it;
    // they are not a second lexical parent of the referenced declaration body.
    // Multiple ancestors propagate ambiguity; no first-origin selection. Do not
    // reject unrelated, unselected helpers merely because they are shared.
    loop {
        let mut changed = false;
        for relation in relations {
            m.visit()?;
            if relation.kind
                == crate::pcg::callable_topology::CallableConstructionKind::CurrentClosure
            {
                continue;
            }
            if checked_declared_reference_reuses_helper(module, relation, m)? {
                continue;
            }
            require(
                module.definitions.get(relation.helper).is_some(),
                "missing relation helper",
            )?;
            if module.definitions[relation.helper].kind != DefinitionKind::Closure {
                continue;
            }
            m.lookup(source_root_by_owner.len())?;
            let Some(root) = source_root_by_owner.get(&relation.owner).copied() else {
                continue;
            };
            m.lookup(source_root_by_owner.len())?;
            if let Some(old) = source_root_by_owner.get(&relation.helper).copied() {
                if old.is_some() && old != root {
                    m.lookup(source_root_by_owner.len())?;
                    source_root_by_owner.insert(relation.helper, None);
                    changed = true;
                }
            } else {
                m.lookup(source_root_by_owner.len())?;
                m.reserve(2)?;
                source_root_by_owner.insert(relation.helper, root);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    Ok(Index {
        occurrences,
        root_by_binder,
        source_root_by_owner,
        constructions,
    })
}
impl Index<'_> {
    fn source_root(&self, binder: BoundId, m: &mut Meter<'_>) -> Result<DefId> {
        m.lookup(self.root_by_binder.len())?;
        self.root_by_binder
            .get(&binder)
            .copied()
            .ok_or(BindingError::Invalid("unknown source owner binder"))
    }
    fn site<'a>(
        &'a self,
        node: MonoCatId,
        source_root: DefId,
        m: &mut Meter<'_>,
    ) -> Result<&'a Coordinate> {
        let c = unique(&self.occurrences, node, m)?;
        m.lookup(self.source_root_by_owner.len())?;
        let actual = self.source_root_by_owner.get(&c.owner);
        #[cfg(test)]
        if actual != Some(&Some(source_root)) {
            eprintln!(
                "EI80_P_TRANSPORT_SITE node={node:?} owner={:?} expected_source={source_root:?} actual_source={actual:?}",
                c.owner,
            );
        }
        require(
            actual == Some(&Some(source_root)),
            "foreign or ambiguous source-owner coordinate",
        )?;
        Ok(c)
    }
    fn construction<'a>(
        &'a self,
        c: &Coordinate,
        node: MonoCatId,
        helper: Option<DefId>,
        m: &mut Meter<'_>,
    ) -> Result<&'a ConstructionRelationV1> {
        m.lookup(self.constructions.len())?;
        let records = self
            .constructions
            .get(&(c.owner, node))
            .ok_or(BindingError::Invalid("missing exact construction relation"))?;
        require(
            records.len() == 1,
            "ambiguous selected construction relation",
        )?;
        let r = records[0];
        m.event(BindingWork::PathMember, add(c.path.len(), r.path.len())?)?;
        require(
            c.path.as_slice() == r.path.as_ref(),
            "selected construction path mismatch",
        )?;
        require(
            helper.is_none_or(|expected| expected == r.helper),
            "construction helper mismatch",
        )?;
        Ok(r)
    }
}

fn store_row(rows: &mut Vec<Vec<u8>>, row: Vec<u8>, m: &mut Meter<'_>) -> Result<()> {
    m.reserve(1)?;
    rows.push(row);
    Ok(())
}
fn append_section(
    out: &mut Vec<u8>,
    tag: u8,
    rows: &mut Vec<Vec<u8>>,
    m: &mut Meter<'_>,
) -> Result<()> {
    m.sort_unique(rows)?;
    m.tag(out, tag)?;
    m.len(out, rows.len())?;
    for row in rows.iter() {
        m.visit()?;
        m.retained_bytes(out, row)?;
    }
    Ok(())
}

/// ALL raw records, including nested operands. Root binders count as rows, not
/// serialized arena IDs. This is a pure operand census; not a semantic proof.
pub(super) fn source_transport_record_census(module: &MonoCatModule) -> Result<usize> {
    source_transport_record_census_observed(module, &mut |_, _| Ok(()))
}
pub(super) fn source_transport_record_census_observed(
    module: &MonoCatModule,
    observe: &mut Observe<'_>,
) -> Result<usize> {
    let mut total = 0;
    macro_rules! visit {
        () => {
            observe(BindingWork::RecordVisit, 1)
                .map_err(|_| BindingError::ObservationInterrupted)?;
        };
    }
    for _ in &module.source_root_binders {
        visit!();
        total = add(total, 1)?;
    }
    for (_, e) in &module.source_entries {
        visit!();
        total = add(total, add(1, e.parameter_binders.len())?)?;
        for s in &e.stages {
            visit!();
            total = add(total, add(1, s.applied_parameters.len())?)?;
        }
    }
    for _ in &module.source_entry_references {
        visit!();
        total = add(total, 1)?;
    }
    for a in &module.source_applications {
        visit!();
        total = add(total, add(1, add(a.actuals.len(), a.stage_calls.len())?)?)?;
    }
    for b in &module.generated_let_bindings {
        visit!();
        total = add(total, add(1, b.uses.len())?)?;
    }
    for t in &module.source_tail_transfers {
        visit!();
        total = add(total, add(1, t.actuals.len())?)?;
    }
    for _ in &module.nested_closure_layers {
        visit!();
        total = add(total, 1)?;
    }
    for _ in &module.nested_capture_bindings {
        visit!();
        total = add(total, 1)?;
    }
    for (_, origin) in module.source_definition_origins.iter() {
        visit!();
        if let Some(origin) = origin {
            total = add(
                total,
                add(
                    1,
                    origin
                        .bound()
                        .generated_form_census()
                        .lambda_parameters()
                        .len(),
                )?,
            )?;
        }
    }
    Ok(total)
}

/// The observer is live before semantic checking, census, walking, allocation,
/// lookup, sorting, or encoding. No unmetered prederive-and-charge wrapper.
pub(super) fn source_transport_projection_observed<'a>(
    module: &MonoCatModule,
    owners: &BTreeMap<DefId, StableCallableOwnerDefinitionIdentityV5>,
    relations: &[ConstructionRelationV1],
    observe: &'a mut Observe<'a>,
) -> Result<Option<Box<[u8]>>> {
    let mut m = Meter {
        observe,
        limits: TopologyLimits::default(),
        occurrences: 0,
        traversal_steps: 0,
        owned_path_ordinals: 0,
    };
    // REQUIRED: strengthened checker must detect omitted selected semantics,
    // including missing complete entry/ingress rows before its empty fast path.
    {
        #[allow(unused_mut)]
        let mut native = || {
            #[allow(unused_mut)]
            let mut native_transport = || {
                source_entry_transport::reconstruct(module, &mut |event, amount| {
                    let event = match event {
                        TransportWork::Visit => BindingWork::RecordVisit,
                        TransportWork::Operation => BindingWork::Operation,
                        TransportWork::Reserve => BindingWork::RecordReservation,
                    };
                    m.event(event, amount).map_err(|_| ())
                })
            };
            #[cfg(test)]
            let result = neutral_front_window::transport_child(
                neutral_front_window::Site::TransportCaller,
                native_transport,
            );
            #[cfg(not(test))]
            let result = native_transport();
            result.map_err(BindingError::Transport)
        };
        #[cfg(test)]
        let _checked = neutral_front_window::mapped_error(
            neutral_front_window::Site::ProjectionTransportCall,
            neutral_front_window::Site::ProjectionTransportReturn,
            native,
        )?;
        #[cfg(not(test))]
        let _checked = native()?;
    }
    // Root binder metadata alone is not selection. Keep historical X bytes for
    // sources without any selected entry, after independently checking ingress.
    let present = !module.source_entries.is_empty()
        || !module.source_entry_references.is_empty()
        || !module.source_applications.is_empty()
        || !module.generated_let_bindings.is_empty()
        || !module.source_tail_transfers.is_empty()
        || !module.nested_closure_layers.is_empty();
    if !present {
        return Ok(None);
    }
    m.event(BindingWork::Operation, 7)?;
    let c2 = module.has_source_declaration_authority() || !module.nested_closure_layers.is_empty();
    let ix = indexes(module, relations, &mut m)?;
    let mut out = Vec::new();
    m.fresh(&mut out, if c2 { C2_HEADER } else { HEADER })?;
    m.len(&mut out, if c2 { 7 } else { 6 })?;
    let mut rows = Vec::new();
    for (id, _) in &module.source_root_binders {
        m.visit()?;
        let mut row = Vec::new();
        owner(&mut row, *id, owners, &mut m)?;
        store_row(&mut rows, row, &mut m)?;
    }
    append_section(&mut out, 0, &mut rows, &mut m)?;
    rows.clear();
    for (id, entry) in &module.source_entries {
        m.visit()?;
        require(
            ix.source_root(entry.source_binder, &mut m)? == *id,
            "entry source binder mismatch",
        )?;
        let mut row = Vec::new();
        owner(&mut row, *id, owners, &mut m)?;
        coordinate(&mut row, ix.site(entry.root, *id, &mut m)?, owners, &mut m)?;
        m.tag(
            &mut row,
            match entry.realization {
                SourceEntryRealizationV1::CurriedStages => 1,
                SourceEntryRealizationV1::SaturatedUnaryIterate => 2,
            },
        )?;
        m.len(&mut row, entry.parameter_binders.len())?;
        let mut parameters = BTreeSet::new();
        for binder in &entry.parameter_binders {
            m.visit()?;
            m.lookup(parameters.len())?;
            m.reserve(1)?;
            require(
                parameters.insert(*binder),
                "duplicate source parameter binder",
            )?;
        }
        m.len(&mut row, entry.stages.len())?;
        for (stage_index, stage) in entry.stages.iter().enumerate() {
            m.visit()?;
            let c = ix.site(stage.construction, *id, &mut m)?;
            coordinate(&mut row, c, owners, &mut m)?;
            let r = ix.construction(c, stage.construction, Some(stage.helper), &mut m)?;
            m.predecessor_bytes(&mut row, r.construction.canonical_bytes())?;
            owner(&mut row, stage.helper, owners, &mut m)?;
            require(
                stage.applied_parameters.len() == stage_index
                    && stage_index <= entry.parameter_binders.len(),
                "stage prefix length",
            )?;
            m.len(&mut row, stage.applied_parameters.len())?;
            for (ordinal, binder) in stage.applied_parameters.iter().enumerate() {
                m.visit()?;
                require(
                    entry.parameter_binders[ordinal] == *binder,
                    "stage prefix binder",
                )?;
                m.len(&mut row, ordinal)?;
            }
        }
        store_row(&mut rows, row, &mut m)?;
    }
    append_section(&mut out, 1, &mut rows, &mut m)?;
    rows.clear();
    for (node, target) in &module.source_entry_references {
        m.visit()?;
        let mut row = Vec::new();
        coordinate(
            &mut row,
            unique(&ix.occurrences, *node, &mut m)?,
            owners,
            &mut m,
        )?;
        owner(&mut row, *target, owners, &mut m)?;
        store_row(&mut rows, row, &mut m)?;
    }
    append_section(&mut out, 2, &mut rows, &mut m)?;
    rows.clear();
    for a in &module.source_applications {
        m.visit()?;
        let root = ix.source_root(a.source_owner, &mut m)?;
        let mut row = Vec::new();
        owner(&mut row, root, owners, &mut m)?;
        coordinate(
            &mut row,
            ix.site(a.reference, root, &mut m)?,
            owners,
            &mut m,
        )?;
        // a.source is the diagnostic original expression BoundId, NOT a target.
        m.len(&mut row, a.actuals.len())?;
        for node in &a.actuals {
            m.visit()?;
            coordinate(&mut row, ix.site(*node, root, &mut m)?, owners, &mut m)?;
        }
        m.len(&mut row, a.stage_calls.len())?;
        for node in &a.stage_calls {
            m.visit()?;
            coordinate(&mut row, ix.site(*node, root, &mut m)?, owners, &mut m)?;
        }
        store_row(&mut rows, row, &mut m)?;
    }
    append_section(&mut out, 3, &mut rows, &mut m)?;
    rows.clear();
    for b in &module.generated_let_bindings {
        m.visit()?;
        let root = ix.source_root(b.source_owner, &mut m)?;
        let mut row = Vec::new();
        owner(&mut row, root, owners, &mut m)?;
        if c2 {
            m.fresh(&mut row, &b.occurrence.to_le_bytes())?;
        }
        for node in [b.value, b.construction, b.invocation] {
            coordinate(&mut row, ix.site(node, root, &mut m)?, owners, &mut m)?;
        }
        let c = ix.site(b.construction, root, &mut m)?;
        let r = ix.construction(c, b.construction, None, &mut m)?;
        m.predecessor_bytes(&mut row, r.construction.canonical_bytes())?;
        owner(&mut row, r.helper, owners, &mut m)?;
        m.fresh(&mut row, &b.parameter_ordinal.to_le_bytes())?;
        m.len(&mut row, b.uses.len())?;
        for node in &b.uses {
            m.visit()?;
            coordinate(&mut row, ix.site(*node, root, &mut m)?, owners, &mut m)?;
        }
        // b.binder denotes the checked parameter of this construction; b.source
        // denotes its original expression. Their arena integers are diagnostic.
        store_row(&mut rows, row, &mut m)?;
    }
    append_section(&mut out, 4, &mut rows, &mut m)?;
    rows.clear();
    for t in &module.source_tail_transfers {
        m.visit()?;
        let root = ix.source_root(t.source_owner, &mut m)?;
        let target = ix.source_root(t.target, &mut m)?;
        let mut row = Vec::new();
        owner(&mut row, root, owners, &mut m)?;
        owner(&mut row, target, owners, &mut m)?;
        coordinate(&mut row, ix.site(t.transfer, root, &mut m)?, owners, &mut m)?;
        m.len(&mut row, t.actuals.len())?;
        for node in &t.actuals {
            m.visit()?;
            coordinate(&mut row, ix.site(*node, root, &mut m)?, owners, &mut m)?;
        }
        store_row(&mut rows, row, &mut m)?;
    }
    append_section(&mut out, 5, &mut rows, &mut m)?;
    if c2 {
        rows.clear();
        for layer in &module.nested_closure_layers {
            m.visit()?;
            let root = ix.source_root(layer.source_owner, &mut m)?;
            let mut row = Vec::new();
            owner(&mut row, root, owners, &mut m)?;
            m.fresh(&mut row, &layer.lambda_ordinal.to_le_bytes())?;
            m.fresh(&mut row, &layer.layer_ordinal.to_le_bytes())?;
            m.tag(
                &mut row,
                match layer.realization {
                    SourceEntryRealizationV1::CurriedStages => 1,
                    SourceEntryRealizationV1::SaturatedUnaryIterate => 2,
                },
            )?;
            let coordinate_value = ix.site(layer.construction, root, &mut m)?;
            coordinate(&mut row, coordinate_value, owners, &mut m)?;
            let relation = ix.construction(
                coordinate_value,
                layer.construction,
                Some(layer.helper),
                &mut m,
            )?;
            m.predecessor_bytes(&mut row, relation.construction.canonical_bytes())?;
            owner(&mut row, layer.helper, owners, &mut m)?;
            store_row(&mut rows, row, &mut m)?;
        }
        append_section(&mut out, 6, &mut rows, &mut m)?;
    }
    // The Vec's canonical bytes were charged on each write above. Boxing moves
    // that one logical owner; no second semantic byte buffer is retained here.
    m.reserve(1)?;
    Ok(Some(out.into_boxed_slice()))
}

#[cfg(test)]
mod tests {
    use super::super::{
        EligibleTopologyRootV1, EntryDerivationModeV1, I2paErrorV1, I2paLimitsV1, I2paMeterV1,
        compare_transport_for_x, exact_source_payload, i2pa_identity_session,
        independently_count_source_records, semantic_authority_parts_preserved_for_test,
        source_record_census,
    };
    use super::*;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::module::MonoCatDefinition;
    use crate::pcg::source_entry::{
        DeclaredSourceEntryV1, DeclaredSourceStageV1, GeneratedLetBindingV1, SourceApplicationV1,
        SourceTailTransferV1,
    };
    use crate::structure_graph::StructureGraph;
    use cranelift_entity::EntityRef;

    fn raw_fixture() -> (MonoCatModule, DefId, MonoCatId, MonoCatId) {
        let mut module = MonoCatModule::new(MonoCatGraph::new());
        let leaf = module
            .graph
            .add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        let root = module.graph.add_node(
            MonoCatNode::CatFanout {
                left: leaf,
                right: leaf,
            },
            SourceAnchor::Synthetic,
        );
        let owner = module.definitions.push(MonoCatDefinition {
            name: "transport-raw-fixture".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 0,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        (module, owner, root, leaf)
    }

    #[test]
    fn i2pa_source_transport_walk_preserves_shared_occurrences_and_denies_before_storage() {
        let (module, _, _, leaf) = raw_fixture();
        let mut sink = |_, _| Ok(());
        let mut meter = Meter {
            observe: &mut sink,
            limits: TopologyLimits::default(),
            occurrences: 0,
            traversal_steps: 0,
            owned_path_ordinals: 0,
        };
        let all = collect_observed(&module, &mut meter).unwrap();
        assert_eq!(all[&leaf].len(), 2);
        assert_ne!(all[&leaf][0].path, all[&leaf][1].path);
        assert!(matches!(
            unique(&all, leaf, &mut meter),
            Err(BindingError::Invalid(_))
        ));

        let mut reservations = 0;
        let mut deny = |work, _| {
            if matches!(work, BindingWork::RecordReservation) {
                reservations += 1;
                Err(())
            } else {
                Ok(())
            }
        };
        let mut meter = Meter {
            observe: &mut deny,
            limits: TopologyLimits::default(),
            occurrences: 0,
            traversal_steps: 0,
            owned_path_ordinals: 0,
        };
        assert!(matches!(
            collect_observed(&module, &mut meter),
            Err(BindingError::ObservationInterrupted)
        ));
        assert_eq!(meter.occurrences, 0);
        drop(meter);
        drop(deny);
        assert_eq!(reservations, 1);
    }

    #[test]
    fn i2pa_source_transport_six_table_custody_and_nested_census() {
        let (mut module, owner, root, leaf) = raw_fixture();
        let binder = BoundId::new(0);
        let parameter = BoundId::new(1);
        module.source_root_binders.insert(owner, binder);
        module.source_entries.insert(
            owner,
            DeclaredSourceEntryV1 {
                source_binder: binder,
                parameter_binders: Box::new([parameter, BoundId::new(2)]),
                root,
                realization: SourceEntryRealizationV1::CurriedStages,
                stages: Box::new([DeclaredSourceStageV1 {
                    construction: root,
                    helper: owner,
                    applied_parameters: Box::new([parameter]),
                }]),
            },
        );
        module.source_entry_references.insert(leaf, owner);
        module.source_applications.push(SourceApplicationV1 {
            source_owner: binder,
            source: binder,
            reference: root,
            actuals: Box::new([root, leaf]),
            stage_calls: Box::new([root, leaf]),
        });
        module.generated_let_bindings.push(GeneratedLetBindingV1 {
            source_owner: binder,
            source: binder,
            occurrence: 0,
            binder: parameter,
            value: leaf,
            construction: root,
            invocation: root,
            parameter_ordinal: 0,
            uses: Box::new([root, leaf]),
        });
        module.source_tail_transfers.push(SourceTailTransferV1 {
            source_owner: binder,
            source: binder,
            target: binder,
            actuals: Box::new([leaf]),
            transfer: root,
        });
        assert_eq!(source_transport_record_census(&module).unwrap(), 17);
        assert_eq!(
            source_record_census(&module).unwrap(),
            independently_count_source_records(&module).unwrap()
        );
        let structures = StructureGraph::new();
        for change in 0..6 {
            let mut altered = module.clone();
            match change {
                0 => {
                    altered.source_root_binders.insert(owner, BoundId::new(9));
                }
                1 => {
                    altered.source_entries.get_mut(&owner).unwrap().realization =
                        SourceEntryRealizationV1::SaturatedUnaryIterate
                }
                2 => {
                    altered.source_entry_references.insert(leaf, DefId::new(1));
                }
                3 => altered.source_applications[0].actuals.swap(0, 1),
                4 => altered.generated_let_bindings[0].uses.swap(0, 1),
                5 => altered.source_tail_transfers[0].target = parameter,
                _ => unreachable!(),
            }
            assert_eq!(source_transport_record_census(&altered).unwrap(), 17);
            assert!(
                !semantic_authority_parts_preserved_for_test(
                    &module,
                    &structures,
                    &altered,
                    &structures
                ),
                "field {change}"
            );
        }
    }

    #[test]
    fn i2pa_source_transport_x_discriminator_and_complete_comparison() {
        let mut session = i2pa_identity_session();
        let root = EligibleTopologyRootV1::mint_session_selected(
            &mut session,
            vec![4, 5],
            EntryDerivationModeV1::Baseline,
        )
        .unwrap();
        let absent = exact_source_payload(&root, None, None).unwrap();
        let present = exact_source_payload(&root, Some(&[6, 7]), None).unwrap();
        assert_eq!(absent[8], 1);
        assert_eq!(present[8], 2);
        assert_eq!(&absent[9..], &present[9..absent.len()]);
        assert_eq!(present.len(), absent.len() + 8 + 2);
        let mut meter = I2paMeterV1::new(I2paLimitsV1::default());
        assert_eq!(
            compare_transport_for_x(Some(&[6, 7]), Some(&[6, 8]), &mut meter),
            Err(I2paErrorV1::ExactWitnessMismatch)
        );
        assert_eq!(meter.counters.reconstruction_work, 3);
        let mut limits = I2paLimitsV1::default();
        limits.reconstruction_work = 2;
        let mut meter = I2paMeterV1::new(limits);
        assert!(matches!(
            compare_transport_for_x(Some(&[6, 7]), Some(&[6, 7]), &mut meter),
            Err(I2paErrorV1::ResourceLimitExceeded { .. })
        ));
        assert_eq!(meter.counters.reconstruction_work, 0);
    }
}
