# RC-1B Release Source Cleanup Audit

## Scope and starting authority

RC-1B started from `ae7dfd9abae4048724ded3bea855115bc152165f`
(`Harden native host ownership boundaries`) in the isolated
`Loom-release-repair` clone with repository-local `core.autocrlf=false`.
The entry baseline was green: 346 library tests and both 65-test native-JIT
runs passed. This checkpoint does not change compiler semantics, AOT
availability, Cargo dependencies, golden files, or public documentation.

## Reference audit

The pre-deletion search covered `Cargo.toml`, `src`, `tests`, retained examples,
active feature declarations, and compiler entrypoints.

| Candidate | Exact reachability result | Disposition |
| --- | --- | --- |
| `src/greedoid/**` | No production, integration-test, example, or feature reference outside its own module. Modern pilots reference only `compiler::{certified_matroid, laminar_matroid, matroid_budget, laminar_budget}`. | Deleted |
| `src/mae/**` | Only the public `lib.rs` declaration made the placeholder module reachable. | Deleted |
| `src/sre/**` | Only the public `lib.rs` declaration made the placeholder module reachable. `loomlab::tsp::sre` is a separate current nested module. | Deleted |
| obsolete categorical/direct Cranelift backend files | No active module declaration. The old Cranelift backend referenced only the old codegen state and `stdlib_ffi`. | Deleted |
| lifetime and lifetime-verifier stubs | Reachable only through `compiler/mod.rs`; no current pipeline consumer. | Deleted |
| `src/stdlib/**` | Reachable only through `pub mod stdlib` in `lib.rs`; no parser, interpreter, native-JIT, active-feature, integration-test, or retained-example consumer. | Deleted |
| inline legacy runtime in `codegen/mod.rs` | Its raw-pointer carrier and `loom_range`/`loom_map`/`loom_sum` exports had no caller outside the disconnected `stdlib_ffi` declarations. | Deleted from the current codegen surface |
| `src/codegen/stdlib_ffi.rs` | `DISCONNECTED_LEGACY`: no active declaration or current backend consumer. Its only implementation consumer was the deleted `cranelift_backend.rs`; the remaining mention was a commented pseudo-declaration. | Deleted |

The current native JIT remains canonical. `AotBackend` remains present and
returns `HistoricalRecoveryRequired`; no historical AOT or runtime source was
copied into the compiler.

## Removed files and module surfaces

Deleted files:

- `src/greedoid/{mod,greedoid,matroid,transformation_greedoid}.rs`
- `src/mae/{mod,pipeline,representation_selector}.rs`
- `src/sre/{mod,distortion,fingerprint,structure_type}.rs`
- `src/codegen/{categorical_backend,cranelift_backend,cranelift_codegen_state,stdlib_ffi}.rs`
- `src/compiler/{lifetime,lifetime_verifier}.rs`
- `src/stdlib/mod.rs`
- `src/stdlib/primitives.rs`
- `src/stdlib/functors/binary_decomposition.loom`
- `src/stdlib/implementations/{geometry,real}.loom`

Removed declarations and pseudo-authority:

- `lib.rs`: `greedoid`, `mae`, `sre`, and `stdlib`
- `compiler/mod.rs`: `lifetime`, `lifetime_verifier`, and the
  `AllocationPlan`/`AllocationStrategy` re-export
- `codegen/mod.rs`: commented old Cranelift and `stdlib_ffi` declarations
- `codegen/mod.rs`: the disconnected raw-pointer carrier/collection runtime

The current feature-gated compiler matroid declarations are retained unchanged.

## Complete-i64 rational normalization

`Value::try_rational` widens both inputs to `i128`, normalizes the denominator
sign there, computes the GCD over `u128` magnitudes, reduces exactly, and uses
checked conversion back to the existing `i64/i64` representation. It never
negates or takes a signed absolute value of `i64::MIN` in `i64` arithmetic.

