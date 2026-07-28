# MasterGraph Schema v1

Status: **normative schema design; implementation incomplete**  
Depends on: [Loom Semantic Charter v1](semantic-charter-v1.md)  
Version: 1

MasterGraph is Loom's target-independent semantic knowledge graph. It records
what value spaces, morphisms, theories, propositions, models, and evidence
mean, together with where imported knowledge came from. It does not record how
a selected target stores or executes them.

The current `tools/master_graph_types` crate is a placeholder: its node model
is `MasterGraphNode::Dummy` and its graph alias is `()`. The declarations below
are therefore a normative destination, not a claim that Schema v1 has already
been implemented.

## 1. Identity model

MasterGraph uses one typed local ID per semantic category:

```rust
ValueSpaceId
ValueSpaceConstructorId
SortParameterId
UniverseParameterId

MorphismId
MorphismSchemaId

AlgebraicTheoryId
OperationSymbolId
RelationSymbolId
LawId

ModelId
EvidenceId
PropositionId

ImportDeclarationId
ImportProvenanceId
```

There is no universal Loom-level `TypeId`. A local ID is an arena reference
valid only inside one graph snapshot; it is not a stable serialized identity.

Every persisted entity also has a stable semantic key:

```rust
pub struct StableSemanticKey {
    pub schema_version: u32,
    pub domain: SemanticIdentityDomain,
    pub canonical_name: Box<str>,
    pub content_fingerprint: StableSemanticFingerprint,
}
```

The canonical fingerprint includes only normalized, context-free semantic
content. It excludes arena indices, insertion order, source spans, process
hashes, pointers, filesystem locations, target layouts, and timestamps.
References in canonical content are written using the referenced entity's
stable semantic key, never its local ID.

Two entities with equal machine layouts are not thereby semantically equal.
Two imported declarations with equal surface names are not equal unless their
qualified provenance and normalized semantic content agree.

## 2. Cross-cutting classifications

These dimensions are independent metadata rather than one overloaded status:

```rust
pub enum RuntimeReifiability {
    Never,
    AfterConcreteInstantiation,
    ConcreteRuntimeValue,
}

pub enum EvidenceDisposition {
    NotEvidence,
    StaticErased,
    RuntimeDictionaryEligible,
}

pub enum ImportSupport {
    Executable,
    SemanticOnly,
    Unsupported {
        reason: UnsupportedSemanticReason,
    },
}

pub struct SemanticEligibility {
    pub runtime_reifiability: RuntimeReifiability,
    pub evidence_disposition: EvidenceDisposition,
    pub import_support: ImportSupport,
}
```

Examples:

| Entity | Reifiability | Evidence disposition | Typical import support |
| --- | --- | --- | --- |
| algebraic theory | `Never` | `NotEvidence` | `SemanticOnly` or `Executable` |
| law proposition | `Never` | `StaticErased` | `SemanticOnly` |
| `Vector<A>` | `AfterConcreteInstantiation` | `NotEvidence` | `Executable` |
| `Vector<I64>` | `ConcreteRuntimeValue` | `NotEvidence` | `Executable` |
| static model evidence | `Never` | `StaticErased` | `Executable` |
| requested dynamic model | `ConcreteRuntimeValue` after materialization | `RuntimeDictionaryEligible` | `Executable` |

`Executable` means that a supported concrete instantiation can enter the
compiler. It does not imply that every parameterized application is currently
lowerable.

## 3. Universes and value-space expressions

Universe metadata distinguishes imported declarations without becoming
runtime data:

```rust
pub enum UniverseExpr {
    Zero,
    Parameter(UniverseParameterId),
    Successor(Box<UniverseExpr>),
    Maximum(Box<[UniverseExpr]>),
}

pub struct UniverseParameter {
    pub id: UniverseParameterId,
    pub name: Box<str>,
    pub ordinal: u16,
}
```

Schema v1 separates propositions from value-space sorts. Lean `Prop` imports
to the proposition/evidence domain. Lean `Type u` supplies universe metadata
for a value-space parameter. An unresolved universe expression is legal
semantic metadata but is not a physical runtime value.

Value-space expressions are target-independent:

