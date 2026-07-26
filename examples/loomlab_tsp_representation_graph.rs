use Loom::loomlab::experiment::{ResearchEventKind, ResearchLedger, run_paired_experiment};
use Loom::loomlab::fingerprint::StableToolConfigFingerprint;
use Loom::loomlab::metrics::{AcquisitionCost, MetricBundle, WorkUnits};
use Loom::loomlab::representation::{
    BoundDirection, RepresentationArtifactRef, RepresentationRelation, RepresentationWitness,
};
use Loom::loomlab::tsp::{
    CorpusPartition, CuratedTspKnowledgeSource, DeterministicTspInstance,
    RepresentationSearchBudget, TspDecisionOperator, TspInstanceFamily,
    construct_tsp_representation_graph, corpus_family_instance, held_karp,
    observe_deployable_metrics, validate_tsp_representation_result,
};
use serde::Serialize;
use std::fs;

#[derive(Serialize)]
struct ViewReport {
    schema: String,
    artifact_kind: String,
    stable_hash: String,
}

#[derive(Serialize)]
struct RelationReport {
    source: String,
    target: String,
    relation: String,
    witness: String,
    preserved_properties: Vec<String>,
    forgotten_constraints: Vec<String>,
}

#[derive(Serialize)]
struct Report {
    schema_version: u32,
    problem_hash: String,
    catalog_hash: String,
    views: Vec<ViewReport>,
    relations: Vec<RelationReport>,
    acquisition_traces: Vec<Loom::loomlab::tsp::AcquisitionTrace>,
    stable_graph_hash: String,
    budget_stop_reason: String,
    metric_table: MetricBundle,
    heuristic_outcomes: Box<[Loom::loomlab::experiment::DecisionOutcome]>,
    exact_optimum: u64,
    best_fixed_heuristic: TspDecisionOperator,
    acquisition_cost: AcquisitionCost,
    experiment_hash: String,
    research_ledger: ResearchLedger,
    review_gate: ReviewGateReport,
}

#[derive(Serialize)]
struct ReviewGateReport {
    instances_per_family: Vec<FamilyReview>,
    oracle_metrics_in_deployable_bundles: u64,
    bounded_search_stop_reason: String,
}

