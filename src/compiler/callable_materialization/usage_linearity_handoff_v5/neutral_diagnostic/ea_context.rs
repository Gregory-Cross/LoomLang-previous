//! Test-only constant TLS routing and bounded native invocation companions.
//! No native owner, reference, result, pointer or policy is stored here.
use super::ea_windows::Association;
use super::*;
use std::cell::{Cell, RefCell};

const DEPTH: usize = 4;
const BUSY: usize = 5;
const OPERATION: usize = 6;
const EXPECTATION: usize = 7;
const BUDGET: usize = 8;
const BUDGET_GENERATION: usize = 9;
const PENDING: usize = 10;
const CONSTRUCTOR: usize = 11;
const ARMED: usize = 12;
const UNWIND: usize = 13;
const FOOTER: usize = 14;
const ACTIVE: u64 = 1;
const CHILD_PENDING: u64 = 2;
const RETURNED_OK: u64 = 3;
const RETURNED_ERR: u64 = 4;
const UNWOUND: u64 = 5;
const P_PREPARE: u64 = 0x5001;

pub(in super::super) const LIMIT: u64 = 1;
pub(in super::super) const AMOUNT: u64 = 2;
pub(in super::super) const PRIOR: u64 = 4;
pub(in super::super) const LANE: u64 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub(in super::super) struct ErrorInfo {
    pub failure: NativeFailure,
    pub presence: u64,
    pub detail: u64,
    pub lane: u64,
    pub prior: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u64)]
pub(in super::super) enum OriginKind {
    I1 = 1,
    POrigin = 10,
    PSubject = 11,
    PMeet = 12,
    PDerivation = 13,
    PPrivate = 14,
    Scope = 80,
    Budget = 81,
    Policy = 82,
    Semantic = 83,
    Arithmetic = 84,
}

#[repr(C)]
struct TlsPayload {
    handle: Option<Handle>,
    words: [u64; 16],
    frames: [[u64; 16]; 16],
}

thread_local! {
    static ROUTE: RefCell<TlsPayload> = const { RefCell::new(TlsPayload {
        handle: None, words: [0; 16], frames: [[0; 16]; 16],
    }) };
    static FAULTS: Cell<u64> = const { Cell::new(0) };
}

#[repr(C)]
pub(in super::super) struct ContextGuard {
    handle: Handle,
    namespace: u64,
    install: u64,
}

#[repr(C)]
pub(in super::super) struct CallGuard {
    namespace: u64,
    transaction: u64,
    invocation: u64,
    index: u64,
}

#[repr(C)]
pub(in super::super) struct ConstructorGuard {
    namespace: u64,
    transaction: u64,
    invocation: u64,
    index: u64,
    epoch: u64,
    generation: u64,
}

#[repr(C)]
pub(in super::super) struct BudgetMarker {
    namespace: u64,
    transaction: u64,
    epoch: u64,
    generation: u64,
    final_site: u64,
    final_sequence: u64,
}

/// Owner-local linear proof of the actual P prepare invocation. Its live TLS
/// frame prevents a transaction switch; it retains diagnostics only.
#[repr(C)]
pub(in super::super) struct PReturnPermit {
    handle: Handle,
    namespace: u64,
    transaction: u64,
    install: u64,
    invocation: u64,
    index: u64,
}

// Explicit expected target layout checks; these are not measured receipts.
const _: () = {
    assert!(std::mem::size_of::<Handle>() == 16);
    assert!(std::mem::size_of::<Option<Handle>>() == 16);
    assert!(std::mem::size_of::<TlsPayload>() == 2192);
    assert!(std::mem::size_of::<RefCell<TlsPayload>>() == 2200);
    assert!(std::mem::size_of::<Cell<u64>>() == 8);
    assert!(std::mem::size_of::<ContextGuard>() == 32);
    assert!(std::mem::size_of::<CallGuard>() == 32);
    assert!(std::mem::size_of::<ConstructorGuard>() == 48);
    assert!(std::mem::size_of::<BudgetMarker>() == 48);
    assert!(std::mem::size_of::<PReturnPermit>() == 56);
    assert!(std::mem::size_of::<ErrorInfo>() == 64);
};

// At most one existing TLS frame is copied into a hook's local state.
struct RouteCopy {
    handle: Handle,
    words: [u64; 16],
    frame: [u64; 16],
}

fn fault(why: Invalid) {
    let _ = FAULTS.try_with(|faults| faults.set(faults.get() | (1 << why as u64)));
}

fn flush(handle: &Handle) {
    let mask = match FAULTS.try_with(|faults| faults.replace(0)) {
        Ok(mask) => mask,
        Err(_) => {
            handle.invalidate(Invalid::Unavailable);
            return;
        }
    };
    if mask == 0 {
        return;
    }
    for why in [
        Invalid::Unavailable,
        Invalid::Busy,
        Invalid::Shape,
        Invalid::Capacity,
        Invalid::Arithmetic,
        Invalid::MismatchedState,
        Invalid::UnmatchedSpan,
        Invalid::CauseLink,
        Invalid::RequestLink,
        Invalid::UnexpectedProducer,
    ] {
        if mask & (1 << why as u64) != 0 {
            handle.invalidate(why);
        }
    }
    handle.with(|cells| {
        cells[TLS_INVALID] |= mask;
        Ok(())
    });
}

fn acquire() -> Option<RouteCopy> {
    let result = ROUTE.try_with(|cell| {
        let mut route = cell.try_borrow_mut().map_err(|_| Invalid::Busy)?;
        if route.handle.is_none() && route.words[ARMED] == 0 {
            return Ok(None);
        }
        if route.words[ARMED] == 0 || route.words[0] == 0 || route.words[2] == 0 {
            return Err(Invalid::MismatchedState);
        }
        if route.words[BUSY] != 0 {
            return Err(Invalid::Busy);
        }
        let depth = route.words[DEPTH];
        if depth > 16 {
            return Err(Invalid::Capacity);
        }
        let handle = route.handle.as_ref().ok_or(Invalid::Unavailable)?.clone();
        let words = route.words;
        let frame = if depth == 0 {
            [0; 16]
        } else {
            route.frames[depth as usize - 1]
        };
        route.words[BUSY] = 1;
        Ok(Some(RouteCopy {
            handle,
            words,
            frame,
        }))
    });
    match result {
        Ok(Ok(route)) => route,
        Ok(Err(why)) => {
            fault(why);
            None
        }
        Err(_) => {
            fault(Invalid::Unavailable);
            None
        }
    }
}

fn edit<R>(
    copy: &RouteCopy,
    callback: impl FnOnce(&mut TlsPayload) -> Result<R, Invalid>,
) -> Option<R> {
    let result = ROUTE.try_with(|cell| {
        let mut route = cell.try_borrow_mut().map_err(|_| Invalid::Busy)?;
        if route.words[0] != copy.words[0]
            || route.words[1] != copy.words[1]
            || route.words[2] != copy.words[2]
            || route.words[ARMED] != 1
            || route.words[BUSY] != 1
        {
            return Err(Invalid::MismatchedState);
        }
        callback(&mut route)
    });
    match result {
        Ok(Ok(value)) => Some(value),
        Ok(Err(why)) => {
            copy.handle.invalidate(why);
            fault(why);
            None
        }
        Err(_) => {
            copy.handle.invalidate(Invalid::Unavailable);
            fault(Invalid::Unavailable);
            None
        }
    }
}

fn release(copy: RouteCopy) {
    flush(&copy.handle);
    edit(&copy, |route| {
        route.words[BUSY] = 0;
        Ok(())
    });
}

fn identity(cells: &[u64], route: &RouteCopy) -> Result<(), Invalid> {
    check_active(cells)?;
    if cells[NAMESPACE] != route.words[0]
        || cells[1] != route.words[1]
        || cells[CONTEXT_INSTALL] != route.words[2]
        || cells[LIFECYCLE] != route.words[3]
        || cells[INVOCATION_DEPTH] != route.words[DEPTH]
        || route.words[EXPECTATION] > 13
    {
        return Err(Invalid::MismatchedState);
    }
    Ok(())
}

