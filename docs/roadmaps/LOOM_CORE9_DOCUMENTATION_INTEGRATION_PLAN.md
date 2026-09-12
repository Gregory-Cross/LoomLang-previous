# CORE9: recovering the mathematical vision into the specification

Planning recommendation, 2026-09-10. This document plans the next writing increment; it does not adopt new semantics, update compiler status, or authorize a production phase. CORE8 is the documentary starting point. The owner has skipped its separate review, not declared its contents accepted.

## 1. Recommendation

Make CORE9 a substantial **recovery-to-target integration increment**, not another catalogue of ideas and not a premature specification of an entire research engine. Write the positive capabilities into the reader's journey, give the consequential interfaces concrete proposed contracts, and reserve implementation commitments for the consumers that actually need them.

Keep the two books. Continue writing them from the governing target; do not first recreate a complete as-implemented language/compiler specification. The bounded implementation baseline and transition account already serve that different purpose. A reader should be able to understand where Loom is going without mistaking an attractive future mechanism for a compiler feature available today.

My strongest recommendations are:

1. **Make applicability and construction equally visible.** Explicit mathematical structure, recognition, restriction, abstraction, construction and checked reformulation are complementary ways to make an algorithm applicable. None should become the compulsory first step for all the others.
2. **Organize around useful questions and results, not historical subsystem names.** “Can this method solve this problem under these conditions?” is a better chapter spine than a tour of Classifier/ESF/Transformer modules. Preserve the names as lineage where useful.
3. **Capture difficult interfaces early; implement capabilities selectively.** Representation without execution, input-bound witnesses, conditional results, changed dependencies and accepted-result consumption can constrain later design. They deserve explicit treatment before the corresponding identities or APIs are frozen, even when their engines are years of possible work rather than current release prerequisites.
4. **Use one research companion, not a third normative book.** The books teach the capabilities and their existing semantic foundations. A linked companion develops unselected mechanisms, alternatives and experiments; the existing graph draft and LoomLab documents remain their specialist homes.
5. **Finish one coordinated CORE9 writing increment.** Use internal batches and focused checks, then one consolidated review. Do not ask for review after every chapter, build a new documentation bureaucracy, or postpone writing until every historical conversation has been mined.

The latest [capability priorities](../research/recovery/LOOM_RECOVERY_CAPABILITY_PRIORITIES_v0.1-review.1.md) contains **nine** families. Its grouping supersedes the earlier eight-family discussion for this plan. The [cumulative recovery ledger](../research/recovery/LOOM_RESEARCH_CONCEPT_RECOVERY_LEDGER_v0.1-draft.5.md) preserves historical assessments and 271 indexed RC identifiers, including aliases and strengthened versions—not 271 independent features. Neither input governs language semantics.

## 2. What the existing documents already give us

The [suite charter](../spec/drafts/specification-suite/README.md) establishes the right structure: one source corpus, two logical volumes, one owner for each definition, explicit rule lineage, and separate specification, baseline and review identities. CORE9 should use those mechanisms rather than replace them. Its present 14 chapters are a growing common core, not the complete target.

The [Foundation documentary route](../audits/LOOM_AUTHORITY_ROUTING_v0.5.0-foundation.1.json), not the age or `PROPOSED` banner of a constituent file, selects the current authority. Three particularly important commitments in the [target](../spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md) are already present:

- `TARGET-FN-006` positively retains cata/ana/hylo/para/apo with separate per-scheme tracking and an explicit extended subprofile. We need exposition and concrete contracts, not an ADR deciding whether recursion schemes are desirable.
- `TARGET-STDLIB-001` already prefers safe, efficient Pure-Loom implementations while retaining a native microkernel. Visible bodies and appropriate opaque realization contracts are complementary; this is not an instruction to replace working native code now.
- `TARGET-CHECK-008` already requires exact transformation correspondence and distinguishes fixed-instance feasibility, value, bounds, optimality and approximation. It supplies a receiving boundary for richer reasoning, not an implementation of SRE or a general solver.

Other foundations already exist: capability-specific model eligibility and explicit runtime-checked operations; immutable mathematical authority and local overlays; exact selected identities; incomplete answers; scoped reuse; and separate cost dimensions. The missing work is often a usable explanation or a particular admitted interface—not another general evidence framework.

The older [structure/relation account](../specifications/03_structure_relation.md), [SRE account](../specifications/09_sre.md) and [LoomLab account](../specifications/10_loomlab.md) help recover intent and an approachable question-first presentation. Their terminology and historical claims do not override the routed target. Borrow their concrete examples and explanatory progression only after checking assumptions; do not copy claims such as arbitrary embeddings granting all algorithms or a compiler computing Kolmogorov complexity.

There is also an existing [grounded LoomLab lane](../research/loomlab/00_grounded_scope.md), including [metrics and controlled experiments](../research/loomlab/03_metrics_and_experiments.md), [atomic execution](../research/loomlab/04_atomic_metric_executor.md) and [edge-knowledge/action metrics](../research/loomlab/05_edge_knowledge_and_action_metrics.md). It is a major input, not a blank space. Its historical experiment reports remain at their recorded scope; this planning pass does not rerun or certify them.

