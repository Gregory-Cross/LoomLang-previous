use crate::compiler::lowering_plan::RepresentationId;
use crate::pcg::ids::StructureId;
use smallvec::SmallVec;

// Private S2 source/interpreter adapter; no native S2 entry is installed.
#[cfg(target_pointer_width = "64")]
#[path = "p0_s2.rs"]
pub(crate) mod p0_s2;

/// Private P0-S1-v1 calls. The sequence is a nominal semantic object;
/// EnvironmentRef is only its internal, non-host-exportable transport lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum P0S1Operation {
    NewZero,
    Length,
    Drop,
    Transfer,
}

/// An explicitly selected invocation profile, never a compiler/default limit.
/// Metadata, payload requests, initialization, and terminal cleanup are separate
/// operands so each one-short control can leave the other guards funded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P0S1Profile {
    pub root_records: u32,
    pub setup_request_bytes: u64,
    pub payload_request_bytes: u64,
    pub initialization_words: u64,
    pub terminal_records: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum P0S1Failure {
    #[error("P0-S1 invalid nonnegative length")]
    InvalidLength,
    #[error("P0-S1 checked request/addressability overflow")]
    RequestOverflow,
    #[error("P0-S1 setup request is not funded")]
    SetupBudget,
    #[error("P0-S1 payload request is not funded")]
    PayloadBudget,
    #[error("P0-S1 initialization is not funded")]
    InitializationBudget,
    #[error("P0-S1 root record is not funded")]
    RootBudget,
    #[error("P0-S1 terminal cleanup is not prepaid")]
    TerminalBudget,
    #[error("P0-S1 handled allocation failure")]
    Allocation,
    #[error("P0-S1 invalid or already discharged owner")]
    InvalidOwner,
    #[error("P0-S1 runtime ABI identity or profile protocol mismatch")]
    RuntimeIdentity,
}

impl P0S1Failure {
    pub(crate) const fn status(self) -> i32 {
        use crate::lir::status::*;
        match self {
            Self::InvalidLength | Self::InvalidOwner => STATUS_INVALID_BOUNDS,
            Self::RequestOverflow => STATUS_INTEGER_OVERFLOW,
            Self::Allocation => STATUS_OUT_OF_MEMORY,
            Self::RuntimeIdentity
            | Self::SetupBudget
            | Self::PayloadBudget
            | Self::InitializationBudget
            | Self::RootBudget
            | Self::TerminalBudget => STATUS_EXTERNAL_INPUT_DECODING_FAILURE,
        }
    }
}

/// Opaque invocation-local record ordinal. No payload address, allocation
/// identity, or stale root dereference is exposed. Records are never recycled
/// within an invocation and cannot cross the scalar host boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P0S1Handle(u32);

/// S2a opcodes have no native/backend lowering in this private interpreter slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum P0S2Operation { Import, Read, Write, ReadTask }

/// Invocation-local ordinal and generation. It contains no pointer and has no
/// scalar host decoder. Source loans cannot cross a callable/host boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct P0S2Token(u64);
impl P0S2Token {
    pub(crate) fn new(ordinal: u32, generation: u32) -> Self {
        Self(u64::from(ordinal) | (u64::from(generation) << 32))
    }
    pub(crate) fn ordinal(self) -> u32 { self.0 as u32 }
    pub(crate) fn generation(self) -> u32 { (self.0 >> 32) as u32 }
}

