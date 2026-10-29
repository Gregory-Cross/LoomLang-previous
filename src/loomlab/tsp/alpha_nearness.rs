//! Exact zero-potential 1-tree alpha-nearness for complete symmetric tables.
//!
//! For a fixed root r, a simple 1-tree is a spanning tree on V minus r plus
//! two distinct edges at r. The unrestricted minimum uses an MST. Alpha(e)
//! is min_cost(1-tree containing e) minus that minimum. These scores rank
//! candidates; they are not TSP optimal-edge labels, domination proofs, or
//! learned guidance.
//!
//! No triangle inequality or positive-cost premise is needed. The root is
//! explicit and node potentials are fixed to zero. Tables with fewer than
//! three cities have no simple 1-tree under this convention and are refused.

use crate::loomlab::fingerprint::StableArtifactHash;
use crate::loomlab::representation::{SymmetricDistanceMatrix, WeightedEdge};
use crate::loomlab::tsp::catalog::{hash_matrix, matrix_distance};

/// Caller-selected work/storage ceiling, not an admitted problem-size claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlphaNearnessBudget {
    pub max_cities: usize,
}

/// Every error leaves the requested result unknown; no partial score is returned.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AlphaNearnessError {
    #[error("a simple 1-tree requires at least three cities, received {0}")]
    TooFewCities(usize),
    #[error("city count {requested} exceeds caller limit {limit}")]
    CityLimit { requested: usize, limit: usize },
    #[error("root {root} is outside city count {city_count}")]
    InvalidRoot { root: u16, city_count: u16 },
    #[error("packed symmetric table has {actual} entries, expected {expected}")]
    InvalidMatrixLength { expected: usize, actual: usize },
    #[error("size arithmetic overflowed")]
    SizeOverflow,
    #[error("allocation for the requested baseline failed")]
    AllocationFailed,
    #[error("cost arithmetic overflowed")]
    CostOverflow,
    #[error("derived MST violated the path-exchange invariant")]
    InconsistentTree,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MinimumOneTree {
    city_count: u16,
    root: u16,
    edges: Vec<WeightedEdge>,
    cost: u128,
    source_matrix_hash: StableArtifactHash,
}

