# Semantic Kernel v1.2 Conformance Audit

Status: **implementation audit at commit `358ad94`**  
Normative source: [Semantic Kernel Specification v1.2](semantic-specification-v1.md)
Schema source: [MasterGraph Schema v1.2](mastergraph-schema-v1.md)
Import boundary: [Lean Normalized Declaration IR v1](lean-normalized-declaration-v1.md)
Storage boundary: [MasterGraph Storage and Transaction Contract v1](mastergraph-storage-v1.md)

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
not exported by [`src/compiler/mod.rs`](../../src/compiler/mod.rs). Schema v1.2
is therefore wholly normative; no current source is treated as a conforming
MasterGraph transaction engine.

### Algebraic evidence is implemented in a compiler-local registry

[`src/compiler/evidence.rs`](../../src/compiler/evidence.rs) implements theory,
model, evidence-quality, unique-resolution, specialization, and static-erasure
mechanisms. Its `TheoryLaw` stores only a stable theorem name, not the quantified
proposition required by Schema v1.2. The implementation is strong compiler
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
| `SEM-CHARTER-MASTERGRAPH-001` | Partially implemented | MG1 provides canonical identities, immutable snapshots, and atomic publication; MG2 adds target-independent first-order theory bundles and independently reconstructed typed edges. Models, evidence, and the remaining schema arenas are deferred. |
| `SEM-CHARTER-CONSTRUCTOR-001` | Implemented | Collection carrier identity and the separately registered vector functor model demonstrate that parameterized carrier construction does not imply functor evidence. General constructor schema support remains narrower than the charter. |
| `SEM-CHARTER-EQUALITY-001` | Partially implemented | Semantic signatures distinguish identities and the compiler uses explicit compatibility/evidence checks, but MasterGraph equality strata and witnessed semantic isomorphisms are not implemented. |
| `SEM-CHARTER-IDENTITY-001` | Partially implemented | Several subsystems distinguish stable fingerprints from local IDs. The declaration-key/content-fingerprint split and recursive declaration-group keys are planned. |
| `SEM-CHARTER-LAW-001` | Partially implemented | `TheoryLaw` is explicitly non-runtime and per-law evidence is checked, but quantified proposition terms are not represented. |
| `SEM-CHARTER-MODEL-001` | Partially implemented | The compiler-local evidence registry checks total sort/operation/status counts and signatures. Schema v1.2 relations and proposition-substituted evidence are absent. |
| `SEM-CHARTER-EVIDENCE-001` | Partially implemented | Static versus runtime evidence has executable support. The independent `SemanticReifiability`, proof disposition, model-dispatch disposition, and `ImportSupport` model is not implemented. |
| `SEM-CHARTER-EVIDENCE-ERASURE-001` | Implemented | Static evidence erasure and its reject-on-leftover validator are implemented; explicitly dynamic evidence follows the separate dictionary path. |
| `SEM-CHARTER-FIRST-ORDER-001` | Planned | The reviewed first-order many-sorted MasterGraph boundary exists only in documentation; no validator currently enforces it. |
| `SEM-CHARTER-PARAMETERIZATION-001` | Partially implemented | `CatGraph` precedes monomorphization and physical planning, but does not yet carry the complete parameterized value-space schema. |
| `SEM-CHARTER-MONOMORPHIZATION-001` | Partially implemented | A distinct `MonoCatModule` and fail-closed representation classifier exist. One sealed validator does not yet establish every Schema v1.2 concreteness rule at module construction. |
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
| `SEM-DECLARATION-IDENTITY-001` | Planned | No structured cross-snapshot declaration key or source-artifact identity is implemented. |
| `SEM-CONTENT-EQUIVALENCE-001` | Planned | No independent normalized mathematical-content fingerprint or equivalence index exists in MasterGraph. |
| `SEM-IDENTITY-CAPABILITY-SEPARATION-001` | Partially implemented | Current feature gates and support checks remain outside semantic identities, but no versioned MasterGraph support overlay exists. |
| `SEM-UNIVERSE-001` | Implemented | MG2 stores owner-relative universe parameters and exact `Zero`, parameter, successor, `Max`, and `IMax` expressions as static semantic metadata. |
| `SEM-UNIVERSE-IMAX-001` | Planned | No Lean `imax` expression or canonical universe encoder exists. |
| `SEM-UNIVERSE-NONCUMULATIVE-001` | Planned | The importer does not yet validate Lean's non-cumulative universe constraints. |
| `SEM-UNIVERSE-CLOSED-IMPORT-001` | Planned | No import boundary rejects unresolved universe metavariables. |
| `SEM-VALUE-EXPR-001` | Partially implemented | `ConcreteStructure::{Unit, Product, Sum, Closure, Scalar}` and semantic signatures cover implemented compiler shapes. Parameter, constructor-application, and general exponential expressions are not one normalized MasterGraph expression language. |
| `SEM-STRUCTURAL-ASSOCIATION-001` | Partially implemented | Current product/sum compiler shapes preserve explicit trees, but no canonical MasterGraph validator covers imported binary association. |
| `SEM-CANONICAL-COLLECTION-001` | Partially implemented | Stable hash writers often sort or preserve order explicitly; no schema-wide collection-semantics validator exists. |
| `SEM-EQUALITY-STRATA-001` | Planned | Identical, definitional, propositional, and isomorphic equality are not represented as distinct MasterGraph relations. |
| `SEM-DEFINITIONAL-EQUALITY-001` | Planned | No named Lean transparency/reduction contract or definitional-equality witness is stored. |
| `SEM-ISOMORPHISM-NOT-IDENTITY-001` | Partially implemented | Physical compatibility does not generally merge semantic identities, but explicit semantic-isomorphism records and transport validation are planned. |

