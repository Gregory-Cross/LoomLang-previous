# Suite relocation: `docs/spec/drafts/specification-suite/` to `docs/spec/suite/`

The owner-requested repository reorganization moves this suite, as its Stage 1,
from `docs/spec/drafts/specification-suite/` to `docs/spec/suite/` (relay record
`c47fb01feebb1a936ca89f9d6bff0498b54e6238325c65dc83cbf3ae0dff05ba`).
Chapter files take reading-order numbers; the map below lists all 37 files.

Changed: file locations and chapter numbering; 243 relative link spellings in
26 suite files; the 124 chapter-path fields in the normative manifest, the rule
model and the suite manifest; the pins and identities that depend on those
bytes; the checker's live link origin; a new visible `historical_link_origins`
record, which must equal the checker's closed allowlist; and the assembly and
rule-model revision labels.

Unchanged: every marked rule and definition block (bytes, IDs and anchors),
ownership, dependencies, lineage, polarity, examples and meaning; the
implementation baseline's bytes, pins, payload and ImplementationBaselineIdentity
`eff6b51f88d590ed1e10382e020774372095bc670cc15cc2e17241cfb4f4f966`; and the
reading-export prefix `specification-suite/`.

The frozen baseline's two links on its line 45 were written from the former
directory and do not resolve from here. They name
`docs/compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md` and
`docs/audits/USAGE_LINEARITY_CM_I2_P_A_R1_IMPLEMENTATION_REVIEW_INPUT.md`; the
README gives working links. While the original baseline snapshot is present, the
checker resolves exactly these two links from the former directory, for
navigation only. The review input has changed since the baseline pinned it: the
pin stays `17a81a9454f9df5662a2c9d252f7c3ab26ae6c0d28e176a18b9c771d390e55e8`
(27,509 bytes), while the file is now
`1c439da24f3506d208891a0cf93713c8184918212d4ea939e2cc201ac35ae77b` (95,050 bytes).
The record supplies no replacement evidence.

Rebinding the edited documents also binds two earlier changes that the suite
never reviewed. `consumer_abstraction_proposal` was pinned at
`4d560fb5e09589dd799390566b5147b6b453b2c3ea6fd56b8c1fc738fef8d75f` (23,431 bytes)
and `live_research_roadmap` at
`6c01e46139282d314ca257a6a8cb01e022009eb87270f9f007fe50de65ac3472` (55,168 bytes);
both now bind their link-edited committed postimages. These are informative
documentary bindings, so this is a documentary refresh, not a review of their
content. The MG/SSG/PSG draft's link was corrected, and only the SHA-256 of its
disposition row was refreshed to the edited bytes; its other fields and every
other row are unchanged.

Historical documents keep their old paths: the CORE9 and CORE11 documentation
integration plans and
`docs/compiler/drafts/target-o0-r1/ORIGINAL_RETAINED_AMENDMENT_DRAFT.md`. Use the
map below.

Codex D reviewed the relocation map (revisions required) and then the revised
construction plan (cleared for patch drafting). The patch's independent review
and its application are recorded outside the suite. This section claims no
adoption, conformance, semantic change or transferred evidence.

| Former path | Current path |
|---|---|
| `docs/spec/drafts/specification-suite/README.md` | `docs/spec/suite/README.md` |
| `docs/spec/drafts/specification-suite/authority-dispositions.tsv` | `docs/spec/suite/authority-dispositions.tsv` |
| `docs/spec/drafts/specification-suite/baseline-source-inventory.json` | `docs/spec/suite/baseline-source-inventory.json` |
| `docs/spec/drafts/specification-suite/compiler/binding-and-semantic-identities.md` | `docs/spec/suite/compiler/01-binding-and-semantic-identities.md` |
| `docs/spec/drafts/specification-suite/compiler/checked-transformation-and-consumption.md` | `docs/spec/suite/compiler/10-checked-transformation-and-consumption.md` |
| `docs/spec/drafts/specification-suite/compiler/checking-summaries-and-incremental-answers.md` | `docs/spec/suite/compiler/11-checking-summaries-and-incremental-answers.md` |
| `docs/spec/drafts/specification-suite/compiler/establishing-callable-authority.md` | `docs/spec/suite/compiler/03-establishing-callable-authority.md` |
| `docs/spec/drafts/specification-suite/compiler/establishing-model-authority.md` | `docs/spec/suite/compiler/08-establishing-model-authority.md` |
| `docs/spec/drafts/specification-suite/compiler/establishing-operation-authority.md` | `docs/spec/suite/compiler/07-establishing-operation-authority.md` |
| `docs/spec/drafts/specification-suite/compiler/preserving-constructors-and-matching.md` | `docs/spec/suite/compiler/04-preserving-constructors-and-matching.md` |
| `docs/spec/drafts/specification-suite/compiler/preserving-effects-and-continuations.md` | `docs/spec/suite/compiler/05-preserving-effects-and-continuations.md` |
| `docs/spec/drafts/specification-suite/compiler/preserving-evaluation.md` | `docs/spec/suite/compiler/02-preserving-evaluation.md` |
| `docs/spec/drafts/specification-suite/compiler/specialization-witnesses-and-erasure.md` | `docs/spec/suite/compiler/09-specialization-witnesses-and-erasure.md` |
| `docs/spec/drafts/specification-suite/compiler/validating-module-interfaces.md` | `docs/spec/suite/compiler/06-validating-module-interfaces.md` |
| `docs/spec/drafts/specification-suite/conformance-vectors.json` | `docs/spec/suite/conformance-vectors.json` |
| `docs/spec/drafts/specification-suite/examples.json` | `docs/spec/suite/examples.json` |
| `docs/spec/drafts/specification-suite/implementation-baseline.md` | `docs/spec/suite/implementation-baseline.md` |
| `docs/spec/drafts/specification-suite/language/avs-constructors-and-matching.md` | `docs/spec/suite/language/04-avs-constructors-and-matching.md` |
| `docs/spec/drafts/specification-suite/language/effects-failure-and-continuations.md` | `docs/spec/suite/language/05-effects-failure-and-continuations.md` |
| `docs/spec/drafts/specification-suite/language/expressions-and-evaluation.md` | `docs/spec/suite/language/02-expressions-and-evaluation.md` |
| `docs/spec/drafts/specification-suite/language/functions-scope-and-callables.md` | `docs/spec/suite/language/03-functions-scope-and-callables.md` |
| `docs/spec/drafts/specification-suite/language/generics-and-staged-requirements.md` | `docs/spec/suite/language/09-generics-and-staged-requirements.md` |
| `docs/spec/drafts/specification-suite/language/modules-and-interfaces.md` | `docs/spec/suite/language/06-modules-and-interfaces.md` |
| `docs/spec/drafts/specification-suite/language/operations-definedness-and-failure.md` | `docs/spec/suite/language/07-operations-definedness-and-failure.md` |
| `docs/spec/drafts/specification-suite/language/structural-algorithms-and-library-contracts.md` | `docs/spec/suite/language/10-structural-algorithms-and-library-contracts.md` |
| `docs/spec/drafts/specification-suite/language/summaries-observations-and-reusable-answers.md` | `docs/spec/suite/language/11-summaries-observations-and-reusable-answers.md` |
| `docs/spec/drafts/specification-suite/language/theories-models-and-interpretations.md` | `docs/spec/suite/language/08-theories-models-and-interpretations.md` |
| `docs/spec/drafts/specification-suite/language/values-bindings-and-functions.md` | `docs/spec/suite/language/01-values-bindings-and-functions.md` |
| `docs/spec/drafts/specification-suite/normative-manifest.json` | `docs/spec/suite/normative-manifest.json` |
| `docs/spec/drafts/specification-suite/profiles.json` | `docs/spec/suite/profiles.json` |
| `docs/spec/drafts/specification-suite/requirement-map.tsv` | `docs/spec/suite/requirement-map.tsv` |
| `docs/spec/drafts/specification-suite/review-notes.md` | `docs/spec/suite/review-notes.md` |
| `docs/spec/drafts/specification-suite/review-questions.md` | `docs/spec/suite/review-questions.md` |
| `docs/spec/drafts/specification-suite/rule-model.json` | `docs/spec/suite/rule-model.json` |
| `docs/spec/drafts/specification-suite/suite-manifest.json` | `docs/spec/suite/suite-manifest.json` |
| `docs/spec/drafts/specification-suite/target-inventory.tsv` | `docs/spec/suite/target-inventory.tsv` |
| `docs/spec/drafts/specification-suite/transition-map.md` | `docs/spec/suite/transition-map.md` |

