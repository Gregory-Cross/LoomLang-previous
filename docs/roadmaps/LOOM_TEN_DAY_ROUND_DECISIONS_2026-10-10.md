# Ten-day round: owner decisions — 2026-10-10

**SOURCE — verified owner selections, recorded by the repository writer under card 0092.** Early on 2026-10-10 (CDT) the owner answered nine questions from the 10-day planning round, choosing the recommended option each time:
- **TD-Q1:** Codex E, at max effort, implements the independent checker.
- **TD-Q2:** the repair summary is prepared as D3's target, and the scope guard is kept as a calibration check.
- **TD-Q3:** October 19 aims for both tracks.
- **TD-Q4:** if capacity runs short, one fair pilot is protected after the essential store work.
- **TD-Q5:** early no-commit compile checks happen only for named risks.
- **D5:** judging uses a checked gap over a run.
- **D10:** the transfer test uses six customers and two vans.
- **D4:** the first Lean contribution is the tiny triangle rule, actually used.
- **October 29:** “Cap it, else re-date”.

These are plan-level decisions. They change no code, compiler semantics, contract, pin, limit, acceptance threshold or phase. Every numerical value, convention and packet named below stays **HELD**, and every proposed control stays **NOT RUN**. Nothing is authorized to run, and nothing is publicly released.

## Authority and exact words

