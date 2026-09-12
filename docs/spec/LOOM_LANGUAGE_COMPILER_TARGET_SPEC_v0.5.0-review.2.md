# Loom Language and Compiler Target Specification

**Version:** 0.5.0-review.2

**Status:** PROPOSED POST-ADOPTION SUCCESSOR FOR REVIEW — finalized Sorts candidate integrated; not adopted or implementation authority

**Date:** 2026-09-07

**Scope:** Loom language, semantic/compiler integration, standard library boundary, runtime, compiler pipeline, validation, JIT, and AOT

**Explicitly excluded:** MAE, SRE, LoomLab, and their discovery/promotion contracts

---

## 0. Document status and intended use

**This is a standalone review successor to the owner-adopted v0.4.0-draft.5 package.** The owner decision `loom-owner-adoption-draft5-2026-09-07-01` remains the selected planning authority in its exact scope; its routing and implementation limits remain in force. The adopted target SHA-256 is `8edcf5785f056e4a737f7304f11d809e04a130d9194738047f769259265af47b`. That target, Batch A, earlier v0.3.2 documents, frozen contracts and compiler source are preserved unchanged. This review revision authorizes no prototype, implementation, production cutover, freeze, adoption or conformance transfer.

The version jump denotes substantive proposed architecture, not achieved compiler maturity. Every MUST below is a proposed conformance obligation within its named profile, not permission to alter an already-frozen predecessor during R1.

This document defines the **target state** of the Loom language and compiler. It is not a claim that every requirement is already implemented.

Current implementation conformance MUST be tracked in a separate, commit-pinned conformance matrix. Historical source and specifications are evidence for intended behavior and prior implementation, but do not override the currently adopted authority; after explicit successor adoption, they likewise do not override that selected successor contract.

Normative terms use the following meanings:

- **MUST / MUST NOT**: required for conformance.
- **SHOULD / SHOULD NOT**: expected unless a documented architectural reason justifies deviation.
- **MAY**: permitted but optional.
- **Deferred**: intentionally outside the first conforming implementation profile.

This specification retains the Loom Semantic Charter v1.2 and Semantic Kernel Specification v1.2 as controlling adopted authority until a coordinated successor decision. The Sorts/partial-theory changes are **proposed semantic amendments**, not a claim that the unchanged kernel already admits them. Any affected implementation remains blocked until the exact charter/kernel/schema successor, evidence migration and owning contract are approved. A roadmap paragraph or retained requirement ID cannot install changed equality, context, domain or model semantics.

For this successor's foundational equality/context/domain/model changes, design-direction approval authorizes bounded validation only. Semantic adoption requires accepted applicable formal/reference validation results, approved per-component RETAIN / ADAPT / REPLACE / DEFER dispositions, exact coordinated Charter/Kernel/schema successor texts and derived-contract/prior-evidence migration dispositions. Only then may the exact semantic package be adopted, routing installed and bounded implementation directives issued. A0-IMPACT/A0-ADOPT enforce these conditional input requirements without a new global gate. The requirement is evidence-backed acceptance under explicit hypotheses, not a guarantee that no future defect can be discovered.

### 0.1 Target profiles

The complete target is divided into delivery profiles without fragmenting semantic authority:

1. **Core Compiler Profile** — the hardened categorical-to-native compiler foundation, primitive-semantics reconciliation, canonical LIR interpreter, and the real semantic audit chain.
2. **Public Language Profile** — rank-1 generic value spaces, bounded finite AVSs, constructor matching, program-local static algebra with supported evidence, source-visible usage semantics, borrowed Vector fold, and a small Loom stdlib.
3. **Recursive AVS Profile A** — single-recursive-tail AVSs, structural usage capabilities, stack-safe iterative destruction, and `List`.
4. **Recursive AVS Profile B** — branching recursive AVSs only after a no-fail destruction-worklist or equivalent traversal contract exists.
5. **Semantic Integration Profile** — shared canonical semantic identity, global MasterGraph/compiler resolution, and controlled Lean imports.
6. **Core Library and Runtime Profile** — managed UTF-8 String, exact Rational, and the versioned microkernel/FFI surface.
7. **Portable Native Profile** — certified AOT emission from backend-legal LIR.
8. **Extended Semantic and Numeric Profile** — fixed-arity constructor parameters, `Functor1`/`Foldable1`, continued-fraction Real, optional BigInt-based arithmetic, broader persistent collections, and optional physical optimizations.

A profile may ship only when its own end-to-end conformance gates pass. Later profiles MUST NOT weaken earlier invariants. The first runnable public demonstration targets a separately labeled Foundation Executable Preview under TARGET-CONF-004: a narrower declared subset, not a claim that an unfinished profile has shipped. Unless explicitly labeled Foundation, references to the first public-language/profile preview retain the full Public Language Profile scope; this claim separation does not implicitly reduce other requirements.

The separately enabled **Dynamic Model Capability** preserves runtime-selected model dictionaries as a language target without making them mandatory for Public Language. It requires its complete semantic admission, callable-method and lifecycle contract. It is not a ninth top-level delivery profile and does not inherently require global MasterGraph/Lean. Ordinary first-class callables, captured closures, indirect calls and traversal callbacks remain in their existing language profiles. The narrower Foundation subset does not automatically acquire the whole local static-algebra surface.

### 0.2 Draft decisions and limits

This review retains all 185 requirement identifiers from the adopted v0.4.0-draft.5 target and its language/runtime coverage. No permanent TARGET IDs are allocated for Sorts. Existing affected requirements are revised in this new file; unchanged text can acquire changed interpretation through those dependencies. Stable ID spelling does not preserve conformance.

The main proposed changes are:

- separate normative language goals from observed implementation support and historical evidence;
- retain generic, AVS, stdlib, MasterGraph/Lean, JIT, and explicit AOT goals rather than treating current restrictions as permanent language design;
- separate callable declaration protocols, construction-local captures, occurrence requirements, and later usage validation;
- make semantic promotion an authority-checked operation, not a synonym for physical retain;
- separate exact source binding, finite-schema result identity, witness identity, evidence authorization, and execution accounting;
- require transformation correspondence in addition to fresh audits;
- distinguish runtime resource observability, deterministic compiler admission, and operational interruption;
- offer shared immutable compiler storage, bounded construction APIs, certified analysis, incremental reuse, and local precision refinement as separately gated mechanisms;
- require capacity attribution before selecting any representation/checker redesign.

There is no mandate for a universal certificate language, graph database, proof assistant dependency, hash-only equality, general inference engine, or restoration of mutable progressive-PCG authority.

### 0.3 Proposed implementation-mechanism profiles

The eight language/delivery profiles in §0.1 remain. The following mechanisms are optional and independently enabled:

| Mechanism profile | Purpose | Required for initial public preview? |
|---|---|---|
| Shared Immutable Compiler Storage | Reduce duplicate retention without merging declarations or phase proofs | No |
| Compact Canonical Encoding | Bound intrinsic transitive expansion under a new encoding version | No |
| Budgeted Authority Construction | Centralize checked costly operations and accounting semantics | No specific API mandated; bounded work remains required |
| Certified Analysis | Accept analysis-specific evidence through small checked boundaries | No wholesale replacement; existing rewrite certification remains required |
| Incremental Validated Reuse | Reuse exact validated dependency projections | No |
| Occurrence-Local Precision Refinement | Resolve selected false conflicts with checked extra precision | No |

A mechanism's requirements become mandatory only when that mechanism is claimed or used to establish a phase invariant. Calling it optional never authorizes unbounded work, unchecked reuse, weakened exactness, or publication without the existing phase proof.

### 0.4 Adopted predecessor and bounded Sorts delta

Draft.3–Draft.5 and Batch A are preserved historical/adoption evidence. Their selected capacity, Foundation preview, runtime dictionary, primitive, ownership and evidence boundaries remain unchanged by this proposal.

The focused `docs/compiler/LOOM_SORTS_AND_PARTIAL_THEORIES_v0.1.1-review.1.md` is the finalized **candidate** for design validation. This target integrates its umbrella invariants: nondependent many-sorted declarations; general schema-bound domain propositions; strict partial semantics; explicit context/empty-carrier rules; noncircular model certification; and checked interpretation/transport. Detailed rule grammar, guarded-map equations and prototype tests stay in that focused document.

Logic soundness, guarded translation/composition soundness, and later compiler-realization correspondence are separate proof boundaries. None is established merely by this revision. General guarded maps and cyclic-domain automation are not silently added to the minimum public surface. The exact admitted initial fragment must be selected before its implementation/tests are used for a claim.

### 0.5 Preserved source checkpoint — descriptive baseline, not new conformance

Draft.5 baseline inspection date: 2026-09-07. Integration worktree: `C:\Users\gregg\Loom-release-repair`.
Observed HEAD: `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`.
The worktree contains pre-existing dirty R1 and developer-tooling work. HEAD alone does not identify those postimages. Appendix B pins decisive input files.

The inspected `src/compiler/pipeline.rs` publishes `EffectAuditedCompilation`; its ordinary `lower_to_lir` returns `UsageLinearityAuditUnavailable`. A `cfg(test)` backend-regression route is not current production reachability. The frozen private I2-P-A contract retains production V4 and explicitly excludes V5 publication, EffectAudit migration, UsageLinearity, generic source/monomorphization, and target/backend work.

Therefore this draft does not claim current source-to-native completion, production V5, UsageLinearity, or generic-language support. Lower-level managed-vector/JIT evidence and private future-safe identity grammars remain valuable but do not prove those verticals. Existing conservative producer profiles are implementation restrictions, not the permanent expressiveness ceiling proposed here.

No compiler test matrix or fresh production-path census was executed for this review; the observations in this subsection retain their Draft.5 scope. Recorded source observations are not fresh test results, freeze approval, or completion of the outstanding R1 review.

The active I2-P-A R1 instrumentation exception, its event meanings and resource ceilings remain frozen. This proposal does not authorize I3, alter finite may-failure analysis, implement recursive AVS capability solving, or expand the active checkpoint through optional Rational/BigInt requirements. Production V5 publication and EffectAudit predecessor migration remain a separately authorized atomic cutover, followed by genuine UsageLinearity before target/backend reopening.

### 0.6 Coordinated review inventory

This review uses target v0.5.0-review.2, roadmap/registry/profile v0.4-review.2, and focused Sorts candidate v0.1. The 185-row version-matched digest and clause-delta tables bind the new text. The gate set, kinds and prerequisite graph are unchanged; selected exit contracts are refined.

The generated current counts are in Appendix C; the clause-delta inventory is compared against the adopted v0.4.0-draft.5 target, not against a stale draft.

The prior primitive-restoration matrix remains unchanged baseline evidence: no primitive is restored, removed or reclassified here. Its applicability to changed theory semantics must be assessed at the owning migration gate. This is a review set, not a complete new owner-adoption or conformance-assessment package. All 185 requirements are conservatively `REVALIDATION_REQUIRED`; no old passing claim is transferred.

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

### TARGET-AUTH-001 — Normative authority and descriptive evidence

Required semantics are governed by:

1. Loom Semantic Charter and Semantic Kernel normative requirements;
2. the explicitly adopted target specification;
3. approved executable sub-specifications that refine that target;
4. versioned decisions resolving any conflict through owner review.

Implementation and tests establish what works now, not what ought to be required. They may demonstrate a contract defect and trigger a bounded decision; they MUST NOT silently override a newer normative rule. Historical code/specifications are evidence of earlier implementation and design intent, not proof of current support and not automatically fictional when absent today.

A draft is not adopted authority merely because it has a larger version number. A frozen implementation does not become the semantic oracle for a demonstrated defect. Adopting this draft requires explicit reconciliation of affected frozen sub-specifications; until then they remain governing their existing lanes.

### TARGET-AUTH-002 — Target versus current status

A target requirement MUST NOT be labeled implemented without an exact commit, complete relevant execution-input identity, toolchain, target/features/configuration, positive and negative tests, enforcing source locations, and an end-to-end vertical for user-visible claims. Repository-state provenance is retained separately from execution applicability.

Reports MUST distinguish at least current conforming support, lower-level-only support, private/shadow derivation, spec drift, historical implementation now absent, planned target, optional experiment, and research-only intent. A historical implementation can require redesign instead of restoration.

Execution receipts MUST bind tests to actual relevant inputs, selected/required tests, outcomes including skipped or zero-selection failures, and relevant policy. Keep two boundaries:

- **Repository-state identity** inventories tracked, dirty, staged and untracked state for preservation and provenance; it is not itself a proof of test applicability.
- **Execution-input identity** binds the complete relevant closure that can affect this execution: source, configuration, generated/ignored inputs, dependency content, toolchain and relevant environment or external inputs. A content reference may replace embedded bytes only with an exact checked binding.

Exclusions such as unrelated review notes require explicit versioned scope rules and evidence of non-influence, not an agent's unsupported judgment. If completeness cannot be established, the affected evidence claim is unresolved. Unchanged HEAD does not preserve applicability when relevant input bytes change; unrelated changes outside the established closure need not invalidate it. A clean commit identifies tracked repository content, not automatically all execution inputs. These provenance/applicability identities remain distinct from semantic identities, which exclude irrelevant physical paths and timestamps.

Evidence MUST bind the authoritative input snapshot actually consumed throughout the run. Before/after hash agreement alone is insufficient when an input can change A -> B -> A during execution. The owning execution-tooling contract must use an immutable snapshot, suitable isolation, or an equivalent mechanism establishing consumed bytes, with permitted writes confined to declared outputs. This is a scoped execution-applicability obligation, not a requirement to prove arbitrary hostile-filesystem non-interference. If input continuity is unestablished, report that limit and do not claim a completed snapshot-bound verification.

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

### TARGET-AUTH-005 — Requirement content identity and interpretation changes

A normative requirement's local content identity is:

```text
(specification_version, requirement_id, normative_text_digest)
```

This release binds the parser schema **`loom-requirement-sections-v2`**, implemented by the shared successor-package verifier. It is a strict line-oriented Markdown subset, not an unspecified CommonMark parser or a schema inferred from a filename.

The exact algorithm is:

1. Decode valid UTF-8, normalize CRLF and lone CR to LF, and split into lines. No BOM stripping or other text normalization is implied.
2. Outside a fence, an opener is zero to three ASCII spaces followed by a maximal run of at least three backticks or tildes. The suffix is arbitrary, except a backtick opener's suffix cannot contain a backtick. While inside a fence, only the same character with a run at least as long as the opener, zero to three leading ASCII spaces, and a whitespace-only suffix closes it. Other fence-looking lines are content. Fence bodies cannot start or end requirements.
3. Outside fences, a column-zero heading with exactly one, two or three `#` characters followed by one literal ASCII space ends the active requirement. A requirement starts only when that line matches the exact shape `### TARGET-<DOMAIN>-<NUMBER> — <TITLE>`: DOMAIN is one or more uppercase ASCII letters; NUMBER is one or more decimal digits recognized by the Python Unicode regex `\d` class; the separator is space/em dash/space; TITLE is nonempty. The requirements in this release use ASCII digits. Indented headings, tab-separated headings and level-four headings are not section boundaries. This strict grammar is authoritative even where a general Markdown renderer would behave differently.
4. The section includes its heading and every following line up to, but excluding, the next recognized level-one/two/three heading, or EOF. Duplicate requirement IDs and any unclosed recognized fence reject the document.
5. Remove trailing ASCII spaces and tabs from each retained line, join with LF, remove all terminal LFs, then append exactly one LF. Preserve all other text and internal blank lines. Encode UTF-8 and compute SHA-256 over those bytes.

Digest manifests MUST name this exact parser schema. A future grammar or normalization change requires a separately versioned parser and explicit comparison/migration, not silently changing v2. Old version-pinned manifests retain their original algorithms. The parser schema describes behavior; it is not a self-referential hash of the specification or generator source.

Tests MUST cover heading-like text in backtick/tilde fences, opener indentation and closer kind/length, indented/tab headings, level-four subsection retention, appendix exclusion, newline/whitespace normalization, duplicate IDs and unclosed fences. These are parser/digest tests, not a new hashing framework.

The text digest is not a complete interpretation identity. Conformance evidence also binds applicable profiles, controlling general clauses, referenced semantic contracts and policy schemas, and the versioned interpretation-dependency inventory. A change in a controlling clause or applicability may require revalidation even when local text is identical. Missing dependency knowledge defaults to broader review, not automatic evidence reuse.

Every adopted target release publishes a complete digest manifest, profile/gate map, and migration inventory distinguishing:

- text added, removed, revised, or retained;
- interpretation/dependency change;
- applicability change;
- reviewed evidence transfer or revalidation required.

`RETAINED_TEXT` is never shorthand for evidence still applicable. Transfer of prior evidence requires an explicit source/test applicability review. No checksum of prose proves that the recorded interpretation dependency set is complete.

Requirement authoring has a separate fail-closed lint: outside recognized fences, a column-zero line beginning `### TARGET-` must match the v2 requirement-heading grammar. A malformed reserved ID or separator cannot silently become an unindexed ordinary heading in a release claiming complete inventory. This lint does not change section parsing or legacy digests.

A current appendix inventory must be generated from, or checked against, the version-matched comparison manifest. An explicitly historical inventory must name its historical version and cannot serve as the current disposition. Matching content hashes alone do not prove that prose counts or classifications are current.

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

An exact operation domain references a general proposition under an identified logical schema and bound argument context. A bounded Horn checker accepts only its admitted subset; the semantic record MUST NOT permanently reduce domain propositions to a Horn-only representation. A named NonZero relation, for example, requires its own interpreted meaning/evidence rather than becoming negation by spelling.

### TARGET-SEM-005 — Laws are quantified propositions

A law retains its binders, terms, proposition identity, dependencies, and model interpretation. Tests, finite enumeration, certificates, trusted builtins, Lean kernel checking, and independent checking are distinct evidence methods; none changes the law's semantic form.

For an admitted partial-logic profile, laws preserve strict term-definedness and explicit contextual quantification. A domain declaration binds both necessity and sufficiency obligations. Selecting an axiom states what a model must satisfy; it does not certify that a particular interpretation satisfies it.

### TARGET-SEM-006 — Static evidence is erased

Static theories, models, laws, and proof evidence may authorize specialization and rewrites but MUST contribute no runtime parameter, closure capture, representation component, ownership atom, stack slot, ABI field, or LIR value.

Explicit dynamic model dispatch is a separate materialization of an ordinary runtime dictionary containing operations and distinguished values, not proof objects.

Erasure does not erase the compiler-side binding of a domain/model obligation to its exact use. An obligation is discharged or retained as an explicit admitted callable/generic precondition before any consumer relies on it; no static proof object becomes a runtime dictionary field.

### TARGET-SEM-007 — Structural association is exact

Products, coproducts, conjunctions, operation argument trees, and other ordered structural forms preserve their declared binary association. Isomorphism may authorize transport; it does not collapse stable identity.

Ordered context identity is separate from logical structural rules. The admitted nondependent logic permits fresh-binder weakening, capture-avoiding renaming and correctly remapped exchange; unused-binder strengthening is not generally valid when carriers may be empty. Exchange does not canonicalize contexts as unordered sets.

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

Mathematical undefinedness, operational failure/divergence, unsupported checking, deterministic admission rejection and execution interruption remain distinct. An out-of-domain mathematical application is never undefined language behavior: executable use requires a discharged/explicit precondition or a separately declared checked/status interface, otherwise it rejects.

### TARGET-SEM-010 — Compiler phases are transactional

Every phase consumes or borrows one valid predecessor and either publishes one complete validated successor or publishes no successor. Failure MUST NOT mutate shared or previously published authority, leak a partially constructed successor, or make a failed candidate observable.

A consuming Rust implementation is not required to return the predecessor on failure. Returning or retaining the predecessor is an implementation convenience; the normative rule is atomic publication and isolation of shared authority.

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

### TARGET-MOD-005 — Compilation session and phase-scoped policy

A compilation session fixes its semantic schema/capability version, exact source/dependency boundary, semantic snapshot, evidence and rule-availability policy, and semantic resource-observation policy before any phase that consumes them.

The session may select a target/runtime ABI early, but target-independent artifacts MUST NOT accidentally encode target layout or ABI as semantic authority. Target signing later binds the exact selected target, runtime ABI/threading/reentrancy profile, and physical policies to the already-audited result.

Compiler admission policy and operational run limits are distinct from runtime resource-failure semantics. They have explicit identities and applicability under §28. A policy that changes the interpretation or availability of a semantic rule belongs in the relevant statement. Choosing between equivalent implementations of that rule ordinarily belongs in validation/execution provenance.

Values fixed for a result cannot be substituted after the proof depending on them. Policy changes require a new applicable successor or revalidation; late attachment cannot repair an audit performed under a different policy.

Classify resource settings by their effect, not their names. A semantic quota or observable failure/finalization rule enters the relevant semantic statement/specialization. A deterministic admission ceiling or requested analysis guarantee enters the applicable query/admission authorization. An operational timeout, cancellation or implementation-cache capacity enters execution provenance. A setting called “fuel” can play any of these roles and must declare which. Each semantic key binds the relevant semantic-policy projection, not unrelated session configuration. Merely exhausting an operational limit cannot change the admitted language meaning.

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
- static named/local model requests;
- source-visible usage operations where required.