```rust
pub enum ValueSpaceExpr {
    Concrete(ValueSpaceId),
    Parameter(SortParameterId),

    Apply {
        constructor: ValueSpaceConstructorId,
        arguments: Box<[ValueSpaceExpr]>,
    },

    Product(Box<[ValueSpaceExpr]>),
    Coproduct(Box<[ValueSpaceExpr]>),

    Exponential {
        domain: Box<ValueSpaceExpr>,
        codomain: Box<ValueSpaceExpr>,
    },

    Unit,
}
```

```rust
pub struct ValueSpace {
    pub id: ValueSpaceId,
    pub stable_key: StableSemanticKey,
    pub name: Box<str>,
    pub universe: UniverseExpr,
    pub eligibility: SemanticEligibility,
    pub provenance: Option<ImportProvenanceId>,
}

pub struct SortParameter {
    pub id: SortParameterId,
    pub name: Box<str>,
    pub ordinal: u16,
    pub universe: UniverseExpr,
}

pub struct ValueSpaceConstructor {
    pub id: ValueSpaceConstructorId,
    pub stable_key: StableSemanticKey,
    pub name: Box<str>,
    pub parameters: Box<[SortParameterId]>,
    pub result_universe: UniverseExpr,
    pub eligibility: SemanticEligibility,
    pub provenance: Option<ImportProvenanceId>,
}
```

A constructor application is not a functor. Functorial action, when present,
is a separately registered morphism schema plus laws and evidence.

## 4. Morphisms and morphism schemas

A concrete morphism has a concrete semantic domain and codomain:

```rust
pub struct Morphism {
    pub id: MorphismId,
    pub stable_key: StableSemanticKey,
    pub name: Box<str>,
    pub domain: ValueSpaceExpr,
    pub codomain: ValueSpaceExpr,
    pub eligibility: SemanticEligibility,
    pub provenance: Option<ImportProvenanceId>,
}
```

A morphism schema may remain parameterized:

```rust
pub struct MorphismSchema {
    pub id: MorphismSchemaId,
    pub stable_key: StableSemanticKey,
    pub name: Box<str>,
    pub sort_parameters: Box<[SortParameterId]>,
    pub domain: ValueSpaceExpr,
    pub codomain: ValueSpaceExpr,
    pub constraints: Box<[TheoryRequirement]>,
    pub provenance: Option<ImportProvenanceId>,
}
```

MasterGraph records semantic signatures. `DefId`, callable ABI signatures,
register assignments, closure layouts, and LIR function identities belong to
compilation-session mappings outside this schema.

## 5. Terms, relations, and propositions

Laws require semantic terms, not runtime Boolean closures:

```rust
pub struct LawVariable {
    pub name: Box<str>,
    pub ordinal: u16,
    pub value_space: ValueSpaceExpr,
}

pub enum TermExpr {
    Variable { ordinal: u16 },
    ApplyOperation {
        operation: OperationSymbolId,
        arguments: Box<[TermExpr]>,
    },
    ApplyMorphism {
        morphism: MorphismId,
        arguments: Box<[TermExpr]>,
    },
}

pub enum PropositionExpr {
    Equal { left: TermExpr, right: TermExpr },
    Relation {
        relation: RelationSymbolId,
        arguments: Box<[TermExpr]>,
    },
    And(Box<[PropositionExpr]>),
    Implies {
        premise: Box<PropositionExpr>,
        conclusion: Box<PropositionExpr>,
    },
    ForAll {
        variables: Box<[LawVariable]>,
        body: Box<PropositionExpr>,
    },
}

pub struct Proposition {
    pub id: PropositionId,
    pub stable_key: StableSemanticKey,
    pub expression: PropositionExpr,
    pub dependencies: Box<[PropositionId]>,
    pub provenance: Option<ImportProvenanceId>,
}
```

Schema v1 does not claim a complete dependent term language. An imported term
outside this normalized subset receives `SemanticOnly` or `Unsupported`
without being approximated as an executable predicate.

## 6. Algebraic theories

