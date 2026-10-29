//! The complete G3 source census of an admitted capture (design CENSUS.md, RESOURCE_ACCOUNT
//! section 3): the profile selection resolved by structured name, the block-complete declaration
//! closure, and one row for every selected item, field, outside dependency, archive-surplus
//! declaration, metadata observation and Lambda/Pi binder role.
//!
//! The closure starts at the selected declarations and follows, to a fixed point, the constants and
//! projection type names of every reached type, value and recursor-rule right-hand side, the
//! declared groups (`all`, constructor lists, constructor inductives, rule constructors) and every
//! sibling of a reached inductive block. Each expression is visited at most once. A referenced name
//! that no record declares refuses (`MissingDeclarationDependency`).
//!
//! Every read is charged before it happens, as a whole record of its layout: a declaration record,
//! type, constructor, recursor or rule record, expression record or census row is
//! `size_of::<T>()` bytes; an index, queue, order or name entry is 4 bytes; a state or seen flag is
//! 1 byte. Visits and reads are `G3CensusRecordVisit`, expression child tests and visits
//! `G3CensusEdgeVisit`, sorted-index probes `G3CensusProbe` (W 1, R 4, C 8), edge bounds
//! `G3CensusResolve`, workspace and row regions `G3CensusReserve`, workspace writes
//! `G3CensusWrite`, row writes `G3CensusRow` and complete comparisons `G3CensusCompare`.
//!
//! Rows have one frozen order: selected rows in profile order (class, then each field and its
//! projection, constructor, recursor; then the helpers), reached outside dependencies and then
//! archive surplus in declaration order, the five artifact rows, six rows per declaration in
//! declaration order, the export header, and the binder roles in expression order. [`check`]
//! recounts any census against the profile populations; [`compare`] compares two censuses row by
//! row. Neither trusts the producer; neither is source replay. A census records the anchor of the
//! source it was derived from (its last write), so a consumer can bind it to that same source.

use std::mem::size_of;

use master_graph_types::composition::{Account, Debit, Event, ExternalBound, SourceAnchor};

use super::profile::{
    CLASSES, EXPECTED, HELPERS, OUT_PARAM, PLUMBING, SELECTED_ROWS, SEMI_OUT_PARAM,
};
use super::source::{
    CheckedSource, CtorRec, DeclRec, ExprRec, RecRec, RuleRec, Safety, Span, TypeRec,
};
use super::{Exact, G3Error, G3Limits};

/// The primary disposition of a census row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition {
    DirectSort,
    DirectOperation,
    DirectLaw,
    CheckedProjectionToSlot,
    CheckedHelperPathToSlot,
    RepresentationOnlyForThisView,
    RetainedUnsupported,
    /// A permitted failure tag; no baseline row receives it.
    Rejected,
}

/// The declaration categories of the census.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Class,
    Projection,
    Helper,
    Constructor,
    Recursor,
    Dependency,
    ArchiveSurplus,
}

/// The source-artifact fields an export cannot supply (G2 normalized.rs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtifactField {
    PackageName,
    PackageVersion,
    ModuleName,
    SourceContentHash,
    EnvironmentFingerprint,
}

impl ArtifactField {
    pub const ALL: [ArtifactField; 5] = [
        ArtifactField::PackageName,
        ArtifactField::PackageVersion,
        ArtifactField::ModuleName,
        ArtifactField::SourceContentHash,
        ArtifactField::EnvironmentFingerprint,
    ];
}

/// The per-declaration normalized metadata fields (G2 normalized.rs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclarationField {
    Binders,
    Attributes,
    InstanceMetadata,
    NormalizedFingerprint,
    Transparency,
    ExecutionStatus,
}

impl DeclarationField {
    pub const ALL: [DeclarationField; 6] = [
        DeclarationField::Binders,
        DeclarationField::Attributes,
        DeclarationField::InstanceMetadata,
        DeclarationField::NormalizedFingerprint,
        DeclarationField::Transparency,
        DeclarationField::ExecutionStatus,
    ];
}

/// Why a metadata observation is absent (G2's `ExportGap`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gap {
    PackageNotExported,
    ModuleNotExported,
    SourceContentNotExported,
    EnvironmentFingerprintUndecided,
    TelescopePolicyUndecided,
    AttributesNotExported,
    InstanceMetadataNotExported,
    FingerprintContractUndecided,
    ReducibilityStatusNotExported,
    ExecutionQualifiersNotExported,
    StructureAndClassInfoNotExported,
}

/// A present metadata observation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fact {
    OutParam,
    SemiOutParam,
    Unsafe,
    Partial,
    Opaque,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Observation {
    /// A declaration or field row: its content stays in the source.
    Declared,
    Absent(Gap),
    Present(Fact),
    /// The exact export header line.
    ExportHeader,
}

