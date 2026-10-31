//! MG-COMP-1 direct composition: the successor content core (Stage B1a).
//!
//! Templates, structures, occurrences and declarations use the closed MG-COMP-1 grammar in a magic
//! namespace disjoint from the legacy encoding. A structure states all its own sorts, operations and
//! laws; no record here can hold another structure, a parent, an extension or a map.
//!
//! Every operation is priced in one aggregate account (`meter`), and every charge names its operation
//! from one closed event registry. `formation` builds checked content from typed input.
//! `reconstruct` is a separate byte-level checker: it shares only framing and hashing (`wire`) with
//! the builder, and trusts no builder key, index or cache. `synthetic` is the B1a synthetic source
//! profile, whose independent census is the only source-fidelity rule here.

pub mod b1b;
pub mod exact;
pub mod formation;
pub mod meter;
pub mod pool;
pub mod reconstruct;
pub mod snapshot;
pub mod snapshot_candidate;
mod storage;
pub mod syntax;
pub mod synthetic;
pub mod wire;

#[cfg(test)]
mod b1b_tests;
#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod tests;

use std::fmt;

pub use formation::{
    FormedStructure, declare, form_structure, intern_template, positional_bindings,
    validate_template,
};
pub use meter::{
    Account, CounterId, Debit, EVENT_REGISTRY_ID, Event, ExternalBound, Limits, REFUSAL_BYTES,
    Refusal, Stage,
};
pub use pool::ContentPool;
pub use reconstruct::{
    DeclarationReceipt, Receipt, SourceFidelity, check_source_fidelity, reconstruct_declaration,
    reconstruct_structure,
};
pub use syntax::{
    AnchorKind, Charged, Convention, Declaration, LawOccurrence, LawTemplate, Name, NameSegment,
    OperationOccurrence, OperationTemplate, Reservation, Signature, SortOccurrence, SortTemplate,
    SourceAnchor, Structure, Template, Term, Universe, decode_declaration, decode_structure,
    decode_template,
};
pub use synthetic::{SYNTHETIC_PROFILE_ID, SourceSelection, select_synthetic_source};
pub use wire::{Domain, Encoded, Key};

/// The population an occurrence belongs to; its tag is the occurrence-key kind byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OccurrenceKind {
    Sort,
    Operation,
    Law,
}

impl OccurrenceKind {
    pub const ALL: [OccurrenceKind; 3] = [
        OccurrenceKind::Sort,
        OccurrenceKind::Operation,
        OccurrenceKind::Law,
    ];

    pub const fn tag(self) -> u8 {
        match self {
            OccurrenceKind::Sort => 0,
            OccurrenceKind::Operation => 1,
            OccurrenceKind::Law => 2,
        }
    }
}

/// One occurrence position in a structure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SlotRef {
    pub kind: OccurrenceKind,
    pub slot: u32,
}

/// What an out-of-scope index refers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reference {
    UniverseParameter,
    FormalSort,
    FormalOperation,
    Variable,
    SortSlot,
    OperationSlot,
    LawSlot,
}

/// One binding vector of an occurrence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Binding {
    Universe,
    Sort,
    Operation,
}

/// The tagged field that held an unknown tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TagField {
    Domain,
    Universe,
    Convention,
    Term,
    NameSegment,
    SourceAnchor,
    ReferenceDomain,
}

/// The header field that named an unsupported profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileField {
    Version,
    DigestAlgorithm,
    Profile,
}

/// What independent reconstruction found different from the claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mismatch {
    Bytes,
    Population,
    LawSort,
}

/// Every refusal of the successor core. Integrity errors are typed; none is a mathematical outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompositionError {
    /// A priced event was refused; this is the account's first denied event.
    Resource(Refusal),
    /// The host could not supply an already priced region.
    AllocationFailed {
        bytes: u64,
    },
    BadMagic,
    LegacySchemaRequiresOfflineMigration,
    UnsupportedProfile {
        field: ProfileField,
    },
    InvalidTag {
        field: TagField,
        value: u64,
    },
    UnexpectedDomain {
        found: Domain,
    },
    Truncated {
        needed: u64,
        remaining: u64,
    },
    TrailingBytes {
        count: u64,
    },
    CountExceedsInput {
        count: u64,
        remaining: u64,
    },
    /// A population addressed by `U32` has more than `2^32` entries.
    PopulationExceedsIndexSpace {
        count: u64,
    },
    InvalidUtf8,
    OutOfScope {
        at: Option<SlotRef>,
        reference: Reference,
        index: u64,
        bound: u64,
    },
    ArityMismatch {
        operation: u32,
        expected: u64,
        found: u64,
    },
    SortMismatch {
        expected: u32,
        found: u32,
    },
    EquationSortMismatch {
        left: u32,
        right: u32,
    },
    UnusedFormal {
        reference: Reference,
        index: u64,
    },
    BindingCountMismatch {
        at: SlotRef,
        binding: Binding,
        expected: u64,
        found: u64,
    },
    UniverseMismatch {
        at: SlotRef,
        formal_sort: u32,
    },
    SignatureMismatch {
        at: SlotRef,
        formal_operation: u32,
    },
    DuplicateBindingIndex {
        index: u32,
    },
    MissingBindingIndex {
        index: u32,
    },
    MissingReference {
        key: Key,
    },
    DigestCollision {
        key: Key,
    },
    DigestMismatch {
        key: Key,
    },
    OccurrenceKeyMismatch {
        at: SlotRef,
    },
    ReconstructionMismatch {
        what: Mismatch,
        index: u64,
    },
    SourceAnchorMismatch,
    /// The source names no supported rule (an unknown profile line or a non-synthetic anchor).
    UnsupportedSourceRule,
    /// A synthetic source line does not follow the profile grammar.
    SourceSyntax {
        line: u64,
    },
    SourceNameMismatch,
    SourcePopulationMismatch {
        kind: OccurrenceKind,
        source: u64,
        stored: u64,
    },
    SourceContentMismatch,
    ExpectedSubjectMismatch,
    MapKindMismatch,
    MapSubjectMismatch,
    MapCountMismatch,
    NonInjectiveMap {
        population: u8,
        index: u32,
    },
    StaleExactIndex,
    SnapshotLocation {
        domain: Domain,
    },
    SnapshotOrder,
    SnapshotClosure,
    DiagnosticCounter {
        code: u8,
    },
    DiagnosticLength {
        bytes: u64,
    },
    DiagnosticOperands,
    PoolFull {
        capacity: u64,
    },
    /// A refusal code was resolved through a registry other than the one this build binds.
    EventRegistryMismatch,
    /// A refusal code that the bound registry does not list.
    UnknownEventCode {
        code: u16,
    },
}

impl From<Refusal> for CompositionError {
    fn from(refusal: Refusal) -> Self {
        CompositionError::Resource(refusal)
    }
}

impl fmt::Display for CompositionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for CompositionError {}