# Draft13 follow-through: checked structural dispatch, boundaries and numerical refinement

The exact predecessor archive SHA-256
`a13d4d423a405f5bf4a8800307d82ee49633ec0e9e9a7765f5d669af54ab6f6b`
received bounded third-round acceptance: EI18 as the delivered regression
increment and Draft13 as informative documentary integration. This pass applies
only the two reviews' documentary corrections. The acceptance is evidence about
that exact archive, not these postimages, suite adoption, a new Foundation gate,
or compiler implementation status.

The owner selected a bounded September 13 continuation after primary review of
the four recovery uploads and four accompanying messages. The installed Draft10
ledger body is preserved in the cumulative Draft13 apart from revision metadata;
sections 74–88 match the three supplied additions-only accounts. Exact raw
uploads are retained, including earlier claims later qualified by Draft13 §87.
No missing source conversation or reviewer reference ZIP is represented as read
or executed by this integration.

A Sol/ultra documentation worker was assigned three informative chapter
continuations, a [research companion](../../research/recovery/structural-dispatch-boundaries-and-refinable-reals.md),
and the live roadmap's longer-term research section. Primary refinements separate
solver applicability from representation/conversion cost, witness existence from
complete case coverage, and numerical refinement from structural or evidential
refinement. Gosper/Collins remains the target direction; alternate realizations
remain proposals. Correct policies need not produce identical intervals or
search traces. Exact requests, approximate guarantees, tie handling, domain
failure and interruption retain different meanings.

This is explanatory drafting, not a new semantic edition, rule, profile,
compiler representation or implementation authorization. The 44 rule blocks,
two definition blocks, baseline payload, profiles, examples, vectors, migration
maps and retained authority bindings remain the preservation subject. Normative
corpus and review-assembly hashes change because explanatory source bytes change;
the transition comparison identity follows that new corpus, not a new adoption.
The versioned roadmap/gate registry remain exact adopted documentary inputs;
the existing live roadmap owns this research scheduling update.

Verification is documentary and scoped. The pre-edit portable checker passes;
the pre-edit checkout-wide `--repo` check exits 1 because its historical pins
precede changes to one R1 review-input document and five compiler files. Those
six existing mismatches are not repaired by rebasing this historical baseline.
Final receipts distinguish portable assembly checks, current new-input and
preservation checks, checker regressions and that unchanged checkout limitation.
No compiler test, Lean theorem, Gosper engine, LP/SNF solver or supplied recovery
control is claimed executed here. Raw reports' finite-experiment counts remain
producer-reported. This follow-through prose is pending external review, not accepted by a hash
check or by the worker's delivery.

## Historical Draft10: selected correspondence and constructive interfaces

This September 12 successor starts from the parent's checked, amended Draft9
documentary subject. It preserves its prose and appends dated reassessments from
the exact Draft10/synthesis additions and two genuinely new reviews. The repeated
earlier review is a byte-identical input, not a third new review. No new full
mining pass, raw-record amendment or compiler audit is claimed.

RC-503 starts with an explicit polynomial certificate transform under a fixed
domain, ordered constraints and checker policy, retaining the best accepted
evidence. A full syzygy basis remains optional later work; a compositional route
is available only under an admitted policy. RC-504 specifies recursive versus
element holes, ordered fold-summary actions and partial A/B traversal ownership.
RC-505 earns an exact quotient only for a complete closed finite machine.
RC-506 retains exact-claim alternative supports without making truth mutable.

The chapter additions connect those constructions to actual consumers. Imported
correspondence needs a justified interpretation, paired contexts and substitution
soundness, preserving the model's correlated unit/operation selections. Actual
implementation behaviors and progress need more than one matching successful
path. The first authentic Lean closure/two-model/one-law experiment remains
future work, now with two ordinary consumers and explicit assumption policy.

The companion reassessments separate sound inconsistency from algorithmic
completeness; exact join-tree gluing from weak marginals; barrier paths from
complete cut exclusions; fixed-graph gauge invariance from branch changes; and
filtered Morse transport from terminal homology. Invariant kernels need not mix;
state-dependent kernel choice can lose their invariant measure. Disposable cache
state differs from the sole unpublished copy of a result. Resource inequalities
and obstruction certificates remain conditional, source/request-specific claims.

The raw Draft10 and synthesis remain exact research inputs. Their reported
14 Python groups refer to an unsupplied controls ZIP; this integration neither
inspected those executable artifacts nor reran them. External papers supply
narrow precedents, not Loom execution evidence. Existing generic/native target
convergence remains a cross-reference, not newly implemented capability.

All 44 marked rules, two definitions, implementation-baseline identity, profiles,
maps, vectors, retained authorities and adoption/conformance records remain
unchanged by this worker-authored delta. No exposition anchors are added to the
suite's reserved rule/definition anchor namespace. Parent metadata rebinding and
documentary verification identify the new subject separately from any acceptance.
CM/EA/V5 status and ordinary Foundation/W2 dependencies are unchanged.

## Historical Draft9: selected import, realization and constructive cross-connections

This bounded September 12 documentary continuation incorporates the supplied
Draft9 RC-455–502 and its Lean/MM companion, retaining the exact raw inputs and
earlier Draft8/Regina records. It adds actual informative chapter explanations
and a [focused companion](../../research/recovery/lean-import-and-memory-contracts.md),
not another mining ledger or an implementation design gate.

The model pair now follows retained mathematical terms through a selected
interpretation: two Boolean model receivers preserve different units and
operations, and an AND-to-OR translation fails an independent finite oracle.
The proposed correspondence derivation is syntax-directed for a selected grammar,
not a universal proof IR or new finite-evidence policy. Dependency-closed import
can precede executable translation; unsupported material remains recoverable.
Sequence indices and quotient observations receive concrete preservation and
respectfulness conditions rather than phantom-name authority.

The compiler continuation separates semantic move/borrow/permitted duplication
from physical storage and foreign ABI. Unique/shared aliases, transitive escape,
partial construction, finalization/reset and destruction bounds remain different
obligations. One existential successful-step simulation does not establish all
concrete executions. The sole MG/SSG/PSG draft clarifies archive, working and
runtime memory without installing another authority graph.

The Regina companion adds same-subject evidence rechecking, syzygy normal-form
versus cost distinctions, exact finite-undirected minimax/MST reasoning with
diagonal/disconnected/tied cases, datatype one-hole contexts, abstract result
strengths and exploration-sampler versus action-policy separation. Morse
transport and dependency indexes are not folded into same-checker evidence.
Existing exact symmetric TSP ambitions and ordinary-library examples remain.

