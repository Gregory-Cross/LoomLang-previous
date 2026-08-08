# Canonical legalized compilation — P2B.3A

## Checkpoint

- Starting commit: `2cd18fd491f662eafe64a12267bcecc25044d77d`
  (`Prove process-fatal invalid-sum execution`)
- Scope: canonical consuming validation-to-storage-legal result transition
- Protected user edit: `src/lib.rs`, SHA-256
  `466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C`

## Prior result surfaces

Before this checkpoint, `CompilerPipeline::lower_to_lir` returned
`LoweredCompilation`, and `LoweredCompilation::validate_lir` returned
`ValidatedCompilation`. Production callers could then extract the sealed
`OwnershipValidatedLirModule`, while storage and native fixtures invoked
`legalize_storage` directly. `BackendLegalLirModule` already retained the exact
logical ownership and backend cleanup reports, but the canonical pipeline did
not yet retain optimizer reports beside that backend artifact.

The lower-level transition remains correct and available for phase-local and
malformed-artifact fixtures. No raw-LIR overload, caller-supplied report, or
test-only result constructor was added.

## LegalizedCompilation authority

`LegalizedCompilation` is a public, `#[must_use]`, backend-neutral result with
two private fields:

```text
BackendLegalLirModule
EGraphOptimizationReports
```

Shared accessors expose the backend artifact, exact optimizer reports, and the
selected target delegated from the backend artifact. Compiler-private shared
inspection delegates to the backend artifact's retained logical ownership and
backend cleanup reports. Neither report is copied into a wrapper field.

There is no public struct-literal construction, raw `from_parts`, mutable
accessor, decomposition API, default/serialization implementation, interior
mutability, JIT object, function pointer, machine address, or Cranelift entity.
Debug output is concise and non-exhaustive.

## Consuming transition and target inheritance

The canonical transition is:

```text
ValidatedCompilation
    -- legalize(self) -->
LegalizedCompilation
```

It records the exact inherited target, moves the existing
`OwnershipValidatedLirModule` into `legalize_storage`, moves the original
optimizer reports into the result, and verifies that the backend artifact still
has the exact `SelectedTarget`. Equal physical layouts with distinct native
target identities are rejected. No host target is selected or reconstructed.

`LegalizationTransitionError` retains `LegalizationError` as its source and
distinguishes `StorageLegalization` from `FinalTargetVerification`. Failure
publishes no partial wrapper.

## Report retention

Storage legalization remains the sole authority that opens the logical proof.
It moves the exact ownership report into `BackendLegalLirModule`, derives and
publishes the exact backend cleanup report, and validates both against the
backend module and target. `LegalizedCompilation` preserves that artifact
unchanged and offers no operation that can replace either report.

The impossible malformed states—missing reports, mismatched report functions,
or detached target authority—remain rejected at the existing sealed backend
validation boundary. P2B.3A does not add a fixture-only constructor to mint
those states.

## Canonical pipeline composition

`CompilerPipeline::compile_to_backend_legal` performs exactly:

```text
lower_to_lir
validate_lir
legalize
```

Each transition occurs once. `BackendCompilationPipelineError` preserves the
underlying structured error and reports one of `MonoCatToLir`, `LirValidation`,
`StorageLegalization`, or `FinalTargetVerification`. The method neither selects
the host nor invokes native JIT or AOT.

No `Linker` shortcut was added. Direct
`link_unclassified -> compile_to_backend_legal` composition is already clear,
and duplicating source-path orchestration would add no current production value.

## Compatibility extraction disposition

No `into_backend_legal_lir`, `into_parts`, split, or report-extraction method
was added. Current backend-specific fixtures intentionally remain on the
lower-level `legalize_storage` phase boundary. P2B.3B can add the single
consuming native transition without first discarding optimizer or proof
authority.

## Crucibles and architecture guards

Focused unit tests prove:

- consuming legalization retains exact target and optimizer disposition;
- both sealed reports remain consistent and reachable only through immutable
  compiler-private delegation;
- equal-layout, distinct-identity targets fail final verification;
- one session legalizes independent programs without result leakage;
- structured validation/legalization errors retain exact stages and sources;
- result fields are private and contain no duplicated reports or native types;
- `legalize` has no target argument and calls storage legalization once;
- canonical composition calls each transition exactly once and contains no
  host selection, JIT, or AOT invocation.

The integration crucible runs representative source programs through the new
canonical result: scalar arithmetic, captured closure, captured tail recursion,
recoverable division, recoverable recursive call, materialized sum with fatal
default authority, and escaping heap closure. Existing storage and native
fixtures continue to cover stack/heap dictionaries, recoverable cleanup,
fatal invalid-sum execution, and backend-specific malformed artifacts without
being forced through source compilation.

## AOT neutrality and later P2B.3B history

`LegalizedCompilation` is consumable by a future native or AOT transition but
contains no execution state. AOT remains explicitly intended and unsupported;
it is not silently treated as implemented or removed from the architecture.

P2B.3B subsequently added a canonical `NativeCompilation` retaining:

```text
JitArtifact
exact selected target
exact optimization reports
logical ownership report (inside JitArtifact authority)
backend cleanup report (inside JitArtifact authority)
native cleanup-emission report (inside JitArtifact authority)
```

The native result is produced by ordinary unobserved compilation. Optional
recoverable-execution proofs remain per invocation, and process-fatal proofs
remain child-process evidence; neither is stored in the compilation result.
P2B.3A itself made no JIT execution claim.

## Validation

The stable MSVC matrix uses
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc` and
`CARGO_BUILD_JOBS=2`.

| Gate | Result |
| --- | --- |
| Complete library suite | 337 passed |
| LIR validator focus | 47 passed |
| Ownership validator focus | 38 passed |
| Pipeline characterization | 7 passed |
| LIR golden suite | 24 passed |
| Storage legalization | 4 passed |
| Native JIT, one test thread | 64 passed |
| Native JIT, two test threads | 64 passed |
| Negative ABI | 2 passed |
| All targets | passed |
| `categorical-egraph-pilot` | passed |
| `heap-vector-pilot` | passed |
| All features | passed |

Manifest conformance, formatting, source guards, and Git whitespace checks also
passed. No snapshots changed. Existing unrelated compiler warnings remain
outside this checkpoint.
