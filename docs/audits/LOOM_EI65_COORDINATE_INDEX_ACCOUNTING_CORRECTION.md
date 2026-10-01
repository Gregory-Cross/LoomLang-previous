# EI65 — coordinate-index accounting correction

Date: 2026-09-29. Status: **both coordinate-index findings source-review closed**
at source `54d879ed19fc85590a634c23698c8ecffc0265aef395f5f1f169b566d48c2e25`.
This document retains the correction and its original verification. The subsequent
seed-acquisition review and remaining overall EI65 hold are recorded at the end.
The selected failure rule is unchanged; full I3-D remains incomplete.

## Request, predecessor and findings

The supplied R1 request identified constant-charge full-anchor index insertion
and lookup in `behavior/control_failure.rs`. R2 identified the second full-anchor
index built by the added `failure_closure::reconstruct_with_dependencies` call,
and required coverage of all six path-bearing anchor variants and original
topology-coordinate associations. The earlier same-team classification of those
lookups as scalar logical operations was incorrect: the derived `Ord` can compare
the retained access-path bytes. Both findings belong to this one accounting repair.

Held EI65 source: `6187c55161a02516ce16f84a3b9a4381cecdbbb79908a3f39754736187b45bd0`.
Held archive SHA-256: `bb1c070f18aa0087a7a9c6035400f557346770a0137a0602c20a2b2bed3d3c95`.
Corrected native subject: `bf645de593bebc745dbc89d817f286fe89ac2afa490b5bb1e04e3406820cf887`. The final documentary delta is declared
separately. The received notes and both pasted requests are preserved in the
review package; their selected source hashes match the held predecessor.

The owner also asked, “also can we skip all targets and all features this time?”
Both broad test matrices are explicitly omitted for this repair. The default
review plan remains preserved with this task-specific owner exception. Prior
all-targets/all-features passes remain evidence for the held predecessor only.

## Checked index and original coordinate associations

`failure_closure/coordinate_index.rs` groups coordinates under an exhaustive
typed scalar discriminator. It distinguishes all twelve anchor alternatives,
their typed IDs, child/arm ordinals, callable members and control outcomes.
The six path-bearing alternatives are Expression, SequenceChild, ChoiceRegion,
ChoiceArm, Invocation and RecursiveInvocation. Ordinals are part of the scalar
discriminator before candidate paths are examined; full-key equality and
duplicate rejection are preserved without adopting the old map's iteration order.

Each candidate retains a borrowed complete path and the original topology index.
There is no copied path, digest shortcut, address-based identity or bucket-rank
substitution. Construction makes one scalar bucket lookup, then explicitly
visits candidates and precharges both complete path operands before comparison.
An independently supplied duplicate is rejected even with intervening unrelated
coordinates. Lookup uses the same explicit comparisons and returns the original
coordinate index used by failure cells and dependency pairs.

The logical debit schedule is:

| Operation | Work authorized before the operation |
| --- | --- |
| Construction row | One coordinate visit and one scalar bucket lookup |
| Candidate inspection | One visit |
| Complete path comparison | Left length + right length + one equality operation |
| Index retention | One borrowed entry retention |
| Lookup | One scalar bucket lookup, then candidate visits/comparisons |
| Edge retention | One retained dependency pair, after both lookups succeed |

All arithmetic is checked. Each charge also uses EA-4-B's aggregate account.
A later refusal leaves previously spent work intact and does not append an edge.
Path-length arithmetic overflow maps explicitly to ReconstructionWork overflow.
The index constructor charges before retaining either a new bucket entry or an
additional candidate; it does not first create an uncharged empty bucket.

## Close the second-construction boundary

The control resolver builds the checked index against its immutable topology,
uses it to select exact dependencies, then moves it into the extended engine.
That engine obtains topology from the index's retained borrow; it does not accept
a separate same-sized topology or rebuild a full-anchor map. The completed
closure owns the moved index and uses its checked lookups for control seeds and
subsequent output queries. Independent reverse reconstruction creates a fresh
index and fresh failure values; it does not reuse the constructed answer.

The original source entrance remains a separate, explicit historical branch.
Its failure-cell debit, one-per-coordinate index construction, control-seed
lookup policy and fixed output debit remain unchanged. The EA-3E source and V4
callable consumers continue using that entrance. The new checked branch changes
only the additional completed-control route's accounting; this is not a general
V4 container-accounting revision or a review of the accepted finite closure rule.

