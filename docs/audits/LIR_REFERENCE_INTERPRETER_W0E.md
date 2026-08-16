# W0-E Canonical Pipeline and Interpreter Audit

## Result

The current source compiler has one canonical MonoCat-to-LIR route through
`CompilationSession` and `CompilerPipeline`. Compatibility entry points on
`Linker` delegate to that route. Logical interpretation now validates the
complete immutable LIR module before execution and enforces deterministic
recursion and step ceilings.

## Reconciled gaps

| Entry finding | Disposition |
| --- | --- |
| `Interpreter::new(&LirModule)` accepted raw LIR | replaced by fallible `Interpreter::validate` |
| no interpreter call-depth ceiling | added exact `max_call_depth` enforcement |
| no interpreter step ceiling | added one step per instruction/terminator |
| primitive profile not final | reconciled by W0-D before this audit |
| generated physical drop glue is not byte-memory interpreted | retained logical drop-plan replay and classified physical glue under backend/native oracle |
| abstract dynamic dictionary lifecycle is not interpreted | not source-reachable in the current canonical profile; required before future enablement |
| AOT | explicitly unsupported; no fallback claim |

## Public-entry classification

| Surface | Classification |
| --- | --- |
| `Linker::link_compilation` | canonical source-to-LIR entry |
| `CompilerPipeline::{lower_to_lir,compile_to_backend_legal,compile_jit}` | canonical phase transitions |
| `Linker::{link,link_for_target}` | delegating compatibility conveniences |
| `Linker::link_unclassified` | pre-pipeline source/import frontend boundary |
| `SSALowerer::lower` | capability-gated internal pass boundary |
| `OwnershipValidatedLirModule::validate` | consuming proof constructor |
| `Interpreter::validate` | immutable validated reference-oracle constructor |
| `legalize_storage` | consumes ownership-validated LIR |
| `native_jit::compile` | backend-legal preflight boundary used by canonical `LegalizedCompilation` |
| specialized vector kernels | explicit native proof harnesses with separate oracles |

## Coverage boundary

The canonical source fixtures exercise exact arithmetic, cases/switches,
iteration, recursion, direct and indirect callables, closure capture/lifetime,
static dictionaries, and logical ownership. `Release` replays exact drop plans
without unsafe pointer inspection.

No source path currently emits dynamic dictionary allocation/publication.
Generated physical drop-glue functions exist in canonical LIR but are runtime
implementation functions, not semantic entry points; their effects are checked
through logical drop replay, cleanup validation, and native traces.

## Validation commands

The completion record must include the exact results of:

```text
cargo +stable-x86_64-pc-windows-msvc test --all-features --lib -j 2
cargo +stable-x86_64-pc-windows-msvc test --all-features --test lir_golden -j 2 -- --test-threads=1
cargo +stable-x86_64-pc-windows-msvc test --all-features --test native_jit -j 2 -- --test-threads=1
cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest
```

Completion results under `CARGO_BUILD_JOBS=2` and the shared MSVC target
directory:

```text
all-feature library tests: 729 passed
canonical LIR goldens:      24 passed
native-JIT differentials:   69 passed
workspace/all-targets:      passed
```

The all-targets gate also compiled and executed the retained examples. It found
and reconciled two stale W0-D artifacts before passing: migration-only
primitive IDs in benchmark examples and `IAdd` in the backend-legal
`heap_make_adder` snapshot.
