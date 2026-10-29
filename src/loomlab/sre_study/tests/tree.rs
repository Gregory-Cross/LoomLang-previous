//! PROPOSED: Synthetic TREE6 author controls, not study data or independent review.
use super::raw::{Error as RawError, Rational, RawContext, StudyCosts};
use super::registry::{COLUMNS, Group};
use super::tree::{Error, TreeContext, WeightedEdge, synthetic_tree, verify_selected};

fn uniform(n: usize, c: u64) -> Vec<Vec<u64>> {
    (0..n)
        .map(|u| (0..n).map(|v| if u == v { 0 } else { c }).collect())
        .collect()
}
fn fixture() -> Vec<Vec<u64>> {
    let mut rows = uniform(6, 20);
    for (u, v, c) in [(0, 1, 2), (1, 2, 3), (1, 3, 4), (3, 4, 5), (3, 5, 6)] {
        rows[u][v] = c;
        rows[v][u] = c;
    }
    rows
}
fn raw(rows: &[Vec<u64>]) -> RawContext {
    RawContext::build(StudyCosts::primary(rows).unwrap()).unwrap()
}
fn pairs(edges: &[WeightedEdge]) -> Vec<(usize, usize)> {
    let mut out: Vec<_> = edges.iter().map(|e| (e.u, e.v)).collect();
    out.sort_unstable();
    out
}
fn ratios(values: &[(i128, i128); 6]) -> [Rational; 6] {
    values.map(|(a, b)| Rational::new(a, b).unwrap())
}

#[allow(non_snake_case)]
#[test]
fn g08_04_kruskal_vs_oriented_Prim_tie_witness() {
    // SOURCE: Q FINITE_PAPER_CHECKS.json / witness / MST_tie, verbatim cost table.
    let rows = vec![
        vec![0, 2, 1, 1, 2],
        vec![2, 0, 2, 1, 1],
        vec![1, 2, 0, 1, 1],
        vec![1, 1, 1, 0, 1],
        vec![2, 1, 1, 1, 0],
    ];
    let tree = synthetic_tree(&rows, 10).unwrap();
    assert_eq!(pairs(tree.edges()), vec![(0, 2), (0, 3), (1, 3), (1, 4)]);
    let mut reached = [false; 5];
    reached[0] = true;
    let mut prim = Vec::new();
    for _ in 1..5 {
        let mut best = None;
        for u in 0..5 {
            if reached[u] {
                for v in 0..5 {
                    if !reached[v] {
                        let key = (rows[u][v], u, v);
                        best = Some(best.map_or(key, |x: (u64, usize, usize)| x.min(key)));
                    }
                }
            }
        }
        let (weight, u, v) = best.unwrap();
        reached[v] = true;
        prim.push(WeightedEdge {
            u: u.min(v),
            v: u.max(v),
            weight,
        });
    }
    assert_eq!(pairs(&prim), vec![(0, 2), (0, 3), (1, 3), (2, 4)]);
    assert_ne!(pairs(&prim), pairs(tree.edges()));
    assert_eq!(tree.total_weight(), 4);
    assert_eq!(tree.tie_rule(), "original-C:(weight,min_ID,max_ID)");
    assert_eq!(StudyCosts::primary(&rows), Err(RawError::Size));
}

