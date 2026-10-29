//! PROPOSED: Synthetic author controls only; no preregistered population or outcomes.
use super::landmark::{LandmarkView, reduce_anchors};
use super::proxy::{PrimitiveCounts, ProxyView, ViewStatus, checked_path_sum, closure};
use super::raw::{Error, Rational, RawContext, STUDY_SIZES, StudyCosts};
use super::registry::{COLUMNS, Group};

fn witness() -> RawContext {
    let rows = [
        [0, 9, 1, 8, 7, 6],
        [9, 0, 1, 2, 4, 5],
        [1, 1, 0, 3, 4, 5],
        [8, 2, 3, 0, 6, 7],
        [7, 4, 4, 6, 0, 2],
        [6, 5, 5, 7, 2, 0],
    ];
    RawContext::build(StudyCosts::primary(&rows.map(|r| r.to_vec())).unwrap()).unwrap()
}

fn uniform(n: usize) -> Vec<Vec<u64>> {
    let mut rows = vec![vec![1; n]; n];
    for (i, row) in rows.iter_mut().enumerate() {
        row[i] = 0;
    }
    rows
}

fn synthetic(n: usize) -> RawContext {
    let mut rows = uniform(n);
    for u in 0..n {
        for v in u + 1..n {
            let value = (1 + ((u + 1) * 37 + (v + 1) * 13 + (u + 1) * (v + 1) * 7) % 101) as u64;
            rows[u][v] = value;
            rows[v][u] = value;
        }
    }
    RawContext::build(StudyCosts::primary(&rows).unwrap()).unwrap()
}

fn ratio(a: i128, b: i128) -> Rational {
    Rational::new(a, b).unwrap()
}

#[test]
fn g08_03_shortest_path_and_shift_witness() {
    let raw = witness();
    let before = raw.costs().original().to_vec();
    let view = ProxyView::build(&raw).unwrap();
    assert_eq!(raw.scale(), ratio(5, 1));
    assert_eq!(view.distance(0, 1), Ok(2));
    assert_eq!(view.global_shift(), 7);
    assert_eq!(
        view.edge(0, 1).unwrap().exact(),
        &[
            ratio(7, 5),
            ratio(2, 9),
            ratio(7, 5),
            ratio(-7, 5),
            ratio(1, 4)
        ]
    );
    assert_eq!(view.edge(1, 0), view.edge(0, 1));
    for i in 0..6 {
        for j in 0..6 {
            assert_eq!(view.distance(i, j), view.distance(j, i));
            assert!(view.distance(i, j).unwrap() <= raw.costs().cost(i, j).unwrap());
            if i == j {
                assert_eq!(view.distance(i, j), Ok(0));
            } else {
                assert!(view.distance(i, j).unwrap() > 0);
            }
            for k in 0..6 {
                assert!(
                    view.distance(i, j).unwrap()
                        <= view.distance(i, k).unwrap() + view.distance(k, j).unwrap()
                );
            }
        }
    }
    assert_eq!(raw.costs().original(), before);
    let counts = view.provenance().counts;
    assert_eq!(counts.input_cost_words, 36);
    assert_eq!(counts.closure_relaxations, 216);
    assert!(counts.closure_updates > 0);
    assert_eq!(counts.distinct_triples, 120);
    assert_eq!(counts.edge_anchor_visits, 60);
    assert_eq!(counts.emitted_edges, 15);
    assert_eq!(counts.emitted_values, 75);
}

#[test]
fn g08_03_triangle_signed_positive_and_zero_slack() {
    let positive = RawContext::build(StudyCosts::primary(&uniform(6)).unwrap()).unwrap();
    let p = ProxyView::build(&positive).unwrap();
    assert_eq!(p.global_shift(), 0);
    assert_eq!(
        &p.edge(0, 1).unwrap().exact()[3..],
        &[Rational::ONE, Rational::ZERO]
    );
    let mut rows = uniform(6);
    rows[0][1] = 2;
    rows[1][0] = 2;
    let zero = RawContext::build(StudyCosts::primary(&rows).unwrap()).unwrap();
    let z = ProxyView::build(&zero).unwrap();
    assert_eq!(z.global_shift(), 0);
    assert_eq!(
        &z.edge(0, 1).unwrap().exact()[3..],
        &[Rational::ZERO, Rational::ZERO]
    );
    let negative = ProxyView::build(&witness()).unwrap();
    assert_eq!(
        &negative.edge(0, 1).unwrap().exact()[3..],
        &[ratio(-7, 5), ratio(1, 4)]
    );
    assert!(negative.edge(0, 1).unwrap().observations().unwrap()[3] < 0.0);
}