When the Dynamic Model Capability is enabled, the source language additionally admits explicit runtime-selected model requests. Without it, an executable dynamic request fails explicitly at the appropriate boundary; it cannot be silently erased, resolved to an arbitrary static model, or replaced by a fabricated dictionary. Requiring local static algebra does not defer ordinary closures or indirect calls.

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

- one exact source value-space domain;
- one exact codomain;
- totality contract;
- effect signature;
- failure signature for any admitted operational failure;
- computability disposition;
- provenance.

A morphism schema may bind ordered universe parameters, value-space parameters, constructor parameters, and evidence requirements. Executable monomorphization supplies a total substitution for every requirement.

Here domain/codomain name the input/output carriers, not the admissibility subset of a mathematical partial operation. Mathematical operation-domain conditions, computability, executable totality/failure and realization authority are separate. A resource-failing realization of an abstract total operation does not certify its bounded runtime carrier as a different total algebra.

### TARGET-ENTITY-004 — Relations, predicates, and decisions

The semantic system distinguishes:

- **mathematical relation** — proposition-valued and not necessarily decidable;
- **computable predicate** — executable morphism producing `Bool`;
- **decision procedure** — predicate plus evidence connecting its result to a proposition family.

No phase may infer decidability from the existence of a relation name.

Under an admitted strict partial-logic profile, relation atoms require every argument term to denote, including arguments unused by a translated relation formula. The mathematical relation and its guarded translation remain distinct from a runtime decider.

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

Theory sorts are nondependent, owner-bound declarations, distinct from executable value spaces and generic parameters. The proposed initial partial-logic semantics permits empty sort carriers; structural Unit remains a singleton with a sealed inhabitant. An established defined nullary application requires an inhabitant; a nowhere-defined partial nullary operation need not. Source nullary, unary-Unit and product-argument arities remain distinct.

Each admitted theory binds its logical schema/profile and exact operation-domain declarations. Finite cyclic domain constraints are not implicit least/greatest fixed-point definitions. Initial automatic-domain use rejects unsupported cycles under its named admission policy; representability of the theory, supplied finite proof checking and model checking remain separately admitted capabilities.

### TARGET-ENTITY-006 — Models

A model is a complete interpretation of exactly one theory. It MUST:

- interpret each required sort exactly once;
- interpret each operation exactly once;
- interpret each relation exactly once where present;
- give every required law and every generated exact-domain correspondence obligation one effective certification disposition for the exact instantiated proposition within the selected model-core/admission-policy-version record;
- bind accepted evidence sufficient for that disposition under the selected policy, including both directions of exact-domain correspondence where required;
- contain no missing, duplicate, extra, or incompatible mapping.

Multiple valid evidence artifacts may coexist and do not create duplicate mappings or distinct mathematical model meaning. An effective disposition may use one or more witnesses only under an admitted evidence-combination/checking rule. Alternative policy-bound admission records remain distinct authorizations; a consumer binds the exact selected one rather than conflating them. Conflicting effective dispositions within one admission record reject.

Partial models require a distinct future entity and MUST NOT inhabit the complete model type.

Distinct theory sorts may interpret to the same carrier without becoming the same declaration; terms are sorted before substitution. Complete interpretation includes the exact operation-domain obligations of the admitted profile. Model core, law/domain certification, executable realization and transformation authority remain separate.

Certification reconstructs its transitive dependency graph and rejects the certification authority being minted in its own closure. Acyclic evidence must still establish actual satisfaction under admitted assumptions; importing a theory axiom as proof that this interpretation satisfies it is forbidden.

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

Evidence dependency references are kind-/schema-/context-bound and complete. A model-certification node may use independently established facts or explicitly permitted trusted assertions, not an opaque or transitive self-certification cycle. Finite graph acyclicity is necessary, not sufficient, for accepted evidence.

### TARGET-ENTITY-008 — Equality strata

Loom distinguishes:

1. identical declaration;
2. definitional equality under a named, versioned normalization contract;
3. propositionally evidenced equality;
4. explicit isomorphism with inverse evidence;
5. physical representation compatibility, which is outside semantic equality.

Equal content fingerprints do not automatically merge declarations.

Strict equality in an admitted partial-logic profile requires both terms to denote. Identical undefined syntax is not reflexivity evidence. Partial substitution must establish defined images for every source-context variable, including unused ones; model carrier coincidence does not authorize an ill-sorted equality.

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

The first complete public generic profile supports:

- ordered rank-1 value-space parameters such as `A`, `B`, and `E`;
- generic AVS declarations such as `Option<A>` and `Result<A,E>`;
- generic morphism schemas such as `map<A,B>` and `fold_left<A,S>`;
- constraints expressed as explicit first-order theory/model requirements;
- deterministic specialization of every executable use.

The first public profile does **not** require a parameter ranging over value-space constructors. `Option.map`, `Vector.map`, and `Vector.fold_left` may be explicitly named generic morphism schemas without first implementing `Functor1<F>` or `Foldable1<F>`.

A later fixed-constructor profile may add declared parameters such as unary `F<_>`. Such a parameter is a meta-level value-space-constructor parameter, not a runtime value and not a general higher-kinded unification variable. It has a declared arity, may appear only in saturated applications, and must be substituted before executable physical planning.

Neither profile requires:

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

Recursive generic declaration groups use a **transactional knot-tying protocol**. Before expanding any specialized recursive field, specialization MUST:

1. compute the specialization identity of the complete ordered declaration group from the generic group identity plus exact substitutions and selected semantic authorities;
2. reserve transaction-local identities for every group member by stable member ordinal;
3. expand constructor and field expressions using those reservations for recursive references rather than recursively re-entering specialization;
4. validate that every reservation is completed, every recursive reference remains in the declared group, and no unresolved specialization survives;
5. publish the complete group atomically or publish nothing.

The specialization engine distinguishes:

- **same-key recursion** — a recursive reference to the currently reserved group/member and therefore resolved through the reservation;
- **polymorphic recursion** — a recursive reference requiring a different specialization key, rejected in the current rank-1 profile unless a later versioned contract enables it;
- **concurrent or re-entrant same-key requests** — coordinated through one reservation owner and a deterministic wait/join or fail-closed protocol; they MUST NOT observe incomplete members, start duplicate publication, or deadlock silently.

Incomplete reservations MUST NOT escape into a shared specialization cache. Failure MUST leave no partially published specialized declaration.

Theory-sorted substitution is checked before concrete carrier collapse. A many-sorted model projection binds the exact sort (for example M.State versus M.Symbol); M.Carrier is only a declared alias. Domain/model assumptions checked conditionally in a generic body remain obligations at the appropriate instantiation/call boundary. They do not vanish through specialization or proof erasure.

### TARGET-GEN-004 — Specialization, authorization, and artifact identity

Loom separates semantic specialization, authorization, build recipe and actual artifact identity:

```text
SemanticSpecializationKey
    generic declaration identity
    + concrete universe/value-space substitutions
    + exact selected model and operation identities
    + relevant semantic effect/failure/resource-policy projection where behavior changes

CompilationAuthorizationFingerprint
    exact evidence records
    + evidence policy
    + checker/normalization environment
    + accepted assumptions and trust roots
    + applicable deterministic admission contract and requested guarantee

BuildRecipeKey
    semantic specialization key
    + authorization fingerprint where it affects admitted compilation
    + compiler/capability version
    + target/runtime ABI
    + implementation/optimization configuration and artifact-affecting physical policy

ArtifactFingerprint
    build recipe key
    + exact selected checked result and applicable transformation/retention authority
    + emitted-content digest or canonical deployment/artifact manifest
```

Operational timeouts, cancellation and cache-capacity settings are execution-receipt inputs, not semantic specialization fields. Deterministic admission settings bind applicable queries and authorization; runtime-observable quotas/failure rules bind the semantic specialization. An operational setting belongs in artifact provenance when needed, but cannot silently alter semantic identity or the meaning of an established artifact.

Selected evidence identities are recorded by the specialization/authorization transaction, not injected into SemanticSpecializationKey merely because they justified admission. The transaction MUST retain the exact binding from its authorization to its semantic specialization.

Two accepted proofs of the same proposition do not automatically create two semantic specializations. Evidence may change which rewrites or compilation paths are authorized and therefore change the authorization or artifact fingerprint without redefining the program's semantic specialization.

A support/evidence-policy change that leaves the selected model and concrete operation identities unchanged does not change the MasterGraph declaration/content identity and need not change the semantic specialization key. If the policy selects a different model, operation, decision procedure, or semantically distinct failure/effect specialization, the `SemanticSpecializationKey` MUST change.

Two semantic specializations with equal native ABI remain distinct when their declarations, substitutions, selected models, or selected operations differ.

A recipe key identifies the requested build inputs, not necessarily one emitted output. Interrupted search, checked OriginalRetained and an actually transformed result can share a recipe while producing distinct selected-result/artifact bindings. Deployable evidence binds the actual selected result and emitted content, including runtime/symbol/dependency bindings required by that backend. A canonical manifest may identify logical code/data and external requirements without placing raw relocated JIT pointers in stable semantic identity. No universal native byte bundle is required. Cache reuse must verify the appropriate exact recipe, selected-result and content/evidence relationship; recipe equality alone is insufficient.

### TARGET-GEN-005 — Static versus dynamic models

Static model resolution is the default. It selects one exact model, specializes operations, and erases evidence.

Dynamic model selection occurs only through an explicit source request. It materializes a runtime dictionary after its semantic schema is fixed. A dynamic dictionary does not make value-space layout generic.

Public Language requires the local static path, with exact accepted evidence and specialization. Runtime-selected dictionaries are preserved under the separately enabled Dynamic Model Capability, not an unconditional Public Language prerequisite. An unenabled dynamic request fails explicitly; no static substitution, request erasure or implicit dictionary is permitted. The dynamic contract identifies actual prerequisites, which need not include global MasterGraph or Lean for a local implementation.

### TARGET-GEN-006 — Extended constructor-parameter saturation

When the post-preview fixed-constructor profile is enabled, every executable constructor parameter has one concrete declared constructor substitution by the validated `ResolvedMonoCatModule` boundary.

Every application such as `F<A>` must be saturated and resolve to one concrete applied value-space expression such as `Vector<A>`. No constructor variable, kind placeholder, or unsaturated application may survive into evidence-erased executable semantics or physical planning.

An unresolved constructor parameter may remain only in semantic-only knowledge that cannot cross the executable boundary. This requirement is not part of the first public-preview gate.

### TARGET-GEN-007 — Semantic specialization precedes physical sharing

Semantic specializations remain distinct through MonoCat, evidence resolution, diagnostics, and conformance even when later physical plans are equivalent. Optional native-body sharing may occur only after complete representation, ownership, status, and backend-legal equivalence has been established. Equal ABI or equal layout alone is insufficient.

### TARGET-GEN-008 — Shared canonical semantic identity substrate

Program-local value spaces, AVSs, constructors, recursive declaration groups, and generic specializations use the same versioned canonical encoding and stable declaration/content identity substrate as MasterGraph.

This shared substrate does not imply global MasterGraph publication or lookup. During the public-language profile it supplies canonical identities to the compiler-local semantic overlay. Global snapshots, resolution policy, evidence lookup, and Lean import remain separate later integrations.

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

A consuming `Case` MUST perform this transfer as an **arm-entry semantic ownership transaction**. The dispatcher selects and validates the active alternative while the parent obligation remains live. The selected arm then performs one infallible commit that kills the parent obligation and publishes exactly the owned obligations of that active variant. No recoverable failure is permitted halfway through this ownership hand-off. Failure before commit leaves the parent live; after commit the parent is dead and the complete active child set is live.

Borrowing elimination never performs this transfer. Every nested projected borrow carries an exact semantic component path while retaining the **ultimate lifetime-owning borrow root** of the outer managed/stack/static region; an immediate unboxed structural parent is not sufficient lifetime authority.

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
- a borrow may escape only through authorized semantic promotion with a proved physical realization;
- no arbitrary boxing is introduced to repair an unresolved semantic parameter.

This policy allows `List<A>` without making `Box` part of its semantic meaning. Alternative unique, arena, compact, or region representations may be added later as explicit profiles.

### TARGET-AVS-009 — Constructor-family representation map

Every materialized closed constructor family has a validated map containing at least:

```text
ConstructorIdentity
    <-> SemanticInjectionPath
    <-> PhysicalDiscriminant
    <-> ActivePayloadRegion
    <-> VariantOwnershipProfile
```

`PhysicalDiscriminant` is a tagged physical-planning category:

```text
StoredTag
Niche
Sentinel
ExternalSelector
```

The first conforming representation profile permits only `StoredTag`. Later discriminants require separate validation and lowering contracts. Discriminants, payload offsets, and dispatch strategy never participate in AVS semantic identity.

### TARGET-AVS-010 — Cyclic runtime values

The first recursive AVS profile guarantees finite constructed values and shared DAGs. General cyclic data values require a separately specified construction, publication, tracing/collection, equality, and destruction contract and are deferred.

## 9. Functions, closures, and recursion

### TARGET-FN-001 — Functions are morphisms

A function declaration denotes a morphism or morphism schema with one exact semantic domain and codomain. Multiple source parameters are represented by an explicit source application convention and a derived product tree or curried structure.

### TARGET-FN-002 — First-class callables and layered usage authority

The language target supports static references, captured and nested closures, curry/uncurry, dynamic evaluation, recursive closures, and explicit dynamic dictionary methods. Domain/codomain and physical pointer shape alone do not establish callable usage authority.

Keep distinct:

- exact source declaration and semantic specialization identity;
- stable protocol-declaration reference, including its declaration role;
- declared/derived invocation, parameter-usage, result-mode, and escape requirements;
- construction-local capture modes, semantic paths, correlated roots, and lifetime facts;
- recursive-current authority and its construction/lifetime scope;
- occurrence-local candidate origins, use requirements, and checked compatibility;
- UsageLinearity's proof that actual uses and captures satisfy the requirements.

CallableMaterialization derives topology and requirements from sealed predecessor authority. It MUST NOT assume a future usage audit succeeded in order to create that audit's input. UsageLinearity later checks fulfillment; physical planning realizes the accepted obligations.

A closed candidate set uses the specified exact meet of every candidate contribution, without dropping an inconvenient candidate. Exact declaration identity is not replaced by an equal payload or helper name. Lifetime compatibility is a relation between construction facts and interface requirements, not a guessed total order of `Static`, `NoCaptures`, and `Captured`. Borrowed result alternatives retain source/branch correlation.

An open-indirect protocol declares an exact conservative admission contract and the authority ensuring every runtime candidate conforms. Missing proof is not an empty closed set. Supported finite producer rules may start conservatively, but `Multiple/Borrowed/MayEscape` with no duplicate/discard guarantee is not mandated for every callable forever.

More expressive producer rules or local refinement require separately approved soundness/completeness contracts (§29); general inference is not a prerequisite for the initial callable profile.

A derived callable contract MUST keep the following logical dimensions distinguishable where applicable:

| Dimension | Authority question |
|---|---|
| Invocation multiplicity | How many invocations does the declared protocol permit? |
| Environment consumption | Does invoking consume, borrow, or otherwise transition the captured environment? |
| Duplication / discard | Which guarantees authorize copying or discarding the callable value itself? |
| Invocation / result lifetime | Which construction roots and regions must remain live, including correlated borrowed results? |
| Acquisition / transfer | How was the callable/capture acquired and to which obligation does a move or promotion bind? |
| Escape policy | Which invocation, storage, return or noescape boundary is authorized? |

This is a logical authority schema, not a mandatory monolithic Rust record. Declaration requirements, construction-local facts, occurrence/candidate relations and audited fulfillment remain separate. A physical environment pointer, one domain/codomain arrow or one generic “callable capability” flag cannot replace these distinctions.

Ordinary first-class callables, captured closures, indirect calls and traversal callbacks remain required in their declared language profiles independently of runtime-selected model dictionaries. Dictionary methods acquire these same callable and usage obligations whenever the Dynamic Model Capability is enabled; deferring dictionaries cannot defer the ordinary callable surface.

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

### TARGET-FN-006 — Library recursion schemes without mandatory surface primitives

Recursion schemes remain positive extended-library design targets rather than mandatory surface forms. Candidate families include cata, ana, hylo, para, and apo. The restoration/development matrix MUST retain a separate row and explicit preserved/developed/deferred disposition for each scheme; a separate subprofile does not remove any of them from tracking.

An enabled library operation specifies supported AVS/functor schema, evaluation order, termination/productivity assumptions, failure behavior, capture/invocation and usage obligations, and lawful optimization evidence. Its algebraic name alone grants no purity, totality, fusion, or unrestricted duplication.

The first public-language profile does not require this family. Nor must every scheme be implemented to claim an unrelated extended numeric/semantic feature. Before claiming a recursion-scheme library subprofile, publish its exact mandatory operation set and passing verticals. Historical tests/algorithms may be reused under current authority.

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

## 10. Effects, failure, resource observation, usage, and linearity

### TARGET-EFFECT-001 — Semantic effect signatures

Every executable morphism has an ordered `SemanticEffectSignature` covering behavior made semantically observable by the active language profile, including as applicable:

- input/output;
- user-visible mutation;
- explicit process interaction;
- user-defined algebraic effects.

Allocation, reference-count traffic, cleanup scheduling, and ordinary ownership bookkeeping are not semantic effects merely because the runtime performs them. Recoverable status production belongs to failure/totality. Observable allocation failure, resource lifetime, and finalizer behavior belong to the separate resource-observation summary.

Equal domain and codomain do not make morphisms interchangeable when semantic effects differ.

### TARGET-EFFECT-002 — Failure and totality signatures

Each morphism has one explicit `FailureAndTotalitySignature` whose totality disposition is one of:

- `ProvenTotal`;
- `TotalUnderPrecondition(proposition)`;
- `StatusPartial(failure_signature)`;
- `GeneralRecursive`;
- `Unknown`.

The signature records ordered recoverable failure cases and their conditions where known. A context requiring totality rejects `Unknown` and incompatible partiality. Fatal internal representation violations are not recoverable failure cases of the mathematical morphism.

These dispositions classify executable realization behavior, not the mathematical exact-domain predicate. A TotalUnderPrecondition realization binds its precondition's correspondence to the selected operation domain, or explicitly names a restricted interface. StatusPartial does not turn operational failure into a mathematical carrier value or authorize an otherwise undefined application.

### TARGET-EFFECT-003 — Resource observation summary

Every executable morphism has a target-independent resource-observation summary sufficient for the semantic policy selected before EffectAudit. It records relevant acquisition/allocation events, ordered observable failure, resource lifetime/finalizer observations, publication/rollback, and destruction-order constraints.

Physical allocation, RC traffic, or descriptor scheduling is not automatically a semantic effect. Later physical planning MUST establish a correspondence between concrete actions and audited semantic resource obligations, including any newly exposed observable failure. It cannot retrospectively declare an unaudited event unobservable.

Compiler-only analysis budgets and operational cancellation are not runtime failure cases of the mathematical morphism. A language-defined quota, even if implemented using “fuel,” has its own semantic event/failure/cleanup contract. Apply the role-based policy distinction in TARGET-MOD-005 and TARGET-COST-001.

A physical candidate that introduces observable failure outside the audited semantic resource contract MUST be rejected. Fresh audits alone do not establish source equivalence. Accepting an alternative requires a separately authorized earlier semantic transformation with checked source-to-candidate correspondence and fresh applicable audits before physical planning. Neither published source authority nor its resource contract may be amended in place to excuse the candidate.

### TARGET-EFFECT-004 — Semantic usage capabilities

Source-level usage has independent Duplicable and Discardable capabilities established by the applicable semantic rules/evidence, not pointer size, RC representation, host traits, or accidental machine-word copyability.

| Duplicable | Discardable | Usage class | Obligation at each reachable normal/recoverable exit |
|---|---|---|---|
| yes | yes | unrestricted | zero or more authorized uses |
| no | yes | affine | at most one consumption; authorized discard permitted |
| yes | no | relevant | at least one authorized use/discharge |
| no | no | linear | exactly one authorized consumption/discharge |

These exit requirements do not prove eventual consumption on an uncertified infinite execution. Every finite transition and recurrence invariant remains safe; divergence does not count as discharge. Eventual-consumption liveness requires separate authority.

An exposed interface guarantee of false means “not guaranteed through this interface,” not proof that every inhabitant intrinsically prohibits the operation. Consumers need an exposed guarantee or independently applicable stronger proof before acting. Missing proof does not authorize an operation merely because some possible inhabitant might support it.

### TARGET-EFFECT-005 — Consume, borrow, promote, duplicate, and discard

Source semantics include:

