//! Stable ownership plans for one fixed direct `Vector<A>` element.
//!
//! This module stops at semantic planning. It emits no RC instruction, vector
//! store, drop loop, or native code. Existing provenance and heap-prefix
//! authorities are borrowed for validation rather than duplicated here.

use crate::compiler::canonical_identity::{
    digest_canonical_bytes, encode_bytes, encode_fingerprint, encode_len,
};
use crate::compiler::heap_traversal::{
    AtomicTraversalElement, HeapTraversalCapabilityError, HeapTraversalConstruction,
    HeapTraversalDestinationState, InitializedPrefixId, NormalizedTraversalEvent,
    RawInitializationDebugPolicy, RawTraversalDestinationId, TraversalDescriptor,
    TraversalDescriptorId, TraversalElementOwnershipAction,
};
use crate::compiler::optimizer_fingerprint::StableCandidateFingerprint;
use crate::compiler::target_layout::TargetDataLayout;
use crate::compiler::vector_element_layout::{
    CheckedVectorAllocation, StableVectorElementLayoutFingerprint, VECTOR_RUNTIME_HEADER_BYTES,
    VectorElementLayout, VectorElementLayoutError, VectorElementOwnershipProfile,
    checked_vector_allocation, checked_vector_element_address, lir_type_tag,
    maximum_safe_allocation_bytes,
};
use crate::lir::ids::{BorrowRegionId, CleanupPlanId, OwnershipAtomId, ValueBundleId};
use crate::lir::module::{OwnershipClass, RepresentationTable};
use crate::lir::provenance::{
    BorrowRoot, CleanupAction, OwnershipAtomOrigin, OwnershipAtomState, OwnershipFrame,
    OwnershipProvenance, OwnershipUseSite, ProvenanceError,
};
use crate::lir::types::LirType;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::Arc;

