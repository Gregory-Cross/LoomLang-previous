# 12-week plan: week-1 owner decisions — 2026-10-09

**SOURCE — verified owner selections, recorded by the repository writer under card 0090.** On the evening of 2026-10-09 (CDT) the owner answered the six week-1 questions of Codex D's 12-week plan decision sheet (D115). Five follow its recommendations:
- week three is a capped checkpoint for compiler spending, not a hard stop (D1);
- Loom must derive one named missing link (D3);
- named outside reference tools and an independent checker are allowed (D7);
- targeted independent reviewers are named now (D8);
- a claim is usable only after the checker confirms it (D12).

**D2 differs from the recommendation.** The owner chose synthetic data first, with due diligence that the instance generators cover the full range of arrangements, including the hardest ones, before any real-world testing. These are plan-level decisions. They change no code, compiler semantics, contract, pin, limit, acceptance threshold or phase, and every proposed control stays **NOT RUN**.

## Authority and exact words

**SOURCE.** Every record is in session `05db4389-6c9f-4205-80ce-f7b1bc844d93`, original log `C:\Users\grego\.claude\projects\c--Users-grego-Loom-release-repair\05db4389-6c9f-4205-80ce-f7b1bc844d93.jsonl`. One extraction in `C:\Users\grego\.codex\reviews\_relay\inputs\` carries them: `owner-record-2026-10-09-plan12-week1-decisions.jsonl`, SHA-256 `0ae9c8d8c2332f75cd392c1a7247bfba5b56643776bec69460fc2fa459f7c959`. Each of its six rows equals its original physical line byte for byte. Times are UTC, with CDT (UTC−5) in brackets. Only the owner's answer lines bind; the three question lines are context.

| Extraction row | Original line | Role / association | Raw-line SHA-256, excluding only the line terminator |
| --- | --- | --- | --- |
| 1 | 58422 | Timing question; assistant UUID `0c14c44a-b927-46d8-a1f9-77f4d49b01a9`; tool `toolu_018umSjvF7ZS8krNxu1kYqMA`; `2026-10-10T02:13:22.850Z` | `5a105f7e8c32a6228647a74c3b872c4ed16fd39482b5e310eeeeac13a2d98164` |
| 2 | 58427 | **Owner answer**; UUID `88b2bd6a-9ff0-494e-9a25-004ad74275a5`; parent/source assistant and tool-result ID match line 58422; `2026-10-10T02:15:26.620Z` (10-09 21:15 CDT) | `bf8fbd8b9bbddcf005719d6ab992bc30c450487c9d43908a639a7dc3315db837` |
| 3 | 58439 | Four-question group; assistant UUID `8d03ac4d-be5a-4ce8-9c28-88fa57ddee09`; tool `toolu_01K3fpVvwGuEHQ1zj2A94jQK`; `2026-10-10T02:15:50.473Z` | `6a74ae9e8712b4b9afb63afc969e4540670a47c1c37ec35eb7e83f3817738588` |
| 4 | 58441 | **Owner answer**; UUID `bcbfbffe-f0b4-4fb0-b8f2-7c624d75f9e5`; parent/source assistant and tool-result ID match line 58439; `2026-10-10T02:22:12.079Z` (10-09 21:22 CDT) | `e71c5c0838a2a0ec6496f63256e6daeb7fd3e7104210fddd90a27cf933381449` |
| 5 | 58448 | Three-question group; assistant UUID `42995333-fc3d-4e57-9faf-e6379ead1686`; tool `toolu_01LK28WwE5VNBVKMFwPywdn7`; `2026-10-10T02:22:39.211Z` | `037c405b03aaf1efd3a0c88b1a72b9739907ec7c7e1750199dd494faf2e601a8` |
| 6 | 58453 | **Owner answer**; UUID `70af6f49-152f-4801-95d1-e15040a51167`; parent/source assistant and tool-result ID match line 58448; `2026-10-10T02:23:41.725Z` (10-09 21:23 CDT) | `8362b3de7ca9dbf03ef2672bf4182da41d3937b2a0348c3430abab161c7acfe3` |

**SOURCE — the answers.** No annotations or notes were attached to any answer. At line 58427 the owner chose to answer the six questions now, with “Now, quick questions (Recommended)”. That answer is operational and selects no plan content.

| Decision | Line | Exact question | Exact answer | Selected description |
| --- | --- | --- | --- | --- |
| D7 | 58441 | “D7, outside tools: may the lab use named outside tools to calibrate and to make fair comparisons? That means a reference tour-and-bound producer, an independent checker, and pinned outside solvers. Loom still makes every search decision; the host only passes exact requests and answers.” | “Named tools + checker (Recommended)” | “Allow the named reference tools and checker now, each with exact versions and budgets and independently reviewed. Outside-solver comparisons only once their setup is pinned and costed.” |
| D12, first ask | 58441 | “D12, when a result counts: should a result count only after an outside checker confirms it against the exact request Loom made, and Loom accepts the answer? Checking time counts in the run's cost, and the checker's data stays out of reach of the running program.” | “explain in more detail so I can understand” | None: the owner asked for an explanation |
| D8 | 58441 | “D8, review capacity: should we name dedicated independent reviewers now for three high-stakes areas? They are the checker's mathematics, judging what Loom actually discovered, and custody of the held-back test cases. Routine review capacity would be added only if review becomes the bottleneck.” | “Targeted reviewers now (Recommended)” | “Assign specific non-author reviewers for those three areas now. Authors still never approve their own work.” |
| D2 | 58441 | “D2, real-world data: may faithful public real-world TSP data count as the real-problem case? Someone independent would also hold back fresh cases for the final unseen test. Anything looked at during tuning wouldn't count as unseen.” | The owner's own words, quoted in [D2](#d2-synthetic-data-first-the-owner-chose-differently-from-the-recommendation) | None: no offered option was selected |
| D12 | 58453 | “D12, when a result counts: given the explanation above, should each claim be confirmed by the separate checker before the lab uses or shows it?” | “Check before use (Recommended)” | “Claims are usable only after the checker confirms them. Any gap shown at any moment is verified; checking time counts in our speed numbers.” |
| D3 | 58453 | “D3, what Loom must discover: pick one specific missing link that Loom's recipe must work out itself, such as a guard, a representation, or a connection to the next computation. We list everything we supply, and specify up front how the derived part gets checked. Tuning numbers inside a fully supplied pipeline still helps, but counts as a weaker discovery.” | “One derived link (Recommended)” | “Loom must derive one named missing piece; the supplied parts are listed, and the check is fixed in advance.” |
| D1 | 58453 | “D1, compiler spending: is the end of week three (about Oct 29) a checkpoint or a hard stop for compiler spending? At a checkpoint, we decide any continuation from named blockers and evidence, with a new cap and review date. Nothing extends automatically.” | “Capped checkpoint (Recommended)” | “Review at week three; continue only with a named reason, a new cap and a review date.” |

The unselected options were:

| Question | Unselected options |
| --- | --- |
| Timing (58422) | “After the 10-day round”, “Later tonight” |
| D7 | “Loom only”, “Bigger host role” |
| D12, first ask | “Check before use (Recommended)”, “Check after the run”, “Decide later” |
| D8 | “Add a routine reviewer”, “Current capacity only” |
| D2 | “Public data + held cases (Recommended)”, “A supplied real case”, “Synthetic only” |
| D12 | “Check after the run”, “Decide later” |
| D3 | “Fill-in only”, “Bigger recipe language” |
| D1 | “Hard stop”, “Rebaseline” |

**SOURCE — context for D12; not authority.** Between the two D12 questions, Claude A showed the owner an explanation as chat text. That text was not logged as its own line. Claude A reproduced it in `owner-record-2026-10-09-plan12-week1-decisions.D12_EXPLANATION.md`, in the same folder, SHA-256 `dd2f4082285ff879b831f5f376ae59530fabe37b2b104d4767f3b74286fec5fa`. The second question refers to it (“given the explanation above”). The file is Claude A-written context. It carries no owner authority and selects nothing; the binding answer is line 58453.

## The subject

**SOURCE.** The six questions come from Codex D's consolidation packet `C:\Users\grego\.codex\reviews\2026-10-09-CODEX-D-PLAN12-CONSOLIDATION`: HANDOFF `c119fde6c13b6bfcd6b118b72228cf0a256023a3e1bee62d9478a558b92cffcb`, OUTPUT `a7575aa9bcd8b840ecec598e5d2fc2e8f6cab772472dcda0396132a86a550f13`. Its status is “UNREVIEWED PROPOSED PLAN, paper only”.

Its members cited here:

| Member | SHA-256 |
| --- | --- |
| `DECISION_SHEET.md` (D115) | `547c7f2d2abeef91a6302cafeec7691740c15c241ea7ddf63219e2f21add374d` |
| `MERGED_PLAN.md` | `209bd9a0d0235e0bfa6cf49a2ff6dec285fa3d7460e25db4cc99e772a1fc3cd1` |
| `CARD_WAVE_1.md` | `9ff9d8efc748039144fc7f94abc00344e1d7d0354445d57ee10520f5c71b6b70` |
| `DISAGREEMENTS.md` | `7384e681567a0bbfbfa805da97e35a6fd787af31ba36a97ef11c4ad16bfc2636` |

`DECISION_SHEET.md` holds each question under “Choices needed this week”, with one recommendation and three options. This record adopts neither the plan nor any other part of the packet.

**SOURCE — 2026-10-13 successor:** [owner decisions](LOOM_DECISIONS_2026-10-13.md#no-demo-target) supersede the referenced plan's Demo 1/Demo 2 targets: no demo target; capability first. Future demo selection is deferred; independent capabilities, recorded decisions and existing qualification gates remain.

**INFERENCE — the match.** Each owner question restated one D115 question in plain words, and its option marked Recommended restated D115's recommended option. The changes below are stated from the owner's selected words, or for D2 the owner's own words.

## D1. Week three is a capped checkpoint, not a hard stop

**SOURCE — D115's matching recommendation, verbatim from `DECISION_SHEET.md`:**

> choose the checkpoint, and decide the actual continuation at W3 from named blockers, evidence, a new cap and the next review date. No automatic extension is implied.

D115's recommended option is “Capped investment checkpoint”.

**SOURCE — what changes.**
- Week three, ending about October 29, is a capped checkpoint for compiler spending, not a hard stop.
- In the selected words: “Review at week three; continue only with a named reason, a new cap and a review date.” The question adds: “Nothing extends automatically.”
- This answers the question that [PD-1](LOOM_PORTFOLIO_DIRECTION_DECISIONS_2026-10-09.md#pd-1-three-weeks-of-compiler-work-then-a-demo-at-seven-to-eight-weeks) left open: hard stop or investment checkpoint. PD-1 now carries a pointer here.
- The continuation decision itself is due at week three and is not made here.

## D2. Synthetic data first; the owner chose differently from the recommendation

**SOURCE — D115's recommendation, verbatim from `DECISION_SHEET.md`:**

> use documented public real-origin data if suitable and permitted, plus independently held challenge/final cases; freeze domain, extraction, rounding, relationship exclusions and custody first.

D115's recommended option is “Public real-origin plus fresh held cases”.

**SOURCE — the owner chose differently.** The owner selected neither the recommended option, “Public data + held cases (Recommended)”, nor either other option offered. The owner's own answer, exactly:

> I think we should do only synthetic data at first and do due dilligence that our generation methods generate the full spectrum of possibilities including arrangements that are most difficult, we want our methods to be most generally applicable to any possible problem arrangement, before testing on real world cases

**SOURCE — what changes.**
- The first stage uses synthetic data only. Testing on real-world cases comes after it.
- Before any real-world testing, the team does due diligence that its generation methods produce the full spectrum of possible arrangements, including the most difficult ones.
- The aim, in the owner's words: “we want our methods to be most generally applicable to any possible problem arrangement”.

**SOURCE — follow-up planning; not done here.** D115 planned around its recommended option. The plan items below rely on that option and need follow-up planning. This record does not rewrite them:
- D2's latest safe dates in `DECISION_SHEET.md`: “custody/domain rules W1 day 3 (October 11), provenance feasibility by end W2 (October 22); final population rules before the W6/W8 freezes and before exposure.”
- `MERGED_PLAN.md` line 134, on independent custody of final cases. It says that “Public real-origin data is allowed with faithful extraction/permission”.
- `CARD_WAVE_1.md` CW5, “evaluation/cost protocol and independent manifest custody” (lines 93–105). Its inputs say: “Add exact owner D2/D5/D7/D8/D12 choices before relying work”.
- `DISAGREEMENTS.md` row 15, “Real-origin versus a new private case” (line 35).

This record does not settle any of these:
- when real-world testing starts, or on what data;
- what evidence shows that the generators cover the full spectrum;
- how the held-back cases are drawn under synthetic-first. D8 names their custody for targeted review.

## D3. Loom must derive one named missing link

**SOURCE — D115's matching recommendation, verbatim from `DECISION_SHEET.md`:**

> select one bounded expressible missing connection, list the supplied fields, and independently specify what would check the derived part before the grammar matures around it.

D115's recommended option is “One derived connection”.

**SOURCE — what changes.**
- Loom's recipe must work out one specific missing link itself, such as a guard, a representation or a connection to the next computation.
- In the selected words: “Loom must derive one named missing piece; the supplied parts are listed, and the check is fixed in advance.”
- Tuning numbers inside a fully supplied pipeline still helps, but counts as a weaker discovery.
- Which link is chosen, its supply list and its fixed check are follow-up work. This record names none of them.

## D7. Named outside tools and an independent checker are allowed

**SOURCE — D115's matching recommendation, verbatim from `DECISION_SHEET.md`:**

> authorize the named reference/checker scope first, with exact versions/paths/budgets/licenses and independent review; authorize solver comparisons only when their actual interfaces and costed protocols are bound. No live host orchestration is included by implication.

D115's recommended option is “Named kernels, checker and bounded comparisons”.

**SOURCE — what changes.**
- The lab may use named outside tools to calibrate and to make fair comparisons.
- A reference tour-and-bound producer and an independent checker are allowed now. Each needs exact versions and budgets, and independent review.
- Pinned outside solvers are used for comparison only once their setup is pinned and costed.
- Loom still makes every search decision; the host only passes exact requests and answers.
- This record names, pins and reviews no tool, and selects no broader host role.

## D8. Targeted independent reviewers are named now

**SOURCE — D115's matching recommendation, verbatim from `DECISION_SHEET.md`:**

> name targeted non-author reviewers and independent final-case custody now. Keep D paper/specification/conformance under this task; name a separate checker implementation author if approved. A B-authored account protocol gets a non-author reviewer. Additional capacity requires actual quota/service justification.

D115's recommended option is “Targeted review and overflow role”.

**SOURCE — what changes.**
- Specific non-author reviewers are assigned now for three high-stakes areas: the checker's mathematics, judging what Loom actually discovered, and custody of the held-back test cases.
- Authors still never approve their own work.
- Routine review capacity is added only if review becomes the bottleneck.
- This record names no reviewer. The assignments are follow-up.

## D12. A claim counts only after the checker confirms it

**SOURCE — D115's matching recommendation, verbatim from `DECISION_SHEET.md`:**

> use synchronous external verification through explicit new response input, with Loom association/scope/transition checks. Keep authoritative checker data outside JIT-writable memory; no host edits of verification flags or candidate state.

D115's recommended option is “External verification before use”.

**SOURCE — what changes.**
- At line 58441 the owner answered the first D12 question by asking for more detail. After the explanation, the owner selected “Check before use (Recommended)” at line 58453.
- Each claim is confirmed by the separate checker before the lab uses or shows it.
- In the selected words: “Claims are usable only after the checker confirms them. Any gap shown at any moment is verified; checking time counts in our speed numbers.”
- The checker's specification, implementation and review are follow-up.

**SOURCE — context.** The first D12 question, which the owner asked to have explained, framed the same choice. It had the checker confirm a result “against the exact request Loom made, and Loom accepts the answer”, and said “the checker's data stays out of reach of the running program”.

## What these decisions do not change

- **The decisions due at later gates stay open:** D4, D5, D6, D9, D10 and D13, under “Choices due at the next gates” in `DECISION_SHEET.md`.
- **No public demo is authorized.** PD-6 still requires a later owner decision for one.
- **No CARD_WAVE_1 card is dispatched or adopted by this record.**
- **This record covers D1, D2, D3, D7, D8 and D12 only.** It records nothing about the sheet's P0-SEM, P0-LIMIT and D11/P0-PROFILE rows.
- **All proposed controls stay NOT RUN,** including every control D115 proposes.
- **No code, compiler semantics, contract, pin, limit, acceptance threshold, phase or cutover changes.** Earlier records keep their bytes, apart from the pointer below.

**SOURCE — 2026-10-10 amendment:** the owner's [ten-day-round decisions](LOOM_TEN_DAY_ROUND_DECISIONS_2026-10-10.md) decide D4, D5 and D10, set the rule for D1's October 29 checkpoint, and choose the repair summary as the target prepared for D3 (TD-Q2). D6, D9 and D13 stay open.

## Pointers and index

**SOURCE — edits in this change.**
- One insertion-only pointer, after [PD-1](LOOM_PORTFOLIO_DIRECTION_DECISIONS_2026-10-09.md#pd-1-three-weeks-of-compiler-work-then-a-demo-at-seven-to-eight-weeks)'s still-open paragraph in the portfolio record.
- That record's closing list still says that hard stop versus investment checkpoint stays open. Read it subject to D1.
- No index entry is added: the [roadmaps README](README.md) lists no dated decision records.

## Verification boundary

| Proposed control / action | Status |
| --- | --- |
| Independent faithfulness review of this record and its pointer | NOT RUN |
| D1's week-three continuation decision, with named blockers, a new cap and a review date | NOT RUN |
| D2's generator-coverage due diligence, and follow-up planning for real-origin data and held-case custody | NOT RUN |
| D3's choice of the derived link, its supply list and its fixed check | NOT RUN |
| D7's tool naming, version and budget pins, reviews and solver-comparison setup | NOT RUN |
| D8's reviewer assignments | NOT RUN |
| D12's checker specification, implementation and review | NOT RUN |
| Any CARD_WAVE_1 card, public demo, compiler change, cutover or phase advance | NOT RUN |

The writer's SR-PY and GATE-SRX-1 R1 checks for this commit are recorded in its card-0090 handoff, not here. The owner records supply the selected authority, together with the owner's own words for D2. Coordination state, routing cards, filenames, the D12 context file and assistant-written question framing do not, beyond the exact options the owner selected.
