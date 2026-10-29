// PROPOSED: Author controls; exhaustive references and trace replay use original
// row-major costs directly, without the existing exact teacher or heuristics.
use super::*;

fn options(n: usize) -> SearchOptions {
    SearchOptions {
        candidate_count: n - 1,
        seed: 27,
        max_cities: 32,
        max_iterations: 100,
        max_move_evaluations: 100_000,
        time_limit: None,
    }
}

fn table(costs: &[u64], n: usize, kind: TableKind) -> CostTable<'_> {
    CostTable {
        city_count: n,
        costs,
        kind,
    }
}

fn fixture(n: usize, seed: u64, kind: TableKind) -> Vec<u64> {
    let mut state = seed;
    let mut costs = vec![0; n * n];
    for a in 0..n {
        for b in 0..n {
            if a == b {
                continue;
            }
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            costs[a * n + b] = (state >> 32) % 91;
            if kind == TableKind::Symmetric && a > b {
                costs[a * n + b] = costs[b * n + a];
            }
        }
    }
    costs
}

fn sequence_scores(n: usize) -> Vec<i128> {
    let mut scores = vec![0; n * n];
    for a in 0..n {
        for b in 0..n {
            scores[a * n + b] = if b == (a + 1) % n { -1 } else { b as i128 };
        }
    }
    scores
}

fn reference_cost(costs: &[u64], n: usize, order: &[usize]) -> u128 {
    assert_eq!(order.len(), n);
    assert_eq!(order[0], 0);
    let mut sorted = order.to_vec();
    sorted.sort_unstable();
    assert_eq!(sorted, (0..n).collect::<Vec<_>>());
    order
        .iter()
        .copied()
        .zip(order.iter().copied().cycle().skip(1))
        .map(|(a, b)| u128::from(costs[a * n + b]))
        .sum()
}

fn optimum(costs: &[u64], n: usize) -> u128 {
    fn visit(costs: &[u64], n: usize, path: &mut Vec<usize>, best: &mut u128) {
        if path.len() == n {
            *best = (*best).min(reference_cost(costs, n, path));
        } else {
            for city in 1..n {
                if !path.contains(&city) {
                    path.push(city);
                    visit(costs, n, path, best);
                    path.pop();
                }
            }
        }
    }
    let mut best = u128::MAX;
    visit(costs, n, &mut vec![0], &mut best);
    best
}

fn replay(costs: &[u64], n: usize, kind: TableKind, report: &SearchReport) {
    let initial = report.initial_tour.as_ref().unwrap();
    let final_tour = report.tour.as_ref().unwrap();
    let mut path = initial.order.clone();
    let mut previous = reference_cost(costs, n, &path);
    assert_eq!(previous, initial.cost);
    let mut last_evaluation = 0;
    for movement in &report.moves {
        assert_eq!(movement.cost_before, previous);
        assert!(movement.evaluation > last_evaluation);
        match movement.kind {
            MoveKind::TwoOpt { first, last } => {
                assert_eq!(kind, TableKind::Symmetric);
                path[first..=last].reverse();
            }
            MoveKind::OrOpt { first, len, after } => {
                let block = path.drain(first..first + len).collect::<Vec<_>>();
                let insert_at = if after < first {
                    after + 1
                } else {
                    after + 1 - len
                };
                path.splice(insert_at..insert_at, block);
            }
        }
        let actual = reference_cost(costs, n, &path);
        assert_eq!(actual, movement.cost_after);
        assert!(actual < previous);
        previous = actual;
        last_evaluation = movement.evaluation;
    }
    assert_eq!(path, final_tour.order);
    assert_eq!(previous, final_tour.cost);
    assert!(final_tour.cost <= initial.cost);
    assert!(last_evaluation <= report.move_evaluations);
}