```rust
pub struct AlgebraicTheory {
    pub id: AlgebraicTheoryId,
    pub stable_key: StableSemanticKey,
    pub name: Box<str>,
    pub universe_parameters: Box<[UniverseParameterId]>,
    pub sort_parameters: Box<[SortParameterId]>,
    pub operations: Box<[OperationSymbolId]>,
    pub relations: Box<[RelationSymbolId]>,
    pub laws: Box<[LawId]>,
    pub eligibility: SemanticEligibility,
    pub provenance: Option<ImportProvenanceId>,
}

pub struct OperationSymbol {
    pub id: OperationSymbolId,
    pub stable_key: StableSemanticKey,
    pub theory: AlgebraicTheoryId,
    pub ordinal: u16,
    pub name: Box<str>,
    pub domain: ValueSpaceExpr,
    pub codomain: ValueSpaceExpr,
}

pub struct RelationSymbol {
    pub id: RelationSymbolId,
    pub stable_key: StableSemanticKey,
    pub theory: AlgebraicTheoryId,
    pub ordinal: u16,
    pub name: Box<str>,
    pub arguments: Box<[ValueSpaceExpr]>,
}

pub struct Law {
    pub id: LawId,
    pub stable_key: StableSemanticKey,
    pub theory: AlgebraicTheoryId,
    pub ordinal: u16,
    pub name: Box<str>,
    pub quantified_context: Box<[LawVariable]>,
    pub proposition: PropositionId,
}
```

Operation, relation, and law ordinals are stable within the normalized theory
record and participate in its fingerprint. A theory transaction rejects
duplicate ordinals, dangling references, or a law whose free parameters are
not declared by the theory.

## 7. Models

```rust
pub struct SortInterpretation {
    pub parameter: SortParameterId,
    pub value_space: ValueSpaceExpr,
}

pub enum OperationInterpretationTarget {
    Morphism(MorphismId),
    MorphismSchemaApplication {
        schema: MorphismSchemaId,
        arguments: Box<[ValueSpaceExpr]>,
    },
}

pub struct OperationInterpretation {
    pub symbol: OperationSymbolId,
    pub target: OperationInterpretationTarget,
}

pub struct RelationInterpretation {
    pub symbol: RelationSymbolId,
    pub proposition_family: PropositionId,
}

pub struct LawEvidenceBinding {
    pub law: LawId,
    pub evidence: EvidenceId,
}

pub struct AlgebraicModel {
    pub id: ModelId,
    pub stable_key: StableSemanticKey,
    pub name: Box<str>,
    pub theory: AlgebraicTheoryId,
    pub sort_interpretations: Box<[SortInterpretation]>,
    pub operation_interpretations: Box<[OperationInterpretation]>,
    pub relation_interpretations: Box<[RelationInterpretation]>,
    pub law_evidence: Box<[LawEvidenceBinding]>,
    pub canonical_for_implicit_resolution: bool,
    pub eligibility: SemanticEligibility,
    pub provenance: Option<ImportProvenanceId>,
}
```

A model is admitted only when:

1. it interprets every theory sort exactly once;
2. it maps every operation exactly once with a compatible substituted
   signature;
3. it maps every required relation exactly once;
4. it binds evidence for every law exactly once;
5. each evidence record proves the law's proposition under the same model;
6. no ambiguous or extra mapping remains.

Implicit model resolution is valid only when one eligible canonical model
matches. Named model selection remains explicit and deterministic.

## 8. Evidence

Schema v1 preserves the trust categories already used by the compiler:

```rust
pub enum EvidenceStatus {
    FormallyVerified,
    CertificateChecked,
    TrustedBuiltin,
    TestedOnly,
    Assumed,
}

pub struct EvidenceCheckerIdentity {
    pub checker_domain: Box<str>,
    pub checker_version: Box<str>,
    pub contract_fingerprint: StableSemanticFingerprint,
}

pub struct Evidence {
    pub id: EvidenceId,
    pub stable_key: StableSemanticKey,
    pub proposition: PropositionId,
    pub model: Option<ModelId>,
    pub status: EvidenceStatus,
    pub checker: Option<EvidenceCheckerIdentity>,
    pub certificate_fingerprint: Option<StableSemanticFingerprint>,
    pub disposition: EvidenceDisposition,
    pub provenance: Option<ImportProvenanceId>,
}
```

