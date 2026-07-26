//! Session-local dense identities for LoomLab arenas.

use cranelift_entity::entity_impl;

macro_rules! entity_id {
    ($name:ident, $display:literal) => {
        #[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(u32);
        entity_impl!($name, $display);
    };
}

entity_id!(RepresentationSchemaId, "representation_schema");
entity_id!(RepresentationInstanceId, "representation_instance");
entity_id!(RepresentationEdgeId, "representation_edge");
entity_id!(RepresentationAdapterId, "representation_adapter");
entity_id!(RepresentationWitnessId, "representation_witness");
entity_id!(ProblemFamilyId, "problem_family");
entity_id!(ProblemInstanceId, "problem_instance");
entity_id!(PropertyId, "property");
entity_id!(ConstraintId, "constraint");
entity_id!(MetricId, "metric");
entity_id!(DecisionOperatorId, "decision_operator");
entity_id!(DecisionStateId, "decision_state");
entity_id!(MetricSnapshotId, "metric_snapshot");
entity_id!(ResearchEventId, "research_event");
entity_id!(ValueSpaceId, "value_space");
entity_id!(ConcreteStructureId, "concrete_structure");

entity_id!(TspProblemArtifactId, "tsp_problem_artifact");
entity_id!(DistanceMatrixArtifactId, "distance_matrix_artifact");
entity_id!(WeightedGraphArtifactId, "weighted_graph_artifact");
entity_id!(RectilinearPointArtifactId, "rectilinear_point_artifact");
entity_id!(MstArtifactId, "mst_artifact");
entity_id!(TourSpaceArtifactId, "tour_space_artifact");