- **consume**: transfer one semantic use obligation under an exact protocol;
- **borrow**: establish scoped observation under a live ultimate root;
- **promote**: establish an independently owned result only under a named semantic permission proof binding the source authority, escape site, result capability, and remaining source obligations;
- **duplicate**: create additional independently exercisable authority only when authorized;
- **discard**: discharge an unused obligation only when authorized.

Physical retain is a later realization, not the definition or proof of semantic promotion. Extending storage lifetime does not create permission to duplicate a linear capability. One nonduplicable authority MUST NOT become two independently exercisable authorities, even if both outputs are labeled linear. Pointer count, lineage count, or changed capability labels alone do not establish conservation.

Promotion is narrowly the semantic operation above. Transfer, resource-specific splitting, and physical lifetime extension are separate named rules. A permitted split MUST state the resulting compatible authorities and outstanding obligations; a raw handle alias is not evidence.

Every borrow retains its ultimate lifetime-owning semantic root expression and exact projection path. Semantic lifetime authority is distinct from later LIR `BorrowRoot`/ownership-atom IDs. Joins may retain:

```text
Concrete(root)
Static(stable declaration)
Phi(ordered predecessor -> root expression)
```

Every execution has its actual supplying root. Branch/root/value correlations MUST remain intact. A join may retain correlated alternatives, use an authorized promotion, remain in a tagged branch, or fail at the unsupported-profile boundary; it MUST NOT choose one predecessor arbitrarily.

A promotion may fail before its semantic commit only under its declared failure contract, leaving source obligations intact. Successful promotion establishes exactly the stated successor obligations; later retain/copy/move planning must prove that realization.

### TARGET-EFFECT-006 — Branch and loop usage

The usage audit MUST validate:

- all branch-specific obligations;
- ownership/usage-compatible join values;
- loop-carried obligations and complete `LoopBackedgeUsagePlan`s;
- borrow-root scope and lifetime;
- exact consumption on every normal and recoverable reachable path;
- no duplication without authority;
- no implicit discard without authority;
- no use after consume;
- no borrow escape without authorized semantic lifetime/escape evidence or promotion.

### TARGET-EFFECT-007 — Language `Result` versus runtime status

`Result<A,E>` is an ordinary Loom coproduct value. `LoomStatus` is the native runtime/host recoverable-failure ABI. They are distinct.

A compiler/runtime bridge MAY translate a declared failure signature into a `Result`-returning library wrapper. It MUST NOT silently reinterpret arbitrary status codes as user values or allow host exceptions to cross the FFI boundary.

### TARGET-EFFECT-008 — Structural capability derivation

For a finite nonrecursive AVS whose constructors and fields are closed and known, usage capabilities are derived structurally unless an explicit evidenced model states a different lawful operation:

- a product is duplicable iff every component is duplicable;
- a product is discardable iff every component is discardable;
- a closed coproduct is duplicable iff every possible active alternative is duplicable;
- a closed coproduct is discardable iff every possible active alternative is discardable.

An exponential/callable field is an explicit capability boundary rather than an ordinary structural leaf. Its static capability is the `CallableUsageContract` attached to the field's callable protocol. Domain/codomain value spaces alone do not determine whether a callable may be duplicated or discarded. Construction facts determine intrinsic capabilities; an admitted construction MUST satisfy every guarantee exposed by its protocol. Stronger intrinsic capability may remain hidden. A weaker construction requires a separately valid weaker interface or rejection, never silent weakening of the original protocol.

Invocation-lifetime conformance and result-lifetime/result-mode conformance are distinct obligations. The construction must satisfy all result-borrow relationships, source/branch correlations, and owned-versus-borrowed promises after the call. Surviving invocation alone is insufficient. Lifetime compatibility remains relational, not exact class equality or a guessed Static/NoCaptures/Captured ordering.

The Recursive AVS Profile A extends this derivation to guarded recursive declarations. Each recursive capability is the **greatest fixed point** of a monotone equation over the finite Boolean capability lattice. The recursive sub-spec MUST define monotonicity, allowed positive/guarded recursive occurrences, variance, callable/opaque/negative occurrences, same-group references, and rejection outside the supported fragment.

For the canonical list profile:

```text
Duplicable(List<A>)  iff Duplicable(A)
Discardable(List<A>) iff Discardable(A)
```

Physical shareability is separate. Copying an RC handle is not a semantic duplication operation unless the AVS has `Duplicable` authority.

### TARGET-EFFECT-009 — Immutable obligations, lineage, and path-sensitive state

Every explicit usage obligation binds the exact semantic value lineage it governs, the applicable semantic capability proposition/result and authority, and authorized consumer rules. Incidental proof-witness identity is not part of that semantic obligation merely because the witness established admission. Exact evidence, assumptions, checker and trust policy bind its authorization separately; a meaning-selecting rule/model/result still belongs in semantic authority. The obligation identity is immutable. Region/outcome-dependent availability, transfer, consumption, and join state live in separate state/transition records, not inside that identity.

Duplicate, promotion, transfer, constructor, and backedge transitions preserve exact input/output lineage relationships. Creating a new obligation with an equal capability or similar origin is not a substitute for binding the correct lineage. Unrestricted values may have lineage without acquiring fictional linear obligations.

Static recurrence slots and transitions describe dynamic instances without allocating a new stable identity for every runtime iteration. A slot's reuse cannot justify simultaneous old/new owners. Lineage identity never recursively depends on the obligation or mutable state it is intended to identify.

Later lowering derives physical actions without fabricating or erasing semantic discharge. Ordinary discard requires Discardable. Protocol completion, close, cancellation, return, constructor transfer, or other authorized consumers require their exact rule and failure/outcome contract. Physical reclamation alone proves none of these, even when an authorized protocol consumer is implemented inside a cleanup routine. A compiler-inserted no-op sink is not an authorized semantic use.

### TARGET-EFFECT-010 — Audit dimensions remain distinct

`EffectAudit` validates and publishes three separately addressable records:

```text
SemanticEffectSignature
FailureAndTotalitySignature
ResourceObservationSummary
```

A pass or optimizer may compare them jointly, but MUST NOT collapse them into one vague purity flag or one numeric score.

## 11. Core value spaces and numeric foundation

### TARGET-CORE-001 — Required scalar and structural values

The first public profile includes:

- `Unit`;
- `Bool`;
- `Int`;
- `Ordering`;
- binary product and coproduct;
- callable/exponential values;
- named library carriers defined below.

Later enabled profiles add `Never`, `Char`, `String`, `Rational`, and `Real` under their own conformance requirements.

### TARGET-CORE-002 — Integer standard and primitive identities

`Int` is signed 64-bit two's-complement integer (`i64`) in the target core.

The primitive registry distinguishes at least:

```text
Int.add_checked       Int.add_wrapping       Int.add_saturating
Int.sub_checked       Int.sub_wrapping       Int.sub_saturating
Int.mul_checked       Int.mul_wrapping       Int.mul_saturating
Int.neg_checked       Int.neg_wrapping       Int.neg_saturating
```

The default source arithmetic profile selects the checked identities:

- addition, subtraction, multiplication, and negation return explicit overflow status;
- division returns division-by-zero or signed-overflow status;
- remainder follows the exact documented signed convention;
- shifts validate shift count;
- no primitive invokes undefined host behavior.

Checked arithmetic is `StatusPartial`. It is not associative under ordered-observable overflow and MUST NOT inherit wrapping-integer reassociation evidence. Only explicitly wrapping same-width operations may use the current finite-word ring/monoid laws. Saturating operations have distinct laws and optimizer identities.

Historical wrapping-only implementations are migration evidence, not authority for the checked source default. A primitive-semantics reconciliation package must align the evaluator, optimizer, LIR interpreter, JIT, diagnostics, and tests before EffectAudit or algebraic optimization depends on these primitives. Whether that package has completed belongs in a source-bound conformance record, not this durable semantic rule.

`Int` is not silently arbitrary precision. A future `BigInt` is a separate library value space.

### TARGET-CORE-003 — No floating-point foundation

`f32` and `f64` are not Loom core value spaces and MUST NOT be introduced as accidental public primitives, universal numeric carriers, or semantic optimizer assumptions.

Compiler telemetry or external FFI may use host floating point only outside Loom semantic authority and under explicit boundary contracts.

### TARGET-CORE-004 — Exact bounded Rational

`Rational` in this profile is a normalized pair of `Int` values: signed i64 numerator and strictly positive i64 denominator. Canonical form is reduced by greatest common divisor, with zero exactly `0/1` and sign in the numerator.

For construction and each enabled arithmetic operation, success is determined by representability of the exact normalized result, not overflow in an unnecessarily narrow intermediate. Zero denominator/divisor and a normalized result outside this carrier return the specified distinct failure. No rounding or silent promotion to another numeric carrier occurs.

A Rational profile claim MUST include canonical construction, equality and exact ordering comparison, negation, addition, subtraction, multiplication, and division with their declared failure contracts. Construction-only support is a partial implementation, not a conforming Rational profile. Wider checked intermediates/cross-cancellation are implementation options; signed i128 is sufficient for the ordinary exact binary formulas over valid inputs in this bounded profile. Any proposed algorithm still requires executable boundary tests, including minimum i64 numerator, normalization that restores representability, and denominator/sign edge cases.

Arbitrary-precision Rational over BigInt remains a different optional carrier.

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

### TARGET-CORE-008 — Never is the uninhabited value space

`Never` is the categorical initial object for executable value-space semantics:

- it has no constructors and no runtime values;
- a morphism from `Never` to any value space is elimination from an impossible input;
- it is not represented as `Unit`, a zero-sized inhabited value, or an arbitrary bit pattern;
- reachable production of `Never` is impossible; a path ending in process termination or a proven impossible branch has no returned `Never` value;
- LIR may use an `Unreachable` terminator only after validation proves the path has no dynamic execution.

`Never` is not required by the first public preview unless its complete semantic and CFG contract is implemented.

## 12. Theories, models, and source-facing algebra

### TARGET-ALG-001 — Surface theory declarations

The public language profile must provide a stable abstract form for declaring:

- theory sorts and parameters;
- operations and relations;
- quantified laws;
- explicit theory extensions;
- source application convention.

Exact punctuation may remain provisional until its semantic lowering is proven.

Public Language includes the program-local first-order theory/model declarations, deterministic local selection and exact identities needed by its admitted generic schemas. Global MasterGraph snapshot lookup, imported model/evidence authority and Lean integration remain separately gated by Semantic Integration. Shared canonical identity does not require early global publication.

The selected nondependent first-order fragment includes explicit operation-domain declarations and their identified proposition schema/profile. Syntax admission is distinct from proof acceptance. The focused Sorts contract supplies the detailed candidate rules; no source parser or broader theory language is implemented by accepting this target.

Public Language requires `BoundedTheoryInclusionV1`, at minimum a named single-parent Semigroup-to-Monoid-style inclusion: total parent-to-child effective sort/operation/relation/law mapping, injectivity over parent-owned declarations, exact inherited-member origins, signature/domain/law preservation, complete child interpretation and a derived certified parent-model reduct admitted under the parent policy. Multiple parents/shared diamonds reject in this initial profile; a separately admitted later profile requires exact composed-member coherence. General guarded term/formula maps, arbitrary repeated instantiation or colimits are not preview prerequisites. The owning W2 execution contract pins the exact supported extension profile and negative cases.

### TARGET-ALG-002 — Surface model declarations

A model/implementation declaration binds a concrete value space or constructor and concrete morphisms to a theory. Compilation verifies complete effective interpretation and independently admissible certification before the model becomes eligible. Complete interpretation does not require every mathematical operation to be total or every theory carrier to be inhabited.

The local static-algebra profile declares its accepted evidence forms, checker/rule identities, assumptions and supported law fragment before admitting models. A source declaration is not proof: missing or unsupported evidence fails closed. A bounded initial checker/rule/model set is permitted only under an explicit profile contract and cannot be described as arbitrary proof support. Evidence erasure occurs only after eligibility is established.

Eligibility is capability-specific: semantic-only certification may serve admitted mathematical queries, while executable resolution requires a supported realization and its exact effect/failure/resource/usage contract. The selected law/domain fragment and any automatic-domain cycle restrictions must be pinned before admission. A weaker sufficient guard cannot be called the exact mathematical domain.

### TARGET-ALG-003 — Model resolution

Resolution order is deterministic and policy-bound:

1. explicit named model selection;
2. local/module-scoped eligible model overlay;
3. imported MasterGraph resolution policy.

Implicit resolution succeeds only with exactly one eligible model. Zero candidates and multiple candidates are compile-time errors.

The local-only profile admits the explicit and local/module-scoped cases above. It must diagnose an unavailable imported authority boundary rather than guessing a model; it does not require global MasterGraph lookup to implement local selection. The global integration profile adds the imported step under its exact snapshot and policy contract.

Every candidate is filtered by the requested semantic/executable capability and bound sort/operation/domain authority. A semantic-only model cannot pass executable selection merely because it has a carrier and laws; missing realization fails before executable specialization publication.

### TARGET-ALG-004 — Static and dynamic dispatch

Static resolution specializes and erases evidence. Dynamic model dispatch requires an explicit source request and produces a represented dictionary after semantic resolution.

No runtime dictionary is created merely because a theory or model exists.

The static part is mandatory for Public Language. The dynamic part activates only for the separately enabled Dynamic Model Capability and requires complete admission, construction/publication, method projection/invocation, borrowing, promotion/escape, failure cleanup and destruction evidence. Global/imported model authority is an independent integration boundary. Merely enabling ordinary indirect calls or closures does not claim dynamic-model support.

Enabled direct, indirect and dictionary-method calls preserve the selected model/operation/actual-argument domain preconditions and the lifetime/scope of supporting facts. Runtime checks are separately declared interfaces; static inability to prove a condition is not implicit permission to insert an effectful check.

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

`Functor1`, `Foldable1`, and similar theories over a declared unary constructor parameter belong to the post-preview extended semantic profile. They become executable only after:

- fixed-arity constructor parameters have stable identities and exact saturation rules;
- their interaction with MasterGraph's first-order boundary is explicitly versioned;
- concrete constructor substitutions are resolved before evidence erasure;
- model/evidence selection is deterministic;
- the operational behavior of each mapped implementation is separately audited.

The first public profile may expose explicitly named `Option.map`, `Vector.map`, and `Vector.fold_left` without claiming a general `Functor1` or `Foldable1` theory.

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

Recursive AVS Profile A adds:

- `List<A>`;
- linear-tail recursive examples sufficient to validate recursive identity, borrowing/consuming elimination, capability derivation, and stack-safe iterative destruction.

Recursive AVS Profile B adds branching tree examples only after a no-fail branching-destruction traversal contract is approved and implemented.

### TARGET-STDLIB-003 — Required operations

The initial source library SHOULD provide at least:

**Option**

- `map`, `bind`, `unwrap_or`, `is_some`, `is_none`.

**Result**

- `map`, `map_error`, `bind`, `unwrap_or`.

**Vector**

- construction from a bounded source sequence;
- `length`;
- borrowed `get`;
- explicit promoted/owned retrieval where supported;
- consuming `map`;
- the initial canonical fold.

The canonical fold has a semantic result `S` and an explicit status-partial failure signature; `StatusResult<S>` is not a Loom source value space and is not normative notation:

```text
folder<A,S> :
    (Consume<S>, Borrow<A>) -> S
    with FailureAndTotalitySignature =
        StatusPartial(FolderFailure)

fold_left_borrowed<A,S> :
    (Borrow<Vector<A>>, Consume<S>, folder<A,S>) -> S
    with FailureAndTotalitySignature =
        StatusPartial(FoldFailure)
```

Its native ABI is the ordinary Loom calling convention: a result area published only on success plus a `LoomStatus`. A library wrapper MAY expose the same operation as `Result<S,FoldError>`, but that wrapper is a separate Loom coproduct operation and does not redefine the underlying failure signature.

Accumulator ownership crosses the call boundary through an exact **call-entry ownership commit**:

1. before the commit, the fold driver owns the current `S`;
2. call-target/protocol/ABI guards complete while the driver still owns `S`;
3. successful entry atomically transfers the `S` obligation to the folder;
4. folder success consumes the old `S` and publishes exactly one replacement `S`;
5. folder recoverable failure performs an infallible authorized discharge of the old `S` and publishes no replacement;
6. the driver treats the prior `S` as dead after a non-success return and cleans only driver-owned loop context.

If a relevant or linear accumulator has no infallible failure/cancellation/protocol discharge, that folder is not admissible for this status-partial fold. A possibly failing cleanup cannot be left implicit; it requires a different explicit recovery-state result contract.

The vector remains owned by the caller, elements are borrowed, order is strict left-to-right, and consuming-vector fold is a later operation.

**Pair/Triple**

- construction and projections.

**Basic I/O**

- bounded preview-only integer, Boolean, and static UTF-8 literal output until managed String is available.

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


Traversal contracts separate callable-value acquisition/binding from invocation and from collection/loop resource events:

| Construct | Invocation behavior | Distinct authority |
|---|---|---|
| OptionMap | None invokes zero callbacks; Some attempts one invocation when control reaches it, whether that invocation returns or fails | Callback acquisition under strict evaluation, selected branch, invocation, result, discharge |
| VectorMap | One acquired binding is reused; a successful traversal invokes once per element in ascending order | Acquisition, repeatable invocation, allocation, initialized prefix, rollback, publication |
| Iterate | Step recurrence can be unbounded | Invariant captures, evolving state, recurrence invariant, exit result and continuation |

Callback acquisition may create or transfer a live obligation even when the empty branch is selected or vector allocation subsequently fails before any callback runs. The exact consuming/borrowing protocol governs discharge; zero invocations are not proof that nothing was acquired.

Repeatable invocation does not authorize duplicating the callable value. Duplicability does not prove that a consumed environment may be invoked again. An actual early failure stops the ordered traversal; the driver cannot claim the successful full-length callback count on that path. Evolving Iterate state is not assumed equal to its initial state, and invocation result/candidate precision requires explicit authority.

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
    -> Static evidence erasure
EvidenceErasedMonoCatModule
    -> Semantic signature derivation and validation
SemanticallyTypedMonoCatModule
    -> CallableMaterialization
CallableMaterializedMonoCatModule
    -> EffectAudit
EffectAuditedMonoCatModule
    -> UsageLinearityAudit
UsageAuditedMonoCatModule
    Final Target-Independent Operational Admissibility
    -> Target signing
TargetSignedMonoCatModule
    -> Checked optimization boundary (O0 retention or certified transformation)
CertifiedOptimizedMonoCatModule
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

A tiny pre-audit canonicalizer MAY run before callable materialization only for a closed set of intrinsic structural rewrites whose signature, evaluation, effect, failure, resource, and usage admissibility is inherent and independently checked. It is not the main optimizer and may not use algebraic models, target cost, or heuristic search.

### TARGET-PIPE-001 — SurfaceGraph

`SurfaceGraph` contains source-oriented constructs, unresolved names, patterns, declarations, imports, and provenance. It contains no target layout or ownership plan.

### TARGET-PIPE-002 — BoundGraph

`BoundGraph` resolves every executable source name to a stable bound identity under lexical scope, module imports, and shadowing. Later phases MUST NOT rediscover identity through string lookup.

### TARGET-PIPE-003 — CatGraph

`CatGraph` is target-independent, structural, point-free, and pre-monomorphic. The target permits explicitly represented value-space parameters/schemas and target-independent declarations/regions under their own contracts. Merely being open to later specialization does not mean the current graph stores parameterization.

It contains no fabricated concrete signature, sentinel StructureId, target layout, ownership atom, ABI, backend entity, or raw CFG identity. Concrete executable signature authority is established at the MonoCat semantic-signature boundary. Parameterization supported later must be represented explicitly, never reconstructed from display strings.

CatGraph is not MasterGraph and is not a universal mathematical knowledge store.

### TARGET-PIPE-004 — MonoCat specialization

The Cat-to-Mono boundary resolves:

- concrete executable value-space identities;
- complete enabled-profile substitutions;
- morphism-schema substitutions;
- static model and operation selection;
- semantic specialization identity;
- deterministic authorization inputs.

Unresolved executable parameters fail before representation planning.

Model-sort projections and domain preconditions bind the exact interpreted operation and semantic arguments. Executable obligations are discharged or explicitly propagated under the admitted generic/callable contract before the relying boundary; semantic-only interpretations are not executable substitutions.

### TARGET-PIPE-005 — Evidence erasure

Static evidence is replaced by the selected concrete operation or retained only as unobservable compiler metadata. A validator rejects every residual static evidence value before callable materialization.

A no-runtime-proof validation is not a waiver of domain obligations. The exact use-bound discharge or admitted precondition remains in compiler authority, including branch/model scope and relevant state validity.

### TARGET-PIPE-006 — Semantic signature derivation

Semantic signature derivation consumes evidence-erased concrete MonoCat and validates all definition-reachable executable topology, including helper references and callable associations, against exact concrete semantic identities.

Every position requiring an ordinary value/morphism signature has one. Internal environment-bearing positions may instead use an explicitly specified semantic environment schema where that is the downstream contract; they MUST NOT receive fabricated scalar/unit signatures to fill a table. Coverage is defined by the role of each reachable position, not blindly by every allocated arena entry.

