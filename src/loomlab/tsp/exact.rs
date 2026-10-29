use crate::loomlab::representation::SymmetricDistanceMatrix;
use crate::loomlab::tsp::matrix_distance;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ExactTspError {
    #[error("city count {0} is outside this exact algorithm's bounded profile")]
    UnsupportedSize(usize),
    #[error("tour-cost arithmetic overflowed; exact answer is unknown")]
    CostOverflow,
    #[error("optimal-path counting overflowed; exact answer is unknown")]
    CountOverflow,
    #[error("matrix shape or diagonal is invalid")]
    InvalidMatrix,
    #[error("exact teacher storage/work admission failed; answer is unknown")]
    ResourceLimit,
    #[error("exact teacher allocation failed; answer is unknown")]
    AllocationFailed,
    #[error("exact teacher path-count invariant failed")]
    InvalidTeacherInvariant,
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
    /// DP transitions and closing candidates; support adds reverse-DAG work.
    pub work: u64,
}

/// Versioned host-teacher envelope, not a mathematical TSP size limit.
/// At n=21: 2^20 * 21 cells * (16 path bytes + 8 suffix-count bytes)
/// is 504 MiB. At n=22 both this storage and the work budget fail, and
/// 21! no longer fits the u64 path-count lane (20! does).
pub const EXACT_TEACHER_MAX_CITIES: usize = 21;
pub const EXACT_TEACHER_MAX_TABLE_BYTES: usize = 512 * 1024 * 1024;
pub const EXACT_TEACHER_MAX_WORK: u64 = 1 << 28;
pub const EXHAUSTIVE_TSP_MAX_CITIES: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExactTeacherResources {
    pub state_count: usize,
    pub cell_count: usize,
    pub table_bytes: usize,
    /// Forward plus reverse transitions, two full cell scans, and endpoints.
    /// This is an abstract-operation bound, not an elapsed-time guarantee.
    pub work_bound: u64,
    pub maximum_rooted_tour_count: u64,
}

#[derive(Clone, Copy, Debug, Default)]
struct PathCell {
    cost: u64,
    // Zero is unreachable. u64::MAX is a legitimate cost, not a sentinel.
    paths: u64,
}

pub fn exact_teacher_resources(n: usize) -> Result<ExactTeacherResources, ExactTspError> {
    if !(2..=EXACT_TEACHER_MAX_CITIES).contains(&n) {
        return Err(ExactTspError::UnsupportedSize(n));
    }
    let state_count = 1_usize
        .checked_shl((n - 1) as u32)
        .ok_or(ExactTspError::ResourceLimit)?;
    let cell_count = state_count
        .checked_mul(n)
        .ok_or(ExactTspError::ResourceLimit)?;
    let table_bytes = cell_count
        .checked_mul(std::mem::size_of::<PathCell>() + std::mem::size_of::<u64>())
        .and_then(|bytes| bytes.checked_add(n * n * std::mem::size_of::<u64>() + n * 2))
        .ok_or(ExactTspError::ResourceLimit)?;
    let m = (n - 1) as u64;
    let transitions = if n == 2 {
        0
    } else {
        m * (m - 1) * (1_u64 << (n - 3))
    };
    let work_bound = 2 * transitions + 2 * m * state_count as u64 + 5 * m;
    let mut maximum_rooted_tour_count = 1_u64;
    for k in 2..n {
        maximum_rooted_tour_count = maximum_rooted_tour_count
            .checked_mul(k as u64)
            .ok_or(ExactTspError::CountOverflow)?;
    }
    if table_bytes > EXACT_TEACHER_MAX_TABLE_BYTES || work_bound > EXACT_TEACHER_MAX_WORK {
        return Err(ExactTspError::ResourceLimit);
    }
    Ok(ExactTeacherResources {
        state_count,
        cell_count,
        table_bytes,
        work_bound,
        maximum_rooted_tour_count,
    })
}

/// Complete directed nonnegative-u64 table, retaining both orientations.
/// Missing arcs, signed values and rational costs are separate future profiles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectedDistanceMatrix {
    city_count: u16,
    row_major: Box<[u64]>,
}