### Parameterized constructors

| Requirement | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-CONSTRUCTOR-001` | Partially implemented | `ParameterizedCarrierApplication` records a `CollectionCarrierId` plus ordered concrete arguments. General schema substitution, universe validation, and stable constructor applications are planned. |
| `SEM-CONSTRUCTOR-NOT-FUNCTOR-001` | Implemented | [`src/compiler/vector_i64.rs`](../../src/compiler/vector_i64.rs) keeps collection-carrier identity separate from `RegisteredVectorFunctorModel`; functor behavior is explicitly registered and evidenced. Tests under the feature-gated vector pilot distinguish carrier and model behavior. |

### Morphisms and categorical constructions

| Requirement | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-MORPHISM-001` | Implemented | [`src/pcg/cat_node.rs`](../../src/pcg/cat_node.rs), [`src/compiler/semantic_signature.rs`](../../src/compiler/semantic_signature.rs), and callable-signature tables enforce exact source/target identities for current categorical nodes. `public_linker_rejects_ambiguous_identity_signature` is a fail-closed boundary test. |
| `SEM-MORPHISM-UNIVERSE-001` | Planned | Current morphism schemas do not carry normalized universe binders. |
| `SEM-MORPHISM-INSTANTIATION-001` | Partially implemented | Compiler-local specialization resolves concrete operation/model choices, but there is no unified universe/value/evidence substitution record. |
| `SEM-MORPHISM-TOTALITY-001` | Partially implemented | Partiality and status behavior are represented in implemented compiler paths; no universal MasterGraph totality contract exists. |
| `SEM-MORPHISM-EFFECTS-001` | Partially implemented | Operational effect checks exist for optimized/compiler-local morphisms, but no complete semantic effect-signature arena exists. |
| `SEM-MORPHISM-COMPUTABILITY-001` | Partially implemented | Executable lowering fails on unsupported constructs in many paths, but noncomputable/semantic-only morphism disposition is not normalized in MasterGraph. |
| `SEM-EVALUATION-ORDER-001` | Implemented | Categorical composition, conditionals, LIR control flow, and [`src/compiler/operational_semantics.rs`](../../src/compiler/operational_semantics.rs) preserve strict status/evaluation semantics. `exact_resource_failure_semantics_are_the_default` covers the operational contract. |
| `SEM-PRODUCT-001` | Implemented | Product association and component identity are carried through semantic signatures and LIR representation bundles. `callable_products_preserve_field_identity_and_flat_memory_paths` and aggregate-consume tests cover represented behavior. |
| `SEM-COPRODUCT-001` | Implemented | Materialized sums use tag-sensitive variant-disjoint layouts and drop glue. `materialized_sum_case_matches_native_for_both_variants`, `callable_sum_drop_glue_is_tag_sensitive_and_native`, and corrupt-tag tests cover the current implementation. |
| `SEM-EXPONENTIAL-001` | Implemented | Callable semantic protocols are distinct from physical function/environment pairs. `declared_signature_cannot_be_used_as_an_abi` and callable-representation validation enforce the boundary. |
| `SEM-RECURSION-001` | Implemented | `CatFix`, `CatCurrentClosure`, static/native recursion, and tail-loop behavior are implemented. `cat_fix_environment_does_not_capture_its_own_closure` and the native recursion milestone `dde011f` cover the bounded contract. |

### Theories, operations, and propositions

