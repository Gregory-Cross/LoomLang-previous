# Exact LIR call and return ownership (P7B.2B)

## Scope and entry state

P7B.2B starts from `384aa7fbf282ef02bc6aa942054d9fa0d93b54e2`,
`Enforce exact LIR call and return contracts`. The protected, pre-existing
`src/lib.rs` edit remains outside this checkpoint with SHA-256:

```text
466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C
```

P7B.2A proves exact ABI slot count, order, type, representation, calling
convention, and indirect callable authority. P7B.2B assigns exact ownership
meaning to those slots. It does not strengthen ownership convergence across
CFG joins and does not mint validated-LIR authority.

## Ownership authority inventory

The implementation exhaustively handles the current authorities:

| Authority | Interprocedural meaning |
|---|---|
| `ParameterOwnership::Trivial` | Ordinary trivial value, or a completely proven immortal/static value where the representation admits it; never transfers an owned token. |
| `ParameterOwnership::Borrowed` | Live borrowed atom rooted in the exact external parameter authority, or proven immortal/static authority; preserves its owner. |
| `ParameterOwnership::Consumed` | Live managed atom from `OwnershipAtomSource::Parameter(i)` at entry and a one-time ownership transfer at a call. |
| `ResultOwnership::Trivial` | No ordinary owned obligation; an environment is permitted only through the complete immortal/static conjunction. |
| `ResultOwnership::Produced` | A new call result publishes `OwnedOrigin::CallResult` and `OwnershipAtomSource::CallResult`; a callee return transfers any valid live owned producer. |
| `ResultOwnership::BorrowedFrom` | Resolves `Parameter(i)`, `HiddenEnvironment`, or `Static` to actual caller/callee authority; `Projection`, `StackEnvironment`, and `StackDictionary` are rejected as ABI sources. |

`ValueOwnership::{Trivial, Static, Borrowed, Owned, Consumed}` each has an
explicit disposition. `Consumed` is never valid at function entry, call
input, call output, or return. `OwnedOrigin` variants remain valid local
producer identities; only `Parameter(i)` is accepted for a consumed entry,
only `CallResult` is accepted for a produced call result, and all lawful live
owned producers may be transferred through a produced return.

`OwnershipAtomOrigin::{Owned, Borrowed, ImmortalStatic}` is the provenance
authority. Owned atoms retain their exact `OwnershipAtomSource` across
parameters, heap creation, retain, calls, drop fields, aggregate/sum
operations, and ownership phis. Borrowed atoms resolve through a checked
region to `BorrowRoot::{OwnedAtom, ExternalParameter, ImmortalStatic,
StackEnvironment, StackDictionary}`. Static authority is never inferred from
pointer bits.

`EnvironmentOrigin::{ImmortalStatic, Stack, RcHeap}` is checked jointly with
value and atom metadata. Function-local stack roots are registered in the
function's immutable provenance, remain live only in that function, and are
never legal ABI result sources.

## ABI and entry contracts

ABI ownership is checked against authoritative representation ownership:

```text
Trivial       -> trivial shape or explicitly static-compatible representation
Borrowed      -> BorrowableReference
Consumed      -> nontrivial Managed representation
Produced      -> nontrivial Managed representation
BorrowedFrom  -> BorrowableReference plus stable source policy
```

Entry parameters then require exact metadata:

```text
Trivial ordinary     -> ValueOwnership::Trivial, no atom
Trivial immortal     -> Static + ImmortalStatic environment + ImmortalStatic atom
Borrowed user i      -> Borrowed(Parameter(i)) + ExternalParameter(i) root
Borrowed hidden zero -> Borrowed(HiddenEnvironment) + ExternalParameter(0) root
Consumed i           -> Owned(Parameter(i)) + owned Parameter(i) atom
```

Checked lookups and `LirOwnershipContractError` preserve typed failure sources
through the containing function context.

## Transactional call boundary

Static and indirect calls share one ownership preflight. Before the existing
forward dataflow removes any live owner, the validator checks every argument,
resolves every ultimate authority root, detects duplicate consumed roots,
detects a consumed/borrowed alias anywhere in the argument vector, and checks
every result publication and borrowed lineage.

Call-state updates are copy-then-commit operations. Both the instruction-local
consumed/sink sets and the block live-owner set are cloned, completely
validated, and assigned only after success. A late slot error cannot leave an
earlier owner removed.

The consumed/borrowed comparison follows borrow regions to the ultimate root;
it does not compare `ValueId`, immediate atom, representation, or physical
pointer identity. Static authority is never inserted into a consumed root set.

## Call result publication

Produced results require the exact call-result owner, atom source,
representation, and `RcHeap` environment origin. Borrowed results are lowered
with actual call arguments available. The producer creates a distinct result
value and borrowed atom while reusing the actual argument's exact live region.
Two `BorrowedFrom(Parameter(0))` outputs therefore retain distinct result
identities but share one source root and lifetime authority. No retain,
release, or owned atom is introduced.

The validator checks both the ultimate root and exact source region. A result
that claims the right parameter root through a newly fabricated region fails
with `BorrowedCallResultRegionMismatch`.

## Return discharge and static escape

Trivial returns reject ordinary ownership and borrows. Produced returns require
a live owned atom with matching representation and transfer it to the caller;
the callee-side origin need not be `CallResult`. Borrowed returns resolve their
declared parameter or hidden-environment authority against entry values.

