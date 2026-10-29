//! PROPOSED: Synthetic qualification controls; no registered study instances.
#![allow(non_snake_case)] // Frozen plan selector spellings, not new diagnostics.
use super::*;
use crate::loomlab::sre_search_work::{CostDomain, validation_units};

const BASE: &str = "qualification|g08-12";
struct Live;
impl Clock for Live {
    fn stop(&mut self) -> Option<StopSignal> {
        None
    }
}
struct Stop;
impl Clock for Stop {
    fn stop(&mut self) -> Option<StopSignal> {
        Some(StopSignal::Deadline)
    }
}

struct Cancel;
impl Clock for Cancel {
    fn stop(&mut self) -> Option<StopSignal> {
        Some(StopSignal::Cancelled)
    }
}

// J60-R01: every invalid-input fixture starts with a counted valid fallback.
fn assert_input_refused(
    problem: &AdmittedProblem<'_>,
    base_id: &str,
    guidance: Guidance<'_>,
    cause: Cause,
    rows_checked: u64,
) {
    let mut core = SearchCore::new(problem, Track::Work);
    core.initialize(&mut Live).unwrap();
    let before = core.work();
    let receipt_stats = core.receipt_stats();
    assert_eq!(before.used, validation_units(problem.n()).unwrap());
    assert_eq!(before.completed, before.used);
    assert_eq!(before.retired, 0);
    assert_eq!(before.currently_reserved, 0);
    let expected = Failure {
        phase: Phase::Admission,
        cause,
        action: Action::GlobalStop,
    };
    assert_eq!(core.search(base_id, guidance, &mut Live), Err(expected));
    assert_eq!(core.terminal(), Some(expected));
    assert_eq!(core.stats().rows_checked, rows_checked);
    assert_eq!(core.stats().restarts_started, 0);
    assert!(core.current().is_none());
    assert!(core.incumbent().is_none());
    assert_eq!(core.work(), before);
    assert_eq!(core.receipt_stats(), receipt_stats);
    assert_eq!(core.work().currently_reserved, 0);
    // A valid input and Live clock cannot resume a quarantined core.
    assert_eq!(core.search(BASE, Guidance::None, &mut Live), Err(expected));
    assert_eq!(core.initialize(&mut Live), Err(expected));
    assert_eq!(core.terminal(), Some(expected));
    assert!(core.current().is_none());
    assert!(core.incumbent().is_none());
    assert_eq!(core.work(), before);
    assert_eq!(core.receipt_stats(), receipt_stats);
}

fn uniform(n: usize) -> Vec<u64> {
    (0..n * n)
        .map(|i| if i / n == i % n { 0 } else { 10 })
        .collect()
}
fn synthetic(n: usize) -> Vec<u64> {
    (0..n * n)
        .map(|i| {
            let (u, v) = ((i / n).min(i % n), (i / n).max(i % n));
            if u == v {
                0
            } else {
                1 + ((u * 19 + v * 7 + u * v * 3) % 31) as u64
            }
        })
        .collect()
}
fn full_rows(n: usize) -> Vec<Vec<usize>> {
    (0..n)
        .map(|u| (0..n).filter(|&v| v != u).rev().collect())
        .collect()
}
fn recost(c: &[u64], a: &[usize]) -> u64 {
    (0..a.len())
        .map(|i| c[a[i] * a.len() + a[(i + 1) % a.len()]])
        .sum()
}
fn ordered(problem: &AdmittedProblem<'_>, mode: Guidance<'_>) -> OrderedRows {
    OrderedRows::prepare(problem, BASE, mode, &mut SearchStats::default(), &mut Live).unwrap()
}

