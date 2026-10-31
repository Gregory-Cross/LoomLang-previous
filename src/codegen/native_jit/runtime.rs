use super::fatal_evidence::{FatalEvidenceEventKind, NativeFatalEvidenceSink};
use super::observation::NativeCleanupObserverContext;
use crate::lir::backend_legal::{BackendLegalLirModule, RcPayloadLayout};
#[cfg(test)]
use crate::lir::ids::ClosureLayoutId;
use crate::lir::ids::{CaptureFieldId, RcAllocationDescriptorId};
use std::alloc::{Layout, alloc_zeroed, dealloc};
use std::cell::{Cell, UnsafeCell};
use std::collections::{HashMap, HashSet};
use std::marker::PhantomData;
use std::ptr::NonNull;
use std::rc::Rc;

#[derive(Clone, Copy, Debug)]
pub struct NativeRcDescriptor {
    pub payload_size: usize,
    pub payload_alignment: usize,
    pub payload: RcPayloadLayout,
    pub(crate) drop_glue: Option<NativeDropGlue>,
}

pub(crate) type NativeDropGlue = unsafe extern "C" fn(*mut NativeInvocationContext, *mut u8);

/// A scalar-copy capture class, not the address of one codegen copy of its glue.
/// The opaque token can only be minted by this runtime's scalar factory.
#[cfg_attr(not(test), allow(dead_code))] // public S2 native admission is HELD; reached only from tests
#[derive(Clone, Copy, Debug)]
struct NativeS2CaptureIdentity { _private: () }

#[cfg_attr(not(test), allow(dead_code))] // public S2 native admission is HELD; reached only from tests
#[derive(Clone, Copy, Debug)]
pub(crate) struct NativeS2CaptureDescriptor {
    payload_size: usize,
    payload_alignment: usize,
    payload: RcPayloadLayout,
    identity: Option<NativeS2CaptureIdentity>,
}
impl NativeS2CaptureDescriptor {
    #[cfg_attr(not(test), allow(dead_code))] // public S2 native admission is HELD; reached only from tests
    pub(crate) fn scalar(layout: crate::lir::ids::ClosureLayoutId) -> Self {
        Self { payload_size:8, payload_alignment:8, payload:RcPayloadLayout::Closure(layout),
            identity:Some(NativeS2CaptureIdentity { _private: () }) }
    }
    // Malformed descriptors exist only for owning negative controls. Ordinary
    // crate code cannot combine the token with a different shape.
    #[cfg(test)]
    pub(crate) fn invalid_shape_for_test(self,size:usize,alignment:usize,identity:bool) -> Self {
        Self {payload_size:size,payload_alignment:alignment,
            identity:if identity {self.identity} else {None},..self}
    }
    #[cfg_attr(not(test), allow(dead_code))] // public S2 native admission is HELD; reached only from tests
    pub(super) fn native_descriptor(self) -> NativeRcDescriptor {
        NativeRcDescriptor { payload_size:self.payload_size, payload_alignment:self.payload_alignment,
            payload:self.payload, drop_glue:Some(private_copy_only_drop_glue) }
    }
}


/// Installed only for a retained private layout containing trivial scalar fields.
/// RC release owns deallocation; this callback has no owned children to release.
pub(crate) unsafe extern "C" fn private_copy_only_drop_glue(
    _invocation: *mut NativeInvocationContext,
    _environment: *mut u8,
) {
}
pub(crate) type NativeAbortInvalidSumTag =
    unsafe extern "C" fn(*mut NativeInvocationContext, u32, u32);

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn abort_invalid_sum_tag(
    invocation: *mut NativeInvocationContext,
    descriptor: u32,
    observed_tag: u32,
) {
    if !invocation.is_null() {
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            unsafe { &mut *invocation }.record_fatal_evidence(
                FatalEvidenceEventKind::FatalAbortInvoked,
                descriptor,
                observed_tag,
            );
        }));
        let _ = outcome;
    }
    std::process::abort()
}

#[cfg(test)]
pub(crate) unsafe extern "C" fn returning_abort_invalid_sum_tag(
    invocation: *mut NativeInvocationContext,
    descriptor: u32,
    observed_tag: u32,
) {
    if invocation.is_null() {
        return;
    }
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        unsafe { &mut *invocation }.record_fatal_evidence(
            FatalEvidenceEventKind::FatalAbortInvoked,
            descriptor,
            observed_tag,
        );
    }));
    let _ = outcome;
}

