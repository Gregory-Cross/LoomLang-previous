# Canonical CFG ownership frames (P7B.2C2A)

## Scope and entry state

This checkpoint starts from
`861e8736b495141f109e27fd6ee0a47bf92ad262`, `Enforce exact CFG ownership
edges and phis`. The pre-existing `src/lib.rs` edit remains excluded and keeps
SHA-256
`466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C`.

P7B.2C2A consumes P7B.2C1's exact semantic-edge inventory, edge-keyed phis,
and exact stored action plans. It replaces the previous `HashSet<ValueId>`
path model with a validator-private, atom-authoritative fixed point. It does
not prove cleanup-plan convergence and does not mint validated-LIR authority.

## Canonical frame and entry authority

`CfgOwnershipFrame` contains exactly:

```text
live_owned: set<OwnershipAtomId>
acquisition_order: sequence<OwnershipAtomId>
active_stack_roots: set<BorrowRoot>
```

The set and ordered sequence must contain the same atoms exactly once. Static
and borrowed atoms never become owned cleanup obligations. Entry construction
uses only consumed ABI parameter atoms in ABI order; it does not call
`OwnershipFrame::from_provenance` and therefore does not make Retain,
CallResult, phi, or destructive-extraction atoms live before their defining
operation.

## Instruction transfer matrix

Every current `Instruction` variant has an explicit disposition in one
exhaustive match. Transfer runs against a cloned frame, so failed preflight or
late validation cannot mutate the predecessor state.

| Instruction family | Canonical transition |
|---|---|
| Scalar, load/store, references | Validate operands; publish only declared owned results |
| `Retain` | Validate source root, then append the exact Retain atom |
| `Release` | Remove the exact owned atom once |
| Static/indirect call | Preflight all slots; consume parameters in ABI order; append Produced results in ABI order |
| `MakeEnvironment` | Consume moved capture atoms, then publish the exact environment result |
| `ConstructSum` | Consume active payload owners; publish only the declared sum owner |
| Aggregate/sum consume | Replace parent position with exact child atoms in provenance order |
| Drop-field take | Publish the exact DropField/SumDropField/DictionaryDropField atom |
| Dictionary store | Consume an owned stored environment when declared; immortal and borrowed fields add no owner |
| Borrow projection | Validate full region/root authority; add no cleanup obligation |
| Stack dictionary lifetime | Activate/deactivate exact stack roots |

Unpublished raw dictionary handles remain construction capabilities rather
than lexical borrows. Their cleanup convergence is deliberately deferred to
P7B.2C2B.

## Borrow-root liveness

Borrow validation walks parent regions iteratively, rejects missing regions or
cycles, and requires one unchanged ultimate root. Owned roots must be in the
current live set; immortal and validated external-parameter roots remain
available; stack environment and dictionary roots must be active. Consuming
an owned root therefore invalidates later uses of every derived borrow without
creating a borrow cleanup obligation.

Static authority still requires the complete conjunction of static ownership,
an eligible carrier, an `ImmortalStatic` environment origin for environment
values, and an `ImmortalStatic` atom for nontrivial representations. Managed
environment and dictionary carriers may denote immortal values only under this
complete conjunction.

## Edge normalization and fixed point

Each source terminal frame is transferred through the exact P7B.2C1 semantic
`CfgEdgeId`. Direct continuation preserves atom position. `MoveOwnedIntoPhi`
renames the atom in place. Borrow promotion publishes the exact Retain atom in
trampoline order and immediately renames it to the destination phi atom, so no
temporary owner reaches the logical join.

Every source owner needs exactly one destination disposition; no destination
owner may appear without incoming authority. Parallel switch and branch edges
remain distinct. The physical trampoline is never treated as a second logical
predecessor.

The deterministic worklist stores the first normalized incoming frame and
requires later frames to agree in live atoms, acquisition order, and active
stack roots. It performs no union, intersection, widening, or `ValueId`-based
join. Equal atom sets in different acquisition orders are rejected. Preheader
and backedge frames must converge exactly after phi normalization.

## Terminal and semantic-poison policy

`Return` discharges each Produced result atom exactly once and then requires an
empty live-owned frame. Trivial, static, and borrowed returns remove no owner.
Trap, abort-invalid-sum, and unreachable terminals preserve their frames for
P7B.2C2B; this checkpoint does not synthesize or judge their cleanup.

The sole atom-free `Consumed` exception remains an inactive materialized-sum
scalar companion proven by its `ConstructSum` provenance and destination
shape. It is non-environment, atom-free, cleanup-free, and transported only to
a trivial matching destination. It never becomes live, authorizes a borrow,
or satisfies an owned destination. Every broader `Consumed -> Trivial` case is
rejected.

## Producer repairs

Canonical validation exposed missing producer authority rather than requiring
validator exemptions:

- closure and sum drop-field extraction now create exact owned result atoms
  and value bundles before their ordinary `Release`;
- direct native dictionary fixtures attach exact Retain atoms and bundles;
- static dictionary and method-environment fixtures carry complete immortal
  origins and atoms;
- borrowed dictionary-method projections point to their exact published
  dictionary owner and bundle;
- materialized `Case` routes an inactive atom-free scalar companion through an
  explicit trivial arm parameter on the exact `Switch` edge, so an impossible
  arm never reads the `Consumed` source directly.

No snapshot text or lowering semantics was changed. Function references remain
trivial, raw dictionary construction handles remain separately scoped, and no
ownership identity is inferred from pointer equality.

## Crucibles

Focused tests cover entry exclusion of locally declared atoms, in-place phi
rename order, duplicate acquisition and consumption, equal-set/different-order
join rejection, transactional failure isolation, and the architectural ban on
global provenance-frame initialization. Existing ownership suites continue to
exercise entry/call/return contracts, exact edge plans, loop phis, borrow
lineage, static authority, aggregate/environment transfer, and parallel edges.
The golden, native-JIT, storage, sum, option-fusion, dictionary, closure,
iterate, and vector matrices exercise generated programs.

## Later history

P7B.2C2B1 establishes normal-path cleanup-plan convergence over a private
heterogeneous acquisition frame, reverse-order cleanup derivation, explicit
stack-environment lifetime ends, exact join/loop equality, referenced-plan
integrity, and empty successful returns. P7B.2C2B2 still owns exceptional and
recoverable-failure cleanup plus backend bindings. P7C remains the sole future
authority for constructing a sealed `OwnershipValidatedLirModule`.

## Validation

The stable MSVC matrix uses
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc` and
`CARGO_BUILD_JOBS=2`.

| Command | Result |
|---|---|
| `cargo test --lib -j 2` | Passed: 278 tests |
| `cargo test --test characterization -j 2` | Passed: 7 tests |
| `cargo test --test lir_golden -j 2 -- --test-threads=1` | Passed: 24 tests |
| `cargo test --test native_jit -j 2 -- --test-threads=1` | Passed: 64 tests |
| `cargo test --test negative_abi -j 2` | Passed: 2 tests |
| `cargo test --test storage_legalization -j 2` | Passed: 3 tests |
| `cargo test --all-targets -j 2` | Passed: every library, binary, and integration target |
| `cargo test --features categorical-egraph-pilot -j 2` | Passed: library 329; native JIT 65; all integrations and doctests |
| `cargo test --features heap-vector-pilot -j 2` | Passed: library 513; native JIT 65; all integrations and doctests |
| `cargo test --all-features -j 2` | Passed: library 673; native JIT 66; all integrations and doctests |

Pre-existing compiler warnings remain outside P7B.2C2A.