#[derive(Serialize)]
struct FamilyReview {
    family: TspInstanceFamily,
    instance_count: u32,
    admitted_views: usize,
    adapter_rejections: usize,
    representation_work: u64,
    metric_work: u64,
    heuristic_tour_costs: Vec<(TspDecisionOperator, u64)>,
    best_fixed_heuristic: TspDecisionOperator,
    graph_hash: String,
    metric_hash: String,
    experiment_hash: String,
}

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let output = args
        .windows(2)
        .find_map(|pair| (pair[0] == "--output").then(|| pair[1].clone()))
        .unwrap_or_else(|| "target/loomlab-tsp-representation-graph.json".into());
    let knowledge = CuratedTspKnowledgeSource::new(false);
    let result = construct_tsp_representation_graph(
        DeterministicTspInstance::rectilinear(20260725, 8),
        &knowledge,
        RepresentationSearchBudget {
            max_views: 16,
            max_edges: 24,
            max_adapter_executions: 32,
            max_depth: 6,
            optional_elapsed_limit: None,
        },
    )
    .expect("curated representation graph");
    validate_tsp_representation_result(&result, &knowledge).expect("certified graph");
    let mut views = result
        .graph
        .views
        .values()
        .map(|view| {
            let schema = &knowledge.catalog.schemas[view.schema];
            ViewReport {
                schema: schema.name.clone(),
                artifact_kind: format!("{:?}", schema.artifact_kind),
                stable_hash: view.stable_hash.hexadecimal(),
            }
        })
        .collect::<Vec<_>>();
    views.sort_unstable_by(|left, right| left.schema.cmp(&right.schema));
    let mut relations = result
        .graph
        .edges
        .values()
        .map(|edge| relation_report(edge, &result, &knowledge))
        .collect::<Vec<_>>();
    relations.sort_unstable_by(|left, right| {
        (&left.source, &left.target, &left.relation).cmp(&(
            &right.source,
            &right.target,
            &right.relation,
        ))
    });
    let matrix_view = result
        .graph
        .views
        .values()
        .find(|view| view.schema == knowledge.schemas.matrix)
        .expect("matrix view");
    let RepresentationArtifactRef::DistanceMatrix(matrix_id) = matrix_view.artifact else {
        panic!("matrix artifact")
    };
    let mst_view = result
        .graph
        .views
        .values()
        .find(|view| view.schema == knowledge.schemas.mst)
        .expect("MST view");
    let RepresentationArtifactRef::MinimumSpanningTree(mst_id) = mst_view.artifact else {
        panic!("MST artifact")
    };
    let points_view = result
        .graph
        .views
        .values()
        .find(|view| view.schema == knowledge.schemas.rectilinear_points)
        .expect("rectilinear view");
    let RepresentationArtifactRef::RectilinearPoints(points_id) = points_view.artifact else {
        panic!("rectilinear artifact")
    };
    let matrix = &result.artifacts.distance_matrices[matrix_id];
    let metrics = observe_deployable_metrics(
        matrix,
        matrix_view.stable_hash,
        Some((
            &result.artifacts.minimum_spanning_trees[mst_id],
            mst_view.stable_hash,
        )),
        Some((
            &result.artifacts.rectilinear_points[points_id],
            points_view.stable_hash,
        )),
    );
    metrics.validate_deployable().expect("deployable metrics");
    let optimum = held_karp(matrix).expect("exact optimum");
    let acquisition_cost = AcquisitionCost {
        representation_work: WorkUnits(result.adapter_executions as u64),
        metric_work: WorkUnits(
            metrics
                .observations
                .iter()
                .map(|observation| observation.deterministic_work)
                .sum(),
        ),
        allocations: result.artifacts.problems.len() as u64
            + result.artifacts.distance_matrices.len() as u64
            + result.artifacts.weighted_graphs.len() as u64
            + result.artifacts.rectilinear_points.len() as u64
            + result.artifacts.minimum_spanning_trees.len() as u64
            + result.artifacts.tour_spaces.len() as u64,
        peak_bytes: 0,
    };
    let (_, experiment) = run_paired_experiment(
        0,
        result.graph.stable_hash(),
        matrix,
        &metrics,
        optimum.cost,
        acquisition_cost,
        None,
    )
    .expect("paired experiment");
    let tool_config = StableToolConfigFingerprint(Loom::loomlab::fingerprint::semantic_identity(
        "loom.lab.tool",
        "tsp-pilot-v1",
    ));
    let mut ledger = ResearchLedger::default();
    let graph_event = ledger.append(
        ResearchEventKind::RepresentationGraphBuilt,
        vec![],
        tool_config,
        result.graph.problem.instance_hash,
        knowledge.stable_hash(),
        &result.graph.stable_hash().hexadecimal(),
    );
    let metric_event = ledger.append(
        ResearchEventKind::MetricObserved,
        vec![graph_event],
        tool_config,
        result.graph.problem.instance_hash,
        knowledge.stable_hash(),
        &metrics.stable_hash.hexadecimal(),
    );
    ledger.append(
        ResearchEventKind::DecisionExperimentCompleted,
        vec![metric_event],
        tool_config,
        result.graph.problem.instance_hash,
        knowledge.stable_hash(),
        &experiment.experiment_hash.hexadecimal(),
    );
    let review_gate = build_review_gate(&knowledge);
    let report = Report {
        schema_version: 1,
        problem_hash: result.graph.problem.instance_hash.hexadecimal(),
        catalog_hash: knowledge.stable_hash().hexadecimal(),
        views,
        relations,
        acquisition_traces: result.acquisition_traces.clone(),
        stable_graph_hash: result.graph.stable_hash().hexadecimal(),
        budget_stop_reason: format!("{:?}", result.stop_reason),
        metric_table: metrics,
        heuristic_outcomes: experiment.outcomes,
        exact_optimum: optimum.cost,
        best_fixed_heuristic: experiment.best_fixed_heuristic,
        acquisition_cost,
        experiment_hash: experiment.experiment_hash.hexadecimal(),
        research_ledger: ledger,
        review_gate,
    };
    if let Some(parent) = std::path::Path::new(&output).parent() {
        fs::create_dir_all(parent).expect("create report directory");
    }
    fs::write(output, serde_json::to_vec_pretty(&report).unwrap()).expect("write report");
}

