# Pilot profile gaps, harder cases and redirect: owner decisions — 2026-10-10 (evening)

**SOURCE — verified owner selections, recorded by the repository writer under card 0110.** On the evening of 2026-10-10 (CDT) the owner answered three pilot questions, choosing the recommended option each time:
- **Profile gaps:** approve Codex A's proposed values for the remaining profile fields, if the reviews pass.
- **Pilot cases:** record the static result, and add harder development cases.
- **Pilot path:** redirect to the store. **This later answer supersedes the harder-case round.**

These are plan-level decisions. They change no code, compiler semantics, contract, pin, limit, acceptance threshold or phase. Everything named below as HELD stays HELD, and every proposed control stays **NOT RUN**.

## Authority and exact words

**SOURCE.** The records are in session `05db4389-6c9f-4205-80ce-f7b1bc844d93`, original log `C:\Users\grego\.claude\projects\c--Users-grego-Loom-release-repair\05db4389-6c9f-4205-80ce-f7b1bc844d93.jsonl`. Three extractions in `C:\Users\grego\.codex\reviews\_relay\inputs\` carry them:

| Extraction | SHA-256 |
| --- | --- |
| `owner-record-2026-10-10-profile-gaps-agents-commit.jsonl` | `8e19cbaaede1ffbee31827431d4188bf58b4c7bb83d7319b70ad65500bde1713` |
| `owner-record-2026-10-10-pilot-harder-cases.jsonl` | `ba3950b5e92b2f76d8ccf2e9d705e278cbc79146629ea53b3b07d6373e05ab1b` |
| `owner-record-2026-10-10-pilot-redirect.jsonl` | `14f2ae1f80f0fba41bbb84822c689766a24cb4e1d6c421cfb09552f565b10954` |

Each extraction row equals its original physical line byte for byte. Times are UTC, with CDT (UTC−5) in brackets. Only the owner's answer lines bind; the question lines are context.

| Original line | Role / association | Raw-line SHA-256, excluding only the line terminator |
| --- | --- | --- |
| 62568 | Profile-gaps and AGENTS.md question group; assistant UUID `b5d76b2e-24ed-4c6f-964b-f0b1f0b44103`; tool `toolu_01YNC52QDynPdQpjgyNg8M8G`; `2026-10-10T20:31:15.822Z` | `7f8dcf2845010402f2d5b5c63bfadf0aab475eb831713ba5fb8b7104ea766dfa` |
| 62569 | **Owner answer**; UUID `0c53c6f8-e12a-4098-8f6a-9229aa58ff59`; parent/source assistant and tool-result ID match line 62568; `2026-10-10T23:00:38.155Z` (18:00 CDT) | `4e20e258d212a81d5bea8dd5b8c63fb115a60352d34adcecb38101c5339b70c8` |
| 63404 | Pilot-cases question; assistant UUID `6243465a-239a-44f8-9c39-ea8c96dfd710`; tool `toolu_01KvgWBUMdpqU5PCFs36jG65`; `2026-10-11T02:32:01.680Z` | `5a1534f95ef89a0534a58643be9fb743e8d6ea2db0d41befb8eda5e3dc828e89` |
| 63405 | **Owner answer**; UUID `33899639-ea9f-4508-8ca7-99a1f1328694`; parent/source assistant and tool-result ID match line 63404; `2026-10-11T02:32:07.287Z` (21:32 CDT, 2026-10-10) | `0aaa14c495d87a935b21b517c7d1c3fb546f61582e5fdff63caf7b0445183d56` |
| 63723 | Pilot-path question; assistant UUID `b1c41801-2e99-44a2-abf6-d525be00c9f6`; tool `toolu_01Aaz6LeuES5VkKH1UbrUnz5`; `2026-10-11T04:10:58.554Z` | `ab53fd8e26bee278718aed3168c2684488e0a28bc50a0f675b48c4b76e5fd5fb` |
| 63728 | **Owner answer**; UUID `d2b493bf-b926-4658-bc41-146ec34021f3`; parent/source assistant and tool-result ID match line 63723; `2026-10-11T04:11:12.160Z` (23:11 CDT, 2026-10-10) | `8e7982c4d154bb59c624e2766d899b962c476e6bb573f74ad2e7369890648b4e` |

**SOURCE — the answers.** No annotations or notes were attached.

| Decision | Exact question | Exact answer | Selected description |
| --- | --- | --- | --- |
| Profile gaps | “The pilot profile has 62 more technical fields your answer didn't cover: payload, work and event caps, the 37-attempt batch, 8 two-opt sweeps, a 5 s cleanup maximum, clock settings, and so on. Codex A proposed a value for each; they're generous for 8-city cases. A few can only be filled after the build (driver path and hash, memory layouts, exact argv), and Claude B records those. Approve A's proposed values?” | “Approve if reviews pass (Recommended)” | “Codex C and Codex B check A's proposed values. If neither finds a problem, they're approved and A releases the development launch for that exact profile. Any finding comes back to you.” |
| Pilot cases | “The pilot measures how fast each approach shrinks the gap between the best tour found and the proven lower bound. Both 8-city test cases turned out too easy: the strongest simple method fully closes Cycles8 (proved in the run), and Codex C showed a simple price setting closes Line8 too. So no gap is left to measure. The protocol forbids weakening the simple method or quietly swapping cases, so these cases end as 'solved by the baseline'. How should the pilot proceed?” | “Record it, add harder cases (Recommended)” | “Keep this as an honest finding. Open a new, disclosed round with harder development cases (roughly 12-16 cities from the synthetic manifest), chosen by a rule fixed in advance: the simple method must leave a gap at qualification, before any comparison runs. Needs a protocol revision plus reviews; likely still fits Oct 18.” |
| Pilot path | “The pilot can't run its comparison. The simple baseline fully solves every small structured case we have, and Codex D found no case type that's proven to stay unsolved; larger random cases are unpriced and might close too. Building the 12-16-city round (28-46 author hours) would most likely just confirm 'no eligible case'. What now?” | “Redirect to store (Recommended)” | “Record the qualification result honestly: the baseline solves these cases, and the comparison is blocked with its benefit unanswered. Put this round's remaining effort into S1/S2 store and the core mechanism, and revisit the comparison once there's a reason to expect a gap.” |

The unselected options were:

| Question | Unselected options |
| --- | --- |
| Profile gaps | “Show me after review”, “Hold the pilot” |
| Pilot cases | “Report as solved, stop here”, “Discuss first” |
| Pilot path | “Bounded search first”, “Build R2 anyway” |

**SOURCE — the same answer line also selects “Commit them (Recommended)” for the AGENTS.md question.** That answer is already recorded by commit `ea96e9b`. This record does not repeat it.

## The subjects

**SOURCE.** The facts below come from these sealed packets in `C:\Users\grego\.codex\reviews\`:

| Packet | HANDOFF SHA-256 | OUTPUT SHA-256 |
| --- | --- | --- |
| C0193, `2026-10-10-CODEX-C-REVIEW-PILOT-PROFILE-GAPS` (the 62 values, Codex C) | `1ed7deebec2df595f2729bc8a5c409558e5ff3b9d0cebfaeaf129494ee13cbcc` | `d5589a6f1a4a54321a58db665112cdf8610497839083c21f653c2de6feca4ce4` |
| B0156, `2026-10-10-CODEX-B-REVIEW-PILOT-PROFILE-GAPS` (the 62 values, Codex B) | `684262af95b8e8b3d3264efbd945197517fa5f80ef42742819aa0d313632196b` | `0d4ad791969b5aba10af1d31d312c6837507166eee2402e94e935265a9a95b83` |
| CB0107, `2026-10-10-CLAUDE-B-DRIVER-R5-COMMIT-AND-STATIC-QUALIFICATION` (driver R5 commit and the static run) | `c31fed3f0a5fb1ae76dc2fe1da13abd86136977b76b107f0953de657e889e992` | `e585313d980d793e2baf4f57ce8604ed33ab97d2762b9982ba1880c9e0e3acdf` |
| C0197, `2026-10-10-CODEX-C-PD6-STATIC-QUALIFICATION` (the PD-6 review) | `350d165932f3c3f121e3c453c6857c092b1e6e8f352f0d358a18bc2842b5186b` | `987392ecb7c087a6be2fc982bc90b3dfaa4e66cc93ef4e7adf6914ad0b352198` |
| B0161, `2026-10-10-CODEX-B-PILOT-PROTOCOL-R2` (the harder-case proposal) | `8fdaefd5a6ee0a742d554abc0ff698092a5fb160b39842d0e002bb55f4e5126e` | `291d6d7d4179d5de41be23a877905e6e1314a02b88edb8a7ffb24952612540ad` |
| C0198, `2026-10-10-CODEX-C-REVIEW-PILOT-PROTOCOL-R2` (Codex C's review of R2) | `2828204eb63063e2bf847fb4bb8751b4714a5f67a211de25c4565b17bce6521e` | `2fa7a7363b779ba8b83f09fa9908512f366158e343c1728d13299c44ae2af904` |
| D0143, `2026-10-10-CODEX-D-PILOT-CASE-CLASS-OPTIONS` (the case-class options) | `842dec9090111ec70e7ff26a1d1145abfc11478ee93050fdca335617da402e06` | `c4cc083a80bf43d63cab78775a4965039d78e0020a691985adcee6d0e1144517` |

**The pilot profile** is the one approved for development runs in the [afternoon record](LOOM_STORE_PILOT_D3_DECISIONS_2026-10-10.md#pilot-profile-60-s-per-run-and-5-s-per-checker-call-for-development-runs-only). The question above covers its 62 other fields.

## Profile gaps. The full development profile took effect

**SOURCE — what changes.**
- Both reviews passed: C0193 and B0156 are CLOSED with no value changes. Under the selected answer, the values are therefore approved.
- The complete development profile took effect. Pilot driver R5 is committed as `c23d754`, with the approved template `research/cw5-pilot-driver/APPROVED_DEVELOPMENT_PROFILE.txt` (SHA-256 `ec7aa812ee4cec030f03232f38326b4e3e1cabbee9a8075e94ef2e522a50c160`). The five post-build fields were bound after the build.
- **The static qualification ran once** (CB0107). It exited 0 and recorded all 33 slots:
  - Zero3 is a 0/0 control.
  - Cycles8 is terminal at 22/22, at conventional multiplier 7.
  - Line8's best is 13/14.

**SOURCE — what stays HELD.** The approval covers development runs only. Held-out cases, performance claims, D5, generic Development runs and S/U/M batches stay HELD.

## Pilot cases. The static result is recorded; a harder-case round was proposed

**SOURCE — what changes.**
- The static result is recorded as an honest finding. In the question's words, these cases end as “'solved by the baseline'”.
- **C0197 (PD-6)** verified the static evidence but found no useful nonterminal checkpoint: “No PD-6-certified useful nonterminal common checkpoint is established.” For Line8, C0197 found that “a supported matrix-only price vector `p[0]=0; p[i]=-c(0,i)` closes it on paper: -42+0+56=14”. This is a paper result, not a native one.
- The answer led to **B0161's pilot protocol R2**, a disclosed harder-case proposal of six cases at 12, 14 and 16 cities. It is PROPOSED only.
- **C0198 predicts that R2's harder cases close too.** The registered F3 schedules reach F3's optimum, 66. A supported scale-2 G cut, outside R2's submitted scale-1 profile, closes F7 at 33/35/37. In C0198's words, this “predicts no eligible metric case and therefore no pair under R2's both-strata rule”.

**SOURCE — what stays HELD.** R2 was never selected for implementation, profile values or execution. Its harder-case round is superseded by the next decision.

## Pilot path. Redirect to the store

**SOURCE — what changes.**
- **D0143 recommended this redirect.** Among other things, it advises: “Do not commit the estimated 28-46 focused author-hours to implementing the present closed R2 pool.”
- **This answer supersedes the harder-case round.** No R2 implementation follows.
- **The outcome:** the pilot's incremental S/U/M comparison is **BLOCKED, benefit unanswered**.
- Pilot driver R5 stays committed (`c23d754`), and the static-qualification evidence (CB0107, C0197) stays preserved.
- This round's remaining effort goes to the S1/S2 store and the core mechanism.

**SOURCE — what stays HELD.**
- Any future comparison stays HELD. It needs a reason to expect a gap.
- Held cases, D5 and any performance claim stay HELD.

## What these decisions do not change

- **No comparison result.** No U/M benefit is claimed or denied; the benefit is unanswered.
- **No held-out case, performance claim, D5 value or public result.**
- **No code, compiler semantics, contract, pin, limit, acceptance threshold, phase or cutover changes.** Earlier records keep their bytes.
- **All proposed controls stay NOT RUN.**

## Pointers and index

**SOURCE — edits in this change.** This record is the only file in the change; no pointer is added (card 0110). No index entry is added: the [roadmaps README](README.md) lists no dated decision records.

## Verification boundary

| Proposed control / action | Status |
| --- | --- |
| Independent faithfulness review of this record | NOT RUN |
| Pilot protocol R2 implementation, qualification or comparison | NOT RUN (superseded) |
| C0197's and C0198's findings (C197-1, C197-2, C198-1) | Open; not addressed by this record |
| Any future comparison, held-out case, D5, performance claim, compiler change, cutover or phase advance | NOT RUN |

The writer's checks for this commit are recorded in its card-0110 handoff, not here. The owner records supply the selected authority. Coordination state, routing cards, filenames and assistant-written question framing do not, beyond the exact options the owner selected.
