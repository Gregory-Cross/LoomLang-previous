//! V2.3E artifact-tethered native managed-vector lifecycle crucible.
//!
//! The observer deliberately uses one invocation-local, fixed-capacity sink.
//! Its callback performs no allocation, formatting, indexing, locking, or
//! unwinding. Raw environment bits are diagnostic inputs only: stable logical
//! ownership identities come from the source program's semantic atoms.

use super::aligned_buffer::AlignedNativeBuffer;
use super::{NativeJitError, NativeJitResult, target};
#[cfg(test)]
use crate::compiler::managed_vector_trace::compare_managed_vector_semantic_traces;
use crate::compiler::managed_vector_trace::{
    LegalizedManagedVectorProgram, LogicalBorrowIdentity, LogicalOwnershipIdentity,
    LogicalPromotionIdentity, ManagedVectorDiagnosticEvent, ManagedVectorLegalInstruction,
    ManagedVectorLifecycleContract, ManagedVectorLifecycleProgram, ManagedVectorOwnershipEvent,
    ManagedVectorOwnershipTrace, ManagedVectorPhysicalAccessEvent, ManagedVectorPhysicalAccessKind,
    ManagedVectorTierTrace, ManagedVectorTraceTier, callable_trace_components,
    validate_managed_vector_physical_accesses, verify_managed_vector_ownership_trace,
};
use crate::compiler::target_layout::SelectedTarget;
use crate::compiler::vector_element_layout::{
    PublishedVectorAllocationProof, VectorElementLayout, checked_vector_allocation,
};
use crate::compiler::vector_element_ownership::{
    ManagedElementDropOperationIdentity, ManagedElementRetainOperationIdentity,
    VectorElementDropGlueIdentity, VectorElementOwnershipPlan,
};
use crate::lir::module::RepresentationTable;
use crate::lir::types::LirType;
use cranelift_codegen::ir::{AbiParam, InstBuilder, MemFlagsData, UserFuncName, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};
use std::marker::{PhantomData, PhantomPinned};
use std::mem::MaybeUninit;
use std::rc::Rc;

const CHANNEL_SEMANTIC: u32 = 1;
const CHANNEL_PHYSICAL: u32 = 2;
const CHANNEL_DIAGNOSTIC: u32 = 3;

const CMD_ALLOCATE: usize = 1;
const CMD_START_CONSTRUCTION: usize = 2;
const CMD_COMMIT_ELEMENT: usize = 3;
const CMD_PUBLISH_VECTOR: usize = 4;
const CMD_START_BORROW: usize = 5;
const CMD_USE_BORROW: usize = 6;
const CMD_RETAIN_ENVIRONMENT: usize = 7;
const CMD_PUBLISH_PROMOTION: usize = 8;
const CMD_END_BORROW: usize = 9;
const CMD_TRY_PUBLISHED_DROP: usize = 10;
const CMD_RELEASE_VECTOR_ELEMENT: usize = 11;
const CMD_FREE_PUBLISHED_VECTOR: usize = 12;
const CMD_DESTROY_VECTOR: usize = 13;
const CMD_USE_PROMOTED: usize = 14;
const CMD_RELEASE_PROMOTED: usize = 15;
const CMD_REJECT_PREPARATION: usize = 16;
const CMD_START_PREFIX_CLEANUP: usize = 17;
const CMD_RELEASE_PREFIX_ELEMENT: usize = 18;
const CMD_FREE_CONSTRUCTION: usize = 19;
const CMD_PHYSICAL_ACCESS: usize = 20;

const SEM_ALLOCATION_CREATED: u32 = 1;
const SEM_CONSTRUCTION_STARTED: u32 = 2;
const SEM_ELEMENT_COMMITTED: u32 = 3;
const SEM_VECTOR_PUBLISHED: u32 = 4;
const SEM_BORROW_STARTED: u32 = 5;
const SEM_BORROW_ENDED: u32 = 6;
const SEM_ENVIRONMENT_RETAINED: u32 = 7;
const SEM_PROMOTION_PUBLISHED: u32 = 8;
const SEM_DROP_STARTED: u32 = 9;
const SEM_ELEMENT_RELEASED: u32 = 10;
const SEM_ALLOCATION_FREED: u32 = 11;
const SEM_VECTOR_DESTROYED: u32 = 12;
const SEM_PROMOTED_RELEASED: u32 = 13;
const SEM_PREFIX_CLEANUP_STARTED: u32 = 14;
const SEM_PREFIX_ELEMENT_RELEASED: u32 = 15;
const SEM_CONSTRUCTION_FREED: u32 = 16;

const DIAG_PREPARATION_REJECTED: u32 = 1;
const DIAG_DROP_REJECTED_LIVE_BORROW: u32 = 2;

const FLAG_STATE_VIOLATION: u32 = 1 << 0;
const FLAG_SINK_OVERFLOW: u32 = 1 << 1;
const FLAG_FORCED_OBSERVER_FAILURE: u32 = 1 << 2;
const FLAG_POINTER_MISMATCH: u32 = 1 << 3;
const FLAG_RC_UNDERFLOW: u32 = 1 << 4;

const ABSENT_SLOT: u32 = u32::MAX;

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
struct NativeTraceRecord {
    channel: u32,
    kind: u32,
    args: [u64; 8],
}

#[repr(C)]
struct NativeManagedVectorCallbackContext {
    records: *mut MaybeUninit<NativeTraceRecord>,
    record_capacity: usize,
    record_count: usize,
    flags: u32,
    callback_count: usize,
    force_failure_at: usize,

    element_count: usize,
    source_owned: *mut u8,
    vector_owned: *mut u8,
    element_environment_slots: *mut u32,
    element_function_bits: *mut u64,

    borrow_count: usize,
    borrow_active: *mut u8,
    borrow_elements: *mut u32,
    active_borrow_count: u32,

    promotion_count: usize,
    promotion_owned: *mut u8,
    promotion_environment_slots: *mut u32,

    environment_count: usize,
    environment_refcounts: *mut u32,
    environment_pointer_bits: *mut u64,

    allocated: u8,
    constructing: u8,
    published: u8,
    drop_started: u8,
    destroyed: u8,
}