#[test]
fn p0001_small_symmetric_and_directed_against_exact_optimum() {
    for kind in [TableKind::Symmetric, TableKind::Directed] {
        for n in 2..=7 {
            for seed in 0..4 {
                let costs = fixture(n, seed, kind);
                let scores = costs.iter().map(|&v| i128::from(v)).collect::<Vec<_>>();
                let mut config = options(n);
                config.seed = seed;
                config.candidate_count = 2;
                let result =
                    solve_inexact(table(&costs, n, kind), EdgeScores::Integer(&scores), config)
                        .unwrap();
                replay(&costs, n, kind, &result);
                assert!(result.tour.as_ref().unwrap().cost >= optimum(&costs, n));
            }
        }
    }
}

#[test]
fn p0001_known_ring_optima_are_recovered() {
    for kind in [TableKind::Symmetric, TableKind::Directed] {
        let n = 6;
        let mut costs = vec![50; n * n];
        for a in 0..n {
            costs[a * n + a] = 0;
            costs[a * n + (a + 1) % n] = 1;
            if kind == TableKind::Symmetric {
                costs[((a + 1) % n) * n + a] = 1;
            }
        }
        let mut config = options(n);
        config.candidate_count = 1;
        let scores = sequence_scores(n);
        let result =
            solve_inexact(table(&costs, n, kind), EdgeScores::Integer(&scores), config).unwrap();
        assert_eq!(result.tour.as_ref().unwrap().cost, optimum(&costs, n));
        assert_eq!(result.tour.as_ref().unwrap().cost, n as u128);
        assert!(result.fallbacks.is_empty());
        replay(&costs, n, kind, &result);
    }
}

#[test]
fn p0001_same_seed_repeats_the_complete_report() {
    let n = 7;
    let costs = fixture(n, 928, TableKind::Directed);
    let scores = vec![0; n * n];
    for seed in 0..8 {
        let mut config = options(n);
        config.seed = seed;
        config.candidate_count = 2;
        let a = solve_inexact(
            table(&costs, n, TableKind::Directed),
            EdgeScores::Integer(&scores),
            config,
        )
        .unwrap();
        let b = solve_inexact(
            table(&costs, n, TableKind::Directed),
            EdgeScores::Integer(&scores),
            config,
        )
        .unwrap();
        assert_eq!(a, b);
        replay(&costs, n, TableKind::Directed, &a);
    }
}

#[test]
fn p0001_empty_and_exhausted_candidates_record_full_edge_fallback() {
    let n = 4;
    let costs = fixture(n, 3, TableKind::Directed);
    let scores = (0..n * n)
        .map(|index| (index % n) as i128)
        .collect::<Vec<_>>();
    for k in [0, 1] {
        let mut config = options(n);
        config.candidate_count = k;
        config.max_iterations = 0;
        let result = solve_inexact(
            table(&costs, n, TableKind::Directed),
            EdgeScores::Integer(&scores),
            config,
        )
        .unwrap();
        assert_eq!(result.tour.as_ref().unwrap().order, [0, 1, 2, 3]);
        assert_eq!(result.fallbacks.len(), if k == 0 { 4 } else { 2 });
        for fallback in &result.fallbacks {
            assert!(
                !result.candidate_lists.as_ref().unwrap()[fallback.from].contains(&fallback.to)
            );
            match fallback.reason {
                FallbackReason::NoUnvisitedCandidate => {
                    assert!(fallback.visited_count < n);
                    assert_eq!(fallback.to, fallback.visited_count);
                }
                FallbackReason::ClosingEdgeOutsideCandidates => {
                    assert_eq!(
                        (fallback.from, fallback.to, fallback.visited_count),
                        (3, 0, n)
                    );
                }
            }
        }
        replay(&costs, n, TableKind::Directed, &result);
    }
}

#[test]
fn p0001_closing_arc_escape_is_recorded() {
    let n = 4;
    let costs = fixture(n, 4, TableKind::Directed);
    let mut scores = sequence_scores(n);
    scores[3 * n] = 10;
    scores[3 * n + 1] = -10;
    let mut config = options(n);
    config.candidate_count = 1;
    config.max_iterations = 0;
    let result = solve_inexact(
        table(&costs, n, TableKind::Directed),
        EdgeScores::Integer(&scores),
        config,
    )
    .unwrap();
    assert_eq!(
        result.fallbacks,
        vec![Fallback {
            reason: FallbackReason::ClosingEdgeOutsideCandidates,
            from: 3,
            to: 0,
            visited_count: n,
        }]
    );
}

