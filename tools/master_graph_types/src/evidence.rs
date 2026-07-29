//! Certificate-checked, runtime-erased evidence for concrete algebraic models.
//! Traceability: impl:SEM-EVIDENCE-QUALITY-001.

use crate::canonical::StableDigest;
use crate::identity::{
    StableDeclarationKey, StableSemanticContentFingerprint, StableSourceArtifactKey, StructuredName,
};
use crate::model::{
    AlgebraicModelId, EvidenceId, PreparedConcreteModelCore, StableInstantiatedPropositionKey,
    StagedConcreteModelCore,
};
use crate::theory::{AlgebraicTheoryId, LawId, PropositionId, TheorySortId};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StableCertificateFingerprint(pub StableDigest);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StableCheckerContractFingerprint(pub StableDigest);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct AssumptionKey(pub StableDigest);

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct EvidenceCheckerIdentity {
    pub qualified_name: StructuredName,
    pub version: u32,
    pub contract_fingerprint: StableCheckerContractFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ProofDisposition {
    AlwaysErased,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u8)]
pub enum CanonicalBool {
    False = 0,
    True = 1,
}

impl CanonicalBool {
    pub fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::True, Self::True) => Self::True,
            _ => Self::False,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct BoolAndTruthTableRow {
    pub left: CanonicalBool,
    pub right: CanonicalBool,
    pub result: CanonicalBool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct BoolAssociativityRow {
    pub a: CanonicalBool,
    pub b: CanonicalBool,
    pub c: CanonicalBool,
    pub left_result: CanonicalBool,
    pub right_result: CanonicalBool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedFiniteAssociativityCertificate {
    pub truth_table: Box<[BoolAndTruthTableRow]>,
    pub rows: Box<[BoolAssociativityRow]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiniteAssociativityCertificate {
    pub bool_value_space: StableDeclarationKey,
    pub bool_and_morphism: StableDeclarationKey,
    pub theory: StableDeclarationKey,
    pub law: StableDeclarationKey,
    pub model: StableDeclarationKey,
    pub instantiated_proposition: StableInstantiatedPropositionKey,
    pub checker_contract: StableCheckerContractFingerprint,
    pub environment: StableDigest,
    pub truth_table: Box<[BoolAndTruthTableRow]>,
    pub rows: Box<[BoolAssociativityRow]>,
    pub fingerprint: StableCertificateFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum IdentityLawSide {
    OneMul,
    MulOne,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct BoolIdentityLawRow {
    pub input: CanonicalBool,
    pub bool_true: CanonicalBool,
    pub conjunction: CanonicalBool,
    pub expected: CanonicalBool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedFiniteIdentityCertificate {
    pub side: IdentityLawSide,
    pub rows: Box<[BoolIdentityLawRow]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiniteIdentityCertificate {
    pub side: IdentityLawSide,
    pub bool_value_space: StableDeclarationKey,
    pub bool_and_morphism: StableDeclarationKey,
    pub bool_true_morphism: StableDeclarationKey,
    pub theory: StableDeclarationKey,
    pub law: StableDeclarationKey,
    pub model: StableDeclarationKey,
    pub instantiated_proposition: StableInstantiatedPropositionKey,
    pub checker_contract: StableCheckerContractFingerprint,
    pub environment: StableDigest,
    pub assumptions: Box<[AssumptionKey]>,
    pub rows: Box<[BoolIdentityLawRow]>,
    pub fingerprint: StableCertificateFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StagedEvidenceVerificationRecord {
    Assumed {
        assumptions: Box<[AssumptionKey]>,
    },
    Tested {
        test_manifest: StableDigest,
    },
    LoomCertificateChecked {
        checker: EvidenceCheckerIdentity,
        environment: StableDigest,
        assumptions: Box<[AssumptionKey]>,
        certificate: StagedFiniteAssociativityCertificate,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceVerificationRecord {
    Assumed {
        assumptions: Box<[AssumptionKey]>,
    },
    Tested {
        test_manifest: StableDigest,
    },
    LoomCertificateChecked {
        checker: EvidenceCheckerIdentity,
        certificate: StableCertificateFingerprint,
        environment: StableDigest,
        assumptions: Box<[AssumptionKey]>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedLawEvidence {
    pub source_artifact: StableSourceArtifactKey,
    pub qualified_name: StructuredName,
    pub display_name: Option<Box<str>>,
    pub law_ordinal: u16,
    pub verification: StagedEvidenceVerificationRecord,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidence {
    pub id: EvidenceId,
    pub declaration_key: StableDeclarationKey,
    pub content_fingerprint: StableSemanticContentFingerprint,
    pub source_artifact: StableSourceArtifactKey,
    pub qualified_name: StructuredName,
    pub display_name: Option<Box<str>>,
    pub proposition: PropositionId,
    pub instantiated_proposition: StableInstantiatedPropositionKey,
    pub model: AlgebraicModelId,
    pub law: LawId,
    pub proof_disposition: ProofDisposition,
    pub verification: EvidenceVerificationRecord,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct LawEvidenceBinding {
    pub law: LawId,
    pub evidence: EvidenceId,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedCertifiedModelBundle {
    pub core: StagedConcreteModelCore,
    pub law_evidence: Box<[StagedLawEvidence]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CertifiedModelBundle {
    pub core: PreparedConcreteModelCore,
    pub evidence: Box<[Evidence]>,
    pub certificates: Box<[FiniteAssociativityCertificate]>,
    pub canonical_bundle_bytes: Box<[u8]>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelTypedSemanticEdges {
    pub model_interprets_theory: Box<[(AlgebraicModelId, AlgebraicTheoryId)]>,
    pub model_maps_sort: Box<[(AlgebraicModelId, TheorySortId, crate::model::ValueSpaceId)]>,
    pub model_maps_operation: Box<
        [(
            AlgebraicModelId,
            crate::theory::OperationSymbolId,
            crate::model::MorphismId,
        )],
    >,
    pub model_discharges_law: Box<[(AlgebraicModelId, LawId, EvidenceId)]>,
    pub evidence_proves_proposition: Box<[(EvidenceId, PropositionId)]>,
    pub evidence_supports_model: Box<[(EvidenceId, AlgebraicModelId)]>,
    pub morphism_has_domain: Box<
        [(
            crate::model::MorphismId,
            crate::model::ConcreteValueSpaceExpr,
        )],
    >,
    pub morphism_has_codomain: Box<
        [(
            crate::model::MorphismId,
            crate::model::ConcreteValueSpaceExpr,
        )],
    >,
}
