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
//! P4Q: the selection meaning (name lookup, record bytes, census filters, kind tags) is
//! query.rs's shared implementation, used unchanged here; this file keeps only the fixed
//! selection, framing and comparison harness.
//! P4C: checked cores (below) are a fresh g3::import of the retained bytes; stored core bytes are
//! compared in full with it, and stored receipt bytes in full except the account-history words
//! (compare_receipts); neither is decoded into a checked extraction.
use super::{
    CensusRow, CorpusLocator, PaCensus, PaError, PaLimits, RetainedDeclaration, RetainedPaCorpus,
    WireLine, census,
    query::{Item, Selection, Visits, declaration_record, kind_tag, retained_declaration, select},
};
use crate::g3::{
    self, G3Error, G3Limits,
    check::CheckedLeanExtraction,
    receipt::{self, Layout},
    source,
    translate::Extraction,
};
use master_graph_types::composition::{
    Key,
    meter::{Account, Debit, Event, ExternalBound},
};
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
/// SOURCE: The fixed probes as shared selections.
fn probe_selection(kind: FixedProbe, semi: u32, monoid: u32, block: u32) -> Selection {
    match kind {
        FixedProbe::Semigroup => Selection::Name(semi),
        FixedProbe::Monoid => Selection::Name(monoid),
        FixedProbe::Dependencies => Selection::ProfileDependencies,
        FixedProbe::SourceGroup => Selection::Block(block),
        FixedProbe::Absence => Selection::Absence,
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
            let mut visits = Visits::new();
            let block = retained_declaration(r, monoid, &mut visits, a)?.block;
            let mut counts = [0u64; 5];
            let mut lengths = [0usize; 5];
            for kind in FixedProbe::ALL {
                select(
                    r,
                    c,
                    probe_selection(kind, semi, monoid, block),
                    &mut visits,
                    a,
                    |item, v, a| {
                        let n = match item {
                            Item::Declaration(d) => 48usize
                                .checked_add(declaration_record(r, d, v, a)?.len())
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
                    select(
                        r,
                        c,
                        probe_selection(kind, semi, monoid, block),
                        &mut visits,
                        a,
                        |item, v, a| {
                            match item {
                                Item::Declaration(d) => {
                                    let raw = declaration_record(r, d, v, a)?;
                                    word(&mut bytes, &mut at, d.name as u64, a)?;
                                    word(&mut bytes, &mut at, d.wire_line as u64, a)?;
                                    word(&mut bytes, &mut at, d.block as u64, a)?;
                                    word(&mut bytes, &mut at, d.member as u64, a)?;
                                    word(&mut bytes, &mut at, kind_tag(d.kind), a)?;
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

// ---------------------------------------------------------------------------------------------
// SOURCE: P4C checked cores. A CheckedCores value exists only as the result of a fresh
// g3::import of the retained raw bytes under the persisted G3 limits: G3's producer and its
// independent checker, under the caller's account. Stored cores.bin/receipt.bin bytes are only
// compared with the fresh values; they never deserialize a CheckedLeanExtraction.
// The canonical core encoding is CORE_MAGIC, u64 CORE_VERSION, u64 entry count, then per entry
// u8 output (0 SG, 1 MON), u8 object (G3's OutputMismatch numbering: the templates in slot order
// from 0, then the structure, then the declaration), u64 length and the complete pool bytes.
// SG has 3 templates and MON 6, so there are 3 + 2 + 6 + 2 = CORE_ENTRIES (13) entries covering
// 10 distinct objects (SG's templates are MON's 0, 1 and 3); the two passes make 26 pool lookups.
pub const CORE_VERSION: u64 = 1;
pub const CORE_MAGIC: &[u8; 8] = b"LOOMPC1\n";
pub const CORE_ENTRIES: u64 = 13;
// SOURCE (g3/receipt.rs section 5): the request's 20 limit words lead the observation section;
// the eight account-observation words and the disposition byte follow them.
const RECEIPT_LIMITS: usize = receipt::OBSERVATION_BYTES - 8 * 8 - 1;

/// SOURCE: A fresh checked G3 extraction bound to the retained corpus it was imported from.
#[must_use = "release checked cores to their owning aggregate account"]
#[derive(Debug)]
pub struct CheckedCores {
    checked: CheckedLeanExtraction,
    corpus: CorpusLocator,
    g3_limits: G3Limits,
    grant: u64,
}
impl CheckedCores {
    pub fn checked(&self) -> &CheckedLeanExtraction {
        &self.checked
    }
    pub fn corpus(&self) -> CorpusLocator {
        self.corpus
    }
    pub fn g3_limits(&self) -> &G3Limits {
        &self.g3_limits
    }
    pub fn release(self, a: &mut Account) {
        let Self { checked, grant, .. } = self;
        checked.release(a);
        a.release(grant);
    }
}

/// SOURCE: The canonical core encoding of one checked extraction.
#[must_use = "release core bytes to their owning aggregate account"]
#[derive(Debug, PartialEq, Eq)]
pub struct CoreBytes {
    bytes: Vec<u8>,
    grant: u64,
}
impl CoreBytes {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn release(self, a: &mut Account) {
        let g = self.grant;
        drop(self);
        a.release(g);
    }
}

/// SOURCE: Entry `object` of `output` in encoding order, or None past its last. One fixed charge
/// precedes every read: the template-count and index reads, the key read and its copy, and the
/// three index comparisons, both operands each. No key array or iterator is built.
fn core_key(
    x: &Extraction,
    output: usize,
    object: usize,
    a: &mut Account,
) -> Result<Option<Key>, PaError> {
    let u = size_of::<usize>() as u64;
    let k = size_of::<Key>() as u64;
    a.charge(
        Event::PaQueryRead,
        Debit {
            work: 1,
            read: 2 * u + k,
            compare: 6 * u,
            output: k,
            ..Debit::NONE
        },
    )?;
    let templates = x.templates(output);
    Ok(if object < templates.len() {
        Some(templates[object])
    } else if object == templates.len() {
        Some(x.structure(output).key())
    } else if object == templates.len() + 1 {
        Some(x.declaration(output))
    } else {
        None
    })
}
/// SOURCE: The complete pool bytes of one entry; the pool prices its own lookup.
fn core_object<'x>(x: &'x Extraction, key: Key, a: &mut Account) -> Result<&'x [u8], PaError> {
    Ok(x.pool().get(key, a).map_err(G3Error::from)?)
}

/// SOURCE: A fresh g3::import of the retained raw bytes under the persisted G3 limits.
pub fn checked_cores(r: &RetainedPaCorpus, a: &mut Account) -> Result<CheckedCores, PaError> {
    let grant = size_of::<CheckedCores>() as u64;
    a.reserve(Event::PaQueryWrite, grant)?;
    let made = (|| -> Result<CheckedCores, PaError> {
        a.charge(
            Event::PaQueryWrite,
            Debit {
                work: 1,
                read: (size_of::<CorpusLocator>() + size_of::<G3Limits>()) as u64,
                output: grant,
                ..Debit::NONE
            },
        )?;
        let checked = g3::import(r.raw_bytes(), r.g3_limits(), a)?;
        Ok(CheckedCores {
            checked,
            corpus: r.locator(),
            g3_limits: *r.g3_limits(),
            grant,
        })
    })();
    if made.is_err() {
        a.release(grant);
    }
    made
}

/// SOURCE: The canonical core encoding, bounded by query_output_bytes before allocation. Every
/// own read, counter write and temporary is charged before it happens.
pub fn encode_core_objects(
    cores: &CheckedCores,
    limits: &PaLimits,
    a: &mut Account,
) -> Result<CoreBytes, PaError> {
    let u = size_of::<usize>() as u64;
    // SOURCE: The frame: the extraction reference and limit reads; the n, count, output and
    // object counters written.
    a.charge(
        Event::PaQueryWrite,
        Debit {
            work: 1,
            read: u + 8,
            output: 4 * u + 8,
            ..Debit::NONE
        },
    )?;
    let x = cores.checked().extraction();
    let mut n = 24usize;
    let mut count = 0u64;
    for output in 0..2 {
        let mut object = 0;
        while let Some(key) = core_key(x, output, object, a)? {
            let stored = core_object(x, key, a)?;
            // SOURCE: One sizing step: the length, n and count reads, and the n, count and
            // object writes.
            a.charge(
                Event::PaQueryWrite,
                Debit {
                    work: 1,
                    read: 3 * u + 8,
                    output: 2 * u + 8,
                    ..Debit::NONE
                },
            )?;
            n = n
                .checked_add(10)
                .and_then(|y| y.checked_add(stored.len()))
                .ok_or(PaError::Overflow)?;
            count = add(count, 1)?;
            object += 1;
        }
    }
    // SOURCE: The entry count against CORE_ENTRIES, both operands.
    a.charge(
        Event::PaQueryRead,
        Debit {
            work: 1,
            read: 16,
            compare: 16,
            ..Debit::NONE
        },
    )?;
    if count != CORE_ENTRIES {
        return Err(PaError::RetentionInvariant);
    }
    a.charge_external(
        Event::PaQueryWrite,
        Debit::work(1),
        &[(
            ExternalBound::PaQueryOutputBytes,
            n as u64,
            limits.query_output_bytes,
        )],
    )?;
    let grant = add(size_of::<CoreBytes>() as u64, n as u64)?;
    a.reserve(Event::PaQueryWrite, grant)?;
    let built = (|| {
        a.charge(
            Event::PaQueryWrite,
            Debit {
                work: 1,
                output: grant,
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
        slice(&mut bytes, &mut at, CORE_MAGIC, a)?;
        word(&mut bytes, &mut at, CORE_VERSION, a)?;
        word(&mut bytes, &mut at, count, a)?;
        for output in 0..2 {
            let mut object = 0;
            while let Some(key) = core_key(x, output, object, a)? {
                let stored = core_object(x, key, a)?;
                // SOURCE: One entry's frame: the output and object reads, the 2-byte tag
                // temporary and the object counter write.
                a.charge(
                    Event::PaQueryWrite,
                    Debit {
                        work: 1,
                        read: 2 * u,
                        output: 2 + u,
                        ..Debit::NONE
                    },
                )?;
                slice(&mut bytes, &mut at, &[output as u8, object as u8], a)?;
                word(&mut bytes, &mut at, stored.len() as u64, a)?;
                slice(&mut bytes, &mut at, stored, a)?;
                object += 1;
            }
        }
        if at != n {
            return Err(PaError::OutputLength);
        }
        Ok(CoreBytes { bytes, grant })
    })();
    if built.is_err() {
        a.release(grant);
    }
    built
}

/// SOURCE: One complete byte comparison, both operands read and compared, before it.
fn compare_bytes(fresh: &[u8], stored: &[u8], a: &mut Account) -> Result<(), PaError> {
    let n = add(fresh.len() as u64, stored.len() as u64)?;
    a.charge(
        Event::PaPackageCompare,
        Debit {
            work: 1,
            read: n,
            compare: n,
            ..Debit::NONE
        },
    )?;
    if fresh == stored {
        Ok(())
    } else {
        Err(PaError::Inventory)
    }
}

/// SOURCE (Claude A's card 0031 decision on B400-R03): the stored receipt equals the fresh one
/// completely in sections 0-4 (header, census, evidence, paths, outputs) and in section 5's
/// request limits and disposition byte. Only section 5's eight account-observation words (W, R,
/// C, O, H and A spent, live, peak live) are excluded: they record the producing account's
/// history, not source data. Both receipts are located by the receipt's own framing
/// (receipt::layout); the stored bytes are not decoded and the account is not reset.
fn compare_receipts(fresh: &[u8], stored: &[u8], a: &mut Account) -> Result<(), PaError> {
    let u = size_of::<usize>() as u64;
    // SOURCE: Framing: each layout parse reads at most its whole receipt and writes one Layout.
    a.charge(
        Event::PaPackageCompare,
        Debit {
            work: 2,
            read: add(fresh.len() as u64, stored.len() as u64)?,
            output: 2 * size_of::<Layout>() as u64,
            ..Debit::NONE
        },
    )?;
    let own = receipt::layout(fresh).ok_or(PaError::RetentionInvariant)?;
    let Some(theirs) = receipt::layout(stored) else {
        return Err(PaError::Inventory);
    };
    // SOURCE: The two observation offsets, both operands. Each layout ends its receipt exactly
    // OBSERVATION_BYTES after its offset, so equal offsets mean equal lengths.
    a.charge(
        Event::PaPackageCompare,
        Debit {
            work: 1,
            read: 2 * u,
            compare: 2 * u,
            ..Debit::NONE
        },
    )?;
    if own.observations != theirs.observations {
        return Err(PaError::Inventory);
    }
    let limits = own.observations + RECEIPT_LIMITS;
    let last = fresh.len() - 1;
    compare_bytes(&fresh[..limits], &stored[..limits], a)?;
    compare_bytes(&fresh[last..], &stored[last..], a)
}

/// SOURCE: Every stored core byte equals a fresh encoding of the checked extraction.
pub fn compare_core_objects(
    cores: &CheckedCores,
    limits: &PaLimits,
    stored: &[u8],
    a: &mut Account,
) -> Result<(), PaError> {
    let fresh = encode_core_objects(cores, limits, a)?;
    let compared = compare_bytes(fresh.bytes(), stored, a);
    fresh.release(a);
    compared
}

/// SOURCE: Cold replay of the optional core members: a fresh checked import of the reopened
/// retained bytes, then the receipt comparison above and a complete comparison of the stored
/// core bytes with the fresh encoding. Any difference is Inventory; on any failure the fresh
/// extraction is released and nothing is returned.
pub fn replay_checked_cores(
    r: &RetainedPaCorpus,
    stored_cores: &[u8],
    stored_receipt: &[u8],
    a: &mut Account,
) -> Result<CheckedCores, PaError> {
    let cores = checked_cores(r, a)?;
    let compared = compare_receipts(cores.checked().receipt().bytes(), stored_receipt, a)
        .and_then(|()| compare_core_objects(&cores, r.limits(), stored_cores, a));
    match compared {
        Ok(()) => Ok(cores),
        Err(e) => {
            cores.release(a);
            Err(e)
        }
    }
}