Zero denominator preserves the existing error. Mathematically valid reduced
results outside the stored representation also return `Err`: notably
`i64::MIN / -1` has numerator `2^63`, while `1 / i64::MIN`,
`-1 / i64::MIN`, and `i64::MAX / i64::MIN` require positive denominator
`2^63`. Reducible boundaries remain representable:
`i64::MIN / i64::MIN = 1/1` and `0 / i64::MIN = 0/1`.

## CLI and line-ending authority

The CLI banner now derives its displayed version from
`env!("CARGO_PKG_VERSION")`; the current displayed version is `0.1.0`.

The two exact multiline storage-boundary assertions in the validated-LIR
source architecture guard now normalize loaded source from CRLF to LF before
matching. Their exact semantic snippets are unchanged. A focused regression
proves LF and CRLF inputs normalize to identical architecture-check text.
No Git-global setting or production behavior changed.

## Removed dead-subsystem tests

All entries below are classified `REMOVED_DEAD_SUBSYSTEM_TEST`.

- Historical greedoid/matroid prototype (13):
  `test_greedoid_length_limit`, `test_greedoid_empty_feasible`,
  `test_greedoid_accessibility`, `test_greedoid_order_matters`,
  `test_greedoid_greedy_complexity`,
  `test_partition_matroid_transformation_conflicts`,
  `test_matroid_empty_independent`, `test_matroid_hereditary_property`,
  `test_matroid_exchange_axiom`, `test_partition_matroid_respects_partitions`,
  `test_matroid_greedy_optimality`, `test_matroid_rank`, and
  `test_matroid_optimized_algorithm_faster`.
- Legacy `src/stdlib/primitives.rs` (7): `test_int_operations`,
  `test_bool_operations`, `test_string_operations`, `test_string_char_at`,
  `test_string_substring`, `test_string_equals`, and
  `test_rational_operations`.
- Inline legacy codegen runtime (9): `test_option`, `test_result`, `test_list`,
  `test_pair`, `test_triple`, `test_range`, `test_map`, `test_sum`, and
  `test_sum_of_squares`.

The removed `.loom` prototype source also contained one embedded historical
test declaration; it was not a Cargo/Rust test in the baseline inventory.
`CANONICAL_TEST_REGRESSION = 0`: named integration suites and active-feature
inventories are unchanged and are reconciled by the RC-1B validation matrix.

## Validation and canonical inventory reconciliation

All required RC-1B commands completed successfully with the MSVC stable
toolchain, `CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-release-repair`, and
`CARGO_BUILD_JOBS=2`. No golden snapshot was updated.

| Validation surface | Result |
| --- | --- |
| Workspace check and workspace tests | Passed |
| Default library inventory | 321 passed: entry 346 - 29 dead-subsystem tests + 4 focused RC-1B tests |
| LIR validator focus | 47 passed |
| LIR ownership-validator focus | Passed |
| Characterization integration | 7 passed |
| LIR golden integration | 24 passed |
| Storage-legalization integration | 4 passed |
| Negative-ABI integration | 2 passed |
| Native JIT, one test thread | 65 passed |
| Native JIT, two test threads | 65 passed |
| All targets | Passed |
| `categorical-egraph-pilot` | 372 library tests and 66 native-JIT tests passed |
| `heap-vector-pilot` | 556 library tests and 66 native-JIT tests passed |
| All features | 716 library, 67 native-JIT, 24 LIR-golden, 7 characterization, 4 storage-legalization, 2 negative-ABI, 1 CLI, and 5 doc tests passed |
| Manifest conformance | `spec-check manifest: passed` |
| Formatting and diff whitespace | Passed |

The four focused default-library additions are two complete-domain rational
normalization tests, one release-source architecture guard, and one CRLF/LF
normalization regression. The CLI version test is a binary-target test and is
therefore not part of the 321-test default library count. Named canonical
integration suites remain present and green across the required configurations.

## Deferred reconciliation

Contributor-facing and publication documentation may still describe removed
historical surfaces. That public-document reconciliation is explicitly
deferred until after RC-1B review.
