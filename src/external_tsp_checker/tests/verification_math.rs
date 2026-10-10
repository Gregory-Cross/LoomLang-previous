//! Fixed expectations reviewed in C0174; do not compute expected minima using Q.
use loom_external_tsp_checker::{check_mathematics, meter::Meter, model::*};

fn meter() -> Meter {
    Meter::new(10_000_000, 10_000)
}
fn matrix(values: &[i128]) -> Matrix {
    let n = if values.len() == 3 { 3 } else { 4 };
    Matrix::new((0..n as u64).collect(), values.to_vec(), &mut meter()).unwrap()
}
fn rational(n: i128, s: i128) -> Rational {
    Rational::new(n, s).unwrap()
}
fn tour(order: &[usize], value: i128) -> Claim {
    Claim::Tour(TourCertificate {
        closed_order: order.to_vec(),
        claimed: rational(value, 1),
    })
}
fn bound(
    root: usize,
    scale: i128,
    p: &[i128],
    tree: &[(usize, usize)],
    pair: [usize; 2],
    value: i128,
) -> OneTreeCertificate {
    OneTreeCertificate {
        root,
        scale,
        potentials: p.to_vec(),
        contributions: vec![],
        nonroot_edges: tree.to_vec(),
        root_neighbors: pair,
        claimed: rational(value, scale),
        upper_tour: None,
    }
}
fn reject(result: Check<MathematicalValue>, reason: Rejected) {
    assert_eq!(
        result.unwrap_err().disposition,
        Disposition::Rejected(reason)
    );
}
// Independent fixed upper-triangle lookup in the test oracle, no Matrix::edge.
fn fixed_edge(w: &[i128; 6], u: usize, v: usize) -> i128 {
    let pair = if u < v { (u, v) } else { (v, u) };
    w[match pair {
        (0, 1) => 0,
        (0, 2) => 1,
        (0, 3) => 2,
        (1, 2) => 3,
        (1, 3) => 4,
        (2, 3) => 5,
        _ => panic!("invalid fixture edge"),
    }]
}
fn all_four_root_candidates(
    c: &[i128; 6],
    s: i128,
    p: &[i128; 4],
    w: &[i128; 6],
    minima: &[i128; 4],
    numerators: &[i128; 4],
    minimum_counts: &[usize; 4],
) {
    let original = matrix(c);
    for root in 0..4 {
        let v: Vec<_> = (0..4).filter(|x| *x != root).collect();
        let choices = [(v[0], v[1]), (v[0], v[2]), (v[1], v[2])];
        let mut accepted = 0;
        for omitted in 0..3 {
            let tree: Vec<_> = choices
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != omitted)
                .map(|(_, e)| *e)
                .collect();
            for pair in choices {
                let value = fixed_edge(w, tree[0].0, tree[0].1)
                    + fixed_edge(w, tree[1].0, tree[1].1)
                    + fixed_edge(w, root, pair.0)
                    + fixed_edge(w, root, pair.1);
                let cert = bound(root, s, p, &tree, [pair.0, pair.1], numerators[root]);
                let result = check_mathematics(
                    &original,
                    Scope::GlobalOriginal,
                    &Claim::OneTree(cert),
                    &mut meter(),
                );
                if value == minima[root] {
                    assert_eq!(
                        result.unwrap(),
                        MathematicalValue::RootOneTreeLower(rational(numerators[root], s))
                    );
                    accepted += 1;
                } else {
                    assert!(matches!(
                        result.unwrap_err().disposition,
                        Disposition::Rejected(
                            Rejected::NonminimalTree | Rejected::NonminimalRootPair
                        )
                    ));
                }
            }
        }
        assert_eq!(accepted, minimum_counts[root]);
    }
}

