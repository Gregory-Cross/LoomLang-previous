use crate::loomlab::fingerprint::{StableAdapterFingerprint, StableWitnessHash};
use crate::loomlab::ids::{ConstraintId, PropertyId, RepresentationAdapterId};
use crate::loomlab::representation::witness::RepresentationWitness;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BoundDirection {
    LowerBound,
    UpperBound,
}

/// Implements `impl:LAB-REP-RELATION`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RepresentationRelation {
    ExactIsomorphism {
        inverse_adapter: RepresentationAdapterId,
        inverse_adapter_fingerprint: StableAdapterFingerprint,
    },
    LosslessEmbedding {
        reconstruction_adapter: RepresentationAdapterId,
        reconstruction_adapter_fingerprint: StableAdapterFingerprint,
    },
    Enrichment {
        added_properties: Box<[(PropertyId, String)]>,
    },
    DerivedView {
        derived_properties: Box<[(PropertyId, String)]>,
        forgotten_constraints: Box<[(ConstraintId, String)]>,
    },
    Relaxation {
        preserved_constraints: Box<[(ConstraintId, String)]>,
        forgotten_constraints: Box<[(ConstraintId, String)]>,
        bound_direction: BoundDirection,
    },
    ApproximateEmbedding {
        preserved_properties: Box<[(PropertyId, String)]>,
        distortion_witness: StableWitnessHash,
    },
    SolutionSpaceView {
        correspondence_witness: StableWitnessHash,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepresentationEdge {
    pub source: crate::loomlab::ids::RepresentationInstanceId,
    pub target: crate::loomlab::ids::RepresentationInstanceId,
    pub source_hash: crate::loomlab::fingerprint::StableRepresentationHash,
    pub target_hash: crate::loomlab::fingerprint::StableRepresentationHash,
    pub adapter: RepresentationAdapterId,
    pub adapter_fingerprint: StableAdapterFingerprint,
    pub relation: RepresentationRelation,
    pub witness: RepresentationWitness,
}
