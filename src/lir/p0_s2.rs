//! Private S2a runtime kernel and invocation-scoped interpreter adapter.
//!
//! Roots stay in S1's finite arena. S2 descriptors additionally check generation,
//! mode and nonescaping read loans. No descriptor is a payload pointer or I64.
//! The source entrance retains independent semantic/SSA ownership witnesses.
// G126-BEGIN optional attribution
#[cfg(test)]
use crate::lir::attribution::{Phase as G126Phase, Span as G126Span};
// G126-END optional attribution
use super::{P0S1Failure, P0S1Handle, P0S1Profile, P0S1Receipt, P0S1Root, P0S1Store};
use std::cell::RefCell;
use std::marker::PhantomData;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub(crate) enum P0S2Failure {
    #[error(transparent)]
    Store(#[from] P0S1Failure),
    #[error("S2 indexed access is outside the logical length")]
    Index,
    #[error("S2 descriptor belongs to a different invocation")]
    ForeignRoot,
    #[error("S2 descriptor was consumed, released or superseded")]
    StaleOwner,
    #[error("S2 operation has the wrong owning/read-only mode")]
    WrongMode,
    #[error("S2 exclusive access conflicts with a live read loan")]
    NotExclusive,
    #[error("S2 read-loan metadata is full")]
    LoanCapacity,
    #[error("S2 typed import length differs from its immutable input")]
    ImportLength,
    #[error("S2 normal return retains an owning obligation")]
    UndischargedOwner,
    #[error("S2 normal return retains a read loan")]
    UnendedLoan,
    #[error("S2 constructor has no unused prepared backing")]
    PreparedPopulation,
    #[error("S2 constructor differs from its prepared length or mode")]
    PreparedShape,
    #[error("InterpreterStepLimit: normal instruction allowance exhausted")]
    InterpreterWork,
    #[error("InterpreterRecursionLimit: normal call depth allowance exhausted")]
    InterpreterDepth,
    #[error("Integer overflow")]
    IntegerOverflow,
    #[error("Division by zero")]
    DivisionByZero,
    #[error("Modulo by zero")]
    ModuloByZero,
    #[error("Signed division overflow")]
    SignedDivisionOverflow,
    #[error("Invalid shift count")]
    InvalidShiftCount,
    #[error("unsupported primitive interpreter evaluation")]
    UnsupportedPrimitive,
    #[error("P0-S2 successful invocation retained an undisposed root")]
    InterpreterUndisposedRoot,
    #[error("P0-S2 plan nonpass: prepared capture holder differs")]
    InterpreterPlanNonpass,
}

/// Typed immutable host custody for one synchronous import. There is no raw
/// pointer, byte buffer, untyped decoder or caller-supplied payload descriptor.
/// The borrow pins its source until copying finishes; later host mutation cannot
/// change the imported backing. Artifact and LIR guards are not supplied here.
pub(crate) struct P0S2TaskInput<'host> {
    words: &'host [i64],
}
impl<'host> P0S2TaskInput<'host> {
    pub(crate) fn i64(words: &'host [i64]) -> Self {
        Self { words }
    }
    pub(crate) fn with_length(words: &'host [i64], length: i64) -> Result<Self, P0S2Failure> {
        if usize::try_from(length).ok() != Some(words.len()) {
            return Err(P0S2Failure::ImportLength);
        }
        Ok(Self { words })
    }
}

#[derive(Debug, Clone, Copy)]
struct Descriptor {
    arena: usize,
    handle: P0S1Handle,
    generation: u32,
}

// The invariant brand prevents descriptors escaping or crossing safe invocation
// callbacks. Arena identity also rejects deliberately forged cross-store input.
type Brand<'id> = PhantomData<fn(&'id mut ()) -> &'id mut ()>;

#[derive(Debug)]
pub(crate) struct P0S2Owner<'id> {
    descriptor: Descriptor,
    brand: Brand<'id>,
}
#[derive(Debug)]
pub(crate) struct P0S2Task<'id> {
    descriptor: Descriptor,
    brand: Brand<'id>,
}

pub(crate) struct P0S2Session<'id> {
    store: RefCell<P0S1Store>,
    brand: Brand<'id>,
}
pub(crate) struct P0S2ReadLoan<'loan, 'id> {
    session: &'loan P0S2Session<'id>,
    descriptor: Descriptor,
    read_only: bool,
}
pub(crate) struct P0S2Completion<R> {
    pub(crate) result: Result<R, P0S2Failure>,
    pub(crate) receipt: P0S1Receipt,
}

/// PROVISIONAL S1-account seam. No profile field or new operation tariff.
/// RefCell adds one fixed borrow-state word to the already funded inline store.
/// On the pinned 64-bit target S2's root fields fill S1's former tail padding.
/// Frame values, solver/interpreter machinery and observers are NOT OBSERVED.
pub(crate) fn provisional_setup_request(roots: u32) -> Result<u64, P0S1Failure> {
    let extra = std::mem::size_of::<RefCell<P0S1Store>>()
        .checked_sub(std::mem::size_of::<P0S1Store>())
        .ok_or(P0S1Failure::RequestOverflow)?;
    P0S1Profile::setup_request(roots)?
        .checked_add(u64::try_from(extra).map_err(|_| P0S1Failure::RequestOverflow)?)
        .ok_or(P0S1Failure::RequestOverflow)
}

/// A fixed task+arena population for kernel controls, not a source funding oracle.
/// Import reserves both allocation zeroing and typed copy before either effect.
pub(crate) fn provisional_task_arena_profile(
    task_words: i64,
    arena_words: i64,
) -> Result<P0S1Profile, P0S1Failure> {
    let task = usize::try_from(task_words).map_err(|_| P0S1Failure::InvalidLength)?;
    let arena = usize::try_from(arena_words).map_err(|_| P0S1Failure::InvalidLength)?;
    let task_layout = std::alloc::Layout::array::<i64>(task)
        .map_err(|_| P0S1Failure::RequestOverflow)?;
    let arena_layout = std::alloc::Layout::array::<i64>(arena)
        .map_err(|_| P0S1Failure::RequestOverflow)?;
    Ok(P0S1Profile {
        root_records: 2,
        setup_request_bytes: provisional_setup_request(2)?,
        payload_request_bytes: (task_layout.size() as u64)
            .checked_add(arena_layout.size() as u64)
            .ok_or(P0S1Failure::RequestOverflow)?,
        initialization_words: (task as u64)
            .checked_mul(2)
            .and_then(|words| words.checked_add(arena as u64))
            .ok_or(P0S1Failure::RequestOverflow)?,
        terminal_records: 2,
    })
}

