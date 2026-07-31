//! V2.4C contract-specialized native managed-vector map kernels.
//!
//! The three admitted ownership contracts compile to separate Cranelift
//! functions. Ownership never depends on a runtime tag, pointer shape, vtable,
//! or dictionary. Every imported function has an exact target ABI signature
//! and receives one invocation-local context pointer explicitly.

use super::{NativeJitError, NativeJitResult, target};
use crate::compiler::optimizer_fingerprint::{StableCandidateFingerprint, StableHashWriter};
use crate::compiler::target_layout::SelectedTarget;
use crate::compiler::vector_element_layout::VectorElementLayout;
use crate::compiler::vector_element_ownership::VectorElementOwnershipPlan;
use crate::compiler::vector_map_managed::{
    ManagedConsumedVectorMapPlan, ManagedMapDestinationPlan, ManagedMapLogicalAtomId,
    ManagedMapOwnershipEvent, ManagedMapperOwnershipContract, ManagedSourceMapper,
};
use crate::compiler::vector_map_retained::{
    FactoryBorrowIdentity, FactoryBorrowRegionIdentity, RetainedOutputCodeMapper,
    RetainedOutputMapEvent, RetainedOutputMapPlan,
};
use crate::lir::types::LirType;
use cranelift_codegen::ir::{
    AbiParam, BlockArg, FuncRef, InstBuilder, MemFlagsData, UserFuncName, Value, types,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{FuncId, Linkage, Module, default_libcall_names};
use std::marker::{PhantomData, PhantomPinned};
use std::mem::MaybeUninit;
use std::rc::Rc;

const NATIVE_MANAGED_MAP_TRACE_VERSION: u32 = 1;
const ABSENT_FAILURE_INDEX: usize = usize::MAX;
const FLAG_TRACE_OVERFLOW: u32 = 1 << 0;
const FLAG_OBSERVER_FAILURE: u32 = 1 << 1;
const FLAG_INVALID_EVENT: u32 = 1 << 2;
const FLAG_RC_UNDERFLOW: u32 = 1 << 3;
const FLAG_CONTEXT_MISMATCH: u32 = 1 << 4;
const FLAG_OWNERSHIP_VIOLATION: u32 = 1 << 5;

const CHANNEL_SEMANTIC: usize = 1;
const CHANNEL_PHYSICAL: usize = 2;
const CHANNEL_POST_MAP_DROP: usize = 3;

const EVENT_DESTINATION_ALLOCATED: usize = 1;
const EVENT_FACTORY_LEASE_ACQUIRED: usize = 2;
const EVENT_SOURCE_CALLABLE_LOADED: usize = 3;
const EVENT_SOURCE_I64_LOADED: usize = 4;
const EVENT_SOURCE_MOVED_TO_MAPPER: usize = 5;
const EVENT_MAPPER_EVALUATED: usize = 6;
const EVENT_SOURCE_CONSUMED: usize = 7;
const EVENT_SOURCE_RELEASED: usize = 8;
const EVENT_FACTORY_ENVIRONMENT_OBTAINED: usize = 9;
const EVENT_BORROWED_CALLABLE_ASSEMBLED: usize = 10;
const EVENT_FACTORY_LINEAGE_VALIDATED: usize = 11;
const EVENT_ENVIRONMENT_RETAINED: usize = 12;
const EVENT_DESTINATION_COMPONENTS_STORED: usize = 13;
const EVENT_DESTINATION_OWNERSHIP_PUBLISHED: usize = 14;
const EVENT_DESTINATION_TRIVIAL_PUBLISHED: usize = 15;
const EVENT_PREFIXES_ADVANCED: usize = 16;
const EVENT_SOURCE_FREED: usize = 17;
const EVENT_DESTINATION_PUBLISHED: usize = 18;
const EVENT_FACTORY_LEASE_RELEASED: usize = 19;
const EVENT_ABORT_STARTED: usize = 20;
const EVENT_DESTINATION_PREFIX_RELEASED: usize = 21;
const EVENT_SOURCE_SUFFIX_RELEASED: usize = 22;
const EVENT_DESTINATION_FREED: usize = 23;
const EVENT_SOURCE_FREED_ON_ABORT: usize = 24;
const EVENT_ABORT_COMPLETED: usize = 25;

const ACCESS_SOURCE_LOAD: u8 = 1;
const ACCESS_DESTINATION_STORE: u8 = 2;
const ACCESS_ABORT_DESTINATION_RELEASE_LOAD: u8 = 3;
const ACCESS_POST_MAP_DROP_LOAD: u8 = 4;
const ACCESS_ABORT_SOURCE_RELEASE_LOAD: u8 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NativeManagedMapContract {
    MoveThrough,
    ConsumeToTrivial,
    RetainedOutput,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FactoryEnvironmentLowering {
    SsaLiveAcrossMapper,
    ReloadFromInvocationContext,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeManagedMapCallable {
    pub function_ref_bits: u64,
    pub environment_ref_bits: u64,
    pub logical_atom: ManagedMapLogicalAtomId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NativeManagedMapInput {
    Managed(Box<[NativeManagedMapCallable]>),
    Trivial(Box<[i64]>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NativeManagedMapValues {
    Managed(Box<[NativeManagedMapCallable]>),
    Trivial(Box<[i64]>),
    Aborted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NativeManagedMapSemanticEvent {
    DestinationAllocationCreated,
    FactoryBorrowLeaseValidated {
        factory_owner: ManagedMapLogicalAtomId,
        borrow: FactoryBorrowIdentity,
        region: FactoryBorrowRegionIdentity,
    },
    SourceCallableComponentsLoaded {
        index: u32,
        function_ref_bits: u64,
        environment_ref_bits: u64,
    },
    SourceI64Loaded {
        index: u32,
        value: i64,
    },
    SourceOwnershipMovedToMapper {
        index: u32,
        source: ManagedMapLogicalAtomId,
    },
    MapperEvaluated {
        index: u32,
        output_bits: u64,
    },
    SourceOwnershipConsumed {
        index: u32,
        source: ManagedMapLogicalAtomId,
    },
    SourceEnvironmentReleased {
        index: u32,
        source: ManagedMapLogicalAtomId,
    },
    FactoryEnvironmentProjectionObtained {
        index: u32,
        factory_owner: ManagedMapLogicalAtomId,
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
        destination: ManagedMapLogicalAtomId,
    },
    DestinationElementComponentsStored {
        index: u32,
    },
    DestinationOwnershipPublished {
        index: u32,
        source: ManagedMapLogicalAtomId,
        destination: ManagedMapLogicalAtomId,
    },
    DestinationTrivialElementPublished {
        index: u32,
    },
    PrefixesAdvanced {
        source: u32,
        destination: u32,
        retained: u32,
    },
    SourceAllocationFreed,
    DestinationPublished,
    FactoryBorrowLeaseReleased,
    MapAbortStarted {
        prefix: u32,
    },
    DestinationPrefixElementReleased {
        index: u32,
        ownership: ManagedMapLogicalAtomId,
    },
    SourceSuffixElementReleased {
        index: u32,
        ownership: ManagedMapLogicalAtomId,
    },
    DestinationAllocationFreed,
    SourceAllocationFreedOnAbort,
    MapAbortCompleted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeManagedMapPhysicalAccess {
    pub kind: u8,
    pub element_index: u32,
    pub semantic_path: Box<[u16]>,
    pub stride: u32,
    pub component_offset: u32,
    pub machine_type: LirType,
    pub width: u32,
    pub alignment: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeManagedMapKernelPlan {
    pub contract: NativeManagedMapContract,
    pub factory_lowering: FactoryEnvironmentLowering,
    pub source_layout: VectorElementLayout,
    pub destination_layout: VectorElementLayout,
    pub source_ownership: Option<VectorElementOwnershipPlan>,
    pub destination_ownership: Option<VectorElementOwnershipPlan>,
    pub managed_plan: Option<ManagedConsumedVectorMapPlan>,
    pub retained_plan: Option<RetainedOutputMapPlan>,
    pub canonical_encoding: Box<[u8]>,
    pub stable_fingerprint: StableCandidateFingerprint,
    pub target_fingerprint: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NativeManagedMapKernelAudit {
    pub mapper_calls_per_element: u32,
    pub retains_per_element: u32,
    pub releases_per_element: u32,
    pub source_component_loads_per_element: u32,
    pub destination_component_stores_per_element: u32,
    pub imported_call_count: u32,
    pub runtime_ownership_dispatches: u32,
    pub padding_accesses: u32,
    pub native_code_bytes: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeManagedMapReport {
    pub contract: NativeManagedMapContract,
    pub source_length: u32,
    /// Diagnostic pointer bits only. This field never enters semantic trace
    /// identity or ownership grouping.
    pub factory_environment_bits: Option<u64>,
    pub values: NativeManagedMapValues,
    pub semantic: Box<[NativeManagedMapSemanticEvent]>,
    pub physical: Box<[NativeManagedMapPhysicalAccess]>,
    pub canonical_semantic_bytes: Box<[u8]>,
    pub stable_trace_fingerprint: StableCandidateFingerprint,
    pub retains: u32,
    pub releases: u32,
    pub post_map_drop_releases: u32,
    pub source_frees: u32,
    pub destination_frees: u32,
    pub destination_publications: u32,
    pub factory_lease_active: bool,
    pub observer_flags: u32,
}

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
struct NativeMapRecord {
    channel: u32,
    kind: u32,
    args: [u64; 8],
}

#[repr(C)]
/// Implements `impl:COLL-VECTOR-MANAGED-MAP-NATIVE-INVOCATION-CONTEXT`.
struct NativeManagedMapInvocationContext {
    records: *mut MaybeUninit<NativeMapRecord>,
    record_capacity: usize,
    record_count: usize,
    flags: u32,
    force_observer_failure_at: usize,
    callback_count: usize,
    source_owned: *mut u8,
    destination_owned: *mut u8,
    environment_refcounts: *mut u32,
    environment_pointer_bits: *mut u64,
    length: usize,
    retain_count: u32,
    release_count: u32,
    post_map_drop_releases: u32,
    source_frees: u32,
    destination_frees: u32,
    destination_publications: u32,
    source_prefix: u32,
    destination_prefix: u32,
    retained_prefix: u32,
    factory_environment_bits: u64,
    factory_owner: u64,
    factory_borrow: u32,
    factory_region: u32,
    factory_lease_active: u8,
    source_destroyed: u8,
    destination_published: u8,
}

type NativeManagedMapEntry = unsafe extern "C" fn(
    *mut NativeManagedMapInvocationContext,
    *mut u8,
    *mut u8,
    usize,
    usize,
) -> i32;

/// The artifact owns the JIT allocation and all semantic/layout contracts.
/// It is intentionally neither `Send` nor `Sync`; concurrent crucibles build
/// independent artifacts and invocation contexts.
pub struct NativeManagedMapKernel {
    module: Option<JITModule>,
    entry: NativeManagedMapEntry,
    plan: NativeManagedMapKernelPlan,
    target: SelectedTarget,
    clif: String,
    audit: NativeManagedMapKernelAudit,
    _not_send_or_sync: PhantomData<Rc<()>>,
    _pinned_artifact: PhantomPinned,
}

impl NativeManagedMapKernel {
    pub fn run(
        &self,
        input: NativeManagedMapInput,
        factory_environment_bits: Option<u64>,
        failure_index: Option<u32>,
    ) -> NativeJitResult<NativeManagedMapReport> {
        self.invoke(
            input,
            factory_environment_bits,
            failure_index,
            NativeObserverFaults::default(),
        )
    }

    pub fn clif(&self) -> &str {
        &self.clif
    }

    pub fn audit(&self) -> &NativeManagedMapKernelAudit {
        &self.audit
    }

    pub fn plan(&self) -> &NativeManagedMapKernelPlan {
        &self.plan
    }

    fn invoke(
        &self,
        input: NativeManagedMapInput,
        factory_environment_bits: Option<u64>,
        failure_index: Option<u32>,
        faults: NativeObserverFaults,
    ) -> NativeJitResult<NativeManagedMapReport> {
        let mut backing = NativeManagedMapInvocationBacking::new(
            &self.plan,
            &self.target,
            input,
            factory_environment_bits,
            faults,
        )?;
        let failure = failure_index
            .map(|index| index as usize)
            .unwrap_or(ABSENT_FAILURE_INDEX);
        if failure_index.is_some() && failure > backing.context.length {
            return Err(NativeJitError::InvalidInvocation(
                "native managed-map failure index exceeds the closed prefix domain".into(),
            ));
        }
        let status = unsafe {
            (self.entry)(
                &mut backing.context,
                backing.source_payload,
                backing.destination_payload,
                backing.context.length,
                failure,
            )
        };
        if status != 0 {
            return Err(NativeJitError::ManagedVectorTraceObserver(format!(
                "native managed-map kernel returned status {status}"
            )));
        }
        backing.finish(&self.plan, failure_index)
    }
}

impl Drop for NativeManagedMapKernel {
    fn drop(&mut self) {
        if let Some(module) = self.module.take() {
            unsafe { module.free_memory() };
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct NativeObserverFaults {
    capacity: Option<usize>,
    force_failure_at: Option<usize>,
}

#[allow(dead_code)]
struct NativeManagedMapInvocationBacking {
    records: Box<[MaybeUninit<NativeMapRecord>]>,
    source_storage: Box<[u64]>,
    destination_storage: Box<[u64]>,
    source_payload: *mut u8,
    destination_payload: *mut u8,
    source_owned: Box<[u8]>,
    destination_owned: Box<[u8]>,
    environment_refcounts: Box<[u32]>,
    environment_pointer_bits: Box<[u64]>,
    context: NativeManagedMapInvocationContext,
}

#[cfg(test)]
fn logical_source(index: u32) -> ManagedMapLogicalAtomId {
    ManagedMapLogicalAtomId(u64::from(index) + 1)
}

fn logical_destination(index: u32) -> ManagedMapLogicalAtomId {
    ManagedMapLogicalAtomId((u64::from(index) + 1) ^ 0xD357_1A7E_0000_0000)
}

fn retained_destination(retained: &RetainedOutputMapPlan, index: u32) -> ManagedMapLogicalAtomId {
    ManagedMapLogicalAtomId(
        retained.stable_fingerprint.0.0[0] ^ 0xB2A0_0000_0000_0000 ^ u64::from(index),
    )
}

fn contract_tag(contract: NativeManagedMapContract) -> u8 {
    match contract {
        NativeManagedMapContract::MoveThrough => 0,
        NativeManagedMapContract::ConsumeToTrivial => 1,
        NativeManagedMapContract::RetainedOutput => 2,
    }
}

fn mapper_tag(
    contract: NativeManagedMapContract,
    managed_plan: Option<&ManagedConsumedVectorMapPlan>,
    retained_plan: Option<&RetainedOutputMapPlan>,
) -> (u8, u64) {
    match contract {
        NativeManagedMapContract::MoveThrough | NativeManagedMapContract::ConsumeToTrivial => {
            match managed_plan.map(|plan| plan.mapper) {
                Some(ManagedSourceMapper::CallableIdentity) => (0, 0),
                Some(ManagedSourceMapper::CallableFunctionRefXor(mask)) => (1, mask),
                Some(ManagedSourceMapper::CallableToFunctionRefBits) => (2, 0),
                None => (u8::MAX, 0),
            }
        }
        NativeManagedMapContract::RetainedOutput => {
            match retained_plan.map(|plan| plan.code_mapper) {
                Some(RetainedOutputCodeMapper::I64ToFunctionRefXor(mask)) => (3, mask),
                None => (u8::MAX, 0),
            }
        }
    }
}

/// Builds the stable native contract without admitting process-local IDs.
#[allow(clippy::too_many_arguments)]
pub fn derive_native_managed_map_kernel_plan(
    target: &SelectedTarget,
    contract: NativeManagedMapContract,
    factory_lowering: FactoryEnvironmentLowering,
    source_layout: &VectorElementLayout,
    destination_layout: &VectorElementLayout,
    source_ownership: Option<&VectorElementOwnershipPlan>,
    destination_ownership: Option<&VectorElementOwnershipPlan>,
    managed_plan: Option<&ManagedConsumedVectorMapPlan>,
    retained_plan: Option<&RetainedOutputMapPlan>,
) -> NativeJitResult<NativeManagedMapKernelPlan> {
    target
        .validate_integrity()
        .map_err(|error| NativeJitError::TargetMismatch(error.to_string()))?;
    validate_plan_contract(
        contract,
        source_layout,
        destination_layout,
        source_ownership,
        destination_ownership,
        managed_plan,
        retained_plan,
    )?;
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&NATIVE_MANAGED_MAP_TRACE_VERSION.to_le_bytes());
    bytes.push(contract_tag(contract));
    bytes.push(match factory_lowering {
        FactoryEnvironmentLowering::SsaLiveAcrossMapper => 0,
        FactoryEnvironmentLowering::ReloadFromInvocationContext => 1,
    });
    let (mapper_kind, mapper_operand) = mapper_tag(contract, managed_plan, retained_plan);
    bytes.push(mapper_kind);
    bytes.extend_from_slice(&mapper_operand.to_le_bytes());
    push_fingerprint(&mut bytes, source_layout.stable_fingerprint.0);
    push_fingerprint(&mut bytes, destination_layout.stable_fingerprint.0);
    push_optional_ownership(&mut bytes, source_ownership);
    push_optional_ownership(&mut bytes, destination_ownership);
    match managed_plan {
        Some(plan) => {
            bytes.push(1);
            push_fingerprint(&mut bytes, plan.stable_fingerprint.0);
            bytes.extend_from_slice(&(plan.canonical_encoding.len() as u64).to_le_bytes());
            bytes.extend_from_slice(&plan.canonical_encoding);
        }
        None => bytes.push(0),
    }
    match retained_plan {
        Some(plan) => {
            bytes.push(1);
            push_fingerprint(&mut bytes, plan.stable_fingerprint.0);
            bytes.extend_from_slice(&(plan.canonical_encoding.len() as u64).to_le_bytes());
            bytes.extend_from_slice(&plan.canonical_encoding);
        }
        None => bytes.push(0),
    }
    bytes.extend_from_slice(&target.fingerprint.0.to_le_bytes());
    bytes.extend_from_slice(&target.layout.pointer_size.to_le_bytes());
    bytes.extend_from_slice(&target.layout.pointer_alignment.to_le_bytes());
    let canonical_encoding = bytes.into_boxed_slice();
    let stable_fingerprint = fingerprint_bytes(
        "loom.vector.native-managed-map-kernel.v1",
        &canonical_encoding,
    );
    Ok(NativeManagedMapKernelPlan {
        contract,
        factory_lowering,
        source_layout: source_layout.clone(),
        destination_layout: destination_layout.clone(),
        source_ownership: source_ownership.cloned(),
        destination_ownership: destination_ownership.cloned(),
        managed_plan: managed_plan.cloned(),
        retained_plan: retained_plan.cloned(),
        canonical_encoding,
        stable_fingerprint,
        target_fingerprint: target.fingerprint.0,
    })
}

#[allow(clippy::too_many_arguments)]
fn validate_plan_contract(
    contract: NativeManagedMapContract,
    source_layout: &VectorElementLayout,
    destination_layout: &VectorElementLayout,
    source_ownership: Option<&VectorElementOwnershipPlan>,
    destination_ownership: Option<&VectorElementOwnershipPlan>,
    managed_plan: Option<&ManagedConsumedVectorMapPlan>,
    retained_plan: Option<&RetainedOutputMapPlan>,
) -> NativeJitResult<()> {
    let valid = match contract {
        NativeManagedMapContract::MoveThrough => {
            matches!(
                managed_plan.map(|plan| (&plan.ownership_contract, &plan.destination)),
                Some((
                    ManagedMapperOwnershipContract::MoveInputManagedComponentToOutput { .. },
                    ManagedMapDestinationPlan::ManagedCallable { .. }
                ))
            ) && retained_plan.is_none()
                && source_ownership.is_some()
                && destination_ownership.is_some()
        }
        NativeManagedMapContract::ConsumeToTrivial => {
            matches!(
                managed_plan.map(|plan| (&plan.ownership_contract, &plan.destination)),
                Some((
                    ManagedMapperOwnershipContract::ConsumeInputManagedComponent { .. },
                    ManagedMapDestinationPlan::TrivialI64 { .. }
                ))
            ) && retained_plan.is_none()
                && source_ownership.is_some()
                && destination_ownership.is_none()
        }
        NativeManagedMapContract::RetainedOutput => {
            managed_plan.is_none()
                && retained_plan.is_some()
                && source_ownership.is_none()
                && destination_ownership.is_some()
        }
    };
    let identities_match = match contract {
        NativeManagedMapContract::MoveThrough | NativeManagedMapContract::ConsumeToTrivial => {
            let Some(plan) = managed_plan else {
                return Err(NativeJitError::InvalidInvocation(
                    "managed native map plan is missing".into(),
                ));
            };
            plan.source_layout_fingerprint == source_layout.stable_fingerprint
                && match &plan.destination {
                    ManagedMapDestinationPlan::ManagedCallable {
                        layout_fingerprint, ..
                    } => *layout_fingerprint == destination_layout.stable_fingerprint,
                    ManagedMapDestinationPlan::TrivialI64 { element } => {
                        element.layout_fingerprint == destination_layout.stable_fingerprint
                    }
                }
        }
        NativeManagedMapContract::RetainedOutput => {
            let Some(plan) = retained_plan else {
                return Err(NativeJitError::InvalidInvocation(
                    "retained-output native map plan is missing".into(),
                ));
            };
            plan.source_element.layout_fingerprint == source_layout.stable_fingerprint
                && plan.destination_layout_fingerprint == destination_layout.stable_fingerprint
        }
    };
    if !valid || !identities_match {
        return Err(NativeJitError::InvalidInvocation(
            "native managed-map ownership contract and bound plans disagree".into(),
        ));
    }
    Ok(())
}

fn push_optional_ownership(bytes: &mut Vec<u8>, plan: Option<&VectorElementOwnershipPlan>) {
    match plan {
        Some(plan) => {
            bytes.push(1);
            push_fingerprint(bytes, plan.stable_fingerprint.0);
            push_fingerprint(bytes, plan.drop_glue.0);
        }
        None => bytes.push(0),
    }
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

impl NativeManagedMapInvocationBacking {
    fn new(
        plan: &NativeManagedMapKernelPlan,
        target: &SelectedTarget,
        input: NativeManagedMapInput,
        factory_environment_bits: Option<u64>,
        faults: NativeObserverFaults,
    ) -> NativeJitResult<Self> {
        if target.layout.pointer_size != 8 {
            return Err(NativeJitError::UnsupportedValueShape(
                "V2.4C currently requires one 64-bit native target".into(),
            ));
        }
        let length = match &input {
            NativeManagedMapInput::Managed(values) => values.len(),
            NativeManagedMapInput::Trivial(values) => values.len(),
        };
        match (plan.contract, &input) {
            (
                NativeManagedMapContract::MoveThrough | NativeManagedMapContract::ConsumeToTrivial,
                NativeManagedMapInput::Managed(_),
            )
            | (NativeManagedMapContract::RetainedOutput, NativeManagedMapInput::Trivial(_)) => {}
            _ => {
                return Err(NativeJitError::InvalidInvocation(
                    "native managed-map source value shape does not match its contract".into(),
                ));
            }
        }
        let factory_bits = match plan.contract {
            NativeManagedMapContract::RetainedOutput => {
                factory_environment_bits.ok_or_else(|| {
                    NativeJitError::InvalidInvocation(
                        "retained-output native map requires one factory environment".into(),
                    )
                })?
            }
            _ if factory_environment_bits.is_some() => {
                return Err(NativeJitError::InvalidInvocation(
                    "managed-source native maps do not accept a factory environment".into(),
                ));
            }
            _ => 0,
        };
        let source_bytes = checked_payload_bytes(length, plan.source_layout.stride)?;
        let destination_bytes = checked_payload_bytes(length, plan.destination_layout.stride)?;
        let mut source_storage = vec![0_u64; source_bytes.div_ceil(8).max(1)].into_boxed_slice();
        let mut destination_storage =
            vec![0_u64; destination_bytes.div_ceil(8).max(1)].into_boxed_slice();
        let source_payload = source_storage.as_mut_ptr().cast::<u8>();
        let destination_payload = destination_storage.as_mut_ptr().cast::<u8>();
        let mut source_owned = vec![0_u8; length].into_boxed_slice();
        let mut destination_owned = vec![0_u8; length].into_boxed_slice();
        let environment_slots = match plan.contract {
            NativeManagedMapContract::RetainedOutput => 1,
            _ => length,
        };
        let mut environment_refcounts = vec![0_u32; environment_slots].into_boxed_slice();
        let mut environment_pointer_bits = vec![0_u64; environment_slots].into_boxed_slice();
        encode_source(
            plan,
            &input,
            source_payload,
            &mut source_owned,
            &mut environment_refcounts,
            &mut environment_pointer_bits,
            factory_bits,
        )?;
        let default_capacity = length
            .checked_mul(48)
            .and_then(|value| value.checked_add(64))
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation("native trace capacity overflow".into())
            })?;
        let capacity = faults.capacity.unwrap_or(default_capacity);
        let mut records = std::iter::repeat_with(MaybeUninit::uninit)
            .take(capacity)
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let (factory_owner, factory_borrow, factory_region) = plan
            .retained_plan
            .as_ref()
            .map(|retained| {
                (
                    retained.factory_contract.stable_fingerprint.0.0[0],
                    7_u32,
                    11_u32,
                )
            })
            .unwrap_or((0, 0, 0));
        let context = NativeManagedMapInvocationContext {
            records: records.as_mut_ptr(),
            record_capacity: capacity,
            record_count: 0,
            flags: 0,
            force_observer_failure_at: faults.force_failure_at.unwrap_or(usize::MAX),
            callback_count: 0,
            source_owned: source_owned.as_mut_ptr(),
            destination_owned: destination_owned.as_mut_ptr(),
            environment_refcounts: environment_refcounts.as_mut_ptr(),
            environment_pointer_bits: environment_pointer_bits.as_mut_ptr(),
            length,
            retain_count: 0,
            release_count: 0,
            post_map_drop_releases: 0,
            source_frees: 0,
            destination_frees: 0,
            destination_publications: 0,
            source_prefix: 0,
            destination_prefix: 0,
            retained_prefix: 0,
            factory_environment_bits: factory_bits,
            factory_owner,
            factory_borrow,
            factory_region,
            factory_lease_active: u8::from(
                plan.contract == NativeManagedMapContract::RetainedOutput,
            ),
            source_destroyed: 0,
            destination_published: 0,
        };
        Ok(Self {
            records,
            source_storage,
            destination_storage,
            source_payload,
            destination_payload,
            source_owned,
            destination_owned,
            environment_refcounts,
            environment_pointer_bits,
            context,
        })
    }

    fn finish(
        &mut self,
        plan: &NativeManagedMapKernelPlan,
        failure_index: Option<u32>,
    ) -> NativeJitResult<NativeManagedMapReport> {
        let observer_flags = self.context.flags;
        let aborted = failure_index.is_some();
        // Observer faults are reported only after the ownership lifecycle has
        // reached and passed its independently checked terminal state.
        validate_terminal_state(self, plan.contract, aborted)?;
        if observer_flags != 0 {
            return Err(NativeJitError::ManagedVectorTraceObserver(format!(
                "native managed-map invocation latched flags 0x{observer_flags:x}"
            )));
        }
        if self.context.record_count > self.records.len() {
            return Err(NativeJitError::ManagedVectorTraceObserver(
                "native managed-map sink count exceeds its fixed capacity".into(),
            ));
        }
        let records = (0..self.context.record_count)
            .map(|index| unsafe { self.records[index].assume_init_read() })
            .collect::<Vec<_>>();
        let (semantic, physical) = decode_records(plan, &records)?;
        let values = if aborted {
            NativeManagedMapValues::Aborted
        } else {
            decode_destination(plan, self.destination_payload, self.context.length)?
        };
        let canonical_semantic_bytes = encode_semantic_trace(&semantic);
        let stable_trace_fingerprint = fingerprint_bytes(
            "loom.vector.native-managed-map-trace.v1",
            &canonical_semantic_bytes,
        );
        let report = NativeManagedMapReport {
            contract: plan.contract,
            source_length: u32::try_from(self.context.length).map_err(|_| {
                NativeJitError::ManagedVectorTraceObserver(
                    "native managed-map length exceeds the trace protocol".into(),
                )
            })?,
            factory_environment_bits: (plan.contract == NativeManagedMapContract::RetainedOutput)
                .then_some(self.context.factory_environment_bits),
            values,
            semantic: semantic.into_boxed_slice(),
            physical: physical.into_boxed_slice(),
            canonical_semantic_bytes,
            stable_trace_fingerprint,
            retains: self.context.retain_count,
            releases: self.context.release_count,
            post_map_drop_releases: self.context.post_map_drop_releases,
            source_frees: self.context.source_frees,
            destination_frees: self.context.destination_frees,
            destination_publications: self.context.destination_publications,
            factory_lease_active: self.context.factory_lease_active != 0,
            observer_flags,
        };
        verify_native_managed_map_report(plan, &report, failure_index)?;
        Ok(report)
    }
}

fn checked_payload_bytes(length: usize, stride: u32) -> NativeJitResult<usize> {
    length
        .checked_mul(stride as usize)
        .ok_or_else(|| NativeJitError::InvalidInvocation("native map payload overflow".into()))
}

fn callable_components<'a>(
    layout: &'a VectorElementLayout,
    ownership: &VectorElementOwnershipPlan,
) -> NativeJitResult<(
    &'a crate::lir::module::RepresentationMemoryComponent,
    &'a crate::lir::module::RepresentationMemoryComponent,
)> {
    if ownership.element_layout_fingerprint != layout.stable_fingerprint
        || layout.components.len() != 2
        || ownership.managed_components.len() != 1
    {
        return Err(NativeJitError::InvalidInvocation(
            "native callable layout and ownership plan disagree".into(),
        ));
    }
    let function = layout
        .components
        .iter()
        .find(|component| component.ty == LirType::FunctionRef)
        .ok_or_else(|| NativeJitError::UnsupportedValueShape("FunctionRef is missing".into()))?;
    let environment = layout
        .components
        .iter()
        .find(|component| component.ty == LirType::EnvironmentRef)
        .ok_or_else(|| NativeJitError::UnsupportedValueShape("EnvironmentRef is missing".into()))?;
    if ownership.managed_components[0].semantic_path.as_ref() != environment.path.as_slice() {
        return Err(NativeJitError::InvalidInvocation(
            "native managed component path does not match the callable layout".into(),
        ));
    }
    Ok((function, environment))
}

fn i64_component(
    layout: &VectorElementLayout,
) -> NativeJitResult<&crate::lir::module::RepresentationMemoryComponent> {
    if layout.components.len() != 1 || layout.components[0].ty != LirType::I64 {
        return Err(NativeJitError::UnsupportedValueShape(
            "native V2.4C trivial carrier must be exactly one I64 component".into(),
        ));
    }
    Ok(&layout.components[0])
}

fn encode_source(
    plan: &NativeManagedMapKernelPlan,
    input: &NativeManagedMapInput,
    payload: *mut u8,
    source_owned: &mut [u8],
    refcounts: &mut [u32],
    pointer_bits: &mut [u64],
    factory_bits: u64,
) -> NativeJitResult<()> {
    match (plan.contract, input) {
        (
            NativeManagedMapContract::MoveThrough | NativeManagedMapContract::ConsumeToTrivial,
            NativeManagedMapInput::Managed(values),
        ) => {
            let ownership = plan.source_ownership.as_ref().ok_or_else(|| {
                NativeJitError::InvalidInvocation("source ownership plan is missing".into())
            })?;
            let (function, environment) = callable_components(&plan.source_layout, ownership)?;
            for (index, value) in values.iter().enumerate() {
                if value.logical_atom != ManagedMapLogicalAtomId(index as u64 + 1) {
                    return Err(NativeJitError::InvalidInvocation(
                        "native managed-map source logical identity is noncanonical".into(),
                    ));
                }
                let base = index * plan.source_layout.stride as usize;
                unsafe {
                    payload
                        .add(base + function.offset as usize)
                        .cast::<u64>()
                        .write(value.function_ref_bits);
                    payload
                        .add(base + environment.offset as usize)
                        .cast::<u64>()
                        .write(value.environment_ref_bits);
                }
                source_owned[index] = 1;
                refcounts[index] = 1;
                pointer_bits[index] = value.environment_ref_bits;
            }
        }
        (NativeManagedMapContract::RetainedOutput, NativeManagedMapInput::Trivial(values)) => {
            let component = i64_component(&plan.source_layout)?;
            for (index, value) in values.iter().copied().enumerate() {
                let base = index * plan.source_layout.stride as usize;
                unsafe {
                    payload
                        .add(base + component.offset as usize)
                        .cast::<i64>()
                        .write(value);
                }
            }
            if let Some(slot) = refcounts.first_mut() {
                *slot = 1;
            }
            if let Some(slot) = pointer_bits.first_mut() {
                *slot = factory_bits;
            }
        }
        _ => {
            return Err(NativeJitError::InvalidInvocation(
                "source encoder received the wrong contract shape".into(),
            ));
        }
    }
    Ok(())
}

fn decode_destination(
    plan: &NativeManagedMapKernelPlan,
    payload: *const u8,
    length: usize,
) -> NativeJitResult<NativeManagedMapValues> {
    match plan.contract {
        NativeManagedMapContract::MoveThrough | NativeManagedMapContract::RetainedOutput => {
            let ownership = plan.destination_ownership.as_ref().ok_or_else(|| {
                NativeJitError::InvalidInvocation("destination ownership plan is missing".into())
            })?;
            let (function, environment) = callable_components(&plan.destination_layout, ownership)?;
            let retained_plan = if plan.contract == NativeManagedMapContract::RetainedOutput {
                Some(plan.retained_plan.as_ref().ok_or_else(|| {
                    NativeJitError::InvalidInvocation("retained-output plan is missing".into())
                })?)
            } else {
                None
            };
            Ok(NativeManagedMapValues::Managed(
                (0..length)
                    .map(|index| {
                        let base = index * plan.destination_layout.stride as usize;
                        NativeManagedMapCallable {
                            function_ref_bits: unsafe {
                                payload
                                    .add(base + function.offset as usize)
                                    .cast::<u64>()
                                    .read()
                            },
                            environment_ref_bits: unsafe {
                                payload
                                    .add(base + environment.offset as usize)
                                    .cast::<u64>()
                                    .read()
                            },
                            logical_atom: match plan.contract {
                                NativeManagedMapContract::MoveThrough => {
                                    logical_destination(index as u32)
                                }
                                NativeManagedMapContract::RetainedOutput => retained_destination(
                                    retained_plan
                                        .expect("retained plan checked before destination decode"),
                                    index as u32,
                                ),
                                NativeManagedMapContract::ConsumeToTrivial => unreachable!(),
                            },
                        }
                    })
                    .collect(),
            ))
        }
        NativeManagedMapContract::ConsumeToTrivial => {
            let component = i64_component(&plan.destination_layout)?;
            Ok(NativeManagedMapValues::Trivial(
                (0..length)
                    .map(|index| {
                        let base = index * plan.destination_layout.stride as usize;
                        unsafe {
                            payload
                                .add(base + component.offset as usize)
                                .cast::<i64>()
                                .read()
                        }
                    })
                    .collect(),
            ))
        }
    }
}

fn validate_terminal_state(
    backing: &NativeManagedMapInvocationBacking,
    contract: NativeManagedMapContract,
    aborted: bool,
) -> NativeJitResult<()> {
    let context = &backing.context;
    if context.source_frees != 1
        || context.source_destroyed == 0
        || context.factory_lease_active != 0
        || backing.source_owned.iter().any(|owned| *owned != 0)
        || backing.destination_owned.iter().any(|owned| *owned != 0)
        || backing
            .environment_refcounts
            .iter()
            .any(|count| *count != 0)
    {
        return Err(NativeJitError::ManagedVectorTraceObserver(
            "native managed-map ownership ledger did not balance".into(),
        ));
    }
    if aborted {
        if context.destination_frees != 1
            || context.destination_publications != 0
            || context.destination_published != 0
        {
            return Err(NativeJitError::ManagedVectorTraceObserver(format!(
                "aborted native map terminal mismatch: frees={}, publications={}, published={}",
                context.destination_frees,
                context.destination_publications,
                context.destination_published
            )));
        }
    } else if context.destination_publications != 1
        || context.destination_published == 0
        || context.destination_frees != 1
    {
        return Err(NativeJitError::ManagedVectorTraceObserver(
            "successful native map did not publish and subsequently drop its destination".into(),
        ));
    }
    let expected_retains = if contract == NativeManagedMapContract::RetainedOutput && !aborted {
        context.length as u32
    } else if contract == NativeManagedMapContract::RetainedOutput {
        context.source_prefix
    } else {
        0
    };
    if context.retain_count != expected_retains {
        return Err(NativeJitError::ManagedVectorTraceObserver(
            "native retained-output count disagrees with its committed prefix".into(),
        ));
    }
    Ok(())
}

unsafe fn invocation_context<'a>(
    raw: *mut NativeManagedMapInvocationContext,
) -> Option<&'a mut NativeManagedMapInvocationContext> {
    if raw.is_null() {
        None
    } else {
        Some(unsafe { &mut *raw })
    }
}

unsafe fn read_u8(pointer: *mut u8, length: usize, index: usize) -> Option<u8> {
    if pointer.is_null() || index >= length {
        None
    } else {
        Some(unsafe { pointer.add(index).read() })
    }
}

unsafe fn write_u8(pointer: *mut u8, length: usize, index: usize, value: u8) -> bool {
    if pointer.is_null() || index >= length {
        false
    } else {
        unsafe { pointer.add(index).write(value) };
        true
    }
}

unsafe fn read_u32(pointer: *mut u32, length: usize, index: usize) -> Option<u32> {
    if pointer.is_null() || index >= length {
        None
    } else {
        Some(unsafe { pointer.add(index).read() })
    }
}

unsafe fn write_u32(pointer: *mut u32, length: usize, index: usize, value: u32) -> bool {
    if pointer.is_null() || index >= length {
        false
    } else {
        unsafe { pointer.add(index).write(value) };
        true
    }
}

unsafe fn push_record(
    context: &mut NativeManagedMapInvocationContext,
    channel: usize,
    kind: usize,
    args: [u64; 8],
) {
    let ordinal = context.callback_count;
    context.callback_count = context.callback_count.wrapping_add(1);
    if ordinal == context.force_observer_failure_at {
        context.flags |= FLAG_OBSERVER_FAILURE;
    }
    if context.records.is_null() || context.record_count >= context.record_capacity {
        context.flags |= FLAG_TRACE_OVERFLOW;
        return;
    }
    unsafe {
        context
            .records
            .add(context.record_count)
            .write(MaybeUninit::new(NativeMapRecord {
                channel: channel as u32,
                kind: kind as u32,
                args,
            }));
    }
    context.record_count = context.record_count.wrapping_add(1);
}

/// Fixed-capacity invocation-local observer. It performs no allocation,
/// formatting, locking, indexing, or unwinding.
unsafe extern "C" fn native_managed_map_trace(
    raw: *mut NativeManagedMapInvocationContext,
    channel: usize,
    kind: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: usize,
    a6: usize,
    a7: usize,
) -> i32 {
    let Some(context) = (unsafe { invocation_context(raw) }) else {
        return 1;
    };
    let valid = match channel {
        CHANNEL_SEMANTIC => (EVENT_DESTINATION_ALLOCATED..=EVENT_ABORT_COMPLETED).contains(&kind),
        CHANNEL_PHYSICAL => (usize::from(ACCESS_SOURCE_LOAD)
            ..=usize::from(ACCESS_ABORT_SOURCE_RELEASE_LOAD))
            .contains(&kind),
        CHANNEL_POST_MAP_DROP => kind == EVENT_DESTINATION_PREFIX_RELEASED,
        _ => false,
    };
    if !valid {
        context.flags |= FLAG_INVALID_EVENT;
    }
    unsafe {
        push_record(
            context,
            channel,
            kind,
            [
                a0 as u64, a1 as u64, a2 as u64, a3 as u64, a4 as u64, a5 as u64, a6 as u64,
                a7 as u64,
            ],
        );
    }
    0
}

fn clobber_pressure(mut seed: u64) -> u64 {
    let mut lanes = [
        seed,
        seed ^ 0x9e37_79b1_85eb_ca87,
        seed.rotate_left(7),
        seed.rotate_left(13),
        seed.rotate_left(29),
        seed.wrapping_mul(3),
        seed.wrapping_mul(5),
        seed.wrapping_mul(7),
    ];
    let mut ordinal = 0_u32;
    while ordinal < 8 {
        let index = ordinal as usize;
        lanes[index] = lanes[index]
            .wrapping_add(lanes[(index + 3) & 7])
            .rotate_left(ordinal + 1);
        seed ^= lanes[index];
        ordinal = ordinal.wrapping_add(1);
    }
    std::hint::black_box(seed)
}

unsafe extern "C" fn native_move_mapper(
    raw: *mut NativeManagedMapInvocationContext,
    index: usize,
    function_ref: u64,
    environment_ref: u64,
    mask: u64,
) -> u64 {
    let Some(context) = (unsafe { invocation_context(raw) }) else {
        return 0;
    };
    if index >= context.length {
        context.flags |= FLAG_CONTEXT_MISMATCH;
        return 0;
    }
    let _ = clobber_pressure(function_ref ^ environment_ref ^ index as u64);
    function_ref ^ mask
}

unsafe extern "C" fn native_consume_mapper(
    raw: *mut NativeManagedMapInvocationContext,
    index: usize,
    function_ref: u64,
    environment_ref: u64,
) -> i64 {
    let Some(context) = (unsafe { invocation_context(raw) }) else {
        return 0;
    };
    if index >= context.length {
        context.flags |= FLAG_CONTEXT_MISMATCH;
        return 0;
    }
    let _ = clobber_pressure(function_ref ^ environment_ref ^ index as u64);
    function_ref as i64
}

unsafe extern "C" fn native_retained_mapper(
    raw: *mut NativeManagedMapInvocationContext,
    index: usize,
    input: i64,
    mask: u64,
) -> u64 {
    let Some(context) = (unsafe { invocation_context(raw) }) else {
        return 0;
    };
    if index >= context.length {
        context.flags |= FLAG_CONTEXT_MISMATCH;
        return 0;
    }
    let _ = clobber_pressure(input as u64 ^ index as u64);
    input as u64 ^ mask
}

unsafe extern "C" fn native_factory_environment(
    raw: *mut NativeManagedMapInvocationContext,
    index: usize,
) -> u64 {
    let Some(context) = (unsafe { invocation_context(raw) }) else {
        return 0;
    };
    if index >= context.length || context.factory_lease_active == 0 {
        context.flags |= FLAG_CONTEXT_MISMATCH;
        return 0;
    }
    context.factory_environment_bits
}

unsafe extern "C" fn native_move_publish(
    raw: *mut NativeManagedMapInvocationContext,
    index: usize,
) -> i32 {
    let Some(context) = (unsafe { invocation_context(raw) }) else {
        return 1;
    };
    if index != context.source_prefix as usize
        || index != context.destination_prefix as usize
        || unsafe { read_u8(context.source_owned, context.length, index) } != Some(1)
        || unsafe { read_u8(context.destination_owned, context.length, index) } != Some(0)
        || unsafe { !write_u8(context.source_owned, context.length, index, 0) }
        || unsafe { !write_u8(context.destination_owned, context.length, index, 1) }
    {
        context.flags |= FLAG_OWNERSHIP_VIOLATION;
        return 1;
    }
    context.source_prefix = context.source_prefix.wrapping_add(1);
    context.destination_prefix = context.destination_prefix.wrapping_add(1);
    0
}

unsafe extern "C" fn native_consume_publish(
    raw: *mut NativeManagedMapInvocationContext,
    index: usize,
) -> i32 {
    let Some(context) = (unsafe { invocation_context(raw) }) else {
        return 1;
    };
    if index != context.source_prefix as usize
        || index != context.destination_prefix as usize
        || unsafe { read_u8(context.source_owned, context.length, index) } != Some(0)
    {
        context.flags |= FLAG_OWNERSHIP_VIOLATION;
        return 1;
    }
    context.source_prefix = context.source_prefix.wrapping_add(1);
    context.destination_prefix = context.destination_prefix.wrapping_add(1);
    0
}

unsafe extern "C" fn native_retained_publish(
    raw: *mut NativeManagedMapInvocationContext,
    index: usize,
) -> i32 {
    let Some(context) = (unsafe { invocation_context(raw) }) else {
        return 1;
    };
    if index != context.source_prefix as usize
        || index != context.destination_prefix as usize
        || index != context.retained_prefix as usize
        || unsafe { read_u8(context.destination_owned, context.length, index) } != Some(1)
    {
        context.flags |= FLAG_OWNERSHIP_VIOLATION;
        return 1;
    }
    context.source_prefix = context.source_prefix.wrapping_add(1);
    context.destination_prefix = context.destination_prefix.wrapping_add(1);
    context.retained_prefix = context.retained_prefix.wrapping_add(1);
    0
}

unsafe extern "C" fn native_retain_output(
    raw: *mut NativeManagedMapInvocationContext,
    index: usize,
    environment_ref: u64,
) -> i32 {
    let Some(context) = (unsafe { invocation_context(raw) }) else {
        return 1;
    };
    let Some(current) = (unsafe { read_u32(context.environment_refcounts, 1, 0) }) else {
        context.flags |= FLAG_CONTEXT_MISMATCH;
        return 1;
    };
    if index >= context.length
        || environment_ref != context.factory_environment_bits
        || context.factory_lease_active == 0
        || current == u32::MAX
        || unsafe { read_u8(context.destination_owned, context.length, index) } != Some(0)
        || unsafe { !write_u32(context.environment_refcounts, 1, 0, current + 1) }
        || unsafe { !write_u8(context.destination_owned, context.length, index, 1) }
    {
        context.flags |= FLAG_OWNERSHIP_VIOLATION;
        return 1;
    }
    context.retain_count = context.retain_count.wrapping_add(1);
    let _ = clobber_pressure(environment_ref ^ index as u64);
    0
}

unsafe extern "C" fn native_release_source(
    raw: *mut NativeManagedMapInvocationContext,
    index: usize,
    environment_ref: u64,
) -> i32 {
    let Some(context) = (unsafe { invocation_context(raw) }) else {
        return 1;
    };
    let Some(current) = (unsafe { read_u32(context.environment_refcounts, context.length, index) })
    else {
        context.flags |= FLAG_CONTEXT_MISMATCH;
        return 1;
    };
    if current == 0
        || unsafe { read_u8(context.source_owned, context.length, index) } != Some(1)
        || unsafe {
            !write_u32(
                context.environment_refcounts,
                context.length,
                index,
                current - 1,
            )
        }
        || unsafe { !write_u8(context.source_owned, context.length, index, 0) }
    {
        context.flags |= FLAG_RC_UNDERFLOW;
        return 1;
    }
    context.release_count = context.release_count.wrapping_add(1);
    let _ = clobber_pressure(environment_ref ^ index as u64);
    0
}

unsafe fn release_destination_slot(
    context: &mut NativeManagedMapInvocationContext,
    index: usize,
    environment_ref: u64,
    post_map: usize,
    slot: usize,
    slot_count: usize,
) -> i32 {
    let Some(current) = (unsafe { read_u32(context.environment_refcounts, slot_count, slot) })
    else {
        context.flags |= FLAG_CONTEXT_MISMATCH;
        return 1;
    };
    if current == 0
        || unsafe { read_u8(context.destination_owned, context.length, index) } != Some(1)
        || unsafe { !write_u32(context.environment_refcounts, slot_count, slot, current - 1) }
        || unsafe { !write_u8(context.destination_owned, context.length, index, 0) }
    {
        context.flags |= FLAG_RC_UNDERFLOW;
        return 1;
    }
    if post_map != 0 {
        context.post_map_drop_releases = context.post_map_drop_releases.wrapping_add(1);
    } else {
        context.release_count = context.release_count.wrapping_add(1);
    }
    let _ = clobber_pressure(environment_ref ^ index as u64);
    0
}

unsafe extern "C" fn native_release_moved_destination(
    raw: *mut NativeManagedMapInvocationContext,
    index: usize,
    environment_ref: u64,
    post_map: usize,
) -> i32 {
    let Some(context) = (unsafe { invocation_context(raw) }) else {
        return 1;
    };
    unsafe {
        release_destination_slot(
            context,
            index,
            environment_ref,
            post_map,
            index,
            context.length,
        )
    }
}

unsafe extern "C" fn native_release_retained_destination(
    raw: *mut NativeManagedMapInvocationContext,
    index: usize,
    environment_ref: u64,
    post_map: usize,
) -> i32 {
    let Some(context) = (unsafe { invocation_context(raw) }) else {
        return 1;
    };
    if environment_ref != context.factory_environment_bits {
        context.flags |= FLAG_CONTEXT_MISMATCH;
        return 1;
    }
    unsafe { release_destination_slot(context, index, environment_ref, post_map, 0, 1) }
}

unsafe extern "C" fn native_release_factory_owner(
    raw: *mut NativeManagedMapInvocationContext,
) -> i32 {
    let Some(context) = (unsafe { invocation_context(raw) }) else {
        return 1;
    };
    let Some(current) = (unsafe { read_u32(context.environment_refcounts, 1, 0) }) else {
        context.flags |= FLAG_CONTEXT_MISMATCH;
        return 1;
    };
    if current == 0 || unsafe { !write_u32(context.environment_refcounts, 1, 0, current - 1) } {
        context.flags |= FLAG_RC_UNDERFLOW;
        return 1;
    }
    0
}

unsafe extern "C" fn native_finalize_source(raw: *mut NativeManagedMapInvocationContext) -> i32 {
    let Some(context) = (unsafe { invocation_context(raw) }) else {
        return 1;
    };
    if context.source_destroyed != 0 {
        context.flags |= FLAG_OWNERSHIP_VIOLATION;
        return 1;
    }
    context.source_destroyed = 1;
    context.source_frees = context.source_frees.wrapping_add(1);
    0
}

unsafe extern "C" fn native_publish_destination(
    raw: *mut NativeManagedMapInvocationContext,
) -> i32 {
    let Some(context) = (unsafe { invocation_context(raw) }) else {
        return 1;
    };
    if context.destination_published != 0
        || context.source_prefix as usize != context.length
        || context.destination_prefix as usize != context.length
    {
        context.flags |= FLAG_OWNERSHIP_VIOLATION;
        return 1;
    }
    context.destination_published = 1;
    context.destination_publications = context.destination_publications.wrapping_add(1);
    0
}

unsafe extern "C" fn native_free_destination(raw: *mut NativeManagedMapInvocationContext) -> i32 {
    let Some(context) = (unsafe { invocation_context(raw) }) else {
        return 1;
    };
    context.destination_frees = context.destination_frees.wrapping_add(1);
    0
}

unsafe extern "C" fn native_release_factory_lease(
    raw: *mut NativeManagedMapInvocationContext,
) -> i32 {
    let Some(context) = (unsafe { invocation_context(raw) }) else {
        return 1;
    };
    if context.factory_lease_active == 0 {
        context.flags |= FLAG_OWNERSHIP_VIOLATION;
        return 1;
    }
    context.factory_lease_active = 0;
    0
}

struct ImportedMapFunctions {
    trace: FuncId,
    move_mapper: FuncId,
    consume_mapper: FuncId,
    retained_mapper: FuncId,
    factory_environment: FuncId,
    move_publish: FuncId,
    consume_publish: FuncId,
    retained_publish: FuncId,
    retain_output: FuncId,
    release_source: FuncId,
    release_moved_destination: FuncId,
    release_retained_destination: FuncId,
    release_factory_owner: FuncId,
    finalize_source: FuncId,
    publish_destination: FuncId,
    free_destination: FuncId,
    release_factory_lease: FuncId,
}

/// Implements `impl:COLL-VECTOR-MANAGED-MAP-NATIVE-KERNEL`.
/// Validates `impl:COLL-VECTOR-MANAGED-MAP-NATIVE-KERNEL-VALIDATOR`.
pub fn compile_native_managed_map_kernel(
    target_layout: &SelectedTarget,
    plan: &NativeManagedMapKernelPlan,
) -> NativeJitResult<NativeManagedMapKernel> {
    if plan.target_fingerprint != target_layout.fingerprint.0
        || target_layout.layout.pointer_size != 8
    {
        return Err(NativeJitError::TargetMismatch(
            "native managed-map plan does not match the selected 64-bit target".into(),
        ));
    }
    let rebuilt = derive_native_managed_map_kernel_plan(
        target_layout,
        plan.contract,
        plan.factory_lowering,
        &plan.source_layout,
        &plan.destination_layout,
        plan.source_ownership.as_ref(),
        plan.destination_ownership.as_ref(),
        plan.managed_plan.as_ref(),
        plan.retained_plan.as_ref(),
    )?;
    if rebuilt.stable_fingerprint != plan.stable_fingerprint
        || rebuilt.canonical_encoding != plan.canonical_encoding
    {
        return Err(NativeJitError::InvalidInvocation(
            "native managed-map plan failed canonical reconstruction".into(),
        ));
    }
    let geometry = NativeMapGeometry::for_plan(plan)?;
    let isa = target::host_isa(target_layout)?;
    let mut jit_builder = JITBuilder::with_isa(isa, default_libcall_names());
    install_symbols(&mut jit_builder);
    let mut module = JITModule::new(jit_builder);
    let pointer = module.target_config().pointer_type();
    if pointer != types::I64 {
        return Err(NativeJitError::UnsupportedValueShape(
            "V2.4C currently requires a 64-bit Cranelift pointer type".into(),
        ));
    }
    let imported = declare_imports(&mut module, pointer)?;
    let mut context = module.make_context();
    context.func.name = UserFuncName::user(24, u32::from(contract_tag(plan.contract)));
    context.func.signature = module.make_signature();
    for _ in 0..5 {
        context.func.signature.params.push(AbiParam::new(pointer));
    }
    context
        .func
        .signature
        .returns
        .push(AbiParam::new(types::I32));
    let entry = module.declare_function(
        match plan.contract {
            NativeManagedMapContract::MoveThrough => "loom_native_map_move_through",
            NativeManagedMapContract::ConsumeToTrivial => "loom_native_map_consume_trivial",
            NativeManagedMapContract::RetainedOutput => "loom_native_map_retained_output",
        },
        Linkage::Local,
        &context.func.signature,
    )?;
    let mut audit = emit_kernel(
        &mut context.func,
        &mut module,
        &imported,
        plan,
        &geometry,
        pointer,
    )?;
    let clif = context.func.display().to_string();
    module.define_function(entry, &mut context)?;
    audit.native_code_bytes = context
        .compiled_code()
        .map(|code| code.code_buffer().len())
        .unwrap_or(0);
    module
        .finalize_definitions()
        .map_err(|error| NativeJitError::Cranelift(error.to_string()))?;
    let entry = unsafe { std::mem::transmute(module.get_finalized_function(entry)) };
    Ok(NativeManagedMapKernel {
        module: Some(module),
        entry,
        plan: plan.clone(),
        target: target_layout.clone(),
        clif,
        audit,
        _not_send_or_sync: PhantomData,
        _pinned_artifact: PhantomPinned,
    })
}

fn install_symbols(builder: &mut JITBuilder) {
    builder.symbol(
        "loom_native_map_trace",
        native_managed_map_trace as *const u8,
    );
    builder.symbol("loom_native_move_mapper", native_move_mapper as *const u8);
    builder.symbol(
        "loom_native_consume_mapper",
        native_consume_mapper as *const u8,
    );
    builder.symbol(
        "loom_native_retained_mapper",
        native_retained_mapper as *const u8,
    );
    builder.symbol(
        "loom_native_factory_environment",
        native_factory_environment as *const u8,
    );
    builder.symbol("loom_native_move_publish", native_move_publish as *const u8);
    builder.symbol(
        "loom_native_consume_publish",
        native_consume_publish as *const u8,
    );
    builder.symbol(
        "loom_native_retained_publish",
        native_retained_publish as *const u8,
    );
    builder.symbol(
        "loom_native_retain_output",
        native_retain_output as *const u8,
    );
    builder.symbol(
        "loom_native_release_source",
        native_release_source as *const u8,
    );
    builder.symbol(
        "loom_native_release_moved_destination",
        native_release_moved_destination as *const u8,
    );
    builder.symbol(
        "loom_native_release_retained_destination",
        native_release_retained_destination as *const u8,
    );
    builder.symbol(
        "loom_native_release_factory_owner",
        native_release_factory_owner as *const u8,
    );
    builder.symbol(
        "loom_native_finalize_source",
        native_finalize_source as *const u8,
    );
    builder.symbol(
        "loom_native_publish_destination",
        native_publish_destination as *const u8,
    );
    builder.symbol(
        "loom_native_free_destination",
        native_free_destination as *const u8,
    );
    builder.symbol(
        "loom_native_release_factory_lease",
        native_release_factory_lease as *const u8,
    );
}

fn signature(
    module: &JITModule,
    params: &[cranelift_codegen::ir::Type],
    returns: &[cranelift_codegen::ir::Type],
) -> cranelift_codegen::ir::Signature {
    let mut signature = module.make_signature();
    signature
        .params
        .extend(params.iter().copied().map(AbiParam::new));
    signature
        .returns
        .extend(returns.iter().copied().map(AbiParam::new));
    signature
}

fn declare_imports(
    module: &mut JITModule,
    pointer: cranelift_codegen::ir::Type,
) -> NativeJitResult<ImportedMapFunctions> {
    let trace_signature = signature(module, &[pointer; 11], &[types::I32]);
    let move_mapper_signature = signature(
        module,
        &[pointer, pointer, types::I64, types::I64, types::I64],
        &[types::I64],
    );
    let consume_mapper_signature = signature(
        module,
        &[pointer, pointer, types::I64, types::I64],
        &[types::I64],
    );
    let retained_mapper_signature = signature(
        module,
        &[pointer, pointer, types::I64, types::I64],
        &[types::I64],
    );
    let factory_signature = signature(module, &[pointer, pointer], &[types::I64]);
    let index_status_signature = signature(module, &[pointer, pointer], &[types::I32]);
    let retain_release_signature =
        signature(module, &[pointer, pointer, types::I64], &[types::I32]);
    let release_destination_signature = signature(
        module,
        &[pointer, pointer, types::I64, pointer],
        &[types::I32],
    );
    let context_status_signature = signature(module, &[pointer], &[types::I32]);
    Ok(ImportedMapFunctions {
        trace: module.declare_function(
            "loom_native_map_trace",
            Linkage::Import,
            &trace_signature,
        )?,
        move_mapper: module.declare_function(
            "loom_native_move_mapper",
            Linkage::Import,
            &move_mapper_signature,
        )?,
        consume_mapper: module.declare_function(
            "loom_native_consume_mapper",
            Linkage::Import,
            &consume_mapper_signature,
        )?,
        retained_mapper: module.declare_function(
            "loom_native_retained_mapper",
            Linkage::Import,
            &retained_mapper_signature,
        )?,
        factory_environment: module.declare_function(
            "loom_native_factory_environment",
            Linkage::Import,
            &factory_signature,
        )?,
        move_publish: module.declare_function(
            "loom_native_move_publish",
            Linkage::Import,
            &index_status_signature,
        )?,
        consume_publish: module.declare_function(
            "loom_native_consume_publish",
            Linkage::Import,
            &index_status_signature,
        )?,
        retained_publish: module.declare_function(
            "loom_native_retained_publish",
            Linkage::Import,
            &index_status_signature,
        )?,
        retain_output: module.declare_function(
            "loom_native_retain_output",
            Linkage::Import,
            &retain_release_signature,
        )?,
        release_source: module.declare_function(
            "loom_native_release_source",
            Linkage::Import,
            &retain_release_signature,
        )?,
        release_moved_destination: module.declare_function(
            "loom_native_release_moved_destination",
            Linkage::Import,
            &release_destination_signature,
        )?,
        release_retained_destination: module.declare_function(
            "loom_native_release_retained_destination",
            Linkage::Import,
            &release_destination_signature,
        )?,
        release_factory_owner: module.declare_function(
            "loom_native_release_factory_owner",
            Linkage::Import,
            &context_status_signature,
        )?,
        finalize_source: module.declare_function(
            "loom_native_finalize_source",
            Linkage::Import,
            &context_status_signature,
        )?,
        publish_destination: module.declare_function(
            "loom_native_publish_destination",
            Linkage::Import,
            &context_status_signature,
        )?,
        free_destination: module.declare_function(
            "loom_native_free_destination",
            Linkage::Import,
            &context_status_signature,
        )?,
        release_factory_lease: module.declare_function(
            "loom_native_release_factory_lease",
            Linkage::Import,
            &context_status_signature,
        )?,
    })
}

#[derive(Clone, Debug)]
struct NativeMapComponent {
    path: Box<[u16]>,
    offset: u32,
    ty: LirType,
    width: u32,
    alignment: u32,
}

#[derive(Clone, Debug)]
struct NativeMapGeometry {
    source_stride: u32,
    destination_stride: u32,
    source_components: Box<[NativeMapComponent]>,
    destination_components: Box<[NativeMapComponent]>,
}

impl NativeMapGeometry {
    fn for_plan(plan: &NativeManagedMapKernelPlan) -> NativeJitResult<Self> {
        let convert = |layout: &VectorElementLayout| {
            layout
                .components
                .iter()
                .map(|component| {
                    let width = match component.ty {
                        LirType::I64 | LirType::FunctionRef | LirType::EnvironmentRef => 8,
                        _ => 0,
                    };
                    NativeMapComponent {
                        path: component.path.iter().copied().collect(),
                        offset: component.offset,
                        ty: component.ty,
                        width,
                        alignment: component.alignment,
                    }
                })
                .collect::<Box<[_]>>()
        };
        let geometry = Self {
            source_stride: plan.source_layout.stride,
            destination_stride: plan.destination_layout.stride,
            source_components: convert(&plan.source_layout),
            destination_components: convert(&plan.destination_layout),
        };
        if geometry
            .source_components
            .iter()
            .chain(geometry.destination_components.iter())
            .any(|component| {
                component.width != 8
                    || component.alignment == 0
                    || component.offset % component.alignment != 0
            })
        {
            return Err(NativeJitError::UnsupportedValueShape(
                "V2.4C accepts only exact naturally aligned 64-bit direct components".into(),
            ));
        }
        Ok(geometry)
    }
}

fn append_loop_params(
    builder: &mut FunctionBuilder<'_>,
    block: cranelift_codegen::ir::Block,
    pointer: cranelift_codegen::ir::Type,
) {
    for _ in 0..6 {
        builder.append_block_param(block, pointer);
    }
}

fn block_arguments(values: &[Value]) -> Vec<BlockArg> {
    values.iter().copied().map(BlockArg::Value).collect()
}

fn emit_call(
    builder: &mut FunctionBuilder<'_>,
    function: FuncRef,
    args: &[Value],
) -> Option<Value> {
    let call = builder.ins().call(function, args);
    builder.inst_results(call).first().copied()
}

fn emit_trace(
    builder: &mut FunctionBuilder<'_>,
    trace: FuncRef,
    context: Value,
    channel: usize,
    kind: usize,
    values: &[Value],
    pointer: cranelift_codegen::ir::Type,
) {
    let channel = builder.ins().iconst(pointer, channel as i64);
    let kind = builder.ins().iconst(pointer, kind as i64);
    let mut args: [Value; 8] = std::array::from_fn(|_| builder.ins().iconst(pointer, 0));
    for (slot, value) in args.iter_mut().zip(values.iter().copied()) {
        *slot = value;
    }
    let mut call_args = Vec::with_capacity(11);
    call_args.extend([context, channel, kind]);
    call_args.extend(args);
    let _ = emit_call(builder, trace, &call_args);
}

fn type_tag(ty: LirType) -> i64 {
    match ty {
        LirType::I64 => 1,
        LirType::FunctionRef => 2,
        LirType::EnvironmentRef => 3,
        _ => 0,
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_physical(
    builder: &mut FunctionBuilder<'_>,
    trace: FuncRef,
    context: Value,
    access_kind: u8,
    index: Value,
    component: &NativeMapComponent,
    stride: u32,
    scalar: Value,
    pointer: cranelift_codegen::ir::Type,
) {
    let path = component.path.first().copied().unwrap_or(u16::MAX);
    let args = [
        index,
        builder.ins().iconst(pointer, i64::from(path)),
        builder.ins().iconst(pointer, i64::from(stride)),
        builder.ins().iconst(pointer, i64::from(component.offset)),
        builder.ins().iconst(pointer, type_tag(component.ty)),
        builder.ins().iconst(pointer, i64::from(component.width)),
        builder
            .ins()
            .iconst(pointer, i64::from(component.alignment)),
        scalar,
    ];
    emit_trace(
        builder,
        trace,
        context,
        CHANNEL_PHYSICAL,
        usize::from(access_kind),
        &args,
        pointer,
    );
}

fn element_address(
    builder: &mut FunctionBuilder<'_>,
    payload: Value,
    index: Value,
    stride: u32,
    offset: u32,
) -> Value {
    let element_offset = builder.ins().imul_imm(index, i64::from(stride));
    let element = builder.ins().iadd(payload, element_offset);
    builder.ins().iadd_imm(element, i64::from(offset))
}

fn load_component(
    builder: &mut FunctionBuilder<'_>,
    payload: Value,
    index: Value,
    stride: u32,
    component: &NativeMapComponent,
) -> Value {
    let address = element_address(builder, payload, index, stride, component.offset);
    builder
        .ins()
        .load(types::I64, MemFlagsData::trusted(), address, 0)
}

fn store_component(
    builder: &mut FunctionBuilder<'_>,
    payload: Value,
    index: Value,
    stride: u32,
    component: &NativeMapComponent,
    value: Value,
) {
    let address = element_address(builder, payload, index, stride, component.offset);
    builder
        .ins()
        .store(MemFlagsData::trusted(), value, address, 0);
}

#[allow(clippy::too_many_arguments)]
fn emit_kernel(
    function: &mut cranelift_codegen::ir::Function,
    module: &mut JITModule,
    imported: &ImportedMapFunctions,
    plan: &NativeManagedMapKernelPlan,
    geometry: &NativeMapGeometry,
    pointer: cranelift_codegen::ir::Type,
) -> NativeJitResult<NativeManagedMapKernelAudit> {
    let mut context = FunctionBuilderContext::new();
    let mut builder = FunctionBuilder::new(function, &mut context);
    let trace = module.declare_func_in_func(imported.trace, builder.func);
    let move_mapper = module.declare_func_in_func(imported.move_mapper, builder.func);
    let consume_mapper = module.declare_func_in_func(imported.consume_mapper, builder.func);
    let retained_mapper = module.declare_func_in_func(imported.retained_mapper, builder.func);
    let factory_environment =
        module.declare_func_in_func(imported.factory_environment, builder.func);
    let move_publish = module.declare_func_in_func(imported.move_publish, builder.func);
    let consume_publish = module.declare_func_in_func(imported.consume_publish, builder.func);
    let retained_publish = module.declare_func_in_func(imported.retained_publish, builder.func);
    let retain_output = module.declare_func_in_func(imported.retain_output, builder.func);
    let release_source = module.declare_func_in_func(imported.release_source, builder.func);
    let release_destination = module.declare_func_in_func(
        if plan.contract == NativeManagedMapContract::RetainedOutput {
            imported.release_retained_destination
        } else {
            imported.release_moved_destination
        },
        builder.func,
    );
    let release_factory_owner =
        module.declare_func_in_func(imported.release_factory_owner, builder.func);
    let finalize_source = module.declare_func_in_func(imported.finalize_source, builder.func);
    let publish_destination =
        module.declare_func_in_func(imported.publish_destination, builder.func);
    let free_destination = module.declare_func_in_func(imported.free_destination, builder.func);
    let release_factory_lease =
        module.declare_func_in_func(imported.release_factory_lease, builder.func);

    let entry = builder.create_block();
    let header = builder.create_block();
    let failure_check = builder.create_block();
    let body = builder.create_block();
    let success = builder.create_block();
    let abort_entry = builder.create_block();
    let abort_destination_header = builder.create_block();
    let abort_destination_body = builder.create_block();
    let abort_source_header = builder.create_block();
    let abort_source_body = builder.create_block();
    let abort_finish = builder.create_block();
    let post_drop_header = builder.create_block();
    let post_drop_body = builder.create_block();
    let terminal = builder.create_block();
    builder.append_block_params_for_function_params(entry);
    for block in [
        header,
        failure_check,
        body,
        abort_entry,
        abort_destination_header,
        abort_destination_body,
        abort_source_header,
        abort_source_body,
        post_drop_header,
        post_drop_body,
    ] {
        append_loop_params(&mut builder, block, pointer);
    }

    builder.switch_to_block(entry);
    let entry_params = builder.block_params(entry).to_vec();
    let zero = builder.ins().iconst(pointer, 0);
    if plan.contract == NativeManagedMapContract::RetainedOutput {
        let retained = plan.retained_plan.as_ref().ok_or_else(|| {
            NativeJitError::InvalidInvocation("retained-output plan disappeared".into())
        })?;
        let owner = builder.ins().iconst(
            pointer,
            retained.factory_contract.stable_fingerprint.0.0[0] as i64,
        );
        let borrow = builder.ins().iconst(pointer, 7);
        let region = builder.ins().iconst(pointer, 11);
        emit_trace(
            &mut builder,
            trace,
            entry_params[0],
            CHANNEL_SEMANTIC,
            EVENT_FACTORY_LEASE_ACQUIRED,
            &[owner, borrow, region],
            pointer,
        );
    }
    emit_trace(
        &mut builder,
        trace,
        entry_params[0],
        CHANNEL_SEMANTIC,
        EVENT_DESTINATION_ALLOCATED,
        &[],
        pointer,
    );
    let initial = [
        entry_params[0],
        entry_params[1],
        entry_params[2],
        entry_params[3],
        entry_params[4],
        zero,
    ];
    builder.ins().jump(header, &block_arguments(&initial));
    builder.seal_block(entry);

    builder.switch_to_block(header);
    let params = builder.block_params(header).to_vec();
    builder.ins().jump(failure_check, &block_arguments(&params));

    builder.switch_to_block(failure_check);
    let params = builder.block_params(failure_check).to_vec();
    let should_fail = builder.ins().icmp(
        cranelift_codegen::ir::condcodes::IntCC::Equal,
        params[5],
        params[4],
    );
    let range_check = builder.create_block();
    append_loop_params(&mut builder, range_check, pointer);
    builder.ins().brif(
        should_fail,
        abort_entry,
        &block_arguments(&params),
        range_check,
        &block_arguments(&params),
    );

    builder.switch_to_block(range_check);
    let params = builder.block_params(range_check).to_vec();
    let in_range = builder.ins().icmp(
        cranelift_codegen::ir::condcodes::IntCC::UnsignedLessThan,
        params[5],
        params[3],
    );
    builder
        .ins()
        .brif(in_range, body, &block_arguments(&params), success, &[]);

    builder.switch_to_block(body);
    let params = builder.block_params(body).to_vec();
    let invocation = params[0];
    let source = params[1];
    let destination = params[2];
    let length = params[3];
    let failure = params[4];
    let index = params[5];
    emit_element(
        &mut builder,
        NativeEmitFunctions {
            trace,
            move_mapper,
            consume_mapper,
            retained_mapper,
            factory_environment,
            move_publish,
            consume_publish,
            retained_publish,
            retain_output,
            release_source,
        },
        plan,
        geometry,
        invocation,
        source,
        destination,
        index,
        pointer,
    )?;
    let next = builder.ins().iadd_imm(index, 1);
    builder.ins().jump(
        header,
        &block_arguments(&[invocation, source, destination, length, failure, next]),
    );

    builder.switch_to_block(abort_entry);
    let params = builder.block_params(abort_entry).to_vec();
    let prefix = params[5];
    emit_trace(
        &mut builder,
        trace,
        params[0],
        CHANNEL_SEMANTIC,
        EVENT_ABORT_STARTED,
        &[prefix],
        pointer,
    );
    match plan.contract {
        NativeManagedMapContract::MoveThrough | NativeManagedMapContract::RetainedOutput => {
            builder.ins().jump(
                abort_destination_header,
                &block_arguments(&[params[0], params[1], params[2], params[3], prefix, zero]),
            );
        }
        NativeManagedMapContract::ConsumeToTrivial => {
            builder.ins().jump(
                abort_source_header,
                &block_arguments(&[params[0], params[1], params[2], params[3], prefix, prefix]),
            );
        }
    }

    builder.switch_to_block(abort_destination_header);
    let params = builder.block_params(abort_destination_header).to_vec();
    let in_prefix = builder.ins().icmp(
        cranelift_codegen::ir::condcodes::IntCC::UnsignedLessThan,
        params[5],
        params[4],
    );
    let destination_done = match plan.contract {
        NativeManagedMapContract::MoveThrough => abort_source_header,
        NativeManagedMapContract::RetainedOutput => abort_finish,
        NativeManagedMapContract::ConsumeToTrivial => abort_finish,
    };
    let done_args = if plan.contract == NativeManagedMapContract::MoveThrough {
        vec![
            BlockArg::Value(params[0]),
            BlockArg::Value(params[1]),
            BlockArg::Value(params[2]),
            BlockArg::Value(params[3]),
            BlockArg::Value(params[4]),
            BlockArg::Value(params[4]),
        ]
    } else {
        Vec::new()
    };
    builder.ins().brif(
        in_prefix,
        abort_destination_body,
        &block_arguments(&params),
        destination_done,
        &done_args,
    );

    builder.switch_to_block(abort_destination_body);
    let params = builder.block_params(abort_destination_body).to_vec();
    let destination_environment = geometry
        .destination_components
        .iter()
        .find(|component| component.ty == LirType::EnvironmentRef)
        .or_else(|| {
            geometry
                .source_components
                .iter()
                .find(|component| component.ty == LirType::EnvironmentRef)
        })
        .ok_or_else(|| {
            NativeJitError::UnsupportedValueShape("destination EnvironmentRef missing".into())
        })?;
    let environment = load_component(
        &mut builder,
        params[2],
        params[5],
        geometry.destination_stride,
        destination_environment,
    );
    emit_physical(
        &mut builder,
        trace,
        params[0],
        ACCESS_ABORT_DESTINATION_RELEASE_LOAD,
        params[5],
        destination_environment,
        geometry.destination_stride,
        environment,
        pointer,
    );
    let post = builder.ins().iconst(pointer, 0);
    let _ = emit_call(
        &mut builder,
        release_destination,
        &[params[0], params[5], environment, post],
    );
    let destination_ownership = destination_logical_value(&mut builder, plan, params[5], pointer);
    emit_trace(
        &mut builder,
        trace,
        params[0],
        CHANNEL_SEMANTIC,
        EVENT_DESTINATION_PREFIX_RELEASED,
        &[params[5], destination_ownership],
        pointer,
    );
    let next = builder.ins().iadd_imm(params[5], 1);
    builder.ins().jump(
        abort_destination_header,
        &block_arguments(&[params[0], params[1], params[2], params[3], params[4], next]),
    );

    builder.switch_to_block(abort_source_header);
    let params = builder.block_params(abort_source_header).to_vec();
    let in_suffix = builder.ins().icmp(
        cranelift_codegen::ir::condcodes::IntCC::UnsignedLessThan,
        params[5],
        params[3],
    );
    builder.ins().brif(
        in_suffix,
        abort_source_body,
        &block_arguments(&params),
        abort_finish,
        &[],
    );

    builder.switch_to_block(abort_source_body);
    let params = builder.block_params(abort_source_body).to_vec();
    let source_environment = geometry
        .source_components
        .iter()
        .find(|component| component.ty == LirType::EnvironmentRef)
        .or_else(|| {
            geometry
                .destination_components
                .iter()
                .find(|component| component.ty == LirType::EnvironmentRef)
        })
        .ok_or_else(|| {
            NativeJitError::UnsupportedValueShape("source EnvironmentRef missing".into())
        })?;
    let environment = load_component(
        &mut builder,
        params[1],
        params[5],
        geometry.source_stride,
        source_environment,
    );
    emit_physical(
        &mut builder,
        trace,
        params[0],
        ACCESS_ABORT_SOURCE_RELEASE_LOAD,
        params[5],
        source_environment,
        geometry.source_stride,
        environment,
        pointer,
    );
    let _ = emit_call(
        &mut builder,
        release_source,
        &[params[0], params[5], environment],
    );
    let source_ownership = source_logical_value(&mut builder, params[5], pointer);
    emit_trace(
        &mut builder,
        trace,
        params[0],
        CHANNEL_SEMANTIC,
        EVENT_SOURCE_SUFFIX_RELEASED,
        &[params[5], source_ownership],
        pointer,
    );
    let next = builder.ins().iadd_imm(params[5], 1);
    builder.ins().jump(
        abort_source_header,
        &block_arguments(&[params[0], params[1], params[2], params[3], params[4], next]),
    );

    builder.switch_to_block(abort_finish);
    let abort_context = builder.block_params(abort_entry)[0];
    let _ = emit_call(&mut builder, free_destination, &[abort_context]);
    emit_trace(
        &mut builder,
        trace,
        abort_context,
        CHANNEL_SEMANTIC,
        EVENT_DESTINATION_FREED,
        &[],
        pointer,
    );
    let _ = emit_call(&mut builder, finalize_source, &[abort_context]);
    emit_trace(
        &mut builder,
        trace,
        abort_context,
        CHANNEL_SEMANTIC,
        EVENT_SOURCE_FREED_ON_ABORT,
        &[],
        pointer,
    );
    if plan.contract == NativeManagedMapContract::RetainedOutput {
        let _ = emit_call(&mut builder, release_factory_lease, &[abort_context]);
        emit_trace(
            &mut builder,
            trace,
            abort_context,
            CHANNEL_SEMANTIC,
            EVENT_FACTORY_LEASE_RELEASED,
            &[],
            pointer,
        );
        let _ = emit_call(&mut builder, release_factory_owner, &[abort_context]);
    }
    emit_trace(
        &mut builder,
        trace,
        abort_context,
        CHANNEL_SEMANTIC,
        EVENT_ABORT_COMPLETED,
        &[],
        pointer,
    );
    let status = builder.ins().iconst(types::I32, 0);
    builder.ins().return_(&[status]);

    builder.switch_to_block(success);
    let success_params = builder.block_params(header).to_vec();
    let success_context = success_params[0];
    let success_source = success_params[1];
    let success_destination = success_params[2];
    let success_length = success_params[3];
    let success_failure = success_params[4];
    let _ = emit_call(&mut builder, finalize_source, &[success_context]);
    emit_trace(
        &mut builder,
        trace,
        success_context,
        CHANNEL_SEMANTIC,
        EVENT_SOURCE_FREED,
        &[],
        pointer,
    );
    let _ = emit_call(&mut builder, publish_destination, &[success_context]);
    emit_trace(
        &mut builder,
        trace,
        success_context,
        CHANNEL_SEMANTIC,
        EVENT_DESTINATION_PUBLISHED,
        &[],
        pointer,
    );
    if plan.contract == NativeManagedMapContract::RetainedOutput {
        let _ = emit_call(&mut builder, release_factory_lease, &[success_context]);
        emit_trace(
            &mut builder,
            trace,
            success_context,
            CHANNEL_SEMANTIC,
            EVENT_FACTORY_LEASE_RELEASED,
            &[],
            pointer,
        );
        let _ = emit_call(&mut builder, release_factory_owner, &[success_context]);
    }
    if plan.contract == NativeManagedMapContract::ConsumeToTrivial {
        builder.ins().jump(terminal, &[]);
    } else {
        builder.ins().jump(
            post_drop_header,
            &block_arguments(&[
                success_context,
                success_source,
                success_destination,
                success_length,
                success_failure,
                zero,
            ]),
        );
    }

    builder.switch_to_block(post_drop_header);
    let params = builder.block_params(post_drop_header).to_vec();
    let in_drop = builder.ins().icmp(
        cranelift_codegen::ir::condcodes::IntCC::UnsignedLessThan,
        params[5],
        params[3],
    );
    builder.ins().brif(
        in_drop,
        post_drop_body,
        &block_arguments(&params),
        terminal,
        &[],
    );

    builder.switch_to_block(post_drop_body);
    let params = builder.block_params(post_drop_body).to_vec();
    let environment = load_component(
        &mut builder,
        params[2],
        params[5],
        geometry.destination_stride,
        destination_environment,
    );
    emit_physical(
        &mut builder,
        trace,
        params[0],
        ACCESS_POST_MAP_DROP_LOAD,
        params[5],
        destination_environment,
        geometry.destination_stride,
        environment,
        pointer,
    );
    let post = builder.ins().iconst(pointer, 1);
    let _ = emit_call(
        &mut builder,
        release_destination,
        &[params[0], params[5], environment, post],
    );
    let destination_ownership = destination_logical_value(&mut builder, plan, params[5], pointer);
    emit_trace(
        &mut builder,
        trace,
        params[0],
        CHANNEL_POST_MAP_DROP,
        EVENT_DESTINATION_PREFIX_RELEASED,
        &[params[5], destination_ownership],
        pointer,
    );
    let next = builder.ins().iadd_imm(params[5], 1);
    builder.ins().jump(
        post_drop_header,
        &block_arguments(&[params[0], params[1], params[2], params[3], params[4], next]),
    );

    builder.switch_to_block(terminal);
    let terminal_context = success_context;
    let _ = emit_call(&mut builder, free_destination, &[terminal_context]);
    let status = builder.ins().iconst(types::I32, 0);
    builder.ins().return_(&[status]);

    for block in [
        body,
        failure_check,
        range_check,
        abort_entry,
        abort_destination_body,
        abort_destination_header,
        abort_source_body,
        abort_source_header,
        abort_finish,
        post_drop_body,
        post_drop_header,
        header,
        success,
        terminal,
    ] {
        builder.seal_block(block);
    }
    builder.finalize();

    let (source_loads, destination_stores, retains, releases) = match plan.contract {
        NativeManagedMapContract::MoveThrough => (2, 2, 0, 0),
        NativeManagedMapContract::ConsumeToTrivial => (2, 1, 0, 1),
        NativeManagedMapContract::RetainedOutput => (1, 2, 1, 0),
    };
    Ok(NativeManagedMapKernelAudit {
        mapper_calls_per_element: 1,
        retains_per_element: retains,
        releases_per_element: releases,
        source_component_loads_per_element: source_loads,
        destination_component_stores_per_element: destination_stores,
        imported_call_count: 16,
        runtime_ownership_dispatches: 0,
        padding_accesses: 0,
        native_code_bytes: 0,
    })
}

#[derive(Clone, Copy)]
struct NativeEmitFunctions {
    trace: FuncRef,
    move_mapper: FuncRef,
    consume_mapper: FuncRef,
    retained_mapper: FuncRef,
    factory_environment: FuncRef,
    move_publish: FuncRef,
    consume_publish: FuncRef,
    retained_publish: FuncRef,
    retain_output: FuncRef,
    release_source: FuncRef,
}

fn source_logical_value(
    builder: &mut FunctionBuilder<'_>,
    index: Value,
    pointer: cranelift_codegen::ir::Type,
) -> Value {
    let one = builder.ins().iconst(pointer, 1);
    builder.ins().iadd(index, one)
}

fn destination_logical_value(
    builder: &mut FunctionBuilder<'_>,
    plan: &NativeManagedMapKernelPlan,
    index: Value,
    pointer: cranelift_codegen::ir::Type,
) -> Value {
    let base = match plan.contract {
        NativeManagedMapContract::MoveThrough => {
            let one = builder.ins().iconst(pointer, 1);
            let source = builder.ins().iadd(index, one);
            let mask = builder
                .ins()
                .iconst(pointer, 0xD357_1A7E_0000_0000_u64 as i64);
            return builder.ins().bxor(mask, source);
        }
        NativeManagedMapContract::RetainedOutput => {
            let retained = plan
                .retained_plan
                .as_ref()
                .expect("validated retained-output native map plan");
            retained.stable_fingerprint.0.0[0] ^ 0xB2A0_0000_0000_0000_u64
        }
        NativeManagedMapContract::ConsumeToTrivial => 0,
    };
    let base = builder.ins().iconst(pointer, base as i64);
    builder.ins().bxor(base, index)
}

#[allow(clippy::too_many_arguments)]
fn emit_element(
    builder: &mut FunctionBuilder<'_>,
    functions: NativeEmitFunctions,
    plan: &NativeManagedMapKernelPlan,
    geometry: &NativeMapGeometry,
    context: Value,
    source: Value,
    destination: Value,
    index: Value,
    pointer: cranelift_codegen::ir::Type,
) -> NativeJitResult<()> {
    match plan.contract {
        NativeManagedMapContract::MoveThrough | NativeManagedMapContract::ConsumeToTrivial => {
            let function_component = geometry
                .source_components
                .iter()
                .find(|component| component.ty == LirType::FunctionRef)
                .ok_or_else(|| {
                    NativeJitError::UnsupportedValueShape("source FunctionRef missing".into())
                })?;
            let environment_component = geometry
                .source_components
                .iter()
                .find(|component| component.ty == LirType::EnvironmentRef)
                .ok_or_else(|| {
                    NativeJitError::UnsupportedValueShape("source EnvironmentRef missing".into())
                })?;
            let function_ref = load_component(
                builder,
                source,
                index,
                geometry.source_stride,
                function_component,
            );
            emit_physical(
                builder,
                functions.trace,
                context,
                ACCESS_SOURCE_LOAD,
                index,
                function_component,
                geometry.source_stride,
                function_ref,
                pointer,
            );
            let environment_ref = load_component(
                builder,
                source,
                index,
                geometry.source_stride,
                environment_component,
            );
            emit_physical(
                builder,
                functions.trace,
                context,
                ACCESS_SOURCE_LOAD,
                index,
                environment_component,
                geometry.source_stride,
                environment_ref,
                pointer,
            );
            let loaded_args = [index, function_ref, environment_ref];
            emit_trace(
                builder,
                functions.trace,
                context,
                CHANNEL_SEMANTIC,
                EVENT_SOURCE_CALLABLE_LOADED,
                &loaded_args,
                pointer,
            );
            let source_atom = source_logical_value(builder, index, pointer);
            let moved_args = [index, source_atom];
            emit_trace(
                builder,
                functions.trace,
                context,
                CHANNEL_SEMANTIC,
                EVENT_SOURCE_MOVED_TO_MAPPER,
                &moved_args,
                pointer,
            );
            match plan.contract {
                NativeManagedMapContract::MoveThrough => {
                    let mask = match plan.managed_plan.as_ref().map(|plan| plan.mapper) {
                        Some(ManagedSourceMapper::CallableIdentity) => 0,
                        Some(ManagedSourceMapper::CallableFunctionRefXor(mask)) => mask,
                        _ => {
                            return Err(NativeJitError::InvalidInvocation(
                                "move-through native mapper is unsupported".into(),
                            ));
                        }
                    };
                    let mask = builder.ins().iconst(types::I64, mask as i64);
                    let mapped = emit_call(
                        builder,
                        functions.move_mapper,
                        &[context, index, function_ref, environment_ref, mask],
                    )
                    .ok_or_else(|| {
                        NativeJitError::Cranelift("move mapper lacks its I64 result".into())
                    })?;
                    let mapper_args = [index, mapped];
                    emit_trace(
                        builder,
                        functions.trace,
                        context,
                        CHANNEL_SEMANTIC,
                        EVENT_MAPPER_EVALUATED,
                        &mapper_args,
                        pointer,
                    );
                    let destination_function = geometry
                        .destination_components
                        .iter()
                        .find(|component| component.ty == LirType::FunctionRef)
                        .ok_or_else(|| {
                            NativeJitError::UnsupportedValueShape(
                                "destination FunctionRef missing".into(),
                            )
                        })?;
                    let destination_environment = geometry
                        .destination_components
                        .iter()
                        .find(|component| component.ty == LirType::EnvironmentRef)
                        .ok_or_else(|| {
                            NativeJitError::UnsupportedValueShape(
                                "destination EnvironmentRef missing".into(),
                            )
                        })?;
                    store_component(
                        builder,
                        destination,
                        index,
                        geometry.destination_stride,
                        destination_function,
                        mapped,
                    );
                    emit_physical(
                        builder,
                        functions.trace,
                        context,
                        ACCESS_DESTINATION_STORE,
                        index,
                        destination_function,
                        geometry.destination_stride,
                        mapped,
                        pointer,
                    );
                    store_component(
                        builder,
                        destination,
                        index,
                        geometry.destination_stride,
                        destination_environment,
                        environment_ref,
                    );
                    emit_physical(
                        builder,
                        functions.trace,
                        context,
                        ACCESS_DESTINATION_STORE,
                        index,
                        destination_environment,
                        geometry.destination_stride,
                        environment_ref,
                        pointer,
                    );
                    emit_trace(
                        builder,
                        functions.trace,
                        context,
                        CHANNEL_SEMANTIC,
                        EVENT_DESTINATION_COMPONENTS_STORED,
                        &[index],
                        pointer,
                    );
                    let _ = emit_call(builder, functions.move_publish, &[context, index]);
                    emit_trace(
                        builder,
                        functions.trace,
                        context,
                        CHANNEL_SEMANTIC,
                        EVENT_SOURCE_CONSUMED,
                        &[index, source_atom],
                        pointer,
                    );
                    let destination_atom = destination_logical_value(builder, plan, index, pointer);
                    emit_trace(
                        builder,
                        functions.trace,
                        context,
                        CHANNEL_SEMANTIC,
                        EVENT_DESTINATION_OWNERSHIP_PUBLISHED,
                        &[index, source_atom, destination_atom],
                        pointer,
                    );
                }
                NativeManagedMapContract::ConsumeToTrivial => {
                    let mapped = emit_call(
                        builder,
                        functions.consume_mapper,
                        &[context, index, function_ref, environment_ref],
                    )
                    .ok_or_else(|| {
                        NativeJitError::Cranelift("consume mapper lacks its I64 result".into())
                    })?;
                    emit_trace(
                        builder,
                        functions.trace,
                        context,
                        CHANNEL_SEMANTIC,
                        EVENT_MAPPER_EVALUATED,
                        &[index, mapped],
                        pointer,
                    );
                    let _ = emit_call(
                        builder,
                        functions.release_source,
                        &[context, index, environment_ref],
                    );
                    emit_trace(
                        builder,
                        functions.trace,
                        context,
                        CHANNEL_SEMANTIC,
                        EVENT_SOURCE_CONSUMED,
                        &[index, source_atom],
                        pointer,
                    );
                    emit_trace(
                        builder,
                        functions.trace,
                        context,
                        CHANNEL_SEMANTIC,
                        EVENT_SOURCE_RELEASED,
                        &[index, source_atom],
                        pointer,
                    );
                    let destination_i64 =
                        geometry.destination_components.first().ok_or_else(|| {
                            NativeJitError::UnsupportedValueShape("destination I64 missing".into())
                        })?;
                    store_component(
                        builder,
                        destination,
                        index,
                        geometry.destination_stride,
                        destination_i64,
                        mapped,
                    );
                    emit_physical(
                        builder,
                        functions.trace,
                        context,
                        ACCESS_DESTINATION_STORE,
                        index,
                        destination_i64,
                        geometry.destination_stride,
                        mapped,
                        pointer,
                    );
                    let _ = emit_call(builder, functions.consume_publish, &[context, index]);
                    emit_trace(
                        builder,
                        functions.trace,
                        context,
                        CHANNEL_SEMANTIC,
                        EVENT_DESTINATION_TRIVIAL_PUBLISHED,
                        &[index],
                        pointer,
                    );
                }
                NativeManagedMapContract::RetainedOutput => unreachable!(),
            }
            let next = builder.ins().iadd_imm(index, 1);
            let no_retained = zero_value(builder, pointer);
            emit_trace(
                builder,
                functions.trace,
                context,
                CHANNEL_SEMANTIC,
                EVENT_PREFIXES_ADVANCED,
                &[next, next, no_retained],
                pointer,
            );
        }
        NativeManagedMapContract::RetainedOutput => {
            let input_component = geometry.source_components.first().ok_or_else(|| {
                NativeJitError::UnsupportedValueShape("retained source I64 missing".into())
            })?;
            let input = load_component(
                builder,
                source,
                index,
                geometry.source_stride,
                input_component,
            );
            emit_physical(
                builder,
                functions.trace,
                context,
                ACCESS_SOURCE_LOAD,
                index,
                input_component,
                geometry.source_stride,
                input,
                pointer,
            );
            emit_trace(
                builder,
                functions.trace,
                context,
                CHANNEL_SEMANTIC,
                EVENT_SOURCE_I64_LOADED,
                &[index, input],
                pointer,
            );
            let factory_before =
                if plan.factory_lowering == FactoryEnvironmentLowering::SsaLiveAcrossMapper {
                    Some(
                        emit_call(builder, functions.factory_environment, &[context, index])
                            .ok_or_else(|| {
                                NativeJitError::Cranelift(
                                    "factory environment callback lacks its result".into(),
                                )
                            })?,
                    )
                } else {
                    None
                };
            let mask = match plan.retained_plan.as_ref().map(|plan| plan.code_mapper) {
                Some(RetainedOutputCodeMapper::I64ToFunctionRefXor(mask)) => mask,
                None => {
                    return Err(NativeJitError::InvalidInvocation(
                        "retained-output code mapper is missing".into(),
                    ));
                }
            };
            let mask = builder.ins().iconst(types::I64, mask as i64);
            let function_ref = emit_call(
                builder,
                functions.retained_mapper,
                &[context, index, input, mask],
            )
            .ok_or_else(|| {
                NativeJitError::Cranelift("retained mapper lacks its FunctionRef result".into())
            })?;
            emit_trace(
                builder,
                functions.trace,
                context,
                CHANNEL_SEMANTIC,
                EVENT_MAPPER_EVALUATED,
                &[index, function_ref],
                pointer,
            );
            let environment_ref = match factory_before {
                Some(environment) => environment,
                None => emit_call(builder, functions.factory_environment, &[context, index])
                    .ok_or_else(|| {
                        NativeJitError::Cranelift(
                            "factory environment reload lacks its result".into(),
                        )
                    })?,
            };
            let retained = plan.retained_plan.as_ref().ok_or_else(|| {
                NativeJitError::InvalidInvocation("retained-output plan is missing".into())
            })?;
            let factory_owner = builder.ins().iconst(
                pointer,
                retained.factory_contract.stable_fingerprint.0.0[0] as i64,
            );
            emit_trace(
                builder,
                functions.trace,
                context,
                CHANNEL_SEMANTIC,
                EVENT_FACTORY_ENVIRONMENT_OBTAINED,
                &[index, factory_owner],
                pointer,
            );
            emit_trace(
                builder,
                functions.trace,
                context,
                CHANNEL_SEMANTIC,
                EVENT_BORROWED_CALLABLE_ASSEMBLED,
                &[index],
                pointer,
            );
            let region = builder.ins().iconst(pointer, 11);
            emit_trace(
                builder,
                functions.trace,
                context,
                CHANNEL_SEMANTIC,
                EVENT_FACTORY_LINEAGE_VALIDATED,
                &[index, region],
                pointer,
            );
            let _ = emit_call(
                builder,
                functions.retain_output,
                &[context, index, environment_ref],
            );
            let destination_atom = destination_logical_value(builder, plan, index, pointer);
            emit_trace(
                builder,
                functions.trace,
                context,
                CHANNEL_SEMANTIC,
                EVENT_ENVIRONMENT_RETAINED,
                &[index, destination_atom],
                pointer,
            );
            let destination_function = geometry
                .destination_components
                .iter()
                .find(|component| component.ty == LirType::FunctionRef)
                .ok_or_else(|| {
                    NativeJitError::UnsupportedValueShape("destination FunctionRef missing".into())
                })?;
            let destination_environment = geometry
                .destination_components
                .iter()
                .find(|component| component.ty == LirType::EnvironmentRef)
                .ok_or_else(|| {
                    NativeJitError::UnsupportedValueShape(
                        "destination EnvironmentRef missing".into(),
                    )
                })?;
            store_component(
                builder,
                destination,
                index,
                geometry.destination_stride,
                destination_function,
                function_ref,
            );
            emit_physical(
                builder,
                functions.trace,
                context,
                ACCESS_DESTINATION_STORE,
                index,
                destination_function,
                geometry.destination_stride,
                function_ref,
                pointer,
            );
            store_component(
                builder,
                destination,
                index,
                geometry.destination_stride,
                destination_environment,
                environment_ref,
            );
            emit_physical(
                builder,
                functions.trace,
                context,
                ACCESS_DESTINATION_STORE,
                index,
                destination_environment,
                geometry.destination_stride,
                environment_ref,
                pointer,
            );
            emit_trace(
                builder,
                functions.trace,
                context,
                CHANNEL_SEMANTIC,
                EVENT_DESTINATION_COMPONENTS_STORED,
                &[index],
                pointer,
            );
            let _ = emit_call(builder, functions.retained_publish, &[context, index]);
            emit_trace(
                builder,
                functions.trace,
                context,
                CHANNEL_SEMANTIC,
                EVENT_DESTINATION_OWNERSHIP_PUBLISHED,
                &[index, factory_owner, destination_atom],
                pointer,
            );
            let trivial_source = zero_value(builder, pointer);
            emit_trace(
                builder,
                functions.trace,
                context,
                CHANNEL_SEMANTIC,
                EVENT_SOURCE_CONSUMED,
                &[index, trivial_source],
                pointer,
            );
            let next = builder.ins().iadd_imm(index, 1);
            emit_trace(
                builder,
                functions.trace,
                context,
                CHANNEL_SEMANTIC,
                EVENT_PREFIXES_ADVANCED,
                &[next, next, next],
                pointer,
            );
        }
    }
    Ok(())
}

fn zero_value(builder: &mut FunctionBuilder<'_>, pointer: cranelift_codegen::ir::Type) -> Value {
    builder.ins().iconst(pointer, 0)
}

fn decode_u32(value: u64, label: &str) -> NativeJitResult<u32> {
    u32::try_from(value).map_err(|_| {
        NativeJitError::ManagedVectorTraceObserver(format!("{label} exceeds canonical u32"))
    })
}

fn decode_atom(value: u64) -> ManagedMapLogicalAtomId {
    ManagedMapLogicalAtomId(value)
}

fn decode_records(
    plan: &NativeManagedMapKernelPlan,
    records: &[NativeMapRecord],
) -> NativeJitResult<(
    Vec<NativeManagedMapSemanticEvent>,
    Vec<NativeManagedMapPhysicalAccess>,
)> {
    let mut semantic = Vec::new();
    let mut physical = Vec::new();
    for record in records {
        match record.channel as usize {
            CHANNEL_SEMANTIC => {
                let event = match record.kind as usize {
                    EVENT_DESTINATION_ALLOCATED => {
                        NativeManagedMapSemanticEvent::DestinationAllocationCreated
                    }
                    EVENT_FACTORY_LEASE_ACQUIRED => {
                        NativeManagedMapSemanticEvent::FactoryBorrowLeaseValidated {
                            factory_owner: decode_atom(record.args[0]),
                            borrow: FactoryBorrowIdentity(record.args[1]),
                            region: FactoryBorrowRegionIdentity(record.args[2]),
                        }
                    }
                    EVENT_SOURCE_CALLABLE_LOADED => {
                        NativeManagedMapSemanticEvent::SourceCallableComponentsLoaded {
                            index: decode_u32(record.args[0], "source index")?,
                            function_ref_bits: record.args[1],
                            environment_ref_bits: record.args[2],
                        }
                    }
                    EVENT_SOURCE_I64_LOADED => NativeManagedMapSemanticEvent::SourceI64Loaded {
                        index: decode_u32(record.args[0], "source index")?,
                        value: record.args[1] as i64,
                    },
                    EVENT_SOURCE_MOVED_TO_MAPPER => {
                        NativeManagedMapSemanticEvent::SourceOwnershipMovedToMapper {
                            index: decode_u32(record.args[0], "source index")?,
                            source: decode_atom(record.args[1]),
                        }
                    }
                    EVENT_MAPPER_EVALUATED => NativeManagedMapSemanticEvent::MapperEvaluated {
                        index: decode_u32(record.args[0], "mapper index")?,
                        output_bits: record.args[1],
                    },
                    EVENT_SOURCE_CONSUMED => {
                        NativeManagedMapSemanticEvent::SourceOwnershipConsumed {
                            index: decode_u32(record.args[0], "source index")?,
                            source: decode_atom(record.args[1]),
                        }
                    }
                    EVENT_SOURCE_RELEASED => {
                        NativeManagedMapSemanticEvent::SourceEnvironmentReleased {
                            index: decode_u32(record.args[0], "source index")?,
                            source: decode_atom(record.args[1]),
                        }
                    }
                    EVENT_FACTORY_ENVIRONMENT_OBTAINED => {
                        NativeManagedMapSemanticEvent::FactoryEnvironmentProjectionObtained {
                            index: decode_u32(record.args[0], "factory projection index")?,
                            factory_owner: decode_atom(record.args[1]),
                        }
                    }
                    EVENT_BORROWED_CALLABLE_ASSEMBLED => {
                        NativeManagedMapSemanticEvent::BorrowedCallableCandidateAssembled {
                            index: decode_u32(record.args[0], "candidate index")?,
                        }
                    }
                    EVENT_FACTORY_LINEAGE_VALIDATED => {
                        NativeManagedMapSemanticEvent::FactoryLineageValidated {
                            index: decode_u32(record.args[0], "lineage index")?,
                            region: FactoryBorrowRegionIdentity(record.args[1]),
                        }
                    }
                    EVENT_ENVIRONMENT_RETAINED => {
                        NativeManagedMapSemanticEvent::EnvironmentRetained {
                            index: decode_u32(record.args[0], "retain index")?,
                            destination: decode_atom(record.args[1]),
                        }
                    }
                    EVENT_DESTINATION_COMPONENTS_STORED => {
                        NativeManagedMapSemanticEvent::DestinationElementComponentsStored {
                            index: decode_u32(record.args[0], "destination store index")?,
                        }
                    }
                    EVENT_DESTINATION_OWNERSHIP_PUBLISHED => {
                        NativeManagedMapSemanticEvent::DestinationOwnershipPublished {
                            index: decode_u32(record.args[0], "destination index")?,
                            source: decode_atom(record.args[1]),
                            destination: decode_atom(record.args[2]),
                        }
                    }
                    EVENT_DESTINATION_TRIVIAL_PUBLISHED => {
                        NativeManagedMapSemanticEvent::DestinationTrivialElementPublished {
                            index: decode_u32(record.args[0], "destination index")?,
                        }
                    }
                    EVENT_PREFIXES_ADVANCED => NativeManagedMapSemanticEvent::PrefixesAdvanced {
                        source: decode_u32(record.args[0], "source prefix")?,
                        destination: decode_u32(record.args[1], "destination prefix")?,
                        retained: decode_u32(record.args[2], "retained prefix")?,
                    },
                    EVENT_SOURCE_FREED => NativeManagedMapSemanticEvent::SourceAllocationFreed,
                    EVENT_DESTINATION_PUBLISHED => {
                        NativeManagedMapSemanticEvent::DestinationPublished
                    }
                    EVENT_FACTORY_LEASE_RELEASED => {
                        NativeManagedMapSemanticEvent::FactoryBorrowLeaseReleased
                    }
                    EVENT_ABORT_STARTED => NativeManagedMapSemanticEvent::MapAbortStarted {
                        prefix: decode_u32(record.args[0], "abort prefix")?,
                    },
                    EVENT_DESTINATION_PREFIX_RELEASED => {
                        NativeManagedMapSemanticEvent::DestinationPrefixElementReleased {
                            index: decode_u32(record.args[0], "destination cleanup index")?,
                            ownership: decode_atom(record.args[1]),
                        }
                    }
                    EVENT_SOURCE_SUFFIX_RELEASED => {
                        NativeManagedMapSemanticEvent::SourceSuffixElementReleased {
                            index: decode_u32(record.args[0], "source cleanup index")?,
                            ownership: decode_atom(record.args[1]),
                        }
                    }
                    EVENT_DESTINATION_FREED => {
                        NativeManagedMapSemanticEvent::DestinationAllocationFreed
                    }
                    EVENT_SOURCE_FREED_ON_ABORT => {
                        NativeManagedMapSemanticEvent::SourceAllocationFreedOnAbort
                    }
                    EVENT_ABORT_COMPLETED => NativeManagedMapSemanticEvent::MapAbortCompleted,
                    _ => {
                        return Err(NativeJitError::ManagedVectorTraceObserver(
                            "unknown native managed-map semantic event".into(),
                        ));
                    }
                };
                semantic.push(event);
            }
            CHANNEL_PHYSICAL => {
                let machine_type = match record.args[4] {
                    1 => LirType::I64,
                    2 => LirType::FunctionRef,
                    3 => LirType::EnvironmentRef,
                    _ => {
                        return Err(NativeJitError::ManagedVectorTraceObserver(
                            "unknown native managed-map access type".into(),
                        ));
                    }
                };
                let path = u16::try_from(record.args[1]).map_err(|_| {
                    NativeJitError::ManagedVectorTraceObserver(
                        "physical component path exceeds u16".into(),
                    )
                })?;
                physical.push(NativeManagedMapPhysicalAccess {
                    kind: record.kind as u8,
                    element_index: decode_u32(record.args[0], "physical access index")?,
                    semantic_path: if path == u16::MAX {
                        Box::new([])
                    } else {
                        Box::new([path])
                    },
                    stride: decode_u32(record.args[2], "physical stride")?,
                    component_offset: decode_u32(record.args[3], "physical offset")?,
                    machine_type,
                    width: decode_u32(record.args[5], "physical width")?,
                    alignment: decode_u32(record.args[6], "physical alignment")?,
                });
            }
            CHANNEL_POST_MAP_DROP => {}
            _ => {
                return Err(NativeJitError::ManagedVectorTraceObserver(
                    "unknown native managed-map trace channel".into(),
                ));
            }
        }
    }
    validate_physical_trace(plan, &physical)?;
    Ok((semantic, physical))
}

fn validate_physical_trace(
    plan: &NativeManagedMapKernelPlan,
    accesses: &[NativeManagedMapPhysicalAccess],
) -> NativeJitResult<()> {
    for access in accesses {
        let layout = match access.kind {
            ACCESS_SOURCE_LOAD | ACCESS_ABORT_SOURCE_RELEASE_LOAD => &plan.source_layout,
            ACCESS_DESTINATION_STORE
            | ACCESS_ABORT_DESTINATION_RELEASE_LOAD
            | ACCESS_POST_MAP_DROP_LOAD => &plan.destination_layout,
            _ => {
                return Err(NativeJitError::ManagedVectorTraceObserver(
                    "invalid physical access kind".into(),
                ));
            }
        };
        let component = layout
            .components
            .iter()
            .find(|component| component.path.as_slice() == access.semantic_path.as_ref())
            .ok_or_else(|| {
                NativeJitError::ManagedVectorTraceObserver(
                    "physical access path is absent from its classifier layout".into(),
                )
            })?;
        if access.stride != layout.stride
            || access.component_offset != component.offset
            || access.machine_type != component.ty
            || access.width != 8
            || access.alignment != component.alignment
            || access.component_offset % access.alignment != 0
        {
            return Err(NativeJitError::ManagedVectorTraceObserver(
                "physical managed-map access disagrees with classifier geometry".into(),
            ));
        }
    }
    Ok(())
}

fn validate_physical_trace_sequence(
    plan: &NativeManagedMapKernelPlan,
    report: &NativeManagedMapReport,
    prefix: u32,
    aborted: bool,
) -> NativeJitResult<()> {
    let path_for = |layout: &VectorElementLayout, ty: LirType| {
        layout
            .components
            .iter()
            .find(|component| component.ty == ty)
            .map(|component| component.path.iter().copied().collect::<Box<[_]>>())
            .ok_or_else(|| {
                NativeJitError::ManagedVectorTraceObserver(
                    "native managed-map physical plan omitted a required component".into(),
                )
            })
    };
    let source_function = if plan.contract != NativeManagedMapContract::RetainedOutput {
        Some(path_for(&plan.source_layout, LirType::FunctionRef)?)
    } else {
        None
    };
    let source_environment = if plan.contract != NativeManagedMapContract::RetainedOutput {
        Some(path_for(&plan.source_layout, LirType::EnvironmentRef)?)
    } else {
        None
    };
    let source_i64 = if plan.contract == NativeManagedMapContract::RetainedOutput {
        Some(path_for(&plan.source_layout, LirType::I64)?)
    } else {
        None
    };
    let destination_function = if plan.contract != NativeManagedMapContract::ConsumeToTrivial {
        Some(path_for(&plan.destination_layout, LirType::FunctionRef)?)
    } else {
        None
    };
    let destination_environment = if plan.contract != NativeManagedMapContract::ConsumeToTrivial {
        Some(path_for(&plan.destination_layout, LirType::EnvironmentRef)?)
    } else {
        None
    };
    let destination_i64 = if plan.contract == NativeManagedMapContract::ConsumeToTrivial {
        Some(path_for(&plan.destination_layout, LirType::I64)?)
    } else {
        None
    };

    let mut expected: Vec<(u8, u32, Box<[u16]>)> = Vec::new();
    for index in 0..prefix {
        match plan.contract {
            NativeManagedMapContract::MoveThrough | NativeManagedMapContract::ConsumeToTrivial => {
                expected.push((
                    ACCESS_SOURCE_LOAD,
                    index,
                    source_function
                        .as_ref()
                        .expect("managed source function path")
                        .clone(),
                ));
                expected.push((
                    ACCESS_SOURCE_LOAD,
                    index,
                    source_environment
                        .as_ref()
                        .expect("managed source environment path")
                        .clone(),
                ));
            }
            NativeManagedMapContract::RetainedOutput => expected.push((
                ACCESS_SOURCE_LOAD,
                index,
                source_i64
                    .as_ref()
                    .expect("retained-output source I64 path")
                    .clone(),
            )),
        }
        match plan.contract {
            NativeManagedMapContract::MoveThrough | NativeManagedMapContract::RetainedOutput => {
                expected.push((
                    ACCESS_DESTINATION_STORE,
                    index,
                    destination_function
                        .as_ref()
                        .expect("managed destination function path")
                        .clone(),
                ));
                expected.push((
                    ACCESS_DESTINATION_STORE,
                    index,
                    destination_environment
                        .as_ref()
                        .expect("managed destination environment path")
                        .clone(),
                ));
            }
            NativeManagedMapContract::ConsumeToTrivial => expected.push((
                ACCESS_DESTINATION_STORE,
                index,
                destination_i64
                    .as_ref()
                    .expect("trivial destination I64 path")
                    .clone(),
            )),
        }
    }

    if aborted {
        match plan.contract {
            NativeManagedMapContract::MoveThrough => {
                for index in 0..prefix {
                    expected.push((
                        ACCESS_ABORT_DESTINATION_RELEASE_LOAD,
                        index,
                        destination_environment
                            .as_ref()
                            .expect("move destination environment path")
                            .clone(),
                    ));
                }
                for index in prefix..report.source_length {
                    expected.push((
                        ACCESS_ABORT_SOURCE_RELEASE_LOAD,
                        index,
                        source_environment
                            .as_ref()
                            .expect("move source environment path")
                            .clone(),
                    ));
                }
            }
            NativeManagedMapContract::ConsumeToTrivial => {
                for index in prefix..report.source_length {
                    expected.push((
                        ACCESS_ABORT_SOURCE_RELEASE_LOAD,
                        index,
                        source_environment
                            .as_ref()
                            .expect("consume source environment path")
                            .clone(),
                    ));
                }
            }
            NativeManagedMapContract::RetainedOutput => {
                for index in 0..prefix {
                    expected.push((
                        ACCESS_ABORT_DESTINATION_RELEASE_LOAD,
                        index,
                        destination_environment
                            .as_ref()
                            .expect("retained destination environment path")
                            .clone(),
                    ));
                }
            }
        }
    } else if plan.contract != NativeManagedMapContract::ConsumeToTrivial {
        for index in 0..report.source_length {
            expected.push((
                ACCESS_POST_MAP_DROP_LOAD,
                index,
                destination_environment
                    .as_ref()
                    .expect("managed destination environment path")
                    .clone(),
            ));
        }
    }

    if report.physical.len() != expected.len() {
        return Err(NativeJitError::ManagedVectorTraceObserver(
            "native managed-map physical trace length is noncanonical".into(),
        ));
    }
    for (ordinal, (actual, expected)) in report.physical.iter().zip(expected.iter()).enumerate() {
        if actual.kind != expected.0
            || actual.element_index != expected.1
            || actual.semantic_path.as_ref() != expected.2.as_ref()
        {
            return Err(NativeJitError::ManagedVectorTraceObserver(format!(
                "native managed-map physical trace mismatch at access {ordinal}"
            )));
        }
    }
    Ok(())
}

/// Implements `impl:COLL-VECTOR-MANAGED-MAP-CANONICAL-TRACE`.
///
/// Projects the B1 abstract/legalized ownership stream into the shared V2.4C
/// semantic protocol. Physical stores are inserted only where the validated
/// LIR schedule places them; no RC event is synthesized.
pub fn canonical_managed_map_trace(
    plan: &ManagedConsumedVectorMapPlan,
    committed: &[ManagedMapOwnershipEvent],
    abort: Option<&[ManagedMapOwnershipEvent]>,
) -> NativeJitResult<Box<[NativeManagedMapSemanticEvent]>> {
    let mut trace = Vec::new();
    let mut loaded: Option<(u32, u64)> = None;
    let mut convert = |event: &ManagedMapOwnershipEvent, aborted: bool| -> NativeJitResult<()> {
        match event {
            ManagedMapOwnershipEvent::DestinationAllocated => {
                trace.push(NativeManagedMapSemanticEvent::DestinationAllocationCreated);
            }
            ManagedMapOwnershipEvent::SourceComponentsLoaded {
                index,
                function_ref_bits,
                environment_ref_bits,
            } => {
                loaded = Some((*index, *function_ref_bits));
                trace.push(
                    NativeManagedMapSemanticEvent::SourceCallableComponentsLoaded {
                        index: *index,
                        function_ref_bits: *function_ref_bits,
                        environment_ref_bits: *environment_ref_bits,
                    },
                );
            }
            ManagedMapOwnershipEvent::SourceElementOwnershipMovedToMapper {
                index,
                source_atom,
            } => trace.push(
                NativeManagedMapSemanticEvent::SourceOwnershipMovedToMapper {
                    index: *index,
                    source: *source_atom,
                },
            ),
            ManagedMapOwnershipEvent::MapperEvaluated { index } => {
                let (loaded_index, function_ref_bits) = loaded.ok_or_else(|| {
                    NativeJitError::ManagedVectorTraceObserver(
                        "abstract managed-map mapper lacks a preceding source load".into(),
                    )
                })?;
                if loaded_index != *index {
                    return Err(NativeJitError::ManagedVectorTraceObserver(
                        "abstract managed-map mapper/source index mismatch".into(),
                    ));
                }
                let output_bits = match plan.mapper {
                    ManagedSourceMapper::CallableIdentity => function_ref_bits,
                    ManagedSourceMapper::CallableFunctionRefXor(mask) => function_ref_bits ^ mask,
                    ManagedSourceMapper::CallableToFunctionRefBits => function_ref_bits,
                };
                trace.push(NativeManagedMapSemanticEvent::MapperEvaluated {
                    index: *index,
                    output_bits,
                });
            }
            ManagedMapOwnershipEvent::SourceElementOwnershipConsumed { index, source_atom } => {
                if matches!(
                    plan.destination,
                    ManagedMapDestinationPlan::ManagedCallable { .. }
                ) {
                    trace.push(
                        NativeManagedMapSemanticEvent::DestinationElementComponentsStored {
                            index: *index,
                        },
                    );
                }
                trace.push(NativeManagedMapSemanticEvent::SourceOwnershipConsumed {
                    index: *index,
                    source: *source_atom,
                });
            }
            ManagedMapOwnershipEvent::SourceElementEnvironmentReleased {
                index,
                source_atom,
                ..
            } => trace.push(NativeManagedMapSemanticEvent::SourceEnvironmentReleased {
                index: *index,
                source: *source_atom,
            }),
            ManagedMapOwnershipEvent::DestinationElementOwnershipPublished {
                index,
                source_atom,
                destination_atom,
            } => trace.push(
                NativeManagedMapSemanticEvent::DestinationOwnershipPublished {
                    index: *index,
                    source: *source_atom,
                    destination: *destination_atom,
                },
            ),
            ManagedMapOwnershipEvent::DestinationTrivialElementPublished { index } => {
                trace.push(
                    NativeManagedMapSemanticEvent::DestinationTrivialElementPublished {
                        index: *index,
                    },
                );
            }
            ManagedMapOwnershipEvent::DualPrefixAdvanced {
                source_consumed_prefix,
                destination_initialized_prefix,
            } => trace.push(NativeManagedMapSemanticEvent::PrefixesAdvanced {
                source: *source_consumed_prefix,
                destination: *destination_initialized_prefix,
                retained: 0,
            }),
            ManagedMapOwnershipEvent::SourceAllocationFreed => {
                trace.push(if aborted {
                    NativeManagedMapSemanticEvent::SourceAllocationFreedOnAbort
                } else {
                    NativeManagedMapSemanticEvent::SourceAllocationFreed
                });
            }
            ManagedMapOwnershipEvent::DestinationPublished => {
                trace.push(NativeManagedMapSemanticEvent::DestinationPublished);
            }
            ManagedMapOwnershipEvent::DestinationEnvironmentReleased { .. } => {
                return Err(NativeJitError::ManagedVectorTraceObserver(
                    "post-map destination drop is outside the map semantic channel".into(),
                ));
            }
            ManagedMapOwnershipEvent::MapAbortStarted { prefix } => {
                trace.push(NativeManagedMapSemanticEvent::MapAbortStarted { prefix: *prefix });
            }
            ManagedMapOwnershipEvent::DestinationPrefixReleased { index, atom } => trace.push(
                NativeManagedMapSemanticEvent::DestinationPrefixElementReleased {
                    index: *index,
                    ownership: *atom,
                },
            ),
            ManagedMapOwnershipEvent::SourceSuffixReleased { index, atom } => {
                trace.push(NativeManagedMapSemanticEvent::SourceSuffixElementReleased {
                    index: *index,
                    ownership: *atom,
                });
            }
            ManagedMapOwnershipEvent::DestinationAllocationFreed => {
                trace.push(NativeManagedMapSemanticEvent::DestinationAllocationFreed);
            }
        }
        Ok(())
    };
    for event in committed {
        convert(event, abort.is_some())?;
    }
    if let Some(abort) = abort {
        for event in abort {
            convert(event, true)?;
        }
        trace.push(NativeManagedMapSemanticEvent::MapAbortCompleted);
    }
    Ok(trace.into_boxed_slice())
}

/// Projects the B2 abstract/legalized retained-output stream into the same
/// V2.4C protocol used by native execution.
pub fn canonical_retained_output_map_trace(
    events: &[RetainedOutputMapEvent],
    aborted: bool,
) -> NativeJitResult<Box<[NativeManagedMapSemanticEvent]>> {
    let mut trace = Vec::new();
    for event in events {
        match event {
            RetainedOutputMapEvent::DestinationAllocated => {
                trace.push(NativeManagedMapSemanticEvent::DestinationAllocationCreated);
            }
            RetainedOutputMapEvent::FactoryBorrowLeaseAcquired {
                factory_owner,
                borrow,
                region,
                ..
            } => trace.push(NativeManagedMapSemanticEvent::FactoryBorrowLeaseValidated {
                factory_owner: *factory_owner,
                borrow: *borrow,
                region: *region,
            }),
            RetainedOutputMapEvent::SourceI64Loaded { index, value } => {
                trace.push(NativeManagedMapSemanticEvent::SourceI64Loaded {
                    index: *index,
                    value: *value,
                });
            }
            RetainedOutputMapEvent::CodeMapperFunctionRefProduced {
                index,
                function_ref_bits,
            } => trace.push(NativeManagedMapSemanticEvent::MapperEvaluated {
                index: *index,
                output_bits: *function_ref_bits,
            }),
            RetainedOutputMapEvent::FactoryEnvironmentProjectionObtained {
                index,
                factory_owner,
                ..
            } => trace.push(
                NativeManagedMapSemanticEvent::FactoryEnvironmentProjectionObtained {
                    index: *index,
                    factory_owner: *factory_owner,
                },
            ),
            RetainedOutputMapEvent::BorrowedCallableCandidateAssembled { index } => {
                trace.push(
                    NativeManagedMapSemanticEvent::BorrowedCallableCandidateAssembled {
                        index: *index,
                    },
                );
            }
            RetainedOutputMapEvent::FactoryLineageValidated { index, region } => {
                trace.push(NativeManagedMapSemanticEvent::FactoryLineageValidated {
                    index: *index,
                    region: *region,
                });
            }
            RetainedOutputMapEvent::EnvironmentRetained {
                index,
                destination_atom,
                ..
            } => trace.push(NativeManagedMapSemanticEvent::EnvironmentRetained {
                index: *index,
                destination: *destination_atom,
            }),
            RetainedOutputMapEvent::DestinationElementOwnershipPublished {
                index,
                destination_atom,
            } => {
                trace.push(
                    NativeManagedMapSemanticEvent::DestinationElementComponentsStored {
                        index: *index,
                    },
                );
                let factory_owner = trace.iter().find_map(|event| match event {
                    NativeManagedMapSemanticEvent::FactoryBorrowLeaseValidated {
                        factory_owner,
                        ..
                    } => Some(*factory_owner),
                    _ => None,
                });
                trace.push(
                    NativeManagedMapSemanticEvent::DestinationOwnershipPublished {
                        index: *index,
                        source: factory_owner.ok_or_else(|| {
                            NativeJitError::ManagedVectorTraceObserver(
                                "retained output publication lacks its factory lease".into(),
                            )
                        })?,
                        destination: *destination_atom,
                    },
                );
            }
            RetainedOutputMapEvent::SourceElementConsumed { index } => {
                trace.push(NativeManagedMapSemanticEvent::SourceOwnershipConsumed {
                    index: *index,
                    source: ManagedMapLogicalAtomId(0),
                });
            }
            RetainedOutputMapEvent::TriplePrefixAdvanced {
                source_consumed_prefix,
                destination_initialized_prefix,
                retained_output_count,
            } => trace.push(NativeManagedMapSemanticEvent::PrefixesAdvanced {
                source: *source_consumed_prefix,
                destination: *destination_initialized_prefix,
                retained: *retained_output_count,
            }),
            RetainedOutputMapEvent::SourceAllocationFreed => {
                trace.push(if aborted {
                    NativeManagedMapSemanticEvent::SourceAllocationFreedOnAbort
                } else {
                    NativeManagedMapSemanticEvent::SourceAllocationFreed
                });
            }
            RetainedOutputMapEvent::DestinationPublished => {
                trace.push(NativeManagedMapSemanticEvent::DestinationPublished);
            }
            RetainedOutputMapEvent::FactoryBorrowLeaseReleased { .. }
            | RetainedOutputMapEvent::FactoryBorrowLeaseReleasedOnAbort { .. } => {
                trace.push(NativeManagedMapSemanticEvent::FactoryBorrowLeaseReleased);
            }
            RetainedOutputMapEvent::RetainedOutputAbortStarted { prefix } => {
                trace.push(NativeManagedMapSemanticEvent::MapAbortStarted { prefix: *prefix });
            }
            RetainedOutputMapEvent::DestinationPrefixReleasedOnAbort {
                index,
                destination_atom,
            } => trace.push(
                NativeManagedMapSemanticEvent::DestinationPrefixElementReleased {
                    index: *index,
                    ownership: *destination_atom,
                },
            ),
            RetainedOutputMapEvent::DestinationAllocationFreedOnAbort => {
                trace.push(NativeManagedMapSemanticEvent::DestinationAllocationFreed);
            }
            RetainedOutputMapEvent::SourceAllocationFreedOnAbort => {
                trace.push(NativeManagedMapSemanticEvent::SourceAllocationFreedOnAbort);
            }
        }
    }
    if aborted {
        trace.push(NativeManagedMapSemanticEvent::MapAbortCompleted);
    }
    Ok(trace.into_boxed_slice())
}

fn encode_semantic_trace(events: &[NativeManagedMapSemanticEvent]) -> Box<[u8]> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&NATIVE_MANAGED_MAP_TRACE_VERSION.to_le_bytes());
    bytes.extend_from_slice(&(events.len() as u64).to_le_bytes());
    for event in events {
        let (tag, values): (u8, Vec<u64>) = match event {
            NativeManagedMapSemanticEvent::DestinationAllocationCreated => (0, vec![]),
            NativeManagedMapSemanticEvent::FactoryBorrowLeaseValidated {
                factory_owner,
                borrow,
                region,
            } => (
                1,
                vec![factory_owner.0, u64::from(borrow.0), u64::from(region.0)],
            ),
            NativeManagedMapSemanticEvent::SourceCallableComponentsLoaded {
                index,
                function_ref_bits,
                environment_ref_bits,
            } => (
                2,
                vec![u64::from(*index), *function_ref_bits, *environment_ref_bits],
            ),
            NativeManagedMapSemanticEvent::SourceI64Loaded { index, value } => {
                (3, vec![u64::from(*index), *value as u64])
            }
            NativeManagedMapSemanticEvent::SourceOwnershipMovedToMapper { index, source } => {
                (4, vec![u64::from(*index), source.0])
            }
            NativeManagedMapSemanticEvent::MapperEvaluated { index, output_bits } => {
                (5, vec![u64::from(*index), *output_bits])
            }
            NativeManagedMapSemanticEvent::SourceOwnershipConsumed { index, source } => {
                (6, vec![u64::from(*index), source.0])
            }
            NativeManagedMapSemanticEvent::SourceEnvironmentReleased { index, source } => {
                (7, vec![u64::from(*index), source.0])
            }
            NativeManagedMapSemanticEvent::FactoryEnvironmentProjectionObtained {
                index,
                factory_owner,
            } => (8, vec![u64::from(*index), factory_owner.0]),
            NativeManagedMapSemanticEvent::BorrowedCallableCandidateAssembled { index } => {
                (9, vec![u64::from(*index)])
            }
            NativeManagedMapSemanticEvent::FactoryLineageValidated { index, region } => {
                (10, vec![u64::from(*index), u64::from(region.0)])
            }
            NativeManagedMapSemanticEvent::EnvironmentRetained { index, destination } => {
                (11, vec![u64::from(*index), destination.0])
            }
            NativeManagedMapSemanticEvent::DestinationElementComponentsStored { index } => {
                (12, vec![u64::from(*index)])
            }
            NativeManagedMapSemanticEvent::DestinationOwnershipPublished {
                index,
                source,
                destination,
            } => (13, vec![u64::from(*index), source.0, destination.0]),
            NativeManagedMapSemanticEvent::DestinationTrivialElementPublished { index } => {
                (14, vec![u64::from(*index)])
            }
            NativeManagedMapSemanticEvent::PrefixesAdvanced {
                source,
                destination,
                retained,
            } => (
                15,
                vec![
                    u64::from(*source),
                    u64::from(*destination),
                    u64::from(*retained),
                ],
            ),
            NativeManagedMapSemanticEvent::SourceAllocationFreed => (16, vec![]),
            NativeManagedMapSemanticEvent::DestinationPublished => (17, vec![]),
            NativeManagedMapSemanticEvent::FactoryBorrowLeaseReleased => (18, vec![]),
            NativeManagedMapSemanticEvent::MapAbortStarted { prefix } => {
                (19, vec![u64::from(*prefix)])
            }
            NativeManagedMapSemanticEvent::DestinationPrefixElementReleased {
                index,
                ownership,
            } => (20, vec![u64::from(*index), ownership.0]),
            NativeManagedMapSemanticEvent::SourceSuffixElementReleased { index, ownership } => {
                (21, vec![u64::from(*index), ownership.0])
            }
            NativeManagedMapSemanticEvent::DestinationAllocationFreed => (22, vec![]),
            NativeManagedMapSemanticEvent::SourceAllocationFreedOnAbort => (23, vec![]),
            NativeManagedMapSemanticEvent::MapAbortCompleted => (24, vec![]),
        };
        bytes.push(tag);
        bytes.extend_from_slice(&(values.len() as u64).to_le_bytes());
        for value in values {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
    }
    bytes.into_boxed_slice()
}

/// Implements `impl:COLL-VECTOR-MANAGED-MAP-TRACE-REPLAY`.
/// Validates `impl:COLL-VECTOR-MANAGED-MAP-TRACE-REPLAY-VALIDATOR`.
///
/// Independently replays the ordered native semantic stream and distrusts all
/// summary counts.
pub fn verify_native_managed_map_report(
    plan: &NativeManagedMapKernelPlan,
    report: &NativeManagedMapReport,
    failure_index: Option<u32>,
) -> NativeJitResult<()> {
    if report.contract != plan.contract
        || report.observer_flags != 0
        || encode_semantic_trace(&report.semantic) != report.canonical_semantic_bytes
        || fingerprint_bytes(
            "loom.vector.native-managed-map-trace.v1",
            &report.canonical_semantic_bytes,
        ) != report.stable_trace_fingerprint
    {
        return Err(NativeJitError::ManagedVectorTraceObserver(
            "native managed-map report identity is inconsistent".into(),
        ));
    }
    if report.contract != plan.contract
        || report.factory_environment_bits.is_some()
            != (plan.contract == NativeManagedMapContract::RetainedOutput)
        || failure_index.is_some_and(|prefix| prefix > report.source_length)
    {
        return Err(NativeJitError::ManagedVectorTraceObserver(
            "native managed-map report contract or failure prefix is invalid".into(),
        ));
    }

    let prefix = failure_index.unwrap_or(report.source_length);
    let factory_owner = plan
        .retained_plan
        .as_ref()
        .map(|retained| {
            ManagedMapLogicalAtomId(retained.factory_contract.stable_fingerprint.0.0[0])
        })
        .unwrap_or(ManagedMapLogicalAtomId(0));
    let mut expected = Vec::new();
    if plan.contract == NativeManagedMapContract::RetainedOutput {
        expected.push(NativeManagedMapSemanticEvent::FactoryBorrowLeaseValidated {
            factory_owner,
            borrow: FactoryBorrowIdentity(7),
            region: FactoryBorrowRegionIdentity(11),
        });
    }
    expected.push(NativeManagedMapSemanticEvent::DestinationAllocationCreated);

    let mut expected_values = match plan.contract {
        NativeManagedMapContract::MoveThrough | NativeManagedMapContract::RetainedOutput => {
            NativeManagedMapValues::Managed(Vec::new().into_boxed_slice())
        }
        NativeManagedMapContract::ConsumeToTrivial => {
            NativeManagedMapValues::Trivial(Vec::new().into_boxed_slice())
        }
    };

    for index in 0..prefix {
        match plan.contract {
            NativeManagedMapContract::MoveThrough | NativeManagedMapContract::ConsumeToTrivial => {
                let loaded = match report.semantic.get(expected.len()) {
                    Some(NativeManagedMapSemanticEvent::SourceCallableComponentsLoaded {
                        index: observed,
                        function_ref_bits,
                        environment_ref_bits,
                    }) if *observed == index => (*function_ref_bits, *environment_ref_bits),
                    _ => {
                        return Err(NativeJitError::ManagedVectorTraceObserver(format!(
                            "native managed-map trace diverged at event {} before source element {index}",
                            expected.len()
                        )));
                    }
                };
                expected.push(
                    NativeManagedMapSemanticEvent::SourceCallableComponentsLoaded {
                        index,
                        function_ref_bits: loaded.0,
                        environment_ref_bits: loaded.1,
                    },
                );
                let source = ManagedMapLogicalAtomId(u64::from(index) + 1);
                expected.push(
                    NativeManagedMapSemanticEvent::SourceOwnershipMovedToMapper { index, source },
                );
                let mapped = match plan.managed_plan.as_ref().map(|managed| managed.mapper) {
                    Some(ManagedSourceMapper::CallableIdentity) => loaded.0,
                    Some(ManagedSourceMapper::CallableFunctionRefXor(mask)) => loaded.0 ^ mask,
                    Some(ManagedSourceMapper::CallableToFunctionRefBits) => loaded.0,
                    None => {
                        return Err(NativeJitError::ManagedVectorTraceObserver(
                            "native managed-map mapper contract is absent".into(),
                        ));
                    }
                };
                expected.push(NativeManagedMapSemanticEvent::MapperEvaluated {
                    index,
                    output_bits: mapped,
                });
                match plan.contract {
                    NativeManagedMapContract::MoveThrough => {
                        expected.push(
                            NativeManagedMapSemanticEvent::DestinationElementComponentsStored {
                                index,
                            },
                        );
                        expected.push(NativeManagedMapSemanticEvent::SourceOwnershipConsumed {
                            index,
                            source,
                        });
                        let destination = logical_destination(index);
                        expected.push(
                            NativeManagedMapSemanticEvent::DestinationOwnershipPublished {
                                index,
                                source,
                                destination,
                            },
                        );
                        if let NativeManagedMapValues::Managed(values) = &mut expected_values {
                            let mut owned = values.to_vec();
                            owned.push(NativeManagedMapCallable {
                                function_ref_bits: mapped,
                                environment_ref_bits: loaded.1,
                                logical_atom: destination,
                            });
                            *values = owned.into_boxed_slice();
                        }
                    }
                    NativeManagedMapContract::ConsumeToTrivial => {
                        expected.push(NativeManagedMapSemanticEvent::SourceOwnershipConsumed {
                            index,
                            source,
                        });
                        expected.push(NativeManagedMapSemanticEvent::SourceEnvironmentReleased {
                            index,
                            source,
                        });
                        expected.push(
                            NativeManagedMapSemanticEvent::DestinationTrivialElementPublished {
                                index,
                            },
                        );
                        if let NativeManagedMapValues::Trivial(values) = &mut expected_values {
                            let mut trivial = values.to_vec();
                            trivial.push(mapped as i64);
                            *values = trivial.into_boxed_slice();
                        }
                    }
                    NativeManagedMapContract::RetainedOutput => unreachable!(),
                }
                expected.push(NativeManagedMapSemanticEvent::PrefixesAdvanced {
                    source: index + 1,
                    destination: index + 1,
                    retained: 0,
                });
            }
            NativeManagedMapContract::RetainedOutput => {
                let input = match report.semantic.get(expected.len()) {
                    Some(NativeManagedMapSemanticEvent::SourceI64Loaded {
                        index: observed,
                        value,
                    }) if *observed == index => *value,
                    _ => {
                        return Err(NativeJitError::ManagedVectorTraceObserver(format!(
                            "native retained-output trace diverged at event {} before source element {index}",
                            expected.len()
                        )));
                    }
                };
                expected.push(NativeManagedMapSemanticEvent::SourceI64Loaded {
                    index,
                    value: input,
                });
                let mapped = match plan
                    .retained_plan
                    .as_ref()
                    .map(|retained| retained.code_mapper)
                {
                    Some(RetainedOutputCodeMapper::I64ToFunctionRefXor(mask)) => {
                        input as u64 ^ mask
                    }
                    None => {
                        return Err(NativeJitError::ManagedVectorTraceObserver(
                            "native retained-output mapper contract is absent".into(),
                        ));
                    }
                };
                expected.extend([
                    NativeManagedMapSemanticEvent::MapperEvaluated {
                        index,
                        output_bits: mapped,
                    },
                    NativeManagedMapSemanticEvent::FactoryEnvironmentProjectionObtained {
                        index,
                        factory_owner,
                    },
                    NativeManagedMapSemanticEvent::BorrowedCallableCandidateAssembled { index },
                    NativeManagedMapSemanticEvent::FactoryLineageValidated {
                        index,
                        region: FactoryBorrowRegionIdentity(11),
                    },
                ]);
                let destination = retained_destination(
                    plan.retained_plan.as_ref().ok_or_else(|| {
                        NativeJitError::ManagedVectorTraceObserver(
                            "native retained-output plan is absent".into(),
                        )
                    })?,
                    index,
                );
                expected.extend([
                    NativeManagedMapSemanticEvent::EnvironmentRetained { index, destination },
                    NativeManagedMapSemanticEvent::DestinationElementComponentsStored { index },
                    NativeManagedMapSemanticEvent::DestinationOwnershipPublished {
                        index,
                        source: factory_owner,
                        destination,
                    },
                    NativeManagedMapSemanticEvent::SourceOwnershipConsumed {
                        index,
                        source: ManagedMapLogicalAtomId(0),
                    },
                    NativeManagedMapSemanticEvent::PrefixesAdvanced {
                        source: index + 1,
                        destination: index + 1,
                        retained: index + 1,
                    },
                ]);
                let environment_ref_bits = report.factory_environment_bits.ok_or_else(|| {
                    NativeJitError::ManagedVectorTraceObserver(
                        "retained-output report omitted factory diagnostics".into(),
                    )
                })?;
                if let NativeManagedMapValues::Managed(values) = &mut expected_values {
                    let mut owned = values.to_vec();
                    owned.push(NativeManagedMapCallable {
                        function_ref_bits: mapped,
                        environment_ref_bits,
                        logical_atom: destination,
                    });
                    *values = owned.into_boxed_slice();
                }
            }
        }
    }

    if failure_index.is_none() {
        expected.push(NativeManagedMapSemanticEvent::SourceAllocationFreed);
        expected.push(NativeManagedMapSemanticEvent::DestinationPublished);
        if plan.contract == NativeManagedMapContract::RetainedOutput {
            expected.push(NativeManagedMapSemanticEvent::FactoryBorrowLeaseReleased);
        }
    } else {
        expected.push(NativeManagedMapSemanticEvent::MapAbortStarted { prefix });
        match plan.contract {
            NativeManagedMapContract::MoveThrough => {
                for index in 0..prefix {
                    expected.push(
                        NativeManagedMapSemanticEvent::DestinationPrefixElementReleased {
                            index,
                            ownership: logical_destination(index),
                        },
                    );
                }
                for index in prefix..report.source_length {
                    expected.push(NativeManagedMapSemanticEvent::SourceSuffixElementReleased {
                        index,
                        ownership: ManagedMapLogicalAtomId(u64::from(index) + 1),
                    });
                }
            }
            NativeManagedMapContract::ConsumeToTrivial => {
                for index in prefix..report.source_length {
                    expected.push(NativeManagedMapSemanticEvent::SourceSuffixElementReleased {
                        index,
                        ownership: ManagedMapLogicalAtomId(u64::from(index) + 1),
                    });
                }
            }
            NativeManagedMapContract::RetainedOutput => {
                let retained = plan.retained_plan.as_ref().ok_or_else(|| {
                    NativeJitError::ManagedVectorTraceObserver(
                        "native retained-output plan is absent".into(),
                    )
                })?;
                for index in 0..prefix {
                    expected.push(
                        NativeManagedMapSemanticEvent::DestinationPrefixElementReleased {
                            index,
                            ownership: retained_destination(retained, index),
                        },
                    );
                }
            }
        }
        expected.push(NativeManagedMapSemanticEvent::DestinationAllocationFreed);
        expected.push(NativeManagedMapSemanticEvent::SourceAllocationFreedOnAbort);
        if plan.contract == NativeManagedMapContract::RetainedOutput {
            expected.push(NativeManagedMapSemanticEvent::FactoryBorrowLeaseReleased);
        }
        expected.push(NativeManagedMapSemanticEvent::MapAbortCompleted);
    }

    if report.semantic.as_ref() != expected.as_slice() {
        let first_difference = report
            .semantic
            .iter()
            .zip(expected.iter())
            .position(|(actual, expected)| actual != expected)
            .unwrap_or_else(|| report.semantic.len().min(expected.len()));
        return Err(NativeJitError::ManagedVectorTraceObserver(format!(
            "native managed-map semantic mismatch at event {first_difference}; contract={:?}, prefix={prefix}, expected={:?}, actual={:?}",
            plan.contract,
            expected.get(first_difference),
            report.semantic.get(first_difference),
        )));
    }

    let expected_values = if failure_index.is_some() {
        NativeManagedMapValues::Aborted
    } else {
        expected_values
    };
    if report.values != expected_values {
        return Err(NativeJitError::ManagedVectorTraceObserver(
            "native managed-map destination values disagree with semantic replay".into(),
        ));
    }

    let expected_retains =
        u32::from(plan.contract == NativeManagedMapContract::RetainedOutput).saturating_mul(prefix);
    let expected_releases = match plan.contract {
        NativeManagedMapContract::MoveThrough if failure_index.is_some() => report.source_length,
        NativeManagedMapContract::MoveThrough => 0,
        NativeManagedMapContract::ConsumeToTrivial => report.source_length,
        NativeManagedMapContract::RetainedOutput if failure_index.is_some() => prefix,
        NativeManagedMapContract::RetainedOutput => 0,
    };
    let expected_post_map_releases =
        if failure_index.is_none() && plan.contract != NativeManagedMapContract::ConsumeToTrivial {
            report.source_length
        } else {
            0
        };
    if report.retains != expected_retains
        || report.releases != expected_releases
        || report.post_map_drop_releases != expected_post_map_releases
        || report.source_frees != 1
        || report.destination_frees != 1
        || report.destination_publications != u32::from(failure_index.is_none())
        || report.factory_lease_active
    {
        return Err(NativeJitError::ManagedVectorTraceObserver(
            "native managed-map terminal counters disagree with semantic replay".into(),
        ));
    }

    validate_physical_trace(plan, &report.physical)?;
    validate_physical_trace_sequence(plan, report, prefix, failure_index.is_some())?;
    Ok(())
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
        PublishedTrivialVectorAuthority, TrivialVectorAuthorityState, TrivialVectorElementValue,
        TrivialVectorMapElementPlan, TrivialVectorMapMapper,
        TrivialVectorMapperOperationalContract, VectorMapAllocationRange,
        derive_consumed_vector_map_plan,
    };
    use crate::compiler::vector_map_managed::{
        ManagedMapChildState, ManagedMapDestinationValues, ManagedMapSourceChild,
        ManagedMapSourceState, ManagedMapperOwnershipContract, ManagedSourceMapper,
        PublishedManagedMapSource, derive_managed_consumed_map_plan, execute_managed_consumed_map,
        execute_managed_map_with_preparation_failure, legalize_managed_consumed_map,
        prepare_managed_consumed_map,
    };
    use crate::compiler::vector_map_retained::derive_retained_output_map_plan;
    use crate::compiler::vector_map_retained::{
        BorrowedFactoryProjection, execute_abstract_retained_output_map,
        execute_legalized_retained_output_map,
        execute_retained_output_map_with_preparation_failure, legalize_retained_output_map,
        prepare_retained_output_map,
    };
    use crate::lir::ids::OwnershipAtomId;
    use crate::lir::module::RepresentationTable;
    use crate::lir::provenance::BorrowRoot;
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

    fn trivial_element(fixture: &Fixture) -> TrivialVectorMapElementPlan {
        derive_consumed_vector_map_plan(
            Some(&fixture.i64_layout),
            Some(&fixture.i64_layout),
            &fixture.representations,
            TrivialVectorMapMapper::I64IncrementOne,
            TrivialVectorMapperOperationalContract::accepted(),
        )
        .unwrap()
        .source_element
    }

    fn managed_plan(
        fixture: &Fixture,
        contract: NativeManagedMapContract,
    ) -> ManagedConsumedVectorMapPlan {
        match contract {
            NativeManagedMapContract::MoveThrough => derive_managed_consumed_map_plan(
                &fixture.callable_layout,
                &fixture.callable_ownership,
                &fixture.callable_layout,
                Some(&fixture.callable_ownership),
                None,
                ManagedSourceMapper::CallableFunctionRefXor(0x55),
                ManagedMapperOwnershipContract::move_callable_environment(),
            )
            .unwrap(),
            NativeManagedMapContract::ConsumeToTrivial => derive_managed_consumed_map_plan(
                &fixture.callable_layout,
                &fixture.callable_ownership,
                &fixture.i64_layout,
                None,
                Some(&trivial_element(fixture)),
                ManagedSourceMapper::CallableToFunctionRefBits,
                ManagedMapperOwnershipContract::consume_callable_environment(),
            )
            .unwrap(),
            NativeManagedMapContract::RetainedOutput => unreachable!(),
        }
    }

    fn retained_plan(fixture: &Fixture) -> RetainedOutputMapPlan {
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

    fn kernel_plan(
        fixture: &Fixture,
        contract: NativeManagedMapContract,
        factory_lowering: FactoryEnvironmentLowering,
    ) -> NativeManagedMapKernelPlan {
        match contract {
            NativeManagedMapContract::MoveThrough | NativeManagedMapContract::ConsumeToTrivial => {
                let managed = managed_plan(fixture, contract);
                derive_native_managed_map_kernel_plan(
                    &fixture.target,
                    contract,
                    factory_lowering,
                    &fixture.callable_layout,
                    if contract == NativeManagedMapContract::MoveThrough {
                        &fixture.callable_layout
                    } else {
                        &fixture.i64_layout
                    },
                    Some(&fixture.callable_ownership),
                    (contract == NativeManagedMapContract::MoveThrough)
                        .then_some(&fixture.callable_ownership),
                    Some(&managed),
                    None,
                )
                .unwrap()
            }
            NativeManagedMapContract::RetainedOutput => {
                let retained = retained_plan(fixture);
                derive_native_managed_map_kernel_plan(
                    &fixture.target,
                    contract,
                    factory_lowering,
                    &fixture.i64_layout,
                    &fixture.callable_layout,
                    None,
                    Some(&fixture.callable_ownership),
                    None,
                    Some(&retained),
                )
                .unwrap()
            }
        }
    }

    fn managed_input(pointer_bits: &[u64]) -> NativeManagedMapInput {
        NativeManagedMapInput::Managed(
            pointer_bits
                .iter()
                .enumerate()
                .map(|(index, pointer)| NativeManagedMapCallable {
                    function_ref_bits: 0xA0 + index as u64,
                    environment_ref_bits: *pointer,
                    logical_atom: logical_source(index as u32),
                })
                .collect(),
        )
    }

    fn managed_source(
        plan: &ManagedConsumedVectorMapPlan,
        pointer_bits: &[u64],
    ) -> PublishedManagedMapSource {
        PublishedManagedMapSource {
            vector_identity: plan.source_vector_identity,
            layout_fingerprint: plan.source_layout_fingerprint,
            ownership_plan_fingerprint: plan.source_ownership_plan_fingerprint,
            allocation: VectorMapAllocationRange {
                base: 0x1000,
                size: 0x400,
            },
            children: pointer_bits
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

    fn retained_source(
        plan: &RetainedOutputMapPlan,
        length: usize,
    ) -> PublishedTrivialVectorAuthority {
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

    fn retained_projection(
        plan: &RetainedOutputMapPlan,
        environment_ref_bits: u64,
    ) -> BorrowedFactoryProjection {
        BorrowedFactoryProjection {
            logical_owner: ManagedMapLogicalAtomId(plan.factory_contract.stable_fingerprint.0.0[0]),
            borrow_root: BorrowRoot::OwnedAtom(OwnershipAtomId::from_u32(17)),
            borrow_identity: FactoryBorrowIdentity(7),
            borrow_region: FactoryBorrowRegionIdentity(11),
            protocol_identity: plan.factory_contract.factory_projection_protocol,
            component_path: plan.factory_contract.destination_path.clone(),
            machine_type: LirType::EnvironmentRef,
            component_size: plan.destination_managed_component.component_size,
            required_alignment: plan.destination_managed_component.required_alignment,
            environment_ref_bits,
            owner_live: true,
            owner_cleanup_active: true,
            borrow_live: true,
            carries_cleanup_obligation: false,
            active_destructive_operations: 0,
            version: 0,
        }
    }

    fn native_values_from_abstract(values: &ManagedMapDestinationValues) -> NativeManagedMapValues {
        match values {
            ManagedMapDestinationValues::Managed(values) => NativeManagedMapValues::Managed(
                values
                    .iter()
                    .map(|value| NativeManagedMapCallable {
                        function_ref_bits: value.function_ref_bits,
                        environment_ref_bits: value.environment_ref_bits,
                        logical_atom: value.atom,
                    })
                    .collect(),
            ),
            ManagedMapDestinationValues::Trivial(values) => {
                NativeManagedMapValues::Trivial(values.clone())
            }
        }
    }

    #[test]
    fn contract_specialized_native_kernels_execute_exact_success_rc() {
        let fixture = fixture(0);
        for contract in [
            NativeManagedMapContract::MoveThrough,
            NativeManagedMapContract::ConsumeToTrivial,
            NativeManagedMapContract::RetainedOutput,
        ] {
            let plan = kernel_plan(
                &fixture,
                contract,
                FactoryEnvironmentLowering::SsaLiveAcrossMapper,
            );
            let kernel = compile_native_managed_map_kernel(&fixture.target, &plan).unwrap();
            let report = match contract {
                NativeManagedMapContract::MoveThrough
                | NativeManagedMapContract::ConsumeToTrivial => kernel
                    .run(managed_input(&[0xCAFE, 0xBEEF]), None, None)
                    .unwrap(),
                NativeManagedMapContract::RetainedOutput => kernel
                    .run(
                        NativeManagedMapInput::Trivial(Box::new([3, 9])),
                        Some(0xCAFE_BABE),
                        None,
                    )
                    .unwrap(),
            };
            assert_eq!(report.source_frees, 1);
            assert_eq!(report.destination_publications, 1);
            assert_eq!(report.destination_frees, 1);
            assert_eq!(kernel.audit().runtime_ownership_dispatches, 0);
            match contract {
                NativeManagedMapContract::MoveThrough => {
                    assert_eq!((report.retains, report.releases), (0, 0));
                    assert_eq!(report.post_map_drop_releases, 2);
                }
                NativeManagedMapContract::ConsumeToTrivial => {
                    assert_eq!((report.retains, report.releases), (0, 2));
                    assert_eq!(report.post_map_drop_releases, 0);
                }
                NativeManagedMapContract::RetainedOutput => {
                    assert_eq!((report.retains, report.releases), (2, 0));
                    assert_eq!(report.post_map_drop_releases, 2);
                }
            }
        }
    }

    #[test]
    fn native_abort_cleanup_is_exact_at_zero_one_and_length() {
        let fixture = fixture(0);
        for contract in [
            NativeManagedMapContract::MoveThrough,
            NativeManagedMapContract::ConsumeToTrivial,
            NativeManagedMapContract::RetainedOutput,
        ] {
            let plan = kernel_plan(
                &fixture,
                contract,
                FactoryEnvironmentLowering::ReloadFromInvocationContext,
            );
            let kernel = compile_native_managed_map_kernel(&fixture.target, &plan).unwrap();
            for prefix in [0, 1, 3] {
                let report = match contract {
                    NativeManagedMapContract::MoveThrough
                    | NativeManagedMapContract::ConsumeToTrivial => kernel
                        .run(managed_input(&[0xA, 0xB, 0xC]), None, Some(prefix))
                        .unwrap(),
                    NativeManagedMapContract::RetainedOutput => kernel
                        .run(
                            NativeManagedMapInput::Trivial(Box::new([1, 2, 3])),
                            Some(0xD),
                            Some(prefix),
                        )
                        .unwrap(),
                };
                assert_eq!(report.values, NativeManagedMapValues::Aborted);
                assert_eq!(report.source_frees, 1);
                assert_eq!(report.destination_frees, 1);
                assert_eq!(report.destination_publications, 0);
            }
        }
    }

    #[test]
    fn retained_factory_lowerings_preserve_identical_semantics_across_abi_calls() {
        let fixture = fixture(0);
        let ssa_plan = kernel_plan(
            &fixture,
            NativeManagedMapContract::RetainedOutput,
            FactoryEnvironmentLowering::SsaLiveAcrossMapper,
        );
        let reload_plan = kernel_plan(
            &fixture,
            NativeManagedMapContract::RetainedOutput,
            FactoryEnvironmentLowering::ReloadFromInvocationContext,
        );
        assert_ne!(ssa_plan.stable_fingerprint, reload_plan.stable_fingerprint);
        let ssa = compile_native_managed_map_kernel(&fixture.target, &ssa_plan).unwrap();
        let reload = compile_native_managed_map_kernel(&fixture.target, &reload_plan).unwrap();
        let input = NativeManagedMapInput::Trivial(Box::new([2, 4, 8, 16]));
        let ssa_report = ssa.run(input.clone(), Some(0xFEED), None).unwrap();
        let reload_report = reload.run(input, Some(0xFEED), None).unwrap();
        assert_eq!(ssa_report.values, reload_report.values);
        assert_eq!(
            ssa_report.canonical_semantic_bytes,
            reload_report.canonical_semantic_bytes
        );
        assert_eq!(
            ssa_report.stable_trace_fingerprint,
            reload_report.stable_trace_fingerprint
        );
    }

    #[test]
    fn empty_and_equal_pointer_inputs_preserve_distinct_logical_ownership() {
        let fixture = fixture(0);
        for contract in [
            NativeManagedMapContract::MoveThrough,
            NativeManagedMapContract::ConsumeToTrivial,
            NativeManagedMapContract::RetainedOutput,
        ] {
            let plan = kernel_plan(
                &fixture,
                contract,
                FactoryEnvironmentLowering::ReloadFromInvocationContext,
            );
            let kernel = compile_native_managed_map_kernel(&fixture.target, &plan).unwrap();
            let empty = match contract {
                NativeManagedMapContract::MoveThrough
                | NativeManagedMapContract::ConsumeToTrivial => kernel
                    .run(NativeManagedMapInput::Managed(Box::new([])), None, None)
                    .unwrap(),
                NativeManagedMapContract::RetainedOutput => kernel
                    .run(NativeManagedMapInput::Trivial(Box::new([])), Some(0), None)
                    .unwrap(),
            };
            assert_eq!((empty.retains, empty.releases), (0, 0));

            if contract != NativeManagedMapContract::RetainedOutput {
                let report = kernel
                    .run(managed_input(&[0xAAAA, 0xAAAA]), None, None)
                    .unwrap();
                let atoms = report
                    .semantic
                    .iter()
                    .filter_map(|event| match event {
                        NativeManagedMapSemanticEvent::SourceOwnershipConsumed {
                            source, ..
                        } => Some(*source),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                assert_eq!(
                    atoms,
                    vec![ManagedMapLogicalAtomId(1), ManagedMapLogicalAtomId(2)]
                );
            }
        }
    }

    #[test]
    fn observer_faults_are_reported_after_the_native_lifecycle_returns() {
        let fixture = fixture(0);
        let plan = kernel_plan(
            &fixture,
            NativeManagedMapContract::MoveThrough,
            FactoryEnvironmentLowering::SsaLiveAcrossMapper,
        );
        let kernel = compile_native_managed_map_kernel(&fixture.target, &plan).unwrap();
        for faults in [
            NativeObserverFaults {
                capacity: Some(1),
                force_failure_at: None,
            },
            NativeObserverFaults {
                capacity: None,
                force_failure_at: Some(2),
            },
        ] {
            assert!(matches!(
                kernel.invoke(managed_input(&[0xA, 0xB]), None, None, faults,),
                Err(NativeJitError::ManagedVectorTraceObserver(_))
            ));
        }
    }

    #[test]
    fn native_kernel_identity_is_arena_independent_and_tamper_evident() {
        let first = fixture(0);
        let second = fixture(9);
        let first_plan = kernel_plan(
            &first,
            NativeManagedMapContract::MoveThrough,
            FactoryEnvironmentLowering::SsaLiveAcrossMapper,
        );
        let second_plan = kernel_plan(
            &second,
            NativeManagedMapContract::MoveThrough,
            FactoryEnvironmentLowering::SsaLiveAcrossMapper,
        );
        assert_eq!(
            first_plan.canonical_encoding,
            second_plan.canonical_encoding
        );
        assert_eq!(
            first_plan.stable_fingerprint,
            second_plan.stable_fingerprint
        );
        assert_ne!(
            first_plan.source_layout.representation,
            second_plan.source_layout.representation
        );

        let mut tampered = first_plan.clone();
        tampered.canonical_encoding[0] ^= 1;
        assert!(compile_native_managed_map_kernel(&first.target, &tampered).is_err());

        let mut wrong_atom = managed_input(&[0xCAFE]);
        let NativeManagedMapInput::Managed(values) = &mut wrong_atom else {
            unreachable!()
        };
        values[0].logical_atom = ManagedMapLogicalAtomId(99);
        let kernel = compile_native_managed_map_kernel(&first.target, &first_plan).unwrap();
        assert!(kernel.run(wrong_atom, None, None).is_err());
    }

    #[test]
    fn abstract_legalized_and_native_success_traces_are_byte_identical() {
        let fixture = fixture(0);
        for contract in [
            NativeManagedMapContract::MoveThrough,
            NativeManagedMapContract::ConsumeToTrivial,
        ] {
            let native_plan = kernel_plan(
                &fixture,
                contract,
                FactoryEnvironmentLowering::SsaLiveAcrossMapper,
            );
            let managed = native_plan.managed_plan.as_ref().unwrap();
            let pointers = [0xCAFE, 0xBEEF];
            let legal = legalize_managed_consumed_map(managed, pointers.len() as u32);

            let mut abstract_source = managed_source(managed, &pointers);
            let abstract_prepared = prepare_managed_consumed_map(
                &abstract_source,
                managed,
                &fixture.target,
                0x8000,
                u64::MAX,
            )
            .unwrap();
            let abstract_execution = execute_managed_consumed_map(
                abstract_prepared,
                &mut abstract_source,
                managed,
                &legal,
            )
            .unwrap();
            let abstract_trace =
                canonical_managed_map_trace(managed, &abstract_execution.events, None).unwrap();

            let mut lir_source = managed_source(managed, &pointers);
            let lir_prepared = prepare_managed_consumed_map(
                &lir_source,
                managed,
                &fixture.target,
                0x8000,
                u64::MAX,
            )
            .unwrap();
            let lir_execution =
                execute_managed_consumed_map(lir_prepared, &mut lir_source, managed, &legal)
                    .unwrap();
            let lir_trace =
                canonical_managed_map_trace(managed, &lir_execution.events, None).unwrap();
            assert_eq!(abstract_trace, lir_trace);

            let kernel = compile_native_managed_map_kernel(&fixture.target, &native_plan).unwrap();
            let native = kernel.run(managed_input(&pointers), None, None).unwrap();
            assert_eq!(
                encode_semantic_trace(&abstract_trace),
                native.canonical_semantic_bytes
            );
            assert_eq!(
                native_values_from_abstract(&abstract_execution.destination.values),
                native.values
            );
        }

        let native_plan = kernel_plan(
            &fixture,
            NativeManagedMapContract::RetainedOutput,
            FactoryEnvironmentLowering::ReloadFromInvocationContext,
        );
        let retained = native_plan.retained_plan.as_ref().unwrap();
        let inputs = [3_i64, 9_i64];
        let values = inputs
            .iter()
            .copied()
            .map(TrivialVectorElementValue::scalar)
            .collect::<Vec<_>>();
        let projection = retained_projection(retained, 0xCAFE_BABE);

        let mut abstract_source = retained_source(retained, inputs.len());
        let abstract_prepared = prepare_retained_output_map(
            &abstract_source,
            &projection,
            retained,
            &fixture.target,
            0x8000,
            u64::MAX,
        )
        .unwrap();
        let abstract_execution = execute_abstract_retained_output_map(
            abstract_prepared,
            &mut abstract_source,
            &projection,
            retained,
            &values,
        )
        .unwrap();
        let abstract_trace =
            canonical_retained_output_map_trace(&abstract_execution.events, false).unwrap();

        let mut lir_source = retained_source(retained, inputs.len());
        let lir_prepared = prepare_retained_output_map(
            &lir_source,
            &projection,
            retained,
            &fixture.target,
            0x8000,
            u64::MAX,
        )
        .unwrap();
        let legal = legalize_retained_output_map(retained, inputs.len() as u32);
        let lir_execution = execute_legalized_retained_output_map(
            lir_prepared,
            &mut lir_source,
            &projection,
            retained,
            &legal,
            &values,
        )
        .unwrap();
        let lir_trace = canonical_retained_output_map_trace(&lir_execution.events, false).unwrap();
        assert_eq!(abstract_trace, lir_trace);

        let kernel = compile_native_managed_map_kernel(&fixture.target, &native_plan).unwrap();
        let native = kernel
            .run(
                NativeManagedMapInput::Trivial(inputs.into()),
                Some(projection.environment_ref_bits),
                None,
            )
            .unwrap();
        assert_eq!(
            encode_semantic_trace(&abstract_trace),
            native.canonical_semantic_bytes
        );
        assert_eq!(
            native_values_from_abstract(&abstract_execution.destination.values),
            native.values
        );
    }

    #[test]
    fn abstract_legalized_and_native_abort_traces_are_byte_identical() {
        let fixture = fixture(0);
        for contract in [
            NativeManagedMapContract::MoveThrough,
            NativeManagedMapContract::ConsumeToTrivial,
        ] {
            let native_plan = kernel_plan(
                &fixture,
                contract,
                FactoryEnvironmentLowering::ReloadFromInvocationContext,
            );
            let managed = native_plan.managed_plan.as_ref().unwrap();
            let pointers = [0xA, 0xB, 0xC];
            let kernel = compile_native_managed_map_kernel(&fixture.target, &native_plan).unwrap();
            for prefix in [0, 1, pointers.len() as u32] {
                let mut source = managed_source(managed, &pointers);
                let prepared = prepare_managed_consumed_map(
                    &source,
                    managed,
                    &fixture.target,
                    0x8000,
                    u64::MAX,
                )
                .unwrap();
                let abstract_abort = execute_managed_map_with_preparation_failure(
                    prepared,
                    &mut source,
                    managed,
                    &fixture.target,
                    prefix,
                )
                .unwrap();
                let abstract_trace = canonical_managed_map_trace(
                    managed,
                    &abstract_abort.committed_events,
                    Some(&abstract_abort.abort.events),
                )
                .unwrap();
                let native = kernel
                    .run(managed_input(&pointers), None, Some(prefix))
                    .unwrap();
                assert_eq!(
                    encode_semantic_trace(&abstract_trace),
                    native.canonical_semantic_bytes
                );
            }
        }

        let native_plan = kernel_plan(
            &fixture,
            NativeManagedMapContract::RetainedOutput,
            FactoryEnvironmentLowering::ReloadFromInvocationContext,
        );
        let retained = native_plan.retained_plan.as_ref().unwrap();
        let inputs = [1_i64, 2_i64, 3_i64];
        let values = inputs
            .iter()
            .copied()
            .map(TrivialVectorElementValue::scalar)
            .collect::<Vec<_>>();
        let projection = retained_projection(retained, 0xD);
        let kernel = compile_native_managed_map_kernel(&fixture.target, &native_plan).unwrap();
        for prefix in [0, 1, inputs.len() as u32] {
            let mut source = retained_source(retained, inputs.len());
            let prepared = prepare_retained_output_map(
                &source,
                &projection,
                retained,
                &fixture.target,
                0x8000,
                u64::MAX,
            )
            .unwrap();
            let abstract_abort = execute_retained_output_map_with_preparation_failure(
                prepared,
                &mut source,
                &projection,
                retained,
                &values,
                &fixture.target,
                prefix,
            )
            .unwrap();
            let mut events = abstract_abort.committed_events.to_vec();
            events.extend_from_slice(&abstract_abort.abort.events);
            let abstract_trace = canonical_retained_output_map_trace(&events, true).unwrap();
            let native = kernel
                .run(
                    NativeManagedMapInput::Trivial(inputs.into()),
                    Some(projection.environment_ref_bits),
                    Some(prefix),
                )
                .unwrap();
            assert_eq!(
                encode_semantic_trace(&abstract_trace),
                native.canonical_semantic_bytes
            );
        }
    }

    #[test]
    fn concurrent_native_invocations_keep_contexts_and_failures_isolated() {
        let first = std::thread::spawn(|| {
            let fixture = fixture(0);
            let plan = kernel_plan(
                &fixture,
                NativeManagedMapContract::MoveThrough,
                FactoryEnvironmentLowering::SsaLiveAcrossMapper,
            );
            let kernel = compile_native_managed_map_kernel(&fixture.target, &plan).unwrap();
            kernel
                .run(managed_input(&[0x11, 0x22, 0x33]), None, Some(1))
                .unwrap()
        });
        let second = std::thread::spawn(|| {
            let fixture = fixture(4);
            let plan = kernel_plan(
                &fixture,
                NativeManagedMapContract::RetainedOutput,
                FactoryEnvironmentLowering::ReloadFromInvocationContext,
            );
            let kernel = compile_native_managed_map_kernel(&fixture.target, &plan).unwrap();
            kernel
                .run(
                    NativeManagedMapInput::Trivial(Box::new([5, 8])),
                    Some(0xF00D),
                    None,
                )
                .unwrap()
        });
        let first = first.join().unwrap();
        let second = second.join().unwrap();
        assert_eq!(first.contract, NativeManagedMapContract::MoveThrough);
        assert_eq!(first.values, NativeManagedMapValues::Aborted);
        assert_eq!(second.contract, NativeManagedMapContract::RetainedOutput);
        assert_eq!(second.retains, 2);
        assert_ne!(
            first.canonical_semantic_bytes,
            second.canonical_semantic_bytes
        );
    }

    #[test]
    fn independent_replay_rejects_semantic_and_physical_tampering() {
        let fixture = fixture(0);
        let plan = kernel_plan(
            &fixture,
            NativeManagedMapContract::MoveThrough,
            FactoryEnvironmentLowering::SsaLiveAcrossMapper,
        );
        let kernel = compile_native_managed_map_kernel(&fixture.target, &plan).unwrap();
        let report = kernel
            .run(managed_input(&[0xCAFE, 0xBEEF]), None, None)
            .unwrap();

        let mut semantic = report.clone();
        let event = semantic
            .semantic
            .iter_mut()
            .find(|event| {
                matches!(
                    event,
                    NativeManagedMapSemanticEvent::DestinationOwnershipPublished { .. }
                )
            })
            .unwrap();
        let NativeManagedMapSemanticEvent::DestinationOwnershipPublished { destination, .. } =
            event
        else {
            unreachable!()
        };
        destination.0 ^= 1;
        semantic.canonical_semantic_bytes = encode_semantic_trace(&semantic.semantic);
        semantic.stable_trace_fingerprint = fingerprint_bytes(
            "loom.vector.native-managed-map-trace.v1",
            &semantic.canonical_semantic_bytes,
        );
        assert!(verify_native_managed_map_report(&plan, &semantic, None).is_err());

        let mut physical = report;
        physical.physical[0].component_offset ^= 8;
        assert!(verify_native_managed_map_report(&plan, &physical, None).is_err());
    }
}