## 3. Where the material belongs

The following are proposed writing destinations. New filenames below are suggestions, not existing artifacts or adopted structure.

| Home | Responsibility in CORE9 | What stays elsewhere |
| --- | --- | --- |
| Language volume | Meaning of theories, interpretations, generic requirements, library operations and their observable contracts; worked future-capability previews clearly identified | Search policy, storage internals and a supposed implementation census |
| Compiler volume | How exact bindings, evidence, realizations, scoped facts and transformations establish an executable result; what must reach the next consumer | A mandatory architecture for every solver, checker or cache |
| Existing MG/SSG/PSG draft | Mathematical retention, session environment, program commitments, workspace cooperation and explicit publication | Runtime container layout and a new universal compiler IR |
| One new recovery-to-target design companion | Nine-family disposition, proposed missing interfaces, alternative mechanisms, discriminating experiments and decision triggers | A third adopted volume or duplicate definitions from the books |
| Existing LoomLab research documents | Experiment scope, metric acquisition, fixed mechanisms, discovery/evaluation separation and staged controller work | Ordinary compilation requirements |
| Existing transition account | The specific route from retained baseline/authority to these capabilities; links to existing decisions and owning work | Fresh implementation claims inferred from a chapter or historical report |

Create the companion as `docs/research/recovery/recovery-to-target-design.md` during CORE9. It should become the concise current interpretation of the supplied priorities, linking back to the immutable imported documents; do not rewrite the historical ledger. Keep proposal details out of marked governing rule blocks until an owning semantic decision exists. Existing normative ownership, however, should migrate into the books deliberately rather than leaving them permanently as an informal guide above the specification.

### The proposed reading expansion

Retain the current common-core progression through values, evaluation, callables, AVSs, effects, modules and operations. Then add three teaching units, normally three chapter pairs:

1. **Theories, models and interpretations** / **Establishing model authority**. What a presentation says, how an interpretation supplies meaning, why one carrier can support several models, how domains/laws/realizations differ, and how inclusion/reduct works.
2. **Generics and staged requirements** / **Specialization, scoped witnesses and erasure**. What is fixed at definition, instantiation or invocation; what a generic consumer assumes; what explicit runtime checking can establish; and which facts survive as compiler authority after proof erasure.
3. **Structural algorithms and library contracts** / **Checked transformation and result consumption**. How useful mathematical properties enable methods, how composition and summaries work, how an accepted candidate differs from a merely well-formed one, and how the chosen result reaches execution.

Suggested files are `language/theories-models-and-interpretations.md`, `language/generics-and-staged-requirements.md`, `language/structural-algorithms-and-library-contracts.md` and corresponding compiler companions. Final splitting should follow readable length, not a quota of six files. Do not move every existing chapter to achieve a perfect table of contents; move an existing owning rule only when that improves the actual lesson and preserve its identity and dependency closure.

Add a short “What this enables” opening and a closing route into discovery. The research direction should be visible in both books, not buried where ordinary readers never find it. The detailed experimental mechanisms remain in the companion. MG/SSG/PSG gets a concise conceptual explanation and a link to its one canonical draft, not a second independent graph specification.

## 4. How to decide what to add

For each capability, start with the consumer question and trace backward: **requested result → needed relationship → available mathematical object/evidence → executable realization, if needed**. Then compare with the current target and chapter owners. This is a reasoning method, not a proposed universal record or IR.

Use the suite's existing distinctions:

- **Existing obligation, not yet taught:** write an owning rule or faithful explanation with exact predecessor lineage and retained applicability.
- **Narrow derived consequence:** state its premises and derivation; use the existing corollary category only when the derivation is actually justified.
- **Missing executable/derived contract:** describe the receiving interface, outstanding obligations and owning consumer. An umbrella semantic principle does not implement a checker, witness or transformer.
- **Genuinely new semantic choice:** write an explicit proposal and alternatives outside governing blocks. Identify exactly what interpretation, obligation, permission or exception would change.
- **Research mechanism or historical claim:** retain it positively with a testable question and evidence status; do not promote it because it is repeated or plausible.

Record existing coverage and missing work together. “Partially covered” is not a reason to omit a useful idea, and “high priority” does not mean “ready to implement.” Track design urgency, implementation readiness and the next discriminating result separately. Do not create one ADR per RC entry or one per priority family.

The current [ADR registry](../architecture-decisions.toml) has a deliberately bounded traceable format. Optional research should not be forced into fields requiring a current blocker. Keep new questions in the companion first. Create a decision record only for an actual choice whose alternatives change a named contract or impending interface; if that later requires a new schema, extend it deliberately without rewriting the meanings of the existing records.

## 5. The nine capability dispositions

Family numbers below match the supplied priorities. They express design-capture priority, not a serial implementation queue. RC references are representative lineage clusters; the family boundary, not an RC count, defines coverage.

### P1 — Consumer-directed applicability and mathematical construction

