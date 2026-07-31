//! V2.4C contract-specialized native managed-vector map kernels.
//!
//! The three admitted ownership contracts compile to separate Cranelift
//! functions. Ownership never depends on a runtime tag, pointer shape, vtable,
//! or dictionary. Every imported function has an exact target ABI signature
//! and receives one invocation-local context pointer explicitly.

use super::aligned_buffer::AlignedNativeBuffer;
use super::{NativeJitError, NativeJitResult, target};
use crate::compiler::optimizer_fingerprint::{StableCandidateFingerprint, StableHashWriter};
use crate::compiler::target_layout::SelectedTarget;
use crate::compiler::vector_element_layout::{
    PublishedVectorAllocationProof, VectorElementLayout, checked_vector_allocation,
};
use crate::compiler::vector_element_ownership::VectorElementOwnershipPlan;
use crate::compiler::vector_map_consumed::validate_disjoint_live_allocation_proofs;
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
#[cfg(test)]
use std::cell::Cell;
use std::marker::{PhantomData, PhantomPinned};
use std::mem::MaybeUninit;
use std::rc::Rc;

const NATIVE_MANAGED_MAP_TRACE_VERSION: u32 = 2;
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

#[derive(Clone, Debug, PartialEq, Eq)]
/// Implements `impl:COLL-VECTOR-MANAGED-MAP-LOGICAL-FUNCTION-IDENTITY`.
pub struct LogicalFunctionIdentity {
    pub stable_fingerprint: StableCandidateFingerprint,
    pub canonical_encoding: Box<[u8]>,
}

impl LogicalFunctionIdentity {
    fn from_canonical(canonical_encoding: Box<[u8]>) -> Self {
        let stable_fingerprint = fingerprint_bytes(
            "loom.vector.logical-function.v2",
            canonical_encoding.as_ref(),
        );
        Self {
            stable_fingerprint,
            canonical_encoding,
        }
    }

