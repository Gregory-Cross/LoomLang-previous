# W0-RT0 Runtime ABI Reconciliation

## Result

The existing native boundary is frozen as
`NativeJitBaselineV1` under the thread-confined, non-atomic RC profile. The
runtime ABI and the separately named primitive-semantics profile now
participate in `NativeTargetIdentity`; layout-compatible profiles cannot be
substituted after target selection.

The status namespace preserves existing values 0–5 and reserves distinct
baseline identities 6–9 for bounds, encoding/conversion, I/O, and validated
external-input decoding. Reserving them does not claim that the deferred FFI
operations already exist.

W0-RT0 initially recorded the migration profile without claiming a final
source default. W0-D subsequently replaced that profile with
`CheckedDefaultExplicitIntegerFamiliesV2`; the baseline runtime ABI and its
status values remain unchanged.

## Source inventory

| Authority | Current implementation |
| --- | --- |
| entry/result convention | `src/codegen/native_jit/abi.rs`, export wrappers in `emitter.rs` |
| status encoding | `src/lir/status.rs` |
| runtime/RC/drop behavior | `src/codegen/native_jit/runtime.rs` |
| host ownership and artifact lifetime | `src/codegen/native_jit/artifact.rs` |
| fatal invariant evidence | `src/codegen/native_jit/fatal_evidence.rs` |
| target propagation and mismatch rejection | `src/compiler/target_layout.rs`, `pipeline.rs` |

## Concrete profile evidence

`NativeRuntimeContext`, `NativeInvocationContext`, and `JitArtifactInner` use
`PhantomData<Rc<()>>`; runtime state uses `Cell`/`UnsafeCell`; there are no
atomic reference counts and no `Send`/`Sync` authority. Observation and fatal
evidence contexts are invocation-local explicit pointers. The only conforming
baseline is therefore thread-confined and non-reentrant at the host invocation
boundary. Its one controlled generated-code callback is synchronous descriptor
drop glue during RC release.

## Existing behavioral crucibles retained

The native integration suite already proves host output sentinel preservation
on recoverable failure, exact cleanup/status emission, consumed-host-root entry
transfer, host adoption/release of produced environments, artifact-origin
checks, fatal invalid-tag isolation, and callback panic containment. W0-RT0
adds identity/integrity tests rather than rewriting those established paths.

## Deferred work

- W0-D: reconcile checked/wrapping/saturating primitive identities and replace
  the migration profile.
- Later runtime wave: String, I/O, external encodings, declared general FFI,
  and any additive/breaking ABI revision.
- Recursive AVS profile: replace synchronous cascading destruction where the
  target requires a stack-safe worklist.

## Conformance-ledger corrections

The executable W0-RT0 review also corrected two over-broad W0-B claims:

- `TARGET-MOD-005` is partial: `CompilationSession` now owns runtime and
  primitive identities transitively through `SelectedTarget`, but does not yet
  own every policy/snapshot/capability field required by the target.
- `TARGET-PIPE-010` remains current implementation/specification drift until
  Wave 1 establishes the complete post-audit signing order and binds the
  remaining resource/physical policies.

These are ledger corrections, not umbrella-specification changes.

## September 12 Foundation applicability follow-through

The [consumer-readiness account](LOOM_FOUNDATION_CONSUMER_READINESS_2026-09-12.md)
recovers this existing baseline and its exact identity source, distinguishes
historical conformance from successor reuse/acceptance, and maps four selected
UL obligations to current physical validators. It does not replace this record
with a new ABI or claim completed source-to-native reachability. New native
result-publication tests retain their own exact execution receipts.
