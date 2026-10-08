//! Fallible storage for the priced paths, with a test-only allocation-failure seam.
//!
//! Every heap allocation on a priced path goes through these helpers after its debit, so allocator
//! failure returns `AllocationFailed` with the debit kept and the unallocated live amount released by
//! the caller. `Box::new` cannot fail softly, so `try_box` allocates through the global allocator
//! itself.

use std::alloc::{Layout, alloc};

#[cfg(test)]
thread_local! {
    static FAIL_AFTER: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

/// Test seam: the allocation `n` allocations from now fails (0 is the next one); `None` disarms it.
#[cfg(test)]
pub(crate) fn fail_allocation_after(n: Option<u64>) {
    FAIL_AFTER.with(|cell| cell.set(n));
}

#[cfg(test)]
fn injected_failure() -> bool {
    FAIL_AFTER.with(|cell| match cell.get() {
        Some(0) => {
            cell.set(None);
            true
        }
        Some(n) => {
            cell.set(Some(n - 1));
            false
        }
        None => false,
    })
}

#[cfg(not(test))]
fn injected_failure() -> bool {
    false
}

/// Reserves exactly `count` more elements; false on allocator failure.
pub(crate) fn reserve_exact<T>(items: &mut Vec<T>, count: usize) -> bool {
    !injected_failure() && items.try_reserve_exact(count).is_ok()
}

/// Reserves exactly `count` more text bytes; false on allocator failure.
pub(crate) fn reserve_text(text: &mut String, count: usize) -> bool {
    !injected_failure() && text.try_reserve_exact(count).is_ok()
}

/// Moves `value` into a new heap node, or returns `None` when the allocator fails (the value is then
/// dropped).
pub(crate) fn try_box<T>(value: T) -> Option<Box<T>> {
    if injected_failure() {
        return None;
    }
    let layout = Layout::new::<T>();
    if layout.size() == 0 {
        return Some(Box::new(value));
    }
    // SAFETY: `layout` has a nonzero size, as `alloc` requires. A null result is checked before any
    // use. The pointer is written exactly once with a valid `T` and then owned by `Box`, which frees it
    // through the same global allocator with `Layout::new::<T>()`, the layout `Box<T>` uses.
    unsafe {
        let pointer = alloc(layout).cast::<T>();
        if pointer.is_null() {
            return None;
        }
        pointer.write(value);
        Some(Box::from_raw(pointer))
    }
}