    fn source_fixture(definition_ordinal: u32) -> Self {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"loom.vector.logical-function.v2");
        bytes.push(0);
        bytes.extend_from_slice(b"fixture.managed-callable-definition");
        bytes.extend_from_slice(&definition_ordinal.to_le_bytes());
        bytes.extend_from_slice(b"callable(i64)->i64.v1");
        Self::from_canonical(bytes.into_boxed_slice())
    }

    fn callable_xor(source: &Self, mapper_identity: StableCandidateFingerprint, mask: u64) -> Self {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"loom.vector.logical-function.v2");
        bytes.push(1);
        bytes.extend_from_slice(&(source.canonical_encoding.len() as u64).to_le_bytes());
        bytes.extend_from_slice(&source.canonical_encoding);
        push_fingerprint(&mut bytes, mapper_identity);
        bytes.extend_from_slice(&mask.to_le_bytes());
        bytes.extend_from_slice(b"callable-xor-transform.v1");
        bytes.extend_from_slice(b"callable(i64)->i64.v1");
        Self::from_canonical(bytes.into_boxed_slice())
    }

    fn i64_xor(input: i64, mapper_identity: StableCandidateFingerprint, mask: u64) -> Self {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"loom.vector.logical-function.v2");
        bytes.push(2);
        bytes.extend_from_slice(&input.to_le_bytes());
        push_fingerprint(&mut bytes, mapper_identity);
        bytes.extend_from_slice(&mask.to_le_bytes());
        bytes.extend_from_slice(b"i64-to-callable-xor.v1");
        bytes.extend_from_slice(b"callable(i64)->i64.v1");
        Self::from_canonical(bytes.into_boxed_slice())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeManagedMapCallable {
    pub function_ref_bits: u64,
    pub environment_ref_bits: u64,
    pub logical_atom: ManagedMapLogicalAtomId,
    pub logical_function: LogicalFunctionIdentity,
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
        source_ownership: ManagedMapLogicalAtomId,
        function_identity: LogicalFunctionIdentity,
    },
    SourceI64Loaded {
        index: u32,
    },
    SourceOwnershipMovedToMapper {
        index: u32,
        source: ManagedMapLogicalAtomId,
    },
    MapperEvaluated {
        index: u32,
        function_identity: Option<LogicalFunctionIdentity>,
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
pub struct NativeManagedMapTransactionReport {
    pub contract: NativeManagedMapContract,
    pub source_length: u32,
    /// Diagnostic pointer bits only. This field never enters semantic trace
    /// identity or ownership grouping.
    pub factory_environment_bits: Option<u64>,
    /// Owned semantic-value/diagnostic input. Raw callable bits are excluded
    /// from canonical ownership trace identity.
    pub source_values: NativeManagedMapInput,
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
    pub caller_factory_borrow_live: bool,
    pub factory_owner_live: bool,
    pub destination_live: bool,
    pub environment_refcounts_at_terminal: Box<[u32]>,
    pub observer_flags: u32,
}

/// Compatibility name for the V2.4C transaction report. The report stops at
/// the map terminal; post-map owner and destination cleanup are reported by
/// [`NativeManagedMapFinalLifecycleReport`].
pub type NativeManagedMapReport = NativeManagedMapTransactionReport;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeManagedMapFinalLifecycleReport {
    pub transaction: NativeManagedMapTransactionReport,
    pub caller_borrow_ends: u32,
    pub factory_owner_releases: u32,
    pub destination_element_releases: u32,
    pub destination_frees: u32,
    pub final_environment_refcounts: Box<[u32]>,
    pub cleanup_failure_latched: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePostMapLifecycleState {
    AbortedTerminal,
    PublishedTrivialDestination,
    PublishedMovedDestination,
    PublishedRetainedDestination,
    FactoryAuthorityFinalized { destination_live: bool },
    DestinationDestroyed,
    Finished,
}

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
struct NativeMapRecord {
    sequence: u64,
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
    next_sequence: u64,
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
    caller_factory_borrow_live: u8,
    factory_owner_live: u8,
    caller_borrow_ends: u32,
    factory_owner_releases: u32,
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
        let session = self.execute_transaction_with_faults(
            input,
            factory_environment_bits,
            failure_index,
            NativeObserverFaults::default(),
        )?;
        let report = session.transaction_report().clone();
        session.finish()?;
        Ok(report)
    }

    #[must_use = "a successful native map transaction owns post-map lifecycle authority"]
    pub fn execute_transaction(
        &self,
        input: NativeManagedMapInput,
        factory_environment_bits: Option<u64>,
        failure_index: Option<u32>,
    ) -> NativeJitResult<NativeManagedMapInvocationSession<'_>> {
        self.execute_transaction_with_faults(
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

    fn execute_transaction_with_faults(
        &self,
        input: NativeManagedMapInput,
        factory_environment_bits: Option<u64>,
        failure_index: Option<u32>,
        faults: NativeObserverFaults,
    ) -> NativeJitResult<NativeManagedMapInvocationSession<'_>> {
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
        let transaction_report = match backing.capture_transaction_report(&self.plan, failure_index)
        {
            Ok(report) => report,
            Err(error) => {
                backing.cleanup_infallible(&self.plan);
                return Err(error);
            }
        };
        let lifecycle_state = if failure_index.is_some() {
            NativePostMapLifecycleState::AbortedTerminal
        } else {
            match self.plan.contract {
                NativeManagedMapContract::MoveThrough => {
                    NativePostMapLifecycleState::PublishedMovedDestination
                }
                NativeManagedMapContract::ConsumeToTrivial => {
                    NativePostMapLifecycleState::PublishedTrivialDestination
                }
                NativeManagedMapContract::RetainedOutput => {
                    NativePostMapLifecycleState::PublishedRetainedDestination
                }
            }
        };
        Ok(NativeManagedMapInvocationSession {
            artifact: self,
            backing: Some(backing),
            transaction_report,
            lifecycle_state,
            cleanup_failure_latched: false,
            #[cfg(test)]
            cleanup_probe: None,
        })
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
    source_storage: AlignedNativeBuffer,
    destination_storage: AlignedNativeBuffer,
    source_allocation_proof: PublishedVectorAllocationProof,
    destination_allocation_proof: PublishedVectorAllocationProof,
    source_payload: *mut u8,
    destination_payload: *mut u8,
    source_owned: Box<[u8]>,
    destination_owned: Box<[u8]>,
    environment_refcounts: Box<[u32]>,
    environment_pointer_bits: Box<[u64]>,
    source_function_identities: Box<[LogicalFunctionIdentity]>,
    source_i64_values: Box<[i64]>,
    input_diagnostic: NativeManagedMapInput,
    context: NativeManagedMapInvocationContext,
}

#[must_use = "explicit finish proves that post-map lifecycle cleanup succeeded"]
/// Implements `impl:COLL-VECTOR-MANAGED-MAP-POST-LIFECYCLE`.
pub struct NativeManagedMapInvocationSession<'artifact> {
    artifact: &'artifact NativeManagedMapKernel,
    backing: Option<NativeManagedMapInvocationBacking>,
    transaction_report: NativeManagedMapTransactionReport,
    lifecycle_state: NativePostMapLifecycleState,
    cleanup_failure_latched: bool,
    #[cfg(test)]
    cleanup_probe: Option<Rc<Cell<NativeCleanupProbe>>>,
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct NativeCleanupProbe {
    caller_borrow_ends: u32,
    factory_owner_releases: u32,
    destination_element_releases: u32,
    destination_frees: u32,
    final_refcount: u32,
    cleanup_failed: bool,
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

fn mapped_logical_function(
    plan: &NativeManagedMapKernelPlan,
    index: u32,
    source_functions: &[LogicalFunctionIdentity],
    source_i64_values: &[i64],
) -> NativeJitResult<Option<LogicalFunctionIdentity>> {
    match plan.contract {
        NativeManagedMapContract::MoveThrough => {
            let source = source_functions.get(index as usize).ok_or_else(|| {
                NativeJitError::ManagedVectorTraceObserver(
                    "logical source function identity is missing".into(),
                )
            })?;
            let managed = plan.managed_plan.as_ref().ok_or_else(|| {
                NativeJitError::ManagedVectorTraceObserver(
                    "managed mapper identity is missing".into(),
                )
            })?;
            Ok(Some(match managed.mapper {
                ManagedSourceMapper::CallableIdentity => source.clone(),
                ManagedSourceMapper::CallableFunctionRefXor(mask) => {
                    LogicalFunctionIdentity::callable_xor(source, managed.mapper_identity.0, mask)
                }
                ManagedSourceMapper::CallableToFunctionRefBits => {
                    return Err(NativeJitError::ManagedVectorTraceObserver(
                        "trivial-output mapper cannot produce a callable identity".into(),
                    ));
                }
            }))
        }
        NativeManagedMapContract::ConsumeToTrivial => Ok(None),
        NativeManagedMapContract::RetainedOutput => {
            let input = *source_i64_values.get(index as usize).ok_or_else(|| {
                NativeJitError::ManagedVectorTraceObserver(
                    "retained-output source value is missing".into(),
                )
            })?;
            let retained = plan.retained_plan.as_ref().ok_or_else(|| {
                NativeJitError::ManagedVectorTraceObserver(
                    "retained-output mapper identity is missing".into(),
                )
            })?;
            let RetainedOutputCodeMapper::I64ToFunctionRefXor(mask) = retained.code_mapper;
            Ok(Some(LogicalFunctionIdentity::i64_xor(
                input,
                retained.code_mapper_identity.0,
                mask,
            )))
        }
    }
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
    bytes.extend_from_slice(&target.compact_fingerprint().0.to_le_bytes());
    bytes.extend_from_slice(&target.layout().pointer_size.to_le_bytes());
    bytes.extend_from_slice(&target.layout().pointer_alignment.to_le_bytes());
    let canonical_encoding = bytes.into_boxed_slice();
    let stable_fingerprint = fingerprint_bytes(
        "loom.vector.native-managed-map-kernel.v2",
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
        target_fingerprint: target.compact_fingerprint().0,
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
        if target.layout().pointer_size != 8 {
            return Err(NativeJitError::UnsupportedValueShape(
                "V2.4C currently requires one 64-bit native target".into(),
            ));
        }
        let length = match &input {
            NativeManagedMapInput::Managed(values) => values.len(),
            NativeManagedMapInput::Trivial(values) => values.len(),
        };
        let source_function_identities = match &input {
            NativeManagedMapInput::Managed(values) => values
                .iter()
                .map(|value| value.logical_function.clone())
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            NativeManagedMapInput::Trivial(_) => Box::new([]),
        };
        let source_i64_values = match &input {
            NativeManagedMapInput::Trivial(values) => values.clone(),
            NativeManagedMapInput::Managed(_) => Box::new([]),
        };
        let input_diagnostic = input.clone();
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
        let source_checked =
            checked_vector_allocation(length as u64, &plan.source_layout, target.layout())
                .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
        let destination_checked =
            checked_vector_allocation(length as u64, &plan.destination_layout, target.layout())
                .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
        debug_assert_eq!(source_checked.payload_bytes, source_bytes as u64);
        debug_assert_eq!(destination_checked.payload_bytes, destination_bytes as u64);
        let mut source_storage = AlignedNativeBuffer::new(
            source_checked.allocation_bytes,
            source_checked.allocation_alignment as u32,
        )?;
        let mut destination_storage = AlignedNativeBuffer::new(
            destination_checked.allocation_bytes,
            destination_checked.allocation_alignment as u32,
        )?;
        let source_allocation_base = source_storage.as_mut_ptr();
        let destination_allocation_base = destination_storage.as_mut_ptr();
        // SAFETY: the generic allocation planner proved these offsets lie
        // inside their complete aligned allocations.
        let source_payload =
            unsafe { source_allocation_base.add(source_checked.payload_offset as usize) };
        let destination_payload =
            unsafe { destination_allocation_base.add(destination_checked.payload_offset as usize) };
        let source_allocation_proof = PublishedVectorAllocationProof::new(
            source_allocation_base as usize as u64,
            length as u64,
            plan.source_layout.size,
            plan.source_layout.stride,
            plan.source_layout.alignment,
            target,
            source_storage.logical_size() as u64,
        )
        .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
        let destination_allocation_proof = PublishedVectorAllocationProof::new(
            destination_allocation_base as usize as u64,
            length as u64,
            plan.destination_layout.size,
            plan.destination_layout.stride,
            plan.destination_layout.alignment,
            target,
            destination_storage.logical_size() as u64,
        )
        .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
        validate_native_component_domains(&source_allocation_proof, &plan.source_layout, length)?;
        validate_native_component_domains(
            &destination_allocation_proof,
            &plan.destination_layout,
            length,
        )?;
        validate_disjoint_live_allocation_proofs(
            &source_allocation_proof,
            &destination_allocation_proof,
            target,
        )
        .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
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
            next_sequence: 0,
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
            caller_factory_borrow_live: u8::from(
                plan.contract == NativeManagedMapContract::RetainedOutput,
            ),
            factory_owner_live: u8::from(plan.contract == NativeManagedMapContract::RetainedOutput),
            caller_borrow_ends: 0,
            factory_owner_releases: 0,
            source_destroyed: 0,
            destination_published: 0,
        };
        Ok(Self {
            records,
            source_storage,
            destination_storage,
            source_allocation_proof,
            destination_allocation_proof,
            source_payload,
            destination_payload,
            source_owned,
            destination_owned,
            environment_refcounts,
            environment_pointer_bits,
            source_function_identities,
            source_i64_values,
            input_diagnostic,
            context,
        })
    }

    fn capture_transaction_report(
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
        let (semantic, physical) = decode_records(
            plan,
            &records,
            &self.source_function_identities,
            &self.source_i64_values,
        )?;
        let values = if aborted {
            NativeManagedMapValues::Aborted
        } else {
            decode_destination(
                plan,
                self.destination_payload,
                self.context.length,
                &self.source_function_identities,
                &self.source_i64_values,
            )?
        };
        let canonical_semantic_bytes = encode_semantic_trace(&semantic);
        let stable_trace_fingerprint = fingerprint_bytes(
            "loom.vector.native-managed-map-trace.v2",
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
            source_values: self.input_diagnostic.clone(),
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
            caller_factory_borrow_live: self.context.caller_factory_borrow_live != 0,
            factory_owner_live: self.context.factory_owner_live != 0,
            destination_live: !aborted && self.context.destination_frees == 0,
            environment_refcounts_at_terminal: self.environment_refcounts.clone(),
            observer_flags,
        };
        verify_native_managed_map_report(plan, &report, failure_index)?;
        Ok(report)
    }

    fn finalize_factory_authority(&mut self) -> NativeJitResult<()> {
        if self.context.factory_lease_active != 0
            || self.context.caller_factory_borrow_live == 0
            || self.context.factory_owner_live == 0
        {
            return Err(NativeJitError::InvalidInvocation(
                "caller factory authority is not in the finalizable state".into(),
            ));
        }
        let current = self.environment_refcounts.first().copied().ok_or_else(|| {
            NativeJitError::ManagedVectorTraceObserver(
                "retained-output factory ledger is missing".into(),
            )
        })?;
        if current == 0 {
            return Err(NativeJitError::ManagedVectorTraceObserver(
                "factory owner has no live reference to release".into(),
            ));
        }
        self.context.caller_factory_borrow_live = 0;
        self.context.caller_borrow_ends = self.context.caller_borrow_ends.wrapping_add(1);
        self.environment_refcounts[0] = current - 1;
        self.context.factory_owner_live = 0;
        self.context.factory_owner_releases = self.context.factory_owner_releases.wrapping_add(1);
        Ok(())
    }

    fn destroy_published_destination(
        &mut self,
        plan: &NativeManagedMapKernelPlan,
    ) -> NativeJitResult<()> {
        if self.context.destination_published == 0 || self.context.destination_frees != 0 {
            return Err(NativeJitError::InvalidInvocation(
                "published native map destination is not destroyable".into(),
            ));
        }
        if plan.contract != NativeManagedMapContract::ConsumeToTrivial {
            let ownership = plan.destination_ownership.as_ref().ok_or_else(|| {
                NativeJitError::InvalidInvocation("destination ownership plan is missing".into())
            })?;
            let (_, environment) = callable_components(&plan.destination_layout, ownership)?;
            for index in 0..self.context.length {
                let base = index * plan.destination_layout.stride as usize;
                let environment_ref = unsafe {
                    self.destination_payload
                        .add(base + environment.offset as usize)
                        .cast::<u64>()
                        .read()
                };
                let status = unsafe {
                    match plan.contract {
                        NativeManagedMapContract::MoveThrough => native_release_moved_destination(
                            &mut self.context,
                            index,
                            environment_ref,
                            1,
                        ),
                        NativeManagedMapContract::RetainedOutput => {
                            native_release_retained_destination(
                                &mut self.context,
                                index,
                                environment_ref,
                                1,
                            )
                        }
                        NativeManagedMapContract::ConsumeToTrivial => unreachable!(),
                    }
                };
                if status != 0 {
                    return Err(NativeJitError::ManagedVectorTraceObserver(
                        "post-map destination destruction failed".into(),
                    ));
                }
            }
        }
        let status = unsafe { native_free_destination(&mut self.context) };
        if status != 0 {
            return Err(NativeJitError::ManagedVectorTraceObserver(
                "post-map destination free failed".into(),
            ));
        }
        self.context.destination_published = 0;
        Ok(())
    }

    fn validate_final_lifecycle(&self, plan: &NativeManagedMapKernelPlan) -> NativeJitResult<()> {
        let caller_balanced = plan.contract != NativeManagedMapContract::RetainedOutput
            || (self.context.caller_factory_borrow_live == 0
                && self.context.factory_owner_live == 0
                && self.context.caller_borrow_ends == 1
                && self.context.factory_owner_releases == 1);
        if !caller_balanced
            || self.context.factory_lease_active != 0
            || self.context.destination_published != 0
            || self
                .destination_owned
                .iter()
                .any(|ownership| *ownership != 0)
            || self
                .environment_refcounts
                .iter()
                .any(|refcount| *refcount != 0)
        {
            return Err(NativeJitError::ManagedVectorTraceObserver(
                "post-map lifecycle did not reach an exact balanced terminal".into(),
            ));
        }
        Ok(())
    }

    fn cleanup_infallible(&mut self, plan: &NativeManagedMapKernelPlan) {
        if plan.contract == NativeManagedMapContract::RetainedOutput {
            if self.context.factory_lease_active != 0 {
                self.context.factory_lease_active = 0;
            }
            if self.context.caller_factory_borrow_live != 0 {
                self.context.caller_factory_borrow_live = 0;
                self.context.caller_borrow_ends = self.context.caller_borrow_ends.wrapping_add(1);
            }
            if self.context.factory_owner_live != 0 {
                if let Some(current) = self.environment_refcounts.first_mut() {
                    if *current != 0 {
                        *current -= 1;
                        self.context.factory_owner_releases =
                            self.context.factory_owner_releases.wrapping_add(1);
                    } else {
                        self.context.flags |= FLAG_RC_UNDERFLOW;
                    }
                } else {
                    self.context.flags |= FLAG_CONTEXT_MISMATCH;
                }
                self.context.factory_owner_live = 0;
            }
        }
        if self.context.destination_published != 0 && self.context.destination_frees == 0 {
            if plan.contract != NativeManagedMapContract::ConsumeToTrivial {
                let environment_offset = plan
                    .destination_layout
                    .components
                    .iter()
                    .find(|component| component.ty == LirType::EnvironmentRef)
                    .map(|component| component.offset as usize);
                if let Some(offset) = environment_offset {
                    for index in 0..self.context.length {
                        if self.destination_owned.get(index).copied() != Some(1) {
                            continue;
                        }
                        let base = index * plan.destination_layout.stride as usize;
                        let environment_ref = unsafe {
                            self.destination_payload
                                .add(base + offset)
                                .cast::<u64>()
                                .read()
                        };
                        unsafe {
                            match plan.contract {
                                NativeManagedMapContract::MoveThrough => {
                                    let _ = native_release_moved_destination(
                                        &mut self.context,
                                        index,
                                        environment_ref,
                                        1,
                                    );
                                }
                                NativeManagedMapContract::RetainedOutput => {
                                    let _ = native_release_retained_destination(
                                        &mut self.context,
                                        index,
                                        environment_ref,
                                        1,
                                    );
                                }
                                NativeManagedMapContract::ConsumeToTrivial => {}
                            }
                        }
                    }
                } else {
                    self.context.flags |= FLAG_CONTEXT_MISMATCH;
                }
            }
            let _ = unsafe { native_free_destination(&mut self.context) };
            self.context.destination_published = 0;
        }
    }
}

impl NativeManagedMapInvocationSession<'_> {
    pub fn transaction_report(&self) -> &NativeManagedMapTransactionReport {
        &self.transaction_report
    }

    pub fn lifecycle_state(&self) -> NativePostMapLifecycleState {
        self.lifecycle_state
    }

    #[cfg(test)]
    fn attach_cleanup_probe(&mut self, probe: Rc<Cell<NativeCleanupProbe>>) {
        self.cleanup_probe = Some(probe);
    }

    pub fn copy_destination_values(&self) -> NativeJitResult<NativeManagedMapValues> {
        if !matches!(
            self.lifecycle_state,
            NativePostMapLifecycleState::PublishedTrivialDestination
                | NativePostMapLifecycleState::PublishedMovedDestination
                | NativePostMapLifecycleState::PublishedRetainedDestination
                | NativePostMapLifecycleState::FactoryAuthorityFinalized {
                    destination_live: true
                }
        ) {
            return Err(NativeJitError::InvalidInvocation(
                "native map destination is not live for inspection".into(),
            ));
        }
        let backing = self.backing.as_ref().ok_or_else(|| {
            NativeJitError::InvalidInvocation("native map invocation backing is absent".into())
        })?;
        decode_destination(
            &self.artifact.plan,
            backing.destination_payload,
            backing.context.length,
            &backing.source_function_identities,
            &backing.source_i64_values,
        )
    }

    pub fn end_factory_borrow_and_release_owner(&mut self) -> NativeJitResult<()> {
        if self.artifact.plan.contract != NativeManagedMapContract::RetainedOutput
            || !matches!(
                self.lifecycle_state,
                NativePostMapLifecycleState::PublishedRetainedDestination
                    | NativePostMapLifecycleState::AbortedTerminal
            )
        {
            return Err(NativeJitError::InvalidInvocation(
                "caller factory authority cannot be finalized in this lifecycle state".into(),
            ));
        }
        let destination_live = matches!(
            self.lifecycle_state,
            NativePostMapLifecycleState::PublishedRetainedDestination
        );
        self.backing
            .as_mut()
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation("native map invocation backing is absent".into())
            })?
            .finalize_factory_authority()?;
        self.lifecycle_state =
            NativePostMapLifecycleState::FactoryAuthorityFinalized { destination_live };
        Ok(())
    }

    pub fn destroy_published_destination(&mut self) -> NativeJitResult<()> {
        let permitted = matches!(
            self.lifecycle_state,
            NativePostMapLifecycleState::PublishedTrivialDestination
                | NativePostMapLifecycleState::PublishedMovedDestination
                | NativePostMapLifecycleState::FactoryAuthorityFinalized {
                    destination_live: true
                }
        );
        if !permitted {
            return Err(NativeJitError::InvalidInvocation(
                "native map destination destruction violates lifecycle ordering".into(),
            ));
        }
        self.backing
            .as_mut()
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation("native map invocation backing is absent".into())
            })?
            .destroy_published_destination(&self.artifact.plan)?;
        self.lifecycle_state = NativePostMapLifecycleState::DestinationDestroyed;
        Ok(())
    }

    pub fn finish(mut self) -> NativeJitResult<NativeManagedMapFinalLifecycleReport> {
        if self.artifact.plan.contract == NativeManagedMapContract::RetainedOutput
            && matches!(
                self.lifecycle_state,
                NativePostMapLifecycleState::PublishedRetainedDestination
                    | NativePostMapLifecycleState::AbortedTerminal
            )
        {
            self.end_factory_borrow_and_release_owner()?;
        }
        if matches!(
            self.lifecycle_state,
            NativePostMapLifecycleState::PublishedTrivialDestination
                | NativePostMapLifecycleState::PublishedMovedDestination
                | NativePostMapLifecycleState::FactoryAuthorityFinalized {
                    destination_live: true
                }
        ) {
            self.destroy_published_destination()?;
        }
        if self.artifact.plan.contract != NativeManagedMapContract::RetainedOutput
            && matches!(
                self.lifecycle_state,
                NativePostMapLifecycleState::AbortedTerminal
            )
        {
            self.lifecycle_state = NativePostMapLifecycleState::DestinationDestroyed;
        }
        if matches!(
            self.lifecycle_state,
            NativePostMapLifecycleState::FactoryAuthorityFinalized {
                destination_live: false
            }
        ) {
            self.lifecycle_state = NativePostMapLifecycleState::DestinationDestroyed;
        }
        if !matches!(
            self.lifecycle_state,
            NativePostMapLifecycleState::DestinationDestroyed
        ) {
            return Err(NativeJitError::InvalidInvocation(
                "native map lifecycle is not ready to finish".into(),
            ));
        }
        let backing = self.backing.as_ref().ok_or_else(|| {
            NativeJitError::InvalidInvocation("native map invocation backing is absent".into())
        })?;
        backing.validate_final_lifecycle(&self.artifact.plan)?;
        let final_report = NativeManagedMapFinalLifecycleReport {
            transaction: self.transaction_report.clone(),
            caller_borrow_ends: backing.context.caller_borrow_ends,
            factory_owner_releases: backing.context.factory_owner_releases,
            destination_element_releases: backing.context.post_map_drop_releases,
            destination_frees: backing.context.destination_frees,
            final_environment_refcounts: backing.environment_refcounts.clone(),
            cleanup_failure_latched: self.cleanup_failure_latched,
        };
        self.lifecycle_state = NativePostMapLifecycleState::Finished;
        Ok(final_report)
    }
}

