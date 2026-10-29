use super::oracle::{self, Answer, Error, Label, Limits, Mode};
use crate::loomlab::atomic_metric::CanonicalEdgeId;
use crate::loomlab::experiment::edge_support::{
    DirectedArcId, EdgeSupportAuditError, OracleEdgeSupportLabel,
    exact_optimal_directed_arc_support, exact_optimal_edge_support,
};
use crate::loomlab::fingerprint::{StableProblemHash, semantic_identity};
use crate::loomlab::representation::SymmetricDistanceMatrix;
use crate::loomlab::tsp::DeterministicTspInstance;
use crate::loomlab::tsp::exact::{
    DirectedDistanceMatrix, EXACT_TEACHER_MAX_CITIES, EXACT_TEACHER_MAX_TABLE_BYTES,
    EXACT_TEACHER_MAX_WORK, ExactTspError, exact_teacher_resources, held_karp,
};
use std::time::Instant;

fn limits() -> Limits {
    Limits {
        max_tours: 5040,
        max_work: 1_000_000,
    }
}
fn hash() -> StableProblemHash {
    StableProblemHash(semantic_identity("r0005.synthetic", "no-study-data"))
}
fn factorial(n: usize) -> u128 {
    (1..=n)
        .try_fold(1_u128, |v, k| v.checked_mul(k as u128))
        .unwrap()
}

fn matrix(n: usize, costs: &[u64]) -> Result<SymmetricDistanceMatrix, &'static str> {
    if n < 2
        || n.checked_mul(n) != Some(costs.len())
        || (0..n).any(|i| costs[i * n + i] != 0)
        || (0..n).any(|a| (a + 1..n).any(|b| costs[a * n + b] != costs[b * n + a]))
    {
        return Err("invalid symmetric table");
    }
    let upper = (0..n)
        .flat_map(|a| (a + 1..n).map(move |b| costs[a * n + b]))
        .collect();
    Ok(DeterministicTspInstance::from_upper_triangle(n as u16, upper).matrix)
}

fn label(value: Label) -> OracleEdgeSupportLabel {
    match value {
        Label::All => OracleEdgeSupportLabel::RequiredInEveryOptimum,
        Label::Some => OracleEdgeSupportLabel::PresentInSomeOptimum,
        Label::None => OracleEdgeSupportLabel::AbsentFromEveryOptimum,
    }
}

fn recost(n: usize, c: &[u64], tour: &[usize]) -> u128 {
    assert_eq!(tour.len(), n);
    assert_eq!(tour[0], 0);
    let mut seen = vec![false; n];
    let mut cost = 0_u128;
    for i in 0..n {
        let a = tour[i];
        let b = tour[(i + 1) % n];
        assert!(a < n && b < n && !seen[a]);
        seen[a] = true;
        cost = cost.checked_add(u128::from(c[a * n + b])).unwrap();
    }
    cost
}

fn compare_symmetric(n: usize, costs: &[u64]) -> Answer {
    let oracle = oracle::enumerate(n, costs, Mode::Symmetric, limits()).unwrap();
    let m = matrix(n, costs).unwrap();
    let (teacher, _) = exact_optimal_edge_support(hash(), &m).unwrap();
    assert_eq!(u128::from(teacher.optimum_cost), oracle.optimum);
    assert_eq!(
        teacher.optimal_directed_tour_count,
        oracle.optimal_rooted_tours
    );
    assert_eq!(teacher.labels.len(), oracle.support.len());
    for e in &oracle.support {
        assert_eq!(
            teacher.label(CanonicalEdgeId {
                left: e.from as u16,
                right: e.to as u16
            }),
            Some(label(e.label))
        );
        assert!(e.occurrences <= oracle.optimal_rooted_tours);
    }
    assert_eq!(recost(n, costs, &oracle.witness), oracle.optimum);
    let result = held_karp(&m).unwrap();
    let order: Vec<_> = result.tour.iter().map(|&v| usize::from(v)).collect();
    assert_eq!(recost(n, costs, &order), oracle.optimum);
    oracle
}

