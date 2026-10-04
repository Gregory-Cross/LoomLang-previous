# Loom specification suite — charter and reading guide

Editorial draft; adoption remains pending. The manifests identify the exact source and review assemblies without imposing a shared revision banner on every component.

## Suggested reading order

Read a language lesson, then its compiler companion to see what an implementation
must establish or preserve. The numbers below are reading steps across both
volumes; the filenames retain their separate chapter numbering.

This suite is an editorial draft with adoption pending. Examples explain retained
contracts or explicitly proposed interfaces; they are not reports of newly run
compiler tests. The implementation baseline records a historical source snapshot,
and the transition account is descriptive planning.

Start with this guide and use the detailed charter as a reference. Early chapters
preview some operation and model concepts; the later pairs develop them fully.

1. [Charter and reading guide (this page)](README.md) — Use this page for the draft status and route; consult the detailed charter when a term or authority distinction needs it.
2. [Values, bindings, and functions](language/01-values-bindings-and-functions.md) — Begin with values, ValueSpaces, morphisms, Sorts and binding; this supplies the vocabulary for both volumes.
3. [Binding and semantic identities](compiler/01-binding-and-semantic-identities.md) — Follow those values and declarations into source preservation and exact binding before examining execution.
4. [Expressions and evaluation](language/02-expressions-and-evaluation.md) — Turn the foundation into computations with value dependencies, strict evaluation and selected control flow.
5. [Preserving an expression through compilation](compiler/02-preserving-evaluation.md) — Follow the same arithmetic example through compilation, separating valid candidates from preserved observations.
6. [Functions, lexical scope, and callable interfaces](language/03-functions-scope-and-callables.md) — Distinguish declarations, captures, closure construction, invocation and the continuation after a call.
7. [Establishing callable authority](compiler/03-establishing-callable-authority.md) — Ask which boundary establishes each callable claim and which actual-use obligations remain.
8. [Algebraic Value Spaces, constructors, and matching](language/04-avs-constructors-and-matching.md) — Use structured values and alternatives to explain constructors, active arms and field permissions.
9. [Preserving constructors and matching](compiler/04-preserving-constructors-and-matching.md) — Preserve constructor identity, selected arms and complete obligation transfer through representation.
10. [Effects, failure, and continuations](language/05-effects-failure-and-continuations.md) — Expand call outcomes into observable prefixes, surviving facts, ownership states and joins.
11. [Preserving effects and continuation authority](compiler/05-preserving-effects-and-continuations.md) — Separate ordered effect authority, usage fulfillment and completed cleanup at the compiler boundary.
12. [Modules and usable interfaces](language/06-modules-and-interfaces.md) — Move callable and continuation requirements across a fixed public/private module boundary.
13. [Validating module interfaces](compiler/06-validating-module-interfaces.md) — Follow projected contracts through import, exact use and consumer-specific reuse without choosing an unresolved mechanism.
14. [Operations, definedness, evidence, and failure](language/07-operations-definedness-and-failure.md) — Fully develop partial operations, exact domains and strict partial-term reasoning after the earlier concrete previews.
15. [Establishing operation authority](compiler/07-establishing-operation-authority.md) — Distinguish mathematical certification, executable realization and permission for the actual operation use.
16. [Theories, models, and interpretations](language/08-theories-models-and-interpretations.md) — Generalize the concrete operation into presentations, complete interpretations and selected model alternatives.
17. [Establishing model authority](compiler/08-establishing-model-authority.md) — Establish model formation and independently reconstructed obligations under the selected evidence policy.
18. [Generics and staged requirements](language/09-generics-and-staged-requirements.md) — Separate meaning fixed at instantiation from invocation data and facts established for a particular use.
19. [Specialization, scoped witnesses, and erasure](compiler/09-specialization-witnesses-and-erasure.md) — Carry exact-use bindings and scoped assumptions through specialization, residual checking and erasure.
20. [Structural algorithms and library contracts](language/10-structural-algorithms-and-library-contracts.md) — Apply established laws and transported properties to algorithms, views and structured constructions.
21. [Checked transformation and result consumption](compiler/10-checked-transformation-and-consumption.md) — Follow realization and correspondence to the accepted successor and the downstream consumer that actually uses it.
22. [Summaries, observations and reusable answers](language/11-summaries-observations-and-reusable-answers.md) — Develop compositional summaries, lost distinctions and the answer a particular consumer needs.
23. [Checking summaries and incremental answers](compiler/11-checking-summaries-and-incremental-answers.md) — Check summary composition, answer reconstruction and maintenance for the exact successor query.
24. [Implementation baseline — a bounded source account](implementation-baseline.md) — Compare the understood target contracts with the retained 9 September source account and its separately recorded evidence dimensions.
25. [Transition account — current compiler to the target books](transition-map.md) — Bring the target and historical account together, keeping planning, open decisions and implementation authority distinct.
26. [Independent decision-sensitive review questions](review-questions.md) — Optional: test your understanding by deriving answers from the governing closure before consulting expected examples or prior reviews.
27. [Review notes](review-notes.md) — Optional: trace revisions, provenance and the exact scope of past documentary reviews after working through the independent questions.

