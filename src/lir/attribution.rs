//! Test-only optional attribution. Diagnostics never supply execution authority.
//! No I/O, heap container, cache, retained module, callback, or per-VM-step hook.
use std::cell::{Cell, RefCell};
use std::marker::PhantomData;
use std::rc::Rc;
use std::time::Instant;

pub(crate) const DEPTH: usize = 16;
pub(crate) const FAMILIES: usize = 3;
pub(crate) const PHASES: usize = 35;
pub(crate) const MAX_SPANS: u64 = 256;
pub(crate) const OBSERVER_ALLOWANCE: usize = 32 * 1024;

#[derive(Clone, Copy, Debug)]
#[repr(usize)]
pub(crate) enum Family {
    Other,
    Validation,
    Execution,
}

#[derive(Clone, Copy, Debug)]
#[repr(usize)]
pub(crate) enum Phase {
    Validation,
    ValidatorReport,
    TargetAndSourcePresence,
    PrivateCorrespondence,
    PrivateDerive,
    PrivateCompare,
    RuntimeIdentity,
    AggregateRepresentations,
    CallableRepresentations,
    DictionaryRepresentations,
    SumGroupMetadata,
    PayloadGeometry,
    ValueDomains,
    FunctionStructure,
    ClosureAndPlanMetadata,
    OwnershipReport,
    OwnershipConsistency,
    Limits,
    LocalSumCleanup,
    FreshState,
    Execute,
    ExecuteAdmission,
    Prepared,
    PreparedStatic,
    InstanceAdmission,
    AcquireAndCopy,
    SourceCall,
    PreparedCleanup,
    RollbackGuard,
    OwnerFinish,
    OwnerDropBody,
    Initializer,
    RootRelease,
    Finish,
    Invocation,
}

#[derive(Clone, Copy, Debug)]
#[repr(usize)]
pub(crate) enum StepPoint {
    InitializerEnter,
    InitializerExit,
    SourceEnter,
    SourceExit,
    ExecuteExit,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Bucket {
    pub(crate) entered: u64,
    pub(crate) closed: u64,
    pub(crate) inclusive_ns: u64,
    pub(crate) self_ns: u64,
}
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Steps {
    pub(crate) first: Option<u64>,
    pub(crate) last: Option<u64>,
    pub(crate) samples: u64,
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Report {
    pub(crate) buckets: [[Bucket; PHASES]; FAMILIES],
    pub(crate) steps: [Steps; 5],
    pub(crate) clock_reads: u64,
    pub(crate) span_starts: u64,
    /// Nonzero invalidates attribution only; it is never a Loom status.
    pub(crate) flags: u64,
}
impl Report {
    const EMPTY: Self = Self {
        buckets: [[Bucket {
            entered: 0,
            closed: 0,
            inclusive_ns: 0,
            self_ns: 0,
        }; PHASES]; FAMILIES],
        steps: [Steps {
            first: None,
            last: None,
            samples: 0,
        }; 5],
        clock_reads: 0,
        span_starts: 0,
        flags: 0,
    };
}
#[derive(Clone, Copy)]
struct Frame {
    family: Family,
    phase: Phase,
    previous: Family,
    start: Instant,
    children: u64,
}
struct State {
    active: bool,
    generation: u64,
    family: Family,
    depth: usize,
    frames: [Option<Frame>; DEPTH],
    report: Report,
}
impl State {
    const NEW: Self = Self {
        active: false,
        generation: 0,
        family: Family::Other,
        depth: 0,
        frames: [None; DEPTH],
        report: Report::EMPTY,
    };
}
thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State::NEW) };
    static BORROW_FAULT: Cell<bool> = const { Cell::new(false) };
}
fn state<T>(f: impl FnOnce(&mut State) -> T) -> Option<T> {
    STATE
        .try_with(|cell| match cell.try_borrow_mut() {
            Ok(mut value) => Some(f(&mut value)),
            Err(_) => {
                let _ = BORROW_FAULT.try_with(|fault| fault.set(true));
                None
            }
        })
        .ok()
        .flatten()
}
fn add(left: u64, right: u64, flags: &mut u64) -> u64 {
    match left.checked_add(right) {
        Some(value) => value,
        None => {
            *flags |= 2;
            u64::MAX
        }
    }
}

