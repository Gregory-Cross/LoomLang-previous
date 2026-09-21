# EI38: invocation-local checked predecessor input reuse

Status: **proposal, not a production D change or capacity acceptance**.
The EI37 reviews support this investigation and build-isolation correction;
both explicitly lacked EI37's source delta/execution receipts. They are not
independent acceptance of EI37. Preserve EI36, EntryV1, EI33 and EI22 at their
accepted scopes. Sparse publication remains parked, all limits stay unchanged,
and no Open admission, early Blocked return, public V5 or UsageLinearity follows.

**Disposition: neither assessed candidate is sufficient as the standalone
capacity repair.** Root-only reuse fails a simple comparison lower bound. The
stronger four-replay boundary has a valid narrow reuse implication, but the
matched-tail account below still exceeds the unchanged ceiling. Do not reopen
D to implement it on a claim that it will complete this task. Retain the
factoring as a possible component of a separately selected, sufficient repair.

## Current-source applicability

Investigated input is EI37's 813-file inventory
`8d6e01330a24dd611afe5e5c040a1aad64d88123a51a0a2f52e919cda58c2858`.
Nine of the reviewers' ten selected retained EI36 files match current bytes.
The tenth, `i2p_private_candidate.rs`, adds only EI37's `cfg(test)` observation
of `frozen.native` before the existing D phase-exit diagnostic. Its inspected
production validation, Blocked and restoration paths are unchanged.
The incoming selective ZIP hashes to
`de4703385547e0174507b160090224e675df27e63c06d07de98301c0d8ca055e`.
It supplies retained-source checks, not an EI37 execution or new acceptance.

In the source map below, **D** is
`src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs`;
**P** is its `i2b_prospective_topology/i2p_private_candidate.rs` child.
N denotes D's `derive_native_with_order_selected_observed`; V denotes D's
`independently_validate_native_i2b_d_selected_observed`. These are function
abbreviations, not new representations or compiler phases.

## Reuse implication and coverage

Three different facts must remain distinct:

- **Integrity:** `StableCanonicalIdentityV1::validate_observed` proves the
  digest matches the selected domain and complete stored bytes. Its charge is
  domain length plus stored-byte length. It proves no typed-field correspondence.
- **Mode:** `initializer_entry.rs`'s root envelope first requires the selected
  Baseline/EntryV1 variant. Integrity alone cannot authorize a different mode.
- **Context:** successful predecessor checking establishes its specific
  module/input relationships, under P's existing authentication of the I1
  semantic/owner maps. It is not an arbitrary-map authentication service.

| Earlier completed check on original inputs | Exact reusable conclusion | Later repetition | Responsibilities retained |
| --- | --- | --- | --- |
| N entry's three root checks | These exact shadow/subject/meet roots have the required mode and valid digest | Same N's late predecessor root checks | Every contextual predicate, session action and owning construction |
| V's predecessor construction, then complete predecessor comparison | The stored original roots passed, under this exact mode | Reverse N entry and its late predecessor root checks | Initializer-profile/spec agreement; fresh native output and full comparison |
| That same completed V prefix | Traversal and ordinary replay reconstruct; actual local protocol bindings are valid against the supplied authenticated shadow; subject and meet reconstructions agree | Four replay-check calls inside reverse N's predecessor builder | Initializer check, shadow remint/equality, cross-root comparisons, all D local charges, session collision work and fresh owning predecessor |

The last row names exactly these four existing calls inside
`derive_predecessor_bundle_selected_observed`:

```text
i2b_candidate_origin::independently_reconstruct_native_origin_replay_observed
i2b_candidate_origin::independently_reconstruct_native_ordinary_origin_replay_observed
i2b_subject_requirement::independently_reconstruct_subject_requirements_selected_observed
independently_reconstruct_native_candidate_protocol_meets_selected_observed
```

Each receives immutable contextual inputs and the shared observer, but not N's
`I1Session` or D budget. Its internal reconstruction uses its own local state.
Its completed checking conclusion can be reused on those exact inputs without
claiming a successful mint in N's distinct session. No other checking call is
silently covered by this list.

V's early builder receives `&predecessor.shadow`, `&predecessor.traversal`,
`&predecessor.ordinary`, `&predecessor.subjects` and `&predecessor.meets` from
the stored native. Reverse N later receives those **same original borrows**.
The temporary reconstructed predecessor is dropped before replay and should
remain dropped. The implication depends on the earlier successful prefix,
not V's eventual success: reverse N is itself necessary for V to finish.

Origin invocation `PartialEq` intentionally omits `local_protocol`.
The earlier origin validators also check that actual coordinate against the
shadow's semantic map. Keep the originals and constructor's exact clones;
equal native values, roots or shapes alone are not this local-binding proof.

## Assessed stronger consumer boundary (not selected for implementation)

The stronger candidate is deliberately limited to the four named replay checks
plus repeated mode/integrity conclusions in **V's reverse N path**. Do not
replace the whole predecessor builder or expand into a general cache.