fn compare_directed(n: usize, costs: &[u64]) -> Answer {
    let oracle = oracle::enumerate(n, costs, Mode::Directed, limits()).unwrap();
    let m = DirectedDistanceMatrix::try_new(n as u16, costs.to_vec()).unwrap();
    let (teacher, _) = exact_optimal_directed_arc_support(hash(), &m).unwrap();
    assert_eq!(u128::from(teacher.optimum_cost), oracle.optimum);
    assert_eq!(
        teacher.optimal_directed_tour_count,
        oracle.optimal_rooted_tours
    );
    assert_eq!(teacher.labels.len(), oracle.support.len());
    for e in &oracle.support {
        assert_eq!(
            teacher.label(DirectedArcId {
                from: e.from as u16,
                to: e.to as u16
            }),
            Some(label(e.label))
        );
    }
    assert_eq!(recost(n, costs, &oracle.witness), oracle.optimum);
    oracle
}

fn seeded(n: usize, seed: u64, symmetric: bool) -> Vec<u64> {
    let mut state = seed;
    let mut c = vec![0; n * n];
    for a in 0..n {
        for b in 0..n {
            if a == b || (symmetric && b < a) {
                continue;
            }
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            c[a * n + b] = (state >> 24) % 11;
            if symmetric {
                c[b * n + a] = c[a * n + b];
            }
        }
    }
    c
}

#[test]
fn r0005_oracle_permutation_coverage_and_rejections() {
    for n in 2..=8 {
        let c = vec![0; n * n];
        let a = oracle::enumerate(n, &c, Mode::Symmetric, limits()).unwrap();
        assert_eq!(u128::from(a.examined_rooted_tours), factorial(n - 1));
        assert_eq!(a.optimal_rooted_tours, factorial(n - 1));
        assert_eq!(a.optimum, 0);
        assert_eq!(a.mode, Mode::Symmetric);
        assert_eq!(a.n, n);
        for e in a.support {
            assert_eq!(e.occurrences, if n == 2 { 1 } else { 2 * factorial(n - 2) });
        }
    }
    assert_eq!(
        oracle::enumerate(9, &[0; 81], Mode::Symmetric, limits()),
        Err(Error::UnsupportedSize)
    );
    assert_eq!(
        oracle::enumerate(1, &[0], Mode::Symmetric, limits()),
        Err(Error::UnsupportedSize)
    );
    assert_eq!(
        oracle::enumerate(3, &[0; 8], Mode::Symmetric, limits()),
        Err(Error::InvalidTable)
    );
    assert_eq!(
        oracle::enumerate(
            3,
            &[0; 9],
            Mode::Symmetric,
            Limits {
                max_work: 0,
                ..limits()
            }
        ),
        Err(Error::ResourceLimit)
    );
    assert_eq!(
        oracle::enumerate(
            8,
            &[0; 64],
            Mode::Symmetric,
            Limits {
                max_tours: 5039,
                ..limits()
            }
        ),
        Err(Error::ResourceLimit)
    );
}

#[test]
fn r0005_symmetric_teacher_oracle_through_n8() {
    let mut cases = 0;
    let mut edges = 0;
    let mut labels = [0; 3];
    for n in 2..=8 {
        for seed in 0..12 {
            let a = compare_symmetric(n, &seeded(n, seed, true));
            cases += 1;
            edges += a.support.len();
            for e in a.support {
                labels[match e.label {
                    Label::All => 0,
                    Label::Some => 1,
                    Label::None => 2,
                }] += 1;
            }
        }
    }
    assert_eq!(cases, 84);
    assert!(labels.iter().all(|&count| count > 0));
    println!(
        "SOURCE SMALL_SYMMETRIC {}",
        serde_json::json!({"cases":cases,"edges":edges,"all":labels[0],"some":labels[1],"none":labels[2],"maximum_n":8})
    );
}

