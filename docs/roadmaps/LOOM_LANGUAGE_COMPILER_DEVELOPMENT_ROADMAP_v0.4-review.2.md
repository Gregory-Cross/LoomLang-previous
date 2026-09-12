# Loom Language and Compiler Development Roadmap

**Version:** 0.4-review.2
**Date:** 2026-09-07
**Status:** PROPOSED SUCCESSOR REVIEW CANDIDATE — no prototype or implementation permission
**Target:** `docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md`
**Target SHA-256:** `bcff14deaec6fe81cd6391e0d2369a2576c1b65b988787bdcf1e909be4fbc66b`
**Gate registry:** `docs/roadmaps/LOOM_DEVELOPMENT_GATE_REGISTRY_v0.4-review.2.tsv`
**Profile map:** `docs/spec/LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.4-review.2.tsv`
**Digest manifest:** `docs/spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v0.5.0-review.2.tsv`
**Focused candidate:** `docs/compiler/LOOM_SORTS_AND_PARTIAL_THEORIES_v0.1.1-review.1.md`
**Preserved baseline restoration matrix:** `docs/roadmaps/LOOM_PRIMITIVE_RESTORATION_MATRIX_v0.2-draft.3.md`

## 1. Authority and limits

This is a review successor to the owner-adopted Draft.5/roadmap v0.3-draft.3 package. The exact prior owner decision, Batch A payload and earlier documents remain unchanged. It records proposed Sorts semantic amendments and validation work, not installed authority, prototype permission, frozen-contract changes, R1 resolution, I3, commit/tag or target/backend reopening. Approval of prose and acceptance of soundness/implementation evidence are separate decisions.

Within this coordinated review set, the proposed target—not the roadmap—defines the proposed meaning. Until explicit adoption, Draft.5 remains the selected planning authority in its exact owner-approved scope. This roadmap selects dependency gates and proposed work packages. Its registry and profile map are a coordinated proposal, not implementation evidence. Gate names denote obligations, not completed transitions. Missing applicability knowledge blocks the affected claim; it never authorizes omission.

Default development priority remains Waves 0–7. Unlike the older blanket sequence, already established foundations are revalidated rather than rebuilt, Foundation can release after the real Wave-1 chain, and optional mechanisms are separate bounded experiments. Dependencies record scheduling constraints, which may be technical prerequisites, owner-selected development order or release-readiness order. They are not a claim that every numerically earlier wave is technically necessary. W4-CONF starts before the first release; Rational arithmetic does not wait for textual String APIs; a recursion-scheme subprofile does not block unrelated numerics. No parallel implementation or scope expansion is authorized by these planning distinctions.

## 2. Current checkpoint: evidence, not fresh conformance

Preserved Draft.5 source checkpoint (not a new production conformance census): `C:\Users\gregg\Loom-release-repair`.
Observed HEAD: `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`.
Branch: `codex/w1-cm-t-r2`. Pre-existing dirty R1/tooling files are part of the effective source, not represented by HEAD alone.

The current `src/compiler/pipeline.rs` ordinary path calls EffectAudit and returns `UsageLinearityAuditUnavailable`. The backend-regression lowering path is cfg(test). The frozen I2-P-A contract permits only a private production-shaped V5 candidate. Production V4 and the V4-bound final EffectAudit remain the current boundary.

| Area | Evidence classification for planning | Next action |
|---|---|---|
| MG1–MG4 integration | Existing workspace substrate and import contract; not a claim all future generic/recursive schemas exist | Revalidate source/tests and schema coverage; no repeat merge without actual missing commits |
| Semantic signatures / CM V4 / final EffectAudit | Source/contract authority exists; not a newly executed matrix | Preserve accepted designs and map changed target interpretation to exact tests |
| Private I1/I2A/I2B and I2-P-A | Private authority and active dirty repair, not public V5 | Finish existing R1 scope, then separately authorized atomic cutover sequence |
| UsageLinearity | Ordinary pipeline explicitly stops because it is unavailable | Implement only after its required CM/EA authority is ready |
| Managed vectors, LIR and native tests | Valuable lower-level/regression support | Reconnect through mandatory semantic gates; no test-only shortcut |
| Generics, full finite-AVS language, fold, global Lean bridge, full AOT | No new completion claim made by this task | Separate source-to-execution profile work |

No Rust/compiler matrix was run to prepare this roadmap. All historical completion reports retain their exact scope; none is automatically upgraded to conformance against the new target. A fresh source-bound census is required before future implementation, but this draft does not require creating or renaming another worktree.

## 3. Immediate sequence and capacity boundary

