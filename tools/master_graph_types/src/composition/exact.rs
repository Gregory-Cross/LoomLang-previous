//! B1b Exact requests. Checked content is immutable and owns its complete decoding; maps and results
//! are query workspace, never pool or snapshot authority. Unknown-map selection is a separate finite
//! enumeration and cannot mint a unique answer before exhaustion.
use super::meter::{Account, CounterId, Debit, Event, Limits};
use super::syntax::{self, Signature, Structure, Template, Term, Universe};
use super::wire::{
    self, Body, Domain, Encoded, Key, Reader, Region, Sink, put_count, put_reference, put_u8,
    put_u32, put_u64,
};
use super::{Charged, CompositionError, ContentPool, OccurrenceKind, Reference};
use super::{b1b, reconstruct};
use std::mem::size_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapKind {
    Containment,
    PresentationBijection,
}
impl MapKind {
    fn tag(self) -> u8 {
        match self {
            Self::Containment => 0,
            Self::PresentationBijection => 1,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ExactMap {
    pub offered: Key,
    pub requested: Key,
    pub universes: Vec<u32>,
    pub sorts: Vec<u32>,
    pub operations: Vec<u32>,
    pub laws: Vec<u32>,
    pub kind: MapKind,
}
impl Body for ExactMap {
    fn emit<S: Sink>(&self, s: &mut S) -> Result<(), CompositionError> {
        s.node(&[])?;
        put_reference(s, self.offered);
        put_reference(s, self.requested);
        for items in [&self.universes, &self.sorts, &self.operations, &self.laws] {
            s.node(&[])?;
            put_count(s, items.len());
            for &item in items {
                s.node(&[])?;
                put_u32(s, item);
            }
        }
        put_u8(s, self.kind.tag());
        Ok(())
    }
}
pub fn decode_map(bytes: &[u8], a: &mut Account) -> Result<Charged<ExactMap>, CompositionError> {
    b1b::owned(a, |a| {
        let mut r = Reader::new(bytes, Event::ExactMapRead);
        let d = wire::read_header(&mut r, a)?;
        if d != Domain::Map {
            return Err(CompositionError::UnexpectedDomain { found: d });
        }
        let offered = r.reference(a, Domain::Structure)?;
        let requested = r.reference(a, Domain::Structure)?;
        let mut vectors = b1b::vector(a, Event::ExactMapReserve, 4)?;
        for _ in 0..4 {
            let n = r.count(a, 4)?;
            let n = usize::try_from(n)
                .map_err(|_| CompositionError::PopulationExceedsIndexSpace { count: n })?;
            let mut v = b1b::vector(a, Event::ExactMapReserve, n)?;
            for _ in 0..n {
                let item = r.u32(a)?;
                b1b::push(a, Event::ExactMapWrite, &mut v, item)?;
            }
            b1b::push(a, Event::ExactMapWrite, &mut vectors, v)?;
        }
        let kind = match r.u8(a)? {
            0 => MapKind::Containment,
            1 => MapKind::PresentationBijection,
            _ => return Err(CompositionError::MapKindMismatch),
        };
        r.finish()?;
        let mut it = vectors.into_iter();
        a.reserve(Event::ExactMapReserve, size_of::<ExactMap>() as u64)?;
        a.charge(
            Event::ExactMapWrite,
            Debit {
                work: 1,
                output: size_of::<ExactMap>() as u64,
                ..Debit::NONE
            },
        )?;
        Ok(ExactMap {
            offered,
            requested,
            universes: it.next().expect("four"),
            sorts: it.next().expect("four"),
            operations: it.next().expect("four"),
            laws: it.next().expect("four"),
            kind,
        })
    })
}

/// Public Vec inputs may retain spare capacity. The fixed typed metadata read is prepaid before
/// deriving a checked native-layout bound; all four backing capacities stay live until last use.
pub(crate) fn map_input_footprint(m: &ExactMap, a: &mut Account) -> Result<u64, CompositionError> {
    b1b::read(a, Event::ExactMapFootprint, size_of::<ExactMap>())?;
    let mut bytes = size_of::<ExactMap>() as u64;
    for v in [&m.universes, &m.sorts, &m.operations, &m.laws] {
        bytes = bytes
            .checked_add(
                (v.capacity() as u64)
                    .checked_mul(4)
                    .ok_or(CompositionError::SnapshotClosure)?,
            )
            .ok_or(CompositionError::SnapshotClosure)?;
    }
    Ok(bytes)
}

/// Prepay the count census, then both full source traversals before the generic encoder starts.
/// R covers the native record (references, descriptors and kind) and every image in each pass;
/// generated framing and the newly written region retain their separate W/O/H charges.
pub(crate) fn encode_map(m: &ExactMap, a: &mut Account) -> Result<Encoded, CompositionError> {
    b1b::read(a, Event::ExactMapEncodeCensus, size_of::<ExactMap>())?;
    let mut images = 0_u64;
    for v in groups(m) {
        images = images
            .checked_add(v.len() as u64)
            .ok_or(CompositionError::SnapshotClosure)?;
    }
    let read = (size_of::<ExactMap>() as u64)
        .checked_add(
            images
                .checked_mul(4)
                .ok_or(CompositionError::SnapshotClosure)?,
        )
        .and_then(|n| n.checked_mul(2))
        .ok_or(CompositionError::SnapshotClosure)?;
    a.charge(
        Event::ExactMapEncodeRead,
        Debit {
            work: 1,
            read,
            ..Debit::NONE
        },
    )?;
    wire::encode_object(a, Domain::Map, m)
}

#[derive(Debug)]
struct CheckedTemplate {
    encoded: Encoded,
    content: Charged<Template>,
}

/// Only cold independent reconstruction mints an index. Raw content can be shared by Exact users;
/// no proof/admission state exists in this type. Release the outer Charged owner once, on its account.
#[derive(Debug)]
pub struct ExactIndex {
    subject: Encoded,
    content: Charged<Structure>,
    templates: Vec<CheckedTemplate>,
    held: u64,
}
impl ExactIndex {
    pub fn key(&self) -> Key {
        self.subject.key()
    }
    pub fn bytes(&self) -> &[u8] {
        self.subject.bytes()
    }
    pub fn content(&self) -> &Structure {
        self.content.value()
    }
    fn template(
        &self,
        kind: OccurrenceKind,
        i: usize,
        a: &mut Account,
    ) -> Result<&Template, CompositionError> {
        b1b::read(a, Event::ExactIndexRead, size_of::<CheckedTemplate>())?;
        let s = self.content();
        let at = match kind {
            OccurrenceKind::Sort => i,
            OccurrenceKind::Operation => s.sorts.len() + i,
            OccurrenceKind::Law => s.sorts.len() + s.operations.len() + i,
        };
        Ok(self.templates[at].content.value())
    }
    /// Fresh expected bytes, not a digest-only cache lookup. Immutable owned dependency bytes remain
    /// checked; a changed subject refuses before any map can use this retained index.
    pub fn require(&self, expected: &[u8], a: &mut Account) -> Result<(), CompositionError> {
        if wire::same_bytes(a, Event::ExactIndexCompare, self.bytes(), expected)? {
            Ok(())
        } else {
            Err(CompositionError::StaleExactIndex)
        }
    }
}
pub fn cold_index(
    pool: &ContentPool,
    key: Key,
    a: &mut Account,
) -> Result<Charged<ExactIndex>, CompositionError> {
    // The pool's private capacity/body aggregate is independently maintained. The temporary borrow
    // precedes reconstruction and is never included in the returned index's owned footprint.
    let borrowed = pool.input_footprint(a)?;
    a.reserve(Event::ExactPoolRetain, borrowed)?;
    let scope_start = a.live();
    let result = b1b::owned(a, |a| {
        reconstruct::reconstruct_content(pool, key, a)?;
        let stored = pool.get(key, a)?;
        let subject = wire::copy_object(stored, a)?;
        if !wire::same_bytes(
            a,
            Event::ExactIndexCompare,
            &subject.key().reference(),
            &key.reference(),
        )? {
            return Err(CompositionError::DigestMismatch { key });
        }
        let content = syntax::decode_structure(stored, a)?;
        let s = content.value();
        let n = s
            .sorts
            .len()
            .checked_add(s.operations.len())
            .and_then(|n| n.checked_add(s.laws.len()))
            .ok_or(CompositionError::SnapshotClosure)?;
        let mut templates = b1b::vector(a, Event::ExactIndexReserve, n)?;
        for kind in OccurrenceKind::ALL {
            let count = match kind {
                OccurrenceKind::Sort => s.sorts.len(),
                OccurrenceKind::Operation => s.operations.len(),
                OccurrenceKind::Law => s.laws.len(),
            };
            for i in 0..count {
                b1b::read(a, Event::ExactIndexRead, wire::REFERENCE_BYTES)?;
                let t = match kind {
                    OccurrenceKind::Sort => s.sorts[i].template,
                    OccurrenceKind::Operation => s.operations[i].template,
                    OccurrenceKind::Law => s.laws[i].template,
                };
                let bytes = pool.get(t, a)?;
                let digest = wire::hash_input(a, Event::ExactIndexHash, bytes)?;
                if !wire::same_bytes(a, Event::ExactIndexCompare, &digest, &t.digest)? {
                    return Err(CompositionError::DigestMismatch { key: t });
                }
                let encoded = wire::copy_object(bytes, a)?;
                let template = syntax::decode_template(bytes, a)?;
                b1b::push(
                    a,
                    Event::ExactIndexWrite,
                    &mut templates,
                    CheckedTemplate {
                        encoded,
                        content: template,
                    },
                )?;
            }
        }
        a.reserve(Event::ExactIndexReserve, size_of::<ExactIndex>() as u64)?;
        a.charge(
            Event::ExactIndexWrite,
            Debit {
                work: 1,
                output: size_of::<ExactIndex>() as u64,
                ..Debit::NONE
            },
        )?;
        let held = a
            .live()
            .checked_sub(scope_start)
            .expect("index reservation");
        Ok(ExactIndex {
            held,
            subject,
            content,
            templates,
        })
    });
    a.release(borrowed);
    result
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapMismatch {
    Population { population: u8 },
    UniverseMismatch { sort: u32 },
    SignatureMismatch { operation: u32 },
    LawBindingMismatch { law: u32 },
    LiteralContent,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiteralOutcome {
    Matches,
    DoesNotMatchGivenMap(MapMismatch),
    NotEstablished { reason: u16 },
}

fn populations(s: &Structure) -> [usize; 4] {
    [
        s.universe_parameters as usize,
        s.sorts.len(),
        s.operations.len(),
        s.laws.len(),
    ]
}
fn groups(m: &ExactMap) -> [&[u32]; 4] {
    [&m.universes, &m.sorts, &m.operations, &m.laws]
}

fn consistent_subjects(
    x: &ExactIndex,
    y: &ExactIndex,
    a: &mut Account,
) -> Result<(), CompositionError> {
    if wire::same_bytes(
        a,
        Event::ExactIndexCompare,
        &x.key().reference(),
        &y.key().reference(),
    )? && !wire::same_bytes(a, Event::ExactIndexCompare, x.bytes(), y.bytes())?
    {
        return Err(CompositionError::DigestCollision { key: x.key() });
    }
    // Different subjects may share template keys. A complete key hit must compare the entire
    // independently checked canonical body, including repeated occurrences, before any result.
    // Authorize the entire outer descriptor walk even when the other index is empty. Pair probes
    // then cover the native record/key reads; full byte equality remains a separate C debit.
    let descriptors = (x.templates.len() as u64)
        .checked_mul(size_of::<CheckedTemplate>() as u64)
        .and_then(|n| n.checked_add(2 * size_of::<Vec<CheckedTemplate>>() as u64))
        .ok_or(CompositionError::SnapshotClosure)?;
    a.charge(
        Event::ExactIndexRead,
        Debit {
            work: 1 + x.templates.len() as u64,
            read: descriptors,
            ..Debit::NONE
        },
    )?;
    for left in &x.templates {
        for right in &y.templates {
            a.charge(
                Event::ExactTemplateProbe,
                Debit {
                    work: 1,
                    read: 2 * size_of::<CheckedTemplate>() as u64,
                    compare: 2 * wire::REFERENCE_BYTES as u64,
                    ..Debit::NONE
                },
            )?;
            let key = left.encoded.key();
            if key == right.encoded.key()
                && !wire::same_bytes(
                    a,
                    Event::ExactTemplateCompare,
                    left.encoded.bytes(),
                    right.encoded.bytes(),
                )?
            {
                return Err(CompositionError::DigestCollision { key });
            }
        }
    }
    Ok(())
}

fn less(v: &[u32], i: usize, j: usize, a: &mut Account) -> Result<bool, CompositionError> {
    a.charge(
        Event::ExactMapCompare,
        Debit {
            work: 1,
            read: 8,
            compare: 8,
            ..Debit::NONE
        },
    )?;
    Ok(v[i] < v[j])
}
fn swap(v: &mut [u32], i: usize, j: usize, a: &mut Account) -> Result<(), CompositionError> {
    a.charge(
        Event::ExactMapWrite,
        Debit {
            work: 1,
            read: 8,
            output: 8,
            ..Debit::NONE
        },
    )?;
    v.swap(i, j);
    Ok(())
}
fn sift(
    v: &mut [u32],
    mut root: usize,
    end: usize,
    a: &mut Account,
) -> Result<(), CompositionError> {
    while root < end / 2 {
        let mut child = 2 * root + 1;
        if child + 1 < end && less(v, child, child + 1, a)? {
            child += 1;
        }
        if !less(v, root, child, a)? {
            break;
        }
        swap(v, root, child, a)?;
        root = child;
    }
    Ok(())
}
fn sort_images(v: &mut [u32], a: &mut Account) -> Result<(), CompositionError> {
    let n = v.len();
    for i in (0..n / 2).rev() {
        sift(v, i, n, a)?;
    }
    for end in (1..n).rev() {
        swap(v, 0, end, a)?;
        sift(v, 0, end, a)?;
    }
    Ok(())
}

fn map_scalar(m: Option<&[u32]>, i: u32, a: &mut Account) -> Result<u32, CompositionError> {
    if let Some(m) = m {
        b1b::read(a, Event::ExactMapRead, 4)?;
        Ok(m[i as usize])
    } else {
        Ok(i)
    }
}
fn slot(
    sorts: &[u32],
    i: u32,
    map: Option<&[u32]>,
    a: &mut Account,
) -> Result<u32, CompositionError> {
    b1b::read(a, Event::ExactMapRead, 4)?;
    map_scalar(map, sorts[i as usize], a)
}

/// Materializes the *complete* instantiated occurrence, preserving order and repeated bindings.
/// Each sizing pass and write pass revisits every template/binding node; no digest substitutes for
/// the actual universe expressions, signatures, variable vector or ordered equation sides.
struct Member<'a> {
    index: &'a ExactIndex,
    kind: OccurrenceKind,
    i: usize,
    map: Option<&'a ExactMap>,
}
struct MemberBody<'a> {
    template: &'a Template,
    universes: &'a [Universe],
    sorts: &'a [u32],
    operations: &'a [u32],
    map: Option<&'a ExactMap>,
}
struct PricedSink<'a, S> {
    sink: &'a mut S,
    account: &'a mut Account,
}
impl<S: Sink> PricedSink<'_, S> {
    fn node(&mut self, bytes: usize, depth: u64) -> Result<(), CompositionError> {
        self.account.charge_shaped(
            Event::ExactMapNode,
            Debit {
                work: 1,
                read: bytes as u64,
                ..Debit::NONE
            },
            &[(CounterId::Depth, depth)],
        )?;
        self.sink.node(&[])
    }
}

fn universe<S: Sink>(
    s: &mut PricedSink<'_, S>,
    u: &Universe,
    actuals: Option<&[Universe]>,
    map: Option<&[u32]>,
    depth: u64,
) -> Result<(), CompositionError> {
    s.node(size_of::<Universe>(), depth)?;
    match u {
        Universe::Zero => put_u8(s.sink, 0),
        Universe::Param(i) => {
            if let Some(v) = actuals {
                b1b::read(s.account, Event::ExactMapRead, size_of::<Universe>())?;
                universe(s, &v[*i as usize], None, map, depth + 1)?;
            } else {
                put_u8(s.sink, 2);
                let i = map_scalar(map, *i, s.account)?;
                put_u32(s.sink, i);
            }
        }
        Universe::Succ(v) => {
            put_u8(s.sink, 1);
            universe(s, v, actuals, map, depth + 1)?;
        }
        Universe::Max(l, r) | Universe::IMax(l, r) => {
            put_u8(s.sink, if matches!(u, Universe::Max(..)) { 3 } else { 4 });
            universe(s, l, actuals, map, depth + 1)?;
            universe(s, r, actuals, map, depth + 1)?;
        }
    }
    Ok(())
}
fn signature<S: Sink>(
    s: &mut PricedSink<'_, S>,
    sig: &Signature,
    sorts: &[u32],
    map: Option<&[u32]>,
) -> Result<(), CompositionError> {
    s.node(size_of::<Signature>(), 1)?;
    put_count(s.sink, sig.arguments.len());
    for &i in &sig.arguments {
        s.node(4, 1)?;
        let i = slot(sorts, i, map, s.account)?;
        put_u32(s.sink, i);
    }
    let i = slot(sorts, sig.result, map, s.account)?;
    put_u32(s.sink, i);
    put_u8(s.sink, sig.convention.tag());
    Ok(())
}
fn term<S: Sink>(
    s: &mut PricedSink<'_, S>,
    t: &Term,
    ops: &[u32],
    map: Option<&[u32]>,
    depth: u64,
    nodes: &mut u64,
) -> Result<(), CompositionError> {
    *nodes += 1;
    s.account.charge_shaped(
        Event::ExactMapNode,
        Debit {
            work: 1,
            read: size_of::<Term>() as u64,
            ..Debit::NONE
        },
        &[(CounterId::Depth, depth), (CounterId::TermNodes, *nodes)],
    )?;
    s.sink.node(&[])?;
    match t {
        Term::Var(i) => {
            put_u8(s.sink, 0);
            put_u32(s.sink, *i);
        }
        Term::App(i, args) => {
            put_u8(s.sink, 1);
            let i = slot(ops, *i, map, s.account)?;
            put_u32(s.sink, i);
            put_count(s.sink, args.len());
            for t in args {
                term(s, t, ops, map, depth + 1, nodes)?;
            }
        }
    }
    Ok(())
}
impl MemberBody<'_> {
    fn emit<S: Sink>(&self, sink: &mut S, a: &mut Account) -> Result<(), CompositionError> {
        let mut s = PricedSink { sink, account: a };
        let um = self.map.map(|m| m.universes.as_slice());
        let sm = self.map.map(|m| m.sorts.as_slice());
        let om = self.map.map(|m| m.operations.as_slice());
        s.node(size_of::<Template>(), 1)?;
        put_count(s.sink, self.universes.len());
        for u in self.universes {
            universe(&mut s, u, None, um, 1)?;
        }
        for (items, m) in [(self.sorts, sm), (self.operations, om)] {
            put_count(s.sink, items.len());
            for &i in items {
                s.node(4, 1)?;
                let i = map_scalar(m, i, s.account)?;
                put_u32(s.sink, i);
            }
        }
        match self.template {
            Template::Sort(t) => universe(&mut s, &t.universe, Some(self.universes), um, 1)?,
            Template::Operation(t) => {
                put_count(s.sink, t.sorts.len());
                for u in &t.sorts {
                    universe(&mut s, u, Some(self.universes), um, 1)?;
                }
                signature(&mut s, &t.signature, self.sorts, sm)?;
            }
            Template::Law(t) => {
                put_count(s.sink, t.sorts.len());
                for u in &t.sorts {
                    universe(&mut s, u, Some(self.universes), um, 1)?;
                }
                put_count(s.sink, t.operations.len());
                for sig in &t.operations {
                    signature(&mut s, sig, self.sorts, sm)?;
                }
                put_count(s.sink, t.variables.len());
                for &i in &t.variables {
                    s.node(4, 1)?;
                    let i = slot(self.sorts, i, sm, s.account)?;
                    put_u32(s.sink, i);
                }
                term(&mut s, &t.left, self.operations, om, 1, &mut 0)?;
                term(&mut s, &t.right, self.operations, om, 1, &mut 0)?;
            }
        }
        Ok(())
    }
}
struct CountSink {
    bytes: u64,
}
impl Sink for CountSink {
    fn put(&mut self, b: &[u8]) {
        self.bytes = self.bytes.saturating_add(b.len() as u64);
    }
    fn node(&mut self, _: &[(CounterId, u64)]) -> Result<(), CompositionError> {
        Ok(())
    }
}
impl Member<'_> {
    fn encode(&self, a: &mut Account) -> Result<Charged<Region>, CompositionError> {
        b1b::owned(a, |a| {
            let s = self.index.content();
            let t = self.index.template(self.kind, self.i, a)?;
            b1b::read(
                a,
                Event::ExactIndexRead,
                match self.kind {
                    OccurrenceKind::Sort => size_of::<syntax::SortOccurrence>(),
                    OccurrenceKind::Operation => size_of::<syntax::OperationOccurrence>(),
                    OccurrenceKind::Law => size_of::<syntax::LawOccurrence>(),
                },
            )?;
            let (u, sorts, ops): (&[Universe], &[u32], &[u32]) = match self.kind {
                OccurrenceKind::Sort => (&s.sorts[self.i].universes, &[], &[]),
                OccurrenceKind::Operation => (
                    &s.operations[self.i].universes,
                    &s.operations[self.i].sorts,
                    &[],
                ),
                OccurrenceKind::Law => (
                    &s.laws[self.i].universes,
                    &s.laws[self.i].sorts,
                    &s.laws[self.i].operations,
                ),
            };
            let b = MemberBody {
                template: t,
                universes: u,
                sorts,
                operations: ops,
                map: self.map,
            };
            let mut count = CountSink { bytes: 0 };
            b.emit(&mut count, a)?;
            let size = usize::try_from(count.bytes)
                .map_err(|_| CompositionError::AllocationFailed { bytes: count.bytes })?;
            let mut r = Region::allocate(a, Event::ExactMapReserve, size)?;
            a.charge(
                Event::ExactMapWrite,
                Debit {
                    work: 1,
                    output: size as u64,
                    ..Debit::NONE
                },
            )?;
            b.emit(&mut r, a)?;
            Ok(r)
        })
    }
}

