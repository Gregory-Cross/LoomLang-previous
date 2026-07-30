//! Stable ownership plans for one fixed direct `Vector<A>` element.
//!
//! This module stops at semantic planning. It emits no RC instruction, vector
//! store, drop loop, or native code. Existing provenance and heap-prefix
//! authorities are borrowed for validation rather than duplicated here.

use crate::compiler::heap_traversal::{
    HeapTraversalDestinationState, InitializedPrefixId, RawTraversalDestinationId,
};
use crate::compiler::optimizer_fingerprint::{StableCandidateFingerprint, StableHashWriter};
use crate::compiler::vector_element_layout::{
    CheckedVectorAllocation, StableVectorElementLayoutFingerprint, VectorElementLayout,
    VectorElementLayoutError, VectorElementOwnershipProfile, checked_vector_element_address,
    lir_type_tag,
};
use crate::lir::ids::{OwnershipAtomId, ValueBundleId};
use crate::lir::module::{OwnershipClass, RepresentationTable};
use crate::lir::provenance::{
    CleanupAction, OwnershipAtomState, OwnershipFrame, OwnershipProvenance,
};
use crate::lir::types::LirType;
use std::collections::HashMap;
use std::sync::Arc;

pub const VECTOR_ELEMENT_OWNERSHIP_PLAN_SCHEMA_VERSION: u32 = 1;
pub const VECTOR_ELEMENT_DROP_GLUE_SCHEMA_VERSION: u32 = 1;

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
        let fingerprint = plan.stable_fingerprint;
        let plan = Arc::new(plan);
        self.published.insert(fingerprint, Arc::clone(&plan));
        Ok(plan)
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
    let drop_glue = fingerprint_drop_glue(layout.stable_fingerprint, &managed_components);
    let transfer_protocol = VectorElementTransferProtocol::AtomicInitializedPrefixV1;
    let canonical_encoding = encode_ownership_plan(
        layout.stable_fingerprint,
        &managed_components,
        drop_glue,
        transfer_protocol,
    );
    let stable_fingerprint = StableVectorElementOwnershipPlanFingerprint(fingerprint_bytes(
        "loom.vector.element-ownership-plan.v1",
        &canonical_encoding,
    ));
    Ok(VectorElementOwnershipPlan {
        element_layout_fingerprint: layout.stable_fingerprint,
        managed_components: managed_components.into_boxed_slice(),
        drop_glue,
        transfer_protocol,
        canonical_encoding,
        stable_fingerprint,
    })
}

fn fingerprint_drop_glue(
    layout: StableVectorElementLayoutFingerprint,
    managed_components: &[ManagedElementComponentPlan],
) -> VectorElementDropGlueIdentity {
    let mut bytes = Vec::new();
    push_u32(&mut bytes, VECTOR_ELEMENT_DROP_GLUE_SCHEMA_VERSION);
    push_fingerprint(&mut bytes, layout.0);
    push_u64(&mut bytes, managed_components.len() as u64);
    for component in managed_components {
        encode_managed_component(&mut bytes, component);
    }
    VectorElementDropGlueIdentity(fingerprint_bytes(
        "loom.vector.element-drop-glue.v1",
        &bytes,
    ))
}

fn encode_ownership_plan(
    layout: StableVectorElementLayoutFingerprint,
    managed_components: &[ManagedElementComponentPlan],
    drop_glue: VectorElementDropGlueIdentity,
    transfer: VectorElementTransferProtocol,
) -> Box<[u8]> {
    let mut bytes = Vec::new();
    push_u32(&mut bytes, VECTOR_ELEMENT_OWNERSHIP_PLAN_SCHEMA_VERSION);
    push_fingerprint(&mut bytes, layout.0);
    push_u64(&mut bytes, managed_components.len() as u64);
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

fn fingerprint_bytes(domain: &str, bytes: &[u8]) -> StableCandidateFingerprint {
    let mut writer = StableHashWriter::new(domain);
    writer.write_len(bytes.len());
    for byte in bytes {
        writer.write_u8(*byte);
    }
    writer.finish()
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
}

#[derive(Debug, PartialEq, Eq)]
pub struct CommitVectorElement {
    pub destination: RawTraversalDestinationId,
    pub index: u32,
    pub source_bundle: ValueBundleId,
    pub source_atoms: Box<[OwnershipAtomId]>,
    pub ownership_plan: StableVectorElementOwnershipPlanFingerprint,
    pub prior_initialized_prefix: InitializedPrefixId,
    pub published_initialized_prefix: InitializedPrefixId,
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
    Ok(PreparedVectorElementCommit {
        request,
        prior_prefix: InitializedPrefixId(prefix),
        published_prefix: InitializedPrefixId(published_prefix),
        ownership_plan: plan.stable_fingerprint,
    })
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
    use crate::lir::provenance::{OwnershipAtomSource, OwnershipFrame};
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
        let mut representations = RepresentationTable::bootstrap(&target.layout).unwrap();
        for ordinal in 0..unrelated {
            representations
                .push_callable(CallableEntrySignatureId::from_u32(ordinal), &target.layout)
                .unwrap();
        }
        let representation = representations
            .push_callable(
                CallableEntrySignatureId::from_u32(unrelated),
                &target.layout,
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
            fixture.target.layout.pointer_size
        );
        assert_eq!(
            environment.required_alignment,
            fixture.target.layout.pointer_alignment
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
        assert_eq!(loads[0].load_size, fixture.target.layout.pointer_size);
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
        bad_base.alignment = fixture.target.layout.pointer_alignment / 2;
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
    fn indirect_unsized_and_dynamic_managed_layouts_fail_closed() {
        let target = SelectedTarget::bootstrap_host();
        let mut structures = StructureGraph::new();
        let closure = structures.nodes.push(ConcreteStructure::Closure);
        let mut representations = RepresentationTable::bootstrap(&target.layout).unwrap();
        let callable = representations
            .push_callable(CallableEntrySignatureId::from_u32(0), &target.layout)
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
            &target.layout,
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
            &target.layout,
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
            .push_callable(CallableEntrySignatureId::from_u32(1), &target.layout)
            .unwrap();
        let two_managed = representations
            .push_aggregate(
                smallvec![LirType::EnvironmentRef, LirType::EnvironmentRef],
                &[callable, second_callable],
                OwnershipClass::Managed,
                &target.layout,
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
            Err(VectorElementLayoutError::ManagedComponentCountNotSupported)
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
            checked_vector_allocation(2, &fixture.layout, &fixture.target.layout).unwrap();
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