#[test]
#[allow(non_snake_case)]
fn g08_03_global_K_all_distinct_triples() {
    for n in STUDY_SIZES {
        let raw = synthetic(n);
        let view = ProxyView::build(&raw).unwrap();
        let mut expected = 0;
        // Independent unordered-triple route: every one of its three possible long edges.
        for a in 0..n {
            for b in a + 1..n {
                for c in b + 1..n {
                    let x = raw.costs().cost(a, b).unwrap();
                    let y = raw.costs().cost(a, c).unwrap();
                    let z = raw.costs().cost(b, c).unwrap();
                    expected = expected
                        .max(x.saturating_sub(y + z))
                        .max(y.saturating_sub(x + z))
                        .max(z.saturating_sub(x + y));
                }
            }
        }
        assert_eq!(view.global_shift(), expected);
        assert_eq!(
            view.provenance().counts.distinct_triples,
            (n * (n - 1) * (n - 2)) as u64
        );
        assert_eq!(
            view.provenance().counts.closure_relaxations,
            (n * n * n) as u64
        );
        for i in 0..n {
            for j in 0..n {
                for k in 0..n {
                    if i == j || i == k || j == k {
                        continue;
                    }
                    assert!(
                        raw.costs().cost(i, j).unwrap() + expected
                            <= raw.costs().cost(i, k).unwrap()
                                + expected
                                + raw.costs().cost(k, j).unwrap()
                                + expected
                    );
                }
            }
        }
        let scaled = RawContext::build(StudyCosts::factor_three_of(raw.costs()).unwrap()).unwrap();
        let scaled_view = ProxyView::build(&scaled).unwrap();
        assert_eq!(scaled_view.global_shift(), 3 * expected);
        for row in view.rows() {
            let [u, v] = row.endpoints();
            assert_eq!(row.exact(), scaled_view.edge(u, v).unwrap().exact());
        }
    }
}

#[test]
fn g08_03_all_anchor_even_median_spread() {
    let raw = witness();
    let view = LandmarkView::build(&raw).unwrap();
    let edge = view.edge(0, 1).unwrap();
    assert_eq!(
        edge.anchors()
            .iter()
            .map(|a| (a.vertex, a.absolute_difference))
            .collect::<Vec<_>>(),
        vec![(2, 0), (3, 6), (4, 3), (5, 1)]
    );
    assert_eq!(
        edge.exact(),
        &[ratio(1, 2), ratio(2, 5), ratio(6, 5), ratio(6, 5)]
    );
    assert_eq!(view.edge(1, 0), view.edge(0, 1));
    assert_eq!(view.provenance().counts.edge_anchor_visits, 60);
    assert_eq!(view.provenance().counts.emitted_values, 60);
    let twins = RawContext::build(StudyCosts::primary(&uniform(6)).unwrap()).unwrap();
    assert_eq!(
        LandmarkView::build(&twins)
            .unwrap()
            .edge(0, 1)
            .unwrap()
            .exact(),
        &[Rational::ZERO; 4]
    );
    for n in STUDY_SIZES {
        let r = synthetic(n);
        let original = LandmarkView::build(&r).unwrap();
        let scaled = RawContext::build(StudyCosts::factor_three_of(r.costs()).unwrap()).unwrap();
        let s = LandmarkView::build(&scaled).unwrap();
        for row in original.rows() {
            let [u, v] = row.endpoints();
            assert_eq!(row.anchors().len(), n - 2);
            assert_eq!(row.exact(), s.edge(u, v).unwrap().exact());
            assert_eq!(row.observations().unwrap().len(), 4);
        }
        assert_eq!(
            original.provenance().counts.edge_anchor_visits,
            (n * (n - 1) / 2 * (n - 2)) as u64
        );
    }
}

fn tour_cost(raw: &RawContext, tour: &[usize], shift: u64) -> u64 {
    (0..tour.len())
        .map(|i| {
            raw.costs()
                .cost(tour[i], tour[(i + 1) % tour.len()])
                .unwrap()
                + shift
        })
        .sum()
}

fn next_permutation(values: &mut [usize]) -> bool {
    let Some(i) = (0..values.len() - 1).rfind(|&i| values[i] < values[i + 1]) else {
        return false;
    };
    let j = (i + 1..values.len())
        .rfind(|&j| values[i] < values[j])
        .unwrap();
    values.swap(i, j);
    values[i + 1..].reverse();
    true
}