#[test]
fn p0001_scores_change_choices_but_never_original_cost_accounting() {
    let n = 5;
    let costs = fixture(n, 99, TableKind::Directed);
    let ascending = (0..n * n).map(|v| (v % n) as i128).collect::<Vec<_>>();
    let descending = ascending.iter().map(|v| -v).collect::<Vec<_>>();
    let mut config = options(n);
    config.max_iterations = 0;
    let a = solve_inexact(
        table(&costs, n, TableKind::Directed),
        EdgeScores::Integer(&ascending),
        config,
    )
    .unwrap();
    let b = solve_inexact(
        table(&costs, n, TableKind::Directed),
        EdgeScores::Integer(&descending),
        config,
    )
    .unwrap();
    assert_ne!(
        a.tour.as_ref().unwrap().order,
        b.tour.as_ref().unwrap().order
    );
    for result in [&a, &b] {
        replay(&costs, n, TableKind::Directed, result);
        let tour = result.tour.as_ref().unwrap();
        assert_eq!(
            tour.cost,
            evaluate_tour(table(&costs, n, TableKind::Directed), &tour.order).unwrap()
        );
    }
    assert_eq!(costs, fixture(n, 99, TableKind::Directed));
}

#[test]
fn p0001_symmetric_two_opt_strictly_improves() {
    let costs = vec![0, 10, 1, 1, 10, 0, 1, 1, 1, 1, 0, 10, 1, 1, 10, 0];
    let scores = sequence_scores(4);
    let result = solve_inexact(
        table(&costs, 4, TableKind::Symmetric),
        EdgeScores::Integer(&scores),
        options(4),
    )
    .unwrap();
    assert_eq!(result.initial_tour.as_ref().unwrap().cost, 22);
    assert_eq!(result.tour.as_ref().unwrap().cost, 4);
    assert!(
        result
            .moves
            .iter()
            .any(|m| matches!(m.kind, MoveKind::TwoOpt { .. }))
    );
    replay(&costs, 4, TableKind::Symmetric, &result);
}

#[test]
fn p0001_directed_reversal_trap_uses_only_or_opt() {
    let n = 4;
    let costs = vec![0, 10, 1, 50, 50, 0, 1, 1, 50, 1000, 0, 10, 1, 50, 50, 0];
    assert_eq!(reference_cost(&costs, n, &[0, 1, 2, 3]), 22);
    assert_eq!(reference_cost(&costs, n, &[0, 2, 1, 3]), 1003);
    let result = solve_inexact(
        table(&costs, n, TableKind::Directed),
        EdgeScores::Integer(&sequence_scores(n)),
        options(n),
    )
    .unwrap();
    assert!(
        result
            .moves
            .iter()
            .all(|m| matches!(m.kind, MoveKind::OrOpt { .. }))
    );
    assert!(result.tour.as_ref().unwrap().cost <= 22);
    replay(&costs, n, TableKind::Directed, &result);
}

#[test]
fn p0001_directed_or_opt_accepts_an_improvement() {
    let n = 5;
    let mut costs = vec![50; n * n];
    for a in 0..n {
        costs[a * n + a] = 0;
    }
    for (a, b) in [(0, 2), (2, 3), (3, 1), (1, 4), (4, 0)] {
        costs[a * n + b] = 1;
    }
    let result = solve_inexact(
        table(&costs, n, TableKind::Directed),
        EdgeScores::Integer(&sequence_scores(n)),
        options(n),
    )
    .unwrap();
    assert!(!result.moves.is_empty());
    assert!(result.tour.as_ref().unwrap().cost < result.initial_tour.as_ref().unwrap().cost);
    replay(&costs, n, TableKind::Directed, &result);
}

