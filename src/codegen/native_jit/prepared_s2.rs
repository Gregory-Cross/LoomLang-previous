//! First native prepared-consumer core. No artifact/native-source entry is installed.
//! Raw capture backing remains provisional; R1 must bind its real RC consumer.
// Public S2 native admission is HELD: prepare, prepare_inner and finish are
// compiled only for tests, so the names only they use are imported only there.
#[cfg(test)]
use super::{NativeS2CaptureDescriptor, rc_program_allocation_layout};
#[cfg(test)]
use crate::lir::backend_legal::RcPayloadLayout;
#[cfg(test)]
use crate::lir::interpreter::P0S2PrefixTrace as Trace;
use crate::lir::types::p0_s2::{P0S2Failure, P0S2PreparedBacking};
#[cfg(test)]
use crate::lir::types::p0_s2::P0S2BackingSpec;
use crate::lir::types::{P0S1Failure, P0S1Receipt, P0S2Token};
#[cfg(test)]
use crate::lir::types::P0S1Profile;
use std::alloc::{Layout, dealloc};
#[cfg(test)]
use std::alloc::alloc;
#[cfg(test)]
use std::cell::Cell;
use std::marker::PhantomData;
use std::ptr::NonNull;

#[cfg_attr(not(test), allow(dead_code))] // public S2 native admission is HELD; reached only from tests
pub(crate) const NATIVE_S2_HOLDER_ENVELOPE: u64 = 384;
pub(crate) const NATIVE_S2_TICKET_BYTES: usize = 32;
#[cfg_attr(not(test), allow(dead_code))] // public S2 native admission is HELD; reached only from tests
pub(crate) const NATIVE_S2_RC_BYTES: u64 = 40;
#[cfg_attr(not(test), allow(dead_code))] // public S2 native admission is HELD; reached only from tests
pub(crate) const NATIVE_S2_RC_INIT_WORDS: u64 = 10;
#[cfg_attr(not(test), allow(dead_code))] // public S2 native admission is HELD; reached only from tests
type PreparationFailure = (P0S2Failure, Option<P0S1Receipt>);

/// Native words refer to this secured table, never to payload or arbitrary memory.
/// Raw word APIs are only for a future source-validated internal generated ABI.
#[repr(C)]
#[derive(Clone, Copy)]
struct Ticket {
    scope: usize,
    token: P0S2Token,
    live: bool,
    writable: bool,
    reserved: [u8; 14],
}
impl Default for Ticket {
    fn default() -> Self {
        Self {
            scope: 0,
            token: P0S2Token::new(0, 0),
            live: false,
            writable: false,
            reserved: [0; 14],
        }
    }
}

/// Fixed raw allocation: request and deallocation use the same saved Layout.
/// All records are initialized before the table is exposed to an operation.
struct PreparedTickets<'o> {
    base: NonNull<Ticket>,
    layout: Layout,
    length: usize,
    #[cfg(test)]
    trace: Option<&'o Cell<Trace>>,
    marker: PhantomData<&'o ()>,
}
impl PreparedTickets<'_> {
    fn as_ptr(&self) -> *const Ticket {
        self.base.as_ptr()
    }
    fn len(&self) -> usize {
        self.length
    }
}
impl std::ops::Index<usize> for PreparedTickets<'_> {
    type Output = Ticket;
    fn index(&self, index: usize) -> &Ticket {
        assert!(index < self.length);
        unsafe { &*self.base.as_ptr().add(index) }
    }
}
impl std::ops::IndexMut<usize> for PreparedTickets<'_> {
    fn index_mut(&mut self, index: usize) -> &mut Ticket {
        assert!(index < self.length);
        unsafe { &mut *self.base.as_ptr().add(index) }
    }
}
impl Drop for PreparedTickets<'_> {
    fn drop(&mut self) {
        unsafe {
            dealloc(self.base.as_ptr().cast(), self.layout);
        }
        #[cfg(test)]
        if let Some(trace) = self.trace {
            Trace::released(trace, 0, self.base.as_ptr() as usize);
        }
    }
}

