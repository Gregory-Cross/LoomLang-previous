# Loom Language and Compiler Target Specification

**Version:** 0.2  
**Status:** Proposed target architecture and language contract  
**Date:** 2026-08-15  
**Scope:** Loom language, semantic/compiler integration, standard library boundary, runtime, compiler pipeline, validation, JIT, and AOT  
**Explicitly excluded:** MAE, SRE, LoomLab, and their discovery/promotion contracts

---

## 0. Document status and intended use

This document defines the **target state** of the Loom language and compiler. It is not a claim that every requirement is already implemented.

Current implementation conformance MUST be tracked in a separate, commit-pinned conformance matrix. Historical source and specifications are evidence for intended behavior and prior implementation, but do not override this target contract or the newer semantic authority.

Normative terms use the following meanings:

- **MUST / MUST NOT**: required for conformance.
- **SHOULD / SHOULD NOT**: expected unless a documented architectural reason justifies deviation.
- **MAY**: permitted but optional.
- **Deferred**: intentionally outside the first conforming implementation profile.

This specification incorporates the Loom Semantic Charter v1.2 and Semantic Kernel Specification v1.2 as controlling semantic authority. Where this document adds a surface-language, compiler-pass, runtime, or delivery requirement, it extends those semantic documents without weakening them.

### 0.1 Target profiles

The complete target is divided into delivery profiles without fragmenting semantic authority:

1. **Core Compiler Profile** — the hardened categorical-to-native compiler foundation.
2. **Public Language Profile** — generic value spaces, bounded AVSs, constructor matching, source-visible usage semantics, Vector map/fold, and a small Loom stdlib.
3. **Recursive AVS Profile** — recursive Algebraic Value Spaces, structural usage capabilities, stack-safe destruction, and `List`.
4. **Semantic Integration Profile** — MasterGraph/compiler bridge and controlled Lean imports.
5. **Core Library and Runtime Profile** — managed UTF-8 String, exact Rational, and the versioned microkernel/FFI surface.
6. **Portable Native Profile** — certified AOT emission from backend-legal LIR.
7. **Extended Numeric and Library Profile** — continued-fraction Real, optional BigInt-based arithmetic, broader persistent collections, and optional physical optimizations.

A profile may ship only when its own end-to-end conformance gates pass. Later profiles MUST NOT weaken earlier invariants.

### 0.2 Revision 0.2 summary

Version 0.2:

- replaces legacy algebraic-data terminology with **Algebraic Value Space (AVS)** where the semantic domain is constructed from categorical products, coproducts, unit, exponentials, or inductive fixed points;
- labels `CatGraph` **Target-Independent Categorical Program Semantics**, avoiding both the too-narrow “Pure Algebra” label and the overbroad “Pure Math” label;
- keeps `RepresentationClassifier` a core **Target-Bound Physical Realization** phase, independent of SRE;
- adds explicit contracts for finite-coproduct physical dispatch, constructor-path/tag mapping, recursive stack-safe destruction, loop-backedge ownership transactions, structural usage-capability derivation, borrowed versus consuming pattern elimination, branch-scoped refinements, and LIR usage-obligation preservation;
- restricts fixed-arity constructor parameters to declared meta-level constructor parameters that are fully saturated before executable physical planning;
- separates first-order theory support from later fixed-constructor theories such as `Functor1` and `Foldable1`;
- classifies ephemeral nursery construction and backend body sharing as optional, separately certified physical optimizations rather than foundational semantics;
- separates the initial exact `Rational` program from the later continued-fraction `Real` program.

---

## 1. Scope and exclusions

### 1.1 Included

This specification governs:

- source modules, declarations, imports, names, and lexical binding;
- value spaces, parameterized value-space constructors, products, coproducts, exponentials, and recursive declarations;
- morphisms, relations, computable predicates, decision procedures, effects, totality, and failure;
- algebraic theories, models, laws, propositions, evidence, and static or dynamic model selection;
- generic value-space parameters and monomorphization;
- user-defined Algebraic Value Spaces, constructors, and exhaustive pattern matching;
- source-visible consume, borrow, duplication, discard, and promotion semantics;
- the Pure-Loom standard library boundary;
- the compiler pipeline from source through native artifacts;
- callable materialization, effect auditing, usage/linearity auditing, representation classification, ownership planning, SSA LIR, validation, cleanup legalization, and code generation;
- the MasterGraph/compiler integration boundary and controlled Lean import path;
- the native runtime and FFI contract;
- the current bounded, certified categorical optimizer;
- JIT and AOT execution profiles;
- diagnostics, reproducibility, and conformance testing.

### 1.2 Excluded

The following are outside this document:

- MAE transformation authority;
- SRE structural-analysis contracts;
- LoomLab experimentation, discovery, and promotion;
- autonomous algorithm discovery claims;
- self-hosting as a near-term conformance requirement;
- general dependent types or dependent pattern matching;
- executable quotient types;
- full Mathlib import;
- proof reflection as ordinary runtime data;
- restoration of Pathfinder, the mutable-PCG optimizer, or dedicated surface recursion-scheme primitives;
- IEEE-754 floating-point as a Loom language foundation.

These exclusions do not reject future work. They prevent unrelated research programs from destabilizing the language/compiler target.

---

## 2. Authority and change control

### TARGET-AUTH-001 — Authority order

When sources disagree, the order of authority is:

1. Loom Semantic Charter and Semantic Kernel normative requirements;
2. this target specification;
3. a current, commit-pinned implementation and its passing conformance tests;
4. executable engineering sub-specifications derived from this document;
5. historical specifications and recovered source as design and behavioral evidence;
6. research prose as non-normative intent.

### TARGET-AUTH-002 — Target versus current status

A target requirement MUST NOT be labeled implemented without:

- an exact commit;
- an exact toolchain and feature configuration;
- focused positive and negative tests;
- an end-to-end vertical when the requirement is user-visible;
- a conformance entry naming the enforcing source and tests.

### TARGET-AUTH-003 — Versioned semantic decisions

Changes affecting semantic identity, canonical encoding, equality, effect observability, failure order, ownership meaning, or phase authority require:

- a versioned decision record;
- a specification revision;
- migration or rejection rules;
- updated conformance tests.

Implementation convenience, source punctuation, or an external proof assistant's ontology is insufficient reason to weaken a semantic boundary.

### TARGET-AUTH-004 — Historical recovery policy

Recovered source MAY supply:

- algorithms;
- tests and fixtures;
- intended behavior;
- diagnostics;
- edge cases;
- implementation lessons.

Recovered source MUST NOT silently reintroduce obsolete semantic identity, mutable phase mixing, unchecked representation decisions, weak ownership, raw FFI assumptions, or stale backend authority.

---

## 3. Core design axioms

### TARGET-SEM-001 — Meaning is not representation

A Loom value space, morphism, theory, model, proposition, or evidence record is target-independent semantic content. Machine layout, ABI, ownership atoms, field offsets, stack slots, retain/release actions, and backend entities are later compiler artifacts.

Equal physical layout never establishes semantic equality. One semantic value space may admit multiple explicit representations.

### TARGET-SEM-002 — No universal Loom `TypeId`

Loom has distinct semantic categories with category-specific identities. Compiler-local Rust types and arena IDs are implementation mechanisms, not a universal Loom ontology.

### TARGET-SEM-003 — Constructors are not functors

A parameterized constructor such as `Vector<A>` maps value-space arguments to value spaces. It supplies no implicit `map`, variance, identity law, or composition law. Functorial action requires a separate morphism schema, model, and accepted evidence.

### TARGET-SEM-004 — Propositions are not Booleans

A proposition is static semantic content. A Boolean is an executable value. Runtime branching over a proposition requires an explicit decision procedure and correctness evidence. A proof term is never silently cast to `Bool`.

### TARGET-SEM-005 — Laws are quantified propositions

A law retains its binders, terms, proposition identity, dependencies, and model interpretation. Tests, finite enumeration, certificates, trusted builtins, Lean kernel checking, and independent checking are distinct evidence methods; none changes the law's semantic form.

### TARGET-SEM-006 — Static evidence is erased

Static theories, models, laws, and proof evidence may authorize specialization and rewrites but MUST contribute no runtime parameter, closure capture, representation component, ownership atom, stack slot, ABI field, or LIR value.

Explicit dynamic model dispatch is a separate materialization of an ordinary runtime dictionary containing operations and distinguished values, not proof objects.

### TARGET-SEM-007 — Structural association is exact

Products, coproducts, conjunctions, operation argument trees, and other ordered structural forms preserve their declared binary association. Isomorphism may authorize transport; it does not collapse stable identity.

### TARGET-SEM-008 — Strict ordered evaluation

Loom is strict:

- arguments are evaluated before application;
- let-bound values are evaluated before their body;
- composition evaluates the inner morphism before the outer morphism;
- a conditional evaluates its condition and exactly one branch;
- a match evaluates its scrutinee once and exactly one arm;
- observable effect and failure order is preserved through every compiler phase.

### TARGET-SEM-009 — Failure is explicit

Operations state totality and failure behavior. Unsupported semantics, compilation-resource exhaustion, recoverable runtime failure, and fatal internal invariant violation are distinct categories.

There is no undefined language behavior. Unsupported or ambiguous states fail closed at the boundary requiring the missing invariant.

### TARGET-SEM-010 — Compiler phases are transactional

Every phase consumes a valid predecessor and either produces a complete validated successor or leaves the predecessor unchanged. No phase may publish a partially modified graph, module, semantic snapshot, layout plan, or native artifact.

