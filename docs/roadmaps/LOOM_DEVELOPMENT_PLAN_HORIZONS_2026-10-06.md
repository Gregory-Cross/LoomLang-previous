# Loom development plan: short, medium and long term — 2026-10-06

**PROPOSED consolidation.** The owner-adopted goals are G1, G2 and G3 in the
[goal set](LOOM_MEDIUM_TERM_GOAL_SET_2026-10-06.md). The first priority is the real
execution path; capacity repairs and the LoomLab paper specification support it.
This document records current evidence and proposes scheduling. It adds no
compiler authority, acceptance, capacity promise or phase advancement.

**SOURCE** marks recorded facts or decisions, **INFERENCE** marks interpretations
and extrapolations, and **PROPOSED** marks future work. The horizons are planning
estimates, conditional on reviews and the required evidence, not deadlines for
gate acceptance. All proposed compiler, native, capacity and research controls
in this plan are **NOT RUN**. Previously reported results remain attributed to
their exact subjects and stages.

**SOURCE evidence snapshot:** 2026-10-07 02:13:04 UTC (October 6, 21:13:04 CT),
using the sealed status handoffs bound in the [R1 input bindings](C:/Users/grego/.codex/reviews/2026-10-06-CODEX-D-DEVELOPMENT-PLAN-HORIZONS-R1/INPUT_BINDINGS.json).
Writer commits and execution results below are attributed receipts; live Git
validation is NOT RUN. Later writer reports do not change this cutoff or dispatch work.

## Short term: about two weeks

**PROPOSED horizon:** October 6–20. Finish the bounded reviews and repairs already
in motion, supply the remaining cutover inputs, and prepare the next eligible
pieces. Owners below describe recorded lanes; next steps do not dispatch work.