/// An owned token, never a borrow of Interpreter/module/state; !Send and !Sync.
pub(crate) struct Span {
    token: Option<(u64, usize)>,
    _thread: PhantomData<Rc<()>>,
}
impl Span {
    pub(crate) fn enter(phase: Phase) -> Self {
        Self::begin(None, phase)
    }
    pub(crate) fn family(family: Family, phase: Phase) -> Self {
        Self::begin(Some(family), phase)
    }
    fn begin(family: Option<Family>, phase: Phase) -> Self {
        let mut result = Self {
            token: None,
            _thread: PhantomData,
        };
        if !state(|s| {
            if !s.active {
                return false;
            }
            if s.depth == DEPTH {
                s.report.flags |= 1;
                return false;
            }
            if s.report.span_starts == MAX_SPANS {
                s.report.flags |= 128;
                return false;
            }
            true
        })
        .unwrap_or(false)
        {
            return result;
        }
        let start = Instant::now();
        result.token = state(|s| {
            if !s.active {
                return None;
            }
            s.report.clock_reads = add(s.report.clock_reads, 1, &mut s.report.flags);
            if s.depth == DEPTH {
                s.report.flags |= 1;
                return None;
            }
            let previous = s.family;
            let family = family.unwrap_or(previous);
            let slot = s.depth;
            s.frames[slot] = Some(Frame {
                family,
                phase,
                previous,
                start,
                children: 0,
            });
            s.depth += 1;
            s.family = family;
            s.report.span_starts += 1; // guarded before the clock read; bounded by MAX_SPANS
            let bucket = &mut s.report.buckets[family as usize][phase as usize];
            bucket.entered = add(bucket.entered, 1, &mut s.report.flags);
            Some((s.generation, slot))
        })
        .flatten();
        result
    }
    /// Close before opening, so adjacent phases never overlap each other.
    pub(crate) fn switch(&mut self, phase: Phase) {
        self.close();
        *self = Self::enter(phase);
    }
    fn close(&mut self) {
        let Some((generation, slot)) = self.token.take() else {
            return;
        };
        if !state(|s| s.active && s.generation == generation).unwrap_or(false) {
            return;
        }
        let end = Instant::now();
        let _ = state(|s| {
            if !s.active || s.generation != generation {
                return;
            }
            s.report.clock_reads = add(s.report.clock_reads, 1, &mut s.report.flags);
            if s.depth != slot + 1 {
                s.report.flags |= 8;
                return;
            }
            let Some(frame) = s.frames[slot].take() else {
                s.report.flags |= 8;
                return;
            };
            s.depth = slot;
            s.family = frame.previous;
            let elapsed = match end.checked_duration_since(frame.start) {
                Some(d) => match u64::try_from(d.as_nanos()) {
                    Ok(n) => n,
                    Err(_) => {
                        s.report.flags |= 2;
                        u64::MAX
                    }
                },
                None => {
                    s.report.flags |= 4;
                    0
                }
            };
            let own = match elapsed.checked_sub(frame.children) {
                Some(n) => n,
                None => {
                    s.report.flags |= 4;
                    0
                }
            };
            let bucket = &mut s.report.buckets[frame.family as usize][frame.phase as usize];
            bucket.closed = add(bucket.closed, 1, &mut s.report.flags);
            bucket.inclusive_ns = add(bucket.inclusive_ns, elapsed, &mut s.report.flags);
            bucket.self_ns = add(bucket.self_ns, own, &mut s.report.flags);
            if slot != 0 {
                if let Some(parent) = s.frames[slot - 1].as_mut() {
                    parent.children = add(parent.children, elapsed, &mut s.report.flags);
                } else {
                    s.report.flags |= 8;
                }
            }
        });
    }
}
impl Drop for Span {
    fn drop(&mut self) {
        self.close();
    }
}

