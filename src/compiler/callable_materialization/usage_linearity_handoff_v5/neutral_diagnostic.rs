//! Test-only bounded diagnostic storage. This module never authorizes work.
//!
//! Allocate on the parent before the 512 KiB worker starts. Hooks carry only a
//! weak slab reference and diagnostic emergency state, never a compiler owner.
//! Publication of a compiler failure requires an explicit propagated Cause;
//! merely observing a failed local operation does not publish that failure.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};

mod requests;
pub(super) use requests::Request;
mod ea_windows;
#[cfg(test)]
mod ea_windows_tests;
mod i1;
mod native_windows;
mod p_native;
#[cfg(test)]
pub(super) mod physical;
pub(super) use native_windows::{LocalEvent, Window};
pub(super) mod ea_context;
pub(super) mod front_windows;
mod native_windows_tests;

pub(super) const COORDINATES: usize = 16;
const MAX_LOCAL: usize = 35;
const HEADER: usize = 128;
const NAMESPACE: usize = 95;
static NEXT_NAMESPACE: AtomicU64 = AtomicU64::new(1);

fn next_namespace(counter: &AtomicU64) -> Option<u64> {
    counter
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
            if value == 0 {
                None
            } else {
                value.checked_add(1)
            }
        })
        .ok()
}
const FAILURE_CELLS: usize = 96;
const SNAPSHOTS: usize = HEADER;
const FRAMES: usize = SNAPSHOTS + 8 * 24;
const ATTRIBUTION: usize = FRAMES + 8 * 64;
const CLOSED: usize = ATTRIBUTION + 16 * 48;
const EPOCHS: usize = CLOSED + 8 * 56;
const DIMENSIONS: usize = EPOCHS + 256 * 256;
const PHYSICAL: usize = DIMENSIONS + 32 * 24;
const OWNERS: usize = PHYSICAL + 16 * 24;
const CAUSES: usize = OWNERS + 16 * 16;
const CAUSE_CAPACITY: usize = 16;
const SLAB_CELLS: usize = CAUSES + CAUSE_CAPACITY * 96;
pub(super) const SCALAR_BYTES: usize = (SLAB_CELLS + 2 * FAILURE_CELLS) * 8;

// Slab header: sequence, transaction, epoch count, frame depth, closed count,
// pending request, snapshot count, direct producer mask, suppression count,
// handled causes. Remaining cells hold initial/current/accepted primitive data.
const INITIAL: usize = 16;
const CURRENT: usize = INITIAL + COORDINATES;
const ACCEPTED: usize = CURRENT + COORDINATES;
const UNATTRIBUTED: usize = ACCEPTED + COORDINATES;

// EA-ATTACHMENT-R1's fixed header map. No native authority is stored here.
pub(super) const LIFECYCLE: usize = 96;
pub(super) const P_TRANSACTION: usize = 97;
pub(super) const EA_TRANSACTION: usize = 98;
pub(super) const P_CLOSE_SEQUENCE: usize = 99;
pub(super) const EA_START_SEQUENCE: usize = 100;
pub(super) const EA_CLOSE_SEQUENCE: usize = 101;
pub(super) const P_DISPOSITION: usize = 102;
pub(super) const EA_DISPOSITION: usize = 103;
pub(super) const P_TERMINAL_STAGE: usize = 104;
pub(super) const EA_TERMINAL_STAGE: usize = 105;
pub(super) const LAST_EXPECTED_EA_CAUSE: usize = 106;
pub(super) const LAST_EXPECTED_EA_CONTEXT: usize = 107;
pub(super) const CONTEXT_INSTALL: usize = 108;
pub(super) const FT_OPERATION: usize = 109;
pub(super) const FT_EXPECTATION: usize = 110;
pub(super) const PENDING_SCOPE_EPOCH: usize = 111;
pub(super) const PENDING_SCOPE_INVOCATION: usize = 112;
pub(super) const TLS_INVALID: usize = 113;
pub(super) const FT_COMPLETED: usize = 114;
pub(super) const FT_SUCCEEDED: usize = 115;
pub(super) const FT_EXPECTED_ERRORS: usize = 116;
pub(super) const ACTIVE_SCOPES: usize = 117;
pub(super) const ACTIVE_BUDGETS: usize = 118;
pub(super) const INVOCATION_DEPTH: usize = 119;
pub(super) const CONTEXT_FOOTER: usize = 120;

