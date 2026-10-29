//! One aggregate operation account with explicit finite budgets (PROOF_AND_METER section 5).
//!
//! Every event names its charged operation and states its complete debit before its effect. The
//! account checks overflow and each counter in the fixed order W, R, C, O, H, A, L, Q, then the
//! event's shape bounds in their declared order, and commits all of the event's debits or none of
//! them. Earlier events stay charged.
//!
//! The first denied event is kept in a fixed 27-byte record: the WIRE_FORMAT section 5 envelope
//! `(counter_id U8, accepted U64, denied_operand U64, ceiling U64, event_code U16)`. The event code is
//! fixed typed data chosen before the charge, and resolves through the closed registry below to its
//! `(stage, operation)` pair. Opening the account prepays the record as one region, so a refusal never
//! allocates. Every later event returns the same first refusal; a later error never replaces it.

use super::CompositionError;

/// Counter and shape-bound identifiers in their fixed checking order (the diagnostic `counter_id`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CounterId {
    Work,
    Read,
    Compare,
    Output,
    Hashed,
    Allowance,
    Live,
    Candidates,
    Depth,
    TermNodes,
    ProofNodes,
    SearchStates,
    CounterCarrier,
    CounterCandidates,
}

impl CounterId {
    pub const fn code(self) -> u8 {
        match self {
            CounterId::Work => 0,
            CounterId::Read => 1,
            CounterId::Compare => 2,
            CounterId::Output => 3,
            CounterId::Hashed => 4,
            CounterId::Allowance => 5,
            CounterId::Live => 6,
            CounterId::Candidates => 7,
            CounterId::Depth => 8,
            CounterId::TermNodes => 9,
            CounterId::ProofNodes => 10,
            CounterId::SearchStates => 11,
            CounterId::CounterCarrier => 12,
            CounterId::CounterCandidates => 13,
        }
    }
}

/// Shape bounds whose ceilings belong to an external limit component bound with an import profile
/// (`G3Limits` or `PaLimits`), not to MG-COMP-1 `Limits`. Their diagnostic `counter_id`s are
/// a disjoint range, `0x80` upward in this order. The account checks them after its own counters and
/// shape bounds, with the ceilings the caller passes for the same event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ExternalBound {
    InputBytes,
    LineBytes,
    JsonNesting,
    TableEntries,
    Declarations,
    GroupEdges,
    ExpressionDepth,
    DeltaDepth,
    TelescopeFields,
    SubstitutionEntries,
    ReceiverPath,
    GeneratedNodes,
    GeneratedDepth,
    ReductionSteps,
    MemoEntries,
    MemoKeyBytes,
    MemoResultBytes,
    DependencyEdges,
    ReceiptRows,
    ReceiptBytes,
    PaManifestBytes,
    PaPackageBytes,
    PaMembers,
    PaRawBytes,
    PaRecords,
    PaIndexEntries,
    PaCensusRows,
    PaNameBytes,
    PaNameSegments,
    PaQueryNodes,
    PaDependencyEdges,
    PaQueryOutputBytes,
    PaCacheBytes,
}

impl ExternalBound {
    pub const ALL: [ExternalBound; 33] = [
        ExternalBound::InputBytes,
        ExternalBound::LineBytes,
        ExternalBound::JsonNesting,
        ExternalBound::TableEntries,
        ExternalBound::Declarations,
        ExternalBound::GroupEdges,
        ExternalBound::ExpressionDepth,
        ExternalBound::DeltaDepth,
        ExternalBound::TelescopeFields,
        ExternalBound::SubstitutionEntries,
        ExternalBound::ReceiverPath,
        ExternalBound::GeneratedNodes,
        ExternalBound::GeneratedDepth,
        ExternalBound::ReductionSteps,
        ExternalBound::MemoEntries,
        ExternalBound::MemoKeyBytes,
        ExternalBound::MemoResultBytes,
        ExternalBound::DependencyEdges,
        ExternalBound::ReceiptRows,
        ExternalBound::ReceiptBytes,
        ExternalBound::PaManifestBytes,
        ExternalBound::PaPackageBytes,
        ExternalBound::PaMembers,
        ExternalBound::PaRawBytes,
        ExternalBound::PaRecords,
        ExternalBound::PaIndexEntries,
        ExternalBound::PaCensusRows,
        ExternalBound::PaNameBytes,
        ExternalBound::PaNameSegments,
        ExternalBound::PaQueryNodes,
        ExternalBound::PaDependencyEdges,
        ExternalBound::PaQueryOutputBytes,
        ExternalBound::PaCacheBytes,
    ];

    /// Interpret counter codes in the named generation, never a growing global range.
    pub(crate) const fn is_valid_counter(code: u8, generation: u8) -> bool {
        if generation > 4 {
            return false;
        }
        if code <= 13 {
            return true;
        }
        match generation {
            1..=3 => code >= 0x80 && code <= 0x93,
            4 => code >= 0x80 && code <= 0xa0,
            _ => false,
        }
    }

    /// The diagnostic `counter_id`: `0x80` plus the position in `ALL`.
    pub const fn code(self) -> u8 {
        0x80 + self as u8
    }
}

const COUNTERS: [CounterId; 8] = [
    CounterId::Work,
    CounterId::Read,
    CounterId::Compare,
    CounterId::Output,
    CounterId::Hashed,
    CounterId::Allowance,
    CounterId::Live,
    CounterId::Candidates,
];

const LIVE: usize = 6;

/// The phase an event belongs to. A phase is not an operation: one phase has several events.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Stage {
    Open,
    Header,
    Decode,
    Encode,
    Hash,
    Template,
    Formation,
    Index,
    Pool,
    Reconstruct,
    Source,
    Binding,
    Exact,
    Snapshot,
    Diagnostic,
    G3Input,
    G3Census,
    G3Reduce,
    G3Memo,
    G3Translate,
    G3Replay,
    G3Receipt,
    PaPackage,
}

impl Stage {
    pub const fn code(self) -> u16 {
        match self {
            Stage::Open => 1,
            Stage::Header => 2,
            Stage::Decode => 3,
            Stage::Encode => 4,
            Stage::Hash => 5,
            Stage::Template => 6,
            Stage::Formation => 7,
            Stage::Index => 8,
            Stage::Pool => 9,
            Stage::Reconstruct => 10,
            Stage::Source => 11,
            Stage::Binding => 12,
            Stage::Exact => 13,
            Stage::Snapshot => 14,
            Stage::Diagnostic => 15,
            Stage::G3Input => 0x40,
            Stage::G3Census => 0x41,
            Stage::G3Reduce => 0x42,
            Stage::G3Memo => 0x43,
            Stage::G3Translate => 0x44,
            Stage::G3Replay => 0x45,
            Stage::G3Receipt => 0x46,
            Stage::PaPackage => 0x47,
        }
    }

    /// A post-B1b stage (G3 or P-A); the preserved B1b registry excludes its events.
    pub const fn is_g3(self) -> bool {
        self.generation() > 0
    }

    /// The registry generation that introduced this stage: 0 for B1b, 1 for the G3 entrance and
    /// census, 2 for the G3 reducer and translation, 3 for the memo, the source replay and the
    /// extraction receipt; 4 for the bounded P-A package contract.
    pub const fn generation(self) -> u8 {
        match self {
            Stage::G3Input | Stage::G3Census => 1,
            Stage::G3Reduce | Stage::G3Translate => 2,
            Stage::G3Memo | Stage::G3Replay | Stage::G3Receipt => 3,
            Stage::PaPackage => 4,
            _ => 0,
        }
    }
}

