# EI78: AR-3 source/helper diagnosis and retained-seal schedule

Status: bounded diagnostic and resource-account findings, 2026-09-30.
EI77's compiler checkpoint and corrected Delivery R1 are source-review accepted
at inventory `155561b95d6d576ae58cdb2d5d34fc4183fb71f7a10500e85fca89b7d54cd7bf`.
EI76 and prior bounded acceptances remain intact. This increment changes live
documentation only; five test-only diagnostic changes exist in an isolated copy.
It selects no semantic repair, descriptor Rust, B12 implementation or cutover.

## Exact AR-3 association observed

The unchanged two-argument non-tail sum is:

```text
fn{main, {n},
    sum{n, 0}}

fn{sum, {a, acc},
    if{eq{a, 0}, acc, add{a, sum{sub{a, 1}, acc}}}}
```

One exact existing regression was run serially on its 64 MiB worker, with
test-only, environment-gated traces. This joins the same recursive use through
elaboration, monomorphization, solved inference and D's application matcher.
Identifiers below are observations from this copied-source run, not durable IDs.

| Boundary | AR-3 observation |
|---|---|
| Source binder / ordered parameters | `bound1` (`sum`), `[bound7, bound8]` (`a, acc`) |
| Recursive use | `bound16` binds `bound1`; `cat17` maps to `monocat11` CurrentClosure |
| Inner Curry | `cat42` over `cat41`, recursive, captures `bound7` with local lexical ordinal 0 |
| Outer Curry | `cat43` over `cat42`, no captures |
| Inner helper | `def3 / closure_41`, root `monocat3`, one user parameter, captures `bound7` |
| Outer helper | `def2 / closure_42`, root `monocat2`, one user parameter, no captures |
| Solved source function result | `I64 -> I64 -> I64` |
| Solved inner helper result | `I64`; its user-argument interface is `I64 -> I64` |
| Solved CurrentClosure expression | `I64 -> I64 -> I64` |
| D occurrence / target | owner `def3`, node `monocat10`, path `[2,1,1]`, CurrentClosureInvocation targeting `def3` |
| Actual arguments | ordinals 0 and 1, both complete object `I64`, mode `Trivial` |
| Target formals | ordinal 0 only, complete object `I64`, mode `Trivial`; result mode `Trivial` |
| Exact matcher | length mismatch: actual 2, formal 1 |
| Adapter refusal | ProductGather attempted; `ProductGather_formal_not_product` |

The trace prints complete stable object bytes as well as display forms. D returns
`FrozenSourceDerivation / ProspectiveTopology(ApplicationMismatch)`. This is the
actual internal refusal, replacing EI77's source-based inference about that site.

The inner helper input and CurrentClosure input both solve to
`Product([Environment(Product([Environment(Unit), I64])), I64])`.
The capture-origin record establishes that the earlier source parameter is
captured; this semantic Environment shape does not prove its runtime value or
the correctness of reusing it for a new recursive application.

The factorial control has one source parameter, an empty helper capture list,
CurrentClosure `I64 -> I64`, and one matching `I64 / Trivial` actual and formal.
It reaches `P.prepare = Prepared`. Neither case establishes finalization,
execution of the Loom program, completed equivalence or a 512 KiB lifecycle.
The exact test passed once; the two program observations are not two unique tests.

## Meaning and bounded next work

The review's upstream lead is confirmed: the CurrentClosure expression can solve
to a two-stage callable although the selected actual helper returns I64.
The current inference introduces a fresh codomain, and successive application
constrains it; it does not bind that codomain to this helper's result.
This explains semantic derivation success followed by D's exact refusal.

The unresolved contract is the relationship between a reference to the source
function binder and the generated curried entry. A full source reapplication must
account for both new arguments, including the earlier parameter currently captured
by the inner helper. The trace does not choose its implementation.

