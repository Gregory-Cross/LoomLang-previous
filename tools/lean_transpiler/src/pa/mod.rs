//! SOURCE: P-A foreign retention, archive persistence and fresh query replay; no checked import.
pub mod census;
pub mod dependencies;
pub mod format;
pub mod query;
pub mod replay;
pub mod retention;
pub mod store;

use master_graph_types::composition::meter::{ExternalBound, Refusal};

/// Caller-selected bounds, persisted exactly; they are not capacity qualifications.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaLimits {
    pub manifest_bytes: u64,
    pub package_bytes: u64,
    pub members: u64,
    pub raw_bytes: u64,
    pub records: u64,
    pub index_entries: u64,
    pub census_rows: u64,
    pub name_bytes: u64,
    pub name_segments: u64,
    pub query_nodes: u64,
    pub dependency_edges: u64,
    pub query_output_bytes: u64,
    pub cache_bytes: u64,
}

impl PaLimits {
    pub fn bounds(self) -> [(ExternalBound, u64); 13] {
        use ExternalBound::*;
        [
            (PaManifestBytes, self.manifest_bytes),
            (PaPackageBytes, self.package_bytes),
            (PaMembers, self.members),
            (PaRawBytes, self.raw_bytes),
            (PaRecords, self.records),
            (PaIndexEntries, self.index_entries),
            (PaCensusRows, self.census_rows),
            (PaNameBytes, self.name_bytes),
            (PaNameSegments, self.name_segments),
            (PaQueryNodes, self.query_nodes),
            (PaDependencyEdges, self.dependency_edges),
            (PaQueryOutputBytes, self.query_output_bytes),
            (PaCacheBytes, self.cache_bytes),
        ]
    }

    fn from_values(v: [u64; 13]) -> Self {
        Self {
            manifest_bytes: v[0],
            package_bytes: v[1],
            members: v[2],
            raw_bytes: v[3],
            records: v[4],
            index_entries: v[5],
            census_rows: v[6],
            name_bytes: v[7],
            name_segments: v[8],
            query_nodes: v[9],
            dependency_edges: v[10],
            query_output_bytes: v[11],
            cache_bytes: v[12],
        }
    }
}

/// Exact captured population, not evidence that the named source was re-admitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CorpusLocator {
    pub sha256: [u8; 32],
    pub bytes: u64,
    pub declarations: u64,
}

impl CorpusLocator {
    pub const PA: Self = Self {
        sha256: [
            0xa1, 0xdc, 0x82, 0x9d, 0x04, 0x10, 0xac, 0xbd, 0x99, 0xe6, 0xbb, 0xf0, 0xfc, 0x9e,
            0x07, 0xf7, 0x97, 0x67, 0x4e, 0xeb, 0xdb, 0xc8, 0xe0, 0xff, 0xec, 0xf4, 0x54, 0x4a,
            0xc2, 0xf3, 0xce, 0xec,
        ],
        bytes: 658_119,
        declarations: 444,
    };
}

/// Recorded disposition only. None of these values is a proof or admission token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RetentionState {
    RetainedUnadmitted = 0,
    RetainedUnsupported = 1,
    ReplayRequired = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PaQueryKind {
    Declaration = 0,
    Dependencies = 1,
    Constituents = 2,
    UnsupportedFields = 3,
}

/// SOURCE: Byte offsets include the record's final LF; no pointer into a movable raw owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WireLine {
    pub start: u32,
    pub len: u32,
}

/// SOURCE: Wire declaration kinds; these tags confer no native admission or model evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum RetainedDeclarationKind {
    Axiom,
    Definition,
    Theorem,
    Opaque,
    Quotient,
    Inductive,
    Constructor,
    Recursor,
}

/// SOURCE: Name identity is the original structured-name table index, never rendered text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetainedDeclaration {
    pub name: u32,
    pub wire_line: u32,
    pub block: u32,
    pub member: u32,
    pub kind: RetainedDeclarationKind,
}

/// SOURCE: Immutable owned foreign data. Only retention::retain_pa constructs this value.
/// Storage views do not perform semantic queries; callers fund their own traversal/read operations.
#[must_use = "release the retained corpus to its owning aggregate account"]
#[derive(Debug)]
pub struct RetainedPaCorpus {
    raw: Vec<u8>,
    lines: Vec<WireLine>,
    declarations: Vec<RetainedDeclaration>,
    limits: PaLimits,
    g3_limits: crate::g3::G3Limits,
    // SOURCE: Individually granted descriptor/raw/line/declaration regions, without summed rollback.
    grants: [u64; 4],
}