/// This block has no logical RC object/header/capture until a validated native
/// constructor is connected. It can only be moved or freed with its original Layout.
pub(super) struct ProvisionalCapture<'o> {
    base: NonNull<u8>,
    layout: Layout,
    #[cfg(test)]
    trace: Option<&'o Cell<Trace>>,
    marker: PhantomData<&'o ()>,
}
impl ProvisionalCapture<'_> {
    /// Affine transfer into the actual runtime ObjectRecord; no second allocation.
    /// Only capture_for_runtime's unobserved grant may be transferred.
    pub(super) fn into_runtime_parts(self) -> (NonNull<u8>,Layout) {
        let grant=std::mem::ManuallyDrop::new(self);
        (grant.base,grant.layout)
    }
}
impl Drop for ProvisionalCapture<'_> {
    fn drop(&mut self) {
        unsafe {
            dealloc(self.base.as_ptr(), self.layout);
        }
        #[cfg(test)]
        if let Some(trace) = self.trace {
            Trace::released(trace, 1, self.base.as_ptr() as usize);
        }
    }
}

#[cfg_attr(not(test), allow(dead_code))] // public S2 native admission is HELD; reached only from tests
pub(crate) struct NativeS2Completion {
    pub(crate) first_failure: Option<P0S2Failure>,
    pub(crate) store: P0S1Receipt,
    /// Whether the raw block was transferred into a real runtime RC object.
    /// Publication and complete native-source admission are separate obligations.
    pub(crate) capture_activated: bool,
}

/// Affine preparation owner. Ticket capacity is fixed before any store root.
/// Runtime bookkeeping/artifact/caller-source authorization is not minted here.
pub(crate) struct NativePreparedS2<'o> {
    backing: Option<P0S2PreparedBacking>,
    tickets: PreparedTickets<'o>,
    next_ticket: usize,
    capture: Option<ProvisionalCapture<'o>>,
    first_failure: Option<P0S2Failure>,
    #[cfg(test)]
    trace: Option<&'o Cell<Trace>>,
    marker: PhantomData<&'o ()>,
}

impl NativePreparedS2<'static> {
    #[cfg(test)] // public S2 native admission is HELD; reached only from tests
    pub(crate) fn prepare(
        profile: P0S1Profile,
        tasks: [&[i64]; 2],
        arena: i64,
        ticket_slots: usize,
        descriptor: NativeS2CaptureDescriptor,
    ) -> Result<Self, PreparationFailure> {
        Self::prepare_inner(
            profile,
            tasks,
            arena,
            ticket_slots,
            descriptor,
            #[cfg(test)]
            None,
            #[cfg(test)]
            None,
        )
    }
}
impl<'o> NativePreparedS2<'o> {
    #[cfg_attr(not(test), allow(dead_code))] // public S2 native admission is HELD; reached only from tests
    pub(crate) fn required_setup(ticket_slots: usize) -> Result<u64, P0S2Failure> {
        let tickets = u64::try_from(ticket_slots)
            .map_err(|_| P0S1Failure::RequestOverflow)?
            .checked_mul(NATIVE_S2_TICKET_BYTES as u64)
            .ok_or(P0S1Failure::RequestOverflow)?;
        NATIVE_S2_HOLDER_ENVELOPE
            .checked_add(3 * 32)
            .and_then(|n| n.checked_add(tickets))
            .and_then(|n| n.checked_add(NATIVE_S2_RC_BYTES))
            .ok_or(P0S1Failure::RequestOverflow.into())
    }

    #[cfg(test)]
    pub(crate) fn prepare_observed(
        profile: P0S1Profile,
        tasks: [&[i64]; 2],
        arena: i64,
        ticket_slots: usize,
        descriptor: NativeS2CaptureDescriptor,
        fault: Option<(u8, bool)>,
        trace: &'o Cell<Trace>,
    ) -> Result<Self, PreparationFailure> {
        Self::prepare_inner(
            profile,
            tasks,
            arena,
            ticket_slots,
            descriptor,
            Some(trace),
            fault,
        )
    }