#[test]
fn p0001_all_or_opt_block_lengths_preserve_orientation_and_permutation() {
    for n in 3..=8 {
        let path = (0..n).collect::<Vec<_>>();
        let costs = fixture(n, 19, TableKind::Directed);
        for first in 1..n {
            for len in 1..=3.min(n - first) {
                if len >= n - 1 {
                    continue;
                }
                for after in 0..n {
                    if after == first - 1 || (first..first + len).contains(&after) {
                        continue;
                    }
                    let mut moved = Vec::with_capacity(n);
                    apply_move(&path, MoveKind::OrOpt { first, len, after }, &mut moved);
                    reference_cost(&costs, n, &moved);
                    let start = moved.iter().position(|&city| city == first).unwrap();
                    assert_eq!(&moved[start..start + len], &path[first..first + len]);
                    assert_eq!(moved[start - 1], after);
                }
            }
        }
    }
}

#[test]
fn p0001_candidate_rank_and_integer_float_score_domains() {
    let n = 4;
    let costs = fixture(n, 17, TableKind::Symmetric);
    let scores = sequence_scores(n);
    let floats = scores.iter().map(|&v| v as f64).collect::<Vec<_>>();
    let mut config = options(n);
    config.candidate_count = 2;
    let a = solve_inexact(
        table(&costs, n, TableKind::Symmetric),
        EdgeScores::Integer(&scores),
        config,
    )
    .unwrap();
    let b = solve_inexact(
        table(&costs, n, TableKind::Symmetric),
        EdgeScores::Float(&floats),
        config,
    )
    .unwrap();
    assert_eq!(a, b);
    for (from, row) in a.candidate_lists.as_ref().unwrap().iter().enumerate() {
        assert_eq!(row.len(), 2);
        assert!(!row.contains(&from));
        let mut expected = (0..n).filter(|&to| from != to).collect::<Vec<_>>();
        expected.sort_by_key(|&to| scores[from * n + to]);
        assert_eq!(row, &expected[..2]);
    }
    let mut extremes = scores.clone();
    extremes[1] = i128::MAX;
    extremes[2] = i128::MIN;
    let c = solve_inexact(
        table(&costs, n, TableKind::Symmetric),
        EdgeScores::Integer(&extremes),
        config,
    )
    .unwrap();
    assert_eq!(c.candidate_lists.unwrap()[0][0], 2);
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut bad = floats.clone();
        bad[1] = invalid;
        assert_eq!(
            solve_inexact(
                table(&costs, n, TableKind::Symmetric),
                EdgeScores::Float(&bad),
                config
            ),
            Err(InexactError::NonFiniteScore)
        );
    }
}

#[test]
fn p0001_wide_costs_zero_costs_and_two_city_cycles() {
    for n in [2, 5] {
        for weight in [0, u64::MAX] {
            let mut costs = vec![weight; n * n];
            for a in 0..n {
                costs[a * n + a] = 0;
            }
            for kind in [TableKind::Symmetric, TableKind::Directed] {
                let result = solve_inexact(
                    table(&costs, n, kind),
                    EdgeScores::Integer(&sequence_scores(n)),
                    options(n),
                )
                .unwrap();
                assert_eq!(
                    result.tour.as_ref().unwrap().cost,
                    (n as u128) * u128::from(weight)
                );
                assert!(result.moves.is_empty());
                replay(&costs, n, kind, &result);
            }
        }
    }
}

#[test]
fn p0001_iteration_and_evaluation_caps_keep_a_valid_incumbent() {
    let n = 5;
    let costs = fixture(n, 23, TableKind::Symmetric);
    for (iterations, evaluations, reason) in [
        (0, 100, StopReason::IterationLimit),
        (100, 0, StopReason::EvaluationLimit),
        (100, 1, StopReason::EvaluationLimit),
    ] {
        let mut config = options(n);
        config.max_iterations = iterations;
        config.max_move_evaluations = evaluations;
        let result = solve_inexact(
            table(&costs, n, TableKind::Symmetric),
            EdgeScores::Integer(&sequence_scores(n)),
            config,
        )
        .unwrap();
        assert_eq!(result.stop_reason, reason);
        assert!(result.iterations <= iterations);
        assert!(result.move_evaluations <= evaluations);
        replay(&costs, n, TableKind::Symmetric, &result);
    }
}