#[test]
fn g08_12_canonical_fallback_and_up_to10_starts() {
    for (n, expected) in [
        (6, [4, 0, 1, 3, 2, 5, 4, 0, 1, 3]),
        (12, [4, 0, 7, 9, 6, 1, 3, 8, 11, 10]),
    ] {
        let c = uniform(n);
        let map: Vec<_> = (0..n).collect();
        let p = AdmittedProblem::new(n, &c, &map, CostDomain::Primary).unwrap();
        let mut core = SearchCore::new(&p, Track::Work);
        assert!(core.incumbent().is_none());
        assert_eq!(core.work().used, 0);
        core.initialize(&mut Live).unwrap();
        assert_eq!(core.current().unwrap().order(), map);
        assert_eq!(core.current().unwrap().cost(), 10 * n as u64);
        assert_eq!(core.work().used, validation_units(n).unwrap());
        let schedule = starts(n, BASE, &mut core.stats, &mut Live).unwrap();
        // Fixed answers computed with host hashlib, not this SHA helper.
        assert_eq!(schedule, expected);
        assert_eq!(core.stats.starts_hashed, n as u64);
    }
    let c = uniform(6);
    let p = AdmittedProblem::new(6, &c, &[0, 1, 2, 3, 4, 5], CostDomain::Primary).unwrap();
    let mut core = SearchCore::new(&p, Track::Work);
    core.initialize(&mut Live).unwrap();
    core.search(BASE, Guidance::None, &mut Live).unwrap();
    assert_eq!(core.stats.restarts_started, 10);
    assert_eq!(core.stats.completed_constructions, 10);
    assert_eq!(core.stats.exhausted_passes, 10);
    assert_eq!(core.stats.accepted_moves, 0);
    assert_eq!(
        core.incumbent().unwrap().normalized_order(),
        [0, 1, 2, 3, 4, 5]
    );
    assert_eq!(core.work().used_by_event[2], 11);
    assert_eq!(core.work().used_by_event[1], 90);
    assert_eq!(core.work().currently_reserved, 0);
}

#[test]
fn g08_12_visited_and_full_row_scan_charges() {
    let c = uniform(6);
    let p = AdmittedProblem::new(6, &c, &[0, 1, 2, 3, 4, 5], CostDomain::Primary).unwrap();
    let mut core = SearchCore::new(&p, Track::Work);
    core.initialize(&mut Live).unwrap();
    core.construct(0, &ordered(&p, Guidance::None), &mut Live)
        .unwrap();
    assert_eq!(core.current().unwrap().order(), [0, 1, 2, 3, 4, 5]);
    // 1 + 2 + 3 + 4 + (4 + 5); the final full-row scan repeats its prefix.
    assert_eq!(core.work().used_by_event, [19, 0, 2, 12, 12]);
    assert_eq!(core.work().used, 45);
    assert_eq!(core.work().completed, 45);
    assert_eq!(core.stats.construction_fallbacks, 1);
    assert_eq!(core.stats.completed_constructions, 1);
    // Abort a partial construction after exactly two scanned neighbors.
    while core.work().used < 1998 {
        core.session.neighbor_exam(&mut Live, || ()).unwrap();
    }
    let prior = core.current().unwrap().order().to_vec();
    let f = core
        .construct(0, &ordered(&p, Guidance::None), &mut Live)
        .unwrap_err();
    assert_eq!(f.cause, Cause::WorkLimit);
    assert_eq!(core.work().used, 2000);
    assert_eq!(core.current().unwrap().order(), prior);
    assert_eq!(core.work().currently_reserved, 0);
    assert_eq!(core.stats.completed_constructions, 1);
}

#[test]
fn g08_12_all_valid_2opt_pair_order() {
    for n in 4..=20 {
        let c = uniform(n);
        let map: Vec<_> = (0..n).collect();
        let p = AdmittedProblem::new(n, &c, &map, CostDomain::Primary).unwrap();
        let rows = ordered(&p, Guidance::None);
        let (actual, count) = pairs(
            &map,
            &rows,
            BASE,
            0,
            0,
            &mut SearchStats::default(),
            &mut Live,
        )
        .unwrap();
        // Independent edge-disjointness definition instead of the loop guards.
        let mut expected = Vec::new();
        for i in 0..n {
            for j in i + 1..n {
                let e = [i, (i + 1) % n];
                let f = [j, (j + 1) % n];
                if e.iter().all(|v| !f.contains(v)) {
                    expected.push((i, j));
                }
            }
        }
        assert_eq!(count, n * (n - 3) / 2);
        assert_eq!(
            actual[..count]
                .iter()
                .map(|x| (x.i, x.j))
                .collect::<Vec<_>>(),
            expected
        );
    }
}

