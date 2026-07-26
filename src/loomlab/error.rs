use crate::loomlab::fingerprint::{
    StableAdapterFingerprint, StableRepresentationHash, StableRepresentationSchemaFingerprint,
};
use crate::loomlab::representation::artifact::ArtifactKind;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RepresentationError {
    #[error("representation source or target is absent")]
    MissingEndpoint,
    #[error("exact isomorphism requires an inverse adapter and round-trip witness")]
    MissingInverseWitness,
    #[error("lossless embedding requires a reconstruction adapter and witness")]
    MissingReconstructionWitness,
    #[error("relaxation must name at least one forgotten constraint")]
    EmptyRelaxation,
    #[error("approximate embedding requires a checked distortion witness")]
    MissingDistortionWitness,
    #[error("solution-space relation requires a correspondence witness")]
    MissingCorrespondenceWitness,
    #[error("admitted representation has no evidence")]
    MissingAdmissionEvidence,
    #[error("representation construction used oracle-only data")]
    OracleDataLeak,
    #[error("representation provenance names a missing parent {0:?}")]
    MissingProvenanceParent(StableRepresentationHash),
    #[error("schema {schema:?} requires {expected:?}, but adapter received {actual:?}")]
    ArtifactKindMismatch {
        schema: StableRepresentationSchemaFingerprint,
        expected: ArtifactKind,
        actual: ArtifactKind,
    },
    #[error("adapter {adapter:?} validation failed: {reason}")]
    AdapterValidation {
        adapter: StableAdapterFingerprint,
        reason: String,
    },
    #[error("stable representation fingerprint is inconsistent with canonical content")]
    InvalidStableFingerprint,
    #[error("representation graph contains malformed adjacency")]
    MalformedAdjacency,
}
