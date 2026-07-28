# Loom Semantic Kernel Specification v1.1

Status: **normative semantic specification; conformance varies by requirement**  
Depends on:

- [Loom Semantic Charter v1.1](semantic-charter-v1.md)
- [MasterGraph Schema v1.1](mastergraph-schema-v1.md)

This document defines the semantic kernel that Loom's compiler phases and
knowledge importers must preserve. It is not a surface-language reference and
does not promise that every described schema entity is implemented. The
separate conformance audit records implementation status requirement by
requirement.

Normative statements use stable `SEM-*` identities. “Must” and “must not” are
requirements. Examples are explanatory unless their section says otherwise.

## 1. Semantic universes and value spaces

### SEM-VALUE-SPACE-001 — Value spaces are semantic domains

A value space denotes a domain of Loom values. Its identity is mathematical
and target-independent. It is not defined by a Rust host type, machine word,
memory layout, ABI class, or ownership plan.

A concrete value admitted to physical planning must belong to one concrete
value-space identity. Different value spaces may share a physical
representation, and one value space may admit multiple explicit
representations.

### SEM-IDENTITY-001 — Persisted identity is canonical semantic content

Persisted semantic identity consists of a stable declaration key and a separate
canonical semantic-content fingerprint as defined by MasterGraph Schema v1.1.
Arena IDs, insertion order, local paths, source spans, and target data do not
participate.

Semantic equality must not be inferred from compatible physical layouts or
equal source spelling. Imported entities additionally require compatible
qualified provenance.

### SEM-DECLARATION-IDENTITY-001 — Declaration identity preserves source identity

A stable declaration key names one qualified declaration from one structured
source artifact under one normalization contract. Independently declared
entities remain distinct even when their normalized mathematical content is
equal.

### SEM-CONTENT-EQUIVALENCE-001 — Content equality does not merge declarations

A semantic-content fingerprint supports deduplication diagnostics and
candidate equivalence checks. Equal content fingerprints do not merge stable
declaration keys. Linking declarations requires an explicit definitional,
propositional, or isomorphism witness.

### SEM-IDENTITY-CAPABILITY-SEPARATION-001 — Compiler capability is an overlay

Current import support, executable lowering support, compiler capability
version, and implicit-resolution policy do not participate in mathematical
identity. A compiler upgrade may change a support overlay without changing the
declaration key or semantic-content fingerprint.

### SEM-UNIVERSE-001 — Universe metadata is static

Universe parameters distinguish semantic declarations and participate in
stable identity. They never become runtime values or physical layout
components. An unresolved universe expression is admissible for semantic-only
knowledge but blocks executable lowering until a supported concrete
instantiation exists.

### SEM-UNIVERSE-IMAX-001 — Universe expressions preserve Lean `imax`

Persisted universe syntax admits `Zero`, parameters, successor, binary `Max`,
and binary `IMax`. `IMax` is not rewritten to `Max`; it carries Lean's
impredicative function-space behavior when the codomain is `Prop`.

### SEM-UNIVERSE-NONCUMULATIVE-001 — Lean universe checking is non-cumulative

An imported `Sort u` is not silently accepted as `Sort v` merely because
`u < v`. `Max` and `IMax` remain ordered binary syntax unless a versioned
normalization contract explicitly authorizes a canonical rewrite.

### SEM-UNIVERSE-CLOSED-IMPORT-001 — Persisted universes contain no metavariables

Every universe metavariable introduced during Lean elaboration must be solved
before a declaration is persisted. Each universe binder records whether it was
explicitly declared or inferred. Universe expressions remain static metadata.

### SEM-VALUE-EXPR-001 — Value-space expressions are structural

Schema v1.1 admits concrete spaces, value-space parameters, constructor applications,
finite products, finite coproducts, exponentials, and unit. Expression
association is semantic: `(A × B) × C` and `A × (B × C)` are not identical
expressions merely because a later representation could flatten them.

### SEM-STRUCTURAL-ASSOCIATION-001 — Structural constructors preserve binary trees

Product and coproduct expressions are binary. `(A × B) × C` and
`A × (B × C)` have different stable structural identities. Proposition
conjunction is likewise binary in Schema v1.1. Associativity may be expressed
through an explicit witnessed isomorphism or proposition, never by silently
flattening the syntax tree.

### SEM-CANONICAL-COLLECTION-001 — Every sequence declares collection semantics

