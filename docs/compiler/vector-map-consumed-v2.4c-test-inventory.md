# V2.4C native managed-map test inventory

This inventory records the bounded native and differential claims for V2.4C.
The authoritative executable tests live in
`src/codegen/native_jit/managed_vector_map_kernel.rs`.

| Test | Contract |
|---|---|
| `contract_specialized_native_kernels_execute_exact_success_rc` | Executes MoveThrough, ConsumeToTrivial, and RetainedOutput with exact success RC totals and no runtime ownership dispatch. |
| `native_abort_cleanup_is_exact_at_zero_one_and_length` | Executes every contract at failure prefixes `0`, `1`, and `length`; both partial allocations terminate without publication. |
| `retained_factory_lowerings_preserve_identical_semantics_across_abi_calls` | Requires SSA-live and invocation-context-reload factory strategies to return equal values and semantic bytes under opaque calls. |
| `empty_and_equal_pointer_inputs_preserve_distinct_logical_ownership` | Covers empty vectors and equal pointer bits carried by distinct logical atoms. |
| `observer_faults_are_reported_after_the_native_lifecycle_returns` | Forces trace overflow and callback failure; terminal ownership validation precedes the structured observer error. |
| `native_kernel_identity_is_arena_independent_and_tamper_evident` | Proves stable plan identity across differing local representation IDs and rejects plan bytes or logical source-ID tampering. |
| `abstract_legalized_and_native_success_traces_are_byte_identical` | Requires exact destination and canonical semantic-trace equality across all three successful contracts. |
| `abstract_legalized_and_native_abort_traces_are_byte_identical` | Requires exact canonical semantic-trace equality for every contract at `k = 0`, `1`, and `length`. |
| `concurrent_native_invocations_keep_contexts_and_failures_isolated` | Runs independently compiled native invocations concurrently and checks trace, lease, failure, and RC isolation. |
| `independent_replay_rejects_semantic_and_physical_tampering` | Recomputes a tampered semantic trace digest and mutates physical geometry; independent replay rejects both. |

The focused command is:

```powershell
cargo +stable-x86_64-pc-windows-msvc test `
    --features heap-vector-pilot `
    codegen::native_jit::managed_vector_map_kernel::tests `
    -j 2
```

The focused suite supplements, but does not replace, the full library,
all-target feature check, doctest, requirements-manifest, formatting, and
whitespace validation gates.
