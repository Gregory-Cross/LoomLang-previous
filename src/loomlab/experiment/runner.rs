use crate::loomlab::experiment::{DecisionExperiment, DecisionOutcome};
use crate::loomlab::fingerprint::{StableExperimentHash, StableRepresentationGraphHash};
use crate::loomlab::ids::{
    DecisionOperatorId, DecisionStateId, MetricSnapshotId, ProblemInstanceId,
};
use crate::loomlab::metrics::{AcquisitionCost, ExactRatio, MetricBundle, WorkUnits};
use crate::loomlab::representation::SymmetricDistanceMatrix;
use crate::loomlab::tsp::{ExactTspError, TspDecisionOperator, run_heuristic};
use cranelift_entity::EntityRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExperimentSummary {
    pub experiment_hash: StableExperimentHash,
    pub best_fixed_heuristic: TspDecisionOperator,
    pub outcomes: Box<[DecisionOutcome]>,
}

/// Implements `impl:LAB-DECISION-EXPERIMENT`.
pub fn run_paired_experiment(
    instance_ordinal: usize,
    graph_hash: StableRepresentationGraphHash,
    matrix: &SymmetricDistanceMatrix,
    metrics: &MetricBundle,
    optimum: u64,
    acquisition: AcquisitionCost,
    elapsed_nanos: Option<u128>,
) -> Result<(DecisionExperiment, ExperimentSummary), ExactTspError> {
    let input_hash = matrix.content_hash;
    let mut outcomes = Vec::new();
    for operator in TspDecisionOperator::LEGACY {
        let heuristic = run_heuristic(matrix, operator)?;
        outcomes.push(DecisionOutcome {
            operator,
            tour: heuristic.tour,
            tour_cost: heuristic.cost,
            optimality_gap: ExactRatio::new(heuristic.cost, optimum)
                .ok_or(ExactTspError::CostOverflow)?,
            representation_work: acquisition.representation_work,
            metric_work: acquisition.metric_work,
            decision_work: WorkUnits(heuristic.deterministic_work),
            allocations: heuristic.allocations,
            peak_bytes: heuristic.peak_bytes,
            elapsed_nanos,
        });
        debug_assert_eq!(matrix.content_hash, input_hash);
    }
    let selected_index = outcomes
        .iter()
        .enumerate()
        .min_by_key(|(_, outcome)| outcome.quality_first_key())
        .map(|(index, _)| index)
        .expect("decision alternatives");
    let alternatives = (0..TspDecisionOperator::LEGACY.len())
        .map(DecisionOperatorId::new)
        .collect::<Vec<_>>();
    let selected = alternatives[selected_index];
    let experiment_hash = fingerprint_experiment(
        graph_hash,
        metrics,
        &outcomes,
        acquisition,
        TspDecisionOperator::LEGACY[selected_index],
    );
    let experiment = DecisionExperiment {
        instance: ProblemInstanceId::new(instance_ordinal),
        representation_graph_hash: graph_hash,
        decision_state: DecisionStateId::new(0),
        metric_snapshot: MetricSnapshotId::new(0),
        alternatives: alternatives.into_boxed_slice(),
        selected,
        outcomes: outcomes.clone().into_boxed_slice(),
        acquisition_cost: acquisition,
        experiment_hash,
        elapsed_nanos,
    };
    let summary = ExperimentSummary {
        experiment_hash,
        best_fixed_heuristic: TspDecisionOperator::LEGACY[selected_index],
        outcomes: outcomes.into_boxed_slice(),
    };
    Ok((experiment, summary))
}

