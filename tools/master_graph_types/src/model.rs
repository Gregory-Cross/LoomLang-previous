//! Concrete value spaces, morphisms, and algebraic-model substitution records.

use crate::canonical::StableDigest;
use crate::identity::{
    StableDeclarationKey, StableSemanticContentFingerprint, StableSourceArtifactKey, StructuredName,
};
use crate::theory::{AlgebraicTheoryId, LawId, OperationSymbolId, PropositionId, TheorySortId};
use serde::{Deserialize, Serialize};

macro_rules! typed_id {
    ($name:ident) => {
        #[derive(
            Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        pub struct $name(pub u32);
    };
}

macro_rules! ordinal {
    ($name:ident) => {
        #[derive(
            Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        pub struct $name(pub u16);
    };
}

typed_id!(ValueSpaceId);
typed_id!(MorphismId);
typed_id!(AlgebraicModelId);
typed_id!(InstantiatedPropositionId);
typed_id!(EvidenceId);

ordinal!(ValueSpaceOrdinal);
ordinal!(MorphismOrdinal);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StableInstantiatedPropositionKey(pub StableDigest);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ValueSpaceKind {
    Bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedValueSpace {
    pub ordinal: ValueSpaceOrdinal,
    pub source_artifact: StableSourceArtifactKey,
    pub qualified_name: StructuredName,
    pub display_name: Option<Box<str>>,
    pub kind: ValueSpaceKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValueSpace {
    pub id: ValueSpaceId,
    pub declaration_key: StableDeclarationKey,
    pub content_fingerprint: StableSemanticContentFingerprint,
    pub source_artifact: StableSourceArtifactKey,
    pub qualified_name: StructuredName,
    pub display_name: Option<Box<str>>,
    pub kind: ValueSpaceKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum StagedConcreteValueSpaceExpr {
    Concrete(ValueSpaceOrdinal),
    Product {
        left: Box<StagedConcreteValueSpaceExpr>,
        right: Box<StagedConcreteValueSpaceExpr>,
    },
    Unit,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ConcreteValueSpaceExpr {
    Concrete(ValueSpaceId),
    Product {
        left: Box<ConcreteValueSpaceExpr>,
        right: Box<ConcreteValueSpaceExpr>,
    },
    Unit,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum StableValueSpaceExpr {
    Concrete(StableDeclarationKey),
    Product {
        left: Box<StableValueSpaceExpr>,
        right: Box<StableValueSpaceExpr>,
    },
    Unit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TotalityContract {
    Total,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EffectSignature {
    Pure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ComputabilityDisposition {
    Executable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum MorphismSemanticDisposition {
    Concrete,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedMorphism {
    pub ordinal: MorphismOrdinal,
    pub source_artifact: StableSourceArtifactKey,
    pub qualified_name: StructuredName,
    pub display_name: Option<Box<str>>,
    pub domain: StagedConcreteValueSpaceExpr,
    pub codomain: StagedConcreteValueSpaceExpr,
    pub totality: TotalityContract,
    pub effects: EffectSignature,
    pub computability: ComputabilityDisposition,
    pub semantic_disposition: MorphismSemanticDisposition,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Morphism {
    pub id: MorphismId,
    pub declaration_key: StableDeclarationKey,
    pub content_fingerprint: StableSemanticContentFingerprint,
    pub source_artifact: StableSourceArtifactKey,
    pub qualified_name: StructuredName,
    pub display_name: Option<Box<str>>,
    pub domain: ConcreteValueSpaceExpr,
    pub codomain: ConcreteValueSpaceExpr,
    pub totality: TotalityContract,
    pub effects: EffectSignature,
    pub computability: ComputabilityDisposition,
    pub semantic_disposition: MorphismSemanticDisposition,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedSortInterpretation {
    pub sort_ordinal: u16,
    pub value_space: ValueSpaceOrdinal,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortInterpretation {
    pub sort: TheorySortId,
    pub value_space: ValueSpaceId,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedOperationInterpretation {
    pub operation_ordinal: u16,
    pub morphism: MorphismOrdinal,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationInterpretation {
    pub operation: OperationSymbolId,
    pub morphism: MorphismId,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedAlgebraicModel {
    pub source_artifact: StableSourceArtifactKey,
    pub qualified_name: StructuredName,
    pub display_name: Option<Box<str>>,
    pub theory: StableDeclarationKey,
    pub sort_interpretations: Box<[StagedSortInterpretation]>,
    pub operation_interpretations: Box<[StagedOperationInterpretation]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlgebraicModel {
    pub id: AlgebraicModelId,
    pub declaration_key: StableDeclarationKey,
    pub content_fingerprint: StableSemanticContentFingerprint,
    pub source_artifact: StableSourceArtifactKey,
    pub qualified_name: StructuredName,
    pub display_name: Option<Box<str>>,
    pub theory: AlgebraicTheoryId,
    pub sort_interpretations: Box<[SortInterpretation]>,
    pub operation_interpretations: Box<[OperationInterpretation]>,
    pub instantiated_propositions: Box<[InstantiatedPropositionId]>,
    pub law_evidence: Box<[crate::evidence::LawEvidenceBinding]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstantiatedTermExpr {
    BoundVariable(crate::theory::BoundVariableIndex),
    ApplyMorphism {
        morphism: StableDeclarationKey,
        arguments: Box<[InstantiatedTermExpr]>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstantiatedPropositionTermParameter {
    pub value_space: StableValueSpaceExpr,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstantiatedPropositionExpr {
    True,
    False,
    Equal {
        left: InstantiatedTermExpr,
        right: InstantiatedTermExpr,
    },
    And {
        left: Box<InstantiatedPropositionExpr>,
        right: Box<InstantiatedPropositionExpr>,
    },
    Or {
        left: Box<InstantiatedPropositionExpr>,
        right: Box<InstantiatedPropositionExpr>,
    },
    Implies {
        premise: Box<InstantiatedPropositionExpr>,
        conclusion: Box<InstantiatedPropositionExpr>,
    },
    Iff {
        left: Box<InstantiatedPropositionExpr>,
        right: Box<InstantiatedPropositionExpr>,
    },
    ForAll {
        variables: Box<[InstantiatedPropositionTermParameter]>,
        body: Box<InstantiatedPropositionExpr>,
    },
    Exists {
        variables: Box<[InstantiatedPropositionTermParameter]>,
        body: Box<InstantiatedPropositionExpr>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstantiatedProposition {
    pub id: InstantiatedPropositionId,
    pub stable_key: StableInstantiatedPropositionKey,
    pub theory_proposition: PropositionId,
    pub model: AlgebraicModelId,
    pub expression: InstantiatedPropositionExpr,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedConcreteModelCore {
    pub value_spaces: Box<[StagedValueSpace]>,
    pub morphisms: Box<[StagedMorphism]>,
    pub model: StagedAlgebraicModel,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreparedConcreteModelCore {
    pub value_spaces: Box<[ValueSpace]>,
    pub morphisms: Box<[Morphism]>,
    pub model: AlgebraicModel,
    pub instantiated_propositions: Box<[InstantiatedProposition]>,
    pub canonical_model_bytes: Box<[u8]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ModelSemanticDependency {
    Theory(AlgebraicTheoryId),
    Sort(TheorySortId),
    Operation(OperationSymbolId),
    ValueSpace(ValueSpaceId),
    Morphism(MorphismId),
    Proposition(PropositionId),
    Law(LawId),
}
