//! Opaque test-only front-end bridge, physically under CM, declared under H.
use super::super::CallableMaterializationError as CmError;
use super::neutral_diagnostic::{self as nd, ea_context as context};
use crate::compiler::source_entry_transport::TransportError;
use nd::front_windows;

#[derive(Clone, Copy)]
#[repr(u64)]
pub(crate) enum Site {
    Transport = 0x6001,
    TransportCharge,
    TransportVisit,
    TransportLookup,
    TransportStore,
    TransportAddOverflow,
    TransportLimit,
    TransportObserver,
    TransportObserverReturn,
    TransportLookupOverflow,
    TransportStoreOverflow,
    PathOwner,
    PathCharge,
    PathAddOverflow,
    PathLimit,
    PathMaterialize,
    PathCopy,
    PathBoxed,
    PathChild,
    PathOrdinal,
    PathLengthOverflow,
    Occurrences,
    WorkOverflow,
    WorkLimit,
    OccurrenceOverflow,
    OccurrenceLimit,
    Cyclic,
    MissingNode,
    RetainedPath,
    ChildPath,
    TransportCaller,
    PathsCaller,
    OriginTransportCall,
    OriginTransportReturn,
    OriginPathsCall,
    OriginPathsReturn,
    B12TransportCall,
    B12TransportReturn,
    TopologyTransportCall,
    TopologyTransportReturn,
    ProjectionTransportCall,
    ProjectionTransportReturn,
    PProjectionCall,
    PProjectionReturn,
    PProjectionChild,
    PProjectionChildReturn,
    PExactTransportCall,
    PExactTransportReturn,
    PIndependentTransportCall,
    PIndependentTransportReturn,
    OriginObserverReturn,
    // kind7 is a generic structural-counter sidecar; exact site identifies producer.
    TransportCensus = 0x6101,
    TransportCensusCall,
    TransportCensusReturn,
    TransportCensusOccurrenceAdd,
    TransportCensusPathAdd,
    TransportCensusOccurrenceLimit,
    TransportCensusPathMultiply,
    TransportCensusPathLimit,
    TransportCensusSuccess,
    B12StructuralCensus = 0x6121,
    B12CensusCall,
    B12CensusReturn,
    B12CensusOccurrenceAdd,
    B12CensusPathAdd,
    B12CensusOccurrenceLimit,
    B12CensusPathMultiply,
    B12CensusPathLimit,
    B12CensusSuccess,
    B12IndependentCensus = 0x6141,
    B12IndependentCensusCall = 0x6142,
    B12IndependentCensusReturn = 0x6143,
    B12IndependentCensusOccurrenceAdd = 0x6144,
    B12IndependentCensusPathAdd = 0x6145,
    B12IndependentCensusOccurrenceLimit = 0x6146,
    B12IndependentCensusPathMultiply = 0x6147,
    B12IndependentCensusPathLimit = 0x6148,
    B12IndependentCensusSuccess = 0x6149,
    B12CensusMismatch = 0x6161,
    B12CensusCompareCall = 0x6162,
    B12CensusCompareReturn = 0x6163,
    B12WeightViolation = 0x6164,
    B12AdmissionArithmetic = 0x6169,
}
fn active() -> bool {
    context::with_route(|h| h.front_active()).unwrap_or(false)
}
// Opaque bridge value keeps ND context types private to the H subtree.
#[derive(Clone, Copy)]
pub(crate) struct ErrorInfo(context::ErrorInfo);

pub(crate) struct Guard(front_windows::Guard);
impl Guard {
    pub(crate) fn open(kind: u64, site: Site, key: u64, actual: &[u64], limits: &[u64]) -> Self {
        let handle = context::with_route(|h| {
            if h.front_active() {
                Some(h.clone())
            } else {
                None
            }
        })
        .flatten();
        Self(front_windows::Guard::open(
            handle,
            kind,
            site as u64,
            key,
            actual,
            limits,
        ))
    }
    pub(crate) fn observe(&self, site: Site, before: &[u64], after: &[u64]) {
        self.0.observe(before, after, None, site as u64);
    }
    pub(crate) fn refusal(&self, site: Site, before: &[u64], after: &[u64], info: ErrorInfo) {
        let info = info.0;
        let cause = self
            .0
            .observe(before, after, Some(info.failure), site as u64);
        if cause.is_some() {
            context::origin(site as u64, context::OriginKind::PPrivate, info, cause);
        }
    }
    /// Census-only: 0 not reached, 1 actual checked operand, 2 multiply failed.
    pub(crate) fn census_operand(&self, state: u64, value: Option<usize>) {
        self.0
            .census_operand(state, value.map(|value| value as u64));
    }
    pub(crate) fn invalidate(&self) {
        self.0.invalidate();
    }
    pub(crate) fn finish(self, actual: &[u64]) {
        self.0.finish(actual);
    }
}
pub(crate) fn key<T>(native: &T) -> u64 {
    native as *const T as usize as u64
}