Use a private borrowed `CheckedPredecessorInputs<'a>` (name illustrative)
containing the exact module, selected mode and five input references. Its
construction is confined to V's successful predecessor-check-and-comparison
prefix. Return no view on interruption or mismatch. The checked reverse
consumer gets inputs and mode from that view, not a marker plus separately
supplied fields. Keep it invocation-local and non-exported; no serialization,
cross-invocation reuse, public constructor, unchecked flag or semantic mutation.

General entry remains fully checked. Factor private checked/ordinary paths so
the already established input predicates are separable from the common fresh
construction work. The ordinary N path still checks its own inputs; its local
entry-to-predecessor root duplication can remain to keep this successor narrow.
The checked reverse path retains:

1. Profile/spec consistency and freshly derived profiles, behavior, graph, SCC,
   blockers, indexes, readiness and terminal native identity, in reverse order.
2. Initializer-entry validation, canonical shadow payload generation, shadow
   remint and whole-root comparison. Retain all D family charges, count/overflow
   checks and cross-root equality checks even when their predicates overlap.
3. N's own collision-index registration and local I1/D limits, predecessor
   payload generation/mint, retained-record/byte charges and independently
   owning clones. Never clone V's temporary predecessor instead.
4. Full fresh-native equality, reconstruction witness/report, outer complete
   report and V4 comparisons, and all terminal identity validations.

In particular, V's successful shadow mint does not cover N's session, which
already contains profile/behavior/graph/SCC identities. `I1Session::mint_with_meter`
still must check collisions against that history. No change to that kernel,
canonical grammar, identity domain or local result accounting is proposed.
Whole-invocation observer work decreases only where real repeated work no longer
executes; no refund, counter reset or discounted accounting for executed work.

## Actual capacity endpoint and remaining suffix

EI37's native result is Blocked. The objective is the complete, correctly bound
`BlockedSource` artifact with exact source restoration under unchanged limits,
**not Prepared**. The diagnostic recorded one blocker-vector entry, but retained
only its kind. The successor must compare complete records, occurrence/dependency
bindings and multiplicities, not a set of kind names.

After the denied reverse-entry check, the required path still includes reverse
native construction and full comparison; D's witness-family construction and
reconstruction report; the outer complete report comparison, V4 correspondence
and terminal identities. P then drops the observer, compares its independent
census with the accumulated meter, reclaims that same meter, and calls
`prepare_authority_without_source`. The Blocked arm moves the complete existing
core, eligibility profile, blockers, identity, adjuncts, reconstruction and V4
report into its sealed failure. Common code restores the original topology and
typed source. None of these steps can be skipped merely because a blocker is known.

P's Eligible-only exact/behavior/binding/index/readiness witness and commit
preparation path is **not** part of this Blocked suffix. D's reconstruction
witness is still required. Do not confuse those two witness stages.

The denied read of 441,189 was never charged. Recorded source bytes are
133,927,164 against 134,217,728, leaving 290,564. Removing the denied call alone
leaves that same allowance, not 731,753. Report separately: removed completed
prefix charges, avoided current request, and conditional unreached suffix work.
An immediate shortfall of 150,625 is not an end-to-end completion bound.

### Measured groups and cost decision

The corrected instrumentation copy preserves the original fixture path as well
as bytes and source context. Both selected tests pass: the unchanged paired
EI37 denial test reproduces the full terminal counter vector and restoration;
the fixed eight-case corpus retains `forward_call`, composition and scalar
preparation, the exact `make_adder` resource failure and three earlier negatives.
This is preservation evidence for instrumentation, not a reuse implementation.

The three root reads are 82,807 (shadow), 177,688 (subjects) and 441,189 (meets):
group **G = 701,684**, with first-two partial group **H = 260,495**. Each of four
completed contextual replay groups has the same measured source-byte delta
**C = 8,539,354**. Its other nonoverlapping deltas are 6,318,967 canonical output,
1,322 source records, 145 ordering, 2,060 reconstruction and 14,861,848 aggregate
work. Its peak counter does not rise; that is not evidence of zero temporary
storage or a promise that later peak limits cannot fail.

| Candidate | Removed executed prefix | Avoided current/unreached reads | Total conditional saving |
| --- | ---: | ---: | ---: |
| Root-only, including N's own duplicate and both V reverse entries | `3G + H = 2,365,547` | `441,189 + G = 1,142,873` | 3,508,420 |
| Stronger, only the two V reverse paths; keep ordinary N unchanged | `2G + H + C = 10,203,217` | `441,189 + G + C = 9,682,227` | 19,885,444 |

These are source-byte charges, not physical bytes or elapsed-time savings. The
first denied request is in the second reverse N's entry group. The first reverse
N completed earlier in the same invocation. Four contextual groups completed:
ordinary N, first V prefix, its reverse N, second V prefix. Only the reverse N
groups are omitted by the stronger candidate; its second such group is unreached.
No overlapping interval is added twice.