#[test]
fn g08_04_independent_tree_cut_and_connectivity() {
    let context = raw(&fixture());
    let tree = TreeContext::build(&context).unwrap();
    let edges = tree.selected().edges();
    assert_eq!(edges.len(), 5);
    assert_eq!(tree.audit().total_weight(), 20);
    for removed in edges {
        let mut side = [false; 6];
        side[removed.u] = true;
        loop {
            let old = side;
            for edge in edges {
                if edge != removed && (side[edge.u] || side[edge.v]) {
                    side[edge.u] = true;
                    side[edge.v] = true;
                }
            }
            if old == side {
                break;
            }
        }
        assert!(!side[removed.v]);
        for u in 0..6 {
            for v in u + 1..6 {
                if side[u] != side[v] {
                    assert!(
                        (context.costs().cost(u, v).unwrap(), u, v)
                            >= (removed.weight, removed.u, removed.v)
                    );
                }
            }
        }
    }
    let mut bad = edges.to_vec();
    bad[0].weight += 1;
    assert_eq!(verify_selected(&context, &bad), Err(Error::TreeWeight));
    bad = edges.to_vec();
    bad[4] = bad[0];
    assert_eq!(verify_selected(&context, &bad), Err(Error::TreeShape));
    bad = edges.to_vec();
    bad[4] = WeightedEdge {
        u: 0,
        v: 5,
        weight: 20,
    };
    assert_eq!(verify_selected(&context, &bad), Err(Error::NotMinimal));
    let tied = raw(&uniform(6, 1));
    let wrong_tie: Vec<_> = [(0, 1), (0, 2), (0, 3), (0, 4), (1, 5)]
        .map(|(u, v)| WeightedEdge { u, v, weight: 1 })
        .into();
    assert_eq!(verify_selected(&tied, &wrong_tie), Err(Error::TieRule));
    let disconnected: Vec<_> = [(0, 1), (0, 2), (1, 2), (3, 4), (3, 5)]
        .map(|(u, v)| WeightedEdge { u, v, weight: 1 })
        .into();
    assert_eq!(
        verify_selected(&tied, &disconnected),
        Err(Error::Disconnected)
    );
}

#[test]
fn g08_04_all_pairs_tree_paths() {
    let context = raw(&fixture());
    let tree = TreeContext::build(&context).unwrap();
    let mut d = [[u64::MAX; 6]; 6];
    for (i, row) in d.iter_mut().enumerate() {
        row[i] = 0;
    }
    for edge in tree.selected().edges() {
        d[edge.u][edge.v] = edge.weight;
        d[edge.v][edge.u] = edge.weight;
    }
    for k in 0..6 {
        for u in 0..6 {
            for v in 0..6 {
                if let Some(sum) = d[u][k].checked_add(d[k][v]) {
                    d[u][v] = d[u][v].min(sum);
                }
            }
        }
    }
    for u in 0..6 {
        for v in 0..6 {
            assert_eq!(tree.audit().path_cost(u, v).unwrap(), d[u][v]);
        }
    }
    assert_eq!(tree.audit().path_cost(0, 5).unwrap(), 12);
    assert_eq!(tree.audit().path_cost(2, 4).unwrap(), 12);
    assert_eq!(
        tree.audit().path_cost(6, 0),
        Err(Error::Primitive(RawError::Edge))
    );
    assert_eq!(tree.edge(0, 0), Err(Error::Primitive(RawError::Edge)));
    assert_eq!(tree.edge(0, 6), Err(Error::Primitive(RawError::Edge)));
}

#[test]
fn g08_04_six_columns_member_degrees() {
    let context = raw(&fixture());
    let tree = TreeContext::build(&context).unwrap();
    assert_eq!(context.scale(), Rational::integer(20));
    assert_eq!(tree.audit().degrees(), &[1, 3, 1, 3, 1, 1]);
    assert_eq!(
        tree.edge(0, 5).unwrap().exact(),
        &ratios(&[(3, 5), (-2, 5), (3, 5), (0, 1), (1, 5), (0, 1)])
    );
    assert_eq!(
        tree.edge(1, 3).unwrap().exact(),
        &ratios(&[(1, 5), (0, 1), (1, 1), (1, 1), (3, 5), (0, 1)])
    );
    let row = tree.edge(0, 1).unwrap();
    assert_eq!(
        row.exact(),
        &ratios(&[(1, 10), (0, 1), (1, 1), (1, 1), (2, 5), (2, 5)])
    );
    assert_eq!(
        row.descriptors().map(|x| x.id),
        [
            "tree_distance",
            "tree_residual",
            "tree_stretch",
            "tree_member",
            "tree_degree_mean",
            "tree_degree_absdiff"
        ]
    );
    for (offset, descriptor) in row.descriptors().iter().enumerate() {
        assert_eq!(**descriptor, COLUMNS[51 + offset]);
        assert_eq!(descriptor.group, Group::Tree);
    }
    assert_eq!(row.schema(), super::registry::SCHEMA_VERSION);
    assert_eq!(row.numeric_version(), super::raw::NUMERIC_VERSION);
    assert!(row.observations().unwrap().iter().all(|x| x.is_finite()));
    assert!(std::ptr::eq(tree.raw(), &context));
}

