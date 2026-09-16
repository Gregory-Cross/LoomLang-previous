# EI30: compositional D-wrapper validator proposal

Status: selected for bounded implementation by the supplied follow-through
reviews and the owner's continuation instruction, with the local-binding proof
amendment below recorded before Rust edits. Patch verification and acceptance
remain separate. No new freeze, capacity completion or production authority.

## September 15 successor disposition

Reviews `51d1b7ca-6d6f-4a28-8fca-8e76002ce60c` and
`ee869a79-4dc0-41f7-9403-76937619aaea` select the narrow successor from archive
`7a0856a0084b9f532aa60396232990c3ec35e8da21e0b88225da770d7425b16c`.
Their correction is substantive: native Rust equality inherits two intentional
`local_protocol` omissions from nested origin-invocation equality. The displayed
implication and its dependency account below now use the actual constructor's
exact local-binding preservation as well as equality. This is not a change to
equality implementations, stable identities or accepted language semantics.

The selected deletion includes its operation-specific aggregate bound, overflow
and observation-interruption paths; no unused aggregate or fictitious charge
is retained. Add the scalar-only V4 report control and one ignored-coordinate
mutation that rejects through retained contextual validation; preserve consistent
renumbering and the historical/successor replay distinction. Proceed to the
patch and actual unchanged-workload continuation, not another proposal review.

## Decision in one paragraph

The retained independent native validator already constructs the same reverse
native result that the later whole-wrapper constructor would construct, compares
the complete native result, and independently seals its reconstruction witness.
The outer validator then compares that entire fresh report and an independently
computed terminal V4 report with the stored reports. Under the exact immutable
inputs and fresh local configurations identified below, successful V/T computation
transports across native equality together with constructor-preserved local
bindings. These checks therefore establish
all three fields of the later reverse wrapper without constructing it again.
Select removal of that extra cycle and its now-unused inputs/comparison, with
exhaustive field coverage and the explicit resource distinction below. Retain
the fresh native replay, complete report checks, terminal validations and P's
separate reconstruction. The corrected implication is now selected; the eventual
patch still requires its source-bound implementation review.

## Subject and authority

The 795-file starting inventory is
`2dae2a0c3702aa00c4217863fbd01c29ba5f297c19b2786b0116222e19d33d38`,
HEAD `45c48120f8128f2e8c82af5134616b0f1548538d`.
The supplied reviews are `a77c07ee-42bf-43ce-8115-3d7ca15f67bf` and
`e33f8272-4fb6-4721-a007-8a482e8973b0`. Their eight selected source/contract
files were independently matched to current bytes and to accepted EI28 archive
`f370e60a064f04844ee04442303a992dd73dda1b156247306bdaec3ba4f7d9b6`.
This is artifact verification, not a rerun of their inspection or EI29's probe.

Source labels below denote these exact files; line numbers refer to their
unchanged starting bytes:

- **D**: [i2b_prospective_topology.rs](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs), SHA-256 `70c2e35faea0039f140fcc3adbf00d87d36185413b019a339d92ab6c0d9273eb`.
- **P**: [i2p_private_candidate.rs](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_private_candidate.rs), SHA-256 `8281b20e71f2d528a09381db2ebe88c95ac443f56343e784d3c94eb035c4c2c4`.
- **I1**: [usage_linearity_handoff_v5.rs](../../src/compiler/callable_materialization/usage_linearity_handoff_v5.rs), SHA-256 `fa96393a4edeb800c75f15eb3a4154ae2e658a739b1d05e995ce1a3c338ab358`.
- **O**: [authority_observation.rs](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/authority_observation.rs), SHA-256 `f4cb63b7de77551bcab784d1da2078342a06aba9462439f5f1db345d4057f9bb`.
- **A**: [i2b_candidate_origin.rs](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_origin.rs), SHA-256 `d5ab08bddc347b3528dbb5d4bccc8d736651d94cfd5afb90628113def93bbb09`.

