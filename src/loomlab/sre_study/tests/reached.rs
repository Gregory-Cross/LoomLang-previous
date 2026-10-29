//! PROPOSED: Own synthetic qualification only; no registered population or labels.
#![allow(non_snake_case)] // SOURCE: The plan specifies these exact case-sensitive test names.
use super::*;

fn rows() -> Vec<Vec<u64>> {
    vec![
        vec![0, 1, 1, 4, 7, 11],
        vec![1, 0, 3, 6, 9, 13],
        vec![1, 3, 0, 5, 9, 14],
        vec![4, 6, 5, 0, 8, 15],
        vec![7, 9, 9, 8, 0, 16],
        vec![11, 13, 14, 15, 16, 0],
    ]
}
fn raw(rows: &[Vec<u64>]) -> RawContext {
    RawContext::build(StudyCosts::primary(rows).unwrap()).unwrap()
}
fn big_rows(n: usize) -> Vec<Vec<u64>> {
    (0..n)
        .map(|u| {
            (0..n)
                .map(|v| {
                    if u == v {
                        0
                    } else {
                        1 + (((u + 1) * (v + 1) * 7919 + (u + v) * 104729) % 999983) as u64
                    }
                })
                .collect()
        })
        .collect()
}
fn nat(n: u128) -> Nat {
    let mut out = Nat::ZERO;
    out.0[0] = n as u64;
    out.0[1] = (n >> 64) as u64;
    out
}
fn ratio(n: u128, d: u128) -> ExactRatio {
    ExactRatio::new(nat(n), nat(d)).unwrap()
}
fn big_ratio(n: &[u64], d: &[u64]) -> ExactRatio {
    let mut a = Nat::ZERO;
    let mut b = Nat::ZERO;
    a.0[..n.len()].copy_from_slice(n);
    b.0[..d.len()].copy_from_slice(d);
    ExactRatio::new(a, b).unwrap()
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 2e-12 * (1.0 + b.abs()), "{a} vs {b}");
}
fn same(a: &Reached24, b: &Reached24) {
    for (a, b) in a.exact().iter().zip(b.exact()) {
        match (a, b) {
            (ExactObservation::Ratio(a), ExactObservation::Ratio(b)) => {
                assert!(a.equivalent(b).unwrap())
            }
            (ExactObservation::SqrtMean(a, b), ExactObservation::SqrtMean(c, d))
            | (ExactObservation::SqrtAbsDiff(a, b), ExactObservation::SqrtAbsDiff(c, d)) => {
                assert!(
                    (a.equivalent(c).unwrap() && b.equivalent(d).unwrap())
                        || (a.equivalent(d).unwrap() && b.equivalent(c).unwrap())
                );
            }
            _ => panic!("observation kind drift"),
        }
    }
    for (a, b) in a
        .observations()
        .unwrap()
        .iter()
        .zip(b.observations().unwrap())
    {
        close(*a, b);
    }
}

