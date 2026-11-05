# Loom implementation roadmap — current working plan

**Status as of 2026-10-06:** this headnote indexes the owner-recorded current
roles and recent commits. It adopts nothing, completes no gate and authorizes no
production switch. Earlier writer and lane assignments identified below are
historical. Dated decisions, audits and gate obligations below keep their stated
scopes and their own supersession rules; for example, the October 5 cutover
evidence amendment and the October 3 large-route timing amendment remain
operative at their named scopes.

- **2026-11-05: the fully checked work is paused.** See the [2026-11-05 decisions](LOOM_DECISIONS_2026-11-05.md). Older sections below stay as history and keep their stated scopes; they are not the active plan.
- **Roles.** Under the owner's arrangement of 2026-10-05 at about 18:20, Claude B
  is the repository writer: it applies, builds, tests and commits locally. The
  standing requirements continue: one active repository writer, one native build
  at a time, and independent review of outside patches before the writer applies
  them. Do not assume every preserved or committed copy of AGENTS.md carries the
  current role text; the owner's record and the goal set below identify the
  roles. Statements below that make Codex A the sole writer record the earlier
  arrangement.
- **Goals.** The owner-approved
  [medium-term goal set](LOOM_MEDIUM_TERM_GOAL_SET_2026-10-06.md) adopts three
  goals and the measurement-first start of G2. It changes no limit, design,
  phase, acceptance or cutover, and the critical path keeps its order.
- **Recent critical-path commits** (read-only `git log`, `201c758` through `477ea21`):
  - `c3464af` adds the test-only S4-PROBE-01 C4 Slice 4 probe (R4). All added
    code is `cfg(test)`; no production behaviour changes.
  - `bc21fef` adds the C9 first slice (R2): the production C1-C4/P1 separation
    with test-only seams and controls. **D3, U1's local half and K1c stay OPEN**;
    complete A and OperationalPolicy stay UNBOUND.
  - `0338794` ignores the four F-1 iterate tests with the owner's F-1 reason
    (option c); two-parameter tail loops are decided at the Foundation syntax pin.
  - `477ea21` records the goal set above.
- **Test-only demo commits.** `201c758`, `f7f94a2` and `bc62ae5` add a private
  `cfg(test)` live demo runner, a Sierpinski-carpet image mode and
  optimizer-challenge fixtures. They run on the test-only native route, which
  bypasses production EffectAudit and UsageLinearity; they are not Foundation or
  W1-NATIVE acceptance, or production-conformance closure, evidence and add no
  production surface.
- **Dated records not linked elsewhere on this page:**
  [Foundation preview decisions](LOOM_FOUNDATION_PREVIEW_DECISIONS_2026-10-03.md),
  [Foundation test-profile directions](LOOM_FOUNDATION_TEST_PROFILE_DIRECTIONS_2026-10-03.md),
  [UL applicability decisions](LOOM_UL_APPLICABILITY_DECISIONS_2026-10-03.md),
  [UL design decisions](LOOM_UL_DESIGN_DECISIONS_2026-10-04.md),
  [C4 Slice 3 entry decisions](LOOM_C4_SLICE3_ENTRY_DECISIONS_2026-10-04.md),
  [C4 Slice 4 entry selections](LOOM_C4_SLICE4_ENTRY_SELECTIONS_2026-10-05.md),
  [provisional numerical limits policy](LOOM_PROVISIONAL_LIMITS_POLICY_2026-10-05.md),
  [HS-CAP next scope](LOOM_HS_CAP_NEXT_SCOPE_2026-10-05.md). The
  [October 3 timing amendment](LOOM_LARGE_ROUTE_FOUNDATION_TIMING_AMENDMENT_2026-10-03.md)
  and the [October 5 cutover evidence amendment](LOOM_CUTOVER_EVIDENCE_AMENDMENTS_2026-10-05.md)
  are linked in the headnotes below.

**October 5 C4 Slice 3 integration:** the [reviewed implementation](../audits/LOOM_C4_SLICE3_INTEGRATION_2026-10-05.md)
is integrated at its bounded private scope after C source and B accounting
clearance. Final R2 evidence is 44/45; the original explicit-bound AO refusal
remains NONPASS with B/C UNREACHED. The audit carries the corrected Curry
work-prefix formula and the conditions for reopening that refusal disposition.
Earlier Slice 3 paper/held wording below is historical. Slice 4/C12 retirement,
HS-CAP acceptance and production cutover remain separate.

