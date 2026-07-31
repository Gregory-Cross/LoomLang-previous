# Consumed vector map V2.4A test inventory

This inventory covers only fixed-size direct trivial element maps.

| Test | Contract |
| --- | --- |
| `all_four_direct_trivial_map_plans_keep_source_and_destination_geometry_separate` | The full I64/product representation matrix has independent classifier geometry. |
| `consumed_map_plan_is_stable_across_unrelated_local_arenas` | Changed local product representation IDs do not alter canonical plan identity. |
| `managed_unresolved_and_ineligible_mapper_plans_fail_closed` | Managed, unresolved, and operationally ineligible maps are rejected before allocation. |
| `target_sized_destination_allocation_proves_header_payload_and_limits` | Complete destination layout checks header, alignment, payload, target, allocator, and prefix limits. |
| `independent_live_allocations_reject_overlap_and_accept_adjacency` | Equal or overlapping ranges fail while exact adjacency is admitted. |
| `complete_preflight_and_abandon_leave_the_source_published` | Preparation and abandonment are read-only over source authority. |
| `every_preflight_rejection_preserves_source_authority` | Ownership, borrow, capability, and layout failures cannot consume the source. |
| `stable_plan_cache_fails_closed_on_forced_digest_collision` | Equal digests with unequal canonical bytes are rejected. |
| `abstract_legalized_and_native_execution_agree_for_the_full_representation_matrix` | All four maps have exact value/event agreement and zero RC across abstract, LIR, and JIT tiers. |
| `empty_maps_free_the_source_before_publishing_an_empty_destination` | Empty maps make no component access and preserve lifecycle order. |
| `semantic_commit_consumes_the_source_and_publishes_only_the_destination` | The source becomes unobservable and destroyed; only the complete destination publishes. |
| `legalizer_rejects_phase_reordering_and_prefix_tampering` | Reordered phases, duplicate prefix advancement, and early publication fail closed. |

The focused command is:

```text
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler
CARGO_BUILD_JOBS=2
cargo +stable-x86_64-pc-windows-msvc test --offline --lib \
    --features heap-vector-pilot compiler::vector_map_consumed::tests -j 2
```