**What becomes possible.** Loom can use the mathematics a particular algorithm needs, whether the user declares it, a recognizer discovers it, a restriction exposes it, or a checked construction/reformulation produces it. A useful non-matroid structure need not fail because a stronger classification was tried first. Multiple interpretations can coexist for different questions. Search can construct new combinations, not only select from a catalogue.

**Coverage and missing work.** `TARGET-ALG-001–003`, `SORT-MAP-001–003` and `SORT-KNOW-002–003` provide interpretations, bounded inclusion, conditional general-map semantics and query distinctions. The mandatory initial inclusion is a named single-parent Semigroup-to-Monoid-style map with a certified reduct; general guarded maps, diamonds and a construction grammar are not thereby admitted. What is missing is the concrete constructor/recognizer contract, declared output relationship, and how a consumer checks applicability.

**Where and manner.** Lead the theories/models pair with one explicit finite model and the bounded inclusion/reduct. Follow with a clearly proposed example in which declaration and recognition feed the same applicability responsibility. Put general construction grammars, reusable constructor theorems and multi-interpretation planning in the companion. Separate discovery of several useful relationships from executable implicit resolution, which still requires the selected policy's unique eligible model.

**When.** Write the capability now. Before stabilizing a candidate API, retain exact subjects, contexts, output claims and residual obligations; do not pick one universal representation first. Implement later around one supported constructor/recognizer and a real downstream consumer. No new semantic ADR is needed merely to keep recognition and construction both first-class design routes.

**Discriminating example.** A finite explicit model and an inferred mapping enable the same method through the same check. A second tiny experiment constructs a useful composition absent from its initial catalogue. Removing a required bridge leaves that composition unavailable. A family's theorem can justify instances only with its premises and realization conditions intact.

Lineage: RC-008, RC-125, RC-166, RC-172, RC-197–198, RC-205, RC-211, RC-232, RC-243, RC-257–259; ledger §§21.5, 22.2, 28.4.

### P2 — Retained mathematics and independent semantic capabilities

**What becomes possible.** Loom can retain and reason about mathematical material it cannot yet enumerate, decide or execute: predicate-defined sets, parameterized presentations, opaque operations with contracts, selected foreign fragments and structured residual expressions. Retention is useful in its own right; an executable finite table is not the ontology of all mathematics.

**Coverage and missing work.** `TARGET-ALG-002`, `TARGET-MG-001–007` and the [graph draft](../spec/drafts/LOOM_MG_SSG_PSG_ARCHITECTURE_v0.1-draft.1.md) already distinguish semantic-only and executable material, identities, selection and publication. The graph draft remains unadopted. CORE9 needs a readable account of independent retention/observation/enumeration/checking/execution capabilities, plus concrete proposals for residual terms and working-overlay exchanges—not a new universal “supported” flag.

**Where and manner.** Explain mathematical object versus realization in the model pair. Refine the existing graph draft's pinned SSG environment, private/session workspaces and explicit checked-package publication. Keep MG as reusable corpus and PSG as particular program commitments. A session's new proposal or result must not silently alter a previously selected environment or resolution universe. Cold proof payloads and exact headers belong to this account; storage policy does not create theorem truth.

**When.** Clarify these distinctions now, before freezing relevant term/reference or import interfaces. Audit whether an existing bound semantic representation can preserve the required residual information before proposing another IR. That is a later focused source audit, not a claim that the current representation is sufficient. A selected importer or residual evaluator then supplies the implementation trigger.

**Discriminating example.** In a pure mathematical-integer miniature, `M.f(x) + (2*3)` residualizes to `M.f(x) + 6` while preserving selected operation, arguments and context. Substituting `N.f` because its display name is also `f` must fail. Different residual syntax is not proof of semantic inequality. A retained predicate-defined collection with no enumerator remains available to suitable semantic consumers but cannot pass a consumer requiring enumeration.

Lineage: RC-129–130, RC-140, RC-144, RC-164, RC-192–196, RC-202–205, RC-260–262; ledger §§22.1, 28.5, 29.4.

### P3 — Extensible algorithm-bearing libraries and compact summaries

**What becomes possible.** A user-defined operation with the appropriate justification can enable the same admitted method as a builtin. Libraries can carry algorithms, mathematical requirements, realizations and composition summaries—not only names of algebraic laws. Explicit recursion schemes and recognition of ordinary recursive code coexist.

**Coverage and missing work.** `TARGET-FN-006`, `TARGET-STDLIB-001`, `TARGET-ALG-002/007`, `SORT-MODEL-004`, and the existing Operations chapters provide substantial foundations. The missing contracts connect a particular algorithm's hypotheses/oracles to its realization and a particular summary's composition to its action. Associativity alone supplies neither an efficient representation nor permission for every executable rewrite.

**Where and manner.** Give this a full library/structural-algorithm lesson and compiler companion. Include a separate row for each of cata/ana/hylo/para/apo: retained intent, owning subprofile, necessary contracts and implementation disposition. Describe transparent bodies and opaque realization contracts side by side. Put automatic summary discovery and broad algorithm import in research. Do not turn Pure-Loom preference into a present rewrite mandate.