impl RetainedPaCorpus {
    pub fn raw_bytes(&self) -> &[u8] {
        &self.raw
    }
    pub fn wire_lines(&self) -> &[WireLine] {
        &self.lines
    }
    pub fn declarations(&self) -> &[RetainedDeclaration] {
        &self.declarations
    }
    pub fn limits(&self) -> &PaLimits {
        &self.limits
    }
    pub fn g3_limits(&self) -> &crate::g3::G3Limits {
        &self.g3_limits
    }
    pub fn locator(&self) -> CorpusLocator {
        CorpusLocator::PA
    }
    pub fn state(&self) -> RetentionState {
        RetentionState::RetainedUnadmitted
    }
    /// SOURCE: Every element was granted within the same finite Account live counter.
    pub fn footprint(&self) -> u64 {
        self.grants.iter().sum()
    }
}

/// Bounded errors: no allocated path, diagnostic string or hidden formatting on failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaError {
    Refused(Refusal),
    Schema,
    Registry,
    Context,
    Corpus,
    Inventory,
    DuplicateMember,
    MemberName,
    Overflow,
    Truncated,
    Trailing,
    Utf8,
    Tag,
    OutputLength,
    AllocationFailed {
        bytes: u64,
    },
    SourceInput {
        line: u64,
        fault: crate::g3::InputFault,
    },
    RetentionInvariant,
}

impl From<Refusal> for PaError {
    fn from(value: Refusal) -> Self {
        Self::Refused(value)
    }
}

impl From<crate::g3::G3Error> for PaError {
    fn from(value: crate::g3::G3Error) -> Self {
        match value {
            crate::g3::G3Error::Resource(r) => Self::Refused(r),
            crate::g3::G3Error::AllocationFailed { bytes } => Self::AllocationFailed { bytes },
            crate::g3::G3Error::Input { line, fault } => Self::SourceInput { line, fault },
            _ => Self::RetentionInvariant,
        }
    }
}

/// SOURCE: Semantic reasons have explicit PA wire codes, independent of enum order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GapReason {
    PackageNotExported,
    ModuleNotExported,
    SourceContentNotExported,
    EnvironmentFingerprintUndecided,
    AttributesNotExported,
    InstanceMetadataNotExported,
    ReducibilityStatusNotExported,
    ExecutionQualifiersNotExported,
    StructureAndClassInfoNotExported,
    FingerprintContractUndecided,
    TelescopePolicyUndecided,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresentValue {
    Declared,
    Header,
    Empty,
    Bool(bool),
    Fact(crate::g3::census::Fact),
}

/// SOURCE: Present data and unsupported targets are not absent observations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldObservation {
    Present(PresentValue),
    Absent(GapReason),
    NotApplicable,
    PresentUnadmitted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CensusProvenance {
    Capture,
    Sidecar,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CensusRow {
    pub key: crate::g3::census::RowKey,
    pub disposition: crate::g3::census::Disposition,
    pub observation: FieldObservation,
    pub provenance: CensusProvenance,
}

/// SOURCE: Caller annotations never replace a captured observation or confer admission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SidecarObservation {
    pub key: crate::g3::census::RowKey,
    pub observation: FieldObservation,
}

#[must_use = "release summary descriptor to the same aggregate account"]
#[derive(Debug, PartialEq, Eq)]
pub struct CensusSummary {
    pub profile_rows: u64,
    pub sidecar_rows: u64,
    pub declarations: u64,
    pub dependencies: u64,
    pub surplus: u64,
    pub fields: u64,
    pub artifact_fields: u64,
    pub declaration_fields: u64,
    pub headers: u64,
    pub lambda_pi_roles: u64,
    pub dispositions: [u64; 8],
    pub gaps: [u64; 11],
    grant: u64,
}

impl CensusSummary {
    pub fn release(self, a: &mut master_graph_types::composition::meter::Account) {
        let grant = self.grant;
        drop(self);
        a.release(grant);
    }
}