Missing/contradictory signatures, foreign semantic IDs, inconsistent callable mappings, unresolved helpers, and sentinel defaults fail closed. The boundary exposes no raw typed constructor that assumes validation.

### TARGET-PIPE-007 — CallableMaterialization is a real topology pass

CallableMaterialization is mandatory, independently validated, and not a pass-through marker. Existing correct helper generation may remain upstream; materialization is responsible for complete callable authority, not redundant recreation.

It binds exact owner/declaration and specialization identity, declaration-role protocol references, construction-local capture contracts, recursive-current lifetime authority, structural callable-flow occurrence identities, occurrence-local candidate origins and requirements, exact closed-candidate meets, cross-field well-formedness, traversal-kind-aware call edges, and recursion/SCC completeness.

Direct calls, recursive-current calls, closed indirect candidates, and localized open indirect dependencies remain distinct. A shared helper/DefId, display name, equal interface payload, or arena-local numeric ID cannot substitute for missing occurrence/origin authority. Calls executed inside iteration bodies participate in executable reachability; nested callable construction is not itself execution of that callable's body.

The finite abstract candidate relation MUST soundly include all concrete runtime possibilities within the enabled fragment. Exact reconstruction of that abstract relation does not imply perfect concrete reachability precision. Unsupported/open states retain explicit meaning; they cannot be erased to make a topology eligible.

Materialization MUST NOT choose layouts, storage placement, pointer widths, ABI registers, or infer usage permission from physical representation. New production topology versions and their consuming EffectAudit migration must cut over atomically or production remains on the old accepted pair.

### TARGET-PIPE-008 — EffectAudit is a real operational audit

EffectAudit independently validates definition-reachable operational authority and publishes separately addressable effect, failure/totality, and resource-observation dimensions.

Finite ordered operational equations/graphs are authoritative for sequencing, branch/iteration scope, invocation, nonreturning behavior, recoverable failure, and resource/hidden-environment observation. Aggregate may-failure sets and other summaries are derived query views; they MUST NOT replace ordered operational meaning or erase localized unknown/open dependencies.

Exact-source binding, local operational slices, whole-program relationships, endpoint witnesses, and aggregate identities retain their distinct applicability. A local behavior slice need not inherit unrelated source changes; reuse must check its complete boundary (§29). No arbitrary program-equivalence canonicalization is required.

Each finite analysis declares whether it promises an exact fixed point or a conservative result and validates the complete authoritative equation/input universe. Missing, contradictory, reordered, self-supported, or illegally weakened authority fails closed. A resource-limited attempt is not a semantic answer.

EffectAudit does not prove UsageLinearity, approve optimization, or permit target/backend bypass.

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

LIR ownership validation cannot substitute for this semantic audit. The output is the final target-independent semantic artifact eligible for target binding.

Dictionary-method obligations activate when the selected execution profile admits dictionaries. They neither defer ordinary closure/indirect-call/traversal usage checks nor force the Dynamic Model Capability into Foundation or Public Language. The actual enabled profile controls admitted capabilities; unsupported executable requests must fail explicitly.

### TARGET-PIPE-010 — Target signing

Target signing binds the exact selected target, runtime ABI, primitive realization version, and relevant physical policy versions after both semantic audits and before target-bound optimization.

Semantic primitive identity, evidence/rule policy, and semantic resource-observation policy were already fixed before their consuming audits. Signing verifies and binds those identities; it MUST NOT introduce them for the first time or substitute them.

Equal layouts do not permit target substitution. Reusable target-independent answers remain separate from their exact target-bound artifact authorization.

### TARGET-PIPE-011 — Checked optimization boundary with an unoptimized outcome

The optimization boundary consumes target-signed, callable-materialized, effect-audited, usage-audited semantics, including when search is disabled. Its conceptual result is:

```text
OriginalRetained(exact validated input, disposition report)
Transformed(candidate, valid current reports, preservation evidence)
```

OriginalRetained proves the exact already-valid input and its target/policy bindings were retained. It does not claim a rewrite occurred or fabricate transformation evidence. Reasons distinguish deliberately disabled search, no accepted improvement, and operationally interrupted search with a valid retained input. An implementation may only fall back when that input remains safely available; a consuming API is not required to reconstruct a lost predecessor.

Transformed requires both valid candidate callable/effect/failure/resource/usage reports and independently checked source-to-candidate semantic/operational correspondence. Fresh audits alone do not prove preservation.

The diagram's CertifiedOptimizedMonoCatModule denotes a sealed checked optimization disposition, not proof that code changed. A later API may choose a clearer name without adding an unchecked bypass. OriginalRetained follows exactly the same representation, ownership, LIR, cleanup and backend gates.

No heuristic search, pre-audit normalization, or cost-based transformation is necessary for an intentional O0 execution path. Every applied transformation still requires its complete certification. Current production remains stopped before UsageLinearity; this proposed O0 route does not reopen it.

### TARGET-PIPE-012 — Representation classification

The classifier consumes concrete, certified, target-signed, usage-audited semantics and produces immutable:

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

### TARGET-PIPE-013 — Ownership elaboration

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

### TARGET-PIPE-014 — SSA lowering

SSA lowering interprets MonoCat wiring in a function/control-flow context. It may use a private move-based feedback transaction for provisional storage promotion, but MUST NOT mutate the published classified input.

The lowering builder enforces atomic construction of instructions, values, blocks, and terminators. Finite constructor-family dispatch may lower to a switch, balanced tree, or linear chain according to target policy while preserving the constructor-family representation map.

### TARGET-PIPE-015 — LIR validation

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

### TARGET-PIPE-016 — Ownership and usage-obligation validation

Validation covers:

- call/return parameter and result ownership;
- consumed/borrowed alias conflicts;
- exact-once transfer;
- relevant/linear authorized use;
- borrow-root dominance;
- static/immortal values;
- phi/join compatibility;
- cleanup on every normal and recoverable-failure edge;
- dictionary, closure, vector, coproduct, and recursive descriptor behavior;
- explicit separation of recoverable exits, proven unreachable edges, and process-fatal terminals.

### TARGET-PIPE-017 — Backend legalization

Storage legalization and backend preflight produce the only backend-authorized artifact. `BackendLegalLirModule` retains the logical ownership report, semantic usage-obligation report, exact cleanup plan, fatal-terminal classification, and runtime ABI identity.

### TARGET-PIPE-018 — Transactional phase reports

Every phase separates deterministic semantic report content from execution-specific receipts. Its semantic report records, where established:

- predecessor and successor identity;
- semantic configuration identity;
- semantic diagnostics;
- validation results;
- semantic fallback or rejection reason;
- relevant certificate or plan fingerprints.

For the same complete semantic inputs and declared analysis guarantee, canonical semantic content follows TARGET-DIAG-003 and TARGET-CHECK-006. Operational interruption, elapsed time, and measured run costs belong to execution provenance; they do not redefine a canonical semantic answer or turn an unfinished analysis into a semantic rejection. Receipts bind the exact source/configuration/run and any semantic report actually established. No additional artifact type is required solely to make this separation.

A handled interruption may lack a completed semantic answer; its receipt MUST record that distinction and available performed work. Fatal process/OS termination, hard OOM or machine loss may prevent any final receipt. A missing required receipt blocks completion/acceptance claims about that attempt, not the validity of previously published immutable authority; it cannot be fabricated afterward as a successful or semantically rejected execution. Deterministic compiler admission limits and semantically observable runtime quotas retain their distinct contracts under TARGET-COST-001 and TARGET-EFFECT-003.

Failure publishes no successor and mutates no shared or previously published authority.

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
- record selected model and operation identities in semantic specialization where they determine meaning;
- record selected evidence, accepted assumptions, and admission policy in compilation authorization, retaining their exact relationship to the specialization;
- fail closed on ambiguity or insufficient evidence;
- erase static evidence before physical planning;
- materialize dynamic dictionaries only on explicit request.

Global/imported authority is separately gated from program-local static algebra. Runtime dictionary materialization additionally requires the Dynamic Model Capability; a local dynamic implementation is not compelled to use global lookup. Neither static model existence nor global snapshot availability implicitly enables dictionaries.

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

For admitted partial theories, the shared logical profile, empty-carrier assumptions and exact-domain evidence are explicit. Checked theory maps preserve sorted formation, strictness, domains and source laws; their reduct/transport claims require the specified soundness argument. General guarded term/formula maps remain a separately admitted successor capability, not something existing parent-inclusion records are assumed to implement.

### TARGET-MG-007 — Shared semantic identity core precedes global resolution

Reuse the integrated MG1–MG4 canonical declaration/content identity and encoding substrate where its accepted schemas provide the needed semantic authority. A shared identity substrate does not make every compiler record a MasterGraph entity.

Program-local value-space, constructor, specialization, and recursive-group requirements need exact versioned support; completion of MG4 alone MUST NOT be cited as proof that every later generic/recursive compiler identity facility is implemented. Missing facilities require bounded schema-compatible development or explicit rejection, not ad hoc arena/string identities.

The compiler-local immutable overlay may use the shared core before global snapshot resolution is enabled. It does not query or mutate global MasterGraph merely to compile local declarations. Later integration adds global resolution, support overlays, evidence policy, and imported knowledge under the existing boundaries.

The Sorts candidate requires per-component RETAIN/ADAPT/REPLACE/DEFER decisions against actual source and schemas before replacement. Preserve old identity domains/decoders and version any new domain/proposition/map representation. Existing kernel reuse is an evaluated option, not a mandate to preserve a representation that fails the selected semantic gates.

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

The canonical tool boundary is an **offline semantic importer**, provisionally located at `tools/lean_semantic_import/`. Ordinary `loomc` MUST NOT depend on a live Lean environment, Mathlib checkout, Lean process, or Lean-local identifier space. The compiler consumes immutable validated MasterGraph authority through the compiler bridge; normalized Lean bundles remain importer/provenance artifacts rather than ordinary compilation input.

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

Logical-profile, empty-carrier and definedness assumptions must survive extraction or receive an explicit validated bridge/rejection. A source theorem using stronger inhabitation or different partiality rules is not reusable merely because its printed proposition matches. General proposition retention does not mean every retained form is accepted by the initial Horn checker.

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
- exporter/importer protocol version;
- normalization contract;
- extraction-policy version;
- transaction-validator version;
- environment fingerprint;
- source content hashes;
- accepted evidence policy.

Executable instantiation of an imported universe-polymorphic declaration supplies **exactly one closed universe substitution for every declared universe parameter in canonical binder order**. No binder may be omitted because it appears runtime-irrelevant, and no substitution may be inferred from physical representation.

Runtime erasure of universe metadata MUST NOT be implemented by collapsing imported universe expressions to a synthetic `Level_0`; `Zero`, exact substitutions, `Max`, and `IMax` retain their versioned semantic meaning until the ordinary static-erasure boundary.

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

The first materialized binary coproduct profile contains a stored discriminant, aligned left region, aligned right region, and tail padding. Only the active alternative is initialized. Drop glue validates the discriminant and visits only active owned managed fields.

Inactive variant storage and padding are **nonsemantic bytes**. Semantic equality, hashing, serialization, ordinary source operations, and unrestricted FFI MUST NOT observe them. Internal opaque representations MAY leave such bytes uninitialized.

Any explicit raw-byte, serialization, hashing, JIT host-result, or FFI boundary that makes representation bytes observable MUST either omit nonsemantic bytes or initialize every transmitted nonsemantic byte under a versioned canonicalization/marshalling contract. Host extraction SHOULD be typed and field-wise. When a canonical result-area image is required, it is initialized before field publication; code MUST NOT read a wide uninitialized envelope and mask it afterward. Tests MUST NOT use raw-buffer equality as semantic equality.

Canonicalizing bytes does not make inactive fields semantically readable.

A corrupted discriminant in an already published internal value is a process-fatal invariant violation, not an ordinary semantic alternative or recoverable user status. External untrusted tags must be validated before publication and may fail recoverably at that boundary.

Later niche, sentinel, or external-selector representations require their own exact discriminant and active-payload contracts.

### TARGET-REP-004 — Callables

A native callable is represented by a code reference and environment reference under an exact entry ABI. The representation identity carries the semantic callable signature. Two callables with equal pointer layout may not be interchanged without signature compatibility.

### TARGET-REP-005 — Runtime dictionaries

A runtime dictionary has distinct:

- semantic dictionary interface;
- physical schema;
- site storage plan;
- descriptor/drop profile.

Method fields are complete callables. Proofs are absent. Projection initially borrows the method environment; escape requires explicit promotion.

This requirement activates for every admitted runtime-selected model dictionary under the Dynamic Model Capability, including local dictionaries. The owning contract must establish semantic interface and admission, complete callable methods, construction/publication, borrowing and permitted promotion/escape, failure cleanup and destruction. The capability is not required by Public Language or Foundation merely because either supports static models or ordinary callables. The initial promotion-only escape restriction above remains until a separately approved lifetime profile permits an exact borrowed-result relationship.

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

A borrowed field MAY use an **addressable noescape interior-borrow fast path** when its representation provides stable addressable storage, correct alignment, an ultimate borrow root dominating the call, and a callable/FFI protocol proving that the callee cannot retain or promote the interior pointer independently. The logical argument may then be the target pointer to `base + component_offset`; the target ABI still decides register versus stack placement. This fast path is not the semantic representation of `Borrow<T>`, is not available for nonaddressable/register-only or multi-component fields, and MUST NOT be used across an FFI boundary lacking an explicit noescape/lifetime contract.

### TARGET-REP-008 — Source usage to physical ownership

Semantic `Duplicable`, `Discardable`, consume, borrow, promotion, relevant-use, and linear-consumption obligations are translated into representation-specific copy, retain, move, release, cleanup, and validation actions only after representation is fixed.

### TARGET-REP-009 — Finite coproduct physical dispatch

A closed binary semantic coproduct tree MAY be realized as one flattened physical constructor family when `TARGET-AVS-009` supplies an exact constructor-path/discriminant map.

The physical planner selects among switch/jump-table, balanced decision tree, linear compare chain, select, or another target-supported dispatch form according to discriminant kind, density, target capability, and explicit cost policy. It MUST preserve:

- exact constructor identity;
- one scrutinee evaluation;
- one selected arm;
- active payload identity;
- effect and status order;
- branch-local refinements;
- ownership and cleanup behavior.

No program may observe or rely on a chosen stored tag or dispatch topology.

### TARGET-REP-010 — Stack-safe recursive destruction

Compiler-generated destruction MUST NOT consume native call-stack depth proportional to the dynamic depth of an ordinary valid recursive value.

The first recursive representation profile supports single-recursive-tail AVSs such as `List<A>` and synthesizes an iterative LIR destruction loop. Destruction stops when a shared reference remains live, releases active nonrecursive fields exactly once, frees each exclusively owned node exactly once, and never reads inactive or uninitialized storage.

For an exclusively destructible single-recursive-tail node, the loop uses **tail ownership rotation**: the recursive-tail ownership obligation is transferred into the loop-carried state before nonrecursive fields and raw node storage are destroyed. This transfer MUST NOT introduce a compensating retain/release pair, and the current node's drop path MUST NOT subsequently release or traverse the transferred tail. A physical write that nulls/severs the published tail field MAY be used by a debug/sanitizer implementation but is not required for semantic correctness and MUST NOT be the ownership proof.

Branching recursive AVSs are a later profile. They may be enabled only after a separately reviewed no-fail destruction strategy exists, such as certified pointer reversal, pre-reserved scratch storage, a stated emergency allocation contract, or a bounded-depth profile. A worklist that may allocate during destruction is not conforming until its failure semantics are explicit.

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

### TARGET-LIR-003 — Reference interpreter and observation limits

A safe dense/symbolic-memory LIR interpreter is a conformance oracle for every operation reachable through the enabled canonical pipeline. It consumes validated LIR and uses exact primitive, status, representation, and ownership semantics. It rejects malformed control/value state and produces deterministic observations under the applicable policy.

Distinguish observer fuel/time limits from language-defined runtime quotas:

```text
ExecutionObservation =
    Completed(language_outcome, trace)
  | ObservationStopped(reason, validated_observed_prefix)
```

This conceptual wrapper belongs to test/host infrastructure, not a Loom Result carrier or LoomStatus. An interpreter step/recursion/time ceiling imposed only to bound testing returns ObservationStopped; it neither fabricates a language failure nor proves divergence. A stopped finite trace supports only its checked prefix claims. Test tools must label any unvalidated diagnostic prefix accordingly.

An enabled semantic runtime quota has a distinct identity, event/consumption model, failure/cleanup semantics, and audited transformation correspondence across interpreter/JIT/AOT. Raw implementation instruction counts cannot silently define that quota.

Test-only kernels outside canonical LIR retain separate oracles. Discriminants and pointers are modeled by typed logical representation operations; unsafe host integer-to-pointer inspection is not required to interpret valid input. New discriminant profiles need symbolic semantics before becoming canonical-pipeline executable.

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

AOT accepts only validated `BackendLegalLirModule` authority of the exact schema/version supported by that backend. Reviewed historical algorithms, tests, or fixtures may be reused; historical entry points, assumptions, and proof bypasses are not restored. This is an authority migration, not a mandatory clean-room rewrite.

JIT and AOT SHOULD share validated target-aware lowering and runtime contracts where this reduces duplication, preserving the exact differences required by each execution mode. Shared symbol/data/relocation and cleanup requirements do not require identical emitted bytes, a universal byte bundle, or another native representation. Any such representation requires its own bounded justification and derived contract.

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

Comparison uses completed language outcomes or checked compatible observation prefixes under the same enabled semantics. If one tier stops for observer fuel while another completes, the test is inconclusive about complete outcome equivalence, not automatically a backend disagreement. A different already-observed semantic prefix may still demonstrate a defect. Finite matching prefixes do not prove divergence or full equivalence.

For a Foundation Executable Preview, completed conformance cases for the declared subset MUST demonstrate agreement between the validated canonical LIR interpreter and JIT on expected language outcomes and applicable statuses and normalized ownership/cleanup observations. The source and mandatory-pipeline gates still apply. A separate Cat evaluator comparison is required where the profile supplies that evaluator; its absence cannot justify skipping the interpreter/JIT minimum. AOT comparison is conditional on enabling AOT.

These finite tests are evidence for the declared cases and profile, not a mathematical proof of universal compiler equivalence. Observer-stopped runs cannot satisfy a required completed-case gate, though a validated mismatching prefix can already demonstrate a defect.

### TARGET-LIR-007 — Semantic usage-obligation preservation

Every relevant or linear semantic obligation reaching LIR is represented by validation metadata tied to its concrete represented values and authorized consumer set. Validators prove on every reachable normal/recoverable exit and preserve every finite-transition/recurrence invariant:

- relevant obligations have at least one authorized semantic use;
- linear obligations have exactly one authorized consumption;
- affine obligations have at most one consumption and may be explicitly discarded;
- recoverable return, status, and loop-exit paths perform required discharge and cleanup;
- ordinary semantic discard requires Discardable; physical reclamation alone establishes no discharge;
- protocol completion/close/cancellation may discharge an obligation only under its exact authorized consumer and outcome contract, even if implemented within cleanup;
- every rewrite preserves each required authorized discharge; without a checked replacement or elimination justification, DCE retains the sole instruction or control-flow event performing it.

Checked replacement or elimination preserves the semantic obligation and its justified source-to-candidate relationship, not necessarily an original instruction or local identifier. Elimination cannot manufacture discharge or discard a still-required obligation; it must prove why the original event is no longer required under the applicable semantic contract.

A structurally CFG-reachable but semantically infeasible terminal requires a sealed `UnreachabilityWitness` produced only by an authorized exhaustiveness, decision, semantic contradiction, or CFG checker. A process-fatal terminal carries a sealed invariant authority produced only by the registered compiler/runtime fatal-boundary machinery. Callers and ordinary optimization metadata cannot construct either capability.

An optimizer or DCE pass MUST NOT introduce `Unreachable` or a fatal terminal without independently replaying the corresponding sealed witness. A reachable ordinary path holding live relevant or linear obligations MUST NOT end in bare `Unreachable`.

A proven semantically infeasible edge has no dynamic discharge obligation. A process-fatal terminal does not semantically consume live obligations; it exits the recoverable continuation contract and therefore carries no recoverable cleanup promise.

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

### TARGET-RT-003 — Recoverable status ABI

Recoverable failures use a versioned `LoomStatus` ABI. At minimum, the status space distinguishes:

- success;
- checked integer division by zero;
- checked integer overflow;
- invalid bounds/index;
- invalid UTF-8 or conversion failure where applicable;
- allocation failure;
- an explicitly enabled, audited semantic runtime-quota failure; test/interpreter fuel exhaustion is excluded;
- I/O failure;
- validated external-input or FFI decoding failure.

The host result area remains untouched unless publication of the result succeeds. Corruption of an already published internal representation is excluded from this recoverable status space.

### TARGET-RT-004 — Cleanup