impl DirectedDistanceMatrix {
    pub fn try_new(city_count: u16, row_major: Vec<u64>) -> Result<Self, ExactTspError> {
        let n = usize::from(city_count);
        if n < 2
            || n.checked_mul(n) != Some(row_major.len())
            || (0..n).any(|i| row_major[i * n + i] != 0)
        {
            return Err(ExactTspError::InvalidMatrix);
        }
        Ok(Self {
            city_count,
            row_major: row_major.into_boxed_slice(),
        })
    }

    pub fn city_count(&self) -> u16 {
        self.city_count
    }

    pub fn cost(&self, from: usize, to: usize) -> Option<u64> {
        let n = usize::from(self.city_count);
        (from < n && to < n).then(|| self.row_major[from * n + to])
    }

    pub(crate) fn distance(&self, from: usize, to: usize) -> u64 {
        self.row_major[from * usize::from(self.city_count) + to]
    }
}

pub(crate) fn validate_symmetric_matrix(
    matrix: &SymmetricDistanceMatrix,
) -> Result<(), ExactTspError> {
    let n = usize::from(matrix.city_count);
    if n == 0 || n.checked_mul(n - 1).map(|x| x / 2) != Some(matrix.upper_triangle.len()) {
        return Err(ExactTspError::InvalidMatrix);
    }
    Ok(())
}

fn allocate<T: Clone + Default>(len: usize) -> Result<Vec<T>, ExactTspError> {
    let mut result = Vec::new();
    result
        .try_reserve_exact(len)
        .map_err(|_| ExactTspError::AllocationFailed)?;
    result.resize(len, T::default());
    Ok(result)
}

fn add_work(work: &mut u64) -> Result<(), ExactTspError> {
    *work = work.checked_add(1).ok_or(ExactTspError::ResourceLimit)?;
    Ok(())
}

fn paths(
    n: usize,
    distance: &impl Fn(usize, usize) -> u64,
) -> Result<(Vec<PathCell>, ExactTeacherResources, u64), ExactTspError> {
    let resources = exact_teacher_resources(n)?;
    let mut cells = allocate::<PathCell>(resources.cell_count)?;
    let mut work = 0;
    for city in 1..n {
        cells[(1 << (city - 1)) * n + city] = PathCell {
            cost: distance(0, city),
            paths: 1,
        };
    }
    for mask in 1..resources.state_count {
        let mut lasts = mask;
        while lasts != 0 {
            let bit = 1_usize << lasts.trailing_zeros();
            lasts ^= bit;
            if mask == bit {
                continue;
            }
            let last = bit.trailing_zeros() as usize + 1;
            let previous_mask = mask ^ bit;
            let mut previous_bits = previous_mask;
            let mut best = PathCell::default();
            while previous_bits != 0 {
                let previous_bit = 1_usize << previous_bits.trailing_zeros();
                previous_bits ^= previous_bit;
                let previous = previous_bit.trailing_zeros() as usize + 1;
                let cell = cells[previous_mask * n + previous];
                if cell.paths == 0 {
                    continue;
                }
                add_work(&mut work)?;
                let candidate = cell
                    .cost
                    .checked_add(distance(previous, last))
                    .ok_or(ExactTspError::CostOverflow)?;
                if best.paths == 0 || candidate < best.cost {
                    best = PathCell {
                        cost: candidate,
                        paths: cell.paths,
                    };
                } else if candidate == best.cost {
                    best.paths = best
                        .paths
                        .checked_add(cell.paths)
                        .ok_or(ExactTspError::CountOverflow)?;
                }
            }
            cells[mask * n + last] = best;
        }
    }
    Ok((cells, resources, work))
}

