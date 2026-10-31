//! SOURCE: P4Q/P4C public declaration, dependency, constituent and unsupported queries, version 1
//! (PA-4). These answers confer no import/admission proof, model or publication.
//!
//! A query session binds one retained P-A corpus, its complete census and a fresh G3 source
//! admission of the retained raw bytes. Every answer carries the session key: the corpus locator,
//! the persisted P-A and G3 limits, the census row count and a per-process receiver serial. An
//! answer is accepted only by the session that produced it. Names are typed source-name table
//! indices resolved from complete tagged-name frames; no display-name text is rendered or searched.
//! Constituents (P4C) are copied from checked cores: a fresh g3::import of the same retained bytes
//! (replay::checked_cores), bound to this session's corpus and G3 limits; any declaration other
//! than the two selected classes answers NotSelectedCore. Each query has its own node/edge visit
//! counters bounded by the persisted query_nodes and dependency_edges limits; there is no cache.
//! The shared selection helpers below also back replay::fixed_probes, with unchanged charges.
use super::{
    CensusRow, CorpusLocator, FieldObservation, PaCensus, PaError, PaLimits, RetainedDeclaration,
    RetainedDeclarationKind, RetainedPaCorpus, WireLine, dependencies, replay::CheckedCores,
};
use crate::g3::{
    G3Limits,
    census::{Category, Disposition, RowKey},
    source::{self, CheckedSource, CtorRec, DeclRec, RecRec, Span, TypeRec},
    translate::{HelperPath, LawEvidence, OperationSlot},
};
use master_graph_types::composition::{
    DeclarationReceipt, Key,
    meter::{Account, Debit, Event, ExternalBound},
};
use std::mem::size_of;
use std::sync::atomic::{AtomicU64, Ordering};

pub const VERSION: u64 = 1;
pub const MAGIC: &[u8; 8] = b"LOOMPQ1\n";

// ---------------------------------------------------------------------------------------------
// SOURCE: Shared selection meaning, moved verbatim from P3R replay.rs (charges unchanged).
pub(super) fn add(x: u64, y: u64) -> Result<u64, PaError> {
    x.checked_add(y).ok_or(PaError::Overflow)
}
pub(super) struct Visits {
    nodes: u64,
    edges: u64,
}
impl Visits {
    pub(super) fn new() -> Self {
        Self { nodes: 0, edges: 0 }
    }
    pub(super) fn nodes(&self) -> u64 {
        self.nodes
    }
    pub(super) fn edges(&self) -> u64 {
        self.edges
    }
    pub(super) fn read(
        &mut self,
        width: u64,
        r: &RetainedPaCorpus,
        a: &mut Account,
    ) -> Result<(), PaError> {
        let n = add(self.nodes, 1)?;
        a.charge_external(
            Event::PaQueryRead,
            Debit {
                work: 8,
                read: add(
                    width,
                    (size_of::<super::PaLimits>() + size_of::<Visits>()) as u64,
                )?,
                compare: add(width, 16)?,
                output: add(width.checked_mul(2).ok_or(PaError::Overflow)?, 64)?,
                ..Debit::NONE
            },
            &[(ExternalBound::PaQueryNodes, n, r.limits().query_nodes)],
        )?;
        self.nodes = n;
        Ok(())
    }
    pub(super) fn edge(&mut self, r: &RetainedPaCorpus, a: &mut Account) -> Result<(), PaError> {
        let n = add(self.edges, 1)?;
        a.charge_external(
            Event::PaQueryRead,
            Debit {
                work: 4,
                read: 48,
                output: 64,
                ..Debit::NONE
            },
            &[(
                ExternalBound::PaDependencyEdges,
                n,
                r.limits().dependency_edges,
            )],
        )?;
        self.edges = n;
        Ok(())
    }
}
pub(super) fn retained_declaration<'a>(
    r: &'a RetainedPaCorpus,
    name: u32,
    v: &mut Visits,
    a: &mut Account,
) -> Result<&'a RetainedDeclaration, PaError> {
    let mut lo = 0;
    let mut hi = r.declarations().len();
    while lo < hi {
        v.read(size_of::<RetainedDeclaration>() as u64, r, a)?;
        let mid = lo + (hi - lo) / 2;
        let d = &r.declarations()[mid];
        match d.name.cmp(&name) {
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
            std::cmp::Ordering::Equal => return Ok(d),
        }
    }
    Err(PaError::RetentionInvariant)
}
pub(super) fn declaration_record<'a>(
    r: &'a RetainedPaCorpus,
    d: &RetainedDeclaration,
    v: &mut Visits,
    a: &mut Account,
) -> Result<&'a [u8], PaError> {
    v.read(
        (size_of::<WireLine>() + size_of::<RetainedDeclaration>()) as u64,
        r,
        a,
    )?;
    let i = d
        .wire_line
        .checked_sub(1)
        .ok_or(PaError::RetentionInvariant)? as usize;
    let w = r.wire_lines().get(i).ok_or(PaError::RetentionInvariant)?;
    let end = (w.start as usize)
        .checked_add(w.len as usize)
        .ok_or(PaError::Overflow)?;
    r.raw_bytes()
        .get(w.start as usize..end)
        .ok_or(PaError::RetentionInvariant)
}
/// SOURCE: One selected retained declaration or one census row index.
pub(super) enum Item<'a> {
    Declaration(&'a RetainedDeclaration),
    Absence(usize),
}
/// SOURCE: The four shared selections: one typed source name, one wire block, the G3 profile's
/// outside-closure dependencies (census order) and every explicit census absence.
#[derive(Clone, Copy)]
pub(super) enum Selection {
    Name(u32),
    Block(u32),
    ProfileDependencies,
    Absence,
}
pub(super) fn select<'a>(
    r: &'a RetainedPaCorpus,
    c: &'a PaCensus,
    selection: Selection,
    v: &mut Visits,
    a: &mut Account,
    mut emit: impl FnMut(Item<'a>, &mut Visits, &mut Account) -> Result<(), PaError>,
) -> Result<(), PaError> {
    if matches!(
        selection,
        Selection::ProfileDependencies | Selection::Absence
    ) {
        for (i, row) in c.rows().iter().enumerate() {
            v.read(size_of::<CensusRow>() as u64, r, a)?;
            match selection {
                Selection::ProfileDependencies => {
                    if let RowKey::Declaration {
                        category: Category::Dependency,
                        name,
                    } = row.key
                    {
                        v.edge(r, a)?;
                        emit(
                            Item::Declaration(retained_declaration(r, name, v, a)?),
                            v,
                            a,
                        )?;
                    }
                }
                Selection::Absence => {
                    if matches!(row.observation, FieldObservation::Absent(_)) {
                        emit(Item::Absence(i), v, a)?;
                    }
                }
                _ => return Err(PaError::RetentionInvariant),
            }
        }
    } else {
        for d in r.declarations() {
            v.read(size_of::<RetainedDeclaration>() as u64, r, a)?;
            let keep = match selection {
                Selection::Name(name) => d.name == name,
                Selection::Block(block) => d.block == block,
                _ => false,
            };
            if keep {
                emit(Item::Declaration(d), v, a)?;
            }
        }
    }
    Ok(())
}
pub(super) fn kind_tag(k: RetainedDeclarationKind) -> u64 {
    match k {
        RetainedDeclarationKind::Axiom => 0,
        RetainedDeclarationKind::Definition => 1,
        RetainedDeclarationKind::Theorem => 2,
        RetainedDeclarationKind::Opaque => 3,
        RetainedDeclarationKind::Quotient => 4,
        RetainedDeclarationKind::Inductive => 5,
        RetainedDeclarationKind::Constructor => 6,
        RetainedDeclarationKind::Recursor => 7,
    }
}

