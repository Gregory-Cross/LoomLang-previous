//! G2 P0-P4 extension of the supplied passive CAP-ATTRIB observer.
//! This module is mounted only in the cfg(test) backend regression harness.
//! No compiler code reads statistics back. Diagnostic storage is allocated on
//! the actual worker before arming. Reports are printed after result/drop.
use crate::compiler::linker::Linker;
use crate::compiler::pipeline::{CompilationSession, CompilerPipeline, CompilerPipelineError};
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::{Debug, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

// The diagnostic K shapes need 5,049 rows, including 1,512 three-row
// EA-3 encoder invocations. 8,192 leaves 3,143 rows of margin. Only the
// row arena grows; meter IDs and reconstruction windows keep their old bounds.
const ROWS: usize = 8192;
const METERS: usize = 4096;
const WINDOWS: usize = 4096;
const SPANS: usize = 4096;
const DEPTH: usize = 128;
const BUFFERS: usize = 524_288;
const GROUPS: usize = 32_768;
const BINDINGS: usize = 256;
const BINDING_BYTES: usize = 128 * 1024 * 1024;
const MARKS: usize = 512;
const BAD_CAPACITY: usize = 1;
const BAD_ARITHMETIC: usize = 2;
const BAD_READ: usize = 4;
const BAD_NESTING: usize = 8;
const BAD_REENTRY: usize = 16;
static INVALID: AtomicUsize = AtomicUsize::new(0);
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static TOTAL: AtomicUsize = AtomicUsize::new(0);
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static FREES: AtomicUsize = AtomicUsize::new(0);
static REALLOCS: AtomicUsize = AtomicUsize::new(0);
fn bad(reason: usize) {
    INVALID.fetch_or(reason, Relaxed);
}
fn add(value: &mut usize, amount: usize) {
    match value.checked_add(amount) {
        Some(sum) => *value = sum,
        None => bad(BAD_ARITHMETIC),
    }
}
fn atomic_add(counter: &AtomicUsize, amount: usize) -> usize {
    match counter.fetch_update(Relaxed, Relaxed, |v| v.checked_add(amount)) {
        Ok(before) => before + amount,
        Err(before) => {
            bad(BAD_ARITHMETIC);
            before
        }
    }
}
fn grow(bytes: usize) {
    let live = atomic_add(&LIVE, bytes);
    PEAK.fetch_max(live, Relaxed);
    atomic_add(&TOTAL, bytes);
}
struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        #[cfg(all(test, loom_c4_m2_link))]
        let m2 = crate::c4_m2_allocator_probe::begin(
            crate::c4_m2_allocator_probe::Method::Alloc,
            std::ptr::null_mut(),
            layout,
            0,
        );
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            atomic_add(&ALLOCS, 1);
            grow(layout.size());
        }
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::end(m2, pointer);
        pointer
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        #[cfg(all(test, loom_c4_m2_link))]
        let m2 = crate::c4_m2_allocator_probe::begin(
            crate::c4_m2_allocator_probe::Method::Zeroed,
            std::ptr::null_mut(),
            layout,
            0,
        );
        let pointer = unsafe { System.alloc_zeroed(layout) };
        if !pointer.is_null() {
            atomic_add(&ALLOCS, 1);
            grow(layout.size());
        }
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::end(m2, pointer);
        pointer
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        #[cfg(all(test, loom_c4_m2_link))]
        let m2 = crate::c4_m2_allocator_probe::begin(
            crate::c4_m2_allocator_probe::Method::Dealloc,
            pointer,
            layout,
            0,
        );
        unsafe { System.dealloc(pointer, layout) };
        atomic_add(&FREES, 1);
        if LIVE
            .fetch_update(Relaxed, Relaxed, |v| v.checked_sub(layout.size()))
            .is_err()
        {
            bad(BAD_ARITHMETIC);
        }
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::end(m2, std::ptr::null_mut());
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        #[cfg(all(test, loom_c4_m2_link))]
        let m2 = crate::c4_m2_allocator_probe::begin(
            crate::c4_m2_allocator_probe::Method::Realloc,
            pointer,
            layout,
            new_size,
        );
        let moved = unsafe { System.realloc(pointer, layout, new_size) };
        if !moved.is_null() {
            atomic_add(&REALLOCS, 1);
            if new_size >= layout.size() {
                grow(new_size - layout.size());
            } else if LIVE
                .fetch_update(Relaxed, Relaxed, |v| {
                    v.checked_sub(layout.size() - new_size)
                })
                .is_err()
            {
                bad(BAD_ARITHMETIC);
            }
        }
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::end(m2, moved);
        moved
    }
}
#[cfg(not(all(loom_c4_m2_link, loom_c4_m2_unlinked)))]
#[global_allocator]
static GLOBAL: Counting = Counting;

#[derive(Clone)]
struct Text {
    bytes: [u8; 1024],
    len: usize,
}
impl Text {
    fn new(arguments: std::fmt::Arguments<'_>) -> Self {
        let mut result = Self {
            bytes: [0; 1024],
            len: 0,
        };
        if result.write_fmt(arguments).is_err() {
            bad(BAD_CAPACITY);
        }
        result
    }
    fn text(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len]).unwrap_or_else(|_| {
            bad(BAD_READ);
            "INVALID_UTF8"
        })
    }
}
impl Write for Text {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let Some(end) = self.len.checked_add(s.len()) else {
            bad(BAD_ARITHMETIC);
            return Err(std::fmt::Error);
        };
        if end > self.bytes.len() {
            bad(BAD_CAPACITY);
            return Err(std::fmt::Error);
        }
        self.bytes[self.len..end].copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}
