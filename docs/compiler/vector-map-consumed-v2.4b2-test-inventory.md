# Retained managed output map V2.4B2 test inventory

This inventory covers the bounded
`Vector<I64> -> Vector<Callable<I64, I64>>` retained-output path.

| Test | Contract |
| --- | --- |
| `two_element_retained_output_map_structurally_assembles_callable_and_retains_once` | The mapper produces only `FunctionRef`; the factory supplies `EnvironmentRef`; every output receives one Retain and distinct ownership. |
| `retained_destination_outlives_factory_and_reuses_v23_drop_identity` | After the map lease and caller borrow end, the destination remains independently owned and uses V2.3 destruction. |
| `equal_factory_pointer_bits_produce_distinct_atoms_and_balanced_drop` | Equal environment bits never coalesce per-element ownership or RC obligations. |
| `empty_retained_output_map_keeps_factory_lease_through_publication` | Empty mapping performs zero mapper/RC work while preserving the lease through destination publication. |
| `retained_output_plan_and_factory_contract_are_stable_across_local_arenas` | Plan and factory-contract canonical bytes exclude local representation IDs. |
| `stable_retained_output_trace_excludes_local_borrow_ids_and_pointer_bits` | Stable trace identity excludes borrow-region IDs, transaction atoms, and pointer bits. |
| `retained_output_plan_cache_fails_closed_on_digest_collision` | Equal digest with unequal canonical plan bytes fails closed. |
| `preflight_rejects_source_factory_and_contract_tampering_without_mutation` | Source, factory, projection, and contract failures occur before mutation or Retain. |
| `managed_source_unsupported_destination_and_effectful_mapper_fail_closed` | Managed sources, inexact/multi-managed destinations, and effectful mappers are rejected during plan derivation. |
| `structural_lir_schedule_matches_abstract_trace_and_rejects_spoofing` | Abstract and LIR structural traces agree; Retain before lineage validation is rejected. |
| `factory_lease_cfg_is_path_sensitive_and_preserves_caller_borrow` | Success and abort discharge only the transaction lease; root-invalidating actions inside it fail. |
| `retained_output_abort_releases_exact_exclusive_prefix_at_every_boundary` | Abort releases exactly `[0,k)` for `k = 0, 1, length-1, length`, then frees destination before source. |
| `abort_preflight_rejects_inclusive_loop_counts_factory_and_descriptor_tampering` | Inclusive bounds and count, factory, descriptor, or range tampering fail before release. |
| `stale_retained_output_abort_ledger_fails_before_first_release` | A stale later obligation is detected before an earlier prefix release. |
| `abort_lir_rejects_free_reordering_before_cleanup_execution` | Destination/source free ordering is statically validated. |

Retained-output preparation now constructs its complete destination release
domain before entering `Mapping`. The same immutable domain is moved into the
failure-specific token; selecting `[0,k)` performs no address recomputation,
hash insertion, or capacity growth. The B1 named linear-domain crucibles cover
the shared range-instantiation contract, while
`retained_output_abort_releases_exact_exclusive_prefix_at_every_boundary`
exercises retained-output boundaries.

The focused command is:

```text
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS=2
cargo +stable-x86_64-pc-windows-msvc test --offline --lib \
    --features heap-vector-pilot compiler::vector_map_retained::tests -j 2
```
