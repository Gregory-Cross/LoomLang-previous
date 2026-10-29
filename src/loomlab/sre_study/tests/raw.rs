//! PROPOSED: Hand-constructed qualification only; no registered population, labels or outcomes.
use super::{raw::*, registry::*};
fn q(a: i128, b: i128) -> Rational {
    Rational::new(a, b).unwrap()
}
fn matrix(n: usize, c: u64) -> Vec<Vec<u64>> {
    let mut m = vec![vec![c; n]; n];
    for (i, r) in m.iter_mut().enumerate() {
        r[i] = 0;
    }
    m
}
fn witness() -> Vec<Vec<u64>> {
    let mut m = matrix(6, 20);
    for (j, c) in [2, 2, 6, 10, 14].into_iter().enumerate() {
        m[0][j + 1] = c;
        m[j + 1][0] = c;
    }
    m
}
fn context(m: &[Vec<u64>]) -> RawContext {
    RawContext::build(StudyCosts::primary(m).unwrap()).unwrap()
}
#[test]
fn g08_01_registry_64_11_exact_order() {
    let ids = [
        "cost",
        "rank_mean",
        "rank_absdiff",
        "rank_min",
        "cheap_gap_mean",
        "ln_n",
        "endpoint_mean_mean",
        "endpoint_mean_absdiff",
        "reached_mean_mean_mean",
        "reached_mean_mean_absdiff",
        "reached_sd_mean_mean",
        "reached_sd_mean_absdiff",
        "endpoint_median_mean",
        "endpoint_median_absdiff",
        "reached_mean_median_mean",
        "reached_mean_median_absdiff",
        "reached_sd_median_mean",
        "reached_sd_median_absdiff",
        "endpoint_mad_mean",
        "endpoint_mad_absdiff",
        "reached_mean_mad_mean",
        "reached_mean_mad_absdiff",
        "reached_sd_mad_mean",
        "reached_sd_mad_absdiff",
        "endpoint_spread_mean",
        "endpoint_spread_absdiff",
        "reached_mean_spread_mean",
        "reached_mean_spread_absdiff",
        "reached_sd_spread_mean",
        "reached_sd_spread_absdiff",
        "endpoint_second_gap_mean",
        "endpoint_second_gap_absdiff",
        "reached_mean_second_gap_mean",
        "reached_mean_second_gap_absdiff",
        "reached_sd_second_gap_mean",
        "reached_sd_second_gap_absdiff",
        "endpoint_min_tie_fraction_mean",
        "endpoint_min_tie_fraction_absdiff",
        "reached_mean_min_tie_fraction_mean",
        "reached_mean_min_tie_fraction_absdiff",
        "reached_sd_min_tie_fraction_mean",
        "reached_sd_min_tie_fraction_absdiff",
        "closure_residual",
        "closure_ratio",
        "shift",
        "triangle_min",
        "triangle_bad_fraction",
        "landmark_mean",
        "landmark_median",
        "landmark_max",
        "landmark_spread",
        "tree_distance",
        "tree_residual",
        "tree_stretch",
        "tree_member",
        "tree_degree_mean",
        "tree_degree_absdiff",
        "alpha",
        "alpha_zero",
        "alpha_root_incident",
        "proxy_missing",
        "landmark_missing",
        "tree_missing",
        "alpha_missing",
    ];
    assert_eq!(COLUMNS.len(), 64);
    for (i, (c, id)) in COLUMNS.iter().zip(ids).enumerate() {
        assert_eq!((c.index, c.id), (i, id));
        assert!(!c.formula.is_empty());
        assert!(!COLUMNS[..i].iter().any(|x| x.id == c.id));
    }
    let pairs = [
        ("rank_mean", "reached_sd_mean_mean"),
        ("closure_residual", "rank_mean"),
        ("tree_residual", "rank_mean"),
        ("tree_residual", "alpha"),
        ("landmark_mean", "endpoint_spread_mean"),
        ("triangle_min", "endpoint_spread_mean"),
        ("rank_mean", "ln_n"),
        ("proxy_missing", "rank_mean"),
        ("landmark_missing", "rank_mean"),
        ("tree_missing", "rank_mean"),
        ("alpha_missing", "rank_mean"),
    ];
    assert_eq!(INTERACTIONS.len(), 11);
    for (x, (a, b)) in INTERACTIONS.iter().zip(pairs) {
        assert_eq!((COLUMNS[x.left].id, COLUMNS[x.right].id), (a, b));
        assert!(x.formula.contains("joint original masks"));
    }
    assert_eq!(RAW_INDICES.len(), 18);
    for i in RAW_INDICES {
        assert_eq!(COLUMNS[i].group, Group::Raw);
    }
    assert_eq!(PROFILES.len(), 6);
    assert_eq!(REGISTRY_SHA256.len(), 64);
    assert_eq!(PROTOCOL_SHA256.len(), 64);
}
#[test]
fn g08_01_median_even_and_all_costs() {
    let mut m = matrix(8, 1);
    let mut k = 1;
    for u in 0..8 {
        for v in u + 1..8 {
            m[u][v] = k;
            m[v][u] = k;
            k += 1;
        }
    }
    let c = context(&m);
    assert_eq!(c.scale(), q(29, 2));
    assert_ne!(c.scale(), q(4, 1));
    assert_eq!(
        c.edge(0, 1).unwrap().exact()[0],
        ExactValue::Ratio(q(2, 29))
    );
    assert_eq!(context(&matrix(6, 7)).scale(), q(7, 1));
}
#[test]
fn g08_01_midrank_ties_excluding_self() {
    let mut m = matrix(6, 7);
    for v in 1..6 {
        let c = if v <= 3 { 2 } else { 8 };
        m[0][v] = c;
        m[v][0] = c;
    }
    let c = context(&m);
    assert_eq!(c.rank(0, 1).unwrap(), q(1, 4));
    assert_eq!(c.rank(1, 0).unwrap(), q(0, 1));
    assert_eq!(c.rank(0, 5).unwrap(), q(7, 8));
    assert_eq!(c.rank(0, 0), Err(Error::Edge));
    let ties = context(&matrix(6, 7));
    assert_eq!(ties.rank(0, 1).unwrap(), q(1, 2));
    let row = c.edge(0, 1).unwrap();
    assert_eq!(
        &row.exact()[1..4],
        &[
            ExactValue::Ratio(q(1, 8)),
            ExactValue::Ratio(q(1, 4)),
            ExactValue::Ratio(q(0, 1))
        ]
    );
}
#[test]
fn g08_01_cheap_min_includes_current_edge() {
    let mut m = matrix(6, 10);
    m[0][1] = 1;
    m[1][0] = 1;
    let c = context(&m);
    assert_eq!(c.edge(0, 1).unwrap().exact()[4], ExactValue::Ratio(q(0, 1)));
    assert_eq!(c.edge(0, 1).unwrap(), c.edge(1, 0).unwrap());
}
#[allow(non_snake_case)]
#[test]
fn g08_01_six_H_profiles_and_endpoints() {
    let c = context(&witness());
    assert_eq!(c.scale(), q(20, 1));
    assert_eq!(
        c.h(0).unwrap().exact(),
        &[q(17, 50), q(3, 10), q(1, 5), q(3, 5), q(0, 1), q(2, 5)]
    );
    assert_eq!(
        c.h(1).unwrap().exact(),
        &[q(41, 50), q(1, 1), q(0, 1), q(9, 10), q(9, 10), q(1, 5)]
    );
    let row = c.edge(0, 1).unwrap();
    let expected = [
        q(29, 50),
        q(12, 25),
        q(13, 20),
        q(7, 10),
        q(1, 10),
        q(1, 5),
        q(3, 4),
        q(3, 10),
        q(9, 20),
        q(9, 10),
        q(3, 10),
        q(1, 5),
    ];
    for (got, want) in row.exact()[6..].iter().zip(expected) {
        assert_eq!(*got, ExactValue::Ratio(want));
    }
    assert_eq!(row.exact()[5], ExactValue::NaturalLogNodeCount(6));
    assert!(row.observations().unwrap().iter().all(|x| x.is_finite()));
    assert!((row.observations().unwrap()[5] - (6_f64).ln()).abs() < 1e-12);
}
#[test]
fn g08_01_positive_domain_and_no_metadata_input() {
    assert_eq!(StudyCosts::primary(&matrix(5, 1)), Err(Error::Size));
    assert_eq!(StudyCosts::primary(&matrix(24, 1)), Err(Error::Size));
    let mut m = matrix(6, 1);
    m[0].pop();
    assert_eq!(StudyCosts::primary(&m), Err(Error::Shape));
    let mut m = matrix(6, 1);
    m[0][0] = 1;
    assert_eq!(StudyCosts::primary(&m), Err(Error::Diagonal));
    let mut m = matrix(6, 1);
    m[0][1] = 0;
    assert_eq!(StudyCosts::primary(&m), Err(Error::NonPositive));
    let mut m = matrix(6, 1);
    m[0][1] = 2;
    assert_eq!(StudyCosts::primary(&m), Err(Error::Asymmetric));
    assert_eq!(
        StudyCosts::primary(&matrix(6, 1_000_001)),
        Err(Error::CostCap)
    );
    assert_eq!(
        StudyCosts::primary(&matrix(6, u64::MAX)),
        Err(Error::CostCap)
    );
    let primary = StudyCosts::primary(&matrix(20, 1_000_000)).unwrap();
    let scaled = StudyCosts::factor_three_of(&primary).unwrap();
    assert_eq!(scaled.cost(0, 1).unwrap(), 3_000_000);
    assert_eq!(StudyCosts::factor_three_of(&scaled), Err(Error::CostCap));
    let c = RawContext::build(primary.clone()).unwrap();
    assert_eq!(c.costs(), &primary);
    assert_eq!(c.edge(0, 20), Err(Error::Edge));
    assert_eq!(c.edge(1, 1), Err(Error::Edge));
    assert_eq!(
        std::mem::size_of::<StudyCosts>(),
        std::mem::size_of::<usize>() + std::mem::size_of::<Vec<u64>>()
    );
    assert_eq!(
        primary.permuted(&[0, 0, 1, 2, 3, 4]),
        Err(Error::Permutation)
    );
}
#[test]
fn g08_01_scale3_and_permutation_exact_primitives() {
    let original = StudyCosts::primary(&witness()).unwrap();
    let scaled = StudyCosts::factor_three_of(&original).unwrap();
    let order = [2, 5, 1, 4, 0, 3];
    let permuted = original.permuted(&order).unwrap();
    let a = RawContext::build(original).unwrap();
    let b = RawContext::build(scaled).unwrap();
    let p = RawContext::build(permuted).unwrap();
    assert_eq!(b.scale(), a.scale().mul(q(3, 1)).unwrap());
    for u in 0..6 {
        for v in u + 1..6 {
            let x = a.edge(u, v).unwrap();
            assert_eq!(x, b.edge(u, v).unwrap());
            assert_eq!(x, a.edge(v, u).unwrap());
            let pu = order.iter().position(|&z| z == u).unwrap();
            let pv = order.iter().position(|&z| z == v).unwrap();
            assert_eq!(x, p.edge(pu, pv).unwrap());
            for (left, right) in x
                .observations()
                .unwrap()
                .iter()
                .zip(p.edge(pu, pv).unwrap().observations().unwrap())
            {
                assert!((*left - right).abs() <= 1e-10);
            }
        }
    }
}