### TARGET-SEM-011 — Algebraic Value Space terminology

An **Algebraic Value Space (AVS)** is a semantic value space constructed from explicit mathematical forms such as unit, finite products, finite coproducts, exponentials, and inductive fixed points. The term replaces legacy algebraic-data terminology in Loom because semantic identity is not a host-language type or a prescribed data layout.

Not every Loom value space is necessarily an AVS. Opaque capabilities, imported semantic-only domains, analytic spaces, geometric spaces, and other explicitly modeled domains may be valid value spaces without being introduced through the AVS declaration mechanism.

---

## 4. Program and module model

### TARGET-MOD-001 — Module identity

A source module has:

- a structured package/module name;
- source provenance;
- a content fingerprint;
- an ordered declaration sequence;
- an explicit import set;
- an explicit export/visibility surface.

Local filesystem paths and timestamps are diagnostic provenance, not semantic identity.

### TARGET-MOD-002 — Module kinds

Loom supports:

- **library modules**, which need no entry point;
- **executable modules**, which designate one entry definition;
- **semantic-only modules**, which may contribute theories, propositions, or evidence without executable values.

An empty or operationally useless but semantically valid library module MUST NOT be rejected merely because it performs no useful work.

### TARGET-MOD-003 — Import classes

Code imports and semantic-knowledge imports are distinct:

- a **code import** makes source definitions available to binding and linking;
- a **semantic import** makes MasterGraph declarations available to semantic resolution;
- importing semantic knowledge does not grant executable support;
- importing executable code does not automatically grant theorem or model authority.

### TARGET-MOD-004 — Deterministic linking

The linker MUST:

- resolve the complete module dependency plan before publication;
- preserve source provenance;
- remap copied graph IDs exhaustively and atomically;
- reject missing, ambiguous, cyclic, or duplicate bindings according to explicit diagnostics;
- produce the same linked graph independent of hash-map iteration or filesystem enumeration order.

The first public profile MAY require an acyclic module import graph. Mutual recursion is supported inside an explicit declaration group; cross-module recursive cycles are deferred unless separately specified.

### TARGET-MOD-005 — Compilation session

A `CompilationSession` owns at least:

- selected target identity;
- runtime ABI version;
- optimizer configuration;
- evidence policy;
- resource-failure policy;
- semantic snapshot identity;
- compiler capability version;
- deterministic seed/configuration where relevant.

These values remain fixed for one compilation result. A target or evidence policy cannot be substituted after a typestate has been established.

---

## 5. Parser and source-surface boundary

The parser architecture is not a redevelopment focus. Loom retains a small structural, prefix-oriented parser and extends it only where new declarations and patterns require additional syntax.

### TARGET-PARSE-001 — Parser responsibility

The parser MUST:

- preserve every source element in order;
- preserve source spans and module provenance;
- preserve literal spelling needed for diagnostics and canonical elaboration;
- preserve delimiter/container distinctions used by the selected surface grammar;
- produce a complete `SurfaceGraph`;
- avoid binding, model resolution, representation choice, ownership planning, or semantic guessing.

### TARGET-PARSE-002 — Body completeness

Every function, lambda, block, or declaration body containing multiple elements MUST preserve the full ordered body sequence. The final expression may be separately identified, but no preceding declaration or expression may disappear.

This is the permanent regression invariant behind the historical “Russian Doll” bug.

### TARGET-PARSE-003 — Structural syntax

The language remains structurally parsed and prefix-oriented. It MUST NOT require an infix-precedence parser for core semantics.

Exact punctuation is versioned surface syntax. The semantic abstract forms defined below are authoritative even if delimiters are refined.

### TARGET-PARSE-004 — Parser evolution

Parser changes MUST be limited to:

- representing a newly ratified abstract form;
- preserving additional provenance;
- improving diagnostics;
- eliminating a demonstrated ambiguity or fidelity defect.

A parser rewrite is not authorized merely because a different syntax is aesthetically attractive.

### 5.1 Required abstract source forms

The public language profile must be able to express:

- module/import/export declarations;
- value-space and constructor declarations;
- morphism/function declarations;
- local binding;
- application;
- conditionals;
- pattern matching;
- theory declarations;
- model/implementation declarations;
- law/proposition references and evidence declarations;
- explicit value-space parameters;
- explicit dynamic model requests;
- source-visible usage operations where required.

Illustrative syntax may continue to use forms such as `fn{}`, `let{}`, `match{}`, `struc{}`, and `impl{}`, but punctuation is not the semantic authority of this document.

---

## 6. Semantic entities

### TARGET-ENTITY-001 — Value-space expressions

The target semantic expression language includes:

```text
ConcreteValueSpace
ValueSpaceParameter
ConstructorApplication
Product(left, right)
Coproduct(left, right)
Exponential(domain, codomain)
Unit
```

Every expression preserves ordered structure and exact semantic identity.

### TARGET-ENTITY-002 — Value-space constructors

A value-space constructor declares:

- a stable declaration identity;
- ordered value-space parameters;
- fixed parameter arity;
- universe metadata where required;
- a result value-space family;
- reifiability and compiler-support overlays.

Application is exact substitution. Arity mismatch or unresolved executable substitution is a compile-time error.

### TARGET-ENTITY-003 — Morphisms and schemas

A concrete morphism has:

- one exact domain;
- one exact codomain;
- totality contract;
- effect signature;
- failure signature where partial;
- computability disposition;
- provenance.

A morphism schema may bind ordered universe parameters, value-space parameters, constructor parameters, and evidence requirements. Executable monomorphization supplies a total substitution for every requirement.

### TARGET-ENTITY-004 — Relations, predicates, and decisions

The semantic system distinguishes:

- **mathematical relation** — proposition-valued and not necessarily decidable;
- **computable predicate** — executable morphism producing `Bool`;
- **decision procedure** — predicate plus evidence connecting its result to a proposition family.

No phase may infer decidability from the existence of a relation name.

### TARGET-ENTITY-005 — Algebraic theories

A theory is a static many-sorted specification containing ordered:

- universe parameters;
- theory parameters;
- theory sorts;
- operation symbols;
- relation symbols;
- laws;
- explicit parent extensions/inclusions.

A theory is never a runtime object and never defines one machine layout for its models.

### TARGET-ENTITY-006 — Models

A model is a complete interpretation of exactly one theory. It MUST:

- interpret each required sort exactly once;
- interpret each operation exactly once;
- interpret each relation exactly once where present;
- supply accepted evidence for every required law exactly once;
- contain no missing, duplicate, extra, or incompatible mapping.

Partial models require a distinct future entity and MUST NOT inhabit the complete model type.

### TARGET-ENTITY-007 — Evidence

Evidence records:

- exact proposition identity;
- exact model identity where applicable;
- verification method;
- checker identity and version where applicable;
- environment fingerprint;
- checked artifact or certificate identity;
- explicit assumptions;
- provenance;
- runtime disposition.

Evidence methods are not collapsed into a single confidence number.

### TARGET-ENTITY-008 — Equality strata

Loom distinguishes:

1. identical declaration;
2. definitional equality under a named, versioned normalization contract;
3. propositionally evidenced equality;
4. explicit isomorphism with inverse evidence;
5. physical representation compatibility, which is outside semantic equality.

Equal content fingerprints do not automatically merge declarations.

---

## 7. Generic value spaces and specialization

### TARGET-GEN-001 — Parameter classes remain distinct

The compiler MUST distinguish:

- universe parameters;
- value-space parameters;
- fixed-arity value-space-constructor parameters;
- theory sorts;
- theory parameters;
- evidence/model parameters.

A shared source spelling does not permit substitution across these categories.

### TARGET-GEN-002 — Supported generic scope

The first complete generic system supports:

- generic AVS declarations such as `Option<A>`, `Result<A,E>`, and `List<A>`;
- generic morphism schemas such as `map<A,B>`;
- declared fixed-arity constructor parameters such as unary `F<_>`;
- constraints expressed as explicit theory/model requirements;
- deterministic specialization of every executable use.

A fixed-arity constructor parameter is a **meta-level value-space-constructor parameter**, not an arbitrary runtime value and not a general higher-kinded unification variable. It has a declared arity, may appear only in well-formed saturated applications, and must be substituted before executable physical planning.

The first implementation need not support:

- arbitrary dependent types;
- arbitrary higher-rank polymorphism;
- inferred kinds beyond declared constructor arity;
- partial constructor application;
- polymorphic recursion;
- runtime-erased unknown-layout generics;
- arbitrary higher-order constructor unification.

### TARGET-GEN-003 — Exact substitution

Substitution records are ordered, category-specific, and complete. Executable specialization fails on:

- unresolved parameters;
- wrong arity;
- unsaturated constructor application;
- universe mismatch;
- missing or ambiguous model evidence;
- unsupported recursive representation;
- unclassifiable concrete value space.

The compiler MUST NOT repair a failed substitution by silently boxing, widening, erasing a parameter, selecting an arbitrary model, or introducing an implicit runtime descriptor.

### TARGET-GEN-004 — Monomorphization identity

A specialization identity includes at least:

- generic declaration identity;
- concrete universe/value-space/constructor substitutions;
- exact selected model identities;
- accepted evidence identities and policy;
- effect/failure specialization where it changes executable behavior;
- compiler capability version.

Two specializations with equal native ABI remain semantically distinct when their substitutions differ.

