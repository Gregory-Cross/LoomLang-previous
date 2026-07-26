use Loom::loomlab::representation::{
    BoundDirection, RepresentationRelation, RepresentationWitness,
};
use Loom::loomlab::tsp::{
    CuratedTspKnowledgeSource, DeterministicTspInstance, RepresentationSearchBudget,
    construct_tsp_representation_graph, validate_tsp_representation_result,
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
    let report = Report {
        schema_version: 1,
        problem_hash: result.graph.problem.instance_hash.hexadecimal(),
        catalog_hash: knowledge.stable_hash().hexadecimal(),
        views,
        relations,
        acquisition_traces: result.acquisition_traces.clone(),
        stable_graph_hash: result.graph.stable_hash().hexadecimal(),
        budget_stop_reason: format!("{:?}", result.stop_reason),
    };
    if let Some(parent) = std::path::Path::new(&output).parent() {
        fs::create_dir_all(parent).expect("create report directory");
    }
    fs::write(output, serde_json::to_vec_pretty(&report).unwrap()).expect("write report");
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