/// One charged operation; its registered code is `(phase << 8) | ordinal`. The registry is closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Event {
    OpenRecord,
    HeaderRead,
    MagicProbe,
    DecodeRead,
    DecodeShape,
    DecodeReserve,
    DecodePush,
    DecodeBoxWrite,
    DecodeTextValidate,
    DecodeTextCopy,
    EncodeSizeNode,
    EncodeReserve,
    EncodeWrite,
    HashWorkspace,
    TemplateParameterCount,
    TemplateFlagsReserve,
    TemplateFlagsInit,
    TemplateUniverseNode,
    TemplateSignature,
    TemplateVariables,
    TemplateTermNode,
    TemplateUnusedScan,
    FormationReserve,
    FormationPush,
    FormationActualNode,
    FormationBindingCount,
    FormationSlotRange,
    FormationUniverseCompare,
    FormationSignatureCompare,
    FormationLawSortWrite,
    IndexReserve,
    IndexOccurrenceKey,
    IndexKeyWrite,
    PoolTableReserve,
    PoolProbe,
    PoolHitCompare,
    PoolInsertWrite,
    PoolAdmitReserve,
    PoolAdmitCopy,
    PoolAdmitHash,
    CheckerVerifyHash,
    CheckerDigestCompare,
    CheckerRegionReserve,
    CheckerRegionWrite,
    CheckerRead,
    CheckerShape,
    CheckerReread,
    CheckerReserve,
    CheckerFlagsInit,
    CheckerMarkWrite,
    CheckerPush,
    CheckerUnusedScan,
    CheckerUniverseCompare,
    CheckerSignatureCompare,
    CheckerBytesCompare,
    CheckerClaimCompare,
    CheckerOccurrenceKey,
    CheckerOccurrenceCompare,
    CheckerTextValidate,
    CheckerTemplateEnter,
    SourceAnchorHash,
    SourceAnchorCompare,
    SourceSelectHash,
    SourceParseRead,
    SourceTemplateHash,
    SourceReserve,
    SourceWrite,
    SourceNameCompare,
    SourceCensusCompare,
    SourceLineScan,
    BindingReserve,
    BindingInit,
    BindingFill,
    ExactIndexReserve,
    ExactIndexWrite,
    ExactIndexRead,
    ExactIndexHash,
    ExactIndexCompare,
    ExactMapRead,
    ExactMapNode,
    ExactMapCompare,
    ExactMapReserve,
    ExactMapWrite,
    ExactCandidate,
    ExactAdvance,
    ExactResultReserve,
    ExactResultWrite,
    ExactResultHash,
    ExactContextHash,
    ExactInputRetain,
    ExactMemberCompare,
    ExactAnswerReserve,
    ExactAnswerWrite,
    ExactIndexRetain,
    ExactMapFootprint,
    ExactMapEncodeCensus,
    ExactMapEncodeRead,
    ExactPoolRead,
    ExactPoolRetain,
    ExactTemplateProbe,
    ExactTemplateCompare,
    SnapshotInputRetain,
    SnapshotInventoryRead,
    SnapshotInventoryWrite,
    SnapshotReserve,
    SnapshotRead,
    SnapshotHash,
    SnapshotCompare,
    SnapshotSourceWrite,
    SnapshotPublish,
    SnapshotRootReserve,
    SnapshotOldRetain,
    SnapshotDescriptorRetain,
    SnapshotStagedCensus,
    SnapshotSourceCensus,
    DiagnosticRead,
    DiagnosticWrite,
    DiagnosticRegistryCompare,
    DiagnosticCodeProbe,
    DiagnosticValidate,
    G3InputCustody,
    G3InputScan,
    G3InputToken,
    G3InputTableReserve,
    G3InputRecordWrite,
    G3InputNameProbe,
    G3InputNameCompare,
    G3InputTextCopy,
    G3InputShape,
    G3CensusRecordVisit,
    G3CensusEdgeVisit,
    G3CensusResolve,
    G3CensusReserve,
    G3CensusWrite,
    G3CensusProbe,
    G3CensusRow,
    G3CensusCompare,
    G3ReduceTermVisit,
    G3ReduceDeclLookup,
    G3ReduceUniverseVisit,
    G3ReduceEnvLookup,
    G3ReduceDelta,
    G3ReduceBeta,
    G3ReduceZeta,
    G3ReduceIota,
    G3ReduceNodeReserve,
    G3ReduceNodeWrite,
    G3ReduceActiveCheck,
    G3ReduceShape,
    G3MemoKeySize,
    G3MemoKeyReserve,
    G3MemoKeyWrite,
    G3MemoProbe,
    G3MemoCompare,
    G3MemoRetain,
    G3TranslateTelescope,
    G3TranslateFieldCheck,
    G3TranslateHelperCheck,
    G3TranslateLawBinder,
    G3TranslateTerm,
    G3TranslateReserve,
    G3TranslateWrite,
    G3ReplaySelect,
    G3ReplayRowRead,
    G3ReplayInventory,
    G3ReplayCompare,
    G3ReplayWrite,
    G3ReceiptSize,
    G3ReceiptReserve,
    G3ReceiptEncode,
    G3ReceiptBinding,
    G3ReceiptHash,
    G3ReceiptObserve,
    G3ReceiptHandoff,
    PaManifestRead,
    PaManifestValidate,
    PaManifestWrite,
    PaRawRetain,
    PaRecordIndexReserve,
    PaRecordIndexRead,
    PaRecordIndexWrite,
    PaCensusRead,
    PaCensusWrite,
    PaPackageRead,
    PaPackageWrite,
    PaPackageCompare,
    PaQueryRead,
    PaQueryWrite,
    PaSessionBorrow,
    PaNameRead,
}

impl Event {
    pub const ALL: [Event; 190] = [
        Event::OpenRecord,
        Event::HeaderRead,
        Event::MagicProbe,
        Event::DecodeRead,
        Event::DecodeShape,
        Event::DecodeReserve,
        Event::DecodePush,
        Event::DecodeBoxWrite,
        Event::DecodeTextValidate,
        Event::DecodeTextCopy,
        Event::EncodeSizeNode,
        Event::EncodeReserve,
        Event::EncodeWrite,
        Event::HashWorkspace,
        Event::TemplateParameterCount,
        Event::TemplateFlagsReserve,
        Event::TemplateFlagsInit,
        Event::TemplateUniverseNode,
        Event::TemplateSignature,
        Event::TemplateVariables,
        Event::TemplateTermNode,
        Event::TemplateUnusedScan,
        Event::FormationReserve,
        Event::FormationPush,
        Event::FormationActualNode,
        Event::FormationBindingCount,
        Event::FormationSlotRange,
        Event::FormationUniverseCompare,
        Event::FormationSignatureCompare,
        Event::FormationLawSortWrite,
        Event::IndexReserve,
        Event::IndexOccurrenceKey,
        Event::IndexKeyWrite,
        Event::PoolTableReserve,
        Event::PoolProbe,
        Event::PoolHitCompare,
        Event::PoolInsertWrite,
        Event::PoolAdmitReserve,
        Event::PoolAdmitCopy,
        Event::PoolAdmitHash,
        Event::CheckerVerifyHash,
        Event::CheckerDigestCompare,
        Event::CheckerRegionReserve,
        Event::CheckerRegionWrite,
        Event::CheckerRead,
        Event::CheckerShape,
        Event::CheckerReread,
        Event::CheckerReserve,
        Event::CheckerFlagsInit,
        Event::CheckerMarkWrite,
        Event::CheckerPush,
        Event::CheckerUnusedScan,
        Event::CheckerUniverseCompare,
        Event::CheckerSignatureCompare,
        Event::CheckerBytesCompare,
        Event::CheckerClaimCompare,
        Event::CheckerOccurrenceKey,
        Event::CheckerOccurrenceCompare,
        Event::CheckerTextValidate,
        Event::CheckerTemplateEnter,
        Event::SourceAnchorHash,
        Event::SourceAnchorCompare,
        Event::SourceSelectHash,
        Event::SourceParseRead,
        Event::SourceTemplateHash,
        Event::SourceReserve,
        Event::SourceWrite,
        Event::SourceNameCompare,
        Event::SourceCensusCompare,
        Event::SourceLineScan,
        Event::BindingReserve,
        Event::BindingInit,
        Event::BindingFill,
        Event::ExactIndexReserve,
        Event::ExactIndexWrite,
        Event::ExactIndexRead,
        Event::ExactIndexHash,
        Event::ExactIndexCompare,
        Event::ExactMapRead,
        Event::ExactMapNode,
        Event::ExactMapCompare,
        Event::ExactMapReserve,
        Event::ExactMapWrite,
        Event::ExactCandidate,
        Event::ExactAdvance,
        Event::ExactResultReserve,
        Event::ExactResultWrite,
        Event::ExactResultHash,
        Event::ExactContextHash,
        Event::ExactInputRetain,
        Event::ExactMemberCompare,
        Event::ExactAnswerReserve,
        Event::ExactAnswerWrite,
        Event::ExactIndexRetain,
        Event::ExactMapFootprint,
        Event::ExactMapEncodeCensus,
        Event::ExactMapEncodeRead,
        Event::ExactPoolRead,
        Event::ExactPoolRetain,
        Event::ExactTemplateProbe,
        Event::ExactTemplateCompare,
        Event::SnapshotInputRetain,
        Event::SnapshotInventoryRead,
        Event::SnapshotInventoryWrite,
        Event::SnapshotReserve,
        Event::SnapshotRead,
        Event::SnapshotHash,
        Event::SnapshotCompare,
        Event::SnapshotSourceWrite,
        Event::SnapshotPublish,
        Event::SnapshotRootReserve,
        Event::SnapshotOldRetain,
        Event::SnapshotDescriptorRetain,
        Event::SnapshotStagedCensus,
        Event::SnapshotSourceCensus,
        Event::DiagnosticRead,
        Event::DiagnosticWrite,
        Event::DiagnosticRegistryCompare,
        Event::DiagnosticCodeProbe,
        Event::DiagnosticValidate,
        Event::G3InputCustody,
        Event::G3InputScan,
        Event::G3InputToken,
        Event::G3InputTableReserve,
        Event::G3InputRecordWrite,
        Event::G3InputNameProbe,
        Event::G3InputNameCompare,
        Event::G3InputTextCopy,
        Event::G3InputShape,
        Event::G3CensusRecordVisit,
        Event::G3CensusEdgeVisit,
        Event::G3CensusResolve,
        Event::G3CensusReserve,
        Event::G3CensusWrite,
        Event::G3CensusProbe,
        Event::G3CensusRow,
        Event::G3CensusCompare,
        Event::G3ReduceTermVisit,
        Event::G3ReduceDeclLookup,
        Event::G3ReduceUniverseVisit,
        Event::G3ReduceEnvLookup,
        Event::G3ReduceDelta,
        Event::G3ReduceBeta,
        Event::G3ReduceZeta,
        Event::G3ReduceIota,
        Event::G3ReduceNodeReserve,
        Event::G3ReduceNodeWrite,
        Event::G3ReduceActiveCheck,
        Event::G3ReduceShape,
        Event::G3MemoKeySize,
        Event::G3MemoKeyReserve,
        Event::G3MemoKeyWrite,
        Event::G3MemoProbe,
        Event::G3MemoCompare,
        Event::G3MemoRetain,
        Event::G3TranslateTelescope,
        Event::G3TranslateFieldCheck,
        Event::G3TranslateHelperCheck,
        Event::G3TranslateLawBinder,
        Event::G3TranslateTerm,
        Event::G3TranslateReserve,
        Event::G3TranslateWrite,
        Event::G3ReplaySelect,
        Event::G3ReplayRowRead,
        Event::G3ReplayInventory,
        Event::G3ReplayCompare,
        Event::G3ReplayWrite,
        Event::G3ReceiptSize,
        Event::G3ReceiptReserve,
        Event::G3ReceiptEncode,
        Event::G3ReceiptBinding,
        Event::G3ReceiptHash,
        Event::G3ReceiptObserve,
        Event::G3ReceiptHandoff,
        Event::PaManifestRead,
        Event::PaManifestValidate,
        Event::PaManifestWrite,
        Event::PaRawRetain,
        Event::PaRecordIndexReserve,
        Event::PaRecordIndexRead,
        Event::PaRecordIndexWrite,
        Event::PaCensusRead,
        Event::PaCensusWrite,
        Event::PaPackageRead,
        Event::PaPackageWrite,
        Event::PaPackageCompare,
        Event::PaQueryRead,
        Event::PaQueryWrite,
        Event::PaSessionBorrow,
        Event::PaNameRead,
    ];

