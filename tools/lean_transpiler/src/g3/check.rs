//! The independent G3 source checker (design §§6 and 8). It starts from the immutable original
//! bytes, the bound profile and the supplied receipt; it never reads the producer's census rows,
//! memo, typed annotations or reduced terms.
//!
//! 1. It re-admits the bytes through the metered entrance (a fresh decode under the same account),
//!    and rehashes the receipt: its supplied digest must be the SHA-256 of its bytes.
//! 2. It compares the receipt header with its own: magic, version, profile and registry, then the
//!    export anchor (`SourceAnchorMismatch`), then the selected outputs and their structured names.
//! 3. It re-censuses the source with its own selection, closure, metadata and role enumeration, and
//!    compares every row, in order, with the receipt's (`ReceiptRowMismatch`), then the edge counts
//!    and its own population recount.
//! 4. It rederives every output with its own control flow over the shared evaluator primitive
//!    (which types every reduction step): first each selected class's schema, declaring block and
//!    constructor binder modes (the class type, and a shaped constructor's carrier, field shapes
//!    and result, read as syntax and never reduced), then the typed receiver telescopes, each
//!    projection's value and advertised type (compared with the constructor field semantically, not
//!    by translating both), every operation slot and arity, each retained field's exclusion rule
//!    (an `autoParam` field's universe, tactic and complete statement schema), every law (each
//!    variable an ordinary binder, both sides typed at the carrier, the numeral index read before
//!    reduction) and both helper paths (each helper a safe, non-opaque definition; each helper
//!    argument's own type, and the type of the Monoid field it names, compared semantically with
//!    the target field). It compares the derived evidence, binders and paths with the receipt and
//!    with the extraction.
//! 5. It builds the expected templates, structures and declarations in its own bounded scratch pool
//!    and compares every complete object, byte for byte, with the extraction's pool
//!    (`OutputMismatch`), and every reference with the receipt.
//! 6. It checks the observation section's limits and disposition and that nothing follows it.
//!
//! Shared primitives (design §8): the metered entrance, checked name lookups, the evaluator
//! (`reduce::Machine`), B1a syntax, pool and formation, the receipt's framing and the account. No
//! producer census, translation or memo function is called here. Census work uses the `G3Census`
//! events, derivation the `G3Translate` events, the evaluator its `G3Reduce` events, and receipt
//! reads, inventory checks and complete comparisons the `G3Replay` events. Only [`check`] constructs
//! a [`CheckedLeanExtraction`].

use std::cmp::Ordering;
use std::mem::size_of;

use master_graph_types::composition::wire::{Sha256, same_bytes};
use master_graph_types::composition::{
    Account, CompositionError, ContentPool, Convention, Debit, Declaration, Event, ExternalBound,
    FormedStructure, Key, LawOccurrence, LawTemplate, Name, NameSegment, OperationOccurrence,
    OperationTemplate, Signature, SortOccurrence, SortTemplate, SourceAnchor, Structure, Template,
    Term, Universe, declare, form_structure, intern_template,
};

use super::census::{
    ArtifactField, Category, DeclarationField, Disposition, Fact, Gap, Observation, POPULATIONS,
    Population, Row, RowKey,
};
use super::profile::{
    AUTO_PARAM, AUTO_PARAM_TACTIC, CARRIER_MODE, CLASSES, CONSTRUCTOR, Domain, EQUALITY, EXPECTED,
    Exclusion, HELPER_SOURCE, HELPER_TARGETS, HELPERS, LAW_BINDER_MODE, NAT, OF_NAT, OF_NAT_INDEX,
    OUT_PARAM, OUTPUTS, PLUMBING, RECURSOR, RECURSOR_UNIVERSES, SELECTED_ROWS, SEMI_OUT_PARAM,
    UNFOLD_PLUMBING,
};
use super::receipt::{
    self, BINDER_BYTES, ExtractionReceipt, LAW_BYTES, OBSERVATION_BYTES, PATH_BYTES,
    PRODUCED_FOR_REPLAY, REFERENCE_BYTES, ROW_BYTES, SLOT_BYTES, Section,
};
use super::reduce::{CtorInfo, EMPTY, Head, Local, Lvl, Machine, Val};
use super::source::{
    self, Binder, CheckedSource, CtorRec, DeclRec, ExprRec, Hints, NameRec, RecRec, RuleRec,
    Safety, Span, TypeRec,
};
use super::translate::{Destination, Evidence, Extraction, HelperPath, LawEvidence, OperationSlot};
use super::{Exact, G3Error, G3Limits};

/// The receiver tokens of the checker's contexts; machine-local, distinct from the producer's.
const TOKEN: u32 = 0x100;

/// The bytes of one evaluator value, compared complete on each side of a receiver equality.
const VAL_BYTES: u64 = size_of::<Val>() as u64;

/// A checked, private extraction: the producer's outputs and receipt after the independent
/// checker accepted them against the original bytes. Only [`check`] constructs one; nothing here
/// publishes it.
#[derive(Debug)]
pub struct CheckedLeanExtraction {
    extraction: Extraction,
    receipt: ExtractionReceipt,
    anchor: SourceAnchor,
}

impl CheckedLeanExtraction {
    pub fn extraction(&self) -> &Extraction {
        &self.extraction
    }

    pub fn receipt(&self) -> &ExtractionReceipt {
        &self.receipt
    }

    /// The export anchor the checker re-derived from the original bytes.
    pub fn anchor(&self) -> SourceAnchor {
        self.anchor
    }

    pub fn release(self, account: &mut Account) {
        self.receipt.release(account);
        self.extraction.release(account);
    }
}

/// Checks `extraction` and its `receipt` against the original `bytes`. On any refusal both are
/// released and the checker's own decode, workspaces and scratch pool are released too.
pub fn check(
    bytes: &[u8],
    limits: &G3Limits,
    receipt: ExtractionReceipt,
    extraction: Extraction,
    account: &mut Account,
) -> Result<CheckedLeanExtraction, G3Error> {
    let verified = verify(bytes, limits, &receipt, &extraction, account).and_then(|anchor| {
        account.charge(
            Event::G3ReplayWrite,
            Debit {
                work: 1,
                output: size_of::<CheckedLeanExtraction>() as u64,
                ..Debit::NONE
            },
        )?;
        Ok(anchor)
    });
    match verified {
        Ok(anchor) => Ok(CheckedLeanExtraction {
            extraction,
            receipt,
            anchor,
        }),
        Err(error) => {
            receipt.release(account);
            extraction.release(account);
            Err(error)
        }
    }
}

fn verify(
    bytes: &[u8],
    limits: &G3Limits,
    receipt: &ExtractionReceipt,
    extraction: &Extraction,
    account: &mut Account,
) -> Result<SourceAnchor, G3Error> {
    let source = source::admit(bytes, limits, account)?;
    let anchor = source.anchor();
    let replayed = replay(&source, limits, receipt, extraction, account);
    source.release(account);
    replayed.map(|()| anchor)
}

fn replay(
    source: &CheckedSource<'_>,
    limits: &G3Limits,
    receipt: &ExtractionReceipt,
    extraction: &Extraction,
    account: &mut Account,
) -> Result<(), G3Error> {
    // The supplied digest must be the receipt's own: every byte is read and hashed, then the two
    // digests are compared, before any section is trusted.
    let length = receipt.bytes().len() as u64;
    account.charge(
        Event::G3ReplaySelect,
        Debit {
            work: 1,
            read: length,
            hashed: length,
            ..Debit::NONE
        },
    )?;
    let mut hasher = Sha256::new();
    hasher.update(receipt.bytes());
    if !equal(account, &hasher.finish(), &receipt.digest())? {
        return Err(G3Error::ReceiptMismatch {
            section: Section::Header.code(),
            at: 2,
        });
    }
    let mut reader = Reader {
        bytes: receipt.bytes(),
        at: 0,
    };
    let mut classes = [0_u32; 2];
    for (output, class) in classes.iter_mut().enumerate() {
        *class = source
            .find_path(account, CLASSES[OUTPUTS[output].class].name)?
            .ok_or(G3Error::ProfileNameMissing {
                item: super::profile::item(OUTPUTS[output].class, 0xFF),
            })?;
    }
    header(source, &classes, account, &mut reader)?;
    recensus(source, limits, account, &mut reader)?;
    let mut derived = Rederive::open(source, limits, account)?;
    let result = derived
        .run(account)
        .and_then(|()| derived.compare(account, &mut reader, extraction))
        .and_then(|()| observations(limits, account, &mut reader));
    derived.release(account);
    result
}

// ---- receipt reading -------------------------------------------------------------------------

/// A cursor over the supplied receipt; every read is one `G3ReplayRowRead` (W 1, R its bytes)
/// before it happens.
struct Reader<'r> {
    bytes: &'r [u8],
    at: usize,
}

impl<'r> Reader<'r> {
    fn take(&mut self, account: &mut Account, length: usize) -> Result<&'r [u8], G3Error> {
        let end = self
            .at
            .checked_add(length)
            .filter(|&end| end <= self.bytes.len())
            .ok_or(G3Error::ReceiptFraming {
                offset: self.at as u64,
            })?;
        account.charge(
            Event::G3ReplayRowRead,
            Debit {
                work: 1,
                read: length as u64,
                ..Debit::NONE
            },
        )?;
        let taken = &self.bytes[self.at..end];
        self.at = end;
        Ok(taken)
    }

    fn u32(&mut self, account: &mut Account) -> Result<u32, G3Error> {
        let mut word = [0_u8; 4];
        word.copy_from_slice(self.take(account, 4)?);
        Ok(u32::from_le_bytes(word))
    }

    fn u64(&mut self, account: &mut Account) -> Result<u64, G3Error> {
        let mut word = [0_u8; 8];
        word.copy_from_slice(self.take(account, 8)?);
        Ok(u64::from_le_bytes(word))
    }

    fn finish(&self) -> Result<(), G3Error> {
        if self.at != self.bytes.len() {
            return Err(G3Error::ReceiptFraming {
                offset: self.at as u64,
            });
        }
        Ok(())
    }
}

/// One complete comparison (`G3ReplayCompare`: W 1, C both lengths), before it.
fn equal(account: &mut Account, left: &[u8], right: &[u8]) -> Result<bool, G3Error> {
    Ok(same_bytes(account, Event::G3ReplayCompare, left, right)?)
}

/// A reserved byte buffer of exactly `length` bytes (`G3ReplayWrite`), released by the caller.
fn buffer(account: &mut Account, length: u64) -> Result<Vec<u8>, G3Error> {
    account.reserve(Event::G3ReplayWrite, length)?;
    let mut bytes = Vec::new();
    if bytes.try_reserve_exact(length as usize).is_err() {
        account.release(length);
        return Err(G3Error::AllocationFailed { bytes: length });
    }
    Ok(bytes)
}

// ---- header ----------------------------------------------------------------------------------

fn header(
    source: &CheckedSource<'_>,
    classes: &[u32; 2],
    account: &mut Account,
    reader: &mut Reader<'_>,
) -> Result<(), G3Error> {
    let length = receipt::header_bytes(source, classes, account, Event::G3ReplaySelect)?;
    let mut expected = buffer(account, length)?;
    let result = header_against(source, classes, account, reader, &mut expected);
    drop(expected);
    account.release(length);
    result
}

fn header_against(
    source: &CheckedSource<'_>,
    classes: &[u32; 2],
    account: &mut Account,
    reader: &mut Reader<'_>,
    expected: &mut Vec<u8>,
) -> Result<(), G3Error> {
    // The profile, registry and anchor bindings are read; the fixed header fields are written.
    account.charge(
        Event::G3ReplayWrite,
        Debit {
            work: 1,
            read: (2 + super::profile::PROFILE_ID.len() + 32 + 32 + 8) as u64,
            output: receipt::header_fixed(),
            ..Debit::NONE
        },
    )?;
    receipt::append_header(source, classes, account, Event::G3ReplaySelect, expected)?;
    // Magic, version, profile and registry; then the 40 anchor bytes; then the selected outputs.
    let bindings = 16 + 4 + 2 + super::profile::PROFILE_ID.len() + 32;
    let anchor = bindings + 40;
    let found = reader.take(account, bindings)?;
    if !equal(account, &expected[..bindings], found)? {
        return Err(G3Error::ReceiptMismatch {
            section: Section::Header.code(),
            at: 0,
        });
    }
    let found = reader.take(account, 40)?;
    if !equal(account, &expected[bindings..anchor], found)? {
        return Err(G3Error::SourceAnchorMismatch);
    }
    let found = reader.take(account, expected.len() - anchor)?;
    if !equal(account, &expected[anchor..], found)? {
        return Err(G3Error::ReceiptMismatch {
            section: Section::Header.code(),
            at: 1,
        });
    }
    Ok(())
}

// ---- census replay ---------------------------------------------------------------------------

/// The owning record of a declared constant: its record, its part (0 plain, 1 type, 2
/// constructor, 3 recursor) and its slot in that part's table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Owner {
    record: u32,
    part: u8,
    slot: u32,
}

const PLAIN: u8 = 0;
const TYPE: u8 = 1;
const CTOR: u8 = 2;
const REC: u8 = 3;

const NONE: u8 = 0;
const REACHED: u8 = 1;
const SELECTED: u8 = 2;

/// The checker's census workspace, reserved as one owned bundle and disposed of before release.
#[derive(Default)]
struct Space {
    owner: Exact<Owner>,
    order: Exact<u32>,
    state: Exact<u8>,
    queue: Exact<u32>,
    seen: Exact<bool>,
    stack: Exact<u32>,
    dependency_edges: u64,
    group_edges: u64,
    footprint: u64,
}

impl Space {
    fn reserve(source: &CheckedSource<'_>, account: &mut Account) -> Result<Space, G3Error> {
        let mut space = Space::default();
        match space.fill(source, account) {
            Ok(()) => Ok(space),
            Err(error) => {
                let footprint = space.footprint;
                drop(space);
                account.release(footprint);
                Err(error)
            }
        }
    }

    fn fill(&mut self, source: &CheckedSource<'_>, account: &mut Account) -> Result<(), G3Error> {
        let declared = source.declared().len();
        let exprs = source.exprs().len();
        macro_rules! region {
            ($field:ident, $count:expr) => {{
                let (items, bytes) = Exact::reserve(account, Event::G3CensusReserve, $count)?;
                self.$field = items;
                self.footprint += bytes;
            }};
        }
        region!(owner, declared);
        region!(order, declared);
        region!(state, declared);
        region!(queue, declared);
        region!(seen, exprs);
        region!(stack, exprs);
        account.charge(
            Event::G3CensusWrite,
            Debit {
                work: (2 * declared + exprs) as u64,
                output: (declared * (size_of::<Owner>() + 1) + exprs) as u64,
                ..Debit::NONE
            },
        )?;
        self.owner.fill(Owner::default());
        self.state.fill(NONE);
        self.seen.fill(false);
        Ok(())
    }

    fn release(self, account: &mut Account) {
        let footprint = self.footprint;
        drop(self);
        account.release(footprint);
    }
}

fn visit(account: &mut Account, bytes: u64) -> Result<(), G3Error> {
    account.charge(
        Event::G3CensusRecordVisit,
        Debit {
            work: 1,
            read: bytes,
            ..Debit::NONE
        },
    )?;
    Ok(())
}

fn layout<T>() -> u64 {
    size_of::<T>() as u64
}

fn written(account: &mut Account, bytes: u64) -> Result<(), G3Error> {
    account.charge(
        Event::G3CensusWrite,
        Debit {
            work: 1,
            output: bytes,
            ..Debit::NONE
        },
    )?;
    Ok(())
}

fn append<T>(account: &mut Account, items: &mut Exact<T>, item: T) -> Result<(), G3Error> {
    if !items.has_room(1) {
        return Err(G3Error::EntranceInvariant);
    }
    written(account, layout::<T>())?;
    items.push(item)
}