Every variable-length field declares whether it is `Ordered`, a
`CanonicalSet`, or a `CanonicalMultiset`. Binder lists, operation arguments,
and theory members by ordinal are ordered. Direct dependency edges are
canonical sets. Serialization must not sort, flatten, deduplicate, or
reassociate a field without that field's declared collection contract.

## 1.1 Semantic equality

### SEM-EQUALITY-STRATA-001 — Equality kinds are not interchangeable

Loom distinguishes identical declarations, definitional equality under a
versioned contract, propositionally evidenced equality, and explicit
isomorphism. Physical representation equivalence remains outside MasterGraph.

### SEM-DEFINITIONAL-EQUALITY-001 — Definitional equality is contract-bound

Definitional equality records the normalization contract and external kernel
version that authorize it. Stable keys are computed from canonical elaborated
syntax, not by invoking arbitrary Lean reduction during hashing.

### SEM-ISOMORPHISM-NOT-IDENTITY-001 — Isomorphism does not collapse structure

An explicit isomorphism permits transport and authorized rewrites but does not
make its endpoints identical. Categorical associators relate the two binary
product trees without erasing their association.

## 2. Parameterized value-space constructors

### SEM-CONSTRUCTOR-001 — Constructor application is semantic substitution

A `ValueSpaceConstructor` declares ordered sort parameters and a result
value-space family. Applying it substitutes value-space arguments into those
parameters and produces a `ValueSpaceExpr::Apply` with stable semantic
identity.

Arity mismatch, an unsupported universe substitution, or an argument outside
the constructor's declared domain is a semantic error. The compiler must not
repair the application by boxing or erasing the unmatched parameter.

### SEM-CONSTRUCTOR-NOT-FUNCTOR-001 — Constructors have no implicit arrow action

Declaring `F<A>` does not define `map`, covariance, or functor laws. An arrow
action is a separate morphism schema interpreted by a separately evidenced
model. `Vector<A>` is therefore a parameterized value-space constructor; a
lawful `Vector` map is additional structure.

## 3. Morphisms and categorical constructions

### SEM-MORPHISM-001 — Morphisms have exact semantic signatures

Every morphism has one exact domain and codomain value-space expression.
Composition `outer ∘ inner` is valid only when the codomain of `inner` is
identical or definitionally equal to the domain of `outer` under the phase's
declared normalization contract. Propositional equality or isomorphism
requires an explicit transport morphism.

Source binding names and physical component counts are not part of morphism
identity. A morphism schema may remain parameterized in `CatGraph`; a morphism
entering `MonoCatModule` must be concretely instantiated.

### SEM-EVALUATION-ORDER-001 — Evaluation is strict and ordered

Arguments and let-bound expressions are evaluated before their consumers. A
conditional evaluates its condition and exactly one branch. Composition
evaluates the inner morphism before the outer morphism. Status and effect order
must survive elaboration, specialization, optimization, and lowering.

### SEM-PRODUCT-001 — Products preserve component identity and association

A product value contains every component simultaneously. Projections denote
semantic component paths, not byte offsets. Product association remains exact
until an explicit isomorphism or authorized representation mapping changes the
physical organization.

### SEM-COPRODUCT-001 — Coproduct values have exactly one active alternative

A coproduct value is introduced by one variant and eliminated by complete case
analysis. Inactive alternatives have no semantic value. A materialized tag,
variant offsets, padding, and poison rules belong to representation planning,
not to the coproduct's MasterGraph identity.

### SEM-EXPONENTIAL-001 — Callable values inhabit exponentials

An exponential `B^A` denotes morphisms from `A` to `B`. Function/environment
pairs, closure entry signatures, calling conventions, and capture layouts are
physical implementations of callable values and must not redefine exponential
identity.

### SEM-RECURSION-001 — Recursion is explicit and partiality-aware

General recursion is represented explicitly by the categorical recursion
construct admitted by the active compiler phase. A recursive definition does
not acquire a totality claim merely by being well formed. Tail recursion,
ordinary calls, and iteration may have different physical lowerings only when
they preserve the specified effects, statuses, and ownership behavior.

## 4. Algebraic theories and operation symbols

### SEM-THEORY-001 — A theory is a many-sorted specification

An algebraic theory declares ordered universe parameters, sort parameters,
operation symbols, relation symbols, and laws. These declarations are static
semantic entities. A theory is not a runtime object and does not prescribe one
physical representation for its models.