struct MeterRow {
    meter: u64,
    family: usize,
    resource: usize,
    name: Text,
    cap: usize,
    final_used: usize,
    peak: usize,
    span: usize,
    observed: bool,
    raw_final: Option<usize>,
    raw_peak: Option<usize>,
}
struct Denial {
    meter: u64,
    span: usize,
    kind: &'static str,
    charged_as: Text,
    used: Option<usize>,
    g: Option<usize>,
    attempted: Option<usize>,
    cap: usize,
    base: Option<usize>,
    effective_prior: Option<usize>,
    original_type: &'static str,
    original: Text,
}
struct Window {
    meter: u64,
    base: usize,
    before: usize,
    g: usize,
    attempted: Option<usize>,
    cap: usize,
    accepted_spent: usize,
}
struct SpanRow {
    parent: Option<usize>,
    tag: &'static str,
    owner_pointer: usize,
    start: Instant,
    end_ns: Option<u128>,
    child_ns: u128,
    hash_ns: u128,
    work: [usize; 128],
    meter: u64,
    s_before: Option<usize>,
    s_after: Option<usize>,
    population: Option<[usize; 3]>,
    kernel_population: Option<[usize; 2]>,
    adjacency_pairs: Option<usize>,
    ticks: [usize; 17],
    tie: usize,
    sort_swaps: usize,
    heap_swaps: usize,
    event: Option<usize>,
    fingerprints: usize,
    domain_bytes: usize,
    part_bytes: [usize; 3],
    materializations: usize,
    materialized_bytes: usize,
}
struct BufferRow {
    id: u64,
    span: Option<usize>,
    kind: &'static str,
    family: &'static str,
    pointer: usize,
    requested: usize,
    granted: usize,
    width: usize,
    length: usize,
    capacity: usize,
    append_bytes: usize,
    updates: usize,
    dropped: bool,
    drop_span: Option<usize>,
}
struct Workspace {
    span: usize,
    tag: &'static str,
    pointer: usize,
    length: usize,
    buffer: Option<u64>,
}
struct Binding {
    start: usize,
    length: usize,
}
struct Group {
    span: Option<usize>,
    domain: [u8; 128],
    domain_len: usize,
    head: [u8; 1024],
    head_len: usize,
    binding: usize,
    calls: usize,
    tail_bytes: usize,
    tail_min: usize,
    tail_max: usize,
}
#[derive(Hash, PartialEq, Eq)]
struct HeaderKey {
    span: Option<usize>,
    domain: [u8; 128],
    domain_len: usize,
    head: [u8; 1024],
    head_len: usize,
    binding: usize,
}
struct PropagationRow {
    span: usize,
    round: usize,
    family: &'static str,
    visits: usize,
    changes: usize,
}
struct OutputRow {
    span: Option<usize>,
    family: &'static str,
    calls: usize,
    payload_bytes: usize,
}
struct Mark {
    label: &'static str,
    elapsed_ns: u128,
    unix_ms: Option<u128>,
    live: usize,
    peak: usize,
    total: usize,
    allocs: usize,
    frees: usize,
    reallocs: usize,
}
struct Recorder {
    epoch: Instant,
    next_meter: u64,
    last_b: u64,
    rows: Vec<MeterRow>,
    first: Option<Denial>,
    windows: Vec<Window>,
    spans: Vec<SpanRow>,
    stack: Vec<usize>,
    buffers: Vec<BufferRow>,
    workspace: Vec<Workspace>,
    bindings: Vec<Binding>,
    binding_bytes: Vec<u8>,
    groups: Vec<Group>,
    group_index: HashMap<HeaderKey, usize>,
    marks: Vec<Mark>,
    observer_ns: u128,
    meter_index: Vec<[usize; 32]>,
    propagation: Vec<PropagationRow>,
    active_relation: Option<usize>,
    storage_requested: usize,
    output_stack: Vec<&'static str>,
    outputs: Vec<OutputRow>,
    active_buffers: HashMap<usize, u64>,
    scopes: Vec<(usize, u64)>,
    context_binding: Option<usize>,
    program_population: Option<(usize, usize)>,
}
thread_local! { static OBSERVER: RefCell<Option<Recorder>> = const { RefCell::new(None) }; }
impl Recorder {
    fn new() -> Self {
        let before = TOTAL.load(Relaxed);
        let mut result = Self {
            epoch: Instant::now(),
            next_meter: 0,
            last_b: 0,
            rows: Vec::with_capacity(ROWS),
            first: None,
            windows: Vec::with_capacity(WINDOWS),
            spans: Vec::with_capacity(SPANS),
            stack: Vec::with_capacity(DEPTH),
            buffers: Vec::with_capacity(BUFFERS),
            workspace: Vec::with_capacity(SPANS),
            bindings: Vec::with_capacity(BINDINGS),
            binding_bytes: Vec::with_capacity(BINDING_BYTES),
            groups: Vec::with_capacity(GROUPS),
            group_index: HashMap::with_capacity(GROUPS),
            marks: Vec::with_capacity(MARKS),
            observer_ns: 0,
            meter_index: Vec::with_capacity(METERS),
            propagation: Vec::with_capacity(SPANS),
            active_relation: None,
            storage_requested: 0,
            output_stack: Vec::with_capacity(DEPTH),
            outputs: Vec::with_capacity(SPANS),
            active_buffers: HashMap::with_capacity(BUFFERS),
            scopes: Vec::with_capacity(DEPTH),
            context_binding: None,
            program_population: None,
        };
        result.storage_requested = TOTAL.load(Relaxed).checked_sub(before).unwrap_or_else(|| {
            bad(BAD_ARITHMETIC);
            0
        });
        result
    }
    fn current(&self) -> Option<usize> {
        self.stack.last().copied()
    }
    fn scheduler(&self) -> Option<usize> {
        self.stack
            .iter()
            .rev()
            .copied()
            .find(|i| self.spans[*i].tag == "kernel:scheduler")
    }
    fn scc(&self, meter: u64) -> Option<usize> {
        self.rows
            .iter()
            .find(|r| r.meter == meter && r.name.text() == "SccWork")
            .map(|r| r.final_used)
    }
}
fn with<R: Default>(f: impl FnOnce(&mut Recorder) -> R) -> R {
    let start = Instant::now();
    OBSERVER
        .try_with(|slot| {
            let Ok(mut borrow) = slot.try_borrow_mut() else {
                bad(BAD_REENTRY);
                return R::default();
            };
            let Some(recorder) = borrow.as_mut() else {
                return R::default();
            };
            let value = f(recorder);
            match recorder.observer_ns.checked_add(start.elapsed().as_nanos()) {
                Some(n) => recorder.observer_ns = n,
                None => bad(BAD_ARITHMETIC),
            }
            value
        })
        .unwrap_or_else(|_| {
            bad(BAD_READ);
            R::default()
        })
}
pub(crate) fn meter(family: usize) -> u64 {
    with(|r| {
        if r.meter_index.len() == METERS {
            bad(BAD_CAPACITY);
            return 0;
        }
        let Some(id) = r.next_meter.checked_add(1) else {
            bad(BAD_ARITHMETIC);
            return 0;
        };
        r.next_meter = id;
        r.meter_index.push([usize::MAX; 32]);
        if family == 1 {
            r.last_b = id;
        }
        id
    })
}
pub(crate) fn cap(id: u64, family: usize, resource: usize, name: &impl Debug, limit: usize) {
    with(|r| {
        if r.rows.len() == ROWS || family >= 10 || resource >= 32 {
            bad(BAD_CAPACITY);
            return;
        }
        let Some(index) = id
            .checked_sub(1)
            .and_then(|i| r.meter_index.get_mut(i as usize))
        else {
            bad(BAD_READ);
            return;
        };
        if index[resource] != usize::MAX {
            bad(BAD_READ);
            return;
        }
        index[resource] = r.rows.len();
        r.rows.push(MeterRow {
            meter: id,
            family,
            resource,
            name: Text::new(format_args!("{name:?}")),
            cap: limit,
            final_used: 0,
            peak: 0,
            observed: family < 4,
            raw_final: None,
            raw_peak: None,
            span: r.current().unwrap_or(usize::MAX),
        });
    });
}
pub(crate) fn accepted(id: u64, resource: usize, value: usize) {
    with(|r| {
        let Some(index) = id
            .checked_sub(1)
            .and_then(|i| r.meter_index.get(i as usize))
            .and_then(|v| v.get(resource))
            .copied()
        else {
            bad(BAD_READ);
            return;
        };
        let Some(row) = r.rows.get_mut(index) else {
            bad(BAD_READ);
            return;
        };
        let Some(delta) = value.checked_sub(row.final_used) else {
            bad(BAD_READ);
            return;
        };
        row.final_used = value;
        row.peak = row.peak.max(value);
        row.observed = true;
        row.raw_final = Some(value);
        row.raw_peak = Some(row.raw_peak.unwrap_or(0).max(value));
        let index = row.family * 32 + resource;
        if row.family == 1 {
            r.last_b = id;
        }
        for span in &r.stack {
            add(&mut r.spans[*span].work[index], delta);
        }
    });
}

