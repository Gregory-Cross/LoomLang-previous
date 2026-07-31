# Managed Vector V2.3E Test Inventory

This inventory covers the bounded cross-tier ownership-trace checkpoint for
`Vector<Callable<I64, I64>>`. It does not claim general managed-collection or
arbitrary-program verification.

## Canonical trace and pre-native tiers

| Test | Contract |
| --- | --- |
| `every_v23e_scenario_has_equal_abstract_and_legalized_semantic_traces` | All six source scenarios independently agree between the abstract ownership interpreter and legalized LIR. |
| `canonical_trace_identity_excludes_pointer_bits_and_local_arenas` | Pointer diagnostics and arena-local identities do not alter canonical semantic bytes. |
| `equal_pointer_bits_keep_distinct_logical_vector_ownership` | Pointer equality never coalesces vector child ownership. |
| `ordinary_borrow_loads_have_zero_rc_and_drop_never_loads_function_ref` | Borrowed get performs exact component loads with zero RC, while drop touches only the managed environment. |
| `verifier_rejects_missing_duplicate_reordered_and_wrong_component_events` | The independent verifier fails closed on incomplete, repeated, early, or wrong-path lifecycle events. |
| `trace_cache_and_differential_comparison_fail_closed` | Digest collision defense compares canonical bytes and differential errors name the first mismatch. |
| `physical_access_tampering_fails_closed` | Classifier offset/type/width/alignment tampering is rejected. |

## Native lifecycle tier

| Test | Contract |
| --- | --- |
| `every_v23e_scenario_has_equal_abstract_lir_and_native_traces` | Abstract, legalized, and native semantic traces are byte-identical for every bounded scenario; native and legalized physical/diagnostic streams also agree. |
| `native_principal_lifecycle_has_exact_rc_and_artifact_tethering_audit` | The principal lifecycle has exact store/load/Retain/Release counts and remains bound to its JIT artifact and drop identity. |
| `equal_pointer_diagnostics_never_coalesce_logical_ownership` | Native equal pointer diagnostics retain two logical vector obligations and end at zero physical RC balance. |
| `callback_failure_and_sink_overflow_do_not_interrupt_native_lifecycle` | Observer overflow/failure is latched; native destruction and RC discharge complete before the harness rejects the run. |
| `native_decoder_rejects_unknown_channels_and_tags` | The independent decoder fails closed on unrecognized native protocol values. |
| `native_trace_is_stable_across_unrelated_compiler_arenas` | Separate arenas with intentionally different local IDs produce identical canonical native semantic traces. |

## Required execution environment

The native tests must link and execute using the supported MSVC Rust toolchain:

```text
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc-v23a
CARGO_BUILD_JOBS=2
cargo +stable-x86_64-pc-windows-msvc test --lib --features heap-vector-pilot \
    codegen::native_jit::managed_vector_trace_kernel::tests -j 2
```

`cargo check --tests` is not a substitute for this execution gate.
