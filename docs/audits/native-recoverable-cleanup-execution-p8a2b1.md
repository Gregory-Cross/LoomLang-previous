# Native recoverable cleanup execution — P8A.2B1

## Scope and entry

P8A.2B1 started from `9e772cf644f81739380bade5fa6742d86a55b134`
(`Validate Cranelift cleanup and status emission`). It adds an optional,
compiler-private observed JIT mode. Ordinary `native_jit::compile` remains
unobserved. Fatal invalid-sum execution, concurrent observed invocation, AOT,
and canonical pipeline integration remain deferred.

## Runtime and ABI inventory

General JIT exports receive an explicit `NativeRuntimeContext` pointer plus
result and argument areas. Runtime imports are `loom_rc_allocate`,
`loom_rc_destroy_unpublished`, `loom_rc_publish`, `loom_rc_retain`,
`loom_rc_release`, `loom_rc_record_transfer_field`,
`loom_rc_record_release_field`, and `loom_rc_record_invoke`. The recoverable
cleanup operations return no status. `loom_abort_invalid_sum_tag` is the
separate process-fatal boundary. Observed emission additionally imports
`loom_cleanup_observe(runtime, tag, function, first, second, third) -> ()`.

The observer callback is `extern "C"`, catches Rust unwinding, performs only
checked writes into preallocated storage, and cannot alter result/status
memory. A null runtime pointer is ignored without dereference; the safe host
session rejects missing observer authority before entry. The artifact-owned
runtime temporarily owns one stable boxed invocation observer for precisely
the synchronous call interval. No global, `static mut`, TLS, atomic sequence
counter, timestamp, thread identity, or pointer identity participates.

## Observation protocol

`NativeObservationMode::{Disabled, CleanupTrace}` is selected before
Cranelift emission. Both modes cross the P8A.2A entity-based structural
validator. Observed cleanup-pad calls are included in the exact action witness,
so instrumentation cannot insert, delete, or interleave an unwitnessed cleanup
instruction.

The fixed event protocol records function and recursion entry/leave, selected
and propagated status, cleanup action start, runtime cleanup call
entry/completion, proof-only boundaries, and success. Each cleanup event uses
the sealed function, cleanup-pad ordinal, and action ordinal. Raw addresses are
excluded.

Canonical trace bytes use the `LOOMNCTR` domain, protocol version 1, a
little-endian `u64` event count, explicit `u32` event tags and fields, and no
Rust discriminants or pointer bits. Invocation ordinal is intentionally
excluded, so independently compiled equivalent executions compare byte for
byte.

## Safe session and replay

`NativeObservedInvocationSession` has `Prepared`, `Executed`, and `Finalized`
states. Preparation validates observed-artifact authority, export identity,
arguments backing, nonzero preallocated capacity, and creates the stable
observer. Execute installs it for one synchronous invocation and always
reclaims it after native return. Repeated or out-of-order transitions fail
closed. Dropping a session never publishes false success.

Finalization independently consumes the immutable semantic trace, sealed
`NativeCleanupEmissionReport`, invocation outcome, and before/after
`NativeRuntimeState`. It checks recursion balance, exact selected/propagated
status, absence of success on failure, absence of cleanup on success, exact
pad/action existence, runtime enter/completion pairs, proof-only boundaries,
and final zero recursion depth. Existing normalized RC/resource events remain
the physical ledger; observed/unobserved pairs require identical outcomes and
final runtime snapshots.

Observer overflow retains prior events, stops recording, never suppresses the
native operation, and fails finalization after return. Callback panic state is
likewise reported only after the native boundary.

## Crucibles

Focused unit crucibles cover unobserved/observed scalar success, recoverable
integer-division failure with unchanged status and runtime state, fixed-buffer
overflow after successful native return, callback-failure reporting, malformed
recursion traces, failure/success mixing, canonical trace identity, and the
existing nested managed-environment drop path. The broader native suite remains
the execution inventory for closures, calls, dictionaries, recursion, sums,
iteration, and managed-vector/map protocols; those dedicated protocols were
not replaced.

## Deferred proof

P8A.2B2 owns concurrent invocation isolation and subprocess execution of the
fatal invalid-sum path. This checkpoint also does not introduce AOT object
emission or integrate native compilation into `CompilerPipeline`.

## Later history — P8A.2B2A

P8A.2B2A replaces the temporary artifact-runtime observer installation with an
explicit stable `NativeInvocationContext`. Observation authority, recursion
state, trace position, sequence ordinals, and observer failure are now owned by
one invocation; callbacks resolve them only through the exact context pointer
passed by generated code. Concurrent isolation is proved for independently
compiled artifacts with independent runtime domains. Same-artifact reentrancy
remains deliberately unsupported because the JIT artifact is `!Send + !Sync`.

## Validation

The final MSVC matrix used `C:\Users\gregg\Loom-target-compiler-msvc`
with two build jobs:

| Configuration | Result |
|---|---|
| default library | 319 passed |
| native-JIT focused units | 24 passed |
| characterization | 7 passed |
| LIR golden | 24 passed |
| storage legalization | 3 passed |
| native JIT | 64 passed |
| negative ABI | 2 passed |
| all targets | passed |
| `categorical-egraph-pilot` | 370 library, 65 native JIT, integrations and docs passed |
| `heap-vector-pilot` | 554 library, 65 native JIT, integrations and docs passed |
| all features | 714 library, 66 native JIT, integrations and docs passed |

The run retained the repository's existing warnings. No golden rewrite,
ignored test, semantic bypass, or unrelated warning repair was used.
