# Canonical MonoCat-to-LIR driver (P2B.2)

## Scope and entry state

P2B.2 begins at `080ccdd784c4f907588edf9b40fe32ca774666b8`
(`Make classified MonoCat artifacts immutable`). It centralizes only the proof
states currently implemented between `MonomorphizedMonoCatProgram` and
`LirModule`. LIR validation, storage legalization, backend compilation, and
executable linking remain explicit downstream boundaries.

The pre-existing unstaged `src/lib.rs` edit remains outside this checkpoint.
Its required SHA-256 is
`466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C`.

## Previous orchestration inventory

The current-HEAD inventory classified direct phase calls before refactoring as
follows.

| Location | Previous role | P2B.2 disposition |
|---|---|---|
| `compiler/linker.rs` | Production source-to-LIR orchestration | Delegates to `CompilerPipeline` after `link_unclassified` |
| `compiler/layout_translator.rs` | Legacy production-compatible raw MonoCat-to-LIR chain | Thin host-default `CompilerPipeline` wrapper |
| `compiler/categorical_egraph.rs` candidate costing | Certified optimizer candidate transaction | Retained; deliberately does not recurse through the production pipeline |
| `compiler/categorical_egraph.rs`, `evidence.rs`, `monomorphization.rs`, `representation_classifier.rs`, `semantic_signature.rs`, `ssa_lowerer.rs`, and `option_fusion.rs` tests | Phase-local validation and deliberately late fixtures | Retained as focused pass tests |
| `tests/lir_golden.rs` | Controlled derivation and deterministic LIR fixture authority | Retained as a controlled phase fixture |
| `tests/native_jit.rs`, `negative_abi.rs`, and `storage_legalization.rs` | Later-phase, malformed-artifact, ABI, and backend fixtures | Retained; not forced through source compilation |
| `tests/characterization.rs` | Explicit typestate-boundary characterization | Retained |
| `examples/categorical_egraph_benchmark.rs` | Optimizer-specific benchmarking and candidate analysis | Retained as explicit phase instrumentation |
| `src/main.rs` | CLI placeholder only | No orchestration existed |

After P2B.2, ordinary production compilation has one implemented
MonoCat-to-LIR driver. Direct pass entrypoints remain available because they
are proof boundaries, not alternative production drivers.

## Compilation session authority

`CompilationSession` is immutable and contains exactly:

```text
SelectedTarget
CategoricalEGraphConfig
```

Both fields are private and exposed only by shared-reference accessors.
`for_target` pairs an exact target with the default optimizer policy;
`host_default` selects the host once and delegates to `for_target`. The exact
pipeline performs no implicit target selection.

The session is reusable because it owns policy only. Module graphs, arena IDs,
optimization reports, representation tables, closure plans, ownership plans,
and candidate state remain compilation-local.

## Canonical phase sequence

`CompilerPipeline::lower_to_lir` consumes one
`MonomorphizedMonoCatProgram` and executes:

```text
EvidenceErasedMonoCatProgram::validate
    -> semantic_signature::derive
    -> optimize_categorical_module_for_target
    -> TargetSignedMonoCatProgram::validate
    -> RepresentationClassifier::classify
    -> SSALowerer::lower
    -> exact final target verification
    -> LoweredCompilation
```

Disabled optimization remains an explicit consuming transition and publishes
`DisabledPassThrough` reports. Target signing inherits the optimizer-bound
target; no later caller supplies it again. The pipeline publishes no partial
result on failure.

No callable-materialization, effect, usage, duplication, or linearity proof
state is claimed. Those semantic boundaries require their own implementations
before they can enter the chain.

## Structured errors

`CompilerPipelineError` preserves each phase error as its source and reports one
`CompilerPipelineStage`:

```text
EvidenceValidation
SemanticSignatureDerivation
CategoricalOptimization
TargetSigning
RepresentationClassification
SsaLowering
FinalTargetVerification
```

Signing and classification remain distinct even though both currently use
`ClassificationError`. Linker context wraps, rather than stringifies, the
pipeline error, so the structured source chain remains available.

## Lowered compilation contract

`LoweredCompilation` privately owns:

```text
LirModule
the exact EGraphOptimizationReports cloned from the optimized artifact
```

