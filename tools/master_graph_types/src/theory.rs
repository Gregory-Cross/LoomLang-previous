//! First-order many-sorted algebraic-theory records for MasterGraph Schema v1.2.

use crate::identity::{
    StableDeclarationKey, StableSemanticContentFingerprint, StableSourceArtifactKey, StructuredName,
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

typed_id!(AlgebraicTheoryId);
typed_id!(UniverseParameterId);
typed_id!(TheorySortId);
typed_id!(OperationSymbolId);
typed_id!(PropositionId);
typed_id!(LawId);

macro_rules! ordinal {
    ($name:ident, $inner:ty) => {
        #[derive(
            Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        pub struct $name(pub $inner);
    };
}

ordinal!(UniverseParameterOrdinal, u16);
ordinal!(TheorySortOrdinal, u16);
ordinal!(OperationOrdinal, u16);
ordinal!(PropositionOrdinal, u16);
ordinal!(LawOrdinal, u16);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct BoundVariableIndex(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u16)]
pub enum UniverseBinderMode {
    Explicit = 1,
    Implicit = 2,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum StagedUniverseExpr {
    Zero,
    Parameter(UniverseParameterOrdinal),
    Successor(Box<StagedUniverseExpr>),
    Max {
        left: Box<StagedUniverseExpr>,
        right: Box<StagedUniverseExpr>,
    },
    IMax {
        domain: Box<StagedUniverseExpr>,
        codomain: Box<StagedUniverseExpr>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum UniverseExpr {
    Zero,
    Parameter(UniverseParameterId),
    Successor(Box<UniverseExpr>),
    Max {
        left: Box<UniverseExpr>,
        right: Box<UniverseExpr>,
    },
    IMax {
        domain: Box<UniverseExpr>,
        codomain: Box<UniverseExpr>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedUniverseParameter {
    pub ordinal: UniverseParameterOrdinal,
    pub display_name: Option<Box<str>>,
    pub mode: UniverseBinderMode,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UniverseParameter {
    pub id: UniverseParameterId,
    pub theory: AlgebraicTheoryId,
    pub declaration_key: StableDeclarationKey,
    pub ordinal: UniverseParameterOrdinal,
    pub display_name: Option<Box<str>>,
    pub mode: UniverseBinderMode,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum StagedTheoryValueSpaceExpr {
    Sort(TheorySortOrdinal),
    Unit,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TheoryValueSpaceExpr {
    Sort(TheorySortId),
    Unit,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedTheorySort {
    pub ordinal: TheorySortOrdinal,
    pub display_name: Option<Box<str>>,
    pub universe: StagedUniverseExpr,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TheorySort {
    pub id: TheorySortId,
    pub theory: AlgebraicTheoryId,
    pub declaration_key: StableDeclarationKey,
    pub ordinal: TheorySortOrdinal,
    pub display_name: Option<Box<str>>,
    pub universe: UniverseExpr,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u16)]
pub enum SourceApplicationConvention {
    Curried = 1,
    Tupled = 2,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedOperationSymbol {
    pub ordinal: OperationOrdinal,
    pub display_name: Option<Box<str>>,
    pub algebraic_arity: u16,
    pub arguments: Box<[StagedTheoryValueSpaceExpr]>,
    pub result: StagedTheoryValueSpaceExpr,
    pub source_application: SourceApplicationConvention,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationSymbol {
    pub id: OperationSymbolId,
    pub theory: AlgebraicTheoryId,
    pub declaration_key: StableDeclarationKey,
    pub content_fingerprint: StableSemanticContentFingerprint,
    pub ordinal: OperationOrdinal,
    pub display_name: Option<Box<str>>,
    pub algebraic_arity: u16,
    pub arguments: Box<[TheoryValueSpaceExpr]>,
    pub result: TheoryValueSpaceExpr,
    pub source_application: SourceApplicationConvention,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StagedTermExpr {
    BoundVariable(BoundVariableIndex),
    ApplyOperation {
        operation: OperationOrdinal,
        arguments: Box<[StagedTermExpr]>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TermExpr {
    BoundVariable(BoundVariableIndex),
    ApplyOperation {
        operation: OperationSymbolId,
        arguments: Box<[TermExpr]>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedPropositionTermParameter {
    pub display_name: Option<Box<str>>,
    pub value_space: StagedTheoryValueSpaceExpr,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PropositionTermParameter {
    pub display_name: Option<Box<str>>,
    pub value_space: TheoryValueSpaceExpr,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StagedPropositionExpr {
    True,
    False,
    Equal {
        left: StagedTermExpr,
        right: StagedTermExpr,
    },
    And {
        left: Box<StagedPropositionExpr>,
        right: Box<StagedPropositionExpr>,
    },
    Or {
        left: Box<StagedPropositionExpr>,
        right: Box<StagedPropositionExpr>,
    },
    Implies {
        premise: Box<StagedPropositionExpr>,
        conclusion: Box<StagedPropositionExpr>,
    },
    Iff {
        left: Box<StagedPropositionExpr>,
        right: Box<StagedPropositionExpr>,
    },
    ForAll {
        variables: Box<[StagedPropositionTermParameter]>,
        body: Box<StagedPropositionExpr>,
    },
    Exists {
        variables: Box<[StagedPropositionTermParameter]>,
        body: Box<StagedPropositionExpr>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PropositionExpr {
    True,
    False,
    Equal {
        left: TermExpr,
        right: TermExpr,
    },
    And {
        left: Box<PropositionExpr>,
        right: Box<PropositionExpr>,
    },
    Or {
        left: Box<PropositionExpr>,
        right: Box<PropositionExpr>,
    },
    Implies {
        premise: Box<PropositionExpr>,
        conclusion: Box<PropositionExpr>,
    },
    Iff {
        left: Box<PropositionExpr>,
        right: Box<PropositionExpr>,
    },
    ForAll {
        variables: Box<[PropositionTermParameter]>,
        body: Box<PropositionExpr>,
    },
    Exists {
        variables: Box<[PropositionTermParameter]>,
        body: Box<PropositionExpr>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SemanticDependency {
    TheorySort(TheorySortId),
    Operation(OperationSymbolId),
    Theory(AlgebraicTheoryId),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedProposition {
    pub ordinal: PropositionOrdinal,
    pub expression: StagedPropositionExpr,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposition {
    pub id: PropositionId,
    pub theory: AlgebraicTheoryId,
    pub declaration_key: StableDeclarationKey,
    pub content_fingerprint: StableSemanticContentFingerprint,
    pub ordinal: PropositionOrdinal,
    pub expression: PropositionExpr,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum LawEvidenceDisposition {
    DeferredToModelEvidence,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedLaw {
    pub ordinal: LawOrdinal,
    pub display_name: Option<Box<str>>,
    pub proposition: PropositionOrdinal,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Law {
    pub id: LawId,
    pub theory: AlgebraicTheoryId,
    pub declaration_key: StableDeclarationKey,
    pub content_fingerprint: StableSemanticContentFingerprint,
    pub ordinal: LawOrdinal,
    pub display_name: Option<Box<str>>,
    pub proposition: PropositionId,
    pub evidence: LawEvidenceDisposition,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedAlgebraicTheory {
    pub source_artifact: StableSourceArtifactKey,
    pub qualified_name: StructuredName,
    pub display_name: Option<Box<str>>,
    pub universe_parameters: Box<[StagedUniverseParameter]>,
    pub sorts: Box<[StagedTheorySort]>,
    pub operations: Box<[StagedOperationSymbol]>,
    pub propositions: Box<[StagedProposition]>,
    pub laws: Box<[StagedLaw]>,
}

#[derive(Clone, Debug)]
pub struct StagedAlgebraicTheoryBuilder {
    source_artifact: StableSourceArtifactKey,
    qualified_name: StructuredName,
    display_name: Option<Box<str>>,
    universe_parameters: Vec<StagedUniverseParameter>,
    sorts: Vec<StagedTheorySort>,
    operations: Vec<StagedOperationSymbol>,
    propositions: Vec<StagedProposition>,
    laws: Vec<StagedLaw>,
}

impl StagedAlgebraicTheoryBuilder {
    pub fn new(
        source_artifact: StableSourceArtifactKey,
        qualified_name: StructuredName,
        display_name: Option<Box<str>>,
    ) -> Self {
        Self {
            source_artifact,
            qualified_name,
            display_name,
            universe_parameters: Vec::new(),
            sorts: Vec::new(),
            operations: Vec::new(),
            propositions: Vec::new(),
            laws: Vec::new(),
        }
    }

    pub fn stage_universe_parameter(&mut self, value: StagedUniverseParameter) {
        self.universe_parameters.push(value);
    }

    pub fn stage_sort(&mut self, value: StagedTheorySort) {
        self.sorts.push(value);
    }

    pub fn stage_operation(&mut self, value: StagedOperationSymbol) {
        self.operations.push(value);
    }

    pub fn stage_proposition(&mut self, value: StagedProposition) {
        self.propositions.push(value);
    }

    pub fn stage_law(&mut self, value: StagedLaw) {
        self.laws.push(value);
    }

    pub fn finish(self) -> StagedAlgebraicTheory {
        StagedAlgebraicTheory {
            source_artifact: self.source_artifact,
            qualified_name: self.qualified_name,
            display_name: self.display_name,
            universe_parameters: self.universe_parameters.into_boxed_slice(),
            sorts: self.sorts.into_boxed_slice(),
            operations: self.operations.into_boxed_slice(),
            propositions: self.propositions.into_boxed_slice(),
            laws: self.laws.into_boxed_slice(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlgebraicTheory {
    pub id: AlgebraicTheoryId,
    pub declaration_key: StableDeclarationKey,
    pub content_fingerprint: StableSemanticContentFingerprint,
    pub source_artifact: StableSourceArtifactKey,
    pub qualified_name: StructuredName,
    pub display_name: Option<Box<str>>,
    pub universe_parameters: Box<[UniverseParameterId]>,
    pub sorts: Box<[TheorySortId]>,
    pub operations: Box<[OperationSymbolId]>,
    pub propositions: Box<[PropositionId]>,
    pub laws: Box<[LawId]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlgebraicTheoryBundle {
    pub theory: AlgebraicTheory,
    pub universe_parameters: Box<[UniverseParameter]>,
    pub sorts: Box<[TheorySort]>,
    pub operations: Box<[OperationSymbol]>,
    pub propositions: Box<[Proposition]>,
    pub laws: Box<[Law]>,
    pub canonical_theory_bytes: Box<[u8]>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypedSemanticEdges {
    pub theory_has_sort: Box<[(AlgebraicTheoryId, TheorySortId)]>,
    pub theory_has_operation: Box<[(AlgebraicTheoryId, OperationSymbolId)]>,
    pub theory_has_law: Box<[(AlgebraicTheoryId, LawId)]>,
    pub law_states_proposition: Box<[(LawId, PropositionId)]>,
    pub proposition_direct_dependencies: Box<[(PropositionId, Box<[SemanticDependency]>)]>,
    pub proposition_dependency_closure: Box<[(PropositionId, Box<[SemanticDependency]>)]>,
}