/// A lexical invocation owns its gauge table. Nested invocations remain distinct.
/// These gauges do not contribute fabricated charged-work deltas to native spans.
pub(crate) struct GaugeScope {
    family: usize,
    id: u64,
    _span: Span,
}
pub(crate) fn table_meter(family: usize, caps: &[(&str, usize)]) -> u64 {
    let id = meter(family);
    for (resource, (name, limit)) in caps.iter().enumerate() {
        cap(id, family, resource, name, *limit);
        with(|r| {
            if let Some(index) = id
                .checked_sub(1)
                .and_then(|i| r.meter_index.get(i as usize))
                .and_then(|row| row.get(resource))
                .copied()
            {
                if let Some(row) = r.rows.get_mut(index) {
                    row.name = Text::new(format_args!("{name}"));
                }
            }
        });
    }
    id
}
pub(crate) fn enter_meter(family: usize, id: u64, tag: &'static str) -> GaugeScope {
    let diagnostic_span = span(tag, 0);
    if id != 0 {
        with(|r| {
            if r.scopes.len() == DEPTH {
                bad(BAD_CAPACITY);
                return;
            }
            r.scopes.push((family, id));
        });
    }
    GaugeScope {
        family,
        id,
        _span: diagnostic_span,
    }
}
pub(crate) fn scope(family: usize, tag: &'static str, caps: &[(&str, usize)]) -> GaugeScope {
    // Create the span before its table so cap rows retain the actual caller.
    let diagnostic_span = span(tag, 0);
    let id = table_meter(family, caps);
    if id != 0 {
        with(|r| {
            if r.scopes.len() == DEPTH {
                bad(BAD_CAPACITY);
                return;
            }
            r.scopes.push((family, id));
        });
    }
    GaugeScope {
        family,
        id,
        _span: diagnostic_span,
    }
}
impl Drop for GaugeScope {
    fn drop(&mut self) {
        if self.id != 0 {
            with(|r| {
                if r.scopes.pop() != Some((self.family, self.id)) {
                    bad(BAD_NESTING);
                }
            });
        }
    }
}
fn gauge_index(r: &Recorder, family: usize, resource: usize) -> Option<usize> {
    let Some((_, id)) = r.scopes.iter().rev().find(|(f, _)| *f == family) else {
        bad(BAD_READ);
        return None;
    };
    let index = id
        .checked_sub(1)
        .and_then(|i| r.meter_index.get(i as usize))
        .and_then(|row| row.get(resource))
        .copied()
        .filter(|i| *i != usize::MAX);
    if index.is_none() {
        bad(BAD_READ);
    }
    index
}
pub(crate) fn raw(family: usize, resource: usize, value: usize) {
    with(|r| {
        if let Some(index) = gauge_index(r, family, resource) {
            let row = &mut r.rows[index];
            row.raw_final = Some(value);
            row.raw_peak = Some(row.raw_peak.unwrap_or(0).max(value));
        }
    });
}
pub(crate) fn sample(family: usize, resource: usize, value: usize) {
    with(|r| {
        if let Some(index) = gauge_index(r, family, resource) {
            let row = &mut r.rows[index];
            row.observed = true;
            row.final_used = value;
            row.peak = row.peak.max(value);
        }
    });
}
pub(crate) fn refusal<E: Debug>(
    family: usize,
    resource: usize,
    used: usize,
    g: usize,
    attempted: Option<usize>,
    limit: usize,
    original: &E,
) {
    let id = with(|r| {
        r.scopes
            .iter()
            .rev()
            .find(|(f, _)| *f == family)
            .map(|(_, id)| *id)
    });
    if let Some(id) = id {
        with(|r| {
            if r.first.is_none() {
                r.first = Some(Denial {
                    meter: id,
                    span: r.current().unwrap_or(usize::MAX),
                    kind: "actual-gauge-limit",
                    charged_as: Text::new(format_args!("{resource}")),
                    used: if g == 0 { None } else { Some(used) },
                    g: if g == 0 { None } else { Some(g) },
                    attempted,
                    cap: limit,
                    base: None,
                    effective_prior: None,
                    original_type: std::any::type_name::<E>(),
                    original: Text::new(format_args!("{original:?}")),
                });
            }
        });
    }
}

