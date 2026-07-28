# Loom Semantic Charter v1

Status: **normative design charter**  
Scope: semantic identities and compiler-layer boundaries  
Version: 1

This charter fixes the vocabulary and phase boundaries that Loom's first
normative semantic schema must obey. It is deliberately smaller than a
language reference. It does not define source punctuation, target layouts, or
planned features as if they were implemented.

The charter governs the forthcoming MasterGraph Schema v1 and Semantic Kernel
Specification v1. Existing implementation artifacts conform where stated in
the conformance audit; otherwise they remain experimental or incomplete.

## 1. Semantic ontology

### SEM-CHARTER-VALUE-SPACE-001 — Loom semantics are not a Rust type ontology

Loom describes programs using value spaces, structures, relations, and
morphisms. Rust types, enums, arenas, and IDs are implementation mechanisms for
the compiler. They do not become Loom-level semantic categories merely because
the compiler represents them with Rust types.

In particular, the public Loom ontology does not acquire a universal `TypeId`.
A compiler-local typed ID is valid when it names one semantic category such as
a value space, theory, model, or morphism.

### SEM-CHARTER-MASTERGRAPH-001 — MasterGraph is target-independent

MasterGraph records stable semantic knowledge and provenance. It may contain
value-space expressions, parameterized constructors, morphism schemas,
algebraic theories, models, propositions, evidence, and import relationships.

It must not contain machine layouts, ABI locations, ownership atoms, cleanup
obligations, LIR values or blocks, backend entities, raw pointers, or
target-specific alignment. Mappings from MasterGraph identities into concrete
compiler structures belong to a separate compilation-session layer.

### SEM-CHARTER-CONSTRUCTOR-001 — A constructor is not automatically a functor

A parameterized value-space constructor such as `Vector<A>` maps value-space
arguments to value spaces. That fact alone supplies no action on morphisms and
no identity or composition laws.

Functorial behavior requires a separately named morphism schema and accepted
evidence for its laws. Constructors may instead be contravariant,
bifunctorial, constrained, relational, or have no lawful mapping action.

## 2. Theories, laws, models, and evidence

### SEM-CHARTER-LAW-001 — Laws are quantified propositions

An algebraic law retains its variables, terms, relation, and proposition
identity. It is not represented semantically as a runtime `() -> Bool`
function. Tests, finite enumeration, certificates, and imported theorems may
provide different kinds of evidence for a law without changing the law's
semantic form.

### SEM-CHARTER-MODEL-001 — Models are total interpretations

An algebraic model interprets every required sort and operation of exactly one
theory and supplies evidence for every required law. Missing, ambiguous, or
incompatible interpretations fail closed. Evidence quality remains explicit;
declared, tested, certificate-checked, trusted, and formally verified claims
must not be silently conflated.

### SEM-CHARTER-EVIDENCE-001 — Reifiability and evidence are independent

Semantic entities are classified independently along at least these axes:

```text
RuntimeReifiability:
    Never
    AfterConcreteInstantiation
    ConcreteRuntimeValue

EvidenceDisposition:
    NotEvidence
    StaticErased
    RuntimeDictionaryEligible

ImportSupport:
    Executable
    SemanticOnly
    Unsupported
```

A theory is normally never a runtime value. A parameterized carrier may become
reifiable after concrete instantiation. Static evidence is erased. Dynamic
evidence requested explicitly by a program may be materialized as a normal
runtime dictionary with ordinary representation, ABI, ownership, and drop
rules.

### SEM-CHARTER-EVIDENCE-ERASURE-001 — Static evidence ends before physical planning

Static theory, model, and proof identities authorize specialization,
operation selection, and certified rewrites. Raw theorems, laws, `ModelId`s,
and proof objects must not reach physical representation planning as machine
values.

After static evidence erasure, no static evidence may contribute a function or
block parameter, capture, representation component, ownership atom, stack
slot, or ABI field. Optimizer metadata may retain stable semantic evidence
identity when it cannot be observed by the running program.

An explicitly dynamic dictionary is not an exception to erasure: it is a
separately materialized runtime value authorized by semantic evidence.

## 3. Parameterization and concreteness

### SEM-CHARTER-PARAMETERIZATION-001 — CatGraph may remain parameterized

`CatGraph` may express parameterized mathematical morphisms and value-space
constructors. `Vector<A>` is a parameterized value-space constructor, not a
textual macro and not a promise of one universal runtime layout.

### SEM-CHARTER-MONOMORPHIZATION-001 — MonoCatModule is concrete

Specialization, evidence resolution, and monomorphization establish concrete
semantic identities at the `CatGraph -> MonoCatModule` boundary. Every value
that reaches representation classification must have a concrete value-space
identity and a representation that the selected compiler path can classify.

For the current direct-vector path, element size, alignment, stride, component
paths, ownership behavior, and drop behavior must all be known before physical
planning. Unresolved parameters fail closed. Loom does not silently introduce
boxing, vtables, runtime descriptors, or dynamic layouts as a fallback.

## 4. Representation and ownership

### SEM-CHARTER-REPRESENTATION-001 — Meaning and representation are separate

A mathematical value-space identity does not determine its machine layout.
Conversely, equal size, alignment, or pointer shape does not establish equal
semantic identity. Representation classification is a later, target-aware
compiler operation over already concrete semantic objects.

### SEM-CHARTER-OWNERSHIP-001 — Ownership is physical compiler state

Ownership atoms, borrow roots, cleanup sets, retain/release actions, storage
capabilities, and drop glue describe the safe physical realization of values.
They are not mathematical objects in MasterGraph. Semantic declarations may
state capabilities or laws whose selected implementation later induces an
ownership plan, but the plan itself belongs after semantic specialization.

## 5. Failure and knowledge boundaries

### SEM-CHARTER-FAIL-CLOSED-001 — Ambiguity and unsupported states fail closed

The compiler and import pipeline must reject unresolved or ambiguous semantic
states at the boundary where their invariant is required. They must not repair
missing meaning by guessing a model, equating compatible layouts, selecting an
arbitrary imported declaration, or introducing an implicit runtime
representation.

### SEM-CHARTER-IMPORT-001 — Importability is not executability

Imported knowledge and executable code have separate eligibility statuses.
An importer may preserve a declaration, proposition, universe parameter, or
dependency as semantic-only knowledge even when the physical compiler cannot
lower it.

Lean `Prop` belongs to the proposition/static-evidence domain. Lean `Type u`
may denote a universe-parameterized value-space sort whose universe binder is
compile-time metadata. An executable lowering requires a concrete supported
instantiation; unresolved universe polymorphism never becomes runtime data.

Unsupported dependent or higher-order constructions must receive a precise
`SemanticOnly` or `Unsupported` disposition. They must not be unsoundly
identified with a simpler executable Loom entity.

## 6. Phase contract

The normative semantic-to-physical boundary is:

```text
SurfaceGraph
    -> binding resolution
BoundGraph
    -> categorical elaboration
CatGraph
    -> specialization / monomorphization / evidence resolution
MonoCatModule
    -> static evidence erasure and semantic validation
Concrete evidence-erased MonoCatModule
    -> representation and ownership planning
LIR
    -> storage legalization and backend validation
native artifact
```

The names denote distinct representations with explicit validators, not one
mutable graph whose interpretation changes implicitly. Later phases may rely
only on invariants established by earlier phase contracts.

## 7. Change control

Changes to these charter rules require a versioned semantic decision and a
conformance update. Implementation expediency, source-syntax convenience, or
an external proof assistant's ontology is not sufficient reason to weaken a
boundary silently.