### TARGET-GEN-005 — Static versus dynamic models

Static model resolution is the default. It selects one exact model, specializes operations, and erases evidence.

Dynamic model selection occurs only through an explicit source request. It materializes a runtime dictionary after its semantic schema is fixed. A dynamic dictionary does not make value-space layout generic.

### TARGET-GEN-006 — Constructor-parameter saturation

By the validated `ResolvedMonoCatModule` boundary:

- every executable constructor parameter has one concrete declared constructor substitution;
- every application such as `F<A>` is saturated and resolves to one concrete applied value-space expression such as `Vector<A>`;
- every value-space argument required for execution is concrete;
- no constructor variable, kind placeholder, or unsaturated application remains in evidence-erased executable semantics.

An unresolved constructor parameter may remain only in semantic-only knowledge that cannot cross the executable boundary.

### TARGET-GEN-007 — Semantic specialization precedes physical sharing

Semantic specializations remain distinct through MonoCat, evidence resolution, diagnostics, and conformance even when later physical plans are equivalent. Optional native-body sharing may occur only after complete representation, ownership, status, and backend-legal equivalence has been established. Equal ABI or equal layout alone is insufficient.

## 8. Algebraic Value Spaces, constructors, and patterns

### TARGET-AVS-001 — Named Algebraic Value Spaces

The source language supports named finite AVSs built from:

- unit constructors;
- product constructors;
- coproduct alternatives;
- named or positional fields;
- generic value-space parameters;
- mutually recursive declaration groups.

Semantic identity is derived from the declaration, constructor family, ordered fields, and exact structural association—not from tag numbers, pointer shape, or memory layout.

### TARGET-AVS-002 — Constructor identity

Every constructor has:

- owner AVS declaration;
- stable ordinal within that declaration or declaration group;
- ordered field value-space expressions;
- source name and provenance;
- exact result value-space application;
- an exact semantic injection path into the owner’s binary coproduct structure.

Constructor names resolve lexically and module-wise before categorical elaboration. Physical tag values are later representation decisions.

### TARGET-AVS-003 — Product and coproduct elaboration

Nonrecursive product and coproduct declarations elaborate to the existing binary categorical product/coproduct core. N-ary source declarations use one explicit canonical binary association for semantic identity. The initial default is right association unless a versioned declaration contract states otherwise.

A physical representation may flatten a closed constructor family only through an explicit validated representation map. Such flattening does not reassociate or merge the semantic AVS.

### TARGET-AVS-004 — Pattern forms

The first complete pattern system supports:

- wildcard patterns;
- binder patterns;
- literal patterns for supported scalar literals;
- constructor patterns;
- product/field patterns;
- nested combinations of the above.

Guards, or-patterns, view patterns, dependent patterns, and arbitrary active patterns are deferred unless separately specified.

### TARGET-AVS-005 — Match semantics

A match:

- evaluates the scrutinee exactly once;
- selects exactly one arm;
- binds pattern variables only within that arm;
- preserves source arm order where overlap is legal;
- rejects non-exhaustive matches by default for closed finite constructor families;
- diagnoses unreachable or redundant arms;
- lowers constructor choice to categorical `Case` and semantic projections, not source-visible tag arithmetic.

### TARGET-AVS-006 — Borrowing and consuming elimination

Pattern elimination has an explicit semantic mode:

- **borrowing elimination** exposes dominated borrows of active constructor fields and leaves the parent ownership obligation intact;
- **consuming elimination** consumes the parent obligation and atomically transfers the complete set of active child obligations.

Partial destructive extraction is rejected unless a separately specified representation and usage contract proves it sound. A shared managed reference does not by itself authorize consuming elimination.

### TARGET-AVS-007 — Recursive declaration identity

Mutually recursive declarations are normalized and identified as one ordered declaration group. Internal references use member ordinals; external references use stable declaration keys. The compiler MUST NOT hash or publish recursive members independently and then repair circular identities afterward.

### TARGET-AVS-008 — Recursive representation policy

Recursive semantic identity is independent of physical indirection.

The initial supported physical policy is:

- every representation cycle contains an explicit compiler-selected indirection edge under a named, versioned `RecursiveIndirectionPolicy`;
- immutable recursive nodes use descriptor-backed managed heap storage;
- constructor publication occurs only after every owned field is initialized;
- recursive drop glue is tag-sensitive, descriptor-driven, and stack-safe;
- semantic sharing is legal only when usage capabilities authorize it;
- physical RC aliasing never creates semantic `Duplicable` authority;
- consuming extraction requires a proven unique semantic owner and a representation capability supporting total transfer;
- a borrow may escape only through explicit promotion/retain;
- no arbitrary boxing is introduced to repair an unresolved semantic parameter.

This policy allows `List<A>` without making `Box` part of its semantic meaning. Alternative unique, arena, compact, or region representations may be added later as explicit profiles.

### TARGET-AVS-009 — Constructor-family representation map

Every materialized closed constructor family has a validated map containing at least:

```text
ConstructorIdentity
    <-> SemanticInjectionPath
    <-> PhysicalVariantTag
    <-> ActivePayloadRegion
    <-> VariantOwnershipProfile
```

The map is target- and representation-specific. Tag values, payload offsets, and dispatch strategy never participate in AVS semantic identity.

### TARGET-AVS-010 — Cyclic runtime values

The first recursive AVS profile guarantees finite constructed values and shared DAGs. General cyclic data values require a separately specified construction, publication, tracing/collection, equality, and destruction contract and are deferred.

## 9. Functions, closures, and recursion

### TARGET-FN-001 — Functions are morphisms

A function declaration denotes a morphism or morphism schema with one exact semantic domain and codomain. Multiple source parameters are represented by an explicit source application convention and a derived product tree or curried structure.

### TARGET-FN-002 — First-class callables

The language supports:

- static function references;
- captured closures;
- currying and uncurrying;
- dynamic evaluation;
- nested closures;
- recursive closures;
- explicit dynamic dictionary methods.

Callable semantic identity is not reconstructed from physical pointer shape.

### TARGET-FN-003 — Closure semantics

A closure semantically consists of a callable code identity plus an ordered capture mapping. Physical representation normally contains:

```text
FunctionRef
EnvironmentRef
```

but this pair is a representation, not the exponential value-space identity.

Nested closures retain separate environment ownership boundaries. Physical layout may reorder fields inside one environment but MUST NOT recursively flatten independently owned environments.

### TARGET-FN-004 — Recursion

The language supports:

- static self recursion;
- mutual recursion through an explicit declaration group;
- captured recursion via `CurrentClosure` semantics;
- general fixed-point recursion;
- tail iteration through `Iterate` or an equivalent categorical loop form.

General recursion has `GeneralRecursive` or unknown totality unless separately proved. Well-formed recursion does not imply termination.

### TARGET-FN-005 — Tail lowering

A semantically tail-recursive call MAY lower to an internal loop only if status, effect, cleanup, ownership transfer, and entry-prologue behavior are preserved. The loop MUST NOT re-enter the native function prologue.

### TARGET-FN-006 — No mandatory surface recursion schemes

`cata`, `ana`, `hylo`, `para`, and related recursion-scheme names may exist as library abstractions or recognized internal patterns. They are not required surface-language primitives.

### TARGET-FN-007 — Loop-backedge usage and ownership transaction

Every tail-call-to-loop lowering over managed, affine, relevant, or linear values has two explicit plans:

1. `UsageLinearityAudit` produces a target-independent `LoopBackedgeUsagePlan` describing current obligations, next-iteration obligations, borrows, promotions, and required consumptions.
2. After target signing and representation selection, `OwnershipElaborator` derives a physical `LoopBackedgeOwnershipPlan` describing moves, retains, releases, cleanup, and loop-header ownership modes.

At each backedge the lowerer MUST:

1. evaluate next-iteration arguments while current obligations remain valid;
2. identify moves, borrows, promotions, and unchanged loop-carried obligations;
3. establish the complete next semantic and physical state;
4. atomically commit the parallel transfer;
5. discharge every current obligation not transferred;
6. bind the new obligations to loop-header parameters;
7. jump without re-running ABI entry setup.

A failure while preparing next arguments cleans the current iteration frame exactly once and publishes no partial next-iteration state. Validation rejects double-live owners, abandoned linear/relevant obligations, borrow-root loss, and backedges lacking either complete plan.

## 10. Effects, failure, usage, and linearity

### TARGET-EFFECT-001 — Effect signatures

Every executable morphism has an ordered effect signature covering every behavior made observable by the active language profile, including as applicable:

- allocation;
- mutation;
- input/output;
- recoverable status production;
- explicit trap/panic;
- ownership timing;
- user-defined effects.

Equal domain and codomain do not make morphisms interchangeable when effects differ.

### TARGET-EFFECT-002 — Totality and failure

Each morphism declares one of:

- `ProvenTotal`;
- `TotalUnderPrecondition(proposition)`;
- `StatusPartial(failure_signature)`;
- `GeneralRecursive`;
- `Unknown`.

A context requiring totality rejects `Unknown` and incompatible partiality.

### TARGET-EFFECT-003 — Semantic usage capabilities

Source-level usage is defined by two independent semantic capabilities:

- **Duplicable** — the value may be duplicated semantically;
- **Discardable** — the value may be discarded semantically.

Their combinations produce:

| Duplicable | Discardable | Usage class | Per reachable path |
|---|---|---|---|
| yes | yes | unrestricted | zero or more authorized uses |
| no | yes | affine | zero or one consumption |
| yes | no | relevant | one or more authorized uses |
| no | no | linear | exactly one authorized consumption |

