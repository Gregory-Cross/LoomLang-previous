//! Logical records, independent of any byte layout.
//!
//! `SourceGraph` is the EA-4-B kernel's input exactly as the shared kernel
//! (`src/compiler/effect_resolution/completed_behavior.rs`, trait `Source`)
//! reads it: every vertex and edge field, plus the adapter's fresh may-failure
//! reconstruction. `Completion` is the kernel's completed output as a graph:
//! components in dependency-first order, each member with its ordered
//! reference list (the reference list *is* the member's direct manifest), and
//! a definition table whose rows are the roots for the behavior identity and
//! the completed definition summary of each callable.
//!
//! Every field that the current V4 byte records carry is present here, either
//! stored or (for member ordinals, manifests, component identities, behavior
//! identities and summaries) determined by position and pointers. `v1.rs`
//! states that determination exactly by unfolding to the current bytes.

/// Edge kinds as the kernel numbers them (`EdgeKind as u8`).
pub const KIND_MIN: u8 = 1;
/// Kinds 1..=11 target a vertex.
pub const KIND_MAX_VERTEX: u8 = 11;
/// `OpenExplicitProtocolTerminal`; pairs only with disposition 1.
pub const KIND_OPEN_EXPLICIT: u8 = 12;
/// `MaximalUnknownProtocolTerminal`; pairs only with disposition 2.
pub const KIND_MAXIMAL_UNKNOWN: u8 = 13;
pub const DISPOSITION_OPEN_EXPLICIT: u8 = 1;
pub const DISPOSITION_MAXIMAL_UNKNOWN: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum VertexKind {
    Callable,
    Control,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Completeness {
    ExactAcyclic,
    ComponentBacked { unknown: bool },
    ConservativeUnknown,
}

/// Ordered known failure cases (each 1..=4, strictly ascending) and the
/// separate unknown flag. Open or unknown failure stays typed: an empty case
/// list with `contains_unknown` is not the same value as an empty closed list.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MayFailure {
    pub known_cases: Vec<u8>,
    pub contains_unknown: bool,
}

/// The encoding profile: its version and nine schema grammar parts. The
/// archive stores them once; v1 repeats the schema inside every component,
/// component identity and behavior identity.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Profile {
    pub version: u16,
    pub schema_parts: [Vec<u8>; 9],
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Target {
    /// A member of the same component (SCC), by member ordinal.
    Internal { ordinal: u32 },
    /// A member of an earlier component: a checked table number plus entry.
    External { component: u32, entry: u32 },
    /// An open protocol terminal; never a component, never an empty
    /// dependency, and never promoted to a closed target.
    Open { disposition: u8, protocol: Vec<u8> },
}

/// One reference occurrence. Multiplicity is kept: two occurrences of the
/// same target are two references.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Reference {
    pub kind: u8,
    pub occurrence: Vec<u8>,
    pub candidate_arm: Option<u32>,
    pub callback_path: Vec<u16>,
    pub target: Target,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Member {
    pub kind: VertexKind,
    pub coordinate: Vec<u8>,
    pub refined_summary: Vec<u8>,
    pub endpoint_outcome: Vec<u8>,
    pub completeness: Completeness,
    pub may_failure: MayFailure,
    /// Ordered body references. The v1 direct manifest is this same list.
    pub references: Vec<Reference>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Component {
    /// Members in ordinal order (the ordinal is the position).
    pub members: Vec<Member>,
    /// Distinct external dependencies, as table numbers of earlier
    /// components, in the profile's canonical order.
    pub dependencies: Vec<u32>,
}

/// One root: a callable definition and the member that carries its behavior.
/// Its behavior identity and completed summary are determined by this row.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Definition {
    pub definition: Vec<u8>,
    pub component: u32,
    pub entry: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Completion {
    pub profile: Profile,
    /// Dependency-first order: every external target and dependency of
    /// component `c` is a table number below `c`.
    pub components: Vec<Component>,
    /// Canonical definition order (ascending definition bytes).
    pub definitions: Vec<Definition>,
}

impl Completion {
    pub fn member(&self, component: u32, entry: u32) -> Option<&Member> {
        self.components
            .get(component as usize)?
            .members
            .get(entry as usize)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SourceVertex {
    pub kind: VertexKind,
    pub coordinate: Vec<u8>,
    pub definition: Option<Vec<u8>>,
    pub refined_summary: Vec<u8>,
    pub endpoint_outcome: Vec<u8>,
    pub completeness: Completeness,
    pub may_failure: MayFailure,
    /// The adapter's fresh reconstruction (`Source::reconstruct_may_failure`).
    pub fresh_may_failure: MayFailure,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SourceTarget {
    Vertex(u32),
    Open { disposition: u8, protocol: Vec<u8> },
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SourceEdge {
    pub source: u32,
    pub target: SourceTarget,
    pub kind: u8,
    pub occurrence: Vec<u8>,
    pub candidate_arm: Option<u32>,
    pub callback_path: Vec<u16>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SourceGraph {
    pub profile: Profile,
    pub vertices: Vec<SourceVertex>,
    pub edges: Vec<SourceEdge>,
}

/// Every refusal is typed. Nothing falls back to acceptance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    // Framing and decoding.
    Truncated {
        at: usize,
        wanted: usize,
    },
    TrailingBytes {
        at: usize,
    },
    BadMagic,
    UnsupportedFormat(u16),
    BadTag {
        what: &'static str,
        value: u8,
    },
    CountExceedsInput {
        what: &'static str,
        count: u64,
    },
    // Budgets: checked before the allocation or copy they fund.
    Budget {
        what: &'static str,
        limit: u64,
        attempted: u64,
    },
    Overflow,
    // Input (kernel-equivalent) validation.
    MalformedVertex {
        vertex: u32,
    },
    MalformedEdge {
        edge: u32,
    },
    MayFailureMismatch {
        vertex: u32,
    },
    DuplicateCoordinate,
    DuplicateEdge,
    DuplicateReference {
        component: u32,
        member: u32,
    },
    DuplicateDefinition,
    OrphanControl,
    // Closure of the pointer structure.
    DanglingComponent {
        from: u32,
        to: u32,
    },
    ForwardOrCyclicReference {
        from: u32,
        to: u32,
    },
    EntryOutOfRange {
        component: u32,
        entry: u32,
    },
    InternalOrdinalOutOfRange {
        component: u32,
        member: u32,
    },
    BadOpenPairing {
        component: u32,
        member: u32,
    },
    BadVertexKind {
        component: u32,
        member: u32,
    },
    BadCompleteness,
    BadFailureCases,
    EmptyComponent {
        component: u32,
    },
    DependencyListMismatch {
        component: u32,
    },
    NotStronglyConnected {
        component: u32,
    },
    UnreachableMember {
        component: u32,
        member: u32,
    },
    DefinitionBindingMismatch {
        definition: u32,
    },
    // Canonical (v1-order) form.
    NonCanonical {
        what: &'static str,
        component: u32,
    },
    // Identity and handles.
    DigestCollision,
    WrongPool,
    WrongTable,
    IndexOutOfRange,
    ProfileMismatch,
    // Independent source check.
    SourceMismatch(&'static str),
}

pub type Result<T> = std::result::Result<T, Refusal>;

pub(crate) fn add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b).ok_or(Refusal::Overflow)
}

pub(crate) fn narrow(n: usize) -> Result<u32> {
    u32::try_from(n).map_err(|_| Refusal::Overflow)
}
