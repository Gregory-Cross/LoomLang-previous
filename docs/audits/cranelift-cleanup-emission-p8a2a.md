# P8A.2A Cranelift cleanup and status emission

## Scope and entry authority

P8A.2A started from `d4cfac0ddd8dc4a0aca4426d49c1b60f1bbc16e6`
(`Validate storage-legal cleanup bindings`). The native emitter consumes the
immutable `BackendCleanupValidationReport` sealed into
`BackendLegalLirModule`; it does not rediscover cleanup from native frame state,
pointer shape, active dictionaries, or emitted opcodes.

The implemented boundary is:

```text
BackendLegalLirModule
    -- Cranelift emission and independent structural validation -->
JitArtifact {
    compiled functions,
    exact selected target,
    immutable compiler-private NativeCleanupEmissionReport
}
```

The artifact is constructed only after every general emitted function has an
exact report. The transient witness and stored report contain no machine
address, finalized function pointer, runtime pointer, or mutable Cranelift
reference. Dedicated managed-vector and map kernels retain their separately
validated protocols and are outside this general-function report.

## Ephemeral emission witness

Emission constructs a `NativeEmissionWitness` alongside each Cranelift
function. It maps backend blocks and instruction expansions to exact Cranelift
entities and records explicit origins for success continuations, failure
branches, cleanup pads, status exits, recursion blocks, fatal exits, and switch
expansions. Each recoverable exit names its exact
`BackendFailureBinding`; each cleanup pad names its exact
`BackendCleanupBinding`; each action realization names its binding index and
runtime disposition.

The witness is complete before validation, is consumed by the validator, and
does not enter the backend-neutral module.

## Independent structural validation

After `FunctionBuilder` finalization and Cranelift verification, but before
`module.define_function`, the validator inspects the completed `Function`
through layout and DFG entities. It does not parse Cranelift display text.

Validation proves that:

- every witnessed entity exists and belongs to the expected block;
- every backend failure binding has exactly one native realization;
- branches carry the exact centralized status, or the exact dynamically loaded
  call status;
- cleanup-pad parameters and action groups match the backend binding exactly;
- destructive actions have the required runtime-call realization and
  proof-only lifetime actions have none;
- cleanup actions remain ordered and contiguous, and the pad propagates the
  original status unchanged;
- result-area status stores have the expected kind and I32 value;
- recursion guard, leave, cleanup, and status paths match the witnessed
  protocol;
- a fatal invalid-sum call is immediately followed by a defensive trap and has
  no recoverable-status authority.

A structural mismatch returns `NativeJitError::NativeEmissionValidation`.
The function is not defined and no partial `JitArtifact` is published.

## Status and exceptional operations

`src/lir/status.rs` remains the sole status authority. Native ABI code only
re-exports its constants. The emitted identities are success `0`, integer
division by zero `1`, signed division overflow `2`, out of memory `3`, recursion
limit `4`, unreachable `5`, and checked user traps beginning at `0x100`.

`IDiv` has distinct zero and signed-overflow exits. `IMod` has a zero-divisor
exit; Loom's exact signed-remainder contract materializes `MIN % -1` as zero and
does not publish recoverable overflow. Static and indirect calls propagate the
callee's loaded nonzero status unchanged. Recoverable `Trap` and `Unreachable`
use exact centralized identities. `AbortInvalidSumTag` is process-fatal and
cannot share a recoverable cleanup route.

## Allocation and call boundaries

Only heap environment and heap dictionary allocation acquire OOM authority.
`ImmortalStaticEnvironment` is nonallocating. Allocation is checked before raw
authority, capture transfer, publication, or callable assembly. Static and
indirect call failure sites use the post-consumption, pre-result backend
binding, so consumed arguments and unproduced results cannot be reintroduced
by native cleanup.

Runtime imports are declared and then checked for exact import linkage, name,
selected-target calling convention, parameter/result types, and ordering.
Cleanup imports have no recoverable status result. Calls remain ordinary ABI
boundaries; no hand-assigned register or caller-saved-register assumption is
introduced.

## Cleanup-pad schema and action realization

The canonical pad schema is:

```text
parameter 0: I32 original status
parameters 1..N: dynamic cleanup operands in binding/action order
```

