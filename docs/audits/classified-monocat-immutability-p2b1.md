# Classified MonoCat immutability (P2B.1)

## Scope and entry state

P2B.1 begins at `f112e2e7c63244c0e640eefb10e81f28de840639`
(`Restrict MonoCat proof construction authority`). It seals the
representation-classified artifact and moves SSA's hidden-environment feedback
into a lowering-local transaction. It does not introduce `CompilationSession`,
consolidate compiler drivers, or add future semantic phases.

The pre-existing unstaged `src/lib.rs` edit remains outside this checkpoint and
has SHA-256
`466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C`.

## Previous authority inventory

Before P2B.1, all fifteen `LowerableMonoCatModule` fields were public. Callers
could replace the module, selected target, optimization reports, closure and
ownership plans, representation and ABI tables, structure/semantic mappings,
and materialized sum layouts after classification.

| Surface | Previous use | P2B.1 disposition |
|---|---|---|
| Classified module and target | Driver, characterization, and lowering reads | Private fields with shared-reference accessors |
| Optimization reports | Characterization and optimizer reads | Private field with a shared-reference accessor |
| Representation and ABI tables | Lowering and test inspection | Private fields with shared-reference accessors |
| Closure, binder, and ownership plans | Lowering reads plus SSA feedback mutation | Private classified fields; feedback mutation moved to `SsaLoweringInput` |
| Structure and semantic mappings | Classifier publication and fixture inspection | Private fields with shared-reference accessors |
| Materialized sum layouts and indexes | Lowering and sum validation | Private fields with shared-reference accessors |
| `SSALowerer::source` and declarations | Public mutable lowering internals | Private lowering implementation fields |
| `FunctionLoweringContext` | Public internal implementation type | Private lowering implementation type and fields |

Tests which intentionally corrupt physical state continue to do so only after
the LIR or backend-legal boundary. No test-only classified-artifact mutation API
was added.

## Immutable classified artifact

`RepresentationClassifier::classify` and its P2A.2-certified optimizer
candidate path remain the only producers of `LowerableMonoCatModule`. Every
field is private. The public surface consists only of shared-reference accessors
for the complete classified data set:

```text
module
selected_target
optimization_reports
closure_planning
binder_representations
ownership_planning
representations
function_abis
structure_representations
sums
semantic_representations
semantic_sums
materialized_sum_layouts
sum_layout_by_structure
sum_layout_by_semantic
```

There is no mutable accessor, generic decomposition method, raw constructor,
interior-mutability escape hatch, or test-only reconstruction path. `Clone` is
retained for immutable snapshots and crucible comparisons; it grants no
mutation authority over the original artifact.

## SSA lowering authority

`SSALowerer::lower` is the sole public classified-to-LIR transition. It consumes
`LowerableMonoCatModule` and creates `SsaLoweringAccess` inside
`ssa_lowerer.rs`. The access capability is non-cloneable, non-default, and has a
constructor private to that module.

Rust sibling-module visibility requires `SsaLoweringInput` and its accepting
boundary to be `pub(crate)`, but the type is opaque: every field is private to
SSA lowering, it has no general getter or mutation surface, and construction
requires the inaccessible lowering capability. Unrelated modules can neither
construct nor inspect it.

The lowering input owns a snapshot of every classified authority needed by
lowering and retains the exact selected target, optimizer report, representation
identity, callable/ABI identity, and sum-layout identity. `SSALowerer`, its
function declarations, and `FunctionLoweringContext` now keep their fields
private.

## Hidden-environment feedback transaction

The existing algorithm is preserved:

```text
immutable classified artifact
    -> private SsaLoweringInput
    -> provisional LIR
    -> HiddenEnvironmentEffects
    -> no unsafe StackCandidate: publish provisional LIR
    -> unsafe StackCandidate:
         promote exactly those private plans to RcHeap
         recompute private ownership planning once
         lower again
         recompute final hidden-environment effects
         publish final LIR
```