[D §§7–11](../compiler/USAGE_LINEARITY_CM_I2B_D_PROSPECTIVE_TOPOLOGY_V5.md)
require complete identities, independent reverse reconstruction, checked resource
use and terminal-only V4 correspondence. Its §15 and the
[C4](USAGE_LINEARITY_CM_I2B_D_C4_FREEZE.md)/[R3](USAGE_LINEARITY_CM_I2B_D_R3_FREEZE.md)
records retain the freeze boundary. [P §18](../compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md)
requires its own independently derived witness/binding/index/readiness authority.
None of those governing files or historical acceptance records is amended here.

## Exact substitution and field coverage

Use `s` for the same module (including its current rebuilt V4 topology) and the
same stored sealed predecessor's shadow, traversal, ordinary, subject and meet
components. Use `rho` for the actual stored registry producer classes/seeds and
eligibility fields, fixed local limits and construction conventions. It does
not mean default registries.

Let `N(s,rho)` be reverse native construction; `V(s,rho,n)` independent native
validation returning the reconstruction report; and `T(s,rho,n)` terminal V4
correspondence. Write `E(n,n')` for the existing native Rust equality, including
canonical byte buffers rather than only digests, lengths or projections. It is
not literal equality of every stored field: A's two manual invocation equalities
omit context-local `local_protocol` coordinates. Write `L_s(n,n')` for agreement
of those corresponding ordinary/traversal coordinates against the same immutable
semantic lookup table, separately established by the actual clone-preserving
constructor path below.

The existing outer validator (D 13524–13668) establishes, in order:

1. `V(s,rho,n_stored) = Ok(r_fresh)`. Before returning, V freshly executes N,
   precharges and compares its complete result with `n_stored` (D 12254–12283).
   It then constructs independent expected families and seals the witness.
2. `r_fresh == r_stored`, with the complete reconstruction-report operand bound.
3. `T(s,rho,n_stored) = Ok(t_fresh)` and `t_fresh == t_stored`. The comparison
   includes the work scalar as well as the correspondence identity.

The proposed-to-be-removed constructor is exactly N followed by V and T,
with `consult_v4 = true` (D 13413–13464). Thus, once success transport below
is established, it would return `(n_stored, r_stored, t_stored)` under sufficient
external allowance. No independently unchecked field remains:

| Stored field / relationship | Retained establishment |
|---|---|
| `native` | Fresh reverse N and existing Rust equality E in V, covering the Eligible/Blocked variant and retained stable content; exact input cloning separately establishes L_s for operational local protocol bindings omitted by nested equality |
| `reconstruction` | Fresh V report plus full derived equality: `work`, all witness children/family payloads/blockers, witness work, canonical payload and identity |
| `v4_correspondence` | Fresh terminal T plus full derived equality of identity and `comparison_work` |
| `readiness()` | Delegates to native's retained adjunct counters; not a fourth wrapper field |
| Cross-field binding | Fresh V and T consume this same immutable native; neither report is accepted solely because it validates in isolation |

D 2030–2210 defines the outer derived `PartialEq/Eq` records. Their nested
A invocation equalities (A 630–708) deliberately omit `local_protocol`.
I1 112–156 also derives equality over both bytes and digest, through each stable
identity wrapper. The whole wrapper's derived equality adds no independent
cross-field predicate beyond the three component equalities above.

Preserve future field coverage by destructuring without `..` at entry:

```rust
let PrivateProspectiveCallableTopologyV5Outcome {
    native,
    reconstruction: stored_reconstruction,
    v4_correspondence: stored_v4,
} = stored;
```

Use those bindings for the retained checks. A new wrapper field must force a
compiler error and a new coverage decision. This does not require a proof token,
cache, public typestate, cloned expected wrapper or new storage representation.

## Context agreement and successful-completion transport

The required implication is stronger than equality of two successful results:

```text
E(n_stored,n_reverse) AND L_s(n_stored,n_reverse)
    AND V(s,rho,n_stored) == Ok(r)
    implies V(s,rho,n_reverse) == Ok(r)

E(n_stored,n_reverse) AND L_s(n_stored,n_reverse)
    AND T(s,rho,n_stored) == Ok(t)
    implies T(s,rho,n_reverse) == Ok(t)
```

These statements hold for the same local configuration and external observation
charges permitted to complete. They do not assume a reset of the real P meter.

The source dependencies supplying that premise are:

| Dependency | Closure on this subject |
|---|---|
| Module / predecessor | Both N calls borrow the same outer module and stored predecessor components. V's reverse N does not substitute a different reconstructed predecessor. T reads the same current `module.callable_topology`, not P's different original topology saved for restoration. |
| Local bindings L_s | `derive_predecessor_bundle_observed` clones the exact shadow/traversal/ordinary/subject/meet inputs (D 9164–9168); the invocation types derive Clone, preserving their omitted coordinates. N moves that predecessor into the returned core (D 13272) without rewriting them. The shadow clone preserves the same semantic lookup table. This is constructor-established agreement for this replay pair, not a new unchecked assumption or runtime comparison. |
| Registry | V requires both schema versions 1 and both matching semantics `ExactRuleClassV1`; its tag is 1. Both routes extract each stored producer's actual class and seed in the same sequence. V remints and completely compares the profiles before replay. The outer tag-derived version and V's literal 1 therefore agree. |
| Eligibility | Both extract policy/blocker versions and all four blocker booleans from the stored profile. V retains the hard-floor/version checks and complete reconstructed-profile equality. |
| Local configuration | Both relevant N calls use `TraversalOrder::Reverse` and `I2bDTopologyLimits::default()`. V/T receive those same limits and create fresh D budgets; each creates a fresh I1 session with default I1 limits. |
| Session history | I1 375–383 initializes zero counters, an empty ordered collision index and test-only `force_digest = None`. No previous invocation's collision state is imported. Identical local operations reproduce the same full-byte collision tests, checked arithmetic and local failures. |
| Reports | V's report work is local `reconstruction_work`; its witness receives a local work value at sealing. T's `comparison_work` is local `v4_comparison_work`. No returned report reads accumulated P counters. |

Concretely, N in the first V has already succeeded with the same inputs as the
later N; its complete result equals the stored native. Repeating this finite
construction with fresh local state gives the same result, not a new omitted
local error. For this particular V/T replay pair, E together with the exact
constructor-established L_s preserves the consulted stable content and local
bindings, hence every data-dependent branch, iteration and operand. Equal initial local
budgets/sessions then evolve through the same local operations. By induction
over that successful execution, checked arithmetic, local limits, collision
comparisons, profile/source rejection conditions and resulting reports agree.
There is no additional local rejection contributed by the later V/T call.

Equality alone cannot supply this conclusion for arbitrary native objects. A's
retained native-origin validators explicitly look up `invocation.local_protocol`
in `shadow.semantic.protocols` and reject absent or contradictory entries
(A 2656–2668 and 2978–2993). Changing only that coordinate can preserve E while
breaking contextual validity. The patch preserves these checks and the existing
consistent-renumbering positive; it does not make local numbering a stable
semantic identity. The fresh replay stays scoped before witness-family creation;
no extra comparison pass or retained proof owner is needed to establish L_s.

This is a source-level argument, not a machine-checked proof or theorem about
arbitrary observers. The real observer can interrupt or meter operations; it
does not supply semantic constructor answers. Test diagnostic/lifetime hooks
are nonsemantic observations, not a source of report data. Do not generalize to
callbacks that mutate inputs or otherwise alter the computation. Compiler,
configuration or dependency changes require reassessing this bound argument.

Keep both work fields in the reconstruction report/witness. The witness's work
argument is evaluated before the sealer, whereas report `work` is read after it
(D 12298–12312); this argument does **not** assume those two numbers are equal.
It establishes the same local sequence and both resulting values. Do not
subtract avoided cumulative work from either report or from native readiness.