Full-key comparisons have not been weakened to expression IDs alone. Existing
failure membership, callable indexes, ordered summaries, completeness and
endpoint outcomes are preserved. Resource observations reflect the corrected
operations, including elimination of the redundant second index construction.
No identity grammar, global Ord implementation, quota or production route changes.

## Discriminating controls and execution evidence

Five new parameterized controls cover all six path-bearing alternatives using
independently owned 4,096-byte paths, equal copies, near-tail differences and
unequal lengths. They also cover scalar namespaces, differing expression IDs,
ordinals/member/outcome distinctions, nonadjacent duplicate keys, and interleaved
original indices that differ from bucket positions. Edge controls assert exact
emitted pairs and preserve a pre-existing sentinel on refusal.

Expected amounts are independently enumerated from input rows, selected
candidates, complete operands and explicit retention operations. Exact limits
complete the named operation. One-short limits interrupt before the relevant
comparison or retention, keep prior debits, and leave edge output unchanged.
Both ReconstructionWork and aggregate are checked, including arithmetic overflow.
The old scalar-edge control now asserts retained earlier work instead of an
imaginary rollback of the entire multi-step lookup.

The existing shared-Iterate fixture additionally derives each complete step path
and compares the emitted pair with an independent scan of the original topology.
Its two distinct target coordinates must remain distinct even when both controls
have identical failure membership. Other Iterate, nested-control, open/unknown,
source-preservation and staged-tamper controls remain in the targeted run.

All 18 EI65 controls passed. The seven paired subjects again
finalize all fourteen downstream routes and agree on nineteen callable and four
control membership comparisons. This remains MEMBERSHIP_ONLY: the comparator
does not normalize the operands or compare intentionally version-distinct final
identities. Synthetic entry does not establish production V5 admission.

| Verification | Corrected-subject disposition |
| --- | --- |
| EI65 index/accounting/control regressions and seven paired subjects | Passed |
| EI63, EI64 comparator, EA-3E, EA-4, I3-C B/C, I2-P-A and production preservation filters | Passed |
| Explicit ignored admission control | Passed |
| Compile checks, formatting and working diff whitespace | Passed |
| All-targets test matrix | NOT RUN — explicit owner exception for this repair |
| All-features test matrix | NOT RUN — explicit owner exception for this repair |
| Specification manifest | Historical exit 1, remains a nonpass |
| HEAD whitespace | Historical exit 2, remains a nonpass |

The package binds commands, logs, test enumeration, compiler metadata and the
fresh executable hash to the corrected native source. Filtered groups overlap;
their counts are not summed as distinct coverage. Ignored tests remain ignored
except the separately recorded admission run. Verification uses GNU Rust 1.96.1,
locked/offline dependencies, opt1/debug0, assertions/overflow checks, two build
jobs and serial execution. Native binaries and build caches are excluded from
the review archive. Full source and verified narrow/cumulative patch round trips
are included.

## Completion boundary

Submit this corrected source at the existing EI65 checkpoint. R1/R2's hold is
not recorded as closed by the implementation agent. The selected semantics need
no new adoption decision. Following source-review disposition, continue the
already selected full I3-D operational comparison with its remaining projection
channels and corpus. Full I3-D equivalence is still incomplete.

EA-4-C and EI63 acceptance remain intact. EI53, both real large routes,
completed-route capacity and I3-E remain separate and open. This repair makes
no capacity claim. No commit, push, freeze, publication, migration-archive edit
or change to Cargo.lock or the real Git index is performed.

## Subsequent source-review disposition and seed-acquisition correction

R1 and R2 close both coordinate-index findings at the final source inventory
`54d879ed19fc85590a634c23698c8ecffc0265aef395f5f1f169b566d48c2e25`.
No further indexing repair or semantic adoption is required. They retain overall
EI65 acceptance for two downstream seed-acquisition accounting sites.
[The bounded repair](LOOM_EI65_SEED_ACQUISITION_ACCOUNTING_CORRECTION.md) borrows
the required failure expressions and preserves a metered validity scan and
resource-error classification. Its targeted checks pass; the remaining hold
awaits reviewer disposition. The earlier results above remain bound to their
own subject. Both broad test matrices remain explicitly omitted.