/// The declared position of `name` (`G3CensusProbe`: W 1, R 4, C 8 per probe, before it).
fn locate(
    source: &CheckedSource<'_>,
    account: &mut Account,
    name: u32,
) -> Result<Option<usize>, G3Error> {
    let declared = source.declared();
    let (mut low, mut high) = (0, declared.len());
    while low < high {
        let middle = low + (high - low) / 2;
        account.charge(
            Event::G3CensusProbe,
            Debit {
                work: 1,
                read: 4,
                compare: 8,
                ..Debit::NONE
            },
        )?;
        match declared[middle].cmp(&name) {
            Ordering::Equal => return Ok(Some(middle)),
            Ordering::Less => low = middle + 1,
            Ordering::Greater => high = middle,
        }
    }
    Ok(None)
}

/// The constants a record declares, in the export's order: a plain record's own name, or an
/// inductive block's types, constructors and recursors, each part record read first.
fn constants(
    source: &CheckedSource<'_>,
    account: &mut Account,
    record: &DeclRec,
    found: &mut [(u8, u32, u32); 64],
) -> Result<usize, G3Error> {
    let mut count = 0;
    let mut push = |part: u8, slot: u32, name: u32| -> Result<(), G3Error> {
        let entry = found.get_mut(count).ok_or(G3Error::EntranceInvariant)?;
        *entry = (part, slot, name);
        count += 1;
        Ok(())
    };
    match *record {
        DeclRec::Axiom { name, .. }
        | DeclRec::Def { name, .. }
        | DeclRec::Thm { name, .. }
        | DeclRec::Opaque { name, .. }
        | DeclRec::Quot { name, .. } => push(PLAIN, 0, name)?,
        DeclRec::Inductive { types, ctors, recs } => {
            for slot in types.start..types.start + types.len {
                visit(account, layout::<TypeRec>())?;
                push(TYPE, slot, source.types()[slot as usize].name)?;
            }
            for slot in ctors.start..ctors.start + ctors.len {
                visit(account, layout::<CtorRec>())?;
                push(CTOR, slot, source.ctors()[slot as usize].name)?;
            }
            for slot in recs.start..recs.start + recs.len {
                visit(account, layout::<RecRec>())?;
                push(REC, slot, source.recs()[slot as usize].name)?;
            }
        }
    }
    Ok(count)
}

/// Compares the checker's rows, as they are produced, with the receipt's.
struct Rows<'x, 'r> {
    reader: &'x mut Reader<'r>,
    found: u64,
    next: u64,
    counts: [u64; POPULATIONS],
}

impl Rows<'_, '_> {
    fn emit(
        &mut self,
        account: &mut Account,
        key: RowKey,
        disposition: Disposition,
        observation: Observation,
    ) -> Result<(), G3Error> {
        let row = Row {
            key,
            disposition,
            observation,
        };
        account.charge(
            Event::G3CensusRow,
            Debit {
                work: 1,
                output: ROW_BYTES as u64,
                ..Debit::NONE
            },
        )?;
        let expected = receipt::encode_row(&row);
        if self.next >= self.found {
            return Err(G3Error::ReceiptRowMismatch { row: self.found });
        }
        let found = self.reader.take(account, ROW_BYTES)?;
        if !equal(account, &expected, found)? {
            return Err(G3Error::ReceiptRowMismatch { row: self.next });
        }
        self.next += 1;
        for population in classify(&row).into_iter().flatten() {
            self.counts[population.index()] += 1;
        }
        Ok(())
    }
}

/// The populations one of the checker's rows counts in.
fn classify(row: &Row) -> [Option<Population>; 3] {
    let (kind, reached) = match row.key {
        RowKey::Declaration { category, .. } => (
            match category {
                Category::Class => Population::Class,
                Category::Projection => Population::Projection,
                Category::Helper => Population::Helper,
                Category::Constructor => Population::Constructor,
                Category::Recursor => Population::Recursor,
                Category::Dependency => Population::Dependency,
                Category::ArchiveSurplus => Population::ArchiveSurplus,
            },
            (category != Category::ArchiveSurplus).then_some(Population::Reached),
        ),
        RowKey::Field { .. } => (Population::Field, None),
        _ => (Population::Metadata, None),
    };
    let role = match row.key {
        RowKey::Role { .. } => Some(match row.observation {
            Observation::Present(Fact::OutParam) => Population::RoleOutParam,
            Observation::Present(Fact::SemiOutParam) => Population::RoleSemiOutParam,
            _ => Population::RoleAbsent,
        }),
        _ => None,
    };
    [Some(kind), reached, role]
}

fn recensus(
    source: &CheckedSource<'_>,
    limits: &G3Limits,
    account: &mut Account,
    reader: &mut Reader<'_>,
) -> Result<(), G3Error> {
    let found = u64::from(reader.u32(account)?);
    let mut space = Space::reserve(source, account)?;
    let mut rows = Rows {
        reader: &mut *reader,
        found,
        next: 0,
        counts: [0; POPULATIONS],
    };
    let result = census_rows(source, limits, account, &mut space, &mut rows);
    let (next, counts) = (rows.next, rows.counts);
    let edges = (space.dependency_edges, space.group_edges);
    space.release(account);
    result?;
    if next != found {
        return Err(G3Error::ReceiptRowMismatch { row: next });
    }
    let dependency = reader.u64(account)?;
    let group = reader.u64(account)?;
    account.charge(
        Event::G3ReplayCompare,
        Debit {
            work: 2,
            compare: 32,
            ..Debit::NONE
        },
    )?;
    if (dependency, group) != edges {
        return Err(G3Error::ReceiptMismatch {
            section: Section::Census.code(),
            at: u64::from(dependency == edges.0),
        });
    }
    let mut counts = counts;
    counts[Population::Total.index()] = next;
    account.charge(
        Event::G3CensusCompare,
        Debit {
            work: POPULATIONS as u64,
            compare: 16 * POPULATIONS as u64,
            ..Debit::NONE
        },
    )?;
    for (category, (&expected, &found)) in EXPECTED.iter().zip(counts.iter()).enumerate() {
        if expected != found {
            return Err(G3Error::CensusPopulationMismatch {
                category: category as u8,
                expected,
                found,
            });
        }
    }
    Ok(())
}

fn census_rows(
    source: &CheckedSource<'_>,
    limits: &G3Limits,
    account: &mut Account,
    space: &mut Space,
    rows: &mut Rows<'_, '_>,
) -> Result<(), G3Error> {
    // Every declared constant's owner, and declaration order.
    let mut found = [(0_u8, 0_u32, 0_u32); 64];
    for record in 0..source.decls().len() {
        visit(account, layout::<DeclRec>())?;
        let decl = source.decls()[record];
        let count = constants(source, account, &decl, &mut found)?;
        for &(part, slot, name) in &found[..count] {
            let at = locate(source, account, name)?.ok_or(G3Error::EntranceInvariant)?;
            written(account, layout::<Owner>())?;
            space.owner.as_mut_slice()[at] = Owner {
                record: record as u32,
                part,
                slot,
            };
            append(account, &mut space.order, at as u32)?;
        }
    }
    select(source, account, space, rows)?;
    let mut plumbing = [0_u32; PLUMBING.len()];
    for (item, path) in PLUMBING.iter().enumerate() {
        plumbing[item] = source
            .find_path(account, path)?
            .ok_or(G3Error::ProfileNameMissing {
                item: (SELECTED_ROWS + item) as u32,
            })?;
    }
    closure(source, limits, account, space)?;
    // Reached outside dependencies, then archive surplus, in declaration order.
    for wanted in [REACHED, NONE] {
        for slot in 0..space.order.len() {
            visit(account, 4 + 1)?;
            let at = space.order.as_slice()[slot] as usize;
            if space.state.as_slice()[at] != wanted {
                continue;
            }
            visit(account, 4)?;
            let name = source.declared()[at];
            let (category, disposition) = if wanted == REACHED {
                let mut representation = false;
                for &entry in &plumbing {
                    account.charge(
                        Event::G3CensusProbe,
                        Debit {
                            work: 1,
                            read: 4,
                            compare: 8,
                            ..Debit::NONE
                        },
                    )?;
                    representation |= entry == name;
                }
                (
                    Category::Dependency,
                    if representation {
                        Disposition::RepresentationOnlyForThisView
                    } else {
                        Disposition::RetainedUnsupported
                    },
                )
            } else {
                (Category::ArchiveSurplus, Disposition::RetainedUnsupported)
            };
            rows.emit(
                account,
                RowKey::Declaration { category, name },
                disposition,
                Observation::Declared,
            )?;
        }
    }
    metadata(source, account, space, rows)?;
    roles(source, account, rows)
}

/// Selects one profile declaration: it must be declared, not yet selected, and of `part`.
fn pick(
    source: &CheckedSource<'_>,
    account: &mut Account,
    space: &mut Space,
    name: u32,
    item: u32,
) -> Result<Owner, G3Error> {
    let at = locate(source, account, name)?.ok_or(G3Error::ProfileDeclarationMissing { item })?;
    visit(account, 1 + layout::<Owner>())?;
    if space.state.as_slice()[at] == SELECTED {
        return Err(G3Error::ProfileSchemaMismatch { item });
    }
    let owner = space.owner.as_slice()[at];
    written(account, 1)?;
    space.state.as_mut_slice()[at] = SELECTED;
    append(account, &mut space.queue, at as u32)?;
    Ok(owner)
}

fn plain_record(
    source: &CheckedSource<'_>,
    account: &mut Account,
    owner: Owner,
) -> Result<Option<DeclRec>, G3Error> {
    if owner.part != PLAIN {
        return Ok(None);
    }
    visit(account, layout::<DeclRec>())?;
    Ok(Some(source.decls()[owner.record as usize]))
}

