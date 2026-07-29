# MasterGraph Storage and Transaction Contract v1.2

Status: **normative architecture decision; implementation planned**

MasterGraph semantic authority is an immutable, arena-backed, typed snapshot.
All updates pass through staged transactions. Salsa may later accelerate
derived computations, but neither Salsa nor a generic ECS owns persisted
semantic identity.

## 1. Authoritative snapshot

```rust
pub struct MasterGraphSnapshot {
    pub schema_version: MasterGraphSchemaVersion,
    pub semantic_root: StableMasterGraphRoot,

    pub value_spaces: PrimaryMap<ValueSpaceId, ValueSpace>,
    pub constructors: PrimaryMap<ValueSpaceConstructorId, ValueSpaceConstructor>,
    pub universe_parameters: PrimaryMap<UniverseParameterId, UniverseParameter>,
    pub value_space_parameters:
        PrimaryMap<ValueSpaceParameterId, ValueSpaceParameter>,
    pub morphisms: PrimaryMap<MorphismId, Morphism>,
    pub morphism_schemas: PrimaryMap<MorphismSchemaId, MorphismSchema>,
    pub effect_signatures: PrimaryMap<EffectSignatureId, EffectSignature>,
    pub failure_signatures: PrimaryMap<FailureSignatureId, FailureSignature>,

    pub theories: PrimaryMap<AlgebraicTheoryId, AlgebraicTheory>,
    pub theory_parameters: PrimaryMap<TheoryParameterId, TheoryParameter>,
    pub theory_sorts: PrimaryMap<TheorySortId, TheorySort>,
    pub operations: PrimaryMap<OperationSymbolId, OperationSymbol>,
    pub relations: PrimaryMap<RelationSymbolId, RelationSymbol>,
    pub propositions: PrimaryMap<PropositionId, Proposition>,
    pub proposition_families:
        PrimaryMap<PropositionFamilyId, PropositionFamily>,
    pub decision_procedures:
        PrimaryMap<DecisionProcedureSchemaId, DecisionProcedureSchema>,
    pub laws: PrimaryMap<LawId, Law>,
    pub theory_morphisms: PrimaryMap<TheoryMorphismId, TheoryMorphism>,
    pub theory_extensions: PrimaryMap<TheoryExtensionId, TheoryExtension>,

    pub models: PrimaryMap<ModelId, AlgebraicModel>,
    pub model_homomorphisms: PrimaryMap<ModelHomomorphismId, ModelHomomorphism>,
    pub value_space_isomorphisms:
        PrimaryMap<ValueSpaceIsomorphismId, ValueSpaceIsomorphism>,
    pub model_isomorphisms: PrimaryMap<ModelIsomorphismId, ModelIsomorphism>,
    pub theory_isomorphisms: PrimaryMap<TheoryIsomorphismId, TheoryIsomorphism>,
    pub evidence: PrimaryMap<EvidenceId, Evidence>,
    pub evidence_schemas: PrimaryMap<EvidenceSchemaId, EvidenceSchema>,

    pub declaration_groups:
        PrimaryMap<SemanticDeclarationGroupId, SemanticDeclarationGroup>,
    pub import_declarations: PrimaryMap<ImportDeclarationId, ImportDeclaration>,
    pub extraction_records:
        PrimaryMap<ImportDeclarationId, SemanticExtractionRecord>,
    pub provenance: PrimaryMap<ImportProvenanceId, ImportProvenance>,

    pub declaration_index: StableDeclarationKeyIndex,
    pub content_index: SemanticContentFingerprintIndex,
    pub typed_edges: TypedSemanticEdges,
}
```

`CompilerSupportRecord` and `ResolutionPolicyRecord` are explicitly external,
versioned overlays keyed by stable declaration identity. They do not enter the
semantic root. `SemanticEqualityWitness` values live in the typed equality-edge
store and are authoritative there rather than duplicated in a primary arena.

The schema-coverage validator requires every persistent `*Id` category to have
exactly one authoritative arena, authoritative typed-edge store, derived index,
or explicitly external overlay store. An ID category that exists only in prose
rejects snapshot sealing.

Dense typed IDs are fast category-safe references inside one snapshot. They
are not serialized as cross-snapshot identity and need not retain the same
numeric value after a commit.

```text
local arena ID
    snapshot-local execution reference

stable declaration key
    qualified declaration and structured provenance identity

semantic-content fingerprint
    normalized mathematical content identity

semantic equality witness
    explicit relation between distinct declarations or expressions
```

Readers hold `Arc<MasterGraphSnapshot>`. A store may atomically replace its
current `Arc` after a successful commit. Old readers finish against the old
snapshot without observing a partially updated graph.

## 2. Staged transactions

The active snapshot is never mutated in place:

```rust
pub struct MasterGraphTransaction {
    pub base: Arc<MasterGraphSnapshot>,
    pub staged_declaration_groups: Vec<StagedDeclarationGroup>,
    pub staged_value_spaces: Vec<StagedValueSpace>,
    pub staged_morphisms: Vec<StagedMorphism>,
    pub staged_theories: Vec<StagedTheory>,
    pub staged_propositions: Vec<StagedProposition>,
    pub staged_models: Vec<StagedModel>,
    pub staged_evidence: Vec<StagedEvidence>,
    pub staged_imports: Vec<StagedImportRecord>,
    pub diagnostics: Vec<SemanticDiagnostic>,
}
```