RC-461/500 and RC-501 are explicitly current **target convergence**, not freshly
implemented generics or backend support. The live roadmap points to the first
authentic pinned Lean closure with two models, one law and an independent bridge
checker, as separately selected future work. It adds no W2-PREVIEW prerequisite
and changes no CM status in response to concurrent unfinished verification.

All 44 marked rule blocks and two definition blocks, implementation-baseline
identity, profiles, vectors, migration dispositions, retained authority inputs
and adoption/conformance records are preserved. The unadopted graph proposal's
informative source digest is refreshed in its authority-disposition row; the
row's role and disposition, and all other migration-map bytes, are unchanged.
Metadata rebinding identifies the
new informative assembly; it cannot transfer acceptance. Primary-source links
support only the named narrow precedents. No Lean export, Rust recursion sketch,
Loom example, MM benchmark or supplied recovery control is executed by this
editorial increment. Review and documentary verification remain separate work.

## Historical CORE11-R1: exact subjects and conditional representations

This final bounded documentary correction applies the three supplied follow-up
reviews. Relation modes refer to a common fiber; recipes retain execution-local
state and observation contracts without requiring a new IR. Branch facts may
activate useful representations, residual specializations and metric completions,
but every relying use retains its feasible family, offset and witness obligations.
Guard strengthening reuses the same proposition, not a newly rebased Argmin.
Compatible producer state, relational information and smaller optional-controller
interfaces provide positive alternatives beside the negative controls.

The third review's subject-transport correction refines the second review's
proposed branch wording; the unsafe broad transfer is not adopted. Remaining
options stay proposals. Exact finite Python controls are reference checks, not
executed Loom cases or performance results. Reviewer-side archives mentioned in
the reviews but not supplied here are not represented as executed evidence.

Predecessor CORE11 archive SHA-256:
`d76225c330a05048bb9dc8b6666daedbd9b6695973776767ad4c35b221b1df50`.
Its 44 governing blocks, rule/definition records, baseline, profiles, vectors,
maps, governing sources and compiler bytes remain unchanged by this editorial
pass. The CORE10-R1 review gap remains open; no external acceptance is invented.
At the owner's request, save this exact documentary snapshot, then park spec
expansion and resume the separately bounded R1 compiler/tooling lane. The live
near-term status owns later implementation progress, not this frozen snapshot.

## Historical CORE11: useful libraries and constructive cooperation

This working documentary increment applies the two supplied CORE11 plan reviews
to actual chapters and one new research account. It adds ordinary clients,
relation modes, typed fold fusion and an eager/early-stop failure control. The
application account develops safe composition of contributions, portable checked
consequences, alternative acquisition plans, complete relaxation coverage, the
two directions of decomposition, exact symmetric-TSP representations and scoped
controller experiments. It includes finite positive and negative constructions;
the experiment programme is not an executed solver integration.

The informative `EX-COOPERATION-CONTRACTS` and `EX-LIBRARY-RECIPES` clusters in
[examples.json](examples.json) record the corresponding controls with explicit
per-case premises. They remain NOT_RUN as Loom examples.

The exact predecessor is CORE10-R1, archive SHA-256
`30d23286f8cd3e97ec40f6621e387987688b59894408f62e6bf946b95e47ef9e`,
suite-manifest SHA-256
`d58ec8e515cb603a1179103939ca3125b856b7da1bf9b68704ac57458883ceca`.
The owner says the second CORE10 ZIP did not reach the reviewers. The delivery
therefore retains its carry-forward diff as well as the new CORE11 diff; neither
CORE10-R1 nor CORE11 acquires external acceptance by this packaging.

All 44 governing blocks, rule/definition records, profiles, conformance vectors,
requirement and target maps, governing sources, graph proposal, implementation
baseline and compiler source are preserved. New examples remain NOT_RUN as Loom
cases even when separate exact Python reference controls exercise their finite
mathematics. Documentary checking and source-package verification do not validate
all prose mathematics or confer a compiler gate. The legacy manifest failure and
the paused implementation handoff retain their separate dispositions.

The latest reviews support proceeding; they are not acceptance of these new
postimages. An earlier R1 review mentioned within one attachment was not supplied
as a separate input, so the new account gives its own explicit constructions.
No new ADR, proof language, geometry mandate, fourth graph authority or W2
requirement is introduced. Detailed review history follows unchanged below.

## Historical CORE10-R1 correction

This bounded correction applies all six points in the supplied CORE10 review
to the installed CORE10 text. Its exact predecessor archive has SHA-256
`6b96479be3cab1e3947d6b62db5fa9dcd0812bd4dc4aa8ad58291f2eddca2d0e`.
The feedback's cited passages match those preimages; it is not treated as an
acceptance record for this revised wording or as compiler repair authority.

The language lesson distinguishes constructing a richer summary from upgrading
an existing one: missing facts need source access or another admitted acquisition
route. The compiler lesson follows a two-edit unchanged-answer control whose
selected dependency changes, distinguishes exact from relational result
contracts, and ends with a usable checked result rather than a research schedule.
The research account retains that schedule, adds full-input and lossless encoded-
input baselines, and separates semantic adequacy from a measured usefulness claim.
The graph permits exact selection in a justified bounded candidate space without
confusing ranking with semantic authorization. Earlier chapters link to the
summary derivation instead of maintaining parallel mathematical definitions.

Refinements make the controls precise: dependency supersets may be conservative;
base-b encoding fixes its domain and leading-zero handling, and payload growth is
worst-case rather than uniform; exact selection of predicted scores is not proof
of fastest execution. Initial acquisition, retained source and subsequent update
costs remain visible. No lossless-summary prohibition, universal result enum,
new public interface or support obligation is introduced.

All 44 governing blocks and their rule/definition records, profiles, vectors,
requirement/target maps, migration dispositions apart from the graph byte binding,
governing sources, implementation baseline and compiler source remain unchanged.
The informative example register retains NOT_RUN status. Any standalone Python
controls in the delivery check illustrative finite mathematical models, not Loom
execution, a completed discovery experiment or compiler conformance. The archived
receipts distinguish those checks from the inherited failing legacy gate and the
separate R1 implementation stream. No external acceptance of CORE10-R1 is claimed.

## Historical CORE10 increment

The next narrative pair develops a complete small example: a compositional
sortedness annotation loses the information needed for unrestricted minimum;
an enriched annotation restores that query with an inductive construction.
The compiler companion separates composition from result factorization, binds
incremental answers to new queries, and explains the limits of private plans.
These chapters are explanatory successors, not new rule owners. CORE9 review
corrections are incorporated into this ordinary increment rather than delivered
as a separate correction-only package.

The supplied next reviews inspect the CORE9-R1 postimages and retain that
increment as a working documentary basis. The exact predecessor archive is
`4515a56838d97ce7fd98df2fbaca7c0dc796bb957cdbfd8e72bd03b88fadf4fa`.
That acceptance is not suite adoption or compiler/LoomLab implementation
acceptance. This CORE10 postimage has not yet received external acceptance.

This ordinary writing pass completes the first-element/minimum consumer:
the preserving update permits the shortcut, the breaking update makes it wrong,
and an independently valid scan remains available. A separate unsorted example
shows why false sortedness alone does not imply that the first value is not a
minimum. The recursion-scheme table retains its common status only once.

