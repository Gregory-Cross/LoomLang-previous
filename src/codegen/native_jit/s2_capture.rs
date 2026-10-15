//! Consume one secured scalar capture through the actual native RC runtime.
//! Source execution/complete U_N admission remains closed at the artifact.
use super::{NativeInvocationContext, NativeS2CaptureDescriptor,
    RcHeader, ObjectRecord, ObjectState, NormalizedOwnershipEvent,
    rc_program_allocation_layout, release, destroy_unpublished};
use crate::lir::backend_legal::BackendLegalLirModule;
use crate::lir::ids::LirFunctionId;
#[cfg(test)]
use super::{NativeRuntimeContext,publish,private_copy_only_drop_glue};
use crate::lir::types::P0S1Failure;
use crate::lir::types::p0_s2::P0S2Failure;
use std::ptr::NonNull;

// Test-local receipt recorded immediately after the actual std::alloc::dealloc
// returns. No event/log allocation, raw-core trace transfer or global hook.
#[cfg(test)]
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct CaptureDeallocationObservation {
    base: NonNull<u8>,
    allocation: std::alloc::Layout,
    calls: usize,
}

impl NativeInvocationContext {
    pub(super) fn prepared_s2_capture(&self) -> Option<NonNull<u8>> {
        self.p0_s2.as_ref().and_then(|state|state.capture)
    }

    #[cfg(test)]
    pub(super) fn observe_prepared_capture_deallocation(&self,base:NonNull<u8>,allocation:std::alloc::Layout) {
        let Some(observer)=self.p0_s2.as_ref().and_then(|state|state.deallocation_observer) else {return;};
        let observer=unsafe {observer.as_ref()};
        let mut observation=observer.get();
        if observation.base!=base {return;}
        assert_eq!(observation.allocation,allocation);
        observation.calls=observation.calls.checked_add(1).unwrap();
        observer.set(observation);
    }

    /// Mechanism binding only. The source plan does not supply complete fit or
    /// caller/profile/provider authority; public S2 invocation remains held.
    /// # Safety
    /// The runtime must stay alive at its current address until this context and
    /// capture are disposed, in one exclusive synchronous scope. No escape/replay.
    #[cfg_attr(not(test), allow(dead_code))] // public S2 native admission is HELD; reached only from tests
    pub(crate) unsafe fn bind_prepared_s2_capture(&mut self, source:&BackendLegalLirModule,
        entry:LirFunctionId) -> Result<(),P0S2Failure> {
        if self.p0_s2.as_ref().is_none_or(|state|state.descriptor.is_some() || state.capture.is_some()) { return Err(P0S1Failure::RuntimeIdentity.into()); }
        let plans=source.native_s2_plans().map_err(|_| P0S1Failure::RuntimeIdentity)?;
        let plan=plans.iter().find(|plan| plan.entry==entry)
            .ok_or(P0S1Failure::RuntimeIdentity)?;
        let descriptor=NativeS2CaptureDescriptor::scalar(plan.capture_layout).native_descriptor();
        let runtime=unsafe {self.runtime.as_ref()};
        let actual=runtime.descriptors.get(plan.descriptor.as_u32() as usize)
            .ok_or(P0S1Failure::RuntimeIdentity)?;
        if actual.payload!=descriptor.payload || actual.payload_size!=8
            || actual.payload_alignment!=8 || actual.drop_glue.is_none()
            || !source.private_copy_only_rc_layout(plan.capture_layout) {
            return Err(P0S1Failure::RuntimeIdentity.into());
        }
        let objects=unsafe {&*runtime.objects.get()};
        let freed=unsafe {&*runtime.freed_environments.get()};
        let state=unsafe {&*runtime.state.get()};
        // The five local events are Allocate, Publish, Release, DropBegin, Free.
        // Full generated-program event/callee/stack qualification is separate.
        if !objects.is_empty() || state.live_objects!=0 || objects.capacity()==0
            || freed.capacity().saturating_sub(freed.len())<1
            || state.events.capacity().saturating_sub(state.events.len())<5
            || state.current_drop_depth!=0
            || state.debug_drop_depth_limit.is_some_and(|limit|limit<1) {
            return Err(P0S1Failure::RuntimeIdentity.into());
        }
        self.p0_s2.as_ref().unwrap().owner.capture_for_runtime()?;
        // The artifact emitter installed glue through its owned mutable runtime
        // before sharing it. Binding checks the retained scalar class and the
        // installed presence; it never writes the immutable descriptor table.
        self.p0_s2.as_mut().unwrap().descriptor=Some(plan.descriptor);
        Ok(())
    }