/// Diagnostic callback only. No TLS borrow or slab lock spans this callback.
pub(in super::super) fn with_route<R>(callback: impl FnOnce(&Handle) -> R) -> Option<R> {
    let route = acquire()?;
    flush(&route.handle);
    let valid = route.handle.with(|cells| identity(cells, &route)).is_some();
    let result = if valid {
        Some(callback(&route.handle))
    } else {
        None
    };
    release(route);
    result
}

/// Native P tap companion. The primitive executes once; only an exact armed
/// invocation with an idle AO header may receive a new direct token. AO-owned
/// tokens remain request-owned until finish_request, outside this companion.
pub(in super::super) fn observe_primitive(
    handle: &Handle,
    kind: Primitive,
    amount: u64,
    before: &[u64; COORDINATES],
    after: &[u64; COORDINATES],
    failure: Option<NativeFailure>,
    site: u64,
) {
    let Some(route) = acquire() else {
        handle.primitive(kind, amount, before, after, failure);
        return;
    };
    let direct = handle
        .with(|cells| {
            identity(cells, &route)?;
            if !Weak::ptr_eq(&handle.slab, &route.handle.slab) {
                return Err(Invalid::MismatchedState);
            }
            check_p_active(cells)?;
            if (cells[5] == 0) != (cells[12] == 0) {
                return Err(Invalid::RequestLink);
            }
            if failure.is_none() || cells[5] != 0 {
                return Ok(false);
            }
            if site == 0
                || route.words[DEPTH] == 0
                || route.frame[0] == 0
                || route.frame[11] != ACTIVE
                || route.frame[6] != 0
                || route.frame[7] != 0
                || route.frame[8] != 0
            {
                return Err(Invalid::CauseLink);
            }
            Ok(true)
        })
        .unwrap_or(false);
    let cause = handle.primitive_inner(kind, amount, before, after, failure, direct);
    // No slab lock or TLS busy scope survives into token transfer.
    release(route);
    if let Some(cause) = cause {
        let _ = link_cause(cause, 0, site);
    }
}

impl ContextGuard {
    pub(in super::super) fn install(handle: Handle) -> Self {
        let mut guard = Self {
            handle,
            namespace: 0,
            install: 0,
        };
        let prior = match ROUTE.try_with(|cell| {
            let route = cell.try_borrow().map_err(|_| Invalid::Busy)?;
            Ok::<_, Invalid>((route.handle.clone(), route.words[ARMED]))
        }) {
            Ok(Ok(prior)) => prior,
            Ok(Err(why)) => {
                guard.handle.invalidate(why);
                fault(why);
                return guard;
            }
            Err(_) => {
                guard.handle.invalidate(Invalid::Unavailable);
                return guard;
            }
        };
        if prior.0.is_some() || prior.1 != 0 {
            guard.handle.invalidate(Invalid::MismatchedState);
            if let Some(handle) = prior.0 {
                handle.invalidate(Invalid::MismatchedState);
            }
            return guard;
        }
        let Some((namespace, transaction, nonce, phase)) = guard.handle.with(|cells| {
            check_active(cells)?;
            if cells[CONTEXT_INSTALL] != 0
                || cells[CONTEXT_FOOTER] != 0
                || cells[INVOCATION_DEPTH] != 0
            {
                return Err(Invalid::MismatchedState);
            }
            let nonce = sequence(cells)?;
            cells[CONTEXT_INSTALL] = nonce;
            Ok((cells[NAMESPACE], cells[1], nonce, cells[LIFECYCLE]))
        }) else {
            return guard;
        };
        let installed = ROUTE.try_with(|cell| {
            let mut route = cell.try_borrow_mut().map_err(|_| Invalid::Busy)?;
            if route.handle.is_some() || route.words[ARMED] != 0 {
                return Err(Invalid::MismatchedState);
            }
            route.handle = Some(guard.handle.clone());
            route.words[0] = namespace;
            route.words[1] = transaction;
            route.words[2] = nonce;
            route.words[3] = phase;
            route.words[ARMED] = 1;
            Ok(())
        });
        match installed {
            Ok(Ok(())) => {
                guard.namespace = namespace;
                guard.install = nonce;
                flush(&guard.handle);
            }
            Ok(Err(why)) => {
                guard.handle.invalidate(why);
                fault(why);
            }
            Err(_) => guard.handle.invalidate(Invalid::Unavailable),
        }
        guard
    }

    pub(in super::super) fn begin_ea(&self, transaction: u64) -> bool {
        if self.install == 0 {
            self.handle.invalidate(Invalid::Unavailable);
            return false;
        }
        let Some(route) = acquire() else {
            self.handle.invalidate(Invalid::Unavailable);
            return false;
        };
        let valid = route.words[0] == self.namespace
            && route.words[2] == self.install
            && route.words[DEPTH] == 0
            && route.words[OPERATION] == 0
            && route.words[EXPECTATION] == 0
            && route.words[PENDING] == 0
            && route.words[CONSTRUCTOR] == 0;
        let result = valid && self.handle.begin_ea(transaction);
        if result {
            edit(&route, |tls| {
                tls.words[1] = transaction;
                tls.words[3] = EA_ACTIVE;
                Ok(())
            });
        } else if !valid {
            self.handle.invalidate(Invalid::MismatchedState);
        }
        // Identity changes intentionally during this transition.
        let reset = ROUTE.try_with(|cell| {
            let mut tls = cell.try_borrow_mut().map_err(|_| Invalid::Busy)?;
            if tls.words[0] != self.namespace || tls.words[2] != self.install {
                return Err(Invalid::MismatchedState);
            }
            tls.words[BUSY] = 0;
            Ok(())
        });
        if !matches!(reset, Ok(Ok(()))) {
            self.handle.invalidate(Invalid::Unavailable);
            return false;
        }
        flush(&self.handle);
        result
    }
}

impl Drop for ContextGuard {
    fn drop(&mut self) {
        if self.install == 0 {
            return;
        }
        flush(&self.handle);
        let state = ROUTE.try_with(|cell| {
            let route = cell.try_borrow().map_err(|_| Invalid::Busy)?;
            if route.words[0] != self.namespace
                || route.words[2] != self.install
                || route.words[ARMED] != 1
            {
                return Err(Invalid::MismatchedState);
            }
            Ok((
                route.words[DEPTH],
                route.words[BUSY],
                route.words[PENDING],
                route.words[CONSTRUCTOR],
                route.words[UNWIND],
                route.words[FOOTER],
            ))
        });
        let ready = matches!(state, Ok(Ok((0, 0, 0, 0, 0, 0)))) && !std::thread::panicking();
        if ready {
            self.handle.finish_ea(13, Some(self.install));
        } else {
            self.handle.invalidate(if std::thread::panicking() {
                Invalid::MismatchedState
            } else {
                Invalid::Unavailable
            });
        }
        let cleared = ROUTE.try_with(|cell| {
            let mut route = cell.try_borrow_mut().map_err(|_| Invalid::Busy)?;
            if route.words[0] != self.namespace || route.words[2] != self.install {
                return Err(Invalid::MismatchedState);
            }
            route.words[ARMED] = 0;
            route.words[FOOTER] = 1;
            route.handle = None;
            // No whole-table temporary, and no recycled invocation IDs.
            route.words.fill(0);
            for frame in &mut route.frames {
                frame.fill(0);
            }
            Ok(())
        });
        if !matches!(cleared, Ok(Ok(()))) {
            self.handle.invalidate(Invalid::Unavailable);
        }
    }
}

fn empty_call() -> CallGuard {
    CallGuard {
        namespace: 0,
        transaction: 0,
        invocation: 0,
        index: 0,
    }
}