// ---------------------------------------------------------------------------------------------
// SOURCE: Public P4Q session, answers and explicit unsupported responses.

/// SOURCE: The receiver binding every answer carries; compared in full, never by digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionKey {
    pub corpus: CorpusLocator,
    pub limits: PaLimits,
    pub g3_limits: G3Limits,
    pub census_rows: u64,
    pub receiver: u64,
}

/// SOURCE: Explicit query responses that are neither an answer nor a failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsupported {
    /// A numeric name segment: the source name index has no public numeric-segment lookup.
    NumericNameSegment,
    /// The complete name exists in the source table but no declaration of it was exported.
    NotDeclared,
    /// The complete name is not in the source table.
    NotInSource,
    /// The declaration is not one of the two selected G3 classes (Semigroup, Monoid): it has no
    /// checked core, and none is fabricated.
    NotSelectedCore,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameLookup {
    Found(u32),
    Unsupported(Unsupported),
}

/// SOURCE: The complete typed kernel record of the declaration, copied from the admitted source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KernelRecord {
    Declaration(DeclRec),
    Type(TypeRec),
    Constructor(CtorRec),
    Recursor(RecRec),
}

/// SOURCE: A complete declaration answer: identity, wire placement, levels, type, body, kernel
/// record and group span, under the producing session's key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeclarationAnswer {
    pub key: SessionKey,
    pub name: u32,
    pub kind: RetainedDeclarationKind,
    pub wire_line: u32,
    pub record: WireLine,
    pub block: u32,
    pub member: u32,
    /// Source children span of universe level-parameter names.
    pub level_params: Span,
    pub ty: u32,
    /// Definition/theorem/opaque value expression; None for kinds without a body.
    pub value: Option<u32>,
    pub kernel: KernelRecord,
    /// Source children span of the declared group (`all`); empty for a constructor.
    pub group: Span,
}

/// SOURCE: Direct dependencies from type/body/rules/projection targets, and distinct group edges.
#[must_use = "release query output to its owning aggregate account"]
#[derive(Debug, PartialEq, Eq)]
pub struct DependencyAnswer {
    pub key: SessionKey,
    pub root: u32,
    /// Sorted, distinct constant names referenced by the type, value, recursor rules and
    /// projection targets.
    pub direct: Vec<u32>,
    /// Sorted, distinct declared-group names (all/types/constructors/recursors/inductive).
    pub group: Vec<u32>,
    pub nodes: u64,
    pub edges: u64,
    grant: u64,
}
impl DependencyAnswer {
    pub fn release(self, a: &mut Account) {
        let g = self.grant;
        drop(self);
        a.release(g);
    }
}

