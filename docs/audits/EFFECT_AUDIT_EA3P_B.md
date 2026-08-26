# EffectAudit EA-3P-B Conformance Audit

Status: implementation complete; stopped before EA-3P-C and every EA-3C invocation

Starting authority: `4248b525f8860ad6e4c78c9147b1959e8733ccb3`

Starting tag: `loom-v0.3.2-ea3p-a`

Implementation commits:

- `e36ca13` — complete occurrence-sensitive control inventory and bounded EA-2 lifecycle
- `8a6ca75` — exact snapshot continuity and sealed control-route crucibles

Normative contract: `docs/compiler/EFFECT_AUDIT_EA3_PREPARATION_AND_ROUTING.md`

## Result

EA-3P-B now consumes one owning `EffectAuditPreparationSession` and
transactionally constructs all authority required to choose—but not execute—an
EA-3 route. The production transition builds fresh EA-2 through the exact
paired EA-1 authority, builds fresh EA-3B V2 from the same materialized
program, validates complete topology bytes plus the fingerprint, scans every
reachable structural occurrence, independently reconstructs the traversal and
`Iterate` relations, and moves the exact sealed bounds snapshot into one
private route result.

The private result is:

```text
Ea3pPreparedControlRoute
    ControlFree(Ea3pControlFreePrepared)
    RequiresControl(Ea3dPreparedOperationalProgram)
```

Neither route type is `Clone`, `Copy`, serializable, decomposable through raw
parts, or exposed as a public compiler artifact. No caller-supplied EA-2,
EA-3B, topology, or detached bounds snapshot enters the production transition.

## Exact authority pairing

`StructuralEffectAudit::build_with_authority` accepts the session-selected
`SealedEa1LocalOperationalSemanticsAuthority`. Before construction it
collision-checks the paired primitive registry and exhaustive local-node
profile against the executable rules. Every occurrence then derives local
facts through that same authority. The private `Ea3pStructuralAuthority`
retains the resulting EA-2 program, paired EA-1 authority, complete source
topology bytes, and source topology fingerprint inseparably.

EA-3B V2 is rebuilt from the exact session-owned
`CallableMaterializedMonoCatProgram`. Validation compares complete V4 source
bytes before the compact fingerprint and independently reconstructs the SCC
records and indexes. Equal fingerprint with unequal bytes and equal bytes with
an unequal fingerprint are both rejected.

## EA-2 lifecycle policy

The existing recursive EA-2 value representation remains in this checkpoint,
but construction is now iterative and governed before recursive values are
published by checked limits for:

- 65,536 occurrences;
- recursive lifecycle depth 64;
- 262,144 aggregate path ordinals; and
- 262,144 construction-work steps.

The depth ceiling is calibrated and tested on a 512 KiB stack through
construction, complete scanning, validation, sealing, clone, equality, normal
destruction, and injected failure after full EA-2 construction. Depth 65 fails
with `OperationalDepthBudgetExceeded` before a deeper recursive value exists.
Aggregate path storage is independently bounded and fails transactionally.
The obsolete recursive builder was removed.

## Complete control inventory

`PreparedTraversalOccurrence` retains:

- exact EA-2 owner/path/node coordinates;
- the exact W1 traversal-site ordinal;
- OptionMap or VectorMap kind;
- stored callback-component path;
- local plus complete canonical callable protocol authority;
- source SCC/member authority; and
- a closed dense global arm relation or one typed open-dependency coordinate.

`PreparedIterationOccurrence` retains:

- exact EA-2 Iterate occurrence coordinates;
- the exact W1 `CallableIterationId`;
- exact step occurrence coordinates;
- the relative step-path suffix derived from EA-2 nesting; and
- W1's flattened logical capture-component count.

Inventory entries contain coordinates into the single owned EA-2 authority;
they do not clone `OperationalOccurrenceExpr` or `OperationalStructureExpr`
subtrees.

Traversal authority is bijective by complete structural occurrence key. One
shared traversal node reached through two paths produces two W1 records and
two inventory entries. Iterate uses the distinct site-to-occurrence-set rule:
one W1 site may authorize multiple EA-2 paths, and every path produces one
inventory entry owned by exactly that site.

## Three-way relation validation

