//! Controlled certified BoolAndMonoid model records for MG4.

use crate::evidence::{
    Evidence, EvidenceCheckerIdentity, FiniteIdentityCertificate, StagedFiniteIdentityCertificate,
};
use crate::identity::{StableSourceArtifactKey, StructuredName};
use crate::model::{AlgebraicModel, InstantiatedProposition, Morphism};
use crate::reduct::{InheritedLawEvidenceBinding, ModelReduct};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedBoolAndMonoidBundle {
    pub source_artifact: StableSourceArtifactKey,
    pub qualified_name: StructuredName,
    pub display_name: Option<Box<str>>,
    pub extension_theory: crate::identity::StableDeclarationKey,
    pub parent_model: crate::identity::StableDeclarationKey,
    pub bool_value_space: crate::identity::StableDeclarationKey,
    pub bool_and_morphism: crate::identity::StableDeclarationKey,
    pub bool_true_source_artifact: StableSourceArtifactKey,
    pub bool_true_qualified_name: StructuredName,
    pub bool_true_display_name: Option<Box<str>>,
    pub checker: EvidenceCheckerIdentity,
    pub environment: crate::canonical::StableDigest,
    pub identity_certificates: Box<[StagedFiniteIdentityCertificate]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoolAndMonoidBundle {
    pub normalized_source: StagedBoolAndMonoidBundle,
    pub model: AlgebraicModel,
    pub bool_true: Morphism,
    pub instantiated_propositions: Box<[InstantiatedProposition]>,
    pub inherited_evidence: InheritedLawEvidenceBinding,
    pub local_evidence: Box<[Evidence]>,
    pub identity_certificates: Box<[FiniteIdentityCertificate]>,
    pub parent_reduct: ModelReduct,
    pub canonical_bundle_bytes: Box<[u8]>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonoidModelTypedSemanticEdges {
    pub model_interprets_theory: Box<
        [(
            crate::model::AlgebraicModelId,
            crate::theory::AlgebraicTheoryId,
        )],
    >,
    pub model_maps_sort: Box<
        [(
            crate::model::AlgebraicModelId,
            crate::theory::TheorySortId,
            crate::model::ValueSpaceId,
        )],
    >,
    pub model_maps_operation: Box<
        [(
            crate::model::AlgebraicModelId,
            crate::theory::OperationSymbolId,
            crate::model::MorphismId,
        )],
    >,
    pub model_discharges_law: Box<
        [(
            crate::model::AlgebraicModelId,
            crate::theory::LawId,
            crate::model::EvidenceId,
        )],
    >,
    pub model_reduces_to_parent_model: Box<
        [(
            crate::model::AlgebraicModelId,
            crate::model::AlgebraicModelId,
        )],
    >,
    pub evidence_proves_proposition:
        Box<[(crate::model::EvidenceId, crate::theory::PropositionId)]>,
    pub evidence_supports_model: Box<[(crate::model::EvidenceId, crate::model::AlgebraicModelId)]>,
}