**October 5 cutover evidence:** the [dated owner amendment](LOOM_CUTOVER_EVIDENCE_AMENDMENTS_2026-10-05.md#effective-obligations)
now governs C10 matrix M19/M20, C9's linked guarantee-variation controls and the
Closed portion of formal UL Q1/E02/ULA 982. V5-independent multiplicity assurance
and behavior/source separation evidence remain OPEN before I3-E. The genuine
Closed-multiple positive and C9 pair become due at first lawful enablement under
the amendment's conditions; C9 returns before I3-E if its separation fails or a
qualifying producer is already enabled. Earlier timing statements below and in
the immutable matrix are superseded only at those named scopes. No evidence is
marked complete and no production switch is authorized.

**October 3 make_adder disposition:** the [reviewed integration](../audits/LOOM_MAKE_ADDER_CAPACITY_INTEGRATION_2026-10-03.md) closes the selected capacity/regression and borrowed-EA execution hold before I3-E. Earlier statements below that keep that specific hold open describe predecessor subjects. Production admission, C7/AR-1/FND-18 and the other gate requirements remain separate.

Updated 2026-10-01 (America/Chicago) for `Loom-release-repair`. Exact implementation subjects and
execution evidence live in the named audit receipts; Git HEAD alone is not a
complete source identity. This page does not predict a later checkpoint hash.

Start here for current work, decision deadlines and next eligible development.
The existing filename is retained so links keep working; this is the one live
execution roadmap, not an additional addendum or acceptance registry.
The [versioned roadmap](LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.4-review.2.md)
and [gate registry](LOOM_DEVELOPMENT_GATE_REGISTRY_v0.4-review.2.tsv) retain
their exact bytes and prerequisite graph. Read governing scope through the
[Foundation route](../audits/LOOM_AUTHORITY_ROUTING_v0.5.0-foundation.1.json).
This operational narrative does not adopt semantics, transfer old evidence or
complete a gate.

**Current capacity timing:** the [October 3 timing amendment](LOOM_LARGE_ROUTE_FOUNDATION_TIMING_AMENDMENT_2026-10-03.md)
supersedes decision 4a's Foundation deadline for only the original 16,384-definition
chain, original cycle/large-SCC and EI53 large-workload obligations. They remain
OPEN at **M-LR-CAPACITY: Post-Foundation large-route capacity**, with unchanged
limits, recipes, checks, lifecycle obligations and historical failures. A owns
integration, B the account/design, and C independent review. Return the schedule
to the owner when the paper comparison is reviewed, at Foundation acceptance,
and before any broader capacity promise; none automatically authorizes code.

Foundation retains A0-CAPACITY and its other prerequisites. Its scaling claim
needs an owner-frozen, measured profile for the selected composition, recursion
and captured-callable families, plus the required public disclosure. Exact sizes,
repetitions and numerical gates remain to be selected before acceptance sampling.
The existing make_adder disposition above remains separate. Earlier statements
below assigning the three large obligations to W1-FND are superseded timing
history, not current prerequisites. The versioned registry remains unchanged.

## Downstream owner choices — October 1

The [dated owner record](LOOM_DOWNSTREAM_PROFILE_AND_UL_READINESS_DECISION_2026-10-01.md)
selects the first Foundation returned-closure family (owned by-value scalar captures),
with callback-parameter invocation the first named extension after Foundation. At
I3-E, AR-1 is a temporary **enforced production exclusion**, requiring a named blocker,
all-entrance controls and explicit re-disposition of the existing production regression.
It does not clear make_adder's separate capacity blocker. FND-18's lawful pair stays open.

For the selected no-Open profile, CUT item5 requires exact sealed-Blocked protocol
retention and no invented target; item11's downstream positive is NO SUBJECT, with a
later owner-admitted bounded Open family as its trigger. The open-protocol comparison
channel remains a disclosed structural gap. The frozen CUT text is unchanged.

A genuine, independently verified private UL readiness milestone may enable private
TARGET work. Formal W1-UL completion and the registry dependencies remain unchanged;
production integration/D-F12e is separate. All eight affected UL coverage portions stay
open with their recorded triggers. C9's required guarantee-invariance positive remains
open under its existing wait triggers. No cutover or new implementation is authorized
by recording these choices.

## Match repairs and R5 handoff — October 1

The [dated match decision](LOOM_MATCH_FRONTEND_DECISION_2026-10-01.md) selects
H1 (arm-binder scope), S1 (scrutinee once with atom/SRF exemptions) and T1 (the
temporary, narrowly defined Iterate-to-CurriedStages change). A stages H1, then
S1, with fresh combined evidence and current C2/C3 net accounting. Codex C reviews
the integrated patch; Claude B checks conformance. D-RA is selected as S3R for a
separate later residual-size patch. These repairs have not yet run and do not
admit general guards or advance production past UsageLinearity.

C4 remains a parallel paper lane: Claude B designs the residual V4 dependencies
from [A's fixed-source scope](C:/Users/grego/.codex/reviews/2026-10-01-CODEX-A-C4-DESIGN-SCOPE/HANDOFF.md),
after UL R3 and the I3-E R2 delta review; Codex B independently reviews it. C3's
existing census/weighting and all unretired V4 checks remain the starting point.

R5's [run-02 receipt review](C:/Users/grego/.codex/reviews/2026-10-01-CODEX-C-R5-CONTINUATION-RECEIPT-REVIEW/REVIEW.md)
accepts its bounded calibration/control observations at source `f60a72a`:
21/21 invocations (15 distinct executed selectors), one two-job build. Run-01
remains a separate 43/63 attempt with20 NOT RUN; no sample or pass transfer.
The scalar now completes private Prepared/drop; this is not EffectAudit,
capacity fit or a product gate. Missing physical horizons and make_adder remain open.

## Now: implementation and the next handoffs

| Track | Current state | Next bounded action | Exact waiting boundary |
|---|---|---|---|
| R1 accounting and tooling | R1-CLOSE accepted/closed for the owner-selected September 12 subject | Preserve the [procedure/result acceptance](../audits/LOOM_R1_CLOSE_OWNER_ACCEPTANCE_2026-09-12.md) and appended [reservation reliance restriction](../audits/LOOM_EI21_RESERVATION_RELIANCE.md) | Historical acceptance is not evidence for the refuted reservation-sufficiency assertion; unrelated repairs and nonzero dispositions retain their scopes |
| W1-SIG/Q2 → W1-CM → W1-EA | Original production-V4 CM completion remains owner-accepted. [EI22 W1-EA completion is now owner-selected and recorded](../audits/LOOM_EI22_CALLER_AND_EA_DISPOSITION.md#owner-completion-recorded-with-ei33), on its exact reviewed source/procedure/result | Preserve legacy exit 1/checkpoint whitespace exit 2 as separately accepted nonzero dispositions; reuse the [single EA/I3 consumption map](../audits/LOOM_EI20_EA_I3_CONSUMPTION_MAP.md) and assess later-source applicability where needed | No owner act or repeated review remains pending for EI22 itself. Neither acceptance nor its full matrix transfers automatically to newer source, capacity or cutover |
| Capacity disposition | Owner selected the reviewed finite private-entry corpus under all sixteen unchanged constructor limits | Apply the [bound selection](../audits/LOOM_INDEX_CAPACITY_ATTRIBUTION_2026-09-12.md#owner-selected-private-entry-corpus), retain unresolved source cases, and pin each relying slice's exact coverage | Entry selection is not completed V5-to-EA capacity acceptance. Admission brackets are source-bound observations, not permanent failure requirements; physical/public/cold bounds remain separate |
| Foundation source preparation | FND-SOURCE-01 through [EI18](../audits/LOOM_EI18_OWNERSHIP_AND_RETAINED_AUDIT.md): ten actual-source/public-API tests, including repeated success/rejection/success and same-callable carrier distinctions; all ten rerun in EI20 | Retain complete EA payload/census continuity and exact LIR/backend/JIT cutoff checks; replace stop expectations only when the genuine next production transition is implemented | Preparatory coverage, not W1-EA acceptance, completed execution or permission to bypass UsageLinearity |
| P/D baseline and finite private I3-A | [EI40 is accepted](../audits/LOOM_EI40_CHECKED_D_RESULT_HANDOFF.md); byte denial closes at complete sealed Blocked. [EI41 readiness is closed](../audits/LOOM_EI41_PRIVATE_ENTRY_READINESS.md). [EI44 is accepted](../audits/LOOM_EI44_ROOT_ACCOUNTING_AND_CUSTODY.md) on inventory `9cfd05eb5c62e5d35fa55eece282d1d7843929080ff2fbe3a89d7b24f59cdcf5`, resolving both EI43 holds | Preserve accepted root accounting, inherited tuple-to-identity custody and fresh V3 checks; consume real valid candidates through this interface for private I3-B | [EI54's historical disposition](../audits/LOOM_EI54_PRIVATE_I3B_LIFECYCLE_DISPOSITION.md) moved the large-route prerequisite to I3-E; the [October 1 owner amendment](LOOM_CAPACITY_TIMING_AND_R5_DECISION_2026-10-01.md) now moves the two named routes and EI53 to W1-FND. Finite acceptance is still not unqualified I3-A completion, Open admission or completed capacity |
| Private I3-B — bounded C V2 implementation accepted | [Source-review acceptance](../audits/LOOM_EI58_C_V2_SOURCE_REVIEW_ACCEPTANCE.md) binds inventory `5353979219945e329b152d41a8630a23a3e0b75662c4251e9405b1eb1ff6c6d2`. The former distinct-owner profile-comparison hold and accounting hold are closed for the selected finite private C V2 route | Preserve the adopted compatibility rule, exact first-contributor representative, version routing, corrected P readiness and source recovery. No new adoption, repair or review cycle is required by these findings | The later owner continuation selects the first private I3-C slice below. No unrestricted I3-B/capacity completion, positive production endpoint witnesses, Open admission or production cutover. EI53 and both original real large routes remain open and required before W1-FND under the October 1 timing amendment |
| Private I3-C — EA-4-A/B/C accepted at bounded private scopes | [EI59](../audits/LOOM_EI59_PRIVATE_EA4A_PROVENANCE_AND_DISPOSITION.md), [corrected EI60](../audits/LOOM_EI60_PRIVATE_EA4B_COMPLETED_BEHAVIOR.md) and [EI61 acceptance](../audits/LOOM_EI61_PRIVATE_EA4C_FINAL_VALIDATION.md#source-review-acceptance-and-continuation-2026-09-28) clear their recorded checkpoints | [EI63 owning V4 callable closure correction](../audits/LOOM_EI63_V4_CALLABLE_FAILURE_CLOSURE.md) is source-review accepted on `9a4e3fad0b3c7ce1c3bd2930c23160a40b07e557d99e96bd3cc38db085d6e33e`. [EI65 source-review acceptance](../audits/LOOM_EI65_SEED_ACQUISITION_ACCOUNTING_CORRECTION.md#source-review-acceptance-and-continuation) applies to `f0125662aa2672ea19cec613b2c939a654125f367f8bc8813ad244309563a6b5`: both index and both seed-acquisition findings are closed at the selected completed-control membership scope. All seven pairs agree on membership only. Continue full I3-D, including ordered failures, paired EA assumptions and Iterate coverage. Targeted verification is the standing owner default; broad test runs need a concrete coverage reason | No unrestricted I3-C coverage, operational-equivalence completion, production cutover, public publication, commit/freeze or capacity completion; EI53 and required large routes remain separate |
| Private I3-D — EI70 and EI71 accepted at bounded scopes | R1 accepts [EI71](../audits/LOOM_EI71_RECURSIVE_CLOSED_INDIRECT_COVERAGE.md) final inventory `b35495a5f1a565e75013960f2c50eef6ae7691fc83a0bda4c0a5e96157d5c53b`; the recursive closed-indirect fixture limitation is closed. EI70 acceptance remains intact | Independently built typed-fixture owners finalize and compare: 37 records each, all fifteen channels equal, zero gaps. This is compiler-test execution, not execution/termination of the recursive Loom program. Genuine closed-multi-candidate support and the producer-constrained callable-guarantee positive remain OPEN; explicit-bound gates stay distinct | No further EI71 repair/review is pending. No unrestricted I3-D completion, I3-E, capacity completion, new producer/rule/waiver, commit, freeze or publication |
| Large I3 helper lifecycle | [EI46 accepted](../audits/LOOM_EI46_I3_LOCAL_RECORD_SORTING.md) on inventory `6591c57044e99bed900a01c7ef777681db28f4faeb42ca1dca10588f420b4159`; both original 16,384 helpers complete A/I, exact late rejection and cleanup on 512 KiB under unchanged limits | Sorting hold closed; preserve whole-record association, denial custody and guarded workspace | Helper success is not real P admission or a whole-route completion waiver. Added workspace may reject lowered-storage settings formerly admitted by heapsort. Private B permission comes from EI54, not helper success |
| Real large-source P admission - EI79 screens accepted; no schedule demonstrated to fit both routes | [EI79 acceptance](../audits/LOOM_EI79_VALIDATION_SCHEDULE_AND_RECURSIVE_ENTRY.md#source-review-acceptance-and-delivery-r1-2026-09-30) and the [September 30 decisions](LOOM_FOUNDATION_DECISIONS_2026-09-30.md#large-routes-selected-decision-procedure) preserve independent feeds and partial-prefix qualifications. The October 1 [complete A account](C:/Users/grego/.codex/reviews/2026-10-01-LR1A-COMPLETE-ACCOUNT/COMPLETE_ACCOUNT.md) rejects Schedule A: source canonical reads are at least 159,270,969 (chain) / 143,988,956 (cycle) against 134,217,728. B rejects the chain by 9,815,609; the cycle's 4,189,039 optimistic room leaves its fit UNKNOWN. The [typed-section TS1 design](C:/Users/grego/.codex/reviews/2026-10-01-LRL4-DESIGN-FEASIBILITY/DESIGN_AND_FEASIBILITY.md) needs at least 153,466,045 / 141,230,899, and the [specific C12 screen retaining one charged V4 regression comparison](C:/Users/grego/.codex/reviews/2026-10-01-CODEX-B-C12-CAPACITY-SCREEN/C12_CAPACITY_SCREEN.md) at least 146,692,838 / 134,391,800 | The approved integrated investigation is now reviewed and stopped: six conditional read-floor failures and ten essential-unknown cells; no full fit. A completed the one make_adder attribution run; B incorporated it, and C cleared the bounded negative/unknown disposition. Owner selects 4a plus R5 measurements: B proposes seventeen settings, numerical gates stay with the owner, A runs the selected profile on quiescent committed subjects one build at a time, and C reviews. No further capacity candidate or Rust is selected | The complete sixteen-counter/six-horizon account remains unclosed; computed components retain their values and missing operands remain UNKNOWN. These candidate-specific paper lower bounds are not native refusals or a rejection of C12 generally. No descriptor Rust, B12 credit, quota change or native capacity; both original real routes and EI53 remain required before W1-FND under the dated October 1 timing amendment; make_adder and other I3-E obligations remain |
| Production V4 root classification - EI76 and EI77 accepted | [EI76 acceptance](../audits/LOOM_EI76_V4_ROOT_PROVENANCE.md) and [EI77 further concurrence](../audits/LOOM_EI77_SOURCE_ARGUMENT_AUTHORITY_AND_INLINE_ACCOUNT.md#further-concurrence-and-diagnostic-continuation-2026-09-30) retain their exact subjects; production root-provenance code is unchanged | Corrected Delivery R1 is independently review-accepted; the separator verifier defect is closed. Preserve normal and long-TMP results, original archive and historical failed-verifier observation | No EI77 implementation or delivery hold remains. No identity redesign or phase advancement |
| EI84 S4 accepted; EI80 forward_call capacity hold closed | [Bounded acceptance](../audits/LOOM_EI84_SOURCE_BINDING_V4.md) binds inventory a0f11012f33684531e7b3b06e12a3249ace566659aab3d2abfde89622e704cdc. Genuine forward_call has 85 records per side, 24 endpoints, fifteen equal channels and zero gaps. Preserve 216 passes, one ignored and one upstream nonpass | [Native make_adder diagnosis](../audits/LOOM_MAKE_ADDER_PREPARE_DIAGNOSTIC_2026-10-01.md) identifies a canonical-byte refusal at D's V4-correspondence root mint: 134,109,764 already charged, 1,172,429 requested, cap 134,217,728. Carry the complete remaining cost into the capacity/B12 account; the original assertion remains a nonpass | No fresh whole-EI80 acceptance, unrestricted I3-D/capacity completion, UL bypass or I3-E. EI53, both large routes and the borrowed-record execution gap remain separate |
| B12 production independence - N1/C2/C3 locally checkpointed at bounded scopes | [C2 generated-form completeness](../audits/LOOM_C2_GENERATED_FORM_COMPLETENESS_2026-10-01.md) passes 118 targeted native tests. The separate source census closes the coordinated generated-Let/application deletion gap, checks nested layers and source closure classification, and enters exact-source evidence without changing behavior-fed identities. The genuine forward_call comparison still agrees on all fifteen channels. Predecessor N1 evidence and its admission brackets remain historical; C2 prices additional seal, root-map and classification work | [C3 source census and weighting](../audits/LOOM_C3_WEIGHTING_AND_SOURCE_CENSUS_2026-10-01.md) has184/184 initial targeted passes and bounded C/Claude B review clearance. Conformance follow-up adds94/95 owning regressions; the lone D tamper nonpass also reproduces on the F-PRE predecessor. Paper-control omissions remain explicit, and both real large routes still refuse. All V4 checks remain. W3 is unestablished and the IR1 saturated experiment proves no insufficiency or fit. C3 is locally checkpointed at4967f47. Next is Claude B's bounded C4 design, independently reviewed by Codex B, for the remaining source-independence/retirement obligations. Keep the C2 evidence-scope omissions and R5 resource profile explicit; raw transported FM-S-1 remains distinct from textual mixed-call and C8 conformance evidence | No global reservation-sufficiency proof, completed C2 conformance/capacity, B12 independence, current-ledger saving or cutover. Both real large routes, make_adder and EI53 remain open. A owns source/build integration |
| Bounded verification portfolio | The [accepted accounting correction](../audits/LOOM_EI58_C_V2_SOURCE_REVIEW_ACCEPTANCE.md) uses its documented task-specific targeted profile. Native results are supplied execution evidence; the reviewer independently checked the archive/source/deltas/command bindings and reran seven Python controls in normal/-O/-OO modes | Retain corrected-source receipts and P readiness; historical EI58 full matrices do not verify later postimages. No further review cycle is required by the closed findings | Omitted full suites remain omitted. Legacy manifest exit 1, HEAD-whitespace exit 2 and failed opt0 stack probe remain nonpasses. No new Kani/Verus, physical-performance or large-route completion claim |

**2026-10-06 pointer:** the role statement in the next paragraph is the September 29
arrangement. Since 2026-10-05 at about 18:20 Claude B is the repository writer; see
"Status as of 2026-10-06" at the top of this page.

The September 29 Codex/Claude split keeps Codex as the active repository writer.
Claude also consolidates the readiness decision packet and I3-E checklist as
external review documents: residual environment authority, complete incoming
callable flow, existing native replay versus V4 compatibility, and the B12
producer/validator/bootstrap mapping. The [September 30 decisions](LOOM_FOUNDATION_DECISIONS_2026-09-30.md)
now select the coupled capability, binding-ownership, bounded closed-flow and
Foundation directions under the owner's delegated authority. The precise Let
realization follows a bounded common-contract comparison; the new contracts and
producers are not implemented by the selection. Required genuine closed-multiple
and guarantee-invariance positives remain open; producer invariants are not
waivers. Preserve accepted I3-D coverage and per-subject empty/nonempty channels.
R9 selects v0.5 as the destination before C10, with explicit installation and
evidence migration still to perform. No automatic broad matrix is selected.

### TARGET/O0 draft decisions and preserved contracts — October 1

The owner-approved [integration](../compiler/drafts/target-o0-r1/README.md) selects
D-G2a(i): sign exactly the components actually consumed by relying audits. D-G2b
I-1 captures consumption during each audit through one recording handle; an
unrecorded read must fail, and no later reconstruction or session fallback is
permitted. The negative is specified, NOT RUN. O0 compares that exact verified
component set. Row 2b explicitly records N/A when no verified non-primitive
component exists, with a reason and reactivation at the first qualifying component;
N/A is never a pass or a silent zero selection.

M1 is a [separate optimizer successor draft](../compiler/CERTIFIED_OPTIMIZER_PHASE_CONTRACT_successor-r1-DRAFT.md);
the pinned optimizer and typestate predecessors remain unchanged. D-F12e remains
deferred, and the production cutoff stays closed. Under the retained R-a planning
route, all positive TARGET/O0 evidence waits for C10 as well as genuine UL and the
policy-record producer. Expanded UL-C recording of EA consumption remains an
unselected alternative requiring authoritative proof. G7 and other unselected
choices remain open; no contract installation or implementation is claimed.

P38 now uses the separate [C2 grammar addendum](../compiler/USAGE_LINEARITY_CM_I2_P_A_C2_GRAMMAR_ADDENDUM.md).
Its exact replacement reproduces the prior C2-amended document; the pinned R1
predecessor is restored without changing Rust or historical C2 evidence. The
future installation record/crosswalk must name this carrier. The later owner
[S-1 = R-A decision](../audits/LOOM_S1_P38_DOCUMENT_PLACEMENT_2026-10-01.md) is now
applied: the pinned I2B-D bytes are restored and both EI77 hunks retained verbatim
in an un-routed addendum. The fresh route check passes **41/41**, and `i2pa-r1`
context is `PASSED`. No route, verifier or lane pin changed. This verifies the
routed records, not full W0-B installation or compiler conformance.

The owner approved and A completed the exact 52-path local C2/documentation
checkpoint `14a9880`; no push, tag or freeze followed. The bounded
[F-PRE implementation](../audits/LOOM_F_PRE_UNARY_ITERATE_2026-10-01.md#bounded-implementation-evidence-october-1)
now passes 83 targeted tests: plain countdown and A0 recursion reach the existing
UsageLinearity stop. Codex C's final source/native/documentary checks found no
remaining patch blocker, and Claude B's design-conformance review conforms at the
bounded scope. Private countdown comparison remains NOT_REACHED at C's
B-reconstruction budget; nested-source and source-only preservation/kind-separation
limits stay explicit. After the conformance review and exact-path owner approval,
A completed the 19-path local F-PRE checkpoint `425187f`; no push, tag or freeze.
The [checkpoint receipt](C:/Users/grego/.codex/reviews/2026-10-01-F-PRE-CHECKPOINT-PREPARATION/COMMIT_RESULT.json)
binds its preserved source and index. C3 has now started from that checkpoint.

C3 R2's substantive corrections passed B's delta review. A adopted the explicit
seed lower-bound loop/end guard, M_reached lookup wording and post-reverse in-place
array conversion in the [integration receipt](C:/Users/grego/.codex/reviews/2026-10-01-F-PRE-IMPLEMENTATION/C3_R2_RECEIPT.md).
The subsequent [C3 scope](C:/Users/grego/.codex/reviews/2026-10-01-C3-IMPLEMENTATION/SCOPE.md)
selects Q1-a and Q2-Q6 under A's delegated authority: exact distinct transported
origins, path-weighted local origins, unchanged source/capture policy and keys,
and the checked retained upper allowance. Implementation and independent review
are in progress; no V4 check retires and no capacity fit is claimed. C2's
CF3/CF4/CF5 refinements remain separate follow-up controls.

G3-D and T-1 are now resolved owner decisions, recorded in the reviewed
[installation addendum](C:/Users/grego/.codex/reviews/2026-10-01-CLAUDE-A-INSTALLATION-CLOSURE-R1/ADDENDUM_G3D_T1.md).
W0-B uses the embedded A0-ADOPT record; the
[full-hash member disposition](C:/Users/grego/.codex/reviews/2026-10-01-CODEX-C-INSTALLATION-REVIEW/g3d-t1-addendum/CURRENT_PAYLOAD_DISPOSITION.json)
names fifteen members **unverifiable on this host**. Reported searches found no
matching bytes; this is not a proof of absence. The recovered supplied review
member is evidence only. MSVC Rust installation is author-reported, and the owner
is installing the C++ Build Tools; GNU remains Loom's native baseline.
R1C is **SCHEDULED FOR THE CUTOVER SNAPSHOT**, not a pass. A fresh
[GNU RJ-6 diagnostic](C:/Users/grego/.codex/reviews/2026-10-01-C3-IMPLEMENTATION/rj6-source-02/RESULT.json)
on C3 source `f96b3d4a` returned exactly 101 legacy diagnostics, no Foundation
diagnostics and the expected exit 1. It used the verified unchanged GNU xtask
artifact, not a new build, and is not R1C-equivalent evidence. RJ-5's required
symlink control remains skipped, hence unsatisfied; W0-B remains unaccepted.

### Advance specification: the next implementation increments

The owner selected this planning window on October 1. Prepare contracts one or
two increments ahead while the current diagnostics and repair plans proceed;
this is a dependency horizon, not a half-day completion promise. The bounded
[work order](C:/Users/grego/.codex/reviews/2026-10-01-NEXT-INCREMENT-PLAN/NEXT_INCREMENT_PLAN.md)
extends the existing Foundation/v0.5 preparation and does not add roadmap gates.

| Owner | Specify now | Implementation boundary |
|---|---|---|
| A | W0-A/W0-B installation and evidence-disposition work remains pending. The reviewed [TARGET/O0 drafts](../compiler/drafts/target-o0-r1/README.md) and separate M1 successor are now applied as drafts, including N1–N5 and audit-time policy recording | Contract/crosswalk installation remains pending. Actual TARGET/O0 consumers require W1-UL, applicable runtime evidence and, under R-a, the owner-authorized C10 EA producer switch; no positive evidence before C10 on that route |
| C | [UL-A1 readiness draft delivered](C:/Users/grego/.codex/reviews/2026-10-01-CODEX-C-UL-A-READINESS/IMPLEMENTATION_READINESS.md): private finite-capability/lineage preparation, exact producer joins and eleven proposed test families; all tests NOT RUN | Draft not adopted or implemented. OD8/S2/Q3/Q4/Let choices remain explicit dependencies; no callable permission or publication from provisional output, and no private subset waives the full enabled-path exit |
| B | N1 acquisition ledger and independent patch/evidence review; UL-A1 accounting/refusal supplement | N1 is implemented under unchanged quotas; UL-A1 supplement remains a proposal |
| Claude A / B | Delivered. Claude A: [S-2 entrance coverage](C:/Users/grego/.codex/reviews/2026-10-01-CLAUDE-A-S2-ENTRANCE-COVERAGE/HANDOFF.md), which corrects the earlier packet: zero-parameter factory roots reach the residual case in source context (CC-1b-F). Claude B: [A0 repair scope](C:/Users/grego/.codex/reviews/2026-10-01-CLAUDE-B-A0-REPAIR-SCOPE/HANDOFF.md), [A0 patch review](C:/Users/grego/.codex/reviews/2026-10-01-CLAUDE-B-A0-PATCH-REVIEW/HANDOFF.md) (no blocker) and the C2 completeness design | A's coordinated native controls and separate bounded implementation decisions. Next assignments are under *October 1 consolidation* |

The [bounded A0 guarded-match rewrite](../audits/LOOM_A0_GUARDED_MATCH_2026-10-01.md)
now passes 24 targeted tests: Eq ladders 1–9 reach actual typed/transport admission,
including the predecessor's 7–9-arm refusals. Nine arms shrink from 6,139 bound /
7,159 MonoCat nodes to 139 / 163; surface nodes increase, so this is no universal
resource-monotonicity claim. Fifteen interpreter/native cases pass through the
test-only backend route. The recursive production subject retains its separately
reproduced EI84 EffectAudit Iterate-authority refusal; the scalar subject reaches
the UsageLinearity stop. Guarded-wildcard successors and modules with uncertain
non-Atom/non-HIR heads remain outside A0. Claude B's final patch review independently
finds no blocker on the exact A0 subject; no guard-profile adoption or phase advancement.

The consolidation review reran the existing aggregate A0 backend control on the
hash-bound N1 run-04 executable: **1/1 test passed**, covering all fifteen
interpreter/native cases including SC-SKIP and EO-1, plus the two preserved
production cutoffs. This is separate fresh evidence, not an extra test inserted
into the immutable N1 90-test receipt. No rebuild or broad suite was needed.

N1 now implements acquisition/precharges, retained-result overlap and both late
P peaks. All 90 targeted native tests and 11 Python checks pass; 15 emitted
native oracle records reconcile independently, including the real pre-F refusal
and forward-call continuation. B's bounded source/evidence concurrence preserves the
documented helper-versus-integrated refusal coverage limits. Dense storage counts
all allocated nodes and may reject previously admitted sparse modules. The
suggested 15,000–20,000-node scale remains a workload-dependent R5 projection,
not a measured ceiling. The bounded C2 repair below supersedes O1 and these exact source-dependent costs; C3 origin weighting remains separate.
B's UL-A1 accounting/refusal supplement remains a proposal, with no implemented
permission.

[F-PRE](../audits/LOOM_F_PRE_UNARY_ITERATE_2026-10-01.md) has a bounded repair:
the original plain countdown and A0 recursive subject now pass production
EffectAudit and reach retained UsageLinearity. Hidden-environment authority remains
separate from source-visible signatures. Private countdown stops later in C's
B-reconstruction window, so its common-row comparison remains NOT_REACHED.
FP3/FP4 nested-source limits and broader recursion coverage remain explicit.
Bounded design conformance is recorded; the preview is not narrowed and A0
acceptance is not reopened.

C's producer-audit corrections are incorporated into the bounded C2 implementation:
zero-arity lambdas remain in the census, layer ordinals follow application order,
Iterate uses its actual helper parameter count, and raw Fix/Uncurry cannot evade
checking through the empty return. The original P-CL audit remains limited to
the canonical textual producer; it is not a raw-module completeness proof.
See the [C2 evidence and explicit limits](../audits/LOOM_C2_GENERATED_FORM_COMPLETENESS_2026-10-01.md).

The [C2 source-anchor erratum](C:/Users/grego/.codex/reviews/2026-10-01-CLAUDE-B-C2-ANCHOR-ERRATUM/ERRATUM.md)
corrects the implementation plan before producer edits: keep the generated-form
census in a separately reconstructed source-origin component, outside bound and
executable identities that feed V5 owners and behavior. Bind it into exact-source
evidence and its downstream source/behavior association. P's forward and independent
encodings and I3-A's independent exact-witness reconstruction must agree, with all
new work, storage overlap and refusal boundaries priced. Preserve C2 G0-G3 and the
N1 reservation obligations; revise C2-7/14 and add the identity-separation control.
This direction is now implemented and tested at the bounded scope recorded above.
The actual V5 identity guard checks the separation; full changed-census final-EA
invariance and predecessor A0-shape comparisons remain NOT RUN.

Verus remains optional and paused: review exact-body/type/dependency applicability
before a small stable-helper trial; do not restart parser adaptation or formalize
moving N1/B12/UL interfaces as a new critical-path requirement. No proof, test
removal, new installed authority or phase advancement is selected here. SRE stays
optional; LoomLab stays an external metaprogram with executable work deferred.

### October 1 consolidation: open decisions and agent assignments

Claude A supplied this consolidation and the assignment cards. Codex A reviewed
and corrected the documentation against the source-bound receipts; the review is
in [CONSOLIDATION-REVIEW](C:/Users/grego/.codex/reviews/2026-10-01-CODEX-A-CONSOLIDATION-REVIEW/REVIEW.md).
The consolidation selects no new semantics, quota, completion waiver or checkpoint.
Proposed defaults below remain proposals until their named owner decides them.

**Completed since the September 30 record (each at its own bounded scope).**
- **A0 guarded-match rewrite:** 24 targeted tests pass, and Claude B's review
  found no blocker. N1 dense census: 90 native tests pass, with B's concurrence.
  Both are included in the approved local checkpoint `6e6b22a`; it was not pushed.
- **Native diagnostics:**
  - Before N1, the diagnostic reached Typed at 253 leaves and refused at 254.
    Both pass after N1; that old bracket is not a current failure expectation.
  - Before A0, guarded-match bound nodes measured 763 / 1,531 / 3,067 / 6,139
    at 6–9 arms, refusing from 7. A0's selected 1–9-arm ladder now passes.
  - The predecessor accepted O1's coherent row omission. The bounded C2 repair
    now rejects it against the retained source census.
  - W-2 reproduced two path-distinct origins against catalogue K = 1. This does
    not establish an actual reservation shortfall by itself.
  - A local known/unknown join stays Open.
- **make_adder:** the refusal is identified (see the EI84 row) but not repaired.
  F-PRE is confirmed.
- **Large routes:** the A account and the TS1 and C12 screens are negative (see
  the large-route row).
- **Drafts ready for decisions or implementation (external, under
  `C:/Users/grego/.codex/reviews/2026-10-01-*`):**
  - CL-1 r3 and the unadopted r4;
  - C8 and C6 R1;
  - UL-A1 readiness, with B's accounting supplement;
  - the OD-8/S-2 packet and its entrance coverage;
  - the C2 completeness design, now implemented at the bounded scope above;
  - the N1 early-reservation equations.

**Items of the September 30 record that are now historical.** These notes do
not amend that record's decisions.
- Its B12-N1 paragraph predates the measured 253/254 bracket and the implemented
  dense census.
- Work-order items 2 and 4 have run: the make_adder diagnostic identified the
  refusal without repairing it, and the N1 threshold control ran before its
  repair was selected.
- R1/CORE-001 names the selected declared recursion, but F-PRE shows that unary
  tail recursion currently refuses at production EffectAudit.
- The large-route A-first procedure has run. A, TS1 and the specific C12 screen
  reject both routes; B rejects the chain, while its cycle fit remains UNKNOWN.

**Owner selections (October 1).** The approved 27-path A0/N1 local checkpoint is
`6e6b22a03f81a55b917ad31cb53cef6c8197024c`; it was not pushed. The
[checkpoint receipt](C:/Users/grego/.codex/reviews/2026-10-01-CODEX-A-CONSOLIDATION-REVIEW/COMMIT_RESULT.json)
records preservation and scope; checkpointing grants no new semantic authority.

LR-PATH previously selected **Option A**, one bounded representation/validation redesign
([owner relay](C:/Users/grego/.codex/reviews/2026-10-01-CLAUDE-A-LR-PATH-DECISION-RELAY/OWNER_DECISION.md),
from [B's reviewed brief](C:/Users/grego/.codex/reviews/2026-10-01-CODEX-B-LR-PATH/LR_PATH_DECISION_BRIEF.md)).

- That selection kept the 134,217,728-byte transaction limits and separate output
  limit, and required both original 16,384-definition routes before I3-E.
  The later 4a timing amendment below supersedes only that deadline.
- Order: B12 C2/C3/C4 source authority; C12 as a real replacement for V4-derived
  authority; then reassess the D/P validation feeds.
- Require an independently reviewed complete successor account before the
  capacity/C12/D/P Rust changes. This does not add a gate to the already
  authorized C2/C3 correctness work. Return an unclosed residual blocker to the owner.
- No limit changes, fresh per-definition/per-SCC meters, moved prerequisites or
  another codec series are selected. No fitting schedule is known.

The bounded LR-PATH pass has now [returned unclosed to the owner](C:/Users/grego/.codex/reviews/2026-10-01-CODEX-B-LR-PATH-RESIDUAL-BLOCKER/FINAL/OWNER_BRIEF.md).
The specified inline C12 construction fails the read-byte bound even without
regression events; the unchanged comparison/P-feed schedule also exceeds the cap
before positive-cost C12. These are conditional paper bounds, not a rejection of
every checked-reference or validation design.

The owner then [approved one bounded integrated investigation](C:/Users/grego/.codex/reviews/2026-10-01-CLAUDE-A-LR-PATH-INVESTIGATION-DECISION/OWNER_DECISION.md)
(relay SHA-256 `f2e101c75c26ab8bea84d247efc0d81be47b48ae0a07a7d5608be8224ad433e7`).
B prices named combinations of inline/sealed-reference C12, V1/normalized S,
production/separate-regression V4 comparisons and current/seal-bound D/P feeds.
The single ledger must include replacement checks, all sixteen counters, six
ownership horizons, raw entry, late refusal, cleanup and the frozen-root share.
Stop on a decisive failing bound or essential unknown; no codec series or
capacity Rust is authorized. A separate regression transaction or re-encoding
frozen records may be priced, but either still needs later owner approval before
adoption. The evidence does not require changing every lever.

A's [one make_adder attribution run](../audits/LOOM_MAKE_ADDER_PREPARE_DIAGNOSTIC_2026-10-01.md#owner-authorized-read-attribution--current-source-october-1)
is complete: the current prefix is 134,153,041 source-canonical read units, with
1,172,429 refused at the same D correspondence mint under the unchanged
134,217,728 limit. All accepted reads reconcile by stage and operation; the
regression and unexecuted suffix remain open. B incorporated that trace in the
[integrated ledger](C:/Users/grego/.codex/reviews/2026-10-01-CODEX-B-LR-PATH-INTEGRATED-LEDGER/LEDGER.md)
(`6b63ca462c3f3fccb46495af8bfa263d635597c93ac97b117aa8c12c8e3f0ea1`).
C's [independent review](C:/Users/grego/.codex/reviews/2026-10-01-CODEX-C-LR-PATH-INTEGRATED-REVIEW/REVIEW.md)
(`c7c754cd04355c42187dcb2c23f27368b27632f1512d5cbed588d83943581b0d`)
found no new blocker to the bounded negative/unknown disposition. **This
investigation is finished without a demonstrated fit:** six named unchanged-feed
cells fail conditional read floors, two reference cells stop on essential
checking/custody unknowns, and eight frozen-feed alternatives stop on their
unpriced replacement grammars/checks. All sixteen totals and six peaks remain
unclosed. This is not a general impossibility result or a new candidate search.

The protected make_adder root-feed minimum is 12,755,446 logical read units;
121,397,595 remain unclassified as frozen provenance. That unknown remainder is
not removable or unfrozen work. The conservative large-route protected slice is
58,490,573 / 58,491,162 under its retained first-feed widths; no paper bound
transfers to make_adder or the unexecuted suffix.

B's R5 extension is independently reviewed at paper-planning scope. Following
the reviewed stop, the owner [selected **4a plus R5 measurements**](LOOM_CAPACITY_TIMING_AND_R5_DECISION_2026-10-01.md)
in relay `7d61115e91b3b3a0de7585b99bbbd144e278394080da2f1101fd9b0703907c98`.
Both original 16,384-definition whole routes and EI53 are now required before
**W1-FND**, not before I3-E. They remain incomplete, with their exact recipes,
limits, checks, sixteen-counter account and lifecycle obligations preserved.
make_adder remains an open I3-E blocker; other applicable prerequisites remain.

R5 now advances toward execution: B proposes the seventeen execution/product
settings, the owner selects numerical gates, A runs the selected profile on
quiescent committed subjects in its one-build slot, and C reviews receipts.
Separate exploratory calibration from acceptance sampling; freeze the requisite
profile and gates before acceptance outcomes are selected. No new measurements
are claimed by the decision. Their purpose is a later evidence-based 3b decision.
No limit change, comparison relocation, frozen-record re-encoding or new candidate
series is selected. Raising a limit might remove a refusal without reducing its
amplification; moving the large routes later does not repair make_adder.

C9's authorized paper carrier design and [Claude B's review](C:/Users/grego/.codex/reviews/2026-10-01-CLAUDE-B-REVIEW-C9-CARRIER/HANDOFF.md)
are delivered. The R3 LR-PATH-end trigger fired on the reviewed stop and is now
resolved by the [new owner decision](LOOM_CAPACITY_TIMING_AND_R5_DECISION_2026-10-01.md#c9-wait-with-new-triggers):
**wait**. Revisit when C9 is the **last remaining I3-E prerequisite**, or earlier
when an independently useful callable-interface feature with a lawful ownership
path is admitted. Preserve the design, review, F1–F6 and any partial revision;
no new carrier work is assigned. C9 remains OPEN and crucible 8 remains required
before I3-E. No syntax, schema, profile admission, C8 change or waiver is selected.

F1-F6 remain the revision list at that revisit: keep annotation authority outside
behavior identities; establish a distinct checked result-supply relation; retain
the TS5-only justification while C5 excludes the proposed round-trip workload;
verify callable-valued entry and same-path acquisitions; price the complete
front-end/encoding/accounting additions; and retain exposed E at downstream uses
rather than recover stronger internal G. None of these is an executed positive.

**Decisions and open selections.** Defaults remain proposals except the explicit
owner selections above. Capacity timing is 4a, R5 execution preparation is active,
and C9 waits under its new triggers. R5 numerical gates and any future 3b limit
remain owner selections; there is no outstanding choice between 3b and 4a now.

| ID | Decision | Owner | Selected disposition / next action |
|---|---|---|---|
| LR-PATH / R5 | 4a plus measurement selected by the owner | B proposes; owner selects numerical gates; A executes; C reviews | [Dated timing amendment](LOOM_CAPACITY_TIMING_AND_R5_DECISION_2026-10-01.md): both original 16,384-definition routes and EI53 move to W1-FND. R5 proceeds from its reviewed plan toward selected execution. No 3b limit, comparison relocation, frozen-record change or candidate series is selected; make_adder stays an I3-E blocker |
| MA-CAP | make_adder's D V4-correspondence mint exceeds the source canonical-byte limit | Codex A, with Codex B | The owner-authorized current-source attribution is complete: 134,153,041 accepted, 1,172,429 refused, cap unchanged. B uses the stage/operation ledger; the regression stays a nonpass, the suffix is NOT RUN, and no repair or further native run is selected |
| OD-8 / S-2 / E1 | Static-callable ownership; the residual S-2 case; the source-context factory class | Codex A (the owner if a narrowing exceeds delegated authority) | Owned value plus UL-local static capability remains proposed. The factory reaches production EA, while Baseline T1/T2 stop at MissingDefinitionProtocol. Observe the distinct EntryV1 initializer route before deciding a factory exclusion; Baseline refusal does not settle E1 |
| OD-9 | Composite ownership of staged source calls (CL-1 Part B) | Codex A | Adopt CL-1 Part B as the basis of the UL contract before planning UL-A2 |
| NL-1 | A selected `let` use captured in a nested closure rejects the whole module at derivation | Codex A (the owner if C7's scope widens) | Treat captured uses as Open now (N-a). Add capture transport (N-b) only if the managed-callable family needs it |
| F-PRE | The scope of the environment-bearing Iterate authority repair | Codex A | A bounded repair after a design card. Do not narrow the preview |
| N1-SPARSE | Dense storage counts all allocated nodes and can refuse sparse modules earlier | Owner, with Codex A | Retain the bounded implementation with its admission qualification. The predecessor setup-only refusal at 74,898 is historical. C2 completes the selected 15,000/20,000-node raw subjects; 74,895 completes setup then refuses a root stack, and 74,896 refuses setup after the source prefix. Neither bracket is a universal full-completion or textual-module ceiling. Revisit with R5 measurements |
| C9 | A legitimate route to the required behavior-equivalent guarantee positive (crucible 8) | Owner, at a revisit trigger | OPEN and required before I3-E under the [cutover contract section 18](../compiler/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md#18-required-contract-crucibles) and September 30 C9. Paper design and review delivered. The owner resolved the R3 trigger by selecting wait again: revisit when C9 is the last remaining I3-E prerequisite, or an independently useful callable-interface feature with a lawful ownership path is admitted. Preserve the carrier and F1-F6; no new carrier work or automatic adoption follows. No test-only weakening, vacuity or implied waiver |
| Q7 / Q8 | Observability of environment-allocation failure; a language-wide application order (ADR-004) | Owner | Not needed for the current increments |

**Agent roles and first assignments (redefined October 1).**
- Codex A stays the only repository writer and native-build owner.
- [2026-10-06 pointer: this line and the Codex A row below ("sole writer") record the
  October 1 roles. Claude B has been the repository writer since 2026-10-05 at about 18:20;
  see "Status as of 2026-10-06" at the top. The one-writer and one-native-build rule is unchanged.]
- Each review uses an independent local reviewer; authors do not approve their
  own work.
- No review ZIPs and no web reviews (AGENTS.md).
- The cards are in `C:/Users/grego/.codex/reviews/2026-10-01-CONSOLIDATED-ASSIGNMENTS/`.

| Agent | Role | First assignments | Independent reviewer |
|---|---|---|---|
| Codex A | Integrator, sole writer, native builds, delegated decisions | Local checkpoint, bounded baseline batch and C2 implementation delivered. Preserve the unexecuted EntryV1 factory and C2-10 mutation distinctions; resolve callable decisions from applicable evidence. Next: reviewed C3 weighting and the per-owner use census; F-PRE remains a separate bounded repair | Codex C (B12 patches); Claude B (C2 conformance) |
| Codex B | Capacity and measurement lead | The integrated LR-PATH ledger and R5 extension are independently reviewed. Under the new 4a/R5 decision, propose the seventeen concrete measurement settings and the owner numerical-selection packet. No new candidate search, limit change, repository edit or native run by B | Codex C |
| Codex C | Callable/UL lead and independent reviewer | Integrated-ledger review complete. Author the I3-E paper plan with the amended prerequisites; review Claude B's UL plan and A's selected R5 measurement receipts. C9 carrier work remains held under its new owner triggers | Claude B for the paper plan; C independently reviews receipts |
| Claude B | B12 transport and front-end design | C3 weighting/census design delivered for B's independent review. A's [finite C2 fixture card](C:/Users/grego/.codex/reviews/2026-10-01-CLAUDE-B-C2-FIXTURE-CARD/CARD.md) is ready for owner relay: examine existing candidates for the refused S-LAM's missing mutation control and a zero-arity census subject. This does not gate A's implementation. Later C2 patch conformance review remains queued | Codex C |
| Claude A | Coordinator and downstream drafting | Propose source-bound status updates for A to integrate. TARGET/O0 R1 delivered and applied as drafts by A; continue the separate v0.5 installation artifacts from the [next-increment plan](C:/Users/grego/.codex/reviews/2026-10-01-NEXT-INCREMENT-PLAN/NEXT_INCREMENT_PLAN.md), for Codex A to review and apply | Codex B or C |

**Diagnostic disposition for CODEX_A.md.** The [test-only baseline batch](../audits/LOOM_CC1_C2_BASELINES_2026-10-01.md)
passes 20/20 exact serial selections on its corrected source. The factory runs
first and reaches production EA; Baseline T1/T2 stop earlier than the paper
predicted. The distinct EntryV1 factory route remains NOT RUN. The transported
known/Open join is verified at raw computed-callee scope, with textual admission
unestablished and C8 NOT RUN. Those predecessor C2 omission baselines preserve
the former gaps; the new C2 execution establishes their bounded rejection.
The stopped build and the initial 17/20 attempt remain separate historical evidence.

**A0 sequencing correction.**
SC-SKIP and EO-1 already ran and now also pass on the N1 executable. The earlier
A0 G3 expression was withdrawn in the repair scope, not left as a missing test;
it is unrelated to C2's G3 classifier. Optional NEST-F/NEST-S and EA-1/complete
EA/ES equality remain NOT RUN.

Before C2 implementation, raw-copy mutations for C2-1/4, 2, 3, 8, 9, 12 and 13,
and the path-only C2-15 control ran. C2-10's original S-LAM still refuses at
SourceIdentityError::UnsupportedSourceRoot; its forged-row mutation remains
NOT RUN and needs a separately selected valid subject. C2-14 requires a bound typed predecessor,
not the parse-only S4-suppressed comparison. C2-5/6/7/11 and R-1/R-4 need the new
census, layer rows and allocation sites and belong to implementation validation.
R-2/R-3 can retain predecessor measurements; C2 costs remain unexecuted.

**Position on the W1-FND path.**
- Production remains V4, with the UL cutoff.
- **Before I3-E:**
  - applicable finite-route capacity, including the open make_adder blocker;
  - remaining B12 C4, transported FM-S-1 and O1 completeness/support obligations,
    with C2/C3's reviewed evidence preserved at its actual scope;
  - remaining I3-D positives, including C9's required crucible 8;
  - the other applicable C10 prerequisites, its bound record and separate owner
    authorization of the atomic switch.
- **Downstream work:** private UL readiness may enable private TARGET work under
  the dated owner record above; formal W1-UL exit and registry dependencies stay
  unchanged. Production UL activation and TARGET Phase B still require D-F12e.
  NATIVE, INTEGRATION and FND retain their applicable prerequisites.
- **Before W1-FND:** the prospective Foundation capacity profile and its completed
  measurements, alongside all other applicable integration/capacity obligations.
  The [October 3 amendment](LOOM_LARGE_ROUTE_FOUNDATION_TIMING_AMENDMENT_2026-10-03.md)
  moves only the three named large-workload deadlines; it waives no correctness
  obligation needed by an admitted Foundation program.
- **After Foundation, M-LR-CAPACITY:** the original 16,384-definition chain,
  cycle/large-SCC and EI53 obligations remain separate OPEN ledger rows, with the
  amendment's owners, mandatory revisit triggers and disclosure. No current limit,
  failed result, capacity gate or independent check is changed.
- R5 measurements proceed in parallel under a concrete selected profile. No
  large-route redesign or new capacity claim is inferred. I3-E alone preserves
  the UsageLinearity/physical cutoff.

The registered join is `R1-CLOSE + W1-EA + applicable A0-CAPACITY` before the
separately authorized `W1-CM-V5` cutover. CM's own completion remains a real
boundary on that path. Interpret applicable capacity with the named 4a timing
amendment; it does not waive finite-case or other cutover obligations.
A missing compatibility check blocks claims that require
it, not every unrelated task.

EI49 establishes B's sorted-unique declaration premise once per invocation,
then uses fallible complete-byte search without changing owner/protocol meaning.
The source-read ceiling is no longer the observed large-route refusal: both
sources now stop at canonical output, with exact restoration. Keep the precise
source-bound endpoint; a later denial is not a completed lifecycle.

[EI54's dated lifecycle disposition](../audits/LOOM_EI54_PRIVATE_I3B_LIFECYCLE_DISPOSITION.md)
now separates private downstream progress from full-scale migration readiness.
The current private consumer is I3-C EA-4-C, accepted at its bounded private
scope in EI61. The next selected slice is controlled I3-D operational equivalence. The representation investigation
below remains valid, but completing it is no longer an unconditional prerequisite
to that finite private work. No prediction that the next EI checkpoint finishes
the representation change or achieves Foundation release follows.

The [canonical materialization assessment](../audits/LOOM_EI49_CANONICAL_MATERIALIZATION_ASSESSMENT.md)
rules out not only isolated sorting-copy deletion but also the assessed
collision-sharing/borrowed-sorting/streamed-shadow-validation combination as a
complete capacity repair: unchanged B writes leave a selected conditional floor
of 186,319,802. EI49's source-bound acceptance closes the lookup task, not this
capacity hold. [EI50](../audits/LOOM_EI50_I1_B_MATERIALIZATION_SUCCESSOR_PROPOSAL.md)
now specifies a single-emission I1/B candidate including B's two distinct copy
remedies and full nonmaterializing root checks. Even after generously removing
all ordinary typed clones, two fresh flat shadow/B constructions retain a
selected 137,855,492 output subtotal, exceeding 134,217,728 before D/P.
The later EI50 review also establishes that the cycle's repeated full SCC index
cannot satisfy the unchanged expanded-length limits and that old fresh minting
exceeds the source-read limit before D/P. [EI51](../audits/LOOM_EI51_NORMALIZED_INDEX_AND_VALIDATION_SUCCESSOR.md)
therefore supersedes the storage-only recommendation with a concrete versioned
D/P index and checked validation-lifecycle proposal. It binds complete SCC
authority, canonical table ordinals, C/D family consumers and I3-A entry checks;
graph/SCC meaning remains fixed. The EI51 reviews require direct-authority
mint/cross-relation/core revisions too. [EI52](../audits/LOOM_EI52_DIRECT_EVIDENCE_AND_SEALING_SCOPE.md)
goes one necessary step further: even granting direct evidence zero cost,
unchanged graph/SCC and predecessor mints contribute at least 72,415,655 chain /
68,321,280 cycle bytes in one D I1 session, over its 67,108,864 allowance.
The EI52 reviews now select the aggregate-sealing scope for concrete finalization;
no additional owner act is needed merely to repeat that selection.
[EI53](../audits/LOOM_EI53_PROJECTION_TABLE_CONTRACT.md) adds an executable finite
sharing/reference prototype and concrete consumer/accounting obligations. Finish
the complete positive screen before a Rust feasibility build. Preserve graph
identity bytes where possible, all limits and both required large subjects; no silent session split,
counter reset or source reduction. Root correspondence, expected producer
readiness and exact ownership horizons are now explicit checker obligations.
These reference lower bounds do not establish a complete successor or headroom.

The owner subsequently selected [EI73's compact behavioral encoding](../audits/LOOM_EI73_COMPACT_BEHAVIOR_ENCODING.md).
Its local-SCC preimages exclude global ordinals and unrelated usage/profile
authority; old/new D/P/I3 inputs require explicit version selection. The executed
reference and conditional flat-schedule rejection narrow the next work to actual
constructor-bound descriptors, consumer costs and pre-F reservations. The full
resource gate remains uncleared; this is not another owner-decision or EI71 gate.

R1 now accepts EI71's exact bounded recursive fixture, and R2 accepts the EI72/EI73
model results at their recorded scopes. [EI74's integrated candidate](../audits/LOOM_EI74_INTEGRATED_TYPED_VIEW_ACCOUNT.md)
fails both large recipes through disjoint retained hash operations. The hardened
gate passes 117 controls and the account passes 17 arithmetic/census controls in
normal/-O/-OO Python. Those tests establish neither a complete positive ledger
nor native capacity. The current P reservation planner also omits SCC-member
copies present in its later census; the revised proof must include them and the
source/V4 residents at every relevant phase maximum.

The first post-acceptance [V4 EA revalidation](../audits/LOOM_V4_EA_REVALIDATION_2026-09-12.md)
passed 75 focused library tests and all seven public-source integration tests
using source-verified retained default executables. No rebuild or full-suite
rerun was needed. That historical subject remains separate. EI20 now refreshes
all six external-firewall probes under default and all features, including valid
consumer controls. EI21's 75-test reuse was focused evidence. EI22 now supplies
the missing current full matrix and direct procedure, with test-only CatFix and
authority-inventory fixture maintenance. Supplied independent reviews accept the
exact EI22 exit-contract subject; the owner has now selected its exact procedure/
result and recorded completion. Reservation work is not an additional EA prerequisite.
No signature contract was changed by these checks.

The five-path Closure correction is now accepted by both supplied reviews and
integrated. Its exact scratch evidence retains 156 unique passes and one ignore,
including all six previously failing cases and the corrected body-domain fixture.
The integrated subject adds a separate canonical-byte regression: normal minting
already stores domain-prefixed bytes, contrary to the earlier proposal's premise.
That integrated Closure checkpoint passed 320 unique library tests plus seven public-source integration
tests, with one manual admission probe ignored; `cargo check --tests`, formatting
and scoped whitespace checks passed. Full submission matrices remain deferred,
not waived. Frozen contracts remained unchanged at that checkpoint. The
[reconciliation record](../audits/LOOM_DEFINITION_ENTRY_RECONCILIATION_2026-09-12.md#initializer-successor-owner-selection-and-concrete-delta)
records the owner's subsequent selection of distinct initializer code-entry
requirements. They do not establish callable permissions or prohibit permissions
established by the result's own contracts. The concrete successor and eventual
patch remain subject to separate review. The
[corrected encoding proposal](../audits/LOOM_INITIALIZER_ENTRY_ENCODING_PROPOSAL_2026-09-12.md)
specifies a validated borrowed view, later stable owner binding, the application/
outcome chain, shared counters, version boundaries and both reviews' controls.
The integrated Closure repair and initializer successor under implementation are distinct
from original-subject CM acceptance and final private-entry admission.

The subsequent [early initializer increment](../audits/LOOM_EARLY_INITIALIZER_ENTRY_2026-09-12.md)
implements a private borrowed `ValidatedInitializerEntry` and checks the Unit-to-
whole-result relationship in both sealing paths. Current-source checks pass 337
unique library tests (including sixteen new regressions) and seven public-source
integration tests, with one manual probe ignored; exact scope is in that audit. It
creates no callable mapping, execution permission, new identity or I1/B/D/P
initializer admission. The revised successor proposal now distinguishes fixed
entry derivation from occurrence-level rule checking, selects exact profiles by
role, and specifies source-closed bundle coverage. EI33 closes the ordinary
baseline reservation installation. [EI34](../audits/LOOM_EI34_INITIALIZER_PROFILE_RESOURCE_REBASE.md)
now routes the initializer additions through that component composition, with
explicitly bound acquisition and unconditional profile overhead. The supplied
EI34 reviews select that coupled profile/resource scope; EI35 implements it with
changed returned/peak leaves and witness/readiness costs and is now accepted.
EI36 separately addresses its two later A body-shape blockers; the first exact
continuation reaches private preparation / a later source-canonical-byte limit.
Do not restart the unchanged-collection baseline investigation.

The parallel [Verus charge pilot](../audits/LOOM_VERUS_CHARGE_PILOT_2026-09-12.md)
verified an exact extracted accounting kernel and rejected four faulty variants.
It remains optional external verification work, not a Foundation prerequisite or
proof of the integrated compiler/callers. Loom's toolchain and production cutoff
are unchanged.

The [append-proof/observer follow-through](../audits/LOOM_VERUS_APPEND_AND_OBSERVER_2026-09-12.md)
adds an exact extracted caller proof and three real observer regressions; the
then-current default edit selection passed 87 unique tests with one manual ignore.
No tests were removed or full matrices waived. The
[source-derived resource-bound account](../audits/LOOM_INITIALIZER_PRECONSTRUCTION_BOUND_2026-09-12.md)
preserves historical candidate counts, including both NoCommon arrays and shared-
DAG occurrences. Its then-open temporary-owner schedule predates EI31's compositional
validator and EI33's accepted installation; use EI34 for current successor work.
The two subsequent supplied reviews accept the bounded early-entry implementation
and three observer regressions on the exact delivered subject. The
[proof-target/tooling follow-through](../audits/LOOM_VERUS_PROOF_TARGETS_2026-09-12.md)
records their runner/receipt-binding corrections and the separate verification
track. The [EI16 increment](../audits/LOOM_EI16_LIFETIME_AND_OBSERVER_HARNESS.md)
now releases P's completed inputs before separate source revalidation. Both
Drop-based tests pass and both reject moving the drop back; independent
reconstruction and the observed accounting output remain unchanged. Its focused
default profile passes 94 unique tests with one manual ignore, not a full matrix.
No local/whole-invocation heap improvement is claimed without measurement.

The count probes expose invocation-only H/B/lookup omissions for a current
private initializer fixture and a separately owned adapter array omitted by P's
record census under symmetric value units. [EI17](../audits/LOOM_EI17_ADAPTER_CENSUS_AND_VERIFICATION.md)
repairs both record traversals using the existing units for those separately owned
values, without another aggregate charge or representation change. Four adapter
shapes have before/after regressions. Subsequent EI22–EI33 work supplies and
installs the baseline component composition. The remaining initializer delta
must follow actual ownership (including the census's separately retained adapter
values), not the old global multiplier. Keep exact counts distinct from upper
envelopes; do not infer initializer admission or restart an optimization campaign.

## Completed checkpoints and the current bounded increment

| Checkpoint | Owning evidence and scope | What remains separate |
|---|---|---|
| W0-D-R1 / W0-E | Located independent acceptance of the retained integer baseline and bounded interpreter/backend inventory; recovery pointers below | Active-policy/shared-primitive limitations; regression execution is not ordinary source-to-backend reachability |
| W1SIG-01 / Q1 / Q2 | [Semantic-signature audit](../audits/SEMANTIC_SIGNATURE_W1SIG.md): static-definition repair, nonblocking Q1 and September 12 admitted-scope completion accepted | Callable materialization, final effects and production migration |
| R1-CLOSE | [Owner acceptance](../audits/LOOM_R1_CLOSE_OWNER_ACCEPTANCE_2026-09-12.md): exact reviewed repair ledger and paired procedure/result accepted | The historical nonzero manifest result remains; no acceptance of every later checkout |
| CM completion, original subject | [Owner acceptance](../audits/LOOM_CM_COMPLETION_ACCEPTANCE_2026-09-12.md): independently accepted production-V4 completion, exact 726-file inventory and CM-specific legacy/relocation procedure/result | Newer source and W1-EA need their own applicability/review; legacy exit 1 and whole-checkpoint whitespace exit 2 remain nonzero with their reviewed dispositions |
| Core/index/sealer attribution | [Capacity account](../audits/LOOM_INDEX_CAPACITY_ATTRIBUTION_2026-09-12.md): complete builders, caller roles, encoding/append/final-clone denial controls and exact measured intervals; 154 focused passes for the sealer increment | Remaining traffic, physical measurements and applicable capacity acceptance |
| Current intrinsic/law and binding hardening | [Identity-hardening audit](../audits/LOOM_IDENTITY_HARDENING_2026-09-12.md): current bounded implementation; final execution details in audit | Focused development verification, not CM/EA/V5 acceptance or a new realization bridge |

The focused intrinsic/law increment passed 281 selected Rust tests and 21 binding-tooling
Python tests. Its wrong-law mutation was discriminated, and normal-library Q2
and source-binding controls completed in both selected configurations. Those
results bind the parent's exact retained artifacts and invocations; they are
not a full matrix or a declaration of gate completion. Earlier full and focused
runs remain attached to their original subjects in the owning audits. A later
documentary edit is not a fresh execution of those tests.

The later CM completion matrix and archive are now independently accepted for
their exact original source, with the owner's explicit CM-specific procedure/
result selection. This roadmap update does not require another full compiler
run. Retain the raw legacy manifest exit 1 and whole-checkpoint whitespace exit 2
with their reviewed dispositions; neither command passed. This CM act is
separate from R1's acceptance and waives no unrelated failure.
The archive SHA256 is
`041d7c257b8edbc16b38eda9bdb5fd07d82c05c35aed36ce4e40ff8a12446a17`;
its complete reviewed source inventory records HEAD
`45c48120f8128f2e8c82af5134616b0f1548538d`. The archive binds that inventory,
not a claim that HEAD alone describes later documentary or diagnostic changes.

The Q2 handoff's “W0-E not established by this task” was scoped, not evidence
that W0-E had never been accepted. Conversely, matching one historically tested
file does not establish that all dependencies or the current checkout were
revalidated. Historical receipts and acceptance acts remain unchanged.

## Next and later: the retained development path

### Runnable Foundation

Prioritize W1-FND through checked `OriginalRetained`; the
[release/disclosure plan](LOOM_PUBLIC_PREVIEW_RELEASE_AND_DISCLOSURE_PLAN.md#22-candidate-foundation-contract-and-coverage)
holds the candidate contract and coverage selection. Finish the actual
CM acceptance/EA/capacity convergence and separately authorized V5
cutover before UsageLinearity. Production remains V4 until the atomic
topology/EffectAudit migration; private I2-P/I3 preparation retains its own
stops. UsageLinearity, target binding, checked O0, representation/physical
obligations, native reconnection and ordinary source integration then form a
real supported path. Lower-level native fixtures do not bypass a missing
upstream audit. W1-OPT-DEMO remains optional: useful execution does not require
heuristic optimization first.

Conformance preparation starts before the UL implementation relies on the
candidate scope: pin compositional syntax and elaboration closure, enabled
production paths, exclusions, exact cases/expectations, justified departures and
thresholds. A smaller public subset does not narrow UL's existing exit contract.
Use an actually restricted capability for a usage-negative; captures and ordinary
products are not automatically linear. Checked failure can reach the host through
LoomStatus without adding unselected source recovery syntax. Compare canonical
LIR interpreter and JIT against independent source expectations, including
applicable failure order and identity-sensitive lifetime/discharge observations.

A bounded downstream obligation/consumer inventory and explicitly incomplete
internal packaging rehearsal may proceed early without manufacturing audit
artifacts or opening the production cutoff. Capacity exploration can inform
prospective bounds; public cold workloads do not replace internal migration
evidence. Keep Loom O0, native code-generation settings and the compiler build
profile distinct. Shipping the compiler binary does not promise standalone
Loom-program emission, which retains W6-AOT's separate contract. No seven-day
schedule or new research prerequisite is introduced.

#### Development plan through W1-FND

The owner selected W1-FND as the immediate development destination on September
12. The table below decomposes existing gates into deliverables, not new gates or
a claim that the entire route is authorized to execute today. Reuse accepted
predecessor work; bind any current applicability claim to the actual source. The
critical route is CM completion -> V4 EA -> reviewed private I3 slices -> atomic
V5 -> genuine UsageLinearity -> target -> checked O0 -> native -> integration ->
Foundation. Applicable finite internal capacity joins before V5; the named large
routes and EI53 now join Foundation under the October 1 owner amendment, alongside
release-scoped capacity. W0-RT0 and W0-E remain explicit side prerequisites.

Capacity has two distinct milestones: applicable predecessor reviews,
**private-entry coverage and narrow slice authorization** -> private I3 slices
-> **completed-route capacity and remaining cutover dispositions** -> I3-E.
The final route assessment cannot precede building that route, and entry-corpus
selection cannot discharge it. Initializer applicability depends on the actual
selected predecessor and required corpus; unrelated read-only I3 preparation
need not wait, while required initializer-dependent cases cannot be omitted.
The [shared EA/I3 map](../audits/LOOM_EI20_EA_I3_CONSUMPTION_MAP.md) and
[UL discriminators](../compiler/USAGE_LINEARITY_PREIMPLEMENTATION_DISCRIMINATORS.md)
are preparation, not implementation authorization or new gates.

| Work package / entry | Concrete implementation or decision | Finished result and review boundary |
|---|---|---|
| **Completed preparation: FND-SOURCE-01, extended EI17** | One external integration harness uses ordinary `Linker` and `CompilerPipeline` APIs on scalar/composition, direct-call and captured-callable source fixtures. Complete EA identity/evidence/census comparisons cover consuming entry points; LIR/backend/JIT requests retain the exact UL cutoff. Distinct unconstrained-signature and malformed-source negatives reject earlier. Same-process repeated use checks rejection and authority/context drop. No production edits or fixture authority constructor in this track. | Nine parent-verified tests pass. A reached cutoff is current-boundary evidence, never an executed Foundation example. The next phase still needs its actual prerequisite/contract disposition. |
| **CM accepted -> W1-EA** | Original CM and [EI22's exact W1-EA completion](../audits/LOOM_EI22_CALLER_AND_EA_DISPOSITION.md#owner-completion-recorded-with-ei33) are owner-selected/accepted. Assess delta applicability separately for newer relying source; repair only demonstrated gaps. | No pending owner act on EI22 itself. Preserve legacy exit 1, checkpoint whitespace exit 2 and predecessor records; neither acceptance nor matrix evidence transfers automatically to newer source. |
| **Migration eligibility preparation** | [EI40](../audits/LOOM_EI40_CHECKED_D_RESULT_HANDOFF.md) completes `make_adder` validation and returns the sealed `BlockedSource` under unchanged limits. Four EntryV1 sources prepare; `identity` and malformed retain their earlier-negative roles, while `concrete_identity` remains unresolved ingress coverage | Open admission remains unselected; broader migration applicability remains separate. Use [EI41](../audits/LOOM_EI41_PRIVATE_ENTRY_READINESS.md) for actual owning Eligible predecessors and the private I3-A contract boundary. Preserve EI37's historical interruption evidence; do not reclassify the Open case as an ordinary negative or infer completed-route capacity |
| **Applicable A0-CAPACITY, parallel** | Owner selected the named finite private-entry workload under unchanged sixteen-coordinate constructor limits. Preserve unresolved source cases and bind each relying slice's exact structural/control inventory. Before I3-E, assess applicable finite private V5-to-EffectAudited routes, including validation, failure and cleanup. The two original 16,384-definition routes and EI53 are required before W1-FND under the dated October 1 amendment. | Entry selection is not final capacity acceptance. Mandatory internal V4 report/witness validation remains candidate cost; only additional two-route/projection/comparison assessment is separate. Admission-bracket observations may improve under an authorized change; strict budget rules remain. No quota or guessed optimization authority. |
| **Private I3-A / I3-B** | Finite I3-A and the large helper lifecycles are accepted at their exact scopes. [EI54](../audits/LOOM_EI54_PRIVATE_I3B_LIFECYCLE_DISPOSITION.md) authorized private B on real committed predecessors while preserving large-source obligations for I3-E historically; the October 1 owner amendment now places the two original routes and EI53 before W1-FND. [EI55](../audits/LOOM_EI55_PRIVATE_EA_INPUT_ADAPTER.md) installs the shared structural planner and first owning input adapter; next connect fresh sealed EA preparation and EA-2 through EA-3E with concrete resource/canonical contracts. | Source-bound I3-B review remains required under the [atomic cutover contract](../compiler/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md#19-development-sequence-and-next-authorization), without inserting a new gate for every internal edit. No production consumer, copied rule kernel, retagging, second authoritative derivation or unqualified I3-A/B completion. Independent outcomes/mutations remain necessary even with a shared kernel. |
| **Private I3-C / I3-D -> I3-E / W1-CM-V5** | Add finalization/result bindings in I3-C; I3-D closes full bidirectional operational coverage and mutations, including usage/provenance-only versus behavior changes, disconnected stability, SCC closure, adjunct corruption and consuming failures. Final capacity evidence covers the completed private source-to-EA path, not constructors alone. Only after R1-CLOSE + W1-EA + applicable capacity and the slice decisions, switch publication and EA consumption together. | Reviewed comparison and separately authorized atomic cutover. No mixed V4/V5 state or selectable modes; keep V4 regression evidence. Operational equivalence does not establish usage permission; the UL cutoff remains until genuine UL exists. |
| **W1-UL, after V5** | Three increments: (1) exact pre-UL callable/capture/argument/result-borrow/invocation inputs, capability/lineage schemas and private obligation construction, with smallest real transfers; (2) correlated region/join/exit/borrow/finite-recurrence states and genuine call/capture transfers; (3) construction-specific intrinsic capability, protocol fulfillment, complete obligation traceability/validation and sealed publication. Check declared guarantees first, not maximally permissive inferred contracts. | No placeholder consumers/discharge paths in published obligations; capture-derived results cannot authorize their predecessor. General recursive-datatype solving remains deferred. Close the [full enabled-path exit](../compiler/USAGE_LINEARITY_AUDIT_CONTRACT.md#exit-gate), not a scalar subset. Any admission narrowing needs explicit disposition and an actual fail-closed boundary. |
| **W1-TARGET -> W1-O0** | With W1-UL and applicable W0-RT0 evidence, consume audited authority into the exact preselected target/runtime/semantic policy. Implement checked `OriginalRetained` at the canonical optimizer boundary, preserving source/target binding and audit reports without a fictional transformation proof. Reuse existing target/configuration support where its contract fits. | Wrong target/policy/subject rejects; no target substitution, optional-search requirement or unchecked optimizer entry. Follow the [optimizer phase contract](../compiler/CERTIFIED_OPTIMIZER_PHASE_CONTRACT.md). Rust build mode and native optimization settings remain separate from Loom's semantic O0 disposition. |
| **W1-NATIVE, with W0-E** | Reconnect the ordinary audited chain to existing representation classification, ownership plans, SSA lowering, validated LIR, storage legalization and JIT. Fill only actual missing interfaces; carry semantic obligations to their physical discharge and the host-result/artifact lifetime. | Completed canonical interpreter and native cases with exact expected values/statuses, ordered failure/result suppression and identity-sensitive cleanup. Existing lower-level regression drivers remain separate; exposing one is not the implementation. |
| **W1-INTEGRATION -> W1-FND** | Replace preparatory cutoff expectations only when their production transition is truly available. Run the owner-pinned compositional subset and minimum suite through every consuming phase, supported modes and exact distribution. Freeze justified exceptions, independent outcomes and cold/absolute thresholds before selecting favorable cases. | Both original 16,384-definition whole routes and EI53 remain required here under the October 1 4a amendment, with unchanged sizes, limits and failure history. Also require applicable integration/capacity evidence and completed canonical LIR-interpreter/JIT outcome/status/ownership/cleanup agreement. No stopped observations counted as completed cases. Exact release claim and final publication/disclosure decisions remain distinct. |

**Implementation ownership and rhythm.** Astra/xhigh `foundation_implementation`
completed the first bounded scratch patch and remains the implementation lead;
it may use a useful one-level leaf within each assigned envelope. The primary owns integration, verification scheduling,
gate dispositions and the next assignment. Keep one repository writer and one
heavy compiler build/test stream. On each report, take the next eligible patch;
do not keep a reviewer role running an obsolete task or let the lead silently
cross a contract review boundary. A blocked transition does not stop independent
conformance preparation, consumer tracing or a demonstrated current-source fix.

**Decisions just before reliance.** Original CM completion and private-entry
corpus/limits are selected; exact-subject EI22 V4 EA owner completion is recorded.
EI33's reservation installation is source-bound accepted;
[EI34's bounded definition-entry profile/resource successor](../audits/LOOM_EI34_INITIALIZER_PROFILE_RESOURCE_REBASE.md#subsequent-selection-ei35-implementation-underway)
is selected and [EI35](../audits/LOOM_EI35_INITIALIZER_ENTRY_SUCCESSOR.md) is accepted
at its reviewed private scope. [EI36](../audits/LOOM_EI36_PROJECTION_BODY_HANDOFF.md)
is accepted on its exact projection-body connection subject. Its final matrix
receipts remain separate from the newer [EI37 diagnostic](../audits/LOOM_EI37_MAKE_ADDER_BYTE_DIAGNOSTIC.md).
Consult each subject's exact command receipts rather than treating precursor
checks or a native blocker observation as whole-route admission or acceptance.
Establish delta applicability for
newer relying source separately; do not repeat EI22's completed review. Do not reopen
this entire plan or implement unselected signature changes. Prepare the Foundation syntax/composition,
admission and test selection on the [existing release-plan surface](LOOM_PUBLIC_PREVIEW_RELEASE_AND_DISCLOSURE_PLAN.md#22-candidate-foundation-contract-and-coverage)
before UL scope relies on it. Select platforms, execution mode, distribution
terms and exact public payload before release packaging. No seven-day date,
invented numeric threshold, automatic disclosure or implicit scope reduction.

**Verification without repeated full runs.** During a bounded edit, use the
relevant enumerated tests, formatting and compile checks; retain exact source,
binary, invocation and omissions. For FND-SOURCE-01 the primary uses default
`cargo check --tests` and separately enumerates/runs `--test
foundation_source_boundary`, locked/offline MSVC, two build jobs and serial tests.
The I2PA toolkit lane is not relabeled a Foundation lane: its mandatory edit
tests apply again if that code changes. The existing CM matrix remains reusable
only for its exact reviewed predecessor. Owning I3/final review matrices still
run once on each required frozen review subject; small diffs, documentation edits
and these focused tests neither trigger unrelated reruns nor waive mandatory ones.

The September 12 planning reviews refine these work orders; neither reviewed
the prepared CM archive or grants its completion acceptance. An authorized
verification mechanism may be reused where applicable, but each owning slice
still needs its exact execution/result and disposition. The CM relocation
receipt and existing whitespace classification are not universal waivers.

**Carry these discriminators through implementation.** I3 retains a valid
permission-changing/behavior-invariant pair with different exact source binding,
plus a provenance-only control. UL later tests a use whose verdict depends on
that permission; do not key usage results by behavior identity. Protocol false
means not guaranteed, not intrinsic prohibition. CM/EA acceptance neither proves
eventual UL acceptance nor makes a conservative Open topology sufficient evidence
of missing protocol authority.

UL call entry validates the complete argument vector atomically, including a
same-lineage consume/borrow conflict. That does not roll back prior argument or
capture evaluation. Pair equal-status failures before and after entry, tracking
the reached prefix, transferred obligations and responsible discharger. Consume
the existing admitted evaluation order; do not select a new order. At joins,
retain predecessor-correlated borrow-root/live-owner facts, not independent sets;
a swapped-root control must reject despite unchanged sets/counts. Use finite
recurrence slots, not complete execution-path or runtime-iteration expansion.

**Source-harness evolution.** Keep precise first-unavailable-boundary assertions:
V4 EA -> UL stop; after cutover V5-bound EA -> UL stop; partial UL publishes no
consumable usage authority; completed phases advance to the actual next stop;
native completion requires independent outcomes. Never accept either the old
error or success indiscriminately. Preserve earlier malformed/signature/usage
negatives. Cross-request byte/census equality is content agreement, not proof
that one owning artifact traversed every internal phase; internal consuming
checks own that separate obligation.

**Three concurrent preparation tasks, completed.** The implementation lead supplied
the private source-eligibility regression/inventory; a second Astra/xhigh finisher
supplied one nonredundant native result-publication regression; the primary completed
W0-RT0 evidence applicability and the selected semantic-obligation/physical-consumer
mapping, plus a managed-call-result failure-frame regression at that consumer.
Scratch writes are disjoint and root integrates; one build/test stream.
These are existing-boundary tests and prerequisite closure, not permission to
implement I3/UL or expose regression-only production paths. W0-RT0 starts from
the existing [runtime reconciliation](../audits/RUNTIME_ABI_W0RT0.md), not a claim
that its prior evidence is absent.

The installed test-only additions pass the parent-bound `fnp0912/checks/edit-r2`
run: 91 selected tests, including 11 new, plus formatting/default compile checks.
One manual capacity probe remains ignored; no full default/all-feature suite was
rerun. The exact source/binary receipt and first exploratory failure run are
retained in the consumer-readiness account below. Production and gate status are
unchanged; a successful current-rejection regression is not an admission repair.

The primary's [consumer-readiness account](../audits/LOOM_FOUNDATION_CONSUMER_READINESS_2026-09-12.md)
now recovers that baseline and names the four actual downstream validators and
missing semantic bindings. Existing physical checks are reusable; the production
UL authority/translation is not yet implemented. Historical runtime identity
bytes do not, by themselves, accept a later whole native pipeline.

The census's four `MissingDefinitionProtocol(def0)` cases are a pre-eligibility
source-authority gap, not resource denial or four semantic eligibility blockers.
The source producer intentionally omits a callable-definition protocol for these
GlobalInitializers; I1 currently requires one for every definition. Preserve the
exact returned source/helper authority and obtain the narrow producer/consumer
disposition; do not turn a successful diagnostic test into acceptance of this
restriction. The first exploratory run and its four test failures remain evidence.

Subsequent review and external `entry0912/probe-r1` expose two later convention
defects: I1 removes an already absent environment, and signature production
regroups whole product arguments. One control passes and six invariant tests
fail, including actual MonoCat inference/publication-to-I1 evidence. This is
pre-repair evidence; repository production Rust and frozen contracts remain
unchanged pending the separately presented reconciliation decision.

FND-SOURCE-01 evidence is retained under external `fnd0912/checks/edit-r2`:
formatting, default test compilation and all seven enumerated tests pass. The
first delivery's five-pass/one-failure run is preserved separately. Its unused
`id{x}=x` example was wrongly expected to have a concrete signature; the repaired
pair retains that exact earlier rejection and supplies a genuine `id{42}` call
constraint for the positive. No compiler defaulting rule was changed. The root
checked every test and installed four new test/fixture files, preserving existing
source and the real Git index. This is focused edit verification, not a fresh
full matrix, public Foundation result or gate acceptance.

**Release focus.** Defer applied optimization, W2 generality, Lean import, alternate
backends, AOT and research implementation. Use the existing compiler architecture
and contracts through a narrow, honestly supported Foundation path. Stop broad
planning unless a concrete implementation/review exposes a contradiction.

### Local mathematics, language and concrete libraries

Retain `W2-ID → W2-ALG → W2-GEN`, then the selected AVS/Vector,
source-library and W2-PREVIEW work. Begin with the selected Bool/F01–F05
evidence scope, not an assumed arbitrary-I64 realization bridge. Logical
identities bind exact declarations, operations, laws, domains and contexts
before relying selection or erasure. The new derived-map example supplies a
proposed structural construction, not an implementation shortcut around these
requirements. Broader source forms need their own supported grammar and
producer/consumer contracts.

W3 establishes the selected recursive identity/representation and concrete
List operations. Concrete folds need not wait for a universal constructor
engine. Capture construction, supplied arguments and invocation remain distinct;
an eventual ABI realizes those relationships rather than defining them.
Relation modes belong to their first selected relation/library consumer,
not automatically to Map/Set or W7-COLLECTIONS.

### Later profiles follow actual dependencies

W4 global MG/offline Lean and separately requested dynamic capabilities,
W5 runtime/String/Rational, W6 standalone AOT, and W7 selected constructor,
recursion, collection and Real extensions retain their own evidence and
activation conditions. Numeric wave order is not an extra serial dependency:
Rational need not await String APIs, and one recursion-scheme subprofile need
not block unrelated extensions. The versioned registry supplies exact edges;
this narrative neither adds one nor interprets a gate label as a passed check.

Physical persistence is selected when a real persistent consumer needs a stable
wire/storage contract. Local W2 identity still needs its semantic lifetime and
context even when storage remains deferred. Dynamic search, global corpus
publication and automatic theorem acquisition are not hidden prerequisites
for ordinary local compilation.

### Separately selected constructive research

The [Regina companion](../research/recovery/regina-second-pass-constructive-contracts.md)
states the exact proposals and their existing homes. The following entry
conditions make them selectable experiments, not preview gates.

| Candidate | First discriminating evidence |
|---|---|
| Syzygy certificate representation search | Same exact constraint encoding and identity-to-one checked independently; compare term/degree/storage/checking costs, including a valid but worse proposal |
| Exact deletion/link and boundary joins | Complete finite feasible reference, cardinality and reconstruction checks, objective offsets and tie contract; distinguish outer approximations |
| Set/lattice/linear compatibility | A concrete compatible witness plus a locally consistent but globally impossible case; retain the chosen framework's hypotheses |
| Move-relative minimax barriers | Exact finite move-graph reference; sampled upper bounds kept distinct from certified lower bounds; charge survey cost |
| Certified Koszul/Morse kernels | Selected algebra or based complex, independent certificates and malformed-candidate controls; no optimization-safety analogy |
| Finite prior-preserving exploration and action policies | Exact sampler stationarity and declared prior; separately compare action policies, mixing/usefulness, acquisition costs and matched whole-task controls |
| Authentic selected Lean import | One pinned producer/decoder/environment closure, two models on one carrier, one law and an independent interpretation checker; wrong receiver/operator, missing dependency and partial-group controls |
| Dependent, quotient and structural-context libraries | Exact admitted operations preserve the chosen index/equivalence/context relationship; malformed index, representative-sensitive observation and fact-breaking focus edit |
| Resource realization alternatives | One unchanged operation with unique/shared alias controls, actual cleanup and transitive lifetime; count allocation/retention/work only after semantic checks |

The September 12 Draft10 reassessment sharpens, rather than expands into gates,
these independently selectable experiments:

| Selected refinement | Next concrete result and discriminator |
|---|---|
| RC-503 certificate replacement | First subtract one explicit checked syzygy in a pinned polynomial fragment; retain original accepted evidence and reject changed constraints or worse measured cost. A full basis is optional later work, not entry machinery. |
| RC-504 contexts and traversal | Derive one tree's frames and ordered fold action; compare full re-folding, wrong frame order and one-occurrence/shared-node edits. A consuming callback-failure case tracks produced B and remaining A ownership. |
| RC-505 finite exact quotient | Independently check a complete finite deterministic state/action table and stable partition, with wrong transition/omitted action controls. No timeout-based program-equivalence claim. |
| RC-506 evidence alternatives | Same exact claim with different supports; unavailable premise, disallowed assumption and wrong-model controls. Compare availability and whole acquisition/check costs without mutating truth. |

#### Optional SRE and external LoomLab research plan

The [SRE and LoomLab report](../research/recovery/sre-loomlab-research-and-delivery-plan.md)
records the September 29 owner-selected documentation work and full draft
contracts. Ordinary representation classification and certified optimization
remain compiler capabilities; optional SRE reuses them under a bounded request.
LoomLab is an external research metaprogram written in Loom from its first
implementation. Its controller, candidate data, search and experiment state
cannot be supplied by a Python/Rust synthesizer behind a Loom wrapper.

The owner subsequently selected **defer LoomLab code; prioritize compiler
prerequisites**. The public source pipeline currently stops at
`UsageLinearityAuditUnavailable` before LIR/backend/JIT execution; the test-only
backend regression path is not ordinary LoomLab support. Begin the executable
research slice when its real source-to-execution and checking connection exist.
EI71's bounded review is now accepted separately; LoomLab deferral does not
authorize production cutover or waive the remaining compiler prerequisites.

**2026-10-09 pointer:** the owner's
[PD-6 decision](LOOM_PORTFOLIO_DIRECTION_DECISIONS_2026-10-09.md#pd-6-loom-written-lab-code-may-run-on-the-test-only-route-disclosed)
supersedes the deferral of LoomLab code above. Lab code written in Loom may run
now on the test-only execution route, with its limits stated plainly; a public
demo on that route needs a later owner decision. This does not authorize
production cutover or waive the remaining compiler prerequisites.

Specify the semantic boundary now; select physical interfaces when their first
consumer exists. The [shared semantic definitions](../research/recovery/consumer-relative-abstractions-and-plans.md)
own sufficiency, relational answers and update obligations. The report's
[SRE appendix](../research/recovery/sre-loomlab-research-and-delivery-plan.md#appendix-a-draft-optional-sre-request-contract)
owns bounded adaptive requests; its
[LoomLab appendix](../research/recovery/sre-loomlab-research-and-delivery-plan.md#appendix-b-draft-external-loomlab-contract)
owns experiments and strategy learning. These are proposed contracts, not
installed APIs, adopted compiler authority or executed discoveries.

| Research stage | First relying capability and deliverable |
|---|---|
| Documentation now | Expanded report, shared-definition refinements, two full draft contracts and this timing map; no compiler implementation dependency |
| Small SRE/library baseline | Retain RC-521's checked finite dispatch and independent consumers; support can initially use installed techniques |
| First LoomLab discovery | Actual supported Loom source execution, flat finite candidate data, bounded interpretation/search and the particular checking interaction used; compare enumeration, counterexample guidance and missing-information refinement |
| Summary extensions | Compare compression of complete finite behavior with field refinement; stronger positional observations may select tables, prefix-extreme records or a hierarchy |
| First maintained consumer | Specify edit inputs and an invariant; implement append maintenance before requiring general workload planning |
| Later consumers | Guarded specialization, witness recovery, compiled realization and capability-aware workload planning each need their own checked relation and cost account; learned Loom helpers need an actual corpus and held-out evaluation |

This is capability-based research timing, not a serial gate graph. RC-507/508
remain the first substantial summary-discovery direction after the small
baseline. The first Loom loop need not await dynamic compilation, general
reflection, W3 recursive storage, W4 MG/Lean, W6 AOT or arbitrary precision unless
its selected workload requires them. Interpreted discovery, adequacy, usefulness,
compiler-profile applicability and installation remain separate results. Earlier
advice to prototype LoomLab in another language before Loom can express it is
superseded by the owner's Loom-from-the-outset decision. Current compiler review
stops and Foundation requirements are unchanged.

#### Draft13 structural dispatch, boundaries and refinable Real

New small refinements accumulate in the [Draft14 candidate queue](../research/recovery/draft14-candidates.md),
not another ledger rollout. The current compiler path has no research dependency.

The [Draft13 companion](../research/recovery/structural-dispatch-boundaries-and-refinable-reals.md)
integrates RC-507–RC-525 and maps all Draft11 reassessments A01–A28 to retained
homes, experiments or deferred leads. The exact sources remain the
[full Draft13 ledger](../research/recovery/LOOM_RESEARCH_CONCEPT_RECOVERY_LEDGER_v0.1-draft.13.md),
[Draft11 additions](../research/recovery/LOOM_ROSALIND_JOANNA_ESF_RECOVERY_2026-09-12.md),
[Gosper additions](../research/recovery/LOOM_GOSPER_REAL_RECOVERY_2026-09-13.md)
and [algebraic/boundary additions](../research/recovery/LOOM_ALGEBRAIC_RECOGNITION_AND_BOUNDARY_RECOVERY_2026-09-13.md).
They remain informative research proposals, not current compiler support,
executed historical code, a new gate or a dependency of the active
Foundation route. Source-reported control groups and unavailable ZIPs are not
newly rerun evidence here.

The exact predecessor archive SHA-256
`a13d4d423a405f5bf4a8800307d82ee49633ec0e9e9a7765f5d669af54ab6f6b`
was subsequently accepted at its bounded informative scope. The refinements
below are a follow-through postimage, not part of that accepted archive; they do
not extend the acceptance to this revision or to any compiler status.

The sequence column below is an experiment order, not a serial gate graph. Each
experiment fixes a real consumer, keeps finding distinct from checking, and
accounts separately for discovery, certificate checking, conversion or
materialization, solving, reconstruction, retained memory and arithmetic bit
cost. Exact, witness, all-optima, counting and approximate requests keep their
different coverage rules.

| Sequence / record | Existing route and first useful experiment | Current status |
|---|---|---|
| 2 — RC-507 | Summary/library research: discover fields and combination or compress a complete finite behavior baseline; compare with sequential checked execution, including zero-net overflow, first-failure limits and full arithmetic/storage cost | Recovered construction and expanded discovery plan; not implemented |
| 2 — RC-508 | Grammar/finite-control research: check every admitted small expansion prefix, then answer a guarded block query; retain expansion cost and distinguish finite discovery from arbitrary-recursion speed | Recovered construction and expanded discovery plan; not implemented |
| 2 — RC-509 | Boundary service: endpoint-conditioned finite tour table with explicit compatibility, value and source-witness reconstruction | Recovered construction/experiment; not implemented |
| 2 — RC-510 | Checked-plan interface: compose one applicable affine error transformer, then verify the consumer's exact bound or approximation result relation | Recovered construction/interface; not adopted |
| 1 — RC-511 | Affine/integer obstruction service: exact rational cycle witness plus composite-modulus row certificate with RHS binding | Recovered construction/experiment; not implemented |
| 3 — RC-512 | Graph-kernel research: exact rational resolvent with row/column-mass checks and a general-sheaf negative control | Recovered construction/experiment; optional |
| 3 — RC-513 | Symmetry view/policy: return a four-cycle orbit or distribution and reject an intrinsic canonical vertex without tie structure | Recovered construction/negative experiment; optional |
| 3 — RC-514 | Symbolic library research: compare a factored rational polynomial score circuit with its checked feature lift, including expansion/storage cost | Recovered construction/hypothesis; lower priority |
| 3 — RC-515 | Checked-edit research: compose two individually valid field updates and reject the coupled-invariant violation | Recovered construction/experiment; optional |
| 3 — RC-516 | LoomLab measurement: preserve declared semantic-class mass across aliases and report a spelling-uniform prior as a changed prior | Recovered construction/experiment; optional |
| 4 — RC-517 | `TARGET-CORE-005`/W7-REAL: first exact closed-interval rational homographic enclosure/width check with pole and openness controls, then a standalone arbitrary-precision Collins-style producer with `sqrt(2)*sqrt(2)`, near ties, domain and interruption cases | Target elaboration and proposed interface; not current implementation |
| 4 — RC-518 | W7-REAL realization research: two consumers share one exact expression DAG; compare completed answers and separately test cold/warm allowance exhaustion | Proposed construction/experiment; not adopted |
| 4 — RC-519 | Boundary/solver research: a tiny exact-real branch-and-bound consumer checks each prune and the final requested optimum guarantee | Proposed high-value experiment; not implemented |
| 4 — RC-520 | Controller research: compare a fair policy and operand-refinement heuristics by sound requested guarantee and work, not identical traces | Proposed policy experiment; optional |
| 1 — RC-521 | Structural dispatch: fixed finite majority/affine catalogue, checked converter and real independent 2-SAT/row-solving consumers, including a projected-witness counting discriminator | Proposed high-value SRE/library experiment; first candidate |
| 1 — RC-522 | Residual solving: a supplied complete case tree with specialized leaves and exact general fallback; SAT/UNSAT/witness coverage checked separately | Proposed construction/experiment; follows RC-521 |
| 2 — RC-523 | Boundary service: exact rational Schur response carrying loads and constant, checked solve/positivity evidence and optional interior reconstruction | Proposed high-value boundary service; no compiler dependency |
| 3 — RC-524 | Quotient research: finite stochastic class model retaining class mass, observations/policy scope, finite-horizon marginal error and separately bounded class-observable reward error | Proposed construction/experiment; no exact-path or hidden-state-policy claim |
| 4 — RC-525 | Integrated boundary consumer: compare structural-only, numeric-only and mixed refinement under a request fixed as exact or epsilon-optimal beforehand; accept an exact unique winner only from a strict `>2 epsilon` surrogate margin or separated complete certified intervals, never from overlap | Proposed construction/experiment; after separate soundness |

Sequence 1 also includes a witness-producing sort/minimum client and modular row
obstruction. Sequence 2 adds guarded finite-control summaries and exact boundary
reconstruction, with arithmetic, trace and materialization negative controls.
Sequence 3 adds stochastic quotienting and one restricted rewrite planner using
partition, conflict-forest or exact general leaves; controller comparisons retain
coupled invariants and semantic-class mass. Sequence 4 first establishes an exact
closed-interval rational homographic enclosure kernel and records its
incompleteness for excluded endpoint poles, then a standalone BigInt/rational
Collins reference with coordinate transport, correlation, zero-domain and
near-tie cases, and only then places it inside one boundary or branch-and-bound
consumer.

`TARGET-CORE-005` and W7-REAL remain an explicit eventual language target, not
research-only prose. Its existing W5-RAT dependency is unchanged; a standalone
reference may use its own exact carrier without changing Loom's foundation.
Whole-real enclosures after CF coordinate transport, consumer guarantees rather
than identical policy traces, independent symbolic resolution of overlaps,
partial-operation domains and interruption are required design refinements.
Exact requests are never silently downgraded, and cache sharing supplies neither
real equality nor ownership permission.

Lower-priority attention feature lifts, symmetry-respecting views, graph-resolvent/
sheaf distinctions, Writer/effect encodings, archive/library connections and
proof-versus-publication leads remain visible in the companion. The alternate
Draft10 meanings remain qualified as D10-P:RC-503–506. None of this changes MG,
SSG, PSG or PCG roles, creates a universal IR/controller, or alters the current
implementation and acceptance rows above.

For Lean, the first authentic closure/two-model/one-law experiment needs a
justified interpretation and paired-context substitution argument, followed by
two ordinary consumers under their own realization contracts. A derivation
generator and checker agreeing on a wrong interpretation is not sufficient.
General dependent translation and a universal proof IR remain unnecessary.

The solver refinements retain separate modes: complete finite graph references,
observed paths as upper bounds, and sound complete cut exclusions as lower bounds.
Charge graph acquisition and include the fixed-graph constant-shift no-effect
control. Use filtered, not merely terminal, invariants for persistence questions.
Compare exact join-tree separators with marginal propagation; sound inconsistency
needs no all-instance completeness theorem. For sampling, distinguish invariance
from mixing, include state-dependent-kernel and direct-sampling controls, and
keep policy progress/resource obligations separate from contribution checking.
These are future experiments, not newly executed library results.

The [Draft9 companion](../research/recovery/lean-import-and-memory-contracts.md)
develops these latter entries without adding gates. First preserve an authentic
small mathematical closure and check its selected interpretation; then a
separately admitted executable bridge can connect two ordinary clients and a
resource-sensitive operation. No live Lean process or universal imported proof
language becomes a requirement of the current compiler. Archive/session/runtime
memory work can use the existing MG/SSG/PSG responsibilities without first
selecting universal RC or arena allocation.

RC-461/500 already matches the target's exact specialization keys and atomic
groups (`TARGET-GEN-003–004`, G-01–G-05); RC-501 matches validated shared lowering
with distinct JIT/AOT contracts (`TARGET-LIR-004–006`). Record that convergence
before considering new design. Current implementation support is not established
by the match. Recursion-family sketches, historical parser/codegen bodies and
broader quotient/dependent imports remain separately scoped leads; the W3/W4/W7
and W6-AOT boundaries above remain intact.

Existing summary/factorization, TSP, geometry and cooperation experiments remain
available under their own contracts; no universal solver or new research
execution service is selected here. Candidate generation may use heuristics
while acceptance remains checked against the requested subject. Evidence that
a method is unattractive under one cost model is not a refutation of its
mathematical correctness.

## Decision horizons, not blanket front-loading

The [transition account](../spec/suite/transition-map.md)
owns rationale and existing ADRs own alternatives. This table owns timing and
expected rework, not a new decision registry.

| Decision / owning record | First relying boundary | Last safe decision point | Rework if changed afterward |
|---|---|---|---|
| Compatibility relocation / [checker contract](../tooling/LOOM_COMPATIBILITY_RELOCATIONS.md) | R1-CLOSE's affected manifest obligation | Exact paired procedure/result selected and accepted in the September 12 owner act | New subjects require their own applicability; no blanket waiver or frozen-requirement rewrite |
| Two scans / [selected decision](../audits/LOOM_R1_SCAN_ACCOUNTING_DECISION.md) | Authorization of each standalone `>=` scan | Selected, implemented and accepted for the bounded subject | Reopen for a concrete finding; unchanged sizes do not imply unchanged accounting |
| Application order / [ADR 004](../adr/004-application-evaluation-order.md) | First new callee/argument/capture/staging form relying on broader order | Before that form's lowering/CM/EA contract selects a schedule | Evaluation, failure-prefix, capture and effect preservation |
| F05 erasure / [ADR 002](../adr/002-selected-f05-erasure-allocation.md) | First executable specialization/erasure relying on early claims | Before discarding justification material | Producer/validator allocation, identities, obligations and downstream APIs |
| Public outcomes / [ADR 003](../adr/003-public-outcome-information.md) | First new opaque recovery/retry interface | Before clients rely on its continuation guarantees | Permission transfer, joins and cleanup |
| W2 logical identity / T04–T06 | First declaration/reference consumer | Before publishing each identity class's context-bound API and stability horizon | Construction, substitution and consumers; semantic lifetime is not a storage choice |
| Persistence / T06, conditional M-STORE | First persistent or cross-session consumer | Before stable wire/storage/public persistence commitments | Encoding, decoder, backing lifetime and migration |
| Optional SRE / [draft request contract](../research/recovery/sre-loomlab-research-and-delivery-plan.md#appendix-a-draft-optional-sre-request-contract) | First bounded research request or compiler integration | Specify meaning, result claims and complete budgets now; bind transport and transformation profile before their first executable consumer | Request compatibility, independent checking, candidate realization and installation obligations |
| External LoomLab / [draft metaprogram contract](../research/recovery/sre-loomlab-research-and-delivery-plan.md#appendix-b-draft-external-loomlab-contract) | First Loom-written finite search; later strategy reuse | Specify Loom ownership and bootstrap boundary now; select concrete data and interaction profile at implementation readiness | Strategy/controller placement, reproducible experiments, support lifetimes and compiled-strategy staging |
| Capacity and public cases / A0-CAPACITY, W1-FND | Internal V5 migration or advertised workload respectively | Before relying on capacity evidence or choosing favorable examples | Measurements, thresholds, admitted workloads and release claims |

Unresolved order is not permission for arbitrary schedules. ADR 004 separates
required semantic order, deterministic reference scheduling among permitted
orders, and evidence authorizing optimization to deviate. Purity alone proves
none of the missing preservation conditions. Later consumers validate or reject
retained erasure obligations rather than silently select another model.

## Implementation and evidence discipline

Each package extends a real source/request path to its supported consumer.
Bind the artifact consumed to the guarantees established. Private validated
types and ownership help, but a matching Rust type alone does not prove exact
subject identity. Negative controls must reach the intended boundary, not pass
through an unrelated parser or budget rejection.

For accounting, observe reached work independently of charging; retain exact
coverage units, repeated invocation, partial exits, denied retries and checked
arithmetic. Do not add duplicate charges to make a test appear stricter or invent
rollback after consumed work. Preserve semantics at sufficient allowance.

Final evidence binds source, build location, executable hashes and invocations.
Wrong-root or stale-artifact attempts remain non-creditable. Focused development
procedures do not waive an owning final matrix or review. The standing
[toolkit policy](../../tools/codex/policy.json) and selected task authority govern
verification, not obsolete task-specific instructions copied into this roadmap.

The complete core-builder account separates construction, census, encoding,
mint, external validation, indexes and remainder. The sealer extension partitions
that earlier remainder without changing its historical meaning. In the matched
four-owner revalidation source-byte difference, core decreases 5,300, indexes add
39,240, external work decreases 2,120, sealers add 9,430 and the new remainder
adds 51,293: the same 92,543 total. Absolute shares and controlled differences answer
different questions. Vary canonical bytes, payload distribution, SCC shape,
adjacent comparisons and repeated validation independently; owner count alone
is not a capacity coordinate. Repeated scans may become an M-REUSE measurement,
but caching cannot replace required independent reconstruction merely because
inputs match.

## Documentation and retained evidence

The [roadmap index](README.md) supplies reading order. CORE11-R1 and the
[CORE11 plan](LOOM_CORE11_DOCUMENTATION_INTEGRATION_PLAN.md) retain their
historical scope; reviewers did not receive the second CORE10 ZIP, so its
correction is not inferred externally accepted. The selected Regina
documentary successor adds informative contracts and research routing while
preserving rule blocks, baseline identity and existing evidence dispositions.
Draft9 continues that informative work with exact new raw inputs, a Lean/MM
companion, chapter-level constructions and bounded cross-connections; its
documentation does not change the concurrent CM verification subject or status.
Draft10 preserves that prose and adds only selected dated reassessments and
four synthesis records at their existing homes. Its reported 14 reference groups
refer to an unsupplied controls ZIP and are not rerun or independent execution
evidence here. The two new reviews refine the proposed experiments; they do not
adopt the suite or change a compiler completion boundary.
This bounded exception to the earlier expansion pause does not reopen every
mechanism. New prose review remains pending.

Detailed historical hashes belong in their owning acceptance/audit records and
external receipts, not repeated execution narratives here. Local recovery
pointers for the earliest checkpoints remain:

| Record | Recovery pointer |
|---|---|
| W0-D-R1 | Review attachment `73b5b266-d10c-455d-b23f-2d07d6393543`; external `near-term-dev-coordination-2026-09-10` evidence account |
| W0-E | Review attachment `0249e3a5-77f7-428c-a6b2-ccef2957bf15`; same evidence account |
| Q2 and R1-CLOSE | [Semantic-signature audit](../audits/SEMANTIC_SIGNATURE_W1SIG.md) and [owner acceptance](../audits/LOOM_R1_CLOSE_OWNER_ACCEPTANCE_2026-09-12.md) |
| CM increments | [CM audit](../audits/CALLABLE_MATERIALIZATION_W1CM.md) and its exact source-bound completion procedure |
| Current hardening | [Identity-hardening audit](../audits/LOOM_IDENTITY_HARDENING_2026-09-12.md) and external `hard0912` receipts |

Keep private logs, scratch outputs and archives outside Git. Checkpoint or
publication actions require their actual owner authorization and verification;
this roadmap neither grants them nor overrides an explicit selected checkpoint
instruction. Stop for missing authority, an unbound evidence subject, a new
policy choice or an out-of-scope repair. Update this page when evidence changes
the eligible next action, without rewriting hash-bound snapshots or creating a
second roadmap.