/// SOURCE: The complete bounded closure over direct dependencies, or a refusal; never truncated.
#[must_use = "release query output to its owning aggregate account"]
#[derive(Debug, PartialEq, Eq)]
pub struct ClosureAnswer {
    pub key: SessionKey,
    pub root: u32,
    /// Sorted declared names reached, the root included.
    pub declared: Vec<u32>,
    /// Sorted referenced names with no declaration in this source.
    pub external: Vec<u32>,
    pub nodes: u64,
    pub edges: u64,
    grant: u64,
}
impl ClosureAnswer {
    pub fn release(self, a: &mut Account) {
        let g = self.grant;
        drop(self);
        a.release(g);
    }
}

/// SOURCE: Every unsupported census row of the declaration, in census order: its declaration
/// metadata rows that are not Present and, for a selected class, its RetainedUnsupported
/// constructor-field rows (Monoid's toNPow, npow_zero and npow_succ).
#[must_use = "release query output to its owning aggregate account"]
#[derive(Debug, PartialEq, Eq)]
pub struct UnsupportedAnswer {
    pub key: SessionKey,
    pub name: u32,
    pub rows: Vec<CensusRow>,
    grant: u64,
}
impl UnsupportedAnswer {
    pub fn release(self, a: &mut Account) {
        let g = self.grant;
        drop(self);
        a.release(g);
    }
}

/// SOURCE: The checked constituents of one selected class, copied from a fresh checked G3
/// extraction: the structure, declaration and its receipt, every template key (sort, operations,
/// laws in slot order), the derived telescope evidence (class, field count, operation slots with
/// receiver dictionary/field and arity, law fields with variable counts) and the extraction's
/// complete checked helper paths. It is not a model, an admission, or a published structure.
#[must_use = "release query output to its owning aggregate account"]
#[derive(Debug, PartialEq, Eq)]
pub struct CoreConstituents {
    pub key: SessionKey,
    pub name: u32,
    /// G3 output index: 0 is Semigroup (SG), 1 is Monoid (MON).
    pub output: u8,
    pub structure: Key,
    pub declaration: Key,
    pub declaration_receipt: DeclarationReceipt,
    pub templates: Vec<Key>,
    pub class: u32,
    pub fields: u64,
    pub operations: Vec<OperationSlot>,
    pub laws: Vec<LawEvidence>,
    pub paths: Vec<HelperPath>,
    grant: u64,
}

/// SOURCE: A checked core answer, or the explicit response for a declaration that is not one of
/// the two selected G3 classes. No constituent is fabricated for any other declaration.
#[must_use = "release query output to its owning aggregate account"]
#[derive(Debug, PartialEq, Eq)]
pub enum ConstituentAnswer {
    Core(CoreConstituents),
    Unsupported(Unsupported),
}
impl ConstituentAnswer {
    pub fn release(self, a: &mut Account) {
        match self {
            Self::Core(c) => {
                let g = c.grant;
                drop(c);
                a.release(g);
            }
            Self::Unsupported(_) => {}
        }
    }
}

/// SOURCE: Canonical encoded query output, bounded by query_output_bytes.
#[must_use = "release query output to its owning aggregate account"]
#[derive(Debug, PartialEq, Eq)]
pub struct QueryBytes {
    bytes: Vec<u8>,
    grant: u64,
}
impl QueryBytes {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn release(self, a: &mut Account) {
        let g = self.grant;
        drop(self);
        a.release(g);
    }
}

/// SOURCE: Every retained declaration of one wire block, in retained order.
#[must_use = "release query output to its owning aggregate account"]
#[derive(Debug, PartialEq, Eq)]
pub struct GroupAnswer {
    pub key: SessionKey,
    pub block: u32,
    pub names: Vec<u32>,
    grant: u64,
}
impl GroupAnswer {
    pub fn release(self, a: &mut Account) {
        let g = self.grant;
        drop(self);
        a.release(g);
    }
}

// SOURCE: VERSION, 4 locator digest words, 2 locator counts, 13 P-A limits, 20 G3 limits,
// census rows, receiver and 13 declaration words.
const ENCODED_WORDS: usize = 1 + 4 + 2 + 13 + 20 + 2 + 13;
// SOURCE: The same layout as written: the 4 digest words are the digest's own 32 bytes, so the
// encoder emits 2 byte slices (MAGIC, digest) and 51 scalar words; 8 + 32 + 8 * 51 = 448.
const ENCODED_SLICES: usize = 2;
const ENCODED_SCALARS: usize = ENCODED_WORDS - 4;

static RECEIVERS: AtomicU64 = AtomicU64::new(1);

// SOURCE: Fixed logical session frame; not a physical compiler-stack qualification.
const SESSION: u64 = (size_of::<QuerySession<'static>>()
    + size_of::<CheckedSource<'static>>()
    + 4 * size_of::<KernelRecord>()
    + 4 * size_of::<RetainedDeclaration>()
    + size_of::<DeclarationAnswer>()
    + size_of::<[u64; ENCODED_WORDS]>()
    // SOURCE: Entry-only descriptors and moved-from/result regions, before policy access.
    + size_of::<SessionKey>()
    + size_of::<Result<QuerySession<'static>, PaError>>()
    + size_of::<CorpusLocator>()
    + size_of::<&[u8]>()
    + size_of::<&[CensusRow]>()
    + size_of::<Debit>()
    + 3 * size_of::<u64>()
    + 2 * size_of::<&RetainedPaCorpus>()) as u64;

#[must_use = "close the session through its owning aggregate account"]
#[derive(Debug)]
pub struct QuerySession<'s> {
    retained: &'s RetainedPaCorpus,
    census: &'s PaCensus,
    source: CheckedSource<'s>,
    key: SessionKey,
}

