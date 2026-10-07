//! One transactional I3 invocation; reserved logical work is not elapsed work.
use std::cell::RefCell;
use std::cmp::Ordering;
use std::mem::{needs_drop, size_of};
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

#[cfg(test)]
#[path = "i3a_neutral_native.rs"]
pub(super) mod neutral_native;
#[cfg(test)]
use neutral_native::{Site, context};

/// C9 K5c (R2-3), test builds only: a bounded, ordered observer of this
/// thread's reservation attempts, releases and Owned buffer growth and drop.
/// Its storage is separate from every metered type and is allocated before
/// the measured interval. Recording charges nothing, changes no result and
/// returns unit; a full recorder sets `overflow`, a failed trace premise.
#[cfg(test)]
pub(super) mod trace {
    use super::{Accounting, Error, Lane};
    use std::cell::RefCell;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(in super::super) enum Event {
        /// One `Scope::atomic` attempt: its operands, the meter around it and
        /// the unchanged refusal, logged before that refusal returns.
        Reserve {
            meter: usize,
            lane: Lane,
            amounts: [u64; 7],
            live: u64,
            before: Accounting,
            after: Accounting,
            error: Option<Error>,
        },
        Release {
            meter: usize,
            bytes: u64,
            before: Accounting,
            after: Accounting,
        },
        /// An Owned buffer replaced by a larger one; addresses are diagnostic.
        Grow {
            old: usize,
            new: usize,
            old_bytes: u64,
            bytes: u64,
        },
        /// An Owned buffer at its drop, before its release.
        Drop { buffer: usize, bytes: u64 },
        /// A test-side marker.
        Mark(&'static str),
    }

    struct Recorder {
        events: Vec<Event>,
        capacity: usize,
        overflow: bool,
    }

    thread_local! {
        static RECORDER: RefCell<Option<Recorder>> = const { RefCell::new(None) };
    }

    /// Records on this thread until dropped.
    pub(in super::super) struct Session(());

    pub(in super::super) fn start(capacity: usize) -> Session {
        let recorder = Recorder {
            events: Vec::with_capacity(capacity),
            capacity,
            overflow: false,
        };
        RECORDER.with(|slot| *slot.borrow_mut() = Some(recorder));
        Session(())
    }

    impl Drop for Session {
        fn drop(&mut self) {
            RECORDER.with(|slot| *slot.borrow_mut() = None);
        }
    }

    /// The events so far and whether any was lost.
    pub(in super::super) fn take() -> (Vec<Event>, bool) {
        RECORDER.with(|slot| match slot.borrow_mut().as_mut() {
            Some(recorder) => (std::mem::take(&mut recorder.events), recorder.overflow),
            None => (Vec::new(), false),
        })
    }

    pub(in super::super) fn mark(label: &'static str) {
        record(Event::Mark(label));
    }

    pub(super) fn record(event: Event) {
        let _ = RECORDER.try_with(|slot| {
            if let Ok(mut slot) = slot.try_borrow_mut() {
                if let Some(recorder) = slot.as_mut() {
                    if recorder.events.len() < recorder.capacity {
                        recorder.events.push(event);
                    } else {
                        recorder.overflow = true;
                    }
                }
            }
        });
    }
}

pub(super) const READ: usize = 0;
pub(super) const WRITE: usize = 1;
pub(super) const COMPARE: usize = 2;
pub(super) const VISIT: usize = 3;
pub(super) const LOOKUP: usize = 4;
pub(super) const GRAPH: usize = 5;
pub(super) const CLEANUP: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super::super) enum Lane {
    A,
    I,
}
impl Lane {
    fn index(self) -> usize {
        match self {
            Self::A => 0,
            Self::I => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Limits {
    pub owners: usize,
    pub occurrences: usize,
    pub relations: usize,
    pub iterations: usize,
    pub edges: usize,
    pub work: [[u64; 7]; 2],
    pub combined: u64,
    pub live: u64,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            owners: 16_384,
            occurrences: 262_144,
            relations: 262_144,
            iterations: 262_144,
            edges: 262_144,
            work: [
                [
                    8_589_934_592,
                    4_294_967_296,
                    536_870_912,
                    4_194_304,
                    8_388_608,
                    8_388_608,
                    2_097_152,
                ],
                [
                    17_179_869_184,
                    4_294_967_296,
                    17_179_869_184,
                    4_194_304,
                    8_388_608,
                    8_388_608,
                    2_097_152,
                ],
            ],
            combined: 68_719_476_736,
            live: 8_589_934_592,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Accounting {
    pub work: [[u64; 7]; 2],
    pub combined: u64,
    pub live: u64,
    pub peak: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super::super) enum Error {
    Overflow,
    Policy,
    ControlLimit {
        resource: crate::compiler::effect_preparation::effect_control::ControlResolutionResource,
        limit: usize,
    },
    FinalizationLimit {
        resource: crate::compiler::effect_resolution::finalization_rules::Ea4aResource,
        limit: usize,
    },
    BehaviorLimit {
        resource: crate::compiler::effect_resolution::completed_behavior::Resource,
        limit: usize,
    },
    PublicationLimit {
        resource: crate::compiler::effect_resolution::publication_rules::Resource,
        limit: usize,
    },
    EndpointLimit {
        resource: crate::compiler::effect_resolution::endpoint_rules::Resource,
        limit: usize,
    },
    Limit {
        lane: Lane,
        resource: usize,
        prior: u64,
        amount: u64,
        limit: u64,
    },
    Malformed(&'static str),
}
pub(super) type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy, Debug)]
pub(super) enum WorkResource {
    Finalization(crate::compiler::effect_resolution::finalization_rules::Ea4aResource),
    Behavior(crate::compiler::effect_resolution::completed_behavior::Resource),
    Publication(crate::compiler::effect_resolution::publication_rules::Resource),
}
impl WorkResource {
    pub fn error(self, limit: usize) -> Error {
        match self {
            Self::Finalization(resource) => Error::FinalizationLimit { resource, limit },
            Self::Behavior(resource) => Error::BehaviorLimit { resource, limit },
            Self::Publication(resource) => Error::PublicationLimit { resource, limit },
        }
    }
}

#[derive(Debug)]
struct Meter {
    limits: Limits,
    accounting: Accounting,
    finalization_window: Option<WorkWindow>,
}
// Temporary EA-4 work ceilings share the existing allocation and are checked
// inside every reservation, before the operation. No second meter or reset of
// the inherited Scope is introduced. METER_PAYLOAD includes these inline cells.
#[derive(Clone, Copy, Debug)]
struct WorkWindow {
    remaining: [u64; 2], // all A+I work, and independent work only
    spent: [u64; 2],
    resources: [WorkResource; 2],
}
pub(super) struct WorkWindowGuard {
    scope: Scope,
    active: bool,
}
impl WorkWindowGuard {
    pub fn finish(mut self) -> [u64; 2] {
        let window = self
            .scope
            .meter
            .borrow_mut()
            .finalization_window
            .take()
            .unwrap();
        self.active = false;
        window.spent
    }
}
impl Drop for WorkWindowGuard {
    fn drop(&mut self) {
        if self.active {
            self.scope.meter.borrow_mut().finalization_window = None;
        }
    }
}
pub(super) const METER_PAYLOAD: u64 = size_of::<RefCell<Meter>>() as u64;

/// All views share this single object; cloning a view never resets a budget.
#[derive(Clone, Debug)]
pub(super) struct Scope {
    meter: Rc<RefCell<Meter>>,
    pub lane: Lane,
}
impl Scope {
    pub fn new(limits: Limits) -> Result<Self> {
        #[cfg(test)]
        {
            let mut constructor = context::ConstructorGuard::new(Site::ScopeNew as u64);
            let default = Limits::default();
            if limits.owners > default.owners
                || limits.occurrences > default.occurrences
                || limits.relations > default.relations
                || limits.iterations > default.iterations
                || limits.edges > default.edges
                || limits.combined > default.combined
                || limits.live > default.live
                || limits
                    .work
                    .iter()
                    .flatten()
                    .zip(default.work.iter().flatten())
                    .any(|(a, b)| a > b)
            {
                let error = neutral_native::error(Site::ScopePolicy, Error::Policy);
                constructor.finish(false);
                return Err(error);
            }
            // Keep a refused stack Meter in its registered slot until its
            // actual destructor; drop(meter) would move it into another slot.
            let result = {
                let mut meter = Meter {
                    limits,
                    accounting: Accounting::default(),
                    finalization_window: None,
                };
                constructor.pending(
                    meter_key(&meter),
                    Site::ScopeNew as u64,
                    &neutral_native::scope_values(meter.accounting),
                    &neutral_native::scope_limits(meter.limits),
                );
                let mut amounts = [0; 7];
                amounts[VISIT] = 1;
                amounts[CLEANUP] = 1;
                // Admit the shared bookkeeping payload on the stack before Rc::new.
                // Rc/allocator headers are not the boxed logical payload metric.
                let reserved = neutral_native::child(Site::ScopeReserve, Site::NewReserve, || {
                    Self::reserve(&mut meter, Lane::A, amounts, METER_PAYLOAD)
                });
                if let Err(error) = reserved {
                    Err(error)
                } else {
                    constructor.moving();
                    let scope = Self {
                        meter: Rc::new(RefCell::new(meter)),
                        lane: Lane::A,
                    };
                    constructor.publish(scope.meter.as_ptr() as usize as u64);
                    Ok(scope)
                }
            };
            constructor.finish(result.is_ok());
            result
        }
        #[cfg(not(test))]
        {
            let default = Limits::default();
            if limits.owners > default.owners
                || limits.occurrences > default.occurrences
                || limits.relations > default.relations
                || limits.iterations > default.iterations
                || limits.edges > default.edges
                || limits.combined > default.combined
                || limits.live > default.live
                || limits
                    .work
                    .iter()
                    .flatten()
                    .zip(default.work.iter().flatten())
                    .any(|(a, b)| a > b)
            {
                return Err(Error::Policy);
            }
            let mut meter = Meter {
                limits,
                accounting: Accounting::default(),
                finalization_window: None,
            };
            let mut amounts = [0; 7];
            amounts[VISIT] = 1;
            amounts[CLEANUP] = 1;
            // Admit the shared bookkeeping payload on the stack before Rc::new.
            // Rc/allocator headers are not the boxed logical payload metric.
            Self::reserve(&mut meter, Lane::A, amounts, METER_PAYLOAD)?;
            Ok(Self {
                meter: Rc::new(RefCell::new(meter)),
                lane: Lane::A,
            })
        }
    }
    pub fn finalization_window(&self, remaining: [u64; 2]) -> Result<WorkWindowGuard> {
        use crate::compiler::effect_resolution::finalization_rules::Ea4aResource as R;
        self.ea4_window(
            remaining,
            [
                WorkResource::Finalization(R::AggregateWork),
                WorkResource::Finalization(R::IndependentReconstructionWork),
            ],
        )
    }
    pub fn behavior_window(&self, remaining: [u64; 2]) -> Result<WorkWindowGuard> {
        use crate::compiler::effect_resolution::completed_behavior::Resource as R;
        self.ea4_window(
            remaining,
            [
                WorkResource::Behavior(R::AggregateWork),
                WorkResource::Behavior(R::ReconstructionWork),
            ],
        )
    }
    pub fn publication_window(
        &self,
        remaining: [u64; 2],
        resources: [WorkResource; 2],
    ) -> Result<WorkWindowGuard> {
        self.ea4_window(remaining, resources)
    }
    fn ea4_window(
        &self,
        remaining: [u64; 2],
        resources: [WorkResource; 2],
    ) -> Result<WorkWindowGuard> {
        let mut meter = self.meter.borrow_mut();
        if meter.finalization_window.is_some() {
            return Err(Error::Malformed("nested EA-4 work window"));
        }
        #[cfg(test)]
        context::with_route(|h| h.invalidate(neutral_native::nd::Invalid::UnexpectedProducer));
        meter.finalization_window = Some(WorkWindow {
            remaining,
            spent: [0; 2],
            resources,
        });
        Ok(WorkWindowGuard {
            scope: self.clone(),
            active: true,
        })
    }
    pub fn independent(&self) -> Self {
        Self {
            meter: self.meter.clone(),
            lane: Lane::I,
        }
    }
    pub fn snapshot(&self) -> Accounting {
        self.meter.borrow().accounting
    }
    pub fn limits(&self) -> Limits {
        self.meter.borrow().limits
    }
    pub fn atomic(&self, amounts: [u64; 7], acquire_live: u64) -> Result<()> {
        #[cfg(test)]
        {
            let mut meter = self.meter.borrow_mut();
            let before = meter.accounting;
            let result = neutral_native::child(Site::ScopeReserve, Site::AtomicReserve, || {
                Self::reserve(&mut meter, self.lane, amounts, acquire_live)
            });
            trace::record(trace::Event::Reserve {
                meter: self.meter.as_ptr() as usize,
                lane: self.lane,
                amounts,
                live: acquire_live,
                before,
                after: meter.accounting,
                error: result.as_ref().err().copied(),
            });
            result
        }
        #[cfg(not(test))]
        {
            let mut meter = self.meter.borrow_mut();
            Self::reserve(&mut meter, self.lane, amounts, acquire_live)
        }
    }
    fn reserve(
        meter: &mut Meter,
        selected: Lane,
        amounts: [u64; 7],
        acquire_live: u64,
    ) -> Result<()> {
        #[cfg(test)]
        {
            let key = meter as *const Meter as usize as u64;
            let before = meter.accounting;
            let mut next = meter.accounting;
            let lane = selected.index();
            let mut sum = 0u64;
            for (resource, amount) in amounts.into_iter().enumerate() {
                let prior = next.work[lane][resource];
                let value = prior.checked_add(amount).ok_or_else(|| {
                    neutral_native::scope_error(
                        meter,
                        before,
                        Site::ScopeResourceOverflow,
                        Error::Overflow,
                        Some(amount),
                    )
                })?;
                let limit = meter.limits.work[lane][resource];
                if value > limit {
                    return Err(neutral_native::scope_error(
                        meter,
                        before,
                        Site::ScopeResourceLimit,
                        Error::Limit {
                            lane: selected,
                            resource,
                            prior,
                            amount,
                            limit,
                        },
                        Some(amount),
                    ));
                }
                next.work[lane][resource] = value;
                sum = sum.checked_add(amount).ok_or_else(|| {
                    neutral_native::scope_error(
                        meter,
                        before,
                        Site::ScopeSumOverflow,
                        Error::Overflow,
                        Some(amount),
                    )
                })?;
            }
            next.combined = next.combined.checked_add(sum).ok_or_else(|| {
                neutral_native::scope_error(
                    meter,
                    before,
                    Site::ScopeCombinedOverflow,
                    Error::Overflow,
                    Some(sum),
                )
            })?;
            if next.combined > meter.limits.combined {
                return Err(neutral_native::scope_error(
                    meter,
                    before,
                    Site::ScopeCombinedLimit,
                    Error::Limit {
                        lane: selected,
                        resource: 7,
                        prior: meter.accounting.combined,
                        amount: sum,
                        limit: meter.limits.combined,
                    },
                    Some(sum),
                ));
            }
            next.live = next.live.checked_add(acquire_live).ok_or_else(|| {
                neutral_native::scope_error(
                    meter,
                    before,
                    Site::ScopeLiveOverflow,
                    Error::Overflow,
                    Some(acquire_live),
                )
            })?;
            if next.live > meter.limits.live {
                return Err(neutral_native::scope_error(
                    meter,
                    before,
                    Site::ScopeLiveLimit,
                    Error::Limit {
                        lane: selected,
                        resource: 8,
                        prior: meter.accounting.live,
                        amount: acquire_live,
                        limit: meter.limits.live,
                    },
                    Some(acquire_live),
                ));
            }
            next.peak = next.peak.max(next.live);
            let mut window = meter.finalization_window;
            if window.is_some() {
                context::with_route(|h| {
                    h.invalidate(neutral_native::nd::Invalid::UnexpectedProducer)
                });
            }
            if let Some(window) = &mut window {
                for (i, resource) in window.resources.into_iter().enumerate() {
                    if i == 1 && selected != Lane::I {
                        continue;
                    }
                    let spent = window.spent[i].checked_add(sum).ok_or_else(|| {
                        neutral_native::scope_error(
                            meter,
                            before,
                            Site::ScopeWindowOverflow,
                            Error::Overflow,
                            Some(sum),
                        )
                    })?;
                    if spent > window.remaining[i] {
                        let limit = usize::try_from(window.remaining[i]).map_err(|_| {
                            neutral_native::scope_error(
                                meter,
                                before,
                                Site::ScopeWindowConvert,
                                Error::Overflow,
                                None,
                            )
                        })?;
                        return Err(neutral_native::scope_error(
                            meter,
                            before,
                            Site::ScopeWindowLimit,
                            resource.error(limit),
                            Some(sum),
                        ));
                    }
                    window.spent[i] = spent;
                }
            }
            meter.finalization_window = window;
            meter.accounting = next;
            neutral_native::scope_event(key, before, meter.accounting, None, None, None);
            Ok(())
        }
        #[cfg(not(test))]
        {
            let mut next = meter.accounting;
            let lane = selected.index();
            let mut sum = 0u64;
            for (resource, amount) in amounts.into_iter().enumerate() {
                let prior = next.work[lane][resource];
                let value = prior.checked_add(amount).ok_or(Error::Overflow)?;
                let limit = meter.limits.work[lane][resource];
                if value > limit {
                    return Err(Error::Limit {
                        lane: selected,
                        resource,
                        prior,
                        amount,
                        limit,
                    });
                }
                next.work[lane][resource] = value;
                sum = sum.checked_add(amount).ok_or(Error::Overflow)?;
            }
            next.combined = next.combined.checked_add(sum).ok_or(Error::Overflow)?;
            if next.combined > meter.limits.combined {
                return Err(Error::Limit {
                    lane: selected,
                    resource: 7,
                    prior: meter.accounting.combined,
                    amount: sum,
                    limit: meter.limits.combined,
                });
            }
            next.live = next.live.checked_add(acquire_live).ok_or(Error::Overflow)?;
            if next.live > meter.limits.live {
                return Err(Error::Limit {
                    lane: selected,
                    resource: 8,
                    prior: meter.accounting.live,
                    amount: acquire_live,
                    limit: meter.limits.live,
                });
            }
            next.peak = next.peak.max(next.live);
            let mut window = meter.finalization_window;
            if let Some(window) = &mut window {
                for (i, resource) in window.resources.into_iter().enumerate() {
                    if i == 1 && selected != Lane::I {
                        continue;
                    }
                    let spent = window.spent[i].checked_add(sum).ok_or(Error::Overflow)?;
                    if spent > window.remaining[i] {
                        let limit =
                            usize::try_from(window.remaining[i]).map_err(|_| Error::Overflow)?;
                        return Err(resource.error(limit));
                    }
                    window.spent[i] = spent;
                }
            }
            meter.finalization_window = window;
            meter.accounting = next;
            Ok(())
        }
    }
    pub fn charge(&self, resource: usize, amount: usize) -> Result<()> {
        #[cfg(test)]
        {
            let mut amounts = [0; 7];
            *amounts.get_mut(resource).ok_or_else(|| {
                neutral_native::error(
                    Site::ScopeSelector,
                    Error::Malformed("work resource selector"),
                )
            })? = u64::try_from(amount)
                .map_err(|_| neutral_native::error(Site::ScopeAmountConvert, Error::Overflow))?;
            neutral_native::child(Site::ScopeAtomic, Site::ChargeAtomic, || {
                self.atomic(amounts, 0)
            })
        }
        #[cfg(not(test))]
        {
            let mut amounts = [0; 7];
            *amounts
                .get_mut(resource)
                .ok_or(Error::Malformed("work resource selector"))? =
                u64::try_from(amount).map_err(|_| Error::Overflow)?;
            self.atomic(amounts, 0)
        }
    }
    pub fn release(&self, bytes: u64) {
        #[cfg(test)]
        {
            let mut meter = self.meter.borrow_mut();
            let before = meter.accounting;
            meter.accounting.live = meter
                .accounting
                .live
                .checked_sub(bytes)
                .expect("I3 owned allocation census");
            neutral_native::scope_event(
                self.meter.as_ptr() as usize as u64,
                before,
                meter.accounting,
                None,
                None,
                None,
            );
            trace::record(trace::Event::Release {
                meter: self.meter.as_ptr() as usize,
                bytes,
                before,
                after: meter.accounting,
            });
        }
        #[cfg(not(test))]
        {
            let mut meter = self.meter.borrow_mut();
            meter.accounting.live = meter
                .accounting
                .live
                .checked_sub(bytes)
                .expect("I3 owned allocation census");
        }
    }
    pub fn compare(&self, left: &[u8], right: &[u8]) -> Result<Ordering> {
        self.charge(
            COMPARE,
            left.len().checked_add(right.len()).ok_or(Error::Overflow)?,
        )?;
        Ok(left.cmp(right))
    }
    pub fn equal(&self, left: &[u8], right: &[u8], label: &'static str) -> Result<()> {
        if self.compare(left, right)? != Ordering::Equal {
            return Err(Error::Malformed(label));
        }
        Ok(())
    }
    pub fn scalar_cmp<T: Ord>(&self, left: &T, right: &T) -> Result<Ordering> {
        self.charge(LOOKUP, 1)?;
        Ok(left.cmp(right))
    }
}

/// Capacity, growth overlap and cleanup are guarded before allocation. Owns no
/// recursive graph links. Element-owned child buffers carry their own census.
#[derive(Debug)]
pub(super) struct Owned<T> {
    values: Vec<T>,
    scope: Scope,
    bytes: u64,
    requested_capacity: usize,
}
impl<T> Owned<T> {
    pub fn new(scope: &Scope) -> Self {
        Self {
            values: Vec::new(),
            scope: scope.clone(),
            bytes: 0,
            requested_capacity: 0,
        }
    }
    pub fn with_capacity(scope: &Scope, capacity: usize) -> Result<Self> {
        #[cfg(test)]
        {
            let mut value = Self::new(scope);
            neutral_native::child(Site::OwnedGrow, Site::CapacityGrow, || {
                value.grow(capacity, false)
            })?;
            Ok(value)
        }
        #[cfg(not(test))]
        {
            let mut value = Self::new(scope);
            value.grow(capacity, false)?;
            Ok(value)
        }
    }
    fn grow(&mut self, capacity: usize, canonical: bool) -> Result<()> {
        #[cfg(test)]
        {
            if capacity <= self.requested_capacity {
                return Ok(());
            }
            let bytes =
                u64::try_from(capacity.checked_mul(size_of::<T>()).ok_or_else(|| {
                    neutral_native::error(Site::GrowSizeOverflow, Error::Overflow)
                })?)
                .map_err(|_| neutral_native::error(Site::GrowSizeConvert, Error::Overflow))?;
            // A trivial scalar/byte Vec drop does not walk its elements. Nested
            // owners do; reserve that complete drop walk before allocation.
            let count = u64::try_from(if needs_drop::<T>() {
                capacity.checked_add(1).ok_or_else(|| {
                    neutral_native::error(Site::GrowCleanupOverflow, Error::Overflow)
                })?
            } else {
                1
            })
            .map_err(|_| neutral_native::error(Site::GrowCleanupConvert, Error::Overflow))?;
            let mut amounts = [0; 7];
            amounts[CLEANUP] = count;
            // A copied canonical byte is not another consumed semantic record.
            // Byte-buffer relocation is covered by its READ/WRITE debits below.
            amounts[VISIT] = if canonical {
                0
            } else {
                u64::try_from(self.values.len()).map_err(|_| {
                    neutral_native::error(Site::GrowRelocationConvert, Error::Overflow)
                })?
            };
            if canonical {
                amounts[READ] = self.values.len() as u64;
                amounts[WRITE] = self.values.len() as u64;
            }
            neutral_native::child(Site::ScopeAtomic, Site::GrowAtomic, || {
                self.scope.atomic(amounts, bytes)
            })?;
            // Charge and use only the requested logical capacity. An allocator may
            // give Vec more capacity; that excess never authorizes an extra element.
            let mut replacement = Vec::with_capacity(capacity);
            replacement.append(&mut self.values);
            let old = std::mem::replace(&mut self.values, replacement);
            trace::record(trace::Event::Grow {
                old: old.as_ptr() as usize,
                new: self.values.as_ptr() as usize,
                old_bytes: self.bytes,
                bytes,
            });
            drop(old);
            self.scope.release(self.bytes);
            self.bytes = bytes;
            self.requested_capacity = capacity;
            Ok(())
        }
        #[cfg(not(test))]
        {
            if capacity <= self.requested_capacity {
                return Ok(());
            }
            let bytes = u64::try_from(
                capacity
                    .checked_mul(size_of::<T>())
                    .ok_or(Error::Overflow)?,
            )
            .map_err(|_| Error::Overflow)?;
            // A trivial scalar/byte Vec drop does not walk its elements. Nested
            // owners do; reserve that complete drop walk before allocation.
            let count = u64::try_from(if needs_drop::<T>() {
                capacity.checked_add(1).ok_or(Error::Overflow)?
            } else {
                1
            })
            .map_err(|_| Error::Overflow)?;
            let mut amounts = [0; 7];
            amounts[CLEANUP] = count;
            // A copied canonical byte is not another consumed semantic record.
            // Byte-buffer relocation is covered by its READ/WRITE debits below.
            amounts[VISIT] = if canonical {
                0
            } else {
                u64::try_from(self.values.len()).map_err(|_| Error::Overflow)?
            };
            if canonical {
                amounts[READ] = self.values.len() as u64;
                amounts[WRITE] = self.values.len() as u64;
            }
            self.scope.atomic(amounts, bytes)?;
            // Charge and use only the requested logical capacity. An allocator may
            // give Vec more capacity; that excess never authorizes an extra element.
            let mut replacement = Vec::with_capacity(capacity);
            replacement.append(&mut self.values);
            let old = std::mem::replace(&mut self.values, replacement);
            drop(old);
            self.scope.release(self.bytes);
            self.bytes = bytes;
            self.requested_capacity = capacity;
            Ok(())
        }
    }
    pub fn push(&mut self, value: T) -> Result<()> {
        #[cfg(test)]
        {
            if self.values.len() == self.requested_capacity {
                let needed = self.values.len().checked_add(1).ok_or_else(|| {
                    neutral_native::error(Site::PushLengthOverflow, Error::Overflow)
                })?;
                let target = self
                    .requested_capacity
                    .checked_mul(2)
                    .ok_or_else(|| {
                        neutral_native::error(Site::PushGrowthOverflow, Error::Overflow)
                    })?
                    .max(needed);
                neutral_native::child(Site::OwnedGrow, Site::PushGrow, || {
                    self.grow(target, false)
                })?;
            }
            neutral_native::child(Site::ScopeCharge, Site::PushCharge, || {
                self.scope.charge(VISIT, 1)
            })?;
            self.values.push(value);
            Ok(())
        }
        #[cfg(not(test))]
        {
            if self.values.len() == self.requested_capacity {
                let needed = self.values.len().checked_add(1).ok_or(Error::Overflow)?;
                let target = self
                    .requested_capacity
                    .checked_mul(2)
                    .ok_or(Error::Overflow)?
                    .max(needed);
                self.grow(target, false)?;
            }
            self.scope.charge(VISIT, 1)?;
            self.values.push(value);
            Ok(())
        }
    }
    pub fn pop(&mut self) -> Result<Option<T>> {
        self.scope.charge(GRAPH, 1)?;
        Ok(self.values.pop())
    }
    pub fn truncate(&mut self, len: usize) {
        self.values.truncate(len);
    }
}
impl Owned<u8> {
    pub fn append(&mut self, bytes: &[u8]) -> Result<()> {
        #[cfg(test)]
        {
            let total = self.len().checked_add(bytes.len()).ok_or_else(|| {
                neutral_native::error(Site::AppendLengthOverflow, Error::Overflow)
            })?;
            if total > self.requested_capacity {
                let capacity = self
                    .requested_capacity
                    .checked_mul(2)
                    .ok_or_else(|| {
                        neutral_native::error(Site::AppendGrowthOverflow, Error::Overflow)
                    })?
                    .max(total);
                neutral_native::child(Site::OwnedGrow, Site::AppendGrow, || {
                    self.grow(capacity, true)
                })?;
            }
            let n = u64::try_from(bytes.len())
                .map_err(|_| neutral_native::error(Site::AppendAmountConvert, Error::Overflow))?;
            let mut amounts = [0; 7];
            amounts[READ] = n;
            amounts[WRITE] = n;
            neutral_native::child(Site::ScopeAtomic, Site::AppendAtomic, || {
                self.scope.atomic(amounts, 0)
            })?;
            self.values.extend_from_slice(bytes);
            Ok(())
        }
        #[cfg(not(test))]
        {
            let total = self.len().checked_add(bytes.len()).ok_or(Error::Overflow)?;
            if total > self.requested_capacity {
                let capacity = self
                    .requested_capacity
                    .checked_mul(2)
                    .ok_or(Error::Overflow)?
                    .max(total);
                self.grow(capacity, true)?;
            }
            let n = u64::try_from(bytes.len()).map_err(|_| Error::Overflow)?;
            let mut amounts = [0; 7];
            amounts[READ] = n;
            amounts[WRITE] = n;
            self.scope.atomic(amounts, 0)?;
            self.values.extend_from_slice(bytes);
            Ok(())
        }
    }
    pub fn u8(&mut self, n: u8) -> Result<()> {
        self.append(&[n])
    }
    pub fn u16(&mut self, n: u16) -> Result<()> {
        #[cfg(test)]
        {
            neutral_native::child(Site::OwnedAppend, Site::U16Append, || {
                self.append(&n.to_le_bytes())
            })
        }
        #[cfg(not(test))]
        {
            self.append(&n.to_le_bytes())
        }
    }
    pub fn u32(&mut self, n: u32) -> Result<()> {
        self.append(&n.to_le_bytes())
    }
    pub fn len_field(&mut self, n: usize) -> Result<()> {
        #[cfg(test)]
        {
            let bytes = u64::try_from(n)
                .map_err(|_| neutral_native::error(Site::LengthFieldConvert, Error::Overflow))?
                .to_le_bytes();
            neutral_native::child(Site::OwnedAppend, Site::LengthAppend, || {
                self.append(&bytes)
            })
        }
        #[cfg(not(test))]
        {
            self.append(&u64::try_from(n).map_err(|_| Error::Overflow)?.to_le_bytes())
        }
    }
    pub fn framed(&mut self, bytes: &[u8]) -> Result<()> {
        #[cfg(test)]
        {
            neutral_native::child(Site::OwnedLenField, Site::FramedLength, || {
                self.len_field(bytes.len())
            })?;
            neutral_native::child(Site::OwnedAppend, Site::FramedAppend, || self.append(bytes))
        }
        #[cfg(not(test))]
        {
            self.len_field(bytes.len())?;
            self.append(bytes)
        }
    }
    pub fn path(&mut self, path: &[u16]) -> Result<()> {
        self.len_field(path.len())?;
        for p in path {
            self.scope.charge(VISIT, 1)?;
            self.u16(*p)?;
        }
        Ok(())
    }
}
impl<T> Deref for Owned<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.values
    }
}
impl<T> DerefMut for Owned<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.values
    }
}
impl<T> Drop for Owned<T> {
    fn drop(&mut self) {
        #[cfg(test)]
        trace::record(trace::Event::Drop {
            buffer: self.values.as_ptr() as usize,
            bytes: self.bytes,
        });
        self.scope.release(self.bytes);
    }
}

