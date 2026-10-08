# G2 indexed scheduler decision record, 2026-10-07

**SOURCE:** the owner approved the bounded indexed dependency-first scheduler on
October 7, 2026, at 22:37:51 CT (2026-10-08T03:37:51.182Z). This dated record
preserves that decision separately from the earlier numerical G2 decision.
**PROPOSED:** the implementation and verification obligations below remain pending;
this documentary postimage records no native result or implementation acceptance.

## 1. Exact owner question and answer

SOURCE: copied session record:
`C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-10-07-g2-indexed-scheduler-approval.jsonl`.
File SHA-256: `4fe1f8157b5eb53496497deb485a821ce04800f45f51fd3ded4eb37cfe766420`.

| Role | Original Claude A session line | Raw-line SHA-256, excluding line terminator |
| --- | ---: | --- |
| Question, context | 46475 | `27d442d2964eb65393dd360e9208c13f5a8075127b1cdaee0bb6104017c405c4` |
| Owner answer, authority | 46476 | `83bc3e6c071392019671ae73c4c65e5248c02f72208b1bcb4ec2d8d681e22ac4` |

Exact question:

> Approve replacing the effect-audit scheduler's repeated scans with Codex A's exact dependency-first scheduler? The schedule and authority bytes stay the same; work done, scratch memory, which limit trips first and some work-count bytes change and get re-measured. Approval covers Claude C's patch, its review, and Claude B's build and measurements. It is not a cutover or a limit change.

Exact answer:

> Approve (Recommended)

The selected option's exact description was:

> Claude C writes the patch with Codex C's three test notes and Codex B's counting note, peers review it, and Claude B builds, measures K = 6 to 10, and commits only if every control passes.

SOURCE: the copied answer's parent UUID matches the question. The raw owner answer
supplies authority. The coordinator's card digest supplies routing only. This
record does not substitute the specification's longer proposed wording for the
actual question the owner answered.

## 2. Reviewed selection

SOURCE: the specification's `AUTHOR_AND_DECISION.md` selects a local indexed
scheduler instead of repeated readiness scans. The exact ready minimum is taken
after every emission. Successful completed-behavior schedule and authority bytes
are preserved within each encoding profile; actual work, scratch storage, refusal
order and work-bearing readiness observations can change. The
[account addendum](../compiler/EFFECT_AUDIT_INDEXED_CONDENSATION_ACCOUNT_ADDENDUM_2026-10-07.md)
records the algorithm, operation prices, storage horizons and required controls.

SOURCE: independent reviews of that specification were **SOUND WITH NOTES**, with
three Low source/equivalence notes and one Low accounting note. They were paper
reviews, not reviews of a compiled implementation. All package names below are
external review IDs, not repository paths or new authority routes:

| Package | HANDOFF SHA-256 | OUTPUT_BINDINGS SHA-256 |
| --- | --- | --- |
| `2026-10-07-CODEX-A-G2-INDEXED-SCHEDULER-SPEC` | `5f48ace39345a6491d10279bffed26cbd74a237d94eb61f0f96bdafcd2e857ee` | `f383450aa8d0e86d8f0db92995be2fa91084713dd8860960036362d098b86b9e` |
| `2026-10-07-CODEX-C-REVIEW-G2-INDEXED-SCHEDULER-SPEC` | `5e740089cad6b492fe352a59c6bf53f98fba59785f12d5526792534c269f5de8` | `ca9ae25a2400254bab61bcb7dbe7c5a819e1e5b8f2157985ef7ffd532418851a` |
| `2026-10-07-CODEX-B-REVIEW-G2-INDEXED-SCHEDULER-SPEC` | `25600de9a7a3a70d2a2d3c4fc5bb1842bbc71f89d41a0262f94087dbe2070517` | `3e327abaf9c316fba16e3b636f5f043ee5b26660b8f5f082f56b2e387b89841a` |

PROPOSED: carry the notes into the writer's exact verification profile:

- C119-1: assert deterministic rank-sort/CSR/heap traces and one work-buffer
  reservation across sort, cursor and ready-heap uses.
- C119-2: reach comparator semantic/backend failures in the actual local sorter
  and a denied fallible push; preserve the precise error and accepted prefix.
- C119-3: resolve full readiness/per-stage assertion placement. Select suitable
  existing publication-child tests, or obtain a separately reviewed, named
  test-only scope extension before new child-test/accessor edits.
- B96-1: add independently counted physical setup prefixes to cumulative
  combined/cleanup/live ceilings. A fresh local window does not reset them.

