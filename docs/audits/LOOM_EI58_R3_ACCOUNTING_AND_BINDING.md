# EI58 third-round accounting and finite binding correction

Base: `78702e9750f7393d3c5b6863a22cc1588bf8d4d5` on `codex/w1-cm-t-r2`.
Status: R3 correction accepted at its stated admitted-private scope in the
[owner decision](LOOM_EI58_C_V2_OWNER_ADOPTION_AND_IMPLEMENTATION.md#separate-dispositions).
The later [C V2 source-review acceptance](LOOM_EI58_C_V2_SOURCE_REVIEW_ACCEPTANCE.md)
has its own exact subject. Execution receipts remain external and source-bound;
historical EI58 counts do not verify this postimage. No Git freeze is recorded.

## Resource meaning

The production endpoint adapter uses the existing flat EA-2 rows and retained
D targets/requirements. Construction and reverse-scheduled independent checking
each start a fresh endpoint meter while charging the same sticky owning Scope.
No V4 relation tables or new production quotas are introduced.

| Resource | Flat population, charged once per lane before interpretation |
| --- | --- |
| PredecessorEdges | Each structural child link |
| SequenceRelations | Each Seq row, plus a Call row with ordered argument children |
| RegionArmRelations | Each Choice/Decision relation group; its arms are already child links |
| InvocationRelations | Each retained target entry, including closed candidate arms and Open entries |
| CallableEquationReferences | Each row's retained finite callable-member requirement opened by identity validation; no SCC unfolding |
| ControlRelations | Each stored typed control equation |

These populations describe the flat adapter's actual retained relations. They
are not a reconstructed count of V4's intermediate slots or relation records.
The callable-reference guard counts every retained row/reference association,
including repeated associations across different rows; within each row D has
already checked the requirement set. Loading a shared default is not a guard:
each applicable population now has an explicit debit.

`FixedPointQueueOperations` pays for every scheduled row visit, the Seq final
child, all potentially inspected Choice/Decision continuation operands, all
Call target-continuation operands, and every child-link propagation. Full
operand-range precharges cover short-circuit scans before any operand is read.
`FactRefinements` pays only actual Unknown-to-May changes. The test-only row
visit count distinguishes scheduling from static populations and does not enter
production storage or semantic identity.

`GeneratedSupportHyperedges` and `PropagationProofWork` are genuinely absent:
the sealed production profile has no positive witnesses, generated support DAG,
or selected positive proof. They are not used as convenient generic work bins.
The other existing coordinate, outcome, semantic projection, completeness,
may-failure and actual-use reconstruction charges remain. The owning Scope's
existing source/canonical read, comparison, storage and cleanup charges remain
separate from the endpoint category counts. Independent accounting is not a
second admission allowance.

## Controls and preservation target

The admitted nested composition has nine rows, eight child links and four
sequence relations. Forward/reverse schedules must report the same static
populations but different row visits and work. Exact/one-under test-local limits
exercise populations, fixed-point work and aggregate work independently; denied
attempts release transient storage. Choice operands, call targets, callable
requirements and controls have additional source-derived accounting controls.

The test-only `i3b_endpoint_ei58_preservation.rs` retains the original EI58
constructor. Twelve admitted subjects, under both schedules, compare checked
facts, summaries, complete requirements, readiness and complete canonical
endpoint bytes before/after the accounting correction. Shared semantic helpers
and the encoder are unchanged. This is an accounting-only preservation oracle,
not a new independent semantic analyzer. Deliberately tight quota outcomes may
change; that does not authorize changing semantic results for shared successes.

The finite vector consumer now reads a stored typed equation and actual dense
arm/edge-identity coordinates. It accepts FF/GG, rejects FG, permits rebinding
in an explicitly separate entry, and rejects mixed coordinates even with equal
summary payloads. Removing/replacing the equation or mutating its vector rule
changes acceptance. The two-owner source still returns P's checked rejection;
its real candidate coordinates are component inputs, not fabricated admission.

## Separate compatibility decision and stop

This section retains the R3 subject's pre-adoption boundary. The owner subsequently
adopted C V2 and the [source-review disposition](LOOM_EI58_C_V2_SOURCE_REVIEW_ACCEPTANCE.md)
accepts its corrected implementation at the selected finite private scope. The
older V1 rejection described above is not a current C V2 completion blocker.

The [compatibility successor proposal](LOOM_EI58_COMPATIBILITY_SUCCESSOR_PROPOSAL.md)
covers combination, satisfaction, independent exactness, attributed common
representation and both directions of NoCommonProtocol evidence. C/I1 semantics
are unchanged by R3 itself. Its proposed owner-neutral relation required explicit
owner adoption before implementation; that separate decision is now recorded in
the linked successor. This does not reinterpret R3 as having changed C/I1 semantics.

No call/recursive resolver repair, EI53 work, capacity completion, I3-C/EA-4,
production cutover, Git publication, verifier claim or performance study follows.
The migration archive, Cargo.lock, HEAD and real index are preservation inputs.