impl P0S1Handle {
    pub(crate) fn encode(self) -> usize {
        ((self.0 as usize) << 1) | 1
    }
    pub(crate) fn decode(raw: usize) -> Result<Self, P0S1Failure> {
        if raw & 1 == 0 {
            return Err(P0S1Failure::InvalidOwner);
        }
        u32::try_from(raw >> 1)
            .map(Self)
            .map_err(|_| P0S1Failure::InvalidOwner)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct P0S1Receipt {
    pub published_roots: u32,
    pub released_roots: u32,
    pub live_roots: u32,
    /// Successful non-null, nonempty backing acquisitions. Attempts are absent.
    pub backing_allocations: u32,
    /// Releases of those acquisitions, including pre-publication fault cleanup.
    pub backing_deallocations: u32,
    pub initialized_bytes: u64,
    pub metadata_request_bytes: u64,
    pub metadata_released_bytes: u64,
}

/// Per-invocation fault at a real constructor boundary. No process-global
/// allocator override is used; unrelated tests and ordinary callers are intact.
#[cfg(test)]
#[derive(Debug, Clone, Copy)]
pub(crate) enum P0S1AllocationFault {
    NullMetadata,
    AfterMetadataAllocation,
    NullBacking { constructor: u32 },
    AfterAllocation { constructor: u32 },
}

/// Test observations of the actual metadata allocator boundary. A substituted
/// null result records a boundary call, not an actual successful allocation.
/// This fixed diagnostic record is never admission or cleanup authority.
#[cfg(test)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct P0S1MetadataAllocationTrace {
    pub allocator_boundary_calls: u32,
    pub non_null_acquisitions: u32,
    pub deallocations_before_store: u32,
    pub requested_bytes: u64,
    pub acquired_bytes: u64,
    pub released_bytes_before_store: u64,
    pub store_returned: bool,
}

/// Store-only actual allocator request/lifetime observations. This excludes
/// fixed inline state, allocator overhead and every Interpreter allocation.
/// It supplies no precharge, publication, ownership or cleanup authority.
#[cfg(test)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct P0S1StoreAllocationTrace {
    pub metadata_request_bytes: u64,
    pub backing_boundary_calls: u32,
    pub backing_requested_bytes: u64,
    pub backing_acquired_bytes: u64,
    pub live_payload_request_bytes: u64,
    pub peak_live_payload_request_bytes: u64,
}

#[cfg(test)]
impl P0S1StoreAllocationTrace {
    pub(crate) fn arena_plus_backing_peak_request_bytes(self) -> u128 {
        u128::from(self.metadata_request_bytes) + u128::from(self.peak_live_payload_request_bytes)
    }
}

#[repr(C)]
struct P0S1Root {
    payload: *mut i64,
    length: usize,
    request_bytes: usize,
    live: bool,
    // S2 uses the seven former padding bytes on the pinned 64-bit target.
    // S1 records retain generation zero and their original handle encoding.
    #[cfg(target_pointer_width = "64")]
    s2_read_only: bool,
    #[cfg(target_pointer_width = "64")]
    s2_read_loans: u16,
    #[cfg(target_pointer_width = "64")]
    s2_generation: u32,
}

/// Fixed record arena plus individually zero-initialized backing allocations.
/// All metadata is allocated before execution; constructor and terminal paths
/// grow no Vec/HashMap/event log. Released records remain in this finite arena
/// until the invocation ends, so repeated/unknown handles refuse before memory.
pub(crate) struct P0S1Store {
    roots: std::ptr::NonNull<P0S1Root>,
    metadata_layout: std::alloc::Layout,
    capacity: u32,
    created: u32,
    remaining_payload: u64,
    remaining_initialization: u64,
    live: u32,
    released: u32,
    published: u32,
    backing_allocations: u32,
    backing_deallocations: u32,
    initialized_bytes: u64,
    #[cfg(test)]
    fail_after_allocation: bool,
    #[cfg(test)]
    fail_backing_with_null: bool,
    #[cfg(test)]
    allocation_fault: Option<P0S1AllocationFault>,
    #[cfg(test)]
    allocation_trace: P0S1StoreAllocationTrace,
}

impl P0S1Profile {
    pub const PROTOCOL_VERSION: u32 = 1;
    /// Versioned private setup admission extent: the arena request, fixed inline
    /// store/profile/receipt and one status-result slot. Other native frame slots,
    /// callable contexts and artifact/host baselines require separate accounting.
    /// This operand is not a full physical peak or allocator-usable-size claim.
    pub fn setup_request(root_records: u32) -> Result<u64, P0S1Failure> {
        if root_records == 0 {
            return Err(P0S1Failure::RootBudget);
        }
        let layout = std::alloc::Layout::array::<P0S1Root>(root_records as usize)
            .map_err(|_| P0S1Failure::RequestOverflow)?;
        u64::try_from(layout.size())
            .ok()
            .and_then(|bytes| {
                bytes.checked_add(
                    (std::mem::size_of::<Option<P0S1Store>>()
                        + std::mem::size_of::<Self>()
                        + std::mem::size_of::<P0S1Receipt>()
                        + 8) as u64,
                )
            })
            .ok_or(P0S1Failure::RequestOverflow)
    }