The companion adds relational cost information as an alternative to tighter
independent enclosures. An established pointwise difference can decide dominance
despite overlapping marginal ranges; empirical correlation cannot. LoomLab's
reporting account distinguishes completed zero-optimum runs from noncompletion
and requires like-for-like contributing subsets when interpreting aggregates,
without selecting a penalty policy or claiming a demonstrated ranking bug.

The [numeric-domain ledger](../../research/loomlab/inherited-numeric-domain-findings.md)
records the inherited exhaustive-oracle overflow assertion and maximum-weight
MST sentinel collision. Both findings are source-traced, not new Rust executions;
reachability in the selected corpus is not established. Their repair needs a
separate contract and authorization.

The [research account](../../research/recovery/consumer-relative-abstractions-and-plans.md)
connects consumer-relative sufficiency, observation projections, compositional
summary discovery, checked semantic updates, private justification hypergraphs,
typed algorithm plans, query/change sensitivity and certifying producers.
Extended costs remain a lower-priority alternative, not a silent numeric repair.
The graph draft links these mechanisms to its existing workspace and stability
boundaries; no new permanent MG ontology, universal planner, proof language or
tenth capability family is selected.

All 44 governing rule blocks remain byte-identical to CORE9-R1. Definitions,
dependencies, applicability, profiles, vectors, migration decisions, governing
inputs, implementation baseline and open ADRs remain unchanged. Changed chapter,
graph and transition bytes receive fresh documentary bindings, including the
graph's hash in the otherwise unchanged authority-disposition row. Explanatory
examples remain NOT_RUN; standalone arithmetic checks, if reported, are separate
from Loom execution and conformance. The exported receipts state their actual
scope, including inherited failing gates rather than an overall pass.

## Historical CORE9-R1: precise controls and constructive summaries

The supplied review binds CORE9 archive
`6d23a97b271a92ad53a0e18d34c41878959bc452abd3b7feb3ed86c64cba9203`
and accepts it as a working documentary increment with bounded corrections.
Its independent scope includes the six new chapters, companion, rule relocations,
relevant inherited CORE8 changes and graph/LoomLab integration prose. It does not
adopt the suite or establish compiler/LoomLab implementation correctness. Its
source-package round trips and repository-dependent checks remain producer
evidence. Earlier review-history qualifications below are retained as history,
not assertions that no later CORE9 review occurred.

This revision splits EX-BOUNDARY-DOMINANCE.3 (strict costs, all feasible results)
from .4/.5 (explicitly replaced non-strict costs, all-optima/canonical requests).
It sharpens exact decision answers versus operational completion, qualifies
mathematical content versus evidence-sensitive research identities, and adds
incremental sortedness maintenance. EX-PROPERTY-TRANSPORT, EX-STAGED-SORTEDNESS
and EX-CHECKED-SUMMARY gain the corresponding discriminators. All 56 clusters and
174 cases remain informative and NOT_RUN; independent Python math controls are
separate evidence, not executed Loom examples.

Only LANG-OP-003's heading changes inside the 44 governing blocks. The other 43
blocks, all substantive rule text, dependencies, applicability, lineage and
definition ownership are preserved. Two redundant empty headings are removed;
the recursion table now identifies requirements without claiming complete
interfaces. No selected F01–F05 support, target obligation or semantic permission
is added. Profiles, vectors, migration tables, baseline bytes/identity, governing
inputs, graph draft and all three open ADRs remain unchanged.

The companion develops the summary-to-continuation intersection, insufficient
boundary connectivity, certified enclosure pruning, finite stable abstractions,
and an explicit restricted pseudometric quotient/expansion. These are proposed
mechanisms, not new capability families or W2 prerequisites. The supplied five
reference experiments reproduce their reported results; the separate supplement
adds continuation and witness controls. See the [probe account](../../research/recovery/probes/README.md)
for exact finite scope and historical versus fresh runs.

A bounded read-only audit resolves the inherited metric wording: current
`is_finite_metric` already checks positive separation; the missing prose does
not identify a source defect. LoomLab01 now names that check. LoomLab03 records
positive-optimum requirements and distinct lower-level zero-optimum handling.
No unified reporting policy, quotient adapter, serialization format or source
repair is selected. Existing missing-spec-path/launcher failures of the legacy
manifest gate remain separately reported; documentary success cannot close them.

## Prior increment history

# CORE9 coordinated documentary increment

This is the actual chapter-and-companion increment, not another planning pass.
It adds three Language/Compiler pairs, relocates thirteen existing rule owners,
and connects the sole graph draft and LoomLab 00–05 to the recovery companion.
All 44 rule identities, substantive bodies, dependencies, applicability,
definition ownership and lineage remain. Numbered headings and any required
link destinations change only to support relocation. The baseline files/identity,
profiles, candidate vectors, migration tables, retained governing sources,
decision registry and three open ADRs remain unchanged.

The descriptive authority inventory refreshes only the changed graph draft's
content hash; its unadopted role and every other disposition field are preserved.
The historical baseline inventory deliberately keeps its historical graph hash.

The current contribution includes static/branch/reusable establishment without
a mandatory witness object; sound sufficient recognition distinct from decision
and production; selected-order and slice/concatenation controls; all five
recursion schemes; concrete accepted-root consumption; complete boundary answers
followed by justified compression; shared construction DAGs; abstraction repair;
and an opportunity/cost account using existing LoomLab boundaries.

The checked-translation derivations and unchanged supplied Python probes are
research examples. Their external execution receipts report finite math checks,
not Loom conformance, timing or an implementation result. Other examples remain
NOT_RUN. CORE9 adds the informative clusters EX-MODEL-ALTERNATIVES,
EX-STAGED-SORTEDNESS, EX-PROPERTY-TRANSPORT, EX-CHECKED-SUMMARY,
EX-BOUNDARY-DOMINANCE and EX-COMPACT-CONSTRUCTION. Their prerequisites do not
assume the property or preservation conclusion a negative is meant to refute.

## Consolidated review boundaries

CORE8 was deliberately not sent through a standalone external review. Its exact
postimage is the immediate editing predecessor, not an accepted checkpoint.
The CORE9 package supplies that comparison and a net comparison from the
hash-bound externally reviewed CORE6 archive. It additionally supplies CORE7's
preserved local archive and net comparison: the external CORE7 text accepts the
increment but omits an exact archive hash, so that local candidate is not claimed
cryptographically bound by the review. CORE7/CORE8 changes are consequently
visible rather than hidden behind a global accepted-predecessor label.

The graph has its own reviewed input hash and review text; the current graph
already incorporates an earlier unreviewed revision. Its full net changes from
that bound input are supplied separately. No source-bound external review anchor
was established for LoomLab 00–05 during this bounded review-history lookup;
their preimages and complete current text are included as inherited-unreviewed
material. The new companion/probe sources are new review scope. Existing ADRs
are unchanged and open, bundled for context rather than relabeled as accepted.
See the package's component review ledger for exact paths, hashes and limits.

Structural checking validates identities, owner coverage, link destinations and
the recorded decision relationships, not the truth of prose or complete semantic
migration. Cross-review is model judgment, not external acceptance. Compiler
source, Git state, governing decisions and release gates are outside this edit.

## Prior increment history

# Working specification suite — expansion and review dispositions

## Current work: CORE8 traceability hardening and AVS contrasts

The supplied CORE7 review accepts that working documentary increment, archive SHA-256 `4da9fde9721c85da95f129323a2d114e3c27d50dc132b7d2736065f2401b0a5e`, review manifest `735ed6a49cc20591eed191d063dca4a8b6dc70cdf5a355462c451bb61b5de1b1`. Its acceptance is retained, not transferred to CORE8 or treated as semantic adoption.