/// Four total injective vectors; presentation additionally checks four equal populations. Every
/// incidence is compared through complete instantiated bytes, including both equation orientations.
pub fn check_map(
    x: &ExactIndex,
    y: &ExactIndex,
    m: &ExactMap,
    a: &mut Account,
) -> Result<LiteralOutcome, CompositionError> {
    let held = map_input_footprint(m, a)?
        .checked_add(x.held)
        .and_then(|n| n.checked_add(y.held))
        .ok_or(CompositionError::SnapshotClosure)?;
    a.reserve(Event::ExactInputRetain, held)?;
    let result = check_map_inner(x, y, m, a);
    a.release(held);
    result
}
fn check_map_inner(
    x: &ExactIndex,
    y: &ExactIndex,
    m: &ExactMap,
    a: &mut Account,
) -> Result<LiteralOutcome, CompositionError> {
    b1b::read(a, Event::ExactMapRead, size_of::<ExactMap>())?;
    if !wire::same_bytes(
        a,
        Event::ExactMapCompare,
        &m.offered.reference(),
        &x.key().reference(),
    )? || !wire::same_bytes(
        a,
        Event::ExactMapCompare,
        &m.requested.reference(),
        &y.key().reference(),
    )? {
        return Err(CompositionError::MapSubjectMismatch);
    }
    consistent_subjects(x, y, a)?;
    b1b::read(a, Event::ExactIndexRead, 2 * size_of::<Structure>())?;
    let nx = populations(x.content());
    let ny = populations(y.content());
    for (p, v) in groups(m).into_iter().enumerate() {
        if v.len() != ny[p] {
            return Err(CompositionError::MapCountMismatch);
        }
        if ny[p] > nx[p] || (m.kind == MapKind::PresentationBijection && ny[p] != nx[p]) {
            return Ok(LiteralOutcome::DoesNotMatchGivenMap(
                MapMismatch::Population {
                    population: p as u8,
                },
            ));
        }
        // No allocation proportional to X. Priced heap sorting uses Y-sized images and O(Y log Y)
        // complete scalar comparisons; Y <= X on the admissible path.
        let checked = b1b::owned(a, |a| {
            let mut seen = b1b::vector(a, Event::ExactMapReserve, v.len())?;
            for &i in v {
                b1b::read(a, Event::ExactMapRead, 4)?;
                if i as usize >= nx[p] {
                    return Err(CompositionError::OutOfScope {
                        at: None,
                        reference: match p {
                            0 => Reference::UniverseParameter,
                            1 => Reference::SortSlot,
                            2 => Reference::OperationSlot,
                            _ => Reference::LawSlot,
                        },
                        index: i as u64,
                        bound: nx[p] as u64,
                    });
                }
                b1b::push(a, Event::ExactMapWrite, &mut seen, i)?;
            }
            sort_images(&mut seen, a)?;
            for pair in seen.windows(2) {
                a.charge(
                    Event::ExactMapCompare,
                    Debit {
                        work: 1,
                        read: 8,
                        compare: 8,
                        ..Debit::NONE
                    },
                )?;
                if pair[0] == pair[1] {
                    return Err(CompositionError::NonInjectiveMap {
                        population: p as u8,
                        index: pair[0],
                    });
                }
            }
            Ok(seen)
        })?;
        checked.release(a);
    }
    for kind in OccurrenceKind::ALL {
        let p = 1 + kind.tag() as usize;
        let images = groups(m)[p];
        for (i, &j) in images.iter().enumerate() {
            b1b::read(a, Event::ExactMapRead, 4)?;
            if !compare_member(x, y, kind, j as usize, i, m, a)? {
                return Ok(LiteralOutcome::DoesNotMatchGivenMap(match kind {
                    OccurrenceKind::Sort => MapMismatch::UniverseMismatch { sort: i as u32 },
                    OccurrenceKind::Operation => MapMismatch::SignatureMismatch {
                        operation: i as u32,
                    },
                    OccurrenceKind::Law => MapMismatch::LawBindingMismatch { law: i as u32 },
                }));
            }
        }
    }
    Ok(LiteralOutcome::Matches)
}
pub(crate) fn compare_member(
    x: &ExactIndex,
    y: &ExactIndex,
    kind: OccurrenceKind,
    j: usize,
    i: usize,
    m: &ExactMap,
    a: &mut Account,
) -> Result<bool, CompositionError> {
    let left = Member {
        index: x,
        kind,
        i: j,
        map: None,
    }
    .encode(a)?;
    let right = match (Member {
        index: y,
        kind,
        i,
        map: Some(m),
    })
    .encode(a)
    {
        Ok(r) => r,
        Err(e) => {
            left.release(a);
            return Err(e);
        }
    };
    let same = wire::same_bytes(
        a,
        Event::ExactMemberCompare,
        left.value().as_slice(),
        right.value().as_slice(),
    );
    right.release(a);
    left.release(a);
    same
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExactQuery {
    ExactContentEqual,
    ContainsGivenMap,
    SamePresentationGivenMap,
    LogicalEquivalence,
}
impl ExactQuery {
    fn tag(self) -> u8 {
        match self {
            Self::ExactContentEqual => 0,
            Self::ContainsGivenMap => 1,
            Self::SamePresentationGivenMap => 2,
            Self::LogicalEquivalence => 3,
        }
    }
}
pub struct QueryContext<'a> {
    pub session: &'a [u8],
    pub local: &'a [u8],
}
pub const CHECKER_DESCRIPTOR: &[u8] =
    b"MG-COMP-1/B1b-Exact/1;complete-incidence;aggregate-meter;registry-bound";
