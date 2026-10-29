use super::*;

fn limits() -> Limits {
    Limits {
        max_cities: 32,
        work_limit: 100_000_000,
    }
}

fn table(n: usize, seed: u64) -> Vec<u64> {
    let mut data = vec![0; n * n];
    let mut state = seed;
    for i in 0..n {
        for j in i + 1..n {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let value = (state >> 24) % 32;
            data[i * n + j] = value;
            data[j * n + i] = value;
        }
    }
    data
}

fn cycle_table(n: usize) -> Vec<u64> {
    let mut data = vec![100; n * n];
    for i in 0..n {
        data[i * n + i] = 0;
        let j = (i + 1) % n;
        data[i * n + j] = 1;
        data[j * n + i] = 1;
    }
    data
}

// Exhaust all subsets and root pairs, with no Prim/cut-checker reuse.
fn enumerated_bound(
    n: usize,
    costs: &[u64],
    root: usize,
    pi: &[i128],
    forced: Option<Edge>,
) -> i128 {
    let candidates: Vec<_> = (0..n)
        .flat_map(|a| (a + 1..n).map(move |b| Edge { left: a, right: b }))
        .filter(|e| !e.contains(root))
        .collect();
    let roots: Vec<_> = (0..n)
        .filter(|&v| v != root)
        .map(|v| Edge::canonical(root, v))
        .collect();
    let mut best = i128::MAX;
    for mask in 0_usize..1 << candidates.len() {
        if mask.count_ones() as usize != n - 2 {
            continue;
        }
        let mut group: Vec<_> = (0..n).collect();
        let selected: Vec<_> = candidates
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, &e)| e)
            .collect();
        for e in &selected {
            let old = group[e.right];
            let new = group[e.left];
            for g in &mut group {
                if *g == old {
                    *g = new;
                }
            }
        }
        let start = usize::from(root == 0);
        if (0..n).any(|v| v != root && group[v] != group[start]) {
            continue;
        }
        for a in 0..roots.len() {
            for b in a + 1..roots.len() {
                let edges: Vec<_> = selected
                    .iter()
                    .copied()
                    .chain([roots[a], roots[b]])
                    .collect();
                if forced.is_some_and(|f| !edges.contains(&f)) {
                    continue;
                }
                let cost: i128 = edges
                    .iter()
                    .map(|e| i128::from(costs[e.left * n + e.right]) + pi[e.left] + pi[e.right])
                    .sum();
                best = best.min(cost - 2 * pi.iter().sum::<i128>());
            }
        }
    }
    best
}

#[test]
fn r0001_forced_bounds_match_enumerated_one_trees() {
    let n = 4;
    let all: Vec<_> = (0..n)
        .flat_map(|a| (a + 1..n).map(move |b| Edge { left: a, right: b }))
        .collect();
    let mut comparisons = 0;
    for encoding in 0..729 {
        let mut code = encoding;
        let mut costs = vec![0; n * n];
        for e in &all {
            costs[e.left * n + e.right] = code % 3;
            costs[e.right * n + e.left] = code % 3;
            code /= 3;
        }
        let pi = [encoding as i128 % 5 - 2, -3, 4, 1];
        for root in 0..n {
            for forced in [None].into_iter().chain(all.iter().copied().map(Some)) {
                let witness = one_tree_bound(
                    SymmetricTable { n, costs: &costs },
                    root,
                    &pi,
                    forced,
                    limits(),
                )
                .unwrap();
                assert_eq!(
                    witness.lower_bound,
                    enumerated_bound(n, &costs, root, &pi, forced)
                );
                comparisons += 1;
            }
        }
    }
    assert_eq!(comparisons, 20_412);
    println!("SOURCE finite forced/unforced bound comparisons={comparisons}");
}

