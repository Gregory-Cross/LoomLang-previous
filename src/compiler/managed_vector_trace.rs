//! V2.3E canonical ownership traces for managed callable vectors.
//!
//! This module is deliberately test/replay oriented. It defines stable logical
//! ownership identities, a canonical semantic trace, an independent verifier,
//! and two pre-native execution tiers. Raw pointers and compiler-local IDs are
//! confined to diagnostic inputs and never enter semantic trace identity.

use crate::compiler::optimizer_fingerprint::{StableCandidateFingerprint, StableHashWriter};
use crate::compiler::vector_element_layout::VectorElementLayout;
use crate::compiler::vector_element_ownership::{
    ManagedElementDropOperationIdentity, ManagedElementRetainOperationIdentity,
    VectorElementOwnershipPlan,
};
use crate::lir::module::{OwnershipClass, RepresentationMemoryComponent, RepresentationTable};
use crate::lir::types::LirType;
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub const MANAGED_VECTOR_TRACE_PROTOCOL_VERSION: u32 = 1;
const MANAGED_VECTOR_TRACE_MAGIC: &[u8] = b"LOOM\0MANAGED_VECTOR_OWNERSHIP_TRACE\0";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LogicalVectorIdentity(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LogicalOwnershipIdentity {
    SourceElement(u32),
    VectorElement(u32),
    Promoted(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LogicalBorrowIdentity(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LogicalPromotionIdentity(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ManagedVectorTraceTier {
    AbstractInterpreter,
    LegalizedLir,
    NativeJit,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ManagedVectorOwnershipEvent {
    VectorAllocationCreated {
        vector: LogicalVectorIdentity,
    },
    VectorConstructionStarted {
        vector: LogicalVectorIdentity,
    },
    ElementOwnershipCommitted {
        vector: LogicalVectorIdentity,
        element_index: u32,
        source: LogicalOwnershipIdentity,
        destination: LogicalOwnershipIdentity,
        component_path: Box<[u16]>,
    },
    VectorPublished {
        vector: LogicalVectorIdentity,
    },
    InteriorBorrowStarted {
        vector: LogicalVectorIdentity,
        element_index: u32,
        borrow: LogicalBorrowIdentity,
        source: LogicalOwnershipIdentity,
        component_path: Box<[u16]>,
    },
    InteriorBorrowEnded {
        vector: LogicalVectorIdentity,
        borrow: LogicalBorrowIdentity,
    },
    EnvironmentRetained {
        vector: LogicalVectorIdentity,
        element_index: u32,
        borrow: LogicalBorrowIdentity,
        promotion: LogicalPromotionIdentity,
        source: LogicalOwnershipIdentity,
        destination: LogicalOwnershipIdentity,
        component_path: Box<[u16]>,
        operation: ManagedElementRetainOperationIdentity,
    },
    PromotedOwnershipPublished {
        vector: LogicalVectorIdentity,
        promotion: LogicalPromotionIdentity,
        ownership: LogicalOwnershipIdentity,
    },
    PublishedVectorDropStarted {
        vector: LogicalVectorIdentity,
    },
    PublishedElementReleased {
        vector: LogicalVectorIdentity,
        element_index: u32,
        ownership: LogicalOwnershipIdentity,
        component_path: Box<[u16]>,
        operation: ManagedElementDropOperationIdentity,
    },
    VectorAllocationFreed {
        vector: LogicalVectorIdentity,
    },
    VectorDestroyed {
        vector: LogicalVectorIdentity,
    },
    PromotedEnvironmentReleased {
        vector: LogicalVectorIdentity,
        promotion: LogicalPromotionIdentity,
        ownership: LogicalOwnershipIdentity,
        operation: ManagedElementDropOperationIdentity,
    },
    ConstructionPrefixCleanupStarted {
        vector: LogicalVectorIdentity,
        initialized_prefix: u32,
    },
    ConstructionPrefixElementReleased {
        vector: LogicalVectorIdentity,
        element_index: u32,
        ownership: LogicalOwnershipIdentity,
        component_path: Box<[u16]>,
        operation: ManagedElementDropOperationIdentity,
    },
    ConstructionAllocationFreed {
        vector: LogicalVectorIdentity,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ManagedVectorPhysicalAccessKind {
    ConstructionStore,
    BorrowLoad,
    PublishedDropLoad,
    PrefixCleanupLoad,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ManagedVectorPhysicalAccessEvent {
    pub kind: ManagedVectorPhysicalAccessKind,
    pub element_index: u32,
    pub semantic_component_path: Box<[u16]>,
    pub physical_offset: u32,
    pub machine_type: LirType,
    pub access_width: u32,
    pub proven_alignment: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ManagedVectorDiagnosticEvent {
    ConstructionPreparationRejected { element_index: u32 },
    VectorDropRejectedLiveBorrow { active_borrows: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableManagedVectorOwnershipTraceFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedVectorOwnershipTrace {
    pub events: Box<[ManagedVectorOwnershipEvent]>,
    pub canonical_encoding: Box<[u8]>,
    pub stable_fingerprint: StableManagedVectorOwnershipTraceFingerprint,
}

impl ManagedVectorOwnershipTrace {
    pub fn new(events: impl Into<Box<[ManagedVectorOwnershipEvent]>>) -> Self {
        let events = events.into();
        let canonical_encoding = encode_trace(&events).into_boxed_slice();
        let mut writer = StableHashWriter::new("loom.vector.managed-ownership-trace.v1");
        writer.write_len(canonical_encoding.len());
        for byte in canonical_encoding.iter().copied() {
            writer.write_u8(byte);
        }
        Self {
            events,
            canonical_encoding,
            stable_fingerprint: StableManagedVectorOwnershipTraceFingerprint(writer.finish()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedVectorTierTrace {
    pub tier: ManagedVectorTraceTier,
    pub semantic: ManagedVectorOwnershipTrace,
    pub physical_accesses: Box<[ManagedVectorPhysicalAccessEvent]>,
    pub diagnostics: Box<[ManagedVectorDiagnosticEvent]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ManagedVectorLifecycleScenario {
    PrincipalFullLifecycle,
    MultiplePromotion,
    EqualNativePointerBits,
    ConstructionFailureAfterElementZero,
    BorrowFirewall,
    EmptyVector,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedVectorLifecycleProgram {
    pub scenario: ManagedVectorLifecycleScenario,
    pub vector: LogicalVectorIdentity,
    pub element_count: u32,
    pub operations: Box<[ManagedVectorLifecycleOperation]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManagedVectorLifecycleOperation {
    AllocateVector,
    StartConstruction,
    CommitElement {
        element_index: u32,
        environment_slot: u32,
        function_ref_bits: u64,
        environment_pointer_bits: u64,
    },
    PublishVector,
    StartBorrow {
        element_index: u32,
        borrow: LogicalBorrowIdentity,
    },
    UseBorrow {
        borrow: LogicalBorrowIdentity,
    },
    PromoteBorrow {
        element_index: u32,
        borrow: LogicalBorrowIdentity,
        promotion: LogicalPromotionIdentity,
        environment_slot: u32,
    },
    EndBorrow {
        borrow: LogicalBorrowIdentity,
    },
    AttemptPublishedDrop,
    ReleaseVectorElement {
        element_index: u32,
        environment_slot: u32,
    },
    FreePublishedVector,
    DestroyVector,
    UsePromoted {
        promotion: LogicalPromotionIdentity,
    },
    ReleasePromoted {
        promotion: LogicalPromotionIdentity,
        environment_slot: u32,
    },
    RejectElementPreparation {
        element_index: u32,
    },
    StartPrefixCleanup {
        initialized_prefix: u32,
    },
    ReleasePrefixElement {
        element_index: u32,
        environment_slot: u32,
    },
    FreeConstructionAllocation,
}

pub fn managed_vector_lifecycle_program(
    scenario: ManagedVectorLifecycleScenario,
) -> ManagedVectorLifecycleProgram {
    use ManagedVectorLifecycleOperation as Op;
    let vector = LogicalVectorIdentity(0);
    let (element_count, operations): (u32, Vec<Op>) = match scenario {
        ManagedVectorLifecycleScenario::PrincipalFullLifecycle => (
            2,
            vec![
                Op::AllocateVector,
                Op::StartConstruction,
                commit(0, 0, 0x1000, 0xaaaa),
                commit(1, 1, 0x1001, 0xbbbb),
                Op::PublishVector,
                Op::StartBorrow {
                    element_index: 0,
                    borrow: LogicalBorrowIdentity(0),
                },
                Op::UseBorrow {
                    borrow: LogicalBorrowIdentity(0),
                },
                Op::PromoteBorrow {
                    element_index: 0,
                    borrow: LogicalBorrowIdentity(0),
                    promotion: LogicalPromotionIdentity(0),
                    environment_slot: 0,
                },
                Op::UseBorrow {
                    borrow: LogicalBorrowIdentity(0),
                },
                Op::EndBorrow {
                    borrow: LogicalBorrowIdentity(0),
                },
                Op::AttemptPublishedDrop,
                Op::ReleaseVectorElement {
                    element_index: 0,
                    environment_slot: 0,
                },
                Op::ReleaseVectorElement {
                    element_index: 1,
                    environment_slot: 1,
                },
                Op::FreePublishedVector,
                Op::DestroyVector,
                Op::UsePromoted {
                    promotion: LogicalPromotionIdentity(0),
                },
                Op::ReleasePromoted {
                    promotion: LogicalPromotionIdentity(0),
                    environment_slot: 0,
                },
            ],
        ),
        ManagedVectorLifecycleScenario::MultiplePromotion => (
            1,
            vec![
                Op::AllocateVector,
                Op::StartConstruction,
                commit(0, 0, 0x1000, 0xcccc),
                Op::PublishVector,
                Op::StartBorrow {
                    element_index: 0,
                    borrow: LogicalBorrowIdentity(0),
                },
                Op::PromoteBorrow {
                    element_index: 0,
                    borrow: LogicalBorrowIdentity(0),
                    promotion: LogicalPromotionIdentity(0),
                    environment_slot: 0,
                },
                Op::UseBorrow {
                    borrow: LogicalBorrowIdentity(0),
                },
                Op::PromoteBorrow {
                    element_index: 0,
                    borrow: LogicalBorrowIdentity(0),
                    promotion: LogicalPromotionIdentity(1),
                    environment_slot: 0,
                },
                Op::EndBorrow {
                    borrow: LogicalBorrowIdentity(0),
                },
                Op::AttemptPublishedDrop,
                Op::ReleaseVectorElement {
                    element_index: 0,
                    environment_slot: 0,
                },
                Op::FreePublishedVector,
                Op::DestroyVector,
                Op::UsePromoted {
                    promotion: LogicalPromotionIdentity(0),
                },
                Op::UsePromoted {
                    promotion: LogicalPromotionIdentity(1),
                },
                Op::ReleasePromoted {
                    promotion: LogicalPromotionIdentity(0),
                    environment_slot: 0,
                },
                Op::ReleasePromoted {
                    promotion: LogicalPromotionIdentity(1),
                    environment_slot: 0,
                },
            ],
        ),
        ManagedVectorLifecycleScenario::EqualNativePointerBits => (
            2,
            vec![
                Op::AllocateVector,
                Op::StartConstruction,
                commit(0, 0, 0x1000, 0xdddd),
                commit(1, 0, 0x1001, 0xdddd),
                Op::PublishVector,
                Op::StartBorrow {
                    element_index: 0,
                    borrow: LogicalBorrowIdentity(0),
                },
                Op::EndBorrow {
                    borrow: LogicalBorrowIdentity(0),
                },
                Op::StartBorrow {
                    element_index: 1,
                    borrow: LogicalBorrowIdentity(1),
                },
                Op::EndBorrow {
                    borrow: LogicalBorrowIdentity(1),
                },
                Op::AttemptPublishedDrop,
                Op::ReleaseVectorElement {
                    element_index: 0,
                    environment_slot: 0,
                },
                Op::ReleaseVectorElement {
                    element_index: 1,
                    environment_slot: 0,
                },
                Op::FreePublishedVector,
                Op::DestroyVector,
            ],
        ),
        ManagedVectorLifecycleScenario::ConstructionFailureAfterElementZero => (
            2,
            vec![
                Op::AllocateVector,
                Op::StartConstruction,
                commit(0, 0, 0x1000, 0xeeee),
                Op::RejectElementPreparation { element_index: 1 },
                Op::StartPrefixCleanup {
                    initialized_prefix: 1,
                },
                Op::ReleasePrefixElement {
                    element_index: 0,
                    environment_slot: 0,
                },
                Op::FreeConstructionAllocation,
            ],
        ),
        ManagedVectorLifecycleScenario::BorrowFirewall => (
            1,
            vec![
                Op::AllocateVector,
                Op::StartConstruction,
                commit(0, 0, 0x1000, 0xffff),
                Op::PublishVector,
                Op::StartBorrow {
                    element_index: 0,
                    borrow: LogicalBorrowIdentity(0),
                },
                Op::AttemptPublishedDrop,
                Op::EndBorrow {
                    borrow: LogicalBorrowIdentity(0),
                },
                Op::AttemptPublishedDrop,
                Op::ReleaseVectorElement {
                    element_index: 0,
                    environment_slot: 0,
                },
                Op::FreePublishedVector,
                Op::DestroyVector,
            ],
        ),
        ManagedVectorLifecycleScenario::EmptyVector => (
            0,
            vec![
                Op::AllocateVector,
                Op::StartConstruction,
                Op::PublishVector,
                Op::AttemptPublishedDrop,
                Op::FreePublishedVector,
                Op::DestroyVector,
            ],
        ),
    };
    ManagedVectorLifecycleProgram {
        scenario,
        vector,
        element_count,
        operations: operations.into_boxed_slice(),
    }
}

fn commit(
    element_index: u32,
    environment_slot: u32,
    function_ref_bits: u64,
    environment_pointer_bits: u64,
) -> ManagedVectorLifecycleOperation {
    ManagedVectorLifecycleOperation::CommitElement {
        element_index,
        environment_slot,
        function_ref_bits,
        environment_pointer_bits,
    }
}

fn encode_trace(events: &[ManagedVectorOwnershipEvent]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(MANAGED_VECTOR_TRACE_MAGIC);
    push_u32(&mut bytes, MANAGED_VECTOR_TRACE_PROTOCOL_VERSION);
    push_u64(&mut bytes, events.len().try_into().unwrap_or(u64::MAX));
    for event in events {
        encode_event(&mut bytes, event);
    }
    bytes
}

fn encode_event(bytes: &mut Vec<u8>, event: &ManagedVectorOwnershipEvent) {
    use ManagedVectorOwnershipEvent as Event;
    match event {
        Event::VectorAllocationCreated { vector } => {
            push_u16(bytes, 0);
            push_u32(bytes, vector.0);
        }
        Event::VectorConstructionStarted { vector } => {
            push_u16(bytes, 1);
            push_u32(bytes, vector.0);
        }
        Event::ElementOwnershipCommitted {
            vector,
            element_index,
            source,
            destination,
            component_path,
        } => {
            push_u16(bytes, 2);
            push_u32(bytes, vector.0);
            push_u32(bytes, *element_index);
            encode_ownership(bytes, *source);
            encode_ownership(bytes, *destination);
            encode_path(bytes, component_path);
        }
        Event::VectorPublished { vector } => {
            push_u16(bytes, 3);
            push_u32(bytes, vector.0);
        }
        Event::InteriorBorrowStarted {
            vector,
            element_index,
            borrow,
            source,
            component_path,
        } => {
            push_u16(bytes, 4);
            push_u32(bytes, vector.0);
            push_u32(bytes, *element_index);
            push_u32(bytes, borrow.0);
            encode_ownership(bytes, *source);
            encode_path(bytes, component_path);
        }
        Event::InteriorBorrowEnded { vector, borrow } => {
            push_u16(bytes, 5);
            push_u32(bytes, vector.0);
            push_u32(bytes, borrow.0);
        }
        Event::EnvironmentRetained {
            vector,
            element_index,
            borrow,
            promotion,
            source,
            destination,
            component_path,
            operation,
        } => {
            push_u16(bytes, 6);
            push_u32(bytes, vector.0);
            push_u32(bytes, *element_index);
            push_u32(bytes, borrow.0);
            push_u32(bytes, promotion.0);
            encode_ownership(bytes, *source);
            encode_ownership(bytes, *destination);
            encode_path(bytes, component_path);
            push_u16(
                bytes,
                match operation {
                    ManagedElementRetainOperationIdentity::RetainEnvironmentV1 => 0,
                },
            );
        }
        Event::PromotedOwnershipPublished {
            vector,
            promotion,
            ownership,
        } => {
            push_u16(bytes, 7);
            push_u32(bytes, vector.0);
            push_u32(bytes, promotion.0);
            encode_ownership(bytes, *ownership);
        }
        Event::PublishedVectorDropStarted { vector } => {
            push_u16(bytes, 8);
            push_u32(bytes, vector.0);
        }
        Event::PublishedElementReleased {
            vector,
            element_index,
            ownership,
            component_path,
            operation,
        } => {
            push_u16(bytes, 9);
            push_u32(bytes, vector.0);
            push_u32(bytes, *element_index);
            encode_ownership(bytes, *ownership);
            encode_path(bytes, component_path);
            encode_drop_operation(bytes, *operation);
        }
        Event::VectorAllocationFreed { vector } => {
            push_u16(bytes, 10);
            push_u32(bytes, vector.0);
        }
        Event::VectorDestroyed { vector } => {
            push_u16(bytes, 11);
            push_u32(bytes, vector.0);
        }
        Event::PromotedEnvironmentReleased {
            vector,
            promotion,
            ownership,
            operation,
        } => {
            push_u16(bytes, 12);
            push_u32(bytes, vector.0);
            push_u32(bytes, promotion.0);
            encode_ownership(bytes, *ownership);
            encode_drop_operation(bytes, *operation);
        }
        Event::ConstructionPrefixCleanupStarted {
            vector,
            initialized_prefix,
        } => {
            push_u16(bytes, 13);
            push_u32(bytes, vector.0);
            push_u32(bytes, *initialized_prefix);
        }
        Event::ConstructionPrefixElementReleased {
            vector,
            element_index,
            ownership,
            component_path,
            operation,
        } => {
            push_u16(bytes, 14);
            push_u32(bytes, vector.0);
            push_u32(bytes, *element_index);
            encode_ownership(bytes, *ownership);
            encode_path(bytes, component_path);
            encode_drop_operation(bytes, *operation);
        }
        Event::ConstructionAllocationFreed { vector } => {
            push_u16(bytes, 15);
            push_u32(bytes, vector.0);
        }
    }
}

fn encode_ownership(bytes: &mut Vec<u8>, identity: LogicalOwnershipIdentity) {
    match identity {
        LogicalOwnershipIdentity::SourceElement(ordinal) => {
            push_u16(bytes, 0);
            push_u32(bytes, ordinal);
        }
        LogicalOwnershipIdentity::VectorElement(ordinal) => {
            push_u16(bytes, 1);
            push_u32(bytes, ordinal);
        }
        LogicalOwnershipIdentity::Promoted(ordinal) => {
            push_u16(bytes, 2);
            push_u32(bytes, ordinal);
        }
    }
}

fn encode_path(bytes: &mut Vec<u8>, path: &[u16]) {
    push_u64(bytes, path.len().try_into().unwrap_or(u64::MAX));
    for component in path {
        push_u16(bytes, *component);
    }
}

fn encode_drop_operation(bytes: &mut Vec<u8>, operation: ManagedElementDropOperationIdentity) {
    push_u16(
        bytes,
        match operation {
            ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1 => 0,
        },
    );
}

fn push_u16(bytes: &mut Vec<u8>, value: u16) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn push_u64(bytes: &mut Vec<u8>, value: u64) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ManagedVectorOwnershipStateSummary {
    pub allocation_live: bool,
    pub construction_started: bool,
    pub published: bool,
    pub drop_started: bool,
    pub destroyed: bool,
    pub committed_prefix: u32,
    pub active_borrows: BTreeSet<LogicalBorrowIdentity>,
    pub live_ownership: BTreeSet<LogicalOwnershipIdentity>,
    pub pending_promotions: BTreeSet<LogicalPromotionIdentity>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ManagedVectorTraceError {
    #[error("managed-vector trace event {event_index} violates the lifecycle contract: {reason}")]
    Lifecycle {
        event_index: usize,
        reason: &'static str,
        state: ManagedVectorOwnershipStateSummary,
    },
    #[error("semantic traces first differ at event {event_index}")]
    Differential {
        event_index: usize,
        expected: Option<ManagedVectorOwnershipEvent>,
        actual: Option<ManagedVectorOwnershipEvent>,
        state: ManagedVectorOwnershipStateSummary,
        expected_context: Box<[ManagedVectorOwnershipEvent]>,
        actual_context: Box<[ManagedVectorOwnershipEvent]>,
    },
    #[error("matching managed-vector trace digest names unequal canonical bytes")]
    StableTraceHashCollision,
    #[error("managed-vector physical access does not match the classifier descriptor")]
    PhysicalAccessMismatch,
    #[error("managed-vector lifecycle program cannot be legalized: {0}")]
    InvalidProgram(&'static str),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedVectorLifecycleContract {
    pub scenario: ManagedVectorLifecycleScenario,
    pub vector: LogicalVectorIdentity,
    pub element_count: u32,
    pub managed_component_path: Box<[u16]>,
    pub expected_promotion_count: u32,
    pub expected_surviving_sources: BTreeSet<LogicalOwnershipIdentity>,
}

impl ManagedVectorLifecycleContract {
    pub fn for_program(
        program: &ManagedVectorLifecycleProgram,
        plan: &VectorElementOwnershipPlan,
    ) -> Result<Self, ManagedVectorTraceError> {
        let [managed] = plan.managed_components.as_ref() else {
            return Err(ManagedVectorTraceError::InvalidProgram(
                "V2.3E requires exactly one managed component",
            ));
        };
        let expected_promotion_count = program
            .operations
            .iter()
            .filter(|operation| {
                matches!(
                    operation,
                    ManagedVectorLifecycleOperation::PromoteBorrow { .. }
                )
            })
            .count()
            .try_into()
            .map_err(|_| ManagedVectorTraceError::InvalidProgram("promotion count overflow"))?;
        let expected_surviving_sources = match program.scenario {
            ManagedVectorLifecycleScenario::ConstructionFailureAfterElementZero => {
                BTreeSet::from([LogicalOwnershipIdentity::SourceElement(1)])
            }
            _ => BTreeSet::new(),
        };
        Ok(Self {
            scenario: program.scenario,
            vector: program.vector,
            element_count: program.element_count,
            managed_component_path: managed.semantic_path.clone(),
            expected_promotion_count,
            expected_surviving_sources,
        })
    }
}

#[derive(Default)]
pub struct ManagedVectorTraceIdentityCache {
    entries: HashMap<StableCandidateFingerprint, Box<[u8]>>,
}

impl ManagedVectorTraceIdentityCache {
    pub fn insert(
        &mut self,
        trace: &ManagedVectorOwnershipTrace,
    ) -> Result<(), ManagedVectorTraceError> {
        self.insert_with_fingerprint(trace.stable_fingerprint.0, &trace.canonical_encoding)
    }

    pub fn insert_with_fingerprint(
        &mut self,
        fingerprint: StableCandidateFingerprint,
        canonical: &[u8],
    ) -> Result<(), ManagedVectorTraceError> {
        if let Some(existing) = self.entries.get(&fingerprint) {
            if existing.as_ref() != canonical {
                return Err(ManagedVectorTraceError::StableTraceHashCollision);
            }
            return Ok(());
        }
        self.entries
            .insert(fingerprint, canonical.to_vec().into_boxed_slice());
        Ok(())
    }
}

/// Implements `impl:COLL-VECTOR-CROSS-TIER-TRACE-VERIFIER`.
/// Validates `impl:COLL-VECTOR-CROSS-TIER-TRACE-VERIFIER-VALIDATOR`.
pub fn verify_managed_vector_ownership_trace(
    contract: &ManagedVectorLifecycleContract,
    trace: &ManagedVectorOwnershipTrace,
) -> Result<ManagedVectorOwnershipStateSummary, ManagedVectorTraceError> {
    let mut state = ManagedVectorOwnershipStateSummary::default();
    for index in 0..contract.element_count {
        state
            .live_ownership
            .insert(LogicalOwnershipIdentity::SourceElement(index));
    }
    let mut allocation_count = 0_u32;
    let mut free_count = 0_u32;
    let mut retain_count = 0_u32;
    let mut vector_release_count = 0_u32;
    let mut promoted_release_count = 0_u32;
    let mut pending_promotion: Option<(LogicalPromotionIdentity, LogicalOwnershipIdentity)> = None;

    for (event_index, event) in trace.events.iter().enumerate() {
        let reject = |reason, state: &ManagedVectorOwnershipStateSummary| {
            Err(ManagedVectorTraceError::Lifecycle {
                event_index,
                reason,
                state: state.clone(),
            })
        };
        if state.destroyed
            && !matches!(
                event,
                ManagedVectorOwnershipEvent::PromotedEnvironmentReleased { .. }
            )
        {
            return reject("non-promoted event occurs after vector destruction", &state);
        }
        if pending_promotion.is_some()
            && !matches!(
                event,
                ManagedVectorOwnershipEvent::PromotedOwnershipPublished { .. }
            )
        {
            return reject(
                "Retain is not immediately followed by promoted ownership publication",
                &state,
            );
        }
        match event {
            ManagedVectorOwnershipEvent::VectorAllocationCreated { vector } => {
                if *vector != contract.vector || state.allocation_live || allocation_count != 0 {
                    return reject("duplicate or foreign vector allocation", &state);
                }
                allocation_count += 1;
                state.allocation_live = true;
            }
            ManagedVectorOwnershipEvent::VectorConstructionStarted { vector } => {
                if *vector != contract.vector
                    || !state.allocation_live
                    || state.construction_started
                {
                    return reject("construction starts outside one live allocation", &state);
                }
                state.construction_started = true;
            }
            ManagedVectorOwnershipEvent::ElementOwnershipCommitted {
                vector,
                element_index,
                source,
                destination,
                component_path,
            } => {
                let expected_source = LogicalOwnershipIdentity::SourceElement(*element_index);
                let expected_destination = LogicalOwnershipIdentity::VectorElement(*element_index);
                if *vector != contract.vector
                    || !state.construction_started
                    || state.published
                    || *element_index != state.committed_prefix
                    || *element_index >= contract.element_count
                    || *source != expected_source
                    || *destination != expected_destination
                    || component_path.as_ref() != contract.managed_component_path.as_ref()
                    || !state.live_ownership.remove(source)
                    || !state.live_ownership.insert(*destination)
                {
                    return reject(
                        "element ownership commit is not one exact prefix move",
                        &state,
                    );
                }
                state.committed_prefix += 1;
            }
            ManagedVectorOwnershipEvent::VectorPublished { vector } => {
                if *vector != contract.vector
                    || !state.allocation_live
                    || state.published
                    || state.committed_prefix != contract.element_count
                {
                    return reject(
                        "vector publication does not follow a complete prefix",
                        &state,
                    );
                }
                state.published = true;
            }
            ManagedVectorOwnershipEvent::InteriorBorrowStarted {
                vector,
                element_index,
                borrow,
                source,
                component_path,
            } => {
                if *vector != contract.vector
                    || !state.published
                    || state.drop_started
                    || *source != LogicalOwnershipIdentity::VectorElement(*element_index)
                    || !state.live_ownership.contains(source)
                    || component_path.as_ref() != contract.managed_component_path.as_ref()
                    || !state.active_borrows.insert(*borrow)
                {
                    return reject("interior borrow has an invalid root or lifetime", &state);
                }
            }
            ManagedVectorOwnershipEvent::InteriorBorrowEnded { vector, borrow } => {
                if *vector != contract.vector || !state.active_borrows.remove(borrow) {
                    return reject("borrow end does not match one live borrow", &state);
                }
            }
            ManagedVectorOwnershipEvent::EnvironmentRetained {
                vector,
                element_index,
                borrow,
                promotion,
                source,
                destination,
                component_path,
                operation,
            } => {
                if *vector != contract.vector
                    || *source != LogicalOwnershipIdentity::VectorElement(*element_index)
                    || *destination != LogicalOwnershipIdentity::Promoted(promotion.0)
                    || !state.active_borrows.contains(borrow)
                    || !state.live_ownership.contains(source)
                    || state.live_ownership.contains(destination)
                    || component_path.as_ref() != contract.managed_component_path.as_ref()
                    || *operation != ManagedElementRetainOperationIdentity::RetainEnvironmentV1
                    || !state.pending_promotions.insert(*promotion)
                {
                    return reject(
                        "promotion Retain is missing its live borrowed source",
                        &state,
                    );
                }
                retain_count += 1;
                pending_promotion = Some((*promotion, *destination));
            }
            ManagedVectorOwnershipEvent::PromotedOwnershipPublished {
                vector,
                promotion,
                ownership,
            } => {
                if *vector != contract.vector
                    || pending_promotion != Some((*promotion, *ownership))
                    || !state.pending_promotions.remove(promotion)
                    || !state.live_ownership.insert(*ownership)
                {
                    return reject("promoted ownership is not paired with one Retain", &state);
                }
                pending_promotion = None;
            }
            ManagedVectorOwnershipEvent::PublishedVectorDropStarted { vector } => {
                if *vector != contract.vector
                    || !state.published
                    || state.drop_started
                    || !state.active_borrows.is_empty()
                {
                    return reject(
                        "published drop starts with a live borrow or wrong state",
                        &state,
                    );
                }
                state.drop_started = true;
            }
            ManagedVectorOwnershipEvent::PublishedElementReleased {
                vector,
                element_index,
                ownership,
                component_path,
                operation,
            } => {
                if *vector != contract.vector
                    || !state.drop_started
                    || *ownership != LogicalOwnershipIdentity::VectorElement(*element_index)
                    || *element_index != vector_release_count
                    || component_path.as_ref() != contract.managed_component_path.as_ref()
                    || *operation != ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1
                    || !state.live_ownership.remove(ownership)
                {
                    return reject(
                        "published element release is missing, duplicate, or reordered",
                        &state,
                    );
                }
                vector_release_count += 1;
            }
            ManagedVectorOwnershipEvent::VectorAllocationFreed { vector } => {
                if *vector != contract.vector
                    || !state.drop_started
                    || vector_release_count != contract.element_count
                    || !state.allocation_live
                {
                    return reject(
                        "allocation freed before all vector ownership releases",
                        &state,
                    );
                }
                state.allocation_live = false;
                free_count += 1;
            }
            ManagedVectorOwnershipEvent::VectorDestroyed { vector } => {
                if *vector != contract.vector
                    || state.allocation_live
                    || state.destroyed
                    || !state.active_borrows.is_empty()
                {
                    return reject(
                        "vector destruction has live allocation or borrow state",
                        &state,
                    );
                }
                state.destroyed = true;
            }
            ManagedVectorOwnershipEvent::PromotedEnvironmentReleased {
                vector,
                promotion,
                ownership,
                operation,
            } => {
                if *vector != contract.vector
                    || !state.destroyed
                    || *ownership != LogicalOwnershipIdentity::Promoted(promotion.0)
                    || *operation != ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1
                    || !state.live_ownership.remove(ownership)
                {
                    return reject(
                        "promoted ownership release is premature or duplicate",
                        &state,
                    );
                }
                promoted_release_count += 1;
            }
            ManagedVectorOwnershipEvent::ConstructionPrefixCleanupStarted {
                vector,
                initialized_prefix,
            } => {
                if *vector != contract.vector
                    || state.published
                    || state.drop_started
                    || *initialized_prefix != state.committed_prefix
                {
                    return reject("prefix cleanup does not match initialized prefix", &state);
                }
                state.drop_started = true;
            }
            ManagedVectorOwnershipEvent::ConstructionPrefixElementReleased {
                vector,
                element_index,
                ownership,
                component_path,
                operation,
            } => {
                if *vector != contract.vector
                    || !state.drop_started
                    || *element_index != vector_release_count
                    || *element_index >= state.committed_prefix
                    || *ownership != LogicalOwnershipIdentity::VectorElement(*element_index)
                    || component_path.as_ref() != contract.managed_component_path.as_ref()
                    || *operation != ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1
                    || !state.live_ownership.remove(ownership)
                {
                    return reject("prefix cleanup release is not exact or canonical", &state);
                }
                vector_release_count += 1;
            }
            ManagedVectorOwnershipEvent::ConstructionAllocationFreed { vector } => {
                if *vector != contract.vector
                    || !state.drop_started
                    || vector_release_count != state.committed_prefix
                    || !state.allocation_live
                {
                    return reject(
                        "construction allocation freed before exact prefix cleanup",
                        &state,
                    );
                }
                state.allocation_live = false;
                state.destroyed = true;
                free_count += 1;
            }
        }
    }

    if pending_promotion.is_some()
        || allocation_count != 1
        || free_count != 1
        || retain_count != contract.expected_promotion_count
        || promoted_release_count != contract.expected_promotion_count
        || !state.active_borrows.is_empty()
        || state.live_ownership != contract.expected_surviving_sources
        || !state.destroyed
    {
        return Err(ManagedVectorTraceError::Lifecycle {
            event_index: trace.events.len(),
            reason: "final ownership balance or lifecycle count is invalid",
            state,
        });
    }
    Ok(state)
}

pub fn compare_managed_vector_semantic_traces(
    expected: &ManagedVectorOwnershipTrace,
    actual: &ManagedVectorOwnershipTrace,
) -> Result<(), ManagedVectorTraceError> {
    if expected.events == actual.events {
        if expected.stable_fingerprint == actual.stable_fingerprint
            && expected.canonical_encoding != actual.canonical_encoding
        {
            return Err(ManagedVectorTraceError::StableTraceHashCollision);
        }
        return Ok(());
    }
    let event_index = expected
        .events
        .iter()
        .zip(actual.events.iter())
        .position(|(expected, actual)| expected != actual)
        .unwrap_or_else(|| expected.events.len().min(actual.events.len()));
    let context_start = event_index.saturating_sub(2);
    let expected_end = (event_index + 3).min(expected.events.len());
    let actual_end = (event_index + 3).min(actual.events.len());
    Err(ManagedVectorTraceError::Differential {
        event_index,
        expected: expected.events.get(event_index).cloned(),
        actual: actual.events.get(event_index).cloned(),
        state: summarize_trace_prefix(&expected.events[..event_index]),
        expected_context: expected.events[context_start..expected_end]
            .to_vec()
            .into_boxed_slice(),
        actual_context: actual.events[context_start.min(actual.events.len())..actual_end]
            .to_vec()
            .into_boxed_slice(),
    })
}

fn summarize_trace_prefix(
    events: &[ManagedVectorOwnershipEvent],
) -> ManagedVectorOwnershipStateSummary {
    let mut state = ManagedVectorOwnershipStateSummary::default();
    for event in events {
        match event {
            ManagedVectorOwnershipEvent::VectorAllocationCreated { .. } => {
                state.allocation_live = true
            }
            ManagedVectorOwnershipEvent::VectorConstructionStarted { .. } => {
                state.construction_started = true
            }
            ManagedVectorOwnershipEvent::ElementOwnershipCommitted {
                source,
                destination,
                ..
            } => {
                state.live_ownership.remove(source);
                state.live_ownership.insert(*destination);
                state.committed_prefix = state.committed_prefix.saturating_add(1);
            }
            ManagedVectorOwnershipEvent::VectorPublished { .. } => state.published = true,
            ManagedVectorOwnershipEvent::InteriorBorrowStarted { borrow, .. } => {
                state.active_borrows.insert(*borrow);
            }
            ManagedVectorOwnershipEvent::InteriorBorrowEnded { borrow, .. } => {
                state.active_borrows.remove(borrow);
            }
            ManagedVectorOwnershipEvent::EnvironmentRetained { promotion, .. } => {
                state.pending_promotions.insert(*promotion);
            }
            ManagedVectorOwnershipEvent::PromotedOwnershipPublished {
                promotion,
                ownership,
                ..
            } => {
                state.pending_promotions.remove(promotion);
                state.live_ownership.insert(*ownership);
            }
            ManagedVectorOwnershipEvent::PublishedVectorDropStarted { .. }
            | ManagedVectorOwnershipEvent::ConstructionPrefixCleanupStarted { .. } => {
                state.drop_started = true
            }
            ManagedVectorOwnershipEvent::PublishedElementReleased { ownership, .. }
            | ManagedVectorOwnershipEvent::ConstructionPrefixElementReleased {
                ownership, ..
            }
            | ManagedVectorOwnershipEvent::PromotedEnvironmentReleased { ownership, .. } => {
                state.live_ownership.remove(ownership);
            }
            ManagedVectorOwnershipEvent::VectorAllocationFreed { .. }
            | ManagedVectorOwnershipEvent::ConstructionAllocationFreed { .. } => {
                state.allocation_live = false
            }
            ManagedVectorOwnershipEvent::VectorDestroyed { .. } => state.destroyed = true,
        }
    }
    state
}

#[derive(Default)]
struct AbstractExecutionState {
    allocated: bool,
    constructing: bool,
    published: bool,
    drop_started: bool,
    destroyed: bool,
    committed: BTreeSet<u32>,
    borrows: BTreeMap<LogicalBorrowIdentity, u32>,
    promotions: BTreeMap<LogicalPromotionIdentity, u32>,
}

/// Implements `impl:COLL-VECTOR-ABSTRACT-OWNERSHIP-TRACE`.
/// Validates `impl:COLL-VECTOR-ABSTRACT-OWNERSHIP-TRACE-VALIDATOR`.
pub fn execute_abstract_managed_vector_lifecycle(
    program: &ManagedVectorLifecycleProgram,
    plan: &VectorElementOwnershipPlan,
) -> Result<ManagedVectorTierTrace, ManagedVectorTraceError> {
    let contract = ManagedVectorLifecycleContract::for_program(program, plan)?;
    let path = contract.managed_component_path.clone();
    let mut state = AbstractExecutionState::default();
    let mut events = Vec::new();
    let mut diagnostics = Vec::new();
    for operation in program.operations.iter() {
        use ManagedVectorLifecycleOperation as Op;
        match operation {
            Op::AllocateVector if !state.allocated => {
                state.allocated = true;
                events.push(ManagedVectorOwnershipEvent::VectorAllocationCreated {
                    vector: program.vector,
                });
            }
            Op::StartConstruction if state.allocated && !state.constructing => {
                state.constructing = true;
                events.push(ManagedVectorOwnershipEvent::VectorConstructionStarted {
                    vector: program.vector,
                });
            }
            Op::CommitElement { element_index, .. }
                if state.constructing
                    && !state.published
                    && *element_index == state.committed.len() as u32
                    && *element_index < program.element_count =>
            {
                state.committed.insert(*element_index);
                events.push(ManagedVectorOwnershipEvent::ElementOwnershipCommitted {
                    vector: program.vector,
                    element_index: *element_index,
                    source: LogicalOwnershipIdentity::SourceElement(*element_index),
                    destination: LogicalOwnershipIdentity::VectorElement(*element_index),
                    component_path: path.clone(),
                });
            }
            Op::PublishVector
                if state.constructing
                    && state.committed.len() == program.element_count as usize =>
            {
                state.published = true;
                events.push(ManagedVectorOwnershipEvent::VectorPublished {
                    vector: program.vector,
                });
            }
            Op::StartBorrow {
                element_index,
                borrow,
            } if state.published
                && !state.drop_started
                && state.committed.contains(element_index)
                && !state.borrows.contains_key(borrow) =>
            {
                state.borrows.insert(*borrow, *element_index);
                events.push(ManagedVectorOwnershipEvent::InteriorBorrowStarted {
                    vector: program.vector,
                    element_index: *element_index,
                    borrow: *borrow,
                    source: LogicalOwnershipIdentity::VectorElement(*element_index),
                    component_path: path.clone(),
                });
            }
            Op::UseBorrow { borrow } if state.borrows.contains_key(borrow) => {}
            Op::PromoteBorrow {
                element_index,
                borrow,
                promotion,
                ..
            } if state.borrows.get(borrow) == Some(element_index)
                && !state.promotions.contains_key(promotion) =>
            {
                state.promotions.insert(*promotion, *element_index);
                events.push(ManagedVectorOwnershipEvent::EnvironmentRetained {
                    vector: program.vector,
                    element_index: *element_index,
                    borrow: *borrow,
                    promotion: *promotion,
                    source: LogicalOwnershipIdentity::VectorElement(*element_index),
                    destination: LogicalOwnershipIdentity::Promoted(promotion.0),
                    component_path: path.clone(),
                    operation: ManagedElementRetainOperationIdentity::RetainEnvironmentV1,
                });
                events.push(ManagedVectorOwnershipEvent::PromotedOwnershipPublished {
                    vector: program.vector,
                    promotion: *promotion,
                    ownership: LogicalOwnershipIdentity::Promoted(promotion.0),
                });
            }
            Op::EndBorrow { borrow } if state.borrows.remove(borrow).is_some() => {
                events.push(ManagedVectorOwnershipEvent::InteriorBorrowEnded {
                    vector: program.vector,
                    borrow: *borrow,
                });
            }
            Op::AttemptPublishedDrop if state.published && !state.drop_started => {
                if state.borrows.is_empty() {
                    state.drop_started = true;
                    events.push(ManagedVectorOwnershipEvent::PublishedVectorDropStarted {
                        vector: program.vector,
                    });
                } else {
                    diagnostics.push(ManagedVectorDiagnosticEvent::VectorDropRejectedLiveBorrow {
                        active_borrows: state.borrows.len().try_into().unwrap_or(u32::MAX),
                    });
                }
            }
            Op::ReleaseVectorElement { element_index, .. }
                if state.drop_started && state.committed.remove(element_index) =>
            {
                events.push(ManagedVectorOwnershipEvent::PublishedElementReleased {
                    vector: program.vector,
                    element_index: *element_index,
                    ownership: LogicalOwnershipIdentity::VectorElement(*element_index),
                    component_path: path.clone(),
                    operation: ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1,
                });
            }
            Op::FreePublishedVector
                if state.drop_started && state.committed.is_empty() && state.allocated =>
            {
                state.allocated = false;
                events.push(ManagedVectorOwnershipEvent::VectorAllocationFreed {
                    vector: program.vector,
                });
            }
            Op::DestroyVector if !state.allocated && !state.destroyed => {
                state.destroyed = true;
                events.push(ManagedVectorOwnershipEvent::VectorDestroyed {
                    vector: program.vector,
                });
            }
            Op::UsePromoted { promotion } if state.promotions.contains_key(promotion) => {}
            Op::ReleasePromoted { promotion, .. }
                if state.destroyed && state.promotions.remove(promotion).is_some() =>
            {
                events.push(ManagedVectorOwnershipEvent::PromotedEnvironmentReleased {
                    vector: program.vector,
                    promotion: *promotion,
                    ownership: LogicalOwnershipIdentity::Promoted(promotion.0),
                    operation: ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1,
                });
            }
            Op::RejectElementPreparation { element_index }
                if state.constructing
                    && !state.published
                    && *element_index == state.committed.len() as u32 =>
            {
                diagnostics.push(
                    ManagedVectorDiagnosticEvent::ConstructionPreparationRejected {
                        element_index: *element_index,
                    },
                );
            }
            Op::StartPrefixCleanup { initialized_prefix }
                if state.constructing
                    && !state.published
                    && *initialized_prefix == state.committed.len() as u32 =>
            {
                state.drop_started = true;
                events.push(
                    ManagedVectorOwnershipEvent::ConstructionPrefixCleanupStarted {
                        vector: program.vector,
                        initialized_prefix: *initialized_prefix,
                    },
                );
            }
            Op::ReleasePrefixElement { element_index, .. }
                if state.drop_started && state.committed.remove(element_index) =>
            {
                events.push(
                    ManagedVectorOwnershipEvent::ConstructionPrefixElementReleased {
                        vector: program.vector,
                        element_index: *element_index,
                        ownership: LogicalOwnershipIdentity::VectorElement(*element_index),
                        component_path: path.clone(),
                        operation: ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1,
                    },
                );
            }
            Op::FreeConstructionAllocation
                if state.drop_started && state.committed.is_empty() && state.allocated =>
            {
                state.allocated = false;
                state.destroyed = true;
                events.push(ManagedVectorOwnershipEvent::ConstructionAllocationFreed {
                    vector: program.vector,
                });
            }
            _ => {
                return Err(ManagedVectorTraceError::InvalidProgram(
                    "abstract lifecycle operation violates semantic state",
                ));
            }
        }
    }
    let semantic = ManagedVectorOwnershipTrace::new(events);
    verify_managed_vector_ownership_trace(&contract, &semantic)?;
    Ok(ManagedVectorTierTrace {
        tier: ManagedVectorTraceTier::AbstractInterpreter,
        semantic,
        physical_accesses: Box::new([]),
        diagnostics: diagnostics.into_boxed_slice(),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegalizedManagedVectorProgram {
    pub scenario: ManagedVectorLifecycleScenario,
    pub vector: LogicalVectorIdentity,
    pub element_count: u32,
    pub instructions: Box<[ManagedVectorLegalInstruction]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManagedVectorLegalInstruction {
    AllocateVector,
    StartConstruction,
    StoreComponent {
        access: ManagedVectorPhysicalAccessEvent,
        scalar_bits: u64,
    },
    CommitElement {
        element_index: u32,
    },
    PublishVector,
    LoadBorrowComponent {
        access: ManagedVectorPhysicalAccessEvent,
    },
    StartBorrow {
        element_index: u32,
        borrow: LogicalBorrowIdentity,
    },
    UseBorrow {
        borrow: LogicalBorrowIdentity,
    },
    RetainEnvironment {
        element_index: u32,
        borrow: LogicalBorrowIdentity,
        promotion: LogicalPromotionIdentity,
        environment_slot: u32,
    },
    PublishPromotion {
        promotion: LogicalPromotionIdentity,
    },
    EndBorrow {
        borrow: LogicalBorrowIdentity,
    },
    TryPublishedDrop,
    LoadReleaseComponent {
        access: ManagedVectorPhysicalAccessEvent,
        environment_slot: u32,
    },
    ReleaseVectorElement {
        element_index: u32,
    },
    FreePublishedVector,
    DestroyVector,
    UsePromoted {
        promotion: LogicalPromotionIdentity,
    },
    ReleasePromoted {
        promotion: LogicalPromotionIdentity,
        environment_slot: u32,
    },
    RejectElementPreparation {
        element_index: u32,
    },
    StartPrefixCleanup {
        initialized_prefix: u32,
    },
    ReleasePrefixElement {
        element_index: u32,
    },
    FreeConstructionAllocation,
}

pub fn callable_trace_components<'a>(
    layout: &'a VectorElementLayout,
    plan: &VectorElementOwnershipPlan,
    representations: &RepresentationTable,
) -> Result<
    (
        &'a RepresentationMemoryComponent,
        &'a RepresentationMemoryComponent,
    ),
    ManagedVectorTraceError,
> {
    if plan.element_layout_fingerprint != layout.stable_fingerprint
        || plan.managed_components.len() != 1
    {
        return Err(ManagedVectorTraceError::InvalidProgram(
            "layout and managed ownership plan disagree",
        ));
    }
    let function = layout
        .components
        .iter()
        .find(|component| component.ty == LirType::FunctionRef)
        .ok_or(ManagedVectorTraceError::InvalidProgram(
            "callable FunctionRef component is missing",
        ))?;
    let environment = layout
        .components
        .iter()
        .find(|component| component.ty == LirType::EnvironmentRef)
        .ok_or(ManagedVectorTraceError::InvalidProgram(
            "callable EnvironmentRef component is missing",
        ))?;
    if layout.components.len() != 2
        || representations.entries[function.representation].ownership != OwnershipClass::Trivial
        || representations.entries[environment.representation].ownership != OwnershipClass::Managed
        || plan.managed_components[0].semantic_path.as_ref() != environment.path.as_slice()
    {
        return Err(ManagedVectorTraceError::InvalidProgram(
            "callable component ownership contract is unsupported",
        ));
    }
    Ok((function, environment))
}

/// Implements `impl:COLL-VECTOR-LEGALIZED-OWNERSHIP-TRACE`.
/// Validates `impl:COLL-VECTOR-LEGALIZED-OWNERSHIP-TRACE-VALIDATOR`.
pub fn legalize_managed_vector_lifecycle(
    program: &ManagedVectorLifecycleProgram,
    layout: &VectorElementLayout,
    plan: &VectorElementOwnershipPlan,
    representations: &RepresentationTable,
) -> Result<LegalizedManagedVectorProgram, ManagedVectorTraceError> {
    let (function, environment) = callable_trace_components(layout, plan, representations)?;
    let mut instructions = Vec::new();
    for operation in program.operations.iter() {
        use ManagedVectorLegalInstruction as Inst;
        use ManagedVectorLifecycleOperation as Op;
        match operation {
            Op::AllocateVector => instructions.push(Inst::AllocateVector),
            Op::StartConstruction => instructions.push(Inst::StartConstruction),
            Op::CommitElement {
                element_index,
                function_ref_bits,
                environment_pointer_bits,
                ..
            } => {
                instructions.push(Inst::StoreComponent {
                    access: physical_access(
                        ManagedVectorPhysicalAccessKind::ConstructionStore,
                        *element_index,
                        function,
                        representations,
                    ),
                    scalar_bits: *function_ref_bits,
                });
                instructions.push(Inst::StoreComponent {
                    access: physical_access(
                        ManagedVectorPhysicalAccessKind::ConstructionStore,
                        *element_index,
                        environment,
                        representations,
                    ),
                    scalar_bits: *environment_pointer_bits,
                });
                instructions.push(Inst::CommitElement {
                    element_index: *element_index,
                });
            }
            Op::PublishVector => instructions.push(Inst::PublishVector),
            Op::StartBorrow {
                element_index,
                borrow,
            } => {
                instructions.push(Inst::LoadBorrowComponent {
                    access: physical_access(
                        ManagedVectorPhysicalAccessKind::BorrowLoad,
                        *element_index,
                        function,
                        representations,
                    ),
                });
                instructions.push(Inst::LoadBorrowComponent {
                    access: physical_access(
                        ManagedVectorPhysicalAccessKind::BorrowLoad,
                        *element_index,
                        environment,
                        representations,
                    ),
                });
                instructions.push(Inst::StartBorrow {
                    element_index: *element_index,
                    borrow: *borrow,
                });
            }
            Op::UseBorrow { borrow } => instructions.push(Inst::UseBorrow { borrow: *borrow }),
            Op::PromoteBorrow {
                element_index,
                borrow,
                promotion,
                environment_slot,
            } => {
                instructions.push(Inst::RetainEnvironment {
                    element_index: *element_index,
                    borrow: *borrow,
                    promotion: *promotion,
                    environment_slot: *environment_slot,
                });
                instructions.push(Inst::PublishPromotion {
                    promotion: *promotion,
                });
            }
            Op::EndBorrow { borrow } => instructions.push(Inst::EndBorrow { borrow: *borrow }),
            Op::AttemptPublishedDrop => instructions.push(Inst::TryPublishedDrop),
            Op::ReleaseVectorElement {
                element_index,
                environment_slot,
            } => {
                instructions.push(Inst::LoadReleaseComponent {
                    access: physical_access(
                        ManagedVectorPhysicalAccessKind::PublishedDropLoad,
                        *element_index,
                        environment,
                        representations,
                    ),
                    environment_slot: *environment_slot,
                });
                instructions.push(Inst::ReleaseVectorElement {
                    element_index: *element_index,
                });
            }
            Op::FreePublishedVector => instructions.push(Inst::FreePublishedVector),
            Op::DestroyVector => instructions.push(Inst::DestroyVector),
            Op::UsePromoted { promotion } => {
                instructions.push(Inst::UsePromoted {
                    promotion: *promotion,
                });
            }
            Op::ReleasePromoted {
                promotion,
                environment_slot,
            } => instructions.push(Inst::ReleasePromoted {
                promotion: *promotion,
                environment_slot: *environment_slot,
            }),
            Op::RejectElementPreparation { element_index } => {
                instructions.push(Inst::RejectElementPreparation {
                    element_index: *element_index,
                });
            }
            Op::StartPrefixCleanup { initialized_prefix } => {
                instructions.push(Inst::StartPrefixCleanup {
                    initialized_prefix: *initialized_prefix,
                });
            }
            Op::ReleasePrefixElement {
                element_index,
                environment_slot,
            } => {
                instructions.push(Inst::LoadReleaseComponent {
                    access: physical_access(
                        ManagedVectorPhysicalAccessKind::PrefixCleanupLoad,
                        *element_index,
                        environment,
                        representations,
                    ),
                    environment_slot: *environment_slot,
                });
                instructions.push(Inst::ReleasePrefixElement {
                    element_index: *element_index,
                });
            }
            Op::FreeConstructionAllocation => {
                instructions.push(Inst::FreeConstructionAllocation);
            }
        }
    }
    Ok(LegalizedManagedVectorProgram {
        scenario: program.scenario,
        vector: program.vector,
        element_count: program.element_count,
        instructions: instructions.into_boxed_slice(),
    })
}

fn physical_access(
    kind: ManagedVectorPhysicalAccessKind,
    element_index: u32,
    component: &RepresentationMemoryComponent,
    representations: &RepresentationTable,
) -> ManagedVectorPhysicalAccessEvent {
    ManagedVectorPhysicalAccessEvent {
        kind,
        element_index,
        semantic_component_path: component.path.iter().copied().collect(),
        physical_offset: component.offset,
        machine_type: component.ty,
        access_width: representations.entries[component.representation].size,
        proven_alignment: component.alignment,
    }
}

#[derive(Default)]
struct LegalExecutionState {
    allocated: bool,
    constructing: bool,
    published: bool,
    drop_started: bool,
    destroyed: bool,
    committed: BTreeSet<u32>,
    stored_components: BTreeMap<u32, BTreeSet<Box<[u16]>>>,
    borrows: BTreeMap<LogicalBorrowIdentity, u32>,
    pending_promotion: Option<(LogicalPromotionIdentity, u32, LogicalBorrowIdentity)>,
    promotions: BTreeSet<LogicalPromotionIdentity>,
    pending_release: Option<(u32, ManagedVectorPhysicalAccessKind)>,
}

pub fn execute_legalized_managed_vector_lifecycle(
    program: &LegalizedManagedVectorProgram,
    source_program: &ManagedVectorLifecycleProgram,
    layout: &VectorElementLayout,
    plan: &VectorElementOwnershipPlan,
    representations: &RepresentationTable,
) -> Result<ManagedVectorTierTrace, ManagedVectorTraceError> {
    if program.scenario != source_program.scenario
        || program.vector != source_program.vector
        || program.element_count != source_program.element_count
    {
        return Err(ManagedVectorTraceError::InvalidProgram(
            "legalized program identity does not match source lifecycle",
        ));
    }
    let contract = ManagedVectorLifecycleContract::for_program(source_program, plan)?;
    let (function, environment) = callable_trace_components(layout, plan, representations)?;
    let expected_paths = BTreeSet::from([
        function.path.iter().copied().collect::<Box<[u16]>>(),
        environment.path.iter().copied().collect::<Box<[u16]>>(),
    ]);
    let path = contract.managed_component_path.clone();
    let mut state = LegalExecutionState::default();
    let mut events = Vec::new();
    let mut physical = Vec::new();
    let mut diagnostics = Vec::new();
    for instruction in program.instructions.iter() {
        use ManagedVectorLegalInstruction as Inst;
        match instruction {
            Inst::AllocateVector if !state.allocated => {
                state.allocated = true;
                events.push(ManagedVectorOwnershipEvent::VectorAllocationCreated {
                    vector: program.vector,
                });
            }
            Inst::StartConstruction if state.allocated && !state.constructing => {
                state.constructing = true;
                events.push(ManagedVectorOwnershipEvent::VectorConstructionStarted {
                    vector: program.vector,
                });
            }
            Inst::StoreComponent { access, .. }
                if state.constructing
                    && !state.published
                    && access.kind == ManagedVectorPhysicalAccessKind::ConstructionStore =>
            {
                validate_one_physical_access(access, layout, representations)?;
                state
                    .stored_components
                    .entry(access.element_index)
                    .or_default()
                    .insert(access.semantic_component_path.clone());
                physical.push(access.clone());
            }
            Inst::CommitElement { element_index }
                if state.stored_components.get(element_index) == Some(&expected_paths)
                    && *element_index == state.committed.len() as u32 =>
            {
                state.committed.insert(*element_index);
                events.push(ManagedVectorOwnershipEvent::ElementOwnershipCommitted {
                    vector: program.vector,
                    element_index: *element_index,
                    source: LogicalOwnershipIdentity::SourceElement(*element_index),
                    destination: LogicalOwnershipIdentity::VectorElement(*element_index),
                    component_path: path.clone(),
                });
            }
            Inst::PublishVector
                if state.committed.len() == program.element_count as usize && !state.published =>
            {
                state.published = true;
                events.push(ManagedVectorOwnershipEvent::VectorPublished {
                    vector: program.vector,
                });
            }
            Inst::LoadBorrowComponent { access }
                if state.published
                    && !state.drop_started
                    && access.kind == ManagedVectorPhysicalAccessKind::BorrowLoad =>
            {
                validate_one_physical_access(access, layout, representations)?;
                physical.push(access.clone());
            }
            Inst::StartBorrow {
                element_index,
                borrow,
            } if state.committed.contains(element_index) && !state.borrows.contains_key(borrow) => {
                let trailing = physical
                    .iter()
                    .rev()
                    .take(2)
                    .map(|access| access.semantic_component_path.clone())
                    .collect::<BTreeSet<_>>();
                if trailing != expected_paths {
                    return Err(ManagedVectorTraceError::InvalidProgram(
                        "borrow publication is not preceded by exact component loads",
                    ));
                }
                state.borrows.insert(*borrow, *element_index);
                events.push(ManagedVectorOwnershipEvent::InteriorBorrowStarted {
                    vector: program.vector,
                    element_index: *element_index,
                    borrow: *borrow,
                    source: LogicalOwnershipIdentity::VectorElement(*element_index),
                    component_path: path.clone(),
                });
            }
            Inst::UseBorrow { borrow } if state.borrows.contains_key(borrow) => {}
            Inst::RetainEnvironment {
                element_index,
                borrow,
                promotion,
                ..
            } if state.pending_promotion.is_none()
                && !state.promotions.contains(promotion)
                && state.borrows.get(borrow) == Some(element_index) =>
            {
                state.pending_promotion = Some((*promotion, *element_index, *borrow));
                events.push(ManagedVectorOwnershipEvent::EnvironmentRetained {
                    vector: program.vector,
                    element_index: *element_index,
                    borrow: *borrow,
                    promotion: *promotion,
                    source: LogicalOwnershipIdentity::VectorElement(*element_index),
                    destination: LogicalOwnershipIdentity::Promoted(promotion.0),
                    component_path: path.clone(),
                    operation: ManagedElementRetainOperationIdentity::RetainEnvironmentV1,
                });
            }
            Inst::PublishPromotion { promotion }
                if state
                    .pending_promotion
                    .is_some_and(|pending| pending.0 == *promotion) =>
            {
                state.pending_promotion = None;
                state.promotions.insert(*promotion);
                events.push(ManagedVectorOwnershipEvent::PromotedOwnershipPublished {
                    vector: program.vector,
                    promotion: *promotion,
                    ownership: LogicalOwnershipIdentity::Promoted(promotion.0),
                });
            }
            Inst::EndBorrow { borrow } if state.borrows.remove(borrow).is_some() => {
                events.push(ManagedVectorOwnershipEvent::InteriorBorrowEnded {
                    vector: program.vector,
                    borrow: *borrow,
                });
            }
            Inst::TryPublishedDrop if state.published && !state.drop_started => {
                if state.borrows.is_empty() {
                    state.drop_started = true;
                    events.push(ManagedVectorOwnershipEvent::PublishedVectorDropStarted {
                        vector: program.vector,
                    });
                } else {
                    diagnostics.push(ManagedVectorDiagnosticEvent::VectorDropRejectedLiveBorrow {
                        active_borrows: state.borrows.len().try_into().unwrap_or(u32::MAX),
                    });
                }
            }
            Inst::LoadReleaseComponent {
                access,
                environment_slot: _,
            } if state.drop_started
                && matches!(
                    access.kind,
                    ManagedVectorPhysicalAccessKind::PublishedDropLoad
                        | ManagedVectorPhysicalAccessKind::PrefixCleanupLoad
                )
                && access.semantic_component_path.as_ref() == environment.path.as_slice() =>
            {
                validate_one_physical_access(access, layout, representations)?;
                state.pending_release = Some((access.element_index, access.kind));
                physical.push(access.clone());
            }
            Inst::ReleaseVectorElement { element_index }
                if state.pending_release
                    == Some((
                        *element_index,
                        ManagedVectorPhysicalAccessKind::PublishedDropLoad,
                    ))
                    && state.committed.remove(element_index) =>
            {
                state.pending_release = None;
                events.push(ManagedVectorOwnershipEvent::PublishedElementReleased {
                    vector: program.vector,
                    element_index: *element_index,
                    ownership: LogicalOwnershipIdentity::VectorElement(*element_index),
                    component_path: path.clone(),
                    operation: ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1,
                });
            }
            Inst::FreePublishedVector
                if state.drop_started && state.committed.is_empty() && state.allocated =>
            {
                state.allocated = false;
                events.push(ManagedVectorOwnershipEvent::VectorAllocationFreed {
                    vector: program.vector,
                });
            }
            Inst::DestroyVector if !state.allocated && !state.destroyed => {
                state.destroyed = true;
                events.push(ManagedVectorOwnershipEvent::VectorDestroyed {
                    vector: program.vector,
                });
            }
            Inst::UsePromoted { promotion } if state.promotions.contains(promotion) => {}
            Inst::ReleasePromoted { promotion, .. }
                if state.destroyed && state.promotions.remove(promotion) =>
            {
                events.push(ManagedVectorOwnershipEvent::PromotedEnvironmentReleased {
                    vector: program.vector,
                    promotion: *promotion,
                    ownership: LogicalOwnershipIdentity::Promoted(promotion.0),
                    operation: ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1,
                });
            }
            Inst::RejectElementPreparation { element_index }
                if *element_index == state.committed.len() as u32 =>
            {
                diagnostics.push(
                    ManagedVectorDiagnosticEvent::ConstructionPreparationRejected {
                        element_index: *element_index,
                    },
                );
            }
            Inst::StartPrefixCleanup { initialized_prefix }
                if !state.published && *initialized_prefix == state.committed.len() as u32 =>
            {
                state.drop_started = true;
                events.push(
                    ManagedVectorOwnershipEvent::ConstructionPrefixCleanupStarted {
                        vector: program.vector,
                        initialized_prefix: *initialized_prefix,
                    },
                );
            }
            Inst::ReleasePrefixElement { element_index }
                if state.pending_release
                    == Some((
                        *element_index,
                        ManagedVectorPhysicalAccessKind::PrefixCleanupLoad,
                    ))
                    && state.committed.remove(element_index) =>
            {
                state.pending_release = None;
                events.push(
                    ManagedVectorOwnershipEvent::ConstructionPrefixElementReleased {
                        vector: program.vector,
                        element_index: *element_index,
                        ownership: LogicalOwnershipIdentity::VectorElement(*element_index),
                        component_path: path.clone(),
                        operation: ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1,
                    },
                );
            }
            Inst::FreeConstructionAllocation
                if state.drop_started && state.committed.is_empty() && state.allocated =>
            {
                state.allocated = false;
                state.destroyed = true;
                events.push(ManagedVectorOwnershipEvent::ConstructionAllocationFreed {
                    vector: program.vector,
                });
            }
            _ => {
                return Err(ManagedVectorTraceError::InvalidProgram(
                    "legalized instruction violates ownership or access state",
                ));
            }
        }
    }
    let semantic = ManagedVectorOwnershipTrace::new(events);
    verify_managed_vector_ownership_trace(&contract, &semantic)?;
    Ok(ManagedVectorTierTrace {
        tier: ManagedVectorTraceTier::LegalizedLir,
        semantic,
        physical_accesses: physical.into_boxed_slice(),
        diagnostics: diagnostics.into_boxed_slice(),
    })
}

pub fn validate_managed_vector_physical_accesses(
    accesses: &[ManagedVectorPhysicalAccessEvent],
    layout: &VectorElementLayout,
    representations: &RepresentationTable,
) -> Result<(), ManagedVectorTraceError> {
    for access in accesses {
        validate_one_physical_access(access, layout, representations)?;
        if matches!(
            access.kind,
            ManagedVectorPhysicalAccessKind::PublishedDropLoad
                | ManagedVectorPhysicalAccessKind::PrefixCleanupLoad
        ) && access.machine_type == LirType::FunctionRef
        {
            return Err(ManagedVectorTraceError::PhysicalAccessMismatch);
        }
    }
    Ok(())
}

fn validate_one_physical_access(
    access: &ManagedVectorPhysicalAccessEvent,
    layout: &VectorElementLayout,
    representations: &RepresentationTable,
) -> Result<(), ManagedVectorTraceError> {
    let component = layout
        .components
        .iter()
        .find(|component| component.path.as_slice() == access.semantic_component_path.as_ref())
        .ok_or(ManagedVectorTraceError::PhysicalAccessMismatch)?;
    if component.offset != access.physical_offset
        || component.ty != access.machine_type
        || representations.entries[component.representation].size != access.access_width
        || component.alignment != access.proven_alignment
        || access
            .element_index
            .checked_mul(layout.stride)
            .and_then(|offset| offset.checked_add(access.physical_offset))
            .and_then(|offset| offset.checked_add(access.access_width))
            .is_none()
        || access
            .physical_offset
            .checked_add(access.access_width)
            .is_none_or(|end| end > layout.size)
    {
        return Err(ManagedVectorTraceError::PhysicalAccessMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::target_layout::SelectedTarget;
    use crate::compiler::vector_element_layout::{
        VectorElementEvidence, derive_vector_element_layout,
    };
    use crate::compiler::vector_element_ownership::derive_vector_element_ownership_plan;
    use crate::lir::module::RepresentationTable;
    use crate::pcg::ids::CallableEntrySignatureId;
    use crate::structure_graph::{ConcreteStructure, StructureGraph};

    struct TraceFixture {
        representations: RepresentationTable,
        layout: VectorElementLayout,
        plan: VectorElementOwnershipPlan,
    }

    fn fixture(unrelated: u32) -> TraceFixture {
        let target = SelectedTarget::bootstrap_host();
        let mut structures = StructureGraph::new();
        for _ in 0..unrelated {
            structures.nodes.push(ConcreteStructure::Unit);
        }
        let structure = structures.nodes.push(ConcreteStructure::Closure);
        let mut representations = RepresentationTable::bootstrap(target.layout()).unwrap();
        for ordinal in 0..unrelated {
            representations
                .push_callable(CallableEntrySignatureId::from_u32(ordinal), target.layout())
                .unwrap();
        }
        let representation = representations
            .push_callable(
                CallableEntrySignatureId::from_u32(unrelated),
                target.layout(),
            )
            .unwrap();
        let layout = derive_vector_element_layout(
            structure,
            representation,
            &structures,
            &representations,
            &target,
            VectorElementEvidence::Static,
        )
        .unwrap();
        let plan = derive_vector_element_ownership_plan(&layout, &representations).unwrap();
        TraceFixture {
            representations,
            layout,
            plan,
        }
    }

    fn run_pre_native(
        scenario: ManagedVectorLifecycleScenario,
        fixture: &TraceFixture,
    ) -> (ManagedVectorTierTrace, ManagedVectorTierTrace) {
        let source = managed_vector_lifecycle_program(scenario);
        let abstract_trace =
            execute_abstract_managed_vector_lifecycle(&source, &fixture.plan).unwrap();
        let legal = legalize_managed_vector_lifecycle(
            &source,
            &fixture.layout,
            &fixture.plan,
            &fixture.representations,
        )
        .unwrap();
        let lir_trace = execute_legalized_managed_vector_lifecycle(
            &legal,
            &source,
            &fixture.layout,
            &fixture.plan,
            &fixture.representations,
        )
        .unwrap();
        (abstract_trace, lir_trace)
    }

    #[test]
    fn every_v23e_scenario_has_equal_abstract_and_legalized_semantic_traces() {
        let fixture = fixture(0);
        for scenario in [
            ManagedVectorLifecycleScenario::PrincipalFullLifecycle,
            ManagedVectorLifecycleScenario::MultiplePromotion,
            ManagedVectorLifecycleScenario::EqualNativePointerBits,
            ManagedVectorLifecycleScenario::ConstructionFailureAfterElementZero,
            ManagedVectorLifecycleScenario::BorrowFirewall,
            ManagedVectorLifecycleScenario::EmptyVector,
        ] {
            let source = managed_vector_lifecycle_program(scenario);
            let contract =
                ManagedVectorLifecycleContract::for_program(&source, &fixture.plan).unwrap();
            let (abstract_trace, lir_trace) = run_pre_native(scenario, &fixture);
            verify_managed_vector_ownership_trace(&contract, &abstract_trace.semantic).unwrap();
            verify_managed_vector_ownership_trace(&contract, &lir_trace.semantic).unwrap();
            compare_managed_vector_semantic_traces(&abstract_trace.semantic, &lir_trace.semantic)
                .unwrap();
            assert_eq!(abstract_trace.diagnostics, lir_trace.diagnostics);
            validate_managed_vector_physical_accesses(
                &lir_trace.physical_accesses,
                &fixture.layout,
                &fixture.representations,
            )
            .unwrap();
        }
    }

    #[test]
    fn canonical_trace_identity_excludes_pointer_bits_and_local_arenas() {
        let first = fixture(0);
        let second = fixture(9);
        assert_ne!(first.layout.representation, second.layout.representation);
        let first_program = managed_vector_lifecycle_program(
            ManagedVectorLifecycleScenario::PrincipalFullLifecycle,
        );
        let mut second_program = first_program.clone();
        for operation in second_program.operations.iter_mut() {
            if let ManagedVectorLifecycleOperation::CommitElement {
                function_ref_bits,
                environment_pointer_bits,
                ..
            } = operation
            {
                *function_ref_bits = function_ref_bits.wrapping_add(0x1111);
                *environment_pointer_bits = environment_pointer_bits.wrapping_add(0x2222);
            }
        }
        let first_trace =
            execute_abstract_managed_vector_lifecycle(&first_program, &first.plan).unwrap();
        let second_trace =
            execute_abstract_managed_vector_lifecycle(&second_program, &second.plan).unwrap();
        assert_eq!(
            first_trace.semantic.canonical_encoding,
            second_trace.semantic.canonical_encoding
        );
        assert_eq!(
            first_trace.semantic.stable_fingerprint,
            second_trace.semantic.stable_fingerprint
        );
    }

    #[test]
    fn equal_pointer_bits_keep_distinct_logical_vector_ownership() {
        let fixture = fixture(0);
        let (abstract_trace, lir_trace) = run_pre_native(
            ManagedVectorLifecycleScenario::EqualNativePointerBits,
            &fixture,
        );
        compare_managed_vector_semantic_traces(&abstract_trace.semantic, &lir_trace.semantic)
            .unwrap();
        let released = abstract_trace
            .semantic
            .events
            .iter()
            .filter_map(|event| match event {
                ManagedVectorOwnershipEvent::PublishedElementReleased { ownership, .. } => {
                    Some(*ownership)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(
            released,
            vec![
                LogicalOwnershipIdentity::VectorElement(0),
                LogicalOwnershipIdentity::VectorElement(1),
            ]
        );
    }

    #[test]
    fn ordinary_borrow_loads_have_zero_rc_and_drop_never_loads_function_ref() {
        let fixture = fixture(0);
        let (_, lir_trace) = run_pre_native(
            ManagedVectorLifecycleScenario::PrincipalFullLifecycle,
            &fixture,
        );
        let borrow_loads = lir_trace
            .physical_accesses
            .iter()
            .filter(|access| access.kind == ManagedVectorPhysicalAccessKind::BorrowLoad)
            .collect::<Vec<_>>();
        assert_eq!(borrow_loads.len(), 2);
        assert!(
            borrow_loads
                .iter()
                .any(|access| access.machine_type == LirType::FunctionRef)
        );
        assert!(
            borrow_loads
                .iter()
                .any(|access| access.machine_type == LirType::EnvironmentRef)
        );
        assert!(lir_trace.physical_accesses.iter().all(|access| {
            !matches!(
                access.kind,
                ManagedVectorPhysicalAccessKind::PublishedDropLoad
                    | ManagedVectorPhysicalAccessKind::PrefixCleanupLoad
            ) || access.machine_type == LirType::EnvironmentRef
        }));
        assert_eq!(
            lir_trace
                .semantic
                .events
                .iter()
                .filter(|event| matches!(
                    event,
                    ManagedVectorOwnershipEvent::EnvironmentRetained { .. }
                ))
                .count(),
            1
        );
    }

    #[test]
    fn verifier_rejects_missing_duplicate_reordered_and_wrong_component_events() {
        let fixture = fixture(0);
        let program = managed_vector_lifecycle_program(
            ManagedVectorLifecycleScenario::PrincipalFullLifecycle,
        );
        let contract =
            ManagedVectorLifecycleContract::for_program(&program, &fixture.plan).unwrap();
        let (reference, _) = run_pre_native(
            ManagedVectorLifecycleScenario::PrincipalFullLifecycle,
            &fixture,
        );

        let retain_index = reference
            .semantic
            .events
            .iter()
            .position(|event| {
                matches!(
                    event,
                    ManagedVectorOwnershipEvent::EnvironmentRetained { .. }
                )
            })
            .unwrap();
        let mut missing_retain = reference.semantic.events.to_vec();
        missing_retain.remove(retain_index);
        assert!(
            verify_managed_vector_ownership_trace(
                &contract,
                &ManagedVectorOwnershipTrace::new(missing_retain)
            )
            .is_err()
        );

        let mut duplicate_release = reference.semantic.events.to_vec();
        let release = duplicate_release
            .iter()
            .find(|event| {
                matches!(
                    event,
                    ManagedVectorOwnershipEvent::PublishedElementReleased { .. }
                )
            })
            .unwrap()
            .clone();
        let free_index = duplicate_release
            .iter()
            .position(|event| {
                matches!(
                    event,
                    ManagedVectorOwnershipEvent::VectorAllocationFreed { .. }
                )
            })
            .unwrap();
        duplicate_release.insert(free_index, release);
        assert!(
            verify_managed_vector_ownership_trace(
                &contract,
                &ManagedVectorOwnershipTrace::new(duplicate_release)
            )
            .is_err()
        );

        let mut early_free = reference.semantic.events.to_vec();
        let free = early_free.remove(free_index);
        let first_release = early_free
            .iter()
            .position(|event| {
                matches!(
                    event,
                    ManagedVectorOwnershipEvent::PublishedElementReleased { .. }
                )
            })
            .unwrap();
        early_free.insert(first_release, free);
        assert!(
            verify_managed_vector_ownership_trace(
                &contract,
                &ManagedVectorOwnershipTrace::new(early_free)
            )
            .is_err()
        );

        let mut function_release = reference.semantic.events.to_vec();
        let event = function_release
            .iter_mut()
            .find(|event| {
                matches!(
                    event,
                    ManagedVectorOwnershipEvent::PublishedElementReleased { .. }
                )
            })
            .unwrap();
        if let ManagedVectorOwnershipEvent::PublishedElementReleased { component_path, .. } = event
        {
            *component_path = Box::new([0]);
        }
        assert!(
            verify_managed_vector_ownership_trace(
                &contract,
                &ManagedVectorOwnershipTrace::new(function_release)
            )
            .is_err()
        );
    }

    #[test]
    fn trace_cache_and_differential_comparison_fail_closed() {
        let fixture = fixture(0);
        let (principal, _) = run_pre_native(
            ManagedVectorLifecycleScenario::PrincipalFullLifecycle,
            &fixture,
        );
        let (empty, _) = run_pre_native(ManagedVectorLifecycleScenario::EmptyVector, &fixture);
        let mut cache = ManagedVectorTraceIdentityCache::default();
        cache.insert(&principal.semantic).unwrap();
        assert_eq!(
            cache.insert_with_fingerprint(
                principal.semantic.stable_fingerprint.0,
                &empty.semantic.canonical_encoding,
            ),
            Err(ManagedVectorTraceError::StableTraceHashCollision)
        );
        let error = compare_managed_vector_semantic_traces(&principal.semantic, &empty.semantic)
            .unwrap_err();
        assert!(matches!(
            error,
            ManagedVectorTraceError::Differential { event_index: 2, .. }
        ));
    }

    #[test]
    fn physical_access_tampering_fails_closed() {
        let fixture = fixture(0);
        let (_, lir_trace) = run_pre_native(
            ManagedVectorLifecycleScenario::PrincipalFullLifecycle,
            &fixture,
        );
        let mut accesses = lir_trace.physical_accesses.to_vec();
        accesses[0].physical_offset = accesses[0].physical_offset.saturating_add(1);
        assert_eq!(
            validate_managed_vector_physical_accesses(
                &accesses,
                &fixture.layout,
                &fixture.representations,
            ),
            Err(ManagedVectorTraceError::PhysicalAccessMismatch)
        );
    }
}