// SOURCE: Frozen Python Fraction goldens use centered squared deviations.
const GOLDEN: [[(u128, u128, u128, u128); 6]; 2] = [
    [
        (29371_u128, 29060_u128, 1593663_u128, 16889672_u128),
        (5231_u128, 5812_u128, 269230_u128, 2111209_u128),
        (1819_u128, 5812_u128, 704425_u128, 33779344_u128),
        (15587_u128, 11624_u128, 3336115_u128, 33779344_u128),
        (2393_u128, 11624_u128, 120555_u128, 33779344_u128),
        (1_u128, 5_u128, 0_u128, 1_u128),
    ],
    [
        (170331_u128, 179020_u128, 4108861053_u128, 32048160400_u128),
        (29731_u128, 35804_u128, 52136535_u128, 320481604_u128),
        (2787_u128, 8951_u128, 51633879_u128, 2563852832_u128),
        (90623_u128, 71608_u128, 224932389_u128, 2563852832_u128),
        (9597_u128, 71608_u128, 26116233_u128, 2563852832_u128),
        (11569_u128, 44755_u128, 16579794_u128, 2003010025_u128),
    ],
];
const OBSERVATIONS: [f64; 24] = [
    0.9810827597496287,
    0.05923847224196768,
    0.33261951420010255,
    0.050886524365878705,
    0.8652082458883931,
    0.06965233134778376,
    0.38022175476803755,
    0.04623321302826411,
    0.3121675089957921,
    0.0016112999712512945,
    0.14316036597905896,
    0.002495614850058475,
    1.3032377547161063,
    0.0753895972436304,
    0.3052301860287733,
    0.018068014136061572,
    0.16994425488376227,
    0.07184583297163581,
    0.0803337807457726,
    0.04118706909415888,
    0.22924812870070382,
    0.05849625740140767,
    0.0454902169436182,
    0.0909804338872364,
];
fn expected_weights() -> [ExactRatio; 5] {
    [
        ratio(380_u128, 1453_u128),
        ratio(380_u128, 1453_u128),
        ratio(285_u128, 1453_u128),
        ratio(228_u128, 1453_u128),
        ratio(180_u128, 1453_u128),
    ]
}
fn large_expected() -> (ExactRatio, ExactRatio) {
    (
        big_ratio(
            &[
                4223068170446512242,
                11613165023648556794,
                16387367573636835820,
                12334492029341171933,
                12715216086407047785,
                24756915059182325,
            ],
            &[
                8650254106971165145,
                7586888941477304631,
                896494868558014102,
                58130623892536270,
                8210457192297602733,
                24427221779462441,
            ],
        ),
        big_ratio(
            &[
                7569908913818035664,
                4002503120421696933,
                13397397774860194524,
                10267861463023822137,
                18132310496556324963,
                2675700665345418710,
                17428581694068949662,
                8307895465033217092,
                6530931856530339571,
                14242472456795979902,
                11531302656574533731,
                7982094806,
            ],
            &[
                4276993362543982187,
                12928006893459882460,
                5093461761674853911,
                1171626129593874425,
                12291480301626337128,
                11882340051844773854,
                10140664188578985265,
                965889178983301561,
                7735974851229235557,
                17297165477552772291,
                14161031572625750881,
                1702451809891,
            ],
        ),
    )
}
fn far_changed_expected() -> ExactRatio {
    ratio(68641_u128, 69260_u128)
}

#[test]
fn g08_02_weighted_vs_unweighted_witness() {
    let raw = raw(&rows());
    let reached = ReachedContext::build(&raw).unwrap();
    let weights = reached.weights(0).unwrap();
    assert_eq!(weights.len(), 5);
    for (actual, expected) in weights.iter().zip(expected_weights()) {
        assert!(actual.normalized.equivalent(&expected).unwrap());
    }
    let total = weights
        .iter()
        .fold(Nat::ZERO, |a, w| a.add(w.normalized.numerator).unwrap());
    assert_eq!(total, weights[0].normalized.denominator);
    let moment = reached.moment(0, Profile::Mean).unwrap();
    let (mn, md, vn, vd) = GOLDEN[0][0];
    assert!(moment.mean.equivalent(&ratio(mn, md)).unwrap());
    assert!(
        moment
            .population_variance
            .equivalent(&ratio(vn, vd))
            .unwrap()
    );
    let unweighted = (1..6)
        .map(|w| raw.h(w).unwrap().value(Profile::Mean).finite().unwrap())
        .sum::<f64>()
        / 5.0;
    assert!((moment.mean.finite().unwrap() - unweighted).abs() > 0.01);
    assert!(weights[0].normalized.finite().unwrap() > weights[4].normalized.finite().unwrap());
}

#[test]
fn g08_02_all_six_H_all_24_columns() {
    let raw = raw(&rows());
    let reached = ReachedContext::build(&raw).unwrap();
    for (u, node) in GOLDEN.iter().enumerate() {
        for (p, &(mn, md, vn, vd)) in PROFILES.iter().zip(node) {
            let moment = reached.moment(u, *p).unwrap();
            assert!(moment.mean.equivalent(&ratio(mn, md)).unwrap());
            assert!(
                moment
                    .population_variance
                    .equivalent(&ratio(vn, vd))
                    .unwrap()
            );
        }
    }
    let edge = reached.edge(0, 1).unwrap();
    let expected = [
        8, 9, 10, 11, 14, 15, 16, 17, 20, 21, 22, 23, 26, 27, 28, 29, 32, 33, 34, 35, 38, 39, 40,
        41,
    ];
    assert_eq!(
        edge.columns().map(|c| c.index).collect::<Vec<_>>(),
        expected
    );
    for (c, &i) in edge.columns().zip(&expected) {
        assert_eq!(c, &COLUMNS[i]);
    }
    assert_eq!(edge.schema(), SCHEMA_VERSION);
    assert_eq!(edge.numeric_version(), NUMERIC_VERSION);
    for (a, b) in edge.observations().unwrap().iter().zip(OBSERVATIONS) {
        close(*a, b);
    }
    for p in PROFILES {
        let at = 4 * p as usize;
        assert!(matches!(edge.exact()[at], ExactObservation::Ratio(_)));
        assert!(matches!(edge.exact()[at + 1], ExactObservation::Ratio(_)));
        assert!(matches!(
            edge.exact()[at + 2],
            ExactObservation::SqrtMean(_, _)
        ));
        assert!(matches!(
            edge.exact()[at + 3],
            ExactObservation::SqrtAbsDiff(_, _)
        ));
    }
}