impl Drop for NativeManagedMapInvocationSession<'_> {
    fn drop(&mut self) {
        if matches!(self.lifecycle_state, NativePostMapLifecycleState::Finished) {
            return;
        }
        if let Some(backing) = self.backing.as_mut() {
            backing.cleanup_infallible(&self.artifact.plan);
            self.cleanup_failure_latched = backing.context.flags != 0
                || backing
                    .environment_refcounts
                    .iter()
                    .any(|refcount| *refcount != 0)
                || backing
                    .destination_owned
                    .iter()
                    .any(|ownership| *ownership != 0);
            #[cfg(test)]
            if let Some(probe) = self.cleanup_probe.as_ref() {
                probe.set(NativeCleanupProbe {
                    caller_borrow_ends: backing.context.caller_borrow_ends,
                    factory_owner_releases: backing.context.factory_owner_releases,
                    destination_element_releases: backing.context.post_map_drop_releases,
                    destination_frees: backing.context.destination_frees,
                    final_refcount: backing.environment_refcounts.first().copied().unwrap_or(0),
                    cleanup_failed: self.cleanup_failure_latched,
                });
            }
        }
        self.lifecycle_state = NativePostMapLifecycleState::Finished;
    }
}

fn checked_payload_bytes(length: usize, stride: u32) -> NativeJitResult<usize> {
    length
        .checked_mul(stride as usize)
        .ok_or_else(|| NativeJitError::InvalidInvocation("native map payload overflow".into()))
}