Steps 26–27 are optional side tracks. The data files are reference companions,
not additional reading steps: consult the profile and rule records for their
declared interpretation fields, the examples after deriving your own answers,
and the manifests, inventories and maps when tracing exact provenance.

The historical baseline is preserved as recorded. Continue through its existing
transition-account link, or use step 25 in this list.

## Background and revision history

The exact predecessor archive SHA-256
`a13d4d423a405f5bf4a8800307d82ee49633ec0e9e9a7765f5d669af54ab6f6b`
received bounded review acceptance: EI18 only for its delivered regression
increment, and Draft13 only as an informative documentary integration. This
follow-through incorporates the reviewers' documentary corrections. Their
acceptance does not transfer to these new bytes, adopt the suite, establish a
Foundation prerequisite, or establish compiler implementation status.

The September 13 Draft13 continuation adds explanatory examples of checked
structural dispatch, finite-control summaries and refinable exact-real
observations. The [new research companion](../../research/recovery/structural-dispatch-boundaries-and-refinable-reals.md)
connects those lessons to concrete experiments and routes all nineteen new
records and the dated reassessments. The [live roadmap](../../roadmaps/LOOM_NEAR_TERM_EXECUTION_STATUS.md)
places them in its longer-term research sequence, not the Foundation queue.
The four exact recovery uploads are preserved beside the companion. They are
research inputs; reported experiments are not newly executed Loom evidence.
Later Draft13 corrections qualify the earlier Gosper proposals without editing
their retained historical text. New prose review and suite adoption remain pending.

The September 12 Draft9 integration continues the Regina documentary successor
to CORE11-R1. It retains those three explanatory constructions and the
[Regina companion](../../research/recovery/regina-second-pass-constructive-contracts.md),
and adds selected Lean-import/memory contracts and cross-connections.
New prose review remains pending. The [revision account](review-notes.md)
retains the earlier CORE11-R1 scope and review history. This explicitly selected
bounded continuation is an exception to the earlier expansion pause, not general
permission to restart every proposed mechanism or implementation.

The preceding September 12 Draft10 delta continued that prose with
four new recovery records and dated reassessments. It develops ordered
datatype-context summary updates, complete finite quotients, fixed-claim evidence
transforms and alternative supports. The Lean example now makes paired-context
substitution and correlated model projections explicit. Refinement, answer
transport and auxiliary indexes keep different contracts. The corrected research
entry recommends a small explicit certificate transform before optional full
syzygy-basis work. No new rule, profile, compiler gate or acceptance is implied.

The implementation baseline and its source fingerprints remain the exact
historical subject already recorded, not an inventory of today's compiler.
Documentary assembly checks do not revalidate current compiler source, transfer
old execution evidence or change that baseline's identity.

The suite is one versioned source corpus with two logical volumes: **The Loom Language and Semantic Model** and **The Loom Compiler and Execution Contract**. The language volume explains meaning and semantic requirements. The suite's retained conformance registry identifies required support; the compiler volume explains how admitted evidence establishes acceptance and what an implementation must preserve. Neither book independently owns a duplicate definition.

The chapter pairs on theories and models, generics, structural algorithms, and
summaries give three worked explanations: a selected Boolean operation leading
into usable algorithm laws; a sequence carrying properties through checks, views
and incremental construction; and a checked-arithmetic block showing what a
summary preserves and forgets, including permission for its continuation.
Thirteen existing rules now accompany these explanations; their stable identities
and substantive bodies are retained.
CORE9-R1 additionally clarifies the completeness heading of LANG-OP-003 without
changing its governing body; exact heading bytes are recorded in the manifest.
The old Operations pair remains the owner of strict definedness and its local
F05 account, with links to the new owners rather than duplicate rules.

