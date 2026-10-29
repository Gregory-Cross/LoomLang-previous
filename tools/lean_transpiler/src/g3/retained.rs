//! Source-only retention. No conversion to CheckedSource or extraction result
//! is provided. Missing names describe this capture, never the environment.

use super::source::{CheckedSource, DeclRec, ExprRec, LevelRec, NameRec, RawJsonSpan, Span};
use super::{Exact, G3Error, G3Limits};
use master_graph_types::composition::{Account, Debit, Event, ExternalBound, SourceAnchor};
use std::marker::PhantomData;
use std::mem::size_of;

pub const RETENTION_MODE: &str = "LOOM-G3-SOURCE-RETENTION-1";
const MAGIC: &[u8] = b"LOOM-G3-SOURCE-RETENTION-1\0";

#[derive(Debug)]
pub struct RetainedSource<'a> {
    source: CheckedSource<'a>,
    limits: G3Limits,
}

pub struct MetadataView<'s> {
    pub source: SourceAnchor,
    pub expression: u32,
    pub child: u32,
    pub range: RawJsonSpan,
    pub raw_object: &'s [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceRole {
    ExpressionConstant,
    ProjectionOwner,
    AllGroup,
    ConstructorOwner,
    ConstructorList,
    RecursorRule,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceOwner {
    Expression(u32),
    Declaration { record: u32, name: u32 },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeclarationReference {
    pub owner: ReferenceOwner,
    pub role: ReferenceRole,
    pub target: u32,
    /// List position is retained, so repeated entries are distinct occurrences.
    pub position: u32,
    pub declared_in_capture: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MetadataRow {
    pub expression: u32,
    pub child: u32,
    pub range: RawJsonSpan,
}
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclarationKind {
    Axiom,
    Definition,
    Theorem,
    Opaque,
    Quotient,
    Inductive,
    Constructor,
    Recursor,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeclarationRow {
    pub record: u32,
    pub name: u32,
    pub kind: DeclarationKind,
    pub part: u32,
    pub line: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WireCounts {
    pub names: u64,
    pub levels: u64,
    pub expressions: u64,
    pub declaration_records: u64,
    pub declared_constants: u64,
    pub metadata_expressions: u64,
    pub named_reference_occurrences: u64,
    pub declaration_kinds: [u64; 8],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvironmentCompleteness {
    Unassessed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapturedReferenceDisposition {
    NoMissingReferences,
    MissingReferences { occurrences: u64 },
}

#[derive(Debug)]
pub struct RetentionCensus<'s> {
    source: SourceAnchor,
    counts: WireCounts,
    references: Vec<DeclarationReference>,
    metadata: Vec<MetadataRow>,
    declarations: Vec<DeclarationRow>,
    footprint: u64,
    owner: PhantomData<&'s ()>,
}
impl RetentionCensus<'_> {
    pub fn source(&self) -> SourceAnchor {
        self.source
    }
    pub fn counts(&self) -> WireCounts {
        self.counts
    }
    pub fn references(&self) -> &[DeclarationReference] {
        &self.references
    }
    pub fn metadata(&self) -> &[MetadataRow] {
        &self.metadata
    }
    pub fn declarations(&self) -> &[DeclarationRow] {
        &self.declarations
    }
    /// Capture closure only; original-environment completeness stays unassessed.
    pub fn reference_disposition(
        &self,
        account: &mut Account,
    ) -> Result<CapturedReferenceDisposition, G3Error> {
        let mut missing = 0u64;
        for i in 0..self.references.len() {
            read::<DeclarationReference>(account)?;
            if !self.references[i].declared_in_capture {
                missing += 1;
            }
        }
        Ok(if missing == 0 {
            CapturedReferenceDisposition::NoMissingReferences
        } else {
            CapturedReferenceDisposition::MissingReferences {
                occurrences: missing,
            }
        })
    }
    pub fn environment_completeness(&self) -> EnvironmentCompleteness {
        EnvironmentCompleteness::Unassessed
    }
    pub fn release(self, account: &mut Account) {
        let n = self.footprint;
        drop(self);
        account.release(n);
    }
}

fn read<T>(account: &mut Account) -> Result<(), G3Error> {
    account.charge(
        Event::G3CensusRecordVisit,
        Debit {
            work: 1,
            read: size_of::<T>() as u64,
            ..Debit::NONE
        },
    )?;
    Ok(())
}
fn write<T>(account: &mut Account) -> Result<(), G3Error> {
    account.charge(
        Event::G3CensusWrite,
        Debit {
            work: 1,
            output: size_of::<T>() as u64,
            ..Debit::NONE
        },
    )?;
    Ok(())
}
impl<'a> RetainedSource<'a> {
    pub(super) fn new(source: CheckedSource<'a>, limits: G3Limits) -> Self {
        Self { source, limits }
    }
    pub fn source_anchor(&self) -> SourceAnchor {
        self.source.anchor()
    }
    pub fn limits(&self) -> G3Limits {
        self.limits
    }
    pub fn names(&self) -> &[NameRec] {
        self.source.names()
    }
    pub fn levels(&self) -> &[LevelRec] {
        self.source.levels()
    }
    pub fn expressions(&self) -> &[ExprRec] {
        self.source.exprs()
    }
    pub fn declarations(&self) -> &[DeclRec] {
        self.source.decls()
    }
    pub fn types(&self) -> &[super::source::TypeRec] {
        self.source.types()
    }
    pub fn constructors(&self) -> &[super::source::CtorRec] {
        self.source.ctors()
    }
    pub fn recursors(&self) -> &[super::source::RecRec] {
        self.source.recs()
    }
    pub fn rules(&self) -> &[super::source::RuleRec] {
        self.source.rules()
    }
    pub fn children(&self, span: Span) -> &[u32] {
        self.source.children(span)
    }
    pub fn original_bytes(&self) -> &[u8] {
        self.source.bytes()
    }
    pub fn header(&self) -> &super::source::Meta {
        self.source.meta()
    }
    pub fn declaration_lines(&self) -> &[u32] {
        self.source.decl_lines()
    }
    pub fn declared_names(&self) -> &[u32] {
        self.source.declared()
    }
    pub fn text(&self, span: Span) -> &[u8] {
        self.source.text(span)
    }
    pub fn footprint(&self) -> u64 {
        self.source.footprint()
    }
    pub fn release(self, account: &mut Account) {
        self.source.release(account);
    }
    /// The returned view borrows this owner, not merely the external input.
    pub fn metadata(
        &self,
        index: u32,
        account: &mut Account,
    ) -> Result<Option<MetadataView<'_>>, G3Error> {
        read::<ExprRec>(account)?;
        let node = self
            .source
            .exprs()
            .get(index as usize)
            .ok_or(G3Error::EntranceInvariant)?;
        if let ExprRec::MData { expr, data } = *node {
            account.charge(
                Event::G3InputToken,
                Debit {
                    work: 1,
                    read: u64::from(data.len()),
                    ..Debit::NONE
                },
            )?;
            let raw = self
                .source
                .bytes()
                .get(data.start() as usize..data.start() as usize + data.len() as usize)
                .ok_or(G3Error::EntranceInvariant)?;
            Ok(Some(MetadataView {
                source: self.source.anchor(),
                expression: index,
                child: expr,
                range: data,
                raw_object: raw,
            }))
        } else {
            Ok(None)
        }
    }
    fn declared(&self, name: u32, account: &mut Account) -> Result<bool, G3Error> {
        let (mut lo, mut hi) = (0, self.source.declared().len());
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            account.charge(
                Event::G3CensusProbe,
                Debit {
                    work: 1,
                    read: 4,
                    compare: 8,
                    ..Debit::NONE
                },
            )?;
            match self.source.declared()[mid].cmp(&name) {
                std::cmp::Ordering::Equal => return Ok(true),
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
            }
        }
        Ok(false)
    }
    fn span(
        &self,
        owner: ReferenceOwner,
        role: ReferenceRole,
        span: Span,
        account: &mut Account,
        emit: &mut impl FnMut(DeclarationReference, &mut Account) -> Result<(), G3Error>,
    ) -> Result<(), G3Error> {
        for i in 0..span.len {
            read::<u32>(account)?;
            let target = self.source.children(span)[i as usize];
            let declared_in_capture = self.declared(target, account)?;
            emit(
                DeclarationReference {
                    owner,
                    role,
                    target,
                    position: i,
                    declared_in_capture,
                },
                account,
            )?;
        }
        Ok(())
    }
    /// One linear visit, never an all-declarations vector allocation per node.
    fn visit(
        &self,
        account: &mut Account,
        emit: &mut impl FnMut(DeclarationReference, &mut Account) -> Result<(), G3Error>,
        metadata: &mut impl FnMut(MetadataRow, &mut Account) -> Result<(), G3Error>,
        declaration: &mut impl FnMut(DeclarationRow, &mut Account) -> Result<(), G3Error>,
    ) -> Result<(), G3Error> {
        for i in 0..self.source.exprs().len() {
            read::<ExprRec>(account)?;
            let node = self.source.exprs()[i];
            let pair = match node {
                ExprRec::Const { name, .. } => Some((ReferenceRole::ExpressionConstant, name)),
                ExprRec::Proj { type_name, .. } => {
                    Some((ReferenceRole::ProjectionOwner, type_name))
                }
                ExprRec::MData { expr, data } => {
                    metadata(
                        MetadataRow {
                            expression: i as u32,
                            child: expr,
                            range: data,
                        },
                        account,
                    )?;
                    None
                }
                _ => None,
            };
            if let Some((role, target)) = pair {
                let declared_in_capture = self.declared(target, account)?;
                emit(
                    DeclarationReference {
                        owner: ReferenceOwner::Expression(i as u32),
                        role,
                        target,
                        position: 0,
                        declared_in_capture,
                    },
                    account,
                )?;
            }
        }
        for record in 0..self.source.decls().len() {
            read::<DeclRec>(account)?;
            let decl = self.source.decls()[record];
            read::<u32>(account)?;
            let line = self.source.decl_lines()[record];
            let plain = match decl {
                DeclRec::Axiom { name, .. } => Some((name, DeclarationKind::Axiom)),
                DeclRec::Def { name, .. } => Some((name, DeclarationKind::Definition)),
                DeclRec::Thm { name, .. } => Some((name, DeclarationKind::Theorem)),
                DeclRec::Opaque { name, .. } => Some((name, DeclarationKind::Opaque)),
                DeclRec::Quot { name, .. } => Some((name, DeclarationKind::Quotient)),
                _ => None,
            };
            if let Some((name, kind)) = plain {
                declaration(
                    DeclarationRow {
                        record: record as u32,
                        name,
                        kind,
                        part: 0,
                        line,
                    },
                    account,
                )?;
            }
            match decl {
                DeclRec::Def { name, all, .. }
                | DeclRec::Thm { name, all, .. }
                | DeclRec::Opaque { name, all, .. } => self.span(
                    ReferenceOwner::Declaration {
                        record: record as u32,
                        name,
                    },
                    ReferenceRole::AllGroup,
                    all,
                    account,
                    emit,
                )?,
                DeclRec::Inductive { types, ctors, recs } => {
                    for i in 0..types.len {
                        read::<super::source::TypeRec>(account)?;
                        let t = self.source.types()[(types.start + i) as usize];
                        declaration(
                            DeclarationRow {
                                record: record as u32,
                                name: t.name,
                                kind: DeclarationKind::Inductive,
                                part: i,
                                line,
                            },
                            account,
                        )?;
                        let owner = ReferenceOwner::Declaration {
                            record: record as u32,
                            name: t.name,
                        };
                        self.span(owner, ReferenceRole::AllGroup, t.all, account, emit)?;
                        self.span(
                            owner,
                            ReferenceRole::ConstructorList,
                            t.ctors,
                            account,
                            emit,
                        )?;
                    }
                    for i in 0..ctors.len {
                        read::<super::source::CtorRec>(account)?;
                        let c = self.source.ctors()[(ctors.start + i) as usize];
                        declaration(
                            DeclarationRow {
                                record: record as u32,
                                name: c.name,
                                kind: DeclarationKind::Constructor,
                                part: i,
                                line,
                            },
                            account,
                        )?;
                        let declared_in_capture = self.declared(c.induct, account)?;
                        emit(
                            DeclarationReference {
                                owner: ReferenceOwner::Declaration {
                                    record: record as u32,
                                    name: c.name,
                                },
                                role: ReferenceRole::ConstructorOwner,
                                target: c.induct,
                                position: 0,
                                declared_in_capture,
                            },
                            account,
                        )?;
                    }
                    for i in 0..recs.len {
                        read::<super::source::RecRec>(account)?;
                        let r = self.source.recs()[(recs.start + i) as usize];
                        declaration(
                            DeclarationRow {
                                record: record as u32,
                                name: r.name,
                                kind: DeclarationKind::Recursor,
                                part: i,
                                line,
                            },
                            account,
                        )?;
                        let owner = ReferenceOwner::Declaration {
                            record: record as u32,
                            name: r.name,
                        };
                        self.span(owner, ReferenceRole::AllGroup, r.all, account, emit)?;
                        for j in 0..r.rules.len {
                            read::<super::source::RuleRec>(account)?;
                            let rule = self.source.rules()[(r.rules.start + j) as usize];
                            let declared_in_capture = self.declared(rule.ctor, account)?;
                            emit(
                                DeclarationReference {
                                    owner,
                                    role: ReferenceRole::RecursorRule,
                                    target: rule.ctor,
                                    position: j,
                                    declared_in_capture,
                                },
                                account,
                            )?;
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
    pub fn census(&self, account: &mut Account) -> Result<RetentionCensus<'_>, G3Error> {
        let (mut refs, mut metas, mut declarations) = (0u64, 0u64, 0u64);
        let mut kinds = [0u64; 8];
        self.visit(
            account,
            &mut |_, account| {
                refs += 1;
                account.charge_external(
                    Event::G3CensusRow,
                    Debit::work(1),
                    &[(ExternalBound::ReceiptRows, refs, self.limits.receipt_rows)],
                )?;
                Ok(())
            },
            &mut |_, account| {
                metas += 1;
                account.charge_external(
                    Event::G3CensusRow,
                    Debit::work(1),
                    &[(
                        ExternalBound::TableEntries,
                        metas,
                        self.limits.table_entries,
                    )],
                )?;
                Ok(())
            },
            &mut |d, account| {
                declarations += 1;
                kinds[d.kind as usize] += 1;
                account.charge_external(
                    Event::G3CensusRow,
                    Debit::work(1),
                    &[(
                        ExternalBound::TableEntries,
                        declarations,
                        self.limits.table_entries,
                    )],
                )?;
                Ok(())
            },
        )?;
        if declarations != self.source.declared().len() as u64 {
            return Err(G3Error::EntranceInvariant);
        }
        account.charge_external(
            Event::G3CensusRow,
            Debit::work(1),
            &[(
                ExternalBound::ReceiptRows,
                refs + metas + declarations,
                self.limits.receipt_rows,
            )],
        )?;
        let (mut rr, rb) = Exact::reserve(account, Event::G3CensusReserve, refs as usize)?;
        let (mm, mb) = match Exact::reserve(account, Event::G3CensusReserve, metas as usize) {
            Ok(v) => v,
            Err(e) => {
                drop(rr);
                account.release(rb);
                return Err(e);
            }
        };
        let mut mm: Exact<MetadataRow> = mm;
        let (mut dd, db) =
            match Exact::reserve(account, Event::G3CensusReserve, declarations as usize) {
                Ok(v) => v,
                Err(e) => {
                    drop(rr);
                    drop(mm);
                    account.release(rb + mb);
                    return Err(e);
                }
            };
        let filled = self.visit(
            account,
            &mut |r, account| {
                write::<DeclarationReference>(account)?;
                rr.push(r)
            },
            &mut |m, account| {
                write::<MetadataRow>(account)?;
                mm.push(m)
            },
            &mut |d, account| {
                write::<DeclarationRow>(account)?;
                dd.push(d)
            },
        );
        if let Err(e) = filled {
            drop(rr);
            drop(mm);
            drop(dd);
            account.release(rb + mb + db);
            return Err(e);
        }
        if rr.len() as u64 != refs || mm.len() as u64 != metas || dd.len() as u64 != declarations {
            drop(rr);
            drop(mm);
            drop(dd);
            account.release(rb + mb + db);
            return Err(G3Error::EntranceInvariant);
        }
        let counts = WireCounts {
            names: self.source.names().len() as u64,
            levels: self.source.levels().len() as u64,
            expressions: self.source.exprs().len() as u64,
            declaration_records: self.source.decls().len() as u64,
            declared_constants: declarations,
            metadata_expressions: metas,
            named_reference_occurrences: refs,
            declaration_kinds: kinds,
        };
        Ok(RetentionCensus {
            source: self.source.anchor(),
            counts,
            references: rr.into_vec(),
            metadata: mm.into_vec(),
            declarations: dd.into_vec(),
            footprint: rb + mb + db,
            owner: PhantomData,
        })
    }
    /// Traverse a selected expression's backward DAG once. Metadata is retained
    /// but its child is a dependency; no metadata-erasing semantic evaluation.
    pub fn named_dependencies(
        &self,
        root: u32,
        account: &mut Account,
    ) -> Result<RetainedDependencies, G3Error> {
        let n = self.source.exprs().len();
        if root as usize >= n {
            return Err(G3Error::EntranceInvariant);
        }
        let (mut marks, b) = Exact::reserve(account, Event::G3CensusReserve, n)?;
        let (mut names, nb) = match Exact::reserve(account, Event::G3CensusReserve, n) {
            Ok(x) => x,
            Err(e) => {
                drop(marks);
                account.release(b);
                return Err(e);
            }
        };
        let result = (|| {
            account.charge(
                Event::G3CensusWrite,
                Debit {
                    work: 1,
                    output: n as u64,
                    ..Debit::NONE
                },
            )?;
            marks.fill(0u8);
            write::<u8>(account)?;
            marks.as_mut_slice()[root as usize] = 1;
            let mut edges = 0u64;
            for i in (0..=root as usize).rev() {
                read::<u8>(account)?;
                if marks.as_slice()[i] == 0 {
                    continue;
                }
                read::<ExprRec>(account)?;
                let node = self.source.exprs()[i];
                let (mut children, mut count) = ([0u32; 3], 0usize);
                match node {
                    ExprRec::Const { name, .. } => {
                        edges += 1;
                        account.charge_external(
                            Event::G3CensusEdgeVisit,
                            Debit {
                                work: 1,
                                output: 4,
                                ..Debit::NONE
                            },
                            &[(
                                ExternalBound::DependencyEdges,
                                edges,
                                self.limits.dependency_edges,
                            )],
                        )?;
                        names.push(name)?;
                    }
                    ExprRec::MData { expr, .. } => {
                        children[0] = expr;
                        count = 1;
                    }
                    ExprRec::App { function, argument } => {
                        children[..2].copy_from_slice(&[function, argument]);
                        count = 2;
                    }
                    ExprRec::Lam {
                        binder_type, body, ..
                    }
                    | ExprRec::Pi {
                        binder_type, body, ..
                    } => {
                        children[..2].copy_from_slice(&[binder_type, body]);
                        count = 2;
                    }
                    ExprRec::Let {
                        binder_type,
                        value,
                        body,
                        ..
                    } => {
                        children = [binder_type, value, body];
                        count = 3;
                    }
                    ExprRec::Proj {
                        type_name,
                        structure,
                        ..
                    } => {
                        edges += 1;
                        account.charge_external(
                            Event::G3CensusEdgeVisit,
                            Debit {
                                work: 1,
                                output: 4,
                                ..Debit::NONE
                            },
                            &[(
                                ExternalBound::DependencyEdges,
                                edges,
                                self.limits.dependency_edges,
                            )],
                        )?;
                        names.push(type_name)?;
                        children[0] = structure;
                        count = 1;
                    }
                    _ => {}
                }
                for &child in &children[..count] {
                    edges += 1;
                    account.charge_external(
                        Event::G3CensusEdgeVisit,
                        Debit {
                            work: 1,
                            output: 1,
                            ..Debit::NONE
                        },
                        &[(
                            ExternalBound::DependencyEdges,
                            edges,
                            self.limits.dependency_edges,
                        )],
                    )?;
                    if child as usize >= i {
                        return Err(G3Error::EntranceInvariant);
                    }
                    marks.as_mut_slice()[child as usize] = 1;
                }
            }
            Ok(())
        })();
        drop(marks);
        account.release(b);
        if let Err(e) = result {
            drop(names);
            account.release(nb);
            return Err(e);
        }
        Ok(RetainedDependencies {
            source: self.source.anchor(),
            names: names.into_vec(),
            footprint: nb,
        })
    }
}

pub struct RetainedDependencies {
    source: SourceAnchor,
    names: Vec<u32>,
    footprint: u64,
}
impl RetainedDependencies {
    pub fn source(&self) -> SourceAnchor {
        self.source
    }
    pub fn names(&self) -> &[u32] {
        &self.names
    }
    pub fn release(self, account: &mut Account) {
        let n = self.footprint;
        drop(self);
        account.release(n);
    }
}

/// These are the existing eleven policy gaps. A retention receipt records the
/// vocabulary and UNASSESSED populations; it does not manufacture normalized
/// fingerprints, telescope policy, package facts or environment completeness.
pub const POLICY_GAPS: [&str; 11] = [
    "PackageNotExported",
    "ModuleNotExported",
    "SourceContentNotExported",
    "EnvironmentFingerprintUndecided",
    "AttributesNotExported",
    "InstanceMetadataNotExported",
    "ReducibilityStatusNotExported",
    "ExecutionQualifiersNotExported",
    "StructureAndClassInfoNotExported",
    "FingerprintContractUndecided",
    "TelescopePolicyUndecided",
];

fn limit_words(l: G3Limits) -> [u64; 20] {
    [
        l.input_bytes,
        l.line_bytes,
        l.json_nesting,
        l.table_entries,
        l.declarations,
        l.group_edges,
        l.expression_depth,
        l.delta_depth,
        l.telescope_fields,
        l.substitution_entries,
        l.receiver_path,
        l.generated_nodes,
        l.generated_depth,
        l.reduction_steps,
        l.memo_entries,
        l.memo_key_bytes,
        l.memo_result_bytes,
        l.dependency_edges,
        l.receipt_rows,
        l.receipt_bytes,
    ]
}
pub struct RetentionReceipt {
    bytes: Vec<u8>,
    footprint: u64,
}
impl RetentionReceipt {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn release(self, account: &mut Account) {
        let n = self.footprint;
        drop(self);
        account.release(n);
    }
}
impl RetainedSource<'_> {
    /// Separately versioned archival binding, never LOOM-G3-RECEIPT-1.
    pub fn receipt(
        &self,
        census: &RetentionCensus<'_>,
        account: &mut Account,
    ) -> Result<RetentionReceipt, G3Error> {
        account.charge(
            Event::G3ReceiptBinding,
            Debit {
                work: 1,
                read: 2 * size_of::<SourceAnchor>() as u64,
                compare: 82,
                ..Debit::NONE
            },
        )?;
        let anchor = self.source.anchor();
        if census.source != anchor {
            return Err(G3Error::SourceAnchorMismatch);
        }
        // A same-source census may come from a wider request. Recheck every
        // census shape bound under this receiver before reserving or writing
        // receipt bytes. Admission already checked the receiver's source bounds.
        account.charge(
            Event::G3ReceiptSize,
            Debit {
                work: 1,
                read: (3 * size_of::<usize>() + 3 * size_of::<u64>()) as u64,
                ..Debit::NONE
            },
        )?;
        let references = census.references.len() as u64;
        let metadata = census.metadata.len() as u64;
        let declarations = census.declarations.len() as u64;
        let receipt_rows = self.limits.receipt_rows;
        let table_entries = self.limits.table_entries;
        let receipt_bytes = self.limits.receipt_bytes;
        let rows = references
            .checked_add(metadata)
            .and_then(|n| n.checked_add(declarations))
            .ok_or(G3Error::EntranceInvariant)?;
        account.charge_external(
            Event::G3ReceiptSize,
            Debit::work(1),
            &[
                (ExternalBound::ReceiptRows, references, receipt_rows),
                (ExternalBound::TableEntries, metadata, table_entries),
                (ExternalBound::TableEntries, declarations, table_entries),
                (ExternalBound::ReceiptRows, rows, receipt_rows),
            ],
        )?;
        let total = (MAGIC.len() + 32 + 8 + 20 * 8 + 15 * 8 + 11) as u64
            + metadata * 16
            + references * 22
            + declarations * 17;
        account.charge_external(
            Event::G3ReceiptSize,
            Debit::work(1),
            &[(ExternalBound::ReceiptBytes, total, receipt_bytes)],
        )?;
        let (mut out, footprint) =
            Exact::reserve(account, Event::G3ReceiptReserve, total as usize)?;
        let result = (|| {
            account.charge(
                Event::G3ReceiptEncode,
                Debit {
                    work: 1,
                    read: 20 * 8 + 15 * 8,
                    output: (MAGIC.len() + 32 + 8 + 20 * 8 + 15 * 8 + 11) as u64,
                    ..Debit::NONE
                },
            )?;
            out.extend(MAGIC)?;
            out.extend(&anchor.digest)?;
            out.extend(&anchor.length.to_le_bytes())?;
            for n in limit_words(self.limits) {
                out.extend(&n.to_le_bytes())?;
            }
            let c = census.counts;
            for n in [
                c.names,
                c.levels,
                c.expressions,
                c.declaration_records,
                c.declared_constants,
                c.metadata_expressions,
                c.named_reference_occurrences,
            ] {
                out.extend(&n.to_le_bytes())?;
            }
            for n in c.declaration_kinds {
                out.extend(&n.to_le_bytes())?;
            }
            // Stable gap codes, each with unassessed source-specific population.
            for code in 0u8..11 {
                out.push(code)?;
            }
            for i in 0..census.declarations.len() {
                account.charge(
                    Event::G3ReceiptEncode,
                    Debit {
                        work: 1,
                        read: size_of::<DeclarationRow>() as u64,
                        output: 17,
                        ..Debit::NONE
                    },
                )?;
                let d = census.declarations[i];
                out.extend(&d.record.to_le_bytes())?;
                out.extend(&d.name.to_le_bytes())?;
                out.push(d.kind as u8)?;
                out.extend(&d.part.to_le_bytes())?;
                out.extend(&d.line.to_le_bytes())?;
            }
            for i in 0..census.metadata.len() {
                account.charge(
                    Event::G3ReceiptEncode,
                    Debit {
                        work: 1,
                        read: size_of::<MetadataRow>() as u64,
                        output: 16,
                        ..Debit::NONE
                    },
                )?;
                let m = census.metadata[i];
                for n in [m.expression, m.child, m.range.start(), m.range.len()] {
                    out.extend(&n.to_le_bytes())?;
                }
            }
            for i in 0..census.references.len() {
                account.charge(
                    Event::G3ReceiptEncode,
                    Debit {
                        work: 1,
                        read: size_of::<DeclarationReference>() as u64,
                        output: 22,
                        ..Debit::NONE
                    },
                )?;
                let r = census.references[i];
                let (k, a, b) = match r.owner {
                    ReferenceOwner::Expression(e) => (0u8, e, 0),
                    ReferenceOwner::Declaration { record, name } => (1u8, record, name),
                };
                out.push(k)?;
                out.extend(&a.to_le_bytes())?;
                out.extend(&b.to_le_bytes())?;
                out.push(r.role as u8)?;
                out.extend(&r.target.to_le_bytes())?;
                out.extend(&r.position.to_le_bytes())?;
                out.push(u8::from(r.declared_in_capture))?;
                // Reserved marker for environment completeness: zero=UNASSESSED.
                out.extend(&[0, 0, 0])?;
            }
            if out.len() as u64 != total {
                return Err(G3Error::EntranceInvariant);
            }
            Ok(())
        })();
        if let Err(e) = result {
            drop(out);
            account.release(footprint);
            return Err(e);
        }
        Ok(RetentionReceipt {
            bytes: out.into_vec(),
            footprint,
        })
    }
    /// Structural replay only. This does not construct an extraction result or
    /// replace an independent implementation/account review.
    pub fn check_receipt(&self, bytes: &[u8], account: &mut Account) -> Result<(), G3Error> {
        account.charge_external(
            Event::G3ReceiptSize,
            Debit::work(1),
            &[(
                ExternalBound::ReceiptBytes,
                bytes.len() as u64,
                self.limits.receipt_bytes,
            )],
        )?;
        account.reserve(Event::G3ReceiptReserve, bytes.len() as u64)?;
        let checked = (|| {
            let census = self.census(account)?;
            let expected = self.receipt(&census, account);
            census.release(account);
            let expected = expected?;
            let result = (|| {
                account.charge(
                    Event::G3ReplayCompare,
                    Debit {
                        work: 1,
                        read: (bytes.len() + expected.bytes.len()) as u64,
                        compare: (bytes.len() + expected.bytes.len()) as u64,
                        ..Debit::NONE
                    },
                )?;
                if bytes == expected.bytes() {
                    Ok(())
                } else {
                    Err(G3Error::SourceAnchorMismatch)
                }
            })();
            expected.release(account);
            result
        })();
        account.release(bytes.len() as u64);
        checked
    }
}