    #[cfg(test)] // public S2 native admission is HELD; reached only from tests
    fn prepare_inner(
        profile: P0S1Profile,
        tasks: [&[i64]; 2],
        arena: i64,
        ticket_slots: usize,
        descriptor: NativeS2CaptureDescriptor,
        #[cfg(test)] trace: Option<&'o Cell<Trace>>,
        #[cfg(test)] fault: Option<(u8, bool)>,
    ) -> Result<Self, PreparationFailure> {
        let refuse = |e: P0S2Failure| (e, None);
        if profile.root_records != 3
            || ticket_slots < 4
            || (std::mem::size_of::<Self>()
                + std::mem::size_of::<P0S1Profile>()
                + std::mem::size_of::<NativeS2Completion>()
                + std::mem::size_of::<i64>()) as u64
                > NATIVE_S2_HOLDER_ENVELOPE
            || std::mem::size_of::<Ticket>() != NATIVE_S2_TICKET_BYTES
            || std::mem::align_of::<Ticket>() != 8
        {
            return Err(refuse(P0S2Failure::PreparedShape));
        }
        if descriptor.payload_size != 8
            || descriptor.payload_alignment != 8
            || !matches!(descriptor.payload, RcPayloadLayout::Closure(_))
            || descriptor.identity.is_none()
        {
            return Err(refuse(P0S2Failure::PreparedShape));
        }
        let rc_layout = rc_program_allocation_layout(descriptor.native_descriptor())
            .ok_or_else(|| refuse(P0S1Failure::RequestOverflow.into()))?;
        if rc_layout.size() as u64 != NATIVE_S2_RC_BYTES || rc_layout.align() != 8 {
            return Err(refuse(P0S2Failure::PreparedShape));
        }
        // Falsify the independent 32-byte root stride through the unchanged
        // store layout consumer, without exporting its private record type.
        let three_roots = P0S1Profile::setup_request(3).map_err(|error| refuse(error.into()))?;
        let one_root = P0S1Profile::setup_request(1).map_err(|error| refuse(error.into()))?;
        if three_roots.checked_sub(one_root) != Some(64) {
            return Err(refuse(P0S2Failure::PreparedShape));
        }
        let setup = Self::required_setup(ticket_slots).map_err(refuse)?;
        if profile.setup_request_bytes < setup {
            return Err(refuse(P0S1Failure::SetupBudget.into()));
        }
        if profile.terminal_records < 5 {
            return Err(refuse(P0S1Failure::TerminalBudget.into()));
        }
        let ticket_work = u64::try_from(ticket_slots)
            .map_err(|_| refuse(P0S1Failure::RequestOverflow.into()))?
            .checked_mul(9)
            .ok_or_else(|| refuse(P0S1Failure::RequestOverflow.into()))?;
        let native_initialization = NATIVE_S2_RC_INIT_WORDS
            .checked_add(ticket_work)
            .ok_or_else(|| refuse(P0S1Failure::RequestOverflow.into()))?;
        let initialization = profile
            .initialization_words
            .checked_sub(native_initialization)
            .ok_or_else(|| refuse(P0S1Failure::InitializationBudget.into()))?;
        let ticket_layout = Layout::array::<Ticket>(ticket_slots)
            .map_err(|_| refuse(P0S1Failure::RequestOverflow.into()))?;
        let specs = [
            P0S2BackingSpec::task(
                i64::try_from(tasks[0].len())
                    .map_err(|_| refuse(P0S1Failure::RequestOverflow.into()))?,
            ),
            P0S2BackingSpec::task(
                i64::try_from(tasks[1].len())
                    .map_err(|_| refuse(P0S1Failure::RequestOverflow.into()))?,
            ),
            P0S2BackingSpec::arena(arena),
        ];
        let native_requests = (ticket_layout.size() as u64)
            .checked_add(NATIVE_S2_RC_BYTES)
            .ok_or_else(|| refuse(P0S1Failure::RequestOverflow.into()))?;
        let sequence_profile = P0S1Profile {
            setup_request_bytes: profile
                .setup_request_bytes
                .checked_sub(native_requests)
                .ok_or_else(|| refuse(P0S1Failure::SetupBudget.into()))?,
            initialization_words: initialization,
            terminal_records: profile.terminal_records - 2,
            ..profile
        };
        P0S2PreparedBacking::source_fit(sequence_profile, &specs).map_err(refuse)?;
        #[cfg(test)]
        if fault.is_some_and(|(site, _)| ![0, 1, 5, 6, 7, 8].contains(&site)) {
            return Err(refuse(P0S2Failure::PreparedShape));
        }
        #[cfg(test)]
        if let Some(trace) = trace {
            Trace::attempt(trace, 0, ticket_layout.size(), ticket_layout.align());
            if fault == Some((0, false)) {
                return Err(refuse(P0S1Failure::Allocation.into()));
            }
        }
        let ticket_base = NonNull::new(unsafe { alloc(ticket_layout) }.cast::<Ticket>())
            .ok_or_else(|| refuse(P0S1Failure::Allocation.into()))?;
        let tickets = PreparedTickets {
            base: ticket_base,
            layout: ticket_layout,
            length: ticket_slots,
            #[cfg(test)]
            trace,
            marker: PhantomData,
        };
        #[cfg(test)]
        if let Some(trace) = trace {
            Trace::acquired(trace, 0, ticket_base.as_ptr() as usize, None);
        }
        for index in 0..ticket_slots {
            unsafe {
                ticket_base.as_ptr().add(index).write(Ticket::default());
            }
        }
        #[cfg(test)]
        if fault == Some((0, true)) {
            return Err(refuse(P0S1Failure::Allocation.into()));
        }
        #[cfg(test)]
        if let Some(trace) = trace {
            Trace::attempt(trace, 1, rc_layout.size(), rc_layout.align());
            if fault == Some((1, false)) {
                return Err(refuse(P0S1Failure::Allocation.into()));
            }
        }
        let base = NonNull::new(unsafe { alloc(rc_layout) })
            .ok_or_else(|| refuse(P0S1Failure::Allocation.into()))?;
        let capture = ProvisionalCapture {
            base,
            layout: rc_layout,
            #[cfg(test)]
            trace,
            marker: PhantomData,
        };
        #[cfg(test)]
        if let Some(trace) = trace {
            Trace::acquired(trace, 1, base.as_ptr() as usize, None);
        }
        #[cfg(test)]
        if fault == Some((1, true)) {
            return Err(refuse(P0S1Failure::Allocation.into()));
        }
        #[cfg(test)]
        let prepared = if let Some(trace) = trace {
            let mut metadata = Default::default();
            P0S2PreparedBacking::prepare_source_observed_for_test(
                sequence_profile,
                &specs,
                fault.filter(|(site, _)| *site >= 5),
                &mut metadata,
                trace,
            )
        } else {
            P0S2PreparedBacking::prepare(sequence_profile, &specs)
        };
        #[cfg(not(test))]
        let prepared = P0S2PreparedBacking::prepare(sequence_profile, &specs);
        let mut owner = Self {
            backing: Some(prepared?),
            tickets,
            next_ticket: 0,
            capture: Some(capture),
            first_failure: None,
            #[cfg(test)]
            trace,
            marker: PhantomData,
        };
        // All six native preparation sites have succeeded before an import root.
        for (slot, words) in tasks.into_iter().enumerate() {
            let result = owner.backing.as_mut().unwrap().source_import(words);
            if let Err(error) = result {
                owner.first_failure.get_or_insert(error);
                let done = owner.finish();
                return Err((error, Some(done.store)));
            }
            let token = owner
                .backing
                .as_ref()
                .unwrap()
                .source_task(slot as i64)
                .expect("complete typed import just activated its slot");
            owner.issue(token, false);
        }
        Ok(owner)
    }

