# UL-CM-I2-P-A Implementation Review Input

Status: historical implementation record; rejected for freeze by the R1 review.

The completion and conformance claims below describe the original submitted
checkpoint, not the current disposition. The bounded R1 work and its remaining
verification obligations are recorded in
`USAGE_LINEARITY_CM_I2_P_A_R1_IMPLEMENTATION_REVIEW_INPUT.md`.

This record binds the bounded private I2-P-A implementation to the frozen
`UL-CM-I2-P-A-C1` authority. It does not authorize production
`CallableTopology` V5 publication, an I3 cutover, EffectAudit migration,
UsageLinearity publication, or any target/backend phase.

## 1. Authority and source state

| Item | Exact value |
| --- | --- |
| Frozen contract base | `82cc23e9ec1523592c72c37749e02774e87001e2` |
| Frozen contract subject | `Freeze private CallableTopology V5 witness contract` |
| Implementation commit | `0a7155f41c04fd7b639ac494ee1245ced55e472e` |
| Implementation subject | `Add private production-shaped CallableTopology V5 authority` |
| Protected `src/lib.rs` SHA-256 | `AE719ADF3F05473EFF7D882D9AAC082C89E8ED2BF91AB3AFE94758E45DCA2802` |
| Rust host | `x86_64-pc-windows-msvc` |
| Rust | `rustc 1.96.1 (31fca3adb 2026-06-26)` |
| Cargo | `cargo 1.96.1 (356927216 2026-06-26)` |

The protected source hash is unchanged. The implementation commit is local and
has not been pushed or tagged.

## 2. Implemented boundary

The implementation adds one private, owning transaction:

```text
SemanticallyTypedMonoCatProgram
    -> PrivateI2paConstructionSessionV1
    -> frozen I2B-D Eligible or Blocked source
    -> exact source witness
    -> behavior-only witness
    -> exact/behavior binding
    -> derived indexes
    -> independent reconstruction witness
    -> fixed-precharged readiness record
    -> PreparedPrivateCallableMaterializedV5CommitV1
    -> PrivateCallableMaterializedV5CandidateV1
```

All semantic derivation, validation, reconstruction, canonical encoding,
collision checking, resource charging, and readiness sealing occur before the
prepared token exists. `commit_private_candidate` is a move-only expression:
it performs no call, allocation, validation, encoding, hashing, sorting,
resource charging, callback, or recoverable branch.

The transaction owns the exact semantically typed source. Every recoverable
failure returns that source. The temporary V4 topology needed to invoke the
already-frozen callable-materialization authority is removed before the source
is returned or sealed into the private candidate. A Blocked result is retained
only as a sum-eliminated diagnostic authority; it cannot yield an Eligible
source, prepared token, witness, binding, or candidate.

Production remains unchanged:

```text
CallableMaterialization publishes V4
    -> EffectAudit consumes V4
    -> EffectAuditedCompilation
    -> UsageLinearityAuditUnavailable
```

There is no feature, optimizer, target, environment, or runtime selector for
the private candidate.

## 3. Changed files

| File | Purpose |
| --- | --- |
| `src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_private_candidate.rs` | Private owning session, exact/behavior witnesses, binding, indexes, reconstruction, readiness, token, candidate, structured failures, tests, and architecture guards. |
| `src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs` | Keeps the implementation private, exposes bounded test adapters, and hosts the focused fixtures. |
| `src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet.rs` | Private module-chain wiring only. |
| `src/compiler/callable_materialization/usage_linearity_handoff_v5.rs` | Private module-chain wiring only. |
| `src/compiler/callable_materialization.rs` | Test-only source-return certificate and controlled fixture visibility; no production V5 publication. |
| `src/compiler/mono_cat_phase.rs` | Test-only restoration boundary for the exact semantically typed source. |
| `src/compiler/pipeline.rs` | Production-preservation regression and a private test seam that resumes the existing EffectAudit pipeline from the restored typed source. |