**SOURCE.** Every record is in session `05db4389-6c9f-4205-80ce-f7b1bc844d93`, original log `C:\Users\grego\.claude\projects\c--Users-grego-Loom-release-repair\05db4389-6c9f-4205-80ce-f7b1bc844d93.jsonl`. Two extractions in `C:\Users\grego\.codex\reviews\_relay\inputs\` carry them, and each row equals its original physical line byte for byte:
- `owner-record-2026-10-10-ten-day-td-decisions.jsonl`, SHA-256 `46e9b3c331ae50e9c214ba1ef1b4172d44189cf5a2c4c6fbb93a14b46a230f9a`;
- `owner-record-2026-10-10-d4-d5-d10-oct29.jsonl`, SHA-256 `2d0b35ca11e25feaa6a7dd9da3c67620d8d28823314856e526260c536d515526`.

Times are UTC, with CDT (UTC−5) in brackets. Only the owner's answer lines bind; the question lines are context.

| Extraction row | Original line | Role / association | Raw-line SHA-256, excluding only the line terminator |
| --- | --- | --- | --- |
| TD record, row 1 | 59730 | TD-Q1 to TD-Q4 question group; assistant UUID `1f803e69-be00-493c-9432-dc419d7efaf5`; tool `toolu_011GjAetps6hsNpJF7Ru4s5E`; `2026-10-10T05:16:44.418Z` | `6def4b48ff61874b77a34b85512c5e054bb3331e7b00711ddeb2ce64ba71d00d` |
| TD record, row 2 | 59731 | **Owner answer**; UUID `50ddc626-18c7-4390-bd93-0f2c53ebc8be`; parent/source assistant and tool-result ID match line 59730; `2026-10-10T05:25:33.024Z` (00:25 CDT) | `1c3088dbbf3ae62dc107d83950fe79056a8a86fdefffc82a987d71dfb26780d0` |
| TD record, row 3 | 59733 | TD-Q5 question; assistant UUID `7a92ddf6-a4a1-4498-9bda-8edc60f09d85`; tool `toolu_01Y556XnpJWs9UFNKo9Fpv14`; `2026-10-10T05:25:40.288Z` | `6a6529640852799fe6b0312924f94ea67ec97b7c169dee1945bf530f483afc89` |
| TD record, row 4 | 59734 | **Owner answer**; UUID `42e4bbdf-f446-44d7-8d84-150570b3658d`; parent/source assistant and tool-result ID match line 59733; `2026-10-10T05:29:50.838Z` (00:29 CDT) | `b1ee526a19e4d2f22032149e32ea82f9d3821e49184d923b619921162b061f27` |
| D4/D5/D10 record, row 1 | 60110 | D5, D10, D4 and October 29 question group; assistant UUID `9ba57275-71a5-4a5e-bee1-392baa8bf1b9`; tool `toolu_01AXiRQRgoRy6ZJf58zcT5UP`; `2026-10-10T06:19:24.205Z` | `5ae46fb41b763720f3e84aebd8c03df93b9b1ad8d36025deb03541b887415763` |
| D4/D5/D10 record, row 2 | 60111 | **Owner answer**; UUID `00059292-46ec-4b34-87bd-d46372545ee4`; parent/source assistant and tool-result ID match line 60110; `2026-10-10T06:37:21.441Z` (01:37 CDT) | `3071fd02bbb3acfebd288b000b970333d155f9bd6f5b2f1902660dbc2d2c3fb5` |

**SOURCE — the answers.** No annotations or notes were attached to any answer.

| Decision | Line | Exact question | Exact answer | Selected description |
| --- | --- | --- | --- | --- |
| TD-Q1 | 59731 | “TD-Q1: The independent checker must be built separately from the reference tool it checks. Codex A wrote the reference tool and already has a queue. Who should build the checker?” | “Codex E, at max (Recommended)” | “A separate author for this one bounded package. E is mostly idle and wrote neither the producer nor the spec. No setup needed; effort goes medium → max. Codex C/B still review; Claude B stays the only writer.” |
| TD-Q2 | 59731 | “TD-Q2: D3 says Loom must work out one missing piece itself. Which should we prepare? The scope guard decides which partial solution a proven fact applies to, but that rule is already described in what we give Loom, so it may only re-derive known material. The repair summary works out what Loom must remember about a small tour repair so a different partial solution can safely reuse it. That is closer to your idea of sharing work between candidates.” | “Repair summary (Recommended)” | “Prepare the repair-summary task as the real target; keep the scope guard as a calibration check. No discovery promised by Oct 19.” |
| TD-Q3 | 59731 | “TD-Q3: What should October 19 aim to deliver?” | “Both tracks (Recommended)” | “A working store test that actually runs, plus one small, fair, independently checked reference experiment. Each reported separately; anything blocked is disclosed.” |
| TD-Q4 | 59731 | “TD-Q4: If we run short of capacity, what should we protect after the essential store work?” | “One fair pilot (Recommended)” | “Cut extra comparisons, bigger test sets, broad generators and new receiver plumbing first, so one fair experiment still answers whether certificates are worth their cost.” |
| TD-Q5 | 59734 | “TD-Q5: When a patch has a specific, named risk of not compiling, should Claude B run a quick no-commit compile check before the final review round? It costs some writer time, but avoids spending a whole review cycle on code that won't build. Authors still never build, and the official checks still decide the commit.” | “Only for named risks (Recommended)” | “Allow an early no-commit compile check when there's a concrete reason to expect trouble; record its cost and every failure.” |
| D5 | 60111 | “D5: How should we judge whether the lab actually helped? A run can reach good, checked answers sooner yet end with the same final answer.” | “Checked gap over a run (Recommended)” | “Track how small the proven gap stays throughout one fixed, useful run length, with tour-quality and correctness guards. Compare against a sensible fixed strategy and plain search on the same budget. Exact run length and 'how much counts' are fixed from development data before any unseen test.” |
| D10 | 60111 | “D10: For the 'does it transfer beyond TSP' test, which small delivery problem? It has to be fixed before the shared interface freezes in mid-November, so we don't freeze TSP-only assumptions.” | “6 customers, 2 vans (Recommended)” | “One depot, two labelled vehicles, six customers; fixed integer travel times and costs, demands and capacities, service times, waiting allowed, time windows, a return deadline; minimize total travel cost.” |
| D4 | 60111 | “D4: What should the first real Lean contribution be? Today's Lean import brings in nothing the TSP checker can use.” | “Tiny triangle rule, used (Recommended)” | “Import one small genuine Lean result (a true/false triangle rule for one cut) and make a real checker step depend on it, with a refusal if it's missing or changed. Paid for by dropping optional research breadth.” |
| October 29 | 60111 | “October 29 checkpoint: what rule should decide further compiler spending? The receiver check says Loom's host hand-off (H1) is still missing, so a store pass alone won't get us the portfolio mechanism in November.” | “Cap it, else re-date (Recommended)” | “Fund only one named next result: at most two exact, priced changes plus one combined test, reviewed again Nov 5. If the host hand-off design is still unresolved, set honest new dates instead of open-ended platform work.” |

The unselected options were:

| Question | Unselected options |
| --- | --- |
| TD-Q1 | “Add a new Codex G”, “Codex A, after reference” |
| TD-Q2 | “Scope guard”, “Leave it open” |
| TD-Q3 | “Store as the floor”, “Readiness only” |
| TD-Q4 | “Loom receiving first”, “Cut the comparison” |
| TD-Q5 | “After failures only” |
| D5 | “Time to a target”, “Final quality only” |
| D10 | “A different small model”, “Defer the transfer test” |
| D4 | “Proof and import only”, “Broader importer work” |
| October 29 | “Also allow a smaller route”, “Decide on Oct 29” |

## The subjects

**SOURCE.** The questions come from two of Codex D's planning packets in `C:\Users\grego\.codex\reviews\`:

| Packet | HANDOFF SHA-256 | OUTPUT SHA-256 | Sheet and SHA-256 |
| --- | --- | --- | --- |
| D125, `2026-10-10-CODEX-D-TEN-DAY-CONSOLIDATION` | `57e73107e1487a0b076e1f9b585e4d50b5c424524a742397dab1d10fe81a8331` | `72c7934b48531a7b64ffc005b1eaf38750dad7c7336e8e3ce9035356d4e80d70` | `OWNER_DECISIONS.md` (TD-Q1 to TD-Q5), `e221834f13c414cfd007f3d35df21ddfd51a0ecbcf8c9f0cff2371483869b3dc` |
| D128, `2026-10-10-CODEX-D-TEN-DAY-CONSOLIDATION-R1` | `77eff457163a6a1e9ea4eca27fbf64a41b1238ff7934d2fa8a8d78e0c6a7fbc4` | `048caa2cca8ea9cb5d29889169e18029e4b6321e87a09c68f2020d2632e58221` | `OWNER_DECISIONS_R1.md` (D5, D10, D4 and October 29), `1e9a7b52fd981418f39bfd2d9d3177cbd23d138cb82cb9008fa0e787e89620c4` |

D125's status is “UNREVIEWED PROPOSED PLAN -- PAPER ONLY”, and D128's is “PROPOSED / UNREVIEWED: R1 planning synthesis delivered”. This record adopts neither plan nor any other part of either packet.

**INFERENCE — the match.** Each owner question restated one sheet question in plainer words. Where the wording differs, this record quotes the question as asked and cites the sheet for the fuller recommendation. The changes below are stated from the owner's selected words.

## TD-Q1. Codex E implements the independent checker

**SOURCE — the sheet's fuller recommendation, verbatim from `OWNER_DECISIONS.md`:**

> **A. A temporary checker author (Recommended):** name one qualified person, Q, for one bounded package on disjoint paths, only when independent C/B review service is available. This avoids loading the checker onto the reference author's queue and helps implementation independence. Stop new admission when two reviewed-ready patches await the writer.

**SOURCE — what changes.**
- Codex E builds the independent checker as a separate author for this one bounded package, at max effort.
- E wrote neither the reference producer nor the specification.
- Codex C and B still review, and Claude B stays the only repository writer.
- This record changes no session setting.

**SOURCE — what stays HELD.** The sheet does not decide “qualification, tool identities/budgets, review acceptance, another repository writer or a broader development lane”.

## TD-Q2. The repair summary is prepared as D3's target

**SOURCE — the sheet's fuller recommendation, verbatim from `OWNER_DECISIONS.md`:**

> **A. Prepare the repair-summary target (Recommended):** keep the scope guard as calibration and independently prepare one bounded, receiver-specific summary and consuming-rule task. Fix its supplied vocabulary, source evaluator, checking scope and exposure ledger before any attempt. This better tests reuse of one computation by another; no discovery by October 19 is promised.

**SOURCE — what changes.**
- The repair-summary task is prepared as the real target for [D3](LOOM_PLAN12_WEEK1_DECISIONS_2026-10-09.md#d3-loom-must-derive-one-named-missing-link). It works out what Loom must remember about a small tour repair, so that a different partial solution can safely reuse it.
- The scope guard is kept as a calibration check.
- No discovery is promised by October 19.

**SOURCE — what stays HELD.** The sheet does not decide “the successful representation, source-to-boundary correctness, recipe implementation, success bar or discovery result”. The supplied vocabulary, source evaluator, checking scope and exposure ledger are fixed before any attempt.

## TD-Q3. October 19 aims for both tracks

**SOURCE — the sheet's fuller recommendation, verbatim from `OWNER_DECISIONS.md`:**

> **A. Aim for both tracks (Recommended):** target a conforming no-loop store result and one small matched, independently checked reference pilot within the priced ceiling; report each separately and disclose any blocked result.

**SOURCE — what changes.** October 19 aims to deliver two things:
- a working store test that actually runs;
- one small, fair, independently checked reference experiment.

Each is reported separately, and anything blocked is disclosed.

**SOURCE — what stays HELD.** The sheet does not decide “extra writer windows, affordability, a performance threshold, successful Loom receiving use, full five-size probe or public demo”.

## TD-Q4. If capacity runs short, one fair pilot is protected

**SOURCE — the sheet's fuller recommendation, verbatim from `OWNER_DECISIONS.md`:**

> **A. Protect one fair reference pilot (Recommended):** cut extra arms, larger exhaustive tiers, broad generator implementations and substantial new Loom receiver work before losing the pilot. If even the minimum cannot fit, retain store work and report economics blocked.

**SOURCE — what changes.** If capacity runs short, the essential store work comes first, and then one fair pilot is protected. Extra comparisons, bigger test sets, broad generators and new receiver plumbing are cut first, so that one fair experiment can still answer whether certificates are worth their cost.

**SOURCE — what stays HELD.** The sheet does not decide “weakening D12, checker or independent review; automatic use of reserves for features; adoption of an unreviewed adapter or new tool”.

## TD-Q5. Early compile checks, only for named risks

**SOURCE — the sheet's fuller recommendation, verbatim from `OWNER_DECISIONS.md`:**

> **A. Early check only for a named risk (Recommended):** allow the writer's separately scoped, no-commit diagnostic before the final review cycle when a concrete risk signal justifies it. Reserve its real cost and preserve all failures.

**SOURCE — what changes.**
- When a patch has a specific, named risk of not compiling, the repository writer may run a quick no-commit compile check before the final review round.
- Its cost and every failure are recorded.
- Authors still never build, and the official checks still decide the commit.

**SOURCE — what stays HELD.** The sheet does not decide “every-patch diagnostics, author build permission, changed-source acceptance, commit or phase authority”. In its words, “Fresh independent review and the official gate remain required.”

## D5. Judging uses a checked gap over a run

**SOURCE — the sheet's fuller recommendation, verbatim from `OWNER_DECISIONS_R1.md`:**

> **A. Guarded gap over a fixed useful run (Recommended).** Choose and record one service horizon and a material improvement criterion from the priced development packet before challenge exposure. This rewards earlier checked progress and preserves the intended learning-versus-static-versus-generic comparison.

**SOURCE — what changes.**
- The main test tracks how small the proven gap stays throughout one fixed, useful run length, with tour-quality and correctness guards.
- It compares against a sensible fixed strategy and plain search on the same budget.
- The exact run length, and how much improvement counts, are fixed from development data before any unseen test.

**SOURCE — what stays HELD.** The sheet records “exact horizon H, materiality rule, useful-time tour guards, class weights and failure/censoring rules”, and says that “Those numerical/profile values are **HELD**, not invented by this plan.” It also says that “Choosing a metric family alone does not finish D5” and that “Gap improvement alone does not establish compute saved or offline-cost recovery.” It does not decide “numerical fit, larger workloads, public claims, or an automatic performance win”.

## D10. The transfer test uses six customers and two vans

**SOURCE — the sheet's fuller recommendation, verbatim from `OWNER_DECISIONS_R1.md`:**

> **A. This fixed tiny model (Recommended).** Visit each customer once; departure is zero, empty routes cost zero and any minimizing feasible answer is accepted. Fully bind input-domain conventions and an independent oracle before adapter implementation.

The sheet's question names the full model: “six customers, two labelled vehicles and one depot, with fixed integer travel times and costs, explicit demands/capacities and service durations, waiting, inclusive service-start windows and a return deadline, minimizing total travel cost”.

**SOURCE — what changes.**
- The small delivery problem for the transfer-beyond-TSP test has:
  - one depot;
  - two labelled vehicles;
  - six customers;
  - fixed integer travel times and costs;
  - demands and capacities, and service times;
  - waiting allowed, time windows and a return deadline.
- It minimizes total travel cost.
- It is fixed before the shared interface freezes in mid-November.

**SOURCE — what stays HELD.** The model's exact input-domain conventions and its independent oracle stay HELD until they are fully bound before adapter implementation. The sheet also requires: “Independently justify earliest-feasible service under the chosen fixed-time rules before claiming the `6! * 7 = 5,040` ordered route presentations cover the domain.” It does not decide “commercial vehicle routing, learned logistics economics, completed transfer, or permission to reuse TSP-specific exclusion receipts”.

## D4. The first Lean contribution is the tiny triangle rule, actually used

**SOURCE — the sheet's fuller recommendation, verbatim from `OWNER_DECISIONS_R1.md`:**

> **A. Narrow authentic premise plus consumer (Recommended).** Bind a genuine declaration and dependencies, a finite interpretation and actual missing/changed-result refusal; displace optional research breadth to fund both parts.

**SOURCE — what changes.**
- The first real Lean contribution imports one small genuine Lean result, a true/false triangle rule for one cut.
- A real checker step depends on it, and refuses if the result is missing or changed.
- It is paid for by dropping optional research breadth.

**SOURCE — what stays HELD.** The sheet's recommendation is “subject to the priced source/extraction/model/consumer packet”. It says that “The proposed three-Boolean statement and its eight assignments do not identify an existing importable declaration.” It does not decide “a broad new formal framework, generic Semigroup/Monoid restart, accepted imported content, or D4 completion”.

## October 29. Cap it, else re-date

**SOURCE — the sheet's fuller recommendation, verbatim from `OWNER_DECISIONS_R1.md`:**

> **A. Named capped continuation (Recommended when the packet demonstrates fit).** Fund only the source-bound repairs or mechanism work needed for that artifact, with author/review/writer/quota costs and reserve bound. Return for a new decision if the cap is consumed.

The sheet's one recommendation reads: “A only for one or two genuinely bounded source-supported changes; C when the host/state design remains unresolved, unless B is demonstrated and priced.”

**SOURCE — what changes.** This sets the rule for [D1](LOOM_PLAN12_WEEK1_DECISIONS_2026-10-09.md#d1-week-three-is-a-capped-checkpoint-not-a-hard-stop)'s October 29 checkpoint:
- Only one named next result is funded: at most two exact, priced changes plus one combined test.
- It is reviewed again on November 5.
- If the host hand-off design is still unresolved, honest new dates are set instead of open-ended platform work.

**INFERENCE — the smaller route.** The selected option's words do not include the sheet's “unless B is demonstrated and priced” clause. The option that would have added that route, “Also allow a smaller route”, was not selected. This record states the rule in the selected words and decides nothing further about a smaller route.

**SOURCE — what stays HELD.** In the sheet's words: “The paper proposes the cap; it proves no fit and supplies no extra service windows.” The October 29 continuation decision itself is not made here. The sheet does not decide “automatic platform completion, an unmeasured re-entry shortcut, added quota, waived review/limits, phase advancement or public release”.

## What these decisions do not change

- **The decisions due at later gates stay open:** D6, D9 and D13.
- **The week-1 decisions are not reopened.** D1, D2, D3, D7, D8 and D12 stand as recorded in the [week-1 record](LOOM_PLAN12_WEEK1_DECISIONS_2026-10-09.md).
- **Nothing is authorized to run.** Every store test, pilot, diagnostic, import and implementation still needs its own card. That includes any TD-Q5 early check.
- **Nothing is publicly released,** and no public demo is authorized.
- **No CARD_WAVE_2 card is dispatched or adopted by this record.**
- **All proposed controls stay NOT RUN.**
- **No code, compiler semantics, contract, pin, limit, acceptance threshold, phase, cutover or session setting changes.** Earlier records keep their bytes, apart from the pointer below.

## Pointers and index

**SOURCE — edits in this change.**
- One insertion-only pointer, at the end of the [week-1 record](LOOM_PLAN12_WEEK1_DECISIONS_2026-10-09.md)'s list of what its decisions do not change.
- That list still says that D4, D5 and D10 stay open. Read it subject to this record.
- No index entry is added: the [roadmaps README](README.md) lists no dated decision records.

## Verification boundary

| Proposed control / action | Status |
| --- | --- |
| Independent faithfulness review of this record and its pointer | NOT RUN |
| TD-Q1 checker package by Codex E, and its reviews | NOT RUN |
| TD-Q2 repair-summary task preparation and its fixed vocabulary, evaluator, checking scope and exposure ledger | NOT RUN |
| TD-Q3 October 19 store test and reference experiment | NOT RUN |
| TD-Q5 early compile checks | NOT RUN |
| D5 run length, materiality rule, guards, class weights and failure/censoring rules | NOT RUN |
| D10 input-domain conventions, independent oracle and coverage argument | NOT RUN |
| D4 priced source/extraction/model/consumer packet, import and checker consumer | NOT RUN |
| The October 29 continuation decision and its November 5 review | NOT RUN |
| Any public demo, compiler change, cutover or phase advance | NOT RUN |

The writer's SR-PY and GATE-SRX-1 R1 checks for this commit are recorded in its card-0092 handoff, not here. The owner records supply the selected authority. Coordination state, routing cards, filenames and assistant-written question framing do not, beyond the exact options the owner selected.
