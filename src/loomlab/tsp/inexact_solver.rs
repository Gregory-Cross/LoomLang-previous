//! PROPOSED: Candidate-guided, inexact search over complete integer cost tables.
//!
//! Scores affect choices only. Every reported cost is a checked sum of original
//! costs; no score is a bound, dominance proof or optimality certificate.
//! Repeatability uses the seed and operation limits. A binding wall-clock limit
//! is a cooperative watchdog and can produce timing-dependent incumbents.

use std::cmp::Ordering;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableKind {
    Symmetric,
    Directed,
}

/// PROPOSED: Complete row-major costs; zero diagonal, nonnegative u64 arcs.
#[derive(Clone, Copy, Debug)]
pub struct CostTable<'a> {
    pub city_count: usize,
    pub costs: &'a [u64],
    pub kind: TableKind,
}

/// PROPOSED: Smaller scores rank first. Integer alpha scores need no rounding.
/// Float scores must all be finite; signed zeros compare equal. Scores may be
/// asymmetric even when costs are symmetric. They carry no feasibility meaning.
#[derive(Clone, Copy, Debug)]
pub enum EdgeScores<'a> {
    Integer(&'a [i128]),
    Float(&'a [f64]),
}

impl EdgeScores<'_> {
    fn len(self) -> usize {
        match self {
            Self::Integer(values) => values.len(),
            Self::Float(values) => values.len(),
        }
    }

    fn finite(self, index: usize) -> bool {
        match self {
            Self::Integer(_) => true,
            Self::Float(values) => values[index].is_finite(),
        }
    }

    fn compare(self, left: usize, right: usize) -> Ordering {
        match self {
            Self::Integer(values) => values[left].cmp(&values[right]),
            Self::Float(values) => values[left]
                .partial_cmp(&values[right])
                .unwrap_or(Ordering::Equal), // All entries validated finite before ranking.
        }
    }
}

