//! The extraction receipt `LOOM-G3-RECEIPT-1` (design §8). It is an external, versioned source
//! receipt, not an MG relation: fixed little-endian scalars, counted vectors and exact bytes, in six
//! sections, with no implicit sorting.
//!
//! 0. **Header:** magic (16), version (u32), profile identifier (u16 length and bytes), event
//!    registry identity (32), export digest (32) and length (u64), then the selected outputs (u32
//!    count): each class name index (u32), view (u8: 1 direct, 2 algebraic-core view) and structured
//!    name (u32 segment count; each segment is tag 1 with a u32 length and its text, or tag 2 with a
//!    u64).
//! 1. **Census:** row count (u32), every census row in census order ([`ROW_BYTES`] each), then the
//!    closure's dependency and group edge counts (u64 each).
//! 2. **Evidence:** the G3-derived telescope evidence of each output (u32 count): class (u32),
//!    constructor field count (u64), operation slots (u32 count, [`SLOT_BYTES`] each), law fields
//!    (u32 count, [`LAW_BYTES`] each) and the checked constructor binders, carrier first (u32 count,
//!    [`BINDER_BYTES`] each). It sits beside the census's G2 metadata rows, which stay `Absent`; it
//!    never replaces them.
//! 3. **Paths:** the helper paths (u32 count, [`PATH_BYTES`] each).
//! 4. **Outputs:** each output (u32 count): declaration and structure references (34 each), the
//!    structure's three populations (u64 each) and its template references (u32 count, 34 each).
//! 5. **Observations:** the request's [`G3Limits`] (20 u64), the account's W, R, C, O, H and A spent,
//!    live and peak live bytes (8 u64) and the disposition (u8, 1: produced for replay).
//!
//! Every byte is priced before it is written. The receipt is sized first (`G3ReceiptSize`, which
//! also checks `G3Limits::receipt_rows` and `receipt_bytes`), reserved (`G3ReceiptReserve`), its
//! bindings read (`G3ReceiptBinding`) and its rows and items encoded (`G3ReceiptEncode`). Its hash
//! (`G3ReceiptHash`) and the observation write (`G3ReceiptObserve`) are charged before the
//! observations are read from the account, so they are final; the hand-off is `G3ReceiptHandoff`.
//! The digest is external: it covers every byte and is not part of them.

use std::mem::size_of;

use master_graph_types::composition::wire::Sha256;
use master_graph_types::composition::{
    Account, CounterId, Debit, EVENT_REGISTRY_ID, Event, ExternalBound, Key,
};

use super::census::{
    ArtifactField, Category, Census, DeclarationField, Disposition, Fact, Gap, Observation, Row,
    RowKey,
};
use super::profile::{OUTPUTS, PROFILE_ID};
use super::source::{Binder, CheckedSource, NameRec};
use super::translate::{Destination, Evidence, Extraction, HelperPath, LawEvidence, OperationSlot};
use super::{G3Error, G3Limits};

pub const MAGIC: &[u8; 16] = b"LOOM-G3-RECEIPT\0";
pub const VERSION: u32 = 1;
/// One census row: key tag (1), four key words (16), disposition (1), observation tag and value
/// (2).
pub const ROW_BYTES: usize = 20;
/// One operation slot: class (4), field (8), dictionary (4), dictionary field (8), arity (4).
pub const SLOT_BYTES: usize = 28;
/// One law field: field (8), variables (4).
pub const LAW_BYTES: usize = 12;
/// One constructor binder: name hint (4), mode (1: 1 default, 2 implicit, 3 strict implicit,
/// 4 instance implicit).
pub const BINDER_BYTES: usize = 5;
/// One helper path: helper (4), field (8), destination tag (1), source field (8), slot (4).
pub const PATH_BYTES: usize = 25;
/// A typed content reference.
pub const REFERENCE_BYTES: usize = 34;
/// The observation section: 20 limits, 8 account observations, the disposition.
pub const OBSERVATION_BYTES: usize = 8 * 20 + 8 * 8 + 1;
/// The disposition of a receipt the producer hands to the replay.
pub const PRODUCED_FOR_REPLAY: u8 = 1;
/// The longest structured name this receipt frames.
const NAME_DEPTH: usize = 16;

/// The receipt sections, as `G3Error::ReceiptMismatch` names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Header,
    Census,
    Evidence,
    Paths,
    Outputs,
    Observations,
}