The compiler may derive these capabilities from builtins or selected models. It MUST NOT infer them from pointer size, RC representation, host-language traits, or accidental copyability of a machine word.

### TARGET-EFFECT-004 — Consume, borrow, and promote

The source semantics include, whether explicit in syntax or inferred under an unambiguous rule:

- **consume** — transfer the value's semantic use/ownership obligation;
- **borrow** — create a scoped non-owning observation that cannot outlive its root;
- **promote/retain** — convert an escapable borrow into a new owned obligation when the selected representation supports promotion;
- **duplicate** — create a second semantic use only under `Duplicable` authority;
- **discard** — end an unused semantic obligation only under `Discardable` authority.

These are semantic usage operations. Physical retain/release and cleanup are derived later.

### TARGET-EFFECT-005 — Branch and loop usage

The usage audit MUST validate:

- all branch-specific obligations;
- ownership/usage-compatible join values;
- loop-carried obligations and complete `LoopBackedgeUsagePlan`s;
- borrow-root dominance and lifetime;
- exact consumption on every reachable path;
- no duplication without authority;
- no implicit discard without authority;
- no use after consume;
- no borrow escape without promotion.

### TARGET-EFFECT-006 — Language `Result` versus runtime status

`Result<A,E>` is an ordinary Loom coproduct value. `LoomStatus` is the native runtime/host failure ABI. They are distinct.

A compiler/runtime bridge MAY translate a declared failure signature into a `Result`-returning library wrapper. It MUST NOT silently reinterpret arbitrary status codes as user values or allow host exceptions to cross the FFI boundary.

### TARGET-EFFECT-007 — Structural capability derivation

For an AVS whose constructors and fields are closed and known, usage capabilities are derived structurally unless an explicit evidenced model states a different lawful operation:

- a product is duplicable iff every component is duplicable;
- a product is discardable iff every component is discardable;
- a closed coproduct is duplicable iff every possible active alternative is duplicable;
- a closed coproduct is discardable iff every possible active alternative is discardable;
- a recursive AVS is evaluated as the least fixed point of the same field-capability equations.

For the canonical list profile:

```text
Duplicable(List<A>)  iff Duplicable(A)
Discardable(List<A>) iff Discardable(A)
```

Physical shareability is separate. Copying an RC handle is not a semantic duplication operation unless the AVS has `Duplicable` authority.

### TARGET-EFFECT-008 — Usage obligations survive lowering

The semantic audit emits explicit, stable usage obligations for affine, relevant, and linear values. Later phases may refine an obligation into physical ownership actions, but MUST NOT erase or fabricate its discharge.

A relevant or linear obligation is discharged only by an authorized semantic consumer such as transfer to a callee, return to a caller, protocol completion, constructor transfer, or another operation named by the obligation contract. A compiler-inserted no-op “sink” does not count as a semantic use.

## 11. Core value spaces and numeric foundation

### TARGET-CORE-001 — Required scalar and structural values

The core target includes:

- `Unit`;
- `Never`;
- `Bool`;
- `Int`;
- `Ordering`;
- `Char`;
- binary product and coproduct;
- callable/exponential values;
- named library carriers defined below.

### TARGET-CORE-002 — Integer standard

`Int` is signed 64-bit two's-complement integer (`i64`) in the target core.

Default arithmetic is checked:

- addition, subtraction, multiplication, and negation report overflow;
- division reports division by zero and signed overflow;
- remainder follows the exact documented signed convention;
- shifts validate shift count;
- no primitive invokes undefined host behavior.

Wrapping, saturating, or unchecked machine arithmetic must use separately named operations with explicit semantics. `Int` is not silently arbitrary precision.

A future `BigInt` is a library value space, not a retroactive redefinition of `Int`.

### TARGET-CORE-003 — No floating-point foundation

`f32` and `f64` are not Loom core value spaces and MUST NOT be introduced as accidental public primitives, universal numeric carriers, or semantic optimizer assumptions.

Compiler telemetry or external FFI may use host floating point only outside Loom semantic authority and under explicit boundary contracts.

### TARGET-CORE-004 — Rational

`Rational` is an exact normalized fraction within the representable `Int` range:

```text
numerator: Int
denominator: positive Int
```

Canonical form requires:

- denominator greater than zero;
- greatest-common-divisor reduction;
- zero represented as `0/1`;
- unique sign placement in the numerator.

Construction with denominator zero fails explicitly. Arithmetic uses checked intermediates and returns an explicit overflow/failure result or status. It never silently rounds.

A later arbitrary-precision rational may be built over `BigInt` without changing `Rational64` identity.

### TARGET-CORE-005 — Continued-fraction Real

The intended approximate-real value space uses lazy continued fractions and Gosper-style homographic/bi-homographic transforms. It is not implemented by IEEE binary floating point.

A conforming `Real` profile MUST specify:

- canonical stream or normalized finite representation rules;
- productive arithmetic and comparison behavior;
- approximation requests and termination conditions;
- explicit interval/error evidence;
- behavior for undecidable equality or order at finite precision;
- resource limits and status behavior.

`Real` is deferred from the first public language profile but remains an explicit language target rather than research-only prose.

### TARGET-CORE-006 — Character and String

`Char` is a Unicode scalar value.

`String` is an immutable, managed sequence of valid UTF-8 bytes with:

- length-aware representation;
- no implicit NUL termination;
- no implicit Unicode normalization;
- byte equality as the default structural equality model;
- separately named normalization-aware equality where required;
- distinct `byte_length`, `scalar_count`, and later grapheme operations;
- validated construction from external bytes;
- explicit ownership across FFI.

FFI strings use pointer-plus-length or an equivalent versioned descriptor. Raw `const char*` alone is not a normative String ABI.

### TARGET-CORE-007 — Raw pointers

Raw pointers are not ordinary public Loom values. FFI capabilities may expose opaque handles with explicit ownership, lifetime, effect, and failure contracts. Pointer arithmetic is outside the core language.

---

## 12. Theories, models, and source-facing algebra

### TARGET-ALG-001 — Surface theory declarations

The public language profile must provide a stable abstract form for declaring:

- theory sorts and parameters;
- operations and relations;
- quantified laws;
- explicit theory extensions;
- source application convention.

Exact punctuation may remain provisional until its semantic lowering is proven.

### TARGET-ALG-002 — Surface model declarations

A model/implementation declaration binds a concrete value space or constructor and concrete morphisms to a theory. Compilation verifies total interpretation and evidence before the model becomes eligible.

### TARGET-ALG-003 — Model resolution

Resolution order is deterministic and policy-bound:

1. explicit named model selection;
2. local/module-scoped eligible model overlay;
3. imported MasterGraph resolution policy.

Implicit resolution succeeds only with exactly one eligible model. Zero candidates and multiple candidates are compile-time errors.

### TARGET-ALG-004 — Static and dynamic dispatch

Static resolution specializes and erases evidence. Dynamic model dispatch requires an explicit source request and produces a represented dictionary after semantic resolution.

No runtime dictionary is created merely because a theory or model exists.

### TARGET-ALG-005 — Initial first-order theory library

The first source-facing theory set SHOULD include:

- `Equality` / `Eq`;
- `Ordering` / `Ord`;
- `Show`;
- `Parse`;
- `Semigroup`;
- `Monoid`.

These fit the initial first-order many-sorted semantic profile and do not require a general constructor parameter over value-space families.

### TARGET-ALG-006 — Tests are evidence, not laws

Property tests and finite enumeration may produce `Tested` evidence. They do not create, replace, or strengthen the underlying proposition or law.

### TARGET-ALG-007 — Fixed-constructor theory profile

`Functor1`, `Foldable1`, and similar theories over a declared unary constructor parameter are a distinct profile. They become executable only after:

- fixed-arity constructor parameters are represented explicitly;
- every constructor application is saturated;
- `TARGET-GEN-006` concretion passes;
- the compiler or MasterGraph bridge has a reviewed representation for the profile;
- model operations and laws are separately evidenced.

This profile does not claim general higher-kinded abstraction or import of arbitrary higher-order Lean structures. `Applicative` and `Monad` remain deferred until the fixed-constructor profile is stable.

## 13. Standard library target

### TARGET-STDLIB-001 — Pure-Loom preference

Library behavior expressible safely and efficiently in Loom SHOULD be implemented in Loom source so that it remains visible to the compiler's semantic and optimization machinery.

The native runtime remains a microkernel for operations that fundamentally cross the host boundary or require low-level allocation/ABI support.

### TARGET-STDLIB-002 — Initial carrier library

The public language profile includes:

- `Pair<A,B>` as a thin named view over the chosen binary product association;
- `Triple<A,B,C>` with an explicit association;
- `Option<A>`;
- `Result<A,E>`;
- `Either<A,B>`;
- `Vector<A>` for supported concrete element representations;
- `String` when the String profile is enabled.

The recursive language profile adds:

- `List<A>`;
- recursive tree examples sufficient to validate general recursive AVSs.

### TARGET-STDLIB-003 — Required operations

The initial source library SHOULD provide at least:

**Option**
- `map`, `bind`, `unwrap_or`, `is_some`, `is_none`.

**Result**
- `map`, `map_error`, `bind`, `unwrap_or`.

**Either**
- left/right mapping and case elimination.

