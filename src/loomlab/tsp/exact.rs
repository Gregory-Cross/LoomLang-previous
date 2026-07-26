use crate::loomlab::representation::SymmetricDistanceMatrix;
use crate::loomlab::tsp::matrix_distance;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ExactTspError {
    #[error("Held-Karp supports 2 through 10 cities, received {0}")]
    UnsupportedSize(usize),
    #[error("tour-cost arithmetic overflowed")]
    CostOverflow,
    #[error("tour is not a Hamiltonian cycle rooted at city zero")]
    InvalidTour,
    #[error("2-opt refinement trace violates its strict-improvement contract")]
    InvalidRefinementTrace,
    #[error("decision operator requires a certified representation that was not supplied")]
    MissingDecisionRepresentation,
    #[error("decision operator trace violates its deterministic semantic contract")]
    InvalidDecisionTrace,
    #[error("LoomLab corpus or audit invariant failed")]
    InvalidCorpus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactTourSolution {
    pub cost: u64,
    pub tour: Box<[u16]>,
    pub work: u64,
}

/// Implements `impl:LAB-TSP-EXACT-ORACLE`.
pub fn held_karp(matrix: &SymmetricDistanceMatrix) -> Result<ExactTourSolution, ExactTspError> {
    let n = usize::from(matrix.city_count);
    if !(2..=10).contains(&n) {
        return Err(ExactTspError::UnsupportedSize(n));
    }
    let state_count = 1_usize << (n - 1);
    let mut cost = vec![vec![u64::MAX; n]; state_count];
    let mut parent = vec![vec![usize::MAX; n]; state_count];
    let mut work = 0_u64;
    for city in 1..n {
        let mask = 1 << (city - 1);
        cost[mask][city] = matrix_distance(matrix, 0, city);
        parent[mask][city] = 0;
    }
    for mask in 1..state_count {
        for last in 1..n {
            let last_bit = 1 << (last - 1);
            if mask & last_bit == 0 || mask == last_bit {
                continue;
            }
            let previous_mask = mask ^ last_bit;
            for previous in 1..n {
                if previous_mask & (1 << (previous - 1)) == 0
                    || cost[previous_mask][previous] == u64::MAX
                {
                    continue;
                }
                work += 1;
                let candidate = cost[previous_mask][previous]
                    .checked_add(matrix_distance(matrix, previous, last))
                    .ok_or(ExactTspError::CostOverflow)?;
                if candidate < cost[mask][last]
                    || (candidate == cost[mask][last] && previous < parent[mask][last])
                {
                    cost[mask][last] = candidate;
                    parent[mask][last] = previous;
                }
            }
        }
    }
    let full = state_count - 1;
    let mut best = None;
    for last in 1..n {
        work += 1;
        let candidate = cost[full][last]
            .checked_add(matrix_distance(matrix, last, 0))
            .ok_or(ExactTspError::CostOverflow)?;
        if best.is_none_or(|(best_cost, best_last)| (candidate, last) < (best_cost, best_last)) {
            best = Some((candidate, last));
        }
    }
    let (best_cost, mut last) = best.expect("nonempty exact tour");
    let mut mask = full;
    let mut reverse = Vec::with_capacity(n - 1);
    while last != 0 {
        reverse.push(last as u16);
        let previous = parent[mask][last];
        mask ^= 1 << (last - 1);
        last = previous;
    }
    reverse.reverse();
    let mut tour = vec![0_u16];
    tour.extend(reverse);
    validate_tour(matrix, &tour)?;
    Ok(ExactTourSolution {
        cost: best_cost,
        tour: tour.into_boxed_slice(),
        work,
    })
}

pub fn exhaustive_tsp(
    matrix: &SymmetricDistanceMatrix,
) -> Result<ExactTourSolution, ExactTspError> {
    let n = usize::from(matrix.city_count);
    if !(2..=8).contains(&n) {
        return Err(ExactTspError::UnsupportedSize(n));
    }
    let mut cities = (1..n as u16).collect::<Vec<_>>();
    let mut best: Option<(u64, Vec<u16>)> = None;
    let mut work = 0_u64;
    permute(&mut cities, 0, &mut |permutation| {
        work += 1;
        let mut tour = vec![0];
        tour.extend_from_slice(permutation);
        let cost = tour_cost(matrix, &tour).expect("bounded exhaustive cost");
        if best
            .as_ref()
            .is_none_or(|(best_cost, best_tour)| (cost, &tour) < (*best_cost, best_tour))
        {
            best = Some((cost, tour));
        }
    });
    let (cost, tour) = best.expect("permutations");
    Ok(ExactTourSolution {
        cost,
        tour: tour.into_boxed_slice(),
        work,
    })
}

fn permute(values: &mut [u16], index: usize, visit: &mut impl FnMut(&[u16])) {
    if index == values.len() {
        visit(values);
        return;
    }
    for next in index..values.len() {
        values.swap(index, next);
        permute(values, index + 1, visit);
        values.swap(index, next);
    }
}

pub fn validate_tour(matrix: &SymmetricDistanceMatrix, tour: &[u16]) -> Result<(), ExactTspError> {
    let n = usize::from(matrix.city_count);
    if tour.len() != n || tour.first() != Some(&0) {
        return Err(ExactTspError::InvalidTour);
    }
    let mut seen = vec![false; n];
    for city in tour {
        let city = usize::from(*city);
        if city >= n || seen[city] {
            return Err(ExactTspError::InvalidTour);
        }
        seen[city] = true;
    }
    Ok(())
}

pub fn tour_cost(matrix: &SymmetricDistanceMatrix, tour: &[u16]) -> Result<u64, ExactTspError> {
    validate_tour(matrix, tour)?;
    let mut cost = 0_u64;
    for index in 0..tour.len() {
        cost = cost
            .checked_add(matrix_distance(
                matrix,
                usize::from(tour[index]),
                usize::from(tour[(index + 1) % tour.len()]),
            ))
            .ok_or(ExactTspError::CostOverflow)?;
    }
    Ok(cost)
}