pub(crate) fn deny<E: Debug>(
    id: u64,
    kind: &'static str,
    charged_as: &impl Debug,
    used: usize,
    g: usize,
    attempted: Option<usize>,
    cap: usize,
    base: Option<usize>,
    effective_prior: Option<usize>,
    original: &E,
) {
    with(|r| {
        if r.first.is_none() {
            r.first = Some(Denial {
                meter: id,
                span: r.current().unwrap_or(usize::MAX),
                kind,
                charged_as: Text::new(format_args!("{charged_as:?}")),
                used: Some(used),
                g: Some(g),
                attempted,
                cap,
                base,
                effective_prior,
                original_type: std::any::type_name::<E>(),
                original: Text::new(format_args!("{original:?}")),
            });
        }
    });
}
pub(crate) fn deny_unknown<E: Debug>(id: u64, charged_as: &impl Debug, cap: usize, original: &E) {
    with(|r| {
        if r.first.is_none() {
            r.first = Some(Denial {
                meter: id,
                span: r.current().unwrap_or(usize::MAX),
                kind: "whole-arithmetic",
                charged_as: Text::new(format_args!("{charged_as:?}")),
                used: None,
                g: None,
                attempted: None,
                cap,
                base: None,
                effective_prior: None,
                original_type: std::any::type_name::<E>(),
                original: Text::new(format_args!("{original:?}")),
            });
        }
    });
}
pub(crate) fn window(
    id: u64,
    base: usize,
    before: usize,
    g: usize,
    attempted: Option<usize>,
    cap: usize,
) {
    with(|r| {
        if let Some(w) = r.windows.iter_mut().find(|w| w.meter == id) {
            w.base = base;
            w.before = before;
            w.g = g;
            w.attempted = attempted;
            w.cap = cap;
        } else if r.windows.len() < WINDOWS {
            r.windows.push(Window {
                meter: id,
                base,
                before,
                g,
                attempted,
                cap,
                accepted_spent: before,
            });
        } else {
            bad(BAD_CAPACITY);
        }
    });
}
pub(crate) fn window_accepted(id: u64, spent: usize) {
    with(|r| {
        if let Some(w) = r.windows.iter_mut().find(|w| w.meter == id) {
            w.accepted_spent = spent;
        } else if r.rows.iter().any(|v| v.meter == id) { /* owner has no reconstruction window */
        } else {
            bad(BAD_READ);
        }
    });
}
pub(crate) struct Span {
    id: Option<usize>,
}
pub(crate) fn span(tag: &'static str, owner_pointer: usize) -> Span {
    Span {
        id: with(|r| {
            if r.spans.len() == SPANS || r.stack.len() == DEPTH {
                bad(BAD_CAPACITY);
                return None;
            }
            let id = r.spans.len();
            let meter = r.last_b;
            let before = r.scc(meter);
            r.spans.push(SpanRow {
                parent: r.current(),
                tag,
                owner_pointer,
                start: Instant::now(),
                end_ns: None,
                child_ns: 0,
                hash_ns: 0,
                work: [0; 128],
                meter,
                s_before: before,
                s_after: None,
                population: None,
                kernel_population: None,
                adjacency_pairs: None,
                ticks: [0; 17],
                tie: 0,
                sort_swaps: 0,
                heap_swaps: 0,
                event: None,
                fingerprints: 0,
                domain_bytes: 0,
                part_bytes: [0; 3],
                materializations: 0,
                materialized_bytes: 0,
            });
            r.stack.push(id);
            Some(id)
        }),
    }
}
impl Drop for Span {
    fn drop(&mut self) {
        let Some(id) = self.id else {
            return;
        };
        with(|r| {
            if r.stack.pop() != Some(id) {
                bad(BAD_NESTING);
                return;
            }
            let elapsed = r.spans[id].start.elapsed().as_nanos();
            let meter = r.spans[id].meter;
            r.spans[id].end_ns = Some(elapsed);
            r.spans[id].s_after = r.scc(meter);
            if let Some(parent) = r.spans[id].parent {
                match r.spans[parent].child_ns.checked_add(elapsed) {
                    Some(n) => r.spans[parent].child_ns = n,
                    None => bad(BAD_ARITHMETIC),
                }
            }
        });
    }
}
pub(crate) fn kernel_population(v: usize, e: usize) {
    with(|r| {
        if let Some(id) = r.current() {
            r.spans[id].kernel_population = Some([v, e]);
        } else {
            bad(BAD_READ);
        }
    });
}
pub(crate) fn kernel_pairs(p: usize) {
    with(|r| {
        if let Some(id) = r.current() {
            r.spans[id].adjacency_pairs = Some(p);
        } else {
            bad(BAD_READ);
        }
    });
}
pub(crate) fn scheduler_population(c: usize, d: usize, p: usize) {
    with(|r| {
        if let Some(id) = r.scheduler() {
            r.spans[id].population = Some([c, d, p]);
        } else {
            bad(BAD_READ);
        }
    });
}
pub(crate) fn scheduler_tick(event: usize) {
    with(|r| {
        if let Some(id) = r.scheduler() {
            if event >= 17 {
                bad(BAD_READ);
                return;
            }
            add(&mut r.spans[id].ticks[event], 1);
            r.spans[id].event = Some(event);
        }
    });
}
pub(crate) fn scheduler_extra(_tag: &'static str) {
    with(|r| {
        if let Some(id) = r.scheduler() {
            add(&mut r.spans[id].tie, 1);
        }
    });
}
pub(crate) fn scheduler_swap() {
    with(|r| {
        if let Some(id) = r.scheduler() {
            match r.spans[id].event {
                Some(3) => add(&mut r.spans[id].sort_swaps, 1),
                Some(13 | 14 | 15) => add(&mut r.spans[id].heap_swaps, 1),
                _ => bad(BAD_READ),
            }
        }
    });
}
pub(crate) fn buffer_new(
    kind: &'static str,
    requested: usize,
    granted: usize,
    width: usize,
    pointer: usize,
) -> u64 {
    with(|r| {
        if r.buffers.len() == BUFFERS {
            bad(BAD_CAPACITY);
            return 0;
        }
        let id = r.buffers.len() as u64 + 1;
        r.buffers.push(BufferRow {
            id,
            span: r.current(),
            kind,
            family: r
                .output_stack
                .last()
                .copied()
                .unwrap_or("kernel-inline-not-classified"),
            pointer,
            requested,
            granted,
            width,
            length: 0,
            capacity: granted,
            append_bytes: 0,
            updates: 0,
            dropped: granted == 0 || width == 0,
            drop_span: None,
        });
        if granted != 0 && width != 0 && r.active_buffers.insert(pointer, id).is_some() {
            bad(BAD_READ);
        }
        id
    })
}
pub(crate) fn buffer_update(id: u64, length: usize, capacity: usize, append: usize) {
    with(|r| {
        let Some(b) = id
            .checked_sub(1)
            .and_then(|i| r.buffers.get_mut(i as usize))
        else {
            bad(BAD_READ);
            return;
        };
        b.length = length;
        b.capacity = capacity;
        add(&mut b.append_bytes, append);
        add(&mut b.updates, 1);
    });
}
pub(crate) fn buffer_drop(id: u64, length: usize, capacity: usize) {
    with(|r| {
        let span = r.current();
        let Some(b) = id
            .checked_sub(1)
            .and_then(|i| r.buffers.get_mut(i as usize))
        else {
            bad(BAD_READ);
            return;
        };
        if b.dropped {
            bad(BAD_READ);
        }
        b.length = length;
        b.capacity = capacity;
        b.dropped = true;
        b.drop_span = span;
    });
}

/// Addresses identify live allocations for diagnostics only. No pointer decides
/// semantic equality or authority. Zero-capacity/ZST object lifetimes are not
/// identified; their constructor records say so explicitly.
pub(crate) fn buffer_pointer_update(
    kind: &'static str,
    width: usize,
    old_pointer: usize,
    old_capacity: usize,
    pointer: usize,
    length: usize,
    capacity: usize,
    append: usize,
) {
    if capacity == 0 || width == 0 {
        return;
    }
    let id = if old_capacity == 0 {
        buffer_new(kind, length, capacity, width, pointer)
    } else {
        with(|r| {
            let Some(id) = r.active_buffers.get(&old_pointer).copied() else {
                bad(BAD_READ);
                return 0;
            };
            let row = &r.buffers[id as usize - 1];
            if row.kind != kind || row.width != width || row.dropped {
                bad(BAD_READ);
                return 0;
            }
            if pointer != old_pointer {
                r.active_buffers.remove(&old_pointer);
                if r.active_buffers.insert(pointer, id).is_some() {
                    bad(BAD_READ);
                }
            }
            r.buffers[id as usize - 1].pointer = pointer;
            id
        })
    };
    if id != 0 {
        buffer_update(id, length, capacity, append);
    }
}
pub(crate) fn buffer_pointer_drop(
    kind: &'static str,
    width: usize,
    pointer: usize,
    length: usize,
    capacity: usize,
) {
    if capacity == 0 || width == 0 {
        return;
    }
    let id = with(|r| {
        let Some(id) = r.active_buffers.remove(&pointer) else {
            bad(BAD_READ);
            return 0;
        };
        let row = &r.buffers[id as usize - 1];
        if row.kind != kind || row.width != width || row.dropped {
            bad(BAD_READ);
            return 0;
        }
        id
    });
    if id != 0 {
        buffer_drop(id, length, capacity);
    }
}

