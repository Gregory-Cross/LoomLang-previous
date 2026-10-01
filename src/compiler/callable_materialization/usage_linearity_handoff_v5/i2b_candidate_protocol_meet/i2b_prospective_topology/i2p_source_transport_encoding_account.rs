//! Independent byte/order account for raw V1's six association families and
//! source-authority V2's seven families, including nested closure layers.
//! Does not call the projection writer or consume stored X. Complete borrowed
//! identities and structural coordinates are matched bijectively to the fresh
//! independent projection. Census work has its own precharged account.

use super::{ConstructionRelationV1, StableCallableOwnerDefinitionIdentityV5};
use crate::compiler::callable_materialization::TopologyLimits;
use crate::pcg::callable_topology::CallableConstructionKind;
use crate::pcg::ids::{BoundId, DefId, MonoCatId};
use crate::pcg::module::MonoCatModule;
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::source_entry::SourceEntryRealizationV1;
use std::collections::BTreeMap;

const EXPECTED_HEADER: &[u8] = b"LOOM\0SOURCE_ENTRY_TRANSPORT_PROJECTION\0V1";
const C2_EXPECTED_HEADER: &[u8] = b"LOOM\0SOURCE_ENTRY_TRANSPORT_PROJECTION\0V2";

#[derive(Clone, Copy, Debug)]
pub(super) enum CensusWork {
    RecordVisit,
    Operation,
    // Explicit scratch materialization AND disposal slots, not an exact peak.
    RecordReservation,
    PathMember,
    CanonicalByteRead,
}

