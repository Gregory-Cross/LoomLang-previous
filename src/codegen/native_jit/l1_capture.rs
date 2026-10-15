//! Test-only actual L1 descriptor/grant consumer; public L1 is still held.
use super::*;
use crate::lir::backend_legal::native_l1_plan::NativeL1SourcePlan;
use crate::lir::types::P0S1Failure;

struct Grant {
    descriptor: RcAllocationDescriptorId,
    base: Option<NonNull<u8>>,
    layout: Layout,
    active: Option<NonNull<u8>>,
    deallocated: bool,
    control: Option<NonNull<super::l1_control::NativeL1Control>>,
    site: usize,
}
impl Drop for Grant {
    fn drop(&mut self) {
        if let Some(base) = self.base.take() {
            let control = self.control.map(|pointer| unsafe { pointer.as_ref() });
            if let Some(control) = control { control.before_release(self.site); }
            unsafe { dealloc(base.as_ptr(), self.layout); }
            if let Some(control) = control { control.released(self.site, base.as_ptr() as usize); }
        }
        // Active grants belong to real ObjectRecords, discharged before this holder.
        assert!(self.active.is_none(), "native L1 active capture lost its runtime owner");
    }
}
pub(super) struct PreparedCaptures {
    grants: Vec<Grant>, first_status: i32,
    sequence_cleanup_status: Option<i32>, sequence_cleanup_calls: usize,
}

impl NativeInvocationContext {
    pub(crate) fn prepare_l1_captures(&mut self, plan: &NativeL1SourcePlan)
        -> Result<(usize, usize), P0S1Failure> {
        if self.native_l1_captures.is_some() || self.p0_s2.is_some()
            || self.p0_s1.is_some() || self.p0_s1_program.is_some() {
            return Err(P0S1Failure::RuntimeIdentity);
        }
        let runtime = unsafe { self.runtime.as_ref() };
        if unsafe { &*runtime.objects.get() }.len() != 0
            || unsafe { &*runtime.state.get() }.live_objects != 0 {
            return Err(P0S1Failure::RuntimeIdentity);
        }
        // This test entrance reserves before any task/root/native activation.
        // Hash-table allocation details and the caller/artifact remain unqualified.
        let count = plan.capture_descriptors.len();
        unsafe { &mut *runtime.objects.get() }.try_reserve(count)
            .map_err(|_| P0S1Failure::Allocation)?;
        unsafe { &mut *runtime.freed_environments.get() }.try_reserve(count)
            .map_err(|_| P0S1Failure::Allocation)?;
        unsafe { &mut *runtime.state.get() }.events.try_reserve(32_768)
            .map_err(|_| P0S1Failure::Allocation)?;
        // Repeated test calls retain event history. Count the actual capacity,
        // including the larger second-call reservation, before native entry.
        let event_bytes = unsafe { &*runtime.state.get() }.events.capacity()
            .checked_mul(std::mem::size_of::<NormalizedOwnershipEvent>())
            .ok_or(P0S1Failure::RequestOverflow)?;
        if event_bytes > 2_097_152 { return Err(P0S1Failure::SetupBudget); }
        let mut grants = Vec::new();
        grants.try_reserve_exact(count).map_err(|_| P0S1Failure::Allocation)?;
        let mut requests = grants.capacity().checked_mul(std::mem::size_of::<Grant>())
            .ok_or(P0S1Failure::RequestOverflow)?;
        let mut work = 0usize;
        // Validate all descriptors before the first raw capture acquisition.
        for &id in &plan.capture_descriptors {
            let descriptor = runtime.descriptors.get(id.as_u32() as usize)
                .ok_or(P0S1Failure::RuntimeIdentity)?;
            if descriptor.drop_glue.is_none() || !matches!(descriptor.payload, RcPayloadLayout::Closure(_)) {
                return Err(P0S1Failure::RuntimeIdentity);
            }
            let layout = rc_program_allocation_layout(*descriptor).ok_or(P0S1Failure::RequestOverflow)?;
            requests = requests.checked_add(layout.size()).ok_or(P0S1Failure::RequestOverflow)?;
            work = work.checked_add(layout.size().div_ceil(8) + 4 + descriptor.payload_size.div_ceil(8))
                .ok_or(P0S1Failure::RequestOverflow)?;
        }
        // Independent component envelope, checked before acquiring the grants.
        if requests > 4096 || work > 1024 { return Err(P0S1Failure::SetupBudget); }
        self.native_l1_captures = Some(PreparedCaptures { grants, first_status: 0,
            sequence_cleanup_status: None, sequence_cleanup_calls: 0 });
        for (ordinal, &descriptor) in plan.capture_descriptors.iter().enumerate() {
            let layout = rc_program_allocation_layout(runtime.descriptors[descriptor.as_u32() as usize])
                .ok_or(P0S1Failure::RequestOverflow)?;
            let site = super::l1_control::CAPTURE_SITE + ordinal;
            let acquired = if let Some(control) = self.native_l1_control {
                unsafe { control.as_ref() }.acquire(site, layout)
            } else { NonNull::new(unsafe { alloc_zeroed(layout) }).ok_or(P0S1Failure::Allocation) };
            let Ok(base) = acquired else {
                self.l1_fix_status(P0S1Failure::Allocation.status());
                return Err(P0S1Failure::Allocation);
            };
            self.native_l1_captures.as_mut().unwrap().grants.push(
                Grant { descriptor, base: Some(base), layout, active: None, deallocated: false, control: self.native_l1_control, site });
        }
        Ok((requests, work))
    }

