# EffectAudit EA-3D-B Conformance Audit

Status: private VectorMap implementation complete; stopped before EA-3D-C

Starting authority: `f993fab85a7663e920deaef9a757de52f2325443`

Starting tag: `loom-v0.3.2-ea3d-a`

Implementation commit:

- `08d28db` — Add private VectorMap finite-control authority

## Result

EA-3D-B extends the private EA-3D-A transaction with one occurrence-sensitive
finite-carrier equation for each prepared VectorMap occurrence. It consumes the
exact sealed EA-1 local facts, EA-2 structural region and outcomes, W1 callback
topology, EA-3B SCC relations, and topology-bound callback authority already
owned by `Ea3dPreparedOperationalProgram`. No caller can supply those pieces
independently.

The stored recurrence records one callback binding per dynamic traversal entry,
then reuses that binding for every element. Runtime vector length never creates
an equation, binding, candidate arm, bound, or static obligation. Closed
candidates preserve exact W1 order and internal/external SCC relations;
OpenExplicit preserves its exact bound and claim origin; MaximalUnknown retains
its occurrence-bound protocol without fabricating authority.

## Causal equation

The private equation retains this typed control shape:

```text
VectorDestinationAllocationAttempt
    allocation failure -> AllocationFailure
                          no callback, rollback, or publication
    allocation success -> finite element recurrence
        exhausted       -> ResultPublication
        callback success -> same recurrence
        callback recoverable failure -> InitializedPrefixRollback
                                        no publication
        callback nonreturn -> no rollback claim and no publication
```

Callback success, recoverable failure, and nonreturn are children of the exact
callback invocation rather than an unrelated choice. The success backedge must
target its own equation. The equation retains exact EA-2 region and outcome
identities and `CallbackCardinality::RepeatZeroOrMore`.

## Exact intrinsic consumption and projection

EA-3D-B independently reconstructs the EA-1 VectorMap local facts and requires
exactly one contribution of each intrinsic atom:

- `StatusPartial`;
- `AllocationFailure`; and
- `VectorDestinationAllocationAttempt` followed by its correlated allocation
  outcome.

Callback effects and resources remain under recurrence. Known allocation
failure is never erased by unknown callback authority. The private may-failure
view retains all known callback cases plus `AllocationFailure`, independently
reconstructs itself from the complete stored failure expression, and carries a
separate `contains_unknown` bit.

Totality is projected exactly as follows:

| Callback | VectorMap |
| --- | --- |
| `ProvenTotal` | `StatusPartial` |
| `StatusPartial` | `StatusPartial` |
| `GeneralRecursive` | `GeneralRecursive` |
| `Unknown` | `Unknown` |

Finite carrier recurrence adds no `GeneralRecursive` claim. Failure and
totality remain independent. Closed arms are joined only for summary queries;
the exact ordered binding authority remains stored.

## Reconstruction, transaction, and limits

The transaction reserves occurrence coordinates deterministically, constructs
one binding, fills one typed equation, derives its projection, reconstructs the
equation from sealed EA-1/EA-2/source authority, reconstructs may-failure from
the stored failure tree, and validates all expression/equation/binding/outcome
relations before returning its still-private transaction.

The new checked limits cover:

- VectorMap equations: 16,384;
- finite-recurrence references: 262,144;
- callback-outcome edges: 262,144;
- intrinsic-atom validation: 262,144;
- VectorMap projection work: 2,097,152;
- may-failure query work: 2,097,152;
- reconstruction work: 2,097,152; and
- aggregate EA-3D-B work: 4,194,304.

Each B-specific ceiling succeeds at its measured charge and fails one below.
All arithmetic is checked. Eight injected failure points publish no object.
Accepted recurrence destruction and late-failure cleanup both complete on a
512 KiB stack.

## Private boundary and deferrals

`effect_control` remains a private child module. The callback provider has no
production implementation. `EffectAuditPreparationSession::resolve` remains
unchanged, and control-bearing input still stops at
`RequiresControlResolution`.

EA-3D-B publishes no `Ea3dReadyOperationalProgram`, partial B-ready typestate,
definition summary, SCC equation-set identity, final pending obligation, or
artifact accepted by a later compiler phase. It adds no Iterate recurrence,
combined resolver, signature inference, SSA/LIR traversal lowering, ownership,
physical layout, runtime, native, EA-3E, or EA-4 authority.

## Focused coverage

The private module now has 123 tests:

- the 59 inherited EA-3D-A tests;
- all 63 individually named EA-3D-B crucibles; and
- one additional independent may-failure-index tamper crucible.

The B crucibles cover the allocation frame, callback outcome causality,
per-entry binding stability, real two-candidate and mixed internal/external
fixtures, open and maximal-unknown authority, all four totality mappings,
known-plus-unknown failure projection, occurrence/backedge tampering,
completeness, every B budget, every B injection point, bounded-stack lifecycle,
and architecture firewalls.

## Validation

Environment:

```text
toolchain = stable-x86_64-pc-windows-msvc
CARGO_TARGET_DIR = C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS = 2
```

| Command | Result |
| --- | --- |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_preparation::effect_control::tests -j 2 -- --test-threads=1` | 123 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_preparation:: -j 2 -- --test-threads=1` | 166 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_resolution:: -j 2` | 65 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_structure:: -j 2` | 15 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_scc:: -j 2` | 38 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::callable_materialization:: -j 2` | 56 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib -j 2` | 685 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib --all-features -j 2` | 1,081 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2` | passed: 685 library, 1 binary, 7 characterization, 24 LIR golden, 67 native-JIT, 2 negative-ABI, and 4 storage-legalization tests |
| `cargo +stable-x86_64-pc-windows-msvc test --test lir_golden -j 2 -- --test-threads=1` | 24 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --test native_jit -j 2 -- --test-threads=1` | 67 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc check --all-features -j 2` | passed; established warnings only |
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | passed |
| `cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest` | passed |

## Conformance disposition

`TARGET-PIPE-008` remains `PARTIAL_CURRENT_IMPLEMENTATION`. EA-3D-A private
OptionMap authority and EA-3D-B private VectorMap authority are implemented.
There is no production ready typestate. Iterate, combined EA-3C/EA-3D
resolution, EA-3E, and EA-4 remain pending.