Root-only would leave **2,656,111** at the original denial point. The retained
stored native's complete comparison bound is **6,099,675**; `precharge_structural_equality`
requires at least that much regardless of the fresh operand. It already exceeds
that allowance by **3,443,564**, even ignoring every other retained suffix cost.
Future omitted checks do not refund work and cannot increase this allowance.

The stronger candidate also has a concrete adverse capacity account:

```text
Earlier reverse-N entry:                    65,967,047
Completed D / P source-validation entry:   105,358,921
Observed earlier reverse-through-V4 tail:   39,391,874
Later reverse-N entry:                    133,666,669
Conditional unchanged-tail endpoint floor:173,058,543
Minus stronger total saving:              19,885,444
Conditional stronger endpoint floor:     153,173,099
Excess over unchanged 134,217,728 limit:    18,955,371
```

This last calculation is a **source-backed conditional lower bound**, not an
executed continuation, precise final total or accepted proof certificate. Its
premises are explicit: both V calls consume the same immutable stored native,
module, EntryV1 mode and default limits; both start fresh local V sessions;
reverse N and V4 comparison also start their own sessions. The reused four
checks do not alter those sessions or D's local/result counters. Thus the common
successful reverse-N/remaining-V/V4 tail has the same logical charges apart from
the named omissions. The P census/peak/drop steps between completed D and phase
entry charge no source bytes. The outer wrapper adds complete report/V4-report
comparisons and terminal checks absent from that earlier tail, all nonnegative.
The cumulative observer can interrupt earlier; that cannot make a successful
completion cheaper. Changes to these premises require reassessment, not reuse
of this number. Even also omitting ordinary N's extra root group would save only
another 701,684 and not close this gap.

The exact remaining output/aggregate and peak endpoint is unexecuted. No claim
that another limit would admit the counterfactual follows. Source bytes alone
already rule out these two standalone routes under the stated preservation
conditions. The useful next decision is whether to investigate a broader,
specifically justified elimination of repeated whole-result work; it is **not**
permission to expand this input-view proposal silently, clone a stored answer,
raise limits or stop validation early. No production repair is selected here.

## Implementation discriminators and stopping condition

These are requirements for the selected successor, **not claims of executed
reuse tests in EI38**:

- Wrong mode and corrupt roots reject through the fully checked entrance before
  a view exists. A view for one mode cannot be combined with another mode.
- A valid digest paired with inconsistent typed meet fields must fail contextual
  reconstruction. Include an inconsistent local-protocol binding case; neither
  case should hit the generic capacity ceiling before the intended check.
- An interrupted prefix returns no checked view and never enters checked reverse
  construction. A successful view cannot accept another module or input bundle.
- On a smaller completing case, ordinary and checked reverse paths preserve full
  native/report results, local fields and semantic identities. Work counters
  reflect only actual removed checks; independently recensus the full result.
- A reverse-result corruption must still fail complete comparison. Keep the
  exact original-clone/local-protocol argument as well as that comparison.
- Run unchanged `forward_call`, `compose_order`, scalar and `make_adder` sources.
  Require exact restoration and named outcomes, including the full sealed
  Blocked records if reached. Do not weaken assertions to accept any later error.

If this factoring is later selected as part of a sufficient repair, reopen only
its named D private predecessor-input/reverse-entry responsibility. No unrelated optimization or additional
publication change follows. The implementation review must show actual final
counters for all categories and unchanged limit identities; capacity remains
unproved until the full intended endpoint executes. If another genuine limit
stops it, report that precise continuation rather than silently widening scope.

## Build isolation and evidence scope

The existing [build helper](../tooling/LOOM_MUTATION_BUILD_ISOLATION.md) now binds
every executable source subject to its target directory, including scratch and
counterfactual sources. It rejects incompatible or populated-unbound reuse
before launch and rechecks supplied source hashes afterward. This is protection
against accidental cache contamination, not inventory-completeness or binary
correctness proof. Historical invalid EI37 runs and corrected receipts remain.

Evidence is retained in the task's external `ei38/` directory: exact input and
preimages, both reviews, incoming ZIP, ten-file applicability checks, tooling
receipts and an instrumentation-only separate-source build. Compiler checks,
limits and outcomes are not changed by that instrumentation. No production Rust
edit, new Kani/Verus claim, full default/all-feature rerun, freeze or Git publication
is part of this proposal/tooling increment. EI37's 142 focused passes and EI36's
accepted full suites remain on their own source subjects, not this one.

The first isolated probe retained the scratch checkout's fixture path and
failed EI37's exact prefix assertion (133,938,180 instead of 133,927,164).
It is not evidence for the original file-identity subject. Pinning the original
fixture path, still checking its exact bytes, and building a fresh distinct
target corrected the probe; no assertion was relaxed. Keep the failed run and
both build/executable identities. The corrected copy has three test-only deltas:
two instrumentation files and that fixture-path pin. All repository Rust bytes
remain unchanged from EI37. Tooling controls pass 27 tests with one explicit
symlink-privilege skip in each of normal Python, `-O` and `-OO` (28 selected).