    pub const fn code(self) -> u16 {
        match self {
            Event::OpenRecord => 0x0101,
            Event::HeaderRead => 0x0201,
            Event::MagicProbe => 0x0202,
            Event::DecodeRead => 0x0301,
            Event::DecodeShape => 0x0302,
            Event::DecodeReserve => 0x0303,
            Event::DecodePush => 0x0304,
            Event::DecodeBoxWrite => 0x0305,
            Event::DecodeTextValidate => 0x0306,
            Event::DecodeTextCopy => 0x0307,
            Event::EncodeSizeNode => 0x0401,
            Event::EncodeReserve => 0x0402,
            Event::EncodeWrite => 0x0403,
            Event::HashWorkspace => 0x0501,
            Event::TemplateParameterCount => 0x0601,
            Event::TemplateFlagsReserve => 0x0602,
            Event::TemplateFlagsInit => 0x0603,
            Event::TemplateUniverseNode => 0x0604,
            Event::TemplateSignature => 0x0605,
            Event::TemplateVariables => 0x0606,
            Event::TemplateTermNode => 0x0607,
            Event::TemplateUnusedScan => 0x0608,
            Event::FormationReserve => 0x0701,
            Event::FormationPush => 0x0702,
            Event::FormationActualNode => 0x0703,
            Event::FormationBindingCount => 0x0704,
            Event::FormationSlotRange => 0x0705,
            Event::FormationUniverseCompare => 0x0706,
            Event::FormationSignatureCompare => 0x0707,
            Event::FormationLawSortWrite => 0x0708,
            Event::IndexReserve => 0x0801,
            Event::IndexOccurrenceKey => 0x0802,
            Event::IndexKeyWrite => 0x0803,
            Event::PoolTableReserve => 0x0901,
            Event::PoolProbe => 0x0902,
            Event::PoolHitCompare => 0x0903,
            Event::PoolInsertWrite => 0x0904,
            Event::PoolAdmitReserve => 0x0905,
            Event::PoolAdmitCopy => 0x0906,
            Event::PoolAdmitHash => 0x0907,
            Event::CheckerVerifyHash => 0x0A01,
            Event::CheckerDigestCompare => 0x0A02,
            Event::CheckerRegionReserve => 0x0A03,
            Event::CheckerRegionWrite => 0x0A04,
            Event::CheckerRead => 0x0A05,
            Event::CheckerShape => 0x0A06,
            Event::CheckerReread => 0x0A07,
            Event::CheckerReserve => 0x0A08,
            Event::CheckerFlagsInit => 0x0A09,
            Event::CheckerMarkWrite => 0x0A0A,
            Event::CheckerPush => 0x0A0B,
            Event::CheckerUnusedScan => 0x0A0C,
            Event::CheckerUniverseCompare => 0x0A0D,
            Event::CheckerSignatureCompare => 0x0A0E,
            Event::CheckerBytesCompare => 0x0A0F,
            Event::CheckerClaimCompare => 0x0A10,
            Event::CheckerOccurrenceKey => 0x0A11,
            Event::CheckerOccurrenceCompare => 0x0A12,
            Event::CheckerTextValidate => 0x0A13,
            Event::CheckerTemplateEnter => 0x0A14,
            Event::SourceAnchorHash => 0x0B01,
            Event::SourceAnchorCompare => 0x0B02,
            Event::SourceSelectHash => 0x0B03,
            Event::SourceParseRead => 0x0B04,
            Event::SourceTemplateHash => 0x0B05,
            Event::SourceReserve => 0x0B06,
            Event::SourceWrite => 0x0B07,
            Event::SourceNameCompare => 0x0B08,
            Event::SourceCensusCompare => 0x0B09,
            Event::SourceLineScan => 0x0B0A,
            Event::BindingReserve => 0x0C01,
            Event::BindingInit => 0x0C02,
            Event::BindingFill => 0x0C03,
            Event::ExactIndexReserve => 0x0D01,
            Event::ExactIndexWrite => 0x0D02,
            Event::ExactIndexRead => 0x0D03,
            Event::ExactIndexHash => 0x0D04,
            Event::ExactIndexCompare => 0x0D05,
            Event::ExactMapRead => 0x0D06,
            Event::ExactMapNode => 0x0D07,
            Event::ExactMapCompare => 0x0D08,
            Event::ExactMapReserve => 0x0D09,
            Event::ExactMapWrite => 0x0D0A,
            Event::ExactCandidate => 0x0D0B,
            Event::ExactAdvance => 0x0D0C,
            Event::ExactResultReserve => 0x0D0D,
            Event::ExactResultWrite => 0x0D0E,
            Event::ExactResultHash => 0x0D0F,
            Event::ExactContextHash => 0x0D10,
            Event::ExactInputRetain => 0x0D11,
            Event::ExactMemberCompare => 0x0D12,
            Event::ExactAnswerReserve => 0x0D13,
            Event::ExactAnswerWrite => 0x0D14,
            Event::ExactIndexRetain => 0x0D15,
            Event::ExactMapFootprint => 0x0D16,
            Event::ExactMapEncodeCensus => 0x0D17,
            Event::ExactMapEncodeRead => 0x0D18,
            Event::ExactPoolRead => 0x0D19,
            Event::ExactPoolRetain => 0x0D1A,
            Event::ExactTemplateProbe => 0x0D1B,
            Event::ExactTemplateCompare => 0x0D1C,
            Event::SnapshotInputRetain => 0x0E01,
            Event::SnapshotInventoryRead => 0x0E02,
            Event::SnapshotInventoryWrite => 0x0E03,
            Event::SnapshotReserve => 0x0E04,
            Event::SnapshotRead => 0x0E05,
            Event::SnapshotHash => 0x0E06,
            Event::SnapshotCompare => 0x0E07,
            Event::SnapshotSourceWrite => 0x0E08,
            Event::SnapshotPublish => 0x0E09,
            Event::SnapshotRootReserve => 0x0E0A,
            Event::SnapshotOldRetain => 0x0E0B,
            Event::SnapshotDescriptorRetain => 0x0E0C,
            Event::SnapshotStagedCensus => 0x0E0D,
            Event::SnapshotSourceCensus => 0x0E0E,
            Event::DiagnosticRead => 0x0F01,
            Event::DiagnosticWrite => 0x0F02,
            Event::DiagnosticRegistryCompare => 0x0F03,
            Event::DiagnosticCodeProbe => 0x0F04,
            Event::DiagnosticValidate => 0x0F05,
            Event::G3InputCustody => 0x4001,
            Event::G3InputScan => 0x4002,
            Event::G3InputToken => 0x4003,
            Event::G3InputTableReserve => 0x4004,
            Event::G3InputRecordWrite => 0x4005,
            Event::G3InputNameProbe => 0x4006,
            Event::G3InputNameCompare => 0x4007,
            Event::G3InputTextCopy => 0x4008,
            Event::G3InputShape => 0x4009,
            Event::G3CensusRecordVisit => 0x4101,
            Event::G3CensusEdgeVisit => 0x4102,
            Event::G3CensusResolve => 0x4103,
            Event::G3CensusReserve => 0x4104,
            Event::G3CensusWrite => 0x4105,
            Event::G3CensusProbe => 0x4106,
            Event::G3CensusRow => 0x4107,
            Event::G3CensusCompare => 0x4108,
            Event::G3ReduceTermVisit => 0x4201,
            Event::G3ReduceDeclLookup => 0x4202,
            Event::G3ReduceUniverseVisit => 0x4203,
            Event::G3ReduceEnvLookup => 0x4204,
            Event::G3ReduceDelta => 0x4205,
            Event::G3ReduceBeta => 0x4206,
            Event::G3ReduceZeta => 0x4207,
            Event::G3ReduceIota => 0x4208,
            Event::G3ReduceNodeReserve => 0x4209,
            Event::G3ReduceNodeWrite => 0x420A,
            Event::G3ReduceActiveCheck => 0x420B,
            Event::G3ReduceShape => 0x420C,
            Event::G3MemoKeySize => 0x4301,
            Event::G3MemoKeyReserve => 0x4302,
            Event::G3MemoKeyWrite => 0x4303,
            Event::G3MemoProbe => 0x4304,
            Event::G3MemoCompare => 0x4305,
            Event::G3MemoRetain => 0x4306,
            Event::G3TranslateTelescope => 0x4401,
            Event::G3TranslateFieldCheck => 0x4402,
            Event::G3TranslateHelperCheck => 0x4403,
            Event::G3TranslateLawBinder => 0x4404,
            Event::G3TranslateTerm => 0x4405,
            Event::G3TranslateReserve => 0x4406,
            Event::G3TranslateWrite => 0x4407,
            Event::G3ReplaySelect => 0x4501,
            Event::G3ReplayRowRead => 0x4502,
            Event::G3ReplayInventory => 0x4503,
            Event::G3ReplayCompare => 0x4504,
            Event::G3ReplayWrite => 0x4505,
            Event::G3ReceiptSize => 0x4601,
            Event::G3ReceiptReserve => 0x4602,
            Event::G3ReceiptEncode => 0x4603,
            Event::G3ReceiptBinding => 0x4604,
            Event::G3ReceiptHash => 0x4605,
            Event::G3ReceiptObserve => 0x4606,
            Event::G3ReceiptHandoff => 0x4607,
            Event::PaManifestRead => 0x4701,
            Event::PaManifestValidate => 0x4702,
            Event::PaManifestWrite => 0x4703,
            Event::PaRawRetain => 0x4704,
            Event::PaRecordIndexReserve => 0x4705,
            Event::PaRecordIndexRead => 0x4706,
            Event::PaRecordIndexWrite => 0x4707,
            Event::PaCensusRead => 0x4708,
            Event::PaCensusWrite => 0x4709,
            Event::PaPackageRead => 0x470a,
            Event::PaPackageWrite => 0x470b,
            Event::PaPackageCompare => 0x470c,
            Event::PaQueryRead => 0x470d,
            Event::PaQueryWrite => 0x470e,
            Event::PaSessionBorrow => 0x470f,
            Event::PaNameRead => 0x4710,
        }
    }

