# SRE and LoomLab research contracts and delivery plan

Status: full proposed research contracts, 2026-09-29. The owner selected this
documentation work, the optional SRE boundary and LoomLab in Loom from its first
implementation. This report refines the supplied plans and three subsequent
reviews. It specifies future work; it does not adopt a compiler successor,
implement an SRE mode, execute a discovery experiment or clear a compiler review.

SRE should support bounded synthesis within a fixed request. LoomLab should be
the external Loom program that chooses investigations, develops search strategies
and learns across requests. Ordinary compilation remains useful independently of
either. Specify those responsibilities and evidence rules now, then implement
small profiles when their actual language and execution prerequisites exist.

Read sections 1–5 for the decisions and sequence. Appendix A is the full logical
SRE request contract; Appendix B is the full external LoomLab contract. Shared
mathematical definitions live in
[consumer-relative abstractions and checked plans](consumer-relative-abstractions-and-plans.md).
The [execution roadmap](../../roadmaps/LOOM_NEAR_TERM_EXECUTION_STATUS.md#optional-sre-and-external-loomlab-research-plan)
owns timing; the [Draft14 queue](draft14-candidates.md#september-29-sre-and-loomlab-cluster)
routes this selected cluster without a new ledger rollout.

## 1. What belongs where

| Responsibility | Owner and future implementation home | Boundary |
|---|---|---|
| Language semantics, source admission, effects, usage, target signing, ordinary optimization and physical representation classification | Existing compiler, runtime and standard-library contracts | These capabilities remain useful when SRE and LoomLab are absent |
| A bounded analysis or synthesis request | Optional SRE mode and its explicitly selected capabilities | May generate new summaries, representations, adapters or transformations; request semantics and outer allowance stay fixed |
| Selecting tasks, changing candidate languages between tasks, comparing experiments and developing strategies | External LoomLab application and reusable strategy libraries written in Loom | Runs as a metaprogram; ordinary compilation does not launch it |
| Semantic sufficiency, observations, updates and reconstruction | Existing consumer-relative research home | The appendices refer to these definitions rather than create parallel versions |
| Deciding whether a proposed replacement can enter a particular compiler profile | Existing checked transformation and audit machinery | Mathematical adequacy does not replace source correspondence, audit preservation or profile restrictions |
| Reusable knowledge and persistent support | Existing library and MG/SSG/PSG proposals where an actual consumer selects them | No new universal graph, global store or automatic authority from discovery history |

Share granular analysis, generation, evaluation and checking mechanisms. A Loom
strategy may combine these differently from installed strategies and later run
inside a bounded SRE request. There is no requirement to rewrite that strategy
in Rust. Sharing mechanisms does not require a reference evaluator and a
candidate validator to repeat the same algorithm: independence concerns the
relationship being checked, not the implementation language.

### Current support and historical material

The [current release architecture checks](../../../src/lib.rs) exclude general
SRE/MAE module roots. The feature-gated [Rust LoomLab pilot](../../../src/loomlab/mod.rs)
and [TSP-specific SRE-named module](../../../src/loomlab/tsp/sre.rs) are useful
reference material; they are not an installed general discovery service or the
Loom-written application specified here. The current executable does not expose
the proposed logical API. Historical Loom-looking files likewise do not establish
that a new experiment passes the current source-to-execution route.

The [older SRE](../../specifications/09_sre.md) and
[older LoomLab](../../specifications/10_loomlab.md) chapters are recovery inputs.
Their direct-transformation sketches, compiler-as-research-controller language,
confidence/fingerprint suggestions and implementation claims must be reconciled
with current checking authority. Similarity, description length and performance
scores may guide work; they do not prove equivalence or authorize installation.

The [target review successor](../../spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md)
explicitly excludes these discovery contracts and remains proposed. The adopted
planning package and frozen compiler contracts retain their own scopes. The
[certified optimizer contract](../../compiler/CERTIFIED_OPTIMIZER_PHASE_CONTRACT.md)
provides the relevant existing installation boundary. Neither this report nor
its roadmap references changes Foundation requirements or the active review stop.

Earlier advice to begin a Python/Rust prototype and move LoomLab to Loom later
is superseded by the owner's Loom-from-the-outset decision. Supplied Python
probes remain reference evidence. The experiment controller, candidate data,
search/refinement and experiment state must actually be implemented in Loom.
Using Loom's compiler/runtime or a named checking capability implemented in Rust
does not turn those dependencies into a substitute research controller.

## 2. The research direction

The central question is what information a consumer needs and how to construct,
combine and maintain it economically. Three useful objects must remain distinct:
a lossless storage format, a reformulated problem with a checked answer map, and
a summary sufficient for a particular observation. Each can help, with different
correctness and cost obligations.

Pursue two complementary discovery strategies. One starts with too little
information, finds a distinguishing context and adds an informative component.
The other starts with complete finite behavior and searches for an economical
encoding and operations. Both can synthesize the summary constructor, combination
and final observer. Synthesizing only a combiner for supplied fields is a valid
smaller experiment, but must be reported as such.

The shared semantic document supplies worked deductions for exact and relational
insufficiency, finite transition tables, prefix-extreme records, arithmetic
realization and update-input sufficiency. They expose useful negative outcomes:
an incorrect combiner can be repaired; an inadequate summary needs more
information; an unrepresentable intermediate needs a different realization;
a bounded search that found nothing may simply have stopped too early.

### Mechanisms worth studying

These are primary-source mechanism references, not an installation list or
claims that the external results have been reproduced in Loom.

| Reference | Mechanism to carry forward | Qualification and development placement |
|---|---|---|
| [AutoLifter](https://arxiv.org/html/2202.12193v4) | Synthesize auxiliary information and combination through decomposition | Its implementation uses bounded model checking with a default list-length limit of six and random screening; the paper separately reports manual verification. Its greedy subtask choice can fail after a later dead end. Permit bounded alternatives rather than treat that dead end as complete search. |
| [Souper](https://github.com/google/souper) | Bounded synthesis of compiler replacements with solver checking | The repository was archived on October 30, 2025. Borrow the mechanism; no dependency adoption is selected. LLVM refinement and Loom operational correspondence need their own semantic translations. |
| [Exo 2](https://arxiv.org/abs/2411.07211) | Externally written strategies composing controlled inspection and transformation operations | Supports strategy extensibility; does not make strategy code the checking authority or provide Loom's discovery implementation. |
| [SemGuS](https://www.semgus.org/) | Select candidate syntax together with its semantics | A grammar alone cannot define evaluation, failure or available inputs. Use a small explicit language first. |
| [ALIVE-INFER](https://arxiv.org/abs/1611.05980) | Discover sufficient transformation preconditions from examples and validation | Conditions become explicit claims or checked guards. LLVM-specific semantics are not Loom assumptions. Weakest-condition synthesis is optional. |
| [Moito](https://arxiv.org/abs/2408.15822) and [Metric Program Synthesis](https://arxiv.org/abs/2206.06164) | Sound pruning under stated monotonic semantics; separately, heuristic similarity and repair | Only justified exclusions preserve an exhaustive-search claim. Example agreement and distance are revisable guidance. Model checked failures before importing an abstract domain. |
| [Active learning of monoidal transducers](https://lmcs.episciences.org/16670) | Refine behavioral hypotheses through distinguishing queries | Existence/minimization conditions and membership/equivalence oracles matter. A finite exhaustive comparison is an oracle only for its declared finite universe. |
| [Opera](https://arxiv.org/html/2404.04743v2) | Relate maintained components to the offline computation and synthesize preserving updates | Use the invariant/state-relation idea for append maintenance. The paper's zero-on-zero-denominator convention is not Loom arithmetic. |
| [Stitch](https://arxiv.org/abs/2211.16605) | Learn reusable definitions from repeated program structure | Its library objective is corpus compression. Measure cheaper future search and better resulting algorithms separately; neither follows from shorter code alone. |
| [Mixed-quantifier recursive synthesis](https://arxiv.org/html/2601.04045v1) | Synthesize witness-producing functions with the main program | Returned candidates initially mean counterexample generation found no violation; the paper separately supplies post-hoc proofs. Later witness work must state its evidence level. |
| [Finch](https://arxiv.org/abs/2404.16730) and [Galley](https://db.cs.washington.edu/projects/galley/) | Let structure-aware storage affect computation and plan across logical/physical alternatives | Compare whole workloads, including inspection, conversion and simultaneous residency. A faster kernel alone does not justify a conversion. |
| [Pika/SuSLik](https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ECOOP.2024.45) | Synthesize an implementation from abstract operations and representation contracts | Begin with pure fixed-layout adapters; pointer/heap reasoning belongs to the first consumer needing it. External heap proofs do not settle Loom usage and failure contracts. |
| [FP2](https://www.microsoft.com/en-us/research/blog/fp2-fully-in-place-functional-programming-provides-memory-reuse-for-pure-functional-programs/) | Identify when uniqueness permits storage reuse | Usage permission, effects and physical cost remain distinct. Reuse requires the actual source ownership contract. |
| [Vx](https://github.com/vx-lang/Vx) and [Descend](https://arxiv.org/abs/2305.03448) | Explicit machine placement/capacity; hierarchical GPU execution and memory access | Study target realization and safety mechanisms when a corresponding backend is selected. They do not supply the summary-discovery engine or a new Foundation gate. |

Law discovery and guided equality search remain useful later techniques when a
concrete failed obligation identifies the missing law. Keep exact equality,
refinement, approximation and heuristic proximity explicit. Broader language and
accelerator comparisons from the supplied survey remain a watchlist until they
answer a selected consumer question; feature parity is not the research goal.

## 3. Specify early and implement at a real consumer

The sequence below is a development recommendation within existing research
routes, not a new gate registry. Each row describes what evidence would justify
its own result. Completing a row does not automatically authorize a compiler
phase transition or establish the next row's claim.

| Stage | Specify now or at the stated boundary | Develop when and where | First completion evidence |
|---|---|---|---|
| Documentation now | Shared semantic additions and both appendices | This report, semantic companion, research queue and roadmap | Consistent definitions, worked discriminators, source-qualified references and preserved compiler status |
| Small checked baseline | Concrete RC-521 finite catalogue, converter and exact solver/witness relation | Optional SRE/library profile when its selected capabilities can execute | Actual independent consumers and negative controls; selecting installed techniques is sufficient for this baseline |
| First LoomLab discovery | Finite request, candidate language, arithmetic ranges, observation and resource profile | External Loom application using flat candidate data and one narrow checking interaction | Loom generates candidates, retains counterexamples and obtains accepted finite results or a scoped explanatory negative |
| Alternative discovery | Complete finite behavior as reference and compression target | Same experiment once table evaluation is available | Compare compression with field refinement on the same tasks; table construction and retained support included |
| First repeated-use consumer | Maintained-state relation, initializer, append operation and exact edit inputs | Loom libraries/strategies after initial summary discovery | Update sequences agree with independent recomputation; cold construction and amortized work reported |
| Stronger observations | Positional failure or witness contract and reconstruction support | Only when a selected consumer requests it | Compare finite tables, prefix-extreme records or a hierarchy; retain source/support lifetime and actual recovery cost |
| Conditional methods | Guard language, conditional claim and whole guarded-program relation | After a consumer needs restricted applicability | Sound guard, safe fallback and nonzero measured candidate use; guard synthesis is not an initial-loop prerequisite |
| Whole-workload planning | Capability/ownership states, objective, horizon and conversion rules | Real alternative operations and costs exist | No-conversion baseline; complete construction/query/update/checking work and peak storage; pruning preserves future capabilities |
| Adapter and compiled realization | Interpreter-to-generated-code correspondence and selected compiler profile | First executable candidate consumer; use pure fixed-layout operations first | Independent correspondence plus affected audits and profile admission, followed separately by profitability |
| Learning across requests | Versioned helper/strategy meaning and evaluation split | A corpus of actual Loom programs and searches exists | Frozen learned helpers improve held-out investigations; algorithm usefulness evaluated independently |
| Strategy reuse in SRE | Capability-restricted execution and bootstrap staging | An already useful Loom strategy exists | The same compiled strategy runs inside a bounded request without recursively requiring its own discovery |

RC-521 stays the small first SRE/library baseline. RC-507/508 remain the first
substantial summary/finite-control discovery direction. This does not make every
row a prerequisite of every other row: append maintenance can precede a planner,
and a finite table can be a reference without a general automata framework.

### Minimum executable Loom capability

The first loop needs actual source-level functions, bounded control flow,
products/finite alternatives, finite candidate storage, exact checked operations,
typed outcomes and the selected checking interaction. Flat records with finite
tags can avoid recursive pointer structures. W2 Vector/finite-alternative/library
work may supply convenient facilities; verify the selected program's real route
rather than infer support from a roadmap name or an old fixture.

W3 recursive collections, W4 global mathematics/Lean import and W6 standalone
AOT are conditional consumers, not blanket entry requirements. A supported JIT
execution can run the experiment. String/file interfaces or runtime/FFI work are
needed only if the chosen interaction actually uses them. No general SRE server,
network protocol, plugin loader, persistent database or dynamic compiler is
required by the logical contract. An isolated Loom search kernel without its
required checking connection is useful partial progress, not completed LoomLab
integration. Do not relabel a host-language experiment as that missing connection.

Before the first implementation, select one small in-process library or process
binding that the actual Loom execution route can invoke, its typed request/result
encoding and its resource/lifetime behavior. That concrete binding is an
implementation-profile decision at a real consumer. These appendices define its
required meaning now without inventing a transport or installed API today.

### Last safe decision points

Fix observations, decoder inputs, failure semantics and evidence levels before
collecting experiments. Fix the candidate language and size measure before
claiming exhaustive search. Fix numeric bounds before executing the interpreter.
Fix audit/profile admission before installing generated code. Fix stable encoding
and dependency invalidation before persistent or cross-session reuse. Select
runtime structures, solver integrations and physical protocols when those
consumers exist; specifying the boundary early does not require freezing all
implementations early.

## 4. First finite experiment and subsequent comparisons

The proposed initial mathematical subject is checked accumulation over alphabet
`{-2,-1,0,1,2}`, sequence lengths zero through six and starting states in the same
five-element set. Observe `Ok(final_state)` or a common overflow outcome first;
a separate stronger request observes the first failure position. Concatenation
tests admit only combined lengths at most six. These are finite model choices,
not a claim about every checked-i64 program.

Reference accumulation uses a direct sequential step checker. Mathematical
prefix sums lie in [-12,12]; admitted starting-state plus prefix calculations
lie in [-14,14]. Counts, positions and table indices also have finite bounds.
The implementation profile must independently bound its chosen candidate-language
intermediates: nested generated expressions can exceed reference ranges. A
checked candidate-interpreter failure is a realization result, never an encoded
prediction that the modeled source failed.

Represent candidate programs as flat typed data with declared inputs. Begin with
bounded enumeration, then ordinary counterexample-guided search and
missing-information-guided refinement under matched budgets. General field
primitives may include length, folds/scans, arithmetic, extrema and tuples; no
primitive may directly return the intended answer summary. Select and record a
finite size/depth/constant domain before execution. Permit a bounded alternative
set of auxiliary summaries so a hard combiner does not force an irreversible
choice. Failing one decomposition is not exhausting the original language.

The baseline set contains direct sequential evaluation, full input retention,
the handwritten prefix-extrema summary, and a complete finite behavior table.
The two-field base-b encoding control in the semantic companion exposes hidden
full-input storage. Candidate construction, independent checking, support
retention and final consumption all count. The table baseline can later feed a
compression strategy; its existence is not evidence that LoomLab discovered it.

The stronger first-failure request should include a deliberately insufficient
summary interface. A demonstrated collision is a useful result even when the
current grammar supplies no compact repair. It does not automatically expand
that request to a tree, a new solver or new assumptions. LoomLab may issue a new
investigation under a changed explicit contract.

Report discovery, adequacy and usefulness separately. A positive discovery must
exercise a generated candidate on a nonempty admitted domain. Finite complete
validation and held-out assessment answer different questions: exhaustive
checking establishes only the declared finite claim; frozen strategies evaluated
on held-out task variants assess broader usefulness without retroactively
extending that proof. Development tasks reused for tuning are not held-out data.

For subsequent workload planning, first compare a short real workload using a
dense representation, run-length encoding and a summary representation where
their operations are actually supported. Include inspection, conversion,
validation, cleanup, updates, reconstruction and both representations' temporary
residency. A finite enumerator or dynamic program suffices initially. Cost
sampling ranks plans; it does not supply exact semantic facts or certified cost
bounds. The queue's exact-minimizer versus unique-minimizer distinction applies
only with complete candidates and valid bounds for the chosen objective.

## 5. Worked decisions and documentary verification

The shared semantic home carries the derivations. The report and appendices must
preserve the following consequences when future profiles become executable.

| Discriminator | Required interpretation |
|---|---|
| Equal length/total, different overflow from the same start | The summary loses required information; changing only its decoder cannot fix that interface |
| Different reference witnesses but a shared admissible answer | No relational insufficiency has been established |
| Three pairwise-overlapping answer sets with empty joint intersection | A checked finite incompatibility family can refute that summary interface |
| Equal prefix triple and length, different first failure position | Success/final-value adequacy does not establish positional adequacy |
| Starting state -1 with block `[M,1]`, M=max i64 | Sequential success does not imply that the mathematical block total fits in i64 |
| Equal current total, same replacement edit, different new total | Maintenance needs more edit information or retained support |
| Accepted candidate followed by exhausted improvement search | Keep the accepted candidate; report exhaustion without optimality |
| All terms generated but some checks unresolved | Do not claim that the finite language has no valid solution |
| Guard always false, or empty admitted domain | Logical validity can be vacuous; no candidate-use or speed claim follows |
| Definition abbreviation versus memoized execution | Naming repeated syntax alone grants no permission to share effects, failures, ownership use or execution |
| Checked candidate interpretation versus well-formed generated code | Their correspondence still needs justification |

One illustrative installation-eligible result is a rewrite within the selected
profile that preserves callable topology and carries the required independent
correspondence and current audit results. A summary requiring new helper captures
or call edges may instead be mathematically checked but ineligible under the
initial optimizer profile. Both can be useful research outputs. Only the first
can enter that profile, and selection still needs its resource/profitability rule.
Neither illustration is a newly executed compiler result.

This documentation pass checks definitions, example reasoning, links, scope and
preservation. The supplied probe counts and external benchmarks are not rerun
results. No discovery implementation, compiler build or broad test suite is part
of this pass. Future source changes use targeted owning tests and broaden only
for a concrete interaction or required gate. Bibliographic scope is the linked
primary descriptions and the particular paper sections discussed; external code
and proof assistants were not executed.

## Appendix A Draft optional SRE request contract

### A1 Purpose and authority

This is a proposed logical contract for optional research-assisted compilation
and explicit analysis/synthesis requests. Its requirements apply to a future
selected profile, not to current ordinary compilation. Installed analysis and
techniques are a valid first profile; bounded synthesis of novel candidates is
part of the long-term design. All generated results remain subject to the named
checking policy and intended consumer.

Ordinary compilation selects its existing supported route without needing SRE
availability, a research cache or successful discovery. An explicit SRE request
that is unsupported reports that fact. A caller-selected optional optimization
retains its exact already-valid original as a recoverable fallback. An artifact-synthesis request has
no implicit successful substitute when it produces no accepted artifact.

### A2 Request meaning

The following are logical fields, not a frozen wire schema. A profile must bind
all semantically relevant fields before executing a request and expose unsupported
combinations at admission. Defaults must be explicit in the selected profile.

| Field group | Required meaning |
|---|---|
| Request version and purpose | Profile version; analysis, artifact synthesis or optional compiler assistance; required output kind |
| Subject | Exact instance, parameterized computation or strategy-family question; source/version binding and admitted domain |
| Environment | Semantic definitions, target/runtime where relevant, permitted assumptions, access/ownership view and dependencies |
| Consumer contract | Observation and result relation; compatible contexts, updates, reconstruction and allowed decoder inputs; reference the shared semantic definitions |
| Candidate language | Syntax, interpretation, well-formedness, failure model, available inputs and permitted primitive/library definitions |
| Search envelope | Allowed strategies/capabilities and their versions; candidate bounds and size measure; permissible local abstractions and checked lemmas |
| Checking policy | Independent checker and faithful interpretation of obligations; finite universe or general claim; required evidence and acceptance conditions |
| Resources | Outer work/storage/time/candidate-execution limits; nesting, cancellation, result and cleanup provisions |
| Selection | Requested objective, cost model/measurement context, optional installation profile and fallback; tie/optimality requirements when requested |

A strategy may change candidates, examples, priorities, subproblems and derived
facts inside this envelope. It may prove and use a local lemma under the exact
admitted assumptions without a new request. Introducing a stronger premise,
new semantic primitive, broader input domain, weaker observation, different
acceptance policy or fresh outer budget requires a new explicitly bound request.
A changed strategy is permitted only within the request's admitted strategy
family; its actual version and choices belong to replay information.

An abbreviation is allowed when its definition expands into the admitted
language with unchanged evaluation semantics. Candidate limits must say whether
they count expanded syntax, shared syntax or another exact quantity. Helper
names cannot hide unlimited work. Memoization, storage sharing and common
subexpression elimination require their own preservation conditions.

### A3 Capabilities and candidate isolation

The logical surface supports capability discovery, structural inspection,
candidate construction/enumeration, evaluation, counterexample queries, claim
checking and cost evaluation. A request may use only its selected subset.
Implementations may combine operations; this does not merge their claims.
Capability versions bind meaning and availability. An incompatible version or
missing required operation produces an explicit unsupported/admission result,
not a silent substitution. Transport spelling and persistence encoding wait for
their first concrete consumer.

Candidate terms are ordinary values during speculation. Their interpreter sees
only declared inputs; it cannot inspect the reference answer, test number,
search state or hidden source callback. An input-retaining candidate is allowed
only when its contract and storage/lifetime account declare that support.
Reference evaluation must establish the selected relation independently of the
candidate construction. Shared exact primitives are allowed; replaying the same
construction and calling agreement independent is insufficient.

Distinguish `ModeledOutcome`, `MalformedCandidate`, `RealizationFailure`,
`UnsupportedEvaluation` and `EvaluationInterrupted`. These are descriptive
logical outcomes, not selected public enum spellings. A modeled source overflow
is an ordinary value of the experiment's outcome domain. Host arithmetic overflow,
timeout or invalid candidate data cannot impersonate it. Timeouts do not prove
source divergence. Evaluation in the first profile is confined to the finite
mathematical interpreter and selected checking operations; it does not execute
arbitrary application effects against the outside world.

### A4 Complete resource boundary and recovery

The request allowance governs acquisition, generation, candidate execution,
counterexample search, checking, comparison, result construction, retention and
cleanup. Nested capability calls receive bounded shares of the same outer
allowance; retrying does not mint fresh unrecorded resources. A candidate count
alone cannot bound one candidate's interpreter or solver invocation.

The concrete profile must choose enforceable units and reserve or otherwise
guarantee completion of cleanup and return before speculative work can consume
their resources. Denied work is not performed; successful earlier work remains
spent. Report actual retained support and peak live payload, including both old
and new representations during a conversion. Logical work and wall-clock
interruption are distinct measurements and stopping mechanisms.

For optional optimization, keep the exact valid original recoverable throughout
speculation. Failure releases temporary ownership and returns the permitted
original or an already accepted recoverable candidate under the selection policy.
This is artifact recovery, not rollback of arbitrary external effects. Explicit
synthesis returns no accepted artifact when none exists in its completed result
set. Cancellation may return already completed evidence if its binding and
custody remain valid; partial bytes are not an accepted artifact.

### A5 Results have independent dimensions

A request result reports each of the following independently:

| Dimension | Examples and obligation |
|---|---|
| Admission and search termination | Unsupported before search; selected stopping condition; budget exhausted; cancelled; enumerator completed; internal failure |
| Candidate dispositions | Accepted for a named claim; concretely refuted; malformed/outside language; unresolved checking; realization unsupported |
| Evidence and coverage | Counterexamples, relational incompatibility families, checked local lemmas, finite checked universe, general derivations and unresolved obligations |
| Selection | Chosen artifact or none; exact original retained where permitted; objective and rationale |
| Compiler applicability | Not requested, eligible under a named profile, declined, or unresolved; installing is a separate owning operation |
| Optimality and completeness | Exact scoped claim with support, or no such claim; never inferred from the existence of a selected candidate |
| Resource and support account | Spent/retained resources, dependencies, required support lifetime and interruption boundary |

For example, budget exhaustion can coexist with one accepted selected candidate,
three unresolved candidates and no optimality claim. Completing finite enumeration
with two unresolved checks and no accepted candidate proves no impossibility.
A complete finite negative requires coverage of every admissible candidate and
conclusive exclusion of each under the stated validity question, possibly by
checked family exclusions. Mathematical proof may establish a negative without
literal enumeration, but its exact candidate domain and support must be explicit.

Temporary grouping by agreement on examples must remain revisable. After a new
counterexample, a small implementation can regenerate its bounded enumeration.
Heuristic permanent pruning forfeits exhaustive coverage of the original space.
Established equivalence or a sound abstraction can justify permanent exclusions
only in its checked scope, including modeled partiality and failure observations.

An insufficiency result references the shared semantic definition and supplies
the actual equal summaries, common allowed decoder inputs, admitted context and
incompatible answer obligations. Exact observations may need a pair; relational
ones may need a finite family. It proves a limit of that information interface,
not impossibility of all representations or efficient algorithms.

### A6 Claims, conditions and installation

Every accepted claim identifies its subject, result relation, assumptions,
observation, checker, evidence scope and supporting dependencies. Distinguish
sample agreement, a complete finite check and a general proof. A sampled result
cannot satisfy a request requiring general evidence. A changed machine can
invalidate cost estimates without refuting a theorem; changed semantic inputs
can remove applicability without making the original theorem false.

A conditional result establishes the relation under a stated guard or premise.
It does not answer an unconditional request by silently adding that premise.
When allowed, a separately checked guarded candidate tests G, uses the proposed
method when G holds and otherwise executes the valid original. Validation must
cover the guard's termination, failure, effects, ownership, fallback reachability
and relevant resource semantics. Sufficient conditions are useful without being
weakest. Record guard coverage; `G=false` is valid but supplies no exercised
optimization branch.

Three claims govern installation: (1) the discovery satisfies its research
relation, (2) the replacement preserves the original obligations and is permitted
by the selected compiler profile, (3) selection meets the requested resource and
profitability policy. They need not be three passes or duplicate artifacts.
Candidate validity alone does not imply original-to-candidate correspondence.
Interpretation-to-generated-executable correspondence is also required at the
first compiled realization; ordinary well-formedness does not establish it.

The initial certified optimizer profile preserves callable constructions, edges,
protocols, captures and recursion components. A research result that needs to
change these may remain useful but cannot enter that profile. A future permitted
topology-changing profile must establish its required CallableMaterialization,
EffectAudit and UsageLinearity sequence and other affected obligations. Existing
target/runtime binding, independent audits, branch assumptions and the singular
downstream validator remain controlling at their actual consuming boundaries.

### A7 Reuse, promotion and compatibility

A local checked lemma can be reused within its exact request and support scope.
Broader use requires a new claim whose parameters, conditions and domain cover
that use. Checking may automate promotion under an already selected policy; no
human review per discovery is inherent in this design. Generated code cannot
install its own checker, replace acceptance policy or certify the faithful
translation of its own obligation merely by asserting that it did so.

Keep semantic result identity, search replay information and performance context
distinct within existing records. Do not build three global identity systems.
Dependency changes trigger the appropriate applicability/invalidation check;
they do not erase a concrete counterexample to an unchanged claim. Persist only
what a selected consumer needs, with decoding/version/lifetime commitments made
before that consumer relies on stable storage.

Loom strategies loaded by SRE must already be available through the ordinary
supported compilation route. The first profile must not recursively invoke SRE
to synthesize or compile the very strategy needed to service its request. Later
staged compilation requires an explicit separate contract.

### A8 Required future profile controls

Before claiming an executable profile, verify wrong-subject/assumption/observation
rejection; unsupported capability/version; malformed candidate and interpreter
failure distinctions; denied nested work and cleanup; accepted-result survival
after interruption; revisable sample grouping; unresolved finite checks;
conditional versus unconditional claims; vacuity reporting; source correspondence
and profile rejection. Select the subset appropriate to the actual operations,
with exact boundary controls. A documentation draft does not count as executing
them, and passing a discovery test does not grant installation authority.

## Appendix B Draft external LoomLab contract

### B1 Execution and responsibility

LoomLab is an external metaprogram implemented in Loom, compiled and executed
through ordinary supported facilities. Its controller, candidate representations,
enumeration/refinement strategies and experiment state are Loom programs/data.
An entire host-language synthesizer behind a thin Loom wrapper does not satisfy
this profile. Runtime/compiler support and explicitly named SRE capabilities may
have host implementations; their use and scope must be visible.

LoomLab chooses investigations, candidate languages, strategies and experiment
budgets. It may learn from one request and create another with changed assumptions
or goals, but must record that change rather than reinterpret the first result.
SRE owns execution within each fixed request under Appendix A. LoomLab cannot
change trusted checking policy by proposing a new candidate. Ordinary compilation
does not start a research programme as a side effect.

### B2 Investigation record and lifecycle

Before execution, an investigation fixes the following lightweight record:

| Record component | Required account |
|---|---|
| Question and scope | Instance, program family or strategy family; exact observations, admitted contexts and requested result relation |
| Subject and capabilities | Source/data versions, environment/assumptions, required SRE operations and actual supported integration |
| Candidate and strategy | Candidate-language definition, strategy version, size limits, ordering/seed and permitted local abbreviations |
| Budget and stopping | Outer allowance, nested shares, limit behavior, cleanup and result retention |
| Baselines | Reference semantics and implementation; supplied versus synthesized components; comparison budgets |
| Evaluation split | Development tasks, exhaustive finite validation domain and separately held-out variants where claimed |
| Outcomes | Appendix A's independent dimensions plus discovery, adequacy, usefulness and installation status |

The lifecycle is select question, establish executable support, bind the request,
run bounded search, independently check the result, compare its specified use,
and retain the evidence needed for a named future action. An inconclusive or
negative result can generate the next investigation. Neither a timeout nor a
failed decomposition changes the original question into an impossibility claim.

Keep speculative candidates, examples and queues as ordinary bounded Loom values.
Do not attach a heavyweight compiler authority envelope or full failed-search
history to every term. Bind stronger evidence at acceptance, export, reuse and
installation boundaries; preserve enough provenance to check those claims.

### B3 Initial finite execution profile

Use the finite accumulator subject in section 4. Candidate terms are interpreted
data; compiling arbitrary newly generated source is a later consumer. The first
completed LoomLab result includes the actual selected checking connection, a
nonempty positive exercising a generated candidate, and an explanatory negative
or honest bounded no-result outcome. Record whether all H/combine/finish pieces
were synthesized or supplied. Do not claim compiled realization or performance
improvement from interpreted semantic adequacy alone.

Compare bounded enumeration, ordinary counterexample guidance and information
refinement. All use the same pinned semantics and independent reference. Keep a
bounded set of alternatives when summary/combiner decomposition fails. A field
that separates known collisions is promising, not accepted without the original
checks. Retain a stronger-observation task where the selected representation is
insufficient; no automatic grammar expansion is needed to call that informative.

Only the actual loop's capabilities are implementation prerequisites. It can
use embedded data, flat terms and typed results without source reflection,
arbitrary precision, recursive storage, global mathematics, a network service
or standalone AOT. The necessary source-to-execution path and checking boundary
must nevertheless run; historical fixtures and planned gates cannot stand in
for an executed subject.

### B4 Extensions selected by a consumer

Complete finite tables provide both a baseline and a later compression strategy.
First-failure consumers can compare those tables with positional extreme records
and hierarchies. Their data sizes, arithmetic, support lifetimes and update costs
determine usefulness. There is no mandatory universal representation or proof
that a hierarchy is the only possible repair.

Append maintenance searches for an initializer, state and update preserving the
shared invariant. Replacement/deletion interfaces need their own sufficient
inputs. Guard synthesis can improve applicability without altering the source
domain when its complete guarded implementation is checked. Witness synthesis
can pair a compact answer with reconstruction from declared retained support;
the reconstruction may not borrow data already consumed or released.

Whole-workload planning begins with concrete representations and operations,
including keep-original. Pruning preserves every required future capability and
ownership permission. Direct construction and adapters precede general pointer
synthesis. Numeric refinements, proof-assistant bridges, accelerator realization
and persistence enter only for a specified consumer, with their existing roadmap
dependencies. This draft is not authorization to start all these implementations.

### B5 Learning across requests

Retain both task knowledge (a summary, law, guard, representation or implementation)
and investigation knowledge (a decomposition, candidate pattern, counterexample
selection rule or checking strategy). A concrete later experiment extracts
repeated structure from an actual corpus of Loom programs/searches, proposes a
Loom helper and evaluates a frozen helper library on held-out investigations.
Measure reduced search work separately from improved resulting algorithms.

Helpers may remain ordinary Loom definitions over existing capabilities. Their
expansion and evaluation semantics must be preserved. Sharing a definition is
not permission to evaluate it once and share the result: failures, effects,
ownership and resource consumption may distinguish those executions. New
primitives or axioms require explicit admission rather than abbreviation status.

Generalization constructs a new checked claim: identify parameters and sufficient
conditions, validate the broader relation, then make it available under the
selected reuse policy. The original local claim remains at its original scope
if generalization fails. A small explicit versioned library is sufficient;
universal learning, persistent global knowledge and a universal controller are
not prerequisites of the first discovery.

### B6 Replay, measurement and effect boundaries

Semantic repeatability means accepted results satisfy the same pinned relation;
it does not require every run to find identical candidates. Search replay records
strategy, order, seed, capability versions and relevant inputs. Measurement
repeatability records machine, execution conditions, cache state and workload.
Wall-clock limits can alter the explored prefix even with deterministic logical
work accounting. Hardware changes may require recalibrating cost predictions
while mathematical evidence remains applicable.

Report construction, search, checking, interpretation, conversion, retained
support, updates, witness recovery and consumption separately and in the stated
whole workload. Include cold and reused cases, workload horizon, peak live
storage and integer bit costs where relevant. A sampled performance estimate
does not become a semantic assumption or exact fastest-plan certificate.

The initial interpreter operates on finite mathematical values. It does not
perform arbitrary external application effects while evaluating candidates.
Retaining an original artifact cannot undo messages, consumed unique data or
external writes. A future effectful evaluation consumer must select an explicit
isolated execution and observation contract before running such candidates.

### B7 Reusing a strategy inside SRE

Compile the strategy through the ordinary supported route first. Bind its
available capabilities, candidate-language interpretation and resource behavior.
SRE can then execute that already available Loom strategy within a request;
LoomLab need not be installed or running for that particular capability to work.
Do not create the cycle compile strategy -> invoke SRE -> require same strategy.
This reuse shares search logic without transferring checking authority to it.

### B8 Future acceptance and present completion

An executable LoomLab profile must show where its Loom code performs control and
search, which SRE operations it actually calls, how its independent reference is
constructed and what each reported result covers. Its controls exercise actual
positive branches, informative failures, resource stops, hidden-input exclusions
and accurate finite/general claims. Later compiled and reuse consumers add their
own correspondence, support and policy controls.

For the present documentation task, completion is the expanded report, the
shared semantic additions and coherent roadmap/queue references. The attached
reviews are design input; their unavailable sandbox links and reported executions
are not new local evidence. The proposed contracts remain drafts until their
appropriate owning adoption and implementation decisions. No implementation or
compiler acceptance is inferred from recording them.