impl<'id> P0S2Session<'id> {
    pub(crate) fn run<R>(
        profile: P0S1Profile,
        body: impl for<'fresh> FnOnce(&P0S2Session<'fresh>) -> Result<R, P0S2Failure>,
    ) -> Result<P0S2Completion<R>, P0S2Failure> {
        // Every setup and terminal guard precedes the metadata allocation.
        if profile.setup_request_bytes < provisional_setup_request(profile.root_records)? {
            return Err(P0S1Failure::SetupBudget.into());
        }
        let session = P0S2Session {
            store: RefCell::new(P0S1Store::new(profile)?),
            brand: PhantomData,
        };
        let mut result = body(&session);
        let store = session.store.into_inner();
        if result.is_ok() {
            for ordinal in 0..store.created {
                let root = unsafe { &*store.roots.as_ptr().add(ordinal as usize) };
                if root.live && root.s2_read_loans != 0 {
                    result = Err(P0S2Failure::UnendedLoan);
                    break;
                }
                if root.live && !root.s2_read_only {
                    result = Err(P0S2Failure::UndischargedOwner);
                    break;
                }
            }
        }
        // Imported roots are host-owned and end at this callback's boundary.
        // Failure cleans the then-owned arena; no predecessor is revived.
        let receipt = store.finish();
        Ok(P0S2Completion { result, receipt })
    }

    fn descriptor(store: &P0S1Store, handle: P0S1Handle, generation: u32) -> Descriptor {
        Descriptor {
            arena: store.roots.as_ptr() as usize,
            handle,
            generation,
        }
    }
    fn record<'store>(
        store: &'store P0S1Store,
        descriptor: Descriptor,
    ) -> Result<&'store P0S1Root, P0S2Failure> {
        if descriptor.arena != store.roots.as_ptr() as usize {
            return Err(P0S2Failure::ForeignRoot);
        }
        if descriptor.handle.0 >= store.created {
            return Err(P0S2Failure::StaleOwner);
        }
        let root = unsafe { &*store.roots.as_ptr().add(descriptor.handle.0 as usize) };
        if !root.live || root.s2_generation == 0 || root.s2_generation != descriptor.generation {
            return Err(P0S2Failure::StaleOwner);
        }
        // These fields are a published allocator witness, not caller data. An
        // inconsistent witness is fatal even when a later index would be bad.
        assert_eq!(root.length.checked_mul(std::mem::size_of::<i64>()), Some(root.request_bytes),
            "S2 published allocation extent changed");
        assert_eq!(root.payload.is_null(), root.length == 0,
            "S2 published allocation/null witness changed");
        if root.length != 0 {
            assert_eq!((root.payload as usize) % std::mem::align_of::<i64>(), 0,
                "S2 published allocation alignment changed");
            assert!((root.payload as usize).checked_add(root.request_bytes).is_some(),
                "S2 published allocation address extent changed");
        }
        Ok(root)
    }
    fn record_mut<'store>(
        store: &'store mut P0S1Store,
        descriptor: Descriptor,
    ) -> Result<&'store mut P0S1Root, P0S2Failure> {
        Self::record(store, descriptor)?;
        Ok(unsafe { &mut *store.roots.as_ptr().add(descriptor.handle.0 as usize) })
    }
    fn mode(root: &P0S1Root, read_only: bool) -> Result<(), P0S2Failure> {
        if root.s2_read_only != read_only {
            return Err(P0S2Failure::WrongMode);
        }
        Ok(())
    }
    fn checked_cell(root: &P0S1Root, index: i64) -> Result<*mut i64, P0S2Failure> {
        let index = usize::try_from(index).map_err(|_| P0S2Failure::Index)?;
        if index >= root.length {
            return Err(P0S2Failure::Index);
        }
        let bytes = std::mem::size_of::<i64>();
        let offset = index.checked_mul(bytes).ok_or(P0S1Failure::RequestOverflow)?;
        let end = offset.checked_add(bytes).ok_or(P0S1Failure::RequestOverflow)?;
        (root.payload as usize)
            .checked_add(end)
            .ok_or(P0S1Failure::RequestOverflow)?;
        // Corruption of an already published allocation witness is fatal. It is
        // never reported as a recoverable out-of-bounds read with a fake value.
        assert!(!root.payload.is_null(), "S2 published nonempty root has null backing");
        assert_eq!(
            root.length.checked_mul(bytes),
            Some(root.request_bytes),
            "S2 published allocation witness changed"
        );
        assert!(end <= root.request_bytes, "S2 checked cell exceeds allocation witness");
        Ok(unsafe { root.payload.add(index) })
    }

    pub(crate) fn new_zero(&self, length: i64) -> Result<P0S2Owner<'id>, P0S2Failure> {
        let mut store = self.store.borrow_mut();
        let handle = store.new_zero(length)?;
        // Constructor publication already proved complete initialization. This
        // infallible claim is before the S2 descriptor leaves the helper.
        unsafe { (*store.roots.as_ptr().add(handle.0 as usize)).s2_generation = 1 };
        Ok(P0S2Owner {
            descriptor: Self::descriptor(&store, handle, 1),
            brand: PhantomData,
        })
    }
    pub(crate) fn import_task(
        &self,
        input: P0S2TaskInput<'_>,
    ) -> Result<P0S2Task<'id>, P0S2Failure> {
        let length = i64::try_from(input.words.len()).map_err(|_| P0S1Failure::RequestOverflow)?;
        let mut store = self.store.borrow_mut();
        let handle = store.new_initialized(length, Some(input.words))?;
        Ok(P0S2Task {
            descriptor: Self::descriptor(&store, handle, 1),
            brand: PhantomData,
        })
    }

    fn begin_read(
        &self,
        descriptor: Descriptor,
        read_only: bool,
    ) -> Result<P0S2ReadLoan<'_, 'id>, P0S2Failure> {
        let mut store = self.store.borrow_mut();
        let root = Self::record_mut(&mut store, descriptor)?;
        Self::mode(root, read_only)?;
        let next = root.s2_read_loans.checked_add(1).ok_or(P0S2Failure::LoanCapacity)?;
        root.s2_read_loans = next;
        Ok(P0S2ReadLoan { session: self, descriptor, read_only })
    }
    pub(crate) fn read_owner(
        &self,
        owner: &P0S2Owner<'id>,
    ) -> Result<P0S2ReadLoan<'_, 'id>, P0S2Failure> {
        self.begin_read(owner.descriptor, false)
    }
    pub(crate) fn read_task(
        &self,
        task: &P0S2Task<'id>,
    ) -> Result<P0S2ReadLoan<'_, 'id>, P0S2Failure> {
        self.begin_read(task.descriptor, true)
    }

    pub(crate) fn write(
        &self,
        predecessor: &P0S2Owner<'id>,
        index: i64,
        value: i64,
    ) -> Result<P0S2Owner<'id>, P0S2Failure> {
        let mut store = self.store.borrow_mut();
        let root = Self::record_mut(&mut store, predecessor.descriptor)?;
        Self::mode(root, false)?;
        if root.s2_read_loans != 0 {
            return Err(P0S2Failure::NotExclusive);
        }
        let cell = Self::checked_cell(root, index)?;
        let generation = root.s2_generation.checked_add(1)
            .ok_or(P0S1Failure::RequestOverflow)?;
        // All guards/preparation precede commitment. No allocator, copy, fallible
        // operation or callback follows the commit or intervenes in this store.
        root.s2_generation = generation;
        unsafe { cell.write(value) };
        Ok(P0S2Owner {
            descriptor: Descriptor { generation, ..predecessor.descriptor },
            brand: PhantomData,
        })
    }
    pub(crate) fn release(&self, owner: &P0S2Owner<'id>) -> Result<(), P0S2Failure> {
        let mut store = self.store.borrow_mut();
        let root = Self::record(&store, owner.descriptor)?;
        Self::mode(root, false)?;
        if root.s2_read_loans != 0 {
            return Err(P0S2Failure::NotExclusive);
        }
        store.release_validated(owner.descriptor.handle.0);
        Ok(())
    }
}
impl P0S2ReadLoan<'_, '_> {
    pub(crate) fn length(&self) -> Result<i64, P0S2Failure> {
        let store = self.session.store.borrow();
        let root = P0S2Session::record(&store, self.descriptor)?;
        P0S2Session::mode(root, self.read_only)?;
        i64::try_from(root.length).map_err(|_| P0S1Failure::RequestOverflow.into())
    }
    pub(crate) fn read(&self, index: i64) -> Result<i64, P0S2Failure> {
        let store = self.session.store.borrow();
        let root = P0S2Session::record(&store, self.descriptor)?;
        P0S2Session::mode(root, self.read_only)?;
        assert!(root.s2_read_loans != 0, "S2 read lost its active loan");
        let cell = P0S2Session::checked_cell(root, index)?;
        Ok(unsafe { cell.read() })
    }
}
impl Drop for P0S2ReadLoan<'_, '_> {
    fn drop(&mut self) {
        let mut store = self.session.store.borrow_mut();
        let root = match P0S2Session::record_mut(&mut store, self.descriptor) {
            Ok(root) => root,
            Err(error) => panic!("S2 live loan lost its root: {error}"),
        };
        assert!(root.s2_read_loans != 0, "S2 loan ended twice");
        root.s2_read_loans -= 1;
    }
}