#[derive(Debug)]
pub(super) enum EncodingAccountError {
    Invalid(&'static str),
    Overflow,
    LocalLimit(&'static str),
    ObservationInterrupted,
}
type Result<T> = std::result::Result<T, EncodingAccountError>;
type Observe<'a> = dyn FnMut(CensusWork, usize) -> std::result::Result<(), ()> + 'a;

fn add(a: usize, b: usize) -> Result<usize> {
    a.checked_add(b).ok_or(EncodingAccountError::Overflow)
}
fn mul(a: usize, b: usize) -> Result<usize> {
    a.checked_mul(b).ok_or(EncodingAccountError::Overflow)
}
fn check(ok: bool, reason: &'static str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(EncodingAccountError::Invalid(reason))
    }
}
fn sort_work(n: usize) -> Result<usize> {
    if n < 2 {
        return Ok(n);
    }
    let ceil_log2 = usize::BITS as usize - (n - 1).leading_zeros() as usize;
    add(mul(n, ceil_log2)?, n)
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct EncodingCost {
    pub(super) source_bytes: usize,
    pub(super) output_bytes: usize,
    pub(super) ordering_work: usize,
    pub(super) projection_len: Option<usize>,
}

// Every traversal, scratch retention, source-byte comparison and formula fold
// is authorized before its effects. These events describe this NEW evaluator;
// none supplies an expected operand for the projection writer under test.
struct Meter<'o, 'c> {
    observe: &'o mut Observe<'c>,
    limits: TopologyLimits,
    occurrences: usize,
    path_copies: usize,
}
impl Meter<'_, '_> {
    fn event(&mut self, kind: CensusWork, amount: usize) -> Result<()> {
        (self.observe)(kind, amount).map_err(|_| EncodingAccountError::ObservationInterrupted)
    }
    fn visit(&mut self) -> Result<()> {
        self.event(CensusWork::RecordVisit, 1)
    }
    fn op(&mut self, n: usize) -> Result<()> {
        self.event(CensusWork::Operation, n)
    }
    fn lookup(&mut self, len: usize) -> Result<()> {
        self.op(add(len, 1)?)
    }
    fn reserve(&mut self, slots: usize) -> Result<()> {
        self.event(CensusWork::RecordReservation, mul(slots, 2)?)
    }
    fn read(&mut self, n: usize) -> Result<()> {
        self.event(CensusWork::CanonicalByteRead, n)
    }
    fn path(&mut self, n: usize) -> Result<()> {
        self.event(CensusWork::PathMember, n)
    }
    fn copy_path(&mut self, path: &[u16], child: Option<u16>) -> Result<Vec<u16>> {
        self.op(3)?;
        let len = add(path.len(), usize::from(child.is_some()))?;
        let total = add(self.path_copies, len)?;
        if total > self.limits.structural_path_ordinals {
            return Err(EncodingAccountError::LocalLimit("census path copies"));
        }
        self.path(len)?;
        self.reserve(add(1, len)?)?;
        let mut out = Vec::with_capacity(len);
        out.extend_from_slice(path);
        if let Some(child) = child {
            out.push(child);
        }
        self.path_copies = total;
        Ok(out)
    }
}

struct Coordinate {
    owner: DefId,
    path: Vec<u16>,
}
struct SourceIndex<'r> {
    // None records repeated occurrences; no deduplication into false uniqueness.
    sites: BTreeMap<MonoCatId, Option<Coordinate>>,
    roots: BTreeMap<BoundId, DefId>,
    constructions: BTreeMap<(DefId, MonoCatId), Option<&'r ConstructionRelationV1>>,
}

// The complete graph-child schema, not definition-reference edges.
fn child_count(value: &MonoCatNode) -> Result<usize> {
    use MonoCatNode::*;
    Ok(match value {
        CatCompose { .. } | CatFanout { .. } | CatCase { .. } => 2,
        CatIf { .. } | CatSelect { .. } => 3,
        CatEval { arguments, .. } => add(arguments.len(), 1)?,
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

fn source_index<'r>(
    module: &MonoCatModule,
    relations: &'r [ConstructionRelationV1],
    m: &mut Meter<'_, '_>,
) -> Result<SourceIndex<'r>> {
    let mut sites = BTreeMap::new();
    for (owner, definition) in module.definitions.iter() {
        m.visit()?;
        m.reserve(2)?;
        let mut pending = vec![(definition.root, Vec::<u16>::new())];
        while let Some((node, path)) = pending.pop() {
            m.visit()?;
            m.op(2)?;
            m.occurrences = add(m.occurrences, 1)?;
            if m.occurrences > m.limits.structural_occurrences {
                return Err(EncodingAccountError::LocalLimit("census occurrences"));
            }
            let value = module
                .graph
                .nodes
                .get(node)
                .ok_or(EncodingAccountError::Invalid("missing census node"))?;
            m.lookup(sites.len())?;
            if let Some(previous) = sites.get_mut(&node) {
                *previous = None;
            } else {
                let stored_path = m.copy_path(&path, None)?;
                m.reserve(3)?;
                sites.insert(
                    node,
                    Some(Coordinate {
                        owner,
                        path: stored_path,
                    }),
                );
            }
            let count = child_count(value)?;
            check(
                count <= usize::from(u16::MAX) + 1,
                "census child ordinal extent",
            )?;
            // The entire callback walk and its child scratch are authorized.
            m.op(add(count, 1)?)?;
            m.reserve(count)?;
            let mut children = Vec::with_capacity(count);
            value.visit_children(|child| children.push(child));
            check(children.len() == count, "census child schema")?;
            // Forward push / LIFO pop is opposite the writer's left-first
            // walk. Original edge ordinals remain unchanged in coordinates.
            for (ordinal, child) in children.into_iter().enumerate() {
                m.visit()?;
                let ordinal = u16::try_from(ordinal).map_err(|_| EncodingAccountError::Overflow)?;
                let child_path = m.copy_path(&path, Some(ordinal))?;
                m.reserve(2)?;
                pending.push((child, child_path));
            }
        }
    }
    let mut roots = BTreeMap::new();
    for (root, binder) in &module.source_root_binders {
        m.visit()?;
        m.lookup(roots.len())?;
        m.reserve(2)?;
        check(
            roots.insert(*binder, *root).is_none(),
            "census duplicate root binder",
        )?;
    }
    let mut constructions = BTreeMap::new();
    for relation in relations {
        m.visit()?;
        if relation.kind == CallableConstructionKind::CurrentClosure {
            continue;
        }
        m.lookup(constructions.len())?;
        let key = (relation.owner, relation.node);
        if let Some(old) = constructions.get_mut(&key) {
            *old = None;
        } else {
            m.reserve(3)?;
            constructions.insert(key, Some(relation));
        }
    }
    Ok(SourceIndex {
        sites,
        roots,
        constructions,
    })
}
impl SourceIndex<'_> {
    fn root(&self, binder: BoundId, m: &mut Meter<'_, '_>) -> Result<DefId> {
        m.lookup(self.roots.len())?;
        self.roots
            .get(&binder)
            .copied()
            .ok_or(EncodingAccountError::Invalid("census source root"))
    }
    fn coordinate(&self, node: MonoCatId, m: &mut Meter<'_, '_>) -> Result<&Coordinate> {
        m.lookup(self.sites.len())?;
        self.sites
            .get(&node)
            .and_then(Option::as_ref)
            .ok_or(EncodingAccountError::Invalid("census nonunique coordinate"))
    }
    fn construction(
        &self,
        node: MonoCatId,
        helper: Option<DefId>,
        m: &mut Meter<'_, '_>,
    ) -> Result<&ConstructionRelationV1> {
        let c = self.coordinate(node, m)?;
        m.lookup(self.constructions.len())?;
        let r = self
            .constructions
            .get(&(c.owner, node))
            .and_then(|x| *x)
            .ok_or(EncodingAccountError::Invalid(
                "census nonunique construction",
            ))?;
        m.path(add(c.path.len(), r.path.len())?)?;
        check(
            c.path.as_slice() == r.path.as_ref(),
            "census construction path",
        )?;
        check(
            helper.is_none_or(|h| h == r.helper),
            "census construction helper",
        )?;
        Ok(r)
    }
}

enum Contents<'a> {
    Borrowed(&'a [u8]),
    Scalar(u64),
    Path(&'a [u16]),
}
struct Piece<'a> {
    contents: Contents<'a>,
    width: usize,
}
impl Piece<'_> {
    fn byte(&self, index: usize) -> u8 {
        match &self.contents {
            Contents::Borrowed(bytes) => bytes[index],
            Contents::Scalar(value) => (value >> (index * 8)) as u8,
            Contents::Path(path) => (path[index / 2] >> ((index % 2) * 8)) as u8,
        }
    }
}
struct Row<'a> {
    pieces: Vec<Piece<'a>>,
    width: usize,
    predecessor_width: usize,
}
impl<'a> Row<'a> {
    fn new(m: &mut Meter<'_, '_>) -> Result<Self> {
        m.reserve(3)?;
        Ok(Self {
            pieces: Vec::new(),
            width: 0,
            predecessor_width: 0,
        })
    }
    fn push(&mut self, contents: Contents<'a>, width: usize, m: &mut Meter<'_, '_>) -> Result<()> {
        m.op(2)?;
        let next = add(self.width, width)?;
        if next > m.limits.canonical_bytes {
            return Err(EncodingAccountError::LocalLimit("census row width"));
        }
        m.reserve(2)?;
        self.pieces.push(Piece { contents, width });
        self.width = next;
        Ok(())
    }
    fn number(&mut self, value: usize, m: &mut Meter<'_, '_>) -> Result<()> {
        m.op(2)?;
        let word = u64::try_from(value).map_err(|_| EncodingAccountError::Overflow)?;
        self.push(Contents::Scalar(word), 8, m)
    }
    fn small(&mut self, value: u32, width: usize, m: &mut Meter<'_, '_>) -> Result<()> {
        m.op(2)?;
        check(
            match width {
                1 => u8::try_from(value).is_ok(),
                2 => u16::try_from(value).is_ok(),
                4 => true,
                _ => false,
            },
            "census small integer width",
        )?;
        self.push(Contents::Scalar(u64::from(value)), width, m)
    }
    fn identity(&mut self, bytes: &'a [u8], m: &mut Meter<'_, '_>) -> Result<()> {
        m.op(1)?;
        self.predecessor_width = add(self.predecessor_width, bytes.len())?;
        self.number(bytes.len(), m)?;
        self.push(Contents::Borrowed(bytes), bytes.len(), m)
    }
    fn owner(
        &mut self,
        id: DefId,
        owners: &'a BTreeMap<DefId, StableCallableOwnerDefinitionIdentityV5>,
        m: &mut Meter<'_, '_>,
    ) -> Result<()> {
        m.lookup(owners.len())?;
        let identity = owners
            .get(&id)
            .ok_or(EncodingAccountError::Invalid("census stable owner"))?;
        self.identity(identity.canonical_bytes(), m)
    }
    fn coordinate(
        &mut self,
        node: MonoCatId,
        ix: &'a SourceIndex<'_>,
        owners: &'a BTreeMap<DefId, StableCallableOwnerDefinitionIdentityV5>,
        m: &mut Meter<'_, '_>,
    ) -> Result<()> {
        let c = ix.coordinate(node, m)?;
        self.owner(c.owner, owners, m)?;
        self.number(c.path.len(), m)?;
        m.op(1)?;
        self.push(Contents::Path(&c.path), mul(2, c.path.len())?, m)
    }
    fn matches(&self, bytes: &[u8], m: &mut Meter<'_, '_>) -> Result<bool> {
        m.op(1)?;
        if bytes.len() != self.width {
            return Ok(false);
        }
        // Complete comparison allowance, including generated framing bytes.
        m.event(CensusWork::RecordVisit, self.pieces.len())?;
        m.read(mul(2, self.width)?)?;
        let expected = self
            .pieces
            .iter()
            .flat_map(|p| (0..p.width).map(move |i| p.byte(i)));
        Ok(expected.eq(bytes.iter().copied()))
    }
}