A successor proposal must specify: which source callable the recursive binder
denotes; its exact entry/ordered parameter spine; how earlier arguments replace
the captured prefix while preserving outer lexical captures; the intermediate
callable results; and the shared inference, resolution, application, capture,
ownership and accounting obligations. Counterexamples must distinguish changing
the first parameter from reusing its old captured value. Preserve the factorial
control and test different scalar types before generalizing beyond this subject.

Dropping an actual, packing into a scalar, changing a parameter count alone, or
reusing the old environment does not establish that contract. Binding inference's
fresh codomain to the current helper's result may reject earlier; it does not
admit the source function correctly. No such patch is selected here. EI77's
source-result flag remains genuine output authority, not a full callable signature.
Preserve this rejection as predecessor evidence when an authorized successor
changes the outcome; do not make rejection a permanent semantic requirement.

## Resource schedule: decisive conditional lower bound

The accepted inline/computed-child model supplies prospective compact G/S/C/A
widths. Current D independently validates stored G/A/S, then its terminal
consumption validates stored G/A/S/C. Each stored seal reads domain plus complete
canonical bytes to recompute its digest. These seven groups are additional to
EI77's author construction feeds.

| SourceCanonicalBytes, N=16,384 | Chain | Cycle |
|---|---:|---:|
| EI77 construction-only prefix | 128,796,019 | 116,068,736 |
| Native G+A+S seal validation | 16,531,364 | 9,765,257 |
| Terminal G+A+S+C seal validation | 16,728,035 | 9,765,332 |
| Combined lower bound | **162,055,418** | **135,599,325** |
| Unchanged limit | 134,217,728 | 134,217,728 |
| Excess | **27,837,690** | **1,381,597** |

This rejects the schedule that retains those checks with the proposed widths.
It does not reject every inline representation or measure a native large route.
No P seals, expected mints, sort estimate, additional F work or B12 saving enters
this floor. Baseline's entry-root validation precharge is a no-op; EntryV1 costs
were not substituted. Counting just the named terms in temporal order crosses
at P's X for chain and Y for cycle. Those are partial-account checkpoints, not
observed first runtime refusals; omitted costs can refuse earlier.

All sixteen complete totals and all six reservation horizons remain UNKNOWN.
The descriptor Rust gate remains false. A further schedule needs an explicit
replacement or fusion of checks with equivalent independently reconstructed
complete-byte evidence, its corruption/refusal controls and charged feeds.
No validation can disappear merely because its buffer representation changed.

The remaining source-map/rank/SCC/index/sort work is narrowed to finite operations
in the external schedule. The Python model's repeated scans (2RK component-edge
predicates and nineteen full family scans) are replaceable algorithms, not
unavoidable native costs. Native Ordering already includes internal Ord reads;
explicit duplicate/routing equality remains additional. Select checked grouping
and role indexes, consumer repetitions and release points before claiming totals.
Retain original-source custody separately from fresh V4 bootstrap and a separate
regression artifact. No hypothetical B12 reduction is credited.

## Verification and evidence

External bundle: `C:/Users/grego/.codex/reviews/2026-09-30-EI78-AR3-TRACE-AND-RESOURCE-SCHEDULE/EI78-DIAGNOSTIC-AND-SCHEDULE.zip`.
It contains the complete copied native subject, five-path diagnostic patch,
pre/postimages, command/log and executable metadata bindings, arithmetic scripts
and reports, source/operation schedule, documentation delta and corrected EI77
predecessor. This is a diagnostic/account package, not implementation acceptance.

Task-entry live inventory:
`f42d1e767723d2dc1017165b632734a6ff9fc95cf3872f507881672893154a57`.
It differs from accepted EI77 only in three already recorded acceptance documents.
Executed diagnostic inventory:
`817b4f81087404ca5842b846baaef26b2f67390c9d5d97880eef63fb7b073d8a`.
Executable SHA256:
`13b38af25145b2bfb07425d362889ddb69945afede8e5e1cc2d87f9fcc186118`.

