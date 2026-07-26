use crate::loomlab::representation::SymmetricDistanceMatrix;
use crate::loomlab::tsp::{ExactTspError, matrix_distance, tour_cost, validate_tour};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TspDecisionOperator {
    NearestNeighbor,
    CheapestInsertion,
    FarthestInsertion,
    NearestNeighborThenTwoOpt,
    CheapestInsertionThenTwoOpt,
    FarthestInsertionThenTwoOpt,
}

impl TspDecisionOperator {
    pub const ALL: [Self; 6] = [
        Self::NearestNeighbor,
        Self::CheapestInsertion,
        Self::FarthestInsertion,
        Self::NearestNeighborThenTwoOpt,
        Self::CheapestInsertionThenTwoOpt,
        Self::FarthestInsertionThenTwoOpt,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::NearestNeighbor => "nearest_neighbor_start_zero",
            Self::CheapestInsertion => "cheapest_insertion_start_zero_nearest_seed",
            Self::FarthestInsertion => "farthest_insertion_start_zero_nearest_seed",
            Self::NearestNeighborThenTwoOpt => "nearest_neighbor_start_zero_then_two_opt",
            Self::CheapestInsertionThenTwoOpt => {
                "cheapest_insertion_start_zero_nearest_seed_then_two_opt"
            }
            Self::FarthestInsertionThenTwoOpt => {
                "farthest_insertion_start_zero_nearest_seed_then_two_opt"
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HeuristicTour {
    pub operator: TspDecisionOperator,
    pub tour: Box<[u16]>,
    pub cost: u64,
    pub deterministic_work: u64,
    pub allocations: u64,
    pub peak_bytes: u64,
    pub two_opt_trace: Option<TwoOptTrace>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TwoOptCommitWitness {
    pub reversal_left: u16,
    pub reversal_right: u16,
    pub removed_edges: [(u16, u16); 2],
    pub inserted_edges: [(u16, u16); 2],
    pub cost_before: u64,
    pub predicted_cost_after: u64,
    pub recomputed_cost_after: u64,
    pub tour_after: Box<[u16]>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct TwoOptTrace {
    pub iterations: u64,
    pub candidate_swaps_examined: u64,
    pub improving_swaps_found: u64,
    pub swaps_committed: u64,
    pub initial_cost: u64,
    pub final_cost: u64,
    pub commits: Box<[TwoOptCommitWitness]>,
}

/// Implements `impl:LAB-TSP-HEURISTICS`.
pub fn run_heuristic(
    matrix: &SymmetricDistanceMatrix,
    operator: TspDecisionOperator,
) -> Result<HeuristicTour, ExactTspError> {
    let (base, mut work) = match operator {
        TspDecisionOperator::NearestNeighbor | TspDecisionOperator::NearestNeighborThenTwoOpt => {
            nearest_neighbor(matrix)
        }
        TspDecisionOperator::CheapestInsertion
        | TspDecisionOperator::CheapestInsertionThenTwoOpt => insertion(matrix, false),
        TspDecisionOperator::FarthestInsertion
        | TspDecisionOperator::FarthestInsertionThenTwoOpt => insertion(matrix, true),
    }?;
    let initial_tour = base.clone();
    let (tour, two_opt_trace) = if matches!(
        operator,
        TspDecisionOperator::NearestNeighborThenTwoOpt
            | TspDecisionOperator::CheapestInsertionThenTwoOpt
            | TspDecisionOperator::FarthestInsertionThenTwoOpt
    ) {
        let (improved, trace) = two_opt(matrix, base)?;
        work += trace.candidate_swaps_examined;
        StrictTwoOptRefinementValidator::validate(matrix, &initial_tour, &improved, &trace)?;
        (improved, Some(trace))
    } else {
        (base, None)
    };
    validate_tour(matrix, &tour)?;
    Ok(HeuristicTour {
        operator,
        cost: tour_cost(matrix, &tour)?,
        peak_bytes: (tour.len() * std::mem::size_of::<u16>()) as u64,
        allocations: 1,
        tour: tour.into_boxed_slice(),
        deterministic_work: work,
        two_opt_trace,
    })
}

fn nearest_neighbor(matrix: &SymmetricDistanceMatrix) -> Result<(Vec<u16>, u64), ExactTspError> {
    let n = usize::from(matrix.city_count);
    if n < 2 {
        return Err(ExactTspError::UnsupportedSize(n));
    }
    let mut visited = vec![false; n];
    visited[0] = true;
    let mut tour = vec![0_u16];
    let mut work = 0;
    while tour.len() < n {
        let current = usize::from(*tour.last().unwrap());
        let mut best = None;
        for city in 1..n {
            if visited[city] {
                continue;
            }
            work += 1;
            let candidate = (matrix_distance(matrix, current, city), city);
            if best.is_none_or(|existing| candidate < existing) {
                best = Some(candidate);
            }
        }
        let city = best.unwrap().1;
        visited[city] = true;
        tour.push(city as u16);
    }
    Ok((tour, work))
}

fn insertion(
    matrix: &SymmetricDistanceMatrix,
    farthest: bool,
) -> Result<(Vec<u16>, u64), ExactTspError> {
    let n = usize::from(matrix.city_count);
    if n < 2 {
        return Err(ExactTspError::UnsupportedSize(n));
    }
    let first = (1..n)
        .map(|city| (matrix_distance(matrix, 0, city), city))
        .min()
        .unwrap()
        .1;
    let mut cycle = vec![0_u16, first as u16];
    let mut remaining = (1..n).filter(|city| *city != first).collect::<Vec<_>>();
    let mut work = (n - 1) as u64;
    while !remaining.is_empty() {
        let city = if farthest {
            remaining
                .iter()
                .copied()
                .map(|candidate| {
                    let nearest = cycle
                        .iter()
                        .map(|member| {
                            work += 1;
                            matrix_distance(matrix, candidate, usize::from(*member))
                        })
                        .min()
                        .unwrap();
                    (nearest, std::cmp::Reverse(candidate))
                })
                .max()
                .unwrap()
                .1
                .0
        } else {
            remaining[0]
        };
        let mut best_position = None;
        for position in 0..cycle.len() {
            work += 1;
            let left = usize::from(cycle[position]);
            let right = usize::from(cycle[(position + 1) % cycle.len()]);
            let increase = matrix_distance(matrix, left, city)
                .checked_add(matrix_distance(matrix, city, right))
                .and_then(|sum| sum.checked_sub(matrix_distance(matrix, left, right)))
                .ok_or(ExactTspError::CostOverflow)?;
            let candidate = (increase, position + 1);
            if best_position.is_none_or(|best| candidate < best) {
                best_position = Some(candidate);
            }
        }
        cycle.insert(best_position.unwrap().1, city as u16);
        remaining.retain(|candidate| *candidate != city);
        if !farthest {
            remaining.sort_unstable_by_key(|candidate| {
                let mut best_increase = u64::MAX;
                for position in 0..cycle.len() {
                    work += 1;
                    let left = usize::from(cycle[position]);
                    let right = usize::from(cycle[(position + 1) % cycle.len()]);
                    let increase = matrix_distance(matrix, left, *candidate)
                        .saturating_add(matrix_distance(matrix, *candidate, right))
                        .saturating_sub(matrix_distance(matrix, left, right));
                    best_increase = best_increase.min(increase);
                }
                (best_increase, *candidate)
            });
        }
    }
    Ok((cycle, work))
}

fn two_opt(
    matrix: &SymmetricDistanceMatrix,
    mut tour: Vec<u16>,
) -> Result<(Vec<u16>, TwoOptTrace), ExactTspError> {
    let initial_cost = tour_cost(matrix, &tour)?;
    let mut trace = TwoOptTrace {
        initial_cost,
        ..TwoOptTrace::default()
    };
    let mut commits = Vec::new();
    loop {
        trace.iterations += 1;
        let mut changed = false;
        'search: for left in 1..tour.len() - 1 {
            for right in left + 1..tour.len() {
                trace.candidate_swaps_examined += 1;
                let before = tour_cost(matrix, &tour)?;
                let mut candidate = tour.clone();
                candidate[left..=right].reverse();
                let after = tour_cost(matrix, &candidate)?;
                if after < before {
                    trace.improving_swaps_found += 1;
                    let previous = usize::from(tour[left - 1]);
                    let first = usize::from(tour[left]);
                    let last = usize::from(tour[right]);
                    let next = usize::from(tour[(right + 1) % tour.len()]);
                    let removed = matrix_distance(matrix, previous, first)
                        .checked_add(matrix_distance(matrix, last, next))
                        .ok_or(ExactTspError::CostOverflow)?;
                    let inserted = matrix_distance(matrix, previous, last)
                        .checked_add(matrix_distance(matrix, first, next))
                        .ok_or(ExactTspError::CostOverflow)?;
                    let predicted = before
                        .checked_sub(removed)
                        .and_then(|cost| cost.checked_add(inserted))
                        .ok_or(ExactTspError::CostOverflow)?;
                    commits.push(TwoOptCommitWitness {
                        reversal_left: left as u16,
                        reversal_right: right as u16,
                        removed_edges: [
                            (tour[left - 1], tour[left]),
                            (tour[right], tour[(right + 1) % tour.len()]),
                        ],
                        inserted_edges: [
                            (tour[left - 1], tour[right]),
                            (tour[left], tour[(right + 1) % tour.len()]),
                        ],
                        cost_before: before,
                        predicted_cost_after: predicted,
                        recomputed_cost_after: after,
                        tour_after: candidate.clone().into_boxed_slice(),
                    });
                    trace.swaps_committed += 1;
                    tour = candidate;
                    changed = true;
                    break 'search;
                }
            }
        }
        if !changed {
            break;
        }
    }
    trace.final_cost = tour_cost(matrix, &tour)?;
    trace.commits = commits.into_boxed_slice();
    Ok((tour, trace))
}

pub struct StrictTwoOptRefinementValidator;

impl StrictTwoOptRefinementValidator {
    /// Implements `impl:LAB-TSP-TWO-OPT-VALIDATOR`.
    pub fn validate(
        matrix: &SymmetricDistanceMatrix,
        initial_tour: &[u16],
        final_tour: &[u16],
        trace: &TwoOptTrace,
    ) -> Result<(), ExactTspError> {
        validate_tour(matrix, initial_tour)?;
        validate_tour(matrix, final_tour)?;
        if tour_cost(matrix, initial_tour)? != trace.initial_cost
            || tour_cost(matrix, final_tour)? != trace.final_cost
            || trace.commits.len() as u64 != trace.swaps_committed
            || trace.improving_swaps_found != trace.swaps_committed
        {
            return Err(ExactTspError::InvalidRefinementTrace);
        }
        let mut current = initial_tour.to_vec();
        for commit in &trace.commits {
            let left = usize::from(commit.reversal_left);
            let right = usize::from(commit.reversal_right);
            if !(1..right).contains(&left) || right >= current.len() {
                return Err(ExactTspError::InvalidRefinementTrace);
            }
            let before = tour_cost(matrix, &current)?;
            if before != commit.cost_before {
                return Err(ExactTspError::InvalidRefinementTrace);
            }
            let expected_removed = [
                (current[left - 1], current[left]),
                (current[right], current[(right + 1) % current.len()]),
            ];
            let expected_inserted = [
                (current[left - 1], current[right]),
                (current[left], current[(right + 1) % current.len()]),
            ];
            if commit.removed_edges != expected_removed
                || commit.inserted_edges != expected_inserted
            {
                return Err(ExactTspError::InvalidRefinementTrace);
            }
            current[left..=right].reverse();
            validate_tour(matrix, &current)?;
            let after = tour_cost(matrix, &current)?;
            if after != commit.predicted_cost_after
                || after != commit.recomputed_cost_after
                || after >= before
                || current.as_slice() != commit.tour_after.as_ref()
            {
                return Err(ExactTspError::InvalidRefinementTrace);
            }
        }
        if current != final_tour
            || trace.final_cost > trace.initial_cost
            || (trace.final_cost == trace.initial_cost && trace.swaps_committed != 0)
            || (trace.swaps_committed > 0 && trace.final_cost >= trace.initial_cost)
        {
            return Err(ExactTspError::InvalidRefinementTrace);
        }
        Ok(())
    }
}
