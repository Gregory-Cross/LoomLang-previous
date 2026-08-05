# Exact CFG ownership edges and ownership phis (P7B.2C1)

## Scope and entry state

This checkpoint starts from
`335861b926be6b67dfc41b6a1df418e61eb466ab`, `Complete interprocedural
borrow lineage validation`. The pre-existing `src/lib.rs` edit remains
excluded and retains SHA-256
`466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C`.

P7B.2C1 makes stored CFG ownership transformations and ownership-phi inputs
exact. It does not implement the global ownership-frame and cleanup fixed point
reserved for P7B.2C2, and it does not mint validated-LIR authority.

## Previous limitation

`CfgEdgeId` already identified a successor by source block and successor
ordinal, but `OwnershipPhi::incoming` used only predecessor `BlockId`. That
representation could not distinguish two branch or switch edges from the same
source block to the same destination. It also allowed physical ownership
trampolines to obscure the semantic edge whose transfer they implement.

The repaired representation is:

```text
OwnershipPhiIncoming {
    edge: CfgEdgeId { source, successor_ordinal },
    atom: OwnershipAtomId,
}
```

Incoming entries are canonicalized by exact edge identity. No secondary
block-only input authority remains.

## Semantic edge inventory

The ownership validator reconstructs every reachable successor edge in encoded
terminator order:

```text
Jump              ordinal 0
Branch then/else  ordinals 0/1
Switch arms       ordinals 0..N-1
Switch default    ordinal N
```

Direct edges retain their physical target. An edge that physically enters a
validated `OwnershipTrampoline` is collapsed to its declared logical
destination while retaining the original edge ID and source arguments. Only a
block with the exact trampoline origin, original edge, destination, predecessor,
successor, and argument-preservation contract is collapsible. Arbitrary
single-predecessor blocks are never collapsed.

## Exact join and edge-plan contract

The validator derives the required action list from source arguments,
destination parameters, per-value and logical-bundle provenance, phi records,
and authorized promotion trampolines. It then compares that list against the
stored plan:

- trivial-to-trivial and fully proven static-to-static joins require no plan;
- borrowed-to-borrowed joins require the exact region and ultimate root and
  require no plan;
- an owned atom continuing as the same owned atom requires no plan;
- a distinct owned atom entering an owned phi requires exactly one
  `MoveOwnedIntoPhi`;
- lexical borrow promotion requires the declared `PromoteBorrowToOwned`, the
  exact trampoline `Retain`, and the corresponding phi move;
- unsupported disposition mixtures fail closed.

For every semantic edge, a nonempty derived list requires one matching stored
plan; an empty list forbids a stored plan. Destination, variant, source bundle,
source atom and region, result atom/phi, destination parameter, and canonical
action order are compared exactly. Missing, duplicate, extra, mismatched, and
orphan plans return structured errors.

## Phi and promotion validation

Every phi result atom must point back to its exact phi and must be the authority
of one unambiguous destination logical bundle. Its representation must agree
with that bundle. Every incoming edge must reach the destination, carry the
declared owned atom, and have exactly one matching move action when the source
atom changes. Conversely, every move must occur in exactly one phi input set.

Promoted edges continue to use the original semantic edge ID. The validator
checks the source borrowed atom and region, the Retain-produced owned atom, the
physical trampoline, exact retained argument position, logical destination,
and following phi move. A different Retain or an unrelated changed argument
cannot satisfy the plan.

Parallel edges therefore remain distinct even when source and destination
blocks are identical. Loop preheader and backedge inputs are represented by
their exact edge IDs. A backedge that deliberately continues the phi result
atom directly needs no redundant move action; a different incoming atom does.

## Producer repairs

The SSA join producers now construct edge-keyed inputs for owned joins and for
borrowed edges promoted through ownership trampolines. Promoted inputs retain
the original source edge rather than the trampoline's physical jump edge.

Loop and structural transport also preserve authoritative per-value atoms.
When a logically trivial transport bundle contains an ownership-bearing
physical companion, that field atom is preserved without fabricating a
whole-bundle owner. Managed bundles continue to carry their required summary
authority. The existing native loop, closure, dictionary, sum, and borrowed
callable fixtures exercise these producer paths.

The heap-vector option-fusion planning crucible exposed an atom-free inactive
materialized-sum scalar marked `Consumed` on one source path and joined into a
trivial destination slot. The join classifier now admits that exact
non-environment, atom-free companion case without treating it as an ownership
transfer; managed or atom-bearing `Consumed` inputs remain rejected. The
option-fusion test now validates the unfused LIR directly before candidate
comparison, preventing this producer path from silently degrading into an
optimizer-candidate failure code.

## Crucibles

Focused tests establish:

- parallel branch edges from one source to one destination remain distinct;
- missing, duplicate, and atom-mismatched phi inputs fail with structured
  diagnostics under `catch_unwind`;
- missing, mismatched, and orphan edge plans fail closed;
- loop-carried owners use exact preheader/backedge identities;
- borrowed-callable selection and native iterate loops preserve their prior
  ownership and execution behavior;
- canonical native dictionary joins preserve exact borrowed regions.

## Deferred authority

P7B.2C1 deliberately does not replace `validate_cfg_ownership` with canonical
block-entry ownership frames. Live-owned-token convergence, acquisition order,
borrow-root liveness, cleanup-plan equality, trap cleanup, loop cleanup fixed
points, terminal obligations, validated-LIR construction authority, and result
pipeline integration remain P7B.2C2 and P7C work.

## Validation

The stable MSVC matrix uses
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc` and
`CARGO_BUILD_JOBS=2`.

| Command | Result |
|---|---|
| `cargo test --lib -j 2` | Passed: 272 tests |
| `cargo test --test characterization -j 2` | Passed: 7 tests |
| `cargo test --test lir_golden -j 2 -- --test-threads=1` | Passed: 24 tests |
| `cargo test --test native_jit -j 2 -- --test-threads=1` | Passed: 64 tests |
| `cargo test --test negative_abi -j 2` | Passed: 2 tests |
| `cargo test --test storage_legalization -j 2` | Passed: 3 tests |
| `cargo test --all-targets -j 2` | Passed: every library, binary, and integration target |
| `cargo test --features categorical-egraph-pilot -j 2` | Passed: library 323; native JIT 65; all integration and doctest groups |
| `cargo test --features heap-vector-pilot -j 2` | Passed: library 507; native JIT 65; all integration and doctest groups |
| `cargo test --all-features -j 2` | Passed: library 667; native JIT 66; all integration and doctest groups |
| `cargo xtask spec-check manifest` | Passed |
| `cargo fmt --all -- --check` | Passed |
| `git diff --check` | Passed |

Pre-existing compiler warnings remain outside P7B.2C1.

## Later history

P7B.2C2A replaces the coarse `ValueId` path dataflow with private canonical
`OwnershipAtomId` frames. It uses this checkpoint's exact semantic edges,
edge-keyed phis, and action plans to require exact live-set, acquisition-order,
and active-stack-root convergence at every block and loop. Cleanup-plan and
terminal cleanup convergence remain deferred to P7B.2C2B.
