//! Direct-product proof for the representation-parametric `Vector<A>`
//! substrate.

use crate::codegen::native_jit::{
    NativeVectorPairI64Kernel, NativeVectorPairI64KernelAudit, compile_vector_pair_i64_kernel,
};
use crate::compiler::optimizer_fingerprint::{RepresentationSemanticFingerprint, StableHashWriter};
use crate::compiler::representation_classifier::RepresentationClassifier;
use crate::compiler::target_layout::{Endianness, SelectedTarget, TargetLayoutFingerprint};
use crate::compiler::vector_element_layout::{
    CheckedVectorAllocation, StableVectorElementLayoutFingerprint, VectorElementEvidence,
    VectorElementLayout, checked_vector_allocation, checked_vector_element_address,
    derive_vector_element_layout,
};
use crate::compiler::vector_i64::{
    VECTOR_LAYOUT_VERSION, VectorConstructionTrace, VectorSemanticIdentity, VectorStatus,
};
use crate::compiler::{heap_traversal, lowering_plan::RepresentationId};
use crate::lir::module::{OwnershipClass, Representation, RepresentationKind, RepresentationTable};
use crate::lir::types::LirType;
use crate::pcg::ids::CollectionCarrierId;
use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
use smallvec::{SmallVec, smallvec};
use std::cell::{Cell, Ref, RefCell};
use std::marker::PhantomData;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VectorPairI64RepresentationPlan {
    pub carrier: CollectionCarrierId,
    pub element_layout: VectorElementLayout,
    pub target: TargetLayoutFingerprint,
    pub header_payload_layout_version: u32,
}

