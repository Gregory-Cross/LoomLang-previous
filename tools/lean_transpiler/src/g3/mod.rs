//! Lean G3 R1: literal extraction of the Semigroup and Monoid algebraic cores into MG-COMP-1
//! (`docs/compiler/mastergraph-comp-1/CONTRACT.md` section 11), piece E-content.
//!
//! This module supplies the metered entrance, the source census and the literal extraction:
//! - [`source`] admits the exact capture bytes under one MG-COMP-1 [`Account`]: custody, hashing,
//!   an encoding scan and a two-pass, schema-directed decode into exact-capacity arenas. It never calls
//!   the unmetered G2 decoder.
//! - [`census`] derives the block-complete declaration closure and the complete census rows,
//!   including one role row for every Lambda and Pi binder, from those arenas.
//! - [`reduce`] is the bounded evaluator: beta, zeta, delta of listed safe definitions and
//!   projection-iota, under explicit environments and universe substitutions.
//! - [`translate`] applies the receiver, telescope and universe rule, derives every selected law
//!   twice (constructor field and projection theorem), checks both helper paths and emits the six
//!   templates, the two structures and the two declarations through B1a.
//! - [`memo`] is the per-request memo of law derivations, keyed by their complete scope.
//! - [`receipt`] encodes the extraction receipt: the source and profile bindings, every census row,
//!   the derived telescope evidence, the helper paths, the output inventory and the final
//!   accounting observations.
//! - [`check`] is the independent source checker. From the original bytes, the profile and the
//!   receipt it re-decodes, re-censuses and rederives every output with its own control flow, and
//!   only it constructs a [`check::CheckedLeanExtraction`]. [`import`] runs the whole path.
//!
//! Every charge names a closed G3 event of the master_graph_types registry. Shape bounds that are not
//! MG-COMP-1 `Limits` fields come from [`G3Limits`], an external component bound with the import
//! profile, and are checked through `Account::charge_external`.
//!
//! Nothing here publishes a structure, a declaration or a snapshot: E-publish is a separate piece.

pub mod census;
pub mod check;
pub mod memo;
mod metadata;
pub mod retained;
pub use source::admit_retained;
pub mod profile;
pub mod receipt;
pub mod reduce;
pub mod source;
pub mod translate;

#[cfg(test)]
mod tests;

use master_graph_types::composition::{Account, CompositionError, ExternalBound, Refusal};

/// The G3 import profile's finite shape bounds. Every field is finite and zero forbids its operation;
/// there is no default. Fields this part does not use yet are bound now so that the table is frozen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct G3Limits {
    pub input_bytes: u64,
    pub line_bytes: u64,
    pub json_nesting: u64,
    pub table_entries: u64,
    pub declarations: u64,
    pub group_edges: u64,
    pub expression_depth: u64,
    pub delta_depth: u64,
    pub telescope_fields: u64,
    pub substitution_entries: u64,
    pub receiver_path: u64,
    pub generated_nodes: u64,
    pub generated_depth: u64,
    pub reduction_steps: u64,
    pub memo_entries: u64,
    pub memo_key_bytes: u64,
    pub memo_result_bytes: u64,
    pub dependency_edges: u64,
    pub receipt_rows: u64,
    pub receipt_bytes: u64,
}