The [research companion](../../research/recovery/recovery-to-target-design.md)
develops summary algebra, constructive vocabulary, boundary search, repair and
Observatory proposals. Follow the progression from a maintained property to an
insufficient summary, then a counterexample-guided refinement and a smaller
checked representation. Connectivity, finite learned abstractions, restricted
pseudometric reductions and certified enclosures make that progression concrete.
The [consumer-relative abstraction and planning account](../../research/recovery/consumer-relative-abstractions-and-plans.md)
connects these examples to discoverable compositional summaries, checked updates,
private justification plans and query-specific change sensitivity. CORE10 also
sharpens the consumer examples, correlated bounds and inherited numeric limits.
CORE10-R1 distinguishes acquiring richer annotations from maintaining them,
unchanged answers from unchanged support, and exact from admissible results.
CORE11 continues with two ordinary clients of an established library relationship,
explicit relation modes, and recipes whose execution processes preserve the
selected observations. Its [information, cooperation and exact symmetric TSP account](../../research/loomlab/06_information_cooperation_and_exact_tsp.md)
develops useful handoffs, constructive composition, complete bound coverage and
decision-targeted acquisition, including nonmetric instances. Read it as an
optional application after the books, not a prerequisite for ordinary programming.
These are research proposals and documentary corrections, not new support gates.
The [Regina second-pass account](../../research/recovery/regina-second-pass-constructive-contracts.md)
continues with certificate representation search, exact deletion/link branches,
set and lattice compatibility, move-relative barriers and finite controllers.
It also routes captures, relation capabilities and observation/cleanup lessons
to their existing owners. Exact Draft8 and Regina uploads are retained as
research provenance, not incorporated into the normative corpus or accepted
as fresh execution evidence. No research companion is a third normative volume.
The [Lean import and memory account](../../research/recovery/lean-import-and-memory-contracts.md)
continues the model story through authentic retained terms, selected
interpretation and executable realization. It supplies receiver-bound Boolean
models, an independent AND-to-OR negative, dependent-sequence and quotient
interfaces, and semantic-ownership-before-storage examples. Its crosswalk marks
current target convergence, future library experiments and historical leads
separately. Exact Draft9 and Lean/MM uploads remain immutable research inputs;
none of their reported miniature controls is a newly executed Loom example.
The [Draft10 continuation](../../research/recovery/LOOM_CROSS_LEDGER_SYNTHESIS_2026-09-12.md)
adds the selected constructions and links earlier reassessments without rewriting
their raw histories. Its cited controls ZIP was not supplied here: the reported
14 groups remain supplied reports, not independently inspected executions.
The current companions also incorporate the two new reviews' distinctions about
sound inconsistency, adaptive sampling and partially owned traversal state.
The [review notes](review-notes.md) bind the
accepted CORE9-R1 predecessor and subsequent CORE10 review at their actual
documentary scopes, describe their bounded revisions, and identify the preserved
implementation baseline.

The existing [Foundation documentary route](../../audits/LOOM_AUTHORITY_ROUTING_v0.5.0-foundation.1.json) still determines governing semantics. Its later adoption record explains historical `PROPOSED` headers in constituent files. The present suite has no adoption record of its own. This revision is a reviewable reorganization with explicit inherited dependencies.

## Reference: suite conventions

In the chapters, visible **Explanation** and **Worked example** labels identify the informative material after each governing rule. Exact machine-readable boundaries remain the rule markers described below; the labels do not move a qualification outside its owning rule.

<!-- rule:SUITE-CONV-001 -->
<a id="SUITE-CONV-001"></a>
## 1. How to read a rule

This charter is normative-intent **suite metadata**; the two volumes are substantive normative-intent components. In Markdown, a rule begins with its `<!-- rule:ID -->` marker and ends at the matching `<!-- /rule:ID -->` marker. The enclosed heading, definitions, prose and tables have normative intent. HTML anchors are link targets, not block delimiters. Markdown material outside those blocks, including worked examples, provenance, rationale and implementation observations, is informative.

The machine companions are not Markdown rules. `normative-manifest.json` declares exactly which fields of `profiles.json` and `rule-model.json` have normative intent as **suite interpretation metadata**. Any later adoption of this assembly includes those declared fields in that limited role; other fields remain descriptive or review metadata even though their bytes are bound. These fields organize inherited obligations and their interpretation; they neither override a retained contract nor independently establish compiler conformance. A conflict requires correction before adoption, not a choice of the weaker interpretation.

`must` denotes obligation, `may` permission and `should` recommendation, independent of capitalization. This is the suite's own convention, not a claim to use an uppercase-only keyword convention. Governing prose can state obligations without any special keyword. An informative example that conflicts with a rule identifies a specification defect; it does not amend the rule.

