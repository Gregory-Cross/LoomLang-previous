//! V2.4A representation-parametric consumed vector maps.
//!
//! This module deliberately accepts only fixed-size direct layouts with
//! completely trivial element ownership. Managed map ownership is V2.4B.

use crate::compiler::canonical_identity::{digest_canonical_bytes, encode_bytes};
use crate::compiler::lowering_plan::RepresentationId;
use crate::compiler::optimizer_fingerprint::StableCandidateFingerprint;
use crate::compiler::target_layout::{SelectedTarget, TargetDataLayout};
use crate::compiler::vector_element_layout::{
    AddressRange, PublishedVectorAllocationProof, StableVectorElementLayoutFingerprint,
    VECTOR_RUNTIME_HEADER_BYTES, VectorAllocationProofError, VectorElementLayout,
    VectorElementOwnershipProfile, lir_type_tag, maximum_safe_allocation_bytes,
};
use crate::lir::module::{OwnershipClass, RepresentationTable};
use crate::lir::types::LirType;
use std::collections::HashMap;
use std::sync::Arc;

pub const CONSUMED_VECTOR_MAP_PLAN_VERSION: u32 = 1;
pub const CONSUMED_VECTOR_MAP_PROTOCOL_VERSION: u32 = 1;
const CONSUMED_VECTOR_MAP_PLAN_IDENTITY_DOMAIN: &str = "loom.vector.consumed-map-plan.v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableVectorMapCarrierIdentity(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableVectorMapMapperIdentity(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableVectorMapSignatureIdentity(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableConsumedVectorMapPlanFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrivialVectorMapMapper {
    I64IncrementOne,
    PairI64Sum,
    I64DuplicateIncrement,
    PairI64Swap,
}

impl TrivialVectorMapMapper {
    fn stable_tag(self) -> u16 {
        match self {
            Self::I64IncrementOne => 0,
            Self::PairI64Sum => 1,
            Self::I64DuplicateIncrement => 2,
            Self::PairI64Swap => 3,
        }
    }

    pub fn expected_source_component_count(self) -> usize {
        match self {
            Self::I64IncrementOne | Self::I64DuplicateIncrement => 1,
            Self::PairI64Sum | Self::PairI64Swap => 2,
        }
    }

