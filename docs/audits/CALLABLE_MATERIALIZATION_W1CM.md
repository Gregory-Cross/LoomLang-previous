# W1-CM Callable Materialization Audit

## Current disposition: original-subject completion accepted

Both September 12 independent reviews accept the original production-V4 CM
completion subject. The owner explicitly selected its CM-specific unchanged
legacy plus pinned relocation procedure/result and recorded completion. See the
[exact acceptance record](LOOM_CM_COMPLETION_ACCEPTANCE_2026-09-12.md).
Legacy manifest exit 1 and whole-checkpoint whitespace exit 2 retain their
reviewed dispositions; neither command is relabeled as passed. Newer source,
W1-EA and private V5 remain separate. The historical preparation/status accounts
below describe their own earlier moments, not the current acceptance state.

## September 12 production-V4 focused revalidation

Status: **focused development checks passed; independent W1-CM completion
acceptance is not claimed**. The original implementation account and matrix
below remain historical. The effective contract is the
[base contract](../compiler/CALLABLE_MATERIALIZATION_CONTRACT.md),
[traversal amendment](../compiler/CALLABLE_MATERIALIZATION_W1_CM_T_TRAVERSAL_CANDIDATE_RECOVERY.md),
and its [R1/R2 corrections](CALLABLE_MATERIALIZATION_W1_CM_T_R2.md).
Old statements that all traversal candidates remain Open are superseded.

Closed candidates are nonempty exhaustive canonical upper bounds, not necessarily
minimal sets. Open invents no target and marks SCC incompleteness. Occurrence
identity, logical capture namespaces and runtime/language edge separation remain
distinct. Invocation results and unresolved cross-helper captures can remain
Open; unsupported captured Fix/Uncurry and direct closure-helper calls reject.
No dynamic-dictionary lifecycle vocabulary or V5 production authority is added.

`CallableMaterialization::run` privately derives and validates V4 records before
certificate-gated publication. Traversal recovery precedes SCC construction;
independent index reconstruction and optimizer preservation retain complete-byte
checks, not digest equality alone.

The exact selector `compiler::callable_materialization::tests::` enumerated and
passed **56 tests**, excluding the nested private V5 matrix. Representative
obligation discriminators (names relative to that selector):

| Obligation | Exact existing test |
|---|---|
| Structural occurrences | `shared_call_node_preserves_every_structural_invocation_occurrence`; `shared_traversal_node_keeps_occurrence_specific_candidate_flow` |
| Closed candidate completeness/order | `option_map_curry_callback_is_a_closed_singleton`; `closed_branch_candidates_are_deduplicated_and_canonically_ordered` |
| Conservative Open | `callable_parameter_remains_open_without_a_fabricated_target`; `callable_invocation_result_remains_open_without_result_flow_authority` |
| Traversal/mixed SCCs | `traversal_callback_edge_participates_in_recursive_scc`; `mixed_internal_and_external_candidates_keep_exact_scc_relations` |
| Capture namespaces and exact budget | `production_topology_preserves_equal_ordinal_capture_namespaces` |
| Runtime separation | `current_closure_call_is_recursive_and_has_no_capture_or_runtime_edge`; `iterate_is_loop_topology_not_a_fabricated_callable_invocation` |
| Malformed authority | `malformed_shape_sensitive_nodes_fail_closed`; `dangling_helper_and_direct_targets_fail_closed` |
| Lifecycle depth 256, 512 KiB stack | `candidate_and_semantic_flow_lifecycles_are_bounded_on_a_small_stack` |
| Inference depth 64, 512 KiB stack; exact work | `signature_sparse_flow_inference_has_a_checked_depth_limit`; `signature_sparse_flow_inference_work_budget_is_exact` |
| V4 publication/preservation | `v4_header_and_private_no_flow_state_are_fail_closed`; `forced_topology_fingerprint_collision_compares_complete_v4_bytes` |

Three exact production-boundary tests also passed: linker
`linker_publishes_minimal_nonempty_program_as_effect_audited`, and pipeline
`production_lir_request_returns_completed_effect_audit` and
`production_backend_and_jit_requests_cannot_bypass_usage_linearity`.

The new [normal-library textual client](../../tools/tests/semantic_boundary/textual_source_probe.rs)
closes a specific evidence gap left by programmatic MonoCat fixtures. Both a
scalar `.loom` file and existing `tests/fixtures/lir/make_adder.loom` passed
against identified normal default and all-feature libraries: **four executions**.
They parse real source, derive signatures, inspect V4 definition/protocol/SCC
identities, reach the public effect-audit entry, and preserve the exact
`UsageLinearityAuditUnavailable` stop. The capturing case additionally requires
actual logical captures and an indirect language call. This demonstrates these
two source cases, not all CM behavior or production backend execution. Ordinary
static definitions may lack a first-class protocol; claim-free programs may
have zero final effect records. Neither is a missing-authority defect.