fn enter(site: u64, continuation: u64, expectation: u64) -> CallGuard {
    let Some(route) = acquire() else {
        return empty_call();
    };
    let depth = route.words[DEPTH];
    let valid = site != 0
        && depth < 16
        && expectation <= 13
        && (depth == 0
            || (continuation != 0
                && route.frame[6] == 0
                && route.frame[7] == 0
                && route.frame[11] == ACTIVE))
        && (expectation == 0 || (depth == 0 && route.words[3] == EA_ACTIVE));
    if !valid {
        route.handle.invalidate(if depth >= 16 {
            Invalid::Capacity
        } else {
            Invalid::CauseLink
        });
        release(route);
        return empty_call();
    }
    let Some(invocation) = route.handle.with(|cells| {
        identity(cells, &route)?;
        if expectation != 0 && cells[FT_COMPLETED] & (1 << expectation) != 0 {
            return Err(Invalid::MismatchedState);
        }
        let invocation = sequence(cells)?;
        cells[INVOCATION_DEPTH] = depth + 1;
        if depth == 0 {
            cells[FT_OPERATION] = if cells[LIFECYCLE] == EA_ACTIVE {
                invocation
            } else {
                0
            };
            cells[FT_EXPECTATION] = expectation;
        }
        Ok(invocation)
    }) else {
        release(route);
        return empty_call();
    };
    let parent = route.frame[0];
    let enclosing = if depth == 0 && route.words[3] == EA_ACTIVE {
        invocation
    } else {
        route.words[OPERATION]
    };
    let inherited = if depth == 0 {
        expectation
    } else {
        route.frame[3]
    };
    let committed = edit(&route, |tls| {
        if tls.words[DEPTH] != depth {
            return Err(Invalid::CauseLink);
        }
        if depth != 0 {
            let frame = &mut tls.frames[depth as usize - 1];
            if frame[0] != parent || frame[6] != 0 || frame[11] != ACTIVE {
                return Err(Invalid::CauseLink);
            }
            frame[6] = invocation;
            frame[7] = continuation;
            frame[11] = CHILD_PENDING;
        }
        let frame = &mut tls.frames[depth as usize];
        frame.fill(0);
        frame[0] = invocation;
        frame[1] = parent;
        frame[2] = site;
        frame[3] = inherited;
        frame[4] = if depth == 0 { 0 } else { route.frame[4] };
        frame[5] = if depth == 0 { 0 } else { route.frame[5] };
        frame[11] = ACTIVE;
        frame[14] = enclosing;
        tls.words[DEPTH] = depth + 1;
        tls.words[OPERATION] = enclosing;
        tls.words[EXPECTATION] = inherited;
        Ok(())
    })
    .is_some();
    let guard = if committed {
        CallGuard {
            namespace: route.words[0],
            transaction: route.words[1],
            invocation,
            index: depth,
        }
    } else {
        empty_call()
    };
    release(route);
    guard
}

pub(in super::super) fn operation(expectation: u64, site: u64) -> CallGuard {
    enter(site, 0, expectation)
}

fn exact_frame(route: &RouteCopy, guard: &CallGuard) -> Result<(), Invalid> {
    if guard.namespace == 0
        || guard.namespace != route.words[0]
        || guard.transaction != route.words[1]
        || guard.index >= 16
        || route.words[DEPTH] != guard.index + 1
        || route.frame[0] != guard.invocation
        || guard.invocation == 0
        || route.frame[3] > 13
    {
        return Err(Invalid::CauseLink);
    }
    Ok(())
}

fn frame_cause(route: &RouteCopy) -> Option<Cause> {
    (route.frame[8] != 0).then_some(Cause {
        namespace: route.words[0],
        transaction: route.words[1],
        epoch: route.frame[10],
        sequence: route.frame[9],
        row: route.frame[8],
    })
}

fn valid_info(info: ErrorInfo) -> Result<(), Invalid> {
    if info.failure.code == 0
        || info.presence & !15 != 0
        || (info.presence & LIMIT == 0 && info.failure.limit != 0)
        || (info.presence & AMOUNT == 0 && info.failure.amount != 0)
        || (info.presence & PRIOR == 0 && info.prior != 0)
        || (info.presence & LANE == 0 && info.lane != 0)
        || (info.presence & LANE != 0 && info.lane > 1)
    {
        return Err(Invalid::Shape);
    }
    Ok(())
}

fn result_matches(cells: &[u64], row: usize, info: ErrorInfo, mapped: bool) -> Result<(), Invalid> {
    valid_info(info)?;
    let p = cells[LIFECYCLE] == P_ACTIVE;
    if !mapped
        && (cells[row + 6] != info.failure.code
            || ((p || (3..=8).contains(&info.failure.code))
                && cells[row + 7] != info.failure.resource))
    {
        return Err(Invalid::CauseLink);
    }
    if ((!p || cells[row + 88] != 0) && info.presence & !cells[row + 88] != 0)
        || (info.presence & LIMIT != 0 && cells[row + 8] != info.failure.limit)
        || (info.presence & AMOUNT != 0 && cells[row + 9] != info.failure.amount)
        || (info.presence & PRIOR != 0 && cells[row + 95] != info.prior)
        || (info.presence & LANE != 0 && cells[row + 94] != info.lane)
        || (!mapped && info.detail != 0 && cells[row + 93] != info.detail)
    {
        return Err(Invalid::CauseLink);
    }
    Ok(())
}

fn pop_top(tls: &mut TlsPayload, index: usize) {
    tls.frames[index].fill(0);
    tls.words[DEPTH] = index as u64;
    if index == 0 {
        tls.words[OPERATION] = 0;
        tls.words[EXPECTATION] = 0;
        tls.words[BUDGET] = 0;
        tls.words[BUDGET_GENERATION] = 0;
    }
}

impl CallGuard {
    pub(in super::super) fn begin(site: u64) -> Self {
        enter(site, site, 0)
    }
    pub(in super::super) fn context(&self) -> u64 {
        self.invocation
    }

    fn finish_inner(
        mut self,
        failed: bool,
        classified: Option<ErrorInfo>,
        mapped: bool,
    ) -> Option<Cause> {
        if self.namespace == 0 {
            return None;
        }
        let Some(route) = acquire() else {
            fault(Invalid::Unavailable);
            self.namespace = 0;
            return None;
        };
        let cause = frame_cause(&route);
        let valid = exact_frame(&route, &self).is_ok()
            && route.frame[11] == ACTIVE
            && route.frame[6] == 0
            && route.frame[7] == 0
            && (failed == cause.is_some())
            && (!mapped || route.words[3] == P_ACTIVE);
        if !valid {
            route.handle.invalidate(Invalid::CauseLink);
            self.namespace = 0;
            release(route);
            return None;
        }
        let root = self.index == 0;
        let expectation = route.frame[3];
        if root && expectation != 0 && (failed || FT_ERROR_MASK & (1 << expectation) != 0) {
            route.handle.invalidate(Invalid::CauseLink);
            self.namespace = 0;
            release(route);
            return None;
        }
        let event = route.handle.with(|cells| {
            identity(cells, &route)?;
            if let Some(cause) = cause {
                let row = cause_base(cells, cause)?;
                if cells[row + 5] != self.invocation || !(1..=2).contains(&cells[row + 4]) {
                    return Err(Invalid::CauseLink);
                }
                if let Some(info) = classified {
                    result_matches(cells, row, info, mapped)?;
                }
            }
            let event = sequence(cells)?;
            if root {
                cells[INVOCATION_DEPTH] = 0;
                cells[FT_OPERATION] = 0;
                cells[FT_EXPECTATION] = 0;
                if expectation != 0 {
                    cells[FT_COMPLETED] |= 1 << expectation;
                    cells[FT_SUCCEEDED] |= 1 << expectation;
                }
            }
            Ok(event)
        });
        if let Some(event) = event {
            edit(&route, |tls| {
                if tls.frames[self.index as usize][0] != self.invocation {
                    return Err(Invalid::CauseLink);
                }
                if root {
                    pop_top(tls, 0);
                } else {
                    tls.frames[self.index as usize][11] =
                        if failed { RETURNED_ERR } else { RETURNED_OK };
                    tls.frames[self.index as usize][13] = event;
                }
                Ok(())
            });
        }
        self.namespace = 0;
        release(route);
        event.and(cause)
    }