fn finish(
    n: usize,
    cells: &[PathCell],
    distance: &impl Fn(usize, usize) -> u64,
    mut work: u64,
) -> Result<(ExactTourSolution, u64), ExactTspError> {
    let full = (1_usize << (n - 1)) - 1;
    let mut best: Option<(u64, usize)> = None;
    let mut count = 0_u64;
    for last in 1..n {
        let cell = cells[full * n + last];
        if cell.paths == 0 {
            continue;
        }
        add_work(&mut work)?;
        let cost = cell
            .cost
            .checked_add(distance(last, 0))
            .ok_or(ExactTspError::CostOverflow)?;
        if best.is_none_or(|(old, _)| cost < old) {
            best = Some((cost, last));
            count = cell.paths;
        } else if best.is_some_and(|(old, _)| cost == old) {
            count = count
                .checked_add(cell.paths)
                .ok_or(ExactTspError::CountOverflow)?;
        }
    }
    let (cost, mut last) = best.ok_or(ExactTspError::InvalidTeacherInvariant)?;
    let mut mask = full;
    let mut reverse = Vec::with_capacity(n - 1);
    while last != 0 {
        reverse.push(last as u16);
        let previous_mask = mask ^ (1 << (last - 1));
        let previous = if previous_mask == 0 {
            0
        } else {
            let mut predecessor = None;
            for p in 1..n {
                if previous_mask & (1 << (p - 1)) == 0 || cells[previous_mask * n + p].paths == 0 {
                    continue;
                }
                let candidate = cells[previous_mask * n + p]
                    .cost
                    .checked_add(distance(p, last))
                    .ok_or(ExactTspError::CostOverflow)?;
                if candidate == cells[mask * n + last].cost {
                    predecessor = Some(p);
                    break;
                }
            }
            predecessor.ok_or(ExactTspError::InvalidTeacherInvariant)?
        };
        mask = previous_mask;
        last = previous;
    }
    reverse.reverse();
    let mut tour = vec![0];
    tour.extend(reverse);
    validate_cities(n, &tour)?;
    if cost_of_tour(&tour, distance)? != cost {
        return Err(ExactTspError::InvalidTeacherInvariant);
    }
    Ok((
        ExactTourSolution {
            cost,
            tour: tour.into_boxed_slice(),
            work,
        },
        count,
    ))
}

/// Implements `impl:LAB-TSP-EXACT-ORACLE` on the versioned teacher envelope.
pub fn held_karp(matrix: &SymmetricDistanceMatrix) -> Result<ExactTourSolution, ExactTspError> {
    validate_symmetric_matrix(matrix)?;
    let n = usize::from(matrix.city_count);
    let distance = |a, b| matrix_distance(matrix, a, b);
    let (cells, _, work) = paths(n, &distance)?;
    finish(n, &cells, &distance, work).map(|(solution, _)| solution)
}

pub fn held_karp_directed(
    matrix: &DirectedDistanceMatrix,
) -> Result<ExactTourSolution, ExactTspError> {
    let n = usize::from(matrix.city_count);
    let distance = |a, b| matrix.distance(a, b);
    let (cells, _, work) = paths(n, &distance)?;
    finish(n, &cells, &distance, work).map(|(solution, _)| solution)
}

#[cfg(feature = "loomlab-atomic-metric-pilot")]
pub(crate) struct OptimalArcCounts {
    pub cost: u64,
    pub tours: u64,
    pub arcs: Box<[u64]>,
    pub work: u64,
}

