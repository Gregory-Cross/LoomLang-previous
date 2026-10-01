//! Isolated coordinate-index operands; edited topologies are never admitted.
use super::*;
use crate::compiler::effect_resolution::effect_endpoint::propagation as source_propagation;
use crate::compiler::effect_resolution::{OperationalSccEquationSetId, ResolvedOperationalExprId};
use crate::compiler::effect_scc::OperationalSccId;
use cranelift_entity::EntityRef;

fn path_anchor(kind: usize, ordinal: u32, path: &[u8]) -> PropagatedLocalAnchor {
    let expression = ResolvedOperationalExprId::new(7);
    let access_path = path.to_vec().into_boxed_slice();
    match kind {
        0 => PropagatedLocalAnchor::Expression {
            expression,
            access_path,
        },
        1 => PropagatedLocalAnchor::SequenceChild {
            expression,
            access_path,
            ordinal,
        },
        2 => PropagatedLocalAnchor::ChoiceRegion {
            expression,
            access_path,
        },
        3 => PropagatedLocalAnchor::ChoiceArm {
            expression,
            access_path,
            ordinal,
        },
        4 => PropagatedLocalAnchor::Invocation {
            expression,
            access_path,
        },
        5 => PropagatedLocalAnchor::RecursiveInvocation {
            expression,
            access_path,
        },
        _ => panic!("six path-bearing variants"),
    }
}

