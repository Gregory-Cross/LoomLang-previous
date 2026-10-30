//! Proposed v1 flat framing; every success is a container descriptor, never a checked core.
use super::{CorpusLocator, PaError, PaLimits, RetentionState};
use master_graph_types::composition::meter::{
    Account, Debit, EVENT_REGISTRY_ID, Event, ExternalBound,
};
use std::mem::size_of;

pub const MAGIC: &[u8; 8] = b"LOOMPA1\n";
pub const VERSION: u16 = 1;
pub const QUERY_VERSION: u16 = 1;
pub const CENSUS_MAGIC: &[u8; 8] = b"LOOMPC1\n";
pub const CENSUS_ROW_WORDS: usize = 10;
pub const MEMBERS: [&str; 6] = [
    "source.ndjson",
    "census.bin",
    "selection.bin",
    "answers.bin",
    "cores.bin",
    "receipt.bin",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Section<'a> {
    pub name: &'a str,
    pub bytes: u64,
    pub sha256: [u8; 32],
}

#[derive(Debug, PartialEq, Eq)]
pub struct Manifest<'a> {
    pub corpus: CorpusLocator,
    pub state: RetentionState,
    /// Exporter, Lean version, Lean commit, package, module, environment. None differs from Some("").
    pub provenance: [Option<&'a str>; 6],
    /// Complete typed-name frame: u64 count, then tag0/u64 length/UTF8 or tag1/u64 numeral.
    pub selected_name: &'a [u8],
    pub limits: PaLimits,
    /// Four mandatory members in order, followed by either neither or both core/receipt members.
    pub sections: [Option<Section<'a>>; 6],
}

/// The charged input borrow and descriptor live until released to the same aggregate account.
#[must_use = "release the manifest's borrow and descriptor reservation to its account"]
#[derive(Debug)]
pub struct ParsedManifest<'a> {
    value: Manifest<'a>,
    footprint: u64,
}

impl<'a> ParsedManifest<'a> {
    pub fn value(&self) -> &Manifest<'a> {
        &self.value
    }
    pub fn release(self, account: &mut Account) {
        let footprint = self.footprint;
        drop(self);
        account.release(footprint);
    }
}

// SOURCE: Logical storage inventory, conservatively reserving moved-from descriptor regions too.
// Scalar slots follow the schema: 13 limits + 6 provenance + 6 members + 7 fixed-header fields.
// Native compiler stack layout is a separate qualification question; this codec does not recurse.
const STACK: u64 = (size_of::<ParsedManifest<'static>>()
    + size_of::<Manifest<'static>>()
    + size_of::<[Option<Section<'static>>; 6]>()
    + size_of::<[Section<'static>; 6]>()
    + size_of::<Section<'static>>()
    + size_of::<[u8; 8]>()
    + size_of::<[u64; 13]>()
    + size_of::<[Option<&'static str>; 6]>()
    + size_of::<PaLimits>()
    + size_of::<CorpusLocator>()
    + 2 * size_of::<Reader<'static>>()
    + size_of::<Writer<'static>>()
    + size_of::<[u64; 13 + 6 + 6 + 7]>()) as u64;
fn add(a: u64, b: u64) -> Result<u64, PaError> {
    a.checked_add(b).ok_or(PaError::Overflow)
}
fn bound(
    a: &mut Account,
    e: Event,
    b: ExternalBound,
    reached: u64,
    ceiling: u64,
) -> Result<(), PaError> {
    a.charge_external(e, Debit::work(1), &[(b, reached, ceiling)])?;
    Ok(())
}
fn equal(a: &mut Account, left: &[u8], right: &[u8]) -> Result<bool, PaError> {
    let n = add(left.len() as u64, right.len() as u64)?;
    a.charge(
        Event::PaManifestValidate,
        Debit {
            work: 1,
            read: n,
            compare: n,
            ..Debit::NONE
        },
    )?;
    Ok(left == right)
}
fn utf8<'a>(bytes: &'a [u8], a: &mut Account) -> Result<&'a str, PaError> {
    let n = bytes.len() as u64;
    a.charge(
        Event::PaManifestValidate,
        Debit {
            work: add(n, 1)?,
            read: n,
            compare: n,
            ..Debit::NONE
        },
    )?;
    std::str::from_utf8(bytes).map_err(|_| PaError::Utf8)
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize, a: &mut Account) -> Result<&'a [u8], PaError> {
        let end = self.at.checked_add(n).ok_or(PaError::Overflow)?;
        if end > self.bytes.len() {
            return Err(PaError::Truncated);
        }
        a.charge(
            Event::PaManifestRead,
            Debit {
                work: 1,
                read: n as u64,
                ..Debit::NONE
            },
        )?;
        let bytes = &self.bytes[self.at..end];
        self.at = end;
        Ok(bytes)
    }
    fn byte(&mut self, a: &mut Account) -> Result<u8, PaError> {
        // SOURCE: At most three tag alternatives, granted before inspecting the byte.
        a.charge(
            Event::PaManifestValidate,
            Debit {
                work: 1,
                compare: 3,
                ..Debit::NONE
            },
        )?;
        Ok(self.take(1, a)?[0])
    }
    fn u64(&mut self, a: &mut Account) -> Result<u64, PaError> {
        Ok(u64::from_le_bytes(
            self.take(8, a)?
                .try_into()
                .map_err(|_| PaError::Truncated)?,
        ))
    }
    fn blob(&mut self, a: &mut Account) -> Result<&'a [u8], PaError> {
        let n = usize::try_from(self.u64(a)?).map_err(|_| PaError::Overflow)?;
        self.take(n, a)
    }
    fn hash(&mut self, a: &mut Account) -> Result<[u8; 32], PaError> {
        Ok(self
            .take(32, a)?
            .try_into()
            .map_err(|_| PaError::Truncated)?)
    }
    fn finish(&self) -> Result<(), PaError> {
        if self.at == self.bytes.len() {
            Ok(())
        } else {
            Err(PaError::Trailing)
        }
    }
}

