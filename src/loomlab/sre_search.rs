//! PROPOSED: Registered R25 construction and symmetric first-improvement 2-opt.
//! Initialize the counted fallback before computing guidance, under the same
//! deployment clock. This core has no labels, fitting, or process controller.
//! WORK-v2 and immutable original-cost receipts live in sre_search_work.

use super::sre_search_work::{
    Action, AdmittedProblem, Cause, Clock, Failure, MAX_CITIES, OperationStats, Phase,
    ProblemIdentity, SearchSession, StopSignal, ValidatedTour, WorkSnapshot,
};
use super::sre_study_identity::{
    Digest, Track, random_move_priority, random_pair_priority, start_priority,
};
use std::time::Instant;

pub const RESTARTS: usize = 10;
pub const CANDIDATE_K: usize = 4;
const MAX_PAIRS: usize = MAX_CITIES * (MAX_CITIES - 3) / 2;

/// Ranked rows are the complete, method-specific R19 order, with ID tie breaks
/// already applied by the scoring adapter. No scores or labels enter this core.
/// NONE and RANDOM construct their own rows and override move ordering.
pub enum Guidance<'r> {
    None,
    Random,
    Ranked {
        identity: ProblemIdentity,
        rows: &'r [Vec<usize>],
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Ranked,
    None,
    Random,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchStats {
    pub starts_hashed: u64,
    pub start_schedule: [usize; RESTARTS],
    pub rows_checked: u64,
    pub row_entries_checked: u64,
    pub row_sorts: u64,
    pub random_row_hashes: u64,
    pub union_k4_edges: u64,
    pub restarts_started: u64,
    pub construction_fallbacks: u64,
    pub completed_constructions: u64,
    pub pair_passes: u64,
    pub pairs_enumerated: u64,
    pub pair_sorts: u64,
    pub random_move_hashes: u64,
    pub accepted_moves: u64,
    pub exhausted_passes: u64,
    pub ordering_nanos: u128,
    pub schedule_nanos: u128,
    pub construction_nanos: u128,
    pub pair_ordering_nanos: u128,
    pub search_nanos: u128,
}

fn integrity(phase: Phase, cause: Cause) -> Failure {
    Failure {
        phase,
        cause,
        action: Action::GlobalStop,
    }
}

fn bump(value: &mut u64, amount: u64) -> Result<(), Failure> {
    *value = value
        .checked_add(amount)
        .ok_or_else(|| integrity(Phase::Admission, Cause::Arithmetic))?;
    Ok(())
}

fn add_time(value: &mut u128, start: Instant) -> Result<(), Failure> {
    *value = value
        .checked_add(start.elapsed().as_nanos())
        .ok_or_else(|| integrity(Phase::Admission, Cause::Arithmetic))?;
    Ok(())
}

fn checkpoint(clock: &mut impl Clock, phase: Phase) -> Result<(), Failure> {
    match clock.stop() {
        None => Ok(()),
        Some(signal) => Err(Failure {
            phase,
            cause: match signal {
                StopSignal::Deadline => Cause::Deadline,
                StopSignal::Cancelled => Cause::Cancelled,
            },
            action: Action::ReturnValidatedIncumbent,
        }),
    }
}

struct OrderedRows {
    mode: Mode,
    rows: [[usize; MAX_CITIES - 1]; MAX_CITIES],
    ranks: [[u8; MAX_CITIES]; MAX_CITIES],
    union: [[bool; MAX_CITIES]; MAX_CITIES],
}

impl OrderedRows {
    fn prepare(
        problem: &AdmittedProblem<'_>,
        base_id: &str,
        guidance: Guidance<'_>,
        stats: &mut SearchStats,
        clock: &mut impl Clock,
    ) -> Result<Self, Failure> {
        let started = Instant::now();
        let result = (|| {
            let n = problem.n();
            let mode = match &guidance {
                Guidance::None => Mode::None,
                Guidance::Random => Mode::Random,
                Guidance::Ranked { identity, rows } => {
                    if *identity != problem.identity() {
                        return Err(integrity(Phase::Admission, Cause::Identity));
                    }
                    if rows.len() != n {
                        return Err(integrity(Phase::Admission, Cause::Domain));
                    }
                    Mode::Ranked
                }
            };
            let mut out = Self {
                mode,
                rows: [[0; MAX_CITIES - 1]; MAX_CITIES],
                ranks: [[0; MAX_CITIES]; MAX_CITIES],
                union: [[false; MAX_CITIES]; MAX_CITIES],
            };
            for u in 0..n {
                checkpoint(clock, Phase::Construction)?;
                let row = &mut out.rows[u][..n - 1];
                match &guidance {
                    Guidance::Ranked { rows, .. } => {
                        if rows[u].len() != n - 1 {
                            return Err(integrity(Phase::Admission, Cause::Domain));
                        }
                        row.copy_from_slice(&rows[u]);
                    }
                    Guidance::None | Guidance::Random => {
                        let mut p = 0;
                        for v in 0..n {
                            if u != v {
                                row[p] = v;
                                p += 1;
                            }
                        }
                        if mode == Mode::Random {
                            let mut keys = [[0; 32]; MAX_CITIES];
                            for &v in row.iter() {
                                checkpoint(clock, Phase::Construction)?;
                                keys[v] =
                                    random_pair_priority(base_id, u.min(v) as u64, u.max(v) as u64)
                                        .map_err(|_| {
                                            integrity(Phase::Admission, Cause::Identity)
                                        })?;
                                bump(&mut stats.random_row_hashes, 1)?;
                            }
                            row.sort_unstable_by_key(|&v| (keys[v], v));
                            bump(&mut stats.row_sorts, 1)?;
                        }
                    }
                }
                let mut seen = [false; MAX_CITIES];
                for (pos, &v) in row.iter().enumerate() {
                    checkpoint(clock, Phase::Construction)?;
                    if v >= n || v == u || seen[v] {
                        return Err(integrity(Phase::Admission, Cause::Vertex));
                    }
                    seen[v] = true;
                    out.ranks[u][v] = (pos + 1) as u8;
                    bump(&mut stats.row_entries_checked, 1)?;
                }
                bump(&mut stats.rows_checked, 1)?;
            }
            for u in 0..n {
                for &v in &out.rows[u][..CANDIDATE_K.min(n - 1)] {
                    out.union[u][v] = true;
                    out.union[v][u] = true;
                }
            }
            for u in 0..n {
                for v in u + 1..n {
                    if out.union[u][v] {
                        bump(&mut stats.union_k4_edges, 1)?;
                    }
                }
            }
            checkpoint(clock, Phase::Construction)?;
            Ok(out)
        })();
        let timing = add_time(&mut stats.ordering_nanos, started);
        result.and_then(|value| timing.map(|()| value))
    }
}

fn starts(
    n: usize,
    base_id: &str,
    stats: &mut SearchStats,
    clock: &mut impl Clock,
) -> Result<[usize; RESTARTS], Failure> {
    let started = Instant::now();
    let result = (|| {
        let mut keys = [[0; 32]; MAX_CITIES];
        let mut order = [0; MAX_CITIES];
        for v in 0..n {
            checkpoint(clock, Phase::Construction)?;
            keys[v] = start_priority(base_id, v as u64)
                .map_err(|_| integrity(Phase::Admission, Cause::Identity))?;
            order[v] = v;
            bump(&mut stats.starts_hashed, 1)?;
        }
        order[..n].sort_unstable_by_key(|&v| (keys[v], v));
        let schedule = std::array::from_fn(|i| order[i % n]);
        checkpoint(clock, Phase::Construction)?;
        stats.start_schedule = schedule;
        Ok(schedule)
    })();
    let timing = add_time(&mut stats.schedule_nanos, started);
    result.and_then(|value| timing.map(|()| value))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Pair {
    i: usize,
    j: usize,
    added_candidates: u8,
    rank_sum: u16,
    random_key: Digest,
}

fn pairs(
    order: &[usize],
    rows: &OrderedRows,
    base_id: &str,
    restart: u64,
    pass: u64,
    stats: &mut SearchStats,
    clock: &mut impl Clock,
) -> Result<([Pair; MAX_PAIRS], usize), Failure> {
    let started = Instant::now();
    let result = (|| {
        let n = order.len();
        let mut out = [Pair::default(); MAX_PAIRS];
        let mut count = 0;
        bump(&mut stats.pair_passes, 1)?;
        for i in 0..n {
            for j in i + 2..n {
                if i == 0 && j == n - 1 {
                    continue;
                }
                checkpoint(clock, Phase::Delta)?;
                let a = order[i];
                let b = order[i + 1];
                let c = order[j];
                let d = order[(j + 1) % n];
                let added_candidates = u8::from(rows.union[a][c]) + u8::from(rows.union[b][d]);
                let rank_sum = u16::from(rows.ranks[a][c])
                    + u16::from(rows.ranks[c][a])
                    + u16::from(rows.ranks[b][d])
                    + u16::from(rows.ranks[d][b]);
                let random_key = if rows.mode == Mode::Random {
                    bump(&mut stats.random_move_hashes, 1)?;
                    random_move_priority(base_id, restart, pass, i as u64, j as u64)
                        .map_err(|_| integrity(Phase::Delta, Cause::Identity))?
                } else {
                    [0; 32]
                };
                out[count] = Pair {
                    i,
                    j,
                    added_candidates,
                    rank_sum,
                    random_key,
                };
                count += 1;
                bump(&mut stats.pairs_enumerated, 1)?;
            }
        }
        match rows.mode {
            Mode::None => {} // Enumeration is already lexicographic (i,j).
            Mode::Random => {
                out[..count].sort_unstable_by_key(|p| (p.random_key, p.i, p.j));
                bump(&mut stats.pair_sorts, 1)?;
            }
            Mode::Ranked => {
                out[..count]
                    .sort_unstable_by_key(|p| (2 - p.added_candidates, p.rank_sum, p.i, p.j));
                bump(&mut stats.pair_sorts, 1)?;
            }
        }
        checkpoint(clock, Phase::Delta)?;
        Ok((out, count))
    })();
    let timing = add_time(&mut stats.pair_ordering_nanos, started);
    result.and_then(|value| timing.map(|()| value))
}

/// The session is private: no controller can bypass this core's terminal state.
/// Caller-provided clocks and prepared score rows remain integration custody
/// obligations. This bounded core does not authenticate study population IDs.
pub struct SearchCore<'p, 'a> {
    problem: &'p AdmittedProblem<'a>,
    session: SearchSession<'p, 'a>,
    terminal: Option<Failure>,
    searched: bool,
    stats: SearchStats,
}

impl<'p, 'a> SearchCore<'p, 'a> {
    pub fn new(problem: &'p AdmittedProblem<'a>, track: Track) -> Self {
        Self {
            problem,
            session: SearchSession::new(problem, track),
            terminal: None,
            searched: false,
            stats: SearchStats::default(),
        }
    }

    fn finish<T>(&mut self, result: Result<T, Failure>) -> Result<T, Failure> {
        match result {
            Ok(value) => Ok(value),
            Err(f) => {
                if f.action == Action::GlobalStop {
                    self.session.quarantine(f.phase, f.cause);
                }
                self.terminal = Some(f);
                Err(f)
            }
        }
    }

    /// Must be called inside the total timer, before feature extraction. On
    /// failure, no free or prevalidated fallback is supplied.
    pub fn initialize(&mut self, clock: &mut impl Clock) -> Result<(), Failure> {
        if let Some(f) = self.terminal {
            return Err(f);
        }
        let result = self.session.initialize(clock);
        self.finish(result)
    }

    pub fn terminal(&self) -> Option<Failure> {
        self.terminal.or(self.session.terminal())
    }
    pub fn work(&self) -> WorkSnapshot {
        self.session.work()
    }
    pub fn stats(&self) -> &SearchStats {
        &self.stats
    }
    pub fn receipt_stats(&self) -> OperationStats {
        self.session.stats()
    }
    pub fn current(&self) -> Option<&ValidatedTour<'p, 'a>> {
        self.session.current()
    }
    pub fn incumbent(&self) -> Option<&ValidatedTour<'p, 'a>> {
        self.session.incumbent()
    }

    /// Run once after initialize and cold guidance computation. Timing of
    /// guidance is the enclosing controller's responsibility; ordering, hashes,
    /// scans, passes and receipt work here use its same monotonic deadline.
    /// Restart and pass hash indices are zero-based.
    pub fn search(
        &mut self,
        base_id: &str,
        guidance: Guidance<'_>,
        clock: &mut impl Clock,
    ) -> Result<(), Failure> {
        if let Some(f) = self.terminal {
            return Err(f);
        }
        if self.searched || self.session.current().is_none() {
            let f = integrity(Phase::Construction, Cause::NotInitialized);
            return self.finish(Err(f));
        }
        self.searched = true;
        let started = Instant::now();
        let result = self.run(base_id, guidance, clock);
        let timing = add_time(&mut self.stats.search_nanos, started);
        // A timing-counter integrity failure takes precedence over local cutoff.
        let result = match timing {
            Err(f) => Err(f),
            Ok(()) => result,
        };
        self.finish(result)
    }

    fn run(
        &mut self,
        base_id: &str,
        guidance: Guidance<'_>,
        clock: &mut impl Clock,
    ) -> Result<(), Failure> {
        checkpoint(clock, Phase::Construction)?;
        let rows = OrderedRows::prepare(self.problem, base_id, guidance, &mut self.stats, clock)?;
        let schedule = starts(self.problem.n(), base_id, &mut self.stats, clock)?;
        for (restart, start) in schedule.into_iter().enumerate() {
            checkpoint(clock, Phase::Construction)?;
            bump(&mut self.stats.restarts_started, 1)?;
            let constructed = Instant::now();
            let result = self.construct(start, &rows, clock);
            let timing = add_time(&mut self.stats.construction_nanos, constructed);
            result?;
            timing?;
            self.improve(&rows, base_id, restart as u64, clock)?;
        }
        checkpoint(clock, Phase::Incumbent)
    }

    fn improve(
        &mut self,
        rows: &OrderedRows,
        base_id: &str,
        restart: u64,
        clock: &mut impl Clock,
    ) -> Result<(), Failure> {
        let mut pass = 0_u64;
        loop {
            let order = self.session.current().expect("initialized receipt").order();
            let (ordered, count) =
                pairs(order, rows, base_id, restart, pass, &mut self.stats, clock)?;
            let mut improved = false;
            for p in &ordered[..count] {
                if self.session.try_two_opt(p.i, p.j, clock)? {
                    bump(&mut self.stats.accepted_moves, 1)?;
                    improved = true;
                    break;
                }
            }
            if !improved {
                bump(&mut self.stats.exhausted_passes, 1)?;
                break;
            }
            pass = pass
                .checked_add(1)
                .ok_or_else(|| integrity(Phase::Delta, Cause::Arithmetic))?;
        }
        Ok(())
    }

    fn construct(
        &mut self,
        start: usize,
        rows: &OrderedRows,
        clock: &mut impl Clock,
    ) -> Result<(), Failure> {
        let n = self.problem.n();
        let mut order = [0; MAX_CITIES];
        let mut seen = [false; MAX_CITIES];
        order[0] = start;
        seen[start] = true;
        for pos in 1..n {
            let row = &rows.rows[order[pos - 1]][..n - 1];
            let mut next = None;
            for &v in &row[..CANDIDATE_K.min(n - 1)] {
                // The membership test is inside the precharged examination.
                if self.session.neighbor_exam(clock, || !seen[v])? {
                    next = Some(v);
                    break;
                }
            }
            if next.is_none() {
                bump(&mut self.stats.construction_fallbacks, 1)?;
                // Deliberately rescan the entire row, including the prefix.
                // Every repeated/visited examination incurs another unit.
                for &v in row {
                    if self.session.neighbor_exam(clock, || !seen[v])? {
                        next = Some(v);
                        break;
                    }
                }
            }
            let v = next.ok_or_else(|| integrity(Phase::Construction, Cause::Vertex))?;
            order[pos] = v;
            seen[v] = true;
        }
        self.session
            .admit_constructed(self.problem.identity(), &order[..n], clock)?;
        bump(&mut self.stats.completed_constructions, 1)
    }
}

#[cfg(test)]
mod tests;
