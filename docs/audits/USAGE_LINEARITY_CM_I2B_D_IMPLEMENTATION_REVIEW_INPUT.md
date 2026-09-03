# UL-CM-I2B-D Private Prospective Topology Implementation Review Input

Status: implementation complete; adversarial review requested. This record does
not freeze the implementation and does not authorize production V5 publication.

## 1. Authority and implementation lineage

| Authority | Commit / tag |
| --- | --- |
| Frozen I2B-C conformance | `ea3071dee4727c952273092d25318f64390188b7` / `loom-v0.3.2-ul-cm-i2b-c` |
| Frozen I2B-D-C4 contract | `1ec873e` / `loom-v0.3.2-ul-cm-i2b-d-c4` |
| Private I2B-D implementation | `c21443d3978af67956ebfc7b1d07ba03cc0c6729` |

Normative contract:

```text
docs/compiler/USAGE_LINEARITY_CM_I2B_D_PROSPECTIVE_TOPOLOGY_V5.md
docs/audits/USAGE_LINEARITY_CM_I2B_D_CONTRACT_REVIEW_INPUT.md
```

Implementation:

```text
src/compiler/callable_materialization/usage_linearity_handoff_v5.rs
src/compiler/callable_materialization/usage_linearity_handoff_v5/
    i2b_candidate_protocol_meet.rs
src/compiler/callable_materialization/usage_linearity_handoff_v5/
    i2b_candidate_protocol_meet/i2b_prospective_topology.rs
```

The implementation is deliberately a child of the private I2B-C module. It may
consume the complete private A/B/C authority without widening those records or
making a prospective topology observable by production callers.

## 2. Exact boundary

The private validation route now derives and independently reconstructs:

```text
sealed producer registries and derivation profile
    -> seven-way language-call occurrence census
    -> direct, candidate, and open behavior authority
    -> direct application and total rule outcome
    -> behavior-only graph identity
    -> iterative SCC records
    -> deterministic condensation authority
    -> one blocker-free common assembly core
    -> eligibility classification
    -> private Eligible or Blocked result
    -> terminal V4 correspondence
```

The production route remains exactly:

```text
CallableTopology V4
    -> EffectAudit
    -> EffectAuditedCompilation
    -> UsageLinearityAuditUnavailable
```

No I2B-D type is public or `pub(crate)`. The only parent-visible function is a
`pub(super)` shadow validator returning `Result<(), String>`. It publishes no
topology, identity, report, or successor typestate. The existing test-only
materialized-program validation invokes it before comparing the original V4
bytes and fingerprint.

## 3. Implemented authority inventory

The implementation contains 35 domain-separated stable identity families. The
families cover occurrences, three behavior-edge kinds, graph, SCC records,
condensation, final SCC authority, direct code target and invocation subject,
argument coordinates and relations, adapter requests, applications, rule and
adapter producers/registries, derivation profile, complete producer census,
direct outcomes/relations, cross-relations, iteration, common core, eligibility
profile, blockers, final eligible/blocked roots, and V4 correspondence.

Important dependency directions are enforced in construction and replay:

```text
independent producer identity
    -> immutable registry membership
    -> registry identity
    -> derivation profile
    -> request-relative complete census
    -> total direct outcome
    -> common core

common core + eligibility profile
    -> exact canonical blocker sequence
    -> Eligible or Blocked private root
```

Direct-rule and adapter requests use distinct Rust types and distinct identity
domains. Adapter matching cannot manufacture a successful rule relation in V1.
The direct and adapter registries are sealed before behavior assembly; matching
receives immutable profiles and has no callback or mutation path.

## 4. Direct-interface source census

The executable source census covers the contract's required owner roles:

| Owner / occurrence role | Executable evidence | Required result |
| --- | --- | --- |
| Source/user function owner | `i2b_d_direct_interface_source_census_covers_every_owner_role` | Exactly one owner-selected definition code interface |
| Global initializer owner | same test, `global_initializer_direct_fixture` | Exactly one owner-selected definition code interface |
| Generated nonclosure helper | same test, generated `Function` fixture | Exactly one owner-selected definition code interface |
| Generated closure helper | same test plus `i2b_d_exact_direct_interface_selection_rejects_missing_duplicate_and_closure_targets` | Interface retained, but inadmissible as a bare direct code target without callable-value environment authority |
| Tail-self owner | same test plus `i2b_d_direct_call_taxonomy_and_subject_authority_are_exact` | Exact caller-owned recurrence interface |
| Tail-call-to-other target | same test plus direct taxonomy test | Exact distinct target owner; mismatched application fails closed |
| Current-closure helper | same test plus direct taxonomy test | Helper interface and construction-bound callable subject retained separately |