#[cfg(test)]
#[path = "p0_s2_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "scan_write_tests.rs"]
mod scan_write_tests;

/// Prepared-store mechanism. The source adapter separately binds the supported
/// source class; this owner alone cannot authorize source execution. Each slot has one raw
/// allocation, one logical constructor and one saved-layout physical release.
#[derive(Debug, Clone, Copy)]
pub(crate) struct P0S2BackingSpec {
    length: i64,
    read_only: bool,
}
impl P0S2BackingSpec {
    pub(crate) const fn arena(length: i64) -> Self { Self { length, read_only: false } }
    pub(crate) const fn task(length: i64) -> Self { Self { length, read_only: true } }
}

/// Affine host owner: no Clone/Copy, no raw-pointer export and no allocation in
/// its constructors. It owns uninitialized backing before any Loom root exists.
/// The source adapter separately owns capture/cleanup correspondence.
pub(crate) struct P0S2PreparedBacking {
    store: Option<P0S1Store>,
    prepared: u32,
    next: u32,
}
type PreparationFailure = (P0S2Failure, Option<P0S1Receipt>);

/// Prepared-kernel tokens retain the complete arena association. The raw LIR
/// token is valid only behind its invocation's checked SSA/source association.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct P0S2PreparedToken {
    arena: usize,
    token: super::P0S2Token,
}

impl P0S2PreparedBacking {
    pub(crate) fn source_fit(profile: P0S1Profile, specs: &[P0S2BackingSpec]) -> Result<(),P0S2Failure> {
        Self::check_store_limits(profile,specs)
    }
    fn check_store_limits(profile: P0S1Profile, specs: &[P0S2BackingSpec]) -> Result<(), P0S2Failure> {
        // Complete checked sums precede the first provisional allocation. No
        // released slot renews this population or the cumulative request debit.
        let count = u32::try_from(specs.len()).map_err(|_| P0S1Failure::RequestOverflow)?;
        if count > profile.root_records { return Err(P0S1Failure::RootBudget.into()); }
        let header = std::mem::size_of::<Self>()
            .checked_sub(std::mem::size_of::<Option<P0S1Store>>())
            .ok_or(P0S1Failure::RequestOverflow)?;
        let required = P0S1Profile::setup_request(profile.root_records)?
            .checked_add(header as u64).ok_or(P0S1Failure::RequestOverflow)?;
        if profile.setup_request_bytes < required { return Err(P0S1Failure::SetupBudget.into()); }
        if profile.terminal_records < profile.root_records { return Err(P0S1Failure::TerminalBudget.into()); }
        let mut payload = 0u64;
        let mut initialization = 0u64;
        for spec in specs {
            let length = usize::try_from(spec.length).map_err(|_| P0S1Failure::InvalidLength)?;
            let layout = std::alloc::Layout::array::<i64>(length).map_err(|_| P0S1Failure::RequestOverflow)?;
            payload = payload.checked_add(layout.size() as u64).ok_or(P0S1Failure::RequestOverflow)?;
            initialization = initialization.checked_add((length as u64)
                .checked_mul(if spec.read_only { 2 } else { 1 })
                .ok_or(P0S1Failure::RequestOverflow)?).ok_or(P0S1Failure::RequestOverflow)?;
        }
        // Also prove the initialization-byte accumulator before acquisition.
        initialization.checked_mul(8).ok_or(P0S1Failure::RequestOverflow)?;
        if payload > profile.payload_request_bytes { return Err(P0S1Failure::PayloadBudget.into()); }
        if initialization > profile.initialization_words { return Err(P0S1Failure::InitializationBudget.into()); }
        Ok(())
    }

    pub(crate) fn prepare(profile: P0S1Profile, specs: &[P0S2BackingSpec]) -> Result<Self, PreparationFailure> {
        Self::check_store_limits(profile, specs).map_err(|error| (error, None))?;
        let store = P0S1Store::new(profile).map_err(|error| (error.into(), None))?;
        Self::acquire(store, specs)
    }

    #[cfg(test)]
    pub(crate) fn prepare_fault_for_test(
        profile: P0S1Profile, specs: &[P0S2BackingSpec], fault: super::P0S1AllocationFault,
    ) -> Result<Self, PreparationFailure> {
        Self::check_store_limits(profile, specs).map_err(|error| (error, None))?;
        let mut trace = super::P0S1MetadataAllocationTrace::default();
        let store = P0S1Store::new_with_allocation_fault_for_test(profile, Some(fault), &mut trace)
            .map_err(|error| (error.into(), None))?;
        Self::acquire(store, specs)
    }