## Resource and failure distinction

The later full wrapper adds external operations and owning temporaries. It can
therefore fail under an exhausted cumulative P meter even though all retained
semantic checks have succeeded. Removing those actual operations legitimately
changes resource consumption and may expose a later rejection. Retained charges
keep their order and fail-closed semantics; the meter is neither reset nor
credited with invented negative work.

There is one additional arithmetic distinction worth naming: the removed
`private_outcome_structural_equality_bound` (D 2760) performs a checked sum of
native, reconstruction and V4 operand bounds. That aggregate can in principle
overflow even when each component bound exists. The proposed deletion removes
this comparison-specific `ResourceCounterOverflow("I2B-D canonical clone census")`
path through `clone_byte_sum` (D 1314–1321), as well as its
precharge/interruption path. It does not replace that sum with unchecked
arithmetic or assert identical `Result` values for every resource failure.

The recommended decision treats the aggregate bound as authorization for the
removed comparison, not a separate semantic admissibility condition. There is
then no reason to retain an unused aggregate sum or fictitious charge. If review
instead identifies aggregate wrapper representability as a separately required
invariant, retain an explicit checked aggregate check and adjust the proposal;
do not silently assume it follows from component success. No such additional
semantic invariant was identified in the inspected D/P clauses.

Source-independent environmental failures such as allocator exhaustion are not
made equivalent by this argument. Nor does it promise that all sixteen P
resources will admit the required fixture. EI29's current denial is in T inside
the removable later wrapper; that makes this deletion relevant before the old
failure, but is not a measured saving or a capacity proof.

## Selected patch boundary, after the decision

In `independently_reconstruct_private_prospective_topology_observed` only:

- Add exhaustive borrowing of the three stored wrapper fields.
- Keep V and its complete report comparison and precharge unchanged in meaning;
  keep fresh T and the full correspondence-report comparison.
- Remove the outer weaker schema/matching check, temporary registry/eligibility
  specifications and predecessor aliases used only by the extra wrapper call.
  Their obligations remain in the stronger retained V checks.
- Remove the extra `derive_with_order_observed` invocation, whole-wrapper
  bounds/precharge/equality and their obsolete diagnostic boundaries.
- Retain every terminal identity validation: core, graph, SCC authority,
  condensation, individual SCCs, predecessor and V4. Keep the SCC visit charges.

Do not delete the general full wrapper constructor or the full-wrapper operand
bound helper from other legitimate callers. Do not modify N, V, T, their local
budgets, independent expected-family construction or witness sealing for this
optimization. No canonical format/domain/version, child embedding, default
registry, local-limit, constructor-limit or production estimator change is
selected. Neither projection encoding is removed.

P's independent source validation still invokes D at P 5087. The existing
error mapping, later independent exact/behavior witnesses, binding, indexes,
readiness, source restoration and one accumulated meter remain untouched.
Accounting-bearing P readiness may legitimately change with actual work; this
does not authorize changes to D's local witness/readiness counters or semantic
identities. No reservation-successor installation, initializer admission,
production V5/EffectAudit migration or UsageLinearity cutover is selected.

## Focused implementation evidence

Reuse existing discriminators rather than build a new broad mutation campaign:

| Obligation | Existing source controls / narrow addition |
|---|---|
| Actual nondefault registry and stale binding | `i2b_d_registry_bound_outcomes_reconstruct_and_stale_profiles_reject`: default and empty direct registries, stale profile swaps, foreign producer and mixed profile |
| Native structural and adjunct coverage | `i2b_d_independent_reconstruction_rejects_cross_relation_edge_and_scc_tamper`; `i2b_d_argument_kinds_duplicate_blockers_and_foreign_cores_reject`; retained index-key/reverse-membership/duplicate mutations |
| Report subject and work | `i2b_d_retained_adjuncts_reject_independent_index_readiness_and_witness_tamper`: reminted readiness, foreign witness, reminted changed-work witness/report; preserve the relational rejection rather than relying on a corrupt digest |
| V4 subject and terminal timing | Existing exact/bidirectional projection, terminal-only, closed-candidate and nested-work controls; same stored native with changed module V4 must still reject at T |
| Scalar-only report difference | Add a minimal mutation of `v4_correspondence.comparison_work` with unchanged native, reconstruction and correspondence identity. Assert the unchanged complete-report comparison rejects it. Map any existing equivalent before adding a duplicate. |
| Equality versus contextual validity | Change only one origin invocation's `local_protocol` to an absent coordinate; assert native E still holds, then require `InvalidPredecessorAuthority` from the first retained validation, not an arbitrary resource error. Preserve the consistent-renumbering positive; inspect the analogous other origin branch rather than multiplying the matrix. |

For small complete Eligible and Blocked cases, compare predecessor/successor
outcomes under sufficient allowance and require unchanged complete native and
report values. Map malformed-input outcomes to their retained rejecting check.
Bind predecessor and postimage evidence to exact source/binaries; no permanent
second production validator is required merely for comparison. Retain local
limit/overflow/late-failure and observer-denial coverage applicable to unchanged
helpers. Scope any test expectation changes to actual deleted work, not weakened
failure conditions.

### Historical three-replay regression

`i2pa_empty_nested_replay_exposes_reservation_lower_bound_gap` currently observes
one replay entry after initial D and three after revalidation. Its demonstrated
`1 + 3*27 = 82 > 81` overlap explicitly includes the extra reverse-wrapper native.
Removing that cycle yields two total replay entries, not three.

Keep the original source, receipt and finding at their historical predecessor.
The successor regression should verify one fresh reverse-native comparison
during revalidation, complete comparison rather than mere entry, and exact
source restoration. Rename/update the active test and explanation together;
do not preserve redundant work to satisfy an obsolete count or silently retain
its three-owner claim. Removing this counterexample does not prove the original
reservation formula sound, and must not reinstall it as a theorem.

The prospective reservation candidate may remain conservative after a narrow
deletion-only ownership-schedule applicability check. Confirm that no replacement
owning evidence or extended lifetime creates a new peak; do not simply equate
fewer calls with an all-prefix proof. No candidate tightening or renewed broad
reservation analysis is warranted here. Keep pre-reservation acquisition costs
and source-restoration residency separately accounted.

The test-only [reservation interval candidate](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_reservation_interval.rs)
already budgets the old independent-stage wrapper overlap. Enumerate surviving
stored/native/report/V4 owners and local sessions against its existing terms;
do not infer admission from an unmeasured reduced replay count.
The [capacity diagnostics](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_capacity_diagnostic.rs)
also pin three native comparisons, the old denial/counter values, scan-function
counts and SCC-pair observations. Remeasure and source-bind the successor's
actual reached trace, including completed comparisons. Preserve predecessor
receipts; do not weaken exact outcome assertions to acceptance of any error or
predict a new count merely by subtraction.

After the selected patch, run its applicable verification profile and the
**unchanged required occurrence-origin workload**, with all sixteen unchanged
limits, original definition-ordinal map and retained original V4 fixture. Report
the full counters, stage/outcome, restoration and remaining admission blockers.
Passing the former denial is not completion; a later denial is not by itself
evidence that this compositional validation argument failed.

## Delivery and stop

The original EI30 proposal changed only this document and the live near-term
routing row. Its evidence was artifact/source-preservation and documentary
checks, not Rust, Kani, Verus or another full suite. EI28's executed evidence and EI29's scratch
diagnostic remain historical at their exact subjects; no test result is
transferred as acceptance of this unimplemented successor.

The supplied follow-through reviews clear that proposal checkpoint with E plus
L_s and the stated comparison-accounting consequences. The next checkpoint is
the exact implementation and actual continuation evidence. This selection does
not accept the future patch, install the reservation successor or close capacity.
