use crate::loomlab::atomic_metric::CanonicalEdgeId;
use crate::loomlab::fingerprint::StableProblemHash;
use crate::loomlab::metrics::WorkUnits;
use crate::loomlab::representation::SymmetricDistanceMatrix;
use crate::loomlab::tsp::exact::{
    DirectedDistanceMatrix, optimal_arc_counts, validate_symmetric_matrix,
};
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
    /// its two orientations for symmetric n>=3; n=2 has one rooted tour.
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
/// deployable proof object. Counts paths, not edge bitsets: no 64-edge limit.
pub fn exact_optimal_edge_support(
    problem: StableProblemHash,
    matrix: &SymmetricDistanceMatrix,
) -> Result<(CanonicalEdgeLabelTable, WorkUnits), EdgeSupportAuditError> {
    validate_symmetric_matrix(matrix)?;
    let n = usize::from(matrix.city_count);
    let result = optimal_arc_counts(n, |a, b| matrix_distance(matrix, a, b))?;
    let mut labels = Vec::with_capacity(n * (n - 1) / 2);
    for left in 0..n {
        for right in (left + 1)..n {
            // n=2 uses both orientations of its sole undirected edge in
            // one tour. For n>=3 they are disjoint occurrences in a tour.
            let count = if n == 2 {
                result.tours
            } else {
                result.arcs[left * n + right]
                    .checked_add(result.arcs[right * n + left])
                    .ok_or(ExactTspError::CountOverflow)?
            };
            labels.push(CanonicalEdgeLabel {
                edge: CanonicalEdgeId {
                    left: left as u16,
                    right: right as u16,
                },
                label: support_label(count, result.tours)?,
            });
        }
    }
    Ok((
        CanonicalEdgeLabelTable {
            problem,
            optimum_cost: result.cost,
            optimal_directed_tour_count: u128::from(result.tours),
            labels: labels.into_boxed_slice(),
        },
        WorkUnits(result.work),
    ))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct DirectedArcId {
    pub from: u16,
    pub to: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DirectedArcLabel {
    pub arc: DirectedArcId,
    pub label: OracleEdgeSupportLabel,
}

/// Rooted directed tours are counted individually, without reversal quotient.
/// Evaluator-only labels: no deployable exclusion or domination certificate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DirectedArcLabelTable {
    pub problem: StableProblemHash,
    pub optimum_cost: u64,
    pub optimal_directed_tour_count: u128,
    pub labels: Box<[DirectedArcLabel]>,
}

impl DirectedArcLabelTable {
    pub fn label(&self, arc: DirectedArcId) -> Option<OracleEdgeSupportLabel> {
        self.labels
            .binary_search_by_key(&arc, |entry| entry.arc)
            .ok()
            .map(|i| self.labels[i].label)
    }
}

pub fn exact_optimal_directed_arc_support(
    problem: StableProblemHash,
    matrix: &DirectedDistanceMatrix,
) -> Result<(DirectedArcLabelTable, WorkUnits), EdgeSupportAuditError> {
    let n = usize::from(matrix.city_count());
    let result = optimal_arc_counts(n, |a, b| matrix.distance(a, b))?;
    let mut labels = Vec::with_capacity(n * (n - 1));
    for from in 0..n {
        for to in 0..n {
            if from == to {
                continue;
            }
            labels.push(DirectedArcLabel {
                arc: DirectedArcId {
                    from: from as u16,
                    to: to as u16,
                },
                label: support_label(result.arcs[from * n + to], result.tours)?,
            });
        }
    }
    Ok((
        DirectedArcLabelTable {
            problem,
            optimum_cost: result.cost,
            optimal_directed_tour_count: u128::from(result.tours),
            labels: labels.into_boxed_slice(),
        },
        WorkUnits(result.work),
    ))
}

fn support_label(count: u64, total: u64) -> Result<OracleEdgeSupportLabel, EdgeSupportAuditError> {
    if total == 0 || count > total {
        return Err(EdgeSupportAuditError::InvalidSupportAggregation);
    }
    Ok(if count == total {
        OracleEdgeSupportLabel::RequiredInEveryOptimum
    } else if count > 0 {
        OracleEdgeSupportLabel::PresentInSomeOptimum
    } else {
        OracleEdgeSupportLabel::AbsentFromEveryOptimum
    })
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

#[cfg(test)]
mod teacher_tests {
    use super::*;
    use crate::loomlab::fingerprint::{StableArtifactHash, semantic_identity};
    use crate::loomlab::tsp::{EXACT_TEACHER_MAX_CITIES, held_karp, held_karp_directed, tour_cost};

    fn problem() -> StableProblemHash {
        StableProblemHash(semantic_identity("test.teacher", "counts"))
    }
    fn symmetric(n: usize, upper: Vec<u64>) -> SymmetricDistanceMatrix {
        SymmetricDistanceMatrix {
            city_count: n as u16,
            upper_triangle: upper.into_boxed_slice(),
            content_hash: StableArtifactHash(semantic_identity("test.teacher.matrix", "counts")),
        }
    }

    // Independent factorial oracle: builds full paths without subset DP,
    // collects each tour's arc set, and intersects/unions sets across optima.
    fn enumerate(c: &[u64], n: usize) -> (u64, u128, Vec<u64>) {
        fn visit(
            c: &[u64],
            n: usize,
            path: &mut Vec<usize>,
            used: &mut [bool],
            best: &mut u64,
            total: &mut u128,
            counts: &mut Vec<u64>,
        ) {
            if path.len() == n {
                let sum = path.windows(2).map(|w| c[w[0] * n + w[1]]).sum::<u64>()
                    + c[*path.last().unwrap() * n];
                if *total == 0 || sum < *best {
                    *best = sum;
                    *total = 0;
                    counts.fill(0);
                }
                if sum == *best {
                    *total += 1;
                    for i in 0..n {
                        counts[path[i] * n + path[(i + 1) % n]] += 1;
                    }
                }
                return;
            }
            for city in 1..n {
                if !used[city] {
                    used[city] = true;
                    path.push(city);
                    visit(c, n, path, used, best, total, counts);
                    path.pop();
                    used[city] = false;
                }
            }
        }
        let mut best = 0;
        let mut total = 0;
        let mut counts = vec![0; n * n];
        visit(
            c,
            n,
            &mut vec![0],
            &mut vec![false; n],
            &mut best,
            &mut total,
            &mut counts,
        );
        (best, total, counts)
    }

    #[test]
    fn teacher_small_directed_and_symmetric_support_match_independent_exhaustion() {
        for n in 2..=7 {
            for seed in 0..6 {
                let c = (0..n * n)
                    .map(|k| {
                        if k / n == k % n {
                            0
                        } else {
                            ((k * 17 + seed * 11 + k / n * seed) % 7) as u64
                        }
                    })
                    .collect::<Vec<_>>();
                let directed = DirectedDistanceMatrix::try_new(n as u16, c.clone()).unwrap();
                let (best, total, counts) = enumerate(&c, n);
                let (table, _) = exact_optimal_directed_arc_support(problem(), &directed).unwrap();
                assert_eq!(
                    (table.optimum_cost, table.optimal_directed_tour_count),
                    (best, total)
                );
                assert_eq!(held_karp_directed(&directed).unwrap().cost, best);
                for entry in &table.labels {
                    let count = counts[usize::from(entry.arc.from) * n + usize::from(entry.arc.to)];
                    let expected = if u128::from(count) == total {
                        OracleEdgeSupportLabel::RequiredInEveryOptimum
                    } else if count > 0 {
                        OracleEdgeSupportLabel::PresentInSomeOptimum
                    } else {
                        OracleEdgeSupportLabel::AbsentFromEveryOptimum
                    };
                    assert_eq!(entry.label, expected);
                }
                let mut upper = Vec::new();
                for a in 0..n {
                    for b in (a + 1)..n {
                        upper.push(c[a * n + b]);
                    }
                }
                let matrix = symmetric(n, upper);
                let full = (0..n * n)
                    .map(|k| matrix_distance(&matrix, k / n, k % n))
                    .collect::<Vec<_>>();
                let (best, total, counts) = enumerate(&full, n);
                let (table, _) = exact_optimal_edge_support(problem(), &matrix).unwrap();
                assert_eq!(
                    (table.optimum_cost, table.optimal_directed_tour_count),
                    (best, total)
                );
                assert_eq!(held_karp(&matrix).unwrap().cost, best);
                for entry in &table.labels {
                    let a = usize::from(entry.edge.left);
                    let b = usize::from(entry.edge.right);
                    let count = if n == 2 {
                        total
                    } else {
                        u128::from(counts[a * n + b] + counts[b * n + a])
                    };
                    let expected = if count == total {
                        OracleEdgeSupportLabel::RequiredInEveryOptimum
                    } else if count > 0 {
                        OracleEdgeSupportLabel::PresentInSomeOptimum
                    } else {
                        OracleEdgeSupportLabel::AbsentFromEveryOptimum
                    };
                    assert_eq!(entry.label, expected);
                }
            }
        }
    }

    #[test]
    fn teacher_directed_orientation_ties_and_two_city_edge_are_exact() {
        let unique = DirectedDistanceMatrix::try_new(
            4,
            vec![0, 1, 9, 9, 9, 0, 1, 9, 9, 9, 0, 1, 1, 9, 9, 0],
        )
        .unwrap();
        let (table, _) = exact_optimal_directed_arc_support(problem(), &unique).unwrap();
        assert_eq!(table.optimal_directed_tour_count, 1);
        assert_eq!(
            table.label(DirectedArcId { from: 0, to: 1 }),
            Some(OracleEdgeSupportLabel::RequiredInEveryOptimum)
        );
        assert_eq!(
            table.label(DirectedArcId { from: 1, to: 0 }),
            Some(OracleEdgeSupportLabel::AbsentFromEveryOptimum)
        );
        let tied = DirectedDistanceMatrix::try_new(4, vec![0; 16]).unwrap();
        let (table, _) = exact_optimal_directed_arc_support(problem(), &tied).unwrap();
        assert_eq!(table.optimal_directed_tour_count, 6);
        assert!(
            table
                .labels
                .iter()
                .all(|x| x.label == OracleEdgeSupportLabel::PresentInSomeOptimum)
        );
        // C398-01: one mixed tied table exercises all three support labels.
        let mixed = DirectedDistanceMatrix::try_new(
            4,
            vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0],
        )
        .unwrap();
        let (mixed_table, _) = exact_optimal_directed_arc_support(problem(), &mixed).unwrap();
        assert_eq!(
            (
                mixed_table.optimum_cost,
                mixed_table.optimal_directed_tour_count
            ),
            (0, 2)
        );
        assert_eq!(
            mixed_table.label(DirectedArcId { from: 3, to: 0 }),
            Some(OracleEdgeSupportLabel::RequiredInEveryOptimum)
        );
        assert_eq!(
            mixed_table.label(DirectedArcId { from: 0, to: 1 }),
            Some(OracleEdgeSupportLabel::PresentInSomeOptimum)
        );
        assert_eq!(
            mixed_table.label(DirectedArcId { from: 0, to: 3 }),
            Some(OracleEdgeSupportLabel::AbsentFromEveryOptimum)
        );
        let two = symmetric(2, vec![0]);
        let (table, _) = exact_optimal_edge_support(problem(), &two).unwrap();
        assert_eq!(table.optimal_directed_tour_count, 1);
        assert_eq!(
            table.labels[0].label,
            OracleEdgeSupportLabel::RequiredInEveryOptimum
        );
    }

    #[test]
    fn teacher_beyond_bitmap_limit_and_largest_admitted_count_are_exact() {
        // 12 cities exceeds both old caps and the old 64-bit undirected bitmap.
        let n = 12;
        let matrix = symmetric(n, vec![1; n * (n - 1) / 2]);
        let (table, _) = exact_optimal_edge_support(problem(), &matrix).unwrap();
        assert_eq!(table.labels.len(), 66);
        assert_eq!(table.optimal_directed_tour_count, 39_916_800);
        assert!(
            table
                .labels
                .iter()
                .all(|x| x.label == OracleEdgeSupportLabel::PresentInSomeOptimum)
        );
        let n = EXACT_TEACHER_MAX_CITIES;
        let c = (0..n * n)
            .map(|k| u64::from(k / n != k % n))
            .collect::<Vec<_>>();
        let matrix = DirectedDistanceMatrix::try_new(n as u16, c).unwrap();
        let (table, _) = exact_optimal_directed_arc_support(problem(), &matrix).unwrap();
        assert_eq!(table.optimum_cost, n as u64);
        assert_eq!(table.optimal_directed_tour_count, 2_432_902_008_176_640_000);
        assert_eq!(table.labels.len(), n * (n - 1));
        assert!(
            table
                .labels
                .iter()
                .all(|x| x.label == OracleEdgeSupportLabel::PresentInSomeOptimum)
        );
    }

    #[test]
    fn teacher_support_refuses_limit_bad_shape_and_overflow_without_labels() {
        let too_large = symmetric(22, vec![1; 231]);
        assert!(matches!(
            exact_optimal_edge_support(problem(), &too_large),
            Err(EdgeSupportAuditError::Exact(
                ExactTspError::UnsupportedSize(22)
            ))
        ));
        let malformed = symmetric(12, vec![1; 3]);
        assert!(matches!(
            exact_optimal_edge_support(problem(), &malformed),
            Err(EdgeSupportAuditError::Exact(ExactTspError::InvalidMatrix))
        ));
        let singleton = symmetric(1, vec![]);
        assert_eq!(tour_cost(&singleton, &[0]), Ok(0));
        assert!(matches!(
            exact_optimal_edge_support(problem(), &singleton),
            Err(EdgeSupportAuditError::Exact(
                ExactTspError::UnsupportedSize(1)
            ))
        ));
        let overflow = symmetric(2, vec![u64::MAX]);
        assert!(matches!(
            exact_optimal_edge_support(problem(), &overflow),
            Err(EdgeSupportAuditError::Exact(ExactTspError::CostOverflow))
        ));
        let directed = DirectedDistanceMatrix::try_new(2, vec![0, u64::MAX, 1, 0]).unwrap();
        assert!(matches!(
            exact_optimal_directed_arc_support(problem(), &directed),
            Err(EdgeSupportAuditError::Exact(ExactTspError::CostOverflow))
        ));
        let transition_overflow =
            DirectedDistanceMatrix::try_new(3, vec![0, u64::MAX, 1, 1, 0, 1, 1, 1, 0]).unwrap();
        assert!(matches!(
            exact_optimal_directed_arc_support(problem(), &transition_overflow),
            Err(EdgeSupportAuditError::Exact(ExactTspError::CostOverflow))
        ));
        // Exact J F03 strict-metric witness, with no zero off-diagonal costs.
        let strict_maximum = symmetric(3, vec![6_148_914_691_236_517_205; 3]);
        let (strict_table, _) = exact_optimal_edge_support(problem(), &strict_maximum).unwrap();
        assert_eq!(
            (
                strict_table.optimum_cost,
                strict_table.optimal_directed_tour_count
            ),
            (u64::MAX, 2)
        );
        assert!(
            strict_table
                .labels
                .iter()
                .all(|x| x.label == OracleEdgeSupportLabel::RequiredInEveryOptimum)
        );
        let symmetric_maximum = symmetric(3, vec![u64::MAX, 0, 0]);
        let (table, _) = exact_optimal_edge_support(problem(), &symmetric_maximum).unwrap();
        assert_eq!(table.optimum_cost, u64::MAX);
        assert_eq!(table.optimal_directed_tour_count, 2);
        assert!(
            table
                .labels
                .iter()
                .all(|x| x.label == OracleEdgeSupportLabel::RequiredInEveryOptimum)
        );
        let maximum = DirectedDistanceMatrix::try_new(2, vec![0, u64::MAX, 0, 0]).unwrap();
        let (table, _) = exact_optimal_directed_arc_support(problem(), &maximum).unwrap();
        assert_eq!(table.optimum_cost, u64::MAX);
        assert!(
            table
                .labels
                .iter()
                .all(|x| x.label == OracleEdgeSupportLabel::RequiredInEveryOptimum)
        );
    }
}
#[cfg(test)]
mod codex_l_0033 {
    use super::*;
    use crate::loomlab::fingerprint::{StableArtifactHash, semantic_identity};

    #[test]
    fn support_accepts_representable_u64_max_optimum() {
        let problem = StableProblemHash(semantic_identity("test.problem", "l0033-f03"));
        for weight in [u64::MAX / 3, 7] {
            let matrix = SymmetricDistanceMatrix {
                city_count: 3,
                upper_triangle: Box::new([weight; 3]),
                content_hash: StableArtifactHash(semantic_identity("test.matrix", "l0033-f03")),
            };
            let (table, _) = exact_optimal_edge_support(problem, &matrix).unwrap();
            assert_eq!(table.optimum_cost, weight * 3);
            assert_eq!(table.optimal_directed_tour_count, 2);
            assert_eq!(table.labels.len(), 3);
            for edge in [
                CanonicalEdgeId { left: 0, right: 1 },
                CanonicalEdgeId { left: 0, right: 2 },
                CanonicalEdgeId { left: 1, right: 2 },
            ] {
                assert_eq!(
                    table.label(edge),
                    Some(OracleEdgeSupportLabel::RequiredInEveryOptimum)
                );
            }
        }
        let overflow = SymmetricDistanceMatrix {
            city_count: 3,
            upper_triangle: Box::new([u64::MAX / 3 + 1; 3]),
            content_hash: StableArtifactHash(semantic_identity(
                "test.matrix",
                "l0033-f03-overflow",
            )),
        };
        assert!(matches!(
            exact_optimal_edge_support(problem, &overflow),
            Err(EdgeSupportAuditError::Exact(ExactTspError::CostOverflow))
        ));
    }
}