The negative census removes an exact declaration, duplicates it, and substitutes
a closure-owned declaration. Selection never falls back to display name, local
signature equality, content equality, or a closed-use declaration.

## 5. Graph and SCC implementation

The behavior graph includes all and only runtime-call possibilities:

```text
concrete direct edges
concrete candidate edges
typed open dependencies
```

Call-site paths and identities remain occurrence-local. Parallel edges remain
distinct even when SCC adjacency deduplicates a source/target pair. Calls below
an Iterate step participate in both graph and SCC authority.

SCC derivation uses iterative postorder and iterative component collection; no
recursive Rust traversal is used. Direct, candidate, and open records are
pre-indexed by source owner before SCC-record assembly, avoiding an
`SCC-count * edge-count` scan. SCC records are minted before condensation.
Kahn ordering uses the complete pre-condensation SCC-record bytes as its ready
tie key. Numeric arena IDs and transient traversal order are not semantic
authority.

The 16,384-singleton acyclic-chain crucible passes on a 512 KiB thread. A late
resource failure after SCC-record work also returns and drops on that stack.

## 6. Independent reconstruction and bounded resources

Independent reconstruction derives the exact registry and eligibility specs
from the stored authority, reconstructs the complete private result from the
sealed A/B/C inputs, and compares the complete value. It does not substitute
default profiles. It independently re-enumerates matching producers, rebuilds
the hard eligibility floor and blockers, recomputes all indexes/SCC authority,
and rejects stale profile-bound outcomes.

Every D-owned canonical identity is charged as a record. Additional structural
work charges path components, graph edges, SCC vertices/edges, canonical bytes,
reconstruction work, comparison work, and aggregate work through checked
counters. `peak_live_records` is checked against the complete record census.
Exact limits pass; one-under limits and counter overflow reject.

## 7. Mandatory 52-group crucible map

Test names below omit their common Rust module prefixes. Earlier A/B/C tests are
listed where D deliberately consumes already-sealed predecessor authority; D's
independent replay then validates the composed result.