    pub(super) fn allocate_prepared_s2_capture(&mut self, descriptor_id:u32)
        -> Result<*mut u8,P0S2Failure> {
        if self.p0_s2.as_ref().and_then(|state|state.descriptor).map(|id|id.as_u32())!=Some(descriptor_id)
            || self.prepared_s2_capture().is_some() {
            return Err(P0S2Failure::PreparedShape);
        }
        let owner=&self.p0_s2.as_ref().ok_or(P0S1Failure::RuntimeIdentity)?.owner;
        let (base,allocation)=owner.capture_for_runtime()?;
        let runtime_pointer=self.runtime.as_ptr();
        let runtime=unsafe {self.runtime.as_ref()};
        let descriptor=runtime.descriptors.get(descriptor_id as usize).copied()
            .ok_or(P0S1Failure::RuntimeIdentity)?;
        let expected=rc_program_allocation_layout(descriptor).ok_or(P0S1Failure::RequestOverflow)?;
        let offset=std::mem::size_of::<RcHeader>().checked_add(std::mem::size_of::<usize>())
            .ok_or(P0S1Failure::RequestOverflow)?;
        let address=(base.as_ptr() as usize).checked_add(offset).ok_or(P0S1Failure::RequestOverflow)?;
        address.checked_add(8).ok_or(P0S1Failure::RequestOverflow)?;
        if allocation!=expected || allocation.size()!=40 || allocation.align()!=8
            || offset!=32 || base.as_ptr() as usize % 8!=0
            || descriptor.payload_size!=8 || descriptor.payload_alignment!=8 {
            return Err(P0S2Failure::PreparedShape);
        }
        let objects=unsafe {&mut *runtime.objects.get()};
        let freed=unsafe {&mut *runtime.freed_environments.get()};
        let state=unsafe {&mut *runtime.state.get()};
        if objects.capacity().saturating_sub(objects.len())<1
            || objects.contains_key(&address)
            || freed.capacity().saturating_sub(freed.len())<1
            || state.events.capacity().saturating_sub(state.events.len())<5
            || unsafe {&*runtime.immortal_environments.get()}.contains(&address) {
            return Err(P0S1Failure::RuntimeIdentity.into());
        }
        let object=state.next_object_ordinal;
        let next=object.checked_add(1).ok_or(P0S1Failure::RequestOverflow)?;
        let live=state.live_objects.checked_add(1).ok_or(P0S1Failure::RequestOverflow)?;
        // All recoverable checks precede take-once transfer and initialization.
        let grant=self.p0_s2.as_mut().unwrap().owner.take_capture_for_runtime()?;
        let (actual_base,actual_layout)=grant.into_runtime_parts();
        // Peek/take share the same field, with no intervening operation. The
        // transferred grant itself supplies the saved allocation and addresses.
        let base=actual_base;
        let allocation=actual_layout;
        let address=base.as_ptr() as usize+offset;
        let header=base.cast::<RcHeader>();
        let payload=unsafe {base.as_ptr().add(offset)};
        unsafe {
            // Five zeroed words + three header + one offset + one later scalar
            // store = the existing ten reserved RC initialization words.
            std::ptr::write_bytes(base.as_ptr(),0,allocation.size());
            header.as_ptr().write(RcHeader {strong_count:1,descriptor:descriptor_id,object,
                runtime:runtime_pointer});
            payload.sub(std::mem::size_of::<usize>()).cast::<usize>().write_unaligned(offset);
        }
        let previous=objects.insert(address,ObjectRecord {base,allocation,header,object,
            state:ObjectState::AllocatedUnpublished,p0_s1_reserved:false});
        if previous.is_some() { super::invariant_failure(); }
        freed.remove(&address);
        state.next_object_ordinal=next;state.live_objects=live;
        state.events.push(NormalizedOwnershipEvent::Allocate {object,payload:descriptor.payload});
        self.p0_s2.as_mut().unwrap().capture=NonNull::new(payload);
        Ok(payload)
    }

    pub(super) fn forget_prepared_s2_capture(&mut self, environment:*mut u8) {
        if self.prepared_s2_capture().map(|pointer|pointer.as_ptr())==Some(environment) {
            self.p0_s2.as_mut().unwrap().capture=None;
        }
    }
}