#[test]
fn g08_02_population_not_sample_SD() {
    let reached = ReachedContext::build(&raw(&rows())).unwrap();
    let (mn, md, vn, vd) = GOLDEN[0][0];
    let m = reached.moment(0, Profile::Mean).unwrap();
    let population = vn as f64 / vd as f64;
    close(m.mean.finite().unwrap(), mn as f64 / md as f64);
    close(m.population_variance.finite().unwrap(), population);
    let sum_weight_squares = reached
        .weights(0)
        .unwrap()
        .iter()
        .map(|w| w.normalized.finite().unwrap().powi(2))
        .sum::<f64>();
    let weighted_sample = population / (1.0 - sum_weight_squares);
    assert!((population - weighted_sample).abs() > 0.001);
    assert!((population - population * 5.0 / 4.0).abs() > 0.001);
    let (a, b) = match reached.edge(0, 1).unwrap().exact()[2] {
        ExactObservation::SqrtMean(a, b) => (a, b),
        _ => panic!(),
    };
    let expected =
        (population.sqrt() + (GOLDEN[1][0].2 as f64 / GOLDEN[1][0].3 as f64).sqrt()) / 2.0;
    close(
        (a.finite().unwrap().sqrt() + b.finite().unwrap().sqrt()) / 2.0,
        expected,
    );
}

#[test]
fn g08_02_zero_variance_and_ties() {
    for n in [6, 20] {
        let rows = (0..n)
            .map(|u| (0..n).map(|v| if u == v { 0 } else { 7 }).collect())
            .collect::<Vec<Vec<u64>>>();
        let reached = ReachedContext::build(&raw(&rows)).unwrap();
        for u in 0..n {
            for weight in reached.weights(u).unwrap() {
                assert!(
                    weight
                        .normalized
                        .equivalent(&ratio(1, (n - 1) as u128))
                        .unwrap()
                );
            }
            for p in PROFILES {
                let m = reached.moment(u, p).unwrap();
                assert_eq!(m.population_variance.numerator, Nat::ZERO);
                let expected =
                    if matches!(p, Profile::Mean | Profile::Median | Profile::MinTieFraction) {
                        1
                    } else {
                        0
                    };
                assert!(m.mean.equivalent(&ratio(expected, 1)).unwrap());
            }
        }
        for chunk in reached
            .edge(0, n - 1)
            .unwrap()
            .observations()
            .unwrap()
            .chunks(4)
        {
            assert_eq!(chunk[1], 0.0);
            assert_eq!(chunk[2], 0.0);
            assert_eq!(chunk[3], 0.0);
        }
    }
    let raw = raw(&rows());
    assert_eq!(
        raw.h(0).unwrap().value(Profile::MinTieFraction).parts(),
        (2, 5)
    );
    let reached = ReachedContext::build(&raw).unwrap();
    assert!(
        reached
            .moment(1, Profile::MinTieFraction)
            .unwrap()
            .population_variance
            .finite()
            .unwrap()
            > 0.0
    );
}

#[test]
fn g08_02_all_neighbors_and_endpoint_symmetry() {
    let mut rows = rows();
    let reached = ReachedContext::build(&raw(&rows)).unwrap();
    for u in 0..6 {
        assert_eq!(
            reached
                .weights(u)
                .unwrap()
                .iter()
                .map(|w| w.neighbor)
                .collect::<Vec<_>>(),
            (0..6).filter(|&w| w != u).collect::<Vec<_>>()
        );
        for v in u + 1..6 {
            same(&reached.edge(u, v).unwrap(), &reached.edge(v, u).unwrap());
        }
    }
    assert_eq!(reached.weights(0).unwrap().last().unwrap().neighbor, 5);
    rows[0][5] = 41;
    rows[5][0] = 41;
    let changed = ReachedContext::build(&raw(&rows)).unwrap();
    let m = changed.moment(0, Profile::Mean).unwrap();
    assert!(m.mean.equivalent(&far_changed_expected()).unwrap());
    assert!(
        !m.mean
            .equivalent(&reached.moment(0, Profile::Mean).unwrap().mean)
            .unwrap()
    );
    assert!(matches!(reached.edge(0, 0), Err(Error::Edge)));
    assert!(matches!(reached.edge(0, 6), Err(Error::Edge)));
}