/// PROPOSED: Explicit caller-selected resource profile, not a capacity claim.
/// One iteration is one first-improvement scan (restarted after an accepted move).
/// Evaluations count legal move proposals, including candidate-rejected proposals.
/// The time limit includes validation/construction; polling occurs between rows,
/// construction steps and move proposals. One row sort or O(n) move may finish
/// after the deadline. Final incumbent validation also runs after a stop.
#[derive(Clone, Copy, Debug)]
pub struct SearchOptions {
    pub candidate_count: usize,
    pub seed: u64,
    pub max_cities: usize,
    pub max_iterations: u64,
    pub max_move_evaluations: u64,
    pub time_limit: Option<Duration>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum InexactError {
    #[error("expected at least two cities and square cost/score tables")]
    InvalidShape,
    #[error("city count exceeds the caller's resource profile")]
    CityLimit,
    #[error("cost diagonal must be zero")]
    NonzeroDiagonal,
    #[error("symmetric mode requires symmetric costs")]
    AsymmetricCosts,
    #[error("every floating score must be finite")]
    NonFiniteScore,
    #[error("allocation failed or capacity overflowed")]
    Allocation,
    #[error("tour-cost arithmetic overflowed")]
    CostOverflow,
    #[error("tour must contain every city once, rooted at zero, without repeated closure")]
    InvalidTour,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InexactTour {
    pub order: Vec<usize>,
    pub cost: u128,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopReason {
    /// PROPOSED: No improvement in the implemented candidate neighborhood only.
    CandidateLocalMinimum,
    IterationLimit,
    EvaluationLimit,
    TimeLimit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FallbackReason {
    NoUnvisitedCandidate,
    ClosingEdgeOutsideCandidates,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fallback {
    pub reason: FallbackReason,
    pub from: usize,
    pub to: usize,
    pub visited_count: usize,
}

/// PROPOSED: Indices refer to the tour immediately before the move. City zero
/// stays at index zero. Or-opt moves an unreversed, non-wrapping block of 1..=3
/// cities after `after`, an index in that pre-move tour. Blocks containing city
/// zero are omitted. This deliberately restricted neighborhood is not exhaustive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveKind {
    TwoOpt {
        first: usize,
        last: usize,
    },
    OrOpt {
        first: usize,
        len: usize,
        after: usize,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcceptedMove {
    pub kind: MoveKind,
    pub cost_before: u128,
    pub cost_after: u128,
    pub evaluation: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchReport {
    pub seed: u64,
    /// PROPOSED: None if the watchdog interrupted validation or list creation.
    pub candidate_lists: Option<Vec<Vec<usize>>>,
    /// PROPOSED: None if the watchdog interrupted construction before closure.
    pub initial_tour: Option<InexactTour>,
    pub tour: Option<InexactTour>,
    pub moves: Vec<AcceptedMove>,
    pub fallbacks: Vec<Fallback>,
    pub iterations: u64,
    pub move_evaluations: u64,
    pub stop_reason: StopReason,
}

fn storage<T>(capacity: usize) -> Result<Vec<T>, InexactError> {
    let mut values = Vec::new();
    values
        .try_reserve_exact(capacity)
        .map_err(|_| InexactError::Allocation)?;
    Ok(values)
}

fn record<T>(values: &mut Vec<T>, item: T) -> Result<(), InexactError> {
    values
        .try_reserve(1)
        .map_err(|_| InexactError::Allocation)?;
    values.push(item);
    Ok(())
}

fn copy_order(order: &[usize]) -> Result<Vec<usize>, InexactError> {
    let mut result = storage(order.len())?;
    result.extend_from_slice(order);
    Ok(result)
}

fn shape(table: CostTable<'_>) -> Result<usize, InexactError> {
    let n = table.city_count;
    let cells = n.checked_mul(n).ok_or(InexactError::InvalidShape)?;
    if n < 2 || cells != table.costs.len() {
        return Err(InexactError::InvalidShape);
    }
    Ok(n)
}

fn edge(table: CostTable<'_>, from: usize, to: usize) -> u64 {
    table.costs[from * table.city_count + to]
}

fn sum_cost(table: CostTable<'_>, order: &[usize]) -> Result<u128, InexactError> {
    let mut cost = 0_u128;
    for index in 0..order.len() {
        cost = cost
            .checked_add(u128::from(edge(
                table,
                order[index],
                order[(index + 1) % order.len()],
            )))
            .ok_or(InexactError::CostOverflow)?;
    }
    Ok(cost)
}

/// PROPOSED: Independently re-evaluate Hamiltonian shape and original integer
/// cost. This helper makes no assertion that a supplied table is symmetric.
pub fn evaluate_tour(table: CostTable<'_>, order: &[usize]) -> Result<u128, InexactError> {
    let n = shape(table)?;
    if order.len() != n || order.first() != Some(&0) {
        return Err(InexactError::InvalidTour);
    }
    let mut seen = storage(n)?;
    seen.resize(n, false);
    for &city in order {
        if city >= n || seen[city] {
            return Err(InexactError::InvalidTour);
        }
        seen[city] = true;
    }
    sum_cost(table, order)
}

// PROPOSED: Fixed SplitMix64 finalizer; city ID breaks any hash collision.
fn priority(seed: u64, city: usize) -> u64 {
    let mut value = seed.wrapping_add((city as u64).wrapping_mul(0x9e3779b97f4a7c15));
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
    value ^ (value >> 31)
}

fn rank(scores: EdgeScores<'_>, n: usize, seed: u64, from: usize, a: usize, b: usize) -> Ordering {
    scores
        .compare(from * n + a, from * n + b)
        .then_with(|| priority(seed, a).cmp(&priority(seed, b)))
        .then_with(|| a.cmp(&b))
}

/// PROPOSED: Construct a cycle with the k best outgoing candidates, using a
/// recorded full-row fallback when those candidates are exhausted. Closing an
/// off-list arc is also recorded. Complete tables guarantee that fallback can
/// choose a remaining city; sparse or forbidden-arc inputs are not represented.
pub fn solve_inexact(
    table: CostTable<'_>,
    scores: EdgeScores<'_>,
    options: SearchOptions,
) -> Result<SearchReport, InexactError> {
    let start = Instant::now();
    solve_with_stop(table, scores, options, &mut || {
        options
            .time_limit
            .is_some_and(|limit| start.elapsed() >= limit)
    })
}

fn solve_with_stop(
    table: CostTable<'_>,
    scores: EdgeScores<'_>,
    options: SearchOptions,
    expired: &mut impl FnMut() -> bool,
) -> Result<SearchReport, InexactError> {
    let n = shape(table)?;
    if n > options.max_cities {
        return Err(InexactError::CityLimit);
    }
    if scores.len() != table.costs.len() {
        return Err(InexactError::InvalidShape);
    }
    let mut report = SearchReport {
        seed: options.seed,
        candidate_lists: None,
        initial_tour: None,
        tour: None,
        moves: Vec::new(),
        fallbacks: Vec::new(),
        iterations: 0,
        move_evaluations: 0,
        stop_reason: StopReason::TimeLimit,
    };
    for from in 0..n {
        if expired() {
            return Ok(report);
        }
        if edge(table, from, from) != 0 {
            return Err(InexactError::NonzeroDiagonal);
        }
        for to in 0..n {
            if !scores.finite(from * n + to) {
                return Err(InexactError::NonFiniteScore);
            }
            if table.kind == TableKind::Symmetric && edge(table, from, to) != edge(table, to, from)
            {
                return Err(InexactError::AsymmetricCosts);
            }
        }
    }
    let k = options.candidate_count.min(n - 1);
    let mut candidates = storage(n)?;
    for from in 0..n {
        if expired() {
            return Ok(report);
        }
        let mut row = storage(n - 1)?;
        row.extend((0..n).filter(|&to| to != from));
        row.sort_unstable_by(|&a, &b| rank(scores, n, options.seed, from, a, b));
        row.truncate(k);
        candidates.push(row);
    }
    report.candidate_lists = Some(candidates);
    let mut order = storage(n)?;
    let mut seen = storage(n)?;
    seen.resize(n, false);
    order.push(0);
    seen[0] = true;
    while order.len() < n {
        if expired() {
            return Ok(report);
        }
        let from = order[order.len() - 1];
        let next = report.candidate_lists.as_ref().unwrap()[from]
            .iter()
            .copied()
            .find(|&to| !seen[to]);
        let to = match next {
            Some(to) => to,
            None => {
                let to = (0..n)
                    .filter(|&to| !seen[to])
                    .min_by(|&a, &b| rank(scores, n, options.seed, from, a, b))
                    .ok_or(InexactError::InvalidTour)?;
                record(
                    &mut report.fallbacks,
                    Fallback {
                        reason: FallbackReason::NoUnvisitedCandidate,
                        from,
                        to,
                        visited_count: order.len(),
                    },
                )?;
                to
            }
        };
        seen[to] = true;
        order.push(to);
    }
    if expired() {
        return Ok(report);
    }
    let last = order[n - 1];
    if !report.candidate_lists.as_ref().unwrap()[last].contains(&0) {
        record(
            &mut report.fallbacks,
            Fallback {
                reason: FallbackReason::ClosingEdgeOutsideCandidates,
                from: last,
                to: 0,
                visited_count: n,
            },
        )?;
    }
    let mut current = InexactTour {
        cost: evaluate_tour(table, &order)?,
        order,
    };
    report.initial_tour = Some(InexactTour {
        order: copy_order(&current.order)?,
        cost: current.cost,
    });
    let mut cities = storage(n)?;
    cities.extend(0..n);
    cities.sort_unstable_by_key(|&city| (priority(options.seed, city), city));
    let mut positions = storage(n)?;
    positions.resize(n, 0);
    let mut trial = storage(n)?;
    'search: loop {
        if expired() {
            report.stop_reason = StopReason::TimeLimit;
            break;
        }
        if report.iterations == options.max_iterations {
            report.stop_reason = StopReason::IterationLimit;
            break;
        }
        if report.move_evaluations == options.max_move_evaluations {
            report.stop_reason = StopReason::EvaluationLimit;
            break;
        }
        report.iterations += 1;
        for (index, &city) in current.order.iter().enumerate() {
            positions[city] = index;
        }
        if table.kind == TableKind::Symmetric {
            for &city in &cities {
                let first = positions[city];
                if first == 0 {
                    continue;
                }
                for &target in &cities {
                    let last = positions[target];
                    if last <= first {
                        continue;
                    }
                    match consider(
                        table,
                        options,
                        &mut report,
                        &mut current,
                        &mut trial,
                        MoveKind::TwoOpt { first, last },
                        expired,
                    )? {
                        Trial::Accepted => continue 'search,
                        Trial::Stopped => break 'search,
                        Trial::Rejected => {}
                    }
                }
            }
        }
        for &city in &cities {
            let first = positions[city];
            if first == 0 {
                continue;
            }
            for len in 1..=3.min(n - first) {
                if len >= n - 1 {
                    continue;
                }
                for &target in &cities {
                    let after = positions[target];
                    if after == first - 1 || (first..first + len).contains(&after) {
                        continue;
                    }
                    match consider(
                        table,
                        options,
                        &mut report,
                        &mut current,
                        &mut trial,
                        MoveKind::OrOpt { first, len, after },
                        expired,
                    )? {
                        Trial::Accepted => continue 'search,
                        Trial::Stopped => break 'search,
                        Trial::Rejected => {}
                    }
                }
            }
        }
        report.stop_reason = StopReason::CandidateLocalMinimum;
        break;
    }
    // PROPOSED: Publish only a fully validated original-cost incumbent, even at a cap.
    if evaluate_tour(table, &current.order)? != current.cost {
        return Err(InexactError::InvalidTour);
    }
    report.tour = Some(current);
    Ok(report)
}

enum Trial {
    Accepted,
    Rejected,
    Stopped,
}

fn candidate_arc(candidates: &[Vec<usize>], kind: TableKind, from: usize, to: usize) -> bool {
    candidates[from].contains(&to)
        || (kind == TableKind::Symmetric && candidates[to].contains(&from))
}

fn permitted(
    candidates: &[Vec<usize>],
    table: CostTable<'_>,
    order: &[usize],
    kind: MoveKind,
) -> bool {
    let n = order.len();
    let allowed = |from, to| candidate_arc(candidates, table.kind, from, to);
    match kind {
        MoveKind::TwoOpt { first, last } => {
            table.kind == TableKind::Symmetric
                && allowed(order[first - 1], order[last])
                && allowed(order[first], order[(last + 1) % n])
        }
        MoveKind::OrOpt { first, len, after } => {
            allowed(order[first - 1], order[(first + len) % n])
                && allowed(order[after], order[first])
                && allowed(order[first + len - 1], order[(after + 1) % n])
        }
    }
}

fn apply_move(order: &[usize], kind: MoveKind, trial: &mut Vec<usize>) {
    trial.clear();
    match kind {
        MoveKind::TwoOpt { first, last } => {
            trial.extend_from_slice(order);
            trial[first..=last].reverse();
        }
        MoveKind::OrOpt { first, len, after } => {
            for (index, &city) in order.iter().enumerate() {
                if !(first..first + len).contains(&index) {
                    trial.push(city);
                }
                if index == after {
                    trial.extend_from_slice(&order[first..first + len]);
                }
            }
        }
    }
}

fn consider(
    table: CostTable<'_>,
    options: SearchOptions,
    report: &mut SearchReport,
    current: &mut InexactTour,
    trial: &mut Vec<usize>,
    kind: MoveKind,
    expired: &mut impl FnMut() -> bool,
) -> Result<Trial, InexactError> {
    if expired() {
        report.stop_reason = StopReason::TimeLimit;
        return Ok(Trial::Stopped);
    }
    if report.move_evaluations == options.max_move_evaluations {
        report.stop_reason = StopReason::EvaluationLimit;
        return Ok(Trial::Stopped);
    }
    report.move_evaluations += 1;
    if !permitted(
        report.candidate_lists.as_ref().unwrap(),
        table,
        &current.order,
        kind,
    ) {
        return Ok(Trial::Rejected);
    }
    apply_move(&current.order, kind, trial);
    let cost = sum_cost(table, trial)?;
    if cost >= current.cost {
        return Ok(Trial::Rejected);
    }
    record(
        &mut report.moves,
        AcceptedMove {
            kind,
            cost_before: current.cost,
            cost_after: cost,
            evaluation: report.move_evaluations,
        },
    )?;
    std::mem::swap(&mut current.order, trial);
    current.cost = cost;
    Ok(Trial::Accepted)
}

#[cfg(test)]
mod tests;
