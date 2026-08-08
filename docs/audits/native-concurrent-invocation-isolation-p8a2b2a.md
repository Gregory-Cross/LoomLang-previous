# Native concurrent invocation isolation — P8A.2B2A

## Scope and entry

P8A.2B2A started from
`bf64b0cf11d20ca96b75837688e25b7b33e44a27`
(`Prove recoverable native cleanup execution`). It proves invocation-local
cleanup observation across concurrently executing, independently compiled
general-JIT artifacts with independent runtime ownership domains. It does not
execute process-fatal invalid-sum behavior or integrate JIT compilation into
`CompilerPipeline`.

## State and trait inventory

`JitArtifactInner` owns immutable export/declaration/emission authority, one
finalized `JITModule`, and one persistent `NativeRuntimeContext`. The runtime
domain owns RC objects, raw-environment and dictionary ledgers, allocation
fault configuration, immortal/freed sets, and aggregate diagnostic history.
`NativeRuntimeState` is safely cloneable and transferable as an immutable test
result.

The mutable state for one call now lives in `NativeInvocationContext`:

```text
invocation-local recursion depth, limit, and maximum
persistent runtime-domain pointer
optional invocation-local observer pointer
explicit !Send + !Sync marker
```

The observer owns its fixed-capacity trace, write position, sequence ordinal,
invocation diagnostic ordinal, and failure latch. It is safely `Send`/`Sync` by
ordinary field composition, but active mutation remains behind one exclusive
invocation-owned pointer. No unsafe trait implementation was added.

`JitArtifact`, `JitArtifactInner`, native closure handles,
`NativeRuntimeContext`, `NativeInvocationContext`, and active observed sessions
remain deliberately `!Send + !Sync` through existing `PhantomData<Rc<()>>`
authority. A `JITModule` and executable pointers never cross worker ownership.
Same-artifact concurrent invocation is therefore unsupported rather than
forced through unsafe traits or a mutex.

## Invocation context boundary

Every generated export, internal function, drop-glue function, and runtime
callback receives the exact `NativeInvocationContext` pointer. Runtime
callbacks resolve persistent ledgers through its runtime-domain pointer and
resolve observation only through its optional observer pointer. Generated
recursion guards access the invocation-local fixed-layout recursion fields.

Unobserved calls construct an explicit no-observer context. Observed
preparation creates a stable boxed observer and a stable boxed invocation
context pointing to it before native entry. Neither pointer changes during the
synchronous interval. Teardown first invalidates the invocation context and
only then consumes the observer. No install/uninstall step is needed, and no
artifact or runtime field stores an active observer.

There is no global, TLS, atomic sequence counter, thread-derived lookup,
artifact-wide observer slot, or process-wide runtime-domain selector. Callback
unwinding remains caught inside `loom_cleanup_observe`; injected callback panic
sets only that observer's failure latch.

## Supported concurrency contract

The proved minimum contract is:

```text
independently compiled artifacts
independent persistent NativeRuntimeContext ownership domains
independent NativeInvocationContext values
independent observed sessions and trace storage
concurrent execution in one process
```

Each worker compiles and retains its artifact on its owning thread, crosses a
barrier immediately before each native entry, executes once per round, and
returns only immutable outcome/trace/runtime snapshots. Ordinary owned
environments are not shared across runtime domains. Shared-runtime-domain
concurrency and same-artifact reentrancy are not claimed.

## Determinism and failure isolation

Four observed workers execute 32 barrier-synchronized rounds. Equivalent
invocations produce byte-identical `LOOMNCTR` traces sequentially and
concurrently; diagnostic worker, round, invocation ordinal, thread identity,
and raw pointer bits remain absent from canonical bytes. Each trace begins with
its own sequence zero and is replayed independently against its artifact's
sealed emission report.

Additional paired crucibles prove:

- observed and unobserved equivalent executions retain equal outcomes and
  final runtime snapshots;
- two concurrent division failures retain independent, byte-identical traces;
- one fixed-buffer overflow cannot alter a concurrently successful observer;
- one caught callback panic cannot mark a concurrent observer failed;
- finalizing one session twice fails locally;
- observer callbacks and recursion state always resolve through the supplied
  invocation context.

Source guards prohibit global/TLS observer state, artifact/runtime observer
slots, global atomic sequence counters, unsafe `Send`/`Sync` implementations,
and observer-wide mutex serialization.

## Public claim boundary

Allowed claim:

> Invocation-local cleanup observation remains isolated across concurrently
> executing general-JIT invocations using independent validated runtime
> contexts and independently compiled artifacts.

This checkpoint does not claim same-artifact reentrancy, shared mutable runtime
domains, lock-free execution, deterministic OS scheduling, AOT concurrency, or
process-fatal execution. P8A.2B2B owns the subprocess proof for
`AbortInvalidSumTag`.

## Validation

The final MSVC matrix uses
`C:\Users\gregg\Loom-target-compiler-msvc` with two build jobs.

| Configuration | Result |
|---|---|
| default library | 325 passed |
| native-JIT focused units | 30 passed |
| structural validator | 47 passed |
| ownership validator | 38 passed |
| characterization | 7 passed |
| LIR golden | 24 passed |
| storage legalization | 3 passed |
| native JIT, one test thread | 64 passed |
| native JIT, two test threads | 64 passed |
| negative ABI | 2 passed |
| all targets | passed |
| `categorical-egraph-pilot` | 376 library, 65 native JIT, integrations and docs passed |
| `heap-vector-pilot` | 560 library, 65 native JIT, integrations and docs passed |
| all features | 720 library, 66 native JIT, integrations and docs passed |

No golden update, ignored test, unsafe thread-safety implementation, or
unrelated warning repair was used. Existing repository warnings remain.

## Later history: P8A.2B2B

P8A.2B2B proves the separately deferred process-fatal boundary in child
processes. The production invalid-sum callback records exact invocation-local
evidence and aborts; a private returning callback proves that the immediately
following defensive machine trap independently prevents continuation. This does
not expand P8A.2B2A's concurrency claim to same-artifact or shared-runtime use.