Every **recoverable** failure edge executes exact cleanup once. Cleanup order is deterministic and derived from semantic acquisition plus physical representation. Process-fatal invariant terminals have no recoverable cleanup promise and are governed by `TARGET-RT-008`. No host exception, Rust panic, or hardware arithmetic trap crosses the C ABI as an uncaught exception.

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

### TARGET-RT-008 — Fatal representation invariant boundary

The following are process-fatal compiler/runtime invariant violations after publication:

- corrupted internal coproduct discriminant;
- impossible or mismatched descriptor identity;
- backend authority or sealed-artifact violation;
- impossible ownership metadata reached in emitted code.

They do not return an ordinary `LoomStatus`, do not promise recoverable cleanup, and must be represented by an explicit witnessed exceptional terminal contract carrying the invariant identity and origin authority. The compiler should prevent them through validation; reaching one indicates corruption or a compiler defect. Ordinary `Unreachable` is not interchangeable with this fatal terminal.

### TARGET-RT-009 — Preview-only console surface

Before managed `String` is implemented, the public-preview runtime MAY expose only:

```text
print_int
print_bool
print_static_utf8_literal
```

This is an explicitly versioned preview surface, not the final String or general FFI contract. It accepts no arbitrary borrowed C string and creates no claim that managed UTF-8 String is complete.

------

### TARGET-RT-010 — Baseline runtime ABI authority

Before any target-signed artifact, managed callable/vector/AVS vertical, or JIT host-result publication is conforming, the Core Compiler Profile freezes a versioned `RuntimeAbiIdentity` covering at least:

- native entry and return convention;
- runtime-context, hidden-environment, flattened argument, result-area, and `LoomStatus` conventions;
- success-only result publication and host result ownership;
- allocation, raw free, retain, release, and reference-count semantics;
- descriptor lookup and drop entry points;
- recoverable status encoding;
- witnessed process-fatal terminal entry;
- artifact lifetime and host cleanup;
- an explicit `ThreadingProfile` and callback/reentrancy policy.

The baseline MUST select and name one exact threading profile, such as thread-confined/non-atomic RC or atomically shared RC. Cross-thread sharing is rejected unless the selected profile and every affected representation/runtime operation explicitly support it. The runtime ABI identity participates in target signing and the final artifact fingerprint.

Later String, file/environment I/O, external encodings, and expanded FFI surfaces extend this baseline through versioned additive or breaking revisions; they do not retroactively define the ABI used by Waves 1–2.

## 20. Compiler optimization excluding MAE/SRE

### TARGET-OPT-001 — Scope and pre-audit authority

The main optimizer boundary follows semantic signatures, callable materialization, EffectAudit, UsageLinearity, and target signing. Disabled search retains the validated input under TARGET-PIPE-011.

A pre-audit normalizer is optional; no transformation is a conforming initial choice. If enabled, it admits only closed intrinsic structural rules checkable from its actual predecessor. Its operational skeleton records available structural action roles, scope/order, primitive declarations, and opaque unresolved behavior. It does not contain or assume completed future UsageLinearity obligations, candidate meets, or EffectAudit conclusions.

The skeleton covers the structural positions at which invocation, binding/capture, failure, resource acquisition, publication, usage transfer/discharge, branches, and divergence may arise under the available authority. Unresolved behavior remains explicitly opaque, not empty. A rule needing missing capability, effect, reachability, model, or target facts is deferred to post-audit optimization.

Identical skeletons are necessary but not alone a proof that a rewrite instance is valid. Independently validate both the intrinsic rule instance and complete canonical skeleton correspondence/content. Equal fingerprints are only an index hint; same digest with unequal canonical content fails closed.

The normalizer MUST NOT drop, duplicate, evaluate, or reorder executable subterms; change branch reachability; cross failure/publication/cleanup boundaries; alter observable resource lifetime; or manufacture/discharge an obligation. Projection/fanout elimination, branch elimination, constant folding, and rules requiring purity/discardability/totality belong after the relevant audits.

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

For partial terms, rewriting preserves the required definedness as well as any equation under the exact assumptions. Guarded theory translation keeps conclusion guards in conclusions; a stronger premise cannot silently replace the source obligation. A logical proof or map alone does not authorize changed executable effects, failure order or linear usage.

### TARGET-OPT-004 — Bounded transactional candidates

Optimization uses explicit deterministic limits for logical problem size and the versioned logical/work cost categories promised by its profile. Candidate construction is isolated and publishes no partial authority.

Wall-clock timeout, cancellation, or host memory exhaustion are operational execution outcomes, not deterministic semantic budgets. If an optional optimizer falls back to its original valid input, the receipt records the interruption/fallback and makes no claim of deterministic optimized bytes for that interrupted run.

Completed exact-policy runs agree on the specified result; alternate valid witnesses or expressly permitted approximations obey their separately declared reproducibility contract. A rejected, interrupted, invalid, or non-improving candidate does not mutate the original program.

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

Branch selection may introduce target-independent facts valid only within a target-independent structural region such as `CaseRegion(parent, arm)` or `DecisionRegion(parent, outcome)`:

- structural constructor refinements produced intrinsically by coproduct elimination;
- proposition facts produced by an executable decision procedure only when accepted correctness evidence connects each Boolean outcome to the proposition or its negation;
- value equalities, inequalities, and other side conditions with explicit evidence identity.

A `ScopedRefinementContext` records the structural region identity, originating decision, immutable semantic value identities, structural facts, proposition facts, evidence identities, and the effect invalidation set. SSA lowering later maps those values to exact SSA identities and proves that corresponding CFG blocks are dominated by the originating decision; raw `BlockId` values never enter target-independent refinement authority.

Facts about a value remain valid only while every mutation, I/O alias, dynamic call, or other effect that may change or invalidate the fact is excluded by the audited effect/resource contract. A refinement affected by such an event MUST be killed or re-established explicitly.

These facts:

- never become global MasterGraph declarations;
- never become runtime proof values;
- cannot escape their control-flow scope;
- may authorize only rewrites whose evaluation, effect, failure, resource, and ownership side conditions remain valid.

A Boolean-returning function without a decision-procedure correctness contract creates no proposition evidence.

Scoped assumptions MUST NOT be inserted into an equality-saturation structure in a way that makes them visible outside their structural region. An implementation may use independent region-local e-graphs, region-keyed e-classes, scoped congruence closure, or side-condition checking, but an equality/refinement derived in one `CaseRegion` or `DecisionRegion` MUST NOT union into a parent or sibling region. Transformation certificates bind the exact region identity, immutable value identities, and refinement-context fingerprint used by each assumption-dependent rewrite.

### TARGET-OPT-009 — Audit preservation and transformation correspondence

Each candidate declares the callable, effect, failure, resource, usage, scope, and refinement authority it may change. Independent checking must establish both valid candidate reports and the transformation relation required by TARGET-PIPE-011.

That relation may be many-to-many over finite static event schemas with explicit dynamic occurrence selectors. It preserves the required observable causal prefixes before failure, branch and iteration scope, nontermination distinctions, and authorized obligation discharge. A bare ID map or equal final successful value is insufficient.

Split, fused, eliminated, infeasible, or newly introduced events have explicit checked dispositions. Failure may not move across an earlier observable effect unless the semantic policy explicitly admits that relation. Producer-declared correspondence is evidence to check, not truth.

Untouched reports are reusable only under a validated dependency boundary. Source re-audit, operational correspondence, and exact source binding remain different obligations.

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

### TARGET-DIAG-003 — Qualified determinism

For the same complete statement/schema/profile, completed exact analyses produce the same canonical answer. Serialization is canonical within its named finite schema, not across arbitrary extensionally equivalent programs.

Linked order, semantic/specialization identities, deterministic diagnostic ordering, and canonical LIR obey their applicable exact-input contract. Evidence bytes are deterministic only when the enabled certificate profile requires one witness-selection policy. Alternative accepted witnesses may establish the same statement/result with distinct evidence identities.

A profile permitting sound conservative approximations may admit different valid answers; each is precision-labeled and canonically identified, never presented as the unique exact answer. Admission limits, operational interruption, and nondeterministic timing remain distinguishable. Timestamps and observed run costs are provenance, not semantic identity.

### TARGET-DIAG-004 — Publication claims

Every public status claim and test count names an exact commit, repository-state provenance, complete relevant execution-input identity under TARGET-AUTH-002, toolchain, target/features/configuration, selected/required tests and evidence manifest. The claim binds the exact specification/profile/gate version and evidence applicability; a clean HEAD or aggregate pass count alone is insufficient. “Implemented” cannot mean “historically existed” or “represented in lower-level IR only.”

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

For each enabled Sorts/checker capability, include independent semantic fixtures for carrier collapse, empty carriers, total/partial nullary operations, Unit, undefined self-equality, context substitution/exchange, guard polarity/composition, cyclic domain policy and circular certification. Wrong-model evidence, shared/malformed dependency DAGs and interruption-not-refutation cases remain mandatory where applicable. A tiny reference checker does not replace the claimed source-to-execution vertical. Public Language requires TARGET-CONF-003's real partial-domain vertical and bounded inclusion/reduct fixture, not only total Monoid examples.

### TARGET-CONF-003 — Required vertical programs

The target suite includes the following profile-scoped verticals; this is not an unconditional demand to enable every profile:

1. **Generic Option AVS** — declare `Option<A>`, construct both alternatives, nested constructor match, borrowing and consuming elimination, and explicitly named `Option.map`.
2. **Generic Result AVS** — success/error branches, `map`, and explicit failure bridge.
3. **Finite constructor family** — at least sixteen variants proving exact semantic injection paths, exhaustive matching, dense/sparse physical dispatch selection, and identical branch-local behavior.
4. **Direct structured Vector** — construct and fold `Vector<Pair<Int,Bool>>`, proving generic direct layout and ordered substitution.
5. **Managed-element Vector** — construct and traverse `Vector<Callable<Int,Int>>` or `Vector<Pair<Int,Callable<Int,Int>>>`, proving managed element ownership, borrow, promotion, map/fold, and cleanup.
6. **Closures** — captured, nested, curried, dynamically invoked, and recursive closure cases.
7. **Tail loop with managed values** — execute a long-running tail recurrence whose semantic backedges and derived physical backedges transfer, release, borrow, and fail correctly.
8. **Static algebraic model (Public Language required)** — resolve a Monoid model, specialize its operations, erase evidence, and execute without a dictionary.
9. **Dynamic algebraic model (Dynamic Model Capability required when claimed)** — explicitly request a dictionary, project a method, invoke it borrowed, promote it, and destroy the dictionary safely.
10. **Recursive List AVS** — define `List<A>`, map/fold it, validate guarded greatest-fixed-point capability derivation, share only authorized tails, consume-match a unique spine, and drop one million elements without native stack growth.
11. **Branch-scoped evidence** — use a certified decision procedure to establish a structural-region proposition, authorize a local rewrite, and prove the fact cannot escape its region.
12. **Modules** — deterministic multi-module import/linking with duplicate local IDs and provenance preservation.
13. **Runtime failure** — checked arithmetic, allocation failure, bounds failure, fatal invariant separation, and cleanup/status agreement.
14. **Lean pilot** — normalize and import controlled Semigroup/Monoid fixtures into MasterGraph, then resolve one model in a compilation session.
15. **Partial-domain local model (Public Language required)** — declare a partial operation with a nontrivial exact domain involving two sorts or an interpreted relation/operation; accept, specialize, erase evidence and execute a statically established call through the mandatory pipeline; reject false-domain and not-established-domain calls distinctly, including wrong-model/stale-argument evidence controls. No implicit runtime domain check may rescue missing static proof.

The static-model vertical includes the required bounded Semigroup-to-Monoid inclusion, preserved inherited law/domain authority and child-model-to-parent reduct. The partial-domain vertical is mandatory for the source partial-operation claim, not before isolated design validation or for an unadvertised Foundation subset. The static-model vertical must use exact program-local authority and supported law/evidence checking without requiring global/imported lookup. The dynamic-model vertical additionally covers unsupported requests when disabled, admission, method lifetime/escape, failure cleanup and full destruction. Public Language without the dynamic capability requires the static vertical, not the dynamic one. Foundation remains its separately owner-pinned subset; ordinary closure/indirect-call tests are not deferred with dictionaries.

### TARGET-CONF-004 — Public executable and language preview gates

Release claims MUST remain distinct:

- **Foundation Executable Preview**: the first runnable public demonstration target, using a deliberately narrower owner-declared source subset through every real mandatory semantic/physical/backend gate. O0 is permitted. It requires capacity and failure/cleanup evidence and explicit missing-feature documentation; it is not the Public Language Profile and cannot use a cfg(test) bypass.
- **Public Language Profile / full language preview**: the complete generic/AVS/Vector/stdlib requirements and source verticals listed below. O0 is permitted.
- **Certified Optimizer Demonstration**: at least one actually transformed source vertical with independently validated correspondence and valid candidate audits. OriginalRetained alone cannot support this claim.

The first runnable release need not claim the latter two. An optimizer demonstration strengthens that release but does not block it; neither this ordering nor O0 weakens any mandatory audit or the eventual full-language target.

Before selecting eventual release tests, the owner MUST approve a versioned foundation contract pinning the exact admitted source subset, primitive/usage/callable support, expected outcomes, complete required gates, and absolute/cold capacity thresholds. Its source-level suite SHOULD cover the following rather than forcing all evidence into one elaborate example:

| Demonstration | Required evidence for the selected capability |
|---|---|
| Ordinary successful computation | Real parsing, binding, calls, signatures, semantic audits, lowering, and execution |
| Managed captured-callable case | Actual lifetime, usage, ownership, and cleanup |
| Recoverable-failure path | Checked failure and cleanup agreement |
| Supported usage rejection | Semantic misuse is rejected by the real audit, not merely an unavailable marker |
| Modest scaling fixture | The advertised subset supports more than one hand-picked example |

Only constructs in the declared foundation subset may be required. The owner pins the exact minimum and any justified departure from the recommended suite before results are selected; missing evidence blocks the corresponding claim. Generics, general dictionaries, recursive AVSs, and AOT are not foundation prerequisites unless advertised. The absence of a frozen foundation contract/evidence blocks its release claim, not adoption of this target document.

The full Public Language Profile preview requires all of:

- honest versioned surface/module syntax;
- primitive semantic reconciliation with distinct checked/wrapping/saturating identities;
- real semantic signature derivation, CallableMaterialization, EffectAudit, and UsageLinearityAudit passes;
- a target-bound checked optimization boundary, with exact OriginalRetained permitted and full certification for any applied transformation;
- shared canonical identity for program-local value spaces and AVSs;
- rank-1 generic value-space plumbing;
- program-local first-order theory/model declarations, supported evidence checking, deterministic static model selection, specialization and static evidence erasure;
- named `Option` and `Result` AVS declarations;
- exhaustive constructor patterns lowered to categorical `Case`;
- source-visible consume/borrow/promote behavior;
- the canonical borrowed left Vector fold alongside current construction/map;
- direct and managed-element Vector conformance crucibles;
- a small Pure-Loom stdlib;
- one source-to-native demo using modules, closures, case, Vector map/fold, cleanup, status, and preview-only console output;
- accurate status documentation tied to exact commits and manifests;
- the declared representative cold-baseline capacity suite passing its preregistered thresholds.

Runtime-selected model dictionaries, fixed-constructor parameters, `Functor1`/`Foldable1`, recursive `List`, String, Rational, global Lean import beyond controlled fixtures, AOT, continued-fraction Real, branching recursive AVSs, backend body sharing, nursery construction, MAE, SRE, and LoomLab are not required for that full-language preview.


This claim separation does not rename lower-level IR support into source support, postpone UsageLinearity until after execution, or weaken the full generic/AVS/Vector language goal. Owner approval and the relevant conformance evidence are required before announcing any of these claims.

The Foundation contract MUST include the completed validated-LIR-interpreter/JIT differential minimum in TARGET-LIR-006. It pins the selected cases, input closure, expected outcomes and applicable status/ownership/cleanup observations before selecting results. Documented departures from the recommended demonstration mix cannot waive this minimum, mandatory semantic audits or the chosen completed-case capacity gate.

A Dynamic Model Capability claim requires its complete admitted source, dictionary and lifecycle vertical even when added to a narrower otherwise conforming release. Global MasterGraph/imported authority requires its own evidence only when used. This intentional scope separation does not narrow ordinary first-class callables, captured closures, indirect calls or traversal callbacks, and does not impose the full local static-algebra surface on Foundation.

## 23. Strategically sequenced implementation program

This section defines dependency order. The separate roadmap document supplies task packages, entry/exit gates, and Codex review points.

### Milestone 0 — Integration authority, identity core, primitive semantics, and baseline

- select one main integration worktree based on the strongest executable compiler line;
- import or port the current Semantic Charter/Kernel and MG1–MG4 crate/tests into the same workspace while keeping the crate uncoupled from compilation;
- extract/reuse the canonical semantic identity substrate for later program-local declarations;
- reconcile checked, wrapping, and saturating primitive identities across evaluator, optimizer, interpreter, JIT, and diagnostics;
- make one `CompilationSession` path canonical;
- freeze the baseline runtime ABI identity, threading/reentrancy profile, status/result-area convention, memory/RC/drop entry points, fatal boundary, and host result ownership;
- complete canonical-pipeline LIR interpreter coverage;
- freeze this target specification, requirement profile map, and current conformance matrix;
- correct stale public status claims;
- preserve recovery worktrees read-only.

### Milestone 1 — Semantic audits, target binding, and optimizer migration

- implement semantic signature derivation as a sealed artifact;
- implement real callable topology materialization while initially retaining correct existing helper generation;
- implement separate semantic-effect, failure/totality, and resource-observation auditing;
- implement real usage/linearity auditing and `LoopBackedgeUsagePlan`;
- carry relevant/linear obligations into LIR validation;
- target-sign the audited artifact;
- move the main certified optimizer after the audits and target signing;
- require valid candidate reports, established by applicable checked preservation or affected re-audits, together with independently checked source-to-candidate correspondence for every applied transformation; exact OriginalRetained is the separate no-transformation case;
- derive physical `LoopBackedgeOwnershipPlan`s only after representation classification;
- ensure every closure, dictionary, vector, recursion, and failure path admitted by this milestone's declared production profile passes the new chain; historical or test-only support alone does not enlarge that profile;
- permit the owner-pinned Foundation Executable Preview once its complete source suite and mandatory gates pass, without treating it as completion of the Public Language Profile.

### Milestone 2 — Shared identity, local static algebra, rank-1 generics, Vector fold, and finite AVSs

- use the MG-derived canonical identity substrate for program-local value spaces, constructors, and specialization keys;
- implement the selected program-local static-algebra fragment: nondependent Sort and bounded operation/relation/law formation, admitted exact domains, complete local model interpretation and independent law/domain certification, BoundedTheoryInclusionV1 and reducts, deterministic capability-specific static selection, and checked evidence erasure;
- replace stringly generic placeholders with typed rank-1 value-space parameters;
- implement exact substitution and semantic specialization/authorization/artifact keys;
- expose supported `Vector<A>` operations at source level;
- implement `fold_left_borrowed` with exact accumulator effects and usage;
- complete direct and managed-element Vector source-to-JIT verticals;
- implement named product/coproduct AVS declarations, constructors, exhaustive borrowing/consuming patterns, and categorical `Case` lowering;
- implement stored-tag constructor-family mapping and target-selected dispatch;
- implement `Option`, `Result`, `Either`, `Pair`, and `Triple` source libraries;
- complete the full Public Language Profile preview demo, distinct from the earlier Foundation Executable Preview.

### Milestone 3 — Linear-tail recursive AVSs and core recursive stdlib

- implement recursive declaration-group identity;
- implement guarded greatest-fixed-point capability derivation whose interface/rejection policy was frozen in Wave 1;
- implement single-recursive-tail indirection and descriptor policy;
- synthesize stack-safe iterative list drop glue;
- implement `List<A>` and its recursive borrow/consume behavior;
- port recovered high-value stdlib contracts, implementations, tests, and examples selectively;
- defer arbitrary branching recursive AVSs until a no-fail destruction traversal is specified.

### Milestone 4 — Global MasterGraph compiler bridge and controlled Lean import

- integrate immutable MasterGraph snapshot and compiler-local semantic overlay;
- implement stable mapping from semantic keys to compilation-session identities;
- implement the global/imported model bridge; dictionary materialization additionally requires the separately gated Dynamic Model Capability;
- implement LI1–LI5 in order;
- use controlled Semigroup/Monoid imports in real compilation;
- preserve semantic-only unsupported declarations without executable approximation.

### Milestone 5 — String, Char, and Rational

- implement managed UTF-8 String and length-aware FFI;
- implement Char and explicit Unicode operations;
- implement canonical checked Rational;
- add Show/Parse models and I/O wrappers;
- retire preview-only console helpers where the full String surface supersedes them;
- keep floats excluded.

### Milestone 6 — AOT and portable native artifacts