1. Review this new target/roadmap/Sorts set and its version-matched inventories while preserving the exact adopted Draft.5 package, owner decision, Git index and dirty work. Document checks do not install routing or complete an adoption package.
2. On the Sorts lane, an owner decision may authorize bounded design validation, not semantic adoption. Accept the applicable formal/reference results and semantic component dispositions; prepare exact coordinated Charter/Kernel/schema and derived-contract/prior-evidence migration payloads; close this successor's A0-IMPACT; then obtain the distinct A0-ADOPT decision. Install routing only through the existing A0-ADOPT → W0-A → W0-B path. Unaccepted required lemmas block this sequence; no prototype/compiler action is authorized by this document.
3. Complete R1 under its existing instrumentation-only exception. Do not insert a storage/certificate redesign into that repair.
4. Diagnose current capacity before representation-dependent migration work. Bind effective source and actual workload dimensions; do not infer asymptotic claims from owner count alone.
5. After separate owner authorization, stage I2-P/I3 production migration atomically. V5 cannot become the sole production topology while EffectAudit only accepts V4.
6. Implement genuine UsageLinearity, then target binding, checked O0, physical obligation validation, canonical JIT reconnection, and the Foundation suite.
7. After accepted applicable design-validation results, semantic adoption/routing, approved component/migration dispositions and a bounded W2 implementation authorization, continue `W2-ID → W2-ALG → W2-GEN`, then parallel W2-AVS/W2-VF, W2-STDLIB and W2-PREVIEW. No Sorts/prototype prerequisite is added to R1-CLOSE or Foundation; later profiles and optional experiments retain their scope.

The Sorts investigation in step 2 and the existing R1/W1 work in steps 3–6 are separate authority lanes, not newly imposed sequential dependencies. R1/W1 may continue under existing exact authority while this successor remains unadopted; this document does not itself authorize either implementation. Semantic selection precedes W2-ID. Capacity-sensitive representation choices consume applicable A0-CAPACITY evidence afterward, or remain DEFER and block only their affected implementation. Neither A0-IMPACT nor semantic adoption requires completing W2 or downstream A0-CAPACITY.

An internal safety cutover must enumerate pre/post exposed operations and admitted workloads, include existing source-to-audit workloads, and pass meaningful absolute bounds plus predecessor non-regression. A public/widened workload needs its declared cold-capacity suite. Every outstanding capacity decision names an owner, required evidence, and next blocked transition. A closed backend is not itself a capacity waiver.

## 4. Gate registry and acceptance rules

The companion TSV is a machine-readable scheduling catalog, not a complete acceptance algorithm. A `prerequisites` list is conjunctive for scheduling; satisfying all ancestors authorizes neither execution nor acceptance. Each exit contract, activated variant/evidence requirement and scope-bound owner decision still applies. `none` means no gate edge, not absence of authority or owner approval. Conditional/subprofile gates activate only when the corresponding mechanism or claim is enabled. W7-RECURSION's generic variants additionally depend on W7-FCON. W1-NATIVE uses W1-O0 or an equally checked transformed outcome; O0 remains the required honest fallback.

The profile map's `evidence_gates` lists checkpoints at which a requirement must be reconsidered for an enabled claim. It is not a demand that every listed release profile be implemented simultaneously. Applicability and trigger columns select the claim; registry scheduling prerequisites then apply conjunctively. Completion records bind gate ID, selected profile/workload scope, relevant inputs/dependencies, policy/threshold identity and applicable evidence/owner decision; they are never permanent unscoped passed Booleans. Unresolved applicability blocks that claim rather than silently dropping a gate.

The following table is the readable rendering of that exact registry:

| Gate | Prerequisites | Kind | Exit contract |
|---|---|---|---|
| A0-PACKAGE | none | DOCUMENT | Reproduce exact successor target, focused Sorts candidate, roadmap/registry/profile/digests and change/interpretation inventory; preserve prior packages; documentary verification grants no prototype or implementation authority. |
| A0-IMPACT | A0-PACKAGE | DOCUMENT | For this foundational successor, accept applicable formal/reference semantic-validation results, fix selected rules and semantic component dispositions, reconcile exact Charter/Kernel/schema/storage and derived-contract successors, and complete prior-evidence migration dispositions; a plan alone cannot close this gate. Pin measurement obligations without requiring completion of downstream A0-CAPACITY; capacity-dependent implementation choices may remain DEFER. |
| A0-CAPACITY | A0-IMPACT | DIAGNOSIS | Pin applicable input/work/storage/charged-budget metrics and role-based policy identities before representation-dependent migration; preregister deterministic bounds and empirical methods separately. |
| A0-ADOPT | A0-PACKAGE;A0-IMPACT | OWNER_DECISION | Adopt one exact regenerated target/roadmap/profile/digest plus coordinated Charter/Kernel/schema/derived-contract and evidence-migration payload matching accepted foundational validation results; bind unresolved conditional capabilities and deferred implementation choices. Design-direction approval is not semantic adoption. Preserve owner-payload/containing-commit attestation separation; no blanket implementation permission. |
| R1-CLOSE | none | EXISTING_LANE | Complete bounded private I2-P-A R1 under its frozen instrumentation exception and exact review gates; no semantic redesign. |
| W0-A | A0-ADOPT | BASELINE_REVALIDATION | Verify current integration checkout, source/index identity and provenance; do not recreate worktrees or remerge already integrated MG by default. |
| W0-B | W0-A | BASELINE_REVALIDATION | Install adopted version routing only after approval; preserve prior manifests and explicitly migrate conformance evidence. |
| W0-C | W0-B | BASELINE_REVALIDATION | Revalidate isolated MG1–MG4 identity substrate and actual schemas; no global compiler resolution or generic-language claim. |
| W0-RT0 | W0-B | BASELINE_REVALIDATION | Revalidate runtime ABI, threading, status, result publication, caller/artifact cleanup and primitive identity bindings. |
| W0-D | W0-RT0 | BASELINE_REVALIDATION | Revalidate checked/wrapping/saturating exact operations, ordered failures and evidence restrictions across supported tiers. |
| W0-E | W0-C;W0-D | BASELINE_REVALIDATION | Inventory canonical interpreter and existing lower-level backend tests; preserve ordinary UsageLinearity stop until W1 gates. |
| W1-SIG | W0-E | BASELINE_REVALIDATION | Revalidate sealed reachable-role signature authority; environment-bearing omissions follow actual downstream contract, never fabricate scalar placeholders. |
| W1-CM | W1-SIG | BASELINE_REVALIDATION | Revalidate production V4 topology and traversal-kind SCCs; retain private source/protocol/construction/occurrence identity layers. |
| W1-EA | W1-CM | BASELINE_REVALIDATION | Revalidate final ordered effects/failure/resource authority, endpoint semantics, finite recursion and exact source/behavior distinction. |
| W1-CM-V5 | R1-CLOSE;W1-EA;A0-CAPACITY | ATOMIC_MIGRATION | Use separately authorized I2-P/I3 stages; V5 publication and EffectAudit predecessor migration cut over atomically, or production remains V4; pass selected internal capacity envelope. |
| W1-UL | W1-CM-V5 | IMPLEMENTATION | Implement real semantic usage/linearity, immutable lineage obligations, path states, transitive borrow roots, callable guarantees, and exact exit/recurrence checks. |
| W1-TARGET | W1-UL;W0-RT0 | IMPLEMENTATION | Bind exact preselected target/runtime/semantic policy after semantic admissibility; no target substitution or early physical authority. |
| W1-O0 | W1-TARGET | IMPLEMENTATION | Publish checked OriginalRetained through the canonical optimizer boundary without fictitious transformation proof or skipped audits. |
| W1-OPT | W1-TARGET;A0-CAPACITY | CONDITIONAL | For applied rewrites require valid candidate audits AND independently checked source-to-candidate correspondence; no-op pre-audit normalizer remains valid. |
| W1-NATIVE | W1-O0;W0-E | IMPLEMENTATION | Reopen canonical representation/ownership/SSA/LIR validation/legalization/JIT only after semantic gates; carry obligations through physical discharge and host lifetime boundaries. |
| W1-INTEGRATION | W1-NATIVE | INTEGRATION | Prove consuming sealed phase order for every admitted profile path; preserve lower-level tests without treating test-only backends as production proof. |
| W1-FND | W1-INTEGRATION;A0-CAPACITY | RELEASE_CLAIM | Owner-pinned subset/suite and completed validated-LIR-interpreter/JIT outcome/status/ownership/cleanup agreement; exact minimum/exceptions and cold thresholds frozen before selection; no universal-equivalence claim. |
| W1-OPT-DEMO | W1-INTEGRATION;W1-OPT | RELEASE_CLAIM | Show an actually transformed source vertical with correspondence and candidate evidence; optional for first runnable foundation release. |
| W2-ID | W1-INTEGRATION;W0-C | IMPLEMENTATION | Consume approved per-component RETAIN/ADAPT/REPLACE/DEFER dispositions and resolve every deferred choice needed by this implementation; implement/version-bind selected program-local source/AVS/generic plus theory/sort/symbol/context/proposition/domain/map/model declaration, presentation and bound-reference identities. Preserve historical domains and result/evidence separation. Establishes no model satisfaction, exact-domain validity, map soundness, evidence eligibility, executable authority, global resolution or layout identity. |
| W2-ALG | W2-ID | IMPLEMENTATION | Implement the named local-static-algebra execution contract only after accepted formal core, applicable logic/certification soundness, independent reference crucibles and selected BoundedTheoryInclusionV1 inclusion/reduct results. Require exact law/domain certification, noncircular admission, deterministic capability-specific selection and safe erasure. General GuardedTermMapV1 soundness is conditional on admitted/relied-upon behavior; unsupported domain cycles reject. No global lookup, dictionaries or solver required. |
| W2-GEN | W2-ALG | IMPLEMENTATION | Rank-1 exact substitutions preserve bound sort/model projections, domain assumptions/preconditions and evidence applicability through transactional knot-tying and atomic publication; same-key reservations and different-key rejection remain; executable correspondence respects effect/failure/resource/usage authority; dictionary requests separately gated. |
| W2-VF | W2-GEN | IMPLEMENTATION | Source Vector construction/map and borrowed left fold; call-entry consumes accumulator atomically, callee failure discharges it, driver never double-cleans. |
| W2-AVS | W2-GEN | IMPLEMENTATION | Named finite AVSs, exhaustive constructor patterns, semantic Case regions, arm-entry ownership commit, borrowed ultimate roots and nonsemantic-byte opacity. |
| W2-STDLIB | W2-AVS;W2-VF | IMPLEMENTATION | Pair/Triple, Either, Option, Result and concrete Vector operations as source libraries; acquisition versus callback invocation including zero/failing traversals. |
| W2-PREVIEW | W2-STDLIB;W1-FND;A0-CAPACITY | RELEASE_CLAIM | Full Public Language verticals include bounded source Semigroup-to-Monoid inclusion/reduct and a nontrivial partial-domain model: statically proven call specializes, erases evidence and executes; false and not-established domains reject distinctly. Require exact migration and claim-scoped capacity/conformance. General guarded maps, arbitrary cyclic automation and dynamic dictionaries remain conditional. |
| W3-ID | W2-PREVIEW | IMPLEMENTATION | Canonical recursive declaration groups, exact constructor polynomial/positions and elimination schema; no layout-derived recursion identity. |
| W3-LIST-REP | W3-ID | IMPLEMENTATION | Guarded monotone recursive capability solver and linear-tail List representation/drop; transfer tail before node destruction, stack-safe, no mandatory pointer nulling. |
| W3-LIST-LIB | W3-LIST-REP | IMPLEMENTATION | Exact List map/filter/fold/append/reverse/head/tail contracts, failure and usage tests; source library identities, not new opcode families. |
| W3-BRANCH | W3-LIST-LIB | DECISION | Approve no-fail branching destruction strategy before support; potentially allocating worklist without failure semantics rejects. |
| W4-MG-BRIDGE | W2-ALG;W1-INTEGRATION | IMPLEMENTATION | Global snapshot/overlay resolution and imported models/evidence; separate from local static algebra and local dynamic dictionaries; no physical state in MasterGraph. |
| W4-DYN | W2-ALG;W1-INTEGRATION | CONDITIONAL | Dynamic Model Capability: explicit request/admission, semantic interface, callable methods, construction/publication, borrowing, promotion/escape, failure cleanup/destruction and source vertical; no global/Lean dependency unless used. |
| W4-LI1 | W4-MG-BRIDGE | IMPLEMENTATION | Offline lossless Lean normalized IR with pinned environment and exact total universe substitution; explicit logical-profile/inhabitation/definedness bridges or rejection; no live Lean dependency of loomc. |
| W4-LI2 | W4-LI1 | IMPLEMENTATION | Controlled universe-polymorphic Semigroup import, field-total disposition, atomic transaction, compiler bridge. |
| W4-LI3 | W4-LI2 | IMPLEMENTATION | Controlled Monoid import with exact inherited origins, coherent extensions/reducts and checked evidence. |
| W4-LI4 | W4-LI3 | IMPLEMENTATION | Pinned real Mathlib Semigroup reality check, no blanket Level_0 grounding or implicit Lean model choice. |
| W4-LI5 | W4-LI4 | IMPLEMENTATION | Pinned Mathlib Monoid reality check; broader dependent/quotient/inductive work separately scoped. |
| W4-CONF | W0-B | CROSS_CUTTING | Cross-cutting claim-scoped conformance readiness begins before each release; independently checked fixtures and evidence bind exact source/profile/policy and owner decisions; Sorts reference/research probes cannot substitute for required source-to-execution verticals. |
| W5-RT | W0-RT0;W1-INTEGRATION | IMPLEMENTATION | Version runtime extensions, FFI ownership/status/noescape/reentrancy, canonical externalization and host lifetimes; no universal runtime value. |
| W5-STRING | W5-RT | IMPLEMENTATION | Managed UTF-8 String and scalar Char, exact encoding/equality/status, no implicit normalization or NUL convention. |
| W5-RAT | W2-AVS;W2-ALG | IMPLEMENTATION | Pure-Loom named normalized Rational carrier with local static Eq/Ord support, exact construction/compare/negate/add/sub/mul/div and failures; Show/Parse waits for String; no privileged intrinsic shortcut or global dependency. |
| W6-AOT | W1-INTEGRATION;W5-RT | IMPLEMENTATION | BackendLegalLirModule to standalone native artifact with exact ABI/status/cleanup; share validated contracts, not mandatory identical JIT/AOT bytes; explicit unsupported until passing. |
| W7-FCON | W2-PREVIEW;W4-MG-BRIDGE | EXTENDED_PROFILE | Fixed-arity constructor parameters and exact Functor1/Foldable1/Monad1 theory/model specialization; no inference from shape. |
| W7-RECURSION | W3-LIST-LIB | SEPARATE_SUBPROFILE | Pin per-scheme cata/ana/hylo/para/apo disposition, mandatory subset, carriers, termination/productivity and usage; generic F<_> variants also require W7-FCON. |
| W7-BRANCH | W3-BRANCH | EXTENDED_PROFILE | Implement approved no-fail branching AVS destruction; cyclic runtime values require separate tracing/construction/equality contract. |
| W7-COLLECTIONS | W2-PREVIEW | EXTENDED_PROFILE | Map/Set and other persistent collections under exact equality/order/model and sharing contracts; not automatically blocked on branching AVS support. |
| W7-REAL | W5-RAT | EXTENDED_PROFILE | Continued-fraction Real/approximation/productivity/error evidence and explicit resource policy; no floating-point substitute. |
| W7-BODY | W1-INTEGRATION | CONDITIONAL | Only after measured code-size pressure, prove backend-legal body equivalence without merging semantic specializations. |
| W7-REGION | W1-INTEGRATION | CONDITIONAL | Only after measured need, prove construction rollback/finalization/adoption/lifetimes and resource-failure correspondence. |
| W7-NEVER | W1-UL | EXTENDED_PROFILE | Initial object/elimination and witnessed unreachable/no-runtime-representation contract; earlier implementation allowed only by explicit scope. |
| M-STORE | A0-CAPACITY | CONDITIONAL | Only after measurement, test immutable sharing/versioned compact encoding with exact identity and phase boundaries; protect active backing/borrows and safely resolve published references across any eviction. |
| M-CHECK | A0-CAPACITY | CONDITIONAL | One analysis-specific checking experiment with complete inputs and honest precision; direct validators need no fictional certificate; compare whole cost and test independent roles where present. |
| M-BUDGET | A0-CAPACITY | CONDITIONAL | If selected, budget operations by role and applicable logical/work/storage/charged metrics; distinguish actual zero, unavailable and inapplicable without waiving required gates; include comparisons and handled failure/drop. |
| M-REUSE | A0-CAPACITY | CONDITIONAL | Validate exact positive/negative/conditional dependencies, cyclic deletion grounding and cold/warm equivalence; module summaries may precede general query engine. |
| M-REFINE | W1-UL;A0-CAPACITY | CONDITIONAL | Occurrence-local refinement only where admissible; stable boundary, sound precision order, budgets and fresh validation, not global identity rewriting. |