The identity/SCC checks establish required entry presence, not an independent
canonical-encoding or SCC-correctness proof. Capture and indirect-call checks
establish separate existence, not their target correspondence.

Explicit development procedure and raw receipts are retained externally under
`cm0912/checks/focused` and `cm0912/checks/focused-complete`. Inputs are inventory
`4bc504f4c198b6f7ef4979f4b116d390186aa842d5c93305be590146db9af465` plus the
receipt-pinned new client/fixture bytes. The default test binary is
`3347230af1b56168f3193b687cdad6b7170d77076b4764d8cd58dd4fa37676ad`;
its earlier build source and reviewed unchanged-Rust applicability are recorded,
not represented as a fresh build. Normal library/client/executable identities
are pinned separately. Failed client-development attempts remain in the task
record; only the corrected postimage has four successful executions.

There is no registered toolkit `w1-cm` lane. This direct procedure does not
impersonate `i2pa-r1` or adopt its reconciliation parser. Full default/all-feature
suites are **deferred for this iteration at the owner's request**, not waived
as final gates or reported newly passed. Final CM completion still needs its
own applicable procedure/result and source-bound review; W1-EA follows that
acceptance. Production V4 and the UsageLinearity stop remain unchanged.

## September 12 completion preparation (separate from capacity)

This prepares CM-specific completion, not acceptance or EA advancement. The fixed
reference inventory is
`36198b25fa6b911b123662c0481811d8854905a31c3178cd1d99cb8c43568e7b`;
later diagnostic/configuration changes need their own applicability account.

The later `review0912/checks/current-cm/summary.json` records **59 fresh focused
passes** on default executable SHA-256
`09d904b5033f955520d9b5c93ddc3272699c32377b093f153c5716871e732e98`.
Its build inventory is
`2159aaab4430726110ee0d51fa9852ca8aeacaf07c2a179f0a892c47b6e6351b`;
only two declared Markdown files differ from the reference inventory. Earlier
receipts retain their original bindings. The four normal-library textual
executions remain historical; no new normal-library execution is claimed here.

### Correspondence and consumption

The client has three executions: manual parse/sign/CM inspection, independent
audited linking, and independent parse/lowering. It compares audit identities
from the latter two; the first CM instance is not passed through all three.
Actual source continuity is in `EffectAuditPipeline::finish_typed`: it moves
the newly materialized value into `EffectAuditPreparationSession::begin`,
which reconstructs topology and checks complete bytes plus fingerprint before
retaining that same source.

Existing component evidence supplies the following bounded correspondence:

| Obligation | Exact existing discriminator / source |
|---|---|
| Ordered capture binder/tag authority; lexical mutation sensitivity | `captured_curry_preserves_logical_order_and_protocol_identity`; `captured_curry_requires_elaboration_issued_source_authority` |
| Equal ordinals in distinct namespaces; helper-specific semantic flow | `production_topology_preserves_equal_ordinal_capture_namespaces` |
| Same-expression indirect helper/protocol | `closed_eval_records_indirect_candidate_without_runtime_edges` |
| Conservative parameter/result flow across helpers | `callable_parameter_remains_open_without_a_fabricated_target`; `callable_invocation_result_remains_open_without_result_flow_authority` |
| Exact CM source consumed by fresh EA2/EA3B; fingerprint collision does not substitute bytes | `effect_preparation::tests::control_free_preparation_binds_fresh_ea2_ea3b_and_the_exact_snapshot`; `effect_preparation::tests::fresh_ea3b_rejects_unequal_source_bytes_even_with_equal_fingerprint` |
| Atomic publication and complete-byte preservation | `CallableMaterialization::run` / `verify_topology_preserved`; `post_rewrite_reconstruction_accepts_arena_noise_and_rejects_topology_change` |

The two effect-preparation tests were not included in the 59-test receipt;
they subsequently passed in the separate `idx0912/checks/extra-r2` receipt on
the pinned capacity-r3 binary, and again in the CM budget increment. These component
checks do not claim that external `make_adder` proves capture-to-indirect-target
correspondence. A stronger textual check could compare a construction to its
same-artifact Curry helper/binders/tags, but must not require a Closed singleton
for legitimately Open parameter/result flow.

### Finite evidence items still open

The 56-test map does not by itself discharge every numbered contract clause:

1. W1-CM-T §17.20: locate applicable retained evidence or add bounded tests for
   every listed budget. Current counter tests cover a subset; the occurrence
   fixture proves rejection, not its exact boundary. Structural paths,
   occurrence/SCC traversal work, candidate edges, SCC vertices/edges and any
   other unmapped listed budget need explicit disposition.
2. W1-CM-T §17.24: V4 header/private-state tests do not establish both requested
   V3/V4 grammar-isolation and changed-SCC migration cases. Recover applicable
   migration evidence before closing that clause.

These are evidence gaps, not newly established production defects or reasons
to reopen accepted R1/W1-SIG work.

### Bounded CM code increment: budget and migration regressions