impl Section {
    pub const fn code(self) -> u8 {
        self as u8
    }
}

/// An encoded receipt and its external SHA-256. It holds its live bytes until released.
#[derive(Debug)]
pub struct ExtractionReceipt {
    bytes: Vec<u8>,
    digest: [u8; 32],
    footprint: u64,
}

impl ExtractionReceipt {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn digest(&self) -> [u8; 32] {
        self.digest
    }

    pub fn release(self, account: &mut Account) {
        let footprint = self.footprint;
        drop(self);
        account.release(footprint);
    }
}

/// The view an output's receipt names.
const fn view(output: usize) -> u8 {
    if output == 0 { 1 } else { 2 }
}

fn category_code(category: Category) -> u32 {
    match category {
        Category::Class => 1,
        Category::Projection => 2,
        Category::Helper => 3,
        Category::Constructor => 4,
        Category::Recursor => 5,
        Category::Dependency => 6,
        Category::ArchiveSurplus => 7,
    }
}

fn artifact_code(field: ArtifactField) -> u32 {
    match field {
        ArtifactField::PackageName => 1,
        ArtifactField::PackageVersion => 2,
        ArtifactField::ModuleName => 3,
        ArtifactField::SourceContentHash => 4,
        ArtifactField::EnvironmentFingerprint => 5,
    }
}

fn declaration_field_code(field: DeclarationField) -> u32 {
    match field {
        DeclarationField::Binders => 1,
        DeclarationField::Attributes => 2,
        DeclarationField::InstanceMetadata => 3,
        DeclarationField::NormalizedFingerprint => 4,
        DeclarationField::Transparency => 5,
        DeclarationField::ExecutionStatus => 6,
    }
}

fn disposition_code(disposition: Disposition) -> u8 {
    match disposition {
        Disposition::DirectSort => 1,
        Disposition::DirectOperation => 2,
        Disposition::DirectLaw => 3,
        Disposition::CheckedProjectionToSlot => 4,
        Disposition::CheckedHelperPathToSlot => 5,
        Disposition::RepresentationOnlyForThisView => 6,
        Disposition::RetainedUnsupported => 7,
        Disposition::Rejected => 8,
    }
}

fn gap_code(gap: Gap) -> u8 {
    match gap {
        Gap::PackageNotExported => 1,
        Gap::ModuleNotExported => 2,
        Gap::SourceContentNotExported => 3,
        Gap::EnvironmentFingerprintUndecided => 4,
        Gap::TelescopePolicyUndecided => 5,
        Gap::AttributesNotExported => 6,
        Gap::InstanceMetadataNotExported => 7,
        Gap::FingerprintContractUndecided => 8,
        Gap::ReducibilityStatusNotExported => 9,
        Gap::ExecutionQualifiersNotExported => 10,
        Gap::StructureAndClassInfoNotExported => 11,
    }
}

fn fact_code(fact: Fact) -> u8 {
    match fact {
        Fact::OutParam => 1,
        Fact::SemiOutParam => 2,
        Fact::Unsafe => 3,
        Fact::Partial => 4,
        Fact::Opaque => 5,
    }
}

/// The frozen encoding of one census row. Absent marker words are `u32::MAX`.
pub fn encode_row(row: &Row) -> [u8; ROW_BYTES] {
    let none = u32::MAX;
    let (tag, words) = match row.key {
        RowKey::Declaration { category, name } => (1_u8, [category_code(category), name, 0, 0]),
        RowKey::Field { owner, index } => (2, [owner, index, 0, 0]),
        RowKey::Artifact(field) => (3, [artifact_code(field), 0, 0, 0]),
        RowKey::DeclarationMetadata { name, field } => {
            (4, [name, declaration_field_code(field), 0, 0])
        }
        RowKey::ExportHeader => (5, [0, 0, 0, 0]),
        RowKey::Role {
            expression,
            binder_type,
            marker,
        } => {
            let (function, name) = marker.unwrap_or((none, none));
            (6, [expression, binder_type, function, name])
        }
    };
    let (observation, value) = match row.observation {
        Observation::Declared => (1_u8, 0_u8),
        Observation::Absent(gap) => (2, gap_code(gap)),
        Observation::Present(fact) => (3, fact_code(fact)),
        Observation::ExportHeader => (4, 0),
    };
    let mut bytes = [0_u8; ROW_BYTES];
    bytes[0] = tag;
    for (at, word) in words.iter().enumerate() {
        bytes[1 + 4 * at..5 + 4 * at].copy_from_slice(&word.to_le_bytes());
    }
    bytes[17] = disposition_code(row.disposition);
    bytes[18] = observation;
    bytes[19] = value;
    bytes
}