CORE8 resolves two demonstrated rehashed inconsistencies: a nonexistent blocker transition and an ADR identity different from its registry entry. The checker now requires one explicit self-identity declaration and resolves blocker prefixes only against actual Comparison-view entries. Reviewed suffix labels remain uninterpreted scope text. Portable bundled governing bytes now receive the existing pin and heading-existence checks; clause interpretation remains a review responsibility. Tests include missing/duplicate declarations, malformed references, incidental non-entry ID mentions, stale governing bytes and rehashed missing headings.

The AVS pair distinguishes constructor introduction through semantic injections from elimination through `Case`, including Empty's semantic Unit payload without an implicit source argument. It adds equal-payload First/Second controls, borrowing/consuming linear-field controls, and failure before completed construction. All are informative and unexecuted. The negative consuming arm does not assume successful arm usage; wildcard binding cannot discharge a transferred Ticket obligation. StoredTag remains the first materialized-family profile, not a universal requirement to materialize every constructor.

Repeated projection, opaque-continuation alternatives and erasure-allocation explanations are shortened at dependent locations. Formal projection/composition stays in Compiler Evaluation §4; complete outcome traces stay in Language Effects; the opaque counterexample/remedies stay in Language Modules §6; the F05 producer/validator account stays in Compiler Callables and ADR 002. Local semantic qualifications remain beside the affected claim.

All 44 governing blocks, rule records, baseline files and baseline identity remain unchanged. All three ADRs and their registry entries remain byte-identical and Open/ResearchOnly; only their conventions explain the new mechanical checks. No selected-F05 allocation, public-interface design, evaluation-order decision, compiler implementation, adoption or gate advancement is supplied here. Exact check results are packaged separately at their stated scope.

## Prior work: CORE7 retrospective boundaries and AVS narrative

CORE6 is accepted as a working documentary increment for archive SHA-256 `41ca5569aca28c17e410a1db0bd479eb01c7ff28f377c4109f9797af3189fa67`, review manifest `86199498fdb530c68127f4485ca5452cf306617681f5b336c770ba231f16f926`. That acceptance is preserved; it is not adoption of this suite, compiler conformance or acceptance of CORE7. The owner asks that the second review's broader guidance be applied retrospectively throughout the suite.

The primary review's bounded correction is incorporated: public mathematical result correspondence is distinguished from an assertion conditional on an actual normal execution. F05's defined graph refutes the mathematical False-result claim; a runtime counterexample additionally needs the admitted realization/outcome contract establishing the normal return. The prior cluster retains its outcomes but now names their mathematical subject exactly.

| Meta-review area | Applied retrospectively | Remaining scope |
|---|---|---|
| Open decisions versus semantic dependencies | Charter and transition account distinguish semantic choice, allocation, validation gap and scheduling; link each open record to its blocked transition | Empty semantic dependencies do not mean implementation readiness |
| Normative authority, rationale and evidence | Existing ADR registry extended with three source-pinned ResearchOnly/Open entries and readable ADRs; governing and affected-rule links remain distinct | No semantic adoption, implementation/evidence claim or supersession is asserted |
| Code/rule/rationale traceability | Binding and operation-publication chapters explain authority-boundary annotations and canonical rule ownership; current stable marker pilot retained; backlinks generated from forward records | No compiler annotations changed; link resolution does not verify code |
| Opaque continuation information | Functions, Effects and Modules in both volumes qualify visible-control-flow examples and explain the information-loss probe | Normalization, outcome state, hidden continuations and rejection remain alternatives |
| Early erasure | Operations and Callables distinguish proof removal from computational data/control; selected-F05 ADR enumerates early claims, residual premises and missing producer/validator allocation | Leading conditional-contract allocation unselected; no early G-01 obligation deferred |
| Observation scope and phase composition | Expressions, Operations, Effects, Modules, Callables and AVS companions point to the compiler preservation account | Equality projection is directional; different-domain refinement needs its own checked relation; no proof calculus selected |
| Law semantic setting | Foundations introduces the issue; Operations gives the strict projection counterexample; compiler Operations and AVS explain executable correspondence | Law-catalogue organization proposed; no global categorical-rewrite permission |
| Decision-sensitive review | New independent questions cover all six traceability perturbations and semantic boundary cases; bounded checker mutations test supported metadata behavior | No count is a semantic-quality measure; rich effect/supersession/implementation confirmation remains outside checker scope |

Every one of the twelve earlier chapters was inspected and updated where relevant; both new AVS chapters follow the same distinctions. Metadata and examples are checked alongside prose. The implementation baseline, profiles, candidate conformance vectors and migration tables were inspected for applicability and deliberately left unchanged. All 44 governing rule blocks, their exact meanings as retained claims, and the existing dependency/definition/applicability records remain unchanged; the rule model adds only the two new exposition-only chapter records and component revision. No semantic equivalence proof is implied by byte preservation.

The ordinary new Choice/Full/Empty program advances the common-core narrative through named constructors, exact injection paths, exhaustive selected-arm matching, explicit borrowing/consuming modes, and validated physical constructor maps. It is informative pseudocode, not a new parser fixture, generic implementation, production source vertical or release claim. Examples remain unexecuted. The current 147 migration atoms and 185 TARGET IDs retain their partial accounting; this is not complete normative migration.

The exact governing sources, compiler source, historical decisions/acceptance, frozen lanes, Git state and retained baseline are preserved. Only the live decision registry is extended, preserving every existing record; new ADR documents are review inputs, not normative companions. Portable checks without repository or bundled decision context explicitly report decision checks unavailable. Archive and repository checks bind the delivered decision inputs; their results remain documentary. No Cargo/compiler matrix or example execution is claimed by this increment. Gate planning still identifies the unrelated dirty compiler lane's obligations; those gates are omitted, not declared passed for this documentary task.

Historical relocation details remain here and in provenance instead of leading the teaching: LANG-FOUND-005 moved to Functions in CORE3; LANG-OP-008 and COMP-OP-008 moved to Effects in CORE6. Their stable IDs and governing bytes remain intact.

## Historical CORE6 work: complete outcomes and checked public projections

CORE6 follows the two CORE5 reviews as bounded documentary instructions. The CORE5 archive `c36578cfcdb6a5acdec51ca16c377016f7707fc3a1e5817c87eaab689c3b195c` remains preserved. These recommendations and internal readback are not external acceptance of the new postimages.

The shared scope of EX-RESULT-COMPOSITION now fixes the operation, interpretation and realization while allowing the application, requested statement and established justification to vary. Its prior particular-versus-universal outcomes are unchanged. Fixed-F05 public projections now include both a widened-input counterexample and a false normal-result claim; public validity is not assumed while checking it.

One complete Effects trace connects entered body, A, overflow, authorized close, C, completed failure return F and immediate caller handler H. Close explicitly completes and has permission to set still-available external S=True; saved immutable v remains False. Omitting close in favor of physical freeing loses authorized discharge and observations. The public failure promise that original R survives every overflow is refuted by that same post-entry path. A success-only guarantee does not establish failure state, return existence or resources. No new failure behavior is attached to F05.

Both feasible overflow origins also reach one common handler. Retrying original R fails on the discharged path; ignoring the still-owned linear R and exiting without a consumer fails on the pre-entry path. A valid continuation retains the distinction or uses separately admitted recovery. A short stipulated infinite path does not return to its caller and is neither inferred from timeout nor treated as discharge. Wide path matrices are replaced by individual four-part traces.