The September 12 increment introduces a private six-field `TopologyLimits`
value to exercise existing checkers with small fixtures. Ordinary callers retain
the same constants and error/check order. Producer and independent reconstruction
receive the same value; it is not encoded or exposed as new semantic authority.
The descendant origin-replay caller retains the original one-argument occurrence
helper, which supplies default limits. A missed descendant caller in the first
scratch delivery caused E0061; the failed build and exact first delivery remain
preserved separately from the wrapper repair and successful checks.

Nine `topology_*` tests cover the following successful/rejected allowances:

| Current checker | Exact allowance / one-under allowance |
|---|---|
| Shared structural occurrences | 7 / 6 |
| Retained structural-path ordinals | 10 / 9 |
| Occurrence walk work, including final exit | 20 / 19 |
| Reachability work, including duplicate pops | 5 / 4 (direct checker) |
| SCC work across both passes | 4 / 3, plus isolated forward-pass rejection |
| Occurrence-specific candidate arms | 2 / 1 |
| SCC vertices | 2 / 1 |
| Unique SCC adjacency relations | 3 / 2 |

The remaining test pins all six frozen defaults. Complete-builder cases compare
full bytes, fingerprint and occurrence/traversal/SCC content with a default build,
require the intended structured error, unchanged debug-visible input and no
published topology, then reconstruct successfully again. These tests cover private
construction, not execution of the consuming sealed publication entry. Edge
budget checks occur after invocation/adjacency materialization; this is not a
preallocation-enforcement claim or an independently executed preimage comparison.

`idx0912/checks/cm-budget-r2` records default check-tests/library build, **65 direct
CM tests**, five exact EA/production controls, and **49 I2PA tests** passed, with
one manual I2PA probe ignored. Retained binary SHA-256:
`26889fbcb7c1938df4382f0216bf2e5876d2566c3541ebc19db48d7aed27e883`.
Full matrices remain deferred. Existing successful textual normal-library runs
are still historical; this increment does not rerun or relabel them.

Two additional tests, `v3_v4_open_traversal_preserves_nontraversal_bytes` and
`v3_v4_recovered_cycle_changes_scc_content_only`, implement the §17.24 references.
They compare complete reconstructed V4 bytes and actual sections with fixed
references derived from historical commit
`c4b85ae1687da9d5bc6b63c95f377fab33258dbd`, CM Git blob
`06c76432acd98540fe95221d4d04a0abb48fa38d`. An Open fixture preserves call/SCC
authority; a recovered cycle changes traversal and SCC sections while preserving
other sections. These are manually source-derived V3 references, not recovered
historical execution output. Final combined default check-tests/library build,
**67 direct CM tests and five exact EA/production controls passed**, bound in
`idx0912/checks/cm-migration-r1`. The 49-test I2PA subset was not repeated after
adding only these two CM tests: its preserved preceding build has identical
production Rust. Source/binary applicability is recorded explicitly, not called
a fresh I2PA execution. Later documentary changes do not alter those build subjects.

**Discrepancy at that checkpoint (repaired in the next increment below):**
frozen CM-T §12 requires every path ordinal appended, cloned or retained to
consume the cumulative path budget. At that checkpoint,
`collect_occurrence_paths` increments for retained paths but also clones/appends
child paths without a matching charge. The new retained-path 10/9 test deliberately
does not claim this broader obligation. Resolve the exact accounting boundary
and all applicable path-copy sites in a separate bounded repair/disposition;
do not silently weaken the frozen wording. Other §17.20 ceilings still require
explicit clause-to-evidence disposition; nine new tests are not blanket closure.
This pre-existing discrepancy was reported by the budget worker, not introduced
by its refactor. Its earlier implementation provenance remains unestablished.

### Cumulative structural-path repair

The next bounded increment keeps the frozen 16,777,216 limit and V4 semantics.
One private `StructuralPathBudget` belongs to a complete topology construction,
across all definitions, forward candidate recovery, validation and independent
recovery, and both in-encoder scratch walks. Its checked reservation precedes
each owned typed-path copy or child copy-plus-append. Failed reservation leaves
the counter unchanged; prior successful charges remain consumed. No charge is
reclaimed when a temporary path is dropped.

The owned-buffer closure is:

| Materialization | Charge before operation |
|---|---|
| Occurrence snapshots and descent | Snapshot length; child length including new ordinal |
| Candidate node/state keys | Every copied key, including definitions without traversals |
| Child/parent worklist paths | Every actual copy/append, not a subsequent move |
| Invocation map key and record | Both owned paths, including replacements |
| Independent traversal-uniqueness key and candidate replay | Actual copies on the same ledger |
| Both first-visit encoder walkers | Stored paths and children, including subsequently discarded duplicate visits |
| Owned diagnostic paths | Actual copies, including existing eager `ok_or` allocation on success |