pub(crate) fn workspace(tag: &'static str, pointer: usize, length: usize) {
    with(|r| {
        let Some(span) = r.scheduler() else {
            bad(BAD_READ);
            return;
        };
        if r.workspace.len() == SPANS {
            bad(BAD_CAPACITY);
            return;
        }
        let mut matches = r
            .buffers
            .iter()
            .filter(|b| !b.dropped && b.granted != 0 && b.width != 0 && b.pointer == pointer);
        let buffer = matches.next().map(|b| b.id);
        if matches.next().is_some() {
            bad(BAD_READ);
        }
        r.workspace.push(Workspace {
            span,
            tag,
            pointer,
            length,
            buffer,
        });
    });
}
pub(crate) struct Fingerprint {
    start: Instant,
    span: Option<usize>,
}
pub(crate) fn fingerprint_parts(domain: &[u8], parts: &[&[u8]]) -> Fingerprint {
    let id = with(|r| {
        let id = r.current();
        if let Some(id) = id {
            let s = &mut r.spans[id];
            add(&mut s.fingerprints, 1);
            add(&mut s.domain_bytes, domain.len());
            if parts.len() == 3 {
                for (i, part) in parts.iter().enumerate() {
                    add(&mut s.part_bytes[i], part.len());
                }
            } else {
                for part in parts {
                    add(&mut s.part_bytes[0], part.len());
                }
            }
        } else {
            bad(BAD_READ);
        }
        id
    });
    Fingerprint {
        start: Instant::now(),
        span: id,
    }
}
impl Drop for Fingerprint {
    fn drop(&mut self) {
        if let Some(id) = self.span {
            let ns = self.start.elapsed().as_nanos();
            with(|r| match r.spans[id].hash_ns.checked_add(ns) {
                Some(n) => r.spans[id].hash_ns = n,
                None => bad(BAD_ARITHMETIC),
            });
        }
    }
}
fn binding_id(r: &mut Recorder, bytes: &[u8]) -> Option<usize> {
    if let Some(id) = r
        .bindings
        .iter()
        .position(|b| &r.binding_bytes[b.start..b.start + b.length] == bytes)
    {
        return Some(id);
    }
    if r.bindings.len() == BINDINGS
        || bytes.len() > r.binding_bytes.capacity() - r.binding_bytes.len()
    {
        bad(BAD_CAPACITY);
        return None;
    }
    let id = r.bindings.len();
    let start = r.binding_bytes.len();
    r.binding_bytes.extend_from_slice(bytes);
    r.bindings.push(Binding {
        start,
        length: bytes.len(),
    });
    Some(id)
}

pub(crate) fn header(domain: &[u8], head: &[u8], shared: &Arc<[u8]>, tail: usize) {
    with(|r| {
        // Complete byte equality, including distinct Arcs. Retain no pointer,
        // Arc or Weak: diagnostic ownership cannot prolong source allocation.
        let Some(binding) = binding_id(r, shared) else {
            return;
        };
        let span = r.current();
        if domain.len() > 128 || head.len() > 1024 {
            bad(BAD_CAPACITY);
            return;
        }
        let mut key = HeaderKey {
            span,
            domain: [0; 128],
            domain_len: domain.len(),
            head: [0; 1024],
            head_len: head.len(),
            binding,
        };
        key.domain[..domain.len()].copy_from_slice(domain);
        key.head[..head.len()].copy_from_slice(head);
        if let Some(id) = r.group_index.get(&key) {
            let g = &mut r.groups[*id];
            add(&mut g.calls, 1);
            add(&mut g.tail_bytes, tail);
            g.tail_min = g.tail_min.min(tail);
            g.tail_max = g.tail_max.max(tail);
            return;
        }
        if r.groups.len() == GROUPS {
            bad(BAD_CAPACITY);
            return;
        }
        let mut g = Group {
            span,
            domain: [0; 128],
            domain_len: domain.len(),
            head: [0; 1024],
            head_len: head.len(),
            binding,
            calls: 1,
            tail_bytes: tail,
            tail_min: tail,
            tail_max: tail,
        };
        g.domain[..domain.len()].copy_from_slice(domain);
        g.head[..head.len()].copy_from_slice(head);
        r.group_index.insert(key, r.groups.len());
        r.groups.push(g);
    });
}
pub(crate) fn materialized(_tag: &'static str, bytes: usize) {
    with(|r| {
        if let Some(id) = r.current() {
            add(&mut r.spans[id].materializations, 1);
            add(&mut r.spans[id].materialized_bytes, bytes);
        } else {
            bad(BAD_READ);
        }
    });
}
pub(crate) fn next_round(round: usize) -> usize {
    round.checked_add(1).unwrap_or_else(|| {
        bad(BAD_ARITHMETIC);
        round
    })
}
pub(crate) fn propagation_visit(family: &'static str, round: usize) {
    with(|r| {
        let Some(span) = r.current() else {
            bad(BAD_READ);
            return;
        };
        let found = r
            .propagation
            .iter()
            .position(|v| v.span == span && v.round == round && v.family == family);
        let id = match found {
            Some(i) => i,
            None => {
                if r.propagation.len() == SPANS {
                    bad(BAD_CAPACITY);
                    r.active_relation = None;
                    return;
                }
                let i = r.propagation.len();
                r.propagation.push(PropagationRow {
                    span,
                    round,
                    family,
                    visits: 0,
                    changes: 0,
                });
                i
            }
        };
        add(&mut r.propagation[id].visits, 1);
        r.active_relation = Some(id);
    });
}
pub(crate) fn propagation_change() {
    with(|r| {
        if let Some(id) = r.active_relation {
            add(&mut r.propagation[id].changes, 1);
        } else {
            bad(BAD_READ);
        }
    });
}
pub(crate) struct OutputFamily {
    tag: Option<&'static str>,
}
pub(crate) fn output_family(tag: &'static str) -> OutputFamily {
    OutputFamily {
        tag: with(|r| {
            if r.output_stack.len() == DEPTH {
                bad(BAD_CAPACITY);
                return None;
            }
            r.output_stack.push(tag);
            Some(tag)
        }),
    }
}
impl Drop for OutputFamily {
    fn drop(&mut self) {
        if let Some(tag) = self.tag {
            with(|r| {
                if r.output_stack.pop() != Some(tag) {
                    bad(BAD_NESTING);
                }
            });
        }
    }
}
pub(crate) fn payload_segment(bytes: usize) {
    with(|r| {
        let span = r.current();
        let family = r
            .output_stack
            .last()
            .copied()
            .unwrap_or("kernel-inline-not-classified");
        let index = r
            .outputs
            .iter()
            .position(|v| v.span == span && v.family == family);
        let index = match index {
            Some(i) => i,
            None => {
                if r.outputs.len() == SPANS {
                    bad(BAD_CAPACITY);
                    return;
                }
                let i = r.outputs.len();
                r.outputs.push(OutputRow {
                    span,
                    family,
                    calls: 0,
                    payload_bytes: 0,
                });
                i
            }
        };
        add(&mut r.outputs[index].calls, 1);
        add(&mut r.outputs[index].payload_bytes, bytes);
    });
}
fn mark(label: &'static str) {
    with(|r| {
        if r.marks.len() == MARKS {
            bad(BAD_CAPACITY);
            return;
        }
        let live = LIVE.load(Relaxed);
        let peak = PEAK.swap(live, Relaxed).max(live);
        let unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .map(|d| d.as_millis());
        if unix_ms.is_none() {
            bad(BAD_READ);
        }
        r.marks.push(Mark {
            label,
            elapsed_ns: r.epoch.elapsed().as_nanos(),
            unix_ms,
            live,
            peak,
            total: TOTAL.load(Relaxed),
            allocs: ALLOCS.load(Relaxed),
            frees: FREES.load(Relaxed),
            reallocs: REALLOCS.load(Relaxed),
        });
    });
}
fn emit(kind: &str, value: serde_json::Value) {
    println!("G2_{kind} {value}");
}