    pub(in super::super) fn finish(self, failed: bool) -> Option<Cause> {
        if self.namespace == 0 || self.index == 0 {
            return self.finish_inner(failed, None, false);
        }
        let token = (
            self.namespace,
            self.transaction,
            self.invocation,
            self.index,
        );
        let site = if let Some(route) = acquire() {
            let site = if exact_frame(&route, &self).is_ok() {
                Some(route.frame[2])
            } else {
                route.handle.invalidate(Invalid::CauseLink);
                None
            };
            release(route);
            site
        } else {
            None
        };
        self.finish_inner(failed, None, false);
        site.and_then(|site| consume(token.0, token.1, token.2, token.3, site, site, failed))
    }
}

fn consume(
    namespace: u64,
    transaction: u64,
    invocation: u64,
    index: u64,
    site: u64,
    continuation: u64,
    failed: bool,
) -> Option<Cause> {
    if namespace == 0 || index == 0 {
        return None;
    }
    let route = acquire()?;
    let valid = route.words[0] == namespace
        && route.words[1] == transaction
        && index < 16
        && route.words[DEPTH] == index + 1
        && route.frame[0] == invocation
        && route.frame[2] == site
        && route.frame[13] != 0
        && route.frame[11] == if failed { RETURNED_ERR } else { RETURNED_OK };
    let parent = if valid {
        edit(&route, |tls| {
            let parent = &tls.frames[index as usize - 1];
            if parent[0] != route.frame[1]
                || parent[6] != invocation
                || parent[7] != continuation
                || parent[11] != CHILD_PENDING
                || parent[3] != route.frame[3]
                || parent[14] != route.frame[14]
                || (parent[4] != 0 && route.frame[4] != 0 && parent[4] != route.frame[4])
                || (parent[5] != 0 && route.frame[5] != 0 && parent[5] != route.frame[5])
                || (failed && parent[8] != 0)
            {
                return Err(Invalid::CauseLink);
            }
            Ok((parent[0], parent[5]))
        })
    } else {
        route.handle.invalidate(Invalid::CauseLink);
        None
    };
    let Some((parent_id, parent_budget)) = parent else {
        release(route);
        return None;
    };
    let cause = frame_cause(&route);
    let committed = route.handle.with(|cells| {
        identity(cells, &route)?;
        if failed != cause.is_some() {
            return Err(Invalid::CauseLink);
        }
        if let Some(cause) = cause {
            let row = cause_base(cells, cause)?;
            if cells[row + 5] != invocation || !(1..=2).contains(&cells[row + 4]) {
                return Err(Invalid::CauseLink);
            }
            cells[row + 4] = 2;
            cells[row + 5] = parent_id;
        }
        let generation = if parent_budget == 0 {
            0
        } else {
            let b = epoch_base(cells, Epoch(parent_budget, namespace))?;
            cells[b + 194]
        };
        cells[INVOCATION_DEPTH] = index;
        Ok(generation)
    });
    if let Some(generation) = committed {
        edit(&route, |tls| {
            let parent = &mut tls.frames[index as usize - 1];
            if parent[0] != parent_id || parent[6] != invocation || parent[7] != continuation {
                return Err(Invalid::CauseLink);
            }
            parent[6] = 0;
            parent[7] = 0;
            parent[11] = ACTIVE;
            if let Some(cause) = cause {
                parent[8] = cause.row;
                parent[9] = cause.sequence;
                parent[10] = cause.epoch;
                parent[12] = route.frame[12];
            }
            pop_top(tls, index as usize);
            tls.words[BUDGET] = parent_budget;
            tls.words[BUDGET_GENERATION] = generation;
            Ok(())
        });
    }
    release(route);
    committed.and(cause)
}

fn invoke<T, E>(
    site: u64,
    continuation: u64,
    native: impl FnOnce() -> Result<T, E>,
    classify: impl FnOnce(&E) -> ErrorInfo,
    mapped: bool,
) -> Result<T, E> {
    let guard = enter(site, continuation, 0);
    let token = (
        guard.namespace,
        guard.transaction,
        guard.invocation,
        guard.index,
    );
    // Native work and classification run outside TLS borrows and slab locks.
    let result = native();
    let failed = result.is_err();
    let info = result.as_ref().err().map(classify);
    guard.finish_inner(failed, info, mapped);
    consume(
        token.0,
        token.1,
        token.2,
        token.3,
        site,
        continuation,
        failed,
    );
    result
}

pub(in super::super) fn call<T, E>(
    site: u64,
    continuation: u64,
    native: impl FnOnce() -> Result<T, E>,
    classify: impl FnOnce(&E) -> ErrorInfo,
) -> Result<T, E> {
    invoke(site, continuation, native, classify, false)
}

/// Explicit P-only conversion edge. Its classified Err still needs an exact
/// incoming cause; it never normalizes an unknown P error into an EA code.
pub(in super::super) fn call_mapped<T, E>(
    site: u64,
    continuation: u64,
    native: impl FnOnce() -> Result<T, E>,
    classify: impl FnOnce(&E) -> ErrorInfo,
) -> Result<T, E> {
    invoke(site, continuation, native, classify, true)
}

/// The native lossy mapping erases all typed operands. Retain the exact child
/// cause without assigning a made-up native classification to the mapped Err.
pub(in super::super) fn call_mapped_erased<T, E>(
    site: u64,
    continuation: u64,
    native: impl FnOnce() -> Result<T, E>,
) -> Result<T, E> {
    let guard = enter(site, continuation, 0);
    let token = (
        guard.namespace,
        guard.transaction,
        guard.invocation,
        guard.index,
    );
    let result = native();
    let failed = result.is_err();
    guard.finish_inner(failed, None, true);
    consume(
        token.0,
        token.1,
        token.2,
        token.3,
        site,
        continuation,
        failed,
    );
    result
}

/// Only the actual observer-precedence Err branch supplies this token. An
/// unrelated pending local origin is preserved and makes the report invalid.
pub(in super::super) fn attach_selected_observer(cause: Cause, site: u64) -> Option<Cause> {
    let route = acquire()?;
    let result = route.handle.with(|cells| {
        identity(cells, &route)?;
        check_p_active(cells)?;
        if site == 0
            || route.words[DEPTH] == 0
            || route.frame[11] != ACTIVE
            || route.frame[6] != 0
            || route.frame[7] != 0
        {
            return Err(Invalid::CauseLink);
        }
        let row = cause_base(cells, cause)?;
        if !(1..=2).contains(&cells[row + 4]) || !(1..=4).contains(&cells[row + 13]) {
            return Err(Invalid::CauseLink);
        }
        match frame_cause(&route) {
            Some(pending) if pending == cause && cells[row + 5] == route.frame[0] => {
                Ok(cells[row + 91])
            }
            Some(_) => Err(Invalid::CauseLink),
            None => {
                // A callback-owned cause is selectable only after finish_request
                // has retired its exact request. Initial context is immutable;
                // never accept an unrelated current context or an active request.
                if cells[5] != 0
                    || cells[11..16].iter().any(|value| *value != 0)
                    || cells[90] != 0
                    || cells[91] != 0
                    || (cells[row + 5] != 0
                        && cells[row + 5] != P_PREPARE
                        && cells[row + 5] != cells[row + 14])
                {
                    return Err(Invalid::CauseLink);
                }
                cells[row + 4] = 2;
                cells[row + 5] = route.frame[0];
                if cells[row + 91] == 0 {
                    cells[row + 89] = route.frame[14];
                    cells[row + 90] = route.frame[3];
                    cells[row + 91] = site;
                    cells[row + 92] = route.frame[1];
                }
                Ok(cells[row + 91])
            }
        }
    });
    if let Some(origin_site) = result {
        edit(&route, |tls| {
            let frame = &mut tls.frames[route.words[DEPTH] as usize - 1];
            if frame[0] != route.frame[0] {
                return Err(Invalid::CauseLink);
            }
            if frame[8] == 0 {
                frame[8] = cause.row;
                frame[9] = cause.sequence;
                frame[10] = cause.epoch;
                frame[12] = origin_site;
            }
            Ok(())
        });
    }
    release(route);
    result.map(|_| cause)
}

