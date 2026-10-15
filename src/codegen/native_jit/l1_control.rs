//! Fixed test observer and fault gates for the synchronous generated L1 caller.
//! This supplies no public invocation authority or complete provider bound.
use crate::lir::types::{P0S1Failure, p0_s2::P0S2Failure};
use std::alloc::{Layout, alloc_zeroed, dealloc};
use std::cell::Cell;
use std::ptr::NonNull;

pub(crate) const WORD_SITE: usize = 0;
pub(crate) const CONTEXT_SITE: usize = 1;
pub(crate) const STATE_SITE: usize = 2;
pub(crate) const CAPTURE_SITE: usize = 3; // per-descriptor ordinal follows
pub(crate) const SITES: usize = 16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct DisposalRecord {
    pub(crate) attempts: usize,
    pub(crate) acquisitions: usize,
    pub(crate) returns: usize,
    pub(crate) identity: usize,
    pub(crate) request: usize,
    pub(crate) alignment: usize,
    pub(crate) status_before_release: i32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum WordMutation { #[default] None, Foreign, Stale, Replay }
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct NativeL1Cuts {
    pub(crate) acquisition: Option<(usize, bool)>,
    pub(crate) backing: Option<(u8, bool)>,
    pub(crate) constructor: Option<(usize, bool)>,
    pub(crate) words: WordMutation,
    pub(crate) abandon_after_generated_return: bool,
    pub(crate) observer_capacity: Option<usize>,
    pub(crate) observer_panic_at: Option<u64>,
}
pub(crate) struct NativeL1Control {
    pub(crate) cuts: NativeL1Cuts,
    pub(crate) first_status: Cell<i32>,
    pub(crate) records: Cell<[DisposalRecord; SITES]>,
    pub(crate) prefix: Cell<crate::lir::interpreter::P0S2PrefixTrace>,
    pub(crate) prefix_cleanup_status: Cell<Option<i32>>,
    pub(crate) helper_calls: Cell<usize>,
    pub(crate) constructor_calls: Cell<usize>,
    pub(crate) mutation_reached: Cell<bool>,
    pub(crate) retired_word: Cell<Option<i64>>,
    pub(crate) generated_returned: Cell<bool>,
    pub(crate) abandonment_reached: Cell<bool>,
    pub(crate) observer_failed: Cell<bool>,
}
impl NativeL1Control {
    pub(crate) fn new(cuts: NativeL1Cuts) -> Self {
        Self { cuts, first_status: Cell::new(0), records: Cell::new([DisposalRecord::default(); SITES]),
            prefix: Cell::new(Default::default()), prefix_cleanup_status: Cell::new(None),
            helper_calls: Cell::new(0), constructor_calls: Cell::new(0), mutation_reached: Cell::new(false),
            retired_word: Cell::new(None), generated_returned: Cell::new(false),
            abandonment_reached: Cell::new(false), observer_failed: Cell::new(false) }
    }
    pub(crate) fn select(&self, status: i32) {
        if self.first_status.get() == 0 { self.first_status.set(status); }
    }
    pub(crate) fn prefix_cleanup(&self, error: P0S2Failure) {
        self.select(error.status());
        self.prefix_cleanup_status.set(Some(self.first_status.get()));
    }
    pub(crate) fn acquire(&self, site: usize, layout: Layout) -> Result<NonNull<u8>, P0S1Failure> {
        assert!(site < SITES);
        let mut records = self.records.get();
        assert_eq!(records[site].attempts, 0);
        records[site].attempts = 1; records[site].request = layout.size();
        records[site].alignment = layout.align(); self.records.set(records);
        if self.cuts.acquisition == Some((site, false)) {
            self.select(P0S1Failure::Allocation.status()); return Err(P0S1Failure::Allocation);
        }
        let base = NonNull::new(unsafe { alloc_zeroed(layout) }).ok_or_else(|| {
            self.select(P0S1Failure::Allocation.status()); P0S1Failure::Allocation
        })?;
        let mut records = self.records.get(); records[site].acquisitions = 1;
        records[site].identity = base.as_ptr() as usize; self.records.set(records);
        if self.cuts.acquisition == Some((site, true)) {
            self.select(P0S1Failure::Allocation.status()); self.before_release(site);
            unsafe { dealloc(base.as_ptr(), layout); } self.released(site, base.as_ptr() as usize);
            return Err(P0S1Failure::Allocation);
        }
        Ok(base)
    }
    /// Ticket storage is fully default-initialized by its holder before use.
    /// Avoid a redundant zeroing pass while retaining the exact site5 cuts.
    pub(crate) fn acquire_ticket_storage(&self, layout: Layout) -> Result<NonNull<u8>, P0S1Failure> {
        let site = 5;
        assert!(site < SITES);
        let mut records = self.records.get();
        assert_eq!(records[site].attempts, 0);
        records[site].attempts = 1; records[site].request = layout.size();
        records[site].alignment = layout.align(); self.records.set(records);
        if self.cuts.acquisition == Some((site, false)) {
            self.select(P0S1Failure::Allocation.status()); return Err(P0S1Failure::Allocation);
        }
        let base = NonNull::new(unsafe { std::alloc::alloc(layout) }).ok_or_else(|| {
            self.select(P0S1Failure::Allocation.status()); P0S1Failure::Allocation
        })?;
        let mut records = self.records.get(); records[site].acquisitions = 1;
        records[site].identity = base.as_ptr() as usize; self.records.set(records);
        if self.cuts.acquisition == Some((site, true)) {
            self.select(P0S1Failure::Allocation.status()); self.before_release(site);
            unsafe { dealloc(base.as_ptr(), layout); } self.released(site, base.as_ptr() as usize);
            return Err(P0S1Failure::Allocation);
        }
        Ok(base)
    }
    pub(crate) fn before_release(&self, site: usize) {
        let mut records = self.records.get();
        assert_eq!(records[site].acquisitions, 1); assert_eq!(records[site].returns, 0);
        records[site].status_before_release = self.first_status.get(); self.records.set(records);
    }
    pub(crate) fn released(&self, site: usize, identity: usize) {
        let mut records = self.records.get(); assert_eq!(records[site].identity, identity);
        assert_eq!(records[site].returns, 0); records[site].returns = 1; self.records.set(records);
    }
    pub(crate) fn assert_disposed(&self) {
        for record in self.records.get() { assert_eq!(record.acquisitions, record.returns);
            if record.returns != 0 { assert_eq!(record.status_before_release, self.first_status.get()); } }
        for record in self.prefix.get().records { assert_eq!(record.acquired, record.released); }
    }
}