/// SOURCE: Owned canonical rows, not a checked core or native-import capability.
#[must_use = "release census storage to the same aggregate account"]
#[derive(Debug)]
pub struct PaCensus {
    rows: Vec<CensusRow>,
    limits: PaLimits,
    g3_limits: crate::g3::G3Limits,
    sidecar: Option<[u8; 32]>,
    sidecar_rows: u64,
    grants: [u64; 2],
}

/// SOURCE: Archive integrity pin supplied by the caller; never a Lean admission capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaStorePolicy {
    pub limits: PaLimits,
    pub manifest_sha256: [u8; 32],
}

/// SOURCE: Bounded transport failures; no allocated path or diagnostic string.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaStoreError {
    Pa(PaError),
    Io { operation: u8, code: i32 },
    UnsafePath,
    UnsafeNode,
    Inventory,
    Integrity,
    ShortRead,
    Busy,
    UnsupportedPlatform,
}

impl From<PaError> for PaStoreError {
    fn from(value: PaError) -> Self {
        Self::Pa(value)
    }
}
impl From<master_graph_types::composition::meter::Refusal> for PaStoreError {
    fn from(value: master_graph_types::composition::meter::Refusal) -> Self {
        Self::Pa(PaError::Refused(value))
    }
}

/// SOURCE: Owned serialized archive bytes only. No checked source, census or core is constructed.
#[must_use = "release archive buffers through the same aggregate account"]
#[derive(Debug)]
pub struct StoredPaPackage {
    buffers: [Vec<u8>; 7],
    count: usize,
    grant: u64,
}
impl StoredPaPackage {
    pub fn manifest_bytes(&self) -> &[u8] {
        &self.buffers[0]
    }
    pub fn member_bytes(&self, index: usize) -> Option<&[u8]> {
        if index < self.count {
            Some(&self.buffers[index + 1])
        } else {
            None
        }
    }
    pub fn member_count(&self) -> usize {
        self.count
    }
    pub fn footprint(&self) -> u64 {
        self.grant
    }
    pub fn release(self, a: &mut master_graph_types::composition::meter::Account) {
        let grant = self.grant;
        drop(self);
        a.release(grant);
    }
}

/// SOURCE: Successful archive commit metadata, not a proof, publication or qualification token.
#[must_use = "release commit metadata through the same aggregate account"]
#[derive(Debug)]
pub struct PaStoreCommit {
    pub manifest_sha256: [u8; 32],
    pub package_bytes: u64,
    grant: u64,
}
impl PaStoreCommit {
    pub fn release(self, a: &mut master_graph_types::composition::meter::Account) {
        let grant = self.grant;
        drop(self);
        a.release(grant);
    }
}

/// SOURCE: Explicit fresh-rebuild policy; sidecar observations remain caller annotations, not proofs.
#[derive(Clone, Copy, Debug)]
pub struct PaReopenPolicy<'a> {
    pub store: PaStorePolicy,
    pub g3_limits: crate::g3::G3Limits,
    pub sidecars: &'a [SidecarObservation],
    pub sidecar_provenance: Option<[u8; 32]>,
}
/// SOURCE: Reconstructed raw/index/census and complete fixed responses, never a checked core.
#[must_use = "release all rebuilt owners to the same aggregate account"]
#[derive(Debug)]
pub struct ReopenedPaCorpus {
    retained: RetainedPaCorpus,
    census: PaCensus,
    answers: replay::ReplayAnswers,
    recorded_state: RetentionState,
    grant: u64,
}
impl ReopenedPaCorpus {
    pub fn retained(&self) -> &RetainedPaCorpus {
        &self.retained
    }
    pub fn census(&self) -> &PaCensus {
        &self.census
    }
    pub fn answers(&self) -> &replay::ReplayAnswers {
        &self.answers
    }
    /// SOURCE: Archived disposition only; retained().state() remains RetainedUnadmitted.
    pub fn recorded_state(&self) -> RetentionState {
        self.recorded_state
    }
    pub fn footprint(&self) -> u64 {
        self.grant + self.retained.footprint() + self.census.footprint() + self.answers.footprint()
    }
    pub fn release(self, a: &mut master_graph_types::composition::meter::Account) {
        let Self {
            retained,
            census,
            answers,
            grant,
            ..
        } = self;
        answers.release(a);
        census.release(a);
        retention::release_retained(retained, a);
        a.release(grant);
    }
}