Pads are cached by exact backend cleanup binding plus dynamic type schema, not
pointer values or Cranelift entity numbers. Sites may share only when the full
action/disposition/metadata/order and operand-type grouping agree. Status is an
explicit parameter, so constant-status and dynamic-status sites may share a
structurally identical pad without losing status identity.

| Backend disposition | Native realization |
|---|---|
| release owned atom | one exact runtime release call |
| destroy raw environment | one exact unpublished-environment destruction call |
| destroy raw dictionary | one exact unpublished-dictionary destruction call |
| destroy stack dictionary | one exact stack-dictionary content cleanup call |
| end stack environment lifetime | explicit proof-only witness, no runtime call |
| end stack dictionary lifetime | explicit proof-only witness, no runtime call |

An empty binding creates no pad. Equal physical pointers do not coalesce
logical actions. Cleanup cannot allocate, publish ordinary results, or replace
the original status.

## Producer repairs

Executable structural validation exposed three narrow producer/test issues:

1. P8A.1 initially classified failure from the logical instruction after
   storage expansion. Classification now uses the emitted backend operation,
   preventing nonallocating immortal-static environment construction from
   acquiring OOM authority.
2. Signed remainder now records only its actual recoverable zero-divisor exit;
   signed division retains the distinct overflow exit.
3. Tests that injected fallible calls into a sealed backend artifact now prove
   that stale cleanup/status authority is rejected. They no longer bypass the
   exact report by treating post-sealing mutation as a valid call fixture.

Canonical cleanup-pad sharing also replaced repeated identical stack-dictionary
pads with one exact parameterized pad. Audit expectations count emitted pads
and calls rather than logical failure sites.

## Crucibles and architecture guards

Focused tests protect report construction privacy, entity-based validation,
status centralization, validation-before-definition, report-required artifact
construction, duplicate report rejection, static-environment/heap-allocation
status classification, and exact signed-remainder status classification. The
existing native suite exercises division, calls, environments, dictionaries,
recursion, sums, iteration, vectors, maps, ordinary success, recoverable
failure, and fatal-terminal structure. Stale-authority mutations fail closed.

The full MSVC validation matrix uses
`C:\Users\gregg\Loom-target-compiler-msvc` and two build jobs. Its final results
were:

| Validation | Result |
|---|---|
| default library | 311 passed |
| characterization | 7 passed |
| LIR goldens | 24 passed |
| storage legalization | 3 passed |
| native JIT | 64 passed |
| negative ABI | 2 passed |
| `categorical-egraph-pilot` | 362 library, 65 native-JIT, all integration and doc tests passed |
| `heap-vector-pilot` | 546 library, 65 native-JIT, all integration and doc tests passed |
| all features | 706 library, 66 native-JIT, all integration and doc tests passed |

The matrix emitted the repository's pre-existing warnings; no snapshot rewrite,
ignored test, production bypass, or unrelated warning cleanup was accepted.

## Deferred runtime proof

P8A.2A proves generated Cranelift CFG, ABI declaration, cleanup, status, and
fatal-terminal structure. It does not prove callback non-unwinding, successful
callback execution, runtime event order, native reference-count balance,
concurrent invocation isolation, actual subprocess abort behavior, integration
into `CompilerPipeline`, or AOT object emission. Those claims remain deferred
to P8A.2B or their separately named milestones.

## Later history: P8A.2B1

P8A.2B1 adds an optional invocation-local observed JIT mode. Its fixed-capacity,
non-unwinding callback trace is independently replayed against this checkpoint's
sealed `NativeCleanupEmissionReport`, and observed/unobserved executions are
required to preserve outcome, status, ordinary results, resource state, and
recursion balance. Concurrent observation and actual fatal subprocess behavior
remain deferred to P8A.2B2.

## Later history: P8A.2B2B

P8A.2B2B connects this checkpoint's structural fatal-exit witness to actual
subprocess execution. The production callback terminates after writing one
fixed invocation-local evidence record. An ABI-identical private returning stub
proves that the witnessed adjacent defensive trap terminates independently.
Runtime evidence is accepted only together with the sealed backend and native
reports; absence of cleanup events alone is not treated as proof.