impl VectorPairI64RepresentationPlan {
    pub fn semantic_fingerprint(&self) -> RepresentationSemanticFingerprint {
        let mut writer = StableHashWriter::new("loom.representation.vector-direct.v1");
        writer.write_u32(self.carrier.as_u32());
        self.element_layout
            .stable_fingerprint
            .0
            .write_canonical(&mut writer);
        writer.write_u64(self.target.0);
        writer.write_u32(self.header_payload_layout_version);
        RepresentationSemanticFingerprint(writer.finish())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairI64BundleComponent {
    pub semantic_path: SmallVec<[u16; 4]>,
    pub value: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairI64ValueBundle {
    pub representation: RepresentationId,
    pub components: Box<[PairI64BundleComponent]>,
}

impl PairI64ValueBundle {
    pub fn from_rust_pair(
        layout: &VectorElementLayout,
        value: (i64, i64),
    ) -> Result<Self, VectorStatus> {
        Ok(Self {
            representation: layout.representation,
            components: Box::new([
                PairI64BundleComponent {
                    semantic_path: component_for_path(layout, &[0])?.path.clone(),
                    value: value.0,
                },
                PairI64BundleComponent {
                    semantic_path: component_for_path(layout, &[1])?.path.clone(),
                    value: value.1,
                },
            ]),
        })
    }

    pub fn validate_against_layout(
        &self,
        layout: &VectorElementLayout,
    ) -> Result<(), VectorStatus> {
        if self.representation != layout.representation
            || self.components.len() != 2
            || layout.components.len() != 2
            || layout.size < 16
            || layout.alignment < 8
            || layout.stride < layout.size
            || layout.stride % layout.alignment != 0
            || layout.components.iter().any(|component| {
                component.ty != LirType::I64
                    || component.alignment != 8
                    || component.offset % 8 != 0
                    || component
                        .offset
                        .checked_add(8)
                        .is_none_or(|end| end > layout.size)
            })
            || component_for_path(layout, &[0]).is_err()
            || component_for_path(layout, &[1]).is_err()
            || layout.components.iter().any(|component| {
                self.components
                    .iter()
                    .filter(|value| value.semantic_path == component.path)
                    .count()
                    != 1
            })
        {
            return Err(VectorStatus::RepresentationMismatch);
        }
        Ok(())
    }

    pub fn into_rust_pair(self) -> Result<(i64, i64), VectorStatus> {
        let first = self
            .components
            .iter()
            .find(|component| component.semantic_path.as_slice() == [0])
            .ok_or(VectorStatus::RepresentationMismatch)?
            .value;
        let second = self
            .components
            .iter()
            .find(|component| component.semantic_path.as_slice() == [1])
            .ok_or(VectorStatus::RepresentationMismatch)?
            .value;
        Ok((first, second))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VectorPairLirInstruction {
    CheckAllocation,
    ComputeElementBaseChecked {
        stride: u32,
    },
    StoreScalar {
        semantic_path: SmallVec<[u16; 4]>,
        offset: u32,
        ty: LirType,
    },
    PublishElement,
    CheckBounds,
    LoadScalar {
        semantic_path: SmallVec<[u16; 4]>,
        offset: u32,
        ty: LirType,
    },
    AssembleValueBundle {
        representation: RepresentationId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VectorPairI64LirPlan {
    pub layout: StableVectorElementLayoutFingerprint,
    pub instructions: Box<[VectorPairLirInstruction]>,
}

impl VectorPairI64LirPlan {
    /// Implements `impl:COLL-VECTOR-COMPONENT-LOWERING`.
    /// Validates `impl:COLL-VECTOR-COMPONENT-LOWERING-VALIDATOR`.
    pub fn from_layout(layout: &VectorElementLayout) -> Result<Self, VectorStatus> {
        let first = component_for_path(layout, &[0])?;
        let second = component_for_path(layout, &[1])?;
        if layout.components.len() != 2 || first.ty != LirType::I64 || second.ty != LirType::I64 {
            return Err(VectorStatus::RepresentationMismatch);
        }
        Ok(Self {
            layout: layout.stable_fingerprint,
            instructions: Box::new([
                VectorPairLirInstruction::CheckAllocation,
                VectorPairLirInstruction::ComputeElementBaseChecked {
                    stride: layout.stride,
                },
                VectorPairLirInstruction::StoreScalar {
                    semantic_path: first.path.clone(),
                    offset: first.offset,
                    ty: first.ty,
                },
                VectorPairLirInstruction::StoreScalar {
                    semantic_path: second.path.clone(),
                    offset: second.offset,
                    ty: second.ty,
                },
                VectorPairLirInstruction::PublishElement,
                VectorPairLirInstruction::CheckBounds,
                VectorPairLirInstruction::ComputeElementBaseChecked {
                    stride: layout.stride,
                },
                VectorPairLirInstruction::LoadScalar {
                    semantic_path: first.path.clone(),
                    offset: first.offset,
                    ty: first.ty,
                },
                VectorPairLirInstruction::LoadScalar {
                    semantic_path: second.path.clone(),
                    offset: second.offset,
                    ty: second.ty,
                },
                VectorPairLirInstruction::AssembleValueBundle {
                    representation: layout.representation,
                },
            ]),
        })
    }

    pub fn scalar_store_count(&self) -> usize {
        self.instructions
            .iter()
            .filter(|instruction| {
                matches!(instruction, VectorPairLirInstruction::StoreScalar { .. })
            })
            .count()
    }

    pub fn scalar_load_count(&self) -> usize {
        self.instructions
            .iter()
            .filter(|instruction| {
                matches!(instruction, VectorPairLirInstruction::LoadScalar { .. })
            })
            .count()
    }
}

struct PairVectorObject {
    length: u32,
    capacity: u32,
    representation: RepresentationSemanticFingerprint,
    layout: StableVectorElementLayoutFingerprint,
    allocation: CheckedVectorAllocation,
    storage: Box<[u64]>,
    published: bool,
}

struct PairVectorArtifactInner {
    target: SelectedTarget,
    representation: VectorPairI64RepresentationPlan,
    kernel: NativeVectorPairI64Kernel,
    live_roots: Cell<u32>,
}

#[derive(Clone)]
pub struct PairVectorArtifact {
    inner: Rc<PairVectorArtifactInner>,
}

impl PairVectorArtifact {
    pub fn new(
        target: SelectedTarget,
        representation: VectorPairI64RepresentationPlan,
    ) -> Result<Self, VectorStatus> {
        if target.compact_fingerprint() != representation.target {
            return Err(VectorStatus::TargetLayoutMismatch);
        }
        let kernel = compile_vector_pair_i64_kernel(&target, &representation.element_layout)
            .map_err(|_| VectorStatus::RepresentationMismatch)?;
        Ok(Self {
            inner: Rc::new(PairVectorArtifactInner {
                target,
                representation,
                kernel,
                live_roots: Cell::new(0),
            }),
        })
    }

    pub fn live_roots(&self) -> u32 {
        self.inner.live_roots.get()
    }

    pub fn kernel_audit(&self) -> &NativeVectorPairI64KernelAudit {
        self.inner.kernel.audit()
    }

    pub fn kernel_clif(&self) -> &str {
        self.inner.kernel.clif()
    }

    pub fn construct_pairs(
        &self,
        values: &[(i64, i64)],
        allocation_succeeds: bool,
    ) -> Result<(NativePairVectorHandle, VectorConstructionTrace), VectorStatus> {
        if !allocation_succeeds {
            return Err(VectorStatus::OutOfMemory);
        }
        let capacity =
            u32::try_from(values.len()).map_err(|_| VectorStatus::AllocationSizeExceeded)?;
        let allocation = checked_vector_allocation(
            u64::from(capacity),
            &self.inner.representation.element_layout,
            self.inner.target.layout(),
        )
        .map_err(|_| VectorStatus::AllocationSizeExceeded)?;
        if allocation.allocation_alignment > std::mem::align_of::<u64>() as u64 {
            return Err(VectorStatus::RepresentationMismatch);
        }
        let words = allocation
            .allocation_bytes
            .checked_add(7)
            .ok_or(VectorStatus::AllocationSizeExceeded)?
            / 8;
        let words = usize::try_from(words).map_err(|_| VectorStatus::AllocationSizeExceeded)?;
        let mut storage = Vec::<u64>::new();
        storage
            .try_reserve_exact(words)
            .map_err(|_| VectorStatus::OutOfMemory)?;
        storage.resize(words, 0);

        let mut construction = heap_traversal::HeapTraversalConstruction::allocate(
            heap_traversal::TraversalDescriptor {
                id: heap_traversal::TraversalDescriptorId(1),
                physical_component_count: 2,
                permits_borrowed_elements: false,
            },
            heap_traversal::RawTraversalDestinationId(1),
            capacity,
            true,
            heap_traversal::RawInitializationDebugPolicy::Uninitialized,
        )
        .map_err(|_| VectorStatus::OutOfMemory)?;
        let payload = unsafe {
            storage
                .as_mut_ptr()
                .cast::<u8>()
                .add(allocation.payload_offset as usize)
        };
        for (index, &value) in values.iter().enumerate() {
            let bundle = PairI64ValueBundle::from_rust_pair(
                &self.inner.representation.element_layout,
                value,
            )?;
            bundle.validate_against_layout(&self.inner.representation.element_layout)?;
            let (first, second) = bundle.into_rust_pair()?;
            // SAFETY: the constructor compiled only the validated 16/8/16
            // layout. Checked allocation reserves the full aligned payload;
            // storage is uniquely owned here and this index is in bounds.
            if !unsafe {
                self.inner
                    .kernel
                    .store(payload, values.len(), index, first, second)
            } {
                return Err(VectorStatus::RepresentationMismatch);
            }
            construction
                .initialize_element(
                    index as u32,
                    heap_traversal::AtomicTraversalElement {
                        physical_component_count: 2,
                        ownership: heap_traversal::TraversalElementOwnershipAction::Trivial,
                        may_fail_after_first_store: false,
                    },
                )
                .map_err(|_| VectorStatus::RepresentationMismatch)?;
        }
        construction
            .publish()
            .map_err(|_| VectorStatus::RepresentationMismatch)?;
        let object = Rc::new(RefCell::new(PairVectorObject {
            length: capacity,
            capacity,
            representation: self.inner.representation.semantic_fingerprint(),
            layout: self.inner.representation.element_layout.stable_fingerprint,
            allocation,
            storage: storage.into_boxed_slice(),
            published: true,
        }));
        self.inner
            .live_roots
            .set(self.inner.live_roots.get().saturating_add(1));
        Ok((
            NativePairVectorHandle {
                artifact: Rc::clone(&self.inner),
                object,
                owns_root: Cell::new(true),
                _not_send_sync: PhantomData,
            },
            VectorConstructionTrace {
                events: construction.events().to_vec(),
            },
        ))
    }
}

pub struct NativePairVectorHandle {
    artifact: Rc<PairVectorArtifactInner>,
    object: Rc<RefCell<PairVectorObject>>,
    owns_root: Cell<bool>,
    _not_send_sync: PhantomData<Rc<()>>,
}

impl NativePairVectorHandle {
    fn validate(&self) -> Result<Ref<'_, PairVectorObject>, VectorStatus> {
        if !self.owns_root.get() {
            return Err(VectorStatus::InvalidHandle);
        }
        let object = self.object.borrow();
        if !object.published
            || object.length > object.capacity
            || object.representation != self.artifact.representation.semantic_fingerprint()
            || object.layout
                != self
                    .artifact
                    .representation
                    .element_layout
                    .stable_fingerprint
        {
            return Err(VectorStatus::RepresentationMismatch);
        }
        Ok(object)
    }

    pub fn len(&self) -> Result<u32, VectorStatus> {
        Ok(self.validate()?.length)
    }

    pub fn vector_get(&self, index: u32) -> Result<PairI64ValueBundle, VectorStatus> {
        let object = self.validate()?;
        if index >= object.length {
            return Err(VectorStatus::IndexOutOfBounds);
        }
        let payload = unsafe {
            object
                .storage
                .as_ptr()
                .cast::<u8>()
                .add(object.allocation.payload_offset as usize)
        };
        let mut first = 0;
        let mut second = 0;
        // SAFETY: the immutable artifact compiled the validated pair layout;
        // construction initialized this in-bounds element in the checked,
        // aligned storage. The shared object borrow prevents mutation, and
        // the two local output references are disjoint from the payload.
        if !unsafe {
            self.artifact.kernel.get(
                payload,
                object.length as usize,
                index as usize,
                &mut first,
                &mut second,
            )
        } {
            return Err(VectorStatus::IndexOutOfBounds);
        }
        let layout = &self.artifact.representation.element_layout;
        Ok(PairI64ValueBundle {
            representation: layout.representation,
            components: Box::new([
                PairI64BundleComponent {
                    semantic_path: component_for_path(layout, &[0])?.path.clone(),
                    value: first,
                },
                PairI64BundleComponent {
                    semantic_path: component_for_path(layout, &[1])?.path.clone(),
                    value: second,
                },
            ]),
        })
    }

    /// Artifact-tethered inspection. The returned tuples are owned copies;
    /// native memory is never exposed as a Rust tuple slice.
    /// Implements `impl:COLL-VECTOR-PRODUCT-INSPECTION`.
    pub fn copy_i64_pairs(
        &self,
        expected_layout: &VectorElementLayout,
    ) -> Result<Vec<(i64, i64)>, VectorStatus> {
        let object = self.validate()?;
        if expected_layout.stable_fingerprint != object.layout
            || !layouts_equivalent_ignoring_component_order(
                expected_layout,
                &self.artifact.representation.element_layout,
            )
        {
            return Err(VectorStatus::RepresentationMismatch);
        }
        copy_pairs_from_storage(
            &object.storage,
            object.length,
            object.allocation,
            expected_layout,
            self.artifact.target.layout().endianness,
        )
    }
}

fn layouts_equivalent_ignoring_component_order(
    left: &VectorElementLayout,
    right: &VectorElementLayout,
) -> bool {
    if left.semantic_structure != right.semantic_structure
        || left.representation != right.representation
        || left.size != right.size
        || left.alignment != right.alignment
        || left.stride != right.stride
        || left.ownership != right.ownership
        || left.drop_glue != right.drop_glue
        || left.components.len() != right.components.len()
    {
        return false;
    }
    let mut left_components = left.components.iter().collect::<Vec<_>>();
    let mut right_components = right.components.iter().collect::<Vec<_>>();
    left_components.sort_by_key(|component| component.path.clone());
    right_components.sort_by_key(|component| component.path.clone());
    left_components == right_components
}

impl Drop for NativePairVectorHandle {
    fn drop(&mut self) {
        if self.owns_root.replace(false) {
            self.artifact
                .live_roots
                .set(self.artifact.live_roots.get().saturating_sub(1));
        }
    }
}

fn copy_pairs_from_storage(
    storage: &[u64],
    length: u32,
    allocation: CheckedVectorAllocation,
    layout: &VectorElementLayout,
    endianness: Endianness,
) -> Result<Vec<(i64, i64)>, VectorStatus> {
    let first = component_for_path(layout, &[0])?;
    let second = component_for_path(layout, &[1])?;
    if first.ty != LirType::I64 || second.ty != LirType::I64 {
        return Err(VectorStatus::RepresentationMismatch);
    }
    let bytes = unsafe {
        std::slice::from_raw_parts(
            storage.as_ptr().cast::<u8>(),
            storage
                .len()
                .checked_mul(8)
                .ok_or(VectorStatus::AllocationSizeExceeded)?,
        )
    };
    let mut output = Vec::new();
    output
        .try_reserve_exact(length as usize)
        .map_err(|_| VectorStatus::OutOfMemory)?;
    for index in 0..length {
        let addresses =
            checked_vector_element_address(u64::from(index), u64::from(length), layout, allocation)
                .map_err(|_| VectorStatus::RepresentationMismatch)?;
        let first_offset = addresses
            .element_base_offset
            .checked_add(u64::from(first.offset))
            .ok_or(VectorStatus::RepresentationMismatch)?;
        let second_offset = addresses
            .element_base_offset
            .checked_add(u64::from(second.offset))
            .ok_or(VectorStatus::RepresentationMismatch)?;
        let first = read_i64(bytes, first_offset, first.alignment, endianness)?;
        let second = read_i64(bytes, second_offset, second.alignment, endianness)?;
        output.push((first, second));
    }
    Ok(output)
}

fn read_i64(
    bytes: &[u8],
    offset: u64,
    alignment: u32,
    endianness: Endianness,
) -> Result<i64, VectorStatus> {
    if alignment < 8 || offset % u64::from(alignment) != 0 {
        return Err(VectorStatus::RepresentationMismatch);
    }
    let start = usize::try_from(offset).map_err(|_| VectorStatus::RepresentationMismatch)?;
    let end = start
        .checked_add(8)
        .ok_or(VectorStatus::RepresentationMismatch)?;
    let raw: [u8; 8] = bytes
        .get(start..end)
        .ok_or(VectorStatus::RepresentationMismatch)?
        .try_into()
        .map_err(|_| VectorStatus::RepresentationMismatch)?;
    Ok(match endianness {
        Endianness::Little => i64::from_le_bytes(raw),
        Endianness::Big => i64::from_be_bytes(raw),
    })
}

fn component_for_path<'a>(
    layout: &'a VectorElementLayout,
    path: &[u16],
) -> Result<&'a crate::lir::module::RepresentationMemoryComponent, VectorStatus> {
    layout
        .components
        .iter()
        .find(|component| component.path.as_slice() == path)
        .ok_or(VectorStatus::RepresentationMismatch)
}

pub fn interpret_vector_pair_cat(values: &[(i64, i64)]) -> Vec<(i64, i64)> {
    values.to_vec()
}

pub fn interpret_vector_pair_lir(
    values: &[(i64, i64)],
    plan: &VectorPairI64LirPlan,
    layout: &VectorElementLayout,
) -> Result<Vec<(i64, i64)>, VectorStatus> {
    if plan.layout != layout.stable_fingerprint
        || layout.components.len() != 2
        || values.len().checked_mul(layout.stride as usize).is_none()
    {
        return Err(VectorStatus::RepresentationMismatch);
    }
    let mut output = Vec::new();
    output
        .try_reserve_exact(values.len())
        .map_err(|_| VectorStatus::OutOfMemory)?;
    for (index, value) in values.iter().copied().enumerate() {
        let mut published = false;
        let mut element_base = None;
        let mut stored = std::collections::BTreeMap::<u32, i64>::new();
        let mut loaded = std::collections::BTreeMap::<SmallVec<[u16; 4]>, i64>::new();
        for (position, instruction) in plan.instructions.iter().enumerate() {
            match (position, instruction) {
                (0, VectorPairLirInstruction::CheckAllocation) => {}
                (1, VectorPairLirInstruction::ComputeElementBaseChecked { stride })
                | (6, VectorPairLirInstruction::ComputeElementBaseChecked { stride })
                    if *stride == layout.stride =>
                {
                    let base = u64::try_from(index)
                        .ok()
                        .and_then(|index| index.checked_mul(u64::from(*stride)))
                        .ok_or(VectorStatus::RepresentationMismatch)?;
                    element_base = Some(base);
                }
                (
                    2 | 3,
                    VectorPairLirInstruction::StoreScalar {
                        semantic_path,
                        offset,
                        ty,
                    },
                ) if !published && *ty == LirType::I64 => {
                    let component = component_for_path(layout, semantic_path)?;
                    if component.offset != *offset || component.ty != *ty || element_base.is_none()
                    {
                        return Err(VectorStatus::RepresentationMismatch);
                    }
                    let scalar = match semantic_path.as_slice() {
                        [0] => value.0,
                        [1] => value.1,
                        _ => return Err(VectorStatus::RepresentationMismatch),
                    };
                    if stored.insert(*offset, scalar).is_some() {
                        return Err(VectorStatus::RepresentationMismatch);
                    }
                }
                (4, VectorPairLirInstruction::PublishElement) if stored.len() == 2 => {
                    published = true;
                    element_base = None;
                }
                (5, VectorPairLirInstruction::CheckBounds) if published && index < values.len() => {
                }
                (
                    7 | 8,
                    VectorPairLirInstruction::LoadScalar {
                        semantic_path,
                        offset,
                        ty,
                    },
                ) if published && *ty == LirType::I64 => {
                    let component = component_for_path(layout, semantic_path)?;
                    if component.offset != *offset || component.ty != *ty || element_base.is_none()
                    {
                        return Err(VectorStatus::RepresentationMismatch);
                    }
                    let scalar = *stored
                        .get(offset)
                        .ok_or(VectorStatus::RepresentationMismatch)?;
                    if loaded.insert(semantic_path.clone(), scalar).is_some() {
                        return Err(VectorStatus::RepresentationMismatch);
                    }
                }
                (9, VectorPairLirInstruction::AssembleValueBundle { representation })
                    if *representation == layout.representation && loaded.len() == 2 => {}
                _ => return Err(VectorStatus::RepresentationMismatch),
            }
        }
        if plan.instructions.len() != 10 || !published {
            return Err(VectorStatus::RepresentationMismatch);
        }
        output.push((
            *loaded
                .get(&smallvec![0])
                .ok_or(VectorStatus::RepresentationMismatch)?,
            *loaded
                .get(&smallvec![1])
                .ok_or(VectorStatus::RepresentationMismatch)?,
        ));
    }
    Ok(output)
}

/// Implements `impl:COLL-VECTOR-DIRECT-PRODUCT`.
/// Validates `impl:COLL-VECTOR-DIRECT-PRODUCT-VALIDATOR`.
pub fn register_vector_pair_i64(
    structures: &mut StructureGraph,
    representations: &mut RepresentationTable,
    target: &SelectedTarget,
) -> Result<
    (
        VectorSemanticIdentity,
        VectorPairI64RepresentationPlan,
        RepresentationId,
    ),
    VectorStatus,
> {
    let mut staged_structures = structures.clone();
    let mut staged_representations = representations.clone();
    let constructor = CollectionCarrierId::from_u32(0);
    let scalar = staged_structures
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::I64));
    let element = staged_structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec![scalar, scalar],
    });
    let element_representation = RepresentationClassifier::classify_vector_element(
        element,
        &staged_structures,
        &mut staged_representations,
        target.layout(),
    )
    .map_err(|_| VectorStatus::RepresentationMismatch)?;
    let element_layout = derive_vector_element_layout(
        element,
        element_representation,
        &staged_structures,
        &staged_representations,
        target,
        VectorElementEvidence::Static,
    )
    .map_err(|_| VectorStatus::RepresentationMismatch)?;
    let application = staged_structures.register_carrier_application(
        ConcreteStructure::Scalar(ScalarStructure::Pointer),
        constructor,
        smallvec![element],
    );
    let pointer = target
        .layout()
        .scalar(&LirType::EnvironmentRef)
        .map_err(|_| VectorStatus::TargetLayoutMismatch)?;
    let vector_representation = staged_representations.entries.push(Representation {
        kind: RepresentationKind::collection(constructor)
            .map_err(|_| VectorStatus::RepresentationMismatch)?,
        components: smallvec![LirType::EnvironmentRef],
        aggregate: None,
        size: pointer.size,
        alignment: pointer.alignment,
        passing: crate::compiler::lowering_plan::PassingMode::Direct,
        ownership: OwnershipClass::Managed,
    });
    let plan = VectorPairI64RepresentationPlan {
        carrier: constructor,
        element_layout,
        target: target.compact_fingerprint(),
        header_payload_layout_version: VECTOR_LAYOUT_VERSION,
    };
    *structures = staged_structures;
    *representations = staged_representations;
    Ok((
        VectorSemanticIdentity {
            constructor,
            application,
            element,
        },
        plan,
        vector_representation,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::optimizer_fingerprint::StableCandidateFingerprint;
    use crate::compiler::vector_element_layout::VectorElementLayoutCache;

    fn fixture() -> (
        PairVectorArtifact,
        VectorPairI64RepresentationPlan,
        VectorPairI64LirPlan,
    ) {
        let target = SelectedTarget::bootstrap_host();
        let mut structures = StructureGraph::new();
        let mut representations = RepresentationTable::bootstrap(target.layout()).unwrap();
        let (_, representation, _) =
            register_vector_pair_i64(&mut structures, &mut representations, &target).unwrap();
        let lir = VectorPairI64LirPlan::from_layout(&representation.element_layout).unwrap();
        let artifact = PairVectorArtifact::new(target, representation.clone()).unwrap();
        (artifact, representation, lir)
    }

    #[test]
    fn pair_layout_is_classifier_derived_direct_and_stable() {
        let (_, first, _) = fixture();
        let (_, second, _) = fixture();
        assert_eq!(
            (
                first.element_layout.size,
                first.element_layout.alignment,
                first.element_layout.stride,
            ),
            (16, 8, 16)
        );
        assert_eq!(first.element_layout.components.len(), 2);
        assert_eq!(
            first.element_layout.stable_fingerprint,
            second.element_layout.stable_fingerprint
        );
        let mut cache = VectorElementLayoutCache::default();
        let cold = cache.intern(first.element_layout.clone()).unwrap();
        let warm = cache.intern(first.element_layout).unwrap();
        assert_eq!(cache.len(), 1);
        assert!(std::sync::Arc::ptr_eq(&cold, &warm));
        assert_eq!(cold.stable_fingerprint, warm.stable_fingerprint);
    }

    #[test]
    fn cat_lir_and_native_pair_vectors_are_differentially_equal() {
        let (artifact, representation, lir) = fixture();
        let values = [(1, 2), (-3, 5), (i64::MAX, i64::MIN)];
        let cat = interpret_vector_pair_cat(&values);
        let interpreted =
            interpret_vector_pair_lir(&values, &lir, &representation.element_layout).unwrap();
        let (native, _) = artifact.construct_pairs(&values, true).unwrap();
        assert_eq!(cat, interpreted);
        assert_eq!(
            native
                .copy_i64_pairs(&representation.element_layout)
                .unwrap(),
            cat
        );
        assert_eq!(
            native.vector_get(0).unwrap().into_rust_pair().unwrap(),
            values[0]
        );
        assert_eq!(
            native
                .vector_get((values.len() - 1) as u32)
                .unwrap()
                .into_rust_pair()
                .unwrap(),
            values[values.len() - 1]
        );
        assert_eq!(
            native.vector_get(values.len() as u32),
            Err(VectorStatus::IndexOutOfBounds)
        );
    }

    #[test]
    fn empty_and_singleton_pair_vectors_preserve_bounds_status() {
        let (artifact, representation, _) = fixture();
        assert_eq!(artifact.live_roots(), 0);
        assert!(matches!(
            artifact.construct_pairs(&[(1, 2)], false),
            Err(VectorStatus::OutOfMemory)
        ));
        assert_eq!(artifact.live_roots(), 0);
        let (empty, _) = artifact.construct_pairs(&[], true).unwrap();
        assert_eq!(empty.len(), Ok(0));
        assert_eq!(empty.vector_get(0), Err(VectorStatus::IndexOutOfBounds));
        assert!(
            empty
                .copy_i64_pairs(&representation.element_layout)
                .unwrap()
                .is_empty()
        );
        let (one, _) = artifact.construct_pairs(&[(7, 11)], true).unwrap();
        assert_eq!(
            one.vector_get(0).unwrap().into_rust_pair().unwrap(),
            (7, 11)
        );
        assert_eq!(one.vector_get(1), Err(VectorStatus::IndexOutOfBounds));
    }

    #[test]
    fn component_lowering_is_scalar_and_never_touches_padding_or_ownership() {
        let (artifact, representation, lir) = fixture();
        assert_eq!(lir.scalar_store_count(), 2);
        assert_eq!(lir.scalar_load_count(), 2);
        let expected_components = representation
            .element_layout
            .components
            .iter()
            .map(|component| {
                (
                    component.path.clone(),
                    component.offset,
                    component.ty,
                    component.alignment,
                )
            })
            .collect::<Vec<_>>();
        let actual_stores = lir
            .instructions
            .iter()
            .filter_map(|instruction| match instruction {
                VectorPairLirInstruction::StoreScalar {
                    semantic_path,
                    offset,
                    ty,
                } => Some((semantic_path.clone(), *offset, *ty)),
                _ => None,
            })
            .collect::<Vec<_>>();
        let actual_loads = lir
            .instructions
            .iter()
            .filter_map(|instruction| match instruction {
                VectorPairLirInstruction::LoadScalar {
                    semantic_path,
                    offset,
                    ty,
                } => Some((semantic_path.clone(), *offset, *ty)),
                _ => None,
            })
            .collect::<Vec<_>>();
        let expected_accesses = expected_components
            .iter()
            .map(|(path, offset, ty, _)| (path.clone(), *offset, *ty))
            .collect::<Vec<_>>();
        assert_eq!(actual_stores, expected_accesses);
        assert_eq!(actual_loads, expected_accesses);
        assert!(
            expected_components
                .iter()
                .all(|(_, offset, ty, alignment)| {
                    *ty == LirType::I64
                        && *alignment == 8
                        && *offset % *alignment == 0
                        && offset
                            .checked_add(8)
                            .is_some_and(|end| end <= representation.element_layout.size)
                })
        );
        let audit = artifact.kernel_audit();
        assert_eq!(audit.construction_scalar_stores_per_element, 2);
        assert_eq!(audit.retrieval_scalar_loads_per_element, 2);
        assert_eq!(audit.padding_stores, 0);
        assert_eq!(audit.padding_loads, 0);
        assert_eq!(audit.retains, 0);
        assert_eq!(audit.releases, 0);
        assert_eq!(audit.managed_drop_glue_calls, 0);

        let mut wrong_offset = actual_stores.clone();
        wrong_offset[0].1 += 1;
        assert_ne!(wrong_offset, expected_accesses);
        let mut wrong_width = actual_stores.clone();
        wrong_width[0].2 = LirType::I8;
        assert_ne!(wrong_width, expected_accesses);
        let mut padding_location = actual_stores;
        padding_location[1].1 = representation.element_layout.size;
        assert_ne!(padding_location, expected_accesses);
    }

    #[test]
    fn inspection_uses_semantic_paths_and_rejects_wrong_fingerprint() {
        let (artifact, representation, _) = fixture();
        let (handle, _) = artifact.construct_pairs(&[(13, 17)], true).unwrap();
        let mut reordered = representation.element_layout.clone();
        reordered.components.reverse();
        assert_eq!(handle.copy_i64_pairs(&reordered).unwrap(), vec![(13, 17)]);

        let mut wrong = representation.element_layout;
        wrong.stable_fingerprint =
            StableVectorElementLayoutFingerprint(StableCandidateFingerprint([1, 2, 3, 4]));
        assert_eq!(
            handle.copy_i64_pairs(&wrong),
            Err(VectorStatus::RepresentationMismatch)
        );
    }

    #[test]
    fn pair_lir_interpreter_rejects_wrong_offset() {
        let (_, representation, mut lir) = fixture();
        let VectorPairLirInstruction::StoreScalar { offset, .. } = &mut lir.instructions[2] else {
            panic!("fixture store");
        };
        *offset += 1;
        assert_eq!(
            interpret_vector_pair_lir(&[(1, 2)], &lir, &representation.element_layout),
            Err(VectorStatus::RepresentationMismatch)
        );
    }

    #[test]
    fn pair_lir_interpreter_rejects_wrong_path() {
        let (_, representation, mut lir) = fixture();
        let VectorPairLirInstruction::LoadScalar { semantic_path, .. } = &mut lir.instructions[7]
        else {
            panic!("fixture load");
        };
        *semantic_path = smallvec![9];
        assert_eq!(
            interpret_vector_pair_lir(&[(1, 2)], &lir, &representation.element_layout),
            Err(VectorStatus::RepresentationMismatch)
        );
    }

    #[test]
    fn pair_lir_interpreter_rejects_reordered_publication() {
        let (_, representation, mut lir) = fixture();
        lir.instructions.swap(3, 4);
        assert_eq!(
            interpret_vector_pair_lir(&[(1, 2)], &lir, &representation.element_layout),
            Err(VectorStatus::RepresentationMismatch)
        );
    }

    #[test]
    fn pair_bundle_rejects_non_i64_components() {
        let (_, mut representation, _) = fixture();
        let bundle =
            PairI64ValueBundle::from_rust_pair(&representation.element_layout, (1, 2)).unwrap();
        representation.element_layout.components[0].ty = LirType::I8;
        assert_eq!(
            bundle.validate_against_layout(&representation.element_layout),
            Err(VectorStatus::RepresentationMismatch)
        );
    }
}
