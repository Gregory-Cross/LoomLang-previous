# EffectAudit EA-3D-A Conformance Audit

Status: private implementation complete; stopped before EA-3D-B/C publication

Starting authority: `a29ac0dd033df6b3fa6010788f67f90f3f78c799`

Starting tag: `loom-v0.3.2-ea3d-contract-c1`

Implementation commit:

- `8ba662c` — Add private EA-3D control and OptionMap authority

## Result

EA-3D-A adds one private, transaction-owned control arena for the OptionMap
portion of the frozen EA-3D-C1 contract. The implementation consumes the exact
sealed `Ea3dPreparedOperationalProgram` and derives its occurrence inventory,
W1-CM V4 topology, EA-2 structural regions, EA-3B V2 relations, protocol table,
and topology-bound contract snapshot from that owned source. Callers cannot
provide any of those authorities separately.

The implementation establishes:

- distinct typed IDs for control equations, callback bindings, and control
  expressions;
- deterministic reservation of one control equation per complete structural
  occurrence coordinate before any equation body is filled;
- exactly one callback binding equation per static occurrence, with explicit
  `PerDynamicTraversalEntry` scope;
- exact closed, explicit-open, and maximal-unknown callback dispositions;
- exact W1 arm order and current-artifact `DefId`, canonical definition
  identity, and EA-3B internal/external SCC relation for every closed arm;
- independent binding reconstruction from the prepared traversal, W1 topology,
  EA-3B authority, and sealed bounds;
- one shared OptionMap equation whose None and Some projections carry effects,
  failures, resources, totality, and callback cardinality;
- conservative closed-arm totality joining without erasing the stored arm
  relation;
- typed callable-member and control-equation completeness requirements; and
- checked per-resource and aggregate work ceilings with transactional failure
  injection and small-stack lifecycle coverage.

Callback selection is authority over an already evaluated callable value. It
adds no source operation, effect, failure, allocation, resource observation, or
pending obligation. Each dynamic traversal entry chooses one value and reuses
it for that traversal invocation; a later dynamic entry may choose another.

## OptionMap authority

Each OptionMap occurrence has one finite-carrier control equation:

```text
OptionNone -> zero callback invocations
OptionSome -> exactly one invocation through the occurrence binding
```

The None projection is empty and proven total. The Some projection carries the
callback behavior. OptionMap adds no allocation, rollback, result publication,
or ownership authority. Callback totality maps exactly as follows:

| Callback | OptionMap |
| --- | --- |
| `ProvenTotal` | `ProvenTotal` |
| `StatusPartial` | `StatusPartial` |
| `GeneralRecursive` | `GeneralRecursive` |
| `Unknown` | `Unknown` |

A filled OptionMap with complete callback authority can be privately Complete.
Unfilled control authority retains the exact `Control` requirement. Recursive
callbacks retain `CallableMember` requirements, acyclic wrappers retain nested
requirements, and maximal unknown remains conservative. Stored requirements
must be strictly ordered and duplicate-free by complete semantic coordinate.

## Transaction and resource behavior

The owning transaction reserves equations first, then constructs and
independently reconstructs bindings, fills OptionMap equations, derives
projections, validates completeness, and validates all bidirectional
expression/equation/binding relations. No intermediate arena or table can be
returned on error.

The checked limits cover:

- reserved equations;
- callback bindings;
- candidate arms;
- binding reconstruction work;
- OptionMap equations;
- control references;
- OptionMap projection work;
- completeness requirements; and
- aggregate work.

Every individual ceiling accepts the exactly measured workload and rejects one
below it. Failure injection after each of the seven construction/validation
stages returns no object. Deep success and late-failure cleanup complete on a
512 KiB stack.

## Private boundary and explicit deferrals

`effect_control` is a private child module of `effect_preparation`. Its types,
fields, constructors, sealed callback provider, transaction, and inspection
surface are not public or crate-public. The only production change outside the
new module is registration of that private module. Existing fixture helpers are
visible only to sibling `#[cfg(test)]` code.

EA-3D-A publishes no `Ea3dReadyOperationalProgram`, partial ready typestate,
certificate, raw-parts constructor, or artifact accepted by a later phase.
`EffectAuditPreparationSession::resolve` is unchanged and control-bearing input
continues to return `RequiresControlResolution`.

Structured private deferrals remain for VectorMap and Iterate. This checkpoint
does not implement finite VectorMap recurrence, allocation/rollback/publication
projection, Iterate recurrence, a combined EA-3C/EA-3D resolver, final pending
obligations, EA-3D-B/C, EA-3E, EA-4, or downstream compiler integration.

## Focused coverage

The 59 private-module tests include all 56 mandatory EA-3D-A crucibles plus:

- explicit VectorMap deferral;
- explicit Iterate deferral; and
- rejection of a tampered stored binding during independent reconstruction.

The tests cover dense occurrence-sensitive IDs, shared nodes at distinct paths,
all reservation/fill failures, exact binding reconstruction and tamper cases,
OptionMap arm correlation, all four totality outcomes, completeness propagation,
every resource ceiling, every injected failure stage, 512 KiB stack lifecycle,
and source-architecture firewalls against typestate or downstream leakage.

## Validation

Environment:

```text
toolchain = stable-x86_64-pc-windows-msvc
CARGO_TARGET_DIR = C:\Users\gregg\Loom-target-release-repair-msvc
CARGO_BUILD_JOBS = 2
```

| Command | Result |
| --- | --- |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_preparation::effect_control::tests -j 2 -- --test-threads=1` | 59 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_preparation:: -j 2` | 102 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_resolution:: -j 2` | 65 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_structure:: -j 2` | 15 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_scc:: -j 2` | 38 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_audit:: -j 2` | 10 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::callable_materialization:: -j 2` | 56 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib -j 2` | 621 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib --all-features -j 2` | 1,017 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2` | passed: 621 library, 1 binary, 7 characterization, 24 LIR golden, 67 native-JIT, 2 negative-ABI, and 4 storage-legalization tests |
| `cargo +stable-x86_64-pc-windows-msvc test --test lir_golden -j 2 -- --test-threads=1` | 24 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --test native_jit -j 2 -- --test-threads=1` | 67 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc check --all-features -j 2` | passed; established warnings only |

Formatting, specification-manifest, Git whitespace, and final repository-state
checks are recorded on the conformance commit.

## Conformance disposition

`TARGET-PIPE-008` remains `PARTIAL_CURRENT_IMPLEMENTATION`. EA-3D-A supplies
private shared control and OptionMap authority only. No production ready
typestate exists, and VectorMap, Iterate, combined resolution, EA-3E, and EA-4
remain pending.