Lifecycle:

```text
Open
  -> Normalize
  -> ResolveReferences
  -> ValidateLocally
  -> ValidateGlobally
  -> Canonicalize
  -> Seal
  -> IndependentlyValidate
  -> Commit

Any error -> Aborted
```

An aborted transaction leaves the previous snapshot, roots, indexes, and
published support overlays unchanged.

## 3. Ordered validation passes

### 3.1 Canonical structure

- every sequence declares ordered/set/multiset semantics;
- binary product, coproduct, and conjunction association is preserved;
- universe expressions contain no unresolved metavariables;
- declaration bundles use owner-relative member ordinals;
- dependency strongly connected components are condensed before hashing;
- model certification cannot feed back into `ModelCore` identity;
- exact values and semantic hash writers use canonical encodings;
- every enum/option has a tag and every sequence has a length boundary.

### 3.2 Reference integrity

- every staged local reference resolves;
- every base-snapshot reference exists;
- no persisted reference contains another snapshot's local arena ID;
- declaration-group internal references use member ordinals;
- declaration groups form an acyclic external dependency graph.

### 3.3 Binders and propositions

- every proposition is closed;
- every local/de Bruijn variable is in scope;
- every operation and relation belongs to the referenced theory or extension;
- computed direct dependencies equal the canonical dependency set.

### 3.4 Theories

- parameter, sort, operation, relation, law, and extension ordinals are unique;
- operation arities and theory expressions are well formed;
- theory morphism maps are total and signature-compatible;
- extension inclusions run `parent -> child`, with contravariant model reducts;
- every inheritance diamond induces coherent shared-ancestor mappings;
- theory extensions preserve parent origins;
- flattened inherited views are derived and never authoritative.

### 3.5 Models and structure-preserving maps

- every theory sort has exactly one interpretation;
- every operation and relation is mapped exactly once;
- all substituted signatures match;
- every law has proposition-compatible evidence;
- model-homomorphism maps have exact source/target models;
- every operation/relation preservation claim has accepted evidence;
- no extra or ambiguous mapping exists.

### 3.6 Evidence

- proposition and model identities match;
- checker identity and environment fingerprint are complete;
- transitive assumption dependencies are canonical and explicit;
- proof evidence remains runtime-erased;
- runtime dictionary eligibility belongs to a model dispatch interface.

### 3.7 Provenance and support overlays

- source artifact identity is structured and contains no local path;
- normalized declaration fingerprints reproduce exactly;
- dependency closure is complete;
- compiler support and resolution policy are excluded from semantic identity.

### 3.8 Forbidden physical data

Reject any semantic snapshot containing representation IDs, LIR values or
blocks, ownership atoms, cleanup obligations, ABI locations, field offsets,
raw pointers, Cranelift entities, target layouts, or process-local query IDs.

## 4. Sealing and publication

Only after validation:

1. allocate final snapshot-local typed IDs;
2. rewrite staged references into those final IDs;
3. build declaration, content, provenance, and typed-edge indexes;
4. compute the domain-separated snapshot semantic root;
5. independently validate the sealed snapshot;
6. atomically publish the new immutable root.

The independent validator reconstructs all canonical indexes and roots from
authoritative records rather than trusting transaction-produced summaries.

Snapshot persistence may later use deterministic serialization or an
append-only content-addressed store. An external database is not required by
the v1 in-memory object model.

## 5. Optional Salsa query layer

Salsa may later provide incremental, memoized computation for:

```text
Lean source artifact -> parsed declarations
parsed declarations -> normalized Lean IR
normalized Lean IR -> prepared MasterGraph delta
snapshot -> proposition dependency closure
snapshot -> theory-extension closure
snapshot -> eligible models and diagnostics
```

The identity firewall is absolute:

```text
Salsa input, tracked, and interned IDs
    are process-local query identities
    and never enter persisted MasterGraph records.
```

A Salsa query may produce a `PreparedMasterGraphDelta`. The ordinary non-Salsa
transaction validator must accept that delta before publication. MasterGraph
v1 should be implemented and tested without Salsa first; incremental queries
are layered on only after snapshot and transaction invariants are stable.

## 6. No generic ECS authority

A generic entity-component-system framework is not the MasterGraph object
model. MasterGraph entities are validated semantic records with fixed
categories and cross-entity invariants, not mutable component bags.

Data-oriented techniques remain available within the snapshot:

- dense typed arenas;
- secondary side tables;
- structure-of-arrays indexes;
- read-only parallel analyses;
- query-oriented derived caches.

They may be introduced when profiling justifies them, without changing the
semantic authority or transaction boundary.

## 7. Initial implementation sequence

```text
MG1  immutable typed arenas and stable identity indexes
MG2  staged transactions and local validation
MG3  global theory/model/proposition validation
MG4  deterministic snapshot serialization and round-trip checking
MG5  controlled normalized Lean fixtures
MG6  Semigroup/Monoid fixture extraction transactions
MG7  optional Salsa parse/normalize/query layer
MG8  exact Mathlib Semigroup reality check
```

No step authorizes source-syntax changes, physical representation planning, or
direct Salsa publication into MasterGraph.
