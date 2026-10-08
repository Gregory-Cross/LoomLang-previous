use serde::{Deserialize, Serialize};

pub mod canonical;
pub mod composition;
pub mod evidence;
mod evidence_validation;
pub mod extension;
mod extension_validation;
pub mod identity;
pub mod model;
mod model_validation;
pub mod monoid;
mod monoid_validation;
pub mod overlay;
pub mod reduct;
pub mod snapshot;
pub mod theory;
mod theory_validation;
pub mod transaction;

#[cfg(test)]
mod bool_semigroup_crucible;

#[cfg(test)]
mod semigroup_crucible;

#[cfg(test)]
mod extension_crucible;

#[cfg(test)]
mod reduct_crucible;

#[cfg(test)]
mod bool_monoid_crucible;

pub use canonical::{
    CanonicalDomain, CanonicalEncodingError, CanonicalEncodingLimits, CanonicalReader,
    CanonicalWriter, StableDigest, StableHashAlgorithm, StableNormalizationContractId,
};
pub use evidence::*;
pub use evidence_validation::{
    EvidenceValidationError, bool_associativity_checker_identity,
    bool_finite_environment_fingerprint, canonical_bool_and_certificate,
    verify_bool_associativity_certificate,
};
pub use extension::*;
pub use extension_validation::{
    ExtensionValidationError, compose_theory_mappings, validate_diamond_coherence,
};
pub use identity::{
    ComputedDeclarationGroup, ComputedIdentity, DeclarationGroupId, DeclarationId,
    DeclarationIdentityInput, GroupReference, IdentityLimits, NormalizedDeclarationGroup,
    NormalizedGroupMember, PropositionExpr, SemanticContent, SemanticDeclarationDomain,
    SourceArtifactIdentity, StableDeclarationGroupKey, StableDeclarationKey, StableIdentityError,
    StableMasterGraphRoot, StableSemanticContentFingerprint, StableSnapshotByteHash,
    StableSourceArtifactKey, StructuredName, StructuredNameSegment, TermExpr, content_fingerprint,
    declaration_group_key, declaration_key, source_artifact_key,
};
pub use model::*;
pub use model_validation::ModelValidationError;
pub use monoid::*;
pub use monoid_validation::{
    BoolMonoidValidationError, bool_identity_checker_identity, canonical_identity_certificate,
    verify_identity_certificate,
};
pub use overlay::*;
pub use reduct::*;
pub use snapshot::{
    DeclarationRecordInput, Graph, MasterGraphSnapshot, SnapshotCompatibility,
    SnapshotValidationError, StableSnapshotIndexes, StoredDeclaration, StoredDeclarationGroup,
    assess_snapshot_compatibility,
};
pub use theory::*;
pub use theory_validation::TheoryValidationError;
pub use transaction::{
    MasterGraphStore, MasterGraphTransaction, MasterGraphTransactionError,
    MasterGraphTransactionLimits, MasterGraphTransactionPhase,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct OperationId(pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RelationId(pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct StructureId(pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Sort(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AlgorithmId(pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CategoricalEquivalenceId(pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CategoryId(pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ComplexityId(pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FunctorId(pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NaturalTransformationId(pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PatternId(pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PropertyId(pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PropertyRelaxationId(pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProofId(pub usize);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConstructorRegistration {
    pub name: String,
    pub field_types: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConstructorInfo {
    pub tag: usize,
    pub arity: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LawMetadata {}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum StructureRole {
    Carrier,
    Structure,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum MasterGraphNode {
    Dummy,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum MasterGraphEdge {
    ContractHasOperation {
        operation: OperationId,
    },
    ContractHasRelation {
        relation: RelationId,
    },
    ImplementationOf {
        implementation: StructureId,
        contract: StructureId,
    },
    ImplementationMapsOp {
        contract_op: OperationId,
        impl_op: OperationId,
    },
    Dummy,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FunctorNode {
    pub source: CategoryId,
    pub target: CategoryId,
    pub deduction_requires: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Functor {
    pub source_category: CategoryId,
    pub target_category: CategoryId,
    pub transformation_pattern: String,
    pub deduction_requires: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Algorithm {}
