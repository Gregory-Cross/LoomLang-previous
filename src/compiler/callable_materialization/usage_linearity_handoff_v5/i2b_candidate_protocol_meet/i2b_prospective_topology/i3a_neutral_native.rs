//! Test-only native EA adapter. It stores no native owner or reference.
//! Every fallible native child executes exactly once outside diagnostic borrows.
use super::*;
pub(in super::super) use crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic as nd;
use context::{ErrorInfo, OriginKind};
pub(in super::super) use nd::ea_context as context;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u64)]
pub(in super::super) enum Site {
    ScopeNew = 1,
    ScopeReserve = 2,
    ScopeAtomic = 3,
    ScopeCharge = 4,
    OwnedWithCapacity = 5,
    OwnedGrow = 6,
    OwnedPush = 7,
    OwnedAppend = 8,
    OwnedU16 = 9,
    OwnedLenField = 10,
    OwnedFramed = 11,
    BudgetNew = 12,
    BudgetCharge = 13,
    BudgetAdd = 14,
    UnknownRecord = 15,
    VersionIdentity = 16,
    Identity = 17,
    VersionEmitter = 18,
    UnknownEmitter = 19,
    Zeros = 20,
    Mark = 21,
    Complete = 22,
    ReadRecord = 23,
    ScopePolicy = 24,
    ScopeResourceOverflow = 25,
    ScopeResourceLimit = 26,
    ScopeSumOverflow = 27,
    ScopeCombinedOverflow = 28,
    ScopeCombinedLimit = 29,
    ScopeLiveOverflow = 30,
    ScopeLiveLimit = 31,
    ScopeWindowOverflow = 32,
    ScopeWindowConvert = 33,
    ScopeWindowLimit = 34,
    ScopeSelector = 35,
    ScopeAmountConvert = 36,
    BudgetPolicy = 37,
    BudgetOverflow = 38,
    BudgetLimit = 39,
    GrowSizeOverflow = 40,
    GrowSizeConvert = 41,
    GrowCleanupOverflow = 42,
    GrowCleanupConvert = 43,
    GrowRelocationConvert = 44,
    PushLengthOverflow = 45,
    PushGrowthOverflow = 46,
    AppendLengthOverflow = 47,
    AppendGrowthOverflow = 48,
    AppendAmountConvert = 49,
    LengthFieldConvert = 50,
    DigestLengthOverflow = 51,
    OccurrenceIndex = 52,
    DuplicateOccurrence = 53,
    IncompleteOccurrenceCensus = 54,
    NewReserve = 55,
    AtomicReserve = 56,
    ChargeAtomic = 57,
    CapacityGrow = 58,
    GrowAtomic = 59,
    PushGrow = 60,
    PushCharge = 61,
    AppendGrow = 62,
    AppendAtomic = 63,
    U16Append = 64,
    LengthAppend = 65,
    FramedLength = 66,
    FramedAppend = 67,
    BudgetResourceAdd = 68,
    BudgetIndependentAdd = 69,
    BudgetAggregateAdd = 70,
    BudgetScopeCharge = 71,
    UnknownBudgetCharge = 72,
    UnknownVersionIdentity = 73,
    UnknownOwner = 74,
    UnknownOccurrence = 75,
    UnknownProtocol = 76,
    VersionBuildIdentity = 77,
    VersionU16 = 78,
    VersionUserEmitter = 79,
    IdentityDomain = 80,
    IdentityEmitter = 81,
    IdentityDigestCharge = 82,
    ZerosCapacity = 83,
    ZerosPush = 84,
    MarkLookup = 85,
    MarkRead = 86,
    MarkWrite = 87,
    CompleteRead = 88,
    CompleteCompare = 89,
    BudgetConstruction = 90,
    BudgetFinal = 91,
    ReadAtomic = 92,
    BlockedOwnerAssertion = 93,
    FirstBudgetConstruction = 94,
    SecondBudgetConstruction = 95,
    TemporaryBudgetConstruction = 96,
}

pub(in super::super) fn classify(error: &Error) -> ErrorInfo {
    classify_amount(error, None)
}