**Vector**
- construction from a bounded source sequence;
- `length`;
- borrowed `get`;
- explicit promoted/owned retrieval where supported;
- consuming `map`;
- generic `fold` with explicit accumulator usage/effect contract.

**List**
- `map`, `filter`, `fold_left`, `fold_right`, `append`, `length`, `reverse`, `head`, `tail`.

### TARGET-STDLIB-004 — Vector semantics

`Vector<A>` is a semantic constructor independent of uniqueness or storage.

For a concrete `Vector<A>` representation, the classifier must know:

- element size, alignment, and stride;
- complete physical component paths;
- element ownership and drop profile;
- vector descriptor identity;
- construction, failure cleanup, borrow, promotion, map, and fold contracts.

Construction is transactional:

```text
Raw -> Initializing(initialized_prefix) -> Published
```

Failure destroys exactly the initialized prefix and never reads uninitialized storage.

### TARGET-STDLIB-005 — Map and Set

Generic `Map<K,V>` and `Set<A>` are deferred until:

- `Ord`/hash/equality model selection is stable;
- recursive or persistent node representation is conforming;
- key equality and hash congruence are explicit;
- iterator and ownership behavior is specified.

### TARGET-STDLIB-006 — No opaque stdlib shortcuts

An FFI implementation MAY back a stdlib operation only when its semantic signature, effects, failure, ownership, and operational equivalence are explicit. The compiler MUST NOT treat an opaque host helper as pure or total merely because it is named like a standard operation.

---

## 14. Normative compiler pipeline

The target pipeline consists of distinct consuming representations and mandatory validation boundaries.

```text
Source modules
    -> Parse
SurfaceGraphSet
    -> Deterministic import/link planning
LinkedSurfaceGraph
    -> Binding
BoundGraph
    -> Categorical elaboration
CatGraph
    Target-Independent Categorical Program Semantics
    -> Specialization / monomorphization / static model resolution
ResolvedMonoCatModule
    Concrete Semantic Specialization
    -> Static evidence erasure + semantic signature validation
EvidenceErasedMonoCatModule
    -> Optional bounded certified categorical optimization
OptimizedMonoCatModule
    -> CallableMaterialization
CallableMaterializedMonoCatModule
    -> EffectAudit
EffectAuditedMonoCatModule
    -> UsageLinearityAudit
UsageAuditedMonoCatModule
    Final Target-Independent Operational Admissibility
    -> Target signing
TargetSignedMonoCatModule
    -> RepresentationClassifier
RepresentationClassifiedMonoCatModule
    Target-Bound Physical Realization
    -> OwnershipElaborator
LowerableMonoCatModule
    -> SSA lowering with private feedback transaction
LirModule
    Represented SSA Execution
    -> Structural / SSA validation
ValidatedLirModule
    -> Ownership and usage-obligation validation
OwnershipValidatedLirModule
    -> Storage legalization + backend preflight
BackendLegalLirModule
    -> LIR interpreter / JIT / AOT
Execution artifact
```

`RepresentationClassifier` is core compiler infrastructure. It is not SRE, does not discover alternative mathematical structures, and does not carry research-system authority.

### TARGET-PIPE-001 — SurfaceGraph

`SurfaceGraph` contains source-oriented constructs, unresolved names, patterns, declarations, imports, and provenance. It contains no target layout or ownership plan.

### TARGET-PIPE-002 — BoundGraph

`BoundGraph` resolves every executable source name to a stable bound identity under lexical scope, module imports, and shadowing. Later phases MUST NOT rediscover identity through string lookup.

### TARGET-PIPE-003 — CatGraph

`CatGraph` is **Target-Independent Categorical Program Semantics**: point-free, structural, pre-representation, and capable of expressing computation over many mathematical structures and relations. It may remain parameterized and may carry target-independent effect, totality, and scoped-refinement metadata. It contains no fabricated concrete signature, target layout, ownership atom, ABI, or backend entity.

CatGraph is not the universal store of mathematical knowledge; MasterGraph has that separate role.

### TARGET-PIPE-004 — MonoCat specialization

The Cat-to-Mono boundary resolves:

- concrete executable value-space identities;
- complete value-space and constructor-parameter substitutions;
- morphism-schema substitutions;
- static model selection;
- evidence policy;
- specialization identity;
- exact semantic callable signatures.

Unresolved executable parameters fail before representation planning.

### TARGET-PIPE-005 — Evidence erasure

Static evidence is replaced by the selected concrete operation or retained only as unobservable compiler metadata. A validator rejects every residual static evidence value before callable materialization.

### TARGET-PIPE-006 — Certified optimization

The optional categorical optimizer runs only on semantically settled, eligible regions. Its output remains a MonoCat semantic program and is independently certificate-checked before substitution. Branch-scoped refinement metadata may authorize local side conditions only within its exact dominated region.

### TARGET-PIPE-007 — CallableMaterialization is a real pass

`CallableMaterialization` is a mandatory, independently tested pass. It is not a pass-through marker.

It consumes an evidence-erased, semantically typed module and produces explicit callable topology:

- every first-class callable has an explicit definition/helper identity;
- static and indirect call sites are distinguished;
- currying/uncurrying/evaluation helpers are explicit;
- capture sets and logical capture paths are complete;
- recursive self-reference uses explicit `CurrentClosure` semantics;
- the complete call graph is available;
- implicit callable-producing constructs no longer remain.

It MUST NOT choose stack offsets, heap addresses, pointer widths, ABI registers, or final environment layout. Those remain physical planning concerns.

### TARGET-PIPE-008 — EffectAudit is a real pass

`EffectAudit` is a mandatory, independently tested pass. It computes and validates for every reachable definition and node:

- ordered effect signature;
- totality contract;
- failure/status signature;
- call compatibility;
- branch and loop effect joins;
- hidden environment effects;
- optimizer-preserved effect equivalence.

It rejects missing, contradictory, reordered, or illegally weakened effects. Its output typestate is required by every later pass.

### TARGET-PIPE-009 — UsageLinearityAudit is a real pass

`UsageLinearityAudit` consumes the effect-audited module and validates:

- duplication and discard authority;
- consume paths;
- borrow scopes and roots;
- promotion requirements;
- branch joins;
- loop-carried usage and target-independent `LoopBackedgeUsagePlan`s;
- callable captures;
- dictionary method escape;
- recursive-value projections;
- structural AVS capability derivation;
- explicit relevant/linear usage obligations.

LIR ownership validation cannot substitute for this semantic audit. The output is the final target-independent semantic artifact eligible for physical planning.

### TARGET-PIPE-010 — Target signing

The selected target, runtime ABI, resource-failure policy, and relevant physical policy versions are attached exactly once before representation classification. Later phases cannot substitute a layout-compatible target.

### TARGET-PIPE-011 — Representation classification

The classifier consumes concrete, target-signed, usage-audited semantics and produces immutable:

- representation identities;
- physical component trees;
- size/alignment/stride;
- direct/indirect/zero-sized passing mode;
- callable entry ABI schemas;
- product/coproduct layouts and constructor-family maps;
- vector/recursive/dictionary descriptors;
- closure environment layout candidates;
- layout fingerprints.

It fails closed when no supported representation exists. It never changes semantic identity, invents semantic structure, or acts as an SRE analysis service.

### TARGET-PIPE-012 — Ownership elaboration

Ownership elaboration derives physical obligations from semantic usage and representation:

- ownership atoms;
- borrow roots;
- move/copy/retain/release actions;
- cleanup sets;
- publication capabilities;
- drop glue;
- parameter/result ownership modes;
- storage-specific transfer legality;
- physical `LoopBackedgeOwnershipPlan`s derived from audited usage plans.

Pointer equality never merges ownership atoms.

### TARGET-PIPE-013 — SSA lowering

SSA lowering interprets MonoCat wiring in a function/control-flow context. It may use a private move-based feedback transaction for provisional storage promotion, but MUST NOT mutate the published classified input.

The lowering builder enforces atomic construction of instructions, values, blocks, and terminators. Finite constructor-family dispatch may lower to a switch, balanced tree, or linear chain according to target policy while preserving the constructor-family representation map.

### TARGET-PIPE-014 — LIR validation

Raw LIR cannot reach a backend. Validation covers:

- instruction ownership by exactly one block;
- reachability;
- terminator completeness;
- valid CFG targets and block arguments;
- single assignment;
- same-block ordering;
- dominance;
- call signatures;
- sum control flow;
- status behavior;
- loop-backedge ownership-plan consistency;
- semantic usage-obligation preservation;
- no malformed IDs or panic-prone references.

### TARGET-PIPE-015 — Ownership and usage-obligation validation

Validation covers:

- call/return parameter and result ownership;
- consumed/borrowed alias conflicts;
- exact-once transfer;
- relevant/linear authorized use;
- borrow-root dominance;
- static/immortal values;
- phi/join compatibility;
- cleanup on every normal and failure edge;
- dictionary, closure, vector, coproduct, and recursive descriptor behavior.

### TARGET-PIPE-016 — Backend legalization

Storage legalization and backend preflight produce the only backend-authorized artifact. `BackendLegalLirModule` retains the logical ownership report, semantic usage-obligation report, and exact cleanup plan.

### TARGET-PIPE-017 — Transactional phase reports

Every phase produces a deterministic report containing:

- predecessor and successor identity;
- configuration identity;
- diagnostics;
- validation results;
- fallback or rejection reason;
- relevant certificate or plan fingerprints.

## 15. MasterGraph and compiler integration

### TARGET-MG-001 — Immutable semantic authority