    pub fn single(length: i64) -> Result<Self, P0S1Failure> {
        let length = usize::try_from(length).map_err(|_| P0S1Failure::InvalidLength)?;
        let layout =
            std::alloc::Layout::array::<i64>(length).map_err(|_| P0S1Failure::RequestOverflow)?;
        Ok(Self {
            root_records: 1,
            setup_request_bytes: Self::setup_request(1)?,
            payload_request_bytes: layout.size() as u64,
            initialization_words: length as u64,
            terminal_records: 1,
        })
    }
}

impl P0S1Store {
    pub(crate) fn new(profile: P0S1Profile) -> Result<Self, P0S1Failure> {
        Self::new_with_metadata_allocator(profile, |layout| {
            std::ptr::NonNull::new(unsafe { std::alloc::alloc_zeroed(layout) }.cast())
                .ok_or(P0S1Failure::Allocation)
        })
    }

    fn new_with_metadata_allocator(
        profile: P0S1Profile,
        allocate: impl FnOnce(std::alloc::Layout) -> Result<std::ptr::NonNull<P0S1Root>, P0S1Failure>,
    ) -> Result<Self, P0S1Failure> {
        let required = P0S1Profile::setup_request(profile.root_records)?;
        if profile.setup_request_bytes < required {
            return Err(P0S1Failure::SetupBudget);
        }
        if profile.terminal_records < profile.root_records {
            return Err(P0S1Failure::TerminalBudget);
        }
        let layout = std::alloc::Layout::array::<P0S1Root>(profile.root_records as usize)
            .map_err(|_| P0S1Failure::RequestOverflow)?;
        // Every field admits the all-zero bit pattern. Null is a handled
        // failure; an allocator abort cannot return a cleanup receipt.
        let roots = allocate(layout)?;
        Ok(Self {
            roots,
            metadata_layout: layout,
            capacity: profile.root_records,
            created: 0,
            remaining_payload: profile.payload_request_bytes,
            remaining_initialization: profile.initialization_words,
            live: 0,
            released: 0,
            published: 0,
            backing_allocations: 0,
            backing_deallocations: 0,
            initialized_bytes: 0,
            #[cfg(test)]
            fail_after_allocation: false,
            #[cfg(test)]
            fail_backing_with_null: false,
            #[cfg(test)]
            allocation_fault: None,
            #[cfg(test)]
            allocation_trace: P0S1StoreAllocationTrace {
                metadata_request_bytes: layout.size() as u64,
                ..Default::default()
            },
        })
    }

    #[cfg(test)]
    pub(crate) fn new_with_allocation_fault_for_test(
        profile: P0S1Profile,
        fault: Option<P0S1AllocationFault>,
        trace: &mut P0S1MetadataAllocationTrace,
    ) -> Result<Self, P0S1Failure> {
        Self::new_with_allocation_fault_observed_for_test(profile, fault, trace, |_| {})
    }