pub fn encode_slot(slot: &OperationSlot) -> [u8; SLOT_BYTES] {
    let mut bytes = [0_u8; SLOT_BYTES];
    bytes[0..4].copy_from_slice(&slot.class.to_le_bytes());
    bytes[4..12].copy_from_slice(&slot.field.to_le_bytes());
    bytes[12..16].copy_from_slice(&slot.dictionary.to_le_bytes());
    bytes[16..24].copy_from_slice(&slot.dictionary_field.to_le_bytes());
    bytes[24..28].copy_from_slice(&slot.arity.to_le_bytes());
    bytes
}

pub fn encode_law(law: &LawEvidence) -> [u8; LAW_BYTES] {
    let mut bytes = [0_u8; LAW_BYTES];
    bytes[0..8].copy_from_slice(&law.field.to_le_bytes());
    bytes[8..12].copy_from_slice(&law.variables.to_le_bytes());
    bytes
}

pub fn encode_binder(binder: &(u32, Binder)) -> [u8; BINDER_BYTES] {
    let (name, mode) = *binder;
    let mut bytes = [0_u8; BINDER_BYTES];
    bytes[0..4].copy_from_slice(&name.to_le_bytes());
    bytes[4] = match mode {
        Binder::Default => 1,
        Binder::Implicit => 2,
        Binder::StrictImplicit => 3,
        Binder::InstImplicit => 4,
    };
    bytes
}

pub fn encode_path(path: &HelperPath) -> [u8; PATH_BYTES] {
    let (tag, source_field, slot) = match path.destination {
        Destination::Dictionary { source_field } => (1_u8, source_field, 0_u32),
        Destination::Law { source_field, slot } => (2, source_field, slot),
    };
    let mut bytes = [0_u8; PATH_BYTES];
    bytes[0..4].copy_from_slice(&path.helper.to_le_bytes());
    bytes[4..12].copy_from_slice(&path.field.to_le_bytes());
    bytes[12] = tag;
    bytes[13..21].copy_from_slice(&source_field.to_le_bytes());
    bytes[21..25].copy_from_slice(&slot.to_le_bytes());
    bytes
}

pub fn encode_limits(limits: &G3Limits) -> [u8; 160] {
    let values = [
        limits.input_bytes,
        limits.line_bytes,
        limits.json_nesting,
        limits.table_entries,
        limits.declarations,
        limits.group_edges,
        limits.expression_depth,
        limits.delta_depth,
        limits.telescope_fields,
        limits.substitution_entries,
        limits.receiver_path,
        limits.generated_nodes,
        limits.generated_depth,
        limits.reduction_steps,
        limits.memo_entries,
        limits.memo_key_bytes,
        limits.memo_result_bytes,
        limits.dependency_edges,
        limits.receipt_rows,
        limits.receipt_bytes,
    ];
    let mut bytes = [0_u8; 160];
    for (at, value) in values.iter().enumerate() {
        bytes[8 * at..8 * at + 8].copy_from_slice(&value.to_le_bytes());
    }
    bytes
}

/// The request's limits, read and encoded (B128-3): the read and the encoding's write are charged
/// before the limits are read (`event`: W 1, R |G3Limits|, O `output`; the producer's observation
/// write pays its whole section here).
pub(super) fn limits_record(
    account: &mut Account,
    event: Event,
    output: u64,
    limits: &G3Limits,
) -> Result<[u8; 160], G3Error> {
    account.charge(
        event,
        Debit {
            work: 1,
            read: size_of::<G3Limits>() as u64,
            output,
            ..Debit::NONE
        },
    )?;
    Ok(encode_limits(limits))
}