GNU 1.96.1, locked/offline, opt1/debug0 with assertions and overflow checks:
one lib test build, eight jobs, 233.875 seconds, followed by one exact serial
test. Eight retains the earlier memory-pressure backoff. Peak sampled physical
load was 89%; minimum physical availability 1,778,708,480 bytes and minimum
commit margin 310,370,304 bytes. Four consecutive low-commit samples triggered
the transient notice, below the six-sample sustained threshold. No sustained
warning fired. This is not proof of no pressure, paging or responsiveness impact.

Ten new arithmetic controls pass in normal Python, -O and -OO; their reports are
byte-identical. The 106 EI77 codec controls were not rerun. Both broad suites,
native large-route capacity, Kani/Verus and production execution remain NOT RUN.
The source/patch and documentation preservation receipts are separate checks.
The router's known D-contract digest mismatch remains a retained stale receipt;
the accepted exact EI77 amendment and owner direction provide this bounded scope.

Codex owns AR-3 and the resource schedule. Claude continues only the corrected
read-only B12 source/custody/candidate-weighted map; no competing build or live
implementation is assigned. EI53, both large routes, full I3-D, missing positive
obligations and I3-E remain unfinished. No commit, push, freeze or publication.


## Source-review acceptance and next boundary (2026-09-30)

The owner supplied second-review acceptance of EI78's bounded AR-3 diagnosis and
negative retained-seal schedule. The reviewed bundle is unchanged, SHA256
509d4c336a057b4ca0de096f0a70b6f0458ec49bedeca26c54fe986bc4b0d91e.
The exact AR-3 trace task is closed. EI77 remains accepted. This acceptance is
not a positive resource screen or permission to implement a compiler repair.

The review adds two concrete continuation constraints:

1. Removing only terminal G/A/S/C rehashes is insufficient even at zero replacement
   cost: chain construction 128,796,019 plus native seals 16,531,364 is
   145,327,383, still 11,109,655 above 134,217,728. This counterfactual is not an
   authorized saving. Further schedule work must distinguish stored-content
   integrity from independently reconstructed source correspondence, name the
   replacement for each displaced obligation, and charge its complete operations.
   Keep all sixteen totals/six horizons UNKNOWN and exclude hypothetical B12 savings.
2. The AR-3 semantic decision must cover tail, non-tail and mixed self uses.
   Tail elaboration produces Curry(Iterate(step)) with the full parameter tuple;
   ordinary currying gives the innermost helper one parameter and earlier captures.
   The detector chooses the tail path only when all discovered self calls are tail.
   Source self-name denotation must not silently vary with that classification.

The review recommends that the source self-name denote the declared callable,
while CurrentClosure keeps its internal exact-helper/environment meaning.
That is a recommendation for the owner, not a newly selected producer.
Any eventual controls need independently specified source associations and
results, including updated earlier arguments and mixed tail/non-tail declarations;
different operational structures need not have identical comparison records.

Claude's earlier native/inferred split predates the EI78 trace. The exact D site,
objects, modes and two signatures are now observed in the copied-source run.
Backend outcome and partial-self exposure remain unexecuted. Do not launch the
old diagnostic unchanged; fold any still-needed discriminators into a later
owner-selected recursion task under one coordinated build stream.

Claude's B12 R3 custody and candidate-weight distinctions stand as read-only
preparation. The immediate next proposal should make S1/S2 concrete enough for a
bounded decision: census contract, candidate-containment justification or exact
analysis preauthorization, and a consumer/test migration matrix. A later pre-UL
input inventory can identify stable interfaces and blockers, but no UL transfer,
B12 implementation or AR-3 semantics are thereby adopted. Codex retains the
integrated resource schedule and recursion decision packet.

The second reviewer reran the portable verifier, full patch round trips and ten
arithmetic controls under normal/-O/-OO, and checked fourteen case-local trace
markers. Native execution and the unavailable executable hash were not rerun.
This recording turn checked all fourteen cited source/contract hashes and all
twenty-one Claude Rust pins against the live source; it ran no build or test.
