//! Language-level `Vector<I64>` vertical slice.
//!
//! `Vector<A>` is the semantic carrier. Uniqueness never appears in its
//! semantic identity; it is established separately by ownership evidence at
//! consumed-map sites.

use crate::codegen::native_jit::{
    NativeVectorI64KernelAudit, NativeVectorI64PrimitiveTransform, NativeVectorI64Transform,
    compile_vector_i64_kernel,
};
use crate::compiler::evidence::{
    AlgebraicTheory, EvidenceRegistry, EvidenceStatus, ResolvedOperation, TheoryLaw,
    TheoryOperation,
};
use crate::compiler::heap_traversal::{
    AtomicTraversalElement, HeapTraversalCapabilityError, HeapTraversalConstruction,
    NormalizedTraversalEvent, RawInitializationDebugPolicy, RawTraversalDestinationId,
    TraversalDescriptor, TraversalDescriptorId, TraversalElementOwnershipAction,
};
use crate::compiler::operational_semantics::TraversalExecutionContract;
use crate::compiler::optimizer_fingerprint::{RepresentationSemanticFingerprint, StableHashWriter};
use crate::compiler::representation_classifier::RepresentationClassifier;
use crate::compiler::target_layout::{SelectedTarget, TargetLayoutFingerprint};
use crate::compiler::unique_traversal::{
    ConsumedUniqueTraversalReuseEvidence, ElementRepresentationReuse, StableBufferIdentity,
    UniqueElementTransformContract, UniqueOwnershipProof, ValidatedConsumedUniqueTraversalReuse,
    validate_consumed_unique_traversal_reuse,
};
use crate::compiler::vector_element_layout::{
    VectorElementEvidence, VectorElementLayout, checked_vector_allocation,
    derive_vector_element_layout,
};
use crate::lir::module::{OwnershipClass, Representation, RepresentationKind, RepresentationTable};
use crate::lir::types::ConcreteMorphismSignature;
use crate::lir::types::LirType;
use crate::pcg::ids::{
    CallableEntrySignatureId, CollectionCarrierId, EvidenceId, ModelId, StructureId,
};
use crate::pcg::primitive::PrimitiveId;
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VectorI64RepresentationPlan {
    pub carrier: CollectionCarrierId,
    pub element: RepresentationSemanticFingerprint,
    pub target: TargetLayoutFingerprint,
    pub element_stride: u32,
    pub element_alignment: u32,
    pub header_payload_layout_version: u32,
    /// Concrete classifier-derived element memory geometry. It is excluded
    /// from the historical Vector<I64> semantic hash because the old scalar
    /// fields already bind the accepted ABI; its own stable fingerprint binds
    /// the generic V2.1 plan.
    #[serde(skip)]
    pub element_layout: VectorElementLayout,
}

impl VectorI64RepresentationPlan {
    pub fn semantic_fingerprint(&self) -> RepresentationSemanticFingerprint {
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
    AllocationSizeExceeded,
    IndexOutOfBounds,
    InvalidHandle,
    RepresentationMismatch,
    TargetLayoutMismatch,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize)]
pub struct VectorAccessAudit {
    pub checked_vector_gets: u32,
    pub bounds_comparisons: u32,
    pub bounds_failure_edges: u32,
    pub traversal_element_loads: u32,
    pub traversal_element_stores: u32,
    pub traversal_element_bounds_checks: u32,
    pub traversal_loop_condition_checks: u32,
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
    owner_atom: u64,
    semantic_roots: Cell<u32>,
    active_borrows: Cell<u32>,
}

