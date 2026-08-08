# Native fatal invalid-sum execution — P8A.2B2B

## Scope and entry

P8A.2B2B started from
`aa3b279a2493ac5aa0e238bddd5ecf0db5730098`
(`Prove concurrent native invocation isolation`). It proves the process-fatal
execution boundary for `BackendTerminator::AbortInvalidSumTag`. It does not
integrate JIT compilation into `CompilerPipeline` and does not claim AOT
execution.

## Existing authority and focused repair

The logical ownership report classifies invalid-sum termination as
`ExceptionalTerminalPolicy::ProcessFatal`. Storage legalization preserves the
exact materialized-sum layout and observed-tag origin while forbidding a status
or cleanup binding. Native emission declares one C ABI import:

```text
loom_abort_invalid_sum_tag(
    NativeInvocationContext*,
    u32 materialized_sum_layout,
    u32 observed_tag,
) -> no result
```

The emitted call is immediately followed by Cranelift user trap 2. The first
executable fixture exposed one witness-only defect: the existing backend block
containing the abort was also labeled synthetic. That duplicate origin was
rejected by the sealed native validator. The producer was corrected by keeping
the block's backend origin; `NativeFatalExitWitness` remains the authority for
the call/trap pair. No runtime semantics or validator rule was weakened.

## Subprocess architecture

Actual aborts and machine traps run only in a child instance of the library
test executable. The parent selects the exact helper test and passes a
namespaced child mode, tag, and unique evidence path. It captures exit status,
stdout, and stderr, decodes the evidence, deletes the temporary file where
possible, and continues to execute ordinary success and recoverable-failure JIT
fixtures.

Two private modes share the authoritative import ABI:

- `ProductionAbort` binds the production callback. It records once and calls
  `std::process::abort()` unconditionally.
- `ReturningAbortStub` binds a `cfg(test)` callback which records once and
  deliberately returns. The generated defensive machine trap then kills the
  child before the host continuation can run.

Production compilation always selects `ProductionAbort`. There is no public
runtime option, CLI option, environment-driven symbol selection, or semantic
artifact field for the returning callback.

## Invocation-local evidence

`NativeInvocationContext` contains one optional non-owning pointer to a stable
`NativeFatalEvidenceSink`. Ordinary invocations carry `None`. The child opens
and truncates its unique file before native execution, constructs the sink, and
keeps both addresses stable until process death. No global, TLS, artifact-wide,
or runtime-domain-wide current sink exists.

The callback constructs one 52-byte stack record and writes it directly through
the pre-opened `std::fs::File`. It uses bounded partial-write handling and
`sync_data`; it performs no path processing, formatting, or callback-time file
opening. A write failure is latched but never prevents production abort. The
parent fails closed when the complete record is absent.

Recoverable destruction callbacks reached while fatal evidence is active emit
`UnexpectedCleanupInvoked`. The successful proof accepts exactly one
`FatalAbortInvoked` record and no other event.

## Fixed protocol

The `LOOMFATL` version-1 record uses explicit little-endian fields:

```text
magic[8]
version u32
record_length u32
event_kind u32
callback_mode u32
sequence u32
reserved u32
backend_function_identity u32
materialized_sum_layout_identity u32
canonical_layout_fingerprint u64
observed_tag u32
```

The layout fingerprint is domain-separated and derived only from canonical
layout geometry, tag values, field paths/types/offsets/alignments, and managed
component ordinals. The record contains no pointer, JIT address, Cranelift
entity, OS handle, thread identifier, timestamp, or allocator identity.

Decoder and proof validation reject empty, partial, trailing, wrong-magic,
wrong-version, wrong-length, unknown-event, unknown-mode, nonzero-reserved,
duplicate, nonzero-first-sequence, unexpected-cleanup, native-return,
child-panic, wrong-function, wrong-layout, wrong-fingerprint, wrong-tag, and
wrong-mode evidence without panicking.

## Exact fixture and results

The fixture builds ordinary logical LIR, passes complete ownership validation,
storage legalization, native preflight, and structural emission validation. It
uses one validated materialized sum with two zero-sized variants and receives
the observed `I8` tag as an ordinary function argument. Tags `7` and `0xf1`
exercise a small invalid value and the high significant bit of the current tag
representation.

For both tags and both callback modes, repeated children prove:

- unsuccessful child termination;
- exactly one callback invocation at sequence zero;
- exact function, layout, layout fingerprint, and tag delivery;
- no cleanup event;
- no normal-return event or recoverable status;
- deterministic record bytes for equivalent inputs;
- production and returning records differ only in callback mode;
- the parent remains alive and can execute ordinary successful and recoverable
  JIT calls after every child death.

The backend cleanup report contains one process-fatal exceptional terminal with
no status or cleanup binding. The native report contains one fatal exit and no
cleanup pad or recoverable failure exit for the function. Native validation
proves that the abort call and defensive trap are adjacent in one block.

## Public claim boundary

Allowed claim:

> The general Cranelift JIT path proves that invalid materialized-sum tags invoke
> the exact fatal runtime boundary once and terminate a child process without
> returning a status or ordinary result. If the abort callback incorrectly
> returns, the immediately emitted defensive machine trap still prevents
> continuation.

This does not claim AOT fatal behavior, same-artifact reentrancy, shared runtime
domain concurrency, portable exact exit codes, or recovery from arbitrary
hardware faults.

## Deferred canonical pipeline boundary

P2B.3 remains responsible for canonical result wrappers. Its contract is:

```text
LegalizedCompilation retains:
    BackendLegalLirModule
    optimization reports
    exact selected target
    logical ownership report
    backend cleanup report

NativeCompilation retains:
    JitArtifact
    native cleanup-emission report
    optional recoverable-execution proof
    exact selected target
    optimization reports
```

AOT must remain an explicit unsupported operation or be recovered as a separate
backend. It must not disappear silently from the architecture.

## Validation

Validation used the stable MSVC Rust toolchain, target directory
`C:\Users\gregg\Loom-target-compiler-msvc`, and two Cargo build jobs. Every
required gate passed:

| Gate | Result |
| --- | --- |
| Default library suite | 332 passed |
| LIR validator focus | 47 passed |
| Ownership validator focus | 38 passed |
| Pipeline characterization | 7 passed |
| LIR golden suite | 24 passed |
| Storage legalization | 3 passed |
| Negative ABI suite | 2 passed |
| Native JIT, one test thread | 64 passed |
| Native JIT, two test threads | 64 passed |
| All targets | passed |
| `categorical-egraph-pilot` | passed |
| `heap-vector-pilot` | passed |
| All features | passed |

The final formatting check, manifest conformance check, architectural source
guards, and Git whitespace check also passed before commit. Existing unrelated
compiler warnings remain warnings and were not changed in this checkpoint.