#[cfg(feature = "loomlab-atomic-metric-pilot")]
#[test]
fn r0001_never_wrong_against_exact_teacher() {
    use crate::loomlab::atomic_metric::CanonicalEdgeId;
    use crate::loomlab::experiment::edge_support::{
        OracleEdgeSupportLabel, exact_optimal_edge_support,
    };
    use crate::loomlab::fingerprint::{StableProblemHash, semantic_identity};
    use crate::loomlab::tsp::DeterministicTspInstance;
    let mut excluded = 0;
    let mut checked = 0;
    for n in 3..=7 {
        for seed in 0..16 {
            let costs = table(n, seed);
            let upper = (0..n)
                .flat_map(|a| (a + 1..n).map(move |b| (a, b)))
                .map(|(a, b)| costs[a * n + b])
                .collect();
            let matrix = DeterministicTspInstance::from_upper_triangle(n as u16, upper).matrix;
            let (truth, _) = exact_optimal_edge_support(
                StableProblemHash(semantic_identity("r0001.test", "small")),
                &matrix,
            )
            .unwrap();
            let incumbent: Vec<_> = (0..n).collect();
            let original = costs.clone();
            let borrowed = SymmetricTable { n, costs: &costs };
            let report = eliminate_edges(
                borrowed,
                &incumbent,
                SearchOptions {
                    root: seed as usize % n,
                    potential_rounds: 8,
                    limits: limits(),
                },
            )
            .unwrap();
            assert!(report.lower_bound <= i128::from(truth.optimum_cost));
            assert_eq!(report.edges.len(), n * (n - 1) / 2);
            for decision in &report.edges {
                checked += 1;
                if let Some(cert) = &decision.certificate {
                    let verified = check_exclusion(borrowed, cert, limits()).unwrap();
                    assert_eq!(verified.table(), borrowed);
                    assert_eq!(verified.edge(), decision.edge);
                    assert!(verified.lower_bound() > verified.upper_bound());
                    assert_eq!(
                        truth.label(CanonicalEdgeId {
                            left: decision.edge.left as u16,
                            right: decision.edge.right as u16
                        }),
                        Some(OracleEdgeSupportLabel::AbsentFromEveryOptimum)
                    );
                    excluded += 1;
                } else {
                    assert!(decision.forced_lower_bound <= report.upper_bound);
                }
            }
            assert_eq!(costs, original);
        }
    }
    assert!(excluded > 0);
    println!("SOURCE teacher instances=80 edges={checked} exclusions={excluded}");
}

#[test]
fn r0001_ties_zero_and_three_city_tables() {
    for n in 3..=8 {
        for cost in [0, 7, u64::MAX] {
            let mut costs = vec![cost; n * n];
            for i in 0..n {
                costs[i * n + i] = 0;
            }
            let borrowed = SymmetricTable { n, costs: &costs };
            let incumbent: Vec<_> = (0..n).collect();
            let report = eliminate_edges(
                borrowed,
                &incumbent,
                SearchOptions {
                    root: n - 1,
                    potential_rounds: 4,
                    limits: limits(),
                },
            )
            .unwrap();
            assert_eq!(report.upper_bound, n as i128 * i128::from(cost));
            assert!(report.edges.iter().all(|e| e.certificate.is_none()));
            assert_eq!(report.lower_bound, report.upper_bound);
            let edge = Edge { left: 0, right: 1 };
            let witness =
                one_tree_bound(borrowed, n - 1, &vec![0; n], Some(edge), limits()).unwrap();
            let equality = ExclusionCertificate {
                version: CERTIFICATE_VERSION,
                n,
                root: n - 1,
                edge,
                potentials: vec![0; n],
                one_tree: witness,
                upper_tour: incumbent,
                upper_bound: report.upper_bound,
            };
            assert_eq!(
                check_exclusion(borrowed, &equality, limits()).unwrap_err(),
                EliminationError::InvalidCertificate
            );
        }
    }
}

fn recalculate(cert: &mut ExclusionCertificate, costs: &[u64]) {
    let n = cert.n;
    cert.one_tree.modified_cost = cert
        .one_tree
        .spanning_edges
        .iter()
        .chain(cert.one_tree.root_edges.iter())
        .map(|e| {
            i128::from(costs[e.left * n + e.right])
                + cert.potentials[e.left]
                + cert.potentials[e.right]
        })
        .sum();
    cert.one_tree.potential_offset = 2 * cert.potentials.iter().sum::<i128>();
    cert.one_tree.lower_bound = cert.one_tree.modified_cost - cert.one_tree.potential_offset;
}