fn classify_amount(error: &Error, amount: Option<u64>) -> ErrorInfo {
    let mut info = ErrorInfo {
        failure: nd::NativeFailure::default(),
        presence: 0,
        detail: 0,
        lane: 0,
        prior: 0,
    };
    if let Some(amount) = amount {
        info.failure.amount = amount;
        info.presence |= 2;
    }
    match *error {
        Error::Overflow => info.failure.code = 1,
        Error::Policy => info.failure.code = 2,
        Error::ControlLimit { resource, limit } => {
            info.failure.code = 3;
            info.failure.resource = resource as u64;
            info.failure.limit = limit as u64;
            info.presence |= 1;
        }
        Error::FinalizationLimit { resource, limit } => {
            info.failure.code = 4;
            info.failure.resource = resource.index() as u64;
            info.failure.limit = limit as u64;
            info.presence |= 1;
        }
        Error::BehaviorLimit { resource, limit } => {
            info.failure.code = 5;
            info.failure.resource = resource.index() as u64;
            info.failure.limit = limit as u64;
            info.presence |= 1;
        }
        Error::PublicationLimit { resource, limit } => {
            info.failure.code = 6;
            info.failure.resource = resource.index() as u64;
            info.failure.limit = limit as u64;
            info.presence |= 1;
        }
        Error::EndpointLimit { resource, limit } => {
            info.failure.code = 7;
            info.failure.resource = resource as u64;
            info.failure.limit = limit as u64;
            info.presence |= 1;
        }
        Error::Limit {
            lane,
            resource,
            prior,
            amount,
            limit,
        } => {
            info.failure.code = 8;
            info.failure.resource = resource as u64;
            info.failure.amount = amount;
            info.failure.limit = limit;
            info.presence = 15;
            info.lane = lane.index() as u64;
            info.prior = prior;
        }
        Error::Malformed(detail) => {
            info.failure.code = 9;
            info.detail = match detail {
                "EA-4-A occurrence index" => 1,
                "EA-4-A duplicate occurrence" => 2,
                "EA-4-A incomplete occurrence census" => 3,
                "work resource selector" => 4,
                "nested EA-4 work window" => 5,
                _ => {
                    context::with_route(|h| h.invalidate(nd::Invalid::Shape));
                    0
                }
            };
        }
    }
    info
}

pub(in super::super) fn child<T>(
    entry: Site,
    continuation: Site,
    native: impl FnOnce() -> Result<T>,
) -> Result<T> {
    context::call(entry as u64, continuation as u64, native, classify)
}

pub(in super::super) fn error(site: Site, error: Error) -> Error {
    let kind = match error {
        Error::Policy => OriginKind::Policy,
        Error::Malformed(_) => OriginKind::Semantic,
        _ => OriginKind::Arithmetic,
    };
    context::origin(site as u64, kind, classify(&error), None);
    error
}

pub(in super::super) fn scope_values(c: Accounting) -> [u64; 17] {
    let mut v = [0; 17];
    v[..7].copy_from_slice(&c.work[0]);
    v[7..14].copy_from_slice(&c.work[1]);
    v[14] = c.combined;
    v[15] = c.live;
    v[16] = c.peak;
    v
}

pub(in super::super) fn scope_limits(l: Limits) -> [u64; 21] {
    let mut v = [0; 21];
    v[..5].copy_from_slice(&[
        l.owners as u64,
        l.occurrences as u64,
        l.relations as u64,
        l.iterations as u64,
        l.edges as u64,
    ]);
    v[5..12].copy_from_slice(&l.work[0]);
    v[12..19].copy_from_slice(&l.work[1]);
    v[19] = l.combined;
    v[20] = l.live;
    v
}

pub(in super::super) fn scope_event(
    key: u64,
    before: Accounting,
    after: Accounting,
    site: Option<Site>,
    error: Option<Error>,
    amount: Option<u64>,
) {
    if let Some(token) = context::current_scope(key) {
        let cause = context::with_route(|h| {
            h.ea_scope_observe(
                token,
                key,
                &scope_values(before),
                &scope_values(after),
                error.map(|e| classify_amount(&e, amount).failure),
            )
        })
        .flatten();
        if let (Some(site), Some(error)) = (site, error) {
            if cause.is_some() {
                context::origin(
                    site as u64,
                    OriginKind::Scope,
                    classify_amount(&error, amount),
                    cause,
                );
            } else {
                context::with_route(|h| h.invalidate(nd::Invalid::Shape));
            }
        }
    }
}

pub(super) fn scope_error(
    meter: &Meter,
    before: Accounting,
    site: Site,
    error: Error,
    amount: Option<u64>,
) -> Error {
    scope_event(
        meter as *const Meter as usize as u64,
        before,
        meter.accounting,
        Some(site),
        Some(error),
        amount,
    );
    error
}

pub(in super::super) fn budget_event(
    before: &[u64; 30],
    after: &[u64; 30],
    site: Option<Site>,
    error: Option<Error>,
    amount: Option<u64>,
) {
    if let Some(token) = context::current_budget() {
        let cause = context::with_route(|h| {
            h.local(
                token.epoch,
                before,
                after,
                error.map(|e| classify_amount(&e, amount).failure),
            )
        })
        .flatten();
        if let (Some(site), Some(error)) = (site, error) {
            if cause.is_some() {
                context::origin(
                    site as u64,
                    OriginKind::Budget,
                    classify_amount(&error, amount),
                    cause,
                );
            } else {
                context::with_route(|h| h.invalidate(nd::Invalid::Shape));
            }
        }
    }
}