pub(crate) fn event(kind: u64, key: u64, site: Site, before: &[u64], after: &[u64]) {
    if active() {
        context::with_route(|h| h.front_bound_event(kind, key, before, after, None, site as u64));
    }
}
pub(crate) fn refusal(
    kind: u64,
    key: u64,
    site: Site,
    before: &[u64],
    after: &[u64],
    info: ErrorInfo,
    limit: Option<usize>,
    amount: Option<usize>,
) {
    if !active() {
        return;
    }
    let mut info = info.0;
    if let Some(limit) = limit {
        info.failure.limit = limit as u64;
        info.presence |= 1;
    }
    if let Some(amount) = amount {
        info.failure.amount = amount as u64;
        info.presence |= 2;
    }
    let cause = context::with_route(|h| {
        h.front_bound_event(kind, key, before, after, Some(info.failure), site as u64)
    })
    .flatten();
    if cause.is_some() {
        context::origin(site as u64, context::OriginKind::PPrivate, info, cause);
    }
}
fn info(code: u64, limit: Option<usize>) -> context::ErrorInfo {
    context::ErrorInfo {
        failure: nd::NativeFailure {
            code,
            resource: 0,
            limit: limit.unwrap_or(0) as u64,
            amount: 0,
        },
        presence: u64::from(limit.is_some()),
        detail: 0,
        lane: 0,
        prior: 0,
    }
}
/// Native acquisition Error::TransportLimit (70) or Error::Arithmetic (71).
/// Constructor site in detail plus the cause epoch identifies the actual producer.
pub(crate) fn census_info(
    constructor: Site,
    code: u64,
    resource: u64,
    limit: Option<usize>,
    amount: Option<usize>,
) -> ErrorInfo {
    ErrorInfo(context::ErrorInfo {
        failure: nd::NativeFailure {
            code,
            resource,
            limit: limit.unwrap_or(0) as u64,
            amount: amount.unwrap_or(0) as u64,
        },
        presence: u64::from(limit.is_some()) | (u64::from(amount.is_some()) << 1),
        detail: constructor as u64,
        lane: 0,
        prior: 0,
    })
}
/// A typed native predicate failure, with no fictitious counter mutation.
pub(crate) fn predicate_refusal(
    site: Site,
    code: u64,
    resource: u64,
    payload: &[u64],
    expected: Option<u64>,
    actual: Option<u64>,
) {
    if !active() {
        return;
    }
    let guard = Guard::open(7, site, key(&payload), payload, &[]);
    let info = ErrorInfo(context::ErrorInfo {
        failure: nd::NativeFailure {
            code,
            resource,
            limit: expected.unwrap_or(0),
            amount: actual.unwrap_or(0),
        },
        presence: u64::from(expected.is_some()) | (u64::from(actual.is_some()) << 1),
        detail: site as u64,
        lane: 0,
        prior: 0,
    });
    guard.refusal(site, payload, payload, info);
    guard.finish(payload);
}