fn name(bytes: &[u8], limits: &PaLimits, a: &mut Account) -> Result<(), PaError> {
    bound(
        a,
        Event::PaNameRead,
        ExternalBound::PaNameBytes,
        bytes.len() as u64,
        limits.name_bytes,
    )?;
    let mut r = Reader { bytes, at: 0 };
    let n = r.u64(a)?;
    bound(
        a,
        Event::PaNameRead,
        ExternalBound::PaNameSegments,
        n,
        limits.name_segments,
    )?;
    for _ in 0..n {
        match r.byte(a)? {
            0 => {
                utf8(r.blob(a)?, a)?;
            }
            1 => {
                r.u64(a)?;
            }
            _ => return Err(PaError::Tag),
        }
    }
    r.finish()
}

/// Validate fixed member names and complete descriptor inventory; no filesystem access.
/// A future loader must separately reject links, extra files, aliases and changed payloads.
pub fn validate_section_inventory(
    sections: &[Section<'_>],
    corpus: &CorpusLocator,
    limits: &PaLimits,
    a: &mut Account,
) -> Result<(), PaError> {
    bound(
        a,
        Event::PaManifestValidate,
        ExternalBound::PaMembers,
        sections.len() as u64,
        limits.members,
    )?;
    if sections.len() != 4 && sections.len() != 6 {
        return Err(PaError::Inventory);
    }
    let descriptor = (size_of::<Section>() * sections.len() + size_of::<CorpusLocator>()) as u64;
    a.charge(
        Event::PaManifestValidate,
        Debit {
            work: sections.len() as u64 + 1,
            read: descriptor,
            compare: descriptor,
            ..Debit::NONE
        },
    )?;
    let mut borrowed = descriptor;
    for s in sections {
        borrowed = add(borrowed, s.name.len() as u64)?;
    }
    a.reserve(Event::PaSessionBorrow, borrowed)?;
    let result = (|| {
        let mut seen = 0_u8;
        let mut total = 0_u64;
        for (position, section) in sections.iter().enumerate() {
            let mut found = None;
            for (i, wanted) in MEMBERS.iter().enumerate() {
                if equal(a, section.name.as_bytes(), wanted.as_bytes())? {
                    found = Some(i);
                    break;
                }
            }
            let i = found.ok_or(PaError::MemberName)?;
            if seen & (1 << i) != 0 {
                return Err(PaError::DuplicateMember);
            }
            if i != position {
                return Err(PaError::Inventory);
            }
            seen |= 1 << i;
            total = add(total, section.bytes)?;
        }
        if sections[0].bytes != corpus.bytes || !equal(a, &sections[0].sha256, &corpus.sha256)? {
            return Err(PaError::Corpus);
        }
        bound(
            a,
            Event::PaManifestValidate,
            ExternalBound::PaRawBytes,
            corpus.bytes,
            limits.raw_bytes,
        )?;
        bound(
            a,
            Event::PaManifestValidate,
            ExternalBound::PaPackageBytes,
            total,
            limits.package_bytes,
        )?;
        Ok(())
    })();
    a.release(borrowed);
    result
}

fn validate(m: &Manifest<'_>, limits: &PaLimits, a: &mut Account) -> Result<(), PaError> {
    a.charge(
        Event::PaManifestValidate,
        Debit {
            work: 6 + 6 + 13 + 3,
            read: size_of::<Manifest>() as u64,
            compare: (13 * 8 + 2 * 8) as u64,
            ..Debit::NONE
        },
    )?;
    if m.limits != *limits {
        return Err(PaError::Context);
    }
    if m.corpus.bytes != CorpusLocator::PA.bytes
        || m.corpus.declarations != 444
        || !equal(a, &m.corpus.sha256, &CorpusLocator::PA.sha256)?
    {
        return Err(PaError::Corpus);
    }
    // SOURCE: One template plus six initialized slots, before either workspace write.
    a.charge(
        Event::PaManifestWrite,
        Debit {
            work: 1,
            output: (size_of::<Section>() + size_of::<[Section; 6]>()) as u64,
            ..Debit::NONE
        },
    )?;
    let empty = Section {
        name: "",
        bytes: 0,
        sha256: [0; 32],
    };
    let mut items = [empty; 6];
    let mut count = 0;
    for (i, s) in m.sections.iter().enumerate() {
        if let Some(s) = s {
            if i != count {
                return Err(PaError::Inventory);
            }
            // SOURCE: Replacement is another materialized Section, not a free copy.
            a.charge(
                Event::PaManifestWrite,
                Debit {
                    work: 1,
                    output: size_of::<Section>() as u64,
                    ..Debit::NONE
                },
            )?;
            items[count] = *s;
            count += 1;
        }
    }
    if (m.state == RetentionState::ReplayRequired) != (count == 6) {
        return Err(PaError::Inventory);
    }
    validate_section_inventory(&items[..count], &m.corpus, limits, a)?;
    name(m.selected_name, limits, a)?;
    Ok(())
}

fn package_size(m: &Manifest<'_>, manifest_bytes: u64, a: &mut Account) -> Result<(), PaError> {
    a.charge(
        Event::PaManifestValidate,
        Debit {
            work: 6,
            read: (6 * size_of::<Section>()) as u64,
            ..Debit::NONE
        },
    )?;
    let mut total = manifest_bytes;
    for s in m.sections.iter().flatten() {
        total = add(total, s.bytes)?;
    }
    bound(
        a,
        Event::PaManifestValidate,
        ExternalBound::PaPackageBytes,
        total,
        m.limits.package_bytes,
    )
}

/// Parse a bounded descriptor and retain its input borrow; no allocation, source admission or proof.
pub fn parse_manifest<'a>(
    bytes: &'a [u8],
    limits: &PaLimits,
    a: &mut Account,
) -> Result<ParsedManifest<'a>, PaError> {
    bound(
        a,
        Event::PaManifestRead,
        ExternalBound::PaManifestBytes,
        bytes.len() as u64,
        limits.manifest_bytes,
    )?;
    let footprint = add(bytes.len() as u64, STACK)?;
    a.reserve(Event::PaSessionBorrow, footprint)?;
    let result = (|| {
        // SOURCE: Fund the fixed descriptor/workspace writes before constructing decoded state.
        a.charge(
            Event::PaManifestWrite,
            Debit {
                work: 1,
                output: STACK,
                ..Debit::NONE
            },
        )?;
        let mut r = Reader { bytes, at: 0 };
        let magic = r.take(8, a)?;
        if !equal(a, magic, MAGIC)? {
            return Err(PaError::Schema);
        }
        let version = r.take(2, a)?;
        if !equal(a, version, &VERSION.to_le_bytes())? {
            return Err(PaError::Schema);
        }
        let query_version = r.take(2, a)?;
        if !equal(a, query_version, &QUERY_VERSION.to_le_bytes())? {
            return Err(PaError::Schema);
        }
        let state = match r.byte(a)? {
            0 => RetentionState::RetainedUnadmitted,
            1 => RetentionState::RetainedUnsupported,
            2 => RetentionState::ReplayRequired,
            _ => return Err(PaError::Tag),
        };
        let registry = r.hash(a)?;
        if !equal(a, &registry, &EVENT_REGISTRY_ID)? {
            return Err(PaError::Registry);
        }
        let corpus = CorpusLocator {
            sha256: r.hash(a)?,
            bytes: r.u64(a)?,
            declarations: r.u64(a)?,
        };
        let mut values = [0; 13];
        for v in &mut values {
            *v = r.u64(a)?;
        }
        let stored = PaLimits::from_values(values);
        let mut provenance = [None; 6];
        for value in &mut provenance {
            *value = match r.byte(a)? {
                0 => None,
                1 => Some(utf8(r.blob(a)?, a)?),
                _ => return Err(PaError::Tag),
            };
        }
        let selected_name = r.blob(a)?;
        let count = r.byte(a)? as usize;
        bound(
            a,
            Event::PaManifestRead,
            ExternalBound::PaMembers,
            count as u64,
            limits.members,
        )?;
        if count != 4 && count != 6 {
            return Err(PaError::Inventory);
        }
        let mut sections = [None; 6];
        for slot in sections.iter_mut().take(count) {
            *slot = Some(Section {
                name: utf8(r.blob(a)?, a)?,
                bytes: r.u64(a)?,
                sha256: r.hash(a)?,
            });
        }
        r.finish()?;
        let value = Manifest {
            corpus,
            state,
            provenance,
            selected_name,
            limits: stored,
            sections,
        };
        validate(&value, limits, a)?;
        package_size(&value, bytes.len() as u64, a)?;
        Ok(ParsedManifest { value, footprint })
    })();
    if result.is_err() {
        a.release(footprint);
    }
    result
}