fn select(
    source: &CheckedSource<'_>,
    account: &mut Account,
    space: &mut Space,
    rows: &mut Rows<'_, '_>,
) -> Result<(), G3Error> {
    let mut item = 0_u32;
    for class in &CLASSES {
        let name = source
            .find_path(account, class.name)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let owner = pick(source, account, space, name, item)?;
        let schema = owner.part == TYPE && {
            visit(account, layout::<TypeRec>())?;
            let t = source.types()[owner.slot as usize];
            t.num_params == 1
                && t.num_indices == 0
                && t.ctors.len == 1
                && t.num_nested == 0
                && !t.is_rec
                && !t.is_unsafe
        };
        if !schema {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        rows.emit(
            account,
            RowKey::Declaration {
                category: Category::Class,
                name,
            },
            class.disposition,
            Observation::Declared,
        )?;
        item += 1;
        for (index, field) in class.fields.iter().enumerate() {
            rows.emit(
                account,
                RowKey::Field {
                    owner: name,
                    index: index as u32,
                },
                field.disposition,
                Observation::Declared,
            )?;
            item += 1;
            let projection = source
                .find_str(account, name, field.segment)?
                .ok_or(G3Error::ProfileNameMissing { item })?;
            let owner = pick(source, account, space, projection, item)?;
            let kind = plain_record(source, account, owner)?;
            let schema = match kind {
                Some(DeclRec::Def { .. }) => !field.proof,
                Some(DeclRec::Thm { .. }) => field.proof,
                _ => false,
            };
            if !schema {
                return Err(G3Error::ProfileSchemaMismatch { item });
            }
            let disposition = match field.disposition {
                Disposition::RetainedUnsupported => Disposition::RetainedUnsupported,
                _ => Disposition::CheckedProjectionToSlot,
            };
            rows.emit(
                account,
                RowKey::Declaration {
                    category: Category::Projection,
                    name: projection,
                },
                disposition,
                Observation::Declared,
            )?;
            item += 1;
        }
        let constructor = source
            .find_str(account, name, CONSTRUCTOR)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let owner = pick(source, account, space, constructor, item)?;
        let schema = owner.part == CTOR && {
            visit(account, layout::<CtorRec>())?;
            let c = source.ctors()[owner.slot as usize];
            c.induct == name && c.num_fields == class.fields.len() as u64
        };
        if !schema {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        rows.emit(
            account,
            RowKey::Declaration {
                category: Category::Constructor,
                name: constructor,
            },
            Disposition::RepresentationOnlyForThisView,
            Observation::Declared,
        )?;
        item += 1;
        let recursor = source
            .find_str(account, name, b"rec")?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        if pick(source, account, space, recursor, item)?.part != REC {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        rows.emit(
            account,
            RowKey::Declaration {
                category: Category::Recursor,
                name: recursor,
            },
            Disposition::RepresentationOnlyForThisView,
            Observation::Declared,
        )?;
        item += 1;
    }
    for path in HELPERS {
        let name = source
            .find_path(account, path)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let owner = pick(source, account, space, name, item)?;
        if !matches!(
            plain_record(source, account, owner)?,
            Some(DeclRec::Def { .. })
        ) {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        rows.emit(
            account,
            RowKey::Declaration {
                category: Category::Helper,
                name,
            },
            Disposition::CheckedHelperPathToSlot,
            Observation::Declared,
        )?;
        item += 1;
    }
    if item as usize != SELECTED_ROWS {
        return Err(G3Error::EntranceInvariant);
    }
    Ok(())
}

/// The block-complete closure from the selected declarations, to a fixed point.
fn closure(
    source: &CheckedSource<'_>,
    limits: &G3Limits,
    account: &mut Account,
    space: &mut Space,
) -> Result<(), G3Error> {
    let mut next = 0;
    while next < space.queue.len() {
        visit(account, 4 + layout::<Owner>())?;
        let at = space.queue.as_slice()[next] as usize;
        next += 1;
        let owner = space.owner.as_slice()[at];
        visit(account, layout::<DeclRec>())?;
        let record = source.decls()[owner.record as usize];
        match owner.part {
            PLAIN => match record {
                DeclRec::Axiom { ty, .. } | DeclRec::Quot { ty, .. } => {
                    expressions(source, limits, account, space, ty)?;
                }
                DeclRec::Def { ty, value, all, .. }
                | DeclRec::Thm { ty, value, all, .. }
                | DeclRec::Opaque { ty, value, all, .. } => {
                    expressions(source, limits, account, space, ty)?;
                    expressions(source, limits, account, space, value)?;
                    members(source, limits, account, space, all)?;
                }
                DeclRec::Inductive { .. } => return Err(G3Error::EntranceInvariant),
            },
            TYPE => {
                visit(account, layout::<TypeRec>())?;
                let t = source.types()[owner.slot as usize];
                expressions(source, limits, account, space, t.ty)?;
                members(source, limits, account, space, t.all)?;
                members(source, limits, account, space, t.ctors)?;
                siblings(source, limits, account, space, &record)?;
            }
            CTOR => {
                visit(account, layout::<CtorRec>())?;
                let c = source.ctors()[owner.slot as usize];
                expressions(source, limits, account, space, c.ty)?;
                mark(source, limits, account, space, c.induct, true)?;
                siblings(source, limits, account, space, &record)?;
            }
            _ => {
                visit(account, layout::<RecRec>())?;
                let r = source.recs()[owner.slot as usize];
                expressions(source, limits, account, space, r.ty)?;
                members(source, limits, account, space, r.all)?;
                for slot in r.rules.start..r.rules.start + r.rules.len {
                    visit(account, layout::<RuleRec>())?;
                    let rule = source.rules()[slot as usize];
                    mark(source, limits, account, space, rule.ctor, true)?;
                    expressions(source, limits, account, space, rule.rhs)?;
                }
                siblings(source, limits, account, space, &record)?;
            }
        }
    }
    Ok(())
}

/// Counts one reference against its edge bound (`G3CensusResolve`), then reaches its declaration.
fn mark(
    source: &CheckedSource<'_>,
    limits: &G3Limits,
    account: &mut Account,
    space: &mut Space,
    name: u32,
    group: bool,
) -> Result<(), G3Error> {
    let (bound, edges, ceiling) = if group {
        (
            ExternalBound::GroupEdges,
            space.group_edges + 1,
            limits.group_edges,
        )
    } else {
        (
            ExternalBound::DependencyEdges,
            space.dependency_edges + 1,
            limits.dependency_edges,
        )
    };
    account.charge_external(
        Event::G3CensusResolve,
        Debit::work(1),
        &[(bound, edges, ceiling)],
    )?;
    if group {
        space.group_edges = edges;
    } else {
        space.dependency_edges = edges;
    }
    let at =
        locate(source, account, name)?.ok_or(G3Error::MissingDeclarationDependency { name })?;
    visit(account, 1)?;
    if space.state.as_slice()[at] == NONE {
        written(account, 1)?;
        space.state.as_mut_slice()[at] = REACHED;
        append(account, &mut space.queue, at as u32)?;
    }
    Ok(())
}

fn members(
    source: &CheckedSource<'_>,
    limits: &G3Limits,
    account: &mut Account,
    space: &mut Space,
    names: Span,
) -> Result<(), G3Error> {
    for offset in 0..names.len as usize {
        visit(account, 4)?;
        let name = source.children(names)[offset];
        mark(source, limits, account, space, name, true)?;
    }
    Ok(())
}

fn siblings(
    source: &CheckedSource<'_>,
    limits: &G3Limits,
    account: &mut Account,
    space: &mut Space,
    record: &DeclRec,
) -> Result<(), G3Error> {
    let mut found = [(0_u8, 0_u32, 0_u32); 64];
    let count = constants(source, account, record, &mut found)?;
    for &(_, _, name) in &found[..count] {
        mark(source, limits, account, space, name, true)?;
    }
    Ok(())
}

/// Every expression reachable from `root` and not seen before, reaching each constant and
/// projection type name (`G3CensusEdgeVisit` per seen test, stack test and expression visit).
fn expressions(
    source: &CheckedSource<'_>,
    limits: &G3Limits,
    account: &mut Account,
    space: &mut Space,
    root: u32,
) -> Result<(), G3Error> {
    enter(account, space, root)?;
    loop {
        account.charge(
            Event::G3CensusEdgeVisit,
            Debit {
                work: 1,
                read: 4,
                ..Debit::NONE
            },
        )?;
        let Some(at) = space.stack.pop() else {
            return Ok(());
        };
        account.charge(
            Event::G3CensusEdgeVisit,
            Debit {
                work: 1,
                read: layout::<ExprRec>(),
                ..Debit::NONE
            },
        )?;
        match source.exprs()[at as usize] {
            ExprRec::MData { .. } => {
                return Err(G3Error::Input {
                    line: 0,
                    fault: super::InputFault::UnsupportedExpression,
                });
            }
            ExprRec::Const { name, .. } => mark(source, limits, account, space, name, false)?,
            ExprRec::Proj {
                type_name,
                structure,
                ..
            } => {
                mark(source, limits, account, space, type_name, false)?;
                enter(account, space, structure)?;
            }
            ExprRec::App { function, argument } => {
                enter(account, space, function)?;
                enter(account, space, argument)?;
            }
            ExprRec::Lam {
                binder_type, body, ..
            }
            | ExprRec::Pi {
                binder_type, body, ..
            } => {
                enter(account, space, binder_type)?;
                enter(account, space, body)?;
            }
            ExprRec::Let {
                binder_type,
                value,
                body,
                ..
            } => {
                enter(account, space, binder_type)?;
                enter(account, space, value)?;
                enter(account, space, body)?;
            }
            ExprRec::BVar(_) | ExprRec::Sort(_) | ExprRec::NatVal(_) | ExprRec::StrVal(_) => {}
        }
    }
}

fn enter(account: &mut Account, space: &mut Space, expr: u32) -> Result<(), G3Error> {
    account.charge(
        Event::G3CensusEdgeVisit,
        Debit {
            work: 1,
            read: 1,
            ..Debit::NONE
        },
    )?;
    if space.seen.as_slice()[expr as usize] {
        return Ok(());
    }
    written(account, 1)?;
    space.seen.as_mut_slice()[expr as usize] = true;
    append(account, &mut space.stack, expr)
}

/// The artifact rows, six metadata rows per declaration in declaration order, and the header row.
fn metadata(
    source: &CheckedSource<'_>,
    account: &mut Account,
    space: &Space,
    rows: &mut Rows<'_, '_>,
) -> Result<(), G3Error> {
    let artifacts = [
        (ArtifactField::PackageName, Gap::PackageNotExported),
        (ArtifactField::PackageVersion, Gap::PackageNotExported),
        (ArtifactField::ModuleName, Gap::ModuleNotExported),
        (
            ArtifactField::SourceContentHash,
            Gap::SourceContentNotExported,
        ),
        (
            ArtifactField::EnvironmentFingerprint,
            Gap::EnvironmentFingerprintUndecided,
        ),
    ];
    for (field, gap) in artifacts {
        rows.emit(
            account,
            RowKey::Artifact(field),
            Disposition::RetainedUnsupported,
            Observation::Absent(gap),
        )?;
    }
    let qualifiers = Observation::Absent(Gap::ExecutionQualifiersNotExported);
    let unsafe_or = |is_unsafe: bool| {
        if is_unsafe {
            Observation::Present(Fact::Unsafe)
        } else {
            qualifiers
        }
    };
    for slot in 0..space.order.len() {
        visit(account, 4 + layout::<Owner>() + 4 + layout::<DeclRec>())?;
        let at = space.order.as_slice()[slot] as usize;
        let owner = space.owner.as_slice()[at];
        let name = source.declared()[at];
        let record = source.decls()[owner.record as usize];
        let (opaque, execution) = match owner.part {
            TYPE => {
                visit(account, layout::<TypeRec>())?;
                (
                    false,
                    unsafe_or(source.types()[owner.slot as usize].is_unsafe),
                )
            }
            CTOR => {
                visit(account, layout::<CtorRec>())?;
                (
                    false,
                    unsafe_or(source.ctors()[owner.slot as usize].is_unsafe),
                )
            }
            REC => {
                visit(account, layout::<RecRec>())?;
                (
                    false,
                    unsafe_or(source.recs()[owner.slot as usize].is_unsafe),
                )
            }
            _ => match record {
                DeclRec::Axiom { is_unsafe, .. } => (false, unsafe_or(is_unsafe)),
                DeclRec::Def { safety, .. } => (
                    false,
                    match safety {
                        Safety::Safe => qualifiers,
                        Safety::Unsafe => Observation::Present(Fact::Unsafe),
                        Safety::Partial => Observation::Present(Fact::Partial),
                    },
                ),
                DeclRec::Opaque { is_unsafe, .. } => (true, unsafe_or(is_unsafe)),
                DeclRec::Thm { .. } | DeclRec::Quot { .. } => (false, qualifiers),
                DeclRec::Inductive { .. } => return Err(G3Error::EntranceInvariant),
            },
        };
        let observations = [
            (
                DeclarationField::Binders,
                Observation::Absent(Gap::TelescopePolicyUndecided),
            ),
            (
                DeclarationField::Attributes,
                Observation::Absent(Gap::AttributesNotExported),
            ),
            (
                DeclarationField::InstanceMetadata,
                Observation::Absent(Gap::InstanceMetadataNotExported),
            ),
            (
                DeclarationField::NormalizedFingerprint,
                Observation::Absent(Gap::FingerprintContractUndecided),
            ),
            (
                DeclarationField::Transparency,
                if opaque {
                    Observation::Present(Fact::Opaque)
                } else {
                    Observation::Absent(Gap::ReducibilityStatusNotExported)
                },
            ),
            (DeclarationField::ExecutionStatus, execution),
        ];
        for (field, observation) in observations {
            rows.emit(
                account,
                RowKey::DeclarationMetadata { name, field },
                Disposition::RetainedUnsupported,
                observation,
            )?;
        }
    }
    rows.emit(
        account,
        RowKey::ExportHeader,
        Disposition::RepresentationOnlyForThisView,
        Observation::ExportHeader,
    )
}

/// The checker's own role enumeration: every expression of the raw arena is read; a Lambda or Pi
/// reads its binder type and, for an application, the immediate function; a constant function is
/// compared with both marker names. Nothing is reduced and no spine is walked.
fn roles(
    source: &CheckedSource<'_>,
    account: &mut Account,
    rows: &mut Rows<'_, '_>,
) -> Result<(), G3Error> {
    let out_param = source.find_path(account, &[OUT_PARAM])?;
    let semi_out_param = source.find_path(account, &[SEMI_OUT_PARAM])?;
    let exprs = source.exprs();
    for expression in 0..exprs.len() as u32 {
        visit(account, layout::<ExprRec>())?;
        let binder_type = match exprs[expression as usize] {
            ExprRec::Lam { binder_type, .. } | ExprRec::Pi { binder_type, .. } => binder_type,
            _ => continue,
        };
        visit(account, layout::<ExprRec>())?;
        let marker = match exprs[binder_type as usize] {
            ExprRec::App { function, .. } => {
                visit(account, layout::<ExprRec>())?;
                match exprs[function as usize] {
                    ExprRec::Const { name, .. } => Some((function, name)),
                    _ => None,
                }
            }
            _ => None,
        };
        let absent = (
            Disposition::RetainedUnsupported,
            Observation::Absent(Gap::StructureAndClassInfoNotExported),
        );
        let (disposition, observation) = match marker {
            Some((_, name)) => {
                account.charge(
                    Event::G3CensusRecordVisit,
                    Debit {
                        work: 1,
                        compare: 16,
                        ..Debit::NONE
                    },
                )?;
                if Some(name) == out_param {
                    (
                        Disposition::RepresentationOnlyForThisView,
                        Observation::Present(Fact::OutParam),
                    )
                } else if Some(name) == semi_out_param {
                    (
                        Disposition::RepresentationOnlyForThisView,
                        Observation::Present(Fact::SemiOutParam),
                    )
                } else {
                    absent
                }
            }
            None => absent,
        };
        rows.emit(
            account,
            RowKey::Role {
                expression,
                binder_type,
                marker,
            },
            disposition,
            observation,
        )?;
    }
    Ok(())
}

// ---- rederivation -----------------------------------------------------------------------------

/// One output context of the checker: the class, its constructor, the bound universe parameter and
/// the abstract carrier and receiver of a checker-local token.
#[derive(Clone, Copy, Debug)]
struct Frame {
    token: u32,
    index: usize,
    class: u32,
    ctor: CtorInfo,
    level: u32,
    successor: u32,
    carrier: u32,
    receiver: u32,
    sort: u32,
    application: u32,
}

/// One rederived output: its frame, field types, evidence and law templates with their slots.
struct Derived {
    frame: Frame,
    types: Vec<u32>,
    evidence: Evidence,
    laws: Vec<(LawTemplate, Vec<u32>)>,
}

/// The expected objects of one output in the checker's scratch pool.
struct Built {
    templates: Vec<Key>,
    structure: Key,
    populations: [u64; 3],
    declaration: Key,
}

struct Rederive<'s, 'a> {
    machine: Machine<'s, 'a>,
    limits: G3Limits,
    held: u64,
    classes: [u32; 6],
    equality: u32,
    /// The `autoParam` wrapper, the `OfNat.ofNat` plumbing and `Nat`, or `EMPTY`.
    auto_param: u32,
    of_nat: u32,
    nat: u32,
    /// Each output class's checked constructor binders, carrier first.
    binders: [Vec<(u32, Binder)>; 2],
    pool: ContentPool,
    formed: Vec<FormedStructure>,
    derived: Vec<Derived>,
    paths: Vec<HelperPath>,
    built: Vec<Built>,
}

/// The checker's own unfold list, sorted by charged insertion: the plumbing definitions and every
/// data-field projection the profile selects.
fn unfold(source: &CheckedSource<'_>, account: &mut Account) -> Result<(Vec<u32>, u64), G3Error> {
    let mut count = UNFOLD_PLUMBING.len();
    for class in &CLASSES {
        for field in class.fields {
            if !field.proof && field.disposition != Disposition::RetainedUnsupported {
                count += 1;
            }
        }
    }
    let bytes = 4 * count as u64;
    account.reserve(Event::G3TranslateReserve, bytes)?;
    let mut names = Vec::new();
    if names.try_reserve_exact(count).is_err() {
        account.release(bytes);
        return Err(G3Error::AllocationFailed { bytes });
    }
    match collect(source, account, &mut names) {
        Ok(()) => Ok((names, bytes)),
        Err(error) => {
            drop(names);
            account.release(bytes);
            Err(error)
        }
    }
}

/// Appends `name` and moves it into place: each step compares two entries and, when they are out
/// of order, swaps them. A repeated name refuses.
fn insert_name(account: &mut Account, names: &mut Vec<u32>, name: u32) -> Result<(), G3Error> {
    account.charge(
        Event::G3TranslateWrite,
        Debit {
            work: 1,
            output: 4,
            ..Debit::NONE
        },
    )?;
    if names.len() == names.capacity() {
        return Err(G3Error::EntranceInvariant);
    }
    names.push(name);
    let mut at = names.len() - 1;
    while at > 0 {
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: 8,
                compare: 8,
                ..Debit::NONE
            },
        )?;
        match names[at - 1].cmp(&names[at]) {
            Ordering::Less => break,
            Ordering::Equal => return Err(G3Error::EntranceInvariant),
            Ordering::Greater => {
                account.charge(
                    Event::G3TranslateWrite,
                    Debit {
                        work: 1,
                        output: 8,
                        ..Debit::NONE
                    },
                )?;
                names.swap(at - 1, at);
                at -= 1;
            }
        }
    }
    Ok(())
}

fn collect(
    source: &CheckedSource<'_>,
    account: &mut Account,
    names: &mut Vec<u32>,
) -> Result<(), G3Error> {
    for (index, path) in UNFOLD_PLUMBING.iter().enumerate() {
        let name = source
            .find_path(account, path)?
            .ok_or(G3Error::ProfileNameMissing {
                item: 0x2000 | index as u32,
            })?;
        insert_name(account, names, name)?;
    }
    for (index, class) in CLASSES.iter().enumerate() {
        let owner = source
            .find_path(account, class.name)?
            .ok_or(G3Error::ProfileNameMissing {
                item: super::profile::item(index, 0xFF),
            })?;
        for (field_index, field) in class.fields.iter().enumerate() {
            if field.proof || field.disposition == Disposition::RetainedUnsupported {
                continue;
            }
            let name = source.find_str(account, owner, field.segment)?.ok_or(
                G3Error::ProfileNameMissing {
                    item: super::profile::item(index, field_index as u64),
                },
            )?;
            insert_name(account, names, name)?;
        }
    }
    Ok(())
}

/// One read of a checker vector entry (`G3TranslateFieldCheck`: W 1, R its layout), before it.
fn read_at<T: Copy>(account: &mut Account, items: &[T], at: usize) -> Result<T, G3Error> {
    if at >= items.len() {
        return Err(G3Error::EntranceInvariant);
    }
    account.charge(
        Event::G3TranslateFieldCheck,
        Debit {
            work: 1,
            read: size_of::<T>() as u64,
            ..Debit::NONE
        },
    )?;
    Ok(items[at])
}

/// The first entry of a source child span (`G3TranslateFieldCheck`: W 1, R 4), before it.
fn first(source: &CheckedSource<'_>, account: &mut Account, span: Span) -> Result<u32, G3Error> {
    if span.len == 0 {
        return Err(G3Error::EntranceInvariant);
    }
    account.charge(
        Event::G3TranslateFieldCheck,
        Debit {
            work: 1,
            read: 4,
            ..Debit::NONE
        },
    )?;
    Ok(source.children(span)[0])
}

/// One source expression record, read and compared complete (`G3TranslateFieldCheck`: W 1,
/// R |ExprRec|, C 2|ExprRec|) before it is matched.
fn syntax(source: &CheckedSource<'_>, account: &mut Account, at: u32) -> Result<ExprRec, G3Error> {
    if at as usize >= source.exprs().len() {
        return Err(G3Error::EntranceInvariant);
    }
    account.charge(
        Event::G3TranslateFieldCheck,
        Debit {
            work: 1,
            read: size_of::<ExprRec>() as u64,
            compare: 2 * size_of::<ExprRec>() as u64,
            ..Debit::NONE
        },
    )?;
    Ok(source.exprs()[at as usize])
}

/// One scoped identity comparison (B128-1): `width` bytes, complete on both sides, charged under
/// `event` (W 1, C `width`) before `equal` is evaluated.
pub(super) fn scoped(
    account: &mut Account,
    event: Event,
    width: u64,
    equal: impl FnOnce() -> bool,
) -> Result<bool, G3Error> {
    account.charge(
        event,
        Debit {
            work: 1,
            compare: width,
            ..Debit::NONE
        },
    )?;
    Ok(equal())
}

/// The output slot whose class, field, dictionary and dictionary field are `key` (B128-1): each
/// candidate is read whole (R |OperationSlot|) and its four key fields compared complete on both
/// sides (C 2 x (4 + 8 + 4 + 8) = 48) before the comparison (`G3TranslateTerm`: W 1 each). Every
/// candidate is compared; the first that matches gives its slot and arity.
pub(super) fn path_slot(
    account: &mut Account,
    slots: &[OperationSlot],
    key: (u32, u64, u32, u64),
) -> Result<Option<(u32, u32)>, G3Error> {
    let mut found = None;
    for (at, candidate) in slots.iter().enumerate() {
        account.charge(
            Event::G3TranslateTerm,
            Debit {
                work: 1,
                read: size_of::<OperationSlot>() as u64,
                compare: 2 * (4 + 8 + 4 + 8),
                ..Debit::NONE
            },
        )?;
        let candidate_key = (
            candidate.class,
            candidate.field,
            candidate.dictionary,
            candidate.dictionary_field,
        );
        if candidate_key == key && found.is_none() {
            found = Some((at as u32, candidate.arity));
        }
    }
    Ok(found)
}

/// A declaring block's single constructor record, on the checker's own path (C162-1): read with its
/// layout and compared with the selected constructor whose schema was checked, every field complete
/// on both sides, before the comparison (`G3TranslateFieldCheck`: W 1, R |CtorRec|, C 90: name,
/// inductive and type 4 + 4 each; constructor index, parameter and field counts 8 + 8 each;
/// universe-parameter span 8 + 8; unsafe flag 1 + 1). The index must be 0. Anything else refuses
/// `ProfileSchemaMismatch` at `item`.
pub(super) fn constructor_member(
    source: &CheckedSource<'_>,
    account: &mut Account,
    ctors: Span,
    selected: &CtorInfo,
    item: u32,
) -> Result<(), G3Error> {
    if ctors.len != 1 || ctors.start as usize >= source.ctors().len() {
        return Err(G3Error::ProfileSchemaMismatch { item });
    }
    account.charge(
        Event::G3TranslateFieldCheck,
        Debit {
            work: 1,
            read: size_of::<CtorRec>() as u64,
            compare: 2 * (4 + 4 + 4 + 8 + 8 + 8 + 8 + 1),
            ..Debit::NONE
        },
    )?;
    let member: CtorRec = source.ctors()[ctors.start as usize];
    let same = (member.name, member.induct, member.ty, member.level_params)
        == (
            selected.name,
            selected.induct,
            selected.ty,
            selected.level_params,
        )
        && (member.cidx, member.num_params, member.num_fields)
            == (0, selected.num_params, selected.num_fields)
        && member.is_unsafe == selected.is_unsafe;
    if !same {
        return Err(G3Error::ProfileSchemaMismatch { item });
    }
    Ok(())
}

/// An exact copy of `items` (B128-6): its source entries are read before they are copied
/// (`G3TranslateFieldCheck`: W 1, R n|T|); then its storage is reserved (`G3TranslateReserve`,
/// counted in `held`) and written (`G3TranslateWrite`: W 1, O n|T|) before it is allocated.
pub(super) fn copied<T: Clone>(
    account: &mut Account,
    held: &mut u64,
    items: &[T],
) -> Result<Vec<T>, G3Error> {
    let bytes = (items.len() * size_of::<T>()) as u64;
    account.charge(
        Event::G3TranslateFieldCheck,
        Debit {
            work: 1,
            read: bytes,
            ..Debit::NONE
        },
    )?;
    account.reserve(Event::G3TranslateReserve, bytes)?;
    *held += bytes;
    account.charge(
        Event::G3TranslateWrite,
        Debit {
            work: 1,
            output: bytes,
            ..Debit::NONE
        },
    )?;
    let mut copy = Vec::new();
    if copy.try_reserve_exact(items.len()).is_err() {
        return Err(G3Error::AllocationFailed { bytes });
    }
    copy.extend_from_slice(items);
    Ok(copy)
}

/// Rewrites output slots into formal operation positions in `used`, on the checker's own path:
/// each node is read and rewritten (`G3TranslateWrite`: W 1, R and O |Term|). An application
/// compares every used slot with its own (`G3TranslateFieldCheck`: W 1, R 4, C 8 each, before the
/// comparison), reserves only its children's capacity (`G3TranslateReserve`, counted in `held`;
/// each child's own rewrite writes it, B125-2) and pays every child's owning move
/// (`G3TranslateWrite`: W n, R n|Term|) before the first is moved (B128-6).
pub(super) fn formal_term(
    account: &mut Account,
    held: &mut u64,
    term: Term,
    used: &[u32],
) -> Result<Term, G3Error> {
    account.charge(
        Event::G3TranslateWrite,
        Debit {
            work: 1,
            read: size_of::<Term>() as u64,
            output: size_of::<Term>() as u64,
            ..Debit::NONE
        },
    )?;
    let (slot, arguments) = match term {
        Term::App(slot, arguments) => (slot, arguments),
        Term::Var(index) => return Ok(Term::Var(index)),
    };
    let mut position = None;
    for (at, entry) in used.iter().enumerate() {
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: 4,
                compare: 8,
                ..Debit::NONE
            },
        )?;
        if *entry == slot && position.is_none() {
            position = Some(at as u32);
        }
    }
    let position = position.ok_or(G3Error::EntranceInvariant)?;
    let bytes = (arguments.len() * size_of::<Term>()) as u64;
    account.reserve(Event::G3TranslateReserve, bytes)?;
    *held += bytes;
    let mut rewritten = Vec::new();
    if rewritten.try_reserve_exact(arguments.len()).is_err() {
        return Err(G3Error::AllocationFailed { bytes });
    }
    account.charge(
        Event::G3TranslateWrite,
        Debit {
            work: arguments.len() as u64,
            read: bytes,
            ..Debit::NONE
        },
    )?;
    for argument in arguments {
        rewritten.push(formal_term(account, held, argument, used)?);
    }
    Ok(Term::App(position, rewritten))
}

