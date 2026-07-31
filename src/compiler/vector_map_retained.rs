//! V2.4B2 trivial-source maps with retained managed callable outputs.
//!
//! The code mapper produces only a trivial `FunctionRef`. The map operator
//! structurally pairs that result with one explicitly borrowed factory
//! `EnvironmentRef`, retains it once, and publishes one independent
//! destination obligation. Native execution remains V2.4C.

use crate::compiler::canonical_identity::{digest_canonical_bytes, encode_bytes};
use crate::compiler::optimizer_fingerprint::{StableCandidateFingerprint, StableHashWriter};
use crate::compiler::target_layout::SelectedTarget;
use crate::compiler::vector_element_layout::{
    AddressRange, PublishedVectorAllocationProof, StableVectorElementLayoutFingerprint,
    VectorElementLayout, VectorElementOwnershipProfile,
};
use crate::compiler::vector_element_ownership::{
    ManagedElementComponentPlan, ManagedElementDropOperationIdentity,
    ManagedElementRetainOperationIdentity, StableVectorElementOwnershipPlanFingerprint,
    VectorElementDropGlueIdentity, VectorElementOwnershipPlan,
};
use crate::compiler::vector_map_consumed::{
    CheckedVectorMapAllocation, PublishedTrivialVectorAuthority, StableVectorMapCarrierIdentity,
    TrivialVectorAuthoritySnapshot, TrivialVectorAuthorityState, TrivialVectorElementValue,
    TrivialVectorMapElementPlan, TrivialVectorMapMapper, TrivialVectorMapperOperationalContract,
    checked_destination_map_allocation, derive_consumed_vector_map_plan,
    validate_disjoint_live_allocation_proofs,
};
use crate::compiler::vector_map_managed::{
    ManagedConsumedMapError, ManagedDestinationChild, ManagedMapDestinationValues,
    ManagedMapLogicalAtomId, ManagedMapOwnershipEvent, PublishedManagedMapDestination,
    drop_managed_map_destination_with_identity,
};
use crate::lir::module::{OwnershipClass, RepresentationTable};
use crate::lir::provenance::BorrowRoot;
use crate::lir::types::LirType;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

pub const RETAINED_OUTPUT_MAP_PLAN_VERSION: u32 = 1;
pub const RETAINED_OUTPUT_FACTORY_CONTRACT_VERSION: u32 = 1;
const RETAINED_OUTPUT_MAP_PLAN_IDENTITY_DOMAIN: &str = "loom.vector.retained-output-map-plan.v1";
const RETAINED_OUTPUT_FACTORY_CONTRACT_IDENTITY_DOMAIN: &str =
    "loom.vector.retained-output-factory-contract.v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableRetainedOutputMapPlanFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableManagedOutputFactoryContractFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableFactoryProjectionProtocolIdentity(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableCodeMapperIdentity(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FactoryBorrowIdentity(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FactoryBorrowRegionIdentity(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RetainedOutputMapTransactionId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RetainedOutputCodeMapper {
    I64ToFunctionRefXor(u64),
}