    /// Source qualification only: retain the actual metadata allocator trace.
    /// The kernel-only fault helper above and its control bodies are unchanged.
    #[cfg(test)]
    pub(crate) fn prepare_source_fault_for_test(
        profile: P0S1Profile, specs: &[P0S2BackingSpec], fault: super::P0S1AllocationFault,
        trace: &mut super::P0S1MetadataAllocationTrace,
        before_metadata_cleanup: impl FnOnce(P0S1Failure),
    ) -> Result<Self, PreparationFailure> {
        Self::check_store_limits(profile, specs).map_err(|error| (error, None))?;
        let store = P0S1Store::new_with_allocation_fault_observed_for_test(profile, Some(fault), trace, before_metadata_cleanup)
            .map_err(|error| (error.into(), None))?;
        Self::acquire(store, specs)
    }


    /// Invoked only by the owning source entrance. Metadata uses the same
    /// allocator consumer as S1; raw payloads use the common acquire loop below.
    #[cfg(test)]
    pub(crate) fn prepare_source_observed_for_test(
        profile: P0S1Profile, specs: &[P0S2BackingSpec], fault: Option<(u8,bool)>,
        metadata: &mut super::P0S1MetadataAllocationTrace,
        prefix: &std::cell::Cell<crate::lir::interpreter::P0S2PrefixTrace>,
    ) -> Result<Self,PreparationFailure> {
        use crate::lir::interpreter::P0S2PrefixTrace as Trace;
        Self::check_store_limits(profile,specs).map_err(|e|(e,None))?;
        *metadata=Default::default();
        let store=P0S1Store::new_with_metadata_allocator(profile,|layout| {
            Trace::attempt(prefix,5,layout.size(),layout.align());
            metadata.allocator_boundary_calls+=1; metadata.requested_bytes=layout.size() as u64;
            if fault==Some((5,false)) {return Err(P0S1Failure::Allocation);}
            let roots=std::ptr::NonNull::new(unsafe {std::alloc::alloc_zeroed(layout)}.cast::<P0S1Root>())
                .ok_or(P0S1Failure::Allocation)?;
            metadata.non_null_acquisitions+=1; metadata.acquired_bytes=layout.size() as u64;
            Trace::acquired(prefix,5,roots.as_ptr() as usize,None);
            if fault==Some((5,true)) {
                let error=P0S1Failure::Allocation;
                unsafe {std::alloc::dealloc(roots.as_ptr().cast(),layout)};
                metadata.deallocations_before_store+=1; metadata.released_bytes_before_store=layout.size() as u64;
                Trace::released(prefix,5,roots.as_ptr() as usize);
                return Err(error);
            }
            Ok(roots)
        }).map_err(|e|(e.into(),None))?;
        metadata.store_returned=true;
        let mut store=store;
        if let Some((site,after))=fault && (6..=8).contains(&site) {
            let constructor=u32::from(site-6);
            store.allocation_fault=Some(if after {super::P0S1AllocationFault::AfterAllocation {constructor}}
                else {super::P0S1AllocationFault::NullBacking {constructor}});
        }
        Self::acquire_observed(store,specs,Some(prefix), None)
    }