fn fingerprint_experiment(
    graph_hash: StableRepresentationGraphHash,
    metrics: &MetricBundle,
    outcomes: &[DecisionOutcome],
    acquisition: AcquisitionCost,
    selected: TspDecisionOperator,
) -> StableExperimentHash {
    let mut writer = crate::loomlab::fingerprint::writer("loom.lab.decision-experiment");
    graph_hash.0.write_canonical(&mut writer);
    metrics.stable_hash.0.write_canonical(&mut writer);
    writer.write_u64(acquisition.representation_work.0);
    writer.write_u64(acquisition.metric_work.0);
    writer.write_str(selected.name());
    for outcome in outcomes {
        writer.write_str(outcome.operator.name());
        writer.write_u64(outcome.tour_cost);
        writer.write_u64(outcome.decision_work.0);
        writer.write_len(outcome.tour.len());
        for city in &outcome.tour {
            writer.write_u64(u64::from(*city));
        }
    }
    StableExperimentHash(writer.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::fingerprint::StableRepresentationHash;
    use crate::loomlab::metrics::{
        ExactMetricValue, MetricAvailability, MetricBundleError, MetricKey, MetricObservation,
    };
    use crate::loomlab::representation::RepresentationArtifactRef;
    use crate::loomlab::tsp::{
        CorpusPartition, CuratedTspKnowledgeSource, DeterministicTspInstance,
        RepresentationSearchBudget, TspInstanceFamily, corpus_family_instance, corpus_instance,
        exhaustive_tsp, held_karp, observe_deployable_metrics, validate_tour,
    };

    fn representation_budget() -> RepresentationSearchBudget {
        RepresentationSearchBudget {
            max_views: 16,
            max_edges: 24,
            max_adapter_executions: 32,
            max_depth: 6,
            optional_elapsed_limit: None,
        }
    }

    fn fixture() -> (
        crate::loomlab::tsp::RepresentationSearchResult,
        CuratedTspKnowledgeSource,
    ) {
        let knowledge = CuratedTspKnowledgeSource::new(false);
        let result = crate::loomlab::tsp::construct_tsp_representation_graph(
            DeterministicTspInstance::rectilinear(19, 7),
            &knowledge,
            representation_budget(),
        )
        .unwrap();
        (result, knowledge)
    }

    fn metric_bundle(
        result: &crate::loomlab::tsp::RepresentationSearchResult,
        knowledge: &CuratedTspKnowledgeSource,
    ) -> MetricBundle {
        let matrix_view = result
            .graph
            .views
            .values()
            .find(|view| view.schema == knowledge.schemas.matrix)
            .unwrap();
        let RepresentationArtifactRef::DistanceMatrix(matrix_id) = matrix_view.artifact else {
            panic!("matrix artifact")
        };
        let mst_view = result
            .graph
            .views
            .values()
            .find(|view| view.schema == knowledge.schemas.mst)
            .unwrap();
        let RepresentationArtifactRef::MinimumSpanningTree(mst_id) = mst_view.artifact else {
            panic!("MST artifact")
        };
        observe_deployable_metrics(
            &result.artifacts.distance_matrices[matrix_id],
            matrix_view.stable_hash,
            Some((
                &result.artifacts.minimum_spanning_trees[mst_id],
                mst_view.stable_hash,
            )),
            None,
        )
    }

    #[test]
    fn held_karp_agrees_with_brute_force_on_selected_small_instances() {
        for seed in [1, 7, 29] {
            let instance = DeterministicTspInstance::rectilinear(seed, 7);
            assert_eq!(
                held_karp(&instance.matrix).unwrap().cost,
                exhaustive_tsp(&instance.matrix).unwrap().cost
            );
        }
    }

    #[test]
    fn every_deterministic_family_is_metric_and_exactly_solvable() {
        let mut hashes = std::collections::BTreeSet::new();
        for family in TspInstanceFamily::ALL {
            let instance = corpus_family_instance(CorpusPartition::Discovery, family, 3, 7);
            assert!(hashes.insert(instance.matrix.content_hash));
            assert_eq!(
                held_karp(&instance.matrix).unwrap().cost,
                exhaustive_tsp(&instance.matrix).unwrap().cost
            );
            for left in 0..usize::from(instance.matrix.city_count) {
                for right in 0..usize::from(instance.matrix.city_count) {
                    for via in 0..usize::from(instance.matrix.city_count) {
                        let direct =
                            crate::loomlab::tsp::matrix_distance(&instance.matrix, left, right);
                        let indirect =
                            crate::loomlab::tsp::matrix_distance(&instance.matrix, left, via)
                                + crate::loomlab::tsp::matrix_distance(
                                    &instance.matrix,
                                    via,
                                    right,
                                );
                        assert!(direct <= indirect);
                    }
                }
            }
        }
    }

    #[test]
    fn every_reference_heuristic_returns_a_valid_hamiltonian_cycle() {
        let instance = DeterministicTspInstance::rectilinear(31, 8);
        for operator in TspDecisionOperator::LEGACY {
            let result = run_heuristic(&instance.matrix, operator).unwrap();
            validate_tour(&instance.matrix, &result.tour).unwrap();
        }
    }

    #[test]
    fn paired_experiment_is_semantic_deterministic_and_ignores_timing() {
        let (result, knowledge) = fixture();
        let bundle = metric_bundle(&result, &knowledge);
        bundle.validate_deployable().unwrap();
        let matrix = result.artifacts.distance_matrices.values().next().unwrap();
        let optimum = held_karp(matrix).unwrap().cost;
        let acquisition = AcquisitionCost {
            representation_work: WorkUnits(result.adapter_executions as u64),
            metric_work: WorkUnits(
                bundle
                    .observations
                    .iter()
                    .map(|observation| observation.deterministic_work)
                    .sum(),
            ),
            allocations: 4,
            peak_bytes: 4096,
        };
        let (first, first_summary) = run_paired_experiment(
            0,
            result.graph.stable_hash(),
            matrix,
            &bundle,
            optimum,
            acquisition,
            Some(1),
        )
        .unwrap();
        let (second, second_summary) = run_paired_experiment(
            0,
            result.graph.stable_hash(),
            matrix,
            &bundle,
            optimum,
            acquisition,
            Some(999_999),
        )
        .unwrap();
        assert_eq!(first.experiment_hash, second.experiment_hash);
        assert_eq!(
            first_summary.best_fixed_heuristic,
            second_summary.best_fixed_heuristic
        );
        assert_eq!(first.outcomes.len(), 6);
        assert_eq!(first.acquisition_cost, acquisition);
    }

    #[test]
    fn oracle_only_metrics_cannot_enter_a_deployable_bundle() {
        let observation = MetricObservation {
            metric: MetricKey::OptimalTourCost,
            availability: MetricAvailability::OracleOnly,
            representation: StableRepresentationHash(
                crate::loomlab::fingerprint::semantic_identity("test.view", "oracle"),
            ),
            value: ExactMetricValue::Integer(42),
            deterministic_work: 1,
        };
        let error = MetricBundle::new(vec![observation])
            .validate_deployable()
            .unwrap_err();
        assert!(matches!(error, MetricBundleError::NonDeployable { .. }));
    }

    #[test]
    fn metric_observations_reference_exact_producing_representations() {
        let (result, knowledge) = fixture();
        let bundle = metric_bundle(&result, &knowledge);
        let known = result
            .graph
            .views
            .values()
            .map(|view| view.stable_hash)
            .collect::<std::collections::BTreeSet<_>>();
        assert!(
            bundle
                .observations
                .iter()
                .all(|observation| known.contains(&observation.representation))
        );
        assert!(
            bundle
                .observations
                .iter()
                .all(|observation| observation.deterministic_work > 0)
        );
    }

    #[test]
    fn corpus_seed_namespaces_are_disjoint_and_stable() {
        let discovery = corpus_instance(CorpusPartition::Discovery, 0, 6);
        let adversarial = corpus_instance(CorpusPartition::Adversarial, 0, 6);
        let sealed = corpus_instance(CorpusPartition::SealedEvaluation, 0, 6);
        assert_ne!(
            discovery.matrix.content_hash,
            adversarial.matrix.content_hash
        );
        assert_ne!(discovery.matrix.content_hash, sealed.matrix.content_hash);
        assert_ne!(adversarial.matrix.content_hash, sealed.matrix.content_hash);
        assert_eq!(
            discovery.matrix.content_hash,
            corpus_instance(CorpusPartition::Discovery, 0, 6)
                .matrix
                .content_hash
        );
    }

    #[test]
    fn malformed_tour_is_rejected_and_acquisition_is_charged_once() {
        let instance = DeterministicTspInstance::rectilinear(37, 6);
        assert!(validate_tour(&instance.matrix, &[0, 1, 1, 3, 4, 5]).is_err());
        let acquisition = AcquisitionCost {
            representation_work: WorkUnits(10),
            metric_work: WorkUnits(20),
            allocations: 1,
            peak_bytes: 100,
        };
        assert_eq!(acquisition.deterministic_total(), 30);
    }
}