/// Scans every dictionary class, retaining the first match. Each scalar is loaded only after
/// its existing W1/R4/C8 grant (C165-1/B130-2); the isolated seam adds no charge or early exit.
pub(super) fn dictionary_class(
    account: &mut Account,
    classes: &[u32],
    name: u32,
) -> Result<Option<usize>, G3Error> {
    let mut position = None;
    for (index, class) in classes.iter().enumerate() {
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: 4,
                compare: 8,
                ..Debit::NONE
            },
        )?;
        if *class == name && position.is_none() {
            position = Some(index);
        }
    }
    Ok(position)
}

/// The five selected evidence values, copied after one Read grant and carried through sizing and
/// encoding (B130-3). Native counts are cached; the encoded count headers remain u32.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct EvidenceMetadata {
    pub(super) class: u32,
    pub(super) fields: u64,
    pub(super) operations: usize,
    pub(super) laws: usize,
    pub(super) binders: usize,
}

#[allow(clippy::ptr_arg)] // Borrow the Vec header; slice coercion would read its length before the grant.
pub(super) fn evidence_metadata(
    account: &mut Account,
    evidence: &Evidence,
    binders: &Vec<(u32, Binder)>,
) -> Result<EvidenceMetadata, G3Error> {
    account.charge(
        Event::G3ReplayWrite,
        Debit {
            work: 1,
            read: 4 + 8 + 3 * size_of::<usize>() as u64,
            ..Debit::NONE
        },
    )?;
    Ok(EvidenceMetadata {
        class: evidence.class,
        fields: evidence.fields,
        operations: evidence.operations.len(),
        laws: evidence.laws.len(),
        binders: binders.len(),
    })
}

/// The first `count` of eight zeros: formal sort 0 for each variable or argument.
fn zeros(count: u32) -> Option<&'static [u32]> {
    const ZEROS: &[u32] = &[0; 8];
    ZEROS.get(..count as usize)
}

impl<'s, 'a> Rederive<'s, 'a> {
    fn open(
        source: &'s CheckedSource<'a>,
        limits: &G3Limits,
        account: &mut Account,
    ) -> Result<Rederive<'s, 'a>, G3Error> {
        let (names, bytes) = unfold(source, account)?;
        let machine = Machine::new(source, limits, &names, account);
        drop(names);
        account.release(bytes);
        let machine = machine?;
        let pool = match ContentPool::with_capacity(account, 10) {
            Ok(pool) => pool,
            Err(error) => {
                machine.release(account);
                return Err(error.into());
            }
        };
        Ok(Rederive {
            machine,
            limits: *limits,
            held: 0,
            classes: [0; 6],
            equality: 0,
            auto_param: EMPTY,
            of_nat: EMPTY,
            nat: EMPTY,
            binders: [Vec::new(), Vec::new()],
            pool,
            formed: Vec::new(),
            derived: Vec::new(),
            paths: Vec::new(),
            built: Vec::new(),
        })
    }

    /// Releases the formed structures, the scratch pool, the evaluator and every held vector, in
    /// that order, each after its values are disposed of.
    fn release(self, account: &mut Account) {
        let Rederive {
            machine,
            held,
            binders,
            pool,
            formed,
            derived,
            paths,
            built,
            ..
        } = self;
        for structure in formed {
            structure.release(account);
        }
        pool.release(account);
        machine.release(account);
        drop((binders, derived, paths, built));
        account.release(held);
    }

    fn source(&self) -> &'s CheckedSource<'a> {
        self.machine.source()
    }

    /// Reserves `bytes` of the checker's typed storage and charges its write.
    fn hold(&mut self, account: &mut Account, bytes: u64) -> Result<(), G3Error> {
        account.reserve(Event::G3TranslateReserve, bytes)?;
        self.held += bytes;
        account.charge(
            Event::G3TranslateWrite,
            Debit {
                work: 1,
                output: bytes,
                ..Debit::NONE
            },
        )?;
        Ok(())
    }

    /// An exact vector for `count` items of `T`, held before it is allocated.
    fn room<T>(&mut self, account: &mut Account, count: usize) -> Result<Vec<T>, G3Error> {
        let bytes = (count * size_of::<T>()) as u64;
        self.hold(account, bytes)?;
        let mut items = Vec::new();
        if items.try_reserve_exact(count).is_err() {
            return Err(G3Error::AllocationFailed { bytes });
        }
        Ok(items)
    }

    /// An exact vector for `count` items of `T` whose entries are each written under their own
    /// charge: only its capacity is held before it is allocated, and that reservation writes nothing
    /// (B125-2).
    fn capacity<T>(&mut self, account: &mut Account, count: usize) -> Result<Vec<T>, G3Error> {
        let bytes = (count * size_of::<T>()) as u64;
        account.reserve(Event::G3TranslateReserve, bytes)?;
        self.held += bytes;
        let mut items = Vec::new();
        if items.try_reserve_exact(count).is_err() {
            return Err(G3Error::AllocationFailed { bytes });
        }
        Ok(items)
    }

    /// An exact copy of `items` held with the checker's typed storage (`copied`).
    fn copy<T: Clone>(&mut self, account: &mut Account, items: &[T]) -> Result<Vec<T>, G3Error> {
        copied(account, &mut self.held, items)
    }

    fn run(&mut self, account: &mut Account) -> Result<(), G3Error> {
        for (index, class) in CLASSES.iter().enumerate() {
            self.classes[index] = self.source().find_path(account, class.name)?.ok_or(
                G3Error::ProfileNameMissing {
                    item: super::profile::item(index, 0xFF),
                },
            )?;
        }
        self.equality = self
            .source()
            .find_path(account, EQUALITY)?
            .ok_or(G3Error::ProfileNameMissing { item: 0x2100 })?;
        self.auto_param = self
            .source()
            .find_path(account, AUTO_PARAM)?
            .unwrap_or(EMPTY);
        self.of_nat = self.source().find_path(account, OF_NAT)?.unwrap_or(EMPTY);
        self.nat = self.source().find_path(account, NAT)?.unwrap_or(EMPTY);
        // Every selected class's schema and binder modes, before any output.
        for index in 0..CLASSES.len() {
            self.class_schema(account, index)?;
        }
        self.derived = self.room(account, OUTPUTS.len())?;
        for (output, profile) in OUTPUTS.iter().enumerate() {
            let derived = self.output(account, profile.class, TOKEN + output as u32, output)?;
            self.derived.push(derived);
        }
        self.helpers(account)?;
        self.build(account)
    }

    // ---- class schemas ---------------------------------------------------------------------------

