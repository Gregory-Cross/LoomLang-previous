# A0 bounded guarded-match lowering — 2026-10-01

Implemented and verified at the selected current-behavior scope. Independent
local source/evidence review found no remaining blocker; Claude B's final patch
review now independently concurs on final inventory
`2205b9be060b2c118db218a29fef2e3f4713ce38caec15a50a69dd281a575ff6`.
Its no-blocking finding is recorded separately from owner acceptance. Guard-profile
adoption, production execution and unrestricted capacity remain unclaimed.

Native subject: `552ee050f84de29899eaf625199ee083344eec8df8b823918a0ad82ddd5ac5e0`. Local evidence, immutable source,
inventories and exact commands are in
`C:/Users/grego/.codex/reviews/2026-10-01-A0-GUARDED-MATCH/`.
The final inventory additionally binds this audit and the updated roadmap;
those documentary changes do not receive a fictional native rerun.

## Change and exact scope

`if{eq,if{g,b,F},F}` becomes `if{if{eq,g,FALSE},b,F}` only for an
i64 literal, scalar-intrinsic/atom guard, immediately following literal arm and
proven module-wide numeral hygiene. FALSE is the existing intrinsic `Neq(p,p)`
with two fresh literal operands. Binding and elaboration expose their existing
intrinsic mapping helpers crate-locally; no primitive or grammar is added.

The original plan missed names manufactured by desugaring a match inside a
binder slot. The implementation conservatively leaves uncertain names,
parameter syntax and transformable heads on the predecessor path. Direct and
desugared numeral binders, malformed/out-of-range/string literals, non-scalar
guards, shared/cyclic guard graphs and wildcard successors have controls.
Existing source-root authority is preserved through actual source admission.

Each rewritten arm adds four surface nodes because the surface graph already
shared F. Binding's expanded trees shrink. No universal byte/work/peak or
admission-monotonicity claim follows. Scrutinee reevaluation, binder leakage,
unsupported guard-profile adoption and general Case lowering remain separate.

## Current-source evidence

All **24 selected tests pass** on one final executable. The selected modules
are HIR, new backend controls, existing EI80 transport controls and five
adjoining EI80 backend/production controls. Exact enumeration is in
`run-02/selection.json`; zero/missing selections are errors.

- **25 source/population observations**: guarded and unguarded ladders 1–9,
  two Let subjects, recursive tail fallback and residual wildcard pairs 1–4.
  Each independently acquired textual subject reaches TypedTransportChecked.
- **15 explicit execution cases**, each checked against a source-level oracle
  by the existing LIR interpreter and native JIT. These cover skipped/false/true/
  failing guards, overflow before guard failure, dead/reached fallback, Bool
  atom guards and recursive tail fallback. Cleanup and failure-output custody
  checks pass. Execution uses only the established cfg(test) backend route.
- The scalar production subject reaches UsageLinearityAuditUnavailable with
  completed effect audit retained. The recursive subject retains the earlier
  EffectAudit.CallableResolution IterateCaptureStateMismatch boundary below.
- Let-use observations: LU-1's diagnostic y uses fall 5→3, and its actual
  source retains one generated binding with three uses. LU-2 retains one
  generated binding with one use. The recursive source retains its actual
  SaturatedUnaryIterate realization, one Iterate and one source tail transfer.
- Structural predecessor comparisons use the retained old construction with
  test-only S4 suppression, explicitly parse-only. They are not independent
  predecessor execution or old canonical-identity equality.

| Guarded arms | Predecessor bound / MonoCat | Successor bound / MonoCat | Successor actual source |
|---|---:|---:|---|
| 6 | 763 / 887 | 94 / 109 | TypedTransportChecked |
| 7 | 1,531 / 1,783 | 109 / 127 | TypedTransportChecked |
| 8 | 3,067 / 3,575 | 124 / 145 | TypedTransportChecked |
| 9 | 6,139 / 7,159 | 139 / 163 | TypedTransportChecked |

The source-bound predecessor diagnostics refused guarded 7–9 at transport;
unguarded companions remain unchanged. Alternating guarded wildcard successors
remain out of scope and retain their predecessor populations. No general
exponential-growth repair or unrestricted pipeline completion is claimed.

## Reproduced predecessor limitation, not a waived regression

Initial run-01 passed 22 tests and failed the new aggregate runtime test only
after all 15 execution cases succeeded: its recursive production assertion
incorrectly expected UsageLinearity. A separate fresh build used unchanged EI84
production Rust plus the identical runtime harness. It reproduced the same
15 outcomes, scalar UsageLinearity stop and recursive error:

`EffectAudit / CallableResolution: Iterate capture prefix or evolving-state authority is inconsistent`.

Both original failed runs remain failed. The final test requires that exact
earlier variant/stage/message for the recursive subject, without altering
production code. Source reasoning points to Environment-bearing signatures
omitted from the legacy node-signature table consumed by Iterate validation;
the particular inner predicate was not instrumented. No hidden-environment
authority repair is included. See `PREDECESSOR_RECONCILIATION.json`.

## Verification and boundaries

Final build: GNU1.96.1, locked/offline, opt1/debug0, assertions and overflow
checks retained, 16 build jobs, timings and system-memory samples; tests serial
with 64MiB owning workers. Build elapsed **223.9s**; peak sampled memory
load **86%**. Configured sustained physical/commit
warnings: **False/False**.
These observations are not controlled speedup or absence-of-paging claims.

Scoped formatting/whitespace and source/HEAD/index/Cargo.lock preservation are
recorded in final checks. Broad all-targets/all-features suites, 512KiB lifecycle,
Verus/Kani, new full V4/V5 comparison, and predecessor/successor complete EA/ES
equality are **NOT RUN**. Runtime outcomes and actual production boundaries
are distinct from those omitted proofs. Existing historical nonpasses remain.

No N1 cap/index/account change, C2/O1 closure, C3 guarantee, I3-E advancement,
commit, push, public publication or review ZIP occurs in this increment.

## Completed local review and separate continuation

Claude B's `2026-10-01-CLAUDE-B-A0-PATCH-REVIEW/` independently checks all
988 final files, the seven-path Rust delta, native-source correspondence and
24/24 result. It agrees that the tightened census closes both desugaring-created
name routes missed by its original plan. No blocking A0 finding remains.

R1's conservative limitation remains documented: any non-Atom/non-HIR structure
head disables the rewrite module-wide, including unrelated lambda-headed calls.
It is not narrowed in this increment. R2 cannot directly match the innermost
typed error because the production wrapper erases it to text; the later countdown
control matches the structured outer/inner stages and the exact typed variant's
Display detail. R3's omitted formatting check is now supplied: both visibility-only
files pass `rustfmt --check`. R4's optional nested runtime and full EA/ES equality
controls remain NOT RUN.

The requested plain-countdown check now confirms the same production refusal
without match. [F-PRE is tracked separately](LOOM_F_PRE_UNARY_ITERATE_2026-10-01.md)
on the Foundation path. Its diagnostic and the [N1 repair](LOOM_N1_DENSE_TRANSPORT_CENSUS_2026-10-01.md)
do not retroactively change A0's source or execution inventory.
