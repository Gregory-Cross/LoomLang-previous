use super::*;

fn limits() -> Limits {
    Limits {
        max_table_bytes: 512 * 1024 * 1024,
        max_work: 1 << 28,
        time_limit: None,
    }
}
fn full(n: usize) -> Vec<bool> {
    (0..n * n).map(|i| i / n != i % n).collect()
}
fn reference(table: OriginalCosts<'_>, cost: u64) -> OptimumReference {
    OptimumReference {
        costs: original_costs_digest(table).unwrap(),
        cost,
        evidence: Digest([7; 32]),
    }
}
fn run(n: usize, costs: &[u64], mask: &[bool], optimum: u64) -> Evaluation {
    let table = OriginalCosts {
        n,
        row_major: costs,
    };
    evaluate_restricted_mask(table, mask, Some(reference(table, optimum)), limits())
}
fn cycle(n: usize, order: &[usize]) -> Vec<bool> {
    let mut mask = vec![false; n * n];
    for i in 0..n {
        let a = order[i];
        let b = order[(i + 1) % n];
        mask[a * n + b] = true;
        mask[b * n + a] = true;
    }
    mask
}
fn recost(n: usize, costs: &[u64], mask: &[bool], tour: &[usize]) -> u64 {
    assert_eq!(tour.len(), n);
    assert_eq!(tour[0], 0);
    let mut seen = vec![false; n];
    let mut total = 0_u64;
    for i in 0..n {
        let a = tour[i];
        let b = tour[(i + 1) % n];
        assert!(a < n && b < n && !seen[a]);
        seen[a] = true;
        assert!(mask[a * n + b]);
        total = total.checked_add(costs[a * n + b]).unwrap();
    }
    total
}

// Independent rooted permutation enumeration, with u128 arithmetic and no DP.
fn oracle(n: usize, costs: &[u64], allowed: &[bool]) -> Option<u128> {
    fn visit(
        n: usize,
        c: &[u64],
        m: &[bool],
        order: &mut Vec<usize>,
        used: &mut Vec<bool>,
        sum: u128,
        best: &mut Option<u128>,
    ) {
        let last = *order.last().unwrap();
        if order.len() == n {
            if m[last * n] {
                let total = sum + u128::from(c[last * n]);
                *best = Some(best.map_or(total, |old| old.min(total)));
            }
            return;
        }
        for city in 1..n {
            if used[city] || !m[last * n + city] {
                continue;
            }
            used[city] = true;
            order.push(city);
            visit(
                n,
                c,
                m,
                order,
                used,
                sum + u128::from(c[last * n + city]),
                best,
            );
            order.pop();
            used[city] = false;
        }
    }
    let mut best = None;
    let mut order = vec![0];
    let mut used = vec![false; n];
    used[0] = true;
    visit(n, costs, allowed, &mut order, &mut used, 0, &mut best);
    best
}

#[test]
fn r0004_all_tiny_masks_match_independent_enumeration() {
    let n = 4;
    let edges: Vec<_> = (0..n)
        .flat_map(|a| (a + 1..n).map(move |b| (a, b)))
        .collect();
    let mut comparisons = 0;
    for encoding in 0_u64..729 {
        let mut costs = vec![0; n * n];
        let mut code = encoding;
        for &(a, b) in &edges {
            costs[a * n + b] = code % 3;
            costs[b * n + a] = code % 3;
            code /= 3;
        }
        let global = oracle(n, &costs, &full(n)).unwrap() as u64;
        for bits in 0..1_usize << edges.len() {
            let mut mask = vec![false; n * n];
            for (i, &(a, b)) in edges.iter().enumerate() {
                mask[a * n + b] = bits & (1 << i) != 0;
                mask[b * n + a] = mask[a * n + b];
            }
            let expected = oracle(n, &costs, &mask);
            let result = run(n, &costs, &mask, global);
            assert!(result.complete_dp);
            match expected {
                None => {
                    assert_eq!(result.survival, Survival::ZeroNoTour);
                    assert!(result.witness.is_none());
                }
                Some(cost) => {
                    assert_eq!(result.restricted_cost, Some(cost as u64));
                    assert_eq!(
                        result.survival.value(),
                        Some(u8::from(cost == u128::from(global)))
                    );
                    assert_eq!(
                        u128::from(recost(n, &costs, &mask, result.witness.as_ref().unwrap())),
                        cost
                    );
                }
            }
            comparisons += 1;
        }
    }
    assert_eq!(comparisons, 46_656);
    println!("SOURCE independent tiny all-mask comparisons={comparisons}");
}

