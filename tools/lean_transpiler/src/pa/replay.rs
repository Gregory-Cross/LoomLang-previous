//! SOURCE: P3R fixed archival queries, version 1. These responses confer no import/admission proof.
//!
//! The canonical context is MAGIC, u64 version, u64 profile length and exact G3 profile bytes,
//! then u64 selection length, complete tagged-name bytes,
//! u64 census length and the complete PA census encoding (source locator, every policy and row).
//! It is followed by five frames in FixedProbe order: u64 tag/count/payload length and full values.
//! A declaration value is six u64 words (source name index, LF wire line, block, group member,
//! explicit kind, raw record length), then that complete original LF-terminated record.
//! Semigroup/Monoid select their exact structured source names. Dependencies returns every
//! G3-profile outside-closure dependency in census order. SourceGroup returns every Monoid wire
//! block member in retained index order. Absence returns all complete 80-byte Absent rows,
//! including explicit caller sidecars; no absent value is replaced by empty/false/unsupported.
//! Source indices are meaningful only with this full source/context; no display-name recovery.
//! QueryNodes counts actual paid row/index/record probes across sizing and writing; dependency
//! edges count emitted outside-dependency edges in both passes. Output bounds include all context.
//! There is no cache. A future change in meaning, tags, record order or grammar requires a version.
use super::{
    CensusRow, FieldObservation, PaCensus, PaError, RetainedDeclaration, RetainedDeclarationKind,
    RetainedPaCorpus, WireLine, census,
};
use crate::g3::{
    census::{Category, RowKey},
    source,
};
use master_graph_types::composition::meter::{Account, Debit, Event, ExternalBound};
use std::mem::size_of;

pub const VERSION: u64 = 1;
pub const MAGIC: &[u8; 8] = b"LOOMPR1\n";
const CENSUS_HEADER: usize = 416;
const CENSUS_ROW: usize = 80;

/// SOURCE: Source-bound declaration values, G3 outside closure, Monoid's complete wire group,
/// and every explicit census absence. This is a fixed query set, not a dynamic query language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FixedProbe {
    Semigroup = 0,
    Monoid = 1,
    Dependencies = 2,
    SourceGroup = 3,
    Absence = 4,
}
impl FixedProbe {
    pub const ALL: [Self; 5] = [
        Self::Semigroup,
        Self::Monoid,
        Self::Dependencies,
        Self::SourceGroup,
        Self::Absence,
    ];
}
#[derive(Clone, Copy, Debug, Default)]
struct Frame {
    start: usize,
    end: usize,
}

/// SOURCE: Full context plus full framed value equality; a hash/count match alone is insufficient.
#[derive(Debug, PartialEq, Eq)]
pub struct ProbeValue<'a> {
    pub kind: FixedProbe,
    pub context: &'a [u8],
    pub value: &'a [u8],
}
#[must_use = "release replay bytes to their owning aggregate account"]
#[derive(Debug)]
pub struct ReplayAnswers {
    bytes: Vec<u8>,
    frames: [Frame; 5],
    context_end: usize,
    grant: u64,
}
impl ReplayAnswers {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn footprint(&self) -> u64 {
        self.grant
    }
    /// SOURCE: Borrowed views do not themselves pay a caller's byte traversal.
    pub fn probe(&self, kind: FixedProbe) -> ProbeValue<'_> {
        let f = self.frames[kind as usize];
        ProbeValue {
            kind,
            context: &self.bytes[..self.context_end],
            value: &self.bytes[f.start..f.end],
        }
    }
    pub fn release(self, a: &mut Account) {
        let g = self.grant;
        drop(self);
        a.release(g);
    }
}

// SOURCE: Fixed logical frames, including lookup/codec/word/row temporaries and both frame tables.
// This is not a physical compiler-stack or allocator qualification.
const WORK: u64 = (size_of::<ReplayAnswers>()
    + 4 * size_of::<[Frame; 5]>()
    + size_of::<source::CheckedSource<'static>>()
    + 4 * size_of::<RetainedDeclaration>()
    + 4 * size_of::<CensusRow>()
    + 4 * size_of::<WireLine>()
    + size_of::<[u8; 80]>()
    + size_of::<[u64; 64]>()
    + size_of::<[FixedProbe; 5]>()) as u64;