impl RetainedOutputCodeMapper {
    fn apply(self, input: i64) -> u64 {
        match self {
            Self::I64ToFunctionRefXor(mask) => (input as u64) ^ mask,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedOutputFactoryContract {
    pub destination_path: Box<[u16]>,
    pub factory_projection_protocol: StableFactoryProjectionProtocolIdentity,
    pub retain_operation: ManagedElementRetainOperationIdentity,
    pub release_operation: ManagedElementDropOperationIdentity,
    pub retains_per_element: u32,
    pub output_owned_components: u32,
    pub factory_borrow_non_consuming: bool,
    pub canonical_encoding: Box<[u8]>,
    pub stable_fingerprint: StableManagedOutputFactoryContractFingerprint,
}

impl ManagedOutputFactoryContract {
    fn exact(
        managed_component: &ManagedElementComponentPlan,
    ) -> Result<Self, RetainedOutputMapError> {
        let factory_projection_protocol = factory_projection_protocol_identity(managed_component);
        let mut canonical = Vec::new();
        push_u32(&mut canonical, RETAINED_OUTPUT_FACTORY_CONTRACT_VERSION);
        push_path(&mut canonical, &managed_component.semantic_path);
        push_fingerprint(&mut canonical, factory_projection_protocol.0);
        canonical.push(0); // RetainEnvironmentV1
        canonical.push(0); // ReleaseOwnedEnvironmentV1
        push_u32(&mut canonical, 1);
        push_u32(&mut canonical, 1);
        canonical.push(1); // non-consuming
        let canonical_encoding = canonical.into_boxed_slice();
        let stable_fingerprint =
            StableManagedOutputFactoryContractFingerprint(digest_canonical_bytes(
                RETAINED_OUTPUT_FACTORY_CONTRACT_IDENTITY_DOMAIN,
                &canonical_encoding,
            ));
        Ok(Self {
            destination_path: managed_component.semantic_path.clone(),
            factory_projection_protocol,
            retain_operation: ManagedElementRetainOperationIdentity::RetainEnvironmentV1,
            release_operation: ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1,
            retains_per_element: 1,
            output_owned_components: 1,
            factory_borrow_non_consuming: true,
            canonical_encoding,
            stable_fingerprint,
        })
    }

    fn validate_exact(
        &self,
        managed_component: &ManagedElementComponentPlan,
    ) -> Result<(), RetainedOutputMapError> {
        self.validate_stable_identity()?;
        let expected = Self::exact(managed_component)?;
        if self != &expected {
            return Err(RetainedOutputMapError::VectorMapB2OutputFactoryContractMismatch);
        }
        Ok(())
    }

    fn validate_stable_identity(&self) -> Result<(), RetainedOutputMapError> {
        if digest_canonical_bytes(
            RETAINED_OUTPUT_FACTORY_CONTRACT_IDENTITY_DOMAIN,
            &self.canonical_encoding,
        ) != self.stable_fingerprint.0
        {
            return Err(RetainedOutputMapError::CorruptStableRetainedOutputIdentity);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetainedOutputMapPlan {
    pub source_vector_identity: StableVectorMapCarrierIdentity,
    pub destination_vector_identity: StableVectorMapCarrierIdentity,
    pub source_element: TrivialVectorMapElementPlan,
    pub destination_layout_fingerprint: StableVectorElementLayoutFingerprint,
    pub destination_ownership_plan_fingerprint: StableVectorElementOwnershipPlanFingerprint,
    pub destination_drop_glue: VectorElementDropGlueIdentity,
    pub destination_stride: u32,
    pub destination_alignment: u32,
    pub destination_function_component: crate::lir::module::RepresentationMemoryComponent,
    pub destination_managed_component: ManagedElementComponentPlan,
    pub code_mapper: RetainedOutputCodeMapper,
    pub code_mapper_identity: StableCodeMapperIdentity,
    pub mapper_operational_contract: TrivialVectorMapperOperationalContract,
    pub factory_contract: ManagedOutputFactoryContract,
    pub canonical_encoding: Box<[u8]>,
    pub stable_fingerprint: StableRetainedOutputMapPlanFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RetainedOutputMapError {
    #[error("V2.4B2 accepts only a direct trivial I64 source")]
    VectorMapB2ManagedSourceUnsupported,
    #[error("V2.4B2 accepts exactly one direct callable destination profile")]
    VectorMapB2DestinationProfileUnsupported,
    #[error("the retained-output factory ownership contract is not exact")]
    VectorMapB2OutputFactoryContractMismatch,
    #[error("the retained-output code mapper is not total, pure, and ownership-trivial")]
    RetainedOutputMapperRejected,
    #[error("matching retained-output plan digest names unequal canonical bytes")]
    StableRetainedOutputPlanHashCollision,
    #[error("the retained-output plan no longer matches its canonical stable identity")]
    CorruptStableRetainedOutputIdentity,
    #[error("the borrowed factory projection is stale or malformed")]
    InvalidFactoryProjection,
    #[error("the factory owner or caller borrow is not live")]
    FactoryBorrowNotLive,
    #[error("the factory projection incorrectly owns cleanup")]
    FactoryBorrowCarriesCleanup,
    #[error("the factory borrow transaction lease is stale")]
    StaleFactoryBorrowLease,
    #[error("the trivial source is not a unique published map source")]
    RetainedOutputSourceRejected,
    #[error("the retained-output destination allocation is invalid")]
    RetainedOutputDestinationAllocationRejected,
    #[error("the retained-output source and destination allocations overlap")]
    RetainedOutputAllocationOverlap,
    #[error("the retained-output prepared map is stale")]
    StalePreparedRetainedOutputMap,
    #[error("the retained-output element commit is stale")]
    StalePreparedRetainedOutputElement,
    #[error("the retained-output prefixes or obligation counts are inconsistent")]
    InvalidRetainedOutputPrefix,
    #[error("the retained-output source values do not match the I64 source")]
    RetainedOutputSourceValueMismatch,
    #[error("the retained-output LIR schedule violates structural callable assembly")]
    InvalidRetainedOutputSchedule,
    #[error("the retained-output ownership balance is not exact")]
    InvalidRetainedOutputOwnershipBalance,
    #[error("the retained-output source authority version has no representable successor")]
    RetainedAuthorityVersionExhausted,
    #[error("a factory-root invalidating operation crosses the map transaction lease")]
    FactoryLeaseLivenessViolation,
    #[error("the retained-output destination does not match the V2.3 drop identity")]
    RetainedOutputDestinationDropMismatch,
    #[error("the retained-output abort plan is not the exact static contract")]
    RetainedOutputAbortPlanMismatch,
    #[error("the retained-output abort cleanup could not preflight its complete prefix")]
    RetainedOutputAbortPreflightFailed,
    #[error("the retained-output abort cleanup token is stale")]
    StalePreparedRetainedOutputAbort,
    #[error("the retained-output abort loop is not strictly bounded by index < k")]
    InvalidRetainedOutputAbortSchedule,
    #[error("the injected retained-output failure index is out of range")]
    RetainedOutputFailureIndexOutOfBounds,
}

#[derive(Default)]
pub struct RetainedOutputMapPlanCache {
    plans: HashMap<StableRetainedOutputMapPlanFingerprint, Arc<RetainedOutputMapPlan>>,
}

impl RetainedOutputMapPlanCache {
    pub fn intern(
        &mut self,
        plan: RetainedOutputMapPlan,
    ) -> Result<Arc<RetainedOutputMapPlan>, RetainedOutputMapError> {
        if let Some(existing) = self.plans.get(&plan.stable_fingerprint) {
            if existing.canonical_encoding != plan.canonical_encoding {
                return Err(RetainedOutputMapError::StableRetainedOutputPlanHashCollision);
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
        fingerprint: StableRetainedOutputMapPlanFingerprint,
        canonical: &[u8],
    ) -> Result<(), RetainedOutputMapError> {
        if self
            .plans
            .get(&fingerprint)
            .is_some_and(|existing| existing.canonical_encoding.as_ref() != canonical)
        {
            return Err(RetainedOutputMapError::StableRetainedOutputPlanHashCollision);
        }
        Ok(())
    }
}

impl RetainedOutputMapPlan {
    pub fn canonical_encoding(&self) -> &[u8] {
        &self.canonical_encoding
    }

    pub fn stable_fingerprint(&self) -> StableRetainedOutputMapPlanFingerprint {
        self.stable_fingerprint
    }

    pub fn validate_stable_identity(&self) -> Result<(), RetainedOutputMapError> {
        if digest_canonical_bytes(
            RETAINED_OUTPUT_MAP_PLAN_IDENTITY_DOMAIN,
            &self.canonical_encoding,
        ) != self.stable_fingerprint.0
        {
            return Err(RetainedOutputMapError::CorruptStableRetainedOutputIdentity);
        }
        self.factory_contract.validate_stable_identity()
    }

    pub fn validate_integrity(
        &self,
        source_layout: &VectorElementLayout,
        destination_layout: &VectorElementLayout,
        destination_ownership: &VectorElementOwnershipPlan,
        representations: &RepresentationTable,
    ) -> Result<(), RetainedOutputMapError> {
        self.validate_stable_identity()?;
        source_layout
            .validate_stable_identity()
            .map_err(|_| RetainedOutputMapError::CorruptStableRetainedOutputIdentity)?;
        destination_layout
            .validate_stable_identity()
            .map_err(|_| RetainedOutputMapError::CorruptStableRetainedOutputIdentity)?;
        destination_ownership
            .validate_stable_identity()
            .map_err(|_| RetainedOutputMapError::CorruptStableRetainedOutputIdentity)?;
        let rebuilt = derive_retained_output_map_plan(
            source_layout,
            destination_layout,
            destination_ownership,
            representations,
            self.code_mapper,
            self.mapper_operational_contract,
        )?;
        if rebuilt.canonical_encoding != self.canonical_encoding
            || rebuilt.stable_fingerprint != self.stable_fingerprint
        {
            return Err(RetainedOutputMapError::CorruptStableRetainedOutputIdentity);
        }
        Ok(())
    }
}

/// Implements `impl:COLL-VECTOR-RETAINED-OUTPUT-MAP-PLAN`.
/// Validates `impl:COLL-VECTOR-RETAINED-OUTPUT-MAP-PLAN-VALIDATOR`.
pub fn derive_retained_output_map_plan(
    source_layout: &VectorElementLayout,
    destination_layout: &VectorElementLayout,
    destination_ownership: &VectorElementOwnershipPlan,
    representations: &RepresentationTable,
    code_mapper: RetainedOutputCodeMapper,
    mapper_operational_contract: TrivialVectorMapperOperationalContract,
) -> Result<RetainedOutputMapPlan, RetainedOutputMapError> {
    source_layout
        .validate_stable_identity()
        .map_err(|_| RetainedOutputMapError::VectorMapB2ManagedSourceUnsupported)?;
    destination_layout
        .validate_stable_identity()
        .map_err(|_| RetainedOutputMapError::VectorMapB2DestinationProfileUnsupported)?;
    destination_ownership
        .validate_stable_identity()
        .map_err(|_| RetainedOutputMapError::VectorMapB2DestinationProfileUnsupported)?;
    if source_layout.ownership != VectorElementOwnershipProfile::Trivial
        || !mapper_operational_contract_is_exact(mapper_operational_contract)
    {
        return Err(
            if source_layout.ownership != VectorElementOwnershipProfile::Trivial {
                RetainedOutputMapError::VectorMapB2ManagedSourceUnsupported
            } else {
                RetainedOutputMapError::RetainedOutputMapperRejected
            },
        );
    }
    let source_element = derive_consumed_vector_map_plan(
        Some(source_layout),
        Some(source_layout),
        representations,
        TrivialVectorMapMapper::I64IncrementOne,
        TrivialVectorMapperOperationalContract::accepted(),
    )
    .map_err(|_| RetainedOutputMapError::VectorMapB2ManagedSourceUnsupported)?
    .source_element;
    if source_element.components.len() != 1
        || source_element.components[0].machine_type != LirType::I64
    {
        return Err(RetainedOutputMapError::VectorMapB2ManagedSourceUnsupported);
    }
    let (function_component, managed_component) =
        validate_callable_destination(destination_layout, destination_ownership, representations)?;
    let factory_contract = ManagedOutputFactoryContract::exact(&managed_component)?;
    let source_vector_identity = vector_identity(source_layout.stable_fingerprint);
    let destination_vector_identity = vector_identity(destination_layout.stable_fingerprint);
    let code_mapper_identity = code_mapper_identity(code_mapper);
    let canonical_encoding = encode_plan(
        source_layout,
        destination_layout,
        destination_ownership,
        &source_element,
        &function_component,
        &managed_component,
        code_mapper,
        code_mapper_identity,
        mapper_operational_contract,
        &factory_contract,
    );
    let stable_fingerprint = StableRetainedOutputMapPlanFingerprint(digest_canonical_bytes(
        RETAINED_OUTPUT_MAP_PLAN_IDENTITY_DOMAIN,
        &canonical_encoding,
    ));
    Ok(RetainedOutputMapPlan {
        source_vector_identity,
        destination_vector_identity,
        source_element,
        destination_layout_fingerprint: destination_layout.stable_fingerprint,
        destination_ownership_plan_fingerprint: destination_ownership.stable_fingerprint,
        destination_drop_glue: destination_ownership.drop_glue,
        destination_stride: destination_layout.stride,
        destination_alignment: destination_layout.alignment,
        destination_function_component: function_component,
        destination_managed_component: managed_component,
        code_mapper,
        code_mapper_identity,
        mapper_operational_contract,
        factory_contract,
        canonical_encoding,
        stable_fingerprint,
    })
}

fn mapper_operational_contract_is_exact(contract: TrivialVectorMapperOperationalContract) -> bool {
    contract == TrivialVectorMapperOperationalContract::accepted()
}

fn validate_callable_destination(
    layout: &VectorElementLayout,
    ownership: &VectorElementOwnershipPlan,
    representations: &RepresentationTable,
) -> Result<
    (
        crate::lir::module::RepresentationMemoryComponent,
        ManagedElementComponentPlan,
    ),
    RetainedOutputMapError,
> {
    if layout.ownership
        != (VectorElementOwnershipProfile::ManagedDirect {
            managed_component_count: 1,
        })
        || layout.size == 0
        || layout.stride == 0
        || layout.alignment == 0
        || layout.components.len() != 2
        || ownership.element_layout_fingerprint != layout.stable_fingerprint
        || ownership.managed_components.len() != 1
    {
        return Err(RetainedOutputMapError::VectorMapB2DestinationProfileUnsupported);
    }
    let function = layout
        .components
        .iter()
        .find(|component| component.path.as_slice() == [0])
        .cloned()
        .ok_or(RetainedOutputMapError::VectorMapB2DestinationProfileUnsupported)?;
    let environment = layout
        .components
        .iter()
        .find(|component| component.path.as_slice() == [1])
        .ok_or(RetainedOutputMapError::VectorMapB2DestinationProfileUnsupported)?;
    let function_representation = representations
        .get(function.representation)
        .ok_or(RetainedOutputMapError::VectorMapB2DestinationProfileUnsupported)?;
    let environment_representation = representations
        .get(environment.representation)
        .ok_or(RetainedOutputMapError::VectorMapB2DestinationProfileUnsupported)?;
    let managed = ownership.managed_components[0].clone();
    if function.ty != LirType::FunctionRef
        || function_representation.ownership != OwnershipClass::Trivial
        || environment.ty != LirType::EnvironmentRef
        || environment_representation.ownership != OwnershipClass::Managed
        || managed.semantic_path.as_ref() != [1]
        || managed.machine_type != LirType::EnvironmentRef
        || managed.ownership_class != OwnershipClass::Managed
        || managed.drop_operation != ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1
        || managed.physical_offset != environment.offset
        || managed.component_size != environment_representation.size
        || managed.required_alignment != environment.alignment
        || layout.alignment < managed.required_alignment
        || managed.physical_offset % managed.required_alignment != 0
        || layout.stride % managed.required_alignment != 0
    {
        return Err(RetainedOutputMapError::VectorMapB2DestinationProfileUnsupported);
    }
    Ok((function, managed))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BorrowedFactoryProjection {
    pub logical_owner: ManagedMapLogicalAtomId,
    pub borrow_root: BorrowRoot,
    pub borrow_identity: FactoryBorrowIdentity,
    pub borrow_region: FactoryBorrowRegionIdentity,
    pub protocol_identity: StableFactoryProjectionProtocolIdentity,
    pub component_path: Box<[u16]>,
    pub machine_type: LirType,
    pub component_size: u32,
    pub required_alignment: u32,
    pub environment_ref_bits: u64,
    pub owner_live: bool,
    pub owner_cleanup_active: bool,
    pub borrow_live: bool,
    pub carries_cleanup_obligation: bool,
    pub active_destructive_operations: u32,
    pub version: u64,
}

impl BorrowedFactoryProjection {
    fn snapshot(&self) -> FactoryProjectionAuthoritySnapshot {
        FactoryProjectionAuthoritySnapshot {
            logical_owner: self.logical_owner,
            borrow_root: self.borrow_root,
            borrow_identity: self.borrow_identity,
            borrow_region: self.borrow_region,
            protocol_identity: self.protocol_identity,
            component_path: self.component_path.clone(),
            machine_type: self.machine_type,
            component_size: self.component_size,
            required_alignment: self.required_alignment,
            environment_ref_bits: self.environment_ref_bits,
            owner_live: self.owner_live,
            owner_cleanup_active: self.owner_cleanup_active,
            borrow_live: self.borrow_live,
            carries_cleanup_obligation: self.carries_cleanup_obligation,
            active_destructive_operations: self.active_destructive_operations,
            version: self.version,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct FactoryProjectionAuthoritySnapshot {
    logical_owner: ManagedMapLogicalAtomId,
    borrow_root: BorrowRoot,
    borrow_identity: FactoryBorrowIdentity,
    borrow_region: FactoryBorrowRegionIdentity,
    protocol_identity: StableFactoryProjectionProtocolIdentity,
    component_path: Box<[u16]>,
    machine_type: LirType,
    component_size: u32,
    required_alignment: u32,
    environment_ref_bits: u64,
    owner_live: bool,
    owner_cleanup_active: bool,
    borrow_live: bool,
    carries_cleanup_obligation: bool,
    active_destructive_operations: u32,
    version: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct FactoryBorrowTransactionLease {
    pub transaction: RetainedOutputMapTransactionId,
    logical_owner: ManagedMapLogicalAtomId,
    borrow_root: BorrowRoot,
    borrow_identity: FactoryBorrowIdentity,
    borrow_region: FactoryBorrowRegionIdentity,
    projection_protocol: StableFactoryProjectionProtocolIdentity,
    projection_version: u64,
}

fn validate_factory_projection(
    projection: &BorrowedFactoryProjection,
    plan: &RetainedOutputMapPlan,
) -> Result<(), RetainedOutputMapError> {
    plan.factory_contract
        .validate_exact(&plan.destination_managed_component)?;
    if !matches!(projection.borrow_root, BorrowRoot::OwnedAtom(_))
        || projection.protocol_identity != plan.factory_contract.factory_projection_protocol
        || projection.component_path != plan.factory_contract.destination_path
        || projection.machine_type != LirType::EnvironmentRef
        || projection.component_size != plan.destination_managed_component.component_size
        || projection.required_alignment != plan.destination_managed_component.required_alignment
    {
        return Err(RetainedOutputMapError::InvalidFactoryProjection);
    }
    if !projection.owner_live
        || !projection.owner_cleanup_active
        || !projection.borrow_live
        || projection.active_destructive_operations != 0
    {
        return Err(RetainedOutputMapError::FactoryBorrowNotLive);
    }
    if projection.carries_cleanup_obligation {
        return Err(RetainedOutputMapError::FactoryBorrowCarriesCleanup);
    }
    Ok(())
}

#[derive(Debug)]
pub struct PreparedRetainedOutputMap {
    plan: StableRetainedOutputMapPlanFingerprint,
    source_snapshot: TrivialVectorAuthoritySnapshot,
    source_successor_version: u64,
    projection_snapshot: FactoryProjectionAuthoritySnapshot,
    length: u32,
    destination_allocation: CheckedVectorMapAllocation,
    destination_allocation_proof: PublishedVectorAllocationProof,
    lease: FactoryBorrowTransactionLease,
    abort_domain: PreparedRetainedOutputAbortDomain,
}

impl PreparedRetainedOutputMap {
    pub fn destination_allocation(&self) -> CheckedVectorMapAllocation {
        self.destination_allocation
    }

    pub fn destination_allocation_proof(&self) -> &PublishedVectorAllocationProof {
        &self.destination_allocation_proof
    }

    pub fn destination_range(&self) -> AddressRange {
        self.destination_allocation_proof.complete_allocation()
    }

    pub fn transaction(&self) -> RetainedOutputMapTransactionId {
        self.lease.transaction
    }

    pub fn abandon(
        self,
        source: &PublishedTrivialVectorAuthority,
        projection: &BorrowedFactoryProjection,
    ) -> Result<(), RetainedOutputMapError> {
        validate_prepared_authority(&self, source, projection)?;
        Ok(())
    }
}

/// Implements `impl:COLL-VECTOR-RETAINED-OUTPUT-MAP-PREFLIGHT`.
/// Validates `impl:COLL-VECTOR-RETAINED-OUTPUT-MAP-PREFLIGHT-VALIDATOR`.
pub fn prepare_retained_output_map(
    source: &PublishedTrivialVectorAuthority,
    projection: &BorrowedFactoryProjection,
    plan: &RetainedOutputMapPlan,
    target: &SelectedTarget,
    destination_base: u64,
    allocator_limit: u64,
) -> Result<PreparedRetainedOutputMap, RetainedOutputMapError> {
    if source.state != TrivialVectorAuthorityState::Published
        || !source.unique_owner
        || source.active_interior_borrows != 0
        || source.active_destructive_operations != 0
        || source.vector_identity != plan.source_vector_identity
        || source.layout_fingerprint != plan.source_element.layout_fingerprint
    {
        return Err(RetainedOutputMapError::RetainedOutputSourceRejected);
    }
    validate_factory_projection(projection, plan)?;
    let source_successor_version = source
        .version
        .checked_add(1)
        .ok_or(RetainedOutputMapError::RetainedAuthorityVersionExhausted)?;
    let length = u32::try_from(source.length)
        .map_err(|_| RetainedOutputMapError::RetainedOutputDestinationAllocationRejected)?;
    let destination_element = synthetic_managed_destination_element(plan);
    let destination_allocation = checked_destination_map_allocation(
        source.length,
        &destination_element,
        target.layout(),
        allocator_limit,
        u32::MAX.into(),
    )
    .map_err(|_| RetainedOutputMapError::RetainedOutputDestinationAllocationRejected)?;
    source
        .allocation
        .validate_integrity(target)
        .map_err(|_| RetainedOutputMapError::RetainedOutputSourceRejected)?;
    let destination_allocation_proof = PublishedVectorAllocationProof::new(
        destination_base,
        source.length,
        destination_element.element_size,
        destination_element.element_stride,
        destination_element.element_alignment,
        target,
        allocator_limit,
    )
    .map_err(|_| RetainedOutputMapError::RetainedOutputDestinationAllocationRejected)?;
    validate_disjoint_live_allocation_proofs(
        &source.allocation,
        &destination_allocation_proof,
        target,
    )
    .map_err(|_| RetainedOutputMapError::RetainedOutputAllocationOverlap)?;
    validate_complete_address_domains(source, &destination_allocation_proof, plan, target)?;
    let transaction =
        RetainedOutputMapTransactionId(plan.stable_fingerprint.0.0[0] ^ source.version);
    let lease = FactoryBorrowTransactionLease {
        transaction,
        logical_owner: projection.logical_owner,
        borrow_root: projection.borrow_root,
        borrow_identity: projection.borrow_identity,
        borrow_region: projection.borrow_region,
        projection_protocol: projection.protocol_identity,
        projection_version: projection.version,
    };
    let abort_plan = derive_retained_output_abort_plan(plan)?;
    let abort_domain = prepare_complete_retained_output_abort_domain(
        &abort_plan,
        transaction,
        length,
        &destination_allocation_proof,
        target,
    )?;
    Ok(PreparedRetainedOutputMap {
        plan: plan.stable_fingerprint,
        source_snapshot: source.snapshot(),
        source_successor_version,
        projection_snapshot: projection.snapshot(),
        length,
        destination_allocation,
        destination_allocation_proof,
        lease,
        abort_domain,
    })
}

fn validate_complete_address_domains(
    source: &PublishedTrivialVectorAuthority,
    destination: &PublishedVectorAllocationProof,
    plan: &RetainedOutputMapPlan,
    target: &SelectedTarget,
) -> Result<(), RetainedOutputMapError> {
    source
        .allocation
        .validate_integrity(target)
        .map_err(|_| RetainedOutputMapError::RetainedOutputDestinationAllocationRejected)?;
    destination
        .validate_integrity(target)
        .map_err(|_| RetainedOutputMapError::RetainedOutputDestinationAllocationRejected)?;
    if source.length > 0 {
        let final_index = source.length - 1;
        for component in plan.source_element.components.iter() {
            source
                .allocation
                .checked_component_address(
                    final_index,
                    component.physical_offset,
                    component.component_size,
                    component.required_alignment,
                )
                .map_err(|_| RetainedOutputMapError::RetainedOutputDestinationAllocationRejected)?;
        }
        destination
            .checked_component_address(
                final_index,
                plan.destination_function_component.offset,
                target.layout().pointer_size,
                plan.destination_function_component.alignment,
            )
            .map_err(|_| RetainedOutputMapError::RetainedOutputDestinationAllocationRejected)?;
        destination
            .checked_component_address(
                final_index,
                plan.destination_managed_component.physical_offset,
                plan.destination_managed_component.component_size,
                plan.destination_managed_component.required_alignment,
            )
            .map_err(|_| RetainedOutputMapError::RetainedOutputDestinationAllocationRejected)?;
    }
    Ok(())
}

fn validate_prepared_authority(
    prepared: &PreparedRetainedOutputMap,
    source: &PublishedTrivialVectorAuthority,
    projection: &BorrowedFactoryProjection,
) -> Result<(), RetainedOutputMapError> {
    if prepared.source_snapshot != source.snapshot()
        || prepared.length as u64 != source.length
        || source.state != TrivialVectorAuthorityState::Published
        || prepared.projection_snapshot != projection.snapshot()
        || prepared.lease.logical_owner != projection.logical_owner
        || prepared.lease.borrow_root != projection.borrow_root
        || prepared.lease.borrow_identity != projection.borrow_identity
        || prepared.lease.borrow_region != projection.borrow_region
        || prepared.lease.projection_protocol != projection.protocol_identity
        || prepared.lease.projection_version != projection.version
        || !projection.owner_live
        || !projection.borrow_live
    {
        return Err(RetainedOutputMapError::StalePreparedRetainedOutputMap);
    }
    Ok(())
}

#[derive(Debug)]
pub struct PreparedRetainedOutputElementCommit {
    plan: StableRetainedOutputMapPlanFingerprint,
    transaction: RetainedOutputMapTransactionId,
    index: u32,
    expected_source_prefix: u32,
    expected_destination_prefix: u32,
    expected_retained_count: u32,
    factory_owner: ManagedMapLogicalAtomId,
    factory_borrow: FactoryBorrowIdentity,
    factory_region: FactoryBorrowRegionIdentity,
}

impl PreparedRetainedOutputElementCommit {
    pub fn abandon(self) {}
}

#[allow(clippy::too_many_arguments)]
pub fn prepare_retained_output_element_commit(
    plan: &RetainedOutputMapPlan,
    lease: &FactoryBorrowTransactionLease,
    projection: &BorrowedFactoryProjection,
    index: u32,
    length: u32,
    source_prefix: u32,
    destination_prefix: u32,
    retained_count: u32,
) -> Result<PreparedRetainedOutputElementCommit, RetainedOutputMapError> {
    validate_factory_projection(projection, plan)?;
    if index >= length
        || source_prefix != index
        || destination_prefix != index
        || retained_count != index
        || lease.logical_owner != projection.logical_owner
        || lease.borrow_root != projection.borrow_root
        || lease.borrow_identity != projection.borrow_identity
        || lease.borrow_region != projection.borrow_region
        || lease.projection_version != projection.version
    {
        return Err(RetainedOutputMapError::InvalidRetainedOutputPrefix);
    }
    Ok(PreparedRetainedOutputElementCommit {
        plan: plan.stable_fingerprint,
        transaction: lease.transaction,
        index,
        expected_source_prefix: source_prefix,
        expected_destination_prefix: destination_prefix,
        expected_retained_count: retained_count,
        factory_owner: projection.logical_owner,
        factory_borrow: projection.borrow_identity,
        factory_region: projection.borrow_region,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RetainedOutputMapEvent {
    DestinationAllocated,
    FactoryBorrowLeaseAcquired {
        transaction: RetainedOutputMapTransactionId,
        factory_owner: ManagedMapLogicalAtomId,
        borrow: FactoryBorrowIdentity,
        region: FactoryBorrowRegionIdentity,
    },
    SourceI64Loaded {
        index: u32,
        value: i64,
    },
    CodeMapperFunctionRefProduced {
        index: u32,
        function_ref_bits: u64,
    },
    FactoryEnvironmentProjectionObtained {
        index: u32,
        factory_owner: ManagedMapLogicalAtomId,
        borrow: FactoryBorrowIdentity,
    },
    BorrowedCallableCandidateAssembled {
        index: u32,
    },
    FactoryLineageValidated {
        index: u32,
        region: FactoryBorrowRegionIdentity,
    },
    EnvironmentRetained {
        index: u32,
        retain_ordinal: u32,
        destination_atom: ManagedMapLogicalAtomId,
        operation: ManagedElementRetainOperationIdentity,
    },
    DestinationElementOwnershipPublished {
        index: u32,
        destination_atom: ManagedMapLogicalAtomId,
    },
    SourceElementConsumed {
        index: u32,
    },
    TriplePrefixAdvanced {
        source_consumed_prefix: u32,
        destination_initialized_prefix: u32,
        retained_output_count: u32,
    },
    SourceAllocationFreed,
    DestinationPublished,
    FactoryBorrowLeaseReleased {
        transaction: RetainedOutputMapTransactionId,
    },
    RetainedOutputAbortStarted {
        prefix: u32,
    },
    DestinationPrefixReleasedOnAbort {
        index: u32,
        destination_atom: ManagedMapLogicalAtomId,
    },
    DestinationAllocationFreedOnAbort,
    SourceAllocationFreedOnAbort,
    FactoryBorrowLeaseReleasedOnAbort {
        transaction: RetainedOutputMapTransactionId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LegalRetainedOutputMapInstruction {
    AcquireFactoryBorrowLease,
    AllocateDestination,
    LoadSourceI64 { index: u32 },
    EvaluateCodeMapper { index: u32 },
    ValidateCodeMapperResult { index: u32 },
    ObtainFactoryEnvironment { index: u32 },
    AssembleBorrowedCallable { index: u32 },
    ValidateFactoryLineage { index: u32 },
    RetainEnvironment { index: u32 },
    StoreFunctionRef { index: u32 },
    StoreEnvironmentRef { index: u32 },
    PublishDestinationOwnership { index: u32 },
    AdvanceTriplePrefix { index: u32 },
    FreeSourceAllocation,
    PublishDestination,
    ReleaseFactoryBorrowLease,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegalizedRetainedOutputMap {
    pub plan: StableRetainedOutputMapPlanFingerprint,
    pub length: u32,
    pub instructions: Box<[LegalRetainedOutputMapInstruction]>,
}

pub fn legalize_retained_output_map(
    plan: &RetainedOutputMapPlan,
    length: u32,
) -> LegalizedRetainedOutputMap {
    let mut instructions = vec![
        LegalRetainedOutputMapInstruction::AcquireFactoryBorrowLease,
        LegalRetainedOutputMapInstruction::AllocateDestination,
    ];
    for index in 0..length {
        instructions.extend([
            LegalRetainedOutputMapInstruction::LoadSourceI64 { index },
            LegalRetainedOutputMapInstruction::EvaluateCodeMapper { index },
            LegalRetainedOutputMapInstruction::ValidateCodeMapperResult { index },
            LegalRetainedOutputMapInstruction::ObtainFactoryEnvironment { index },
            LegalRetainedOutputMapInstruction::AssembleBorrowedCallable { index },
            LegalRetainedOutputMapInstruction::ValidateFactoryLineage { index },
            LegalRetainedOutputMapInstruction::RetainEnvironment { index },
            LegalRetainedOutputMapInstruction::StoreFunctionRef { index },
            LegalRetainedOutputMapInstruction::StoreEnvironmentRef { index },
            LegalRetainedOutputMapInstruction::PublishDestinationOwnership { index },
            LegalRetainedOutputMapInstruction::AdvanceTriplePrefix { index },
        ]);
    }
    instructions.extend([
        LegalRetainedOutputMapInstruction::FreeSourceAllocation,
        LegalRetainedOutputMapInstruction::PublishDestination,
        LegalRetainedOutputMapInstruction::ReleaseFactoryBorrowLease,
    ]);
    LegalizedRetainedOutputMap {
        plan: plan.stable_fingerprint,
        length,
        instructions: instructions.into_boxed_slice(),
    }
}

/// Validates `impl:COLL-VECTOR-RETAINED-OUTPUT-MAP-LIR-VALIDATOR`.
pub fn validate_legalized_retained_output_map(
    plan: &RetainedOutputMapPlan,
    legalized: &LegalizedRetainedOutputMap,
) -> Result<(), RetainedOutputMapError> {
    if legalized.plan != plan.stable_fingerprint
        || legalized.instructions
            != legalize_retained_output_map(plan, legalized.length).instructions
    {
        return Err(RetainedOutputMapError::InvalidRetainedOutputSchedule);
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetainedOutputMapExecution {
    pub destination: PublishedManagedMapDestination,
    pub events: Box<[RetainedOutputMapEvent]>,
    pub stable_trace_identity: StableCandidateFingerprint,
    pub source_consumed_prefix: u32,
    pub destination_initialized_prefix: u32,
    pub retained_output_count: u32,
    pub retains: u32,
    pub source_releases: u32,
    pub lease_released: bool,
}

#[derive(Debug)]
struct PreparedRetainedOutputSuccess {
    source_successor_version: u64,
    destination: PublishedManagedMapDestination,
    events: Box<[RetainedOutputMapEvent]>,
    stable_trace_identity: StableCandidateFingerprint,
    length: u32,
}

fn prepare_retained_output_success(
    prepared: PreparedRetainedOutputMap,
    source: &PublishedTrivialVectorAuthority,
    projection: &BorrowedFactoryProjection,
    plan: &RetainedOutputMapPlan,
    legalized: &LegalizedRetainedOutputMap,
    source_values: &[TrivialVectorElementValue],
) -> Result<PreparedRetainedOutputSuccess, RetainedOutputMapError> {
    validate_prepared_authority(&prepared, source, projection)?;
    if prepared.plan != plan.stable_fingerprint
        || legalized.length != prepared.length
        || source_values.len() != prepared.length as usize
        || source_values
            .iter()
            .any(|value| value.components.len() != 1)
    {
        return Err(RetainedOutputMapError::RetainedOutputSourceValueMismatch);
    }
    validate_legalized_retained_output_map(plan, legalized)?;
    let mut events = vec![
        RetainedOutputMapEvent::FactoryBorrowLeaseAcquired {
            transaction: prepared.lease.transaction,
            factory_owner: projection.logical_owner,
            borrow: projection.borrow_identity,
            region: projection.borrow_region,
        },
        RetainedOutputMapEvent::DestinationAllocated,
    ];
    let mut children = Vec::with_capacity(source_values.len());
    let mut destination_atoms = BTreeSet::new();
    for (index, value) in source_values.iter().enumerate() {
        let index = u32::try_from(index)
            .map_err(|_| RetainedOutputMapError::InvalidRetainedOutputPrefix)?;
        let token = prepare_retained_output_element_commit(
            plan,
            &prepared.lease,
            projection,
            index,
            prepared.length,
            index,
            index,
            index,
        )?;
        if token.plan != plan.stable_fingerprint
            || token.transaction != prepared.lease.transaction
            || token.index != index
            || token.expected_source_prefix != index
            || token.expected_destination_prefix != index
            || token.expected_retained_count != index
            || token.factory_owner != projection.logical_owner
            || token.factory_borrow != projection.borrow_identity
            || token.factory_region != projection.borrow_region
        {
            return Err(RetainedOutputMapError::StalePreparedRetainedOutputElement);
        }
        let input = value.components[0];
        events.push(RetainedOutputMapEvent::SourceI64Loaded {
            index,
            value: input,
        });
        let function_ref_bits = plan.code_mapper.apply(input);
        events.push(RetainedOutputMapEvent::CodeMapperFunctionRefProduced {
            index,
            function_ref_bits,
        });
        events.push(
            RetainedOutputMapEvent::FactoryEnvironmentProjectionObtained {
                index,
                factory_owner: projection.logical_owner,
                borrow: projection.borrow_identity,
            },
        );
        events.push(RetainedOutputMapEvent::BorrowedCallableCandidateAssembled { index });
        validate_factory_projection(projection, plan)?;
        events.push(RetainedOutputMapEvent::FactoryLineageValidated {
            index,
            region: projection.borrow_region,
        });
        let destination_atom = retained_destination_atom(prepared.lease.transaction, index);
        if !destination_atoms.insert(destination_atom) {
            return Err(RetainedOutputMapError::InvalidRetainedOutputOwnershipBalance);
        }
        children.push(ManagedDestinationChild {
            atom: destination_atom,
            lineage_source_atom: projection.logical_owner,
            function_ref_bits,
            environment_ref_bits: projection.environment_ref_bits,
            cleanup_active: true,
        });
        events.push(RetainedOutputMapEvent::EnvironmentRetained {
            index,
            retain_ordinal: index,
            destination_atom,
            operation: plan.factory_contract.retain_operation,
        });
        events.push(
            RetainedOutputMapEvent::DestinationElementOwnershipPublished {
                index,
                destination_atom,
            },
        );
        events.push(RetainedOutputMapEvent::SourceElementConsumed { index });
        let next = index
            .checked_add(1)
            .ok_or(RetainedOutputMapError::InvalidRetainedOutputPrefix)?;
        events.push(RetainedOutputMapEvent::TriplePrefixAdvanced {
            source_consumed_prefix: next,
            destination_initialized_prefix: next,
            retained_output_count: next,
        });
    }
    if children.len() != prepared.length as usize
        || children.iter().any(|child| !child.cleanup_active)
    {
        return Err(RetainedOutputMapError::InvalidRetainedOutputOwnershipBalance);
    }
    events.push(RetainedOutputMapEvent::SourceAllocationFreed);
    events.push(RetainedOutputMapEvent::DestinationPublished);
    events.push(RetainedOutputMapEvent::FactoryBorrowLeaseReleased {
        transaction: prepared.lease.transaction,
    });
    let stable_trace_identity = stable_trace_identity(&events);
    Ok(PreparedRetainedOutputSuccess {
        source_successor_version: prepared.source_successor_version,
        destination: PublishedManagedMapDestination {
            vector_identity: plan.destination_vector_identity,
            layout_fingerprint: plan.destination_layout_fingerprint,
            ownership_plan_fingerprint: Some(plan.destination_ownership_plan_fingerprint),
            drop_glue: Some(plan.destination_drop_glue),
            allocation: prepared.destination_allocation_proof,
            values: ManagedMapDestinationValues::Managed(children.into_boxed_slice()),
            published: true,
        },
        events: events.into_boxed_slice(),
        stable_trace_identity,
        length: prepared.length,
    })
}

fn commit_retained_output_success(
    prepared: PreparedRetainedOutputSuccess,
    source: &mut PublishedTrivialVectorAuthority,
) -> RetainedOutputMapExecution {
    source.state = TrivialVectorAuthorityState::Mapping;
    source.state = TrivialVectorAuthorityState::Destroyed;
    source.version = prepared.source_successor_version;
    RetainedOutputMapExecution {
        destination: prepared.destination,
        events: prepared.events,
        stable_trace_identity: prepared.stable_trace_identity,
        source_consumed_prefix: prepared.length,
        destination_initialized_prefix: prepared.length,
        retained_output_count: prepared.length,
        retains: prepared.length,
        source_releases: 0,
        lease_released: true,
    }
}

/// Implements `impl:COLL-VECTOR-RETAINED-OUTPUT-MAP-EXECUTION`.
/// Validates `impl:COLL-VECTOR-RETAINED-OUTPUT-MAP-EXECUTION-VALIDATOR`.
pub fn execute_legalized_retained_output_map(
    prepared: PreparedRetainedOutputMap,
    source: &mut PublishedTrivialVectorAuthority,
    projection: &BorrowedFactoryProjection,
    plan: &RetainedOutputMapPlan,
    legalized: &LegalizedRetainedOutputMap,
    source_values: &[TrivialVectorElementValue],
) -> Result<RetainedOutputMapExecution, RetainedOutputMapError> {
    let success = prepare_retained_output_success(
        prepared,
        source,
        projection,
        plan,
        legalized,
        source_values,
    )?;
    Ok(commit_retained_output_success(success, source))
}

pub fn execute_abstract_retained_output_map(
    prepared: PreparedRetainedOutputMap,
    source: &mut PublishedTrivialVectorAuthority,
    projection: &BorrowedFactoryProjection,
    plan: &RetainedOutputMapPlan,
    source_values: &[TrivialVectorElementValue],
) -> Result<RetainedOutputMapExecution, RetainedOutputMapError> {
    let legalized = legalize_retained_output_map(plan, prepared.length);
    execute_legalized_retained_output_map(
        prepared,
        source,
        projection,
        plan,
        &legalized,
        source_values,
    )
}

pub fn drop_retained_output_destination(
    destination: &mut PublishedManagedMapDestination,
    plan: &RetainedOutputMapPlan,
) -> Result<Box<[ManagedMapOwnershipEvent]>, RetainedOutputMapError> {
    drop_managed_map_destination_with_identity(
        destination,
        plan.destination_vector_identity,
        plan.destination_layout_fingerprint,
        Some(plan.destination_ownership_plan_fingerprint),
        Some(plan.destination_drop_glue),
    )
    .map_err(|error| match error {
        ManagedConsumedMapError::ManagedDestinationDropMismatch => {
            RetainedOutputMapError::RetainedOutputDestinationDropMismatch
        }
        _ => RetainedOutputMapError::RetainedOutputDestinationDropMismatch,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactoryLeaseCfgAction {
    EnterMap,
    UseLease,
    CallerBorrowEnd,
    DestroyFactoryOwner,
    ConsumeFactoryOwner,
    MutateFactoryComponent,
    SuccessTerminal,
    AbortTerminal,
}

/// Implements `impl:COLL-VECTOR-RETAINED-OUTPUT-FACTORY-LEASE`.
/// Validates `impl:COLL-VECTOR-RETAINED-OUTPUT-FACTORY-LEASE-VALIDATOR`.
pub fn validate_factory_lease_paths(
    paths: &[Box<[FactoryLeaseCfgAction]>],
) -> Result<(), RetainedOutputMapError> {
    if paths.is_empty() {
        return Err(RetainedOutputMapError::FactoryLeaseLivenessViolation);
    }
    for path in paths {
        let mut lease_active = false;
        let mut terminal_count = 0_u32;
        for action in path.iter().copied() {
            match action {
                FactoryLeaseCfgAction::EnterMap if !lease_active && terminal_count == 0 => {
                    lease_active = true;
                }
                FactoryLeaseCfgAction::UseLease if lease_active => {}
                FactoryLeaseCfgAction::SuccessTerminal | FactoryLeaseCfgAction::AbortTerminal
                    if lease_active =>
                {
                    lease_active = false;
                    terminal_count += 1;
                }
                FactoryLeaseCfgAction::CallerBorrowEnd if !lease_active && terminal_count == 1 => {}
                FactoryLeaseCfgAction::CallerBorrowEnd
                | FactoryLeaseCfgAction::DestroyFactoryOwner
                | FactoryLeaseCfgAction::ConsumeFactoryOwner
                | FactoryLeaseCfgAction::MutateFactoryComponent
                    if lease_active =>
                {
                    return Err(RetainedOutputMapError::FactoryLeaseLivenessViolation);
                }
                _ => return Err(RetainedOutputMapError::FactoryLeaseLivenessViolation),
            }
        }
        if lease_active || terminal_count != 1 {
            return Err(RetainedOutputMapError::FactoryLeaseLivenessViolation);
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetainedOutputAbortLoopComparison {
    StrictLessThan,
    LessThanOrEqual,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LegalRetainedOutputAbortInstruction {
    BeginExclusivePrefixLoop {
        upper_bound: u32,
        comparison: RetainedOutputAbortLoopComparison,
    },
    ReleaseDestinationElement {
        index: u32,
    },
    FreeDestinationAllocation,
    FreeSourceAllocation,
    ReleaseFactoryBorrowLease,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegalizedRetainedOutputAbort {
    pub plan: StableRetainedOutputMapPlanFingerprint,
    pub prefix: u32,
    pub instructions: Box<[LegalRetainedOutputAbortInstruction]>,
}

pub fn legalize_retained_output_abort(
    plan: &RetainedOutputMapPlan,
    prefix: u32,
) -> LegalizedRetainedOutputAbort {
    let mut instructions = vec![
        LegalRetainedOutputAbortInstruction::BeginExclusivePrefixLoop {
            upper_bound: prefix,
            comparison: RetainedOutputAbortLoopComparison::StrictLessThan,
        },
    ];
    for index in 0..prefix {
        instructions.push(LegalRetainedOutputAbortInstruction::ReleaseDestinationElement { index });
    }
    instructions.extend([
        LegalRetainedOutputAbortInstruction::FreeDestinationAllocation,
        LegalRetainedOutputAbortInstruction::FreeSourceAllocation,
        LegalRetainedOutputAbortInstruction::ReleaseFactoryBorrowLease,
    ]);
    LegalizedRetainedOutputAbort {
        plan: plan.stable_fingerprint,
        prefix,
        instructions: instructions.into_boxed_slice(),
    }
}

pub fn validate_legalized_retained_output_abort(
    plan: &RetainedOutputMapPlan,
    legalized: &LegalizedRetainedOutputAbort,
) -> Result<(), RetainedOutputMapError> {
    if legalized.plan != plan.stable_fingerprint
        || legalized.instructions
            != legalize_retained_output_abort(plan, legalized.prefix).instructions
    {
        return Err(RetainedOutputMapError::InvalidRetainedOutputAbortSchedule);
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetainedOutputAbortPlan {
    pub destination_layout_fingerprint: StableVectorElementLayoutFingerprint,
    pub destination_ownership_plan_fingerprint: StableVectorElementOwnershipPlanFingerprint,
    pub destination_drop_glue: VectorElementDropGlueIdentity,
    pub destination_stride: u32,
    pub destination_managed_component: ManagedElementComponentPlan,
    pub release_operation: ManagedElementDropOperationIdentity,
    pub source_has_managed_cleanup_domain: bool,
}

/// Implements `impl:COLL-VECTOR-RETAINED-OUTPUT-ABORT-PLAN`.
/// Validates `impl:COLL-VECTOR-RETAINED-OUTPUT-ABORT-PLAN-VALIDATOR`.
pub fn derive_retained_output_abort_plan(
    plan: &RetainedOutputMapPlan,
) -> Result<RetainedOutputAbortPlan, RetainedOutputMapError> {
    plan.factory_contract
        .validate_exact(&plan.destination_managed_component)?;
    let abort = RetainedOutputAbortPlan {
        destination_layout_fingerprint: plan.destination_layout_fingerprint,
        destination_ownership_plan_fingerprint: plan.destination_ownership_plan_fingerprint,
        destination_drop_glue: plan.destination_drop_glue,
        destination_stride: plan.destination_stride,
        destination_managed_component: plan.destination_managed_component.clone(),
        release_operation: plan.factory_contract.release_operation,
        source_has_managed_cleanup_domain: false,
    };
    validate_retained_output_abort_plan(plan, &abort)?;
    Ok(abort)
}

pub fn validate_retained_output_abort_plan(
    plan: &RetainedOutputMapPlan,
    abort: &RetainedOutputAbortPlan,
) -> Result<(), RetainedOutputMapError> {
    if abort.destination_layout_fingerprint != plan.destination_layout_fingerprint
        || abort.destination_ownership_plan_fingerprint
            != plan.destination_ownership_plan_fingerprint
        || abort.destination_drop_glue != plan.destination_drop_glue
        || abort.destination_stride != plan.destination_stride
        || abort.destination_managed_component != plan.destination_managed_component
        || abort.release_operation != ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1
        || abort.source_has_managed_cleanup_domain
    {
        return Err(RetainedOutputMapError::RetainedOutputAbortPlanMismatch);
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedRetainedOutputAbortRelease {
    pub index: u32,
    pub destination_atom: ManagedMapLogicalAtomId,
    pub address: u64,
    pub component_path: Box<[u16]>,
    pub machine_type: LirType,
    pub width: u32,
    pub alignment: u32,
    pub release_operation: ManagedElementDropOperationIdentity,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PreparedRetainedOutputAbortCleanup {
    plan: StableRetainedOutputMapPlanFingerprint,
    transaction: RetainedOutputMapTransactionId,
    source_version: u64,
    source_successor_version: u64,
    projection_version: u64,
    factory_owner: ManagedMapLogicalAtomId,
    factory_borrow: FactoryBorrowIdentity,
    factory_region: FactoryBorrowRegionIdentity,
    prefix: u32,
    length: u32,
    domain: PreparedRetainedOutputAbortDomain,
    source_range: AddressRange,
    destination_range: AddressRange,
}

#[derive(Debug, PartialEq, Eq)]
struct PreparedRetainedOutputAbortDomain {
    releases: Box<[PreparedRetainedOutputAbortRelease]>,
    length: u32,
}

fn prepare_complete_retained_output_abort_domain(
    abort: &RetainedOutputAbortPlan,
    transaction: RetainedOutputMapTransactionId,
    length: u32,
    destination_allocation: &PublishedVectorAllocationProof,
    target: &SelectedTarget,
) -> Result<PreparedRetainedOutputAbortDomain, RetainedOutputMapError> {
    destination_allocation
        .validate_integrity(target)
        .map_err(|_| RetainedOutputMapError::RetainedOutputAbortPreflightFailed)?;
    let component = &abort.destination_managed_component;
    if component.semantic_path.as_ref() != [1]
        || component.machine_type != LirType::EnvironmentRef
        || component.ownership_class != OwnershipClass::Managed
        || component.component_size != target.layout().pointer_size
        || component.required_alignment != target.layout().pointer_alignment
        || component.drop_operation != abort.release_operation
    {
        return Err(RetainedOutputMapError::RetainedOutputAbortPreflightFailed);
    }
    let mut releases = Vec::with_capacity(length as usize);
    for index in 0..length {
        let address = destination_allocation
            .checked_component_address(
                u64::from(index),
                component.physical_offset,
                component.component_size,
                component.required_alignment,
            )
            .map_err(|_| RetainedOutputMapError::RetainedOutputAbortPreflightFailed)?;
        releases.push(PreparedRetainedOutputAbortRelease {
            index,
            destination_atom: retained_destination_atom(transaction, index),
            address,
            component_path: component.semantic_path.clone(),
            machine_type: component.machine_type,
            width: component.component_size,
            alignment: component.required_alignment,
            release_operation: component.drop_operation,
        });
    }
    Ok(PreparedRetainedOutputAbortDomain {
        releases: releases.into_boxed_slice(),
        length,
    })
}

#[allow(clippy::too_many_arguments)]
fn instantiate_retained_output_abort_cleanup(
    plan: &RetainedOutputMapPlan,
    abort: &RetainedOutputAbortPlan,
    legalized: &LegalizedRetainedOutputAbort,
    lease: &FactoryBorrowTransactionLease,
    source: &PublishedTrivialVectorAuthority,
    projection: &BorrowedFactoryProjection,
    destination_prefix: &[ManagedDestinationChild],
    source_consumed_prefix: u32,
    destination_initialized_prefix: u32,
    retained_output_count: u32,
    destination_allocation: &PublishedVectorAllocationProof,
    domain: PreparedRetainedOutputAbortDomain,
) -> Result<PreparedRetainedOutputAbortCleanup, RetainedOutputMapError> {
    validate_retained_output_abort_plan(plan, abort)?;
    validate_legalized_retained_output_abort(plan, legalized)?;
    validate_factory_projection(projection, plan)?;
    let length = u32::try_from(source.length)
        .map_err(|_| RetainedOutputMapError::RetainedOutputAbortPreflightFailed)?;
    let prefix = retained_output_count;
    if domain.length != length
        || source.state != TrivialVectorAuthorityState::Mapping
        || source_consumed_prefix != prefix
        || destination_initialized_prefix != prefix
        || legalized.prefix != prefix
        || prefix > length
        || destination_prefix.len() != prefix as usize
        || lease.logical_owner != projection.logical_owner
        || lease.borrow_root != projection.borrow_root
        || lease.borrow_identity != projection.borrow_identity
        || lease.borrow_region != projection.borrow_region
        || lease.projection_version != projection.version
        || domain
            .releases
            .get(..prefix as usize)
            .is_none_or(|releases| {
                releases.iter().zip(destination_prefix).enumerate().any(
                    |(index, (release, child))| {
                        release.index != index as u32
                            || release.destination_atom != child.atom
                            || !child.cleanup_active
                            || child.lineage_source_atom != projection.logical_owner
                    },
                )
            })
    {
        return Err(RetainedOutputMapError::RetainedOutputAbortPreflightFailed);
    }
    let source_successor_version = source
        .version
        .checked_add(1)
        .ok_or(RetainedOutputMapError::RetainedAuthorityVersionExhausted)?;
    Ok(PreparedRetainedOutputAbortCleanup {
        plan: plan.stable_fingerprint,
        transaction: lease.transaction,
        source_version: source.version,
        source_successor_version,
        projection_version: projection.version,
        factory_owner: projection.logical_owner,
        factory_borrow: projection.borrow_identity,
        factory_region: projection.borrow_region,
        prefix,
        length,
        domain,
        source_range: source.allocation.complete_allocation(),
        destination_range: destination_allocation.complete_allocation(),
    })
}

/// Implements `impl:COLL-VECTOR-RETAINED-OUTPUT-ABORT-PREFLIGHT`.
/// Validates `impl:COLL-VECTOR-RETAINED-OUTPUT-ABORT-PREFLIGHT-VALIDATOR`.
#[allow(clippy::too_many_arguments)]
pub fn prepare_retained_output_abort_cleanup(
    plan: &RetainedOutputMapPlan,
    abort: &RetainedOutputAbortPlan,
    legalized: &LegalizedRetainedOutputAbort,
    lease: &FactoryBorrowTransactionLease,
    source: &PublishedTrivialVectorAuthority,
    projection: &BorrowedFactoryProjection,
    destination_prefix: &[ManagedDestinationChild],
    source_consumed_prefix: u32,
    destination_initialized_prefix: u32,
    retained_output_count: u32,
    destination_allocation: &PublishedVectorAllocationProof,
    target: &SelectedTarget,
) -> Result<PreparedRetainedOutputAbortCleanup, RetainedOutputMapError> {
    validate_retained_output_abort_plan(plan, abort)?;
    validate_legalized_retained_output_abort(plan, legalized)?;
    let length = u32::try_from(source.length)
        .map_err(|_| RetainedOutputMapError::RetainedOutputAbortPreflightFailed)?;
    let domain = prepare_complete_retained_output_abort_domain(
        abort,
        lease.transaction,
        length,
        destination_allocation,
        target,
    )?;
    instantiate_retained_output_abort_cleanup(
        plan,
        abort,
        legalized,
        lease,
        source,
        projection,
        destination_prefix,
        source_consumed_prefix,
        destination_initialized_prefix,
        retained_output_count,
        destination_allocation,
        domain,
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetainedOutputAbortExecution {
    pub events: Box<[RetainedOutputMapEvent]>,
    pub stable_trace_identity: StableCandidateFingerprint,
    pub prefix: u32,
    pub retains_before_abort: u32,
    pub abort_releases: u32,
    pub source_releases: u32,
    pub destination_frees: u32,
    pub source_frees: u32,
    pub final_rc_delta: i64,
    pub lease_released: bool,
}

/// Implements `impl:COLL-VECTOR-RETAINED-OUTPUT-ABORT-CLEANUP`.
/// Validates `impl:COLL-VECTOR-RETAINED-OUTPUT-ABORT-CLEANUP-VALIDATOR`.
pub fn execute_retained_output_abort_cleanup(
    prepared: PreparedRetainedOutputAbortCleanup,
    source: &mut PublishedTrivialVectorAuthority,
    projection: &BorrowedFactoryProjection,
    plan: &RetainedOutputMapPlan,
    destination_prefix: &mut [ManagedDestinationChild],
) -> Result<RetainedOutputAbortExecution, RetainedOutputMapError> {
    if prepared.plan != plan.stable_fingerprint
        || prepared.source_version != source.version
        || prepared.projection_version != projection.version
        || prepared.factory_owner != projection.logical_owner
        || prepared.factory_borrow != projection.borrow_identity
        || prepared.factory_region != projection.borrow_region
        || prepared.length as u64 != source.length
        || prepared.prefix as usize != destination_prefix.len()
        || source.state != TrivialVectorAuthorityState::Mapping
        || source.allocation.complete_allocation() != prepared.source_range
    {
        return Err(RetainedOutputMapError::StalePreparedRetainedOutputAbort);
    }
    validate_factory_projection(projection, plan)?;
    // Validate the complete release ledger before the first mutation.
    let releases = &prepared.domain.releases[..prepared.prefix as usize];
    for (expected_index, release) in releases.iter().enumerate() {
        let child = destination_prefix
            .get(expected_index)
            .ok_or(RetainedOutputMapError::StalePreparedRetainedOutputAbort)?;
        if release.index != expected_index as u32
            || release.index >= prepared.prefix
            || release.destination_atom != child.atom
            || !child.cleanup_active
            || child.lineage_source_atom != projection.logical_owner
        {
            return Err(RetainedOutputMapError::StalePreparedRetainedOutputAbort);
        }
    }
    let abort_releases = u32::try_from(releases.len())
        .map_err(|_| RetainedOutputMapError::InvalidRetainedOutputPrefix)?;
    let final_rc_delta = i64::from(prepared.prefix) - i64::from(abort_releases);
    if final_rc_delta != 0 {
        return Err(RetainedOutputMapError::InvalidRetainedOutputOwnershipBalance);
    }
    let mut events = Vec::with_capacity(releases.len() + 4);
    events.push(RetainedOutputMapEvent::RetainedOutputAbortStarted {
        prefix: prepared.prefix,
    });
    for release in releases.iter() {
        events.push(RetainedOutputMapEvent::DestinationPrefixReleasedOnAbort {
            index: release.index,
            destination_atom: release.destination_atom,
        });
    }
    events.push(RetainedOutputMapEvent::DestinationAllocationFreedOnAbort);
    events.push(RetainedOutputMapEvent::SourceAllocationFreedOnAbort);
    events.push(RetainedOutputMapEvent::FactoryBorrowLeaseReleasedOnAbort {
        transaction: prepared.transaction,
    });
    let stable_trace_identity = stable_trace_identity(&events);
    let execution = RetainedOutputAbortExecution {
        events: events.into_boxed_slice(),
        stable_trace_identity,
        prefix: prepared.prefix,
        retains_before_abort: prepared.prefix,
        abort_releases,
        source_releases: 0,
        destination_frees: 1,
        source_frees: 1,
        final_rc_delta,
        lease_released: true,
    };
    Ok(commit_retained_output_abort(
        prepared,
        source,
        destination_prefix,
        execution,
    ))
}

fn commit_retained_output_abort(
    prepared: PreparedRetainedOutputAbortCleanup,
    source: &mut PublishedTrivialVectorAuthority,
    destination_prefix: &mut [ManagedDestinationChild],
    execution: RetainedOutputAbortExecution,
) -> RetainedOutputAbortExecution {
    // The complete ledger, report, balance, and successor version are fixed
    // before this first release. No ordinary failure edge remains below.
    for release in prepared.domain.releases[..prepared.prefix as usize].iter() {
        destination_prefix[release.index as usize].cleanup_active = false;
    }
    source.state = TrivialVectorAuthorityState::Destroyed;
    source.version = prepared.source_successor_version;
    let _destroyed_destination = prepared.destination_range;
    execution
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetainedOutputInjectedFailureResult {
    pub prefix: u32,
    pub committed_events: Box<[RetainedOutputMapEvent]>,
    pub abort: RetainedOutputAbortExecution,
}

/// Executes exactly `failure_index` complete retained-output commits and then
/// takes the internal abort path. Neither partial vector is exposed.
pub fn execute_retained_output_map_with_preparation_failure(
    prepared: PreparedRetainedOutputMap,
    source: &mut PublishedTrivialVectorAuthority,
    projection: &BorrowedFactoryProjection,
    plan: &RetainedOutputMapPlan,
    source_values: &[TrivialVectorElementValue],
    _target: &SelectedTarget,
    failure_index: u32,
) -> Result<RetainedOutputInjectedFailureResult, RetainedOutputMapError> {
    validate_prepared_authority(&prepared, source, projection)?;
    if prepared.plan != plan.stable_fingerprint
        || source_values.len() != prepared.length as usize
        || failure_index > prepared.length
        || source_values
            .iter()
            .any(|value| value.components.len() != 1)
    {
        return Err(RetainedOutputMapError::RetainedOutputFailureIndexOutOfBounds);
    }
    source.state = TrivialVectorAuthorityState::Mapping;
    let mut events = vec![
        RetainedOutputMapEvent::FactoryBorrowLeaseAcquired {
            transaction: prepared.lease.transaction,
            factory_owner: projection.logical_owner,
            borrow: projection.borrow_identity,
            region: projection.borrow_region,
        },
        RetainedOutputMapEvent::DestinationAllocated,
    ];
    let mut destination_prefix = Vec::new();
    let mut source_prefix = 0_u32;
    let mut destination_initialized_prefix = 0_u32;
    let mut retained_count = 0_u32;
    for index in 0..failure_index {
        let token = prepare_retained_output_element_commit(
            plan,
            &prepared.lease,
            projection,
            index,
            prepared.length,
            source_prefix,
            destination_initialized_prefix,
            retained_count,
        )?;
        if token.plan != plan.stable_fingerprint
            || token.transaction != prepared.lease.transaction
            || token.index != index
        {
            return Err(RetainedOutputMapError::StalePreparedRetainedOutputElement);
        }
        let input = source_values[index as usize].components[0];
        events.push(RetainedOutputMapEvent::SourceI64Loaded {
            index,
            value: input,
        });
        let function_ref_bits = plan.code_mapper.apply(input);
        events.push(RetainedOutputMapEvent::CodeMapperFunctionRefProduced {
            index,
            function_ref_bits,
        });
        events.push(
            RetainedOutputMapEvent::FactoryEnvironmentProjectionObtained {
                index,
                factory_owner: projection.logical_owner,
                borrow: projection.borrow_identity,
            },
        );
        events.push(RetainedOutputMapEvent::BorrowedCallableCandidateAssembled { index });
        validate_factory_projection(projection, plan)?;
        events.push(RetainedOutputMapEvent::FactoryLineageValidated {
            index,
            region: projection.borrow_region,
        });
        let destination_atom = retained_destination_atom(prepared.lease.transaction, index);
        destination_prefix.push(ManagedDestinationChild {
            atom: destination_atom,
            lineage_source_atom: projection.logical_owner,
            function_ref_bits,
            environment_ref_bits: projection.environment_ref_bits,
            cleanup_active: true,
        });
        events.push(RetainedOutputMapEvent::EnvironmentRetained {
            index,
            retain_ordinal: retained_count,
            destination_atom,
            operation: plan.factory_contract.retain_operation,
        });
        events.push(
            RetainedOutputMapEvent::DestinationElementOwnershipPublished {
                index,
                destination_atom,
            },
        );
        events.push(RetainedOutputMapEvent::SourceElementConsumed { index });
        source_prefix += 1;
        destination_initialized_prefix += 1;
        retained_count += 1;
        events.push(RetainedOutputMapEvent::TriplePrefixAdvanced {
            source_consumed_prefix: source_prefix,
            destination_initialized_prefix,
            retained_output_count: retained_count,
        });
    }
    let abort_plan = derive_retained_output_abort_plan(plan)?;
    let abort_lir = legalize_retained_output_abort(plan, failure_index);
    let abort_token = instantiate_retained_output_abort_cleanup(
        plan,
        &abort_plan,
        &abort_lir,
        &prepared.lease,
        source,
        projection,
        &destination_prefix,
        source_prefix,
        destination_initialized_prefix,
        retained_count,
        &prepared.destination_allocation_proof,
        prepared.abort_domain,
    )?;
    let abort = execute_retained_output_abort_cleanup(
        abort_token,
        source,
        projection,
        plan,
        &mut destination_prefix,
    )?;
    Ok(RetainedOutputInjectedFailureResult {
        prefix: failure_index,
        committed_events: events.into_boxed_slice(),
        abort,
    })
}

fn stable_trace_identity(events: &[RetainedOutputMapEvent]) -> StableCandidateFingerprint {
    let mut writer = StableHashWriter::new("loom.vector.retained-output-map-trace.v1");
    writer.write_len(events.len());
    for event in events {
        match event {
            RetainedOutputMapEvent::DestinationAllocated => writer.write_u8(0),
            RetainedOutputMapEvent::FactoryBorrowLeaseAcquired { factory_owner, .. } => {
                writer.write_u8(1);
                writer.write_u64(factory_owner.0);
            }
            RetainedOutputMapEvent::SourceI64Loaded { index, .. } => {
                writer.write_u8(2);
                writer.write_u32(*index);
            }
            RetainedOutputMapEvent::CodeMapperFunctionRefProduced { index, .. } => {
                writer.write_u8(3);
                writer.write_u32(*index);
            }
            RetainedOutputMapEvent::FactoryEnvironmentProjectionObtained {
                index,
                factory_owner,
                ..
            } => {
                writer.write_u8(4);
                writer.write_u32(*index);
                writer.write_u64(factory_owner.0);
            }
            RetainedOutputMapEvent::BorrowedCallableCandidateAssembled { index } => {
                writer.write_u8(5);
                writer.write_u32(*index);
            }
            RetainedOutputMapEvent::FactoryLineageValidated { index, .. } => {
                writer.write_u8(6);
                writer.write_u32(*index);
            }
            RetainedOutputMapEvent::EnvironmentRetained {
                index,
                retain_ordinal,
                ..
            } => {
                writer.write_u8(7);
                writer.write_u32(*index);
                writer.write_u32(*retain_ordinal);
            }
            RetainedOutputMapEvent::DestinationElementOwnershipPublished { index, .. } => {
                writer.write_u8(8);
                writer.write_u32(*index);
            }
            RetainedOutputMapEvent::SourceElementConsumed { index } => {
                writer.write_u8(9);
                writer.write_u32(*index);
            }
            RetainedOutputMapEvent::TriplePrefixAdvanced {
                source_consumed_prefix,
                destination_initialized_prefix,
                retained_output_count,
            } => {
                writer.write_u8(10);
                writer.write_u32(*source_consumed_prefix);
                writer.write_u32(*destination_initialized_prefix);
                writer.write_u32(*retained_output_count);
            }
            RetainedOutputMapEvent::SourceAllocationFreed => writer.write_u8(11),
            RetainedOutputMapEvent::DestinationPublished => writer.write_u8(12),
            RetainedOutputMapEvent::FactoryBorrowLeaseReleased { .. } => {
                writer.write_u8(13);
            }
            RetainedOutputMapEvent::RetainedOutputAbortStarted { prefix } => {
                writer.write_u8(14);
                writer.write_u32(*prefix);
            }
            RetainedOutputMapEvent::DestinationPrefixReleasedOnAbort { index, .. } => {
                writer.write_u8(15);
                writer.write_u32(*index);
            }
            RetainedOutputMapEvent::DestinationAllocationFreedOnAbort => writer.write_u8(16),
            RetainedOutputMapEvent::SourceAllocationFreedOnAbort => writer.write_u8(17),
            RetainedOutputMapEvent::FactoryBorrowLeaseReleasedOnAbort { .. } => {
                writer.write_u8(18);
            }
        }
    }
    writer.finish()
}

fn synthetic_managed_destination_element(
    plan: &RetainedOutputMapPlan,
) -> TrivialVectorMapElementPlan {
    TrivialVectorMapElementPlan {
        layout_fingerprint: plan.destination_layout_fingerprint,
        local_representation: crate::compiler::lowering_plan::RepresentationId::from_u32(0),
        element_size: plan.destination_stride,
        element_stride: plan.destination_stride,
        element_alignment: plan.destination_alignment,
        components: Box::new([
            crate::compiler::vector_map_consumed::TrivialVectorMapComponentPlan {
                semantic_path: plan
                    .destination_function_component
                    .path
                    .iter()
                    .copied()
                    .collect(),
                physical_offset: plan.destination_function_component.offset,
                machine_type: LirType::FunctionRef,
                component_size: plan.destination_managed_component.component_size,
                required_alignment: plan.destination_function_component.alignment,
            },
            crate::compiler::vector_map_consumed::TrivialVectorMapComponentPlan {
                semantic_path: plan.destination_managed_component.semantic_path.clone(),
                physical_offset: plan.destination_managed_component.physical_offset,
                machine_type: LirType::EnvironmentRef,
                component_size: plan.destination_managed_component.component_size,
                required_alignment: plan.destination_managed_component.required_alignment,
            },
        ]),
    }
}

fn retained_destination_atom(
    transaction: RetainedOutputMapTransactionId,
    index: u32,
) -> ManagedMapLogicalAtomId {
    ManagedMapLogicalAtomId(transaction.0 ^ 0xB2A0_0000_0000_0000 ^ u64::from(index))
}

fn factory_projection_protocol_identity(
    component: &ManagedElementComponentPlan,
) -> StableFactoryProjectionProtocolIdentity {
    let mut writer = StableHashWriter::new("loom.vector.factory-environment-projection.v1");
    writer.write_len(component.semantic_path.len());
    for ordinal in component.semantic_path.iter() {
        writer.write_u32(u32::from(*ordinal));
    }
    writer.write_u32(component.physical_offset);
    writer.write_u32(component.component_size);
    writer.write_u32(component.required_alignment);
    StableFactoryProjectionProtocolIdentity(writer.finish())
}

fn vector_identity(layout: StableVectorElementLayoutFingerprint) -> StableVectorMapCarrierIdentity {
    let mut writer = StableHashWriter::new("loom.vector.retained-output-carrier.v1");
    for lane in layout.0.0 {
        writer.write_u64(lane);
    }
    StableVectorMapCarrierIdentity(writer.finish())
}

fn code_mapper_identity(mapper: RetainedOutputCodeMapper) -> StableCodeMapperIdentity {
    let mut writer = StableHashWriter::new("loom.vector.retained-output-code-mapper.v1");
    match mapper {
        RetainedOutputCodeMapper::I64ToFunctionRefXor(mask) => {
            writer.write_u8(0);
            writer.write_u64(mask);
        }
    }
    StableCodeMapperIdentity(writer.finish())
}

#[allow(clippy::too_many_arguments)]
fn encode_plan(
    source_layout: &VectorElementLayout,
    destination_layout: &VectorElementLayout,
    destination_ownership: &VectorElementOwnershipPlan,
    source_element: &TrivialVectorMapElementPlan,
    function: &crate::lir::module::RepresentationMemoryComponent,
    managed: &ManagedElementComponentPlan,
    mapper: RetainedOutputCodeMapper,
    mapper_identity: StableCodeMapperIdentity,
    operational: TrivialVectorMapperOperationalContract,
    factory: &ManagedOutputFactoryContract,
) -> Box<[u8]> {
    let mut bytes = Vec::new();
    push_u32(&mut bytes, RETAINED_OUTPUT_MAP_PLAN_VERSION);
    push_fingerprint(&mut bytes, source_layout.stable_fingerprint.0);
    encode_bytes(&mut bytes, &source_layout.canonical_encoding);
    push_fingerprint(&mut bytes, destination_layout.stable_fingerprint.0);
    encode_bytes(&mut bytes, &destination_layout.canonical_encoding);
    push_fingerprint(&mut bytes, destination_ownership.stable_fingerprint.0);
    encode_bytes(&mut bytes, &destination_ownership.canonical_encoding);
    push_fingerprint(&mut bytes, destination_ownership.drop_glue.0);
    push_u32(&mut bytes, source_element.element_stride);
    push_u32(&mut bytes, destination_layout.stride);
    push_u32(&mut bytes, destination_layout.alignment);
    push_path(&mut bytes, &function.path);
    push_u32(&mut bytes, function.offset);
    push_path(&mut bytes, &managed.semantic_path);
    push_u32(&mut bytes, managed.physical_offset);
    push_u32(&mut bytes, managed.component_size);
    push_u32(&mut bytes, managed.required_alignment);
    match mapper {
        RetainedOutputCodeMapper::I64ToFunctionRefXor(mask) => {
            bytes.push(0);
            bytes.extend_from_slice(&mask.to_le_bytes());
        }
    }
    push_fingerprint(&mut bytes, mapper_identity.0);
    bytes.extend_from_slice(&[
        operational.statically_resolved as u8,
        operational.total as u8,
        operational.pure as u8,
        operational.status_free as u8,
        operational.trap_free as u8,
        operational.allocation_free as u8,
        operational.ownership_trivial as u8,
        operational.deterministic as u8,
        operational.managed_capture as u8,
        operational.dynamic_dispatch as u8,
    ]);
    push_fingerprint(&mut bytes, factory.stable_fingerprint.0);
    push_u32(&mut bytes, factory.canonical_encoding.len() as u32);
    bytes.extend_from_slice(&factory.canonical_encoding);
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
    use crate::lir::ids::OwnershipAtomId;
    use crate::lir::module::RepresentationTable;
    use crate::pcg::ids::CallableEntrySignatureId;
    use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
    use smallvec::smallvec;

    struct Fixture {
        target: SelectedTarget,
        representations: RepresentationTable,
        i64_layout: VectorElementLayout,
        callable_layout: VectorElementLayout,
        callable_ownership: VectorElementOwnershipPlan,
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
        let pair = structures.nodes.push(ConcreteStructure::Product {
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
        RepresentationClassifier::classify_vector_element(
            pair,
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
        Fixture {
            target,
            representations,
            i64_layout,
            callable_layout,
            callable_ownership,
        }
    }

    fn plan(fixture: &Fixture) -> RetainedOutputMapPlan {
        derive_retained_output_map_plan(
            &fixture.i64_layout,
            &fixture.callable_layout,
            &fixture.callable_ownership,
            &fixture.representations,
            RetainedOutputCodeMapper::I64ToFunctionRefXor(0xA5),
            TrivialVectorMapperOperationalContract::accepted(),
        )
        .unwrap()
    }

    fn source(
        fixture: &Fixture,
        plan: &RetainedOutputMapPlan,
        length: usize,
    ) -> PublishedTrivialVectorAuthority {
        PublishedTrivialVectorAuthority {
            vector_identity: plan.source_vector_identity,
            layout_fingerprint: plan.source_element.layout_fingerprint,
            length: length as u64,
            allocation: PublishedVectorAllocationProof::new(
                0x1000,
                length as u64,
                plan.source_element.element_size,
                plan.source_element.element_stride,
                plan.source_element.element_alignment,
                &fixture.target,
                u64::MAX,
            )
            .unwrap(),
            unique_owner: true,
            active_interior_borrows: 0,
            active_destructive_operations: 0,
            state: TrivialVectorAuthorityState::Published,
            version: 0,
        }
    }

    fn projection(plan: &RetainedOutputMapPlan) -> BorrowedFactoryProjection {
        BorrowedFactoryProjection {
            logical_owner: ManagedMapLogicalAtomId(700),
            borrow_root: BorrowRoot::OwnedAtom(OwnershipAtomId::from_u32(17)),
            borrow_identity: FactoryBorrowIdentity(41),
            borrow_region: FactoryBorrowRegionIdentity(43),
            protocol_identity: plan.factory_contract.factory_projection_protocol,
            component_path: Box::new([1]),
            machine_type: LirType::EnvironmentRef,
            component_size: plan.destination_managed_component.component_size,
            required_alignment: plan.destination_managed_component.required_alignment,
            environment_ref_bits: 0xCAFE_BABE,
            owner_live: true,
            owner_cleanup_active: true,
            borrow_live: true,
            carries_cleanup_obligation: false,
            active_destructive_operations: 0,
            version: 0,
        }
    }

    #[test]
    fn v24b2_empty_map_rejects_invalidated_factory_projection() {
        let fixture = fixture(0);
        let plan = plan(&fixture);
        for mutation in 0..2 {
            let source = source(&fixture, &plan, 0);
            let mut projection = projection(&plan);
            let prepared = prepare_retained_output_map(
                &source,
                &projection,
                &plan,
                &fixture.target,
                0x8000,
                u64::MAX,
            )
            .unwrap();
            if mutation == 0 {
                projection.owner_cleanup_active = false;
            } else {
                projection.active_destructive_operations = 1;
            }
            assert_eq!(
                prepared.abandon(&source, &projection),
                Err(RetainedOutputMapError::StalePreparedRetainedOutputMap)
            );
        }
    }

    #[test]
    fn v24b2_rejects_version_exhaustion_before_mapping() {
        let fixture = fixture(0);
        let plan = plan(&fixture);
        let mut source = source(&fixture, &plan, 0);
        let projection = projection(&plan);
        source.version = u64::MAX;
        assert!(matches!(
            prepare_retained_output_map(
                &source,
                &projection,
                &plan,
                &fixture.target,
                0x8000,
                u64::MAX,
            ),
            Err(RetainedOutputMapError::RetainedAuthorityVersionExhausted)
        ));
        assert_eq!(source.state, TrivialVectorAuthorityState::Published);
    }

    fn run(
        fixture: &Fixture,
        plan: &RetainedOutputMapPlan,
        inputs: &[i64],
    ) -> (
        PublishedTrivialVectorAuthority,
        BorrowedFactoryProjection,
        RetainedOutputMapExecution,
    ) {
        let mut source = source(fixture, plan, inputs.len());
        let projection = projection(plan);
        let prepared = prepare_retained_output_map(
            &source,
            &projection,
            plan,
            &fixture.target,
            0x8000,
            u64::MAX,
        )
        .unwrap();
        let legal = legalize_retained_output_map(plan, inputs.len() as u32);
        let values = inputs
            .iter()
            .copied()
            .map(TrivialVectorElementValue::scalar)
            .collect::<Vec<_>>();
        let execution = execute_legalized_retained_output_map(
            prepared,
            &mut source,
            &projection,
            plan,
            &legal,
            &values,
        )
        .unwrap();
        (source, projection, execution)
    }

    #[test]
    fn two_element_retained_output_map_structurally_assembles_callable_and_retains_once() {
        let fixture = fixture(0);
        let plan = plan(&fixture);
        let (source, projection, execution) = run(&fixture, &plan, &[1, 2]);
        assert_eq!(source.state, TrivialVectorAuthorityState::Destroyed);
        assert_eq!(execution.retains, 2);
        assert_eq!(execution.source_releases, 0);
        assert_eq!(execution.source_consumed_prefix, 2);
        assert_eq!(execution.destination_initialized_prefix, 2);
        assert_eq!(execution.retained_output_count, 2);
        assert!(execution.lease_released);
        assert!(projection.borrow_live);
        assert!(projection.owner_live);
        let ManagedMapDestinationValues::Managed(children) = &execution.destination.values else {
            panic!();
        };
        assert_eq!(children.len(), 2);
        assert_ne!(children[0].atom, children[1].atom);
        assert_eq!(children[0].function_ref_bits, 1_u64 ^ 0xA5);
        assert_eq!(children[1].function_ref_bits, 2_u64 ^ 0xA5);
        assert_eq!(
            children[0].environment_ref_bits,
            projection.environment_ref_bits
        );
        assert_eq!(
            execution
                .events
                .iter()
                .filter(|event| matches!(event, RetainedOutputMapEvent::EnvironmentRetained { .. }))
                .count(),
            2
        );
    }

    #[test]
    fn retained_destination_outlives_factory_and_reuses_v23_drop_identity() {
        let fixture = fixture(0);
        let plan = plan(&fixture);
        let (_, mut projection, mut execution) = run(&fixture, &plan, &[7, 8]);
        projection.borrow_live = false;
        projection.owner_live = false;
        projection.owner_cleanup_active = false;
        let events = drop_retained_output_destination(&mut execution.destination, &plan).unwrap();
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(
                    event,
                    ManagedMapOwnershipEvent::DestinationEnvironmentReleased { .. }
                ))
                .count(),
            2
        );
        assert!(!events.iter().any(|event| matches!(
            event,
            ManagedMapOwnershipEvent::SourceElementEnvironmentReleased { .. }
        )));
        assert!(!execution.destination.published);
    }

    #[test]
    fn equal_factory_pointer_bits_produce_distinct_atoms_and_balanced_drop() {
        let fixture = fixture(0);
        let plan = plan(&fixture);
        let (_, _, mut execution) = run(&fixture, &plan, &[3, 3, 3]);
        let ManagedMapDestinationValues::Managed(children) = &execution.destination.values else {
            panic!();
        };
        assert_eq!(
            children
                .iter()
                .map(|child| child.atom)
                .collect::<BTreeSet<_>>()
                .len(),
            3
        );
        assert_eq!(execution.retains, 3);
        let events = drop_retained_output_destination(&mut execution.destination, &plan).unwrap();
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(
                    event,
                    ManagedMapOwnershipEvent::DestinationEnvironmentReleased { .. }
                ))
                .count(),
            3
        );
    }

    #[test]
    fn empty_retained_output_map_keeps_factory_lease_through_publication() {
        let fixture = fixture(0);
        let plan = plan(&fixture);
        let (_, projection, execution) = run(&fixture, &plan, &[]);
        assert_eq!(execution.retains, 0);
        assert!(projection.borrow_live);
        assert_eq!(
            execution.events.as_ref(),
            [
                RetainedOutputMapEvent::FactoryBorrowLeaseAcquired {
                    transaction: RetainedOutputMapTransactionId(plan.stable_fingerprint.0.0[0]),
                    factory_owner: projection.logical_owner,
                    borrow: projection.borrow_identity,
                    region: projection.borrow_region,
                },
                RetainedOutputMapEvent::DestinationAllocated,
                RetainedOutputMapEvent::SourceAllocationFreed,
                RetainedOutputMapEvent::DestinationPublished,
                RetainedOutputMapEvent::FactoryBorrowLeaseReleased {
                    transaction: RetainedOutputMapTransactionId(plan.stable_fingerprint.0.0[0]),
                },
            ]
        );
    }

    #[test]
    fn retained_output_plan_and_factory_contract_are_stable_across_local_arenas() {
        let first = fixture(0);
        let second = fixture(7);
        assert_ne!(
            first.callable_layout.representation,
            second.callable_layout.representation
        );
        let first = plan(&first);
        let second = plan(&second);
        assert_eq!(first.canonical_encoding, second.canonical_encoding);
        assert_eq!(first.stable_fingerprint, second.stable_fingerprint);
        assert_eq!(
            first.factory_contract.canonical_encoding,
            second.factory_contract.canonical_encoding
        );
        assert_eq!(
            first.factory_contract.stable_fingerprint,
            second.factory_contract.stable_fingerprint
        );
    }

    #[test]
    fn stable_retained_output_trace_excludes_local_borrow_ids_and_pointer_bits() {
        let fixture = fixture(0);
        let plan = plan(&fixture);
        let mut first_source = source(&fixture, &plan, 2);
        let first_projection = projection(&plan);
        let first_prepared = prepare_retained_output_map(
            &first_source,
            &first_projection,
            &plan,
            &fixture.target,
            0x8000,
            u64::MAX,
        )
        .unwrap();
        let values = [
            TrivialVectorElementValue::scalar(1),
            TrivialVectorElementValue::scalar(2),
        ];
        let first = execute_abstract_retained_output_map(
            first_prepared,
            &mut first_source,
            &first_projection,
            &plan,
            &values,
        )
        .unwrap();

        let mut second_source = source(&fixture, &plan, 2);
        second_source.version = 99;
        let mut second_projection = projection(&plan);
        second_projection.borrow_root = BorrowRoot::OwnedAtom(OwnershipAtomId::from_u32(99));
        second_projection.borrow_identity = FactoryBorrowIdentity(9001);
        second_projection.borrow_region = FactoryBorrowRegionIdentity(9002);
        second_projection.environment_ref_bits = 0xDEAD_BEEF;
        second_projection.version = 77;
        let second_prepared = prepare_retained_output_map(
            &second_source,
            &second_projection,
            &plan,
            &fixture.target,
            0x9000,
            u64::MAX,
        )
        .unwrap();
        let second = execute_abstract_retained_output_map(
            second_prepared,
            &mut second_source,
            &second_projection,
            &plan,
            &values,
        )
        .unwrap();

        assert_ne!(first.events, second.events);
        assert_eq!(first.stable_trace_identity, second.stable_trace_identity);
    }

    #[test]
    fn retained_output_plan_cache_fails_closed_on_digest_collision() {
        let fixture = fixture(0);
        let first = plan(&fixture);
        let mut second = first.clone();
        second.code_mapper = RetainedOutputCodeMapper::I64ToFunctionRefXor(0xFF);
        second.canonical_encoding = Box::new([9, 9, 9]);
        let mut cache = RetainedOutputMapPlanCache::default();
        cache.intern(first.clone()).unwrap();
        assert_eq!(
            cache.force_insert(first.stable_fingerprint, &second.canonical_encoding),
            Err(RetainedOutputMapError::StableRetainedOutputPlanHashCollision)
        );
    }

    #[test]
    fn preflight_rejects_source_factory_and_contract_tampering_without_mutation() {
        let fixture = fixture(0);
        let plan = plan(&fixture);
        for mutation in 0..9 {
            let mut source = source(&fixture, &plan, 2);
            let mut projection = projection(&plan);
            let mut changed_plan = plan.clone();
            match mutation {
                0 => source.unique_owner = false,
                1 => source.active_interior_borrows = 1,
                2 => projection.borrow_live = false,
                3 => projection.owner_live = false,
                4 => projection.carries_cleanup_obligation = true,
                5 => projection.component_path = Box::new([0]),
                6 => projection.active_destructive_operations = 1,
                7 => changed_plan.factory_contract.retains_per_element = 0,
                8 => source.version = u64::MAX,
                _ => unreachable!(),
            }
            let source_before = source.clone();
            let projection_before = projection.clone();
            assert!(
                prepare_retained_output_map(
                    &source,
                    &projection,
                    &changed_plan,
                    &fixture.target,
                    0x8000,
                    u64::MAX,
                )
                .is_err()
            );
            assert_eq!(source, source_before);
            assert_eq!(projection, projection_before);
        }
    }

    #[test]
    fn managed_source_unsupported_destination_and_effectful_mapper_fail_closed() {
        let fixture = fixture(0);
        assert_eq!(
            derive_retained_output_map_plan(
                &fixture.callable_layout,
                &fixture.callable_layout,
                &fixture.callable_ownership,
                &fixture.representations,
                RetainedOutputCodeMapper::I64ToFunctionRefXor(0),
                TrivialVectorMapperOperationalContract::accepted(),
            ),
            Err(RetainedOutputMapError::VectorMapB2ManagedSourceUnsupported)
        );
        assert_eq!(
            derive_retained_output_map_plan(
                &fixture.i64_layout,
                &fixture.i64_layout,
                &fixture.callable_ownership,
                &fixture.representations,
                RetainedOutputCodeMapper::I64ToFunctionRefXor(0),
                TrivialVectorMapperOperationalContract::accepted(),
            ),
            Err(RetainedOutputMapError::VectorMapB2DestinationProfileUnsupported)
        );
        let mut effectful = TrivialVectorMapperOperationalContract::accepted();
        effectful.pure = false;
        assert_eq!(
            derive_retained_output_map_plan(
                &fixture.i64_layout,
                &fixture.callable_layout,
                &fixture.callable_ownership,
                &fixture.representations,
                RetainedOutputCodeMapper::I64ToFunctionRefXor(0),
                effectful,
            ),
            Err(RetainedOutputMapError::RetainedOutputMapperRejected)
        );
        let mut multiple = fixture.callable_ownership.clone();
        multiple.managed_components = vec![
            fixture.callable_ownership.managed_components[0].clone(),
            fixture.callable_ownership.managed_components[0].clone(),
        ]
        .into_boxed_slice();
        assert_eq!(
            derive_retained_output_map_plan(
                &fixture.i64_layout,
                &fixture.callable_layout,
                &multiple,
                &fixture.representations,
                RetainedOutputCodeMapper::I64ToFunctionRefXor(0),
                TrivialVectorMapperOperationalContract::accepted(),
            ),
            Err(RetainedOutputMapError::VectorMapB2DestinationProfileUnsupported)
        );
    }

    #[test]
    fn structural_lir_schedule_matches_abstract_trace_and_rejects_spoofing() {
        let fixture = fixture(0);
        let plan = plan(&fixture);
        let legal = legalize_retained_output_map(&plan, 2);
        validate_legalized_retained_output_map(&plan, &legal).unwrap();
        let mut tampered = legal.clone();
        let retain = tampered
            .instructions
            .iter()
            .position(|instruction| {
                matches!(
                    instruction,
                    LegalRetainedOutputMapInstruction::RetainEnvironment { index: 0 }
                )
            })
            .unwrap();
        let lineage = tampered
            .instructions
            .iter()
            .position(|instruction| {
                matches!(
                    instruction,
                    LegalRetainedOutputMapInstruction::ValidateFactoryLineage { index: 0 }
                )
            })
            .unwrap();
        tampered.instructions.swap(retain, lineage);
        assert_eq!(
            validate_legalized_retained_output_map(&plan, &tampered),
            Err(RetainedOutputMapError::InvalidRetainedOutputSchedule)
        );

        let mut abstract_source = source(&fixture, &plan, 2);
        let abstract_projection = projection(&plan);
        let abstract_prepared = prepare_retained_output_map(
            &abstract_source,
            &abstract_projection,
            &plan,
            &fixture.target,
            0x8000,
            u64::MAX,
        )
        .unwrap();
        let values = [
            TrivialVectorElementValue::scalar(1),
            TrivialVectorElementValue::scalar(2),
        ];
        let abstract_execution = execute_abstract_retained_output_map(
            abstract_prepared,
            &mut abstract_source,
            &abstract_projection,
            &plan,
            &values,
        )
        .unwrap();
        let mut lir_source = source(&fixture, &plan, 2);
        let lir_projection = projection(&plan);
        let lir_prepared = prepare_retained_output_map(
            &lir_source,
            &lir_projection,
            &plan,
            &fixture.target,
            0x8000,
            u64::MAX,
        )
        .unwrap();
        let lir_execution = execute_legalized_retained_output_map(
            lir_prepared,
            &mut lir_source,
            &lir_projection,
            &plan,
            &legal,
            &values,
        )
        .unwrap();
        assert_eq!(abstract_execution.events, lir_execution.events);
        assert_eq!(
            abstract_execution.stable_trace_identity,
            lir_execution.stable_trace_identity
        );
    }

    #[test]
    fn factory_lease_cfg_is_path_sensitive_and_preserves_caller_borrow() {
        validate_factory_lease_paths(&[
            Box::new([
                FactoryLeaseCfgAction::EnterMap,
                FactoryLeaseCfgAction::UseLease,
                FactoryLeaseCfgAction::SuccessTerminal,
                FactoryLeaseCfgAction::CallerBorrowEnd,
            ]),
            Box::new([
                FactoryLeaseCfgAction::EnterMap,
                FactoryLeaseCfgAction::UseLease,
                FactoryLeaseCfgAction::AbortTerminal,
            ]),
        ])
        .unwrap();
        let invalid_paths: Vec<Box<[FactoryLeaseCfgAction]>> = vec![
            Box::new([
                FactoryLeaseCfgAction::EnterMap,
                FactoryLeaseCfgAction::CallerBorrowEnd,
                FactoryLeaseCfgAction::SuccessTerminal,
            ]),
            Box::new([
                FactoryLeaseCfgAction::EnterMap,
                FactoryLeaseCfgAction::DestroyFactoryOwner,
                FactoryLeaseCfgAction::AbortTerminal,
            ]),
            Box::new([
                FactoryLeaseCfgAction::EnterMap,
                FactoryLeaseCfgAction::UseLease,
            ]),
        ];
        for invalid in invalid_paths {
            assert_eq!(
                validate_factory_lease_paths(&[invalid]),
                Err(RetainedOutputMapError::FactoryLeaseLivenessViolation)
            );
        }
    }

    fn abort_at(
        fixture: &Fixture,
        plan: &RetainedOutputMapPlan,
        prefix: u32,
    ) -> (
        PublishedTrivialVectorAuthority,
        BorrowedFactoryProjection,
        RetainedOutputInjectedFailureResult,
    ) {
        let mut source = source(fixture, plan, 3);
        let projection = projection(plan);
        let prepared = prepare_retained_output_map(
            &source,
            &projection,
            plan,
            &fixture.target,
            0x8000,
            u64::MAX,
        )
        .unwrap();
        let values = [
            TrivialVectorElementValue::scalar(1),
            TrivialVectorElementValue::scalar(2),
            TrivialVectorElementValue::scalar(3),
        ];
        let result = execute_retained_output_map_with_preparation_failure(
            prepared,
            &mut source,
            &projection,
            plan,
            &values,
            &fixture.target,
            prefix,
        )
        .unwrap();
        (source, projection, result)
    }

    #[test]
    fn retained_output_abort_releases_exact_exclusive_prefix_at_every_boundary() {
        let fixture = fixture(0);
        let plan = plan(&fixture);
        for prefix in [0, 1, 2, 3] {
            let (source, projection, result) = abort_at(&fixture, &plan, prefix);
            assert_eq!(source.state, TrivialVectorAuthorityState::Destroyed);
            assert!(projection.owner_live);
            assert!(projection.borrow_live);
            assert_eq!(result.abort.prefix, prefix);
            assert_eq!(result.abort.retains_before_abort, prefix);
            assert_eq!(result.abort.abort_releases, prefix);
            assert_eq!(result.abort.source_releases, 0);
            assert_eq!(result.abort.destination_frees, 1);
            assert_eq!(result.abort.source_frees, 1);
            assert_eq!(result.abort.final_rc_delta, 0);
            assert!(result.abort.lease_released);
            let released = result
                .abort
                .events
                .iter()
                .filter_map(|event| match event {
                    RetainedOutputMapEvent::DestinationPrefixReleasedOnAbort { index, .. } => {
                        Some(*index)
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
            assert_eq!(released, (0..prefix).collect::<Vec<_>>());
            assert!(!released.contains(&prefix));
            let destination_free = result
                .abort
                .events
                .iter()
                .position(|event| {
                    matches!(
                        event,
                        RetainedOutputMapEvent::DestinationAllocationFreedOnAbort
                    )
                })
                .unwrap();
            let source_free = result
                .abort
                .events
                .iter()
                .position(|event| {
                    matches!(event, RetainedOutputMapEvent::SourceAllocationFreedOnAbort)
                })
                .unwrap();
            assert!(destination_free < source_free);
        }
    }

    #[test]
    fn v24b2_abort_cannot_return_with_source_mapping() {
        let fixture = fixture(0);
        let plan = plan(&fixture);
        for prefix in [0, 1, 2, 3] {
            let (source, _, result) = abort_at(&fixture, &plan, prefix);
            assert_eq!(source.state, TrivialVectorAuthorityState::Destroyed);
            assert_eq!(result.abort.final_rc_delta, 0);
        }
    }

    fn partial_abort_state(
        fixture: &Fixture,
        plan: &RetainedOutputMapPlan,
        prefix: u32,
    ) -> (
        PublishedTrivialVectorAuthority,
        BorrowedFactoryProjection,
        PreparedRetainedOutputMap,
        Vec<ManagedDestinationChild>,
    ) {
        let mut source = source(fixture, plan, 3);
        let projection = projection(plan);
        let prepared = prepare_retained_output_map(
            &source,
            &projection,
            plan,
            &fixture.target,
            0x8000,
            u64::MAX,
        )
        .unwrap();
        source.state = TrivialVectorAuthorityState::Mapping;
        let children = (0..prefix)
            .map(|index| ManagedDestinationChild {
                atom: retained_destination_atom(prepared.lease.transaction, index),
                lineage_source_atom: projection.logical_owner,
                function_ref_bits: plan.code_mapper.apply(i64::from(index) + 1),
                environment_ref_bits: projection.environment_ref_bits,
                cleanup_active: true,
            })
            .collect();
        (source, projection, prepared, children)
    }

    #[test]
    fn abort_preflight_rejects_inclusive_loop_counts_factory_and_descriptor_tampering() {
        let fixture = fixture(0);
        let plan = plan(&fixture);
        let (source, projection, prepared, children) = partial_abort_state(&fixture, &plan, 1);
        let abort = derive_retained_output_abort_plan(&plan).unwrap();

        let mut inclusive = legalize_retained_output_abort(&plan, 1);
        inclusive.instructions[0] = LegalRetainedOutputAbortInstruction::BeginExclusivePrefixLoop {
            upper_bound: 1,
            comparison: RetainedOutputAbortLoopComparison::LessThanOrEqual,
        };
        assert_eq!(
            prepare_retained_output_abort_cleanup(
                &plan,
                &abort,
                &inclusive,
                &prepared.lease,
                &source,
                &projection,
                &children,
                1,
                1,
                1,
                &prepared.destination_allocation_proof,
                &fixture.target,
            ),
            Err(RetainedOutputMapError::InvalidRetainedOutputAbortSchedule)
        );

        let legal = legalize_retained_output_abort(&plan, 1);
        for counts in [(0, 1, 1), (1, 0, 1), (1, 1, 0), (1, 1, 2)] {
            assert_eq!(
                prepare_retained_output_abort_cleanup(
                    &plan,
                    &abort,
                    &legal,
                    &prepared.lease,
                    &source,
                    &projection,
                    &children,
                    counts.0,
                    counts.1,
                    counts.2,
                    &prepared.destination_allocation_proof,
                    &fixture.target,
                ),
                Err(RetainedOutputMapError::RetainedOutputAbortPreflightFailed)
            );
        }

        let mut other_factory = projection.clone();
        other_factory.logical_owner = ManagedMapLogicalAtomId(999);
        assert_eq!(
            prepare_retained_output_abort_cleanup(
                &plan,
                &abort,
                &legal,
                &prepared.lease,
                &source,
                &other_factory,
                &children,
                1,
                1,
                1,
                &prepared.destination_allocation_proof,
                &fixture.target,
            ),
            Err(RetainedOutputMapError::RetainedOutputAbortPreflightFailed)
        );

        let mut wrong_component = abort.clone();
        wrong_component
            .destination_managed_component
            .physical_offset += 1;
        assert_eq!(
            prepare_retained_output_abort_cleanup(
                &plan,
                &wrong_component,
                &legal,
                &prepared.lease,
                &source,
                &projection,
                &children,
                1,
                1,
                1,
                &prepared.destination_allocation_proof,
                &fixture.target,
            ),
            Err(RetainedOutputMapError::RetainedOutputAbortPlanMismatch)
        );

        assert_eq!(
            prepare_retained_output_abort_cleanup(
                &plan,
                &abort,
                &legal,
                &prepared.lease,
                &source,
                &projection,
                &children,
                1,
                1,
                1,
                &source.allocation,
                &fixture.target,
            ),
            Err(RetainedOutputMapError::RetainedOutputAbortPreflightFailed)
        );
        assert!(children[0].cleanup_active);
    }

    #[test]
    fn stale_retained_output_abort_ledger_fails_before_first_release() {
        let fixture = fixture(0);
        let plan = plan(&fixture);
        let (mut source, projection, prepared, mut children) =
            partial_abort_state(&fixture, &plan, 2);
        let abort = derive_retained_output_abort_plan(&plan).unwrap();
        let legal = legalize_retained_output_abort(&plan, 2);
        let token = prepare_retained_output_abort_cleanup(
            &plan,
            &abort,
            &legal,
            &prepared.lease,
            &source,
            &projection,
            &children,
            2,
            2,
            2,
            &prepared.destination_allocation_proof,
            &fixture.target,
        )
        .unwrap();
        children[1].cleanup_active = false;
        assert_eq!(
            execute_retained_output_abort_cleanup(
                token,
                &mut source,
                &projection,
                &plan,
                &mut children,
            ),
            Err(RetainedOutputMapError::StalePreparedRetainedOutputAbort)
        );
        assert!(children[0].cleanup_active);
        assert_eq!(source.state, TrivialVectorAuthorityState::Mapping);
    }

    #[test]
    fn abort_lir_rejects_free_reordering_before_cleanup_execution() {
        let fixture = fixture(0);
        let plan = plan(&fixture);
        let mut legal = legalize_retained_output_abort(&plan, 1);
        let release = legal
            .instructions
            .iter()
            .position(|instruction| {
                matches!(
                    instruction,
                    LegalRetainedOutputAbortInstruction::ReleaseDestinationElement { index: 0 }
                )
            })
            .unwrap();
        let destination_free = legal
            .instructions
            .iter()
            .position(|instruction| {
                matches!(
                    instruction,
                    LegalRetainedOutputAbortInstruction::FreeDestinationAllocation
                )
            })
            .unwrap();
        legal.instructions.swap(release, destination_free);
        assert_eq!(
            validate_legalized_retained_output_abort(&plan, &legal),
            Err(RetainedOutputMapError::InvalidRetainedOutputAbortSchedule)
        );
    }
}