#[derive(Clone, Copy, Debug, Default)]
struct NativeObserverFaults {
    record_capacity: Option<usize>,
    force_failure_at: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NativeManagedVectorTraceKernelAudit {
    pub construction_component_stores: u32,
    pub borrow_component_loads: u32,
    pub release_component_loads: u32,
    pub retain_commands: u32,
    pub vector_release_commands: u32,
    pub promoted_release_commands: u32,
    pub function_ref_release_loads: u32,
    pub padding_accesses: u32,
    pub native_code_bytes: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeManagedVectorTraceReport {
    pub trace: ManagedVectorTierTrace,
    pub final_environment_refcounts: Box<[u32]>,
    pub callback_count: usize,
}

type NativeManagedVectorEntry =
    unsafe extern "C" fn(*mut NativeManagedVectorCallbackContext, *mut u8) -> i32;

/// A native trace kernel owns the JIT allocation and the exact semantic
/// program it was compiled to execute. It is intentionally `!Send + !Sync`.
pub struct NativeManagedVectorTraceKernel {
    module: Option<JITModule>,
    entry: NativeManagedVectorEntry,
    source: ManagedVectorLifecycleProgram,
    legalized: LegalizedManagedVectorProgram,
    layout: VectorElementLayout,
    target: SelectedTarget,
    ownership_plan: VectorElementOwnershipPlan,
    representations: RepresentationTable,
    contract: ManagedVectorLifecycleContract,
    clif: String,
    audit: NativeManagedVectorTraceKernelAudit,
    drop_glue: VectorElementDropGlueIdentity,
    _not_send_or_sync: PhantomData<Rc<()>>,
    _pinned_artifact: PhantomPinned,
}

impl NativeManagedVectorTraceKernel {
    pub fn run(&self) -> NativeJitResult<NativeManagedVectorTraceReport> {
        self.invoke(NativeObserverFaults::default())
    }

    pub fn clif(&self) -> &str {
        &self.clif
    }

    pub fn audit(&self) -> &NativeManagedVectorTraceKernelAudit {
        &self.audit
    }

    pub fn drop_glue_identity(&self) -> VectorElementDropGlueIdentity {
        self.drop_glue
    }

    fn invoke(
        &self,
        faults: NativeObserverFaults,
    ) -> NativeJitResult<NativeManagedVectorTraceReport> {
        let mut backing = NativeInvocationBacking::new(
            &self.source,
            &self.legalized,
            &self.layout,
            &self.target,
            faults,
        )?;
        let status = unsafe { (self.entry)(&mut backing.context, backing.payload) };
        if status != 0 {
            return Err(NativeJitError::ManagedVectorTraceObserver(format!(
                "native kernel returned status {status}"
            )));
        }
        backing.finish(
            &self.source,
            &self.contract,
            &self.layout,
            &self.ownership_plan,
            &self.representations,
        )
    }
}

impl Drop for NativeManagedVectorTraceKernel {
    fn drop(&mut self) {
        if let Some(module) = self.module.take() {
            unsafe { module.free_memory() };
        }
    }
}

#[allow(dead_code)] // Owned fields keep every raw callback pointer alive and stable.
struct NativeInvocationBacking {
    records: Box<[MaybeUninit<NativeTraceRecord>]>,
    allocation: AlignedNativeBuffer,
    allocation_proof: PublishedVectorAllocationProof,
    payload: *mut u8,
    source_owned: Box<[u8]>,
    vector_owned: Box<[u8]>,
    element_environment_slots: Box<[u32]>,
    element_function_bits: Box<[u64]>,
    borrow_active: Box<[u8]>,
    borrow_elements: Box<[u32]>,
    promotion_owned: Box<[u8]>,
    promotion_environment_slots: Box<[u32]>,
    environment_refcounts: Box<[u32]>,
    environment_pointer_bits: Box<[u64]>,
    context: NativeManagedVectorCallbackContext,
}

impl NativeInvocationBacking {
    fn new(
        source: &ManagedVectorLifecycleProgram,
        legalized: &LegalizedManagedVectorProgram,
        layout: &VectorElementLayout,
        target: &SelectedTarget,
        faults: NativeObserverFaults,
    ) -> NativeJitResult<Self> {
        let element_count = usize::try_from(source.element_count).map_err(|_| {
            NativeJitError::InvalidInvocation("element count exceeds host usize".into())
        })?;
        let borrow_count = max_borrow_count(source)?;
        let promotion_count = max_promotion_count(source)?;
        let environment_count = max_environment_count(source)?;
        let default_capacity = legalized
            .instructions
            .len()
            .checked_mul(2)
            .and_then(|value| value.checked_add(8))
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation("native trace capacity overflow".into())
            })?;
        let record_capacity = faults.record_capacity.unwrap_or(default_capacity);
        let mut records = std::iter::repeat_with(MaybeUninit::uninit)
            .take(record_capacity)
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let mut source_owned = vec![1; element_count].into_boxed_slice();
        let mut vector_owned = vec![0; element_count].into_boxed_slice();
        let mut element_environment_slots = vec![ABSENT_SLOT; element_count].into_boxed_slice();
        let mut element_function_bits = vec![0; element_count].into_boxed_slice();
        let mut borrow_active = vec![0; borrow_count].into_boxed_slice();
        let mut borrow_elements = vec![ABSENT_SLOT; borrow_count].into_boxed_slice();
        let mut promotion_owned = vec![0; promotion_count].into_boxed_slice();
        let mut promotion_environment_slots = vec![ABSENT_SLOT; promotion_count].into_boxed_slice();
        let mut environment_refcounts = vec![0_u32; environment_count].into_boxed_slice();
        let mut environment_pointer_bits = vec![0_u64; environment_count].into_boxed_slice();
        initialize_native_sources(
            source,
            &mut element_environment_slots,
            &mut element_function_bits,
            &mut environment_refcounts,
            &mut environment_pointer_bits,
        )?;
        let checked = checked_vector_allocation(element_count as u64, layout, target.layout())
            .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
        let mut allocation = AlignedNativeBuffer::new(
            checked.allocation_bytes,
            checked.allocation_alignment as u32,
        )?;
        let allocation_base = allocation.as_mut_ptr();
        let allocation_proof = PublishedVectorAllocationProof::new(
            allocation_base as usize as u64,
            element_count as u64,
            layout.size,
            layout.stride,
            layout.alignment,
            target,
            allocation.logical_size() as u64,
        )
        .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
        validate_native_trace_component_domains(&allocation_proof, layout, element_count)?;
        // SAFETY: the checked allocation planner and retained proof establish
        // that this offset lies inside the complete aligned allocation.
        let payload = unsafe { allocation_base.add(checked.payload_offset as usize) };
        let context = NativeManagedVectorCallbackContext {
            records: records.as_mut_ptr(),
            record_capacity,
            record_count: 0,
            flags: 0,
            callback_count: 0,
            force_failure_at: faults.force_failure_at.unwrap_or(usize::MAX),
            element_count,
            source_owned: source_owned.as_mut_ptr(),
            vector_owned: vector_owned.as_mut_ptr(),
            element_environment_slots: element_environment_slots.as_mut_ptr(),
            element_function_bits: element_function_bits.as_mut_ptr(),
            borrow_count,
            borrow_active: borrow_active.as_mut_ptr(),
            borrow_elements: borrow_elements.as_mut_ptr(),
            active_borrow_count: 0,
            promotion_count,
            promotion_owned: promotion_owned.as_mut_ptr(),
            promotion_environment_slots: promotion_environment_slots.as_mut_ptr(),
            environment_count,
            environment_refcounts: environment_refcounts.as_mut_ptr(),
            environment_pointer_bits: environment_pointer_bits.as_mut_ptr(),
            allocated: 0,
            constructing: 0,
            published: 0,
            drop_started: 0,
            destroyed: 0,
        };
        Ok(Self {
            records,
            allocation,
            allocation_proof,
            payload,
            source_owned,
            vector_owned,
            element_environment_slots,
            element_function_bits,
            borrow_active,
            borrow_elements,
            promotion_owned,
            promotion_environment_slots,
            environment_refcounts,
            environment_pointer_bits,
            context,
        })
    }

    fn finish(
        &self,
        source: &ManagedVectorLifecycleProgram,
        contract: &ManagedVectorLifecycleContract,
        layout: &VectorElementLayout,
        plan: &VectorElementOwnershipPlan,
        representations: &RepresentationTable,
    ) -> NativeJitResult<NativeManagedVectorTraceReport> {
        if self.context.flags != 0 {
            return Err(NativeJitError::ManagedVectorTraceObserver(format!(
                "observer flags 0x{:x} after {} callbacks",
                self.context.flags, self.context.callback_count
            )));
        }
        if self.context.record_count > self.records.len() {
            return Err(NativeJitError::ManagedVectorTraceObserver(
                "observer record count exceeds fixed sink".into(),
            ));
        }
        self.validate_final_state(contract)?;
        let records = (0..self.context.record_count)
            .map(|index| unsafe { self.records[index].assume_init_read() })
            .collect::<Vec<_>>();
        let trace = decode_native_records(source, contract, plan, &records)?;
        verify_managed_vector_ownership_trace(contract, &trace.semantic)
            .map_err(|error| NativeJitError::ManagedVectorTraceObserver(error.to_string()))?;
        validate_managed_vector_physical_accesses(
            &trace.physical_accesses,
            layout,
            representations,
        )
        .map_err(|error| NativeJitError::ManagedVectorTraceObserver(error.to_string()))?;
        Ok(NativeManagedVectorTraceReport {
            trace,
            final_environment_refcounts: self.environment_refcounts.clone(),
            callback_count: self.context.callback_count,
        })
    }

    fn validate_final_state(
        &self,
        contract: &ManagedVectorLifecycleContract,
    ) -> NativeJitResult<()> {
        if self.context.destroyed == 0
            || self.context.allocated != 0
            || self.context.active_borrow_count != 0
            || self.vector_owned.iter().any(|owned| *owned != 0)
            || self.promotion_owned.iter().any(|owned| *owned != 0)
        {
            return Err(NativeJitError::ManagedVectorTraceObserver(
                "native lifecycle did not end in one fully destroyed ownership state".into(),
            ));
        }
        for (ordinal, owned) in self.source_owned.iter().copied().enumerate() {
            let ordinal = u32::try_from(ordinal).map_err(|_| {
                NativeJitError::ManagedVectorTraceObserver(
                    "native source ordinal exceeds canonical u32".into(),
                )
            })?;
            let expected = contract
                .expected_surviving_sources
                .contains(&LogicalOwnershipIdentity::SourceElement(ordinal));
            if (owned != 0) != expected {
                return Err(NativeJitError::ManagedVectorTraceObserver(
                    "native source ownership does not match the lifecycle contract".into(),
                ));
            }
        }
        if self.environment_refcounts.iter().any(|count| *count != 0) {
            return Err(NativeJitError::ManagedVectorTraceObserver(
                "materialized native environment RC balance is nonzero".into(),
            ));
        }
        Ok(())
    }
}

