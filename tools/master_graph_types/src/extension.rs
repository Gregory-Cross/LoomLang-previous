//! Explicit parent-to-child theory extensions for MasterGraph Schema v1.2.
//!
//! The extension graph is authoritative. `FlattenedTheoryView` is derived and
//! retains the parent-owned identities of inherited declarations.

use crate::identity::{
    StableDeclarationKey, StableSemanticContentFingerprint, StableSourceArtifactKey, StructuredName,
};
use crate::theory::{
    AlgebraicTheory, AlgebraicTheoryId, BoundVariableIndex, Law, LawId, LawOrdinal,
    OperationOrdinal, OperationSymbol, OperationSymbolId, Proposition, PropositionOrdinal,
    SourceApplicationConvention, TheorySortId, TheorySortOrdinal,
};
use serde::{Deserialize, Serialize};

macro_rules! typed_id {
    ($name:ident) => {
        #[derive(
            Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        pub struct $name(pub u32);
    };
}

typed_id!(TheoryMorphismId);
typed_id!(TheoryExtensionId);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TheoryMemberDomain {
    Sort,
    Operation,
    Relation,
    Law,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StableTheoryMemberMapping {
    pub source: StableDeclarationKey,
    pub target: StableDeclarationKey,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TheoryMorphismDirection {
    ParentToChild,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedTheoryMorphism {
    pub direction: TheoryMorphismDirection,
    pub sort_mappings: Box<[StableTheoryMemberMapping]>,
    pub operation_mappings: Box<[StableTheoryMemberMapping]>,
    pub relation_mappings: Box<[StableTheoryMemberMapping]>,
    pub law_mappings: Box<[StableTheoryMemberMapping]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TheoryMorphism {
    pub id: TheoryMorphismId,
    pub declaration_key: StableDeclarationKey,
    pub content_fingerprint: StableSemanticContentFingerprint,
    pub source: AlgebraicTheoryId,
    pub target: AlgebraicTheoryId,
    pub direction: TheoryMorphismDirection,
    pub sort_mappings: Box<[StableTheoryMemberMapping]>,
    pub operation_mappings: Box<[StableTheoryMemberMapping]>,
    pub relation_mappings: Box<[StableTheoryMemberMapping]>,
    pub law_mappings: Box<[StableTheoryMemberMapping]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum StagedExtensionValueSpaceExpr {
    InheritedSort(TheorySortOrdinal),
    Unit,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedExtensionOperation {
    pub ordinal: OperationOrdinal,
    pub display_name: Option<Box<str>>,
    pub algebraic_arity: u16,
    pub arguments: Box<[StagedExtensionValueSpaceExpr]>,
    pub result: StagedExtensionValueSpaceExpr,
    pub source_application: SourceApplicationConvention,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StagedExtensionTermExpr {
    BoundVariable(BoundVariableIndex),
    ApplyInheritedOperation {
        operation: OperationOrdinal,
        arguments: Box<[StagedExtensionTermExpr]>,
    },
    ApplyLocalOperation {
        operation: OperationOrdinal,
        arguments: Box<[StagedExtensionTermExpr]>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedExtensionTermParameter {
    pub display_name: Option<Box<str>>,
    pub value_space: StagedExtensionValueSpaceExpr,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StagedExtensionPropositionExpr {
    Equal {
        left: StagedExtensionTermExpr,
        right: StagedExtensionTermExpr,
    },
    ForAll {
        variables: Box<[StagedExtensionTermParameter]>,
        body: Box<StagedExtensionPropositionExpr>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedExtensionProposition {
    pub ordinal: PropositionOrdinal,
    pub expression: StagedExtensionPropositionExpr,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedExtensionLaw {
    pub ordinal: LawOrdinal,
    pub display_name: Option<Box<str>>,
    pub proposition: PropositionOrdinal,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedTheoryExtension {
    pub source_artifact: StableSourceArtifactKey,
    pub qualified_name: StructuredName,
    pub display_name: Option<Box<str>>,
    pub parent: StableDeclarationKey,
    pub inclusion: StagedTheoryMorphism,
    pub local_operations: Box<[StagedExtensionOperation]>,
    pub local_propositions: Box<[StagedExtensionProposition]>,
    pub local_laws: Box<[StagedExtensionLaw]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TheoryMemberOrigin {
    Inherited { parent: AlgebraicTheoryId },
    Local { child: AlgebraicTheoryId },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct EffectiveTheoryMember<T> {
    pub member: T,
    pub origin: TheoryMemberOrigin,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlattenedTheoryView {
    pub sorts: Box<[EffectiveTheoryMember<TheorySortId>]>,
    pub operations: Box<[EffectiveTheoryMember<OperationSymbolId>]>,
    pub laws: Box<[EffectiveTheoryMember<LawId>]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TheoryExtension {
    pub id: TheoryExtensionId,
    pub child: AlgebraicTheoryId,
    pub parent: AlgebraicTheoryId,
    pub inclusion: TheoryMorphismId,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TheoryExtensionBundle {
    pub parent_declaration_key: StableDeclarationKey,
    pub theory: AlgebraicTheory,
    pub local_operations: Box<[OperationSymbol]>,
    pub local_propositions: Box<[Proposition]>,
    pub local_laws: Box<[Law]>,
    pub inclusion: TheoryMorphism,
    pub extension: TheoryExtension,
    pub flattened_view: FlattenedTheoryView,
    pub canonical_extension_bytes: Box<[u8]>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionTypedSemanticEdges {
    pub theory_extends_theory: Box<[(AlgebraicTheoryId, AlgebraicTheoryId)]>,
    pub theory_morphism_maps_sort: Box<[(TheoryMorphismId, StableTheoryMemberMapping)]>,
    pub theory_morphism_maps_operation: Box<[(TheoryMorphismId, StableTheoryMemberMapping)]>,
    pub theory_morphism_maps_law: Box<[(TheoryMorphismId, StableTheoryMemberMapping)]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComposedTheoryMappings {
    pub sorts: Box<[StableTheoryMemberMapping]>,
    pub operations: Box<[StableTheoryMemberMapping]>,
    pub relations: Box<[StableTheoryMemberMapping]>,
    pub laws: Box<[StableTheoryMemberMapping]>,
}