fn validate_native_component_domains(
    proof: &PublishedVectorAllocationProof,
    layout: &VectorElementLayout,
    length: usize,
) -> NativeJitResult<()> {
    if length == 0 {
        return Ok(());
    }
    let last = u64::try_from(length - 1).map_err(|_| {
        NativeJitError::InvalidInvocation(
            "native vector length is not representable by the allocation proof".into(),
        )
    })?;
    for index in [0, last] {
        for component in layout.components.iter() {
            let width = match component.ty {
                LirType::I64 | LirType::FunctionRef | LirType::EnvironmentRef => 8,
                _ => {
                    return Err(NativeJitError::UnsupportedValueShape(
                        "native managed-map component lacks one exact supported width".into(),
                    ));
                }
            };
            proof
                .checked_native_relative_offset(index, component.offset, width, component.alignment)
                .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
        }
    }
    Ok(())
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
                if value.logical_function != LogicalFunctionIdentity::source_fixture(index as u32) {
                    return Err(NativeJitError::InvalidInvocation(
                        "native managed-map source logical function identity is noncanonical"
                            .into(),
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
    source_functions: &[LogicalFunctionIdentity],
    source_i64_values: &[i64],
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
                        Ok(NativeManagedMapCallable {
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
                            logical_function: mapped_logical_function(
                                plan,
                                index as u32,
                                source_functions,
                                source_i64_values,
                            )?
                            .ok_or_else(|| {
                                NativeJitError::ManagedVectorTraceObserver(
                                    "managed destination lacks a logical function identity".into(),
                                )
                            })?,
                        })
                    })
                    .collect::<NativeJitResult<Vec<_>>>()?
                    .into_boxed_slice(),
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
    {
        return Err(NativeJitError::ManagedVectorTraceObserver(
            "native managed-map transaction did not discharge source authority".into(),
        ));
    }
    if aborted {
        if context.destination_frees != 1
            || context.destination_publications != 0
            || context.destination_published != 0
            || backing.destination_owned.iter().any(|owned| *owned != 0)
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
        || context.destination_frees != 0
    {
        return Err(NativeJitError::ManagedVectorTraceObserver(
            "successful native map did not return one live published destination".into(),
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
    match contract {
        NativeManagedMapContract::RetainedOutput => {
            let expected_refcount = if aborted {
                1
            } else {
                1_u32.checked_add(context.length as u32).ok_or_else(|| {
                    NativeJitError::ManagedVectorTraceObserver(
                        "retained-output terminal refcount overflow".into(),
                    )
                })?
            };
            if context.caller_factory_borrow_live == 0
                || context.factory_owner_live == 0
                || context.caller_borrow_ends != 0
                || context.factory_owner_releases != 0
                || backing.environment_refcounts.as_ref() != [expected_refcount]
            {
                return Err(NativeJitError::ManagedVectorTraceObserver(
                    "retained-output map terminal modified caller factory authority".into(),
                ));
            }
        }
        NativeManagedMapContract::MoveThrough if !aborted => {
            if backing.destination_owned.iter().any(|owned| *owned != 1)
                || backing
                    .environment_refcounts
                    .iter()
                    .any(|count| *count != 1)
            {
                return Err(NativeJitError::ManagedVectorTraceObserver(
                    "move-through map terminal lacks live destination ownership".into(),
                ));
            }
        }
        NativeManagedMapContract::ConsumeToTrivial if !aborted => {
            if backing.destination_owned.iter().any(|owned| *owned != 0)
                || backing
                    .environment_refcounts
                    .iter()
                    .any(|count| *count != 0)
            {
                return Err(NativeJitError::ManagedVectorTraceObserver(
                    "consume-to-trivial terminal retained managed ownership".into(),
                ));
            }
        }
        _ => {
            if backing
                .environment_refcounts
                .iter()
                .any(|count| *count != 0)
            {
                return Err(NativeJitError::ManagedVectorTraceObserver(
                    "aborted managed map retained an environment reference".into(),
                ));
            }
        }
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
    let sequence = context.next_sequence;
    let Some(next_sequence) = sequence.checked_add(1) else {
        context.flags |= FLAG_TRACE_OVERFLOW;
        return;
    };
    unsafe {
        context
            .records
            .add(context.record_count)
            .write(MaybeUninit::new(NativeMapRecord {
                sequence,
                channel: channel as u32,
                kind: kind as u32,
                args,
            }));
    }
    context.next_sequence = next_sequence;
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
    if plan.target_fingerprint != target_layout.compact_fingerprint().0
        || target_layout.layout().pointer_size != 8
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
    let isa = target::host_isa(target_layout)?.into_isa();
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
    }
    builder.ins().jump(terminal, &[]);

    builder.switch_to_block(terminal);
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
        imported_call_count: 15,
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
    source_functions: &[LogicalFunctionIdentity],
    source_i64_values: &[i64],
) -> NativeJitResult<(
    Vec<NativeManagedMapSemanticEvent>,
    Vec<NativeManagedMapPhysicalAccess>,
)> {
    let mut semantic = Vec::new();
    let mut physical = Vec::new();
    for (expected_sequence, record) in records.iter().enumerate() {
        if record.sequence
            != u64::try_from(expected_sequence).map_err(|_| {
                NativeJitError::ManagedVectorTraceObserver(
                    "native managed-map trace sequence exceeds u64".into(),
                )
            })?
        {
            return Err(NativeJitError::ManagedVectorTraceObserver(
                "native managed-map trace sequence is not invocation-local and monotonic".into(),
            ));
        }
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
                        let index = decode_u32(record.args[0], "source index")?;
                        NativeManagedMapSemanticEvent::SourceCallableComponentsLoaded {
                            index,
                            source_ownership: ManagedMapLogicalAtomId(u64::from(index) + 1),
                            function_identity: source_functions
                                .get(index as usize)
                                .ok_or_else(|| {
                                    NativeJitError::ManagedVectorTraceObserver(
                                        "source logical function identity is absent".into(),
                                    )
                                })?
                                .clone(),
                        }
                    }
                    EVENT_SOURCE_I64_LOADED => NativeManagedMapSemanticEvent::SourceI64Loaded {
                        index: decode_u32(record.args[0], "source index")?,
                    },
                    EVENT_SOURCE_MOVED_TO_MAPPER => {
                        NativeManagedMapSemanticEvent::SourceOwnershipMovedToMapper {
                            index: decode_u32(record.args[0], "source index")?,
                            source: decode_atom(record.args[1]),
                        }
                    }
                    EVENT_MAPPER_EVALUATED => {
                        let index = decode_u32(record.args[0], "mapper index")?;
                        NativeManagedMapSemanticEvent::MapperEvaluated {
                            index,
                            function_identity: mapped_logical_function(
                                plan,
                                index,
                                source_functions,
                                source_i64_values,
                            )?,
                        }
                    }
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
    let mut loaded: Option<(u32, LogicalFunctionIdentity)> = None;
    let mut convert = |event: &ManagedMapOwnershipEvent, aborted: bool| -> NativeJitResult<()> {
        match event {
            ManagedMapOwnershipEvent::DestinationAllocated => {
                trace.push(NativeManagedMapSemanticEvent::DestinationAllocationCreated);
            }
            ManagedMapOwnershipEvent::SourceComponentsLoaded { index, .. } => {
                let source_ownership = ManagedMapLogicalAtomId(u64::from(*index) + 1);
                let function_identity = LogicalFunctionIdentity::source_fixture(*index);
                loaded = Some((*index, function_identity.clone()));
                trace.push(
                    NativeManagedMapSemanticEvent::SourceCallableComponentsLoaded {
                        index: *index,
                        source_ownership,
                        function_identity,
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
                let (loaded_index, function_identity) = loaded.as_ref().ok_or_else(|| {
                    NativeJitError::ManagedVectorTraceObserver(
                        "abstract managed-map mapper lacks a preceding source load".into(),
                    )
                })?;
                if *loaded_index != *index {
                    return Err(NativeJitError::ManagedVectorTraceObserver(
                        "abstract managed-map mapper/source index mismatch".into(),
                    ));
                }
                let output_identity = match plan.mapper {
                    ManagedSourceMapper::CallableIdentity => Some(function_identity.clone()),
                    ManagedSourceMapper::CallableFunctionRefXor(mask) => {
                        Some(LogicalFunctionIdentity::callable_xor(
                            function_identity,
                            plan.mapper_identity.0,
                            mask,
                        ))
                    }
                    ManagedSourceMapper::CallableToFunctionRefBits => None,
                };
                trace.push(NativeManagedMapSemanticEvent::MapperEvaluated {
                    index: *index,
                    function_identity: output_identity,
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
    plan: &RetainedOutputMapPlan,
    events: &[RetainedOutputMapEvent],
    aborted: bool,
) -> NativeJitResult<Box<[NativeManagedMapSemanticEvent]>> {
    let mut trace = Vec::new();
    let mut last_input = None;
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
                last_input = Some((*index, *value));
                trace.push(NativeManagedMapSemanticEvent::SourceI64Loaded { index: *index });
            }
            RetainedOutputMapEvent::CodeMapperFunctionRefProduced { index, .. } => {
                let (input_index, input) = last_input.ok_or_else(|| {
                    NativeJitError::ManagedVectorTraceObserver(
                        "retained mapper result lacks its canonical input value".into(),
                    )
                })?;
                if input_index != *index {
                    return Err(NativeJitError::ManagedVectorTraceObserver(
                        "retained mapper input/result index mismatch".into(),
                    ));
                }
                let RetainedOutputCodeMapper::I64ToFunctionRefXor(mask) = plan.code_mapper;
                trace.push(NativeManagedMapSemanticEvent::MapperEvaluated {
                    index: *index,
                    function_identity: Some(LogicalFunctionIdentity::i64_xor(
                        input,
                        plan.code_mapper_identity.0,
                        mask,
                    )),
                });
            }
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
        let mut payload = Vec::new();
        let tag = match event {
            NativeManagedMapSemanticEvent::DestinationAllocationCreated => 0,
            NativeManagedMapSemanticEvent::FactoryBorrowLeaseValidated {
                factory_owner,
                borrow,
                region,
            } => {
                payload.extend_from_slice(&factory_owner.0.to_le_bytes());
                payload.extend_from_slice(&borrow.0.to_le_bytes());
                payload.extend_from_slice(&region.0.to_le_bytes());
                1
            }
            NativeManagedMapSemanticEvent::SourceCallableComponentsLoaded {
                index,
                source_ownership,
                function_identity,
            } => {
                payload.extend_from_slice(&index.to_le_bytes());
                payload.extend_from_slice(&source_ownership.0.to_le_bytes());
                encode_logical_function_identity(&mut payload, function_identity);
                2
            }
            NativeManagedMapSemanticEvent::SourceI64Loaded { index } => {
                payload.extend_from_slice(&index.to_le_bytes());
                3
            }
            NativeManagedMapSemanticEvent::SourceOwnershipMovedToMapper { index, source } => {
                payload.extend_from_slice(&index.to_le_bytes());
                payload.extend_from_slice(&source.0.to_le_bytes());
                4
            }
            NativeManagedMapSemanticEvent::MapperEvaluated {
                index,
                function_identity,
            } => {
                payload.extend_from_slice(&index.to_le_bytes());
                match function_identity {
                    Some(identity) => {
                        payload.push(1);
                        encode_logical_function_identity(&mut payload, identity);
                    }
                    None => payload.push(0),
                }
                5
            }
            NativeManagedMapSemanticEvent::SourceOwnershipConsumed { index, source } => {
                payload.extend_from_slice(&index.to_le_bytes());
                payload.extend_from_slice(&source.0.to_le_bytes());
                6
            }
            NativeManagedMapSemanticEvent::SourceEnvironmentReleased { index, source } => {
                payload.extend_from_slice(&index.to_le_bytes());
                payload.extend_from_slice(&source.0.to_le_bytes());
                7
            }
            NativeManagedMapSemanticEvent::FactoryEnvironmentProjectionObtained {
                index,
                factory_owner,
            } => {
                payload.extend_from_slice(&index.to_le_bytes());
                payload.extend_from_slice(&factory_owner.0.to_le_bytes());
                8
            }
            NativeManagedMapSemanticEvent::BorrowedCallableCandidateAssembled { index } => {
                payload.extend_from_slice(&index.to_le_bytes());
                9
            }
            NativeManagedMapSemanticEvent::FactoryLineageValidated { index, region } => {
                payload.extend_from_slice(&index.to_le_bytes());
                payload.extend_from_slice(&region.0.to_le_bytes());
                10
            }
            NativeManagedMapSemanticEvent::EnvironmentRetained { index, destination } => {
                payload.extend_from_slice(&index.to_le_bytes());
                payload.extend_from_slice(&destination.0.to_le_bytes());
                11
            }
            NativeManagedMapSemanticEvent::DestinationElementComponentsStored { index } => {
                payload.extend_from_slice(&index.to_le_bytes());
                12
            }
            NativeManagedMapSemanticEvent::DestinationOwnershipPublished {
                index,
                source,
                destination,
            } => {
                payload.extend_from_slice(&index.to_le_bytes());
                payload.extend_from_slice(&source.0.to_le_bytes());
                payload.extend_from_slice(&destination.0.to_le_bytes());
                13
            }
            NativeManagedMapSemanticEvent::DestinationTrivialElementPublished { index } => {
                payload.extend_from_slice(&index.to_le_bytes());
                14
            }
            NativeManagedMapSemanticEvent::PrefixesAdvanced {
                source,
                destination,
                retained,
            } => {
                payload.extend_from_slice(&source.to_le_bytes());
                payload.extend_from_slice(&destination.to_le_bytes());
                payload.extend_from_slice(&retained.to_le_bytes());
                15
            }
            NativeManagedMapSemanticEvent::SourceAllocationFreed => 16,
            NativeManagedMapSemanticEvent::DestinationPublished => 17,
            NativeManagedMapSemanticEvent::FactoryBorrowLeaseReleased => 18,
            NativeManagedMapSemanticEvent::MapAbortStarted { prefix } => {
                payload.extend_from_slice(&prefix.to_le_bytes());
                19
            }
            NativeManagedMapSemanticEvent::DestinationPrefixElementReleased {
                index,
                ownership,
            } => {
                payload.extend_from_slice(&index.to_le_bytes());
                payload.extend_from_slice(&ownership.0.to_le_bytes());
                20
            }
            NativeManagedMapSemanticEvent::SourceSuffixElementReleased { index, ownership } => {
                payload.extend_from_slice(&index.to_le_bytes());
                payload.extend_from_slice(&ownership.0.to_le_bytes());
                21
            }
            NativeManagedMapSemanticEvent::DestinationAllocationFreed => 22,
            NativeManagedMapSemanticEvent::SourceAllocationFreedOnAbort => 23,
            NativeManagedMapSemanticEvent::MapAbortCompleted => 24,
        };
        bytes.push(tag);
        bytes.extend_from_slice(&(payload.len() as u64).to_le_bytes());
        bytes.extend_from_slice(&payload);
    }
    bytes.into_boxed_slice()
}

fn encode_logical_function_identity(bytes: &mut Vec<u8>, identity: &LogicalFunctionIdentity) {
    push_fingerprint(bytes, identity.stable_fingerprint);
    bytes.extend_from_slice(&(identity.canonical_encoding.len() as u64).to_le_bytes());
    bytes.extend_from_slice(&identity.canonical_encoding);
}

fn validate_logical_function_identities(
    report: &NativeManagedMapTransactionReport,
) -> NativeJitResult<()> {
    let mut identities: Vec<&LogicalFunctionIdentity> = Vec::new();
    if let NativeManagedMapInput::Managed(values) = &report.source_values {
        identities.extend(values.iter().map(|value| &value.logical_function));
    }
    if let NativeManagedMapValues::Managed(values) = &report.values {
        identities.extend(values.iter().map(|value| &value.logical_function));
    }
    for event in report.semantic.iter() {
        match event {
            NativeManagedMapSemanticEvent::SourceCallableComponentsLoaded {
                function_identity,
                ..
            } => identities.push(function_identity),
            NativeManagedMapSemanticEvent::MapperEvaluated {
                function_identity: Some(function_identity),
                ..
            } => identities.push(function_identity),
            _ => {}
        }
    }
    for identity in identities.iter().copied() {
        if fingerprint_bytes(
            "loom.vector.logical-function.v2",
            &identity.canonical_encoding,
        ) != identity.stable_fingerprint
        {
            return Err(NativeJitError::ManagedVectorTraceObserver(
                "logical function fingerprint disagrees with canonical identity bytes".into(),
            ));
        }
    }
    validate_logical_identity_collisions(&identities, |bytes| {
        fingerprint_bytes("loom.vector.logical-function.v2", bytes)
    })
}

fn validate_logical_identity_collisions(
    identities: &[&LogicalFunctionIdentity],
    digest: impl Fn(&[u8]) -> StableCandidateFingerprint,
) -> NativeJitResult<()> {
    for (left_index, left) in identities.iter().copied().enumerate() {
        for right in identities.iter().copied().skip(left_index + 1) {
            if digest(&left.canonical_encoding) == digest(&right.canonical_encoding)
                && left.canonical_encoding != right.canonical_encoding
            {
                return Err(NativeJitError::ManagedVectorTraceObserver(
                    "logical function fingerprint collision names unequal canonical bytes".into(),
                ));
            }
        }
    }
    Ok(())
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
    validate_logical_function_identities(report)?;
    if report.contract != plan.contract
        || report.observer_flags != 0
        || encode_semantic_trace(&report.semantic) != report.canonical_semantic_bytes
        || fingerprint_bytes(
            "loom.vector.native-managed-map-trace.v2",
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
                let source_value = match &report.source_values {
                    NativeManagedMapInput::Managed(values) => {
                        values.get(index as usize).ok_or_else(|| {
                            NativeJitError::ManagedVectorTraceObserver(
                                "managed source value record is incomplete".into(),
                            )
                        })?
                    }
                    _ => {
                        return Err(NativeJitError::ManagedVectorTraceObserver(
                            "managed map report has the wrong source value domain".into(),
                        ));
                    }
                };
                let source = ManagedMapLogicalAtomId(u64::from(index) + 1);
                if source_value.logical_atom != source
                    || source_value.logical_function
                        != LogicalFunctionIdentity::source_fixture(index)
                {
                    return Err(NativeJitError::ManagedVectorTraceObserver(
                        "managed source logical identity is noncanonical".into(),
                    ));
                }
                expected.push(
                    NativeManagedMapSemanticEvent::SourceCallableComponentsLoaded {
                        index,
                        source_ownership: source,
                        function_identity: source_value.logical_function.clone(),
                    },
                );
                expected.push(
                    NativeManagedMapSemanticEvent::SourceOwnershipMovedToMapper { index, source },
                );
                let managed = plan.managed_plan.as_ref().ok_or_else(|| {
                    NativeJitError::ManagedVectorTraceObserver(
                        "native managed-map mapper contract is absent".into(),
                    )
                })?;
                let (mapped_bits, mapped_identity) = match managed.mapper {
                    ManagedSourceMapper::CallableIdentity => (
                        source_value.function_ref_bits,
                        Some(source_value.logical_function.clone()),
                    ),
                    ManagedSourceMapper::CallableFunctionRefXor(mask) => (
                        source_value.function_ref_bits ^ mask,
                        Some(LogicalFunctionIdentity::callable_xor(
                            &source_value.logical_function,
                            managed.mapper_identity.0,
                            mask,
                        )),
                    ),
                    ManagedSourceMapper::CallableToFunctionRefBits => {
                        (source_value.function_ref_bits, None)
                    }
                };
                expected.push(NativeManagedMapSemanticEvent::MapperEvaluated {
                    index,
                    function_identity: mapped_identity.clone(),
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
                                function_ref_bits: mapped_bits,
                                environment_ref_bits: source_value.environment_ref_bits,
                                logical_atom: destination,
                                logical_function: mapped_identity
                                    .clone()
                                    .expect("move-through mapper has callable identity"),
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
                            trivial.push(mapped_bits as i64);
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
                let input = match &report.source_values {
                    NativeManagedMapInput::Trivial(values) => {
                        *values.get(index as usize).ok_or_else(|| {
                            NativeJitError::ManagedVectorTraceObserver(
                                "retained-output source value record is incomplete".into(),
                            )
                        })?
                    }
                    _ => {
                        return Err(NativeJitError::ManagedVectorTraceObserver(
                            "retained-output report has the wrong source value domain".into(),
                        ));
                    }
                };
                expected.push(NativeManagedMapSemanticEvent::SourceI64Loaded { index });
                let retained = plan.retained_plan.as_ref().ok_or_else(|| {
                    NativeJitError::ManagedVectorTraceObserver(
                        "native retained-output mapper contract is absent".into(),
                    )
                })?;
                let RetainedOutputCodeMapper::I64ToFunctionRefXor(mask) = retained.code_mapper;
                let mapped = input as u64 ^ mask;
                let mapped_identity =
                    LogicalFunctionIdentity::i64_xor(input, retained.code_mapper_identity.0, mask);
                expected.extend([
                    NativeManagedMapSemanticEvent::MapperEvaluated {
                        index,
                        function_identity: Some(mapped_identity.clone()),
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
                        logical_function: mapped_identity,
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
    if report.retains != expected_retains
        || report.releases != expected_releases
        || report.post_map_drop_releases != 0
        || report.source_frees != 1
        || report.destination_frees != u32::from(failure_index.is_some())
        || report.destination_publications != u32::from(failure_index.is_none())
        || report.factory_lease_active
        || report.destination_live != failure_index.is_none()
        || (plan.contract == NativeManagedMapContract::RetainedOutput
            && (!report.caller_factory_borrow_live || !report.factory_owner_live))
    {
        return Err(NativeJitError::ManagedVectorTraceObserver(
            "native managed-map terminal counters disagree with semantic replay".into(),
        ));
    }
    let expected_terminal_refcounts = match (plan.contract, failure_index.is_some()) {
        (NativeManagedMapContract::RetainedOutput, true) => vec![1],
        (NativeManagedMapContract::RetainedOutput, false) => {
            vec![1_u32.saturating_add(report.source_length)]
        }
        (NativeManagedMapContract::MoveThrough, false) => {
            vec![1; report.source_length as usize]
        }
        _ => vec![0; report.environment_refcounts_at_terminal.len()],
    };
    if report.environment_refcounts_at_terminal.as_ref() != expected_terminal_refcounts.as_slice()
        || (plan.contract != NativeManagedMapContract::RetainedOutput
            && (report.caller_factory_borrow_live || report.factory_owner_live))
    {
        return Err(NativeJitError::ManagedVectorTraceObserver(
            "native managed-map terminal authority snapshot is inconsistent".into(),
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
        PublishedVectorAllocationProof, VectorElementEvidence, derive_vector_element_layout,
    };
    use crate::compiler::vector_element_ownership::derive_vector_element_ownership_plan;
    use crate::compiler::vector_map_consumed::{
        PublishedTrivialVectorAuthority, TrivialVectorAuthorityState, TrivialVectorElementValue,
        TrivialVectorMapElementPlan, TrivialVectorMapMapper,
        TrivialVectorMapperOperationalContract, derive_consumed_vector_map_plan,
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
        let function_bits = (0..pointer_bits.len())
            .map(|index| 0xA0 + index as u64)
            .collect::<Vec<_>>();
        managed_input_with_function_bits(pointer_bits, &function_bits)
    }

    fn managed_input_with_function_bits(
        pointer_bits: &[u64],
        function_bits: &[u64],
    ) -> NativeManagedMapInput {
        assert_eq!(pointer_bits.len(), function_bits.len());
        NativeManagedMapInput::Managed(
            pointer_bits
                .iter()
                .zip(function_bits)
                .enumerate()
                .map(|(index, (pointer, function))| NativeManagedMapCallable {
                    function_ref_bits: *function,
                    environment_ref_bits: *pointer,
                    logical_atom: logical_source(index as u32),
                    logical_function: LogicalFunctionIdentity::source_fixture(index as u32),
                })
                .collect(),
        )
    }

    fn managed_source(
        fixture: &Fixture,
        plan: &ManagedConsumedVectorMapPlan,
        pointer_bits: &[u64],
    ) -> PublishedManagedMapSource {
        PublishedManagedMapSource {
            vector_identity: plan.source_vector_identity,
            layout_fingerprint: plan.source_layout_fingerprint,
            ownership_plan_fingerprint: plan.source_ownership_plan_fingerprint,
            allocation: PublishedVectorAllocationProof::new(
                0x1000,
                pointer_bits.len() as u64,
                fixture.callable_layout.size,
                plan.source_stride,
                plan.source_alignment,
                &fixture.target,
                u64::MAX,
            )
            .unwrap(),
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
                fixture.i64_layout.size,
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

    fn native_values_from_abstract(
        plan: &NativeManagedMapKernelPlan,
        source_i64: &[i64],
        values: &ManagedMapDestinationValues,
    ) -> NativeManagedMapValues {
        match values {
            ManagedMapDestinationValues::Managed(values) => NativeManagedMapValues::Managed(
                values
                    .iter()
                    .enumerate()
                    .map(|(index, value)| NativeManagedMapCallable {
                        function_ref_bits: value.function_ref_bits,
                        environment_ref_bits: value.environment_ref_bits,
                        logical_atom: value.atom,
                        logical_function: match plan.contract {
                            NativeManagedMapContract::MoveThrough => {
                                let source = LogicalFunctionIdentity::source_fixture(index as u32);
                                let managed = plan.managed_plan.as_ref().unwrap();
                                match managed.mapper {
                                    ManagedSourceMapper::CallableIdentity => source,
                                    ManagedSourceMapper::CallableFunctionRefXor(mask) => {
                                        LogicalFunctionIdentity::callable_xor(
                                            &source,
                                            managed.mapper_identity.0,
                                            mask,
                                        )
                                    }
                                    ManagedSourceMapper::CallableToFunctionRefBits => {
                                        unreachable!()
                                    }
                                }
                            }
                            NativeManagedMapContract::RetainedOutput => {
                                let retained = plan.retained_plan.as_ref().unwrap();
                                let RetainedOutputCodeMapper::I64ToFunctionRefXor(mask) =
                                    retained.code_mapper;
                                LogicalFunctionIdentity::i64_xor(
                                    source_i64[index],
                                    retained.code_mapper_identity.0,
                                    mask,
                                )
                            }
                            NativeManagedMapContract::ConsumeToTrivial => unreachable!(),
                        },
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
            assert_eq!(report.destination_frees, 0);
            assert!(report.destination_live);
            assert_eq!(kernel.audit().runtime_ownership_dispatches, 0);
            match contract {
                NativeManagedMapContract::MoveThrough => {
                    assert_eq!((report.retains, report.releases), (0, 0));
                    assert_eq!(report.post_map_drop_releases, 0);
                }
                NativeManagedMapContract::ConsumeToTrivial => {
                    assert_eq!((report.retains, report.releases), (0, 2));
                    assert_eq!(report.post_map_drop_releases, 0);
                }
                NativeManagedMapContract::RetainedOutput => {
                    assert_eq!((report.retains, report.releases), (2, 0));
                    assert_eq!(report.post_map_drop_releases, 0);
                }
            }
        }
    }

    #[test]
    fn retained_session_separates_map_terminal_from_post_map_lifecycle() {
        let fixture = fixture(0);
        let plan = kernel_plan(
            &fixture,
            NativeManagedMapContract::RetainedOutput,
            FactoryEnvironmentLowering::ReloadFromInvocationContext,
        );
        let kernel = compile_native_managed_map_kernel(&fixture.target, &plan).unwrap();
        let mut session = kernel
            .execute_transaction(
                NativeManagedMapInput::Trivial(Box::new([3, 9])),
                Some(0xCAFE_BABE),
                None,
            )
            .unwrap();
        let transaction = session.transaction_report();
        assert_eq!(
            session.lifecycle_state(),
            NativePostMapLifecycleState::PublishedRetainedDestination
        );
        assert!(transaction.caller_factory_borrow_live);
        assert!(transaction.factory_owner_live);
        assert!(transaction.destination_live);
        assert_eq!(transaction.environment_refcounts_at_terminal.as_ref(), [3]);
        assert_eq!(transaction.destination_frees, 0);
        assert_eq!(transaction.post_map_drop_releases, 0);

        let before = session.copy_destination_values().unwrap();
        session.end_factory_borrow_and_release_owner().unwrap();
        let after = session.copy_destination_values().unwrap();
        assert_eq!(before, after);
        assert!(session.end_factory_borrow_and_release_owner().is_err());
        session.destroy_published_destination().unwrap();
        assert!(session.copy_destination_values().is_err());
        let final_report = session.finish().unwrap();
        assert_eq!(final_report.caller_borrow_ends, 1);
        assert_eq!(final_report.factory_owner_releases, 1);
        assert_eq!(final_report.destination_element_releases, 2);
        assert_eq!(final_report.destination_frees, 1);
        assert_eq!(final_report.final_environment_refcounts.as_ref(), [0]);
    }

    #[test]
    fn retained_abort_preserves_caller_factory_authority_until_explicit_finish() {
        let fixture = fixture(0);
        let plan = kernel_plan(
            &fixture,
            NativeManagedMapContract::RetainedOutput,
            FactoryEnvironmentLowering::ReloadFromInvocationContext,
        );
        let kernel = compile_native_managed_map_kernel(&fixture.target, &plan).unwrap();
        for prefix in [0, 1, 3] {
            let mut session = kernel
                .execute_transaction(
                    NativeManagedMapInput::Trivial(Box::new([1, 2, 3])),
                    Some(0xD00D),
                    Some(prefix),
                )
                .unwrap();
            let report = session.transaction_report();
            assert_eq!(report.values, NativeManagedMapValues::Aborted);
            assert!(report.caller_factory_borrow_live);
            assert!(report.factory_owner_live);
            assert_eq!(report.environment_refcounts_at_terminal.as_ref(), [1]);
            assert_eq!(report.destination_frees, 1);
            session.end_factory_borrow_and_release_owner().unwrap();
            let final_report = session.finish().unwrap();
            assert_eq!(final_report.factory_owner_releases, 1);
            assert_eq!(final_report.final_environment_refcounts.as_ref(), [0]);
        }
    }

    #[test]
    fn panic_unwind_uses_infallible_session_cleanup_once() {
        let fixture = fixture(0);
        let plan = kernel_plan(
            &fixture,
            NativeManagedMapContract::RetainedOutput,
            FactoryEnvironmentLowering::ReloadFromInvocationContext,
        );
        let kernel = compile_native_managed_map_kernel(&fixture.target, &plan).unwrap();
        let probe = Rc::new(Cell::new(NativeCleanupProbe::default()));
        let observed = Rc::clone(&probe);
        let unwind = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut session = kernel
                .execute_transaction(
                    NativeManagedMapInput::Trivial(Box::new([4, 8])),
                    Some(0xFACA_DE00),
                    None,
                )
                .unwrap();
            session.attach_cleanup_probe(observed);
            assert!(session.transaction_report().destination_live);
            panic!("intentional V2.4C-R unwind");
        }));
        assert!(unwind.is_err());
        assert_eq!(
            probe.get(),
            NativeCleanupProbe {
                caller_borrow_ends: 1,
                factory_owner_releases: 1,
                destination_element_releases: 2,
                destination_frees: 1,
                final_refcount: 0,
                cleanup_failed: false,
            }
        );
    }

    #[test]
    fn raw_callable_bits_do_not_enter_v2_canonical_semantic_identity() {
        let fixture = fixture(0);
        let plan = kernel_plan(
            &fixture,
            NativeManagedMapContract::MoveThrough,
            FactoryEnvironmentLowering::SsaLiveAcrossMapper,
        );
        let first_kernel = compile_native_managed_map_kernel(&fixture.target, &plan).unwrap();
        let second_kernel = compile_native_managed_map_kernel(&fixture.target, &plan).unwrap();
        let first = first_kernel
            .run(
                managed_input_with_function_bits(&[0x1000, 0x2000], &[0x10, 0x20]),
                None,
                None,
            )
            .unwrap();
        let second = second_kernel
            .run(
                managed_input_with_function_bits(&[0xA000, 0xB000], &[0x90, 0xA0]),
                None,
                None,
            )
            .unwrap();
        assert_eq!(
            first.canonical_semantic_bytes,
            second.canonical_semantic_bytes
        );
        assert_eq!(
            first.stable_trace_fingerprint,
            second.stable_trace_fingerprint
        );
        assert_ne!(first.source_values, second.source_values);
        assert_ne!(first.values, second.values);
    }

    #[test]
    fn retained_factory_pointer_bits_and_v1_bytes_cannot_define_v2_identity() {
        let fixture = fixture(0);
        let plan = kernel_plan(
            &fixture,
            NativeManagedMapContract::RetainedOutput,
            FactoryEnvironmentLowering::ReloadFromInvocationContext,
        );
        let first_kernel = compile_native_managed_map_kernel(&fixture.target, &plan).unwrap();
        let second_kernel = compile_native_managed_map_kernel(&fixture.target, &plan).unwrap();
        let first = first_kernel
            .run(
                NativeManagedMapInput::Trivial(Box::new([5, 8])),
                Some(0x1000),
                None,
            )
            .unwrap();
        let second = second_kernel
            .run(
                NativeManagedMapInput::Trivial(Box::new([5, 8])),
                Some(0xF000),
                None,
            )
            .unwrap();
        assert_eq!(
            first.canonical_semantic_bytes,
            second.canonical_semantic_bytes
        );
        assert_ne!(first.values, second.values);
        assert_eq!(
            u32::from_le_bytes(
                first.canonical_semantic_bytes[..4]
                    .try_into()
                    .expect("trace version prefix"),
            ),
            2
        );

        let mut historical = first;
        historical.canonical_semantic_bytes[..4].copy_from_slice(&1_u32.to_le_bytes());
        historical.stable_trace_fingerprint = fingerprint_bytes(
            "loom.vector.native-managed-map-trace.v2",
            &historical.canonical_semantic_bytes,
        );
        assert!(verify_native_managed_map_report(&plan, &historical, None).is_err());
    }

    #[test]
    fn logical_function_collision_check_compares_complete_canonical_bytes() {
        let first = LogicalFunctionIdentity::source_fixture(0);
        let second = LogicalFunctionIdentity::source_fixture(1);
        let forced = StableCandidateFingerprint([0xA5; 4]);
        assert!(validate_logical_identity_collisions(&[&first, &second], |_| forced).is_err());
    }

    #[test]
    fn logical_function_identity_is_independent_of_environment_ownership() {
        let function = LogicalFunctionIdentity::source_fixture(7);
        let first_owner = NativeManagedMapCallable {
            function_ref_bits: 0xAAAA,
            environment_ref_bits: 0x1111,
            logical_atom: ManagedMapLogicalAtomId(1),
            logical_function: function.clone(),
        };
        let second_owner = NativeManagedMapCallable {
            function_ref_bits: 0xBBBB,
            environment_ref_bits: 0x2222,
            logical_atom: ManagedMapLogicalAtomId(99),
            logical_function: function,
        };
        assert_ne!(first_owner.logical_atom, second_owner.logical_atom);
        assert_ne!(
            first_owner.environment_ref_bits,
            second_owner.environment_ref_bits
        );
        assert_eq!(first_owner.logical_function, second_owner.logical_function);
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
                kernel.execute_transaction_with_faults(
                    managed_input(&[0xA, 0xB]),
                    None,
                    None,
                    faults,
                ),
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

            let mut abstract_source = managed_source(&fixture, managed, &pointers);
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

            let mut lir_source = managed_source(&fixture, managed, &pointers);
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
                native_values_from_abstract(
                    &native_plan,
                    &[],
                    &abstract_execution.destination.values,
                ),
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

        let mut abstract_source = retained_source(&fixture, retained, inputs.len());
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
            canonical_retained_output_map_trace(retained, &abstract_execution.events, false)
                .unwrap();

        let mut lir_source = retained_source(&fixture, retained, inputs.len());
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
        let lir_trace =
            canonical_retained_output_map_trace(retained, &lir_execution.events, false).unwrap();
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
            native_values_from_abstract(
                &native_plan,
                &inputs,
                &abstract_execution.destination.values,
            ),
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
                let mut source = managed_source(&fixture, managed, &pointers);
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
            let mut source = retained_source(&fixture, retained, inputs.len());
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
            let abstract_trace =
                canonical_retained_output_map_trace(retained, &events, true).unwrap();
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
            "loom.vector.native-managed-map-trace.v2",
            &semantic.canonical_semantic_bytes,
        );
        assert!(verify_native_managed_map_report(&plan, &semantic, None).is_err());

        let mut physical = report;
        physical.physical[0].component_offset ^= 8;
        assert!(verify_native_managed_map_report(&plan, &physical, None).is_err());
    }
}