    fn acquire(store: P0S1Store, specs: &[P0S2BackingSpec]) -> Result<Self, PreparationFailure> {
        Self::acquire_observed(store,specs, #[cfg(test)] None, #[cfg(test)] None)
    }
    fn acquire_observed(store: P0S1Store, specs: &[P0S2BackingSpec],
        #[cfg(test)] prefix: Option<&std::cell::Cell<crate::lir::interpreter::P0S2PrefixTrace>>,
        #[cfg(test)] before_cleanup: Option<&dyn Fn(P0S2Failure)>,
    ) -> Result<Self, PreparationFailure> {
        let mut owner = Self { store: Some(store), prepared: 0, next: 0 };
        for spec in specs {
            // The store-fit check proved these conversions/layouts. A checked repeat is kept,
            // with the same guard-owned failure cleanup as an allocator refusal.
            let length = match usize::try_from(spec.length) {
                Ok(length) => length,
                Err(_) => return Err(owner.fail_observed(P0S1Failure::InvalidLength.into(), #[cfg(test)] prefix, #[cfg(test)] before_cleanup)),
            };
            let layout = match std::alloc::Layout::array::<i64>(length) {
                Ok(layout) => layout,
                Err(_) => return Err(owner.fail_observed(P0S1Failure::RequestOverflow.into(), #[cfg(test)] prefix, #[cfg(test)] before_cleanup)),
            };
            let ordinal = owner.prepared;
            let store = owner.store.as_mut().unwrap();
            store.remaining_payload -= layout.size() as u64;
            // A null/unacquired slot is still safely owned by the guard. Neither
            // created, published nor live is incremented during preparation.
            unsafe { store.roots.as_ptr().add(ordinal as usize).write(P0S1Root {
                payload: std::ptr::null_mut(), length, request_bytes: layout.size(), live: false,
                s2_read_only: spec.read_only, s2_read_loans: 0, s2_generation: 0,
            }); }
            owner.prepared += 1;
            #[cfg(test)]
            let null_fault = matches!(store.allocation_fault,
                Some(super::P0S1AllocationFault::NullBacking { constructor }) if constructor == ordinal);
            #[cfg(not(test))]
            let null_fault = false;
            #[cfg(test)]
            let after_fault = matches!(store.allocation_fault,
                Some(super::P0S1AllocationFault::AfterAllocation { constructor }) if constructor == ordinal);
            #[cfg(not(test))]
            let after_fault = false;
            if length != 0 {
                #[cfg(test)]
                if let Some(prefix)=prefix {
                    crate::lir::interpreter::P0S2PrefixTrace::attempt(prefix,6+ordinal as u8,layout.size(),layout.align());
                }
                #[cfg(test)]
                {
                    store.allocation_trace.backing_boundary_calls += 1;
                    store.allocation_trace.backing_requested_bytes += layout.size() as u64;
                }
                // Raw storage only. Source initialization/copy remains at the
                // logical constructor, after the entire preparation succeeds.
                let payload = if null_fault { std::ptr::null_mut() } else {
                    unsafe { std::alloc::alloc(layout) }.cast::<i64>()
                };
                if payload.is_null() { return Err(owner.fail_observed(P0S1Failure::Allocation.into(), #[cfg(test)] prefix, #[cfg(test)] before_cleanup)); }
                unsafe { (*store.roots.as_ptr().add(ordinal as usize)).payload = payload; }
                store.backing_allocations += 1;
                #[cfg(test)]
                if let Some(prefix)=prefix {
                    crate::lir::interpreter::P0S2PrefixTrace::acquired(prefix,6+ordinal as u8,payload as usize,None);
                }
                #[cfg(test)]
                {
                    store.allocation_trace.backing_acquired_bytes += layout.size() as u64;
                    store.allocation_trace.live_payload_request_bytes += layout.size() as u64;
                    store.allocation_trace.peak_live_payload_request_bytes = store.allocation_trace
                        .peak_live_payload_request_bytes.max(store.allocation_trace.live_payload_request_bytes);
                }
                if after_fault { return Err(owner.fail_observed(P0S1Failure::Allocation.into(), #[cfg(test)] prefix, #[cfg(test)] before_cleanup)); }
            }
        }
        Ok(owner)
    }

    fn fail_observed(mut self, error: P0S2Failure,
        #[cfg(test)] prefix: Option<&std::cell::Cell<crate::lir::interpreter::P0S2PrefixTrace>>,
        #[cfg(test)] before_cleanup: Option<&dyn Fn(P0S2Failure)>,
    ) -> PreparationFailure {
        #[cfg(test)] if let Some(select) = before_cleanup { select(error); }
        self.release_unused_observed(#[cfg(test)] prefix);
        #[cfg(test)] let identity=self.store.as_ref().unwrap().roots.as_ptr() as usize;
        let receipt = self.store.take().unwrap().finish();
        #[cfg(test)] if let Some(prefix)=prefix {
            crate::lir::interpreter::P0S2PrefixTrace::released(prefix,5,identity);
        }
        (error, Some(receipt))
    }

    fn activate(&mut self, length: i64, input: Option<&[i64]>) -> Result<P0S2PreparedToken, P0S2Failure> {
        if self.next == self.prepared { return Err(P0S2Failure::PreparedPopulation); }
        let length = usize::try_from(length).map_err(|_| P0S1Failure::InvalidLength)?;
        let store = self.store.as_mut().unwrap();
        let root = unsafe { &mut *store.roots.as_ptr().add(self.next as usize) };
        if root.live || root.s2_generation != 0 || root.length != length
            || root.s2_read_only != input.is_some() || input.is_some_and(|words| words.len() != length) {
            return Err(P0S2Failure::PreparedShape);
        }
        // These exact reserves were checked for the complete population before
        // acquisition. Preserve actual initialization/copy work at construction.
        let words = (length as u64).checked_mul(if input.is_some() { 2 } else { 1 })
            .ok_or(P0S1Failure::RequestOverflow)?;
        if words > store.remaining_initialization { return Err(P0S1Failure::InitializationBudget.into()); }
        let initialized = store.initialized_bytes.checked_add(words.checked_mul(8)
            .ok_or(P0S1Failure::RequestOverflow)?).ok_or(P0S1Failure::RequestOverflow)?;
        if length != 0 {
            unsafe { std::ptr::write_bytes(root.payload, 0, length); }
            if let Some(input) = input {
                unsafe { std::ptr::copy_nonoverlapping(input.as_ptr(), root.payload, length); }
            }
        }
        store.remaining_initialization -= words;
        store.initialized_bytes = initialized;
        root.live = true;
        root.s2_generation = 1;
        let token = super::P0S2Token::new(self.next, 1);
        self.next += 1;
        store.created += 1;
        store.published += 1;
        store.live += 1;
        Ok(P0S2PreparedToken { arena: store.roots.as_ptr() as usize, token })
    }

    fn new_zero(&mut self, length: i64) -> Result<P0S2PreparedToken, P0S2Failure> {
        self.activate(length, None)
    }
    fn import(&mut self, input: P0S2TaskInput<'_>) -> Result<P0S2PreparedToken, P0S2Failure> {
        let length = i64::try_from(input.words.len()).map_err(|_| P0S1Failure::RequestOverflow)?;
        self.activate(length, Some(input.words))
    }
    fn validate_token(&self, token: P0S2PreparedToken) -> Result<super::P0S2Token, P0S2Failure> {
        if token.arena != self.store.as_ref().unwrap().roots.as_ptr() as usize {
            return Err(P0S2Failure::ForeignRoot);
        }
        Ok(token.token)
    }
    fn read(&mut self, token: P0S2PreparedToken, read_only: bool, index: i64) -> Result<i64, P0S2Failure> {
        let token = self.validate_token(token)?;
        self.store.as_mut().unwrap().s2_read(token, read_only, index)
    }
    fn write(&mut self, predecessor: P0S2PreparedToken, index: i64, value: i64) -> Result<P0S2PreparedToken, P0S2Failure> {
        let token = self.validate_token(predecessor)?;
        let token = self.store.as_mut().unwrap().s2_write(token, index, value)?;
        Ok(P0S2PreparedToken { token, ..predecessor })
    }
    fn release(&mut self, token: P0S2PreparedToken) -> Result<(), P0S2Failure> {
        let token = self.validate_token(token)?;
        self.store.as_mut().unwrap().s2_release(token)
    }

    fn release_unused(&mut self) {
        self.release_unused_observed(#[cfg(test)] None);
    }
    fn release_unused_observed(&mut self,
        #[cfg(test)] prefix: Option<&std::cell::Cell<crate::lir::interpreter::P0S2PrefixTrace>>,
    ) {
        let Some(store) = self.store.as_mut() else { return; };
        // Never consult ordinary work/fuel, grow diagnostics, reconstruct an
        // allocation or publish a root while discharging provisional backing.
        for ordinal in self.next..self.prepared {
            let root = unsafe { &mut *store.roots.as_ptr().add(ordinal as usize) };
            if !root.payload.is_null() {
                let layout = unsafe { std::alloc::Layout::from_size_align_unchecked(root.request_bytes, 8) };
                #[cfg(test)] let released_identity=root.payload as usize;
                unsafe { std::alloc::dealloc(root.payload.cast(), layout); }
                #[cfg(test)] if let Some(prefix)=prefix {
                    crate::lir::interpreter::P0S2PrefixTrace::released(prefix,6+ordinal as u8,released_identity);
                }
                root.payload = std::ptr::null_mut();
                store.backing_deallocations += 1;
                #[cfg(test)]
                { store.allocation_trace.live_payload_request_bytes -= root.request_bytes as u64; }
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn finish_source_observed_for_test(mut self,
        trace: &mut crate::lir::interpreter::P0S2PrefixTrace) -> P0S1Receipt {
        // G126-BEGIN optional attribution
        #[cfg(test)]
        let _g126_finish = G126Span::enter(G126Phase::OwnerFinish);
        // G126-END optional attribution
        let prefix=std::cell::Cell::new(*trace);
        self.release_unused_observed(Some(&prefix));*trace=prefix.get();
        self.source_discharge_observed_for_test(trace);
        let store=self.store.as_ref().unwrap();let identity=store.roots.as_ptr() as usize;
        if trace.records[5].acquired==1 {
            assert_eq!((trace.records[5].requested_bytes,trace.records[5].alignment),(store.metadata_layout.size(),store.metadata_layout.align()));
        }
        let receipt=self.store.take().unwrap().finish();
        if trace.records[5].acquired==1 {
            crate::lir::interpreter::P0S2PrefixTrace::released_value(trace,5,identity);
        }
        receipt
    }

    pub(crate) fn finish(mut self) -> P0S1Receipt {
        // G126-BEGIN optional attribution
        #[cfg(test)]
        let _g126_finish = G126Span::enter(G126Phase::OwnerFinish);
        // G126-END optional attribution
        self.release_unused();
        self.store.take().unwrap().finish()
    }

    // Only the independently validated Interpreter source plan may use these
    // invocation-local raw tokens. They never cross its checked scalar ABI.
    pub(crate) fn source_new_zero(&mut self, length: i64) -> Result<super::P0S2Token, P0S2Failure> {
        self.new_zero(length).map(|token| token.token)
    }
    pub(crate) fn source_import(&mut self, words: &[i64]) -> Result<(), P0S2Failure> {
        self.import(P0S2TaskInput::i64(words)).map(|_| ())
    }
    pub(crate) fn source_task(&self, slot: i64) -> Result<super::P0S2Token, P0S2Failure> {
        let store=self.store.as_ref().unwrap();
        let count=(0..self.prepared).take_while(|i| unsafe {
            (*store.roots.as_ptr().add(*i as usize)).s2_read_only
        }).count() as u32;
        store.s2_task(slot,count)
    }
    pub(crate) fn source_read(&mut self, token: super::P0S2Token, mode: bool, index: i64) -> Result<i64,P0S2Failure> {
        self.store.as_mut().unwrap().s2_read(token,mode,index)
    }
    pub(crate) fn source_write(&mut self, token: super::P0S2Token, index: i64, value: i64) -> Result<super::P0S2Token,P0S2Failure> {
        self.store.as_mut().unwrap().s2_write(token,index,value)
    }
    pub(crate) fn source_release(&mut self, token: super::P0S2Token) -> Result<(),P0S2Failure> {
        self.store.as_mut().unwrap().s2_release(token)
    }
    pub(crate) fn source_length(&self, token: super::P0S2Token) -> Result<i64,P0S2Failure> {
        self.store.as_ref().unwrap().s2_length(token)
    }
    /// Read-only root guard for logical SSA/ownership-phi movement. This is
    /// not a source TAKE/WRITE and must not advance semantic generation.
    pub(crate) fn source_check_frame_owner(&self, token: super::P0S2Token) -> Result<(), P0S2Failure> {
        let store = self.store.as_ref().ok_or(P0S2Failure::InterpreterPlanNonpass)?;
        let root = P0S2Session::record(store, store.s2_descriptor(token))?;
        P0S2Session::mode(root, false)?;
        if root.s2_read_loans != 0 { return Err(P0S2Failure::NotExclusive); }
        Ok(())
    }
    /// R23 task alias guard: inspect the current prepared root, generation and
    /// read-only mode without beginning a read, changing a token or publishing.
    /// This local store check is not an invocation-brand or source loan proof.
    pub(crate) fn source_check_frame_task(&self, token: super::P0S2Token) -> Result<(), P0S2Failure> {
        let store = self.store.as_ref().ok_or(P0S2Failure::InterpreterPlanNonpass)?;
        let root = P0S2Session::record(store, store.s2_descriptor(token))?;
        P0S2Session::mode(root, true)?;
        if root.s2_read_loans != 0 { return Err(P0S2Failure::NotExclusive); }
        Ok(())
    }
    #[cfg(test)]
    pub(crate) fn source_frame_loan_count_for_test(&mut self, token: super::P0S2Token, loans: u16) -> Result<(), P0S2Failure> {
        let store = self.store.as_mut().ok_or(P0S2Failure::InterpreterPlanNonpass)?;
        let descriptor = store.s2_descriptor(token);
        P0S2Session::record_mut(store, descriptor)?.s2_read_loans = loans;
        Ok(())
    }
    pub(crate) fn source_transfer(&mut self, token: super::P0S2Token) -> Result<super::P0S2Token,P0S2Failure> {
        self.store.as_mut().unwrap().s2_transfer(token)
    }
    /// W2-C11 (C229-03): reach `s2_transfer`'s actual checked generation
    /// increment at its exhausted bound for this one owner, as the kernel's
    /// bounded corruption control does, without four billion writes. The
    /// refusal is before any mutation, so the saved generation is restored and
    /// the caller's predecessor token stays exact for its cleanup.
    #[cfg(test)]
    pub(crate) fn source_transfer_exhausted_for_test(&mut self, token: super::P0S2Token) -> Result<super::P0S2Token,P0S2Failure> {
        self.source_length(token)?;
        let store=self.store.as_mut().unwrap();
        let generation=unsafe {
            let root=&mut *store.roots.as_ptr().add(token.ordinal() as usize);
            std::mem::replace(&mut root.s2_generation,u32::MAX)
        };
        let result=store.s2_transfer(super::P0S2Token::new(token.ordinal(),u32::MAX));
        unsafe { (*store.roots.as_ptr().add(token.ordinal() as usize)).s2_generation=generation };
        assert!(result.is_err(),"an exhausted generation cannot transfer");
        result
    }
    /// R24 readonly-task observation: validate the exact descriptor and mode.
    /// No loan, generation, payload or owner is created or mutated by a probe.
    #[cfg(test)]
    pub(crate) fn source_task_payload_identity_for_test(&self, token: super::P0S2Token) -> Result<(usize,u32),P0S2Failure> {
        let store=self.store.as_ref().ok_or(P0S2Failure::InterpreterPlanNonpass)?;
        let root=P0S2Session::record(store,store.s2_descriptor(token))?;
        P0S2Session::mode(root,true)?;
        Ok((root.payload as usize,root.s2_generation))
    }
    #[cfg(test)]
    pub(crate) fn source_payload_identity_for_test(&self, token: super::P0S2Token) -> Result<(usize,u32),P0S2Failure> {
        // Validate the actual owner before reading its metadata. No payload
        // clone, allocation, mutation or semantic owner is issued by the probe.
        self.source_length(token)?;
        let store=self.store.as_ref().unwrap();
        let root=unsafe {&*store.roots.as_ptr().add(token.ordinal() as usize)};
        Ok((root.payload as usize,root.s2_generation))
    }

    /// Corrupt the saved logical extent only. The original request-byte and
    /// metadata Layout owners remain untouched, so fault cleanup never passes
    /// a fabricated size/alignment to dealloc. Activation must refuse first.
    #[cfg(test)]
    pub(crate) fn source_saved_length_fault_for_test(&mut self, slot: u8) {
        assert!(u32::from(slot)<self.prepared && self.next==0);
        let store=self.store.as_mut().unwrap();
        let root=unsafe {&mut *store.roots.as_ptr().add(usize::from(slot))};
        assert!(!root.live);root.length=root.length.checked_add(1).unwrap();
    }

    pub(crate) fn source_incomplete(&self) -> bool {
        self.store.as_ref().unwrap().s2_has_undischarged_owner()
    }
    pub(crate) fn source_release_recorded(&mut self, token: super::P0S2Token,
        #[cfg(test)] trace: &mut crate::lir::interpreter::P0S2PrefixTrace) -> Result<(),P0S2Failure> {
        #[cfg(test)]
        let before=if token.ordinal()<self.prepared {
            let root=unsafe {&*self.store.as_ref().unwrap().roots.as_ptr().add(token.ordinal() as usize)};
            if trace.records[6+token.ordinal() as usize].acquired==1 {
                assert_eq!((trace.records[6+token.ordinal() as usize].requested_bytes,trace.records[6+token.ordinal() as usize].alignment),(root.request_bytes,std::mem::align_of::<i64>()));
            }
            root.payload as usize
        } else {0};
        let result=self.source_release(token);
        #[cfg(test)]
        if result.is_ok() && before!=0 && trace.records[6+token.ordinal() as usize].acquired==1 {
            let store=self.store.as_ref().unwrap();let root=unsafe {&*store.roots.as_ptr().add(token.ordinal() as usize)};
            assert!(root.payload.is_null());
            crate::lir::interpreter::P0S2PrefixTrace::released_value(trace,6+token.ordinal() as u8,before);
        }
        result
    }

    #[cfg(test)]
    pub(crate) fn source_discharge_observed_for_test(&mut self,
        trace: &mut crate::lir::interpreter::P0S2PrefixTrace) {
        let store=self.store.as_ref().unwrap();assert!(self.prepared<=3);
        let mut pointers=[0usize;3];
        for ordinal in 0..self.prepared {
            let root=unsafe {&*store.roots.as_ptr().add(ordinal as usize)};
            if root.live {
                let record=&trace.records[6+ordinal as usize];
                if record.acquired==1 {assert_eq!((record.requested_bytes,record.alignment),(root.request_bytes,std::mem::align_of::<i64>()));}
                pointers[ordinal as usize]=root.payload as usize;
            }
        }
        self.source_discharge();
        for (ordinal,identity) in pointers.into_iter().enumerate() {
            if identity!=0 && trace.records[6+ordinal].acquired==1 {
                let root=unsafe {&*self.store.as_ref().unwrap().roots.as_ptr().add(ordinal)};
                assert!(root.payload.is_null());
                crate::lir::interpreter::P0S2PrefixTrace::released_value(trace,6+ordinal as u8,identity);
            }
        }
    }

    pub(crate) fn source_discharge(&mut self) {
        self.store.as_mut().unwrap().discharge_all();
    }

    /// Consumes the prepared owner exactly once. The generative/invariant brand
    /// prevents a safe descriptor escaping in R or entering another invocation.
    pub(crate) fn enter<R>(
        mut self,
        body: impl for<'fresh> FnOnce(&mut P0S2PreparedSession<'fresh>) -> Result<R, P0S2Failure>,
    ) -> P0S2Completion<R> {
        let mut result = body(&mut P0S2PreparedSession { backing: &mut self });
        if result.is_ok() && self.store.as_ref().unwrap().s2_has_undischarged_owner() {
            result = Err(P0S2Failure::UndischargedOwner);
        }
        let receipt = self.finish();
        P0S2Completion { result, receipt }
    }
}
impl Drop for P0S2PreparedBacking {
    fn drop(&mut self) {
        // G126-BEGIN optional attribution
        #[cfg(test)]
        let _g126_drop = G126Span::enter(G126Phase::OwnerDropBody);
        // G126-END optional attribution
        // S1Store's Drop subsequently discharges published roots, then metadata.
        self.release_unused();
    }
}

pub(crate) struct P0S2PreparedSession<'id> {
    backing: &'id mut P0S2PreparedBacking,
}
impl<'id> P0S2PreparedSession<'id> {
    fn descriptor(raw: P0S2PreparedToken) -> Descriptor {
        Descriptor { arena: raw.arena, handle: P0S1Handle(raw.token.ordinal()), generation: raw.token.generation() }
    }
    fn raw(descriptor: Descriptor) -> P0S2PreparedToken {
        P0S2PreparedToken { arena: descriptor.arena, token: super::P0S2Token::new(descriptor.handle.0,descriptor.generation) }
    }
    pub(crate) fn new_zero(&mut self, length: i64) -> Result<P0S2Owner<'id>, P0S2Failure> {
        let raw = self.backing.new_zero(length)?;
        Ok(P0S2Owner { descriptor: Self::descriptor(raw), brand: PhantomData })
    }
    pub(crate) fn import(&mut self, input: P0S2TaskInput<'_>) -> Result<P0S2Task<'id>, P0S2Failure> {
        let raw = self.backing.import(input)?;
        Ok(P0S2Task { descriptor: Self::descriptor(raw), brand: PhantomData })
    }
    pub(crate) fn read_owner(&mut self, owner: &P0S2Owner<'id>, index: i64) -> Result<i64, P0S2Failure> {
        self.backing.read(Self::raw(owner.descriptor),false,index)
    }
    pub(crate) fn read_task(&mut self, task: &P0S2Task<'id>, index: i64) -> Result<i64, P0S2Failure> {
        self.backing.read(Self::raw(task.descriptor),true,index)
    }
    pub(crate) fn write(&mut self, predecessor: &P0S2Owner<'id>, index: i64, value: i64) -> Result<P0S2Owner<'id>, P0S2Failure> {
        let raw = self.backing.write(Self::raw(predecessor.descriptor),index,value)?;
        Ok(P0S2Owner { descriptor: Self::descriptor(raw), brand: PhantomData })
    }
    pub(crate) fn release(&mut self, owner: &P0S2Owner<'id>) -> Result<(), P0S2Failure> {
        self.backing.release(Self::raw(owner.descriptor))
    }
}


// Interpreter-only tokens never cross the scalar host entry, source ABI, or
// captures. These methods use the very same witness/mode/cell guards as the
// branded kernel. There is one active store per admitted invocation.
impl P0S2Failure {
    pub(crate) fn status(self) -> i32 {
        match self {
            Self::Store(error) => error.status(),
            Self::IntegerOverflow | Self::SignedDivisionOverflow => crate::lir::status::STATUS_INTEGER_OVERFLOW,
            Self::DivisionByZero | Self::ModuloByZero => crate::lir::status::STATUS_INTEGER_DIVISION_BY_ZERO,
            Self::UnsupportedPrimitive => crate::lir::status::STATUS_INVALID_ENCODING_OR_CONVERSION,
            _ => crate::lir::status::STATUS_INVALID_BOUNDS,
        }
    }
}
// R12: a guard owns the exact checked root borrow, cell and successor. It is
// constructed only by the actual source-store check; no retained flag supplies
// generation or exclusivity. No allocation/callback/fallible work intervenes.
struct CheckedSourceWrite<'store> {
    root: &'store mut P0S1Root,
    cell: *mut i64,
    ordinal: u32,
    successor: u32,
}
impl CheckedSourceWrite<'_> {
    fn commit(self, value: i64) -> super::P0S2Token {
        self.root.s2_generation = self.successor;
        unsafe { self.cell.write(value); }
        super::P0S2Token::new(self.ordinal, self.successor)
    }
}
impl P0S1Store {
    fn checked_source_write(&mut self, token: super::P0S2Token, index: i64)
        -> Result<CheckedSourceWrite<'_>, P0S2Failure>
    {
        let descriptor = self.s2_descriptor(token);
        let root = P0S2Session::record_mut(self, descriptor)?;
        P0S2Session::mode(root, false)?;
        if root.s2_read_loans != 0 { return Err(P0S2Failure::NotExclusive); }
        let cell = P0S2Session::checked_cell(root, index)?;
        let successor = root.s2_generation.checked_add(1).ok_or(P0S1Failure::RequestOverflow)?;
        Ok(CheckedSourceWrite { root, cell, ordinal: token.ordinal(), successor })
    }
    fn s2_descriptor(&self, token: super::P0S2Token) -> Descriptor {
        P0S2Session::descriptor(self, P0S1Handle(token.ordinal()), token.generation())
    }
    pub(crate) fn s2_task(&self, slot: i64, count: u32) -> Result<super::P0S2Token, P0S2Failure> {
        let ordinal = u32::try_from(slot).map_err(|_| P0S2Failure::Index)?;
        if ordinal >= count { return Err(P0S2Failure::Index); }
        let token = super::P0S2Token::new(ordinal, 1);
        let root = P0S2Session::record(self, self.s2_descriptor(token))?;
        P0S2Session::mode(root, true)?;
        Ok(token)
    }
    pub(crate) fn s2_length(&self, token: super::P0S2Token) -> Result<i64, P0S2Failure> {
        let root = P0S2Session::record(self, self.s2_descriptor(token))?;
        P0S2Session::mode(root, false)?;
        i64::try_from(root.length).map_err(|_| P0S1Failure::RequestOverflow.into())
    }
    pub(crate) fn s2_read(&mut self, token: super::P0S2Token, read_only: bool, index: i64) -> Result<i64, P0S2Failure> {
        let descriptor = self.s2_descriptor(token);
        let root = P0S2Session::record_mut(self, descriptor)?;
        P0S2Session::mode(root, read_only)?;
        root.s2_read_loans = root.s2_read_loans.checked_add(1).ok_or(P0S2Failure::LoanCapacity)?;
        let result = P0S2Session::checked_cell(root, index).map(|cell| unsafe { cell.read() });
        // The loan always ends before the instruction publishes or refuses.
        root.s2_read_loans -= 1;
        result
    }
    pub(crate) fn s2_write(&mut self, token: super::P0S2Token, index: i64, value: i64) -> Result<super::P0S2Token, P0S2Failure> {
        // The guard retains the checked current root until the one commit.
        // Its construction is byte-preserving on every refusal.
        Ok(self.checked_source_write(token, index)?.commit(value))
    }
    pub(crate) fn s2_transfer(&mut self, token: super::P0S2Token) -> Result<super::P0S2Token, P0S2Failure> {
        let descriptor = self.s2_descriptor(token);
        let root = P0S2Session::record_mut(self, descriptor)?;
        P0S2Session::mode(root, false)?;
        if root.s2_read_loans != 0 { return Err(P0S2Failure::NotExclusive); }
        let generation = root.s2_generation.checked_add(1).ok_or(P0S1Failure::RequestOverflow)?;
        root.s2_generation = generation;
        Ok(super::P0S2Token::new(token.ordinal(), generation))
    }
    pub(crate) fn s2_release(&mut self, token: super::P0S2Token) -> Result<(), P0S2Failure> {
        let root = P0S2Session::record(self, self.s2_descriptor(token))?;
        P0S2Session::mode(root, false)?;
        if root.s2_read_loans != 0 { return Err(P0S2Failure::NotExclusive); }
        self.release_validated(token.ordinal());
        Ok(())
    }
    pub(crate) fn s2_has_undischarged_owner(&self) -> bool {
        (0..self.created).any(|ordinal| {
            let root = unsafe { &*self.roots.as_ptr().add(ordinal as usize) };
            root.live && (!root.s2_read_only || root.s2_read_loans != 0)
        })
    }
}

impl P0S2PreparedBacking {
    /// Uses the same raw acquire/cleanup consumer; selects first status at each
    /// failing allocator boundary before prefix cleanup begins.
    #[cfg(all(test, target_pointer_width="64"))]
    pub(crate) fn prepare_l1_controlled_for_test(profile: P0S1Profile, specs: &[P0S2BackingSpec],
        fault: Option<(u8, bool)>, prefix: &std::cell::Cell<crate::lir::interpreter::P0S2PrefixTrace>,
        select: &dyn Fn(P0S2Failure)) -> Result<Self, PreparationFailure> {
        use crate::lir::interpreter::P0S2PrefixTrace as Trace;
        Self::check_store_limits(profile, specs).map_err(|error| { select(error); (error, None) })?;
        let store = P0S1Store::new_with_metadata_allocator(profile, |layout| {
            Trace::attempt(prefix, 5, layout.size(), layout.align());
            if fault == Some((5, false)) { select(P0S1Failure::Allocation.into()); return Err(P0S1Failure::Allocation); }
            let base = std::ptr::NonNull::new(unsafe { std::alloc::alloc_zeroed(layout) }.cast::<P0S1Root>())
                .ok_or_else(|| { select(P0S1Failure::Allocation.into()); P0S1Failure::Allocation })?;
            Trace::acquired(prefix, 5, base.as_ptr() as usize, None);
            if fault == Some((5, true)) {
                select(P0S1Failure::Allocation.into());
                unsafe { std::alloc::dealloc(base.as_ptr().cast(), layout); }
                Trace::released(prefix, 5, base.as_ptr() as usize);
                return Err(P0S1Failure::Allocation);
            }
            Ok(base)
        }).map_err(|error| (error.into(), None))?;
        let mut store = store;
        if let Some((site, after)) = fault && (6..=8).contains(&site) {
            store.allocation_fault = Some(if after { super::P0S1AllocationFault::AfterAllocation { constructor: u32::from(site - 6) } }
                else { super::P0S1AllocationFault::NullBacking { constructor: u32::from(site - 6) } });
        }
        Self::acquire_observed(store, specs, Some(prefix), Some(select))
    }
}