/// The structured name of `name` as its segment entries, root first, each read once
/// (`G3ReceiptBinding`: W 1, R one name record) before it is used.
pub(super) fn name_chain(
    source: &CheckedSource<'_>,
    account: &mut Account,
    event: Event,
    name: u32,
) -> Result<([u32; NAME_DEPTH], usize), G3Error> {
    let mut chain = [0_u32; NAME_DEPTH];
    let mut depth = 0;
    let mut at = name;
    loop {
        account.charge(
            event,
            Debit {
                work: 1,
                read: size_of::<NameRec>() as u64,
                ..Debit::NONE
            },
        )?;
        match source.names()[at as usize] {
            NameRec::Anonymous => break,
            NameRec::Str { pre, .. } | NameRec::Num { pre, .. } => {
                if depth == NAME_DEPTH {
                    return Err(G3Error::EntranceInvariant);
                }
                chain[depth] = at;
                depth += 1;
                at = pre;
            }
        }
    }
    chain[..depth].reverse();
    Ok((chain, depth))
}

/// One name record, read under its own charge (`event`: W 1, R |NameRec|) before it is used
/// (B128-3): every reread of a record after `name_chain`'s traversal pays again.
pub(super) fn name_record(
    source: &CheckedSource<'_>,
    account: &mut Account,
    event: Event,
    entry: u32,
) -> Result<NameRec, G3Error> {
    if entry as usize >= source.names().len() {
        return Err(G3Error::EntranceInvariant);
    }
    account.charge(
        event,
        Debit {
            work: 1,
            read: size_of::<NameRec>() as u64,
            ..Debit::NONE
        },
    )?;
    Ok(source.names()[entry as usize])
}

/// The framed bytes of one name segment, from its already read record: tag 1, u32 length and text;
/// or tag 2 and a u64.
fn segment_bytes(record: &NameRec) -> u64 {
    match *record {
        NameRec::Str { text, .. } => 1 + 4 + u64::from(text.len),
        NameRec::Num { .. } => 1 + 8,
        NameRec::Anonymous => 0,
    }
}

/// The source text bytes one segment's framing reads (a string's text; none for a number).
fn segment_text(record: &NameRec) -> u64 {
    match *record {
        NameRec::Str { text, .. } => u64::from(text.len),
        NameRec::Num { .. } | NameRec::Anonymous => 0,
    }
}

fn append_segment(source: &CheckedSource<'_>, record: NameRec, out: &mut Vec<u8>) {
    match record {
        NameRec::Str { text, .. } => {
            out.push(1);
            out.extend_from_slice(&text.len.to_le_bytes());
            out.extend_from_slice(source.text(text));
        }
        NameRec::Num { value, .. } => {
            out.push(2);
            out.extend_from_slice(&value.to_le_bytes());
        }
        NameRec::Anonymous => {}
    }
}

/// The header bytes for the selected outputs `classes` of `source`, appended to `out`. Each
/// segment's record is read again (`name_record`), then its source text read and its framing written
/// (`event`: W 1, R the text, O the framed bytes), each before it happens (B128-3).
pub(super) fn append_header(
    source: &CheckedSource<'_>,
    classes: &[u32; 2],
    account: &mut Account,
    event: Event,
    out: &mut Vec<u8>,
) -> Result<(), G3Error> {
    let anchor = source.anchor();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&(PROFILE_ID.len() as u16).to_le_bytes());
    out.extend_from_slice(PROFILE_ID.as_bytes());
    out.extend_from_slice(&EVENT_REGISTRY_ID);
    out.extend_from_slice(&anchor.digest);
    out.extend_from_slice(&anchor.length.to_le_bytes());
    out.extend_from_slice(&(classes.len() as u32).to_le_bytes());
    for (output, &class) in classes.iter().enumerate() {
        let (chain, depth) = name_chain(source, account, event, class)?;
        out.extend_from_slice(&class.to_le_bytes());
        out.push(view(output));
        out.extend_from_slice(&(depth as u32).to_le_bytes());
        for &entry in &chain[..depth] {
            let record = name_record(source, account, event, entry)?;
            account.charge(
                event,
                Debit {
                    work: 1,
                    read: segment_text(&record),
                    output: segment_bytes(&record),
                    ..Debit::NONE
                },
            )?;
            append_segment(source, record, out);
        }
    }
    Ok(())
}

/// The header's fixed bytes: magic, version, profile, registry, anchor, the selected count and,
/// for each of the two outputs, its class, view and segment count.
pub(super) const fn header_fixed() -> u64 {
    (16 + 4 + 2 + PROFILE_ID.len() + 32 + 32 + 8 + 4 + 2 * (4 + 1 + 4)) as u64
}