#[test]
fn r0004_full_masks_agree_with_k_teacher() {
    use crate::loomlab::tsp::{DeterministicTspInstance, held_karp};
    let mut state = 11_u64;
    for n in 2..=8 {
        for _ in 0..8 {
            let mut costs = vec![0; n * n];
            let mut upper = Vec::new();
            for a in 0..n {
                for b in a + 1..n {
                    state = state
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    let value = (state >> 24) % 20;
                    costs[a * n + b] = value;
                    costs[b * n + a] = value;
                    upper.push(value);
                }
            }
            let matrix = DeterministicTspInstance::from_upper_triangle(n as u16, upper).matrix;
            let independent = held_karp(&matrix).unwrap();
            assert_eq!(
                oracle(n, &costs, &full(n)),
                Some(u128::from(independent.cost))
            );
            let result = run(n, &costs, &full(n), independent.cost);
            assert_eq!(result.survival, Survival::One);
            assert_eq!(
                recost(n, &costs, &full(n), result.witness.as_ref().unwrap()),
                independent.cost
            );
        }
    }
    println!("SOURCE independent K/full-mask instances=56");
}

#[test]
fn r0004_no_tour_degree_disconnection_and_closing_controls() {
    let n = 6;
    let costs: Vec<_> = (0..n * n).map(|i| u64::from(i / n != i % n)).collect();
    let mut degree = full(n);
    for v in 2..n {
        degree[v] = false;
        degree[v * n] = false;
    }
    assert_eq!(run(n, &costs, &degree, 6).survival, Survival::ZeroNoTour);
    let mut disconnected = vec![false; n * n];
    for group in [[0, 1, 2], [3, 4, 5]] {
        for &a in &group {
            for &b in &group {
                if a != b {
                    disconnected[a * n + b] = true;
                }
            }
        }
    }
    assert_eq!(
        run(n, &costs, &disconnected, 6).survival,
        Survival::ZeroNoTour
    );
    let mut path = cycle(n, &[0, 1, 2, 3, 4, 5]);
    path[5] = false;
    path[5 * n] = false;
    assert_eq!(run(n, &costs, &path, 6).survival, Survival::ZeroNoTour);
    assert_eq!(
        run(n, &costs, &vec![false; n * n], 6).survival,
        Survival::ZeroNoTour
    );
    let only = cycle(n, &[0, 1, 2, 3, 4, 5]);
    assert_eq!(run(n, &costs, &only, 6).survival, Survival::One);
}

#[test]
fn r0004_ties_higher_cost_and_correctness_stop() {
    for cost in [0, 7] {
        let n = 5;
        let costs: Vec<_> = (0..n * n)
            .map(|i| if i / n == i % n { 0 } else { cost })
            .collect();
        let mask = cycle(n, &[0, 3, 1, 4, 2]);
        let result = run(n, &costs, &mask, cost * n as u64);
        assert_eq!(result.survival, Survival::One);
    }
    let n = 4;
    let mut costs = vec![100; n * n];
    for i in 0..n {
        costs[i * n + i] = 0;
    }
    let cheapest = cycle(n, &[0, 1, 2, 3]);
    for i in 0..n * n {
        if cheapest[i] {
            costs[i] = 1;
        }
    }
    let expensive = cycle(n, &[0, 1, 3, 2]);
    let result = run(n, &costs, &expensive, 4);
    assert_eq!(result.survival, Survival::ZeroHigherCost);
    assert_eq!(result.restricted_cost, Some(202));
    assert_eq!(
        recost(n, &costs, &expensive, result.witness.as_ref().unwrap()),
        202
    );
    let contradiction = run(n, &costs, &full(n), 5);
    assert_eq!(
        contradiction.survival,
        Survival::CorrectnessStop(StopReason::RestrictedBelowGlobal {
            restricted: 4,
            global: 5
        })
    );
    assert_eq!(contradiction.survival.value(), None);
    assert!(contradiction.witness.is_some());
}

