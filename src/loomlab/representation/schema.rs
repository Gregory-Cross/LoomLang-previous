use crate::loomlab::fingerprint::{
    StableProblemFamilyFingerprint, StableProblemHash, StableRepresentationSchemaFingerprint,
};
use crate::loomlab::ids::{ProblemFamilyId, RepresentationSchemaId, ValueSpaceId};
use crate::loomlab::representation::artifact::ArtifactKind;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RepresentationSemanticRole {
    OptimizationProblem,
    InstanceDataView,
    EnrichedStructure,
    DerivedStructure,
    Relaxation,
    ApproximateView,
    FeasibleSolutionSpace,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepresentationSchema {
    pub stable_id: StableRepresentationSchemaFingerprint,
    pub name: String,
    pub value_space: ValueSpaceId,
    pub artifact_kind: ArtifactKind,
    pub semantic_role: RepresentationSemanticRole,
    pub required_properties: Box<[String]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum ObjectiveDefinition {
    MinimizeTourCost,
    MinimizeNamedIntegerMeasure { name: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptimizationProblemDescriptor {
    pub family: ProblemFamilyId,
    pub family_fingerprint: StableProblemFamilyFingerprint,
    pub instance_hash: StableProblemHash,
    pub instance_schema: RepresentationSchemaId,
    pub instance_schema_fingerprint: StableRepresentationSchemaFingerprint,
    pub feasible_solution_schema: RepresentationSchemaId,
    pub feasible_solution_schema_fingerprint: StableRepresentationSchemaFingerprint,
    pub objective: ObjectiveDefinition,
}
