use loom_external_tsp_checker::{check_mathematics, meter::Meter, model::*};
fn meter() -> Meter {
    Meter::new(10_000_000, 100_000)
}
fn original(n: usize, costs: &[i128]) -> Matrix {
    Matrix::new((0..n as u64).collect(), costs.to_vec(), &mut meter()).unwrap()
}
fn singleton_atoms(n: usize) -> Vec<Vec<usize>> {
    (0..n).map(|v| vec![v]).collect()
}
fn e5() -> AtomCertificate {
    AtomCertificate {
        cuts: vec![
            Cut {
                members: vec![0],
                coefficient: 2,
            },
            Cut {
                members: vec![0, 1],
                coefficient: 3,
            },
            Cut {
                members: vec![0, 1, 2],
                coefficient: 1,
            },
        ],
        atom_members: singleton_atoms(4),
        city_to_atom: vec![0, 1, 2, 3],
        auxiliary_upper: vec![2, 5, 6, 3, 4, 1],
        threshold: 12,
        family: ProofFamily::Enumeration,
    }
}
fn e6() -> AtomCertificate {
    AtomCertificate {
        cuts: vec![
            Cut {
                members: vec![0, 1, 2],
                coefficient: 1,
            },
            Cut {
                members: vec![0, 3],
                coefficient: 1,
            },
            Cut {
                members: vec![1, 4],
                coefficient: 1,
            },
            Cut {
                members: vec![2, 5],
                coefficient: 1,
            },
        ],
        atom_members: singleton_atoms(6),
        city_to_atom: vec![0, 1, 2, 3, 4, 5],
        auxiliary_upper: vec![2, 2, 1, 3, 3, 2, 3, 1, 3, 3, 3, 1, 2, 2, 2],
        threshold: 10,
        family: ProofFamily::Enumeration,
    }
}
fn check(n: usize, costs: &[i128], certificate: AtomCertificate) -> Check<MathematicalValue> {
    check_mathematics(
        &original(n, costs),
        Scope::GlobalOriginal,
        &Claim::Atom(certificate),
        &mut meter(),
    )
}
fn lift_reject(cert: AtomCertificate) {
    assert_eq!(
        check(4, &[1; 6], cert).unwrap_err().disposition,
        Disposition::Rejected(Rejected::LiftPremise)
    );
}
// V12
#[test]
fn complete_atom_thresholds() {
    assert_eq!(
        check(4, &[1; 6], e5()).unwrap(),
        MathematicalValue::AtomInequality(12)
    );
    let a = e6();
    let m = original(6, &a.auxiliary_upper);
    assert_eq!(
        check_mathematics(
            &m,
            Scope::GlobalOriginal,
            &Claim::Atom(a.clone()),
            &mut meter()
        )
        .unwrap(),
        MathematicalValue::AtomInequality(10)
    );
    // Witnesses frozen from the independent enumeration, not Q's MST logic.
    let trees = vec![
        vec![(1, 2), (1, 4), (2, 5), (3, 4)],
        vec![(0, 2), (0, 3), (2, 5), (3, 4)],
        vec![(0, 1), (0, 3), (1, 4), (3, 5)],
        vec![(0, 1), (0, 2), (1, 4), (2, 5)],
        vec![(0, 1), (0, 2), (0, 3), (2, 5)],
        vec![(0, 1), (0, 2), (0, 3), (1, 4)],
    ];
    let pairs = [[1, 3], [0, 4], [0, 5], [0, 4], [1, 3], [2, 3]];
    for root in 0..6 {
        for multiplier in [0, 1] {
            let claimed = Rational::new(if multiplier == 0 { 9 } else { 10 }, 1).unwrap();
            let cert = OneTreeCertificate {
                root,
                scale: 1,
                potentials: vec![0; 6],
                contributions: vec![Contribution {
                    inequality: a.clone(),
                    multiplier,
                }],
                nonroot_edges: trees[root].clone(),
                root_neighbors: pairs[root],
                claimed,
                upper_tour: None,
            };
            assert_eq!(
                check_mathematics(
                    &m,
                    Scope::GlobalOriginal,
                    &Claim::OneTree(cert),
                    &mut meter()
                )
                .unwrap(),
                MathematicalValue::RootOneTreeLower(claimed)
            );
        }
    }
    // Fixture bytes are the sealed own oracle, with no producer dependency.
    assert!(
        include_str!("fixtures/tiny_expectations.json")
            .contains("Independent tiny mathematical expectation derivation")
    );
}
// V13
#[test]
fn duplicate_and_complement_multiplicity() {
    for members in [vec![0], vec![1, 2, 3]] {
        let mut cert = e5();
        cert.cuts.push(Cut {
            members,
            coefficient: 1,
        });
        cert.auxiliary_upper = vec![3, 6, 7, 3, 4, 1];
        cert.threshold = 14;
        assert_eq!(
            check(4, &[1; 6], cert.clone()).unwrap(),
            MathematicalValue::AtomInequality(14)
        );
        cert.cuts.pop();
        lift_reject(cert);
    }
}
// V14-P
#[test]
fn well_formed_unsupported_profile() {
    let one = AtomCertificate {
        cuts: vec![],
        atom_members: vec![vec![0, 1, 2, 3]],
        city_to_atom: vec![0; 4],
        auxiliary_upper: vec![],
        threshold: 0,
        family: ProofFamily::Enumeration,
    };
    let two = AtomCertificate {
        cuts: vec![Cut {
            members: vec![0],
            coefficient: 1,
        }],
        atom_members: vec![vec![0], vec![1, 2, 3]],
        city_to_atom: vec![0, 1, 1, 1],
        auxiliary_upper: vec![1],
        threshold: 0,
        family: ProofFamily::Enumeration,
    };
    for cert in [one, two] {
        assert_eq!(
            check(4, &[1; 6], cert).unwrap_err().disposition,
            Disposition::Inconclusive(Inconclusive::UnsupportedProfile)
        );
    }
    let nine = AtomCertificate {
        cuts: (0..8)
            .map(|v| Cut {
                members: vec![v],
                coefficient: 1,
            })
            .collect(),
        atom_members: singleton_atoms(9),
        city_to_atom: (0..9).collect(),
        auxiliary_upper: (0..9)
            .flat_map(|u| (u + 1..9).map(move |v| if u < 8 && v < 8 { 2 } else { 1 }))
            .collect(),
        threshold: 0,
        family: ProofFamily::Enumeration,
    };
    assert_eq!(
        check(9, &[1; 36], nine).unwrap_err().disposition,
        Disposition::Inconclusive(Inconclusive::UnsupportedProfile)
    );
    let mut cert = e5();
    cert.family = ProofFamily::Unimplemented;
    assert_eq!(
        check(4, &[1; 6], cert).unwrap_err().disposition,
        Disposition::Inconclusive(Inconclusive::UnsupportedProfile)
    );
}
// V15
#[test]
fn false_threshold_counterexample() {
    let mut five = e5();
    five.threshold = 13;
    let mut six = e6();
    six.threshold = 11;
    for (n, costs, cert, expected_cost) in [
        (4, vec![1; 6], five, 12),
        (6, six.auxiliary_upper.clone(), six, 10),
    ] {
        let failure = check(n, &costs, cert).unwrap_err();
        assert_eq!(
            failure.disposition,
            Disposition::Rejected(Rejected::AtomThresholdFalse)
        );
        match failure.witness {
            Witness::AtomCycle {
                order,
                length,
                cost,
                threshold,
            } => {
                assert_eq!(cost, expected_cost);
                assert!(cost < threshold);
                assert_eq!(length, n + 1);
                assert_eq!(order[0], order[length - 1]);
            }
            _ => panic!("missing checked counterexample"),
        }
    }
}
// V17
#[test]
fn hamiltonian_only_premise_does_not_lift() {
    let cert = AtomCertificate {
        cuts: vec![
            Cut {
                members: vec![0],
                coefficient: 1,
            },
            Cut {
                members: vec![3],
                coefficient: 1,
            },
        ],
        atom_members: vec![vec![0], vec![1, 2], vec![3]],
        city_to_atom: vec![0, 1, 1, 2],
        auxiliary_upper: vec![1, 10, 1],
        threshold: 12,
        family: ProofFamily::Enumeration,
    };
    let m = original(4, &[1, 1, 10, 0, 1, 1]);
    assert_eq!(
        check_mathematics(&m, Scope::GlobalOriginal, &Claim::Atom(cert), &mut meter())
            .unwrap_err()
            .disposition,
        Disposition::Rejected(Rejected::LiftPremise)
    );
    let tour = TourCertificate {
        closed_order: vec![0, 1, 3, 2, 0],
        claimed: Rational::new(4, 1).unwrap(),
    };
    assert_eq!(
        check_mathematics(&m, Scope::GlobalOriginal, &Claim::Tour(tour), &mut meter()).unwrap(),
        MathematicalValue::TourUpper(Rational::new(4, 1).unwrap())
    );
}
// V18
#[test]
fn complete_population_and_zero_signature() {
    let mut missing = e5();
    missing.atom_members[3].clear();
    lift_reject(missing);
    let mut duplicate = e5();
    duplicate.atom_members[2] = vec![1];
    lift_reject(duplicate);
    let mut changed_map = e5();
    changed_map.city_to_atom[3] = 0;
    lift_reject(changed_map);
    let mut omitted = e5();
    omitted.atom_members.pop();
    lift_reject(omitted);
    let mut negative = e5();
    negative.cuts[0].coefficient = -1;
    lift_reject(negative);
    let mut duplicate_member = e5();
    duplicate_member.cuts[0].members = vec![0, 0];
    lift_reject(duplicate_member);
    // Set order is not a silently chosen encoding convention.
    let mut order = e5();
    order.cuts[2].members = vec![2, 0, 1];
    assert_eq!(
        check(4, &[1; 6], order).unwrap(),
        MathematicalValue::AtomInequality(12)
    );
}
// V19
#[test]
fn original_nonmetric_is_admitted() {
    assert_eq!(
        check(4, &[1, 2, 3, 1, 1, 9], e5()).unwrap(),
        MathematicalValue::AtomInequality(12)
    );
}