    pub const fn stage(self) -> Stage {
        match self {
            Event::OpenRecord => Stage::Open,
            Event::HeaderRead => Stage::Header,
            Event::MagicProbe => Stage::Header,
            Event::DecodeRead => Stage::Decode,
            Event::DecodeShape => Stage::Decode,
            Event::DecodeReserve => Stage::Decode,
            Event::DecodePush => Stage::Decode,
            Event::DecodeBoxWrite => Stage::Decode,
            Event::DecodeTextValidate => Stage::Decode,
            Event::DecodeTextCopy => Stage::Decode,
            Event::EncodeSizeNode => Stage::Encode,
            Event::EncodeReserve => Stage::Encode,
            Event::EncodeWrite => Stage::Encode,
            Event::HashWorkspace => Stage::Hash,
            Event::TemplateParameterCount => Stage::Template,
            Event::TemplateFlagsReserve => Stage::Template,
            Event::TemplateFlagsInit => Stage::Template,
            Event::TemplateUniverseNode => Stage::Template,
            Event::TemplateSignature => Stage::Template,
            Event::TemplateVariables => Stage::Template,
            Event::TemplateTermNode => Stage::Template,
            Event::TemplateUnusedScan => Stage::Template,
            Event::FormationReserve => Stage::Formation,
            Event::FormationPush => Stage::Formation,
            Event::FormationActualNode => Stage::Formation,
            Event::FormationBindingCount => Stage::Formation,
            Event::FormationSlotRange => Stage::Formation,
            Event::FormationUniverseCompare => Stage::Formation,
            Event::FormationSignatureCompare => Stage::Formation,
            Event::FormationLawSortWrite => Stage::Formation,
            Event::IndexReserve => Stage::Index,
            Event::IndexOccurrenceKey => Stage::Index,
            Event::IndexKeyWrite => Stage::Index,
            Event::PoolTableReserve => Stage::Pool,
            Event::PoolProbe => Stage::Pool,
            Event::PoolHitCompare => Stage::Pool,
            Event::PoolInsertWrite => Stage::Pool,
            Event::PoolAdmitReserve => Stage::Pool,
            Event::PoolAdmitCopy => Stage::Pool,
            Event::PoolAdmitHash => Stage::Pool,
            Event::CheckerVerifyHash => Stage::Reconstruct,
            Event::CheckerDigestCompare => Stage::Reconstruct,
            Event::CheckerRegionReserve => Stage::Reconstruct,
            Event::CheckerRegionWrite => Stage::Reconstruct,
            Event::CheckerRead => Stage::Reconstruct,
            Event::CheckerShape => Stage::Reconstruct,
            Event::CheckerReread => Stage::Reconstruct,
            Event::CheckerReserve => Stage::Reconstruct,
            Event::CheckerFlagsInit => Stage::Reconstruct,
            Event::CheckerMarkWrite => Stage::Reconstruct,
            Event::CheckerPush => Stage::Reconstruct,
            Event::CheckerUnusedScan => Stage::Reconstruct,
            Event::CheckerUniverseCompare => Stage::Reconstruct,
            Event::CheckerSignatureCompare => Stage::Reconstruct,
            Event::CheckerBytesCompare => Stage::Reconstruct,
            Event::CheckerClaimCompare => Stage::Reconstruct,
            Event::CheckerOccurrenceKey => Stage::Reconstruct,
            Event::CheckerOccurrenceCompare => Stage::Reconstruct,
            Event::CheckerTextValidate => Stage::Reconstruct,
            Event::CheckerTemplateEnter => Stage::Reconstruct,
            Event::SourceAnchorHash => Stage::Source,
            Event::SourceAnchorCompare => Stage::Source,
            Event::SourceSelectHash => Stage::Source,
            Event::SourceParseRead => Stage::Source,
            Event::SourceTemplateHash => Stage::Source,
            Event::SourceReserve => Stage::Source,
            Event::SourceWrite => Stage::Source,
            Event::SourceNameCompare => Stage::Source,
            Event::SourceCensusCompare => Stage::Source,
            Event::SourceLineScan => Stage::Source,
            Event::BindingReserve => Stage::Binding,
            Event::BindingInit => Stage::Binding,
            Event::BindingFill => Stage::Binding,
            Event::ExactIndexReserve => Stage::Exact,
            Event::ExactIndexWrite => Stage::Exact,
            Event::ExactIndexRead => Stage::Exact,
            Event::ExactIndexHash => Stage::Exact,
            Event::ExactIndexCompare => Stage::Exact,
            Event::ExactMapRead => Stage::Exact,
            Event::ExactMapNode => Stage::Exact,
            Event::ExactMapCompare => Stage::Exact,
            Event::ExactMapReserve => Stage::Exact,
            Event::ExactMapWrite => Stage::Exact,
            Event::ExactCandidate => Stage::Exact,
            Event::ExactAdvance => Stage::Exact,
            Event::ExactResultReserve => Stage::Exact,
            Event::ExactResultWrite => Stage::Exact,
            Event::ExactResultHash => Stage::Exact,
            Event::ExactContextHash => Stage::Exact,
            Event::ExactInputRetain => Stage::Exact,
            Event::ExactMemberCompare => Stage::Exact,
            Event::ExactAnswerReserve => Stage::Exact,
            Event::ExactAnswerWrite => Stage::Exact,
            Event::ExactIndexRetain => Stage::Exact,
            Event::ExactMapFootprint => Stage::Exact,
            Event::ExactMapEncodeCensus => Stage::Exact,
            Event::ExactMapEncodeRead => Stage::Exact,
            Event::ExactPoolRead => Stage::Exact,
            Event::ExactPoolRetain => Stage::Exact,
            Event::ExactTemplateProbe => Stage::Exact,
            Event::ExactTemplateCompare => Stage::Exact,
            Event::SnapshotInputRetain => Stage::Snapshot,
            Event::SnapshotInventoryRead => Stage::Snapshot,
            Event::SnapshotInventoryWrite => Stage::Snapshot,
            Event::SnapshotReserve => Stage::Snapshot,
            Event::SnapshotRead => Stage::Snapshot,
            Event::SnapshotHash => Stage::Snapshot,
            Event::SnapshotCompare => Stage::Snapshot,
            Event::SnapshotSourceWrite => Stage::Snapshot,
            Event::SnapshotPublish => Stage::Snapshot,
            Event::SnapshotRootReserve => Stage::Snapshot,
            Event::SnapshotOldRetain => Stage::Snapshot,
            Event::SnapshotDescriptorRetain => Stage::Snapshot,
            Event::SnapshotStagedCensus => Stage::Snapshot,
            Event::SnapshotSourceCensus => Stage::Snapshot,
            Event::DiagnosticRead => Stage::Diagnostic,
            Event::DiagnosticWrite => Stage::Diagnostic,
            Event::DiagnosticRegistryCompare => Stage::Diagnostic,
            Event::DiagnosticCodeProbe => Stage::Diagnostic,
            Event::DiagnosticValidate => Stage::Diagnostic,
            Event::G3InputCustody => Stage::G3Input,
            Event::G3InputScan => Stage::G3Input,
            Event::G3InputToken => Stage::G3Input,
            Event::G3InputTableReserve => Stage::G3Input,
            Event::G3InputRecordWrite => Stage::G3Input,
            Event::G3InputNameProbe => Stage::G3Input,
            Event::G3InputNameCompare => Stage::G3Input,
            Event::G3InputTextCopy => Stage::G3Input,
            Event::G3InputShape => Stage::G3Input,
            Event::G3CensusRecordVisit => Stage::G3Census,
            Event::G3CensusEdgeVisit => Stage::G3Census,
            Event::G3CensusResolve => Stage::G3Census,
            Event::G3CensusReserve => Stage::G3Census,
            Event::G3CensusWrite => Stage::G3Census,
            Event::G3CensusProbe => Stage::G3Census,
            Event::G3CensusRow => Stage::G3Census,
            Event::G3CensusCompare => Stage::G3Census,
            Event::G3ReduceTermVisit => Stage::G3Reduce,
            Event::G3ReduceDeclLookup => Stage::G3Reduce,
            Event::G3ReduceUniverseVisit => Stage::G3Reduce,
            Event::G3ReduceEnvLookup => Stage::G3Reduce,
            Event::G3ReduceDelta => Stage::G3Reduce,
            Event::G3ReduceBeta => Stage::G3Reduce,
            Event::G3ReduceZeta => Stage::G3Reduce,
            Event::G3ReduceIota => Stage::G3Reduce,
            Event::G3ReduceNodeReserve => Stage::G3Reduce,
            Event::G3ReduceNodeWrite => Stage::G3Reduce,
            Event::G3ReduceActiveCheck => Stage::G3Reduce,
            Event::G3ReduceShape => Stage::G3Reduce,
            Event::G3MemoKeySize => Stage::G3Memo,
            Event::G3MemoKeyReserve => Stage::G3Memo,
            Event::G3MemoKeyWrite => Stage::G3Memo,
            Event::G3MemoProbe => Stage::G3Memo,
            Event::G3MemoCompare => Stage::G3Memo,
            Event::G3MemoRetain => Stage::G3Memo,
            Event::G3TranslateTelescope => Stage::G3Translate,
            Event::G3TranslateFieldCheck => Stage::G3Translate,
            Event::G3TranslateHelperCheck => Stage::G3Translate,
            Event::G3TranslateLawBinder => Stage::G3Translate,
            Event::G3TranslateTerm => Stage::G3Translate,
            Event::G3TranslateReserve => Stage::G3Translate,
            Event::G3TranslateWrite => Stage::G3Translate,
            Event::G3ReplaySelect => Stage::G3Replay,
            Event::G3ReplayRowRead => Stage::G3Replay,
            Event::G3ReplayInventory => Stage::G3Replay,
            Event::G3ReplayCompare => Stage::G3Replay,
            Event::G3ReplayWrite => Stage::G3Replay,
            Event::G3ReceiptSize => Stage::G3Receipt,
            Event::G3ReceiptReserve => Stage::G3Receipt,
            Event::G3ReceiptEncode => Stage::G3Receipt,
            Event::G3ReceiptBinding => Stage::G3Receipt,
            Event::G3ReceiptHash => Stage::G3Receipt,
            Event::G3ReceiptObserve => Stage::G3Receipt,
            Event::G3ReceiptHandoff => Stage::G3Receipt,
            Event::PaManifestRead => Stage::PaPackage,
            Event::PaManifestValidate => Stage::PaPackage,
            Event::PaManifestWrite => Stage::PaPackage,
            Event::PaRawRetain => Stage::PaPackage,
            Event::PaRecordIndexReserve => Stage::PaPackage,
            Event::PaRecordIndexRead => Stage::PaPackage,
            Event::PaRecordIndexWrite => Stage::PaPackage,
            Event::PaCensusRead => Stage::PaPackage,
            Event::PaCensusWrite => Stage::PaPackage,
            Event::PaPackageRead => Stage::PaPackage,
            Event::PaPackageWrite => Stage::PaPackage,
            Event::PaPackageCompare => Stage::PaPackage,
            Event::PaQueryRead => Stage::PaPackage,
            Event::PaQueryWrite => Stage::PaPackage,
            Event::PaSessionBorrow => Stage::PaPackage,
            Event::PaNameRead => Stage::PaPackage,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Event::OpenRecord => "OpenRecord",
            Event::HeaderRead => "HeaderRead",
            Event::MagicProbe => "MagicProbe",
            Event::DecodeRead => "DecodeRead",
            Event::DecodeShape => "DecodeShape",
            Event::DecodeReserve => "DecodeReserve",
            Event::DecodePush => "DecodePush",
            Event::DecodeBoxWrite => "DecodeBoxWrite",
            Event::DecodeTextValidate => "DecodeTextValidate",
            Event::DecodeTextCopy => "DecodeTextCopy",
            Event::EncodeSizeNode => "EncodeSizeNode",
            Event::EncodeReserve => "EncodeReserve",
            Event::EncodeWrite => "EncodeWrite",
            Event::HashWorkspace => "HashWorkspace",
            Event::TemplateParameterCount => "TemplateParameterCount",
            Event::TemplateFlagsReserve => "TemplateFlagsReserve",
            Event::TemplateFlagsInit => "TemplateFlagsInit",
            Event::TemplateUniverseNode => "TemplateUniverseNode",
            Event::TemplateSignature => "TemplateSignature",
            Event::TemplateVariables => "TemplateVariables",
            Event::TemplateTermNode => "TemplateTermNode",
            Event::TemplateUnusedScan => "TemplateUnusedScan",
            Event::FormationReserve => "FormationReserve",
            Event::FormationPush => "FormationPush",
            Event::FormationActualNode => "FormationActualNode",
            Event::FormationBindingCount => "FormationBindingCount",
            Event::FormationSlotRange => "FormationSlotRange",
            Event::FormationUniverseCompare => "FormationUniverseCompare",
            Event::FormationSignatureCompare => "FormationSignatureCompare",
            Event::FormationLawSortWrite => "FormationLawSortWrite",
            Event::IndexReserve => "IndexReserve",
            Event::IndexOccurrenceKey => "IndexOccurrenceKey",
            Event::IndexKeyWrite => "IndexKeyWrite",
            Event::PoolTableReserve => "PoolTableReserve",
            Event::PoolProbe => "PoolProbe",
            Event::PoolHitCompare => "PoolHitCompare",
            Event::PoolInsertWrite => "PoolInsertWrite",
            Event::PoolAdmitReserve => "PoolAdmitReserve",
            Event::PoolAdmitCopy => "PoolAdmitCopy",
            Event::PoolAdmitHash => "PoolAdmitHash",
            Event::CheckerVerifyHash => "CheckerVerifyHash",
            Event::CheckerDigestCompare => "CheckerDigestCompare",
            Event::CheckerRegionReserve => "CheckerRegionReserve",
            Event::CheckerRegionWrite => "CheckerRegionWrite",
            Event::CheckerRead => "CheckerRead",
            Event::CheckerShape => "CheckerShape",
            Event::CheckerReread => "CheckerReread",
            Event::CheckerReserve => "CheckerReserve",
            Event::CheckerFlagsInit => "CheckerFlagsInit",
            Event::CheckerMarkWrite => "CheckerMarkWrite",
            Event::CheckerPush => "CheckerPush",
            Event::CheckerUnusedScan => "CheckerUnusedScan",
            Event::CheckerUniverseCompare => "CheckerUniverseCompare",
            Event::CheckerSignatureCompare => "CheckerSignatureCompare",
            Event::CheckerBytesCompare => "CheckerBytesCompare",
            Event::CheckerClaimCompare => "CheckerClaimCompare",
            Event::CheckerOccurrenceKey => "CheckerOccurrenceKey",
            Event::CheckerOccurrenceCompare => "CheckerOccurrenceCompare",
            Event::CheckerTextValidate => "CheckerTextValidate",
            Event::CheckerTemplateEnter => "CheckerTemplateEnter",
            Event::SourceAnchorHash => "SourceAnchorHash",
            Event::SourceAnchorCompare => "SourceAnchorCompare",
            Event::SourceSelectHash => "SourceSelectHash",
            Event::SourceParseRead => "SourceParseRead",
            Event::SourceTemplateHash => "SourceTemplateHash",
            Event::SourceReserve => "SourceReserve",
            Event::SourceWrite => "SourceWrite",
            Event::SourceNameCompare => "SourceNameCompare",
            Event::SourceCensusCompare => "SourceCensusCompare",
            Event::SourceLineScan => "SourceLineScan",
            Event::BindingReserve => "BindingReserve",
            Event::BindingInit => "BindingInit",
            Event::BindingFill => "BindingFill",
            Event::ExactIndexReserve => "ExactIndexReserve",
            Event::ExactIndexWrite => "ExactIndexWrite",
            Event::ExactIndexRead => "ExactIndexRead",
            Event::ExactIndexHash => "ExactIndexHash",
            Event::ExactIndexCompare => "ExactIndexCompare",
            Event::ExactMapRead => "ExactMapRead",
            Event::ExactMapNode => "ExactMapNode",
            Event::ExactMapCompare => "ExactMapCompare",
            Event::ExactMapReserve => "ExactMapReserve",
            Event::ExactMapWrite => "ExactMapWrite",
            Event::ExactCandidate => "ExactCandidate",
            Event::ExactAdvance => "ExactAdvance",
            Event::ExactResultReserve => "ExactResultReserve",
            Event::ExactResultWrite => "ExactResultWrite",
            Event::ExactResultHash => "ExactResultHash",
            Event::ExactContextHash => "ExactContextHash",
            Event::ExactInputRetain => "ExactInputRetain",
            Event::ExactMemberCompare => "ExactMemberCompare",
            Event::ExactAnswerReserve => "ExactAnswerReserve",
            Event::ExactAnswerWrite => "ExactAnswerWrite",
            Event::ExactIndexRetain => "ExactIndexRetain",
            Event::ExactMapFootprint => "ExactMapFootprint",
            Event::ExactMapEncodeCensus => "ExactMapEncodeCensus",
            Event::ExactMapEncodeRead => "ExactMapEncodeRead",
            Event::ExactPoolRead => "ExactPoolRead",
            Event::ExactPoolRetain => "ExactPoolRetain",
            Event::ExactTemplateProbe => "ExactTemplateProbe",
            Event::ExactTemplateCompare => "ExactTemplateCompare",
            Event::SnapshotInputRetain => "SnapshotInputRetain",
            Event::SnapshotInventoryRead => "SnapshotInventoryRead",
            Event::SnapshotInventoryWrite => "SnapshotInventoryWrite",
            Event::SnapshotReserve => "SnapshotReserve",
            Event::SnapshotRead => "SnapshotRead",
            Event::SnapshotHash => "SnapshotHash",
            Event::SnapshotCompare => "SnapshotCompare",
            Event::SnapshotSourceWrite => "SnapshotSourceWrite",
            Event::SnapshotPublish => "SnapshotPublish",
            Event::SnapshotRootReserve => "SnapshotRootReserve",
            Event::SnapshotOldRetain => "SnapshotOldRetain",
            Event::SnapshotDescriptorRetain => "SnapshotDescriptorRetain",
            Event::SnapshotStagedCensus => "SnapshotStagedCensus",
            Event::SnapshotSourceCensus => "SnapshotSourceCensus",
            Event::DiagnosticRead => "DiagnosticRead",
            Event::DiagnosticWrite => "DiagnosticWrite",
            Event::DiagnosticRegistryCompare => "DiagnosticRegistryCompare",
            Event::DiagnosticCodeProbe => "DiagnosticCodeProbe",
            Event::DiagnosticValidate => "DiagnosticValidate",
            Event::G3InputCustody => "G3InputCustody",
            Event::G3InputScan => "G3InputScan",
            Event::G3InputToken => "G3InputToken",
            Event::G3InputTableReserve => "G3InputTableReserve",
            Event::G3InputRecordWrite => "G3InputRecordWrite",
            Event::G3InputNameProbe => "G3InputNameProbe",
            Event::G3InputNameCompare => "G3InputNameCompare",
            Event::G3InputTextCopy => "G3InputTextCopy",
            Event::G3InputShape => "G3InputShape",
            Event::G3CensusRecordVisit => "G3CensusRecordVisit",
            Event::G3CensusEdgeVisit => "G3CensusEdgeVisit",
            Event::G3CensusResolve => "G3CensusResolve",
            Event::G3CensusReserve => "G3CensusReserve",
            Event::G3CensusWrite => "G3CensusWrite",
            Event::G3CensusProbe => "G3CensusProbe",
            Event::G3CensusRow => "G3CensusRow",
            Event::G3CensusCompare => "G3CensusCompare",
            Event::G3ReduceTermVisit => "G3ReduceTermVisit",
            Event::G3ReduceDeclLookup => "G3ReduceDeclLookup",
            Event::G3ReduceUniverseVisit => "G3ReduceUniverseVisit",
            Event::G3ReduceEnvLookup => "G3ReduceEnvLookup",
            Event::G3ReduceDelta => "G3ReduceDelta",
            Event::G3ReduceBeta => "G3ReduceBeta",
            Event::G3ReduceZeta => "G3ReduceZeta",
            Event::G3ReduceIota => "G3ReduceIota",
            Event::G3ReduceNodeReserve => "G3ReduceNodeReserve",
            Event::G3ReduceNodeWrite => "G3ReduceNodeWrite",
            Event::G3ReduceActiveCheck => "G3ReduceActiveCheck",
            Event::G3ReduceShape => "G3ReduceShape",
            Event::G3MemoKeySize => "G3MemoKeySize",
            Event::G3MemoKeyReserve => "G3MemoKeyReserve",
            Event::G3MemoKeyWrite => "G3MemoKeyWrite",
            Event::G3MemoProbe => "G3MemoProbe",
            Event::G3MemoCompare => "G3MemoCompare",
            Event::G3MemoRetain => "G3MemoRetain",
            Event::G3TranslateTelescope => "G3TranslateTelescope",
            Event::G3TranslateFieldCheck => "G3TranslateFieldCheck",
            Event::G3TranslateHelperCheck => "G3TranslateHelperCheck",
            Event::G3TranslateLawBinder => "G3TranslateLawBinder",
            Event::G3TranslateTerm => "G3TranslateTerm",
            Event::G3TranslateReserve => "G3TranslateReserve",
            Event::G3TranslateWrite => "G3TranslateWrite",
            Event::G3ReplaySelect => "G3ReplaySelect",
            Event::G3ReplayRowRead => "G3ReplayRowRead",
            Event::G3ReplayInventory => "G3ReplayInventory",
            Event::G3ReplayCompare => "G3ReplayCompare",
            Event::G3ReplayWrite => "G3ReplayWrite",
            Event::G3ReceiptSize => "G3ReceiptSize",
            Event::G3ReceiptReserve => "G3ReceiptReserve",
            Event::G3ReceiptEncode => "G3ReceiptEncode",
            Event::G3ReceiptBinding => "G3ReceiptBinding",
            Event::G3ReceiptHash => "G3ReceiptHash",
            Event::G3ReceiptObserve => "G3ReceiptObserve",
            Event::G3ReceiptHandoff => "G3ReceiptHandoff",
            Event::PaManifestRead => "PaManifestRead",
            Event::PaManifestValidate => "PaManifestValidate",
            Event::PaManifestWrite => "PaManifestWrite",
            Event::PaRawRetain => "PaRawRetain",
            Event::PaRecordIndexReserve => "PaRecordIndexReserve",
            Event::PaRecordIndexRead => "PaRecordIndexRead",
            Event::PaRecordIndexWrite => "PaRecordIndexWrite",
            Event::PaCensusRead => "PaCensusRead",
            Event::PaCensusWrite => "PaCensusWrite",
            Event::PaPackageRead => "PaPackageRead",
            Event::PaPackageWrite => "PaPackageWrite",
            Event::PaPackageCompare => "PaPackageCompare",
            Event::PaQueryRead => "PaQueryRead",
            Event::PaQueryWrite => "PaQueryWrite",
            Event::PaSessionBorrow => "PaSessionBorrow",
            Event::PaNameRead => "PaNameRead",
        }
    }
}