SOURCE/PROPOSED: also retain C119's informational source and custody clarifications:
private publication independently invokes the shared kernel; private readiness has
typed work fields, not a final-readiness encoder; native failure drops the owner,
while private B returns its immediate predecessor and spent budget. The addendum
names the exact native readiness trailer exceptions. There is no blanket claim
that every serialized or typed field remains equal.

## 3. Bounded implementation and evidence scope

PROPOSED: Claude C authors the exact-preimage outside patch. Codex C independently
reviews source/equivalence and these decision documents; Codex B independently
reviews accounting. Claude B is the sole repository writer/builder and applies the
reviewed patch, runs the targeted profile and commits only with passing required
controls and completed review dispositions. A paper verdict or the author's own
tests do not replace those implementation/evidence reviews.

The reviewed Rust envelope is:

1. `src/compiler/effect_resolution/completed_behavior.rs`: private scheduler,
   rank-sort and heap helpers; replace only the predecessor scheduling block
   at lines 1107-1160 of the bound source and retain its checkpoint/emission.
2. `src/compiler/effect_resolution/completed_behavior/scheduler_tests.rs`:
   new test-only exact predecessor oracle, schedule/byte/trace/resource controls.
3. `src/compiler/effect_resolution/effect_endpoint/propagation/applicability/finalization/behavior/tests.rs`:
   native owning parity, resource, custody and lifecycle controls.
4. `src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i3c_behavior_tests.rs`:
   private owning/window/refusal/retry and complete-byte controls.

Required changes outside that envelope need a named, reviewed scope revision.
C119-3 is an explicit potential test-access issue, not permission to modify
publication production APIs or its encoder. The account and this decision are the
two new documentary files. `docs/roadmaps/LOOM_NEAR_TERM_EXECUTION_STATUS.md`
is held and unchanged by this documentation patch; its disposition update follows
native verification.

PROPOSED targeted verification, all **NOT RUN by this documentary work**:

- Rebind the current source, exact input paths/UTF-8 widths, active default tables,
  lockfile/compiler/profile, dirty/index preservation scope and executable. The
  reviewed scheduler/caller/contract inputs at `55c23b6` match the specification's
  `551e772` subject; unrelated current source is not retrospectively reviewed.
- Enumerate nonzero selected GSI and owning regression tests. Compare complete
  old/new authority bytes within each profile, independently check changed work
  and readiness fields, preserve the cross-route operational comparison, and
  reach exact/one-short boundaries with independently counted prefixes. Include
  new shared-kernel 512 KiB lifecycle controls.
- Measure the actual K-copy G2 subjects using unchanged defaults. Interpret the
  approval's K=6..10 inclusively: K=6,7,8,9,10. Retain the specification's K=1,2,4
  small controls as well. Bind exact selections; retain full counter/window,
  requested-live, OS-memory and elapsed-time observations and the first refusal.
- Preserve the known historical K10 SccWork refusal as historical. A successor
  K10 pass or different refusal must be measured. If previously passing K6/K9
  now refuses under unchanged defaults, retain the result and stop the claim;
  this approval does not authorize an additional raise or a weakened control.
- Use one isolated native build at a time, the existing GNU baseline/profile,
  serial evidence-sensitive tests and recorded jobs/memory/commit headroom.
  Broad all-targets/all-features suites are not selected without a concrete
  warranted interaction. No native test or build is run by this document patch.

## 4. Preserved boundaries and history

SOURCE/PROPOSED: the earlier numerical G2 decision/addendum and pinned EA-3P/EA-4
contracts remain byte-identical. The scheduler account is authorized separately;
it does not reinterpret their historical results as tests of this successor.

No limit, resource-index, identity grammar, public signature, source/edge population,
capture rule, C4 admission/census/reservation contract or Cargo dependency changes.
No persistent rank cache, borrowed independent result, omitted reconstruction,
collision-check shortcut, accounting transfer/refund or publication bypass.
No I3-E cutover, UsageLinearity opening, Foundation completion, SRE/compiler
integration, LoomLab implementation, controller fabrication or parked large-route
completion. Historical G2/K10, EI53 and other nonpasses keep their source bindings.

INFERENCE: fewer readiness scans can reduce scheduling work, while local scratch
and small-case work can increase. This approval is not a promise of wall-time
speedup, equal admission at every custom limit or whole-route capacity. The writer's
new source-bound observations and independent reviews decide the implementation's
bounded disposition. Required native measurements remain pending here.