    /// One selected class's schema, read on the checker's own path: the class's type record names
    /// exactly one universe parameter `u` and the single constructor `<class>.mk`, which belongs to
    /// it with one parameter, the profile's field count and one universe parameter, and is safe;
    /// its declaring block is exactly that type, constructor and recursor (`block`); the class type
    /// is literally `Pi (_ : Sort l), Sort l'` with both levels `Succ u` (read as syntax and never
    /// reduced, so a definitional variant refuses here); each constructor binder, carrier first,
    /// has the profile's mode; and a constructor with a shaped field has exactly that syntax
    /// (`shapes`). An output class's binders are kept, each written once into a vector of which
    /// only the capacity is held (B125-2).
    fn class_schema(&mut self, account: &mut Account, index: usize) -> Result<(), G3Error> {
        let class = self.classes[index];
        let item = super::profile::item(index, 0xFF);
        let schema = move || G3Error::ProfileSchemaMismatch { item };
        let ctor_name = self
            .source()
            .find_str(account, class, CONSTRUCTOR)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let info = self.machine.type_info(class, account)?.ok_or_else(schema)?;
        let ctor = self.machine.ctor(ctor_name, account)?.ok_or_else(schema)?;
        let fields = CLASSES[index].fields;
        if info.level_params.len != 1
            || info.ctor != ctor_name
            || ctor.induct != class
            || ctor.num_params != 1
            || ctor.num_fields != fields.len() as u64
            || ctor.level_count != 1
            || ctor.is_unsafe
        {
            return Err(schema());
        }
        self.block(account, index, info.record, ctor)?;
        let parameter = first(self.source(), account, info.level_params)?;
        // The class type's three expression records, read before they are matched.
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 3,
                read: 3 * size_of::<ExprRec>() as u64,
                ..Debit::NONE
            },
        )?;
        let exprs = self.source().exprs();
        let ExprRec::Pi {
            binder_type, body, ..
        } = exprs[info.ty as usize]
        else {
            return Err(schema());
        };
        let (ExprRec::Sort(domain), ExprRec::Sort(codomain)) =
            (exprs[binder_type as usize], exprs[body as usize])
        else {
            return Err(schema());
        };
        let m = &mut self.machine;
        let level = m.new_level(account, Lvl::Param(parameter))?;
        let successor = m.new_level(account, Lvl::Succ(level))?;
        for source_level in [domain, codomain] {
            let evaluated = m.eval_level(account, source_level, EMPTY)?;
            if !m.same_level(account, evaluated, successor)? {
                return Err(schema());
            }
        }
        // The constructor's binders, carrier first, each read and its mode compared once.
        let output = OUTPUTS.iter().position(|output| output.class == index);
        let count = 1 + fields.len();
        let mut binders = match output {
            Some(_) => self.capacity(account, count)?,
            None => Vec::new(),
        };
        let mut expr = ctor.ty;
        for binder in 0..count {
            account.charge(
                Event::G3TranslateTelescope,
                Debit {
                    work: 1,
                    read: size_of::<ExprRec>() as u64,
                    compare: 2,
                    ..Debit::NONE
                },
            )?;
            let (expected, item) = match binder {
                0 => (CARRIER_MODE, item),
                field => (
                    fields[field - 1].mode,
                    super::profile::item(index, (field - 1) as u64),
                ),
            };
            let ExprRec::Pi {
                name,
                info: mode,
                body,
                ..
            } = self.source().exprs()[expr as usize]
            else {
                return Err(G3Error::ProfileSchemaMismatch { item });
            };
            if mode != expected {
                return Err(G3Error::ProfileSchemaMismatch { item });
            }
            if output.is_some() {
                account.charge(
                    Event::G3TranslateTelescope,
                    Debit {
                        work: 1,
                        output: size_of::<(u32, Binder)>() as u64,
                        ..Debit::NONE
                    },
                )?;
                binders.push((name, mode));
            }
            expr = body;
        }
        if let Some(output) = output {
            self.binders[output] = binders;
        }
        if fields.iter().any(|field| field.shape.is_some()) {
            self.shapes(account, index, ctor)?;
        }
        Ok(())
    }

    /// The class's declaring block, read on the checker's own path: exactly this one type, its
    /// single constructor and its single recursor `<class>.rec`. The type has one parameter, no
    /// index, no nesting, a one-member group and the one constructor, and is neither recursive,
    /// reflexive nor unsafe. The block's own constructor record is the constructor `ctor` whose
    /// schema was checked (C162-1, `constructor_member`). The recursor belongs to the class alone,
    /// with one parameter, no index, one motive, one minor premise, `RECURSOR_UNIVERSES` universe
    /// parameters and no K rule, and is safe; its one rule is the constructor's with the profile's
    /// field count. Each record is read with its layout, and its compared fields are priced complete
    /// on both sides (`G3TranslateFieldCheck`), before they are compared.
    fn block(
        &mut self,
        account: &mut Account,
        index: usize,
        record: u32,
        ctor: CtorInfo,
    ) -> Result<(), G3Error> {
        let class = self.classes[index];
        let item = super::profile::item(index, 0xFF);
        let schema = move || G3Error::ProfileSchemaMismatch { item };
        let source = self.source();
        let recursor = source
            .find_str(account, class, RECURSOR)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        // The declaration record and its three part counts (4 + 4 each).
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: size_of::<DeclRec>() as u64,
                compare: 3 * 8,
                ..Debit::NONE
            },
        )?;
        let DeclRec::Inductive { types, ctors, recs } = source.decls()[record as usize] else {
            return Err(schema());
        };
        if types.len != 1 || ctors.len != 1 || recs.len != 1 {
            return Err(schema());
        }
        // The type record: its name (4 + 4); parameter, index and nesting counts (8 + 8 each);
        // three flags (1 + 1 each); its group and constructor-list lengths (4 + 4 each). Then its
        // group's one member and its one constructor entry (R 4, C 4 + 4 each).
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: size_of::<TypeRec>() as u64,
                compare: 8 + 3 * 16 + 3 * 2 + 2 * 8,
                ..Debit::NONE
            },
        )?;
        let ty = source.types()[types.start as usize];
        if ty.name != class
            || ty.num_params != 1
            || ty.num_indices != 0
            || ty.num_nested != 0
            || ty.is_rec
            || ty.is_reflexive
            || ty.is_unsafe
            || ty.all.len != 1
            || ty.ctors.len != 1
        {
            return Err(schema());
        }
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 2,
                read: 8,
                compare: 16,
                ..Debit::NONE
            },
        )?;
        if source.children(ty.all)[0] != class || source.children(ty.ctors)[0] != ctor.name {
            return Err(schema());
        }
        constructor_member(source, account, ctors, &ctor, item)?;
        // The recursor record: its name (4 + 4); parameter, index, motive and minor counts (8 + 8
        // each); its universe, group and rule-list lengths (4 + 4 each); two flags (1 + 1 each).
        // Then its group's one member (R 4, C 4 + 4).
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: size_of::<RecRec>() as u64,
                compare: 8 + 4 * 16 + 3 * 8 + 2 * 2,
                ..Debit::NONE
            },
        )?;
        let rec = source.recs()[recs.start as usize];
        if rec.name != recursor
            || rec.num_params != 1
            || rec.num_indices != 0
            || rec.num_motives != 1
            || rec.num_minors != 1
            || rec.level_params.len != RECURSOR_UNIVERSES
            || rec.all.len != 1
            || rec.rules.len != 1
            || rec.k
            || rec.is_unsafe
        {
            return Err(schema());
        }
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: 4,
                compare: 8,
                ..Debit::NONE
            },
        )?;
        if source.children(rec.all)[0] != class {
            return Err(schema());
        }
        // Its one rule: the constructor (4 + 4) and the field count (8 + 8).
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: size_of::<RuleRec>() as u64,
                compare: 8 + 16,
                ..Debit::NONE
            },
        )?;
        let rule = source.rules()[rec.rules.start as usize];
        if rule.ctor != ctor.name || rule.nfields != CLASSES[index].fields.len() as u64 {
            return Err(schema());
        }
        Ok(())
    }

    /// A constructor with a shaped data field, read as syntax on the checker's own path and never
    /// reduced (a definitional variant refuses here): the carrier binder's type is `Sort l` with `l`
    /// exactly `Succ u` for the constructor's own universe parameter `u`; shaped field `j`'s type is
    /// ordinary binders whose domains are exactly `Nat` with no universe argument or the carrier
    /// (`BVar (j + k)` under the first `k` of them), ending in the carrier (`BVar (j + n)` after all
    /// `n`); and the result is `<class>.{u}` applied to the carrier (`BVar` of the field count). Each
    /// record is read and compared complete (`syntax`) before it is matched; anything else refuses
    /// `ProfileSchemaMismatch` at the field, or at the class for the carrier and the result.
    fn shapes(
        &mut self,
        account: &mut Account,
        index: usize,
        ctor: CtorInfo,
    ) -> Result<(), G3Error> {
        let class = self.classes[index];
        let class_item = super::profile::item(index, 0xFF);
        let fields = CLASSES[index].fields;
        let nat = self.nat;
        let source = self.source();
        let parameter = first(source, account, ctor.level_params)?;
        let m = &mut self.machine;
        let level = m.new_level(account, Lvl::Param(parameter))?;
        let successor = m.new_level(account, Lvl::Succ(level))?;
        // The carrier binder, `Pi (carrier : Sort (Succ u))`.
        let ExprRec::Pi {
            binder_type, body, ..
        } = syntax(source, account, ctor.ty)?
        else {
            return Err(G3Error::ProfileSchemaMismatch { item: class_item });
        };
        let ExprRec::Sort(sort) = syntax(source, account, binder_type)? else {
            return Err(G3Error::ProfileSchemaMismatch { item: class_item });
        };
        let evaluated = m.eval_level(account, sort, EMPTY)?;
        if !m.same_level(account, evaluated, successor)? {
            return Err(G3Error::ProfileSchemaMismatch { item: class_item });
        }
        let mut telescope = body;
        for (at, field) in fields.iter().enumerate() {
            let item = super::profile::item(index, at as u64);
            let ExprRec::Pi {
                binder_type, body, ..
            } = syntax(source, account, telescope)?
            else {
                return Err(G3Error::ProfileSchemaMismatch { item });
            };
            if let Some(shape) = field.shape {
                let mut inner = binder_type;
                for (depth, &domain) in shape.iter().enumerate() {
                    let ExprRec::Pi {
                        binder_type: found,
                        body,
                        info,
                        ..
                    } = syntax(source, account, inner)?
                    else {
                        return Err(G3Error::ProfileSchemaMismatch { item });
                    };
                    let holds = info == LAW_BINDER_MODE
                        && match (domain, syntax(source, account, found)?) {
                            (Domain::Nat, ExprRec::Const { name, levels }) => {
                                nat != EMPTY && name == nat && levels.len == 0
                            }
                            (Domain::Carrier, ExprRec::BVar(bound)) => bound == (at + depth) as u64,
                            _ => false,
                        };
                    if !holds {
                        return Err(G3Error::ProfileSchemaMismatch { item });
                    }
                    inner = body;
                }
                if syntax(source, account, inner)? != ExprRec::BVar((at + shape.len()) as u64) {
                    return Err(G3Error::ProfileSchemaMismatch { item });
                }
            }
            telescope = body;
        }
        // The result, `<class>.{u} carrier`.
        let ExprRec::App { function, argument } = syntax(source, account, telescope)? else {
            return Err(G3Error::ProfileSchemaMismatch { item: class_item });
        };
        let ExprRec::Const { name, levels } = syntax(source, account, function)? else {
            return Err(G3Error::ProfileSchemaMismatch { item: class_item });
        };
        if name != class
            || levels.len != 1
            || syntax(source, account, argument)? != ExprRec::BVar(fields.len() as u64)
        {
            return Err(G3Error::ProfileSchemaMismatch { item: class_item });
        }
        let applied_level = first(source, account, levels)?;
        let evaluated = m.eval_level(account, applied_level, EMPTY)?;
        if !m.same_level(account, evaluated, level)? {
            return Err(G3Error::ProfileSchemaMismatch { item: class_item });
        }
        Ok(())
    }

    /// A retained output field, identified by its profile rule before it is left out: an instance
    /// field's type is exactly its class applied to this carrier at this universe (compared as one
    /// application); an `autoParam` field is that wrapper, never unfolded, around its own tactic and
    /// a statement of the profile's schema that mentions the receiver's named field (`wrapped`).
    fn retained(
        &mut self,
        account: &mut Account,
        frame: &Frame,
        field: usize,
        field_type: u32,
        item: u32,
    ) -> Result<(), G3Error> {
        let rule = CLASSES[frame.index].fields[field].exclusion;
        let holds = match rule {
            Exclusion::Dictionary { class } => {
                let class = *self
                    .classes
                    .get(class)
                    .ok_or(G3Error::ProfileSchemaMismatch { item })?;
                let m = &mut self.machine;
                let expected = applied(m, account, class, frame.level, frame.carrier)?;
                m.same(account, field_type, expected)?
            }
            Exclusion::AutoParamOn { .. } => {
                self.wrapped(account, frame, field, field_type, item)?
            }
            Exclusion::None => false,
        };
        if !holds {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        Ok(())
    }

    /// An `autoParam` field, read on the checker's own path: the wrapper, never unfolded, at
    /// universe zero (a proposition), applied to a statement and to exactly the field's own tactic
    /// constant `<class>.<segment>._autoParam` with no universe or argument. The statement mentions
    /// the receiver's named field and is ordinary binders of exactly the profile's domains ending in
    /// the carrier's equality at `Succ u`, both sides checked at the carrier. Each head's name and
    /// counts are compared complete (`G3TranslateFieldCheck`: W 1, C 3 * 8) and each binder's mode
    /// (W 1, C 2|Binder|) before they are matched.
    fn wrapped(
        &mut self,
        account: &mut Account,
        frame: &Frame,
        field: usize,
        field_type: u32,
        item: u32,
    ) -> Result<bool, G3Error> {
        let retained = CLASSES[frame.index].fields[field];
        let Exclusion::AutoParamOn {
            field: named,
            statement,
        } = retained.exclusion
        else {
            return Err(G3Error::EntranceInvariant);
        };
        let projection = self
            .source()
            .find_str(account, frame.class, retained.segment)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let tactic = self
            .source()
            .find_str(account, projection, AUTO_PARAM_TACTIC)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        if self.auto_param == EMPTY {
            return Ok(false);
        }
        let (wrapper, equality, nat) = (self.auto_param, self.equality, self.nat);
        let heads = Debit {
            work: 1,
            compare: 3 * 8,
            ..Debit::NONE
        };
        let m = &mut self.machine;
        let normal = m.whnf(account, field_type)?;
        let Val::Neutral {
            head: Head::Const { name, levels },
            args,
        } = m.value(account, normal)?
        else {
            return Ok(false);
        };
        account.charge(Event::G3TranslateFieldCheck, heads)?;
        if name != wrapper || levels.len != 1 || args.len != 2 {
            return Ok(false);
        }
        let level = m.level_at(account, levels, 0)?;
        let zero = m.new_level(account, Lvl::Zero)?;
        if !m.same_level(account, level, zero)? {
            return Ok(false);
        }
        let argument = m.arg(account, args, 1)?;
        let found = m.value(account, argument)?;
        account.charge(Event::G3TranslateFieldCheck, heads)?;
        let exact = matches!(
            found,
            Val::Neutral {
                head: Head::Const { name, levels },
                args,
            } if name == tactic && levels.len == 0 && args.len == 0
        );
        if !exact {
            return Ok(false);
        }
        let mut body = m.arg(account, args, 0)?;
        if !m.mentions(
            account,
            body,
            frame.class,
            named,
            Local::Receiver(frame.token),
        )? {
            return Ok(false);
        }
        for &domain in statement {
            let normal = m.whnf(account, body)?;
            if !matches!(m.value(account, normal)?, Val::Pi { .. }) {
                return Ok(false);
            }
            let mode = m.binder_mode(account, normal)?;
            account.charge(
                Event::G3TranslateFieldCheck,
                Debit {
                    work: 1,
                    compare: 2 * size_of::<Binder>() as u64,
                    ..Debit::NONE
                },
            )?;
            if mode != LAW_BINDER_MODE {
                return Ok(false);
            }
            let found = m.domain(account, normal)?;
            let expected = match domain {
                Domain::Carrier => frame.carrier,
                Domain::Nat if nat != EMPTY => m.make(
                    account,
                    Val::Neutral {
                        head: Head::Const {
                            name: nat,
                            levels: Span::default(),
                        },
                        args: Span::default(),
                    },
                )?,
                Domain::Nat => return Ok(false),
            };
            if !m.same(account, found, expected)? {
                return Ok(false);
            }
            let local = m.fresh(account, found)?;
            body = m.instantiate(account, normal, local)?;
        }
        // The carrier's equality, `Eq.{Succ u} carrier lhs rhs`, both sides typed at the carrier.
        let normal = m.whnf(account, body)?;
        let Val::Neutral {
            head: Head::Const { name, levels },
            args,
        } = m.value(account, normal)?
        else {
            return Ok(false);
        };
        account.charge(Event::G3TranslateFieldCheck, heads)?;
        if name != equality || args.len != 3 || levels.len != 1 {
            return Ok(false);
        }
        let level = m.level_at(account, levels, 0)?;
        if !m.same_level(account, level, frame.successor)? {
            return Ok(false);
        }
        let sort = m.arg(account, args, 0)?;
        if !m.same(account, sort, frame.carrier)? {
            return Ok(false);
        }
        for at in [1, 2] {
            let side = m.arg(account, args, at)?;
            m.check(account, side, frame.carrier)?;
        }
        Ok(true)
    }

    // ---- frames and telescopes ------------------------------------------------------------------

    fn frame(&mut self, account: &mut Account, index: usize, token: u32) -> Result<Frame, G3Error> {
        let class = self.classes[index];
        let item = super::profile::item(index, 0xFF);
        let ctor_name = self
            .source()
            .find_str(account, class, CONSTRUCTOR)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let ctor = self
            .machine
            .ctor(ctor_name, account)?
            .ok_or(G3Error::TelescopeMismatch { item })?;
        if ctor.induct != class
            || ctor.num_params != 1
            || ctor.num_fields != CLASSES[index].fields.len() as u64
        {
            return Err(G3Error::TelescopeMismatch { item });
        }
        if ctor.level_count != 1 {
            return Err(G3Error::UniverseMismatch { item });
        }
        let parameter = first(self.source(), account, ctor.level_params)?;
        let m = &mut self.machine;
        let level = m.new_level(account, Lvl::Param(parameter))?;
        let successor = m.new_level(account, Lvl::Succ(level))?;
        // Typed locals: the carrier at `Sort (Succ u)`, the receiver at `class.{u} carrier`.
        let sort = m.make(account, Val::Sort(successor))?;
        let carrier = m.local(account, Local::Carrier(token), sort)?;
        let application = applied(m, account, class, level, carrier)?;
        let receiver = m.local(account, Local::Receiver(token), application)?;
        Ok(Frame {
            token,
            index,
            class,
            ctor,
            level,
            successor,
            carrier,
            receiver,
            sort,
            application,
        })
    }

    /// The field types of `ctor`'s telescope under `frame`'s carrier and universe. Field `j` is
    /// instantiated with `arguments[j]` when given, otherwise with `structure`'s projection.
    #[allow(clippy::too_many_arguments)]
    fn fields(
        &mut self,
        account: &mut Account,
        frame: &Frame,
        ctor: CtorInfo,
        owner: u32,
        structure: u32,
        arguments: Option<&[u32]>,
        item: u32,
    ) -> Result<Vec<u32>, G3Error> {
        if ctor.induct != owner || ctor.num_params != 1 || ctor.level_count != 1 {
            return Err(G3Error::TelescopeMismatch { item });
        }
        account.charge_external(
            Event::G3TranslateTelescope,
            Debit::work(1),
            &[(
                ExternalBound::TelescopeFields,
                ctor.num_fields,
                self.limits.telescope_fields,
            )],
        )?;
        let count = ctor.num_fields as usize;
        if arguments.is_some_and(|arguments| arguments.len() != count) {
            return Err(G3Error::TelescopeMismatch { item });
        }
        let mut types = self.room(account, count)?;
        let parameter = first(self.source(), account, ctor.level_params)?;
        let m = &mut self.machine;
        let substitution = m.bind_level(account, EMPTY, parameter, frame.level)?;
        let mut telescope = m.eval(account, ctor.ty, EMPTY, substitution)?;
        telescope = binder(m, account, telescope, item)?;
        let domain = m.domain(account, telescope)?;
        if !m.same(account, domain, frame.sort)? {
            return Err(G3Error::UniverseMismatch { item });
        }
        telescope = m.instantiate(account, telescope, frame.carrier)?;
        for field in 0..count {
            account.charge(
                Event::G3TranslateTelescope,
                Debit {
                    work: 1,
                    read: size_of::<Val>() as u64,
                    ..Debit::NONE
                },
            )?;
            telescope = binder(m, account, telescope, item)?;
            types.push(m.domain(account, telescope)?);
            let argument = match arguments {
                Some(arguments) => arguments[field],
                None => m.project(account, owner, field as u64, structure)?,
            };
            telescope = m.instantiate(account, telescope, argument)?;
        }
        let expected = applied(m, account, owner, frame.level, frame.carrier)?;
        if !m.same(account, telescope, expected)? {
            return Err(G3Error::TelescopeMismatch { item });
        }
        Ok(types)
    }

    /// A projection `owner.segment` of field `field` of `structure`: its advertised type, after
    /// the carrier and `structure`, is semantically the constructor field's `field_type`. A
    /// definition's value applied to them is `structure`'s field; a theorem's proof is inspected as
    /// syntax only and never evaluated.
    #[allow(clippy::too_many_arguments)]
    fn projection(
        &mut self,
        account: &mut Account,
        frame: &Frame,
        owner: u32,
        field: u64,
        segment: &[u8],
        proof: bool,
        structure: u32,
        field_type: u32,
        item: u32,
    ) -> Result<(), G3Error> {
        let name = self
            .source()
            .find_str(account, owner, segment)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let (ty, value, level_params) = match self.machine.record(name, account)? {
            Some(DeclRec::Def {
                ty,
                value,
                level_params,
                ..
            }) if !proof => (ty, value, level_params),
            Some(DeclRec::Thm {
                ty,
                value,
                level_params,
                ..
            }) if proof => (ty, value, level_params),
            _ => return Err(G3Error::ProjectionMismatch { item }),
        };
        if level_params.len != 1 {
            return Err(G3Error::UniverseMismatch { item });
        }
        let parameter = first(self.source(), account, level_params)?;
        let m = &mut self.machine;
        let substitution = m.bind_level(account, EMPTY, parameter, frame.level)?;
        let advertised = m.eval(account, ty, EMPTY, substitution)?;
        let advertised = binder(m, account, advertised, item)?;
        let domain = m.domain(account, advertised)?;
        if !m.same(account, domain, frame.sort)? {
            return Err(G3Error::ProjectionTypeMismatch { item });
        }
        let advertised = m.instantiate(account, advertised, frame.carrier)?;
        let advertised = binder(m, account, advertised, item)?;
        let domain = m.domain(account, advertised)?;
        let owner_application = applied(m, account, owner, frame.level, frame.carrier)?;
        if !m.same(account, domain, owner_application)? {
            return Err(G3Error::ProjectionTypeMismatch { item });
        }
        let result = m.instantiate(account, advertised, structure)?;
        if !m.same(account, result, field_type)? {
            return Err(G3Error::ProjectionTypeMismatch { item });
        }
        if proof {
            // The proof's four records; then its owner (4 + 4), field (8 + 8) and structure record
            // (complete on both sides), compared (B128-1).
            account.charge(
                Event::G3TranslateFieldCheck,
                Debit {
                    work: 4,
                    read: 4 * size_of::<ExprRec>() as u64,
                    compare: 8 + 16 + 2 * size_of::<ExprRec>() as u64,
                    ..Debit::NONE
                },
            )?;
            let exprs = self.source().exprs();
            let shaped = match exprs[value as usize] {
                ExprRec::Lam { body, .. } => match exprs[body as usize] {
                    ExprRec::Lam { body, .. } => match exprs[body as usize] {
                        ExprRec::Proj {
                            type_name,
                            field: projected,
                            structure: inner,
                        } => {
                            type_name == owner
                                && projected == field
                                && exprs[inner as usize] == ExprRec::BVar(0)
                        }
                        _ => false,
                    },
                    _ => false,
                },
                _ => false,
            };
            if !shaped {
                return Err(G3Error::ProjectionMismatch { item });
            }
            return Ok(());
        }
        let body = m.eval(account, value, EMPTY, substitution)?;
        let body = m.apply(account, body, frame.carrier)?;
        let body = m.apply(account, body, structure)?;
        let expected = m.project(account, owner, field, structure)?;
        if !m.same(account, body, expected)? {
            return Err(G3Error::ProjectionMismatch { item });
        }
        Ok(())
    }

    // ---- one output -----------------------------------------------------------------------------

    fn output(
        &mut self,
        account: &mut Account,
        index: usize,
        token: u32,
        output: usize,
    ) -> Result<Derived, G3Error> {
        let frame = self.frame(account, index, token)?;
        let item = super::profile::item(index, 0xFF);
        let types = self.fields(
            account,
            &frame,
            frame.ctor,
            frame.class,
            frame.receiver,
            None,
            item,
        )?;
        let class = CLASSES[index];
        for (field, entry) in class.fields.iter().enumerate() {
            if entry.disposition == Disposition::RetainedUnsupported {
                continue;
            }
            let field_type = read_at(account, &types, field)?;
            self.projection(
                account,
                &frame,
                frame.class,
                field as u64,
                entry.segment,
                entry.proof,
                frame.receiver,
                field_type,
                super::profile::item(index, field as u64),
            )?;
        }
        let profile = OUTPUTS[output];
        let mut operations = self.room(account, profile.operations.len())?;
        for path in profile.operations {
            let slot =
                self.operation(account, &frame, &types, path.field, path.dictionary_field)?;
            operations.push(slot);
        }
        // Each retained field is identified by its own rule before it is left out.
        for &field in profile.retained {
            let field_type = read_at(account, &types, field as usize)?;
            self.retained(
                account,
                &frame,
                field as usize,
                field_type,
                super::profile::item(index, field),
            )?;
        }
        let mut laws = self.room(account, profile.laws.len())?;
        let mut evidence = self.room(account, profile.laws.len())?;
        for &field in profile.laws {
            let item = super::profile::item(index, field);
            let law_type = read_at(account, &types, field as usize)?;
            let (template, slots) = self.law(account, &frame, law_type, &operations, item)?;
            evidence.push(LawEvidence {
                field,
                variables: template.variables.len() as u32,
            });
            laws.push((template, slots));
        }
        Ok(Derived {
            frame,
            types,
            evidence: Evidence {
                class: frame.class,
                fields: frame.ctor.num_fields,
                operations,
                laws: evidence,
            },
            laws,
        })
    }

    /// The slot of operation path `field / dictionary_field`: the field's type is a selected class
    /// applied to this carrier at this universe, and the operation is that class's own constructor
    /// field, whose arity is its number of carrier binders.
    fn operation(
        &mut self,
        account: &mut Account,
        frame: &Frame,
        types: &[u32],
        field: u64,
        dictionary_field: u64,
    ) -> Result<OperationSlot, G3Error> {
        let item = super::profile::item(frame.index, field);
        if field as usize >= types.len() {
            return Err(G3Error::FieldOperationMismatch { item });
        }
        let field_type = read_at(account, types, field as usize)?;
        let m = &mut self.machine;
        let normal = m.whnf(account, field_type)?;
        let Val::Neutral {
            head: Head::Const { name, levels },
            args,
        } = m.value(account, normal)?
        else {
            return Err(G3Error::FieldOperationMismatch { item });
        };
        // Its spine and universe counts (4 + 4 each), each compared under its own charge.
        if !scoped(account, Event::G3TranslateFieldCheck, 8, || args.len == 1)? {
            return Err(G3Error::FieldOperationMismatch { item });
        }
        let carrier = m.arg(account, args, 0)?;
        if !m.same(account, carrier, frame.carrier)? {
            return Err(G3Error::FieldOperationMismatch { item });
        }
        if !scoped(account, Event::G3TranslateFieldCheck, 8, || levels.len == 1)? {
            return Err(G3Error::UniverseMismatch { item });
        }
        let level = m.level_at(account, levels, 0)?;
        if !m.same_level(account, level, frame.level)? {
            return Err(G3Error::UniverseMismatch { item });
        }
        let dictionary_index = dictionary_class(account, &self.classes, name)?
            .ok_or(G3Error::FieldOperationMismatch { item })?;
        let operation_field = CLASSES[dictionary_index]
            .fields
            .get(dictionary_field as usize)
            .copied()
            .filter(|entry| !entry.proof)
            .ok_or(G3Error::FieldOperationMismatch { item })?;
        let ctor_name = self
            .source()
            .find_str(account, name, CONSTRUCTOR)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let ctor = self
            .machine
            .ctor(ctor_name, account)?
            .ok_or(G3Error::TelescopeMismatch { item })?;
        let dictionary = self
            .machine
            .project(account, frame.class, field, frame.receiver)?;
        let dictionary_types = self.fields(account, frame, ctor, name, dictionary, None, item)?;
        if dictionary_field as usize >= dictionary_types.len() {
            return Err(G3Error::FieldOperationMismatch { item });
        }
        let operation_type = read_at(account, &dictionary_types, dictionary_field as usize)?;
        let m = &mut self.machine;
        let mut value = operation_type;
        let mut arity = 0_u32;
        loop {
            let normal = m.whnf(account, value)?;
            if !matches!(m.value(account, normal)?, Val::Pi { .. }) {
                if !m.same(account, normal, frame.carrier)? {
                    return Err(G3Error::ArityMismatch { item });
                }
                break;
            }
            account.charge(
                Event::G3TranslateLawBinder,
                Debit {
                    work: 1,
                    read: size_of::<Val>() as u64,
                    ..Debit::NONE
                },
            )?;
            let domain = m.domain(account, normal)?;
            if !m.same(account, domain, frame.carrier)? {
                return Err(G3Error::ArityMismatch { item });
            }
            let local = m.fresh(account, domain)?;
            value = m.instantiate(account, normal, local)?;
            arity += 1;
        }
        self.projection(
            account,
            frame,
            name,
            dictionary_field,
            operation_field.segment,
            false,
            dictionary,
            operation_type,
            item,
        )?;
        Ok(OperationSlot {
            class: frame.class,
            field,
            dictionary: name,
            dictionary_field,
            arity,
        })
    }

    /// A law type: ordinary carrier-variable binders ending in `Eq.{Succ u} carrier lhs rhs`,
    /// translated to a template whose formal operations are the used slots in ascending order.
    fn law(
        &mut self,
        account: &mut Account,
        frame: &Frame,
        law_type: u32,
        slots: &[OperationSlot],
        item: u32,
    ) -> Result<(LawTemplate, Vec<u32>), G3Error> {
        let mut value = law_type;
        let mut variables = 0_u32;
        let body = loop {
            let normal = self.machine.whnf(account, value)?;
            if !matches!(self.machine.value(account, normal)?, Val::Pi { .. }) {
                break normal;
            }
            account.charge_external(
                Event::G3TranslateLawBinder,
                Debit {
                    work: 1,
                    read: size_of::<Val>() as u64,
                    ..Debit::NONE
                },
                &[(
                    ExternalBound::TelescopeFields,
                    u64::from(variables) + 1,
                    self.limits.telescope_fields,
                )],
            )?;
            let m = &mut self.machine;
            // Each law variable is an ordinary binder: its mode, read with the Pi, is compared
            // before its domain is opened.
            let mode = m.binder_mode(account, normal)?;
            account.charge(
                Event::G3TranslateLawBinder,
                Debit {
                    work: 1,
                    compare: 2 * size_of::<Binder>() as u64,
                    ..Debit::NONE
                },
            )?;
            if mode != LAW_BINDER_MODE {
                return Err(G3Error::LawShape { item });
            }
            let domain = m.domain(account, normal)?;
            if !m.same(account, domain, frame.carrier)? {
                return Err(G3Error::LawShape { item });
            }
            let local = m.local(account, Local::Var(variables), frame.carrier)?;
            value = m.instantiate(account, normal, local)?;
            variables += 1;
        };
        let m = &mut self.machine;
        let Val::Neutral {
            head: Head::Const { name, levels },
            args,
        } = m.value(account, body)?
        else {
            return Err(G3Error::LawShape { item });
        };
        // The head names the equality, with its three arguments (4 + 4 each), compared (B128-1).
        let equality = self.equality;
        if !scoped(account, Event::G3TranslateFieldCheck, 16, || {
            name == equality && args.len == 3
        })? {
            return Err(G3Error::LawShape { item });
        }
        if !scoped(account, Event::G3TranslateFieldCheck, 8, || levels.len == 1)? {
            return Err(G3Error::UniverseMismatch { item });
        }
        let level = m.level_at(account, levels, 0)?;
        if !m.same_level(account, level, frame.successor)? {
            return Err(G3Error::UniverseMismatch { item });
        }
        let sort = m.arg(account, args, 0)?;
        let left = m.arg(account, args, 1)?;
        let right = m.arg(account, args, 2)?;
        if !m.same(account, sort, frame.carrier)? {
            return Err(G3Error::LawShape { item });
        }
        // Each side is checked at the carrier before it is read as a term.
        m.check(account, left, frame.carrier)?;
        m.check(account, right, frame.carrier)?;
        let left = self.term(account, frame, left, variables, slots, item, 1)?;
        let right = self.term(account, frame, right, variables, slots, item, 1)?;
        // The used output slots, ascending, collected by insertion.
        let mut used = [u32::MAX; 8];
        let mut count = 0;
        used_slots(account, &left, &mut used, &mut count)?;
        used_slots(account, &right, &mut used, &mut count)?;
        let used = self.copy(account, &used[..count])?;
        let left = formal_term(account, &mut self.held, left, &used)?;
        let right = formal_term(account, &mut self.held, right, &used)?;
        let mut signatures = self.room(account, used.len())?;
        for &slot in &used {
            let arity = read_at(account, slots, slot as usize)?.arity;
            let arguments = self.copy(
                account,
                zeros(arity).ok_or(G3Error::ArityMismatch { item })?,
            )?;
            signatures.push(Signature {
                arguments,
                result: 0,
                convention: Convention::Curried,
            });
        }
        let sorts = self.copy(account, &[Universe::Param(0)])?;
        let variables = self.copy(
            account,
            zeros(variables).ok_or(G3Error::ArityMismatch { item })?,
        )?;
        let template = LawTemplate {
            universe_parameters: 1,
            sorts,
            operations: signatures,
            variables,
            left,
            right,
        };
        Ok((template, used))
    }

    /// A law side under output slot numbers: a law variable, or an operation path rooted at this
    /// frame's receiver applied to exactly its arity of sides.
    #[allow(clippy::too_many_arguments)]
    fn term(
        &mut self,
        account: &mut Account,
        frame: &Frame,
        value: u32,
        variables: u32,
        slots: &[OperationSlot],
        item: u32,
        depth: u64,
    ) -> Result<Term, G3Error> {
        account.charge_external(
            Event::G3TranslateTerm,
            Debit {
                work: 1,
                read: size_of::<Val>() as u64,
                ..Debit::NONE
            },
            &[(
                ExternalBound::GeneratedDepth,
                depth,
                self.limits.generated_depth,
            )],
        )?;
        self.numeral(account, value, item)?;
        let m = &mut self.machine;
        let normal = m.whnf(account, value)?;
        let (dictionary, dictionary_field, structure, args) = match m.value(account, normal)? {
            Val::Neutral {
                head: Head::Local(Local::Var(index)),
                args,
            } if args.len == 0 && index < variables => return Ok(Term::Var(index)),
            Val::Neutral {
                head:
                    Head::Proj {
                        type_name,
                        field,
                        structure,
                    },
                args,
            } => (type_name, field, structure, args),
            _ => return Err(G3Error::UnsupportedTerm { value: normal }),
        };
        // The dictionary: a field of this frame's class, projected from its own receiver.
        let Val::Neutral {
            head:
                Head::Proj {
                    type_name: class,
                    field,
                    structure: root,
                },
            args: inner,
        } = m.value(account, structure)?
        else {
            return Err(G3Error::UnsupportedTerm { value: normal });
        };
        for length in 1..=2 {
            account.charge_external(
                Event::G3TranslateTerm,
                Debit {
                    work: 1,
                    read: size_of::<Val>() as u64,
                    ..Debit::NONE
                },
                &[(
                    ExternalBound::ReceiverPath,
                    length,
                    self.limits.receiver_path,
                )],
            )?;
        }
        let receiver = Val::Neutral {
            head: Head::Local(Local::Receiver(frame.token)),
            args: Span::default(),
        };
        // The root has no spine (4 + 4) and is this frame's receiver (both values complete),
        // compared after its value is read (B128-1).
        let found = m.value(account, root)?;
        if !scoped(account, Event::G3TranslateTerm, 8 + 2 * VAL_BYTES, || {
            inner.len == 0 && found == receiver
        })? {
            return Err(G3Error::ReceiverMismatch { item });
        }
        let (slot, arity) =
            path_slot(account, slots, (class, field, dictionary, dictionary_field))?
                .ok_or(G3Error::UnsupportedTerm { value: normal })?;
        if !scoped(account, Event::G3TranslateTerm, 8, || args.len == arity)? {
            return Err(G3Error::ArityMismatch { item });
        }
        let mut arguments = self.room(account, args.len as usize)?;
        for offset in 0..args.len {
            let argument = self.machine.arg(account, args, offset)?;
            let side = self.term(account, frame, argument, variables, slots, item, depth + 1)?;
            arguments.push(side);
        }
        Ok(Term::App(slot, arguments))
    }

    /// The numeral rule, before a side is reduced: an `OfNat.ofNat` application carries its three
    /// arguments, and its index reduces to exactly the literal `OF_NAT_INDEX` (the text read and
    /// compared under one charge before it).
    fn numeral(&mut self, account: &mut Account, value: u32, item: u32) -> Result<(), G3Error> {
        let m = &mut self.machine;
        let Val::Neutral {
            head: Head::Const { name, .. },
            args,
        } = m.value(account, value)?
        else {
            return Ok(());
        };
        if self.of_nat == EMPTY {
            return Ok(());
        }
        // The head against the numeral plumbing (4 + 4), compared (B128-1).
        let of_nat = self.of_nat;
        if !scoped(account, Event::G3TranslateTerm, 8, || name == of_nat)? {
            return Ok(());
        }
        if !scoped(account, Event::G3TranslateTerm, 8, || args.len == 3)? {
            return Err(G3Error::LawShape { item });
        }
        let index = m.arg(account, args, 1)?;
        let index = m.whnf(account, index)?;
        let Val::Nat(text) = m.value(account, index)? else {
            return Err(G3Error::LawShape { item });
        };
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: 1,
                read: u64::from(text.len),
                compare: u64::from(text.len) + OF_NAT_INDEX.len() as u64,
                ..Debit::NONE
            },
        )?;
        if self.source().text(text) != OF_NAT_INDEX {
            return Err(G3Error::LawShape { item });
        }
        Ok(())
    }

    // ---- helpers --------------------------------------------------------------------------------

    fn helpers(&mut self, account: &mut Account) -> Result<(), G3Error> {
        let mut total = 0;
        for &target in &HELPER_TARGETS {
            total += CLASSES[target].fields.len();
        }
        // Each path is written under its own charge (B125-2).
        self.paths = self.capacity(account, total)?;
        for helper in 0..HELPERS.len() {
            self.helper(account, helper)?;
        }
        if self.paths.len() != total {
            return Err(G3Error::EntranceInvariant);
        }
        Ok(())
    }

    fn helper(&mut self, account: &mut Account, helper: usize) -> Result<(), G3Error> {
        let frame = frame_of(account, &self.derived, HELPER_SOURCE)?;
        let item = super::profile::helper_item(helper, 0xFF);
        let name = self
            .source()
            .find_path(account, HELPERS[helper])?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let Some(DeclRec::Def {
            ty,
            value,
            level_params,
            safety,
            hints,
            ..
        }) = self.machine.record(name, account)?
        else {
            return Err(G3Error::HelperMismatch { item });
        };
        // A helper's body is read only as a safe, non-opaque definition: its safety and hints,
        // compared complete on both sides, before any use.
        account.charge(
            Event::G3TranslateHelperCheck,
            Debit {
                work: 1,
                compare: 2 * (size_of::<Safety>() + size_of::<Hints>()) as u64,
                ..Debit::NONE
            },
        )?;
        if safety != Safety::Safe || hints == Hints::Opaque {
            return Err(G3Error::HelperMismatch { item });
        }
        if level_params.len != 1 {
            return Err(G3Error::UniverseMismatch { item });
        }
        let target = HELPER_TARGETS[helper];
        let target_class = self.classes[target];
        let target_ctor_name = self
            .source()
            .find_str(account, target_class, CONSTRUCTOR)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let target_ctor = self
            .machine
            .ctor(target_ctor_name, account)?
            .ok_or(G3Error::HelperMismatch { item })?;
        let field_count = CLASSES[target].fields.len();
        if target_ctor.num_fields != field_count as u64 || field_count > 8 {
            return Err(G3Error::HelperMismatch { item });
        }
        let parameter = first(self.source(), account, level_params)?;
        let m = &mut self.machine;
        let substitution = m.bind_level(account, EMPTY, parameter, frame.level)?;
        // Type: forall carrier, forall self : Monoid carrier, Target carrier.
        let advertised = m.eval(account, ty, EMPTY, substitution)?;
        let advertised = binder(m, account, advertised, item)?;
        let domain = m.domain(account, advertised)?;
        if !m.same(account, domain, frame.sort)? {
            return Err(G3Error::HelperMismatch { item });
        }
        let advertised = m.instantiate(account, advertised, frame.carrier)?;
        let advertised = binder(m, account, advertised, item)?;
        let domain = m.domain(account, advertised)?;
        if !m.same(account, domain, frame.application)? {
            return Err(G3Error::ReceiverMismatch { item });
        }
        let result = m.instantiate(account, advertised, frame.receiver)?;
        let expected = applied(m, account, target_class, frame.level, frame.carrier)?;
        if !m.same(account, result, expected)? {
            return Err(G3Error::HelperMismatch { item });
        }
        // Value: the target constructor applied to the carrier and one argument per field.
        let body = m.eval(account, value, EMPTY, substitution)?;
        let body = m.apply(account, body, frame.carrier)?;
        let body = m.apply(account, body, frame.receiver)?;
        let body = m.whnf(account, body)?;
        let Val::Neutral {
            head: Head::Const { name: head, levels },
            args,
        } = m.value(account, body)?
        else {
            return Err(G3Error::HelperMismatch { item });
        };
        // The head names the target constructor (4 + 4) with all its arguments (8 + 8), compared
        // (B128-1).
        let arity = target_ctor.num_params + target_ctor.num_fields;
        if !scoped(account, Event::G3TranslateHelperCheck, 8 + 16, || {
            head == target_ctor_name && u64::from(args.len) == arity
        })? {
            return Err(G3Error::HelperMismatch { item });
        }
        if !scoped(account, Event::G3TranslateHelperCheck, 8, || {
            levels.len == 1
        })? {
            return Err(G3Error::UniverseMismatch { item });
        }
        let level = m.level_at(account, levels, 0)?;
        if !m.same_level(account, level, frame.level)? {
            return Err(G3Error::UniverseMismatch { item });
        }
        let carrier = m.arg(account, args, 0)?;
        if !m.same(account, carrier, frame.carrier)? {
            return Err(G3Error::HelperMismatch { item });
        }
        let mut arguments = [0_u32; 8];
        for (field, argument) in arguments.iter_mut().enumerate().take(field_count) {
            *argument = m.arg(account, args, 1 + field as u32)?;
        }
        let arguments = &arguments[..field_count];
        let target_types = self.fields(
            account,
            &frame,
            target_ctor,
            target_class,
            frame.receiver,
            Some(arguments),
            item,
        )?;
        let monoid = &OUTPUTS[HELPER_SOURCE];
        let monoid_class = CLASSES[monoid.class];
        let receiver = Val::Neutral {
            head: Head::Local(Local::Receiver(frame.token)),
            args: Span::default(),
        };
        for (field, &argument) in arguments.iter().enumerate() {
            let item = super::profile::helper_item(helper, field as u64);
            let target_type = read_at(account, &target_types, field)?;
            let destination = if !CLASSES[target].fields[field].proof {
                let m = &mut self.machine;
                let normal = m.whnf(account, argument)?;
                let Val::Neutral {
                    head:
                        Head::Proj {
                            type_name,
                            field: source_field,
                            structure,
                        },
                    args,
                } = m.value(account, normal)?
                else {
                    return Err(G3Error::ReceiverMismatch { item });
                };
                // No spine (4 + 4), this frame's class (4 + 4) and this frame's receiver (both values
                // complete), compared after the structure's value is read (B128-1).
                let found = m.value(account, structure)?;
                let owner = frame.class;
                if !scoped(
                    account,
                    Event::G3TranslateHelperCheck,
                    16 + 2 * VAL_BYTES,
                    || args.len == 0 && type_name == owner && found == receiver,
                )? {
                    return Err(G3Error::ReceiverMismatch { item });
                }
                let data = monoid_class
                    .fields
                    .get(source_field as usize)
                    .is_some_and(|entry| !entry.proof);
                if !data {
                    return Err(G3Error::FieldOperationMismatch { item });
                }
                let source_type = types_of(account, &self.derived, HELPER_SOURCE, source_field)?;
                if !self.machine.same(account, target_type, source_type)? {
                    return Err(G3Error::FieldOperationMismatch { item });
                }
                Destination::Dictionary { source_field }
            } else {
                let m = &mut self.machine;
                let normal = m.whnf(account, argument)?;
                let Val::Neutral {
                    head: Head::Const { name: theorem, .. },
                    args,
                } = m.value(account, normal)?
                else {
                    return Err(G3Error::HelperMismatch { item });
                };
                if !scoped(account, Event::G3TranslateHelperCheck, 8, || args.len == 2)? {
                    return Err(G3Error::ReceiverMismatch { item });
                }
                let carrier = m.arg(account, args, 0)?;
                let applied_to = m.arg(account, args, 1)?;
                if !m.same(account, carrier, frame.carrier)?
                    || !m.same(account, applied_to, frame.receiver)?
                {
                    return Err(G3Error::ReceiverMismatch { item });
                }
                let mut found = None;
                for (slot, &law_field) in monoid.laws.iter().enumerate() {
                    let segment = monoid_class.fields[law_field as usize].segment;
                    let projection = self
                        .source()
                        .find_str(account, frame.class, segment)?
                        .ok_or(G3Error::ProfileNameMissing { item })?;
                    // Each candidate's name against the argument's head (4 + 4), compared until one
                    // matches (B128-1).
                    if found.is_none()
                        && scoped(account, Event::G3TranslateHelperCheck, 8, || {
                            projection == theorem
                        })?
                    {
                        found = Some((law_field, slot as u32));
                    }
                }
                let (source_field, slot) = found.ok_or(G3Error::HelperMismatch { item })?;
                let source_type = types_of(account, &self.derived, HELPER_SOURCE, source_field)?;
                if !self.machine.same(account, target_type, source_type)? {
                    return Err(G3Error::LawBindingMismatch { item });
                }
                Destination::Law { source_field, slot }
            };
            // The argument's own type, at its own universe arguments, is the target field's; an
            // argument that does not type is that binding's failure.
            let fits = match self.machine.check(account, argument, target_type) {
                Ok(()) => true,
                Err(G3Error::TypeMismatch { .. }) => false,
                Err(error) => return Err(error),
            };
            if !fits {
                return Err(match destination {
                    Destination::Dictionary { .. } => G3Error::FieldOperationMismatch { item },
                    Destination::Law { .. } => G3Error::LawBindingMismatch { item },
                });
            }
            account.charge(
                Event::G3TranslateWrite,
                Debit {
                    work: 1,
                    output: size_of::<HelperPath>() as u64,
                    ..Debit::NONE
                },
            )?;
            if self.paths.len() == self.paths.capacity() {
                return Err(G3Error::EntranceInvariant);
            }
            self.paths.push(HelperPath {
                helper: helper as u32,
                field: field as u64,
                destination,
            });
        }
        Ok(())
    }

    // ---- expected objects -----------------------------------------------------------------------

    /// Builds each output's expected templates, structure and declaration in the scratch pool.
    fn build(&mut self, account: &mut Account) -> Result<(), G3Error> {
        let bytes = (2 * size_of::<FormedStructure>()) as u64;
        self.hold(account, bytes)?;
        if self.formed.try_reserve_exact(2).is_err() {
            return Err(G3Error::AllocationFailed { bytes });
        }
        self.built = self.room(account, OUTPUTS.len())?;
        let sort = Template::Sort(SortTemplate {
            universe_parameters: 1,
            universe: Universe::Param(0),
        });
        let sort_key = intern_template(&mut self.pool, &sort, account)?;
        for output in 0..OUTPUTS.len() {
            let built = self.build_output(account, output, sort_key)?;
            self.built.push(built);
        }
        Ok(())
    }

    fn build_output(
        &mut self,
        account: &mut Account,
        output: usize,
        sort_key: Key,
    ) -> Result<Built, G3Error> {
        let (operations, laws, class) = {
            let derived = self.derived.get(output).ok_or(G3Error::EntranceInvariant)?;
            account.charge(
                Event::G3TranslateFieldCheck,
                Debit {
                    work: 1,
                    read: size_of::<Derived>() as u64,
                    ..Debit::NONE
                },
            )?;
            (
                derived.evidence.operations.len(),
                derived.laws.len(),
                derived.frame.class,
            )
        };
        let mut templates = self.room(account, 1 + operations + laws)?;
        templates.push(sort_key);
        let mut operation_occurrences = self.room(account, operations)?;
        for slot in 0..operations {
            let arity = read_at(account, &self.derived[output].evidence.operations, slot)?.arity;
            let signature = Signature {
                arguments: self.copy(account, zeros(arity).ok_or(G3Error::EntranceInvariant)?)?,
                result: 0,
                convention: Convention::Curried,
            };
            let template = Template::Operation(OperationTemplate {
                universe_parameters: 1,
                sorts: self.copy(account, &[Universe::Param(0)])?,
                signature,
            });
            let key = intern_template(&mut self.pool, &template, account)?;
            templates.push(key);
            operation_occurrences.push(OperationOccurrence {
                template: key,
                universes: self.copy(account, &[Universe::Param(0)])?,
                sorts: self.copy(account, &[0_u32])?,
            });
        }
        let mut law_occurrences = self.room(account, laws)?;
        // The derived laws move into the expected objects; every owning read is paid before the
        // first is moved (B128-6), and their storage stays held.
        account.charge(
            Event::G3TranslateFieldCheck,
            Debit {
                work: laws as u64,
                read: (laws * size_of::<(LawTemplate, Vec<u32>)>()) as u64,
                ..Debit::NONE
            },
        )?;
        let derived_laws = std::mem::take(&mut self.derived[output].laws);
        for (template, slots) in derived_laws {
            let template = Template::Law(template);
            let key = intern_template(&mut self.pool, &template, account)?;
            templates.push(key);
            law_occurrences.push(LawOccurrence {
                template: key,
                universes: self.copy(account, &[Universe::Param(0)])?,
                sorts: self.copy(account, &[0_u32])?,
                operations: slots,
            });
        }
        let mut sorts = self.room(account, 1)?;
        sorts.push(SortOccurrence {
            template: sort_key,
            universes: self.copy(account, &[Universe::Param(0)])?,
        });
        let structure = Structure {
            universe_parameters: 1,
            sorts,
            operations: operation_occurrences,
            laws: law_occurrences,
        };
        let formed = form_structure(&mut self.pool, &structure, account)?;
        let (structure_key, populations) = (formed.key(), formed.populations());
        if self.formed.len() == self.formed.capacity() {
            formed.release(account);
            return Err(G3Error::EntranceInvariant);
        }
        self.formed.push(formed);
        let name = self.name(account, class)?;
        let declaration = Declaration {
            source: self.source().anchor(),
            name,
            structure: structure_key,
        };
        let declaration = declare(&mut self.pool, &declaration, account)?;
        Ok(Built {
            templates,
            structure: structure_key,
            populations,
            declaration,
        })
    }

    /// The structured name of `name`, root segment first, each entry read once.
    fn name(&mut self, account: &mut Account, name: u32) -> Result<Name, G3Error> {
        let (chain, depth) =
            receipt::name_chain(self.source(), account, Event::G3TranslateFieldCheck, name)?;
        let mut segments = self.room(account, depth)?;
        for &entry in &chain[..depth] {
            // The segment's record is read again under its own charge (B128-3).
            let record =
                receipt::name_record(self.source(), account, Event::G3TranslateFieldCheck, entry)?;
            let segment = match record {
                NameRec::Str { text, .. } => {
                    account.charge(
                        Event::G3TranslateFieldCheck,
                        Debit {
                            work: 1,
                            read: 2 * u64::from(text.len),
                            ..Debit::NONE
                        },
                    )?;
                    self.hold(account, u64::from(text.len))?;
                    let text = std::str::from_utf8(self.source().text(text))
                        .map_err(|_| G3Error::EntranceInvariant)?;
                    NameSegment::Text(text.to_owned())
                }
                NameRec::Num { value, .. } => NameSegment::Number(value),
                NameRec::Anonymous => return Err(G3Error::EntranceInvariant),
            };
            segments.push(segment);
        }
        Ok(Name { segments })
    }

    // ---- comparisons ----------------------------------------------------------------------------

    /// Compares the derived evidence, helper paths and output inventory with the receipt and the
    /// extraction, and every complete object with the extraction's pool.
    fn compare(
        &mut self,
        account: &mut Account,
        reader: &mut Reader<'_>,
        extraction: &Extraction,
    ) -> Result<(), G3Error> {
        self.compare_evidence(account, reader, extraction)?;
        self.compare_paths(account, reader, extraction)?;
        self.compare_outputs(account, reader, extraction)
    }

    fn compare_evidence(
        &mut self,
        account: &mut Account,
        reader: &mut Reader<'_>,
        extraction: &Extraction,
    ) -> Result<(), G3Error> {
        let mismatch = |at: u64| G3Error::ReceiptMismatch {
            section: Section::Evidence.code(),
            at,
        };
        if reader.u32(account)? as usize != OUTPUTS.len() {
            return Err(mismatch(0));
        }
        for output in 0..OUTPUTS.len() {
            let metadata = evidence_metadata(
                account,
                &self.derived[output].evidence,
                &self.binders[output],
            )?;
            let length = 4
                + 8
                + 4
                + metadata.operations * SLOT_BYTES
                + 4
                + metadata.laws * LAW_BYTES
                + 4
                + metadata.binders * BINDER_BYTES;
            let mut expected = buffer(account, length as u64)?;
            let compared =
                self.evidence_against(account, reader, output, metadata, length, &mut expected);
            drop(expected);
            account.release(length as u64);
            if !compared? {
                return Err(mismatch(output as u64));
            }
            // The extraction's own evidence must be the derived one.
            let claimed = extraction.evidence(output);
            let derived = &self.derived[output].evidence;
            account.charge(
                Event::G3ReplayCompare,
                Debit {
                    work: 1,
                    compare: 2 * length as u64,
                    ..Debit::NONE
                },
            )?;
            if claimed != derived {
                return Err(G3Error::OutputMismatch {
                    output: output as u8,
                    object: 0xFE,
                });
            }
            // And its binders the checked ones.
            let binders = &self.binders[output];
            account.charge(
                Event::G3ReplayCompare,
                Debit {
                    work: 1,
                    compare: 2 * (metadata.binders * size_of::<(u32, Binder)>()) as u64,
                    ..Debit::NONE
                },
            )?;
            if extraction.binders(output) != binders.as_slice() {
                return Err(G3Error::OutputMismatch {
                    output: output as u8,
                    object: 0xFC,
                });
            }
        }
        Ok(())
    }

    fn evidence_against(
        &self,
        account: &mut Account,
        reader: &mut Reader<'_>,
        output: usize,
        metadata: EvidenceMetadata,
        length: usize,
        expected: &mut Vec<u8>,
    ) -> Result<bool, G3Error> {
        let evidence = &self.derived[output].evidence;
        let binders = &self.binders[output];
        account.charge(
            Event::G3ReplayWrite,
            Debit {
                work: 1 + (metadata.operations + metadata.laws + metadata.binders) as u64,
                read: (metadata.operations * size_of::<OperationSlot>()
                    + metadata.laws * size_of::<LawEvidence>()
                    + metadata.binders * size_of::<(u32, Binder)>()) as u64,
                output: length as u64,
                ..Debit::NONE
            },
        )?;
        expected.extend_from_slice(&metadata.class.to_le_bytes());
        expected.extend_from_slice(&metadata.fields.to_le_bytes());
        expected.extend_from_slice(&(metadata.operations as u32).to_le_bytes());
        for slot in &evidence.operations {
            expected.extend_from_slice(&receipt::encode_slot(slot));
        }
        expected.extend_from_slice(&(metadata.laws as u32).to_le_bytes());
        for law in &evidence.laws {
            expected.extend_from_slice(&receipt::encode_law(law));
        }
        expected.extend_from_slice(&(metadata.binders as u32).to_le_bytes());
        for binder in binders {
            expected.extend_from_slice(&receipt::encode_binder(binder));
        }
        let found = reader.take(account, expected.len())?;
        equal(account, expected, found)
    }

    fn compare_paths(
        &mut self,
        account: &mut Account,
        reader: &mut Reader<'_>,
        extraction: &Extraction,
    ) -> Result<(), G3Error> {
        let count = reader.u32(account)? as usize;
        if count != self.paths.len() {
            return Err(G3Error::ReceiptMismatch {
                section: Section::Paths.code(),
                at: count.min(self.paths.len()) as u64,
            });
        }
        for at in 0..count {
            let path = read_at(account, &self.paths, at)?;
            account.charge(
                Event::G3ReplayWrite,
                Debit {
                    work: 1,
                    output: PATH_BYTES as u64,
                    ..Debit::NONE
                },
            )?;
            let expected = receipt::encode_path(&path);
            let found = reader.take(account, PATH_BYTES)?;
            if !equal(account, &expected, found)? {
                return Err(G3Error::ReceiptMismatch {
                    section: Section::Paths.code(),
                    at: at as u64,
                });
            }
        }
        account.charge(
            Event::G3ReplayCompare,
            Debit {
                work: 1,
                compare: 2 * (count * size_of::<HelperPath>()) as u64,
                ..Debit::NONE
            },
        )?;
        if extraction.paths() != self.paths.as_slice() {
            return Err(G3Error::OutputMismatch {
                output: HELPER_SOURCE as u8,
                object: 0xFD,
            });
        }
        Ok(())
    }

    fn compare_outputs(
        &mut self,
        account: &mut Account,
        reader: &mut Reader<'_>,
        extraction: &Extraction,
    ) -> Result<(), G3Error> {
        let mismatch = |at: u64| G3Error::ReceiptMismatch {
            section: Section::Outputs.code(),
            at,
        };
        if reader.u32(account)? as usize != OUTPUTS.len() {
            return Err(mismatch(0));
        }
        for output in 0..OUTPUTS.len() {
            if output >= self.built.len() {
                return Err(G3Error::EntranceInvariant);
            }
            // The built record (with its template count) is read before the count is used, then
            // its template keys; the fixed bytes are written (B128-3).
            account.charge(
                Event::G3ReplayInventory,
                Debit {
                    work: 1,
                    read: size_of::<Built>() as u64,
                    ..Debit::NONE
                },
            )?;
            let count = self.built[output].templates.len();
            account.charge(
                Event::G3ReplayInventory,
                Debit {
                    work: 1,
                    read: (count * size_of::<Key>()) as u64,
                    output: (2 * REFERENCE_BYTES + 24) as u64,
                    ..Debit::NONE
                },
            )?;
            let mut templates = self.room::<Key>(account, count)?;
            templates.extend_from_slice(&self.built[output].templates);
            let (structure, populations, declaration) = {
                let built = &self.built[output];
                (built.structure, built.populations, built.declaration)
            };
            let mut fixed = [0_u8; 2 * REFERENCE_BYTES + 24];
            fixed[..REFERENCE_BYTES].copy_from_slice(&declaration.reference());
            fixed[REFERENCE_BYTES..2 * REFERENCE_BYTES].copy_from_slice(&structure.reference());
            for (at, population) in populations.iter().enumerate() {
                let start = 2 * REFERENCE_BYTES + 8 * at;
                fixed[start..start + 8].copy_from_slice(&population.to_le_bytes());
            }
            let found = reader.take(account, fixed.len())?;
            if !equal(account, &fixed, found)? {
                return Err(mismatch(1 + output as u64));
            }
            if reader.u32(account)? as usize != templates.len() {
                return Err(mismatch(1 + output as u64));
            }
            for &template in &templates {
                let found = reader.take(account, REFERENCE_BYTES)?;
                if !equal(account, &template.reference(), found)? {
                    return Err(mismatch(1 + output as u64));
                }
            }
            // The extraction's inventory and every complete object in its pool.
            account.charge(
                Event::G3ReplayInventory,
                Debit {
                    work: 3,
                    read: (3 + templates.len()) as u64 * size_of::<Key>() as u64,
                    compare: 2 * (3 + templates.len()) as u64 * size_of::<Key>() as u64,
                    ..Debit::NONE
                },
            )?;
            let object = |at: usize| G3Error::OutputMismatch {
                output: output as u8,
                object: at as u8,
            };
            if extraction.templates(output) != templates.as_slice() {
                return Err(object(0));
            }
            if extraction.structure(output).key() != structure {
                return Err(object(templates.len()));
            }
            if extraction.declaration(output) != declaration {
                return Err(object(templates.len() + 1));
            }
            let objects = templates.iter().copied().chain([structure, declaration]);
            for (at, key) in objects.enumerate() {
                let expected = self.pool.get(key, account)?;
                let claimed = match extraction.pool().get(key, account) {
                    Ok(claimed) => claimed,
                    Err(CompositionError::MissingReference { .. }) => return Err(object(at)),
                    Err(error) => return Err(error.into()),
                };
                if !equal(account, expected, claimed)? {
                    return Err(object(at));
                }
            }
        }
        Ok(())
    }
}