/// The structural identity of a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKey {
    Declaration {
        category: Category,
        name: u32,
    },
    /// Constructor field `index` of the selected class `owner`.
    Field {
        owner: u32,
        index: u32,
    },
    Artifact(ArtifactField),
    DeclarationMetadata {
        name: u32,
        field: DeclarationField,
    },
    ExportHeader,
    /// The role of a Lambda or Pi binder; `marker` is the immediate function expression and its
    /// constant name when the binder type applies a constant.
    Role {
        expression: u32,
        binder_type: u32,
        marker: Option<(u32, u32)>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub key: RowKey,
    pub disposition: Disposition,
    pub observation: Observation,
}

/// The counted populations of a census.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Population {
    Class,
    Field,
    Projection,
    Helper,
    Constructor,
    Recursor,
    Dependency,
    ArchiveSurplus,
    Metadata,
    RoleAbsent,
    RoleOutParam,
    RoleSemiOutParam,
    /// Selected and outside-dependency declarations: the closure.
    Reached,
    Total,
}

pub const POPULATIONS: usize = 14;

impl Population {
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// A complete census. Its rows are private to the G3 module; it releases its storage explicitly.
/// `source` is the anchor of the admitted source it was derived from.
#[derive(Debug)]
pub struct Census {
    pub(super) rows: Vec<Row>,
    pub(super) footprint: u64,
    pub(super) dependency_edges: u64,
    pub(super) group_edges: u64,
    pub(super) source: SourceAnchor,
}

impl Census {
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// The anchor of the source this census was derived from.
    pub fn source(&self) -> SourceAnchor {
        self.source
    }

    /// The closure's dependency and declared-group edge counts, as checked against
    /// `G3Limits::dependency_edges` and `G3Limits::group_edges`.
    pub fn edges(&self) -> (u64, u64) {
        (self.dependency_edges, self.group_edges)
    }

    pub fn footprint(&self) -> u64 {
        self.footprint
    }

    /// Disposes of the rows, then releases their live bytes.
    pub fn release(self, account: &mut Account) {
        let footprint = self.footprint;
        drop(self);
        account.release(footprint);
    }
}

/// How a declared constant is stored: a whole record, or one part of an inductive block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Plain,
    Type,
    Ctor,
    Rec,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct DeclRef {
    record: u32,
    part: Part,
    slot: u32,
}

const UNREACHED: u8 = 0;
const REACHED: u8 = 1;
const SELECTED: u8 = 2;

/// The closure workspace, all indexed by position in `CheckedSource::declared` or by expression.
#[derive(Default)]
struct Workspace {
    decl_of: Exact<DeclRef>,
    state: Exact<u8>,
    /// Declared positions in declaration order.
    order: Exact<u32>,
    queue: Exact<u32>,
    seen: Exact<bool>,
    stack: Exact<u32>,
    dependency_edges: u64,
    group_edges: u64,
    footprint: u64,
}

/// Charges one visit that reads `bytes` (`G3CensusRecordVisit`: W 1, R bytes).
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

/// The whole-record read of one `T`.
fn layout<T>() -> u64 {
    size_of::<T>() as u64
}

fn write(account: &mut Account, bytes: u64) -> Result<(), G3Error> {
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

/// Pushes into an exact workspace vector after pricing the write.
fn push<T>(account: &mut Account, items: &mut Exact<T>, item: T) -> Result<(), G3Error> {
    if !items.has_room(1) {
        return Err(G3Error::EntranceInvariant);
    }
    write(account, layout::<T>())?;
    items.push(item)
}

impl Workspace {
    /// Reserves the six vectors one by one into an owned bundle. On any refusal the bundle, holding
    /// every region already granted, is disposed of before its live bytes are released (C146-2).
    fn reserve(source: &CheckedSource<'_>, account: &mut Account) -> Result<Workspace, G3Error> {
        let mut work = Workspace::default();
        match work.fill(source, account) {
            Ok(()) => Ok(work),
            Err(error) => {
                let footprint = work.footprint;
                drop(work);
                account.release(footprint);
                Err(error)
            }
        }
    }

    fn fill(&mut self, source: &CheckedSource<'_>, account: &mut Account) -> Result<(), G3Error> {
        let declared = source.declared().len();
        let exprs = source.exprs().len();
        macro_rules! table {
            ($field:ident, $count:expr) => {{
                let (items, bytes) = Exact::reserve(account, Event::G3CensusReserve, $count)?;
                self.$field = items;
                self.footprint += bytes;
            }};
        }
        table!(decl_of, declared);
        table!(state, declared);
        table!(order, declared);
        table!(queue, declared);
        table!(seen, exprs);
        table!(stack, exprs);
        // The initial values are written once each, before any read.
        let initial = (declared * (size_of::<DeclRef>() + 1) + exprs) as u64;
        account.charge(
            Event::G3CensusWrite,
            Debit {
                work: (2 * declared + exprs) as u64,
                output: initial,
                ..Debit::NONE
            },
        )?;
        self.decl_of.fill(DeclRef {
            record: u32::MAX,
            part: Part::Plain,
            slot: 0,
        });
        self.state.fill(UNREACHED);
        self.seen.fill(false);
        Ok(())
    }
}

/// The position of `name` in the sorted declared-name index (each probe `G3CensusProbe`: W 1, R 4,
/// C 8, charged before it reads the entry).
fn position(
    source: &CheckedSource<'_>,
    account: &mut Account,
    name: u32,
) -> Result<Option<usize>, G3Error> {
    let declared = source.declared();
    let mut low = 0;
    let mut high = declared.len();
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
            std::cmp::Ordering::Equal => return Ok(Some(middle)),
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle,
        }
    }
    Ok(None)
}