/// SOURCE: Opens a read-only session: equal persisted limits, then a fresh source admission.
pub fn open_session<'s>(
    r: &'s RetainedPaCorpus,
    c: &'s PaCensus,
    a: &mut Account,
) -> Result<QuerySession<'s>, PaError> {
    a.reserve(Event::PaSessionBorrow, SESSION)?;
    let opened = (|| {
        // SOURCE: P23-F01. Reserve pays storage only. Before any policy read/comparison,
        // fund the whole local entry, including successful descriptor moves and writes.
        // ACCOUNT.md derives this conservative debit; source::admit pays its own body.
        let policy = (size_of::<PaLimits>() + size_of::<G3Limits>()) as u64;
        a.charge(
            Event::PaQueryRead,
            Debit {
                work: 47,
                read: 3 * policy
                    + (size_of::<Vec<u8>>()
                        + size_of::<Vec<CensusRow>>()
                        + size_of::<CorpusLocator>()
                        + size_of::<CheckedSource<'static>>()
                        + size_of::<SessionKey>()
                        + size_of::<QuerySession<'static>>()
                        + 2 * size_of::<&RetainedPaCorpus>()
                        + size_of::<u64>()) as u64,
                compare: 2 * policy,
                output: (size_of::<&[u8]>()
                    + size_of::<&[CensusRow]>()
                    + size_of::<CorpusLocator>()
                    + size_of::<CheckedSource<'static>>()
                    + size_of::<SessionKey>()
                    + size_of::<QuerySession<'static>>()
                    + size_of::<Result<QuerySession<'static>, PaError>>()
                    + size_of::<u64>()) as u64,
                ..Debit::NONE
            },
        )?;
        if c.limits != *r.limits() || c.g3_limits != *r.g3_limits() {
            return Err(PaError::Context);
        }
        let source = source::admit(r.raw_bytes(), r.g3_limits(), a)?;
        let receiver = RECEIVERS.fetch_add(1, Ordering::Relaxed);
        Ok(QuerySession {
            retained: r,
            census: c,
            source,
            key: SessionKey {
                corpus: r.locator(),
                limits: *r.limits(),
                g3_limits: *r.g3_limits(),
                census_rows: c.rows().len() as u64,
                receiver,
            },
        })
    })();
    if opened.is_err() {
        a.release(SESSION);
    }
    opened
}

fn exact<T>(n: usize, a: &mut Account) -> Result<(Vec<T>, u64), PaError> {
    let bytes = (n as u64)
        .checked_mul(size_of::<T>() as u64)
        .ok_or(PaError::Overflow)?;
    a.reserve(Event::PaQueryWrite, bytes)?;
    if let Err(e) = a.charge(
        Event::PaQueryWrite,
        Debit {
            work: 2,
            output: size_of::<Vec<T>>() as u64,
            ..Debit::NONE
        },
    ) {
        a.release(bytes);
        return Err(e.into());
    }
    let mut v = Vec::new();
    if v.try_reserve_exact(n).is_err() {
        a.release(bytes);
        return Err(PaError::AllocationFailed { bytes });
    }
    if v.capacity() != n {
        drop(v);
        a.release(bytes);
        return Err(PaError::RetentionInvariant);
    }
    Ok((v, bytes))
}

/// SOURCE: An exact copy of a checked slice into a priced buffer: the source read, the destination
/// write and the length framing, charged before the copy.
fn copied<T: Copy>(src: &[T], a: &mut Account) -> Result<(Vec<T>, u64), PaError> {
    let n = (src.len() as u64)
        .checked_mul(size_of::<T>() as u64)
        .ok_or(PaError::Overflow)?;
    let output = add(n, size_of::<usize>() as u64)?;
    let (mut v, grant) = exact::<T>(src.len(), a)?;
    if let Err(e) = a.charge(
        Event::PaQueryWrite,
        Debit {
            work: 1,
            read: n,
            output,
            ..Debit::NONE
        },
    ) {
        drop(v);
        a.release(grant);
        return Err(e.into());
    }
    v.extend_from_slice(src);
    Ok((v, grant))
}

impl<'s> QuerySession<'s> {
    pub fn key(&self) -> SessionKey {
        self.key
    }
    pub fn close(self, a: &mut Account) {
        let Self { source, .. } = self;
        source.release(a);
        a.release(SESSION);
    }

    /// SOURCE: Full key comparison, charged before it; a foreign receiver/source/limit refuses.
    pub fn accepts(&self, key: &SessionKey, a: &mut Account) -> Result<(), PaError> {
        let n = 2 * size_of::<SessionKey>() as u64;
        a.charge(
            Event::PaQueryRead,
            Debit {
                work: 1,
                read: n,
                compare: n,
                ..Debit::NONE
            },
        )?;
        if *key == self.key {
            Ok(())
        } else {
            Err(PaError::Context)
        }
    }