/// SHA-256 of the canonical registry bytes (see `registry_bytes_len` and the R12 registry test).
pub const EVENT_REGISTRY_ID: [u8; 32] = [
    0x3b, 0x92, 0xbf, 0x4c, 0xa9, 0xa6, 0x4d, 0xba, 0x1b, 0x05, 0x51, 0x21, 0x58, 0xea, 0x8b, 0x25,
    0x7e, 0x6a, 0x07, 0x85, 0x64, 0xd3, 0x09, 0xb0, 0x01, 0x4d, 0x31, 0x3f, 0x8c, 0x87, 0xee, 0x99,
];

/// The canonical registry bytes whose SHA-256 is `EVENT_REGISTRY_ID`: a fixed prefix, then for each
/// event in code order `U16 code || U16 stage || U64 name length || name`.
pub const EVENT_REGISTRY_PREFIX: &[u8] = b"MG-COMP-1/PA-package-event-registry/4\n";

/// Preserved generation 3: exact historical G3 replay/receipt event bytes.
pub const G3_REPLAY_EVENT_REGISTRY_ID: [u8; 32] = [
    0x2e, 0x7d, 0xc8, 0xc3, 0xea, 0x82, 0x87, 0x93, 0x8c, 0x5e, 0xf4, 0x0c, 0xa2, 0xb7, 0x42, 0x41,
    0x7e, 0xef, 0x2c, 0x46, 0x31, 0x71, 0xcd, 0x23, 0xe9, 0xe2, 0xdb, 0xaa, 0x4d, 0xdb, 0x56, 0x8d,
];