/// Count occurrences in the optimal-path DAG. A suffix count is the number
/// of optimal continuations, independent of the minimal prefix chosen.
/// Thus prefix_count * suffix_count counts tours using each predecessor arc.
/// Each rooted directed tour uses each arc at most once. No edge bitmap or
/// enumeration of the factorial family is needed.
#[cfg(feature = "loomlab-atomic-metric-pilot")]
pub(crate) fn optimal_arc_counts(
    n: usize,
    distance: impl Fn(usize, usize) -> u64,
) -> Result<OptimalArcCounts, ExactTspError> {
    let (cells, resources, work) = paths(n, &distance)?;
    let (solution, tours) = finish(n, &cells, &distance, work)?;
    let mut work = solution.work;
    let full = resources.state_count - 1;
    let mut suffix = allocate::<u64>(resources.cell_count)?;
    let mut arcs = allocate::<u64>(n * n)?;
    for last in 1..n {
        add_work(&mut work)?;
        let cell = cells[full * n + last];
        if cell.paths != 0
            && cell
                .cost
                .checked_add(distance(last, 0))
                .ok_or(ExactTspError::CostOverflow)?
                == solution.cost
        {
            suffix[full * n + last] = 1;
            arcs[last * n] = cell.paths;
        }
    }
    for mask in (1..resources.state_count).rev() {
        let mut lasts = mask;
        while lasts != 0 {
            let bit = 1_usize << lasts.trailing_zeros();
            lasts ^= bit;
            let last = bit.trailing_zeros() as usize + 1;
            let continuations = suffix[mask * n + last];
            if continuations == 0 {
                continue;
            }
            let previous_mask = mask ^ bit;
            if previous_mask == 0 {
                arcs[last] = continuations;
                continue;
            }
            let mut previous_bits = previous_mask;
            while previous_bits != 0 {
                let previous_bit = 1_usize << previous_bits.trailing_zeros();
                previous_bits ^= previous_bit;
                let previous = previous_bit.trailing_zeros() as usize + 1;
                let cell = cells[previous_mask * n + previous];
                if cell.paths == 0 {
                    continue;
                }
                add_work(&mut work)?;
                if cell
                    .cost
                    .checked_add(distance(previous, last))
                    .ok_or(ExactTspError::CostOverflow)?
                    != cells[mask * n + last].cost
                {
                    continue;
                }
                let index = previous_mask * n + previous;
                suffix[index] = suffix[index]
                    .checked_add(continuations)
                    .ok_or(ExactTspError::CountOverflow)?;
                let count = cell
                    .paths
                    .checked_mul(continuations)
                    .ok_or(ExactTspError::CountOverflow)?;
                arcs[previous * n + last] = arcs[previous * n + last]
                    .checked_add(count)
                    .ok_or(ExactTspError::CountOverflow)?;
            }
        }
    }
    // Every optimum has exactly one incoming and outgoing arc at each city.
    for city in 0..n {
        let outgoing = (0..n)
            .try_fold(0_u64, |sum, v| sum.checked_add(arcs[city * n + v]))
            .ok_or(ExactTspError::CountOverflow)?;
        let incoming = (0..n)
            .try_fold(0_u64, |sum, v| sum.checked_add(arcs[v * n + city]))
            .ok_or(ExactTspError::CountOverflow)?;
        if incoming != tours || outgoing != tours {
            return Err(ExactTspError::InvalidTeacherInvariant);
        }
    }
    Ok(OptimalArcCounts {
        cost: solution.cost,
        tours,
        arcs: arcs.into_boxed_slice(),
        work,
    })
}

pub fn exhaustive_tsp(
    matrix: &SymmetricDistanceMatrix,
) -> Result<ExactTourSolution, ExactTspError> {
    validate_symmetric_matrix(matrix)?;
    exhaustive(usize::from(matrix.city_count), |a, b| {
        matrix_distance(matrix, a, b)
    })
}

pub fn exhaustive_tsp_directed(
    matrix: &DirectedDistanceMatrix,
) -> Result<ExactTourSolution, ExactTspError> {
    exhaustive(usize::from(matrix.city_count), |a, b| matrix.distance(a, b))
}