The reports are retained before signing consumes the optimized proof state;
they are not reconstructed from LIR. Shared accessors expose LIR, reports, and
the LIR-embedded target. `into_lir` is the one compatibility extraction and
intentionally discards the separately retained report object. There is no
mutable LIR accessor or generic decomposition API.

## Target propagation

`CompilationSession` supplies the exact `SelectedTarget` once at categorical
optimization. Signing, classification, and SSA lowering inherit it. Final
publication compares the LIR target with the session target. A crucible uses
two targets with byte-identical layouts but different native identities and
proves they remain distinct.

Native JIT tests continue to use host targets. Synthetic targets are inspected
only at the target-independent LIR boundary.

## Linker and compatibility delegation

`Linker::link_unclassified` remains the parsing, import, binding, elaboration,
and monomorphization boundary. `link_compilation` does only:

```text
link_unclassified
CompilerPipeline::lower_to_lir
```

`Linker::link` creates one host-default session. `link_for_target` creates one
exact-target session. Both delegate to `link_compilation` and use `into_lir`.

`layout_translator::translate` packages its existing raw module/structure pair
as `MonomorphizedMonoCatProgram`, creates one host-default session, delegates to
the same pipeline, and returns LIR for compatibility. It no longer contains a
private manual phase chain.

## Clone-on-consume removal

P2B.1 consumed `LowerableMonoCatModule` but copied every owned table through
shared accessors. P2B.2 moves each field from the classified artifact in
`representation_classifier.rs` into opaque `SsaLoweringInput::accept_parts`.
The optimizer report is no longer carried into SSA because
`LoweredCompilation` retains it at the driver boundary.

The lowering transaction remains opaque and capability-gated. SSA may still
clone individual tables into provisional and final LIR publication; the
redundant whole-artifact clone at boundary entry is gone. Hidden-environment
feedback semantics are unchanged.

## Architecture and behavioral guards

Focused guards prove:

- private session and result fields;
- no mutable result or generic decomposition API;
- complete canonical phase order exactly once;
- no host selection inside `lower_to_lir`;
- Linker and translator delegation with no direct phase calls;
- move-based SSA input construction;
- exact target/report preservation and `into_lir` behavior;
- session reuse without compilation-state leakage;
- failure followed by success on the same session;
- evidence and semantic-derivation stage reporting;
- distinct identities for equal-layout targets;
- unchanged stack-candidate feedback and optimizer candidate isolation through
  the pre-existing P2B.1 and optimizer crucibles.

## Deferred boundaries

P2B.3 is intentionally deferred until LIR structural and CFG validation is
hardened. This checkpoint does not canonize the known-incomplete validator as a
backend-authority transition and does not route JIT or AOT through a new final
driver.

## Validation

The final matrix uses
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc` and
`CARGO_BUILD_JOBS=2`.

| Command | Result |
|---|---|
| `cargo test --lib -j 2` | Passed: 221 tests |
| `cargo test --test characterization -j 2` | Passed: 5 tests |
| `cargo test --test lir_golden -j 2 -- --test-threads=1` | Passed: 24 tests |
| `cargo test --test native_jit -j 2 -- --test-threads=1` | Passed: 64 tests |
| `cargo test --test negative_abi -j 2` | Passed: 2 tests |
| `cargo test --test storage_legalization -j 2` | Passed: 3 tests |
| `cargo test --all-targets -j 2` | Passed: 221 library, 5 characterization, 24 golden, 64 native, 2 negative-ABI, and 3 storage-legalization tests |
| `cargo test --features categorical-egraph-pilot -j 2` | Passed: 272 library, 5 characterization, 24 golden, 65 native, 2 negative-ABI, 3 storage-legalization, and 4 doctests |
| `cargo test --features heap-vector-pilot -j 2` | Passed: 456 library, 5 characterization, 24 golden, 65 native, 2 negative-ABI, 3 storage-legalization, 4 ordinary doctests, and 5 vector compile-fail doctests |
| `cargo test --all-features -j 2` | Passed: 616 library, 5 characterization, 24 golden, 66 native, 2 negative-ABI, 3 storage-legalization, 4 ordinary doctests, and 5 vector compile-fail doctests |
| `cargo xtask spec-check manifest` | Passed |
| `cargo fmt --all -- --check` | Passed |
| `git diff --check` | Passed (only Git's expected LF-to-CRLF working-copy notices) |

No LIR snapshot update is authorized by this checkpoint.