#[test]
fn p0001_watchdog_reports_partial_construction_and_preserves_incumbent() {
    let n = 5;
    let costs = fixture(n, 21, TableKind::Directed);
    let scores = sequence_scores(n);
    let mut zero = options(n);
    zero.time_limit = Some(Duration::ZERO);
    let result = solve_inexact(
        table(&costs, n, TableKind::Directed),
        EdgeScores::Integer(&scores),
        zero,
    )
    .unwrap();
    assert_eq!(result.stop_reason, StopReason::TimeLimit);
    assert!(result.tour.is_none() && result.candidate_lists.is_none());
    for stop_at in [2 * n + 2, 3 * n + 2] {
        let mut polls = 0;
        let result = solve_with_stop(
            table(&costs, n, TableKind::Directed),
            EdgeScores::Integer(&scores),
            options(n),
            &mut || {
                polls += 1;
                polls >= stop_at
            },
        )
        .unwrap();
        assert_eq!(result.stop_reason, StopReason::TimeLimit);
        assert!(result.candidate_lists.is_some());
        assert_eq!(result.tour.is_some(), stop_at > 3 * n);
        if result.tour.is_some() {
            replay(&costs, n, TableKind::Directed, &result);
        }
    }
}

#[test]
fn p0001_invalid_inputs_are_explicit_errors() {
    let costs = fixture(4, 4, TableKind::Directed);
    let scores = sequence_scores(4);
    let input = table(&costs, 4, TableKind::Directed);
    let mut config = options(4);
    config.max_cities = 3;
    assert_eq!(
        solve_inexact(input, EdgeScores::Integer(&scores), config),
        Err(InexactError::CityLimit)
    );
    assert_eq!(
        solve_inexact(input, EdgeScores::Integer(&scores[..15]), options(4)),
        Err(InexactError::InvalidShape)
    );
    assert_eq!(
        solve_inexact(
            table(&costs[..15], 4, TableKind::Directed),
            EdgeScores::Integer(&scores),
            options(4)
        ),
        Err(InexactError::InvalidShape)
    );
    assert_eq!(
        solve_inexact(
            table(&[], usize::MAX, TableKind::Directed),
            EdgeScores::Integer(&[]),
            options(4)
        ),
        Err(InexactError::InvalidShape)
    );
    assert_eq!(
        solve_inexact(
            table(&[0], 1, TableKind::Directed),
            EdgeScores::Integer(&[0]),
            options(4)
        ),
        Err(InexactError::InvalidShape)
    );
    assert_eq!(
        solve_inexact(
            table(&costs, 4, TableKind::Symmetric),
            EdgeScores::Integer(&scores),
            options(4)
        ),
        Err(InexactError::AsymmetricCosts)
    );
    let mut diagonal = costs.clone();
    diagonal[0] = 1;
    assert_eq!(
        solve_inexact(
            table(&diagonal, 4, TableKind::Directed),
            EdgeScores::Integer(&scores),
            options(4)
        ),
        Err(InexactError::NonzeroDiagonal)
    );
}

#[test]
fn p0001_tour_validation_rejects_invalid_shape_and_counts_closure() {
    let costs = fixture(4, 14, TableKind::Directed);
    let input = table(&costs, 4, TableKind::Directed);
    for invalid in [
        &[0, 1, 2][..],
        &[0, 1, 2, 2],
        &[0, 1, 2, 4],
        &[1, 0, 2, 3],
        &[0, 1, 2, 3, 0],
    ] {
        assert_eq!(
            evaluate_tour(input, invalid),
            Err(InexactError::InvalidTour)
        );
    }
    assert_eq!(
        evaluate_tour(input, &[0, 1, 2, 3]).unwrap(),
        reference_cost(&costs, 4, &[0, 1, 2, 3])
    );
}