    fn issue(&mut self, token: P0S2Token, writable: bool) -> i64 {
        assert!(self.next_ticket < self.tickets.len());
        let index = self.next_ticket;
        self.next_ticket += 1;
        let scope = self.tickets.as_ptr() as usize;
        self.tickets[index] = Ticket {
            scope,
            token,
            live: true,
            writable,
            reserved: [0; 14],
        };
        // Address identity is a checked internal carrier, not source authority.
        ((unsafe { self.tickets.as_ptr().add(index) } as usize) | 1) as i64
    }

    fn decode(&self, word: i64, writable: bool) -> Result<(usize, P0S2Token), P0S2Failure> {
        let word = word as usize;
        if word & 1 == 0 {
            return Err(P0S2Failure::ForeignRoot);
        }
        let address = word & !1;
        let base = self.tickets.as_ptr() as usize;
        let offset = address.checked_sub(base).ok_or(P0S2Failure::ForeignRoot)?;
        if offset % NATIVE_S2_TICKET_BYTES != 0
            || offset / NATIVE_S2_TICKET_BYTES >= self.tickets.len()
        {
            return Err(P0S2Failure::ForeignRoot);
        }
        let index = offset / NATIVE_S2_TICKET_BYTES;
        let ticket = &self.tickets[index]; // safe lookup, never dereference caller address
        if ticket.scope != base {
            return Err(P0S2Failure::ForeignRoot);
        }
        if !ticket.live {
            return Err(P0S2Failure::StaleOwner);
        }
        if ticket.writable != writable {
            return Err(P0S2Failure::WrongMode);
        }
        Ok((index, ticket.token))
    }