- implement deterministic object emission from backend-legal LIR;
- link the versioned runtime;
- match JIT/interpreter semantics, status, ownership, and cleanup;
- publish AOT only after differential conformance.

### Milestone 7 — Extended semantics, numerics, recursive forms, and physical optimizations

- fixed-arity constructor parameters and `Functor1`/`Foldable1`;
- branching recursive AVSs after a no-fail traversal contract;
- continued-fraction Real with explicit approximation evidence;
- `BigInt` and arbitrary-precision Rational as separate library value spaces if desired;
- Map/Set and broader persistent collections;
- broader theory/model and Lean import only after controlled reality checks;
- optional backend-legal physical body sharing;
- optional ephemeral construction regions under exact resource contracts;
- full `Never` implementation if not completed earlier.

## 24. Required derived sub-specifications

After explicit adoption, this umbrella document governs its named profiles through bounded executable sub-specifications. This successor draft is not currently authoritative.

### Wave 0 — Reconciliation and shared substrate

1. `PRIMITIVE_SEMANTICS_AND_STATUS_SPEC.md`
2. `SEMANTIC_IDENTITY_SUBSTRATE_SPEC.md`
3. `LIR_REFERENCE_INTERPRETER_CONTRACT.md`
4. `RUNTIME_FFI_SPEC.md` — baseline runtime ABI slice, extended rather than replaced in Wave 5

### Wave 1 — Semantic audit and target-bound optimization chain

5. `CALLABLE_MATERIALIZATION_CONTRACT.md`
6. `EFFECT_AUDIT_CONTRACT.md`
7. `USAGE_LINEARITY_AUDIT_CONTRACT.md`
8. `CERTIFIED_OPTIMIZER_PHASE_CONTRACT.md`

### Wave 2 — Finite value spaces and the public vertical

9. `LOCAL_STATIC_ALGEBRA_AND_THEORY_INTERPRETATION_SPEC.md` — owns admitted source theory/model forms, sorted binding/formation, exact-domain elaboration, complete model cores, law/domain certification, checker/profile authority, bounded extension/inclusion/reducts, deterministic local selection, specialization/erasure and compile-fail/source-to-execution verticals.
10. `GENERIC_VALUE_SPACE_SUBSTITUTION_SPEC.md`
11. `VECTOR_FOLD_AND_SOURCE_OWNERSHIP_SPEC.md`
12. `ALGEBRAIC_VALUE_SPACE_AND_PATTERN_SPEC.md`
13. `PUBLIC_PREVIEW_RUNTIME_SURFACE_SPEC.md`

The focused `LOOM_SORTS_AND_PARTIAL_THEORIES_v0.1.1-review.1.md` is the finalized review candidate for W2-ID/W2-ALG. Its §17 design-validation result and per-component disposition precede semantic adoption and W2-ID implementation. It is the candidate semantic basis for the named W2 execution contract above, not a replacement for that contract. Exact Charter/Kernel/schema successors, the execution contract and migration evidence remain to be prepared/accepted through their proper boundaries. It is not a new global roadmap gate.

### Wave 3 — Recursive AVSs and core stdlib

14. `RECURSIVE_VALUE_REPRESENTATION_SPEC.md`
15. `PURE_LOOM_STDLIB_SPEC.md`

### Wave 4 — Semantic integration and conformance

16. `MASTERGRAPH_COMPILER_BRIDGE_SPEC.md`
17. `LEAN_IMPORT_IMPLEMENTATION_SPEC.md`
18. `LANGUAGE_COMPILER_CONFORMANCE_PLAN.md`

### Wave 5 — Core library and runtime surface

19. `STRING_UNICODE_FFI_SPEC.md`
20. `RATIONAL_NUMERIC_SPEC.md`

Wave 5 extends the already authoritative `RUNTIME_FFI_SPEC.md` baseline with String, external encodings, file/environment services, and the expanded FFI surface.

### Later profiles

21. `AOT_BACKEND_CONTRACT.md`
22. `FIXED_CONSTRUCTOR_PARAMETER_SPEC.md`
23. `BRANCHING_RECURSIVE_DESTRUCTION_SPEC.md`
24. `CONTINUED_FRACTION_REAL_SPEC.md`
25. `BACKEND_LEGAL_CODE_SHARING_SPEC.md`
26. `EPHEMERAL_CONSTRUCTION_REGION_SPEC.md`
27. `NEVER_VALUE_SPACE_AND_CFG_SPEC.md`

Each sub-spec MUST cite the target requirements it refines, state its exact input/output typestates, enumerate negative cases, distinguish semantic obligations from physical implementation, and MUST NOT introduce a conflicting semantic rule.

The adopted v0.4.0-draft.5 and older v0.3.2 digest/profile artifacts remain bound to their own versions only. Before adoption of a successor, generate a version-matched complete requirement digest manifest, profile/gate map, and added/changed/retained/removed inventory, then revalidate applicable conformance evidence. This draft's new mechanism profiles do not edit roadmap v0.2.2 or its wave sequence. Existing version-pinned verification must remain strict; do not widen an old 165-requirement check merely to accept a new file.

## 25. Explicit deferred decisions

The following remain deliberately open until their dependent verticals exist:

- final punctuation and surface spelling for theories, models, generic parameters, and usage operations;
- whether source ownership operations are always explicit or partly inferred under deterministic rules;
- alternative recursive representations beyond the initial managed indirection policy;
- general effect handlers;
- fixed-arity constructor parameters and any broader higher-constructor abstraction before the post-preview profile;
- branching recursive destruction without a no-fail traversal contract;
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

---

## 27. Statement-bound compiler acceptance and evidence

This section defines proposed acceptance boundaries. It does not introduce runtime proof values, replace MasterGraph evidence, or require a universal proof language. The distinctions apply to all new proof-bearing mechanisms; certificate formats remain analysis-specific.

### TARGET-CHECK-001 — Five distinct responsibilities

A proof-bearing compiler operation separates these responsibilities, without requiring five heavyweight allocations:

| Responsibility | Exact content/applicability |
|---|---|
| Statement/query | Subject, relation/query kind, semantic schema, authoritative input/dependency boundary, relevant interpretation/rule policies, requested precision |
| Result | Canonical finite-schema answer, bound to that statement; equal answer payloads alone are not interchangeable |
| Evidence | Particular witness, statement/result binding, checker contract, complete transitive assumptions/trust dependencies |
| Validation receipt | Checker implementation/source/version, accepted evidence and statement/result, trust policy and outcome |
| Execution receipt | Producer/checker run, effective input snapshot, admission policy, operational limits, measured costs, completion state and diagnostic provenance |

Payload storage may be shared across statements. Acceptance authority may not. Relevant rule-registry membership and negative availability answers belong to the statement/dependency boundary; implementation selection belongs to receipts unless it changes specified semantics or authorized assumptions.

An exact source snapshot may bind a deployment artifact while a reusable local statement binds only its complete relevant projection. A checked source-to-projection binding is required. A bare matching digest, statement label, or previous “accepted” flag establishes neither relationship.

### TARGET-CHECK-002 — Result identity, evidence identity, and trust

Canonical result identity is defined only under a named finite schema: exact declarations, ordered fields/members, equations, and versioned normalization. Loom does not require one normal form or identifier for arbitrary behaviorally equivalent programs.

Two valid witnesses for the same statement/result ordinarily retain different evidence identities without changing result identity. If a contract chooses canonical witness selection, it states that separately; witness minimality is never inferred from validity.

Assumption-free evidence and evidence under an external assumption are not automatically interchangeable for authorization. The same answer may be admitted under one policy and rejected under another. Validation binds all transitive assumptions and the applicable checker/rule authority.

All identity comparison retains fail-closed collision handling. Same-domain digest equality is an index hint; unequal canonical content under one digest rejects. Declaration, occurrence, specialization, content, operational behavior, and evidence identities remain distinct.

### TARGET-CHECK-003 — Complete input reconstruction and checker scope

A producer may propose a result and certificate but cannot select an incomplete rule/vertex/member universe to make its claim true. The checker reconstructs or verifies complete input authority from a sealed predecessor, or from a constrained query interface whose completeness is established separately.

Each checker specifies:

- accepted syntax/schema and complete relevant source boundary;
- claimed soundness, completeness/exactness, canonicality, and any minimality;
- trusted primitives/libraries, rule availability, assumption policy, and checker version;
- termination, malformed-input, resource, stack-safety, and cancellation behavior;
- all authority minted on success and no successor on failure.

Sharing a byte decoder is permitted only with explicit trust accounting; using the producer's proposed semantic answer as the checker's oracle is not independent validation. Independent known-answer fixtures, malformed inventories and mutation tests address common-mode bugs. Differential producer/checker tests apply when the operation actually has those independent roles.

A direct validator may consume a sealed predecessor as its complete authoritative input without a separate producer, proposed witness or certificate object. It still specifies exact inputs, trust, validated property, resources and success/failure authority; it must not invent an empty certificate merely to fit a framework. Where there is a producer, its own result cannot substitute for independent reconstruction.

A small checker is not automatically formally verified. Reports MUST distinguish executable validation, theorem-backed checker correctness, trusted rules, and tested assumptions. No claim of whole-compiler proof follows merely from adding certificates.

The Sorts design-validation package separates logic soundness, guarded translation/composition/reduct soundness, and later compiler-realization correspondence. Every claim binds its exact admitted fragment and trust boundary. A Horn proof is not whole-compiler correctness; a finite independent model oracle is not a complete theorem prover. Unsupported richer propositions and unsupported cyclic automatic-domain dependencies remain explicit outcomes, not refutations or silently inferred fixed points.

### TARGET-CHECK-004 — SCC certificates

If the Certified Analysis profile uses SCC certificates, the authoritative directed graph and edge kinds are fixed by the statement. For a proposed partition, forward/reverse trees, and component ranks, validation requires:

1. every authoritative vertex exactly once; no unknown, duplicated, or omitted members;
2. every component nonempty, its root a member, all IDs in range;
3. forward witness edges are actual in-component graph edges;
4. reverse witness edges are reversals of actual in-component graph edges;
5. each non-root has exactly one parent in each tree, the root none, and every parent chain terminates at that root through a validated acyclic/decreasing-depth structure;
6. singleton components may use empty trees;
7. every authoritative graph edge is checked; each cross-component edge strictly increases rank;
8. checked rank/depth arithmetic and bounded validation/lookup work.

The trees prove strong connectivity; strict quotient ordering proves components cannot be merged into a larger SCC. Canonical component/member/condensation order is a separate result-schema check. Ranks may coincide for incomparable components unless the canonical schema requires otherwise.

Neither discovery nor checking has an assumed asymptotic advantage: both can be linear in vertices plus edges with suitable representations. Complete costs include discovery, witnesses, exact edge lookup, reverse adjacency, ordering, serialization, and checking. An implementation using repeated scans cannot claim linear behavior from the witness idea alone.

### TARGET-CHECK-005 — Finite least-fixed-point evidence

For an enabled finite fact universe U and a specified monotone transfer F, an exact least-fixed-point answer S requires both:

- closure: F(S) is a subset of S;
- grounded derivability: S is a subset of the least fixed point of F.

One permitted proof architecture validates every fact's finite derivation from the specified base/rules with strictly smaller premise ranks, plus complete closure over all authoritative rules. This establishes equality, not merely an arbitrary fixed point. Another independently justified method is permitted.

The checker must establish the universe, rule instances, monotonicity/admissible rule fragment, and complete base facts. It rejects unsupported negative recursion, omitted rules/base facts, forged premises, ungrounded cyclic support, stale ranks, and mismatched statements.

This certificate scheme applies only where the rule representation supports it; it is not a generic proof of exactness for every abstract domain. An existing conservative analysis may remain conservative under its declared contract. Exactness-required consumers cannot accept a merely sound superset.

### TARGET-CHECK-006 — Greatest fixed points and precision contracts

A greatest-fixed-point claim has its own contract. S contained in F(S) establishes a post-fixed point below the greatest solution, not exact maximality.

For finite powerset domains, one possible exactness strategy uses the dual operator G(X) = U minus F(U minus X) and proves the least fixed point of G for excluded facts. The universe, dualization, admissible rule system, monotonicity, and recursive guard/variance conditions MUST be checked. Reversing witness ranks is not a valid substitute.

A recursive AVS capability solver remains governed by its separately approved analysis/profile contract; the greatest-fixed-point mechanism does not redefine other analyses.

Each analysis declares independently whether it guarantees a conservative sound answer, an exact least/greatest fixed point, canonical encoding, or a minimal witness. Downstream acceptance requires the precise guarantee named by its contract. Greater precision or a smaller witness is not mandatory everywhere.

### TARGET-CHECK-007 — Honest outcomes and diagnostics

Compiler outcomes distinguish the following meanings, whether represented by one or multiple typed result enums:

| Outcome | Established fact |
|---|---|
| Validated answer | This statement/result meets the declared checker/precision/trust contract |
| Established incompatibility | The specified negative claim was established, including its abstract/profile scope |
| Evidence rejected | This witness did not establish the claim; source invalidity does not follow |
| Precision insufficient | Supported analysis cannot establish admission; semantic invalidity does not follow |
| Admission limit exceeded | The selected deterministic compiler profile declines this problem/cost |
| Execution interrupted | The run did not complete due to timeout, cancellation, or operational exhaustion |

A malformed certificate, unavailable checker, and exhausted budget cannot masquerade as NoCommonProtocol, semantic Blocked, or a proven source error. An exact NoCommonProtocol in a coarse candidate abstraction need not prove the concrete program has no valid execution; diagnostics state the abstraction/precision boundary.

Exact completed queries under one complete statement have one answer. Conservative profiles may accept multiple sound approximations, each identified and precision-labeled. No successful phase successor is published on an unestablished answer.

Execution-interrupted reporting follows TARGET-PIPE-018: handled paths preserve available execution evidence, while catastrophic process loss may leave no completed receipt. Neither missing telemetry nor an uncompleted attempt establishes a semantic negative result. Required completion evidence remains mandatory.

### TARGET-CHECK-008 — Operational correspondence and publication

Transformation checking establishes the policy-required equivalence or refinement between source and candidate, not merely candidate well-formedness. Its statement specifies the direction of refinement and observable behaviors.

For finite, infinite, and failing executions as applicable, retain event-scope and dynamic-occurrence correspondence, causal prefixes, branch/path correlations, status and resource behavior, divergence distinctions, and relevant/linear obligations. A successful final value, summary set, or static event bijection alone is insufficient.

Sealed publication binds exact source relationships, validated reports, evidence applicability, and successor identities. Storage membership, a checker cache hit, a signature on an archive, or possession of a digest is not blanket permission to publish a phase artifact.

Future fixed-instance reasoning/reformulation binds the original universe, relations and absence policy, equality/distinctness, constraints, objective direction and exact arithmetic. Auxiliary/search objects are not new input elements. Feasibility, value, bounds, optimality and approximation are distinct claims with checked transport; no easier substituted problem can stand in for the original. This is a preservation boundary for enabled consumers, not a compiler solver or MAE/SRE/LoomLab implementation requirement.

## 28. Immutable storage, canonical encoding, and bounded work

### TARGET-STORE-001 — Shared immutable compiler storage

If enabled, a compiler-local store may share immutable typed content across phase artifacts. Distinct declaration/occurrence/source identities may reference equal payload storage without being merged.

Successor phases publish distinct sealed artifacts retaining validated references and complete applicability. A store is not a progressively enriched mutable PCG and exposes no universal “all records are trusted” capability. Private builders may be mutable; unpublished reservations and partial validation cannot escape.

The store is not MasterGraph, an external database, or a new mathematical ontology. References bind their store/session/domain/generation where needed to reject foreign or stale handles. A same-handle fast path proves equality only within that verified domain. Different handles prove inequality only if unique interning of the relevant content is established.

Ordinary handle copying does not perform deep authority duplication. Any expensive owned copy remains explicit under the selected accounting contract. Drop, failed construction, and eviction paths are bounded and stack-safe for admitted depths; cheap construction does not justify recursive teardown that can overflow the host stack.

Every published reference MUST remain safely resolvable for the lifetime of the authority that relies on it. Eviction cannot create dangling references, permit stale-generation aliasing or silently substitute equal-looking content. Active backing storage and borrows are pinned or otherwise protected by an equally strong lifetime contract.

An optional rematerializing design may retain stable logical references rather than resident bytes only if it reestablishes exact content, complete dependency closure and required validation under checked identity. While backing is inaccessible, the attempted operation fails or remains unavailable safely; no new successful successor is minted from missing data. Resource failure does not retroactively alter a previously sealed result's meaning. This permits, but does not mandate, eviction or rematerialization infrastructure.

### TARGET-STORE-002 — Compact encoding and version-neutral comparison

Storage, semantic identity, and external encoding are separate. Sharing or streaming that preserves a byte grammar MUST preserve its canonical bytes. A grammar that expands transitive dependencies may require a new version to improve intrinsic size.

A compact successor can use bounded references to validated immutable records and finite recursive-group/member grammar. Allocation order, arena IDs, pointers, HashMap order, cache warmth, and witness layout MUST NOT enter semantic identity. Cyclic declarations require explicit finite group authority, not recursive content hashing.

A compact representation MUST define:

- framing, typed reference domains, complete closure and missing-record rejection;
- collision behavior and canonical ordering independent of physical sharing;
- recursion/cycle grammar and bounded decode/validation/destruction;
- exact declaration/source preservation;
- a version-neutral semantic comparison/migration relation against its predecessor.

Compressed size cannot hide unbounded expansion work. Charge decoding and expansion before operations exceed their ceiling; do not trust declared lengths. Do not use digest-only references to weaken the current equal-digest/unequal-bytes rejection rule.

### TARGET-COST-001 — Four ledgers and three decisions

A resource policy names units and distinguishes four accounting domains, with explicit metric applicability; it need not implement four universal telemetry subsystems:

1. logical content admitted by the statement/schema;
2. physical storage retained, temporary, and peak-live;
3. executed work actually performed at the declared observation granularity;
4. charged budget units used by a versioned conservative policy.

A full-length comparison precharge is an upper-bound charge, not necessarily bytes actually visited. Cumulative emitted bytes are not peak RAM. The logical size denominator is independently derived from authoritative input, not an inflated retained postimage.

The policy states measurement granularity and whether each metric is a logical-operation census, conservative bound, requested-allocation census, allocator telemetry, or another measured quantity. It need not count every machine load/cycle. Requested payload bytes do not equal allocator-resident memory/RSS. Telemetry is not a substitute for pre-operation admission checks. Each declared metric has an explicit disposition: `Measured/Charged(value, method, units)`, `Unavailable(reason)`, or `NotApplicable(justification)`. Zero is a valid established value, not a synonym for missing data. NotApplicable is permitted only when the declared operation/profile has no such concept; an applicable unmeasured quantity is Unavailable. Neither label waives a metric required by an enabled gate.

Separate semantic validity, deterministic admission, and operational execution limits. A cache may reduce executed work without changing the profile's logical admission rule. Operational timeout/host exhaustion remains interruption; it cannot establish semantic invalidity.

Any change in accounting semantics requires an explicit policy version, measurements, migration and tests. Runtime-observable quotas enter the relevant semantic statement; deterministic admission bounds and requested guarantees enter applicable query/authorization identity; operational limits enter execution provenance. Names such as fuel, memory budget or cache capacity do not determine the role by themselves.

### TARGET-COST-002 — Budget-aware authority operations

The Budgeted Authority Construction profile routes expensive canonical creation, owned retention, encoding/export, comparison, lookup/traversal, interning, decoding, and validation through explicit checked interfaces or an equivalently audited mechanism.

Checked reservation/charging precedes the bounded operation. Counter arithmetic and length/alignment/size arithmetic are checked. Each operation contributes exactly once to each applicable ledger/category and aggregate under a declared accounting rule. Handled failed attempts still record available work performed without publishing partial authority. Catastrophic loss and absent receipts follow TARGET-PIPE-018; this is not permission to omit accounting from normally handled failure paths.

A future byte-owning type SHOULD avoid implicit unmetered deep Clone, comparison, hashing, or Debug formatting on acceptance paths. Cheap handles may copy cheaply; deep duplication is an explicit fallible operation. Bounded writers and storage operations can centralize obligations, but do not alone prove all library allocations or comparator work are covered.

Frozen predecessors may be observed through neutral instrumentation while preserving semantic bytes, rules, result/error meaning, and existing resource policy. A new caller's exhausted budget is that caller's error, not a changed predecessor answer.

The successor budget contract identifies the owning attempt/transaction and defines how child queries, retries, failed candidates and fallback charge its aggregate. Starting a child meter cannot reset or bypass the parent's applicable ceiling. Discarding a candidate does not erase performed work; releasing retained storage may reduce a live-storage ledger but does not refund cumulative work. Reservation cancellation, committed charges, retained storage release and executed work have distinct rules and checked arithmetic. Regressions cover many small children exhausting the parent, repeated rejected candidates, rejection before the bounded operation and bounded teardown after handled cancellation. These requirements define successor composition; they do not retrofit units, refunds or ceilings into frozen R1 policy.