### Claim-scoped acceptance examples

The focused document verifier checks these **necessary** distinctions. It does not decide complete conformance, replace owning contracts, or grant approval:

| Claim and submitted evidence | Required disposition |
| --- | --- |
| Foundation has every scheduling ancestor but no conformance record | Reject the claim; ancestors do not satisfy exits. |
| Public Language reuses an internal-capacity result with a different workload/profile/policy binding | Reject the capacity evidence for this claim. |
| Public Language lacks local static-algebra evidence | Reject the claim. |
| Public Language has valid static-algebra evidence and does not claim dynamic dictionaries | Do not invent a dynamic/global prerequisite; all other Public exits still apply. |
| A dynamic-model capability is claimed without complete admission/lifecycle evidence | Reject the claim. |
| A generic recursion-scheme claim lacks W7-FCON evidence | Reject the claim. |
| A concrete recursion scheme has no generic-constructor claim | Do not require W7-FCON merely because the implementation uses recursion. |

Every evidence item binds the selected claim/profile, workload, consumed input/dependency identities, policy/threshold, and applicable owner-decision identity. Capacity, conformance and approval remain separate records. A successful necessary-condition check is not an owner decision.

## 5. Wave-1 obligations that cannot be weakened

- Pre-audit normalization is optional and may be a no-op. If used, only predecessor-available structural roles authorize its rule set; compare the complete operational skeleton and preserve ordered subterms, scope and relevant lifetime/publication boundaries. Future UL results cannot authorize earlier rewrites.
- Callable declaration protocol, semantic protocol content, construction-local captures, occurrence requirements, and candidate meets remain separate. A construction satisfies every exposed guarantee; weaker interfaces require validation or rejection. Invocation-lifetime and returned-borrow lifetime proofs are distinct.
- CM V5 and EffectAudit migration use the frozen exact source/behavior/local-slice authority with independent reconstruction. Capacity proposals cannot redefine frozen bytes or blockers.
- EffectAudit's ordered operational equations, reachability, nonreturning refinement, endpoint-aware summaries and exact identity partition remain controlling; aggregate summaries are not permission to erase ordered behavior.
- UL emits immutable lineage-bound obligations plus path-state transitions. Validate finite recurrence safety, normal/recoverable exit discharge, ultimate borrow roots and predecessor-sensitive joins. Do not infer eventual consumption from finite safety or count raw Release as protocol completion.
- Option/Vector/Iterate distinguish callback acquisition from invocation. Zero callbacks or a failing prefix cannot erase an acquired callback obligation.
- Target/ABI/physical ownership remain downstream. O0 cannot bypass UL. Applied transformations require valid candidate reports and independent preservation correspondence.
- LIR validation preserves required authorized discharge; checked replacement/elimination may change instructions but cannot erase a still-required obligation.
- Observer fuel yields incomplete observation, not a Loom failure or divergence proof. Actual observed prefix mismatches remain useful negative evidence.