#[test]
fn g08_12_added_edges_rank_sums_NONE_RANDOM() {
    let c = uniform(6);
    let p = AdmittedProblem::new(6, &c, &[0, 1, 2, 3, 4, 5], CostDomain::Primary).unwrap();
    let source = full_rows(6);
    let rows = ordered(
        &p,
        Guidance::Ranked {
            identity: p.identity(),
            rows: &source,
        },
    );
    let order = [0, 3, 1, 5, 2, 4];
    let (actual, count) = pairs(
        &order,
        &rows,
        BASE,
        0,
        0,
        &mut SearchStats::default(),
        &mut Live,
    )
    .unwrap();
    let mut expected = Vec::new();
    for i in 0..6 {
        for j in i + 2..6 {
            if (i, j) == (0, 5) {
                continue;
            }
            let edges = [(order[i], order[j]), (order[i + 1], order[(j + 1) % 6])];
            let mut k = 0;
            let mut rank = 0;
            for (u, v) in edges {
                let a = source[u].iter().position(|&x| x == v).unwrap() + 1;
                let b = source[v].iter().position(|&x| x == u).unwrap() + 1;
                k += usize::from(a <= 4 || b <= 4);
                rank += a + b;
            }
            expected.push((2 - k, rank, i, j));
        }
    }
    expected.sort_unstable();
    assert_eq!(
        actual[..count]
            .iter()
            .map(|p| (
                2 - p.added_candidates as usize,
                p.rank_sum as usize,
                p.i,
                p.j
            ))
            .collect::<Vec<_>>(),
        expected
    );
    let (random, count) = pairs(
        &[0, 1, 2, 3, 4, 5],
        &ordered(&p, Guidance::Random),
        BASE,
        2,
        3,
        &mut SearchStats::default(),
        &mut Live,
    )
    .unwrap();
    assert_eq!(
        random[..count]
            .iter()
            .map(|p| (p.i, p.j))
            .collect::<Vec<_>>(),
        [
            (2, 5),
            (0, 4),
            (3, 5),
            (0, 2),
            (1, 4),
            (2, 4),
            (1, 3),
            (1, 5),
            (0, 3)
        ]
    );
    // Pair hashes use canonical unordered u<v, hence shared across both rows.
    let r = ordered(&p, Guidance::Random);
    for u in 0..6 {
        let mut reference: Vec<_> = (0..6).filter(|&v| v != u).collect();
        reference.sort_by_key(|&v| {
            (
                random_pair_priority(BASE, u.min(v) as u64, u.max(v) as u64).unwrap(),
                v,
            )
        });
        assert_eq!(&r.rows[u][..5], reference);
    }
}