#[test]
fn r0001_checker_rejects_certificate_tampering() {
    let costs = cycle_table(5);
    let borrowed = SymmetricTable {
        n: 5,
        costs: &costs,
    };
    let cert = certify_edge(
        borrowed,
        0,
        &[0; 5],
        Edge { left: 0, right: 2 },
        &[0, 1, 2, 3, 4],
        limits(),
    )
    .unwrap()
    .unwrap();
    assert!(check_exclusion(borrowed, &cert, limits()).is_ok());
    let mutations: Vec<Box<dyn Fn(&mut ExclusionCertificate)>> = vec![
        Box::new(|c| c.version += 1),
        Box::new(|c| c.n += 1),
        Box::new(|c| c.root = 5),
        Box::new(|c| c.edge.right = 5),
        Box::new(|c| c.edge.left = c.edge.right),
        Box::new(|c| {
            c.potentials.pop();
        }),
        Box::new(|c| c.potentials[1] += 1),
        Box::new(|c| {
            c.one_tree.spanning_edges.pop();
        }),
        Box::new(|c| c.one_tree.spanning_edges[1] = c.one_tree.spanning_edges[0]),
        Box::new(|c| c.one_tree.root_edges[1] = c.one_tree.root_edges[0]),
        Box::new(|c| c.one_tree.modified_cost += 1),
        Box::new(|c| c.one_tree.potential_offset += 1),
        Box::new(|c| c.one_tree.lower_bound += 1),
        Box::new(|c| c.upper_bound -= 1),
        Box::new(|c| c.upper_tour[1] = 0),
        Box::new(|c| {
            c.upper_tour.pop();
        }),
        Box::new(|c| c.upper_tour[0] = usize::MAX),
    ];
    for (index, mutation) in mutations.iter().enumerate() {
        let mut bad = cert.clone();
        mutation(&mut bad);
        assert!(
            check_exclusion(borrowed, &bad, limits()).is_err(),
            "tamper {index}"
        );
    }
    println!(
        "SOURCE inconsistent certificate mutations rejected={}",
        mutations.len()
    );
}

#[test]
fn r0001_checker_rejects_nonminimum_tree_and_root_witnesses() {
    let n = 5;
    let costs = cycle_table(n);
    let borrowed = SymmetricTable { n, costs: &costs };
    let mut cert = ExclusionCertificate {
        version: CERTIFICATE_VERSION,
        n,
        root: 0,
        edge: Edge { left: 0, right: 1 },
        potentials: vec![0; n],
        one_tree: one_tree_bound(borrowed, 0, &[0; 5], None, limits()).unwrap(),
        upper_tour: vec![0, 1, 2, 3, 4],
        upper_bound: 5,
    };
    cert.one_tree.spanning_edges = vec![
        Edge { left: 1, right: 3 },
        Edge { left: 2, right: 3 },
        Edge { left: 3, right: 4 },
    ];
    recalculate(&mut cert, &costs);
    assert!(cert.one_tree.lower_bound > cert.upper_bound);
    assert!(check_exclusion(borrowed, &cert, limits()).is_err());
    cert.edge = Edge { left: 1, right: 2 };
    cert.one_tree = one_tree_bound(borrowed, 0, &[0; 5], Some(cert.edge), limits()).unwrap();
    cert.one_tree.root_edges = [Edge { left: 0, right: 1 }, Edge { left: 0, right: 3 }];
    recalculate(&mut cert, &costs);
    assert!(cert.one_tree.lower_bound > cert.upper_bound);
    assert!(check_exclusion(borrowed, &cert, limits()).is_err());
}

#[test]
fn r0001_subgradient_improves_and_keeps_best_bound() {
    let n = 6;
    let mut improved = 0;
    for seed in 0..32 {
        let costs = table(n, seed);
        let borrowed = SymmetricTable { n, costs: &costs };
        let zero = one_tree_bound(borrowed, 0, &[0; 6], None, limits()).unwrap();
        let report = eliminate_edges(
            borrowed,
            &[0, 1, 2, 3, 4, 5],
            SearchOptions {
                root: 0,
                potential_rounds: 12,
                limits: limits(),
            },
        )
        .unwrap();
        assert!(report.lower_bound >= zero.lower_bound);
        if report.lower_bound > zero.lower_bound {
            improved += 1;
        }
    }
    assert!(improved > 0);
    println!("SOURCE subgradient improved base bound on {improved}/32 tiny controls");
}