    pub(super) fn allocate_prepared_l1_capture(&mut self, id: u32) -> Result<*mut u8, P0S1Failure> {
        let runtime_pointer = self.runtime;
        let runtime = unsafe { runtime_pointer.as_ref() };
        let holder = self.native_l1_captures.as_mut().ok_or(P0S1Failure::RuntimeIdentity)?;
        if holder.first_status != 0 { return Err(P0S1Failure::Allocation); }
        let grant = holder.grants.iter_mut().find(|grant| grant.descriptor.as_u32() == id && grant.base.is_some())
            .ok_or(P0S1Failure::InvalidOwner)?;
        let descriptor = runtime.descriptors[id as usize];
        let offset = align_up_usize(std::mem::size_of::<RcHeader>() + std::mem::size_of::<usize>(),
            descriptor.payload_alignment).ok_or(P0S1Failure::RequestOverflow)?;
        if rc_program_allocation_layout(descriptor) != Some(grant.layout) { return Err(P0S1Failure::RuntimeIdentity); }
        let base = grant.base.ok_or(P0S1Failure::InvalidOwner)?;
        let payload = unsafe { base.as_ptr().add(offset) };
        let address = payload as usize;
        let objects = unsafe { &mut *runtime.objects.get() };
        let freed = unsafe { &*runtime.freed_environments.get() };
        let state = unsafe { &mut *runtime.state.get() };
        if objects.len() == objects.capacity() || objects.contains_key(&address)
            || freed.len() == freed.capacity() || state.events.capacity().saturating_sub(state.events.len()) < 5
            || unsafe { &*runtime.immortal_environments.get() }.contains(&address) {
            return Err(P0S1Failure::RuntimeIdentity);
        }
        let object = state.next_object_ordinal;
        let next = object.checked_add(1).ok_or(P0S1Failure::RequestOverflow)?;
        let live = state.live_objects.checked_add(1).ok_or(P0S1Failure::RequestOverflow)?;
        // Every fallible check precedes take-once custody transfer/publication.
        let base = grant.base.take().ok_or(P0S1Failure::InvalidOwner)?;
        let header = base.cast::<RcHeader>();
        unsafe {
            header.as_ptr().write(RcHeader { strong_count: 1, descriptor: id, object, runtime: runtime_pointer.as_ptr() });
            payload.sub(std::mem::size_of::<usize>()).cast::<usize>().write_unaligned(offset);
        }
        if objects.insert(address, ObjectRecord { base, allocation: grant.layout, header, object,
            state: ObjectState::AllocatedUnpublished, p0_s1_reserved: false }).is_some() { invariant_failure(); }
        unsafe { &mut *runtime.freed_environments.get() }.remove(&address);
        state.next_object_ordinal = next; state.live_objects = live;
        state.events.push(NormalizedOwnershipEvent::Allocate { object, payload: descriptor.payload });
        grant.active = NonNull::new(payload);
        Ok(payload)
    }

