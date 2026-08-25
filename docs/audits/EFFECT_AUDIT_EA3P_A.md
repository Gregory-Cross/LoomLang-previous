# EffectAudit EA-3P-A Conformance Audit

Status: implementation complete; stopped before EA-2 preparation and routing

Starting authority: `8b24722d997c0a88773f07fd90d3524049e04d37`

Starting tag: `loom-v0.3.2-ea3p-contract-c2`

Implementation commits:

- `7f647c165009fac2bcdb324acafed3038a95dbf5` — complete EA-1 interpretation authority
- `3c3d50cdc68e83cb46243fbb6373108d7aab5cc9` — topology-bound operational-contract authority

## Result

EA-3P-A now provides a crate-private preparation authority without exposing an
EA-2 route or EA-3 resolution outcome. `EffectAuditPreparationSession` owns the
exact `CallableMaterializedMonoCatProgram`. Session construction independently
reconstructs the callable topology and compares both its complete canonical
bytes and its compact fingerprint.

The implementation establishes:

- a versioned, bytes-first `PrimitiveOperationalRegistryIdentity` covering
  every `PrimitiveId`;
- a versioned, bytes-first `LocalNodeSemanticsProfileIdentity` covering every
  `MonoCatNode` rule;
- one exhaustive node-rule dispatch shared by the executable EA-1 matcher and
  canonical profile reconstruction;
- manual, ordered-tree encoding of all operational-summary expression variants;
- the exact `OperationalBoundProfileV1::ExactOrMaximalUnknown` comparison;
- explicit-contract rejection of recursive-SCC expressions in effects,
  failures, and resources;
- sealed claim-origin kinds with a separately validated protocol relation;
- local-plus-canonical `TopologyBoundProtocolRef` validation;
- deterministic, insertion-order-independent sealed bound snapshots;
- independent reconstruction of imported records, indexes, summary bytes,
  origin bytes, topology authority, schemas, and snapshot bytes;
- structured duplicate, conflict, mismatch, collision, budget, and failed
  insertion diagnostics; and
- bounded iterative summary encoding with a small-stack lifecycle crucible.

No target identity, target layout, ABI identity, pointer, allocation order, or
raw arena coordinate enters an EA-1 or operational-summary stable identity.
Local protocol IDs remain exact-artifact lookup authority only; sealed record
bytes use the complete canonical protocol identity plus a topology-relative
ordinal.

## Transaction and absence behavior

Every fallible insertion stage completes before a record is appended. Failed
coordinate, origin, summary, and budget validation leaves the record table
unchanged. A failed explicit insertion is latched and prevents sealing, so it
cannot be reinterpreted as an absent bound. Only a successfully sealed session
may expose `MaximalUnknown` for a genuinely missing record.

Identical duplicate insertion and conflicting contract/origin insertion have
separate diagnostics. Sealing sorts records canonically, reconstructs the local
index, and publishes the snapshot into the owning session only after complete
encoding succeeds.

## Focused adversarial coverage

The 25 EA-3P-A tests cover:

- primitive and node-rule completeness, omissions, duplicates, versions, and
  forced digest collisions;
- representative exhaustive node dispatch and executable/descriptor
  coherence;
- ordinary, checked-arithmetic, OptionMap, and VectorMap delegation;
- parameterized Curry facts versus stable rule identity;
- exact tree shape/order, every recursive schema variant, explicit recursive
  rejection in all three dimensions, and the complete totality matrix;
- exact protocol-pair binding, canonical-only lookup failure, cross-artifact
  local-ID reuse, and insertion-order independence;
- duplicate/conflicting claims, every sealed origin kind, transactional record
  budgets, and failed-explicit-attempt behavior;
- independently reconstructed imported snapshots, schema mismatch, and sealed
  digest collision rejection; and
- depth-at-limit clone/compare/drop plus one-over rejection on a 512 KiB stack.

## Validation

Environment:

```text
toolchain = stable-x86_64-pc-windows-msvc
CARGO_TARGET_DIR = C:\Users\gregg\Loom-target-release-repair-msvc
CARGO_BUILD_JOBS = 2
```

| Command | Result |
| --- | --- |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_preparation:: -j 2` | 25 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_audit:: -j 2` | 10 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_structure:: -j 2` | 15 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_scc:: -j 2` | 38 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_resolution:: -j 2` | 58 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::callable_materialization:: -j 2` | 56 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib -j 2` | 537 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib --all-features -j 2` | 933 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2` | 537 library, 1 binary, 7 characterization, 24 LIR golden, 67 native-JIT, 2 negative-ABI, and 4 storage-legalization tests passed |
| `cargo +stable-x86_64-pc-windows-msvc test --test lir_golden -j 2 -- --test-threads=1` | 24 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --test native_jit -j 2 -- --test-threads=1` | 67 passed |

The repository's pre-existing warnings remain. EA-3P-A adds no production
warning other than expected dead-code warnings for its crate-private authority,
which has intentionally not yet been connected to an EA-2 or resolution route.

## Explicit deferrals

EA-3P-A does not publish `Ea3ResolutionOutcome`,
`Ea3dPreparedOperationalProgram`, a pass-through compiler artifact, a detached
public snapshot, or any raw-parts constructor. It does not build fresh EA-2,
inventory traversal/Iterate control, invoke or rewire EA-3C, select a route, or
start EA-3P-B, EA-3P-C, EA-3D, EA-3E, EA-4, usage/linearity, representation,
ownership, LIR, runtime, or backend work.

The next checkpoint is review of EA-3P-A before any EA-2 preparation authority
is connected to this owning session.