pub(in super::super) fn link_cause(
    cause: Cause,
    from_context: u64,
    origin_site: u64,
) -> Option<Cause> {
    let route = acquire()?;
    let result = route.handle.with(|cells| {
        identity(cells, &route)?;
        if route.words[DEPTH] == 0
            || route.frame[11] != ACTIVE
            || route.frame[6] != 0
            || route.frame[8] != 0
            || origin_site == 0
        {
            return Err(Invalid::CauseLink);
        }
        let row = cause_base(cells, cause)?;
        if !(1..=2).contains(&cells[row + 4]) || cells[row + 5] != from_context {
            return Err(Invalid::CauseLink);
        }
        cells[row + 4] = 2;
        cells[row + 5] = route.frame[0];
        if cells[row + 91] == 0 {
            cells[row + 89] = route.frame[14];
            cells[row + 90] = route.frame[3];
            cells[row + 91] = origin_site;
            cells[row + 92] = route.frame[1];
        }
        Ok(cells[row + 91])
    });
    if let Some(site) = result {
        edit(&route, |tls| {
            let frame = &mut tls.frames[route.words[DEPTH] as usize - 1];
            if frame[0] != route.frame[0] || frame[8] != 0 {
                return Err(Invalid::CauseLink);
            }
            frame[8] = cause.row;
            frame[9] = cause.sequence;
            frame[10] = cause.epoch;
            frame[12] = site;
            Ok(())
        });
    }
    release(route);
    result.map(|_| cause)
}

pub(in super::super) fn origin(
    site: u64,
    kind: OriginKind,
    info: ErrorInfo,
    existing: Option<Cause>,
) -> Option<Cause> {
    let route = acquire()?;
    let result = route.handle.with(|cells| {
        identity(cells, &route)?;
        valid_info(info)?;
        let ea = kind as u64 >= 80;
        if ea != (cells[LIFECYCLE] == EA_ACTIVE)
            || site == 0
            || route.words[DEPTH] == 0
            || route.frame[11] != ACTIVE
            || route.frame[6] != 0
            || route.frame[8] != 0
            || (ea && !(1..=9).contains(&info.failure.code))
        {
            return Err(Invalid::CauseLink);
        }
        let cause = if let Some(cause) = existing {
            let row = cause_base(cells, cause)?;
            if cells[row + 4] != 1
                || cells[row + 5] != 0
                || cells[row + 91] != 0
                || cells[row + 6] != info.failure.code
                || cells[row + 7] != info.failure.resource
                || cells[row + 8] != info.failure.limit
                || cells[row + 9] != info.failure.amount
            {
                return Err(Invalid::CauseLink);
            }
            cause
        } else {
            if cells[10] >= CAUSE_CAPACITY as u64 {
                return Err(Invalid::Capacity);
            }
            let sequence = sequence(cells)?;
            let row_id = cells[10] + 1;
            let row = CAUSES + (row_id as usize - 1) * 96;
            cells[row] = row_id;
            cells[row + 1] = cells[1];
            cells[row + 3] = sequence;
            cells[row + 4] = 1;
            cells[row + 6] = info.failure.code;
            cells[row + 7] = info.failure.resource;
            cells[row + 8] = info.failure.limit;
            cells[row + 9] = info.failure.amount;
            cells[10] = row_id;
            Cause {
                namespace: cells[NAMESPACE],
                transaction: cells[1],
                epoch: 0,
                sequence,
                row: row_id,
            }
        };
        let row = cause_base(cells, cause)?;
        cells[row + 5] = route.frame[0];
        cells[row + 13] = kind as u64;
        cells[row + 14] = route.frame[0];
        cells[row + 15] = cause.sequence;
        cells[row + 88] = info.presence;
        cells[row + 89] = route.frame[14];
        cells[row + 90] = route.frame[3];
        cells[row + 91] = site;
        cells[row + 92] = route.frame[1];
        cells[row + 93] = info.detail;
        cells[row + 94] = info.lane;
        cells[row + 95] = info.prior;
        Ok(cause)
    });
    if let Some(cause) = result {
        edit(&route, |tls| {
            let frame = &mut tls.frames[route.words[DEPTH] as usize - 1];
            if frame[0] != route.frame[0] || frame[8] != 0 {
                return Err(Invalid::CauseLink);
            }
            frame[8] = cause.row;
            frame[9] = cause.sequence;
            frame[10] = cause.epoch;
            frame[12] = site;
            Ok(())
        });
    }
    release(route);
    result
}

impl CallGuard {
    /// Only the continuation after the unchanged assertion may call this.
    pub(in super::super) fn handle_expected(
        mut self,
        site: u64,
        expected: ErrorInfo,
        asserted: bool,
    ) -> Option<Cause> {
        if self.namespace == 0 {
            return None;
        }
        let Some(route) = acquire() else {
            fault(Invalid::Unavailable);
            self.namespace = 0;
            return None;
        };
        let cause = frame_cause(&route);
        let valid = asserted
            && site != 0
            && self.index == 0
            && exact_frame(&route, &self).is_ok()
            && route.frame[11] == ACTIVE
            && route.frame[6] == 0
            && route.frame[7] == 0
            && cause.is_some()
            && (route.words[3] == EA_ACTIVE || (route.words[3] == P_ACTIVE && route.frame[3] == 0));
        let result = if valid {
            route.handle.with(|cells| {
                identity(cells, &route)?;
                let cause = cause.ok_or(Invalid::CauseLink)?;
                let row = cause_base(cells, cause)?;
                result_matches(cells, row, expected, false)?;
                let expectation = route.frame[3];
                let expected_kind = match expectation {
                    0 => None,
                    4 if expected.failure.code == 4
                        && expected.presence & LIMIT != 0
                        && expected.failure.limit == 1 =>
                    {
                        Some(OriginKind::Budget as u64)
                    }
                    6 if expected.failure.code == 4
                        && expected.presence & LIMIT != 0
                        && expected.failure.limit == 0 =>
                    {
                        Some(OriginKind::Budget as u64)
                    }
                    9 if expected.failure.code == 9 && expected.detail == 3 => {
                        Some(OriginKind::Semantic as u64)
                    }
                    12 if expected.failure.code == 9 && expected.detail == 2 => {
                        Some(OriginKind::Semantic as u64)
                    }
                    _ => return Err(Invalid::CauseLink),
                };
                if cells[row + 91] != site
                    || route.frame[12] != site
                    || cells[row + 5] != self.invocation
                    || !(1..=2).contains(&cells[row + 4])
                    || cells[row + 89] != route.frame[14]
                    || cells[row + 90] != expectation
                    || expected_kind.is_some_and(|kind| cells[row + 13] != kind)
                    || (expectation != 0 && cells[FT_COMPLETED] & (1 << expectation) != 0)
                {
                    return Err(Invalid::CauseLink);
                }
                let handled = plus(cells[9], 1)?;
                let epoch_handled = if cause.epoch == 0 {
                    None
                } else {
                    let b = epoch_base(cells, Epoch(cause.epoch, cause.namespace))?;
                    Some((b, plus(cells[b + 9], 1)?))
                };
                let event = sequence(cells)?;
                cells[row + 4] = 3;
                cells[9] = handled;
                if let Some((b, count)) = epoch_handled {
                    cells[b + 9] = count;
                }
                if cells[LIFECYCLE] == EA_ACTIVE {
                    cells[LAST_EXPECTED_EA_CAUSE] = cause.row;
                    cells[LAST_EXPECTED_EA_CONTEXT] = self.invocation;
                }
                cells[INVOCATION_DEPTH] = 0;
                cells[FT_OPERATION] = 0;
                cells[FT_EXPECTATION] = 0;
                if expectation != 0 {
                    cells[FT_COMPLETED] |= 1 << expectation;
                    cells[FT_EXPECTED_ERRORS] |= 1 << expectation;
                }
                Ok((cause, event))
            })
        } else {
            route.handle.invalidate(Invalid::CauseLink);
            None
        };
        if result.is_some() {
            edit(&route, |tls| {
                pop_top(tls, 0);
                Ok(())
            });
        }
        self.namespace = 0;
        release(route);
        result.map(|(cause, _)| cause)
    }
}