    /// SOURCE: Resolves a complete typed-name frame (u64 count, then tag0/u64 length/UTF8 or
    /// tag1/u64 numeral) through the source's structured-name index. Text is never rendered.
    pub fn resolve(&self, frame: &[u8], a: &mut Account) -> Result<NameLookup, PaError> {
        super::format::validate_query_name(frame, &self.key.limits, a)?;
        let word = |at: usize| -> Result<u64, PaError> {
            Ok(u64::from_le_bytes(
                frame
                    .get(at..at + 8)
                    .ok_or(PaError::Truncated)?
                    .try_into()
                    .map_err(|_| PaError::Truncated)?,
            ))
        };
        let count = word(0)?;
        let mut at = 8usize;
        let mut name = 0u32;
        for _ in 0..count {
            let t = *frame.get(at).ok_or(PaError::Truncated)?;
            at += 1;
            match t {
                0 => {
                    let n = usize::try_from(word(at)?).map_err(|_| PaError::Overflow)?;
                    at += 8;
                    let end = at.checked_add(n).ok_or(PaError::Overflow)?;
                    let text = frame.get(at..end).ok_or(PaError::Truncated)?;
                    at = end;
                    match self.source.find_str(a, name, text)? {
                        Some(child) => name = child,
                        None => return Ok(NameLookup::Unsupported(Unsupported::NotInSource)),
                    }
                }
                1 => return Ok(NameLookup::Unsupported(Unsupported::NumericNameSegment)),
                _ => return Err(PaError::Tag),
            }
        }
        if count == 0 {
            return Ok(NameLookup::Unsupported(Unsupported::NotInSource));
        }
        if self.is_declared(name, a)? {
            Ok(NameLookup::Found(name))
        } else {
            Ok(NameLookup::Unsupported(Unsupported::NotDeclared))
        }
    }

