# Semantic Kernel v1 Conformance Audit

Status: **implementation audit at commit `358ad94`**  
Normative source: [Semantic Kernel Specification v1](semantic-specification-v1.md)  
Schema source: [MasterGraph Schema v1](mastergraph-schema-v1.md)

This audit separates normative semantics from current implementation. It is
not a feature roadmap disguised as a compliance report.

Allowed dispositions are:

```text
Implemented
Partially implemented
Planned
Rejected/superseded
```

“Implemented” means the requirement's current bounded scope has executable
source and focused tests in this repository. It does not prove the complete
compiler correct. “Partially implemented” names the implemented subset and the
remaining semantic gap. “Planned” means no conforming implementation exists.

## 1. Audit baseline

The audit uses the semantic worktree's base commit `358ad94`. Relevant
historical milestones include:

| Commit | Implemented boundary |
| --- | --- |
| `f0ea02d` | static algebraic evidence resolution |
| `a86d998` | evidence quality policies |
| `12bcfea` | runtime algebraic dictionary dispatch |
| `4c7d5c8` | owned stack and heap dictionaries |
| `f9ae141` | semantic ABI and callable lowering |
| `9c29adf` | ownership planning and validation |
| `6e5d987` | represented sums and ownership |
| `dde011f` | native `CatFix` lowering |
| `11ed310` | language-level `Vector<I64>` carrier |
| `4983769` | native consumed `Vector<I64>` traversal |
| `343065d` | certified live vector fusion |

The isolated compiler worktree also contains `2985ff8` and `658d754` for
classifier-derived generic vector layouts and direct-product vector coverage.
Those commits are not ancestors of this audit baseline, so their behavior is
not counted as merged conformance.

## 2. Major implementation boundaries

### MasterGraph is not implemented

[`tools/master_graph_types/src/lib.rs`](../../tools/master_graph_types/src/lib.rs)
contains typed placeholders but defines `Graph = ()` and
`MasterGraphNode::Dummy`. Compiler files that mention a richer MasterGraph are
not exported by [`src/compiler/mod.rs`](../../src/compiler/mod.rs). Schema v1
is therefore wholly normative; no current source is treated as a conforming
MasterGraph transaction engine.

### Algebraic evidence is implemented in a compiler-local registry

[`src/compiler/evidence.rs`](../../src/compiler/evidence.rs) implements theory,
model, evidence-quality, unique-resolution, specialization, and static-erasure
mechanisms. Its `TheoryLaw` stores only a stable theorem name, not the quantified
proposition required by Schema v1. The implementation is strong compiler
precedent but not a complete semantic knowledge graph.

### Dynamic evidence is represented physically

[`src/pcg/dictionary.rs`](../../src/pcg/dictionary.rs),
[`src/compiler/dictionary.rs`](../../src/compiler/dictionary.rs), and the LIR
ownership validators implement immutable runtime dictionaries, exact callable
projection, storage-specific cleanup, and descriptor-backed drop behavior.
This conforms to the static/dynamic evidence distinction while remaining
outside MasterGraph.

### The compiler phase chain is real but not uniformly sealed

`SurfaceGraph`, `BoundGraph`, `CatGraph`, and `MonoCatModule` are separate Rust
representations. Categorical elaboration and SSA lowering have explicit entry
points. Some boundary invariants remain established by later analysis or test
fixtures rather than a single validated wrapper type; most notably,
[`src/compiler/monomorphization.rs`](../../src/compiler/monomorphization.rs)
can initially leave definition signatures absent for later semantic analysis.

### Lean import is a stub

[`tools/lean_transpiler/src/lib.rs`](../../tools/lean_transpiler/src/lib.rs)
contains only placeholder generated-structure types. It has no declaration IR,
universe normalization, proposition import, provenance, transaction, or
incremental fingerprint implementation.

## 3. Charter invariant conformance