## 4. Stable identity domains

I2-P-A introduces six disjoint stable identity domains:

```text
LOOM\0EXACT_CALLABLE_TOPOLOGY_V5_SOURCE_WITNESS\0V1
LOOM\0CALLABLE_BEHAVIOR_TOPOLOGY_WITNESS\0V1
LOOM\0CALLABLE_SOURCE_BEHAVIOR_BINDING\0V1
LOOM\0PRIVATE_I2PA_DERIVED_INDEXES\0V1
LOOM\0PRIVATE_I2PA_RECONSTRUCTION_WITNESS\0V1
LOOM\0PRIVATE_I2PA_READINESS\0V1
```

Canonical bytes remain authoritative. Digests are lookup hints only; a
digest-equal/full-byte-different mint fails closed. Exact-source bytes bind the
complete frozen Eligible source identity. Behavior bytes contain only the
stable behavior projection: owners, occurrences, the three disjoint relation
families, Iterate records, graph authority, SCC records, condensation, and SCC
authority. Source-only provenance, usage, capture contracts, producers,
eligibility, blockers, evidence, and validation adjuncts do not enter the
behavior witness.

The exact witness and behavior witness are linked by a separately
domain-separated binding. Independent validation reconstructs both witnesses
and the binding from the retained source rather than trusting stored bytes.

## 5. Ownership and atomicity

The following types are non-`Clone`, non-`Copy`, non-serialized, private proof
owners:

```text
PreparedPrivateCallableMaterializedV5CommitV1
PrivateCallableMaterializedV5CandidateV1
PrivateI2paValidationAdjunctsV1
```

The sealed Eligible source contains exactly the semantic core, eligibility
profile, and stable source identity. It does not also own validation adjuncts.
`PrivateI2paValidationAdjunctsV1` is the single owner of the frozen I2B-D
adjunct partition and the three new I2-P-A records. The candidate owns exactly
one such validation aggregate. No `Arc`, raw-parts surface, serializer, or
aliasing wrapper creates a second proof owner.

All sixteen recoverable checkpoints precede token publication. The real stage
14 injection substitutes a different, internally valid source identity into
the completed reconstruction witness; independent validation detects the
mismatch and the owning session returns the original source. Stage 16 occurs
after all proof records exist but before token publication. Both late paths are
exercised on a 512 KiB stack.

## 6. Readiness and resource authority

The readiness record contains a `u32` schema and sixteen `u64` counters, so its
canonical payload is exactly 132 bytes. The terminal precharge is fixed:

```text
canonical output bytes:          +132
independent reconstruction work: +133
aggregate work:                  +266
peak live authority records:       +1
```

The 133 reconstruction units are one typed-domain comparison plus 132 complete
payload-byte comparisons. The 266 aggregate units are the 132 canonical-byte
writes plus those 133 comparisons plus one readiness-record publication unit.
Encoding operates after precharge and cannot mutate the meter.

All sixteen readiness categories have checked counters, frozen default limits,
exact-limit acceptance, and one-under rejection when the category is used:

```text
source records
source canonical bytes
owners
occurrences
concrete relations
open dependencies
Iterate records
path components
SCC records
SCC references
derived-index entries
canonical output bytes
canonical ordering work
reconstruction work
aggregate work
peak live authority records
```

Peak census is derived canonically from the same authority partitions. The
prepared-token-to-candidate move replaces one wrapper with another without
changing the live authority count.

## 7. Required crucible mapping

The outer I2-P-A tests deliberately reuse frozen I2B-A/B/C/D tests for the
nested source records. The table distinguishes those inherited record-level
crucibles from the new transaction-level crucibles; no nested authority is
treated as trusted merely because I2-P-A retained it.

