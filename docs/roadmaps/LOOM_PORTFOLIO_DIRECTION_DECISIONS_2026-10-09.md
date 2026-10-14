# Portfolio-direction owner decisions — 2026-10-09

**SOURCE — verified owner directions and selections, recorded by the repository writer under card 0079.** On 2026-10-08 the owner set a three-week compiler target and a LoomLab demo in about seven to eight weeks (PD-1), resumed the Lean import around a portfolio of candidate partial solutions (PD-2) and chose TSP for Demo 2 (PD-3). On 2026-10-09 the owner selected a staged TSP Demo 1 (PD-4), a reusable-recipe headline with a fallback ladder (PD-5), disclosed lab execution on the test-only route (PD-6) and the bounded store first (PD-7). These are plan-level decisions. They change milestone priorities and sequence and supersede two recorded conditions, which now point here; they change no compiler semantics, contract, pin, limit, acceptance threshold or phase. Every proposed demo, research, storage and compiler control below is **NOT RUN**.

## Authority and exact words

**SOURCE.** Every record is in session `05db4389-6c9f-4205-80ce-f7b1bc844d93`, original log `C:\Users\grego\.claude\projects\c--Users-grego-Loom-release-repair\05db4389-6c9f-4205-80ce-f7b1bc844d93.jsonl`. Five extractions in `C:\Users\grego\.codex\reviews\_relay\inputs\` carry them; each row equals its original physical line byte for byte. Times are UTC, with CDT (UTC−5) in brackets. Only these named records are relied on.

| Extraction and SHA-256 | Original line | Role / association | Raw-line SHA-256, excluding only the line terminator |
| --- | --- | --- | --- |
| `owner-record-2026-10-08-three-week-compiler-demo-direction.jsonl`, `134933d3123ad79c3d950b5474a2da27dd845bcf9a3d27e7ccd4ba2efd21fa55` | 53620 | Owner message; UUID `e0ba1ca3-ce02-4ea0-a49a-1408c8b19f2f`; `2026-10-09T03:32:45.645Z` (10-08 22:32 CDT) | `ca51aecf0d2183d43c9300076282bf109129d954543933e52d61be73a1b63db4` |
| `owner-record-2026-10-08-resume-lean-portfolio-idea.jsonl`, `c3205e01024bce3a3e4a29b865ba7ad49effdd5ef920be4556225de48d6abd04` | 54046 | Owner message; UUID `fae0cba4-20ec-479b-aca8-870e540ed542`; `2026-10-09T04:13:08.615Z` (10-08 23:13 CDT) | `dbc8fe21fe62aaf62828d86cf2e2df08d053b6ba5ecaa2ace63dcba8998882fb` |
| `owner-record-2026-10-08-tsp-demo2-and-dot-web-round.jsonl`, `039c6efa0443425bf761af893707bdd85a4836387a1437c57a521e32ddea42f4`, row 1 | 54098 | Owner message sent during a turn; UUID `2a1afed8-7553-41b0-9557-662237f1d35f`; `2026-10-09T04:15:05.518Z` (10-08 23:15 CDT) | `8d2d81046ca79b2195bc1231408d3be61f81693af16fa808329fdc4b274cf3a4` |
| The same extraction, row 2 | 54107 | Owner message sent during a turn; UUID `465becdc-167c-4e2a-8c51-39fe4248ba3d`; `2026-10-09T04:15:48.747Z` | `2d8d3b0638032177d51ab7680127589c7982bec73c9ac4bd46028092ce4f855c` |
| `owner-record-2026-10-08-tsp-confirmed-demo2.jsonl`, `a4ce91a77d6c609c34def1363a1cf9dae8d62eaf84fe3f135c70338ced2a58b5` | 54410 | Owner message; UUID `01e4ab29-f1d9-4bf0-a6f2-80b28a01d417`; `2026-10-09T04:37:22.782Z` (10-08 23:37 CDT) | `48b4db4544eea2c4bc00426d1c0940cd6399dc77af854fb7d88060d6b8fc3b4c` |
| `owner-record-2026-10-09-portfolio-direction-decisions.jsonl`, `de63f8706fbc544903a1e4a3f0c23d1eed7d29a4e9757bb3bde8872f14290470`, row 1 | 55444 | Four-question group; assistant UUID `a5f0f1c1-0a0c-4c53-b236-66cf29a08632`; tool `toolu_01CD6MRTeZXdpVdF9iydjVz9`; `2026-10-09T06:14:23.264Z` | `221ae9a40981bffc6a4fbb81509d322bda865c6304a45ebc49e756fb1147b444` |
| The same extraction, row 2 | 55445 | Owner answer; UUID `9d4bd147-09ec-4ff1-a6e5-f7916fea268d`; parent/source assistant and tool-result ID match line 55444; `2026-10-09T06:18:52.678Z` (10-09 01:18 CDT) | `607e79295057ab0ed01593bb901128cae8b9583e804b7ea30fc72d2e5e4d3c5c` |

**SOURCE — the owner's directions on 2026-10-08 (CDT), exactly.** At line 53620:

> I'm thinking I want like a reasonably good as we can do in 3 weeks to not distract from our LL goals which I want a blow people away demo in like 7-8 weeks?

The rest of that message is the owner's prompt to web Chat 1 and Chat 1's pasted answer, which is unreviewed input. At line 54046:

> Resume the Lean import thing, we're gonna need that for what I really want to do.

The same message carries the owner's own note, written in the first person inside its first pasted block:

> I think I figured the core idea I want everything in the plan to revolve around, its the core idea that could amplifiy any other capabilities of LoomLab/SRE ideas and any other loom ideas, THe portfolio of candidate partial solutions, they could be mutually exclusive or not. That way with any metrics and numbers from "fitting" different structures to a symmetric TSP graph for instance, the things informing step decisions from one partial solution could inform others potentially and there could be ways to prove one partial solution dominates another freeing up space for a new candidate. and at first we have it in "sequential parrallel" where some control algorithm decisiding when to switch from one candidate to another. and combine all the other best LL/SRE ideas.

Its second pasted block is web Chat 2's answer, also unreviewed input. At line 54098:

> Like I want to have something impressive for TSP as the second demo, Even if it takes 12 weeks, if we can't do it by then then I might reconsider

Line 54107, “let's do another Dot+Web round”, is an operational request, not a plan decision. At line 54410:

> Yeah I think TSP is perfect though because if we show we can do something geniunely impressive with TSP it shows much of the system that we built could be applied and adapted to those other more commercial problems with economic viability with enough engineering and researching

**SOURCE — the four selected answers on 2026-10-09.** The owner selected the recommended option in each question, with no notes.

| Decision | Exact question | Exact answer | Selected description |
| --- | --- | --- | --- |
| PD-4 | “What should Demo 1 (weeks 7–8) be?” | “Staged TSP (Recommended)” | “Demo 1 is the first TSP result: a certificate the lab discovers itself makes a real run better. Demo 2 is the big test on unseen instances. A tiny 6-customer delivery-route example shows the engine carries over to other problems. One research track, which halves the risk with one repository writer.” |
| PD-5 | “What should the 12-week headline claim be?” | “Recipes + fallback ladder (Recommended)” | “The goal: the lab discovers reusable 'recipes' that keep helping on new instances. We report honestly whichever step we reach: mechanism works (week 4), then a discovered certificate helps one run (week 8), then a learned recipe helps on unseen instances (week 12).” |
| PD-6 | “Can lab code written in Loom run on the test-only execution route before the full checked compiler is done? Today's records say no early LoomLab execution.” | “Allow, disclosed (Recommended)” | “Develop the real lab in Loom now on the test-only route, with its limits stated plainly. Running a public demo on that route needs a separate decision later. Research problems show up early, and nothing claims guarantees it doesn't have.” |
| PD-7 | “How should we approach the lab's data storage in the compiler?” | “Bounded store first (Recommended)” | “Prioritize one economical store: read-only problem data plus a bounded working area, with checked indexes, ahead of convenience features. All three outside reviews call this mandatory, since a 1,000-city cost table alone is about 4 MB. Codex A is designing the exact route now.” |

The unselected options were “Maintenance windows” and “Let the round compare” (PD-4), “Discovered certificates” and “Certified anytime solver” (PD-5), “Wait for checked route” and “Allow incl. public demos” (PD-6), and “Fixed products first” and “Wait for Codex A's design” (PD-7).

## PD-1. Three weeks of compiler work, then a demo at seven to eight weeks

**SOURCE — what changes.** The near-term horizon is about three weeks of compiler work, as good as can be done in that time without distracting from the LoomLab goals, and a LoomLab demo in about seven to eight weeks that will “blow people away”. PD-4 says what that demo is.

**SOURCE — 2026-10-13 successor:** [owner decisions](LOOM_DECISIONS_2026-10-13.md#no-demo-target) supersede only the demo target here: no demo target; capability first. Future demo selection is deferred; independent capability work, research/reporting decisions and existing qualification gates remain.

**SOURCE — still open.** “3 weeks” is the owner's target. Whether week three is a hard stop for compiler work or an investment checkpoint is not decided. The outside reviewers recommend the checkpoint; for example, web Chat 2's answer carried at line 54046 proposes to “make the week-three checkpoint a usable research-toolchain freeze—not an artificial Foundation acceptance”. That recommendation is unreviewed input and selects nothing.

**SOURCE — 2026-10-09 amendment:** the owner's [week-1 plan decisions](LOOM_PLAN12_WEEK1_DECISIONS_2026-10-09.md#d1-week-three-is-a-capped-checkpoint-not-a-hard-stop) answer this question with D1. Week three, ending about October 29, is a capped checkpoint for compiler spending, not a hard stop. Any continuation needs a named reason, a new cap and a review date; nothing extends automatically.

## PD-2. Resume the Lean import; plan around a portfolio of candidate partial solutions

**SOURCE — what changes.** Lean import work resumes; the owner needs it for “what I really want to do”. The owner's organizing idea for the plan is a portfolio of candidate partial solutions, mutually exclusive or not. Evidence from one candidate may inform others, a proof that one candidate dominates another may free space for a new one, and at first a control algorithm switches between candidates in “sequential parrallel”.

**INFERENCE — what it does not select.** This is a planning direction, not a design. It selects no portfolio representation, dominance rule or proof obligation, sharing mechanism, controller, schedule or resource account; each needs its own design and review. Lean G3's review exits and its B2 dependencies under [plans-round D1](LOOM_PLANS_ROUND_DECISIONS_2026-10-08.md#d1-literal-g3-may-overlap-b2) are unchanged.

## PD-3. TSP is the Demo 2 target

**SOURCE — what changes.** Demo 2 is an impressive TSP result. The owner accepts that it may take about twelve weeks and “might reconsider” if it is not done by then. At line 54410 the owner confirms TSP, because a genuinely impressive TSP result would show that much of the system could be adapted to more commercial problems.

**SOURCE — 2026-10-13 successor:** [owner decisions](LOOM_DECISIONS_2026-10-13.md#no-demo-target) supersede only the demo target here: no demo target; capability first. Future demo selection is deferred; independent capability work, research/reporting decisions and existing qualification gates remain.

**SOURCE — retained.** The [October 7 deferral](LOOM_LOOMLAB_DEMO_DEFERRAL_2026-10-07.md#1-defer-the-public-demo-use-the-new-to-the-system-bar)'s bar for a public LoomLab demo, a structure-to-algorithm connection the system was not given, is unchanged. Whether a given demo meets it is a later evidence question.

## PD-4. Demo 1 is a staged TSP demo

**SOURCE — what changes.** Demo 1, in weeks seven to eight, is the first TSP result: a certificate the lab discovers itself makes a real run better. Demo 2 is the big test on unseen instances. A tiny six-customer delivery-route example shows the engine carries over to other problems. There is one research track. This replaces the maintenance-window Demo 1 that the outside reviewers proposed.

**SOURCE — supersession.** [Plans-round D3](LOOM_PLANS_ROUND_DECISIONS_2026-10-08.md#d3-first-useful-sre-result-is-deferred) selected no first consumer or real problem. TSP is now the real problem and Demo 1's result is the first target; D3 carries a pointer here. These answers select no plan-data contract or compiler rewrite beyond PD-7's storage priority, and neither the F6 conditional-forest proposal nor the certified-bound/heuristic example. [OD-SRE-2](LOOM_SRE_ARCHITECTURE_DECISIONS_2026-10-07.md#od-sre-2-checked-facts-with-explicit-permitted-uses)'s permitted-use distinctions remain. A demo target asserts no result.

**SOURCE — 2026-10-13 successor:** [owner decisions](LOOM_DECISIONS_2026-10-13.md#no-demo-target) supersede only the demo target here: no demo target; capability first. Future demo selection is deferred; independent capability work, research/reporting decisions and existing qualification gates remain.

## PD-5. Headline claim: reusable recipes, with a fallback ladder

**SOURCE — what changes.** The twelve-week headline goal is that the lab discovers reusable recipes that keep helping on new instances. Whichever rung is reached is reported honestly:

| Week | Rung |
| --- | --- |
| 4 | The mechanism works |
| 8 | A discovered certificate helps one run |
| 12 | A learned recipe helps on unseen instances |

**INFERENCE — reporting boundary.** Each rung is claimed only on its own evidence. A lower rung is reported as itself, not as the headline. An unseen-instance claim needs instances held out from discovery.

## PD-6. Loom-written lab code may run on the test-only route, disclosed

**SOURCE — what changes.** The real lab is developed in Loom now and may run on the test-only execution route, with its limits stated plainly. This supersedes the deferral of LoomLab code in the [current roadmap](LOOM_NEAR_TERM_EXECUTION_STATUS.md#optional-sre-and-external-loomlab-research-plan), which waited for the real source-to-execution and checking connection; that paragraph now points here. The same no-early-LoomLab-loop boundary is restated, without pointers, in the [goal set](LOOM_MEDIUM_TERM_GOAL_SET_2026-10-06.md#retained-and-optional), the [October 7 deferral](LOOM_LOOMLAB_DEMO_DEFERRAL_2026-10-07.md#unchanged-work-and-one-open-consequence) (also its §2), the [October 6 horizons](LOOM_DEVELOPMENT_PLAN_HORIZONS_2026-10-06.md#g3-loomlab-ready-on-day-one) and [plans-round D7](LOOM_PLANS_ROUND_DECISIONS_2026-10-08.md#d7-inventory-rows-before-capability-based-trigger-wording); read each subject to this permission. A search found these; it does not prove the list complete.

**INFERENCE — the route and its limits.** The test-only route is the existing `cfg(test)` backend-regression native route. The roadmap's headnote records that it bypasses production EffectAudit and UsageLinearity, and that runs on it are not Foundation, W1-NATIVE or production-conformance evidence. Lab runs on it are research observations under those limits, not checked-compiler execution. The lab stays written in Loom: its controller, candidate data, search and experiment state cannot be supplied by a Python/Rust synthesizer behind a Loom wrapper.

**SOURCE — retained.** A public demo on this route needs a separate later owner decision. The permission does not authorize production cutover or waive the remaining compiler prerequisites.

## PD-7. The bounded store comes first

**SOURCE — what changes.** One economical store has priority over convenience features: read-only problem data plus a bounded working area, with checked indexes. The selected description gives the reason: all three outside reviews call it mandatory, since a 1,000-city cost table alone is about 4 MB.

**INFERENCE — still open.** Codex A is designing the exact route (card 0163); that design needs its own review and adoption. This record selects no layout, index structure, bound, checking rule or language surface, and raises no limit.

**SOURCE — 2026-10-09 amendment:** the owner's [store P0 decisions](LOOM_STORE_P0_DECISIONS_2026-10-09.md) adopt Codex A's narrow P0 store semantics and its small-probe-first profile, and set a 1,000,000,000-step interpreter budget for lab and probe runs only; the interpreter default and every compiler limit are unchanged. Their follow-up contracts, profile document and all controls remain to be done.

## What these decisions do not change

- **Foundation stays the formal checked destination.** The test-only route and the demo targets do not redefine, rename or accept it.
- **Review, writer and build rules stay:** one active repository writer, one native build at a time, and independent review of outside patches before the writer applies them.
- **No public demo on the experimental route is authorized** (PD-6).
- **No soundness requirement is cut.** Checking, admission, audit and disclosure requirements keep their scopes; nothing may claim guarantees it does not have.
- **“3 weeks” is a target** (PD-1). Hard stop versus investment checkpoint stays open.
- No compiler semantics, contract, pin, limit, acceptance threshold, phase or cutover changes. Earlier records keep their bytes apart from the two pointers below.

## Pointers and index

**SOURCE — edits in this change.** Two insertion-only pointers: one after the LoomLab-code deferral paragraph in the [current roadmap](LOOM_NEAR_TERM_EXECUTION_STATUS.md#optional-sre-and-external-loomlab-research-plan) (PD-6), and one after [plans-round D3](LOOM_PLANS_ROUND_DECISIONS_2026-10-08.md#d3-first-useful-sre-result-is-deferred) (PD-4 and PD-6). Every other byte of those two files is preserved. No index entry is added: the [roadmaps README](README.md) lists no dated decision records, and the roadmap pointer links this record from the live page.

## Verification boundary

| Proposed control / action | Status |
| --- | --- |
| Independent faithfulness review of this record and its two pointers | NOT RUN |
| PD-4/PD-5 demo results, discovered certificates, recipes and held-out evaluation | NOT RUN |
| PD-6 lab code on the test-only route, with its limits stated | NOT RUN |
| PD-7 store design (Codex A, card 0163), review and adoption | NOT RUN |
| PD-2 Lean resumption and any portfolio design | NOT RUN |
| Public demo, compiler integration, phase advancement or cutover | NOT RUN |

The writer's SR-PY and GATE-SRX-1 R1 checks for this commit are recorded in its card-0079 handoff, not here. The owner records supply the selected authority. Coordination state, routing cards, filenames and unreviewed web or Dot input do not.