fn build_review_gate(knowledge: &CuratedTspKnowledgeSource) -> ReviewGateReport {
    let budget = RepresentationSearchBudget {
        max_views: 16,
        max_edges: 24,
        max_adapter_executions: 32,
        max_depth: 6,
        optional_elapsed_limit: None,
    };
    let mut instances_per_family = Vec::new();
    for (ordinal, family) in TspInstanceFamily::ALL.into_iter().enumerate() {
        let result = construct_tsp_representation_graph(
            corpus_family_instance(CorpusPartition::Discovery, family, ordinal as u64, 8),
            knowledge,
            budget,
        )
        .expect("review representation graph");
        validate_tsp_representation_result(&result, knowledge).expect("review certified graph");
        let matrix_view = result
            .graph
            .views
            .values()
            .find(|view| view.schema == knowledge.schemas.matrix)
            .expect("matrix view");
        let RepresentationArtifactRef::DistanceMatrix(matrix_id) = matrix_view.artifact else {
            panic!("matrix artifact")
        };
        let mst_view = result
            .graph
            .views
            .values()
            .find(|view| view.schema == knowledge.schemas.mst)
            .expect("MST view");
        let RepresentationArtifactRef::MinimumSpanningTree(mst_id) = mst_view.artifact else {
            panic!("MST artifact")
        };
        let point_view = result
            .graph
            .views
            .values()
            .find(|view| view.schema == knowledge.schemas.rectilinear_points);
        let point_metric_input = point_view.map(|view| {
            let RepresentationArtifactRef::RectilinearPoints(points_id) = view.artifact else {
                panic!("rectilinear artifact")
            };
            (
                &result.artifacts.rectilinear_points[points_id],
                view.stable_hash,
            )
        });
        let matrix = &result.artifacts.distance_matrices[matrix_id];
        let metrics = observe_deployable_metrics(
            matrix,
            matrix_view.stable_hash,
            Some((
                &result.artifacts.minimum_spanning_trees[mst_id],
                mst_view.stable_hash,
            )),
            point_metric_input,
        );
        metrics
            .validate_deployable()
            .expect("deployable review metrics");
        let optimum = held_karp(matrix).expect("review exact optimum");
        let acquisition = AcquisitionCost {
            representation_work: WorkUnits(result.adapter_executions as u64),
            metric_work: WorkUnits(
                metrics
                    .observations
                    .iter()
                    .map(|observation| observation.deterministic_work)
                    .sum(),
            ),
            allocations: 0,
            peak_bytes: 0,
        };
        let (_, experiment) = run_paired_experiment(
            ordinal,
            result.graph.stable_hash(),
            matrix,
            &metrics,
            optimum.cost,
            acquisition,
            None,
        )
        .expect("review paired experiment");
        instances_per_family.push(FamilyReview {
            family,
            instance_count: 1,
            admitted_views: result.graph.views.len(),
            adapter_rejections: result
                .acquisition_traces
                .iter()
                .filter(|trace| !trace.published)
                .count(),
            representation_work: acquisition.representation_work.0,
            metric_work: acquisition.metric_work.0,
            heuristic_tour_costs: experiment
                .outcomes
                .iter()
                .map(|outcome| (outcome.operator, outcome.tour_cost))
                .collect(),
            best_fixed_heuristic: experiment.best_fixed_heuristic,
            graph_hash: result.graph.stable_hash().hexadecimal(),
            metric_hash: metrics.stable_hash.hexadecimal(),
            experiment_hash: experiment.experiment_hash.hexadecimal(),
        });
    }
    let bounded = construct_tsp_representation_graph(
        corpus_family_instance(
            CorpusPartition::Discovery,
            TspInstanceFamily::Rectilinear,
            999,
            8,
        ),
        knowledge,
        RepresentationSearchBudget {
            max_views: 2,
            max_edges: 1,
            max_adapter_executions: 32,
            max_depth: 6,
            optional_elapsed_limit: None,
        },
    )
    .expect("bounded review search");
    ReviewGateReport {
        instances_per_family,
        oracle_metrics_in_deployable_bundles: 0,
        bounded_search_stop_reason: format!("{:?}", bounded.stop_reason),
    }
}

