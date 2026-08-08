# Canonical native compilation — P2B.3B

## Checkpoint

- Starting commit: `d1931de839834f0eec1a8f2640773c8c1e1bcb09`
  (`Add canonical legalized compilation result`)
- Scope: consuming backend-legal-to-native result transition and explicit AOT
  recovery boundary
- Protected user edit: `src/lib.rs`, SHA-256
  `466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C`

## Canonical native result

`LegalizedCompilation::compile_jit(self)` consumes the exact
`BackendLegalLirModule` and invokes ordinary unobserved production JIT
compilation once. It publishes a sealed `NativeCompilation` containing only:

```text
JitArtifact
exact EGraphOptimizationReports
```

The `JitArtifact` retains, as one inseparable authority bundle:

```text
exact SelectedTarget
exact OwnershipValidationReport
exact BackendCleanupValidationReport
exact NativeCleanupEmissionReport
native code, exports, and structural emission audits
```

The wrapper has private fields, immutable shared accessors, concise
non-exhaustive debug output, and no raw constructor, decomposition API,
mutable accessor, default, serialization, or independent proof-report fields.
The artifact remains deliberately `!Send + !Sync`.

`CompilerPipeline::compile_jit` composes exactly:

```text
compile_to_backend_legal
    -> LegalizedCompilation::compile_jit
```

Structured errors preserve the exact lower/validate/legalize/native/target/
authority stage. Equal physical layouts with distinct target identities do not
compare equal. A failed native compilation publishes no wrapper and does not
alter a reusable compilation session.

## Report consistency and publication

Native compilation consumes the backend-legal artifact only after native
emission has produced its complete cleanup report. Before publication,
`JitArtifact::validate_retained_authority` verifies exact target integrity,
compatible logical/backend/native function coverage, per-function identities,
emitted audits and CLIF, and proof authority for every export and function
address. An authority mismatch returns `NativeArtifactAuthorityError`; it does
not publish a partially certified artifact.

## Execution-proof separation

`NativeCompilation` is a compilation result, not an invocation result.
Ordinary production compilation uses `NativeObservationMode::Disabled`.
Recoverable observed-execution evidence remains invocation-local through the
existing prepared/executed/finalized session. Process-fatal invalid-sum
evidence remains child-process evidence. Neither proof is cached, invented, or
stored in `NativeCompilation`.

## Native-path inventory

| Surface | Disposition |
| --- | --- |
| `CompilerPipeline::compile_jit` | Canonical production source/MonoCat-to-native composition |
| `LegalizedCompilation::compile_jit` | Canonical consuming backend-legal-to-native transition |
| `native_jit::compile` | Current lower-level phase boundary for controlled backend fixtures |
| `native_jit::compile_observed` | Compiler-private/test-only observed execution support |
| Native artifact/runtime/emitter modules | Current implementation behind the canonical transition |
| `tests/native_jit.rs` direct compilation | Controlled malformed-artifact, observation, fatal-child, dictionary, vector, and map fixtures |
| Managed-vector/map kernels | Dedicated ownership-trace crucibles, not general compiler drivers |
| `codegen::Backend` raw-LIR trait | Legacy interface retained for historical modules; not implemented by AOT |
| Commented `cranelift_backend` module | Disconnected historical implementation clue; not production authority |
| `link_executable` helper | Historical AOT/linking clue requiring a separately recovered contract |

No lower-level native fixture was rewritten merely to hide its phase-local
purpose. Architecture guards ensure the canonical driver cannot select a host,
request observation, or invoke generated code.

## AOT boundary

`AotBackend` is a compiled public boundary with exact availability:

```text
AotBackendAvailability::HistoricalRecoveryRequired
AotBackendError::HistoricalRecoveryRequired
```

Its operation accepts `BackendLegalLirModule`, never raw `LirModule`, and
always returns the structured recovery error. It writes no object, calls no JIT
fallback, and publishes no success artifact. A future AOT implementation must
be recovered as a separate backend/proof chain consuming the same
backend-legal authority.

## Crucibles

Focused tests prove exact report and target retention, session isolation,
equal-layout/distinct-identity target rejection, structured non-host failure,
enabled optimizer report retention, representative scalar/sum/escaping-closure
source compilation, sealed result construction, and explicit AOT refusal.

Existing native integration tests continue to cover scalar execution,
closures, recursion, recoverable failure, fatal invalid sums, stack and heap
dictionaries, managed vectors, and managed-map ownership behavior.

## Validation

The stable MSVC matrix uses:

```text
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS=2
```

The complete checkpoint matrix passed:

| Validation surface | Result |
| --- | --- |
| Complete library suite | 343 passed |
| Focused LIR validator suite | 47 passed |
| Focused ownership validator suite | 38 passed |
| Characterization suite | 7 passed |
| LIR golden suite | 24 passed |
| Storage integration suite | 4 passed |
| Negative ABI suite | 2 passed |
| Native JIT, one test thread | 65 passed |
| Native JIT, two test threads | 65 passed |
| All targets | Passed |
| `categorical-egraph-pilot` | 394 library and 66 native-JIT tests passed; integration tests and doctests passed |
| `heap-vector-pilot` | 578 library tests passed; integration tests and doctests passed |
| All features | 738 library and 67 native-JIT tests passed; integration tests and doctests passed |
| Manifest conformance | Passed |
| Formatting check | Passed |
| Diff whitespace check | Passed |

No LIR golden snapshots changed. The output contained only pre-existing
warnings; P2B.3B introduced no accepted test failure or bypass.