#[test]
#[allow(non_snake_case)]
fn g08_03_CplusK_tour_order_only() {
    let raw = witness();
    let view = ProxyView::build(&raw).unwrap();
    let a = [0, 1, 2, 3, 4, 5];
    let b = [0, 1, 3, 2, 5, 4];
    let proxy_cost = |t: &[usize]| -> u64 {
        (0..6)
            .map(|i| view.distance(t[i], t[(i + 1) % 6]).unwrap())
            .sum()
    };
    assert_eq!((tour_cost(&raw, &a, 0), tour_cost(&raw, &b, 0)), (27, 28));
    assert_eq!((proxy_cost(&a), proxy_cost(&b)), (20, 19));
    let mut permutation = [1, 2, 3, 4, 5];
    let mut seen = 0;
    loop {
        let mut tour = vec![0];
        tour.extend_from_slice(&permutation);
        assert_eq!(
            tour_cost(&raw, &tour, view.global_shift()),
            tour_cost(&raw, &tour, 0) + 6 * view.global_shift()
        );
        seen += 1;
        if !next_permutation(&mut permutation) {
            break;
        }
    }
    assert_eq!(seen, 120);
    assert!(tour_cost(&raw, &a, view.global_shift()) < tour_cost(&raw, &b, view.global_shift()));
}

#[test]
fn g08_03_no_hidden_coordinates_or_labels() {
    let raw = witness();
    let p = ProxyView::build(&raw).unwrap();
    let l = LandmarkView::build(&raw).unwrap();
    let hex = "3edcf7d3b64cb790e986c024c1936b79e4947c55b76a129d81a93e6b37cc304b";
    assert_eq!(p.provenance().input_digest.unwrap().to_string(), hex);
    assert_eq!(l.provenance().input_digest, p.provenance().input_digest);
    for receipt in [p.provenance(), l.provenance()] {
        assert_eq!(receipt.status, ViewStatus::Complete);
        assert_eq!(receipt.original_scale, raw.scale());
        assert_eq!(receipt.n, 6);
        assert!(
            !receipt.algorithm.is_empty()
                && !receipt.version.is_empty()
                && !receipt.parameters.is_empty()
        );
        assert!(!receipt.relationship.is_empty() && !receipt.input_encoding.is_empty());
        assert_eq!(receipt.counts.emitted_edges, 15);
    }
    for (i, column) in p.edge(0, 1).unwrap().columns().iter().enumerate() {
        assert_eq!(*column, COLUMNS[42 + i]);
        assert_eq!(column.group, Group::Proxy);
    }
    for (i, column) in l.edge(0, 1).unwrap().columns().iter().enumerate() {
        assert_eq!(*column, COLUMNS[47 + i]);
        assert_eq!(column.group, Group::Landmark);
    }
    assert!(p.edge(0, 0).is_err() && l.edge(6, 0).is_err() && p.distance(6, 0).is_err());
    let permutation = [3, 5, 1, 4, 0, 2];
    let permuted = RawContext::build(raw.costs().permuted(&permutation).unwrap()).unwrap();
    let pp = ProxyView::build(&permuted).unwrap();
    let lp = LandmarkView::build(&permuted).unwrap();
    for i in 0..6 {
        for j in i + 1..6 {
            assert_eq!(
                pp.edge(i, j).unwrap().exact(),
                p.edge(permutation[i], permutation[j]).unwrap().exact()
            );
            assert_eq!(
                lp.edge(i, j).unwrap().exact(),
                l.edge(permutation[i], permutation[j]).unwrap().exact()
            );
        }
    }
    assert_ne!(pp.provenance().input_digest, p.provenance().input_digest);
    assert!(
        p.rows()
            .iter()
            .all(|row| row.observations().unwrap().iter().all(|v| v.is_finite()))
    );
}

#[test]
fn g08_03_overflow_typed_no_partial_group() {
    assert_eq!(checked_path_sum(u64::MAX, 1), Err(Error::Arithmetic));
    let mut counts = PrimitiveCounts::default();
    assert_eq!(
        closure(2, &[0, u64::MAX, u64::MAX, 0], &mut counts),
        Err(Error::Arithmetic)
    );
    assert_eq!(closure(2, &[0], &mut counts), Err(Error::Shape));
    let mut values = [u64::MAX, u64::MAX];
    assert_eq!(
        reduce_anchors(&mut values, Rational::ONE, &mut 0),
        Err(Error::Arithmetic)
    );
    assert_eq!(values, [u64::MAX, u64::MAX]);
    let mut tiny = [1, 2];
    assert_eq!(
        reduce_anchors(&mut tiny, ratio(1, i128::MAX), &mut 0),
        Err(Error::Arithmetic)
    );
    assert_eq!(
        reduce_anchors(&mut [], Rational::ONE, &mut 0),
        Err(Error::Arithmetic)
    );
    let mut odd = [9, 0, 3];
    assert_eq!(
        reduce_anchors(&mut odd, ratio(3, 1), &mut 0).unwrap(),
        [ratio(4, 3), Rational::ONE, ratio(3, 1), ratio(3, 1)]
    );
    // Production admission is much smaller; forced overflow above targets the actual kernels.
    let mut rows = uniform(6);
    rows[0][1] = u64::MAX;
    rows[1][0] = u64::MAX;
    assert_eq!(StudyCosts::primary(&rows), Err(Error::CostCap));
}