#[test]
fn r0004_overflow_unknown_and_forbidden_max_edges() {
    let n = 3;
    let finite = [0, u64::MAX, 0, u64::MAX, 0, 0, 0, 0, 0];
    assert_eq!(run(n, &finite, &full(n), u64::MAX).survival, Survival::One);
    let n = 4;
    let mut costs = vec![0; n * n];
    costs[1 * n + 2] = u64::MAX;
    costs[2 * n + 1] = u64::MAX;
    costs[2 * n + 3] = 1;
    costs[3 * n + 2] = 1;
    let global = oracle(n, &costs, &full(n)).unwrap();
    assert_eq!(global, 1);
    let mask = cycle(n, &[0, 1, 3, 2]);
    let safe = run(n, &costs, &mask, global as u64);
    assert_eq!(safe.survival, Survival::One);
    let overflow = run(n, &costs, &full(n), global as u64);
    assert_eq!(
        overflow.survival,
        Survival::Unknown(UnknownReason::CostOverflow)
    );
    assert!(!overflow.complete_dp);
    assert!(overflow.identity.is_some());
    assert!(overflow.witness.is_none());
}

#[test]
fn r0004_resource_timeout_and_input_identity_controls() {
    let n = 4;
    let costs = vec![0; n * n];
    let mask = full(n);
    let table = OriginalCosts {
        n,
        row_major: &costs,
    };
    let global = Some(reference(table, 0));
    let good = evaluate_restricted_mask(table, &mask, global, limits());
    assert_eq!(good.survival, Survival::One);
    for (profile, reason) in [
        (
            Limits {
                max_table_bytes: 0,
                ..limits()
            },
            UnknownReason::ResourceLimit,
        ),
        (
            Limits {
                max_work: 0,
                ..limits()
            },
            UnknownReason::WorkLimit,
        ),
        (
            Limits {
                time_limit: Some(Duration::ZERO),
                ..limits()
            },
            UnknownReason::Timeout,
        ),
    ] {
        let result = evaluate_restricted_mask(table, &mask, global, profile);
        assert_eq!(result.survival, Survival::Unknown(reason));
        assert_eq!(result.identity, good.identity);
        assert!(!result.complete_dp);
        assert!(result.witness.is_none());
    }
    assert_eq!(
        evaluate_restricted_mask(table, &mask, None, limits()).survival,
        Survival::Unknown(UnknownReason::MissingGlobalOptimum)
    );
    let mut wrong = global.unwrap();
    wrong.costs.0[0] ^= 1;
    assert_eq!(
        evaluate_restricted_mask(table, &mask, Some(wrong), limits()).survival,
        Survival::CorrectnessStop(StopReason::OptimumIdentityMismatch)
    );
    let mut altered = mask.clone();
    altered[1] = false;
    altered[n] = false;
    let result = evaluate_restricted_mask(table, &altered, global, limits());
    assert_ne!(result.identity.unwrap().mask, good.identity.unwrap().mask);
    let mut invalid = mask.clone();
    invalid[0] = true;
    assert_eq!(
        evaluate_restricted_mask(table, &invalid, global, limits()).survival,
        Survival::Unknown(UnknownReason::InvalidMask)
    );
    invalid = mask.clone();
    invalid[1] = false;
    assert_eq!(
        evaluate_restricted_mask(table, &invalid, global, limits()).survival,
        Survival::Unknown(UnknownReason::InvalidMask)
    );
    assert_eq!(
        evaluate_restricted_mask(table, &mask[..15], global, limits()).survival,
        Survival::Unknown(UnknownReason::InvalidMask)
    );
    let mut bad = costs.clone();
    bad[1] = 1;
    assert_eq!(
        evaluate_restricted_mask(
            OriginalCosts { n, row_major: &bad },
            &mask,
            global,
            limits()
        )
        .survival,
        Survival::Unknown(UnknownReason::InvalidCosts)
    );
    assert_eq!(
        restricted_mask_resources(21),
        Err(UnknownReason::UnsupportedSize)
    );
    assert_eq!(
        restricted_mask_resources(1),
        Err(UnknownReason::UnsupportedSize)
    );
    assert_eq!(run(2, &[0, 3, 3, 0], &full(2), 6).survival, Survival::One);
}

