# EI64 — I3-D retained control-membership disagreement

Date: 2026-09-29. Status: **actual operational disagreement reproduced; full
I3-D equivalence remains blocked and incomplete**. This is a verified first
comparison channel, not a completed I3-D implementation or acceptance record.
EI63 and private EA-4-A/B/C retain their recorded source-review acceptances.

## Observed result

Both actual routes finalize all seven selected same-recipe fixture pairs. All
19 callable failure indexes agree. The four control pairs contain two agreements
and these two disagreements:

| Retained control | V4 known failures | V5 known failures |
| --- | --- | --- |
| Recursive OptionMap | Empty | IntegerOverflow |
| Recursive VectorMap | AllocationFailure | IntegerOverflow, AllocationFailure |

Both unknown flags are false. Each recursive recipe has exactly one control
vertex, which is the only disagreeing vertex in its pair. Empty input and both
checked cycles have membership agreement. The nearby OptionMap/VectorMap
wrapping-callback recipes also agree: their owner still performs checked
negation, but the callbacks do not call back into that owner. Thus the tested
distinction follows the recursive callback dependency; it is not authority to
copy an owner's unrelated failure into every control.

The supplied EI63 selective note predicted these operands conditionally. EI64
now records their actual native route and comparison results. Test success
means the controls observed the expected disagreement and preserved owners;
it is not successful cross-version operational equivalence.

## Source and scope

Entry is the owner-accepted EI63 inventory
`9a4e3fad0b3c7ce1c3bd2930c23160a40b07e557d99e96bd3cc38db085d6e33e`.
The acceptance is recorded in the EI63 audit. Its requested nonblocking
hardening names Seq, Choice, RecursiveMemberInvocation and Control as explicit
zero-seed arms in `failure_closure.rs`; no current failure result is changed.
The final native subject is `81d4aa16424002be069101d1cfbffdd505da9b682788125e56ff046801af3dd0`. Final documentation changes are
declared separately in the package. HEAD, index and Cargo.lock are preserved.

All comparison code and accessors are test-only. The owning V4 and V5 pipelines
retain their semantics, identity grammars and production routing. The comparison
borrows the completed B known-case sequence and unknown bit from each finalized
owner, including separate control vertices. It does not reconstruct a common
closure, decode completed bytes, copy a proof-bearing owner or repair a side.

The harness observes each real route independently from its own clone of one
raw synthetic recipe before requiring either to succeed. It records the actual
stage/error on route rejection. V5 uses the selected invocation C V2 profile
and existing private fixture entrance. These runs do not establish ordinary
production V5 source-entry admission.

V5 deliberately retains no historical `CallableTopology`. A labeled ingress
bridge captures exact V4 canonical definition identities and topology bytes
after the actual V4 materialization transition and before EA consumes it.
The final V4 snapshot is compared with that bridge. Local DefId only follows
the same-raw-recipe association into V5's independently retained EA-2 definition
and exact shadow-owner map. Stable V5 owner bytes must match that retained
association. This fixture-scoped correspondence is not a general cross-source
admission API or a V5-final-owner historical-topology claim.

Each side must have unique complete definition and vertex universes. Callable
coordinates use exact historical definition bytes; control coordinates add the
structural path and control kind. Equal populations, uniqueness on both sides,
and a match for every V4 member establish a complete bijection for this channel,
rather than comparison of an intersection. Failure enums/tags are mapped
explicitly; unknown knowledge remains separate. Neither digests, names, numeric
equation IDs nor equal summaries substitute for the checked coordinates.

## Accounting and controls

The comparator uses an independent checked account for source bytes, record
visits, lookups, compared bytes and aggregate work. It allocates no projection
tree and performs flat iterative scans over borrowed records. It has no
equivalence-success constructor: even zero membership differences cannot
produce full I3-D acceptance. Interruption is a Result error distinct from a
completed semantic difference. Both immediate final owners and their sealed
stage accounts survive comparison and resource refusal.

Internal source review found an initial double-read accounting gap in the V5
adapter. The final accessor reads the complete ProjectedVertex once and returns
its routing and retained operands together. A real-accessor control independently
counts one complete record read and one lookup; exact allowance reaches the
read, while one-short rejects before valid or invalid-index inspection. Mock
source controls separately test full correspondence, duplicate/missing/extra
records on each side, role/path distinctions, known/unknown changes, complete
byte inequality, invalid cases, exact/one-short final comparisons, checked
overflow and atomic counter refusal. A flat 257-vertex borrowed comparison runs
on a 512 KiB stack; it is not either required real 16,384-owner route.

There are 16 new controls: fourteen comparator-only controls, one actual
projection-reader control and one seven-pair owning-route control. The source
package records earlier focused execution separately from final native source.

## Verification

Targeted iteration preceded one required final review matrix on the final Rust
subject; the groups overlap and are not summed as unique coverage.

| Check | Result |
| --- | --- |
| All targets | 1757 passed, 2 ignored |
| All features | 2172 passed, 3 ignored |
| Explicit ignored admission | Passed |
| Check all features; formatting; working diff whitespace | Passed |
| Specification compatibility manifest | Historical exit 1, remains a nonpass |
| HEAD whitespace | Historical exit 2, remains a nonpass |

The archive binds source inventories, commands, logs, fresh Cargo artifacts and
executable hashes, plus narrow and cumulative forward/reverse patch round trips.
The pinned GNU Rust 1.96.1 environment uses locked/offline dependencies, opt1,
debug0, assertions/overflow checks, two build jobs and serial native tests.

## Remaining I3-D work and owning disposition

This channel is a discriminating part of the requested full I3-D gate. The full
normal form and remaining corpus are **not implemented or verified by EI64**.
Outstanding work includes role-aware candidate permutation; ordered effects,
failures and resources; totality/completeness; exact target/occurrence/graph/SCC
relations; recursive and control equations; endpoint knowledge/applicability;
and final definition/use dispositions. Coverage of every call form, opens,
Iterate, opposite candidate ordering and equal-summary distinct candidates
remains separate. Arbitrary Choice sorting, flattening, deduplication or a
fresh shared semantic closure is not an allowed substitute.

The observed discrepancy blocks equivalence irrespective of those uncompleted
channels. The proposed narrow owning correction is V4 EA-4-B control-vertex
membership from checked callback dependencies (and separately justified Iterate
dependencies), preserving EA-3D ordered control summaries and EI63's accepted
callable closure. That proposal has not been implemented or adopted here. The
owner's choice between making that correction and reviewing the discrepancy
first is pending; no silent policy choice is made inside normalization.

EI53, both required real large routes, completed-route capacity and separately
authorized I3-E cutover stay open. No commit, push, freeze, public publication,
production V5 transition or archive modification is performed or inferred.

## Subsequent owner disposition — EI65

The owner adopted the bounded V4 EA-4-B correction with “implement it.”
[EI65](LOOM_EI65_V4_COMPLETED_CONTROL_FAILURE_MEMBERSHIP.md) records that
implementation and verification, with its own source-review disposition pending.
The original EI64 findings above remain bound to their original source; the
two selected control-membership discrepancies are corrected in EI65. Full
I3-D remains incomplete, and no full-equivalence or cutover claim follows.