#[test]
fn r0005_directed_teacher_oracle_through_n8_and_asymmetry_refusal() {
    let mut cases = 0;
    let mut arcs = 0;
    for n in 2..=8 {
        for seed in 0..8 {
            let a = compare_directed(n, &seeded(n, seed, false));
            cases += 1;
            arcs += a.support.len();
        }
    }
    let asymmetric = [0, 1, 3, 2, 0, 1, 1, 4, 0];
    assert_eq!(
        oracle::enumerate(3, &asymmetric, Mode::Symmetric, limits()),
        Err(Error::InvalidTable)
    );
    assert!(matrix(3, &asymmetric).is_err());
    compare_directed(3, &asymmetric);
    println!(
        "SOURCE SMALL_DIRECTED {}",
        serde_json::json!({"cases":cases+1,"arcs_in_seeded_cases":arcs,"maximum_n":8,"symmetric_adapter_asymmetry":"REFUSED"})
    );
}

#[test]
fn r0005_ties_zero_and_two_city_orientation() {
    for n in 2..=8 {
        for cost in [0, 7] {
            let c: Vec<_> = (0..n * n)
                .map(|i| if i / n == i % n { 0 } else { cost })
                .collect();
            let a = compare_symmetric(n, &c);
            assert_eq!(a.optimum, n as u128 * u128::from(cost));
            assert_eq!(a.optimal_rooted_tours, factorial(n - 1));
            assert!(
                a.support
                    .iter()
                    .all(|e| e.label == if n <= 3 { Label::All } else { Label::Some })
            );
            let d = compare_directed(n, &c);
            assert_eq!(d.optimal_rooted_tours, factorial(n - 1));
            assert!(
                d.support
                    .iter()
                    .all(|e| e.label == if n == 2 { Label::All } else { Label::Some })
            );
        }
    }
    let two = oracle::enumerate(2, &[0, 7, 7, 0], Mode::Symmetric, limits()).unwrap();
    assert_eq!(two.support[0].occurrences, 1);
    assert_eq!(two.optimal_rooted_tours, 1);
    assert_eq!(two.optimum, 14);
}

#[test]
fn r0005_finite_maximum_and_checked_overflow_unknowns() {
    let maximum = [0, u64::MAX, 0, u64::MAX, 0, 0, 0, 0, 0];
    let a = compare_symmetric(3, &maximum);
    assert_eq!(a.optimum, u128::from(u64::MAX));
    assert!(a.support.iter().all(|e| e.label == Label::All));
    let unit = u64::MAX / 3;
    let strict = [0, unit, unit, unit, 0, unit, unit, unit, 0];
    assert_eq!(compare_symmetric(3, &strict).optimum, u128::from(u64::MAX));
    let n = 4;
    let mut c = vec![0; n * n];
    c[n + 2] = u64::MAX;
    c[2 * n + 1] = u64::MAX;
    c[2 * n + 3] = 1;
    c[3 * n + 2] = 1;
    let a = oracle::enumerate(n, &c, Mode::Symmetric, limits()).unwrap();
    assert_eq!(a.optimum, 1);
    assert_eq!(a.optimal_rooted_tours, 2);
    let m = matrix(n, &c).unwrap();
    assert_eq!(held_karp(&m), Err(ExactTspError::CostOverflow));
    assert!(matches!(
        exact_optimal_edge_support(hash(), &m),
        Err(EdgeSupportAuditError::Exact(ExactTspError::CostOverflow))
    ));
    let c: Vec<_> = (0..9)
        .map(|i| if i / 3 == i % 3 { 0 } else { u64::MAX })
        .collect();
    let wide = oracle::enumerate(3, &c, Mode::Symmetric, limits()).unwrap();
    assert_eq!(wide.optimum, 3 * u128::from(u64::MAX));
    assert_eq!(
        held_karp(&matrix(3, &c).unwrap()),
        Err(ExactTspError::CostOverflow)
    );
    println!(
        "SOURCE NUMERIC finite_MAX=PASS nonoptimal_overflow=teacher_UNKNOWN_oracle_exact_1 unrepresentable_global=teacher_UNKNOWN"
    );
}