Insufficient diagnostic-path allowance returns the structural resource error
before constructing the otherwise applicable shape/protocol diagnostic. Final
index boxing moves already-owned inner boxes; moves, borrows and sorting do not
copy ordinals. Semantic callback/capture coordinates and serialized `u8` identity
or canonical buffers belong to different resource domains. They are not charged
as extra structural paths.

The descendant origin adapter retains both existing dependencies: the default
one-argument occurrence collector starts a separate collection ledger; the pure
`append_occurrence` helper remains under that adapter's own observer precharge.
No per-append fresh CM ledger or changed origin-error mapping is introduced.

Five new tests and the replaced retained-only test distinguish these boundaries:

| Fixture | Successful / rejected allowance |
|---|---|
| Shared three-node DAG, complete private builder | 78 / 77; final retained corpus alone is still 10 |
| Same graph under two owners | 156 / 155; no per-definition reset |
| Wrapped Open traversal, including validation/replay | 23 / 22 |
| Three-node collector chain | 6 succeeds; 3 denies descent after charge 2; 5 denies snapshot after charge 4 |
| Pre-effect reservation, retry, arithmetic, invalid ordinal | Closure marker proves denial precedes operation; checked overflow preserves prior charge |
| Diagnostic paths | Funded original error; unfunded structural-budget error; eager successful allocation charged |

The shared-DAG total is collector 20, forward/replayed keys 20 each, and encoder
walks 9 each. The traversal total is collector 2, recovery 8 each, uniqueness 1,
and encoder walks 2 each. These counts describe actual owned copies, not just
agreement between two counters. The existing long-chain crucible now runs on a
512 KiB stack: depth 128 succeeds; depth 4096 requires 16,781,312 collector
ordinals alone and returns the unchanged default resource error. Successful
unmetered work is no longer its required outcome.

Complete-builder boundary tests compare full bytes, fingerprint and records to
the default build, require unchanged input and absent publication on failure,
and then reconstruct again. They exercise private construction, not a new
consuming-publication failure fixture. Existing fixed V3/V4 reference tests
remain unchanged; no independently executed old/new full-corpus byte comparison
is claimed. The source-bound read-only patch review found no actionable defect;
it is model review, not independent CM completion acceptance.

Verification receipts are retained under external `path0912/checks/path-r1`.
The baseline inventory is
`63aaa38ed4f758cabea6f6e1c950880ad06ab64aa47601438c46915549ff000d`;
the reviewed Rust postimage is
`6d1665c287f6e2610a6c5b660d7820a5f8b717526ebeb373eeb85db77cf12770`.
Default `cargo check --tests` and library test build passed. The actual executable
SHA-256 is `3695714bcca2f2089c340ee845539a2154ee5bdc98a0f7e57e9c29c8501e6670`.
On that executable, **72 direct CM tests, five exact EA/production controls,
49 I2PA tests, and seven owning I2b-A origin-replay tests passed**. One manual
I2PA admission probe remained ignored. Raw origin results are in
`path0912/checks/origin`. The direct CM run took 2.68 seconds as reported by its
harness; the I2PA subset took 177.10 seconds. These are test intervals, not total
task time. No full default/all-feature suite or new normal-library textual
execution is claimed. The final inventory/receipt identifies the two later
documentary changes separately from the unchanged built Rust subject.

### Intermediate candidate-membership repair

The following bounded increment completes the owned intermediate Closed-set
copy accounting identified above. `CandidateMembershipBudget` precharges singleton
construction, whole-subtree copies, `NoFlowYet` knowledge copies, the initial
left-set union copy, and each newly inserted member. Every right-set insertion
attempt consumes union work, including duplicates. Duplicate membership is not
charged as fresh storage. Set cardinality is checked before inserting an excess
member. Failed reservations leave their counter and denied operation unchanged;
earlier successful charges (including an already-authorized union attempt) are
not rolled back.

Copy/union totals accumulate across the complete builder and independent replay.
This is the implementation's explicit interpretation of §12's global accounting
across all intermediate states; the frozen text does not literally name a reset
point. A fresh build gets a fresh ledger. Coordinate and worklist budgets retain
their existing separate per-recovery scope. Default numeric limits are unchanged.

The closure covers worklist input snapshots, Identity, Compose, Fanout,
projections, injections, Case alternatives and their separate subsequent copies,
Select/If, callback extraction, Eval/ApplyStatic, exact Iterate capture subtrees,
CaptureAccess, Drop/RcInc and Metadata. Ordinary state assignment and product/sum
buffer reconstruction move already-owned sets and add no storage charge. Dropping
an unchanged join, replaced slot or failed partial result does not refund it.
Unused `Clone` on the composite occurrence-state type was removed. Every guarded
subtree clone still observes the existing 256-level lifecycle limit.

Open/noncallable shape construction and evolving Iterate suffixes create no
Closed memberships. Final `TraversalCandidateArm`/topology records and canonical
byte buffers are not intermediate flow-state sets; their existing edge/byte
policies remain separate. The origin adapter's shared open-source/open-target
shape APIs are unchanged and still discard predecessor Closed knowledge.

