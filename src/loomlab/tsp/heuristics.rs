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
            Self::NearestNeighbor => "nearest_neighbor",
            Self::CheapestInsertion => "cheapest_insertion",
            Self::FarthestInsertion => "farthest_insertion",
            Self::NearestNeighborThenTwoOpt => "nearest_neighbor_then_two_opt",
            Self::CheapestInsertionThenTwoOpt => "cheapest_insertion_then_two_opt",
            Self::FarthestInsertionThenTwoOpt => "farthest_insertion_then_two_opt",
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
    let tour = if matches!(
        operator,
        TspDecisionOperator::NearestNeighborThenTwoOpt
            | TspDecisionOperator::CheapestInsertionThenTwoOpt
            | TspDecisionOperator::FarthestInsertionThenTwoOpt
    ) {
        let (improved, two_opt_work) = two_opt(matrix, base)?;
        work += two_opt_work;
        improved
    } else {
        base
    };
    validate_tour(matrix, &tour)?;
    Ok(HeuristicTour {
        operator,
        cost: tour_cost(matrix, &tour)?,
        peak_bytes: (tour.len() * std::mem::size_of::<u16>()) as u64,
        allocations: 1,
        tour: tour.into_boxed_slice(),
        deterministic_work: work,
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
) -> Result<(Vec<u16>, u64), ExactTspError> {
    let mut work = 0;
    loop {
        let mut changed = false;
        'search: for left in 1..tour.len() - 1 {
            for right in left + 1..tour.len() {
                work += 1;
                let before = tour_cost(matrix, &tour)?;
                let mut candidate = tour.clone();
                candidate[left..=right].reverse();
                let after = tour_cost(matrix, &candidate)?;
                if after < before {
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
    Ok((tour, work))
}