Modules begins with an ordinary illustrative Arithmetic import, then separates binding/linking, reusable-interface validation and admitted mathematical claims. Fixed I0 and I1 satisfy one weak public contract but remain distinguishable by their returned value; deliberate version admission, contract-only client-proof reuse and transformation equivalence are distinct claims. No replacement, reuse or binary-compatibility mechanism is adopted. The accumulator-progress example is deferred in the existing transition account without weakening the positive S1/S2 join.

Two existing rules now have their natural Effects owners: LANG-OP-008 and COMP-OP-008. Both retain their exact governing bytes, stable IDs, dependencies, subjects, applicability, lineage and definition ownership. Old locations and links refer to the new owners; chapter records and path-bearing rule metadata are updated. All 44 governing blocks remain byte-identical, and the 147-atom migration map remains unchanged because its references use stable IDs. This is owner relocation, not semantic adoption or migration of unresolved projection/erasure rules.

All new example records use the existing schema and remain NOT_RUN. No compiler, checker or test-source change is needed. The implementation baseline, retained authority, profiles, candidate vectors, migration tables and Git index remain preserved. Documentary checks bind exact bytes and validate their named structural scope; they do not execute examples, prove complete derivation, confer conformance, or advance production beyond its existing stop.

## Historical CORE5 work: path-specific effects and usable module interfaces

The CORE4 reviews request bounded clarifications and substantive chapter writing, not a compiler defect repair or documentation-framework redesign. CORE4 archive `7d86aa5e646d1b7d6a8ab0bb7f0463ead76155bd757b556fd6c6b705dd528541` is preserved. Their recommendations are not independent acceptance of these new postimages.

The `p(t)` case now names a use-authorization attempt with insufficient supplied justification and no completed negative determination. A separate universal Bool-input claim has the counterexample True. Symbolic arguments do not prescribe checker outcomes. The early-erasure story now follows the selected Foundation-1-R1 F05 interpretation and realization on its entire domain `{False}`. Field sketches distinguish available inputs, checked claims, carried requirements and later obligations. The selected handoff's producer/validator allocation remains unresolved; admitting a checked-I64 model bridge is separate work, not an added preview prerequisite.

The new Effects/failure pair follows observable prefixes, permitted retries that repeat effects, the same status arising before and after a stipulated transfer point, facts across intervening calls, and continuation joins. It includes the positive path-correlated S1/S2 join as well as missing-accumulator and failed-recovery cases. Argument computations are explicitly assumed not to alter R in the pre-entry control; absence of invocation transfer alone is not generalized to preservation of every permission. Recovery constructs and per-call transfer/rollback policies remain stipulated examples, not new universal source semantics.

The Modules pair separates fixed implementation selection, private validation dependencies, public names, client semantic eligibility and usable public preconditions. It contrasts public `x=False` with an inaccessible private-domain condition, without declaring that condition false or the library globally invalid. Public interface projection and reuse require their owning validation/context contracts. Neither opaque trust nor reproving every private body on every ordinary call is adopted. Operation/model parameters, interface syntax and wire format remain unresolved.

Functions retains the construction/invocation/outcome storyline and links outward. Its detailed fixed-export discussion now lives in Modules; no governing anchor moves. The unused-binder argument stays in the transition account for a later Generics/theories chapter, with a focused module-context cross-reference. No new framework, frame-rule mechanism, status code, runtime provenance record or graph architecture is selected.

All 44 governing Markdown blocks, their owners and existing per-rule metadata remain unchanged. Four expository chapter records and two informative module-index entries are added using existing schemas; the checker is unchanged. One regression's fixed chapter counts are replaced with counts derived from the delivered chapter files, so adding an expository pair does not require changing a permanent eight-chapter assumption. The same example schema carries the added documentary cases, all NOT_RUN. The implementation baseline, profiles, vectors, migration tables, retained semantic authorities, compiler source and Git index are preserved. Documentary checks and internal readback do not prove complete semantic derivation, implementation support, conformance or owner adoption.

## Historical CORE4 work: callable outcomes and continuation authority

The CORE3 reviews retain the direction and request sharper examples; they are not acceptance of these CORE4 postimages. The prior ZIP `ef245a1f855a5d1ee60e821a6c34b1f341b37a08b4352ae57facd884dfe4fbfb` is preserved. This increment changes exposition and its existing example records, not governing clauses or implementation.

The Functions story now follows construction, invocation, normal return or failure, and the next proposed use. `cMax(1)` distinguishes recoverable overflow and no normal result from environment ownership and retry, which require an exact outcome/transfer contract. Two conditional controls expose that missing decision without selecting a universal transfer point. Sequential repetition's positive control explicitly uses normal return and retained use permission, not a general recovery promise.

The compiler chapter works through one selected checked-addition operation under a conditional local-algebra/generic realization bridge. It identifies pre-erasure model/realization/use authority, residual exact-use requirements and later audit fulfillment. The exact producer/validator allocation remains unresolved; neither the primitive table nor a later audit silently supplies the missing bridge. Applicable G-01 authority still belongs before erasure.

New examples distinguish successful-result shape from the fact needed by the next call (`p(False)=True` makes the outer application in `p(p(False))` off-domain), and individually sound consuming contracts from a jointly usable sequence. The latter assumes well-formed individual descriptions, not a successful combined UsageLinearity audit. Separate roots remove that particular conflict, not all program obligations. Fixed exported `M.p` remains distinct from an ambient same-name operation; an explicit parameter `q` remains an abstract future alternative requiring its own admitted contract.

The existing indirect-call cluster now includes a feasible, reached crossed pair in addition to the precise safe relation and its coarse unproved abstraction. Only the reached bad pair establishes the actual violation. State examples distinguish an immutable saved `False` after mutation from a distinct fresh `True`. Metadata corrects `build_callable()` to the chapter's zero-argument sketch. Conditional validity is not evidence that its premise is satisfiable.

Reentrancy and unused-context transport are recorded as focused follow-on work in the same transition account. The former has only a conditional illustrative policy, not selected source semantics. The latter gives a vacuous-context counterexample without claiming a constructed proof or admitting a new fixture. Migration commentary has moved out of the chapter opening and into a collapsed provenance note. No documentation-framework expansion is needed.

All 44 governing blocks retain their exact bytes and owners. The rule model, migration maps, schemas, checker and regression-test source remain byte-for-byte unchanged from CORE3; only records in the existing example schema are extended. The implementation baseline, profiles, candidate vectors, retained authorities, compiler source and Git index remain unchanged. Expected examples remain NOT_RUN; documentary checks do not prove semantic equivalence, source conformance, complete migration or external acceptance.

## Historical CORE3 work: conditional callable authority and owner relocation

CORE2's direction is retained, with documentary corrections requested rather than a compiler defect finding. The prior ZIP `7d530bd89d0aba055173c6aa969c447788bf092d488ac14fbf7b48257a946668` is preserved. The two new reviews are not described as unconditional acceptance of every CORE2 example or as acceptance of these new postimages.

The immediate corrections separate the preservation examples' common valid-input prerequisites, case facts, proposition and expected result. The checked-overflow mismatch is REFUTED; missing resource-correspondence evidence is NOT_ESTABLISHED. Neither negative inherits the positive case's successful-preservation facts. These are documentary expected results, not executed observations. Invocation-fact examples now use COMP-OP-006 as decisive and retain COMP-OP-005 realization as a prerequisite.

