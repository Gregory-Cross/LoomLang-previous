# Loom Baseline Runtime and FFI Contract

Status: derived Wave-0 contract  
Authority: Loom Language and Compiler Target Specification v0.3.2  
Milestone: W0-RT0

This document freezes the runtime boundary that the current native compiler
actually implements. It does not define the later String, file, environment,
general FFI, or atomically shared runtime surfaces.

## 1. Versioned identity

The baseline is `RuntimeAbiVersion::NativeJitBaselineV1`. Its complete
canonical encoding, threading profile, and callback policy form
`RuntimeAbiIdentity`. The selected target contains this identity and the
separate primitive-semantics identity. Both participate in
`NativeTargetIdentity` canonical bytes and its stable fingerprint.

The current primitive identity is
`CheckedDefaultExplicitIntegerFamiliesV2`. Unqualified fixed-width integer
arithmetic is checked, wrapping and saturating operations have separate stable
identities, and validated shifts reject invalid counts rather than inheriting
hardware masking. W0-D installed this profile without changing the separately
versioned runtime ABI.

The compact `TargetLayoutFingerprint` remains a non-authoritative physical
layout indexing hint. Equality of that compact value cannot authorize an
artifact. Exact `NativeTargetIdentity` equality is required at signing,
legalization, and native-artifact boundaries.

## 2. Baseline threading and re-entrancy

The selected profile is:

```text
ThreadConfinedNonAtomicRcV1
```

An artifact, its persistent runtime context, every invocation context, RC
ledger, descriptor table, observer, and host handle remain on one host thread.
Reference counts are non-atomic. `NativeRuntimeContext`,
`NativeInvocationContext`, and `JitArtifact` deliberately carry `Rc`-based
negative auto-trait authority and are neither `Send` nor `Sync`.

The callback policy is:

```text
SynchronousSameThreadDescriptorReentryNoHostReentryV1
```

Generated code may synchronously invoke only the fixed imported microkernel on
the current invocation context. RC release may synchronously call the exact
artifact-owned descriptor drop glue, including cascading releases. That is the
only baseline callback into generated artifact code. Cleanup observation and
fatal-evidence sinks are invocation-local. Callbacks cannot retain the context,
cross threads, or begin a new host/JIT invocation. A future general re-entrant
or atomically shared runtime is a new ABI/profile version.

## 3. Native entry conventions

The host export ABI is exactly:

```text
extern "C" export(
    invocation_context: *mut NativeInvocationContext,
    output_area: *mut u8,
    input_area: *const u8,
) -> i32 LoomStatus
```

The host wrapper loads exact classified input components from `input_area`.
Hidden environments are not ordinary user parameters: a top-level host export
obtains its hidden environment from artifact-owned static data. Returned
callables cross the host boundary as a classified `FunctionRef` plus
`EnvironmentRef` pair only when callable authority exists.

The internal generated function ABI is exactly:

```text
function(
    sret_result_area,
    invocation_context,
    flattened classified parameters...
) -> void
```

The internal result area begins with an aligned 32-bit status slot followed by
target-aligned classified result components. Internal callees may initialize
their private result storage on failure; that storage is not the host result
area. The export wrapper copies logical result components to the host
`output_area` only after observing status zero.

## 4. Recoverable status ABI

`LoomStatus` is a signed 32-bit status identity:

| Value | Meaning |
| ---: | --- |
| 0 | success |
| 1 | integer division by zero |
| 2 | checked integer overflow (currently emitted for signed division overflow) |
| 3 | allocation failure |
| 4 | recursion limit |
| 5 | backend `Unreachable` status |
| 6 | invalid bounds or index |
| 7 | invalid encoding or conversion |
| 8 | I/O failure |
| 9 | validated external-input or FFI decoding failure |
| `0x100 + n` | user trap `n`, when representable |

Codes 6–9 are reserved by the baseline even though the current public runtime
does not yet expose the operations that produce all of them. Dynamic callee
status is propagated without reinterpretation. Host exceptions,
Rust panics, and hardware arithmetic traps may not unwind across the C ABI.
Published-representation corruption and fatal invariant failures are not
recoverable statuses.

## 5. Success-only host publication and ownership

All host argument validation, input allocation, output allocation, shape
checking, callable-origin checking, and consumed-root alias checking completes
before native entry. Consumed host roots transfer at the atomic entry boundary.

If native execution returns nonzero status:

- the host output area is untouched;
- no logical result is adopted by the host;
- exact backend cleanup for the selected failure edge has executed once;
- ownership already consumed at call entry remains governed by the callee's
  failure contract.

If native execution succeeds, the wrapper publishes every output component
once. Produced RC environments are registered as host roots before a handle is
returned. A guard releases an environment if host adoption fails. Dropping the
last host handle releases exactly one root. Immortal static environments are
borrowed artifact-owned identities and are never released as RC roots.

`JitArtifact` owns executable code, runtime state, descriptors, drop glue, and
static environments. No native closure handle may outlive the artifact backing
it references.

## 6. Allocation, publication, RC, and drop protocol

The baseline microkernel operations are:

```text
loom_rc_allocate(context, descriptor) -> environment
loom_rc_destroy_unpublished(context, environment)
loom_rc_publish(context, environment)
loom_rc_retain(context, environment)
loom_rc_release(context, environment)
loom_rc_record_release_field(context, parent, field, child)
loom_rc_record_transfer_field(context, parent, field, child)
loom_rc_record_invoke(context, environment)
loom_cleanup_observe(context, tag, function, first, second, third)
loom_abort_invalid_sum_tag(context, layout, tag) -> never
descriptor_drop(context, payload) -> void
```

Allocation uses a validated descriptor and begins unpublished with strong count
one. Publication is one-way. Retain/release apply only to published non-immortal
objects. The transition to zero marks the object dropping, runs its exact
descriptor drop glue synchronously, and frees it once. Unpublished destruction
does not run published drop glue. Null, unknown, already-freed, wrong-state,
descriptor, and RC overflow/underflow contradictions are fatal invariants.

The current synchronous recursive destruction implementation is baseline
behavior, not the future stack-safe worklist promised for branching recursive
AVSs.

## 7. Fatal terminal boundary

`loom_abort_invalid_sum_tag` is the witnessed production fatal entry for a
published coproduct with an impossible discriminant. It records invocation-local
fatal evidence when available and aborts the process. It does not return a
`LoomStatus` and carries no recoverable-cleanup guarantee. Test-only returning
stubs cannot be selected by production compilation.

Other runtime metadata contradictions use the same process-fatal invariant
policy. Ordinary backend `Unreachable` status remains distinct from a witnessed
fatal published-representation violation.

## 8. ABI compatibility rule

An artifact or intermediate authority is compatible only when its complete
selected target is equal, including:

- target triple and calling convention;
- canonical data layout;
- `RuntimeAbiIdentity`;
- `ThreadingProfile` and callback policy embedded by that identity;
- `PrimitiveSemanticsIdentity`.

Equal physical layouts or compact layout fingerprints are insufficient.
Changing any runtime symbol signature, status meaning, result publication rule,
RC/drop rule, threading guarantee, callback rule, primitive profile, or host
lifetime rule requires a new canonical identity.

## 9. Deferred surfaces

This baseline does not authorize arbitrary external FFI declarations, cross-
thread artifacts, atomically shared RC, re-entrant callbacks, managed String,
file/environment I/O, external encodings, raw public pointers, AOT runtime
linking, or a universal tagged runtime value. Those require later versioned
contracts and cannot be inferred from this ABI.