/// The frame of a rederived output, read with its layout.
fn frame_of(account: &mut Account, derived: &[Derived], output: usize) -> Result<Frame, G3Error> {
    let entry = derived.get(output).ok_or(G3Error::EntranceInvariant)?;
    account.charge(
        Event::G3TranslateFieldCheck,
        Debit {
            work: 1,
            read: size_of::<Frame>() as u64,
            ..Debit::NONE
        },
    )?;
    Ok(entry.frame)
}

/// One field type of a rederived output.
fn types_of(
    account: &mut Account,
    derived: &[Derived],
    output: usize,
    field: u64,
) -> Result<u32, G3Error> {
    let entry = derived.get(output).ok_or(G3Error::EntranceInvariant)?;
    read_at(account, &entry.types, field as usize)
}

/// The class application `class.{level} carrier`.
fn applied(
    machine: &mut Machine<'_, '_>,
    account: &mut Account,
    class: u32,
    level: u32,
    carrier: u32,
) -> Result<u32, G3Error> {
    let levels = machine.level_span(account, &[level])?;
    let head = machine.make(
        account,
        Val::Neutral {
            head: Head::Const {
                name: class,
                levels,
            },
            args: Span::default(),
        },
    )?;
    machine.apply(account, head, carrier)
}

/// The weak-head normal form of a telescope, which must be a binder.
fn binder(
    machine: &mut Machine<'_, '_>,
    account: &mut Account,
    value: u32,
    item: u32,
) -> Result<u32, G3Error> {
    let normal = machine.whnf(account, value)?;
    if matches!(machine.value(account, normal)?, Val::Pi { .. }) {
        Ok(normal)
    } else {
        Err(G3Error::TelescopeMismatch { item })
    }
}