/// The header length for the selected outputs `classes`, from the grammar: each name's chain is
/// traversed and each segment's record read again (`name_record`) before it is sized.
pub(super) fn header_bytes(
    source: &CheckedSource<'_>,
    classes: &[u32; 2],
    account: &mut Account,
    event: Event,
) -> Result<u64, G3Error> {
    let mut bytes = header_fixed();
    for &class in classes {
        let (chain, depth) = name_chain(source, account, event, class)?;
        for &entry in &chain[..depth] {
            bytes += segment_bytes(&name_record(source, account, event, entry)?);
        }
    }
    Ok(bytes)
}

/// One output's evidence bytes: its class, field count, slots, laws and binders.
fn evidence_bytes(evidence: &Evidence, binders: usize) -> u64 {
    (4 + 8
        + 4
        + evidence.operations.len() * SLOT_BYTES
        + 4
        + evidence.laws.len() * LAW_BYTES
        + 4
        + binders * BINDER_BYTES) as u64
}

const OUTPUT_FIXED: u64 = (2 * REFERENCE_BYTES + 3 * 8 + 4) as u64;

/// The selected metadata the sizing reads (B128-3): each output's class (4) and its operation,
/// law, binder and template counts (8 each), and the census row and path counts (8 each).
pub(super) const SIZING_METADATA: u64 = 2 * (4 + 4 * 8) + 2 * 8;

