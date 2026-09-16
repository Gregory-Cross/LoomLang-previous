# EI29: remaining private validation suffix

Status: bounded source/diagnostic account, not an implementation change or a
capacity-completion claim. EI28 is accepted on its exact submitted subject;
the required private workload still rejects. No further frozen responsibility
is reopened by this account.

## Subject and disposition

The supplied reviews `a72547bf-b6f2-4721-a5f5-1ca9d674e2a8` and
`5f66441a-f579-4084-9fb7-eeaa9b5c6374` accept EI28's local checked-family reuse
on source inventory
`5b7b6af6ebb1421a3484ca6cf0a7ede2cfbb070babd7574042e5e2b5dc86d483`.
The current 794-file inventory matched it exactly before this documentary pass.
The accepted archive SHA-256 is
`f370e60a064f04844ee04442303a992dd73dda1b156247306bdaec3ba4f7d9b6`.
The independent reviewers did not rerun Rust, Windows binaries, Kani or Verus.
Their differing complete/selected verification scopes remain in the supplied
reviews; this record does not merge them into a new full execution claim.

The selected workload is still the existing required occurrence-origin fixture,
with its original definition-ordinal map and distinct retained cyclic-four V4
topology. All sixteen constructor limits, the production estimator, exact
source restoration and production V4/UsageLinearity stopping point remain fixed.

Source references below use these exact files (not similarly named helpers):

- **D**: [i2b_prospective_topology.rs](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs).
- **P**: [i2p_private_candidate.rs](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_private_candidate.rs).
- **I1**: [usage_linearity_handoff_v5.rs](../../src/compiler/callable_materialization/usage_linearity_handoff_v5.rs).
- **O**: [authority_observation.rs](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/authority_observation.rs).

## Exact next operation, now identified

The denied request is **D::compare_native_i2b_d_with_v4_observed**, the Eligible
arm's `write_bytes_observed(&mut payload, identity.canonical_bytes(), ...)`
at D line 10899. Its operand is the complete eligible V5 topology identity,
not merely the core identity, an encoded executable projection, or the original
topology retained for restoration.

A scratch copy of the accepted source added only
`#[cfg_attr(test, track_caller)]` to I1::write_bytes_observed. The existing
O::append_canonical_bytes / O::charge chain then supplied the actual D caller to
the existing first-denial diagnostic. No new profiler, event schema or relaxed
limit was used. The repository's Rust files were not edited.

The exact existing required-fixture regression passed. Its new location was
D line 10899, column 13; the amount, all sixteen terminal counters, stage,
failure, three completed native comparisons and source restoration remained
unchanged. This is an executed caller identification, not inference from a
matching buffer length.

At this boundary both native/V4 projections have already been constructed,
structurally compared, independently encoded, and byte-compared. The Eligible
tag and length framing have also been emitted. The 476,920-byte operand read
is denied before its corresponding output charge/copy. Later payload fields,
correspondence mint, enclosing wrapper comparison and terminal identity checks
have not executed on this required invocation.

## Resource position

These are cumulative logical counters, not elapsed time, heap bytes or a public
admission threshold. A failed source precharge consumes none of that attempted
charge; successful earlier work is retained.

| Resource | Charged / peak at denial | Unchanged limit |
|---|---:|---:|
| Source records | 24,835 | 4,194,304 |
| Source canonical bytes | 133,890,431 | 134,217,728 |
| Canonical output bytes | 120,261,338 | 134,217,728 |
| Canonical ordering work | 7,716 | 134,217,728 |
| Reconstruction work | 106,179 | 134,217,728 |
| Aggregate work | 254,290,499 | 536,870,912 |
| Peak live authority records | 496 | 12,582,912 |

The other nine P counters (owners, occurrences, concrete relations, open
dependencies, iterations, path components, SCC records/references, derived-index
entries) are all zero at this boundary; their later charging is not waived.
Remaining source allowance is **327,297**, output allowance **13,956,390**.
Peak reservation and cumulative source/output allowances are different constraints.

## D suffix worksheet

Labels: **E** = executed and charged; **K** = not reached, amount established
from current retained products and the charging rule; **U** = not reached,
numeric amount still unestablished. A known formula does not make its unknown
operands measured. Only operations reached on successful continuation belong
to this conditional account.