The Functions narrative now develops the shared body/capture example before its vocabulary tables. Interface requirements, construction/flow facts and audited fulfillment are separated. A checked conditional body can be a complete answer; calling contexts must establish or validly transfer its premises, and dynamic execution need not repeat proof search. The compiler account distinguishes what must be established before erasure from retained requirements and later audit fulfillment. It neither weakens G-01 nor presumes the later audit while constructing its input.

Discriminating examples cover lifetime, invocation multiplicity, relevant-state validity, candidate/argument correlation and construction frequency. Initial profile restrictions remain; hypothetical interfaces or future state/capture contracts are not newly admitted. The application-order question now includes the callee, arguments, capture-producing expressions and partial-application stages. No order is selected by this edit. The optimization positive derives its arithmetic/range/status conclusion and discharges the remaining obligations under an explicit context, rather than assuming complete equivalence as an input.

LANG-FOUND-005 moves byte-for-byte from the foundations to the Functions chapter, retaining sole ownership, its stable ID, definition ownership, applicability, dependencies and A097–A099 mapping. The old location is an explanatory link. Existing mapping rows remain correct because they name the stable anchor, whose path is rebound in the rule model. No new normative atom or governing rule is introduced. Only the charter classification block changes wording; other governing bytes are preserved. This is one bounded owner relocation, not complete Functions migration or suite adoption.

The checker now validates declared chapter-owned rule sets rather than hard-coding two permanently exposition-only filenames. Its preservation-case checks validate record structure and expected-result distinctions, not logical consistency of arbitrary prose. The baseline, profiles, vectors, retained authorities, compiler source and Git index remain unchanged. Full migration, derivation completeness, compiler behavior and conformance are still unestablished.

## Historical CORE2 work: functions and callable interfaces

CORE1 is accepted as a working specification increment for ZIP SHA-256 `c54cabbebeb6cd9b9233b99bdd66aee86ddc39c5471c2fc3014f9bbbe6700352`. The first external reviewer independently verified its portable directory/archive reports, all 35 tests and selected pinned source clauses; repository-dependent checks and whole-checkout preservation remained producer evidence. The second reviewer accepted that mechanical result and supplied semantic/editorial refinements. This acceptance is documentary, not suite adoption, full equivalence or compiler conformance. The archive is preserved, not repackaged as a correction-only revision.

The new [language](language/03-functions-scope-and-callables.md) and [compiler](compiler/03-establishing-callable-authority.md) pair develops ordinary functions before large model-resolution chapters. It uses the existing noncapturing fixture and abstract `make_adder` to distinguish declaration, bound occurrence, semantic specialization, capture construction/value, call site and invocation. Qualified shape, behavioral, protocol and usage vocabulary does not prescribe one combined record or universal runtime identity. Exact domain, restricted callable precondition and separately specified checked/status wrapper remain different.

The new pair is exposition, not another collection of normative restatements. Existing rule ownership and all 44 prior governing blocks are retained except the explicitly revised charter classification convention. The six inherited evaluation restatements are preserved as an identified legacy set, not silently promoted to derived proofs or downgraded. New primary obligations, derived corollaries and semantic proposals require their stated separate treatment. Complete dependency/applicability proof is not claimed by the machine metadata.

The compiler pair uses “input authority / authority gained / still not established” tables. Its analysis vocabulary distinguishes exact, may/upper-bound, must/lower-bound and conditional or unestablished results. The polarity is tied to the advertised universe: a lower bound on possibilities is not a guarantee of occurrence on every execution.

The preservation chapter adds fully conditional constant folding before dead-computation elimination. It retains valid predecessor/candidate requirements and complete failure, effect, usage, resource and other applicable correspondence obligations. Contract-derived traces no longer call themselves recorded runs; the production stop is attributed to the baseline's exact descriptive review state.

Sibling-argument evaluation order has an explicit open-decision comparison in the transition account. Deterministic source order is a reviewer preference, not an adopted rule. Deliberately unspecified and contract-specific alternatives remain visible; an unresolved question grants no reordering permission. Named traversal order is not generalized to every call.

The current 147 migration atoms remain unchanged: new exposition is source-linked teaching, not additional normative migration. The stale descriptive `selected_atoms` count and immediate predecessor review identity are refreshed to describe the actual assembly. Neither change transfers acceptance. The implementation-baseline files/identity, profile register, candidate conformance vectors, retained authorities and compiler source remain unchanged. No compiler tests or example executions are part of this increment.

Remaining expansion includes AVSs/patterns, broader modules, generics/specialization and the dedicated effects/usage account before deeper model/evidence treatment. Definitions are still extracted incrementally; no publishing platform, normative projection identity or automatic semantic proof machinery is introduced.

## Historical CORE1 work: first common-core module

REV4 remains the accepted working pilot, bound by ZIP SHA-256 `4cc56698857fc89d4becd7a231f6408a0edbe1ddc4141110f36d001d1135bc75`. The two new reviews independently accepted its portable integrity and 15 regressions. This first expansion preserves that historical acceptance; it does not claim that reviewers have accepted the new postimages or adopted any replacement authority.

The paired [Expressions and evaluation](language/02-expressions-and-evaluation.md) and [Preserving an expression through compilation](compiler/02-preserving-evaluation.md) chapters follow the existing `double_plus_one` program. Six subordinate rules connect exact application shape, strict/selective evaluation, checked failure, source fidelity, ordered audit and transformation correspondence to retained owners. The working assembly now has 44 rules, 147 partial migration atoms, 12 illustrative clusters and 39 unexecuted cases. All 185 TARGET IDs remain accounted for; no full-clause equivalence or complete migration is claimed.

The secondary review's concrete corrections are incorporated:

- Strict preflight rejects duplicate JSON keys at every nesting level and nonstandard numeric constants in every bundled JSON file, including descriptive/baseline material. The old checker accepted six such adversarial mutations; these are preserved as pre-repair reproduction evidence.
- Manifests own independent `assembly_revision` labels. Current machine companions use `component_revision`, initialized to this actual schema correction rather than backdated. Unchanged future components retain their bytes; neither component nor normative assembly revision must equal the review assembly's revision. Global chapter banners are removed once. Historical baseline/transition labels are preserved.
- The nullary example now names a result Sort interpreted by an empty carrier, arity zero and context `[]`, then separately explains the derived categorical Unit source. It introduces no unary Unit call or source capability.
- Example cases separate explicit prerequisite rules, an optional decisive rule and retained supporting source clauses. Empty-context/carrier conclusions explicitly retain K-01/K-02 support instead of claiming that one new rule fully owns them. A decisive rule is not a complete authority or migration claim.
- ExactDomain and Interpretation have two precise definition spans inside their owning rules. Other registered definitions remain block-scoped; dependency closure has not been narrowed to these spans, and the definition inventory is expressly incomplete. No automatic noun or dependency inference was added.

Among the 38 prior governing blocks, 35 are byte-identical to REV4. SUITE-CONV-002 changes only the draft revision-ownership convention. LANG-OP-001 and LANG-FOUND-003 gain definition delimiters/anchors and paragraph boundaries around existing words; no words in their governing prose change. The six new blocks are source-derived subordinate restatements, not new semantic decisions. Fine-grained anchors support exact citations now, not a new adoption or profile-rendering engine.

The implementation-baseline files and identity remain byte-for-byte unchanged from REV4 (and REV2/REV3). Compiler sources, adopted companions, source profile requirements, production stops and acceptance records remain outside this edit. The current module is a reviewable expansion, not a claim of Public Language/W2 readiness. The two candidate vectors remain unadopted and unexecuted.

