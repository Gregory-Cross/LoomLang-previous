# Loom decisions — 2026-11-01

## D1101-MS1 — D-03: which "nested guard conjunctions" D1 requires (under D29-MS1 and D1)

SOURCE — On 2026-11-01 Claude A routed Codex J's managed-sum contract disposition brief to Claude D (card 0172). Codex F assessed the brief
independently: CONCUR WITH NOTES, with no blocking finding. Claude D records the decisions below as the repository writer, who records semantic
decisions (the owner's decision of 2026-10-28; AGENTS.md). D29-MS1, D1, D31-MS1 and D31-H1 stand. These records clarify scope and sequencing and
adopt no new capability, waiver, admission or phase.

**The decision.** D1's P3 control "nested guard conjunctions are required" means, as written by D1's author:
- **Positive tests for guard conjunctions over several flat groups under nested control are mandatory.** A lane of one group is read only in the block that every relevant group's tag guards together.
  - One legal example: `Product(Sum(I64,I64), Sum(I64,I64))`, with groups at paths `[0]` and `[1]`.
  - Another: `Product(Product(Sum(I64,Unit), I64), Sum(Unit,I64))`, with paths `[0,0]` and `[1]`.
  - Each operand needs its own root, birth and tag proof, and the transaction needs both facts at once.
- **It does not mean a sum materialized inside another sum's variant.** That shape is outside the frozen checked-root domain.
  - SOURCE: P1's descriptor traversal refuses an inner Sum met inside a variant (`P1UnsupportedNestedMaterializedSum`; `module.rs:1890-2130` at `b78140f`), and complete ABI root validation recomputes the expected descriptors (`module.rs:2248-2336`).
- **The upstream negatives stay, named:** P1's unsupported-nested refusal, the wrong-nested-range rejection, and P7's hold on unrepresentable nested managed sums.
- **No genuine nested-payload positive is claimed** for P3 or for activation.

**The options considered** (J's D-03 options):
- **(1) This applicability record.** Adopted.
- **(2) Require true nested-layout positives now.** Not adopted. A materialized Sum-in-variant layout is a new capability. It needs its own layout, provenance, ABI and engine design, and owner-authorized admission.
- **(3) Drop every conjunction requirement.** Rejected. The legal flat examples above still need it.

**Why.** As written, the requirement is about guard conjunctions. INFERENCE: P1 already makes the complete checked group/ABI root domain contain no Sum inside a variant, by the width induction in J's `evidence/NESTED_IMPOSSIBILITY.json`. A positive test for a value that domain cannot contain would not test the contract. Under this reading the obligation that does apply, flat conjunctions under nested control, stays fully binding.

**Accepts and refuses.**
- **Accepts:**
  - flat multi-group conjunctions;
  - ordinary product nesting, including path prefixes;
  - callables as opaque leaves.
- **Refuses** (as P1 already does): materialized nested sums.
- **Not offered as positive evidence:** one-guard reads of another group's lane, which are the controls' negatives.

**Open.**
- Real-source guards on mixed managed histories at activation: tag predicates conjoined with origin and acquisition-order predicates around unrelated owners. This is mandatory future work, not credit from the all-trivial examples.
- The combined frame and shared predicate DAG for normalizing several groups at once.
- Admitting nested materialized sums, which is the owner's decision.

## D1101-MS2 — a private, test-only composition driver is allowed while the ordinary hooks stay closed

**The decision.** A private `cfg(test)` driver may compose the prospective transaction and the engine adapters before P7, as an observation only. All of the following hold:
- **Where it lives:** it is built only in a dedicated `cfg(test)` module.
- **Its inputs** are authentic, source-authenticated group/ABI/issuer inputs through the checked constructors.
  - An empty or private model input never stands in for a real mixed, loan, static or retained issuer.
- **What it returns:** trace and observation data only.
- **What it never does:**
  - no production caller;
  - no change to ordinary lowering, validation, publication, diagnostics or status order;
  - no global registry, production callback or gate toggle;
  - no alternate public validator;
  - no validated-module token, backend artifact, custody handle or callable escapes into ordinary code. Any private test executable is scoped to the observation and destroyed there.
- **Error rows** exercise real first guards, never a fabricated success flag.

**The options considered** (J's Q3 options):
- **(1) This clarification.** Adopted.
- **(2) Reword "no hook" to forbid every private test invocation.** Not needed. D1's P4/P3/P6 sentences describe the ordinary lowerer and validator gates, not a ban on isolated tests.
- **(3) Wait for P7 to compose.** Not adopted. It finds adapter and receipt incompatibilities late and weakens the evidence available before activation.
- **(4) Open the ordinary path, or export an executable token, for tests.** Refused. That is activation (D1101-MS3), or new scope.

**Why.** INFERENCE: an isolated observation entry is consistent with "admission stays off until P7" and with D31-MS1's closed-gate emptiness, and it surfaces composition errors earlier. It is not the P7 admission event.

**Accepts and refuses.**
- **Accepts:** the driver as described.
- **Refuses:**
  - any reachability from production;
  - any ordinary-output or diagnostic change;
  - any use of the driver as evidence for an issuer or cleanup case it did not exercise.

**Open.**
- The driver's exact dependency, source, account and test obligations, and its visibility scan, all reviewed independently.
- Native measurements need their own authorized card, under the shared-slot discipline.
- D31-MS1 Q1–Q4 are unchanged.

## D1101-MS3 — P7's activation event, and when each piece of evidence is due

**The decision.**
- **What activation is.** Activation is Claude D's first P7 integration commit on the main line that opens ordinary lowering and validation for the complete checked internal managed-group profile. That commit wires:
  - the custody-profile producer;
  - the group entry, call, result, Consumed and Produced validators;
  - the lifting of R-A, R-B, managed R-C, R-D and applicable R-F, only for the complete admitted profile.
- **What it requires first:**
  - every functional dependency: P2, P4, P5 and P6;
  - D31-MS1 Q1–Q4, with all issuers and every engine cut;
  - the intermediate commit bar, met at that commit.
- **What is not activation:** a test helper, a document, a logical receipt, metadata VERSION1, an empty marker or an engine model.
- **The same bar applies early.** Any ordinary production use or publication of a staged hook before that commit would itself be activation and must meet the same bar.
- **The writer card for activation names:**
  - the admitted profile;
  - the touched functions and the first admitted route;
  - the parent and postimage hashes and the index set;
  - the complete producer, consumer and caller footprint;
  - the dependency closure;
  - the intended positives and typed negatives;
  - both engines' cut witnesses;
  - the preservation dispositions, including D1101-H1 and D1101-MS1.

**When evidence is due.** Codex J's 306-row inventory (`EVIDENCE_APPLICABILITY.json`; SOURCE: 134 a, 160 b, 12 c) classifies every applicable check:
- **(a) At every intermediate commit, for its actual changed and claimed paths:**
  - exact identities, preimages and index;
  - green unique intended owning selections;
  - compile, format and warning preservation;
  - independent current source and account reviews with no open bug;
  - applicable first-status, cleanup and terminal checks;
  - closed-gate behavior;
  - honest PARTIAL status and non-claims.
- **(b) Before activation,** and again under (a) when the implementation commits:
  - all real source, cut, guard, constructor, loop and transaction machinery for the admitted domain;
  - inside-ABI custody identity;
  - every borrowed, static and authorized-retained issuer, and its integrations;
  - the complete receipt and every interpreter and native cut;
  - active-only ordered cleanup and the known-empty machinery;
  - the required owning cases (C1–C4, N1–N6);
  - the preservation and scope dispositions.
- **(c) Before an official demonstration, a real-workload memory-safety, capacity or protection claim, or a stage-complete declaration:** the complete, independently accepted qualification packet.

**Governing sources.** The (a)/(c) timing is the owner's two-tier record (`docs/roadmaps/LOOM_TWO_TIER_MILESTONE_BAR_DECISION_2026-10-12.md`, lines 9-14, 44, 66 and 70). D31-MS1 is the functional companion authority for (b). This applies Codex F's NB-01.

**Never (c).** A missing issuer, a missing owning case, a missing cleanup cut, a logical-only handoff or a false empty proof is never a qualification-only hold (SOURCE: the inventory's `missing_issuer_cleanup_or_actual_owning_case_can_be_c` is false).

**The options considered** (J's P7 timing options):
- **The complete functional profile, plus the exact current (a) bar, with qualification-only work explicitly open.** Adopted.
- **The full qualification packet before activation.** This is optional scheduling, not a new prerequisite. It would contradict the owner's two-tier choice.
- **A driver, a logical model or an owning-only subset as activation-ready.** Refused under D31-MS1 Q3 and Q4.

**Why.** This is the existing internal P7 scope under D1, made operational. INFERENCE: it is neither a waiver nor a phase advance. A PARTIAL P7 milestone names no qualified domain and grants no capacity or protection claim.

**Accepts and refuses.**
- **Accepts:** a PARTIAL activation commit meeting (a) and (b).
- **Refuses:**
  - activation on a subset or a model;
  - relabelling a functional gap as (c).

**Open.**
- The activation card's exact contents (above).
- Any entry, phase or publication gate keeps its own requirements.
- Host-visible, capture, private-owner or nested capability, or a reduced-profile activation, needs the owner.

## D1101-H1 — recorded, not decided: D31-H1 versus D31-MS1's preservation of sound hand-built LIR (the owner's choice)

**The conflict.** D31-MS1's preservation clause covers "every function the lowerer produces from accepted source, and every hand-built LIR that is sound under these rules". D31-H1 refuses a call whenever any `FunctionRef` that reaches it through block parameters has a complete ABI different from the selected one, and either side has sum groups.

Its Refuses paragraph excluded the correlated matching witness on the ground that it "is not source-produced". INFERENCE (Codex J; confirmed by Codex F): that ground is not sufficient under the broader clause. Claude D, who wrote both records, agrees. The exclusion took the narrower reading of the clause.

**The witness** (J's `witness/H1_CORRELATED_WITNESS.rs`, SHA-256 `ea6833d540f2a39034c8d4668d88c00c3bc1b6d0b7dc4c8a740844847f694a89`; Rust and engine execution NOT RUN):
- **The shape.** A twelve-block hand-built caller chooses `FunctionRef A` or `FunctionRef B` on an immutable Bool `c`, and joins them in one parameter `p`. The same `c` then selects `CallIndirect p ABI_A` or `CallIndirect p ABI_B`.
  - A is `(I64+Unit)->(I64+Unit)` and B is `(Unit+I64)->(Unit+I64)`.
  - Their flat lanes are equal, but their sum descriptors differ.
- **Why it is sound** (INFERENCE): every executed call uses its target's exact complete contract, with a valid tag and a guarded active payload, and no ownership is lost or duplicated.
- **Why H1 refuses it:** H1 sees {A, B} reaching both calls. H1 refuses some sound programs whose mismatching origin cannot reach the call on any feasible path.

**The interim rule** (in force now):
- D31-H1 stays as committed, and every unsafe negative stays. The uncorrelated, swapped and one-origin forwarded mismatches remain refused.
- Preservation of sound hand-built LIR is marked **unresolved**. No "P7 preservation complete" claim is possible until the owner chooses.
- Lowered programs from accepted source stay preserved either way. Any measured, newly refused lowered program stops and goes to Claude A.
- Unchecked base behavior is not restored, because that would reopen the forwarded mismatch.

**The two options for the owner, in plain words:**
- **Keep the current check, with a narrow, named exception.** The promise to preserve sound hand-built programs would exclude this one class: hand-built indirect calls where a branch guarantees the right target at each call, so that a wrong target joined into the same value can never reach that call. The exception would be recorded with its negative controls. This is the smaller change, and it closes the conflict now.
- **Keep the broad preservation promise, and require a reviewed correlation solution.** A reviewed proof that tracks which edge brought each target to each call, with its full cost account. The validator would then accept such programs. Note: matching only "the same Bool" would cover just one shape, not the whole sound class. This is larger work, and the conflict stays open until it is done.

**The options not offered:**
- **A runtime identity check:** it changes failure timing and the native callable contract, which is owner scope.
- **Join-time equality:** it also refuses joins that are never used.

**Open:** the owner's choice. Until it is made, the interim rule above governs.

**The evidence table** (OUTPUT_BINDINGS SHA-256):

| Item | SHA-256 |
| --- | --- |
| Claude A's card 0172 | `b87bf0562332de9fc07a6379221b72d7fe9bb2eda55d06cc9b0c3f9872d33cc0` |
| Codex J's contract disposition brief | `6a216af917217fa01b9635eb39c94bea43f56cd6dbd8849dff2afe054d285883` |
| Codex F's assessment (NB-01) | `5417b7230822cc3a49651f1fbab9e61c8dbbf5f26f72ebb8618eb5025091b464` |
| Codex A's P3 organization design | `4149bcd57476b14f70ad3827b3580e4a3027311993165f5108b1426b5a6094b3` |
| Claude D's decision record III (D31-MS1, D31-H1) | `659cce4eea55331c3f6148328c885e92fc37d28b1789f5bf9d4cc233d59f6ae4` |
| Claude D's D1 split | `7deeee19ada2aab2fd58f5dc908b5c05346368b5e38999f951e5752108740702` |

**Non-claims:**
- No implementation, test or measurement accompanies this record. Every control named is PROPOSED and NOT RUN.
- The web-round replies behind the brief are unreviewed ideation, not authority.
- None of these records changes the lowerer gate, an admission, a phase or a host-visible contract.
- Qualified domains: **NONE**.
