//! Opt-in test recorder attached to the existing G2 Counting allocator.
//! Observations never select a backend, change a request or feed a compiler guard.
//! A valid trace is boundary evidence, not a backend rate or linkage certificate.
use std::alloc::Layout;
use std::cell::{Cell, UnsafeCell};
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

pub(crate) const CAPACITY: usize = 1;
pub(crate) const ARITHMETIC: usize = 2;
pub(crate) const CUSTODY: usize = 4;
pub(crate) const REENTRY: usize = 8;
pub(crate) const NESTED: usize = 16;
pub(crate) const STALE: usize = 32;
pub(crate) const TLS_UNAVAILABLE: usize = 64;
static ACTIVE: AtomicU64 = AtomicU64::new(0);
static EPOCH: AtomicU64 = AtomicU64::new(0);
// One atomic word linearizes acquisition/rejection, fault publication and close.
// Low seven bits are sticky flags; high 57 are a nonwrapping epoch.
// No thread receives a State pointer through this word.
const FLAG_BITS: u32 = 7;
const FLAG_MASK: u64 = (1 << FLAG_BITS) - 1;
const MAX_EPOCH: u64 = u64::MAX >> FLAG_BITS;
fn latch_epoch(word: u64) -> u64 {
    word >> FLAG_BITS
}
fn latch_arm(latch: &AtomicU64, epoch: u64) -> Result<(), u64> {
    // Rejection is itself a successful CAS, together with its fault. A failed
    // CAS reevaluates the word and may acquire a newly vacant latch.
    let old = latch
        .fetch_update(Relaxed, Relaxed, |word| {
            Some(if word == 0 {
                epoch << FLAG_BITS
            } else {
                word | NESTED as u64
            })
        })
        .expect("unconditional update");
    if old == 0 {
        Ok(())
    } else {
        Err(latch_epoch(old))
    }
}
fn latch_fault(latch: &AtomicU64, epoch: u64, flags: usize) {
    if epoch == 0 {
        return;
    }
    let _ = latch.fetch_update(Relaxed, Relaxed, |word| {
        (latch_epoch(word) == epoch).then_some(word | flags as u64)
    });
}
fn fault_epoch(epoch: u64, flags: usize) {
    latch_fault(&ACTIVE, epoch, flags);
}
fn latch_close(latch: &AtomicU64, epoch: u64) -> Option<usize> {
    if epoch == 0 {
        return None;
    }
    latch
        .fetch_update(Relaxed, Relaxed, |word| {
            (latch_epoch(word) == epoch).then_some(0)
        })
        .ok()
        .map(|word| (word & FLAG_MASK) as usize)
}
fn reject_new_if_active() -> bool {
    ACTIVE
        .fetch_update(Relaxed, Relaxed, |word| {
            (word != 0).then_some(word | NESTED as u64)
        })
        .is_ok()
}
thread_local! {
    static CURRENT: Cell<*mut UnsafeCell<State>> = const { Cell::new(std::ptr::null_mut()) };
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Method {
    #[default]
    Empty,
    Alloc,
    Zeroed,
    Realloc,
    Dealloc,
}
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Event {
    pub method: Method,
    pub old_pointer: usize,
    pub pointer: usize,
    pub size: usize,
    pub align: usize,
    pub new_size: usize,
    pub generation: u64,
    pub predecessor: u64,
    pub in_place: bool,
    pub operation: u64,
    pub row: &'static str,
    pub live_requested: usize,
    pub completed: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Marker {
    pub event_cursor: usize,
    pub generation: u64,
    pub row: &'static str,
    pub action: &'static str,
    pub actual_type: &'static str,
    pub operation: u64,
    pub parent: u64,
    pub pointer: usize,
    pub len: usize,
    pub capacity: Option<usize>,
    pub stride: usize,
    pub align: usize,
}
#[derive(Clone, Copy, Debug, Default)]
struct Live {
    pointer: usize,
    size: usize,
    align: usize,
    generation: u64,
    active: bool,
    carry_in: bool,
    row: &'static str,
}
struct State {
    events: Vec<Event>,
    markers: Vec<Marker>,
    live: Vec<Live>,
    e: usize,
    m: usize,
    flags: usize,
    bytes: usize,
    peak: usize,
    generation: u64,
    operation_serial: u64,
    operation: u64,
    row: &'static str,
    epoch: u64,
    diagnostic_bytes: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SetupError {
    Bounds,
    Allocation,
    AlreadyArmed,
    Tls,
}
pub(crate) struct Session {
    state: Option<Box<UnsafeCell<State>>>,
    _thread: PhantomData<Rc<()>>,
}
pub(crate) struct Armed<'a> {
    pointer: *mut UnsafeCell<State>,
    epoch: u64,
    _owner: PhantomData<&'a mut Session>,
    _thread: PhantomData<Rc<()>>,
}
pub(crate) struct Trace {
    pub epoch: u64,
    pub events: Vec<Event>,
    pub markers: Vec<Marker>,
    pub flags: usize,
    pub live_requested: usize,
    pub peak_requested: usize,
    pub exported_generations: usize,
    pub carry_in_generations: usize,
    pub diagnostic_bytes: usize,
}
impl Trace {
    fn report(&self) {
        // Called only after this window's TLS has detached. Full raw records,
        // including invalid traces, are diagnostic owners outside the kernel.
        println!(
            "M2_TRACE_SUMMARY epoch={} flags={} events={} markers={} live={} peak={} exported={} carry_in={} diagnostic_bytes={}",
            self.epoch,
            self.flags,
            self.events.len(),
            self.markers.len(),
            self.live_requested,
            self.peak_requested,
            self.exported_generations,
            self.carry_in_generations,
            self.diagnostic_bytes
        );
        for (index, e) in self.events.iter().enumerate() {
            println!(
                "M2_TRACE_EVENT epoch={} index={} method={:?} old_pointer={} pointer={} size={} align={} new_size={} generation={} predecessor={} in_place={} operation={} row={:?} live={} completed={}",
                self.epoch,
                index,
                e.method,
                e.old_pointer,
                e.pointer,
                e.size,
                e.align,
                e.new_size,
                e.generation,
                e.predecessor,
                e.in_place,
                e.operation,
                e.row,
                e.live_requested,
                e.completed
            );
        }
        for (index, m) in self.markers.iter().enumerate() {
            println!(
                "M2_TRACE_MARKER epoch={} index={} event_cursor={} generation={} operation={} parent={} row={:?} action={:?} actual_type={:?} pointer={} len={} capacity={:?} stride={} align={}",
                self.epoch,
                index,
                m.event_cursor,
                m.generation,
                m.operation,
                m.parent,
                m.row,
                m.action,
                m.actual_type,
                m.pointer,
                m.len,
                m.capacity,
                m.stride,
                m.align
            );
        }
    }
}
impl Session {
    fn epoch(&self) -> u64 {
        // Shared UnsafeCell access does not manufacture a competing mutable
        // reference while a forgotten guard still leaves this cell armed.
        unsafe { (*self.state.as_ref().expect("live session").get()).epoch }
    }

    pub(crate) fn new(e: usize, m: usize, l: usize) -> Result<Self, SetupError> {
        if reject_new_if_active() {
            return Err(SetupError::AlreadyArmed);
        }
        let eb = Layout::array::<Event>(e)
            .map_err(|_| SetupError::Bounds)?
            .size();
        let mb = Layout::array::<Marker>(m)
            .map_err(|_| SetupError::Bounds)?
            .size();
        let lb = Layout::array::<Live>(l)
            .map_err(|_| SetupError::Bounds)?
            .size();
        let requested_diagnostic_bytes = eb
            .checked_add(mb)
            .and_then(|n| n.checked_add(lb))
            .and_then(|n| n.checked_add(std::mem::size_of::<State>()))
            .ok_or(SetupError::Bounds)?;
        let mut events = Vec::new();
        let mut markers = Vec::new();
        let mut live = Vec::new();
        events
            .try_reserve_exact(e)
            .map_err(|_| SetupError::Allocation)?;
        markers
            .try_reserve_exact(m)
            .map_err(|_| SetupError::Allocation)?;
        live.try_reserve_exact(l)
            .map_err(|_| SetupError::Allocation)?;
        events.resize(e, Event::default());
        markers.resize(m, Marker::default());
        live.resize(l, Live::default());
        let diagnostic_bytes = Layout::array::<Event>(events.capacity())
            .map_err(|_| SetupError::Bounds)?
            .size()
            .checked_add(
                Layout::array::<Marker>(markers.capacity())
                    .map_err(|_| SetupError::Bounds)?
                    .size(),
            )
            .and_then(|n| {
                Layout::array::<Live>(live.capacity())
                    .ok()
                    .and_then(|a| n.checked_add(a.size()))
            })
            .and_then(|n| n.checked_add(std::mem::size_of::<State>()))
            .ok_or(SetupError::Bounds)?;
        println!(
            "M2_DIAGNOSTIC_LAYOUT events={} event_capacity={} event_stride={} event_align={} markers={} marker_capacity={} marker_stride={} marker_align={} live={} live_capacity={} live_stride={} live_align={} state_size={} state_align={} requested_bytes={} actual_bytes={}",
            e,
            events.capacity(),
            std::mem::size_of::<Event>(),
            std::mem::align_of::<Event>(),
            m,
            markers.capacity(),
            std::mem::size_of::<Marker>(),
            std::mem::align_of::<Marker>(),
            l,
            live.capacity(),
            std::mem::size_of::<Live>(),
            std::mem::align_of::<Live>(),
            std::mem::size_of::<UnsafeCell<State>>(),
            std::mem::align_of::<UnsafeCell<State>>(),
            requested_diagnostic_bytes,
            diagnostic_bytes
        );
        CURRENT.try_with(|c| c.get()).map_err(|_| SetupError::Tls)?;
        BUSY.try_with(|b| b.get()).map_err(|_| SetupError::Tls)?;
        Ok(Self {
            state: Some(Box::new(UnsafeCell::new(State {
                events,
                markers,
                live,
                e: 0,
                m: 0,
                flags: 0,
                bytes: 0,
                peak: 0,
                generation: 0,
                operation_serial: 0,
                operation: 0,
                row: "",
                epoch: 0,
                diagnostic_bytes,
            }))),
            _thread: PhantomData,
        })
    }
    pub(crate) fn seed_vec<T>(&mut self, row: &'static str, values: &Vec<T>) {
        if values.capacity() == 0 || std::mem::size_of::<T>() == 0 {
            return;
        }
        if self.epoch() != 0 {
            fault_epoch(self.epoch(), STALE);
            return;
        }
        let state = self
            .state
            .as_mut()
            .expect("live disarmed session")
            .get_mut();
        match Layout::array::<T>(values.capacity()) {
            Ok(layout) => {
                let generation = state.birth(
                    values.as_ptr() as usize,
                    layout.size(),
                    layout.align(),
                    row,
                    true,
                );
                state.mark(Marker {
                    generation,
                    row,
                    action: "carry-in-seed",
                    actual_type: std::any::type_name::<T>(),
                    pointer: values.as_ptr() as usize,
                    len: values.len(),
                    capacity: Some(values.capacity()),
                    stride: std::mem::size_of::<T>(),
                    align: std::mem::align_of::<T>(),
                    ..Marker::default()
                });
            }
            Err(_) => state.flags |= ARITHMETIC,
        }
    }
    pub(crate) fn seed_boxed<T>(&mut self, row: &'static str, values: &Box<[T]>) {
        if values.is_empty() || std::mem::size_of::<T>() == 0 {
            return;
        }
        if self.epoch() != 0 {
            fault_epoch(self.epoch(), STALE);
            return;
        }
        let state = self
            .state
            .as_mut()
            .expect("live disarmed session")
            .get_mut();
        match Layout::array::<T>(values.len()) {
            Ok(layout) => {
                let generation = state.birth(
                    values.as_ptr() as usize,
                    layout.size(),
                    layout.align(),
                    row,
                    true,
                );
                state.mark(Marker {
                    generation,
                    row,
                    action: "carry-in-seed",
                    actual_type: std::any::type_name::<T>(),
                    pointer: values.as_ptr() as usize,
                    len: values.len(),
                    capacity: None,
                    stride: std::mem::size_of::<T>(),
                    align: std::mem::align_of::<T>(),
                    ..Marker::default()
                });
            }
            Err(_) => state.flags |= ARITHMETIC,
        }
    }
    pub(crate) fn arm(&mut self) -> Result<Armed<'_>, SetupError> {
        let previous = self.epoch();
        if previous != 0 {
            fault_epoch(previous, NESTED);
            return Err(SetupError::AlreadyArmed);
        }
        let present = CURRENT.try_with(|c| c.get()).map_err(|_| SetupError::Tls)?;
        if !present.is_null() {
            let _ = with_state(|s| s.flags |= NESTED);
            return Err(SetupError::AlreadyArmed);
        }
        let epoch = match EPOCH.fetch_update(Relaxed, Relaxed, |n| {
            n.checked_add(1).filter(|epoch| *epoch <= MAX_EPOCH)
        }) {
            Ok(n) => n + 1,
            Err(_) => return Err(SetupError::Bounds),
        };
        if latch_arm(&ACTIVE, epoch).is_err() {
            return Err(SetupError::AlreadyArmed);
        }
        self.state
            .as_mut()
            .expect("live disarmed session")
            .get_mut()
            .epoch = epoch;
        // Derive the shared UnsafeCell pointer after all exclusive setup writes.
        let pointer = &**self.state.as_ref().expect("live session") as *const UnsafeCell<State>
            as *mut UnsafeCell<State>;
        if CURRENT.try_with(|c| c.set(pointer)).is_err() {
            let flags = latch_close(&ACTIVE, epoch).unwrap_or(STALE);
            self.state.as_mut().expect("live session").get_mut().flags |= flags | TLS_UNAVAILABLE;
            return Err(SetupError::Tls);
        }
        Ok(Armed {
            pointer,
            epoch,
            _owner: PhantomData,
            _thread: PhantomData,
        })
    }
    pub(crate) fn into_trace(self) -> Trace {
        self.into_trace_with_reporting(true)
    }

    // Opt-in post-detach presentation only; native records/custody are unchanged.
    pub(crate) fn into_trace_unreported(self) -> Trace {
        self.into_trace_with_reporting(false)
    }

    fn into_trace_with_reporting(mut self, full_report: bool) -> Trace {
        self.detach_forgotten();
        let state = (*self.state.take().expect("live disarmed session")).into_inner();
        let mut events = state.events;
        let mut markers = state.markers;
        events.truncate(state.e);
        markers.truncate(state.m);
        let trace = Trace {
            epoch: state.epoch,
            events,
            markers,
            flags: state.flags,
            live_requested: state.bytes,
            peak_requested: state.peak,
            exported_generations: state
                .live
                .iter()
                .filter(|l| l.active && !l.carry_in)
                .count(),
            carry_in_generations: state.live.iter().filter(|l| l.active && l.carry_in).count(),
            diagnostic_bytes: state.diagnostic_bytes,
        };
        if full_report { trace.report(); }
        trace
    }
    fn detach_forgotten(&mut self) {
        let Some(storage) = self.state.as_mut() else {
            return;
        };
        let pointer = &**storage as *const UnsafeCell<State> as *mut UnsafeCell<State>;
        let epoch = unsafe { (*storage.get()).epoch };
        let result = CURRENT.try_with(|c| {
            if c.get() != pointer {
                return false;
            }
            c.set(std::ptr::null_mut());
            true
        });
        let detached = result.as_ref().copied().unwrap_or(false);
        // Epoch custody prevents an old disarmed owner from resetting another
        // thread/window. A destroyed TLS slot is never dereferenced later.
        let closed = latch_close(&ACTIVE, epoch);
        if detached || closed.is_some() {
            storage.get_mut().flags |= STALE | closed.unwrap_or(0);
            if result.is_err() {
                storage.get_mut().flags |= TLS_UNAVAILABLE;
            }
            let _ = BUSY.try_with(|b| b.set(false));
        }
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        self.detach_forgotten();
    }
}
impl Drop for Armed<'_> {
    fn drop(&mut self) {
        let cleared = CURRENT
            .try_with(|c| {
                if c.get() != self.pointer {
                    return false;
                }
                // The guard's borrow keeps this exact Box live; no mutable borrow crosses delegation.
                let state = unsafe { &mut *(*self.pointer).get() };
                if state.epoch != self.epoch {
                    return false;
                }
                if state.operation != 0
                    || BUSY.try_with(|b| b.get()).unwrap_or(true)
                    || state.events.iter().take(state.e).any(|e| !e.completed)
                {
                    state.flags |= STALE;
                }
                c.set(std::ptr::null_mut());
                true
            })
            .unwrap_or(false);
        if !cleared {
            // The guard still borrows its owner's storage, even when TLS is
            // unavailable. Preserve the failure in that exact eventual trace.
            let state = unsafe { &mut *(*self.pointer).get() };
            state.flags |= STALE | TLS_UNAVAILABLE;
        }
        let _ = BUSY.try_with(|b| b.set(false));
        // Close returns every fault CAS ordered before it. Later publications
        // checked against this epoch cannot contaminate a successor.
        let flags = latch_close(&ACTIVE, self.epoch).unwrap_or(STALE);
        unsafe { &mut *(*self.pointer).get() }.flags |= flags;
        // TLS is cleared before the borrow ends and before any backing Vec/Box can be freed.
    }
}
impl State {
    fn next_generation(&mut self) -> Option<u64> {
        let Some(n) = self.generation.checked_add(1) else {
            self.flags |= ARITHMETIC;
            return None;
        };
        self.generation = n;
        Some(n)
    }
    fn find(&self, pointer: usize) -> Option<usize> {
        self.live
            .iter()
            .position(|l| l.active && l.pointer == pointer)
    }
    fn birth(
        &mut self,
        pointer: usize,
        size: usize,
        align: usize,
        row: &'static str,
        carry_in: bool,
    ) -> u64 {
        if pointer == 0 {
            return 0;
        }
        if self.find(pointer).is_some() {
            self.flags |= CUSTODY;
            return 0;
        }
        let Some(slot) = self.live.iter().position(|l| !l.active) else {
            self.flags |= CAPACITY;
            return 0;
        };
        let Some(bytes) = self.bytes.checked_add(size) else {
            self.flags |= ARITHMETIC;
            return 0;
        };
        let Some(generation) = self.next_generation() else {
            return 0;
        };
        if let Some(l) = self.live.get_mut(slot) {
            *l = Live {
                pointer,
                size,
                align,
                generation,
                active: true,
                carry_in,
                row,
            };
        } else {
            self.flags |= CUSTODY;
            return 0;
        }
        self.bytes = bytes;
        self.peak = self.peak.max(bytes);
        generation
    }
    fn retire(&mut self, pointer: usize, size: usize, align: usize) -> u64 {
        let Some(slot) = self.find(pointer) else {
            self.flags |= CUSTODY;
            return 0;
        };
        let Some(l) = self.live.get(slot).copied() else {
            self.flags |= CUSTODY;
            return 0;
        };
        if l.size != size || l.align != align {
            self.flags |= CUSTODY;
            return 0;
        }
        let Some(bytes) = self.bytes.checked_sub(size) else {
            self.flags |= ARITHMETIC;
            return 0;
        };
        if let Some(l) = self.live.get_mut(slot) {
            l.active = false;
        } else {
            self.flags |= CUSTODY;
            return 0;
        }
        self.bytes = bytes;
        l.generation
    }
    fn reserve_event(
        &mut self,
        method: Method,
        pointer: usize,
        layout: Layout,
        new_size: usize,
    ) -> Option<usize> {
        let index = self.e;
        let Some(e) = self.events.get_mut(index) else {
            self.flags |= CAPACITY;
            return None;
        };
        *e = Event {
            method,
            old_pointer: pointer,
            size: layout.size(),
            align: layout.align(),
            new_size,
            operation: self.operation,
            row: self.row,
            ..Event::default()
        };
        self.e += 1;
        Some(index)
    }
    fn complete(&mut self, index: usize, pointer: usize) {
        let Some(mut e) = self.events.get(index).copied() else {
            self.flags |= CUSTODY;
            return;
        };
        if e.completed {
            self.flags |= CUSTODY;
            return;
        }
        e.pointer = pointer;
        match e.method {
            Method::Alloc | Method::Zeroed => {
                e.generation = self.birth(pointer, e.size, e.align, e.row, false);
            }
            Method::Dealloc => {
                e.generation = self.retire(e.old_pointer, e.size, e.align);
            }
            Method::Realloc => {
                if pointer != 0 {
                    e.predecessor = self.retire(e.old_pointer, e.size, e.align);
                    if e.predecessor != 0 {
                        e.generation = self.birth(pointer, e.new_size, e.align, e.row, false);
                    }
                    e.in_place = pointer == e.old_pointer;
                } else if let Some(slot) = self.find(e.old_pointer) {
                    if let Some(l) = self.live.get(slot) {
                        if l.size == e.size && l.align == e.align {
                            e.generation = l.generation;
                        } else {
                            self.flags |= CUSTODY;
                        }
                    }
                } else {
                    self.flags |= CUSTODY;
                }
            }
            Method::Empty => self.flags |= CUSTODY,
        }
        e.live_requested = self.bytes;
        e.completed = true;
        if let Some(slot) = self.events.get_mut(index) {
            *slot = e;
        } else {
            self.flags |= CUSTODY;
        }
    }
    fn mark(&mut self, mut marker: Marker) {
        marker.event_cursor = self.e;
        marker.operation = self.operation;
        let Some(slot) = self.markers.get_mut(self.m) else {
            self.flags |= CAPACITY;
            return;
        };
        *slot = marker;
        self.m += 1;
    }
}