| Requirement | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-THEORY-001` | Partially implemented | MG2 implements stable atomic theory bundles with universes, sorts, operations, propositions, laws, provenance identity, canonical hashing, and typed edges. Relations, theory parameters, and extensions remain deferred. |
| `SEM-VALUE-SPACE-PARAMETER-001` | Partially implemented | Compiler-local carrier applications carry ordered parameters, but no stable MasterGraph `ValueSpaceParameterId` category exists. |
| `SEM-THEORY-PARAMETER-001` | Planned | Theory parameters distinct from carrier sorts are not represented. |
| `SEM-THEORY-SORT-001` | Implemented | MG2 theory sorts have typed snapshot-local IDs, owner-relative stable keys, dense ordinals, and exact universe metadata. |
| `SEM-OPERATION-001` | Partially implemented | MG2 implements uninterpreted first-order operation symbols over theory sorts and unit. Constructor applications and theory parameters remain deferred. |
| `SEM-OPERATION-ARITY-001` | Implemented | MG2 hashes authoritative algebraic arity and source application convention, and recursively checks every term application against exact argument count and semantic sorts. |
| `SEM-OPERATION-CATEGORICAL-REALIZATION-001` | Partially implemented | Categorical argument structure is explicit in compiled programs, but no theory-operation-to-associated-product derivation is validated. |
| `SEM-RELATION-001` | Planned | No normalized distinction among `RelationSymbol`, computable predicate, and decidability evidence exists in current compiler semantic records. |
| `SEM-THEORY-MORPHISM-001` | Partially implemented | MG4 validates complete sort/operation/law mappings for the controlled Semigroup-to-Monoid inclusion. Relation maps are represented and diamond-tested synthetically; relation declarations remain deferred. |
| `SEM-THEORY-EXTENSION-001` | Implemented | MG4 publishes the controlled Monoid child, explicit parent, and parent-to-child inclusion atomically without copying inherited declarations. |
| `SEM-THEORY-FLATTENING-001` | Implemented | MG4 independently reconstructs the effective inherited view, preserves parent-owned identities, and rejects typed-edge or flattened-view tampering. |
| `SEM-THEORY-MORPHISM-VARIANCE-001` | Implemented | MG4 fixes inclusion at parent-to-child and derives the BoolAndMonoid-to-BoolAndSemigroup reduct contravariantly. |
| `SEM-THEORY-EXTENSION-COHERENCE-001` | Partially implemented | MG4 compares composed diamond paths pointwise by stable sort/operation/relation/law identity. Reviewed coherence witnesses and general multi-parent extraction remain deferred. |
| `SEM-LAW-001` | Implemented | MG2 laws name one closed proposition and explicitly defer evidence discharge to the later model/evidence milestone. |
| `SEM-PROPOSITION-CLOSED-001` | Implemented | MG2 validates persisted propositions at depth zero, rejects unbound De Bruijn variables, and recursively enforces exact term sorts. |
| `SEM-LAW-QUANTIFICATION-001` | Implemented | MG2 stores quantification only in the proposition expression; laws carry no duplicate binder list. |
| `SEM-PROPOSITION-DEPENDENCY-001` | Implemented | MG2 reconstructs canonical direct and closure dependency indexes from proposition terms and owning theory signatures and rejects tampering. |
| `SEM-PROPOSITION-FIRST-ORDER-COMPLETE-001` | Planned | The full reviewed first-order connective grammar is not implemented. |
| `SEM-NEGATION-NORMALIZATION-001` | Planned | No proposition normalizer canonicalizes negation to implication-to-false. |
| `SEM-PROPOSITION-FAMILY-001` | Planned | No universe/value/term-parameterized proposition-family arena exists. |
| `SEM-EVIDENCE-SCHEMA-001` | Planned | Generic proof declarations and evidence-schema instantiation are absent. |
| `SEM-ALPHA-EQUIVALENCE-001` | Implemented | MG2 proposition fingerprints omit binder display names; the Semigroup crucible proves alpha-renaming invariance. |
| `SEM-BOUND-VARIABLE-CANONICALIZATION-001` | Implemented | MG2 encodes bound variables as explicit little-endian `u32` De Bruijn indices and validates nearest-binder batched scope. |

### Models and evidence

| Requirement | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-MODEL-TOTALITY-001` | Partially implemented | MG3 admits the controlled Semigroup model only after exact total sort/operation mapping and signature substitution. Relation interpretations remain deferred. |
| `SEM-MODEL-EVIDENCE-001` | Implemented | MG3 binds every law to evidence for the exact canonically instantiated proposition and rejects model, law, proposition, or certificate mismatches. |
| `SEM-MODEL-RESOLUTION-001` | Implemented | MG3's immutable resolution overlay matches theory, concrete sort mapping, scope, and evidence policy and rejects missing, ambiguous, stale, or insufficient candidates. |
| `SEM-MODEL-HOMOMORPHISM-001` | Planned | No structure-preserving maps between complete model interpretations are represented. |
| `SEM-SEMANTIC-ISOMORPHISM-001` | Planned | No typed value-space, model, or theory isomorphism with inverse-law evidence exists. |
| `SEM-HOMOMORPHISM-PRESERVATION-WITNESS-001` | Planned | Generated operation/relation preservation propositions and modes are not represented. |
| `SEM-ISOMORPHISM-TYPING-001` | Planned | Value-space, model, and theory isomorphisms have no distinct implemented arenas. |
| `SEM-EVIDENCE-QUALITY-001` | Partially implemented | MG3 implements explicit assumed, tested, and Loom-certificate records and policy acceptance for the certificate method. Other reviewed verification methods remain deferred. |
| `SEM-EVIDENCE-VERIFICATION-METHOD-001` | Partially implemented | The MG3 certificate records exact checker, contract, environment, certificate, and assumptions; Lean-kernel and external-checker methods remain deferred. |
| `SEM-EVIDENCE-TRUST-BASE-001` | Partially implemented | MG3's Loom-certificate payload is method-specific and independently replayed. Other method payloads remain deferred. |
| `SEM-EVIDENCE-ASSUMPTIONS-001` | Implemented | MG3 stores assumptions canonically and its controlled acceptance policy requires the set to be empty. |
| `SEM-PROOF-IRRELEVANCE-001` | Partially implemented | Runtime behavior does not depend on proof-term identity, but normalized proposition/proof identities do not yet exist. |
| `SEM-EVIDENCE-ERASURE-001` | Implemented | `EvidenceErasure` replaces `CatEvidenceOperation` with the selected operation and `EvidenceErasedModule::validate` rejects leftovers. Tests cover intrinsic and direct-static-call erasure with no runtime dictionary traffic. Existing requirement `EVID-STATIC-ERASURE-001` is executable traceability. |
| `SEM-PROOF-ERASURE-001` | Implemented | Static evidence values are eliminated before represented lowering; validators reject residual evidence nodes and proof objects receive no ABI/storage identity. |
| `SEM-DYNAMIC-EVIDENCE-001` | Implemented | Dictionary schemas, exact callable fields, static/stack/heap storage, borrow projection, promotion, and drop glue are implemented and traced by existing `DICT-*` requirements and tests. |
| `SEM-MODEL-RUNTIME-DISPATCH-001` | Implemented | Phase 9B dictionaries materialize selected operations and values rather than theorem proofs or raw model IDs. |