fn span(range: Span) -> std::ops::Range<usize> {
    range.start as usize..(range.start + range.len) as usize
}

/// Calls `each(part, slot, name)` for every constant a record declares, in G2's order (an inductive
/// block's types, then constructors, then recursors). Each inductive part record is read with its
/// own charge first; a plain record's name is part of the record the caller already read.
fn declared_by(
    source: &CheckedSource<'_>,
    account: &mut Account,
    record: &DeclRec,
    mut each: impl FnMut(&mut Account, Part, u32, u32) -> Result<(), G3Error>,
) -> Result<(), G3Error> {
    match *record {
        DeclRec::Axiom { name, .. }
        | DeclRec::Def { name, .. }
        | DeclRec::Thm { name, .. }
        | DeclRec::Opaque { name, .. }
        | DeclRec::Quot { name, .. } => each(account, Part::Plain, 0, name),
        DeclRec::Inductive { types, ctors, recs } => {
            for slot in span(types) {
                visit(account, layout::<TypeRec>())?;
                let name = source.types()[slot].name;
                each(account, Part::Type, slot as u32, name)?;
            }
            for slot in span(ctors) {
                visit(account, layout::<CtorRec>())?;
                let name = source.ctors()[slot].name;
                each(account, Part::Ctor, slot as u32, name)?;
            }
            for slot in span(recs) {
                visit(account, layout::<RecRec>())?;
                let name = source.recs()[slot].name;
                each(account, Part::Rec, slot as u32, name)?;
            }
            Ok(())
        }
    }
}

/// Derives the complete census of `source` and checks it against the profile populations. The
/// closure workspace is disposed of and released before the check.
pub fn derive(
    source: &CheckedSource<'_>,
    limits: &G3Limits,
    account: &mut Account,
) -> Result<Census, G3Error> {
    let mut work = Workspace::reserve(source, account)?;
    let built = build(source, limits, account, &mut work);
    let footprint = work.footprint;
    drop(work);
    account.release(footprint);
    let census = built?;
    if let Err(error) = check(&census, account) {
        census.release(account);
        return Err(error);
    }
    Ok(census)
}

fn build(
    source: &CheckedSource<'_>,
    limits: &G3Limits,
    account: &mut Account,
    work: &mut Workspace,
) -> Result<Census, G3Error> {
    index(source, account, work)?;
    let roles = count_roles(source, account)?;
    let fields: usize = CLASSES.iter().map(|class| class.fields.len()).sum();
    let declared = source.declared().len() as u64;
    let total = fields as u64
        + declared
        + ArtifactField::ALL.len() as u64
        + DeclarationField::ALL.len() as u64 * declared
        + 1
        + roles;
    account.charge_external(
        Event::G3CensusRow,
        Debit::work(1),
        &[(ExternalBound::ReceiptRows, total, limits.receipt_rows)],
    )?;
    let (mut rows, footprint) =
        Exact::<Row>::reserve(account, Event::G3CensusReserve, total as usize)?;
    let filled = fill(source, limits, account, work, &mut rows);
    if let Err(error) = filled {
        drop(rows);
        account.release(footprint);
        return Err(error);
    }
    if rows.len() as u64 != total {
        drop(rows);
        account.release(footprint);
        return Err(G3Error::EntranceInvariant);
    }
    // The source's anchor is read and recorded with the census (its last write).
    let anchor = layout::<SourceAnchor>();
    if let Err(refusal) = account.charge(
        Event::G3CensusWrite,
        Debit {
            work: 1,
            read: anchor,
            output: anchor,
            ..Debit::NONE
        },
    ) {
        drop(rows);
        account.release(footprint);
        return Err(refusal.into());
    }
    Ok(Census {
        rows: rows.into_vec(),
        footprint,
        dependency_edges: work.dependency_edges,
        group_edges: work.group_edges,
        source: source.anchor(),
    })
}