An imported theorem declaration records what the source asserts and its source
provenance. It does not automatically become `CertificateChecked` or
`FormallyVerified` by Loom. Those statuses require the identified checker to
validate the corresponding proof or certificate under a recorded contract.

Static evidence is erased before physical planning. If a program explicitly
requests dynamic evidence, a separate compiler transaction derives a runtime
dictionary schema. The dictionary's physical representation and ownership
plan are not MasterGraph entities.

## 9. Import provenance

```rust
pub enum ImportEcosystem {
    Lean4,
    Loom,
    Other(Box<str>),
}

pub struct ImportDeclaration {
    pub id: ImportDeclarationId,
    pub ecosystem: ImportEcosystem,
    pub qualified_name: Box<str>,
    pub module_name: Box<str>,
    pub source_version: Box<str>,
    pub normalized_declaration_fingerprint: StableSemanticFingerprint,
    pub direct_dependencies: Box<[ImportDeclarationId]>,
    pub support: ImportSupport,
}

pub struct ImportProvenance {
    pub id: ImportProvenanceId,
    pub declaration: ImportDeclarationId,
    pub source_content_fingerprint: StableSemanticFingerprint,
    pub importer_identity: Box<str>,
    pub importer_version: Box<str>,
    pub normalization_contract: StableSemanticFingerprint,
}
```

Absolute local paths and wall-clock timestamps are diagnostic attempt data,
not semantic provenance. Incremental import identity is derived from the
normalized declaration, its semantic dependencies, the source version, and
the normalization contract.

For the first Lean pilot, `Semigroup`, `Monoid`, and `Group` are the target
corpus. `Functor` is deferred until category and universe handling has a
reviewed schema.

## 10. Typed edges

Implementations may store normalized records directly, but graph traversal
must expose explicit typed edges:

```text
ConstructorHasParameter
ConstructorProducesValueSpace

MorphismHasDomain
MorphismHasCodomain
SchemaHasSortParameter

TheoryHasSort
TheoryHasOperation
TheoryHasRelation
TheoryHasLaw

LawStatesProposition
PropositionDependsOn

ModelInterpretsTheory
ModelMapsSort
ModelMapsOperation
ModelMapsRelation
ModelDischargesLaw

EvidenceProvesProposition
EvidenceSupportsModel

ImportedFromDeclaration
ImportedFromModule
DeclarationDependsOn
```

Generic string-labelled edges are not authoritative. Unknown edge variants
must fail schema validation rather than being accepted with an unreviewed
meaning.

## 11. Transaction and validation boundary

A MasterGraph update is prepared and validated off to the side, then committed
atomically. Validation includes:

- stable-key recomputation;
- local-ID and stable-key reference integrity;
- canonical sequence ordering;
- duplicate and ambiguity checks;
- theory/model totality;
- proposition variable scoping;
- provenance and dependency closure;
- independent eligibility classifications;
- absence of forbidden physical entities.

A failed import or declaration registration leaves the graph root, stable-key
index, provenance index, and dependency graph unchanged. Incremental imports
may reuse a prior entity only when its stable semantic key and complete
normalized dependency identity match.

## 12. Explicit exclusions

The following must not enter MasterGraph Schema v1:

```text
RepresentationId
LirType
ValueId
BlockId
LirFunctionId
DefId as a persisted semantic identity
ABI register or stack assignments
physical field offsets
size, alignment, or stride
ownership atoms or BorrowRoot values
CleanupSet obligations
Retain/Release actions
Cranelift entities
raw pointers
target feature flags
process-local cache keys
```

The compiler may maintain target- and session-local mappings from stable
MasterGraph keys to `StructureId`, `DefId`, representation plans, and generated
code. Those mappings must not be serialized back as semantic truth.

## 13. Schema evolution

Schema changes require:

1. a schema-version increment when canonical identity or validation changes;
2. an explicit migration or rejection policy;
3. updated semantic requirements and conformance status;
4. deterministic round-trip and tampering tests once implemented.

Schema v1 must not be inferred retroactively from the placeholder
`master_graph_types` crate or from archived design conversations.