const _: NativeAbortInvalidSumTag = abort_invalid_sum_tag;
#[cfg(test)]
const _: NativeAbortInvalidSumTag = returning_abort_invalid_sum_tag;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NormalizedOwnershipEvent {
    Allocate {
        object: u32,
        payload: RcPayloadLayout,
    },
    Publish {
        object: u32,
    },
    Invoke {
        object: u32,
    },
    Retain {
        object: u32,
    },
    TransferField {
        parent: u32,
        field: CaptureFieldId,
        child: u32,
    },
    ReleaseField {
        parent: u32,
        field: CaptureFieldId,
        child: u32,
    },
    Release {
        object: u32,
    },
    DropBegin {
        object: u32,
    },
    Free {
        object: u32,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NativeRuntimeState {
    pub events: Vec<NormalizedOwnershipEvent>,
    pub live_objects: usize,
    pub live_roots: usize,
    pub maximum_observed_drop_depth: usize,
    pub maximum_observed_recursion_depth: usize,
    pub current_recursion_depth: usize,
    allocations_before_failure: Option<usize>,
    next_object_ordinal: u32,
    current_drop_depth: usize,
    debug_drop_depth_limit: Option<usize>,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct NativeRecursionState {
    current_depth: usize,
    limit: usize,
    maximum_observed_depth: usize,
}

/// Native recursion is bounded in every build. Tests may temporarily select a
/// smaller limit, but `None` restores this production default rather than
/// disabling the guard.
const DEFAULT_NATIVE_RECURSION_LIMIT: usize = 1024;

impl Default for NativeRecursionState {
    fn default() -> Self {
        Self {
            current_depth: 0,
            limit: DEFAULT_NATIVE_RECURSION_LIMIT,
            maximum_observed_depth: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ObjectState {
    AllocatedUnpublished,
    Published,
    Dropping,
}

#[repr(C)]
struct RcHeader {
    strong_count: usize,
    descriptor: u32,
    object: u32,
    runtime: *mut NativeRuntimeContext,
}

struct ObjectRecord {
    base: NonNull<u8>,
    allocation: Layout,
    header: NonNull<RcHeader>,
    object: u32,
    state: ObjectState,
    p0_s1_reserved: bool,
}

/// Program allocations only. Shared runtime bookkeeping is a separate held
/// account. These quantities partition existing P0 profile operands; they are
/// neither new quotas nor a source-fuel or machine-instruction tariff.
#[derive(Clone, Copy, Default)]
pub(crate) struct NativeP0S1ProgramPlan {
    setup_request_bytes: u64,
    initialization_words: u64,
    terminal_records: u32,
}

struct NativeP0S1ProgramReservation {
    remaining_request_bytes: u64,
    remaining_allocations: u32,
    live_allocations: u32,
}

impl NativeP0S1ProgramPlan {
    pub(crate) fn total_request(
        self,
        roots: u32,
    ) -> Result<(u64, u64, u32), crate::lir::types::P0S1Failure> {
        use crate::lir::types::{P0S1Failure, P0S1Profile};
        Ok((
            P0S1Profile::setup_request(roots)?
                .checked_add(self.setup_request_bytes)
                .ok_or(P0S1Failure::RequestOverflow)?,
            self.initialization_words,
            roots
                .checked_add(self.terminal_records)
                .ok_or(P0S1Failure::RequestOverflow)?,
        ))
    }

    fn partition(
        self,
        mut profile: crate::lir::types::P0S1Profile,
    ) -> Result<
        (crate::lir::types::P0S1Profile, NativeP0S1ProgramReservation),
        crate::lir::types::P0S1Failure,
    > {
        use crate::lir::types::P0S1Failure;
        let (request, _, terminal) = self.total_request(profile.root_records)?;
        if profile.setup_request_bytes < request {
            return Err(P0S1Failure::SetupBudget);
        }
        if profile.terminal_records < terminal {
            return Err(P0S1Failure::TerminalBudget);
        }
        profile.setup_request_bytes -= self.setup_request_bytes;
        profile.initialization_words = profile
            .initialization_words
            .checked_sub(self.initialization_words)
            .ok_or(P0S1Failure::InitializationBudget)?;
        profile.terminal_records -= self.terminal_records;
        Ok((
            profile,
            NativeP0S1ProgramReservation {
                remaining_request_bytes: self.setup_request_bytes,
                remaining_allocations: self.terminal_records,
                live_allocations: 0,
            },
        ))
    }
}

fn rc_program_allocation_layout(descriptor: NativeRcDescriptor) -> Option<Layout> {
    let prefix = std::mem::size_of::<RcHeader>().checked_add(std::mem::size_of::<usize>())?;
    let payload_offset = align_up_usize(prefix, descriptor.payload_alignment)?;
    let size = payload_offset.checked_add(descriptor.payload_size.max(1))?;
    let alignment = std::mem::align_of::<RcHeader>()
        .max(descriptor.payload_alignment)
        .max(std::mem::align_of::<usize>());
    Layout::from_size_align(size, alignment).ok()
}

/// Opaque, artifact-owned state passed through the backend-only native ABI.
/// All mutation occurs on the artifact's single host thread.
#[repr(C)]
pub(crate) struct NativeRuntimeContext {
    descriptors: Box<[NativeRcDescriptor]>,
    recursion_limit: Cell<usize>,
    state: UnsafeCell<NativeRuntimeState>,
    objects: UnsafeCell<HashMap<usize, ObjectRecord>>,
    immortal_environments: UnsafeCell<HashSet<usize>>,
    freed_environments: UnsafeCell<HashSet<usize>>,
    _not_send_sync: PhantomData<Rc<()>>,
}

/// Stable, invocation-local authority passed through every generated native
/// frame and runtime callback. The persistent runtime domain remains owned by
/// the artifact; recursion and observation state belong to exactly one
/// synchronous invocation.
#[repr(C)]
pub(crate) struct NativeInvocationContext {
    /// Fixed-layout fields accessed directly by generated prologues. Keep this
    /// first and expose offsets through the accessors below.
    recursion: NativeRecursionState,
    runtime: NonNull<NativeRuntimeContext>,
    observer: Option<NonNull<NativeCleanupObserverContext>>,
    fatal_evidence: Option<NonNull<NativeFatalEvidenceSink>>,
    p0_s1: Option<crate::lir::types::P0S1Store>,
    p0_s1_program: Option<NativeP0S1ProgramReservation>,
    // Borrowed only during a synchronous, source-bound prepared L1 call.
    // The entrance owns and clears this allocation before disposal.
    native_l1_words: *mut i64,
    #[cfg(all(test, target_pointer_width="64"))]
    native_l1_captures: Option<l1_capture::PreparedCaptures>,
    #[cfg(all(test, target_pointer_width="64"))]
    native_l1_control: Option<NonNull<l1_control::NativeL1Control>>,
    #[cfg(target_pointer_width="64")]
    p0_s2: Option<Box<NativeS2InvocationState>>,
    _not_send_sync: PhantomData<Rc<()>>,
}

// One nullable owned pointer is the only S2 addition to the S1 context.
// This separate allocation occurs at mechanism installation, before entry. Its
// request/initialization/disposal is additional to the retained component price;
// complete U_N and public source admission remain held until that is reconciled.
#[cfg(target_pointer_width="64")]
struct NativeS2InvocationState {
    owner: prepared_s2::NativePreparedS2<'static>,
    capture: Option<NonNull<u8>>,
    descriptor: Option<RcAllocationDescriptorId>,
    #[cfg(test)]
    deallocation_observer: Option<NonNull<Cell<s2_capture::CaptureDeallocationObservation>>>,
}

impl NativeInvocationContext {
    pub(crate) fn unobserved(runtime: &NativeRuntimeContext) -> Box<Self> {
        Self::new(runtime, None, None)
    }

    pub(crate) fn observed(
        runtime: &NativeRuntimeContext,
        observer: &mut NativeCleanupObserverContext,
    ) -> Box<Self> {
        Self::new(runtime, Some(NonNull::from(observer)), None)
    }

    #[cfg(test)]
    pub(crate) fn fatal(
        runtime: &NativeRuntimeContext,
        sink: &mut NativeFatalEvidenceSink,
    ) -> Box<Self> {
        Self::new(runtime, None, Some(NonNull::from(sink)))
    }

    fn new(
        runtime: &NativeRuntimeContext,
        observer: Option<NonNull<NativeCleanupObserverContext>>,
        fatal_evidence: Option<NonNull<NativeFatalEvidenceSink>>,
    ) -> Box<Self> {
        Box::new(Self {
            recursion: NativeRecursionState {
                limit: runtime.recursion_limit.get(),
                ..NativeRecursionState::default()
            },
            runtime: NonNull::from(runtime),
            observer,
            fatal_evidence,
            p0_s1: None,
            p0_s1_program: None,
            native_l1_words: std::ptr::null_mut(),
            #[cfg(all(test, target_pointer_width="64"))]
            native_l1_captures: None,
            #[cfg(all(test, target_pointer_width="64"))]
            native_l1_control: None,
            #[cfg(target_pointer_width="64")]
            p0_s2: None,
            _not_send_sync: PhantomData,
        })
    }

    fn record_fatal_evidence(&mut self, event: FatalEvidenceEventKind, layout: u32, tag: u32) {
        if let Some(mut sink) = self.fatal_evidence {
            unsafe { sink.as_mut() }.record(event, layout, tag);
        }
    }

    fn record_unexpected_cleanup(&mut self) {
        self.record_fatal_evidence(FatalEvidenceEventKind::UnexpectedCleanupInvoked, 0, 0);
    }

    pub(crate) fn select_p0_s1(
        &mut self,
        profile: crate::lir::types::P0S1Profile,
        runtime_abi: &crate::compiler::runtime_contract::RuntimeAbiIdentity,
    ) -> Result<(), crate::lir::types::P0S1Failure> {
        self.select_p0_s1_program(profile, runtime_abi, NativeP0S1ProgramPlan::default())
    }

    pub(crate) fn select_p0_s1_program(
        &mut self,
        profile: crate::lir::types::P0S1Profile,
        runtime_abi: &crate::compiler::runtime_contract::RuntimeAbiIdentity,
        plan: NativeP0S1ProgramPlan,
    ) -> Result<(), crate::lir::types::P0S1Failure> {
        if !runtime_abi.supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION) {
            return Err(crate::lir::types::P0S1Failure::RuntimeIdentity);
        }
        #[cfg(target_pointer_width="64")]
        if self.p0_s2.is_some() { return Err(crate::lir::types::P0S1Failure::RuntimeIdentity); }
        // Owner words are exactly 2*i+1 for 0 <= i < root_records. The
        // artifact's complete immutable census is installed before invocation.
        // Admit the profile only when those words and the immortal addresses
        // are disjoint, before allocating metadata or publishing any root.
        // This covers explicit Drop and every shared cleanup release entrance.
        let runtime = unsafe { self.runtime.as_ref() };
        if unsafe { &*runtime.immortal_environments.get() }
            .iter()
            .any(|&address| address & 1 != 0 && (address >> 1) < profile.root_records as usize)
        {
            return Err(crate::lir::types::P0S1Failure::InvalidOwner);
        }
        let (sequence_profile, reservation) = plan.partition(profile)?;
        self.p0_s1 = Some(crate::lir::types::P0S1Store::new(sequence_profile)?);
        self.p0_s1_program = Some(reservation);
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn inject_p0_s1_after_allocation_failure(&mut self) {
        self.p0_s1
            .as_mut()
            .expect("test requires selected profile")
            .inject_after_allocation_failure();
    }

    pub(crate) fn finish_p0_s1(
        &mut self,
        status: i32,
    ) -> Result<crate::lir::types::P0S1Receipt, &'static str> {
        let store = self.p0_s1.take().ok_or("P0-S1 invocation arena missing")?;
        let leaked_success = status == 0 && store.live_roots() != 0;
        let receipt = store.finish();
        let program = self
            .p0_s1_program
            .take()
            .ok_or("P0-S1 native reservation missing")?;
        if program.live_allocations != 0 {
            return Err("P0-S1 native program retained an RC allocation after terminal cleanup");
        }
        if leaked_success {
            return Err("P0-S1 successful native invocation retained a live root");
        }
        Ok(receipt)
    }

    pub(crate) fn finish(&self) -> Result<(), &'static str> {
        if !self.native_l1_words.is_null() { return Err("native L1 frame remains borrowed"); }
        #[cfg(all(test, target_pointer_width="64"))]
        if self.native_l1_captures.is_some() { return Err("native L1 captures remain undisposed"); }
        #[cfg(target_pointer_width="64")]
        if self.p0_s2.is_some() { return Err("native S2 preparation remains undisposed"); }
        if self.recursion.current_depth != 0 {
            return Err("native recursion ledger did not return to zero");
        }
        let runtime = unsafe { self.runtime.as_ref() };
        let state = unsafe { &mut *runtime.state.get() };
        state.maximum_observed_recursion_depth = state
            .maximum_observed_recursion_depth
            .max(self.recursion.maximum_observed_depth);
        Ok(())
    }

    fn runtime_ref(&self) -> &NativeRuntimeContext {
        // Shared provenance is retained. Mutation is confined to the runtime
        // fields explicitly stored in Cell/UnsafeCell. Descriptor installation
        // requires a genuine mutable owner before any invocation exists.
        unsafe { self.runtime.as_ref() }
    }

    fn observer_mut(&mut self) -> Option<&mut NativeCleanupObserverContext> {
        self.observer
            .map(|mut observer| unsafe { observer.as_mut() })
    }
}

impl NativeRuntimeContext {
    pub(crate) fn p0_s1_program_plan(
        &self,
        environments: usize,
        scalar_capture_stores: usize,
    ) -> Result<NativeP0S1ProgramPlan, crate::lir::types::P0S1Failure> {
        use crate::lir::types::P0S1Failure;
        if environments == 0 || self.descriptors.is_empty() {
            return Ok(NativeP0S1ProgramPlan::default());
        }
        let mut maximum_request = 0u64;
        for descriptor in self.descriptors.iter().copied() {
            if !matches!(descriptor.payload, RcPayloadLayout::Closure(_)) {
                return Err(P0S1Failure::RuntimeIdentity);
            }
            let layout =
                rc_program_allocation_layout(descriptor).ok_or(P0S1Failure::RequestOverflow)?;
            maximum_request = maximum_request
                .max(u64::try_from(layout.size()).map_err(|_| P0S1Failure::RequestOverflow)?);
        }
        let count = u64::try_from(environments).map_err(|_| P0S1Failure::RequestOverflow)?;
        let terminal_records =
            u32::try_from(environments).map_err(|_| P0S1Failure::RequestOverflow)?;
        let scalar_captures =
            u64::try_from(scalar_capture_stores).map_err(|_| P0S1Failure::RequestOverflow)?;
        let words = |bytes: u64| -> Result<u64, P0S1Failure> {
            bytes
                .checked_add(7)
                .map(|bytes| bytes / 8)
                .ok_or(P0S1Failure::RequestOverflow)
        };
        // Existing initialized-word units cover the allocation's zeroing, the
        // header and offset writes, and all retained scalar capture stores.
        // Code is a separate callable component, not a payload capture store.
        let fixed_words = words(maximum_request)?
            .checked_add(words(std::mem::size_of::<RcHeader>() as u64)?)
            .and_then(|n| n.checked_add((std::mem::size_of::<usize>() as u64).div_ceil(8)))
            .ok_or(P0S1Failure::RequestOverflow)?;
        Ok(NativeP0S1ProgramPlan {
            setup_request_bytes: maximum_request
                .checked_mul(count)
                .ok_or(P0S1Failure::RequestOverflow)?,
            initialization_words: fixed_words
                .checked_mul(count)
                .and_then(|n| n.checked_add(scalar_captures))
                .ok_or(P0S1Failure::RequestOverflow)?,
            terminal_records,
        })
    }

    pub(crate) fn from_module(module: &BackendLegalLirModule) -> Self {
        let descriptors = module
            .descriptors
            .iter()
            .map(|(_, descriptor)| NativeRcDescriptor {
                payload_size: descriptor.payload_size as usize,
                payload_alignment: descriptor.payload_alignment as usize,
                payload: descriptor.payload,
                drop_glue: None,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Self {
            descriptors,
            recursion_limit: Cell::new(DEFAULT_NATIVE_RECURSION_LIMIT),
            state: UnsafeCell::new(NativeRuntimeState::default()),
            objects: UnsafeCell::new(HashMap::new()),
            immortal_environments: UnsafeCell::new(HashSet::new()),
            freed_environments: UnsafeCell::new(HashSet::new()),
            _not_send_sync: PhantomData,
        }
    }

    /// Fresh mutable domain for serial L1 cut cases sharing this artifact's code.
    /// The caller must own the artifact uniquely; never erase an outstanding root.
    #[cfg(all(test, target_pointer_width = "64"))]
    pub(crate) fn fresh_for_l1_test(&mut self) -> Self {
        assert!(self.objects.get_mut().is_empty(), "previous case retained an RC allocation");
        let state = self.state.get_mut();
        assert_eq!(state.live_objects, 0);
        assert_eq!(state.live_roots, 0);
        assert_eq!(state.current_recursion_depth, 0);
        assert_eq!(state.current_drop_depth, 0);
        Self {
            // Installed descriptors/drop glue and immutable static addresses
            // still refer to the same live JIT module; no mutable registry is shared.
            descriptors: self.descriptors.clone(),
            recursion_limit: Cell::new(DEFAULT_NATIVE_RECURSION_LIMIT),
            state: UnsafeCell::new(NativeRuntimeState::default()),
            objects: UnsafeCell::new(HashMap::new()),
            immortal_environments: UnsafeCell::new(self.immortal_environments.get_mut().clone()),
            freed_environments: UnsafeCell::new(HashSet::new()),
            _not_send_sync: PhantomData,
        }
    }

    pub(crate) fn snapshot(&self) -> NativeRuntimeState {
        unsafe { (&*self.state.get()).clone() }
    }

    pub(crate) fn fail_next_allocation(&self) {
        self.fail_allocation_after(0);
    }

    pub(crate) fn fail_allocation_after(&self, successful_allocations: usize) {
        unsafe {
            (*self.state.get()).allocations_before_failure = Some(successful_allocations);
        }
    }

    pub(crate) fn register_immortal(&self, address: usize) {
        unsafe { &mut *self.immortal_environments.get() }.insert(address);
    }

    #[cfg(test)]
    pub(crate) fn immortal_environment_addresses_for_test(&self) -> Vec<usize> {
        unsafe { &*self.immortal_environments.get() }
            .iter()
            .copied()
            .collect()
    }

    pub(crate) fn install_drop_glue(
        &mut self,
        descriptor: RcAllocationDescriptorId,
        drop_glue: NativeDropGlue,
    ) {
        let Some(descriptor) = self.descriptors.get_mut(descriptor.as_u32() as usize) else {
            invariant_failure();
        };
        if descriptor.drop_glue.replace(drop_glue).is_some() {
            invariant_failure();
        }
    }

    pub(crate) fn set_debug_drop_depth_limit(&self, limit: Option<usize>) {
        unsafe { (*self.state.get()).debug_drop_depth_limit = limit };
    }

    pub(crate) fn set_debug_recursion_limit(&self, limit: Option<usize>) {
        self.recursion_limit
            .set(limit.unwrap_or(DEFAULT_NATIVE_RECURSION_LIMIT));
    }

    #[cfg(test)]
    pub(crate) fn make_test_environment(
        &self,
        descriptor: RcAllocationDescriptorId,
        managed_capture: Option<usize>,
    ) -> usize {
        let mut invocation = NativeInvocationContext::unobserved(self);
        let invocation = &mut *invocation as *mut NativeInvocationContext;
        let environment = unsafe { allocate(invocation, descriptor.as_u32()) };
        assert!(!environment.is_null());
        let capture = managed_capture.unwrap_or_else(|| {
            unsafe { &*self.immortal_environments.get() }
                .iter()
                .copied()
                .next()
                .expect("test artifact has no immortal environment")
        });
        if managed_capture.is_some() {
            unsafe { retain(invocation, capture as *mut u8) };
        }
        unsafe { environment.cast::<usize>().write(capture) };
        unsafe { publish(invocation, environment) };
        assert_eq!(self.register_root(environment as usize), Some(true));
        environment as usize
    }

    #[cfg(test)]
    pub(crate) fn record_test_invoke(&self, environment: usize) {
        let mut invocation = NativeInvocationContext::unobserved(self);
        unsafe {
            record_invoke(
                &mut *invocation as *mut NativeInvocationContext,
                environment as *mut u8,
            )
        };
    }

    pub(crate) fn register_root(&self, environment: usize) -> Option<bool> {
        if unsafe { &*self.immortal_environments.get() }.contains(&environment) {
            return Some(false);
        }
        let objects = unsafe { &*self.objects.get() };
        let object = objects.get(&environment)?;
        if object.state != ObjectState::Published {
            return None;
        }
        unsafe { (*self.state.get()).live_roots += 1 };
        Some(true)
    }

    pub(crate) fn is_immortal_environment(&self, environment: usize) -> bool {
        unsafe { &*self.immortal_environments.get() }.contains(&environment)
    }

    pub(crate) fn release_root(&self, environment: usize) {
        {
            let state = unsafe { &mut *self.state.get() };
            if state.live_roots == 0 {
                invariant_failure();
            }
            state.live_roots -= 1;
        }
        let mut invocation = NativeInvocationContext::unobserved(self);
        unsafe {
            release(
                &mut *invocation as *mut NativeInvocationContext,
                environment as *mut u8,
            )
        };
    }

    /// Transfer a host root into a consumed native parameter without changing
    /// the underlying reference count. The callee now owns that obligation.
    pub(crate) fn transfer_root(&self, environment: usize) {
        let state = unsafe { &mut *self.state.get() };
        if state.live_roots == 0 || !unsafe { &*self.objects.get() }.contains_key(&environment) {
            invariant_failure();
        }
        state.live_roots -= 1;
    }

    unsafe fn allocate(&self, descriptor_id: u32) -> *mut u8 {
        let state = unsafe { &mut *self.state.get() };
        if let Some(remaining) = state.allocations_before_failure.as_mut() {
            if *remaining == 0 {
                state.allocations_before_failure = None;
                return std::ptr::null_mut();
            }
            *remaining -= 1;
        }
        let Some(descriptor) = self.descriptors.get(descriptor_id as usize).copied() else {
            invariant_failure();
        };
        if descriptor.payload_alignment == 0 || !descriptor.payload_alignment.is_power_of_two() {
            invariant_failure();
        }
        let prefix = std::mem::size_of::<RcHeader>()
            .checked_add(std::mem::size_of::<usize>())
            .unwrap_or_else(|| invariant_failure());
        let payload_offset = align_up_usize(prefix, descriptor.payload_alignment)
            .unwrap_or_else(|| invariant_failure());
        let allocation_size = payload_offset
            .checked_add(descriptor.payload_size.max(1))
            .unwrap_or_else(|| invariant_failure());
        let allocation_alignment = std::mem::align_of::<RcHeader>()
            .max(descriptor.payload_alignment)
            .max(std::mem::align_of::<usize>());
        let allocation = Layout::from_size_align(allocation_size, allocation_alignment)
            .unwrap_or_else(|_| invariant_failure());
        let Some(base) = NonNull::new(unsafe { alloc_zeroed(allocation) }) else {
            // The global allocator may abort rather than return null. If it does
            // return null, preserve the runtime ABI's explicit failure result.
            return std::ptr::null_mut();
        };
        let object = state.next_object_ordinal;
        state.next_object_ordinal = state
            .next_object_ordinal
            .checked_add(1)
            .unwrap_or_else(|| invariant_failure());
        let header = base.cast::<RcHeader>();
        unsafe {
            header.as_ptr().write(RcHeader {
                strong_count: 1,
                descriptor: descriptor_id,
                object,
                runtime: self as *const Self as *mut Self,
            });
        }
        let payload = unsafe { base.as_ptr().add(payload_offset) };
        unsafe {
            payload
                .sub(std::mem::size_of::<usize>())
                .cast::<usize>()
                .write_unaligned(payload_offset);
        }
        let previous = unsafe { &mut *self.objects.get() }.insert(
            payload as usize,
            ObjectRecord {
                base,
                allocation,
                header,
                object,
                state: ObjectState::AllocatedUnpublished,
                p0_s1_reserved: false,
            },
        );
        if previous.is_some() {
            invariant_failure();
        }
        unsafe { &mut *self.freed_environments.get() }.remove(&(payload as usize));
        state.live_objects += 1;
        state.events.push(NormalizedOwnershipEvent::Allocate {
            object,
            payload: descriptor.payload,
        });
        payload
    }
}

pub(crate) fn native_l1_words_offset() -> i32 {
    i32::try_from(std::mem::offset_of!(NativeInvocationContext, native_l1_words))
        .expect("native L1 word pointer offset exceeds i32")
}

pub(crate) fn recursion_current_depth_offset() -> i32 {
    i32::try_from(
        std::mem::offset_of!(NativeInvocationContext, recursion)
            + std::mem::offset_of!(NativeRecursionState, current_depth),
    )
    .expect("native recursion depth offset exceeds i32")
}

pub(crate) fn recursion_limit_offset() -> i32 {
    i32::try_from(
        std::mem::offset_of!(NativeInvocationContext, recursion)
            + std::mem::offset_of!(NativeRecursionState, limit),
    )
    .expect("native recursion limit offset exceeds i32")
}

pub(crate) fn recursion_maximum_depth_offset() -> i32 {
    i32::try_from(
        std::mem::offset_of!(NativeInvocationContext, recursion)
            + std::mem::offset_of!(NativeRecursionState, maximum_observed_depth),
    )
    .expect("native recursion maximum offset exceeds i32")
}

impl Drop for NativeRuntimeContext {
    fn drop(&mut self) {
        let objects = unsafe { &mut *self.objects.get() };
        for (_, record) in objects.drain() {
            unsafe { dealloc(record.base.as_ptr(), record.allocation) };
        }
    }
}

fn align_up_usize(value: usize, alignment: usize) -> Option<usize> {
    value
        .checked_add(alignment.checked_sub(1)?)
        .map(|value| value & !(alignment - 1))
}

fn invariant_failure() -> ! {
    std::process::abort()
}

pub(crate) unsafe extern "C" fn allocate(
    invocation: *mut NativeInvocationContext,
    descriptor: u32,
) -> *mut u8 {
    if invocation.is_null() {
        invariant_failure();
    }
    let context = unsafe { &mut *invocation };
    #[cfg(all(test, target_pointer_width="64"))]
    if context.native_l1_captures.is_some() {
        let control = context.native_l1_control.map(|pointer| unsafe { pointer.as_ref() });
        let ordinal = control.map(|control| { let n = control.constructor_calls.get();
            control.constructor_calls.set(n + 1); n });
        if control.is_some_and(|control| control.cuts.constructor == ordinal.map(|n| (n, false))) {
            context.l1_fix_status(crate::lir::types::P0S1Failure::Allocation.status());
            if let Some(state) = context.p0_s2.as_mut() { state.owner.note_native_constructor_refusal(); }
            return std::ptr::null_mut();
        }
        let allocated = context.allocate_prepared_l1_capture(descriptor);
        if let Ok(environment) = allocated {
            if control.is_some_and(|control| control.cuts.constructor == ordinal.map(|n| (n, true))) {
                context.l1_fix_status(crate::lir::types::P0S1Failure::Allocation.status());
                if let Some(state) = context.p0_s2.as_mut() { state.owner.note_native_constructor_refusal(); }
                unsafe { destroy_unpublished(invocation, environment); }
                return std::ptr::null_mut();
            }
        }
        return match allocated {
            Ok(payload) => payload,
            Err(_) => {
                context.p0_s2.as_mut().unwrap().owner.note_native_constructor_refusal();
                std::ptr::null_mut()
            }
        };
    }
    #[cfg(target_pointer_width="64")]
    if context.p0_s2.is_some() {
        return match context.allocate_prepared_s2_capture(descriptor) {
            Ok(payload)=>payload,
            Err(_)=>{
                context.p0_s2.as_mut().unwrap().owner.note_native_constructor_refusal();
                std::ptr::null_mut()
            }
        };
    }
    if let Some(reservation) = context.p0_s1_program.as_mut() {
        let runtime = unsafe { context.runtime.as_ref() };
        let descriptor = runtime
            .descriptors
            .get(descriptor as usize)
            .copied()
            .unwrap_or_else(|| invariant_failure());
        let layout =
            rc_program_allocation_layout(descriptor).unwrap_or_else(|| invariant_failure());
        let bytes = u64::try_from(layout.size()).unwrap_or_else(|_| invariant_failure());
        if reservation.remaining_allocations == 0 || reservation.remaining_request_bytes < bytes {
            invariant_failure();
        }
        // Initialization and final destruction for this complete source-bound
        // population were reserved before the sequence arena or native entry.
        // Request credit is cumulative and is never refunded by release/retry.
        reservation.remaining_allocations -= 1;
        reservation.remaining_request_bytes -= bytes;
    }
    let payload = unsafe { context.runtime_ref().allocate(descriptor) };
    if !payload.is_null()
        && let Some(reservation) = context.p0_s1_program.as_mut()
    {
        let runtime = unsafe { context.runtime.as_ref() };
        let record = unsafe { &mut *runtime.objects.get() }
            .get_mut(&(payload as usize))
            .unwrap_or_else(|| invariant_failure());
        record.p0_s1_reserved = true;
        reservation.live_allocations = reservation
            .live_allocations
            .checked_add(1)
            .unwrap_or_else(|| invariant_failure());
    }
    payload
}

pub(crate) unsafe extern "C" fn observe_cleanup_event(
    invocation: *mut NativeInvocationContext,
    tag: u32,
    function: u32,
    first: u32,
    second: u32,
    third: u32,
) {
    if invocation.is_null() {
        return;
    }
    #[cfg(all(test, target_pointer_width="64"))]
    if tag == L1_STATUS_BEFORE_CLEANUP
        && unsafe { &*invocation }.native_l1_captures.is_some() {
        // Private L1 status binding, not an observer event. It precedes the
        // first cleanup action and cannot consume a diagnostic horizon slot.
        unsafe { &mut *invocation }.l1_fix_status(first as i32);
        return;
    }
    #[cfg(all(test, target_pointer_width="64"))]
    if tag == super::observation::EVENT_FAILURE_SELECTED {
        unsafe { &mut *invocation }.l1_fix_status(first as i32);
    }
    let Some(observer) = (unsafe { &mut *invocation }).observer_mut() else {
        return;
    };
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        observer.record_raw(tag, function, first, second, third);
    }));
    if outcome.is_err() {
        observer.record_callback_panic();
    }
}

/// Destroy an allocation that has not crossed the publication boundary.
/// This callback is intentionally infallible and has no status/result ABI.
pub(crate) unsafe extern "C" fn destroy_unpublished(
    invocation: *mut NativeInvocationContext,
    environment: *mut u8,
) {
    if invocation.is_null() || environment.is_null() {
        invariant_failure();
    }
    unsafe { &mut *invocation }.record_unexpected_cleanup();
    let runtime = unsafe { (&*invocation).runtime_ref() };
    let record = unsafe { &mut *runtime.objects.get() }
        .remove(&(environment as usize))
        .unwrap_or_else(|| invariant_failure());
    if record.state != ObjectState::AllocatedUnpublished {
        invariant_failure();
    }
    if record.p0_s1_reserved {
        let reservation = unsafe { &mut *invocation }
            .p0_s1_program
            .as_mut()
            .unwrap_or_else(|| invariant_failure());
        reservation.live_allocations = reservation
            .live_allocations
            .checked_sub(1)
            .unwrap_or_else(|| invariant_failure());
    }
    #[cfg(all(test, target_pointer_width="64"))]
    unsafe { &mut *invocation }.l1_capture_release_entered(environment);
    unsafe { dealloc(record.base.as_ptr(), record.allocation) };
    #[cfg(all(test,target_pointer_width="64"))]
    unsafe {&*invocation}.observe_prepared_capture_deallocation(record.base,record.allocation);
    #[cfg(target_pointer_width="64")]
    let prepared_capture = unsafe {&*invocation}.prepared_s2_capture()
        .map(|pointer|pointer.as_ptr())==Some(environment);
    #[cfg(all(test, target_pointer_width="64"))]
    let prepared_capture = prepared_capture || unsafe {&*invocation}.l1_capture_active(environment);
    #[cfg(target_pointer_width="64")]
    if prepared_capture {
        unsafe { &mut *invocation }.forget_prepared_s2_capture(environment);
        #[cfg(all(test, target_pointer_width = "64"))]
        unsafe { &mut *invocation }.l1_capture_deallocated(environment);
    }
    unsafe { &mut *runtime.freed_environments.get() }.insert(environment as usize);
    let state = unsafe { &mut *runtime.state.get() };
    state.live_objects = state
        .live_objects
        .checked_sub(1)
        .unwrap_or_else(|| invariant_failure());
    state.events.push(NormalizedOwnershipEvent::Free {
        object: record.object,
    });
}

pub(crate) unsafe extern "C" fn publish(
    invocation: *mut NativeInvocationContext,
    environment: *mut u8,
) {
    if invocation.is_null() || environment.is_null() {
        invariant_failure();
    }
    let runtime = unsafe { (&*invocation).runtime_ref() };
    let record = unsafe { &mut *runtime.objects.get() }
        .get_mut(&(environment as usize))
        .unwrap_or_else(|| invariant_failure());
    if record.state != ObjectState::AllocatedUnpublished {
        invariant_failure();
    }
    record.state = ObjectState::Published;
    unsafe { &mut *runtime.state.get() }
        .events
        .push(NormalizedOwnershipEvent::Publish {
            object: record.object,
        });
}

pub(crate) unsafe extern "C" fn retain(
    invocation: *mut NativeInvocationContext,
    environment: *mut u8,
) {
    if invocation.is_null() || environment.is_null() {
        invariant_failure();
    }
    let runtime = unsafe { (&*invocation).runtime_ref() };
    if unsafe { &*runtime.immortal_environments.get() }.contains(&(environment as usize)) {
        return;
    }
    let record = unsafe { &mut *runtime.objects.get() }
        .get_mut(&(environment as usize))
        .unwrap_or_else(|| invariant_failure());
    if record.state != ObjectState::Published {
        invariant_failure();
    }
    let header = unsafe { record.header.as_mut() };
    header.strong_count = header
        .strong_count
        .checked_add(1)
        .unwrap_or_else(|| invariant_failure());
    unsafe { &mut *runtime.state.get() }
        .events
        .push(NormalizedOwnershipEvent::Retain {
            object: record.object,
        });
}

// A dictionary field owns nothing until an owned store has filled its zeroed
// word. Keep release(null) invalid for every other RC caller.
pub(crate) unsafe extern "C" fn release_dictionary_field(
    invocation: *mut NativeInvocationContext,
    environment: *mut u8,
) {
    if !environment.is_null() {
        unsafe { release(invocation, environment) };
    }
}

// Compiler-checked local group; the stack array contains only selected owned
// environment components, in the materialized variant's declared order.
pub(crate) unsafe extern "C" fn release_local_sum(
    invocation: *mut NativeInvocationContext,
    tag: u32,
    expected_tag: u32,
    layout: u32,
    environments: *const *mut u8,
    count: usize,
) {
    if expected_tag > 1 || tag != expected_tag {
        unsafe { abort_invalid_sum_tag(invocation, layout, tag) };
        invariant_failure();
    }
    if invocation.is_null() || (count != 0 && environments.is_null()) {
        invariant_failure();
    }
    for index in 0..count {
        if unsafe { *environments.add(index) }.is_null() {
            invariant_failure();
        }
    }
    for index in 0..count {
        unsafe { release(invocation, *environments.add(index)) };
    }
}

pub(crate) unsafe extern "C" fn release(
    invocation: *mut NativeInvocationContext,
    environment: *mut u8,
) {
    if invocation.is_null() || environment.is_null() {
        invariant_failure();
    }
    // Immutable sentinels are byte-aligned and may also have odd addresses.
    // Their artifact-owned census takes precedence over private ordinal tags.
    let immortal = {
        let runtime = unsafe { (&*invocation).runtime_ref() };
        unsafe { &*runtime.immortal_environments.get() }.contains(&(environment as usize))
    };
    if immortal {
        unsafe { &mut *invocation }.record_unexpected_cleanup();
        return;
    }
    // Validated P0 roots occupy odd ordinal tags; RC payloads are aligned.
    // Decode only after excluding every registered immutable environment.
    if (environment as usize) & 1 != 0 {
        let context = unsafe { &mut *invocation };
        #[cfg(all(test, target_pointer_width="64"))]
        context.l1_sequence_cleanup_entered();
        #[cfg(target_pointer_width="64")]
        if let Some(owner)=context.p0_s2.as_mut() {
            owner.owner.release_for_required_cleanup(environment as usize as i64)
                .unwrap_or_else(|_| invariant_failure());
            return;
        }
        let handle = crate::lir::types::P0S1Handle::decode(environment as usize)
            .unwrap_or_else(|_| invariant_failure());
        context
            .p0_s1
            .as_mut()
            .unwrap_or_else(|| invariant_failure())
            .release(handle)
            .unwrap_or_else(|_| invariant_failure());
        return;
    }
    unsafe { &mut *invocation }.record_unexpected_cleanup();
    let runtime = unsafe { (&*invocation).runtime_ref() };
    let key = environment as usize;
    let (object, descriptor_id, reaches_zero) = {
        let objects = unsafe { &mut *runtime.objects.get() };
        let Some(record) = objects.get_mut(&key) else {
            if unsafe { &*runtime.freed_environments.get() }.contains(&key) {
                invariant_failure();
            }
            invariant_failure();
        };
        if record.state != ObjectState::Published {
            invariant_failure();
        }
        let header = unsafe { record.header.as_mut() };
        if header.strong_count == 0 {
            invariant_failure();
        }
        header.strong_count -= 1;
        let reaches_zero = header.strong_count == 0;
        if reaches_zero {
            record.state = ObjectState::Dropping;
        }
        (record.object, header.descriptor, reaches_zero)
    };
    unsafe { &mut *runtime.state.get() }
        .events
        .push(NormalizedOwnershipEvent::Release { object });
    if !reaches_zero {
        return;
    }
    {
        let state = unsafe { &mut *runtime.state.get() };
        state
            .events
            .push(NormalizedOwnershipEvent::DropBegin { object });
        state.current_drop_depth = state
            .current_drop_depth
            .checked_add(1)
            .unwrap_or_else(|| invariant_failure());
        state.maximum_observed_drop_depth = state
            .maximum_observed_drop_depth
            .max(state.current_drop_depth);
        if state
            .debug_drop_depth_limit
            .is_some_and(|limit| state.current_drop_depth > limit)
        {
            invariant_failure();
        }
    }
    let drop_glue = runtime
        .descriptors
        .get(descriptor_id as usize)
        .and_then(|descriptor| descriptor.drop_glue)
        .unwrap_or_else(|| invariant_failure());
    // Phase 8C.2 performs cascading destruction synchronously. Native stack
    // usage is therefore proportional to the longest destroyed ownership
    // chain; production stabilization will replace this with a worklist.
    unsafe { drop_glue(invocation, environment) };
    {
        let state = unsafe { &mut *runtime.state.get() };
        state.current_drop_depth = state
            .current_drop_depth
            .checked_sub(1)
            .unwrap_or_else(|| invariant_failure());
    }
    let record = unsafe { &mut *runtime.objects.get() }
        .remove(&key)
        .unwrap_or_else(|| invariant_failure());
    if record.state != ObjectState::Dropping || record.object != object {
        invariant_failure();
    }
    if record.p0_s1_reserved {
        let reservation = unsafe { &mut *invocation }
            .p0_s1_program
            .as_mut()
            .unwrap_or_else(|| invariant_failure());
        reservation.live_allocations = reservation
            .live_allocations
            .checked_sub(1)
            .unwrap_or_else(|| invariant_failure());
    }
    #[cfg(target_pointer_width="64")]
    unsafe {&mut *invocation}.forget_prepared_s2_capture(environment);
    unsafe { &mut *runtime.freed_environments.get() }.insert(key);
    let state = unsafe { &mut *runtime.state.get() };
    state.live_objects = state
        .live_objects
        .checked_sub(1)
        .unwrap_or_else(|| invariant_failure());
    #[cfg(all(test, target_pointer_width="64"))]
    unsafe { &mut *invocation }.l1_capture_release_entered(environment);
    unsafe { dealloc(record.base.as_ptr(), record.allocation) };
    #[cfg(all(test,target_pointer_width="64"))]
    unsafe {&*invocation}.observe_prepared_capture_deallocation(record.base,record.allocation);
    #[cfg(all(test, target_pointer_width="64"))]
    unsafe {&mut *invocation}.l1_capture_deallocated(environment);
    state.events.push(NormalizedOwnershipEvent::Free { object });
}

pub(crate) unsafe extern "C" fn record_release_field(
    invocation: *mut NativeInvocationContext,
    parent: *mut u8,
    field: u32,
    child: *mut u8,
) {
    if invocation.is_null() || parent.is_null() || child.is_null() {
        invariant_failure();
    }
    let runtime = unsafe { (&*invocation).runtime_ref() };
    let objects = unsafe { &*runtime.objects.get() };
    let parent = objects
        .get(&(parent as usize))
        .filter(|record| record.state == ObjectState::Dropping)
        .unwrap_or_else(|| invariant_failure());
    if unsafe { &*runtime.immortal_environments.get() }.contains(&(child as usize)) {
        return;
    }
    let child = objects
        .get(&(child as usize))
        .filter(|record| record.state == ObjectState::Published)
        .unwrap_or_else(|| invariant_failure());
    unsafe { &mut *runtime.state.get() }
        .events
        .push(NormalizedOwnershipEvent::ReleaseField {
            parent: parent.object,
            field: CaptureFieldId::from_u32(field),
            child: child.object,
        });
}

pub(crate) unsafe extern "C" fn record_transfer_field(
    invocation: *mut NativeInvocationContext,
    parent: *mut u8,
    field: u32,
    child: *mut u8,
) {
    if invocation.is_null() || parent.is_null() || child.is_null() {
        invariant_failure();
    }
    let runtime = unsafe { (&*invocation).runtime_ref() };
    if unsafe { &*runtime.immortal_environments.get() }.contains(&(child as usize)) {
        return;
    }
    let objects = unsafe { &*runtime.objects.get() };
    let parent = objects
        .get(&(parent as usize))
        .filter(|record| record.state == ObjectState::AllocatedUnpublished)
        .unwrap_or_else(|| invariant_failure());
    let child = objects
        .get(&(child as usize))
        .filter(|record| record.state == ObjectState::Published)
        .unwrap_or_else(|| invariant_failure());
    unsafe { &mut *runtime.state.get() }
        .events
        .push(NormalizedOwnershipEvent::TransferField {
            parent: parent.object,
            field: CaptureFieldId::from_u32(field),
            child: child.object,
        });
}

pub(crate) unsafe extern "C" fn record_invoke(
    invocation: *mut NativeInvocationContext,
    environment: *mut u8,
) {
    if invocation.is_null() || environment.is_null() {
        invariant_failure();
    }
    let runtime = unsafe { (&*invocation).runtime_ref() };
    if unsafe { &*runtime.immortal_environments.get() }.contains(&(environment as usize)) {
        return;
    }
    let record = unsafe { &*runtime.objects.get() }
        .get(&(environment as usize))
        .unwrap_or_else(|| invariant_failure());
    if record.state != ObjectState::Published {
        invariant_failure();
    }
    unsafe { &mut *runtime.state.get() }
        .events
        .push(NormalizedOwnershipEvent::Invoke {
            object: record.object,
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "C" fn empty_drop_glue(
        _invocation: *mut NativeInvocationContext,
        _environment: *mut u8,
    ) {
    }

    unsafe extern "C" fn one_child_drop_glue(
        invocation: *mut NativeInvocationContext,
        environment: *mut u8,
    ) {
        let child = unsafe { environment.cast::<*mut u8>().read() };
        unsafe { record_release_field(invocation, environment, 0, child) };
        unsafe { release(invocation, child) };
    }

    unsafe extern "C" fn two_child_drop_glue(
        invocation: *mut NativeInvocationContext,
        environment: *mut u8,
    ) {
        // Preload every owned field while the parent is intact. Releases may
        // recursively destroy either child and must not invalidate later loads.
        let first = unsafe { environment.cast::<*mut u8>().read() };
        let second = unsafe { environment.cast::<*mut u8>().add(1).read() };
        unsafe { record_release_field(invocation, environment, 0, first) };
        unsafe { release(invocation, first) };
        unsafe { record_release_field(invocation, environment, 1, second) };
        unsafe { release(invocation, second) };
    }

    fn context(descriptors: Vec<NativeRcDescriptor>) -> Box<NativeRuntimeContext> {
        Box::new(NativeRuntimeContext {
            descriptors: descriptors.into_boxed_slice(),
            recursion_limit: Cell::new(DEFAULT_NATIVE_RECURSION_LIMIT),
            state: UnsafeCell::new(NativeRuntimeState::default()),
            objects: UnsafeCell::new(HashMap::new()),
            immortal_environments: UnsafeCell::new(HashSet::new()),
            freed_environments: UnsafeCell::new(HashSet::new()),
            _not_send_sync: PhantomData,
        })
    }

    #[test]
    fn p0_s1_r7_one_allocation_short_is_fatal_and_only_reserved_records_debit_live() {
        const CHILD: &str = "LOOM_P0_S1_R7_RC_CREDIT_CHILD";
        const READY: &str = "P0-S1 R7: one allocation short; 40 request bytes remain";
        const RETURNED: &str = "P0-S1 R7: exhausted RC callback returned";
        if let Ok(mode) = std::env::var(CHILD) {
            use crate::compiler::runtime_contract::RuntimeAbiIdentity;
            use crate::lir::types::P0S1Profile;
            use std::io::Write;
            let runtime = context(vec![NativeRcDescriptor {
                payload_size: 8,
                payload_alignment: 8,
                payload: RcPayloadLayout::Closure(ClosureLayoutId::from_u32(0)),
                drop_glue: Some(empty_drop_glue),
            }]);
            let mut invocation = NativeInvocationContext::unobserved(&runtime);
            let invocation_ptr = &mut *invocation as *mut NativeInvocationContext;
            // Both older records are outside this invocation's later reservation.
            let older_published = unsafe { allocate(invocation_ptr, 0) };
            let older_unpublished = unsafe { allocate(invocation_ptr, 0) };
            assert!(!older_published.is_null() && !older_unpublished.is_null());
            unsafe { publish(invocation_ptr, older_published) };
            invocation
                .select_p0_s1_program(
                    P0S1Profile {
                        root_records: 1,
                        setup_request_bytes: 336,
                        payload_request_bytes: 0,
                        initialization_words: 20,
                        terminal_records: 3,
                    },
                    &RuntimeAbiIdentity::private_p0_s1_v2(),
                    NativeP0S1ProgramPlan {
                        setup_request_bytes: 80,
                        initialization_words: 20,
                        terminal_records: 2,
                    },
                )
                .unwrap();
            // Fault only the allocation-count credit, leaving both byte requests funded.
            invocation
                .p0_s1_program
                .as_mut()
                .unwrap()
                .remaining_allocations -= 1;
            unsafe { release(invocation_ptr, older_published) };
            unsafe { destroy_unpublished(invocation_ptr, older_unpublished) };
            assert_eq!(
                invocation.p0_s1_program.as_ref().unwrap().live_allocations,
                0
            );
            let reserved = unsafe { allocate(invocation_ptr, 0) };
            assert!(!reserved.is_null());
            assert_eq!(
                invocation.p0_s1_program.as_ref().unwrap().live_allocations,
                1
            );
            if mode == "published" {
                unsafe { publish(invocation_ptr, reserved) };
                unsafe { release(invocation_ptr, reserved) };
            } else {
                assert_eq!(mode, "unpublished");
                unsafe { destroy_unpublished(invocation_ptr, reserved) };
            }
            let reservation = invocation.p0_s1_program.as_ref().unwrap();
            assert_eq!(reservation.live_allocations, 0);
            assert_eq!(reservation.remaining_allocations, 0);
            assert_eq!(reservation.remaining_request_bytes, 40);
            eprintln!("{READY}");
            std::io::stderr().flush().unwrap();
            let _ = unsafe { allocate(invocation_ptr, 0) };
            eprintln!("{RETURNED}");
            return;
        }
        for mode in ["published", "unpublished"] {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "codegen::native_jit::runtime::tests::p0_s1_r7_one_allocation_short_is_fatal_and_only_reserved_records_debit_live",
                    "--nocapture",
                ])
                .env(CHILD, mode)
                .output()
                .unwrap();
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(stderr.contains(READY), "{stderr}");
            assert!(!output.status.success(), "{stderr}");
            assert!(!stderr.contains(RETURNED), "{stderr}");
        }
    }

    #[test]
    fn private_profile_identity_refuses_before_arena_admission() {
        use crate::compiler::runtime_contract::RuntimeAbiIdentity;
        use crate::lir::types::{P0S1Failure, P0S1Profile};
        let runtime = context(vec![]);
        let before = runtime.snapshot();
        let mut invocation = NativeInvocationContext::unobserved(&runtime);
        let profile = P0S1Profile::single(0).unwrap();
        for wrong in [
            RuntimeAbiIdentity::native_jit_baseline_v1(),
            RuntimeAbiIdentity::synthetic_mismatch(),
        ] {
            assert_eq!(
                invocation.select_p0_s1(profile, &wrong),
                Err(P0S1Failure::RuntimeIdentity)
            );
            assert!(invocation.p0_s1.is_none());
            assert_eq!(runtime.snapshot(), before);
        }
        let mut corrupt = RuntimeAbiIdentity::private_p0_s1_v2();
        corrupt.corrupt_canonical_for_test();
        assert_eq!(
            invocation.select_p0_s1(profile, &corrupt),
            Err(P0S1Failure::RuntimeIdentity)
        );
        assert!(invocation.p0_s1.is_none());
        assert_eq!(runtime.snapshot(), before);
        invocation
            .select_p0_s1(profile, &RuntimeAbiIdentity::private_p0_s1_v2())
            .unwrap();
        assert!(invocation.p0_s1.is_some());
        let receipt = invocation.finish_p0_s1(0).unwrap();
        assert_eq!(receipt.published_roots, 0);
        invocation.finish().unwrap();
    }

    #[test]
    fn outer_drop_releases_one_child_ownership_and_preserves_its_root() {
        let inner_layout = ClosureLayoutId::from_u32(0);
        let outer_layout = ClosureLayoutId::from_u32(1);
        let mut runtime = context(vec![
            NativeRcDescriptor {
                payload_size: 0,
                payload_alignment: 1,
                payload: RcPayloadLayout::Closure(inner_layout),
                drop_glue: Some(empty_drop_glue),
            },
            NativeRcDescriptor {
                payload_size: std::mem::size_of::<*mut u8>(),
                payload_alignment: std::mem::align_of::<*mut u8>(),
                payload: RcPayloadLayout::Closure(outer_layout),
                drop_glue: Some(one_child_drop_glue),
            },
        ]);
        let mut invocation = NativeInvocationContext::unobserved(&runtime);
        let runtime_ptr = &mut *invocation as *mut NativeInvocationContext;
        let inner = unsafe { allocate(runtime_ptr, 0) };
        unsafe { publish(runtime_ptr, inner) };
        assert_eq!(runtime.register_root(inner as usize), Some(true));
        let outer = unsafe { allocate(runtime_ptr, 1) };
        unsafe { retain(runtime_ptr, inner) };
        unsafe { outer.cast::<*mut u8>().write(inner) };
        unsafe { publish(runtime_ptr, outer) };
        assert_eq!(runtime.register_root(outer as usize), Some(true));

        runtime.release_root(outer as usize);
        unsafe { record_invoke(runtime_ptr, inner) };
        runtime.release_root(inner as usize);

        let state = runtime.snapshot();
        assert_eq!(state.live_objects, 0);
        assert_eq!(state.live_roots, 0);
        assert_eq!(state.maximum_observed_drop_depth, 1);
        assert_eq!(
            state.events,
            vec![
                NormalizedOwnershipEvent::Allocate {
                    object: 0,
                    payload: RcPayloadLayout::Closure(inner_layout),
                },
                NormalizedOwnershipEvent::Publish { object: 0 },
                NormalizedOwnershipEvent::Allocate {
                    object: 1,
                    payload: RcPayloadLayout::Closure(outer_layout),
                },
                NormalizedOwnershipEvent::Retain { object: 0 },
                NormalizedOwnershipEvent::Publish { object: 1 },
                NormalizedOwnershipEvent::Release { object: 1 },
                NormalizedOwnershipEvent::DropBegin { object: 1 },
                NormalizedOwnershipEvent::ReleaseField {
                    parent: 1,
                    field: CaptureFieldId::from_u32(0),
                    child: 0,
                },
                NormalizedOwnershipEvent::Release { object: 0 },
                NormalizedOwnershipEvent::Free { object: 1 },
                NormalizedOwnershipEvent::Invoke { object: 0 },
                NormalizedOwnershipEvent::Release { object: 0 },
                NormalizedOwnershipEvent::DropBegin { object: 0 },
                NormalizedOwnershipEvent::Free { object: 0 },
            ]
        );
    }

    #[test]
    fn recursive_destruction_reports_hundreds_deep_native_stack_usage() {
        const DEPTH: usize = 256;
        let leaf_layout = ClosureLayoutId::from_u32(0);
        let node_layout = ClosureLayoutId::from_u32(1);
        let mut runtime = context(vec![
            NativeRcDescriptor {
                payload_size: 0,
                payload_alignment: 1,
                payload: RcPayloadLayout::Closure(leaf_layout),
                drop_glue: Some(empty_drop_glue),
            },
            NativeRcDescriptor {
                payload_size: std::mem::size_of::<*mut u8>(),
                payload_alignment: std::mem::align_of::<*mut u8>(),
                payload: RcPayloadLayout::Closure(node_layout),
                drop_glue: Some(one_child_drop_glue),
            },
        ]);
        runtime.set_debug_drop_depth_limit(Some(DEPTH));
        let mut invocation = NativeInvocationContext::unobserved(&runtime);
        let runtime_ptr = &mut *invocation as *mut NativeInvocationContext;
        let mut child = unsafe { allocate(runtime_ptr, 0) };
        unsafe { publish(runtime_ptr, child) };
        for _ in 1..DEPTH {
            let parent = unsafe { allocate(runtime_ptr, 1) };
            unsafe { parent.cast::<*mut u8>().write(child) };
            unsafe { publish(runtime_ptr, parent) };
            child = parent;
        }
        assert_eq!(runtime.register_root(child as usize), Some(true));
        runtime.release_root(child as usize);
        let state = runtime.snapshot();
        assert_eq!(state.live_objects, 0);
        assert_eq!(state.live_roots, 0);
        assert_eq!(state.maximum_observed_drop_depth, DEPTH);
    }

    #[test]
    fn drop_glue_releases_multiple_owned_fields_in_field_order() {
        let leaf_layout = ClosureLayoutId::from_u32(0);
        let parent_layout = ClosureLayoutId::from_u32(1);
        let mut runtime = context(vec![
            NativeRcDescriptor {
                payload_size: 0,
                payload_alignment: 1,
                payload: RcPayloadLayout::Closure(leaf_layout),
                drop_glue: Some(empty_drop_glue),
            },
            NativeRcDescriptor {
                payload_size: 2 * std::mem::size_of::<*mut u8>(),
                payload_alignment: std::mem::align_of::<*mut u8>(),
                payload: RcPayloadLayout::Closure(parent_layout),
                drop_glue: Some(two_child_drop_glue),
            },
        ]);
        let mut invocation = NativeInvocationContext::unobserved(&runtime);
        let runtime_ptr = &mut *invocation as *mut NativeInvocationContext;
        let first = unsafe { allocate(runtime_ptr, 0) };
        let second = unsafe { allocate(runtime_ptr, 0) };
        unsafe { publish(runtime_ptr, first) };
        unsafe { publish(runtime_ptr, second) };
        assert_eq!(runtime.register_root(first as usize), Some(true));
        assert_eq!(runtime.register_root(second as usize), Some(true));
        let parent = unsafe { allocate(runtime_ptr, 1) };
        unsafe { retain(runtime_ptr, first) };
        unsafe { retain(runtime_ptr, second) };
        unsafe { parent.cast::<*mut u8>().write(first) };
        unsafe { parent.cast::<*mut u8>().add(1).write(second) };
        unsafe { publish(runtime_ptr, parent) };
        assert_eq!(runtime.register_root(parent as usize), Some(true));

        runtime.release_root(parent as usize);
        runtime.release_root(first as usize);
        runtime.release_root(second as usize);

        let state = runtime.snapshot();
        let released_fields = state
            .events
            .iter()
            .filter_map(|event| match event {
                NormalizedOwnershipEvent::ReleaseField {
                    parent,
                    field,
                    child,
                } => Some((*parent, *field, *child)),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(
            released_fields,
            vec![
                (2, CaptureFieldId::from_u32(0), 0),
                (2, CaptureFieldId::from_u32(1), 1),
            ]
        );
        assert_eq!(state.live_objects, 0);
        assert_eq!(state.live_roots, 0);
    }
}

/// Private P0-S1-v1 status ABI. The output slot is untouched on every refusal.
/// Status numbers keep the existing bridge; their P0 meaning belongs to the
/// explicitly selected private profile, not a new general store protocol.
pub(crate) unsafe extern "C" fn p0_s1_call(
    invocation: *mut NativeInvocationContext,
    operation: i32,
    input: i64,
    output: *mut i64,
) -> i32 {
    use crate::lir::types::{P0S1Failure, P0S1Handle};
    if invocation.is_null() || output.is_null() {
        invariant_failure();
    }
    #[cfg(target_pointer_width="64")]
    if unsafe { &*invocation }.p0_s2.is_some() {
        let code=match operation { 0=>4,1=>5,3=>6,_=>-1 };
        return unsafe { p0_s2_context_call(invocation,code,input,0,0,output) };
    }
    let Some(store) = (unsafe { &mut *invocation }).p0_s1.as_mut() else {
        return P0S1Failure::SetupBudget.status();
    };
    let result = match operation {
        0 => store.new_zero(input).map(|h| h.encode() as i64),
        1 => P0S1Handle::decode(input as usize).and_then(|h| store.length(h)),
        3 => P0S1Handle::decode(input as usize)
            .and_then(|h| store.length(h).map(|_| h.encode() as i64)),
        _ => Err(P0S1Failure::InvalidOwner),
    };
    match result {
        Ok(value) => {
            unsafe { output.write(value) };
            0
        }
        Err(error) => error.status(),
    }
}

pub(crate) unsafe extern "C" fn p0_s1_drop(
    invocation: *mut NativeInvocationContext,
    owner: *mut u8,
) {
    if owner as usize & 1 == 0 {
        invariant_failure();
    }
    unsafe { release(invocation, owner) };
}

// Prepared S2 component and private context adapter; full source admission is held.
#[cfg(target_pointer_width = "64")]
#[path = "prepared_s2.rs"]
pub(crate) mod prepared_s2;

/// Registered R1 context adapter. NativeInvocationContext is not the R0
/// standalone owner: extract its owned preparation; never cast the context to it.
/// Host admission stays closed until complete source/caller/provider/U_N qualification.
/// # Safety
/// invocation, if nonnull, is an exclusive valid live context; output obeys the core helper contract.
pub(crate) unsafe extern "C" fn p0_s2_context_call(
    invocation: *mut NativeInvocationContext, operation: i32,
    a: i64, b: i64, c: i64, output: *mut i64,
) -> i32 {
    if invocation.is_null() { return crate::lir::types::P0S1Failure::RuntimeIdentity.status(); }
    #[cfg(all(test, target_pointer_width="64"))]
    if unsafe { &*invocation }.native_l1_control.is_some() {
        return unsafe { &mut *invocation }.l1_controlled_helper(operation, a, b, c, output);
    }
    #[cfg(target_pointer_width="64")]
    if let Some(owner)=unsafe { &mut *invocation }.p0_s2.as_mut() {
        return unsafe { prepared_s2::native_s2_call(std::ptr::from_mut(&mut owner.owner).cast(),operation,a,b,c,output) };
    }
    crate::lir::types::P0S1Failure::RuntimeIdentity.status()
}

#[cfg(target_pointer_width="64")]
impl NativeInvocationContext {
    /// Mechanism installation only. No source/caller/capture or complete U_N admission.
    #[cfg_attr(not(test), allow(dead_code))] // public S2 native admission is HELD; reached only from tests
    pub(crate) fn install_prepared_s2_core(&mut self, owner:prepared_s2::NativePreparedS2<'static>,
        identity:&crate::compiler::runtime_contract::RuntimeAbiIdentity)
        -> Result<(),crate::lir::types::P0S1Failure> {
        use crate::lir::types::P0S1Failure;
        if !identity.supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION)
            || self.p0_s1.is_some() || self.p0_s1_program.is_some() || self.p0_s2.is_some()
 {
            #[cfg(test)] if let Some(control) = self.native_l1_control {
                unsafe { control.as_ref() }.select(P0S1Failure::RuntimeIdentity.status());
            }
            return Err(P0S1Failure::RuntimeIdentity);
        }
        let runtime=unsafe {self.runtime.as_ref()};
        if unsafe {&*runtime.immortal_environments.get()}.iter()
            .any(|address| owner.ticket_domain_contains(*address)) {
            #[cfg(test)] if let Some(control) = self.native_l1_control {
                unsafe { control.as_ref() }.select(P0S1Failure::InvalidOwner.status());
            }
            return Err(P0S1Failure::InvalidOwner);
        }
        // Box allocation is before invocation entry and is explicitly outside
        // the old 648-byte local component envelope. No whole-program fit is
        // inferred from successful installation. Global allocator abort/OOM is
        // still an unqualified provider, as for the original boxed context.
        #[cfg(test)] if let Some(control) = self.native_l1_control {
            let control = unsafe { control.as_ref() };
            let layout = std::alloc::Layout::new::<NativeS2InvocationState>();
            let raw = control.acquire(super::runtime::l1_control::STATE_SITE, layout)?.cast::<NativeS2InvocationState>();
            unsafe { raw.as_ptr().write(NativeS2InvocationState { owner, capture: None, descriptor: None,
                deallocation_observer: None }); self.p0_s2 = Some(Box::from_raw(raw.as_ptr())); }
            return Ok(());
        }
        self.p0_s2=Some(Box::new(NativeS2InvocationState {
            owner, capture:None, descriptor:None,
            #[cfg(test)] deallocation_observer:None,
        }));Ok(())
    }
    #[cfg(test)] // public S2 native admission is HELD; reached only from tests
    pub(crate) fn finish_prepared_s2_core(&mut self)
        -> Result<prepared_s2::NativeS2Completion,crate::lir::types::P0S1Failure> {
        if self.prepared_s2_capture().is_some() { return Err(crate::lir::types::P0S1Failure::InvalidOwner); }
        self.p0_s2.take().map(|state| {
            if let Some(control) = self.native_l1_control {
                let control = unsafe { control.as_ref() };
                let raw = Box::into_raw(state);
                control.before_release(l1_control::STATE_SITE);
                let NativeS2InvocationState { owner, .. } = unsafe { raw.read() };
                unsafe { std::alloc::dealloc(raw.cast(), std::alloc::Layout::new::<NativeS2InvocationState>()); }
                control.released(l1_control::STATE_SITE, raw as usize);
                return owner.finish();
            }
            let NativeS2InvocationState { owner,.. }=*state;
            owner.finish()
        })
            .ok_or(crate::lir::types::P0S1Failure::RuntimeIdentity)
    }
}

#[cfg(all(test,target_pointer_width="64"))]
pub(crate) fn native_s2_context_cleanup_for_test(profile:crate::lir::types::P0S1Profile)
    -> (i32,prepared_s2::NativeS2Completion) {
    let descriptor=NativeS2CaptureDescriptor::scalar(ClosureLayoutId::from_u32(0));
    let runtime=Box::new(NativeRuntimeContext {
        descriptors:vec![descriptor.native_descriptor()].into_boxed_slice(),recursion_limit:Cell::new(DEFAULT_NATIVE_RECURSION_LIMIT),
        state:UnsafeCell::new(NativeRuntimeState::default()),objects:UnsafeCell::new(HashMap::new()),
        immortal_environments:UnsafeCell::new(HashSet::new()),freed_environments:UnsafeCell::new(HashSet::new()),
        _not_send_sync:PhantomData,
    });
    let owner=prepared_s2::NativePreparedS2::prepare(profile,[&[11,23,37,41],&[2,1,0,73]],4,4,descriptor)
        .unwrap_or_else(|(error,_)|panic!("context core preparation: {error}"));
    let mut context=NativeInvocationContext::unobserved(&runtime);
    context.install_prepared_s2_core(owner,&crate::compiler::runtime_contract::RuntimeAbiIdentity::private_p0_s1_v2()).unwrap();
    let mut arena=-923;
    assert_eq!(unsafe {p0_s1_call(&mut *context,0,4,&mut arena)},0);
    let mut scratch=-923;
    let status=unsafe {p0_s2_context_call(&mut *context,2,arena,4,0,&mut scratch)};
    assert_eq!(scratch,-923);
    unsafe {release(&mut *context,arena as usize as *mut u8)};
    let done=context.finish_prepared_s2_core().unwrap();context.finish().unwrap();
    assert_eq!(unsafe {&*runtime.state.get()}.live_objects,0);
    (status,done)
}

#[cfg(target_pointer_width="64")]
#[path="s2_capture.rs"]
mod s2_capture;
#[cfg(all(test,target_pointer_width="64"))]
pub(crate) use s2_capture::prepared_rc_activation_for_test;

// This current-layout reference includes the common L1 additions on both
// sides; the assertion isolates the nullable S2 owner pointer only. It is not
// a historical R9 size receipt or a complete native L1 allocation account.
#[cfg(all(test,target_pointer_width="64"))]
pub(super) fn native_s2_context_layout_for_test() -> (usize,usize,usize,usize) {
    #[allow(dead_code)]
    #[repr(C)]
    struct BeforeS2 {
        /// Fixed-layout fields accessed directly by generated prologues. Keep this
        /// first and expose offsets through the accessors below.
        recursion: NativeRecursionState,
        runtime: NonNull<NativeRuntimeContext>,
        observer: Option<NonNull<NativeCleanupObserverContext>>,
        fatal_evidence: Option<NonNull<NativeFatalEvidenceSink>>,
        p0_s1: Option<crate::lir::types::P0S1Store>,
        p0_s1_program: Option<NativeP0S1ProgramReservation>,
        native_l1_words: *mut i64,
        native_l1_captures: Option<l1_capture::PreparedCaptures>,
    #[cfg(all(test, target_pointer_width="64"))]
    native_l1_control: Option<NonNull<l1_control::NativeL1Control>>,
        _not_send_sync: PhantomData<Rc<()>>,
    }
    let before=std::mem::size_of::<BeforeS2>();
    let after=std::mem::size_of::<NativeInvocationContext>();
    assert_eq!(std::mem::size_of::<Option<Box<NativeS2InvocationState>>>(),std::mem::size_of::<usize>());
    assert_eq!(after,before+std::mem::size_of::<usize>());
    assert_eq!(std::mem::offset_of!(BeforeS2,recursion),std::mem::offset_of!(NativeInvocationContext,recursion));
    (before,after,std::mem::size_of::<NativeS2InvocationState>(),std::mem::align_of::<NativeS2InvocationState>())
}

#[cfg(all(test, target_pointer_width="64"))]
#[path="l1_capture.rs"]
mod l1_capture;
#[cfg(all(test, target_pointer_width="64"))]
#[path="l1_control.rs"]
pub(crate) mod l1_control;
// Outside the shared observer event protocol (which remains 1..=10).
// Only generated L1 test cleanup pads with an active L1 holder use this selector.
#[cfg(all(test, target_pointer_width="64"))]
pub(super) const L1_STATUS_BEFORE_CLEANUP: u32 = 0;

#[cfg(all(test, target_pointer_width = "64"))]
#[path = "s2q_w18_context_tests.rs"]
mod s2q_w18_tests;