Private `CandidateFlowLimits` supports small tests of the real recovery path,
without environment knobs, public budget API or canonical-identity changes.
Eight new tests cover actual copy/insertion entry on success versus denial,
checked arithmetic, duplicate/unique unions, both NoFlowYet joins, nested exact
Iterate captures, changed/unchanged Closed slots on a 512 KiB stack, measured
complete-builder candidate limits, cumulative owners/replay, and valid declared
candidate cardinality. The consuming test parses `fn{main, {}, 42}`, derives
semantic authority, and invokes the same private limits-taking implementation
as public `run`: success publishes, a coordinate-budget failure returns only
the diagnostic, and a freshly prepared equivalent input succeeds again. This
does not claim inspection or recovery of the consumed failed input itself.

Verification is source-bound under external `member0912/checks/member-r1`.
`cargo check --tests --offline --locked -j 2` and the default library test build
passed. The retained executable SHA-256 is
`1db308d01c9ed05de5131847b1b5c13385a5c8d6d6e62ab0614e744fdcb00372`;
its CM source SHA-256 is
`c16bb5476c538dc47a3b4aa915af5339752be1a73353200af1f2b80306494876`.
On that executable, **80 direct CM tests, five exact EA/production controls,
49 I2PA tests and seven owning-origin tests passed** (141 total); one existing
manual I2PA admission probe remained ignored. The direct CM run reported 2.64
seconds; the recorded I2PA subprocess interval was 147.516 seconds.

The real single-owner fixture measured coordinate/work/membership/union
requirements of **20/23/18/4** respectively and passed each exact N/N−1 test.
The duplicate-branch fixture measured membership totals **40 → 80** and union
attempts **12 → 24** when a second owner was added. A read-only Astra-requested
postimage review found no actionable defect in its named copy/caller/lifetime
scope; it did not execute tests or grant independent completion acceptance.
The consuming scalar test exercises coordinate exhaustion, while membership
denial and replay exhaustion are tested through the complete builder.
Full final matrices remain deferred, not waived; no CM completion, EA advancement
or V5 cutover acceptance is claimed by this increment.

### Checked canonical bytes and independent identity boundaries

The supplied September 12 reviews accept the bounded path/member repair at CM
SHA-256 `c16bb5476c538dc47a3b4aa915af5339752be1a73353200af1f2b80306494876`.
They do not accept W1-CM completion. The first reviewer inspected the package and
ran three Python checks, but explicitly did not rerun Rust. That acceptance is
not transferred automatically to the following postimage.

The next bounded implementation has CM SHA-256
`f846dba304c960ff3a9314a2168ce8596b9c37a937f41bbbf5867dfb8b525341`.
`CanonicalBytes` checks projected additions before every tag, fixed-width field,
raw append and framed byte string. A framed append reserves its complete
four-byte prefix and payload before writing either. Integer conversion/overflow
is checked; a narrowed allowance still reports the configured original ceiling.
The default remains **64 MiB of final topology bytes**, not cumulative allocation.

Both definition/protocol derivations remain independent, with complete-map
comparison before use. Each derives its own necessary SCC contribution
`sum_d(4 + identity(d).len())`, counting each definition once. Every definition,
including isolated ones, enters exactly one SCC; the exact SCC section size is
`4 + 10*s + sum_d(4 + identity(d).len())`. Subsequent identity construction is
bounded by remaining necessary capacity. Embedded owner identities legitimately
contribute bytes inside generated identities; repeated scratch copies are not
charged as extra mandatory definitions.

Recursive object/protocol children receive their current parent's remaining
framed allowance and retain both active stacks. No context-free identity cache
or extra sizing traversal is introduced. Protocol keys are individually bounded,
then sorted/deduplicated before final emission. Equal-but-distinct declarations
and a fixture that actually removes the duplicate declaration produce the same
stream and pass/fail at the same final N/N−1. Non-deduplicating record sections
subtract their section count, previous records and each new frame before building
that record. These are necessary final-content bounds, not a scratch-byte policy.

Eight generated helpers in forward/reverse allocation orders perform 8/36
unresolved-helper visits and 34/62 total identity charges, while corresponding
identities and complete topology bytes agree. Both production derivations visit
the same unchanged inputs in the same order and insert resolved identities at
the same point. Induction over the scans gives identical work schedules: the
first pass masks the second shared-default work limit. A completed prepass plus
the actual independent encoder tests that second guard directly at 62/61.

The recursive semantic object/protocol equality paths now share one checked
existing-limit work ledger per root comparison, including the direct indirect-
protocol inference callers. Constructor frames, outer flow pairs, root equality
visits and each root protocol encoding remain separate scopes. There is no new
whole-build aggregate semantic-work policy. Depth/effect/ownership semantics and
production publication authority are unchanged.

The membership regression additionally supplies an external `Cell` set inside
the operation itself. Denial must leave it unset and preserve prior successful
charges; a subsequent funded call enters the operation. This independently tests
entry rather than relying only on a marker maintained by the charging helper.
Existing destination/set-state assertions remain.