**When.** Write the positive account in CORE9. Before freezing a library/transform catalogue interface, distinguish the theorem, selected operations, transformer, realization and cost model. Start later execution with one user-defined finite operation and one checked transformation whose accepted output is actually consumed. Each recursion scheme remains subject to its declared extended profile, not a new W2 prerequisite.

**Discriminating example.** A BoolAnd-style operation permits an admitted reassociation; replacing its truth table with a nonassociative operation removes that permission. Separately compare a small affine-summary action with direct execution under explicit exact arithmetic. For checked machine arithmetic, `x+1; result-1` is not unconditional identity: at `MAX` it fails. The positive summary is an identity action on the success domain `x < MAX`, retaining the declared overflow outcome at `MAX` and any other required observations. Account for input reading, summary size, output size, bit growth, checks and relevant observations before claiming acceleration or logarithmic total work.

Lineage: RC-126, RC-128, RC-133–134, RC-177, RC-206–212, RC-243, RC-258–259, RC-266; ledger §§21.2, 22.3.

### P4 — Runtime witnesses and staged specialization

**What becomes possible.** An explicitly checked property of the actual runtime input can select a more specialized method; known information fixes some choices while the rest remain dynamic. Static justification and runtime witnesses can satisfy a method's appropriately declared conditions without becoming the same kind of proof object.

**Coverage and missing work.** `TARGET-ALG-004` and `SORT-PIPE-003–004` already allow separately declared runtime checks and bind their success facts to valid scope/state. `G-01–04` and the current Operations companions address substitution, use authority and erasure. The genuinely missing part is an admitted reusable witness/checker lifecycle and staged dispatcher contract: input identity, mutation/alias stability, lifetime, observation, failure, consumption and residual checks.

**Where and manner.** Teach static parameters, runtime inputs and scoped facts in the generics/staging pair. Put the reusable witness interface and alternatives in an explicitly proposed section and the companion. Link the existing public-outcome decision where relevant without pretending this resolves it. Do not equate an input-bound witness with a runtime-selected model dictionary or a dependent public Sort system.

**When.** Explain now; choose physical representation only for the first concrete admitted interface. Implement when its checker, supported property, witness validity and callable/effect/usage obligations are selected. Keep F01–F05 unchanged. Static failure to establish a condition never silently inserts an effectful runtime check.

**Discriminating example.** Compare the same minimum method through static justification of a nonempty sorted immutable sequence, an explicit check producing an input-bound witness, and a generic dispatcher retaining the check for unfixed input. A witness for another sequence, a changed sequence, or sorted-but-empty input does not enable the specialization. Specialization omits only checks whose conditions and observations are accounted for, retaining residual checks for unfixed data. A failed optional search can retain an original implementation; required compile-time evaluation has its own acceptance/outcome contract.

Lineage: RC-128, RC-217–218, RC-260–261, RC-268, with RC-139 and RC-214–215; ledger §§22.5, 28.5.

### P5 — Shared semantic-change responsibilities for optimization and editing

**What becomes possible.** Optimization and proof-aware editing can make useful changes while reusing unaffected knowledge, refreshing dependent facts and discovering newly enabled candidates. They share a vocabulary of subjects, changes, support and publication without sharing one mandatory acceptance relation.

**Coverage and missing work.** `TARGET-CHECK-008`, `TARGET-OPT-009`, `TARGET-REUSE-001–003` and the suite's evaluation-preservation account provide the main boundaries. Existing [derived-contract dispositions](../audits/LOOM_DERIVED_CONTRACT_DISPOSITIONS_v0.4.0-draft.5.tsv) D08/D09 already require successor reconciliation of old optimizer wording before its named consumers. The separate [owner decision, §4](../audits/LOOM_OWNER_ADOPTION_DECISION_v0.4.0-draft.5.md) adopts those migration boundaries as the operative planning minimum despite the table's preserved proposed labels; it does not establish the source observations or implementation evidence. Rechecking candidate audits is not a substitute for source-to-candidate correspondence; budget interruption is not semantic equivalence. Link that work rather than create a duplicate decision or amend frozen predecessors in place.

**Where and manner.** Put the complete source-to-accepted-result story in the compiler transformation companion. Extend the research companion with support-sensitive refresh, frame/transport and editor contracts. Distinguish an equivalence-preserving optimizer, an intentional meaning-changing edit and an interface migration. The latter two should not be rejected merely because they change semantics; they need the correct requested relation and re-established obligations.

**When.** Write now. Before committing a transformation or dependency API, preserve exact predecessor/focus, relevant support including nonlocal and absence dependencies, requested relation, successor and consumer handoff. Start a later experiment with a full-rescan reference; optimize invalidation and search-order reuse only against that baseline. This plan neither reactivates production optimization nor claims the old clone/emission defect exists in current code.