/// In-place, fallible heapsort: no hidden scratch allocation or comparator
/// fallback after a denied precharge. Partial order on error is unpublished.
pub(super) fn sort<T>(
    items: &mut [T],
    mut cmp: impl FnMut(&T, &T) -> Result<Ordering>,
) -> Result<()> {
    fn sift<T>(
        a: &mut [T],
        mut root: usize,
        end: usize,
        cmp: &mut impl FnMut(&T, &T) -> Result<Ordering>,
    ) -> Result<()> {
        loop {
            let Some(mut child) = root.checked_mul(2).and_then(|x| x.checked_add(1)) else {
                return Err(Error::Overflow);
            };
            if child >= end {
                return Ok(());
            }
            if child + 1 < end && cmp(&a[child], &a[child + 1])? == Ordering::Less {
                child += 1;
            }
            if cmp(&a[root], &a[child])? != Ordering::Less {
                return Ok(());
            }
            a.swap(root, child);
            root = child;
        }
    }
    for root in (0..items.len() / 2).rev() {
        sift(items, root, items.len(), &mut cmp)?;
    }
    for end in (1..items.len()).rev() {
        items.swap(0, end);
        sift(items, 0, end, &mut cmp)?;
    }
    Ok(())
}

/// Selected local-record sort. Complete-byte comparator;
/// two guarded scalar arrays, followed by an in-place owned-record permutation.
/// No canonical buffer is cloned and failure never publishes a partial order.
/// A denied workspace has no heapsort fallback. Equal-key stability is not an
/// authority guarantee; successful callers separately reject duplicate records.
pub(super) fn record_sort<T>(
    scope: &Scope,
    items: &mut [T],
    mut cmp: impl FnMut(&T, &T) -> Result<Ordering>,
) -> Result<()> {
    let n = items.len();
    if n < 2 {
        return Ok(());
    }
    let mut order = Owned::with_capacity(scope, n)?;
    let mut scratch = Owned::with_capacity(scope, n)?;
    for i in 0..n {
        order.push(i)?;
        scratch.push(0usize)?;
    }
    let mut width = 1usize;
    while width < n {
        let step = width.checked_mul(2).ok_or(Error::Overflow)?;
        let mut start = 0usize;
        while start < n {
            let mid = start.checked_add(width).ok_or(Error::Overflow)?.min(n);
            let end = start.checked_add(step).ok_or(Error::Overflow)?.min(n);
            let (mut a, mut b, mut out) = (start, mid, start);
            while a < mid && b < end {
                // Two order slots and the two selected records inspected.
                scope.charge(LOOKUP, 4)?;
                let choose_left = cmp(&items[order[a]], &items[order[b]])? != Ordering::Greater;
                scope.charge(GRAPH, 1)?;
                if choose_left {
                    scratch[out] = order[a];
                    a += 1;
                } else {
                    scratch[out] = order[b];
                    b += 1;
                }
                out += 1;
            }
            while a < mid {
                scope.charge(LOOKUP, 1)?;
                scope.charge(GRAPH, 1)?;
                scratch[out] = order[a];
                a += 1;
                out += 1;
            }
            while b < end {
                scope.charge(LOOKUP, 1)?;
                scope.charge(GRAPH, 1)?;
                scratch[out] = order[b];
                b += 1;
                out += 1;
            }
            start = end;
        }
        scope.charge(GRAPH, 1)?;
        std::mem::swap(&mut order, &mut scratch);
        width = step;
    }
    // Convert destination->source into source->destination in existing scratch.
    for destination in 0..n {
        scope.charge(LOOKUP, 1)?;
        scope.charge(GRAPH, 1)?;
        scratch[order[destination]] = destination;
    }
    for i in 0..n {
        loop {
            scope.charge(LOOKUP, 2)?;
            let j = scratch[i];
            if j == i {
                break;
            }
            // Two record moves and two permutation updates; no byte copies.
            scope.charge(VISIT, 2)?;
            scope.charge(LOOKUP, 1)?;
            scope.charge(GRAPH, 3)?;
            items.swap(i, j);
            scratch.swap(i, j);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn i3a_record_sort_ordering_and_guarded_workspace() {
        let keys: [&[u8]; 3] = [b"", b"\x00\xff", b"\x01"];
        let mut controls = 0;
        for n in 0..=7u32 {
            for mut code in 0..3usize.pow(n) {
                let mut rows = Vec::new();
                for _ in 0..n {
                    rows.push(keys[code % 3]);
                    code /= 3;
                }
                let mut expected = rows.clone();
                expected.sort();
                let s = Scope::new(Limits::default()).unwrap();
                record_sort(&s, &mut rows, |a, b| s.compare(a, b)).unwrap();
                assert_eq!(rows, expected);
                assert_eq!(s.snapshot().live, METER_PAYLOAD);
                controls += 1;
            }
        }
        assert_eq!(controls, 3280);
        let mut limits = Limits::default();
        limits.live = METER_PAYLOAD + (4 * size_of::<usize>()) as u64 - 1;
        let s = Scope::new(limits).unwrap();
        let mut rows = [[1; 4], [0; 4]];
        let mut entered = false;
        assert!(matches!(
            record_sort(&s, &mut rows, |a, b| {
                entered = true;
                s.compare(a, b)
            }),
            Err(Error::Limit { resource: 8, .. })
        ));
        assert!(!entered);
        assert_eq!(rows, [[1; 4], [0; 4]]);
        assert_eq!(s.snapshot().live, METER_PAYLOAD);
        let mut limits = Limits::default();
        limits.work[0][COMPARE] = 7;
        let s = Scope::new(limits).unwrap();
        assert!(matches!(
            record_sort(&s, &mut rows, |a, b| s.compare(a, b)),
            Err(Error::Limit {
                resource: COMPARE,
                ..
            })
        ));
        assert_eq!(rows, [[1; 4], [0; 4]]);
        assert_eq!(s.snapshot().work[0][COMPARE], 0);
        assert_eq!(s.snapshot().live, METER_PAYLOAD);
        let mut limits = Limits::default();
        limits.work[0][COMPARE] = 8;
        let s = Scope::new(limits).unwrap();
        record_sort(&s, &mut rows, |a, b| s.compare(a, b)).unwrap();
        assert_eq!(rows, [[0; 4], [1; 4]]);
        assert_eq!(s.snapshot().work[0][COMPARE], 8);
        println!(
            "I3A_SORT controls={controls} workspace/compare denial cleanup and exact comparison pass"
        );
    }
    #[test]
    fn i3a_record_sort_whole_records_survive_partial_permutation_denial() {
        struct Tagged {
            key: [u8; 1],
            tag: usize,
            group: Owned<u8>,
            drops: Rc<RefCell<Vec<usize>>>,
        }
        impl Drop for Tagged {
            fn drop(&mut self) {
                self.drops.borrow_mut().push(self.tag);
            }
        }
        let make = |s: &Scope, keys: &[u8], drops: &Rc<RefCell<Vec<usize>>>| {
            let mut rows = Owned::with_capacity(s, keys.len()).unwrap();
            for (tag, &key) in keys.iter().enumerate() {
                let mut group = Owned::new(s);
                group.append(&[tag as u8, key]).unwrap();
                rows.push(Tagged {
                    key: [key],
                    tag,
                    group,
                    drops: drops.clone(),
                })
                .unwrap();
            }
            rows
        };
        // Equal keys have distinct payloads; no relative tie order is asserted.
        let s = Scope::new(Limits::default()).unwrap();
        let drops = Rc::new(RefCell::new(Vec::new()));
        let keys = [2, 0, 2, 1, 0];
        let mut rows = make(&s, &keys, &drops);
        record_sort(&s, &mut rows, |a, b| s.compare(&a.key, &b.key)).unwrap();
        assert!(rows.windows(2).all(|p| p[0].key <= p[1].key));
        let mut tags: Vec<_> = rows.iter().map(|r| r.tag).collect();
        tags.sort();
        assert_eq!(tags, (0..keys.len()).collect::<Vec<_>>());
        for row in rows.iter() {
            assert_eq!(row.key, [keys[row.tag]]);
            assert_eq!(&*row.group, &[row.tag as u8, keys[row.tag]]);
        }
        assert!(drops.borrow().is_empty());
        drop(rows);
        drops.borrow_mut().sort();
        assert_eq!(*drops.borrow(), tags);
        assert_eq!(s.snapshot().live, METER_PAYLOAD);

        for lane in [Lane::A, Lane::I] {
            let mut limits = Limits::default();
            // n=4: 8 merge installations + 2 pass swaps + 4 inverse entries
            // + one complete 3-step record/index swap. Deny the SECOND swap.
            limits.work[lane.index()][GRAPH] = 17;
            let owner = Scope::new(limits).unwrap();
            let s = if lane == Lane::A {
                owner.clone()
            } else {
                owner.independent()
            };
            let drops = Rc::new(RefCell::new(Vec::new()));
            let keys = [1, 2, 3, 0];
            let mut rows = make(&s, &keys, &drops);
            let resident = s.snapshot().live;
            assert_eq!(
                record_sort(&s, &mut rows, |a, b| s.compare(&a.key, &b.key)),
                Err(Error::Limit {
                    lane,
                    resource: GRAPH,
                    prior: 17,
                    amount: 3,
                    limit: 17
                })
            );
            assert_eq!(
                rows.iter().map(|r| r.tag).collect::<Vec<_>>(),
                vec![1, 0, 2, 3]
            );
            for row in rows.iter() {
                assert_eq!(row.key, [keys[row.tag]]);
                assert_eq!(&*row.group, &[row.tag as u8, keys[row.tag]]);
            }
            assert!(drops.borrow().is_empty());
            assert_eq!(s.snapshot().live, resident); // Both sorting arrays gone.
            assert_eq!(s.snapshot().work[lane.index()][GRAPH], 17);
            drop(rows);
            drops.borrow_mut().sort();
            assert_eq!(*drops.borrow(), vec![0, 1, 2, 3]);
            assert_eq!(s.snapshot().live, METER_PAYLOAD);
        }
    }
    #[test]
    fn i3a_meter_canonical_growth_is_byte_work_not_record_visits() {
        let s = Scope::new(Limits::default()).unwrap();
        let before = s.snapshot();
        let mut bytes = Owned::new(&s);
        bytes.append(&[0; 128]).unwrap();
        bytes.append(&[1; 256]).unwrap();
        let after = s.snapshot();
        assert_eq!(after.work[0][VISIT], before.work[0][VISIT]);
        assert_eq!(after.work[0][WRITE] - before.work[0][WRITE], 512);
        assert_eq!(after.work[0][READ] - before.work[0][READ], 512);
        let before = s.snapshot();
        assert!(matches!(
            Owned::<u64>::with_capacity(&s, usize::MAX),
            Err(Error::Overflow)
        ));
        assert_eq!(s.snapshot(), before);
    }
    #[test]
    fn i3a_meter_failed_charge_is_atomic_and_retry_keeps_prior_work() {
        let mut limits = Limits::default();
        limits.combined = 7;
        let scope = Scope::new(limits).unwrap();
        scope.charge(READ, 3).unwrap();
        let before = scope.snapshot();
        assert!(matches!(
            scope.charge(WRITE, 3),
            Err(Error::Limit { resource: 7, .. })
        ));
        assert_eq!(scope.snapshot(), before);
        scope.charge(WRITE, 2).unwrap();
        assert_eq!(scope.snapshot().combined, 7);
        assert!(scope.charge(READ, 1).is_err());
    }
    #[test]
    fn i3a_meter_live_denial_does_not_commit_permitted_work_or_cleanup() {
        let mut limits = Limits::default();
        limits.live = METER_PAYLOAD + 7;
        let scope = Scope::new(limits).unwrap();
        let before = scope.snapshot();
        assert!(matches!(
            Owned::<u64>::with_capacity(&scope, 1),
            Err(Error::Limit { resource: 8, .. })
        ));
        assert_eq!(scope.snapshot(), before);
    }
    #[test]
    fn i3a_meter_lanes_share_total_not_allowances_and_drop_never_refunds_work() {
        let mut limits = Limits::default();
        limits.work[1][WRITE] = 0;
        let a = Scope::new(limits).unwrap();
        let i = a.independent();
        let mut bytes = Owned::new(&a);
        bytes.append(&[1, 2, 3]).unwrap();
        let before = a.snapshot();
        assert!(i.charge(WRITE, 1).is_err());
        assert_eq!(a.snapshot(), before);
        drop(bytes);
        let after = a.snapshot();
        assert_eq!(after.live, METER_PAYLOAD);
        assert_eq!(after.peak, METER_PAYLOAD + 3);
        assert_eq!(after.work, before.work);
        assert_eq!(after.combined, before.combined);
    }
    #[test]
    fn i3a_meter_overflow_is_not_a_limit_or_partial_update() {
        let scope = Scope::new(Limits::default()).unwrap();
        scope.meter.borrow_mut().accounting.work[0][READ] = u64::MAX;
        let before = scope.snapshot();
        assert_eq!(scope.charge(READ, 1), Err(Error::Overflow));
        assert_eq!(scope.snapshot(), before);
    }
    #[test]
    fn i3a_fallible_sort_preserves_encoded_order_not_numeric_order() {
        let s = Scope::new(Limits::default()).unwrap();
        let mut rows = [
            1u32.to_le_bytes(),
            256u32.to_le_bytes(),
            255u32.to_le_bytes(),
        ];
        sort(&mut rows, |a, b| s.compare(a, b)).unwrap();
        assert_eq!(
            rows,
            [
                256u32.to_le_bytes(),
                1u32.to_le_bytes(),
                255u32.to_le_bytes()
            ]
        );
        let mut limited = Limits::default();
        limited.work[0][COMPARE] = 7;
        let s = Scope::new(limited).unwrap();
        let mut rows = [[1; 4], [0; 4]];
        assert!(sort(&mut rows, |a, b| s.compare(a, b)).is_err());
        assert_eq!(s.snapshot().work[0][COMPARE], 0);
    }
}

#[cfg(test)]
impl Drop for Meter {
    fn drop(&mut self) {
        let key = self as *const Self as usize as u64;
        if let Some(token) = context::current_scope(key) {
            context::with_route(|h| {
                h.ea_scope_retire(
                    token,
                    key,
                    &neutral_native::scope_values(self.accounting),
                    std::thread::panicking(),
                )
            });
        }
    }
}

#[cfg(test)]
fn meter_key(meter: &Meter) -> u64 {
    meter as *const Meter as usize as u64
}