impl G3Limits {
    /// The ceiling of one external bound.
    pub fn ceiling(&self, bound: ExternalBound) -> u64 {
        match bound {
            ExternalBound::InputBytes => self.input_bytes,
            ExternalBound::LineBytes => self.line_bytes,
            ExternalBound::JsonNesting => self.json_nesting,
            ExternalBound::TableEntries => self.table_entries,
            ExternalBound::Declarations => self.declarations,
            ExternalBound::GroupEdges => self.group_edges,
            ExternalBound::ExpressionDepth => self.expression_depth,
            ExternalBound::DeltaDepth => self.delta_depth,
            ExternalBound::TelescopeFields => self.telescope_fields,
            ExternalBound::SubstitutionEntries => self.substitution_entries,
            ExternalBound::ReceiverPath => self.receiver_path,
            ExternalBound::GeneratedNodes => self.generated_nodes,
            ExternalBound::GeneratedDepth => self.generated_depth,
            ExternalBound::ReductionSteps => self.reduction_steps,
            ExternalBound::MemoEntries => self.memo_entries,
            ExternalBound::MemoKeyBytes => self.memo_key_bytes,
            ExternalBound::MemoResultBytes => self.memo_result_bytes,
            ExternalBound::DependencyEdges => self.dependency_edges,
            ExternalBound::ReceiptRows => self.receipt_rows,
            ExternalBound::ReceiptBytes => self.receipt_bytes,
            // SOURCE: P-A has its own PaLimits; this G3 profile grants none of those operations.
            ExternalBound::PaManifestBytes
            | ExternalBound::PaPackageBytes
            | ExternalBound::PaMembers
            | ExternalBound::PaRawBytes
            | ExternalBound::PaRecords
            | ExternalBound::PaIndexEntries
            | ExternalBound::PaCensusRows
            | ExternalBound::PaNameBytes
            | ExternalBound::PaNameSegments
            | ExternalBound::PaQueryNodes
            | ExternalBound::PaDependencyEdges
            | ExternalBound::PaQueryOutputBytes
            | ExternalBound::PaCacheBytes => 0,
        }
    }
}

/// The three indexed tables of an export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Table {
    Name,
    Level,
    Expr,
}

/// Why the metered entrance refused an input line. The codes follow G2's `DecodeErrorKind`; the
/// differences are listed in the package's GAPS.md.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputFault {
    /// The input has more bytes than the `u32` spans of the arenas address.
    InputTooLarge,
    Utf16ByteOrderMark,
    Utf8ByteOrderMark,
    NulByte,
    CarriageReturn,
    InvalidUtf8,
    EmptyInput,
    MissingFinalNewline,
    EmptyLine,
    /// A JSON syntax fault at a byte offset within the line.
    Json {
        offset: u64,
    },
    /// A JSON object repeats a key.
    DuplicateKey,
    /// A string uses an escape this entrance does not admit in that position (an escaped key).
    EscapedKey,
    MissingMeta,
    UnexpectedMeta,
    UnsupportedFormatVersion,
    UnknownRecord,
    UnexpectedKeys,
    WrongType,
    UnknownTag,
    NonConsecutiveIndex {
        table: Table,
        expected: u64,
        found: u64,
    },
    IndexTooLarge {
        table: Table,
        value: u64,
    },
    DanglingReference {
        table: Table,
        index: u64,
    },
    InvalidNatLiteral,
    DuplicateName {
        first: u32,
    },
    DuplicateDeclaration {
        name: u32,
    },
    /// An `mdata` expression: its payload is not part of this profile's entrance.
    UnsupportedExpression,
}