| Operation, in actual order | Operands / rule | Actual charging path | Status |
|---|---|---|---|
| Terminal projections, typed comparison, both encodings, encoded comparison | Complete native and rebuilt-module V4 projections; their per-operation deltas are not isolated | D projection work/local budgets; O source/output/ordering/operation charges; complete comparisons use `max(left,right)` | E; included in terminal counters, not added again below |
| Eligible identity append to correspondence payload | `N = 476,920`; tag and 8-byte framing already written | O::append_canonical_bytes: source `N`, then output `N`, then copy; both additions also affect aggregate | K; attempted but denied, no operand-copy charge executed |
| Encoded-native-projection and rebuilt-V4 payload fields | Let `p` be encoded native projection length and `q` the current `module.callable_topology` canonical length | I1::write_bytes_observed: two framed appends, source `p+q`, output `16+p+q`, plus operation charges | U; do not substitute the different original topology saved for restoration |
| Correspondence identity mint | `M = d + 25 + N + p + q`, where `d` is correspondence-domain length | D::mint_observed local record/family/canonical limits; I1::mint: output `2M`, source `d+M`, operation/local-session limits | U; this fresh local session has no earlier mint, hence new collision-index retention, not a duplicate-hit shortcut |
| Complete stored/reconstructed wrapper comparison | Native bound 3,223,248 + reconstruction bound 4,275,104 + each wrapper's V4 identity length | D::private_outcome_structural_equality_bound; O::precharge_structural_equality takes **maximum of the two complete operand bounds**, not their sum | K lower bound 7,498,352; U exact amount including V4 |
| Stored core, graph, SCC authority, condensation, individual SCCs, predecessor, V4 identity validation | Each stored canonical identity length **plus its own domain length**; loop also visits each SCC record | I1::validate_observed source/aggregate; SCC visits use O::RecordVisit | K subtotal 856,938 for predecessor/core/graph/SCC canonical buffers only; U full numeric total |

The reconstruction-report bound includes five separately owned child identities
(948,091), nineteen family payloads (476,783), witness payload (1,425,091)
and witness identity (1,425,139). It is 4,275,104, not just the root identity.
The four later stored buffers are 370,960, 476,822, 3,222 and 5,934 bytes.
Reading a buffer in both a whole-result comparison and a later identity validation
is two actual required operations, not an arithmetic double count.

Thus the independently reproduced known subset is:

```text
476,920 + 7,498,352 + 856,938 = 8,832,210 future source-byte units
8,832,210 - 327,297          = 8,504,913 additional headroom, at least
```

This excludes the rest of correspondence construction/minting, V4 in the
comparison, validation domains, condensation/individual SCC/V4 validations,
other resource categories and all P work below. It is neither completed
continuation nor sufficient headroom, and must not become a new fixed target
or quota. The 149,623-unit immediate shortfall is not a completion target either.

## P after D: same meter, separately scoped work

P::prepare drops the observer only after successful source revalidation, matches
the independent census, reclaims the **same** `shared_meter`, and moves it into
P::prepare_authority_without_source (P lines 5636-5666). It does not reset its
allowances. P::i2pa_identity_session has additional I1-local limits and a disabled
neutral observer; it is not a fresh P budget. These later operations remain
outside the reservation interval currently investigated.

All rows below are unexecuted for the required invocation. Ordinary explicit
P-meter charges also add to aggregate. This is the actual selected accounting
path, not a fresh finding that every physical operation is completely metered.

