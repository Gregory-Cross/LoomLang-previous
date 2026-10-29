//! PROPOSED: Own new exact selections; native status is recorded separately.
use super::*;
use crate::loomlab::experiment::readiness::build_policy_induction_readiness_report;
use crate::loomlab::tsp::{DeterministicTspInstance, TspCorpusConfig, TspInstanceFamily};

fn fixture(n: u16, upper: Vec<u64>) -> SymmetricDistanceMatrix {
    DeterministicTspInstance::from_upper_triangle(n, upper).matrix
}

#[test]
fn l0041_all_six_v1_work_rows_preserved_without_short_circuit() {
    let report =
        build_policy_induction_readiness_report(&TspCorpusConfig::research_baseline()).unwrap();
    assert_eq!(
        report.discovery_corpus.corpus_hash.0.0,
        [
            8724215654848597912,
            833637634367794085,
            4908644898710558522,
            1215132504986765710
        ]
    );
    let expected = [
        (TspDecisionOperator::NearestNeighbor, 2900),
        (TspDecisionOperator::CheapestInsertion, 15190),
        (TspDecisionOperator::FarthestInsertion, 12000),
        (TspDecisionOperator::NearestNeighborThenTwoOpt, 6274),
        (TspDecisionOperator::CheapestInsertionThenTwoOpt, 17587),
        (TspDecisionOperator::FarthestInsertionThenTwoOpt, 14303),
    ];
    let rows = expected
        .into_iter()
        .map(|(operator, work)| {
            let actual = report
                .heuristic_profiles
                .iter()
                .find(|p| p.operator == operator)
                .unwrap()
                .deterministic_work
                .0;
            (operator.name(), work, actual)
        })
        .collect::<Vec<_>>();
    println!(
        "SOURCE all six v1 work rows: {}",
        serde_json::to_string(&rows).unwrap()
    );
    assert_eq!(rows.len(), 6);
    assert!(
        rows.iter().all(|(_, expected, actual)| expected == actual),
        "all rows collected before checking: {rows:?}"
    );
    assert_eq!(report.decision_vocabulary_audit.descriptors.len(), 12);
    assert!(
        report
            .instance_audits
            .iter()
            .all(|a| a.decisions.len() == 12)
    );
}

#[test]
fn l0041_versioned_public_c06_preserves_v1_and_repairs_v2() {
    let input = fixture(5, vec![5, 6, 5, 5, 10, 9, 8, 6, 8, 5]);
    let v1 = run_heuristic(&input, TspDecisionOperator::CheapestInsertion).unwrap();
    let v2 = run_heuristic(&input, TspDecisionOperator::GlobalCheapestInsertionV2).unwrap();
    assert_eq!(v1.tour.as_ref(), [0, 4, 3, 2, 1]);
    assert_eq!(v1.cost, 31);
    assert_eq!(v1.deterministic_work, 19);
    assert_eq!(v2.tour.as_ref(), [0, 2, 3, 4, 1]);
    assert_eq!(v2.cost, 30);
    assert_eq!(v2.deterministic_work, 29);
    assert!(matches!(
        v1.construction_trace,
        DecisionConstructionTrace::InsertionStartZero { farthest: false }
    ));
    assert!(matches!(
        v2.construction_trace,
        DecisionConstructionTrace::GlobalCheapestInsertionV2StartZero
    ));
    assert_ne!(v1.operator.stable_identity(), v2.operator.stable_identity());
    let refined = run_heuristic(
        &input,
        TspDecisionOperator::GlobalCheapestInsertionV2ThenTwoOpt,
    )
    .unwrap();
    assert!(refined.cost <= v2.cost);
    let trace = refined.two_opt_trace.as_ref().unwrap();
    assert_eq!(
        refined.deterministic_work,
        v2.deterministic_work + trace.candidate_swaps_examined
    );
    assert_eq!(trace.initial_cost, v2.cost);
    assert_eq!(trace.final_cost, refined.cost);
    assert_ne!(
        refined.operator.stable_identity(),
        TspDecisionOperator::CheapestInsertionThenTwoOpt.stable_identity()
    );
    println!(
        "SOURCE C06: frozen v1 cost31/work19; corrected V2 cost30/work29; separate traces and identities PASS"
    );
}