| # | Contract case | Executable assertion(s) |
| ---: | --- | --- |
| 1 | Static versus tail-other direct calls | `i2b_d_direct_call_taxonomy_and_subject_authority_are_exact`; `i2b_d_direct_interface_source_census_covers_every_owner_role` |
| 2 | Tail-self needs no recursive-construction origin | `i2b_d_direct_call_taxonomy_and_subject_authority_are_exact` |
| 3 | Current-closure retains recursive construction authority | `i2b_d_direct_call_taxonomy_and_subject_authority_are_exact`; I2B-B origin/subject reconstruction tests |
| 4 | Tail-self and current-closure remain distinct | `i2b_d_direct_call_taxonomy_and_subject_authority_are_exact` |
| 5 | Explicit-expression and current-input arguments cannot substitute | `i2b_d_argument_kinds_duplicate_blockers_and_foreign_cores_reject` |
| 6 | Origin-only change preserves graph/SCC and changes full authority | `i2b_a_replay_retains_exact_occurrence_local_origins_and_erases_to_v4`; `i2b_d_candidate_and_open_calls_remain_distinct_graph_authority` |
| 7 | Usage-guarantee change preserves behavior graph | `i2b_c_successful_two_candidate_meet_uses_exact_algebra_and_disposition`; D composed reconstruction |
| 8 | Open admission/declaration authority is not graph authority | `i2b_c_open_ordinary_and_traversal_uses_are_declaration_free`; `i2b_d_candidate_and_open_calls_remain_distinct_graph_authority` |
| 9 | Target/path/callback/call-kind sensitivity | `i2b_d_direct_call_taxonomy_and_subject_authority_are_exact`; `i2b_d_stable_direct_identities_ignore_local_allocation_and_display_metadata`; candidate/open taxonomy test |
| 10 | Eligible/blocked share behavior graph and SCC authority | `i2b_d_derivation_profile_is_semantic_but_eligibility_is_not_core_authority` |
| 11 | Incompatible candidates remain graph edges | `i2b_c_candidate_no_common_is_independent_and_propagates_every_arm`; `i2b_d_candidate_and_open_calls_remain_distinct_graph_authority` |
| 12 | Removing a blocked-core edge rejects | `i2b_d_independent_reconstruction_rejects_cross_relation_edge_and_scc_tamper` |
| 13 | Blocker with foreign graph core rejects | `i2b_d_argument_kinds_duplicate_blockers_and_foreign_cores_reject` |
| 14 | Complete unsupported versus missing authority | `i2b_d_exact_direct_interface_selection_rejects_missing_duplicate_and_closure_targets`; I2B-C unsupported/no-common tests |
| 15 | Nested candidate no-common produces one closed-use blocker | `i2b_c_candidate_no_common_is_independent_and_propagates_every_arm`; D blocker derivation/replay |
| 16 | Duplicate blockers reject; kinds are canonical | `i2b_d_argument_kinds_duplicate_blockers_and_foreign_cores_reject`; `i2b_c_records_all_simultaneous_equality_mismatches_in_fixed_order` |
| 17 | Open use produces one typed dependency and open SCC | `i2b_d_candidate_and_open_calls_remain_distinct_graph_authority` |
| 18 | Parallel edges survive while SCC adjacency deduplicates | `i2b_d_parallel_edges_and_iterate_nested_calls_survive_behavior_assembly` |
| 19 | Iterate-nested calls enter graph and SCC | `i2b_d_parallel_edges_and_iterate_nested_calls_survive_behavior_assembly` |
| 20 | Allocation/worklist/order perturbation stability | `i2b_d_stable_direct_identities_ignore_local_allocation_and_display_metadata`; `i2b_d_v4_is_consulted_only_after_native_authority_seals`; I2B-A/C ordering tests |
| 21 | Digest collision closes on complete bytes | `i2b_d_digest_collision_requires_complete_canonical_byte_equality`; `i2b_c_digest_collisions_compare_complete_canonical_bytes` |
| 22 | Index/edge/SCC/readiness tampering rejects | `i2b_d_independent_reconstruction_rejects_cross_relation_edge_and_scc_tamper` |
| 23 | Exact/one-under/overflow/late resource behavior | `i2b_d_resource_limits_accept_exact_and_reject_each_one_under`; `i2b_d_large_scc_chain_is_iterative_callee_first_and_late_failure_is_safe` |
| 24 | Native V5 seals before V4 comparison | `i2b_d_v4_is_consulted_only_after_native_authority_seals` |
| 25 | V4/EffectAudit/cutoff remain unchanged | `i2b_d_private_firewall_and_v4_terminal_adapter_are_enforced`; materialized shadow non-authority comparison |
| 26 | Exact direct-interface selection | `i2b_d_exact_direct_interface_selection_rejects_missing_duplicate_and_closure_targets` |
| 27 | Total semantic adapter correspondence | `i2b_d_all_four_adapter_requests_require_total_semantic_correspondence` |
| 28 | Reused argument node gets call-scoped relations | `i2b_d_parallel_edges_and_iterate_nested_calls_survive_behavior_assembly` |
| 29 | Open protocol content versus admission identity | I2B-C open-use identity tests; `i2b_d_candidate_and_open_calls_remain_distinct_graph_authority` |
| 30 | Two-ready-SCC tie uses SCC-record bytes | `i2b_d_direct_dispositions_and_ready_scc_ties_are_exact` |
| 31 | Derived-index tamper cannot change recomputed core | `i2b_d_independent_reconstruction_rejects_cross_relation_edge_and_scc_tamper` |
| 32 | Unavailable/unsupported/malformed/post-UL taxonomy | `i2b_d_registry_census_is_total_and_ambiguity_fails_closed`; `i2b_d_direct_dispositions_and_ready_scc_ties_are_exact`; exact-interface rejection test |
| 33 | Current-closure interface and invocation subject both retained | `i2b_d_direct_call_taxonomy_and_subject_authority_are_exact`; independent replay |
| 34 | Multiple compatible recursive origins remain ordered | `i2b_b_multiple_origins_remain_separate_subject_requirements`; I2B-B reconstruction tamper test; D consumes the complete subject root |
| 35 | Rule-unavailable keeps application/outcome, no success relation | `i2b_d_argument_kinds_duplicate_blockers_and_foreign_cores_reject` |
| 36 | Unsupported direct keeps Requirement and relation | `i2b_d_direct_dispositions_and_ready_scc_ties_are_exact` |
| 37 | Captured closure cannot use bare definition protocol | `i2b_d_exact_direct_interface_selection_rejects_missing_duplicate_and_closure_targets` |
| 38 | Exact, adapter-unavailable, and contradiction outcomes | registry census test; all-four-adapter test; direct taxonomy/application mismatch assertions |
| 39 | Declaration and direct-rule producer domains cannot substitute | `i2b_c_declaration_and_requirement_producer_domains_are_distinct`; D domain-separated identities |
| 40 | Eligibility-only identity change | `i2b_d_derivation_profile_is_semantic_but_eligibility_is_not_core_authority` |
| 41 | Blockers cannot enter common-core cross-relations | `i2b_d_argument_kinds_duplicate_blockers_and_foreign_cores_reject`; distinct Rust sums make direct injection unrepresentable |
| 42 | 16,384 SCCs on 512 KiB stack | `i2b_d_large_scc_chain_is_iterative_callee_first_and_late_failure_is_safe` |
| 43 | Zero versus one direct-rule producer | `i2b_d_registry_census_is_total_and_ambiguity_fails_closed` |
| 44 | Stale negative outcome rejects | `i2b_d_registry_bound_outcomes_reconstruct_and_stale_profiles_reject` |
| 45 | Stale positive outcome rejects | `i2b_d_registry_bound_outcomes_reconstruct_and_stale_profiles_reject` |
| 46 | Ambiguous producer set errors | `i2b_d_registry_census_is_total_and_ambiguity_fails_closed` |
| 47 | Empty versus populated adapter census | `i2b_d_all_four_adapter_requests_require_total_semantic_correspondence` |
| 48 | Eligibility change preserves graph/SCC/core | `i2b_d_derivation_profile_is_semantic_but_eligibility_is_not_core_authority` |
| 49 | Hard-floor weakening rejects | `i2b_d_call_free_profiles_and_eligibility_floor_are_authoritative` |
| 50 | Registry-domain digest collision rejects unequal bytes | `i2b_d_digest_collision_requires_complete_canonical_byte_equality` |
| 51 | Mixed derivation profiles reject | `i2b_d_registry_bound_outcomes_reconstruct_and_stale_profiles_reject` |
| 52 | RuleUnavailable fact stays in core; blocker stays outside | `i2b_d_argument_kinds_duplicate_blockers_and_foreign_cores_reject` |