    pub fn expected_destination_component_count(self) -> usize {
        match self {
            Self::I64IncrementOne | Self::PairI64Sum => 1,
            Self::I64DuplicateIncrement | Self::PairI64Swap => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TrivialVectorMapperOperationalContract {
    pub statically_resolved: bool,
    pub total: bool,
    pub pure: bool,
    pub status_free: bool,
    pub trap_free: bool,
    pub allocation_free: bool,
    pub ownership_trivial: bool,
    pub deterministic: bool,
    pub managed_capture: bool,
    pub dynamic_dispatch: bool,
}

impl TrivialVectorMapperOperationalContract {
    pub const fn accepted() -> Self {
        Self {
            statically_resolved: true,
            total: true,
            pure: true,
            status_free: true,
            trap_free: true,
            allocation_free: true,
            ownership_trivial: true,
            deterministic: true,
            managed_capture: false,
            dynamic_dispatch: false,
        }
    }

    fn is_accepted(self) -> bool {
        self == Self::accepted()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SourceTraversalProtocol {
    AscendingConsumedPrefixV1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DestinationCommitProtocol {
    StrictInitializedPrefixV1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SourceDestructionProtocol {
    FreeTrivialAllocationAfterFinalReadV1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DestinationAllocationProtocol {
    DistinctDestinationAllocationV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrivialVectorMapComponentPlan {
    pub semantic_path: Box<[u16]>,
    pub physical_offset: u32,
    pub machine_type: LirType,
    pub component_size: u32,
    pub required_alignment: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrivialVectorMapElementPlan {
    pub layout_fingerprint: StableVectorElementLayoutFingerprint,
    pub local_representation: RepresentationId,
    pub element_size: u32,
    pub element_stride: u32,
    pub element_alignment: u32,
    pub components: Box<[TrivialVectorMapComponentPlan]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsumedVectorMapPlan {
    pub source_vector_identity: StableVectorMapCarrierIdentity,
    pub destination_vector_identity: StableVectorMapCarrierIdentity,
    pub source_element: TrivialVectorMapElementPlan,
    pub destination_element: TrivialVectorMapElementPlan,
    pub mapper: TrivialVectorMapMapper,
    pub mapper_semantic_identity: StableVectorMapMapperIdentity,
    pub mapper_signature_identity: StableVectorMapSignatureIdentity,
    pub mapper_operational_contract: TrivialVectorMapperOperationalContract,
    pub source_traversal_protocol: SourceTraversalProtocol,
    pub destination_commit_protocol: DestinationCommitProtocol,
    pub source_destruction_protocol: SourceDestructionProtocol,
    pub destination_allocation_protocol: DestinationAllocationProtocol,
    pub canonical_encoding: Box<[u8]>,
    pub stable_fingerprint: StableConsumedVectorMapPlanFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConsumedVectorMapError {
    #[error("source element A is unresolved before physical planning")]
    UnresolvedSourceElement,
    #[error("destination element B is unresolved before physical planning")]
    UnresolvedDestinationElement,
    #[error("a managed vector element requires V2.4B ownership lowering")]
    VectorMapManagedElementRequiresV2_4B,
    #[error("the vector map element is not a supported fixed direct trivial representation")]
    UnsupportedTrivialDirectElement,
    #[error(
        "the mapper operational contract is not total, pure, infallible, and ownership-trivial"
    )]
    MapperOperationalContractRejected,
    #[error("the mapper domain does not exactly match source element A")]
    MapperDomainMismatch,
    #[error("the mapper codomain does not exactly match destination element B")]
    MapperCodomainMismatch,
    #[error("matching consumed-map plan digest names unequal canonical bytes")]
    StablePlanHashCollision,
    #[error("the consumed-map plan no longer matches its canonical stable identity")]
    CorruptStablePlanIdentity,
    #[error("the source vector is not Published")]
    SourceNotPublished,
    #[error("the source vector does not have one unique owner")]
    SourceNotUnique,
    #[error("the source vector has a live interior borrow")]
    SourceHasLiveInteriorBorrow,
    #[error("the source vector has another active destructive capability")]
    SourceHasActiveOperation,
    #[error("the source descriptor/layout does not match the consumed-map plan")]
    SourceLayoutMismatch,
    #[error("destination payload byte multiplication overflowed")]
    DestinationPayloadSizeOverflow,
    #[error("destination payload offset alignment overflowed")]
    DestinationPayloadOffsetOverflow,
    #[error("destination complete allocation size overflowed")]
    DestinationAllocationSizeOverflow,
    #[error("destination allocation exceeds the selected target object limit")]
    DestinationAllocationExceedsTargetLimit,
    #[error("destination allocation exceeds the allocator object limit")]
    DestinationAllocationExceedsAllocatorLimit,
    #[error("destination length exceeds initialized-prefix capacity")]
    DestinationLengthExceedsPrefixCapacity,
    #[error("source or destination allocation range end overflowed the target address space")]
    AllocationRangeEndOverflow,
    #[error("the independently allocated live source and destination ranges overlap")]
    VectorMapLiveAllocationOverlap,
    #[error("the prepared consumed-map token is stale or names a different source")]
    StalePreparedMap,
    #[error("the consumed-map token has already reached a terminal state")]
    PreparedMapAlreadyEnded,
    #[error("the source vector may not be observed once mapping begins")]
    SourceObserverAfterMappingBegins,
    #[error("source and destination allocations must be distinct")]
    SourceDestinationAliasing,
    #[error("the prepared consumed-map token names a different map plan")]
    PreparedMapPlanMismatch,
    #[error("the consumed-map input length does not match the published source")]
    SourceValueLengthMismatch,
    #[error("a consumed-map element value does not match its representation plan")]
    ElementValueShapeMismatch,
    #[error("the consumed-map LIR schedule violates the strict per-element dataflow")]
    InvalidConsumedMapSchedule,
    #[error("the consumed-map source or destination prefix is not canonical")]
    InvalidConsumedMapPrefix,
    #[error("the source authority version has no representable successor")]
    AuthorityVersionExhausted,
}

#[derive(Default)]
pub struct ConsumedVectorMapPlanCache {
    plans: HashMap<StableConsumedVectorMapPlanFingerprint, Arc<ConsumedVectorMapPlan>>,
}

impl ConsumedVectorMapPlanCache {
    pub fn intern(
        &mut self,
        plan: ConsumedVectorMapPlan,
    ) -> Result<Arc<ConsumedVectorMapPlan>, ConsumedVectorMapError> {
        if let Some(existing) = self.plans.get(&plan.stable_fingerprint) {
            if existing.canonical_encoding != plan.canonical_encoding {
                return Err(ConsumedVectorMapError::StablePlanHashCollision);
            }
            return Ok(Arc::clone(existing));
        }
        plan.validate_stable_identity()?;
        let fingerprint = plan.stable_fingerprint;
        let plan = Arc::new(plan);
        self.plans.insert(fingerprint, Arc::clone(&plan));
        Ok(plan)
    }

    #[cfg(test)]
    fn insert_with_fingerprint(
        &mut self,
        fingerprint: StableConsumedVectorMapPlanFingerprint,
        canonical_encoding: &[u8],
    ) -> Result<(), ConsumedVectorMapError> {
        if let Some(existing) = self.plans.get(&fingerprint) {
            if existing.canonical_encoding.as_ref() != canonical_encoding {
                return Err(ConsumedVectorMapError::StablePlanHashCollision);
            }
        }
        Ok(())
    }
}

impl ConsumedVectorMapPlan {
    pub fn canonical_encoding(&self) -> &[u8] {
        &self.canonical_encoding
    }

    pub fn stable_fingerprint(&self) -> StableConsumedVectorMapPlanFingerprint {
        self.stable_fingerprint
    }

    pub fn validate_stable_identity(&self) -> Result<(), ConsumedVectorMapError> {
        if digest_canonical_bytes(
            CONSUMED_VECTOR_MAP_PLAN_IDENTITY_DOMAIN,
            &self.canonical_encoding,
        ) != self.stable_fingerprint.0
        {
            return Err(ConsumedVectorMapError::CorruptStablePlanIdentity);
        }
        Ok(())
    }

    pub fn validate_integrity(
        &self,
        source_layout: &VectorElementLayout,
        destination_layout: &VectorElementLayout,
        representations: &RepresentationTable,
    ) -> Result<(), ConsumedVectorMapError> {
        self.validate_stable_identity()?;
        source_layout
            .validate_stable_identity()
            .map_err(|_| ConsumedVectorMapError::CorruptStablePlanIdentity)?;
        destination_layout
            .validate_stable_identity()
            .map_err(|_| ConsumedVectorMapError::CorruptStablePlanIdentity)?;
        let rebuilt = derive_consumed_vector_map_plan(
            Some(source_layout),
            Some(destination_layout),
            representations,
            self.mapper,
            self.mapper_operational_contract,
        )?;
        if rebuilt.canonical_encoding != self.canonical_encoding
            || rebuilt.stable_fingerprint != self.stable_fingerprint
        {
            return Err(ConsumedVectorMapError::CorruptStablePlanIdentity);
        }
        Ok(())
    }
}

/// Implements `impl:COLL-VECTOR-CONSUMED-MAP-PLAN`.
/// Validates `impl:COLL-VECTOR-CONSUMED-MAP-PLAN-VALIDATOR`.
pub fn derive_consumed_vector_map_plan(
    source_layout: Option<&VectorElementLayout>,
    destination_layout: Option<&VectorElementLayout>,
    representations: &RepresentationTable,
    mapper: TrivialVectorMapMapper,
    mapper_operational_contract: TrivialVectorMapperOperationalContract,
) -> Result<ConsumedVectorMapPlan, ConsumedVectorMapError> {
    let source_layout = source_layout.ok_or(ConsumedVectorMapError::UnresolvedSourceElement)?;
    let destination_layout =
        destination_layout.ok_or(ConsumedVectorMapError::UnresolvedDestinationElement)?;
    if !mapper_operational_contract.is_accepted() {
        return Err(ConsumedVectorMapError::MapperOperationalContractRejected);
    }
    let source_element = derive_trivial_element_plan(source_layout, representations)?;
    let destination_element = derive_trivial_element_plan(destination_layout, representations)?;
    validate_mapper_signature(mapper, &source_element, &destination_element)?;
    let source_vector_identity = vector_carrier_identity(source_layout.stable_fingerprint);
    let destination_vector_identity =
        vector_carrier_identity(destination_layout.stable_fingerprint);
    let mapper_semantic_identity = mapper_identity(mapper);
    let mapper_signature_identity = signature_identity(&source_element, &destination_element);
    let source_traversal_protocol = SourceTraversalProtocol::AscendingConsumedPrefixV1;
    let destination_commit_protocol = DestinationCommitProtocol::StrictInitializedPrefixV1;
    let source_destruction_protocol =
        SourceDestructionProtocol::FreeTrivialAllocationAfterFinalReadV1;
    let destination_allocation_protocol =
        DestinationAllocationProtocol::DistinctDestinationAllocationV1;
    let canonical_encoding = encode_plan(
        source_layout,
        destination_layout,
        source_vector_identity,
        destination_vector_identity,
        &source_element,
        &destination_element,
        mapper,
        mapper_semantic_identity,
        mapper_signature_identity,
        mapper_operational_contract,
        source_traversal_protocol,
        destination_commit_protocol,
        source_destruction_protocol,
        destination_allocation_protocol,
    );
    let stable_fingerprint = StableConsumedVectorMapPlanFingerprint(digest_canonical_bytes(
        CONSUMED_VECTOR_MAP_PLAN_IDENTITY_DOMAIN,
        &canonical_encoding,
    ));
    Ok(ConsumedVectorMapPlan {
        source_vector_identity,
        destination_vector_identity,
        source_element,
        destination_element,
        mapper,
        mapper_semantic_identity,
        mapper_signature_identity,
        mapper_operational_contract,
        source_traversal_protocol,
        destination_commit_protocol,
        source_destruction_protocol,
        destination_allocation_protocol,
        canonical_encoding,
        stable_fingerprint,
    })
}

fn derive_trivial_element_plan(
    layout: &VectorElementLayout,
    representations: &RepresentationTable,
) -> Result<TrivialVectorMapElementPlan, ConsumedVectorMapError> {
    if layout.ownership != VectorElementOwnershipProfile::Trivial {
        return Err(ConsumedVectorMapError::VectorMapManagedElementRequiresV2_4B);
    }
    if layout.size == 0
        || layout.stride == 0
        || layout.alignment == 0
        || layout.components.is_empty()
    {
        return Err(ConsumedVectorMapError::UnsupportedTrivialDirectElement);
    }
    let mut components = Vec::with_capacity(layout.components.len());
    for component in layout.components.iter() {
        let representation = representations
            .get(component.representation)
            .ok_or(ConsumedVectorMapError::UnsupportedTrivialDirectElement)?;
        if representation.ownership != OwnershipClass::Trivial
            || representation.aggregate.is_some()
            || representation.components.as_slice() != [component.ty]
            || representation.size == 0
            || representation.alignment != component.alignment
            || component.offset % component.alignment != 0
            || component
                .offset
                .checked_add(representation.size)
                .is_none_or(|end| end > layout.size)
        {
            return Err(ConsumedVectorMapError::UnsupportedTrivialDirectElement);
        }
        components.push(TrivialVectorMapComponentPlan {
            semantic_path: component.path.iter().copied().collect(),
            physical_offset: component.offset,
            machine_type: component.ty,
            component_size: representation.size,
            required_alignment: component.alignment,
        });
    }
    components.sort_by(|left, right| left.semantic_path.cmp(&right.semantic_path));
    if components
        .windows(2)
        .any(|window| window[0].semantic_path == window[1].semantic_path)
    {
        return Err(ConsumedVectorMapError::UnsupportedTrivialDirectElement);
    }
    Ok(TrivialVectorMapElementPlan {
        layout_fingerprint: layout.stable_fingerprint,
        local_representation: layout.representation,
        element_size: layout.size,
        element_stride: layout.stride,
        element_alignment: layout.alignment,
        components: components.into_boxed_slice(),
    })
}

fn validate_mapper_signature(
    mapper: TrivialVectorMapMapper,
    source: &TrivialVectorMapElementPlan,
    destination: &TrivialVectorMapElementPlan,
) -> Result<(), ConsumedVectorMapError> {
    if source.components.len() != mapper.expected_source_component_count()
        || source
            .components
            .iter()
            .any(|component| component.machine_type != LirType::I64)
    {
        return Err(ConsumedVectorMapError::MapperDomainMismatch);
    }
    if destination.components.len() != mapper.expected_destination_component_count()
        || destination
            .components
            .iter()
            .any(|component| component.machine_type != LirType::I64)
    {
        return Err(ConsumedVectorMapError::MapperCodomainMismatch);
    }
    Ok(())
}

fn vector_carrier_identity(
    layout: StableVectorElementLayoutFingerprint,
) -> StableVectorMapCarrierIdentity {
    let mut canonical = Vec::new();
    canonical.extend_from_slice(b"Vector\0");
    push_fingerprint(&mut canonical, layout.0);
    StableVectorMapCarrierIdentity(fingerprint_bytes(
        "loom.vector.concrete-carrier.v1",
        &canonical,
    ))
}

fn mapper_identity(mapper: TrivialVectorMapMapper) -> StableVectorMapMapperIdentity {
    StableVectorMapMapperIdentity(fingerprint_bytes(
        "loom.vector.trivial-mapper.v1",
        &mapper.stable_tag().to_le_bytes(),
    ))
}

fn signature_identity(
    source: &TrivialVectorMapElementPlan,
    destination: &TrivialVectorMapElementPlan,
) -> StableVectorMapSignatureIdentity {
    let mut canonical = Vec::new();
    encode_element(&mut canonical, source);
    encode_element(&mut canonical, destination);
    StableVectorMapSignatureIdentity(fingerprint_bytes(
        "loom.vector.mapper-signature.v1",
        &canonical,
    ))
}

#[allow(clippy::too_many_arguments)]
fn encode_plan(
    source_layout: &VectorElementLayout,
    destination_layout: &VectorElementLayout,
    source_vector: StableVectorMapCarrierIdentity,
    destination_vector: StableVectorMapCarrierIdentity,
    source: &TrivialVectorMapElementPlan,
    destination: &TrivialVectorMapElementPlan,
    mapper: TrivialVectorMapMapper,
    mapper_identity: StableVectorMapMapperIdentity,
    signature_identity: StableVectorMapSignatureIdentity,
    contract: TrivialVectorMapperOperationalContract,
    source_protocol: SourceTraversalProtocol,
    destination_protocol: DestinationCommitProtocol,
    destruction_protocol: SourceDestructionProtocol,
    allocation_protocol: DestinationAllocationProtocol,
) -> Box<[u8]> {
    let mut canonical = Vec::new();
    canonical.extend_from_slice(b"LOOM\0VECTOR_CONSUMED_MAP_PLAN\0");
    push_u32(&mut canonical, CONSUMED_VECTOR_MAP_PLAN_VERSION);
    encode_bytes(&mut canonical, &source_layout.canonical_encoding);
    encode_bytes(&mut canonical, &destination_layout.canonical_encoding);
    push_fingerprint(&mut canonical, source_vector.0);
    push_fingerprint(&mut canonical, destination_vector.0);
    encode_element(&mut canonical, source);
    encode_element(&mut canonical, destination);
    push_u16(&mut canonical, mapper.stable_tag());
    push_fingerprint(&mut canonical, mapper_identity.0);
    push_fingerprint(&mut canonical, signature_identity.0);
    for flag in [
        contract.statically_resolved,
        contract.total,
        contract.pure,
        contract.status_free,
        contract.trap_free,
        contract.allocation_free,
        contract.ownership_trivial,
        contract.deterministic,
        contract.managed_capture,
        contract.dynamic_dispatch,
    ] {
        push_u8(&mut canonical, u8::from(flag));
    }
    push_u16(
        &mut canonical,
        match source_protocol {
            SourceTraversalProtocol::AscendingConsumedPrefixV1 => 0,
        },
    );
    push_u16(
        &mut canonical,
        match destination_protocol {
            DestinationCommitProtocol::StrictInitializedPrefixV1 => 0,
        },
    );
    push_u16(
        &mut canonical,
        match destruction_protocol {
            SourceDestructionProtocol::FreeTrivialAllocationAfterFinalReadV1 => 0,
        },
    );
    push_u16(
        &mut canonical,
        match allocation_protocol {
            DestinationAllocationProtocol::DistinctDestinationAllocationV1 => 0,
        },
    );
    canonical.into_boxed_slice()
}

fn encode_element(canonical: &mut Vec<u8>, element: &TrivialVectorMapElementPlan) {
    push_fingerprint(canonical, element.layout_fingerprint.0);
    push_u32(canonical, element.element_size);
    push_u32(canonical, element.element_stride);
    push_u32(canonical, element.element_alignment);
    push_u64(canonical, element.components.len() as u64);
    for component in element.components.iter() {
        push_u64(canonical, component.semantic_path.len() as u64);
        for ordinal in component.semantic_path.iter().copied() {
            push_u16(canonical, ordinal);
        }
        push_u8(canonical, lir_type_tag(component.machine_type));
        push_u32(canonical, component.physical_offset);
        push_u32(canonical, component.component_size);
        push_u32(canonical, component.required_alignment);
    }
}

fn fingerprint_bytes(domain: &'static str, bytes: &[u8]) -> StableCandidateFingerprint {
    digest_canonical_bytes(domain, bytes)
}

fn push_fingerprint(bytes: &mut Vec<u8>, fingerprint: StableCandidateFingerprint) {
    for lane in fingerprint.0 {
        push_u64(bytes, lane);
    }
}

fn push_u8(bytes: &mut Vec<u8>, value: u8) {
    bytes.push(value);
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckedVectorMapAllocation {
    pub payload_bytes: u64,
    pub payload_offset: u64,
    pub allocation_alignment: u64,
    pub allocation_size: u64,
    pub target_maximum_object_size: u64,
    pub allocator_maximum_object_size: u64,
    pub prefix_capacity: u64,
}

/// Implements `impl:COLL-VECTOR-CONSUMED-MAP-ALLOCATION-PROOF`.
/// Validates `impl:COLL-VECTOR-CONSUMED-MAP-ALLOCATION-PROOF-VALIDATOR`.
pub fn checked_destination_map_allocation(
    length: u64,
    destination: &TrivialVectorMapElementPlan,
    target: &TargetDataLayout,
    allocator_maximum_object_size: u64,
    prefix_capacity: u64,
) -> Result<CheckedVectorMapAllocation, ConsumedVectorMapError> {
    if length > prefix_capacity {
        return Err(ConsumedVectorMapError::DestinationLengthExceedsPrefixCapacity);
    }
    let payload_bytes = length
        .checked_mul(u64::from(destination.element_stride))
        .ok_or(ConsumedVectorMapError::DestinationPayloadSizeOverflow)?;
    let allocation_alignment =
        u64::from(target.pointer_alignment.max(destination.element_alignment));
    let payload_offset = checked_align_up(
        VECTOR_RUNTIME_HEADER_BYTES,
        allocation_alignment,
        ConsumedVectorMapError::DestinationPayloadOffsetOverflow,
    )?;
    let allocation_end = payload_offset
        .checked_add(payload_bytes)
        .ok_or(ConsumedVectorMapError::DestinationAllocationSizeOverflow)?;
    let allocation_size = checked_align_up(
        allocation_end,
        allocation_alignment,
        ConsumedVectorMapError::DestinationAllocationSizeOverflow,
    )?;
    let target_maximum_object_size = maximum_safe_allocation_bytes(target)
        .map_err(|_| ConsumedVectorMapError::DestinationAllocationExceedsTargetLimit)?;
    if allocation_size > target_maximum_object_size {
        return Err(ConsumedVectorMapError::DestinationAllocationExceedsTargetLimit);
    }
    if allocation_size > allocator_maximum_object_size {
        return Err(ConsumedVectorMapError::DestinationAllocationExceedsAllocatorLimit);
    }
    Ok(CheckedVectorMapAllocation {
        payload_bytes,
        payload_offset,
        allocation_alignment,
        allocation_size,
        target_maximum_object_size,
        allocator_maximum_object_size,
        prefix_capacity,
    })
}

fn checked_align_up(
    value: u64,
    alignment: u64,
    overflow: ConsumedVectorMapError,
) -> Result<u64, ConsumedVectorMapError> {
    if alignment == 0 || !alignment.is_power_of_two() {
        return Err(ConsumedVectorMapError::UnsupportedTrivialDirectElement);
    }
    value
        .checked_add(alignment - 1)
        .map(|value| value & !(alignment - 1))
        .ok_or(overflow)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VectorMapAllocationRange {
    pub base: u64,
    pub size: u64,
}

impl VectorMapAllocationRange {
    pub fn checked_end(self, target: &TargetDataLayout) -> Result<u64, ConsumedVectorMapError> {
        let pointer_bits = target
            .pointer_size
            .checked_mul(8)
            .ok_or(ConsumedVectorMapError::AllocationRangeEndOverflow)?;
        let maximum_address = if pointer_bits == 64 {
            u64::MAX
        } else {
            1_u64
                .checked_shl(pointer_bits)
                .and_then(|value| value.checked_sub(1))
                .ok_or(ConsumedVectorMapError::AllocationRangeEndOverflow)?
        };
        let end = self
            .base
            .checked_add(self.size)
            .ok_or(ConsumedVectorMapError::AllocationRangeEndOverflow)?;
        if end > maximum_address {
            return Err(ConsumedVectorMapError::AllocationRangeEndOverflow);
        }
        Ok(end)
    }
}

/// Validates `impl:COLL-VECTOR-CONSUMED-MAP-DISJOINT-ALLOCATION-VALIDATOR`.
pub fn validate_disjoint_live_allocations(
    source: VectorMapAllocationRange,
    destination: VectorMapAllocationRange,
    target: &TargetDataLayout,
) -> Result<(), ConsumedVectorMapError> {
    let source_end = source.checked_end(target)?;
    let destination_end = destination.checked_end(target)?;
    if source.base == destination.base {
        return Err(ConsumedVectorMapError::SourceDestinationAliasing);
    }
    if source_end <= destination.base || destination_end <= source.base {
        return Ok(());
    }
    Err(ConsumedVectorMapError::VectorMapLiveAllocationOverlap)
}

pub fn validate_disjoint_live_allocation_proofs(
    source: &PublishedVectorAllocationProof,
    destination: &PublishedVectorAllocationProof,
    target: &SelectedTarget,
) -> Result<(), ConsumedVectorMapError> {
    source
        .validate_integrity(target)
        .map_err(|_| ConsumedVectorMapError::AllocationRangeEndOverflow)?;
    destination
        .validate_integrity(target)
        .map_err(|_| ConsumedVectorMapError::AllocationRangeEndOverflow)?;
    let source = source.complete_allocation();
    let destination = destination.complete_allocation();
    if source.base() == destination.base() {
        return Err(ConsumedVectorMapError::SourceDestinationAliasing);
    }
    if source.overlaps(destination) {
        return Err(ConsumedVectorMapError::VectorMapLiveAllocationOverlap);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrivialVectorAuthorityState {
    Published,
    Mapping,
    Destroyed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishedTrivialVectorAuthority {
    pub vector_identity: StableVectorMapCarrierIdentity,
    pub layout_fingerprint: StableVectorElementLayoutFingerprint,
    pub length: u64,
    pub allocation: PublishedVectorAllocationProof,
    pub unique_owner: bool,
    pub active_interior_borrows: u32,
    pub active_destructive_operations: u32,
    pub state: TrivialVectorAuthorityState,
    pub version: u64,
}

impl PublishedTrivialVectorAuthority {
    pub fn observe(&self) -> Result<(), ConsumedVectorMapError> {
        match self.state {
            TrivialVectorAuthorityState::Published => Ok(()),
            TrivialVectorAuthorityState::Mapping => {
                Err(ConsumedVectorMapError::SourceObserverAfterMappingBegins)
            }
            TrivialVectorAuthorityState::Destroyed => {
                Err(ConsumedVectorMapError::SourceNotPublished)
            }
        }
    }

    pub(crate) fn snapshot(&self) -> TrivialVectorAuthoritySnapshot {
        TrivialVectorAuthoritySnapshot {
            vector_identity: self.vector_identity,
            layout_fingerprint: self.layout_fingerprint,
            length: self.length,
            allocation: self.allocation.clone(),
            unique_owner: self.unique_owner,
            active_interior_borrows: self.active_interior_borrows,
            active_destructive_operations: self.active_destructive_operations,
            state: self.state,
            version: self.version,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TrivialVectorAuthoritySnapshot {
    vector_identity: StableVectorMapCarrierIdentity,
    layout_fingerprint: StableVectorElementLayoutFingerprint,
    length: u64,
    allocation: PublishedVectorAllocationProof,
    unique_owner: bool,
    active_interior_borrows: u32,
    active_destructive_operations: u32,
    state: TrivialVectorAuthorityState,
    version: u64,
}

#[derive(Debug)]
pub struct PreparedConsumedVectorMap {
    plan: StableConsumedVectorMapPlanFingerprint,
    source_snapshot: TrivialVectorAuthoritySnapshot,
    source_successor_version: u64,
    length: u64,
    destination_allocation: CheckedVectorMapAllocation,
    destination_allocation_proof: PublishedVectorAllocationProof,
    terminal: bool,
}

impl PreparedConsumedVectorMap {
    pub fn destination_allocation(&self) -> CheckedVectorMapAllocation {
        self.destination_allocation
    }

    pub fn destination_allocation_proof(&self) -> &PublishedVectorAllocationProof {
        &self.destination_allocation_proof
    }

    pub fn destination_range(&self) -> AddressRange {
        self.destination_allocation_proof.complete_allocation()
    }

    pub fn abandon(
        mut self,
        source: &PublishedTrivialVectorAuthority,
    ) -> Result<(), ConsumedVectorMapError> {
        self.validate_source(source)?;
        if self.terminal {
            return Err(ConsumedVectorMapError::PreparedMapAlreadyEnded);
        }
        self.terminal = true;
        Ok(())
    }

    fn validate_source(
        &self,
        source: &PublishedTrivialVectorAuthority,
    ) -> Result<(), ConsumedVectorMapError> {
        if self.terminal
            || source.snapshot() != self.source_snapshot
            || source.state != TrivialVectorAuthorityState::Published
        {
            return Err(ConsumedVectorMapError::StalePreparedMap);
        }
        Ok(())
    }
}

/// Implements `impl:COLL-VECTOR-CONSUMED-MAP-PREFLIGHT`.
/// Validates `impl:COLL-VECTOR-CONSUMED-MAP-PREFLIGHT-VALIDATOR`.
#[allow(clippy::too_many_arguments)]
pub fn prepare_consumed_vector_map(
    source: &PublishedTrivialVectorAuthority,
    plan: &ConsumedVectorMapPlan,
    target: &SelectedTarget,
    destination_base: u64,
    allocator_maximum_object_size: u64,
    prefix_capacity: u64,
) -> Result<PreparedConsumedVectorMap, ConsumedVectorMapError> {
    if source.state != TrivialVectorAuthorityState::Published {
        return Err(ConsumedVectorMapError::SourceNotPublished);
    }
    if !source.unique_owner {
        return Err(ConsumedVectorMapError::SourceNotUnique);
    }
    if source.active_interior_borrows != 0 {
        return Err(ConsumedVectorMapError::SourceHasLiveInteriorBorrow);
    }
    if source.active_destructive_operations != 0 {
        return Err(ConsumedVectorMapError::SourceHasActiveOperation);
    }
    if source.vector_identity != plan.source_vector_identity
        || source.layout_fingerprint != plan.source_element.layout_fingerprint
        || source.length != source.allocation.length()
        || source.allocation.element_size() != plan.source_element.element_size
        || source.allocation.element_stride() != plan.source_element.element_stride
        || source.allocation.payload_alignment() != plan.source_element.element_alignment
    {
        return Err(ConsumedVectorMapError::SourceLayoutMismatch);
    }
    source
        .allocation
        .validate_integrity(target)
        .map_err(|_| ConsumedVectorMapError::SourceLayoutMismatch)?;
    let source_successor_version = source
        .version
        .checked_add(1)
        .ok_or(ConsumedVectorMapError::AuthorityVersionExhausted)?;
    let destination_allocation = checked_destination_map_allocation(
        source.length,
        &plan.destination_element,
        target.layout(),
        allocator_maximum_object_size,
        prefix_capacity,
    )?;
    let destination_allocation_proof = PublishedVectorAllocationProof::new(
        destination_base,
        source.length,
        plan.destination_element.element_size,
        plan.destination_element.element_stride,
        plan.destination_element.element_alignment,
        target,
        allocator_maximum_object_size,
    )
    .map_err(map_allocation_proof_error)?;
    validate_disjoint_live_allocation_proofs(
        &source.allocation,
        &destination_allocation_proof,
        target,
    )?;
    Ok(PreparedConsumedVectorMap {
        plan: plan.stable_fingerprint,
        source_snapshot: source.snapshot(),
        source_successor_version,
        length: source.length,
        destination_allocation,
        destination_allocation_proof,
        terminal: false,
    })
}

fn map_allocation_proof_error(error: VectorAllocationProofError) -> ConsumedVectorMapError {
    match error {
        VectorAllocationProofError::PayloadSizeOverflow => {
            ConsumedVectorMapError::DestinationPayloadSizeOverflow
        }
        VectorAllocationProofError::PayloadOffsetOverflow => {
            ConsumedVectorMapError::DestinationPayloadOffsetOverflow
        }
        VectorAllocationProofError::AllocationSizeOverflow
        | VectorAllocationProofError::AddressRangeEndOverflow => {
            ConsumedVectorMapError::DestinationAllocationSizeOverflow
        }
        VectorAllocationProofError::TargetLimitExceeded
        | VectorAllocationProofError::NativeOffsetNotRepresentable => {
            ConsumedVectorMapError::DestinationAllocationExceedsTargetLimit
        }
        VectorAllocationProofError::AllocatorLimitExceeded => {
            ConsumedVectorMapError::DestinationAllocationExceedsAllocatorLimit
        }
        _ => ConsumedVectorMapError::UnsupportedTrivialDirectElement,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrivialVectorElementValue {
    pub components: Box<[i64]>,
}

impl TrivialVectorElementValue {
    pub fn scalar(value: i64) -> Self {
        Self {
            components: Box::new([value]),
        }
    }

    pub fn pair(first: i64, second: i64) -> Self {
        Self {
            components: Box::new([first, second]),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConsumedVectorMapEvent {
    DestinationAllocated {
        bytes: u64,
    },
    SourceComponentLoaded {
        index: u64,
        component_ordinal: u32,
        value: i64,
    },
    MapperEvaluated {
        index: u64,
        input: Box<[i64]>,
        output: Box<[i64]>,
    },
    DestinationComponentStored {
        index: u64,
        component_ordinal: u32,
        value: i64,
    },
    DualPrefixAdvanced {
        source_consumed_prefix: u64,
        destination_initialized_prefix: u64,
    },
    SourceAllocationFreed,
    DestinationPublished,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LegalConsumedVectorMapInstruction {
    LoadSourceComponent { index: u64, component_ordinal: u32 },
    EvaluateMapper { index: u64 },
    StoreDestinationComponent { index: u64, component_ordinal: u32 },
    AdvanceDualPrefix { index: u64 },
    FreeSourceAllocation,
    PublishDestination,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegalizedConsumedVectorMap {
    pub plan: StableConsumedVectorMapPlanFingerprint,
    pub length: u64,
    pub instructions: Box<[LegalConsumedVectorMapInstruction]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsumedVectorMapExecution {
    pub values: Box<[TrivialVectorElementValue]>,
    pub events: Box<[ConsumedVectorMapEvent]>,
    pub source_consumed_prefix: u64,
    pub destination_initialized_prefix: u64,
    pub retains: u64,
    pub releases: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishedTrivialVector {
    pub authority: PublishedTrivialVectorAuthority,
    pub values: Box<[TrivialVectorElementValue]>,
    pub events: Box<[ConsumedVectorMapEvent]>,
}

/// Produces the backend-legal semantic schedule. Final machine scheduling may
/// move independent address arithmetic, but may not violate these dataflow
/// dependencies.
/// Implements `impl:COLL-VECTOR-CONSUMED-MAP-DATAFLOW`.
pub fn legalize_consumed_vector_map(
    plan: &ConsumedVectorMapPlan,
    length: u64,
) -> LegalizedConsumedVectorMap {
    let mut instructions = Vec::new();
    for index in 0..length {
        for component_ordinal in 0..plan.source_element.components.len() as u32 {
            instructions.push(LegalConsumedVectorMapInstruction::LoadSourceComponent {
                index,
                component_ordinal,
            });
        }
        instructions.push(LegalConsumedVectorMapInstruction::EvaluateMapper { index });
        for component_ordinal in 0..plan.destination_element.components.len() as u32 {
            instructions.push(
                LegalConsumedVectorMapInstruction::StoreDestinationComponent {
                    index,
                    component_ordinal,
                },
            );
        }
        instructions.push(LegalConsumedVectorMapInstruction::AdvanceDualPrefix { index });
    }
    instructions.push(LegalConsumedVectorMapInstruction::FreeSourceAllocation);
    instructions.push(LegalConsumedVectorMapInstruction::PublishDestination);
    LegalizedConsumedVectorMap {
        plan: plan.stable_fingerprint,
        length,
        instructions: instructions.into_boxed_slice(),
    }
}

/// Validates `impl:COLL-VECTOR-CONSUMED-MAP-DATAFLOW-VALIDATOR`.
pub fn validate_legalized_consumed_vector_map(
    plan: &ConsumedVectorMapPlan,
    legalized: &LegalizedConsumedVectorMap,
) -> Result<(), ConsumedVectorMapError> {
    if legalized.plan != plan.stable_fingerprint {
        return Err(ConsumedVectorMapError::PreparedMapPlanMismatch);
    }
    let expected = legalize_consumed_vector_map(plan, legalized.length);
    if expected.instructions != legalized.instructions {
        return Err(ConsumedVectorMapError::InvalidConsumedMapSchedule);
    }
    Ok(())
}

/// Implements `impl:COLL-VECTOR-CONSUMED-MAP-EXECUTION`.
/// Validates `impl:COLL-VECTOR-CONSUMED-MAP-EXECUTION-VALIDATOR`.
pub fn execute_legalized_consumed_vector_map(
    plan: &ConsumedVectorMapPlan,
    legalized: &LegalizedConsumedVectorMap,
    source_values: &[TrivialVectorElementValue],
    destination_allocation_size: u64,
) -> Result<ConsumedVectorMapExecution, ConsumedVectorMapError> {
    validate_legalized_consumed_vector_map(plan, legalized)?;
    if source_values.len() as u64 != legalized.length {
        return Err(ConsumedVectorMapError::SourceValueLengthMismatch);
    }
    validate_element_values(source_values, &plan.source_element)?;

    let mut source_prefix = 0_u64;
    let mut destination_prefix = 0_u64;
    let mut output = Vec::with_capacity(source_values.len());
    let mut events = vec![ConsumedVectorMapEvent::DestinationAllocated {
        bytes: destination_allocation_size,
    }];
    for (index, element) in source_values.iter().enumerate() {
        let index = index as u64;
        for (component_ordinal, value) in element.components.iter().copied().enumerate() {
            events.push(ConsumedVectorMapEvent::SourceComponentLoaded {
                index,
                component_ordinal: component_ordinal as u32,
                value,
            });
        }
        let mapped = apply_trivial_mapper(plan.mapper, &element.components);
        if mapped.len() != plan.destination_element.components.len() {
            return Err(ConsumedVectorMapError::ElementValueShapeMismatch);
        }
        events.push(ConsumedVectorMapEvent::MapperEvaluated {
            index,
            input: element.components.clone(),
            output: mapped.clone(),
        });
        for (component_ordinal, value) in mapped.iter().copied().enumerate() {
            events.push(ConsumedVectorMapEvent::DestinationComponentStored {
                index,
                component_ordinal: component_ordinal as u32,
                value,
            });
        }
        output.push(TrivialVectorElementValue { components: mapped });
        source_prefix = source_prefix
            .checked_add(1)
            .ok_or(ConsumedVectorMapError::InvalidConsumedMapPrefix)?;
        destination_prefix = destination_prefix
            .checked_add(1)
            .ok_or(ConsumedVectorMapError::InvalidConsumedMapPrefix)?;
        if source_prefix != index + 1 || destination_prefix != index + 1 {
            return Err(ConsumedVectorMapError::InvalidConsumedMapPrefix);
        }
        events.push(ConsumedVectorMapEvent::DualPrefixAdvanced {
            source_consumed_prefix: source_prefix,
            destination_initialized_prefix: destination_prefix,
        });
    }
    events.push(ConsumedVectorMapEvent::SourceAllocationFreed);
    events.push(ConsumedVectorMapEvent::DestinationPublished);
    Ok(ConsumedVectorMapExecution {
        values: output.into_boxed_slice(),
        events: events.into_boxed_slice(),
        source_consumed_prefix: source_prefix,
        destination_initialized_prefix: destination_prefix,
        retains: 0,
        releases: 0,
    })
}

pub fn commit_consumed_vector_map(
    mut prepared: PreparedConsumedVectorMap,
    source: &mut PublishedTrivialVectorAuthority,
    plan: &ConsumedVectorMapPlan,
    source_values: &[TrivialVectorElementValue],
) -> Result<PublishedTrivialVector, ConsumedVectorMapError> {
    prepared.validate_source(source)?;
    if prepared.plan != plan.stable_fingerprint {
        return Err(ConsumedVectorMapError::PreparedMapPlanMismatch);
    }
    if prepared.terminal {
        return Err(ConsumedVectorMapError::PreparedMapAlreadyEnded);
    }
    let legalized = legalize_consumed_vector_map(plan, prepared.length);
    let execution = execute_legalized_consumed_vector_map(
        plan,
        &legalized,
        source_values,
        prepared.destination_allocation.allocation_size,
    )?;
    source.state = TrivialVectorAuthorityState::Mapping;
    debug_assert!(source.observe().is_err());
    source.state = TrivialVectorAuthorityState::Destroyed;
    source.version = prepared.source_successor_version;
    prepared.terminal = true;
    Ok(PublishedTrivialVector {
        authority: PublishedTrivialVectorAuthority {
            vector_identity: plan.destination_vector_identity,
            layout_fingerprint: plan.destination_element.layout_fingerprint,
            length: prepared.length,
            allocation: prepared.destination_allocation_proof,
            unique_owner: true,
            active_interior_borrows: 0,
            active_destructive_operations: 0,
            state: TrivialVectorAuthorityState::Published,
            version: 0,
        },
        values: execution.values,
        events: execution.events,
    })
}

fn validate_element_values(
    values: &[TrivialVectorElementValue],
    element: &TrivialVectorMapElementPlan,
) -> Result<(), ConsumedVectorMapError> {
    if values
        .iter()
        .any(|value| value.components.len() != element.components.len())
    {
        return Err(ConsumedVectorMapError::ElementValueShapeMismatch);
    }
    Ok(())
}

fn apply_trivial_mapper(mapper: TrivialVectorMapMapper, input: &[i64]) -> Box<[i64]> {
    match mapper {
        TrivialVectorMapMapper::I64IncrementOne => Box::new([input[0].wrapping_add(1)]),
        TrivialVectorMapMapper::PairI64Sum => Box::new([input[0].wrapping_add(input[1])]),
        TrivialVectorMapMapper::I64DuplicateIncrement => {
            Box::new([input[0], input[0].wrapping_add(1)])
        }
        TrivialVectorMapMapper::PairI64Swap => Box::new([input[1], input[0]]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codegen::native_jit::compile_consumed_vector_map_kernel;
    use crate::compiler::representation_classifier::RepresentationClassifier;
    use crate::compiler::vector_element_layout::{
        VectorElementEvidence, derive_vector_element_layout,
    };
    use crate::compiler::vector_element_ownership::derive_vector_element_ownership_plan;
    use crate::lir::module::RepresentationTable;
    use crate::pcg::ids::CallableEntrySignatureId;
    use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
    use smallvec::smallvec;

    struct PlanFixture {
        target: SelectedTarget,
        representations: RepresentationTable,
        i64_layout: VectorElementLayout,
        pair_layout: VectorElementLayout,
        managed_layout: VectorElementLayout,
    }

    fn fixture(unrelated: u32) -> PlanFixture {
        let target = SelectedTarget::bootstrap_host();
        let mut structures = StructureGraph::new();
        for _ in 0..unrelated {
            structures.nodes.push(ConcreteStructure::Unit);
        }
        let i64_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::I64));
        let pair_structure = structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec![i64_structure, i64_structure],
        });
        let managed_structure = structures.nodes.push(ConcreteStructure::Closure);
        let mut representations = RepresentationTable::bootstrap(target.layout()).unwrap();
        for ordinal in 0..unrelated {
            representations
                .push_callable(CallableEntrySignatureId::from_u32(ordinal), target.layout())
                .unwrap();
        }
        let i64_representation = RepresentationClassifier::classify_vector_element(
            i64_structure,
            &structures,
            &mut representations,
            target.layout(),
        )
        .unwrap();
        let pair_representation = RepresentationClassifier::classify_vector_element(
            pair_structure,
            &structures,
            &mut representations,
            target.layout(),
        )
        .unwrap();
        let managed_representation = representations
            .push_callable(
                CallableEntrySignatureId::from_u32(unrelated),
                target.layout(),
            )
            .unwrap();
        let derive = |structure, representation| {
            derive_vector_element_layout(
                structure,
                representation,
                &structures,
                &representations,
                &target,
                VectorElementEvidence::Static,
            )
            .unwrap()
        };
        let i64_layout = derive(i64_structure, i64_representation);
        let pair_layout = derive(pair_structure, pair_representation);
        let managed_layout = derive(managed_structure, managed_representation);
        PlanFixture {
            target,
            i64_layout,
            pair_layout,
            managed_layout,
            representations,
        }
    }

    fn plan(
        fixture: &PlanFixture,
        source: &VectorElementLayout,
        destination: &VectorElementLayout,
        mapper: TrivialVectorMapMapper,
    ) -> ConsumedVectorMapPlan {
        derive_consumed_vector_map_plan(
            Some(source),
            Some(destination),
            &fixture.representations,
            mapper,
            TrivialVectorMapperOperationalContract::accepted(),
        )
        .unwrap()
    }

    fn published_source(
        target: &SelectedTarget,
        plan: &ConsumedVectorMapPlan,
        length: u64,
    ) -> PublishedTrivialVectorAuthority {
        PublishedTrivialVectorAuthority {
            vector_identity: plan.source_vector_identity,
            layout_fingerprint: plan.source_element.layout_fingerprint,
            length,
            allocation: PublishedVectorAllocationProof::new(
                0x1000,
                length,
                plan.source_element.element_size,
                plan.source_element.element_stride,
                plan.source_element.element_alignment,
                target,
                u64::MAX,
            )
            .unwrap(),
            unique_owner: true,
            active_interior_borrows: 0,
            active_destructive_operations: 0,
            state: TrivialVectorAuthorityState::Published,
            version: 7,
        }
    }

    #[test]
    fn v24a_prepared_token_rejects_allocation_change() {
        let fixture = fixture(0);
        let plan = plan(
            &fixture,
            &fixture.i64_layout,
            &fixture.i64_layout,
            TrivialVectorMapMapper::I64IncrementOne,
        );
        let mut source = published_source(&fixture.target, &plan, 2);
        let prepared = prepare_consumed_vector_map(
            &source,
            &plan,
            &fixture.target,
            0x8000,
            u64::MAX,
            u64::MAX,
        )
        .unwrap();
        source.allocation = PublishedVectorAllocationProof::new(
            0x2000,
            2,
            plan.source_element.element_size,
            plan.source_element.element_stride,
            plan.source_element.element_alignment,
            &fixture.target,
            u64::MAX,
        )
        .unwrap();
        assert_eq!(
            prepared.abandon(&source),
            Err(ConsumedVectorMapError::StalePreparedMap)
        );
    }

    #[test]
    fn v24a_rejects_version_exhaustion_before_mapping() {
        let fixture = fixture(0);
        let plan = plan(
            &fixture,
            &fixture.i64_layout,
            &fixture.i64_layout,
            TrivialVectorMapMapper::I64IncrementOne,
        );
        let mut source = published_source(&fixture.target, &plan, 0);
        source.version = u64::MAX;
        assert!(matches!(
            prepare_consumed_vector_map(
                &source,
                &plan,
                &fixture.target,
                0x8000,
                u64::MAX,
                u64::MAX,
            ),
            Err(ConsumedVectorMapError::AuthorityVersionExhausted)
        ));
        assert_eq!(source.state, TrivialVectorAuthorityState::Published);
    }

    #[test]
    fn all_four_direct_trivial_map_plans_keep_source_and_destination_geometry_separate() {
        let fixture = fixture(0);
        for (source, destination, mapper, counts) in [
            (
                &fixture.i64_layout,
                &fixture.i64_layout,
                TrivialVectorMapMapper::I64IncrementOne,
                (1, 1),
            ),
            (
                &fixture.pair_layout,
                &fixture.i64_layout,
                TrivialVectorMapMapper::PairI64Sum,
                (2, 1),
            ),
            (
                &fixture.i64_layout,
                &fixture.pair_layout,
                TrivialVectorMapMapper::I64DuplicateIncrement,
                (1, 2),
            ),
            (
                &fixture.pair_layout,
                &fixture.pair_layout,
                TrivialVectorMapMapper::PairI64Swap,
                (2, 2),
            ),
        ] {
            let plan = plan(&fixture, source, destination, mapper);
            assert_eq!(plan.source_element.components.len(), counts.0);
            assert_eq!(plan.destination_element.components.len(), counts.1);
            assert_eq!(plan.source_element.element_stride, source.stride);
            assert_eq!(plan.destination_element.element_stride, destination.stride);
        }
    }

    #[test]
    fn consumed_map_plan_is_stable_across_unrelated_local_arenas() {
        let first = fixture(0);
        let second = fixture(5);
        // Scalar I64 is a bootstrap representation and intentionally keeps its
        // local ID. The product is allocated after the unrelated callable
        // entries, proving that at least one selected arena identity differs.
        assert_ne!(
            first.pair_layout.representation,
            second.pair_layout.representation
        );
        let first = plan(
            &first,
            &first.pair_layout,
            &first.i64_layout,
            TrivialVectorMapMapper::PairI64Sum,
        );
        let second = plan(
            &second,
            &second.pair_layout,
            &second.i64_layout,
            TrivialVectorMapMapper::PairI64Sum,
        );
        assert_eq!(first.canonical_encoding, second.canonical_encoding);
        assert_eq!(first.stable_fingerprint, second.stable_fingerprint);
    }

    #[test]
    fn managed_unresolved_and_ineligible_mapper_plans_fail_closed() {
        let fixture = fixture(0);
        assert_eq!(
            derive_consumed_vector_map_plan(
                None,
                Some(&fixture.i64_layout),
                &fixture.representations,
                TrivialVectorMapMapper::I64IncrementOne,
                TrivialVectorMapperOperationalContract::accepted(),
            ),
            Err(ConsumedVectorMapError::UnresolvedSourceElement)
        );
        assert_eq!(
            derive_consumed_vector_map_plan(
                Some(&fixture.i64_layout),
                None,
                &fixture.representations,
                TrivialVectorMapMapper::I64IncrementOne,
                TrivialVectorMapperOperationalContract::accepted(),
            ),
            Err(ConsumedVectorMapError::UnresolvedDestinationElement)
        );
        assert_eq!(
            derive_consumed_vector_map_plan(
                Some(&fixture.managed_layout),
                Some(&fixture.i64_layout),
                &fixture.representations,
                TrivialVectorMapMapper::PairI64Sum,
                TrivialVectorMapperOperationalContract::accepted(),
            ),
            Err(ConsumedVectorMapError::VectorMapManagedElementRequiresV2_4B)
        );
        assert!(
            derive_vector_element_ownership_plan(&fixture.managed_layout, &fixture.representations)
                .is_ok()
        );
        let mut ineligible = TrivialVectorMapperOperationalContract::accepted();
        ineligible.managed_capture = true;
        assert_eq!(
            derive_consumed_vector_map_plan(
                Some(&fixture.i64_layout),
                Some(&fixture.i64_layout),
                &fixture.representations,
                TrivialVectorMapMapper::I64IncrementOne,
                ineligible,
            ),
            Err(ConsumedVectorMapError::MapperOperationalContractRejected)
        );
    }

    #[test]
    fn target_sized_destination_allocation_proves_header_payload_and_limits() {
        let fixture = fixture(0);
        let pair_to_i64 = plan(
            &fixture,
            &fixture.pair_layout,
            &fixture.i64_layout,
            TrivialVectorMapMapper::PairI64Sum,
        );
        let checked = checked_destination_map_allocation(
            3,
            &pair_to_i64.destination_element,
            fixture.target.layout(),
            u64::MAX,
            u32::MAX.into(),
        )
        .unwrap();
        assert_eq!(checked.payload_bytes, 24);
        assert!(checked.payload_offset >= VECTOR_RUNTIME_HEADER_BYTES);
        assert!(checked.allocation_size >= checked.payload_offset + checked.payload_bytes);

        let mut narrow = fixture.target.layout().clone();
        narrow.pointer_size = 4;
        narrow.pointer_alignment = 4;
        assert_eq!(
            checked_destination_map_allocation(
                1_u64 << 30,
                &pair_to_i64.destination_element,
                &narrow,
                u64::MAX,
                u64::MAX,
            ),
            Err(ConsumedVectorMapError::DestinationAllocationExceedsTargetLimit)
        );
        assert_eq!(
            checked_destination_map_allocation(
                1,
                &pair_to_i64.destination_element,
                fixture.target.layout(),
                1,
                u64::MAX,
            ),
            Err(ConsumedVectorMapError::DestinationAllocationExceedsAllocatorLimit)
        );
        assert_eq!(
            checked_destination_map_allocation(
                2,
                &pair_to_i64.destination_element,
                fixture.target.layout(),
                u64::MAX,
                1,
            ),
            Err(ConsumedVectorMapError::DestinationLengthExceedsPrefixCapacity)
        );
    }

    #[test]
    fn independent_live_allocations_reject_overlap_and_accept_adjacency() {
        let target = SelectedTarget::bootstrap_host();
        let source = VectorMapAllocationRange {
            base: 100,
            size: 40,
        };
        assert_eq!(
            validate_disjoint_live_allocations(
                source,
                VectorMapAllocationRange {
                    base: 120,
                    size: 40
                },
                target.layout(),
            ),
            Err(ConsumedVectorMapError::VectorMapLiveAllocationOverlap)
        );
        assert_eq!(
            validate_disjoint_live_allocations(
                source,
                VectorMapAllocationRange {
                    base: 100,
                    size: 40
                },
                target.layout(),
            ),
            Err(ConsumedVectorMapError::SourceDestinationAliasing)
        );
        assert!(
            validate_disjoint_live_allocations(
                source,
                VectorMapAllocationRange {
                    base: 140,
                    size: 40
                },
                target.layout(),
            )
            .is_ok()
        );
        assert_eq!(
            validate_disjoint_live_allocations(
                VectorMapAllocationRange {
                    base: u64::MAX - 4,
                    size: 8
                },
                VectorMapAllocationRange { base: 0, size: 1 },
                target.layout(),
            ),
            Err(ConsumedVectorMapError::AllocationRangeEndOverflow)
        );
    }

    #[test]
    fn complete_preflight_and_abandon_leave_the_source_published() {
        let fixture = fixture(0);
        let plan = plan(
            &fixture,
            &fixture.pair_layout,
            &fixture.i64_layout,
            TrivialVectorMapMapper::PairI64Sum,
        );
        let source = published_source(&fixture.target, &plan, 3);
        let prepared = prepare_consumed_vector_map(
            &source,
            &plan,
            &fixture.target,
            0x4000,
            u64::MAX,
            u32::MAX.into(),
        )
        .unwrap();
        assert_ne!(
            source.allocation.complete_allocation().base(),
            prepared.destination_range().base()
        );
        prepared.abandon(&source).unwrap();
        assert_eq!(source.state, TrivialVectorAuthorityState::Published);
        source.observe().unwrap();
    }

    #[test]
    fn every_preflight_rejection_preserves_source_authority() {
        let fixture = fixture(0);
        let plan = plan(
            &fixture,
            &fixture.i64_layout,
            &fixture.pair_layout,
            TrivialVectorMapMapper::I64DuplicateIncrement,
        );
        for mutate in 0..5 {
            let mut source = published_source(&fixture.target, &plan, 2);
            match mutate {
                0 => source.state = TrivialVectorAuthorityState::Destroyed,
                1 => source.unique_owner = false,
                2 => source.active_interior_borrows = 1,
                3 => source.active_destructive_operations = 1,
                4 => source.layout_fingerprint = fixture.pair_layout.stable_fingerprint,
                _ => unreachable!(),
            }
            let before = source.clone();
            assert!(
                prepare_consumed_vector_map(
                    &source,
                    &plan,
                    &fixture.target,
                    0x4000,
                    u64::MAX,
                    u32::MAX.into(),
                )
                .is_err()
            );
            assert_eq!(source, before);
        }
    }

    #[test]
    fn stable_plan_cache_fails_closed_on_forced_digest_collision() {
        let fixture = fixture(0);
        let first = plan(
            &fixture,
            &fixture.i64_layout,
            &fixture.i64_layout,
            TrivialVectorMapMapper::I64IncrementOne,
        );
        let second = plan(
            &fixture,
            &fixture.pair_layout,
            &fixture.i64_layout,
            TrivialVectorMapMapper::PairI64Sum,
        );
        let mut cache = ConsumedVectorMapPlanCache::default();
        cache.intern(first.clone()).unwrap();
        assert_eq!(
            cache.insert_with_fingerprint(first.stable_fingerprint, &second.canonical_encoding),
            Err(ConsumedVectorMapError::StablePlanHashCollision)
        );
    }

    fn matrix_values(mapper: TrivialVectorMapMapper) -> Vec<TrivialVectorElementValue> {
        match mapper {
            TrivialVectorMapMapper::I64IncrementOne
            | TrivialVectorMapMapper::I64DuplicateIncrement => {
                vec![
                    TrivialVectorElementValue::scalar(-2),
                    TrivialVectorElementValue::scalar(0),
                    TrivialVectorElementValue::scalar(i64::MAX),
                ]
            }
            TrivialVectorMapMapper::PairI64Sum | TrivialVectorMapMapper::PairI64Swap => {
                vec![
                    TrivialVectorElementValue::pair(1, 2),
                    TrivialVectorElementValue::pair(-5, 8),
                    TrivialVectorElementValue::pair(i64::MAX, 1),
                ]
            }
        }
    }

    #[test]
    fn abstract_legalized_and_native_execution_agree_for_the_full_representation_matrix() {
        let fixture = fixture(0);
        for (source_layout, destination_layout, mapper) in [
            (
                &fixture.i64_layout,
                &fixture.i64_layout,
                TrivialVectorMapMapper::I64IncrementOne,
            ),
            (
                &fixture.pair_layout,
                &fixture.i64_layout,
                TrivialVectorMapMapper::PairI64Sum,
            ),
            (
                &fixture.i64_layout,
                &fixture.pair_layout,
                TrivialVectorMapMapper::I64DuplicateIncrement,
            ),
            (
                &fixture.pair_layout,
                &fixture.pair_layout,
                TrivialVectorMapMapper::PairI64Swap,
            ),
        ] {
            let plan = plan(&fixture, source_layout, destination_layout, mapper);
            let values = matrix_values(mapper);
            let allocation = checked_destination_map_allocation(
                values.len() as u64,
                &plan.destination_element,
                fixture.target.layout(),
                u64::MAX,
                u64::MAX,
            )
            .unwrap();
            let legalized = legalize_consumed_vector_map(&plan, values.len() as u64);
            let abstract_execution = execute_legalized_consumed_vector_map(
                &plan,
                &legalized,
                &values,
                allocation.allocation_size,
            )
            .unwrap();
            assert_eq!(abstract_execution.retains, 0);
            assert_eq!(abstract_execution.releases, 0);
            assert_eq!(
                abstract_execution.source_consumed_prefix,
                values.len() as u64
            );
            assert_eq!(
                abstract_execution.destination_initialized_prefix,
                values.len() as u64
            );

            let native = compile_consumed_vector_map_kernel(&fixture.target, &plan).unwrap();
            let native_report = native.run(&values).unwrap();
            assert!(native_report.allocations_are_distinct);
            assert!(
                native_report.destination_storage_bytes() >= allocation.allocation_size as usize
            );
            assert_eq!(native_report.values, abstract_execution.values);
            assert_eq!(
                native_report.expected_semantic_events,
                abstract_execution.events
            );
            assert_eq!(
                native.audit().source_scalar_loads_per_element,
                plan.source_element.components.len() as u32
            );
            assert_eq!(
                native.audit().destination_scalar_stores_per_element,
                plan.destination_element.components.len() as u32
            );
            assert_eq!(native.audit().mapper_evaluations_per_element, 1);
            assert_eq!(native.audit().retains, 0);
            assert_eq!(native.audit().releases, 0);
            assert_eq!(native.audit().padding_loads, 0);
            assert_eq!(native.audit().padding_stores, 0);
            assert!(native.audit().native_code_bytes > 0);
            assert!(native.clif().contains("load.i64"));
            assert!(native.clif().contains("store "));
        }
    }

    #[test]
    fn empty_maps_free_the_source_before_publishing_an_empty_destination() {
        let fixture = fixture(0);
        let plan = plan(
            &fixture,
            &fixture.pair_layout,
            &fixture.i64_layout,
            TrivialVectorMapMapper::PairI64Sum,
        );
        let allocation = checked_destination_map_allocation(
            0,
            &plan.destination_element,
            fixture.target.layout(),
            u64::MAX,
            u64::MAX,
        )
        .unwrap();
        let legalized = legalize_consumed_vector_map(&plan, 0);
        let execution = execute_legalized_consumed_vector_map(
            &plan,
            &legalized,
            &[],
            allocation.allocation_size,
        )
        .unwrap();
        assert_eq!(
            execution.events.as_ref(),
            [
                ConsumedVectorMapEvent::DestinationAllocated {
                    bytes: allocation.allocation_size,
                },
                ConsumedVectorMapEvent::SourceAllocationFreed,
                ConsumedVectorMapEvent::DestinationPublished,
            ]
        );
        let native = compile_consumed_vector_map_kernel(&fixture.target, &plan).unwrap();
        let native_report = native.run(&[]).unwrap();
        assert_eq!(native_report.values, execution.values);
        assert_eq!(native_report.expected_semantic_events, execution.events);
    }

    #[test]
    fn semantic_commit_consumes_the_source_and_publishes_only_the_destination() {
        let fixture = fixture(0);
        let plan = plan(
            &fixture,
            &fixture.i64_layout,
            &fixture.pair_layout,
            TrivialVectorMapMapper::I64DuplicateIncrement,
        );
        let values = matrix_values(plan.mapper);
        let mut source = published_source(&fixture.target, &plan, values.len() as u64);
        let prepared = prepare_consumed_vector_map(
            &source,
            &plan,
            &fixture.target,
            0x4000,
            u64::MAX,
            u64::MAX,
        )
        .unwrap();
        let destination =
            commit_consumed_vector_map(prepared, &mut source, &plan, &values).unwrap();
        assert_eq!(source.state, TrivialVectorAuthorityState::Destroyed);
        assert!(source.observe().is_err());
        assert_eq!(
            destination.authority.state,
            TrivialVectorAuthorityState::Published
        );
        assert!(destination.authority.observe().is_ok());
        assert_eq!(
            destination.values.as_ref(),
            [
                TrivialVectorElementValue::pair(-2, -1),
                TrivialVectorElementValue::pair(0, 1),
                TrivialVectorElementValue::pair(i64::MAX, i64::MIN),
            ]
        );
    }

    #[test]
    fn legalizer_rejects_phase_reordering_and_prefix_tampering() {
        let fixture = fixture(0);
        let plan = plan(
            &fixture,
            &fixture.pair_layout,
            &fixture.pair_layout,
            TrivialVectorMapMapper::PairI64Swap,
        );
        let legal = legalize_consumed_vector_map(&plan, 2);
        validate_legalized_consumed_vector_map(&plan, &legal).unwrap();

        let mut reordered = legal.clone();
        reordered.instructions.swap(0, 2);
        assert_eq!(
            validate_legalized_consumed_vector_map(&plan, &reordered),
            Err(ConsumedVectorMapError::InvalidConsumedMapSchedule)
        );

        let mut duplicated_prefix = legal.clone();
        let mut duplicated_instructions = duplicated_prefix.instructions.into_vec();
        duplicated_instructions.insert(
            4,
            LegalConsumedVectorMapInstruction::AdvanceDualPrefix { index: 0 },
        );
        duplicated_prefix.instructions = duplicated_instructions.into_boxed_slice();
        assert_eq!(
            validate_legalized_consumed_vector_map(&plan, &duplicated_prefix),
            Err(ConsumedVectorMapError::InvalidConsumedMapSchedule)
        );

        let mut publish_early = legal;
        publish_early.instructions.swap(0, 9);
        assert_eq!(
            validate_legalized_consumed_vector_map(&plan, &publish_early),
            Err(ConsumedVectorMapError::InvalidConsumedMapSchedule)
        );
    }
}