pub(crate) fn transport_info(error: &TransportError) -> ErrorInfo {
    ErrorInfo(transport_info_inner(error))
}
fn transport_info_inner(error: &TransportError) -> context::ErrorInfo {
    match error {
        // A quota denial keeps its own limit in the refusal row; the code is shared.
        TransportError::Limit | TransportError::QuotaExceeded(_) => info(40, None),
        TransportError::ObservationInterrupted => info(41, None),
        TransportError::Invalid(_) => info(42, None),
    }
}
pub(crate) fn cm_info(error: &CmError) -> ErrorInfo {
    ErrorInfo(cm_info_inner(error))
}
fn cm_info_inner(error: &CmError) -> context::ErrorInfo {
    match error {
        CmError::CallableStructuralPathBudgetExceeded { budget } => info(43, Some(*budget)),
        CmError::CallableTraversalWorkBudgetExceeded { budget } => info(44, Some(*budget)),
        CmError::CallableOccurrenceBudgetExceeded { budget } => info(45, Some(*budget)),
        CmError::CanonicalLengthOverflow => info(46, None),
        CmError::CyclicStructuralGraph { .. } => info(47, None),
        CmError::MissingNode { .. } => info(48, None),
        _ => {
            if active() {
                context::with_route(|h| h.invalidate(nd::Invalid::UnexpectedProducer));
            }
            info(49, None)
        }
    }
}
pub(crate) fn own(site: Site, error: &CmError) {
    if active() {
        context::origin(
            site as u64,
            context::OriginKind::PPrivate,
            cm_info_inner(error),
            None,
        );
    }
}
pub(crate) fn cm_child<T>(
    site: Site,
    native: impl FnOnce() -> Result<T, CmError>,
) -> Result<T, CmError> {
    if active() {
        context::call(site as u64, site as u64, native, cm_info_inner)
    } else {
        native()
    }
}
pub(crate) fn transport_child<T>(
    site: Site,
    native: impl FnOnce() -> Result<T, TransportError>,
) -> Result<T, TransportError> {
    // ObservationInterrupted erases the observer's exact native cause to unit.
    if active() {
        context::call_mapped(site as u64, site as u64, native, transport_info_inner)
    } else {
        native()
    }
}
// The complete native conversion runs inside this exact P invocation.
// An unknown Err remains invalid; this helper only transfers an existing cause.
pub(crate) fn mapped_error<T, E>(
    site: Site,
    continuation: Site,
    native: impl FnOnce() -> Result<T, E>,
) -> Result<T, E> {
    if active() {
        context::call_mapped_erased(site as u64, continuation as u64, native)
    } else {
        native()
    }
}
pub(crate) fn observer_child(native: impl FnOnce() -> Result<(), ()>) -> Result<(), ()> {
    if active() {
        context::call_mapped(
            Site::TransportObserver as u64,
            Site::TransportObserverReturn as u64,
            native,
            |_| info(41, None),
        )
    } else {
        native()
    }
}

#[cfg(test)]
pub(crate) struct ControlCall(context::CallGuard);
#[cfg(test)]
impl ControlCall {
    pub(crate) fn begin(site: Site) -> Self {
        Self(context::operation(0, site as u64))
    }
    pub(crate) fn success(self) {
        self.0.finish(false);
    }
    pub(crate) fn transport_expected(self, site: Site, error: &TransportError) {
        self.0
            .handle_expected(site as u64, transport_info_inner(error), true);
    }
    pub(crate) fn census_expected(self, site: Site, info: ErrorInfo) {
        self.0.handle_expected(site as u64, info.0, true);
    }
    pub(crate) fn cm_expected(self, site: Site, error: &CmError) {
        self.0
            .handle_expected(site as u64, cm_info_inner(error), true);
    }
}
#[cfg(test)]
pub(crate) fn finite_control<T>(body: impl FnOnce() -> T) -> (T, Vec<Vec<u64>>) {
    let owner = nd::Owner::new().unwrap();
    let handle = owner.handle();
    handle.begin(1, &[0; 16]);
    handle.owner_event(2, 1);
    let route = context::ContextGuard::install(handle.clone());
    let value = body();
    handle.owner_event(2, 2);
    assert!(route.finish_control()); // leaves PActive; no fake Blocked/footer
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(report.compiler[0], 0);
    let cells = report.slab.as_ref().unwrap();
    assert_eq!(cells[nd::LIFECYCLE], nd::P_ACTIVE);
    assert_eq!(cells[nd::FT_COMPLETED], 0);
    assert_eq!(cells[nd::CONTEXT_FOOTER], 0);
    let windows = (0..cells[2] as usize)
        .filter_map(|i| report.window(i))
        .filter(|r| matches!(r[2], 6 | 7))
        .map(|r| {
            assert_eq!(r[5], 2);
            r.to_vec()
        })
        .collect();
    (value, windows)
}

#[cfg(test)]
#[path = "neutral_front_window_tests.rs"]
mod tests;
