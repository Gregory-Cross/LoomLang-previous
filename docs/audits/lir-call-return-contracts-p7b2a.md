# Exact LIR call and return contracts (P7B.2A)

## Scope and entry state

P7B.2A starts from `221671b2a2416831612f2bcd180d813f8f0cf54a`,
`Enforce LIR reachability and SSA dominance`. The protected, pre-existing
`src/lib.rs` edit remains outside this checkpoint with SHA-256:

```text
466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C
```

P7A supplies checked function-local IDs, exact instruction ownership, and
complete CFG-edge validation. P7B.1 supplies entry-rooted reachability,
definition ordering, and SSA dominance. P7B.2A establishes exact function
entry, static call, indirect call, function-reference, and return shape. It
does not validate ownership conventions or mint validated-LIR authority.

## Exact function entry contract

The entry block parameters and the function ABI parameters must have identical
length and identical slot order. Every corresponding slot must have the exact
`LirType` and exact `RepresentationId`; compatible machine layout is not an
acceptable substitute.

Calling conventions add these shape requirements:

```text
ClosureEntry
    exactly one HiddenEnvironment parameter
    parameter is first
    parameter type is EnvironmentRef

LoomInternal / RuntimeCallback / RuntimeImport
    no HiddenEnvironment parameter
```

Entry validation happens after P7A has proved the entry block and its parameter
definitions exist, and before instruction-specific semantic validation.

## Static calls and function references

`FunctionRef` resolves its exact `LirFunctionId`, produces exactly one value,
and that value has the builtin FunctionRef type and representation. If the
target definition has callable-protocol authority, the protocol must resolve
to an ABI identical to the target function declaration.

`CallStatic` resolves the exact target function. Its argument vector is checked
against the target ABI parameter vector, and its result vector is checked
against the target ABI result vector. Both checks require exact count, order,
type, and representation. The target calling convention is validated as part
of the same contract.

## Indirect calls and callable authority

`CallIndirect` must supply:

```text
callee value with exact FunctionRef type and builtin representation
declared AbiSignatureId
exact argument vector
exact result vector
```

The current lowering contract creates one unique `AbiSignatureId` for each
resolved callable protocol and reuses it only for definitions implementing that
protocol. P7B.2A therefore validates reverse authority: an indirect ABI must be
resolved by exactly one callable protocol. Zero matches return
`MissingCallableProtocol`; multiple matches return `AmbiguousCallableProtocol`.
The validator does not infer protocol identity from ABI shape. The resolved
protocol's domain, codomain, and effect identities must all exist.

Every indirect ABI has exactly one first hidden-environment parameter with
`EnvironmentRef` type. Arguments and results then receive the same exact slot
comparison used by entries, static calls, and returns.

## Return contract

Every `Return` value vector must exactly match the containing function ABI
result vector in count, order, `LirType`, and `RepresentationId`. The previous
dictionary-schema-only representation exception was removed. A generated drop
function declares no results and therefore rejects every nonempty return.

## Structured errors and panic isolation

`LirCallContractError` provides typed diagnostics for:

```text
entry count, type, and representation mismatch
missing, duplicate, misplaced, mistyped, or unexpected hidden environment
missing FunctionRef target and invalid FunctionRef result shape
FunctionRef callable-protocol disagreement
missing static callee
static argument/result count, type, and representation mismatch
missing indirect ABI
missing or ambiguous callable protocol
protocol/ABI or protocol-reference disagreement
indirect callee type or representation mismatch
indirect argument/result count, type, and representation mismatch
return count, type, and representation mismatch
```

Malformed focused fixtures execute under `catch_unwind`, require no panic, and
match the exact structured variant. The public characterization suite also
passes a malformed return through `LirValidator::validate`, proves it does not
panic, and recovers `ReturnValueCountMismatch` through the error source chain.

## Positive and negative crucibles

