# EI19: short-lived validation owners and split census verification

## Reviewed predecessor and bounded change

The supplied September 13 reviews accept EI18's two regression families and
Draft13's informative integration on archive SHA256
`a13d4d423a405f5bf4a8800307d82ee49633ec0e9e9a7765f5d669af54ab6f6b`.
That acceptance does not cover the changed EI19 Rust or adopt research prose.
The first review's check archive hashes to
`c8e29b3e286f08e26826aeceea436e0660b193229a9343e6376454fbc00e1ad7`.
Incoming notes, exact source inventories, original postimages and execution
receipts are retained under external checkpoint `ei19` in
`C:/Users/gregg/.codex/visualizations/2026/09/09/01a08789-1ad8-7a33-bd8d-b930ac441eb7/`.

Source aliases: [P](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_private_candidate.rs),
[D](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs),
[O](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/authority_observation.rs),
[I1](../../src/compiler/callable_materialization/usage_linearity_handoff_v5.rs).

P's `independently_validate_frozen_source_inputs_observed` now finishes its
independent shadow, complete canonical payload and root comparisons in one
lexical scope, before the A/B/C replays. D's
`independently_validate_native_i2b_d_observed` similarly releases completed
indexes/readiness, eligibility, lookup workspaces, copied assembly, families,
predecessor/profile/graph/SCC/core identity and blockers at their last consumers.
`reconstructed_assembly`, `registry_spec` and `eligibility_spec` survive where
the reverse replay or subsequent witness still uses them. The completed replay
result itself now dies before the post-replay expected-family construction.

Every original reconstruction, comparison, work/copy charge and rejection check
is retained. No assembly-to-core move, cache, new production representation,
reservation expression, limit, canonical grammar or production cutoff changes.
Earlier release is not lower cumulative work. In particular, I1Session's
collision storage can retain separate canonical byte copies after a reconstructed
record dies; no heap-byte or elapsed-time improvement is established.

## Owner intervals and the remaining reservation question

`R_admit(S)=S+72S²+8` remains the implemented reservation. The independent
arithmetic reconstruction only recomputes that expression. The source-dimensional
Q proposal remains unimplemented, and the eleven completed-stage equations from
[EI18](LOOM_EI18_OWNERSHIP_AND_RETAINED_AUDIT.md) are not an internal maximum proof.

In the table, `h(x)` means the logical records actually owned by x under the
existing census rules, not allocation count or byte length. `K_i` is the
caller/session authority retained in that particular interval; it is not assumed
constant across calls. The sums name the comparison obligations, not proved
upper bounds in S. Embedded identities and byte/index buffers keep their
existing units and must not be counted twice as new records.

| Interval | Additional local owners and symbolic term above K_i | Scope consequence / reservation comparison |
|---|---|---|
| Initial I1 definition-usage construction | Completed usage records plus the in-progress logical parameter vector | Actual parameter records satisfy `L_live <= O*o <= floor(S²/4)` as below; the full interval sum is separate. |
| P independent shadow/root comparison | `h(reconstructed shadow)`; two canonical comparison payloads are separately byte-accounted | Shadow and both payloads end before A/B/C replay; a whole-shadow bound still needs the other dimensions. |
| P later A/B/C replay | Replay-specific working sets, without those three completed owners | Not the sum of all successive replay working sets. Nested origin/requirement owners still need their own closure. |
| D index/readiness comparison | `h(reconstructed predecessor)+h(reconstructed indexes)`; readiness comparison bytes are separate | Reconstructed indexes/readiness end before profiles and lookup construction. |
| D direct/SCC-reference validation | Predecessor, profile and copied assembly; lookup/occurrence/open-ID collections retain their existing index/byte classifications | Occurrence lookup ends after direct checks; open IDs and semantic lookup end before independent assembly construction. |
| D assembly comparison | `h(predecessor)+h(profile)+h(copied assembly)+h(reconstructed assembly)` | Copied assembly ends before graph/SCC construction. |
| D graph/SCC/family/core-identity comparison | Predecessor, profile, reconstructed assembly, graph/SCC and current family/identity products | First family array ends before core-identity reconstruction. All but reconstructed assembly and replay specs end before blocker reconstruction. |
| D blocker comparison | Reconstructed assembly plus reconstructed blockers and replay specs | Blockers end before replay. |
| D reverse native replay | Reconstructed assembly/specs plus replay-internal owners and the returned replay result | Removed outer predecessor/profile/graph/SCC/index/copied-assembly overlaps are not charged to this interval. Replay's own assembly/core overlap remains. |
| D post-replay witness | Reconstructed assembly plus independently expected families and witness construction | Replayed native result no longer overlaps this interval. Session collision bytes remain independently retained. |

### Closed cardinality term and named remaining overlap

I1 `logical_parameters_observed` derives invocation-bearing definitions' logical
arity from `user_parameter_count` and their actual protocol tuple; initializers
use zero. `derive_definition_usage_observed` allocates `LogicalParameterUsageV1`
records into `logical`, with a `ParameterEntry` charge before each push, then
retains the array in `parameter_profile`. P's
`authoritative_frozen_predecessor_record_census` explicitly counts these array
elements. They are therefore a concrete existing record term, not speculative
future initializer authority or mere byte buffers.