/// Every refusal of the G3 entrance, census and extraction. `item` codes name a profile item:
/// `class << 8 | field` for a selected class field (`profile::item`), `0x1000 | helper << 8 | field`
/// for a helper argument (`profile::helper_item`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum G3Error {
    /// A priced event was refused; the account keeps this first refusal.
    Resource(Refusal),
    /// The host could not supply an already priced region.
    AllocationFailed { bytes: u64 },
    /// An input line (1-based; 0 for the whole input) failed the metered decode.
    Input { line: u64, fault: InputFault },
    /// The counting and filling passes disagreed, or a typed composition call failed for a reason
    /// other than a resource refusal. Neither can happen for a well-formed build.
    EntranceInvariant,
    /// A selected profile name is not a structured name of the export.
    ProfileNameMissing { item: u32 },
    /// A selected profile name is not declared by any record of the export.
    ProfileDeclarationMissing { item: u32 },
    /// A selected declaration has another kind or schema than the profile requires.
    ProfileSchemaMismatch { item: u32 },
    /// A referenced constant has a name entry but no declaration record (G10).
    MissingDeclarationDependency { name: u32 },
    /// A census derived from another source than the one being extracted (C159-2).
    CensusSourceMismatch,
    /// A row population differs from the census count the profile requires.
    CensusPopulationMismatch {
        category: u8,
        expected: u64,
        found: u64,
    },
    /// Two complete censuses differ, at this row (or at the count when one is shorter).
    CensusMismatch { row: u64 },
    /// A listed unfoldable name is not a declared safe, non-opaque definition (`u32::MAX`: a listed
    /// name has no record).
    UnfoldRefused { name: u32 },
    /// A bound variable outside its environment.
    LooseVariable { index: u64 },
    /// A value outside the admitted first-order fragment.
    UnsupportedTerm { value: u32 },
    /// A value whose inferred type is not the type it is checked against: a reduction argument, a
    /// let value, a constructor field or parameter, or a definition body (C149-1).
    TypeMismatch { value: u32 },
    /// Projection-iota found a constructor of another inductive or of the wrong shape.
    IotaMismatch { name: u32 },
    /// A definition re-entered while it was active.
    RecursiveUnfold { name: u32 },
    /// A constant application with another universe-argument count than its declaration.
    UniverseArity { name: u32 },
    /// A universe argument or level differs from the checked carrier rule.
    UniverseMismatch { item: u32 },
    /// A path or argument rooted at another receiver, or at no receiver.
    ReceiverMismatch { item: u32 },
    /// A constructor telescope or binder that does not follow the class schema.
    TelescopeMismatch { item: u32 },
    /// An operation application with another argument count than its signature.
    ArityMismatch { item: u32 },
    /// A law field that is not a carrier-variable telescope ending in the checked equality.
    LawShape { item: u32 },
    /// The constructor-field and projection-theorem derivations of a law differ.
    LawMismatch { item: u32 },
    /// A projection whose value is not the expected field of its receiver.
    ProjectionMismatch { item: u32 },
    /// A projection whose advertised type is not the constructor field's type.
    ProjectionTypeMismatch { item: u32 },
    /// A helper whose type, constructor or arity is not the profile's.
    HelperMismatch { item: u32 },
    /// A helper dictionary argument of another class or field than its target field.
    FieldOperationMismatch { item: u32 },
    /// A helper law argument whose law is not the target field's law.
    LawBindingMismatch { item: u32 },
    /// A B1a formation, reconstruction or declaration refusal other than a resource refusal.
    Emission(CompositionError),
    /// A memo entry under the requested key's digest claims another scope (G16).
    MemoScopeMismatch { item: u32 },
    /// A memo made for other request limits than the extraction's (C160-1).
    MemoLimitsMismatch,
    /// A receipt whose framing (magic, version, counts, lengths or trailing bytes) is not the
    /// grammar's, at this byte offset.
    ReceiptFraming { offset: u64 },
    /// The checker's own derivation differs from the receipt in `section` (`receipt::Section`) at
    /// item `at`.
    ReceiptMismatch { section: u8, at: u64 },
    /// A receipt census row differs from the checker's own census, at this row (or at the count
    /// when one is shorter).
    ReceiptRowMismatch { row: u64 },
    /// The checked bytes are not the export the receipt binds.
    SourceAnchorMismatch,
    /// A complete output object differs from the checker's own (`object`: 0 the sort template, then
    /// the operation and law templates in slot order, then the structure, then the declaration).
    OutputMismatch { output: u8, object: u8 },
}

/// The whole E-content path under one account: [`produce`], then the independent [`check::check`]
/// against the same original bytes. The result is private; nothing is published.
pub fn import(
    bytes: &[u8],
    limits: &G3Limits,
    account: &mut Account,
) -> Result<check::CheckedLeanExtraction, G3Error> {
    let (extraction, receipt) = produce(bytes, limits, account)?;
    check::check(bytes, limits, receipt, extraction, account)
}

/// The producer: admits the bytes, censuses them, extracts with this request's memo and encodes the
/// receipt. The memo, the census and the admitted source are released before it returns, so the
/// checker's fresh decode never overlaps them; the extraction and the receipt stay live.
pub fn produce(
    bytes: &[u8],
    limits: &G3Limits,
    account: &mut Account,
) -> Result<(translate::Extraction, receipt::ExtractionReceipt), G3Error> {
    let source = source::admit(bytes, limits, account)?;
    let census = match census::derive(&source, limits, account) {
        Ok(census) => census,
        Err(error) => {
            source.release(account);
            return Err(error);
        }
    };
    let mut memo = match memo::Memo::new(account, profile::MEMO_SITES, limits) {
        Ok(memo) => memo,
        Err(error) => {
            census.release(account);
            source.release(account);
            return Err(error);
        }
    };
    let extracted = translate::extract_with(&source, &census, limits, &mut memo, account);
    memo.release(account);
    let produced = extracted.and_then(|extraction| {
        match receipt::encode(&source, &census, &extraction, limits, account) {
            Ok(receipt) => Ok((extraction, receipt)),
            Err(error) => {
                extraction.release(account);
                Err(error)
            }
        }
    });
    census.release(account);
    source.release(account);
    produced
}