pub(crate) fn steps(point: StepPoint, cumulative: u64) {
    let _ = state(|s| {
        if !s.active {
            return;
        }
        let sample = &mut s.report.steps[point as usize];
        if sample.first.is_none() {
            sample.first = Some(cumulative);
        }
        sample.last = Some(cumulative);
        sample.samples = add(sample.samples, 1, &mut s.report.flags);
    });
}
struct CaptureGuard {
    generation: u64,
    _thread: PhantomData<Rc<()>>,
}
impl CaptureGuard {
    fn finish(&mut self) -> Option<Report> {
        state(|s| {
            if !s.active || s.generation != self.generation {
                return None;
            }
            if s.depth != 0 {
                s.report.flags |= 8;
            }
            if BORROW_FAULT.try_with(Cell::get).unwrap_or(true) {
                s.report.flags |= 32;
            }
            let result = s.report;
            s.report = Report::EMPTY;
            s.active = false;
            s.frames = [None; DEPTH];
            s.depth = 0;
            s.family = Family::Other;
            Some(result)
        })
        .flatten()
    }
}
impl Drop for CaptureGuard {
    fn drop(&mut self) {
        let _ = self.finish();
    }
}

/// Opt in around ONE complete diagnostic invocation, including its finalizer.
/// Busy/nested capture still calls f exactly once, preserving its return/panic.
/// A panic clears observer state through Drop; it never fabricates a full report.
pub(crate) fn capture<T>(f: impl FnOnce() -> T) -> (T, Option<Report>) {
    let generation = state(|s| {
        if s.active {
            s.report.flags |= 16;
            return None;
        }
        let generation = s.generation.checked_add(1)?;
        s.report = Report::EMPTY;
        s.frames = [None; DEPTH];
        s.depth = 0;
        s.family = Family::Other;
        s.generation = generation;
        s.active = true;
        let _ = BORROW_FAULT.try_with(|fault| fault.set(false));
        Some(generation)
    })
    .flatten();
    let Some(generation) = generation else {
        return (f(), None);
    };
    let mut guard = CaptureGuard {
        generation,
        _thread: PhantomData,
    };
    let parent = Span::enter(Phase::Invocation);
    let value = f();
    drop(parent);
    let report = guard.finish();
    (value, report)
}

// A separately funded harness allowance, not the runtime's existing 16 KiB
// observer account. No new request is charged to a Loom arena or input profile.
const _: () = assert!(
    std::mem::size_of::<State>()
        + 2 * std::mem::size_of::<Report>()
        + DEPTH * std::mem::size_of::<Span>()
        + std::mem::size_of::<CaptureGuard>()
        <= OBSERVER_ALLOWANCE
);

#[cfg(test)]
mod tests;

// G128-BEGIN diagnostic type inventory (no collector behavior change)
/// Selected target type facts. This is not a complete stack/process bound.
pub(crate) fn diagnostic_type_layout() -> [usize; 9] {
    [
        std::mem::size_of::<State>(),
        std::mem::size_of::<RefCell<State>>(),
        std::mem::size_of::<Cell<bool>>(),
        std::mem::size_of::<Report>(),
        std::mem::size_of::<Frame>(),
        std::mem::size_of::<Option<Frame>>(),
        std::mem::size_of::<Span>(),
        std::mem::size_of::<CaptureGuard>(),
        std::mem::size_of::<State>()
            + 2 * std::mem::size_of::<Report>()
            + DEPTH * std::mem::size_of::<Span>()
            + std::mem::size_of::<CaptureGuard>(),
    ]
}
// G128-END diagnostic type inventory