    // The source-only witness receives the chosen Copy cause at cleanup entry.
    // Legacy S1/kernel callers use the no-op wrapper above and keep their trace.
    #[cfg(test)]
    pub(crate) fn new_with_allocation_fault_observed_for_test(
        profile: P0S1Profile,
        fault: Option<P0S1AllocationFault>,
        trace: &mut P0S1MetadataAllocationTrace,
        before_metadata_cleanup: impl FnOnce(P0S1Failure),
    ) -> Result<Self, P0S1Failure> {
        *trace = P0S1MetadataAllocationTrace::default();
        let store = Self::new_with_metadata_allocator(profile, |layout| {
            trace.allocator_boundary_calls += 1;
            trace.requested_bytes = layout.size() as u64;
            if matches!(fault, Some(P0S1AllocationFault::NullMetadata)) {
                return Err(P0S1Failure::Allocation);
            }
            let roots = std::ptr::NonNull::new(
                unsafe { std::alloc::alloc_zeroed(layout) }.cast::<P0S1Root>(),
            )
            .ok_or(P0S1Failure::Allocation)?;
            trace.non_null_acquisitions += 1;
            trace.acquired_bytes = layout.size() as u64;
            if matches!(fault, Some(P0S1AllocationFault::AfterMetadataAllocation)) {
                let error = P0S1Failure::Allocation;
                before_metadata_cleanup(error);
                unsafe { std::alloc::dealloc(roots.as_ptr().cast(), layout) };
                trace.deallocations_before_store += 1;
                trace.released_bytes_before_store = layout.size() as u64;
                return Err(error);
            }
            Ok(roots)
        })?;
        trace.store_returned = true;
        let mut store = store;
        if matches!(
            fault,
            Some(
                P0S1AllocationFault::NullBacking { .. }
                    | P0S1AllocationFault::AfterAllocation { .. }
            )
        ) && let Some(fault) = fault
        {
            store.inject_allocation_fault(fault);
        }
        Ok(store)
    }

    pub(crate) fn new_zero(&mut self, length: i64) -> Result<P0S1Handle, P0S1Failure> {
        self.new_initialized(length, None)
    }

    // Import first zeroes, then copies typed immutable input. Both writes are
    // funded before allocation; no imported descriptor is published mid-copy.
    fn new_initialized(
        &mut self,
        length: i64,
        input: Option<&[i64]>,
    ) -> Result<P0S1Handle, P0S1Failure> {
        let length = usize::try_from(length).map_err(|_| P0S1Failure::InvalidLength)?;
        if input.is_some_and(|words| words.len() != length) {
            return Err(P0S1Failure::InvalidLength);
        }
        let initialization_words = (length as u64)
            .checked_mul(if input.is_some() { 2 } else { 1 })
            .ok_or(P0S1Failure::RequestOverflow)?;
        let initialization_bytes = initialization_words
            .checked_mul(std::mem::size_of::<i64>() as u64)
            .ok_or(P0S1Failure::RequestOverflow)?;
        let layout =
            std::alloc::Layout::array::<i64>(length).map_err(|_| P0S1Failure::RequestOverflow)?;
        if self.created == self.capacity {
            return Err(P0S1Failure::RootBudget);
        }
        if layout.size() as u64 > self.remaining_payload {
            return Err(P0S1Failure::PayloadBudget);
        }
        if initialization_words > self.remaining_initialization {
            return Err(P0S1Failure::InitializationBudget);
        }
        // Preserve S1's root/payload/initialization refusal order. For an
        // admitted S1 allocation this sum is already bounded by its payload
        // reserve; S2 additionally counts the import's second write pass.
        let initialized_total = self
            .initialized_bytes
            .checked_add(initialization_bytes)
            .ok_or(P0S1Failure::RequestOverflow)?;
        let handle = P0S1Handle(self.created);
        self.created += 1; // failed attempts cannot renew finite record/request reserves
        self.remaining_payload -= layout.size() as u64;
        self.remaining_initialization -= initialization_words;
        #[cfg(test)]
        match self.allocation_fault {
            Some(P0S1AllocationFault::NullBacking { constructor }) if constructor == handle.0 => {
                self.allocation_fault = None;
                self.fail_backing_with_null = length != 0;
            }
            Some(P0S1AllocationFault::AfterAllocation { constructor })
                if constructor == handle.0 =>
            {
                self.allocation_fault = None;
                self.fail_after_allocation = length != 0;
            }
            _ => {}
        }
        // Empty backing has no allocation, but still occupies a funded record
        // and has an explicit once-only terminal obligation.
        let payload = if length == 0 {
            std::ptr::null_mut()
        } else {
            std::ptr::NonNull::new(self.allocate_zeroed_backing(layout))
                .ok_or(P0S1Failure::Allocation)?
                .as_ptr()
                .cast::<i64>()
        };
        if length != 0 {
            self.backing_allocations += 1;
            #[cfg(test)]
            {
                self.allocation_trace.backing_acquired_bytes += layout.size() as u64;
                self.allocation_trace.live_payload_request_bytes += layout.size() as u64;
                self.allocation_trace.peak_live_payload_request_bytes = self
                    .allocation_trace
                    .peak_live_payload_request_bytes
                    .max(self.allocation_trace.live_payload_request_bytes);
            }
        }
        if let Some(words) = input
            && length != 0
        {
            // The host borrow stays alive through this synchronous copy. Its
            // allocation is distinct from the destination and never consumed.
            unsafe { std::ptr::copy_nonoverlapping(words.as_ptr(), payload, length) };
        }
        self.initialized_bytes = initialized_total;
        #[cfg(test)]
        if self.fail_after_allocation {
            self.fail_after_allocation = false;
            if !payload.is_null() {
                unsafe { std::alloc::dealloc(payload.cast(), layout) };
                self.backing_deallocations += 1;
                self.allocation_trace.live_payload_request_bytes -= layout.size() as u64;
            }
            return Err(P0S1Failure::Allocation);
        }
        // Publication is the only commit: complete zero initialization and all
        // reserves precede it. No fallible action follows this store.
        unsafe {
            self.roots.as_ptr().add(handle.0 as usize).write(P0S1Root {
                payload,
                length,
                request_bytes: layout.size(),
                live: true,
                #[cfg(target_pointer_width = "64")]
                s2_read_only: input.is_some(),
                #[cfg(target_pointer_width = "64")]
                s2_read_loans: 0,
                #[cfg(target_pointer_width = "64")]
                s2_generation: if input.is_some() { 1 } else { 0 },
            });
        }
        self.published += 1;
        self.live += 1;
        Ok(handle)
    }