impl Drop for NativeInvocationContext {
    fn drop(&mut self) {
        #[cfg(test)]
        if self.native_l1_captures.is_some() {
            let status = crate::lir::types::p0_s2::P0S2Failure::UndischargedOwner.status();
            self.l1_fix_status(status);
            let status = self.native_l1_control.map_or(status, |control| {
                let selected = unsafe { control.as_ref() }.first_status.get();
                if selected == 0 { status } else { selected }
            });
            self.finish_l1_captures(status).unwrap_or_else(|_| super::invariant_failure());
            self.native_l1_words = std::ptr::null_mut();
        }
        #[cfg(test)] if self.native_l1_control.is_some() && self.p0_s2.is_some() {
            self.finish_prepared_s2_core().unwrap_or_else(|_| super::invariant_failure());
        }
        let Some(environment)=self.prepared_s2_capture() else {return;};
        let state=unsafe {&*self.runtime.as_ref().objects.get()}
            .get(&(environment.as_ptr() as usize)).map(|record|record.state)
            .unwrap_or_else(||super::invariant_failure());
        match state {
            ObjectState::Published => unsafe {release(self,environment.as_ptr())},
            ObjectState::AllocatedUnpublished => unsafe {destroy_unpublished(self,environment.as_ptr())},
            ObjectState::Dropping => super::invariant_failure(),
        }
        // The prepared backing/ticket fields drop after this real RC discharge.
    }
}