The compiler consumes an immutable validated MasterGraph snapshot. MasterGraph contains semantic identity, theories, models, propositions, evidence, provenance, and typed semantic edges. It contains no physical compiler state.

### TARGET-MG-002 — Compilation semantic context

A compilation uses a `CompilationSemanticContext` containing:

- one immutable MasterGraph snapshot;
- compiler-support overlays;
- model-resolution policy overlays;
- a program-local immutable semantic overlay derived from source declarations;
- mappings from stable semantic keys to compilation-local IDs.

Compiler-local IDs MUST NOT be serialized back as MasterGraph truth.

### TARGET-MG-003 — Program-local declarations

Source theories, models, propositions, and evidence are normalized into a program-local semantic transaction. They are available to the current compilation after validation.

They are not automatically promoted into the global MasterGraph. Global publication requires a separate explicit transaction and policy.

### TARGET-MG-004 — Resolution bridge

The bridge from MasterGraph to compiler semantics must:

- resolve stable declarations deterministically;
- preserve exact value-space, theory, model, proposition, and evidence identity;
- distinguish executable, semantic-only, and unsupported declarations;
- record every selected model/evidence identity in specialization;
- fail closed on ambiguity or insufficient evidence;
- erase static evidence before physical planning;
- materialize dynamic dictionaries only on explicit request.

### TARGET-MG-005 — Decision procedures

A proposition may influence runtime control flow only through a supported decision procedure schema. Static selection specializes the decider and erases its correctness proof. Dynamic selection materializes only the callable and distinguished values needed for dispatch.

### TARGET-MG-006 — Controlled first-order scope

The initial integrated MasterGraph scope is first-order many-sorted algebra with:

- value spaces and parameterized constructors;
- morphism schemas;
- theories, operations, relations, and closed propositions;
- complete models;
- evidence;
- theory extensions and coherent reducts.

General dependent families, quotient execution, and broad inductive extraction remain semantic-only or deferred.

---

## 16. Lean import target

The Lean importer is part of semantic/compiler integration, not a source-to-source code generator.

### TARGET-LEAN-001 — Lossless normalized boundary

The import pipeline is:

```text
Lean environment/export
    -> parsed declaration records
    -> LeanNormalizedDeclarationV1
    -> field-total SemanticExtractionRecord
    -> validated MasterGraphTransaction
```

Generating `.loom` source and reparsing it is not the normative path.

### TARGET-LEAN-002 — Fidelity

The normalized record preserves:

- structured names with string/numeric segments;
- source artifact identity;
- declaration kind;
- universe parameters and exact `max`/`imax` association;
- binder mode and role;
- declared type and body;
- transparency;
- safe/noncomputable/partial/unsafe/meta status;
- instance priority, scope, and parameter roles;
- declaration groups and recursive member ordinals;
- quotient primitives;
- direct dependencies;
- canonical fingerprint.

### TARGET-LEAN-003 — Field-total extraction

Every semantically relevant normalized field receives exactly one disposition:

- represented;
- erased static;
- semantic-only;
- unsupported with a precise reason.

Successful extraction cannot silently drop a law, binder, dependency, parent origin, execution qualifier, quotient primitive, or instance role.

### TARGET-LEAN-004 — Pilot sequence

The implementation order is:

1. LI1 — normalized declaration IR and round-trip/fidelity tests;
2. LI2 — controlled universe-polymorphic Semigroup fixture;
3. LI3 — controlled Monoid fixture with extension/coherence;
4. LI4 — real pinned Mathlib Semigroup reality check;
5. LI5 — real pinned Mathlib Monoid reality check.

Group, Functor, quotient-heavy declarations, general inductives, and broad Mathlib follow only after the narrower path succeeds.

### TARGET-LEAN-005 — Pinned environment

Every import manifest binds:

- exact Lean version;
- exact package/Mathlib revision;
- exporter/importer version;
- normalization contract;
- environment fingerprint;
- source content hashes;
- accepted evidence policy.

---

## 17. Representation, ownership, and ABI

### TARGET-REP-001 — Physical component paths

Every represented aggregate is described by logical physical components containing at least:

- component value type;
- offset;
- alignment;
- semantic field/variant path;
- ownership/drop classification.

Padding has no semantic identity.

### TARGET-REP-002 — Products

A product representation contains all fields simultaneously. It may be direct or indirect according to an explicit target policy. Total destructive decomposition is legal only when storage and ownership establish exclusive transfer of the complete aggregate.

### TARGET-REP-003 — Coproducts

A materialized binary coproduct contains:

- tag;
- aligned left region;
- aligned right region;
- tail padding.

Only the active alternative is initialized. Drop glue validates the tag and visits only active owned managed fields. Invalid tags are internal/runtime invariant failures, never ordinary semantic alternatives.

### TARGET-REP-004 — Callables

A native callable is represented by a code reference and environment reference under an exact entry ABI. The representation identity carries the semantic callable signature. Two callables with equal pointer layout may not be interchanged without signature compatibility.

### TARGET-REP-005 — Runtime dictionaries

A runtime dictionary has distinct:

- semantic dictionary interface;
- physical schema;
- site storage plan;
- descriptor/drop profile.

Method fields are complete callables. Proofs are absent. Projection initially borrows the method environment; escape requires explicit promotion.

### TARGET-REP-006 — Recursive managed nodes

Recursive nodes use the selected recursive descriptor and publication protocol. Drop must terminate for every valid finite value, release each owned managed field exactly once, and preserve authorized sharing.

### TARGET-REP-007 — ABI

Semantic signatures and target ABI signatures are distinct. The native callable convention conceptually includes:

```text
RuntimeContextRef
HiddenEnvironmentRef
flattened user arguments
ResultAreaRef
    -> NativeStatus
```

The exact register/stack classification is target-specific. No universal machine word represents integers, pointers, functions, and values interchangeably.

### TARGET-REP-008 — Source usage to physical ownership

Semantic `Duplicable`, `Discardable`, consume, borrow, promotion, relevant-use, and linear-consumption obligations are translated into representation-specific copy, retain, move, release, cleanup, and validation actions only after representation is fixed.

### TARGET-REP-009 — Finite coproduct physical dispatch

A closed binary semantic coproduct tree MAY be realized as one flattened physical constructor family when `TARGET-AVS-009` supplies an exact constructor-path/tag map.

The physical planner selects among switch/jump-table, balanced decision tree, linear compare chain, select, or another target-supported dispatch form according to density, target capability, and explicit cost policy. It MUST preserve:

- exact constructor identity;
- one scrutinee evaluation;
- one selected arm;
- active payload identity;
- effect and status order;
- branch-local refinements;
- ownership and cleanup behavior.

No program may observe or rely on the chosen numeric tag or dispatch topology.

### TARGET-REP-010 — Stack-safe recursive destruction

Compiler-generated destruction MUST NOT consume native call-stack depth proportional to the dynamic depth of an ordinary valid recursive value.

Recursive descriptors classify destruction strategy at least as:

```text
Trivial
LinearTail
FixedBranchingWorklist
CustomCertified
```

A single-recursive-tail AVS such as `List<A>` uses an iterative LIR destruction loop. A branching tree uses an explicit worklist or another stack-safe certified traversal. Destruction stops when a shared reference remains live, releases active nonrecursive fields exactly once, and never reads inactive or uninitialized storage.

### TARGET-REP-011 — Optional physical code sharing

Distinct semantic specializations MAY share one native body only after backend-legal equivalence proves equality of all body-observable behavior, including:

- target ABI;
- represented operations and layouts;
- drop/descriptor behavior;
- status and effect behavior;
- ownership modes;
- called helper identity or descriptor-parameter protocol;
- static-data assumptions.

Equal ABI, size, or pointer shape alone is insufficient. Shared code never merges semantic identities, diagnostics, evidence, or conformance records.

## 18. LIR, interpreter, and native backends

### TARGET-LIR-001 — LIR role

LIR is an SSA control-flow representation containing explicit represented operations, control flow, statuses, calls, memory actions, ownership actions, and non-runtime validation metadata. It contains no unresolved source names or static proof values.

### TARGET-LIR-002 — Closed instruction/terminator sets

LIR uses closed enums for instructions and terminators. Every new operation requires:

- validator support;
- printer support;
- interpreter support;
- backend support or an explicit unsupported diagnostic;
- ownership, usage-obligation, and status semantics;
- negative tests.

### TARGET-LIR-003 — Reference interpreter

A dense-memory LIR interpreter is a required conformance oracle. It must:

- execute every backend-supported LIR operation;
- use the same primitive semantics and status model;
- detect uninitialized values, invalid control flow, and recursion/step limits;
- produce deterministic traces where requested;
- support differential testing against JIT and AOT.

The interpreter is not a substitute for validation; it consumes validated LIR.

### TARGET-LIR-004 — Native JIT

The native JIT consumes only `BackendLegalLirModule` and produces an artifact that retains:

- exact target identity;
- runtime ABI identity;
- validation/legalization reports;
- code/static-data ownership;
- host result-ownership contract;
- cleanup responsibility.

Raw backend entry points are not public compiler authority.

### TARGET-LIR-005 — AOT

AOT is redeveloped from `BackendLegalLirModule`, not restored from the historical backend.

The first AOT profile SHOULD target the current primary host (`x86_64-pc-windows-msvc`) by emitting a deterministic COFF object and linking a standalone executable against the versioned Loom runtime. The architectural contract remains target-generic.

AOT MUST preserve:

- the same semantic and ABI signatures as JIT;
- status return behavior;
- cleanup and ownership;
- static data and descriptor identity;
- external symbol manifests;
- deterministic object metadata where the toolchain permits;
- no silent fallback to JIT.

### TARGET-LIR-006 — Differential execution

For every supported public-language vertical:

```text
Cat evaluator result
= LIR interpreter result
= JIT result
= AOT result (when AOT profile enabled)
```

Statuses and normalized ownership/cleanup traces must also agree where observable.

### TARGET-LIR-007 — Semantic usage-obligation preservation

Every relevant or linear semantic obligation reaching LIR is represented by validation metadata tied to its concrete represented values and authorized consumer set. Validators prove on every reachable path:

- relevant obligations have at least one authorized semantic use;
- linear obligations have exactly one authorized consumption;
- affine obligations have at most one consumption and may be explicitly discarded;
- no obligation is abandoned at `Return`, failure, loop exit, `Trap`, or `Unreachable`;
- a destructor discharges an obligation only when `Discardable` authority permits it;
- DCE and other LIR rewrites retain the sole instruction or control-flow event discharging an obligation.

A `MustConsume` assertion may expose a validation obligation, but it is not itself an authorized consumer.

### TARGET-LIR-008 — Loop-header ownership state

Loop-header block parameters carry a complete ownership and usage state. Every backedge supplies one validated semantic usage transition and its derived physical ownership transition matching `TARGET-FN-007`. The validator rejects temporary double ownership, dropped borrow roots, mismatched join capabilities, and old obligations that remain live after new loop-carried obligations are installed.

## 19. Runtime and FFI

### TARGET-RT-001 — Microkernel boundary

The native runtime contains only operations that cannot reasonably be expressed in Pure Loom or must cross the host boundary, including:

- allocation and deallocation/RC primitives;
- descriptor-driven drop support;
- status and panic/process control;
- console/file/environment I/O;
- length-aware UTF-8 boundary helpers;
- native entry/exit and host artifact support;
- low-level vector and recursive-node allocation primitives;
- explicitly reviewed hardware operations.

Collection algorithms, algebraic operations, parsing logic, and general utilities SHOULD live in Loom source.

### TARGET-RT-002 — No universal runtime value

The runtime MUST NOT reintroduce one universal tagged `LoomValue` as the ordinary ABI for all Loom values. Values cross boundaries through exact classified signatures and descriptors.

### TARGET-RT-003 — Status ABI

Recoverable failures use a versioned `LoomStatus` ABI. At minimum, the status space distinguishes:

- success;
- integer division by zero;
- integer overflow;
- invalid bounds/index;
- invalid UTF-8 or conversion failure where applicable;
- allocation failure;
- recursion/step limit;
- I/O failure;
- internal invalid sum/descriptor invariant.

The host result area remains untouched unless publication of the result succeeds.

### TARGET-RT-004 — Cleanup

Every failure edge executes exact cleanup once. Cleanup order is deterministic and derived from semantic acquisition plus physical representation. No host exception, Rust panic, or hardware arithmetic trap crosses the C ABI as an uncaught exception.

### TARGET-RT-005 — FFI declarations

Every FFI declaration states:

- exact semantic domain/codomain;
- target ABI mapping;
- ownership of each parameter/result;
- borrow lifetime;
- effects;
- totality/failure signature;
- thread/reentrancy constraints where relevant;
- String/byte encoding;
- external symbol and library identity.

The compiler rejects an incomplete FFI contract.

### TARGET-RT-006 — Opaque handles

External resources are represented as opaque affine or linear handles with explicit close/drop behavior. They are not raw public pointers and cannot be duplicated unless an explicit duplication model exists.

### TARGET-RT-007 — Deferred ephemeral construction regions

A nursery or ephemeral construction region is an optional later optimization, not the baseline correctness mechanism. It may be used only under a separately validated contract that accounts for:

- finalizers and owned external resources;
- exact rollback of initialized managed fields;
- pointer stability and adoption/promotion;
- escape prohibition before publication;
- allocation-failure observability;
- descriptor and ownership identity.

Bulk memory reclamation alone does not discharge semantic or physical resource obligations. The baseline remains explicit raw/initializing/published construction with exact prefix or field cleanup.

---

## 20. Compiler optimization excluding MAE/SRE

### TARGET-OPT-001 — Scope

The compiler includes deterministic tactical optimization and the bounded certified categorical optimizer. It does not perform MAE/SRE discovery under this specification.

### TARGET-OPT-002 — Eligibility

An optimizable region must have complete:

- semantic signature;
- effect signature;
- totality/failure semantics;
- usage/ownership summary;
- concrete model/evidence authorization where algebraic laws are used.

Unsupported constructs delimit regions rather than weakening invariants.

### TARGET-OPT-003 — Rewrite authority

A rewrite is authorized only by:

- an intrinsic structural categorical law with an independently checked instance; or
- an exact algebraic model/law/evidence tuple; and
- any additional operational evidence required for allocation, failure, evaluation order, or ownership changes.

Extensional equality alone does not authorize operational reassociation or fusion.

### TARGET-OPT-004 — Bounded transactional candidates

Optimization is bounded by deterministic iteration, node, growth, time, and memory budgets. Candidate construction occurs off to the side. A rejected, resource-limited, invalid, or non-improving candidate leaves the original program unchanged.

### TARGET-OPT-005 — Independent certificates

Every applied rewrite or schedule carries a replayable certificate binding:

- source and target semantic fingerprints;
- rule/law identity;
- model/evidence identity;
- substitutions;
- effect/totality/ownership side conditions;
- resource-failure policy;
- target/profile identity where physical selection is involved.

The checker is independent of search and extraction.

### TARGET-OPT-006 — Physical selection

Certified semantic alternatives are evaluated through the real downstream representation, ownership, SSA, legalization, and backend planning pipeline. Physical cost policy is explicit compiler policy, not mathematical truth.

### TARGET-OPT-007 — Initial rewrite set

The initial conforming optimizer may include:

- identity elimination;
- product projection/fanout laws;
- coproduct case/injection laws;
- constant evaluation through shared primitive semantics;
- exact monoid unit rewrites under selected model evidence;
- currently certified Option or consumed-Vector traversal transformations.

General functor fusion, reassociation, allocation-changing fusion, and heuristic transformations remain disabled unless their operational evidence contracts are satisfied.

### TARGET-OPT-008 — Scoped refinements and path conditions

Branch selection may introduce target-independent facts valid only within the dominated branch region:

- structural constructor refinements produced intrinsically by coproduct elimination;
- proposition facts produced by an executable decision procedure only when accepted correctness evidence connects each Boolean outcome to the proposition or its negation;
- value equalities, inequalities, and other side conditions with explicit evidence identity.

A `ScopedRefinementContext` records the region, originating decision, structural facts, proposition facts, and evidence identities. These facts:

- never become global MasterGraph declarations;
- never become runtime proof values;
- cannot escape their control-flow scope;
- may authorize only rewrites whose evaluation, effect, failure, and ownership side conditions remain valid.

A Boolean-returning function without a decision-procedure correctness contract creates no proposition evidence.

---

## 21. Diagnostics and developer contracts

### TARGET-DIAG-001 — Structured diagnostics

Every error records where applicable:

- phase and requirement identity;
- source span and module provenance;
- semantic declaration keys;
- expected and observed value spaces/signatures;
- selected target and policy identities;
- model/evidence ambiguity details;
- ownership/usage path;
- status or failure class;
- actionable remediation.

### TARGET-DIAG-002 — No panic as user diagnostic

Malformed user source, unsupported semantics, ambiguous evidence, unclassifiable representation, and invalid FFI contracts return structured diagnostics. Internal panics indicate compiler defects and are not normal fallback control flow.

### TARGET-DIAG-003 — Determinism

Equivalent inputs under the same exact configuration produce deterministic:

- semantic identities;
- linked graph order;
- diagnostics order;
- specialization identities;
- optimizer certificates;
- LIR printing;
- conformance reports.

### TARGET-DIAG-004 — Publication claims

Every public status claim and test count names an exact commit, toolchain, target, features, and evidence manifest. “Implemented” cannot mean “historically existed” or “represented in lower-level IR only.”

---

## 22. Conformance strategy

### TARGET-CONF-001 — Vertical conformance

A user-visible feature is conforming only after a source-to-execution vertical passes through every mandatory phase. Lower-level IR support alone is insufficient.

### TARGET-CONF-002 — Test classes

Each feature requires as applicable:

- parser fidelity tests;
- binding and shadowing tests;
- semantic normalization and stable identity tests;
- positive and compile-fail tests;
- Cat evaluator tests;
- golden LIR tests;
- LIR interpreter tests;
- JIT differential tests;
- AOT differential tests when enabled;
- usage-obligation, ownership, and cleanup trace tests;
- forced allocation/status failure tests;
- determinism and tamper tests;
- architecture guards preventing bypass of typestates.

### TARGET-CONF-003 — Required vertical programs

The target suite includes at least:

1. **Generic Option AVS** — declare `Option<A>`, construct both alternatives, nested constructor match, borrowing and consuming elimination, and `map`.
2. **Generic Result AVS** — success/error branches, `map`, and explicit failure bridge.
3. **Finite constructor family** — at least sixteen variants proving exact semantic injection paths, exhaustive matching, dense/sparse physical dispatch selection, and identical branch-local behavior.
4. **Managed Vector** — construct `Vector<Pair<Int,Bool>>`, consume-map it, fold it, borrow an element, promote a borrow, and validate all cleanup paths.
5. **Closures** — captured, nested, curried, dynamically invoked, and recursive closure cases.
6. **Tail loop with managed values** — execute a long-running tail recurrence whose backedges transfer, release, borrow, and fail under explicit `LoopBackedgeOwnershipPlan`s.
7. **Static algebraic model** — resolve a Monoid model, specialize its operations, erase evidence, and execute without a dictionary.
8. **Dynamic algebraic model** — explicitly request a dictionary, project a method, invoke it borrowed, promote it, and destroy the dictionary safely.
9. **Recursive List AVS** — define `List<A>`, map/fold it, validate capability derivation for unrestricted and linear elements, share only authorized tails, consume-match a unique spine, and drop one million elements without native stack growth.
10. **Branch-scoped evidence** — use a certified decision procedure to establish a local proposition, authorize a local rewrite, and prove the fact cannot escape its branch.
11. **Modules** — deterministic multi-module import/linking with duplicate local IDs and provenance preservation.
12. **Runtime failure** — checked arithmetic, allocation failure, bounds failure, and cleanup/status agreement.
13. **Lean pilot** — normalize and import controlled Semigroup/Monoid fixtures into MasterGraph, then resolve one model in a compilation session.

### TARGET-CONF-004 — Public preview gate

The first compelling public preview requires all of:

- honest versioned surface/module syntax;
- real CallableMaterialization, EffectAudit, and UsageLinearityAudit passes;
- typed generic value-space plumbing and constructor-parameter saturation for the used profile;
- named `Option` and `Result` AVS declarations;
- exhaustive constructor patterns lowered to categorical `Case`;
- source-visible consume/borrow/promote behavior;
- generic Vector fold alongside current construction/map;
- a small Pure-Loom stdlib;
- one source-to-native demo using modules, closures, case, Vector map/fold, cleanup, and status;
- accurate status documentation tied to exact commits and manifests.

Recursive `List`, String, Rational, Lean beyond controlled fixtures, AOT, continued-fraction Real, backend body sharing, nursery construction, MAE, SRE, and LoomLab are not required for that first preview.

## 23. Strategically sequenced implementation program

This section defines dependency order. The separate roadmap document supplies task packages, entry/exit gates, and Codex review points.

### Milestone 0 — Integration authority and baseline

- select one main integration worktree;
- pin current compiler, semantic-kernel, recovered-source, and publication baselines;
- merge or port the current hardened compiler and MG1–MG4 semantic kernel under review;
- freeze this target specification and a current conformance matrix;
- correct stale public status claims;
- preserve recovery worktrees read-only.

### Milestone 1 — Semantic Audit Triad

- implement real `CallableMaterialization`;
- implement real `EffectAudit`;
- implement real `UsageLinearityAudit`;
- add consuming typestates and architecture guards;
- carry relevant/linear obligations into LIR validation;
- implement loop-backedge ownership transactions;
- ensure every current closure, dictionary, vector, recursion, and failure path passes the new audits.

### Milestone 2 — Generic substitution and Vector fold

- replace stringly generic placeholders with typed value-space and fixed-arity constructor parameters;
- implement exact substitution, saturation, and monomorphization records;
- expose supported `Vector<A>` operations at source level;
- implement generic Vector fold with explicit accumulator effects and usage;
- complete source-to-JIT verticals for direct and managed element profiles.

### Milestone 3 — Finite AVSs and constructor patterns

- implement named product/coproduct AVS declarations;
- constructor identity, injection paths, and resolution;
- constructor values;
- exhaustive nested borrowing and consuming patterns;
- categorical `Case` lowering;
- finite constructor-family physical mapping and dispatch;
- `Option`, `Result`, `Either`, `Pair`, and `Triple` source libraries;
- complete the first public-preview demo.

### Milestone 4 — Recursive AVSs and core stdlib

- implement recursive declaration-group identity;
- implement recursive indirection and descriptor policy;
- derive recursive usage capabilities;
- synthesize stack-safe iterative/worklist drop glue;
- implement `List<A>` and one branching tree AVS;
- implement recursive borrow/consume behavior;
- port recovered high-value stdlib contracts, implementations, tests, and examples selectively.

### Milestone 5 — MasterGraph compiler bridge and controlled Lean import

- integrate immutable MasterGraph snapshot and compiler-local semantic overlay;
- implement stable mapping from semantic keys to compilation-session identities;
- implement static/dynamic model bridge;
- implement LI1–LI4 in order;
- use controlled Semigroup/Monoid imports in real compilation;
- preserve semantic-only unsupported declarations without executable approximation.

### Milestone 6 — String, Char, and Rational

- implement managed UTF-8 String and length-aware FFI;
- implement Char and explicit Unicode operations;
- implement canonical checked Rational;
- add Show/Parse models and I/O wrappers;
- keep floats excluded.

### Milestone 7 — AOT and portable native artifacts

- implement deterministic object emission from backend-legal LIR;
- link the versioned runtime;
- match JIT/interpreter semantics, status, ownership, and cleanup;
- publish AOT only after differential conformance.

### Milestone 8 — Extended numerics, libraries, and optional physical optimizations

- continued-fraction Real with explicit approximation evidence;
- `BigInt` and arbitrary-precision Rational as separate library value spaces if desired;
- Map/Set and broader persistent collections;
- broader theory/model library;
- broader Lean import only after controlled reality checks;
- optional backend-legal physical body sharing;
- optional ephemeral construction regions under exact resource contracts.

## 24. Required derived sub-specifications

This umbrella document is authoritative, but implementation proceeds through bounded executable sub-specifications. The first fourteen are active language/compiler roadmap documents; the final four are later profile-specific contracts.

### Wave 1 — Semantic Audit Triad

1. `CALLABLE_MATERIALIZATION_CONTRACT.md`
2. `EFFECT_AUDIT_CONTRACT.md`
3. `USAGE_LINEARITY_AUDIT_CONTRACT.md`

### Wave 2 — Finite value spaces and the public vertical

4. `GENERIC_VALUE_SPACE_SUBSTITUTION_SPEC.md`
5. `VECTOR_FOLD_AND_SOURCE_OWNERSHIP_SPEC.md`
6. `ALGEBRAIC_VALUE_SPACE_AND_PATTERN_SPEC.md`

### Wave 3 — Recursive AVSs and core stdlib

7. `RECURSIVE_VALUE_REPRESENTATION_SPEC.md`
8. `PURE_LOOM_STDLIB_SPEC.md`

### Wave 4 — Semantic integration and conformance

9. `MASTERGRAPH_COMPILER_BRIDGE_SPEC.md`
10. `LEAN_IMPORT_IMPLEMENTATION_SPEC.md`
11. `LANGUAGE_COMPILER_CONFORMANCE_PLAN.md`

### Wave 5 — Core library and runtime surface

12. `STRING_UNICODE_FFI_SPEC.md`
13. `RATIONAL_NUMERIC_SPEC.md`
14. `RUNTIME_FFI_SPEC.md`

### Later profiles

15. `AOT_BACKEND_CONTRACT.md`
16. `CONTINUED_FRACTION_REAL_SPEC.md`
17. `BACKEND_LEGAL_CODE_SHARING_SPEC.md`
18. `EPHEMERAL_CONSTRUCTION_REGION_SPEC.md`

Each sub-spec MUST cite the target requirements it refines, state its exact input/output typestates, enumerate negative cases, distinguish semantic obligations from physical implementation, and MUST NOT introduce a conflicting semantic rule.

## 25. Explicit deferred decisions

The following remain deliberately open until their dependent verticals exist:

- final punctuation and surface spelling for theories, models, generic parameters, and usage operations;
- whether source ownership operations are always explicit or partly inferred under deterministic rules;
- alternative recursive representations beyond the initial managed indirection policy;
- general effect handlers;
- arbitrary higher-kinded abstraction beyond declared fixed constructor arity;
- cyclic runtime data;
- quotient execution;
- dependent/indexed value spaces;
- proof reflection;
- full Mathlib import;
- non-Windows first-class AOT packaging;
- backend-legal native body sharing;
- ephemeral/nursery construction regions;
- self-hosting.

These are not permission to leave semantics implicit. A deferred feature remains rejected at the first boundary requiring it until a versioned sub-spec exists.

## 26. Final target statement

A conforming Loom language/compiler is not merely a parser feeding a categorical backend. It is a system in which:

- source names become stable bound identities;
- parameterized value spaces and user-declared AVSs become exact categorical meaning;
- CatGraph records target-independent categorical program semantics rather than “pure algebra,” “all mathematics,” or physical layout;
- models and evidence authorize operations without becoming accidental runtime data;
- callables, effects, usage, relevant/linear obligations, and loop-backedge transitions are explicit before physical planning;
- target-bound representation and ownership are derived rather than guessed or delegated to SRE;
- finite constructor families may use efficient physical dispatch without changing semantic coproduct identity;
- recursive values are represented and destroyed with stack-safe, capability-aware protocols;
- only validated, cleanup-complete SSA reaches a backend;
- JIT and AOT agree with a reference interpreter within their enabled profiles;
- the Pure-Loom standard library remains visible to semantic reasoning and certified optimization;
- unsupported or ambiguous states fail closed;
- every public claim is tied to executable evidence.

That is the language/compiler substrate on which later MAE, SRE, and LoomLab systems may safely depend, but none of those research systems is required to define, represent, compile, or validate this target.
