//! Lean G3 R1: literal extraction of the Semigroup and Monoid algebraic cores into MG-COMP-1
//! (`docs/compiler/mastergraph-comp-1/CONTRACT.md` section 11), piece E-content.
//!
//! This first part supplies the metered entrance and the source census:
//! - [`source`] admits the exact capture bytes under one MG-COMP-1 [`Account`]: custody, hashing,
//!   an encoding scan and a two-pass, schema-directed decode into exact-capacity arenas. It never calls
//!   the unmetered G2 decoder.
//! - [`census`] derives the block-complete declaration closure and the complete census rows,
//!   including one role row for every Lambda and Pi binder, from those arenas.
//!
//! Every charge names a closed G3 event of the master_graph_types registry. Shape bounds that are not
//! MG-COMP-1 `Limits` fields come from [`G3Limits`], an external component bound with the import
//! profile, and are checked through `Account::charge_external`.
//!
//! The reducer, the extraction, its independent checker, the receipt and B1a emission are a later
//! part. Nothing here publishes a structure, a declaration or a snapshot.

pub mod census;
pub mod profile;
pub mod source;

#[cfg(test)]
mod tests;

use master_graph_types::composition::{Account, ExternalBound, Refusal};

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

/// Every refusal of the G3 entrance and census.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    /// A row population differs from the census count the profile requires.
    CensusPopulationMismatch {
        category: u8,
        expected: u64,
        found: u64,
    },
    /// Two complete censuses differ, at this row (or at the count when one is shorter).
    CensusMismatch { row: u64 },
}

impl From<Refusal> for G3Error {
    fn from(refusal: Refusal) -> Self {
        G3Error::Resource(refusal)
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