#[test]
fn r0001_overflow_is_unknown_and_max_cost_is_finite() {
    let costs = cycle_table(5);
    let borrowed = SymmetricTable {
        n: 5,
        costs: &costs,
    };
    for pi in [
        [i128::MAX; 5],
        [i128::MIN; 5],
        [i128::MAX, 1, -i128::MAX, 0, 0],
    ] {
        assert_eq!(
            one_tree_bound(borrowed, 0, &pi, None, limits()),
            Err(EliminationError::ArithmeticOverflow)
        );
        assert_eq!(
            certify_edge(
                borrowed,
                0,
                &pi,
                Edge { left: 0, right: 2 },
                &[0, 1, 2, 3, 4],
                limits()
            ),
            Err(EliminationError::ArithmeticOverflow)
        );
    }
    let base = one_tree_bound(borrowed, 0, &[0; 5], None, limits()).unwrap();
    let shifted = one_tree_bound(borrowed, 0, &[-1000; 5], None, limits()).unwrap();
    assert_eq!(base.lower_bound, shifted.lower_bound);
    let mut cert = certify_edge(
        borrowed,
        0,
        &[0; 5],
        Edge { left: 0, right: 2 },
        &[0, 1, 2, 3, 4],
        limits(),
    )
    .unwrap()
    .unwrap();
    cert.potentials = vec![i128::MAX; 5];
    assert!(check_exclusion(borrowed, &cert, limits()).is_err());
}

#[test]
fn r0001_invalid_inputs_and_work_limits_grant_no_exclusion() {
    let costs = cycle_table(5);
    let borrowed = SymmetricTable {
        n: 5,
        costs: &costs,
    };
    let edge = Edge { left: 0, right: 2 };
    let tour = [0, 1, 2, 3, 4];
    for bad in [
        SymmetricTable {
            n: 2,
            costs: &[0, 1, 1, 0],
        },
        SymmetricTable {
            n: 5,
            costs: &costs[..24],
        },
    ] {
        assert!(certify_edge(bad, 0, &[0; 5], edge, &tour, limits()).is_err());
    }
    let mut bad = costs.clone();
    bad[0] = 1;
    assert_eq!(
        one_tree_bound(
            SymmetricTable { n: 5, costs: &bad },
            0,
            &[0; 5],
            None,
            limits()
        ),
        Err(EliminationError::InvalidTable)
    );
    bad = costs.clone();
    bad[1] += 1;
    assert_eq!(
        one_tree_bound(
            SymmetricTable { n: 5, costs: &bad },
            0,
            &[0; 5],
            None,
            limits()
        ),
        Err(EliminationError::InvalidTable)
    );
    assert!(certify_edge(borrowed, 0, &[0; 4], edge, &tour, limits()).is_err());
    assert!(certify_edge(borrowed, 5, &[0; 5], edge, &tour, limits()).is_err());
    assert!(
        certify_edge(
            borrowed,
            0,
            &[0; 5],
            Edge { left: 2, right: 0 },
            &tour,
            limits()
        )
        .is_err()
    );
    for invalid in [vec![0, 1, 2, 3], vec![0, 1, 2, 3, 3], vec![0, 1, 2, 3, 5]] {
        assert!(certify_edge(borrowed, 0, &[0; 5], edge, &invalid, limits()).is_err());
    }
    let exhausted = Limits {
        max_cities: 5,
        work_limit: 0,
    };
    assert_eq!(
        certify_edge(borrowed, 0, &[0; 5], edge, &tour, exhausted),
        Err(EliminationError::WorkLimit)
    );
    assert_eq!(
        eliminate_edges(
            borrowed,
            &tour,
            SearchOptions {
                root: 0,
                potential_rounds: 1,
                limits: exhausted
            }
        ),
        Err(EliminationError::WorkLimit)
    );
    let cert = certify_edge(borrowed, 0, &[0; 5], edge, &tour, limits())
        .unwrap()
        .unwrap();
    assert_eq!(
        check_exclusion(borrowed, &cert, exhausted).unwrap_err(),
        EliminationError::WorkLimit
    );
    assert_eq!(
        check_exclusion(
            borrowed,
            &cert,
            Limits {
                max_cities: 4,
                ..limits()
            }
        )
        .unwrap_err(),
        EliminationError::UnsupportedSize
    );
}