impl Drop for CallGuard {
    fn drop(&mut self) {
        if self.namespace == 0 {
            return;
        }
        fault(Invalid::CauseLink);
        let Some(route) = acquire() else {
            return;
        };
        route.handle.invalidate(Invalid::CauseLink);
        if exact_frame(&route, self).is_ok() {
            edit(&route, |tls| {
                tls.frames[self.index as usize][11] = UNWOUND;
                tls.words[UNWIND] = 1;
                Ok(())
            });
        }
        release(route);
    }
}

fn association(
    cells: &[u64],
    namespace: u64,
    transaction: u64,
    epoch: u64,
    generation: u64,
    kind: u64,
) -> Result<Association, Invalid> {
    if transaction != cells[1] || cells[LIFECYCLE] != EA_ACTIVE || epoch == 0 || generation == 0 {
        return Err(Invalid::MismatchedState);
    }
    let b = epoch_base(cells, Epoch(epoch, namespace))?;
    if cells[b + 191] != kind || cells[b + 194] != generation || cells[b + 195] == 0 {
        return Err(Invalid::MismatchedState);
    }
    Ok(Association {
        epoch: Epoch(epoch, namespace),
        generation,
        constructor: cells[b + 195],
    })
}

pub(in super::super) fn current_scope(key: u64) -> Option<Association> {
    let route = acquire()?;
    let valid = route.handle.with(|cells| identity(cells, &route)).is_some();
    let result = if valid {
        route.handle.ea_scope_lookup(key)
    } else {
        None
    };
    if let Some(token) = result {
        edit(&route, |tls| {
            if tls.words[DEPTH] != 0 {
                let frame = &mut tls.frames[tls.words[DEPTH] as usize - 1];
                if frame[4] != 0 && frame[4] != token.epoch.0 {
                    return Err(Invalid::MismatchedState);
                }
                frame[4] = token.epoch.0;
            }
            Ok(())
        });
    }
    release(route);
    result
}

pub(in super::super) fn current_budget() -> Option<Association> {
    let route = acquire()?;
    let result = if route.words[BUDGET] == 0 {
        None
    } else {
        route.handle.with(|cells| {
            identity(cells, &route)?;
            if route.words[DEPTH] == 0 || route.frame[5] != route.words[BUDGET] {
                return Err(Invalid::MismatchedState);
            }
            association(
                cells,
                route.words[0],
                route.words[1],
                route.words[BUDGET],
                route.words[BUDGET_GENERATION],
                2,
            )
        })
    };
    release(route);
    result
}

pub(in super::super) fn select_budget(token: Association) {
    let Some(route) = acquire() else {
        return;
    };
    let valid = route
        .handle
        .with(|cells| {
            identity(cells, &route)?;
            if route.words[DEPTH] == 0 || route.frame[11] != ACTIVE {
                return Err(Invalid::CauseLink);
            }
            let actual = association(
                cells,
                route.words[0],
                route.words[1],
                token.epoch.0,
                token.generation,
                2,
            )?;
            if actual != token {
                return Err(Invalid::MismatchedState);
            }
            let b = epoch_base(cells, token.epoch)?;
            if cells[b + 192] != 3 || cells[b + 5] != 1 || cells[b + 198] != 0 {
                return Err(Invalid::MismatchedState);
            }
            Ok(())
        })
        .is_some();
    if valid {
        edit(&route, |tls| {
            tls.frames[route.words[DEPTH] as usize - 1][5] = token.epoch.0;
            tls.words[BUDGET] = token.epoch.0;
            tls.words[BUDGET_GENERATION] = token.generation;
            Ok(())
        });
    }
    release(route);
}

pub(in super::super) fn clear_budget() {
    let Some(route) = acquire() else {
        return;
    };
    let valid = route.handle.with(|cells| identity(cells, &route)).is_some();
    if valid {
        edit(&route, |tls| {
            if tls.words[DEPTH] == 0 || tls.frames[tls.words[DEPTH] as usize - 1][6] != 0 {
                return Err(Invalid::CauseLink);
            }
            tls.frames[tls.words[DEPTH] as usize - 1][5] = 0;
            tls.words[BUDGET] = 0;
            tls.words[BUDGET_GENERATION] = 0;
            Ok(())
        });
    }
    release(route);
}

impl ConstructorGuard {
    pub(in super::super) fn new(site: u64) -> Self {
        let mut guard = Self {
            namespace: 0,
            transaction: 0,
            invocation: 0,
            index: 0,
            epoch: 0,
            generation: 0,
        };
        let Some(route) = acquire() else {
            return guard;
        };
        if site != 0
            && route.words[3] == EA_ACTIVE
            && route.words[DEPTH] != 0
            && route.frame[11] == ACTIVE
        {
            guard.namespace = route.words[0];
            guard.transaction = route.words[1];
            guard.invocation = route.frame[0];
            guard.index = route.words[DEPTH] - 1;
        } else {
            route.handle.invalidate(Invalid::MismatchedState);
        }
        release(route);
        guard
    }

    pub(in super::super) fn pending(
        &mut self,
        key: u64,
        site: u64,
        actual: &[u64; 17],
        limits: &[u64; 21],
    ) -> Option<Association> {
        if self.namespace == 0 {
            return None;
        }
        let route = acquire()?;
        let valid = self.epoch == 0
            && self.namespace == route.words[0]
            && self.transaction == route.words[1]
            && route.words[DEPTH] == self.index + 1
            && route.frame[0] == self.invocation;
        let token = if valid {
            route.handle.ea_scope_pending(key, site, actual, limits)
        } else {
            route.handle.invalidate(Invalid::MismatchedState);
            None
        };
        if let Some(token) = token {
            self.epoch = token.epoch.0;
            self.generation = token.generation;
            edit(&route, |tls| {
                tls.words[PENDING] = token.epoch.0;
                tls.words[CONSTRUCTOR] = token.constructor;
                tls.frames[self.index as usize][4] = token.epoch.0;
                Ok(())
            });
        }
        release(route);
        token
    }

    pub(in super::super) fn association(&self) -> Option<Association> {
        if self.namespace == 0 || self.epoch == 0 {
            return None;
        }
        with_route(|h| {
            h.with(|cells| {
                association(
                    cells,
                    self.namespace,
                    self.transaction,
                    self.epoch,
                    self.generation,
                    1,
                )
            })
        })
        .flatten()
    }

    pub(in super::super) fn moving(&self) {
        if let Some(token) = self.association() {
            with_route(|h| h.ea_scope_moving(token));
        }
    }

    pub(in super::super) fn publish(&self, key: u64) {
        let Some(token) = self.association() else {
            return;
        };
        with_route(|h| h.ea_scope_publish(token, key));
        let Some(route) = acquire() else {
            return;
        };
        let published = route
            .handle
            .with(|cells| {
                let b = epoch_base(cells, token.epoch)?;
                if cells[b + 192] != 3
                    || cells[b + 193] != key
                    || cells[PENDING_SCOPE_EPOCH] != 0
                    || cells[PENDING_SCOPE_INVOCATION] != 0
                {
                    return Err(Invalid::MismatchedState);
                }
                Ok(())
            })
            .is_some();
        if published {
            edit(&route, |tls| {
                tls.words[PENDING] = 0;
                tls.words[CONSTRUCTOR] = 0;
                Ok(())
            });
        }
        release(route);
    }

