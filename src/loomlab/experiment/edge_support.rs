use crate::loomlab::atomic_metric::CanonicalEdgeId;
use crate::loomlab::fingerprint::StableProblemHash;
use crate::loomlab::metrics::WorkUnits;
use crate::loomlab::representation::SymmetricDistanceMatrix;
use crate::loomlab::tsp::{
    CorpusAccessError, CorpusPartition, ExactTspError, TspCorpusConfig, load_for_induction,
    matrix_distance,
};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OracleEdgeSupportLabel {
    RequiredInEveryOptimum,
    PresentInSomeOptimum,
    AbsentFromEveryOptimum,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct CanonicalEdgeLabel {
    pub edge: CanonicalEdgeId,
    pub label: OracleEdgeSupportLabel,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CanonicalEdgeLabelTable {
    pub problem: StableProblemHash,
    pub optimum_cost: u64,
    /// Counts rooted directed presentations; each undirected tour contributes
    /// its two orientations for symmetric instances.
    pub optimal_directed_tour_count: u128,
    pub labels: Box<[CanonicalEdgeLabel]>,
}

impl CanonicalEdgeLabelTable {
    pub fn label(&self, edge: CanonicalEdgeId) -> Option<OracleEdgeSupportLabel> {
        self.labels
            .binary_search_by_key(&edge, |entry| entry.edge)
            .ok()
            .map(|index| self.labels[index].label)
    }

    pub fn has_multiple_undirected_optima(&self) -> bool {
        self.optimal_directed_tour_count > 2
    }
}

/// Evaluator-only truth. It contains no deployable edge certificate.
/// Implements `impl:LAB-ATOMIC-ORACLE-EDGE-SUPPORT`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EdgeSupportAudit {
    pub total_edges: u64,
    pub oracle_required_edges: u64,
    pub oracle_optional_optimal_edges: u64,
    pub oracle_excluded_edges: u64,
    pub instances_with_multiple_optima: u32,
    pub support_labels_by_edge: Box<[CanonicalEdgeLabelTable]>,
    pub exact_oracle_work: WorkUnits,
}

#[derive(Clone, Copy, Debug)]
struct OptimalPathCell {
    cost: u64,
    any_edges: u64,
    all_edges: u64,
    path_count: u128,
}

impl OptimalPathCell {
    const UNREACHABLE: Self = Self {
        cost: u64::MAX,
        any_edges: 0,
        all_edges: 0,
        path_count: 0,
    };
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum EdgeSupportAuditError {
    #[error(transparent)]
    Corpus(#[from] CorpusAccessError),
    #[error(transparent)]
    Exact(#[from] ExactTspError),
    #[error("optimal-edge support aggregation violated an exact invariant")]
    InvalidSupportAggregation,
}

/// Exact evaluator calculation over all optimal tours without publishing a
/// deployable proof object.
pub fn exact_optimal_edge_support(
    problem: StableProblemHash,
    matrix: &SymmetricDistanceMatrix,
) -> Result<(CanonicalEdgeLabelTable, WorkUnits), EdgeSupportAuditError> {
    let n = usize::from(matrix.city_count);
    if !(2..=10).contains(&n) {
        return Err(ExactTspError::UnsupportedSize(n).into());
    }
    let state_count = 1_usize << (n - 1);
    let mut cells = vec![vec![OptimalPathCell::UNREACHABLE; n]; state_count];
    let mut work = 0_u64;
    for city in 1..n {
        let mask = 1 << (city - 1);
        let edge = edge_bit(n, 0, city)?;
        cells[mask][city] = OptimalPathCell {
            cost: matrix_distance(matrix, 0, city),
            any_edges: edge,
            all_edges: edge,
            path_count: 1,
        };
    }
    for mask in 1..state_count {
        for last in 1..n {
            let last_bit = 1 << (last - 1);
            if mask & last_bit == 0 || mask == last_bit {
                continue;
            }
            let previous_mask = mask ^ last_bit;
            let mut best = OptimalPathCell::UNREACHABLE;
            for previous in 1..n {
                let previous_cell = cells[previous_mask][previous];
                if previous_mask & (1 << (previous - 1)) == 0 || previous_cell.cost == u64::MAX {
                    continue;
                }
                work = work.saturating_add(1);
                let candidate_cost = previous_cell
                    .cost
                    .checked_add(matrix_distance(matrix, previous, last))
                    .ok_or(ExactTspError::CostOverflow)?;
                let added = edge_bit(n, previous, last)?;
                let candidate_any = previous_cell.any_edges | added;
                let candidate_all = previous_cell.all_edges | added;
                if candidate_cost < best.cost {
                    best = OptimalPathCell {
                        cost: candidate_cost,
                        any_edges: candidate_any,
                        all_edges: candidate_all,
                        path_count: previous_cell.path_count,
                    };
                } else if candidate_cost == best.cost {
                    best.any_edges |= candidate_any;
                    best.all_edges &= candidate_all;
                    best.path_count = best
                        .path_count
                        .checked_add(previous_cell.path_count)
                        .ok_or(EdgeSupportAuditError::InvalidSupportAggregation)?;
                }
            }
            cells[mask][last] = best;
        }
    }
    let full = state_count - 1;
    let mut optimum = OptimalPathCell::UNREACHABLE;
    for last in 1..n {
        work = work.saturating_add(1);
        let path = cells[full][last];
        let candidate_cost = path
            .cost
            .checked_add(matrix_distance(matrix, last, 0))
            .ok_or(ExactTspError::CostOverflow)?;
        let closing = edge_bit(n, last, 0)?;
        let candidate_any = path.any_edges | closing;
        let candidate_all = path.all_edges | closing;
        if candidate_cost < optimum.cost {
            optimum = OptimalPathCell {
                cost: candidate_cost,
                any_edges: candidate_any,
                all_edges: candidate_all,
                path_count: path.path_count,
            };
        } else if candidate_cost == optimum.cost {
            optimum.any_edges |= candidate_any;
            optimum.all_edges &= candidate_all;
            optimum.path_count = optimum
                .path_count
                .checked_add(path.path_count)
                .ok_or(EdgeSupportAuditError::InvalidSupportAggregation)?;
        }
    }
    if optimum.cost == u64::MAX || optimum.path_count == 0 {
        return Err(EdgeSupportAuditError::InvalidSupportAggregation);
    }
    let mut labels = Vec::with_capacity(n * (n - 1) / 2);
    for left in 0..n {
        for right in (left + 1)..n {
            let bit = edge_bit(n, left, right)?;
            let label = if optimum.all_edges & bit != 0 {
                OracleEdgeSupportLabel::RequiredInEveryOptimum
            } else if optimum.any_edges & bit != 0 {
                OracleEdgeSupportLabel::PresentInSomeOptimum
            } else {
                OracleEdgeSupportLabel::AbsentFromEveryOptimum
            };
            labels.push(CanonicalEdgeLabel {
                edge: CanonicalEdgeId {
                    left: left as u16,
                    right: right as u16,
                },
                label,
            });
        }
    }
    Ok((
        CanonicalEdgeLabelTable {
            problem,
            optimum_cost: optimum.cost,
            optimal_directed_tour_count: optimum.path_count,
            labels: labels.into_boxed_slice(),
        },
        WorkUnits(work),
    ))
}

/// Audits only the discovery partition obtained through the existing induction
/// access boundary.
pub fn audit_discovery_edge_support(
    config: &TspCorpusConfig,
) -> Result<EdgeSupportAudit, EdgeSupportAuditError> {
    let corpus = load_for_induction(config, CorpusPartition::Discovery)?;
    let mut tables = Vec::with_capacity(corpus.instances.len());
    let mut audit = EdgeSupportAudit {
        total_edges: 0,
        oracle_required_edges: 0,
        oracle_optional_optimal_edges: 0,
        oracle_excluded_edges: 0,
        instances_with_multiple_optima: 0,
        support_labels_by_edge: Box::new([]),
        exact_oracle_work: WorkUnits(0),
    };
    for instance in &corpus.instances {
        let (table, work) =
            exact_optimal_edge_support(instance.problem_hash, &instance.instance.matrix)?;
        audit.total_edges = audit.total_edges.saturating_add(table.labels.len() as u64);
        audit.exact_oracle_work.0 = audit.exact_oracle_work.0.saturating_add(work.0);
        if table.has_multiple_undirected_optima() {
            audit.instances_with_multiple_optima += 1;
        }
        for label in &table.labels {
            match label.label {
                OracleEdgeSupportLabel::RequiredInEveryOptimum => {
                    audit.oracle_required_edges += 1;
                }
                OracleEdgeSupportLabel::PresentInSomeOptimum => {
                    audit.oracle_optional_optimal_edges += 1;
                }
                OracleEdgeSupportLabel::AbsentFromEveryOptimum => {
                    audit.oracle_excluded_edges += 1;
                }
            }
        }
        tables.push(table);
    }
    if audit.oracle_required_edges
        + audit.oracle_optional_optimal_edges
        + audit.oracle_excluded_edges
        != audit.total_edges
    {
        return Err(EdgeSupportAuditError::InvalidSupportAggregation);
    }
    audit.support_labels_by_edge = tables.into_boxed_slice();
    Ok(audit)
}

fn edge_bit(n: usize, left: usize, right: usize) -> Result<u64, EdgeSupportAuditError> {
    let (left, right) = if left < right {
        (left, right)
    } else {
        (right, left)
    };
    if left == right || right >= n {
        return Err(EdgeSupportAuditError::InvalidSupportAggregation);
    }
    let before = left * (2 * n - left - 1) / 2;
    let index = before + (right - left - 1);
    (index < 64)
        .then(|| 1_u64 << index)
        .ok_or(EdgeSupportAuditError::InvalidSupportAggregation)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::fingerprint::{StableArtifactHash, semantic_identity};
    use crate::loomlab::tsp::{TspCorpusConfig, held_karp};

    fn matrix(city_count: u16, upper: &[u64], name: &str) -> SymmetricDistanceMatrix {
        SymmetricDistanceMatrix {
            city_count,
            upper_triangle: upper.to_vec().into_boxed_slice(),
            content_hash: StableArtifactHash(semantic_identity("test.edge-support.matrix", name)),
        }
    }

    #[test]
    fn unique_optimum_distinguishes_required_and_excluded_edges() {
        let matrix = matrix(4, &[1, 2, 1, 1, 2, 1], "unique");
        let problem = StableProblemHash(semantic_identity("test.problem", "unique"));
        let (table, _) = exact_optimal_edge_support(problem, &matrix).unwrap();
        assert_eq!(table.optimum_cost, 4);
        assert_eq!(table.optimal_directed_tour_count, 2);
        assert_eq!(
            table
                .labels
                .iter()
                .filter(|entry| matches!(
                    entry.label,
                    OracleEdgeSupportLabel::RequiredInEveryOptimum
                ))
                .count(),
            4
        );
        assert_eq!(
            table
                .labels
                .iter()
                .filter(|entry| matches!(
                    entry.label,
                    OracleEdgeSupportLabel::AbsentFromEveryOptimum
                ))
                .count(),
            2
        );
    }

    #[test]
    fn multiple_optima_preserve_optional_support_instead_of_forcing_edges() {
        let matrix = matrix(4, &[1, 1, 1, 1, 1, 1], "all-equal");
        let problem = StableProblemHash(semantic_identity("test.problem", "all-equal"));
        let (table, _) = exact_optimal_edge_support(problem, &matrix).unwrap();
        assert!(table.has_multiple_undirected_optima());
        assert_eq!(table.optimal_directed_tour_count, 6);
        assert!(
            table
                .labels
                .iter()
                .all(|entry| matches!(entry.label, OracleEdgeSupportLabel::PresentInSomeOptimum))
        );
    }

    #[test]
    fn support_optimum_matches_existing_exact_oracle() {
        let config = TspCorpusConfig::ci_smoke();
        let corpus = load_for_induction(&config, CorpusPartition::Discovery).unwrap();
        for instance in &corpus.instances {
            let (table, _) =
                exact_optimal_edge_support(instance.problem_hash, &instance.instance.matrix)
                    .unwrap();
            assert_eq!(
                table.optimum_cost,
                held_karp(&instance.instance.matrix).unwrap().cost
            );
        }
    }

    #[test]
    fn structural_v2_discovery_audit_labels_every_edge_deterministically() {
        let config = TspCorpusConfig::structural_extremes_v2();
        let first = audit_discovery_edge_support(&config).unwrap();
        let second = audit_discovery_edge_support(&config).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.support_labels_by_edge.len(), 200);
        assert_eq!(
            first.oracle_required_edges
                + first.oracle_optional_optimal_edges
                + first.oracle_excluded_edges,
            first.total_edges
        );
        assert!(first.total_edges > 0);
        assert!(first.exact_oracle_work.0 > 0);
    }
}