/// Maps every declared constant to its record and part, and lists declared positions in
/// declaration order.
fn index(
    source: &CheckedSource<'_>,
    account: &mut Account,
    work: &mut Workspace,
) -> Result<(), G3Error> {
    for record in 0..source.decls().len() {
        visit(account, layout::<DeclRec>())?;
        let decl = source.decls()[record];
        declared_by(source, account, &decl, |account, part, slot, name| {
            let at = position(source, account, name)?.ok_or(G3Error::EntranceInvariant)?;
            write(account, layout::<DeclRef>())?;
            work.decl_of.as_mut_slice()[at] = DeclRef {
                record: record as u32,
                part,
                slot,
            };
            push(account, &mut work.order, at as u32)
        })?;
    }
    Ok(())
}

fn count_roles(source: &CheckedSource<'_>, account: &mut Account) -> Result<u64, G3Error> {
    let mut roles = 0;
    for expression in 0..source.exprs().len() {
        visit(account, layout::<ExprRec>())?;
        if matches!(
            source.exprs()[expression],
            ExprRec::Lam { .. } | ExprRec::Pi { .. }
        ) {
            roles += 1;
        }
    }
    Ok(roles)
}

/// Writes one census row (`G3CensusRow`: W 1, O its layout) into an exact row region.
pub(super) fn write_row(
    account: &mut Account,
    rows: &mut Exact<Row>,
    row: Row,
) -> Result<(), G3Error> {
    if !rows.has_room(1) {
        return Err(G3Error::EntranceInvariant);
    }
    account.charge(
        Event::G3CensusRow,
        Debit {
            work: 1,
            output: layout::<Row>(),
            ..Debit::NONE
        },
    )?;
    rows.push(row)
}

fn row(
    account: &mut Account,
    rows: &mut Exact<Row>,
    key: RowKey,
    disposition: Disposition,
    observation: Observation,
) -> Result<(), G3Error> {
    write_row(
        account,
        rows,
        Row {
            key,
            disposition,
            observation,
        },
    )
}

fn fill(
    source: &CheckedSource<'_>,
    limits: &G3Limits,
    account: &mut Account,
    work: &mut Workspace,
    rows: &mut Exact<Row>,
) -> Result<(), G3Error> {
    select(source, account, work, rows)?;
    let mut plumbing = [0_u32; PLUMBING.len()];
    for (item, path) in PLUMBING.iter().enumerate() {
        plumbing[item] = source
            .find_path(account, path)?
            .ok_or(G3Error::ProfileNameMissing {
                item: (SELECTED_ROWS + item) as u32,
            })?;
    }
    close(source, limits, account, work)?;
    for wanted in [REACHED, UNREACHED] {
        for slot in 0..work.order.len() {
            visit(account, 4 + 1 + 4)?;
            let at = work.order.as_slice()[slot] as usize;
            if work.state.as_slice()[at] != wanted {
                continue;
            }
            let name = source.declared()[at];
            let (category, disposition) = if wanted == UNREACHED {
                (Category::ArchiveSurplus, Disposition::RetainedUnsupported)
            } else {
                account.charge(
                    Event::G3CensusProbe,
                    Debit {
                        work: plumbing.len() as u64,
                        read: 4 * plumbing.len() as u64,
                        compare: 8 * plumbing.len() as u64,
                        ..Debit::NONE
                    },
                )?;
                let representation = plumbing.contains(&name);
                (
                    Category::Dependency,
                    if representation {
                        Disposition::RepresentationOnlyForThisView
                    } else {
                        Disposition::RetainedUnsupported
                    },
                )
            };
            row(
                account,
                rows,
                RowKey::Declaration { category, name },
                disposition,
                Observation::Declared,
            )?;
        }
    }
    metadata(source, account, work, rows)?;
    roles(source, account, rows)
}