pub const VECTOR_ELEMENT_OWNERSHIP_PLAN_SCHEMA_VERSION: u32 = 1;
pub const VECTOR_ELEMENT_DROP_GLUE_SCHEMA_VERSION: u32 = 1;
const VECTOR_ELEMENT_OWNERSHIP_PLAN_IDENTITY_DOMAIN: &str = "loom.vector.element-ownership-plan.v1";
const VECTOR_ELEMENT_DROP_GLUE_IDENTITY_DOMAIN: &str = "loom.vector.element-drop-glue.v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableVectorElementOwnershipPlanFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VectorElementDropGlueIdentity(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ManagedElementDropOperationIdentity {
    ReleaseOwnedEnvironmentV1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VectorElementTransferProtocol {
    AtomicInitializedPrefixV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedElementComponentPlan {
    pub semantic_path: Box<[u16]>,
    pub physical_offset: u32,
    pub machine_type: LirType,
    pub component_size: u32,
    pub required_alignment: u32,
    pub ownership_class: OwnershipClass,
    pub drop_operation: ManagedElementDropOperationIdentity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VectorElementOwnershipPlan {
    pub element_layout_fingerprint: StableVectorElementLayoutFingerprint,
    element_layout_canonical_encoding: Box<[u8]>,
    pub managed_components: Box<[ManagedElementComponentPlan]>,
    pub drop_glue: VectorElementDropGlueIdentity,
    pub transfer_protocol: VectorElementTransferProtocol,
    pub canonical_encoding: Box<[u8]>,
    pub stable_fingerprint: StableVectorElementOwnershipPlanFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum VectorElementOwnershipPlanError {
    #[error("the vector element layout is not a managed direct layout")]
    ManagedDirectLayoutRequired,
    #[error("V2.3 supports exactly one managed element component")]
    ManagedComponentCountNotSupported,
    #[error("a managed component is absent from the representation table")]
    MissingManagedComponentRepresentation,
    #[error("a managed component does not have an exact scalar machine representation")]
    InvalidManagedComponentRepresentation,
    #[error("managed component type {0:?} has no V2.3 release identity")]
    UnsupportedManagedComponentType(LirType),
    #[error("the vector payload alignment is insufficient for a managed component")]
    ManagedComponentBaseAlignmentInsufficient,
    #[error("a managed component offset is not naturally aligned")]
    ManagedComponentOffsetMisaligned,
    #[error("the element stride misaligns a managed component in later elements")]
    ManagedComponentStrideMisaligned,
    #[error("a stable ownership-plan fingerprint was reused for unequal canonical bytes")]
    FingerprintCollision,
    #[error("the ownership plan no longer matches its canonical stable identity")]
    CorruptStableIdentity,
    #[error("the ownership plan does not match the supplied element layout")]
    ElementLayoutIdentityMismatch,
}

#[derive(Default)]
pub struct VectorElementOwnershipPlanCache {
    published:
        HashMap<StableVectorElementOwnershipPlanFingerprint, Arc<VectorElementOwnershipPlan>>,
}

impl VectorElementOwnershipPlanCache {
    pub fn intern(
        &mut self,
        plan: VectorElementOwnershipPlan,
    ) -> Result<Arc<VectorElementOwnershipPlan>, VectorElementOwnershipPlanError> {
        if let Some(existing) = self.published.get(&plan.stable_fingerprint) {
            if existing.canonical_encoding != plan.canonical_encoding {
                return Err(VectorElementOwnershipPlanError::FingerprintCollision);
            }
            return Ok(Arc::clone(existing));
        }
        plan.validate_stable_identity()?;
        let fingerprint = plan.stable_fingerprint;
        let plan = Arc::new(plan);
        self.published.insert(fingerprint, Arc::clone(&plan));
        Ok(plan)
    }
}

impl VectorElementOwnershipPlan {
    pub fn element_layout_canonical_encoding(&self) -> &[u8] {
        &self.element_layout_canonical_encoding
    }

    pub fn canonical_encoding(&self) -> &[u8] {
        &self.canonical_encoding
    }

    pub fn stable_fingerprint(&self) -> StableVectorElementOwnershipPlanFingerprint {
        self.stable_fingerprint
    }

    pub fn validate_stable_identity(&self) -> Result<(), VectorElementOwnershipPlanError> {
        let expected = digest_canonical_bytes(
            VECTOR_ELEMENT_OWNERSHIP_PLAN_IDENTITY_DOMAIN,
            &self.canonical_encoding,
        );
        if expected != self.stable_fingerprint.0 {
            return Err(VectorElementOwnershipPlanError::CorruptStableIdentity);
        }
        Ok(())
    }

    pub fn validate_integrity(
        &self,
        layout: &VectorElementLayout,
        representations: &RepresentationTable,
    ) -> Result<(), VectorElementOwnershipPlanError> {
        self.validate_stable_identity()?;
        layout
            .validate_stable_identity()
            .map_err(|_| VectorElementOwnershipPlanError::ElementLayoutIdentityMismatch)?;
        if self.element_layout_fingerprint != layout.stable_fingerprint
            || self.element_layout_canonical_encoding.as_ref() != layout.canonical_encoding.as_ref()
        {
            return Err(VectorElementOwnershipPlanError::ElementLayoutIdentityMismatch);
        }
        let rebuilt = derive_vector_element_ownership_plan(layout, representations)?;
        if self.canonical_encoding != rebuilt.canonical_encoding
            || self.stable_fingerprint != rebuilt.stable_fingerprint
        {
            return Err(VectorElementOwnershipPlanError::CorruptStableIdentity);
        }
        Ok(())
    }
}

/// Implements `impl:COLL-VECTOR-MANAGED-OWNERSHIP-PLAN`.
/// Validates `impl:COLL-VECTOR-MANAGED-OWNERSHIP-PLAN-VALIDATOR`.
pub fn derive_vector_element_ownership_plan(
    layout: &VectorElementLayout,
    representations: &RepresentationTable,
) -> Result<VectorElementOwnershipPlan, VectorElementOwnershipPlanError> {
    let VectorElementOwnershipProfile::ManagedDirect {
        managed_component_count,
    } = layout.ownership
    else {
        return Err(VectorElementOwnershipPlanError::ManagedDirectLayoutRequired);
    };
    if managed_component_count != 1 {
        return Err(VectorElementOwnershipPlanError::ManagedComponentCountNotSupported);
    }

    let mut managed_components = Vec::new();
    for component in &layout.components {
        let representation = representations
            .get(component.representation)
            .ok_or(VectorElementOwnershipPlanError::MissingManagedComponentRepresentation)?;
        if representation.ownership != OwnershipClass::Managed {
            continue;
        }
        if representation.aggregate.is_some()
            || representation.components.as_slice() != [component.ty]
            || representation.size == 0
            || representation.alignment == 0
            || component.alignment != representation.alignment
        {
            return Err(VectorElementOwnershipPlanError::InvalidManagedComponentRepresentation);
        }
        let drop_operation = match component.ty {
            LirType::EnvironmentRef => {
                ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1
            }
            unsupported => {
                return Err(
                    VectorElementOwnershipPlanError::UnsupportedManagedComponentType(unsupported),
                );
            }
        };
        let required_alignment = representation.alignment;
        if layout.alignment < required_alignment {
            return Err(VectorElementOwnershipPlanError::ManagedComponentBaseAlignmentInsufficient);
        }
        if component.offset % required_alignment != 0 {
            return Err(VectorElementOwnershipPlanError::ManagedComponentOffsetMisaligned);
        }
        if layout.stride % required_alignment != 0 {
            return Err(VectorElementOwnershipPlanError::ManagedComponentStrideMisaligned);
        }
        managed_components.push(ManagedElementComponentPlan {
            semantic_path: component.path.iter().copied().collect(),
            physical_offset: component.offset,
            machine_type: component.ty,
            component_size: representation.size,
            required_alignment,
            ownership_class: OwnershipClass::Managed,
            drop_operation,
        });
    }
    if managed_components.len() != usize::from(managed_component_count) {
        return Err(VectorElementOwnershipPlanError::ManagedComponentCountNotSupported);
    }
    managed_components.sort_by(|left, right| left.semantic_path.cmp(&right.semantic_path));
    let drop_glue = fingerprint_drop_glue(
        layout.stable_fingerprint,
        &layout.canonical_encoding,
        &managed_components,
    );
    let transfer_protocol = VectorElementTransferProtocol::AtomicInitializedPrefixV1;
    let canonical_encoding = encode_ownership_plan(
        layout.stable_fingerprint,
        &layout.canonical_encoding,
        &managed_components,
        drop_glue,
        transfer_protocol,
    );
    let stable_fingerprint = StableVectorElementOwnershipPlanFingerprint(digest_canonical_bytes(
        VECTOR_ELEMENT_OWNERSHIP_PLAN_IDENTITY_DOMAIN,
        &canonical_encoding,
    ));
    Ok(VectorElementOwnershipPlan {
        element_layout_fingerprint: layout.stable_fingerprint,
        element_layout_canonical_encoding: layout.canonical_encoding.clone(),
        managed_components: managed_components.into_boxed_slice(),
        drop_glue,
        transfer_protocol,
        canonical_encoding,
        stable_fingerprint,
    })
}

fn fingerprint_drop_glue(
    layout: StableVectorElementLayoutFingerprint,
    layout_canonical_encoding: &[u8],
    managed_components: &[ManagedElementComponentPlan],
) -> VectorElementDropGlueIdentity {
    let mut bytes = Vec::new();
    push_u32(&mut bytes, VECTOR_ELEMENT_DROP_GLUE_SCHEMA_VERSION);
    encode_fingerprint(&mut bytes, layout.0);
    encode_bytes(&mut bytes, layout_canonical_encoding);
    encode_len(&mut bytes, managed_components.len());
    for component in managed_components {
        encode_managed_component(&mut bytes, component);
    }
    VectorElementDropGlueIdentity(digest_canonical_bytes(
        VECTOR_ELEMENT_DROP_GLUE_IDENTITY_DOMAIN,
        &bytes,
    ))
}

fn encode_ownership_plan(
    layout: StableVectorElementLayoutFingerprint,
    layout_canonical_encoding: &[u8],
    managed_components: &[ManagedElementComponentPlan],
    drop_glue: VectorElementDropGlueIdentity,
    transfer: VectorElementTransferProtocol,
) -> Box<[u8]> {
    let mut bytes = Vec::new();
    push_u32(&mut bytes, VECTOR_ELEMENT_OWNERSHIP_PLAN_SCHEMA_VERSION);
    encode_fingerprint(&mut bytes, layout.0);
    encode_bytes(&mut bytes, layout_canonical_encoding);
    encode_len(&mut bytes, managed_components.len());
    for component in managed_components {
        encode_managed_component(&mut bytes, component);
    }
    push_fingerprint(&mut bytes, drop_glue.0);
    bytes.push(match transfer {
        VectorElementTransferProtocol::AtomicInitializedPrefixV1 => 0,
    });
    bytes.into_boxed_slice()
}

fn encode_managed_component(bytes: &mut Vec<u8>, component: &ManagedElementComponentPlan) {
    push_u64(bytes, component.semantic_path.len() as u64);
    for ordinal in &component.semantic_path {
        bytes.extend_from_slice(&ordinal.to_le_bytes());
    }
    push_u32(bytes, component.physical_offset);
    bytes.push(lir_type_tag(component.machine_type));
    push_u32(bytes, component.component_size);
    push_u32(bytes, component.required_alignment);
    bytes.push(match component.ownership_class {
        OwnershipClass::Trivial => 0,
        OwnershipClass::Managed => 1,
        OwnershipClass::BorrowableReference => 2,
    });
    bytes.push(match component.drop_operation {
        ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1 => 0,
    });
}

fn push_u32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn push_u64(bytes: &mut Vec<u8>, value: u64) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn push_fingerprint(bytes: &mut Vec<u8>, fingerprint: StableCandidateFingerprint) {
    for lane in fingerprint.0 {
        push_u64(bytes, lane);
    }
}

fn fingerprint_bytes(domain: &'static str, bytes: &[u8]) -> StableCandidateFingerprint {
    digest_canonical_bytes(domain, bytes)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ManagedVectorAllocationError {
    #[error("managed vector elements must have a fixed nonzero direct stride")]
    InvalidManagedElementLayout,
    #[error("the vector allocation alignment is invalid")]
    InvalidVectorAllocationAlignment,
    #[error("the vector payload size overflowed")]
    VectorPayloadSizeOverflow,
    #[error("the aligned vector payload offset overflowed")]
    VectorPayloadOffsetOverflow,
    #[error("the complete vector allocation size overflowed")]
    VectorAllocationSizeOverflow,
    #[error("the complete vector allocation exceeds the target addressable object limit")]
    VectorAllocationExceedsTargetLimit,
    #[error("the complete vector allocation exceeds the allocator object limit")]
    VectorAllocationExceedsAllocatorLimit,
    #[error("the selected target has no supported allocation address width")]
    UnsupportedTargetAddressWidth,
}

/// Implements `impl:COLL-VECTOR-MANAGED-ALLOCATION-PROOF`.
/// Validates `impl:COLL-VECTOR-MANAGED-ALLOCATION-PROOF-VALIDATOR`.
pub fn checked_managed_vector_allocation(
    length: u64,
    layout: &VectorElementLayout,
    target: &TargetDataLayout,
    allocator_maximum_bytes: u64,
) -> Result<CheckedVectorAllocation, ManagedVectorAllocationError> {
    if layout.stride == 0
        || layout.size == 0
        || !matches!(
            layout.ownership,
            VectorElementOwnershipProfile::ManagedDirect { .. }
        )
    {
        return Err(ManagedVectorAllocationError::InvalidManagedElementLayout);
    }
    let allocation_alignment = u64::from(target.pointer_alignment.max(layout.alignment));
    if allocation_alignment == 0 || !allocation_alignment.is_power_of_two() {
        return Err(ManagedVectorAllocationError::InvalidVectorAllocationAlignment);
    }
    let payload_offset = checked_align_up_allocation(
        VECTOR_RUNTIME_HEADER_BYTES,
        allocation_alignment,
        ManagedVectorAllocationError::VectorPayloadOffsetOverflow,
    )?;
    let payload_bytes = length
        .checked_mul(u64::from(layout.stride))
        .ok_or(ManagedVectorAllocationError::VectorPayloadSizeOverflow)?;
    let body_end = payload_offset
        .checked_add(payload_bytes)
        .ok_or(ManagedVectorAllocationError::VectorAllocationSizeOverflow)?;
    let allocation_bytes = checked_align_up_allocation(
        body_end,
        allocation_alignment,
        ManagedVectorAllocationError::VectorAllocationSizeOverflow,
    )?;
    let maximum_bytes = maximum_safe_allocation_bytes(target).map_err(|error| match error {
        VectorElementLayoutError::UnsupportedTargetAddressWidth => {
            ManagedVectorAllocationError::UnsupportedTargetAddressWidth
        }
        _ => ManagedVectorAllocationError::VectorAllocationExceedsTargetLimit,
    })?;
    if allocation_bytes > maximum_bytes {
        return Err(ManagedVectorAllocationError::VectorAllocationExceedsTargetLimit);
    }
    if allocation_bytes > allocator_maximum_bytes {
        return Err(ManagedVectorAllocationError::VectorAllocationExceedsAllocatorLimit);
    }
    let allocation = checked_vector_allocation(length, layout, target)
        .map_err(|_| ManagedVectorAllocationError::VectorAllocationExceedsTargetLimit)?;
    debug_assert_eq!(allocation.payload_offset, payload_offset);
    debug_assert_eq!(allocation.payload_bytes, payload_bytes);
    debug_assert_eq!(allocation.allocation_alignment, allocation_alignment);
    debug_assert_eq!(allocation.allocation_bytes, allocation_bytes);
    Ok(allocation)
}

fn checked_align_up_allocation(
    value: u64,
    alignment: u64,
    overflow: ManagedVectorAllocationError,
) -> Result<u64, ManagedVectorAllocationError> {
    value
        .checked_add(alignment - 1)
        .map(|candidate| candidate & !(alignment - 1))
        .ok_or(overflow)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedVectorComponentStore {
    pub semantic_path: Box<[u16]>,
    pub source_value: crate::lir::ids::ValueId,
    pub destination_offset: u64,
    pub machine_type: LirType,
    pub proven_alignment: u32,
    pub managed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManagedVectorCommitStep {
    Store(ManagedVectorComponentStore),
    PublishInitializedPrefix {
        prior: InitializedPrefixId,
        published: InitializedPrefixId,
    },
}

/// The only V2.3B lowering form for the infallible physical commit region.
/// Its closed step enum cannot express allocation, validation, callbacks,
/// retain/release, cleanup edges, or recoverable control flow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedVectorCommitRegion {
    pub steps: Box<[ManagedVectorCommitStep]>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ManagedVectorCommitRegionError {
    #[error("the commit region does not contain exactly the classified component stores")]
    ComponentStoreShapeMismatch,
    #[error("a commit store does not use its classifier-derived path, offset, type, or alignment")]
    ComponentStoreContractMismatch,
    #[error("the commit region must publish the prefix exactly once and last")]
    PrefixPublicationShapeMismatch,
}

/// Implements `impl:COLL-VECTOR-MANAGED-COMMIT-REGION`.
/// Validates `impl:COLL-VECTOR-MANAGED-COMMIT-REGION-VALIDATOR`.
pub fn validate_managed_vector_commit_region(
    region: &ManagedVectorCommitRegion,
    index: u32,
    length: u64,
    allocation: CheckedVectorAllocation,
    layout: &VectorElementLayout,
    plan: &VectorElementOwnershipPlan,
    prior: InitializedPrefixId,
    published: InitializedPrefixId,
) -> Result<(), ManagedVectorCommitRegionError> {
    if region.steps.len() != layout.components.len() + 1 {
        return Err(ManagedVectorCommitRegionError::ComponentStoreShapeMismatch);
    }
    let addresses = checked_vector_element_address(u64::from(index), length, layout, allocation)
        .map_err(|_| ManagedVectorCommitRegionError::ComponentStoreContractMismatch)?;
    for (component_index, (step, component)) in region
        .steps
        .iter()
        .take(layout.components.len())
        .zip(layout.components.iter())
        .enumerate()
    {
        let ManagedVectorCommitStep::Store(store) = step else {
            return Err(ManagedVectorCommitRegionError::ComponentStoreShapeMismatch);
        };
        let managed = plan
            .managed_components
            .iter()
            .any(|candidate| candidate.semantic_path.as_ref() == component.path.as_slice());
        if store.semantic_path.as_ref() != component.path.as_slice()
            || store.destination_offset != addresses.component_offsets[component_index]
            || store.machine_type != component.ty
            || store.proven_alignment != component.alignment
            || store.managed != managed
        {
            return Err(ManagedVectorCommitRegionError::ComponentStoreContractMismatch);
        }
    }
    match region.steps.last() {
        Some(ManagedVectorCommitStep::PublishInitializedPrefix {
            prior: actual_prior,
            published: actual_published,
        }) if *actual_prior == prior && *actual_published == published => Ok(()),
        _ => Err(ManagedVectorCommitRegionError::PrefixPublicationShapeMismatch),
    }
}

pub const PUBLISHED_VECTOR_DROP_DESCRIPTOR_SCHEMA_VERSION: u32 = 1;
pub const PUBLISHED_VECTOR_DESTRUCTION_PROTOCOL_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StablePublishedVectorDropDescriptorFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PublishedVectorDropGlueIdentity(pub StableCandidateFingerprint);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishedVectorManagedComponentDescriptor {
    pub canonical_ordinal: u16,
    pub semantic_path: Box<[u16]>,
    pub physical_offset: u32,
    pub machine_type: LirType,
    pub component_size: u32,
    pub required_alignment: u32,
    pub ownership_class: OwnershipClass,
    pub drop_operation: ManagedElementDropOperationIdentity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishedVectorDropDescriptor {
    pub vector_layout_identity: StableCandidateFingerprint,
    pub element_layout_fingerprint: StableVectorElementLayoutFingerprint,
    pub ownership_plan_fingerprint: StableVectorElementOwnershipPlanFingerprint,
    pub element_drop_glue_identity: VectorElementDropGlueIdentity,
    pub drop_glue_identity: PublishedVectorDropGlueIdentity,
    pub header_size: u64,
    pub payload_offset: u64,
    pub payload_alignment: u64,
    pub element_stride: u32,
    pub element_count: u32,
    pub managed_components: Box<[PublishedVectorManagedComponentDescriptor]>,
    pub allocation_size: u64,
    pub allocation_alignment: u64,
    pub canonical_encoding: Box<[u8]>,
    pub stable_fingerprint: StablePublishedVectorDropDescriptorFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PublishedVectorDropDescriptorError {
    #[error("the source vector is not a complete published managed vector")]
    PublishedVectorDescriptorMismatch,
    #[error("the descriptor element count differs from the published vector length")]
    PublishedVectorLengthMismatch,
    #[error("published-vector address arithmetic overflowed")]
    PublishedVectorAddressOverflow,
    #[error("a managed component lies outside its element or allocation")]
    PublishedVectorComponentOutOfBounds,
    #[error("a managed component is not an exact target EnvironmentRef")]
    PublishedVectorComponentTypeMismatch,
    #[error("a managed component does not satisfy its classifier alignment proof")]
    PublishedVectorComponentAlignmentMismatch,
    #[error("the published drop identity disagrees with the ownership plan")]
    PublishedVectorDropIdentityMismatch,
    #[error("a published-vector descriptor fingerprint matched unequal canonical bytes")]
    StableHashCollision,
}

#[derive(Default)]
pub struct PublishedVectorDropDescriptorCache {
    published:
        HashMap<StablePublishedVectorDropDescriptorFingerprint, Arc<PublishedVectorDropDescriptor>>,
}

impl PublishedVectorDropDescriptorCache {
    pub fn intern(
        &mut self,
        descriptor: PublishedVectorDropDescriptor,
    ) -> Result<Arc<PublishedVectorDropDescriptor>, PublishedVectorDropDescriptorError> {
        if let Some(existing) = self.published.get(&descriptor.stable_fingerprint) {
            if existing.canonical_encoding != descriptor.canonical_encoding {
                return Err(PublishedVectorDropDescriptorError::StableHashCollision);
            }
            return Ok(Arc::clone(existing));
        }
        let fingerprint = descriptor.stable_fingerprint;
        let descriptor = Arc::new(descriptor);
        self.published.insert(fingerprint, Arc::clone(&descriptor));
        Ok(descriptor)
    }
}

/// Implements `impl:COLL-VECTOR-PUBLISHED-DROP-DESCRIPTOR`.
/// Validates `impl:COLL-VECTOR-PUBLISHED-DROP-DESCRIPTOR-VALIDATOR`.
pub fn derive_published_vector_drop_descriptor(
    construction: &ManagedVectorConstruction,
    layout: &VectorElementLayout,
    plan: &VectorElementOwnershipPlan,
    target: &TargetDataLayout,
) -> Result<PublishedVectorDropDescriptor, PublishedVectorDropDescriptorError> {
    if construction.state() != HeapTraversalDestinationState::Published
        || construction.layout != layout.stable_fingerprint
        || construction.ownership_plan != plan.stable_fingerprint
        || construction.initialized_prefix() != construction.length
        || construction.vector_owned.len() != construction.length as usize
        || layout.ownership
            != (VectorElementOwnershipProfile::ManagedDirect {
                managed_component_count: 1,
            })
    {
        return Err(PublishedVectorDropDescriptorError::PublishedVectorDescriptorMismatch);
    }
    let expected_allocation =
        checked_vector_allocation(u64::from(construction.length), layout, target)
            .map_err(|_| PublishedVectorDropDescriptorError::PublishedVectorDescriptorMismatch)?;
    if expected_allocation != construction.allocation {
        return Err(PublishedVectorDropDescriptorError::PublishedVectorDescriptorMismatch);
    }

    let mut components = Vec::with_capacity(plan.managed_components.len());
    for (ordinal, component) in plan.managed_components.iter().enumerate() {
        if component.machine_type != LirType::EnvironmentRef
            || component.component_size != target.pointer_size
            || component.required_alignment != target.pointer_alignment
            || component.ownership_class != OwnershipClass::Managed
        {
            return Err(PublishedVectorDropDescriptorError::PublishedVectorComponentTypeMismatch);
        }
        if layout.alignment < component.required_alignment
            || component.physical_offset % component.required_alignment != 0
            || layout.stride % component.required_alignment != 0
        {
            return Err(
                PublishedVectorDropDescriptorError::PublishedVectorComponentAlignmentMismatch,
            );
        }
        let component_end = component
            .physical_offset
            .checked_add(component.component_size)
            .ok_or(PublishedVectorDropDescriptorError::PublishedVectorAddressOverflow)?;
        if component_end > layout.size {
            return Err(PublishedVectorDropDescriptorError::PublishedVectorComponentOutOfBounds);
        }
        components.push(PublishedVectorManagedComponentDescriptor {
            canonical_ordinal: u16::try_from(ordinal).map_err(|_| {
                PublishedVectorDropDescriptorError::PublishedVectorDescriptorMismatch
            })?,
            semantic_path: component.semantic_path.clone(),
            physical_offset: component.physical_offset,
            machine_type: component.machine_type,
            component_size: component.component_size,
            required_alignment: component.required_alignment,
            ownership_class: component.ownership_class,
            drop_operation: component.drop_operation,
        });
    }
    if components.is_empty()
        || components.iter().any(|component| {
            layout.components.iter().any(|candidate| {
                candidate.ty == LirType::FunctionRef
                    && candidate.path.as_slice() == component.semantic_path.as_ref()
            })
        })
    {
        return Err(PublishedVectorDropDescriptorError::PublishedVectorDescriptorMismatch);
    }

    let drop_glue_identity = fingerprint_published_vector_drop_glue(layout, plan, &components);
    let vector_layout_identity = fingerprint_vector_layout_identity(
        layout.stable_fingerprint,
        construction.allocation,
        construction.length,
    );
    let canonical_encoding = encode_published_vector_drop_descriptor(
        vector_layout_identity,
        layout,
        plan,
        drop_glue_identity,
        construction.allocation,
        construction.length,
        &components,
    );
    let stable_fingerprint = StablePublishedVectorDropDescriptorFingerprint(fingerprint_bytes(
        "loom.vector.published-drop-descriptor.v1",
        &canonical_encoding,
    ));
    let descriptor = PublishedVectorDropDescriptor {
        vector_layout_identity,
        element_layout_fingerprint: layout.stable_fingerprint,
        ownership_plan_fingerprint: plan.stable_fingerprint,
        element_drop_glue_identity: plan.drop_glue,
        drop_glue_identity,
        header_size: VECTOR_RUNTIME_HEADER_BYTES,
        payload_offset: construction.allocation.payload_offset,
        payload_alignment: construction.allocation.allocation_alignment,
        element_stride: layout.stride,
        element_count: construction.length,
        managed_components: components.into_boxed_slice(),
        allocation_size: construction.allocation.allocation_bytes,
        allocation_alignment: construction.allocation.allocation_alignment,
        canonical_encoding,
        stable_fingerprint,
    };
    validate_published_vector_drop_descriptor(&descriptor, layout, plan, target)?;
    Ok(descriptor)
}

fn fingerprint_published_vector_drop_glue(
    layout: &VectorElementLayout,
    plan: &VectorElementOwnershipPlan,
    components: &[PublishedVectorManagedComponentDescriptor],
) -> PublishedVectorDropGlueIdentity {
    let mut bytes = Vec::new();
    push_u32(&mut bytes, PUBLISHED_VECTOR_DESTRUCTION_PROTOCOL_VERSION);
    push_fingerprint(&mut bytes, layout.stable_fingerprint.0);
    push_fingerprint(&mut bytes, plan.stable_fingerprint.0);
    push_fingerprint(&mut bytes, plan.drop_glue.0);
    bytes.push(0); // ascending element order
    bytes.push(0); // canonical managed-component order
    push_u64(&mut bytes, components.len() as u64);
    for component in components {
        encode_published_managed_component(&mut bytes, component);
    }
    PublishedVectorDropGlueIdentity(fingerprint_bytes(
        "loom.vector.published-drop-glue.v1",
        &bytes,
    ))
}

fn fingerprint_vector_layout_identity(
    layout: StableVectorElementLayoutFingerprint,
    allocation: CheckedVectorAllocation,
    length: u32,
) -> StableCandidateFingerprint {
    let mut bytes = Vec::new();
    push_fingerprint(&mut bytes, layout.0);
    push_u32(&mut bytes, length);
    push_u64(&mut bytes, allocation.payload_offset);
    push_u64(&mut bytes, allocation.allocation_alignment);
    push_u64(&mut bytes, allocation.allocation_bytes);
    fingerprint_bytes("loom.vector.published-layout.v1", &bytes)
}

fn encode_published_vector_drop_descriptor(
    vector_layout_identity: StableCandidateFingerprint,
    layout: &VectorElementLayout,
    plan: &VectorElementOwnershipPlan,
    drop_glue: PublishedVectorDropGlueIdentity,
    allocation: CheckedVectorAllocation,
    length: u32,
    components: &[PublishedVectorManagedComponentDescriptor],
) -> Box<[u8]> {
    let mut bytes = Vec::new();
    push_u32(&mut bytes, PUBLISHED_VECTOR_DROP_DESCRIPTOR_SCHEMA_VERSION);
    push_fingerprint(&mut bytes, vector_layout_identity);
    push_fingerprint(&mut bytes, layout.stable_fingerprint.0);
    push_fingerprint(&mut bytes, plan.stable_fingerprint.0);
    push_fingerprint(&mut bytes, plan.drop_glue.0);
    push_fingerprint(&mut bytes, drop_glue.0);
    push_u64(&mut bytes, VECTOR_RUNTIME_HEADER_BYTES);
    push_u64(&mut bytes, allocation.payload_offset);
    push_u64(&mut bytes, allocation.allocation_alignment);
    push_u32(&mut bytes, layout.stride);
    push_u32(&mut bytes, length);
    push_u64(&mut bytes, components.len() as u64);
    for component in components {
        encode_published_managed_component(&mut bytes, component);
    }
    push_u64(&mut bytes, allocation.allocation_bytes);
    push_u64(&mut bytes, allocation.allocation_alignment);
    bytes.into_boxed_slice()
}

fn encode_published_managed_component(
    bytes: &mut Vec<u8>,
    component: &PublishedVectorManagedComponentDescriptor,
) {
    bytes.extend_from_slice(&component.canonical_ordinal.to_le_bytes());
    push_u64(bytes, component.semantic_path.len() as u64);
    for ordinal in &component.semantic_path {
        bytes.extend_from_slice(&ordinal.to_le_bytes());
    }
    push_u32(bytes, component.physical_offset);
    bytes.push(lir_type_tag(component.machine_type));
    push_u32(bytes, component.component_size);
    push_u32(bytes, component.required_alignment);
    bytes.push(match component.ownership_class {
        OwnershipClass::Trivial => 0,
        OwnershipClass::Managed => 1,
        OwnershipClass::BorrowableReference => 2,
    });
    bytes.push(match component.drop_operation {
        ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1 => 0,
    });
}

pub fn validate_published_vector_drop_descriptor(
    descriptor: &PublishedVectorDropDescriptor,
    layout: &VectorElementLayout,
    plan: &VectorElementOwnershipPlan,
    target: &TargetDataLayout,
) -> Result<(), PublishedVectorDropDescriptorError> {
    let expected_allocation =
        checked_vector_allocation(u64::from(descriptor.element_count), layout, target)
            .map_err(|_| PublishedVectorDropDescriptorError::PublishedVectorDescriptorMismatch)?;
    if descriptor.header_size != VECTOR_RUNTIME_HEADER_BYTES
        || descriptor.element_layout_fingerprint != layout.stable_fingerprint
        || descriptor.ownership_plan_fingerprint != plan.stable_fingerprint
        || descriptor.element_drop_glue_identity != plan.drop_glue
        || descriptor.element_stride != layout.stride
        || descriptor.payload_offset != expected_allocation.payload_offset
        || descriptor.payload_alignment != descriptor.allocation_alignment
        || descriptor.allocation_alignment != expected_allocation.allocation_alignment
        || descriptor.allocation_size != expected_allocation.allocation_bytes
        || descriptor.payload_offset % descriptor.payload_alignment != 0
    {
        return Err(PublishedVectorDropDescriptorError::PublishedVectorDescriptorMismatch);
    }
    let expected_vector_layout = fingerprint_vector_layout_identity(
        layout.stable_fingerprint,
        expected_allocation,
        descriptor.element_count,
    );
    if descriptor.vector_layout_identity != expected_vector_layout {
        return Err(PublishedVectorDropDescriptorError::PublishedVectorDescriptorMismatch);
    }
    if descriptor.managed_components.len() != plan.managed_components.len() {
        return Err(PublishedVectorDropDescriptorError::PublishedVectorDescriptorMismatch);
    }
    for (ordinal, (actual, expected)) in descriptor
        .managed_components
        .iter()
        .zip(plan.managed_components.iter())
        .enumerate()
    {
        if actual.canonical_ordinal as usize != ordinal
            || actual.semantic_path != expected.semantic_path
            || actual.physical_offset != expected.physical_offset
            || actual.machine_type != expected.machine_type
            || actual.component_size != expected.component_size
            || actual.required_alignment != expected.required_alignment
            || actual.ownership_class != expected.ownership_class
            || actual.drop_operation != expected.drop_operation
        {
            return Err(PublishedVectorDropDescriptorError::PublishedVectorDescriptorMismatch);
        }
        if actual.machine_type != LirType::EnvironmentRef
            || actual.component_size != target.pointer_size
            || actual.required_alignment != target.pointer_alignment
        {
            return Err(PublishedVectorDropDescriptorError::PublishedVectorComponentTypeMismatch);
        }
        if descriptor.payload_alignment < u64::from(actual.required_alignment)
            || actual.physical_offset % actual.required_alignment != 0
            || descriptor.element_stride % actual.required_alignment != 0
        {
            return Err(
                PublishedVectorDropDescriptorError::PublishedVectorComponentAlignmentMismatch,
            );
        }
    }
    preflight_published_vector_drop_address_domain(descriptor)?;
    let expected_drop =
        fingerprint_published_vector_drop_glue(layout, plan, &descriptor.managed_components);
    if descriptor.drop_glue_identity != expected_drop {
        return Err(PublishedVectorDropDescriptorError::PublishedVectorDropIdentityMismatch);
    }
    let canonical = encode_published_vector_drop_descriptor(
        descriptor.vector_layout_identity,
        layout,
        plan,
        descriptor.drop_glue_identity,
        CheckedVectorAllocation {
            payload_offset: descriptor.payload_offset,
            payload_bytes: u64::from(descriptor.element_count)
                .checked_mul(u64::from(descriptor.element_stride))
                .ok_or(PublishedVectorDropDescriptorError::PublishedVectorAddressOverflow)?,
            allocation_alignment: descriptor.allocation_alignment,
            allocation_bytes: descriptor.allocation_size,
            maximum_bytes: descriptor.allocation_size,
        },
        descriptor.element_count,
        &descriptor.managed_components,
    );
    if canonical != descriptor.canonical_encoding {
        return Err(PublishedVectorDropDescriptorError::PublishedVectorDescriptorMismatch);
    }
    let expected_fingerprint = StablePublishedVectorDropDescriptorFingerprint(fingerprint_bytes(
        "loom.vector.published-drop-descriptor.v1",
        &canonical,
    ));
    if descriptor.stable_fingerprint != expected_fingerprint {
        return Err(PublishedVectorDropDescriptorError::PublishedVectorDescriptorMismatch);
    }
    Ok(())
}

pub fn preflight_published_vector_drop_address_domain(
    descriptor: &PublishedVectorDropDescriptor,
) -> Result<(), PublishedVectorDropDescriptorError> {
    if descriptor.element_count == 0 {
        if descriptor.payload_offset > descriptor.allocation_size {
            return Err(PublishedVectorDropDescriptorError::PublishedVectorComponentOutOfBounds);
        }
        return Ok(());
    }
    let last_delta = u64::from(descriptor.element_count - 1)
        .checked_mul(u64::from(descriptor.element_stride))
        .ok_or(PublishedVectorDropDescriptorError::PublishedVectorAddressOverflow)?;
    let last_base = descriptor
        .payload_offset
        .checked_add(last_delta)
        .ok_or(PublishedVectorDropDescriptorError::PublishedVectorAddressOverflow)?;
    for component in &descriptor.managed_components {
        let component_address = last_base
            .checked_add(u64::from(component.physical_offset))
            .ok_or(PublishedVectorDropDescriptorError::PublishedVectorAddressOverflow)?;
        let component_end = component_address
            .checked_add(u64::from(component.component_size))
            .ok_or(PublishedVectorDropDescriptorError::PublishedVectorAddressOverflow)?;
        if component_end > descriptor.allocation_size {
            return Err(PublishedVectorDropDescriptorError::PublishedVectorComponentOutOfBounds);
        }
    }
    Ok(())
}

pub const BORROWED_VECTOR_ELEMENT_PROJECTION_SCHEMA_VERSION: u32 = 1;
pub const BORROWED_VECTOR_ELEMENT_PROTOCOL_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableBorrowedVectorElementProjectionPlanFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BorrowedVectorComponentPlan {
    pub semantic_path: Box<[u16]>,
    pub physical_offset: u32,
    pub machine_type: LirType,
    pub component_size: u32,
    pub required_alignment: u32,
    pub ownership_class: OwnershipClass,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BorrowedVectorElementProjectionPlan {
    pub vector_layout_identity: StableCandidateFingerprint,
    pub element_layout_fingerprint: StableVectorElementLayoutFingerprint,
    pub ownership_plan_fingerprint: StableVectorElementOwnershipPlanFingerprint,
    pub function_ref_component: BorrowedVectorComponentPlan,
    pub environment_ref_component: BorrowedVectorComponentPlan,
    pub canonical_encoding: Box<[u8]>,
    pub stable_fingerprint: StableBorrowedVectorElementProjectionPlanFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManagedVectorBorrowEvent {
    LoadComponent {
        element_index: u32,
        semantic_path: Box<[u16]>,
        address_offset: u64,
        machine_type: LirType,
        load_size: u32,
        proven_alignment: u32,
    },
    BorrowStart {
        element_index: u32,
        component_path: Box<[u16]>,
        root: BorrowRoot,
        region: BorrowRegionId,
        borrowed_atom: OwnershipAtomId,
    },
    BorrowUse {
        borrowed_atom: OwnershipAtomId,
    },
    BorrowEnd {
        borrowed_atom: OwnershipAtomId,
        region: BorrowRegionId,
    },
    RetainPromotedEnvironment {
        source_borrowed_atom: OwnershipAtomId,
        destination_owned_atom: OwnershipAtomId,
        operation: ManagedElementRetainOperationIdentity,
    },
    ReleasePromotedEnvironment {
        owned_atom: OwnershipAtomId,
        operation: ManagedElementDropOperationIdentity,
    },
}

/// Only `borrow_callable_element` constructs a projection. Its fields are
/// read-only so a holder cannot retarget it at another vector's borrow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BorrowedVectorElementProjection {
    vector_owner: OwnershipAtomId,
    vector_layout_identity: StableCandidateFingerprint,
    element_layout_fingerprint: StableVectorElementLayoutFingerprint,
    ownership_plan_fingerprint: StableVectorElementOwnershipPlanFingerprint,
    projection_plan_fingerprint: StableBorrowedVectorElementProjectionPlanFingerprint,
    element_index: u32,
    function_ref_component: BorrowedVectorComponentPlan,
    environment_ref_component: BorrowedVectorComponentPlan,
    function_ref_bits: u64,
    environment_ref_bits: u64,
    borrow_root: BorrowRoot,
    borrow_region: BorrowRegionId,
    borrowed_environment_atom: OwnershipAtomId,
}

impl BorrowedVectorElementProjection {
    pub fn vector_owner(&self) -> OwnershipAtomId {
        self.vector_owner
    }

    pub fn vector_layout_identity(&self) -> &StableCandidateFingerprint {
        &self.vector_layout_identity
    }

    pub fn element_layout_fingerprint(&self) -> &StableVectorElementLayoutFingerprint {
        &self.element_layout_fingerprint
    }

    pub fn ownership_plan_fingerprint(&self) -> &StableVectorElementOwnershipPlanFingerprint {
        &self.ownership_plan_fingerprint
    }

    pub fn projection_plan_fingerprint(
        &self,
    ) -> &StableBorrowedVectorElementProjectionPlanFingerprint {
        &self.projection_plan_fingerprint
    }

    pub fn element_index(&self) -> u32 {
        self.element_index
    }

    pub fn function_ref_component(&self) -> &BorrowedVectorComponentPlan {
        &self.function_ref_component
    }

    pub fn environment_ref_component(&self) -> &BorrowedVectorComponentPlan {
        &self.environment_ref_component
    }

    pub fn function_ref_bits(&self) -> u64 {
        self.function_ref_bits
    }

    pub fn environment_ref_bits(&self) -> u64 {
        self.environment_ref_bits
    }

    pub fn borrow_root(&self) -> BorrowRoot {
        self.borrow_root
    }

    pub fn borrow_region(&self) -> BorrowRegionId {
        self.borrow_region
    }

    pub fn borrowed_environment_atom(&self) -> OwnershipAtomId {
        self.borrowed_environment_atom
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ManagedVectorGetError {
    #[error("managed VectorGet requires a published vector with no prepared destructive action")]
    VectorGetWrongVectorState,
    #[error("managed VectorGet index is outside the published vector length")]
    VectorGetOutOfBounds,
    #[error("the published vector drop descriptor is invalid")]
    VectorGetDescriptorMismatch,
    #[error("the requested element layout does not match the published vector")]
    VectorGetElementLayoutMismatch,
    #[error("the requested ownership plan does not match the published vector")]
    VectorGetOwnershipPlanMismatch,
    #[error(
        "the callable representation does not contain one exact function and environment component"
    )]
    VectorGetMissingCallableComponent,
    #[error("a callable component has the wrong machine type or ownership class")]
    VectorGetComponentTypeMismatch,
    #[error("a callable component lacks exact classifier alignment")]
    VectorGetComponentAlignmentMismatch,
    #[error("the vector owner is dead or is not uniquely owned")]
    VectorGetDeadVectorOwner,
    #[error("the vector owner cleanup obligation is absent or inexact")]
    VectorGetOwnerCleanupMismatch,
    #[error("the element offset overflowed the target address domain")]
    VectorGetElementOffsetOverflow,
    #[error("the component offset overflowed the target address domain")]
    VectorGetComponentOffsetOverflow,
    #[error("the component lies outside the vector payload or allocation")]
    VectorGetComponentOutOfBounds,
    #[error("the component address is not representable by the selected target")]
    VectorGetAddressExceedsTargetWidth,
    #[error("the borrowed projection is stale, ended, or belongs to another vector")]
    StaleBorrowedVectorProjection,
    #[error(transparent)]
    Provenance(#[from] ProvenanceError),
}

fn encode_borrowed_vector_component(bytes: &mut Vec<u8>, component: &BorrowedVectorComponentPlan) {
    push_u64(bytes, component.semantic_path.len() as u64);
    for ordinal in &component.semantic_path {
        bytes.extend_from_slice(&ordinal.to_le_bytes());
    }
    push_u32(bytes, component.physical_offset);
    bytes.push(lir_type_tag(component.machine_type));
    push_u32(bytes, component.component_size);
    push_u32(bytes, component.required_alignment);
    bytes.push(match component.ownership_class {
        OwnershipClass::Trivial => 0,
        OwnershipClass::Managed => 1,
        OwnershipClass::BorrowableReference => 2,
    });
}

/// Implements `impl:COLL-VECTOR-BORROWED-PROJECTION-PLAN`.
/// Validates `impl:COLL-VECTOR-BORROWED-PROJECTION-PLAN-VALIDATOR`.
pub fn derive_borrowed_vector_element_projection_plan(
    descriptor: &PublishedVectorDropDescriptor,
    layout: &VectorElementLayout,
    ownership_plan: &VectorElementOwnershipPlan,
    representations: &RepresentationTable,
    target: &TargetDataLayout,
) -> Result<BorrowedVectorElementProjectionPlan, ManagedVectorGetError> {
    validate_published_vector_drop_descriptor(descriptor, layout, ownership_plan, target)
        .map_err(|_| ManagedVectorGetError::VectorGetDescriptorMismatch)?;
    if descriptor.element_layout_fingerprint != layout.stable_fingerprint {
        return Err(ManagedVectorGetError::VectorGetElementLayoutMismatch);
    }
    if descriptor.ownership_plan_fingerprint != ownership_plan.stable_fingerprint {
        return Err(ManagedVectorGetError::VectorGetOwnershipPlanMismatch);
    }

    let mut function = None;
    let mut environment = None;
    for component in &layout.components {
        let representation = representations
            .get(component.representation)
            .ok_or(ManagedVectorGetError::VectorGetMissingCallableComponent)?;
        let scalar = target
            .scalar(&component.ty)
            .map_err(|_| ManagedVectorGetError::VectorGetComponentTypeMismatch)?;
        if component.alignment != scalar.alignment
            || component.offset % component.alignment != 0
            || layout.stride % component.alignment != 0
        {
            return Err(ManagedVectorGetError::VectorGetComponentAlignmentMismatch);
        }
        let candidate = BorrowedVectorComponentPlan {
            semantic_path: component.path.iter().copied().collect(),
            physical_offset: component.offset,
            machine_type: component.ty,
            component_size: scalar.size,
            required_alignment: component.alignment,
            ownership_class: representation.ownership,
        };
        match component.ty {
            LirType::FunctionRef => {
                if representation.ownership != OwnershipClass::Trivial || function.is_some() {
                    return Err(ManagedVectorGetError::VectorGetComponentTypeMismatch);
                }
                function = Some(candidate);
            }
            LirType::EnvironmentRef => {
                if representation.ownership != OwnershipClass::Managed || environment.is_some() {
                    return Err(ManagedVectorGetError::VectorGetComponentTypeMismatch);
                }
                environment = Some(candidate);
            }
            _ => return Err(ManagedVectorGetError::VectorGetMissingCallableComponent),
        }
    }
    let function_ref_component =
        function.ok_or(ManagedVectorGetError::VectorGetMissingCallableComponent)?;
    let environment_ref_component =
        environment.ok_or(ManagedVectorGetError::VectorGetMissingCallableComponent)?;
    if layout.components.len() != 2
        || ownership_plan.managed_components.len() != 1
        || ownership_plan.managed_components[0].semantic_path
            != environment_ref_component.semantic_path
    {
        return Err(ManagedVectorGetError::VectorGetMissingCallableComponent);
    }

    let mut canonical = Vec::new();
    push_u32(
        &mut canonical,
        BORROWED_VECTOR_ELEMENT_PROJECTION_SCHEMA_VERSION,
    );
    push_u32(&mut canonical, BORROWED_VECTOR_ELEMENT_PROTOCOL_VERSION);
    push_fingerprint(&mut canonical, descriptor.vector_layout_identity);
    push_fingerprint(&mut canonical, layout.stable_fingerprint.0);
    push_fingerprint(&mut canonical, ownership_plan.stable_fingerprint.0);
    encode_borrowed_vector_component(&mut canonical, &function_ref_component);
    encode_borrowed_vector_component(&mut canonical, &environment_ref_component);
    let canonical_encoding = canonical.into_boxed_slice();
    let stable_fingerprint =
        StableBorrowedVectorElementProjectionPlanFingerprint(fingerprint_bytes(
            "loom.vector.borrowed-element-projection-plan.v1",
            &canonical_encoding,
        ));
    Ok(BorrowedVectorElementProjectionPlan {
        vector_layout_identity: descriptor.vector_layout_identity,
        element_layout_fingerprint: layout.stable_fingerprint,
        ownership_plan_fingerprint: ownership_plan.stable_fingerprint,
        function_ref_component,
        environment_ref_component,
        canonical_encoding,
        stable_fingerprint,
    })
}

fn checked_vector_get_component_address(
    descriptor: &PublishedVectorDropDescriptor,
    index: u32,
    component: &BorrowedVectorComponentPlan,
    target: &TargetDataLayout,
) -> Result<u64, ManagedVectorGetError> {
    if index >= descriptor.element_count {
        return Err(ManagedVectorGetError::VectorGetOutOfBounds);
    }
    let target_limit = maximum_safe_allocation_bytes(target)
        .map_err(|_| ManagedVectorGetError::VectorGetAddressExceedsTargetWidth)?;
    let element_delta = u64::from(index)
        .checked_mul(u64::from(descriptor.element_stride))
        .ok_or(ManagedVectorGetError::VectorGetElementOffsetOverflow)?;
    let component_delta = element_delta
        .checked_add(u64::from(component.physical_offset))
        .ok_or(ManagedVectorGetError::VectorGetComponentOffsetOverflow)?;
    let component_end = component_delta
        .checked_add(u64::from(component.component_size))
        .ok_or(ManagedVectorGetError::VectorGetComponentOffsetOverflow)?;
    let payload_size = u64::from(descriptor.element_count)
        .checked_mul(u64::from(descriptor.element_stride))
        .ok_or(ManagedVectorGetError::VectorGetElementOffsetOverflow)?;
    let absolute_end = descriptor
        .payload_offset
        .checked_add(component_end)
        .ok_or(ManagedVectorGetError::VectorGetComponentOffsetOverflow)?;
    if component_end > payload_size || absolute_end > descriptor.allocation_size {
        return Err(ManagedVectorGetError::VectorGetComponentOutOfBounds);
    }
    if element_delta > target_limit
        || component_delta > target_limit
        || component_end > target_limit
        || absolute_end > target_limit
    {
        return Err(ManagedVectorGetError::VectorGetAddressExceedsTargetWidth);
    }
    descriptor
        .payload_offset
        .checked_add(component_delta)
        .ok_or(ManagedVectorGetError::VectorGetComponentOffsetOverflow)
}

pub const BORROWED_CALLABLE_PROMOTION_SCHEMA_VERSION: u32 = 1;
pub const BORROWED_CALLABLE_PROMOTION_PROTOCOL_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ManagedElementRetainOperationIdentity {
    RetainEnvironmentV1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableBorrowedCallablePromotionPlanFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BorrowedCallablePromotionPlan {
    pub projection_plan_fingerprint: StableBorrowedVectorElementProjectionPlanFingerprint,
    pub retain_operation: ManagedElementRetainOperationIdentity,
    pub drop_operation: ManagedElementDropOperationIdentity,
    pub canonical_encoding: Box<[u8]>,
    pub stable_fingerprint: StableBorrowedCallablePromotionPlanFingerprint,
}

pub fn derive_borrowed_callable_promotion_plan(
    projection: &BorrowedVectorElementProjection,
) -> Result<BorrowedCallablePromotionPlan, BorrowedCallablePromotionError> {
    if projection.function_ref_component.machine_type != LirType::FunctionRef
        || projection.function_ref_component.ownership_class != OwnershipClass::Trivial
        || projection.environment_ref_component.machine_type != LirType::EnvironmentRef
        || projection.environment_ref_component.ownership_class != OwnershipClass::Managed
    {
        return Err(BorrowedCallablePromotionError::PromotionComponentMismatch);
    }
    let mut canonical = Vec::new();
    push_u32(&mut canonical, BORROWED_CALLABLE_PROMOTION_SCHEMA_VERSION);
    push_u32(&mut canonical, BORROWED_CALLABLE_PROMOTION_PROTOCOL_VERSION);
    push_fingerprint(&mut canonical, projection.projection_plan_fingerprint.0);
    canonical.push(0); // RetainEnvironmentV1
    canonical.push(0); // ReleaseOwnedEnvironmentV1
    encode_borrowed_vector_component(&mut canonical, &projection.function_ref_component);
    encode_borrowed_vector_component(&mut canonical, &projection.environment_ref_component);
    let canonical_encoding = canonical.into_boxed_slice();
    let stable_fingerprint = StableBorrowedCallablePromotionPlanFingerprint(fingerprint_bytes(
        "loom.vector.borrowed-callable-promotion-plan.v1",
        &canonical_encoding,
    ));
    Ok(BorrowedCallablePromotionPlan {
        projection_plan_fingerprint: projection.projection_plan_fingerprint,
        retain_operation: ManagedElementRetainOperationIdentity::RetainEnvironmentV1,
        drop_operation: ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1,
        canonical_encoding,
        stable_fingerprint,
    })
}

/// An independently owned promoted callable is linear. Copying the Rust
/// record would create two compiler handles for one release obligation.
///
/// ```compile_fail
/// use Loom::compiler::vector_element_ownership::PromotedBorrowedCallable;
/// fn duplicate(value: PromotedBorrowedCallable) {
///     let _copy = value.clone();
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct PromotedBorrowedCallable {
    pub function_ref_bits: u64,
    pub environment_ref_bits: u64,
    owned_environment_atom: OwnershipAtomId,
    pub promotion_plan_fingerprint: StableBorrowedCallablePromotionPlanFingerprint,
    pub source_element_index: u32,
    destination: RawTraversalDestinationId,
    released: bool,
    events: Vec<ManagedVectorBorrowEvent>,
}

impl PromotedBorrowedCallable {
    pub fn events(&self) -> &[ManagedVectorBorrowEvent] {
        &self.events
    }

    /// Read-only: `use_owned` and `release` act on this atom, so it is fixed
    /// by the promotion that created it.
    pub fn owned_environment_atom(&self) -> OwnershipAtomId {
        self.owned_environment_atom
    }

    pub fn use_owned(&self, frame: &OwnershipFrame) -> Result<(u64, u64), PromotedCallableError> {
        if self.released
            || !matches!(
                frame.state(self.owned_environment_atom),
                Ok(OwnershipAtomState::Owned { .. })
            )
        {
            return Err(PromotedCallableError::PromotedCallableNotOwned);
        }
        Ok((self.function_ref_bits, self.environment_ref_bits))
    }

    /// Implements `impl:COLL-VECTOR-PROMOTED-RELEASE`.
    /// Validates `impl:COLL-VECTOR-PROMOTED-RELEASE-VALIDATOR`.
    pub fn release(
        &mut self,
        provenance: &mut OwnershipProvenance,
        frame: &mut OwnershipFrame,
    ) -> Result<(), PromotedCallableError> {
        if self.released
            || !matches!(
                frame.state(self.owned_environment_atom),
                Ok(OwnershipAtomState::Owned { .. })
            )
        {
            return Err(PromotedCallableError::PromotedCallableNotOwned);
        }
        let cleanup_id = frame
            .active_cleanup
            .expand()
            .ok_or(PromotedCallableError::PromotedCleanupMismatch)?;
        let cleanup = provenance
            .cleanup_plans
            .entries
            .get(cleanup_id)
            .ok_or(PromotedCallableError::PromotedCleanupMismatch)?;
        if cleanup
            .actions
            .iter()
            .filter(|action| **action == CleanupAction::ReleaseAtom(self.owned_environment_atom))
            .count()
            != 1
        {
            return Err(PromotedCallableError::PromotedCleanupMismatch);
        }
        let remaining = cleanup
            .actions
            .iter()
            .copied()
            .filter(|action| *action != CleanupAction::ReleaseAtom(self.owned_environment_atom))
            .collect::<Vec<_>>();
        let replacement = provenance.cleanup_plans.intern(remaining);
        let mut success_frame = frame.clone();
        success_frame.consume(
            self.owned_environment_atom,
            OwnershipUseSite::PromotedVectorCallableRelease {
                destination: self.destination,
                element_index: self.source_element_index,
            },
        )?;
        success_frame.active_cleanup = Some(replacement).into();

        // Semantic success edge: Release, ownership consumption, and cleanup
        // removal become visible together.
        *frame = success_frame;
        self.events
            .push(ManagedVectorBorrowEvent::ReleasePromotedEnvironment {
                owned_atom: self.owned_environment_atom,
                operation: ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1,
            });
        self.released = true;
        Ok(())
    }
}

#[derive(Debug)]
pub struct PreparedBorrowedCallablePromotion {
    destination: RawTraversalDestinationId,
    vector_owner: OwnershipAtomId,
    vector_layout_identity: StableCandidateFingerprint,
    projection: BorrowedVectorElementProjection,
    expected_atom_count: usize,
    expected_token_count: usize,
    expected_region_count: usize,
    expected_cleanup: CleanupPlanId,
    input_provenance: OwnershipProvenance,
    input_frame: OwnershipFrame,
    success_provenance: OwnershipProvenance,
    success_frame: OwnershipFrame,
    promoted: PromotedBorrowedCallable,
}

/// A promotion token is linear and cannot be cloned or committed twice.
///
/// ```compile_fail
/// use Loom::compiler::vector_element_ownership::PreparedBorrowedCallablePromotion;
/// fn duplicate(token: PreparedBorrowedCallablePromotion) {
///     let _copy = token.clone();
/// }
/// ```
impl PreparedBorrowedCallablePromotion {
    pub fn abandon(self) {}
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum BorrowedCallablePromotionError {
    #[error("the borrowed callable projection is stale or no longer live")]
    StaleBorrowedProjection,
    #[error("the borrowed callable components do not match the promotion protocol")]
    PromotionComponentMismatch,
    #[error("the source borrow incorrectly carries an owned cleanup obligation")]
    BorrowedSourceHasCleanupObligation,
    #[error("the active cleanup plan cannot accept one exact promoted obligation")]
    PromotionCleanupMismatch,
    #[error("the prepared promotion token is stale")]
    StalePromotionToken,
    #[error("promotion did not create exactly one fresh owned atom and cleanup obligation")]
    PromotionPublicationMismatch,
    #[error(transparent)]
    VectorGet(#[from] ManagedVectorGetError),
    #[error(transparent)]
    Provenance(#[from] ProvenanceError),
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PromotedCallableError {
    #[error("the promoted callable environment is not independently owned")]
    PromotedCallableNotOwned,
    #[error("the promoted callable cleanup obligation is absent or duplicated")]
    PromotedCleanupMismatch,
    #[error(transparent)]
    Provenance(#[from] ProvenanceError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VectorBorrowFlowId(pub u16);

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct VectorBorrowFlowIdentity {
    pub root: u16,
    pub semantic_component_path: Box<[u16]>,
    pub element_layout_fingerprint: StableVectorElementLayoutFingerprint,
    pub ownership_plan_fingerprint: StableVectorElementOwnershipPlanFingerprint,
    pub lifetime_region: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VectorBorrowCfgAction {
    Nop,
    BorrowStart {
        borrow: VectorBorrowFlowId,
        identity: VectorBorrowFlowIdentity,
    },
    BorrowUse {
        borrow: VectorBorrowFlowId,
        identity: VectorBorrowFlowIdentity,
    },
    BorrowEnd {
        borrow: VectorBorrowFlowId,
    },
    DestroyRoot {
        root: u16,
    },
    ConsumeRoot {
        root: u16,
    },
    MutateRoot {
        root: u16,
    },
    FunctionExit,
    UnwindExit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VectorBorrowCfgNode {
    pub action: VectorBorrowCfgAction,
    pub successors: Box<[u16]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VectorBorrowCfg {
    pub entry: u16,
    pub nodes: Box<[VectorBorrowCfgNode]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum VectorBorrowFlowState {
    Live(VectorBorrowFlowIdentity),
    Ended(VectorBorrowFlowIdentity),
    MaybeLive(VectorBorrowFlowIdentity),
}

impl VectorBorrowFlowState {
    fn identity(&self) -> &VectorBorrowFlowIdentity {
        match self {
            Self::Live(identity) | Self::Ended(identity) | Self::MaybeLive(identity) => identity,
        }
    }

    fn may_be_live(&self) -> bool {
        matches!(self, Self::Live(_) | Self::MaybeLive(_))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum VectorBorrowCfgError {
    #[error("the borrow CFG entry or successor is outside the node table")]
    InvalidCfgEdge,
    #[error("a borrow is started twice or restarted after its region ended")]
    DuplicateBorrowStart,
    #[error("a borrowed value is not definitely live on every incoming path")]
    BorrowUseNotDefinitelyLive,
    #[error("a borrow end is reached when the borrow is not definitely live")]
    BorrowEndNotDefinitelyLive,
    #[error("CFG paths merge incompatible borrow roots, paths, layouts, plans, or regions")]
    IncompatibleBorrowMerge,
    #[error("a destructive root operation is reachable while an interior borrow may be live")]
    DestructiveRootWithLiveBorrow,
    #[error("a function or unwind exit is reachable while an interior borrow may be live")]
    ExitWithLiveBorrow,
}

type VectorBorrowFlowMap = BTreeMap<VectorBorrowFlowId, VectorBorrowFlowState>;

/// Implements `impl:COLL-VECTOR-BORROW-CFG-LIVENESS`.
/// Validates `impl:COLL-VECTOR-BORROW-CFG-LIVENESS-VALIDATOR`.
pub fn validate_vector_borrow_cfg(cfg: &VectorBorrowCfg) -> Result<(), VectorBorrowCfgError> {
    let entry = usize::from(cfg.entry);
    if entry >= cfg.nodes.len()
        || cfg
            .nodes
            .iter()
            .flat_map(|node| node.successors.iter())
            .any(|successor| usize::from(*successor) >= cfg.nodes.len())
    {
        return Err(VectorBorrowCfgError::InvalidCfgEdge);
    }
    let mut incoming = vec![None::<VectorBorrowFlowMap>; cfg.nodes.len()];
    incoming[entry] = Some(BTreeMap::new());
    let mut queue = VecDeque::from([entry]);
    while let Some(node_index) = queue.pop_front() {
        let mut state = incoming[node_index].clone().expect("queued node has state");
        apply_vector_borrow_cfg_action(&cfg.nodes[node_index].action, &mut state)?;
        if cfg.nodes[node_index].successors.is_empty()
            && state.values().any(VectorBorrowFlowState::may_be_live)
        {
            return Err(VectorBorrowCfgError::ExitWithLiveBorrow);
        }
        for successor in &cfg.nodes[node_index].successors {
            let successor = usize::from(*successor);
            let merged = match &incoming[successor] {
                None => state.clone(),
                Some(existing) => merge_vector_borrow_flow(existing, &state)?,
            };
            if incoming[successor].as_ref() != Some(&merged) {
                incoming[successor] = Some(merged);
                queue.push_back(successor);
            }
        }
    }
    Ok(())
}

fn apply_vector_borrow_cfg_action(
    action: &VectorBorrowCfgAction,
    state: &mut VectorBorrowFlowMap,
) -> Result<(), VectorBorrowCfgError> {
    match action {
        VectorBorrowCfgAction::Nop => {}
        VectorBorrowCfgAction::BorrowStart { borrow, identity } => {
            if state.contains_key(borrow) {
                return Err(VectorBorrowCfgError::DuplicateBorrowStart);
            }
            state.insert(*borrow, VectorBorrowFlowState::Live(identity.clone()));
        }
        VectorBorrowCfgAction::BorrowUse { borrow, identity } => {
            if !matches!(
                state.get(borrow),
                Some(VectorBorrowFlowState::Live(actual)) if actual == identity
            ) {
                return Err(VectorBorrowCfgError::BorrowUseNotDefinitelyLive);
            }
        }
        VectorBorrowCfgAction::BorrowEnd { borrow } => {
            let Some(VectorBorrowFlowState::Live(identity)) = state.get(borrow).cloned() else {
                return Err(VectorBorrowCfgError::BorrowEndNotDefinitelyLive);
            };
            state.insert(*borrow, VectorBorrowFlowState::Ended(identity));
        }
        VectorBorrowCfgAction::DestroyRoot { root }
        | VectorBorrowCfgAction::ConsumeRoot { root }
        | VectorBorrowCfgAction::MutateRoot { root } => {
            if state
                .values()
                .any(|borrow| borrow.identity().root == *root && borrow.may_be_live())
            {
                return Err(VectorBorrowCfgError::DestructiveRootWithLiveBorrow);
            }
        }
        VectorBorrowCfgAction::FunctionExit | VectorBorrowCfgAction::UnwindExit => {
            if state.values().any(VectorBorrowFlowState::may_be_live) {
                return Err(VectorBorrowCfgError::ExitWithLiveBorrow);
            }
        }
    }
    Ok(())
}

fn merge_vector_borrow_flow(
    left: &VectorBorrowFlowMap,
    right: &VectorBorrowFlowMap,
) -> Result<VectorBorrowFlowMap, VectorBorrowCfgError> {
    let mut merged = BTreeMap::new();
    for borrow in left.keys().chain(right.keys()) {
        if merged.contains_key(borrow) {
            continue;
        }
        let combined = match (left.get(borrow), right.get(borrow)) {
            (Some(left), Some(right)) => {
                if left.identity() != right.identity() {
                    return Err(VectorBorrowCfgError::IncompatibleBorrowMerge);
                }
                let identity = left.identity().clone();
                match (left, right) {
                    (VectorBorrowFlowState::Live(_), VectorBorrowFlowState::Live(_)) => {
                        VectorBorrowFlowState::Live(identity)
                    }
                    (VectorBorrowFlowState::Ended(_), VectorBorrowFlowState::Ended(_)) => {
                        VectorBorrowFlowState::Ended(identity)
                    }
                    _ => VectorBorrowFlowState::MaybeLive(identity),
                }
            }
            (Some(VectorBorrowFlowState::Ended(identity)), None)
            | (None, Some(VectorBorrowFlowState::Ended(identity))) => {
                VectorBorrowFlowState::Ended(identity.clone())
            }
            (Some(state), None) | (None, Some(state)) => {
                VectorBorrowFlowState::MaybeLive(state.identity().clone())
            }
            (None, None) => unreachable!(),
        };
        merged.insert(*borrow, combined);
    }
    Ok(merged)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrepareVectorElementCommit {
    pub destination: RawTraversalDestinationId,
    pub expected_index: u32,
    pub source_bundle: ValueBundleId,
    pub source_atoms: Box<[OwnershipAtomId]>,
    pub source_layout: StableVectorElementLayoutFingerprint,
}

/// A linear proof that all fallible work preceding an element commit passed.
///
/// The type deliberately does not implement `Clone`. Both terminal methods
/// consume it, so ordinary Rust code can commit or abandon the token once.
///
/// ```compile_fail
/// use Loom::compiler::vector_element_ownership::PreparedVectorElementCommit;
/// fn duplicate(token: PreparedVectorElementCommit) {
///     let _duplicate = token.clone();
/// }
/// ```
///
/// ```compile_fail
/// use Loom::compiler::vector_element_ownership::PreparedVectorElementCommit;
/// fn commit_twice(token: PreparedVectorElementCommit) {
///     let _first = token.commit();
///     let _second = token.commit();
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct PreparedVectorElementCommit {
    request: PrepareVectorElementCommit,
    prior_prefix: InitializedPrefixId,
    published_prefix: InitializedPrefixId,
    ownership_plan: StableVectorElementOwnershipPlanFingerprint,
    region: ManagedVectorCommitRegion,
}

/// The success-edge record of one prepared commit. Only
/// `PreparedVectorElementCommit::commit` constructs it, and its fields are
/// read-only, so the record stays readable for later legalization without
/// letting a caller retarget the proven source binding.
#[derive(Debug, PartialEq, Eq)]
pub struct CommitVectorElement {
    destination: RawTraversalDestinationId,
    index: u32,
    source_bundle: ValueBundleId,
    source_atoms: Box<[OwnershipAtomId]>,
    ownership_plan: StableVectorElementOwnershipPlanFingerprint,
    prior_initialized_prefix: InitializedPrefixId,
    published_initialized_prefix: InitializedPrefixId,
    region: ManagedVectorCommitRegion,
}

impl CommitVectorElement {
    pub fn destination(&self) -> RawTraversalDestinationId {
        self.destination
    }

    pub fn index(&self) -> u32 {
        self.index
    }

    pub fn source_bundle(&self) -> ValueBundleId {
        self.source_bundle
    }

    pub fn source_atoms(&self) -> &[OwnershipAtomId] {
        &self.source_atoms
    }

    pub fn ownership_plan(&self) -> &StableVectorElementOwnershipPlanFingerprint {
        &self.ownership_plan
    }

    pub fn prior_initialized_prefix(&self) -> InitializedPrefixId {
        self.prior_initialized_prefix
    }

    pub fn published_initialized_prefix(&self) -> InitializedPrefixId {
        self.published_initialized_prefix
    }

    pub fn region(&self) -> &ManagedVectorCommitRegion {
        &self.region
    }
}

impl PreparedVectorElementCommit {
    /// Forms the one semantic success edge. V2.3A records the operation but
    /// deliberately does not legalize it into stores or ownership mutation.
    pub fn commit(self) -> CommitVectorElement {
        CommitVectorElement {
            destination: self.request.destination,
            index: self.request.expected_index,
            source_bundle: self.request.source_bundle,
            source_atoms: self.request.source_atoms,
            ownership_plan: self.ownership_plan,
            prior_initialized_prefix: self.prior_prefix,
            published_initialized_prefix: self.published_prefix,
            region: self.region,
        }
    }

    pub fn abandon(self) {}
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PrepareVectorElementCommitError {
    #[error("the request and ownership plan name different element layouts")]
    LayoutMismatch,
    #[error("the vector construction capability is not raw/initializing")]
    ConstructionCapabilityInactive,
    #[error("the request names a different raw vector destination")]
    DestinationMismatch,
    #[error("the requested element is not exactly the current initialized prefix")]
    PrefixMismatch,
    #[error("the requested vector element is outside the construction capacity")]
    DestinationOutOfBounds,
    #[error("the source value bundle is absent or has the wrong representation")]
    SourceRepresentationMismatch,
    #[error("the source does not provide exactly the planned managed ownership atoms")]
    SourceOwnershipShapeMismatch,
    #[error("a source ownership atom is not active Owned state")]
    SourceAtomNotOwned,
    #[error("a source ownership atom has no active cleanup obligation")]
    SourceCleanupObligationInactive,
    #[error("the checked destination component address is not naturally aligned")]
    DestinationComponentMisaligned,
    #[error("the published initialized prefix overflows")]
    PrefixOverflow,
    #[error("checked vector element address validation failed")]
    InvalidDestinationAddress,
}

/// Implements `impl:COLL-VECTOR-ELEMENT-COMMIT-PREPARATION`.
/// Validates `impl:COLL-VECTOR-ELEMENT-COMMIT-PREPARATION-VALIDATOR`.
///
/// Preparation receives only shared ownership/provenance state. Consequently
/// every error leaves source ownership, cleanup, and prefix state unchanged.
#[allow(clippy::too_many_arguments)]
pub fn prepare_vector_element_commit(
    request: PrepareVectorElementCommit,
    construction_state: HeapTraversalDestinationState,
    length: u64,
    allocation: CheckedVectorAllocation,
    layout: &VectorElementLayout,
    plan: &VectorElementOwnershipPlan,
    provenance: &OwnershipProvenance,
    frame: &OwnershipFrame,
) -> Result<PreparedVectorElementCommit, PrepareVectorElementCommitError> {
    if request.source_layout != layout.stable_fingerprint
        || plan.element_layout_fingerprint != layout.stable_fingerprint
    {
        return Err(PrepareVectorElementCommitError::LayoutMismatch);
    }
    let (destination, prefix, capacity) = match construction_state {
        HeapTraversalDestinationState::Raw {
            destination,
            capacity,
        } => (destination, 0, capacity),
        HeapTraversalDestinationState::Initializing {
            destination,
            initialized_prefix,
            capacity,
        } => (destination, initialized_prefix, capacity),
        HeapTraversalDestinationState::Published | HeapTraversalDestinationState::Destroyed => {
            return Err(PrepareVectorElementCommitError::ConstructionCapabilityInactive);
        }
    };
    if destination != request.destination {
        return Err(PrepareVectorElementCommitError::DestinationMismatch);
    }
    if request.expected_index != prefix {
        return Err(PrepareVectorElementCommitError::PrefixMismatch);
    }
    if prefix >= capacity || u64::from(prefix) >= length {
        return Err(PrepareVectorElementCommitError::DestinationOutOfBounds);
    }
    // Strict prefix initialization is the unowned-slot proof: the only legal
    // destination is exactly the first slot not present in the prefix. No
    // caller-supplied boolean is trusted as a second ownership authority.
    let bundle = provenance
        .bundles
        .get(request.source_bundle)
        .ok_or(PrepareVectorElementCommitError::SourceRepresentationMismatch)?;
    if bundle.representation != layout.representation {
        return Err(PrepareVectorElementCommitError::SourceRepresentationMismatch);
    }
    if request.source_atoms.len() != plan.managed_components.len()
        || request.source_atoms.iter().any(|atom| {
            bundle.ownership_atom.expand() != Some(*atom)
                && !bundle
                    .field_atoms
                    .iter()
                    .any(|field_atom| field_atom.expand() == Some(*atom))
        })
    {
        return Err(PrepareVectorElementCommitError::SourceOwnershipShapeMismatch);
    }
    let cleanup = frame
        .active_cleanup
        .expand()
        .and_then(|cleanup| provenance.cleanup_plans.entries.get(cleanup))
        .ok_or(PrepareVectorElementCommitError::SourceCleanupObligationInactive)?;
    for atom in &request.source_atoms {
        if !matches!(frame.state(*atom), Ok(OwnershipAtomState::Owned { .. })) {
            return Err(PrepareVectorElementCommitError::SourceAtomNotOwned);
        }
        if cleanup
            .actions
            .iter()
            .filter(|action| **action == CleanupAction::ReleaseAtom(*atom))
            .count()
            != 1
        {
            return Err(PrepareVectorElementCommitError::SourceCleanupObligationInactive);
        }
    }
    let addresses = checked_vector_element_address(
        u64::from(request.expected_index),
        length,
        layout,
        allocation,
    )
    .map_err(|_: VectorElementLayoutError| {
        PrepareVectorElementCommitError::InvalidDestinationAddress
    })?;
    for component in &plan.managed_components {
        let component_index = layout
            .components
            .iter()
            .position(|candidate| candidate.path.as_slice() == component.semantic_path.as_ref())
            .ok_or(PrepareVectorElementCommitError::LayoutMismatch)?;
        if addresses.component_offsets[component_index] % u64::from(component.required_alignment)
            != 0
        {
            return Err(PrepareVectorElementCommitError::DestinationComponentMisaligned);
        }
    }
    let published_prefix = prefix
        .checked_add(1)
        .ok_or(PrepareVectorElementCommitError::PrefixOverflow)?;
    if bundle.values.len() != layout.components.len() {
        return Err(PrepareVectorElementCommitError::SourceRepresentationMismatch);
    }
    let stores = layout
        .components
        .iter()
        .zip(bundle.values.iter().copied())
        .enumerate()
        .map(|(component_index, (component, source_value))| {
            ManagedVectorCommitStep::Store(ManagedVectorComponentStore {
                semantic_path: component.path.iter().copied().collect(),
                source_value,
                destination_offset: addresses.component_offsets[component_index],
                machine_type: component.ty,
                proven_alignment: component.alignment,
                managed: plan
                    .managed_components
                    .iter()
                    .any(|managed| managed.semantic_path.as_ref() == component.path.as_slice()),
            })
        })
        .chain(std::iter::once(
            ManagedVectorCommitStep::PublishInitializedPrefix {
                prior: InitializedPrefixId(prefix),
                published: InitializedPrefixId(published_prefix),
            },
        ))
        .collect();
    Ok(PreparedVectorElementCommit {
        request,
        prior_prefix: InitializedPrefixId(prefix),
        published_prefix: InitializedPrefixId(published_prefix),
        ownership_plan: plan.stable_fingerprint,
        region: ManagedVectorCommitRegion { steps: stores },
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VectorManagedDestinationOwnership {
    pub index: u32,
    pub source_atom: OwnershipAtomId,
    pub vector_child: u64,
    pub managed_component_path: Box<[u16]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManagedVectorObserver {
    OrdinaryVectorConsumer,
    ReturnValue,
    CallArgument,
    NativeArtifactHandle,
    BorrowProjection,
    PublishedVectorDrop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ManagedVectorObserverError {
    #[error("raw or initializing managed vector storage cannot be observed")]
    UnpublishedVectorStorage,
    #[error("destroyed managed vector storage cannot be observed")]
    DestroyedVectorStorage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ManagedVectorAbstractStateError {
    #[error("the initialized prefix and committed destination ownership disagree")]
    PrefixOwnershipMismatch,
    #[error("committed element indexes are not the exact canonical initialized prefix")]
    NonCanonicalCommittedPrefix,
    #[error("the traversal ownership trace and managed destination obligations disagree")]
    OwnershipTraceMismatch,
    #[error("a published vector does not have a complete initialized prefix")]
    IncompletePublishedVector,
    #[error("a destroyed vector retains live destination ownership obligations")]
    DestroyedVectorRetainsOwnership,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ManagedVectorConstructionError {
    #[error(transparent)]
    Allocation(#[from] ManagedVectorAllocationError),
    #[error(transparent)]
    Capability(#[from] HeapTraversalCapabilityError),
    #[error(transparent)]
    Preparation(#[from] PrepareVectorElementCommitError),
    #[error(transparent)]
    CommitRegion(#[from] ManagedVectorCommitRegionError),
    #[error(transparent)]
    Provenance(#[from] ProvenanceError),
    #[error(transparent)]
    AbstractState(#[from] ManagedVectorAbstractStateError),
    #[error("managed vector capacity does not fit the strict-prefix capability")]
    CapacityOverflow,
    #[error("the traversal descriptor does not match the managed element layout")]
    DescriptorMismatch,
    #[error("the construction, layout, and ownership plan identities disagree")]
    LayoutOrPlanMismatch,
    #[error("the prepared commit token is stale or names another construction")]
    StalePreparedCommit,
    #[error("the source cleanup obligation is not exact at the commit boundary")]
    SourceCleanupObligationMismatch,
    #[error("V2.3B requires exactly one managed source atom per element")]
    ManagedSourceShapeMismatch,
    #[error("the final publication proof is stale or belongs to another vector")]
    StalePublicationProof,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PreparedManagedVectorPublication {
    destination: RawTraversalDestinationId,
    descriptor: TraversalDescriptorId,
    length: u32,
    layout: StableVectorElementLayoutFingerprint,
    ownership_plan: StableVectorElementOwnershipPlanFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedVectorConstruction {
    destination: RawTraversalDestinationId,
    length: u32,
    allocation: CheckedVectorAllocation,
    descriptor: TraversalDescriptorId,
    layout: StableVectorElementLayoutFingerprint,
    ownership_plan: StableVectorElementOwnershipPlanFingerprint,
    heap: HeapTraversalConstruction,
    vector_owned: Vec<VectorManagedDestinationOwnership>,
    commit_regions: Vec<ManagedVectorCommitRegion>,
}

impl ManagedVectorConstruction {
    /// Implements `impl:COLL-VECTOR-MANAGED-CONSTRUCTION`.
    /// Validates `impl:COLL-VECTOR-MANAGED-CONSTRUCTION-VALIDATOR`.
    #[allow(clippy::too_many_arguments)]
    pub fn allocate(
        descriptor: TraversalDescriptor,
        destination: RawTraversalDestinationId,
        length: u64,
        allocation_succeeded: bool,
        allocator_maximum_bytes: u64,
        debug_policy: RawInitializationDebugPolicy,
        layout: &VectorElementLayout,
        plan: &VectorElementOwnershipPlan,
        target: &TargetDataLayout,
    ) -> Result<Self, ManagedVectorConstructionError> {
        if plan.element_layout_fingerprint != layout.stable_fingerprint {
            return Err(ManagedVectorConstructionError::LayoutOrPlanMismatch);
        }
        let physical_component_count = u16::try_from(layout.components.len())
            .map_err(|_| ManagedVectorConstructionError::DescriptorMismatch)?;
        if descriptor.physical_component_count != physical_component_count
            || descriptor.permits_borrowed_elements
        {
            return Err(ManagedVectorConstructionError::DescriptorMismatch);
        }
        let length =
            u32::try_from(length).map_err(|_| ManagedVectorConstructionError::CapacityOverflow)?;
        let allocation = checked_managed_vector_allocation(
            u64::from(length),
            layout,
            target,
            allocator_maximum_bytes,
        )?;
        let heap = HeapTraversalConstruction::allocate(
            descriptor,
            destination,
            length,
            allocation_succeeded,
            debug_policy,
        )?;
        Ok(Self {
            destination,
            length,
            allocation,
            descriptor: descriptor.id,
            layout: layout.stable_fingerprint,
            ownership_plan: plan.stable_fingerprint,
            heap,
            vector_owned: Vec::new(),
            commit_regions: Vec::new(),
        })
    }

    pub fn state(&self) -> HeapTraversalDestinationState {
        self.heap.state()
    }

    pub fn initialized_prefix(&self) -> u32 {
        self.heap.initialized_prefix()
    }

    pub fn allocation(&self) -> CheckedVectorAllocation {
        self.allocation
    }

    pub fn events(&self) -> &[NormalizedTraversalEvent] {
        self.heap.events()
    }

    pub fn consumed_source_atoms(&self) -> &[u64] {
        self.heap.consumed_source_atoms()
    }

    pub fn retained_children(&self) -> &[u64] {
        self.heap.retained_children()
    }

    pub fn vector_owned(&self) -> &[VectorManagedDestinationOwnership] {
        &self.vector_owned
    }

    pub fn commit_regions(&self) -> &[ManagedVectorCommitRegion] {
        &self.commit_regions
    }

    pub fn prepare_element(
        &self,
        request: PrepareVectorElementCommit,
        layout: &VectorElementLayout,
        plan: &VectorElementOwnershipPlan,
        provenance: &OwnershipProvenance,
        frame: &OwnershipFrame,
    ) -> Result<PreparedVectorElementCommit, ManagedVectorConstructionError> {
        if self.layout != layout.stable_fingerprint
            || self.ownership_plan != plan.stable_fingerprint
        {
            return Err(ManagedVectorConstructionError::LayoutOrPlanMismatch);
        }
        Ok(prepare_vector_element_commit(
            request,
            self.heap.state(),
            u64::from(self.length),
            self.allocation,
            layout,
            plan,
            provenance,
            frame,
        )?)
    }

    /// Applies stores, prefix publication, source consumption, and cleanup
    /// replacement as one clone-validate-replace semantic transition.
    pub fn commit_element(
        &mut self,
        commit: CommitVectorElement,
        layout: &VectorElementLayout,
        plan: &VectorElementOwnershipPlan,
        provenance: &mut OwnershipProvenance,
        frame: &mut OwnershipFrame,
    ) -> Result<(), ManagedVectorConstructionError> {
        let destination = match self.heap.state() {
            HeapTraversalDestinationState::Raw { destination, .. }
            | HeapTraversalDestinationState::Initializing { destination, .. } => destination,
            _ => return Err(ManagedVectorConstructionError::StalePreparedCommit),
        };
        if commit.destination != destination
            || commit.index != self.heap.initialized_prefix()
            || commit.prior_initialized_prefix.0 != self.heap.initialized_prefix()
            || commit.published_initialized_prefix.0
                != self
                    .heap
                    .initialized_prefix()
                    .checked_add(1)
                    .ok_or(ManagedVectorConstructionError::StalePreparedCommit)?
            || commit.ownership_plan != self.ownership_plan
            || layout.stable_fingerprint != self.layout
            || plan.stable_fingerprint != self.ownership_plan
        {
            return Err(ManagedVectorConstructionError::StalePreparedCommit);
        }
        if commit.source_atoms.len() != 1 || plan.managed_components.len() != 1 {
            return Err(ManagedVectorConstructionError::ManagedSourceShapeMismatch);
        }
        validate_managed_vector_commit_region(
            &commit.region,
            commit.index,
            u64::from(self.length),
            self.allocation,
            layout,
            plan,
            commit.prior_initialized_prefix,
            commit.published_initialized_prefix,
        )?;
        // Re-derive the source binding preparation proved: the bundle and its
        // representation, its managed atoms, and each stored component value.
        let bundle = provenance.bundles.get(commit.source_bundle).ok_or(
            ManagedVectorConstructionError::Preparation(
                PrepareVectorElementCommitError::SourceRepresentationMismatch,
            ),
        )?;
        if bundle.representation != layout.representation
            || bundle.values.len() != layout.components.len()
            || commit
                .region
                .steps
                .iter()
                .zip(bundle.values.iter())
                .any(|(step, value)| {
                    !matches!(
                        step,
                        ManagedVectorCommitStep::Store(store) if store.source_value == *value
                    )
                })
        {
            return Err(ManagedVectorConstructionError::Preparation(
                PrepareVectorElementCommitError::SourceRepresentationMismatch,
            ));
        }
        if commit.source_atoms.iter().any(|atom| {
            bundle.ownership_atom.expand() != Some(*atom)
                && !bundle
                    .field_atoms
                    .iter()
                    .any(|field_atom| field_atom.expand() == Some(*atom))
        }) {
            return Err(ManagedVectorConstructionError::Preparation(
                PrepareVectorElementCommitError::SourceOwnershipShapeMismatch,
            ));
        }

        let source_atom = commit.source_atoms[0];
        let cleanup_id = frame
            .active_cleanup
            .expand()
            .ok_or(ManagedVectorConstructionError::SourceCleanupObligationMismatch)?;
        let cleanup = provenance
            .cleanup_plans
            .entries
            .get(cleanup_id)
            .ok_or(ManagedVectorConstructionError::SourceCleanupObligationMismatch)?;
        if cleanup
            .actions
            .iter()
            .filter(|action| **action == CleanupAction::ReleaseAtom(source_atom))
            .count()
            != 1
        {
            return Err(ManagedVectorConstructionError::SourceCleanupObligationMismatch);
        }
        let remaining_cleanup = cleanup
            .actions
            .iter()
            .copied()
            .filter(|action| *action != CleanupAction::ReleaseAtom(source_atom))
            .collect::<Vec<_>>();

        let vector_child = (u64::from(destination.0) << 32) | u64::from(commit.index);
        let mut next_heap = self.heap.clone();
        next_heap.initialize_element(
            commit.index,
            AtomicTraversalElement {
                physical_component_count: u16::try_from(layout.components.len())
                    .map_err(|_| ManagedVectorConstructionError::DescriptorMismatch)?,
                ownership: TraversalElementOwnershipAction::Move {
                    source_atom: u64::from(source_atom.as_u32()),
                    child: vector_child,
                },
                may_fail_after_first_store: false,
            },
        )?;
        let mut next_frame = frame.clone();
        next_frame.consume(
            source_atom,
            OwnershipUseSite::VectorElementCommit {
                destination,
                index: commit.index,
            },
        )?;
        let replacement_cleanup = provenance.cleanup_plans.intern(remaining_cleanup);
        next_frame.active_cleanup = Some(replacement_cleanup).into();

        self.heap = next_heap;
        *frame = next_frame;
        self.vector_owned.push(VectorManagedDestinationOwnership {
            index: commit.index,
            source_atom,
            vector_child,
            managed_component_path: plan.managed_components[0].semantic_path.clone(),
        });
        self.commit_regions.push(commit.region);
        self.validate_abstract_state()?;
        Ok(())
    }

    pub fn prepare_publication(
        &self,
        descriptor: TraversalDescriptorId,
        layout: &VectorElementLayout,
        plan: &VectorElementOwnershipPlan,
    ) -> Result<PreparedManagedVectorPublication, ManagedVectorConstructionError> {
        if descriptor != self.descriptor
            || layout.stable_fingerprint != self.layout
            || plan.stable_fingerprint != self.ownership_plan
            || self.heap.initialized_prefix() != self.length
            || !matches!(
                self.heap.state(),
                HeapTraversalDestinationState::Raw { .. }
                    | HeapTraversalDestinationState::Initializing { .. }
            )
        {
            return Err(ManagedVectorConstructionError::StalePublicationProof);
        }
        let destination = match self.heap.state() {
            HeapTraversalDestinationState::Raw { destination, .. }
            | HeapTraversalDestinationState::Initializing { destination, .. } => destination,
            _ => unreachable!(),
        };
        Ok(PreparedManagedVectorPublication {
            destination,
            descriptor,
            length: self.length,
            layout: self.layout,
            ownership_plan: self.ownership_plan,
        })
    }

    pub fn publish(
        &mut self,
        proof: PreparedManagedVectorPublication,
    ) -> Result<(), ManagedVectorConstructionError> {
        let destination = match self.heap.state() {
            HeapTraversalDestinationState::Raw { destination, .. }
            | HeapTraversalDestinationState::Initializing { destination, .. } => destination,
            _ => return Err(ManagedVectorConstructionError::StalePublicationProof),
        };
        if proof.destination != destination
            || proof.descriptor != self.descriptor
            || proof.length != self.length
            || proof.layout != self.layout
            || proof.ownership_plan != self.ownership_plan
            || self.heap.initialized_prefix() != self.length
        {
            return Err(ManagedVectorConstructionError::StalePublicationProof);
        }
        let mut next_heap = self.heap.clone();
        next_heap.publish()?;
        self.heap = next_heap;
        self.validate_abstract_state()?;
        Ok(())
    }

    /// Implements `impl:COLL-VECTOR-MANAGED-PREFIX-CLEANUP`.
    /// Validates `impl:COLL-VECTOR-MANAGED-PREFIX-CLEANUP-VALIDATOR`.
    ///
    /// This is construction failure cleanup only. V2.3C owns destruction of
    /// an already published managed vector.
    pub fn fail_and_destroy(
        &mut self,
        original_status: u32,
        descriptor: TraversalDescriptorId,
        claimed_prefix: u32,
    ) -> Result<u32, ManagedVectorConstructionError> {
        if descriptor != self.descriptor || claimed_prefix != self.heap.initialized_prefix() {
            return Err(ManagedVectorConstructionError::Capability(
                HeapTraversalCapabilityError::CorruptCleanupMetadata,
            ));
        }
        let mut next_heap = self.heap.clone();
        let status = next_heap.fail_and_destroy(original_status, descriptor, claimed_prefix)?;
        self.heap = next_heap;
        self.vector_owned.clear();
        self.validate_abstract_state()?;
        Ok(status)
    }

    pub fn validate_abstract_state(&self) -> Result<(), ManagedVectorAbstractStateError> {
        let prefix = self.heap.initialized_prefix() as usize;
        match self.heap.state() {
            HeapTraversalDestinationState::Raw { .. }
            | HeapTraversalDestinationState::Initializing { .. }
            | HeapTraversalDestinationState::Published => {
                if self.vector_owned.len() != prefix || self.commit_regions.len() != prefix {
                    return Err(ManagedVectorAbstractStateError::PrefixOwnershipMismatch);
                }
                if self
                    .vector_owned
                    .iter()
                    .enumerate()
                    .any(|(index, owned)| owned.index as usize != index)
                {
                    return Err(ManagedVectorAbstractStateError::NonCanonicalCommittedPrefix);
                }
                if self.heap.consumed_source_atoms().len() != prefix
                    || self
                        .heap
                        .consumed_source_atoms()
                        .iter()
                        .copied()
                        .zip(self.vector_owned.iter())
                        .any(|(source, owned)| source != u64::from(owned.source_atom.as_u32()))
                {
                    return Err(ManagedVectorAbstractStateError::OwnershipTraceMismatch);
                }
                if self.heap.state() == HeapTraversalDestinationState::Published
                    && prefix != self.length as usize
                {
                    return Err(ManagedVectorAbstractStateError::IncompletePublishedVector);
                }
            }
            HeapTraversalDestinationState::Destroyed => {
                if !self.vector_owned.is_empty() {
                    return Err(ManagedVectorAbstractStateError::DestroyedVectorRetainsOwnership);
                }
            }
        }
        Ok(())
    }

    pub fn validate_observer_access(
        &self,
        _observer: ManagedVectorObserver,
    ) -> Result<(), ManagedVectorObserverError> {
        match self.heap.state() {
            HeapTraversalDestinationState::Published => Ok(()),
            HeapTraversalDestinationState::Destroyed => {
                Err(ManagedVectorObserverError::DestroyedVectorStorage)
            }
            HeapTraversalDestinationState::Raw { .. }
            | HeapTraversalDestinationState::Initializing { .. } => {
                Err(ManagedVectorObserverError::UnpublishedVectorStorage)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PublishedVectorDropState {
    Published,
    PreparedDrop,
    Dropping,
    Destroyed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PublishedVectorDropInstruction {
    LoadManagedComponent {
        element_index: u32,
        component_ordinal: u16,
        address_offset: u64,
        machine_type: LirType,
        load_size: u32,
        proven_alignment: u32,
    },
    ReleaseManagedComponent {
        element_index: u32,
        component_ordinal: u16,
        vector_child: u64,
        source_atom: OwnershipAtomId,
        drop_operation: ManagedElementDropOperationIdentity,
    },
    FreeAllocation {
        allocation_size: u64,
        allocation_alignment: u64,
    },
}

#[derive(Debug)]
pub struct PreparedPublishedVectorDrop {
    destination: RawTraversalDestinationId,
    descriptor: StablePublishedVectorDropDescriptorFingerprint,
    owner_atom: OwnershipAtomId,
    expected_cleanup: CleanupPlanId,
    input_frame: OwnershipFrame,
    success_frame: OwnershipFrame,
    instructions: Box<[PublishedVectorDropInstruction]>,
}

/// A prepared drop token is linear and cannot be cloned or reused.
///
/// ```compile_fail
/// use Loom::compiler::vector_element_ownership::PreparedPublishedVectorDrop;
/// fn duplicate(token: PreparedPublishedVectorDrop) {
///     let _copy = token.clone();
/// }
/// ```
impl PreparedPublishedVectorDrop {
    pub fn abandon(
        self,
        vector: &mut PublishedManagedVector,
    ) -> Result<(), PublishedVectorDropError> {
        if vector.state != PublishedVectorDropState::PreparedDrop
            || vector.destination != self.destination
            || vector.descriptor.stable_fingerprint != self.descriptor
            || vector.owner_atom != self.owner_atom
        {
            return Err(PublishedVectorDropError::StalePreparedDrop);
        }
        vector.state = PublishedVectorDropState::Published;
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PublishedVectorDropError {
    #[error(transparent)]
    Descriptor(#[from] PublishedVectorDropDescriptorError),
    #[error("published-vector destruction requires Published state")]
    WrongVectorState,
    #[error("published-vector destruction requires unique owned vector ownership")]
    NonUniqueVectorOwnership,
    #[error("published-vector destruction is forbidden while an interior borrow is live")]
    LiveInteriorBorrow,
    #[error("a prepared construction or mutation capability is still active")]
    ActivePreparedOperation,
    #[error("the vector owner has no exact active cleanup obligation")]
    VectorOwnerCleanupMismatch,
    #[error("the prepared drop token is stale or belongs to another vector")]
    StalePreparedDrop,
    #[error("the published vector's simulated managed payload does not match its length")]
    ManagedPayloadShapeMismatch,
    #[error("drop instructions do not release every component exactly once before one free")]
    InvalidDropInstructionPlan,
    #[error("Dropping is an internal infallible region and cannot be observed as a stable state")]
    ObservableDroppingState,
    #[error("destroyed vector state retains an interior borrow rooted at its former owner")]
    StaleBorrowMetadata,
    #[error(transparent)]
    Provenance(#[from] ProvenanceError),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishedManagedVector {
    destination: RawTraversalDestinationId,
    owner_atom: OwnershipAtomId,
    descriptor: PublishedVectorDropDescriptor,
    vector_owned: Vec<VectorManagedDestinationOwnership>,
    function_ref_bits: Box<[u64]>,
    environment_pointer_bits: Box<[u64]>,
    state: PublishedVectorDropState,
    active_prepared_operation: bool,
    events: Box<[PublishedVectorDropInstruction]>,
    borrow_events: Vec<ManagedVectorBorrowEvent>,
}

impl ManagedVectorConstruction {
    pub fn into_published_managed_vector(
        self,
        owner_atom: OwnershipAtomId,
        function_ref_bits: Box<[u64]>,
        environment_pointer_bits: Box<[u64]>,
        layout: &VectorElementLayout,
        plan: &VectorElementOwnershipPlan,
        target: &TargetDataLayout,
    ) -> Result<PublishedManagedVector, PublishedVectorDropError> {
        if self.state() != HeapTraversalDestinationState::Published {
            return Err(PublishedVectorDropError::WrongVectorState);
        }
        if function_ref_bits.len() != self.length as usize
            || environment_pointer_bits.len() != self.length as usize
            || self.vector_owned.len() != self.length as usize
        {
            return Err(PublishedVectorDropError::ManagedPayloadShapeMismatch);
        }
        let descriptor = derive_published_vector_drop_descriptor(&self, layout, plan, target)?;
        Ok(PublishedManagedVector {
            destination: self.destination,
            owner_atom,
            descriptor,
            vector_owned: self.vector_owned,
            function_ref_bits,
            environment_pointer_bits,
            state: PublishedVectorDropState::Published,
            active_prepared_operation: false,
            events: Box::new([]),
            borrow_events: Vec::new(),
        })
    }
}

impl PublishedManagedVector {
    pub fn state(&self) -> PublishedVectorDropState {
        self.state
    }

    pub fn descriptor(&self) -> &PublishedVectorDropDescriptor {
        &self.descriptor
    }

    pub fn events(&self) -> &[PublishedVectorDropInstruction] {
        &self.events
    }

    pub fn vector_owned(&self) -> &[VectorManagedDestinationOwnership] {
        &self.vector_owned
    }

    pub fn environment_pointer_bits(&self) -> &[u64] {
        &self.environment_pointer_bits
    }

    pub fn function_ref_bits(&self) -> &[u64] {
        &self.function_ref_bits
    }

    pub fn borrow_events(&self) -> &[ManagedVectorBorrowEvent] {
        &self.borrow_events
    }

    /// Implements `impl:COLL-VECTOR-BORROWED-GET`.
    /// Validates `impl:COLL-VECTOR-BORROWED-GET-VALIDATOR`.
    #[allow(clippy::too_many_arguments)]
    pub fn borrow_callable_element(
        &mut self,
        index: u32,
        layout: &VectorElementLayout,
        ownership_plan: &VectorElementOwnershipPlan,
        representations: &RepresentationTable,
        target: &TargetDataLayout,
        provenance: &mut OwnershipProvenance,
        frame: &mut OwnershipFrame,
    ) -> Result<BorrowedVectorElementProjection, ManagedVectorGetError> {
        if self.state != PublishedVectorDropState::Published || self.active_prepared_operation {
            return Err(ManagedVectorGetError::VectorGetWrongVectorState);
        }
        if index >= self.descriptor.element_count {
            return Err(ManagedVectorGetError::VectorGetOutOfBounds);
        }
        if layout.stable_fingerprint != self.descriptor.element_layout_fingerprint {
            return Err(ManagedVectorGetError::VectorGetElementLayoutMismatch);
        }
        if ownership_plan.stable_fingerprint != self.descriptor.ownership_plan_fingerprint {
            return Err(ManagedVectorGetError::VectorGetOwnershipPlanMismatch);
        }
        if !matches!(
            frame.state(self.owner_atom),
            Ok(OwnershipAtomState::Owned { .. })
        ) {
            return Err(ManagedVectorGetError::VectorGetDeadVectorOwner);
        }
        let cleanup = frame
            .active_cleanup
            .expand()
            .and_then(|cleanup| provenance.cleanup_plans.entries.get(cleanup))
            .ok_or(ManagedVectorGetError::VectorGetOwnerCleanupMismatch)?;
        if cleanup
            .actions
            .iter()
            .filter(|action| **action == CleanupAction::ReleaseAtom(self.owner_atom))
            .count()
            != 1
        {
            return Err(ManagedVectorGetError::VectorGetOwnerCleanupMismatch);
        }

        let projection_plan = derive_borrowed_vector_element_projection_plan(
            &self.descriptor,
            layout,
            ownership_plan,
            representations,
            target,
        )?;
        let function_address = checked_vector_get_component_address(
            &self.descriptor,
            index,
            &projection_plan.function_ref_component,
            target,
        )?;
        let environment_address = checked_vector_get_component_address(
            &self.descriptor,
            index,
            &projection_plan.environment_ref_component,
            target,
        )?;
        if function_address % u64::from(projection_plan.function_ref_component.required_alignment)
            != 0
            || environment_address
                % u64::from(projection_plan.environment_ref_component.required_alignment)
                != 0
        {
            return Err(ManagedVectorGetError::VectorGetComponentAlignmentMismatch);
        }

        // Every fallible geometry/ownership check is complete. Publishing the
        // two load events and borrow atom is one semantic success transition.
        let borrowed_atom = provenance.create_vector_element_borrowed_atom(
            layout.representation,
            self.owner_atom,
            index,
            u16::try_from(
                layout
                    .components
                    .iter()
                    .position(|component| {
                        component.path.as_slice()
                            == projection_plan
                                .environment_ref_component
                                .semantic_path
                                .as_ref()
                    })
                    .ok_or(ManagedVectorGetError::VectorGetMissingCallableComponent)?,
            )
            .map_err(|_| ManagedVectorGetError::VectorGetMissingCallableComponent)?,
        );
        let OwnershipAtomOrigin::Borrowed { region } = provenance.atoms[borrowed_atom].origin
        else {
            unreachable!()
        };
        frame.states[borrowed_atom] = Some(OwnershipAtomState::Borrowed { region });
        let root = BorrowRoot::OwnedAtom(self.owner_atom);
        self.borrow_events.extend([
            ManagedVectorBorrowEvent::LoadComponent {
                element_index: index,
                semantic_path: projection_plan.function_ref_component.semantic_path.clone(),
                address_offset: function_address,
                machine_type: LirType::FunctionRef,
                load_size: projection_plan.function_ref_component.component_size,
                proven_alignment: projection_plan.function_ref_component.required_alignment,
            },
            ManagedVectorBorrowEvent::LoadComponent {
                element_index: index,
                semantic_path: projection_plan
                    .environment_ref_component
                    .semantic_path
                    .clone(),
                address_offset: environment_address,
                machine_type: LirType::EnvironmentRef,
                load_size: projection_plan.environment_ref_component.component_size,
                proven_alignment: projection_plan.environment_ref_component.required_alignment,
            },
            ManagedVectorBorrowEvent::BorrowStart {
                element_index: index,
                component_path: projection_plan
                    .environment_ref_component
                    .semantic_path
                    .clone(),
                root,
                region,
                borrowed_atom,
            },
        ]);
        Ok(BorrowedVectorElementProjection {
            vector_owner: self.owner_atom,
            vector_layout_identity: self.descriptor.vector_layout_identity,
            element_layout_fingerprint: layout.stable_fingerprint,
            ownership_plan_fingerprint: ownership_plan.stable_fingerprint,
            projection_plan_fingerprint: projection_plan.stable_fingerprint,
            element_index: index,
            function_ref_component: projection_plan.function_ref_component,
            environment_ref_component: projection_plan.environment_ref_component,
            function_ref_bits: self.function_ref_bits[index as usize],
            environment_ref_bits: self.environment_pointer_bits[index as usize],
            borrow_root: root,
            borrow_region: region,
            borrowed_environment_atom: borrowed_atom,
        })
    }

    pub fn use_borrowed_callable(
        &mut self,
        projection: &BorrowedVectorElementProjection,
        provenance: &OwnershipProvenance,
        frame: &OwnershipFrame,
    ) -> Result<(u64, u64), ManagedVectorGetError> {
        self.validate_borrowed_projection(projection, provenance, frame)?;
        self.borrow_events
            .push(ManagedVectorBorrowEvent::BorrowUse {
                borrowed_atom: projection.borrowed_environment_atom,
            });
        Ok((
            projection.function_ref_bits,
            projection.environment_ref_bits,
        ))
    }

    pub fn end_borrowed_callable(
        &mut self,
        projection: &BorrowedVectorElementProjection,
        provenance: &OwnershipProvenance,
        frame: &mut OwnershipFrame,
    ) -> Result<(), ManagedVectorGetError> {
        self.validate_borrowed_projection(projection, provenance, frame)?;
        frame.states[projection.borrowed_environment_atom] = None;
        self.borrow_events
            .push(ManagedVectorBorrowEvent::BorrowEnd {
                borrowed_atom: projection.borrowed_environment_atom,
                region: projection.borrow_region,
            });
        Ok(())
    }

    pub fn validate_borrowed_projection(
        &self,
        projection: &BorrowedVectorElementProjection,
        provenance: &OwnershipProvenance,
        frame: &OwnershipFrame,
    ) -> Result<(), ManagedVectorGetError> {
        if self.state != PublishedVectorDropState::Published
            || projection.vector_owner != self.owner_atom
            || projection.vector_layout_identity != self.descriptor.vector_layout_identity
            || projection.element_layout_fingerprint != self.descriptor.element_layout_fingerprint
            || projection.ownership_plan_fingerprint != self.descriptor.ownership_plan_fingerprint
            || projection.element_index >= self.descriptor.element_count
            || projection.borrow_root != BorrowRoot::OwnedAtom(self.owner_atom)
        {
            return Err(ManagedVectorGetError::StaleBorrowedVectorProjection);
        }
        if !matches!(
            frame.state(projection.borrowed_environment_atom),
            Ok(OwnershipAtomState::Borrowed { region }) if region == projection.borrow_region
        ) {
            return Err(ManagedVectorGetError::StaleBorrowedVectorProjection);
        }
        // The record's own fields agreeing is not enough: its atom must be the
        // borrow of its region, the region must be rooted at this vector's
        // owner, and the bits must be this element's stored bits.
        let index = projection.element_index as usize;
        if provenance
            .atoms
            .get(projection.borrowed_environment_atom)
            .map(|atom| atom.origin)
            != Some(OwnershipAtomOrigin::Borrowed {
                region: projection.borrow_region,
            })
            || !borrow_region_is_rooted_at(provenance, projection.borrow_region, self.owner_atom)
                .unwrap_or(false)
            || self.function_ref_bits.get(index) != Some(&projection.function_ref_bits)
            || self.environment_pointer_bits.get(index) != Some(&projection.environment_ref_bits)
        {
            return Err(ManagedVectorGetError::StaleBorrowedVectorProjection);
        }
        provenance.validate_borrow_live(projection.borrow_region, frame)?;
        Ok(())
    }

    /// Implements `impl:COLL-VECTOR-BORROWED-PROMOTION-PREPARATION`.
    /// Validates `impl:COLL-VECTOR-BORROWED-PROMOTION-PREPARATION-VALIDATOR`.
    pub fn prepare_borrowed_callable_promotion(
        &self,
        projection: &BorrowedVectorElementProjection,
        layout: &VectorElementLayout,
        provenance: &OwnershipProvenance,
        frame: &OwnershipFrame,
    ) -> Result<PreparedBorrowedCallablePromotion, BorrowedCallablePromotionError> {
        self.validate_borrowed_projection(projection, provenance, frame)
            .map_err(|_| BorrowedCallablePromotionError::StaleBorrowedProjection)?;
        if layout.stable_fingerprint != projection.element_layout_fingerprint
            || layout.representation
                != provenance.atoms[projection.borrowed_environment_atom]
                    .representation
                    .ok_or(BorrowedCallablePromotionError::PromotionComponentMismatch)?
        {
            return Err(BorrowedCallablePromotionError::PromotionComponentMismatch);
        }
        let promotion_plan = derive_borrowed_callable_promotion_plan(projection)?;
        let cleanup_id = frame
            .active_cleanup
            .expand()
            .ok_or(BorrowedCallablePromotionError::PromotionCleanupMismatch)?;
        let cleanup = provenance
            .cleanup_plans
            .entries
            .get(cleanup_id)
            .ok_or(BorrowedCallablePromotionError::PromotionCleanupMismatch)?;
        if cleanup.actions.iter().any(|action| {
            *action == CleanupAction::ReleaseAtom(projection.borrowed_environment_atom)
        }) {
            return Err(BorrowedCallablePromotionError::BorrowedSourceHasCleanupObligation);
        }

        let expected_atom_count = provenance.atoms.len();
        let expected_token_count = provenance.tokens.len();
        let expected_region_count = provenance.regions.len();
        let mut success_provenance = provenance.clone();
        let mut success_frame = frame.clone();
        let destination_atom = success_frame.retain(
            &mut success_provenance,
            projection.borrowed_environment_atom,
            layout.representation,
        )?;
        let replacement_cleanup = success_provenance.cleanup_plans.intern(
            std::iter::once(CleanupAction::ReleaseAtom(destination_atom))
                .chain(cleanup.actions.iter().copied()),
        );
        success_frame.active_cleanup = Some(replacement_cleanup).into();
        let retain_event = ManagedVectorBorrowEvent::RetainPromotedEnvironment {
            source_borrowed_atom: projection.borrowed_environment_atom,
            destination_owned_atom: destination_atom,
            operation: promotion_plan.retain_operation,
        };
        Ok(PreparedBorrowedCallablePromotion {
            destination: self.destination,
            vector_owner: self.owner_atom,
            vector_layout_identity: self.descriptor.vector_layout_identity,
            projection: projection.clone(),
            expected_atom_count,
            expected_token_count,
            expected_region_count,
            expected_cleanup: cleanup_id,
            input_provenance: provenance.clone(),
            input_frame: frame.clone(),
            success_provenance,
            success_frame,
            promoted: PromotedBorrowedCallable {
                function_ref_bits: projection.function_ref_bits,
                environment_ref_bits: projection.environment_ref_bits,
                owned_environment_atom: destination_atom,
                promotion_plan_fingerprint: promotion_plan.stable_fingerprint,
                source_element_index: projection.element_index,
                destination: self.destination,
                released: false,
                events: vec![retain_event],
            },
        })
    }

    /// Implements `impl:COLL-VECTOR-BORROWED-PROMOTION-COMMIT`.
    /// Validates `impl:COLL-VECTOR-BORROWED-PROMOTION-COMMIT-VALIDATOR`.
    pub fn promote_borrowed_callable(
        &mut self,
        prepared: PreparedBorrowedCallablePromotion,
        provenance: &mut OwnershipProvenance,
        frame: &mut OwnershipFrame,
    ) -> Result<PromotedBorrowedCallable, BorrowedCallablePromotionError> {
        if self.state != PublishedVectorDropState::Published
            || prepared.destination != self.destination
            || prepared.vector_owner != self.owner_atom
            || prepared.vector_layout_identity != self.descriptor.vector_layout_identity
            || provenance.atoms.len() != prepared.expected_atom_count
            || provenance.tokens.len() != prepared.expected_token_count
            || provenance.regions.len() != prepared.expected_region_count
            || frame.active_cleanup.expand() != Some(prepared.expected_cleanup)
        {
            return Err(BorrowedCallablePromotionError::StalePromotionToken);
        }
        self.validate_borrowed_projection(&prepared.projection, provenance, frame)
            .map_err(|_| BorrowedCallablePromotionError::StaleBorrowedProjection)?;
        // The successor is a clone of the prepared inputs. Installing it after
        // any interleaved change would revert that change, so refuse instead.
        if *provenance != prepared.input_provenance
            || !same_ownership_frame(frame, &prepared.input_frame)
        {
            return Err(BorrowedCallablePromotionError::StalePromotionToken);
        }
        let destination_atom = prepared.promoted.owned_environment_atom;
        let expected_cleanup = provenance
            .cleanup_plans
            .entries
            .get(prepared.expected_cleanup)
            .ok_or(BorrowedCallablePromotionError::PromotionCleanupMismatch)?;
        if provenance.atoms.get(destination_atom).is_some()
            || prepared.success_provenance.atoms.len() != prepared.expected_atom_count + 1
            || prepared.success_provenance.tokens.len() != prepared.expected_token_count + 1
            || prepared.success_provenance.regions.len() != prepared.expected_region_count
            || !matches!(
                prepared.success_provenance.atoms[destination_atom].origin,
                OwnershipAtomOrigin::Owned {
                    source: crate::lir::provenance::OwnershipAtomSource::Retain,
                    ..
                }
            )
            || prepared.success_provenance.atoms[destination_atom].representation
                != provenance.atoms[prepared.projection.borrowed_environment_atom].representation
            || !matches!(
                prepared.success_frame.state(destination_atom),
                Ok(OwnershipAtomState::Owned { .. })
            )
            || !matches!(
                prepared
                    .success_frame
                    .state(prepared.projection.borrowed_environment_atom),
                Ok(OwnershipAtomState::Borrowed { region })
                    if region == prepared.projection.borrow_region
            )
        {
            return Err(BorrowedCallablePromotionError::PromotionPublicationMismatch);
        }
        let success_cleanup = prepared
            .success_frame
            .active_cleanup
            .expand()
            .and_then(|cleanup| {
                prepared
                    .success_provenance
                    .cleanup_plans
                    .entries
                    .get(cleanup)
            })
            .ok_or(BorrowedCallablePromotionError::PromotionPublicationMismatch)?;
        let exact_success_cleanup = std::iter::once(CleanupAction::ReleaseAtom(destination_atom))
            .chain(expected_cleanup.actions.iter().copied())
            .collect::<Vec<_>>();
        if success_cleanup.actions.as_slice() != exact_success_cleanup.as_slice()
            || success_cleanup.actions.iter().any(|action| {
                *action == CleanupAction::ReleaseAtom(prepared.projection.borrowed_environment_atom)
            })
        {
            return Err(BorrowedCallablePromotionError::PromotionPublicationMismatch);
        }

        let retain_event = prepared.promoted.events[0].clone();
        // Infallible semantic commit: Retain, fresh ownership, and cleanup
        // publication become visible on one successor. The borrow is unchanged.
        *provenance = prepared.success_provenance;
        *frame = prepared.success_frame;
        self.borrow_events.push(retain_event);
        Ok(prepared.promoted)
    }

    pub fn validate_observer_access(&self) -> Result<(), ManagedVectorObserverError> {
        match self.state {
            PublishedVectorDropState::Published => Ok(()),
            PublishedVectorDropState::PreparedDrop
            | PublishedVectorDropState::Dropping
            | PublishedVectorDropState::Destroyed => {
                Err(ManagedVectorObserverError::DestroyedVectorStorage)
            }
        }
    }

    /// Implements `impl:COLL-VECTOR-PUBLISHED-DROP-PREPARATION`.
    /// Validates `impl:COLL-VECTOR-PUBLISHED-DROP-PREPARATION-VALIDATOR`.
    pub fn prepare_drop(
        &mut self,
        root_access: VectorRootAccess,
        layout: &VectorElementLayout,
        plan: &VectorElementOwnershipPlan,
        target: &TargetDataLayout,
        provenance: &mut OwnershipProvenance,
        frame: &OwnershipFrame,
    ) -> Result<PreparedPublishedVectorDrop, PublishedVectorDropError> {
        if self.state != PublishedVectorDropState::Published {
            return Err(PublishedVectorDropError::WrongVectorState);
        }
        if root_access != VectorRootAccess::UniqueOwned {
            return Err(PublishedVectorDropError::NonUniqueVectorOwnership);
        }
        if self.active_prepared_operation {
            return Err(PublishedVectorDropError::ActivePreparedOperation);
        }
        if !matches!(
            frame.state(self.owner_atom),
            Ok(OwnershipAtomState::Owned { .. })
        ) {
            return Err(PublishedVectorDropError::NonUniqueVectorOwnership);
        }
        if active_interior_borrow_count(provenance, frame, self.owner_atom)? != 0 {
            return Err(PublishedVectorDropError::LiveInteriorBorrow);
        }
        validate_published_vector_drop_descriptor(&self.descriptor, layout, plan, target)?;
        if self.descriptor.element_count as usize != self.vector_owned.len()
            || self.descriptor.element_count as usize != self.function_ref_bits.len()
            || self.descriptor.element_count as usize != self.environment_pointer_bits.len()
        {
            return Err(PublishedVectorDropError::ManagedPayloadShapeMismatch);
        }

        let cleanup_id = frame
            .active_cleanup
            .expand()
            .ok_or(PublishedVectorDropError::VectorOwnerCleanupMismatch)?;
        let cleanup = provenance
            .cleanup_plans
            .entries
            .get(cleanup_id)
            .ok_or(PublishedVectorDropError::VectorOwnerCleanupMismatch)?;
        if cleanup
            .actions
            .iter()
            .filter(|action| **action == CleanupAction::ReleaseAtom(self.owner_atom))
            .count()
            != 1
        {
            return Err(PublishedVectorDropError::VectorOwnerCleanupMismatch);
        }
        let remaining_cleanup = cleanup
            .actions
            .iter()
            .copied()
            .filter(|action| *action != CleanupAction::ReleaseAtom(self.owner_atom))
            .collect::<Vec<_>>();

        let instructions =
            build_published_vector_drop_instructions(&self.descriptor, &self.vector_owned)?;
        validate_published_vector_drop_instructions(
            &instructions,
            &self.descriptor,
            &self.vector_owned,
        )?;

        let mut success_frame = frame.clone();
        success_frame.consume(
            self.owner_atom,
            OwnershipUseSite::PublishedVectorDrop {
                destination: self.destination,
            },
        )?;
        let replacement_cleanup = provenance.cleanup_plans.intern(remaining_cleanup);
        success_frame.active_cleanup = Some(replacement_cleanup).into();
        self.state = PublishedVectorDropState::PreparedDrop;
        Ok(PreparedPublishedVectorDrop {
            destination: self.destination,
            descriptor: self.descriptor.stable_fingerprint,
            owner_atom: self.owner_atom,
            expected_cleanup: cleanup_id,
            input_frame: frame.clone(),
            success_frame,
            instructions,
        })
    }

    /// Implements `impl:COLL-VECTOR-PUBLISHED-DROP-EXECUTION`.
    /// Validates `impl:COLL-VECTOR-PUBLISHED-DROP-EXECUTION-VALIDATOR`.
    pub fn execute_drop(
        &mut self,
        prepared: PreparedPublishedVectorDrop,
        provenance: &OwnershipProvenance,
        frame: &mut OwnershipFrame,
    ) -> Result<(), PublishedVectorDropError> {
        // This is the last recoverable gate. Every check precedes Dropping.
        if self.state != PublishedVectorDropState::PreparedDrop
            || prepared.destination != self.destination
            || prepared.descriptor != self.descriptor.stable_fingerprint
            || prepared.owner_atom != self.owner_atom
            || frame.active_cleanup.expand() != Some(prepared.expected_cleanup)
            || !matches!(
                frame.state(self.owner_atom),
                Ok(OwnershipAtomState::Owned { .. })
            )
        {
            self.state = PublishedVectorDropState::Published;
            return Err(PublishedVectorDropError::StalePreparedDrop);
        }
        match active_interior_borrow_count(provenance, frame, self.owner_atom) {
            Ok(0) => {}
            Ok(_) => {
                self.state = PublishedVectorDropState::Published;
                return Err(PublishedVectorDropError::LiveInteriorBorrow);
            }
            Err(error) => {
                self.state = PublishedVectorDropState::Published;
                return Err(error);
            }
        }
        if let Err(error) = validate_published_vector_drop_instructions(
            &prepared.instructions,
            &self.descriptor,
            &self.vector_owned,
        ) {
            self.state = PublishedVectorDropState::Published;
            return Err(error);
        }
        // The successor is a clone of the prepared frame. Installing it after
        // an interleaved borrow start or end would revert that change.
        if !same_ownership_frame(frame, &prepared.input_frame) {
            self.state = PublishedVectorDropState::Published;
            return Err(PublishedVectorDropError::StalePreparedDrop);
        }

        // Infallible region: all descriptor lookup, address arithmetic,
        // ownership, cleanup, and instruction-shape validation is complete.
        self.state = PublishedVectorDropState::Dropping;
        self.events = prepared.instructions;
        self.vector_owned.clear();
        self.function_ref_bits = Box::new([]);
        self.environment_pointer_bits = Box::new([]);
        *frame = prepared.success_frame;
        self.state = PublishedVectorDropState::Destroyed;
        Ok(())
    }

    pub fn validate_destroyed_state(
        &self,
        provenance: &OwnershipProvenance,
        frame: &OwnershipFrame,
    ) -> Result<(), PublishedVectorDropError> {
        if self.state != PublishedVectorDropState::Destroyed
            || !self.vector_owned.is_empty()
            || !self.function_ref_bits.is_empty()
            || !self.environment_pointer_bits.is_empty()
        {
            return Err(PublishedVectorDropError::WrongVectorState);
        }
        if active_interior_borrow_count(provenance, frame, self.owner_atom)? != 0 {
            return Err(PublishedVectorDropError::StaleBorrowMetadata);
        }
        if !matches!(
            frame.state(self.owner_atom),
            Ok(OwnershipAtomState::Consumed {
                site: OwnershipUseSite::PublishedVectorDrop { .. }
            })
        ) {
            return Err(PublishedVectorDropError::NonUniqueVectorOwnership);
        }
        let cleanup = frame
            .active_cleanup
            .expand()
            .and_then(|cleanup| provenance.cleanup_plans.entries.get(cleanup))
            .ok_or(PublishedVectorDropError::VectorOwnerCleanupMismatch)?;
        if cleanup
            .actions
            .contains(&CleanupAction::ReleaseAtom(self.owner_atom))
        {
            return Err(PublishedVectorDropError::VectorOwnerCleanupMismatch);
        }
        Ok(())
    }

    /// Validates the externally observable published-vector destruction states.
    /// `Dropping` is deliberately not a stable program point: all recoverable
    /// validation precedes it and destruction reaches `Destroyed` without an
    /// ordinary successor in between.
    pub fn validate_abstract_drop_state(
        &self,
        provenance: &OwnershipProvenance,
        frame: &OwnershipFrame,
    ) -> Result<(), PublishedVectorDropError> {
        match self.state {
            PublishedVectorDropState::Published => {
                if self.vector_owned.len() != self.descriptor.element_count as usize
                    || self.function_ref_bits.len() != self.descriptor.element_count as usize
                    || self.environment_pointer_bits.len() != self.descriptor.element_count as usize
                    || !self.events.is_empty()
                    || !matches!(
                        frame.state(self.owner_atom),
                        Ok(OwnershipAtomState::Owned { .. })
                    )
                    || active_interior_borrow_count(provenance, frame, self.owner_atom)? != 0
                {
                    return Err(PublishedVectorDropError::ManagedPayloadShapeMismatch);
                }
                Ok(())
            }
            PublishedVectorDropState::PreparedDrop => {
                Err(PublishedVectorDropError::ActivePreparedOperation)
            }
            PublishedVectorDropState::Dropping => {
                Err(PublishedVectorDropError::ObservableDroppingState)
            }
            PublishedVectorDropState::Destroyed => self.validate_destroyed_state(provenance, frame),
        }
    }
}

fn build_published_vector_drop_instructions(
    descriptor: &PublishedVectorDropDescriptor,
    ownership: &[VectorManagedDestinationOwnership],
) -> Result<Box<[PublishedVectorDropInstruction]>, PublishedVectorDropError> {
    preflight_published_vector_drop_address_domain(descriptor)?;
    if ownership.len() != descriptor.element_count as usize {
        return Err(PublishedVectorDropError::ManagedPayloadShapeMismatch);
    }
    let instruction_count = ownership
        .len()
        .checked_mul(descriptor.managed_components.len())
        .and_then(|count| count.checked_mul(2))
        .and_then(|count| count.checked_add(1))
        .ok_or(PublishedVectorDropDescriptorError::PublishedVectorAddressOverflow)?;
    let mut instructions = Vec::with_capacity(instruction_count);
    for (index, owned) in ownership.iter().enumerate() {
        if owned.index as usize != index {
            return Err(PublishedVectorDropError::InvalidDropInstructionPlan);
        }
        let element_base = descriptor
            .payload_offset
            .checked_add(
                u64::try_from(index)
                    .map_err(|_| {
                        PublishedVectorDropDescriptorError::PublishedVectorAddressOverflow
                    })?
                    .checked_mul(u64::from(descriptor.element_stride))
                    .ok_or(PublishedVectorDropDescriptorError::PublishedVectorAddressOverflow)?,
            )
            .ok_or(PublishedVectorDropDescriptorError::PublishedVectorAddressOverflow)?;
        for component in &descriptor.managed_components {
            let address_offset = element_base
                .checked_add(u64::from(component.physical_offset))
                .ok_or(PublishedVectorDropDescriptorError::PublishedVectorAddressOverflow)?;
            instructions.push(PublishedVectorDropInstruction::LoadManagedComponent {
                element_index: owned.index,
                component_ordinal: component.canonical_ordinal,
                address_offset,
                machine_type: component.machine_type,
                load_size: component.component_size,
                proven_alignment: component.required_alignment,
            });
            instructions.push(PublishedVectorDropInstruction::ReleaseManagedComponent {
                element_index: owned.index,
                component_ordinal: component.canonical_ordinal,
                vector_child: owned.vector_child,
                source_atom: owned.source_atom,
                drop_operation: component.drop_operation,
            });
        }
    }
    instructions.push(PublishedVectorDropInstruction::FreeAllocation {
        allocation_size: descriptor.allocation_size,
        allocation_alignment: descriptor.allocation_alignment,
    });
    Ok(instructions.into_boxed_slice())
}

pub fn validate_published_vector_drop_instructions(
    instructions: &[PublishedVectorDropInstruction],
    descriptor: &PublishedVectorDropDescriptor,
    ownership: &[VectorManagedDestinationOwnership],
) -> Result<(), PublishedVectorDropError> {
    let expected = build_published_vector_drop_instructions_unchecked(descriptor, ownership)?;
    if instructions != expected.as_ref() {
        return Err(PublishedVectorDropError::InvalidDropInstructionPlan);
    }
    Ok(())
}

fn build_published_vector_drop_instructions_unchecked(
    descriptor: &PublishedVectorDropDescriptor,
    ownership: &[VectorManagedDestinationOwnership],
) -> Result<Box<[PublishedVectorDropInstruction]>, PublishedVectorDropError> {
    // Kept separate so validation reconstructs rather than trusting a stored
    // instruction stream. It performs only preflight arithmetic.
    build_published_vector_drop_instructions(descriptor, ownership)
}

/// True when no ownership state or cleanup changed since `prepared` was cloned.
/// The frame's local borrow-root set is fixed when the frame is created, so
/// these two public fields are all of its mutable state.
fn same_ownership_frame(current: &OwnershipFrame, prepared: &OwnershipFrame) -> bool {
    current.states == prepared.states && current.active_cleanup == prepared.active_cleanup
}

fn active_interior_borrow_count(
    provenance: &OwnershipProvenance,
    frame: &OwnershipFrame,
    owner: OwnershipAtomId,
) -> Result<u32, PublishedVectorDropError> {
    let mut count = 0_u32;
    for (atom, data) in provenance.atoms.iter() {
        let OwnershipAtomOrigin::Borrowed { region } = data.origin else {
            continue;
        };
        if !matches!(frame.state(atom), Ok(OwnershipAtomState::Borrowed { .. })) {
            continue;
        }
        if borrow_region_is_rooted_at(provenance, region, owner)? {
            count = count
                .checked_add(1)
                .ok_or(PublishedVectorDropError::LiveInteriorBorrow)?;
        }
    }
    Ok(count)
}

fn borrow_region_is_rooted_at(
    provenance: &OwnershipProvenance,
    mut region: BorrowRegionId,
    owner: OwnershipAtomId,
) -> Result<bool, PublishedVectorDropError> {
    loop {
        let record = provenance
            .regions
            .get(region)
            .ok_or(ProvenanceError::UnknownRegion(region))?;
        if record.root == BorrowRoot::OwnedAtom(owner) {
            return Ok(true);
        }
        let Some(parent) = record.parent.expand() else {
            return Ok(false);
        };
        region = parent;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VectorRootAccess {
    UniqueOwned,
    SharedOrBorrowed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum VectorDestructiveAccessError {
    #[error("destructive vector access requires a unique owned root")]
    UniqueOwnershipRequired,
    #[error("destructive vector access is forbidden while an interior borrow is live")]
    LiveInteriorBorrow,
}

/// Implements `impl:COLL-VECTOR-MUTABLE-ALIAS-FIREWALL`.
/// Validates `impl:COLL-VECTOR-MUTABLE-ALIAS-FIREWALL-VALIDATOR`.
pub fn validate_destructive_vector_access(
    root: VectorRootAccess,
    active_interior_borrows: u32,
) -> Result<(), VectorDestructiveAccessError> {
    if root != VectorRootAccess::UniqueOwned {
        return Err(VectorDestructiveAccessError::UniqueOwnershipRequired);
    }
    if active_interior_borrows != 0 {
        return Err(VectorDestructiveAccessError::LiveInteriorBorrow);
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedElementDropLoadPlan {
    pub element_stride: u32,
    pub component_offset: u32,
    pub machine_type: LirType,
    pub load_size: u32,
    pub proven_alignment: u32,
    pub drop_operation: ManagedElementDropOperationIdentity,
}

impl VectorElementOwnershipPlan {
    /// Returns descriptor inputs for V2.3C. Stride locates the element,
    /// component offset locates the field, machine type fixes load width, and
    /// classifier alignment is the only legal load-alignment authority.
    pub fn managed_drop_loads(
        &self,
        layout: &VectorElementLayout,
    ) -> Result<Box<[ManagedElementDropLoadPlan]>, VectorElementOwnershipPlanError> {
        if self.element_layout_fingerprint != layout.stable_fingerprint {
            return Err(VectorElementOwnershipPlanError::ManagedDirectLayoutRequired);
        }
        Ok(self
            .managed_components
            .iter()
            .map(|component| ManagedElementDropLoadPlan {
                element_stride: layout.stride,
                component_offset: component.physical_offset,
                machine_type: component.machine_type,
                load_size: component.component_size,
                proven_alignment: component.required_alignment,
                drop_operation: component.drop_operation,
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::lowering_plan::RepresentationId;
    use crate::compiler::representation_classifier::RepresentationClassifier;
    use crate::compiler::target_layout::SelectedTarget;
    use crate::compiler::vector_element_layout::{
        VectorElementEvidence, checked_vector_allocation, derive_vector_element_layout,
    };
    use crate::lir::ids::ValueId;
    use crate::lir::module::RepresentationTable;
    use crate::lir::provenance::{BorrowOrigin, OwnershipAtomSource, OwnershipFrame};
    use crate::pcg::ids::CallableEntrySignatureId;
    use crate::structure_graph::{ConcreteStructure, StructureGraph};
    use smallvec::smallvec;

    struct CallableFixture {
        target: SelectedTarget,
        representations: RepresentationTable,
        representation: RepresentationId,
        semantic_structure: crate::pcg::ids::StructureId,
        layout: VectorElementLayout,
        plan: VectorElementOwnershipPlan,
    }

    fn callable_fixture(unrelated: u32) -> CallableFixture {
        let target = SelectedTarget::bootstrap_host();
        let mut structures = StructureGraph::new();
        for _ in 0..unrelated {
            structures.nodes.push(ConcreteStructure::Unit);
        }
        let semantic_structure = structures.nodes.push(ConcreteStructure::Closure);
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
            semantic_structure,
            representation,
            &structures,
            &representations,
            &target,
            VectorElementEvidence::Static,
        )
        .unwrap();
        let plan = derive_vector_element_ownership_plan(&layout, &representations).unwrap();
        CallableFixture {
            target,
            representations,
            representation,
            semantic_structure,
            layout,
            plan,
        }
    }

    #[test]
    fn callable_plan_owns_only_the_classifier_derived_environment_component() {
        let fixture = callable_fixture(0);
        assert_eq!(
            fixture.layout.ownership,
            VectorElementOwnershipProfile::ManagedDirect {
                managed_component_count: 1
            }
        );
        assert_eq!(fixture.layout.components.len(), 2);
        assert_eq!(fixture.layout.components[0].ty, LirType::FunctionRef);
        assert_eq!(fixture.plan.managed_components.len(), 1);
        let environment = &fixture.plan.managed_components[0];
        assert_eq!(environment.semantic_path.as_ref(), [1]);
        assert_eq!(environment.machine_type, LirType::EnvironmentRef);
        assert_eq!(
            environment.component_size,
            fixture.target.layout().pointer_size
        );
        assert_eq!(
            environment.required_alignment,
            fixture.target.layout().pointer_alignment
        );
        assert_eq!(environment.ownership_class, OwnershipClass::Managed);
        assert_eq!(
            environment.drop_operation,
            ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1
        );
        let loads = fixture.plan.managed_drop_loads(&fixture.layout).unwrap();
        assert_eq!(loads.len(), 1);
        assert_eq!(loads[0].element_stride, fixture.layout.stride);
        assert_eq!(loads[0].component_offset, environment.physical_offset);
        assert_eq!(loads[0].load_size, fixture.target.layout().pointer_size);
        assert!(
            !fixture
                .plan
                .managed_components
                .iter()
                .any(|component| { component.machine_type == LirType::FunctionRef })
        );
    }

    #[test]
    fn managed_alignment_requires_base_offset_and_every_element_stride() {
        let fixture = callable_fixture(0);
        let mut bad_base = fixture.layout.clone();
        bad_base.alignment = fixture.target.layout().pointer_alignment / 2;
        assert_eq!(
            derive_vector_element_ownership_plan(&bad_base, &fixture.representations),
            Err(VectorElementOwnershipPlanError::ManagedComponentBaseAlignmentInsufficient)
        );

        let mut bad_offset = fixture.layout.clone();
        bad_offset.components[1].offset += 1;
        assert_eq!(
            derive_vector_element_ownership_plan(&bad_offset, &fixture.representations),
            Err(VectorElementOwnershipPlanError::ManagedComponentOffsetMisaligned)
        );

        let mut bad_stride = fixture.layout.clone();
        bad_stride.stride += 1;
        assert_eq!(
            derive_vector_element_ownership_plan(&bad_stride, &fixture.representations),
            Err(VectorElementOwnershipPlanError::ManagedComponentStrideMisaligned)
        );
    }

    #[test]
    fn layout_ownership_and_drop_identities_are_stable_across_local_arenas() {
        let first = callable_fixture(0);
        let second = callable_fixture(3);
        assert_ne!(first.semantic_structure, second.semantic_structure);
        assert_ne!(first.representation, second.representation);
        assert_eq!(
            first.layout.canonical_encoding,
            second.layout.canonical_encoding
        );
        assert_eq!(
            first.layout.stable_fingerprint,
            second.layout.stable_fingerprint
        );
        assert_eq!(
            first.plan.canonical_encoding,
            second.plan.canonical_encoding
        );
        assert_eq!(
            first.plan.stable_fingerprint,
            second.plan.stable_fingerprint
        );
        assert_eq!(first.plan.drop_glue, second.plan.drop_glue);
        assert_eq!(
            first.plan.managed_components,
            second.plan.managed_components
        );

        let mut cache = crate::compiler::vector_element_layout::VectorElementLayoutCache::default();
        let cold = cache.intern(first.layout).unwrap();
        let warm = cache.intern(second.layout).unwrap();
        assert!(
            Arc::ptr_eq(&cold, &warm),
            "local arena IDs must not participate in stable layout interning"
        );
    }

    #[test]
    fn plan_cache_compares_canonical_bytes_on_a_digest_match() {
        let fixture = callable_fixture(0);
        let mut cache = VectorElementOwnershipPlanCache::default();
        cache.intern(fixture.plan.clone()).unwrap();
        let mut collision = fixture.plan;
        let mut bytes = collision.canonical_encoding.to_vec();
        bytes.push(0xff);
        collision.canonical_encoding = bytes.into_boxed_slice();
        assert_eq!(
            cache.intern(collision).unwrap_err(),
            VectorElementOwnershipPlanError::FingerprintCollision
        );
    }

    #[test]
    fn plan_integrity_reconstructs_nested_layout_identity() {
        let fixture = callable_fixture(0);
        assert_eq!(
            fixture
                .plan
                .validate_integrity(&fixture.layout, &fixture.representations),
            Ok(())
        );

        let mut corrupt = fixture.plan.clone();
        corrupt.element_layout_canonical_encoding[0] ^= 1;
        assert_eq!(
            corrupt.validate_integrity(&fixture.layout, &fixture.representations),
            Err(VectorElementOwnershipPlanError::ElementLayoutIdentityMismatch)
        );

        let mut corrupt = fixture.plan;
        corrupt.canonical_encoding[0] ^= 1;
        assert_eq!(
            corrupt.validate_integrity(&fixture.layout, &fixture.representations),
            Err(VectorElementOwnershipPlanError::CorruptStableIdentity)
        );
    }

    #[test]
    fn indirect_unsized_and_dynamic_managed_layouts_fail_closed() {
        let target = SelectedTarget::bootstrap_host();
        let mut structures = StructureGraph::new();
        let closure = structures.nodes.push(ConcreteStructure::Closure);
        let mut representations = RepresentationTable::bootstrap(target.layout()).unwrap();
        let callable = representations
            .push_callable(CallableEntrySignatureId::from_u32(0), target.layout())
            .unwrap();
        assert_eq!(
            derive_vector_element_layout(
                closure,
                callable,
                &structures,
                &representations,
                &target,
                VectorElementEvidence::Dynamic,
            ),
            Err(VectorElementLayoutError::DynamicElementEvidenceNotSupported)
        );

        let unit = structures.nodes.push(ConcreteStructure::Unit);
        let unit_representation = RepresentationClassifier::classify_vector_element(
            unit,
            &structures,
            &mut representations,
            target.layout(),
        )
        .unwrap();
        assert_eq!(
            derive_vector_element_layout(
                unit,
                unit_representation,
                &structures,
                &representations,
                &target,
                VectorElementEvidence::Static,
            ),
            Err(VectorElementLayoutError::UnsizedElementNotSupported)
        );

        let scalar = structures.nodes.push(ConcreteStructure::Scalar(
            crate::structure_graph::ScalarStructure::I64,
        ));
        let triple = structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec![scalar, scalar, scalar],
        });
        let triple_representation = RepresentationClassifier::classify_vector_element(
            triple,
            &structures,
            &mut representations,
            target.layout(),
        )
        .unwrap();
        assert_eq!(
            derive_vector_element_layout(
                triple,
                triple_representation,
                &structures,
                &representations,
                &target,
                VectorElementEvidence::Static,
            ),
            Err(VectorElementLayoutError::IndirectElementNotYetSupported)
        );

        let second_callable = representations
            .push_callable(CallableEntrySignatureId::from_u32(1), target.layout())
            .unwrap();
        let two_managed = representations
            .push_aggregate(
                smallvec![LirType::EnvironmentRef, LirType::EnvironmentRef],
                &[callable, second_callable],
                OwnershipClass::Managed,
                target.layout(),
            )
            .unwrap();
        let managed_pair = structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec![closure, closure],
        });
        assert_eq!(
            derive_vector_element_layout(
                managed_pair,
                two_managed,
                &structures,
                &representations,
                &target,
                VectorElementEvidence::Static,
            ),
            Err(VectorElementLayoutError::IndirectElementNotYetSupported)
        );
    }

    fn prepare_fixture() -> (
        CallableFixture,
        OwnershipProvenance,
        OwnershipFrame,
        PrepareVectorElementCommit,
        CheckedVectorAllocation,
        OwnershipAtomId,
    ) {
        let fixture = callable_fixture(0);
        let mut provenance = OwnershipProvenance::new();
        let atom =
            provenance.create_owned_atom(fixture.representation, OwnershipAtomSource::Parameter(0));
        let bundle = provenance.record_bundle(
            smallvec![ValueId::from_u32(0), ValueId::from_u32(1)],
            fixture.representation,
            Some(atom),
        );
        let mut frame = OwnershipFrame::from_provenance(&provenance);
        let cleanup = provenance
            .cleanup_plans
            .intern([CleanupAction::ReleaseAtom(atom)]);
        frame.active_cleanup = Some(cleanup).into();
        let allocation =
            checked_vector_allocation(2, &fixture.layout, fixture.target.layout()).unwrap();
        let request = PrepareVectorElementCommit {
            destination: RawTraversalDestinationId(7),
            expected_index: 0,
            source_bundle: bundle,
            source_atoms: Box::new([atom]),
            source_layout: fixture.layout.stable_fingerprint,
        };
        (fixture, provenance, frame, request, allocation, atom)
    }

    #[test]
    fn preparation_is_read_only_and_commit_has_one_atomic_success_state() {
        let (fixture, provenance, frame, request, allocation, atom) = prepare_fixture();
        let frame_before = frame.clone();
        let prepared = prepare_vector_element_commit(
            request,
            HeapTraversalDestinationState::Raw {
                destination: RawTraversalDestinationId(7),
                capacity: 2,
            },
            2,
            allocation,
            &fixture.layout,
            &fixture.plan,
            &provenance,
            &frame,
        )
        .unwrap();
        assert_eq!(frame.states, frame_before.states);
        assert_eq!(frame.active_cleanup, frame_before.active_cleanup);
        let committed = prepared.commit();
        assert_eq!(committed.source_atoms.as_ref(), [atom]);
        assert_eq!(committed.prior_initialized_prefix, InitializedPrefixId(0));
        assert_eq!(
            committed.published_initialized_prefix,
            InitializedPrefixId(1)
        );
    }

    #[test]
    fn preparation_failure_preserves_source_cleanup_and_prefix_inputs() {
        let (fixture, provenance, frame, mut request, allocation, atom) = prepare_fixture();
        request.expected_index = 1;
        let frame_before = frame.clone();
        let state = HeapTraversalDestinationState::Raw {
            destination: RawTraversalDestinationId(7),
            capacity: 2,
        };
        assert_eq!(
            prepare_vector_element_commit(
                request,
                state,
                2,
                allocation,
                &fixture.layout,
                &fixture.plan,
                &provenance,
                &frame,
            ),
            Err(PrepareVectorElementCommitError::PrefixMismatch)
        );
        assert_eq!(frame.states, frame_before.states);
        assert_eq!(frame.active_cleanup, frame_before.active_cleanup);
        assert!(matches!(
            frame.state(atom),
            Ok(OwnershipAtomState::Owned { .. })
        ));
        assert_eq!(
            state,
            HeapTraversalDestinationState::Raw {
                destination: RawTraversalDestinationId(7),
                capacity: 2
            }
        );
    }

    #[test]
    fn prepared_commit_token_has_a_consuming_abandon_terminal() {
        let (fixture, provenance, frame, request, allocation, _) = prepare_fixture();
        let prepared = prepare_vector_element_commit(
            request,
            HeapTraversalDestinationState::Raw {
                destination: RawTraversalDestinationId(7),
                capacity: 2,
            },
            2,
            allocation,
            &fixture.layout,
            &fixture.plan,
            &provenance,
            &frame,
        )
        .unwrap();
        prepared.abandon();
    }

    struct ManagedConstructionFixture {
        callable: CallableFixture,
        provenance: OwnershipProvenance,
        frame: OwnershipFrame,
        requests: Vec<PrepareVectorElementCommit>,
        atoms: Vec<OwnershipAtomId>,
        construction: ManagedVectorConstruction,
        descriptor: TraversalDescriptor,
    }

    fn managed_construction_fixture(
        length: u32,
        shared_environment_value: bool,
    ) -> ManagedConstructionFixture {
        managed_construction_fixture_with_unrelated(length, shared_environment_value, 0)
    }

    fn managed_construction_fixture_with_unrelated(
        length: u32,
        shared_environment_value: bool,
        unrelated: u32,
    ) -> ManagedConstructionFixture {
        let callable = callable_fixture(unrelated);
        let descriptor = TraversalDescriptor {
            id: TraversalDescriptorId(41),
            physical_component_count: callable.layout.components.len() as u16,
            permits_borrowed_elements: false,
        };
        let construction = ManagedVectorConstruction::allocate(
            descriptor,
            RawTraversalDestinationId(17),
            u64::from(length),
            true,
            u64::MAX,
            RawInitializationDebugPolicy::Uninitialized,
            &callable.layout,
            &callable.plan,
            callable.target.layout(),
        )
        .unwrap();
        let mut provenance = OwnershipProvenance::new();
        let mut atoms = Vec::new();
        let mut requests = Vec::new();
        for index in 0..length {
            let atom = provenance.create_owned_atom(
                callable.representation,
                OwnershipAtomSource::Parameter(index as u16),
            );
            let function = ValueId::from_u32(index * 2);
            let environment = ValueId::from_u32(if shared_environment_value {
                900
            } else {
                index * 2 + 1
            });
            let bundle = provenance.record_bundle_with_field_atoms(
                smallvec![function, environment],
                callable.representation,
                Some(atom),
                smallvec![None.into(), Some(atom).into()],
            );
            atoms.push(atom);
            requests.push(PrepareVectorElementCommit {
                destination: RawTraversalDestinationId(17),
                expected_index: index,
                source_bundle: bundle,
                source_atoms: Box::new([atom]),
                source_layout: callable.layout.stable_fingerprint,
            });
        }
        let mut frame = OwnershipFrame::from_provenance(&provenance);
        frame.active_cleanup = Some(
            provenance
                .cleanup_plans
                .intern(atoms.iter().copied().map(CleanupAction::ReleaseAtom)),
        )
        .into();
        ManagedConstructionFixture {
            callable,
            provenance,
            frame,
            requests,
            atoms,
            construction,
            descriptor,
        }
    }

    fn commit_all(fixture: &mut ManagedConstructionFixture) {
        for request in fixture.requests.clone() {
            let prepared = fixture
                .construction
                .prepare_element(
                    request,
                    &fixture.callable.layout,
                    &fixture.callable.plan,
                    &fixture.provenance,
                    &fixture.frame,
                )
                .unwrap();
            fixture
                .construction
                .commit_element(
                    prepared.commit(),
                    &fixture.callable.layout,
                    &fixture.callable.plan,
                    &mut fixture.provenance,
                    &mut fixture.frame,
                )
                .unwrap();
        }
    }

    struct PublishedDropFixture {
        callable: CallableFixture,
        provenance: OwnershipProvenance,
        frame: OwnershipFrame,
        owner: OwnershipAtomId,
        vector: PublishedManagedVector,
    }

    fn published_drop_fixture(
        length: u32,
        pointer_bits: Box<[u64]>,
        unrelated: u32,
    ) -> PublishedDropFixture {
        let mut construction =
            managed_construction_fixture_with_unrelated(length, false, unrelated);
        commit_all(&mut construction);
        let proof = construction
            .construction
            .prepare_publication(
                construction.descriptor.id,
                &construction.callable.layout,
                &construction.callable.plan,
            )
            .unwrap();
        construction.construction.publish(proof).unwrap();
        let owner = construction.provenance.create_owned_atom(
            construction.callable.representation,
            OwnershipAtomSource::CallResult,
        );
        let OwnershipAtomOrigin::Owned { token, .. } = construction.provenance.atoms[owner].origin
        else {
            unreachable!()
        };
        construction.frame.states[owner] = Some(OwnershipAtomState::Owned { token });
        construction.frame.active_cleanup = Some(
            construction
                .provenance
                .cleanup_plans
                .intern([CleanupAction::ReleaseAtom(owner)]),
        )
        .into();
        let vector = construction
            .construction
            .into_published_managed_vector(
                owner,
                (0..length).map(|index| 0x1000 + u64::from(index)).collect(),
                pointer_bits,
                &construction.callable.layout,
                &construction.callable.plan,
                construction.callable.target.layout(),
            )
            .unwrap();
        PublishedDropFixture {
            callable: construction.callable,
            provenance: construction.provenance,
            frame: construction.frame,
            owner,
            vector,
        }
    }

    fn prepare_and_execute_drop(fixture: &mut PublishedDropFixture) {
        let prepared = fixture
            .vector
            .prepare_drop(
                VectorRootAccess::UniqueOwned,
                &fixture.callable.layout,
                &fixture.callable.plan,
                fixture.callable.target.layout(),
                &mut fixture.provenance,
                &fixture.frame,
            )
            .unwrap();
        fixture
            .vector
            .execute_drop(prepared, &fixture.provenance, &mut fixture.frame)
            .unwrap();
        fixture
            .vector
            .validate_destroyed_state(&fixture.provenance, &fixture.frame)
            .unwrap();
    }

    fn borrow_callable(
        fixture: &mut PublishedDropFixture,
        index: u32,
    ) -> Result<BorrowedVectorElementProjection, ManagedVectorGetError> {
        fixture.vector.borrow_callable_element(
            index,
            &fixture.callable.layout,
            &fixture.callable.plan,
            &fixture.callable.representations,
            fixture.callable.target.layout(),
            &mut fixture.provenance,
            &mut fixture.frame,
        )
    }

    fn promote_callable(
        fixture: &mut PublishedDropFixture,
        projection: &BorrowedVectorElementProjection,
    ) -> Result<PromotedBorrowedCallable, BorrowedCallablePromotionError> {
        let prepared = fixture.vector.prepare_borrowed_callable_promotion(
            projection,
            &fixture.callable.layout,
            &fixture.provenance,
            &fixture.frame,
        )?;
        fixture.vector.promote_borrowed_callable(
            prepared,
            &mut fixture.provenance,
            &mut fixture.frame,
        )
    }

    fn borrow_flow_identity(
        fixture: &PublishedDropFixture,
        root: u16,
        lifetime_region: u16,
    ) -> VectorBorrowFlowIdentity {
        VectorBorrowFlowIdentity {
            root,
            semantic_component_path: Box::new([1]),
            element_layout_fingerprint: fixture.callable.layout.stable_fingerprint,
            ownership_plan_fingerprint: fixture.callable.plan.stable_fingerprint,
            lifetime_region,
        }
    }

    #[test]
    fn managed_allocation_proves_complete_header_payload_and_target_limits() {
        let fixture = callable_fixture(0);
        let allocation = checked_managed_vector_allocation(
            3,
            &fixture.layout,
            fixture.target.layout(),
            u64::MAX,
        )
        .unwrap();
        assert!(allocation.payload_offset >= VECTOR_RUNTIME_HEADER_BYTES);
        assert_eq!(
            allocation.payload_offset % u64::from(fixture.layout.alignment),
            0
        );
        assert_eq!(
            allocation.payload_bytes,
            3 * u64::from(fixture.layout.stride)
        );
        assert!(
            allocation.allocation_bytes >= allocation.payload_offset + allocation.payload_bytes
        );
        assert_eq!(
            checked_managed_vector_allocation(
                3,
                &fixture.layout,
                fixture.target.layout(),
                allocation.allocation_bytes - 1,
            ),
            Err(ManagedVectorAllocationError::VectorAllocationExceedsAllocatorLimit)
        );
        assert_eq!(
            checked_managed_vector_allocation(
                u64::MAX,
                &fixture.layout,
                fixture.target.layout(),
                u64::MAX,
            ),
            Err(ManagedVectorAllocationError::VectorPayloadSizeOverflow)
        );
    }

    #[test]
    fn empty_managed_vector_publishes_without_source_ownership() {
        let mut fixture = managed_construction_fixture(0, false);
        let proof = fixture
            .construction
            .prepare_publication(
                fixture.descriptor.id,
                &fixture.callable.layout,
                &fixture.callable.plan,
            )
            .unwrap();
        fixture.construction.publish(proof).unwrap();
        assert_eq!(fixture.construction.initialized_prefix(), 0);
        assert!(fixture.construction.vector_owned().is_empty());
        assert!(fixture.construction.consumed_source_atoms().is_empty());
        assert_eq!(
            fixture.construction.state(),
            HeapTraversalDestinationState::Published
        );
    }

    #[test]
    fn one_callable_commit_is_store_then_prefix_and_one_atomic_move() {
        let mut fixture = managed_construction_fixture(1, false);
        commit_all(&mut fixture);
        assert_eq!(fixture.construction.initialized_prefix(), 1);
        assert_eq!(fixture.construction.vector_owned().len(), 1);
        assert!(fixture.construction.retained_children().is_empty());
        assert!(matches!(
            fixture.frame.state(fixture.atoms[0]).unwrap(),
            OwnershipAtomState::Consumed {
                site: OwnershipUseSite::VectorElementCommit { index: 0, .. }
            }
        ));
        let region = &fixture.construction.commit_regions()[0];
        assert_eq!(
            region.steps.len(),
            fixture.callable.layout.components.len() + 1
        );
        assert!(matches!(
            region.steps.last(),
            Some(ManagedVectorCommitStep::PublishInitializedPrefix {
                prior: InitializedPrefixId(0),
                published: InitializedPrefixId(1)
            })
        ));
        assert!(region.steps.iter().all(|step| !matches!(
            step,
            ManagedVectorCommitStep::Store(store)
                if store.machine_type == LirType::FunctionRef && store.managed
        )));
        assert!(region.steps.iter().any(|step| matches!(
            step,
            ManagedVectorCommitStep::Store(store)
                if store.machine_type == LirType::EnvironmentRef && store.managed
        )));
    }

    #[test]
    fn three_callable_commits_advance_strict_prefix_and_keep_atoms_distinct() {
        let mut fixture = managed_construction_fixture(3, false);
        commit_all(&mut fixture);
        assert_eq!(fixture.construction.initialized_prefix(), 3);
        assert_eq!(fixture.construction.vector_owned().len(), 3);
        assert_eq!(
            fixture
                .construction
                .vector_owned()
                .iter()
                .map(|owned| owned.index)
                .collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
        assert!(fixture.atoms.iter().all(|atom| matches!(
            fixture.frame.state(*atom).unwrap(),
            OwnershipAtomState::Consumed { .. }
        )));
        let proof = fixture
            .construction
            .prepare_publication(
                fixture.descriptor.id,
                &fixture.callable.layout,
                &fixture.callable.plan,
            )
            .unwrap();
        fixture.construction.publish(proof).unwrap();
        assert_eq!(
            fixture.construction.state(),
            HeapTraversalDestinationState::Published
        );
    }

    #[test]
    fn equal_environment_values_through_distinct_atoms_never_coalesce() {
        let mut fixture = managed_construction_fixture(2, true);
        assert_ne!(fixture.atoms[0], fixture.atoms[1]);
        let first_bundle = &fixture.provenance.bundles[fixture.requests[0].source_bundle];
        let second_bundle = &fixture.provenance.bundles[fixture.requests[1].source_bundle];
        assert_eq!(first_bundle.values[1], second_bundle.values[1]);
        commit_all(&mut fixture);
        assert_ne!(
            fixture.construction.vector_owned()[0].source_atom,
            fixture.construction.vector_owned()[1].source_atom
        );
        assert_ne!(
            fixture.construction.vector_owned()[0].vector_child,
            fixture.construction.vector_owned()[1].vector_child
        );
    }

    #[test]
    fn unpublished_managed_vector_rejects_every_observer() {
        let mut fixture = managed_construction_fixture(1, false);
        for observer in [
            ManagedVectorObserver::OrdinaryVectorConsumer,
            ManagedVectorObserver::ReturnValue,
            ManagedVectorObserver::CallArgument,
            ManagedVectorObserver::NativeArtifactHandle,
            ManagedVectorObserver::BorrowProjection,
            ManagedVectorObserver::PublishedVectorDrop,
        ] {
            assert_eq!(
                fixture.construction.validate_observer_access(observer),
                Err(ManagedVectorObserverError::UnpublishedVectorStorage)
            );
        }
        commit_all(&mut fixture);
        let proof = fixture
            .construction
            .prepare_publication(
                fixture.descriptor.id,
                &fixture.callable.layout,
                &fixture.callable.plan,
            )
            .unwrap();
        fixture.construction.publish(proof).unwrap();
        assert_eq!(
            fixture
                .construction
                .validate_observer_access(ManagedVectorObserver::ReturnValue),
            Ok(())
        );
    }

    #[test]
    fn allocation_and_preparation_failures_preserve_all_source_ownership() {
        let callable = callable_fixture(0);
        let descriptor = TraversalDescriptor {
            id: TraversalDescriptorId(51),
            physical_component_count: callable.layout.components.len() as u16,
            permits_borrowed_elements: false,
        };
        assert_eq!(
            ManagedVectorConstruction::allocate(
                descriptor,
                RawTraversalDestinationId(22),
                1,
                false,
                u64::MAX,
                RawInitializationDebugPolicy::Uninitialized,
                &callable.layout,
                &callable.plan,
                callable.target.layout(),
            )
            .unwrap_err(),
            ManagedVectorConstructionError::Capability(
                HeapTraversalCapabilityError::AllocationFailed
            )
        );

        let mut fixture = managed_construction_fixture(2, false);
        let frame_before = fixture.frame.clone();
        let construction_before = fixture.construction.clone();
        let mut invalid = fixture.requests[0].clone();
        invalid.expected_index = 1;
        assert!(matches!(
            fixture.construction.prepare_element(
                invalid,
                &fixture.callable.layout,
                &fixture.callable.plan,
                &fixture.provenance,
                &fixture.frame,
            ),
            Err(ManagedVectorConstructionError::Preparation(
                PrepareVectorElementCommitError::PrefixMismatch
            ))
        ));
        assert_eq!(fixture.frame.states, frame_before.states);
        assert_eq!(fixture.frame.active_cleanup, frame_before.active_cleanup);
        assert_eq!(fixture.construction, construction_before);
        assert!(fixture.atoms.iter().all(|atom| matches!(
            fixture.frame.state(*atom).unwrap(),
            OwnershipAtomState::Owned { .. }
        )));

        assert_eq!(
            fixture
                .construction
                .fail_and_destroy(73, fixture.descriptor.id, 0)
                .unwrap(),
            73
        );
        assert!(!fixture.construction.events().iter().any(|event| matches!(
            event,
            NormalizedTraversalEvent::TraversalReleaseElement { .. }
        )));
    }

    #[test]
    fn tampered_commit_region_fails_before_prefix_or_ownership_changes() {
        let mut fixture = managed_construction_fixture(1, false);
        let prepared = fixture
            .construction
            .prepare_element(
                fixture.requests[0].clone(),
                &fixture.callable.layout,
                &fixture.callable.plan,
                &fixture.provenance,
                &fixture.frame,
            )
            .unwrap();
        let mut commit = prepared.commit();
        let ManagedVectorCommitStep::Store(first) = &mut commit.region.steps[0] else {
            unreachable!()
        };
        first.destination_offset += 1;
        let frame_before = fixture.frame.clone();
        let construction_before = fixture.construction.clone();
        assert_eq!(
            fixture.construction.commit_element(
                commit,
                &fixture.callable.layout,
                &fixture.callable.plan,
                &mut fixture.provenance,
                &mut fixture.frame,
            ),
            Err(ManagedVectorConstructionError::CommitRegion(
                ManagedVectorCommitRegionError::ComponentStoreContractMismatch
            ))
        );
        assert_eq!(fixture.frame.states, frame_before.states);
        assert_eq!(fixture.frame.active_cleanup, frame_before.active_cleanup);
        assert_eq!(fixture.construction, construction_before);
    }

    #[test]
    fn prefix_cleanup_releases_exact_committed_environment_components() {
        let mut fixture = managed_construction_fixture(3, false);
        let prepared = fixture
            .construction
            .prepare_element(
                fixture.requests[0].clone(),
                &fixture.callable.layout,
                &fixture.callable.plan,
                &fixture.provenance,
                &fixture.frame,
            )
            .unwrap();
        fixture
            .construction
            .commit_element(
                prepared.commit(),
                &fixture.callable.layout,
                &fixture.callable.plan,
                &mut fixture.provenance,
                &mut fixture.frame,
            )
            .unwrap();
        let released_child = fixture.construction.vector_owned()[0].vector_child;
        assert_eq!(
            fixture
                .construction
                .fail_and_destroy(91, fixture.descriptor.id, 1)
                .unwrap(),
            91
        );
        let releases = fixture
            .construction
            .events()
            .iter()
            .filter_map(|event| match event {
                NormalizedTraversalEvent::TraversalReleaseElement { index, child, .. } => {
                    Some((*index, *child))
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(releases, vec![(0, released_child)]);
        assert!(fixture.construction.vector_owned().is_empty());
        assert!(matches!(
            fixture.frame.state(fixture.atoms[0]).unwrap(),
            OwnershipAtomState::Consumed { .. }
        ));
        assert!(fixture.atoms[1..].iter().all(|atom| matches!(
            fixture.frame.state(*atom).unwrap(),
            OwnershipAtomState::Owned { .. }
        )));
        let cleanup = &fixture.provenance.cleanup_plans.entries
            [fixture.frame.active_cleanup.expand().unwrap()];
        assert_eq!(
            cleanup.actions.as_slice(),
            &[
                CleanupAction::ReleaseAtom(fixture.atoms[1]),
                CleanupAction::ReleaseAtom(fixture.atoms[2])
            ]
        );
        assert_eq!(
            fixture
                .construction
                .validate_observer_access(ManagedVectorObserver::ReturnValue),
            Err(ManagedVectorObserverError::DestroyedVectorStorage)
        );
    }

    #[test]
    fn publication_preparation_failure_cleans_the_complete_prefix() {
        let mut fixture = managed_construction_fixture(2, false);
        commit_all(&mut fixture);
        assert_eq!(
            fixture.construction.prepare_publication(
                TraversalDescriptorId(fixture.descriptor.id.0 + 1),
                &fixture.callable.layout,
                &fixture.callable.plan,
            ),
            Err(ManagedVectorConstructionError::StalePublicationProof)
        );
        fixture
            .construction
            .fail_and_destroy(19, fixture.descriptor.id, 2)
            .unwrap();
        let release_indexes = fixture
            .construction
            .events()
            .iter()
            .filter_map(|event| match event {
                NormalizedTraversalEvent::TraversalReleaseElement { index, .. } => Some(*index),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(release_indexes, vec![0, 1]);
    }

    #[test]
    fn stale_tokens_and_inexact_cleanup_fail_closed() {
        let mut fixture = managed_construction_fixture(2, false);
        let first = fixture
            .construction
            .prepare_element(
                fixture.requests[0].clone(),
                &fixture.callable.layout,
                &fixture.callable.plan,
                &fixture.provenance,
                &fixture.frame,
            )
            .unwrap()
            .commit();
        let stale = CommitVectorElement {
            destination: first.destination,
            index: first.index,
            source_bundle: first.source_bundle,
            source_atoms: first.source_atoms.clone(),
            ownership_plan: first.ownership_plan,
            prior_initialized_prefix: first.prior_initialized_prefix,
            published_initialized_prefix: first.published_initialized_prefix,
            region: first.region.clone(),
        };
        fixture
            .construction
            .commit_element(
                first,
                &fixture.callable.layout,
                &fixture.callable.plan,
                &mut fixture.provenance,
                &mut fixture.frame,
            )
            .unwrap();
        assert_eq!(
            fixture.construction.commit_element(
                stale,
                &fixture.callable.layout,
                &fixture.callable.plan,
                &mut fixture.provenance,
                &mut fixture.frame,
            ),
            Err(ManagedVectorConstructionError::StalePreparedCommit)
        );

        let second = fixture
            .construction
            .prepare_element(
                fixture.requests[1].clone(),
                &fixture.callable.layout,
                &fixture.callable.plan,
                &fixture.provenance,
                &fixture.frame,
            )
            .unwrap()
            .commit();
        fixture.frame.active_cleanup =
            Some(fixture.provenance.cleanup_plans.intern(std::iter::empty())).into();
        assert_eq!(
            fixture.construction.commit_element(
                second,
                &fixture.callable.layout,
                &fixture.callable.plan,
                &mut fixture.provenance,
                &mut fixture.frame,
            ),
            Err(ManagedVectorConstructionError::SourceCleanupObligationMismatch)
        );
        assert_eq!(fixture.construction.initialized_prefix(), 1);
        assert!(matches!(
            fixture.frame.state(fixture.atoms[1]).unwrap(),
            OwnershipAtomState::Owned { .. }
        ));
    }

    #[test]
    fn bounded_construction_states_preserve_atomic_ownership_invariants() {
        for length in 0..=2 {
            let mut fixture = managed_construction_fixture(length, false);
            fixture.construction.validate_abstract_state().unwrap();
            for request in fixture.requests.clone() {
                let prepared = fixture
                    .construction
                    .prepare_element(
                        request,
                        &fixture.callable.layout,
                        &fixture.callable.plan,
                        &fixture.provenance,
                        &fixture.frame,
                    )
                    .unwrap();
                fixture.construction.validate_abstract_state().unwrap();
                fixture
                    .construction
                    .commit_element(
                        prepared.commit(),
                        &fixture.callable.layout,
                        &fixture.callable.plan,
                        &mut fixture.provenance,
                        &mut fixture.frame,
                    )
                    .unwrap();
                fixture.construction.validate_abstract_state().unwrap();
            }
            let proof = fixture
                .construction
                .prepare_publication(
                    fixture.descriptor.id,
                    &fixture.callable.layout,
                    &fixture.callable.plan,
                )
                .unwrap();
            fixture.construction.publish(proof).unwrap();
            fixture.construction.validate_abstract_state().unwrap();
        }

        let fixture = managed_construction_fixture(1, false);
        let mut impossible = fixture.construction.clone();
        impossible
            .vector_owned
            .push(VectorManagedDestinationOwnership {
                index: 0,
                source_atom: fixture.atoms[0],
                vector_child: 1,
                managed_component_path: Box::new([1]),
            });
        assert_eq!(
            impossible.validate_abstract_state(),
            Err(ManagedVectorAbstractStateError::PrefixOwnershipMismatch)
        );
    }

    #[test]
    fn published_vector_drop_descriptor_is_classifier_derived_and_complete() {
        let fixture = published_drop_fixture(2, Box::new([0x1000, 0x2000]), 0);
        let descriptor = fixture.vector.descriptor();
        assert_eq!(descriptor.element_count, 2);
        assert_eq!(descriptor.element_stride, fixture.callable.layout.stride);
        assert_eq!(
            descriptor.element_layout_fingerprint,
            fixture.callable.layout.stable_fingerprint
        );
        assert_eq!(
            descriptor.ownership_plan_fingerprint,
            fixture.callable.plan.stable_fingerprint
        );
        assert_eq!(descriptor.managed_components.len(), 1);
        let component = &descriptor.managed_components[0];
        assert_eq!(component.semantic_path.as_ref(), [1]);
        assert_eq!(component.machine_type, LirType::EnvironmentRef);
        assert_eq!(
            component.component_size,
            fixture.callable.target.layout().pointer_size
        );
        assert_eq!(
            component.required_alignment,
            fixture.callable.target.layout().pointer_alignment
        );
        assert!(
            !descriptor
                .managed_components
                .iter()
                .any(|candidate| candidate.machine_type == LirType::FunctionRef)
        );
        validate_published_vector_drop_descriptor(
            descriptor,
            &fixture.callable.layout,
            &fixture.callable.plan,
            fixture.callable.target.layout(),
        )
        .unwrap();
    }

    #[test]
    fn empty_published_vector_drops_with_one_free_and_zero_releases() {
        let mut fixture = published_drop_fixture(0, Box::new([]), 0);
        prepare_and_execute_drop(&mut fixture);
        assert_eq!(fixture.vector.state(), PublishedVectorDropState::Destroyed);
        assert_eq!(
            fixture.vector.events(),
            &[PublishedVectorDropInstruction::FreeAllocation {
                allocation_size: fixture.vector.descriptor().allocation_size,
                allocation_alignment: fixture.vector.descriptor().allocation_alignment,
            }]
        );
        assert!(matches!(
            fixture.frame.state(fixture.owner).unwrap(),
            OwnershipAtomState::Consumed {
                site: OwnershipUseSite::PublishedVectorDrop { .. }
            }
        ));
    }

    #[test]
    fn one_published_callable_releases_only_environment_then_frees() {
        let mut fixture = published_drop_fixture(1, Box::new([0xfeed_beef]), 0);
        let expected_child = fixture.vector.vector_owned()[0].vector_child;
        let expected_source = fixture.vector.vector_owned()[0].source_atom;
        let descriptor = fixture.vector.descriptor().clone();
        prepare_and_execute_drop(&mut fixture);
        assert_eq!(fixture.vector.events().len(), 3);
        assert!(matches!(
            fixture.vector.events()[0],
            PublishedVectorDropInstruction::LoadManagedComponent {
                element_index: 0,
                component_ordinal: 0,
                address_offset,
                machine_type: LirType::EnvironmentRef,
                load_size,
                proven_alignment,
            } if address_offset == descriptor.payload_offset
                + u64::from(descriptor.managed_components[0].physical_offset)
                && load_size == descriptor.managed_components[0].component_size
                && proven_alignment == descriptor.managed_components[0].required_alignment
        ));
        assert!(matches!(
            fixture.vector.events()[1],
            PublishedVectorDropInstruction::ReleaseManagedComponent {
                element_index: 0,
                component_ordinal: 0,
                vector_child,
                source_atom,
                drop_operation: ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1,
            } if vector_child == expected_child && source_atom == expected_source
        ));
        assert!(matches!(
            fixture.vector.events()[2],
            PublishedVectorDropInstruction::FreeAllocation { .. }
        ));
    }

    #[test]
    fn published_drop_walks_elements_and_components_in_canonical_order() {
        let mut fixture = published_drop_fixture(3, Box::new([11, 22, 33]), 0);
        let expected_children = fixture
            .vector
            .vector_owned()
            .iter()
            .map(|owned| owned.vector_child)
            .collect::<Vec<_>>();
        prepare_and_execute_drop(&mut fixture);
        let releases = fixture
            .vector
            .events()
            .iter()
            .filter_map(|event| match event {
                PublishedVectorDropInstruction::ReleaseManagedComponent {
                    element_index,
                    component_ordinal,
                    vector_child,
                    ..
                } => Some((*element_index, *component_ordinal, *vector_child)),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(
            releases,
            vec![
                (0, 0, expected_children[0]),
                (1, 0, expected_children[1]),
                (2, 0, expected_children[2]),
            ]
        );
        assert_eq!(
            fixture
                .vector
                .events()
                .iter()
                .filter(|event| matches!(
                    event,
                    PublishedVectorDropInstruction::FreeAllocation { .. }
                ))
                .count(),
            1
        );
    }

    #[test]
    fn equal_environment_pointer_bits_keep_distinct_release_obligations() {
        let mut fixture = published_drop_fixture(2, Box::new([0x1234, 0x1234]), 0);
        assert_eq!(fixture.vector.environment_pointer_bits(), [0x1234, 0x1234]);
        let owned = fixture.vector.vector_owned();
        assert_ne!(owned[0].source_atom, owned[1].source_atom);
        assert_ne!(owned[0].vector_child, owned[1].vector_child);
        prepare_and_execute_drop(&mut fixture);
        let children = fixture
            .vector
            .events()
            .iter()
            .filter_map(|event| match event {
                PublishedVectorDropInstruction::ReleaseManagedComponent {
                    vector_child, ..
                } => Some(*vector_child),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(children.len(), 2);
        assert_ne!(children[0], children[1]);
    }

    #[test]
    fn published_drop_identity_is_stable_across_isolated_local_arenas() {
        let first = published_drop_fixture(2, Box::new([1, 2]), 0);
        let second = published_drop_fixture(2, Box::new([1, 2]), 5);
        assert_ne!(
            first.callable.representation,
            second.callable.representation
        );
        assert_ne!(
            first.callable.semantic_structure,
            second.callable.semantic_structure
        );
        assert_eq!(
            first.vector.descriptor().canonical_encoding,
            second.vector.descriptor().canonical_encoding
        );
        assert_eq!(
            first.vector.descriptor().stable_fingerprint,
            second.vector.descriptor().stable_fingerprint
        );
        assert_eq!(
            first.vector.descriptor().drop_glue_identity,
            second.vector.descriptor().drop_glue_identity
        );
        assert_eq!(
            first.vector.descriptor().managed_components,
            second.vector.descriptor().managed_components
        );
    }

    #[test]
    fn published_drop_descriptor_cache_fails_closed_on_digest_collision() {
        let fixture = published_drop_fixture(1, Box::new([7]), 0);
        let first = fixture.vector.descriptor().clone();
        let mut collision = first.clone();
        collision.canonical_encoding[0] ^= 0xff;
        let mut cache = PublishedVectorDropDescriptorCache::default();
        cache.intern(first).unwrap();
        assert_eq!(
            cache.intern(collision).unwrap_err(),
            PublishedVectorDropDescriptorError::StableHashCollision
        );
    }

    #[test]
    fn borrowed_vector_get_loads_exact_components_with_zero_rc() {
        let mut fixture = published_drop_fixture(2, Box::new([0x2000, 0x3000]), 0);
        let cleanup = fixture.frame.active_cleanup;
        let projection = borrow_callable(&mut fixture, 0).unwrap();
        assert_eq!(projection.borrow_root, BorrowRoot::OwnedAtom(fixture.owner));
        assert_eq!(projection.element_index, 0);
        assert_eq!(projection.function_ref_bits, 0x1000);
        assert_eq!(projection.environment_ref_bits, 0x2000);
        assert_eq!(
            projection.function_ref_component.semantic_path.as_ref(),
            [0]
        );
        assert_eq!(
            projection.environment_ref_component.semantic_path.as_ref(),
            [1]
        );
        assert_eq!(fixture.frame.active_cleanup, cleanup);
        assert_eq!(fixture.vector.borrow_events().len(), 3);
        assert!(matches!(
            fixture.vector.borrow_events()[0],
            ManagedVectorBorrowEvent::LoadComponent {
                element_index: 0,
                machine_type: LirType::FunctionRef,
                ..
            }
        ));
        assert!(matches!(
            fixture.vector.borrow_events()[1],
            ManagedVectorBorrowEvent::LoadComponent {
                element_index: 0,
                machine_type: LirType::EnvironmentRef,
                ..
            }
        ));
        assert!(matches!(
            fixture.vector.borrow_events()[2],
            ManagedVectorBorrowEvent::BorrowStart { .. }
        ));
        assert_eq!(
            fixture
                .vector
                .use_borrowed_callable(&projection, &fixture.provenance, &fixture.frame)
                .unwrap(),
            (0x1000, 0x2000)
        );
        fixture
            .vector
            .end_borrowed_callable(&projection, &fixture.provenance, &mut fixture.frame)
            .unwrap();
        assert!(fixture.vector.borrow_events().iter().all(|event| !matches!(
            event,
            ManagedVectorBorrowEvent::LoadComponent {
                machine_type: LirType::DroppingEnvironmentRef,
                ..
            }
        )));
    }

    #[test]
    fn multiple_immutable_vector_borrows_are_distinct_and_zero_rc() {
        let mut fixture = published_drop_fixture(2, Box::new([0x4444, 0x4444]), 0);
        let first = borrow_callable(&mut fixture, 0).unwrap();
        let repeated = borrow_callable(&mut fixture, 0).unwrap();
        let second = borrow_callable(&mut fixture, 1).unwrap();
        assert_ne!(
            first.borrowed_environment_atom,
            repeated.borrowed_environment_atom
        );
        assert_eq!(first.borrow_region, repeated.borrow_region);
        assert_ne!(first.borrow_region, second.borrow_region);
        assert_eq!(first.environment_ref_bits, second.environment_ref_bits);
        assert_eq!(
            active_interior_borrow_count(&fixture.provenance, &fixture.frame, fixture.owner)
                .unwrap(),
            3
        );
        for projection in [&first, &repeated, &second] {
            fixture
                .vector
                .use_borrowed_callable(projection, &fixture.provenance, &fixture.frame)
                .unwrap();
        }
        for projection in [&first, &repeated, &second] {
            fixture
                .vector
                .end_borrowed_callable(projection, &fixture.provenance, &mut fixture.frame)
                .unwrap();
        }
        assert_eq!(
            active_interior_borrow_count(&fixture.provenance, &fixture.frame, fixture.owner)
                .unwrap(),
            0
        );
    }

    #[test]
    fn vector_get_failures_publish_no_load_or_borrow_state() {
        let mut empty = published_drop_fixture(0, Box::new([]), 0);
        let empty_atoms = empty.provenance.atoms.len();
        assert_eq!(
            borrow_callable(&mut empty, 0).unwrap_err(),
            ManagedVectorGetError::VectorGetOutOfBounds
        );
        assert_eq!(empty.provenance.atoms.len(), empty_atoms);
        assert!(empty.vector.borrow_events().is_empty());

        let mut fixture = published_drop_fixture(1, Box::new([9]), 0);
        let atoms = fixture.provenance.atoms.len();
        assert_eq!(
            borrow_callable(&mut fixture, 1).unwrap_err(),
            ManagedVectorGetError::VectorGetOutOfBounds
        );
        assert_eq!(fixture.provenance.atoms.len(), atoms);
        assert!(fixture.vector.borrow_events().is_empty());

        let prepared = fixture
            .vector
            .prepare_drop(
                VectorRootAccess::UniqueOwned,
                &fixture.callable.layout,
                &fixture.callable.plan,
                fixture.callable.target.layout(),
                &mut fixture.provenance,
                &fixture.frame,
            )
            .unwrap();
        assert_eq!(
            borrow_callable(&mut fixture, 0).unwrap_err(),
            ManagedVectorGetError::VectorGetWrongVectorState
        );
        prepared.abandon(&mut fixture.vector).unwrap();
        assert!(fixture.vector.borrow_events().is_empty());
    }

    #[test]
    fn ended_borrow_rejects_use_and_allows_vector_drop() {
        let mut fixture = published_drop_fixture(1, Box::new([9]), 0);
        let projection = borrow_callable(&mut fixture, 0).unwrap();
        assert!(matches!(
            fixture.vector.prepare_drop(
                VectorRootAccess::UniqueOwned,
                &fixture.callable.layout,
                &fixture.callable.plan,
                fixture.callable.target.layout(),
                &mut fixture.provenance,
                &fixture.frame,
            ),
            Err(PublishedVectorDropError::LiveInteriorBorrow)
        ));
        fixture
            .vector
            .end_borrowed_callable(&projection, &fixture.provenance, &mut fixture.frame)
            .unwrap();
        assert_eq!(
            fixture
                .vector
                .use_borrowed_callable(&projection, &fixture.provenance, &fixture.frame)
                .unwrap_err(),
            ManagedVectorGetError::StaleBorrowedVectorProjection
        );
        prepare_and_execute_drop(&mut fixture);
    }

    #[test]
    fn vector_get_rejects_dead_owner_and_layout_plan_mismatches() {
        let mut dead = published_drop_fixture(1, Box::new([9]), 0);
        dead.frame
            .consume(
                dead.owner,
                OwnershipUseSite::Terminator(crate::lir::ids::BlockId::from_u32(0)),
            )
            .unwrap();
        assert_eq!(
            borrow_callable(&mut dead, 0).unwrap_err(),
            ManagedVectorGetError::VectorGetDeadVectorOwner
        );
        assert!(dead.vector.borrow_events().is_empty());

        let mut fixture = published_drop_fixture(1, Box::new([9]), 0);
        let mut layout = fixture.callable.layout.clone();
        layout.stable_fingerprint.0.0[0] ^= 1;
        assert_eq!(
            fixture
                .vector
                .borrow_callable_element(
                    0,
                    &layout,
                    &fixture.callable.plan,
                    &fixture.callable.representations,
                    fixture.callable.target.layout(),
                    &mut fixture.provenance,
                    &mut fixture.frame,
                )
                .unwrap_err(),
            ManagedVectorGetError::VectorGetElementLayoutMismatch
        );
        let mut plan = fixture.callable.plan.clone();
        plan.stable_fingerprint.0.0[0] ^= 1;
        assert_eq!(
            fixture
                .vector
                .borrow_callable_element(
                    0,
                    &fixture.callable.layout,
                    &plan,
                    &fixture.callable.representations,
                    fixture.callable.target.layout(),
                    &mut fixture.provenance,
                    &mut fixture.frame,
                )
                .unwrap_err(),
            ManagedVectorGetError::VectorGetOwnershipPlanMismatch
        );
        assert!(fixture.vector.borrow_events().is_empty());
    }

    #[test]
    fn vector_get_component_and_target_address_tampering_fail_closed() {
        let fixture = published_drop_fixture(1, Box::new([9]), 0);
        let mut layout = fixture.callable.layout.clone();
        layout.components[0].ty = LirType::EnvironmentRef;
        assert_eq!(
            derive_borrowed_vector_element_projection_plan(
                fixture.vector.descriptor(),
                &layout,
                &fixture.callable.plan,
                &fixture.callable.representations,
                fixture.callable.target.layout(),
            )
            .unwrap_err(),
            ManagedVectorGetError::VectorGetComponentTypeMismatch
        );

        let component = BorrowedVectorComponentPlan {
            semantic_path: Box::new([1]),
            physical_offset: 0,
            machine_type: LirType::EnvironmentRef,
            component_size: 4,
            required_alignment: 4,
            ownership_class: OwnershipClass::Managed,
        };
        let target32 = TargetDataLayout {
            pointer_size: 4,
            pointer_alignment: 4,
            machine_i64: crate::compiler::target_layout::ScalarLayout {
                size: 8,
                alignment: 8,
            },
            boolean: crate::compiler::target_layout::ScalarLayout {
                size: 1,
                alignment: 1,
            },
            maximum_aggregate_alignment: 8,
            endianness: crate::compiler::target_layout::Endianness::Little,
        };
        let mut descriptor = fixture.vector.descriptor().clone();
        descriptor.payload_offset = i32::MAX as u64 + 8;
        descriptor.allocation_size = descriptor.payload_offset + descriptor.element_stride as u64;
        assert_eq!(
            checked_vector_get_component_address(&descriptor, 0, &component, &target32),
            Err(ManagedVectorGetError::VectorGetAddressExceedsTargetWidth)
        );
    }

    #[test]
    fn borrowed_projection_plan_is_stable_across_local_arenas() {
        let first = published_drop_fixture(2, Box::new([1, 2]), 0);
        let second = published_drop_fixture(2, Box::new([1, 2]), 6);
        let first_plan = derive_borrowed_vector_element_projection_plan(
            first.vector.descriptor(),
            &first.callable.layout,
            &first.callable.plan,
            &first.callable.representations,
            first.callable.target.layout(),
        )
        .unwrap();
        let second_plan = derive_borrowed_vector_element_projection_plan(
            second.vector.descriptor(),
            &second.callable.layout,
            &second.callable.plan,
            &second.callable.representations,
            second.callable.target.layout(),
        )
        .unwrap();
        assert_ne!(
            first.callable.representation,
            second.callable.representation
        );
        assert_eq!(
            first_plan.canonical_encoding,
            second_plan.canonical_encoding
        );
        assert_eq!(
            first_plan.stable_fingerprint,
            second_plan.stable_fingerprint
        );
    }

    #[test]
    fn promotion_preparation_is_read_only_and_commit_retains_exactly_once() {
        let mut fixture = published_drop_fixture(1, Box::new([0x2222]), 0);
        let projection = borrow_callable(&mut fixture, 0).unwrap();
        let atoms_before = fixture.provenance.atoms.len();
        let tokens_before = fixture.provenance.tokens.len();
        let regions_before = fixture.provenance.regions.len();
        let cleanup_before = fixture.frame.active_cleanup;
        let events_before = fixture.vector.borrow_events().len();

        let prepared = fixture
            .vector
            .prepare_borrowed_callable_promotion(
                &projection,
                &fixture.callable.layout,
                &fixture.provenance,
                &fixture.frame,
            )
            .unwrap();
        let promoted_atom = prepared.promoted.owned_environment_atom;
        assert_eq!(fixture.provenance.atoms.len(), atoms_before);
        assert_eq!(fixture.provenance.tokens.len(), tokens_before);
        assert_eq!(fixture.provenance.regions.len(), regions_before);
        assert_eq!(fixture.frame.active_cleanup, cleanup_before);
        assert_eq!(fixture.vector.borrow_events().len(), events_before);
        assert!(matches!(
            fixture.frame.state(projection.borrowed_environment_atom),
            Ok(OwnershipAtomState::Borrowed { region }) if region == projection.borrow_region
        ));

        let promoted = fixture
            .vector
            .promote_borrowed_callable(prepared, &mut fixture.provenance, &mut fixture.frame)
            .unwrap();
        assert_eq!(promoted.owned_environment_atom, promoted_atom);
        assert_eq!(fixture.provenance.atoms.len(), atoms_before + 1);
        assert_eq!(fixture.provenance.tokens.len(), tokens_before + 1);
        assert_eq!(fixture.provenance.regions.len(), regions_before);
        assert!(matches!(
            fixture.frame.state(projection.borrowed_environment_atom),
            Ok(OwnershipAtomState::Borrowed { region }) if region == projection.borrow_region
        ));
        assert!(matches!(
            fixture.frame.state(promoted_atom),
            Ok(OwnershipAtomState::Owned { .. })
        ));
        let cleanup = &fixture.provenance.cleanup_plans.entries
            [fixture.frame.active_cleanup.expand().unwrap()];
        assert_eq!(
            cleanup
                .actions
                .iter()
                .filter(|action| **action == CleanupAction::ReleaseAtom(promoted_atom))
                .count(),
            1
        );
        assert_eq!(
            fixture
                .vector
                .borrow_events()
                .iter()
                .filter(|event| matches!(
                    event,
                    ManagedVectorBorrowEvent::RetainPromotedEnvironment { .. }
                ))
                .count(),
            1
        );
    }

    #[test]
    fn abandoning_promotion_preparation_changes_no_authoritative_state() {
        let mut fixture = published_drop_fixture(1, Box::new([0x2323]), 0);
        let projection = borrow_callable(&mut fixture, 0).unwrap();
        let atoms_before = fixture.provenance.atoms.len();
        let tokens_before = fixture.provenance.tokens.len();
        let cleanup_before = fixture.frame.active_cleanup;
        let events_before = fixture.vector.borrow_events().to_vec();
        fixture
            .vector
            .prepare_borrowed_callable_promotion(
                &projection,
                &fixture.callable.layout,
                &fixture.provenance,
                &fixture.frame,
            )
            .unwrap()
            .abandon();
        assert_eq!(fixture.provenance.atoms.len(), atoms_before);
        assert_eq!(fixture.provenance.tokens.len(), tokens_before);
        assert_eq!(fixture.frame.active_cleanup, cleanup_before);
        assert_eq!(fixture.vector.borrow_events(), events_before);
    }

    #[test]
    fn promoted_callable_outlives_vector_and_releases_exactly_once() {
        let mut fixture = published_drop_fixture(1, Box::new([0x3333]), 0);
        let projection = borrow_callable(&mut fixture, 0).unwrap();
        let mut promoted = promote_callable(&mut fixture, &projection).unwrap();
        assert!(matches!(
            fixture.vector.prepare_drop(
                VectorRootAccess::UniqueOwned,
                &fixture.callable.layout,
                &fixture.callable.plan,
                fixture.callable.target.layout(),
                &mut fixture.provenance,
                &fixture.frame,
            ),
            Err(PublishedVectorDropError::LiveInteriorBorrow)
        ));
        assert_eq!(
            fixture
                .vector
                .use_borrowed_callable(&projection, &fixture.provenance, &fixture.frame)
                .unwrap(),
            (0x1000, 0x3333)
        );
        fixture
            .vector
            .end_borrowed_callable(&projection, &fixture.provenance, &mut fixture.frame)
            .unwrap();
        prepare_and_execute_drop(&mut fixture);
        assert_eq!(
            fixture
                .vector
                .use_borrowed_callable(&projection, &fixture.provenance, &fixture.frame),
            Err(ManagedVectorGetError::StaleBorrowedVectorProjection)
        );
        assert!(matches!(
            fixture.vector.prepare_borrowed_callable_promotion(
                &projection,
                &fixture.callable.layout,
                &fixture.provenance,
                &fixture.frame,
            ),
            Err(BorrowedCallablePromotionError::StaleBorrowedProjection)
        ));
        assert_eq!(
            promoted.use_owned(&fixture.frame).unwrap(),
            (0x1000, 0x3333)
        );
        promoted
            .release(&mut fixture.provenance, &mut fixture.frame)
            .unwrap();
        assert_eq!(
            promoted.release(&mut fixture.provenance, &mut fixture.frame),
            Err(PromotedCallableError::PromotedCallableNotOwned)
        );
        assert_eq!(
            promoted
                .events()
                .iter()
                .filter(|event| matches!(
                    event,
                    ManagedVectorBorrowEvent::ReleasePromotedEnvironment { .. }
                ))
                .count(),
            1
        );
    }

    #[test]
    fn repeated_promotion_is_non_consuming_distinct_and_balanced() {
        let mut fixture = published_drop_fixture(1, Box::new([0x4444]), 0);
        let projection = borrow_callable(&mut fixture, 0).unwrap();
        let mut first = promote_callable(&mut fixture, &projection).unwrap();
        fixture
            .vector
            .use_borrowed_callable(&projection, &fixture.provenance, &fixture.frame)
            .unwrap();
        let mut second = promote_callable(&mut fixture, &projection).unwrap();
        assert_ne!(first.owned_environment_atom, second.owned_environment_atom);
        assert!(matches!(
            fixture.frame.state(projection.borrowed_environment_atom),
            Ok(OwnershipAtomState::Borrowed { region }) if region == projection.borrow_region
        ));
        assert_eq!(
            fixture
                .vector
                .borrow_events()
                .iter()
                .filter(|event| matches!(
                    event,
                    ManagedVectorBorrowEvent::RetainPromotedEnvironment { .. }
                ))
                .count(),
            2
        );
        assert!(matches!(
            fixture.vector.borrow_events()[2],
            ManagedVectorBorrowEvent::BorrowStart { .. }
        ));
        assert!(matches!(
            fixture.vector.borrow_events()[3],
            ManagedVectorBorrowEvent::RetainPromotedEnvironment { .. }
        ));
        assert!(matches!(
            fixture.vector.borrow_events()[4],
            ManagedVectorBorrowEvent::BorrowUse { .. }
        ));
        assert!(matches!(
            fixture.vector.borrow_events()[5],
            ManagedVectorBorrowEvent::RetainPromotedEnvironment { .. }
        ));
        fixture
            .vector
            .end_borrowed_callable(&projection, &fixture.provenance, &mut fixture.frame)
            .unwrap();
        assert!(matches!(
            fixture.vector.borrow_events()[6],
            ManagedVectorBorrowEvent::BorrowEnd { .. }
        ));
        prepare_and_execute_drop(&mut fixture);
        assert_eq!(
            fixture
                .vector
                .events()
                .iter()
                .filter(|event| matches!(
                    event,
                    PublishedVectorDropInstruction::ReleaseManagedComponent { .. }
                ))
                .count(),
            1
        );
        assert_eq!(first.use_owned(&fixture.frame).unwrap(), (0x1000, 0x4444));
        assert_eq!(second.use_owned(&fixture.frame).unwrap(), (0x1000, 0x4444));
        first
            .release(&mut fixture.provenance, &mut fixture.frame)
            .unwrap();
        assert_eq!(second.use_owned(&fixture.frame).unwrap(), (0x1000, 0x4444));
        second
            .release(&mut fixture.provenance, &mut fixture.frame)
            .unwrap();
    }

    #[test]
    fn equal_environment_pointer_bits_never_coalesce_promoted_ownership() {
        let mut fixture = published_drop_fixture(2, Box::new([0x5555, 0x5555]), 0);
        let first_projection = borrow_callable(&mut fixture, 0).unwrap();
        let second_projection = borrow_callable(&mut fixture, 1).unwrap();
        let first = promote_callable(&mut fixture, &first_projection).unwrap();
        let second = promote_callable(&mut fixture, &second_projection).unwrap();
        assert_eq!(first.environment_ref_bits, second.environment_ref_bits);
        assert_ne!(
            first_projection.borrowed_environment_atom,
            second_projection.borrowed_environment_atom
        );
        assert_ne!(first.owned_environment_atom, second.owned_environment_atom);
    }

    #[test]
    fn stale_borrow_promotion_fails_without_publishing_retain() {
        let mut fixture = published_drop_fixture(1, Box::new([0x6666]), 0);
        let projection = borrow_callable(&mut fixture, 0).unwrap();
        let prepared = fixture
            .vector
            .prepare_borrowed_callable_promotion(
                &projection,
                &fixture.callable.layout,
                &fixture.provenance,
                &fixture.frame,
            )
            .unwrap();
        let atoms_before = fixture.provenance.atoms.len();
        fixture
            .vector
            .end_borrowed_callable(&projection, &fixture.provenance, &mut fixture.frame)
            .unwrap();
        assert_eq!(
            fixture.vector.promote_borrowed_callable(
                prepared,
                &mut fixture.provenance,
                &mut fixture.frame,
            ),
            Err(BorrowedCallablePromotionError::StaleBorrowedProjection)
        );
        assert_eq!(fixture.provenance.atoms.len(), atoms_before);
        assert!(fixture.vector.borrow_events().iter().all(|event| !matches!(
            event,
            ManagedVectorBorrowEvent::RetainPromotedEnvironment { .. }
        )));
        assert!(matches!(
            fixture.vector.prepare_borrowed_callable_promotion(
                &projection,
                &fixture.callable.layout,
                &fixture.provenance,
                &fixture.frame,
            ),
            Err(BorrowedCallablePromotionError::StaleBorrowedProjection)
        ));
    }

    #[test]
    fn promotion_publication_tampering_fails_before_retain() {
        let mut fixture = published_drop_fixture(1, Box::new([0x7777]), 0);
        let projection = borrow_callable(&mut fixture, 0).unwrap();
        let atoms_before = fixture.provenance.atoms.len();
        let events_before = fixture.vector.borrow_events().len();
        let mut prepared = fixture
            .vector
            .prepare_borrowed_callable_promotion(
                &projection,
                &fixture.callable.layout,
                &fixture.provenance,
                &fixture.frame,
            )
            .unwrap();
        prepared.success_frame.active_cleanup = Some(prepared.expected_cleanup).into();
        assert_eq!(
            fixture.vector.promote_borrowed_callable(
                prepared,
                &mut fixture.provenance,
                &mut fixture.frame,
            ),
            Err(BorrowedCallablePromotionError::PromotionPublicationMismatch)
        );
        assert_eq!(fixture.provenance.atoms.len(), atoms_before);
        assert_eq!(fixture.vector.borrow_events().len(), events_before);
        assert!(matches!(
            fixture.frame.state(projection.borrowed_environment_atom),
            Ok(OwnershipAtomState::Borrowed { .. })
        ));

        let mut prepared = fixture
            .vector
            .prepare_borrowed_callable_promotion(
                &projection,
                &fixture.callable.layout,
                &fixture.provenance,
                &fixture.frame,
            )
            .unwrap();
        let destination = prepared.promoted.owned_environment_atom;
        let duplicate_cleanup = prepared.success_provenance.cleanup_plans.intern([
            CleanupAction::ReleaseAtom(destination),
            CleanupAction::ReleaseAtom(destination),
        ]);
        prepared.success_frame.active_cleanup = Some(duplicate_cleanup).into();
        assert_eq!(
            fixture.vector.promote_borrowed_callable(
                prepared,
                &mut fixture.provenance,
                &mut fixture.frame,
            ),
            Err(BorrowedCallablePromotionError::PromotionPublicationMismatch)
        );
        assert_eq!(fixture.provenance.atoms.len(), atoms_before);
        assert_eq!(fixture.vector.borrow_events().len(), events_before);
    }

    #[test]
    fn promotion_plan_is_stable_across_isolated_local_arenas() {
        let mut first = published_drop_fixture(1, Box::new([1]), 0);
        let mut second = published_drop_fixture(1, Box::new([1]), 7);
        let first_projection = borrow_callable(&mut first, 0).unwrap();
        let second_projection = borrow_callable(&mut second, 0).unwrap();
        let first_plan = derive_borrowed_callable_promotion_plan(&first_projection).unwrap();
        let second_plan = derive_borrowed_callable_promotion_plan(&second_projection).unwrap();
        assert_ne!(
            first.callable.representation,
            second.callable.representation
        );
        assert_eq!(
            first_plan.canonical_encoding,
            second_plan.canonical_encoding
        );
        assert_eq!(
            first_plan.stable_fingerprint,
            second_plan.stable_fingerprint
        );
    }

    #[test]
    fn path_sensitive_borrow_liveness_accepts_separate_branch_ends() {
        let fixture = published_drop_fixture(1, Box::new([1]), 0);
        let borrow = VectorBorrowFlowId(0);
        let identity = borrow_flow_identity(&fixture, 0, 1);
        let cfg = VectorBorrowCfg {
            entry: 0,
            nodes: Box::new([
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowStart {
                        borrow,
                        identity: identity.clone(),
                    },
                    successors: Box::new([1]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::Nop,
                    successors: Box::new([2, 3]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowEnd { borrow },
                    successors: Box::new([4]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowEnd { borrow },
                    successors: Box::new([4]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::DestroyRoot {
                        root: identity.root,
                    },
                    successors: Box::new([5]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::FunctionExit,
                    successors: Box::new([]),
                },
            ]),
        };
        validate_vector_borrow_cfg(&cfg).unwrap();
    }

    #[test]
    fn path_sensitive_borrow_liveness_rejects_use_before_start_and_live_exit() {
        let fixture = published_drop_fixture(1, Box::new([1]), 0);
        let borrow = VectorBorrowFlowId(0);
        let identity = borrow_flow_identity(&fixture, 0, 1);
        let use_before_start = VectorBorrowCfg {
            entry: 0,
            nodes: Box::new([VectorBorrowCfgNode {
                action: VectorBorrowCfgAction::BorrowUse {
                    borrow,
                    identity: identity.clone(),
                },
                successors: Box::new([]),
            }]),
        };
        assert_eq!(
            validate_vector_borrow_cfg(&use_before_start),
            Err(VectorBorrowCfgError::BorrowUseNotDefinitelyLive)
        );

        let live_exit = VectorBorrowCfg {
            entry: 0,
            nodes: Box::new([
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowStart { borrow, identity },
                    successors: Box::new([1]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::FunctionExit,
                    successors: Box::new([]),
                },
            ]),
        };
        assert_eq!(
            validate_vector_borrow_cfg(&live_exit),
            Err(VectorBorrowCfgError::ExitWithLiveBorrow)
        );
    }

    #[test]
    fn path_sensitive_borrow_liveness_rejects_missing_branch_end() {
        let fixture = published_drop_fixture(1, Box::new([1]), 0);
        let borrow = VectorBorrowFlowId(0);
        let identity = borrow_flow_identity(&fixture, 0, 1);
        let cfg = VectorBorrowCfg {
            entry: 0,
            nodes: Box::new([
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowStart {
                        borrow,
                        identity: identity.clone(),
                    },
                    successors: Box::new([1]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::Nop,
                    successors: Box::new([2, 3]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowEnd { borrow },
                    successors: Box::new([4]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::Nop,
                    successors: Box::new([4]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::DestroyRoot {
                        root: identity.root,
                    },
                    successors: Box::new([5]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::FunctionExit,
                    successors: Box::new([]),
                },
            ]),
        };
        assert_eq!(
            validate_vector_borrow_cfg(&cfg),
            Err(VectorBorrowCfgError::DestructiveRootWithLiveBorrow)
        );
    }

    #[test]
    fn path_sensitive_borrow_liveness_rejects_use_after_maybe_end() {
        let fixture = published_drop_fixture(1, Box::new([1]), 0);
        let borrow = VectorBorrowFlowId(0);
        let identity = borrow_flow_identity(&fixture, 0, 1);
        let cfg = VectorBorrowCfg {
            entry: 0,
            nodes: Box::new([
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowStart {
                        borrow,
                        identity: identity.clone(),
                    },
                    successors: Box::new([1]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::Nop,
                    successors: Box::new([2, 3]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowEnd { borrow },
                    successors: Box::new([4]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::Nop,
                    successors: Box::new([4]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowUse {
                        borrow,
                        identity: identity.clone(),
                    },
                    successors: Box::new([5]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowEnd { borrow },
                    successors: Box::new([6]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::FunctionExit,
                    successors: Box::new([]),
                },
            ]),
        };
        assert_eq!(
            validate_vector_borrow_cfg(&cfg),
            Err(VectorBorrowCfgError::BorrowUseNotDefinitelyLive)
        );
    }

    #[test]
    fn path_sensitive_borrow_liveness_supports_a_stable_loop_carried_borrow() {
        let fixture = published_drop_fixture(1, Box::new([1]), 0);
        let borrow = VectorBorrowFlowId(0);
        let identity = borrow_flow_identity(&fixture, 0, 1);
        let cfg = VectorBorrowCfg {
            entry: 0,
            nodes: Box::new([
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowStart {
                        borrow,
                        identity: identity.clone(),
                    },
                    successors: Box::new([1]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowUse {
                        borrow,
                        identity: identity.clone(),
                    },
                    successors: Box::new([2, 3]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::Nop,
                    successors: Box::new([1]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowEnd { borrow },
                    successors: Box::new([4]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::FunctionExit,
                    successors: Box::new([]),
                },
            ]),
        };
        validate_vector_borrow_cfg(&cfg).unwrap();
    }

    #[test]
    fn path_sensitive_borrow_liveness_rejects_destructive_loop_backedge() {
        let fixture = published_drop_fixture(1, Box::new([1]), 0);
        let borrow = VectorBorrowFlowId(0);
        let identity = borrow_flow_identity(&fixture, 0, 1);
        let cfg = VectorBorrowCfg {
            entry: 0,
            nodes: Box::new([
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowStart {
                        borrow,
                        identity: identity.clone(),
                    },
                    successors: Box::new([1]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowUse {
                        borrow,
                        identity: identity.clone(),
                    },
                    successors: Box::new([2, 3]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::MutateRoot {
                        root: identity.root,
                    },
                    successors: Box::new([1]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowEnd { borrow },
                    successors: Box::new([4]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::FunctionExit,
                    successors: Box::new([]),
                },
            ]),
        };
        assert_eq!(
            validate_vector_borrow_cfg(&cfg),
            Err(VectorBorrowCfgError::DestructiveRootWithLiveBorrow)
        );
    }

    #[test]
    fn path_sensitive_borrow_liveness_rejects_incompatible_merge_identity() {
        let fixture = published_drop_fixture(1, Box::new([1]), 0);
        let borrow = VectorBorrowFlowId(0);
        let first = borrow_flow_identity(&fixture, 0, 1);
        let mut second = first.clone();
        second.semantic_component_path = Box::new([9]);
        let cfg = VectorBorrowCfg {
            entry: 0,
            nodes: Box::new([
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::Nop,
                    successors: Box::new([1, 2]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowStart {
                        borrow,
                        identity: first.clone(),
                    },
                    successors: Box::new([3]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowStart {
                        borrow,
                        identity: second,
                    },
                    successors: Box::new([3]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowUse {
                        borrow,
                        identity: first,
                    },
                    successors: Box::new([4]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::BorrowEnd { borrow },
                    successors: Box::new([5]),
                },
                VectorBorrowCfgNode {
                    action: VectorBorrowCfgAction::FunctionExit,
                    successors: Box::new([]),
                },
            ]),
        };
        assert_eq!(
            validate_vector_borrow_cfg(&cfg),
            Err(VectorBorrowCfgError::IncompatibleBorrowMerge)
        );
    }

    fn assert_descriptor_tamper_is_rejected(
        mutate: impl FnOnce(&mut PublishedVectorDropDescriptor),
    ) {
        let mut fixture = published_drop_fixture(2, Box::new([41, 42]), 0);
        let owner_state = fixture.frame.state(fixture.owner).unwrap();
        let cleanup = fixture.frame.active_cleanup;
        mutate(&mut fixture.vector.descriptor);
        assert!(matches!(
            fixture.vector.prepare_drop(
                VectorRootAccess::UniqueOwned,
                &fixture.callable.layout,
                &fixture.callable.plan,
                fixture.callable.target.layout(),
                &mut fixture.provenance,
                &fixture.frame,
            ),
            Err(PublishedVectorDropError::Descriptor(_))
        ));
        assert_eq!(fixture.vector.state(), PublishedVectorDropState::Published);
        assert!(fixture.vector.events().is_empty());
        assert_eq!(fixture.frame.state(fixture.owner).unwrap(), owner_state);
        assert_eq!(fixture.frame.active_cleanup, cleanup);
    }

    #[test]
    fn published_drop_rejects_nonunique_roots_and_active_operations() {
        let mut fixture = published_drop_fixture(1, Box::new([9]), 0);
        assert!(matches!(
            fixture.vector.prepare_drop(
                VectorRootAccess::SharedOrBorrowed,
                &fixture.callable.layout,
                &fixture.callable.plan,
                fixture.callable.target.layout(),
                &mut fixture.provenance,
                &fixture.frame,
            ),
            Err(PublishedVectorDropError::NonUniqueVectorOwnership)
        ));
        fixture.vector.active_prepared_operation = true;
        assert!(matches!(
            fixture.vector.prepare_drop(
                VectorRootAccess::UniqueOwned,
                &fixture.callable.layout,
                &fixture.callable.plan,
                fixture.callable.target.layout(),
                &mut fixture.provenance,
                &fixture.frame,
            ),
            Err(PublishedVectorDropError::ActivePreparedOperation)
        ));
        assert_eq!(fixture.vector.state(), PublishedVectorDropState::Published);
        assert!(fixture.vector.events().is_empty());
    }

    #[test]
    fn published_drop_rejects_live_interior_borrow_until_it_ends() {
        let mut fixture = published_drop_fixture(1, Box::new([9]), 0);
        let borrowed = fixture.provenance.create_borrowed_atom(
            fixture.callable.representation,
            BorrowRoot::OwnedAtom(fixture.owner),
            None,
            BorrowOrigin::EnvironmentField {
                owner_atom: fixture.owner,
                capture: 0,
                component: 1,
            },
        );
        let OwnershipAtomOrigin::Borrowed { region } = fixture.provenance.atoms[borrowed].origin
        else {
            unreachable!()
        };
        fixture.frame.states[borrowed] = Some(OwnershipAtomState::Borrowed { region });
        assert!(matches!(
            fixture.vector.prepare_drop(
                VectorRootAccess::UniqueOwned,
                &fixture.callable.layout,
                &fixture.callable.plan,
                fixture.callable.target.layout(),
                &mut fixture.provenance,
                &fixture.frame,
            ),
            Err(PublishedVectorDropError::LiveInteriorBorrow)
        ));
        assert_eq!(fixture.vector.state(), PublishedVectorDropState::Published);
        assert!(matches!(
            fixture.frame.state(fixture.owner).unwrap(),
            OwnershipAtomState::Owned { .. }
        ));

        fixture.frame.states[borrowed] = None;
        prepare_and_execute_drop(&mut fixture);
    }

    #[test]
    fn abandoning_prepared_drop_preserves_vector_and_owner_state() {
        let mut fixture = published_drop_fixture(1, Box::new([9]), 0);
        let cleanup = fixture.frame.active_cleanup;
        let prepared = fixture
            .vector
            .prepare_drop(
                VectorRootAccess::UniqueOwned,
                &fixture.callable.layout,
                &fixture.callable.plan,
                fixture.callable.target.layout(),
                &mut fixture.provenance,
                &fixture.frame,
            )
            .unwrap();
        prepared.abandon(&mut fixture.vector).unwrap();
        assert_eq!(fixture.vector.state(), PublishedVectorDropState::Published);
        assert!(fixture.vector.events().is_empty());
        assert_eq!(fixture.frame.active_cleanup, cleanup);
        assert!(matches!(
            fixture.frame.state(fixture.owner).unwrap(),
            OwnershipAtomState::Owned { .. }
        ));
    }

    #[test]
    fn descriptor_geometry_and_identity_tampering_fail_before_dropping() {
        assert_descriptor_tamper_is_rejected(|descriptor| descriptor.element_stride += 8);
        assert_descriptor_tamper_is_rejected(|descriptor| descriptor.payload_offset += 8);
        assert_descriptor_tamper_is_rejected(|descriptor| descriptor.allocation_size += 8);
        assert_descriptor_tamper_is_rejected(|descriptor| descriptor.allocation_alignment *= 2);
        assert_descriptor_tamper_is_rejected(|descriptor| {
            descriptor.vector_layout_identity.0[0] ^= 1;
        });
        assert_descriptor_tamper_is_rejected(|descriptor| {
            descriptor.stable_fingerprint.0.0[0] ^= 1;
        });
    }

    #[test]
    fn managed_component_descriptor_tampering_fails_before_dropping() {
        assert_descriptor_tamper_is_rejected(|descriptor| {
            descriptor.managed_components[0].machine_type = LirType::FunctionRef;
        });
        assert_descriptor_tamper_is_rejected(|descriptor| {
            descriptor.managed_components[0].physical_offset += 1;
        });
        assert_descriptor_tamper_is_rejected(|descriptor| {
            descriptor.managed_components[0].component_size += 1;
        });
        assert_descriptor_tamper_is_rejected(|descriptor| {
            descriptor.managed_components[0].required_alignment *= 2;
        });
        assert_descriptor_tamper_is_rejected(|descriptor| {
            descriptor.managed_components[0].canonical_ordinal = 1;
        });
        assert_descriptor_tamper_is_rejected(|descriptor| {
            descriptor.managed_components = Box::new([]);
        });
        assert_descriptor_tamper_is_rejected(|descriptor| {
            descriptor.managed_components = Box::new([
                descriptor.managed_components[0].clone(),
                descriptor.managed_components[0].clone(),
            ]);
        });
    }

    #[test]
    fn tampered_release_plan_is_rejected_before_first_release() {
        let mut fixture = published_drop_fixture(2, Box::new([9, 10]), 0);
        let owner_state = fixture.frame.state(fixture.owner).unwrap();
        let cleanup = fixture.frame.active_cleanup;
        let mut prepared = fixture
            .vector
            .prepare_drop(
                VectorRootAccess::UniqueOwned,
                &fixture.callable.layout,
                &fixture.callable.plan,
                fixture.callable.target.layout(),
                &mut fixture.provenance,
                &fixture.frame,
            )
            .unwrap();
        let mut instructions = prepared.instructions.into_vec();
        instructions.swap(0, 1);
        prepared.instructions = instructions.into_boxed_slice();
        assert_eq!(
            fixture
                .vector
                .execute_drop(prepared, &fixture.provenance, &mut fixture.frame),
            Err(PublishedVectorDropError::InvalidDropInstructionPlan)
        );
        assert_eq!(fixture.vector.state(), PublishedVectorDropState::Published);
        assert!(fixture.vector.events().is_empty());
        assert_eq!(fixture.frame.state(fixture.owner).unwrap(), owner_state);
        assert_eq!(fixture.frame.active_cleanup, cleanup);
    }

    #[test]
    fn stale_cleanup_and_destination_tokens_fail_before_dropping() {
        let mut fixture = published_drop_fixture(1, Box::new([9]), 0);
        let mut prepared = fixture
            .vector
            .prepare_drop(
                VectorRootAccess::UniqueOwned,
                &fixture.callable.layout,
                &fixture.callable.plan,
                fixture.callable.target.layout(),
                &mut fixture.provenance,
                &fixture.frame,
            )
            .unwrap();
        prepared.destination = RawTraversalDestinationId(prepared.destination.0 + 1);
        assert_eq!(
            fixture
                .vector
                .execute_drop(prepared, &fixture.provenance, &mut fixture.frame),
            Err(PublishedVectorDropError::StalePreparedDrop)
        );
        assert_eq!(fixture.vector.state(), PublishedVectorDropState::Published);

        let prepared = fixture
            .vector
            .prepare_drop(
                VectorRootAccess::UniqueOwned,
                &fixture.callable.layout,
                &fixture.callable.plan,
                fixture.callable.target.layout(),
                &mut fixture.provenance,
                &fixture.frame,
            )
            .unwrap();
        fixture.frame.active_cleanup =
            Some(fixture.provenance.cleanup_plans.intern(std::iter::empty())).into();
        assert_eq!(
            fixture
                .vector
                .execute_drop(prepared, &fixture.provenance, &mut fixture.frame),
            Err(PublishedVectorDropError::StalePreparedDrop)
        );
        assert_eq!(fixture.vector.state(), PublishedVectorDropState::Published);
        assert!(matches!(
            fixture.frame.state(fixture.owner).unwrap(),
            OwnershipAtomState::Owned { .. }
        ));
    }

    #[test]
    fn destroyed_vector_rejects_observation_and_second_drop() {
        let mut fixture = published_drop_fixture(1, Box::new([9]), 0);
        prepare_and_execute_drop(&mut fixture);
        assert_eq!(
            fixture.vector.validate_observer_access(),
            Err(ManagedVectorObserverError::DestroyedVectorStorage)
        );
        assert!(matches!(
            fixture.vector.prepare_drop(
                VectorRootAccess::UniqueOwned,
                &fixture.callable.layout,
                &fixture.callable.plan,
                fixture.callable.target.layout(),
                &mut fixture.provenance,
                &fixture.frame,
            ),
            Err(PublishedVectorDropError::WrongVectorState)
        ));
        assert_eq!(
            fixture
                .vector
                .events()
                .iter()
                .filter(|event| matches!(
                    event,
                    PublishedVectorDropInstruction::FreeAllocation { .. }
                ))
                .count(),
            1
        );
    }

    #[test]
    fn bounded_published_drop_states_have_no_observable_partial_release() {
        for length in 0..=2 {
            let pointers = (0..length).map(|index| u64::from(index) + 10).collect();
            let mut fixture = published_drop_fixture(length, pointers, 0);
            fixture
                .vector
                .validate_abstract_drop_state(&fixture.provenance, &fixture.frame)
                .unwrap();
            prepare_and_execute_drop(&mut fixture);
            fixture
                .vector
                .validate_abstract_drop_state(&fixture.provenance, &fixture.frame)
                .unwrap();
        }

        let mut impossible = published_drop_fixture(1, Box::new([9]), 0);
        impossible.vector.state = PublishedVectorDropState::Dropping;
        assert_eq!(
            impossible
                .vector
                .validate_abstract_drop_state(&impossible.provenance, &impossible.frame),
            Err(PublishedVectorDropError::ObservableDroppingState)
        );
    }

    #[test]
    fn published_drop_preflight_rejects_overflow_and_out_of_bounds_addresses() {
        let fixture = published_drop_fixture(1, Box::new([9]), 0);
        let mut overflow = fixture.vector.descriptor().clone();
        overflow.element_count = u32::MAX;
        overflow.element_stride = u32::MAX;
        overflow.payload_offset = u64::MAX - 1;
        overflow.allocation_size = u64::MAX;
        assert_eq!(
            preflight_published_vector_drop_address_domain(&overflow),
            Err(PublishedVectorDropDescriptorError::PublishedVectorAddressOverflow)
        );

        let mut out_of_bounds = fixture.vector.descriptor().clone();
        out_of_bounds.allocation_size = out_of_bounds.payload_offset;
        assert_eq!(
            preflight_published_vector_drop_address_domain(&out_of_bounds),
            Err(PublishedVectorDropDescriptorError::PublishedVectorComponentOutOfBounds)
        );
    }

    #[test]
    fn destructive_access_requires_unique_root_and_zero_interior_borrows() {
        assert_eq!(
            validate_destructive_vector_access(VectorRootAccess::SharedOrBorrowed, 0),
            Err(VectorDestructiveAccessError::UniqueOwnershipRequired)
        );
        assert_eq!(
            validate_destructive_vector_access(VectorRootAccess::UniqueOwned, 1),
            Err(VectorDestructiveAccessError::LiveInteriorBorrow)
        );
        assert_eq!(
            validate_destructive_vector_access(VectorRootAccess::UniqueOwned, 0),
            Ok(())
        );
    }
}

#[cfg(test)]
#[path = "vector_element_ownership/cp006_tests.rs"]
mod cp006_tests;