#[test]
fn r0004_sha256_and_canonical_identity_vectors() {
    for (bytes, hex) in [
        (
            &b""[..],
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        ),
        (
            &b"abc"[..],
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        ),
        (
            &b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"[..],
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
        ),
    ] {
        let mut h = sha256::Sha256::new();
        for chunk in bytes.chunks(3) {
            h.update(chunk);
        }
        assert_eq!(Digest(h.finish()).to_string(), hex);
    }
    let n = 4;
    let costs = vec![0; n * n];
    let result = run(n, &costs, &full(n), 0);
    let id = result.identity.unwrap();
    println!("SOURCE IDENTITY n={n} costs={} mask={}", id.costs, id.mask);
    // Boundary vectors are cross-checked by the author host hashlib method.
    for len in [1, 55, 56, 63, 64, 65, 127, 128, 129] {
        let bytes: Vec<_> = (0..len).map(|i| (i * 37 + 11) as u8).collect();
        let mut h = sha256::Sha256::new();
        for chunk in bytes.chunks(7) {
            h.update(chunk);
        }
        println!(
            "SOURCE SHA_BOUNDARY len={len} digest={}",
            Digest(h.finish())
        );
    }
}

#[test]
fn r0004_resource_formulas() {
    assert_eq!(size_of::<Cell>(), 16);
    let a = restricted_mask_resources(16).unwrap();
    let b = restricted_mask_resources(20).unwrap();
    assert_eq!(
        (a.cells, a.table_bytes, a.predecessor_visits),
        (524_288, 8_388_608, 1_720_320)
    );
    assert_eq!(
        (b.cells, b.table_bytes, b.predecessor_visits),
        (10_485_760, 167_772_160, 44_826_624)
    );
    assert_eq!(a.witness_payload_bytes, 128);
    assert_eq!(b.witness_payload_bytes, 160);
}

fn measure(n: usize) {
    let costs: Vec<_> = (0..n * n).map(|i| u64::from(i / n != i % n)).collect();
    let table = OriginalCosts {
        n,
        row_major: &costs,
    };
    let resources = restricted_mask_resources(n).unwrap();
    let result = evaluate_restricted_mask(
        table,
        &full(n),
        Some(reference(table, n as u64)),
        Limits {
            time_limit: Some(Duration::from_secs(120)),
            ..limits()
        },
    );
    println!(
        "SOURCE RESOURCE {}",
        serde_json::json!({"n":n,"table_bytes":resources.table_bytes,"cells":resources.cells,
        "predecessor_visits":resources.predecessor_visits,"work_bound":resources.work_bound,"actual_work":result.work,
        "elapsed_seconds":result.elapsed.as_secs_f64(),"outcome":format!("{:?}",result.survival),"label":"SOURCE author synthetic uniform control; no study data"})
    );
    assert_eq!(result.survival, Survival::One);
    assert!(result.work <= resources.work_bound);
    assert_eq!(
        recost(n, &costs, &full(n), result.witness.as_ref().unwrap()),
        n as u64
    );
}

#[test]
fn r0004_measure_n16() {
    measure(16);
}
#[test]
fn r0004_measure_n20() {
    measure(20);
}

// PROPOSED: bounded G09-04 qualification only; no study execution.
#[cfg(feature = "loomlab-atomic-metric-pilot")]
mod g09_controls;