fn rows<'a>(
    family: u8,
    module: &MonoCatModule,
    owners: &'a BTreeMap<DefId, StableCallableOwnerDefinitionIdentityV5>,
    ix: &'a SourceIndex<'_>,
    m: &mut Meter<'_, '_>,
) -> Result<Vec<Row<'a>>> {
    let mut result = Vec::new();
    macro_rules! retain {
        ($row:expr) => {{
            m.reserve(1)?;
            result.push($row);
        }};
    }
    match family {
        0 => {
            for id in module.source_root_binders.keys() {
                m.visit()?;
                let mut row = Row::new(m)?;
                row.owner(*id, owners, m)?;
                retain!(row);
            }
        }
        1 => {
            for (id, e) in &module.source_entries {
                m.visit()?;
                check(ix.root(e.source_binder, m)? == *id, "census entry root")?;
                let mut row = Row::new(m)?;
                row.owner(*id, owners, m)?;
                row.coordinate(e.root, ix, owners, m)?;
                row.small(
                    match e.realization {
                        SourceEntryRealizationV1::CurriedStages => 1,
                        SourceEntryRealizationV1::SaturatedUnaryIterate => 2,
                    },
                    1,
                    m,
                )?;
                row.number(e.parameter_binders.len(), m)?;
                row.number(e.stages.len(), m)?;
                for (ordinal, stage) in e.stages.iter().enumerate() {
                    m.visit()?;
                    row.coordinate(stage.construction, ix, owners, m)?;
                    let relation = ix.construction(stage.construction, Some(stage.helper), m)?;
                    row.identity(relation.construction.canonical_bytes(), m)?;
                    row.owner(stage.helper, owners, m)?;
                    check(
                        stage.applied_parameters.len() == ordinal
                            && ordinal <= e.parameter_binders.len(),
                        "census parameter prefix extent",
                    )?;
                    row.number(stage.applied_parameters.len(), m)?;
                    for (i, binder) in stage.applied_parameters.iter().enumerate() {
                        m.visit()?;
                        check(e.parameter_binders[i] == *binder, "census parameter prefix")?;
                        row.number(i, m)?;
                    }
                }
                retain!(row);
            }
        }
        2 => {
            for (node, target) in &module.source_entry_references {
                m.visit()?;
                let mut row = Row::new(m)?;
                row.coordinate(*node, ix, owners, m)?;
                row.owner(*target, owners, m)?;
                retain!(row);
            }
        }
        3 => {
            for a in &module.source_applications {
                m.visit()?;
                let mut row = Row::new(m)?;
                row.owner(ix.root(a.source_owner, m)?, owners, m)?;
                row.coordinate(a.reference, ix, owners, m)?;
                row.number(a.actuals.len(), m)?;
                for node in &a.actuals {
                    m.visit()?;
                    row.coordinate(*node, ix, owners, m)?;
                }
                row.number(a.stage_calls.len(), m)?;
                for node in &a.stage_calls {
                    m.visit()?;
                    row.coordinate(*node, ix, owners, m)?;
                }
                retain!(row);
            }
        }
        4 => {
            for b in &module.generated_let_bindings {
                m.visit()?;
                let mut row = Row::new(m)?;
                row.owner(ix.root(b.source_owner, m)?, owners, m)?;
                if module.has_source_declaration_authority()
                    || !module.nested_closure_layers.is_empty()
                {
                    row.small(b.occurrence, 4, m)?;
                }
                for node in [b.value, b.construction, b.invocation] {
                    m.visit()?;
                    row.coordinate(node, ix, owners, m)?;
                }
                let relation = ix.construction(b.construction, None, m)?;
                row.identity(relation.construction.canonical_bytes(), m)?;
                row.owner(relation.helper, owners, m)?;
                row.small(u32::from(b.parameter_ordinal), 2, m)?;
                row.number(b.uses.len(), m)?;
                for node in &b.uses {
                    m.visit()?;
                    row.coordinate(*node, ix, owners, m)?;
                }
                retain!(row);
            }
        }
        5 => {
            for t in &module.source_tail_transfers {
                m.visit()?;
                let mut row = Row::new(m)?;
                row.owner(ix.root(t.source_owner, m)?, owners, m)?;
                row.owner(ix.root(t.target, m)?, owners, m)?;
                row.coordinate(t.transfer, ix, owners, m)?;
                row.number(t.actuals.len(), m)?;
                for node in &t.actuals {
                    m.visit()?;
                    row.coordinate(*node, ix, owners, m)?;
                }
                retain!(row);
            }
        }
        6 => {
            for layer in &module.nested_closure_layers {
                m.visit()?;
                let mut row = Row::new(m)?;
                row.owner(ix.root(layer.source_owner, m)?, owners, m)?;
                row.small(layer.lambda_ordinal, 4, m)?;
                row.small(u32::from(layer.layer_ordinal), 2, m)?;
                row.small(
                    match layer.realization {
                        SourceEntryRealizationV1::CurriedStages => 1u32,
                        SourceEntryRealizationV1::SaturatedUnaryIterate => 2u32,
                    },
                    1,
                    m,
                )?;
                row.coordinate(layer.construction, ix, owners, m)?;
                let relation = ix.construction(layer.construction, Some(layer.helper), m)?;
                row.identity(relation.construction.canonical_bytes(), m)?;
                row.owner(layer.helper, owners, m)?;
                retain!(row);
            }
        }
        _ => return Err(EncodingAccountError::Invalid("census family")),
    }
    Ok(result)
}