// V01
#[test]
fn tour_all_presentations() {
    let m = matrix(&[2, 3, 4, 5, 6, 7]);
    for order in [
        [0, 1, 2, 3, 0],
        [0, 1, 3, 2, 0],
        [0, 2, 1, 3, 0],
        [1, 2, 3, 0, 1],
        [0, 3, 2, 1, 0],
    ] {
        assert_eq!(
            check_mathematics(&m, Scope::GlobalOriginal, &tour(&order, 18), &mut meter()).unwrap(),
            MathematicalValue::TourUpper(rational(18, 1))
        );
    }
}
// V02
#[test]
fn tour_invalid_population_or_closure() {
    let m = matrix(&[2, 3, 4, 5, 6, 7]);
    for order in [
        vec![0, 1, 1, 3, 0],
        vec![0, 1, 2, 0],
        vec![0, 1, 2, 3, 2],
        vec![0, 1, 2, 4, 0],
        vec![0, 0, 2, 3, 0],
    ] {
        reject(
            check_mathematics(&m, Scope::GlobalOriginal, &tour(&order, 18), &mut meter()),
            Rejected::TourInvalid,
        );
    }
}
// V04
#[test]
fn minimum_one_trees_all_roots() {
    all_four_root_candidates(
        &[2, 3, 4, 5, 6, 7],
        1,
        &[0; 4],
        &[2, 3, 4, 5, 6, 7],
        &[16, 14, 14, 15],
        &[16, 14, 14, 15],
        &[1, 1, 1, 1],
    );
    all_four_root_candidates(
        &[1, 2, 3, 1, 1, 9],
        1,
        &[0; 4],
        &[1, 2, 3, 1, 1, 9],
        &[5, 7, 5, 6],
        &[5, 7, 5, 6],
        &[1, 3, 1, 1],
    );
    all_four_root_candidates(
        &[1; 6],
        2,
        &[0, 1, 0, 0],
        &[3, 2, 2, 3, 3, 2],
        &[9, 10, 9, 9],
        &[7, 8, 7, 7],
        &[2, 9, 2, 2],
    );
}
// V05
#[test]
fn negative_and_tied_weights() {
    all_four_root_candidates(
        &[2, 3, 4, 5, 6, 7],
        1,
        &[-2, -3, -4, -5],
        &[-3, -3, -3, -2, -2, -2],
        &[-10, -11, -11, -11],
        &[18, 17, 17, 17],
        &[9, 2, 2, 2],
    );
    all_four_root_candidates(&[0; 6], 1, &[0; 4], &[0; 6], &[0; 4], &[0; 4], &[9; 4]);
}
// V07
#[test]
fn legal_nonminimum_tree_rejected() {
    let m = matrix(&[1, 2, 3, 1, 1, 9]);
    let cert = bound(0, 1, &[0; 4], &[(1, 2), (2, 3)], [1, 2], 13);
    let failure = check_mathematics(
        &m,
        Scope::GlobalOriginal,
        &Claim::OneTree(cert),
        &mut meter(),
    )
    .unwrap_err();
    assert_eq!(
        failure.disposition,
        Disposition::Rejected(Rejected::NonminimalTree)
    );
    assert_eq!(
        failure.witness,
        Witness::Exchange {
            entering: (1, 3),
            removed: (2, 3),
            edge_weight: 1,
            path_maximum: 9
        }
    );
}
// V08
#[test]
fn nonminimum_root_pair_rejected() {
    let m = matrix(&[1, 2, 3, 1, 1, 9]);
    let cert = bound(0, 1, &[0; 4], &[(1, 2), (1, 3)], [1, 3], 6);
    reject(
        check_mathematics(
            &m,
            Scope::GlobalOriginal,
            &Claim::OneTree(cert),
            &mut meter(),
        ),
        Rejected::NonminimalRootPair,
    );
}
// V09
#[test]
fn complete_domain_required() {
    let failure = Matrix::new(vec![0, 1, 2, 3], vec![1, 2, 3, 1, 9], &mut meter()).unwrap_err();
    assert_eq!(
        failure.disposition,
        Disposition::Rejected(Rejected::SubjectMismatch)
    );
    // Legal submitted E3 sparse tree is still checked against the missing edge.
    legal_nonminimum_tree_rejected();
}
// V10
#[test]
fn tree_structure_and_n3_boundary() {
    let m = matrix(&[0, 2, 5]);
    for root in 0..3 {
        let v: Vec<_> = (0..3).filter(|x| *x != root).collect();
        let cert = bound(root, 2, &[4, -7, 1], &[(v[0], v[1])], [v[0], v[1]], 14);
        assert_eq!(
            check_mathematics(
                &m,
                Scope::GlobalOriginal,
                &Claim::OneTree(cert),
                &mut meter()
            )
            .unwrap(),
            MathematicalValue::RootOneTreeLower(rational(14, 2))
        );
    }
    let m = matrix(&[1; 6]);
    for tree in [
        vec![(1, 2), (1, 2)],
        vec![(0, 1), (2, 3)],
        vec![(1, 1), (2, 3)],
        vec![(1, 2), (2, 4)],
    ] {
        reject(
            check_mathematics(
                &m,
                Scope::GlobalOriginal,
                &Claim::OneTree(bound(0, 1, &[0; 4], &tree, [1, 2], 4)),
                &mut meter(),
            ),
            Rejected::Malformed,
        );
    }
    reject(
        check_mathematics(
            &m,
            Scope::GlobalOriginal,
            &Claim::OneTree(bound(0, 1, &[0; 4], &[(1, 2), (1, 3)], [1, 1], 4)),
            &mut meter(),
        ),
        Rejected::Malformed,
    );
}
// V11
#[test]
fn exact_rational_value() {
    let m = matrix(&[1; 6]);
    let mut cert = bound(0, 2, &[0, 1, 0, 0], &[(1, 2), (2, 3)], [2, 3], 7);
    assert_eq!(
        check_mathematics(
            &m,
            Scope::GlobalOriginal,
            &Claim::OneTree(cert.clone()),
            &mut meter()
        )
        .unwrap(),
        MathematicalValue::RootOneTreeLower(rational(7, 2))
    );
    cert.claimed = rational(4, 1);
    reject(
        check_mathematics(
            &m,
            Scope::GlobalOriginal,
            &Claim::OneTree(cert),
            &mut meter(),
        ),
        Rejected::ClaimValueMismatch,
    );
    assert!(
        rational(i128::MIN, 2)
            .equivalent(rational(i128::MIN / 2, 1))
            .unwrap()
    );
}
// V16
#[test]
fn coefficient_scale_and_units_admission() {
    let m = matrix(&[1; 6]);
    for scale in [0, -1] {
        let mut cert = bound(0, 1, &[0; 4], &[(1, 2), (1, 3)], [1, 2], 4);
        cert.scale = scale;
        reject(
            check_mathematics(
                &m,
                Scope::GlobalOriginal,
                &Claim::OneTree(cert),
                &mut meter(),
            ),
            Rejected::Malformed,
        );
    }
    let mut cert = bound(0, 1, &[0; 4], &[(1, 2), (1, 3)], [1, 2], 4);
    cert.claimed.denominator = 0;
    reject(
        check_mathematics(
            &m,
            Scope::GlobalOriginal,
            &Claim::OneTree(cert),
            &mut meter(),
        ),
        Rejected::Malformed,
    );
    // Negative multipliers reject even with otherwise valid mathematical fields.
    let inequality = AtomCertificate {
        cuts: vec![
            Cut {
                members: vec![0],
                coefficient: 1,
            },
            Cut {
                members: vec![1],
                coefficient: 1,
            },
            Cut {
                members: vec![2],
                coefficient: 1,
            },
        ],
        atom_members: vec![vec![0], vec![1], vec![2], vec![3]],
        city_to_atom: vec![0, 1, 2, 3],
        auxiliary_upper: vec![2, 2, 1, 2, 1, 1],
        threshold: 6,
        family: ProofFamily::Enumeration,
    };
    let mut cert = bound(0, 1, &[0; 4], &[(1, 2), (1, 3)], [1, 2], 4);
    cert.contributions.push(Contribution {
        inequality: inequality.clone(),
        multiplier: -1,
    });
    reject(
        check_mathematics(
            &m,
            Scope::GlobalOriginal,
            &Claim::OneTree(cert.clone()),
            &mut meter(),
        ),
        Rejected::Malformed,
    );
    cert.contributions[0].multiplier = 0;
    assert_eq!(
        check_mathematics(
            &m,
            Scope::GlobalOriginal,
            &Claim::OneTree(cert),
            &mut meter()
        )
        .unwrap(),
        MathematicalValue::RootOneTreeLower(rational(4, 1))
    );
    let mut alpha = inequality;
    alpha.cuts[0].coefficient = -1;
    reject(
        check_mathematics(
            &m,
            Scope::GlobalOriginal,
            &Claim::Atom(alpha.clone()),
            &mut meter(),
        ),
        Rejected::LiftPremise,
    );
    alpha.cuts[0].coefficient = 0;
    alpha.auxiliary_upper = vec![1, 1, 0, 2, 1, 1];
    alpha.threshold = 4;
    assert_eq!(
        check_mathematics(&m, Scope::GlobalOriginal, &Claim::Atom(alpha), &mut meter()).unwrap(),
        MathematicalValue::AtomInequality(4)
    );
}