    fn successor_slot(&self) -> Result<(), P0S2Failure> {
        if self.next_ticket == self.tickets.len() {
            Err(P0S2Failure::PreparedPopulation)
        } else {
            Ok(())
        }
    }

    fn operation(&mut self, operation: i32, a: i64, b: i64, c: i64) -> Result<i64, P0S2Failure> {
        match operation {
            0 => {
                let slot = usize::try_from(a).map_err(|_| P0S2Failure::Index)?;
                if slot >= 2 {
                    return Err(P0S2Failure::Index);
                }
                Ok(((unsafe { self.tickets.as_ptr().add(slot) } as usize) | 1) as i64)
            }
            1 | 2 => {
                let (_, token) = self.decode(a, operation == 2)?;
                self.backing
                    .as_mut()
                    .unwrap()
                    .source_read(token, operation == 1, b)
            }
            3 => {
                let (index, token) = self.decode(a, true)?;
                self.successor_slot()?; // no write commit without a secured successor record
                let next = self.backing.as_mut().unwrap().source_write(token, b, c)?;
                self.tickets[index].live = false;
                Ok(self.issue(next, true))
            }
            4 => {
                self.successor_slot()?;
                let token = self.backing.as_mut().unwrap().source_new_zero(a)?;
                Ok(self.issue(token, true))
            }
            5 => {
                let (_, token) = self.decode(a, true)?;
                self.backing.as_ref().unwrap().source_length(token)
            }
            6 => {
                let (index, token) = self.decode(a, true)?;
                self.successor_slot()?;
                let next = self.backing.as_mut().unwrap().source_transfer(token)?;
                self.tickets[index].live = false;
                Ok(self.issue(next, true))
            }
            7 => {
                let (index, token) = self.decode(a, true)?;
                #[cfg(test)]
                if let Some(trace) = self.trace {
                    let mut observed = trace.get();
                    let result = self
                        .backing
                        .as_mut()
                        .unwrap()
                        .source_release_recorded(token, &mut observed);
                    trace.set(observed);
                    result?;
                    self.tickets[index].live = false;
                    return Ok(0);
                }
                self.backing.as_mut().unwrap().source_release(token)?;
                self.tickets[index].live = false;
                Ok(0)
            }
            _ => Err(P0S1Failure::InvalidOwner.into()),
        }
    }

    /// Address domain only: used to exclude immutable/native owner overlap at installation.
    #[cfg_attr(not(test), allow(dead_code))] // public S2 native admission is HELD; reached only from tests
    pub(crate) fn ticket_domain_contains(&self, word: usize) -> bool {
        if word & 1 == 0 { return false; }
        (word & !1).checked_sub(self.tickets.as_ptr() as usize)
            .is_some_and(|offset| offset % NATIVE_S2_TICKET_BYTES == 0
                && offset / NATIVE_S2_TICKET_BYTES < self.tickets.len())
    }

    /// Required cleanup bypasses the normal first-error operation refusal.
    /// A valid owning ticket still discharges even after an earlier indexed error.
    pub(crate) fn release_for_required_cleanup(&mut self, word: i64) -> Result<(),P0S2Failure> {
        match self.operation(7,word,0,0) {
            Ok(_)=>Ok(()),
            Err(error)=>{ self.first_failure.get_or_insert(error); Err(error) }
        }
    }

    #[cfg_attr(not(test), allow(dead_code))] // public S2 native admission is HELD; reached only from tests
    pub(crate) fn first_failure(&self) -> Option<P0S2Failure> {
        self.first_failure
    }

    #[cfg(test)]
    pub(crate) fn ticket_census_for_test(&self) -> (usize, usize, usize) {
        (
            self.next_ticket,
            self.tickets.len(),
            self.tickets.as_ptr() as usize,
        )
    }