### SEM-OPERATION-001 — Operation symbols are uninterpreted within a theory

An operation symbol has an exact value-space domain and codomain expressed in
the theory's sorts. It obtains executable meaning only through a compatible
model interpretation. An operation symbol must not be identified with a
primitive or `DefId` globally.

### SEM-RELATION-001 — Relations and predicates remain distinct

A mathematical relation is proposition-valued and need not be decidable. A
computable predicate is an executable morphism producing a Boolean value. A
decidable relation requires explicit evidence connecting the mathematical
relation to the predicate. The importer and compiler must not collapse these
categories.

## 5. Quantified laws and propositions

### SEM-LAW-001 — A law is a scoped quantified proposition

A law records its quantified variables, semantic terms, relation, and
proposition identity. Every variable reference must be bound in the law's
context or an enclosing proposition. A law must not be represented as a
runtime nullary Boolean function.

### SEM-PROPOSITION-DEPENDENCY-001 — Proposition dependencies are explicit

A proposition records direct semantic dependencies on propositions and
declarations. Dependency order is canonicalized for stable identity when the
relation is semantically unordered. Missing or cyclic dependencies are handled
according to an explicit proposition-system rule; they are never silently
discarded during import.

Tests and finite enumeration may support `TestedOnly` evidence. They do not
alter the proposition or imply formal verification.

## 6. Models and resolution

### SEM-MODEL-TOTALITY-001 — A model is a complete compatible interpretation

An admitted model must interpret every theory sort, operation, and relation
exactly once and bind evidence for every law exactly once. Substituting the
sort interpretations into each theory signature must yield the exact signature
of its operation or relation interpretation.

Extra, missing, duplicate, or incompatible mappings reject the model
transaction. Partial models may be represented only by a separately named
future schema entity; they must not inhabit `AlgebraicModel`.

### SEM-MODEL-EVIDENCE-001 — Evidence discharges the interpreted law

Every law evidence binding must refer to evidence whose proposition is the
law's proposition under the same model substitution. Evidence for a textually
similar or layout-compatible model does not discharge the law.

### SEM-MODEL-RESOLUTION-001 — Implicit resolution is unique and policy-bound

Implicit model resolution succeeds only when exactly one eligible canonical
model matches the requested theory, concrete sort interpretations, and active
evidence policy. No candidate is an error; multiple candidates are an
ambiguity error. Explicit named selection must still satisfy the same theory,
sort, signature, and evidence checks.

Model and evidence identity participate in specialization identity even when
two selected implementations share a native ABI.

## 7. Evidence and erasure

### SEM-EVIDENCE-QUALITY-001 — Evidence status names its trust basis

Evidence status is one of the reviewed trust categories:

```text
FormallyVerified
CertificateChecked
TrustedBuiltin
TestedOnly
Assumed
```

These are not a universal numeric ranking. An explicit build policy determines
which statuses it accepts. The policy checks every required law independently.
Imported theorem declarations retain their source assertion and provenance;
they receive a stronger status only after the named checker validates them.

### SEM-EVIDENCE-ERASURE-001 — Static evidence has no runtime representation

Statically resolved evidence may authorize operation selection,
specialization, and rewrites. Before callable materialization and physical
representation planning, all static evidence graph values must be erased or
replaced by their selected concrete operation.

Static evidence contributes no runtime parameter, capture, stack slot,
representation component, ownership atom, dictionary field, or ABI value.
Stable optimizer metadata may retain evidence identity when it is not program
observable.

### SEM-DYNAMIC-EVIDENCE-001 — Dynamic evidence is explicitly materialized

When a program explicitly requests unresolved runtime evidence, the compiler
may derive a runtime dictionary from an eligible theory/model interface. The
dictionary is an ordinary concrete runtime value with an explicit schema,
storage plan, ownership profile, and drop behavior.

The dictionary contains executable operations and distinguished values, not
raw laws or proof objects unless a separately specified reflective feature
requires them. Static erasure and dynamic materialization are distinct
transactions.

## 8. Parameterization and monomorphization

### SEM-CAT-PARAMETERIZATION-001 — CatGraph may express parameterized meaning

`CatGraph` may retain sort parameters, value-space constructor applications,
morphism schemas, and evidence requirements. It need not invent physical
layouts for them.