    pub(super) fn l1_capture_active(&self, environment: *mut u8) -> bool {
        self.native_l1_captures.as_ref().is_some_and(|holder|
            holder.grants.iter().any(|grant| grant.active.is_some_and(|active| active.as_ptr() == environment)))
    }
    pub(super) fn l1_capture_deallocated(&mut self, environment: *mut u8) {
        if let Some(holder) = self.native_l1_captures.as_mut() {
            if let Some(grant) = holder.grants.iter_mut().find(|grant|
                grant.active.is_some_and(|active| active.as_ptr() == environment)) {
                if let Some(control) = grant.control {
                    let control = unsafe { control.as_ref() };
                    control.released(grant.site, control.records.get()[grant.site].identity);
                }
                grant.active = None; grant.deallocated = true;
            }
        }
    }
    pub(super) fn l1_capture_release_entered(&mut self, environment: *mut u8) {
        if let Some(holder) = &self.native_l1_captures {
            if let Some(grant) = holder.grants.iter().find(|grant|
                grant.active.is_some_and(|active| active.as_ptr() == environment)) {
                if let Some(control) = grant.control { unsafe { control.as_ref() }.before_release(grant.site); }
            }
        }
    }
    pub(crate) fn l1_fix_status(&mut self, status: i32) {
        if let Some(control) = self.native_l1_control { unsafe { control.as_ref() }.select(status); }
        if let Some(holder) = self.native_l1_captures.as_mut() {
            if holder.first_status == 0 { holder.first_status = status; }
        }
    }
    pub(crate) fn finish_l1_captures(&mut self, status: i32) -> Result<usize, P0S1Failure> {
        let leaked_success = status == 0 && self.native_l1_captures.as_ref().is_some_and(|holder|
            holder.grants.iter().any(|grant| !grant.deallocated));
        if leaked_success { self.l1_fix_status(P0S1Failure::InvalidOwner.status()); }
        self.l1_fix_status(status); // selected before any fallback discharge
        let mut count = 0;
        loop {
            let active = self.native_l1_captures.as_ref().and_then(|holder|
                holder.grants.iter().find_map(|grant| grant.active));
            let Some(environment) = active else { break; };
            let state = unsafe { &*self.runtime.as_ref().objects.get() }
                .get(&(environment.as_ptr() as usize)).map(|record| record.state)
                .ok_or(P0S1Failure::InvalidOwner)?;
            match state {
                ObjectState::Published => unsafe { release(self, environment.as_ptr()); },
                ObjectState::AllocatedUnpublished => unsafe { destroy_unpublished(self, environment.as_ptr()); },
                ObjectState::Dropping => return Err(P0S1Failure::InvalidOwner),
            }
            count += 1;
        }
        let holder = self.native_l1_captures.take().ok_or(P0S1Failure::RuntimeIdentity)?;
        if leaked_success || (status == 0 && count != 0) {
            return Err(P0S1Failure::InvalidOwner);
        }
        Ok(holder.grants.iter().filter(|grant| grant.deallocated).count())
    }
    /// # Safety
    /// The controller must outlive this synchronous context and all its owners.
    pub(crate) unsafe fn l1_set_control(&mut self, control: Option<&super::l1_control::NativeL1Control>) {
        self.native_l1_control = control.map(NonNull::from);
    }
    pub(crate) fn l1_words_for_call(&mut self, words: *mut i64) {
        self.native_l1_words = words;
    }
    pub(crate) fn l1_runtime_census(&self) -> (usize, usize, usize) {
        let runtime = unsafe { self.runtime.as_ref() };
        (unsafe { &*runtime.objects.get() }.capacity(),
            unsafe { &*runtime.freed_environments.get() }.capacity(),
            unsafe { &*runtime.state.get() }.events.capacity())
    }
    pub(crate) fn l1_ticket_census(&self) -> (usize, usize, usize) {
        self.p0_s2.as_ref().unwrap().owner.ticket_census_for_test()
    }
    pub(crate) fn l1_prepare_context_drop(&mut self) {
        if self.native_l1_captures.is_some() || self.p0_s2.is_some() {
            self.l1_fix_status(crate::lir::types::p0_s2::P0S2Failure::UndischargedOwner.status());
        }
    }
    pub(crate) fn l1_selected_status(&self) -> i32 {
        self.native_l1_captures.as_ref().map_or(0, |holder| holder.first_status)
    }
    pub(super) fn l1_sequence_cleanup_entered(&mut self) {
        if let Some(holder) = self.native_l1_captures.as_mut() {
            holder.sequence_cleanup_status.get_or_insert(holder.first_status);
            holder.sequence_cleanup_calls += 1;
        }
    }
    pub(crate) fn l1_sequence_cleanup_census(&self) -> (Option<i32>, usize) {
        self.native_l1_captures.as_ref().map_or((None, 0), |holder|
            (holder.sequence_cleanup_status, holder.sequence_cleanup_calls))
    }
    pub(crate) fn l1_block_ordinary_allocation(&mut self) -> Option<usize> {
        let state = unsafe { &mut *self.runtime.as_ref().state.get() };
        state.allocations_before_failure.replace(0)
    }
    pub(crate) fn l1_restore_ordinary_allocation(&mut self, previous: Option<usize>) {
        unsafe { &mut *self.runtime.as_ref().state.get() }.allocations_before_failure = previous;
    }
}