**Discriminating example.** `(2+3)*4 → 5*4 → 20` in a pure integer miniature shows a new match after an accepted change. Preserve an unrelated fact, refresh an affected one, and ensure a fact for another region cannot satisfy the same-named requirement. An injected private-candidate failure preserves the predecessor; a successful result is the object consumed downstream. A same-value candidate that drops an observable event prefix must fail a contract preserving that prefix. Stale means “needs reassessment,” not “false.”

Lineage: RC-079–080, RC-089–096, RC-179–183, RC-199–200, RC-244–251, RC-262–264, RC-270; ledger §§28.1–28.2, 28.6, 29.2.

### P6 — Boundary-conditioned composition and cooperating interpretations

**What becomes possible.** Local solvers or mathematical views contribute alternatives indexed by the conditions needed for global assembly. Preserve correlations and useful boundary information instead of retaining only independently best local answers. A structural search can seek a small interface and suitable local methods rather than one universal tractable class.

**Coverage and missing work.** `TARGET-CHECK-001/008` and `SORT-KNOW-002–004` already require exact original problems, requested guarantees and checked transport. They do not provide a decomposition algorithm, complete boundary representation, composition theorem or pruning policy. The existing restricted-structure research disposition is compatible with this proposal; it is not an adopted general extraction theorem.

**Where and manner.** Introduce one conditional-result example in the algorithm lesson, with a compiler explanation of checked composition. Develop boundary tables, cooperating interpretations and Hermit-style experiments in the companion. Preserve alternatives such as explicit finite tables versus symbolic interface constraints; decide by the first useful example and measured state growth, not by selecting the richest formalism in advance.

**When.** Capture the result shape in CORE9. Before admitting an exact assembly algorithm, specify what its coverage promises and which witnesses/conditions compose. First implement a checked finite example with a complete small table; compression and scalable search come later. Incomplete coverage may still yield a checked feasible result or justified bound, but not an unsupported optimum.

**Discriminating example.** If A costs 0 on red and 1 on blue, while B costs 100 on red and 0 on blue, their individually cheapest choices conflict. Compatible blue costs 1; compatible red costs 100. Restrict A to red and the answer changes. A global lower bound from each independent view can be combined by maximum; summing needs an additional decomposition argument. State whether the consumer wants a value, a witness, one optimum, all optima, or a canonical tie choice before specifying pruning or composition.

Lineage: RC-155, RC-160–165, RC-198, RC-219–224, RC-228; ledger §§15.3, 21.1, 21.3.

### P7 — Relational collections and lawful representation-independent elimination

**What becomes possible.** Relations support APIs selected by mathematical properties, while physical indexes independently determine useful access costs. A lawful sequence view can expose one elimination interface over different physical representations without pretending that each representation has the same constructors.

**Coverage and missing work.** The existing carrier/relation, AVS, model/realization and library contracts provide ingredients. They do not select a complete relational-collection API or a general view-elimination mechanism. CORE9 must preserve the distinction between current exact AVS constructors and a future lawful view. A historical HashRelation prototype or a `Virtual` storage tag is not that contract.

**Where and manner.** Use a small relation in the library lesson and a realization/ownership discussion in its compiler companion. Explain finite general relations, functional and reverse-unique specializations, totality, and indexing separately; select set versus bag semantics explicitly. Keep optional sequence-view contract alternatives in the companion; do not create a general database architecture.

**When.** Write the semantic distinctions now; choose representation and borrowing rules for a selected library/view vertical. `W7-COLLECTIONS` already owns the extended Map/Set collection work; broader view elimination needs its own admitted interface. No need to redesign every collection before W2. Audit actual implementation paths only when making an as-implemented or migration claim.

**Discriminating example.** A relation with several partners requires a multi-result query. Functionality permits at most one forward result; totality over the selected domain removes missingness. Reverse uniqueness constrains reverse results; a reverse index alone proves none of it. Compare one linked sequence and one immutable borrowed-buffer view under an explicit elimination interface. Measure copies, allocations and traversal work; do not infer zero-copy, constant-time access or safe borrowing from the word “view.”

Lineage: RC-097–107, RC-123, RC-131–134; ledger §§16.1, 23.2.

### P8 — Abstraction-guided repair and vocabulary refinement

**What becomes possible.** Conflict structure can guide useful repair; reusable abstractions can suggest repairs for related instances; counterexamples can refine the vocabulary and construction grammar. This is more ambitious than ranking a fixed set of algorithms, without requiring a universal theorem before the first productive heuristic experiment.

**Coverage and missing work.** Existing private-candidate, fixed-instance and accepted-result boundaries can receive these mechanisms. They do not establish a general repair-transport theorem, a learned constructor's semantics or the historical Reed–Solomon/TSP analogies. The missing work is a restricted abstraction/concretization, proposal interpreter and success criterion with a real consumer.

**Where and manner.** Give the books a positive discovery preview and keep the full mechanism in the companion, linked to the existing LoomLab scope. Distinguish reusing a proposal and checking it separately on each instance from transporting authority across an entire abstraction class. Recover the concrete semantics behind Relax/Solve/Combine/ApplyTactic/CrossDomain/CheckProperty/Strengthen before presenting them as an adopted API. Retain counterexamples as useful restrictions, not verdicts against all repair.