pub(super) const UNSTARTED: u64 = 0;
pub(super) const P_ACTIVE: u64 = 1;
pub(super) const P_CLOSED: u64 = 2;
pub(super) const EA_ACTIVE: u64 = 3;
pub(super) const EA_CLOSED: u64 = 4;
pub(super) const EXPECTED_BLOCKED: u64 = 1;
pub(super) const EXPECTED_EA_CONTROLS_COMPLETE: u64 = 2;
// Actual I2paFailureStageV1::EligibilityValidation discriminant.
const ELIGIBILITY_VALIDATION_STAGE: u64 = 2;
const FINAL_FT_EXPECTATION: u64 = 13;
// Expectation ID n occupies bit n; bit zero is reserved.
pub(super) const FT_REQUIRED_MASK: u64 = (1 << 14) - 2;
pub(super) const FT_ERROR_MASK: u64 = (1 << 4) | (1 << 6) | (1 << 9) | (1 << 12);
pub(super) const FT_SUCCESS_MASK: u64 = FT_REQUIRED_MASK & !FT_ERROR_MASK;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u64)]
pub(super) enum Invalid {
    Unavailable = 1,
    Busy = 2,
    Shape = 3,
    Capacity = 4,
    Arithmetic = 5,
    MismatchedState = 6,
    UnmatchedSpan = 7,
    CauseLink = 8,
    RequestLink = 9,
    UnexpectedProducer = 10,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Primitive {
    Category(usize),
    AggregateOnly,
    Peak,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct NativeFailure {
    pub code: u64,
    pub resource: u64,
    pub limit: u64,
    pub amount: u64,
}

/// Opaque link to one captured failure in one window of one transaction.
/// Kept separately from native Result so instrumentation cannot alter errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Cause {
    namespace: u64,
    transaction: u64,
    epoch: u64,
    sequence: u64,
    row: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Epoch(u64, u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Span(u64, u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RequestId(u64, u64);

struct FixedFailure {
    // 0 = empty, 1 = claimed/incomplete, 2 = complete. A partial publication
    // is never reported as a complete failure record.
    cells: [AtomicU64; FAILURE_CELLS],
}

impl FixedFailure {
    fn new() -> Self {
        Self {
            cells: std::array::from_fn(|_| AtomicU64::new(0)),
        }
    }

    fn publish(&self, metadata: &[u64], before: &[u64], after: &[u64]) {
        if metadata.len() > 16 || before.len() > MAX_LOCAL || after.len() > MAX_LOCAL {
            return;
        }
        if self.cells[0]
            .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return;
        }
        self.cells[1].store(metadata.len() as u64, Ordering::Relaxed);
        self.cells[2].store(before.len() as u64, Ordering::Relaxed);
        self.cells[3].store(after.len() as u64, Ordering::Relaxed);
        for (index, value) in metadata.iter().enumerate() {
            self.cells[4 + index].store(*value, Ordering::Relaxed);
        }
        for (index, value) in before.iter().enumerate() {
            self.cells[20 + index].store(*value, Ordering::Relaxed);
        }
        for (index, value) in after.iter().enumerate() {
            self.cells[55 + index].store(*value, Ordering::Relaxed);
        }
        self.cells[0].store(2, Ordering::Release);
    }

    fn read(&self) -> Vec<u64> {
        // Parent/report path only. Hooks do not allocate.
        let state = self.cells[0].load(Ordering::Acquire);
        let mut out = vec![0; FAILURE_CELLS];
        out[0] = state;
        if state == 2 {
            for (dest, source) in out.iter_mut().skip(1).zip(self.cells.iter().skip(1)) {
                *dest = source.load(Ordering::Relaxed);
            }
        }
        out
    }
}

struct Emergency {
    invalid: AtomicU64,
    compiler: FixedFailure,
    diagnostic: FixedFailure,
}

impl Emergency {
    fn invalidate(&self, why: Invalid) {
        self.invalid.fetch_or(1u64 << why as u64, Ordering::Relaxed);
        self.diagnostic.publish(&[why as u64], &[], &[]);
    }
}

#[derive(Clone)]
pub(super) struct Handle {
    slab: Weak<Mutex<Vec<u64>>>,
    emergency: Arc<Emergency>,
}

impl std::fmt::Debug for Handle {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("NeutralDiagnosticHandle")
            .finish_non_exhaustive()
    }
}

pub(super) struct Owner {
    slab: Arc<Mutex<Vec<u64>>>,
    emergency: Arc<Emergency>,
}

#[derive(Debug)]
pub(super) struct Report {
    pub invalid: u64,
    pub slab: Option<Vec<u64>>,
    pub compiler: Vec<u64>,
    pub diagnostic: Vec<u64>,
    pub scalar_bytes: usize,
    pub slab_capacity_bytes: usize,
    pub mutex_vec_layout_bytes: usize,
    pub emergency_layout_bytes: usize,
    pub handle_layout_bytes: usize,
}

impl Report {
    /// Parent-only inspection of one complete fixed-width epoch row.
    pub(super) fn window(&self, index: usize) -> Option<&[u64]> {
        let cells = self.slab.as_ref()?;
        if index >= 256 || index as u64 >= cells[2] {
            return None;
        }
        cells.get(EPOCHS + index * 256..EPOCHS + (index + 1) * 256)
    }
}

impl Owner {
    pub(super) fn new() -> Result<Self, std::collections::TryReserveError> {
        let mut slab = Vec::new();
        slab.try_reserve_exact(SLAB_CELLS)?;
        slab.resize(SLAB_CELLS, 0);
        // Unsampled physical metadata is explicitly NOT_OBSERVED.
        #[cfg(test)]
        for row in slab[PHYSICAL..OWNERS].chunks_exact_mut(24) {
            row[5..].fill(physical::NOT_OBSERVED);
        }
        let namespace = next_namespace(&NEXT_NAMESPACE).unwrap_or(0);
        slab[NAMESPACE] = namespace;
        let owner = Self {
            slab: Arc::new(Mutex::new(slab)),
            emergency: Arc::new(Emergency {
                invalid: AtomicU64::new(0),
                compiler: FixedFailure::new(),
                diagnostic: FixedFailure::new(),
            }),
        };
        if namespace == 0 {
            owner.emergency.invalidate(Invalid::Arithmetic);
        }
        Ok(owner)
    }

    pub(super) fn handle(&self) -> Handle {
        Handle {
            slab: Arc::downgrade(&self.slab),
            emergency: Arc::clone(&self.emergency),
        }
    }

    /// Parent only, after joining the worker; this allocation is not a hook.
    pub(super) fn report(&self) -> Report {
        let slab = match self.slab.try_lock() {
            Ok(value) => Some((value.clone(), value.capacity() * 8)),
            Err(_) => {
                self.emergency.invalidate(Invalid::Busy);
                None
            }
        };
        let capacity = slab.as_ref().map_or(0, |(_, cap)| *cap);
        Report {
            invalid: self.emergency.invalid.load(Ordering::Acquire),
            slab: slab.map(|(cells, _)| cells),
            compiler: self.emergency.compiler.read(),
            diagnostic: self.emergency.diagnostic.read(),
            scalar_bytes: SCALAR_BYTES,
            slab_capacity_bytes: capacity,
            mutex_vec_layout_bytes: std::mem::size_of::<Mutex<Vec<u64>>>(),
            emergency_layout_bytes: std::mem::size_of::<Emergency>(),
            handle_layout_bytes: std::mem::size_of::<Handle>(),
        }
    }
}

impl Handle {
    pub(super) fn with<R>(
        &self,
        callback: impl FnOnce(&mut [u64]) -> Result<R, Invalid>,
    ) -> Option<R> {
        let Some(owner) = self.slab.upgrade() else {
            self.emergency.invalidate(Invalid::Unavailable);
            return None;
        };
        let Ok(mut cells) = owner.try_lock() else {
            self.emergency.invalidate(Invalid::Busy);
            return None;
        };
        match callback(&mut cells) {
            Ok(value) => Some(value),
            Err(error) => {
                self.emergency.invalidate(error);
                None
            }
        }
    }

    pub(super) fn invalidate(&self, why: Invalid) {
        self.emergency.invalidate(why);
    }

    pub(super) fn begin(&self, transaction: u64, initial: &[u64; COORDINATES]) {
        self.with(|cells| {
            if transaction == 0
                || cells[1] != 0
                || cells[NAMESPACE] == 0
                || cells[LIFECYCLE] != UNSTARTED
                || cells[P_TRANSACTION] != 0
                || cells[EA_TRANSACTION] != 0
            {
                return Err(Invalid::MismatchedState);
            }
            cells[1] = transaction;
            cells[P_TRANSACTION] = transaction;
            cells[LIFECYCLE] = P_ACTIVE;
            // Two snapshot slots are reserved for the first native denial.
            cells[6] = 2;
            cells[INITIAL..INITIAL + COORDINATES].copy_from_slice(initial);
            cells[CURRENT..CURRENT + COORDINATES].copy_from_slice(initial);
            Ok(())
        });
    }

    fn clean_transition(&self) -> Result<(), Invalid> {
        if self.emergency.invalid.load(Ordering::Acquire) != 0
            || self.emergency.compiler.cells[0].load(Ordering::Acquire) != 0
        {
            return Err(Invalid::MismatchedState);
        }
        Ok(())
    }

    /// Call only after the original typed EligibilityValidation/BlockedSource,
    /// retained blocked-owner and single-open-dependency assertions succeed.
    /// A resource Cause is not a substitute for that explicit continuation.
    pub(super) fn finish_p_expected_blocked(&self, stage: u64) -> bool {
        self.with(|cells| {
            self.clean_transition()?;
            check_p_active(cells)?;
            if stage != ELIGIBILITY_VALIDATION_STAGE
                || cells[P_CLOSE_SEQUENCE] != 0
                || cells[P_DISPOSITION] != 0
                || cells[EA_TRANSACTION] != 0
            {
                return Err(Invalid::MismatchedState);
            }
            check_quiescent(cells, cells[P_TRANSACTION])?;
            let event = sequence(cells)?;
            cells[LIFECYCLE] = P_CLOSED;
            cells[P_CLOSE_SEQUENCE] = event;
            cells[P_DISPOSITION] = EXPECTED_BLOCKED;
            cells[P_TERMINAL_STAGE] = stage;
            Ok(())
        })
        .is_some()
    }

    /// Starts the sole distinct EA transaction without resetting any history.
    pub(super) fn begin_ea(&self, transaction: u64) -> bool {
        self.with(|cells| {
            self.clean_transition()?;
            if cells[LIFECYCLE] != P_CLOSED
                || cells[P_DISPOSITION] != EXPECTED_BLOCKED
                || cells[P_TERMINAL_STAGE] != ELIGIBILITY_VALIDATION_STAGE
                || cells[P_CLOSE_SEQUENCE] == 0
                || cells[P_TRANSACTION] == 0
                || cells[1] != cells[P_TRANSACTION]
                || transaction == 0
                || transaction == cells[P_TRANSACTION]
                || cells[EA_TRANSACTION] != 0
                || cells[EA_START_SEQUENCE] != 0
                || cells[EA_CLOSE_SEQUENCE] != 0
                || cells[EA_DISPOSITION] != 0
            {
                return Err(Invalid::MismatchedState);
            }
            check_quiescent(cells, cells[P_TRANSACTION])?;
            let event = sequence(cells)?;
            cells[1] = transaction;
            cells[LIFECYCLE] = EA_ACTIVE;
            cells[EA_TRANSACTION] = transaction;
            cells[EA_START_SEQUENCE] = event;
            Ok(())
        })
        .is_some()
    }

    /// ContextGuard supplies its install nonce after native destruction. None
    /// is available only to pure sink controls with no installed context.
    pub(super) fn finish_ea(&self, stage: u64, footer: Option<u64>) -> bool {
        self.with(|cells| {
            self.clean_transition()?;
            check_active(cells)?;
            if cells[LIFECYCLE] != EA_ACTIVE
                || stage != FINAL_FT_EXPECTATION
                || cells[EA_CLOSE_SEQUENCE] != 0
                || cells[EA_DISPOSITION] != 0
                || cells[CONTEXT_FOOTER] != 0
                || cells[FT_COMPLETED] != FT_REQUIRED_MASK
                || cells[FT_SUCCEEDED] != FT_SUCCESS_MASK
                || cells[FT_EXPECTED_ERRORS] != FT_ERROR_MASK
            {
                return Err(Invalid::MismatchedState);
            }
            match footer {
                Some(nonce) if nonce != 0 && cells[CONTEXT_INSTALL] == nonce => {}
                None if cells[CONTEXT_INSTALL] == 0 => {}
                _ => return Err(Invalid::MismatchedState),
            }
            check_quiescent(cells, cells[EA_TRANSACTION])?;
            let last = cells[LAST_EXPECTED_EA_CAUSE];
            if last == 0 || last > cells[10] || last > CAUSE_CAPACITY as u64 {
                return Err(Invalid::CauseLink);
            }
            let row = CAUSES + (last as usize - 1) * 96;
            if cells[row] != last
                || cells[row + 1] != cells[EA_TRANSACTION]
                || cells[row + 3] == 0
                || cells[row + 4] != 3
                || cells[row + 5] != cells[LAST_EXPECTED_EA_CONTEXT]
            {
                return Err(Invalid::CauseLink);
            }
            let event = sequence(cells)?;
            cells[LIFECYCLE] = EA_CLOSED;
            cells[EA_CLOSE_SEQUENCE] = event;
            cells[EA_DISPOSITION] = EXPECTED_EA_CONTROLS_COMPLETE;
            cells[EA_TERMINAL_STAGE] = stage;
            if footer.is_some() {
                cells[CONTEXT_FOOTER] = event;
            }
            Ok(())
        })
        .is_some()
    }

    pub(super) fn enter(&self, role: u64) -> Option<Span> {
        self.with(|cells| {
            check_p_active(cells)?;
            let depth = cells[3] as usize;
            if depth >= 8 {
                return Err(Invalid::Capacity);
            }
            let id = sequence(cells)?;
            let base = FRAMES + depth * 64;
            cells[base..base + 64].fill(0);
            cells[base] = id;
            cells[base + 1] = role;
            cells[base + 18] = cells[1];
            cells[3] += 1;
            Ok(Span(id, cells[NAMESPACE]))
        })
    }

    pub(super) fn exit(&self, span: Span) {
        self.with(|cells| {
            check_p_active(cells)?;
            let depth = cells[3] as usize;
            if depth == 0
                || span.1 != cells[NAMESPACE]
                || cells[FRAMES + (depth - 1) * 64] != span.0
                || cells[FRAMES + (depth - 1) * 64 + 18] != cells[1]
            {
                return Err(Invalid::UnmatchedSpan);
            }
            let count = cells[4] as usize;
            if count >= 8 {
                return Err(Invalid::Capacity);
            }
            let from = FRAMES + (depth - 1) * 64;
            let to = CLOSED + count * 56;
            // A compact exclusive summary; parent counters never absorb child totals.
            for index in 0..19 {
                cells[to + index] = cells[from + index];
            }
            cells[3] -= 1;
            cells[4] += 1;
            Ok(())
        });
    }

    pub(super) fn request_begin(&self) -> Option<RequestId> {
        self.with(|cells| {
            check_p_active(cells)?;
            if cells[5] != 0 {
                return Err(Invalid::RequestLink);
            }
            let token = sequence(cells)?;
            cells[5] = token;
            Ok(RequestId(token, cells[NAMESPACE]))
        })
    }

    pub(super) fn request_end(&self, token: RequestId) {
        self.with(|cells| {
            check_p_active(cells)?;
            if token.0 == 0 || cells[5] != token.0 || token.1 != cells[NAMESPACE] {
                return Err(Invalid::RequestLink);
            }
            cells[5] = 0;
            Ok(())
        });
    }

    pub(super) fn suppressed(&self) {
        self.with(|cells| {
            check_p_active(cells)?;
            cells[8] = plus(cells[8], 1)?;
            Ok(())
        });
    }

    /// Called once at the native primitive boundary, including refused attempts.
    /// Neither an observer nor a wrapper adds accepted charges a second time.
    pub(super) fn primitive(
        &self,
        kind: Primitive,
        amount: u64,
        before: &[u64; COORDINATES],
        after: &[u64; COORDINATES],
        failure: Option<NativeFailure>,
    ) {
        let _ = self.primitive_inner(kind, amount, before, after, failure, false);
    }

    // Only the exact TLS companion may authorize an idle direct-P token.
    // Existing scalar callers retain the unit-returning primitive API.
    fn primitive_inner(
        &self,
        kind: Primitive,
        amount: u64,
        before: &[u64; COORDINATES],
        after: &[u64; COORDINATES],
        failure: Option<NativeFailure>,
        direct: bool,
    ) -> Option<Cause> {
        self.with(|cells| {
            check_p_active(cells)?;
            let event = sequence(cells)?;
            if &cells[CURRENT..CURRENT + COORDINATES] != before {
                return Err(Invalid::MismatchedState);
            }
            let category = match kind {
                Primitive::Category(value) if value < 14 => Some(value),
                Primitive::Category(_) => return Err(Invalid::Shape),
                _ => None,
            };
            if let Some(index) = category {
                cells[7] |= 1 << index;
            }
            if let Some(error) = failure {
                if before != after {
                    return Err(Invalid::MismatchedState);
                }
                if cells[80] == 0 {
                    cells[80] = event;
                    cells[81] = cells[5];
                    cells[82] = error.code;
                    cells[83] = error.resource;
                    cells[84] = error.limit;
                    cells[85] = error.amount;
                    cells[86] = cells[1];
                    cells[SNAPSHOTS] = 1;
                    cells[SNAPSHOTS + 1] = event;
                    cells[SNAPSHOTS + 2..SNAPSHOTS + 18].copy_from_slice(before);
                    cells[SNAPSHOTS + 18] = cells[1];
                    cells[SNAPSHOTS + 24] = 2;
                    cells[SNAPSHOTS + 25] = event;
                    cells[SNAPSHOTS + 26..SNAPSHOTS + 42].copy_from_slice(after);
                    cells[SNAPSHOTS + 42] = cells[1];
                }
                return requests::primitive_request(
                    cells,
                    event,
                    kind,
                    amount,
                    before,
                    after,
                    Some(error),
                    direct,
                );
            }
            // Independently check only the mutation shape; native acceptance and
            // amounts still come from the actual meter, never from this ledger.
            for index in 0..COORDINATES {
                let expected = match kind {
                    Primitive::Category(c) if index == c || index == 14 => {
                        plus(before[index], amount)?
                    }
                    Primitive::AggregateOnly if index == 14 => plus(before[index], amount)?,
                    Primitive::Peak if index == 15 => before[index].max(amount),
                    _ => before[index],
                };
                if after[index] != expected {
                    return Err(Invalid::MismatchedState);
                }
            }
            for index in 0..COORDINATES {
                let delta = after[index] - before[index];
                if index < 15 {
                    cells[ACCEPTED + index] = plus(cells[ACCEPTED + index], delta)?;
                    let bucket = if cells[3] == 0 {
                        UNATTRIBUTED
                    } else {
                        FRAMES + (cells[3] as usize - 1) * 64 + 2
                    };
                    cells[bucket + index] = plus(cells[bucket + index], delta)?;
                }
                cells[CURRENT + index] = after[index];
            }
            requests::primitive_request(cells, event, kind, amount, before, after, None, false)?;
            Ok(None)
        })
        .flatten()
    }

    pub(super) fn snapshot(&self, site: u64, actual: &[u64; COORDINATES]) {
        self.with(|cells| {
            check_p_active(cells)?;
            if &cells[CURRENT..CURRENT + COORDINATES] != actual {
                return Err(Invalid::MismatchedState);
            }
            let count = cells[6] as usize;
            if count >= 8 {
                return Err(Invalid::Capacity);
            }
            let base = SNAPSHOTS + count * 24;
            cells[base] = site;
            cells[base + 1] = sequence(cells)?;
            cells[base + 2..base + 18].copy_from_slice(actual);
            cells[base + 18] = cells[1];
            cells[6] += 1;
            Ok(())
        });
    }

    /// Capture real constructor state. A fork keeps the real nonzero state and
    /// refers to a parent of the same shape; it never shares the parent's epoch.
    pub(super) fn window(
        &self,
        kind: u64,
        site: u64,
        initial: &[u64],
        limits: &[u64],
        parent: Option<Epoch>,
    ) -> Option<Epoch> {
        self.with(|cells| {
            check_active(cells)?;
            if initial.len() > MAX_LOCAL || limits.len() > MAX_LOCAL || initial.is_empty() {
                return Err(Invalid::Shape);
            }
            if let Some(parent) = parent {
                let base = epoch_base(cells, parent)?;
                if cells[base + 2] != kind
                    || cells[base + 6] as usize != initial.len()
                    || &cells[base + 51..base + 51 + initial.len()] != initial
                    || cells[base + 7] as usize != limits.len()
                    || &cells[base + 86..base + 86 + limits.len()] != limits
                {
                    return Err(Invalid::MismatchedState);
                }
            }
            let count = cells[2] as usize;
            if count >= 256 {
                return Err(Invalid::Capacity);
            }
            let epoch = Epoch(count as u64 + 1, cells[NAMESPACE]);
            let base = EPOCHS + count * 256;
            cells[base] = epoch.0;
            cells[base + 1] = parent.map_or(0, |p| p.0);
            cells[base + 2] = kind;
            cells[base + 3] = site;
            cells[base + 4] = cells[1];
            cells[base + 5] = 1;
            cells[base + 6] = initial.len() as u64;
            cells[base + 7] = limits.len() as u64;
            cells[base + 16..base + 16 + initial.len()].copy_from_slice(initial);
            cells[base + 51..base + 51 + initial.len()].copy_from_slice(initial);
            cells[base + 86..base + 86 + limits.len()].copy_from_slice(limits);
            cells[2] += 1;
            Ok(epoch)
        })
    }

    /// Mirror a real local operation. Partial native updates on Err are kept.
    /// The caller must carry the returned Cause through actual Err branches.
    pub(super) fn local(
        &self,
        epoch: Epoch,
        before: &[u64],
        after: &[u64],
        failure: Option<NativeFailure>,
    ) -> Option<Cause> {
        self.with(|cells| local_event(cells, epoch, before, after, failure))
            .flatten()
    }

    pub(super) fn handled(&self, cause: Cause, context: u64) {
        self.with(|cells| {
            let row = cause_base(cells, cause)?;
            if !(1..=2).contains(&cells[row + 4]) || cells[row + 5] != context {
                return Err(Invalid::CauseLink);
            }
            cells[row + 4] = 3;
            if cause.epoch != 0 {
                let epoch = epoch_base(cells, Epoch(cause.epoch, cause.namespace))?;
                cells[epoch + 9] = plus(cells[epoch + 9], 1)?;
            }
            cells[9] = plus(cells[9], 1)?;
            if cells[LIFECYCLE] == EA_ACTIVE {
                cells[LAST_EXPECTED_EA_CAUSE] = cause.row;
                cells[LAST_EXPECTED_EA_CONTEXT] = context;
            }
            Ok(())
        });
    }

    /// Each conversion explicitly names the incoming and outgoing error context.
    /// Tokens are not inferred from a label, nearby timestamp or last error.
    pub(super) fn propagate(&self, cause: Cause, from: u64, to: u64) -> Option<Cause> {
        self.with(|cells| {
            let row = cause_base(cells, cause)?;
            if !(1..=2).contains(&cells[row + 4]) || cells[row + 5] != from || to == 0 {
                return Err(Invalid::CauseLink);
            }
            cells[row + 4] = 2;
            cells[row + 5] = to;
            Ok(cause)
        })
    }

    /// Only the owning transaction Err path may commit a propagated cause.
    pub(super) fn commit_failure(&self, cause: Cause, context: u64, stage: u64, outer_error: u64) {
        self.with(|cells| {
            check_p_active(cells)?;
            let row = cause_base(cells, cause)?;
            if cells[row + 4] == 4
                && cells[row + 5] == context
                && cells[row + 11] == stage
                && cells[row + 12] == outer_error
            {
                return Ok(()); // Same final annotation, not another native event.
            }
            if cells[row + 4] != 2 || cells[row + 5] != context {
                return Err(Invalid::CauseLink);
            }
            let count = cells[row + 10] as usize;
            self.emergency.compiler.publish(
                &[
                    cause.transaction,
                    cause.epoch,
                    cause.sequence,
                    cells[row + 6],
                    cells[row + 7],
                    cells[row + 9],
                    cells[row + 8],
                    context,
                    stage,
                    outer_error,
                    cells[row + 13],
                    cells[row + 14],
                    cells[row + 15],
                ],
                &cells[row + 16..row + 16 + count],
                &cells[row + 51..row + 51 + count],
            );
            cells[row + 4] = 4;
            cells[row + 11] = stage;
            cells[row + 12] = outer_error;
            Ok(())
        });
    }

    /// A P outer Err with missing tables/links retains no invented local origin.
    /// Publishing still requires readable P lifecycle identity; an unavailable
    /// slab cannot certify that this is P rather than a stale producer in EA.
    pub(super) fn unknown_failure(&self, transaction: u64, stage: u64, error: u64) {
        self.with(|cells| {
            check_p_active(cells)?;
            if transaction != cells[1] {
                return Err(Invalid::CauseLink);
            }
            self.emergency.compiler.publish(
                &[transaction, 0, 0, 0, 0, 0, 0, 0, stage, error],
                &[],
                &[],
            );
            self.emergency.invalidate(Invalid::CauseLink);
            Ok(())
        });
    }

    pub(super) fn close(&self, epoch: Epoch, actual: &[u64]) {
        self.with(|cells| {
            let base = epoch_base(cells, epoch)?;
            if cells[base + 5] != 1
                || cells[base + 191] != 0 // EA associations retire only at their actual owner boundary.
                || cells[base + 6] as usize != actual.len()
                || &cells[base + 51..base + 51 + actual.len()] != actual
            {
                return Err(Invalid::MismatchedState);
            }
            cells[base + 5] = 2;
            Ok(())
        });
    }
}

// One sink transaction for generic and association-bound actual observations.
fn local_event(
    cells: &mut [u64],
    epoch: Epoch,
    before: &[u64],
    after: &[u64],
    failure: Option<NativeFailure>,
) -> Result<Option<Cause>, Invalid> {
    let base = epoch_base(cells, epoch)?;
    let count = cells[base + 6] as usize;
    if cells[base + 5] != 1
        || count != before.len()
        || count != after.len()
        || &cells[base + 51..base + 51 + count] != before
    {
        return Err(Invalid::MismatchedState);
    }
    let seq = sequence(cells)?;
    cells[base + 51..base + 51 + count].copy_from_slice(after);
    if cells[base + 191] != 0 {
        cells[base + 197] = seq;
    }
    let Some(error) = failure else {
        return Ok(None);
    };
    // Preserve the first native failure for this window permanently.
    // Provisional/handled/propagating causes have their own bounded rows.
    if cells[base + 8] == 0 {
        cells[base + 8] = seq;
        cells[base + 10] = error.code;
        cells[base + 11] = error.resource;
        cells[base + 12] = error.amount;
        cells[base + 15] = error.limit;
        cells[base + 121..base + 121 + count].copy_from_slice(before);
        cells[base + 156..base + 156 + count].copy_from_slice(after);
    }
    let cause_count = cells[10] as usize;
    if cause_count >= CAUSE_CAPACITY {
        return Err(Invalid::Capacity);
    }
    let row = CAUSES + cause_count * 96;
    cells[row] = cause_count as u64 + 1;
    cells[row + 1] = cells[1];
    cells[row + 2] = epoch.0;
    cells[row + 3] = seq;
    cells[row + 4] = 1;
    cells[row + 6] = error.code;
    cells[row + 7] = error.resource;
    cells[row + 8] = error.limit;
    cells[row + 9] = error.amount;
    cells[row + 10] = count as u64;
    cells[row + 16..row + 16 + count].copy_from_slice(before);
    cells[row + 51..row + 51 + count].copy_from_slice(after);
    cells[10] += 1;
    Ok(Some(Cause {
        namespace: cells[NAMESPACE],
        transaction: cells[1],
        epoch: epoch.0,
        sequence: seq,
        row: cause_count as u64 + 1,
    }))
}

pub(super) fn plus(left: u64, right: u64) -> Result<u64, Invalid> {
    left.checked_add(right).ok_or(Invalid::Arithmetic)
}

pub(super) fn sequence(cells: &mut [u64]) -> Result<u64, Invalid> {
    cells[0] = plus(cells[0], 1)?;
    Ok(cells[0])
}

pub(super) fn check_active(cells: &[u64]) -> Result<(), Invalid> {
    let transaction = match cells[LIFECYCLE] {
        P_ACTIVE => cells[P_TRANSACTION],
        EA_ACTIVE if cells[EA_TRANSACTION] != cells[P_TRANSACTION] => cells[EA_TRANSACTION],
        _ => return Err(Invalid::MismatchedState),
    };
    if transaction == 0 || cells[1] != transaction || cells[NAMESPACE] == 0 {
        return Err(Invalid::MismatchedState);
    }
    Ok(())
}

pub(super) fn check_p_active(cells: &[u64]) -> Result<(), Invalid> {
    if cells[LIFECYCLE] != P_ACTIVE {
        return Err(Invalid::UnexpectedProducer);
    }
    check_active(cells)
}

fn check_quiescent(cells: &[u64], transaction: u64) -> Result<(), Invalid> {
    if cells[3] != 0
        || cells[5] != 0
        || cells[11..16].iter().any(|value| *value != 0)
        || cells[90] != 0
        || cells[91] != 0
        || cells[FT_OPERATION] != 0
        || cells[FT_EXPECTATION] != 0
        || cells[PENDING_SCOPE_EPOCH] != 0
        || cells[PENDING_SCOPE_INVOCATION] != 0
        || cells[TLS_INVALID] != 0
        || cells[ACTIVE_SCOPES] != 0
        || cells[ACTIVE_BUDGETS] != 0
        || cells[INVOCATION_DEPTH] != 0
        || cells[CONTEXT_FOOTER] != 0
    {
        return Err(Invalid::MismatchedState);
    }
    if cells[2] > 256 || cells[10] > CAUSE_CAPACITY as u64 {
        return Err(Invalid::Capacity);
    }
    for index in 0..cells[2] as usize {
        let base = EPOCHS + index * 256;
        if cells[base + 4] == transaction && cells[base + 5] != 2 {
            return Err(Invalid::MismatchedState);
        }
    }
    for index in 0..cells[10] as usize {
        let row = CAUSES + index * 96;
        if cells[row + 1] == transaction && cells[row + 4] != 3 {
            return Err(Invalid::CauseLink);
        }
    }
    Ok(())
}

pub(super) fn epoch_base(cells: &[u64], epoch: Epoch) -> Result<usize, Invalid> {
    check_active(cells)?;
    if epoch.0 == 0 || epoch.0 > cells[2] || epoch.0 > 256 || epoch.1 != cells[NAMESPACE] {
        return Err(Invalid::Shape);
    }
    let base = EPOCHS + (epoch.0 as usize - 1) * 256;
    if cells[base] != epoch.0 || cells[base + 4] != cells[1] {
        return Err(Invalid::MismatchedState);
    }
    Ok(base)
}

pub(super) fn cause_base(cells: &[u64], cause: Cause) -> Result<usize, Invalid> {
    check_active(cells)?;
    if cause.row == 0
        || cause.row > cells[10]
        || cause.row > CAUSE_CAPACITY as u64
        || cause.namespace != cells[NAMESPACE]
    {
        return Err(Invalid::CauseLink);
    }
    let row = CAUSES + (cause.row as usize - 1) * 96;
    if cells[row] != cause.row
        || cells[row + 1] != cause.transaction
        || cause.transaction != cells[1]
        || cells[row + 2] != cause.epoch
        || cells[row + 3] != cause.sequence
    {
        return Err(Invalid::CauseLink);
    }
    Ok(row)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod lifecycle_tests;