/// A token carries identity only. End uses live TLS provenance and checks its epoch.
pub(crate) struct Token {
    pointer: *mut UnsafeCell<State>,
    epoch: u64,
    index: usize,
    _thread: PhantomData<Rc<()>>,
}
pub(crate) fn begin(
    method: Method,
    pointer: *mut u8,
    layout: Layout,
    new_size: usize,
) -> Option<Token> {
    let epoch = latch_epoch(ACTIVE.load(Relaxed));
    if epoch == 0 {
        return None;
    }
    let result = CURRENT.try_with(|current| {
        let p = current.get();
        if p.is_null() {
            return None;
        }
        BUSY.try_with(|busy| {
            if busy.replace(true) {
                fault_epoch(epoch, REENTRY);
                return None;
            }
            // CURRENT is installed only by a live, non-Send guard. BUSY gives exclusive short access.
            let state = unsafe { &mut *(*p).get() };
            let result = state
                .reserve_event(method, pointer as usize, layout, new_size)
                .map(|index| Token {
                    pointer: p,
                    epoch: state.epoch,
                    index,
                    _thread: PhantomData,
                });
            if result.is_none() {
                busy.set(false);
            }
            result
        })
        .unwrap_or_else(|_| {
            fault_epoch(epoch, TLS_UNAVAILABLE);
            None
        })
    });
    result.unwrap_or_else(|_| {
        fault_epoch(epoch, TLS_UNAVAILABLE);
        None
    })
}
pub(crate) fn end(token: Option<Token>, pointer: *mut u8) {
    let Some(token) = token else {
        return;
    };
    let result = CURRENT.try_with(|current| {
        let live = current.get();
        if live != token.pointer || live.is_null() {
            fault_epoch(token.epoch, STALE);
            return;
        }
        BUSY.try_with(|busy| {
            if !busy.get() {
                fault_epoch(token.epoch, STALE);
                return;
            }
            // Address equality is not allocation authority: dereference only
            // fresh CURRENT provenance, then reject a stale nonwrapping epoch.
            let state = unsafe { &mut *(*live).get() };
            if state.epoch != token.epoch {
                fault_epoch(token.epoch, STALE);
                return;
            }
            state.complete(token.index, pointer as usize);
            busy.set(false);
        })
        .unwrap_or_else(|_| {
            fault_epoch(token.epoch, TLS_UNAVAILABLE);
        })
    });
    if result.is_err() {
        fault_epoch(token.epoch, TLS_UNAVAILABLE);
    }
}
fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    with_state_epoch(latch_epoch(ACTIVE.load(Relaxed)), f)
}
fn with_state_epoch<R>(epoch: u64, f: impl FnOnce(&mut State) -> R) -> Option<R> {
    if epoch == 0 {
        return None;
    }
    // A saved operation may outlive its guard. Reject before touching CURRENT
    // or BUSY, and publish every recovery fault only against its saved epoch.
    if latch_epoch(ACTIVE.load(Relaxed)) != epoch {
        fault_epoch(epoch, STALE);
        return None;
    }
    CURRENT
        .try_with(|current| {
            let p = current.get();
            if p.is_null() {
                return None;
            }
            BUSY.try_with(|busy| {
                if busy.replace(true) {
                    fault_epoch(epoch, REENTRY);
                    return None;
                }
                let state = unsafe { &mut *(*p).get() };
                if state.epoch != epoch {
                    busy.set(false);
                    fault_epoch(epoch, STALE);
                    return None;
                }
                let result = f(state);
                busy.set(false);
                Some(result)
            })
            .unwrap_or_else(|_| {
                fault_epoch(epoch, TLS_UNAVAILABLE);
                None
            })
        })
        .unwrap_or_else(|_| {
            fault_epoch(epoch, TLS_UNAVAILABLE);
            None
        })
}
pub(crate) struct Operation {
    epoch: u64,
    id: u64,
    parent: u64,
    previous_row: &'static str,
    row: &'static str,
    _thread: PhantomData<Rc<()>>,
}
pub(crate) fn operation(row: &'static str, action: &'static str) -> Operation {
    let state = with_state(|s| {
        let Some(id) = s.operation_serial.checked_add(1) else {
            s.flags |= ARITHMETIC;
            return None;
        };
        s.operation_serial = id;
        let result = (s.epoch, id, s.operation, s.row);
        s.operation = id;
        s.row = row;
        s.mark(Marker {
            row,
            action,
            parent: result.2,
            ..Marker::default()
        });
        Some(result)
    })
    .flatten();
    let (epoch, id, parent, previous_row) = state.unwrap_or((0, 0, 0, ""));
    Operation {
        epoch,
        id,
        parent,
        previous_row,
        row,
        _thread: PhantomData,
    }
}
impl Operation {
    pub(crate) fn row(&self) -> &'static str {
        self.row
    }
}
impl Drop for Operation {
    fn drop(&mut self) {
        if self.epoch == 0 {
            return;
        }
        let dropped = with_state_epoch(self.epoch, |s| {
            if s.operation != self.id {
                s.flags |= STALE;
                return;
            }
            s.mark(Marker {
                row: self.row,
                action: "end",
                parent: self.parent,
                ..Marker::default()
            });
            s.operation = self.parent;
            s.row = self.previous_row;
        });
        if dropped.is_none() {
            fault_epoch(self.epoch, STALE);
        }
    }
}
pub(crate) fn scalar_marker(row: &'static str, action: &'static str, amount: usize) {
    let _ = with_state(|s| {
        s.mark(Marker {
            row,
            action,
            actual_type: "StorageAllowanceV1/requested-credit",
            len: amount,
            ..Marker::default()
        })
    });
    // Scalar requested-credit witness; no fabricated backing pointer/generation.
}
pub(crate) fn debit_marker(kind: &'static str, amount: usize) {
    let _ = with_state(|s| {
        s.mark(Marker {
            row: "held.source-seal.aggregate",
            action: kind,
            actual_type: "SourceIdentityObservationV1/aggregate-debit",
            len: amount,
            ..Marker::default()
        })
    });
    // For this tagged scalar record len is amount, pointer/stride are zero.
    // It gives no private Vec identity, generation or lifetime attribution.
}
pub(crate) fn vec_marker<T>(row: &'static str, action: &'static str, v: &Vec<T>) {
    let _ = with_state(|s| {
        let generation = s
            .find(v.as_ptr() as usize)
            .and_then(|i| s.live.get(i))
            .map_or(0, |l| l.generation);
        s.mark(Marker {
            generation,
            row,
            action,
            actual_type: std::any::type_name::<T>(),
            pointer: v.as_ptr() as usize,
            len: v.len(),
            capacity: Some(v.capacity()),
            stride: std::mem::size_of::<T>(),
            align: std::mem::align_of::<T>(),
            ..Marker::default()
        })
    });
}
pub(crate) fn slice_marker<T>(row: &'static str, action: &'static str, v: &[T]) {
    let _ = with_state(|s| {
        let generation = s
            .find(v.as_ptr() as usize)
            .and_then(|i| s.live.get(i))
            .map_or(0, |l| l.generation);
        s.mark(Marker {
            generation,
            row,
            action,
            actual_type: std::any::type_name::<T>(),
            pointer: v.as_ptr() as usize,
            len: v.len(),
            capacity: None,
            stride: std::mem::size_of::<T>(),
            align: std::mem::align_of::<T>(),
            ..Marker::default()
        })
    });
}
pub(crate) fn tree_marker<T>(row: &'static str, action: &'static str, value: &T, len: usize) {
    let _ = with_state(|s| {
        s.mark(Marker {
            row,
            action,
            actual_type: std::any::type_name::<T>(),
            pointer: value as *const T as usize,
            len,
            capacity: None,
            stride: std::mem::size_of::<T>(),
            align: std::mem::align_of::<T>(),
            ..Marker::default()
        })
    });
    // This pointer/stride describe the actual header, never a fabricated private node or backing address.
}
pub(crate) fn record<R>(e: usize, m: usize, l: usize, body: impl FnOnce() -> R) -> (R, Trace) {
    let mut session = Session::new(e, m, l).expect("disarmed fixed recorder setup");
    let guard = session.arm().expect("single recorder window");
    let value = body();
    drop(guard);
    (value, session.into_trace())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::alloc::{alloc, alloc_zeroed, dealloc, realloc};
    fn raw_trial(e: usize, l: usize) -> (bool, Trace) {
        let first = Layout::from_size_align(257, 64).unwrap();
        let zero = Layout::from_size_align(33, 16).unwrap();
        let resized = Layout::from_size_align(513, 64).unwrap();
        record(e, 0, l, || unsafe {
            let p = alloc(first);
            let q = alloc_zeroed(zero);
            if p.is_null() || q.is_null() {
                if !p.is_null() {
                    dealloc(p, first);
                }
                if !q.is_null() {
                    dealloc(q, zero);
                }
                return false;
            }
            let mut okay = p as usize % 64 == 0 && q as usize % 16 == 0;
            for i in 0..33 {
                okay &= std::ptr::read_volatile(q.add(i)) == 0;
            }
            for i in 0..257 {
                std::ptr::write_volatile(p.add(i), i as u8);
            }
            let r = realloc(std::hint::black_box(p), first, 513);
            if r.is_null() {
                dealloc(p, first);
                dealloc(q, zero);
                return false;
            }
            okay &= r as usize % 64 == 0;
            for i in 0..257 {
                okay &= std::ptr::read_volatile(r.add(i)) == i as u8;
            }
            dealloc(std::hint::black_box(r), resized);
            dealloc(std::hint::black_box(q), zero);
            okay
        })
    }
    fn verify(trace: &Trace) {
        assert_eq!(
            trace.events.len(),
            5,
            "GAP-LINK: NotLinked/missing boundary callbacks"
        );
        assert_eq!(trace.flags, 0, "invalid allocator trace");
        assert_eq!(
            trace.events.iter().map(|e| e.method).collect::<Vec<_>>(),
            [
                Method::Alloc,
                Method::Zeroed,
                Method::Realloc,
                Method::Dealloc,
                Method::Dealloc
            ]
        );
        assert_eq!(
            trace
                .events
                .iter()
                .map(|e| e.live_requested)
                .collect::<Vec<_>>(),
            [257, 290, 546, 33, 0]
        );
        assert!(trace.events.iter().all(|e| e.completed));
        assert_eq!(trace.live_requested, 0);
        assert_eq!(trace.exported_generations, 0);
        assert_eq!(trace.peak_requested, 546);
    }
    #[test]
    fn c4s4_m2_link_global_self_test() {
        let (ok, t) = raw_trial(5, 2);
        assert!(ok, "real backend/data failure");
        verify(&t);
    }
    #[test]
    fn c4s4_m2_link_event_capacity_exact_one_short() {
        let (a, t) = raw_trial(5, 2);
        assert!(a);
        verify(&t);
        let (b, t) = raw_trial(4, 2);
        assert!(b);
        assert_ne!(t.flags & CAPACITY, 0);
        assert_eq!(t.events.len(), 4);
    }
    #[test]
    fn c4s4_m2_link_live_capacity_exact_one_short() {
        let (a, t) = raw_trial(5, 2);
        assert!(a);
        verify(&t);
        let (b, t) = raw_trial(5, 1);
        assert!(b);
        assert_ne!(t.flags & CAPACITY, 0);
        assert_eq!(t.events.len(), 5);
    }
    #[test]
    fn c4s4_m2_link_realloc_generations() {
        let (ok, t) = raw_trial(5, 2);
        assert!(ok);
        verify(&t);
        let e = &t.events[2];
        assert_eq!(e.predecessor, t.events[0].generation);
        assert_ne!(e.generation, e.predecessor);
        assert_eq!(e.in_place, e.old_pointer == e.pointer);
        assert_eq!(t.events[3].generation, e.generation);
    }
    fn deterministic_latch_interleavings() {
        use std::sync::{
            Arc,
            atomic::{AtomicUsize, Ordering::SeqCst},
        };
        let latch = Arc::new(AtomicU64::new(0));
        let phase = Arc::new(AtomicUsize::new(0));
        let worker_latch = latch.clone();
        let worker_phase = phase.clone();
        let worker = std::thread::spawn(move || {
            while worker_phase.load(SeqCst) != 1 {
                std::hint::spin_loop();
            }
            assert_eq!(latch_arm(&worker_latch, 2), Err(1));
            worker_phase.store(2, SeqCst);
            while worker_phase.load(SeqCst) != 3 {
                std::hint::spin_loop();
            }
            latch_fault(&worker_latch, 1, REENTRY);
            worker_phase.store(4, SeqCst);
            while worker_phase.load(SeqCst) != 5 {
                std::hint::spin_loop();
            }
            latch_fault(&worker_latch, 1, NESTED | STALE);
            worker_phase.store(6, SeqCst);
            while worker_phase.load(SeqCst) != 7 {
                std::hint::spin_loop();
            }
            assert_eq!(latch_arm(&worker_latch, 4), Ok(()));
            worker_phase.store(8, SeqCst);
        });
        assert_eq!(latch_arm(&latch, 1), Ok(()));
        phase.store(1, SeqCst);
        while phase.load(SeqCst) != 2 {
            std::hint::spin_loop();
        }
        assert_eq!(latch.load(Relaxed) & FLAG_MASK, NESTED as u64);
        phase.store(3, SeqCst);
        while phase.load(SeqCst) != 4 {
            std::hint::spin_loop();
        }
        assert_eq!(latch_close(&latch, 1), Some(NESTED | REENTRY));
        assert_eq!(latch_arm(&latch, 3), Ok(()));
        phase.store(5, SeqCst);
        while phase.load(SeqCst) != 6 {
            std::hint::spin_loop();
        }
        assert_eq!(latch_close(&latch, 3), Some(0));
        phase.store(7, SeqCst);
        while phase.load(SeqCst) != 8 {
            std::hint::spin_loop();
        }
        worker.join().unwrap();
        assert_eq!(latch_close(&latch, 4), Some(0));
        assert_eq!(latch_close(&latch, 4), None);
    }
    #[test]
    fn c4s4_m2_link_window_and_threads() {
        deterministic_latch_interleavings();
        // Concrete carry-in producers, acquired while disarmed. Moving an
        // owner into the measuring closure does not create another birth.
        let vector = Vec::<u64>::with_capacity(4);
        let boxed = vec![1u64, 2].into_boxed_slice();
        let mut carry = Session::new(2, 2, 2).unwrap();
        carry.seed_vec("carryin.control.vec", &vector);
        carry.seed_boxed("carryin.control.box", &boxed);
        let guard = carry.arm().unwrap();
        drop(vector);
        drop(boxed);
        drop(guard);
        let carry = carry.into_trace();
        assert_eq!(carry.flags, 0);
        assert_eq!(carry.events.len(), 2);
        assert_eq!(carry.carry_in_generations, 0);
        assert_eq!(carry.live_requested, 0);
        assert!(carry.events.iter().all(|e| e.method == Method::Dealloc));

        use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
        let go = std::sync::Arc::new(AtomicBool::new(false));
        let done = std::sync::Arc::new(AtomicBool::new(false));
        let worker_go = go.clone();
        let worker_done = done.clone();
        let foreign = std::thread::spawn(move || {
            while !worker_go.load(SeqCst) {
                std::hint::spin_loop();
            }
            let layout = Layout::from_size_align(17, 8).unwrap();
            unsafe {
                let p = alloc(layout);
                if !p.is_null() {
                    dealloc(p, layout);
                }
            }
            worker_done.store(true, SeqCst);
        });
        let (_, trace) = record(0, 0, 0, || {
            go.store(true, SeqCst);
            while !done.load(SeqCst) {
                std::hint::spin_loop();
            }
        });
        foreign.join().unwrap();
        assert!(trace.events.is_empty());
        assert_eq!(trace.flags, 0);
        for _ in 0..2 {
            let (ok, t) = raw_trial(5, 2);
            assert!(ok);
            verify(&t);
        }
        let mut one = Session::new(0, 0, 0).unwrap();
        let mut two = Session::new(0, 0, 0).unwrap();
        let guard = one.arm().unwrap();
        let refused = two.arm();
        let rejected = matches!(&refused, Err(SetupError::AlreadyArmed));
        drop(refused);
        drop(guard);
        assert!(rejected);
        assert_ne!(one.into_trace().flags & NESTED, 0);
        let stale = operation("test:stale", "inactive");
        drop(stale);
        let mut forgotten = Session::new(0, 0, 0).unwrap();
        let g = forgotten.arm().unwrap();
        std::mem::forget(g);
        let t = forgotten.into_trace();
        assert_ne!(t.flags & STALE, 0);
        let (ok, t) = raw_trial(5, 2);
        assert!(ok);
        verify(&t);
        let mut reset = Session::new(0, 2, 0).unwrap();
        let g = reset.arm().unwrap();
        let stale = operation("test:stale", "open");
        drop(g);
        drop(stale);
        assert_ne!(reset.into_trace().flags & STALE, 0);

        // Both sessions and their fixed slabs exist before either window.
        // A's outstanding handles invalidate A; dropping them inside B must
        // neither mutate B nor publish a recovery/reentry fault against B.
        let mut a = Session::new(0, 2, 0).unwrap();
        let mut b = Session::new(0, 2, 0).unwrap();
        let a_guard = a.arm().unwrap();
        let a_outer = operation("test:epoch-a", "outer");
        let a_inner = operation("test:epoch-a", "inner");
        drop(a_guard);
        let b_guard = b.arm().unwrap();
        let b_op = operation("test:epoch-b", "open");
        drop(a_outer);
        // This deterministic same-thread model makes a successor busy. The
        // saved-epoch rejection must happen before inspecting/replacing BUSY.
        BUSY.with(|busy| busy.set(true));
        drop(a_inner);
        let successor_still_busy = BUSY.with(|busy| busy.get());
        BUSY.with(|busy| busy.set(false));
        drop(b_op);
        drop(b_guard);
        let a = a.into_trace();
        let b = b.into_trace();
        assert!(successor_still_busy);
        assert_ne!(a.flags & STALE, 0);
        assert_eq!(a.flags & CAPACITY, 0);
        assert_eq!(b.flags, 0);
        assert!(b.events.is_empty());
        assert_eq!(b.markers.len(), 2);
        assert_eq!(b.markers[0].row, "test:epoch-b");
        assert_eq!(b.markers[1].action, "end");
        assert_eq!(b.markers[0].operation, b.markers[1].operation);

        // Refusing an out-of-order drop in the SAME epoch remains sticky.
        // It must not write an end marker or restore the wrong parent/row.
        let mut same = Session::new(0, 3, 0).unwrap();
        let same_guard = same.arm().unwrap();
        let outer = operation("test:same-epoch", "outer");
        let inner = operation("test:same-epoch", "inner");
        drop(outer);
        drop(inner);
        drop(same_guard);
        let same = same.into_trace();
        assert_ne!(same.flags & STALE, 0);
        assert_eq!(same.flags & CAPACITY, 0);
        assert_eq!(same.markers.len(), 3);
        assert_eq!(same.markers[2].operation, same.markers[1].operation);
        assert_eq!(same.markers[2].action, "end");
    }
    #[test]
    fn c4s4_m2_link_state_machine_models() {
        // Pure bookkeeping controls; fabricated addresses are never dereferenced or passed to a backend.
        let mut session = Session::new(8, 0, 2).unwrap();
        let s = session.state.as_mut().unwrap().get_mut();
        let layout = Layout::from_size_align(16, 8).unwrap();
        let i = s.reserve_event(Method::Alloc, 0, layout, 0).unwrap();
        s.complete(i, 0);
        assert_eq!(s.bytes, 0);
        let generation = s.birth(0x1000, 16, 8, "model", false);
        assert_ne!(generation, 0);
        assert_eq!(s.live[s.find(0x1000).unwrap()].row, "model");
        let i = s
            .reserve_event(Method::Realloc, 0x1000, layout, 32)
            .unwrap();
        s.complete(i, 0);
        assert_eq!(s.bytes, 16);
        assert_eq!(s.live[s.find(0x1000).unwrap()].generation, generation);
        assert_eq!(s.retire(0x1000, 15, 8), 0);
        assert_ne!(s.flags & CUSTODY, 0);
        assert_eq!(s.bytes, 16);
        assert_eq!(s.retire(0x2000, 16, 8), 0);
        assert_eq!(s.retire(0x1000, 16, 8), generation);
        assert_eq!(s.retire(0x1000, 16, 8), 0);
        s.generation = u64::MAX;
        assert_eq!(s.birth(0x1000, 16, 8, "model", false), 0);
        assert_ne!(s.flags & ARITHMETIC, 0);
        let mut reentry = Session::new(1, 0, 1).unwrap();
        let g = reentry.arm().unwrap();
        let token = begin(Method::Alloc, std::ptr::null_mut(), layout, 0);
        let nested = begin(Method::Alloc, std::ptr::null_mut(), layout, 0);
        let rejected = nested.is_none();
        end(token, std::ptr::null_mut());
        drop(g);
        assert!(rejected);
        assert_ne!(reentry.into_trace().flags & REENTRY, 0);
    }
}