pub(crate) fn arithmetic_attempt<E: Debug>(
    family: usize,
    resource: usize,
    initial: usize,
    parts: &[usize],
    limit: usize,
    original: &E,
) {
    // A diagnostic replay of only the already available numeric operands. Its
    // result never feeds a compiler guard, quota, counter or expected answer.
    let mut prior = initial;
    for amount in parts {
        let Some(next) = prior.checked_add(*amount) else {
            refusal(family, resource, prior, *amount, None, limit, original);
            return;
        };
        prior = next;
    }
}

pub(crate) fn raw_id(id: u64, resource: usize, value: usize) {
    with(|r| {
        let index = id
            .checked_sub(1)
            .and_then(|i| r.meter_index.get(i as usize))
            .and_then(|row| row.get(resource))
            .copied();
        if let Some(row) = index.and_then(|i| r.rows.get_mut(i)) {
            row.raw_final = Some(value);
            row.raw_peak = Some(row.raw_peak.unwrap_or(0).max(value));
        } else {
            bad(BAD_READ);
        }
    });
}
fn write_binding_data(r: &Recorder, path: &str) -> bool {
    use std::io::Write;
    // Exact bytes are copied once per distinct full-equality binding, never per
    // observation. Output happens after measured result/drop; no per-byte logs.
    let Ok(mut file) = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
    else {
        bad(BAD_READ);
        return false;
    };
    if file
        .write_all(&r.binding_bytes)
        .and_then(|_| file.flush())
        .is_err()
    {
        bad(BAD_READ);
        return false;
    }
    true
}

