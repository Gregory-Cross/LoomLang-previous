//! R0 word-buffer preparation component. These tests do not execute generated
//! native loops and do not qualify machine frame/spill/stack or owner transfer.
use crate::lir::backend_legal::native_l1_plan::NativeL1FrameLayout;
use crate::lir::types::P0S1Failure;
use std::alloc::{alloc_zeroed, dealloc, Layout};
use std::cell::Cell;
use std::ptr::NonNull;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct AllocationObservation {
    pub(super) original_base: usize,
    pub(super) requested_bytes: usize,
    pub(super) alignment: usize,
    pub(super) acquisitions: u32,
    pub(super) dealloc_returns: u32,
    pub(super) first_failure_at_cleanup: Option<P0S1Failure>,
}

pub(super) struct PreparedWords<'a> {
    base: NonNull<i64>,
    allocation: Layout,
    frame_words: usize,
    transfer_words: usize,
    first_failure: Option<P0S1Failure>,
    observer: &'a Cell<AllocationObservation>,
}
impl<'a> PreparedWords<'a> {
    pub(super) fn prepare(plan: &NativeL1FrameLayout, observer: &'a Cell<AllocationObservation>)
        -> Result<Self, P0S1Failure> {
        let words = plan.frame_words.checked_add(plan.transfer_words)
            .ok_or(P0S1Failure::RequestOverflow)?;
        let allocation = Layout::array::<i64>(words).map_err(|_| P0S1Failure::RequestOverflow)?;
        if words == 0 || plan.frame_words == 0 || plan.transfer_words == 0 {
            return Err(P0S1Failure::RuntimeIdentity);
        }
        let raw = unsafe { alloc_zeroed(allocation) };
        let base = NonNull::new(raw.cast::<i64>()).ok_or(P0S1Failure::Allocation)?;
        observer.set(AllocationObservation { original_base: base.as_ptr() as usize,
            requested_bytes: allocation.size(), alignment: allocation.align(), acquisitions: 1,
            ..AllocationObservation::default() });
        Ok(Self { base, allocation, frame_words: plan.frame_words,
            transfer_words: plan.transfer_words, first_failure: None, observer })
    }
    pub(super) fn values(&self) -> &[i64] {
        unsafe { std::slice::from_raw_parts(self.base.as_ptr(), self.frame_words) }
    }
    pub(super) fn initialize(&mut self, values: &[i64]) -> Result<(), P0S1Failure> {
        if let Some(error) = self.first_failure { return Err(error); }
        if values.len() != self.frame_words { return self.fail(P0S1Failure::RuntimeIdentity); }
        unsafe { std::slice::from_raw_parts_mut(self.base.as_ptr(), self.frame_words) }
            .copy_from_slice(values);
        Ok(())
    }
    fn fail<T>(&mut self, error: P0S1Failure) -> Result<T, P0S1Failure> {
        Err(*self.first_failure.get_or_insert(error))
    }
    /// Snapshot all source cells before publishing any destination. The caller's
    /// move list is borrowed; no clone/reserve/allocation occurs in this method.
    /// Raw words are not independent owners; a future real consumer must bind
    /// the exact validated owner/phi transaction, lifetime and failure suffix.
    pub(super) fn parallel_transfer(&mut self, moves: &[(usize, usize)]) -> Result<(), P0S1Failure> {
        if let Some(error) = self.first_failure { return Err(error); }
        if moves.len() > self.transfer_words { return self.fail(P0S1Failure::RuntimeIdentity); }
        for (ordinal, &(source, destination)) in moves.iter().enumerate() {
            if source >= self.frame_words || destination >= self.frame_words
                || moves[..ordinal].iter().any(|&(_, previous)| previous == destination) {
                return self.fail(P0S1Failure::RuntimeIdentity);
            }
        }
        let scratch = unsafe { self.base.as_ptr().add(self.frame_words) };
        for (index, &(source, _)) in moves.iter().enumerate() {
            unsafe { scratch.add(index).write(self.base.as_ptr().add(source).read()); }
        }
        for (index, &(_, destination)) in moves.iter().enumerate() {
            unsafe { self.base.as_ptr().add(destination).write(scratch.add(index).read()); }
        }
        for index in 0..moves.len() { unsafe { scratch.add(index).write(0); } }
        Ok(())
    }
}
impl Drop for PreparedWords<'_> {
    fn drop(&mut self) {
        let mut observation = self.observer.get();
        // Status is fixed before disposal; this records the actual cleanup entry.
        observation.first_failure_at_cleanup = self.first_failure;
        self.observer.set(observation);
        unsafe { dealloc(self.base.as_ptr().cast(), self.allocation); }
        observation.dealloc_returns += 1;
        self.observer.set(observation);
    }
}