### TARGET-COST-003 — End-to-end boundedness and capacity evidence

A resource proof covers input loading/decoding, source reconstruction, producer derivation, candidate work, validation, evidence, comparison, encoding, retained storage, and failure/drop paths as applicable. Post-hoc counting of selected retained records does not bound work already performed.

Capacity reports bind exact effective source, fixture generator, configuration, limits, and completion outcome. For each applicable workload dimension, measure input size, depth, width, shared-dependency fan-in, candidate multiplicity, SCC size/density and canonical payload length separately before drawing scaling conclusions. An inapplicable dimension carries a reason; an applicable unestablished measurement is Unavailable, not zero or NotApplicable. Required gate metrics cannot be waived by these labels.

Use representative corpus acceptance targets declared before selecting a favorable result. Compare complete costs, not only a small checker versus a large producer. A small synthetic owner-count threshold is a diagnostic signal, not a demonstrated language-wide function limit or asymptotic theorem.

The diagnostic MUST precede selection of storage, encoding, reuse, or checker redesign and further representation-dependent migration work that relies on the affected capacity. Fail-closed behavior is necessary but not sufficient evidence of usable capacity. Deferring a public capacity claim is not permission to defer understanding a known growth problem.

Before a public executable claim, a versioned representative workload suite MUST meet preregistered cold-baseline thresholds for that declared supported profile, host/toolchain/configuration, and observation method. Required workloads include ordinary cases as well as adverse depth, sharing, candidate, and recursion shapes within that profile. Merely reporting a low ceiling or exercising rejection does not satisfy this gate. Distinguish deterministic hard admission thresholds from empirical latency/peak-memory thresholds. Empirical gates specify observation method, sample count, percentile/statistic, cold-state preparation, host variation and tolerance before results are selected; a single timing is not a deterministic bound. Threshold changes require justification and new evidence; selecting only favorable workloads is forbidden.

A cutover that newly enables or widens exposed operations or admitted production workloads MUST meet the cold capacity gate for the profile it enables. A separately approved internal safety/conformance cutover may use a bounded internal capacity gate rather than the entire future public-language suite only if all of the following hold:

- its contract enumerates pre- and post-cutover exposed operations and admitted workloads, establishing that no claimed workload/availability expansion is being relabeled internal;
- its non-regression envelope includes existing source-to-audit workloads and any other currently admitted production operations, even while native execution remains unavailable;
- the envelope includes meaningful absolute bounds sufficient for the internal function being claimed as well as comparison with the predecessor; being only slightly worse than an impractical baseline is insufficient;
- the capacity diagnosis is complete for the affected work, and the internal envelope's preregistered thresholds pass;
- an explicit outstanding capacity decision has a named owner, required evidence, and the exact next transition or public claim it blocks; it cannot persist as an unnamed indefinite waiver;
- previously promised support is not silently reduced.

A closed backend alone proves neither non-expansion nor adequate internal capacity. The approved internal gate establishes only its declared internal function, not product readiness. A missing internal gate blocks that cutover; a missing public gate blocks the corresponding public claim.

## 29. Incremental validated reuse and local precision

### TARGET-REUSE-001 — Complete dependency boundaries

Reusable queries operate through constrained tracked access, or independently prove an equivalent complete dependency inventory. Relevant operations include exact lookup, candidate-class enumeration, absence lookup, guard read, and validated projection access.

Track positive records, searched scope/index membership, negative lookups, rule/selection/interpretation policies, and guards controlling later reads. A producer's self-declared dependency list is not sufficient proof of completeness. Missing authority fails closed.

Adding a matching declaration invalidates a cached absence result. Relevant deletion, role change, registry revision, policy change, or checker withdrawal invalidates affected authorization. Scope dependencies should be precise, but whole-scope invalidation is preferable to unsoundly tracking an empty match list.

Conditional replay preserves guard/dependency order or proves an equivalent safe invalidation algorithm. Arbitrary file/global/registry reads outside the tracked interface make that computation non-reusable until their dependencies are established.

### TARGET-REUSE-002 — Recursion, deletion, and invalidation

Deleting a base fact from a recursive component cannot leave facts supported only by one another. Naive positive support counts are insufficient.

The initial incremental strategy SHOULD recompute affected recursive components and then propagate changes through the newly validated condensation/dependency graph. Graph edits may merge or split SCCs; old SCC membership cannot be assumed valid during invalidation.

Alternative truth-maintenance/deletion algorithms require an independently checked exactness argument. Reuse across recursion, negative queries, open dependencies, and conditional guards is admitted only under the corresponding contract.

Required regressions include removal of the sole ground fact from a cycle, edge insertion merging SCCs, edge deletion splitting SCCs, candidate addition invalidating absence, and unrelated-scope edits preserving unaffected results.

### TARGET-REUSE-003 — Interface-sensitive reuse and cold/warm behavior

A consumer explicitly declares the validated projection it uses: signature, usage contract, failure/effect/resource summary, declaration availability, exact body, or another specified finite result.

A body change that leaves that exact validated projection equal may permit reuse. A body-inspecting optimizer depends on the body; signature equality alone does not authorize reuse. Deployment/source receipts still bind exact current source through checked projection relationships.

Reuse requires exact applicable content comparison with collision rejection, current trust policy/checker applicability, dependency completeness, and expected precision. Validation receipts are not timeless approval tokens. Untrusted persisted caches are decoded and checked before acceptance.

The policy declares whether deterministic admission is cache-independent or explicitly session/work dependent; the default proposed baseline is cache-independent logical admission with separately measured cold/warm execution and cache storage limits. Cached results cannot omit required logical checks from the acceptance contract. Eviction or interruption never invalidates already published immutable answers.

### TARGET-REFINE-001 — Checked occurrence-local precision refinement

An optional refinement mechanism starts from a sound coarse relation and focuses additional work on a specific unresolved occurrence/dependency slice. It may refine branch/capture correlation or exclude an impossible candidate only with a checked relation to the original semantics.

Removing a candidate because it prevents a common protocol is forbidden. Completeness of all remaining concrete possibilities, preservation of branch/root/value correlation, and dependency changes must be proved within the supported fragment.

Refinement produces a new identified result/successor, not mutation of published topology. Affected downstream authority is revalidated. No retry silently weakens proof, trust, exactness, or budget policy.

Resource-limited or unsupported refinement returns precision-insufficient/interrupted as appropriate. A known coarse NoCommonProtocol result remains that abstract result; it is not retroactively rewritten as a concrete semantic impossibility. The mechanism is optional and does not make a general solver a prerequisite for ordinary higher-order programs.

## 30. Adoption, experiments, and conformance additions

### TARGET-EVOL-001 — One measured mechanism at a time

Before adopting a mechanism, record a bounded question, dominant measured cost or false-rejection case, exact baseline, acceptance targets, permitted changes, comparison relation, complete cost model, and stop condition.

Candidate experiments are:

| Mechanism | Primary question | First bounded carrier |
|---|---|---|
| Shared storage | Are duplicate copies/retention dominant? | One high-copy identity family |
| Compact encoding | Is transitive byte expansion intrinsic? | One dependency/component grammar |
| Budgeted construction | Can omissions/review burden be reduced? | One writer/retain/compare path |
| Certified analysis | Is checking simpler, cheaper, or reusable? | One SCC or finite fact query |
| Projection reuse | Can unrelated changes avoid recomputation safely? | One exact callee summary |
| Local refinement | Can a useful false conflict be discharged? | One occurrence/candidate relation |

Do not combine all mechanisms and attribute improvement to one. Storage-only experiments preserve canonical bytes; new encodings use the specified semantic comparison; different valid witnesses compare by established statement/result. The frozen baseline is a regression reference, not proof against a demonstrated bug.

No new universal proof framework, external service, graph database, or research-system dependency is mandated. Compiler-admissibility checkers remain separate from the mathematical Semantic Kernel and MasterGraph ontology.

### TARGET-EVOL-002 — Required adversarial tests

Enabled mechanisms add tests for:

- same answer under different statement/input/schema/registry or assumptions;
- alternate valid witnesses preserving result but not evidence identity;
- forged/omitted input rules, graph members/edges, and false negative lookup inventories;
- SCC parent cycles, invalid reverse edges, omitted cross edges, ranks, and canonical order;
- least-fixed-point missing facts and circular ungrounded facts;
- greatest-fixed-point underclaim/overclaim and wrong dual universe where supported;
- conservative answers mislabeled exact and evidence failure mislabeled source invalidity;
- same HEAD/different source; same digest/unequal canonical content;
- duplicate declaration roles sharing equal payloads without authority merging;
- cache insertion/deletion, guard change, SCC merge/split, cold/warm applicability;
- bounded decoding, deep/shared structures, counter overflow, one-under budgets, and interrupted teardown;
- proof-directed candidate removal without reachability evidence;
- no production successor, mutation, or typestate minting on any failed path.

These augment rather than replace the existing language, ownership, interpreter/native, and requirement-profile matrices. Zero selected tests, skipped required gates, or a package containing stale documentation cannot support conformance.

### TARGET-EVOL-003 — Ratification and migration boundary

Adopting an umbrella target does not reopen a frozen predecessor or authorize its next implementation lane. Existing accepted contracts retain their exact scope until an explicit compatible successor migration is approved. Capacity diagnosis may inform proposals without changing predecessor semantics.

Adoption requires:

1. owner review of changed requirements and unresolved decisions;
2. version-matched complete requirement digests/profile map/change inventory;
3. explicit reconciliation of affected derived contracts and conformance status;
4. an independently bounded implementation directive for each approved mechanism;
5. compatible publication/migration tests and a rollback or rejection policy.

Any coordinated topology/predecessor cutover remains atomic, or the prior compatible production chain remains in force. UsageLinearity is a real mandatory successor, not a certificate-shaped bypass. Target/backend phases cannot bypass required semantic authority.

A documentary `AdoptionRecord` binds the selected target file digest/version, parser schema, profile/gate and requirement inventories, derived-contract dispositions, conformance-migration decisions, superseded authority and remaining gates, plus the exact owner decision identity/date. It is repository/tooling authority, not a compiler semantic artifact, new ontology or automatic freeze capability.

Avoid self-referential publication: the adoption payload is fixed first; a subsequent attestation binds that payload digest to the commit containing it and any resolved tag. The payload does not claim its own containing commit before it exists. An unresolved tag name alone is not an immutable binding. No cryptographic signing service or new adoption engine is required by this record.

No new mechanism is added to the initial public-preview gate merely by appearing here. Existing required semantic correctness, finite bounds, exact ownership, transformation certification, and honest public evidence are never optional.

## Appendix A. Draft choices and unresolved decisions

The draft selects responsibility boundaries, not all implementation mechanisms.

| Topic | First-draft disposition | Still requiring evidence/decision |
|---|---|---|
| Source/statement/result/evidence/receipts | Separate exact applicability | Concrete storage/API layout |
| Callable requirements | Source/role/construction/occurrence authority separate from later fulfillment | Additional sound producer rules and public syntax |
| Promotion | Semantic permission, authority conservation; retain only realization | Resource-specific split protocols |
| Resource semantics | Runtime policy before audit; physical correspondence later | Exact enabled observable events |
| Admission | Default logical cold/warm independence; execution distinct | Stable unit schedule and measured thresholds |
| Storage | Immutable sharing permitted, no blanket trust | Interning scope, retention/eviction strategy |
| Encoding | New version only if intrinsic expansion warrants it | Exact compact grammar and migration proof |
| Analysis | Analysis-specific guarantee and checker | Certificate versus recomputation cost |
| Reuse | Checked negative/positive/conditional boundaries | Query granularity and persistence format |
| Refinement | Optional checked local precision | Supported logic/producer fragment and practical wins |
| Public goal | Preserve language/stdlib/generic vertical, not current limitations | Honest implementation sequence after current gates |

Theoretical fixed-point results do not claim a verified Rust implementation. Proof-directed refinement, incremental stores, and compiler certificates do not imply dependent source types, Lean runtime dependencies, generic-language completion, or MAE/SRE/LoomLab readiness.

## Appendix B. Evidence and provenance for this draft

This review preserves the adopted Draft.5 baseline and its historical source evidence below. Its new work is the focused Sorts reconciliation and version-matched review documents, not a full source/conformance audit. The prior owner adoption decision remains exact and is not overwritten. No compiler matrix, native execution, prototype, commit, push, tag, source repair or production cutover is part of this task.

Decisive current source:

- `src/compiler/pipeline.rs`: ordinary EffectAudit stop versus cfg(test) backend path.
- `src/compiler/callable_materialization/usage_linearity_handoff_v5.rs`: byte-owning canonical identities, cloning, collision checks, observer/accounting boundaries.
- `docs/compiler/USAGE_LINEARITY_CM_HANDOFF_CONTRACT.md`: conservative current producer/meet profile.
- `docs/compiler/USAGE_LINEARITY_AUDIT.md`: semantic promotion obligations and deferred recursive capability solver.
- `docs/compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md`: private V5 non-goals and production V4 boundary.

The old 165-requirement umbrella, language profiles, and original roadmap are retained as the design baseline, not treated as complete implementation. Earlier revisions under `docs/history/` remain historical evidence. The source itself and passing source-bound tests must adjudicate any future conformance claim.

The repository-local architecture and edit-plan skills were consulted for this review. They recognized the current repository but returned `unknown lane: sorts-docs` and `unknown lane/profile: sorts-docs/edit`. Policy/tooling was not broadened. Explicit document, hash, requirement-inventory and dirty-work preservation checks are used; no compiler/R1 verification gate is claimed. The old helper failure recorded by Draft.5 is historical, not the current result.

### Draft.3 document verification scope

This revision uses document checks only: all 185 requirement IDs and references, regenerated three-way lexical inventory, balanced fences, Markdown/whitespace checks, and five disposable parser fixtures covering fenced pseudo-requirements, retained level-four headings, appendix termination, variable/tilde fences, and CRLF/blank-line preservation. These checks do not install a repository manifest generator or claim compiler-test execution.

The revision also records the actual HEAD/branch/index and hashes the 36 pre-existing dirty/untracked or controlling input files before editing. Preservation is checked again after installing only the new draft. No existing source, authority, toolkit, or Git-index content is intentionally modified.

### Input hashes (SHA-256)

| Input | SHA-256 |
|---|---|
| Base target v0.3.2 | `849aa360e6381dc06a2306e6fee1501c531e509427c0889dc114c8deb91f763e` |
| Roadmap v0.2.2 | `bfda13e265ded3ac34abd56374acb3d81da27c27f38ba818ebb728dd044013b5` |
| Semantic Charter v1.2 | `287043543c25a17d6017620224fde83babb9b67c3193c76a0e0438511fe1a4c8` |
| Semantic Kernel v1.2 | `ac34a4896b7993fc5077fc116b421fbd600d5c0cadcf91198807d9f6363f4ef0` |
| src/compiler/pipeline.rs | `0e8b4d1add8429a270555e7973fb5397c38224d68cb3b06d4b2ea8c659e078e0` |
| Frozen I2-P-A contract | `a75405e0f24be026b9ff4b80ec79ee86cf5fb1a41f4888c4074c990c20e4e2a8` |
| UL handoff contract | `23af199bc5bf37652623d7a574f08f17303fd10e4efefe3f0f834eaf11aec2f6` |
| UL audit contract | `75b37d13c027279a39138b7ecc93b8e71261e7f87426af64219e314c1c28a3ef` |
| Current dirty usage_linearity_handoff_v5.rs | `20f328153aba33009a6308cd1f6685dc93f45865b9e9f5594122b58cd9e7b0f4` |
| User review attachment 795ed38f-6a79-4fbd-a444-eff72e85225d/pasted-text.txt | `b56a108fa04c9be55cd70fd4105587f2baaa3192a0a90b65505dd60caa2940b5` |
| Prior draft v0.4.0-draft.1 | `b672d62c2a67e97ceaf7b8f8400f6aaf00441e00902d29b2473bc0beb241032b` |
| Review of draft.1 used for draft.2, f58f11c2-df3e-479c-ab97-55e259cd1e1f/pasted-text.txt | `84c292cc60bcb0f81d86f09fed9c3d1d41fab279a10937b803fef0bc89fe30dd` |
| Prior draft v0.4.0-draft.2 | `7e43830368663cedda12c5a0acefcf44594291cb5b2497ed5fa8741edf0c60fa` |
| Review of draft.2 used for draft.3, 07e38918-c68e-45d8-a51d-db7e5982a797/pasted-text.txt | `86f4e3f87a6f458a1da8cc4a1713d166bbbbc9c907d9eccc4b75ac5cb4f236f8` |

### External primary references — explanatory, not Loom authority

The following informed the alternatives. They neither amend Loom semantics nor add external runtime/build dependencies:

- [CompCert register-allocation validation](https://compcert.org/doc/html/compcert.backend.Allocation.html): concrete precedent for a producer/oracle followed by validation, not a claim that every analysis benefits.
- [CompCert bounded iteration](https://compcert.org/doc/html/compcert.lib.Iteration.html): distinction between completed analysis and bounded failure.
- [Rust incremental compilation](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation.html): dependency order and input-change versus result-change distinction. Loom retains its own collision/trust rules.
- [Lean propositions](https://lean-lang.org/doc/reference/latest/The-Type-System/Propositions/): proof irrelevance as an analogy for separating proposition/result from witness, not adoption of Lean type theory.
- [Lean proof validation](https://lean-lang.org/doc/reference/latest/ValidatingProofs/): checking a proof and checking that its statement means the intended thing are distinct.

Additional references for draft.2:

- [Cranelift project documentation](https://github.com/bytecodealliance/wasmtime/blob/main/cranelift/docs/index.md): existing module abstraction has JIT and object backends. This motivates examining shared lowering before inventing a mandatory native bundle; it is not a verified API claim about Loom's locked dependency version.
- [LLVM ORC design](https://llvm.org/docs/ORCv2.html): JIT-as-linker precedent, not a mandate to replace Cranelift.
- [MLIR pass infrastructure](https://mlir.llvm.org/docs/PassManagement/): local reproducer precedent; a debugging artifact is not sealed phase authority.

Draft.4 introduced these background references, consulted for earlier drafts on 2026-09-07; Draft.5 adds no new external technical claim or fresh web verification. The finite fixed-point and SCC obligations above are proposed Loom contract mathematics with explicit assumptions; implementation correctness remains to be established.

## Appendix C. Generated current requirement inventory

<!-- SORTS-REVIEW-INVENTORY:BEGIN -->
Generated current comparison: **185 requirements**; versus adopted v0.4.0-draft.5, **158 retained text**, **27 revised text**, **0 added**, **0 removed**.

All 185 rows remain REVALIDATION_REQUIRED. Retained text does not imply retained interpretation or transferable conformance.
<!-- SORTS-REVIEW-INVENTORY:END -->

The current [clause-delta inventory](../audits/LOOM_SORTS_REQUIREMENT_DELTA_v0.5.0-review.2.tsv) binds exact predecessor/successor requirement digests and conservative interpretation/evidence dispositions. Its summary is mechanically checked by the external documentary verifier delivered with this review. Earlier draft comparisons remain unchanged historical evidence. No old version-pinned verifier is broadened to accept this version.

Textual retention does not establish unchanged interpretation, applicability or evidence transfer. The version-matched profile map and conformance migration inventory govern the proposed review scope.

### Preserved applicability of the 20 requirements introduced before this review

Applicability is separate from textual disposition. BASELINE means every conforming compiler within the requirement's stated delivery/acceptance scope. CONDITIONAL means mandatory whenever the named mechanism is used, not discretionary within that mechanism. MIGRATION/ADOPTION governs the relevant transition. Experimental options in Appendices D/E are guidance, not independent conformance claims.

The version-matched successor profile/gate manifest supplies proposed routing. The table below preserves the scope of the 20 requirements previously introduced relative to v0.3.2; none is newly allocated by this review. It is not a substitute for that manifest or claim-scoped evidence.

| Requirement | Kind | Trigger / exact scope |
|---|---|---|
| `TARGET-CHECK-001` | BASELINE | Proof-bearing compiler acceptance in any enabled delivery profile; responsibility separation does not require five allocated records. |
| `TARGET-CHECK-002` | BASELINE | Result/evidence identity and trust handling in proof-bearing acceptance. |
| `TARGET-CHECK-003` | BASELINE | Every checker relied upon for a phase invariant; analysis-specific format remains conditional. |
| `TARGET-CHECK-004` | CONDITIONAL | Only an implementation that uses the specified SCC certificate scheme; other independently valid SCC algorithms remain permitted. |
| `TARGET-CHECK-005` | CONDITIONAL | Exact finite least-fixed-point certificate use; unsupported domains cannot claim this guarantee. |
| `TARGET-CHECK-006` | BASELINE + CONDITIONAL | Guarantee/precision matching always; greatest-fixed-point/dual machinery only where that analysis is enabled. |
| `TARGET-CHECK-007` | BASELINE | All compiler outcomes that establish or fail to establish phase authority. |
| `TARGET-CHECK-008` | BASELINE | Every accepted transformation and proof-bearing publication; no transformation required at O0. |
| `TARGET-STORE-001` | CONDITIONAL | Shared immutable compiler storage profile. |
| `TARGET-STORE-002` | CONDITIONAL | Storage/encoding migration or compact representation use; existing collision/identity safeguards remain baseline elsewhere. |
| `TARGET-COST-001` | BASELINE | All enabled compiler profiles; each metric declares its granularity/measurement kind. |
| `TARGET-COST-002` | CONDITIONAL | Budgeted Authority Construction API profile; another audited mechanism may satisfy baseline boundedness. |
| `TARGET-COST-003` | BASELINE | End-to-end boundedness; cold capacity for enabled/public profiles; absolute and non-regression internal gates under the selected D1 rule. |
| `TARGET-REUSE-001` | CONDITIONAL | Incremental Validated Reuse; any use of cached acceptance authority triggers the dependency obligation. |
| `TARGET-REUSE-002` | CONDITIONAL | Reuse involving recursion, deletions, or graph changes; recomputation remains an allowed strategy. |
| `TARGET-REUSE-003` | CONDITIONAL | Projection-based/cold-warm validated reuse and any persisted acceptance cache. |
| `TARGET-REFINE-001` | CONDITIONAL | Occurrence-Local Precision Refinement. |
| `TARGET-EVOL-001` | MIGRATION / EXPERIMENT CONTROL | When proposing/adopting one of the mechanisms; example experiment choices are non-mandatory guidance. |
| `TARGET-EVOL-002` | CONDITIONAL | Each listed test applies when its mechanism/claim is enabled; existing baseline tests remain mandatory. |
| `TARGET-EVOL-003` | MIGRATION / ADOPTION | Ratification/cutover governance and preservation of existing lane authorization. |

### Interpretation-change review

All local text comparisons in this draft are lexical inventory only. Adopting changed general clauses may alter obligations of retained text. At minimum review these dependency groups:

| Changed controlling meaning | Affected requirement families to review even with retained text |
|---|---|
| Guarantee satisfaction, lineage, result lifetimes, discharge | FN, EFFECT, AVS, STDLIB, PIPE, LIR, REP |
| Observer fuel versus runtime quota | CORE, EFFECT, LIR, RT, CONF, DIAG |
| Checked O0 disposition and split release claims | MOD, PIPE, OPT, CONF, milestone/profile descriptions |
| Practical capacity, observation granularity | COST, OPT, DIAG, CONF, CHECK, REUSE |
| Statement/trust/dependency completeness | AUTH, GEN, CHECK, REUSE, MG and proof-bearing pipeline consumers |
| Requirement boundary/applicability schema | Every digest/profile/conformance producer and evidence-transfer decision |

This group list is a conservative starting point, not a proven complete dependency graph. Release migration must either establish complete affected scope or mark the wider set REVALIDATION_REQUIRED. No earlier-draft or v0.3.2 test receipt is automatically transferred by a RETAINED_TEXT row.


### Historical review idea coverage

| Review idea | Draft placement |
|---|---|
| Exact question, result, evidence, validation, execution | TARGET-CHECK-001, TARGET-CHECK-002 |
| Assumptions and negative rule-registry authority | TARGET-CHECK-001/002, TARGET-REUSE-001 |
| No canonical normal form for arbitrary program equivalence | TARGET-CHECK-002, TARGET-DIAG-003 |
| Complete rules; closure plus grounded least-fixed-point proof | TARGET-CHECK-003, TARGET-CHECK-005 |
| Greatest-fixed-point duality and distinct precision promises | TARGET-CHECK-006 |
| Deletion self-support, SCC merge/split | TARGET-REUSE-002 |
| Invalid evidence versus invalid program | TARGET-CHECK-007 |
| Shared immutable store without progressive mutable authority | TARGET-STORE-001 |
| Finite compact encoding versus physical sharing | TARGET-STORE-002 |
| Budgeted construction and implicit expensive operations | TARGET-COST-001/002/003 |
| Local proof-directed refinement | TARGET-REFINE-001 |
| Interface-sensitive reuse and exact-source binding | TARGET-REUSE-003 |
| Whole-cost experiments; baseline not infallible oracle | TARGET-EVOL-001 |
| R1 exclusion and atomic later production cutover | TARGET-EVOL-003 |

## Appendix D. Closed review findings and selected decisions — draft.3

**Status: non-normative document decision record.** The requirements above state the selected proposed rules. CLOSED means addressed in this document, not implemented, adopted, tested in the compiler, or approved for a production cutover. No substantive disagreement with the bounded draft.2 review remains.

### Closed findings ledger

| Finding | Draft.3 disposition | Controlling requirement |
|---|---|---|
| Construction could weaken its exposed protocol | CLOSED: construction satisfies every exposed guarantee; weaker interface requires separate validity | TARGET-EFFECT-008 |
| Invocation lifetime confused with result lifetime | CLOSED: returned-borrow and invocation lifetimes are distinct | TARGET-EFFECT-008 |
| Obligation identity lacked exact lineage | CLOSED: immutable lineage-bound obligations and separate path state | TARGET-EFFECT-009 |
| Physical cleanup could masquerade as semantic discharge | CLOSED: authorized consumers remain distinct from physical reclamation | TARGET-EFFECT-009, TARGET-LIR-007 |
| Zero callback invocations could erase acquisition obligations | CLOSED: acquisition, invocation, and failure prefixes are explicit | TARGET-STDLIB-004 |
| Interpreter fuel became language failure | CLOSED: ObservationStopped is separate from LoomStatus | TARGET-LIR-003, TARGET-LIR-006, TARGET-RT-003 |
| Pre-audit normalization consumed later proof | CLOSED: available structural roles, opaque unknowns, no future UL authority | TARGET-OPT-001 |
| O0 required fictitious optimization | CLOSED: checked OriginalRetained, no skipped phases | TARGET-PIPE-011 |
| Retained requirement text implied transferable evidence | CLOSED: interpretation/applicability changes reviewed separately | TARGET-AUTH-005 |
| Rational minimum could remain merely aspirational | CLOSED: canonical construction/comparison/basic arithmetic mandatory for Rational-profile claim | TARGET-CORE-004 |
| Requirement digest omitted its algorithm and start-boundary condition | CLOSED: explicit SHA-256, versioned canonical UTF-8 parser, starts and ends outside fences, preservation/tests explicit | TARGET-AUTH-005 |
| Selected proof could enter semantic specialization accidentally | CLOSED: selected meaning belongs to specialization; evidence/assumptions/admission policy to bound authorization | TARGET-GEN-004, TARGET-MG-004 |
| Milestone re-audit could replace transformation correspondence | CLOSED: valid candidate reports AND checked correspondence; exact OriginalRetained separate | Milestone 1, TARGET-PIPE-011, TARGET-OPT-009 |
| LIR rewrite had to preserve original instruction identity | CLOSED: preserve required authorized discharge; checked replacement/elimination needs semantic justification | TARGET-LIR-007 |
| Deterministic phase report included execution-variable provenance | CLOSED: canonical semantic content separated from incomplete/interrupted run receipts | TARGET-PIPE-018 |

### D1. ACCEPTED WITH NON-REGRESSION SAFEGUARDS

**Decision:** public/newly expanded workload claims pass their declared cold capacity gate. An independently approved internal safety/conformance cutover may instead pass its meaningful absolute internal capacity bounds plus a predecessor non-regression envelope. Enumerate pre/post exposed operations and workloads, including source-to-audit behavior. A closed backend alone is not evidence of an internal-only change. Name the owner and next blocked transition for outstanding capacity work.

**Rationale and rejected alternative:** a universal future-public-language workload gate on every internal audit migration could block a useful safety repair unrelated to that public claim. Purely relative non-regression is also inadequate if the predecessor is already unusable. The selected rule requires usable capacity for the actual internal function without pretending that establishes product readiness.

Capacity diagnosis precedes further representation-dependent migration work relying on the affected capacity. This choice neither modifies frozen R1/I3 authority nor grants a cutover waiver. TARGET-COST-003 states the gate; the derived capacity contract supplies thresholds.

### D2. ACCEPTED; FOUNDATION MINIMUM TO BE PINNED BEFORE RELEASE WORK

**Decision:** the first runnable public demonstration targets Foundation Executable Preview, not simultaneous completion of the full Public Language Profile and Certified Optimizer Demonstration. All real mandatory audits and backend gates remain. The full generic/AVS/Vector target stays intact. O0 is honest only through checked OriginalRetained.

**Rationale and rejected alternative:** waiting for every language feature and a transformed optimizer demo needlessly couples independent release claims; renaming a small subset as full language completion would be equally misleading. Use a small source-level suite with success, managed captures, recoverable failure, usage rejection, and modest scaling as the recommended minimum, rather than one elaborate program. The owner pins the exact subset, minimum, and any justified departures before selecting passing results.

No launch, production reachability change, or backend work is authorized here. TARGET-CONF-004 blocks a foundation release until its derived contract and evidence exist.

### D3. SHARED CONTRACTS FIRST; REPRESENTATION CHOICE DEFERRED

**Decision:** share validated target-aware lowering and runtime contracts where they reduce duplication while preserving exact execution-mode differences. Do not require identical JIT/AOT emitted bytes or a universal native bundle.

**Rationale and rejected alternative:** relocation/code models, PIC, linking, registration, and platform constraints can differ before final placement. A new representation is justified only by a bounded backend comparison, not its conceptual availability. Typed symbol/data/relocation requirements and exact ABI/status/cleanup remain common contracts.

The future AOT contract owns any bundle choice and its evidence; no dependency upgrade or Cranelift replacement is implied. Reviewed historical algorithms/tests remain eligible without obsolete authority restoration. TARGET-LIR-005 states the selected boundary.

### D4. SEPARATE RECURSION-SCHEME SUBPROFILE

**Decision:** preserve all five library targets individually. The future subprofile chooses its mandatory subset, carriers, evaluation order, and termination/productivity/usage obligations. It does not block an unrelated numeric feature.

| Scheme | Document-level restoration/development disposition | Future gate |
|---|---|---|
| cata | PRESERVE_DESIGN_TARGET; no implementation asserted | Declare carriers, algebra/evaluation and usage/termination contract |
| ana | PRESERVE_DESIGN_TARGET; no implementation asserted | Declare finite/productive construction and failure/usage contract |
| hylo | PRESERVE_DESIGN_TARGET; no implementation asserted | Declare composition/fusion, effect/order, and termination contract |
| para | PRESERVE_DESIGN_TARGET; no implementation asserted | Declare access to original substructure and its borrow/consume contract |
| apo | PRESERVE_DESIGN_TARGET; no implementation asserted | Declare reuse/injection of existing substructure and its ownership/productivity contract |

**Rationale and rejected alternative:** bundling every scheme into every Extended Semantic and Numeric claim couples unrelated work; silently dropping the names loses tracked intent. Library re-expression under current semantics is permitted, but neither dedicated surface primitives nor obsolete recursion machinery is restored by this decision. Historical implementation status still requires evidence and is not reclassified as merely planned by these design-target rows.

TARGET-FN-006 keeps a row for each scheme mandatory in the restoration/development matrix. The library subprofile owns its eventual subset and claim evidence.

### Remaining derived-contract and adoption gates

| Decision owner | Missing item | What it blocks |
|---|---|---|
| Owner-approved capacity/cutover contract | Versioned workload envelope, absolute/relative bounds, source-bound diagnosis and passing evidence | The named internal cutover or enabled/public capacity claim, according to TARGET-COST-003 |
| Owner-approved foundation release contract | Exact source subset, minimum suite, thresholds, expected results and conformance evidence | Foundation Executable Preview claim |
| Future bounded AOT/backend contract | Execution-mode representation choice and differential evidence | That AOT/backend claim; not semantic checkpoints or foundation JIT-only support |
| Future recursion-scheme library contract | Mandatory subset and per-scheme contracts/verticals | Recursion-scheme subprofile claim; not unrelated numeric profiles |
| Owner-approved adoption/conformance migration | Complete version-matched digest/profile/gate map, derived-contract impact review, evidence-transfer decisions | Adoption of this draft and any authority cutover |

Document readiness is not implementation readiness. Unselected numeric thresholds and optional backend experiments need not force another umbrella design cycle, but each must have a named owning contract and a claim-blocking gate. No blank field is approval.

### Additional interpretation safeguards retained

1. A false interface guarantee is not an intrinsic prohibition, but it supplies no positive permission. Stronger construction evidence must apply to the actual value/occurrence or be exposed by a validated interface refinement.
2. A stopped observation proves neither full equivalence nor divergence. A witnessed incompatible effect/status/ownership prefix can still establish a defect; retain that negative evidence.

## Appendix E. Decision examples and bounded engineering options

**Non-normative illustrations.** Each row cites the controlling proposed requirement; if a row appears to add or contradict a rule, repair the requirement through review instead of treating this table as a second source of semantics.

| Situation | Required classification under cited contract | Important negative variant | Authority |
|---|---|---|---|
| Static callable and region-valid closure offered under one interface | Allowed only if both satisfy all invocation, guarantee, escape, and result-lifetime requirements; class equality is not necessary | Closure survives the call but its returned borrow outlives the captured root | TARGET-FN-002, TARGET-EFFECT-008 |
| Interface promises duplication, construction lacks it | Reject that substitution or use a separately valid weaker interface | Silently flip the already-exposed guarantee to false | TARGET-EFFECT-008 |
| Interface does not guarantee duplication, construction actually supports it | Consumer cannot duplicate solely through the weak interface; applicable stronger evidence/refinement is needed | Treat “not guaranteed” as permission | TARGET-EFFECT-004 |
| Borrow promotion tries to create a second independently exercisable linear capability | Reject absent an exact permitted transfer/split/duplication rule | Two outputs both labeled linear to conceal duplicated authority | TARGET-EFFECT-005 |
| Callback acquired, VectorMap allocation fails, zero invocations | Discharge/preserve according to acquisition/call protocol and failure path | Erase callback obligation because invocation count is zero | TARGET-STDLIB-004 |
| Some callback invocation fails | Invocation occurred; traversal result follows failure contract | Report zero invocations because there was no successful return | TARGET-STDLIB-004 |
| Interpreter fuel ends before a JIT-terminating program finishes | ObservationStopped; no complete-outcome disagreement established merely by stopping | Convert test fuel into a language RecursionLimit failure | TARGET-LIR-003, TARGET-LIR-006 |
| Two witnesses prove one exact statement/result | Same result authority, distinct evidence allowed subject to assumptions/policy | Reuse a proof under different assumptions without policy validation | TARGET-CHECK-001/002 |
| Candidate added to a previously empty searched scope | Cached absence invalidated | Track only the old empty match list | TARGET-REUSE-001 |
| Base fact deleted from a recursive cycle | Recompute/invalidate grounded support as specified | Retain A-because-B and B-because-A with no remaining ground | TARGET-REUSE-002 |
| O0 retains exact audited/signed input | Valid checked optimization disposition, no transformation claim | Skip UL or manufacture a preservation certificate | TARGET-PIPE-011 |
| Linear protocol close implemented inside cleanup | Allowed only under the exact authorized consumer/failure contract | Raw free/Release alone counted as semantic completion | TARGET-EFFECT-009, TARGET-LIR-007 |

### E1. Module-summary reuse experiment

Before a universal query-engine refactor, one experiment may use an immutable summary of exact module/declaration exports, validated callable/effect/failure/resource/usage projections, evidence assumptions, positive/negative/conditional dependencies, and source-to-summary binding.

Consumers bind only the exact validated projection they actually use; body-inspecting optimization binds the body. Module initialization/effect order, import visibility and registry changes, open/dynamic selection, cross-module recursion, and evidence revocation remain explicit. The initial acyclic-import restriction is not lifted merely by introducing summaries. No summary is a substitute for checking imported authority.

This is an alternative implementation granularity for existing reuse requirements, not a new mandatory artifact or separate-compilation promise.

### E2. Phase-local reproducers and reducers

A bounded reproducer may record the exact predecessor input/schema, necessary dependency closure, configuration, toolchain/source identity, failing phase/checker, and specific failure predicate. It must not leak private source externally without user authority.

Serialized raw input is untrusted diagnostic data and must cross the appropriate validation boundary. A reproducer cannot expose a raw constructor for a sealed phase proof. Reduction must preserve the original failure predicate and its relevant resource/semantic conditions; turning a budget failure into a parser error is not successful reduction.

Capture should be opt-in or bounded and must not perturb semantic results, bypass accounting, or replace the original failure with a secondary logging crash. No automatic instrumentation, files, hooks, uploads, or reducer implementation is authorized by this draft.

### E3. Review order

Verify the bounded Draft.5 package corrections and its regenerated version-matched profile/gate, digest and migration inventories, then resolve the concrete adoption and derived-contract decisions. Appendix D's closed document findings need not be re-litigated without concrete contrary evidence. Native sharing, module summaries, and reproducers remain optional experiments. Do not add another mandatory architecture layer merely because this appendix describes it.

## Appendix F. Draft.4 bounded reconciliation ledger

This ledger is explanatory. Normative force remains in the named requirements; this appendix does not duplicate their digests or certify implementation.

| Topic | Requirement routing | Disposition |
|---|---|---|
| Repository provenance versus relevant execution closure | AUTH-002, DIAG-004 | Separate identities; clean Git is not complete build input evidence. |
| Versioned requirement parsing | AUTH-005 | Bind strict loom-requirement-sections-v2 grammar; preserve legacy manifests. |
| Resource policies and artifact identity | MOD-005, GEN-004, EFFECT-003, COST-001 | Bind by semantic/admission/operational role, not label. |
| New physical observable failure | EFFECT-003 | Reject outside contract; source correspondence plus fresh audits before a semantic alternative. |
| Callable capability dimensions and obligation meaning | FN-002, EFFECT-009 | Logical layered schema; proof witness belongs in authorization. |
| Direct validators | CHECK-003 | No fictional certificate; exact sealed input and checked property remain required. |
| Metric applicability and empirical thresholds | COST-001/002/003 | Established zero, unavailable and inapplicable are distinct; required metrics stay mandatory. |
| Store liveness | STORE-001 | No dangling authority through eviction; rematerialization is optional and checked. |
| Foundation differential evidence | LIR-006, CONF-004 | Completed validated interpreter/JIT cases; no universal-proof overclaim. |
| Durable normative text | §0.5, Rational/AOT/analysis and EVOL-003 | Move temporary checkpoint facts to status; preserve exact schema/stop boundaries. |
| Interruption and receipts | PIPE-018, CHECK-007, COST-002 | Handled failure records evidence; catastrophic missing receipt blocks attempt-completion claims. |
| Adoption bookkeeping | EVOL-003 | Owner-bound documentary payload then commit/tag attestation; not a semantic artifact. |

All 185 IDs are preserved. The new target and companion versions are proposed, while prior Draft.3 files and installed v0.3.2 authority remain unchanged. No implementation phase is advanced by this ledger.

## Appendix G. Draft.5 package corrections and owning-contract questions

- Current inventory is generated once and checked against the TSV; IDs remain stable, but changed interpretation still requires review.
- Public local static algebra and accepted evidence precede generic consumers; global/imported authority is not dragged forward.
- A gate graph establishes scheduling prerequisites only. Actual acceptance additionally needs the exit contract, activated profile/variant evidence and exact scope-bound owner decision.
- Rational remains a Pure-Loom named normalized carrier requiring its local AVS/static-model support, not a privileged two-integer intrinsic.
- The review evidence includes exact changed verifier/test sources and focused execution evidence. Document verification, generator tests, compiler conformance and owner adoption remain different claims.

### Questions retained for owning contracts

**Borrow return versus escape:** EFFECT-006 permits exact lifetime/escape authority or promotion; AVS-008 and REP-005 impose promotion-only restrictions in their initial physical profiles. These restrictions are not broadened here. A future profile may distinguish a caller-rooted borrowed return from a borrow outliving its ultimate root, but must state exact root/region relationships, capability rules and rejection tests. “Crosses a function boundary” alone is not proof of outliving a root, and “returned successfully” cannot validate a callee-local borrow.

**Standalone AOT runtime link:** a future scoped contract may split W6-AOT's dependency on the broad W5-RT gate into exact baseline-derived entry/symbol/data/relocation/ABI/status/cleanup/artifact-lifetime support, with extensions only when used. Current JIT support does not establish standalone linking. The existing conservative dependency remains until that choice is approved; this is not backend authorization.

**Scheduling choices:** W3-ID and W7-FCON retain their W2-PREVIEW sequencing edges as owner-selected roadmap order, not as claims that completing every public release test is mathematically necessary to represent a recursive declaration or constructor parameter.

### Scope decision record

The owner approved local static algebra as Public Language scope and runtime-selected dictionaries as a preserved separately gated capability in `d809117f-6704-4854-a8ce-cb0811f22cc4/pasted-text.txt`. This authorizes this proposal/package correction only, not final owner adoption or compiler implementation. All affected combined requirements retain both static and dynamic behavior with explicit different triggers.