    pub(in super::super) fn finish(mut self, success: bool) {
        if self.namespace == 0 {
            return;
        }
        if let Some(token) = self.association() {
            with_route(|h| h.ea_constructor_finished(token, success));
            if !success {
                if let Some(route) = acquire() {
                    edit(&route, |tls| {
                        if tls.words[PENDING] == self.epoch {
                            tls.words[PENDING] = 0;
                            tls.words[CONSTRUCTOR] = 0;
                        }
                        Ok(())
                    });
                    release(route);
                }
            }
        } else if self.epoch == 0 && !success {
            if let Some(route) = acquire() {
                route.handle.with(|cells| {
                    identity(cells, &route)?;
                    if self.namespace != route.words[0]
                        || self.transaction != route.words[1]
                        || route.words[DEPTH] != self.index + 1
                        || route.frame[0] != self.invocation
                        || route.frame[11] != ACTIVE
                        || route.frame[6] != 0
                    {
                        return Err(Invalid::CauseLink);
                    }
                    let cause = frame_cause(&route).ok_or(Invalid::CauseLink)?;
                    let row = cause_base(cells, cause)?;
                    if cells[row + 13] != OriginKind::Policy as u64
                        || cells[row + 6] != 2
                        || cells[row + 5] != self.invocation
                        || cells[row + 2] != 0
                        || cells[row + 91] != route.frame[12]
                    {
                        return Err(Invalid::CauseLink);
                    }
                    Ok(())
                });
                release(route);
            } else {
                fault(Invalid::Unavailable);
            }
        } else {
            with_route(|h| h.invalidate(Invalid::MismatchedState));
        }
        self.namespace = 0;
    }
}

impl Drop for ConstructorGuard {
    fn drop(&mut self) {
        if self.namespace == 0 {
            return;
        }
        // Meter destruction must already have retired this exact association.
        if let Some(token) = self.association() {
            with_route(|h| h.ea_constructor_finished(token, false));
        }
        with_route(|h| h.invalidate(Invalid::MismatchedState));
        fault(Invalid::MismatchedState);
    }
}

impl BudgetMarker {
    pub(in super::super) fn empty() -> Self {
        Self {
            namespace: 0,
            transaction: 0,
            epoch: 0,
            generation: 0,
            final_site: 0,
            final_sequence: 0,
        }
    }

    pub(in super::super) fn open(
        site: u64,
        ordinal: u64,
        actual: &[u64; 30],
        limits: &[u64; 14],
    ) -> Self {
        let mut marker = Self::empty();
        let Some(route) = acquire() else {
            return marker;
        };
        if let Some(token) = route.handle.ea_budget_open(site, ordinal, actual, limits) {
            marker.namespace = route.words[0];
            marker.transaction = route.words[1];
            marker.epoch = token.epoch.0;
            marker.generation = token.generation;
        }
        release(route);
        marker
    }

    pub(in super::super) fn association(&self) -> Option<Association> {
        if self.namespace == 0 {
            return None;
        }
        with_route(|h| {
            h.with(|cells| {
                association(
                    cells,
                    self.namespace,
                    self.transaction,
                    self.epoch,
                    self.generation,
                    2,
                )
            })
        })
        .flatten()
    }

    pub(in super::super) fn token(&self) -> Option<Association> {
        self.association()
    }
    pub(in super::super) fn select(&self) {
        if let Some(token) = self.association() {
            select_budget(token);
        }
    }

    pub(in super::super) fn finalize(&mut self, actual: &[u64; 30], site: u64) {
        let Some(token) = self.association() else {
            return;
        };
        if self.final_sequence != 0 {
            with_route(|h| h.invalidate(Invalid::MismatchedState));
            return;
        }
        if let Some(sequence) = with_route(|h| h.ea_budget_final(token, actual, site)).flatten() {
            self.final_site = site;
            self.final_sequence = sequence;
        }
    }

    pub(in super::super) fn final_snapshot(&mut self, actual: &[u64; 30], site: u64) {
        self.finalize(actual, site);
    }
}

impl Drop for BudgetMarker {
    fn drop(&mut self) {
        if self.namespace == 0 {
            return;
        }
        if let Some(token) = self.association() {
            with_route(|h| h.ea_budget_retire(token, self.final_site, self.final_sequence));
        } else {
            fault(Invalid::Unavailable);
        }
    }
}

impl ContextGuard {
    pub(in super::super) fn prepare_return(&self) -> Option<PReturnPermit> {
        if self.install == 0 {
            self.handle.invalidate(Invalid::Unavailable);
            return None;
        }
        mint_return(Some((self.namespace, self.install)))
    }

    /// A finite control may retire routing after its explicit native assertions.
    /// This is not an original FT footer: the phase stays active and all FT masks and
    /// the context footer remain zero. The install nonce remains historical.
    pub(in super::super) fn finish_control(mut self) -> bool {
        if self.install == 0 {
            return false;
        }
        let valid = if let Some(route) = acquire() {
            let ready = route.words[0] == self.namespace
                && route.words[2] == self.install
                && matches!(route.words[3], P_ACTIVE | EA_ACTIVE)
                && route.words[DEPTH] == 0
                && route.words[OPERATION] == 0
                && route.words[EXPECTATION] == 0
                && route.words[PENDING] == 0
                && route.words[CONSTRUCTOR] == 0
                && route.words[UNWIND] == 0
                && route.words[FOOTER] == 0
                && !std::thread::panicking();
            let valid = ready
                && route
                    .handle
                    .with(|cells| {
                        identity(cells, &route)?;
                        self.handle.clean_transition()?;
                        check_quiescent(cells, cells[1])?;
                        if cells[FT_COMPLETED] != 0
                            || cells[FT_SUCCEEDED] != 0
                            || cells[FT_EXPECTED_ERRORS] != 0
                        {
                            return Err(Invalid::MismatchedState);
                        }
                        Ok(())
                    })
                    .is_some();
            if !ready {
                self.handle.invalidate(Invalid::MismatchedState);
            }
            release(route);
            valid
        } else {
            self.handle.invalidate(Invalid::Unavailable);
            false
        };
        let cleared = self.clear_route();
        self.install = 0;
        valid && cleared && self.handle.emergency.invalid.load(Ordering::Relaxed) == 0
    }

    fn clear_route(&self) -> bool {
        let cleared = ROUTE.try_with(|cell| {
            let mut route = cell.try_borrow_mut().map_err(|_| Invalid::Busy)?;
            if route.words[0] != self.namespace
                || route.words[2] != self.install
                || route.words[ARMED] != 1
            {
                return Err(Invalid::MismatchedState);
            }
            route.handle = None;
            route.words.fill(0);
            for frame in &mut route.frames {
                frame.fill(0);
            }
            Ok(())
        });
        if matches!(cleared, Ok(Ok(()))) {
            true
        } else {
            self.handle.invalidate(Invalid::Unavailable);
            false
        }
    }
}

/// Mint only at the actual private prepare entry, after source opening. A
/// second permit is rejected because the first owns the root invocation slot.
pub(in super::super) fn prepare_return() -> Option<PReturnPermit> {
    mint_return(None)
}

fn mint_return(owner: Option<(u64, u64)>) -> Option<PReturnPermit> {
    let route = acquire()?;
    let valid = route
        .handle
        .with(|cells| {
            identity(cells, &route)?;
            check_p_active(cells)?;
            if route.words[DEPTH] != 0
                || route.words[OPERATION] != 0
                || route.words[EXPECTATION] != 0
                || route.words[PENDING] != 0
                || route.words[CONSTRUCTOR] != 0
                || route.words[UNWIND] != 0
                || owner.is_some_and(|(namespace, nonce)| {
                    namespace != route.words[0] || nonce != route.words[2]
                })
            {
                return Err(Invalid::CauseLink);
            }
            Ok(())
        })
        .is_some();
    let handle = route.handle.clone();
    let namespace = route.words[0];
    let transaction = route.words[1];
    let install = route.words[2];
    release(route);
    if !valid {
        return None;
    }
    let mut guard = enter(P_PREPARE, 0, 0);
    if guard.namespace != namespace
        || guard.transaction != transaction
        || guard.index != 0
        || guard.invocation == 0
    {
        return None;
    }
    let invocation = guard.invocation;
    guard.namespace = 0;
    Some(PReturnPermit {
        handle,
        namespace,
        transaction,
        install,
        invocation,
        index: 0,
    })
}