fn report(r: &Recorder, outcome: &str, k: usize, source_bytes: u64, binding_path: &str) {
    let binding_written = write_binding_data(r, binding_path);
    emit(
        "BINDING_DATA",
        serde_json::json!({"path":binding_path,"bytes":r.binding_bytes.len(),"written":binding_written,"identity_policy":"full equality in worker; sidecar byte ranges are diagnostics"}),
    );
    emit(
        "OUTCOME",
        serde_json::json!({"k":k,"source_bytes":source_bytes,"outcome":outcome,"invalid_flags":INVALID.load(Relaxed),"observer_storage_requested_bytes":r.storage_requested,"counter_row_capacity":ROWS,"counter_row_count":r.rows.len(),"counter_row_width":std::mem::size_of::<MeterRow>(),"meter_capacity":METERS,"meter_count":r.meter_index.len(),"window_capacity":WINDOWS,"observer_ns":r.observer_ns,"caller_context_binding":r.context_binding,"linked_functions_nodes":r.program_population,"scope":"native-v4; worker thread in test PID; OS/tree data collected separately","profile":"CompilationSession::host_default; unchanged compiler limits"}),
    );
    for row in &r.rows {
        let whole_shadow = row.family == 2
            && row.name.text() == "WholeEa4AggregateWork"
            && r.spans
                .get(row.span)
                .is_none_or(|s| s.tag != "native-v4:whole-total-guard");
        emit(
            "COUNTER",
            serde_json::json!({"meter":row.meter,"family":row.family,"resource":row.resource,"name":row.name.text(),"cap":row.cap,"accepted_final":if whole_shadow || !row.observed{None}else{Some(row.final_used)},"accepted_peak":if whole_shadow || !row.observed{None}else{Some(row.peak)},"raw_final":row.raw_final,"raw_peak":row.raw_peak,"measurement_kind":if row.family<4{"charged-counter"}else{"gauge; no inferred work delta"},"created_in_span":row.span,"status":if whole_shadow{"NOT_APPLICABLE: use actual whole-total guard"}else if !row.observed{"TABLE_ONLY: guard or counter not sampled"}else{"OBSERVED"}}),
        );
    }
    if let Some(d) = &r.first {
        emit(
            "FIRST_INSTRUMENTED_REFUSAL",
            serde_json::json!({"meter":d.meter,"span":d.span,"guard":d.kind,"charged_as":d.charged_as.text(),"used_before":d.used,"g":d.g,"attempted":d.attempted,"cap":d.cap,"owner_base":d.base,"effective_prior":d.effective_prior,"original_type":d.original_type,"original_typed_error":d.original.text()}),
        );
    }
    for w in &r.windows {
        emit(
            "WINDOW",
            serde_json::json!({"meter":w.meter,"owner_base":w.base,"aggregate_before":w.before,"g":w.g,"attempted":w.attempted,"cap":w.cap,"accepted_spent":w.accepted_spent,"remaining":w.cap.checked_sub(w.base).and_then(|v|v.checked_sub(w.accepted_spent))}),
        );
    }
    for (id, s) in r.spans.iter().enumerate() {
        let exclusive = s
            .end_ns
            .and_then(|n| n.checked_sub(s.child_ns))
            .and_then(|n| n.checked_sub(s.hash_ns));
        if exclusive.is_none() {
            bad(BAD_NESTING);
        }
        emit(
            "SPAN",
            serde_json::json!({"id":id,"parent":s.parent,"tag":s.tag,"diagnostic_owner_pointer":s.owner_pointer,"caller_context_binding":r.context_binding,"encoding_profile":"native-v4 when entered by the measurement route; direct test roles are separate","inclusive_ns":s.end_ns,"exclusive_ns":exclusive,"child_union_ns":s.child_ns,"fingerprint_ns":s.hash_ns,"charged_deltas_by_native_family_resource":s.work.to_vec(),"meter":s.meter,"s_before":s.s_before,"s_after":s.s_after,"C_D_order_count":s.population,"V_E":s.kernel_population,"P_distinct_adjacency_pairs":s.adjacency_pairs,"scheduler_ticks":s.ticks,"Q":s.ticks[3],"B":s.ticks[14],"N":s.ticks[15],"Qtie":s.tie,"Wsort":s.sort_swaps,"Wheap":s.heap_swaps,"G_exact_header_groups":r.groups.iter().filter(|g|g.span==Some(id)).count(),"X":serde_json::Value::Null,"fingerprint_calls":s.fingerprints,"fingerprint_domain_bytes":s.domain_bytes,"fingerprint_head_shared_tail_bytes":s.part_bytes,"canonical_hash_calls":s.materializations,"canonical_hash_materialized_bytes":s.materialized_bytes}),
        );
    }
    for b in &r.buffers {
        emit(
            "BUFFER",
            serde_json::json!({"id":b.id,"span":b.span,"kind":b.kind,"encoding_family":b.family,"diagnostic_pointer":b.pointer,"requested_capacity":b.requested,"granted_capacity":b.granted,"element_width":b.width,"final_length":b.length,"final_capacity":b.capacity,"accepted_append_bytes":b.append_bytes,"updates":b.updates,"allocation_dropped":b.dropped,"drop_span":b.drop_span,"identity_status":if b.granted==0 || b.width==0{"CONSTRUCTOR_ONLY: no backing allocation; object lifetime untracked"}else{"LIVE_ALLOCATION_ID: Drop observed before backing storage is freed"}}),
        );
    }
    for w in &r.workspace {
        emit(
            "WORKSPACE",
            serde_json::json!({"span":w.span,"tag":w.tag,"diagnostic_pointer":w.pointer,"length":w.length,"buffer_id":w.buffer}),
        );
    }
    for (id, b) in r.bindings.iter().enumerate() {
        emit(
            "BINDING",
            serde_json::json!({"id":id,"length":b.length,"offset":b.start,"sidecar":binding_path}),
        );
    }
    for (id, g) in r.groups.iter().enumerate() {
        emit(
            "HEADER_GROUP",
            serde_json::json!({"id":id,"span":g.span,"binding":g.binding,"domain":&g.domain[..g.domain_len],"exact_framed_head":&g.head[..g.head_len],"Qg":g.calls,"Bg":g.domain_len+g.head_len+r.bindings[g.binding].length,"head_len":g.head_len,"shared_len":r.bindings[g.binding].length,"tail_bytes":g.tail_bytes,"tail_min":g.tail_min,"tail_max":g.tail_max}),
        );
    }
    for m in &r.marks {
        emit(
            "MARK",
            serde_json::json!({"label":m.label,"elapsed_ns":m.elapsed_ns,"unix_ms":m.unix_ms,"live":m.live,"peak_since_previous":m.peak,"total_requested":m.total,"allocs":m.allocs,"frees":m.frees,"reallocs":m.reallocs}),
        );
    }
    for p in &r.propagation {
        emit(
            "PROPAGATION",
            serde_json::json!({"span":p.span,"round":p.round,"family":p.family,"visits":p.visits,"actual_fact_changes":p.changes}),
        );
    }
    for o in &r.outputs {
        emit(
            "OUTPUT_SEGMENTS",
            serde_json::json!({"span":o.span,"family":o.family,"frame_calls":o.calls,"framed_source_payload_bytes":o.payload_bytes}),
        );
    }
    let span_union = r
        .spans
        .iter()
        .filter(|s| s.parent.is_none())
        .filter_map(|s| s.end_ns)
        .try_fold(0u128, |sum, value| sum.checked_add(value));
    if span_union.is_none() {
        bad(BAD_ARITHMETIC);
    }
    // Final flags include report validation, rather than an early clean-looking flag.
    emit(
        "COVERAGE",
        serde_json::json!({"invalid_flags":INVALID.load(Relaxed),"unobserved":"see COUNTER_COVERAGE.json: uncovered pre-EA guard tables; preparation arithmetic/secondary conversion refusals and unsampled fields; private V5/windows; X definition; complete propagation region/dependencies; complete output provenance/context","repair_blocks":["complete next-binding/frontier","R5","R6","R10"],"active_diagnostic_buffer_allocations":r.active_buffers.len(),"zero_capacity_and_zst_object_lifetimes":"NOT_OBSERVED","span_union_ns":span_union}),
    );
}
fn source_context() -> SourceCompilationIdentityContextV1 {
    SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .unwrap()
}
fn run(path: &str) -> (Recorder, Text, u64) {
    let bytes = std::fs::metadata(path).expect("bound source file").len();
    INVALID.store(0, Relaxed);
    // Every diagnostic Vec is allocated before the measured worker interval.
    OBSERVER.with(|slot| {
        assert!(slot.borrow().is_none());
        *slot.borrow_mut() = Some(Recorder::new());
    });
    mark("worker:ready");
    let outcome;
    {
        let _worker = span("worker:production-route", 0);
        let context = source_context();
        with(|r| r.context_binding = binding_id(r, context.canonical_bytes()));
        let program = Linker::new()
            .link_unclassified_with_source_identity(path, context)
            .expect("bound G2 input must link");
        with(|r| {
            r.program_population = Some((
                program.module().definitions.len(),
                program.module().graph.nodes.len(),
            ))
        });
        mark("frontend:linked");
        independently_validate_module_source_authority(program.module()).unwrap();
        mark("frontend:validated");
        let session = CompilationSession::host_default();
        mark("pipeline:entered");
        let result = CompilerPipeline::new(&session).lower_to_lir(program);
        mark("pipeline:returned");
        outcome = match result {
            Ok(_) => panic!("production published LIR before UsageLinearity; stop and report"),
            Err(CompilerPipelineError::UsageLinearityAuditUnavailable { effect_audited }) => {
                let widths = (
                    effect_audited.program_identity_bytes().len(),
                    effect_audited.evidence_manifest_bytes().len(),
                    effect_audited.completed_component_count(),
                    effect_audited.definition_binding_count(),
                    effect_audited.final_record_count(),
                    effect_audited.aggregate_work(),
                );
                drop(effect_audited);
                Text::new(format_args!(
                    "UsageLinearityAuditUnavailable identity={} manifest={} components={} bindings={} final_records={} aggregate={}",
                    widths.0, widths.1, widths.2, widths.3, widths.4, widths.5
                ))
            }
            Err(error) => {
                let text = Text::new(format_args!(
                    "Refused {error}; cause={:?}",
                    std::error::Error::source(&error)
                ));
                drop(error);
                text
            }
        };
        mark("result:dropped");
    }
    let recorder = OBSERVER.with(|slot| slot.borrow_mut().take()).unwrap();
    (recorder, outcome, bytes)
}
#[test]
#[ignore = "G2 measurement; writer supplies bound LOOM_CAP_SOURCE and LOOM_G2_K"]
fn g2_measure_route_from_environment() {
    let path = std::env::var("LOOM_CAP_SOURCE").expect("missing bound LOOM_CAP_SOURCE");
    let binding_path =
        std::env::var("LOOM_G2_BINDING_OUTPUT").expect("missing fresh bound sidecar path");
    let k: usize = std::env::var("LOOM_G2_K")
        .expect("missing bound LOOM_G2_K")
        .parse()
        .unwrap();
    assert!(
        [1, 2, 4, 6, 7, 8, 9, 10].contains(&k),
        "only the approved measurement batch"
    );
    let (r, outcome, bytes) = std::thread::Builder::new()
        .name("g2-cap-attrib".into())
        .stack_size(256 * 1024 * 1024)
        .spawn(move || run(&path))
        .unwrap()
        .join()
        .unwrap();
    println!();
    report(&r, outcome.text(), k, bytes, &binding_path);
    assert_eq!(
        INVALID.load(Relaxed),
        0,
        "invalid observation: preserve outcome and reject attribution"
    );
}
#[test]
fn observer_activation_follows_the_worker_and_does_not_propagate_to_children() {
    std::thread::spawn(|| {
        OBSERVER.with(|s| *s.borrow_mut() = Some(Recorder::new()));
        let id = meter(1);
        assert_ne!(id, 0);
        assert_eq!(std::thread::spawn(|| meter(1)).join().unwrap(), 0);
        OBSERVER.with(|s| {
            let r = s.borrow_mut().take().unwrap();
            assert_eq!(r.next_meter, 1);
        });
    })
    .join()
    .unwrap();
}
#[test]
fn header_groups_require_all_framed_and_binding_operands() {
    std::thread::spawn(|| {
        OBSERVER.with(|s| *s.borrow_mut() = Some(Recorder::new()));
        {
            let _call = span("test:headers", 0);
            header(b"d", b"length=3;h", &Arc::from(&b"aaa"[..]), 1);
            header(b"d", b"length=3;h", &Arc::from(&b"aaa"[..]), 2);
            header(b"d", b"length=3;h", &Arc::from(&b"aab"[..]), 1);
            header(b"d", b"length=4;h", &Arc::from(&b"aaa"[..]), 1);
            header(b"e", b"length=3;h", &Arc::from(&b"aaa"[..]), 1);
        }
        OBSERVER.with(|s| {
            let r = s.borrow_mut().take().unwrap();
            assert_eq!(r.groups.len(), 4);
            assert_eq!(r.groups[0].calls, 2);
            assert_eq!(r.bindings.len(), 2);
        });
    })
    .join()
    .unwrap();
}
#[test]
fn refused_g_is_not_accepted_and_first_original_refusal_is_retained() {
    std::thread::spawn(|| {
        OBSERVER.with(|s| *s.borrow_mut() = Some(Recorder::new()));
        let id = meter(1);
        cap(id, 1, 0, &"resource", 10);
        accepted(id, 0, 7);
        deny(
            id,
            "remaining",
            &"resource",
            7,
            4,
            Some(11),
            10,
            Some(3),
            Some(10),
            &"original-first",
        );
        deny(
            id,
            "mapped",
            &"resource",
            7,
            4,
            Some(11),
            10,
            None,
            None,
            &"later-mapped",
        );
        OBSERVER.with(|s| {
            let r = s.borrow_mut().take().unwrap();
            assert_eq!(r.rows[0].final_used, 7);
            assert_eq!(r.first.unwrap().original.text(), "\"original-first\"");
        });
    })
    .join()
    .unwrap();
}