/// Encodes the receipt of `extraction` from `source` and its `census` under `account`. The metadata
/// the sizing reads is charged first (`G3ReceiptSize`: W 1, R `SIZING_METADATA`).
pub fn encode(
    source: &CheckedSource<'_>,
    census: &Census,
    extraction: &Extraction,
    limits: &G3Limits,
    account: &mut Account,
) -> Result<ExtractionReceipt, G3Error> {
    account.charge(
        Event::G3ReceiptSize,
        Debit {
            work: 1,
            read: SIZING_METADATA,
            ..Debit::NONE
        },
    )?;
    let classes = [extraction.evidence(0).class, extraction.evidence(1).class];
    let rows = census.rows().len() as u64;
    let paths = extraction.paths().len() as u64;
    // Sizing: one visit per row, path and output item.
    let mut items = rows + paths;
    let mut total = header_bytes(source, &classes, account, Event::G3ReceiptSize)?;
    total += 4 + rows * ROW_BYTES as u64 + 16;
    total += 4;
    for output in 0..OUTPUTS.len() {
        let evidence = extraction.evidence(output);
        let binders = extraction.binders(output).len();
        items += (evidence.operations.len() + evidence.laws.len() + binders) as u64;
        total += evidence_bytes(evidence, binders);
    }
    total += 4 + paths * PATH_BYTES as u64;
    total += 4;
    for output in 0..OUTPUTS.len() {
        let templates = extraction.templates(output).len() as u64;
        items += templates;
        total += OUTPUT_FIXED + templates * REFERENCE_BYTES as u64;
    }
    total += OBSERVATION_BYTES as u64;
    account.charge_external(
        Event::G3ReceiptSize,
        Debit::work(items + 1),
        &[
            (ExternalBound::ReceiptRows, rows, limits.receipt_rows),
            (ExternalBound::ReceiptBytes, total, limits.receipt_bytes),
        ],
    )?;
    account.reserve(Event::G3ReceiptReserve, total)?;
    let mut bytes = Vec::new();
    if bytes.try_reserve_exact(total as usize).is_err() {
        account.release(total);
        return Err(G3Error::AllocationFailed { bytes: total });
    }
    match fill(
        source, census, extraction, limits, &classes, total, &mut bytes, account,
    ) {
        Ok(digest) => match account.charge(Event::G3ReceiptHandoff, Debit::work(1)) {
            Ok(()) => Ok(ExtractionReceipt {
                bytes,
                digest,
                footprint: total,
            }),
            Err(refusal) => {
                drop(bytes);
                account.release(total);
                Err(refusal.into())
            }
        },
        Err(error) => {
            drop(bytes);
            account.release(total);
            Err(error)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn fill(
    source: &CheckedSource<'_>,
    census: &Census,
    extraction: &Extraction,
    limits: &G3Limits,
    classes: &[u32; 2],
    total: u64,
    out: &mut Vec<u8>,
    account: &mut Account,
) -> Result<[u8; 32], G3Error> {
    // The profile, registry and anchor bindings are read; the fixed header fields are written
    // (including the selected count). Also the four other section counts (census rows, evidence,
    // paths and outputs; 4 each; the row and path counts read, 8 each) and the census's two edge
    // counts (8 each, read from the census).
    let anchor_bytes = (2 + PROFILE_ID.len() + 32 + 32 + 8) as u64;
    account.charge(
        Event::G3ReceiptBinding,
        Debit {
            work: 1,
            read: anchor_bytes + 16 + 16,
            output: header_fixed() + 4 * 4 + 16,
            ..Debit::NONE
        },
    )?;
    append_header(source, classes, account, Event::G3ReceiptBinding, out)?;
    // Census.
    out.extend_from_slice(&(census.rows().len() as u32).to_le_bytes());
    for row in census.rows() {
        account.charge(
            Event::G3ReceiptEncode,
            Debit {
                work: 1,
                read: size_of::<Row>() as u64,
                output: ROW_BYTES as u64,
                ..Debit::NONE
            },
        )?;
        out.extend_from_slice(&encode_row(row));
    }
    let (dependency, group) = census.edges();
    out.extend_from_slice(&dependency.to_le_bytes());
    out.extend_from_slice(&group.to_le_bytes());
    // Evidence.
    out.extend_from_slice(&(OUTPUTS.len() as u32).to_le_bytes());
    for output in 0..OUTPUTS.len() {
        let evidence = extraction.evidence(output);
        // The evidence record and its binder count (8).
        account.charge(
            Event::G3ReceiptEncode,
            Debit {
                work: 1,
                read: size_of::<Evidence>() as u64 + 8,
                output: 4 + 8 + 4 + 4 + 4,
                ..Debit::NONE
            },
        )?;
        out.extend_from_slice(&evidence.class.to_le_bytes());
        out.extend_from_slice(&evidence.fields.to_le_bytes());
        out.extend_from_slice(&(evidence.operations.len() as u32).to_le_bytes());
        for slot in &evidence.operations {
            account.charge(
                Event::G3ReceiptEncode,
                Debit {
                    work: 1,
                    read: size_of::<OperationSlot>() as u64,
                    output: SLOT_BYTES as u64,
                    ..Debit::NONE
                },
            )?;
            out.extend_from_slice(&encode_slot(slot));
        }
        out.extend_from_slice(&(evidence.laws.len() as u32).to_le_bytes());
        for law in &evidence.laws {
            account.charge(
                Event::G3ReceiptEncode,
                Debit {
                    work: 1,
                    read: size_of::<LawEvidence>() as u64,
                    output: LAW_BYTES as u64,
                    ..Debit::NONE
                },
            )?;
            out.extend_from_slice(&encode_law(law));
        }
        let binders = extraction.binders(output);
        out.extend_from_slice(&(binders.len() as u32).to_le_bytes());
        for binder in binders {
            account.charge(
                Event::G3ReceiptEncode,
                Debit {
                    work: 1,
                    read: size_of::<(u32, Binder)>() as u64,
                    output: BINDER_BYTES as u64,
                    ..Debit::NONE
                },
            )?;
            out.extend_from_slice(&encode_binder(binder));
        }
    }
    // Paths.
    out.extend_from_slice(&(extraction.paths().len() as u32).to_le_bytes());
    for path in extraction.paths() {
        account.charge(
            Event::G3ReceiptEncode,
            Debit {
                work: 1,
                read: size_of::<HelperPath>() as u64,
                output: PATH_BYTES as u64,
                ..Debit::NONE
            },
        )?;
        out.extend_from_slice(&encode_path(path));
    }
    // Outputs.
    out.extend_from_slice(&(OUTPUTS.len() as u32).to_le_bytes());
    for output in 0..OUTPUTS.len() {
        let templates = extraction.templates(output);
        account.charge(
            Event::G3ReceiptEncode,
            Debit {
                work: 1,
                // The two references, three populations and the template count (8).
                read: 2 * size_of::<Key>() as u64 + 24 + 8,
                output: OUTPUT_FIXED,
                ..Debit::NONE
            },
        )?;
        out.extend_from_slice(&extraction.declaration(output).reference());
        let structure = extraction.structure(output);
        out.extend_from_slice(&structure.key().reference());
        for population in structure.populations() {
            out.extend_from_slice(&population.to_le_bytes());
        }
        out.extend_from_slice(&(templates.len() as u32).to_le_bytes());
        for template in templates {
            account.charge(
                Event::G3ReceiptEncode,
                Debit {
                    work: 1,
                    read: size_of::<Key>() as u64,
                    output: REFERENCE_BYTES as u64,
                    ..Debit::NONE
                },
            )?;
            out.extend_from_slice(&template.reference());
        }
    }
    // The hash and the observation write are paid first, so the observations are final.
    account.charge(
        Event::G3ReceiptHash,
        Debit {
            work: 1,
            read: total,
            hashed: total,
            ..Debit::NONE
        },
    )?;
    // The observation write, with the request's limits read (`limits_record`, B128-3).
    let limits = limits_record(
        account,
        Event::G3ReceiptObserve,
        OBSERVATION_BYTES as u64,
        limits,
    )?;
    out.extend_from_slice(&limits);
    for counter in [
        CounterId::Work,
        CounterId::Read,
        CounterId::Compare,
        CounterId::Output,
        CounterId::Hashed,
        CounterId::Allowance,
    ] {
        out.extend_from_slice(&account.spent(counter).to_le_bytes());
    }
    out.extend_from_slice(&account.live().to_le_bytes());
    out.extend_from_slice(&account.live_peak().to_le_bytes());
    out.push(PRODUCED_FOR_REPLAY);
    if out.len() as u64 != total {
        return Err(G3Error::EntranceInvariant);
    }
    let mut hasher = Sha256::new();
    hasher.update(out);
    Ok(hasher.finish())
}

/// The byte offsets of the receipt's sections and of its first census row, found by framing alone
/// (no comparison, no charge); `None` when the framing does not parse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub census: usize,
    pub rows: usize,
    pub row_count: usize,
    pub evidence: usize,
    pub paths: usize,
    pub outputs: usize,
    pub observations: usize,
}

impl ExtractionReceipt {
    /// Test only: a receipt over `bytes`, reserved and hashed like a produced one, for coherent
    /// mutation controls (counts, framing and digest recomputed).
    #[cfg(test)]
    pub(super) fn rebuild(bytes: Vec<u8>, account: &mut Account) -> Result<Self, G3Error> {
        let total = bytes.len() as u64;
        account.reserve(Event::G3ReceiptReserve, total)?;
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        Ok(ExtractionReceipt {
            bytes,
            digest: hasher.finish(),
            footprint: total,
        })
    }

    /// Test only: the same bytes under another supplied digest.
    #[cfg(test)]
    pub(super) fn with_digest(mut self, digest: [u8; 32]) -> Self {
        self.digest = digest;
        self
    }

    /// Test only: the section offsets of this receipt.
    #[cfg(test)]
    pub(super) fn layout(&self) -> Option<Layout> {
        layout(&self.bytes)
    }
}

/// Parses the section framing of `bytes` (no semantic check).
pub fn layout(bytes: &[u8]) -> Option<Layout> {
    let u32_at = |at: usize| -> Option<u32> {
        Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
    };
    let mut at = 16 + 4;
    let profile = u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?) as usize;
    at += 2 + profile + 32 + 32 + 8;
    let selected = u32_at(at)? as usize;
    at += 4;
    for _ in 0..selected {
        at += 4 + 1;
        let segments = u32_at(at)? as usize;
        at += 4;
        for _ in 0..segments {
            match *bytes.get(at)? {
                1 => at += 1 + 4 + u32_at(at + 1)? as usize,
                2 => at += 1 + 8,
                _ => return None,
            }
        }
    }
    let census = at;
    let row_count = u32_at(at)? as usize;
    let rows = at + 4;
    at = rows + row_count * ROW_BYTES + 16;
    let evidence = at;
    let outputs = u32_at(at)? as usize;
    at += 4;
    for _ in 0..outputs {
        at += 4 + 8;
        at += 4 + u32_at(at)? as usize * SLOT_BYTES;
        at += 4 + u32_at(at)? as usize * LAW_BYTES;
        at += 4 + u32_at(at)? as usize * BINDER_BYTES;
    }
    let paths = at;
    at += 4 + u32_at(at)? as usize * PATH_BYTES;
    let outputs_at = at;
    let count = u32_at(at)? as usize;
    at += 4;
    for _ in 0..count {
        at += 2 * REFERENCE_BYTES + 24;
        at += 4 + u32_at(at)? as usize * REFERENCE_BYTES;
    }
    let observations = at;
    if at + OBSERVATION_BYTES != bytes.len() {
        return None;
    }
    Some(Layout {
        census,
        rows,
        row_count,
        evidence,
        paths,
        outputs: outputs_at,
        observations,
    })
}