| Charter invariant | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-CHARTER-VALUE-SPACE-001` | Partially implemented | `StructureGraph`, categorical signatures, and representation IDs are distinct compiler concepts, but there is no implemented MasterGraph value-space ontology. |
| `SEM-CHARTER-MASTERGRAPH-001` | Planned | The current MasterGraph types crate is a placeholder. Target-independent Schema v1 nodes, typed edges, stable keys, and validation are not implemented. |
| `SEM-CHARTER-CONSTRUCTOR-001` | Implemented | Collection carrier identity and the separately registered vector functor model demonstrate that parameterized carrier construction does not imply functor evidence. General constructor schema support remains narrower than the charter. |
| `SEM-CHARTER-LAW-001` | Partially implemented | `TheoryLaw` is explicitly non-runtime and per-law evidence is checked, but quantified proposition terms are not represented. |
| `SEM-CHARTER-MODEL-001` | Partially implemented | The compiler-local evidence registry checks total sort/operation/status counts and signatures. Schema v1 relations and proposition-substituted evidence are absent. |
| `SEM-CHARTER-EVIDENCE-001` | Partially implemented | Static versus runtime evidence has executable support. The independent `RuntimeReifiability`, `EvidenceDisposition`, and `ImportSupport` metadata model is not implemented. |
| `SEM-CHARTER-EVIDENCE-ERASURE-001` | Implemented | Static evidence erasure and its reject-on-leftover validator are implemented; explicitly dynamic evidence follows the separate dictionary path. |
| `SEM-CHARTER-PARAMETERIZATION-001` | Partially implemented | `CatGraph` precedes monomorphization and physical planning, but does not yet carry the complete parameterized value-space schema. |
| `SEM-CHARTER-MONOMORPHIZATION-001` | Partially implemented | A distinct `MonoCatModule` and fail-closed representation classifier exist. One sealed validator does not yet establish every Schema v1 concreteness rule at module construction. |
| `SEM-CHARTER-REPRESENTATION-001` | Implemented | Semantic callable/carrier identities remain distinct from target-specific representation IDs, layouts, and ABIs throughout current lowering. |
| `SEM-CHARTER-OWNERSHIP-001` | Implemented | Ownership atoms, cleanup sets, borrow roots, RC actions, and drop glue live in compiler/LIR state rather than the semantic structure graph. |
| `SEM-CHARTER-FAIL-CLOSED-001` | Partially implemented | Evidence, representation, ownership, optimization, and backend boundaries fail closed. MasterGraph/import boundaries are not available to validate. |
| `SEM-CHARTER-IMPORT-001` | Planned | Imported semantic knowledge and executable eligibility have no implemented independent statuses. |

## 4. Requirement-by-requirement conformance

### Semantic universes and value spaces

| Requirement | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-VALUE-SPACE-001` | Partially implemented | [`src/structure_graph.rs`](../../src/structure_graph.rs) separates `StructureId` and concrete structure shapes from later representation IDs. It does not implement stable MasterGraph `ValueSpace` entities. |
| `SEM-IDENTITY-001` | Partially implemented | Optimizer and LoomLab subsystems use domain-separated stable fingerprints and exclude many local IDs. MasterGraph stable semantic keys and imported identity are planned. |
| `SEM-UNIVERSE-001` | Planned | No universe-expression or universe-parameter entity exists in current semantic source. |
| `SEM-VALUE-EXPR-001` | Partially implemented | `ConcreteStructure::{Unit, Product, Sum, Closure, Scalar}` and semantic signatures cover implemented compiler shapes. Parameter, constructor-application, and general exponential expressions are not one normalized MasterGraph expression language. |

### Parameterized constructors

| Requirement | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-CONSTRUCTOR-001` | Partially implemented | `ParameterizedCarrierApplication` records a `CollectionCarrierId` plus ordered concrete arguments. General schema substitution, universe validation, and stable constructor applications are planned. |
| `SEM-CONSTRUCTOR-NOT-FUNCTOR-001` | Implemented | [`src/compiler/vector_i64.rs`](../../src/compiler/vector_i64.rs) keeps collection-carrier identity separate from `RegisteredVectorFunctorModel`; functor behavior is explicitly registered and evidenced. Tests under the feature-gated vector pilot distinguish carrier and model behavior. |

### Morphisms and categorical constructions

| Requirement | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-MORPHISM-001` | Implemented | [`src/pcg/cat_node.rs`](../../src/pcg/cat_node.rs), [`src/compiler/semantic_signature.rs`](../../src/compiler/semantic_signature.rs), and callable-signature tables enforce exact source/target identities for current categorical nodes. `public_linker_rejects_ambiguous_identity_signature` is a fail-closed boundary test. |
| `SEM-EVALUATION-ORDER-001` | Implemented | Categorical composition, conditionals, LIR control flow, and [`src/compiler/operational_semantics.rs`](../../src/compiler/operational_semantics.rs) preserve strict status/evaluation semantics. `exact_resource_failure_semantics_are_the_default` covers the operational contract. |
| `SEM-PRODUCT-001` | Implemented | Product association and component identity are carried through semantic signatures and LIR representation bundles. `callable_products_preserve_field_identity_and_flat_memory_paths` and aggregate-consume tests cover represented behavior. |
| `SEM-COPRODUCT-001` | Implemented | Materialized sums use tag-sensitive variant-disjoint layouts and drop glue. `materialized_sum_case_matches_native_for_both_variants`, `callable_sum_drop_glue_is_tag_sensitive_and_native`, and corrupt-tag tests cover the current implementation. |
| `SEM-EXPONENTIAL-001` | Implemented | Callable semantic protocols are distinct from physical function/environment pairs. `declared_signature_cannot_be_used_as_an_abi` and callable-representation validation enforce the boundary. |
| `SEM-RECURSION-001` | Implemented | `CatFix`, `CatCurrentClosure`, static/native recursion, and tail-loop behavior are implemented. `cat_fix_environment_does_not_capture_its_own_closure` and the native recursion milestone `dde011f` cover the bounded contract. |

