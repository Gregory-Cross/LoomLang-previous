//! C4 Slice 4 real declaration-only relationships and successor shapes.
//! Constructors, encoders, receiver calls and production entrances are held.
//! Private fields and enums keep issuance inside this defining module.
#![allow(dead_code)]

use super::dimension_acquisition::complete;
use super::dimension_acquisition::complete::MetaErrorV1;
use super::i3a_private_adapter::I3aResourceErrorV1;
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::c4_source_scan::ScanFailure;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_origin::I2bOriginError;
use crate::compiler::callable_materialization::{
    CallableMaterializationError, CandidateFlowTree, SemanticFlowTree,
};
use crate::pcg::arena::CaptureSourceAuthority;
use crate::pcg::ids::{BoundId, CallableEntrySignatureId, DefId, MonoCatId};
use crate::pcg::module::MonoCatModule;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug)]
struct ContextRowV1 {
    kind: u8,
    key: Box<[u8]>,
    value: Box<[u8]>,
}

#[derive(Debug)]
struct AssociationRowV1 {
    kind: u8,
    key: Box<[u8]>,
    value: Box<[u8]>,
    native: Box<[u8]>,
}

#[derive(Debug)]
struct RelationshipFamilyV1 {
    tag: u8,
    records: Box<[Box<[u8]>]>,
}

#[derive(Debug)]
struct ComponentRootsV1 {
    slots: Box<[Box<[u8]>; 11]>,
}

#[derive(Debug)]
struct RuleProfileContextV1 {
    bytes: Box<[u8]>,
}

#[derive(Debug)]
struct RelationshipTableV1 {
    mode: EntryDerivationModeV1,
    authority_kind: u8,
    rule: RuleProfileContextV1,
    contexts: Box<[ContextRowV1]>,
    associations: Box<[AssociationRowV1]>,
    outcome_kind: u8,
    outcome: Box<[u8]>,
    roots: ComponentRootsV1,
    families: Box<[RelationshipFamilyV1]>,
    blockers: Box<[Box<[u8]>]>,
}

#[derive(Clone, Copy, Debug)]
struct TokenV1 {
    kind: u8,
    offset: usize,
    length: usize,
}

#[derive(Debug)]
struct ParserStateV1 {
    cursor: usize,
    phase: u8,
    family: u8,
    remaining: u64,
    mode: EntryDerivationModeV1,
}

#[derive(Debug)]
struct SourceReconstructionRelationshipV1 {
    root: SourceReconstructionRelationshipRootV1,
}

#[derive(Debug)]
enum SourceReconstructionRelationshipRootV1 {
    Baseline(StableCanonicalIdentityV1),
    EntryV1(StableCanonicalIdentityV1),
}

#[derive(Debug)]
struct CheckedRelationshipPayloadV1 {
    payload: Vec<u8>,
    mode: EntryDerivationModeV1,
}

#[derive(Debug)]
struct C12CheckedOutcomeV1 {
    native: NativeProspectiveCallableTopologyV5Outcome,
    reconstruction: IndependentReconstructionReportV1,
    relationship: SourceReconstructionRelationshipV1,
}

#[derive(Debug)]
struct NativeExpectedV1 {
    native: NativeProspectiveCallableTopologyV5Outcome,
    reconstruction: IndependentReconstructionReportV1,
}

#[derive(Debug)]
struct ReplaySelectionV1 {
    mode: EntryDerivationModeV1,
    profile: complete::SelectedProfile,
    source_mode: PrivateI2paSourceModeV1,
}

#[derive(Debug)]
struct ProtectedSourceReplayV1<'s, 'p> {
    module: &'s MonoCatModule,
    selection: &'p ReplaySelectionV1,
}

#[derive(Debug)]
struct RelationshipExtentV1 {
    nctx: usize,
    nassoc: usize,
    family_counts: [usize; 19],
    nblk: usize,
    context_bytes: usize,
    association_bytes: usize,
    family_bytes: [usize; 19],
    root_bytes: [usize; 11],
    rule_bytes: usize,
    outcome_bytes: usize,
    blocker_bytes: usize,
    upper_payload_bytes: usize,
    context_kind_counts: [usize; 7],
    association_kind_counts: [usize; 9],
}

#[derive(Debug)]
struct BoundaryVectorV1 {
    values: Box<[usize; 11]>,
}