#[test]
fn g08_02_scale3_permutation_covariance() {
    for n in [6, 8, 20] {
        let costs = StudyCosts::primary(&big_rows(n)).unwrap();
        let original = ReachedContext::build(&RawContext::build(costs.clone()).unwrap()).unwrap();
        let scaled = ReachedContext::build(
            &RawContext::build(StudyCosts::factor_three_of(&costs).unwrap()).unwrap(),
        )
        .unwrap();
        let permutation = (0..n).rev().collect::<Vec<_>>();
        let permuted = ReachedContext::build(
            &RawContext::build(costs.permuted(&permutation).unwrap()).unwrap(),
        )
        .unwrap();
        for u in 0..n {
            for p in PROFILES {
                let a = original.moment(u, p).unwrap();
                let b = scaled.moment(u, p).unwrap();
                let c = permuted.moment(n - 1 - u, p).unwrap();
                assert!(a.mean.equivalent(&b.mean).unwrap());
                assert!(
                    a.population_variance
                        .equivalent(&b.population_variance)
                        .unwrap()
                );
                assert!(a.mean.equivalent(&c.mean).unwrap());
                assert!(
                    a.population_variance
                        .equivalent(&c.population_variance)
                        .unwrap()
                );
            }
            for v in u + 1..n {
                same(&original.edge(u, v).unwrap(), &scaled.edge(u, v).unwrap());
                same(
                    &original.edge(u, v).unwrap(),
                    &permuted.edge(n - 1 - u, n - 1 - v).unwrap(),
                );
            }
        }
        if n == 20 {
            let (mean, variance) = large_expected();
            let m = original.moment(0, Profile::Mean).unwrap();
            assert!(m.mean.equivalent(&mean).unwrap());
            assert!(m.population_variance.equivalent(&variance).unwrap());
            assert!(variance.numerator.len() > 2); // SOURCE: independent numerator exceeds128bits.
        }
    }
}

#[test]
fn g08_02_required_failure_invalidates_record() {
    assert!(matches!(
        RequiredContext::primary(&vec![vec![0; 5]; 5]),
        Err(Error::Size)
    ));
    let mut bad = rows();
    bad[0][1] = 0;
    bad[1][0] = 0;
    assert!(matches!(
        RequiredContext::primary(&bad),
        Err(Error::NonPositive)
    ));
    bad = rows();
    bad[1][0] += 1;
    assert!(matches!(
        RequiredContext::primary(&bad),
        Err(Error::Asymmetric)
    ));
    bad = rows();
    bad[0][1] = 1_000_001;
    bad[1][0] = 1_000_001;
    assert!(matches!(
        RequiredContext::primary(&bad),
        Err(Error::CostCap)
    ));
    let required = RequiredContext::primary(&rows()).unwrap();
    assert!(matches!(required.edge(0, 0), Err(Error::Edge)));
    assert!(matches!(required.edge(20, 0), Err(Error::Edge)));
    let mut record = required.edge(0, 1).unwrap();
    assert!(record.observations().is_ok());
    record.reached.values[0] = ExactObservation::Ratio(ExactRatio {
        numerator: Nat::small(1),
        denominator: Nat::ZERO,
    });
    assert!(matches!(record.observations(), Err(Error::NonFinite)));
    assert!(matches!(
        Nat([u64::MAX; WORDS]).add(Nat::small(1)),
        Err(Error::Arithmetic)
    ));
    assert!(matches!(
        Nat([u64::MAX; WORDS]).mul(Nat::small(2)),
        Err(Error::Arithmetic)
    ));
    assert!(matches!(
        Nat::ZERO.sub(Nat::small(1)),
        Err(Error::Arithmetic)
    ));
    assert!(matches!(Nat::small(3).div_small(2), Err(Error::Arithmetic)));
    assert!(matches!(
        ExactRatio::new(Nat::small(1), Nat::ZERO),
        Err(Error::Arithmetic)
    ));
}