#### Finite boundary evidence map

Names below are relative to `compiler::callable_materialization::tests::`.
"Builder" means the real complete private builder with injected limits;
"checker" means the actual named helper, not a simulated production default.
These scopes do not imply every large default can be reached independently.

| Resource unit / lifetime and first rejection | Evidence and qualification |
|---|---|
| Structural occurrence count / collection; projected next occurrence | Builder `topology_occurrence_budget_counts_shared_paths_transactionally`, 7/6 |
| Owned structural-path ordinals / whole build including replay; before copy/append | Builder `topology_structural_path_budget_counts_all_owned_ordinals_transactionally`, 78/77; detailed multi-owner/replay and entry controls above |
| Reachability, occurrence and SCC visits / separate traversals; next charged frame | `topology_reachability_work_budget_charges_duplicate_pops`, `topology_occurrence_work_budget_checks_final_exit_transactionally`, `topology_scc_work_budget_charges_both_passes_transactionally`; 5/4, 20/19 and 4/3 |
| Candidate coordinates/work / each recovery; first new coordinate or next step | Builder `topology_candidate_budgets_measure_real_construction_and_replay_boundaries`, 20/19 and 23/22 |
| Closed memberships/union attempts / complete build and replay; before owned copy or insertion attempt | Same builder, 18/17 and 4/3; independent copy entry and duplicate/unique insertion controls retained |
| Candidates per set / each set; before excess insertion | `topology_candidate_set_cardinality_uses_valid_declarations_transactionally`, two real definitions, 2/1; default one-over masked by definition cap |
| Concrete occurrence edges / complete topology; projected excess edge | Builder `topology_candidate_edge_budget_counts_arms_at_each_occurrence_transactionally`, 2/1 |
| Definition count / builder and prepass entry | Builder `topology_definition_budget_reaches_real_builder_boundary`, 2/1 |
| SCC vertices/unique edges / SCC construction; projected excess item | `topology_scc_vertex_budget_reaches_checker_transactionally`, 2/1; `topology_scc_edge_budget_counts_unique_relations_transactionally`, 3/2; default vertex excess masked by definition cap |
| Canonical final bytes / one stream; before each append | Builder `structurally_equal_protocols_are_not_declaration_name_owned`, common final N/N−1; checker `canonical_framed_append_reserves_prefix_and_payload_atomically` covers partial-fit frame, exact fit and arithmetic |
| Necessary framed definition bytes / each independent derivation; before next identity writes | `mandatory_definition_identity_bytes_bound_prepass_construction`, exact sum/one under with each individual identity smaller than the denied sum; prepass evidence, not final-stream exactness |
| Identity steps / each independent derivation; next charged visit | `reversed_generated_identity_order_preserves_bytes_and_bounds_both_derivations`, builder and direct reconstruction; forward 34/33 and reverse 62/61; second default masked as proved above |
| Candidate/semantic lifecycle depth / each construction, clone, compare, slot and destruction boundary | Existing `candidate_and_semantic_flow_lifecycles_are_bounded_on_a_small_stack`, 256-level controls on 512 KiB stack; preceding audit gives exact operations |
| Semantic/candidate constructor frames and outer equality pairs / separate roots; next processed frame | `semantic_shape_construction_and_comparison_work_are_separate_and_exact`, constructor 4/3 and outer comparison 3/2; queue-allocation limitation below |
| Recursive semantic equality visits / root object/protocol pair; next checked pair | Same test: repeated Sum DAG 15/14 versus one outer flow leaf; Callable 4/3; overflow retains charge |
| Semantic identity visits/depth / each encoded root with active stacks | `nested_semantic_identity_has_an_independent_byte_oracle`, 8/7 visits and 47/46 bytes; `semantic_identity_encoding_depth_accepts_exact_active_stack_bound`, 256/257 frames; fixed recursive back-reference test |
| Signature-sparse inference depth/work / one inference tree | `signature_sparse_flow_inference_has_a_checked_depth_limit`, exact depth 64 plus one-over on 512 KiB stack, 65 visits; existing `signature_sparse_flow_inference_work_budget_is_exact`, 3/2 |
| Capture convergence work / complete fixed-point inference | Existing complete-builder exact/one-under regression retained; not a newly executed large-default feasibility claim |

For the accepted fresh-left union implementation, every successful right-prefix
attempt is bounded by the copied left membership count plus newly inserted
members. Thus successful cumulative `U <= M`; the terminal denied insertion can
make `U <= M + 1`. The 4,194,304 default union ceiling is masked by the 1,048,576
membership ceiling on this immediate-error-propagating path. Keep the union
guard and injected tests. Mutable-left reuse, refunds, different lifetimes or a
new producer would invalidate this argument and require reassessment.

#### Qualifications and verification