pub const G3_REPLAY_EVENT_REGISTRY_PREFIX: &[u8] = b"MG-COMP-1/G3-E-content-event-registry/3\n";

/// The preserved generation-2 registry (the G3 reducer and translation): SHA-256 of
/// `G3_EXTRACT_EVENT_REGISTRY_PREFIX` and the same rows for exactly the events of generations 0 to 2.
pub const G3_EXTRACT_EVENT_REGISTRY_ID: [u8; 32] = [
    0x3e, 0xc5, 0x41, 0x60, 0x4d, 0x67, 0x67, 0xe9, 0x93, 0x37, 0x8a, 0x9f, 0x7c, 0x72, 0x87, 0xc5,
    0xc4, 0x06, 0xc1, 0x2e, 0x50, 0x53, 0x78, 0x21, 0xfe, 0xc8, 0x61, 0xd1, 0x02, 0x91, 0x17, 0x9a,
];

pub const G3_EXTRACT_EVENT_REGISTRY_PREFIX: &[u8] = b"MG-COMP-1/G3-E-content-event-registry/2\n";

/// The preserved generation-1 registry (the G3 entrance and census): SHA-256 of
/// `G3_INPUT_EVENT_REGISTRY_PREFIX` and the same rows for exactly the events of generation 0 and 1.
pub const G3_INPUT_EVENT_REGISTRY_ID: [u8; 32] = [
    0xd8, 0x17, 0xb6, 0x71, 0xfe, 0x56, 0x59, 0xe1, 0xe0, 0x61, 0x96, 0xb0, 0x1a, 0xcf, 0x39, 0x97,
    0x83, 0x33, 0x67, 0xf1, 0x9f, 0xe2, 0x72, 0x7e, 0xeb, 0xd6, 0xd0, 0xe9, 0x7c, 0x98, 0x8b, 0x11,
];