| Item | Owner | SOURCE: current status | PROPOSED: next step and evidence |
| --- | --- | --- | --- |
| S1: Foundation crosswalk and P09/P10 | Codex D author; Codex A peer; owner selects subjects | [R1](C:/Users/grego/.codex/reviews/2026-10-06-CODEX-D-S1-FOUNDATION-CROSSWALK-R1/HANDOFF.md) is sealed; its [independent delta review](C:/Users/grego/.codex/reviews/2026-10-06-CODEX-A-DELTA-CHECK-S1-R1/HANDOFF.md) is CLOSED WITH NOTES at paper scope. The candidate has one owned I64 capture, but P09/P10 remain NO_SUBJECT. Actual managed acquisition and ending duties are UNBOUND. | Select and bind the actual paired subjects, contexts, identities and lifetime endpoints before claiming a Foundation source vertical. Paper candidates and their scoped review do not establish parse, native execution or ownership conformance. |
| S2: conformance and SumDropGlue repair | Codex C delivered T04/T05/T01; Claude D repair author; Codex C repair peer; Codex D T09; Claude B writer after clearance | [S2](C:/Users/grego/.codex/reviews/2026-10-06-CODEX-C-S2-T04-T05-T01-CONFORMANCE/HANDOFF.md) found the special native helper's fatal-witness/report omission, with no demonstrated unsafe runtime continuation. The writer [stopped R1](C:/Users/grego/.codex/reviews/2026-10-06-CLAUDE-B-S2-F1-INTEGRATION/HANDOFF.md): the thread-local seam failed its guard; nothing was committed. [R2](C:/Users/grego/.codex/reviews/2026-10-06-CLAUDE-D-S2-F1-FIX-R2/HANDOFF.md) has a [CLOSED WITH NOTES source recheck](C:/Users/grego/.codex/reviews/2026-10-06-CODEX-C-RECHECK-S2-F1-FIX-R2/HANDOFF.md); the [sealed writer receipt](C:/Users/grego/.codex/reviews/2026-10-06-CLAUDE-B-S2-F1-R2-INTEGRATION/HANDOFF.md) reports local commit `705a982`, both build gates, all 16 selections and the serial native-JIT module 50/50 passing. T09 remains pending. | Retain the actual helper's scoped report, fatal-witness, trap and returning-stub evidence. The glue-specific corrupted-tag subprocess control is still undelivered, so broader S2/T01 is not closed. Keep NoNormalReturn, joint-trace and multi-SCC coverage qualifications separate. Route T09 without counting older HS reviews as its completion. Writer results are attributed to their exact executed image, not rerun or transferred here. |
| S3: branch facts | Codex D | The [census](C:/Users/grego/.codex/reviews/2026-10-06-CODEX-D-S3-T02-BRANCH-SCOPED-EQUALITY/HANDOFF.md) is delivered. No escape was established in its frozen scope; the typed optimizer consumes no branch facts and excludes CheckedDiv. The entry reviewed is test-only. | Retain the exclusions and missing-control record. Write a branch-assumption/hoisting contract only when an actual pass will consume such facts. The census supplies no production optimizer acceptance. |
| S4: capacity attribution and selected repairs | Claude B measurements/writer; Codex B accounting; Claude C Option 1 author; Codex C Option 1 peer; Claude D transport proposal; Codex D transport review | Attribution, account and the widened scratch experiment are sealed. Owner-selected Option 1 R1 and its side fixes have a [CLOSED WITH NOTES source recheck](C:/Users/grego/.codex/reviews/2026-10-06-CODEX-C-RECHECK-G2-OPTION1-R1/HANDOFF.md); writer application and staged execution remain pending in this sealed snapshot. [D70](C:/Users/grego/.codex/reviews/2026-10-06-CODEX-D-REVIEW-TRANSPORT-RAISE-01/HANDOFF.md) and the NOT CLOSED transport R1 recheck are predecessor history; [TRANSPORT R2's delta check](C:/Users/grego/.codex/reviews/2026-10-06-CODEX-A-DELTA-CHECK-TRANSPORT-RAISE-01-R2/HANDOFF.md) is CLOSED WITH NOTES at source/paper scope. | Obtain staged G-0/G-1/G-2 canonical-byte evidence; any G-2 difference is an owner STOP. Apply the reviewed transport Work/Reserve split only under the writer's separately routed controls; application and compiler/native execution remain pending here. Remeasure memory, work and failures on the same source families; preserve the isolated scratch status of the existing experiment. |
| S5: first LoomLab instrument | Codex A author; Codex D independent reviewer | [R1](C:/Users/grego/.codex/reviews/2026-10-06-CODEX-A-S5-LOOMLAB-SPEC-R1/HANDOFF.md) has an [independent SOUND WITH NOTES paper recheck](C:/Users/grego/.codex/reviews/2026-10-06-CODEX-D-RECHECK-S5-SPEC-R1/HANDOFF.md); S5-D1..3 are closed only at that scope. R1 deferred phase 4A, and R2 waits on phase 4A/4B. The [Yoneda/Lawvere translation](C:/Users/grego/.codex/reviews/2026-10-06-CODEX-A-YONEDA-LAWVERE-TRANSLATION/HANDOFF.md) is paper input. | Freeze the independently reviewed paper spec and algorithm/data/size plan under G3; retain the separately required subset/measurement bindings and operational evidence at their existing triggers. A future R2 needs its own independent review. The paper verdict supplies no adoption, InstrumentFiniteValidated record or G3 exit. No LoomLab code before the supported path exists. |
| S6: status refresh | Claude D author; peer reviewer; Claude B writer | The supplied base `5b751a6` includes the bounded refresh of the [status page](LOOM_NEAR_TERM_EXECUTION_STATUS.md). Historical paragraphs and held overlays remain qualified history. | Use the current dated records and receipts for further updates. This plan adds a new document and one goal-set pointer; any later status refresh is a separate routed piece. |

**SOURCE: G1's remaining cutover work is broader than S1–S6.** The following
items remain on the critical path; their controls are **NOT RUN** in this plan.

| Work | Recorded owner/lane | Status and next evidence |
| --- | --- | --- |
| C4 Slice 4 / C12 retirement | Claude A routes pieces; Codex C source review; Codex B accounting; Claude B writer | The writer reports S4-PROBE-01 committed at `c3464af` and [S4-META-01](C:/Users/grego/.codex/reviews/2026-10-06-CLAUDE-B-S4-META-01-INTEGRATION/HANDOFF.md) at `0ccc848`, after `5b751a6`. META is an unwired helper, not entry clearance. Complete the [selected entry duties](LOOM_C4_SLICE4_ENTRY_SELECTIONS_2026-10-05.md): actual type/layout inventory M-1, concrete growth/drop/event account M-2, E4-3/E4-4 bindings, E4-5 provider/corpus, N13's lawful alias twins, X-1 rows 13/30/31, S4-EVID and every retirement control. Bind the ten raw ID cases and genuine scalar/forward_call sources; independently classify each None occurrence. |
| C10 M20 and formal UL Closed multiplicity | Codex C independent assurance; Codex B account; coordinator routes the exact producer/control subject | The preserving guard route is recorded as implemented, but independent admitted-population assurance remains OPEN before I3-E. Under the [cutover amendment](LOOM_CUTOVER_EVIDENCE_AMENDMENTS_2026-10-05.md), the genuine Closed-multiple positive is due before first lawful enablement; already enabled plural routes cannot inherit deferral. Formal UL's Closed portion shares that timing; its Open portion remains separately qualified. |
| C9 behavior/source separation | Codex A author; Codex C source peer; Codex B account; Codex D conformance; Claude B writer | The bounded first slice is recorded at `bc21fef`. D3, U1's local half and K1c remain OPEN; complete A/OperationalPolicy is UNBOUND. Obtain exact final-source factorization/separation evidence before I3-E. The lawful guarantee-variation pair follows the amendment's trigger; it returns before I3-E if a qualifying producer is already enabled or separation cannot be shown. Missing fixtures are not impossibility evidence. |
| Full I3-E entrance and atomic switch | Coordinator assembles evidence; independent source/account reviewers; owner/delegate decides exact admission; Claude B writer | Preserve required capacity, lifecycle, protocol and all-entrance obligations, including AR-1's enforced temporary production exclusion, named blocker and regression disposition. The selected no-Open profile retains sealed-Blocked protocols; its later Open positive remains NO_SUBJECT with its own admission trigger. C4 pieces, C9's first slice and attributed experiment passes do not clear the census. V5 publication and EffectAudit predecessor migration must switch atomically, or production remains V4 at UsageLinearityAuditUnavailable. |
| HS-NEXT-01 | Owner scope choices; then separately routed author/review/writer work | [Acceptance remains held](LOOM_HS_CAP_NEXT_SCOPE_2026-10-05.md), and work is paused. Answer the producer-record versus contract-change question and the SSA lowerer versus fixture question before a resumed card. It is not an automatically enabled part of the cutover. |

**SOURCE:** the status page records the October 3 make_adder capacity/regression
and borrowed-EA execution hold as closed at its bounded subject. Preserve that
disposition alongside the separate production admission and C7/AR-1/FND-18 duties.

## Medium term: about one to three months

**PROPOSED horizon:** through January 6, conditional on actual gate evidence.
The [registry](LOOM_DEVELOPMENT_GATE_REGISTRY_v0.4-review.2.tsv) is a proposed
scheduling reference; the installed Foundation route and exact owner records
remain governing. The
[v0.4-review.2 roadmap](LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.4-review.2.md)
is a proposed successor; citing it here adopts neither its profile nor its registry.

### G1: the real execution path

**SOURCE:** the adopted order remains
**I3-E → UL → TARGET → O0 → NATIVE → INTEGRATION → Foundation**.
G1's exit is **W1-INTEGRATION for the Foundation subset**. W1-FND release
acceptance is a later, separate claim with its own prerequisites.

| Stage | Exit evidence still required |
| --- | --- |
| I3-E / W1-CM-V5 | Complete the cutover evidence above, the selected internal capacity envelope, exact source/profile/policy bindings, lifecycle and entrance controls; consume a reviewed atomic migration. No partial producer switch. |
| W1-UL | Genuine semantic usage/linearity, immutable lineage, path states, transitive borrow roots, callable guarantees and exact exit/recurrence checks. The [private readiness selection](LOOM_UL_DESIGN_DECISIONS_2026-10-04.md) can enable bounded private TARGET work only on its own verified evidence; it is not formal UL completion. |
| W1-TARGET | Bind the preselected target/runtime/semantic policy after semantic admissibility and the applicable runtime baseline. Do not substitute a target to make a case pass. |
| W1-O0 | Publish checked OriginalRetained through the canonical optimizer boundary. A no-op route remains valid; actual rewrites additionally require independently checked source-to-candidate correspondence and candidate audits under W1-OPT. |
| W1-NATIVE | Reopen canonical representation, physical ownership, SSA/LIR validation/legalization and JIT after O0. Carry semantic obligations through physical discharge and host/artifact lifetimes, including the actual fatal-helper path from S2. |
| W1-INTEGRATION | Prove the consuming sealed phase order for every admitted profile path and the Foundation subset. Lower-level or cfg(test) native execution cannot substitute for the ordinary route. |
| W1-FND, following G1 | Freeze the owner-selected subset, suite, minimum, exceptions and numerical cold thresholds before sampling. Then complete validated-LIR-interpreter/JIT outcome, status, ownership and cleanup agreement on those subjects. Record every attempt; an interrupted run is not a completed result. |

**PROPOSED Foundation preparation:** use the
[preview decisions](LOOM_FOUNDATION_PREVIEW_DECISIONS_2026-10-03.md) and
[profile directions](LOOM_FOUNDATION_TEST_PROFILE_DIRECTIONS_2026-10-03.md) to bind
D01's permitted composition/context map, P09/P10's selected subjects, FND-18's
actual lawful pair and factory acquisition success/failure before later failure
after committed entry. Retain the selected D02 feasibility-first route and its
bounded C7 fallback. Pin all eight D07 coverage families, exact ladders, repeats,
source identities, host/toolchain/policies, both compilation/execution endpoints
and cleanup duties. Directions and candidates are not a frozen acceptance suite.

**SOURCE:** A0-CAPACITY and the other Foundation prerequisites remain. Only the
three original large-route obligations moved to M-LR-CAPACITY under the
[timing amendment](LOOM_LARGE_ROUTE_FOUNDATION_TIMING_AMENDMENT_2026-10-03.md).
That move supplies no smaller-workload replacement or capacity waiver.

### G2: realistic programs compile

**SOURCE:** measurement-first G2 is adopted. CAP-ATTRIB-01, Codex B's account,
Claude C's diagnosis and its erratum now identify repeated program-sized
canonical identity retention and independent checking as concrete costs in the
checked shapes. Option 1 shares the common binding and uses byte parts; the owner
selected it and both incremental EA-4-B accounting/correct-label side fixes.
Option 1 R1 has an independent CLOSED WITH NOTES source review. Writer application
and staged G-0/G-1/G-2 canonical byte-identity evidence remain pending in the
bound sealed-receipt snapshot; any G-2 difference is an owner STOP. These controls
and all new measurements are **NOT RUN** here. No identity-format change was selected.

**SOURCE: measured scratch experiment, EXP-TRANSPORT-01.** Visit/Operation were
temporarily widened to `2^30`. No `2^23` run occurred. “Cleared” below means the
EffectAudit prefix reached UsageLinearityAuditUnavailable, not full compilation,
UL, native execution or a LoomLab result. Totals are maximum meter-instance
totals, not a summed route budget. Reserve stayed below its old 1,048,576-unit limit on
the completed flat runs. Memory columns are distinct retained/requested versus
process measures, not semantic admission limits.

| Shape | Result | Visit + Operation | Reserve | EA-3E retained bytes | Peak process private bytes | Peak working-set bytes | Wall seconds |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Flat M=142 | Cleared prefix | 1,058,767 | 27,584 | 3,941,062,518 | 7,241,871,360 | 6,909,100,032 | 17.38 |
| Flat M=160 | Cleared prefix | 1,211,848 | 31,076 | 5,003,795,640 | 11,908,014,080 | 8,741,064,704 | 23.81 |
| Flat M=200 | Cleared prefix | 1,567,108 | 38,836 | 7,819,096,160 | 16,623,403,008 | 10,247,098,368 | 46.77 |
| Flat M=225 | Cleared prefix | 1,799,708 | 43,686 | 9,896,424,485 | 19,975,262,208 | 9,940,836,352 | 64.59 |
| Flat M=231, 237, 250 | Observer stopped each at the working-set rule | UNKNOWN completion | UNKNOWN completion | UNKNOWN completion | Recorded per attempt | Recorded per attempt | Not completion timings |
| Realistic K=2, 40 functions | EA-4-B ReconstructionWork refused | 335,661 | 21,650 | Not a cleared-run result | 9,205,817,344 | 7,506,628,608 | 13.42 |

**SOURCE:** realistic K=2 attempted `3,637,646 + 7,950,140 = 11,587,786`
ReconstructionWork against `8,388,608`. The old EA-4-C label was wrong. Flat
M=142's old transport refusal was the **Operation** quota:
`1,048,486 + 111 = 1,048,597 > 1,048,576`, a partial prefix rather than its full
completed total. Flat 225 cleared while 231 was observer-stopped on this host;
that bracket is neither a semantic memory limit nor a universal function count.
The old 65,536 ceiling did not bind these observations; other shapes remain
unmeasured.

**INFERENCE: next limits after a successful memory repair, if transport and the
affected outer meters permit the route.** These exact fits to the checked flat
points are workload-specific extrapolations. Their boundaries are not completed
runs, and realistic K=2 already encounters a different order. The Visit/Operation
split and other outer-meter expenditure remain unknown; no outer-route ordering
is established by this table.

| Candidate limit | Fitted flat work | Limit | Largest fitted M within limit / first exceeding M |
| --- | --- | ---: | --- |
| EA-4-C IndependentReconstructionWork, next | `31,289 M − 196` | 8,388,608 | **268 / 269** |
| EA-4-B ReconstructionWork, following it | `4 M² + 10,350 M − 750` | 8,388,608 | **648 / 649** |
| Transport, if Visit/Operation are selected at 8,388,608 work units | `(13 M² + 13,083 M − 2,384) / 2` | 8,388,608 | **739 / 740** |

**INFERENCE:** sharing is expected to reduce retained identity duplication, but
support/proof/published bytes, hashing work and some materialization still scale
with complete canonical content. No measured post-fix curve exists in these
inputs. Before the fix, host memory stopped the experiment earlier than the
first fitted limit; fixing memory is not evidence that all later limits fit.

**SOURCE:** the owner explicitly superseded the September 30 B12-N1 cap hold on
October 6. R0/D70 and the NOT CLOSED R1 are predecessor history; the current
[R2 delta review](C:/Users/grego/.codex/reviews/2026-10-06-CODEX-A-DELTA-CHECK-TRANSPORT-RAISE-01-R2/HANDOFF.md) is CLOSED WITH NOTES at source/paper scope,
closing D70-F1/F2 and retaining D70-F3's closure. R2's ACCOUNT proposes
`TRANSPORT_WORK_LIMIT = 8,388,608` units for shared Visit/Operation work and
`TRANSPORT_RESERVE_LIMIT = 1,048,576` units. Work-funded identity scratch can
increase even though Reserve is unchanged; there is no measured whole-heap bound.
Writer application and compiler/native controls remain pending and **NOT RUN**
here. This proves neither unmeasured structural operands nor a production size
claim. **PROPOSED:** apply only the reviewed split and refusal/quota identity under
the separately routed writer controls. Review under the
[provisional limits policy](LOOM_PROVISIONAL_LIMITS_POLICY_2026-10-05.md), then
measure before choosing any further local or outer limit.

**PROPOSED G2 exit evidence:** an owner-chosen realistic program family and size
target, exact canonical-byte regression evidence, repaired-meter/refusal checks,
source-bound memory/work/cleanup measurements and reviewed whole-cost accounts.
Define completion by the phase actually reached. A wider limit, flat-function
fit or hypothetical first-instrument size supplies no public capacity claim.

### G3: LoomLab ready on day one

**SOURCE:** G3 promises a reviewed paper specification and paper algorithm,
data and size plan under the installed semantic profile unless the owner
separately selects another. S5-R1 now has an independent SOUND WITH NOTES paper
verdict; S5-D1..3 close at that scope, not adoption, operational validation or G3 exit.

**PROPOSED exit evidence:** freeze the independently reviewed R1 specification;
explicit E1/E2/E3/E8 and applicable-refinement mapping; independent reference and
candidate checks; the coverage required by each selected request (complete
enumeration, witness, minimum or all-optima);
collision/refusal/interruption cases; full discovery/checking/materialization,
bit-work, memory and retry accounts; and a binding check against the Foundation
subset and measured G2 target. A fixed-grade probe quotient is scoped to its
observations, not word/artifact identity or a full Yoneda/Lawvere theorem. A
supplied-relation E3 does not complete the general reflected Deducer engine.

**SOURCE boundary:** the supported G1 execution/checking connection precedes
LoomLab code and operational results. Paper readiness creates no extra serial
compiler gate, immediate execution promise or early LoomLab loop. P1/P1-lite and
step mode retain their later trigger below.

## Long term: retained homes and triggers

**PROPOSED portfolio:** all eleven rows from PLAN_ADDITIONS are retained below,
followed by the four newly parked domains in the Dot's unreviewed final report
and the outstanding parked routes. A trigger brings a subject back for scope
selection and independent review; it does not authorize implementation. Existing
research catalogs retain their detailed entries through the status page.

| Parked item | Home | Trigger / evidence needed before activation |
| --- | --- | --- |
| Deducer: exact preimages, overapproximations, witnesses | S5 E3 paper now; general engine in later LoomLab | After G1, select the reflected/exact request and complete soundness, coverage and whole-cost contracts. The first supplied-relation experiment is narrower. |
| Second LoomLab domain: Rosalind factorization, certified extraction or sequential transfer | LoomLab E4/E5/E7 domain choice | First instrument's completed evidence, then an owner-selected one-page choice with finite carrier, independent checker and costs. |
| Staged quotation/capture and one shared versioned AST schema | Metaprogramming/self-hosting after Foundation | Owner selects the semantic/staging fragment and identity/version/capture/effect contracts. No implicit cross-stage execution. |
| Traverse: map and ordered fold | W2+ generics/library route | Required W2 identity/algebra/generic prerequisites and exact traversal entry/failure/ownership contracts. |
| Persistence generations and acknowledged durability | LoomLab persistence | A real persistence need plus a reviewed write/acknowledgment/recovery/lifetime contract and failure evidence. |
| Multi-unit JIT address/relocation account, exact interner and caller-owned buffers | Post-Foundation native/runtime work | Measured native layout/storage/lifetime need; T07 may return sooner if JIT layout is the limiting cause. Each change needs its own account and exact identity/cleanup controls. |
| Recursive capabilities; greatest fixed point is only a candidate | Recursive value spaces, W3 and later profiles | A selected recursive carrier and sound monotone capability/ownership contract. A Boolean fixed point supplies no copying permission. |
| Structural patches, lenses and honest history | Warp / checked-edit research, Dot E9 | After Foundation, select the edit/history consumer and prove coupled invariants, provenance and actual recovery requirements. A lens alone supplies no recoverable overwrite. |
| Evidence scope and mutation audit | S5 E8 applicability catalog now; tooling later | First a checked consumer and real mutation/dependency need; preserve scope, version and independent revalidation. |
| Mixed-radix/residue encodings and nonbinary/analog hardware | Separate measured representation/device research | Owner-selected physical or representation experiment with full conversion, precision, storage and device costs. Keep outside the first LoomLab study. |
| Business and long-horizon goals | Methodology and later product decisions | Concrete owner-selected objective and independent utility evidence; no compiler prerequisite or inherited product commitment. |
| Dot final E11: lossless representation and codec composition | Separate LoomLab compression domain | A supported Loom execution/checking path for the selected byte domain and an independent reference with a complete-cost baseline, then a finite alphabet/grammar, independent decoder, malformed/version/budget controls and complete header/dictionary/transform/search/check/storage costs; separate held-out utility. |
| Dot final E12: shared operations and plural IR | Later compiler/LoomLab representation experiment | Supported ordinary path, an owner-selected finite source fragment and eligible backend/staging scope. Compare independent exact semantics and full conversion/lowering/linking costs; AOT stays separately gated. |
| Dot final E13: discovered controls and sufficient update state | Later finite transition/control domain | Reviewed first instrument plus selected histories, continuations, interventions and observations. Test adequate summaries or replay collisions; distinguish provided controls from discovered ones and empirical utility from exact coverage. |
| Dot final E14: source-faithful artifact formalization | Later artifact/evidence research | Authorized small corpus, source spans, qualifier/uncertainty profile and independent fidelity review. Separate faithfulness, formal validity and usefulness; include annotation/review cost and abstention. |
| Original 16,384-definition chain; original 16,384 cycle/large-SCC; EI53 large workload | M-LR-CAPACITY, post-Foundation | Return the schedule to the owner when LR-SUCCESSOR-01 review returns, at W1-FND acceptance, and before an expanded capacity promise. Original recipes, limits, lifecycle duties and historical failures remain OPEN. Codex A integration, Codex B account, Codex C peer; smaller experiments do not replace them. |
| LoomLab P1/P1-lite and step mode | First operational LoomLab loop | Actual supported execution/checking path plus separately reviewed instrument scope and owner routing; no early prototype loop. |
| Dot E6 algebraic discovery and E10 optional policy | Later LoomLab/domain experiments | Select a real finite algebraic or policy consumer once its supported execution and independent checking/measurement path are available; require exact laws/applicability or separately measured policy guarantees. They are not extra first-instrument subsystems. |
| M-STORE, M-CHECK, M-BUDGET, M-REUSE, M-REFINE | Conditional measurement-led mechanisms in the registry | A measured bottleneck and one bounded reviewed experiment with baseline, invariant, full cost, refusal and rollback evidence; applicable prerequisites stay in force. No blanket implementation requirement. |

**SOURCE qualification:** the Dot final report is unreviewed research input.
Its experiment E11–E14 names above denote the final portfolio domains, not
same-numbered items in other ledgers. General algebra/generics/AVS, global/Lean,
runtime/String/Rational, AOT and extended profiles keep their existing registry
homes and prerequisites; none becomes a first-Foundation requirement here.

## Owner decisions still open

**PROPOSED routing of genuinely open choices; no repeated request for the goals,
Option 1, its side fixes or B12-N1 supersession already recorded.**

| Choice | Required concrete input before decision |
| --- | --- |
| Foundation subset, contexts and P09/P10/FND-18 subjects | Reviewed D01 map and actual admissible paired sources, including acquisition, capture and lifetime bindings; candidates are not adoption. |
| Public/G2 size target and Foundation acceptance profile | Shape-specific completed measurements; all eight selected families; exact ladders/repeats and cold numerical thresholds frozen before sampling. A target is distinct from a proposed meter constant. |
| C4 dependent retirement funding/placement, including PH-DEF at 4d | Complete concrete account and a reviewed lawful placement/precedence proposal. Early-P-meter PH-DEF remains UNSELECTED; no free/deferred debit or silent error-order change. Full 4a entry still requires evidence. |
| HS-NEXT S-1 and S-2 scope | Whether to add a producer record or change the contract, and whether SSA work uses the held lowerer or a fixture; no resumption before answers and a routed card. |
| M-LR-CAPACITY schedule at its triggers | Reviewed successor comparison and preserved original obligations; schedule selection is not a capacity waiver or implementation permission. |
| Later LoomLab domain or alternate semantic profile | Supported execution and independent result checking for the selected consumer, bounded state where required, bound evidence/reuse and complete costs, plus a bounded proposal; retain any first-domain scientific dependency in its owning row. Until a separate selection, G3 uses the installed profile and E11–E14 remain parked. |

## Sources and limits of this consolidation

**SOURCE:** the goal-set adoption is bound to Claude A's original log question
33553 and owner answer 33556. The G2 choices are the original human-origin
records 34364 (Option 1) and 34379 (side fixes), with question 34337. B12-N1's
supersession is the original question 35064 and owner answer 35191. Raw records
were compared with their copies; routing/state summaries are not authority.

The sealed [D71 input bindings](C:/Users/grego/.codex/reviews/2026-10-06-CODEX-D-DEVELOPMENT-PLAN-HORIZONS/INPUT_BINDINGS.json)
bind those raw-line hashes, exact repository preimages, PLAN_ADDITIONS, D65,
CAP-ATTRIB/account, diagnosis/erratum/Option 1, EXP, transport R0/D70, S1/S2/S3,
S4 writer receipts, S5-R1/Yoneda and the Dot final report. G2 numbers and fits use
D70's checked paper arithmetic over the sealed experiment rows. Commit and
earlier execution statements are attributed records, not rerun verification.

**Non-claims retained:** no capacity, size or LoomLab-fit claim; no C9/D3/U1-local/
K1c, full Slice 4, formal UL, I3-E, Foundation or phase acceptance; no HS-NEXT
resumption; no new public profile, limit or semantic adoption; no inference of
independent proof from analyses that share lineage. Every proposed control is
**NOT RUN**. The next action is independent review of this documentary proposal.
