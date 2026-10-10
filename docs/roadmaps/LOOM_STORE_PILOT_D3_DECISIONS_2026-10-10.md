# Store lane, EA-1, pilot profile and D3: owner decisions — 2026-10-10

**SOURCE — verified owner selections, recorded by the repository writer under card 0103.** On the afternoon of 2026-10-10 (CDT) the owner answered four questions, choosing the recommended option each time:
- **H01:** add a store lane to the repository policy.
- **S1 EA-1:** give the store operations a private store family, which is option (d).
- **Pilot profile:** approve the 60 s / 5 s development profile and run.
- **D3:** commission one bounded, costed paper plan.

These are plan- and policy-level decisions. They change no code, compiler semantics, contract, pin, limit, acceptance threshold or phase, and they install no policy edit. Everything named below as HELD stays HELD, and every proposed control stays **NOT RUN**.

## Authority and exact words

**SOURCE.** The record is in session `05db4389-6c9f-4205-80ce-f7b1bc844d93`, original log `C:\Users\grego\.claude\projects\c--Users-grego-Loom-release-repair\05db4389-6c9f-4205-80ce-f7b1bc844d93.jsonl`. One extraction in `C:\Users\grego\.codex\reviews\_relay\inputs\` carries it: `owner-record-2026-10-10-morning-h01-ea1-pilot-d3.jsonl`, SHA-256 `06fc329ac1ba869958ce3f6be38fd0685db9f682a07e5190fc095d8cd1c0330e`. Each of its two rows equals its original physical line byte for byte. Times are UTC, with CDT (UTC−5) in brackets. Only the owner's answer line binds; the question line is context.

| Extraction row | Original line | Role / association | Raw-line SHA-256, excluding only the line terminator |
| --- | --- | --- | --- |
| 1 | 62302 | Four-question group; assistant UUID `e6dd6bb4-bd9a-4195-81b9-ffa5ba140bbb`; tool `toolu_01JRXJjsKBT4L76X4PN6hQhR`; `2026-10-10T19:48:16.069Z` | `d66b90f715b7e0fc11f279122e0ada29bbcc3d88a8c94e175a3a9ffd784b8777` |
| 2 | 62303 | **Owner answer**; UUID `08b86a62-99f8-43e2-9da2-84a136c4571d`; parent/source assistant and tool-result ID match line 62302; `2026-10-10T19:48:34.871Z` (14:48 CDT) | `113994d7aa508366eb65ba8c9af0dec59d48fa47f46d8e4274bca7fe57f1941e` |

**SOURCE — the answers.** No annotations or notes were attached.

| Decision | Exact question | Exact answer | Selected description |
| --- | --- | --- | --- |
| H01 | “H01: the store work has no lane in the repository policy, so the S1 store patch can't be committed. Should we add a store lane?” | “Add a store lane (Recommended)” | “Codex D drafts the lane entry and brief; you approve it and it's installed. It covers S1, S2 and the later store slices.” |
| S1 EA-1 | “S1 added 7 store operations to the shared list the effect audit checks, so the audit now refuses every program (about 520 test failures). How should the store operations fit in?” | “Private store family (Recommended)” | “Option (d). The store operations get their own private family plus a new private runtime identity. Ordinary programs stay byte-for-byte unchanged, and programs that use the store get a clear refusal. About 12-24 author hours.” |
| Pilot profile | “The pilot driver won't run without explicit limits. A proposes 60 s per development run and 5 s per checker call. The deadline is checked when the checker returns, with no kill watchdog (8-city cases return in microseconds), and physical costs are recorded as 'not observed'. Approve this for development runs only (no held-out cases, no performance claims)?” | “Approve and run (Recommended)” | “Approve the 60 s / 5 s profile, and let Claude B run the static-qualification development traces.” |
| D3 | “D3 ('Loom works out one missing piece itself') is still unresolved. It needs a concrete evaluator, an independent checker and a receiver. Commission one bounded, costed paper plan now?” | “Commission the plan (Recommended)” | “A paper plan with an independent review and a full cost. Checkpoints are Oct 22 and 26, with the Oct 29 'cap it, else re-date' rule, and it never runs at the pilot's expense.” |

The unselected options were:

| Question | Unselected options |
| --- | --- |
| H01 | “One-off exception for S1”, “Hold the store work” |
| S1 EA-1 | “Official shared encoding”, “Accept the audit refusal” |
| Pilot profile | “Require a hard watchdog”, “Hold” |
| D3 | “Hold until after pilot”, “Drop D3 this round” |

## The subjects

**SOURCE.** The S1 EA-1 question's options are those of two sealed packets in `C:\Users\grego\.codex\reviews\`:

| Packet | HANDOFF SHA-256 | OUTPUT SHA-256 |
| --- | --- | --- |
| F0045, `2026-10-10-CODEX-F-S1-EA1-REGISTRY-OPTIONS` (the EA-1 options) | `bc24cf57503238656b12d82a176ca89e51611fc2d0d51e29a56c076f27837a52` | `4755cebd72778d23aeea39557fc33b24ad230c8e8259071f2fdb98273a42c5c3` |
| D0138, `2026-10-10-CODEX-D-S1-R5-TARGET-DELTA` (the runtime-identity advice) | `c194f63b0032f1305783fdcc157b5f7919400ef4c286bbaec57634298d4f0284` | `e6f519d8172a319c308cbb0ec50afeb104aeebe73d359039d97edd291e4b9dc3` |

**The pilot profile** is the one proposed for the pilot driver committed at `9220cb3` (`research/cw5-pilot-driver/`). **D3** continues [week-1 D3](LOOM_PLAN12_WEEK1_DECISIONS_2026-10-09.md#d3-loom-must-derive-one-named-missing-link) and the [ten-day TD-Q2](LOOM_TEN_DAY_ROUND_DECISIONS_2026-10-10.md#td-q2-the-repair-summary-is-prepared-as-d3s-target).

**Routing (card 0103; operational, not owner authority).** The task numbers below come from Claude A's card 0103: Codex D's card 0140, Codex F's 0048 (R7), Codex A's A0187 (driver R3) and A0188 (the D3 plan). They identify who does the work next. They add nothing to the owner's selected words.

## H01. A store lane is added to the repository policy

**SOURCE — what changes.**
- Codex D drafts the lane entry and brief. The owner approves it, and it is installed.
- The lane covers S1, S2 and the later store slices.
- Routing: the draft is card 0140.

**SOURCE — what stays HELD.** The actual policy edit stays HELD until the owner approves the draft. This record installs nothing. Until the lane is installed, the S1 store patch still cannot be committed, as the question says.

## S1 EA-1. The store operations get a private store family

**SOURCE — what changes.**
- This is option (d). In F0045's words, it gives “an actual private P0 operation/program universe, preserving the complete old production EA-1 pair.”
- The store operations get their own private family plus a new private runtime identity.
- Ordinary programs stay byte-for-byte unchanged. Programs that use the store get a clear refusal: F0045 says that “The ordinary gate returns `PrivateP0ProductionGateError` after successful binding and before Cat elaboration.”
- **INFERENCE:** the new private runtime identity is D0138's advice, a “successor RuntimeAbiIdentity selected only on the private P0 route”.
- Routing: Codex F's 0048 implements it as S1 R7.

**SOURCE — what stays HELD.** S1's commit stays HELD: it still needs the H01 lane installed and its reviews. No implementation is accepted by this record.

## Pilot profile. 60 s per run and 5 s per checker call, for development runs only

**SOURCE — what changes.**
- The pilot driver's development runs may use “60 s per development run and 5 s per checker call”.
- The checker deadline is checked when the checker returns, with no kill watchdog.
- Physical costs are recorded as 'not observed'.
- Claude B runs the static-qualification development traces. Routing: after driver R3, A0187.

**SOURCE — what stays HELD.** The approval covers development runs only: “no held-out cases, no performance claims”. D5's numbers and any profile field the approval does not cover stay HELD.

## D3. One bounded, costed paper plan is commissioned

**SOURCE — what changes.**
- One paper plan is commissioned, with an independent review and a full cost.
- Its checkpoints are Oct 22 and 26, under the Oct 29 'cap it, else re-date' rule from the [ten-day record](LOOM_TEN_DAY_ROUND_DECISIONS_2026-10-10.md#october-29-cap-it-else-re-date).
- It never runs at the pilot's expense.
- Routing: A0188.

**SOURCE — what stays HELD.** Any D3 implementation stays HELD. The plan is paper only.

## What these decisions do not change

- **No policy edit is installed.** The store lane waits for the owner's approval of the draft.
- **No S1 commit is authorized.** S1 still needs the lane and its reviews.
- **No held-out case, performance claim or public result.**
- **No code, compiler semantics, contract, pin, limit, acceptance threshold, phase or cutover changes.** Earlier records keep their bytes.
- **All proposed controls stay NOT RUN.**

## Pointers and index

**SOURCE — edits in this change.** This record is the only file in the change; no pointer is added (card 0103). No index entry is added: the [roadmaps README](README.md) lists no dated decision records.

## Verification boundary

| Proposed control / action | Status |
| --- | --- |
| Independent faithfulness review of this record | NOT RUN |
| H01 lane draft (card 0140), owner approval and installation | NOT RUN |
| S1 R7 (Codex F 0048), its reviews and its commit | NOT RUN |
| Pilot driver R3 (A0187) and the static-qualification development traces | NOT RUN |
| D3 paper plan (A0188), its independent review and cost | NOT RUN |
| Any held-out case, performance claim, public demo, compiler change, cutover or phase advance | NOT RUN |

The writer's checks for this commit are recorded in its card-0103 handoff, not here. The owner record supplies the selected authority. Coordination state, routing cards, filenames and assistant-written question framing do not, beyond the exact options the owner selected.