#[test]
fn l0041_frozen_vocabulary_and_explicit_v2_descriptors() {
    let names = [
        "nearest_neighbor_start_zero",
        "cheapest_insertion_start_zero_nearest_seed",
        "farthest_insertion_start_zero_nearest_seed",
        "nearest_neighbor_start_zero_then_two_opt",
        "cheapest_insertion_start_zero_nearest_seed_then_two_opt",
        "farthest_insertion_start_zero_nearest_seed_then_two_opt",
        "multi_start_nearest_neighbor",
        "mst_preorder_double_tree",
        "multi_fragment_shortest_link",
        "multi_start_nearest_neighbor_then_two_opt",
        "mst_preorder_double_tree_then_two_opt",
        "multi_fragment_shortest_link_then_two_opt",
    ];
    assert_eq!(TspDecisionOperator::ALL, TspDecisionOperator::V1);
    assert_eq!(&TspDecisionOperator::ALL_V2[..12], &TspDecisionOperator::V1);
    for (operator, name) in TspDecisionOperator::V1.into_iter().zip(names) {
        assert_eq!(operator.name(), name);
        assert_eq!(
            operator.stable_identity(),
            StableDecisionOperatorFingerprint(semantic_identity("loom.lab.tsp.decision", name))
        );
    }
    let identities = TspDecisionOperator::ALL_V2
        .into_iter()
        .map(|o| o.stable_identity())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(identities.len(), 14);
    let knowledge = CuratedTspKnowledgeSource::new(false);
    let old = decision_operator_descriptors(&knowledge);
    let versioned = decision_operator_descriptors_v2(&knowledge);
    assert_eq!((old.len(), versioned.len()), (12, 14));
    assert_eq!(
        serde_json::to_vec(&old).unwrap(),
        serde_json::to_vec(&versioned[..12]).unwrap()
    );
    assert_ne!(
        decision_vocabulary_hash(&old),
        decision_vocabulary_hash(&versioned)
    );
    for row in &versioned[12..] {
        assert_eq!(row.required_representations.len(), 1);
        assert!(!row.semantic_contract.requires_metric);
        assert_eq!(
            row.semantic_contract.refinement_contract.is_some(),
            row.operator.uses_two_opt()
        );
        assert_eq!(row.acquisition_plan.standalone_representation_work.0, 0);
    }
}

fn reference_global(matrix: &SymmetricDistanceMatrix) -> Vec<u16> {
    let n = usize::from(matrix.city_count);
    let first = (1..n)
        .min_by_key(|j| (matrix_distance(matrix, 0, *j), *j))
        .unwrap();
    let mut cycle = vec![0, first as u16];
    while cycle.len() < n {
        let mut choices = Vec::new();
        for city in 0..n {
            if cycle.contains(&(city as u16)) {
                continue;
            }
            for position in 0..cycle.len() {
                let left = usize::from(cycle[position]);
                let right = usize::from(cycle[(position + 1) % cycle.len()]);
                let delta = i128::from(matrix_distance(matrix, left, city))
                    + i128::from(matrix_distance(matrix, city, right))
                    - i128::from(matrix_distance(matrix, left, right));
                assert!(delta >= 0);
                choices.push((delta, city, position + 1));
            }
        }
        let (_, city, position) = choices.into_iter().min().unwrap();
        cycle.insert(position, city as u16);
    }
    cycle
}

#[test]
fn l0041_v2_global_reference_and_closed_work_formula() {
    let mut cases = 0;
    for family in TspInstanceFamily::ALL {
        for n in [6, 7, 8, 9, 10] {
            for seed in [0, 7, u64::MAX] {
                let input = DeterministicTspInstance::for_family(family, seed, n).matrix;
                let expected = reference_global(&input);
                let actual =
                    run_heuristic(&input, TspDecisionOperator::GlobalCheapestInsertionV2).unwrap();
                assert_eq!(actual.tour.as_ref(), expected);
                assert_eq!(actual.cost, tour_cost(&input, &expected).unwrap());
                let work = (n - 1) + (2..n).map(|k| k * (n - k + 1)).sum::<usize>();
                assert_eq!(actual.deterministic_work, work as u64);
                validate_tour(&input, &actual.tour).unwrap();
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 75);
    let aggregate = 20
        * (6..=10)
            .map(|n| (n - 1) + (2..n).map(|k| k * (n - k + 1)).sum::<usize>())
            .sum::<usize>();
    assert_eq!(aggregate, 12000);
    println!(
        "SOURCE:75 independent global-tuple fixtures; discovery size-only corrected work12000 PASS"
    );
}

#[test]
fn l0041_v2_boundaries_ties_and_explicit_overflow() {
    let two = fixture(2, vec![7]);
    let a = run_heuristic(&two, TspDecisionOperator::GlobalCheapestInsertionV2).unwrap();
    assert_eq!(a.tour.as_ref(), [0, 1]);
    assert_eq!((a.cost, a.deterministic_work), (14, 1));
    let tied = fixture(4, vec![1; 6]);
    let a = run_heuristic(&tied, TspDecisionOperator::GlobalCheapestInsertionV2).unwrap();
    assert_eq!(a.tour.as_ref(), [0, 3, 2, 1]);
    assert_eq!(
        run_heuristic(&tied, TspDecisionOperator::GlobalCheapestInsertionV2).unwrap(),
        a
    );
    assert_eq!(
        run_heuristic(
            &fixture(3, vec![u64::MAX; 3]),
            TspDecisionOperator::GlobalCheapestInsertionV2
        ),
        Err(ExactTspError::CostOverflow)
    );
    assert_eq!(
        run_heuristic(
            &fixture(1, vec![]),
            TspDecisionOperator::GlobalCheapestInsertionV2
        ),
        Err(ExactTspError::UnsupportedSize(1))
    );
}
