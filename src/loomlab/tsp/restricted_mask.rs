//! PROPOSED: R10 whole-optimal-tour survival on original symmetric u64 costs.
//!
//! The global optimum is an independently supplied, complete exact result.
//! This evaluator binds its original table, solves the restricted problem, and
//! distinguishes 1, 0, UNKNOWN, and correctness STOP. It grants no gate approval.

mod sha256;
#[cfg(test)]
mod tests;

use std::fmt;
use std::mem::size_of;
use std::time::{Duration, Instant};

pub const RESTRICTED_MASK_VERSION: u32 = 1;
/// First-study engineering profile, not a mathematical recurrence limit.
pub const RESTRICTED_MASK_MAX_CITIES: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Digest(pub [u8; 32]);

impl fmt::Display for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct OriginalCosts<'a> {
    pub n: usize,
    pub row_major: &'a [u64],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputIdentity {
    pub evaluator_version: u32,
    pub costs: Digest,
    pub mask: Digest,
}

/// The caller must obtain cost from an independent successful exact teacher.
/// evidence is retained provenance, not an authenticated proof of optimality.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OptimumReference {
    pub costs: Digest,
    pub cost: u64,
    pub evidence: Digest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub max_table_bytes: usize,
    pub max_work: u64,
    /// Cooperative watchdog, including identity and cleanup. Allocator calls
    /// and one bounded input-validation phase cannot be interrupted here.
    pub time_limit: Option<Duration>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resources {
    pub states: usize,
    pub cells: usize,
    pub bytes_per_cell: usize,
    pub table_bytes: usize,
    pub witness_payload_bytes: usize,
    pub predecessor_visits: u64,
    /// Conservative bound on explicitly metered DP work, not CPU instructions.
    pub work_bound: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Admission,
    Allocation,
    DynamicProgram,
    Closing,
    Witness,
    Complete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnknownReason {
    UnsupportedSize,
    InvalidCosts,
    InvalidMask,
    MissingGlobalOptimum,
    ResourceLimit,
    AllocationFailed,
    WorkLimit,
    Timeout,
    CostOverflow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopReason {
    OptimumIdentityMismatch,
    RestrictedBelowGlobal { restricted: u64, global: u64 },
    InvalidWitness,
    InvalidPredecessor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Survival {
    One,
    ZeroNoTour,
    ZeroHigherCost,
    Unknown(UnknownReason),
    CorrectnessStop(StopReason),
}

impl Survival {
    pub fn value(self) -> Option<u8> {
        match self {
            Self::One => Some(1),
            Self::ZeroNoTour | Self::ZeroHigherCost => Some(0),
            Self::Unknown(_) | Self::CorrectnessStop(_) => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evaluation {
    pub survival: Survival,
    pub identity: Option<InputIdentity>,
    pub global: Option<OptimumReference>,
    pub restricted_cost: Option<u64>,
    /// Original vertex IDs, start zero, each vertex once; closure is implicit.
    pub witness: Option<Vec<usize>>,
    pub complete_dp: bool,
    pub resources: Option<Resources>,
    pub work: u64,
    pub phase: Phase,
    pub elapsed: Duration,
}

#[derive(Clone, Copy, Default)]
#[repr(C)]
struct Cell {
    cost: u64,
    parent: u8,
    reachable: bool,
}

enum Failure {
    Unknown(UnknownReason),
    Stop(StopReason),
}
impl From<UnknownReason> for Failure {
    fn from(reason: UnknownReason) -> Self {
        Self::Unknown(reason)
    }
}
type RunResult<T> = Result<T, Failure>;

struct Meter {
    started: Instant,
    limits: Limits,
    work: u64,
    phase: Phase,
}

impl Meter {
    fn time(&self) -> RunResult<()> {
        if self
            .limits
            .time_limit
            .is_some_and(|cap| self.started.elapsed() >= cap)
        {
            Err(UnknownReason::Timeout.into())
        } else {
            Ok(())
        }
    }
    fn add(&mut self, units: u64) -> RunResult<()> {
        let next = self
            .work
            .checked_add(units)
            .ok_or(UnknownReason::WorkLimit)?;
        if next > self.limits.max_work {
            return Err(UnknownReason::WorkLimit.into());
        }
        self.work = next;
        if units > 1 || self.work & 1023 == 0 {
            self.time()?;
        }
        Ok(())
    }
}

pub fn restricted_mask_resources(n: usize) -> Result<Resources, UnknownReason> {
    if !(2..=RESTRICTED_MASK_MAX_CITIES).contains(&n) {
        return Err(UnknownReason::UnsupportedSize);
    }
    let states = 1_usize
        .checked_shl((n - 1) as u32)
        .ok_or(UnknownReason::ResourceLimit)?;
    let cells = states.checked_mul(n).ok_or(UnknownReason::ResourceLimit)?;
    let table_bytes = cells
        .checked_mul(size_of::<Cell>())
        .ok_or(UnknownReason::ResourceLimit)?;
    let witness_payload_bytes = n
        .checked_mul(size_of::<usize>())
        .ok_or(UnknownReason::ResourceLimit)?;
    let m = (n - 1) as u64;
    let predecessor_visits = if n == 2 {
        0
    } else {
        m.checked_mul(m - 1)
            .and_then(|v| v.checked_mul(1_u64 << (n - 3)))
            .ok_or(UnknownReason::ResourceLimit)?
    };
    let ends = m
        .checked_mul(1_u64 << (n - 2))
        .ok_or(UnknownReason::ResourceLimit)?;
    let work_bound = u64::try_from(cells)
        .ok()
        .and_then(|v| v.checked_add(states as u64))
        .and_then(|v| v.checked_add(ends))
        .and_then(|v| v.checked_add(predecessor_visits))
        .and_then(|v| v.checked_add(10 * n as u64 + 4 * n as u64 * n as u64))
        .ok_or(UnknownReason::ResourceLimit)?;
    Ok(Resources {
        states,
        cells,
        bytes_per_cell: size_of::<Cell>(),
        table_bytes,
        witness_payload_bytes,
        predecessor_visits,
        work_bound,
    })
}

fn valid_costs(table: OriginalCosts<'_>) -> Result<(), UnknownReason> {
    let n = table.n;
    restricted_mask_resources(n)?;
    if n.checked_mul(n) != Some(table.row_major.len()) {
        return Err(UnknownReason::InvalidCosts);
    }
    for a in 0..n {
        if table.row_major[a * n + a] != 0 {
            return Err(UnknownReason::InvalidCosts);
        }
        for b in a + 1..n {
            if table.row_major[a * n + b] != table.row_major[b * n + a] {
                return Err(UnknownReason::InvalidCosts);
            }
        }
    }
    Ok(())
}

/// SHA-256 of the versioned canonical original-cost encoding. This binds bytes,
/// not truth of an independently supplied optimality result.
pub fn original_costs_digest(table: OriginalCosts<'_>) -> Result<Digest, UnknownReason> {
    valid_costs(table)?;
    let mut hash = sha256::Sha256::new();
    hash.update(b"loomlab-r10-symmetric-costs-v1\0");
    hash.update(&(table.n as u64).to_le_bytes());
    for cost in table.row_major {
        hash.update(&cost.to_le_bytes());
    }
    Ok(Digest(hash.finish()))
}

fn identity(table: OriginalCosts<'_>, allowed: &[bool]) -> Result<InputIdentity, UnknownReason> {
    let costs = original_costs_digest(table)?;
    let n = table.n;
    if allowed.len() != n * n {
        return Err(UnknownReason::InvalidMask);
    }
    for a in 0..n {
        if allowed[a * n + a] {
            return Err(UnknownReason::InvalidMask);
        }
        for b in a + 1..n {
            if allowed[a * n + b] != allowed[b * n + a] {
                return Err(UnknownReason::InvalidMask);
            }
        }
    }
    let mut hash = sha256::Sha256::new();
    hash.update(b"loomlab-r10-symmetric-mask-v1\0");
    hash.update(&(n as u64).to_le_bytes());
    for &bit in allowed {
        hash.update(&[u8::from(bit)]);
    }
    Ok(InputIdentity {
        evaluator_version: RESTRICTED_MASK_VERSION,
        costs,
        mask: Digest(hash.finish()),
    })
}

fn calculate(
    table: OriginalCosts<'_>,
    allowed: &[bool],
    resources: Resources,
    meter: &mut Meter,
) -> RunResult<Option<(u64, Vec<usize>)>> {
    let n = table.n;
    meter.phase = Phase::Allocation;
    meter.time()?;
    if resources.table_bytes > meter.limits.max_table_bytes {
        return Err(UnknownReason::ResourceLimit.into());
    }
    meter.add(resources.cells as u64)?;
    let mut cells = Vec::new();
    cells
        .try_reserve_exact(resources.cells)
        .map_err(|_| UnknownReason::AllocationFailed)?;
    cells.resize(resources.cells, Cell::default());
    meter.time()?;
    for city in 1..n {
        meter.add(1)?;
        if allowed[city] {
            cells[(1 << (city - 1)) * n + city] = Cell {
                cost: table.row_major[city],
                parent: 0,
                reachable: true,
            };
        }
    }
    meter.phase = Phase::DynamicProgram;
    for mask in 1..resources.states {
        meter.add(1)?;
        let mut ends = mask;
        while ends != 0 {
            meter.add(1)?;
            let bit = 1_usize << ends.trailing_zeros();
            ends ^= bit;
            if mask == bit {
                continue;
            }
            let last = bit.trailing_zeros() as usize + 1;
            let previous_mask = mask ^ bit;
            let mut predecessors = previous_mask;
            let mut best = Cell::default();
            while predecessors != 0 {
                meter.add(1)?;
                let previous_bit = 1_usize << predecessors.trailing_zeros();
                predecessors ^= previous_bit;
                let previous = previous_bit.trailing_zeros() as usize + 1;
                if !allowed[previous * n + last] {
                    continue;
                }
                let prefix = cells[previous_mask * n + previous];
                if !prefix.reachable {
                    continue;
                }
                let candidate = prefix
                    .cost
                    .checked_add(table.row_major[previous * n + last])
                    .ok_or(UnknownReason::CostOverflow)?;
                if !best.reachable || candidate < best.cost {
                    best = Cell {
                        cost: candidate,
                        parent: previous as u8,
                        reachable: true,
                    };
                }
            }
            cells[mask * n + last] = best;
        }
    }
    meter.phase = Phase::Closing;
    meter.time()?;
    let full = resources.states - 1;
    let mut best: Option<(u64, usize)> = None;
    for last in 1..n {
        meter.add(1)?;
        let path = cells[full * n + last];
        if !path.reachable || !allowed[last * n] {
            continue;
        }
        let total = path
            .cost
            .checked_add(table.row_major[last * n])
            .ok_or(UnknownReason::CostOverflow)?;
        if best.is_none_or(|(cost, _)| total < cost) {
            best = Some((total, last));
        }
    }
    let Some((cost, mut last)) = best else {
        meter.time()?;
        return Ok(None);
    };
    meter.phase = Phase::Witness;
    let mut tour = Vec::new();
    tour.try_reserve_exact(n)
        .map_err(|_| UnknownReason::AllocationFailed)?;
    let mut mask = full;
    while mask != 0 {
        meter.add(1)?;
        if last == 0 || last >= n || mask & (1 << (last - 1)) == 0 {
            return Err(Failure::Stop(StopReason::InvalidPredecessor));
        }
        tour.push(last);
        let cell = cells[mask * n + last];
        if !cell.reachable {
            return Err(Failure::Stop(StopReason::InvalidPredecessor));
        }
        mask ^= 1 << (last - 1);
        last = usize::from(cell.parent);
    }
    if last != 0 {
        return Err(Failure::Stop(StopReason::InvalidPredecessor));
    }
    tour.push(0);
    tour.reverse();
    let mut seen = [false; RESTRICTED_MASK_MAX_CITIES];
    let mut recost = 0_u64;
    if tour.len() != n || tour[0] != 0 {
        return Err(Failure::Stop(StopReason::InvalidWitness));
    }
    for i in 0..n {
        meter.add(1)?;
        let a = tour[i];
        let b = tour[(i + 1) % n];
        if a >= n || b >= n || seen[a] || !allowed[a * n + b] {
            return Err(Failure::Stop(StopReason::InvalidWitness));
        }
        seen[a] = true;
        recost = recost
            .checked_add(table.row_major[a * n + b])
            .ok_or(UnknownReason::CostOverflow)?;
    }
    if recost != cost {
        return Err(Failure::Stop(StopReason::InvalidWitness));
    }
    meter.time()?;
    Ok(Some((cost, tour)))
}

/// Evaluate the full restricted recurrence, never a candidate-list heuristic.
/// Valid admitted input identities are retained even on resource/numeric UNKNOWN.
/// Caller must quarantine the affected snapshot on CorrectnessStop.
pub fn evaluate_restricted_mask(
    table: OriginalCosts<'_>,
    allowed: &[bool],
    global: Option<OptimumReference>,
    limits: Limits,
) -> Evaluation {
    let started = Instant::now();
    let mut meter = Meter {
        started,
        limits,
        work: 0,
        phase: Phase::Admission,
    };
    let mut report = Evaluation {
        survival: Survival::Unknown(UnknownReason::InvalidCosts),
        identity: None,
        global,
        restricted_cost: None,
        witness: None,
        complete_dp: false,
        resources: None,
        work: 0,
        phase: Phase::Admission,
        elapsed: Duration::ZERO,
    };
    let result = (|| -> RunResult<Option<(u64, Vec<usize>)>> {
        let bound = identity(table, allowed)?;
        report.identity = Some(bound);
        let resources = restricted_mask_resources(table.n)?;
        report.resources = Some(resources);
        let reference = global.ok_or(UnknownReason::MissingGlobalOptimum)?;
        if reference.costs != bound.costs {
            return Err(Failure::Stop(StopReason::OptimumIdentityMismatch));
        }
        meter.time()?;
        calculate(table, allowed, resources, &mut meter)
    })();
    match result {
        Ok(None) => {
            report.survival = Survival::ZeroNoTour;
            report.complete_dp = true;
            meter.phase = Phase::Complete;
        }
        Ok(Some((cost, witness))) => {
            report.restricted_cost = Some(cost);
            report.witness = Some(witness);
            report.complete_dp = true;
            let global = global
                .expect("successful calculation requires a global reference")
                .cost;
            report.survival = if cost == global {
                Survival::One
            } else if cost > global {
                Survival::ZeroHigherCost
            } else {
                Survival::CorrectnessStop(StopReason::RestrictedBelowGlobal {
                    restricted: cost,
                    global,
                })
            };
            meter.phase = Phase::Complete;
        }
        Err(Failure::Unknown(reason)) => report.survival = Survival::Unknown(reason),
        Err(Failure::Stop(reason)) => report.survival = Survival::CorrectnessStop(reason),
    }
    // calculate's entire DP storage has been dropped, including on failures.
    report.work = meter.work;
    report.phase = meter.phase;
    report.elapsed = started.elapsed();
    // Cleanup belongs to the watchdog too. Keep a completed valid witness, but
    // no 0/1 result, if cleanup finished after its cooperative deadline.
    if matches!(
        report.survival,
        Survival::One | Survival::ZeroNoTour | Survival::ZeroHigherCost
    ) && limits.time_limit.is_some_and(|cap| report.elapsed >= cap)
    {
        report.survival = Survival::Unknown(UnknownReason::Timeout);
    }
    report
}