#[cfg(test)]
pub(crate) fn prepared_rc_activation_for_test(source:&BackendLegalLirModule,entry:LirFunctionId,
    profile:crate::lir::types::P0S1Profile, mode:u8) {
    let layout=super::native_s2_context_layout_for_test();
    eprintln!("S2b-R3 context_without_s2={} context={} state_box_request={} state_box_alignment={}",
        layout.0,layout.1,layout.2,layout.3);
    let plan=source.native_s2_plans().unwrap().into_iter().find(|plan|plan.entry==entry).unwrap();
    let mut runtime=Box::new(NativeRuntimeContext::from_module(source));
    // Real mutable ownership, before any shared-derived invocation pointer.
    runtime.install_drop_glue(plan.descriptor,private_copy_only_drop_glue);
    if mode!=3 {
        unsafe {&mut *runtime.objects.get()}.try_reserve(1).unwrap();
        unsafe {&mut *runtime.freed_environments.get()}.try_reserve(1).unwrap();
        unsafe {&mut *runtime.state.get()}.events.try_reserve(5).unwrap();
    }
    let metadata=(unsafe {&*runtime.objects.get()}.capacity(),
        unsafe {&*runtime.freed_environments.get()}.capacity(),
        unsafe {&*runtime.state.get()}.events.capacity());
    let descriptor=NativeS2CaptureDescriptor::scalar(plan.capture_layout);
    let owner=super::prepared_s2::NativePreparedS2::prepare(profile,
        [&[11,23,37,41],&[2,1,0,73]],4,4,descriptor).unwrap_or_else(|(e,_)|panic!("{e}"));
    let original=owner.capture_for_runtime().unwrap();
    let deallocation=std::cell::Cell::new(CaptureDeallocationObservation {
        base:original.0, allocation:original.1, calls:0,
    });
    let mut context=NativeInvocationContext::unobserved(&runtime);
    context.install_prepared_s2_core(owner,
        &crate::compiler::runtime_contract::RuntimeAbiIdentity::private_p0_s1_v2()).unwrap();
    // Borrowed observer never escapes this synchronous fixture. It lives until
    // after every context/owner terminal, and only as_ref accesses its Cell.
    context.p0_s2.as_mut().unwrap().deallocation_observer=Some(NonNull::from(&deallocation));
    if mode==3 {
        assert_eq!(unsafe {context.bind_prepared_s2_capture(source,entry)},Err(P0S1Failure::RuntimeIdentity.into()));
        assert_eq!(context.p0_s2.as_ref().unwrap().owner.capture_for_runtime().unwrap(),original);
        assert_eq!(unsafe {&*runtime.state.get()}.live_objects,0);
        let done=context.finish_prepared_s2_core().unwrap();
        assert!(!done.capture_activated);context.finish().unwrap();
        assert_eq!(deallocation.get().calls,0);return;
    }
    unsafe {context.bind_prepared_s2_capture(source,entry)}.unwrap();
    // Ordinary allocation would refuse; secured construction must not enter it.
    unsafe {&mut *runtime.state.get()}.allocations_before_failure=Some(0);
    let environment=unsafe {super::allocate(&mut *context,plan.descriptor.as_u32())};
    assert!(!environment.is_null());
    let (object,header)={
        let record=unsafe {&*runtime.objects.get()}.get(&(environment as usize)).unwrap();
        assert_eq!((record.base,record.allocation),original);
        assert_eq!(record.state,ObjectState::AllocatedUnpublished);
        assert!(!record.p0_s1_reserved);
        (record.object,record.header)
    };
    assert_eq!(environment as usize,original.0.as_ptr() as usize+32);
    let header=unsafe {header.as_ref()};
    assert_eq!((header.strong_count,header.descriptor),(1,plan.descriptor.as_u32()));
    assert_eq!(header.runtime,runtime.as_ref() as *const _ as *mut _);
    assert_eq!(unsafe {environment.sub(8).cast::<usize>().read_unaligned()},32);
    assert_eq!(unsafe {environment.cast::<i64>().read()},0);
    assert_eq!(unsafe {&*runtime.state.get()}.allocations_before_failure,Some(0));
    assert_eq!(context.finish_prepared_s2_core().err(),Some(P0S1Failure::InvalidOwner));
    if mode==2 {
        drop(context); // actual unpublished destruction, then backing disposal
        assert_eq!(unsafe {&*runtime.state.get()}.live_objects,0);
        assert!(unsafe {&*runtime.objects.get()}.is_empty());
        assert_eq!(unsafe {&*runtime.state.get()}.events.as_slice(),[
            NormalizedOwnershipEvent::Allocate {object,payload:descriptor.payload},
            NormalizedOwnershipEvent::Free {object},
        ]);
    } else {
        // Actual scalar capture write and native publication, not a fake header.
        unsafe {environment.cast::<i64>().write(4);publish(&mut *context,environment)};
        assert_eq!(unsafe {environment.cast::<i64>().read()},4);
        if mode==4 {
            let mut arena=-923;
            assert_eq!(unsafe {super::p0_s1_call(&mut *context,0,4,&mut arena)},0);
            let mut scratch=-923;
            assert_eq!(unsafe {super::p0_s2_context_call(&mut *context,2,arena,4,0,&mut scratch)},
                P0S2Failure::Index.status());
            assert_eq!(scratch,-923);
            unsafe {release(&mut *context,arena as usize as *mut u8)};
        }
        if mode==1 {drop(context);} else {
            unsafe {release(&mut *context,environment)};
            let done=context.finish_prepared_s2_core().unwrap();
            assert!(done.capture_activated);assert_eq!(done.first_failure,if mode==4 {Some(P0S2Failure::Index)} else {None});
            let roots=if mode==4 {3} else {2};
            assert_eq!((done.store.published_roots,done.store.released_roots,done.store.live_roots),(roots,roots,0));
            assert_eq!(done.store.backing_allocations,done.store.backing_deallocations);
            context.finish().unwrap();drop(context);
        }
        let state=unsafe {&*runtime.state.get()};
        assert_eq!(state.live_objects,0);assert_eq!(state.current_drop_depth,0);
        assert_eq!(state.maximum_observed_drop_depth,1);
        assert_eq!(state.events.as_slice(),[
            NormalizedOwnershipEvent::Allocate {object,payload:descriptor.payload},
            NormalizedOwnershipEvent::Publish {object},
            NormalizedOwnershipEvent::Release {object},
            NormalizedOwnershipEvent::DropBegin {object},
            NormalizedOwnershipEvent::Free {object},
        ]);
        assert!(unsafe {&*runtime.objects.get()}.is_empty());
        assert!(unsafe {&*runtime.freed_environments.get()}.contains(&(environment as usize)));
    }
    assert_eq!(deallocation.get(),CaptureDeallocationObservation {
        base:original.0, allocation:original.1, calls:1,
    });
    assert_eq!((unsafe {&*runtime.objects.get()}.capacity(),
        unsafe {&*runtime.freed_environments.get()}.capacity(),
        unsafe {&*runtime.state.get()}.events.capacity()),metadata);
    assert_eq!(unsafe {&*runtime.state.get()}.allocations_before_failure,Some(0));
}