#[test]
fn g08_12_outside_candidate_improvement_allowed() {
    let c = [
        0, 24, 37, 39, 31, 9, 24, 0, 15, 17, 37, 31, 37, 15, 0, 37, 29, 7, 39, 17, 37, 0, 12, 31,
        31, 37, 29, 12, 0, 4, 9, 31, 7, 31, 4, 0,
    ];
    let p = AdmittedProblem::new(6, &c, &[0, 1, 2, 3, 4, 5], CostDomain::Primary).unwrap();
    let mut source = full_rows(6);
    for (u, v) in [(0, 2), (2, 0), (1, 3), (3, 1)] {
        source[u].retain(|&x| x != v);
        source[u].push(v);
    }
    let rows = ordered(
        &p,
        Guidance::Ranked {
            identity: p.identity(),
            rows: &source,
        },
    );
    assert!(!rows.union[0][2]);
    assert!(!rows.union[1][3]);
    let mut core = SearchCore::new(&p, Track::Work);
    core.initialize(&mut Live).unwrap();
    let (moves, count) = pairs(
        core.current().unwrap().order(),
        &rows,
        BASE,
        0,
        0,
        &mut SearchStats::default(),
        &mut Live,
    )
    .unwrap();
    let m = moves[..count]
        .iter()
        .find(|p| (p.i, p.j) == (0, 2))
        .unwrap();
    assert_eq!(m.added_candidates, 0);
    // Only (0,2) is negative on the initial cycle. It must remain reachable.
    for m in &moves[..count] {
        let old = core.current().unwrap().order();
        let mut next = old.to_vec();
        next[m.i + 1..=m.j].reverse();
        assert_eq!(recost(&c, &next) < recost(&c, old), (m.i, m.j) == (0, 2));
    }
    core.improve(&rows, BASE, 0, &mut Live).unwrap();
    assert!(core.stats.accepted_moves >= 1);
    assert!(core.current().unwrap().cost() <= 94);
    assert!(core.work().used_by_event[1] >= count as u64);
}

#[test]
fn g08_12_signed_delta_matches_independent_recost() {
    for n in 4..=20 {
        let c = synthetic(n);
        let map: Vec<_> = (0..n).collect();
        let p = AdmittedProblem::new(n, &c, &map, CostDomain::Primary).unwrap();
        for i in 0..n {
            for j in i + 2..n {
                if (i, j) == (0, n - 1) {
                    continue;
                }
                let mut core = SearchCore::new(&p, Track::Wall);
                core.initialize(&mut Live).unwrap();
                let mut next = map.clone();
                next[i + 1..=j].reverse();
                let expected = recost(&c, &next);
                let old = recost(&c, &map);
                let before = core.work().used;
                let accepted = core.session.try_two_opt(i, j, &mut Live).unwrap();
                assert_eq!(accepted, expected < old);
                assert_eq!(
                    core.current().unwrap().cost(),
                    if accepted { expected } else { old }
                );
                assert_eq!(
                    core.work().used - before,
                    1 + if accepted {
                        validation_units(n).unwrap()
                    } else {
                        0
                    }
                );
                assert_eq!(core.work().currently_reserved, 0);
            }
        }
    }
}

#[test]
fn g08_12_normalized_tour_ties() {
    let c = uniform(6);
    let p = AdmittedProblem::new(6, &c, &[0, 1, 2, 3, 4, 5], CostDomain::Primary).unwrap();
    let mut core = SearchCore::new(&p, Track::Wall);
    core.initialize(&mut Live).unwrap();
    for shift in 0..6 {
        for reverse in [false, true] {
            let a: Vec<_> = (0..6)
                .map(|i| {
                    if reverse {
                        (shift + 6 - i) % 6
                    } else {
                        (shift + i) % 6
                    }
                })
                .collect();
            core.session
                .admit_constructed(p.identity(), &a, &mut Live)
                .unwrap();
            assert_eq!(
                core.current().unwrap().normalized_order(),
                [0, 1, 2, 3, 4, 5]
            );
            assert_eq!(
                core.incumbent().unwrap().normalized_order(),
                [0, 1, 2, 3, 4, 5]
            );
        }
    }
    core.session
        .admit_constructed(p.identity(), &[0, 2, 1, 3, 4, 5], &mut Live)
        .unwrap();
    assert_eq!(
        core.current().unwrap().normalized_order(),
        [0, 2, 1, 3, 4, 5]
    );
    assert_eq!(
        core.incumbent().unwrap().normalized_order(),
        [0, 1, 2, 3, 4, 5]
    );
}