The map is intentionally not a claim of 52 separate Rust test functions. The
implementation has 19 focused D tests and 55 focused A-through-D tests; grouped
tests assert related identity and reconstruction consequences together.

## 8. Validation record

Environment:

```text
host: x86_64-pc-windows-msvc
rustc: 1.96.1 (31fca3adb 2026-06-26)
cargo: 1.96.1 (356927216 2026-06-26)
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS=2
```

Focused gates at `c21443d` plus the documentation worktree:

```text
cargo +stable-x86_64-pc-windows-msvc test --lib i2b_d_ -j 2 -- --test-threads=1
    19 passed; 0 failed

cargo +stable-x86_64-pc-windows-msvc test --lib i2b_ -j 2 -- --test-threads=1
    55 passed; 0 failed

cargo +stable-x86_64-pc-windows-msvc test --lib \
    'compiler::callable_materialization::' -j 2 -- --list
    126 callable-materialization/private-shadow tests enumerated
```

Complete gates at `c21443d` plus the documentation worktree:

```text
cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2 -- --test-threads=1
    1289 library passed; 1 binary passed; 2 negative-ABI passed

cargo +stable-x86_64-pc-windows-msvc test --all-features -j 2 -- --test-threads=1
    1687 library passed; 1 ignored manual benchmark
    1 binary passed; 2 negative-ABI passed; 11 doc tests passed

cargo +stable-x86_64-pc-windows-msvc check --all-features -j 2
    passed

cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check
    passed

cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest
    passed

git diff --check
    passed
```

Pre-existing compiler warnings remain unchanged and are outside this bounded
checkpoint.

## 9. Explicit nonclaims and review request

This checkpoint does not:

```text
publish CallableTopology V5
replace production CallableTopology V4
change EffectAudit's predecessor or identities
implement UsageLinearity
open target selection, representation, ownership, LIR, JIT, AOT, or backends
implement adapter execution
implement generic source syntax or generic monomorphization
```

Requested adversarial review disposition:

```text
UL-CM-I2B-D private implementation: REVIEW
CallableTopology V5 publication:    NOT AUTHORIZED
EffectAudit V5 migration:           NOT AUTHORIZED
UsageLinearity:                      NOT IMPLEMENTED
Target/backend phases:              SEALED
```