## 6. Sorts design-validation work within existing gates

The focused Sorts v0.1.1-review.1 candidate is ready for bounded design validation. Its plan alone does not close A0-IMPACT for this foundational successor. Actual accepted results and the coordinated Charter/Kernel/schema and migration payload are required before semantic adoption; approved affected component dispositions are required before W2-ID implementation. This work creates no new permanent gate. A separately authorized isolated validation task can produce evidence without claiming W2 implementation or using future adopted rules as already trusted production authority.

| Work package | Required result before affected implementation selection |
|---|---|
| Formal core | Exact admitted syntax/judgments for contexts, terms, strict definedness/equality, relation atoms, Horn sequents, domains, substitution, model satisfaction and builtin Unit |
| Logic soundness | Rule-by-rule semantic argument, partial-substitution lemma and structural context rules, with empty-carrier and exact-domain hypotheses explicit |
| Mandatory inclusion soundness | BoundedTheoryInclusionV1 formation, exact inherited origins, law/domain preservation, child-model-to-parent reduct and any admitted composition/coherence behavior |
| Conditional general-map soundness | Full GuardedTermMapV1 term/formula/sequent preservation and composition only for selected/admitted or internally relied-upon general-map behavior; not automatically a preview prerequisite |
| Certification boundary | Checked finite dependency DAG and independently justified model satisfaction; no transitive self-certification |
| Tiny reference checker | Isolated executable semantics/checker and source-bound receipts; finite exhaustive model oracle is independent test/counterexample evidence, not a general soundness proof; no compiler integration, source syntax, optimizer, global publication or solver service |
| Adversarial cases | Execute every applicable mandatory focused fixture independently of producer bookkeeping, including cycles/guards/context attacks and handled interruption; general-map/diamond cases are conditional on selected capability |
| Comparative result | Recovered kernel, partial-Horn candidate and restricted dependent alternative: approved per-component RETAIN/ADAPT/REPLACE/DEFER, exact semantic result, required proof, preserved identity domain and migration consequence; bounded experiment observations are not completion of A0-CAPACITY; defer unresolved capacity-sensitive implementation choices |
| Migration entry | Prepare exact coordinated Charter/Kernel/schema/storage successor texts and derived-contract/prior-evidence dispositions; approve this payload at semantic adoption; name later executable contracts and required source-to-execution tests |