    fn root(&self, handle: P0S1Handle) -> Result<&P0S1Root, P0S1Failure> {
        if handle.0 >= self.created {
            return Err(P0S1Failure::InvalidOwner);
        }
        let root = unsafe { &*self.roots.as_ptr().add(handle.0 as usize) };
        if !root.live {
            return Err(P0S1Failure::InvalidOwner);
        }
        #[cfg(target_pointer_width = "64")]
        if root.s2_generation != 0 || root.s2_read_only || root.s2_read_loans != 0 {
            // An S2 descriptor cannot be laundered through an S1 ordinal.
            return Err(P0S1Failure::InvalidOwner);
        }
        Ok(root)
    }

    pub(crate) fn length(&self, handle: P0S1Handle) -> Result<i64, P0S1Failure> {
        // The loan is confined to this call; no pointer or loan survives it.
        i64::try_from(self.root(handle)?.length).map_err(|_| P0S1Failure::RequestOverflow)
    }

    pub(crate) fn release(&mut self, handle: P0S1Handle) -> Result<(), P0S1Failure> {
        self.root(handle)?;
        // The exact saved allocation witness makes valid discharge infallible,
        // with no ordinary work/budget lookup or reconstruction failure.
        self.release_validated(handle.0);
        Ok(())
    }

    fn release_validated(&mut self, ordinal: u32) {
        let root = unsafe { &mut *self.roots.as_ptr().add(ordinal as usize) };
        if !root.payload.is_null() {
            let layout = unsafe {
                std::alloc::Layout::from_size_align_unchecked(
                    root.request_bytes,
                    std::mem::align_of::<i64>(),
                )
            };
            unsafe { std::alloc::dealloc(root.payload.cast(), layout) };
            self.backing_deallocations += 1;
            #[cfg(test)]
            {
                self.allocation_trace.live_payload_request_bytes -= root.request_bytes as u64;
            }
        }
        root.payload = std::ptr::null_mut();
        root.live = false;
        self.live -= 1;
        self.released += 1;
    }

    pub(crate) fn live_roots(&self) -> u32 {
        self.live
    }

