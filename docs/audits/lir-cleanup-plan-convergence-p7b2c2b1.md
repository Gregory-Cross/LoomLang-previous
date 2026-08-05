# LIR cleanup-plan convergence audit (P7B.2C2B1)

## Scope and entry state

P7B.2C2B1 starts from `1a508209d4f6f267055aa5e7d01a20200dd70e0d`
(`Enforce canonical CFG ownership frames`). It consumes P7B.2C2A's exact
entry authority, atom-liveness, acquisition order, transactional instruction
transitions, edge normalization, join equality, loop convergence, and empty
successful-return guarantees.

This checkpoint establishes normal-path semantic cleanup convergence. It does
not claim recoverable-instruction failure snapshots, trap/abort cleanup,
backend cleanup binding completeness, or sealed validated-LIR construction.

## Canonical cleanup authority

The ownership fixed point now carries one private heterogeneous acquisition
sequence. Its current obligations are:

| Obligation | Canonical cleanup action |
|---|---|
| owned atom | `ReleaseAtom` |
| stack closure-environment lifetime | `EndStackLifetime` |
| raw heap dictionary allocation | `DestroyRawDictionary` |
| initialized stack dictionary contents | `DestroyStackDictionary` |
| stack dictionary storage lifetime | `EndStackDictionaryLifetime` |

Cleanup actions are derived by reversing the exact acquisition sequence. They
are never sorted, reconstructed from `ValueId`, or inferred from pointer
identity. `live_owned` remains an exact projection of the `OwnedAtom` entries
and is checked after each transition.

The older `DestroyRawEnvironment` cleanup action remains in the provenance
format, but current semantic LIR has no authoritative raw-environment resource
record from which the normal-path validator can safely mint or discharge that
obligation. P7B.2C2B1 therefore does not broaden its authority. Raw heap
closure environments continue to be represented by their published owned
atoms; exceptional raw-allocation cleanup belongs to P7B.2C2B2.

## Transactional transitions and replacement

`Retain` and Produced call results append exact owned obligations. `Release`
and Consumed call arguments remove the exact atom. Ownership-phi transfer
renames an obligation in place. Aggregate, sum, closure-environment, and heap
dictionary publication replace source obligations atomically at the earliest
removed position, preserving all unrelated acquisition order. A failed
replacement leaves its input frame unchanged.

Stack dictionary construction acquires storage lifetime before initialized
contents, so reverse cleanup destroys contents before ending storage lifetime.
Heap dictionary construction acquires a raw allocation obligation which
publication replaces with the exact resulting owner. A stack dictionary
lifetime cannot end while its content obligation remains active.

## Explicit stack-environment lifetime boundary

Stack closure-environment lifetime is now an explicit semantic LIR operation:
`EndStackEnvironmentLifetime`. The SSA lowering boundary computes the last use
of each stack environment, rejects terminator escape, and emits the semantic
end immediately after that use. The ownership validator consumes the exact
stack-lifetime obligation and borrow root there. Storage legalization merely
lowers the already-authorized operation; it no longer invents lifetime ends.
The interpreter follows the same explicit boundary.

This repair preserves the semantic/physical split: semantic LIR declares when
the lifetime ends, and backend legalization selects its physical form.

## Joins, loops, cleanup pads, and returns

Normal CFG joins require byte-for-byte-equivalent cleanup action sequences in
addition to exact owned-atom order and active stack roots. Equal owned sets do
not hide differences in resource obligation order. An entry backedge whose
cleanup frame differs from the preheader fails with a loop-convergence error.

A referenced `CleanupPad` plan must exist, be nonempty, contain no duplicate
action, reference an owned atom for every `ReleaseAtom`, and be unique among
referenced action vectors. At the cleanup-pad entry, its stored action sequence
must equal the reverse-order sequence reconstructed from the incoming frame.
Empty cleanup is represented by the absence of a cleanup-pad reference.

`CleanupPlanTable` is currently an append-only provenance interner, and its
entries are also historical values used while producers construct and replace
frames. The table has no authoritative plan-site/reference index. Consequently
P7B.2C2B1 rejects missing, duplicate, malformed, and contradictory *referenced*
plans, but deliberately does not label every unreferenced interner entry an
orphan. Doing so would mistake construction history for published cleanup
authority. A future orphan invariant requires an explicit authoritative
plan-site table; it must not be approximated by scanning interner storage.

A successful `Return` discharges Produced result owners and then requires no
remaining owned atom, raw dictionary, stack lifetime, stack dictionary
contents, stack root, or other cleanup obligation.

## Producer effects and canonical text

The only producer repair is moving stack closure lifetime discovery from
storage legalization into SSA lowering and materializing the semantic end
instruction. Existing 24 LIR goldens do not exercise stack closure storage, so
their canonical text remains unchanged. The storage and native-JIT suites
exercise the repaired producer and remain green.

## Focused crucibles

The ownership-validator suite adds direct checks for heterogeneous reverse
order, atomic in-place parent-to-child replacement, failure isolation,
equal-owner/different-resource join rejection, raw-resource return rejection,
missing referenced plans, and duplicate referenced plan vectors. Existing
closure, dictionary, sum, aggregate, call, edge, loop, storage, interpreter,
golden, and native suites continue to exercise generated programs.

## Deferred authority

Later-history note: P7B.2C2B2 establishes exact logical recoverable-failure
snapshots, call-transfer atomicity, allocation failure boundaries, and explicit
`Trap`, `Unreachable`, and invalid-sum-abort policy through an immutable
ownership validation report. Backend cleanup bindings remain deliberately
deferred. P7C remains the sole authority for constructing a sealed
`OwnershipValidatedLirModule` and preserving that report.

## Validation

The stable MSVC matrix uses
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc` and
`CARGO_BUILD_JOBS=2`.

| Command | Result |
|---|---|
| `cargo test --lib lir::ownership_validator::tests -j 2` | Passed: 30 tests |
| `cargo test --lib -j 2` | Passed: 285 tests |
| `cargo test --test characterization -j 2` | Passed: 7 tests |
| `cargo test --test lir_golden -j 2 -- --test-threads=1` | Passed: 24 tests |
| `cargo test --test native_jit -j 2 -- --test-threads=1` | Passed: 64 tests |
| `cargo test --test negative_abi -j 2` | Passed: 2 tests |
| `cargo test --test storage_legalization -j 2 -- --test-threads=1` | Passed: 3 tests |
| `cargo test --all-targets -j 2` | Passed: every library, binary, and integration target |
| `cargo test --features categorical-egraph-pilot -j 2` | Passed: library 336; native JIT 65; all integrations and doctests |
| `cargo test --features heap-vector-pilot -j 2` | Passed: library 520; native JIT 65; all integrations and doctests |
| `cargo test --all-features -j 2` | Passed: library 680; native JIT 66; all integrations and doctests |

Pre-existing compiler warnings remain outside this checkpoint.