An obligation matrix binds every required theorem/rule/fixture to an exact selected profile, hypothesis/trust closure, result and reviewer disposition. Missing mandatory proof cannot be offset by optional results or finite tests. A counterexample may require a bounded revision to the affected candidate clauses before adoption. Acceptance does not promise that future review can never reveal a defect. The design-validation result can be rejected or incomplete; neither outcome silently chooses weaker semantics.

Logic soundness, translation soundness and compiler-realization correspondence remain distinct. No formal native proof is required of the isolated reference task; neither a Horn proof nor a map proof authorizes changed runtime effects, failure, duplication, cleanup or resource behavior. Later executable admission must prove the applicable operational correspondence at its actual compiler boundary.

Hard semantic gates precede performance ranking. Failing required definedness/soundness or changing a fixed optimization instance cannot be excused by speed. For surviving candidates compare trusted surface, canonical growth, checker time, logical/work/storage/charged metrics, diagnostics and migration costs under preregistered bounds. Tests/proofs not completed remain explicitly unestablished.

Cyclic domain declarations may remain finite constraints. Initial AcyclicDomainDependenciesV1 rejects unsupported cycles only on the automatic-domain path; an explicitly admitted finite-proof/model path is not globally rejected merely because constraints are cyclic. No least/greatest fixed point is silently inferred.

The tiny checker and fixed-instance reformulation probe are design-validation evidence, not public compiler features. General guarded maps, dependent syntax and arbitrary cyclic-domain automation remain separately admitted; no unclaimed solver is added to Public Language.

### 6.1 Later-wave contracts preserved and sharpened