    pub(crate) fn finish(mut self) -> P0S1Receipt {
        self.discharge_all();
        let receipt = P0S1Receipt {
            published_roots: self.published,
            released_roots: self.released,
            live_roots: self.live,
            backing_allocations: self.backing_allocations,
            backing_deallocations: self.backing_deallocations,
            initialized_bytes: self.initialized_bytes,
            metadata_request_bytes: self.metadata_layout.size() as u64,
            metadata_released_bytes: self.metadata_layout.size() as u64,
        };
        unsafe { std::alloc::dealloc(self.roots.as_ptr().cast(), self.metadata_layout) };
        std::mem::forget(self);
        receipt
    }

    #[cfg(test)]
    pub(crate) fn initialized_words_for_test(
        &self,
        owner: P0S1Handle,
    ) -> Result<&[i64], P0S1Failure> {
        let root = self.root(owner)?;
        if root.length == 0 {
            return Ok(&[]);
        }
        Ok(unsafe { std::slice::from_raw_parts(root.payload, root.length) })
    }

    #[cfg(test)]
    pub(crate) fn inject_after_allocation_failure(&mut self) {
        self.fail_after_allocation = true;
    }

    fn allocate_zeroed_backing(&mut self, layout: std::alloc::Layout) -> *mut u8 {
        #[cfg(test)]
        {
            self.allocation_trace.backing_boundary_calls += 1;
            self.allocation_trace.backing_requested_bytes += layout.size() as u64;
        }
        #[cfg(test)]
        if std::mem::take(&mut self.fail_backing_with_null) {
            return std::ptr::null_mut();
        }
        unsafe { std::alloc::alloc_zeroed(layout) }
    }

    /// Substitute one null allocator result at the real constructor boundary.
    #[cfg(test)]
    pub(crate) fn inject_null_backing_result(&mut self) {
        self.fail_backing_with_null = true;
    }

    #[cfg(test)]
    pub(crate) fn inject_allocation_fault(&mut self, fault: P0S1AllocationFault) {
        self.allocation_fault = Some(fault);
    }

    #[cfg(test)]
    pub(crate) fn allocation_trace_for_test(&self) -> P0S1StoreAllocationTrace {
        self.allocation_trace
    }

    /// Prepaid terminal reserve covers every created record, even when normal
    /// interpreter fuel or the constructor's remaining ordinary allowance is 0.
    pub(crate) fn discharge_all(&mut self) {
        for i in 0..self.created {
            if unsafe { (*self.roots.as_ptr().add(i as usize)).live } {
                self.release_validated(i);
            }
        }
    }
}