### SEM-MONOMORPHIZATION-001 — MonoCatModule contains concrete semantic values

The `CatGraph -> MonoCatModule` specialization boundary must resolve every
runtime value to a concrete value-space identity and every callable to an exact
semantic signature. Static model and evidence choices required by a
specialization must be deterministic and recorded.

A missing signature, unresolved sort argument, unresolved universe parameter
needed for execution, or unclassifiable concrete carrier fails before
representation planning. There is no implicit dynamic-layout fallback.

### SEM-VECTOR-CONCRETION-001 — Vector element semantics precede layout

`Vector<A>` may exist in parameterized semantic form. A concrete vector
entering current physical planning must have a concrete element value space
whose representation classifier supplies fixed size, alignment, stride,
component paths, ownership behavior, and drop behavior required by the
selected vector implementation.

The element's semantic identity is not reconstructed from its stride or
component layout.

## 9. Runtime reifiability

### SEM-RUNTIME-REIFIABILITY-001 — Reifiability is explicit and monotone by phase

Every MasterGraph entity has an explicit `SemanticReifiability`. A `Never`
entity cannot become a runtime value. An `AfterConcreteInstantiation` entity
may become `ConcreteRuntimeValue` only through a validated specialization.

Reification produces a compilation-session mapping to a concrete semantic
carrier and then to a representation plan. It does not mutate the MasterGraph
entity into a target-specific record.

### SEM-IMPORT-EXECUTION-SEPARATION-001 — Semantic import does not grant execution

`ImportSupport::SemanticOnly` allows graph storage, queries, dependencies, and
evidence provenance but prohibits executable lowering. `Executable` still
requires successful concrete specialization and representation
classification. `Unsupported` records a stable diagnostic reason and creates
no approximate executable entity.

Import support is a compiler-capability overlay keyed by declaration and
capability version. It is not canonical mathematical content.

### SEM-RESOLUTION-POLICY-OVERLAY-001 — Canonical model choice is contextual policy

Whether a model participates in implicit lookup is recorded in a resolution
policy overlay keyed by model declaration and scope/build policy. It is not
part of the model's stable mathematical content.

## 10. Effects, failure, and partiality

### SEM-EFFECT-001 — Observable effects are part of morphism compatibility

Effect identity includes every behavior the active language contract makes
observable, including allocation, mutation, I/O, traps, status production,
and ownership timing where applicable. A rewrite or model substitution must
preserve the required effect signature, not merely input/output value spaces.

### SEM-PARTIALITY-001 — Failure is explicit

An operation that may fail has explicit partiality or status semantics. A
compiler pass must not turn a status-producing operation into a total morphism
or reorder failure relative to other observable behavior without accepted
operational evidence.

Unsupported semantic construction, compilation-resource exhaustion, runtime
operation failure, and fatal representation invariant violation are distinct
failure categories. Diagnostics must preserve that distinction.

### SEM-OPTIMIZATION-AUTHORITY-001 — Extensional laws do not authorize operational change

Algebraic evidence authorizes only the semantic rewrite covered by its exact
model and law. Allocation-changing fusion, reassociation with observable
rounding or traps, ownership-timing changes, and failure-order changes require
additional implementation-specific operational evidence.

## 11. Representation and ownership boundary

### SEM-REPRESENTATION-BOUNDARY-001 — Physical planning follows semantic concretion

Representation classification consumes concrete, semantically validated
values. It determines target-specific components, size, alignment, passing
mode, storage, callable ABI, and layout fingerprints. None of those properties
defines MasterGraph identity.

Classification must fail closed when the selected compiler path does not
support the concrete carrier. It must not silently box, flatten, narrow,
widen, or reinterpret a value.

### SEM-OWNERSHIP-BOUNDARY-001 — Ownership plans are derived physical obligations

Ownership atoms, cleanup sets, borrow roots, retain/release operations,
publication capabilities, and drop glue belong to representation and lowering
state after semantic concretion. They must not be persisted as mathematical
facts in MasterGraph.

Compiler validations may prove that a selected representation implements a
semantic capability. The proof and plan remain attached to the compilation
artifact, not to every model of the semantic value space.

## 12. Compiler phase contracts

### SEM-PHASE-SURFACE-001 — SurfaceGraph contains source-oriented structure