fn plan(frame: usize, transfer: usize) -> NativeL1FrameLayout {
    NativeL1FrameLayout { function: crate::lir::ids::LirFunctionId::from_u32(0),
        frame_words: frame, transfer_words: transfer, slots: Vec::new(), edges: Vec::new() }
}
#[test]
fn native_l1_prepared_words_parallel_swap_keeps_old_state() {
    let observer = Cell::new(AllocationObservation::default());
    let layout = plan(3, 3);
    assert_eq!(layout.request_bytes().unwrap(), 48); // independent6 words x8 bytes
    let mut words = PreparedWords::prepare(&layout, &observer).unwrap();
    assert_eq!(words.values(), &[0, 0, 0]);
    words.initialize(&[5, 7, 0]).unwrap();
    words.parallel_transfer(&[(0, 1), (1, 0)]).unwrap();
    assert_eq!(words.values(), &[7, 5, 0]); // source q=0 stays ordinary data
    let original = observer.get();
    assert_eq!((original.requested_bytes, original.alignment, original.acquisitions), (48, 8, 1));
    for _ in 0..32 { words.parallel_transfer(&[(0, 1), (1, 0)]).unwrap(); }
    assert_eq!(words.values(), &[7, 5, 0]);
    assert_eq!(observer.get(), original); // no new acquisition/growth
    drop(words);
    let closed = observer.get();
    assert_eq!((closed.original_base, closed.dealloc_returns), (original.original_base, 1));
    assert_eq!(closed.first_failure_at_cleanup, None);
}
#[test]
fn native_l1_prepared_words_shape_failure_fixes_status_before_cleanup() {
    let observer = Cell::new(AllocationObservation::default());
    let mut words = PreparedWords::prepare(&plan(3, 3), &observer).unwrap();
    words.initialize(&[5, 7, 11]).unwrap();
    assert_eq!(words.parallel_transfer(&[(0, 3)]), Err(P0S1Failure::RuntimeIdentity));
    assert_eq!(words.values(), &[5, 7, 11]);
    assert_eq!(words.parallel_transfer(&[(0, 1)]), Err(P0S1Failure::RuntimeIdentity));
    assert_eq!(words.values(), &[5, 7, 11]);
    drop(words);
    assert_eq!(observer.get().first_failure_at_cleanup, Some(P0S1Failure::RuntimeIdentity));
    assert_eq!(observer.get().dealloc_returns, 1);
}
#[test]
fn native_l1_prepared_words_capacity_and_duplicate_destination_refuse_precommit() {
    for moves in [&[(0, 1), (1, 2)][..], &[(0, 1), (2, 1)][..]] {
        let observer = Cell::new(AllocationObservation::default());
        let mut words = PreparedWords::prepare(&plan(3, 1), &observer).unwrap();
        words.initialize(&[5, 7, 11]).unwrap();
        assert_eq!(words.parallel_transfer(moves), Err(P0S1Failure::RuntimeIdentity));
        assert_eq!(words.values(), &[5, 7, 11]);
        drop(words);
        assert_eq!(observer.get().dealloc_returns, 1);
    }
    let observer = Cell::new(AllocationObservation::default());
    let mut words = PreparedWords::prepare(&plan(3, 3), &observer).unwrap();
    words.initialize(&[5, 7, 11]).unwrap();
    assert_eq!(words.parallel_transfer(&[(0, 1), (2, 1)]), Err(P0S1Failure::RuntimeIdentity));
    assert_eq!(words.values(), &[5, 7, 11]);
}
#[test]
fn native_l1_prepared_words_layout_overflow_refuses_before_acquisition() {
    let observer = Cell::new(AllocationObservation::default());
    assert!(matches!(PreparedWords::prepare(&plan(usize::MAX, 1), &observer),
        Err(P0S1Failure::RequestOverflow)));
    assert_eq!(observer.get(), AllocationObservation::default());
}
