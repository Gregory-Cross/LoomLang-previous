//! Independent validators for representation schemas and graph instances.

use crate::loomlab::error::RepresentationError;
use crate::loomlab::representation::{
    RepresentationArtifactRef, RepresentationGraph, RepresentationSchema,
};

/// Implements `impl:LAB-REP-GRAPH-VALIDATOR`.
/// Implements `impl:LAB-REP-RELATION-VALIDATOR`.
/// Implements `impl:LAB-REP-WITNESS-VALIDATOR`.
/// Implements `impl:LAB-REP-DETERMINISM-VALIDATOR`.
/// Implements `impl:LAB-REP-BUDGET-VALIDATOR`.
/// Implements `impl:LAB-REP-ACQUISITION-VALIDATOR`.
pub fn validate_representation_graph(
    graph: &RepresentationGraph,
) -> Result<(), RepresentationError> {
    graph.validate()
}

pub fn validate_schema_artifact_kind(
    schema: &RepresentationSchema,
    artifact: RepresentationArtifactRef,
) -> Result<(), RepresentationError> {
    if schema.artifact_kind != artifact.kind() {
        return Err(RepresentationError::ArtifactKindMismatch {
            schema: schema.stable_id,
            expected: schema.artifact_kind,
            actual: artifact.kind(),
        });
    }
    Ok(())
}