struct Cursor<'a> {
    rest: &'a [u8],
}
impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize, m: &mut Meter<'_, '_>) -> Result<&'a [u8]> {
        m.op(1)?;
        check(n <= self.rest.len(), "truncated independent projection")?;
        let (head, tail) = self.rest.split_at(n);
        self.rest = tail;
        Ok(head)
    }
    fn number(&mut self, m: &mut Meter<'_, '_>) -> Result<usize> {
        m.op(2)?;
        m.read(8)?;
        let bytes = self.take(8, m)?;
        let mut word = [0u8; 8];
        word.copy_from_slice(bytes);
        usize::try_from(u64::from_le_bytes(word)).map_err(|_| EncodingAccountError::Overflow)
    }
    fn literal(&mut self, expected: &[u8], m: &mut Meter<'_, '_>) -> Result<()> {
        m.read(mul(2, expected.len())?)?;
        check(
            self.take(expected.len(), m)? == expected,
            "independent projection framing",
        )
    }
}

/// Compute one projection's independent encoding account. Semantic acceptance
/// and source-owner ancestry remain the checked reconstruction's precondition.
/// Canonical schema, complete source correspondence, strict order and extents
/// are independently checked here without constructing canonical row buffers.
pub(super) fn independently_count_encoding(
    module: &MonoCatModule,
    owners: &BTreeMap<DefId, StableCallableOwnerDefinitionIdentityV5>,
    relations: &[ConstructionRelationV1],
    fresh_independent_projection: Option<&[u8]>,
    observe: &mut Observe<'_>,
) -> Result<EncodingCost> {
    let mut m = Meter {
        observe,
        limits: TopologyLimits::default(),
        occurrences: 0,
        path_copies: 0,
    };
    m.op(7)?;
    let selected = !module.source_entries.is_empty()
        || !module.source_entry_references.is_empty()
        || !module.source_applications.is_empty()
        || !module.generated_let_bindings.is_empty()
        || !module.source_tail_transfers.is_empty()
        || !module.nested_closure_layers.is_empty();
    if !selected {
        check(
            fresh_independent_projection.is_none(),
            "unexpected independent projection",
        )?;
        return Ok(EncodingCost::default());
    }
    let bytes = fresh_independent_projection.ok_or(EncodingAccountError::Invalid(
        "missing independent projection",
    ))?;
    let ix = source_index(module, relations, &mut m)?;
    let mut cursor = Cursor { rest: bytes };
    let c2 = module.has_source_declaration_authority() || !module.nested_closure_layers.is_empty();
    let header = if c2 {
        C2_EXPECTED_HEADER
    } else {
        EXPECTED_HEADER
    };
    let sections = if c2 { 7usize } else { 6usize };
    cursor.literal(header, &mut m)?;
    check(
        cursor.number(&mut m)? == sections,
        "independent section count",
    )?;
    let mut total_rows = 0;
    let mut total_width = 0;
    let mut result = EncodingCost::default();
    for family in 0..sections as u8 {
        m.visit()?;
        let source_rows = rows(family, module, owners, &ix, &mut m)?;
        let n = source_rows.len();
        let mut width = 0;
        let mut copied = 0;
        for row in &source_rows {
            m.visit()?;
            m.op(2)?;
            width = add(width, row.width)?;
            copied = add(copied, row.predecessor_width)?;
        }
        cursor.literal(&[family], &mut m)?;
        check(cursor.number(&mut m)? == n, "independent family extent")?;
        m.reserve(n)?;
        let mut matched = vec![false; n];
        let mut previous: Option<(&[u8], usize)> = None;
        let mut adjacent = 0;
        for _ in 0..n {
            m.visit()?;
            let encoded_width = cursor.number(&mut m)?;
            let encoded = cursor.take(encoded_width, &mut m)?;
            let mut found = None;
            // Deliberate finite scan: no hash/digest/ordinal can stand in for
            // matching the complete independently source-derived row. Every
            // candidate comparison is precharged; this is not hidden work.
            for (i, row) in source_rows.iter().enumerate() {
                m.visit()?;
                if matched[i] {
                    continue;
                }
                if row.matches(encoded, &mut m)? {
                    check(found.is_none(), "ambiguous source canonical row")?;
                    found = Some(i);
                }
            }
            let i = found.ok_or(EncodingAccountError::Invalid("unmatched independent row"))?;
            let source_width = source_rows[i].width;
            if let Some((before, before_width)) = previous {
                m.op(2)?;
                m.read(mul(2, before_width.max(source_width))?)?;
                check(before < encoded, "independent canonical order")?;
                adjacent = add(adjacent, before_width.max(source_width))?;
            }
            matched[i] = true;
            previous = Some((encoded, source_width));
        }
        // n fresh rows each matched one distinct source row: bijection without
        // a hidden final iterator pass. Width comes from source descriptors.
        m.op(12)?;
        total_rows = add(total_rows, n)?;
        total_width = add(total_width, width)?;
        result.source_bytes = add(
            result.source_bytes,
            add(copied, add(mul(n, width)?, adjacent)?)?,
        )?;
        result.ordering_work = add(result.ordering_work, sort_work(n)?)?;
    }
    m.op(12)?;
    check(
        cursor.rest.is_empty(),
        "trailing independent projection bytes",
    )?;
    // H + u64 family count + sections*(u8 tag + u64 row count) + framing + rows.
    let envelope = add(
        add(header.len(), add(8, mul(sections, 9)?)?)?,
        mul(8, total_rows)?,
    )?;
    let projection_len = add(envelope, total_width)?;
    check(
        bytes.len() == projection_len,
        "independent projection extent",
    )?;
    result.output_bytes = add(envelope, mul(2, total_width)?)?;
    result.projection_len = Some(projection_len);
    Ok(result)
}

/// Exactly two P projection calls; comparison is separate reconstruction work.
/// The arithmetic is explicitly precharged in the census/evaluator account.
pub(super) fn two_projection_calls(
    per_call: EncodingCost,
    observe: &mut Observe<'_>,
) -> Result<(EncodingCost, usize)> {
    observe(CensusWork::Operation, 5).map_err(|_| EncodingAccountError::ObservationInterrupted)?;
    Ok((
        EncodingCost {
            source_bytes: mul(2, per_call.source_bytes)?,
            output_bytes: mul(2, per_call.output_bytes)?,
            ordering_work: mul(2, per_call.ordering_work)?,
            projection_len: per_call.projection_len,
        },
        per_call.projection_len.map_or(Ok(0), |n| add(n, 1))?,
    ))
}