| Remaining operation | Actual charging path / useful bound | Status |
|---|---|---|
| Pre-witness census and peak reservation | P::reserve_peak_before_witness_construction checks the stage-bound logical peak; no cumulative-byte refund | U numeric peak |
| Exact-source witness | P::derive_exact_source_witness output payload `17+N = 476,937`, aggregate-only action `1`; I1 session separately governs minting | K named explicit P charges; not a full allocation/copy forecast |
| Behavior projection, graph/SCC checks and payload | P::project_* charges appropriate owner/occurrence/relation/open/iteration/path/SCC categories, ordering and aggregate; P::behavior_payload_size bounds output | U full required-fixture vector |
| Source/behavior binding and indexes | P::derive_binding output `20+len(exact identity)+len(behavior identity)`; P::derive_indexes charges entries, sort/output and aggregate work | U numeric byte totals |
| P reconstruction witness | P::derive_reconstruction_witness output `4 + sum(8+len(identity))` over seven identities, equivalently `60 + sum(raw identity lengths)`, plus aggregate-only `1` | U numeric total; framing counted once |
| Independent provisional replay and complete-byte checks | P::reconstruction_bytes charges reconstruction for framing and payload; P::independently_compare_bytes charges `1+max(left.len,right.len)` to reconstruction, not source bytes; independent mint/entry work is also charged on its selected path | U complete numeric total |
| Expected readiness and terminal sealing | P::prepare_independent_expected_readiness_v1: reconstruction/aggregate `132`; P::seal_readiness_r1: output `132`, reconstruction `133`, aggregate `266` including one extra action | K named charges, conditional on all earlier work succeeding; local mint limits still apply |
| Final associations, restoration, prepared-token issuance, commit | Applicable checks and source restoration precede token issuance. P::commit_private_candidate is moves only, with no meter or fallible semantic work | K no additional commit charge; not permission to skip precommit checks |

No explicit `SourceCanonicalBytes`/`SourceRecords` additions were found in this
inspected post-observer P suffix. That does not make it free: output,
reconstruction, aggregate, peak and local-session constraints remain. Do not
copy D's byte classification onto these helpers, or use historical smaller
fixtures' P totals as a forecast for this workload.

## Selection result and next decision

No sufficiently useful, already-authorized local duplication was established in
this suffix. The denied append embeds the full eligible identity required by
the current correspondence grammar. Subsequent comparisons validate distinct
relationships. Equal bytes alone do not justify removing their construction or
checks. Dropping temporaries sooner cannot create cumulative source allowance.

One concrete but insufficient lead is repeated stored-identity validation:
D::independently_validate_native_i2b_d_observed validates the stored predecessor,
core, graph and SCC-authority identities at entry, and the enclosing independent
reconstructor validates those same immutable stored fields after whole-wrapper
equality. The latter four calls cost **857,078 source-byte units**, including
their domains. They occur after the present denial and the dominant comparison;
removing only these calls would not reach either boundary on this invocation.
A proposed factoring would need to carry the exact prior validation relationship,
retain the general validator for other callers, and preserve mutation detection
and rejection precedence under a separately authorized reopening. This is not
an already implemented checked table or permission to skip the checks. Condensation,
individual SCC and V4 validation are outside this particular repeated group.

There is another possible small lead: D encodes both projections with the same pure
encoder after complete typed equality. This is not selected for implementation:
removing the second encoding while comparing one buffer with itself would make
the later comparison vacuous, and no meaningful whole-invocation saving has
been established. Similarly, reusing P's authoritative products as its expected
products conflicts with [frozen P section 18](../compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md#18-independent-reconstruction).

Recommendation: review this concrete cost/authority account before choosing the
next frozen-D change. If a change to terminal correspondence materialization or
validation is selected, its proposal must name the exact producer, established
relationship, immutable consumed subject and checks retained, with a relevant
source/output/reconstruction/aggregate/peak vector. If no such local relation
preserves the contract, a separate narrowly scoped representation/validation
decision is needed. This does not establish that a broad redesign is necessary.
Do not implement digest-only comparison, independent-expected-family reuse,
changed child embedding, accounting resets or higher ceilings by analogy with EI28.

## Evidence and omissions

External evidence is retained under
`C:\Users\gregg\.codex\visualizations\2026\09\09\01a08789-1ad8-7a33-bd8d-b930ac441eb7\ei29`:
source inventory, supplied reviews/selective ZIP, manifest and 18 selected-file
verification, reproduced arithmetic under Python/`-O`/`-OO`, scratch source/delta,
compiler receipt, retained executable and exact one-test enumeration/execution.
The first enumeration used a wrong filter and selected zero tests; the harness
correctly failed closed. Corrected exact selection used the same verified binary.
Both records remain; zero-selected execution is not counted as a test pass.

No full default/all-feature suite, Kani, Verus, relaxed-limit continuation or
physical-performance run was commissioned. EI28's completed matrix retains its
original subject and scope; unchanged repository Rust does not require another
matrix merely for this account. Legacy manifest exit 1 and historical HEAD
whitespace exit 2 retain their respective reviewed dispositions, not a new waiver.
No reservation-successor installation, initializer admission, EA owner completion,
production V5/UsageLinearity cutover, Git publication or backend work occurred.
