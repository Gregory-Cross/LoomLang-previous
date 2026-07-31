# Managed-source consumed vector map V2.4B1 test inventory

This inventory covers the bounded direct
`Vector<Callable<I64, I64>>` source carrier.

| Test | Contract |
| --- | --- |
| `managed_identity_and_function_transform_move_exact_lineage_with_zero_rc` | Callable-to-callable map moves one exact environment lineage per element with zero Retain and zero Release. |
| `managed_consume_to_trivial_releases_once_per_element_and_never_at_source_free` | Callable-to-I64 map releases each committed source environment exactly once and source allocation free performs no ordinary vector drop. |
| `empty_managed_source_publishes_without_mapper_or_rc_events` | Empty managed maps execute no mapper or RC operation and publish canonically. |
| `equal_pointer_bits_never_coalesce_logical_ownership` | Equal native pointer bits carried by distinct atoms remain distinct ownership obligations. |
| `move_destination_reuses_v23_drop_identity_and_releases_exactly_once` | Managed output binds the V2.3 drop identity and releases each destination environment exactly once. |
| `stable_managed_map_plan_excludes_local_arena_ids` | Isolated local arenas produce byte-identical canonical managed-map plans. |
| `managed_plan_cache_compares_canonical_bytes_on_digest_match` | Forced digest collision with unequal canonical bytes fails closed. |
| `incomplete_wrong_direction_and_retain_contracts_fail_closed` | Unsupported, reversed, incomplete, or Retain-bearing ownership contracts are rejected. |
| `preflight_rejection_preserves_all_source_ownership` | Every global preparation failure preserves source state and cleanup authority. |
| `abstract_and_legalized_managed_traces_are_exact_and_tampering_fails` | Legalized scheduling matches the ownership plan and rejects reordered phases. |
| `move_through_abort_cleans_only_destination_prefix_then_source_suffix` | At `k = 0, 1, length`, move-through abort releases the destination prefix then source suffix with exact balance. |
| `consume_to_trivial_abort_has_no_destination_managed_cleanup_block` | Consume-to-trivial abort has no managed destination-prefix cleanup and releases exactly the source suffix. |
| `abort_preflight_rejects_plan_range_and_descriptor_tampering_before_release` | Abort-plan variant, range, and descriptor tampering are rejected before any release. |
| `stale_abort_ledger_fails_before_first_release` | A stale later release entry is detected before an earlier destination or source obligation is released. |
| `abort_domain_preparation_is_linear_not_quadratic` | Global preflight retains one complete O(N) source/destination release domain rather than one ledger per possible failure prefix. |
| `abort_range_instantiation_at_k_performs_no_allocation` | Selecting a failure prefix moves the already allocated release domain without changing its backing allocation. |
| `abort_range_instantiation_covers_exact_prefix_and_suffix` | Failure at `k` selects destination `[0,k)` followed by source `[k,length)` in deterministic order. |
| `abort_cleanup_has_no_recoverable_exit_after_first_release` | Every bounded failure prefix reaches the destroyed terminal with exact zero ownership balance after cleanup begins. |

The focused command is:

```text
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS=2
cargo +stable-x86_64-pc-windows-msvc test --offline --lib \
    --features heap-vector-pilot compiler::vector_map_managed::tests -j 2
```
