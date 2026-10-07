# Medium-term goal set — 2026-10-06

Status: owner-approved planning record. It adopts the three goals below and the measurement-first
start of G2. Nothing else is adopted: no limit, design, phase, acceptance or cutover change, and the
critical path keeps its order. Recorded by Claude B (repository writer) from card 0028.
2026-10-06: See the [development plan across three horizons](LOOM_DEVELOPMENT_PLAN_HORIZONS_2026-10-06.md) for current status and proposed next work.

## Owner record and bound inputs

The owner answered on 2026-10-06 at 22:14 UTC: "Ok those decision recomendations all look good …
Let's get cooking". The record is in Claude A's session log, lines 33553 (the question) and 33556
(the answer):

- line 33553, raw-line SHA-256 `afe8f6b7bc133d2f9b6ae9c40fc5d13b146df8eb15b17f5aead701d0814c5d54`;
- line 33556, raw-line SHA-256 `887b04df065d1777c31fbe1182c607d68afd861ea23aad8cf7608b8c950d76e3`;
- byte copy `_relay\inputs\owner-record-2026-10-06-claude-a-lines-33553-33556.jsonl`,
  `d3c5d81a18fb8909b2e381b1ae3faf84387dd467c95763deca8757eab733a5ea`.

The packages are under `C:\Users\grego\.codex\reviews\`:

| Package | HANDOFF SHA-256 | OUTPUT_BINDINGS SHA-256 |
| --- | --- | --- |
| `2026-10-06-CLAUDE-A-PLAN-RECOMMENDATION-IDEA-REVIEWS` | `5b7a3b65e8990c6ba9a1dd4f3ccc24b89862d287d668fec99e1e4d20a9d40ed2` | `65c906046872a795ea43d71f784e59598a0faf2e287afcb6b27f0694877e4624` |
| `2026-10-06-CODEX-D-CHECK-PLAN-RECOMMENDATION` (SOUND WITH NOTES) | `327d0909753191bad7e4dede51b6cc187c088a7c7c7f0150437df19b4556acaf` | `38dfda53733bbef6a37b708b350c23433b2bf8f3a93a8dd6818a57d27733ebd0` |

This record uses Codex D's corrected framing (`FINDINGS.md`, D65-F1..F6).

## The goals

**G1. The real execution path.** This is the existing critical path, unchanged in order:

- I3-E switch, then UL, then TARGET;
- then O0, then NATIVE, then INTEGRATION;
- then Foundation.

Its exit is W1-INTEGRATION for the Foundation subset, as the registry defines it. S1-S3 below feed
it. S2's Medium native SumDropGlue fatal-witness and report omission becomes a bounded repair
proposal with owning controls. No runtime failure has been shown.

**G2. Realistic programs compile.** G2 starts with attribution and calibration only (S4), with no
limit change and no reopening of the parked large routes (M-LR-CAPACITY).

The observed brackets are from EXP-65536-01. They hold for the EffectAudit prefix only, stopping at
UsageLinearityAudit:

| Program | Outcome |
| --- | --- |
| One realistic demo copy (20 functions) | Clears |
| Two copies (40 functions) | Refused by the budget labelled "EA-4-C 8388608" |
| Four copies (80 functions) | Stopped by the observer; completion unknown |
| 135 trivial functions | Clear |
| 142 trivial functions | Refused by the source-transport meter |

- The 65,536 ceiling did not bind in these observations. That does not show it binds no workload.
- Quadratic growth and identity amplification are **hypotheses** to test.
- The target size is an owner choice. Repairs or limits are selected from the measurements; G2 does
  not require removing every superlinear term.

**G3. LoomLab ready on day one.** This means a peer-reviewed paper specification, plus a paper
algorithm, data and size plan. It has an explicit semantic profile: the installed profile, unless
the owner separately selects another. It maps E1/E2/E3/E8 and only the refinements that apply. It
does not promise a written program before the supported path exists, nor an immediate executed
result.

2026-10-07: The [LoomLab demo deferral](LOOM_LOOMLAB_DEMO_DEFERRAL_2026-10-07.md) supersedes G3's day-one public-demo timing; retained paper work and the no-early-loop boundary remain, with the tile game internal only after the checked path.

## Retained and optional

- **The existing no-early-LoomLab-loop boundary is retained:** defer LoomLab code and prioritize
  compiler prerequisites.
- **The third Dot paste is optional** comparative input.

## Short-term items

| # | Item | Owner |
| --- | --- | --- |
| S1 | Foundation cross-walk and candidate P09/P10 subjects. The owner picks the subjects | Codex D |
| S2 | Conformance checks of existing code. T04/T05 and T01 are delivered (Codex C, `596ecdc9…`); the SumDropGlue repair is with Claude D (card 0008). T09 is not yet run | Codex C (delivered); Codex D (T09) |
| S3 | Branch-fact optimizer census. Delivered: no escape found in the reviewed scope, and a contract is needed only if a pass starts consuming branch facts | Codex D |
| S4 | Capacity attribution in an isolated build, evidence only; then the account | Claude B, then Codex B |
| S5 | LoomLab first-instrument paper spec addendum | Codex A (author), then a Codex D peer review |
| S6 | A bounded refresh of the status page's stale lane and role portions. Its history and held overlays are preserved | Claude D, a reviewer, then Claude B |

## Non-claims

- No capacity, size or LoomLab-fit claim.
- No acceptance of C9 (D3, U1's local half and K1c stay OPEN) or of I3-E.
- No clearance of Slice 4 entry.
- No resumption of HS-NEXT-01: its two scope questions still need answers.
- Agreement across the reviewed reports shares lineage. It supports prioritization, not proof.