#[test]
fn diagnostic_meter_shapes_fit_all_families_without_armed_storage_growth() {
    std::thread::spawn(|| {
        INVALID.store(0, Relaxed);
        OBSERVER.with(|s| *s.borrow_mut() = Some(Recorder::new()));
        // Source-bound diagnostic counts, including the rows lost after R2 filled.
        // Put all 1,512 encoder tables first: EA-4-B must still retain its rows.
        let shapes = [
            (8, 1512, 3),
            (0, 16, 14),
            (1, 6, 17),
            (2, 4, 11),
            (2, 3, 1),
            (3, 1, 27),
            (4, 1, 4),
            (5, 14, 5),
            (6, 1, 5),
            (7, 4, 7),
            (9, 3, 2),
        ];
        let before = TOTAL.load(Relaxed);
        for (family, meters, resources) in shapes {
            let mut caps = [("test-resource", usize::MAX); 32];
            if family == 1 {
                caps[5].0 = "SccWork";
                caps[15].0 = "ReconstructionWork";
                caps[16].0 = "AggregateWork";
            }
            for _ in 0..meters {
                if family >= 4 {
                    let _gauge = scope(family, "test:diagnostic-gauge", &caps[..resources]);
                    raw(family, resources - 1, 1);
                    sample(family, resources - 1, 1);
                } else {
                    let id = table_meter(family, &caps[..resources]);
                    accepted(id, resources - 1, 1);
                    if family == 1 {
                        accepted(id, 5, 17);
                        let scheduler = span("kernel:scheduler", 0);
                        with(|r| assert_eq!(r.spans[scheduler.id.unwrap()].s_before, Some(17)));
                        accepted(id, 5, 23);
                        let span_id = scheduler.id.unwrap();
                        drop(scheduler);
                        with(|r| assert_eq!(r.spans[span_id].s_after, Some(23)));
                    }
                }
            }
        }
        assert_eq!(
            TOTAL.load(Relaxed),
            before,
            "armed row recording must not allocate"
        );
        assert_eq!(INVALID.load(Relaxed), 0);
        OBSERVER.with(|s| {
            let r = s.borrow_mut().take().unwrap();
            let mut counts = [0; 10];
            for row in &r.rows {
                counts[row.family] += 1;
            }
            assert_eq!(counts, [224, 102, 47, 27, 4, 70, 5, 28, 4536, 6]);
            assert_eq!(r.rows.len(), 5049);
            assert_eq!(r.meter_index.len(), 1565);
            assert_eq!(ROWS - r.rows.len(), 3143);
            assert_eq!(r.rows.capacity(), ROWS);
            assert_eq!(r.meter_index.capacity(), METERS);
            assert_eq!(r.windows.capacity(), WINDOWS);
            assert!(std::mem::size_of::<MeterRow>() <= 2048);
        });
    })
    .join()
    .unwrap();
}

#[test]
fn full_observer_tables_flag_capacity_and_keep_original_meter_window_bounds() {
    std::thread::spawn(|| {
        INVALID.store(0, Relaxed);
        OBSERVER.with(|s| *s.borrow_mut() = Some(Recorder::new()));
        assert_eq!(ROWS % 32, 0);
        let caps = [("test-resource", usize::MAX); 32];
        for _ in 0..ROWS / 32 {
            table_meter(8, &caps);
        }
        assert_eq!(INVALID.load(Relaxed), 0);
        let refused = meter(8);
        cap(refused, 8, 0, &"past-full-row-table", usize::MAX);
        assert_eq!(INVALID.load(Relaxed), BAD_CAPACITY);
        with(|r| {
            assert_eq!(r.rows.len(), ROWS);
            assert_eq!(r.meter_index[refused as usize - 1][0], usize::MAX);
        });
        // Preserve missing-read invalidity too: overflow is never a clean sample.
        raw_id(refused, 0, 1);
        assert_eq!(INVALID.load(Relaxed), BAD_CAPACITY | BAD_READ);
        while with(|r| r.meter_index.len()) < METERS {
            assert_ne!(meter(8), 0);
        }
        assert_eq!(meter(8), 0);
        for id in 1..=WINDOWS {
            window(id as u64, 0, 0, 0, Some(0), usize::MAX);
        }
        window(WINDOWS as u64 + 1, 0, 0, 0, Some(0), usize::MAX);
        with(|r| {
            assert_eq!(r.rows.len(), ROWS);
            assert_eq!(r.meter_index.len(), METERS);
            assert_eq!(r.windows.len(), WINDOWS);
            assert_eq!(r.rows.capacity(), ROWS);
            assert_eq!(r.meter_index.capacity(), METERS);
            assert_eq!(r.windows.capacity(), WINDOWS);
        });
        assert_eq!(INVALID.load(Relaxed), BAD_CAPACITY | BAD_READ);
        OBSERVER.with(|s| drop(s.borrow_mut().take()));
    })
    .join()
    .unwrap();
}