#[test]
fn g08_04_nonmetric_signed_residual() {
    let context = raw(&fixture());
    let tree = TreeContext::build(&context).unwrap();
    assert_eq!(
        tree.edge(0, 5).unwrap().exact()[1],
        Rational::new(-2, 5).unwrap()
    );
    assert_eq!(
        tree.edge(0, 5).unwrap().exact()[2],
        Rational::new(3, 5).unwrap()
    );
    let tied = raw(&uniform(6, 1));
    let star = TreeContext::build(&tied).unwrap();
    assert_eq!(star.edge(1, 2).unwrap().exact()[1], Rational::ONE);
    assert_eq!(star.edge(1, 2).unwrap().exact()[2], Rational::integer(2));
    // Numeric nonmetric features imply neither exact fit nor domination.
}

#[test]
fn g08_04_scale3_endpoint_and_tie_sensitivity() {
    let primary = raw(&fixture());
    let base = TreeContext::build(&primary).unwrap();
    let scaled = RawContext::build(StudyCosts::factor_three_of(primary.costs()).unwrap()).unwrap();
    let scale_tree = TreeContext::build(&scaled).unwrap();
    assert_eq!(
        pairs(base.selected().edges()),
        pairs(scale_tree.selected().edges())
    );
    assert_eq!(
        scale_tree.selected().total_weight(),
        3 * base.selected().total_weight()
    );
    let perm = [2, 5, 0, 4, 1, 3];
    let permuted = RawContext::build(primary.costs().permuted(&perm).unwrap()).unwrap();
    let perm_tree = TreeContext::build(&permuted).unwrap();
    for u in 0..6 {
        for v in u + 1..6 {
            assert_eq!(base.edge(u, v).unwrap(), base.edge(v, u).unwrap());
            assert_eq!(base.edge(u, v).unwrap(), scale_tree.edge(u, v).unwrap());
            assert_eq!(
                perm_tree.edge(u, v).unwrap(),
                base.edge(perm[u], perm[v]).unwrap()
            );
            assert_eq!(
                scale_tree.audit().path_cost(u, v).unwrap(),
                3 * base.audit().path_cost(u, v).unwrap()
            );
        }
    }
    let tied = raw(&uniform(6, 1));
    let original = TreeContext::build(&tied).unwrap();
    let swap = [1, 0, 2, 3, 4, 5];
    let changed = RawContext::build(tied.costs().permuted(&swap).unwrap()).unwrap();
    let changed_tree = TreeContext::build(&changed).unwrap();
    assert_ne!(
        original.edge(0, 2).unwrap(),
        changed_tree.edge(1, 2).unwrap()
    );
    assert_eq!(original.edge(0, 2).unwrap().exact()[3], Rational::ONE);
    assert_eq!(changed_tree.edge(1, 2).unwrap().exact()[3], Rational::ZERO);
}

#[test]
fn g08_04_overflow_or_limit_no_partial_tree() {
    let context = raw(&fixture());
    assert!(matches!(
        TreeContext::build_with_edge_limit(&context, 14),
        Err(Error::Limit)
    ));
    assert!(matches!(
        TreeContext::build_with_edge_limit(&context, 0),
        Err(Error::Limit)
    ));
    assert_eq!(
        TreeContext::build_with_edge_limit(&context, 15)
            .unwrap()
            .selected()
            .edges()
            .len(),
        5
    );
    assert_eq!(
        synthetic_tree(&uniform(3, u64::MAX), 3),
        Err(Error::Primitive(RawError::Arithmetic))
    );
    assert_eq!(
        synthetic_tree(&[vec![0, 1], vec![1]], 3),
        Err(Error::TreeShape)
    );
    for n in [8, 12, 16, 20] {
        let large = raw(&uniform(n, 1_000_000));
        let tree = TreeContext::build(&large).unwrap();
        assert_eq!(tree.selected().edges().len(), n - 1);
        assert_eq!(tree.selected().total_weight(), (n as u64 - 1) * 1_000_000);
        assert_eq!(tree.audit().path_cost(1, n - 1).unwrap(), 2_000_000);
    }
}
