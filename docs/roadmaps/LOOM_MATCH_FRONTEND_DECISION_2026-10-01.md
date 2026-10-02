# Match front-end correctness decisions — October 1, 2026

Codex A records the owner's H1/S1/T1 decisions from
[Claude A's exact-question relay](C:/Users/grego/.codex/reviews/2026-10-01-CLAUDE-A-MATCH-DECISION-RELAY/OWNER_DECISION.md),
SHA-256 `384950377fb9d41436b0ddd767f542da6e57cc6872183d55607c513f96263185`.
This is a dated supplement to the September 30 decisions, not an edit of that
record, a frozen contract, or the Foundation admission profile.

The reviewed design is Claude B's `FRONTEND_PACKAGE_R1.md` (`e5e741de74b88ab49e6f533d35e42ce40d0eff23b3774281cfbcc73f603bf4d2`),
read with Claude A's additive corrections (`edeeee765a82747089c862a9a6481599b6a82890605fa1be9a102870532dba0d`).
Codex C closed the two additive findings at paper scope in review
`110a81f417ebdec5ffc2e3aa9a11f583658c29e781bbc9979d4a18f3f4a52e74`.
Their predictions remain NOT RUN until the actual integrated subject executes.

## Owner selections

| Decision | Owner answer | Selected effect |
| --- | --- | --- |
| D-H | Fix the leak | H1: the binder of a guarded arm is visible in that arm's guard/body, and hidden while binding the later arms |
| D-S | Compute once | S1: evaluate an affected compound scrutinee once before arm evaluation, using the reviewed hidden temporary; retain the atom and single-reader-first-arm exemptions |
| D-S-T | Accept for now | T1: accept the specified temporary SaturatedUnaryIterate-to-CurriedStages change until the selected C6 representation work can remove the helper boundary |

H1 deliberately changes programs that relied on the leak: later names resolve
to their proper outer binding/function, or are refused when no binding exists.
Revealing a nested named lambda's self-call can change captures and realization.
H-NESTED-SELF and H-NESTED-SELF-F must record their actual stages separately;
neither the owner decision nor F-PRE automatically admits these programs.
H-6 remains the selected-root control.

S1 deliberately changes skipped or repeated scrutinee evaluation, including
the ordering of scrutinee and guard failures. First-arm selection and short
circuiting must otherwise follow the reviewed rule. Exemption tests must prove
their actual structural premise; no tail-recursion-specific exemption is added.

The T1 class requires a selected root whose **predecessor realization is already
SaturatedUnaryIterate**, with the current unary/saturated conditions and no
pre-existing tail Let. S then introduces an affected tail match. S-TCO-LET is
the exclusion control: CurriedStages before and after is not a lost loop.
Pin the actual transition with S-TCO-1 and adjoining controls. T3 remains
rejected. C6 is expected to restore the loop for this shape, but that future
claim needs its own implementation and evidence.

## Net populations and accounting

Price the transformation against the current C2/C3 implementation, not the
package's historical line numbers or an introduced-only helper count. One new
match temporary can remove multiple copies of the scrutinee and all generated
forms within those copies. Compare generated Lets, use rows, helpers, occurrence
associations and capture/realization changes as well as the sealed census.

Keep three lambda quantities separate: census entries, the sum of their parameter
counts, and actually emitted layer rows. S-POP-LET, S-POP-LAM, S-POP-LAM2 and
PRES-C2 must discriminate them. Recount actual layers whenever H/S changes a
realization; do not add independent H and S predictions as combined evidence.

Integration qualification from current source: `i2p_transport_acquisition::query`
names the parameter sum `census_lambda_layers`, while `layers` is the actual
`nested_closure_layers.len()`. Map each priced field to its producer. The name
alone does not authorize substituting the actual-layer delta for the parameter
sum. This record changes neither field nor an accounting rule.

## Codex A's scope and execution schedule

Select **D-RA = S3R** for the separate RES-ALT size repair: the fallback must
reach a literal test. It retains A0's stricter per-rewrite size argument. This
selection is separate from the owner's semantic choices and does not claim an
executed repair. S3G is not selected. Keep RES-ALT implementation outside the
first H1/S1 patch; its residual remains recorded until its own controls run.

The next bounded front-end work order is
[H1/S1 integration](C:/Users/grego/.codex/reviews/2026-10-01-CODEX-A-MATCH-REPAIR-WORK-ORDER/WORK_ORDER.md):
stage H1 first, then S1, retaining test-only predecessor configurations and
fresh combined controls. Codex A is the only live writer/builder. Codex C is
the independent patch/evidence reviewer; Claude B supplies design conformance.
C4 remains a parallel paper lane with Codex B as design reviewer.

No further semantic decision is needed for H1/S1/T1 at this scope. A new material
semantic/accounting conflict stops only the affected dependent change. Targeted
verification is the default; no automatic all-targets/all-features runs.
Preserve the production UsageLinearity cutoff, C6/C8/F-PRE limitations, source
custody, limits and historical evidence. General guards, constructor patterns,
Case, new Open/callback admission and phase advancement are not selected.

## Source binding and status

Entry HEAD is `7300e6a5e04a16c135a68ace284bb203735f22f1`. Binding, HIR transform,
categorical elaboration and TCO detector are byte-identical to `425187f`.
C2/C3 census and pricing consumers require the current-source mapping above.
This checkpoint records choices and the work order only: no front-end Rust
change, new native pass, review acceptance, gate completion or push is supplied.