#[derive(Debug)]
pub struct VectorArtifactInner {
    target: SelectedTarget,
    representation: VectorI64RepresentationPlan,
    live_roots: Cell<u32>,
    next_owner_atom: Cell<u64>,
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
                next_owner_atom: Cell::new(1),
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
        if self.inner.target.compact_fingerprint() != self.inner.representation.target {
            return Err(VectorStatus::TargetLayoutMismatch);
        }
        self.inner
            .representation
            .element_layout
            .validate_i64_storage(&self.inner.target, false)
            .map_err(|_| VectorStatus::RepresentationMismatch)?;
        if self.inner.representation.element_stride != VECTOR_I64_STRIDE
            || self.inner.representation.element_alignment != VECTOR_I64_ALIGNMENT
            || self.inner.representation.header_payload_layout_version != VECTOR_LAYOUT_VERSION
        {
            return Err(VectorStatus::RepresentationMismatch);
        }
        let capacity = u32::try_from(values.len()).map_err(|_| VectorStatus::OutOfMemory)?;
        checked_vector_allocation(
            u64::from(capacity),
            &self.inner.representation.element_layout,
            self.inner.target.layout(),
        )
        .map_err(|_| VectorStatus::AllocationSizeExceeded)?;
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
            element_stride: self.inner.representation.element_layout.stride,
            element_alignment: self.inner.representation.element_layout.alignment,
            layout_version: VECTOR_LAYOUT_VERSION,
        };
        let object = Rc::new(RefCell::new(NativeVectorObject {
            descriptor,
            values: payload,
            published: true,
            release_count: Cell::new(0),
            owner_atom: self.inner.next_owner_atom.get(),
            semantic_roots: Cell::new(1),
            active_borrows: Cell::new(0),
        }));
        self.inner
            .next_owner_atom
            .set(self.inner.next_owner_atom.get().saturating_add(1));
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
            || object.descriptor.element_stride
                != self.artifact.representation.element_layout.stride
            || object.descriptor.element_alignment
                != self.artifact.representation.element_layout.alignment
        {
            return Err(VectorStatus::RepresentationMismatch);
        }
        Ok(object)
    }

    pub fn len(&self) -> Result<u32, VectorStatus> {
        Ok(self.validate()?.descriptor.length)
    }

    /// Implements `impl:COLL-VECTOR-INSPECTION-LIFETIME`.
    /// Copies while `&self` holds the root. No Rust reference into native
    /// storage escapes this method.
    pub fn snapshot_i64(&self) -> Result<Vec<i64>, VectorStatus> {
        Ok(self.validate()?.values.clone())
    }

    pub fn get_into(&self, index: u32, output: &mut i64) -> Result<(), VectorStatus> {
        self.get_into_audited(index, output).0
    }

    pub fn get_into_audited(
        &self,
        index: u32,
        output: &mut i64,
    ) -> (Result<(), VectorStatus>, VectorAccessAudit) {
        // Implements `impl:COLL-VECTOR-ACCESS-AUDIT`.
        let audit = VectorAccessAudit {
            checked_vector_gets: 1,
            bounds_comparisons: 1,
            bounds_failure_edges: 1,
            ..VectorAccessAudit::default()
        };
        let object = match self.validate() {
            Ok(object) => object,
            Err(error) => return (Err(error), audit),
        };
        let Some(value) = object.values.get(index as usize) else {
            return (Err(VectorStatus::IndexOutOfBounds), audit);
        };
        *output = *value;
        (Ok(()), audit)
    }

    pub fn allocation_identity(&self) -> Result<usize, VectorStatus> {
        Ok(self.validate()?.values.as_ptr() as usize)
    }

    pub fn artifact_representation(&self) -> VectorI64RepresentationPlan {
        self.artifact.representation.clone()
    }

    pub fn consume(&self) -> Result<ConsumedVectorI64, VectorStatus> {
        self.validate()?;
        if !self.owns_root.replace(false) {
            return Err(VectorStatus::InvalidHandle);
        }
        self.artifact
            .live_roots
            .set(self.artifact.live_roots.get().saturating_sub(1));
        self.object.borrow().semantic_roots.set(0);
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
            object.semantic_roots.set(0);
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
        self.object.borrow().semantic_roots.set(1);
        NativeVectorHandle {
            artifact: Arc::clone(&self.artifact),
            object: Rc::clone(&self.object),
            owns_root: Cell::new(true),
            _not_send_sync: PhantomData,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RegisteredVectorFunctorModel {
    pub model: ModelId,
    pub evidence: EvidenceId,
    pub operation: ResolvedOperationFingerprint,
    pub entry_signature: CallableEntrySignatureId,
    pub traversal_contract: TraversalExecutionContract,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct ResolvedOperationFingerprint(
    pub crate::compiler::optimizer_fingerprint::StableCandidateFingerprint,
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum VectorI64ElementCallable {
    WrappingAdd(i64),
    WrappingMultiply(i64),
    BitXor(i64),
    Composed {
        inner: VectorI64PrimitiveCallable,
        outer: VectorI64PrimitiveCallable,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum VectorI64PrimitiveCallable {
    WrappingAdd(i64),
    WrappingMultiply(i64),
    BitXor(i64),
}

impl VectorI64PrimitiveCallable {
    fn native(self) -> NativeVectorI64PrimitiveTransform {
        match self {
            Self::WrappingAdd(value) => NativeVectorI64PrimitiveTransform::WrappingAdd(value),
            Self::WrappingMultiply(value) => {
                NativeVectorI64PrimitiveTransform::WrappingMultiply(value)
            }
            Self::BitXor(value) => NativeVectorI64PrimitiveTransform::BitXor(value),
        }
    }

    fn apply(self, value: i64) -> i64 {
        match self {
            Self::WrappingAdd(addend) => value.wrapping_add(addend),
            Self::WrappingMultiply(factor) => value.wrapping_mul(factor),
            Self::BitXor(mask) => value ^ mask,
        }
    }
}

impl VectorI64ElementCallable {
    fn native(self) -> NativeVectorI64Transform {
        match self {
            Self::WrappingAdd(value) => NativeVectorI64Transform::WrappingAdd(value),
            Self::WrappingMultiply(value) => NativeVectorI64Transform::WrappingMultiply(value),
            Self::BitXor(value) => NativeVectorI64Transform::BitXor(value),
            Self::Composed { inner, outer } => NativeVectorI64Transform::Composed {
                inner: inner.native(),
                outer: outer.native(),
            },
        }
    }

    fn apply(self, value: i64) -> i64 {
        match self {
            Self::WrappingAdd(addend) => value.wrapping_add(addend),
            Self::WrappingMultiply(factor) => value.wrapping_mul(factor),
            Self::BitXor(mask) => value ^ mask,
            Self::Composed { inner, outer } => outer.apply(inner.apply(value)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VectorI64CallableSummary {
    pub entry_signature: CallableEntrySignatureId,
    pub statically_resolved: bool,
    pub pure: bool,
    pub total: bool,
    pub nontrapping: bool,
    pub status_neutral: bool,
    pub allocation_neutral: bool,
    pub ownership_neutral: bool,
    pub dynamic_evidence: bool,
    pub managed_capture: bool,
}

impl VectorI64CallableSummary {
    pub fn eligible(entry_signature: CallableEntrySignatureId) -> Self {
        Self {
            entry_signature,
            statically_resolved: true,
            pure: true,
            total: true,
            nontrapping: true,
            status_neutral: true,
            allocation_neutral: true,
            ownership_neutral: true,
            dynamic_evidence: false,
            managed_capture: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct UniqueVectorTraversalId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum VectorMapLirInstruction {
    BeginUniqueVectorTraversal {
        capability: UniqueVectorTraversalId,
    },
    LoopHeader {
        capability: UniqueVectorTraversalId,
    },
    LoadTraversalElement {
        capability: UniqueVectorTraversalId,
    },
    ApplyStaticCallable,
    StoreAndAdvanceTraversalElement {
        current: UniqueVectorTraversalId,
        successor: UniqueVectorTraversalId,
    },
    LoopBackedge {
        capability: UniqueVectorTraversalId,
    },
    EndUniqueVectorTraversal {
        capability: UniqueVectorTraversalId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VectorMapLirPlan {
    pub model: ModelId,
    pub operation: ResolvedOperationFingerprint,
    pub representation: RepresentationSemanticFingerprint,
    pub callable: VectorI64ElementCallable,
    pub summary: VectorI64CallableSummary,
    pub instructions: Box<[VectorMapLirInstruction]>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum VectorMapError {
    #[error("the map model or operation identity does not match Functor<Vector>")]
    OperationMismatch,
    #[error("the element callable has an incompatible entry signature")]
    CallableSignatureMismatch,
    #[error("the element callable is outside the initial static total I64 contract")]
    IneligibleCallable,
    #[error("the vector representation does not match Vector<I64>")]
    RepresentationMismatch,
    #[error("the logical traversal capability is not linear across the loop")]
    CapabilityDrift,
    #[error("the vector is not a uniquely consumed owner")]
    NotUnique,
    #[error("native vector kernel compilation failed: {0}")]
    Native(String),
}

#[derive(Debug)]
pub struct VectorMapExecution {
    pub handle: NativeVectorHandle,
    pub owner_identity_before: usize,
    pub owner_identity_after: usize,
    pub reuse: ValidatedConsumedUniqueTraversalReuse,
    pub audit: NativeVectorI64KernelAudit,
    pub traversal_passes: u32,
}

impl PartialEq for NativeVectorHandle {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.object, &other.object) && self.owns_root.get() == other.owns_root.get()
    }
}

impl Eq for NativeVectorHandle {}

/// Registers the exact static `Functor<Vector>` model. The evidence is
/// compile-time semantic authority and contributes no native ABI component.
pub fn register_vector_functor_model(
    evidence: &mut EvidenceRegistry,
    structures: &mut StructureGraph,
    identity: VectorSemanticIdentity,
    entry_signature: CallableEntrySignatureId,
) -> Result<RegisteredVectorFunctorModel, VectorMapError> {
    validate_supported_vector_application(structures, identity)
        .map_err(|_| VectorMapError::RepresentationMismatch)?;
    let callable = structures.nodes.push(ConcreteStructure::Closure);
    let map_source = structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec![callable, identity.application],
    });
    let signature = ConcreteMorphismSignature {
        source: map_source,
        target: identity.application,
    };
    let operation = ResolvedOperation::Intrinsic {
        primitive: PrimitiveId::VectorMap,
        signature: signature.clone(),
        arity: 2,
    };
    let theory = evidence.register_theory(AlgebraicTheory {
        name: "Functor<Vector>".into(),
        sort_count: 1,
        operations: Box::new([TheoryOperation {
            name: "map".into(),
            signature,
        }]),
        laws: Box::new([
            TheoryLaw {
                name: "functor_identity".into(),
            },
            TheoryLaw {
                name: "functor_composition".into(),
            },
        ]),
    });
    let model = evidence
        .register_model(
            "Functor<Vector<I64>>",
            theory,
            Box::new([identity.application]),
            Box::new([operation.clone()]),
            true,
            EvidenceStatus::CertificateChecked,
        )
        .map_err(|_| VectorMapError::OperationMismatch)?;
    let model_data = evidence
        .model(model)
        .map_err(|_| VectorMapError::OperationMismatch)?;
    let mut writer = StableHashWriter::new("loom.operation.vector-map-i64");
    writer.write_u8(PrimitiveId::VectorMap as u8);
    writer.write_u32(identity.constructor.as_u32());
    writer.write_u32(entry_signature.as_u32());
    Ok(RegisteredVectorFunctorModel {
        model,
        evidence: model_data.evidence,
        operation: ResolvedOperationFingerprint(writer.finish()),
        entry_signature,
        traversal_contract: TraversalExecutionContract::ALLOCATION_NEUTRAL_OPTION,
    })
}

/// Implements `impl:TRAV-VECTOR-MAP`.
/// Implements `impl:TRAV-VECTOR-CALLABLE-VALIDATOR`.
/// Requirements: `TRAV-VECTOR-MAP-001`, `TRAV-VECTOR-CALLABLE-001`.
pub fn lower_consumed_vector_i64_map(
    model: RegisteredVectorFunctorModel,
    representation: VectorI64RepresentationPlan,
    callable: VectorI64ElementCallable,
    summary: VectorI64CallableSummary,
) -> Result<VectorMapLirPlan, VectorMapError> {
    if summary.entry_signature != model.entry_signature {
        return Err(VectorMapError::CallableSignatureMismatch);
    }
    if !summary.statically_resolved
        || !summary.pure
        || !summary.total
        || !summary.nontrapping
        || !summary.status_neutral
        || !summary.allocation_neutral
        || !summary.ownership_neutral
        || summary.dynamic_evidence
        || summary.managed_capture
    {
        return Err(VectorMapError::IneligibleCallable);
    }
    let initial = UniqueVectorTraversalId(0);
    let successor = UniqueVectorTraversalId(1);
    let plan = VectorMapLirPlan {
        model: model.model,
        operation: model.operation,
        representation: representation.semantic_fingerprint(),
        callable,
        summary,
        instructions: Box::new([
            VectorMapLirInstruction::BeginUniqueVectorTraversal {
                capability: initial,
            },
            VectorMapLirInstruction::LoopHeader {
                capability: initial,
            },
            VectorMapLirInstruction::LoadTraversalElement {
                capability: initial,
            },
            VectorMapLirInstruction::ApplyStaticCallable,
            VectorMapLirInstruction::StoreAndAdvanceTraversalElement {
                current: initial,
                successor,
            },
            VectorMapLirInstruction::LoopBackedge {
                capability: successor,
            },
            VectorMapLirInstruction::EndUniqueVectorTraversal {
                capability: successor,
            },
        ]),
    };
    validate_vector_map_lir(&plan)?;
    Ok(plan)
}

/// Implements `impl:TRAV-VECTOR-CAPABILITY-SSA-VALIDATOR`.
/// Implements `impl:TRAV-VECTOR-INBOUNDS-VALIDATOR`.
/// Implements `impl:TRAV-VECTOR-BOUNDS-ELISION-VALIDATOR`.
pub fn validate_vector_map_lir(plan: &VectorMapLirPlan) -> Result<(), VectorMapError> {
    let [
        VectorMapLirInstruction::BeginUniqueVectorTraversal {
            capability: initial,
        },
        VectorMapLirInstruction::LoopHeader { capability: header },
        VectorMapLirInstruction::LoadTraversalElement { capability: load },
        VectorMapLirInstruction::ApplyStaticCallable,
        VectorMapLirInstruction::StoreAndAdvanceTraversalElement { current, successor },
        VectorMapLirInstruction::LoopBackedge {
            capability: backedge,
        },
        VectorMapLirInstruction::EndUniqueVectorTraversal { capability: exit },
    ] = plan.instructions.as_ref()
    else {
        return Err(VectorMapError::CapabilityDrift);
    };
    if initial != header
        || header != load
        || load != current
        || successor != backedge
        || backedge != exit
        || initial == successor
    {
        return Err(VectorMapError::CapabilityDrift);
    }
    Ok(())
}

pub fn interpret_vector_map_cat(values: &[i64], callable: VectorI64ElementCallable) -> Vec<i64> {
    values
        .iter()
        .copied()
        .map(|value| callable.apply(value))
        .collect()
}

pub fn interpret_vector_map_lir(
    values: &[i64],
    plan: &VectorMapLirPlan,
) -> Result<Vec<i64>, VectorMapError> {
    validate_vector_map_lir(plan)?;
    let mut result = values.to_vec();
    for value in &mut result {
        *value = plan.callable.apply(*value);
    }
    Ok(result)
}

fn stable_vector_buffer_identity(
    representation: RepresentationSemanticFingerprint,
    owner_atom: u64,
) -> StableBufferIdentity {
    let mut writer = StableHashWriter::new("loom.vector-i64.buffer");
    representation.0.write_canonical(&mut writer);
    writer.write_u64(owner_atom);
    StableBufferIdentity(writer.finish())
}

pub fn certify_vector_i64_unique_reuse(
    handle: &NativeVectorHandle,
    plan: &VectorMapLirPlan,
) -> Result<ValidatedConsumedUniqueTraversalReuse, VectorMapError> {
    validate_vector_map_lir(plan)?;
    let object = handle.validate().map_err(|_| VectorMapError::NotUnique)?;
    if object.semantic_roots.get() != 1 || object.active_borrows.get() != 0 {
        return Err(VectorMapError::NotUnique);
    }
    if object.descriptor.representation != plan.representation {
        return Err(VectorMapError::RepresentationMismatch);
    }
    let context = crate::compiler::optimizer_fingerprint::PlanningSemanticContextFingerprint::new(
        &handle.artifact.target,
        crate::compiler::evidence::EvidencePolicy::Certified,
        crate::compiler::optimizer_fingerprint::FloatingPointOptimizationPolicy::STRICT_IEEE,
    );
    validate_consumed_unique_traversal_reuse(ConsumedUniqueTraversalReuseEvidence {
        buffer: stable_vector_buffer_identity(plan.representation, object.owner_atom),
        collection_representation: plan.representation,
        element_representation: ElementRepresentationReuse {
            source: handle.artifact.representation.element,
            target: handle.artifact.representation.element,
            source_size: handle.artifact.representation.element_layout.size,
            target_size: handle.artifact.representation.element_layout.size,
            source_alignment: handle.artifact.representation.element_layout.alignment,
            target_alignment: handle.artifact.representation.element_layout.alignment,
            source_stride: handle.artifact.representation.element_layout.stride,
            target_stride: handle.artifact.representation.element_layout.stride,
        },
        length: object.descriptor.length,
        capacity: object.descriptor.capacity,
        ownership: UniqueOwnershipProof {
            owner_atom: object.owner_atom,
            owned_root_count: 1,
            retained_alias_count: 0,
            active_borrow_count: 0,
            owner_is_consumed: true,
        },
        transform: UniqueElementTransformContract {
            pure: plan.summary.pure,
            total: plan.summary.total,
            nontrapping: plan.summary.nontrapping,
            allocation_neutral: plan.summary.allocation_neutral,
            ownership_neutral: plan.summary.ownership_neutral,
            has_managed_capture: plan.summary.managed_capture,
        },
        planning_context: context,
    })
    .map_err(|_| VectorMapError::NotUnique)
}

/// Implements `impl:TRAV-VECTOR-UNIQUE-REUSE`.
/// Implements `impl:TRAV-VECTOR-LOOP-OWNERSHIP-VALIDATOR`.
/// Requirements: `TRAV-VECTOR-UNIQUE-REUSE-001`,
/// `TRAV-VECTOR-LOOP-OWNERSHIP-001`.
pub fn execute_consumed_vector_i64_map_native(
    consumed: ConsumedVectorI64,
    plan: &VectorMapLirPlan,
) -> Result<VectorMapExecution, VectorMapError> {
    validate_vector_map_lir(plan)?;
    let (length, capacity, owner_atom, representation, pointer_before) = {
        let object = consumed.object.borrow();
        if object.semantic_roots.get() != 0 || object.active_borrows.get() != 0 {
            return Err(VectorMapError::NotUnique);
        }
        (
            object.descriptor.length,
            object.descriptor.capacity,
            object.owner_atom,
            object.descriptor.representation,
            object.values.as_ptr() as usize,
        )
    };
    if representation != plan.representation {
        return Err(VectorMapError::RepresentationMismatch);
    }
    let context = crate::compiler::optimizer_fingerprint::PlanningSemanticContextFingerprint::new(
        &consumed.artifact.target,
        crate::compiler::evidence::EvidencePolicy::Certified,
        crate::compiler::optimizer_fingerprint::FloatingPointOptimizationPolicy::STRICT_IEEE,
    );
    let reuse = validate_consumed_unique_traversal_reuse(ConsumedUniqueTraversalReuseEvidence {
        buffer: stable_vector_buffer_identity(plan.representation, owner_atom),
        collection_representation: plan.representation,
        element_representation: ElementRepresentationReuse {
            source: consumed.artifact.representation.element,
            target: consumed.artifact.representation.element,
            source_size: consumed.artifact.representation.element_layout.size,
            target_size: consumed.artifact.representation.element_layout.size,
            source_alignment: consumed.artifact.representation.element_layout.alignment,
            target_alignment: consumed.artifact.representation.element_layout.alignment,
            source_stride: consumed.artifact.representation.element_layout.stride,
            target_stride: consumed.artifact.representation.element_layout.stride,
        },
        length,
        capacity,
        ownership: UniqueOwnershipProof {
            owner_atom,
            owned_root_count: 1,
            retained_alias_count: 0,
            active_borrow_count: 0,
            owner_is_consumed: true,
        },
        transform: UniqueElementTransformContract {
            pure: plan.summary.pure,
            total: plan.summary.total,
            nontrapping: plan.summary.nontrapping,
            allocation_neutral: plan.summary.allocation_neutral,
            ownership_neutral: plan.summary.ownership_neutral,
            has_managed_capture: plan.summary.managed_capture,
        },
        planning_context: context,
    })
    .map_err(|_| VectorMapError::NotUnique)?;
    let kernel = compile_vector_i64_kernel(
        &consumed.artifact.target,
        &consumed.artifact.representation.element_layout,
        plan.callable.native(),
    )
    .map_err(|error| VectorMapError::Native(error.to_string()))?;
    {
        let mut object = consumed.object.borrow_mut();
        // SAFETY: construction checked the immutable artifact layout against
        // the contiguous I64 ABI before publication. This Vec owns initialized
        // elements; the mutable RefCell borrow and checked unique traversal
        // exclude all other access for the call. The kernel remains live.
        unsafe { kernel.run(object.values.as_mut_ptr(), object.values.len()) };
    }
    let audit = kernel.audit().clone();
    let handle = consumed.republish();
    let pointer_after = handle
        .allocation_identity()
        .map_err(|_| VectorMapError::RepresentationMismatch)?;
    Ok(VectorMapExecution {
        handle,
        owner_identity_before: pointer_before,
        owner_identity_after: pointer_after,
        reuse,
        audit,
        traversal_passes: 1,
    })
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
    let mut staged_structures = structures.clone();
    let mut staged_representations = representations.clone();
    let constructor = CollectionCarrierId::from_u32(0);
    let element = staged_structures
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::I64));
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
    if (
        element_layout.size,
        element_layout.alignment,
        element_layout.stride,
    ) != (VECTOR_I64_STRIDE, VECTOR_I64_ALIGNMENT, VECTOR_I64_STRIDE)
        || element_layout.components.len() != 1
        || element_layout.components[0].ty != LirType::I64
        || element_layout.components[0].offset != 0
    {
        return Err(VectorStatus::RepresentationMismatch);
    }
    let application = staged_structures.register_carrier_application(
        crate::structure_graph::MachineScalar::Pointer,
        constructor,
        smallvec![element],
    );
    let pointer = target
        .layout()
        .scalar(&LirType::EnvironmentRef)
        .map_err(|_| VectorStatus::TargetLayoutMismatch)?;
    let representation = staged_representations.entries.push(Representation {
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
        target: target.compact_fingerprint(),
        element_stride: VECTOR_I64_STRIDE,
        element_alignment: VECTOR_I64_ALIGNMENT,
        header_payload_layout_version: VECTOR_LAYOUT_VERSION,
        element_layout,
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
        let mut representations = RepresentationTable::bootstrap(target.layout()).unwrap();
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
        let (result, audit) = handle.get_into_audited(2, &mut output);
        assert_eq!(result, Err(VectorStatus::IndexOutOfBounds));
        assert_eq!(output, 44);
        assert_eq!(audit.bounds_comparisons, 1);
        assert_eq!(audit.bounds_failure_edges, 1);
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
        let mut representations = RepresentationTable::bootstrap(target.layout()).unwrap();
        let (mut identity, _, _) =
            register_vector_i64(&mut structures, &mut representations, &target).unwrap();
        // A value space the carrier does not support (formerly an F64
        // machine scalar, which is no longer a value space).
        identity.element = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::Bool));
        assert_eq!(
            validate_supported_vector_application(&structures, identity),
            Err(VectorStatus::RepresentationMismatch)
        );
    }

    fn map_fixture(
        values: &[i64],
        callable: VectorI64ElementCallable,
    ) -> (
        VectorArtifact,
        NativeVectorHandle,
        VectorMapLirPlan,
        Vec<i64>,
    ) {
        let target = SelectedTarget::bootstrap_host();
        let mut structures = StructureGraph::new();
        let mut representations = RepresentationTable::bootstrap(target.layout()).unwrap();
        let (identity, representation, _) =
            register_vector_i64(&mut structures, &mut representations, &target).unwrap();
        let entry_signature = CallableEntrySignatureId::from_u32(0);
        let mut evidence = EvidenceRegistry::new();
        let model = register_vector_functor_model(
            &mut evidence,
            &mut structures,
            identity,
            entry_signature,
        )
        .unwrap();
        let plan = lower_consumed_vector_i64_map(
            model,
            representation.clone(),
            callable,
            VectorI64CallableSummary::eligible(entry_signature),
        )
        .unwrap();
        let expected = interpret_vector_map_cat(values, callable);
        assert_eq!(interpret_vector_map_lir(values, &plan).unwrap(), expected);
        let artifact = VectorArtifact::new(target, representation);
        let (handle, _) = artifact.construct_i64(values, true).unwrap();
        (artifact, handle, plan, expected)
    }

    #[test]
    fn consumed_vector_map_runs_native_with_one_capability_and_no_per_element_bounds_check() {
        for callable in [
            VectorI64ElementCallable::WrappingAdd(1),
            VectorI64ElementCallable::WrappingMultiply(2),
        ] {
            let (artifact, handle, plan, expected) = map_fixture(&[1, 2, 3, 4], callable);
            let pointer = handle.allocation_identity().unwrap();
            let consumed = handle.consume().unwrap();
            let execution = execute_consumed_vector_i64_map_native(consumed, &plan).unwrap();
            assert_eq!(execution.handle.snapshot_i64().unwrap(), expected);
            assert_eq!(execution.owner_identity_before, pointer);
            assert_eq!(execution.owner_identity_after, pointer);
            assert_eq!(execution.audit.heap_allocations, 0);
            assert_eq!(execution.audit.retains, 0);
            assert_eq!(execution.audit.releases, 0);
            assert_eq!(execution.audit.loop_condition_checks, 1);
            assert_eq!(execution.audit.traversal_element_bounds_checks, 0);
            assert_eq!(execution.audit.loop_backedges, 1);
            assert_eq!(artifact.live_roots(), 1);
        }
    }

    #[test]
    fn empty_vector_map_preserves_owner_and_never_invokes_element_transform() {
        let (_, handle, plan, expected) =
            map_fixture(&[], VectorI64ElementCallable::WrappingAdd(1));
        let pointer = handle.allocation_identity().unwrap();
        let execution =
            execute_consumed_vector_i64_map_native(handle.consume().unwrap(), &plan).unwrap();
        assert_eq!(execution.handle.snapshot_i64().unwrap(), expected);
        assert_eq!(execution.owner_identity_after, pointer);
    }

    #[test]
    fn callable_and_linear_capability_validation_fail_closed() {
        let target = SelectedTarget::bootstrap_host();
        let mut structures = StructureGraph::new();
        let mut representations = RepresentationTable::bootstrap(target.layout()).unwrap();
        let (identity, representation, _) =
            register_vector_i64(&mut structures, &mut representations, &target).unwrap();
        let mut evidence = EvidenceRegistry::new();
        let entry_signature = CallableEntrySignatureId::from_u32(0);
        let model = register_vector_functor_model(
            &mut evidence,
            &mut structures,
            identity,
            entry_signature,
        )
        .unwrap();
        let mut summary = VectorI64CallableSummary::eligible(entry_signature);
        summary.managed_capture = true;
        assert_eq!(
            lower_consumed_vector_i64_map(
                model,
                representation.clone(),
                VectorI64ElementCallable::WrappingAdd(1),
                summary,
            ),
            Err(VectorMapError::IneligibleCallable)
        );
        let mut plan = lower_consumed_vector_i64_map(
            model,
            representation,
            VectorI64ElementCallable::WrappingAdd(1),
            VectorI64CallableSummary::eligible(entry_signature),
        )
        .unwrap();
        plan.instructions[5] = VectorMapLirInstruction::LoopBackedge {
            capability: UniqueVectorTraversalId(99),
        };
        assert_eq!(
            validate_vector_map_lir(&plan),
            Err(VectorMapError::CapabilityDrift)
        );
    }
}
