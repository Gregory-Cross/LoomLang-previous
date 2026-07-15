use crate::lir::backend_legal::BackendLegalLirModule;
use crate::lir::ids::ClosureLayoutId;
use std::alloc::{Layout, alloc_zeroed, dealloc};
use std::cell::UnsafeCell;
use std::collections::{HashMap, HashSet};
use std::marker::PhantomData;
use std::ptr::NonNull;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeRcDescriptor {
    pub payload_size: usize,
    pub payload_alignment: usize,
    pub layout: ClosureLayoutId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NormalizedOwnershipEvent {
    Allocate {
        object: u32,
        layout: ClosureLayoutId,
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
    fail_next_allocation: bool,
    next_object_ordinal: u32,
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
}

/// Opaque, artifact-owned state passed through the backend-only native ABI.
/// All mutation occurs on the artifact's single host thread.
pub(crate) struct NativeRuntimeContext {
    descriptors: Box<[NativeRcDescriptor]>,
    state: UnsafeCell<NativeRuntimeState>,
    objects: UnsafeCell<HashMap<usize, ObjectRecord>>,
    immortal_environments: UnsafeCell<HashSet<usize>>,
    _not_send_sync: PhantomData<Rc<()>>,
}

impl NativeRuntimeContext {
    pub(crate) fn from_module(module: &BackendLegalLirModule) -> Self {
        let descriptors = module
            .descriptors
            .iter()
            .map(|(_, descriptor)| NativeRcDescriptor {
                payload_size: descriptor.payload_size as usize,
                payload_alignment: descriptor.payload_alignment as usize,
                layout: descriptor.layout,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Self {
            descriptors,
            state: UnsafeCell::new(NativeRuntimeState::default()),
            objects: UnsafeCell::new(HashMap::new()),
            immortal_environments: UnsafeCell::new(HashSet::new()),
            _not_send_sync: PhantomData,
        }
    }

    pub(crate) fn snapshot(&self) -> NativeRuntimeState {
        unsafe { (&*self.state.get()).clone() }
    }

    pub(crate) fn fail_next_allocation(&self) {
        unsafe { (*self.state.get()).fail_next_allocation = true };
    }

    pub(crate) fn register_immortal(&self, address: usize) {
        unsafe { &mut *self.immortal_environments.get() }.insert(address);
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

    pub(crate) fn release_root(&self, environment: usize) {
        {
            let state = unsafe { &mut *self.state.get() };
            if state.live_roots == 0 {
                invariant_failure();
            }
            state.live_roots -= 1;
        }
        unsafe { release(self as *const Self as *mut Self, environment as *mut u8) };
    }

    unsafe fn allocate(&mut self, descriptor_id: u32) -> *mut u8 {
        let state = unsafe { &mut *self.state.get() };
        if state.fail_next_allocation {
            state.fail_next_allocation = false;
            return std::ptr::null_mut();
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
                runtime: self,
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
            },
        );
        if previous.is_some() {
            invariant_failure();
        }
        state.live_objects += 1;
        state.events.push(NormalizedOwnershipEvent::Allocate {
            object,
            layout: descriptor.layout,
        });
        payload
    }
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
    runtime: *mut NativeRuntimeContext,
    descriptor: u32,
) -> *mut u8 {
    if runtime.is_null() {
        invariant_failure();
    }
    unsafe { (&mut *runtime).allocate(descriptor) }
}

pub(crate) unsafe extern "C" fn publish(runtime: *mut NativeRuntimeContext, environment: *mut u8) {
    if runtime.is_null() || environment.is_null() {
        invariant_failure();
    }
    let runtime = unsafe { &mut *runtime };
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

pub(crate) unsafe extern "C" fn retain(runtime: *mut NativeRuntimeContext, environment: *mut u8) {
    if runtime.is_null() || environment.is_null() {
        invariant_failure();
    }
    let runtime = unsafe { &mut *runtime };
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

pub(crate) unsafe extern "C" fn release(runtime: *mut NativeRuntimeContext, environment: *mut u8) {
    if runtime.is_null() || environment.is_null() {
        invariant_failure();
    }
    let runtime = unsafe { &mut *runtime };
    if unsafe { &*runtime.immortal_environments.get() }.contains(&(environment as usize)) {
        return;
    }
    let key = environment as usize;
    let objects = unsafe { &mut *runtime.objects.get() };
    let record = objects.get_mut(&key).unwrap_or_else(|| invariant_failure());
    if record.state != ObjectState::Published {
        invariant_failure();
    }
    let header = unsafe { record.header.as_mut() };
    if header.strong_count == 0 {
        invariant_failure();
    }
    header.strong_count -= 1;
    let state = unsafe { &mut *runtime.state.get() };
    state.events.push(NormalizedOwnershipEvent::Release {
        object: record.object,
    });
    if header.strong_count != 0 {
        return;
    }
    record.state = ObjectState::Dropping;
    state.events.push(NormalizedOwnershipEvent::DropBegin {
        object: record.object,
    });
    let record = objects.remove(&key).unwrap_or_else(|| invariant_failure());
    state.live_objects -= 1;
    state.events.push(NormalizedOwnershipEvent::Free {
        object: record.object,
    });
    unsafe { dealloc(record.base.as_ptr(), record.allocation) };
}

pub(crate) unsafe extern "C" fn record_invoke(
    runtime: *mut NativeRuntimeContext,
    environment: *mut u8,
) {
    if runtime.is_null() || environment.is_null() {
        invariant_failure();
    }
    let runtime = unsafe { &mut *runtime };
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