fn validate_native_trace_component_domains(
    proof: &PublishedVectorAllocationProof,
    layout: &VectorElementLayout,
    element_count: usize,
) -> NativeJitResult<()> {
    if element_count == 0 {
        return Ok(());
    }
    let last = u64::try_from(element_count - 1).map_err(|_| {
        NativeJitError::InvalidInvocation(
            "native lifecycle length is not representable by its allocation proof".into(),
        )
    })?;
    for index in [0, last] {
        for component in layout.components.iter() {
            let width = match component.ty {
                LirType::FunctionRef | LirType::EnvironmentRef => 8,
                _ => {
                    return Err(NativeJitError::UnsupportedValueShape(
                        "native lifecycle component lacks one exact supported width".into(),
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

fn max_borrow_count(source: &ManagedVectorLifecycleProgram) -> NativeJitResult<usize> {
    let maximum = source
        .operations
        .iter()
        .filter_map(|operation| {
            match operation {
            crate::compiler::managed_vector_trace::ManagedVectorLifecycleOperation::StartBorrow {
                borrow,
                ..
            } => Some(borrow.0),
            _ => None,
        }
        })
        .max();
    maximum.map_or(Ok(0), |value| {
        usize::try_from(value)
            .ok()
            .and_then(|value| value.checked_add(1))
            .ok_or_else(|| NativeJitError::InvalidInvocation("borrow count overflow".into()))
    })
}

fn max_promotion_count(source: &ManagedVectorLifecycleProgram) -> NativeJitResult<usize> {
    use crate::compiler::managed_vector_trace::ManagedVectorLifecycleOperation as Op;
    let maximum = source
        .operations
        .iter()
        .filter_map(|operation| match operation {
            Op::PromoteBorrow { promotion, .. }
            | Op::UsePromoted { promotion }
            | Op::ReleasePromoted { promotion, .. } => Some(promotion.0),
            _ => None,
        })
        .max();
    maximum.map_or(Ok(0), |value| {
        usize::try_from(value)
            .ok()
            .and_then(|value| value.checked_add(1))
            .ok_or_else(|| NativeJitError::InvalidInvocation("promotion count overflow".into()))
    })
}

fn max_environment_count(source: &ManagedVectorLifecycleProgram) -> NativeJitResult<usize> {
    use crate::compiler::managed_vector_trace::ManagedVectorLifecycleOperation as Op;
    let maximum = source
        .operations
        .iter()
        .filter_map(|operation| match operation {
            Op::CommitElement {
                environment_slot, ..
            }
            | Op::PromoteBorrow {
                environment_slot, ..
            }
            | Op::ReleaseVectorElement {
                environment_slot, ..
            }
            | Op::ReleasePromoted {
                environment_slot, ..
            }
            | Op::ReleasePrefixElement {
                environment_slot, ..
            } => Some(*environment_slot),
            _ => None,
        })
        .max();
    maximum.map_or(Ok(0), |value| {
        usize::try_from(value)
            .ok()
            .and_then(|value| value.checked_add(1))
            .ok_or_else(|| NativeJitError::InvalidInvocation("environment count overflow".into()))
    })
}

fn initialize_native_sources(
    source: &ManagedVectorLifecycleProgram,
    element_environment_slots: &mut [u32],
    element_function_bits: &mut [u64],
    environment_refcounts: &mut [u32],
    environment_pointer_bits: &mut [u64],
) -> NativeJitResult<()> {
    use crate::compiler::managed_vector_trace::ManagedVectorLifecycleOperation as Op;
    for operation in source.operations.iter() {
        let Op::CommitElement {
            element_index,
            environment_slot,
            function_ref_bits,
            environment_pointer_bits: pointer_bits,
        } = operation
        else {
            continue;
        };
        let element = usize::try_from(*element_index).map_err(|_| {
            NativeJitError::InvalidInvocation("element index exceeds host usize".into())
        })?;
        let environment = usize::try_from(*environment_slot).map_err(|_| {
            NativeJitError::InvalidInvocation("environment index exceeds host usize".into())
        })?;
        let slot = element_environment_slots.get_mut(element).ok_or_else(|| {
            NativeJitError::InvalidInvocation("element source index is out of bounds".into())
        })?;
        if *slot != ABSENT_SLOT {
            return Err(NativeJitError::InvalidInvocation(
                "element source was initialized more than once".into(),
            ));
        }
        *slot = *environment_slot;
        element_function_bits[element] = *function_ref_bits;
        let refcount = environment_refcounts.get_mut(environment).ok_or_else(|| {
            NativeJitError::InvalidInvocation("environment source index is out of bounds".into())
        })?;
        *refcount = refcount.checked_add(1).ok_or_else(|| {
            NativeJitError::InvalidInvocation("environment source refcount overflow".into())
        })?;
        let stored_bits = &mut environment_pointer_bits[environment];
        if *stored_bits != 0 && *stored_bits != *pointer_bits {
            return Err(NativeJitError::InvalidInvocation(
                "one environment slot was assigned unequal pointer diagnostics".into(),
            ));
        }
        *stored_bits = *pointer_bits;
    }
    Ok(())
}

unsafe fn native_context<'a>(
    context: *mut NativeManagedVectorCallbackContext,
) -> Option<&'a mut NativeManagedVectorCallbackContext> {
    if context.is_null() {
        None
    } else {
        Some(unsafe { &mut *context })
    }
}

unsafe fn read_u8_slot(pointer: *mut u8, length: usize, index: usize) -> Option<u8> {
    if pointer.is_null() || index >= length {
        None
    } else {
        Some(unsafe { pointer.add(index).read() })
    }
}

unsafe fn write_u8_slot(pointer: *mut u8, length: usize, index: usize, value: u8) -> bool {
    if pointer.is_null() || index >= length {
        false
    } else {
        unsafe { pointer.add(index).write(value) };
        true
    }
}

unsafe fn read_u32_slot(pointer: *mut u32, length: usize, index: usize) -> Option<u32> {
    if pointer.is_null() || index >= length {
        None
    } else {
        Some(unsafe { pointer.add(index).read() })
    }
}

unsafe fn write_u32_slot(pointer: *mut u32, length: usize, index: usize, value: u32) -> bool {
    if pointer.is_null() || index >= length {
        false
    } else {
        unsafe { pointer.add(index).write(value) };
        true
    }
}

unsafe fn read_u64_slot(pointer: *mut u64, length: usize, index: usize) -> Option<u64> {
    if pointer.is_null() || index >= length {
        None
    } else {
        Some(unsafe { pointer.add(index).read() })
    }
}

unsafe fn any_owned_slot(pointer: *mut u8, length: usize) -> Option<bool> {
    if pointer.is_null() && length != 0 {
        return None;
    }
    let mut index = 0_usize;
    while index < length {
        if unsafe { pointer.add(index).read() } != 0 {
            return Some(true);
        }
        index = index.wrapping_add(1);
    }
    Some(false)
}

unsafe fn push_native_record(
    context: &mut NativeManagedVectorCallbackContext,
    channel: u32,
    kind: u32,
    args: [u64; 8],
) {
    if context.records.is_null() || context.record_count >= context.record_capacity {
        context.flags |= FLAG_SINK_OVERFLOW;
        return;
    }
    let record = NativeTraceRecord {
        channel,
        kind,
        args,
    };
    unsafe {
        context
            .records
            .add(context.record_count)
            .write(MaybeUninit::new(record));
    }
    context.record_count = context.record_count.wrapping_add(1);
}

unsafe fn set_state_violation(context: &mut NativeManagedVectorCallbackContext) {
    context.flags |= FLAG_STATE_VIOLATION;
}

unsafe fn release_environment(
    context: &mut NativeManagedVectorCallbackContext,
    environment: usize,
) {
    let Some(current) = (unsafe {
        read_u32_slot(
            context.environment_refcounts,
            context.environment_count,
            environment,
        )
    }) else {
        context.flags |= FLAG_STATE_VIOLATION;
        return;
    };
    if current == 0 {
        context.flags |= FLAG_RC_UNDERFLOW;
        return;
    }
    if unsafe {
        !write_u32_slot(
            context.environment_refcounts,
            context.environment_count,
            environment,
            current - 1,
        )
    } {
        context.flags |= FLAG_STATE_VIOLATION;
    }
}

/// Implements `impl:COLL-VECTOR-NATIVE-OWNERSHIP-TRACE-OBSERVER`.
/// Validates `impl:COLL-VECTOR-NATIVE-OWNERSHIP-TRACE-OBSERVER-VALIDATOR`.
///
/// This callback is mechanically panic-free: it performs only checked raw
/// fixed-buffer access and wrapping counter updates. A trace failure is latched
/// and inspected after native execution, so observation cannot interrupt the
/// lifecycle being observed.
unsafe extern "C" fn native_managed_vector_trace_callback(
    raw_context: *mut NativeManagedVectorCallbackContext,
    command: usize,
    a0: usize,
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: usize,
    a6: usize,
    a7: usize,
) -> i32 {
    let Some(context) = (unsafe { native_context(raw_context) }) else {
        return 1;
    };
    let callback_ordinal = context.callback_count;
    context.callback_count = context.callback_count.wrapping_add(1);
    if callback_ordinal == context.force_failure_at {
        context.flags |= FLAG_FORCED_OBSERVER_FAILURE;
    }
    let args = [
        a0 as u64, a1 as u64, a2 as u64, a3 as u64, a4 as u64, a5 as u64, a6 as u64, a7 as u64,
    ];
    match command {
        CMD_ALLOCATE => {
            if context.allocated != 0 {
                unsafe { set_state_violation(context) };
            } else {
                context.allocated = 1;
                unsafe {
                    push_native_record(context, CHANNEL_SEMANTIC, SEM_ALLOCATION_CREATED, args)
                };
            }
        }
        CMD_START_CONSTRUCTION => {
            if context.allocated == 0 || context.constructing != 0 {
                unsafe { set_state_violation(context) };
            } else {
                context.constructing = 1;
                unsafe {
                    push_native_record(context, CHANNEL_SEMANTIC, SEM_CONSTRUCTION_STARTED, args)
                };
            }
        }
        CMD_COMMIT_ELEMENT => {
            let element = a0;
            let source =
                unsafe { read_u8_slot(context.source_owned, context.element_count, element) };
            let destination =
                unsafe { read_u8_slot(context.vector_owned, context.element_count, element) };
            if context.constructing == 0 || source != Some(1) || destination != Some(0) {
                unsafe { set_state_violation(context) };
            } else if unsafe {
                !write_u8_slot(context.source_owned, context.element_count, element, 0)
                    || !write_u8_slot(context.vector_owned, context.element_count, element, 1)
            } {
                unsafe { set_state_violation(context) };
            } else {
                unsafe {
                    push_native_record(context, CHANNEL_SEMANTIC, SEM_ELEMENT_COMMITTED, args)
                };
            }
        }
        CMD_PUBLISH_VECTOR => {
            if context.constructing == 0 || context.published != 0 {
                unsafe { set_state_violation(context) };
            } else {
                context.constructing = 0;
                context.published = 1;
                unsafe {
                    push_native_record(context, CHANNEL_SEMANTIC, SEM_VECTOR_PUBLISHED, args)
                };
            }
        }
        CMD_START_BORROW => {
            let element = a0;
            let borrow = a1;
            if context.published == 0
                || unsafe { read_u8_slot(context.vector_owned, context.element_count, element) }
                    != Some(1)
                || unsafe { read_u8_slot(context.borrow_active, context.borrow_count, borrow) }
                    != Some(0)
                || unsafe { !write_u8_slot(context.borrow_active, context.borrow_count, borrow, 1) }
                || unsafe {
                    !write_u32_slot(
                        context.borrow_elements,
                        context.borrow_count,
                        borrow,
                        a0 as u32,
                    )
                }
            {
                unsafe { set_state_violation(context) };
            } else {
                context.active_borrow_count = context.active_borrow_count.wrapping_add(1);
                unsafe { push_native_record(context, CHANNEL_SEMANTIC, SEM_BORROW_STARTED, args) };
            }
        }
        CMD_USE_BORROW => {
            if unsafe { read_u8_slot(context.borrow_active, context.borrow_count, a0) } != Some(1) {
                unsafe { set_state_violation(context) };
            }
        }
        CMD_RETAIN_ENVIRONMENT => {
            let element = a0;
            let borrow = a1;
            let promotion = a2;
            let environment = a3;
            let current = unsafe {
                read_u32_slot(
                    context.environment_refcounts,
                    context.environment_count,
                    environment,
                )
            };
            let next = match current {
                Some(value) if value != u32::MAX => Some(value.wrapping_add(1)),
                _ => None,
            };
            if unsafe { read_u8_slot(context.vector_owned, context.element_count, element) }
                != Some(1)
                || unsafe { read_u8_slot(context.borrow_active, context.borrow_count, borrow) }
                    != Some(1)
                || unsafe { read_u32_slot(context.borrow_elements, context.borrow_count, borrow) }
                    != u32::try_from(element).ok()
                || unsafe {
                    read_u32_slot(
                        context.element_environment_slots,
                        context.element_count,
                        element,
                    )
                } != u32::try_from(environment).ok()
                || unsafe {
                    read_u8_slot(context.promotion_owned, context.promotion_count, promotion)
                } != Some(0)
                || next.is_none()
                || unsafe {
                    !write_u32_slot(
                        context.environment_refcounts,
                        context.environment_count,
                        environment,
                        match next {
                            Some(value) => value,
                            None => 0,
                        },
                    ) || !write_u32_slot(
                        context.promotion_environment_slots,
                        context.promotion_count,
                        promotion,
                        environment as u32,
                    )
                }
            {
                unsafe { set_state_violation(context) };
            } else {
                unsafe {
                    push_native_record(context, CHANNEL_SEMANTIC, SEM_ENVIRONMENT_RETAINED, args)
                };
            }
        }
        CMD_PUBLISH_PROMOTION => {
            let promotion = a0;
            if unsafe {
                read_u32_slot(
                    context.promotion_environment_slots,
                    context.promotion_count,
                    promotion,
                )
            } == Some(ABSENT_SLOT)
                || unsafe {
                    read_u8_slot(context.promotion_owned, context.promotion_count, promotion)
                } != Some(0)
                || unsafe {
                    !write_u8_slot(
                        context.promotion_owned,
                        context.promotion_count,
                        promotion,
                        1,
                    )
                }
            {
                unsafe { set_state_violation(context) };
            } else {
                unsafe {
                    push_native_record(context, CHANNEL_SEMANTIC, SEM_PROMOTION_PUBLISHED, args)
                };
            }
        }
        CMD_END_BORROW => {
            let borrow = a0;
            if unsafe { read_u8_slot(context.borrow_active, context.borrow_count, borrow) }
                != Some(1)
                || context.active_borrow_count == 0
                || unsafe { !write_u8_slot(context.borrow_active, context.borrow_count, borrow, 0) }
            {
                unsafe { set_state_violation(context) };
            } else {
                context.active_borrow_count -= 1;
                unsafe { push_native_record(context, CHANNEL_SEMANTIC, SEM_BORROW_ENDED, args) };
            }
        }
        CMD_TRY_PUBLISHED_DROP => {
            if context.published == 0 || context.drop_started != 0 {
                unsafe { set_state_violation(context) };
            } else if context.active_borrow_count != 0 {
                unsafe {
                    push_native_record(
                        context,
                        CHANNEL_DIAGNOSTIC,
                        DIAG_DROP_REJECTED_LIVE_BORROW,
                        [context.active_borrow_count as u64, 0, 0, 0, 0, 0, 0, 0],
                    )
                };
            } else {
                context.drop_started = 1;
                unsafe { push_native_record(context, CHANNEL_SEMANTIC, SEM_DROP_STARTED, args) };
            }
        }
        CMD_RELEASE_VECTOR_ELEMENT | CMD_RELEASE_PREFIX_ELEMENT => {
            let element = a0;
            let environment = a1;
            if context.drop_started == 0
                || unsafe { read_u8_slot(context.vector_owned, context.element_count, element) }
                    != Some(1)
                || unsafe {
                    read_u32_slot(
                        context.element_environment_slots,
                        context.element_count,
                        element,
                    )
                } != u32::try_from(environment).ok()
                || unsafe {
                    !write_u8_slot(context.vector_owned, context.element_count, element, 0)
                }
            {
                unsafe { set_state_violation(context) };
            } else {
                unsafe { release_environment(context, environment) };
                let kind = if command == CMD_RELEASE_VECTOR_ELEMENT {
                    SEM_ELEMENT_RELEASED
                } else {
                    SEM_PREFIX_ELEMENT_RELEASED
                };
                unsafe { push_native_record(context, CHANNEL_SEMANTIC, kind, args) };
            }
        }
        CMD_FREE_PUBLISHED_VECTOR => {
            if context.drop_started == 0
                || context.allocated == 0
                || context.published == 0
                || unsafe { any_owned_slot(context.vector_owned, context.element_count) }
                    != Some(false)
            {
                unsafe { set_state_violation(context) };
            } else {
                context.allocated = 0;
                unsafe {
                    push_native_record(context, CHANNEL_SEMANTIC, SEM_ALLOCATION_FREED, args)
                };
            }
        }
        CMD_DESTROY_VECTOR => {
            if context.allocated != 0
                || context.destroyed != 0
                || context.published == 0
                || context.drop_started == 0
            {
                unsafe { set_state_violation(context) };
            } else {
                context.destroyed = 1;
                unsafe {
                    push_native_record(context, CHANNEL_SEMANTIC, SEM_VECTOR_DESTROYED, args)
                };
            }
        }
        CMD_USE_PROMOTED => {
            if unsafe { read_u8_slot(context.promotion_owned, context.promotion_count, a0) }
                != Some(1)
            {
                unsafe { set_state_violation(context) };
            }
        }
        CMD_RELEASE_PROMOTED => {
            let promotion = a0;
            let environment = a1;
            if unsafe { read_u8_slot(context.promotion_owned, context.promotion_count, promotion) }
                != Some(1)
                || unsafe {
                    read_u32_slot(
                        context.promotion_environment_slots,
                        context.promotion_count,
                        promotion,
                    )
                } != u32::try_from(environment).ok()
                || unsafe {
                    !write_u8_slot(
                        context.promotion_owned,
                        context.promotion_count,
                        promotion,
                        0,
                    )
                }
            {
                unsafe { set_state_violation(context) };
            } else {
                unsafe { release_environment(context, environment) };
                unsafe {
                    push_native_record(context, CHANNEL_SEMANTIC, SEM_PROMOTED_RELEASED, args)
                };
            }
        }
        CMD_REJECT_PREPARATION => unsafe {
            push_native_record(context, CHANNEL_DIAGNOSTIC, DIAG_PREPARATION_REJECTED, args)
        },
        CMD_START_PREFIX_CLEANUP => {
            if context.published != 0 || context.constructing == 0 {
                unsafe { set_state_violation(context) };
            } else {
                context.drop_started = 1;
                unsafe {
                    push_native_record(context, CHANNEL_SEMANTIC, SEM_PREFIX_CLEANUP_STARTED, args)
                };
            }
        }
        CMD_FREE_CONSTRUCTION => {
            if context.drop_started == 0
                || context.allocated == 0
                || unsafe { any_owned_slot(context.vector_owned, context.element_count) }
                    != Some(false)
            {
                unsafe { set_state_violation(context) };
            } else {
                context.allocated = 0;
                context.constructing = 0;
                context.destroyed = 1;
                unsafe {
                    push_native_record(context, CHANNEL_SEMANTIC, SEM_CONSTRUCTION_FREED, args)
                };
            }
        }
        CMD_PHYSICAL_ACCESS => {
            let element = a1;
            let scalar_bits = a7 as u64;
            let type_tag = a3;
            if type_tag == 2 {
                let environment = unsafe {
                    read_u32_slot(
                        context.element_environment_slots,
                        context.element_count,
                        element,
                    )
                };
                let pointer_bits = environment.and_then(|slot| unsafe {
                    read_u64_slot(
                        context.environment_pointer_bits,
                        context.environment_count,
                        slot as usize,
                    )
                });
                if pointer_bits != Some(scalar_bits) {
                    context.flags |= FLAG_POINTER_MISMATCH;
                }
            } else if type_tag == 1
                && unsafe {
                    read_u64_slot(
                        context.element_function_bits,
                        context.element_count,
                        element,
                    )
                } != Some(scalar_bits)
            {
                context.flags |= FLAG_POINTER_MISMATCH;
            }
            unsafe { push_native_record(context, CHANNEL_PHYSICAL, a0 as u32, args) };
        }
        _ => unsafe { set_state_violation(context) },
    }
    0
}

/// Implements `impl:COLL-VECTOR-NATIVE-LIFECYCLE-KERNEL`.
/// Validates `impl:COLL-VECTOR-NATIVE-LIFECYCLE-KERNEL-VALIDATOR`.
///
/// Compiles one scenario-specific native lifecycle artifact. The artifact binds
/// the classifier layout, ownership/drop plan, and semantic source program.
pub fn compile_managed_vector_trace_kernel(
    target_layout: &SelectedTarget,
    source: &ManagedVectorLifecycleProgram,
    legalized: &LegalizedManagedVectorProgram,
    layout: &VectorElementLayout,
    ownership_plan: &VectorElementOwnershipPlan,
    representations: &RepresentationTable,
) -> NativeJitResult<NativeManagedVectorTraceKernel> {
    if target_layout.layout().pointer_size != 8 {
        return Err(NativeJitError::UnsupportedValueShape(
            "the V2.3E native callable crucible currently requires a 64-bit host".into(),
        ));
    }
    if source.scenario != legalized.scenario
        || source.vector != legalized.vector
        || source.element_count != legalized.element_count
        || ownership_plan.element_layout_fingerprint != layout.stable_fingerprint
    {
        return Err(NativeJitError::InvalidInvocation(
            "native lifecycle source, legalization, layout, and ownership plan disagree".into(),
        ));
    }
    let contract = ManagedVectorLifecycleContract::for_program(source, ownership_plan)
        .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
    let (function_component, environment_component) =
        callable_trace_components(layout, ownership_plan, representations)
            .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
    if function_component.path.len() != 1 || environment_component.path.len() != 1 {
        return Err(NativeJitError::UnsupportedValueShape(
            "the V2.3E native trace protocol requires one-segment callable component paths".into(),
        ));
    }
    validate_legalized_native_program(legalized, layout, representations)?;

    let isa = target::host_isa(target_layout)?.into_isa();
    let mut jit_builder = JITBuilder::with_isa(isa, default_libcall_names());
    jit_builder.symbol(
        "loom_managed_vector_trace_callback",
        native_managed_vector_trace_callback as *const u8,
    );
    let mut module = JITModule::new(jit_builder);
    let pointer = module.target_config().pointer_type();

    let mut callback_signature = module.make_signature();
    for _ in 0..10 {
        callback_signature.params.push(AbiParam::new(pointer));
    }
    callback_signature.returns.push(AbiParam::new(types::I32));
    let callback = module.declare_function(
        "loom_managed_vector_trace_callback",
        Linkage::Import,
        &callback_signature,
    )?;

    let mut context = module.make_context();
    context.func.name = UserFuncName::user(23, scenario_discriminant(source.scenario));
    context.func.signature.params.push(AbiParam::new(pointer));
    context.func.signature.params.push(AbiParam::new(pointer));
    context
        .func
        .signature
        .returns
        .push(AbiParam::new(types::I32));
    let entry_id = module.declare_function(
        "loom_managed_vector_trace_lifecycle",
        Linkage::Local,
        &context.func.signature,
    )?;

    let audit = emit_native_lifecycle(
        &mut context.func,
        &mut module,
        callback,
        legalized,
        layout,
        pointer,
    )?;
    let clif = context.func.display().to_string();
    module.define_function(entry_id, &mut context)?;
    let native_code_bytes = context
        .compiled_code()
        .map(|code| code.code_buffer().len())
        .unwrap_or(0);
    module
        .finalize_definitions()
        .map_err(|error| NativeJitError::Cranelift(error.to_string()))?;
    let entry: NativeManagedVectorEntry =
        unsafe { std::mem::transmute(module.get_finalized_function(entry_id)) };
    Ok(NativeManagedVectorTraceKernel {
        module: Some(module),
        entry,
        source: source.clone(),
        legalized: legalized.clone(),
        layout: layout.clone(),
        target: target_layout.clone(),
        ownership_plan: ownership_plan.clone(),
        representations: representations.clone(),
        contract,
        clif,
        audit: NativeManagedVectorTraceKernelAudit {
            native_code_bytes,
            ..audit
        },
        drop_glue: ownership_plan.drop_glue,
        _not_send_or_sync: PhantomData,
        _pinned_artifact: PhantomPinned,
    })
}

fn scenario_discriminant(
    scenario: crate::compiler::managed_vector_trace::ManagedVectorLifecycleScenario,
) -> u32 {
    use crate::compiler::managed_vector_trace::ManagedVectorLifecycleScenario as Scenario;
    match scenario {
        Scenario::PrincipalFullLifecycle => 0,
        Scenario::MultiplePromotion => 1,
        Scenario::EqualNativePointerBits => 2,
        Scenario::ConstructionFailureAfterElementZero => 3,
        Scenario::BorrowFirewall => 4,
        Scenario::EmptyVector => 5,
    }
}

/// Validates `impl:COLL-VECTOR-NATIVE-PHYSICAL-ACCESS-VALIDATOR`.
fn validate_legalized_native_program(
    legalized: &LegalizedManagedVectorProgram,
    layout: &VectorElementLayout,
    representations: &RepresentationTable,
) -> NativeJitResult<()> {
    let accesses = legalized
        .instructions
        .iter()
        .filter_map(|instruction| match instruction {
            ManagedVectorLegalInstruction::StoreComponent { access, .. }
            | ManagedVectorLegalInstruction::LoadBorrowComponent { access }
            | ManagedVectorLegalInstruction::LoadReleaseComponent { access, .. } => {
                Some(access.clone())
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    validate_managed_vector_physical_accesses(&accesses, layout, representations)
        .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))
}

/// Implements `impl:COLL-VECTOR-NATIVE-PHYSICAL-ACCESS`.
fn emit_native_lifecycle(
    function: &mut cranelift_codegen::ir::Function,
    module: &mut JITModule,
    callback: cranelift_module::FuncId,
    legalized: &LegalizedManagedVectorProgram,
    layout: &VectorElementLayout,
    pointer: cranelift_codegen::ir::Type,
) -> NativeJitResult<NativeManagedVectorTraceKernelAudit> {
    let mut builder_context = FunctionBuilderContext::new();
    let mut builder = FunctionBuilder::new(function, &mut builder_context);
    let entry = builder.create_block();
    builder.append_block_params_for_function_params(entry);
    builder.switch_to_block(entry);
    let context_value = builder.block_params(entry)[0];
    let payload = builder.block_params(entry)[1];
    let callback_ref = module.declare_func_in_func(callback, builder.func);
    let zero = builder.ins().iconst(pointer, 0);
    let mut audit = NativeManagedVectorTraceKernelAudit::default();

    for instruction in legalized.instructions.iter() {
        use ManagedVectorLegalInstruction as Inst;
        match instruction {
            Inst::StoreComponent {
                access,
                scalar_bits,
            } => {
                let address = native_element_address(
                    &mut builder,
                    payload,
                    layout.stride,
                    access.element_index,
                    access.physical_offset,
                )?;
                let value = builder.ins().iconst(pointer, *scalar_bits as i64);
                builder
                    .ins()
                    .store(MemFlagsData::trusted(), value, address, 0);
                emit_observer_call(
                    &mut builder,
                    callback_ref,
                    context_value,
                    CMD_PHYSICAL_ACCESS,
                    physical_args(access, *scalar_bits),
                    pointer,
                    zero,
                );
                audit.construction_component_stores =
                    audit.construction_component_stores.saturating_add(1);
            }
            Inst::LoadBorrowComponent { access } => {
                let loaded =
                    emit_native_load(&mut builder, payload, layout.stride, access, pointer)?;
                emit_observer_call_values(
                    &mut builder,
                    callback_ref,
                    context_value,
                    CMD_PHYSICAL_ACCESS,
                    physical_args_without_scalar(access),
                    loaded,
                    pointer,
                    zero,
                );
                audit.borrow_component_loads = audit.borrow_component_loads.saturating_add(1);
            }
            Inst::LoadReleaseComponent { access, .. } => {
                let loaded =
                    emit_native_load(&mut builder, payload, layout.stride, access, pointer)?;
                emit_observer_call_values(
                    &mut builder,
                    callback_ref,
                    context_value,
                    CMD_PHYSICAL_ACCESS,
                    physical_args_without_scalar(access),
                    loaded,
                    pointer,
                    zero,
                );
                audit.release_component_loads = audit.release_component_loads.saturating_add(1);
                if access.machine_type == LirType::FunctionRef {
                    audit.function_ref_release_loads =
                        audit.function_ref_release_loads.saturating_add(1);
                }
            }
            Inst::AllocateVector => emit_simple_command(
                &mut builder,
                callback_ref,
                context_value,
                CMD_ALLOCATE,
                [0; 8],
                pointer,
                zero,
            ),
            Inst::StartConstruction => emit_simple_command(
                &mut builder,
                callback_ref,
                context_value,
                CMD_START_CONSTRUCTION,
                [0; 8],
                pointer,
                zero,
            ),
            Inst::CommitElement { element_index } => emit_simple_command(
                &mut builder,
                callback_ref,
                context_value,
                CMD_COMMIT_ELEMENT,
                [u64::from(*element_index), 0, 0, 0, 0, 0, 0, 0],
                pointer,
                zero,
            ),
            Inst::PublishVector => emit_simple_command(
                &mut builder,
                callback_ref,
                context_value,
                CMD_PUBLISH_VECTOR,
                [0; 8],
                pointer,
                zero,
            ),
            Inst::StartBorrow {
                element_index,
                borrow,
            } => emit_simple_command(
                &mut builder,
                callback_ref,
                context_value,
                CMD_START_BORROW,
                [
                    u64::from(*element_index),
                    u64::from(borrow.0),
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                ],
                pointer,
                zero,
            ),
            Inst::UseBorrow { borrow } => emit_simple_command(
                &mut builder,
                callback_ref,
                context_value,
                CMD_USE_BORROW,
                [u64::from(borrow.0), 0, 0, 0, 0, 0, 0, 0],
                pointer,
                zero,
            ),
            Inst::RetainEnvironment {
                element_index,
                borrow,
                promotion,
                environment_slot,
            } => {
                emit_simple_command(
                    &mut builder,
                    callback_ref,
                    context_value,
                    CMD_RETAIN_ENVIRONMENT,
                    [
                        u64::from(*element_index),
                        u64::from(borrow.0),
                        u64::from(promotion.0),
                        u64::from(*environment_slot),
                        0,
                        0,
                        0,
                        0,
                    ],
                    pointer,
                    zero,
                );
                audit.retain_commands = audit.retain_commands.saturating_add(1);
            }
            Inst::PublishPromotion { promotion } => emit_simple_command(
                &mut builder,
                callback_ref,
                context_value,
                CMD_PUBLISH_PROMOTION,
                [u64::from(promotion.0), 0, 0, 0, 0, 0, 0, 0],
                pointer,
                zero,
            ),
            Inst::EndBorrow { borrow } => emit_simple_command(
                &mut builder,
                callback_ref,
                context_value,
                CMD_END_BORROW,
                [u64::from(borrow.0), 0, 0, 0, 0, 0, 0, 0],
                pointer,
                zero,
            ),
            Inst::TryPublishedDrop => emit_simple_command(
                &mut builder,
                callback_ref,
                context_value,
                CMD_TRY_PUBLISHED_DROP,
                [0; 8],
                pointer,
                zero,
            ),
            Inst::ReleaseVectorElement { element_index } => {
                let environment = environment_for_element(&legalized.instructions, *element_index)?;
                emit_simple_command(
                    &mut builder,
                    callback_ref,
                    context_value,
                    CMD_RELEASE_VECTOR_ELEMENT,
                    [
                        u64::from(*element_index),
                        u64::from(environment),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    ],
                    pointer,
                    zero,
                );
                audit.vector_release_commands = audit.vector_release_commands.saturating_add(1);
            }
            Inst::FreePublishedVector => emit_simple_command(
                &mut builder,
                callback_ref,
                context_value,
                CMD_FREE_PUBLISHED_VECTOR,
                [0; 8],
                pointer,
                zero,
            ),
            Inst::DestroyVector => emit_simple_command(
                &mut builder,
                callback_ref,
                context_value,
                CMD_DESTROY_VECTOR,
                [0; 8],
                pointer,
                zero,
            ),
            Inst::UsePromoted { promotion } => emit_simple_command(
                &mut builder,
                callback_ref,
                context_value,
                CMD_USE_PROMOTED,
                [u64::from(promotion.0), 0, 0, 0, 0, 0, 0, 0],
                pointer,
                zero,
            ),
            Inst::ReleasePromoted {
                promotion,
                environment_slot,
            } => {
                emit_simple_command(
                    &mut builder,
                    callback_ref,
                    context_value,
                    CMD_RELEASE_PROMOTED,
                    [
                        u64::from(promotion.0),
                        u64::from(*environment_slot),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    ],
                    pointer,
                    zero,
                );
                audit.promoted_release_commands = audit.promoted_release_commands.saturating_add(1);
            }
            Inst::RejectElementPreparation { element_index } => emit_simple_command(
                &mut builder,
                callback_ref,
                context_value,
                CMD_REJECT_PREPARATION,
                [u64::from(*element_index), 0, 0, 0, 0, 0, 0, 0],
                pointer,
                zero,
            ),
            Inst::StartPrefixCleanup { initialized_prefix } => emit_simple_command(
                &mut builder,
                callback_ref,
                context_value,
                CMD_START_PREFIX_CLEANUP,
                [u64::from(*initialized_prefix), 0, 0, 0, 0, 0, 0, 0],
                pointer,
                zero,
            ),
            Inst::ReleasePrefixElement { element_index } => {
                let environment = environment_for_element(&legalized.instructions, *element_index)?;
                emit_simple_command(
                    &mut builder,
                    callback_ref,
                    context_value,
                    CMD_RELEASE_PREFIX_ELEMENT,
                    [
                        u64::from(*element_index),
                        u64::from(environment),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    ],
                    pointer,
                    zero,
                );
                audit.vector_release_commands = audit.vector_release_commands.saturating_add(1);
            }
            Inst::FreeConstructionAllocation => emit_simple_command(
                &mut builder,
                callback_ref,
                context_value,
                CMD_FREE_CONSTRUCTION,
                [0; 8],
                pointer,
                zero,
            ),
        }
    }
    let status = builder.ins().iconst(types::I32, 0);
    builder.ins().return_(&[status]);
    builder.seal_block(entry);
    builder.finalize();
    Ok(audit)
}

fn native_element_address(
    builder: &mut FunctionBuilder<'_>,
    payload: cranelift_codegen::ir::Value,
    stride: u32,
    element_index: u32,
    component_offset: u32,
) -> NativeJitResult<cranelift_codegen::ir::Value> {
    let byte_offset = u64::from(element_index)
        .checked_mul(u64::from(stride))
        .and_then(|offset| offset.checked_add(u64::from(component_offset)))
        .and_then(|offset| i64::try_from(offset).ok())
        .ok_or_else(|| {
            NativeJitError::InvalidInvocation(
                "managed-vector native component offset exceeds the signed immediate domain"
                    .to_string(),
            )
        })?;
    Ok(builder.ins().iadd_imm(payload, byte_offset))
}

fn emit_native_load(
    builder: &mut FunctionBuilder<'_>,
    payload: cranelift_codegen::ir::Value,
    stride: u32,
    access: &ManagedVectorPhysicalAccessEvent,
    pointer: cranelift_codegen::ir::Type,
) -> NativeJitResult<cranelift_codegen::ir::Value> {
    let address = native_element_address(
        builder,
        payload,
        stride,
        access.element_index,
        access.physical_offset,
    )?;
    Ok(builder
        .ins()
        .load(pointer, MemFlagsData::trusted(), address, 0))
}

fn emit_simple_command(
    builder: &mut FunctionBuilder<'_>,
    callback: cranelift_codegen::ir::FuncRef,
    context: cranelift_codegen::ir::Value,
    command: usize,
    args: [u64; 8],
    pointer: cranelift_codegen::ir::Type,
    zero: cranelift_codegen::ir::Value,
) {
    emit_observer_call(builder, callback, context, command, args, pointer, zero);
}

fn emit_observer_call(
    builder: &mut FunctionBuilder<'_>,
    callback: cranelift_codegen::ir::FuncRef,
    context: cranelift_codegen::ir::Value,
    command: usize,
    args: [u64; 8],
    pointer: cranelift_codegen::ir::Type,
    _zero: cranelift_codegen::ir::Value,
) {
    let values = args.map(|value| builder.ins().iconst(pointer, value as i64));
    let command = builder.ins().iconst(pointer, command as i64);
    builder.ins().call(
        callback,
        &[
            context, command, values[0], values[1], values[2], values[3], values[4], values[5],
            values[6], values[7],
        ],
    );
}

fn emit_observer_call_values(
    builder: &mut FunctionBuilder<'_>,
    callback: cranelift_codegen::ir::FuncRef,
    context: cranelift_codegen::ir::Value,
    command: usize,
    args: [u64; 7],
    scalar: cranelift_codegen::ir::Value,
    pointer: cranelift_codegen::ir::Type,
    _zero: cranelift_codegen::ir::Value,
) {
    let values = args.map(|value| builder.ins().iconst(pointer, value as i64));
    let command = builder.ins().iconst(pointer, command as i64);
    builder.ins().call(
        callback,
        &[
            context, command, values[0], values[1], values[2], values[3], values[4], values[5],
            values[6], scalar,
        ],
    );
}

fn physical_kind_tag(kind: ManagedVectorPhysicalAccessKind) -> u64 {
    match kind {
        ManagedVectorPhysicalAccessKind::ConstructionStore => 1,
        ManagedVectorPhysicalAccessKind::BorrowLoad => 2,
        ManagedVectorPhysicalAccessKind::PublishedDropLoad => 3,
        ManagedVectorPhysicalAccessKind::PrefixCleanupLoad => 4,
    }
}

fn machine_type_tag(machine_type: LirType) -> NativeJitResult<u64> {
    match machine_type {
        LirType::FunctionRef => Ok(1),
        LirType::EnvironmentRef => Ok(2),
        _ => Err(NativeJitError::UnsupportedValueShape(
            "the managed callable trace kernel only supports exact function/environment refs"
                .into(),
        )),
    }
}

fn physical_args(access: &ManagedVectorPhysicalAccessEvent, scalar: u64) -> [u64; 8] {
    [
        physical_kind_tag(access.kind),
        u64::from(access.element_index),
        u64::from(access.physical_offset),
        machine_type_tag(access.machine_type).unwrap_or(0),
        u64::from(access.access_width),
        u64::from(access.proven_alignment),
        access
            .semantic_component_path
            .first()
            .copied()
            .map(u64::from)
            .unwrap_or(u64::MAX),
        scalar,
    ]
}

fn physical_args_without_scalar(access: &ManagedVectorPhysicalAccessEvent) -> [u64; 7] {
    let full = physical_args(access, 0);
    [
        full[0], full[1], full[2], full[3], full[4], full[5], full[6],
    ]
}

fn environment_for_element(
    instructions: &[ManagedVectorLegalInstruction],
    element_index: u32,
) -> NativeJitResult<u32> {
    instructions
        .iter()
        .find_map(|instruction| match instruction {
            ManagedVectorLegalInstruction::LoadReleaseComponent {
                access,
                environment_slot,
            } if access.element_index == element_index => Some(*environment_slot),
            _ => None,
        })
        .ok_or_else(|| {
            NativeJitError::InvalidInvocation(
                "release instruction lacks its exact environment slot".into(),
            )
        })
}

fn decode_native_records(
    source: &ManagedVectorLifecycleProgram,
    contract: &ManagedVectorLifecycleContract,
    plan: &VectorElementOwnershipPlan,
    records: &[NativeTraceRecord],
) -> NativeJitResult<ManagedVectorTierTrace> {
    let [managed] = plan.managed_components.as_ref() else {
        return Err(NativeJitError::ManagedVectorTraceObserver(
            "native decoder requires exactly one managed component".into(),
        ));
    };
    let vector = source.vector;
    let path = managed.semantic_path.clone();
    let mut semantic = Vec::new();
    let mut physical = Vec::new();
    let mut diagnostics = Vec::new();
    let mut pending_retain: Option<(u32, LogicalBorrowIdentity, LogicalPromotionIdentity)> = None;
    for record in records {
        match record.channel {
            CHANNEL_SEMANTIC => match record.kind {
                SEM_ALLOCATION_CREATED => {
                    semantic.push(ManagedVectorOwnershipEvent::VectorAllocationCreated { vector })
                }
                SEM_CONSTRUCTION_STARTED => {
                    semantic.push(ManagedVectorOwnershipEvent::VectorConstructionStarted { vector })
                }
                SEM_ELEMENT_COMMITTED => {
                    let element_index = decode_u32(record.args[0], "element index")?;
                    semantic.push(ManagedVectorOwnershipEvent::ElementOwnershipCommitted {
                        vector,
                        element_index,
                        source: LogicalOwnershipIdentity::SourceElement(element_index),
                        destination: LogicalOwnershipIdentity::VectorElement(element_index),
                        component_path: path.clone(),
                    });
                }
                SEM_VECTOR_PUBLISHED => {
                    semantic.push(ManagedVectorOwnershipEvent::VectorPublished { vector })
                }
                SEM_BORROW_STARTED => {
                    let element_index = decode_u32(record.args[0], "borrow element")?;
                    let borrow = LogicalBorrowIdentity(decode_u32(record.args[1], "borrow")?);
                    semantic.push(ManagedVectorOwnershipEvent::InteriorBorrowStarted {
                        vector,
                        element_index,
                        borrow,
                        source: LogicalOwnershipIdentity::VectorElement(element_index),
                        component_path: path.clone(),
                    });
                }
                SEM_BORROW_ENDED => {
                    semantic.push(ManagedVectorOwnershipEvent::InteriorBorrowEnded {
                        vector,
                        borrow: LogicalBorrowIdentity(decode_u32(record.args[0], "borrow")?),
                    })
                }
                SEM_ENVIRONMENT_RETAINED => {
                    let element_index = decode_u32(record.args[0], "retain element")?;
                    let borrow = LogicalBorrowIdentity(decode_u32(record.args[1], "borrow")?);
                    let promotion =
                        LogicalPromotionIdentity(decode_u32(record.args[2], "promotion")?);
                    if pending_retain
                        .replace((element_index, borrow, promotion))
                        .is_some()
                    {
                        return Err(NativeJitError::ManagedVectorTraceObserver(
                            "native retain was not immediately followed by publication".into(),
                        ));
                    }
                    semantic.push(ManagedVectorOwnershipEvent::EnvironmentRetained {
                        vector,
                        element_index,
                        borrow,
                        promotion,
                        source: LogicalOwnershipIdentity::VectorElement(element_index),
                        destination: LogicalOwnershipIdentity::Promoted(promotion.0),
                        component_path: path.clone(),
                        operation: ManagedElementRetainOperationIdentity::RetainEnvironmentV1,
                    });
                }
                SEM_PROMOTION_PUBLISHED => {
                    let promotion =
                        LogicalPromotionIdentity(decode_u32(record.args[0], "promotion")?);
                    let Some((_, _, pending)) = pending_retain.take() else {
                        return Err(NativeJitError::ManagedVectorTraceObserver(
                            "native promotion publication lacks its retain".into(),
                        ));
                    };
                    if pending != promotion {
                        return Err(NativeJitError::ManagedVectorTraceObserver(
                            "native promotion publication does not match its retain".into(),
                        ));
                    }
                    semantic.push(ManagedVectorOwnershipEvent::PromotedOwnershipPublished {
                        vector,
                        promotion,
                        ownership: LogicalOwnershipIdentity::Promoted(promotion.0),
                    });
                }
                SEM_DROP_STARTED => semantic
                    .push(ManagedVectorOwnershipEvent::PublishedVectorDropStarted { vector }),
                SEM_ELEMENT_RELEASED => {
                    let element_index = decode_u32(record.args[0], "release element")?;
                    semantic.push(ManagedVectorOwnershipEvent::PublishedElementReleased {
                        vector,
                        element_index,
                        ownership: LogicalOwnershipIdentity::VectorElement(element_index),
                        component_path: path.clone(),
                        operation: ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1,
                    });
                }
                SEM_ALLOCATION_FREED => {
                    semantic.push(ManagedVectorOwnershipEvent::VectorAllocationFreed { vector })
                }
                SEM_VECTOR_DESTROYED => {
                    semantic.push(ManagedVectorOwnershipEvent::VectorDestroyed { vector })
                }
                SEM_PROMOTED_RELEASED => {
                    let promotion =
                        LogicalPromotionIdentity(decode_u32(record.args[0], "promotion")?);
                    semantic.push(ManagedVectorOwnershipEvent::PromotedEnvironmentReleased {
                        vector,
                        promotion,
                        ownership: LogicalOwnershipIdentity::Promoted(promotion.0),
                        operation: ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1,
                    });
                }
                SEM_PREFIX_CLEANUP_STARTED => semantic.push(
                    ManagedVectorOwnershipEvent::ConstructionPrefixCleanupStarted {
                        vector,
                        initialized_prefix: decode_u32(record.args[0], "prefix")?,
                    },
                ),
                SEM_PREFIX_ELEMENT_RELEASED => {
                    let element_index = decode_u32(record.args[0], "prefix element")?;
                    semantic.push(
                        ManagedVectorOwnershipEvent::ConstructionPrefixElementReleased {
                            vector,
                            element_index,
                            ownership: LogicalOwnershipIdentity::VectorElement(element_index),
                            component_path: path.clone(),
                            operation:
                                ManagedElementDropOperationIdentity::ReleaseOwnedEnvironmentV1,
                        },
                    );
                }
                SEM_CONSTRUCTION_FREED => semantic
                    .push(ManagedVectorOwnershipEvent::ConstructionAllocationFreed { vector }),
                _ => {
                    return Err(NativeJitError::ManagedVectorTraceObserver(format!(
                        "unknown native semantic record tag {}",
                        record.kind
                    )));
                }
            },
            CHANNEL_PHYSICAL => physical.push(decode_physical_record(record)?),
            CHANNEL_DIAGNOSTIC => match record.kind {
                DIAG_PREPARATION_REJECTED => diagnostics.push(
                    ManagedVectorDiagnosticEvent::ConstructionPreparationRejected {
                        element_index: decode_u32(record.args[0], "rejected element")?,
                    },
                ),
                DIAG_DROP_REJECTED_LIVE_BORROW => {
                    diagnostics.push(ManagedVectorDiagnosticEvent::VectorDropRejectedLiveBorrow {
                        active_borrows: decode_u32(record.args[0], "active borrow count")?,
                    })
                }
                _ => {
                    return Err(NativeJitError::ManagedVectorTraceObserver(format!(
                        "unknown native diagnostic record tag {}",
                        record.kind
                    )));
                }
            },
            _ => {
                return Err(NativeJitError::ManagedVectorTraceObserver(format!(
                    "unknown native record channel {}",
                    record.channel
                )));
            }
        }
    }
    if pending_retain.is_some() {
        return Err(NativeJitError::ManagedVectorTraceObserver(
            "native trace ends with an unpublished retain".into(),
        ));
    }
    let semantic = ManagedVectorOwnershipTrace::new(semantic);
    verify_managed_vector_ownership_trace(contract, &semantic)
        .map_err(|error| NativeJitError::ManagedVectorTraceObserver(error.to_string()))?;
    Ok(ManagedVectorTierTrace {
        tier: ManagedVectorTraceTier::NativeJit,
        semantic,
        physical_accesses: physical.into_boxed_slice(),
        diagnostics: diagnostics.into_boxed_slice(),
    })
}

fn decode_u32(value: u64, label: &str) -> NativeJitResult<u32> {
    u32::try_from(value).map_err(|_| {
        NativeJitError::ManagedVectorTraceObserver(format!(
            "native {label} does not fit canonical u32"
        ))
    })
}

fn decode_physical_record(
    record: &NativeTraceRecord,
) -> NativeJitResult<ManagedVectorPhysicalAccessEvent> {
    let kind = match record.kind {
        1 => ManagedVectorPhysicalAccessKind::ConstructionStore,
        2 => ManagedVectorPhysicalAccessKind::BorrowLoad,
        3 => ManagedVectorPhysicalAccessKind::PublishedDropLoad,
        4 => ManagedVectorPhysicalAccessKind::PrefixCleanupLoad,
        other => {
            return Err(NativeJitError::ManagedVectorTraceObserver(format!(
                "unknown native physical access tag {other}"
            )));
        }
    };
    let machine_type = match record.args[3] {
        1 => LirType::FunctionRef,
        2 => LirType::EnvironmentRef,
        other => {
            return Err(NativeJitError::ManagedVectorTraceObserver(format!(
                "unknown native physical machine type tag {other}"
            )));
        }
    };
    Ok(ManagedVectorPhysicalAccessEvent {
        kind,
        element_index: decode_u32(record.args[1], "physical element")?,
        semantic_component_path: Box::new([decode_u32(record.args[6], "component path")?
            .try_into()
            .map_err(|_| {
                NativeJitError::ManagedVectorTraceObserver(
                    "component path segment exceeds canonical u16".into(),
                )
            })?]),
        physical_offset: decode_u32(record.args[2], "physical offset")?,
        machine_type,
        access_width: decode_u32(record.args[4], "physical access width")?,
        proven_alignment: decode_u32(record.args[5], "physical alignment")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::managed_vector_trace::{
        ManagedVectorLifecycleScenario, execute_abstract_managed_vector_lifecycle,
        execute_legalized_managed_vector_lifecycle, legalize_managed_vector_lifecycle,
        managed_vector_lifecycle_program,
    };
    use crate::compiler::vector_element_layout::{
        VectorElementEvidence, derive_vector_element_layout,
    };
    use crate::compiler::vector_element_ownership::derive_vector_element_ownership_plan;
    use crate::pcg::ids::CallableEntrySignatureId;
    use crate::structure_graph::{ConcreteStructure, StructureGraph};

    struct NativeTraceFixture {
        target: SelectedTarget,
        representations: RepresentationTable,
        layout: VectorElementLayout,
        plan: VectorElementOwnershipPlan,
    }

    fn fixture(unrelated: u32) -> NativeTraceFixture {
        let target = SelectedTarget::bootstrap_host();
        let mut structures = StructureGraph::new();
        for _ in 0..unrelated {
            structures.nodes.push(ConcreteStructure::Unit);
        }
        let structure = structures.nodes.push(ConcreteStructure::Closure);
        let mut representations = RepresentationTable::bootstrap(target.layout()).unwrap();
        for ordinal in 0..unrelated {
            representations
                .push_callable(CallableEntrySignatureId::from_u32(ordinal), target.layout())
                .unwrap();
        }
        let representation = representations
            .push_callable(
                CallableEntrySignatureId::from_u32(unrelated),
                target.layout(),
            )
            .unwrap();
        let layout = derive_vector_element_layout(
            structure,
            representation,
            &structures,
            &representations,
            &target,
            VectorElementEvidence::Static,
        )
        .unwrap();
        let plan = derive_vector_element_ownership_plan(&layout, &representations).unwrap();
        NativeTraceFixture {
            target,
            representations,
            layout,
            plan,
        }
    }

    fn compile_scenario(
        fixture: &NativeTraceFixture,
        scenario: ManagedVectorLifecycleScenario,
    ) -> (
        ManagedVectorLifecycleProgram,
        LegalizedManagedVectorProgram,
        NativeManagedVectorTraceKernel,
    ) {
        let source = managed_vector_lifecycle_program(scenario);
        let legalized = legalize_managed_vector_lifecycle(
            &source,
            &fixture.layout,
            &fixture.plan,
            &fixture.representations,
        )
        .unwrap();
        let kernel = compile_managed_vector_trace_kernel(
            &fixture.target,
            &source,
            &legalized,
            &fixture.layout,
            &fixture.plan,
            &fixture.representations,
        )
        .unwrap();
        (source, legalized, kernel)
    }

    /// Validates `test:COLL-VECTOR-NATIVE-OWNERSHIP-TRACE-EQUIVALENCE`.
    #[test]
    fn every_v23e_scenario_has_equal_abstract_lir_and_native_traces() {
        let fixture = fixture(0);
        for scenario in [
            ManagedVectorLifecycleScenario::PrincipalFullLifecycle,
            ManagedVectorLifecycleScenario::MultiplePromotion,
            ManagedVectorLifecycleScenario::EqualNativePointerBits,
            ManagedVectorLifecycleScenario::ConstructionFailureAfterElementZero,
            ManagedVectorLifecycleScenario::BorrowFirewall,
            ManagedVectorLifecycleScenario::EmptyVector,
        ] {
            let (source, legalized, kernel) = compile_scenario(&fixture, scenario);
            let abstract_trace =
                execute_abstract_managed_vector_lifecycle(&source, &fixture.plan).unwrap();
            let lir_trace = execute_legalized_managed_vector_lifecycle(
                &legalized,
                &source,
                &fixture.layout,
                &fixture.plan,
                &fixture.representations,
            )
            .unwrap();
            let native = kernel.run().unwrap();
            compare_managed_vector_semantic_traces(
                &abstract_trace.semantic,
                &native.trace.semantic,
            )
            .unwrap();
            compare_managed_vector_semantic_traces(&lir_trace.semantic, &native.trace.semantic)
                .unwrap();
            assert_eq!(lir_trace.physical_accesses, native.trace.physical_accesses);
            assert_eq!(lir_trace.diagnostics, native.trace.diagnostics);
            assert_eq!(kernel.audit().function_ref_release_loads, 0);
            assert_eq!(kernel.audit().padding_accesses, 0);
            if scenario == ManagedVectorLifecycleScenario::ConstructionFailureAfterElementZero {
                // Element one never reaches source ValueBundle materialization
                // in this failure scenario. Its surviving logical source atom
                // is checked by the semantic verifier; the one materialized
                // native environment is the cleaned prefix element.
                assert_eq!(native.final_environment_refcounts.as_ref(), &[0]);
            } else {
                assert!(
                    native
                        .final_environment_refcounts
                        .iter()
                        .all(|count| *count == 0)
                );
            }
        }
    }

    #[test]
    fn native_principal_lifecycle_has_exact_rc_and_artifact_tethering_audit() {
        let fixture = fixture(0);
        let (_, _, kernel) = compile_scenario(
            &fixture,
            ManagedVectorLifecycleScenario::PrincipalFullLifecycle,
        );
        let report = kernel.run().unwrap();
        assert_eq!(kernel.audit().construction_component_stores, 4);
        assert_eq!(kernel.audit().borrow_component_loads, 2);
        assert_eq!(kernel.audit().release_component_loads, 2);
        assert_eq!(kernel.audit().retain_commands, 1);
        assert_eq!(kernel.audit().vector_release_commands, 2);
        assert_eq!(kernel.audit().promoted_release_commands, 1);
        assert!(kernel.audit().native_code_bytes > 0);
        assert!(kernel.clif().contains("call"));
        assert_eq!(kernel.drop_glue_identity(), fixture.plan.drop_glue);
        assert!(
            report
                .trace
                .semantic
                .events
                .iter()
                .position(|event| matches!(
                    event,
                    ManagedVectorOwnershipEvent::VectorDestroyed { .. }
                ))
                < report
                    .trace
                    .semantic
                    .events
                    .iter()
                    .position(|event| matches!(
                        event,
                        ManagedVectorOwnershipEvent::PromotedEnvironmentReleased { .. }
                    ))
        );
    }

    #[test]
    fn equal_pointer_diagnostics_never_coalesce_logical_ownership() {
        let fixture = fixture(0);
        let (_, _, kernel) = compile_scenario(
            &fixture,
            ManagedVectorLifecycleScenario::EqualNativePointerBits,
        );
        let report = kernel.run().unwrap();
        let releases = report
            .trace
            .semantic
            .events
            .iter()
            .filter_map(|event| match event {
                ManagedVectorOwnershipEvent::PublishedElementReleased { ownership, .. } => {
                    Some(*ownership)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(
            releases,
            vec![
                LogicalOwnershipIdentity::VectorElement(0),
                LogicalOwnershipIdentity::VectorElement(1),
            ]
        );
        assert_eq!(report.final_environment_refcounts.as_ref(), &[0]);
    }

    #[test]
    fn callback_failure_and_sink_overflow_do_not_interrupt_native_lifecycle() {
        let fixture = fixture(0);
        let (_, _, kernel) = compile_scenario(
            &fixture,
            ManagedVectorLifecycleScenario::PrincipalFullLifecycle,
        );
        for faults in [
            NativeObserverFaults {
                force_failure_at: Some(3),
                ..NativeObserverFaults::default()
            },
            NativeObserverFaults {
                record_capacity: Some(1),
                ..NativeObserverFaults::default()
            },
        ] {
            let mut backing = NativeInvocationBacking::new(
                &kernel.source,
                &kernel.legalized,
                &kernel.layout,
                &kernel.target,
                faults,
            )
            .unwrap();
            let status = unsafe { (kernel.entry)(&mut backing.context, backing.payload) };
            assert_eq!(status, 0);
            assert_ne!(backing.context.flags, 0);
            assert_eq!(backing.context.destroyed, 1);
            assert_eq!(backing.context.allocated, 0);
            assert!(backing.vector_owned.iter().all(|owned| *owned == 0));
            assert!(backing.promotion_owned.iter().all(|owned| *owned == 0));
            assert!(
                backing
                    .environment_refcounts
                    .iter()
                    .all(|count| *count == 0)
            );
        }
        assert!(kernel.run().is_ok());
    }

    #[test]
    fn native_payload_storage_satisfies_classifier_alignment() {
        let fixture = fixture(0);
        let (_, _, kernel) = compile_scenario(
            &fixture,
            ManagedVectorLifecycleScenario::PrincipalFullLifecycle,
        );
        let mut backing = NativeInvocationBacking::new(
            &kernel.source,
            &kernel.legalized,
            &kernel.layout,
            &kernel.target,
            NativeObserverFaults::default(),
        )
        .unwrap();
        assert_eq!(
            backing.payload as usize % kernel.layout.alignment as usize,
            0
        );
        assert_eq!(
            backing.payload as usize as u64,
            backing.allocation_proof.payload().base()
        );
        assert_eq!(
            backing.allocation_proof.complete_allocation().base(),
            backing.allocation.as_mut_ptr() as usize as u64
        );
    }

    #[test]
    fn native_decoder_rejects_unknown_channels_and_tags() {
        let fixture = fixture(0);
        let source = managed_vector_lifecycle_program(ManagedVectorLifecycleScenario::EmptyVector);
        let contract = ManagedVectorLifecycleContract::for_program(&source, &fixture.plan).unwrap();
        let unknown_channel = NativeTraceRecord {
            channel: 99,
            ..NativeTraceRecord::default()
        };
        assert!(
            decode_native_records(&source, &contract, &fixture.plan, &[unknown_channel]).is_err()
        );
        let unknown_tag = NativeTraceRecord {
            channel: CHANNEL_SEMANTIC,
            kind: 99,
            ..NativeTraceRecord::default()
        };
        assert!(decode_native_records(&source, &contract, &fixture.plan, &[unknown_tag]).is_err());
    }

    #[test]
    fn native_trace_is_stable_across_unrelated_compiler_arenas() {
        let first = fixture(0);
        let second = fixture(4);
        assert_ne!(first.layout.representation, second.layout.representation);
        let (_, _, first_kernel) = compile_scenario(
            &first,
            ManagedVectorLifecycleScenario::PrincipalFullLifecycle,
        );
        let (_, _, second_kernel) = compile_scenario(
            &second,
            ManagedVectorLifecycleScenario::PrincipalFullLifecycle,
        );
        let first_report = first_kernel.run().unwrap();
        let second_report = second_kernel.run().unwrap();
        assert_eq!(
            first_report.trace.semantic.canonical_encoding,
            second_report.trace.semantic.canonical_encoding
        );
        assert_eq!(
            first_report.trace.semantic.stable_fingerprint,
            second_report.trace.semantic.stable_fingerprint
        );
    }
}