## Semantic readback before replacement review

For each expanded module, reviewers first answer these questions from the new chapters without consulting the old target during that readback: what is valid; invalid; merely not established; required by the relevant profile; legitimately rejectable; at which boundary; which observable behavior must survive; and which new statement controls each answer. Then compare those answers with the exact retained authority closure. Answers and discrepancies belong in scoped review evidence, not a new normative registry.

Each new pair uses this exercise as an editorial check. It is not yet mature replacement scope: full module/profile coverage, complete definition/dependency accounting, owner semantic review and explicit adoption remain separate. Informative diagrams explain preservation and boundary tables distinguish what is established from what is not; neither substitutes for governing conditions.

## Historical CORE1 limits

Bindings/functions/modules, AVSs and patterns, and generics/specialization remain the next paired expansions; theory/model/evidence detail follows their dependencies. The present chapter previews matching only under its retained obligations, not as a completed AVS specification. Model and executable-realization definitions need deliberate extraction when that module expands. A normative-projection identity, complete dependency inference, automatic profile rendering, adopted vectors and a publishing platform remain deferred as the reviews requested. No further architecture-design round is introduced.

## Historical REV4 dispositions

The material below describes the earlier REV4 correction and its counts, not the current expansion.

Revision `suite-pilot-2026-09-10.4` applies the latest review's bounded corrections to the verified REV3 delivery (`72e5e1a2…9e040a`). That review closed the previous delivery mismatch. This pass does not reopen the suite architecture or repeat the earlier revision.

## Current correction pass

The documentary checker now validates baseline and transition payload records against delivered components and the main source-input records, as well as checking their internal hashes. Transition comparison identities must equal the supplied, validated normative and baseline identities. Regression mutations update surrounding hashes so that each negative isolates the missing relationship; consistently rebound updates remain accepted. The maintained checker and its tests now belong under repository `tools/`, not only in an external export.

`LANG-OP-008` now explicitly depends on `LANG-OP-006`, preserving its evaluation-order prerequisite in generated closure. A targeted regression detects removal. An advisory scan reports explicit rule references inside governing blocks that lack closure, for human classification; ordinary hyperlinks do not generate dependencies. This scan is not a completeness proof.

The foundations now begin with positive value/product/application examples and show one declaration with two occurrences before identity restrictions. The operation chapter contrasts empty contexts with empty carriers and explains body checking under an admitted callable precondition. Visible informative labels follow rule blocks in both volumes, and the learner route starts with foundations rather than charter administration. All added teaching notation is illustrative, unexecuted and capability-neutral.

For historical precision: the baseline **source inventory** is unchanged from original `.1`. The baseline **narrative** was expanded in `.2`. Both files and their combined identity stayed unchanged from `.2` to `.3` and remain unchanged in `.4`.

## Incorporated

| Recommendation | Result |
|---|---|
| Separate normative, baseline, transition and review identities | Retained the four-way split. This pass changes normative/review identities while retaining the exact implementation-baseline identity. Adoption references source one-way. |
| Dependency-closed adoption unit | Tightened SUITE-CONV-006: every transitive governing dependency resolves to co-adopted or exact retained authority; each affected subject/profile gets explicit new, retained and ceased-governing clauses. No adoption performed. |
| Active predecessor is not historical-only | Inventory now separates current authority role, retained scope and role basis from proposed migration treatment. Preserved R1/W1 contracts and version tuple remain governing in their exact scope. |
| Semantic validity, profile obligation, actual acceptance | Charter distinguishes all three contextually and identifies the owning contracts. Rejected evidence or insufficient precision is not semantic invalidity; a failed attempt does not satisfy mandatory positive support. |
| Five perspectives rather than four | Environment/provenance is distinct from implementation defect. Interrupted checking may simultaneously have a static outcome and an environmental cause. No new universal enum or runtime semantics. |
| Off-domain realization cannot license speculation | Language rule and worked branch control preserve exact live call-domain authority and operational correspondence; compiler explanation cites its owner. No new runtime domain decider or wrapper. |
| Mutual definitions and teaching order | Joint definitions need a well-defined account, not merely a cycle label. Introductory forward references need not be normative dependencies. |
| Restatement discipline | Definition references, subordinate restatements and informative explanation are distinguished. Non-owning wording cannot weaken the governing condition. |
| Specification silence | Closed, explicitly extensible, owned-elsewhere and unresolved cases are interpreted under exact owning contracts. Chapter omission grants neither blanket permission nor blanket prohibition. |
| Semantic edition | Owner-unassigned metadata added; no adopted edition, semantic continuity or compatibility inferred from hashes. |
| Semantic module prototype | Foundations and Operations index the existing paired chapter files in one corpus. No duplicate definitions, file restructuring, paragraph-splicing or renderer. |
| Conformance vectors | Two review-only candidate vectors bind retained clauses, exact profile rows, prerequisites and discriminating outcomes. Excluded from normative corpus; NOT_ACCEPTED, NOT_RUN, CREATES_NO_GATE. |
| Polarity and decision provenance | Changed-rule review metadata distinguishes selected guarantees, prohibitions, non-guarantees and conditional permissions. Tags are partial editorial aids, not automatic semantic-equivalence analysis. Substantive prose remains source-derived; genuinely new semantic decisions remain absent. |

## Refinements not adopted literally

The suggestion that a profile is a semantic extension “except for explicitly versioned replacements” is too permissive as a definition of extension. Replacement may instead require a migration. Likewise, neither rule closure subsuming another does not prove semantic independence: closures can overlap or interact through resolution. The charter therefore requires scoped compatibility assessment rather than installing either proposed biconditional.

The requested normative conformance vectors are prepared as **candidates for explicit review/adoption**, not silently promoted from examples to new mandatory release criteria. The checked-reassociation counterexample already has a mandatory owning contract; its new vector ID does not create or complete a gate. F05 retains its selected finite capability and executable-evidence prerequisites, not a blanket claim about every profile.

The proposed global specification-silence rule is limited to scope interpretation. It cannot prohibit implementation freedom already permitted by retained authority or treat a topic absent from this incomplete pilot as globally forbidden. The framework identifies the owner or unresolved decision instead of resolving a semantic ambiguity through cleaner prose.

Automated profile editions, full feature/dependency algebra, exhaustive historical clause atomization and a publishing platform remain deferred. The current dependency checker and module index are sufficient for this pilot. No further architecture-planning document is introduced.

## Preserved boundaries and verification

Compiler source, adopted target/companions, roadmap gates, profile requirements, acceptance records and production stop rules are unchanged. The implementation baseline is reused byte-for-byte and makes no new execution or acceptance claim. The transition prose is retained; its comparison identity changes because the normative draft changed.

REV4 contained nine informative clusters and 31 unexecuted cases, including its empty-context/nullary and conditional-use controls. Candidate vectors were a separate review-only layer. Their expected outcomes derived from governing contracts, not new observed compiler results. Source versus new-text comparison supported editorial review, not semantic-equivalence proof.

The export checker verifies exact components and identities, rule boundaries and references, typed dependency closure, migration inventory, profile-row bindings, proposed-vector boundaries and internal links. Repository mode additionally checks source/route hashes and TARGET digests. The separate Foundation verifier checks its unchanged installed route. Neither replaces source-conformance testing or independent owner adoption.

This remains a repository-relative reading export, with external parent-repository links and producer-side receipts clearly identified. No Cargo build, compiler test or source execution is performed by this editorial task.

Next: [Suggested reading order](README.md)