fn add(x: u64, y: u64) -> Result<u64, PaError> {
    x.checked_add(y).ok_or(PaError::Overflow)
}
struct Visits {
    nodes: u64,
    edges: u64,
}
impl Visits {
    fn read(&mut self, width: u64, r: &RetainedPaCorpus, a: &mut Account) -> Result<(), PaError> {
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
    fn edge(&mut self, r: &RetainedPaCorpus, a: &mut Account) -> Result<(), PaError> {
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
fn declaration<'a>(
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
fn record<'a>(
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
enum Item<'a> {
    Declaration(&'a RetainedDeclaration),
    Absence(usize),
}
fn walk<'a>(
    r: &'a RetainedPaCorpus,
    c: &'a PaCensus,
    kind: FixedProbe,
    semi: u32,
    monoid: u32,
    block: u32,
    v: &mut Visits,
    a: &mut Account,
    mut emit: impl FnMut(Item<'a>, &mut Visits, &mut Account) -> Result<(), PaError>,
) -> Result<(), PaError> {
    if kind == FixedProbe::Dependencies || kind == FixedProbe::Absence {
        for (i, row) in c.rows().iter().enumerate() {
            v.read(size_of::<CensusRow>() as u64, r, a)?;
            match kind {
                FixedProbe::Dependencies => {
                    if let RowKey::Declaration {
                        category: Category::Dependency,
                        name,
                    } = row.key
                    {
                        v.edge(r, a)?;
                        emit(Item::Declaration(declaration(r, name, v, a)?), v, a)?;
                    }
                }
                FixedProbe::Absence => {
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
            let keep = match kind {
                FixedProbe::Semigroup => d.name == semi,
                FixedProbe::Monoid => d.name == monoid,
                FixedProbe::SourceGroup => d.block == block,
                _ => false,
            };
            if keep {
                emit(Item::Declaration(d), v, a)?;
            }
        }
    }
    Ok(())
}
fn tag(k: RetainedDeclarationKind) -> u64 {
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
fn slice(out: &mut [u8], at: &mut usize, bytes: &[u8], a: &mut Account) -> Result<(), PaError> {
    let n = bytes.len() as u64;
    a.charge(
        Event::PaQueryWrite,
        Debit {
            work: 1,
            read: n,
            output: n.checked_mul(2).ok_or(PaError::Overflow)?,
            ..Debit::NONE
        },
    )?;
    let end = at.checked_add(bytes.len()).ok_or(PaError::Overflow)?;
    out.get_mut(*at..end)
        .ok_or(PaError::OutputLength)?
        .copy_from_slice(bytes);
    *at = end;
    Ok(())
}
fn word(out: &mut [u8], at: &mut usize, n: u64, a: &mut Account) -> Result<(), PaError> {
    // SOURCE: Prepay the little-endian temporary before constructing it, then the destination copy.
    a.charge(
        Event::PaQueryWrite,
        Debit {
            work: 4,
            read: 48,
            output: 64,
            ..Debit::NONE
        },
    )?;
    slice(out, at, &n.to_le_bytes(), a)
}

/// SOURCE: Re-derive five complete archival values from retained source and its complete census.
/// The context includes the full typed selection and full canonical census (all limits/provenance).
/// No embedded fixture, old arena, filesystem, process, environment, Lean or network is consulted.
pub fn fixed_probes(
    r: &RetainedPaCorpus,
    c: &PaCensus,
    selection: &[u8],
    a: &mut Account,
) -> Result<ReplayAnswers, PaError> {
    a.reserve(Event::PaSessionBorrow, WORK)?;
    let result = (|| {
        a.charge(
            Event::PaQueryWrite,
            Debit {
                work: 64,
                read: WORK,
                output: WORK.checked_mul(4).ok_or(PaError::Overflow)?,
                ..Debit::NONE
            },
        )?;
        if c.limits != *r.limits() || c.g3_limits != *r.g3_limits() {
            return Err(PaError::Context);
        }
        super::format::validate_query_name(selection, r.limits(), a)?;
        // SOURCE: Fixed structured names; PaName bounds measure the longest encoded typed key and path.
        a.charge_external(
            Event::PaNameRead,
            Debit {
                work: 2,
                read: 15,
                compare: 15,
                ..Debit::NONE
            },
            &[
                (ExternalBound::PaNameBytes, 26, r.limits().name_bytes),
                (ExternalBound::PaNameSegments, 1, r.limits().name_segments),
            ],
        )?;
        let s = source::admit(r.raw_bytes(), r.g3_limits(), a)?;
        let built = (|| {
            let semi = s
                .find_path(a, &[b"Semigroup"])?
                .ok_or(PaError::RetentionInvariant)?;
            let monoid = s
                .find_path(a, &[b"Monoid"])?
                .ok_or(PaError::RetentionInvariant)?;
            let mut visits = Visits { nodes: 0, edges: 0 };
            let block = declaration(r, monoid, &mut visits, a)?.block;
            let mut counts = [0u64; 5];
            let mut lengths = [0usize; 5];
            for kind in FixedProbe::ALL {
                walk(
                    r,
                    c,
                    kind,
                    semi,
                    monoid,
                    block,
                    &mut visits,
                    a,
                    |item, v, a| {
                        let n = match item {
                            Item::Declaration(d) => 48usize
                                .checked_add(record(r, d, v, a)?.len())
                                .ok_or(PaError::Overflow)?,
                            Item::Absence(_) => CENSUS_ROW,
                        };
                        let i = kind as usize;
                        counts[i] = add(counts[i], 1)?;
                        lengths[i] = lengths[i].checked_add(n).ok_or(PaError::Overflow)?;
                        Ok(())
                    },
                )?;
            }
            if counts[0] != 1 || counts[1] != 1 || counts[3] == 0 {
                return Err(PaError::RetentionInvariant);
            }
            let cn = c.encoded_len()?;
            let context = 40usize
                .checked_add(crate::g3::profile::PROFILE_ID.len())
                .and_then(|x| x.checked_add(selection.len()))
                .and_then(|x| x.checked_add(cn))
                .ok_or(PaError::Overflow)?;
            let mut n = context;
            for len in lengths {
                n = n
                    .checked_add(24)
                    .and_then(|x| x.checked_add(len))
                    .ok_or(PaError::Overflow)?;
            }
            a.charge_external(
                Event::PaQueryWrite,
                Debit::work(1),
                &[(
                    ExternalBound::PaQueryOutputBytes,
                    n as u64,
                    r.limits().query_output_bytes,
                )],
            )?;
            let grant = add(size_of::<ReplayAnswers>() as u64, n as u64)?;
            a.reserve(Event::PaQueryWrite, grant)?;
            let allocated = (|| {
                a.charge(
                    Event::PaQueryWrite,
                    Debit {
                        work: 1,
                        output: add(n as u64, size_of::<ReplayAnswers>() as u64)?,
                        ..Debit::NONE
                    },
                )?;
                let mut bytes = Vec::new();
                if bytes.try_reserve_exact(n).is_err() {
                    return Err(PaError::AllocationFailed { bytes: n as u64 });
                }
                if bytes.capacity() != n {
                    return Err(PaError::RetentionInvariant);
                }
                bytes.resize(n, 0);
                let mut at = 0;
                slice(&mut bytes, &mut at, MAGIC, a)?;
                word(&mut bytes, &mut at, VERSION, a)?;
                word(
                    &mut bytes,
                    &mut at,
                    crate::g3::profile::PROFILE_ID.len() as u64,
                    a,
                )?;
                slice(
                    &mut bytes,
                    &mut at,
                    crate::g3::profile::PROFILE_ID.as_bytes(),
                    a,
                )?;
                word(&mut bytes, &mut at, selection.len() as u64, a)?;
                slice(&mut bytes, &mut at, selection, a)?;
                word(&mut bytes, &mut at, cn as u64, a)?;
                let census_start = at;
                let end = at.checked_add(cn).ok_or(PaError::Overflow)?;
                if census::encode_census_rows(c, &mut bytes[at..end], a)? != cn {
                    return Err(PaError::OutputLength);
                }
                at = end;
                if at != context {
                    return Err(PaError::OutputLength);
                }
                let mut frames = [Frame::default(); 5];
                for kind in FixedProbe::ALL {
                    let i = kind as usize;
                    let start = at;
                    word(&mut bytes, &mut at, kind as u64, a)?;
                    word(&mut bytes, &mut at, counts[i], a)?;
                    word(&mut bytes, &mut at, lengths[i] as u64, a)?;
                    walk(
                        r,
                        c,
                        kind,
                        semi,
                        monoid,
                        block,
                        &mut visits,
                        a,
                        |item, v, a| {
                            match item {
                                Item::Declaration(d) => {
                                    let raw = record(r, d, v, a)?;
                                    word(&mut bytes, &mut at, d.name as u64, a)?;
                                    word(&mut bytes, &mut at, d.wire_line as u64, a)?;
                                    word(&mut bytes, &mut at, d.block as u64, a)?;
                                    word(&mut bytes, &mut at, d.member as u64, a)?;
                                    word(&mut bytes, &mut at, tag(d.kind), a)?;
                                    word(&mut bytes, &mut at, raw.len() as u64, a)?;
                                    slice(&mut bytes, &mut at, raw, a)?;
                                }
                                Item::Absence(j) => {
                                    a.charge(
                                        Event::PaQueryWrite,
                                        Debit {
                                            work: 1,
                                            read: 80,
                                            output: 80,
                                            ..Debit::NONE
                                        },
                                    )?;
                                    let off = census_start
                                        .checked_add(CENSUS_HEADER)
                                        .and_then(|x| {
                                            j.checked_mul(CENSUS_ROW).and_then(|y| x.checked_add(y))
                                        })
                                        .ok_or(PaError::Overflow)?;
                                    let mut row = [0u8; 80];
                                    row.copy_from_slice(
                                        bytes.get(off..off + 80).ok_or(PaError::OutputLength)?,
                                    );
                                    slice(&mut bytes, &mut at, &row, a)?;
                                }
                            }
                            Ok(())
                        },
                    )?;
                    if at - start != 24 + lengths[i] {
                        return Err(PaError::OutputLength);
                    }
                    frames[i] = Frame { start, end: at };
                }
                if at != n {
                    return Err(PaError::OutputLength);
                }
                Ok(ReplayAnswers {
                    bytes,
                    frames,
                    context_end: context,
                    grant,
                })
            })();
            if allocated.is_err() {
                a.release(grant);
            }
            allocated
        })();
        s.release(a);
        built
    })();
    a.release(WORK);
    result
}
/// SOURCE: Compare every version/context/frame/value byte; no digest or cardinality shortcut.
pub fn compare_fixed(
    expected: &ReplayAnswers,
    found: &[u8],
    a: &mut Account,
) -> Result<(), PaError> {
    let borrow = add(WORK, found.len() as u64)?;
    a.reserve(Event::PaSessionBorrow, borrow)?;
    let result = (|| {
        let n = add(expected.bytes.len() as u64, found.len() as u64)?;
        a.charge(
            Event::PaPackageCompare,
            Debit {
                work: add(n, 16)?,
                read: add(n, WORK)?,
                compare: add(n, 16)?,
                output: WORK,
                ..Debit::NONE
            },
        )?;
        if expected.bytes() != found {
            return Err(PaError::Inventory);
        }
        Ok(())
    })();
    a.release(borrow);
    result
}