`SurfaceGraph` records parsed source constructs, names, patterns, and source
provenance. It may be incomplete or ambiguous only where the binding phase has
an explicit diagnostic contract.

### SEM-PHASE-BOUND-001 — BoundGraph resolves lexical identity

Every bound name denotes one stable binder under lexical scope, imports, and
shadowing rules. Later phases do not rediscover identity by string lookup.

### SEM-PHASE-CAT-001 — CatGraph is point-free and target-independent

Categorical elaboration removes source variable references and expresses data
flow through typed morphisms and categorical constructions. `CatGraph` may
remain parameterized but contains no target layout or ownership atom.

### SEM-PHASE-MONO-001 — MonoCatModule establishes concrete semantic signatures

Every executable node and definition in a valid `MonoCatModule` has a concrete
semantic signature and resolved specialization identity. Static evidence may
remain temporarily as compiler metadata only until the explicit erasure
validator runs.

### SEM-PHASE-LIR-001 — LIR contains represented SSA operations

Only evidence-erased, representation-classified, ownership-planned values may
enter LIR. LIR carries explicit control flow, statuses, logical memory
operations, and ownership actions. Backend legalization and preflight validate
target-specific storage and ABI constraints before emission.

### SEM-PHASE-TRANSACTION-001 — Phase failure preserves the prior valid artifact

Every phase boundary is transactional. A failed elaboration,
specialization, evidence resolution, representation classification, ownership
plan, legalization, or backend compilation must not publish a partially
modified predecessor or successor artifact.

## 13. Lean import semantics

### SEM-LEAN-PROP-001 — Lean Prop imports to propositions and static evidence

Lean `Sort 0`/`Prop` declarations map to proposition and static-evidence
entities when their normalized form is supported. They do not receive runtime
layouts and are not translated to Boolean-returning Loom functions by default.

### SEM-LEAN-UNIVERSE-001 — Lean universes remain erased semantic metadata

Lean `Type u` maps to a universe-parameterized value-space sort. Universe
binders and expressions participate in imported declaration identity and
dependency checking. They never become runtime parameters.

The importer must not reject generic `Semigroup`, `Monoid`, or `Group` merely
because they quantify over `Type u`. Executable compilation nevertheless
requires a supported concrete instantiation.

### SEM-LEAN-NORMALIZATION-001 — Lean import uses normalized records

The importer pipeline is:

```text
Lean environment/export
    -> parsed declarations
    -> normalized Lean declaration records
    -> validated MasterGraph transaction
```

Generating Loom source and reparsing it is not the normative import path.
Stable qualified names, source/module versions, universe parameters, fields,
theorem statements, and direct dependency edges must survive normalization.

### SEM-LEAN-SUPPORT-001 — Unsupported constructs have explicit eligibility

Each imported declaration receives `Executable`, `SemanticOnly`, or
`Unsupported { reason }` independently of its successful parsing. Unsupported
dependent or higher-order constructs must not be approximated as simpler Loom
declarations.

The first pilot corpus is `Semigroup`, `Monoid`, and `Group`. `Functor` is
deferred until the category and universe schema is reviewed.

## 14. Fail-closed diagnostics and provenance

### SEM-FAIL-CLOSED-001 — Missing semantic proof is not a default

Unknown identities, dangling references, ambiguous models, incomplete model
mappings, unresolved executable parameters, incompatible signatures, and
unsupported representations are errors at the boundary that requires the
missing invariant. No phase may guess an identity or physical fallback.

### SEM-PROVENANCE-001 — Imported semantic identity has reproducible provenance

Imported entities record ecosystem, qualified declaration name, module,
source version, normalized declaration fingerprint, normalization contract,
and direct dependencies. Absolute local paths, timestamps, and importer
process details are attempt provenance and do not affect semantic identity.

### SEM-MASTERGRAPH-TRANSACTION-001 — Graph updates are atomic

A MasterGraph update validates stable keys, references, proposition scopes,
model totality, evidence compatibility, provenance, and typed edges before
publication. Failure leaves the graph root and all indexes unchanged.

Incremental reuse is legal only when the entity's stable semantic key and
complete normalized dependency identity match. A stale or tampered record
fails closed.

## 15. Normative requirement index