**When.** Describe now. Later inspect the exact `AtomicModel::interpret_generator` source lead and its bridge/consumer before choosing restoration versus a new tiny reference semantics. Its mention in a historical report does not prove readiness. Run a bounded repair/vocabulary experiment before a general learning controller or production integration.

**Discriminating example.** Specify a three-bit abstraction that proposes a valid repair under exact constraints; add a protected-bit condition that invalidates the unqualified transfer. Use that counterexample to refine the applicability condition or grouping, then demonstrate another checked application under the refined account. Keep hard semantic laws separate from relaxable problem decisions. A constructive-learning demonstration must produce or distinguish an action/combination absent from its initial inventory, not merely rename or re-rank an existing choice. Check representation fidelity before measuring discoveries.

Lineage: RC-002–010, RC-016, RC-020–028, RC-054, RC-127, RC-158, RC-166–172, RC-176, RC-231–232, RC-245, RC-257; ledger §§15.4, 23.1.

### P9 — Observatory, opportunity explanations and cost-aware work

**What becomes possible.** Loom can explain an unavailable optimization, identify the exact missing condition and alternative routes, and choose useful research work using measured costs and uncertainty. Compilation, explanation, exploration and Observatory runs are distinct products using shared services. Ordinary compilation need not invoke synthesis.

**Coverage and missing work.** `TARGET-COST-001–002`, checking/reuse contracts and the existing LoomLab documents already cover important cost, scope and experimental responsibilities. CORE9 should connect them to exact opportunity questions and optional proof acquisition, not claim the Observatory must be built from nothing. DiffEqAnalyst/Elevator-style controllers remain later mechanisms to compare, not governing replacements for object-level algorithms.

**Where and manner.** End the compiler book with “why this transformation is unavailable or unattractive” and a route into the companion. Extend the existing research documents only where this integration exposes a concrete gap. Separate missing semantic permission from an allowed but expensive method; show shared prerequisites and conflicting opportunities instead of adding all estimated gains.

**When.** Capture the product split and result vocabulary in CORE9. Later freeze one validated mechanism and compare sensors/interventions under matched total work, including acquisition and checking. Keep discovery, held-out evaluation and oracle-only information distinct. A historical policy rejection does not reject the Observatory, and a new chapter does not promote a policy.

**Discriminating example.** Fix a finite candidate pool, independent groups with capacity one per group, fixed additive selection scores, and a zero-score no-change option. Checked choices achieve a lower score bound and non-refuted alternatives provide an upper bound within that pool; a refuted preferred choice triggers backfill, while an unresolved choice remains an opportunity. The bound covers neither undiscovered candidates nor measured speedups. Change the groups to interacting/nonadditive choices and the simple sum is no longer justified. Compare a useful sensor with its acquisition cost and an uninformative sensor. Logical content, retained storage, executed work and charged budget remain separate applicable ledgers; an unavailable measurement is not zero.

Lineage: RC-029–041, RC-052–057, RC-148–158, RC-174–178, RC-195, RC-213–215, RC-229–234, RC-252–256; ledger §§15.1, 21.4, 28.3.

## 6. Writing order and implementation timing

Do not execute P1 through P9 as nine serial projects. The useful writing dependency is **objects and meaning → conditions and usable interfaces → algorithms and changes → research composition and scheduling**. Discovery of a real incompatibility can loop back to its exact owner; it need not reopen the whole architecture.

| Batch | Concrete writing output | Completion test for the batch |
| --- | --- | --- |
| A — Map and orient | Reading-guide addition; companion skeleton populated with all nine dispositions; source/owner map; short shared vocabulary | Every family has a positive capability, actual existing coverage, missing piece, home, example and trigger; no invented “implementation absent” claims |
| B — Mathematical and staged foundations | Model/interpretation and generic/staging pairs; targeted Operations/Effects/Modules cross-references; graph-draft refinements for P2 | Reader can follow one finite model to an eligible use; distinguish semantic-only from executable and static authorization from input-bound runtime facts |
| C — Algorithms, libraries and change | Library/transformation pair; P1/P3/P5/P7 worked stories; complete per-scheme recursion table | One story reaches a named accepted-result consumer; laws, realization, permission and cost are not conflated; editor and optimizer relations differ explicitly |
| D — Constructive research | P6/P8/P9 design sections, construction portfolios, proposed experiments and links into existing LoomLab work | Each ambitious mechanism has a concrete result and a condition that changes it; no mandatory universal framework or accidental preview dependency |
| E — Integrate and review | Whole-suite terminology/dependency/example sweep; transition links; regenerated documentary metadata; one exact review assembly | All changed components and checks are source-bound; proposals remain proposals; every claimed preserved component matches its preimage |

Batches B and parts of D can proceed in parallel once vocabulary/ownership is mapped. Parallel workers get disjoint chapter or review scopes; one primary integrates shared definitions and manifests. Use strong reasoning for the model/staging and construction/transport questions, not multiple agents to rewrite the same prose. Each later reviewer receives actual postimages and a narrow question, not just a completion summary.