Positive fixtures prove exact static and indirect calls, closure-entry ABI
shape, function references, and returns. Negative fixtures independently cover
missing and extra slots, exact type mismatch, exact representation mismatch,
missing targets and ABIs, missing and ambiguous protocol authority, malformed
hidden environments, and invalid FunctionRef results. Existing P7A/P7B.1
ordering, dominance, malformed-ID, and CFG fixtures remain green.

## Producer repair: exact hidden-environment projection

The stricter validator exposed a real producer defect: dynamic calls could pass
an owned, static, stack, or heap environment representation directly to an ABI
slot requiring the canonical borrowed-environment representation. The machine
value was pointer-shaped, but its semantic representation was not exact.

SSA argument marshalling now emits an explicit `BorrowProjection` when the
hidden-environment source representation differs from the ABI slot. The
projection carries the expected type and representation and establishes a
borrowed/static alias; it does not retain, release, consume, or duplicate the
source owner. Hidden-environment effect propagation follows the projection.

Storage legalization recognizes a borrowed-environment projection of a
callable carrier as the published environment pointer and preserves its origin.
Stack lifetime analysis propagates aliases through the projection and keeps the
underlying slot live through its last projected use. Backend legality accepts
that exact active-stack projection. The backend-legal artifact carries the
canonical borrowed-environment representation identity. Native preflight
permits a representation-changing `BorrowProjection` only when its result uses
that exact identity and both values are published-environment carriers; it does
not introduce a general representation-conversion exemption.

Native dictionary fixtures now expose method environments as borrowed values.
The promoted-method fixture explicitly projects its managed environment to the
canonical borrowed ABI slot while retaining the promoted owner as the borrow
root. These are bounded support and fixture changes for the producer repair;
ownership transfer semantics remain unchanged.

The repair deliberately changes two validated LIR snapshots,
`forward_call.lir` and `make_adder.lir`, by making the previously implicit
borrow projection explicit. The golden harness validated each module and
executed its semantic checks before the two snapshots were updated. No other
snapshot changed.

## Deferred authority

P7B.2A deliberately does not establish:

```text
ParameterOwnership versus argument ValueOwnership
ResultOwnership versus result ValueOwnership
consumed-argument transfer or produced-result creation
borrowed-return escape rules
CFG ownership and cleanup-state joins
ownership-validated LIR typestate
backend-legal or executable authority
```

`OwnershipValidator` remains separate. P7B.2B owns call and return ownership
conventions, P7B.2C owns CFG ownership joins, and P7C may seal validated LIR
only after both are complete.

## Validation

The full required matrix ran with the stable MSVC toolchain,
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc`, and
`CARGO_BUILD_JOBS=2`:

| Command | Result |
|---|---|
| Focused `lir::validator::tests` | Passed: 47 tests |
| `cargo test --lib -j 2` | Passed: 258 tests |
| `cargo test --test characterization -j 2` | Passed: 7 tests |
| `cargo test --test lir_golden -j 2 -- --test-threads=1` | Passed: 24 tests |
| `cargo test --test native_jit -j 2 -- --test-threads=1` | Passed: 64 tests |
| `cargo test --all-targets -j 2` | Passed: complete suite |
| `cargo test --features categorical-egraph-pilot -j 2` | Passed: complete suite; native JIT 65 tests |
| `cargo test --features heap-vector-pilot -j 2` | Passed: library 493 tests; native JIT 65 tests; all integration and doctest groups |
| `cargo test --all-features -j 2` | Passed: library 653 tests; native JIT 66 tests; all integration and doctest groups |

The existing repository warnings remain unchanged and are outside P7B.2A.

## Later history: P7B.2B

P7B.2B assigns exact ownership meaning to the slot vectors proven here. Entry
parameters, call arguments/results, and returns now agree with their
`ParameterOwnership`/`ResultOwnership`, ownership atoms, ultimate roots, borrow
regions, and environment origins. Call preflight is transactional and rejects
consume/borrow aliasing across distinct projections. CFG ownership convergence
and validated-LIR authority remain deferred. See
`docs/audits/lir-call-return-ownership-p7b2b.md`.
