//! V2.4B1 managed-source ownership through consumed vector map.
//!
//! This bounded checkpoint admits exactly one direct callable source ownership
//! profile. Native managed-map execution and managed-output factories remain
//! outside this module.

use crate::compiler::canonical_identity::{digest_canonical_bytes, encode_bytes};
use crate::compiler::optimizer_fingerprint::{StableCandidateFingerprint, StableHashWriter};
use crate::compiler::target_layout::SelectedTarget;
use crate::compiler::vector_element_layout::{
    AddressRange, PublishedVectorAllocationProof, StableVectorElementLayoutFingerprint,
    VectorElementLayout, VectorElementOwnershipProfile,
};
use crate::compiler::vector_element_ownership::{
    ManagedElementDropOperationIdentity, StableVectorElementOwnershipPlanFingerprint,
    VectorElementDropGlueIdentity, VectorElementOwnershipPlan,
};
use crate::compiler::vector_map_consumed::{
    CheckedVectorMapAllocation, StableVectorMapCarrierIdentity, TrivialVectorMapElementPlan,
    checked_destination_map_allocation, validate_disjoint_live_allocation_proofs,
};
use crate::lir::module::OwnershipClass;
use crate::lir::types::LirType;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

pub const MANAGED_CONSUMED_MAP_PLAN_VERSION: u32 = 1;
const MANAGED_CONSUMED_MAP_PLAN_IDENTITY_DOMAIN: &str = "loom.vector.managed-consumed-map-plan.v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableManagedConsumedMapPlanFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableManagedMapperIdentity(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ManagedMapLogicalAtomId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ManagedSourceMapper {
    CallableIdentity,
    CallableFunctionRefXor(u64),
    CallableToFunctionRefBits,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ManagedMapperOwnershipContract {
    MoveInputManagedComponentToOutput {
        source_path: Box<[u16]>,
        destination_path: Box<[u16]>,
        retain_count: u32,
        release_count: u32,
        output_managed_count: u32,
    },
    ConsumeInputManagedComponent {
        source_path: Box<[u16]>,
        release_operation: ManagedElementDropOperationIdentity,
        retain_count: u32,
        release_count: u32,
        output_managed_count: u32,
    },
}

impl ManagedMapperOwnershipContract {
    pub fn move_callable_environment() -> Self {
        Self::MoveInputManagedComponentToOutput {
            source_path: Box::new([1]),
            destination_path: Box::new([1]),
            retain_count: 0,
            release_count: 0,
            output_managed_count: 1,
        }
    }