#[test]
fn g08_12_no_OrOpt_CI_or_label_dependency() {
    let c = synthetic(6);
    let p = AdmittedProblem::new(6, &c, &[0, 1, 2, 3, 4, 5], CostDomain::Primary).unwrap();
    for mode in 0..3 {
        let rows = full_rows(6);
        let run = || {
            let mut core = SearchCore::new(&p, Track::Work);
            core.initialize(&mut Live).unwrap();
            let guidance = match mode {
                0 => Guidance::None,
                1 => Guidance::Random,
                _ => Guidance::Ranked {
                    identity: p.identity(),
                    rows: &rows,
                },
            };
            let outcome = core.search(BASE, guidance, &mut Live);
            (
                outcome,
                core.work(),
                core.incumbent().unwrap().normalized_order().to_vec(),
                core.incumbent().unwrap().cost(),
            )
        };
        assert_eq!(run(), run());
    }
    // Static dependency surface of this new core cannot call those old engines.
    let source = include_str!("../sre_search.rs");
    for forbidden in [
        "inexact_solver::",
        "cheapest_insertion(",
        "or_opt(",
        "optimal_support(",
        "exact::",
    ] {
        assert!(!source.contains(forbidden), "{forbidden}");
    }
    let mut missing = SearchCore::new(&p, Track::Work);
    assert_eq!(
        missing
            .search(BASE, Guidance::None, &mut Live)
            .unwrap_err()
            .cause,
        Cause::NotInitialized
    );
    assert!(missing.incumbent().is_none());
    let mut bad = SearchCore::new(&p, Track::Work);
    bad.initialize(&mut Live).unwrap();
    let mut malformed = full_rows(6);
    malformed[0][1] = malformed[0][0];
    assert_eq!(
        bad.search(
            BASE,
            Guidance::Ranked {
                identity: p.identity(),
                rows: &malformed
            },
            &mut Live
        )
        .unwrap_err()
        .cause,
        Cause::Vertex
    );
    assert!(bad.incumbent().is_none());

    // J60-R01: isolate identity, outer/inner shape, bounds and self guards.
    let foreign_costs = uniform(6);
    let foreign =
        AdmittedProblem::new(6, &foreign_costs, &[0, 1, 2, 3, 4, 5], CostDomain::Primary).unwrap();
    assert_ne!(foreign.identity(), p.identity());
    let valid = full_rows(6);
    assert_input_refused(
        &p,
        BASE,
        Guidance::Ranked {
            identity: foreign.identity(),
            rows: &valid,
        },
        Cause::Identity,
        0,
    );
    for outer_len in [5, 7] {
        let mut rows = full_rows(6);
        if outer_len == 5 {
            rows.pop();
        } else {
            rows.push(valid[0].clone());
        }
        assert_eq!(rows.len(), outer_len);
        assert_input_refused(
            &p,
            BASE,
            Guidance::Ranked {
                identity: p.identity(),
                rows: &rows,
            },
            Cause::Domain,
            0,
        );
    }
    for inner_len in [4, 6] {
        let mut rows = full_rows(6);
        if inner_len == 4 {
            rows[2].pop();
        } else {
            rows[2].push(valid[2][0]);
        }
        assert_eq!(rows.len(), 6);
        assert_eq!(rows[2].len(), inner_len);
        assert_input_refused(
            &p,
            BASE,
            Guidance::Ranked {
                identity: p.identity(),
                rows: &rows,
            },
            Cause::Domain,
            2,
        );
    }
    for first_neighbor in [6, 0] {
        let mut rows = full_rows(6);
        rows[0][0] = first_neighbor;
        assert_input_refused(
            &p,
            BASE,
            Guidance::Ranked {
                identity: p.identity(),
                rows: &rows,
            },
            Cause::Vertex,
            0,
        );
    }
    let mut duplicate = full_rows(6);
    duplicate[0][1] = duplicate[0][0];
    assert_input_refused(
        &p,
        BASE,
        Guidance::Ranked {
            identity: p.identity(),
            rows: &duplicate,
        },
        Cause::Vertex,
        0,
    );
    // NONE/ranked reach start hashing; RANDOM reaches row-pair hashing first.
    // The escaped non-ASCII case keeps the Rust source bytes ASCII.
    for invalid_id in ["", "bad id", "bad\nid", "caf\u{e9}"] {
        assert_input_refused(&p, invalid_id, Guidance::None, Cause::Identity, 6);
        assert_input_refused(&p, invalid_id, Guidance::Random, Cause::Identity, 0);
        assert_input_refused(
            &p,
            invalid_id,
            Guidance::Ranked {
                identity: p.identity(),
                rows: &valid,
            },
            Cause::Identity,
            6,
        );
    }
}

