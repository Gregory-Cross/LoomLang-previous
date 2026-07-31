//! V2.4B2 trivial-source maps with retained managed callable outputs.
//!
//! The code mapper produces only a trivial `FunctionRef`. The map operator
//! structurally pairs that result with one explicitly borrowed factory
//! `EnvironmentRef`, retains it once, and publishes one independent
//! destination obligation. Native execution remains V2.4C.

use crate::compiler::optimizer_fingerprint::{StableCandidateFingerprint, StableHashWriter};
use crate::compiler::target_layout::{SelectedTarget, TargetDataLayout};
use crate::compiler::vector_element_layout::{
    StableVectorElementLayoutFingerprint, VectorElementLayout, VectorElementOwnershipProfile,
};
use crate::compiler::vector_element_ownership::{
    ManagedElementComponentPlan, ManagedElementDropOperationIdentity,
    ManagedElementRetainOperationIdentity, StableVectorElementOwnershipPlanFingerprint,
    VectorElementDropGlueIdentity, VectorElementOwnershipPlan,
};
use crate::compiler::vector_map_consumed::{
    CheckedVectorMapAllocation, PublishedTrivialVectorAuthority, StableVectorMapCarrierIdentity,
    TrivialVectorAuthorityState, TrivialVectorElementValue, TrivialVectorMapElementPlan,
    TrivialVectorMapMapper, TrivialVectorMapperOperationalContract, VectorMapAllocationRange,
    checked_destination_map_allocation, derive_consumed_vector_map_plan,
    validate_disjoint_live_allocations,
};
use crate::compiler::vector_map_managed::{
    ManagedConsumedMapError, ManagedDestinationChild, ManagedMapDestinationValues,
    ManagedMapLogicalAtomId, ManagedMapOwnershipEvent, PublishedManagedMapDestination,
    drop_managed_map_destination_with_identity,
};
use crate::lir::module::{OwnershipClass, RepresentationTable};
use crate::lir::provenance::BorrowRoot;
use crate::lir::types::LirType;
use std::collections::HashMap;
use std::sync::Arc;