pub const POLICY_DESCRIPTOR: &[u8] =
    b"MG-COMP-1/B1b-policy/1;Exact-only;no-proof-fallback;no-implicit-selection";
const VERSION: &[u8] = b"MG-COMP-1-B1b-Exact-1";
fn emit_limits<S: Sink>(s: &mut S, l: &Limits) {
    for n in [
        l.work,
        l.read,
        l.compare,
        l.output,
        l.hashed,
        l.allowance,
        l.live,
        l.candidates,
    ] {
        put_u64(s, n);
    }
    for n in [
        l.max_depth,
        l.max_term_nodes,
        l.max_proof_nodes,
        l.max_search_states,
        l.max_counter_carrier,
        l.max_counter_candidates,
    ] {
        put_u32(s, n);
    }
}
struct Request {
    query: ExactQuery,
    x: Key,
    y: Key,
    map: Option<Key>,
    checker: [u8; 32],
    policy: [u8; 32],
    limits: Limits,
    session: [u8; 32],
    local: [u8; 32],
}
impl Body for Request {
    fn emit<S: Sink>(&self, s: &mut S) -> Result<(), CompositionError> {
        s.node(&[])?;
        put_u8(s, 0);
        put_u8(s, self.query.tag());
        put_reference(s, self.x);
        put_reference(s, self.y);
        put_u8(s, u8::from(self.map.is_some()));
        if let Some(m) = self.map {
            put_reference(s, m);
        }
        put_u8(s, 0);
        for digest in [&self.checker, &self.policy] {
            put_count(s, VERSION.len());
            s.put(VERSION);
            s.put(digest);
        }
        emit_limits(s, &self.limits);
        put_u8(s, 0);
        s.put(&self.session);
        s.put(&self.local);
        Ok(())
    }
}
#[derive(Debug)]
pub struct ExactAnswer {
    pub request: Encoded,
    pub map: Option<Encoded>,
    pub result: Encoded,
    pub outcome: LiteralOutcome,
    pub observations: Limits,
}
fn observations(a: &Account) -> Limits {
    let mut l = *a.limits();
    l.work = a.spent(CounterId::Work);
    l.read = a.spent(CounterId::Read);
    l.compare = a.spent(CounterId::Compare);
    l.output = a.spent(CounterId::Output);
    l.hashed = a.spent(CounterId::Hashed);
    l.allowance = a.spent(CounterId::Allowance);
    l.live = a.live_peak();
    l.candidates = a.spent(CounterId::Candidates);
    l
}
fn finish_result(
    request: Key,
    map: Option<Key>,
    outcome: LiteralOutcome,
    a: &mut Account,
) -> Result<(Encoded, Limits), CompositionError> {
    let evidence = if outcome == LiteralOutcome::Matches {
        map
    } else {
        None
    };
    let n = wire::HEADER_BYTES + 34 + 1 + 2 + 8 + usize::from(evidence.is_some()) * 34 + 88;
    let mut r = Region::allocate(a, Event::ExactResultReserve, n)?;
    let result = (|| {
        a.charge(
            Event::ExactResultWrite,
            Debit {
                work: 19 + u64::from(evidence.is_some()),
                output: n as u64,
                ..Debit::NONE
            },
        )?;
        a.charge(
            Event::ExactResultHash,
            Debit {
                work: 1,
                hashed: n as u64,
                ..Debit::NONE
            },
        )?;
        let observed = observations(a);
        let (tag, reason) = match outcome {
            LiteralOutcome::Matches => (0, 0_u16),
            LiteralOutcome::DoesNotMatchGivenMap(_) => (1, 1),
            LiteralOutcome::NotEstablished { reason } => (4, reason),
        };
        r.append(&wire::header(Domain::QueryResult));
        put_reference(&mut r, request);
        put_u8(&mut r, tag);
        r.append(&reason.to_le_bytes());
        put_count(&mut r, usize::from(evidence.is_some()));
        if let Some(m) = evidence {
            put_reference(&mut r, m);
        }
        emit_limits(&mut r, &observed);
        Ok(observed)
    })();
    match result {
        Ok(observed) => Ok((
            Encoded::from_authorized_region(r, Domain::QueryResult),
            observed,
        )),
        Err(e) => {
            r.release(a);
            Err(e)
        }
    }
}
/// Borrowed indexes are reserved on the active account for the operation, including owners created
/// under another account. Each original owner is released through its creator account. The caller
/// retains complete context bytes for later replay; B2 owns consumed-certificate availability.
pub fn query(
    x: &ExactIndex,
    expected_x: &[u8],
    y: &ExactIndex,
    expected_y: &[u8],
    query: ExactQuery,
    map: Option<&ExactMap>,
    context: QueryContext<'_>,
    a: &mut Account,
) -> Result<Charged<ExactAnswer>, CompositionError> {
    let map_held = map
        .map(|m| map_input_footprint(m, a))
        .transpose()?
        .unwrap_or(0);
    let retained = x
        .held
        .checked_add(y.held)
        .ok_or(CompositionError::SnapshotClosure)?
        .checked_add(expected_x.len() as u64)
        .ok_or(CompositionError::SnapshotClosure)?
        .checked_add(expected_y.len() as u64)
        .ok_or(CompositionError::SnapshotClosure)?
        .checked_add(context.session.len() as u64)
        .ok_or(CompositionError::SnapshotClosure)?
        .checked_add(context.local.len() as u64)
        .and_then(|n| n.checked_add(map_held))
        .ok_or(CompositionError::SnapshotClosure)?;
    a.reserve(Event::ExactInputRetain, retained)?;
    let result = b1b::owned(a, |a| {
        x.require(expected_x, a)?;
        y.require(expected_y, a)?;
        consistent_subjects(x, y, a)?;
        let outcome = match query {
            ExactQuery::ExactContentEqual => {
                if map.is_some() {
                    return Err(CompositionError::MapKindMismatch);
                }
                if wire::same_bytes(a, Event::ExactMapCompare, x.bytes(), y.bytes())? {
                    LiteralOutcome::Matches
                } else {
                    LiteralOutcome::DoesNotMatchGivenMap(MapMismatch::LiteralContent)
                }
            }
            _ => {
                let m = map.ok_or(CompositionError::MapKindMismatch)?;
                let kind = if query == ExactQuery::ContainsGivenMap {
                    MapKind::Containment
                } else {
                    MapKind::PresentationBijection
                };
                if m.kind != kind {
                    return Err(CompositionError::MapKindMismatch);
                }
                // The outer reservation already retains the full map and both indexes here.
                let checked = check_map_inner(x, y, m, a)?;
                if query == ExactQuery::LogicalEquivalence {
                    LiteralOutcome::NotEstablished {
                        reason: if checked == LiteralOutcome::Matches {
                            3
                        } else {
                            1
                        },
                    }
                } else {
                    checked
                }
            }
        };
        let encoded_map = map.map(|m| encode_map(m, a)).transpose()?;
        let mut checker = wire::Sha256::new();
        a.charge(
            Event::ExactContextHash,
            Debit {
                work: 1,
                read: CHECKER_DESCRIPTOR.len() as u64 + 32,
                hashed: CHECKER_DESCRIPTOR.len() as u64 + 32,
                ..Debit::NONE
            },
        )?;
        checker.update(CHECKER_DESCRIPTOR);
        checker.update(a.event_registry());
        let policy = wire::hash_input(a, Event::ExactContextHash, POLICY_DESCRIPTOR)?;
        let session = wire::hash_input(a, Event::ExactContextHash, context.session)?;
        let local = wire::hash_input(a, Event::ExactContextHash, context.local)?;
        let limits = *a.limits();
        let request = wire::encode_object(
            a,
            Domain::Request,
            &Request {
                query,
                x: x.key(),
                y: y.key(),
                map: encoded_map.as_ref().map(Encoded::key),
                checker: checker.finish(),
                policy,
                limits,
                session,
                local,
            },
        )?;
        a.reserve(Event::ExactAnswerReserve, size_of::<ExactAnswer>() as u64)?;
        a.charge(
            Event::ExactAnswerWrite,
            Debit {
                work: 1,
                output: size_of::<ExactAnswer>() as u64,
                ..Debit::NONE
            },
        )?;
        let (result, observations) = finish_result(
            request.key(),
            encoded_map.as_ref().map(Encoded::key),
            outcome,
            a,
        )?;
        Ok(ExactAnswer {
            request,
            map: encoded_map,
            result,
            outcome,
            observations,
        })
    });
    a.release(retained);
    result
}