struct Writer<'a> {
    bytes: &'a mut [u8],
    at: usize,
}
impl Writer<'_> {
    fn put(&mut self, b: &[u8]) {
        let end = self.at + b.len();
        self.bytes[self.at..end].copy_from_slice(b);
        self.at = end;
    }
    fn u64(&mut self, n: u64) {
        self.put(&n.to_le_bytes());
    }
    fn blob(&mut self, b: &[u8]) {
        self.u64(b.len() as u64);
        self.put(b);
    }
}

/// Encode into caller-owned space. All validation and grants precede the first output write.
/// No error result changes output. Output capacity and referenced input bytes are borrowed/funded.
pub fn encode_manifest(
    m: &Manifest<'_>,
    limits: &PaLimits,
    output: &mut [u8],
    a: &mut Account,
) -> Result<usize, PaError> {
    a.charge(
        Event::PaManifestValidate,
        Debit {
            work: 6 + 6 + 13,
            read: size_of::<Manifest>() as u64,
            ..Debit::NONE
        },
    )?;
    // SOURCE: Bound the complete frame using fixed descriptor metadata before payload traversal.
    let mut n = 8 + 2 + 2 + 1 + 32 + 32 + 8 + 8 + 13 * 8 + 6 + 8 + 1;
    let mut provenance_count = 0_u64;
    for s in m.provenance.iter().flatten() {
        n = add(n, add(8, s.len() as u64)?)?;
        provenance_count += 1;
    }
    n = add(n, m.selected_name.len() as u64)?;
    let mut count = 0_u8;
    for s in m.sections.iter().flatten() {
        n = add(n, add(8 + 8 + 32, s.name.len() as u64)?)?;
        count += 1;
    }
    bound(
        a,
        Event::PaManifestWrite,
        ExternalBound::PaManifestBytes,
        n,
        limits.manifest_bytes,
    )?;
    let used = usize::try_from(n).map_err(|_| PaError::Overflow)?;
    if used > output.len() {
        return Err(PaError::OutputLength);
    }
    let mut payload = m.selected_name.len() as u64;
    for s in m.provenance.iter().flatten() {
        payload = add(payload, s.len() as u64)?;
    }
    for s in m.sections.iter().flatten() {
        payload = add(payload, s.name.len() as u64)?;
    }
    let borrowed = add(add(STACK, payload)?, output.len() as u64)?;
    a.reserve(Event::PaSessionBorrow, borrowed)?;
    let result = (|| {
        validate(m, limits, a)?;
        package_size(m, n, a)?;
        // SOURCE: Explicit encoder byte temporaries: two u16s, state/count bytes,
        // and one [u8; 8] per u64: two locator fields, thirteen limits, the name
        // length, each present provenance length and two fields per member.
        // Writer construction is separate from both those temporaries and wire bytes.
        let u64_buffers = add(16, add(provenance_count, 2 * u64::from(count))?)?;
        let temporary_writes = add(6, u64_buffers.checked_mul(8).ok_or(PaError::Overflow)?)?;
        let complete_write = add(n, add(size_of::<Writer>() as u64, temporary_writes)?)?;
        a.charge(
            Event::PaManifestWrite,
            Debit {
                work: n,
                read: n,
                output: complete_write,
                ..Debit::NONE
            },
        )?;
        let mut w = Writer {
            bytes: output,
            at: 0,
        };
        w.put(MAGIC);
        w.put(&VERSION.to_le_bytes());
        w.put(&QUERY_VERSION.to_le_bytes());
        w.put(&[m.state as u8]);
        w.put(&EVENT_REGISTRY_ID);
        w.put(&m.corpus.sha256);
        w.u64(m.corpus.bytes);
        w.u64(m.corpus.declarations);
        // SOURCE: Direct field borrows avoid returned/iterated bounds tuple arrays.
        w.u64(m.limits.manifest_bytes);
        w.u64(m.limits.package_bytes);
        w.u64(m.limits.members);
        w.u64(m.limits.raw_bytes);
        w.u64(m.limits.records);
        w.u64(m.limits.index_entries);
        w.u64(m.limits.census_rows);
        w.u64(m.limits.name_bytes);
        w.u64(m.limits.name_segments);
        w.u64(m.limits.query_nodes);
        w.u64(m.limits.dependency_edges);
        w.u64(m.limits.query_output_bytes);
        w.u64(m.limits.cache_bytes);
        // SOURCE: Borrow the provenance array; do not materialize an owned iterator copy.
        for value in &m.provenance {
            match value {
                None => w.put(&[0]),
                Some(s) => {
                    w.put(&[1]);
                    w.blob(s.as_bytes());
                }
            }
        }
        w.blob(m.selected_name);
        w.put(&[count]);
        for s in m.sections.iter().flatten() {
            w.blob(s.name.as_bytes());
            w.u64(s.bytes);
            w.put(&s.sha256);
        }
        debug_assert_eq!(w.at, used);
        Ok(used)
    })();
    a.release(borrowed);
    result
}

/// SOURCE: Internal fixed-query use of the unchanged typed-name grammar, with its own borrow/frame.
pub(super) fn validate_query_name(
    bytes: &[u8],
    limits: &PaLimits,
    a: &mut Account,
) -> Result<(), PaError> {
    let borrow = add(STACK, bytes.len() as u64)?;
    a.reserve(Event::PaSessionBorrow, borrow)?;
    let result = (|| {
        a.charge(
            Event::PaNameRead,
            Debit {
                work: 1,
                read: STACK,
                output: STACK.checked_mul(4).ok_or(PaError::Overflow)?,
                ..Debit::NONE
            },
        )?;
        name(bytes, limits, a)
    })();
    a.release(borrow);
    result
}