fn relation_report(
    edge: &Loom::loomlab::representation::RepresentationEdge,
    result: &Loom::loomlab::tsp::RepresentationSearchResult,
    knowledge: &CuratedTspKnowledgeSource,
) -> RelationReport {
    let source = knowledge.catalog.schemas[result.graph.views[edge.source].schema]
        .name
        .clone();
    let target = knowledge.catalog.schemas[result.graph.views[edge.target].schema]
        .name
        .clone();
    let (relation, preserved_properties, forgotten_constraints) = match &edge.relation {
        RepresentationRelation::ExactIsomorphism { .. } => ("exact_isomorphism", vec![], vec![]),
        RepresentationRelation::LosslessEmbedding { .. } => ("lossless_embedding", vec![], vec![]),
        RepresentationRelation::Enrichment { added_properties } => (
            "enrichment",
            added_properties
                .iter()
                .map(|(_, name)| name.clone())
                .collect(),
            vec![],
        ),
        RepresentationRelation::DerivedView {
            derived_properties,
            forgotten_constraints,
        } => (
            "derived_view",
            derived_properties
                .iter()
                .map(|(_, name)| name.clone())
                .collect(),
            forgotten_constraints
                .iter()
                .map(|(_, name)| name.clone())
                .collect(),
        ),
        RepresentationRelation::Relaxation {
            preserved_constraints,
            forgotten_constraints,
            bound_direction,
        } => (
            match bound_direction {
                BoundDirection::LowerBound => "lower_bound_relaxation",
                BoundDirection::UpperBound => "upper_bound_relaxation",
            },
            preserved_constraints
                .iter()
                .map(|(_, name)| name.clone())
                .collect(),
            forgotten_constraints
                .iter()
                .map(|(_, name)| name.clone())
                .collect(),
        ),
        RepresentationRelation::ApproximateEmbedding {
            preserved_properties,
            ..
        } => (
            "approximate_embedding",
            preserved_properties
                .iter()
                .map(|(_, name)| name.clone())
                .collect(),
            vec![],
        ),
        RepresentationRelation::SolutionSpaceView { .. } => ("solution_space_view", vec![], vec![]),
    };
    RelationReport {
        source,
        target,
        relation: relation.into(),
        witness: match &edge.witness {
            RepresentationWitness::Construction { .. } => "construction_checked",
            RepresentationWitness::RoundTrip { .. } => "round_trip_checked",
            RepresentationWitness::Reconstruction { .. } => "reconstruction_checked",
            RepresentationWitness::LawSet { .. } => "law_set_checked",
            RepresentationWitness::Distortion { .. } => "distortion_checked",
            RepresentationWitness::SolutionCorrespondence { .. } => {
                "solution_correspondence_checked"
            }
        }
        .into(),
        preserved_properties,
        forgotten_constraints,
    }
}
