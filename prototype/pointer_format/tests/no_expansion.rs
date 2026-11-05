//! P10 analogue: the whole pointer pipeline (produce with v1-canonical lazy
//! ordering, encode, bounded decode, closure validation, canonical check,
//! independent source check, exact v1 sizes and meter replay) never builds
//! the expanded v1 records. Measured with a counting allocator; this is the
//! only test in this binary so no other test shares the counters.
//! SYNTHETIC input: a chain where each level references the previous one
//! twice (labelled synthetic; it is not a compiler capture).

mod common;

use loom_pointer_format_prototype::archive::{self, Limits};
use loom_pointer_format_prototype::{Archive, check, produce::produce, v1};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            let live = LIVE.fetch_add(layout.size(), Relaxed) + layout.size();
            PEAK.fetch_max(live, Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        unsafe { System.dealloc(p, layout) };
        LIVE.fetch_sub(layout.size(), Relaxed);
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let q = unsafe { System.realloc(p, layout, new_size) };
        if !q.is_null() {
            if new_size >= layout.size() {
                let live =
                    LIVE.fetch_add(new_size - layout.size(), Relaxed) + new_size - layout.size();
                PEAK.fetch_max(live, Relaxed);
            } else {
                LIVE.fetch_sub(layout.size() - new_size, Relaxed);
            }
        }
        q
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[test]
fn p10_no_hidden_expansion_on_a_synthetic_exponential_chain() {
    println!(
        "SYNTHETIC chain: levels | v1 ComponentCanonicalBytes | v1 CompletedSummaryCanonicalBytes | archive bytes | peak extra heap | lazy compares (calls, max bytes)"
    );
    let mut previous: Option<(u64, u64)> = None;
    for levels in [1usize, 2, 4, 8, 12, 16, 20] {
        let source = common::chain(levels);
        let _ = v1::take_compare_stats();
        let base = LIVE.load(Relaxed);
        PEAK.store(base, Relaxed);
        let completion = produce(&source).unwrap();
        let (bytes, _) = archive::encode(&completion).unwrap();
        let opened = Archive::open(&bytes, Limits::UNLIMITED).unwrap();
        check::against_source(opened.completion(), &source).unwrap();
        let charges = v1::Charges::of(opened.view()).unwrap();
        let component = charges.component_total().unwrap();
        let summary = charges.summary_total().unwrap();
        let peak = PEAK.load(Relaxed).saturating_sub(base);
        let stats = v1::take_compare_stats();
        println!(
            "{levels:>2} | {component:>22} | {summary:>22} | {:>7} | {peak:>9} | ({}, {})",
            bytes.len(),
            stats.calls,
            stats.max_bytes
        );
        assert!(
            peak < 4 << 20,
            "pipeline heap {peak} bytes at {levels} levels"
        );
        if let Some((c0, _)) = previous {
            assert!(component > c0);
        }
        previous = Some((component, summary));
        if levels == 20 {
            assert!(
                component > 1 << 40,
                "v1 is astronomically larger than the heap used"
            );
        }
    }
}