| # | Frozen crucible | Exact executable coverage |
| ---: | --- | --- |
| 1 | Empty program | `i2pa_empty_program_and_isolated_owner_have_distinct_behavior`; `i2pa_private_candidate_separates_exact_and_behavior_authority` |
| 2 | Isolated owner and singleton SCC | `i2pa_empty_program_and_isolated_owner_have_distinct_behavior` |
| 3 | Seven distinct call-kind tags | `i2pa_seven_call_kinds_and_three_relation_domains_remain_distinct`; `i2b_d_direct_call_taxonomy_and_subject_authority_are_exact` |
| 4 | Direct/candidate/open domain separation | `i2pa_seven_call_kinds_and_three_relation_domains_remain_distinct`; `i2b_d_candidate_and_open_calls_remain_distinct_graph_authority` |
| 5 | Parallel occurrences retained, SCC adjacency deduplicated | `i2b_d_parallel_edges_and_iterate_nested_calls_survive_behavior_assembly` |
| 6 | Dense stable-owner candidate arms | `i2b_a_v4_and_v5_candidate_orders_are_independently_canonical`; `i2b_c_candidate_exactness_rejects_all_four_legal_underclaims`; `i2b_d_direct_dispositions_and_ready_scc_ties_are_exact` |
| 7 | Nested Iterate calls and every Iterate record | `i2pa_nested_iterate_and_opposite_allocation_order_are_canonical`; `i2b_d_parallel_edges_and_iterate_nested_calls_survive_behavior_assembly` |
| 8 | Source-only mutation changes exact/binding, not behavior | `i2pa_source_only_capture_mutation_preserves_behavior_authority` |
| 9 | Behavior mutation changes behavior bytes | `i2pa_private_candidate_separates_exact_and_behavior_authority`; `i2pa_seven_call_kinds_and_three_relation_domains_remain_distinct`; `i2b_d_independent_reconstruction_rejects_cross_relation_edge_and_scc_tamper` |
| 10 | Exact witness forbidden-content rejection | `i2pa_private_ownership_and_commit_firewall_are_source_enforced` checks the exact typed shape and exact encoder inputs; `i2pa_tamper_collision_and_checked_overflow_fail_closed` rejects a nonmatching exact source identity. |
| 11 | Behavior witness forbidden-content rejection | `i2pa_private_ownership_and_commit_firewall_are_source_enforced` checks the behavior typed shape and encoder purity; `i2pa_source_only_capture_mutation_preserves_behavior_authority` proves source-only data are excluded. |
| 12 | Transitive behavior purity | `i2b_d_graph_records_are_pure_and_external_entry_ordinals_are_exact`; `i2b_d_core_uses_exact_c4_families_and_excludes_final_scc_identity`; `i2pa_private_ownership_and_commit_firewall_are_source_enforced` |
| 13 | Missing/extra/duplicate/foreign/substituted/noncanonical record rejection | `i2b_d_independent_reconstruction_rejects_cross_relation_edge_and_scc_tamper`; `i2b_d_argument_kinds_duplicate_blockers_and_foreign_cores_reject`; `i2b_d_exact_direct_interface_selection_rejects_missing_duplicate_and_closure_targets`; `i2b_c_reminted_noncanonical_candidate_and_protocol_meets_reject` |
| 14 | Graph/SCC/condensation/aggregate mismatch rejection | `i2b_d_independent_reconstruction_rejects_cross_relation_edge_and_scc_tamper`; `i2b_d_inseparable_predecessor_and_current_closure_reference_reject_tamper` |
| 15 | Exact witness paired with nonmatching behavior | `i2pa_tamper_collision_and_checked_overflow_fail_closed` |
| 16 | Binding tamper and digest collision | `i2pa_tamper_collision_and_checked_overflow_fail_closed`; `i2b_d_digest_collision_requires_complete_canonical_byte_equality` |
| 17 | Derived-index tamper | `i2pa_tamper_collision_and_checked_overflow_fail_closed` |
| 18 | Frozen adjunct or V4 substitution | `i2pa_tamper_collision_and_checked_overflow_fail_closed`; `i2b_d_retained_adjuncts_reject_independent_index_readiness_and_witness_tamper` |
| 19 | Readiness tamper | `i2pa_tamper_collision_and_checked_overflow_fail_closed`; `i2b_d_retained_adjuncts_reject_independent_index_readiness_and_witness_tamper` |
| 20 | Arena/order/reconstruction determinism | `i2pa_nested_iterate_and_opposite_allocation_order_are_canonical`; `i2b_d_stable_direct_identities_ignore_local_allocation_and_display_metadata`; `i2b_a_replay_is_stable_under_monocat_allocation_perturbation`; `i2b_b_stable_bytes_ignore_monocat_allocation` |
| 21 | Exact limits, one-over rejection, overflow, aggregate exhaustion | `i2pa_exact_limits_accept_and_each_used_category_rejects_one_under`; `i2pa_tamper_collision_and_checked_overflow_fail_closed`; `i2b_d_resource_limits_accept_exact_and_reject_each_one_under`; `i2b_d_every_resource_family_has_bounded_coverage_and_checked_overflow` |
| 22 | Empty, large acyclic, large SCC, reconstruction, failure, drop on 512 KiB | `i2pa_construction_reconstruction_late_failure_and_drop_are_stack_safe`; `i2b_d_large_scc_chain_is_iterative_callee_first_and_late_failure_is_safe`; `i2b_d_one_large_scc_meters_members_references_and_comparison` |
| 23 | All sixteen failures return source and publish nothing | `i2pa_all_sixteen_failures_return_the_original_typed_source` |
| 24 | Blocked source cannot fall back or produce proof authority | `i2pa_seven_call_kinds_and_three_relation_domains_remain_distinct`; `i2b_d_v4_is_consulted_only_after_native_authority_seals` |
| 25 | Prepared token is linear and session-bound | `i2pa_private_ownership_and_commit_firewall_are_source_enforced` |
| 26 | Commit is non-fallible and computation-free | `i2pa_private_ownership_and_commit_firewall_are_source_enforced` |
| 27 | No production consumer/selector/reachability change | `i2pa_private_ownership_and_commit_firewall_are_source_enforced`; `i2b_d_private_firewall_and_v4_terminal_adapter_are_enforced` |
| 28 | Byte-identical production V4 and EffectAudit authority | `private_i2pa_validation_preserves_production_v4_and_effect_audit_authority` |
| 29 | Exactly one owner for every frozen adjunct | `i2pa_private_ownership_and_commit_firewall_are_source_enforced` |
| 30 | Final real reconstruction mismatch returns source on 512 KiB | `i2pa_construction_reconstruction_late_failure_and_drop_are_stack_safe`; `i2pa_all_sixteen_failures_return_the_original_typed_source` |
| 31 | Commit has no prohibited helper call edge | `i2pa_private_ownership_and_commit_firewall_are_source_enforced` |
| 32 | Exact 132/133/266 precharge and pre-publication failures | `i2pa_private_candidate_separates_exact_and_behavior_authority`; `i2pa_exact_limits_accept_and_each_used_category_rejects_one_under`; `i2pa_tamper_collision_and_checked_overflow_fail_closed` |
| 33 | Canonical peak census, move invariance, one-under peak, late drop | `i2pa_nested_iterate_and_opposite_allocation_order_are_canonical`; `i2pa_exact_limits_accept_and_each_used_category_rejects_one_under`; `i2pa_construction_reconstruction_late_failure_and_drop_are_stack_safe` |