Lossy `Path::to_string_lossy` conversion can allocate before the framed byte
guard. Existing Product/Sum constructors can enqueue an entire child list before
its child visits consume work. Processed-frame/depth bounds do not preflight
those allocations. Simultaneous recursive buffers, retained duplicate protocol
keys, vector/map capacity and sorting/comparison traffic are not cumulative or
peak-memory accounting. These precursor limitations remain explicit; no new
aggregate allocation policy is inferred from the final-stream limit.

Earlier byte rejection may precede a later malformed-map/encoding error. The
selected mixed-invalidity test corrupts an expected identity map: the ordinary
encoder reports inconsistency, while a 32-byte allowance rejects construction
first. This is direct-encoder evidence, not a source-language invalidity claim.
No partial topology/successor escapes; immutable inputs remain unchanged. It
does not promise all prior diagnostic precedence or rollback of earlier work.

Execution status: **151 focused Rust tests passed**: 89 direct CM, five exact
EA/production, 50 I2PA and seven owning-origin tests; one manual I2PA probe was
ignored. Default `cargo check --tests` and library test build passed. The retained
binary is `c94edd5e94fab1da729ffffe851e191b71e6385bb0e741cd515607ff431262f5`,
build inventory `5a0366b78ca4a5a52600e2e73f708e015731228de72b84c61f87636135d44346`.
External `byte0912/checks/build-r1` retains commands, exact first-delivery
postimages and results. The wrapper's later long-path retention error was repaired
with verified extended-path copying, not a test rerun; its separate receipt is
retained. The source review covered all canonical writes/callers, lower bounds
and thirteen added/extended controls; it is not independent acceptance.
In a separately built isolated mutant, moving the operation before membership
authorization leaves the original helper-marker test passing but fails the new
external-Cell test. Changing the shared I64 encoder tag in both derivations fails
the fixed nested-byte oracle after complete construction. Both expected failures
and the legacy positive control are retained under `byte0912/checks/mutants-r1`;
no mutated source enters the installed postimage. These are two discriminators,
not a general mutation-coverage percentage.
Full final matrices, normal-library textual reruns, broad old/new corpus byte
comparison and CM completion acceptance are not claimed by this increment.

### Remaining budget evidence after these repairs

The map above is a finite implementation/evidence account, not blanket §17.20
acceptance. The next CM closure review must assess the exact tested postimage,
the stated precursor limitations and each bounded/masked checker scope. Seeded
counters remain helper evidence; the consuming scalar fixture still exercises
coordinate failure, not Closed-membership failure. Newly checked byte/identity,
definition, constructor and inference boundaries do not silently recredit an
earlier source subject or prove feasibility at every large production default.

The broader audit reports source mapping, not additional executed tests. Default
feasibility suggestions are unproved until measured; §17.20's bounded-fixture
qualification remains controlling. Full final matrices remain deferred, not
waived. Original implementation delegation attribution for the pre-existing
accounting discrepancies is still evidence-unavailable; repair does not resolve
that separate provenance question or justify a speculative grading penalty.

### Direct CM closure procedure

The selected working procedure is direct, not an invented toolkit lane:

1. Bind one final CM inventory, effective contracts, toolchain, exact commands,
   nonempty selections, actual artifacts and raw results.
2. Resolve the outstanding budget-evidence items above. Select the direct CM prefix, the three
   production-stop tests above and the two exact effect-preparation consumer
   checks. Retain constructor/consumer and complete-byte preservation review.
3. At the actual closure checkpoint, discharge applicable default,
   all-feature/all-target, backend, formatting and conformance obligations once
   on that subject. Current backend selectors are
   `compiler::backend_regression::lir_golden::` and
   `compiler::backend_regression::native_jit::`, not removed historical test
   targets. Keep golden-update variables unset. Full matrices remain deferred
   now, not waived or credited as fresh.
4. Record CM-specific compatibility obligations and actual dispositions.
   Preserve raw legacy nonzero results; the R1-only reconciliation parser and
   owner acceptance do not waive CM obligations.
5. Obtain the required source-bound CM completion disposition, then revalidate
   V4-bound W1-EA. Capacity remains independent until its actual join.

Procedure selection does not pre-accept pending results, transfer an R1 waiver,
or replace a required owner/reviewer decision.

## Historical checkpoint

- Starting authority commit: `f523c41` (`Refine Wave 1 phase authority boundaries`)
- Normative requirement: `TARGET-PIPE-007`
- Contract: `docs/compiler/CALLABLE_MATERIALIZATION_CONTRACT.md`
- Scope: authoritative, target-independent callable topology only

W1-SIG remains frozen. W1-CM consumes its sealed
`SemanticallyTypedMonoCatProgram` and atomically publishes
`CallableMaterializedMonoCatProgram`. No optimizer entry accepts the earlier
typestate.

## Published authority

The materialized artifact owns:

- the existing W1-SIG `CallableEntrySignatureId` protocol identities;
- protocol-level conservative interface requirements;
- Curry, Uncurry, Fix, CurrentClosure, and static-reference constructions;
- ordered logical capture paths with canonical lexical source ordinals and
  diagnostic-only `BoundId` values;