    /// SOURCE: Declared names are sorted by index; one charged probe per binary-search step.
    pub(super) fn is_declared(&self, name: u32, a: &mut Account) -> Result<bool, PaError> {
        let declared = self.source.declared();
        let (mut lo, mut hi) = (0, declared.len());
        while lo < hi {
            a.charge(
                Event::PaQueryRead,
                Debit {
                    work: 1,
                    read: 4,
                    compare: 8,
                    ..Debit::NONE
                },
            )?;
            let mid = lo + (hi - lo) / 2;
            match declared[mid].cmp(&name) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => return Ok(true),
            }
        }
        Ok(false)
    }

    /// SOURCE: An answer is reused only if its key is this receiver's and a fresh re-derivation of
    /// its name gives the identical complete value (index, kind, levels, spans, kernel record).
    fn admit_answer(&self, d: &DeclarationAnswer, a: &mut Account) -> Result<(), PaError> {
        self.accepts(&d.key, a)?;
        if !self.is_declared(d.name, a)? {
            return Err(PaError::Context);
        }
        let fresh = self.declaration(d.name, a)?;
        let n = 2 * size_of::<DeclarationAnswer>() as u64;
        a.charge(
            Event::PaQueryRead,
            Debit {
                work: 1,
                read: n,
                compare: n,
                ..Debit::NONE
            },
        )?;
        if fresh == *d {
            Ok(())
        } else {
            Err(PaError::Context)
        }
    }

    /// SOURCE: The complete declaration of a declared source name. Retained wire placement and
    /// the admitted kernel record must agree on name, kind and line, else RetentionInvariant.
    pub fn declaration(&self, name: u32, a: &mut Account) -> Result<DeclarationAnswer, PaError> {
        let mut v = Visits::new();
        self.declaration_with(name, &mut v, a)
    }

    pub(super) fn declaration_with(
        &self,
        name: u32,
        v: &mut Visits,
        a: &mut Account,
    ) -> Result<DeclarationAnswer, PaError> {
        let r = self.retained;
        let d = *retained_declaration(r, name, v, a)?;
        declaration_record(r, &d, v, a)?;
        let record = *r
            .wire_lines()
            .get((d.wire_line - 1) as usize)
            .ok_or(PaError::RetentionInvariant)?;
        let (index, kernel) = self.kernel(name, v, a)?;
        let line = *self
            .source
            .decl_lines()
            .get(index)
            .ok_or(PaError::RetentionInvariant)?;
        let (kind, level_params, ty, value, group) = match kernel {
            KernelRecord::Declaration(k) => match k {
                DeclRec::Axiom {
                    level_params, ty, ..
                } => (
                    RetainedDeclarationKind::Axiom,
                    level_params,
                    ty,
                    None,
                    Span::default(),
                ),
                DeclRec::Def {
                    level_params,
                    ty,
                    value,
                    all,
                    ..
                } => (
                    RetainedDeclarationKind::Definition,
                    level_params,
                    ty,
                    Some(value),
                    all,
                ),
                DeclRec::Thm {
                    level_params,
                    ty,
                    value,
                    all,
                    ..
                } => (
                    RetainedDeclarationKind::Theorem,
                    level_params,
                    ty,
                    Some(value),
                    all,
                ),
                DeclRec::Opaque {
                    level_params,
                    ty,
                    value,
                    all,
                    ..
                } => (
                    RetainedDeclarationKind::Opaque,
                    level_params,
                    ty,
                    Some(value),
                    all,
                ),
                DeclRec::Quot {
                    level_params, ty, ..
                } => (
                    RetainedDeclarationKind::Quotient,
                    level_params,
                    ty,
                    None,
                    Span::default(),
                ),
                DeclRec::Inductive { .. } => return Err(PaError::RetentionInvariant),
            },
            KernelRecord::Type(t) => (
                RetainedDeclarationKind::Inductive,
                t.level_params,
                t.ty,
                None,
                t.all,
            ),
            KernelRecord::Constructor(c) => (
                RetainedDeclarationKind::Constructor,
                c.level_params,
                c.ty,
                None,
                Span::default(),
            ),
            KernelRecord::Recursor(x) => (
                RetainedDeclarationKind::Recursor,
                x.level_params,
                x.ty,
                None,
                x.all,
            ),
        };
        a.charge(
            Event::PaQueryRead,
            Debit {
                work: 1,
                read: size_of::<DeclarationAnswer>() as u64,
                compare: 24,
                ..Debit::NONE
            },
        )?;
        if kind != d.kind || line != d.wire_line {
            return Err(PaError::RetentionInvariant);
        }
        Ok(DeclarationAnswer {
            key: self.key,
            name,
            kind,
            wire_line: d.wire_line,
            record,
            block: d.block,
            member: d.member,
            level_params,
            ty,
            value,
            kernel,
            group,
        })
    }

    /// SOURCE: Finds the admitted kernel record naming `name`, scanning the declaration table and
    /// each inductive block's type/constructor/recursor tables; one charged visit per record.
    fn kernel(
        &self,
        name: u32,
        v: &mut Visits,
        a: &mut Account,
    ) -> Result<(usize, KernelRecord), PaError> {
        let s = &self.source;
        let r = self.retained;
        let range = |sp: Span| sp.start as usize..(sp.start as usize + sp.len as usize);
        for (i, d) in s.decls().iter().enumerate() {
            v.read(size_of::<DeclRec>() as u64, r, a)?;
            match *d {
                DeclRec::Axiom { name: n, .. }
                | DeclRec::Def { name: n, .. }
                | DeclRec::Thm { name: n, .. }
                | DeclRec::Opaque { name: n, .. }
                | DeclRec::Quot { name: n, .. } => {
                    if n == name {
                        return Ok((i, KernelRecord::Declaration(*d)));
                    }
                }
                DeclRec::Inductive { types, ctors, recs } => {
                    for t in s
                        .types()
                        .get(range(types))
                        .ok_or(PaError::RetentionInvariant)?
                    {
                        v.read(size_of::<TypeRec>() as u64, r, a)?;
                        if t.name == name {
                            return Ok((i, KernelRecord::Type(*t)));
                        }
                    }
                    for c in s
                        .ctors()
                        .get(range(ctors))
                        .ok_or(PaError::RetentionInvariant)?
                    {
                        v.read(size_of::<CtorRec>() as u64, r, a)?;
                        if c.name == name {
                            return Ok((i, KernelRecord::Constructor(*c)));
                        }
                    }
                    for x in s
                        .recs()
                        .get(range(recs))
                        .ok_or(PaError::RetentionInvariant)?
                    {
                        v.read(size_of::<RecRec>() as u64, r, a)?;
                        if x.name == name {
                            return Ok((i, KernelRecord::Recursor(*x)));
                        }
                    }
                }
            }
        }
        Err(PaError::RetentionInvariant)
    }

    /// SOURCE: Direct dependencies and distinct group edges of a declaration this session produced.
    pub fn dependencies(
        &self,
        d: &DeclarationAnswer,
        a: &mut Account,
    ) -> Result<DependencyAnswer, PaError> {
        self.admit_answer(d, a)?;
        let mut v = Visits::new();
        let (direct, dg) = dependencies::direct_dependencies(self, d, &mut v, a)?;
        let groups = dependencies::declared_group_edges(self, d, &mut v, a);
        let (group, gg) = match groups {
            Ok(x) => x,
            Err(e) => {
                drop(direct);
                a.release(dg);
                return Err(e);
            }
        };
        Ok(DependencyAnswer {
            key: self.key,
            root: d.name,
            direct,
            group,
            nodes: v.nodes(),
            edges: v.edges(),
            grant: dg + gg,
        })
    }

    /// SOURCE: The complete visited closure over direct dependencies, cycle-safe; a bound refusal
    /// releases everything and returns no partial closure.
    pub fn closure(
        &self,
        d: &DeclarationAnswer,
        a: &mut Account,
    ) -> Result<ClosureAnswer, PaError> {
        self.admit_answer(d, a)?;
        let mut v = Visits::new();
        let (declared, external, grant) =
            dependencies::bounded_dependency_closure(self, d, &mut v, a)?;
        Ok(ClosureAnswer {
            key: self.key,
            root: d.name,
            declared,
            external,
            nodes: v.nodes(),
            edges: v.edges(),
            grant,
        })
    }

    /// SOURCE: Every census DeclarationMetadata row of the declaration that is not Present, and
    /// every RetainedUnsupported Field row it owns as a selected class.
    pub fn unsupported_fields(
        &self,
        d: &DeclarationAnswer,
        a: &mut Account,
    ) -> Result<UnsupportedAnswer, PaError> {
        self.admit_answer(d, a)?;
        let r = self.retained;
        let mut v = Visits::new();
        let keep = |row: &CensusRow| match row.key {
            RowKey::DeclarationMetadata { name, .. } => {
                name == d.name && !matches!(row.observation, FieldObservation::Present(_))
            }
            // SOURCE (g3/profile.rs CLASSES): a class's retained constructor fields.
            RowKey::Field { owner, .. } => {
                owner == d.name && row.disposition == Disposition::RetainedUnsupported
            }
            _ => false,
        };
        let mut n = 0usize;
        for row in self.census.rows() {
            v.read(size_of::<CensusRow>() as u64, r, a)?;
            n += usize::from(keep(row));
        }
        let (mut rows, grant) = exact::<CensusRow>(n, a)?;
        let filled = (|| -> Result<(), PaError> {
            for row in self.census.rows() {
                v.read(size_of::<CensusRow>() as u64, r, a)?;
                if keep(row) {
                    a.charge(
                        Event::PaQueryWrite,
                        Debit {
                            work: 1,
                            read: size_of::<CensusRow>() as u64,
                            output: (size_of::<CensusRow>() + size_of::<usize>()) as u64,
                            ..Debit::NONE
                        },
                    )?;
                    rows.push(*row);
                }
            }
            Ok(())
        })();
        if let Err(e) = filled {
            drop(rows);
            a.release(grant);
            return Err(e);
        }
        Ok(UnsupportedAnswer {
            key: self.key,
            name: d.name,
            rows,
            grant,
        })
    }

    /// SOURCE: The checked constituents of a selected class (Semigroup or Monoid), from checked
    /// cores imported from this session's retained corpus under its G3 limits. A foreign corpus or
    /// limit refuses (Context); any other declaration answers NotSelectedCore.
    pub fn constituents(
        &self,
        d: &DeclarationAnswer,
        cores: &CheckedCores,
        a: &mut Account,
    ) -> Result<ConstituentAnswer, PaError> {
        self.admit_answer(d, a)?;
        let n = 2 * (size_of::<CorpusLocator>() + size_of::<G3Limits>()) as u64;
        a.charge(
            Event::PaQueryRead,
            Debit {
                work: 1,
                read: n,
                compare: n,
                ..Debit::NONE
            },
        )?;
        if cores.corpus() != self.key.corpus || *cores.g3_limits() != self.key.g3_limits {
            return Err(PaError::Context);
        }
        let semi = self
            .source
            .find_path(a, &[b"Semigroup"])?
            .ok_or(PaError::RetentionInvariant)?;
        let monoid = self
            .source
            .find_path(a, &[b"Monoid"])?
            .ok_or(PaError::RetentionInvariant)?;
        // SOURCE: Two complete u32 name comparisons, both operands each.
        a.charge(
            Event::PaQueryRead,
            Debit {
                work: 1,
                read: 16,
                compare: 16,
                ..Debit::NONE
            },
        )?;
        let output = if d.name == semi {
            0
        } else if d.name == monoid {
            1
        } else {
            return Ok(ConstituentAnswer::Unsupported(Unsupported::NotSelectedCore));
        };
        let x = cores.checked().extraction();
        let e = x.evidence(output);
        let mut held = 0u64;
        let built = (|| -> Result<CoreConstituents, PaError> {
            let (templates, g) = copied(x.templates(output), a)?;
            held += g;
            let (operations, g) = copied(&e.operations, a)?;
            held += g;
            let (laws, g) = copied(&e.laws, a)?;
            held += g;
            let (paths, g) = copied(x.paths(), a)?;
            held += g;
            // SOURCE: The answer frame's reads (B400-R02): the session key and name copied, the
            // output index, the structure and declaration keys, the declaration receipt, and
            // the evidence class and field count; then the answer write.
            let read = size_of::<SessionKey>()
                + 4
                + size_of::<usize>()
                + 2 * size_of::<Key>()
                + size_of::<DeclarationReceipt>()
                + 12;
            a.charge(
                Event::PaQueryWrite,
                Debit {
                    work: 1,
                    read: read as u64,
                    output: size_of::<CoreConstituents>() as u64,
                    ..Debit::NONE
                },
            )?;
            Ok(CoreConstituents {
                key: self.key,
                name: d.name,
                output: output as u8,
                structure: x.structure(output).key(),
                declaration: x.declaration(output),
                declaration_receipt: x.declaration_receipt(output),
                templates,
                class: e.class,
                fields: e.fields,
                operations,
                laws,
                paths,
                grant: held,
            })
        })();
        if built.is_err() {
            a.release(held);
        }
        built.map(ConstituentAnswer::Core)
    }

    /// SOURCE: Every retained declaration of one wire block, in retained order (shared selection).
    pub fn wire_group(&self, block: u32, a: &mut Account) -> Result<GroupAnswer, PaError> {
        let (r, c) = (self.retained, self.census);
        let mut v = Visits::new();
        let mut n = 0usize;
        select(r, c, Selection::Block(block), &mut v, a, |_, _, _| {
            n += 1;
            Ok(())
        })?;
        let (mut names, grant) = exact::<u32>(n, a)?;
        let filled = select(r, c, Selection::Block(block), &mut v, a, |item, _, a| {
            if let Item::Declaration(d) = item {
                a.charge(
                    Event::PaQueryWrite,
                    Debit {
                        work: 1,
                        output: (4 + size_of::<usize>()) as u64,
                        ..Debit::NONE
                    },
                )?;
                names.push(d.name);
            }
            Ok(())
        });
        if let Err(e) = filled {
            drop(names);
            a.release(grant);
            return Err(e);
        }
        Ok(GroupAnswer {
            key: self.key,
            block,
            names,
            grant,
        })
    }

    /// SOURCE: Canonical encoding: MAGIC, version, the full session key words, then the complete
    /// declaration answer words. Bounded by query_output_bytes before allocation.
    pub fn encode_query_value(
        &self,
        d: &DeclarationAnswer,
        a: &mut Account,
    ) -> Result<QueryBytes, PaError> {
        self.admit_answer(d, a)?;
        let n = MAGIC.len() + 8 * ENCODED_WORDS;
        // SOURCE: The complete write ledger, all charged with the output-size bound before any
        // of it happens. The encoder writes only into the exactly reserved heap buffer:
        // ENCODED_SLICES byte slices (MAGIC, the 32-byte locator digest) and ENCODED_SCALARS
        // words, each word through one 8-byte little-endian temporary. Per word: an 8-byte
        // field read, an 8-byte temporary write and its 8-byte read. Per extend call: the source
        // bytes read, the heap bytes written (n in total), a length read/compare/write and a
        // capacity read. Per word, the word counter's read and write. C prices the encoder's
        // own complete comparisons, its three final length/capacity/count checks, both operands
        // each; as in G3 and P3R, a library call's internal bound, capacity, alignment and
        // pointer checks are not C events: the call's precharged O/R/W cover it, and the exact
        // reservation means no growth. No word array, digest temporary or key/limit copy is made.
        let usize_bytes = size_of::<usize>();
        let calls = ENCODED_SLICES + ENCODED_SCALARS;
        let read = MAGIC.len()
            + 32
            + 3 * 8 * ENCODED_SCALARS
            + 3 * usize_bytes * calls
            + usize_bytes * ENCODED_SCALARS
            + 6 * usize_bytes;
        let output =
            n + 8 * ENCODED_SCALARS + usize_bytes * calls + usize_bytes * (ENCODED_SCALARS + 1);
        a.charge_external(
            Event::PaQueryWrite,
            Debit {
                work: (3 * calls + ENCODED_SCALARS + 4) as u64,
                read: read as u64,
                compare: (6 * usize_bytes) as u64,
                output: output as u64,
                ..Debit::NONE
            },
            &[(
                ExternalBound::PaQueryOutputBytes,
                n as u64,
                self.key.limits.query_output_bytes,
            )],
        )?;
        let (mut bytes, grant) = exact::<u8>(n, a)?;
        let k = &d.key;
        let l = &k.limits;
        let g = &k.g3_limits;
        let mut words = 0usize;
        let mut put = |bytes: &mut Vec<u8>, w: u64| {
            bytes.extend_from_slice(&w.to_le_bytes());
            words += 1;
        };
        bytes.extend_from_slice(MAGIC);
        put(&mut bytes, VERSION);
        bytes.extend_from_slice(&k.corpus.sha256);
        put(&mut bytes, k.corpus.bytes);
        put(&mut bytes, k.corpus.declarations);
        // SOURCE: PaLimits::bounds() order.
        put(&mut bytes, l.manifest_bytes);
        put(&mut bytes, l.package_bytes);
        put(&mut bytes, l.members);
        put(&mut bytes, l.raw_bytes);
        put(&mut bytes, l.records);
        put(&mut bytes, l.index_entries);
        put(&mut bytes, l.census_rows);
        put(&mut bytes, l.name_bytes);
        put(&mut bytes, l.name_segments);
        put(&mut bytes, l.query_nodes);
        put(&mut bytes, l.dependency_edges);
        put(&mut bytes, l.query_output_bytes);
        put(&mut bytes, l.cache_bytes);
        put(&mut bytes, g.input_bytes);
        put(&mut bytes, g.line_bytes);
        put(&mut bytes, g.json_nesting);
        put(&mut bytes, g.table_entries);
        put(&mut bytes, g.declarations);
        put(&mut bytes, g.group_edges);
        put(&mut bytes, g.expression_depth);
        put(&mut bytes, g.delta_depth);
        put(&mut bytes, g.telescope_fields);
        put(&mut bytes, g.substitution_entries);
        put(&mut bytes, g.receiver_path);
        put(&mut bytes, g.generated_nodes);
        put(&mut bytes, g.generated_depth);
        put(&mut bytes, g.reduction_steps);
        put(&mut bytes, g.memo_entries);
        put(&mut bytes, g.memo_key_bytes);
        put(&mut bytes, g.memo_result_bytes);
        put(&mut bytes, g.dependency_edges);
        put(&mut bytes, g.receipt_rows);
        put(&mut bytes, g.receipt_bytes);
        put(&mut bytes, k.census_rows);
        put(&mut bytes, k.receiver);
        put(&mut bytes, d.name as u64);
        put(&mut bytes, kind_tag(d.kind));
        put(&mut bytes, d.wire_line as u64);
        put(&mut bytes, d.record.start as u64);
        put(&mut bytes, d.record.len as u64);
        put(&mut bytes, d.block as u64);
        put(&mut bytes, d.member as u64);
        put(&mut bytes, d.level_params.start as u64);
        put(&mut bytes, d.level_params.len as u64);
        put(&mut bytes, d.ty as u64);
        put(&mut bytes, d.value.map_or(0, |x| 1 + x as u64));
        put(&mut bytes, d.group.start as u64);
        put(&mut bytes, d.group.len as u64);
        if words != ENCODED_SCALARS || bytes.len() != n || bytes.capacity() != n {
            drop(bytes);
            a.release(grant);
            return Err(PaError::OutputLength);
        }
        Ok(QueryBytes { bytes, grant })
    }

    pub(super) fn source(&self) -> &CheckedSource<'s> {
        &self.source
    }
    pub(super) fn retained(&self) -> &'s RetainedPaCorpus {
        self.retained
    }
}