Wave 2 preserves the exact dependency graph. W2-ID consumes approved component dispositions and implements/version-binds the selected theory/member/context/proposition/domain/map/model declaration and bound-reference identity slice alongside existing AVS/generic duties. It proves no satisfaction, domain validity, map soundness, evidence eligibility or executable authority. W2-ALG owns those applicable admissions, sorted formation, complete interpretations and deterministic local selection through LOCAL_STATIC_ALGEBRA_AND_THEORY_INTERPRETATION_SPEC.md. W2-GEN carries exact model-sort/domain preconditions through specialization and erasure. The broader proposition ontology is not replaced by Horn-only storage. The initial bounded inclusion profile requires named single-parent Semigroup-to-Monoid inclusion, inherited origins, law/domain preservation and parent reduct. Unsupported multiple-parent/diamond graphs reject; a later explicitly admitted diamond profile must validate exact composed mappings. General guarded translations remain conditional.

Wave 2 keeps exact rank-1 substitution, distinct semantic specialization/authorization/artifact identities, recursive-group reservation and atomic publication, and no placeholder escape. Two proofs of one selected meaning need not change specialization; a different selected operation/model does. Fold call entry is the atomic accumulator-transfer boundary, and callee failure owns the discharge. Finite patterns transfer the selected arm's obligations atomically; inactive storage and padding remain opaque.

Wave 3 retains semantic recursive schema identity independently of representation; linear-tail drop rotates ownership without mandatory pointer nulling. A guarded monotone recursive capability solver is a separate executable milestone. Branching/cyclic runtime support cannot borrow authority from the List profile.

Wave 4 keeps the Dynamic Model Capability as an independent later gate: W4-DYN requires complete dictionary admission/lifecycle and explicit rejection when disabled. It does not require global lookup/Lean unless its implementation uses those authorities. Ordinary closures, indirect calls and callbacks are not deferred.

Wave 4 retains offline lossless Lean import and total exact universe substitution. MasterGraph stores semantic authority, not layout, pointer, target or ownership IDs. Model selection and evidence authorization remain separately bound. Controlled Semigroup/Monoid precede pinned Mathlib reality checks; broad imports are not implicit.

Wave 5 requires exact managed UTF-8/Char and canonical Rational basic arithmetic. W5-RAT retains a Pure-Loom named normalized AVS with local static Eq/Ord models and therefore depends on W2-AVS/W2-ALG, not all Public Language release readiness or global integration. Arithmetic still does not wait for String. Runtime extensions explicitly preserve or version ABI/threading/status/ownership behavior. Raw-byte externalization initializes or omits nonsemantic bytes. Noescape interior-pointer lowering requires actual lifetime, addressability, alignment and callee protocol proof.

Wave 6 retains AOT as a real target or explicit unsupported outcome. Share validated native contracts before inventing another representation. JIT/AOT bytes may differ with execution mode; semantic/status/ownership differential evidence is required.

Wave 7 preserves each recursion scheme individually, continued-fraction Real, richer collections and selected physical optimizations. No universal floating representation, mandatory universal certificate engine, or broad historical backend restoration is introduced. MAE, SRE and LoomLab remain outside the ordinary compiler dependency graph.

## 7. Three release claims

**Foundation Executable Preview:** first runnable public target. Before choosing favorable tests, the owner freezes exact supported constructs, the minimum suite, justified departures, expected outcomes and cold/absolute bounds. Recommended cases: ordinary computation, managed captured callable, recoverable failure/cleanup, a real semantic usage rejection, and modest scaling. Every mandatory semantic/physical/backend gate remains. Completed declared cases must compare validated canonical LIR interpreter and JIT outcomes, plus applicable status and normalized ownership/cleanup observations. Stopped observations do not count as completed cases or prove full equivalence. General generics/dictionaries/recursive AVSs/AOT are not prerequisites unless advertised.

**Public Language Profile:** the complete local-static-algebra, rank-1 generic, finite AVS, source usage, concrete stdlib and direct/managed Vector map/fold verticals. Accepted local evidence is mandatory; arbitrary declared laws are not proofs. The enabled local theory/domain fragment needs its selected reference and source verticals, including bounded inclusion/reduct and the nontrivial partial-domain positive/compile-fail case in TARGET-CONF-003. General theory maps, arbitrary cyclic automation and a combinatorial solver are not automatic Public Language prerequisites. Runtime-selected dictionaries are separately gated by W4-DYN. Passing Foundation does not complete this profile.

**Certified Optimizer Demonstration:** an actually transformed source vertical with checked correspondence and valid candidate reports. It may use deterministic rules rather than heuristic search. It strengthens but does not block the first Foundation release.

Conformance infrastructure is cross-cutting. A missing phase, missing required test, zero-selected test set, stale source receipt, unknown applicability or unapproved threshold blocks the relevant claim. A test-only backend artifact is never a source-level release.

