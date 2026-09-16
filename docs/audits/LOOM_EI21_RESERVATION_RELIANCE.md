# EI21 — bounded historical reservation reliance

Status: **the old reservation-sufficiency assertion must not be reused**.
This is an appended source finding, not a revocation or rewrite of R1-CLOSE,
CM acceptance, the selected corpus, or their historical command results.

The [EI20 counterexample](LOOM_EI20_REPLAY_AND_ACCOUNTING.md) establishes the
current private-entry lower bound `82 > S+72*S*S+8 = 81` at `S=1`.
It does not establish the complete peak, a physical-memory overrun, or an
overrun of the separate implementation admission ceiling `12_582_912`.

## Exact historical subjects inspected

The primary reopened both owner-bound archives, verified their whole SHA-256,
and checked each selected member against the archive's own manifest. External
`ei21/historical/{r1,cm}/selected.json` binds the retained source excerpts and
reports; `ei21/historical.py` reproduces this bounded extraction/check.

| Subject | Archive SHA-256 | Source inventory |
|---|---|---|
| R1-CLOSE | `05f57836d0ccbd3970d649a3cae8af7c6bdab2cd050e933647ebe111c2a6c215` | `4bc504f4c198b6f7ef4979f4b116d390186aa842d5c93305be590146db9af465` |
| Original CM completion | `041d7c257b8edbc16b38eda9bdb5fd07d82c05c35aed36ce4e40ff8a12446a17` | `81c25542441f9dac94a77a78962bb65cf8558c3298be310c07c02f38d935a452` |

Source references below are relative to the retained R1 `source/` tree, not
line numbers asserted for the current checkout. P denotes
`src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_private_candidate.rs`;
D is the parent `i2b_prospective_topology.rs`.

## Four reliance questions

1. **Same expression? Yes.** Archived P:3041–3086 describes three simultaneous
   generations and implements the same checked `S + 3*24*S*S + 8` reservation
   and independently reconstructed arithmetic. P:5299 authorizes it before
   deriving inputs. Agreement between the two calculations does not prove the
   expression covers actual ownership.
2. **Same private fixture domain? The inspected boundary includes empty input.**
   P:5496's `semantically_typed_fixture` materializes existing signature entries,
   validates evidence erasure and calls the real `validate_existing` boundary.
   `MonoCatModule::new` starts with empty definitions and tables except the
   callable table's required Pure effect. The archived validator's nonempty
   checks occur while iterating stored definitions/objects/reachable nodes;
   there is no nonempty-definition requirement. This is a source-level domain
   applicability finding, not a newly executed historical empty transaction or
   evidence of admission through ordinary textual source.
3. **Relevant overlap? Yes, in the source schedule.** P:4955 validates its
   retained frozen result. D:13177's reverse `derive_with_order_observed` creates
   a new native while the original stored result is still needed at the final
   whole-outcome comparison. That wrapper (D:12985) invokes native validation;
   D:12070 creates and retains a separate `replayed_native` through its equality
   with the new native. The three independently owning natives are therefore
   not three aliases. Archived P even retains its original input bundle until
   after validation; EI16's later earlier drop did not create this overlap.
4. **What did acceptance actually cover?** R1's archived `COMPLETION.md` closes
   a finite accumulated repair ledger, enumerates named tests and sampled
   chain/cycle admission brackets, and does not contain a source proof of this
   complete reservation inequality. Its source comment nevertheless asserts
   sufficiency for independent reconstruction. R1 acceptance cannot be used to
   turn that inherited assertion into a valid bound after the applicable
   counterexample. The original CM `REVIEW.md` expressly makes no capacity
   completion claim; the owner's CM record is production-V4-only and expressly
   excludes acceptance of private V5 preparation.

The CM archive also retains the same formula and private nested replay design.
That source inclusion is not an accepted CM obligation to prove private P's
reservation. It does not reopen the production V4 CM completion disposition.

## Reliance restriction and preserved authority

Do not cite R1-CLOSE, original CM completion, historical full-suite success,
the independently recomputed arithmetic, or sampled admission brackets as
evidence that `S+72*S*S+8` bounds every private P reached prefix. Any future
capacity/successor conclusion requiring that property must use the repaired,
source/schedule-bound argument and its own admission-impact disposition.

The accepted per-comparison accounting repairs, compatibility composition,
source restoration controls and finite test results retain their exact scopes.
Legacy manifest exit 1 and whole-checkpoint whitespace exit 2 retain their
distinct reviewed dispositions; neither becomes a passed command. The
[R1 owner record](LOOM_R1_CLOSE_OWNER_ACCEPTANCE_2026-09-12.md) and
[CM owner record](LOOM_CM_COMPLETION_ACCEPTANCE_2026-09-12.md) remain unchanged.

This review did not rebuild or execute either historical checkout and does not
claim a complete historical failure-path census. The current EI20 execution
is evidence for its own exact source; the historical conclusion above is based
on the archived expression, fixture boundary, source ownership schedule and
acceptance wording. No earlier worker is blamed from authorship guesses.
EI20's bounded provenance disposition remains separate from this reliance check.