#[test]
fn g08_12_boundary_work_current_global_receipts() {
    let c = synthetic(6);
    let p = AdmittedProblem::new(6, &c, &[0, 1, 2, 3, 4, 5], CostDomain::Primary).unwrap();
    let mut unavailable = SearchCore::new(&p, Track::Work);
    let f = unavailable.initialize(&mut Stop).unwrap_err();
    assert_eq!(f.action, Action::Unavailable);
    assert!(unavailable.incumbent().is_none());
    assert_eq!(unavailable.work().used, 13);
    assert_eq!(unavailable.work().retired, 13);
    let mut late = SearchCore::new(&p, Track::Work);
    late.initialize(&mut Live).unwrap();
    let receipt = late.current().unwrap().order().to_vec();
    let before = late.work();
    assert_eq!(
        late.search(BASE, Guidance::None, &mut Stop)
            .unwrap_err()
            .cause,
        Cause::Deadline
    );
    assert_eq!(late.current().unwrap().order(), receipt);
    assert_eq!(late.work(), before);
    assert_eq!(
        late.search(BASE, Guidance::None, &mut Live)
            .unwrap_err()
            .cause,
        Cause::Deadline
    );
    // Fresh negative move: V-1 / V remaining after the DELTA_TRIAL.
    for remaining in [13, 14] {
        let mut core = SearchCore::new(&p, Track::Work);
        core.initialize(&mut Live).unwrap();
        core.session
            .admit_constructed(p.identity(), &[0, 1, 2, 4, 5, 3], &mut Live)
            .unwrap();
        assert_eq!(core.current().unwrap().cost(), 99);
        assert_eq!(core.incumbent().unwrap().cost(), 84);
        while core.work().used < 2000 - remaining {
            core.session.neighbor_exam(&mut Live, || ()).unwrap();
        }
        let before = core.receipt_stats();
        let result = core.session.try_two_opt(2, 4, &mut Live);
        if remaining == 13 {
            assert_eq!(result.unwrap_err().cause, Cause::WorkLimit);
            assert_eq!(core.current().unwrap().cost(), 99);
            assert_eq!(core.work().used, 1988);
            assert_eq!(
                core.receipt_stats().segment_reversals,
                before.segment_reversals
            );
        } else {
            assert!(result.unwrap());
            assert_eq!(core.work().used, 2000);
            assert_eq!(core.current().unwrap().cost(), 96);
            assert_eq!(
                core.receipt_stats().validation_calls,
                before.validation_calls + 1
            );
        }
        assert_eq!(core.incumbent().unwrap().cost(), 84); // Current move worse than global is still validated.
        assert_eq!(core.work().currently_reserved, 0);
        assert_eq!(
            core.work().used,
            core.work().completed + core.work().retired
        );
    }

    // J60-R01: cancellation has its own typed unavailable/local outcomes.
    let mut cancelled_initial = SearchCore::new(&p, Track::Work);
    let unavailable = Failure {
        phase: Phase::CanonicalFallback,
        cause: Cause::Cancelled,
        action: Action::Unavailable,
    };
    assert_eq!(cancelled_initial.initialize(&mut Cancel), Err(unavailable));
    assert_eq!(cancelled_initial.terminal(), Some(unavailable));
    assert!(cancelled_initial.current().is_none());
    assert!(cancelled_initial.incumbent().is_none());
    let retired = cancelled_initial.work();
    assert_eq!(retired.used, 13);
    assert_eq!(retired.used_by_event, [0, 0, 1, 6, 6]);
    assert_eq!(retired.completed, 0);
    assert_eq!(retired.completed_by_event, [0; 5]);
    assert_eq!(retired.retired, 13);
    assert_eq!(retired.currently_reserved, 0);
    assert_eq!(cancelled_initial.receipt_stats().materializations, 0);
    assert_eq!(cancelled_initial.initialize(&mut Live), Err(unavailable));
    assert_eq!(
        cancelled_initial.search(BASE, Guidance::None, &mut Live),
        Err(unavailable)
    );
    assert!(cancelled_initial.current().is_none());
    assert!(cancelled_initial.incumbent().is_none());
    assert_eq!(cancelled_initial.work(), retired);

    let mut cancelled_search = SearchCore::new(&p, Track::Work);
    cancelled_search.initialize(&mut Live).unwrap();
    let before = cancelled_search.work();
    let stats = cancelled_search.receipt_stats();
    let prior = cancelled_search.current().unwrap().clone();
    let local = Failure {
        phase: Phase::Construction,
        cause: Cause::Cancelled,
        action: Action::ReturnValidatedIncumbent,
    };
    assert_eq!(
        cancelled_search.search(BASE, Guidance::None, &mut Cancel),
        Err(local)
    );
    assert_eq!(cancelled_search.terminal(), Some(local));
    assert_eq!(cancelled_search.work(), before);
    assert_eq!(cancelled_search.work().currently_reserved, 0);
    assert_eq!(cancelled_search.receipt_stats(), stats);
    for receipt in [
        cancelled_search.current().unwrap(),
        cancelled_search.incumbent().unwrap(),
    ] {
        assert_eq!(receipt.order(), prior.order());
        assert_eq!(receipt.normalized_order(), prior.normalized_order());
        assert_eq!(receipt.cost(), prior.cost());
        assert_eq!(receipt.identity(), prior.identity());
    }
    assert_eq!(
        cancelled_search.search(BASE, Guidance::None, &mut Live),
        Err(local)
    );
    assert_eq!(cancelled_search.initialize(&mut Live), Err(local));
    assert_eq!(cancelled_search.work(), before);
    assert_eq!(cancelled_search.receipt_stats(), stats);
    assert_eq!(cancelled_search.current().unwrap().order(), prior.order());
    assert_eq!(cancelled_search.incumbent().unwrap().order(), prior.order());

    // A completed successful search reaches the distinct single-use guard.
    let flat = uniform(6);
    let flat_problem =
        AdmittedProblem::new(6, &flat, &[0, 1, 2, 3, 4, 5], CostDomain::Primary).unwrap();
    let mut completed = SearchCore::new(&flat_problem, Track::Work);
    completed.initialize(&mut Live).unwrap();
    completed.search(BASE, Guidance::None, &mut Live).unwrap();
    assert_eq!(completed.terminal(), None);
    assert!(completed.current().is_some());
    assert!(completed.incumbent().is_some());
    assert!(completed.searched);
    assert_eq!(completed.stats().completed_constructions, 10);
    let before = completed.work();
    assert_eq!(before.used, 404);
    assert_eq!(before.currently_reserved, 0);
    let stats = completed.stats().clone();
    let receipt_stats = completed.receipt_stats();
    let reentry = Failure {
        phase: Phase::Construction,
        cause: Cause::NotInitialized,
        action: Action::GlobalStop,
    };
    assert_eq!(
        completed.search(BASE, Guidance::None, &mut Live),
        Err(reentry)
    );
    assert_eq!(completed.terminal(), Some(reentry));
    assert!(completed.current().is_none());
    assert!(completed.incumbent().is_none());
    assert_eq!(completed.work(), before);
    assert_eq!(completed.stats(), &stats);
    assert_eq!(completed.receipt_stats(), receipt_stats);
    assert_eq!(
        completed.search(BASE, Guidance::None, &mut Live),
        Err(reentry)
    );
    assert_eq!(completed.initialize(&mut Live), Err(reentry));
    assert_eq!(completed.work(), before);
    assert!(completed.current().is_none());
    assert!(completed.incumbent().is_none());
}