#[derive(Debug)]
struct InheritedProgramSizePlaceholdersV5 {
    definitions: usize,
    candidate_edges: usize,
    traversal_candidate_edges: usize,
    semantic_depth: usize,
    generated_flow_depth: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FlowHandleV1 {
    index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HistoryHandleV1 {
    index: usize,
}

#[derive(Debug)]
enum FlowNodeV1 {
    Absent,
    NonCallable,
    Callable {
        protocol: CallableEntrySignatureId,
        knowledge: FlowKnowledgeV1,
    },
    Product {
        first: usize,
        len: usize,
    },
    Sum {
        first: usize,
        len: usize,
    },
}

#[derive(Debug)]
struct FlowArenaV1 {
    nodes: Box<[FlowNodeV1]>,
    children: Box<[FlowHandleV1]>,
    initialized_nodes: usize,
    initialized_children: usize,
}

#[derive(Debug)]
enum HistoryNodeV1 {
    Seed {
        provider: usize,
        component_first: usize,
        component_len: usize,
    },
    Join {
        occurrence: usize,
        component_first: usize,
        component_len: usize,
        left: HistoryHandleV1,
        right: HistoryHandleV1,
    },
    Conflict {
        occurrence: usize,
        component_first: usize,
        component_len: usize,
        left: HistoryHandleV1,
        right: HistoryHandleV1,
    },
}

#[derive(Debug)]
struct ProviderSeedV1 {
    kind: u8,
    source_key: Box<[u8]>,
    source_value: Box<[u8]>,
    protocol: Box<[u8]>,
    source_path: Box<[u16]>,
}

#[derive(Debug)]
struct HistoryArenaV1 {
    nodes: Box<[HistoryNodeV1]>,
    component_paths: Box<[usize]>,
    source_paths: Box<[u16]>,
    providers: Box<[ProviderSeedV1]>,
    initialized: usize,
    occurrences: Box<[SourceOccurrenceKeyV1]>,
}

#[derive(Debug)]
struct FlowFrameV1 {
    node: MonoCatId,
    next_child: usize,
    phase: u8,
    input: Option<FlowHandleV1>,
    first_return: Option<FlowHandleV1>,
    second_return: Option<FlowHandleV1>,
    path_length: usize,
}

#[derive(Debug)]
struct ConvertFrameV1<'a> {
    shape: &'a CandidateFlowTree,
    next_child: usize,
    first_child: usize,
    path_length: usize,
}

#[derive(Debug)]
struct FlowLookupRowV1 {
    owner: DefId,
    path: Box<[u16]>,
    ordinal: usize,
    provider: usize,
}

#[derive(Debug)]
struct CaptureSiteV1 {
    owner: DefId,
    node: MonoCatId,
    helper: DefId,
    captures: Box<[BoundId]>,
    authorities: Box<[CaptureSourceAuthority]>,
}

#[derive(Debug)]
struct CaptureRoundV1 {
    helpers: BTreeMap<DefId, Vec<SemanticFlowTree>>,
    changed: BTreeSet<DefId>,
    round: usize,
}

#[derive(Debug)]
struct M20RowV1 {
    invocation: Box<[u8]>,
    use_site: Box<[u8]>,
    profile: Box<[u8]>,
    actual_count: u64,
    call_kind: u8,
    reason: u8,
    basis: u8,
    cardinality: M20CardinalityV1,
    evidence: M20EvidenceV1,
}

#[derive(Debug)]
enum M20CardinalityV1 {
    NoFamilyMax,
    AtMost(u64),
}

#[derive(Debug)]
enum M20EvidenceV1 {
    Multiplicity {
        candidates: Box<[Box<[u8]>]>,
        expected_count: u64,
    },
    Ordinary {
        construction: Option<Box<[u8]>>,
        transport: Option<Box<[u8]>>,
        checked_absences: Box<[Box<[u8]>]>,
        called_helper: Box<[u8]>,
        source_associations: Box<[Box<[u8]>]>,
    },
    Traversal {
        recognition: Box<[Box<[u8]>]>,
        shape: Box<[u8]>,
        protocol: Box<[u8]>,
        source_origins: Box<[Box<[u8]>]>,
    },
}

#[derive(Debug)]
struct EvidenceVisitV1 {
    owner: DefId,
    node: MonoCatId,
    path: Box<[u16]>,
}

#[derive(Debug)]
enum FlowKnowledgeV1 {
    NoFlowYet,
    Known(HistoryHandleV1),
    Unknown {
        history: Option<HistoryHandleV1>,
    },
    Conflict {
        left: HistoryHandleV1,
        right: HistoryHandleV1,
    },
}

#[derive(Debug)]
struct SourceOccurrenceKeyV1 {
    owner: Box<[u8]>,
    path: Box<[u16]>,
}

#[derive(Debug)]
struct SourceStructuralCensusPlaceholdersV5 {
    occurrences: usize,
    path_ordinals: usize,
}

#[derive(Debug)]
struct I2bDTopologyReadinessV2 {
    records: usize,
    path_components: usize,
    graph_edges: usize,
    scc_vertices: usize,
    scc_edges: usize,
    canonical_bytes: usize,
    aggregate_work: usize,
    reconstruction_work: usize,
    total_records_minted: usize,
    peak_live_authority_records: usize,
    family_work: I2bDResourceVectorV1,
}

#[derive(Debug)]
struct StableCallableTopologyReadinessRecordIdentityV2 {
    inner: StableCanonicalIdentityV1,
}

#[derive(Debug)]
struct CallableTopologyReadinessRecordV2 {
    counters: I2bDTopologyReadinessV2,
    canonical_bytes: Box<[u8]>,
    identity: StableCallableTopologyReadinessRecordIdentityV2,
}

#[derive(Debug)]
enum PrivateI2paReconstructionRootV2 {
    Baseline(StableCanonicalIdentityV1),
    EntryV1(StableCanonicalIdentityV1),
}

#[derive(Debug)]
struct PrivateI2paReconstructionWitnessV2 {
    source: EligibleTopologyRootV1,
    exact: ExactSourceWitnessRootV1,
    behavior: StableCallableBehaviorTopologyWitnessIdentityV1,
    binding: SourceBehaviorBindingRootV1,
    indexes: StablePrivateI2paDerivedIndexesIdentityV1,
    frozen_reconstruction: ReconstructionWitnessRootV1,
    relationship: SourceReconstructionRelationshipRootV1,
    identity: PrivateI2paReconstructionRootV2,
}

#[derive(Debug)]
struct PrivateI2paValidationAdjunctsV2 {
    frozen_adjuncts: PrivateCallableTopologyV5ValidationAdjunctsV1,
    frozen_reconstruction: IndependentReconstructionReportV1,
    relationship: SourceReconstructionRelationshipV1,
    derived_indexes: PrivateI2paDerivedIndexesV1,
    readiness: PrivateI2paReadinessRecordV1,
    reconstruction: PrivateI2paReconstructionWitnessV2,
}

#[derive(Debug)]
struct SealedBlockedCallableTopologyV5AuthorityV2 {
    core: PrivateCallableTopologyV5AssemblyCore,
    eligibility_profile: CallableTopologyEligibilityProfileV1,
    blockers: Box<[CallableTopologyBlockerV1]>,
    identity: BlockedTopologyRootV1,
    frozen_adjuncts: PrivateCallableTopologyV5ValidationAdjunctsV1,
    reconstruction: IndependentReconstructionReportV1,
    relationship: SourceReconstructionRelationshipV1,
}

#[derive(Debug, PartialEq, Eq)]
pub(in super::super) enum C12ErrorV1 {
    ProtectedFeedUnavailable {
        receiver: C12ReceiverV1,
    },
    SourcePopulationUnavailable {
        context_kind: u8,
    },
    ModeMismatch,
    SchemaMismatch {
        schema: u32,
    },
    ClosedTag {
        section: u8,
        tag: u8,
    },
    Framing {
        offset: usize,
    },
    CanonicalLengthOverflow {
        operand: C12WidthOperandV1,
    },
    ExtentMismatch {
        operand: C12WidthOperandV1,
        expected: usize,
        actual: usize,
    },
    PopulationMismatch {
        section: u8,
        family: u8,
    },
    AssociationMismatch {
        kind: u8,
    },
    NativeOutcomeMismatch,
    CaptureConsistency {
        helper: DefId,
        slot: usize,
    },
    CaptureConvergence {
        round: usize,
    },
    ProviderUnavailable {
        owner: DefId,
        node: MonoCatId,
    },
    FlowShapeMismatch {
        owner: DefId,
        node: MonoCatId,
    },
    StaticEvidenceSurvived {
        owner: DefId,
        node: MonoCatId,
    },
    M20EvidenceMismatch,
    Metadata(MetaErrorV1),
    SourceAuthority(I1Error),
    SourceScan(ScanFailure),
    Provider(CallableMaterializationError),
    StableDigestCollision,
    ReceiverScope(I3aResourceErrorV1),
    DomainMismatch,
    RuleProfileMismatch,
    AllocationInterrupted {
        operand: C12WidthOperandV1,
    },
    Native(I2bDTopologyError),
    Origin(I2bOriginError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum C12ReceiverV1 {
    Producer4a,
    Consume,
    EligibleFinalizer,
    BlockedReturn,
    PIndependent,
    I3aEntry,
    I3aVerify,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum C12WidthOperandV1 {
    ContextCount,
    AssociationCount,
    FamilyCount,
    BlockerCount,
    KeyBytes,
    ValueBytes,
    ProtocolBytes,
    StructuralPath,
    MemberPath,
    RootBytes,
    OutcomeBytes,
    RuleBytes,
    RelationshipPayload,
    TokenCapacity,
    NativeExpected,
    PEnvelope,
    Readiness,
}

#[derive(Debug)]
enum I3aSourceCheckFailureV1 {
    Existing(I3aResourceErrorV1),
    Relationship(C12ErrorV1),
}

// These compile-only destructures/matches bind every listed field and variant.
// None creates a relationship, source descriptor or authority value.
#[cfg(test)]
pub(super) fn actual_layouts() -> [(&'static str, &'static str, usize, usize, usize, usize); 48] {
    fn row<T>(id: &'static str) -> (&'static str, &'static str, usize, usize, usize, usize) {
        (
            id,
            std::any::type_name::<T>(),
            std::mem::size_of::<T>(),
            std::mem::align_of::<T>(),
            std::mem::size_of::<Vec<T>>(),
            std::mem::size_of::<Box<T>>(),
        )
    }
    let _: fn(ContextRowV1) = |value| {
        let ContextRowV1 { kind, key, value } = value;
        let _: u8 = kind;
        let _: Box<[u8]> = key;
        let _: Box<[u8]> = value;
    };

    let _: fn(AssociationRowV1) = |value| {
        let AssociationRowV1 {
            kind,
            key,
            value,
            native,
        } = value;
        let _: u8 = kind;
        let _: Box<[u8]> = key;
        let _: Box<[u8]> = value;
        let _: Box<[u8]> = native;
    };

    let _: fn(RelationshipFamilyV1) = |value| {
        let RelationshipFamilyV1 { tag, records } = value;
        let _: u8 = tag;
        let _: Box<[Box<[u8]>]> = records;
    };

    let _: fn(ComponentRootsV1) = |value| {
        let ComponentRootsV1 { slots } = value;
        let _: Box<[Box<[u8]>; 11]> = slots;
    };

    let _: fn(RuleProfileContextV1) = |value| {
        let RuleProfileContextV1 { bytes } = value;
        let _: Box<[u8]> = bytes;
    };

    let _: fn(RelationshipTableV1) = |value| {
        let RelationshipTableV1 {
            mode,
            authority_kind,
            rule,
            contexts,
            associations,
            outcome_kind,
            outcome,
            roots,
            families,
            blockers,
        } = value;
        let _: EntryDerivationModeV1 = mode;
        let _: u8 = authority_kind;
        let _: RuleProfileContextV1 = rule;
        let _: Box<[ContextRowV1]> = contexts;
        let _: Box<[AssociationRowV1]> = associations;
        let _: u8 = outcome_kind;
        let _: Box<[u8]> = outcome;
        let _: ComponentRootsV1 = roots;
        let _: Box<[RelationshipFamilyV1]> = families;
        let _: Box<[Box<[u8]>]> = blockers;
    };

    let _: fn(TokenV1) = |value| {
        let TokenV1 {
            kind,
            offset,
            length,
        } = value;
        let _: u8 = kind;
        let _: usize = offset;
        let _: usize = length;
    };

    let _: fn(ParserStateV1) = |value| {
        let ParserStateV1 {
            cursor,
            phase,
            family,
            remaining,
            mode,
        } = value;
        let _: usize = cursor;
        let _: u8 = phase;
        let _: u8 = family;
        let _: u64 = remaining;
        let _: EntryDerivationModeV1 = mode;
    };

    let _: fn(SourceReconstructionRelationshipV1) = |value| {
        let SourceReconstructionRelationshipV1 { root } = value;
        let _: SourceReconstructionRelationshipRootV1 = root;
    };

    let _: fn(SourceReconstructionRelationshipRootV1) = |value| match value {
        SourceReconstructionRelationshipRootV1::Baseline(field0) => {
            let _: StableCanonicalIdentityV1 = field0;
        }
        SourceReconstructionRelationshipRootV1::EntryV1(field0) => {
            let _: StableCanonicalIdentityV1 = field0;
        }
    };

    let _: fn(CheckedRelationshipPayloadV1) = |value| {
        let CheckedRelationshipPayloadV1 { payload, mode } = value;
        let _: Vec<u8> = payload;
        let _: EntryDerivationModeV1 = mode;
    };

    let _: fn(C12CheckedOutcomeV1) = |value| {
        let C12CheckedOutcomeV1 {
            native,
            reconstruction,
            relationship,
        } = value;
        let _: NativeProspectiveCallableTopologyV5Outcome = native;
        let _: IndependentReconstructionReportV1 = reconstruction;
        let _: SourceReconstructionRelationshipV1 = relationship;
    };

    let _: fn(NativeExpectedV1) = |value| {
        let NativeExpectedV1 {
            native,
            reconstruction,
        } = value;
        let _: NativeProspectiveCallableTopologyV5Outcome = native;
        let _: IndependentReconstructionReportV1 = reconstruction;
    };

    let _: fn(ReplaySelectionV1) = |value| {
        let ReplaySelectionV1 {
            mode,
            profile,
            source_mode,
        } = value;
        let _: EntryDerivationModeV1 = mode;
        let _: complete::SelectedProfile = profile;
        let _: PrivateI2paSourceModeV1 = source_mode;
    };

    let _: fn(ProtectedSourceReplayV1<'static, 'static>) = |value| {
        let ProtectedSourceReplayV1 { module, selection } = value;
        let _: &'static MonoCatModule = module;
        let _: &'static ReplaySelectionV1 = selection;
    };

    let _: fn(RelationshipExtentV1) = |value| {
        let RelationshipExtentV1 {
            nctx,
            nassoc,
            family_counts,
            nblk,
            context_bytes,
            association_bytes,
            family_bytes,
            root_bytes,
            rule_bytes,
            outcome_bytes,
            blocker_bytes,
            upper_payload_bytes,
            context_kind_counts,
            association_kind_counts,
        } = value;
        let _: usize = nctx;
        let _: usize = nassoc;
        let _: [usize; 19] = family_counts;
        let _: usize = nblk;
        let _: usize = context_bytes;
        let _: usize = association_bytes;
        let _: [usize; 19] = family_bytes;
        let _: [usize; 11] = root_bytes;
        let _: usize = rule_bytes;
        let _: usize = outcome_bytes;
        let _: usize = blocker_bytes;
        let _: usize = upper_payload_bytes;
        let _: [usize; 7] = context_kind_counts;
        let _: [usize; 9] = association_kind_counts;
    };

    let _: fn(BoundaryVectorV1) = |value| {
        let BoundaryVectorV1 { values } = value;
        let _: Box<[usize; 11]> = values;
    };

    let _: fn(InheritedProgramSizePlaceholdersV5) = |value| {
        let InheritedProgramSizePlaceholdersV5 {
            definitions,
            candidate_edges,
            traversal_candidate_edges,
            semantic_depth,
            generated_flow_depth,
        } = value;
        let _: usize = definitions;
        let _: usize = candidate_edges;
        let _: usize = traversal_candidate_edges;
        let _: usize = semantic_depth;
        let _: usize = generated_flow_depth;
    };

    let _: fn(FlowHandleV1) = |value| {
        let FlowHandleV1 { index } = value;
        let _: usize = index;
    };

    let _: fn(HistoryHandleV1) = |value| {
        let HistoryHandleV1 { index } = value;
        let _: usize = index;
    };

    let _: fn(FlowNodeV1) = |value| match value {
        FlowNodeV1::Absent => {}
        FlowNodeV1::NonCallable => {}
        FlowNodeV1::Callable {
            protocol,
            knowledge,
        } => {
            let _: CallableEntrySignatureId = protocol;
            let _: FlowKnowledgeV1 = knowledge;
        }
        FlowNodeV1::Product { first, len } => {
            let _: usize = first;
            let _: usize = len;
        }
        FlowNodeV1::Sum { first, len } => {
            let _: usize = first;
            let _: usize = len;
        }
    };

    let _: fn(FlowArenaV1) = |value| {
        let FlowArenaV1 {
            nodes,
            children,
            initialized_nodes,
            initialized_children,
        } = value;
        let _: Box<[FlowNodeV1]> = nodes;
        let _: Box<[FlowHandleV1]> = children;
        let _: usize = initialized_nodes;
        let _: usize = initialized_children;
    };

    let _: fn(HistoryNodeV1) = |value| match value {
        HistoryNodeV1::Seed {
            provider,
            component_first,
            component_len,
        } => {
            let _: usize = provider;
            let _: usize = component_first;
            let _: usize = component_len;
        }
        HistoryNodeV1::Join {
            occurrence,
            component_first,
            component_len,
            left,
            right,
        } => {
            let _: usize = occurrence;
            let _: usize = component_first;
            let _: usize = component_len;
            let _: HistoryHandleV1 = left;
            let _: HistoryHandleV1 = right;
        }
        HistoryNodeV1::Conflict {
            occurrence,
            component_first,
            component_len,
            left,
            right,
        } => {
            let _: usize = occurrence;
            let _: usize = component_first;
            let _: usize = component_len;
            let _: HistoryHandleV1 = left;
            let _: HistoryHandleV1 = right;
        }
    };

    let _: fn(ProviderSeedV1) = |value| {
        let ProviderSeedV1 {
            kind,
            source_key,
            source_value,
            protocol,
            source_path,
        } = value;
        let _: u8 = kind;
        let _: Box<[u8]> = source_key;
        let _: Box<[u8]> = source_value;
        let _: Box<[u8]> = protocol;
        let _: Box<[u16]> = source_path;
    };

    let _: fn(HistoryArenaV1) = |value| {
        let HistoryArenaV1 {
            nodes,
            component_paths,
            source_paths,
            providers,
            initialized,
            occurrences,
        } = value;
        let _: Box<[HistoryNodeV1]> = nodes;
        let _: Box<[usize]> = component_paths;
        let _: Box<[u16]> = source_paths;
        let _: Box<[ProviderSeedV1]> = providers;
        let _: usize = initialized;
        let _: Box<[SourceOccurrenceKeyV1]> = occurrences;
    };

    let _: fn(FlowFrameV1) = |value| {
        let FlowFrameV1 {
            node,
            next_child,
            phase,
            input,
            first_return,
            second_return,
            path_length,
        } = value;
        let _: MonoCatId = node;
        let _: usize = next_child;
        let _: u8 = phase;
        let _: Option<FlowHandleV1> = input;
        let _: Option<FlowHandleV1> = first_return;
        let _: Option<FlowHandleV1> = second_return;
        let _: usize = path_length;
    };

    let _: fn(ConvertFrameV1<'static>) = |value| {
        let ConvertFrameV1 {
            shape,
            next_child,
            first_child,
            path_length,
        } = value;
        let _: &'static CandidateFlowTree = shape;
        let _: usize = next_child;
        let _: usize = first_child;
        let _: usize = path_length;
    };

    let _: fn(FlowLookupRowV1) = |value| {
        let FlowLookupRowV1 {
            owner,
            path,
            ordinal,
            provider,
        } = value;
        let _: DefId = owner;
        let _: Box<[u16]> = path;
        let _: usize = ordinal;
        let _: usize = provider;
    };

    let _: fn(CaptureSiteV1) = |value| {
        let CaptureSiteV1 {
            owner,
            node,
            helper,
            captures,
            authorities,
        } = value;
        let _: DefId = owner;
        let _: MonoCatId = node;
        let _: DefId = helper;
        let _: Box<[BoundId]> = captures;
        let _: Box<[CaptureSourceAuthority]> = authorities;
    };

    let _: fn(CaptureRoundV1) = |value| {
        let CaptureRoundV1 {
            helpers,
            changed,
            round,
        } = value;
        let _: BTreeMap<DefId, Vec<SemanticFlowTree>> = helpers;
        let _: BTreeSet<DefId> = changed;
        let _: usize = round;
    };

    let _: fn(M20RowV1) = |value| {
        let M20RowV1 {
            invocation,
            use_site,
            profile,
            actual_count,
            call_kind,
            reason,
            basis,
            cardinality,
            evidence,
        } = value;
        let _: Box<[u8]> = invocation;
        let _: Box<[u8]> = use_site;
        let _: Box<[u8]> = profile;
        let _: u64 = actual_count;
        let _: u8 = call_kind;
        let _: u8 = reason;
        let _: u8 = basis;
        let _: M20CardinalityV1 = cardinality;
        let _: M20EvidenceV1 = evidence;
    };

    let _: fn(M20CardinalityV1) = |value| match value {
        M20CardinalityV1::NoFamilyMax => {}
        M20CardinalityV1::AtMost(field0) => {
            let _: u64 = field0;
        }
    };

    let _: fn(M20EvidenceV1) = |value| match value {
        M20EvidenceV1::Multiplicity {
            candidates,
            expected_count,
        } => {
            let _: Box<[Box<[u8]>]> = candidates;
            let _: u64 = expected_count;
        }
        M20EvidenceV1::Ordinary {
            construction,
            transport,
            checked_absences,
            called_helper,
            source_associations,
        } => {
            let _: Option<Box<[u8]>> = construction;
            let _: Option<Box<[u8]>> = transport;
            let _: Box<[Box<[u8]>]> = checked_absences;
            let _: Box<[u8]> = called_helper;
            let _: Box<[Box<[u8]>]> = source_associations;
        }
        M20EvidenceV1::Traversal {
            recognition,
            shape,
            protocol,
            source_origins,
        } => {
            let _: Box<[Box<[u8]>]> = recognition;
            let _: Box<[u8]> = shape;
            let _: Box<[u8]> = protocol;
            let _: Box<[Box<[u8]>]> = source_origins;
        }
    };

    let _: fn(EvidenceVisitV1) = |value| {
        let EvidenceVisitV1 { owner, node, path } = value;
        let _: DefId = owner;
        let _: MonoCatId = node;
        let _: Box<[u16]> = path;
    };

    let _: fn(FlowKnowledgeV1) = |value| match value {
        FlowKnowledgeV1::NoFlowYet => {}
        FlowKnowledgeV1::Known(field0) => {
            let _: HistoryHandleV1 = field0;
        }
        FlowKnowledgeV1::Unknown { history } => {
            let _: Option<HistoryHandleV1> = history;
        }
        FlowKnowledgeV1::Conflict { left, right } => {
            let _: HistoryHandleV1 = left;
            let _: HistoryHandleV1 = right;
        }
    };

    let _: fn(SourceOccurrenceKeyV1) = |value| {
        let SourceOccurrenceKeyV1 { owner, path } = value;
        let _: Box<[u8]> = owner;
        let _: Box<[u16]> = path;
    };

    let _: fn(SourceStructuralCensusPlaceholdersV5) = |value| {
        let SourceStructuralCensusPlaceholdersV5 {
            occurrences,
            path_ordinals,
        } = value;
        let _: usize = occurrences;
        let _: usize = path_ordinals;
    };

    let _: fn(I2bDTopologyReadinessV2) = |value| {
        let I2bDTopologyReadinessV2 {
            records,
            path_components,
            graph_edges,
            scc_vertices,
            scc_edges,
            canonical_bytes,
            aggregate_work,
            reconstruction_work,
            total_records_minted,
            peak_live_authority_records,
            family_work,
        } = value;
        let _: usize = records;
        let _: usize = path_components;
        let _: usize = graph_edges;
        let _: usize = scc_vertices;
        let _: usize = scc_edges;
        let _: usize = canonical_bytes;
        let _: usize = aggregate_work;
        let _: usize = reconstruction_work;
        let _: usize = total_records_minted;
        let _: usize = peak_live_authority_records;
        let _: I2bDResourceVectorV1 = family_work;
    };

    let _: fn(StableCallableTopologyReadinessRecordIdentityV2) = |value| {
        let StableCallableTopologyReadinessRecordIdentityV2 { inner } = value;
        let _: StableCanonicalIdentityV1 = inner;
    };

    let _: fn(CallableTopologyReadinessRecordV2) = |value| {
        let CallableTopologyReadinessRecordV2 {
            counters,
            canonical_bytes,
            identity,
        } = value;
        let _: I2bDTopologyReadinessV2 = counters;
        let _: Box<[u8]> = canonical_bytes;
        let _: StableCallableTopologyReadinessRecordIdentityV2 = identity;
    };

    let _: fn(PrivateI2paReconstructionRootV2) = |value| match value {
        PrivateI2paReconstructionRootV2::Baseline(field0) => {
            let _: StableCanonicalIdentityV1 = field0;
        }
        PrivateI2paReconstructionRootV2::EntryV1(field0) => {
            let _: StableCanonicalIdentityV1 = field0;
        }
    };

    let _: fn(PrivateI2paReconstructionWitnessV2) = |value| {
        let PrivateI2paReconstructionWitnessV2 {
            source,
            exact,
            behavior,
            binding,
            indexes,
            frozen_reconstruction,
            relationship,
            identity,
        } = value;
        let _: EligibleTopologyRootV1 = source;
        let _: ExactSourceWitnessRootV1 = exact;
        let _: StableCallableBehaviorTopologyWitnessIdentityV1 = behavior;
        let _: SourceBehaviorBindingRootV1 = binding;
        let _: StablePrivateI2paDerivedIndexesIdentityV1 = indexes;
        let _: ReconstructionWitnessRootV1 = frozen_reconstruction;
        let _: SourceReconstructionRelationshipRootV1 = relationship;
        let _: PrivateI2paReconstructionRootV2 = identity;
    };

    let _: fn(PrivateI2paValidationAdjunctsV2) = |value| {
        let PrivateI2paValidationAdjunctsV2 {
            frozen_adjuncts,
            frozen_reconstruction,
            relationship,
            derived_indexes,
            readiness,
            reconstruction,
        } = value;
        let _: PrivateCallableTopologyV5ValidationAdjunctsV1 = frozen_adjuncts;
        let _: IndependentReconstructionReportV1 = frozen_reconstruction;
        let _: SourceReconstructionRelationshipV1 = relationship;
        let _: PrivateI2paDerivedIndexesV1 = derived_indexes;
        let _: PrivateI2paReadinessRecordV1 = readiness;
        let _: PrivateI2paReconstructionWitnessV2 = reconstruction;
    };

    let _: fn(SealedBlockedCallableTopologyV5AuthorityV2) = |value| {
        let SealedBlockedCallableTopologyV5AuthorityV2 {
            core,
            eligibility_profile,
            blockers,
            identity,
            frozen_adjuncts,
            reconstruction,
            relationship,
        } = value;
        let _: PrivateCallableTopologyV5AssemblyCore = core;
        let _: CallableTopologyEligibilityProfileV1 = eligibility_profile;
        let _: Box<[CallableTopologyBlockerV1]> = blockers;
        let _: BlockedTopologyRootV1 = identity;
        let _: PrivateCallableTopologyV5ValidationAdjunctsV1 = frozen_adjuncts;
        let _: IndependentReconstructionReportV1 = reconstruction;
        let _: SourceReconstructionRelationshipV1 = relationship;
    };

    let _: fn(C12ErrorV1) = |value| match value {
        C12ErrorV1::ProtectedFeedUnavailable { receiver } => {
            let _: C12ReceiverV1 = receiver;
        }
        C12ErrorV1::SourcePopulationUnavailable { context_kind } => {
            let _: u8 = context_kind;
        }
        C12ErrorV1::ModeMismatch => {}
        C12ErrorV1::SchemaMismatch { schema } => {
            let _: u32 = schema;
        }
        C12ErrorV1::ClosedTag { section, tag } => {
            let _: u8 = section;
            let _: u8 = tag;
        }
        C12ErrorV1::Framing { offset } => {
            let _: usize = offset;
        }
        C12ErrorV1::CanonicalLengthOverflow { operand } => {
            let _: C12WidthOperandV1 = operand;
        }
        C12ErrorV1::ExtentMismatch {
            operand,
            expected,
            actual,
        } => {
            let _: C12WidthOperandV1 = operand;
            let _: usize = expected;
            let _: usize = actual;
        }
        C12ErrorV1::PopulationMismatch { section, family } => {
            let _: u8 = section;
            let _: u8 = family;
        }
        C12ErrorV1::AssociationMismatch { kind } => {
            let _: u8 = kind;
        }
        C12ErrorV1::NativeOutcomeMismatch => {}
        C12ErrorV1::CaptureConsistency { helper, slot } => {
            let _: DefId = helper;
            let _: usize = slot;
        }
        C12ErrorV1::CaptureConvergence { round } => {
            let _: usize = round;
        }
        C12ErrorV1::ProviderUnavailable { owner, node } => {
            let _: DefId = owner;
            let _: MonoCatId = node;
        }
        C12ErrorV1::FlowShapeMismatch { owner, node } => {
            let _: DefId = owner;
            let _: MonoCatId = node;
        }
        C12ErrorV1::StaticEvidenceSurvived { owner, node } => {
            let _: DefId = owner;
            let _: MonoCatId = node;
        }
        C12ErrorV1::M20EvidenceMismatch => {}
        C12ErrorV1::Metadata(field0) => {
            let _: MetaErrorV1 = field0;
        }
        C12ErrorV1::SourceAuthority(field0) => {
            let _: I1Error = field0;
        }
        C12ErrorV1::SourceScan(field0) => {
            let _: ScanFailure = field0;
        }
        C12ErrorV1::Provider(field0) => {
            let _: CallableMaterializationError = field0;
        }
        C12ErrorV1::StableDigestCollision => {}
        C12ErrorV1::ReceiverScope(field0) => {
            let _: I3aResourceErrorV1 = field0;
        }
        C12ErrorV1::DomainMismatch => {}
        C12ErrorV1::RuleProfileMismatch => {}
        C12ErrorV1::AllocationInterrupted { operand } => {
            let _: C12WidthOperandV1 = operand;
        }
        C12ErrorV1::Native(field0) => {
            let _: I2bDTopologyError = field0;
        }
        C12ErrorV1::Origin(field0) => {
            let _: I2bOriginError = field0;
        }
    };

    let _: fn(C12ReceiverV1) = |value| match value {
        C12ReceiverV1::Producer4a => {}
        C12ReceiverV1::Consume => {}
        C12ReceiverV1::EligibleFinalizer => {}
        C12ReceiverV1::BlockedReturn => {}
        C12ReceiverV1::PIndependent => {}
        C12ReceiverV1::I3aEntry => {}
        C12ReceiverV1::I3aVerify => {}
    };

    let _: fn(C12WidthOperandV1) = |value| match value {
        C12WidthOperandV1::ContextCount => {}
        C12WidthOperandV1::AssociationCount => {}
        C12WidthOperandV1::FamilyCount => {}
        C12WidthOperandV1::BlockerCount => {}
        C12WidthOperandV1::KeyBytes => {}
        C12WidthOperandV1::ValueBytes => {}
        C12WidthOperandV1::ProtocolBytes => {}
        C12WidthOperandV1::StructuralPath => {}
        C12WidthOperandV1::MemberPath => {}
        C12WidthOperandV1::RootBytes => {}
        C12WidthOperandV1::OutcomeBytes => {}
        C12WidthOperandV1::RuleBytes => {}
        C12WidthOperandV1::RelationshipPayload => {}
        C12WidthOperandV1::TokenCapacity => {}
        C12WidthOperandV1::NativeExpected => {}
        C12WidthOperandV1::PEnvelope => {}
        C12WidthOperandV1::Readiness => {}
    };

    let _: fn(I3aSourceCheckFailureV1) = |value| match value {
        I3aSourceCheckFailureV1::Existing(field0) => {
            let _: I3aResourceErrorV1 = field0;
        }
        I3aSourceCheckFailureV1::Relationship(field0) => {
            let _: C12ErrorV1 = field0;
        }
    };
    [
        row::<ContextRowV1>("C12::ContextRowV1"),
        row::<AssociationRowV1>("C12::AssociationRowV1"),
        row::<RelationshipFamilyV1>("C12::RelationshipFamilyV1"),
        row::<ComponentRootsV1>("C12::ComponentRootsV1"),
        row::<RuleProfileContextV1>("C12::RuleProfileContextV1"),
        row::<RelationshipTableV1>("C12::RelationshipTableV1"),
        row::<TokenV1>("C12::TokenV1"),
        row::<ParserStateV1>("C12::ParserStateV1"),
        row::<SourceReconstructionRelationshipV1>("C12::SourceReconstructionRelationshipV1"),
        row::<SourceReconstructionRelationshipRootV1>(
            "C12::SourceReconstructionRelationshipRootV1",
        ),
        row::<CheckedRelationshipPayloadV1>("C12::CheckedRelationshipPayloadV1"),
        row::<C12CheckedOutcomeV1>("C12::C12CheckedOutcomeV1"),
        row::<NativeExpectedV1>("C12::NativeExpectedV1"),
        row::<ReplaySelectionV1>("C12::ReplaySelectionV1"),
        row::<ProtectedSourceReplayV1<'static, 'static>>("C12::ProtectedSourceReplayV1<'s,'p>"),
        row::<RelationshipExtentV1>("C12::RelationshipExtentV1"),
        row::<BoundaryVectorV1>("C12::BoundaryVectorV1"),
        row::<InheritedProgramSizePlaceholdersV5>("C12::InheritedProgramSizePlaceholdersV5"),
        row::<FlowHandleV1>("C12::FlowHandleV1"),
        row::<HistoryHandleV1>("C12::HistoryHandleV1"),
        row::<FlowNodeV1>("C12::FlowNodeV1"),
        row::<FlowArenaV1>("C12::FlowArenaV1"),
        row::<HistoryNodeV1>("C12::HistoryNodeV1"),
        row::<ProviderSeedV1>("C12::ProviderSeedV1"),
        row::<HistoryArenaV1>("C12::HistoryArenaV1"),
        row::<FlowFrameV1>("C12::FlowFrameV1"),
        row::<ConvertFrameV1<'static>>("C12::ConvertFrameV1<'a>"),
        row::<FlowLookupRowV1>("C12::FlowLookupRowV1"),
        row::<CaptureSiteV1>("C12::CaptureSiteV1"),
        row::<CaptureRoundV1>("C12::CaptureRoundV1"),
        row::<M20RowV1>("C12::M20RowV1"),
        row::<M20CardinalityV1>("C12::M20CardinalityV1"),
        row::<M20EvidenceV1>("C12::M20EvidenceV1"),
        row::<EvidenceVisitV1>("C12::EvidenceVisitV1"),
        row::<FlowKnowledgeV1>("C12::FlowKnowledgeV1"),
        row::<SourceOccurrenceKeyV1>("C12::SourceOccurrenceKeyV1"),
        row::<SourceStructuralCensusPlaceholdersV5>("C12::SourceStructuralCensusPlaceholdersV5"),
        row::<I2bDTopologyReadinessV2>("C12::I2bDTopologyReadinessV2"),
        row::<StableCallableTopologyReadinessRecordIdentityV2>(
            "C12::StableCallableTopologyReadinessRecordIdentityV2",
        ),
        row::<CallableTopologyReadinessRecordV2>("C12::CallableTopologyReadinessRecordV2"),
        row::<PrivateI2paReconstructionRootV2>("C12::PrivateI2paReconstructionRootV2"),
        row::<PrivateI2paReconstructionWitnessV2>("C12::PrivateI2paReconstructionWitnessV2"),
        row::<PrivateI2paValidationAdjunctsV2>("C12::PrivateI2paValidationAdjunctsV2"),
        row::<SealedBlockedCallableTopologyV5AuthorityV2>(
            "C12::SealedBlockedCallableTopologyV5AuthorityV2",
        ),
        row::<C12ErrorV1>("C12::C12ErrorV1"),
        row::<C12ReceiverV1>("C12::C12ReceiverV1"),
        row::<C12WidthOperandV1>("C12::C12WidthOperandV1"),
        row::<I3aSourceCheckFailureV1>("C12::I3aSourceCheckFailureV1"),
    ]
}

#[cfg(test)]
pub(super) fn actual_field_tokens()
-> &'static [(&'static str, &'static str, &'static str, &'static str)] {
    &[
        ("C12::ContextRowV1", "struct", "kind", stringify!(u8)),
        ("C12::ContextRowV1", "struct", "key", stringify!(Box<[u8]>)),
        (
            "C12::ContextRowV1",
            "struct",
            "value",
            stringify!(Box<[u8]>),
        ),
        ("C12::AssociationRowV1", "struct", "kind", stringify!(u8)),
        (
            "C12::AssociationRowV1",
            "struct",
            "key",
            stringify!(Box<[u8]>),
        ),
        (
            "C12::AssociationRowV1",
            "struct",
            "value",
            stringify!(Box<[u8]>),
        ),
        (
            "C12::AssociationRowV1",
            "struct",
            "native",
            stringify!(Box<[u8]>),
        ),
        ("C12::RelationshipFamilyV1", "struct", "tag", stringify!(u8)),
        (
            "C12::RelationshipFamilyV1",
            "struct",
            "records",
            stringify!(Box<[Box<[u8]>]>),
        ),
        (
            "C12::ComponentRootsV1",
            "struct",
            "slots",
            stringify!(Box<[Box<[u8]>; 11]>),
        ),
        (
            "C12::RuleProfileContextV1",
            "struct",
            "bytes",
            stringify!(Box<[u8]>),
        ),
        (
            "C12::RelationshipTableV1",
            "struct",
            "mode",
            stringify!(EntryDerivationModeV1),
        ),
        (
            "C12::RelationshipTableV1",
            "struct",
            "authority_kind",
            stringify!(u8),
        ),
        (
            "C12::RelationshipTableV1",
            "struct",
            "rule",
            stringify!(RuleProfileContextV1),
        ),
        (
            "C12::RelationshipTableV1",
            "struct",
            "contexts",
            stringify!(Box<[ContextRowV1]>),
        ),
        (
            "C12::RelationshipTableV1",
            "struct",
            "associations",
            stringify!(Box<[AssociationRowV1]>),
        ),
        (
            "C12::RelationshipTableV1",
            "struct",
            "outcome_kind",
            stringify!(u8),
        ),
        (
            "C12::RelationshipTableV1",
            "struct",
            "outcome",
            stringify!(Box<[u8]>),
        ),
        (
            "C12::RelationshipTableV1",
            "struct",
            "roots",
            stringify!(ComponentRootsV1),
        ),
        (
            "C12::RelationshipTableV1",
            "struct",
            "families",
            stringify!(Box<[RelationshipFamilyV1]>),
        ),
        (
            "C12::RelationshipTableV1",
            "struct",
            "blockers",
            stringify!(Box<[Box<[u8]>]>),
        ),
        ("C12::TokenV1", "struct", "kind", stringify!(u8)),
        ("C12::TokenV1", "struct", "offset", stringify!(usize)),
        ("C12::TokenV1", "struct", "length", stringify!(usize)),
        ("C12::ParserStateV1", "struct", "cursor", stringify!(usize)),
        ("C12::ParserStateV1", "struct", "phase", stringify!(u8)),
        ("C12::ParserStateV1", "struct", "family", stringify!(u8)),
        ("C12::ParserStateV1", "struct", "remaining", stringify!(u64)),
        (
            "C12::ParserStateV1",
            "struct",
            "mode",
            stringify!(EntryDerivationModeV1),
        ),
        (
            "C12::SourceReconstructionRelationshipV1",
            "struct",
            "root",
            stringify!(SourceReconstructionRelationshipRootV1),
        ),
        (
            "C12::SourceReconstructionRelationshipRootV1",
            "Baseline",
            "0",
            stringify!(StableCanonicalIdentityV1),
        ),
        (
            "C12::SourceReconstructionRelationshipRootV1",
            "EntryV1",
            "0",
            stringify!(StableCanonicalIdentityV1),
        ),
        (
            "C12::CheckedRelationshipPayloadV1",
            "struct",
            "payload",
            stringify!(Vec<u8>),
        ),
        (
            "C12::CheckedRelationshipPayloadV1",
            "struct",
            "mode",
            stringify!(EntryDerivationModeV1),
        ),
        (
            "C12::C12CheckedOutcomeV1",
            "struct",
            "native",
            stringify!(NativeProspectiveCallableTopologyV5Outcome),
        ),
        (
            "C12::C12CheckedOutcomeV1",
            "struct",
            "reconstruction",
            stringify!(IndependentReconstructionReportV1),
        ),
        (
            "C12::C12CheckedOutcomeV1",
            "struct",
            "relationship",
            stringify!(SourceReconstructionRelationshipV1),
        ),
        (
            "C12::NativeExpectedV1",
            "struct",
            "native",
            stringify!(NativeProspectiveCallableTopologyV5Outcome),
        ),
        (
            "C12::NativeExpectedV1",
            "struct",
            "reconstruction",
            stringify!(IndependentReconstructionReportV1),
        ),
        (
            "C12::ReplaySelectionV1",
            "struct",
            "mode",
            stringify!(EntryDerivationModeV1),
        ),
        (
            "C12::ReplaySelectionV1",
            "struct",
            "profile",
            stringify!(complete::SelectedProfile),
        ),
        (
            "C12::ReplaySelectionV1",
            "struct",
            "source_mode",
            stringify!(PrivateI2paSourceModeV1),
        ),
        (
            "C12::ProtectedSourceReplayV1<'s,'p>",
            "struct",
            "module",
            stringify!(&'s MonoCatModule),
        ),
        (
            "C12::ProtectedSourceReplayV1<'s,'p>",
            "struct",
            "selection",
            stringify!(&'p ReplaySelectionV1),
        ),
        (
            "C12::RelationshipExtentV1",
            "struct",
            "nctx",
            stringify!(usize),
        ),
        (
            "C12::RelationshipExtentV1",
            "struct",
            "nassoc",
            stringify!(usize),
        ),
        (
            "C12::RelationshipExtentV1",
            "struct",
            "family_counts",
            stringify!([usize; 19]),
        ),
        (
            "C12::RelationshipExtentV1",
            "struct",
            "nblk",
            stringify!(usize),
        ),
        (
            "C12::RelationshipExtentV1",
            "struct",
            "context_bytes",
            stringify!(usize),
        ),
        (
            "C12::RelationshipExtentV1",
            "struct",
            "association_bytes",
            stringify!(usize),
        ),
        (
            "C12::RelationshipExtentV1",
            "struct",
            "family_bytes",
            stringify!([usize; 19]),
        ),
        (
            "C12::RelationshipExtentV1",
            "struct",
            "root_bytes",
            stringify!([usize; 11]),
        ),
        (
            "C12::RelationshipExtentV1",
            "struct",
            "rule_bytes",
            stringify!(usize),
        ),
        (
            "C12::RelationshipExtentV1",
            "struct",
            "outcome_bytes",
            stringify!(usize),
        ),
        (
            "C12::RelationshipExtentV1",
            "struct",
            "blocker_bytes",
            stringify!(usize),
        ),
        (
            "C12::RelationshipExtentV1",
            "struct",
            "upper_payload_bytes",
            stringify!(usize),
        ),
        (
            "C12::RelationshipExtentV1",
            "struct",
            "context_kind_counts",
            stringify!([usize; 7]),
        ),
        (
            "C12::RelationshipExtentV1",
            "struct",
            "association_kind_counts",
            stringify!([usize; 9]),
        ),
        (
            "C12::BoundaryVectorV1",
            "struct",
            "values",
            stringify!(Box<[usize; 11]>),
        ),
        (
            "C12::InheritedProgramSizePlaceholdersV5",
            "struct",
            "definitions",
            stringify!(usize),
        ),
        (
            "C12::InheritedProgramSizePlaceholdersV5",
            "struct",
            "candidate_edges",
            stringify!(usize),
        ),
        (
            "C12::InheritedProgramSizePlaceholdersV5",
            "struct",
            "traversal_candidate_edges",
            stringify!(usize),
        ),
        (
            "C12::InheritedProgramSizePlaceholdersV5",
            "struct",
            "semantic_depth",
            stringify!(usize),
        ),
        (
            "C12::InheritedProgramSizePlaceholdersV5",
            "struct",
            "generated_flow_depth",
            stringify!(usize),
        ),
        ("C12::FlowHandleV1", "struct", "index", stringify!(usize)),
        ("C12::HistoryHandleV1", "struct", "index", stringify!(usize)),
        ("C12::FlowNodeV1", "Absent", "-", "unit"),
        ("C12::FlowNodeV1", "NonCallable", "-", "unit"),
        (
            "C12::FlowNodeV1",
            "Callable",
            "protocol",
            stringify!(CallableEntrySignatureId),
        ),
        (
            "C12::FlowNodeV1",
            "Callable",
            "knowledge",
            stringify!(FlowKnowledgeV1),
        ),
        ("C12::FlowNodeV1", "Product", "first", stringify!(usize)),
        ("C12::FlowNodeV1", "Product", "len", stringify!(usize)),
        ("C12::FlowNodeV1", "Sum", "first", stringify!(usize)),
        ("C12::FlowNodeV1", "Sum", "len", stringify!(usize)),
        (
            "C12::FlowArenaV1",
            "struct",
            "nodes",
            stringify!(Box<[FlowNodeV1]>),
        ),
        (
            "C12::FlowArenaV1",
            "struct",
            "children",
            stringify!(Box<[FlowHandleV1]>),
        ),
        (
            "C12::FlowArenaV1",
            "struct",
            "initialized_nodes",
            stringify!(usize),
        ),
        (
            "C12::FlowArenaV1",
            "struct",
            "initialized_children",
            stringify!(usize),
        ),
        ("C12::HistoryNodeV1", "Seed", "provider", stringify!(usize)),
        (
            "C12::HistoryNodeV1",
            "Seed",
            "component_first",
            stringify!(usize),
        ),
        (
            "C12::HistoryNodeV1",
            "Seed",
            "component_len",
            stringify!(usize),
        ),
        (
            "C12::HistoryNodeV1",
            "Join",
            "occurrence",
            stringify!(usize),
        ),
        (
            "C12::HistoryNodeV1",
            "Join",
            "component_first",
            stringify!(usize),
        ),
        (
            "C12::HistoryNodeV1",
            "Join",
            "component_len",
            stringify!(usize),
        ),
        (
            "C12::HistoryNodeV1",
            "Join",
            "left",
            stringify!(HistoryHandleV1),
        ),
        (
            "C12::HistoryNodeV1",
            "Join",
            "right",
            stringify!(HistoryHandleV1),
        ),
        (
            "C12::HistoryNodeV1",
            "Conflict",
            "occurrence",
            stringify!(usize),
        ),
        (
            "C12::HistoryNodeV1",
            "Conflict",
            "component_first",
            stringify!(usize),
        ),
        (
            "C12::HistoryNodeV1",
            "Conflict",
            "component_len",
            stringify!(usize),
        ),
        (
            "C12::HistoryNodeV1",
            "Conflict",
            "left",
            stringify!(HistoryHandleV1),
        ),
        (
            "C12::HistoryNodeV1",
            "Conflict",
            "right",
            stringify!(HistoryHandleV1),
        ),
        ("C12::ProviderSeedV1", "struct", "kind", stringify!(u8)),
        (
            "C12::ProviderSeedV1",
            "struct",
            "source_key",
            stringify!(Box<[u8]>),
        ),
        (
            "C12::ProviderSeedV1",
            "struct",
            "source_value",
            stringify!(Box<[u8]>),
        ),
        (
            "C12::ProviderSeedV1",
            "struct",
            "protocol",
            stringify!(Box<[u8]>),
        ),
        (
            "C12::ProviderSeedV1",
            "struct",
            "source_path",
            stringify!(Box<[u16]>),
        ),
        (
            "C12::HistoryArenaV1",
            "struct",
            "nodes",
            stringify!(Box<[HistoryNodeV1]>),
        ),
        (
            "C12::HistoryArenaV1",
            "struct",
            "component_paths",
            stringify!(Box<[usize]>),
        ),
        (
            "C12::HistoryArenaV1",
            "struct",
            "source_paths",
            stringify!(Box<[u16]>),
        ),
        (
            "C12::HistoryArenaV1",
            "struct",
            "providers",
            stringify!(Box<[ProviderSeedV1]>),
        ),
        (
            "C12::HistoryArenaV1",
            "struct",
            "initialized",
            stringify!(usize),
        ),
        (
            "C12::HistoryArenaV1",
            "struct",
            "occurrences",
            stringify!(Box<[SourceOccurrenceKeyV1]>),
        ),
        ("C12::FlowFrameV1", "struct", "node", stringify!(MonoCatId)),
        (
            "C12::FlowFrameV1",
            "struct",
            "next_child",
            stringify!(usize),
        ),
        ("C12::FlowFrameV1", "struct", "phase", stringify!(u8)),
        (
            "C12::FlowFrameV1",
            "struct",
            "input",
            stringify!(Option<FlowHandleV1>),
        ),
        (
            "C12::FlowFrameV1",
            "struct",
            "first_return",
            stringify!(Option<FlowHandleV1>),
        ),
        (
            "C12::FlowFrameV1",
            "struct",
            "second_return",
            stringify!(Option<FlowHandleV1>),
        ),
        (
            "C12::FlowFrameV1",
            "struct",
            "path_length",
            stringify!(usize),
        ),
        (
            "C12::ConvertFrameV1<'a>",
            "struct",
            "shape",
            stringify!(&'a CandidateFlowTree),
        ),
        (
            "C12::ConvertFrameV1<'a>",
            "struct",
            "next_child",
            stringify!(usize),
        ),
        (
            "C12::ConvertFrameV1<'a>",
            "struct",
            "first_child",
            stringify!(usize),
        ),
        (
            "C12::ConvertFrameV1<'a>",
            "struct",
            "path_length",
            stringify!(usize),
        ),
        ("C12::FlowLookupRowV1", "struct", "owner", stringify!(DefId)),
        (
            "C12::FlowLookupRowV1",
            "struct",
            "path",
            stringify!(Box<[u16]>),
        ),
        (
            "C12::FlowLookupRowV1",
            "struct",
            "ordinal",
            stringify!(usize),
        ),
        (
            "C12::FlowLookupRowV1",
            "struct",
            "provider",
            stringify!(usize),
        ),
        ("C12::CaptureSiteV1", "struct", "owner", stringify!(DefId)),
        (
            "C12::CaptureSiteV1",
            "struct",
            "node",
            stringify!(MonoCatId),
        ),
        ("C12::CaptureSiteV1", "struct", "helper", stringify!(DefId)),
        (
            "C12::CaptureSiteV1",
            "struct",
            "captures",
            stringify!(Box<[BoundId]>),
        ),
        (
            "C12::CaptureSiteV1",
            "struct",
            "authorities",
            stringify!(Box<[CaptureSourceAuthority]>),
        ),
        (
            "C12::CaptureRoundV1",
            "struct",
            "helpers",
            stringify!(BTreeMap<DefId, Vec<SemanticFlowTree>>),
        ),
        (
            "C12::CaptureRoundV1",
            "struct",
            "changed",
            stringify!(BTreeSet<DefId>),
        ),
        ("C12::CaptureRoundV1", "struct", "round", stringify!(usize)),
        (
            "C12::M20RowV1",
            "struct",
            "invocation",
            stringify!(Box<[u8]>),
        ),
        ("C12::M20RowV1", "struct", "use_site", stringify!(Box<[u8]>)),
        ("C12::M20RowV1", "struct", "profile", stringify!(Box<[u8]>)),
        ("C12::M20RowV1", "struct", "actual_count", stringify!(u64)),
        ("C12::M20RowV1", "struct", "call_kind", stringify!(u8)),
        ("C12::M20RowV1", "struct", "reason", stringify!(u8)),
        ("C12::M20RowV1", "struct", "basis", stringify!(u8)),
        (
            "C12::M20RowV1",
            "struct",
            "cardinality",
            stringify!(M20CardinalityV1),
        ),
        (
            "C12::M20RowV1",
            "struct",
            "evidence",
            stringify!(M20EvidenceV1),
        ),
        ("C12::M20CardinalityV1", "NoFamilyMax", "-", "unit"),
        ("C12::M20CardinalityV1", "AtMost", "0", stringify!(u64)),
        (
            "C12::M20EvidenceV1",
            "Multiplicity",
            "candidates",
            stringify!(Box<[Box<[u8]>]>),
        ),
        (
            "C12::M20EvidenceV1",
            "Multiplicity",
            "expected_count",
            stringify!(u64),
        ),
        (
            "C12::M20EvidenceV1",
            "Ordinary",
            "construction",
            stringify!(Option<Box<[u8]>>),
        ),
        (
            "C12::M20EvidenceV1",
            "Ordinary",
            "transport",
            stringify!(Option<Box<[u8]>>),
        ),
        (
            "C12::M20EvidenceV1",
            "Ordinary",
            "checked_absences",
            stringify!(Box<[Box<[u8]>]>),
        ),
        (
            "C12::M20EvidenceV1",
            "Ordinary",
            "called_helper",
            stringify!(Box<[u8]>),
        ),
        (
            "C12::M20EvidenceV1",
            "Ordinary",
            "source_associations",
            stringify!(Box<[Box<[u8]>]>),
        ),
        (
            "C12::M20EvidenceV1",
            "Traversal",
            "recognition",
            stringify!(Box<[Box<[u8]>]>),
        ),
        (
            "C12::M20EvidenceV1",
            "Traversal",
            "shape",
            stringify!(Box<[u8]>),
        ),
        (
            "C12::M20EvidenceV1",
            "Traversal",
            "protocol",
            stringify!(Box<[u8]>),
        ),
        (
            "C12::M20EvidenceV1",
            "Traversal",
            "source_origins",
            stringify!(Box<[Box<[u8]>]>),
        ),
        ("C12::EvidenceVisitV1", "struct", "owner", stringify!(DefId)),
        (
            "C12::EvidenceVisitV1",
            "struct",
            "node",
            stringify!(MonoCatId),
        ),
        (
            "C12::EvidenceVisitV1",
            "struct",
            "path",
            stringify!(Box<[u16]>),
        ),
        ("C12::FlowKnowledgeV1", "NoFlowYet", "-", "unit"),
        (
            "C12::FlowKnowledgeV1",
            "Known",
            "0",
            stringify!(HistoryHandleV1),
        ),
        (
            "C12::FlowKnowledgeV1",
            "Unknown",
            "history",
            stringify!(Option<HistoryHandleV1>),
        ),
        (
            "C12::FlowKnowledgeV1",
            "Conflict",
            "left",
            stringify!(HistoryHandleV1),
        ),
        (
            "C12::FlowKnowledgeV1",
            "Conflict",
            "right",
            stringify!(HistoryHandleV1),
        ),
        (
            "C12::SourceOccurrenceKeyV1",
            "struct",
            "owner",
            stringify!(Box<[u8]>),
        ),
        (
            "C12::SourceOccurrenceKeyV1",
            "struct",
            "path",
            stringify!(Box<[u16]>),
        ),
        (
            "C12::SourceStructuralCensusPlaceholdersV5",
            "struct",
            "occurrences",
            stringify!(usize),
        ),
        (
            "C12::SourceStructuralCensusPlaceholdersV5",
            "struct",
            "path_ordinals",
            stringify!(usize),
        ),
        (
            "C12::I2bDTopologyReadinessV2",
            "struct",
            "records",
            stringify!(usize),
        ),
        (
            "C12::I2bDTopologyReadinessV2",
            "struct",
            "path_components",
            stringify!(usize),
        ),
        (
            "C12::I2bDTopologyReadinessV2",
            "struct",
            "graph_edges",
            stringify!(usize),
        ),
        (
            "C12::I2bDTopologyReadinessV2",
            "struct",
            "scc_vertices",
            stringify!(usize),
        ),
        (
            "C12::I2bDTopologyReadinessV2",
            "struct",
            "scc_edges",
            stringify!(usize),
        ),
        (
            "C12::I2bDTopologyReadinessV2",
            "struct",
            "canonical_bytes",
            stringify!(usize),
        ),
        (
            "C12::I2bDTopologyReadinessV2",
            "struct",
            "aggregate_work",
            stringify!(usize),
        ),
        (
            "C12::I2bDTopologyReadinessV2",
            "struct",
            "reconstruction_work",
            stringify!(usize),
        ),
        (
            "C12::I2bDTopologyReadinessV2",
            "struct",
            "total_records_minted",
            stringify!(usize),
        ),
        (
            "C12::I2bDTopologyReadinessV2",
            "struct",
            "peak_live_authority_records",
            stringify!(usize),
        ),
        (
            "C12::I2bDTopologyReadinessV2",
            "struct",
            "family_work",
            stringify!(I2bDResourceVectorV1),
        ),
        (
            "C12::StableCallableTopologyReadinessRecordIdentityV2",
            "struct",
            "inner",
            stringify!(StableCanonicalIdentityV1),
        ),
        (
            "C12::CallableTopologyReadinessRecordV2",
            "struct",
            "counters",
            stringify!(I2bDTopologyReadinessV2),
        ),
        (
            "C12::CallableTopologyReadinessRecordV2",
            "struct",
            "canonical_bytes",
            stringify!(Box<[u8]>),
        ),
        (
            "C12::CallableTopologyReadinessRecordV2",
            "struct",
            "identity",
            stringify!(StableCallableTopologyReadinessRecordIdentityV2),
        ),
        (
            "C12::PrivateI2paReconstructionRootV2",
            "Baseline",
            "0",
            stringify!(StableCanonicalIdentityV1),
        ),
        (
            "C12::PrivateI2paReconstructionRootV2",
            "EntryV1",
            "0",
            stringify!(StableCanonicalIdentityV1),
        ),
        (
            "C12::PrivateI2paReconstructionWitnessV2",
            "struct",
            "source",
            stringify!(EligibleTopologyRootV1),
        ),
        (
            "C12::PrivateI2paReconstructionWitnessV2",
            "struct",
            "exact",
            stringify!(ExactSourceWitnessRootV1),
        ),
        (
            "C12::PrivateI2paReconstructionWitnessV2",
            "struct",
            "behavior",
            stringify!(StableCallableBehaviorTopologyWitnessIdentityV1),
        ),
        (
            "C12::PrivateI2paReconstructionWitnessV2",
            "struct",
            "binding",
            stringify!(SourceBehaviorBindingRootV1),
        ),
        (
            "C12::PrivateI2paReconstructionWitnessV2",
            "struct",
            "indexes",
            stringify!(StablePrivateI2paDerivedIndexesIdentityV1),
        ),
        (
            "C12::PrivateI2paReconstructionWitnessV2",
            "struct",
            "frozen_reconstruction",
            stringify!(ReconstructionWitnessRootV1),
        ),
        (
            "C12::PrivateI2paReconstructionWitnessV2",
            "struct",
            "relationship",
            stringify!(SourceReconstructionRelationshipRootV1),
        ),
        (
            "C12::PrivateI2paReconstructionWitnessV2",
            "struct",
            "identity",
            stringify!(PrivateI2paReconstructionRootV2),
        ),
        (
            "C12::PrivateI2paValidationAdjunctsV2",
            "struct",
            "frozen_adjuncts",
            stringify!(PrivateCallableTopologyV5ValidationAdjunctsV1),
        ),
        (
            "C12::PrivateI2paValidationAdjunctsV2",
            "struct",
            "frozen_reconstruction",
            stringify!(IndependentReconstructionReportV1),
        ),
        (
            "C12::PrivateI2paValidationAdjunctsV2",
            "struct",
            "relationship",
            stringify!(SourceReconstructionRelationshipV1),
        ),
        (
            "C12::PrivateI2paValidationAdjunctsV2",
            "struct",
            "derived_indexes",
            stringify!(PrivateI2paDerivedIndexesV1),
        ),
        (
            "C12::PrivateI2paValidationAdjunctsV2",
            "struct",
            "readiness",
            stringify!(PrivateI2paReadinessRecordV1),
        ),
        (
            "C12::PrivateI2paValidationAdjunctsV2",
            "struct",
            "reconstruction",
            stringify!(PrivateI2paReconstructionWitnessV2),
        ),
        (
            "C12::SealedBlockedCallableTopologyV5AuthorityV2",
            "struct",
            "core",
            stringify!(PrivateCallableTopologyV5AssemblyCore),
        ),
        (
            "C12::SealedBlockedCallableTopologyV5AuthorityV2",
            "struct",
            "eligibility_profile",
            stringify!(CallableTopologyEligibilityProfileV1),
        ),
        (
            "C12::SealedBlockedCallableTopologyV5AuthorityV2",
            "struct",
            "blockers",
            stringify!(Box<[CallableTopologyBlockerV1]>),
        ),
        (
            "C12::SealedBlockedCallableTopologyV5AuthorityV2",
            "struct",
            "identity",
            stringify!(BlockedTopologyRootV1),
        ),
        (
            "C12::SealedBlockedCallableTopologyV5AuthorityV2",
            "struct",
            "frozen_adjuncts",
            stringify!(PrivateCallableTopologyV5ValidationAdjunctsV1),
        ),
        (
            "C12::SealedBlockedCallableTopologyV5AuthorityV2",
            "struct",
            "reconstruction",
            stringify!(IndependentReconstructionReportV1),
        ),
        (
            "C12::SealedBlockedCallableTopologyV5AuthorityV2",
            "struct",
            "relationship",
            stringify!(SourceReconstructionRelationshipV1),
        ),
        (
            "C12::C12ErrorV1",
            "ProtectedFeedUnavailable",
            "receiver",
            stringify!(C12ReceiverV1),
        ),
        (
            "C12::C12ErrorV1",
            "SourcePopulationUnavailable",
            "context_kind",
            stringify!(u8),
        ),
        ("C12::C12ErrorV1", "ModeMismatch", "-", "unit"),
        (
            "C12::C12ErrorV1",
            "SchemaMismatch",
            "schema",
            stringify!(u32),
        ),
        ("C12::C12ErrorV1", "ClosedTag", "section", stringify!(u8)),
        ("C12::C12ErrorV1", "ClosedTag", "tag", stringify!(u8)),
        ("C12::C12ErrorV1", "Framing", "offset", stringify!(usize)),
        (
            "C12::C12ErrorV1",
            "CanonicalLengthOverflow",
            "operand",
            stringify!(C12WidthOperandV1),
        ),
        (
            "C12::C12ErrorV1",
            "ExtentMismatch",
            "operand",
            stringify!(C12WidthOperandV1),
        ),
        (
            "C12::C12ErrorV1",
            "ExtentMismatch",
            "expected",
            stringify!(usize),
        ),
        (
            "C12::C12ErrorV1",
            "ExtentMismatch",
            "actual",
            stringify!(usize),
        ),
        (
            "C12::C12ErrorV1",
            "PopulationMismatch",
            "section",
            stringify!(u8),
        ),
        (
            "C12::C12ErrorV1",
            "PopulationMismatch",
            "family",
            stringify!(u8),
        ),
        (
            "C12::C12ErrorV1",
            "AssociationMismatch",
            "kind",
            stringify!(u8),
        ),
        ("C12::C12ErrorV1", "NativeOutcomeMismatch", "-", "unit"),
        (
            "C12::C12ErrorV1",
            "CaptureConsistency",
            "helper",
            stringify!(DefId),
        ),
        (
            "C12::C12ErrorV1",
            "CaptureConsistency",
            "slot",
            stringify!(usize),
        ),
        (
            "C12::C12ErrorV1",
            "CaptureConvergence",
            "round",
            stringify!(usize),
        ),
        (
            "C12::C12ErrorV1",
            "ProviderUnavailable",
            "owner",
            stringify!(DefId),
        ),
        (
            "C12::C12ErrorV1",
            "ProviderUnavailable",
            "node",
            stringify!(MonoCatId),
        ),
        (
            "C12::C12ErrorV1",
            "FlowShapeMismatch",
            "owner",
            stringify!(DefId),
        ),
        (
            "C12::C12ErrorV1",
            "FlowShapeMismatch",
            "node",
            stringify!(MonoCatId),
        ),
        (
            "C12::C12ErrorV1",
            "StaticEvidenceSurvived",
            "owner",
            stringify!(DefId),
        ),
        (
            "C12::C12ErrorV1",
            "StaticEvidenceSurvived",
            "node",
            stringify!(MonoCatId),
        ),
        ("C12::C12ErrorV1", "M20EvidenceMismatch", "-", "unit"),
        ("C12::C12ErrorV1", "Metadata", "0", stringify!(MetaErrorV1)),
        (
            "C12::C12ErrorV1",
            "SourceAuthority",
            "0",
            stringify!(I1Error),
        ),
        (
            "C12::C12ErrorV1",
            "SourceScan",
            "0",
            stringify!(ScanFailure),
        ),
        (
            "C12::C12ErrorV1",
            "Provider",
            "0",
            stringify!(CallableMaterializationError),
        ),
        ("C12::C12ErrorV1", "StableDigestCollision", "-", "unit"),
        (
            "C12::C12ErrorV1",
            "ReceiverScope",
            "0",
            stringify!(I3aResourceErrorV1),
        ),
        ("C12::C12ErrorV1", "DomainMismatch", "-", "unit"),
        ("C12::C12ErrorV1", "RuleProfileMismatch", "-", "unit"),
        (
            "C12::C12ErrorV1",
            "AllocationInterrupted",
            "operand",
            stringify!(C12WidthOperandV1),
        ),
        (
            "C12::C12ErrorV1",
            "Native",
            "0",
            stringify!(I2bDTopologyError),
        ),
        ("C12::C12ErrorV1", "Origin", "0", stringify!(I2bOriginError)),
        ("C12::C12ReceiverV1", "Producer4a", "-", "unit"),
        ("C12::C12ReceiverV1", "Consume", "-", "unit"),
        ("C12::C12ReceiverV1", "EligibleFinalizer", "-", "unit"),
        ("C12::C12ReceiverV1", "BlockedReturn", "-", "unit"),
        ("C12::C12ReceiverV1", "PIndependent", "-", "unit"),
        ("C12::C12ReceiverV1", "I3aEntry", "-", "unit"),
        ("C12::C12ReceiverV1", "I3aVerify", "-", "unit"),
        ("C12::C12WidthOperandV1", "ContextCount", "-", "unit"),
        ("C12::C12WidthOperandV1", "AssociationCount", "-", "unit"),
        ("C12::C12WidthOperandV1", "FamilyCount", "-", "unit"),
        ("C12::C12WidthOperandV1", "BlockerCount", "-", "unit"),
        ("C12::C12WidthOperandV1", "KeyBytes", "-", "unit"),
        ("C12::C12WidthOperandV1", "ValueBytes", "-", "unit"),
        ("C12::C12WidthOperandV1", "ProtocolBytes", "-", "unit"),
        ("C12::C12WidthOperandV1", "StructuralPath", "-", "unit"),
        ("C12::C12WidthOperandV1", "MemberPath", "-", "unit"),
        ("C12::C12WidthOperandV1", "RootBytes", "-", "unit"),
        ("C12::C12WidthOperandV1", "OutcomeBytes", "-", "unit"),
        ("C12::C12WidthOperandV1", "RuleBytes", "-", "unit"),
        ("C12::C12WidthOperandV1", "RelationshipPayload", "-", "unit"),
        ("C12::C12WidthOperandV1", "TokenCapacity", "-", "unit"),
        ("C12::C12WidthOperandV1", "NativeExpected", "-", "unit"),
        ("C12::C12WidthOperandV1", "PEnvelope", "-", "unit"),
        ("C12::C12WidthOperandV1", "Readiness", "-", "unit"),
        (
            "C12::I3aSourceCheckFailureV1",
            "Existing",
            "0",
            stringify!(I3aResourceErrorV1),
        ),
        (
            "C12::I3aSourceCheckFailureV1",
            "Relationship",
            "0",
            stringify!(C12ErrorV1),
        ),
    ]
}