pub const G3_INPUT_EVENT_REGISTRY_PREFIX: &[u8] = b"MG-COMP-1/G3-E-content-event-registry/1\n";

/// The preserved B1b registry identity: SHA-256 of `B1B_EVENT_REGISTRY_PREFIX` and the same rows for
/// exactly the events below the G3 stages, whose codes and names are unchanged.
pub const B1B_EVENT_REGISTRY_ID: [u8; 32] = [
    0x64, 0xde, 0x79, 0x97, 0x05, 0x65, 0x0a, 0x1c, 0x0b, 0xe9, 0x23, 0x28, 0x6c, 0x44, 0xc5, 0x4c,
    0x59, 0x86, 0x18, 0xb0, 0x6f, 0xfc, 0x1f, 0xe4, 0x89, 0x28, 0xd5, 0xbc, 0x98, 0x3b, 0xcf, 0x59,
];

pub const B1B_EVENT_REGISTRY_PREFIX: &[u8] = b"MG-COMP-1/B1b-event-registry/1\n";

impl Event {
    /// Resolves a recorded code through a named registry. This build's registry resolves every
    /// listed code. A preserved registry (B1b, generation 0; the G3 entrance, generation 1; the G3
    /// reducer/translation, generation 2; replay/receipt, generation 3) resolves only its generations, so an
    /// old diagnostic keeps its meaning and a later code under it is unknown. Every other registry
    /// identity, or a code the named registry does not list, is not an attributed refusal.
    pub fn resolve(code: u16, registry: &[u8; 32]) -> Result<Event, CompositionError> {
        let generation = if *registry == EVENT_REGISTRY_ID {
            4
        } else if *registry == G3_REPLAY_EVENT_REGISTRY_ID {
            3
        } else if *registry == G3_EXTRACT_EVENT_REGISTRY_ID {
            2
        } else if *registry == G3_INPUT_EVENT_REGISTRY_ID {
            1
        } else if *registry == B1B_EVENT_REGISTRY_ID {
            0
        } else {
            return Err(CompositionError::EventRegistryMismatch);
        };
        Event::ALL
            .iter()
            .copied()
            .find(|event| event.code() == code && event.stage().generation() <= generation)
            .ok_or(CompositionError::UnknownEventCode { code })
    }
}

/// The request's finite budget: eight counters, then six shape bounds (WIRE_FORMAT section 5 order).
/// Every field is finite; zero forbids its operation. There is no default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub work: u64,
    pub read: u64,
    pub compare: u64,
    pub output: u64,
    pub hashed: u64,
    pub allowance: u64,
    pub live: u64,
    pub candidates: u64,
    pub max_depth: u32,
    pub max_term_nodes: u32,
    pub max_proof_nodes: u32,
    pub max_search_states: u32,
    pub max_counter_carrier: u32,
    pub max_counter_candidates: u32,
}

impl Limits {
    fn counter(&self, index: usize) -> u64 {
        match index {
            0 => self.work,
            1 => self.read,
            2 => self.compare,
            3 => self.output,
            4 => self.hashed,
            5 => self.allowance,
            6 => self.live,
            _ => self.candidates,
        }
    }

    fn shape(&self, bound: CounterId) -> u64 {
        let ceiling = match bound {
            CounterId::Depth => self.max_depth,
            CounterId::TermNodes => self.max_term_nodes,
            CounterId::ProofNodes => self.max_proof_nodes,
            CounterId::SearchStates => self.max_search_states,
            CounterId::CounterCarrier => self.max_counter_carrier,
            CounterId::CounterCandidates => self.max_counter_candidates,
            _ => 0,
        };
        u64::from(ceiling)
    }
}

/// The complete debit of one event. `live` is the increase of simultaneously live bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Debit {
    pub work: u64,
    pub read: u64,
    pub compare: u64,
    pub output: u64,
    pub hashed: u64,
    pub allowance: u64,
    pub live: u64,
    pub candidates: u64,
}

impl Debit {
    pub const NONE: Debit = Debit {
        work: 0,
        read: 0,
        compare: 0,
        output: 0,
        hashed: 0,
        allowance: 0,
        live: 0,
        candidates: 0,
    };

    pub const fn work(units: u64) -> Debit {
        Debit {
            work: units,
            ..Debit::NONE
        }
    }

    fn amounts(&self) -> [u64; 8] {
        [
            self.work,
            self.read,
            self.compare,
            self.output,
            self.hashed,
            self.allowance,
            self.live,
            self.candidates,
        ]
    }
}

/// Size of the fixed refusal record.
pub const REFUSAL_BYTES: usize = 27;

/// The first denied event, stored as its 27-byte diagnostic envelope. For a counter, `accepted` is the
/// amount already spent; for a shape bound it is zero and `denied` is the size the event reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    envelope: [u8; REFUSAL_BYTES],
}

impl Refusal {
    pub(crate) fn from_checked_envelope(envelope: [u8; REFUSAL_BYTES]) -> Refusal {
        Refusal { envelope }
    }

    fn new(event: Event, counter: u8, accepted: u64, denied: u64, ceiling: u64) -> Refusal {
        let mut envelope = [0_u8; REFUSAL_BYTES];
        envelope[0] = counter;
        envelope[1..9].copy_from_slice(&accepted.to_le_bytes());
        envelope[9..17].copy_from_slice(&denied.to_le_bytes());
        envelope[17..25].copy_from_slice(&ceiling.to_le_bytes());
        envelope[25..27].copy_from_slice(&event.code().to_le_bytes());
        Refusal { envelope }
    }

