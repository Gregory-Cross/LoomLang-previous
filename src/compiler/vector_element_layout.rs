//! Classifier-derived physical element plans for `Vector<A>`.
//!
//! Loom semantic identity remains a structure/value-space identity. These
//! types are Rust implementation plans for one already-classified concrete
//! representation; they are not a Loom type ontology.

use crate::compiler::canonical_identity::{
    CanonicalIdentity, digest_canonical_bytes, encode_bytes, encode_fingerprint, encode_len,
};
use crate::compiler::lowering_plan::{PassingMode, RepresentationId};
use crate::compiler::optimizer_fingerprint::{StableCandidateFingerprint, fingerprint_structure};
use crate::compiler::target_layout::{DataLayoutIdentity, SelectedTarget, TargetDataLayout};
use crate::lir::ids::LirFunctionId;
use crate::lir::module::{OwnershipClass, RepresentationMemoryComponent, RepresentationTable};
use crate::lir::types::LirType;
use crate::pcg::ids::StructureId;
use crate::structure_graph::StructureGraph;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::Arc;

pub const VECTOR_ELEMENT_LAYOUT_SCHEMA_VERSION: u32 = 3;
const VECTOR_ELEMENT_LAYOUT_IDENTITY_DOMAIN: &str = "loom.vector.element-layout.v3";
pub const VECTOR_RUNTIME_HEADER_BYTES: u64 = 56;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct StableVectorElementLayoutFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VectorElementOwnershipProfile {
    Trivial,
    ManagedDirect { managed_component_count: u16 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VectorElementEvidence {
    Static,
    Dynamic,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VectorElementLayout {
    pub semantic_structure: StructureId,
    pub representation: RepresentationId,
    pub size: u32,
    pub alignment: u32,
    pub stride: u32,
    pub components: Box<[RepresentationMemoryComponent]>,
    pub ownership: VectorElementOwnershipProfile,
    pub drop_glue: Option<LirFunctionId>,
    /// Canonical stable content used to defend the fingerprint cache against
    /// digest collisions. It contains no snapshot-local representation ID.
    pub canonical_encoding: Box<[u8]>,
    pub stable_fingerprint: StableVectorElementLayoutFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum VectorElementLayoutError {
    #[error("the element representation is a borrowed/static reference, not owned vector data")]
    BorrowableElementNotSupported,
    #[error("V2.3 supports exactly one managed component in a direct element")]
    ManagedComponentCountNotSupported,
    #[error("the element representation is indirect; indirect vector elements are deferred")]
    IndirectElementNotYetSupported,
    #[error("the element representation has no fixed material size")]
    UnsizedElementNotSupported,
    #[error("dynamic element evidence is not supported by the concrete vector layout planner")]
    DynamicElementEvidenceNotSupported,
    #[error("the classified element representation is missing")]
    MissingRepresentation,
    #[error("the classified element representation has an invalid direct component plan")]
    InvalidComponentPlan,
    #[error("vector allocation or address arithmetic exceeded its checked range")]
    AllocationSizeExceeded,
    #[error("the selected target does not define a supported allocation address width")]
    UnsupportedTargetAddressWidth,
    #[error("a stable layout fingerprint was reused for different layout content")]
    FingerprintCollision,
    #[error("the stored stable layout identity no longer matches its canonical bytes")]
    CorruptStableIdentity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckedVectorAllocation {
    pub payload_offset: u64,
    pub payload_bytes: u64,
    pub allocation_alignment: u64,
    pub allocation_bytes: u64,
    pub maximum_bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedVectorElementAddress {
    pub element_base_offset: u64,
    pub component_offsets: Box<[u64]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AddressRange {
    base: u64,
    size: u64,
}

impl AddressRange {
    pub fn new(base: u64, size: u64) -> Result<Self, VectorAllocationProofError> {
        base.checked_add(size)
            .ok_or(VectorAllocationProofError::AddressRangeEndOverflow)?;
        Ok(Self { base, size })
    }

    pub fn base(self) -> u64 {
        self.base
    }

    pub fn size(self) -> u64 {
        self.size
    }

    pub fn end(self) -> u64 {
        self.base + self.size
    }

    pub fn contains(self, other: Self) -> bool {
        self.base <= other.base && other.end() <= self.end()
    }

    pub fn overlaps(self, other: Self) -> bool {
        self.base < other.end() && other.base < self.end()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishedVectorAllocationProof {
    target: DataLayoutIdentity,
    complete_allocation: AddressRange,
    payload_offset: u64,
    payload: AddressRange,
    allocation_alignment: u32,
    payload_alignment: u32,
    element_size: u32,
    element_stride: u32,
    length: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum VectorAllocationProofError {
    #[error("the vector element geometry is not fixed, nonzero, and naturally aligned")]
    InvalidElementGeometry,
    #[error("the vector allocation or payload alignment is invalid")]
    InvalidAlignment,
    #[error("vector payload-size arithmetic overflowed")]
    PayloadSizeOverflow,
    #[error("vector payload-offset arithmetic overflowed")]
    PayloadOffsetOverflow,
    #[error("vector complete-allocation arithmetic overflowed")]
    AllocationSizeOverflow,
    #[error("an address range end overflowed")]
    AddressRangeEndOverflow,
    #[error("the vector allocation base does not satisfy its requested alignment")]
    AllocationBaseMisaligned,
    #[error("the vector allocation exceeds the target address or object-size limit")]
    TargetLimitExceeded,
    #[error("the vector allocation exceeds the allocator object-size limit")]
    AllocatorLimitExceeded,
    #[error("the payload is not completely contained in the allocation")]
    PayloadOutsideAllocation,
    #[error("a vector element or component lies outside its proven payload domain")]
    ComponentOutsidePayload,
    #[error("a vector element or component violates its natural alignment")]
    ComponentMisaligned,
    #[error("a native offset is not representable by the host or signed CLIF immediate")]
    NativeOffsetNotRepresentable,
    #[error("the allocation proof target identity is stale or mismatched")]
    TargetIdentityMismatch,
}

impl PublishedVectorAllocationProof {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        allocation_base: u64,
        length: u64,
        element_size: u32,
        element_stride: u32,
        payload_alignment: u32,
        target: &SelectedTarget,
        allocator_maximum_object_size: u64,
    ) -> Result<Self, VectorAllocationProofError> {
        target
            .validate_integrity()
            .map_err(|_| VectorAllocationProofError::TargetIdentityMismatch)?;
        if element_size == 0
            || element_stride == 0
            || element_size > element_stride
            || payload_alignment == 0
            || !payload_alignment.is_power_of_two()
            || element_stride % payload_alignment != 0
        {
            return Err(VectorAllocationProofError::InvalidElementGeometry);
        }
        let allocation_alignment = target.layout().pointer_alignment.max(payload_alignment);
        if allocation_alignment == 0 || !allocation_alignment.is_power_of_two() {
            return Err(VectorAllocationProofError::InvalidAlignment);
        }
        if allocation_base % u64::from(allocation_alignment) != 0 {
            return Err(VectorAllocationProofError::AllocationBaseMisaligned);
        }
        let payload_offset =
            checked_align_up_u64(VECTOR_RUNTIME_HEADER_BYTES, u64::from(payload_alignment))
                .map_err(|_| VectorAllocationProofError::PayloadOffsetOverflow)?;
        let payload_size = length
            .checked_mul(u64::from(element_stride))
            .ok_or(VectorAllocationProofError::PayloadSizeOverflow)?;
        let payload_base = allocation_base
            .checked_add(payload_offset)
            .ok_or(VectorAllocationProofError::PayloadOffsetOverflow)?;
        let payload = AddressRange::new(payload_base, payload_size)?;
        let body_size = payload_offset
            .checked_add(payload_size)
            .ok_or(VectorAllocationProofError::AllocationSizeOverflow)?;
        let allocation_size = checked_align_up_u64(body_size, u64::from(allocation_alignment))
            .map_err(|_| VectorAllocationProofError::AllocationSizeOverflow)?;
        let maximum_bytes = maximum_safe_allocation_bytes(target.layout())
            .map_err(|_| VectorAllocationProofError::TargetLimitExceeded)?;
        if allocation_size > maximum_bytes {
            return Err(VectorAllocationProofError::TargetLimitExceeded);
        }
        if allocation_size > allocator_maximum_object_size {
            return Err(VectorAllocationProofError::AllocatorLimitExceeded);
        }
        let complete_allocation = AddressRange::new(allocation_base, allocation_size)?;
        if !complete_allocation.contains(payload) {
            return Err(VectorAllocationProofError::PayloadOutsideAllocation);
        }
        if payload.base() % u64::from(payload_alignment) != 0 {
            return Err(VectorAllocationProofError::ComponentMisaligned);
        }
        let proof = Self {
            target: target.data_layout_identity().clone(),
            complete_allocation,
            payload_offset,
            payload,
            allocation_alignment,
            payload_alignment,
            element_size,
            element_stride,
            length,
        };
        proof.validate_integrity(target)?;
        Ok(proof)
    }

    pub fn target(&self) -> &DataLayoutIdentity {
        &self.target
    }

    pub fn complete_allocation(&self) -> AddressRange {
        self.complete_allocation
    }

    pub fn payload_offset(&self) -> u64 {
        self.payload_offset
    }

    pub fn payload(&self) -> AddressRange {
        self.payload
    }

    pub fn allocation_alignment(&self) -> u32 {
        self.allocation_alignment
    }

    pub fn payload_alignment(&self) -> u32 {
        self.payload_alignment
    }

    pub fn element_size(&self) -> u32 {
        self.element_size
    }

    pub fn element_stride(&self) -> u32 {
        self.element_stride
    }

    pub fn length(&self) -> u64 {
        self.length
    }

    pub fn validate_integrity(
        &self,
        target: &SelectedTarget,
    ) -> Result<(), VectorAllocationProofError> {
        target
            .validate_integrity()
            .map_err(|_| VectorAllocationProofError::TargetIdentityMismatch)?;
        if self.target != *target.data_layout_identity() {
            return Err(VectorAllocationProofError::TargetIdentityMismatch);
        }
        if self.allocation_alignment == 0
            || !self.allocation_alignment.is_power_of_two()
            || self.payload_alignment == 0
            || !self.payload_alignment.is_power_of_two()
            || self.allocation_alignment < self.payload_alignment
            || self.complete_allocation.base() % u64::from(self.allocation_alignment) != 0
            || self.payload.base() % u64::from(self.payload_alignment) != 0
            || self.element_size == 0
            || self.element_stride == 0
            || self.element_size > self.element_stride
            || self.element_stride % self.payload_alignment != 0
            || self.payload_offset
                != self
                    .payload
                    .base()
                    .checked_sub(self.complete_allocation.base())
                    .ok_or(VectorAllocationProofError::PayloadOutsideAllocation)?
            || !self.complete_allocation.contains(self.payload)
            || self.payload.size()
                != self
                    .length
                    .checked_mul(u64::from(self.element_stride))
                    .ok_or(VectorAllocationProofError::PayloadSizeOverflow)?
        {
            return Err(VectorAllocationProofError::PayloadOutsideAllocation);
        }
        Ok(())
    }

    pub fn checked_component_address(
        &self,
        index: u64,
        component_offset: u32,
        component_size: u32,
        component_alignment: u32,
    ) -> Result<u64, VectorAllocationProofError> {
        if index >= self.length
            || component_size == 0
            || component_alignment == 0
            || !component_alignment.is_power_of_two()
            || component_offset % component_alignment != 0
            || component_offset
                .checked_add(component_size)
                .is_none_or(|end| end > self.element_size)
        {
            return Err(VectorAllocationProofError::ComponentOutsidePayload);
        }
        let element_offset = index
            .checked_mul(u64::from(self.element_stride))
            .ok_or(VectorAllocationProofError::ComponentOutsidePayload)?;
        let relative = element_offset
            .checked_add(u64::from(component_offset))
            .ok_or(VectorAllocationProofError::ComponentOutsidePayload)?;
        let address = self
            .payload
            .base()
            .checked_add(relative)
            .ok_or(VectorAllocationProofError::ComponentOutsidePayload)?;
        let component = AddressRange::new(address, u64::from(component_size))?;
        if !self.payload.contains(component) || address % u64::from(component_alignment) != 0 {
            return Err(VectorAllocationProofError::ComponentMisaligned);
        }
        Ok(address)
    }

    pub fn checked_native_relative_offset(
        &self,
        index: u64,
        component_offset: u32,
        component_size: u32,
        component_alignment: u32,
    ) -> Result<i32, VectorAllocationProofError> {
        let address = self.checked_component_address(
            index,
            component_offset,
            component_size,
            component_alignment,
        )?;
        let offset = address
            .checked_sub(self.payload.base())
            .ok_or(VectorAllocationProofError::NativeOffsetNotRepresentable)?;
        if usize::try_from(offset).is_err() || i32::try_from(offset).is_err() {
            return Err(VectorAllocationProofError::NativeOffsetNotRepresentable);
        }
        Ok(offset as i32)
    }
}

#[derive(Default)]
pub struct VectorElementLayoutCache {
    published: HashMap<StableVectorElementLayoutFingerprint, Arc<VectorElementLayout>>,
}

impl VectorElementLayoutCache {
    pub fn intern(
        &mut self,
        layout: VectorElementLayout,
    ) -> Result<Arc<VectorElementLayout>, VectorElementLayoutError> {
        if let Some(existing) = self.published.get(&layout.stable_fingerprint) {
            if existing.canonical_encoding != layout.canonical_encoding {
                return Err(VectorElementLayoutError::FingerprintCollision);
            }
            return Ok(Arc::clone(existing));
        }
        layout.validate_stable_identity()?;
        let fingerprint = layout.stable_fingerprint;
        let layout = Arc::new(layout);
        self.published.insert(fingerprint, Arc::clone(&layout));
        Ok(layout)
    }

    pub fn len(&self) -> usize {
        self.published.len()
    }

    pub fn is_empty(&self) -> bool {
        self.published.is_empty()
    }
}

impl VectorElementLayout {
    pub fn canonical_encoding(&self) -> &[u8] {
        &self.canonical_encoding
    }

    pub fn stable_fingerprint(&self) -> StableVectorElementLayoutFingerprint {
        self.stable_fingerprint
    }

    pub fn validate_stable_identity(&self) -> Result<(), VectorElementLayoutError> {
        let expected = digest_canonical_bytes(
            VECTOR_ELEMENT_LAYOUT_IDENTITY_DOMAIN,
            &self.canonical_encoding,
        );
        if expected != self.stable_fingerprint.0 {
            return Err(VectorElementLayoutError::CorruptStableIdentity);
        }
        Ok(())
    }

    /// Checks the two fixed I64 storage specializations without trusting a
    /// caller's cached identity or snapshot-local structure/representation IDs.
    /// The classifier and selected target independently reconstruct the ABI
    /// and canonical identity. Component-list order may vary; semantic paths
    /// still determine the exact, disjoint physical offsets.
    pub(crate) fn validate_i64_storage(
        &self,
        target: &SelectedTarget,
        pair: bool,
    ) -> Result<(), VectorElementLayoutError> {
        let size = if pair { 16 } else { 8 };
        if (self.size, self.alignment, self.stride) != (size, 8, size) {
            return Err(VectorElementLayoutError::InvalidComponentPlan);
        }
        target
            .validate_integrity()
            .map_err(|_| VectorElementLayoutError::InvalidComponentPlan)?;
        let mut structures = StructureGraph::new();
        let scalar = structures
            .nodes
            .push(crate::structure_graph::ConcreteStructure::Scalar(
                crate::structure_graph::ScalarStructure::I64,
            ));
        let element = if pair {
            structures
                .nodes
                .push(crate::structure_graph::ConcreteStructure::Product {
                    fields: smallvec::smallvec![scalar, scalar],
                })
        } else {
            scalar
        };
        let mut representations = RepresentationTable::bootstrap(target.layout())
            .map_err(|_| VectorElementLayoutError::InvalidComponentPlan)?;
        let representation = crate::compiler::representation_classifier::RepresentationClassifier::classify_vector_element(
            element, &structures, &mut representations, target.layout(),
        ).map_err(|_| VectorElementLayoutError::InvalidComponentPlan)?;
        let expected = derive_vector_element_layout(
            element,
            representation,
            &structures,
            &representations,
            target,
            VectorElementEvidence::Static,
        )?;
        if self.size != expected.size
            || self.alignment != expected.alignment
            || self.stride != expected.stride
            || self.ownership != expected.ownership
            || self.drop_glue != expected.drop_glue
            || self.components.len() != expected.components.len()
        {
            return Err(VectorElementLayoutError::InvalidComponentPlan);
        }
        let mut components = self.components.iter().collect::<Vec<_>>();
        components.sort_by(|left, right| left.path.cmp(&right.path));
        if components
            .iter()
            .zip(expected.components.iter())
            .any(|(actual, expected)| {
                actual.path != expected.path
                    || actual.ty != expected.ty
                    || actual.offset != expected.offset
                    || actual.alignment != expected.alignment
            })
        {
            return Err(VectorElementLayoutError::InvalidComponentPlan);
        }
        if self.stable_fingerprint != expected.stable_fingerprint
            || self.canonical_encoding != expected.canonical_encoding
        {
            return Err(VectorElementLayoutError::CorruptStableIdentity);
        }
        Ok(())
    }

    pub fn validate_integrity(
        &self,
        structures: &StructureGraph,
        representations: &RepresentationTable,
        target: &SelectedTarget,
    ) -> Result<(), VectorElementLayoutError> {
        self.validate_stable_identity()?;
        target
            .validate_integrity()
            .map_err(|_| VectorElementLayoutError::InvalidComponentPlan)?;
        let classified = representations
            .get(self.representation)
            .ok_or(VectorElementLayoutError::MissingRepresentation)?;
        if classified.size != self.size
            || classified.alignment != self.alignment
            || checked_align_up_u32(self.size, self.alignment)? != self.stride
        {
            return Err(VectorElementLayoutError::InvalidComponentPlan);
        }
        validate_direct_components(&self.components, representations, self.size)?;
        let (fingerprint, canonical) = fingerprint_element_layout(
            self.semantic_structure,
            structures,
            self.size,
            self.alignment,
            self.stride,
            &self.components,
            representations,
            &self.ownership,
            self.drop_glue,
            target,
        );
        if fingerprint != self.stable_fingerprint || canonical != self.canonical_encoding {
            return Err(VectorElementLayoutError::CorruptStableIdentity);
        }
        Ok(())
    }
}

/// Implements `impl:COLL-VECTOR-ELEMENT-LAYOUT`.
/// Validates `impl:COLL-VECTOR-ELEMENT-LAYOUT-VALIDATOR`.
pub fn derive_vector_element_layout(
    semantic_structure: StructureId,
    representation: RepresentationId,
    structures: &StructureGraph,
    representations: &RepresentationTable,
    target: &SelectedTarget,
    evidence: VectorElementEvidence,
) -> Result<VectorElementLayout, VectorElementLayoutError> {
    if evidence == VectorElementEvidence::Dynamic {
        return Err(VectorElementLayoutError::DynamicElementEvidenceNotSupported);
    }
    let classified = representations
        .get(representation)
        .ok_or(VectorElementLayoutError::MissingRepresentation)?;
    if classified.ownership == OwnershipClass::BorrowableReference {
        return Err(VectorElementLayoutError::BorrowableElementNotSupported);
    }
    match classified.passing {
        PassingMode::Direct | PassingMode::DirectPair => {}
        PassingMode::Indirect => {
            return Err(VectorElementLayoutError::IndirectElementNotYetSupported);
        }
        PassingMode::ZeroSized => {
            return Err(VectorElementLayoutError::UnsizedElementNotSupported);
        }
    }
    if classified.size == 0 || classified.alignment == 0 {
        return Err(VectorElementLayoutError::UnsizedElementNotSupported);
    }

    let components = representations
        .direct_memory_components(representation)
        .map_err(|_| VectorElementLayoutError::InvalidComponentPlan)?;
    validate_direct_components(&components, representations, classified.size)?;
    let stride = checked_align_up_u32(classified.size, classified.alignment)?;
    let managed_component_count = components
        .iter()
        .filter(|component| {
            representations.entries[component.representation].ownership == OwnershipClass::Managed
        })
        .count();
    if components.iter().any(|component| {
        representations.entries[component.representation].ownership
            == OwnershipClass::BorrowableReference
    }) {
        return Err(VectorElementLayoutError::BorrowableElementNotSupported);
    }
    let ownership = match (classified.ownership, managed_component_count) {
        (OwnershipClass::Trivial, 0) => VectorElementOwnershipProfile::Trivial,
        (OwnershipClass::Managed, 1) => VectorElementOwnershipProfile::ManagedDirect {
            managed_component_count: 1,
        },
        (OwnershipClass::Managed, _) => {
            return Err(VectorElementLayoutError::ManagedComponentCountNotSupported);
        }
        _ => return Err(VectorElementLayoutError::InvalidComponentPlan),
    };
    let drop_glue = None;
    let (stable_fingerprint, canonical_encoding) = fingerprint_element_layout(
        semantic_structure,
        structures,
        classified.size,
        classified.alignment,
        stride,
        &components,
        representations,
        &ownership,
        drop_glue,
        target,
    );
    Ok(VectorElementLayout {
        semantic_structure,
        representation,
        size: classified.size,
        alignment: classified.alignment,
        stride,
        components: components.into_boxed_slice(),
        ownership,
        drop_glue,
        canonical_encoding,
        stable_fingerprint,
    })
}

fn validate_direct_components(
    components: &[RepresentationMemoryComponent],
    representations: &RepresentationTable,
    element_size: u32,
) -> Result<(), VectorElementLayoutError> {
    if components.is_empty() {
        return Err(VectorElementLayoutError::InvalidComponentPlan);
    }
    for component in components {
        let scalar = representations
            .get(component.representation)
            .ok_or(VectorElementLayoutError::InvalidComponentPlan)?;
        if scalar.aggregate.is_some()
            || scalar.components.as_slice() != [component.ty]
            || component.alignment != scalar.alignment
            || component.alignment == 0
            || component.offset % component.alignment != 0
            || component
                .offset
                .checked_add(scalar.size)
                .is_none_or(|end| end > element_size)
        {
            return Err(VectorElementLayoutError::InvalidComponentPlan);
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn fingerprint_element_layout(
    semantic_structure: StructureId,
    structures: &StructureGraph,
    size: u32,
    alignment: u32,
    stride: u32,
    components: &[RepresentationMemoryComponent],
    representations: &RepresentationTable,
    ownership: &VectorElementOwnershipProfile,
    drop_glue: Option<LirFunctionId>,
    target: &SelectedTarget,
) -> (StableVectorElementLayoutFingerprint, Box<[u8]>) {
    let mut canonical = Vec::new();
    canonical_write_u32(&mut canonical, VECTOR_ELEMENT_LAYOUT_SCHEMA_VERSION);
    let structure = fingerprint_structure(semantic_structure, structures);
    encode_fingerprint(&mut canonical, structure);
    encode_bytes(
        &mut canonical,
        target.data_layout_identity().canonical_encoding(),
    );
    canonical_write_u32(&mut canonical, size);
    canonical_write_u32(&mut canonical, alignment);
    canonical_write_u32(&mut canonical, stride);
    encode_len(&mut canonical, components.len());
    for component in components {
        encode_len(&mut canonical, component.path.len());
        for ordinal in &component.path {
            canonical_write_u16(&mut canonical, *ordinal);
        }
        canonical_write_u8(&mut canonical, lir_type_tag(component.ty));
        canonical_write_u32(&mut canonical, component.offset);
        canonical_write_u32(&mut canonical, component.alignment);
        let scalar = &representations.entries[component.representation];
        canonical_write_u32(&mut canonical, scalar.size);
        canonical_write_u32(&mut canonical, scalar.alignment);
        canonical_write_u8(&mut canonical, ownership_tag(scalar.ownership));
    }
    match ownership {
        VectorElementOwnershipProfile::Trivial => canonical_write_u8(&mut canonical, 0),
        VectorElementOwnershipProfile::ManagedDirect {
            managed_component_count,
        } => {
            canonical_write_u8(&mut canonical, 1);
            canonical_write_u16(&mut canonical, *managed_component_count);
        }
    }
    // A compiled LIR function remains a local artifact binding. Only presence
    // participates here; V2.3's stable drop protocol lives in the separate
    // ownership-plan identity.
    canonical_write_u8(&mut canonical, u8::from(drop_glue.is_some()));
    let identity = CanonicalIdentity::from_canonical_bytes(
        VECTOR_ELEMENT_LAYOUT_IDENTITY_DOMAIN,
        canonical.into_boxed_slice(),
    );
    (
        StableVectorElementLayoutFingerprint(identity.stable_digest()),
        identity.canonical_encoding().into(),
    )
}

fn canonical_write_u8(canonical: &mut Vec<u8>, value: u8) {
    canonical.push(value);
}

fn canonical_write_u16(canonical: &mut Vec<u8>, value: u16) {
    canonical.extend_from_slice(&value.to_le_bytes());
}

fn canonical_write_u32(canonical: &mut Vec<u8>, value: u32) {
    canonical.extend_from_slice(&value.to_le_bytes());
}

fn ownership_tag(ownership: OwnershipClass) -> u8 {
    match ownership {
        OwnershipClass::Trivial => 0,
        OwnershipClass::Managed => 1,
        OwnershipClass::BorrowableReference => 2,
    }
}

pub fn lir_type_tag(ty: LirType) -> u8 {
    match ty {
        LirType::I8 => 0,
        LirType::I16 => 1,
        LirType::I32 => 2,
        LirType::I64 => 3,
        LirType::F64 => 4,
        LirType::Bool => 5,
        LirType::Ptr => 6,
        LirType::FunctionRef => 7,
        LirType::EnvironmentRef => 8,
        LirType::DroppingEnvironmentRef => 9,
    }
}

pub fn maximum_safe_allocation_bytes(
    target: &TargetDataLayout,
) -> Result<u64, VectorElementLayoutError> {
    let bits = target
        .pointer_size
        .checked_mul(8)
        .ok_or(VectorElementLayoutError::UnsupportedTargetAddressWidth)?;
    if bits == 0 || bits > 64 {
        return Err(VectorElementLayoutError::UnsupportedTargetAddressWidth);
    }
    let target_limit = if bits == 64 {
        i64::MAX as u64
    } else {
        (1_u64 << (bits - 1)) - 1
    };
    Ok(target_limit.min(isize::MAX as u64))
}

/// Implements `impl:COLL-VECTOR-ALLOCATION-ARITHMETIC`.
/// Validates `impl:COLL-VECTOR-ALLOCATION-ARITHMETIC-VALIDATOR`.
pub fn checked_vector_allocation(
    length: u64,
    layout: &VectorElementLayout,
    target: &TargetDataLayout,
) -> Result<CheckedVectorAllocation, VectorElementLayoutError> {
    let allocation_alignment = u64::from(target.pointer_alignment.max(layout.alignment));
    let payload_offset = checked_align_up_u64(VECTOR_RUNTIME_HEADER_BYTES, allocation_alignment)?;
    let payload_bytes = length
        .checked_mul(u64::from(layout.stride))
        .ok_or(VectorElementLayoutError::AllocationSizeExceeded)?;
    let body_end = payload_offset
        .checked_add(payload_bytes)
        .ok_or(VectorElementLayoutError::AllocationSizeExceeded)?;
    let allocation_bytes = checked_align_up_u64(body_end, allocation_alignment)?;
    let maximum_bytes = maximum_safe_allocation_bytes(target)?;
    if allocation_bytes > maximum_bytes {
        return Err(VectorElementLayoutError::AllocationSizeExceeded);
    }
    Ok(CheckedVectorAllocation {
        payload_offset,
        payload_bytes,
        allocation_alignment,
        allocation_bytes,
        maximum_bytes,
    })
}

pub fn checked_vector_element_address(
    index: u64,
    length: u64,
    layout: &VectorElementLayout,
    allocation: CheckedVectorAllocation,
) -> Result<CheckedVectorElementAddress, VectorElementLayoutError> {
    if index >= length {
        return Err(VectorElementLayoutError::AllocationSizeExceeded);
    }
    let element_offset = index
        .checked_mul(u64::from(layout.stride))
        .ok_or(VectorElementLayoutError::AllocationSizeExceeded)?;
    let element_base_offset = allocation
        .payload_offset
        .checked_add(element_offset)
        .ok_or(VectorElementLayoutError::AllocationSizeExceeded)?;
    let element_end = element_base_offset
        .checked_add(u64::from(layout.size))
        .ok_or(VectorElementLayoutError::AllocationSizeExceeded)?;
    if element_end > allocation.allocation_bytes {
        return Err(VectorElementLayoutError::AllocationSizeExceeded);
    }
    let mut component_offsets = Vec::with_capacity(layout.components.len());
    for component in &layout.components {
        let address = element_base_offset
            .checked_add(u64::from(component.offset))
            .ok_or(VectorElementLayoutError::AllocationSizeExceeded)?;
        if address >= element_end {
            return Err(VectorElementLayoutError::AllocationSizeExceeded);
        }
        component_offsets.push(address);
    }
    Ok(CheckedVectorElementAddress {
        element_base_offset,
        component_offsets: component_offsets.into_boxed_slice(),
    })
}

fn checked_align_up_u32(value: u32, alignment: u32) -> Result<u32, VectorElementLayoutError> {
    if alignment == 0 || !alignment.is_power_of_two() {
        return Err(VectorElementLayoutError::InvalidComponentPlan);
    }
    value
        .checked_add(alignment - 1)
        .map(|value| value & !(alignment - 1))
        .ok_or(VectorElementLayoutError::AllocationSizeExceeded)
}

fn checked_align_up_u64(value: u64, alignment: u64) -> Result<u64, VectorElementLayoutError> {
    if alignment == 0 || !alignment.is_power_of_two() {
        return Err(VectorElementLayoutError::InvalidComponentPlan);
    }
    value
        .checked_add(alignment - 1)
        .map(|value| value & !(alignment - 1))
        .ok_or(VectorElementLayoutError::AllocationSizeExceeded)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::representation_classifier::RepresentationClassifier;
    use crate::lir::module::RepresentationTable;
    use crate::structure_graph::{ConcreteStructure, ScalarStructure};

    fn i64_layout() -> (SelectedTarget, VectorElementLayout) {
        let target = SelectedTarget::bootstrap_host();
        let mut graph = StructureGraph::new();
        let structure = graph
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::I64));
        let mut representations = RepresentationTable::bootstrap(target.layout()).unwrap();
        let representation = RepresentationClassifier::classify_vector_element(
            structure,
            &graph,
            &mut representations,
            target.layout(),
        )
        .unwrap();
        let layout = derive_vector_element_layout(
            structure,
            representation,
            &graph,
            &representations,
            &target,
            VectorElementEvidence::Static,
        )
        .unwrap();
        (target, layout)
    }

    #[test]
    fn classifier_derived_i64_layout_matches_the_historical_contract() {
        let (_, layout) = i64_layout();
        assert_eq!((layout.size, layout.alignment, layout.stride), (8, 8, 8));
        assert_eq!(layout.components.len(), 1);
        assert_eq!(layout.components[0].ty, LirType::I64);
        assert_eq!(layout.components[0].offset, 0);
        assert_eq!(layout.ownership, VectorElementOwnershipProfile::Trivial);
        assert_eq!(layout.drop_glue, None);
    }

    #[test]
    fn layout_cache_is_transactional_and_cold_warm_equivalent() {
        let (_, layout) = i64_layout();
        let mut cache = VectorElementLayoutCache::default();
        let cold = cache.intern(layout.clone()).unwrap();
        let warm = cache.intern(layout).unwrap();
        assert_eq!(cache.len(), 1);
        assert!(Arc::ptr_eq(&cold, &warm));
        assert_eq!(cold.stable_fingerprint, warm.stable_fingerprint);
    }

    #[test]
    fn layout_integrity_reconstructs_exact_target_bound_canonical_bytes() {
        let (target, layout) = i64_layout();
        let mut graph = StructureGraph::new();
        let structure = graph
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::I64));
        let mut representations = RepresentationTable::bootstrap(target.layout()).unwrap();
        let representation = RepresentationClassifier::classify_vector_element(
            structure,
            &graph,
            &mut representations,
            target.layout(),
        )
        .unwrap();
        let rebuilt = derive_vector_element_layout(
            structure,
            representation,
            &graph,
            &representations,
            &target,
            VectorElementEvidence::Static,
        )
        .unwrap();
        assert_eq!(
            rebuilt.validate_integrity(&graph, &representations, &target),
            Ok(())
        );
        assert_eq!(layout.canonical_encoding, rebuilt.canonical_encoding);

        let mut corrupt = rebuilt;
        corrupt.canonical_encoding[0] ^= 1;
        assert_eq!(
            corrupt.validate_integrity(&graph, &representations, &target),
            Err(VectorElementLayoutError::CorruptStableIdentity)
        );
    }

    #[test]
    fn vector_allocation_and_access_arithmetic_is_checked_end_to_end() {
        let (target, layout) = i64_layout();
        let allocation = checked_vector_allocation(3, &layout, target.layout()).unwrap();
        let final_element = checked_vector_element_address(2, 3, &layout, allocation).unwrap();
        assert_eq!(
            final_element.component_offsets[0],
            allocation.payload_offset + 16
        );
        assert!(checked_vector_element_address(3, 3, &layout, allocation).is_err());
        assert_eq!(
            checked_vector_allocation(u64::MAX, &layout, target.layout()),
            Err(VectorElementLayoutError::AllocationSizeExceeded)
        );

        let mut header_overflow = layout.clone();
        header_overflow.size = 1;
        header_overflow.alignment = 1;
        header_overflow.stride = 1;
        assert_eq!(
            checked_vector_allocation(u64::MAX - 32, &header_overflow, target.layout()),
            Err(VectorElementLayoutError::AllocationSizeExceeded)
        );

        let mut align_overflow = header_overflow;
        align_overflow.alignment = 8;
        let payload_offset = 56_u64;
        assert_eq!(
            checked_vector_allocation(
                u64::MAX - payload_offset - 3,
                &align_overflow,
                target.layout(),
            ),
            Err(VectorElementLayoutError::AllocationSizeExceeded)
        );

        let mut narrow_target = target.layout().clone();
        narrow_target.pointer_size = 4;
        narrow_target.pointer_alignment = 4;
        assert_eq!(
            checked_vector_allocation(1_u64 << 30, &layout, &narrow_target),
            Err(VectorElementLayoutError::AllocationSizeExceeded)
        );
    }

    #[test]
    fn published_allocation_separates_complete_and_payload_authority() {
        let (target, layout) = i64_layout();
        let proof = PublishedVectorAllocationProof::new(
            0x1000,
            3,
            layout.size,
            layout.stride,
            layout.alignment,
            &target,
            u64::MAX,
        )
        .unwrap();
        assert_eq!(proof.complete_allocation().base(), 0x1000);
        assert_eq!(proof.payload_offset(), VECTOR_RUNTIME_HEADER_BYTES);
        assert_eq!(proof.payload().base(), 0x1000 + VECTOR_RUNTIME_HEADER_BYTES);
        assert_eq!(
            proof.checked_component_address(1, 0, 8, 8).unwrap(),
            proof.payload().base() + u64::from(layout.stride)
        );
        assert!(proof.complete_allocation().contains(proof.payload()));
        assert_ne!(proof.complete_allocation().base(), proof.payload().base());
    }

    #[test]
    fn published_allocation_rejects_component_target_and_native_offset_mismatches() {
        let (target, layout) = i64_layout();
        let proof = PublishedVectorAllocationProof::new(
            0x1000,
            3,
            layout.size,
            layout.stride,
            layout.alignment,
            &target,
            u64::MAX,
        )
        .unwrap();
        assert_eq!(
            proof.checked_component_address(3, 0, 8, 8),
            Err(VectorAllocationProofError::ComponentOutsidePayload)
        );
        assert_eq!(
            proof.checked_component_address(2, 4, 8, 8),
            Err(VectorAllocationProofError::ComponentOutsidePayload)
        );

        let mut alternate_layout = target.layout().clone();
        alternate_layout.endianness = match alternate_layout.endianness {
            crate::compiler::target_layout::Endianness::Little => {
                crate::compiler::target_layout::Endianness::Big
            }
            crate::compiler::target_layout::Endianness::Big => {
                crate::compiler::target_layout::Endianness::Little
            }
        };
        let alternate = SelectedTarget::bootstrap_for_layout(alternate_layout).unwrap();
        assert_eq!(
            proof.validate_integrity(&alternate),
            Err(VectorAllocationProofError::TargetIdentityMismatch)
        );

        let long_length = (i32::MAX as u64 / u64::from(layout.stride)) + 2;
        let long = PublishedVectorAllocationProof::new(
            0,
            long_length,
            layout.size,
            layout.stride,
            layout.alignment,
            &target,
            u64::MAX,
        )
        .unwrap();
        assert_eq!(
            long.checked_native_relative_offset(long_length - 1, 0, 8, 8),
            Err(VectorAllocationProofError::NativeOffsetNotRepresentable)
        );
    }
}