### Theories, operations, and propositions

| Requirement | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-THEORY-001` | Partially implemented | `AlgebraicTheory` records sort count, operations, and law names. Universe parameters, relation symbols, quantified propositions, provenance, and stable MasterGraph identity are absent. |
| `SEM-OPERATION-001` | Partially implemented | `TheoryOperation` is distinct from `ResolvedOperation`, and a model selects a primitive, function, or constant. Signatures currently use compiler-local concrete structures rather than Schema v1 `ValueSpaceExpr`. |
| `SEM-RELATION-001` | Planned | No normalized distinction among `RelationSymbol`, computable predicate, and decidability evidence exists in current compiler semantic records. |
| `SEM-LAW-001` | Partially implemented | `TheoryLaw` correctly states that a law is never lowered as a nullary Boolean, and per-law evidence is tested. It stores only a theorem name, not variables or proposition terms. |
| `SEM-PROPOSITION-DEPENDENCY-001` | Planned | There is no proposition arena or dependency graph. Imported theorem dependency edges are not implemented. |

### Models and evidence

| Requirement | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-MODEL-TOTALITY-001` | Partially implemented | `EvidenceRegistry::register_model_with_law_statuses` checks exact sort, operation, law-evidence counts and operation signatures transactionally. Relation mappings and proposition-substitution checks cannot be performed because those schema entities do not yet exist. |
| `SEM-MODEL-EVIDENCE-001` | Partially implemented | Every model points to one `EvidenceRecord`, which records one status per declared law. Evidence does not yet reference a normalized proposition under model substitution. |
| `SEM-MODEL-RESOLUTION-001` | Implemented | `resolve_with_policy` rejects missing, ambiguous, incompatible explicit, and insufficient-quality models. Tests include `resolves_unique_static_i64_equality_model` and `missing_model_is_structured_and_fail_closed`. |
| `SEM-EVIDENCE-QUALITY-001` | Implemented | `EvidenceStatus` and `EvidencePolicy` use explicit acceptance tables and per-law validation. `evidence_status_is_recorded_per_law_not_as_runtime_boolean` covers the distinction. |
| `SEM-EVIDENCE-ERASURE-001` | Implemented | `EvidenceErasure` replaces `CatEvidenceOperation` with the selected operation and `EvidenceErasedModule::validate` rejects leftovers. Tests cover intrinsic and direct-static-call erasure with no runtime dictionary traffic. Existing requirement `EVID-STATIC-ERASURE-001` is executable traceability. |
| `SEM-DYNAMIC-EVIDENCE-001` | Implemented | Dictionary schemas, exact callable fields, static/stack/heap storage, borrow projection, promotion, and drop glue are implemented and traced by existing `DICT-*` requirements and tests. |

### Parameterization, concretion, and reifiability

| Requirement | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-CAT-PARAMETERIZATION-001` | Partially implemented | `CatGraph` precedes physical classification and can carry generic categorical shape, but it has no complete Schema v1 value-space-expression or theory-requirement representation. |
| `SEM-MONOMORPHIZATION-001` | Partially implemented | `Monomorphizer` creates a distinct `MonoCatModule`, and `RepresentationClassifier` requires classifiable structures. Some signatures are intentionally filled by later semantic analysis, so one sealed “all values concrete” validator is still missing. |
| `SEM-VECTOR-CONCRETION-001` | Partially implemented | The baseline implements concrete `Vector<I64>` and exact carrier identity. Classifier-derived `VectorElementLayout` and direct-product coverage exist in isolated commits `2985ff8`/`658d754` but are not merged into this baseline; managed elements remain planned. |
| `SEM-RUNTIME-REIFIABILITY-001` | Planned | The three-way `RuntimeReifiability` metadata and validated state transition are not implemented. Current subsystems establish reifiability indirectly. |
| `SEM-IMPORT-EXECUTION-SEPARATION-001` | Planned | No `ImportSupport` metadata or semantic-only MasterGraph import path exists. |

### Effects, failure, and optimization authority

| Requirement | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-EFFECT-001` | Partially implemented | Effect audits, hidden-environment effects, exact callable signatures, and optimization compatibility checks exist. There is not yet one complete MasterGraph effect ontology covering every source construct. |
| `SEM-PARTIALITY-001` | Partially implemented | LIR/native statuses, resource-failure semantics, exact cleanup prefixes, and fail-closed backend invariants are implemented. A unified semantic partiality entity spanning imports and every morphism is absent. |
| `SEM-OPTIMIZATION-AUTHORITY-001` | Implemented | Feature-gated optimizers require exact model/evidence and separate operational evidence where allocation, traps, effects, or ownership can change. `incompatible_status_and_width_semantics_fail_closed` and `impure_partial_and_insufficient_evidence_fail_closed` cover the boundary. |

