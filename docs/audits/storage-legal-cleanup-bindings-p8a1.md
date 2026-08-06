# P8A.1 storage-legal cleanup bindings

## Scope and entry authority

P8A.1 started from `611caccde7c017a9ec0e0266871b931d8800a89a`
(`Seal ownership-validated LIR authority`). Storage legalization still accepts
only `OwnershipValidatedLirModule`; its private capability transfers both the
logical `LirModule` and the exact immutable `OwnershipValidationReport`.

The published boundary is now:

```text
OwnershipValidatedLirModule
    -- consuming storage legalization and cleanup validation -->
BackendLegalLirModule {
    backend-neutral storage-legal CFG,
    exact SelectedTarget,
    retained logical OwnershipValidationReport,
    immutable BackendCleanupValidationReport
}
```

The two reports are private and inseparable from the artifact. There is no
caller-supplied report constructor or mutable cleanup-report accessor.

## Explicit origin map

Legalization records a `BackendOriginMap` while it emits each function. Every
logical function, block, value, instruction expansion, and terminal has an
explicit backend-neutral mapping. Instruction expansions retain every emitted
`BackendInstId`; a fallible expansion separately identifies its recoverable
operation. This avoids numeric-ID assumptions and prevents later opcode-shape
scanning from minting failure authority.

`MakeEnvironment` is the important multi-instruction case: raw allocation,
capture stores, publication, and callable assembly remain one logical
expansion, while the allocation is the recorded recoverable sub-site.

## Failure and cleanup bindings

Each logical recoverable instruction report produces one exact
`BackendFailureBinding`. Division/remainder retain distinct zero-divisor and
signed-overflow identities; calls retain dynamic returned-status authority;
heap environment and dictionary allocation retain OOM authority. Call bindings
use the post-consumed/pre-result cleanup snapshot already proven by P7.

Exceptional terminals remain distinct: `Trap` retains its user code and
recoverable cleanup; `Unreachable` uses a dedicated status; and
`AbortInvalidSumTag` preserves layout/tag identity as process-fatal with no
recoverable cleanup binding.

Logical cleanup order is authoritative. The backend report stores one
`BackendCleanupActionBinding` per action and derives dynamic operands in that
same order. Equal pointer values are not deduplicated. Empty cleanup is
represented only by absence.

## CleanupAction disposition matrix

| Logical action | Storage-legal disposition | Authority retained |
|---|---|---|
| `ReleaseAtom` | runtime release | exact atom, backend value, representation |
| `DestroyRawEnvironment` | runtime destruction | exact raw resource identity |
| `EndStackLifetime` | validated proof-only lifetime end | exact finalized stack slot |
| `DestroyRawDictionary` | runtime destruction | exact logical/backend allocation and cleanup descriptor |
| `DestroyStackDictionary` | runtime content destruction | exact slot and cleanup descriptor |
| `EndStackDictionaryLifetime` | validated proof-only lifetime end | exact finalized dictionary slot |

No wildcard disposition exists. Proof-only means storage legality proves an
exact lifetime boundary; it does not mean the action was silently discarded.
P8A.2 remains responsible for native realization of runtime dispositions.

## Status ABI and collision repair

Status encoding moved from `native_jit` into `lir::status`, making it one
backend-neutral contract for JIT and future AOT emitters. Built-in values 0--4
remain unchanged. The audit demonstrated a historical collision:

```text
Unreachable       -> 0x100 + 1
Trap { code: 1 }  -> 0x100 + 1
```

`Unreachable` now has reserved status `5`; user traps remain in the checked
range beginning at `0x100`. Overflowing user codes fail closed. Native emission
and decoding consume this protocol and expose `NativeTrapCode::Unreachable`.

## Producer repair

Exact comparison exposed a real lowering defect. A logical `Retain` used as an
owned heap-closure capture was deferred until after fallible environment
allocation, so the OOM path omitted the validated logical `ReleaseAtom`.
Storage legalization now emits the retain at its logical position before
allocation. OOM cleanup releases it exactly; success transfers it into the
environment without another retain. The `heap_make_adder` backend golden
records this intentional ordering change, and the native suite validates
success, OOM, and cleanup behavior.

## Cleanup-pad schema and deferred native proof

The storage-legal schema is the ordered `BackendCleanupPlan` plus a site-local
ordered `CleanupBinding` operand vector. The new report ties that schema to the
complete logical action vector and exact status continuation. P8A.2 must still
validate native cleanup-pad status parameters, runtime action order,
infallibility, unchanged status propagation, and emitted calls.

## AOT neutrality

The reports contain logical and backend-neutral IDs, actions, status
identities, representations, and descriptors. They contain no Cranelift
values/blocks, JIT modules, machine addresses, function pointers, callbacks,
TLS, or allocation owners. A future object/AOT emitter can consume the same
artifact without reconstructing semantic ownership. AOT emission is not yet
implemented.

P8A.1 does not prove Cranelift cleanup CFG realization, machine-call ABI
realization, native callback safety, JIT executable correctness, or AOT object
correctness.

## Later history: P8A.2A

P8A.2A consumes this backend-neutral authority during Cranelift emission. It
builds an exact entity-based witness, independently validates the completed
Cranelift `Function` before definition, and seals an immutable native
cleanup-emission report into the JIT artifact. That later validation checks the
actual cleanup-pad schema, runtime action ordering, status propagation,
recursion balance, and fatal-terminal structure without adding Cranelift types
or machine addresses to `BackendLegalLirModule`.

Executable validation also corrected two P8A.1 report-production details:
failure classification now follows the emitted backend operation, so immortal
static environments have no OOM exit, and signed remainder publishes only its
zero-divisor exit under Loom's exact `MIN % -1 == 0` contract. These are narrow
authority corrections rather than changes to cleanup ordering or failure
atomicity.

## Crucibles and validation

Focused coverage includes status injectivity/overflow, retained logical and
backend reports, private construction/mutation surfaces, explicit origin-map
construction, absence of discarded reports or JIT types in storage
legalization, exact closure-allocation cleanup, target mismatch rejection, and
the existing native suite. The final MSVC matrix used
`C:\Users\gregg\Loom-target-compiler-msvc` and two build jobs. Results:

| Validation | Result |
|---|---|
| focused structural validator | 47 passed |
| focused ownership validator | 38 passed |
| all targets | 303 library, 7 characterization, 24 golden, 64 native-JIT, 2 negative-ABI, and 3 storage-legalization tests passed |
| `categorical-egraph-pilot` | 354 library and 65 native-JIT tests passed; all integration and doc tests passed |
| `heap-vector-pilot` | 538 library and 65 native-JIT tests passed; all integration and doc tests passed |
| all features | 698 library and 66 native-JIT tests passed; all integration and doc tests passed |
| formatting | `cargo fmt --all -- --check` passed |
| conformance | `cargo xtask spec-check manifest` passed |
| whitespace | `git diff --check` passed |

The commands emitted the repository's pre-existing warning set; no new test
failure, ignored test, snapshot rewrite, or conformance exception was accepted.