impl NativeInvocationContext {
    /// # Safety
    /// Runtime and controller must remain live until the returned box is dropped.
    /// The caller must retain the controller through every prefix/terminal edge.
    pub(crate) unsafe fn l1_context_for_test(runtime: &NativeRuntimeContext,
        control: Option<&super::l1_control::NativeL1Control>) -> Result<Box<Self>, P0S1Failure> {
        let Some(control) = control else { return Ok(Self::unobserved(runtime)); };
        let raw = control.acquire(super::l1_control::CONTEXT_SITE, Layout::new::<Self>())?.cast::<Self>();
        unsafe {
            raw.as_ptr().write(Self { recursion: NativeRecursionState { limit: runtime.recursion_limit.get(),
                ..NativeRecursionState::default() }, runtime: NonNull::from(runtime), observer: None,
                fatal_evidence: None, p0_s1: None, p0_s1_program: None, native_l1_words: std::ptr::null_mut(),
                native_l1_captures: None, native_l1_control: Some(NonNull::from(control)), p0_s2: None,
                _not_send_sync: PhantomData });
            Ok(Box::from_raw(raw.as_ptr()))
        }
    }
    /// # Safety
    /// Observer must outlive every emitted callback and this context's disposal.
    pub(crate) unsafe fn l1_observer_for_call(&mut self, observer: &mut NativeCleanupObserverContext) {
        self.observer = Some(NonNull::from(observer));
    }
    pub(super) fn l1_controlled_helper(&mut self, operation: i32, mut a: i64, b: i64, c: i64, output: *mut i64) -> i32 {
        use super::l1_control::WordMutation;
        let control = unsafe { self.native_l1_control.unwrap().as_ref() };
        control.helper_calls.set(control.helper_calls.get().checked_add(1).expect("finite helper ledger"));
        if !control.mutation_reached.get() {
            match control.cuts.words {
                WordMutation::Foreign if matches!(operation, 1 | 2 | 5 | 6) => {
                    a = 1; control.mutation_reached.set(true);
                }
                WordMutation::Stale if matches!(operation, 2 | 5 | 6) => {
                    if let Some(retired) = control.retired_word.get() { a = retired; control.mutation_reached.set(true); }
                }
                WordMutation::Replay if operation == 6 => {
                    // A previous callback retired this word and returned
                    // success. The generated caller now owns its live successor.
                    if let Some(retired) = control.retired_word.get() {
                        assert_ne!(a, retired, "replay requires the caller's installed successor");
                        a = retired; control.mutation_reached.set(true);
                    }
                }
                _ => {}
            }
        }
        let owner = &mut self.p0_s2.as_mut().expect("controlled helper has prepared owner").owner;
        let pointer = std::ptr::from_mut(owner).cast();
        let status = unsafe { super::prepared_s2::native_s2_call(pointer, operation, a, b, c, output) };
        if status == 0 && operation == 6 {
            // Return the successor normally; replay is deferred to a later
            // generated take callback, before that callback commits anything.
            control.retired_word.set(Some(a));
        }
        if status != 0 { self.l1_fix_status(status); }
        status
    }
}