#[derive(Debug)]
pub enum Discovery {
    Unique(Charged<ExactMap>),
    Absent,
    Ambiguous,
    NotEstablished,
}
fn copy_map(m: &ExactMap, a: &mut Account) -> Result<ExactMap, CompositionError> {
    let mut all = b1b::vector(a, Event::ExactMapReserve, 4)?;
    for v in groups(m) {
        let mut out = b1b::vector(a, Event::ExactMapReserve, v.len())?;
        for &n in v {
            b1b::read(a, Event::ExactMapRead, 4)?;
            b1b::push(a, Event::ExactMapWrite, &mut out, n)?;
        }
        b1b::push(a, Event::ExactMapWrite, &mut all, out)?;
    }
    let mut i = all.into_iter();
    a.reserve(Event::ExactMapReserve, size_of::<ExactMap>() as u64)?;
    a.charge(
        Event::ExactMapWrite,
        Debit {
            work: 1,
            output: size_of::<ExactMap>() as u64,
            ..Debit::NONE
        },
    )?;
    Ok(ExactMap {
        offered: m.offered,
        requested: m.requested,
        universes: i.next().expect("four"),
        sorts: i.next().expect("four"),
        operations: i.next().expect("four"),
        laws: i.next().expect("four"),
        kind: m.kind,
    })
}
/// Complete lexicographic mixed-radix enumeration, counting rejected proposals too. Stops at two
/// valid maps; otherwise only exhaustion grants Unique/Absent. A resource denial is retained on the
/// account and becomes NotEstablished, never an absence or a permission to use the first map.
pub fn discover(
    x: &ExactIndex,
    y: &ExactIndex,
    kind: MapKind,
    a: &mut Account,
) -> Result<Discovery, CompositionError> {
    let held = x.held.saturating_add(y.held);
    match a.reserve(Event::ExactIndexRetain, held) {
        Ok(()) => (),
        Err(_) => return Ok(Discovery::NotEstablished),
    }
    let result = discover_inner(x, y, kind, a);
    a.release(held);
    result
}
fn discover_inner(
    x: &ExactIndex,
    y: &ExactIndex,
    kind: MapKind,
    a: &mut Account,
) -> Result<Discovery, CompositionError> {
    match b1b::read(a, Event::ExactIndexRead, 2 * size_of::<Structure>()) {
        Ok(()) => (),
        Err(CompositionError::Resource(_)) => return Ok(Discovery::NotEstablished),
        Err(e) => return Err(e),
    }
    match consistent_subjects(x, y, a) {
        Ok(()) => (),
        Err(CompositionError::Resource(_)) => return Ok(Discovery::NotEstablished),
        Err(e) => return Err(e),
    }
    let nx = populations(x.content());
    let ny = populations(y.content());
    for p in 0..4 {
        if ny[p] > nx[p] || (kind == MapKind::PresentationBijection && ny[p] != nx[p]) {
            return Ok(Discovery::Absent);
        }
    }
    let scratch = b1b::owned(a, |a| {
        let mut all = b1b::vector(a, Event::ExactMapReserve, 4)?;
        for n in ny {
            let mut v = b1b::vector(a, Event::ExactMapReserve, n)?;
            for _ in 0..n {
                b1b::push(a, Event::ExactMapWrite, &mut v, 0)?;
            }
            b1b::push(a, Event::ExactMapWrite, &mut all, v)?;
        }
        let mut i = all.into_iter();
        a.reserve(Event::ExactMapReserve, size_of::<ExactMap>() as u64)?;
        a.charge(
            Event::ExactMapWrite,
            Debit {
                work: 1,
                output: size_of::<ExactMap>() as u64,
                ..Debit::NONE
            },
        )?;
        Ok(ExactMap {
            offered: x.key(),
            requested: y.key(),
            universes: i.next().expect("four"),
            sorts: i.next().expect("four"),
            operations: i.next().expect("four"),
            laws: i.next().expect("four"),
            kind,
        })
    });
    let scratch = match scratch {
        Ok(s) => s,
        Err(CompositionError::Resource(_)) => return Ok(Discovery::NotEstablished),
        Err(e) => return Err(e),
    };
    let (mut m, reservation) = scratch.into_parts();
    let mut found: Option<Charged<ExactMap>> = None;
    let mut states = 0_u64;
    let result = (|| {
        loop {
            states = states.saturating_add(1);
            a.charge_shaped(
                Event::ExactCandidate,
                Debit {
                    work: 1,
                    candidates: 1,
                    ..Debit::NONE
                },
                &[(CounterId::SearchStates, states)],
            )?;
            let valid = match check_map(x, y, &m, a) {
                Ok(LiteralOutcome::Matches) => true,
                Ok(_) | Err(CompositionError::NonInjectiveMap { .. }) => false,
                Err(e) => return Err(e),
            };
            if valid {
                if found.is_some() {
                    return Ok(Discovery::Ambiguous);
                }
                found = Some(b1b::owned(a, |a| copy_map(&m, a))?);
            }
            let mut advanced = false;
            let mut g = [
                &mut m.universes,
                &mut m.sorts,
                &mut m.operations,
                &mut m.laws,
            ];
            'carry: for p in (0..4).rev() {
                for value in g[p].iter_mut().rev() {
                    a.charge(
                        Event::ExactAdvance,
                        Debit {
                            work: 1,
                            read: 4,
                            output: 4,
                            ..Debit::NONE
                        },
                    )?;
                    if (*value as usize) + 1 < nx[p] {
                        *value += 1;
                        advanced = true;
                        break 'carry;
                    }
                    *value = 0;
                }
            }
            if !advanced {
                return Ok(match found.take() {
                    Some(m) => Discovery::Unique(m),
                    None => Discovery::Absent,
                });
            }
        }
    })();
    drop(m);
    reservation.release(a);
    if let Some(f) = found {
        f.release(a);
    }
    match result {
        Err(CompositionError::Resource(_)) => Ok(Discovery::NotEstablished),
        other => other,
    }
}