- direct, recursive-current, and indirect language-call sites;
- occurrence-specific implicit callback invocations for `OptionMap` and
  `VectorMap`, bound to exact W1-SIG callable protocols;
- explicit categorical Iterate loop sites;
- deterministic language-call SCCs;
- callable-value origins;
- independently reconstructed site and SCC indexes;
- complete canonical topology bytes and a collision-checked index digest.

W1-CM deliberately does not derive capture-dependent duplicability or
discardability. Those facts remain the authority of W1-UL. Ordinary static
definitions that never become first-class callable values need no callable
protocol; any construction that turns a definition into a value requires one.

## Canonical identity

The authoritative records remain snapshot-local and arena-indexed for efficient
queries. Their canonical encoding does not serialize `DefId`, `MonoCatId`,
`BoundId`, semantic-object arena indices, or protocol arena indices.

Canonical records instead use:

- versioned domain-separated bytes;
- semantic protocol structure and definition ownership;
- definition source identity, kind, and declared parameter count;
- definition-local structural child paths for callable and Iterate sites;
- lexical capture-source ordinal, transitive environment lineage, capture mode,
  and logical projection path;
- canonically sorted construction, call, traversal-invocation, value, SCC, and
  protocol records.

The cross-arena crucible changes definition and node IDs and requires identical
canonical bytes and fingerprints. A separate mutation crucible proves that
changing a lexical capture source changes canonical bytes. Digest equality is
never used as a substitute for complete canonical-byte equality.

## Recursion and iteration

`CatCurrentClosure` is accepted only in an active recursive helper targeted by
an elaborator-authorized recursive `CatCurry` or explicit `CatFix`. Its presence
cannot authorize itself. The source compiler's
current non-tail named-recursion lowering uses the former; standalone
`CurrentClosure` remains invalid. Evaluating it becomes
`RecursiveCurrent(helper)`, and its construction has no logical capture,
physical retain, or runtime callback edge. Direct and mutual definition calls
form deterministic SCCs.

For open environment-bearing calls, W1-CM first uses an exact construction or
W1-SIG node protocol. Only when neither exists does it reconstruct the callable
protocol from semantic arguments and the ordered logical-capture chain. Static
initializer references resolve to their exact Curry/Fix helper. Capture types
propagate to nested helpers by a checked monotone refinement that fails closed
if it does not converge; hidden physical
environments are never fabricated as source-visible semantic objects.

`CatIterate.step` is a categorical loop morphism, not a fabricated first-class
callable. W1-CM records it in `CallableIteration` with its owner, structural
site, step, and logical capture-component count. Physical loop ownership remains
deferred.

## Runtime and physical firewall

Callable topology contains no `StructureId`, `RepresentationId`, `LirType`,
pointer, offset, ABI, register, stack, heap, ownership, or descriptor callback
authority. Descriptor drop callbacks, runtime primitives, and fatal boundaries
remain runtime-control edges outside the Loom language call graph.

The current MonoCat source vocabulary contains no dynamic-dictionary lifecycle
operation. Residual static evidence is rejected. Any future source-reachable
dynamic lifecycle variant must be handled exhaustively and fail closed until its
full cross-tier contract exists.

## Optimizer preservation

Both disabled and enabled optimizer transitions independently reconstruct
callable topology. The transition requires exact canonical bytes and digest to
match the W1-CM authority, then replaces arena-local indexes with the
reconstructed post-rewrite view. A topology-changing candidate fails with a
structured optimization error. Representation classification therefore never
rediscovers call targets or capture topology.

## Focused rejection coverage

The W1-CM tests reject:

- dangling helper and direct-call definitions;
- incomplete and duplicate logical captures;
- invalid CurrentClosure contexts;
- missing or mismatched construction protocols;
- dangling or non-callable exact static declaration targets;
- noncanonical or incompatible closed candidates;
- residual static evidence;
- inconsistent reconstructed indexes;
- missing published topology;
- topology changes across the optimizer boundary.

The consolidation crucibles additionally cover exact static declaration
identity, duplicate generated helper names, nested-helper capture scope,
Iterate-step mutual recursion, open-indirect SCC completeness, direct closure
call rejection, lexical capture mutation, and repeated structural execution of
a shared DAG call node.

## Validation

All commands used `stable-x86_64-pc-windows-msvc`,
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc`, and at most two
build jobs.

| Gate | Result |
| --- | --- |
| Focused W1-CM library crucible | 18 passed |
| Default library suite | 353 passed |
| All-features library suite | 749 passed |
| LIR golden suite | 24 passed |
| Native-JIT suite | 69 passed |
| `cargo fmt --all -- --check` | passed |
| `cargo xtask spec-check manifest` | passed |
| `git diff --check` | passed |

The matrix retains pre-existing compiler warnings; W1-CM introduced no accepted
test failure or snapshot update.