### Representation and ownership

| Requirement | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-REPRESENTATION-BOUNDARY-001` | Implemented | `SignedMonoCatModule -> RepresentationClassifier -> LowerableMonoCatModule` is a typed, target-aware boundary. Callable protocols, sum regions, layouts, and ABI identities fail closed rather than being inferred from raw pointer shape. |
| `SEM-OWNERSHIP-BOUNDARY-001` | Implemented | Ownership plans, atoms, cleanup sets, borrow regions, RC events, and drop glue live in compiler/LIR state after semantic structures. Aggregate-consume and ownership-validator tests enforce exact obligations. No ownership state exists in the current MasterGraph placeholder. |

### Compiler phases

| Requirement | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-PHASE-SURFACE-001` | Implemented | `SurfaceGraph` and surface-node arenas retain source-oriented nodes and anchors before binding. |
| `SEM-PHASE-BOUND-001` | Implemented | Binding produces `BoundGraph` with stable `BoundId` references; categorical elaboration consumes bound identity rather than repeating string lookup. |
| `SEM-PHASE-CAT-001` | Implemented | [`src/compiler/categorical_elaboration.rs`](../../src/compiler/categorical_elaboration.rs) produces a separate point-free `CatGraph` with categorical nodes and no representation plans. |
| `SEM-PHASE-MONO-001` | Partially implemented | `MonoCatModule` is a distinct representation and carries semantic signatures/evidence side tables. Complete signatures are not enforced immediately by monomorphization; later validation/classification closes some gaps. |
| `SEM-PHASE-LIR-001` | Implemented | `LowerableMonoCatModule` is consumed by SSA lowering; LIR ownership validation, storage legalization, backend legality, and native preflight are separate validators. |
| `SEM-PHASE-TRANSACTION-001` | Partially implemented | Optimizer candidates, layout publication, several allocation protocols, and B3r evidence publication are explicitly transactional. Not every early compiler phase has a typed atomic-publication wrapper or rollback test. |

### Lean import

| Requirement | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-LEAN-PROP-001` | Planned | The Lean transpiler has no proposition normalization or static-evidence import. |
| `SEM-LEAN-UNIVERSE-001` | Planned | No Lean universe binder/expression record or erased-universe validator exists. |
| `SEM-LEAN-NORMALIZATION-001` | Planned | There is no parsed declaration IR, normalized record, or transactional MasterGraph insertion pipeline. |
| `SEM-LEAN-SUPPORT-001` | Planned | `Executable`/`SemanticOnly`/`Unsupported` classification and structured unsupported diagnostics are absent. |

### Failure, provenance, and graph transactions

| Requirement | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-FAIL-CLOSED-001` | Partially implemented | Evidence resolution, representation classification, ownership validation, optimization, and backend preflight fail closed. MasterGraph and Lean import boundaries do not yet exist, and early phase coverage is not uniform. |
| `SEM-PROVENANCE-001` | Partially implemented | PCG nodes carry `SourceAnchor`, and many certificate systems use stable content fingerprints. Imported ecosystem/module/version/dependency provenance and normalized declaration identities are planned. |
| `SEM-MASTERGRAPH-TRANSACTION-001` | Planned | There is no implemented MasterGraph root, stable-key index, import transaction, or rollback validator. |

## 5. Coverage check

This audit lists every normative charter invariant and every normative
requirement in Semantic Kernel Specification v1 exactly once. A documentation
check should compare `SEM-*` headings in both normative documents with
first-column IDs in the conformance tables.

No requirement is currently classified `Rejected/superseded`. That disposition
is reserved for a future versioned semantic decision; absence of an
implementation is `Planned`, not rejection.

## 6. Immediate implementation order implied by the gaps

This audit does not authorize implementation, but it exposes the dependency
order:

1. implement the stable MasterGraph entity/transaction substrate;
2. normalize value-space, proposition, model, and provenance records;
3. complete and merge representation-parametric vector ownership work;
4. build the Lean declaration importer against the reviewed schema;
5. freeze source syntax only after these semantic contracts survive vertical
   compiler use.

Until then, public claims should distinguish the implemented compiler-local
evidence machinery from the planned MasterGraph semantic knowledge layer.