pub const RETAINED_OUTPUT_MAP_PLAN_VERSION: u32 = 1;
pub const RETAINED_OUTPUT_FACTORY_CONTRACT_VERSION: u32 = 1;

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
        let stable_fingerprint = StableManagedOutputFactoryContractFingerprint(fingerprint_bytes(
            "loom.vector.retained-output-factory-contract.v1",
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
        let expected = Self::exact(managed_component)?;
        if self != &expected {
            return Err(RetainedOutputMapError::VectorMapB2OutputFactoryContractMismatch);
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
    #[error("a factory-root invalidating operation crosses the map transaction lease")]
    FactoryLeaseLivenessViolation,
    #[error("the retained-output destination does not match the V2.3 drop identity")]
    RetainedOutputDestinationDropMismatch,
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
    let stable_fingerprint = StableRetainedOutputMapPlanFingerprint(fingerprint_bytes(
        "loom.vector.retained-output-map-plan.v1",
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
    source_vector: StableVectorMapCarrierIdentity,
    source_version: u64,
    length: u32,
    destination_allocation: CheckedVectorMapAllocation,
    destination_range: VectorMapAllocationRange,
    lease: FactoryBorrowTransactionLease,
}

impl PreparedRetainedOutputMap {
    pub fn destination_allocation(&self) -> CheckedVectorMapAllocation {
        self.destination_allocation
    }

    pub fn destination_range(&self) -> VectorMapAllocationRange {
        self.destination_range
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
    let length = u32::try_from(source.length)
        .map_err(|_| RetainedOutputMapError::RetainedOutputDestinationAllocationRejected)?;
    let destination_element = synthetic_managed_destination_element(plan);
    let destination_allocation = checked_destination_map_allocation(
        source.length,
        &destination_element,
        &target.layout,
        allocator_limit,
        u32::MAX.into(),
    )
    .map_err(|_| RetainedOutputMapError::RetainedOutputDestinationAllocationRejected)?;
    let destination_range = VectorMapAllocationRange {
        base: destination_base,
        size: destination_allocation.allocation_size,
    };
    validate_disjoint_live_allocations(source.allocation, destination_range, &target.layout)
        .map_err(|_| RetainedOutputMapError::RetainedOutputAllocationOverlap)?;
    validate_complete_address_domains(
        source,
        destination_range,
        destination_allocation.payload_offset,
        plan,
        &target.layout,
    )?;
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
    Ok(PreparedRetainedOutputMap {
        plan: plan.stable_fingerprint,
        source_vector: source.vector_identity,
        source_version: source.version,
        length,
        destination_allocation,
        destination_range,
        lease,
    })
}

fn validate_complete_address_domains(
    source: &PublishedTrivialVectorAuthority,
    destination: VectorMapAllocationRange,
    destination_payload_offset: u64,
    plan: &RetainedOutputMapPlan,
    target: &TargetDataLayout,
) -> Result<(), RetainedOutputMapError> {
    let source_end = source
        .allocation
        .checked_end(target)
        .map_err(|_| RetainedOutputMapError::RetainedOutputDestinationAllocationRejected)?;
    let destination_end = destination
        .checked_end(target)
        .map_err(|_| RetainedOutputMapError::RetainedOutputDestinationAllocationRejected)?;
    if source.length > 0 {
        let source_component = &plan.source_element.components[0];
        let source_last = source
            .length
            .checked_sub(1)
            .and_then(|index| index.checked_mul(u64::from(plan.source_element.element_stride)))
            .and_then(|offset| source.allocation.base.checked_add(offset))
            .and_then(|base| base.checked_add(u64::from(source_component.physical_offset)))
            .and_then(|address| address.checked_add(u64::from(source_component.component_size)))
            .ok_or(RetainedOutputMapError::RetainedOutputDestinationAllocationRejected)?;
        let destination_payload = destination
            .base
            .checked_add(destination_payload_offset)
            .ok_or(RetainedOutputMapError::RetainedOutputDestinationAllocationRejected)?;
        let destination_last = source
            .length
            .checked_sub(1)
            .and_then(|index| index.checked_mul(u64::from(plan.destination_stride)))
            .and_then(|offset| destination_payload.checked_add(offset))
            .and_then(|base| {
                base.checked_add(u64::from(
                    plan.destination_managed_component.physical_offset,
                ))
            })
            .and_then(|address| {
                address.checked_add(u64::from(plan.destination_managed_component.component_size))
            })
            .ok_or(RetainedOutputMapError::RetainedOutputDestinationAllocationRejected)?;
        if source_last > source_end || destination_last > destination_end {
            return Err(RetainedOutputMapError::RetainedOutputDestinationAllocationRejected);
        }
    }
    Ok(())
}

fn validate_prepared_authority(
    prepared: &PreparedRetainedOutputMap,
    source: &PublishedTrivialVectorAuthority,
    projection: &BorrowedFactoryProjection,
) -> Result<(), RetainedOutputMapError> {
    if prepared.source_vector != source.vector_identity
        || prepared.source_version != source.version
        || prepared.length as u64 != source.length
        || source.state != TrivialVectorAuthorityState::Published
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
    source.state = TrivialVectorAuthorityState::Mapping;
    let mut children = Vec::with_capacity(source_values.len());
    let mut source_prefix = 0_u32;
    let mut destination_prefix = 0_u32;
    let mut retained_count = 0_u32;
    for (index, value) in source_values.iter().enumerate() {
        let index = index as u32;
        let token = prepare_retained_output_element_commit(
            plan,
            &prepared.lease,
            projection,
            index,
            prepared.length,
            source_prefix,
            destination_prefix,
            retained_count,
        )?;
        if token.plan != plan.stable_fingerprint
            || token.transaction != prepared.lease.transaction
            || token.index != index
            || token.expected_source_prefix != source_prefix
            || token.expected_destination_prefix != destination_prefix
            || token.expected_retained_count != retained_count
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

        // Semantic success edge: the Retain, fresh atom, cleanup obligation,
        // destination stores, source consumption, and prefix changes publish
        // together. No recoverable operation occurs inside this region.
        let destination_atom = retained_destination_atom(prepared.lease.transaction, index);
        if children
            .iter()
            .any(|child: &ManagedDestinationChild| child.atom == destination_atom)
        {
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
        destination_prefix += 1;
        retained_count += 1;
        events.push(RetainedOutputMapEvent::TriplePrefixAdvanced {
            source_consumed_prefix: source_prefix,
            destination_initialized_prefix: destination_prefix,
            retained_output_count: retained_count,
        });
    }
    if source_prefix != prepared.length
        || source_prefix != destination_prefix
        || source_prefix != retained_count
        || children.len() != retained_count as usize
        || children.iter().any(|child| !child.cleanup_active)
    {
        return Err(RetainedOutputMapError::InvalidRetainedOutputOwnershipBalance);
    }
    source.state = TrivialVectorAuthorityState::Destroyed;
    source.version = source
        .version
        .checked_add(1)
        .ok_or(RetainedOutputMapError::InvalidRetainedOutputPrefix)?;
    events.push(RetainedOutputMapEvent::SourceAllocationFreed);
    events.push(RetainedOutputMapEvent::DestinationPublished);
    events.push(RetainedOutputMapEvent::FactoryBorrowLeaseReleased {
        transaction: prepared.lease.transaction,
    });
    let stable_trace_identity = stable_trace_identity(&events);
    Ok(RetainedOutputMapExecution {
        destination: PublishedManagedMapDestination {
            vector_identity: plan.destination_vector_identity,
            layout_fingerprint: plan.destination_layout_fingerprint,
            ownership_plan_fingerprint: Some(plan.destination_ownership_plan_fingerprint),
            drop_glue: Some(plan.destination_drop_glue),
            allocation: prepared.destination_range,
            values: ManagedMapDestinationValues::Managed(children.into_boxed_slice()),
            published: true,
        },
        events: events.into_boxed_slice(),
        stable_trace_identity,
        source_consumed_prefix: source_prefix,
        destination_initialized_prefix: destination_prefix,
        retained_output_count: retained_count,
        retains: retained_count,
        source_releases: 0,
        lease_released: true,
    })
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
    push_fingerprint(&mut bytes, destination_layout.stable_fingerprint.0);
    push_fingerprint(&mut bytes, destination_ownership.stable_fingerprint.0);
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

fn fingerprint_bytes(domain: &str, bytes: &[u8]) -> StableCandidateFingerprint {
    let mut writer = StableHashWriter::new(domain);
    writer.write_len(bytes.len());
    for byte in bytes {
        writer.write_u8(*byte);
    }
    writer.finish()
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
    use std::collections::BTreeSet;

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
        let mut representations = RepresentationTable::bootstrap(&target.layout).unwrap();
        for ordinal in 0..unrelated {
            representations
                .push_callable(CallableEntrySignatureId::from_u32(ordinal), &target.layout)
                .unwrap();
        }
        let i64_representation = RepresentationClassifier::classify_vector_element(
            i64_structure,
            &structures,
            &mut representations,
            &target.layout,
        )
        .unwrap();
        RepresentationClassifier::classify_vector_element(
            pair,
            &structures,
            &mut representations,
            &target.layout,
        )
        .unwrap();
        let callable_representation = representations
            .push_callable(CallableEntrySignatureId::from_u32(100), &target.layout)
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

    fn source(plan: &RetainedOutputMapPlan, length: usize) -> PublishedTrivialVectorAuthority {
        PublishedTrivialVectorAuthority {
            vector_identity: plan.source_vector_identity,
            layout_fingerprint: plan.source_element.layout_fingerprint,
            length: length as u64,
            allocation: VectorMapAllocationRange {
                base: 0x1000,
                size: 0x400,
            },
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

    fn run(
        fixture: &Fixture,
        plan: &RetainedOutputMapPlan,
        inputs: &[i64],
    ) -> (
        PublishedTrivialVectorAuthority,
        BorrowedFactoryProjection,
        RetainedOutputMapExecution,
    ) {
        let mut source = source(plan, inputs.len());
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
        let mut first_source = source(&plan, 2);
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

        let mut second_source = source(&plan, 2);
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
        for mutation in 0..8 {
            let mut source = source(&plan, 2);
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

        let mut abstract_source = source(&plan, 2);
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
        let mut lir_source = source(&plan, 2);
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
}