impl PReturnPermit {
    // Root ownership is independent of child completion. Only the linear permit
    // for this installed P invocation may recover an unavailable-origin return.
    // A failed diagnostic child may leave CHILD_PENDING and a non-root depth;
    // it cannot change this root's namespace, transaction, install or invocation.
    fn current_root(&self, tls: &TlsPayload) -> Result<(), Invalid> {
        if self.invocation == 0
            || self.index != 0
            || tls.words[0] != self.namespace
            || tls.words[1] != self.transaction
            || tls.words[2] != self.install
            || tls.words[3] != P_ACTIVE
            || tls.words[ARMED] != 1
            || !(1..=16).contains(&tls.words[DEPTH])
            || tls.words[OPERATION] != 0
            || tls.words[EXPECTATION] != 0
            || tls.frames[0][0] != self.invocation
            || tls.frames[0][1] != 0
            || tls.frames[0][2] != P_PREPARE
            || tls.frames[0][3] != 0
            || tls.frames[0][14] != 0
            || !matches!(tls.frames[0][11], ACTIVE | CHILD_PENDING)
            || !tls.handle.as_ref().is_some_and(|h| {
                Weak::ptr_eq(&h.slab, &self.handle.slab)
                    && Arc::ptr_eq(&h.emergency, &self.handle.emergency)
            })
        {
            return Err(Invalid::CauseLink);
        }
        Ok(())
    }

    fn exact(&self, route: &RouteCopy) -> Result<(), Invalid> {
        if self.invocation == 0
            || self.index != 0
            || route.words[0] != self.namespace
            || route.words[1] != self.transaction
            || route.words[2] != self.install
            || route.words[3] != P_ACTIVE
            || route.words[DEPTH] != 1
            || route.frame[0] != self.invocation
            || route.frame[2] != P_PREPARE
            || route.frame[11] != ACTIVE
            || route.frame[6] != 0
            || route.frame[7] != 0
        {
            return Err(Invalid::CauseLink);
        }
        Ok(())
    }

    pub(in super::super) fn context(&self) -> u64 {
        self.invocation
    }

    /// Only this permit's exact pending return token, never an ambient cause.
    pub(in super::super) fn cause(&self) -> Option<Cause> {
        let route = acquire()?;
        let result = route
            .handle
            .with(|cells| {
                self.exact(&route)?;
                identity(cells, &route)?;
                check_p_active(cells)?;
                let Some(cause) = frame_cause(&route) else {
                    return Ok(None);
                };
                let row = cause_base(cells, cause)?;
                if cells[row + 5] != self.invocation || !(1..=2).contains(&cells[row + 4]) {
                    return Err(Invalid::CauseLink);
                }
                Ok(Some(cause))
            })
            .flatten();
        release(route);
        result
    }

    /// Blocked or success is resolved here before the native prepare return.
    /// Only the later original FT assertions may set P's terminal disposition.
    pub(in super::super) fn finish_expected(mut self) {
        let Some(route) = acquire() else {
            self.handle.invalidate(Invalid::Unavailable);
            self.invocation = 0;
            return;
        };
        let finished = route
            .handle
            .with(|cells| {
                self.exact(&route)?;
                identity(cells, &route)?;
                check_p_active(cells)?;
                if frame_cause(&route).is_some() {
                    return Err(Invalid::CauseLink);
                }
                sequence(cells)?;
                cells[INVOCATION_DEPTH] = 0;
                Ok(())
            })
            .is_some();
        if finished {
            edit(&route, |tls| {
                pop_top(tls, 0);
                Ok(())
            });
        }
        self.invocation = 0;
        release(route);
    }

    /// Called exactly at the actual outer Err before returning it unchanged.
    /// The explicit AO token may already have context 0x5001. A token belonging
    /// to this barrier uses context(). No source row is selected by a scan.
    pub(in super::super) fn unexpected(
        mut self,
        stage: u64,
        error: u64,
        cause: Option<Cause>,
        context: u64,
    ) {
        if self.invocation == 0 {
            self.handle.invalidate(Invalid::CauseLink);
            return;
        }
        // Copy no native owner and hold no TLS borrow while accessing the slab.
        let current = ROUTE.try_with(|cell| {
            let tls = cell.try_borrow().map_err(|_| Invalid::Busy)?;
            if tls.words[BUSY] != 0 {
                return Err(Invalid::Busy);
            }
            self.current_root(&tls)?;
            Ok(tls.words[DEPTH] == 1
                && tls.frames[0][11] == ACTIVE
                && tls.frames[0][6] == 0
                && tls.frames[0][7] == 0)
        });
        let complete_root = match current {
            Ok(Ok(complete)) => complete,
            _ => {
                self.handle.invalidate(Invalid::CauseLink);
                self.invocation = 0;
                return;
            }
        };
        let slab = self.handle.slab.upgrade();
        let mut retired = false;
        match slab.as_ref() {
            None => {
                self.unknown_outer(stage, error, Invalid::Unavailable);
                retired = true;
            }
            Some(slab) => match slab.try_lock() {
                Err(_) => {
                    self.unknown_outer(stage, error, Invalid::Busy);
                    retired = true;
                }
                Ok(mut cells) => {
                    let identity = if cells.len() != SLAB_CELLS {
                        Err(Invalid::Shape)
                    } else {
                        check_p_active(&cells).and_then(|()| {
                            if cells[NAMESPACE] != self.namespace
                                || cells[1] != self.transaction
                                || cells[CONTEXT_INSTALL] != self.install
                                || cells[FT_OPERATION] != 0
                                || cells[FT_EXPECTATION] != 0
                            {
                                return Err(Invalid::CauseLink);
                            }
                            Ok(())
                        })
                    };
                    if let Err(why) = identity {
                        self.handle.invalidate(why);
                    } else {
                        let committed = cause
                            .filter(|_| complete_root && cells[INVOCATION_DEPTH] == 1)
                            .and_then(|cause| {
                                let row = cause_base(&cells, cause).ok()?;
                                if !(1..=2).contains(&cells[row + 4])
                                    || cells[row + 5] != context
                                    || (context != self.invocation && context != P_PREPARE)
                                    || cells[row + 10] > MAX_LOCAL as u64
                                {
                                    return None;
                                }
                                let count = cells[row + 10] as usize;
                                self.handle.emergency.compiler.publish(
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
                                        error,
                                        cells[row + 13],
                                        cells[row + 14],
                                        cells[row + 15],
                                    ],
                                    &cells[row + 16..row + 16 + count],
                                    &cells[row + 51..row + 51 + count],
                                );
                                cells[row + 4] = 4;
                                cells[row + 11] = stage;
                                cells[row + 12] = error;
                                Some(())
                            })
                            .is_some();
                        if !committed {
                            self.unknown_outer(stage, error, Invalid::CauseLink);
                        }
                        cells[INVOCATION_DEPTH] = 0;
                        retired = true;
                    }
                }
            },
        }
        // Source lock has ended before TLS cleanup. The native outer Err has
        // already returned through every child; retire the bounded diagnostic
        // frames without claiming those children completed or finding an origin.
        if retired {
            if let Some(route) = acquire() {
                edit(&route, |tls| {
                    self.current_root(tls)?;
                    for frame in &mut tls.frames {
                        frame.fill(0);
                    }
                    pop_top(tls, 0);
                    Ok(())
                });
                release(route);
            } else {
                self.handle.invalidate(Invalid::Unavailable);
            }
        }
        self.invocation = 0;
    }

    fn unknown_outer(&self, stage: u64, error: u64, why: Invalid) {
        self.handle.emergency.compiler.publish(
            &[self.transaction, 0, 0, 0, 0, 0, 0, 0, stage, error],
            &[],
            &[],
        );
        self.handle.invalidate(why);
        self.handle.invalidate(Invalid::CauseLink);
    }
}

impl Drop for PReturnPermit {
    fn drop(&mut self) {
        if self.invocation == 0 {
            return;
        }
        self.handle.invalidate(Invalid::CauseLink);
        fault(Invalid::CauseLink);
        if let Some(route) = acquire() {
            if self.exact(&route).is_ok() {
                edit(&route, |tls| {
                    tls.frames[0][11] = UNWOUND;
                    tls.words[UNWIND] = 1;
                    Ok(())
                });
            }
            release(route);
        }
    }
}

#[cfg(test)]
#[path = "ea_context_tests.rs"]
mod tests;