## 8. Optional mechanisms: one measured experiment at a time

M-STORE, M-CHECK, M-BUDGET, M-REUSE and M-REFINE are not new mandatory phases. Activate one only after a concrete diagnosis and reviewed experiment card names the problem, baseline, exact invariant, costs, rejection tests and rollback. Existing boundedness, collision rejection, dependency completeness and semantic correctness remain mandatory regardless of mechanism choice.

Distinguish logical content, physical retained storage, executed work and charged budget by metric applicability. Established zero, applicable-but-unavailable, and genuinely NotApplicable are different; neither missing label waives a required gate. Runtime-observable policy binds semantic meaning, deterministic admission/requested guarantees bind query/authorization, and operational limits bind execution provenance. Compare end-to-end costs including construction, checking, encoding, comparison and failure/drop paths. An SCC certificate need not outperform a linear SCC computation; a cached answer needs complete dependencies including absence and cyclic deletion support. A module-summary experiment may be preferable to a universal query engine.

## 9. Adoption and conformance migration

The new 185-row clause-delta inventory distinguishes text changes, inherited interpretation dependencies and retained text, conservatively marking all successor evidence REVALIDATION_REQUIRED. It is not a replacement for the adopted Batch A dispositions/assessment or a completed new adoption package. All 185 requirements receive explicit applicability and evidence gates. Changed/added requirements and controlling-clause changes cannot inherit old passing labels automatically. Conservative REVALIDATION_REQUIRED does not deny historical implementation; it withholds a new-version claim pending exact evidence transfer.

Before semantic adoption of this foundational successor, accept actual applicable formal/reference results and semantic component dispositions, prepare the exact coordinated Charter/Kernel/schema/storage successor texts, and complete the derived-contract/prior-evidence interpretation assessment; a validation plan alone is insufficient; audit empty-carrier/partiality assumptions in imported evidence and preserve old identity/decoder domains. Reference checker results do not transfer old certificates automatically. Resolve every BLOCKED_BY_DECISION item relevant to that decision, approve the derived-contract dispositions, validate reproducible package identities, and publish one explicit documentary authority selection. Its AdoptionRecord payload binds the exact package, owner decision, superseded authority and unresolved gates; a later attestation binds the payload digest to the containing commit/resolved tag. Do not require the payload to name its own future commit, and do not introduce a compiler semantic artifact for this bookkeeping. Do not overwrite the v0.3.2 digest algorithm/manifests, rewrite old receipts, or auto-edit frozen Rust/contracts. Complete implementation directives remain separate from adoption.

Repository-state provenance and complete relevant execution-input closure are separately bound; clean Git alone is not complete build evidence. Required empirical timing/memory gates pin samples, statistic/percentiles, method and tolerance, separately from deterministic admission ceilings. Catastrophic loss may prevent a receipt but never substitutes a completed result; mandatory receipt absence blocks that attempt's completion claim.

Numeric thresholds and future backend experiments may remain in owning derived contracts; their missing evidence must block their exact claim. They need not reopen umbrella architecture. This review reuses the unchanged versioned requirement parser; legacy digest bytes remain separately preserved.

## 10. Stop conditions and review request

Stop affected Sorts work for missing layer-specific soundness obligations, conclusion-guard hoisting, certification cycles, Horn-only domain storage, implicit cyclic-domain fixed points, or an alleged independent checker using the producer's answer as its oracle. Stop the relevant work if an operation lacks a closed invariant, semantic authority depends on physical IDs, resource work is counted only afterward, a capability can bypass a phase, preservation is replaced by re-audit alone, a frozen source boundary is reinterpreted, or a public claim lacks a pinned subset and tests. Return the concrete conflicting source/contract evidence, not a speculative new architecture.

Review this package for dependency mistakes, omitted requirement applicability, scope expansion, incorrect current-state claims, and evidence-transfer assumptions. The leading design direction need not be reopened speculatively, but concrete counterexamples or unsatisfied required soundness obligations can require an exact affected-clause revision before semantic adoption. No branch/tag/commit or production cutover is authorized by this roadmap.


## 11. Preserved Draft.5 correction and this review

The adopted Draft.5 predecessor made local static algebra required for Public Language while keeping runtime-selected dictionaries separately gated. It introduced W2-ALG and W4-DYN for those boundaries. This review preserves all 59 gate IDs, kinds and prerequisite lists; only selected exit contracts are refined. Rational's actual local prerequisites are explicit. The wave sequence remains; no compiler work, adoption or frozen contract amendment is authorized.

A narrower AOT runtime-link gate is an owning-contract option, not silently substituted for W5-RT now. Execution receipts must establish consumed input continuity; artifact records distinguish recipes from actual selected/output bindings; child/retry budgets compose under their parent. Their implementations remain separate work.