## 8. Exact failure-stage mapping

All rows are executed by
`i2pa_all_sixteen_failures_return_the_original_typed_source`. The last two
stages are additionally executed by
`i2pa_construction_reconstruction_late_failure_and_drop_are_stack_safe` on a
512 KiB thread stack. Stage 14 uses a completed but deliberately mismatched
reconstruction witness, not a synthetic early return.

| Tag | Stage | Required observation |
| ---: | --- | --- |
| 1 | `FrozenSourceDerivation` | Original typed source returned; no V4 topology or private proof published. |
| 2 | `EligibilityValidation` | Original typed source returned; no Eligible/token/candidate published. |
| 3 | `SuccessfulSourceValidation` | Original typed source returned after frozen-source validation boundary. |
| 4 | `ExactWitnessConstruction` | No exact witness escapes. |
| 5 | `BehaviorOwnerProjection` | No partial owner projection escapes. |
| 6 | `BehaviorOccurrenceProjection` | No partial occurrence projection escapes. |
| 7 | `BehaviorRelationProjection` | No partial relation partition escapes. |
| 8 | `BehaviorIterationProjection` | No partial Iterate projection escapes. |
| 9 | `BehaviorGraphValidation` | No graph authority escapes. |
| 10 | `BehaviorSccValidation` | No SCC authority escapes. |
| 11 | `BehaviorWitnessConstruction` | No behavior witness escapes. |
| 12 | `SourceBehaviorBinding` | No binding escapes. |
| 13 | `DerivedIndexConstruction` | No index authority escapes. |
| 14 | `IndependentReconstruction` | A valid-identity reconstruction mismatch is rejected; original source returns; no token or candidate; 512 KiB cleanup succeeds. |
| 15 | `ReadinessSealing` | No readiness record or token escapes. |
| 16 | `PrivateCandidateCommitPreparation` | All temporary authority drops, original source returns, no token/candidate; 512 KiB cleanup succeeds. |