The graph draft is refined in place, preserving its unadopted status. The imported historical sources remain byte-identical. The companion carries the current interpretation; avoid proliferating draft copies as a substitute for source control and exact delivery bindings.

### When implementation should follow

The [governing roadmap](LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.4-review.2.md) already distinguishes Foundation Executable Preview, Public Language Profile and Certified Optimizer Demonstration. CORE9 does not merge them or add the nine families as prerequisites.

- **Before relevant W2 identity/algebra/generic interfaces are fixed:** check that admitted local declarations retain selected identities, model/domain obligations and realization boundaries. Existing `W2-ID → W2-ALG → W2-GEN` dependencies remain. A possible future capability motivates an interface review; it becomes a current blocker only through a concrete incompatibility and an explicit owning decision.
- **At the first admitted transformer/library consumer:** select one finite user-defined operation and a source-to-accepted-result vertical, after its actual authority prerequisites. Demonstrating a real handoff is more valuable than first implementing general heuristic search.
- **At the first reusable runtime-witness interface:** select its bounded property, validity lifecycle and outcome contract. Do not wait for global MG or dynamic dictionaries unless that particular interface depends on them.
- **At the first graph/import or residual-term serialization commitment:** compare the intended retained mathematical fragment with the representation. Unsupported fragments need explicit disposition, not a lossy placeholder or a new universal ontology by default.
- **In an independently authorized research lane:** small boundary-composition, repair, construction and Observatory reference experiments can proceed before production integration. They need their own stated semantics and evidence, not a runnable complete compiler.

Use dependency events, not invented calendar dates or a false single readiness ranking. Preserve current W1 stopping points, F01–F05, required W2 cases and existing independent reviews. Do not infer a compiler acceptance change from skipping CORE8's standalone review.

## 7. The small number of decisions worth exposing

Most of the plan is exposition or contract development. The following are decision candidates, not newly adopted ADRs or universal blockers:

| Question | Recommended starting position | Keep open until a concrete consumer decides |
| --- | --- | --- |
| How to represent residual mathematics? | Reuse a suitable exact bound term representation if it preserves the needed information | A scoped adapter or new representation if a demonstrated loss cannot be repaired locally; no universal replacement IR by default |
| What is a runtime witness? | Input-bound computational value/tag plus scoped established fact, with exact validity and observations | Region-bound ephemeral witness versus reusable immutable-input witness; physical ABI chosen by the selected interface |
| How do session results cooperate? | Pinned environment plus explicit private/session workspaces and checked exports/extensions | Workspace implementation and package granularity; no implicit environment mutation or fourth global authority graph |
| What does a change API share? | Subjects, support, requested relation and publication responsibilities | Phase-specific products versus a shared envelope where an actual handoff benefits; not one acceptance relation for all edits |
| What must boundary results retain? | Explicit conditions and correlations sufficient for the requested assembly | Enumerated versus symbolic representation; completeness and pruning chosen for feasible/bound/optimal and one/all/canonical requests |
| How can a library extend algorithms? | Link hypotheses/oracles, operation bindings, realization and transformer authority distinctly | Packaging granularity and admitted extension protocol after one useful example; not arbitrary executable plugins by implication |

The existing early-erasure, public-outcome and application-order decisions remain open in their own scopes. CORE9 must link affected explanations, not quietly resolve them. D08/D09 successor reconciliation is existing work, not a newly discovered semantic design fork. No blocking decision is needed merely to write the other chapters or retain positive research directions.

## 8. How to write and verify the increment

### Teach the capability before the caveat

For each major lesson: start with a small useful program or mathematical problem; introduce only the concepts it needs; state the scoped rule or proposed contract; work through the result; change one decisive assumption; then explain the compiler/research handoff. Keep provenance available but out of the main reading path. A short section-level status label is preferable to repeating a wall of disclaimers after every sentence.

Use ordinary prose and mathematical notation before speculative Loom punctuation. Mark schematic examples as such until syntax/profile support is actually selected. “Can be represented,” “can be checked,” “can be executed,” “required by this profile” and “implemented in this build” must remain distinct statements.

### Bind examples to their actual question

Each new example records the exact subject, inherited assumptions, requested result and expected outcome. A negative/control case explicitly replaces the premise it changes; it must not inherit a contradictory positive assumption. Do not assume the law, witness or applicability that the example is meant to establish.

The main example set should include all nine family demonstrations, with extra controls where one changed condition would miss a distinct risk. Reuse a few continuing stories instead of inventing unrelated notation for every paragraph. An illustrative mathematical argument, a reported historical probe, a newly executed reference experiment and a compiled source test are separate evidence kinds. Do not relabel the ledger's probe results as tests run for CORE9.

Checks should include, at their actual scopes:

1. **Document mechanics:** links/anchors, rule ownership and dependency closure, applicability references, atom dispositions, exact manifest bytes and preservation. Extend existing checkers only for a real invariant; validate actual IDs/subjects, not one hardcoded preferred wording.
2. **Semantic review:** whether a new sentence is a faithful migration, a proved narrower consequence or a new obligation/permission; check positive/control premises, result strength and cross-volume definitions. Mechanical success does not close this review.
3. **Readable progression:** follow one route from the first lesson through an algorithm and one route from a failed applicability check to a useful explanation. The reader should not need a private module name or an unexplained acronym to know what happened.
4. **Implementation claims:** preserve the current baseline unless new source-bound observations justify a separate baseline update. Future prototypes get exact inputs, oracle, commands and limits. Compiler edits, if separately selected, require their owning test matrix; documentation checks do not substitute for it.
5. **Delivery:** create a distinct revision assembly, reopen it, compare member bytes with the predecessor and identify substantive changed files. Bind the reported checks to those postimages. A different archive timestamp/hash alone is not a delivered revision.

When adding or moving rules, update the existing suite companions together: owner/dependency/lineage records, profiles only where applicable, examples and migration disposition, then manifests and checks. Do not regenerate the implementation baseline simply to make its date match CORE9. Do not call a migrated subset the whole target.

### CORE9's definition of done

All nine families have a positive, discoverable place in the books or their explicit research continuation; the three teaching units are written; the graph/research/transition accounts agree at their shared boundaries; each family has a discriminating example; and every new normative-intent statement is either properly traced or visibly proposed. Real unresolved decisions identify affected consumers without blocking unrelated writing. Review receives exact files and actual scoped check results, not another planning document.

This is documentary completion, not semantic adoption, source conformance or completion of the nine implementations. The public projection remains separately governed by the [release/disclosure plan](LOOM_PUBLIC_PREVIEW_RELEASE_AND_DISCLOSURE_PLAN.md): one internal corpus, exact approved release projection, complete advertised behavior. These recovery and research materials remain private/unreviewed for public disclosure; being in Volume I is not export permission.

## 9. Secondary ideas and the next source-recovery pass

Keep refinable reals, transported/projective cost arithmetic, restricted extraction, selected foreign fragments/ATLAS, the three semantic views, and hardware/AOT realization in a short watchlist in the companion. They are not discarded, nor nine more implementation programmes. Some contribute concrete examples to the priority families; their larger implementations remain separately selected.

For example, potential-transformed costs may preserve a closed-tour total or a fixed-endpoint offset without preserving every ratio or variable-endpoint choice. That is a useful future transport example, not a universal “equivalent metric” claim. Selected foreign import should state supported semantics and unsupported cases; it need not establish three compulsory source languages. Hardware work should retain eventual control/resource requirements without making a new backend a CORE9 prerequisite.

Do not repeat the reviewers' PDF mining in order to start writing. If later source recovery runs alongside CORE9, ask focused questions: exact semantics and consumer of `AtomicModel::interpret_generator`; Lean projection/controlled-reduction paths; how accepted transformations reached emission; and which construction/repair mechanisms actually survived. Unavailable source is an unknown, not a reason to reclassify the whole capability as useless. Record new evidence as amendments with source lineage; preserve the old ledger.

## 10. Basis and limits of this plan

The repository inspected was `C:\Users\gregg\Loom-release-repair`, branch `codex/w1-cm-t-r2`, HEAD `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`. The working tree was already dirty. The CORE8 `suite-manifest.json` SHA-256 was `43e9f57c610fca73958587fc6864b1aa5db0852143a5f12282f95d2c70ce46e9`; the retained implementation-baseline identity was `eff6b51f88d590ed1e10382e020774372095bc670cc15cc2e17241cfb4f4f966`.

Inputs were the complete current priorities document and three accompanying reviewer discussions, selected ledger entries and their reconstruction/lineage sections across all nine families, the current target/roadmap/authority route, relevant suite/derived contracts and graph/research documents. This was a family-directed integration review, not a fresh exhaustive mining of the 504 KB ledger's historical code/probes or of the original PDFs. Referenced external papers and historical implementation claims were not independently reverified.

The Foundation authority checker passed for 41 bound records. Two independently assigned planning investigations, requested at Astra/ultra, covered families 1/3/4/6 and 2/5/7/8/9. A separate Astra/ultra-requested review found no must-fix defect in the initial plan and proposed five precision improvements, incorporated here and checked by the primary. These are source-located model judgments, not owner acceptance or external independent review. The separate review binds the pre-refinement draft, not an assertion that its author reviewed these final bytes. No compiler tests, historical probes or new research experiments were run for this plan; no readiness or speedup claim follows from it.

The two imported source documents are preserved byte-for-byte:

| Input | Bytes | SHA-256 |
| --- | ---: | --- |
| Recovery ledger draft.5 | 504,468 | `5e89ce377c55d9aee94c3cb40e949af6ba241f352eb1d828b8bb842c911d061d` |
| Capability priorities review.1 | 32,044 | `efb8f806deb20020518640197cf73dfa4faab68fb08e7876a8d9c25ceacf04b6` |

The original Downloads files are retained. This planning delivery adds the plan and repository copies of those inputs; it does not revise the suite, governing specifications, acceptance records, compiler source or Git index. The next deliverable under this plan is the actual CORE9 writing increment, not another general planning round.