impl Drop for P0S1Store {
    fn drop(&mut self) {
        self.discharge_all();
        unsafe { std::alloc::dealloc(self.roots.as_ptr().cast(), self.metadata_layout) };
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LirType {
    I64,
    F64,
    Ptr,
    I32,
    I16,
    I8,
    Bool,
    FunctionRef,
    EnvironmentRef,
    /// Exclusive destruction capability passed only to generated drop glue.
    DroppingEnvironmentRef,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbiParameterRole {
    HiddenEnvironment,
    User,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParameterOwnership {
    Trivial,
    Borrowed,
    Consumed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorrowSource {
    Static,
    Parameter(u16),
    HiddenEnvironment,
    Projection,
    StackEnvironment {
        owner: crate::pcg::ids::DefId,
        slot: crate::lir::ids::StackEnvironmentSlot,
    },
    StackDictionary {
        owner: crate::pcg::ids::DefId,
        slot: crate::lir::ids::StackDictionarySlot,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultOwnership {
    Trivial,
    Produced,
    BorrowedFrom(BorrowSource),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbiParameter {
    pub ty: LirType,
    pub representation: RepresentationId,
    pub role: AbiParameterRole,
    pub ownership: ParameterOwnership,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbiResult {
    pub ty: LirType,
    pub representation: RepresentationId,
    pub ownership: ResultOwnership,
}

#[derive(Clone, PartialEq, Eq)]
pub struct AbiSignature {
    pub params: SmallVec<[AbiParameter; 4]>,
    pub returns: SmallVec<[AbiResult; 2]>,
    /// Complete semantic sum groups; part of callable and indirect ABI identity.
    pub sum_groups: Vec<SumGroupDescriptor>,
    /// Raw custody declaration; None keeps every legacy identity and output.
    pub custody_profile: Option<Box<AbiCustodyProfile>>,
}

mod custody_profile;
pub use custody_profile::{
    AbiCustodyBorrowSource, AbiCustodyGroup, AbiCustodyOwnership, AbiCustodyProfile,
};

impl std::fmt::Debug for AbiSignature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut value = f.debug_struct("AbiSignature");
        value.field("params", &self.params);
        value.field("returns", &self.returns);
        value.field("sum_groups", &self.sum_groups);
        if let Some(profile) = &self.custody_profile {
            value.field("custody_profile", profile);
        }
        value.finish()
    }
}

/// Metadata only: this version does not authorize group custody or payload use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SumGroupBoundary {
    Parameter,
    Result,
}

/// One logical ABI lane can expand into several physical fields (a callable
/// remains one logical EnvironmentRef but has code and environment fields).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SumGroupLogicalComponent {
    pub position: usize,
    pub ty: LirType,
    pub representation: RepresentationId,
    pub physical_range: std::ops::Range<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SumGroupPhysicalComponent {
    pub logical_position: usize,
    pub subcomponent: usize,
    pub memory: crate::lir::module::RepresentationMemoryComponent,
}

/// Exact semantic and physical identity of one materialized sum occurrence.
/// Layout memory paths, component ranges, and per-variant managed sets remain
/// distinct from absolute logical ABI positions. Unit contributes no lane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SumGroupDescriptor {
    pub version: u16,
    pub boundary: SumGroupBoundary,
    pub semantic_root: crate::pcg::ids::SemanticObjectId,
    pub semantic_sum: crate::pcg::ids::SemanticObjectId,
    pub path: Box<[usize]>,
    pub tag_position: usize,
    pub logical_range: std::ops::Range<usize>,
    pub logical: Vec<SumGroupLogicalComponent>,
    pub physical: Vec<SumGroupPhysicalComponent>,
    pub layout: crate::compiler::representation_classifier::MaterializedSumLayout,
}

impl SumGroupDescriptor {
    pub const VERSION: u16 = 1;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureLocation {
    Elided,
    DirectComponent {
        index: u16,
    },
    EnvironmentField {
        field: crate::lir::ids::CaptureFieldId,
        offset: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureLayoutEntry {
    pub binder: crate::pcg::ids::MonoBinderId,
    pub representation: RepresentationId,
    pub location: CaptureLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldOwnership {
    Trivial,
    Borrowed,
    Owned,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosureField {
    pub capture: crate::lir::ids::CaptureFieldId,
    pub representation: RepresentationId,
    pub offset: u32,
    pub ownership: FieldOwnership,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalClosureLayout {
    /// Contains environment payload fields only. Callable code is a separate
    /// FunctionRef component of the native callable bundle.
    pub fields: Vec<ClosureField>,
    pub payload_size: u32,
    pub payload_alignment: u32,
}

pub type ClosureLayout = PhysicalClosureLayout;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropAction {
    ReleaseField {
        field: crate::lir::ids::CaptureFieldId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropPlan {
    pub layout: crate::lir::ids::ClosureLayoutId,
    pub actions: Vec<DropAction>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosureRepresentation {
    pub code_type: LirType,
    pub environment_type: LirType,
    pub entry_signature: crate::lir::ids::AbiSignatureId,
    pub environment_layout: crate::lir::ids::ClosureLayoutId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallableRepresentation {
    Static {
        function: crate::lir::ids::LirFunctionId,
    },
    Closure {
        code: crate::lir::ids::ValueId,
        environment: crate::lir::ids::ValueId,
        signature: crate::lir::ids::AbiSignatureId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PassBy {
    Register(SmallVec<[LirType; 6]>),
    StackAggregate(u32), // LayoutId
    HeapPointer(u32),    // LayoutId
    ZeroSized,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConcreteMorphismSignature {
    pub source: StructureId,
    pub target: StructureId,
}