fn exhaustive(
    n: usize,
    distance: impl Fn(usize, usize) -> u64,
) -> Result<ExactTourSolution, ExactTspError> {
    if !(2..=EXHAUSTIVE_TSP_MAX_CITIES).contains(&n) {
        return Err(ExactTspError::UnsupportedSize(n));
    }
    let mut cities = (1..n as u16).collect::<Vec<_>>();
    let mut best: Option<(u64, Vec<u16>)> = None;
    let mut failure = None;
    let mut work = 0;
    permute(&mut cities, 0, &mut |permutation| {
        if failure.is_some() {
            return;
        }
        work += 1;
        let mut tour = vec![0];
        tour.extend_from_slice(permutation);
        let cost = match cost_of_tour(&tour, &distance) {
            Ok(cost) => cost,
            Err(error) => {
                failure = Some(error);
                return;
            }
        };
        if best
            .as_ref()
            .is_none_or(|(old, path)| (cost, &tour) < (*old, path))
        {
            best = Some((cost, tour));
        }
    });
    if let Some(error) = failure {
        return Err(error);
    }
    let (cost, tour) = best.ok_or(ExactTspError::InvalidTeacherInvariant)?;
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

fn validate_cities(n: usize, tour: &[u16]) -> Result<(), ExactTspError> {
    if n == 0 || tour.len() != n || tour.first() != Some(&0) {
        return Err(ExactTspError::InvalidTour);
    }
    let mut seen = vec![false; n];
    for &city in tour {
        let city = usize::from(city);
        if city >= n || seen[city] {
            return Err(ExactTspError::InvalidTour);
        }
        seen[city] = true;
    }
    Ok(())
}

pub fn validate_tour(matrix: &SymmetricDistanceMatrix, tour: &[u16]) -> Result<(), ExactTspError> {
    validate_symmetric_matrix(matrix)?;
    validate_cities(usize::from(matrix.city_count), tour)
}

fn cost_of_tour(
    tour: &[u16],
    distance: &impl Fn(usize, usize) -> u64,
) -> Result<u64, ExactTspError> {
    let mut cost = 0_u64;
    for i in 0..tour.len() {
        cost = cost
            .checked_add(distance(
                usize::from(tour[i]),
                usize::from(tour[(i + 1) % tour.len()]),
            ))
            .ok_or(ExactTspError::CostOverflow)?;
    }
    Ok(cost)
}

pub fn tour_cost(matrix: &SymmetricDistanceMatrix, tour: &[u16]) -> Result<u64, ExactTspError> {
    validate_tour(matrix, tour)?;
    cost_of_tour(tour, &|a, b| matrix_distance(matrix, a, b))
}

pub fn tour_cost_directed(
    matrix: &DirectedDistanceMatrix,
    tour: &[u16],
) -> Result<u64, ExactTspError> {
    validate_cities(usize::from(matrix.city_count), tour)?;
    cost_of_tour(tour, &|a, b| matrix.distance(a, b))
}

#[cfg(test)]
mod teacher_tests {
    use super::*;
    use crate::loomlab::fingerprint::{StableArtifactHash, semantic_identity};

    fn symmetric(n: u16, upper: Vec<u64>) -> SymmetricDistanceMatrix {
        SymmetricDistanceMatrix {
            city_count: n,
            upper_triangle: upper.into_boxed_slice(),
            content_hash: StableArtifactHash(semantic_identity(
                "test.teacher.review",
                "regressions",
            )),
        }
    }

    #[test]
    fn teacher_directed_cost_and_tour_match_exhaustive() {
        let matrix = DirectedDistanceMatrix::try_new(
            4,
            vec![0, 1, 8, 9, 9, 0, 1, 8, 8, 9, 0, 1, 1, 8, 9, 0],
        )
        .unwrap();
        let solution = held_karp_directed(&matrix).unwrap();
        assert_eq!(solution.cost, 4);
        assert_eq!(&*solution.tour, &[0, 1, 2, 3]);
        assert_eq!(
            solution.cost,
            exhaustive_tsp_directed(&matrix).unwrap().cost
        );
        assert_eq!(
            tour_cost_directed(&matrix, &solution.tour).unwrap(),
            solution.cost
        );
        assert_eq!(
            tour_cost_directed(&matrix, &[0, 1, 1, 3]),
            Err(ExactTspError::InvalidTour)
        );
        assert_eq!(
            tour_cost_directed(&matrix, &[1, 2, 3, 0]),
            Err(ExactTspError::InvalidTour)
        );
        assert!(matrix.cost(4, 0).is_none());
        // C398-04: retain legacy tie choice, which differs from lexicographic enumeration.
        let tied = symmetric(4, vec![1; 6]);
        let dp = held_karp(&tied).unwrap();
        let exhaustive = exhaustive_tsp(&tied).unwrap();
        assert_eq!((dp.cost, exhaustive.cost), (4, 4));
        assert_eq!(&*dp.tour, &[0, 3, 2, 1]);
        assert_eq!(&*exhaustive.tour, &[0, 1, 2, 3]);
    }

    #[test]
    fn teacher_limits_shapes_and_overflow_are_explicit_unknowns() {
        let resources = exact_teacher_resources(EXACT_TEACHER_MAX_CITIES).unwrap();
        assert!(resources.table_bytes <= EXACT_TEACHER_MAX_TABLE_BYTES);
        assert!(resources.work_bound <= EXACT_TEACHER_MAX_WORK);
        assert_eq!(
            resources.maximum_rooted_tour_count,
            2_432_902_008_176_640_000
        );
        assert_eq!(
            exact_teacher_resources(22),
            Err(ExactTspError::UnsupportedSize(22))
        );
        assert_eq!(
            exact_teacher_resources(0),
            Err(ExactTspError::UnsupportedSize(0))
        );
        assert_eq!(
            exact_teacher_resources(1),
            Err(ExactTspError::UnsupportedSize(1))
        );
        assert_eq!(
            exact_teacher_resources(usize::MAX),
            Err(ExactTspError::UnsupportedSize(usize::MAX))
        );
        assert_eq!(
            DirectedDistanceMatrix::try_new(2, vec![0, 1, 2]),
            Err(ExactTspError::InvalidMatrix)
        );
        assert_eq!(
            DirectedDistanceMatrix::try_new(2, vec![1, 1, 2, 0]),
            Err(ExactTspError::InvalidMatrix)
        );
        let overflow = DirectedDistanceMatrix::try_new(2, vec![0, u64::MAX, 1, 0]).unwrap();
        assert_eq!(
            held_karp_directed(&overflow),
            Err(ExactTspError::CostOverflow)
        );
        assert_eq!(
            exhaustive_tsp_directed(&overflow),
            Err(ExactTspError::CostOverflow)
        );
        let transition_overflow =
            DirectedDistanceMatrix::try_new(3, vec![0, u64::MAX, 1, 1, 0, 1, 1, 1, 0]).unwrap();
        assert_eq!(
            held_karp_directed(&transition_overflow),
            Err(ExactTspError::CostOverflow)
        );
        let maximum = DirectedDistanceMatrix::try_new(2, vec![0, u64::MAX, 0, 0]).unwrap();
        assert_eq!(held_karp_directed(&maximum).unwrap().cost, u64::MAX);
        assert_eq!(exhaustive_tsp_directed(&maximum).unwrap().cost, u64::MAX);
        // Exact J F04 witness: a fitting incumbent precedes an overflowing tour.
        let w = 4_611_686_018_427_387_903;
        let later_overflow = symmetric(4, vec![w, w + 2, w, w, w + 2, w]);
        assert_eq!(tour_cost(&later_overflow, &[0, 1, 2, 3]), Ok(u64::MAX - 3));
        assert_eq!(
            exhaustive_tsp(&later_overflow),
            Err(ExactTspError::CostOverflow)
        );
        // Capacity overflow is deterministic and does not attempt a physical OOM.
        assert!(matches!(
            allocate::<PathCell>(usize::MAX),
            Err(ExactTspError::AllocationFailed)
        ));
    }
}
#[cfg(test)]
mod codex_l_0033 {
    use super::*;
    use crate::loomlab::fingerprint::{StableArtifactHash, semantic_identity};

    #[test]
    fn exhaustive_reports_nonoptimal_tour_overflow_without_panic() {
        let w = 4_611_686_018_427_387_903_u64;
        let matrix = SymmetricDistanceMatrix {
            city_count: 4,
            upper_triangle: Box::new([w, w + 2, w, w, w + 2, w]),
            content_hash: StableArtifactHash(semantic_identity("test.matrix", "l0033-f04")),
        };
        assert!(crate::loomlab::tsp::is_finite_metric(&matrix));
        assert_eq!(tour_cost(&matrix, &[0, 1, 2, 3]), Ok(u64::MAX - 3));
        assert_eq!(
            tour_cost(&matrix, &[0, 2, 1, 3]),
            Err(ExactTspError::CostOverflow)
        );
        let observed = std::panic::catch_unwind(|| exhaustive_tsp(&matrix));
        assert!(
            matches!(observed, Ok(Err(ExactTspError::CostOverflow))),
            "overflow must be an explicit error: {observed:?}"
        );
        let ordinary = SymmetricDistanceMatrix {
            city_count: 4,
            upper_triangle: Box::new([100, 102, 100, 100, 102, 100]),
            content_hash: matrix.content_hash,
        };
        assert_eq!(exhaustive_tsp(&ordinary).unwrap().cost, 400);
    }
}