### Parameterization, concretion, and reifiability

| Requirement | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-CAT-PARAMETERIZATION-001` | Partially implemented | `CatGraph` precedes physical classification and can carry generic categorical shape, but it has no complete Schema v1.2 value-space-expression or theory-requirement representation. |
| `SEM-MONOMORPHIZATION-001` | Partially implemented | `Monomorphizer` creates a distinct `MonoCatModule`, and `RepresentationClassifier` requires classifiable structures. Some signatures are intentionally filled by later semantic analysis, so one sealed “all values concrete” validator is still missing. |
| `SEM-VECTOR-CONCRETION-001` | Partially implemented | The baseline implements concrete `Vector<I64>` and exact carrier identity. Classifier-derived `VectorElementLayout` and direct-product coverage exist in isolated commits `2985ff8`/`658d754` but are not merged into this baseline; managed elements remain planned. |
| `SEM-DECLARATION-GROUP-001` | Planned | No normalized mutual-declaration group entity or group-level hashing exists. |
| `SEM-RECURSIVE-IDENTITY-001` | Planned | Recursive members have no persisted group-key-plus-ordinal identity. |
| `SEM-OWNED-DECLARATION-BUNDLE-001` | Implemented | MG2 hashes a theory and its children as one bundle, using theory key, child-domain tag, and dense canonical ordinal without recursive key dependence. |
| `SEM-STABLE-HASH-CYCLE-001` | Planned | No SCC condensation or model-core/certification identity split is implemented. |
| `SEM-SCHEMA-FIRST-ORDER-BOUNDARY-001` | Partially implemented | MG2 enforces the controlled many-sorted operation/equality/quantifier subset. Relations, morphism applications, and semantic-only import dispositions remain deferred. |
| `SEM-INDEXED-SORT-DEFERRED-001` | Planned | Imported indexed/dependent sorts have no lossless deferral classification. |
| `SEM-RUNTIME-REIFIABILITY-001` | Planned | The three-way `SemanticReifiability` metadata and validated state transition are not implemented. Current subsystems establish reifiability indirectly. |
| `SEM-IMPORT-EXECUTION-SEPARATION-001` | Planned | No `ImportSupport` metadata or semantic-only MasterGraph import path exists. |
| `SEM-RESOLUTION-POLICY-OVERLAY-001` | Implemented | MG3 provides separately rooted immutable support and resolution overlays; changing policy leaves the mathematical snapshot root unchanged. |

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
| `SEM-LEAN-BINDER-001` | Planned | Explicit/implicit/strict/instance binder modes and parameter roles are not normalized. |
| `SEM-LEAN-NAME-STRUCTURE-001` | Planned | Lean string/numeric name segments are not normalized as structured identity. |
| `SEM-LEAN-DECLARATION-KIND-001` | Planned | Lean declaration categories are not preserved in an importer IR. |
| `SEM-LEAN-TRANSPARENCY-001` | Planned | No versioned transparency/reduction contract is imported. |
| `SEM-LEAN-EXECUTION-STATUS-001` | Planned | Safe, noncomputable, partial, unsafe, and meta dispositions are not normalized. |
| `SEM-LEAN-INSTANCE-METADATA-001` | Planned | Instance priority, scope, default status, and parameter roles are not imported. |
| `SEM-LEAN-INSTANCE-NOT-LOOM-COHERENCE-001` | Planned | No extraction-policy firewall separates Lean search from Loom model coherence. |
| `SEM-LEAN-PARENT-INSTANCE-001` | Planned | Parent-instance paths and inherited origins are not imported or checked. |
| `SEM-LEAN-NORMALIZATION-001` | Planned | There is no parsed declaration IR, normalized record, or transactional MasterGraph insertion pipeline. |
| `SEM-LEAN-NORMAL-FORM-001` | Planned | No canonical lossless core-expression encoder or normalized fingerprint exists. |
| `SEM-LEAN-CLASS-EXTRACTION-001` | Planned | No field-total extraction record or omitted-field validator exists. |
| `SEM-DECIDABILITY-BRIDGE-001` | Planned | Proposition families, decision morphisms, and correctness evidence are not connected in MasterGraph. |
| `SEM-LEAN-DECIDABLE-001` | Planned | Lean `Decidable` instances are not imported or specialized. |
| `SEM-PROP-NOT-BOOL-001` | Partially implemented | Existing compiler logic distinguishes Boolean values from evidence nodes, but the Lean import firewall is absent. |
| `SEM-QUOTIENT-DEFERRED-001` | Planned | Quotient-dependent declarations do not yet receive a stable semantic-only disposition. |
| `SEM-LEAN-QUOTIENT-PRESERVATION-001` | Planned | The placeholder importer cannot preserve quotient primitives or dependencies. |
| `SEM-LEAN-INDUCTIVE-DEFERRED-001` | Planned | General inductives and recursors have no lossless semantic-only extraction boundary. |
| `SEM-LEAN-SUPPORT-001` | Planned | `Executable`/`SemanticOnly`/`Unsupported` classification and structured unsupported diagnostics are absent. |

### Failure, provenance, and graph transactions

| Requirement | Status | Current source, test, or explicit gap |
| --- | --- | --- |
| `SEM-FAIL-CLOSED-001` | Partially implemented | Evidence resolution, representation classification, ownership validation, optimization, and backend preflight fail closed. MasterGraph and Lean import boundaries do not yet exist, and early phase coverage is not uniform. |
| `SEM-PROVENANCE-001` | Partially implemented | PCG nodes carry `SourceAnchor`, and many certificate systems use stable content fingerprints. Imported ecosystem/module/version/dependency provenance and normalized declaration identities are planned. |
| `SEM-MASTERGRAPH-TRANSACTION-001` | Implemented | MG1/MG2 provide bounded terminal-abort transactions, stale-base CAS publication, and atomic whole-theory staging with rollback crucibles. |
| `SEM-MASTERGRAPH-SNAPSHOT-001` | Implemented | Immutable snapshots canonically round-trip generic declarations and MG2 theory bundles, independently reconstruct indexes, typed edges, child ownership, and semantic roots. |
| `SEM-MASTERGRAPH-QUERY-LAYER-001` | Planned | No Salsa layer exists; the documented identity firewall is therefore unimplemented but also not violated. |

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