Stable rule anchors survive reorganization. Exact citations use revision plus anchor. Migration atom IDs are temporary review evidence, not a third public requirement namespace. Exact rule-byte fingerprints detect changes only; they prove neither semantic equality nor transferable authority.
<!-- /rule:SUITE-CONV-001 -->

In the reading chapters, rules are short enough to read in context and examples show the intermediate reasoning. Collapsible provenance is available when tracing a claim. Neither color nor a renderer's styling decides whether a qualification applies.

<!-- rule:SUITE-CONV-002 -->
<a id="SUITE-CONV-002"></a>
## 2. What identifies the specification

The normative specification identity binds the exact normative source corpus, interpretation conventions, rule dependency/applicability metadata and retained normative companion bindings. `normative-manifest.json` identifies this draft's assembly. It excludes implementation snapshots, roadmap planning, review notes, migration evidence and unadopted design proposals.

Implementation baseline identity binds its source, observations, execution evidence and review state. Transition-account identity binds its planning text and named comparison inputs. Review-package identity binds the bundle containing those accounts and the normative assembly, plus review/migration material. `suite-manifest.json` serves this review-bundle role; it is not the normative specification identity.

A later adoption decision identifies the exact normative assembly and replacement closure. It may cite baseline, transition and review identities without adopting their bytes as language semantics. None of these identity records alone supplies adoption or conformance.

`assembly_revision` labels the assembly owned by its manifest: the normative source assembly or the broader review assembly. Those revisions need not change together. A component's `component_revision` identifies its own last intentional revision, including schema or metadata changes; it is not a claim of assembly membership, compatibility or semantic equivalence. Unchanged components retain their bytes and revision. Exact manifest records bind their membership. Historical baseline and transition observation labels retain their stated historical scope rather than being rewritten as current assembly labels.

Adoption references the source identity one-way; the source manifest must not require the hash of a later record adopting those same bytes. An optional `SemanticEdition` is an owner-reviewed label for an adopted semantic contract, not a hash-derived equivalence claim or an automatic version increment. This draft assigns no semantic edition. An editorial source revision and a change of semantic edition are distinct decisions; changed normative dependencies must be considered even when a local rule's bytes are unchanged.
<!-- /rule:SUITE-CONV-002 -->

Changing a compiler file can require a new baseline and review bundle while leaving the normative assembly unchanged. Rewording an explanation in the normative source corpus changes that corpus's exact documentary identity, even when rule fingerprints are unchanged. Neither kind of byte identity is a claim of semantic equivalence.

<!-- rule:SUITE-CONV-003 -->
<a id="SUITE-CONV-003"></a>
## 3. Definitions, dependencies and reading order

Every defined concept has one canonical owner. `defined_by` identifies that owner; `depends_on` identifies a normative prerequisite. `corresponds_to` and `see_also` are explanatory links, while `lineage` records prior authority. An ordinary hyperlink does not automatically create a normative dependency.

The normative dependency graph must be acyclic after contracting any explicitly declared mutually defined groups. Such a group requires an exact jointly specified account and justification that its recursive definitions are well-defined; labeling a cycle does not justify it. An applicability premise must not assume the conclusion it is meant to establish. This draft declares no mutual groups. A rule cannot use an unadopted proposal as an implicit governing premise. Record that case as `OPEN_SEMANTIC_DEPENDENCY`, identify the affected rule, and prevent its replacement adoption until resolved.

Cross-volume wording distinguishes a definition reference (which names its owning anchor), a subordinate restatement (which cites that anchor and preserves all conditions and exceptions), and an informative explanation. A restatement has no independent override authority. An explanation may teach by intuition but must not weaken a prerequisite by words such as “normally.” Claims of exact restatement require semantic review, not merely a matching link.

