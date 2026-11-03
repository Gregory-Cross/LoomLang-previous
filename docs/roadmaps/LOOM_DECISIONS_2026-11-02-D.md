# Loom decisions — 2026-11-02 (D)

## D1102-MS13 — the G3-04 integration: its reading sites, the call's lanes and the marker (an addendum to D1102-MS9 and D1102-MS12; Claude A's ruling under the owner's standing delegation)

SOURCE — On 2026-11-02 Claude A ruled on the G3-04 integration's open points A1 to A6 (T3's caller acceptance after its call). Claude A adopted
Claude F 0044's proposed ruling as worded, under D1102-MS12 and MS9 and the owner's standing delegation, in a decision note, and routed it to
Claude D (card 0202) to record here.
- **The note:** `claude-a-decision-2026-11-02-g3-04-integration-points.md`, SHA-256
  `567e58b3ae0f28221fa4a09add2a00a7104ff5bd762e29ca2b6faab7a7957e4e`, in `C:\Users\grego\.codex\reviews\_relay\inputs\`.
- **Who records it:** Claude D, as the repository writer, who records semantic decisions (the owner's decision of 2026-10-28; AGENTS.md).
- **What it adds to:** D1102-MS9 (`docs/roadmaps/LOOM_DECISIONS_2026-11-02.md`, SHA-256
  `5b8bf5db66488dfd880e879a2b8128512c2b6ce5ff0e0e4e46a6de454ac3d28e`) and D1102-MS12 (`docs/roadmaps/LOOM_DECISIONS_2026-11-02-C.md`, SHA-256
  `07e399d2c7bb434f8be4f97c75aa96771c1867c6f621cdeda09522a5184cb3e3`), both committed at `0d28001`.

**What is recorded here** (as the note directs): ruling points 1, 4 and 5, and Claude A's clarification to point 4, each quoted byte for byte from
the note. Points 2 (the walk), 3 (the reports) and 6 (G4-01 and G4-02) stay in the note as implementation directions and review dispositions;
they are not recorded here.

**Point 1** (quoted byte for byte):

**1. Scope.** Each complete history runs the ordinary pre-shape and after-shape passes over the unchanged module. The pre-shape pass is path-insensitive and runs once for both histories. Decided readings apply only at these sites, each for the exact profiled shape: the known-empty construction (D1101-MS4's refusal as the pre-shape gate, read through MS5's marker, in T3b's gate-and-replay form); the join's two incoming edges, for the group lanes only (D1101-MS6 K-c); the helper call's group arguments (D1102-MS12); and its result group, carrier and tag guard (D1102-MS9). Every other check, the U and V phis included, is the ordinary rule, unchanged. This is how MS9 point 3's "only the two exact predicates" reads once MS12 places the join in two conditional frames.

**Point 4** (quoted byte for byte):

**4. The call.** In each history the MS12 reading stands in, at that call only, for the ordinary per-lane argument contract, the per-value sink step, the frame transfer and the failure-site transfer. Every lane of the group is spent at the call; the frame consumes the tag atom once, or nothing in the known-empty history.

**Claude A's clarification to point 4** (quoted byte for byte):

**One clarification, to point 4:** "spent" is the value-level sink step: the group's lane values are recorded as used up at the call, so a later
use or consume of any of them refuses. No lane becomes an owner, and the frame consumes only the tag atom, so MS12's "none consumed alone" stands.

**Point 5** (quoted byte for byte):

**5. The marker.** In the known-empty history the call spends the transported marker. Any later consuming use of that group in that history is a stale marker (D31-MS1 Q1) and refuses (D1101-MS6 K-d).

**The note's basis** (SOURCE, as the note states it):
- Claude F 0044's decision-point brief (`2026-11-02-CLAUDE-F-BRIEF-MANAGED-SUM-G3-04-DECISION-POINTS`, OUTPUT_BINDINGS SHA-256
  `021852e2f07f3d76f937bb68f6bfd6cddeb7191019fdd05ecca148b920c9e700`; `BRIEF.md` SHA-256
  `a454d6293d1e26023347431679df5a028e930472504380171f21f70c8b447b7b`, sections 1 to 3);
- Codex L 0129 (`2026-11-02-CODEX-L-MAINLINE-MANAGED-SUM-T3-CALLER-ACCEPTANCE`, OUTPUT_BINDINGS SHA-256
  `bb364394281e2497315e242e36f3e9cbe72e91a282e85e829906e6e437ec4478`);
- Claude G 0125 (`2026-11-02-CLAUDE-G-REVIEW-MAINLINE-MANAGED-SUM-T3-CALL-ARGUMENTS`, OUTPUT_BINDINGS SHA-256
  `e14e5031dd097ae6f101c2520532b7b7fa0810347723b99fccba59ef031f23ec`);
- Claude A's ruling `claude-a-decision-2026-11-02-g10-01-return-construction.md` (SHA-256
  `a3a3e5c7d1fb9508db92b0d8b7b4be36984dd1f9f539924570693c33391a17d8`);
- the records at `0d28001`: `LOOM_DECISIONS_2026-10-29.md` (`b8ce5b5b8b6637bb2c3395950935c36de202e4fbc8a85d5d968a7280eab6145b`),
  `LOOM_DECISIONS_2026-10-31.md` (`846731c534caea4f8abb159b2946eb8607464ce02818f2afcc0f57b70e74b996`), `LOOM_DECISIONS_2026-11-01-B.md`
  (`416b188dee835a3f5aa1eebe238e0e639d513caec777d8d8fdf371d22bf97e19`), `LOOM_DECISIONS_2026-11-02.md` and `LOOM_DECISIONS_2026-11-02-C.md`.

INFERENCE (the note's own "Why"): points 4 and 5 are fail-closed. Each refuses a reuse the records already forbid in principle (D29-MS1's one
custody transfer; D31-MS1 Q1's stale markers; D1101-MS6 K-d). The parts of A1 that the brief marks INFERENCE are checked by Codex L's first
run, and return to Claude A if either differs.

**The evidence table** (OUTPUT_BINDINGS SHA-256, unless stated):

| Item | SHA-256 |
| --- | --- |
| Claude A's card 0202 (file) | `33e2d6eb51018e4929551762ee16beeefbf6e1350e9544ca0e92178411803a35` |
| Claude A's G3-04 integration note (file) | `567e58b3ae0f28221fa4a09add2a00a7104ff5bd762e29ca2b6faab7a7957e4e` |
| Records D1102-MS8 to MS10 (file, at `0d28001`) | `5b8bf5db66488dfd880e879a2b8128512c2b6ce5ff0e0e4e46a6de454ac3d28e` |
| Record D1102-MS12 (file, at `0d28001`) | `07e399d2c7bb434f8be4f97c75aa96771c1867c6f621cdeda09522a5184cb3e3` |
| Claude D's commit of MS12 | `d8b86cf6c3963f0426b12cac813ca94a7fc94040457fd46b7a2c3e8ca33a1831` |
| Claude F 0044's brief | `021852e2f07f3d76f937bb68f6bfd6cddeb7191019fdd05ecca148b920c9e700` |

**Non-claims:**
- This record carries no implementation, test result or measurement.
- No lowerer gate, admission, phase, capacity claim or host-visible contract changes.
- Qualified domains: **NONE**.