    pub fn counter(&self) -> u8 {
        self.envelope[0]
    }

    pub fn accepted(&self) -> u64 {
        le_u64(&self.envelope[1..9])
    }

    pub fn denied(&self) -> u64 {
        le_u64(&self.envelope[9..17])
    }

    pub fn ceiling(&self) -> u64 {
        le_u64(&self.envelope[17..25])
    }

    /// The raw registered event code (the final U16 of the envelope).
    pub fn event_code(&self) -> u16 {
        u16::from_le_bytes([self.envelope[25], self.envelope[26]])
    }

    /// The `(stage, operation)` event, resolved through the named registry.
    pub fn event(&self, registry: &[u8; 32]) -> Result<Event, CompositionError> {
        Event::resolve(self.event_code(), registry)
    }

    pub fn envelope(&self) -> &[u8; REFUSAL_BYTES] {
        &self.envelope
    }
}

fn le_u64(bytes: &[u8]) -> u64 {
    let mut value = [0_u8; 8];
    value.copy_from_slice(bytes);
    u64::from_le_bytes(value)
}

/// One aggregate account. `spent` holds cumulative W, R, C, O, H, A and Q, and the current live L.
#[derive(Debug)]
pub struct Account {
    limits: Limits,
    spent: [u64; 8],
    live_peak: u64,
    refusal: Option<Refusal>,
}

#[cfg(test)]
thread_local! { static CUT_AT:std::cell::Cell<Option<(Event,CounterId,u64)>>=const {std::cell::Cell::new(None)}; }
#[cfg(test)]
pub(crate) fn cut_at(event: Event, counter: CounterId, remaining: u64) {
    CUT_AT.with(|v| v.set(Some((event, counter, remaining))));
}
#[cfg(test)]
pub(crate) fn clear_cut() {
    CUT_AT.with(|v| v.set(None));
}

// Fixed test-only single-event observation, no trace allocation or production state.
#[cfg(test)]
thread_local! { static WATCH_AT: std::cell::Cell<Option<(Event,u64,u64)>> = const { std::cell::Cell::new(None) }; }
#[cfg(test)]
pub(crate) fn watch_at(event: Event) {
    WATCH_AT.with(|v| v.set(Some((event, 0, 0))));
}
#[cfg(test)]
pub(crate) fn take_watch() -> Option<(u64, u64)> {
    WATCH_AT.with(|v| v.replace(None).map(|(_, n, l)| (n, l)))
}

impl Account {
    #[cfg(test)]
    pub(crate) fn restrict_candidates(&mut self, remaining: u64) {
        self.limits.candidates = self.spent[7].checked_add(remaining).expect("fixture bound");
    }
    #[cfg(test)]
    pub(crate) fn restrict_compare(&mut self, remaining: u64) {
        self.limits.compare = self.spent[2].checked_add(remaining).expect("fixture bound");
    }
    #[cfg(test)]
    pub(crate) fn restrict_output(&mut self, remaining: u64) {
        self.limits.output = self.spent[3].checked_add(remaining).expect("fixture bound");
    }

    /// Opens an account and prepays its fixed refusal record as one region of `REFUSAL_BYTES`
    /// (W 2, A 54, L 27). If even that is refused, the refusal is returned by value.
    pub fn open(limits: Limits) -> Result<Account, Refusal> {
        let mut account = Account {
            limits,
            spent: [0; 8],
            live_peak: 0,
            refusal: None,
        };
        account.reserve(Event::OpenRecord, REFUSAL_BYTES as u64)?;
        Ok(account)
    }

    pub fn limits(&self) -> &Limits {
        &self.limits
    }

    /// The registry this account's refusal codes resolve through.
    pub fn event_registry(&self) -> &'static [u8; 32] {
        &EVENT_REGISTRY_ID
    }

    /// The amount spent on a counter (live bytes for `Live`); zero for a shape bound.
    pub fn spent(&self, counter: CounterId) -> u64 {
        let index = usize::from(counter.code());
        if index < self.spent.len() {
            self.spent[index]
        } else {
            0
        }
    }

    pub fn live(&self) -> u64 {
        self.spent[LIVE]
    }

    pub fn live_peak(&self) -> u64 {
        self.live_peak
    }

    pub fn refusal(&self) -> Option<Refusal> {
        self.refusal
    }

    /// One event with no shape bound.
    pub fn charge(&mut self, event: Event, debit: Debit) -> Result<(), Refusal> {
        self.event(event, debit, &[], &[])
    }

    /// One event whose shape bounds are checked after its counters, in the order given.
    pub fn charge_shaped(
        &mut self,
        event: Event,
        debit: Debit,
        shapes: &[(CounterId, u64)],
    ) -> Result<(), Refusal> {
        self.event(event, debit, shapes, &[])
    }

    /// One event whose external bounds `(bound, reached, ceiling)` are checked after its counters,
    /// in the order given. A refused bound records accepted 0, the reached size as the denied
    /// operand, and the passed ceiling, exactly as an account shape bound does.
    pub fn charge_external(
        &mut self,
        event: Event,
        debit: Debit,
        bounds: &[(ExternalBound, u64, u64)],
    ) -> Result<(), Refusal> {
        self.event(event, debit, &[], bounds)
    }

    fn event(
        &mut self,
        event: Event,
        debit: Debit,
        shapes: &[(CounterId, u64)],
        bounds: &[(ExternalBound, u64, u64)],
    ) -> Result<(), Refusal> {
        #[cfg(test)]
        WATCH_AT.with(|v| {
            if let Some((target, n, live)) = v.get() {
                if target == event {
                    v.set(Some((
                        target,
                        n + 1,
                        if n == 0 { self.live() } else { live },
                    )));
                }
            }
        });
        #[cfg(test)]
        CUT_AT.with(|cell| {
            if let Some((target, counter, remaining)) = cell.get() {
                if event == target {
                    cell.set(None);
                    let ceiling = self.spent[usize::from(counter.code())]
                        .checked_add(remaining)
                        .expect("fixture bound");
                    match counter {
                        CounterId::Output => self.limits.output = ceiling,
                        CounterId::Live => self.limits.live = ceiling,
                        CounterId::Work => self.limits.work = ceiling,
                        CounterId::Read => self.limits.read = ceiling,
                        CounterId::Compare => self.limits.compare = ceiling,
                        _ => panic!("unsupported test cut"),
                    }
                }
            }
        });
        if let Some(refusal) = self.refusal {
            return Err(refusal);
        }
        let amounts = debit.amounts();
        let mut next = self.spent;
        for index in 0..COUNTERS.len() {
            let ceiling = self.limits.counter(index);
            match self.spent[index].checked_add(amounts[index]) {
                Some(total) if total <= ceiling => next[index] = total,
                _ => {
                    return Err(self.deny(
                        event,
                        COUNTERS[index].code(),
                        self.spent[index],
                        amounts[index],
                        ceiling,
                    ));
                }
            }
        }
        for &(bound, reached) in shapes {
            let ceiling = self.limits.shape(bound);
            if reached > ceiling {
                return Err(self.deny(event, bound.code(), 0, reached, ceiling));
            }
        }
        for &(bound, reached, ceiling) in bounds {
            if reached > ceiling {
                return Err(self.deny(event, bound.code(), 0, reached, ceiling));
            }
        }
        self.spent = next;
        self.live_peak = self.live_peak.max(next[LIVE]);
        Ok(())
    }

    fn deny(
        &mut self,
        event: Event,
        counter: u8,
        accepted: u64,
        denied: u64,
        ceiling: u64,
    ) -> Refusal {
        let refusal = Refusal::new(event, counter, accepted, denied, ceiling);
        self.refusal = Some(refusal);
        refusal
    }

    /// Prices a new region of `bytes` before it is allocated: allocation and release bookkeeping
    /// (W 2), the storage allowance `2 * bytes` (A, never refunded) and the new live amount (L).
    ///
    /// A doubled size beyond `u64::MAX` saturates. It can never be granted: an open account has
    /// already spent its prepaid record allowance, so the checked addition overflows and refuses at A.
    pub fn reserve(&mut self, event: Event, bytes: u64) -> Result<(), Refusal> {
        self.charge(
            event,
            Debit {
                work: 2,
                allowance: bytes.saturating_mul(2),
                live: bytes,
                ..Debit::NONE
            },
        )
    }

    /// Releases a region's live bytes. Its bookkeeping was prepaid by `reserve`, so release never
    /// charges and works after a refusal.
    pub fn release(&mut self, bytes: u64) {
        debug_assert!(bytes <= self.spent[LIVE], "release exceeds live bytes");
        self.spent[LIVE] = self.spent[LIVE].saturating_sub(bytes);
    }
}