For a closed traversal, validation starts from the exact W1 candidate order,
then reconstructs one unified EA-3B relation filtered by traversal kind,
occurrence path, callback path, source SCC/member, candidate identity, target
SCC/member, and global arm ordinal. Internal and external arms are disjoint;
their union is exactly the dense W1 set. Closed protocol compatibility comes
from W1 local/canonical authority plus the candidate definition's uniquely
authorized protocol; no duplicate EA-3B protocol field was introduced.

For an open traversal, concrete internal/external arms must be empty and one
typed EA-3B open dependency must match kind, occurrence, callback path, and
complete canonical protocol identity. Parallel direct or ordinary-indirect
edges are not consumed as traversal arms.

For Iterate, the scanner reconstructs the exact W1 site from owner and node,
checks the step node and owner, and derives the relative step path only by
stripping the exact Iterate path prefix from the EA-2 step path. It derives no
recurrence, summary, termination property, or fabricated SCC dependency.

Before sealing, a second complete EA-2 scan compares traversal and Iterate key
sets in both directions. An empty vector is therefore not accepted as proof of
control freedom.

## Route contents and zero-EA-3C proof

Both routes retain the exact owned program, EA-1-bound EA-2 authority, fresh
EA-3B V2 authority, and the same session-selected bounds snapshot. The
control-free route retains the validated empty inventory. The control-bearing
route retains the complete validated nonempty inventory.

Neither route contains a resolved arena, summary, equation set, may-failure
index, readiness marker, or pending obligation. A source architecture guard
proves the EA-3P-B production implementation contains no
`effect_resolution` entry, `Ea3ResolutionOutcome`, deferred-error routing, or
call to the legacy recursive resolver. Every controlled control-bearing
fixture therefore performs exactly zero EA-3C invocations.

Controlled fixture observations:

| Fixture | Traversal entries | Iterate entries | Concrete arms | Open dependencies |
| --- | ---: | ---: | ---: | ---: |
| closed OptionMap | 1 | 0 | 1 | 0 |
| closed VectorMap | 1 | 0 | 1 | 0 |
| open OptionMap | 1 | 0 | 0 | 1 |
| open VectorMap | 1 | 0 | 0 | 1 |
| shared closed OptionMap node | 2 | 0 | 2 | 0 |
| one shared Iterate site | 0 | 2 | 0 | 0 |
| separate traversal and Iterate owners | 1 | 1 | 1 | 0 |

## Transaction and resource policy

Checked limits cover complete EA-2 construction, control-entry count,
retained path ordinals, traversal comparison work, Iterate comparison work,
candidate-arm work, EA-3B witness bytes, and aggregate preparation work.
Focused tests accept exact limits and reject one less. Failure injection after
bounds finalization, EA-2, EA-3B, topology comparison, complete scanning, both
relation validators, and both private route seals returns only a structured
error and publishes no partial result.

## Validation

Environment:

```text
toolchain = stable-x86_64-pc-windows-msvc
CARGO_TARGET_DIR = C:\Users\gregg\Loom-target-release-repair-msvc
CARGO_BUILD_JOBS = 2
```

| Command | Result |
| --- | --- |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_preparation:: -j 2` | 39 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_structure:: -j 2` | 15 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_scc:: -j 2` | 38 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_resolution:: -j 2` | 58 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_audit:: -j 2` | 10 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::callable_materialization:: -j 2` | 56 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib -j 2` | 551 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib --all-features -j 2` | 947 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2` | 551 library, 1 binary, 7 characterization, 24 LIR golden, 67 native-JIT, 2 negative-ABI, and 4 storage-legalization tests passed |
| `cargo +stable-x86_64-pc-windows-msvc test --test lir_golden -j 2 -- --test-threads=1` | 24 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --test native_jit -j 2 -- --test-threads=1` | 67 passed |
| `cargo +stable-x86_64-pc-windows-msvc check --all-features -j 2` | passed |
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | passed |
| `cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest` | passed |
| `git diff --check` | passed |

The repository's pre-existing warnings remain; EA-3P-B adds no production
warning.

## Explicit deferrals

EA-3P-C is pending. No production Route-A EA-3C invocation, public
`Ea3ResolutionOutcome`, resolved operational arena, equation set,
may-failure index, readiness marker, or pending-obligation set was added.
EA-3D control resolution, EA-3E completeness, EA-4 sealed
`EffectAuditedMonoCatProgram`, UsageLinearityAudit, target signing,
optimization, representation, ownership, LIR, runtime, and backend work remain
out of scope.