fn closed_form(n: usize, all_ties: bool) {
    let started = Instant::now();
    let mut c: Vec<_> = (0..n * n)
        .map(|i| {
            if i / n == i % n {
                0
            } else {
                if all_ties { 7 } else { 3 }
            }
        })
        .collect();
    if !all_ties {
        for v in 0..n {
            let w = (v + 1) % n;
            c[v * n + w] = 1;
            c[w * n + v] = 1;
        }
    }
    let m = matrix(n, &c).unwrap();
    let plan = exact_teacher_resources(n).unwrap();
    let (answer, work) = exact_optimal_edge_support(hash(), &m).unwrap();
    let expected_cost = if all_ties { 7 * n as u64 } else { n as u64 };
    let expected_count = if all_ties { factorial(n - 1) } else { 2 };
    assert_eq!(answer.optimum_cost, expected_cost);
    assert_eq!(answer.optimal_directed_tour_count, expected_count);
    assert_eq!(answer.labels.len(), n * (n - 1) / 2);
    for edge in &answer.labels {
        let (a, b) = (usize::from(edge.edge.left), usize::from(edge.edge.right));
        let expected = if all_ties {
            OracleEdgeSupportLabel::PresentInSomeOptimum
        } else if b == a + 1 || (a == 0 && b == n - 1) {
            OracleEdgeSupportLabel::RequiredInEveryOptimum
        } else {
            OracleEdgeSupportLabel::AbsentFromEveryOptimum
        };
        assert_eq!(edge.label, expected);
    }
    assert_eq!(
        answer.label(CanonicalEdgeId {
            left: (n - 2) as u16,
            right: (n - 1) as u16
        }),
        Some(if all_ties {
            OracleEdgeSupportLabel::PresentInSomeOptimum
        } else {
            OracleEdgeSupportLabel::RequiredInEveryOptimum
        })
    );
    let tour = held_karp(&m).unwrap();
    let order: Vec<_> = tour.tour.iter().map(|&v| usize::from(v)).collect();
    assert_eq!(recost(n, &c, &order), u128::from(expected_cost));
    println!(
        "SOURCE CLOSED_FORM {}",
        serde_json::json!({"n":n,"kind":if all_ties {"all_ties"}else {"unique_cycle"},"cost":answer.optimum_cost,
        "rooted_optimal_tours":answer.optimal_directed_tour_count.to_string(),"labels":answer.labels.len(),"support_work":work.0,
        "resource_table_bytes":plan.table_bytes,"resource_work_bound":plan.work_bound,"elapsed_seconds":started.elapsed().as_secs_f64(),
        "label":"SOURCE synthetic author control; no study instance"})
    );
}

#[test]
fn r0005_n12_beyond_64_edges() {
    closed_form(12, false);
    closed_form(12, true);
}
#[test]
fn r0005_n16_unique_cycle() {
    closed_form(16, false);
}
#[test]
fn r0005_n16_all_ties() {
    closed_form(16, true);
}
#[test]
fn r0005_n20_unique_cycle() {
    closed_form(20, false);
}
#[test]
fn r0005_n20_all_ties() {
    closed_form(20, true);
}

#[test]
fn r0005_teacher_resource_and_shape_rejections() {
    assert_eq!(EXACT_TEACHER_MAX_CITIES, 21);
    for n in 2..=21 {
        let p = exact_teacher_resources(n).unwrap();
        assert!(p.table_bytes <= EXACT_TEACHER_MAX_TABLE_BYTES);
        assert!(p.work_bound <= EXACT_TEACHER_MAX_WORK);
        assert_eq!(u128::from(p.maximum_rooted_tour_count), factorial(n - 1));
    }
    assert_eq!(
        exact_teacher_resources(1),
        Err(ExactTspError::UnsupportedSize(1))
    );
    assert_eq!(
        exact_teacher_resources(22),
        Err(ExactTspError::UnsupportedSize(22))
    );
    let mut malformed = matrix(4, &seeded(4, 0, true)).unwrap();
    malformed.upper_triangle = vec![1; 5].into_boxed_slice();
    assert_eq!(held_karp(&malformed), Err(ExactTspError::InvalidMatrix));
    assert!(matches!(
        exact_optimal_edge_support(hash(), &malformed),
        Err(EdgeSupportAuditError::Exact(ExactTspError::InvalidMatrix))
    ));
    assert_eq!(
        DirectedDistanceMatrix::try_new(1, vec![0]),
        Err(ExactTspError::InvalidMatrix)
    );
    assert_eq!(
        DirectedDistanceMatrix::try_new(3, vec![1; 9]),
        Err(ExactTspError::InvalidMatrix)
    );
}
