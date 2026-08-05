# LIR exceptional cleanup authority audit (P7B.2C2B2)

## Scope and entry state

P7B.2C2B2 starts from `17df964a2233683dc2e7ef1741aad9eab8d6b4a2`
(`Enforce canonical cleanup-plan convergence`). It completes logical LIR
ownership validation for recoverable instruction failures and exceptional
terminals. It does not seal a validated-LIR typestate and does not validate
storage-legal or native cleanup bindings.

The protected, pre-existing `src/lib.rs` edit remained unstaged and unchanged.

## Exhaustive instruction failure classification

`FailureAtomicity` is compiler-private and every `Instruction` variant is
matched explicitly. No wildcard is used.

| Class | Current instructions | Failure ownership boundary |
|---|---|---|
| `BeforeEffects` | `IDiv`, `IMod`, `AllocateHeapDictionary`, `MakeEnvironment` | The exact pre-instruction canonical frame. No input transfer, result, raw allocation, or published owner exists. |
| `AfterConsumedCallArguments` | `CallStatic`, `CallIndirect` | Consumed ABI arguments have transferred in parameter order. No Produced or borrowed result exists. |
| `Infallible` | `Poison`, `ConstructSum`, `IConst`, `IAdd`, `ISub`, `IMul`, `ICmp`, `Load`, `Store`, `FunctionRef`, `StaticDictionaryRef`, `LoadDictionaryMethod`, `BeginStackDictionary`, `StoreDictionaryMethod`, `PublishStackDictionary`, `PublishHeapDictionary`, `DestroyStackDictionary`, `EndStackDictionaryLifetime`, `EndStackEnvironmentLifetime`, `LoadCapture`, `BorrowProjection`, `ConsumeAggregate`, `ConsumeSumVariant`, all three `TakeOwned*ForDrop` forms, `Retain`, `Release` | No recoverable semantic failure site. Hardware faults and invalid host pointers are process faults, not ordinary LIR status failures. |

No current logical instruction requires an explicitly multi-stage or
process-fatal instruction classification. `MakeEnvironment` is one atomic
logical operation: OOM occurs before capture transfer; successful allocation,
capture storage, and publication have no recoverable intermediate edge.
`AllocateHeapDictionary` is deliberately split from `PublishHeapDictionary`.
Allocation failure precedes raw acquisition; success installs
`DestroyRawDictionary`; publication atomically replaces raw cleanup with the
published owner.

The storage legalizer's observed fallible backend set is the same semantic set
after lowering: integer division/modulo, static/indirect calls, environment
allocation, and heap-dictionary allocation. Backend hardware faults are not
promoted into recoverable logical sites.

## Exact failure snapshots

The canonical CFG ownership fixed point now emits an immutable
`OwnershipValidationReport`, indexed per `LirFunctionId`. Each function report
contains validated normal terminal facts, exact recoverable instruction sites,
and exact exceptional terminal facts. A recoverable instruction site records:

- function-local block and instruction identity;
- exact `FailureAtomicity`;
- optional stored `CleanupPlanId` authority;
- the exact derived `CleanupAction` vector.

Logical LIR currently stores no per-instruction failure-plan reference, so
these sites use `cleanup_plan = None` while retaining the authoritative derived
vector. This is not the empty-cleanup convention: empty and nonempty vectors
remain distinct in the report. P7C will preserve the report in the sealed
validated artifact.

Snapshot derivation clones the source frame. `BeforeEffects` returns that clone
unchanged. Call failure applies the same exact consumed-argument transfer helper
used by successful call ownership, but publishes no result. The source frame is
never mutated. Cleanup order is the reverse of canonical acquisition order and
is never sorted by `ValueId`.

Report construction and a second shape check require every current recoverable
site exactly once, prohibit entries for infallible instructions, require every
exceptional terminal exactly once, and reject mismatched atomicity or terminal
policy with structured errors. `OwnershipValidator::validate_with_report`
returns the report; compatibility `validate` discards it. `LirValidator`
continues to return `Result<()>`.

Completeness is defined over blocks admitted to the canonical semantic
ownership fixed point. Physical `OwnershipTrampoline` blocks are intentionally
excluded; their cleanup/status authority belongs to deferred backend cleanup
binding validation.

## Call failure boundary

Static and indirect calls fail after consumed arguments transfer. The failure
frame removes each `Consumed` argument in ABI parameter order and preserves
borrowed, static, and trivial caller authority. No Produced result, borrowed
result, result atom, or result cleanup is introduced. Callee-side entry
ownership remains governed by the callee's independently validated function
report. There is no caller/callee double cleanup.

## Cleanup interner versus site authority

`CleanupPlanTable` remains an append-only canonical provenance interner and
storage pool. A plan becomes authority only through an explicit current LIR
reference, such as `BlockOrigin::CleanupPad`. The failure report is the
authoritative inventory of logical failure use sites.

Referenced cleanup-pad plans continue to require exact action order, valid
actions, and canonical uniqueness. Unreferenced interner history is not called
orphaned. Logical failure instructions and exceptional terminators have no
stored plan field in current LIR, so the report must not fabricate a plan ID.
The canonical empty convention at stored sites remains absence of a plan.

## Exceptional terminator policy

Every `Terminator` is matched explicitly:

| Terminator | Policy | Interpreter | Storage legalizer | Native backend |
|---|---|---|---|---|
| `Return` | Normal return | returns values | lowers directly | status `0` with results |
| `Jump`, `Branch`, `Switch` | Normal control flow | transfers control | lowers exact edges | native CFG edges |
| `Trap { code }` | `RecoverableStatus` | terminates interpretation with exact `Trap code` error | records terminal cleanup | performs cleanup, then propagates `STATUS_USER_BASE + code` |
| `Unreachable` | `RecoverableStatus` | terminates interpretation with an unreachable error | records terminal cleanup | performs cleanup, then propagates `STATUS_USER_BASE + 1` |
| `AbortInvalidSumTag` | `ProcessFatal` | terminates semantic execution with the layout and observed tag diagnostic | preserves the explicit abort terminal and records no recoverable cleanup | calls `abort_invalid_sum_tag`, which invokes `std::process::abort`; the following machine trap is non-returning defense |

The interpreter models process-fatal invalid-sum execution as a terminal
interpreter error so tests do not abort their host process; it does not return
ordinary values or resume caller execution. The observed invalid tag remains
part of the terminal identity and diagnostic.

Recoverable `Trap` and `Unreachable` reports contain the exact terminal-frame
cleanup vector, including heterogeneous raw-resource and stack obligations.
Process-fatal invalid-sum abort reports contain no misleading recoverable plan
or actions. Trap codes are retained in `ExceptionalTerminalKind` unchanged.

Native status identities observed at this checkpoint are success `0`, integer
division by zero `1`, signed division overflow `2`, out of memory `3`, recursion
limit `4`, and user trap base `0x100`.

## Allocation and publication contracts

| Operation | Selected contract |
|---|---|
| `MakeEnvironment` | Atomic logical allocation/publication. OOM is `BeforeEffects`; capture moves and the result owner occur only on success. |
| `AllocateHeapDictionary` | OOM is `BeforeEffects`. Success acquires one raw cleanup obligation. |
| `PublishHeapDictionary` | Infallibly replaces the exact raw cleanup with exact published owner obligations. |
| `BeginStackDictionary` / `PublishStackDictionary` | Stack construction has no recoverable allocation failure; contents and lifetime are tracked explicitly. |
| Managed sum/vector protocols | Not ordinary allocation-bearing `Instruction` variants in this logical LIR; their dedicated protocols remain unchanged. |
| Runtime allocation imports | Their logical call boundary is the call ABI contract; no hidden allocation authority is inferred by this validator. |

A later failure while a raw dictionary is active includes
`DestroyRawDictionary`; a failure after publication sees only published
authority. Atomic replacement prevents raw/published overlap.

## Crucibles and producer repairs

Focused tests cover explicit failure classification, pre-effect snapshots with
heterogeneous cleanup, raw-resource cleanup at a later arithmetic failure,
transactional call failure after consumed transfer, no unproduced results,
recoverable trap/unreachable cleanup, process-fatal invalid-sum behavior,
duplicate/infallible failure sites, fatal terminals with invalid cleanup, and
module-level report production.

Existing ownership tests retain coverage for borrowed/static call authority,
raw-to-published dictionary replacement, parent/child replacement, exact stack
cleanup order, join/loop convergence, cleanup-pad references, and transactional
malformed-input failure. Existing golden, interpreter, storage, and native-JIT
suites cover generated integer, closure, dictionary, sum, iterate, option, and
vector programs.

No producer repair or LIR golden update was required. Current producers already
obey the selected atomicity boundaries.

## Deferred boundaries

P7C remains responsible for constructing `OwnershipValidatedLirModule` and
retaining this report as proof payload. Storage-legal instruction cleanup,
terminator cleanup, cleanup-pad bindings, status branches, native callbacks,
JIT/AOT driver integration, and backend legality remain separate later
boundaries.

### Later history: P7C

P7C completed that deferred logical proof boundary. Complete validation now
returns one exact function-indexed report, checks it independently against the
unchanged module, and seals both values inside `OwnershipValidatedLirModule`.
Storage legalization consumes the inseparable pair through a private capability
and retains the report for P8A's future logical-to-backend cleanup-site mapping.

## Validation

The stable MSVC matrix uses
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc` and
`CARGO_BUILD_JOBS=2`.

| Command | Result |
|---|---|
| `cargo test --lib lir::ownership_validator::tests -j 2` | Passed: 37 tests |
| `cargo test --lib -j 2` | Passed: 292 tests |
| `cargo test --test characterization -j 2` | Passed: 7 tests |
| `cargo test --test lir_golden -j 2 -- --test-threads=1` | Passed: 24 tests |
| `cargo test --test native_jit -j 2 -- --test-threads=1` | Passed: 64 tests |
| `cargo test --test negative_abi -j 2` | Passed: 2 tests |
| `cargo test --test storage_legalization -j 2 -- --test-threads=1` | Passed: 3 tests |
| `cargo test --all-targets -j 2` | Passed: all library, binary, and integration targets |
| `cargo test --features categorical-egraph-pilot -j 2` | Passed: library 343; native JIT 65; all integrations and doctests |
| `cargo test --features heap-vector-pilot -j 2` | Passed: library 527; native JIT 65; all integrations and doctests |
| `cargo test --all-features -j 2` | Passed: library 687; native JIT 66; all integrations and doctests |

Pre-existing compiler warnings remain outside this checkpoint.