/// Resolves and selects every profile item, writing the 54 selected rows in profile order.
fn select(
    source: &CheckedSource<'_>,
    account: &mut Account,
    work: &mut Workspace,
    rows: &mut Exact<Row>,
) -> Result<(), G3Error> {
    let mut item = 0_u32;
    for class in &CLASSES {
        let name = source
            .find_path(account, class.name)?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let declared = choose(source, account, work, name, item)?;
        let schema = match declared.part {
            Part::Type => {
                visit(account, layout::<TypeRec>())?;
                let t = source.types()[declared.slot as usize];
                t.num_params == 1
                    && t.num_indices == 0
                    && t.ctors.len == 1
                    && t.num_nested == 0
                    && !t.is_rec
                    && !t.is_unsafe
            }
            _ => false,
        };
        if !schema {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        row(
            account,
            rows,
            RowKey::Declaration {
                category: Category::Class,
                name,
            },
            class.disposition,
            Observation::Declared,
        )?;
        item += 1;
        for (index, field) in class.fields.iter().enumerate() {
            row(
                account,
                rows,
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
            let declared = choose(source, account, work, projection, item)?;
            visit(account, layout::<DeclRec>())?;
            let record = source.decls()[declared.record as usize];
            let schema = declared.part == Part::Plain
                && match record {
                    DeclRec::Thm { .. } => field.proof,
                    DeclRec::Def { .. } => !field.proof,
                    _ => false,
                };
            if !schema {
                return Err(G3Error::ProfileSchemaMismatch { item });
            }
            let disposition = if field.disposition == Disposition::RetainedUnsupported {
                Disposition::RetainedUnsupported
            } else {
                Disposition::CheckedProjectionToSlot
            };
            row(
                account,
                rows,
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
            .find_str(account, name, b"mk")?
            .ok_or(G3Error::ProfileNameMissing { item })?;
        let declared = choose(source, account, work, constructor, item)?;
        let schema = declared.part == Part::Ctor && {
            visit(account, layout::<CtorRec>())?;
            let c = source.ctors()[declared.slot as usize];
            c.induct == name && c.num_fields == class.fields.len() as u64
        };
        if !schema {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        row(
            account,
            rows,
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
        if choose(source, account, work, recursor, item)?.part != Part::Rec {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        row(
            account,
            rows,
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
        let declared = choose(source, account, work, name, item)?;
        visit(account, layout::<DeclRec>())?;
        let record = source.decls()[declared.record as usize];
        if declared.part != Part::Plain || !matches!(record, DeclRec::Def { .. }) {
            return Err(G3Error::ProfileSchemaMismatch { item });
        }
        row(
            account,
            rows,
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

/// Marks a selected declaration and queues it; a name selected twice is a schema mismatch.
fn choose(
    source: &CheckedSource<'_>,
    account: &mut Account,
    work: &mut Workspace,
    name: u32,
    item: u32,
) -> Result<DeclRef, G3Error> {
    let at = position(source, account, name)?.ok_or(G3Error::ProfileDeclarationMissing { item })?;
    visit(account, 1 + layout::<DeclRef>())?;
    if work.state.as_slice()[at] == SELECTED {
        return Err(G3Error::ProfileSchemaMismatch { item });
    }
    let declared = work.decl_of.as_slice()[at];
    write(account, 1)?;
    work.state.as_mut_slice()[at] = SELECTED;
    push(account, &mut work.queue, at as u32)?;
    Ok(declared)
}

/// The block-complete closure from the queued selected declarations, to a fixed point.
fn close(
    source: &CheckedSource<'_>,
    limits: &G3Limits,
    account: &mut Account,
    work: &mut Workspace,
) -> Result<(), G3Error> {
    let mut head = 0;
    while head < work.queue.len() {
        visit(account, 4 + layout::<DeclRef>())?;
        let at = work.queue.as_slice()[head] as usize;
        head += 1;
        let declared = work.decl_of.as_slice()[at];
        visit(account, layout::<DeclRec>())?;
        let record = source.decls()[declared.record as usize];
        match declared.part {
            Part::Plain => match record {
                DeclRec::Axiom { ty, .. } | DeclRec::Quot { ty, .. } => {
                    walk(source, limits, account, work, ty)?;
                }
                DeclRec::Def { ty, value, all, .. }
                | DeclRec::Thm { ty, value, all, .. }
                | DeclRec::Opaque { ty, value, all, .. } => {
                    walk(source, limits, account, work, ty)?;
                    walk(source, limits, account, work, value)?;
                    group(source, limits, account, work, all)?;
                }
                DeclRec::Inductive { .. } => return Err(G3Error::EntranceInvariant),
            },
            Part::Type => {
                visit(account, layout::<TypeRec>())?;
                let t = source.types()[declared.slot as usize];
                walk(source, limits, account, work, t.ty)?;
                group(source, limits, account, work, t.all)?;
                group(source, limits, account, work, t.ctors)?;
                block(source, limits, account, work, record)?;
            }
            Part::Ctor => {
                visit(account, layout::<CtorRec>())?;
                let c = source.ctors()[declared.slot as usize];
                walk(source, limits, account, work, c.ty)?;
                reach(source, limits, account, work, c.induct, true)?;
                block(source, limits, account, work, record)?;
            }
            Part::Rec => {
                visit(account, layout::<RecRec>())?;
                let r = source.recs()[declared.slot as usize];
                walk(source, limits, account, work, r.ty)?;
                group(source, limits, account, work, r.all)?;
                for slot in span(r.rules) {
                    visit(account, layout::<RuleRec>())?;
                    let rule = source.rules()[slot];
                    reach(source, limits, account, work, rule.ctor, true)?;
                    walk(source, limits, account, work, rule.rhs)?;
                }
                block(source, limits, account, work, record)?;
            }
        }
    }
    Ok(())
}

/// Reaches one referenced constant: a dependency edge (`G3Limits::dependency_edges`) or a
/// declared-group edge (`G3Limits::group_edges`). The candidate count is checked by
/// `G3CensusResolve` and committed only after that event is granted.
fn reach(
    source: &CheckedSource<'_>,
    limits: &G3Limits,
    account: &mut Account,
    work: &mut Workspace,
    name: u32,
    in_group: bool,
) -> Result<(), G3Error> {
    let (bound, candidate, ceiling) = if in_group {
        (
            ExternalBound::GroupEdges,
            work.group_edges + 1,
            limits.group_edges,
        )
    } else {
        (
            ExternalBound::DependencyEdges,
            work.dependency_edges + 1,
            limits.dependency_edges,
        )
    };
    account.charge_external(
        Event::G3CensusResolve,
        Debit::work(1),
        &[(bound, candidate, ceiling)],
    )?;
    if in_group {
        work.group_edges = candidate;
    } else {
        work.dependency_edges = candidate;
    }
    let at =
        position(source, account, name)?.ok_or(G3Error::MissingDeclarationDependency { name })?;
    visit(account, 1)?;
    if work.state.as_slice()[at] == UNREACHED {
        write(account, 1)?;
        work.state.as_mut_slice()[at] = REACHED;
        push(account, &mut work.queue, at as u32)?;
    }
    Ok(())
}

/// Every name of a declared group, each child entry read with its own charge first.
fn group(
    source: &CheckedSource<'_>,
    limits: &G3Limits,
    account: &mut Account,
    work: &mut Workspace,
    names: Span,
) -> Result<(), G3Error> {
    for offset in 0..names.len as usize {
        visit(account, 4)?;
        let name = source.children(names)[offset];
        reach(source, limits, account, work, name, true)?;
    }
    Ok(())
}

/// Every constant of a reached inductive block.
fn block(
    source: &CheckedSource<'_>,
    limits: &G3Limits,
    account: &mut Account,
    work: &mut Workspace,
    record: DeclRec,
) -> Result<(), G3Error> {
    declared_by(source, account, &record, |account, _, _, name| {
        reach(source, limits, account, work, name, true)
    })
}

/// Visits every expression reachable from `root` not visited before, reaching each constant and
/// projection type name. Each test of a seen flag is one `G3CensusEdgeVisit` (W 1, R 1), and each
/// expression visited is one more (W 1, R its layout), both before the read.
fn walk(
    source: &CheckedSource<'_>,
    limits: &G3Limits,
    account: &mut Account,
    work: &mut Workspace,
    root: u32,
) -> Result<(), G3Error> {
    enter(account, work, root)?;
    loop {
        account.charge(
            Event::G3CensusEdgeVisit,
            Debit {
                work: 1,
                read: 4,
                ..Debit::NONE
            },
        )?;
        let Some(at) = work.stack.pop() else {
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
            ExprRec::BVar(_) | ExprRec::Sort(_) | ExprRec::NatVal(_) | ExprRec::StrVal(_) => {}
            ExprRec::Const { name, .. } => reach(source, limits, account, work, name, false)?,
            ExprRec::App { function, argument } => {
                enter(account, work, function)?;
                enter(account, work, argument)?;
            }
            ExprRec::Lam {
                binder_type, body, ..
            }
            | ExprRec::Pi {
                binder_type, body, ..
            } => {
                enter(account, work, binder_type)?;
                enter(account, work, body)?;
            }
            ExprRec::Let {
                binder_type,
                value,
                body,
                ..
            } => {
                enter(account, work, binder_type)?;
                enter(account, work, value)?;
                enter(account, work, body)?;
            }
            ExprRec::Proj {
                type_name,
                structure,
                ..
            } => {
                reach(source, limits, account, work, type_name, false)?;
                enter(account, work, structure)?;
            }
        }
    }
}

fn enter(account: &mut Account, work: &mut Workspace, expr: u32) -> Result<(), G3Error> {
    account.charge(
        Event::G3CensusEdgeVisit,
        Debit {
            work: 1,
            read: 1,
            ..Debit::NONE
        },
    )?;
    if work.seen.as_slice()[expr as usize] {
        return Ok(());
    }
    write(account, 1)?;
    work.seen.as_mut_slice()[expr as usize] = true;
    push(account, &mut work.stack, expr)
}

/// The artifact rows, six rows per declaration in declaration order, and the export header row,
/// by G2 normalized.rs's rules.
fn metadata(
    source: &CheckedSource<'_>,
    account: &mut Account,
    work: &Workspace,
    rows: &mut Exact<Row>,
) -> Result<(), G3Error> {
    for field in ArtifactField::ALL {
        let gap = match field {
            ArtifactField::PackageName | ArtifactField::PackageVersion => Gap::PackageNotExported,
            ArtifactField::ModuleName => Gap::ModuleNotExported,
            ArtifactField::SourceContentHash => Gap::SourceContentNotExported,
            ArtifactField::EnvironmentFingerprint => Gap::EnvironmentFingerprintUndecided,
        };
        row(
            account,
            rows,
            RowKey::Artifact(field),
            Disposition::RetainedUnsupported,
            Observation::Absent(gap),
        )?;
    }
    for slot in 0..work.order.len() {
        visit(account, 4 + layout::<DeclRef>() + 4 + layout::<DeclRec>())?;
        let at = work.order.as_slice()[slot] as usize;
        let declared = work.decl_of.as_slice()[at];
        let name = source.declared()[at];
        let record = source.decls()[declared.record as usize];
        let unsafe_status = |is_unsafe: bool| {
            if is_unsafe {
                Observation::Present(Fact::Unsafe)
            } else {
                Observation::Absent(Gap::ExecutionQualifiersNotExported)
            }
        };
        let (transparency, execution) = match declared.part {
            Part::Type => {
                visit(account, layout::<TypeRec>())?;
                (
                    None,
                    unsafe_status(source.types()[declared.slot as usize].is_unsafe),
                )
            }
            Part::Ctor => {
                visit(account, layout::<CtorRec>())?;
                (
                    None,
                    unsafe_status(source.ctors()[declared.slot as usize].is_unsafe),
                )
            }
            Part::Rec => {
                visit(account, layout::<RecRec>())?;
                (
                    None,
                    unsafe_status(source.recs()[declared.slot as usize].is_unsafe),
                )
            }
            Part::Plain => match record {
                DeclRec::Axiom { is_unsafe, .. } => (None, unsafe_status(is_unsafe)),
                // Kernel hints are not a reducibility-status attribute.
                DeclRec::Def { safety, .. } => (
                    None,
                    match safety {
                        Safety::Unsafe => Observation::Present(Fact::Unsafe),
                        Safety::Partial => Observation::Present(Fact::Partial),
                        Safety::Safe => Observation::Absent(Gap::ExecutionQualifiersNotExported),
                    },
                ),
                DeclRec::Opaque { is_unsafe, .. } => (
                    Some(Observation::Present(Fact::Opaque)),
                    unsafe_status(is_unsafe),
                ),
                DeclRec::Thm { .. } | DeclRec::Quot { .. } => (
                    None,
                    Observation::Absent(Gap::ExecutionQualifiersNotExported),
                ),
                DeclRec::Inductive { .. } => return Err(G3Error::EntranceInvariant),
            },
        };
        for field in DeclarationField::ALL {
            let observation = match field {
                DeclarationField::Binders => Observation::Absent(Gap::TelescopePolicyUndecided),
                DeclarationField::Attributes => Observation::Absent(Gap::AttributesNotExported),
                DeclarationField::InstanceMetadata => {
                    Observation::Absent(Gap::InstanceMetadataNotExported)
                }
                DeclarationField::NormalizedFingerprint => {
                    Observation::Absent(Gap::FingerprintContractUndecided)
                }
                DeclarationField::Transparency => {
                    transparency.unwrap_or(Observation::Absent(Gap::ReducibilityStatusNotExported))
                }
                DeclarationField::ExecutionStatus => execution,
            };
            row(
                account,
                rows,
                RowKey::DeclarationMetadata { name, field },
                Disposition::RetainedUnsupported,
                observation,
            )?;
        }
    }
    row(
        account,
        rows,
        RowKey::ExportHeader,
        Disposition::RepresentationOnlyForThisView,
        Observation::ExportHeader,
    )
}

/// The structured names whose immediate application marks a role, if the export has them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Markers {
    pub(super) out_param: Option<u32>,
    pub(super) semi_out_param: Option<u32>,
}

/// Resolves the two single-segment marker names.
pub(super) fn markers(
    source: &CheckedSource<'_>,
    account: &mut Account,
) -> Result<Markers, G3Error> {
    Ok(Markers {
        out_param: source.find_path(account, &[OUT_PARAM])?,
        semi_out_param: source.find_path(account, &[SEMI_OUT_PARAM])?,
    })
}

/// The role row of expression `expression`, by G2's rule, or `None` when it is not a Lambda or
/// Pi. Each record read is one `G3CensusRecordVisit` (W 1, R one expression layout) before it: the
/// expression itself, its binder type, and the binder type's immediate function when the binder
/// type is an application. When that function is a constant, comparing its name with both marker
/// names is one more visit (W 1, C 16). The spine is not walked and nothing is reduced.
pub(super) fn role(
    source: &CheckedSource<'_>,
    account: &mut Account,
    expression: u32,
    markers: Markers,
) -> Result<Option<Row>, G3Error> {
    let exprs = source.exprs();
    visit(account, layout::<ExprRec>())?;
    let (ExprRec::Lam { binder_type, .. } | ExprRec::Pi { binder_type, .. }) =
        exprs[expression as usize]
    else {
        return Ok(None);
    };
    visit(account, layout::<ExprRec>())?;
    let mut marker = None;
    if let ExprRec::App { function, .. } = exprs[binder_type as usize] {
        visit(account, layout::<ExprRec>())?;
        if let ExprRec::Const { name, .. } = exprs[function as usize] {
            marker = Some((function, name));
        }
    }
    let name = marker.map(|(_, name)| name);
    let (disposition, observation) = if name.is_some() {
        account.charge(
            Event::G3CensusRecordVisit,
            Debit {
                work: 1,
                compare: 16,
                ..Debit::NONE
            },
        )?;
        if name == markers.out_param {
            (
                Disposition::RepresentationOnlyForThisView,
                Observation::Present(Fact::OutParam),
            )
        } else if name == markers.semi_out_param {
            (
                Disposition::RepresentationOnlyForThisView,
                Observation::Present(Fact::SemiOutParam),
            )
        } else {
            (
                Disposition::RetainedUnsupported,
                Observation::Absent(Gap::StructureAndClassInfoNotExported),
            )
        }
    } else {
        (
            Disposition::RetainedUnsupported,
            Observation::Absent(Gap::StructureAndClassInfoNotExported),
        )
    };
    Ok(Some(Row {
        key: RowKey::Role {
            expression,
            binder_type,
            marker,
        },
        disposition,
        observation,
    }))
}

/// One role row for every Lambda and Pi binder, in expression order; every expression is visited.
fn roles(
    source: &CheckedSource<'_>,
    account: &mut Account,
    rows: &mut Exact<Row>,
) -> Result<(), G3Error> {
    let markers = markers(source, account)?;
    for expression in 0..source.exprs().len() as u32 {
        if let Some(found) = role(source, account, expression, markers)? {
            write_row(account, rows, found)?;
        }
    }
    Ok(())
}

/// The populations of one row: its category and, for a role row, its outcome.
fn populations(row: &Row) -> [Option<Population>; 3] {
    let category = match row.key {
        RowKey::Declaration { category, .. } => match category {
            Category::Class => Population::Class,
            Category::Projection => Population::Projection,
            Category::Helper => Population::Helper,
            Category::Constructor => Population::Constructor,
            Category::Recursor => Population::Recursor,
            Category::Dependency => Population::Dependency,
            Category::ArchiveSurplus => Population::ArchiveSurplus,
        },
        RowKey::Field { .. } => Population::Field,
        _ => Population::Metadata,
    };
    let reached = match row.key {
        RowKey::Declaration { category, .. } if category != Category::ArchiveSurplus => {
            Some(Population::Reached)
        }
        _ => None,
    };
    let outcome = match (row.key, row.observation) {
        (RowKey::Role { .. }, Observation::Present(Fact::OutParam)) => {
            Some(Population::RoleOutParam)
        }
        (RowKey::Role { .. }, Observation::Present(Fact::SemiOutParam)) => {
            Some(Population::RoleSemiOutParam)
        }
        (RowKey::Role { .. }, _) => Some(Population::RoleAbsent),
        _ => None,
    };
    [Some(category), reached, outcome]
}

/// Recounts every population of `census` and compares it with the profile (one
/// `G3CensusRecordVisit` per row before its read, then one complete `G3CensusCompare`). A census
/// missing any row is not a smaller successful census.
pub fn check(census: &Census, account: &mut Account) -> Result<(), G3Error> {
    let mut found = [0_u64; POPULATIONS];
    for at in 0..census.rows.len() {
        visit(account, layout::<Row>())?;
        for population in populations(&census.rows[at]).into_iter().flatten() {
            found[population.index()] += 1;
        }
    }
    found[Population::Total.index()] = census.rows.len() as u64;
    account.charge(
        Event::G3CensusCompare,
        Debit {
            work: POPULATIONS as u64,
            compare: 16 * POPULATIONS as u64,
            ..Debit::NONE
        },
    )?;
    for (category, (&expected, &found)) in EXPECTED.iter().zip(found.iter()).enumerate() {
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

/// Compares two row sequences row by row (`G3CensusCompare`: W 1, C both row layouts per row,
/// before each comparison). The first differing row, or the shorter length, is the mismatch.
pub(super) fn compare_rows(
    expected: &[Row],
    found: &[Row],
    account: &mut Account,
) -> Result<(), G3Error> {
    let common = expected.len().min(found.len());
    for at in 0..common {
        account.charge(
            Event::G3CensusCompare,
            Debit {
                work: 1,
                compare: 2 * layout::<Row>(),
                ..Debit::NONE
            },
        )?;
        if expected[at] != found[at] {
            return Err(G3Error::CensusMismatch { row: at as u64 });
        }
    }
    if expected.len() != found.len() {
        return Err(G3Error::CensusMismatch { row: common as u64 });
    }
    Ok(())
}

/// Compares two complete censuses row by row.
pub fn compare(expected: &Census, found: &Census, account: &mut Account) -> Result<(), G3Error> {
    compare_rows(&expected.rows, &found.rows, account)
}