    pub fn consume_callable_environment() -> Self {
        Self::ConsumeInputManagedComponent {
            source_path: Box::new([1]),
            release_operation: ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1,
            retain_count: 0,
            release_count: 1,
            output_managed_count: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManagedMapDestinationPlan {
    ManagedCallable {
        layout_fingerprint: StableVectorElementLayoutFingerprint,
        ownership_plan_fingerprint: StableVectorElementOwnershipPlanFingerprint,
        drop_glue: VectorElementDropGlueIdentity,
        element_stride: u32,
        element_alignment: u32,
        managed_component: crate::compiler::vector_element_ownership::ManagedElementComponentPlan,
    },
    TrivialI64 {
        element: TrivialVectorMapElementPlan,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedConsumedVectorMapPlan {
    pub source_vector_identity: StableVectorMapCarrierIdentity,
    pub destination_vector_identity: StableVectorMapCarrierIdentity,
    pub source_layout_fingerprint: StableVectorElementLayoutFingerprint,
    pub source_ownership_plan_fingerprint: StableVectorElementOwnershipPlanFingerprint,
    pub source_drop_glue: VectorElementDropGlueIdentity,
    pub source_managed_component:
        crate::compiler::vector_element_ownership::ManagedElementComponentPlan,
    pub source_stride: u32,
    pub source_alignment: u32,
    pub mapper: ManagedSourceMapper,
    pub mapper_identity: StableManagedMapperIdentity,
    pub ownership_contract: ManagedMapperOwnershipContract,
    pub destination: ManagedMapDestinationPlan,
    pub canonical_encoding: Box<[u8]>,
    pub stable_fingerprint: StableManagedConsumedMapPlanFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ManagedConsumedMapError {
    #[error("the managed map source profile is not the exact supported callable layout")]
    VectorMapUnsupportedManagedSourceProfile,
    #[error("the managed map destination profile is unsupported")]
    VectorMapUnsupportedManagedDestinationProfile,
    #[error("the mapper ownership contract does not match its source and destination")]
    VectorMapManagedOwnershipContractMismatch,
    #[error("the managed mapper signature does not match the selected destination")]
    ManagedMapperSignatureMismatch,
    #[error("the managed map plan digest names unequal canonical bytes")]
    StableManagedMapHashCollision,
    #[error("the managed map plan no longer matches its canonical stable identity")]
    CorruptStableManagedMapIdentity,
    #[error("the managed source is not uniquely Published")]
    ManagedSourceNotPublishedOrUnique,
    #[error("the managed source has a live interior borrow or active operation")]
    ManagedSourceAliasedOrActive,
    #[error("the managed source descriptor or ownership plan does not match")]
    ManagedSourcePlanMismatch,
    #[error("the managed source child ownership ledger is incomplete or inconsistent")]
    ManagedSourceChildLedgerMismatch,
    #[error("the managed source owner cleanup obligation is absent")]
    ManagedSourceOwnerCleanupMismatch,
    #[error("the managed map destination allocation failed its complete preflight")]
    ManagedDestinationAllocationRejected,
    #[error("the managed source and destination live allocations overlap")]
    ManagedMapAllocationOverlap,
    #[error("the prepared managed map token is stale")]
    StalePreparedManagedMap,
    #[error("the managed map element schedule violates its ownership contract")]
    InvalidManagedMapSchedule,
    #[error("the managed map prefix or ownership balance is invalid")]
    InvalidManagedMapOwnershipBalance,
    #[error("the managed map source may not be observed while mapping or after destruction")]
    ManagedSourceNotObservable,
    #[error("the managed map destination drop does not match the V2.3 drop identity")]
    ManagedDestinationDropMismatch,
    #[error("the managed map abort plan does not match the mapper ownership contract")]
    ManagedMapAbortPlanMismatch,
    #[error("managed map abort cleanup could not preflight its complete address domain")]
    ManagedMapAbortPreflightFailed,
    #[error("the prepared managed map abort token is stale")]
    StalePreparedManagedMapAbort,
    #[error("the injected managed map failure index is outside the closed prefix domain")]
    ManagedMapFailureIndexOutOfBounds,
    #[error("the managed source authority version has no representable successor")]
    ManagedAuthorityVersionExhausted,
}

#[derive(Default)]
pub struct ManagedConsumedMapPlanCache {
    plans: HashMap<StableManagedConsumedMapPlanFingerprint, Arc<ManagedConsumedVectorMapPlan>>,
}

impl ManagedConsumedMapPlanCache {
    pub fn intern(
        &mut self,
        plan: ManagedConsumedVectorMapPlan,
    ) -> Result<Arc<ManagedConsumedVectorMapPlan>, ManagedConsumedMapError> {
        if let Some(existing) = self.plans.get(&plan.stable_fingerprint) {
            if existing.canonical_encoding != plan.canonical_encoding {
                return Err(ManagedConsumedMapError::StableManagedMapHashCollision);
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
    fn force_insert(
        &mut self,
        fingerprint: StableManagedConsumedMapPlanFingerprint,
        canonical_encoding: &[u8],
    ) -> Result<(), ManagedConsumedMapError> {
        if let Some(existing) = self.plans.get(&fingerprint)
            && existing.canonical_encoding.as_ref() != canonical_encoding
        {
            return Err(ManagedConsumedMapError::StableManagedMapHashCollision);
        }
        Ok(())
    }
}

impl ManagedConsumedVectorMapPlan {
    pub fn canonical_encoding(&self) -> &[u8] {
        &self.canonical_encoding
    }

    pub fn stable_fingerprint(&self) -> StableManagedConsumedMapPlanFingerprint {
        self.stable_fingerprint
    }

    pub fn validate_stable_identity(&self) -> Result<(), ManagedConsumedMapError> {
        if digest_canonical_bytes(
            MANAGED_CONSUMED_MAP_PLAN_IDENTITY_DOMAIN,
            &self.canonical_encoding,
        ) != self.stable_fingerprint.0
        {
            return Err(ManagedConsumedMapError::CorruptStableManagedMapIdentity);
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn validate_integrity(
        &self,
        source_layout: &VectorElementLayout,
        source_ownership: &VectorElementOwnershipPlan,
        destination_layout: &VectorElementLayout,
        destination_ownership: Option<&VectorElementOwnershipPlan>,
        trivial_destination: Option<&TrivialVectorMapElementPlan>,
    ) -> Result<(), ManagedConsumedMapError> {
        self.validate_stable_identity()?;
        source_ownership
            .validate_stable_identity()
            .map_err(|_| ManagedConsumedMapError::CorruptStableManagedMapIdentity)?;
        if let Some(ownership) = destination_ownership {
            ownership
                .validate_stable_identity()
                .map_err(|_| ManagedConsumedMapError::CorruptStableManagedMapIdentity)?;
        }
        let rebuilt = derive_managed_consumed_map_plan(
            source_layout,
            source_ownership,
            destination_layout,
            destination_ownership,
            trivial_destination,
            self.mapper,
            self.ownership_contract.clone(),
        )?;
        if rebuilt.canonical_encoding != self.canonical_encoding
            || rebuilt.stable_fingerprint != self.stable_fingerprint
        {
            return Err(ManagedConsumedMapError::CorruptStableManagedMapIdentity);
        }
        Ok(())
    }
}

/// Implements `impl:COLL-VECTOR-MANAGED-CONSUMED-MAP-PLAN`.
/// Validates `impl:COLL-VECTOR-MANAGED-CONSUMED-MAP-PLAN-VALIDATOR`.
#[allow(clippy::too_many_arguments)]
pub fn derive_managed_consumed_map_plan(
    source_layout: &VectorElementLayout,
    source_ownership: &VectorElementOwnershipPlan,
    destination_layout: &VectorElementLayout,
    destination_ownership: Option<&VectorElementOwnershipPlan>,
    trivial_destination: Option<&TrivialVectorMapElementPlan>,
    mapper: ManagedSourceMapper,
    ownership_contract: ManagedMapperOwnershipContract,
) -> Result<ManagedConsumedVectorMapPlan, ManagedConsumedMapError> {
    source_layout
        .validate_stable_identity()
        .map_err(|_| ManagedConsumedMapError::VectorMapUnsupportedManagedSourceProfile)?;
    source_ownership
        .validate_stable_identity()
        .map_err(|_| ManagedConsumedMapError::VectorMapUnsupportedManagedSourceProfile)?;
    destination_layout
        .validate_stable_identity()
        .map_err(|_| ManagedConsumedMapError::VectorMapUnsupportedManagedDestinationProfile)?;
    if let Some(ownership) = destination_ownership {
        ownership
            .validate_stable_identity()
            .map_err(|_| ManagedConsumedMapError::VectorMapUnsupportedManagedDestinationProfile)?;
    }
    validate_callable_profile(source_layout, source_ownership)
        .map_err(|_| ManagedConsumedMapError::VectorMapUnsupportedManagedSourceProfile)?;
    let destination = match mapper {
        ManagedSourceMapper::CallableIdentity | ManagedSourceMapper::CallableFunctionRefXor(_) => {
            let ownership = destination_ownership
                .ok_or(ManagedConsumedMapError::VectorMapUnsupportedManagedDestinationProfile)?;
            validate_callable_profile(destination_layout, ownership).map_err(|_| {
                ManagedConsumedMapError::VectorMapUnsupportedManagedDestinationProfile
            })?;
            if trivial_destination.is_some() {
                return Err(ManagedConsumedMapError::ManagedMapperSignatureMismatch);
            }
            ManagedMapDestinationPlan::ManagedCallable {
                layout_fingerprint: destination_layout.stable_fingerprint,
                ownership_plan_fingerprint: ownership.stable_fingerprint,
                drop_glue: ownership.drop_glue,
                element_stride: destination_layout.stride,
                element_alignment: destination_layout.alignment,
                managed_component: ownership.managed_components[0].clone(),
            }
        }
        ManagedSourceMapper::CallableToFunctionRefBits => {
            let trivial = trivial_destination
                .ok_or(ManagedConsumedMapError::VectorMapUnsupportedManagedDestinationProfile)?;
            if destination_ownership.is_some()
                || trivial.layout_fingerprint != destination_layout.stable_fingerprint
                || trivial.components.len() != 1
                || trivial.components[0].machine_type != LirType::I64
            {
                return Err(ManagedConsumedMapError::ManagedMapperSignatureMismatch);
            }
            ManagedMapDestinationPlan::TrivialI64 {
                element: trivial.clone(),
            }
        }
    };
    validate_ownership_contract(
        &ownership_contract,
        source_ownership,
        destination_ownership,
        &destination,
    )?;
    let source_vector_identity = vector_identity(source_layout.stable_fingerprint);
    let destination_vector_identity = vector_identity(destination_layout.stable_fingerprint);
    let mapper_identity = mapper_identity(mapper);
    let canonical_encoding = encode_plan(
        source_layout,
        source_ownership,
        destination_layout,
        destination_ownership,
        trivial_destination,
        mapper,
        mapper_identity,
        &ownership_contract,
    );
    let stable_fingerprint = StableManagedConsumedMapPlanFingerprint(digest_canonical_bytes(
        MANAGED_CONSUMED_MAP_PLAN_IDENTITY_DOMAIN,
        &canonical_encoding,
    ));
    Ok(ManagedConsumedVectorMapPlan {
        source_vector_identity,
        destination_vector_identity,
        source_layout_fingerprint: source_layout.stable_fingerprint,
        source_ownership_plan_fingerprint: source_ownership.stable_fingerprint,
        source_drop_glue: source_ownership.drop_glue,
        source_managed_component: source_ownership.managed_components[0].clone(),
        source_stride: source_layout.stride,
        source_alignment: source_layout.alignment,
        mapper,
        mapper_identity,
        ownership_contract,
        destination,
        canonical_encoding,
        stable_fingerprint,
    })
}

fn validate_callable_profile(
    layout: &VectorElementLayout,
    ownership: &VectorElementOwnershipPlan,
) -> Result<(), ()> {
    if layout.ownership
        != (VectorElementOwnershipProfile::ManagedDirect {
            managed_component_count: 1,
        })
        || ownership.element_layout_fingerprint != layout.stable_fingerprint
        || ownership.managed_components.len() != 1
        || ownership.managed_components[0].semantic_path.as_ref() != [1]
        || ownership.managed_components[0].machine_type != LirType::EnvironmentRef
        || ownership.managed_components[0].ownership_class != OwnershipClass::Managed
        || ownership.managed_components[0].drop_operation
            != ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1
        || layout.components.len() != 2
        || !layout.components.iter().any(|component| {
            component.path.as_slice() == [0] && component.ty == LirType::FunctionRef
        })
        || !layout.components.iter().any(|component| {
            component.path.as_slice() == [1] && component.ty == LirType::EnvironmentRef
        })
    {
        return Err(());
    }
    Ok(())
}

fn validate_ownership_contract(
    contract: &ManagedMapperOwnershipContract,
    source: &VectorElementOwnershipPlan,
    destination: Option<&VectorElementOwnershipPlan>,
    destination_plan: &ManagedMapDestinationPlan,
) -> Result<(), ManagedConsumedMapError> {
    let source_path = &source.managed_components[0].semantic_path;
    match (contract, destination_plan) {
        (
            ManagedMapperOwnershipContract::MoveInputManagedComponentToOutput {
                source_path: actual_source,
                destination_path,
                retain_count,
                release_count,
                output_managed_count,
            },
            ManagedMapDestinationPlan::ManagedCallable { .. },
        ) if actual_source == source_path
            && destination.is_some_and(|plan| {
                plan.managed_components.len() == 1
                    && plan.managed_components[0].semantic_path == *destination_path
            })
            && *retain_count == 0
            && *release_count == 0
            && *output_managed_count == 1 =>
        {
            Ok(())
        }
        (
            ManagedMapperOwnershipContract::ConsumeInputManagedComponent {
                source_path: actual_source,
                release_operation,
                retain_count,
                release_count,
                output_managed_count,
            },
            ManagedMapDestinationPlan::TrivialI64 { .. },
        ) if actual_source == source_path
            && *release_operation == source.managed_components[0].drop_operation
            && *retain_count == 0
            && *release_count == 1
            && *output_managed_count == 0 =>
        {
            Ok(())
        }
        _ => Err(ManagedConsumedMapError::VectorMapManagedOwnershipContractMismatch),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManagedMapSourceState {
    Published,
    Mapping,
    Destroyed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManagedMapChildState {
    SourceOwned,
    MovedToDestination {
        destination_atom: ManagedMapLogicalAtomId,
    },
    Released,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedMapSourceChild {
    pub atom: ManagedMapLogicalAtomId,
    pub function_ref_bits: u64,
    pub environment_ref_bits: u64,
    pub cleanup_active: bool,
    pub state: ManagedMapChildState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishedManagedMapSource {
    pub vector_identity: StableVectorMapCarrierIdentity,
    pub layout_fingerprint: StableVectorElementLayoutFingerprint,
    pub ownership_plan_fingerprint: StableVectorElementOwnershipPlanFingerprint,
    pub allocation: PublishedVectorAllocationProof,
    pub children: Box<[ManagedMapSourceChild]>,
    pub owner_cleanup_active: bool,
    pub unique_owner: bool,
    pub active_interior_borrows: u32,
    pub active_operations: u32,
    pub state: ManagedMapSourceState,
    pub version: u64,
}

impl PublishedManagedMapSource {
    pub fn observe(&self) -> Result<(), ManagedConsumedMapError> {
        if self.state == ManagedMapSourceState::Published {
            Ok(())
        } else {
            Err(ManagedConsumedMapError::ManagedSourceNotObservable)
        }
    }

    fn snapshot(&self) -> ManagedMapSourceAuthoritySnapshot {
        ManagedMapSourceAuthoritySnapshot {
            vector_identity: self.vector_identity,
            layout_fingerprint: self.layout_fingerprint,
            ownership_plan_fingerprint: self.ownership_plan_fingerprint,
            allocation: self.allocation.clone(),
            children: self.children.clone(),
            owner_cleanup_active: self.owner_cleanup_active,
            unique_owner: self.unique_owner,
            active_interior_borrows: self.active_interior_borrows,
            active_operations: self.active_operations,
            state: self.state,
            version: self.version,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ManagedMapSourceAuthoritySnapshot {
    vector_identity: StableVectorMapCarrierIdentity,
    layout_fingerprint: StableVectorElementLayoutFingerprint,
    ownership_plan_fingerprint: StableVectorElementOwnershipPlanFingerprint,
    allocation: PublishedVectorAllocationProof,
    children: Box<[ManagedMapSourceChild]>,
    owner_cleanup_active: bool,
    unique_owner: bool,
    active_interior_borrows: u32,
    active_operations: u32,
    state: ManagedMapSourceState,
    version: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedDestinationChild {
    pub atom: ManagedMapLogicalAtomId,
    pub lineage_source_atom: ManagedMapLogicalAtomId,
    pub function_ref_bits: u64,
    pub environment_ref_bits: u64,
    pub cleanup_active: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManagedMapDestinationValues {
    Managed(Box<[ManagedDestinationChild]>),
    Trivial(Box<[i64]>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishedManagedMapDestination {
    pub vector_identity: StableVectorMapCarrierIdentity,
    pub layout_fingerprint: StableVectorElementLayoutFingerprint,
    pub ownership_plan_fingerprint: Option<StableVectorElementOwnershipPlanFingerprint>,
    pub drop_glue: Option<VectorElementDropGlueIdentity>,
    pub allocation: PublishedVectorAllocationProof,
    pub values: ManagedMapDestinationValues,
    pub published: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManagedMapOwnershipEvent {
    DestinationAllocated,
    SourceComponentsLoaded {
        index: u32,
        function_ref_bits: u64,
        environment_ref_bits: u64,
    },
    SourceElementOwnershipMovedToMapper {
        index: u32,
        source_atom: ManagedMapLogicalAtomId,
    },
    MapperEvaluated {
        index: u32,
    },
    SourceElementOwnershipConsumed {
        index: u32,
        source_atom: ManagedMapLogicalAtomId,
    },
    SourceElementEnvironmentReleased {
        index: u32,
        source_atom: ManagedMapLogicalAtomId,
        operation: ManagedElementDropOperationIdentity,
    },
    DestinationElementOwnershipPublished {
        index: u32,
        source_atom: ManagedMapLogicalAtomId,
        destination_atom: ManagedMapLogicalAtomId,
    },
    DestinationTrivialElementPublished {
        index: u32,
    },
    DualPrefixAdvanced {
        source_consumed_prefix: u32,
        destination_initialized_prefix: u32,
    },
    SourceAllocationFreed,
    DestinationPublished,
    DestinationEnvironmentReleased {
        index: u32,
        atom: ManagedMapLogicalAtomId,
        operation: ManagedElementDropOperationIdentity,
    },
    MapAbortStarted {
        prefix: u32,
    },
    DestinationPrefixReleased {
        index: u32,
        atom: ManagedMapLogicalAtomId,
    },
    SourceSuffixReleased {
        index: u32,
        atom: ManagedMapLogicalAtomId,
    },
    DestinationAllocationFreed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LegalManagedMapInstruction {
    LoadFunctionRef { index: u32 },
    LoadEnvironmentRef { index: u32 },
    MoveSourceChildToMapper { index: u32 },
    EvaluateMapper { index: u32 },
    ValidateOwnershipResult { index: u32 },
    StoreFunctionRef { index: u32 },
    StoreEnvironmentRef { index: u32 },
    StoreTrivialI64 { index: u32 },
    ReleaseSourceEnvironment { index: u32 },
    PublishElementCommit { index: u32 },
    FreeSourceAllocation,
    PublishDestination,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegalizedManagedConsumedMap {
    pub plan: StableManagedConsumedMapPlanFingerprint,
    pub length: u32,
    pub instructions: Box<[LegalManagedMapInstruction]>,
}

pub fn legalize_managed_consumed_map(
    plan: &ManagedConsumedVectorMapPlan,
    length: u32,
) -> LegalizedManagedConsumedMap {
    let mut instructions = Vec::new();
    for index in 0..length {
        instructions.extend([
            LegalManagedMapInstruction::LoadFunctionRef { index },
            LegalManagedMapInstruction::LoadEnvironmentRef { index },
            LegalManagedMapInstruction::MoveSourceChildToMapper { index },
            LegalManagedMapInstruction::EvaluateMapper { index },
            LegalManagedMapInstruction::ValidateOwnershipResult { index },
        ]);
        match &plan.destination {
            ManagedMapDestinationPlan::ManagedCallable { .. } => {
                instructions.push(LegalManagedMapInstruction::StoreFunctionRef { index });
                instructions.push(LegalManagedMapInstruction::StoreEnvironmentRef { index });
            }
            ManagedMapDestinationPlan::TrivialI64 { .. } => {
                instructions.push(LegalManagedMapInstruction::StoreTrivialI64 { index });
                instructions.push(LegalManagedMapInstruction::ReleaseSourceEnvironment { index });
            }
        }
        instructions.push(LegalManagedMapInstruction::PublishElementCommit { index });
    }
    instructions.push(LegalManagedMapInstruction::FreeSourceAllocation);
    instructions.push(LegalManagedMapInstruction::PublishDestination);
    LegalizedManagedConsumedMap {
        plan: plan.stable_fingerprint,
        length,
        instructions: instructions.into_boxed_slice(),
    }
}

pub fn validate_legalized_managed_consumed_map(
    plan: &ManagedConsumedVectorMapPlan,
    legalized: &LegalizedManagedConsumedMap,
) -> Result<(), ManagedConsumedMapError> {
    if legalized.plan != plan.stable_fingerprint
        || legalized.instructions
            != legalize_managed_consumed_map(plan, legalized.length).instructions
        || legalized.instructions.iter().any(|instruction| {
            matches!(
                instruction,
                LegalManagedMapInstruction::ReleaseSourceEnvironment { .. }
            ) && matches!(
                plan.destination,
                ManagedMapDestinationPlan::ManagedCallable { .. }
            )
        })
    {
        return Err(ManagedConsumedMapError::InvalidManagedMapSchedule);
    }
    Ok(())
}

#[derive(Debug)]
pub struct PreparedManagedConsumedMap {
    plan: StableManagedConsumedMapPlanFingerprint,
    source_snapshot: ManagedMapSourceAuthoritySnapshot,
    source_successor_version: u64,
    destination_allocation_proof: PublishedVectorAllocationProof,
    destination_allocation: CheckedVectorMapAllocation,
    abort_domain: PreparedManagedMapAbortDomain,
}

#[derive(Debug)]
pub struct PreparedManagedMapElementCommit {
    plan: StableManagedConsumedMapPlanFingerprint,
    index: u32,
    source_atom: ManagedMapLogicalAtomId,
    expected_source_prefix: u32,
    expected_destination_prefix: u32,
}

/// Preparation is the final recoverable element gate and performs no load,
/// mapper execution, RC action, ownership transition, store, or prefix change.
pub fn prepare_managed_map_element_commit(
    source: &PublishedManagedMapSource,
    plan: &ManagedConsumedVectorMapPlan,
    index: u32,
    source_consumed_prefix: u32,
    destination_initialized_prefix: u32,
) -> Result<PreparedManagedMapElementCommit, ManagedConsumedMapError> {
    if source.state != ManagedMapSourceState::Mapping
        || source_consumed_prefix != index
        || destination_initialized_prefix != index
        || source_consumed_prefix != destination_initialized_prefix
    {
        return Err(ManagedConsumedMapError::InvalidManagedMapOwnershipBalance);
    }
    let child = source
        .children
        .get(index as usize)
        .ok_or(ManagedConsumedMapError::ManagedSourceChildLedgerMismatch)?;
    if child.state != ManagedMapChildState::SourceOwned || !child.cleanup_active {
        return Err(ManagedConsumedMapError::ManagedSourceChildLedgerMismatch);
    }
    let contract_is_exact = match (&plan.ownership_contract, &plan.destination) {
        (
            ManagedMapperOwnershipContract::MoveInputManagedComponentToOutput {
                source_path,
                destination_path,
                retain_count,
                release_count,
                output_managed_count,
            },
            ManagedMapDestinationPlan::ManagedCallable { .. },
        ) => {
            source_path.as_ref() == [1]
                && destination_path.as_ref() == [1]
                && *retain_count == 0
                && *release_count == 0
                && *output_managed_count == 1
        }
        (
            ManagedMapperOwnershipContract::ConsumeInputManagedComponent {
                source_path,
                release_operation,
                retain_count,
                release_count,
                output_managed_count,
            },
            ManagedMapDestinationPlan::TrivialI64 { .. },
        ) => {
            source_path.as_ref() == [1]
                && *release_operation
                    == ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1
                && *retain_count == 0
                && *release_count == 1
                && *output_managed_count == 0
        }
        _ => false,
    };
    if !contract_is_exact {
        return Err(ManagedConsumedMapError::VectorMapManagedOwnershipContractMismatch);
    }
    Ok(PreparedManagedMapElementCommit {
        plan: plan.stable_fingerprint,
        index,
        source_atom: child.atom,
        expected_source_prefix: source_consumed_prefix,
        expected_destination_prefix: destination_initialized_prefix,
    })
}

/// Implements `impl:COLL-VECTOR-MANAGED-CONSUMED-MAP-PREFLIGHT`.
/// Validates `impl:COLL-VECTOR-MANAGED-CONSUMED-MAP-PREFLIGHT-VALIDATOR`.
pub fn prepare_managed_consumed_map(
    source: &PublishedManagedMapSource,
    plan: &ManagedConsumedVectorMapPlan,
    target: &SelectedTarget,
    destination_base: u64,
    allocator_limit: u64,
) -> Result<PreparedManagedConsumedMap, ManagedConsumedMapError> {
    if source.state != ManagedMapSourceState::Published || !source.unique_owner {
        return Err(ManagedConsumedMapError::ManagedSourceNotPublishedOrUnique);
    }
    if source.active_interior_borrows != 0 || source.active_operations != 0 {
        return Err(ManagedConsumedMapError::ManagedSourceAliasedOrActive);
    }
    if source.vector_identity != plan.source_vector_identity
        || source.layout_fingerprint != plan.source_layout_fingerprint
        || source.ownership_plan_fingerprint != plan.source_ownership_plan_fingerprint
    {
        return Err(ManagedConsumedMapError::ManagedSourcePlanMismatch);
    }
    if !source.owner_cleanup_active {
        return Err(ManagedConsumedMapError::ManagedSourceOwnerCleanupMismatch);
    }
    let source_successor_version = source
        .version
        .checked_add(1)
        .ok_or(ManagedConsumedMapError::ManagedAuthorityVersionExhausted)?;
    // A valid allocation proof also fixes the complete child census. A short
    // public ledger must not define a smaller destination or abort domain.
    let source_length = u64::try_from(source.children.len())
        .map_err(|_| ManagedConsumedMapError::ManagedSourceChildLedgerMismatch)?;
    if source_length != source.allocation.length() {
        return Err(ManagedConsumedMapError::ManagedSourceChildLedgerMismatch);
    }
    let mut atoms = BTreeSet::new();
    if source.children.iter().any(|child| {
        !child.cleanup_active
            || child.state != ManagedMapChildState::SourceOwned
            || !atoms.insert(child.atom)
    }) {
        return Err(ManagedConsumedMapError::ManagedSourceChildLedgerMismatch);
    }
    let destination_element = match &plan.destination {
        ManagedMapDestinationPlan::ManagedCallable {
            layout_fingerprint,
            element_stride,
            element_alignment,
            ..
        } => synthetic_destination_element(
            *layout_fingerprint,
            *element_stride,
            *element_alignment,
            LirType::EnvironmentRef,
        ),
        ManagedMapDestinationPlan::TrivialI64 { element } => element.clone(),
    };
    let destination_allocation = checked_destination_map_allocation(
        source_length,
        &destination_element,
        target.layout(),
        allocator_limit,
        u32::MAX.into(),
    )
    .map_err(|_| ManagedConsumedMapError::ManagedDestinationAllocationRejected)?;
    let destination_allocation_proof = PublishedVectorAllocationProof::new(
        destination_base,
        source_length,
        destination_element.element_size,
        destination_element.element_stride,
        destination_element.element_alignment,
        target,
        allocator_limit,
    )
    .map_err(|_| ManagedConsumedMapError::ManagedDestinationAllocationRejected)?;
    source
        .allocation
        .validate_integrity(target)
        .map_err(|_| ManagedConsumedMapError::ManagedSourcePlanMismatch)?;
    validate_disjoint_live_allocation_proofs(
        &source.allocation,
        &destination_allocation_proof,
        target,
    )
    .map_err(|_| ManagedConsumedMapError::ManagedMapAllocationOverlap)?;
    let abort_plan = derive_managed_map_abort_plan(plan)?;
    let abort_domain = prepare_complete_managed_map_abort_domain(
        plan,
        &abort_plan,
        source,
        &destination_allocation_proof,
        target,
    )?;
    Ok(PreparedManagedConsumedMap {
        plan: plan.stable_fingerprint,
        source_snapshot: source.snapshot(),
        source_successor_version,
        destination_allocation_proof,
        destination_allocation,
        abort_domain,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedMapExecution {
    pub destination: PublishedManagedMapDestination,
    pub events: Box<[ManagedMapOwnershipEvent]>,
    pub retains: u32,
    pub releases: u32,
    pub source_consumed_prefix: u32,
    pub destination_initialized_prefix: u32,
}

#[derive(Debug)]
struct PreparedManagedMapSuccess {
    source_successor_version: u64,
    destination: PublishedManagedMapDestination,
    child_states: Box<[ManagedMapChildState]>,
    events: Box<[ManagedMapOwnershipEvent]>,
    releases: u32,
    length: u32,
}

fn prepare_managed_map_success(
    prepared: PreparedManagedConsumedMap,
    source: &PublishedManagedMapSource,
    plan: &ManagedConsumedVectorMapPlan,
    legalized: &LegalizedManagedConsumedMap,
) -> Result<PreparedManagedMapSuccess, ManagedConsumedMapError> {
    if prepared.plan != plan.stable_fingerprint
        || prepared.source_snapshot != source.snapshot()
        || source.state != ManagedMapSourceState::Published
        || legalized.length as usize != source.children.len()
    {
        return Err(ManagedConsumedMapError::StalePreparedManagedMap);
    }
    validate_legalized_managed_consumed_map(plan, legalized)?;
    let _proved_allocation = prepared.destination_allocation;
    let mut validation_source = source.clone();
    validation_source.state = ManagedMapSourceState::Mapping;
    let mut events = vec![ManagedMapOwnershipEvent::DestinationAllocated];
    let mut managed_output = Vec::with_capacity(source.children.len());
    let mut trivial_output = Vec::with_capacity(source.children.len());
    let mut child_states = Vec::with_capacity(source.children.len());
    let mut destination_atoms = BTreeSet::new();
    let mut releases = 0_u32;
    for (index, child) in source.children.iter().enumerate() {
        let index = u32::try_from(index)
            .map_err(|_| ManagedConsumedMapError::InvalidManagedMapOwnershipBalance)?;
        let element_commit =
            prepare_managed_map_element_commit(&validation_source, plan, index, index, index)?;
        if element_commit.plan != plan.stable_fingerprint
            || element_commit.index != index
            || element_commit.expected_source_prefix != index
            || element_commit.expected_destination_prefix != index
            || element_commit.source_atom != child.atom
        {
            return Err(ManagedConsumedMapError::StalePreparedManagedMap);
        }
        events.push(ManagedMapOwnershipEvent::SourceComponentsLoaded {
            index,
            function_ref_bits: child.function_ref_bits,
            environment_ref_bits: child.environment_ref_bits,
        });
        events.push(
            ManagedMapOwnershipEvent::SourceElementOwnershipMovedToMapper {
                index,
                source_atom: child.atom,
            },
        );
        events.push(ManagedMapOwnershipEvent::MapperEvaluated { index });
        match (&plan.ownership_contract, &plan.destination) {
            (
                ManagedMapperOwnershipContract::MoveInputManagedComponentToOutput { .. },
                ManagedMapDestinationPlan::ManagedCallable { .. },
            ) => {
                let destination_atom = destination_atom(child.atom);
                if !destination_atoms.insert(destination_atom) {
                    return Err(ManagedConsumedMapError::InvalidManagedMapOwnershipBalance);
                }
                let function_ref_bits = match plan.mapper {
                    ManagedSourceMapper::CallableIdentity => child.function_ref_bits,
                    ManagedSourceMapper::CallableFunctionRefXor(mask) => {
                        child.function_ref_bits ^ mask
                    }
                    ManagedSourceMapper::CallableToFunctionRefBits => {
                        return Err(ManagedConsumedMapError::ManagedMapperSignatureMismatch);
                    }
                };
                child_states.push(ManagedMapChildState::MovedToDestination { destination_atom });
                managed_output.push(ManagedDestinationChild {
                    atom: destination_atom,
                    lineage_source_atom: child.atom,
                    function_ref_bits,
                    environment_ref_bits: child.environment_ref_bits,
                    cleanup_active: true,
                });
                events.push(ManagedMapOwnershipEvent::SourceElementOwnershipConsumed {
                    index,
                    source_atom: child.atom,
                });
                events.push(
                    ManagedMapOwnershipEvent::DestinationElementOwnershipPublished {
                        index,
                        source_atom: child.atom,
                        destination_atom,
                    },
                );
            }
            (
                ManagedMapperOwnershipContract::ConsumeInputManagedComponent {
                    release_operation,
                    ..
                },
                ManagedMapDestinationPlan::TrivialI64 { .. },
            ) => {
                if plan.mapper != ManagedSourceMapper::CallableToFunctionRefBits {
                    return Err(ManagedConsumedMapError::ManagedMapperSignatureMismatch);
                }
                trivial_output.push(child.function_ref_bits as i64);
                child_states.push(ManagedMapChildState::Released);
                releases = releases
                    .checked_add(1)
                    .ok_or(ManagedConsumedMapError::InvalidManagedMapOwnershipBalance)?;
                events.push(ManagedMapOwnershipEvent::SourceElementOwnershipConsumed {
                    index,
                    source_atom: child.atom,
                });
                events.push(ManagedMapOwnershipEvent::SourceElementEnvironmentReleased {
                    index,
                    source_atom: child.atom,
                    operation: *release_operation,
                });
                events.push(ManagedMapOwnershipEvent::DestinationTrivialElementPublished { index });
            }
            _ => {
                return Err(ManagedConsumedMapError::VectorMapManagedOwnershipContractMismatch);
            }
        }
        let next = index
            .checked_add(1)
            .ok_or(ManagedConsumedMapError::InvalidManagedMapOwnershipBalance)?;
        events.push(ManagedMapOwnershipEvent::DualPrefixAdvanced {
            source_consumed_prefix: next,
            destination_initialized_prefix: next,
        });
    }
    let length = u32::try_from(source.children.len())
        .map_err(|_| ManagedConsumedMapError::InvalidManagedMapOwnershipBalance)?;
    if child_states.len() != source.children.len() {
        return Err(ManagedConsumedMapError::InvalidManagedMapOwnershipBalance);
    }
    events.push(ManagedMapOwnershipEvent::SourceAllocationFreed);
    events.push(ManagedMapOwnershipEvent::DestinationPublished);
    let (ownership_plan_fingerprint, drop_glue, values) = match &plan.destination {
        ManagedMapDestinationPlan::ManagedCallable {
            ownership_plan_fingerprint,
            drop_glue,
            ..
        } => (
            Some(*ownership_plan_fingerprint),
            Some(*drop_glue),
            ManagedMapDestinationValues::Managed(managed_output.into_boxed_slice()),
        ),
        ManagedMapDestinationPlan::TrivialI64 { .. } => (
            None,
            None,
            ManagedMapDestinationValues::Trivial(trivial_output.into_boxed_slice()),
        ),
    };
    Ok(PreparedManagedMapSuccess {
        source_successor_version: prepared.source_successor_version,
        destination: PublishedManagedMapDestination {
            vector_identity: plan.destination_vector_identity,
            layout_fingerprint: match &plan.destination {
                ManagedMapDestinationPlan::ManagedCallable {
                    layout_fingerprint, ..
                } => *layout_fingerprint,
                ManagedMapDestinationPlan::TrivialI64 { element } => element.layout_fingerprint,
            },
            ownership_plan_fingerprint,
            drop_glue,
            allocation: prepared.destination_allocation_proof,
            values,
            published: true,
        },
        child_states: child_states.into_boxed_slice(),
        events: events.into_boxed_slice(),
        releases,
        length,
    })
}

fn commit_managed_map_success(
    prepared: PreparedManagedMapSuccess,
    source: &mut PublishedManagedMapSource,
) -> ManagedMapExecution {
    source.state = ManagedMapSourceState::Mapping;
    for (child, state) in source.children.iter_mut().zip(prepared.child_states) {
        child.cleanup_active = false;
        child.state = state;
    }
    source.owner_cleanup_active = false;
    source.state = ManagedMapSourceState::Destroyed;
    source.version = prepared.source_successor_version;
    ManagedMapExecution {
        destination: prepared.destination,
        events: prepared.events,
        retains: 0,
        releases: prepared.releases,
        source_consumed_prefix: prepared.length,
        destination_initialized_prefix: prepared.length,
    }
}

/// Implements `impl:COLL-VECTOR-MANAGED-CONSUMED-MAP-EXECUTION`.
/// Validates `impl:COLL-VECTOR-MANAGED-CONSUMED-MAP-EXECUTION-VALIDATOR`.
pub fn execute_managed_consumed_map(
    prepared: PreparedManagedConsumedMap,
    source: &mut PublishedManagedMapSource,
    plan: &ManagedConsumedVectorMapPlan,
    legalized: &LegalizedManagedConsumedMap,
) -> Result<ManagedMapExecution, ManagedConsumedMapError> {
    let success = prepare_managed_map_success(prepared, source, plan, legalized)?;
    Ok(commit_managed_map_success(success, source))
}

/// Uses the V2.3 element drop identity carried by the managed destination plan.
pub fn drop_managed_map_destination(
    destination: &mut PublishedManagedMapDestination,
    plan: &ManagedConsumedVectorMapPlan,
) -> Result<Box<[ManagedMapOwnershipEvent]>, ManagedConsumedMapError> {
    let ManagedMapDestinationPlan::ManagedCallable {
        layout_fingerprint,
        ownership_plan_fingerprint,
        drop_glue,
        ..
    } = &plan.destination
    else {
        return drop_managed_map_destination_with_identity(
            destination,
            plan.destination_vector_identity,
            match &plan.destination {
                ManagedMapDestinationPlan::TrivialI64 { element } => element.layout_fingerprint,
                ManagedMapDestinationPlan::ManagedCallable { .. } => unreachable!(),
            },
            None,
            None,
        );
    };
    drop_managed_map_destination_with_identity(
        destination,
        plan.destination_vector_identity,
        *layout_fingerprint,
        Some(*ownership_plan_fingerprint),
        Some(*drop_glue),
    )
}

/// Shared V2.3C-compatible managed destination destruction. Callers provide
/// only stable descriptor identities; no map-specific ownership behavior is
/// admitted here.
pub fn drop_managed_map_destination_with_identity(
    destination: &mut PublishedManagedMapDestination,
    expected_vector_identity: StableVectorMapCarrierIdentity,
    expected_layout_fingerprint: StableVectorElementLayoutFingerprint,
    expected_ownership_plan_fingerprint: Option<StableVectorElementOwnershipPlanFingerprint>,
    expected_drop_glue: Option<VectorElementDropGlueIdentity>,
) -> Result<Box<[ManagedMapOwnershipEvent]>, ManagedConsumedMapError> {
    if !destination.published
        || destination.vector_identity != expected_vector_identity
        || destination.layout_fingerprint != expected_layout_fingerprint
    {
        return Err(ManagedConsumedMapError::ManagedDestinationDropMismatch);
    }
    let mut events = Vec::new();
    match &mut destination.values {
        ManagedMapDestinationValues::Managed(children)
            if destination.ownership_plan_fingerprint == expected_ownership_plan_fingerprint
                && destination.drop_glue == expected_drop_glue
                && expected_ownership_plan_fingerprint.is_some()
                && expected_drop_glue.is_some() =>
        {
            for (index, child) in children.iter_mut().enumerate() {
                if !child.cleanup_active {
                    return Err(ManagedConsumedMapError::ManagedDestinationDropMismatch);
                }
                child.cleanup_active = false;
                events.push(ManagedMapOwnershipEvent::DestinationEnvironmentReleased {
                    index: index as u32,
                    atom: child.atom,
                    operation: ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1,
                });
            }
        }
        ManagedMapDestinationValues::Trivial(_)
            if destination.ownership_plan_fingerprint.is_none()
                && destination.drop_glue.is_none()
                && expected_ownership_plan_fingerprint.is_none()
                && expected_drop_glue.is_none() => {}
        _ => return Err(ManagedConsumedMapError::ManagedDestinationDropMismatch),
    }
    destination.published = false;
    events.push(ManagedMapOwnershipEvent::DestinationAllocationFreed);
    Ok(events.into_boxed_slice())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedRangeDropPlan {
    pub layout_fingerprint: StableVectorElementLayoutFingerprint,
    pub element_stride: u32,
    pub component: crate::compiler::vector_element_ownership::ManagedElementComponentPlan,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManagedMapAbortPlan {
    MoveThrough {
        destination_prefix_drop: ManagedRangeDropPlan,
        source_suffix_drop: ManagedRangeDropPlan,
    },
    ConsumeToTrivial {
        source_suffix_drop: ManagedRangeDropPlan,
    },
}

/// Implements `impl:COLL-VECTOR-MANAGED-MAP-ABORT-PLAN`.
/// Validates `impl:COLL-VECTOR-MANAGED-MAP-ABORT-PLAN-VALIDATOR`.
pub fn derive_managed_map_abort_plan(
    plan: &ManagedConsumedVectorMapPlan,
) -> Result<ManagedMapAbortPlan, ManagedConsumedMapError> {
    let source_suffix_drop = ManagedRangeDropPlan {
        layout_fingerprint: plan.source_layout_fingerprint,
        element_stride: plan.source_stride,
        component: plan.source_managed_component.clone(),
    };
    let abort = match (&plan.ownership_contract, &plan.destination) {
        (
            ManagedMapperOwnershipContract::MoveInputManagedComponentToOutput { .. },
            ManagedMapDestinationPlan::ManagedCallable {
                layout_fingerprint,
                element_stride,
                managed_component,
                ..
            },
        ) => ManagedMapAbortPlan::MoveThrough {
            destination_prefix_drop: ManagedRangeDropPlan {
                layout_fingerprint: *layout_fingerprint,
                element_stride: *element_stride,
                component: managed_component.clone(),
            },
            source_suffix_drop,
        },
        (
            ManagedMapperOwnershipContract::ConsumeInputManagedComponent { .. },
            ManagedMapDestinationPlan::TrivialI64 { .. },
        ) => ManagedMapAbortPlan::ConsumeToTrivial { source_suffix_drop },
        _ => return Err(ManagedConsumedMapError::ManagedMapAbortPlanMismatch),
    };
    validate_managed_map_abort_plan(plan, &abort)?;
    Ok(abort)
}

pub fn validate_managed_map_abort_plan(
    plan: &ManagedConsumedVectorMapPlan,
    abort: &ManagedMapAbortPlan,
) -> Result<(), ManagedConsumedMapError> {
    let expected_source = ManagedRangeDropPlan {
        layout_fingerprint: plan.source_layout_fingerprint,
        element_stride: plan.source_stride,
        component: plan.source_managed_component.clone(),
    };
    let valid = match (abort, &plan.ownership_contract, &plan.destination) {
        (
            ManagedMapAbortPlan::MoveThrough {
                destination_prefix_drop,
                source_suffix_drop,
            },
            ManagedMapperOwnershipContract::MoveInputManagedComponentToOutput { .. },
            ManagedMapDestinationPlan::ManagedCallable {
                layout_fingerprint,
                element_stride,
                managed_component,
                ..
            },
        ) => {
            *source_suffix_drop == expected_source
                && destination_prefix_drop.layout_fingerprint == *layout_fingerprint
                && destination_prefix_drop.element_stride == *element_stride
                && destination_prefix_drop.component == *managed_component
        }
        (
            ManagedMapAbortPlan::ConsumeToTrivial { source_suffix_drop },
            ManagedMapperOwnershipContract::ConsumeInputManagedComponent { .. },
            ManagedMapDestinationPlan::TrivialI64 { .. },
        ) => *source_suffix_drop == expected_source,
        _ => false,
    };
    if !valid {
        return Err(ManagedConsumedMapError::ManagedMapAbortPlanMismatch);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManagedAbortReleaseDomain {
    DestinationPrefix,
    SourceSuffix,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedManagedAbortRelease {
    pub domain: ManagedAbortReleaseDomain,
    pub index: u32,
    pub atom: ManagedMapLogicalAtomId,
    pub address: u64,
    pub component_path: Box<[u16]>,
    pub machine_type: LirType,
    pub width: u32,
    pub alignment: u32,
    pub release_operation: ManagedElementDropOperationIdentity,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PreparedManagedMapAbortCleanup {
    plan: StableManagedConsumedMapPlanFingerprint,
    source_version: u64,
    source_successor_version: u64,
    prefix: u32,
    length: u32,
    domain: PreparedManagedMapAbortDomain,
    destination_range: AddressRange,
}

#[derive(Debug, PartialEq, Eq)]
struct PreparedManagedMapAbortDomain {
    releases: Box<[PreparedManagedAbortRelease]>,
    destination_count: u32,
    length: u32,
}

fn prepare_complete_managed_map_abort_domain(
    plan: &ManagedConsumedVectorMapPlan,
    abort: &ManagedMapAbortPlan,
    source: &PublishedManagedMapSource,
    destination_allocation: &PublishedVectorAllocationProof,
    target: &SelectedTarget,
) -> Result<PreparedManagedMapAbortDomain, ManagedConsumedMapError> {
    let length = u32::try_from(source.children.len())
        .map_err(|_| ManagedConsumedMapError::ManagedMapAbortPreflightFailed)?;
    // The public abort-preparation entry also reaches this helper directly.
    // Check its census before allocating or filling the release domain.
    if u64::from(length) != source.allocation.length() {
        return Err(ManagedConsumedMapError::ManagedSourceChildLedgerMismatch);
    }
    validate_managed_map_abort_plan(plan, abort)?;
    let destination_count = if matches!(abort, ManagedMapAbortPlan::MoveThrough { .. }) {
        length
    } else {
        0
    };
    let capacity = usize::try_from(length)
        .ok()
        .and_then(|length| length.checked_add(usize::try_from(destination_count).ok()?))
        .ok_or(ManagedConsumedMapError::ManagedMapAbortPreflightFailed)?;
    let mut releases = Vec::with_capacity(capacity);
    if let ManagedMapAbortPlan::MoveThrough {
        destination_prefix_drop,
        ..
    } = abort
    {
        for (index, child) in source.children.iter().enumerate() {
            releases.push(preflight_abort_release(
                ManagedAbortReleaseDomain::DestinationPrefix,
                u32::try_from(index)
                    .map_err(|_| ManagedConsumedMapError::ManagedMapAbortPreflightFailed)?,
                destination_atom(child.atom),
                destination_allocation,
                destination_prefix_drop,
                target,
            )?);
        }
    }
    let source_drop = match abort {
        ManagedMapAbortPlan::MoveThrough {
            source_suffix_drop, ..
        }
        | ManagedMapAbortPlan::ConsumeToTrivial { source_suffix_drop } => source_suffix_drop,
    };
    for (index, child) in source.children.iter().enumerate() {
        releases.push(preflight_abort_release(
            ManagedAbortReleaseDomain::SourceSuffix,
            u32::try_from(index)
                .map_err(|_| ManagedConsumedMapError::ManagedMapAbortPreflightFailed)?,
            child.atom,
            &source.allocation,
            source_drop,
            target,
        )?);
    }
    if releases.len() != capacity {
        return Err(ManagedConsumedMapError::ManagedMapAbortPreflightFailed);
    }
    Ok(PreparedManagedMapAbortDomain {
        releases: releases.into_boxed_slice(),
        destination_count,
        length,
    })
}

#[allow(clippy::too_many_arguments)]
fn instantiate_managed_map_abort_cleanup(
    plan: &ManagedConsumedVectorMapPlan,
    abort: &ManagedMapAbortPlan,
    source: &PublishedManagedMapSource,
    destination_managed_prefix: &[ManagedDestinationChild],
    prefix: u32,
    destination_allocation: &PublishedVectorAllocationProof,
    domain: PreparedManagedMapAbortDomain,
) -> Result<PreparedManagedMapAbortCleanup, ManagedConsumedMapError> {
    validate_managed_map_abort_plan(plan, abort)?;
    let length = u32::try_from(source.children.len())
        .map_err(|_| ManagedConsumedMapError::ManagedMapAbortPreflightFailed)?;
    if domain.length != length
        || source.state != ManagedMapSourceState::Mapping
        || prefix > length
        || source.children[..prefix as usize]
            .iter()
            .any(|child| child.cleanup_active || child.state == ManagedMapChildState::SourceOwned)
        || source.children[prefix as usize..]
            .iter()
            .any(|child| !child.cleanup_active || child.state != ManagedMapChildState::SourceOwned)
    {
        return Err(ManagedConsumedMapError::ManagedMapAbortPreflightFailed);
    }
    let expected_destination_count = if matches!(abort, ManagedMapAbortPlan::MoveThrough { .. }) {
        length
    } else {
        0
    };
    if domain.destination_count != expected_destination_count
        || destination_managed_prefix.len()
            != if expected_destination_count == 0 {
                0
            } else {
                prefix as usize
            }
        || destination_managed_prefix
            .iter()
            .enumerate()
            .any(|(index, child)| {
                !child.cleanup_active
                    || domain.releases.get(index).is_none_or(|release| {
                        release.domain != ManagedAbortReleaseDomain::DestinationPrefix
                            || release.index != index as u32
                            || release.atom != child.atom
                    })
            })
    {
        return Err(ManagedConsumedMapError::ManagedMapAbortPreflightFailed);
    }
    let source_start = domain.destination_count as usize + prefix as usize;
    if domain.releases.get(source_start..).is_none_or(|releases| {
        releases.iter().enumerate().any(|(offset, release)| {
            release.domain != ManagedAbortReleaseDomain::SourceSuffix
                || release.index != prefix + offset as u32
                || release.atom != source.children[release.index as usize].atom
        })
    }) {
        return Err(ManagedConsumedMapError::ManagedMapAbortPreflightFailed);
    }
    let source_successor_version = source
        .version
        .checked_add(1)
        .ok_or(ManagedConsumedMapError::ManagedAuthorityVersionExhausted)?;
    Ok(PreparedManagedMapAbortCleanup {
        plan: plan.stable_fingerprint,
        source_version: source.version,
        source_successor_version,
        prefix,
        length,
        domain,
        destination_range: destination_allocation.complete_allocation(),
    })
}

/// Implements `impl:COLL-VECTOR-MANAGED-MAP-ABORT-PREFLIGHT`.
/// Validates `impl:COLL-VECTOR-MANAGED-MAP-ABORT-PREFLIGHT-VALIDATOR`.
#[allow(clippy::too_many_arguments)]
pub fn prepare_managed_map_abort_cleanup(
    plan: &ManagedConsumedVectorMapPlan,
    abort: &ManagedMapAbortPlan,
    source: &PublishedManagedMapSource,
    destination_managed_prefix: &[ManagedDestinationChild],
    prefix: u32,
    destination_allocation: &PublishedVectorAllocationProof,
    target: &SelectedTarget,
) -> Result<PreparedManagedMapAbortCleanup, ManagedConsumedMapError> {
    let domain = prepare_complete_managed_map_abort_domain(
        plan,
        abort,
        source,
        destination_allocation,
        target,
    )?;
    instantiate_managed_map_abort_cleanup(
        plan,
        abort,
        source,
        destination_managed_prefix,
        prefix,
        destination_allocation,
        domain,
    )
}

fn preflight_abort_release(
    domain: ManagedAbortReleaseDomain,
    index: u32,
    atom: ManagedMapLogicalAtomId,
    allocation: &PublishedVectorAllocationProof,
    plan: &ManagedRangeDropPlan,
    target: &SelectedTarget,
) -> Result<PreparedManagedAbortRelease, ManagedConsumedMapError> {
    allocation
        .validate_integrity(target)
        .map_err(|_| ManagedConsumedMapError::ManagedMapAbortPreflightFailed)?;
    if allocation.element_stride() != plan.element_stride
        || plan.component.semantic_path.as_ref() != [1]
        || plan.component.machine_type != LirType::EnvironmentRef
        || plan.component.ownership_class != OwnershipClass::Managed
        || plan.component.component_size != target.layout().pointer_size
        || plan.component.required_alignment != target.layout().pointer_alignment
        || plan.component.drop_operation
            != ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1
    {
        return Err(ManagedConsumedMapError::ManagedMapAbortPreflightFailed);
    }
    let address = allocation
        .checked_component_address(
            u64::from(index),
            plan.component.physical_offset,
            plan.component.component_size,
            plan.component.required_alignment,
        )
        .map_err(|_| ManagedConsumedMapError::ManagedMapAbortPreflightFailed)?;
    Ok(PreparedManagedAbortRelease {
        domain,
        index,
        atom,
        address,
        component_path: plan.component.semantic_path.clone(),
        machine_type: plan.component.machine_type,
        width: plan.component.component_size,
        alignment: plan.component.required_alignment,
        release_operation: plan.component.drop_operation,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedMapAbortExecution {
    pub events: Box<[ManagedMapOwnershipEvent]>,
    pub committed_release_count: u32,
    pub abort_release_count: u32,
    pub destination_frees: u32,
    pub source_frees: u32,
    pub final_ownership_balance: i64,
}

/// Implements `impl:COLL-VECTOR-MANAGED-MAP-ABORT-CLEANUP`.
/// Validates `impl:COLL-VECTOR-MANAGED-MAP-ABORT-CLEANUP-VALIDATOR`.
pub fn execute_managed_map_abort_cleanup(
    prepared: PreparedManagedMapAbortCleanup,
    source: &mut PublishedManagedMapSource,
    plan: &ManagedConsumedVectorMapPlan,
    destination_managed_prefix: &mut [ManagedDestinationChild],
    committed_release_count: u32,
) -> Result<ManagedMapAbortExecution, ManagedConsumedMapError> {
    if prepared.plan != plan.stable_fingerprint
        || prepared.source_version != source.version
        || prepared.length as usize != source.children.len()
        || source.state != ManagedMapSourceState::Mapping
    {
        return Err(ManagedConsumedMapError::StalePreparedManagedMapAbort);
    }
    let abort = derive_managed_map_abort_plan(plan)?;
    let expected_destination_count = match abort {
        ManagedMapAbortPlan::MoveThrough { .. } => prepared.prefix as usize,
        ManagedMapAbortPlan::ConsumeToTrivial { .. } => 0,
    };
    let expected_committed_release_count = match abort {
        ManagedMapAbortPlan::MoveThrough { .. } => 0,
        ManagedMapAbortPlan::ConsumeToTrivial { .. } => prepared.prefix,
    };
    if destination_managed_prefix.len() != expected_destination_count
        || committed_release_count != expected_committed_release_count
    {
        return Err(ManagedConsumedMapError::StalePreparedManagedMapAbort);
    }
    let destination_prefix_len = if prepared.domain.destination_count == 0 {
        0
    } else {
        prepared.prefix as usize
    };
    let destination_releases = &prepared.domain.releases[..destination_prefix_len];
    let source_release_start =
        prepared.domain.destination_count as usize + prepared.prefix as usize;
    let source_releases = &prepared.domain.releases[source_release_start..];
    for release in destination_releases.iter().chain(source_releases.iter()) {
        match release.domain {
            ManagedAbortReleaseDomain::DestinationPrefix => {
                let child = destination_managed_prefix
                    .get(release.index as usize)
                    .ok_or(ManagedConsumedMapError::StalePreparedManagedMapAbort)?;
                if child.atom != release.atom || !child.cleanup_active {
                    return Err(ManagedConsumedMapError::StalePreparedManagedMapAbort);
                }
            }
            ManagedAbortReleaseDomain::SourceSuffix => {
                let child = source
                    .children
                    .get(release.index as usize)
                    .ok_or(ManagedConsumedMapError::StalePreparedManagedMapAbort)?;
                if child.atom != release.atom
                    || !child.cleanup_active
                    || child.state != ManagedMapChildState::SourceOwned
                {
                    return Err(ManagedConsumedMapError::StalePreparedManagedMapAbort);
                }
            }
        }
    }
    let abort_release_count = u32::try_from(destination_releases.len() + source_releases.len())
        .map_err(|_| ManagedConsumedMapError::InvalidManagedMapOwnershipBalance)?;
    let total = i64::from(prepared.length);
    let final_ownership_balance =
        total - i64::from(committed_release_count) - i64::from(abort_release_count);
    if final_ownership_balance != 0 {
        return Err(ManagedConsumedMapError::InvalidManagedMapOwnershipBalance);
    }
    let mut events = Vec::with_capacity(destination_releases.len() + source_releases.len() + 3);
    events.push(ManagedMapOwnershipEvent::MapAbortStarted {
        prefix: prepared.prefix,
    });
    for release in destination_releases.iter().chain(source_releases.iter()) {
        events.push(match release.domain {
            ManagedAbortReleaseDomain::DestinationPrefix => {
                ManagedMapOwnershipEvent::DestinationPrefixReleased {
                    index: release.index,
                    atom: release.atom,
                }
            }
            ManagedAbortReleaseDomain::SourceSuffix => {
                ManagedMapOwnershipEvent::SourceSuffixReleased {
                    index: release.index,
                    atom: release.atom,
                }
            }
        });
    }
    events.push(ManagedMapOwnershipEvent::DestinationAllocationFreed);
    events.push(ManagedMapOwnershipEvent::SourceAllocationFreed);
    let execution = ManagedMapAbortExecution {
        events: events.into_boxed_slice(),
        committed_release_count,
        abort_release_count,
        destination_frees: 1,
        source_frees: 1,
        final_ownership_balance,
    };
    Ok(commit_managed_map_abort(
        prepared,
        source,
        destination_managed_prefix,
        execution,
    ))
}

fn commit_managed_map_abort(
    prepared: PreparedManagedMapAbortCleanup,
    source: &mut PublishedManagedMapSource,
    destination_managed_prefix: &mut [ManagedDestinationChild],
    execution: ManagedMapAbortExecution,
) -> ManagedMapAbortExecution {
    // Every lookup, balance, version, and report allocation was validated before
    // this infallible mutation region. Exclusive mutable access prevents the
    // preflighted slices from changing while releases are committed.
    let destination_prefix_len = if prepared.domain.destination_count == 0 {
        0
    } else {
        prepared.prefix as usize
    };
    let destination_releases = &prepared.domain.releases[..destination_prefix_len];
    let source_release_start =
        prepared.domain.destination_count as usize + prepared.prefix as usize;
    let source_releases = &prepared.domain.releases[source_release_start..];
    for release in destination_releases.iter().chain(source_releases.iter()) {
        match release.domain {
            ManagedAbortReleaseDomain::DestinationPrefix => {
                let child = &mut destination_managed_prefix[release.index as usize];
                child.cleanup_active = false;
            }
            ManagedAbortReleaseDomain::SourceSuffix => {
                let child = &mut source.children[release.index as usize];
                child.cleanup_active = false;
                child.state = ManagedMapChildState::Released;
            }
        }
    }
    source.owner_cleanup_active = false;
    source.state = ManagedMapSourceState::Destroyed;
    source.version = prepared.source_successor_version;
    let _destroyed_destination = prepared.destination_range;
    execution
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedMapInjectedFailureResult {
    pub prefix: u32,
    pub committed_events: Box<[ManagedMapOwnershipEvent]>,
    pub abort: ManagedMapAbortExecution,
}

/// Executes exactly `failure_index` complete element commits and then takes
/// the internal abort path. Neither partial vector is returned.
pub fn execute_managed_map_with_preparation_failure(
    prepared: PreparedManagedConsumedMap,
    source: &mut PublishedManagedMapSource,
    plan: &ManagedConsumedVectorMapPlan,
    _target: &SelectedTarget,
    failure_index: u32,
) -> Result<ManagedMapInjectedFailureResult, ManagedConsumedMapError> {
    if prepared.plan != plan.stable_fingerprint
        || prepared.source_snapshot != source.snapshot()
        || failure_index as usize > source.children.len()
    {
        return Err(ManagedConsumedMapError::ManagedMapFailureIndexOutOfBounds);
    }
    source.state = ManagedMapSourceState::Mapping;
    let mut committed_events = vec![ManagedMapOwnershipEvent::DestinationAllocated];
    let mut destination_managed_prefix = Vec::new();
    let mut committed_release_count = 0_u32;
    for index in 0..failure_index {
        let token = prepare_managed_map_element_commit(source, plan, index, index, index)?;
        let child = &mut source.children[index as usize];
        if token.source_atom != child.atom {
            return Err(ManagedConsumedMapError::StalePreparedManagedMap);
        }
        committed_events.push(ManagedMapOwnershipEvent::SourceComponentsLoaded {
            index,
            function_ref_bits: child.function_ref_bits,
            environment_ref_bits: child.environment_ref_bits,
        });
        committed_events.push(
            ManagedMapOwnershipEvent::SourceElementOwnershipMovedToMapper {
                index,
                source_atom: child.atom,
            },
        );
        committed_events.push(ManagedMapOwnershipEvent::MapperEvaluated { index });
        match (&plan.ownership_contract, &plan.destination) {
            (
                ManagedMapperOwnershipContract::MoveInputManagedComponentToOutput { .. },
                ManagedMapDestinationPlan::ManagedCallable { .. },
            ) => {
                let destination_atom = destination_atom(child.atom);
                child.cleanup_active = false;
                child.state = ManagedMapChildState::MovedToDestination { destination_atom };
                destination_managed_prefix.push(ManagedDestinationChild {
                    atom: destination_atom,
                    lineage_source_atom: child.atom,
                    function_ref_bits: child.function_ref_bits,
                    environment_ref_bits: child.environment_ref_bits,
                    cleanup_active: true,
                });
                committed_events.push(ManagedMapOwnershipEvent::SourceElementOwnershipConsumed {
                    index,
                    source_atom: child.atom,
                });
                committed_events.push(
                    ManagedMapOwnershipEvent::DestinationElementOwnershipPublished {
                        index,
                        source_atom: child.atom,
                        destination_atom,
                    },
                );
            }
            (
                ManagedMapperOwnershipContract::ConsumeInputManagedComponent {
                    release_operation,
                    ..
                },
                ManagedMapDestinationPlan::TrivialI64 { .. },
            ) => {
                child.cleanup_active = false;
                child.state = ManagedMapChildState::Released;
                committed_release_count += 1;
                committed_events.push(ManagedMapOwnershipEvent::SourceElementOwnershipConsumed {
                    index,
                    source_atom: child.atom,
                });
                committed_events.push(ManagedMapOwnershipEvent::SourceElementEnvironmentReleased {
                    index,
                    source_atom: child.atom,
                    operation: *release_operation,
                });
                committed_events
                    .push(ManagedMapOwnershipEvent::DestinationTrivialElementPublished { index });
            }
            _ => return Err(ManagedConsumedMapError::VectorMapManagedOwnershipContractMismatch),
        }
        committed_events.push(ManagedMapOwnershipEvent::DualPrefixAdvanced {
            source_consumed_prefix: index + 1,
            destination_initialized_prefix: index + 1,
        });
    }
    let abort_plan = derive_managed_map_abort_plan(plan)?;
    let abort_token = instantiate_managed_map_abort_cleanup(
        plan,
        &abort_plan,
        source,
        &destination_managed_prefix,
        failure_index,
        &prepared.destination_allocation_proof,
        prepared.abort_domain,
    )?;
    let abort = execute_managed_map_abort_cleanup(
        abort_token,
        source,
        plan,
        &mut destination_managed_prefix,
        committed_release_count,
    )?;
    Ok(ManagedMapInjectedFailureResult {
        prefix: failure_index,
        committed_events: committed_events.into_boxed_slice(),
        abort,
    })
}

fn synthetic_destination_element(
    layout_fingerprint: StableVectorElementLayoutFingerprint,
    stride: u32,
    alignment: u32,
    machine_type: LirType,
) -> TrivialVectorMapElementPlan {
    TrivialVectorMapElementPlan {
        layout_fingerprint,
        local_representation: crate::compiler::lowering_plan::RepresentationId::from_u32(0),
        element_size: stride,
        element_stride: stride,
        element_alignment: alignment,
        components: Box::new([
            crate::compiler::vector_map_consumed::TrivialVectorMapComponentPlan {
                semantic_path: Box::new([1]),
                physical_offset: alignment,
                machine_type,
                component_size: alignment,
                required_alignment: alignment,
            },
        ]),
    }
}

fn destination_atom(source: ManagedMapLogicalAtomId) -> ManagedMapLogicalAtomId {
    ManagedMapLogicalAtomId(source.0 ^ 0xD357_1A7E_0000_0000)
}

fn vector_identity(layout: StableVectorElementLayoutFingerprint) -> StableVectorMapCarrierIdentity {
    let mut writer = StableHashWriter::new("loom.vector.managed-map-carrier.v1");
    layout.0.write_canonical(&mut writer);
    StableVectorMapCarrierIdentity(writer.finish())
}

fn mapper_identity(mapper: ManagedSourceMapper) -> StableManagedMapperIdentity {
    let mut writer = StableHashWriter::new("loom.vector.managed-map-mapper.v1");
    match mapper {
        ManagedSourceMapper::CallableIdentity => writer.write_u8(0),
        ManagedSourceMapper::CallableFunctionRefXor(mask) => {
            writer.write_u8(1);
            writer.write_u64(mask);
        }
        ManagedSourceMapper::CallableToFunctionRefBits => writer.write_u8(2),
    }
    StableManagedMapperIdentity(writer.finish())
}

#[allow(clippy::too_many_arguments)]
fn encode_plan(
    source_layout: &VectorElementLayout,
    source_ownership: &VectorElementOwnershipPlan,
    destination_layout: &VectorElementLayout,
    destination_ownership: Option<&VectorElementOwnershipPlan>,
    trivial_destination: Option<&TrivialVectorMapElementPlan>,
    mapper: ManagedSourceMapper,
    mapper_identity: StableManagedMapperIdentity,
    ownership_contract: &ManagedMapperOwnershipContract,
) -> Box<[u8]> {
    let mut bytes = Vec::new();
    push_u32(&mut bytes, MANAGED_CONSUMED_MAP_PLAN_VERSION);
    push_fingerprint(&mut bytes, source_layout.stable_fingerprint.0);
    encode_bytes(&mut bytes, &source_layout.canonical_encoding);
    push_fingerprint(&mut bytes, source_ownership.stable_fingerprint.0);
    encode_bytes(&mut bytes, &source_ownership.canonical_encoding);
    push_fingerprint(&mut bytes, source_ownership.drop_glue.0);
    push_u32(&mut bytes, source_layout.stride);
    push_u32(&mut bytes, source_layout.alignment);
    push_fingerprint(&mut bytes, destination_layout.stable_fingerprint.0);
    encode_bytes(&mut bytes, &destination_layout.canonical_encoding);
    if let Some(ownership) = destination_ownership {
        bytes.push(1);
        push_fingerprint(&mut bytes, ownership.stable_fingerprint.0);
        encode_bytes(&mut bytes, &ownership.canonical_encoding);
        push_fingerprint(&mut bytes, ownership.drop_glue.0);
    } else {
        bytes.push(0);
    }
    if let Some(trivial) = trivial_destination {
        bytes.push(1);
        push_fingerprint(&mut bytes, trivial.layout_fingerprint.0);
        push_u32(&mut bytes, trivial.element_stride);
        push_u32(&mut bytes, trivial.element_alignment);
    } else {
        bytes.push(0);
    }
    match mapper {
        ManagedSourceMapper::CallableIdentity => bytes.push(0),
        ManagedSourceMapper::CallableFunctionRefXor(mask) => {
            bytes.push(1);
            bytes.extend_from_slice(&mask.to_le_bytes());
        }
        ManagedSourceMapper::CallableToFunctionRefBits => bytes.push(2),
    }
    push_fingerprint(&mut bytes, mapper_identity.0);
    match ownership_contract {
        ManagedMapperOwnershipContract::MoveInputManagedComponentToOutput {
            source_path,
            destination_path,
            retain_count,
            release_count,
            output_managed_count,
        } => {
            bytes.push(0);
            push_path(&mut bytes, source_path);
            push_path(&mut bytes, destination_path);
            push_u32(&mut bytes, *retain_count);
            push_u32(&mut bytes, *release_count);
            push_u32(&mut bytes, *output_managed_count);
        }
        ManagedMapperOwnershipContract::ConsumeInputManagedComponent {
            source_path,
            release_operation,
            retain_count,
            release_count,
            output_managed_count,
        } => {
            bytes.push(1);
            push_path(&mut bytes, source_path);
            bytes.push(match release_operation {
                ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1 => 0,
            });
            push_u32(&mut bytes, *retain_count);
            push_u32(&mut bytes, *release_count);
            push_u32(&mut bytes, *output_managed_count);
        }
    }
    bytes.into_boxed_slice()
}

fn push_path(bytes: &mut Vec<u8>, path: &[u16]) {
    push_u32(bytes, path.len() as u32);
    for ordinal in path {
        bytes.extend_from_slice(&ordinal.to_le_bytes());
    }
}

fn push_u32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn push_fingerprint(bytes: &mut Vec<u8>, fingerprint: StableCandidateFingerprint) {
    for lane in fingerprint.0 {
        bytes.extend_from_slice(&lane.to_le_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::representation_classifier::RepresentationClassifier;
    use crate::compiler::vector_element_layout::{
        VectorElementEvidence, derive_vector_element_layout,
    };
    use crate::compiler::vector_element_ownership::derive_vector_element_ownership_plan;
    use crate::compiler::vector_map_consumed::{
        TrivialVectorMapMapper, TrivialVectorMapperOperationalContract,
        derive_consumed_vector_map_plan,
    };
    use crate::lir::module::RepresentationTable;
    use crate::pcg::ids::CallableEntrySignatureId;
    use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
    use smallvec::smallvec;

    struct Fixture {
        target: SelectedTarget,
        callable_layout: VectorElementLayout,
        callable_ownership: VectorElementOwnershipPlan,
        i64_layout: VectorElementLayout,
        i64_element: TrivialVectorMapElementPlan,
    }

    fn fixture(unrelated: u32) -> Fixture {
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
        let callable_structure = structures.nodes.push(ConcreteStructure::Closure);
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
        let _unrelated_pair = RepresentationClassifier::classify_vector_element(
            pair_structure,
            &structures,
            &mut representations,
            target.layout(),
        )
        .unwrap();
        let callable_representation = representations
            .push_callable(CallableEntrySignatureId::from_u32(100), target.layout())
            .unwrap();
        let i64_layout = derive_vector_element_layout(
            i64_structure,
            i64_representation,
            &structures,
            &representations,
            &target,
            VectorElementEvidence::Static,
        )
        .unwrap();
        let callable_layout = derive_vector_element_layout(
            callable_structure,
            callable_representation,
            &structures,
            &representations,
            &target,
            VectorElementEvidence::Static,
        )
        .unwrap();
        let callable_ownership =
            derive_vector_element_ownership_plan(&callable_layout, &representations).unwrap();
        let i64_element = derive_consumed_vector_map_plan(
            Some(&i64_layout),
            Some(&i64_layout),
            &representations,
            TrivialVectorMapMapper::I64IncrementOne,
            TrivialVectorMapperOperationalContract::accepted(),
        )
        .unwrap()
        .source_element;
        Fixture {
            target,
            callable_layout,
            callable_ownership,
            i64_layout,
            i64_element,
        }
    }

    fn move_plan(fixture: &Fixture, mapper: ManagedSourceMapper) -> ManagedConsumedVectorMapPlan {
        derive_managed_consumed_map_plan(
            &fixture.callable_layout,
            &fixture.callable_ownership,
            &fixture.callable_layout,
            Some(&fixture.callable_ownership),
            None,
            mapper,
            ManagedMapperOwnershipContract::move_callable_environment(),
        )
        .unwrap()
    }

    fn consume_plan(fixture: &Fixture) -> ManagedConsumedVectorMapPlan {
        derive_managed_consumed_map_plan(
            &fixture.callable_layout,
            &fixture.callable_ownership,
            &fixture.i64_layout,
            None,
            Some(&fixture.i64_element),
            ManagedSourceMapper::CallableToFunctionRefBits,
            ManagedMapperOwnershipContract::consume_callable_environment(),
        )
        .unwrap()
    }

    fn source(
        fixture: &Fixture,
        plan: &ManagedConsumedVectorMapPlan,
        pointers: &[u64],
    ) -> PublishedManagedMapSource {
        PublishedManagedMapSource {
            vector_identity: plan.source_vector_identity,
            layout_fingerprint: plan.source_layout_fingerprint,
            ownership_plan_fingerprint: plan.source_ownership_plan_fingerprint,
            allocation: PublishedVectorAllocationProof::new(
                0x1000,
                pointers.len() as u64,
                fixture.callable_layout.size,
                plan.source_stride,
                plan.source_alignment,
                &fixture.target,
                u64::MAX,
            )
            .unwrap(),
            children: pointers
                .iter()
                .enumerate()
                .map(|(index, pointer)| ManagedMapSourceChild {
                    atom: ManagedMapLogicalAtomId(index as u64 + 1),
                    function_ref_bits: 0xA0 + index as u64,
                    environment_ref_bits: *pointer,
                    cleanup_active: true,
                    state: ManagedMapChildState::SourceOwned,
                })
                .collect(),
            owner_cleanup_active: true,
            unique_owner: true,
            active_interior_borrows: 0,
            active_operations: 0,
            state: ManagedMapSourceState::Published,
            version: 0,
        }
    }

    #[test]
    fn v24b1_prepared_token_rejects_child_ledger_and_owner_cleanup_changes() {
        let fixture = fixture(0);
        let plan = move_plan(&fixture, ManagedSourceMapper::CallableIdentity);
        for mutation in 0..2 {
            let mut source = source(&fixture, &plan, &[0x11, 0x22]);
            let prepared =
                prepare_managed_consumed_map(&source, &plan, &fixture.target, 0x8000, u64::MAX)
                    .unwrap();
            if mutation == 0 {
                source.children[1].cleanup_active = false;
            } else {
                source.owner_cleanup_active = false;
            }
            let legal = legalize_managed_consumed_map(&plan, 2);
            assert_eq!(
                execute_managed_consumed_map(prepared, &mut source, &plan, &legal),
                Err(ManagedConsumedMapError::StalePreparedManagedMap)
            );
            assert_eq!(source.state, ManagedMapSourceState::Published);
        }
    }

    #[test]
    fn v24b1_rejects_version_exhaustion_before_mapping() {
        let fixture = fixture(0);
        let plan = move_plan(&fixture, ManagedSourceMapper::CallableIdentity);
        let mut source = source(&fixture, &plan, &[]);
        source.version = u64::MAX;
        assert!(matches!(
            prepare_managed_consumed_map(&source, &plan, &fixture.target, 0x8000, u64::MAX,),
            Err(ManagedConsumedMapError::ManagedAuthorityVersionExhausted)
        ));
        assert_eq!(source.state, ManagedMapSourceState::Published);
    }

    fn run(
        fixture: &Fixture,
        plan: &ManagedConsumedVectorMapPlan,
        pointers: &[u64],
    ) -> (PublishedManagedMapSource, ManagedMapExecution) {
        let mut source = source(fixture, plan, pointers);
        let prepared =
            prepare_managed_consumed_map(&source, plan, &fixture.target, 0x8000, u64::MAX).unwrap();
        let legal = legalize_managed_consumed_map(plan, pointers.len() as u32);
        let execution = execute_managed_consumed_map(prepared, &mut source, plan, &legal).unwrap();
        (source, execution)
    }

    #[test]
    fn managed_identity_and_function_transform_move_exact_lineage_with_zero_rc() {
        let fixture = fixture(0);
        for mapper in [
            ManagedSourceMapper::CallableIdentity,
            ManagedSourceMapper::CallableFunctionRefXor(0xFF),
        ] {
            let plan = move_plan(&fixture, mapper);
            let (source, execution) = run(&fixture, &plan, &[0xCAFE, 0xBEEF]);
            assert_eq!(source.state, ManagedMapSourceState::Destroyed);
            assert!(source.observe().is_err());
            assert_eq!(execution.retains, 0);
            assert_eq!(execution.releases, 0);
            assert_eq!(execution.source_consumed_prefix, 2);
            assert_eq!(execution.destination_initialized_prefix, 2);
            let ManagedMapDestinationValues::Managed(children) = &execution.destination.values
            else {
                panic!("managed move-through must publish managed output");
            };
            assert_eq!(children.len(), 2);
            assert_eq!(children[0].lineage_source_atom, ManagedMapLogicalAtomId(1));
            assert_eq!(children[1].lineage_source_atom, ManagedMapLogicalAtomId(2));
            assert_eq!(children[0].environment_ref_bits, 0xCAFE);
            assert_eq!(children[1].environment_ref_bits, 0xBEEF);
            assert_ne!(children[0].atom, children[1].atom);
        }
    }

    #[test]
    fn managed_consume_to_trivial_releases_once_per_element_and_never_at_source_free() {
        let fixture = fixture(0);
        let plan = consume_plan(&fixture);
        let (source, execution) = run(&fixture, &plan, &[0xCAFE, 0xBEEF]);
        assert_eq!(source.state, ManagedMapSourceState::Destroyed);
        assert_eq!(execution.retains, 0);
        assert_eq!(execution.releases, 2);
        assert_eq!(
            execution
                .events
                .iter()
                .filter(|event| matches!(
                    event,
                    ManagedMapOwnershipEvent::SourceElementEnvironmentReleased { .. }
                ))
                .count(),
            2
        );
        assert_eq!(
            execution
                .events
                .iter()
                .filter(|event| matches!(event, ManagedMapOwnershipEvent::SourceAllocationFreed))
                .count(),
            1
        );
        assert_eq!(
            execution.destination.values,
            ManagedMapDestinationValues::Trivial(Box::new([0xA0, 0xA1]))
        );
    }

    #[test]
    fn empty_managed_source_publishes_without_mapper_or_rc_events() {
        let fixture = fixture(0);
        for plan in [
            move_plan(&fixture, ManagedSourceMapper::CallableIdentity),
            consume_plan(&fixture),
        ] {
            let (_, execution) = run(&fixture, &plan, &[]);
            assert_eq!(execution.retains, 0);
            assert_eq!(execution.releases, 0);
            assert_eq!(
                execution
                    .events
                    .iter()
                    .filter(|event| matches!(
                        event,
                        ManagedMapOwnershipEvent::MapperEvaluated { .. }
                    ))
                    .count(),
                0
            );
        }
    }

    #[test]
    fn equal_pointer_bits_never_coalesce_logical_ownership() {
        let fixture = fixture(0);
        let move_plan = move_plan(&fixture, ManagedSourceMapper::CallableIdentity);
        let (_, moved) = run(&fixture, &move_plan, &[0xCAFE, 0xCAFE]);
        let ManagedMapDestinationValues::Managed(children) = &moved.destination.values else {
            panic!();
        };
        assert_ne!(children[0].atom, children[1].atom);
        let consume_plan = consume_plan(&fixture);
        let (_, consumed) = run(&fixture, &consume_plan, &[0xCAFE, 0xCAFE]);
        assert_eq!(consumed.releases, 2);
    }

    #[test]
    fn move_destination_reuses_v23_drop_identity_and_releases_exactly_once() {
        let fixture = fixture(0);
        let plan = move_plan(&fixture, ManagedSourceMapper::CallableIdentity);
        let (_, mut execution) = run(&fixture, &plan, &[0xCAFE, 0xBEEF]);
        assert_eq!(
            execution.destination.drop_glue,
            Some(fixture.callable_ownership.drop_glue)
        );
        let drop_events = drop_managed_map_destination(&mut execution.destination, &plan).unwrap();
        assert_eq!(
            drop_events
                .iter()
                .filter(|event| matches!(
                    event,
                    ManagedMapOwnershipEvent::DestinationEnvironmentReleased { .. }
                ))
                .count(),
            2
        );
        assert!(!execution.destination.published);
    }

    #[test]
    fn stable_managed_map_plan_excludes_local_arena_ids() {
        let first = fixture(0);
        let second = fixture(5);
        assert_ne!(
            first.callable_layout.representation,
            second.callable_layout.representation
        );
        let first = move_plan(&first, ManagedSourceMapper::CallableIdentity);
        let second = move_plan(&second, ManagedSourceMapper::CallableIdentity);
        assert_eq!(first.canonical_encoding, second.canonical_encoding);
        assert_eq!(first.stable_fingerprint, second.stable_fingerprint);
    }

    #[test]
    fn managed_plan_cache_compares_canonical_bytes_on_digest_match() {
        let fixture = fixture(0);
        let identity = move_plan(&fixture, ManagedSourceMapper::CallableIdentity);
        let transformed = move_plan(&fixture, ManagedSourceMapper::CallableFunctionRefXor(0xFF));
        let mut cache = ManagedConsumedMapPlanCache::default();
        cache.intern(identity.clone()).unwrap();
        assert_eq!(
            cache.force_insert(identity.stable_fingerprint, &transformed.canonical_encoding),
            Err(ManagedConsumedMapError::StableManagedMapHashCollision)
        );
    }

    #[test]
    fn incomplete_wrong_direction_and_retain_contracts_fail_closed() {
        let fixture = fixture(0);
        let wrong = ManagedMapperOwnershipContract::MoveInputManagedComponentToOutput {
            source_path: Box::new([1]),
            destination_path: Box::new([1]),
            retain_count: 1,
            release_count: 0,
            output_managed_count: 1,
        };
        assert_eq!(
            derive_managed_consumed_map_plan(
                &fixture.callable_layout,
                &fixture.callable_ownership,
                &fixture.callable_layout,
                Some(&fixture.callable_ownership),
                None,
                ManagedSourceMapper::CallableIdentity,
                wrong,
            ),
            Err(ManagedConsumedMapError::VectorMapManagedOwnershipContractMismatch)
        );
        assert_eq!(
            derive_managed_consumed_map_plan(
                &fixture.callable_layout,
                &fixture.callable_ownership,
                &fixture.i64_layout,
                None,
                Some(&fixture.i64_element),
                ManagedSourceMapper::CallableIdentity,
                ManagedMapperOwnershipContract::consume_callable_environment(),
            ),
            Err(ManagedConsumedMapError::VectorMapUnsupportedManagedDestinationProfile)
        );
    }

    #[test]
    fn abort_preparation_rejects_short_child_ledger_before_domain_allocation() {
        let fixture = fixture(0);
        for plan in [
            consume_plan(&fixture),
            move_plan(&fixture, ManagedSourceMapper::CallableIdentity),
        ] {
            for ledger_length in [0_usize, 1] {
                let mut source = source(&fixture, &plan, &[0xCAFE, 0xBEEF]);
                let prepared =
                    prepare_managed_consumed_map(&source, &plan, &fixture.target, 0x8000, u64::MAX)
                        .unwrap();
                let abort = derive_managed_map_abort_plan(&plan).unwrap();
                source.state = ManagedMapSourceState::Mapping;
                source.children = source.children[..ledger_length].to_vec().into_boxed_slice();
                assert_eq!(source.allocation.length(), 2);
                source
                    .allocation
                    .validate_integrity(&fixture.target)
                    .unwrap();
                let before = source.clone();
                assert!(matches!(
                    prepare_managed_map_abort_cleanup(
                        &plan,
                        &abort,
                        &source,
                        &[],
                        0,
                        &prepared.destination_allocation_proof,
                        &fixture.target,
                    ),
                    Err(ManagedConsumedMapError::ManagedSourceChildLedgerMismatch)
                ));
                assert_eq!(source, before);
            }
        }
    }

    #[test]
    fn preflight_rejects_child_count_mismatch_before_preparation() {
        let fixture = fixture(0);
        for plan in [
            consume_plan(&fixture),
            move_plan(&fixture, ManagedSourceMapper::CallableIdentity),
        ] {
            for ledger_length in [0_usize, 1, 3] {
                let mut source = source(&fixture, &plan, &[0xCAFE, 0xBEEF]);
                if ledger_length < 2 {
                    source.children = source.children[..ledger_length].to_vec().into_boxed_slice();
                } else {
                    let mut children = source.children.to_vec();
                    let mut extra = children[0].clone();
                    extra.atom = ManagedMapLogicalAtomId(3);
                    children.push(extra);
                    source.children = children.into_boxed_slice();
                }
                assert_eq!(source.allocation.length(), 2);
                source
                    .allocation
                    .validate_integrity(&fixture.target)
                    .unwrap();
                let before = source.clone();
                // The ample case isolates the census defect. The second case
                // proves census refusal precedes destination/abort preparation.
                for (destination_base, allocator_limit) in [(0x8000, u64::MAX), (u64::MAX, 0)] {
                    assert!(matches!(
                        prepare_managed_consumed_map(
                            &source,
                            &plan,
                            &fixture.target,
                            destination_base,
                            allocator_limit,
                        ),
                        Err(ManagedConsumedMapError::ManagedSourceChildLedgerMismatch)
                    ));
                    assert_eq!(source, before);
                }
            }
        }
    }

    #[test]
    fn preflight_count_guard_preserves_geometry_rejections() {
        let fixture = fixture(0);
        for plan in [
            consume_plan(&fixture),
            move_plan(&fixture, ManagedSourceMapper::CallableIdentity),
        ] {
            let source = source(&fixture, &plan, &[0xCAFE, 0xBEEF]);
            let before = source.clone();
            for (destination_base, allocator_limit, expected) in [
                (
                    0x8001,
                    u64::MAX,
                    ManagedConsumedMapError::ManagedDestinationAllocationRejected,
                ),
                (
                    0x8000,
                    0,
                    ManagedConsumedMapError::ManagedDestinationAllocationRejected,
                ),
                (
                    0x1000,
                    u64::MAX,
                    ManagedConsumedMapError::ManagedMapAllocationOverlap,
                ),
            ] {
                assert_eq!(source.allocation.length(), 2);
                assert_eq!(source.children.len(), 2);
                let error = prepare_managed_consumed_map(
                    &source,
                    &plan,
                    &fixture.target,
                    destination_base,
                    allocator_limit,
                )
                .err()
                .expect("invalid destination must be refused");
                assert_eq!(error, expected);
                assert_eq!(source, before);
            }
        }
    }

    #[test]
    fn preflight_rejection_preserves_all_source_ownership() {
        let fixture = fixture(0);
        let plan = move_plan(&fixture, ManagedSourceMapper::CallableIdentity);
        for mutation in 0..6 {
            let mut source = source(&fixture, &plan, &[0xCAFE, 0xBEEF]);
            match mutation {
                0 => source.unique_owner = false,
                1 => source.active_interior_borrows = 1,
                2 => source.owner_cleanup_active = false,
                3 => source.children[0].cleanup_active = false,
                4 => source.children[1].atom = source.children[0].atom,
                5 => source.layout_fingerprint = fixture.i64_layout.stable_fingerprint,
                _ => unreachable!(),
            }
            let before = source.clone();
            assert!(
                prepare_managed_consumed_map(&source, &plan, &fixture.target, 0x8000, u64::MAX)
                    .is_err()
            );
            assert_eq!(source, before);
        }
    }

    #[test]
    fn abstract_and_legalized_managed_traces_are_exact_and_tampering_fails() {
        let fixture = fixture(0);
        for plan in [
            move_plan(&fixture, ManagedSourceMapper::CallableIdentity),
            consume_plan(&fixture),
        ] {
            let legal = legalize_managed_consumed_map(&plan, 2);
            validate_legalized_managed_consumed_map(&plan, &legal).unwrap();
            let mut tampered = legal.clone();
            tampered.instructions.swap(0, 3);
            assert_eq!(
                validate_legalized_managed_consumed_map(&plan, &tampered),
                Err(ManagedConsumedMapError::InvalidManagedMapSchedule)
            );
            let (source, execution) = run(&fixture, &plan, &[0xCAFE, 0xBEEF]);
            assert_eq!(source.state, ManagedMapSourceState::Destroyed);
            assert_eq!(
                execution.source_consumed_prefix,
                execution.destination_initialized_prefix
            );
        }
    }

    fn abort_at(
        fixture: &Fixture,
        plan: &ManagedConsumedVectorMapPlan,
        prefix: u32,
    ) -> (PublishedManagedMapSource, ManagedMapInjectedFailureResult) {
        let mut source = source(fixture, plan, &[0xCAFE, 0xBEEF, 0xD00D]);
        let prepared =
            prepare_managed_consumed_map(&source, plan, &fixture.target, 0x8000, u64::MAX).unwrap();
        let result = execute_managed_map_with_preparation_failure(
            prepared,
            &mut source,
            plan,
            &fixture.target,
            prefix,
        )
        .unwrap();
        (source, result)
    }

    #[test]
    fn move_through_abort_cleans_only_destination_prefix_then_source_suffix() {
        let fixture = fixture(0);
        let plan = move_plan(&fixture, ManagedSourceMapper::CallableIdentity);
        for prefix in [0, 1, 3] {
            let (source, result) = abort_at(&fixture, &plan, prefix);
            assert_eq!(source.state, ManagedMapSourceState::Destroyed);
            assert_eq!(result.abort.committed_release_count, 0);
            assert_eq!(result.abort.abort_release_count, 3);
            assert_eq!(result.abort.final_ownership_balance, 0);
            assert_eq!(result.abort.destination_frees, 1);
            assert_eq!(result.abort.source_frees, 1);
            let destination = result
                .abort
                .events
                .iter()
                .filter_map(|event| match event {
                    ManagedMapOwnershipEvent::DestinationPrefixReleased { index, .. } => {
                        Some(*index)
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
            let source_suffix = result
                .abort
                .events
                .iter()
                .filter_map(|event| match event {
                    ManagedMapOwnershipEvent::SourceSuffixReleased { index, .. } => Some(*index),
                    _ => None,
                })
                .collect::<Vec<_>>();
            assert_eq!(destination, (0..prefix).collect::<Vec<_>>());
            assert_eq!(source_suffix, (prefix..3).collect::<Vec<_>>());
            let destination_free = result
                .abort
                .events
                .iter()
                .position(|event| {
                    matches!(event, ManagedMapOwnershipEvent::DestinationAllocationFreed)
                })
                .unwrap();
            let source_free = result
                .abort
                .events
                .iter()
                .position(|event| matches!(event, ManagedMapOwnershipEvent::SourceAllocationFreed))
                .unwrap();
            assert!(destination_free < source_free);
        }
    }

    #[test]
    fn consume_to_trivial_abort_has_no_destination_managed_cleanup_block() {
        let fixture = fixture(0);
        let plan = consume_plan(&fixture);
        assert!(matches!(
            derive_managed_map_abort_plan(&plan).unwrap(),
            ManagedMapAbortPlan::ConsumeToTrivial { .. }
        ));
        for prefix in [0, 1, 3] {
            let (source, result) = abort_at(&fixture, &plan, prefix);
            assert_eq!(source.state, ManagedMapSourceState::Destroyed);
            assert_eq!(result.abort.committed_release_count, prefix);
            assert_eq!(result.abort.abort_release_count, 3 - prefix);
            assert_eq!(result.abort.final_ownership_balance, 0);
            assert!(!result.abort.events.iter().any(|event| matches!(
                event,
                ManagedMapOwnershipEvent::DestinationPrefixReleased { .. }
            )));
            assert_eq!(
                result
                    .abort
                    .events
                    .iter()
                    .filter(|event| matches!(
                        event,
                        ManagedMapOwnershipEvent::SourceSuffixReleased { .. }
                    ))
                    .count(),
                (3 - prefix) as usize
            );
        }
    }

    #[test]
    fn v24b1_abort_rejects_wrong_committed_count_before_first_release() {
        let fixture = fixture(0);
        let plan = move_plan(&fixture, ManagedSourceMapper::CallableIdentity);
        let mut source = source(&fixture, &plan, &[0xCAFE]);
        let prepared =
            prepare_managed_consumed_map(&source, &plan, &fixture.target, 0x8000, u64::MAX)
                .unwrap();
        source.state = ManagedMapSourceState::Mapping;
        let abort = derive_managed_map_abort_plan(&plan).unwrap();
        let token = prepare_managed_map_abort_cleanup(
            &plan,
            &abort,
            &source,
            &[],
            0,
            &prepared.destination_allocation_proof,
            &fixture.target,
        )
        .unwrap();
        let before = source.clone();
        assert_eq!(
            execute_managed_map_abort_cleanup(token, &mut source, &plan, &mut [], 1),
            Err(ManagedConsumedMapError::StalePreparedManagedMapAbort)
        );
        assert_eq!(source, before);
        assert!(source.children[0].cleanup_active);
    }

    #[test]
    fn v24b1_abort_cannot_return_with_source_mapping() {
        let fixture = fixture(0);
        let plan = move_plan(&fixture, ManagedSourceMapper::CallableIdentity);
        for prefix in [0, 1, 3] {
            let (source, result) = abort_at(&fixture, &plan, prefix);
            assert_eq!(source.state, ManagedMapSourceState::Destroyed);
            assert_eq!(result.abort.final_ownership_balance, 0);
        }
    }

    #[test]
    fn abort_preflight_rejects_plan_range_and_descriptor_tampering_before_release() {
        let fixture = fixture(0);
        let plan = move_plan(&fixture, ManagedSourceMapper::CallableIdentity);
        let mut source = source(&fixture, &plan, &[0xCAFE, 0xBEEF]);
        let prepared =
            prepare_managed_consumed_map(&source, &plan, &fixture.target, 0x8000, u64::MAX)
                .unwrap();
        source.state = ManagedMapSourceState::Mapping;
        let original = source.clone();

        let mut wrong_offset = derive_managed_map_abort_plan(&plan).unwrap();
        let ManagedMapAbortPlan::MoveThrough {
            source_suffix_drop, ..
        } = &mut wrong_offset
        else {
            panic!();
        };
        source_suffix_drop.component.physical_offset += 1;
        assert_eq!(
            prepare_managed_map_abort_cleanup(
                &plan,
                &wrong_offset,
                &source,
                &[],
                0,
                &prepared.destination_allocation_proof,
                &fixture.target,
            ),
            Err(ManagedConsumedMapError::ManagedMapAbortPlanMismatch)
        );

        let wrong_variant = ManagedMapAbortPlan::ConsumeToTrivial {
            source_suffix_drop: ManagedRangeDropPlan {
                layout_fingerprint: plan.source_layout_fingerprint,
                element_stride: plan.source_stride,
                component: plan.source_managed_component.clone(),
            },
        };
        assert_eq!(
            prepare_managed_map_abort_cleanup(
                &plan,
                &wrong_variant,
                &source,
                &[],
                0,
                &prepared.destination_allocation_proof,
                &fixture.target,
            ),
            Err(ManagedConsumedMapError::ManagedMapAbortPlanMismatch)
        );

        let valid = derive_managed_map_abort_plan(&plan).unwrap();
        assert_eq!(
            prepare_managed_map_abort_cleanup(
                &plan,
                &valid,
                &source,
                &[],
                3,
                &prepared.destination_allocation_proof,
                &fixture.target,
            ),
            Err(ManagedConsumedMapError::ManagedMapAbortPreflightFailed)
        );
        assert_eq!(source, original);
    }

    #[test]
    fn stale_abort_ledger_fails_before_first_release() {
        let fixture = fixture(0);
        let plan = move_plan(&fixture, ManagedSourceMapper::CallableIdentity);
        let mut source = source(&fixture, &plan, &[0xCAFE, 0xBEEF, 0xD00D]);
        let prepared =
            prepare_managed_consumed_map(&source, &plan, &fixture.target, 0x8000, u64::MAX)
                .unwrap();
        source.state = ManagedMapSourceState::Mapping;
        let source_atom = source.children[0].atom;
        let destination_atom = destination_atom(source_atom);
        source.children[0].cleanup_active = false;
        source.children[0].state = ManagedMapChildState::MovedToDestination { destination_atom };
        let mut destination_prefix = [ManagedDestinationChild {
            atom: destination_atom,
            lineage_source_atom: source_atom,
            function_ref_bits: source.children[0].function_ref_bits,
            environment_ref_bits: source.children[0].environment_ref_bits,
            cleanup_active: true,
        }];
        let abort_plan = derive_managed_map_abort_plan(&plan).unwrap();
        let abort = prepare_managed_map_abort_cleanup(
            &plan,
            &abort_plan,
            &source,
            &destination_prefix,
            1,
            &prepared.destination_allocation_proof,
            &fixture.target,
        )
        .unwrap();

        source.children[2].cleanup_active = false;
        assert_eq!(
            execute_managed_map_abort_cleanup(
                abort,
                &mut source,
                &plan,
                &mut destination_prefix,
                0,
            ),
            Err(ManagedConsumedMapError::StalePreparedManagedMapAbort)
        );
        assert!(destination_prefix[0].cleanup_active);
        assert!(source.children[1].cleanup_active);
        assert_eq!(source.children[1].state, ManagedMapChildState::SourceOwned);
    }

    #[test]
    fn abort_domain_preparation_is_linear_not_quadratic() {
        let fixture = fixture(0);
        let plan = move_plan(&fixture, ManagedSourceMapper::CallableIdentity);
        let source = source(&fixture, &plan, &[0x10, 0x20, 0x30, 0x40]);
        let prepared =
            prepare_managed_consumed_map(&source, &plan, &fixture.target, 0x8000, u64::MAX)
                .unwrap();
        assert_eq!(prepared.abort_domain.length, 4);
        assert_eq!(prepared.abort_domain.destination_count, 4);
        assert_eq!(prepared.abort_domain.releases.len(), 8);
    }

    #[test]
    fn abort_range_instantiation_at_k_performs_no_allocation() {
        let fixture = fixture(0);
        let plan = move_plan(&fixture, ManagedSourceMapper::CallableIdentity);
        let mut source = source(&fixture, &plan, &[0x10, 0x20, 0x30]);
        let prepared =
            prepare_managed_consumed_map(&source, &plan, &fixture.target, 0x8000, u64::MAX)
                .unwrap();
        let domain_pointer = prepared.abort_domain.releases.as_ptr();
        source.state = ManagedMapSourceState::Mapping;
        let source_atom = source.children[0].atom;
        let destination_atom = destination_atom(source_atom);
        source.children[0].cleanup_active = false;
        source.children[0].state = ManagedMapChildState::MovedToDestination { destination_atom };
        let destination_prefix = [ManagedDestinationChild {
            atom: destination_atom,
            lineage_source_atom: source_atom,
            function_ref_bits: source.children[0].function_ref_bits,
            environment_ref_bits: source.children[0].environment_ref_bits,
            cleanup_active: true,
        }];
        let abort_plan = derive_managed_map_abort_plan(&plan).unwrap();
        let token = instantiate_managed_map_abort_cleanup(
            &plan,
            &abort_plan,
            &source,
            &destination_prefix,
            1,
            &prepared.destination_allocation_proof,
            prepared.abort_domain,
        )
        .unwrap();
        assert_eq!(domain_pointer, token.domain.releases.as_ptr());
    }

    #[test]
    fn abort_range_instantiation_covers_exact_prefix_and_suffix() {
        let fixture = fixture(0);
        let plan = move_plan(&fixture, ManagedSourceMapper::CallableIdentity);
        let (_source, result) = abort_at(&fixture, &plan, 1);
        let release_events = result
            .abort
            .events
            .iter()
            .filter(|event| {
                matches!(
                    event,
                    ManagedMapOwnershipEvent::DestinationPrefixReleased { .. }
                        | ManagedMapOwnershipEvent::SourceSuffixReleased { .. }
                )
            })
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            release_events,
            vec![
                ManagedMapOwnershipEvent::DestinationPrefixReleased {
                    index: 0,
                    atom: destination_atom(ManagedMapLogicalAtomId(1)),
                },
                ManagedMapOwnershipEvent::SourceSuffixReleased {
                    index: 1,
                    atom: ManagedMapLogicalAtomId(2),
                },
                ManagedMapOwnershipEvent::SourceSuffixReleased {
                    index: 2,
                    atom: ManagedMapLogicalAtomId(3),
                },
            ]
        );
    }

    #[test]
    fn abort_cleanup_has_no_recoverable_exit_after_first_release() {
        let fixture = fixture(0);
        let plan = move_plan(&fixture, ManagedSourceMapper::CallableIdentity);
        for prefix in 0..=3 {
            let (source, result) = abort_at(&fixture, &plan, prefix);
            assert_eq!(source.state, ManagedMapSourceState::Destroyed);
            assert_eq!(result.abort.final_ownership_balance, 0);
            assert_eq!(result.abort.destination_frees, 1);
            assert_eq!(result.abort.source_frees, 1);
        }
    }
}
