//! PROPOSED: WORK-v2 accounting and immutable original-cost receipts.
//! No solver scheduling, study generation, or process containment lives here.

use super::sre_study_identity::{CanonicalSha256, Digest, Track};
use std::time::{Duration, Instant};

pub const WORK_LIMIT: u64 = 2000;
pub const MAX_CITIES: usize = 20;
pub const WORK_VERSION: &str = "WORK-v2-vertex-and-edge";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Phase {
    Admission,
    CanonicalFallback,
    Construction,
    Delta,
    MoveValidation,
    Incumbent,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    WorkLimit,
    Deadline,
    Cancelled,
    Domain,
    Identity,
    TourLength,
    Vertex,
    ClosingEdge,
    CostOverflow,
    DeltaContradiction,
    Arithmetic,
    InvalidMove,
    NotInitialized,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Unavailable,
    ReturnValidatedIncumbent,
    GlobalStop,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failure {
    pub phase: Phase,
    pub cause: Cause,
    pub action: Action,
}

fn failure(phase: Phase, cause: Cause) -> Failure {
    let local = matches!(cause, Cause::WorkLimit | Cause::Deadline | Cause::Cancelled);
    let action = if !local {
        Action::GlobalStop
    } else if phase == Phase::CanonicalFallback {
        Action::Unavailable
    } else {
        Action::ReturnValidatedIncumbent
    };
    Failure {
        phase,
        cause,
        action,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopSignal {
    Deadline,
    Cancelled,
}
pub trait Clock {
    fn stop(&mut self) -> Option<StopSignal>;
}

/// Start before admission/fallback/features. The enclosing caller owns that
/// ordering; an injected qualification clock implements the same checkpoints.
pub struct DeploymentDeadline {
    start: Instant,
    limit: Duration,
}
impl DeploymentDeadline {
    pub fn start(track: Track) -> Self {
        Self {
            start: Instant::now(),
            limit: Duration::from_secs(match track {
                Track::Work => 30,
                Track::Wall => 2,
            }),
        }
    }
}
impl Clock for DeploymentDeadline {
    fn stop(&mut self) -> Option<StopSignal> {
        (self.start.elapsed() >= self.limit).then_some(StopSignal::Deadline)
    }
}
fn timely(clock: &mut impl Clock, phase: Phase) -> Result<(), Failure> {
    match clock.stop() {
        None => Ok(()),
        Some(StopSignal::Deadline) => Err(failure(phase, Cause::Deadline)),
        Some(StopSignal::Cancelled) => Err(failure(phase, Cause::Cancelled)),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Event {
    NeighborExam = 0,
    DeltaTrial = 1,
    TourShape = 2,
    VertexCheck = 3,
    RecostEdge = 4,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkSnapshot {
    pub used: u64,
    pub completed: u64,
    pub retired: u64,
    pub currently_reserved: u64,
    pub used_by_event: [u64; 5],
    pub completed_by_event: [u64; 5],
    pub trace_sha256: Digest,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OperationStats {
    pub validation_calls: u64,
    pub materializations: u64,
    pub segment_reversals: u64,
    pub seen_initializations: u64,
    pub normalizations: u64,
    pub incumbent_comparisons: u64,
    pub validation_nanos: u128,
    pub materialization_nanos: u128,
    pub reversal_nanos: u128,
    pub seen_initialization_nanos: u128,
    pub normalization_nanos: u128,
    pub comparison_nanos: u128,
}

fn add_count(slot: &mut u64, amount: u64, phase: Phase) -> Result<(), Failure> {
    *slot = slot
        .checked_add(amount)
        .ok_or_else(|| failure(phase, Cause::Arithmetic))?;
    Ok(())
}
fn add_nanos(slot: &mut u128, amount: u128, phase: Phase) -> Result<(), Failure> {
    *slot = slot
        .checked_add(amount)
        .ok_or_else(|| failure(phase, Cause::Arithmetic))?;
    Ok(())
}

pub struct WorkMeter {
    track: Track,
    limit: Option<u64>,
    used: u64,
    completed: u64,
    retired: u64,
    reserved: u64,
    used_by_event: [u64; 5],
    completed_by_event: [u64; 5],
    trace: CanonicalSha256,
    stats: OperationStats,
}

impl WorkMeter {
    pub fn new(track: Track) -> Self {
        let mut trace = CanonicalSha256::new();
        trace
            .update(b"SRE-WORK-v2-TRACE-v1\0")
            .expect("constant tag");
        Self {
            track,
            limit: (track == Track::Work).then_some(WORK_LIMIT),
            used: 0,
            completed: 0,
            retired: 0,
            reserved: 0,
            used_by_event: [0; 5],
            completed_by_event: [0; 5],
            trace,
            stats: OperationStats::default(),
        }
    }

    pub fn track(&self) -> Track {
        self.track
    }
    pub fn remaining(&self) -> Option<u64> {
        self.limit.map(|limit| limit - self.used)
    }
    pub fn stats(&self) -> OperationStats {
        self.stats
    }

    pub fn snapshot(&self) -> WorkSnapshot {
        assert_eq!(self.used, self.completed + self.retired + self.reserved);
        // The event stream already binds used/completed transitions. This fixed
        // final block also binds retirement and outstanding reservations.
        let mut trace = self.trace.clone();
        for value in [self.used, self.completed, self.retired, self.reserved] {
            trace
                .update(&value.to_le_bytes())
                .expect("32-byte snapshot allowance");
        }
        WorkSnapshot {
            used: self.used,
            completed: self.completed,
            retired: self.retired,
            currently_reserved: self.reserved,
            used_by_event: self.used_by_event,
            completed_by_event: self.completed_by_event,
            trace_sha256: trace.finish(),
        }
    }

    fn reserve(&mut self, plan: [u64; 5], phase: Phase) -> Result<Reservation<'_>, Failure> {
        let numeric = || failure(phase, Cause::Arithmetic);
        let amount = plan
            .iter()
            .try_fold(0_u64, |a, b| a.checked_add(*b))
            .ok_or_else(numeric)?;
        let used = self.used.checked_add(amount).ok_or_else(numeric)?;
        if self.limit.is_some_and(|limit| used > limit) {
            return Err(failure(phase, Cause::WorkLimit));
        }
        let reserved = self.reserved.checked_add(amount).ok_or_else(numeric)?;
        let mut by_event = self.used_by_event;
        let mut trace = self.trace.clone();
        for i in 0..5 {
            by_event[i] = by_event[i].checked_add(plan[i]).ok_or_else(numeric)?;
            if plan[i] != 0 {
                trace_record(&mut trace, 0, i, plan[i], phase)?;
            }
        }
        // Preserve room for the snapshot's final counters before publishing.
        let mut test = trace.clone();
        test.update(&[0; 32]).map_err(|_| numeric())?;
        self.used = used;
        self.reserved = reserved;
        self.used_by_event = by_event;
        self.trace = trace;
        Ok(Reservation {
            meter: self,
            remaining: plan,
            phase,
        })
    }

    pub fn neighbor_exam<T>(
        &mut self,
        clock: &mut impl Clock,
        examine: impl FnOnce() -> T,
    ) -> Result<T, Failure> {
        let mut r = self.reserve([1, 0, 0, 0, 0], Phase::Construction)?;
        timely(clock, Phase::Construction)?;
        let value = examine();
        r.complete(Event::NeighborExam)?;
        timely(clock, Phase::Construction)?;
        Ok(value)
    }
}

fn trace_record(
    trace: &mut CanonicalSha256,
    operation: u8,
    event: usize,
    amount: u64,
    phase: Phase,
) -> Result<(), Failure> {
    let mut bytes = [0_u8; 11];
    bytes[0] = operation;
    bytes[1] = event as u8;
    bytes[2] = phase as u8;
    bytes[3..].copy_from_slice(&amount.to_le_bytes());
    trace
        .update(&bytes)
        .map_err(|_| failure(phase, Cause::Arithmetic))
}

struct Reservation<'a> {
    meter: &'a mut WorkMeter,
    remaining: [u64; 5],
    phase: Phase,
}
impl Reservation<'_> {
    fn complete(&mut self, event: Event) -> Result<(), Failure> {
        let i = event as usize;
        if self.remaining[i] == 0 {
            return Err(failure(self.phase, Cause::Arithmetic));
        }
        let mut trace = self.meter.trace.clone();
        trace_record(&mut trace, 1, i, 1, self.phase)?;
        let mut test = trace.clone();
        test.update(&[0; 32])
            .map_err(|_| failure(self.phase, Cause::Arithmetic))?;
        self.meter.trace = trace;
        self.remaining[i] -= 1;
        self.meter.reserved -= 1;
        // Every completed/retired unit is drawn from previously charged used.
        self.meter.completed = self
            .meter
            .completed
            .checked_add(1)
            .expect("completed <= used");
        self.meter.completed_by_event[i] = self.meter.completed_by_event[i]
            .checked_add(1)
            .expect("completed <= event used");
        Ok(())
    }
}
impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        let left: u64 = self.remaining.iter().sum();
        self.meter.reserved -= left;
        self.meter.retired = self
            .meter
            .retired
            .checked_add(left)
            .expect("retired <= used");
    }
}

pub fn validation_units(n: usize) -> Option<u64> {
    u64::try_from(n).ok()?.checked_mul(2)?.checked_add(1)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProblemIdentity {
    costs: Digest,
    mapping: Digest,
}
impl ProblemIdentity {
    pub fn cost_sha256(self) -> Digest {
        self.costs
    }
    pub fn mapping_sha256(self) -> Digest {
        self.mapping
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CostDomain {
    Primary,
    ScaledSibling,
}

/// Immutable borrow pins the original cost table and supplied vertex mapping.
/// This common receipt layer admits synthetic n2..20 controls; population
/// membership and its n6/8/12/16/20 restriction are the generation gate's job.
pub struct AdmittedProblem<'a> {
    n: usize,
    costs: &'a [u64],
    mapping: &'a [usize],
    identity: ProblemIdentity,
}
impl<'a> AdmittedProblem<'a> {
    pub fn new(
        n: usize,
        costs: &'a [u64],
        mapping: &'a [usize],
        domain: CostDomain,
    ) -> Result<Self, Failure> {
        let bad = || failure(Phase::Admission, Cause::Domain);
        if !(2..=MAX_CITIES).contains(&n)
            || n.checked_mul(n) != Some(costs.len())
            || mapping.len() != n
        {
            return Err(bad());
        }
        let mut seen = [false; MAX_CITIES];
        for &v in mapping {
            if v >= n || seen[v] {
                return Err(bad());
            }
            seen[v] = true;
        }
        let ceiling = match domain {
            CostDomain::Primary => 1_000_000,
            CostDomain::ScaledSibling => 3_000_000,
        };
        for a in 0..n {
            for b in 0..n {
                let c = costs[a * n + b];
                if (a == b && c != 0)
                    || (a != b && (c == 0 || c > ceiling || c != costs[b * n + a]))
                {
                    return Err(bad());
                }
            }
        }
        let max = *costs.iter().max().ok_or_else(bad)?;
        if (n as u64).checked_mul(max).is_none() {
            return Err(bad());
        }
        let mut ch = CanonicalSha256::new();
        ch.update(b"loomlab-r10-symmetric-costs-v1\0")
            .map_err(|_| bad())?;
        ch.update(&(n as u64).to_le_bytes()).map_err(|_| bad())?;
        for c in costs {
            ch.update(&c.to_le_bytes()).map_err(|_| bad())?;
        }
        let mut mh = CanonicalSha256::new();
        mh.update(b"SRE-G08-11-vertex-map-v1\0")
            .map_err(|_| bad())?;
        mh.update(&(n as u64).to_le_bytes()).map_err(|_| bad())?;
        for &v in mapping {
            mh.update(&(v as u64).to_le_bytes()).map_err(|_| bad())?;
        }
        Ok(Self {
            n,
            costs,
            mapping,
            identity: ProblemIdentity {
                costs: ch.finish(),
                mapping: mh.finish(),
            },
        })
    }
    pub fn n(&self) -> usize {
        self.n
    }
    pub fn identity(&self) -> ProblemIdentity {
        self.identity
    }
    pub fn costs(&self) -> &[u64] {
        self.costs
    }
    pub fn mapping(&self) -> &[usize] {
        self.mapping
    }
}

#[derive(Clone)]
pub struct ValidatedTour<'p, 'a> {
    problem: &'p AdmittedProblem<'a>,
    order: [usize; MAX_CITIES],
    normalized: [usize; MAX_CITIES],
    cost: u64,
}
impl ValidatedTour<'_, '_> {
    pub fn order(&self) -> &[usize] {
        &self.order[..self.problem.n]
    }
    pub fn normalized_order(&self) -> &[usize] {
        &self.normalized[..self.problem.n]
    }
    pub fn cost(&self) -> u64 {
        self.cost
    }
    pub fn identity(&self) -> ProblemIdentity {
        self.problem.identity
    }
}

enum TourSource<'r, 'p, 'a> {
    Canonical,
    Constructed(&'r [usize]),
    Reversal(&'r ValidatedTour<'p, 'a>, usize, usize),
}

fn normalize(order: &[usize; MAX_CITIES], n: usize) -> [usize; MAX_CITIES] {
    let zero = order[..n]
        .iter()
        .position(|&v| v == 0)
        .expect("validated permutation");
    let mut forward = [0; MAX_CITIES];
    let mut reverse = [0; MAX_CITIES];
    for i in 0..n {
        forward[i] = order[(zero + i) % n];
        reverse[i] = order[(zero + n - i) % n];
    }
    if forward[..n] <= reverse[..n] {
        forward
    } else {
        reverse
    }
}

fn validate<'p, 'a>(
    problem: &'p AdmittedProblem<'a>,
    expected: ProblemIdentity,
    source: TourSource<'_, 'p, 'a>,
    meter: &mut WorkMeter,
    clock: &mut impl Clock,
    phase: Phase,
    expected_cost: Option<u64>,
) -> Result<ValidatedTour<'p, 'a>, Failure> {
    let n = problem.n;
    let mut r = meter.reserve([0, 0, 1, n as u64, n as u64], phase)?;
    let started = Instant::now();
    let result = (|| {
        timely(clock, phase)?;
        let flags_start = Instant::now();
        let mut seen = [false; MAX_CITIES];
        add_count(&mut r.meter.stats.seen_initializations, 1, phase)?;
        add_nanos(
            &mut r.meter.stats.seen_initialization_nanos,
            flags_start.elapsed().as_nanos(),
            phase,
        )?;
        let shape = if expected != problem.identity {
            Err(failure(phase, Cause::Identity))
        } else if matches!(&source, TourSource::Constructed(order) if order.len() != n) {
            Err(failure(phase, Cause::TourLength))
        } else {
            Ok(())
        };
        r.complete(Event::TourShape)?;
        shape?;
        let materialize_start = Instant::now();
        let mut order = [0; MAX_CITIES];
        match source {
            TourSource::Canonical => {
                for (i, v) in order[..n].iter_mut().enumerate() {
                    *v = i;
                }
            }
            TourSource::Constructed(vertices) => order[..n].copy_from_slice(vertices),
            TourSource::Reversal(current, i, j) => {
                order = current.order;
                let reversed = Instant::now();
                order[i + 1..=j].reverse();
                add_count(&mut r.meter.stats.segment_reversals, 1, phase)?;
                add_nanos(
                    &mut r.meter.stats.reversal_nanos,
                    reversed.elapsed().as_nanos(),
                    phase,
                )?;
            }
        }
        add_count(&mut r.meter.stats.materializations, 1, phase)?;
        add_nanos(
            &mut r.meter.stats.materialization_nanos,
            materialize_start.elapsed().as_nanos(),
            phase,
        )?;
        for &v in &order[..n] {
            timely(clock, phase)?;
            let valid = v < n && !seen[v];
            if valid {
                seen[v] = true;
            }
            r.complete(Event::VertexCheck)?;
            if !valid {
                return Err(failure(phase, Cause::Vertex));
            }
        }
        let mut cost = 0_u64;
        for i in 0..n {
            timely(clock, phase)?;
            let a = order[i];
            let b = order[(i + 1) % n];
            let next = if a == b {
                Err(failure(phase, Cause::ClosingEdge))
            } else {
                cost.checked_add(problem.costs[a * n + b])
                    .ok_or_else(|| failure(phase, Cause::CostOverflow))
            };
            r.complete(Event::RecostEdge)?;
            cost = next?;
        }
        if expected_cost.is_some_and(|value| cost != value) {
            return Err(failure(phase, Cause::DeltaContradiction));
        }
        let normalization_start = Instant::now();
        let normalized = normalize(&order, n);
        add_count(&mut r.meter.stats.normalizations, 1, phase)?;
        add_nanos(
            &mut r.meter.stats.normalization_nanos,
            normalization_start.elapsed().as_nanos(),
            phase,
        )?;
        timely(clock, phase)?;
        Ok(ValidatedTour {
            problem,
            order,
            normalized,
            cost,
        })
    })();
    let stats_result = add_count(&mut r.meter.stats.validation_calls, 1, phase).and_then(|()| {
        add_nanos(
            &mut r.meter.stats.validation_nanos,
            started.elapsed().as_nanos(),
            phase,
        )
    });
    match (result, stats_result) {
        (Err(f), _) if f.action == Action::GlobalStop => Err(f),
        (_, Err(f)) => Err(f),
        (value, Ok(())) => value,
    }
}

fn delta(
    problem: &AdmittedProblem<'_>,
    current: &ValidatedTour<'_, '_>,
    i: usize,
    j: usize,
    meter: &mut WorkMeter,
    clock: &mut impl Clock,
) -> Result<i128, Failure> {
    let phase = Phase::Delta;
    if current.identity() != problem.identity {
        return Err(failure(phase, Cause::Identity));
    }
    if i >= j || j >= problem.n || j == i + 1 || (i == 0 && j == problem.n - 1) {
        return Err(failure(phase, Cause::InvalidMove));
    }
    let mut r = meter.reserve([0, 1, 0, 0, 0], phase)?;
    timely(clock, phase)?;
    let n = problem.n;
    let a = current.order[i];
    let b = current.order[i + 1];
    let c = current.order[j];
    let d = current.order[(j + 1) % n];
    let value = i128::from(problem.costs[a * n + c])
        .checked_add(i128::from(problem.costs[b * n + d]))
        .and_then(|v| v.checked_sub(i128::from(problem.costs[a * n + b])))
        .and_then(|v| v.checked_sub(i128::from(problem.costs[c * n + d])));
    r.complete(Event::DeltaTrial)?;
    timely(clock, phase)?;
    value.ok_or_else(|| failure(phase, Cause::Arithmetic))
}

pub struct SearchSession<'p, 'a> {
    problem: &'p AdmittedProblem<'a>,
    meter: WorkMeter,
    current: Option<ValidatedTour<'p, 'a>>,
    incumbent: Option<ValidatedTour<'p, 'a>>,
    terminal: Option<Failure>,
    prior_failure: Option<Failure>,
}

impl<'p, 'a> SearchSession<'p, 'a> {
    pub fn new(problem: &'p AdmittedProblem<'a>, track: Track) -> Self {
        Self {
            problem,
            meter: WorkMeter::new(track),
            current: None,
            incumbent: None,
            terminal: None,
            prior_failure: None,
        }
    }
    pub fn track(&self) -> Track {
        self.meter.track()
    }
    pub fn work(&self) -> WorkSnapshot {
        self.meter.snapshot()
    }
    pub fn stats(&self) -> OperationStats {
        self.meter.stats()
    }
    pub fn terminal(&self) -> Option<Failure> {
        self.terminal
    }
    pub fn prior_failure(&self) -> Option<Failure> {
        self.prior_failure
    }
    pub fn current(&self) -> Option<&ValidatedTour<'p, 'a>> {
        if self
            .terminal
            .is_some_and(|f| f.action != Action::ReturnValidatedIncumbent)
        {
            None
        } else {
            self.current.as_ref()
        }
    }
    pub fn incumbent(&self) -> Option<&ValidatedTour<'p, 'a>> {
        if self
            .terminal
            .is_some_and(|f| f.action != Action::ReturnValidatedIncumbent)
        {
            None
        } else {
            self.incumbent.as_ref()
        }
    }
    fn stop<T>(&mut self, f: Failure) -> Result<T, Failure> {
        if self.terminal.is_none()
            || (f.action == Action::GlobalStop
                && self
                    .terminal
                    .is_some_and(|old| old.action != Action::GlobalStop))
        {
            self.prior_failure = self.terminal;
            self.terminal = Some(f);
        }
        Err(self.terminal.expect("terminal set"))
    }
    /// An integrity incident can override an earlier local cutoff, retaining it.
    pub fn quarantine(&mut self, phase: Phase, cause: Cause) -> Failure {
        let f = Failure {
            phase,
            cause,
            action: Action::GlobalStop,
        };
        let _ = self.stop::<()>(f);
        self.terminal.expect("quarantined")
    }
    fn active(&self, phase: Phase, initialized: bool) -> Result<(), Failure> {
        if let Some(f) = self.terminal {
            return Err(f);
        }
        if initialized && self.current.is_none() {
            return Err(failure(phase, Cause::NotInitialized));
        }
        Ok(())
    }
    fn adopt(
        &mut self,
        receipt: ValidatedTour<'p, 'a>,
        clock: &mut impl Clock,
        phase: Phase,
    ) -> Result<(), Failure> {
        let start = Instant::now();
        add_count(&mut self.meter.stats.incumbent_comparisons, 1, phase)?;
        let best = self.incumbent.as_ref().is_none_or(|old| {
            receipt.cost < old.cost
                || (receipt.cost == old.cost && receipt.normalized_order() < old.normalized_order())
        });
        add_nanos(
            &mut self.meter.stats.comparison_nanos,
            start.elapsed().as_nanos(),
            phase,
        )?;
        timely(clock, phase)?;
        if best {
            self.incumbent = Some(receipt.clone());
        }
        self.current = Some(receipt);
        Ok(())
    }
    pub fn initialize(&mut self, clock: &mut impl Clock) -> Result<(), Failure> {
        if let Err(f) = self.active(Phase::CanonicalFallback, false) {
            return self.stop(f);
        }
        if self.current.is_some() {
            return self.stop(failure(Phase::CanonicalFallback, Cause::NotInitialized));
        }
        let result = validate(
            self.problem,
            self.problem.identity,
            TourSource::Canonical,
            &mut self.meter,
            clock,
            Phase::CanonicalFallback,
            None,
        )
        .and_then(|r| self.adopt(r, clock, Phase::CanonicalFallback));
        match result {
            Ok(()) => Ok(()),
            Err(f) => self.stop(f),
        }
    }
    pub fn neighbor_exam<T>(
        &mut self,
        clock: &mut impl Clock,
        examine: impl FnOnce() -> T,
    ) -> Result<T, Failure> {
        if let Err(f) = self.active(Phase::Construction, true) {
            return self.stop(f);
        }
        match self.meter.neighbor_exam(clock, examine) {
            Ok(v) => Ok(v),
            Err(f) => self.stop(f),
        }
    }
    pub fn admit_constructed(
        &mut self,
        expected: ProblemIdentity,
        vertices: &[usize],
        clock: &mut impl Clock,
    ) -> Result<(), Failure> {
        if let Err(f) = self.active(Phase::Construction, true) {
            return self.stop(f);
        }
        let result = validate(
            self.problem,
            expected,
            TourSource::Constructed(vertices),
            &mut self.meter,
            clock,
            Phase::Construction,
            None,
        )
        .and_then(|r| self.adopt(r, clock, Phase::Construction));
        match result {
            Ok(()) => Ok(()),
            Err(f) => self.stop(f),
        }
    }
    pub fn try_two_opt(
        &mut self,
        i: usize,
        j: usize,
        clock: &mut impl Clock,
    ) -> Result<bool, Failure> {
        if let Err(f) = self.active(Phase::Delta, true) {
            return self.stop(f);
        }
        let result = (|| {
            let current = self.current.as_ref().expect("initialized");
            let change = delta(self.problem, current, i, j, &mut self.meter, clock)?;
            if change >= 0 {
                return Ok(false);
            }
            let expected = i128::from(current.cost)
                .checked_add(change)
                .and_then(|v| u64::try_from(v).ok())
                .ok_or_else(|| failure(Phase::MoveValidation, Cause::Arithmetic))?;
            let receipt = validate(
                self.problem,
                self.problem.identity,
                TourSource::Reversal(current, i, j),
                &mut self.meter,
                clock,
                Phase::MoveValidation,
                Some(expected),
            )?;
            self.adopt(receipt, clock, Phase::MoveValidation)?;
            Ok(true)
        })();
        match result {
            Ok(v) => Ok(v),
            Err(f) => self.stop(f),
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) mod g09_05;