fn isolated_topology(anchors: &[PropagatedLocalAnchor]) -> source_propagation::PropagationTopology {
    let mut topology = ea3e_iterate(false).propagation.topology.clone();
    let template = topology.coordinates[0].clone();
    topology.coordinates = anchors
        .iter()
        .map(|anchor| {
            let mut coordinate = template.clone();
            coordinate.local = anchor.clone();
            coordinate
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    // Other fields deliberately remain unused: only CoordinateIndex consumes
    // these operands. They must not enter source validation or publication.
    topology
}

fn unlimited() -> Ea4bMeter {
    let mut budgets = Ea4bBudgets::default();
    budgets.limits.fill(usize::MAX);
    Ea4bMeter::new(budgets)
}

fn limited(resource: Ea4bResource, amount: usize) -> Ea4bMeter {
    let mut meter = unlimited();
    meter.budgets = meter.budgets.with_limit(resource, amount);
    meter
}

fn spent(meter: &Ea4bMeter, expected: usize) {
    assert_eq!(meter.aggregate(), expected);
    assert_eq!(
        meter
            .usage
            .values
            .get(&Ea4bResource::ReconstructionWork)
            .copied()
            .unwrap_or(0),
        expected
    );
}

#[test]
fn ei65_coordinate_namespaces_paths_and_original_indices_are_preserved() {
    let a = vec![0x5a; 4096];
    let mut b = a.clone();
    *b.last_mut().unwrap() = 0x5b;
    let source = PropagatedLocalAnchor::ControlEquation(ResolvedControlEquationId::new(0));
    let mut anchors = vec![source.clone()];
    for kind in 0..6 {
        // Original indices are 1+4k and 3+4k; neither is the bucket rank.
        anchors.push(path_anchor(kind, 0, &a));
        anchors.push(PropagatedLocalAnchor::Definition(DefId::new(100 + kind)));
        anchors.push(path_anchor(kind, 0, &b));
        anchors.push(if matches!(kind, 1 | 3) {
            path_anchor(kind, 1, &a)
        } else {
            PropagatedLocalAnchor::EndpointOutcomeProjection(DefId::new(100 + kind))
        });
    }
    for kind in 0..6 {
        let mut different_expression = path_anchor(kind, 0, &a);
        match &mut different_expression {
            PropagatedLocalAnchor::Expression { expression, .. }
            | PropagatedLocalAnchor::SequenceChild { expression, .. }
            | PropagatedLocalAnchor::ChoiceRegion { expression, .. }
            | PropagatedLocalAnchor::ChoiceArm { expression, .. }
            | PropagatedLocalAnchor::Invocation { expression, .. }
            | PropagatedLocalAnchor::RecursiveInvocation { expression, .. } => {
                *expression = ResolvedOperationalExprId::new(8);
            }
            _ => unreachable!(),
        }
        anchors.push(different_expression);
    }
    anchors.extend([
        PropagatedLocalAnchor::Definition(DefId::new(0)),
        PropagatedLocalAnchor::CallableScc(OperationalSccId::new(0)),
        PropagatedLocalAnchor::CallableScc(OperationalSccId::new(1)),
        PropagatedLocalAnchor::CallableMember {
            equation_set: OperationalSccEquationSetId::new(0),
            member: 0,
        },
        PropagatedLocalAnchor::CallableMember {
            equation_set: OperationalSccEquationSetId::new(0),
            member: 1,
        },
        PropagatedLocalAnchor::CallableMember {
            equation_set: OperationalSccEquationSetId::new(1),
            member: 0,
        },
        PropagatedLocalAnchor::ControlEquation(ResolvedControlEquationId::new(1)),
        PropagatedLocalAnchor::ControlOutcome {
            equation: ResolvedControlEquationId::new(0),
            outcome: StableControlOutcomeKind::IterateStep,
        },
        PropagatedLocalAnchor::ControlOutcome {
            equation: ResolvedControlEquationId::new(0),
            outcome: StableControlOutcomeKind::IterateLeftExit,
        },
        PropagatedLocalAnchor::ControlOutcome {
            equation: ResolvedControlEquationId::new(1),
            outcome: StableControlOutcomeKind::IterateStep,
        },
        PropagatedLocalAnchor::EndpointOutcomeProjection(DefId::new(0)),
    ]);
    let topology = isolated_topology(&anchors);
    let mut build_meter = unlimited();
    let index = failure_closure::CoordinateIndex::build(&topology, &mut |n| {
        build_meter.charge(Ea4bResource::ReconstructionWork, n)
    })
    .unwrap();
    for (original, anchor) in anchors.iter().enumerate() {
        let independently_owned = anchor.clone();
        assert_eq!(
            index
                .get(&independently_owned, &mut |n| build_meter
                    .charge(Ea4bResource::ReconstructionWork, n))
                .unwrap(),
            original
        );
    }
    let mut edges = vec![(900, 901)];
    for kind in 0..6 {
        control_failure::push_edge(
            &index,
            &mut edges,
            source.clone(),
            path_anchor(kind, 0, &b),
            &mut build_meter,
        )
        .unwrap();
        assert_eq!(edges.last(), Some(&(0, 3 + 4 * kind)));
        for absent in [&a[..a.len() - 1], &[0x5a][..]] {
            assert!(matches!(
                index.get(&path_anchor(kind, 0, absent), &mut |n| build_meter
                    .charge(Ea4bResource::ReconstructionWork, n)),
                Err(failure_closure::Error::Source(
                    EndpointPropagationError::IncompleteCoordinateInventory
                ))
            ));
        }
    }
    assert_eq!(
        edges,
        [
            (900, 901),
            (0, 3),
            (0, 7),
            (0, 11),
            (0, 15),
            (0, 19),
            (0, 23)
        ]
    );
}

#[test]
fn ei65_coordinate_nonadjacent_full_duplicates_are_rejected_after_metered_comparison() {
    let a = vec![0x35; 4096];
    let mut b = a.clone();
    *b.last_mut().unwrap() ^= 1;
    let comparison = a.len() + b.len() + 1;
    for kind in 0..6 {
        let topology = isolated_topology(&[
            path_anchor(kind, 0, &a),
            PropagatedLocalAnchor::Definition(DefId::new(9)),
            path_anchor(kind, 0, &b),
            path_anchor(kind, 0, &a),
        ]);
        // First two rows: 3 each. Third: visit+lookup+candidate+compare+retain.
        // Duplicate fourth row: visit+lookup+candidate+compare, no retain.
        let before_duplicate_compare = 3 + 3 + (4 + comparison) + 3;
        let required = before_duplicate_compare + comparison;
        for resource in [
            Ea4bResource::ReconstructionWork,
            Ea4bResource::AggregateWork,
        ] {
            let mut exact = limited(resource, required);
            assert!(matches!(
                failure_closure::CoordinateIndex::build(&topology, &mut |n| exact
                    .charge(Ea4bResource::ReconstructionWork, n)),
                Err(failure_closure::Error::Source(
                    EndpointPropagationError::DuplicateCoordinate
                ))
            ));
            spent(&exact, required);
            let mut short = limited(resource, required - 1);
            assert!(
                matches!(failure_closure::CoordinateIndex::build(&topology, &mut |n| short.charge(Ea4bResource::ReconstructionWork, n)),
                Err(failure_closure::Error::Work(Ea4bError::BudgetExceeded { resource: actual, .. })) if actual == resource)
            );
            spent(&short, before_duplicate_compare);
        }
    }
}

#[test]
fn ei65_coordinate_build_exact_and_short_bound_comparison_and_retention_separately() {
    let a = vec![0x41; 4096];
    let mut near_tail = a.clone();
    *near_tail.last_mut().unwrap() = 0x42;
    for b in [near_tail, a[..a.len() - 1].to_vec()] {
        // Unequal lengths still authorize both complete operands and equality.
        let comparison = a.len() + b.len() + 1;
        for kind in 0..6 {
            let topology = isolated_topology(&[
                PropagatedLocalAnchor::ControlEquation(ResolvedControlEquationId::new(0)),
                path_anchor(kind, 0, &a),
                PropagatedLocalAnchor::Definition(DefId::new(9)),
                path_anchor(kind, 0, &b),
            ]);
            // Three distinct empty buckets cost 3 each; fourth visits one prior.
            let before_comparison = 3 + 3 + 3 + 1 + 1 + 1;
            let before_retention = before_comparison + comparison;
            let required = before_retention + 1;
            for resource in [
                Ea4bResource::ReconstructionWork,
                Ea4bResource::AggregateWork,
            ] {
                let mut exact = limited(resource, required);
                let index = failure_closure::CoordinateIndex::build(&topology, &mut |n| {
                    exact.charge(Ea4bResource::ReconstructionWork, n)
                })
                .unwrap();
                spent(&exact, required);
                assert_eq!(
                    index
                        .get(&path_anchor(kind, 0, &b), &mut |_| Ok::<(), Ea4bError>(()))
                        .unwrap(),
                    3
                );
                for (limit, retained_spend) in [
                    (before_retention - 1, before_comparison),
                    (required - 1, before_retention),
                ] {
                    let mut denied = limited(resource, limit);
                    assert!(
                        matches!(failure_closure::CoordinateIndex::build(&topology, &mut |n| denied.charge(Ea4bResource::ReconstructionWork, n)),
                        Err(failure_closure::Error::Work(Ea4bError::BudgetExceeded { resource: actual, .. })) if actual == resource)
                    );
                    spent(&denied, retained_spend);
                }
            }
        }
    }
}

#[test]
fn ei65_coordinate_edge_refusals_preserve_prior_debits_and_exact_output() {
    let a = vec![0x31; 4096];
    let mut b = a.clone();
    *b.last_mut().unwrap() = 0x32;
    let comparison = a.len() + b.len() + 1;
    let source = PropagatedLocalAnchor::ControlEquation(ResolvedControlEquationId::new(0));
    for kind in 0..6 {
        let topology = isolated_topology(&[
            source.clone(),
            path_anchor(kind, 0, &a),
            PropagatedLocalAnchor::Definition(DefId::new(9)),
            path_anchor(kind, 0, &b),
        ]);
        let mut build = unlimited();
        let index = failure_closure::CoordinateIndex::build(&topology, &mut |n| {
            build.charge(Ea4bResource::ReconstructionWork, n)
        })
        .unwrap();
        for resource in [
            Ea4bResource::ReconstructionWork,
            Ea4bResource::AggregateWork,
        ] {
            for (query, candidates, original) in [(&a, 1, 1), (&b, 2, 3)] {
                // Scalar source lookup=2; target bucket=1; candidate visits and
                // complete comparisons; final retained edge=1. No build total.
                let required = 2 + 1 + candidates * (1 + comparison) + 1;
                let mut exact = limited(resource, required);
                let mut edges = vec![(900, 901)];
                control_failure::push_edge(
                    &index,
                    &mut edges,
                    source.clone(),
                    path_anchor(kind, 0, query),
                    &mut exact,
                )
                .unwrap();
                assert_eq!(edges, [(900, 901), (0, original)]);
                spent(&exact, required);
                let before_last_compare = 2 + 1 + (candidates - 1) * (1 + comparison) + 1;
                for (limit, prior) in [
                    (before_last_compare + comparison - 1, before_last_compare),
                    (required - 1, required - 1),
                ] {
                    let mut denied = limited(resource, limit);
                    let mut edges = vec![(900, 901)];
                    assert!(
                        matches!(control_failure::push_edge(&index, &mut edges, source.clone(), path_anchor(kind, 0, query), &mut denied),
                        Err(Ea4bError::BudgetExceeded { resource: actual, .. }) if actual == resource)
                    );
                    assert_eq!(edges, [(900, 901)]);
                    spent(&denied, prior);
                }
            }
            let absent = &a[..a.len() - 1];
            let unequal_comparison = a.len() + absent.len() + 1;
            let searched = 2 + 1 + 2 * (1 + unequal_comparison);
            let mut exact_missing = limited(resource, searched);
            let mut edges = vec![(900, 901)];
            assert!(matches!(
                control_failure::push_edge(
                    &index,
                    &mut edges,
                    source.clone(),
                    path_anchor(kind, 0, absent),
                    &mut exact_missing
                ),
                Err(Ea4bError::MayFailureIndexMismatch)
            ));
            assert_eq!(edges, [(900, 901)]);
            spent(&exact_missing, searched);
        }
    }
}

#[test]
fn ei65_coordinate_checked_overflow_retains_only_preceding_successful_debits() {
    assert_eq!(
        failure_closure::CoordinateIndex::comparison_work(usize::MAX - 1, 0),
        Some(usize::MAX)
    );
    assert_eq!(
        failure_closure::CoordinateIndex::comparison_work(usize::MAX, 0),
        None
    );
    assert_eq!(
        failure_closure::CoordinateIndex::comparison_work(usize::MAX - 1, 1),
        None
    );
    assert!(matches!(
        failure_error(failure_closure::Error::ArithmeticOverflow),
        Ea4bError::BudgetArithmeticOverflow(Ea4bResource::ReconstructionWork)
    ));
    let source = PropagatedLocalAnchor::ControlEquation(ResolvedControlEquationId::new(0));
    let path = vec![0x71; 4096];
    let topology = isolated_topology(&[source.clone(), path_anchor(0, 0, &path)]);
    let mut build = unlimited();
    let index = failure_closure::CoordinateIndex::build(&topology, &mut |n| {
        build.charge(Ea4bResource::ReconstructionWork, n)
    })
    .unwrap();
    for resource in [
        Ea4bResource::ReconstructionWork,
        Ea4bResource::AggregateWork,
    ] {
        let other = if resource == Ea4bResource::ReconstructionWork {
            Ea4bResource::AggregateWork
        } else {
            Ea4bResource::ReconstructionWork
        };
        let mut meter = unlimited();
        meter.usage.values.insert(resource, usize::MAX - 4);
        if resource == Ea4bResource::ReconstructionWork {
            // A resource's historical spend is also part of aggregate spend.
            meter
                .usage
                .values
                .insert(Ea4bResource::AggregateWork, usize::MAX - 4);
        }
        let mut edges = vec![(900, 901)];
        // Source bucket+candidate and target bucket+candidate succeed. The
        // complete-path debit then overflows, atomically preserving both sums.
        assert!(
            matches!(control_failure::push_edge(&index, &mut edges, source.clone(), path_anchor(0, 0, &path), &mut meter),
            Err(Ea4bError::BudgetArithmeticOverflow(actual)) if actual == resource)
        );
        assert_eq!(meter.usage.values[&resource], usize::MAX);
        assert_eq!(
            meter.usage.values[&other],
            if resource == Ea4bResource::ReconstructionWork {
                usize::MAX
            } else {
                4
            }
        );
        assert_eq!(edges, [(900, 901)]);
        let single = isolated_topology(&[source.clone()]);
        let mut meter = unlimited();
        meter.usage.values.insert(resource, usize::MAX - 2);
        if resource == Ea4bResource::ReconstructionWork {
            meter
                .usage
                .values
                .insert(Ea4bResource::AggregateWork, usize::MAX - 2);
        }
        // Coordinate visit and bucket lookup succeed; entry retention refuses.
        assert!(
            matches!(failure_closure::CoordinateIndex::build(&single, &mut |n| meter.charge(Ea4bResource::ReconstructionWork, n)),
            Err(failure_closure::Error::Work(Ea4bError::BudgetArithmeticOverflow(actual))) if actual == resource)
        );
        assert_eq!(meter.usage.values[&resource], usize::MAX);
        assert_eq!(
            meter.usage.values[&other],
            if resource == Ea4bResource::ReconstructionWork {
                usize::MAX
            } else {
                2
            }
        );
    }
}