impl MinimumOneTree {
    pub fn city_count(&self) -> u16 {
        self.city_count
    }
    pub fn root(&self) -> u16 {
        self.root
    }
    /// Canonical endpoint order left < right; deterministic construction order.
    pub fn edges(&self) -> &[WeightedEdge] {
        &self.edges
    }
    /// A 1-tree has n edges; u128 represents n * u64::MAX for every u16 n.
    pub fn cost(&self) -> u128 {
        self.cost
    }
    /// Recomputed from the actual table, never trusted from caller metadata.
    pub fn source_matrix_hash(&self) -> StableArtifactHash {
        self.source_matrix_hash
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlphaCandidate {
    pub neighbor: u16,
    pub alpha: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlphaNearness {
    tree: MinimumOneTree,
    // Same upper-triangle order as SymmetricDistanceMatrix; no diagonal cells.
    values: Vec<u64>,
}

impl AlphaNearness {
    pub fn one_tree(&self) -> &MinimumOneTree {
        &self.tree
    }
    pub fn upper_triangle(&self) -> &[u64] {
        &self.values
    }
    /// None denotes a self-edge or an out-of-range city, not an alpha of zero.
    pub fn alpha(&self, left: u16, right: u16) -> Option<u64> {
        let n = usize::from(self.tree.city_count);
        let (left, right) = (usize::from(left), usize::from(right));
        if left >= n || right >= n || left == right {
            return None;
        }
        Some(self.values[edge_index(n, left, right)])
    }

    /// Each row contains min(k, n-1) distinct neighbors, ordered by
    /// (alpha, neighbor ID). Lists are per-node and need not be reciprocal.
    /// k=0 gives empty rows; k>=n-1 gives all available neighbors.
    pub fn candidate_lists(
        &self,
        k: usize,
    ) -> Result<Vec<Vec<AlphaCandidate>>, AlphaNearnessError> {
        let n = usize::from(self.tree.city_count);
        let keep = k.min(n - 1);
        let mut result = reserved(n)?;
        if keep == 0 {
            for _ in 0..n {
                result.push(Vec::new());
            }
            return Ok(result);
        }
        let mut scratch = reserved(n - 1)?;
        for left in 0..n {
            scratch.clear();
            for right in 0..n {
                if left != right {
                    scratch.push(AlphaCandidate {
                        neighbor: right as u16,
                        alpha: self.values[edge_index(n, left, right)],
                    });
                }
            }
            scratch.sort_unstable_by_key(|edge| (edge.alpha, edge.neighbor));
            let mut row = reserved(keep)?;
            row.extend_from_slice(&scratch[..keep]);
            result.push(row);
        }
        Ok(result)
    }
}

fn reserved<T>(len: usize) -> Result<Vec<T>, AlphaNearnessError> {
    let mut values = Vec::new();
    values
        .try_reserve_exact(len)
        .map_err(|_| AlphaNearnessError::AllocationFailed)?;
    Ok(values)
}

fn filled<T: Clone>(len: usize, value: T) -> Result<Vec<T>, AlphaNearnessError> {
    let mut values = reserved(len)?;
    values.resize(len, value);
    Ok(values)
}

fn validate(
    matrix: &SymmetricDistanceMatrix,
    root: u16,
    budget: AlphaNearnessBudget,
) -> Result<usize, AlphaNearnessError> {
    let n = usize::from(matrix.city_count);
    if n < 3 {
        return Err(AlphaNearnessError::TooFewCities(n));
    }
    if n > budget.max_cities {
        return Err(AlphaNearnessError::CityLimit {
            requested: n,
            limit: budget.max_cities,
        });
    }
    if root >= matrix.city_count {
        return Err(AlphaNearnessError::InvalidRoot {
            root,
            city_count: matrix.city_count,
        });
    }
    let entries = n
        .checked_mul(n - 1)
        .ok_or(AlphaNearnessError::SizeOverflow)?
        / 2;
    if matrix.upper_triangle.len() != entries {
        return Err(AlphaNearnessError::InvalidMatrixLength {
            expected: entries,
            actual: matrix.upper_triangle.len(),
        });
    }
    Ok(n)
}

// All callers have validated u16 city counts and distinct in-range endpoints.
fn edge_index(n: usize, left: usize, right: usize) -> usize {
    let (left, right) = (left.min(right), left.max(right));
    left * (2 * n - left - 1) / 2 + right - left - 1
}

fn edge_key(weight: u64, left: usize, right: usize) -> (u64, usize, usize) {
    (weight, left.min(right), left.max(right))
}

/// Dense Prim on the non-root vertices, then the two cheapest root edges.
/// MST ties use (weight, canonical left ID, canonical right ID), starting at
/// the smallest non-root city. Root-edge ties use (weight, neighbor ID).
/// O(n^2) time, O(n) auxiliary storage; accepts even u64::MAX edge costs.
pub fn minimum_one_tree(
    matrix: &SymmetricDistanceMatrix,
    root: u16,
    budget: AlphaNearnessBudget,
) -> Result<MinimumOneTree, AlphaNearnessError> {
    let n = validate(matrix, root, budget)?;
    let r = usize::from(root);
    let start = if r == 0 { 1 } else { 0 };
    let mut selected = filled(n, false)?;
    let mut best: Vec<Option<(u64, usize)>> = filled(n, None)?;
    let mut edges = reserved(n)?;
    let mut cost = 0_u128;
    selected[start] = true;
    for (city, slot) in best.iter_mut().enumerate() {
        if city != r && city != start {
            *slot = Some((matrix_distance(matrix, start, city), start));
        }
    }
    for _ in 0..n - 2 {
        let choice = (0..n)
            .filter(|&city| city != r && !selected[city])
            .filter_map(|city| {
                best[city].map(|(weight, parent)| (edge_key(weight, parent, city), parent, city))
            })
            .min_by_key(|&(key, _, _)| key)
            .ok_or(AlphaNearnessError::InconsistentTree)?;
        let ((weight, left, right), _, city) = choice;
        edges.push(WeightedEdge {
            left: left as u16,
            right: right as u16,
            weight,
        });
        cost = cost
            .checked_add(u128::from(weight))
            .ok_or(AlphaNearnessError::CostOverflow)?;
        selected[city] = true;
        for next in 0..n {
            if next == r || selected[next] {
                continue;
            }
            let weight = matrix_distance(matrix, city, next);
            if best[next].is_none_or(|(old, parent)| {
                edge_key(weight, city, next) < edge_key(old, parent, next)
            }) {
                best[next] = Some((weight, city));
            }
        }
    }
    let first = (0..n)
        .filter(|&city| city != r)
        .map(|city| (matrix_distance(matrix, r, city), city))
        .min()
        .ok_or(AlphaNearnessError::InconsistentTree)?;
    let second = (0..n)
        .filter(|&city| city != r && city != first.1)
        .map(|city| (matrix_distance(matrix, r, city), city))
        .min()
        .ok_or(AlphaNearnessError::InconsistentTree)?;
    for (weight, city) in [first, second] {
        let (_, left, right) = edge_key(weight, r, city);
        edges.push(WeightedEdge {
            left: left as u16,
            right: right as u16,
            weight,
        });
        cost = cost
            .checked_add(u128::from(weight))
            .ok_or(AlphaNearnessError::CostOverflow)?;
    }
    Ok(MinimumOneTree {
        city_count: matrix.city_count,
        root,
        edges,
        cost,
        source_matrix_hash: hash_matrix(matrix.city_count, &matrix.upper_triangle),
    })
}

/// Computes all exact edge alphas in O(n^2) time and O(n^2) storage.
/// For non-root e=(u,v), alpha=w(e)-max_weight_on_MST_path(u,v).
/// At the root, an unselected edge replaces the second-cheapest root edge.
/// A zero alpha means a minimum 1-tree can contain e, not an optimal TSP tour.
pub fn symmetric_alpha_nearness(
    matrix: &SymmetricDistanceMatrix,
    root: u16,
    budget: AlphaNearnessBudget,
) -> Result<AlphaNearness, AlphaNearnessError> {
    let tree = minimum_one_tree(matrix, root, budget)?;
    let n = usize::from(tree.city_count);
    let r = usize::from(root);
    let mut values = filled(matrix.upper_triangle.len(), 0_u64)?;
    // Flat adjacency avoids an allocation per vertex.
    let mut heads = filled(n, None)?;
    let arc_count = (n - 2)
        .checked_mul(2)
        .ok_or(AlphaNearnessError::SizeOverflow)?;
    let mut arcs: Vec<(usize, u64, Option<usize>)> = reserved(arc_count)?;
    for edge in tree
        .edges
        .iter()
        .filter(|edge| edge.left != root && edge.right != root)
    {
        let (a, b) = (usize::from(edge.left), usize::from(edge.right));
        arcs.push((b, edge.weight, heads[a]));
        heads[a] = Some(arcs.len() - 1);
        arcs.push((a, edge.weight, heads[b]));
        heads[b] = Some(arcs.len() - 1);
    }
    let mut stack = reserved(n)?;
    for source in 0..n {
        if source == r {
            continue;
        }
        stack.clear();
        stack.push((source, n, 0_u64));
        while let Some((city, parent, maximum)) = stack.pop() {
            if city > source {
                let weight = matrix_distance(matrix, source, city);
                values[edge_index(n, source, city)] = weight
                    .checked_sub(maximum)
                    .ok_or(AlphaNearnessError::InconsistentTree)?;
            }
            let mut arc = heads[city];
            while let Some(index) = arc {
                let (next, weight, following) = arcs[index];
                if next != parent {
                    stack.push((next, city, maximum.max(weight)));
                }
                arc = following;
            }
        }
    }
    let mut root_edges = tree
        .edges
        .iter()
        .filter(|edge| edge.left == root || edge.right == root);
    let first = root_edges
        .next()
        .ok_or(AlphaNearnessError::InconsistentTree)?;
    let second = root_edges
        .next()
        .ok_or(AlphaNearnessError::InconsistentTree)?;
    for city in 0..n {
        if city == r {
            continue;
        }
        let key = edge_key(matrix_distance(matrix, r, city), r, city);
        let selected = [(first.left, first.right), (second.left, second.right)]
            .contains(&(key.1 as u16, key.2 as u16));
        values[edge_index(n, r, city)] = if selected {
            0
        } else {
            key.0
                .checked_sub(second.weight)
                .ok_or(AlphaNearnessError::InconsistentTree)?
        };
    }
    Ok(AlphaNearness { tree, values })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matrix(n: usize, mut weight: impl FnMut(usize, usize) -> u64) -> SymmetricDistanceMatrix {
        let mut values = Vec::new();
        for a in 0..n {
            for b in a + 1..n {
                values.push(weight(a, b));
            }
        }
        SymmetricDistanceMatrix {
            city_count: n as u16,
            content_hash: hash_matrix(n as u16, &values),
            upper_triangle: values.into_boxed_slice(),
        }
    }
    fn budget(n: usize) -> AlphaNearnessBudget {
        AlphaNearnessBudget { max_cities: n }
    }

    // Independent exhaustive set enumeration, not the path-exchange formula.
    // n<=6 here: enumerate every non-root spanning tree and every root pair.
    fn exhaustive(matrix: &SymmetricDistanceMatrix, root: usize) -> (u128, Vec<u128>) {
        let n = usize::from(matrix.city_count);
        assert!((3..=6).contains(&n));
        let all: Vec<_> = (0..n)
            .flat_map(|a| (a + 1..n).map(move |b| (a, b)))
            .map(|(a, b)| (a, b, matrix_distance(matrix, a, b)))
            .collect();
        let nonroot: Vec<_> = all
            .iter()
            .enumerate()
            .filter(|(_, e)| e.0 != root && e.1 != root)
            .map(|(i, _)| i)
            .collect();
        let incident: Vec<_> = all
            .iter()
            .enumerate()
            .filter(|(_, e)| e.0 == root || e.1 == root)
            .map(|(i, _)| i)
            .collect();
        let mut best = None;
        let mut forced: Vec<Option<u128>> = vec![None; all.len()];
        for mask in 0_u64..1_u64 << nonroot.len() {
            if mask.count_ones() as usize != n - 2 {
                continue;
            }
            let chosen: Vec<_> = nonroot
                .iter()
                .enumerate()
                .filter(|(bit, _)| mask & (1 << bit) != 0)
                .map(|(_, i)| *i)
                .collect();
            let mut seen = vec![false; n];
            seen[(0..n).find(|&v| v != root).unwrap()] = true;
            loop {
                let before = seen.clone();
                for &i in &chosen {
                    let (a, b, _) = all[i];
                    if seen[a] || seen[b] {
                        seen[a] = true;
                        seen[b] = true;
                    }
                }
                if before == seen {
                    break;
                }
            }
            if (0..n).any(|v| v != root && !seen[v]) {
                continue;
            }
            for a in 0..incident.len() {
                for b in a + 1..incident.len() {
                    let mut edges = chosen.clone();
                    edges.extend([incident[a], incident[b]]);
                    let cost: u128 = edges.iter().map(|&i| u128::from(all[i].2)).sum();
                    best = Some(best.map_or(cost, |old: u128| old.min(cost)));
                    for &i in &edges {
                        forced[i] = Some(forced[i].map_or(cost, |old| old.min(cost)));
                    }
                }
            }
        }
        (
            best.unwrap(),
            forced.into_iter().map(Option::unwrap).collect(),
        )
    }

    #[test]
    fn alpha_zero_on_tree_and_symmetric() {
        for n in 3..=8 {
            for root in 0..n {
                let input = matrix(n, |a, b| ((a * 37 + b * 19 + a * b * 13) % 23) as u64);
                let result = symmetric_alpha_nearness(&input, root as u16, budget(n)).unwrap();
                assert_eq!(result.one_tree().edges().len(), n);
                assert_eq!(
                    result
                        .one_tree()
                        .edges()
                        .iter()
                        .filter(|e| e.left == root as u16 || e.right == root as u16)
                        .count(),
                    2
                );
                for e in result.one_tree().edges() {
                    assert_eq!(result.alpha(e.left, e.right), Some(0));
                }
                for a in 0..n {
                    for b in a + 1..n {
                        assert_eq!(
                            result.alpha(a as u16, b as u16),
                            result.alpha(b as u16, a as u16)
                        );
                    }
                }
                assert_eq!(result.alpha(root as u16, root as u16), None);
                assert_eq!(result.alpha(0, n as u16), None);
            }
        }
    }

    #[test]
    fn alpha_matches_exhaustive_forced_one_trees() {
        let mut checked = 0;
        for n in 3..=6 {
            for seed in 0..4 {
                for root in 0..n {
                    let input = matrix(n, |a, b| {
                        ((a * 37 + b * 19 + seed * 11 + a * b * 13) % 17) as u64
                    });
                    let result = symmetric_alpha_nearness(&input, root as u16, budget(n)).unwrap();
                    let (cost, forced) = exhaustive(&input, root);
                    assert_eq!(result.one_tree().cost(), cost);
                    let mut i = 0;
                    for a in 0..n {
                        for b in a + 1..n {
                            assert!(forced[i] >= cost);
                            assert_eq!(
                                u128::from(result.alpha(a as u16, b as u16).unwrap()),
                                forced[i] - cost,
                                "n={n} seed={seed} root={root} edge={a},{b}"
                            );
                            i += 1;
                            checked += 1;
                        }
                    }
                }
            }
        }
        println!("SOURCE alpha_definition_edge_checks={checked}");
    }

    #[test]
    fn alpha_ties_and_candidate_order() {
        let input = matrix(5, |_, _| 7);
        let result = symmetric_alpha_nearness(&input, 3, budget(5)).unwrap();
        assert_eq!(
            result,
            symmetric_alpha_nearness(&input, 3, budget(5)).unwrap()
        );
        assert!(result.upper_triangle().iter().all(|&x| x == 0));
        assert_eq!(
            result
                .one_tree()
                .edges()
                .iter()
                .map(|e| (e.left, e.right))
                .collect::<Vec<_>>(),
            vec![(0, 1), (0, 2), (0, 4), (0, 3), (1, 3)]
        );
        let lists = result.candidate_lists(2).unwrap();
        for (city, row) in lists.iter().enumerate() {
            let wanted: Vec<_> = (0_u16..5)
                .filter(|&v| usize::from(v) != city)
                .take(2)
                .collect();
            assert_eq!(row.iter().map(|e| e.neighbor).collect::<Vec<_>>(), wanted);
        }
        assert!(result.candidate_lists(0).unwrap().iter().all(Vec::is_empty));
        assert!(
            result
                .candidate_lists(usize::MAX)
                .unwrap()
                .iter()
                .all(|row| row.len() == 4)
        );
    }

    #[test]
    fn alpha_candidates_rank_alpha_before_vertex() {
        let values = vec![1, 2, 8, 1, 7, 1];
        let input = SymmetricDistanceMatrix {
            city_count: 4,
            content_hash: hash_matrix(4, &values),
            upper_triangle: values.into_boxed_slice(),
        };
        let result = symmetric_alpha_nearness(&input, 0, budget(4)).unwrap();
        let row = &result.candidate_lists(3).unwrap()[3];
        assert_eq!(
            row.iter()
                .map(|e| (e.neighbor, e.alpha))
                .collect::<Vec<_>>(),
            vec![(2, 0), (0, 6), (1, 6)]
        );
        assert_eq!(result.candidate_lists(1).unwrap()[3][0].neighbor, 2);
    }

    #[test]
    fn alpha_degenerate_sizes_limits_and_bad_tables() {
        for n in 0..3 {
            assert_eq!(
                minimum_one_tree(&matrix(n, |_, _| 0), 0, budget(n)),
                Err(AlphaNearnessError::TooFewCities(n))
            );
        }
        let input = matrix(3, |_, _| 0);
        assert_eq!(
            minimum_one_tree(&input, 0, budget(2)),
            Err(AlphaNearnessError::CityLimit {
                requested: 3,
                limit: 2
            })
        );
        assert_eq!(
            minimum_one_tree(&input, 3, budget(3)),
            Err(AlphaNearnessError::InvalidRoot {
                root: 3,
                city_count: 3
            })
        );
        let mut bad = input.clone();
        bad.upper_triangle = vec![0, 0].into_boxed_slice();
        assert_eq!(
            minimum_one_tree(&bad, 0, budget(3)),
            Err(AlphaNearnessError::InvalidMatrixLength {
                expected: 3,
                actual: 2
            })
        );
        bad.upper_triangle = vec![0, 0, 0, 0].into_boxed_slice();
        assert_eq!(
            minimum_one_tree(&bad, 0, budget(3)),
            Err(AlphaNearnessError::InvalidMatrixLength {
                expected: 3,
                actual: 4
            })
        );
        let result = symmetric_alpha_nearness(&input, 2, budget(3)).unwrap();
        assert_eq!(result.one_tree().cost(), 0);
        assert_eq!(result.upper_triangle(), &[0, 0, 0]);
        assert_eq!(
            reserved::<u8>(usize::MAX),
            Err(AlphaNearnessError::AllocationFailed)
        );
    }

    #[test]
    fn alpha_maximum_u64_costs_are_exact() {
        let input = matrix(4, |_, _| u64::MAX);
        let result = symmetric_alpha_nearness(&input, 0, budget(4)).unwrap();
        assert_eq!(result.one_tree().cost(), 4 * u128::from(u64::MAX));
        assert!(result.upper_triangle().iter().all(|&a| a == 0));
        let input = matrix(4, |a, b| if (a + b) % 2 == 0 { u64::MAX } else { 0 });
        let result = symmetric_alpha_nearness(&input, 1, budget(4)).unwrap();
        let (cost, forced) = exhaustive(&input, 1);
        assert_eq!(result.one_tree().cost(), cost);
        for (i, &alpha) in result.upper_triangle().iter().enumerate() {
            assert_eq!(u128::from(alpha), forced[i] - cost);
        }
    }

    #[test]
    fn alpha_hashes_actual_costs_and_preserves_input() {
        let mut input = matrix(4, |a, b| (a + b) as u64);
        let stale = input.content_hash;
        input.upper_triangle[0] = 999;
        let before = input.clone();
        let result = symmetric_alpha_nearness(&input, 0, budget(4)).unwrap();
        assert_eq!(input, before);
        assert_eq!(
            result.one_tree().source_matrix_hash(),
            hash_matrix(4, &input.upper_triangle)
        );
        assert_ne!(result.one_tree().source_matrix_hash(), stale);
    }
}