| Requirement | Subject |
| --- | --- |
| `SEM-VALUE-SPACE-001` | value-space meaning |
| `SEM-IDENTITY-001` | stable semantic identity |
| `SEM-DECLARATION-IDENTITY-001` | source-qualified declaration identity |
| `SEM-CONTENT-EQUIVALENCE-001` | content equivalence without merging |
| `SEM-IDENTITY-CAPABILITY-SEPARATION-001` | capability overlays |
| `SEM-UNIVERSE-001` | static universe metadata |
| `SEM-UNIVERSE-IMAX-001` | Lean `imax` preservation |
| `SEM-UNIVERSE-NONCUMULATIVE-001` | non-cumulative universes |
| `SEM-UNIVERSE-CLOSED-IMPORT-001` | closed imported universe expressions |
| `SEM-VALUE-EXPR-001` | structural value-space expressions |
| `SEM-STRUCTURAL-ASSOCIATION-001` | binary structural association |
| `SEM-CANONICAL-COLLECTION-001` | sequence collection semantics |
| `SEM-EQUALITY-STRATA-001` | semantic equality kinds |
| `SEM-DEFINITIONAL-EQUALITY-001` | contract-bound definitional equality |
| `SEM-ISOMORPHISM-NOT-IDENTITY-001` | isomorphism versus identity |
| `SEM-CONSTRUCTOR-001` | constructor application |
| `SEM-CONSTRUCTOR-NOT-FUNCTOR-001` | no implicit functor action |
| `SEM-MORPHISM-001` | exact morphism signatures |
| `SEM-EVALUATION-ORDER-001` | strict evaluation |
| `SEM-PRODUCT-001` | product semantics |
| `SEM-COPRODUCT-001` | coproduct semantics |
| `SEM-EXPONENTIAL-001` | callable/exponential semantics |
| `SEM-RECURSION-001` | recursion and totality |
| `SEM-THEORY-001` | algebraic theories |
| `SEM-OPERATION-001` | operation symbols |
| `SEM-RELATION-001` | relations versus predicates |
| `SEM-LAW-001` | quantified laws |
| `SEM-PROPOSITION-DEPENDENCY-001` | proposition dependencies |
| `SEM-MODEL-TOTALITY-001` | total model interpretations |
| `SEM-MODEL-EVIDENCE-001` | evidence/model compatibility |
| `SEM-MODEL-RESOLUTION-001` | deterministic model resolution |
| `SEM-EVIDENCE-QUALITY-001` | evidence trust status |
| `SEM-EVIDENCE-ERASURE-001` | static erasure |
| `SEM-DYNAMIC-EVIDENCE-001` | runtime dictionaries |
| `SEM-CAT-PARAMETERIZATION-001` | parameterized CatGraph |
| `SEM-MONOMORPHIZATION-001` | concrete MonoCatModule |
| `SEM-VECTOR-CONCRETION-001` | concrete vector elements |
| `SEM-RUNTIME-REIFIABILITY-001` | explicit reifiability |
| `SEM-IMPORT-EXECUTION-SEPARATION-001` | import versus execution |
| `SEM-RESOLUTION-POLICY-OVERLAY-001` | contextual implicit-model policy |
| `SEM-EFFECT-001` | observable effect identity |
| `SEM-PARTIALITY-001` | explicit failure semantics |
| `SEM-OPTIMIZATION-AUTHORITY-001` | operational rewrite authority |
| `SEM-REPRESENTATION-BOUNDARY-001` | semantic/physical boundary |
| `SEM-OWNERSHIP-BOUNDARY-001` | ownership layer boundary |
| `SEM-PHASE-SURFACE-001` | SurfaceGraph contract |
| `SEM-PHASE-BOUND-001` | BoundGraph contract |
| `SEM-PHASE-CAT-001` | CatGraph contract |
| `SEM-PHASE-MONO-001` | MonoCatModule contract |
| `SEM-PHASE-LIR-001` | LIR contract |
| `SEM-PHASE-TRANSACTION-001` | transactional phase failure |
| `SEM-LEAN-PROP-001` | Lean propositions |
| `SEM-LEAN-UNIVERSE-001` | Lean universe metadata |
| `SEM-LEAN-NORMALIZATION-001` | normalized import pipeline |
| `SEM-LEAN-SUPPORT-001` | import eligibility |
| `SEM-FAIL-CLOSED-001` | fail-closed semantics |
| `SEM-PROVENANCE-001` | stable import provenance |
| `SEM-MASTERGRAPH-TRANSACTION-001` | atomic graph updates |