Let `O` be source definition count and `o` the semantic-object-table length, both
separately included in P's S. I1 `derive_shadow_with_order_observed` completes
`derive_semantic_identities_observed`, including cycle rejection, before deriving
definition usage. `split_parameter_tuple_observed` follows exactly `l-1` binary
Product left-child links and appends the final object. For a successful split
those `l` spine IDs are distinct, so `l <= o`. The logical-record push loop begins
only after that split succeeds. Therefore actual completed profiles plus a
current logical prefix satisfy

    L_live <= O*o <= floor((O+o)²/4) <= floor(S²/4).

This includes records reached before a later rejection. It does not bound raw
malformed declared arities by o: a failed split may reserve scalar ID scratch
capacity before it rejects, but cannot populate that definition's logical-record
vector. Allocation/byte capacity is a different question. The u16 arity and
ParameterEntry limits are additional bounds. The lemma closes this cardinality
term, not all cloned profiles or the sum with other owners.

The named remaining obligation is **D reverse-replay assembly/core coexistence**.
In `derive_native_with_order_observed`, the seven-vector assembly is still
live when its fields are cloned into `PrivateCallableTopologyV5AssemblyCore`.
The invoking validator's reconstructed assembly remains live as well. Required:

    K_replay + h(reconstructed_assembly) + h(replay_assembly)
             + h(replay_core) + other replay-local owning records <= R_admit(S).

The assembly envelope in the earlier bound account depends on occurrence
dimensions X/V/J/E and direct-bundle arities. The parameter lemma alone does not
establish this complete S-dependent sum. Fixed occurrence limits and shared-DAG
growth establish neither success nor failure of that inequality. Caller nesting
must remain explicit in K_replay. This is a named comparison obligation, not a
numerical breach, the chronologically first unresolved term, an exhaustive
closure of other intervals, or a required assembly-to-core move. The next bounded
decision is to close the sum or select a separately reviewed preflight successor;
do not derive an initializer delta on an unresolved baseline.

## Verification and scope

The two new `i2pa_validation_epochs_` tests use actual owning values in a test-only
wrapper whose value field is destroyed before its trailing weak-handle sentinel.
They enumerate three P and fifteen D owner labels, check earlier epoch boundaries,
and require only reconstructed assembly to remain at D replay entry. Success and
replay-entry interruption run for eligible direct and blocked/open source shapes.
Both return paths preserve borrowed source; complete charge event sequences and
exact result/error/witness relationships match the same invocation without drop
tracing. These are owner-destruction checks, not allocator telemetry.

Source-bound native checks passed: formatting, `cargo check --tests`, the focused
library/public-source selection (142 unique passes, zero failures, one existing
manual probe ignored), and scoped whitespace checks. Both new epoch regressions
passed. Exact postimages, enumerated selections and executable hashes are in
`ei19/post-checks/`; overlapping selections are not counted twice.

Kani 0.67.0 passed all 27 separately selected full-width census cases: fifteen
supported-category state cases (five categories times category overflow,
aggregate overflow and success), nine unsupported-resource state cases, and
three exact diagnostic-label cases. Each positive case reached its declared
cover. The first category-overflow theorem immediately rejected wrapping
addition; the first aggregate-overflow theorem immediately rejected deferred
category update, at their intended state assertions. Aggregate overflow retains
the already committed category update; this repair invents no rollback.

Each run retained the existing 60-second, 2-GiB, no-swap containment with fresh
targets, enabled safety/reachability checks and empty final process groups.
The exact 3,914-byte production extraction hashes to
`d18cacc19c358447bfd180313d280546ed4c9b1816aae8197d6cae431767602a`;
its three source ranges remain byte-identical in the EI19 P/O postimages.
The prepared roster's harness hash is
`e5cb2b5da1094e87ef33f7a7b377d4209271e180057bf1e4641ec77dd3c26137`.
Sixteen other per-resource label cases and the original combined theorem are
not established by these runs. This is extracted-kernel evidence, not integrated
P/caller or whole-compiler verification. The old combined timeout's cause remains
unknown; removed observer/dependency machinery is not a supported explanation.

The informative Draft13 follow-through adds projected-witness counting controls,
exact closed-interval homographic width/enclosure conditions, strict exact-winner
certificates and bounded class-observable reward error. It corrects the prior
numeric/resource-meter conflation without adopting any new numeric carrier.
All 44 governing rule blocks, two definition blocks and the implementation
baseline remain byte-identical. The installed target, frozen roadmap/gate
registry and raw recovery ledgers are unchanged.

The staged portable suite checker passes at its stated portable scope, with
decision-source inputs explicitly **not checked**. All 77 documentary checker
regressions pass. The repository-source check still exits 1 on six historical
authority-disposition pin mismatches; neither those pins nor their status were
silently repaired. The new finite Fraction controls pass identically under
normal Python, `-O`, and `-OO`: 1,100 homographic intervals, 549 strict-margin
certificates and 6,075 finite TV/reward comparisons, plus projected count,
strict-margin equality, pole, openness and empty-domain controls. These are
finite mathematical checks, not a Gosper engine or Loom execution. Exact staged
postimages and their preservation/results are retained under `ei19/docs-checks/`
and `ei19/documentary-preservation.json`; final installation checks bind them to
the live source separately.

Full default/all-feature suites remain owner-deferred, not passed or waived.
Current-source W1-EA completion remains independent. No initializer admission,
production V5/UL transition, capacity acceptance, Foundation completion or Git
publication is implied. Stop here for the changed source's bounded review.