    /// Observation repeats the checked metadata/payload lookup, without issuing
    /// a ticket, changing a generation or replacing the stored first status.
    #[cfg(test)]
    pub(crate) fn owner_snapshot_for_test(
        &mut self,
        word: i64,
        index: i64,
    ) -> Result<(usize, u32, i64), P0S2Failure> {
        let (_, token) = self.decode(word, true)?;
        let backing = self.backing.as_mut().unwrap();
        let (identity, generation) = backing.source_payload_identity_for_test(token)?;
        let value = backing.source_read(token, false, index)?;
        Ok((identity, generation, value))
    }

    /// The current bridge transfers only an unobserved grant. Observer custody
    /// cannot be silently lost when the runtime becomes the physical owner.
    pub(super) fn capture_for_runtime(&self) -> Result<(NonNull<u8>,Layout),P0S2Failure> {
        if let Some(error)=self.first_failure { return Err(error); }
        let capture=self.capture.as_ref().ok_or(P0S2Failure::PreparedShape)?;
        #[cfg(test)]
        if capture.trace.is_some() { return Err(P0S1Failure::RuntimeIdentity.into()); }
        Ok((capture.base,capture.layout))
    }
    pub(super) fn take_capture_for_runtime(&mut self) -> Result<ProvisionalCapture<'o>,P0S2Failure> {
        self.capture_for_runtime()?;
        self.capture.take().ok_or(P0S2Failure::PreparedShape)
    }
    pub(super) fn note_native_constructor_refusal(&mut self) {
        self.first_failure.get_or_insert(P0S1Failure::Allocation.into());
    }

    #[cfg(test)] // public S2 native admission is HELD; reached only from tests
    pub(crate) fn finish(mut self) -> NativeS2Completion {
        let capture_activated=self.capture.is_none();
        if self.backing.as_ref().unwrap().source_incomplete() {
            self.first_failure
                .get_or_insert(P0S2Failure::UndischargedOwner);
        }
        drop(self.capture.take()); // unused raw grant; active runtime record was discharged by context
        #[cfg(test)]
        let store = if let Some(trace) = self.trace {
            let mut observed = trace.get();
            let receipt = self
                .backing
                .take()
                .unwrap()
                .finish_source_observed_for_test(&mut observed);
            trace.set(observed);
            receipt
        } else {
            self.backing.take().unwrap().finish()
        };
        #[cfg(not(test))]
        let store = self.backing.take().unwrap().finish();
        NativeS2Completion {
            first_failure: self.first_failure,
            store,
            capture_activated,
        }
    }
}

impl Drop for NativePreparedS2<'_> {
    fn drop(&mut self) {
        // Every abandoned scope still consumes the actual prepared owner.
        drop(self.capture.take());
        if self.backing.is_some() {
            #[cfg(test)]
            if let Some(trace) = self.trace {
                let mut observed = trace.get();
                self.backing
                    .take()
                    .unwrap()
                    .finish_source_observed_for_test(&mut observed);
                trace.set(observed);
            }
            if let Some(backing) = self.backing.take() {
                backing.finish();
            }
        }
        // PreparedTickets drops the physical table after this method, using its
        // original Layout. It has no growing collection or allocation callback.
    }
}

/// Proposed internal helper ABI, deliberately not registered with the JIT yet.
/// # Safety
/// state must be uniquely borrowed and output must be writable, disjoint from
/// state and every owned backing, on the same thread for this synchronous call.
/// Ticket words must come from this active scope's validated generated frame;
/// they may not escape or be replayed across disposal/reallocation.
pub(crate) unsafe extern "C" fn native_s2_call(
    state: *mut std::ffi::c_void,
    operation: i32,
    a: i64,
    b: i64,
    c: i64,
    output: *mut i64,
) -> i32 {
    if state.is_null() {
        return P0S1Failure::InvalidOwner.status();
    }
    let state = unsafe { &mut *state.cast::<NativePreparedS2<'_>>() };
    if let Some(error) = state.first_failure {
        return error.status();
    }
    if output.is_null() {
        let error = P0S2Failure::from(P0S1Failure::InvalidOwner);
        state.first_failure.get_or_insert(error);
        return error.status();
    }
    match state.operation(operation, a, b, c) {
        Ok(value) => {
            unsafe {
                output.write(value);
            }
            0
        }
        Err(error) => {
            state.first_failure.get_or_insert(error);
            error.status()
        }
    }
}