impl From<Refusal> for G3Error {
    fn from(refusal: Refusal) -> Self {
        G3Error::Resource(refusal)
    }
}

impl From<CompositionError> for G3Error {
    fn from(error: CompositionError) -> Self {
        match error {
            CompositionError::Resource(refusal) => G3Error::Resource(refusal),
            CompositionError::AllocationFailed { bytes } => G3Error::AllocationFailed { bytes },
            other => G3Error::Emission(other),
        }
    }
}

/// Reserves `bytes` of live storage for a vector of `count` items, then allocates it exactly.
pub(crate) fn priced_vec<T>(
    account: &mut Account,
    event: master_graph_types::composition::Event,
    count: usize,
) -> Result<(Vec<T>, u64), G3Error> {
    let bytes = (count as u64).saturating_mul(std::mem::size_of::<T>() as u64);
    account.reserve(event, bytes)?;
    let mut items = Vec::new();
    if items.try_reserve_exact(count).is_err() {
        account.release(bytes);
        return Err(G3Error::AllocationFailed { bytes });
    }
    Ok((items, bytes))
}

/// A vector whose logical capacity is the counted, charged number of items. Growth past that count
/// refuses, whatever capacity the allocator returned.
#[derive(Debug)]
pub(crate) struct Exact<T> {
    items: Vec<T>,
    cap: usize,
}

impl<T> Default for Exact<T> {
    /// An empty vector with no counted capacity and no region.
    fn default() -> Exact<T> {
        Exact {
            items: Vec::new(),
            cap: 0,
        }
    }
}

impl<T> Exact<T> {
    /// Reserves `count` items (`count * size_of::<T>()` bytes, `reserve` under `event`) and
    /// allocates them. Returns the vector and its reserved bytes.
    pub(crate) fn reserve(
        account: &mut Account,
        event: master_graph_types::composition::Event,
        count: usize,
    ) -> Result<(Exact<T>, u64), G3Error> {
        let (items, bytes) = priced_vec(account, event, count)?;
        Ok((Exact { items, cap: count }, bytes))
    }

    pub(crate) fn clear(&mut self) {
        self.items.clear();
    }

    pub(crate) fn len(&self) -> usize {
        self.items.len()
    }

    /// Room for `additional` more items within the counted capacity.
    pub(crate) fn has_room(&self, additional: usize) -> bool {
        self.cap - self.items.len() >= additional
    }

    /// Appends within the counted capacity; the caller has already charged the write.
    pub(crate) fn push(&mut self, item: T) -> Result<(), G3Error> {
        if !self.has_room(1) {
            return Err(G3Error::EntranceInvariant);
        }
        self.items.push(item);
        Ok(())
    }

    /// Inserts within the counted capacity; the caller has already charged the shift.
    pub(crate) fn insert(&mut self, at: usize, item: T) -> Result<(), G3Error> {
        if !self.has_room(1) || at > self.items.len() {
            return Err(G3Error::EntranceInvariant);
        }
        self.items.insert(at, item);
        Ok(())
    }

    /// Removes the last item; the caller has already charged the read.
    pub(crate) fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    pub(crate) fn as_slice(&self) -> &[T] {
        &self.items
    }

    pub(crate) fn as_mut_slice(&mut self) -> &mut [T] {
        &mut self.items
    }

    pub(crate) fn into_vec(self) -> Vec<T> {
        self.items
    }
}

impl<T: Clone> Exact<T> {
    /// Fills to the counted capacity with `value`; the caller has already charged the writes.
    pub(crate) fn fill(&mut self, value: T) {
        self.items.resize(self.cap, value);
    }

    /// Appends a slice within the counted capacity; the caller has already charged the copy.
    pub(crate) fn extend(&mut self, items: &[T]) -> Result<(), G3Error> {
        if !self.has_room(items.len()) {
            return Err(G3Error::EntranceInvariant);
        }
        self.items.extend_from_slice(items);
        Ok(())
    }
}