Stack environment values always fail return escape. Immortal/static values are
exempt from lexical expiry only after proving the complete conjunction:

```text
ValueOwnership::Static
compatible static/borrowable representation
EnvironmentOrigin::ImmortalStatic for environment values
OwnershipAtomOrigin::ImmortalStatic when the shape carries an atom
BorrowSource::Static for a BorrowedFrom static ABI result
```

Contradictory metadata such as `Static + RcHeap` is a typed rejection.

## Producer repairs

SSA lowering now:

- gives consumed environment entries `RcHeap` origin;
- attaches exact external-parameter borrowed atoms to closure, dictionary, and
  sum drop-glue entry values;
- replaces hidden-environment sentinel parameter indexes with exact roots;
- registers function-local stack environment/dictionary roots rather than
  pretending they are external parameters;
- marshals every borrowed ABI argument through an explicit projection when
  required;
- annotates borrowed call results from actual argument atoms and regions;
- keeps repeated borrowed results in one region without coalescing values.

Callable and dictionary representations now have protocol-preserving borrowed
forms. They retain the exact callable signature or dictionary schema, physical
components, size, alignment, and passing mode while changing only the
ownership class from `Managed` to `BorrowableReference`. Managed and borrowed
lookups are separate and unambiguous; neither physical-layout equality nor a
local arena identifier can substitute one ownership contract for the other.

Generated dictionary thunks and hand-authored native fixtures now derive entry
borrow authority from the declared ABI, attach exact roots and regions to
dictionary projections, and record complete stack-dictionary bundle atoms.
The native preflight accepts only the narrow, geometry-identical managed-to-
borrowed dictionary projection proven by those records.

The hand-authored nested-environment interpreter fixture now records the heap,
retain, and outer-environment atoms its instructions already create. No LIR
snapshot changed for that fixture.

## Crucibles

Focused tests prove:

- exact entry atoms and legacy branch/loop ownership remain valid;
- one call cannot consume an owner and borrow a projection of that owner;
- the malformed call is panic-free and repeatably rejected, demonstrating
  immutable preflight input;
- two borrowed call results preserve one exact source region while remaining
  distinct values and atoms;
- a second, same-root but fabricated region is rejected;
- contradictory static environment metadata returns a typed error;
- function-local stack borrows cannot be retained, heap-stored, or returned;
- generated stack closure, recursive closure, static closure, drop glue, and
  nested managed-environment fixtures satisfy the stricter boundary.

The complete golden, negative ABI, storage legalization, vector, and native
JIT suites exercise trivial, static, borrowed, consumed, produced, retained,
dictionary, sum, closure, and drop-glue paths.

## Deferred authority

P7B.2B does not establish:

```text
complete per-edge ownership-state equivalence
EdgeOwnershipAction coverage and ownership-phi incoming completeness
borrow promotion and owned-move convergence across branches/Switch/loops
cleanup obligation convergence
OwnershipValidatedLirModule construction authority
backend-legal or executable authority
```

Those remain P7B.2C and P7C.

## Validation

The required stable-MSVC matrix uses
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc` and
`CARGO_BUILD_JOBS=2`.

| Command | Result |
|---|---|
| `cargo test --lib -j 2` | Passed: 262 tests |
| `cargo test --test characterization -j 2` | Passed: 7 tests |
| `cargo test --test lir_golden -j 2 -- --test-threads=1` | Passed: 24 tests |
| `cargo test --test native_jit -j 2 -- --test-threads=1` | Passed: 64 tests |
| `cargo test --test negative_abi -j 2` | Passed: 2 tests |
| `cargo test --test storage_legalization -j 2` | Passed: 3 tests |
| `cargo test --all-targets -j 2` | Passed: every library, binary, and integration target |
| `cargo test --features categorical-egraph-pilot -j 2` | Passed: library 313; native JIT 65; all integration and doctest groups |
| `cargo test --features heap-vector-pilot -j 2` | Passed: library 497; native JIT 65; all integration and doctest groups |
| `cargo test --all-features -j 2` | Passed: library 657; native JIT 66; all integration and doctest groups |
| `cargo xtask spec-check manifest` | Passed |
| `cargo fmt --all -- --check` | Passed |
| `git diff --check` | Passed |

Pre-existing warnings remain outside P7B.2B.

## Later-history correction: P7B.2B-R

P7B.2B established exact call-result region preservation and borrowed-return
ultimate-root validation. The later P7B.2B-R checkpoint completes two omitted
parts of that contract:

- a static actual passed through a borrowed parameter now propagates immortal
  authority through `BorrowedFrom(Parameter(i))` and
  `BorrowedFrom(HiddenEnvironment)` without requiring a lexical region;
- a lexical borrowed return must use the exact entry region or a proven
  descendant, rather than merely presenting an unrelated region with the same
  ultimate root.

P7B.2B-R also adds bundle-aware Produced-result token uniqueness and defensive
arity checks. This note preserves the original audit as historical evidence;
the repair details live in
`docs/audits/lir-interprocedural-lineage-repair-p7b2br.md`.

## Later-history reference: P7B.2C1

P7B.2C1 later establishes exact source-and-successor identity for CFG ownership
edge plans and ownership-phi inputs, including parallel edges and authorized
ownership trampolines. It preserves the call/return contract recorded here;
the later edge/phi audit is
`docs/audits/lir-ownership-edges-and-phis-p7b2c1.md`.
