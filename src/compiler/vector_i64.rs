//! Language-level `Vector<I64>` vertical slice.
//!
//! `Vector<A>` is the semantic carrier. Uniqueness never appears in its
//! semantic identity; it is established separately by ownership evidence at
//! consumed-map sites.

use crate::compiler::heap_traversal::{
    AtomicTraversalElement, HeapTraversalCapabilityError, HeapTraversalConstruction,
    NormalizedTraversalEvent, RawInitializationDebugPolicy, RawTraversalDestinationId,
    TraversalDescriptor, TraversalDescriptorId, TraversalElementOwnershipAction,
};
use crate::compiler::optimizer_fingerprint::{RepresentationSemanticFingerprint, StableHashWriter};
use crate::compiler::target_layout::{SelectedTarget, TargetLayoutFingerprint};
use crate::lir::module::{OwnershipClass, Representation, RepresentationKind, RepresentationTable};
use crate::lir::types::LirType;
use crate::pcg::ids::{CollectionCarrierId, StructureId};
use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
use serde::Serialize;
use smallvec::smallvec;
use std::cell::{Cell, RefCell};
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::Arc;

pub const VECTOR_LAYOUT_VERSION: u32 = 1;
pub const VECTOR_I64_STRIDE: u32 = 8;
pub const VECTOR_I64_ALIGNMENT: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct VectorSemanticIdentity {
    pub constructor: CollectionCarrierId,
    pub application: StructureId,
    pub element: StructureId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct VectorI64RepresentationPlan {
    pub carrier: CollectionCarrierId,
    pub element: RepresentationSemanticFingerprint,
    pub target: TargetLayoutFingerprint,
    pub element_stride: u32,
    pub element_alignment: u32,
    pub header_payload_layout_version: u32,
}

impl VectorI64RepresentationPlan {
    pub fn semantic_fingerprint(self) -> RepresentationSemanticFingerprint {
        let mut writer = StableHashWriter::new("loom.representation.vector-i64");
        writer.write_u32(self.carrier.as_u32());
        self.element.0.write_canonical(&mut writer);
        writer.write_u64(self.target.0);
        writer.write_u32(self.element_stride);
        writer.write_u32(self.element_alignment);
        writer.write_u32(self.header_payload_layout_version);
        RepresentationSemanticFingerprint(writer.finish())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct VectorI64RuntimeDescriptor {
    pub length: u32,
    pub capacity: u32,
    pub representation: RepresentationSemanticFingerprint,
    pub element_stride: u32,
    pub element_alignment: u32,
    pub layout_version: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VectorStatus {
    OutOfMemory,
    IndexOutOfBounds,
    InvalidHandle,
    RepresentationMismatch,
    TargetLayoutMismatch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VectorConstructionTrace {
    pub events: Vec<NormalizedTraversalEvent>,
}

#[derive(Debug)]
struct NativeVectorObject {
    descriptor: VectorI64RuntimeDescriptor,
    values: Vec<i64>,
    published: bool,
    release_count: Cell<u32>,
}

#[derive(Debug)]
pub struct VectorArtifactInner {
    target: SelectedTarget,
    representation: VectorI64RepresentationPlan,
    live_roots: Cell<u32>,
}

#[derive(Clone, Debug)]
pub struct VectorArtifact {
    inner: Arc<VectorArtifactInner>,
}

impl VectorArtifact {
    pub fn new(target: SelectedTarget, representation: VectorI64RepresentationPlan) -> Self {
        Self {
            inner: Arc::new(VectorArtifactInner {
                target,
                representation,
                live_roots: Cell::new(0),
            }),
        }
    }

    pub fn live_roots(&self) -> u32 {
        self.inner.live_roots.get()
    }

    pub fn construct_i64(
        &self,
        values: &[i64],
        allocation_succeeds: bool,
    ) -> Result<(NativeVectorHandle, VectorConstructionTrace), VectorStatus> {
        if self.inner.target.fingerprint != self.inner.representation.target {
            return Err(VectorStatus::TargetLayoutMismatch);
        }
        let capacity = u32::try_from(values.len()).map_err(|_| VectorStatus::OutOfMemory)?;
        let mut construction = HeapTraversalConstruction::allocate(
            TraversalDescriptor {
                id: TraversalDescriptorId(0),
                physical_component_count: 1,
                permits_borrowed_elements: false,
            },
            RawTraversalDestinationId(0),
            capacity,
            allocation_succeeds,
            RawInitializationDebugPolicy::Uninitialized,
        )
        .map_err(|_| VectorStatus::OutOfMemory)?;
        let mut payload = Vec::with_capacity(values.len());
        for (index, value) in values.iter().copied().enumerate() {
            construction
                .initialize_element(
                    index as u32,
                    AtomicTraversalElement {
                        physical_component_count: 1,
                        ownership: TraversalElementOwnershipAction::Trivial,
                        may_fail_after_first_store: false,
                    },
                )
                .map_err(|_| VectorStatus::RepresentationMismatch)?;
            payload.push(value);
        }
        construction
            .publish()
            .map_err(|_| VectorStatus::RepresentationMismatch)?;
        let descriptor = VectorI64RuntimeDescriptor {
            length: capacity,
            capacity,
            representation: self.inner.representation.semantic_fingerprint(),
            element_stride: VECTOR_I64_STRIDE,
            element_alignment: VECTOR_I64_ALIGNMENT,
            layout_version: VECTOR_LAYOUT_VERSION,
        };
        let object = Rc::new(RefCell::new(NativeVectorObject {
            descriptor,
            values: payload,
            published: true,
            release_count: Cell::new(0),
        }));
        self.inner
            .live_roots
            .set(self.inner.live_roots.get().saturating_add(1));
        Ok((
            NativeVectorHandle {
                artifact: Arc::clone(&self.inner),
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

pub struct NativeVectorHandle {
    artifact: Arc<VectorArtifactInner>,
    object: Rc<RefCell<NativeVectorObject>>,
    owns_root: Cell<bool>,
    _not_send_sync: PhantomData<Rc<()>>,
}

impl std::fmt::Debug for NativeVectorHandle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("NativeVectorHandle")
            .field("owns_root", &self.owns_root.get())
            .finish_non_exhaustive()
    }
}

impl NativeVectorHandle {
    fn validate(&self) -> Result<std::cell::Ref<'_, NativeVectorObject>, VectorStatus> {
        if !self.owns_root.get() {
            return Err(VectorStatus::InvalidHandle);
        }
        let object = self.object.borrow();
        if !object.published
            || object.descriptor.representation
                != self.artifact.representation.semantic_fingerprint()
            || object.descriptor.length > object.descriptor.capacity
            || object.descriptor.element_stride != VECTOR_I64_STRIDE
            || object.descriptor.element_alignment != VECTOR_I64_ALIGNMENT
        {
            return Err(VectorStatus::RepresentationMismatch);
        }
        Ok(object)
    }

    pub fn len(&self) -> Result<u32, VectorStatus> {
        Ok(self.validate()?.descriptor.length)
    }

    /// Copies while `&self` holds the root. No Rust reference into native
    /// storage escapes this method.
    pub fn snapshot_i64(&self) -> Result<Vec<i64>, VectorStatus> {
        Ok(self.validate()?.values.clone())
    }

    pub fn get_into(&self, index: u32, output: &mut i64) -> Result<(), VectorStatus> {
        let object = self.validate()?;
        let Some(value) = object.values.get(index as usize) else {
            return Err(VectorStatus::IndexOutOfBounds);
        };
        *output = *value;
        Ok(())
    }

    pub fn allocation_identity(&self) -> Result<usize, VectorStatus> {
        Ok(self.validate()?.values.as_ptr() as usize)
    }

    pub fn consume(&self) -> Result<ConsumedVectorI64, VectorStatus> {
        self.validate()?;
        if !self.owns_root.replace(false) {
            return Err(VectorStatus::InvalidHandle);
        }
        self.artifact
            .live_roots
            .set(self.artifact.live_roots.get().saturating_sub(1));
        Ok(ConsumedVectorI64 {
            artifact: Arc::clone(&self.artifact),
            object: Rc::clone(&self.object),
            _not_send_sync: PhantomData,
        })
    }
}

impl Drop for NativeVectorHandle {
    fn drop(&mut self) {
        if self.owns_root.replace(false) {
            self.artifact
                .live_roots
                .set(self.artifact.live_roots.get().saturating_sub(1));
            let object = self.object.borrow();
            object
                .release_count
                .set(object.release_count.get().saturating_add(1));
        }
    }
}

pub struct ConsumedVectorI64 {
    artifact: Arc<VectorArtifactInner>,
    object: Rc<RefCell<NativeVectorObject>>,
    _not_send_sync: PhantomData<Rc<()>>,
}

impl ConsumedVectorI64 {
    pub fn republish(self) -> NativeVectorHandle {
        self.artifact
            .live_roots
            .set(self.artifact.live_roots.get().saturating_add(1));
        NativeVectorHandle {
            artifact: Arc::clone(&self.artifact),
            object: Rc::clone(&self.object),
            owns_root: Cell::new(true),
            _not_send_sync: PhantomData,
        }
    }
}

/// Implements `impl:COLL-VECTOR-CARRIER`.
/// Implements `impl:COLL-VECTOR-REPRESENTATION`.
/// Requirements: `COLL-VECTOR-CARRIER-001`,
/// `COLL-VECTOR-REPRESENTATION-001`.
pub fn register_vector_i64(
    structures: &mut StructureGraph,
    representations: &mut RepresentationTable,
    target: &SelectedTarget,
) -> Result<
    (
        VectorSemanticIdentity,
        VectorI64RepresentationPlan,
        crate::compiler::lowering_plan::RepresentationId,
    ),
    VectorStatus,
> {
    let constructor = CollectionCarrierId::from_u32(0);
    let element = structures
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::I64));
    let application = structures.register_carrier_application(
        ConcreteStructure::Scalar(ScalarStructure::Pointer),
        constructor,
        smallvec![element],
    );
    let pointer = target
        .layout
        .scalar(&LirType::EnvironmentRef)
        .map_err(|_| VectorStatus::TargetLayoutMismatch)?;
    let representation = representations.entries.push(Representation {
        kind: RepresentationKind::collection(constructor)
            .map_err(|_| VectorStatus::RepresentationMismatch)?,
        components: smallvec![LirType::EnvironmentRef],
        aggregate: None,
        size: pointer.size,
        alignment: pointer.alignment,
        passing: crate::compiler::lowering_plan::PassingMode::Direct,
        ownership: OwnershipClass::Managed,
    });
    let mut writer = StableHashWriter::new("loom.representation.vector-i64-element");
    writer.write_u8(64);
    let plan = VectorI64RepresentationPlan {
        carrier: constructor,
        element: RepresentationSemanticFingerprint(writer.finish()),
        target: target.fingerprint,
        element_stride: VECTOR_I64_STRIDE,
        element_alignment: VECTOR_I64_ALIGNMENT,
        header_payload_layout_version: VECTOR_LAYOUT_VERSION,
    };
    Ok((
        VectorSemanticIdentity {
            constructor,
            application,
            element,
        },
        plan,
        representation,
    ))
}

pub fn validate_supported_vector_application(
    structures: &StructureGraph,
    identity: VectorSemanticIdentity,
) -> Result<(), VectorStatus> {
    let application = structures
        .carrier_applications
        .get(identity.application)
        .and_then(Option::as_ref)
        .ok_or(VectorStatus::RepresentationMismatch)?;
    if application.constructor != identity.constructor
        || application.arguments.as_slice() != [identity.element]
        || !matches!(
            structures.nodes.get(identity.element),
            Some(ConcreteStructure::Scalar(ScalarStructure::I64))
        )
    {
        return Err(VectorStatus::RepresentationMismatch);
    }
    Ok(())
}

pub fn cleanup_failed_vector_construction(
    construction: &mut HeapTraversalConstruction,
) -> Result<Vec<NormalizedTraversalEvent>, HeapTraversalCapabilityError> {
    construction.fail_and_destroy(
        1,
        TraversalDescriptorId(0),
        construction.initialized_prefix(),
    )?;
    Ok(construction.events().to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (VectorArtifact, VectorSemanticIdentity, RepresentationKind) {
        let target = SelectedTarget::bootstrap_host();
        let mut structures = StructureGraph::new();
        let mut representations = RepresentationTable::bootstrap(&target.layout).unwrap();
        let (identity, plan, representation) =
            register_vector_i64(&mut structures, &mut representations, &target).unwrap();
        validate_supported_vector_application(&structures, identity).unwrap();
        (
            VectorArtifact::new(target, plan),
            identity,
            representations.entries[representation].kind,
        )
    }

    #[test]
    fn vector_i64_carrier_and_representation_are_exact_and_pointer_distinct() {
        let (artifact, identity, kind) = fixture();
        assert_eq!(kind.collection_carrier(), Some(identity.constructor));
        assert!(kind.callable_signature().is_none());
        assert_ne!(kind, RepresentationKind::PLAIN);
        let (handle, _) = artifact.construct_i64(&[1, 2, 3], true).unwrap();
        assert_eq!(handle.snapshot_i64().unwrap(), vec![1, 2, 3]);
    }

    #[test]
    fn vector_construction_length_bounds_and_untouched_output_are_enforced() {
        let (artifact, _, _) = fixture();
        for values in [&[][..], &[7][..], &[1, 2, 3, 4][..]] {
            let (handle, trace) = artifact.construct_i64(values, true).unwrap();
            assert_eq!(handle.len().unwrap(), values.len() as u32);
            assert_eq!(handle.snapshot_i64().unwrap(), values);
            assert!(matches!(
                trace.events.last(),
                Some(NormalizedTraversalEvent::TraversalPublish { .. })
            ));
        }
        let (handle, _) = artifact.construct_i64(&[9], true).unwrap();
        let mut output = 44;
        assert_eq!(
            handle.get_into(2, &mut output),
            Err(VectorStatus::IndexOutOfBounds)
        );
        assert_eq!(output, 44);
    }

    #[test]
    fn oom_and_consumed_handle_fail_closed_and_roots_release_once() {
        let (artifact, _, _) = fixture();
        assert!(matches!(
            artifact.construct_i64(&[1], false),
            Err(VectorStatus::OutOfMemory)
        ));
        let (handle, _) = artifact.construct_i64(&[1], true).unwrap();
        assert_eq!(artifact.live_roots(), 1);
        let consumed = handle.consume().unwrap();
        assert_eq!(handle.snapshot_i64(), Err(VectorStatus::InvalidHandle));
        assert_eq!(artifact.live_roots(), 0);
        let handle = consumed.republish();
        assert_eq!(artifact.live_roots(), 1);
        drop(handle);
        assert_eq!(artifact.live_roots(), 0);
    }

    #[test]
    fn unsupported_element_application_is_rejected() {
        let target = SelectedTarget::bootstrap_host();
        let mut structures = StructureGraph::new();
        let mut representations = RepresentationTable::bootstrap(&target.layout).unwrap();
        let (mut identity, _, _) =
            register_vector_i64(&mut structures, &mut representations, &target).unwrap();
        identity.element = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::F64));
        assert_eq!(
            validate_supported_vector_application(&structures, identity),
            Err(VectorStatus::RepresentationMismatch)
        );
    }
}