For expansion, distinguish `PRIMARY_RULE` (the suite's owning rule, still subordinate to retained authority), `DERIVED_COROLLARY` (a genuinely narrower consequence with explicit premises and reviewed derivation), `EXPOSITORY_RESTATEMENT` (teaching outside marked rule blocks, with no independent obligation), and `SEMANTIC_CHANGE` (a proposal requiring an explicit owning decision before it gains authority). A derived claim cannot broaden its premises' applicability or conformance subjects, add an exception or permission, or impose an additional obligation without such a decision. Its label is not a proof of derivation. No derived corollary or semantic-change rule is instantiated in this increment.

Exactly six inherited CORE1 evaluation blocks retain the compatibility classification `LEGACY_NORMATIVE_RESTATEMENT`. Their existing marked normative-intent bytes, applicability, subjects, dependencies and lineage are preserved; the label does not downgrade them to informative text, certify a derivation or create independent override authority. This closed legacy set is not a template for adding more normative repetition. `rule-model.json` declares per-rule classifications and chapter records identifying exact owned rules; material outside those blocks is `EXPOSITORY_RESTATEMENT`. A chapter may therefore combine an owning rule with explanatory text. A count of marked blocks differs from the count of primary owners, and neither is a permanent numerical target. Informative corpus membership or a cross-volume explanation creates no new conformance subject.

Move an existing obligation to its natural owning location deliberately rather than leaving the narrative permanently as a guide above the specification. An unchanged block can retain its anchor, meaning, dependencies and migration atoms while its file path changes; the old location becomes an explanatory reference, not another owner. A split needs explicit ownership and migration accounting; changed obligations need a semantic decision. Chapter ownership records replace the prior temporary prohibition on rules in two named files; a checker validates the selected organization rather than choosing where specifications may live.

A generated delivery-profile view includes applicable obligations plus their transitive definitions, prerequisites and notation. Inclusion for interpretation does not create a new conformance obligation. The complete existing requirement/profile map remains the applicability authority until explicitly replaced.
<!-- /rule:SUITE-CONV-003 -->

LANG-FOUND-005 moved unchanged to Functions in CORE3 and remains there. CORE6 moves unchanged LANG-OP-008 and COMP-OP-008 from Operations to the respective Effects chapters. Their stable IDs, definition ownership, dependencies and migration atoms are retained; old locations now refer to the sole new owners. Modules remains explanatory while its projection mechanism is unresolved. No new governing block is introduced.

The first concepts follow their dependencies: values and ValueSpaces; morphisms and source application; theories with Sorts and operation symbols; interpretation; terms and strict definedness; exact domains; certification and executable use. The new foundations chapter supplies the earlier definitions needed by the operation example. Detailed theory, generic and usage chapters can then expand those subjects without making the reader learn their vocabulary backward.

Fine-grained definition citations are being introduced incrementally. `ExactDomain` and `Interpretation` now have exact marked definition spans inside their existing owning rules. They are definition anchors, not new requirement IDs. The other registered owners remain rule-block references; the register is not an exhaustive dictionary of every noun. Dependency closure still operates on whole rule blocks—precise citations do not silently narrow an adoption unit. Model and realization terminology will receive deliberate definition extraction with their expanded semantic module, not automatic noun harvesting.

Teaching order need not be a topological sort of every word mentioned. An identified intuitive preview may precede its full definition. Required interpretation dependencies, not incidental mentions, determine replacement closure.

The compiler reading sequence follows authority: frontend preservation and binding; semantic concretion; callable, effect and usage audits; target binding; checked optimization disposition; representation; physical ownership; LIR and legalization; execution. Reading order does not prescribe a separate allocation or worklist for every logical boundary. Reuse and on-demand work retain their owning contracts.

<!-- rule:SUITE-CONV-004 -->
<a id="SUITE-CONV-004"></a>
## 4. Name the subject and the applicable capability

Each rule's metadata states its conformance subject and conditional applicability. Subjects distinguish program semantics, source admission, evidence checking, compiler phases, runtime/backend boundaries and suite interpretation. Cross-volume explanations do not duplicate definition ownership.

Keep three questions separate: whether a construct satisfies semantic requirements under its exact interpretation and assumptions; whether a named profile requires support for that case; and whether a particular compiler/configuration, using admitted evidence, actually established acceptance. Mathematical validity alone does not discharge an executable use's evidence obligations. Rejected evidence or insufficient precision alone does not prove semantic invalidity. A profile's required positive acceptance cannot be waived by recording that a compiler failed to establish it.

The language rules own meaning and semantic validity; retained suite/conformance contracts own required profile cases; compiler and evidence contracts own admitted methods and acceptance procedures. These are distinct responsibilities, not three newly executable predicates or an evidence-free route into compilation.

Distinguish delivery profiles, logical schemas, evidence policies, resolution policies, runtime configurations, implementation mechanisms, reference selections and release claims. The eight existing delivery profiles retain their meanings. `FoundationExecutablePreview` is a separately declared narrower release claim; `DynamicModelCapability` is separately enabled; F01–F05 is a finite reference selection. None is a ninth delivery profile.

Profile relations must be named rather than inferred from an ordered list: required conformance, semantic extension, orthogonal capability or release-claim selection. A relation record does not waive its original prerequisite or add an unadmitted capability. Required positive acceptance and negative cases remain governing; rejecting all programs does not satisfy a profile.

Assess source well-formedness, preserved source meaning and artifact/identity compatibility separately. An apparent source extension does not automatically preserve old evidence or persisted identities.

Compatibility assessments compare the exact applicable rule, definition and resolution-policy closures. An explicitly versioned replacement may be a migration rather than a semantic extension. Neither a “later” label nor lack of closure subsumption proves semantic independence. Separately enabled capabilities still retain their shared prerequisites and interactions.
<!-- /rule:SUITE-CONV-004 -->

`profiles.json` remains a compact register referencing the existing applicability map. `rule-model.json` records subjects, conditional source references, definition owners and dependencies. Their declared interpretation fields have draft normative intent under SUITE-CONV-001; their review fields do not. Neither file is a new compiler feature solver or new roadmap gate.

For example, adding another eligible model may make a formerly unique implicit selection ambiguous. The decisive fact is the changed eligible candidate set under the exact selection contract, not whether a release calls the addition “compatible” (`TARGET-ALG-003`; `algebra` LA-08).

<!-- rule:SUITE-CONV-005 -->
<a id="SUITE-CONV-005"></a>
## 5. Keep five outcome perspectives distinct

The following categories must remain distinguishable. A result in one category must not silently stand in for a result in another.

| Plane | What it describes | Examples |
|---|---|---|
| Mathematical semantics | Meaning in an exact interpretation | A term denotes or is undefined; a proposition holds or fails |
| Static establishment and admission | What a compiler/checker established under its contract | Established positive/negative claim, insufficient evidence, unsupported method, rejected admission, interrupted check |
| Runtime Loom behavior | Behavior allowed by the executable contract | Returned value, declared recoverable failure, permitted divergence |
| Execution environment | Events affecting an attempt or its available evidence | OS termination, machine loss, hard OOM, external interruption |
| Implementation/conformance failure | Failure to meet an implementation guarantee | Broken internal invariant, improperly accepted artifact, host panic escaping a guaranteed boundary |

These perspectives are not exhaustive, mutually exclusive variants of one result enum. A handled environmental interruption can have an execution record and no completed static answer. Observing that execution stopped does not, by itself, identify a mathematical result, a language-defined failure or an implementation defect. Compilation resource interruption and deterministic admission limits retain their separate contracts. Catastrophic loss can prevent a completion receipt: missing required evidence blocks acceptance of that attempt without invalidating earlier immutable authority or proving a compiler bug.

Qualified terminology is required where an unqualified word would cross meanings: phase publication, graph/root commit, artifact emission, specification adoption and public release; mathematical evidence, compiler authorization evidence, execution evidence and review evidence; mathematical content identity, declaration identity, specialization identity and evidence identity.
<!-- /rule:SUITE-CONV-005 -->

The remaining collision register is deliberately small:

| Word | Distinctions to name in context |
|---|---|
| snapshot / environment | Semantic input snapshot, source snapshot, resolution environment, host execution environment |
| validation / authority | Formation validity, satisfaction checking, phase permission, review acceptance |
| model / realization | Complete mathematical interpretation, certified model, executable correspondence |
| support | Representable, admitted for checking, executable, publicly reachable, independently accepted |
| type / Sort / ValueSpace | Use the intended category; a host Rust type is not a universal Loom semantic identity |
| domain | A morphism's input ValueSpace versus a partial operation's admissible subset |

<!-- rule:SUITE-CONV-006 -->
<a id="SUITE-CONV-006"></a>
## 6. Replace a closed set of obligations

Partial adoption requires a dependency-closed adoption unit: the selected new rules and semantic modules, exact definition and applicability prerequisites, old clauses explicitly superseded, old clauses retained and any unresolved proposal dependencies. Every transitive governing dependency must be newly adopted in the same coordinated decision or resolved to exact retained adopted authority. Stable IDs and matching fingerprints do not authorize mixing incompatible revisions.

For every affected subject and profile, the adoption record states which new clauses govern, which old clauses continue to govern, and which old clauses cease to govern. A chapter boundary is a reading boundary, not automatically a safe adoption boundary. An unresolved dependency blocks adoption of its affected replacement, not drafting an unrelated section.

The governing-authority inventory extends beyond TARGET IDs. Each normative authority document receives a scoped disposition: `ABSORB`, `RETAIN_NORMATIVE_COMPANION`, `FROZEN_LINEAGE`, `SUPERSEDE` or `OPEN_DEPENDENCY`. These are proposed migration treatments, not present deprecation decisions. Actual absorption/supersession requires complete clause and dependency accounting for the replaced scope. Retained specialized companions stay pinned under their exact authority.

Migration disposition is separate from current authority role. A frozen predecessor may still govern its identified lane. Its exact retained scope must be recorded as governing, not demoted to historical provenance. Historical-lineage-only records supply no current obligation. An unassessed role remains unassessed; filename age, a “frozen” label or absence from the current chapter cannot decide it.

Split migration obligations when consequential conditions can be violated independently. Record subject, conditions, conclusion, exceptions and timing where applicable. Review both added restrictions and added freedoms, including accidental method choice, weakened rejection, lost ordering and recommendations promoted to mandatory gates. Example classifications support review but do not prove equivalence.
<!-- /rule:SUITE-CONV-006 -->

`authority-dispositions.tsv` inventories the known routed and directly cited documents, including nonnormative records with their actual roles. `target-inventory.tsv` still accounts for all 185 TARGET IDs. Both inventories expressly retain partial status. The full transitive authority closure is not certified complete merely by listing the route's records. No old companion is retired by this revision.

A completed adoption closure is intentionally absent while the suite is a draft. Metadata records the absence; it does not turn unresolved alternatives into permission to implement either.

### Decisions, governing rules and evidence answer different questions

The existing [ADR conventions and registry](../../adr/README.md) distinguish normative dependencies, design rationale and assurance evidence. Rule `depends_on` and `open_semantic_dependencies` describe interpretation prerequisites; they do not inventory every unresolved implementation allocation, validation method or scheduling choice. All migrated rules can have an empty semantic-dependency list while an implementation boundary remains blocked on a decision. The [transition account](transition-map.md) identifies those affected transitions without creating a new gate hierarchy.

An ADR can be governed by exact clauses, motivate a proposed amendment, or be put into effect by a scoped act. An implementation can claim to realize a decision; evidence can check that exact claim. These links have different meanings. “Accepted architecture” does not, by itself, adopt a semantic replacement, authorize implementation or verify its correctness. One owner document can perform several acts when it states their exact scope. A selected representation strategy need not become permanent language semantics.

The decision inputs are descriptive review context, excluded from retained normative prerequisites and replacement closure. Their exact registry/record bytes are pinned in the review manifest. The checker generates rule-to-decision backlinks, matches explicit ADR self-identities, and resolves blocker prefixes against the transition account's entries. Their suffixes remain reviewed scope labels, not semantically validated activities. Governing bytes supplied in a checkout or portable bundle receive pin and cited-heading checks; absent portable bytes remain pins-only. These results do not validate clause interpretation, infer implementation or establish readiness. No current implementation or evidence claim is attached to these open records.

Supersession is scoped to an authority version, profiles, lane and explicit effective act, with unaffected authority retained. A later serialization decision cannot silently retire a frozen predecessor encoding. Exact accepted snapshots remain unchanged; a current index can describe later scoped status without editing the old evidence subject. Reconsideration premises explain when to review a choice again, not when to revoke authority automatically.

<!-- rule:SUITE-CONV-007 -->
<a id="SUITE-CONV-007"></a>
## 7. One source corpus, multiple reading views

The versioned source corpus and assembly manifest carry the documentary authority. Rendered reader, reference and delivery-profile views derive from those same sources. They must preserve required definitions and governing qualifications without duplicating independently maintained rules.

Each normative definition has one physical source owner. Chapters arrange reading; semantic modules group coherent definitions and obligations; adoption units identify dependency-closed governing scope. The two books assemble owned material from the same corpus. Moving files or assembling a reader view must not create a second editable authority.

The source convention uses explicit anchors and block boundaries, textual distinctions rather than color alone, and tables read by header association in source row order. CSS or collapsed presentation must not hide a governing condition. Any future included fragment must bind its exact source identity. No renderer-specific behavior may silently change the meaning or applicability of a rule.
<!-- /rule:SUITE-CONV-007 -->

Markdown remains the working format. No publishing engine or generated profile-view feature is selected here. The metadata supplies a dependency closure check and permits later renderings without making a second authority.

The assembly contains an informative module index for Foundations, Expressions and Evaluation, Functions and Callables, AVSs and Matching, Effects and Continuations, Modules and Interfaces, and Operations, each with paired Language and Compiler sections. It groups owned material without introducing a publishing engine or a second editable authority. A purely explanatory chapter can belong to the exact bound corpus without adding governing rule blocks.

<!-- rule:SUITE-CONV-008 -->
<a id="SUITE-CONV-008"></a>
## 8. Read omissions, examples and decisions in scope

Absence from a chapter is not itself permission or prohibition. Consult the exact owning contract and its dependencies. A closed enumeration admits only its specified cases; an explicitly open/versioned extension point admits additions only under its identified extension contract; an outside-this-chapter case retains its other owner; an unresolved decision supplies no new conformance permission. An omission from this incomplete pilot must not override retained semantics or turn an undeclared extension into an admitted capability.

An explanatory example remains informative. A proposed conformance vector identifies exact inputs, prerequisites, applicable capability, governing rules and required discriminating outcomes. It remains subordinate to those general rules and cannot silently add a capability, evidence method or release gate. Any adoption of vectors requires an explicit decision binding their exact normative case fields and applicability; this assembly currently lists candidate vectors as review-only material, excluded from its normative corpus. None has been executed.

Every genuinely new semantic obligation or permission requires an explicit semantic decision with its owning authority. Editorial clarification is not that decision. Keep unresolved semantic changes as proposals and preserve the prior contract; draft suite-organization conventions do not adopt changes to Loom meaning.
<!-- /rule:SUITE-CONV-008 -->

The [candidate conformance vectors](conformance-vectors.json) contain two small rule-derived cases for further review. They are distinct from the chapter illustrations and from any executed compiler test results. The reviewer suggestions and scoped deferrals are recorded in [review notes](review-notes.md).

The [independent review questions](review-questions.md) ask readers to derive decision-sensitive answers from governing closures before consulting example expected-result fields. A question count, matching answer table or passing link checker is not a semantic correctness score. The five open ADRs make their alternative-dependent cases and affected consumers explicit; ordinary wording corrections stay in the review record.

## Review and sources

The maintained documentary checker is `tools/verify_loom_specification_suite.py` in the repository; its regressions are `tools/tests/test_loom_specification_suite.py`. A reading export includes exact copies. Portable checking binds delivered components, identity relationships and metadata; `--repo` additionally checks named repository inputs. Neither mode proves semantic equivalence or compiler conformance.

Review [the worked cases and disposition ledger](review-notes.md), then the [baseline](implementation-baseline.md) and [transition decision](transition-map.md). Examples are informative and unexecuted; their control groups identify the fact that should change the disposition. The ZIP is a repository-relative reading export: outside-repository links and producer-side verification are labeled in its handoff.

The baseline is a frozen record: the move to this directory left its bytes, pin and identity unchanged. Its two links on line 45 were written from the former directory `docs/spec/drafts/specification-suite/` and do not resolve from here. They name the [production-shaped V5 authority](../../compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md) and the [R1 implementation review input](../../audits/USAGE_LINEARITY_CM_I2_P_A_R1_IMPLEMENTATION_REVIEW_INPUT.md); the review input has changed since the baseline pinned it, and the manifest keeps the original pin. The [review notes](review-notes.md) map every former path to its current one.

The draft normative assembly pins the current target, profile map and relevant semantic/compiler companions through exact bindings. The broader review manifest records the documentary route, code, roadmap, historical reading material and the [MG/SSG/PSG proposal](../drafts/LOOM_MG_SSG_PSG_ARCHITECTURE_v0.1-draft.1.md) with their respective roles. That proposal is available to the transition discussion but is excluded from normative prerequisites.

Source keys: `target` is the [coordinated target](../LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md); `algebra` is [local static algebra](../../compiler/LOCAL_STATIC_ALGEBRA_AND_THEORY_INTERPRETATION_SPEC.md); `kernel_addendum` is the [kernel successor](../../compiler/semantic-kernel-v1.3-local-algebra-proposal.1.md); `kernel_base` is its [pinned base](../../compiler/semantic-specification-v1.md); `charter_addendum` is the [charter successor](../../compiler/semantic-charter-v1.3-local-algebra-proposal.1.md); `storage_addendum` is the [storage successor](../../compiler/mastergraph-storage-v1.3-local-algebra-proposal.1.md); `generic` is the [generic substitution handoff](../../compiler/GENERIC_VALUE_SPACE_SUBSTITUTION_SPEC.md); `primitive` is the [primitive/status contract](../../compiler/PRIMITIVE_SEMANTICS_AND_STATUS_SPEC.md). Exact source hashes are in the manifests.

Next: [Values, bindings, and functions](language/01-values-bindings-and-functions.md)