## 9. Validation record

Environment for every Cargo command:

```text
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS=2
toolchain=stable-x86_64-pc-windows-msvc
```

| Command | Result |
| --- | --- |
| `cargo +stable-x86_64-pc-windows-msvc test --lib i2pa_ -j 2 -- --test-threads=1` | PASS: 11 passed, 0 failed, 0 ignored, 1,303 filtered. |
| `cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2 -- --test-threads=1` | PASS: library 1,314/1,314; binary 1/1; `negative_abi` 2/2. |
| `cargo +stable-x86_64-pc-windows-msvc test --all-features -j 2 -- --test-threads=1` | PASS: library 1,712 passed, 0 failed, 1 intentionally ignored manual benchmark; binary 1/1; `negative_abi` 2/2; doctests 11/11. |
| `cargo +stable-x86_64-pc-windows-msvc check --all-features -j 2` | PASS. |
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | PASS. |
| `cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest` | PASS: `spec-check manifest: passed`. |
| `git diff --check` | PASS. |
| `git show --check --oneline 0a7155f` | PASS. |
| Protected `src/lib.rs` hash | PASS: exact expected SHA-256. |

The all-target and all-feature matrices were rerun after the final commit was
minted, so the results bind directly to `0a7155f41c04fd7b639ac494ee1245ced55e472e`.

The commands emit existing unused-import, unused-variable, dead-code, and crate
naming warnings. The original implementation deliberately contains a
module-level `#![allow(dead_code)]` for the private, nonconsumed I2-P-A module.
The earlier assertion that no warning was suppressed was inaccurate. No
validation command listed in this historical record failed.

## 10. Review boundary and stop condition

Review the source at commit `0a7155f41c04fd7b639ac494ee1245ced55e472e`
against:

```text
docs/compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md
docs/audits/USAGE_LINEARITY_CM_I2_P_A_C1.md
docs/audits/USAGE_LINEARITY_CM_I2_P_A_C1_FREEZE.md
```

The review should decide only whether this private candidate faithfully proves
the frozen I2-P-A contract. It must not infer that V5 is production authority.

Stop after this source-review package. Do not begin or authorize:

```text
production CallableTopology V5 publication
I3-A or any I3 cutover
EffectAudit predecessor migration
UsageLinearityAudit implementation or publication
target, optimizer, LIR, JIT, AOT, or runtime work
```

No push or tag is part of this checkpoint.