/// Collects the distinct output slots a term uses, ascending (`G3TranslateTerm`: W 1, R one node,
/// before each; and W 1, R 4, C 8 per collected slot compared).
fn used_slots(
    account: &mut Account,
    term: &Term,
    used: &mut [u32; 8],
    count: &mut usize,
) -> Result<(), G3Error> {
    account.charge(
        Event::G3TranslateTerm,
        Debit {
            work: 1,
            read: size_of::<Term>() as u64,
            ..Debit::NONE
        },
    )?;
    if let Term::App(slot, arguments) = term {
        // Each collected slot read is compared with this one (R 4, C 4 + 4), before it (B128-1).
        let mut at = 0;
        let mut present = false;
        while at < *count {
            account.charge(
                Event::G3TranslateTerm,
                Debit {
                    work: 1,
                    read: 4,
                    compare: 8,
                    ..Debit::NONE
                },
            )?;
            match used[at].cmp(slot) {
                Ordering::Less => at += 1,
                Ordering::Equal => {
                    present = true;
                    break;
                }
                Ordering::Greater => break,
            }
        }
        if !present {
            if *count == used.len() {
                return Err(G3Error::EntranceInvariant);
            }
            used.copy_within(at..*count, at + 1);
            used[at] = *slot;
            *count += 1;
        }
        for argument in arguments {
            used_slots(account, argument, used, count)?;
        }
    }
    Ok(())
}

/// The observation section: the request's limits and the disposition, then nothing more. The
/// account observations are the producer's own and are not rederived.
fn observations(
    limits: &G3Limits,
    account: &mut Account,
    reader: &mut Reader<'_>,
) -> Result<(), G3Error> {
    let mismatch = |at: u64| G3Error::ReceiptMismatch {
        section: Section::Observations.code(),
        at,
    };
    // The request's limits are read and their encoding written (B128-3).
    let expected = receipt::limits_record(account, Event::G3ReplayWrite, 160, limits)?;
    let found = reader.take(account, expected.len())?;
    if !equal(account, &expected, found)? {
        return Err(mismatch(0));
    }
    reader.take(account, OBSERVATION_BYTES - expected.len() - 1)?;
    let disposition = reader.take(account, 1)?;
    if disposition != [PRODUCED_FOR_REPLAY] {
        return Err(mismatch(1));
    }
    reader.finish()
}