The no-promotion branch returns the provisional LIR without rebuilding and
without ownership reanalysis. The promotion branch contains one ownership
reanalysis site after all identified plans have been promoted. Any error drops
the private working state and publishes no partial LIR.

## Classified versus finalized physical truth

The two plan tables intentionally have different authority:

```text
LowerableMonoCatModule::closure_planning()
    representation-classification output;
    may contain provisional StackCandidate storage

LirModule::closure_planning
    lowering-finalized physical storage after hidden-environment feedback;
    unsafe provisional plans may be RcHeap
```

A safe immediate-use closure remains `StackCandidate` in both artifacts. The
higher-order escape crucible preserves `StackCandidate` in an untouched
classified clone while the finalized LIR contains `RcHeap`. Both paths preserve
the exact selected-target and representation-table identities.

## Optimizer candidate compatibility

`CertifiedOptimizerCandidate` still crosses the shared signing checks and
produces the same immutable classified artifact as production classification.
Physical candidate costing calls `SSALowerer::lower`; it receives no raw tuple
or mutation bypass. Candidate classification and lowering operate on detached
state, so failure cannot mutate the live optimized module.

## Architecture and behavioral guards

The focused architecture test verifies that the classified declaration has no
public fields, that classification has the sole publication literal, that no
generic mutable/decomposition APIs exist, and that `SSALowerer::lower` is the
public transition through `SsaLoweringAccess`. It also fixes the feedback shape
to one ownership-reanalysis site after the no-promotion early return.

Behavioral crucibles prove safe and unsafe stack decisions, preservation of an
untouched classified snapshot, target and representation identity, unchanged
ownership planning on the no-promotion path, finalized promotion on the unsafe
path, LIR validation, and native behavior.

## Deferred work

P2B.2 remains responsible for `CompilationSession`, `CompilerPipeline`, and
canonical driver consolidation. P2B.1 does not change driver ordering, public
compilation result/report packaging, LIR validation, or storage legalization.

**Later history:** P2B.2 introduced the immutable session and canonical
MonoCat-to-LIR driver. It also removed the redundant clone-on-consume by moving
classified fields into the private SSA transaction and centralized optimizer
report ownership in `LoweredCompilation`. See
`docs/audits/canonical-monocat-lir-driver-p2b2.md`.

## Validation

The final matrix uses
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc` and
`CARGO_BUILD_JOBS=2`.

| Command | Result |
|---|---|
| `cargo test --lib -j 2` | Passed: 213 tests |
| `cargo test --test characterization -j 2` | Passed: 5 tests |
| `cargo test --test lir_golden -j 2 -- --test-threads=1` | Passed: 24 tests |
| `cargo test --test native_jit -j 2 -- --test-threads=1` | Passed: 64 tests |
| `cargo test --test negative_abi -j 2` | Passed: 2 tests |
| `cargo test --test storage_legalization -j 2` | Passed: 3 tests |
| `cargo test --all-targets -j 2` | Passed: 213 library, 5 characterization, 24 golden, 64 native, 2 negative-ABI, and 3 storage-legalization tests |
| `cargo test --features categorical-egraph-pilot -j 2` | Passed: 263 library, 5 characterization, 24 golden, 65 native, 2 negative-ABI, 3 storage-legalization, and 4 doctests |
| `cargo test --features heap-vector-pilot -j 2` | Passed: 447 library, 5 characterization, 24 golden, 65 native, 2 negative-ABI, 3 storage-legalization, 4 ordinary doctests, and 5 vector compile-fail doctests |
| `cargo test --all-features -j 2` | Passed: 607 library, 5 characterization, 24 golden, 66 native, 2 negative-ABI, 3 storage-legalization, 4 ordinary doctests, and 5 vector compile-fail doctests |
| `cargo xtask spec-check manifest` | Passed |
| `cargo fmt --all -- --check` | Passed |
| `git diff --check` | Passed |

No LIR snapshot update is authorized by this checkpoint.
