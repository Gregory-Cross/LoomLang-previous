# W1-CM-T-R1 Authority and Stack-Safety Hardening

Status: implemented and validated.

## Checkpoint authority

- Starting commit: `66cab3e47e5fa00d8a1e73c1561811d4d0d1d6b1`
  (`Record W1-CM-T conformance`).
- Implementation commit: `36fa4bae56e0ad9bc0c1afb44a1e5b27cb0a42f8`
  (`Harden traversal candidate authority`).
- Input typestate: `SemanticallyTypedMonoCatProgram`.
- Output typestate: `CallableMaterializedMonoCatProgram`.
- Canonical topology encoding remains `LOOM\0CALLABLE_TOPOLOGY\0V4`.

## Confirmed defects and corrections

The original W1-CM-T implementation concatenated owner-environment captures and
owner lexical inputs before resolving both capture-source variants by an
untagged ordinal. Equal numeric ordinals could therefore alias two distinct
semantic namespaces. R1 resolves `LocalLexicalBinder` only through the owner's
lexical input namespace and `CurrentEnvironmentSlot` only through the owner
closure's capture namespace. Missing exact source authority remains `Unknown`
and therefore conservatively Open where permitted; it is never replaced by the
other namespace.

Candidate-tree joining and callable-leaf opening, semantic product-tree
construction and comparison, structural occurrence traversal, identity-path
traversal, and SCC construction now use explicit iterative work stacks.
Recursive protocol/object semantic comparison and canonical identity encoding
are permitted only behind a checked semantic-shape depth ceiling. Aggregate
candidate-edge and SCC-edge accounting now uses checked folds.

The identity prepass rejects more than 16,384 definitions before derivation and
uses a checked deterministic budget of 1,048,576 identity work steps. Generated
origin chains either complete within that budget or fail with a structured
diagnostic; generated-origin cycles continue to fail closed.

## Exact namespace semantics

The two source variants retain disjoint interpretation:

```text
LocalLexicalBinder(n)
    -> owner-definition lexical input n

CurrentEnvironmentSlot(n)
    -> owner-closure environment capture n
```

The production helper crucible gives lexical ordinal zero and environment slot
zero different semantic objects and proves that both resolve independently.
An unavailable environment slot remains explicit `Unknown`, so neither protocol
nor callback candidate authority can silently come from the same-numbered
lexical slot.

Exact occurrence-local callable-value binding across a separate generated
helper boundary is still not published by the frozen capture authority.
Callable captures requiring that missing relation remain conservative/Open.
R1 does not claim cross-helper exact candidate recovery.

## CatIterate semantics

`CatIterate.capture_components` counts flattened logical product leaves in
left-to-right, association-preserving order. It does not count immediate
top-level product fields, padding, or lowered machine components. This agrees
with semantic-signature flattening and the SSA lowerer's logical input bundle.

Candidate analysis now splits the nested-associated input using that exact
flattened prefix. Capture-derived callback leaves retain their exact authority.
Every callable leaf in the evolving-state suffix becomes Open because W1-CM-T
has no sealed recurrence invariant. A nested fixture with two callback captures,
one callable state component, and a scalar state proves that product association
cannot move the state callback into the capture prefix.

Shape-sensitive operations now reject the wrong semantic constructor:
`Fst`/`Snd`, capture projection, traversal input, and Iterate splitting require
products; injection and Case require sums; binary Case requires exactly two
immediate alternatives; traversal input requires exactly two product fields.

## Stack safety and analysis limits

R1 adds versioned analysis limits of:

- 16,384 definitions before identity derivation;
- 1,048,576 identity work steps;
- semantic shape depth 256 for the few guarded recursive protocol/object paths;
- 1,048,576 semantic-shape work steps.

Limit exhaustion and arithmetic overflow return structured compiler-analysis
errors. A 4,096-level candidate product completes through iterative join and
opening without native recursion. A semantic product beyond the documented
recursive depth ceiling returns `SemanticShapeDepthExceeded`, never a process
stack overflow. A 256-helper generated-origin chain succeeds, while an origin
cycle fails closed.

## Canonical and graph authority impact

The V4 header, tags, record framing, and canonical grammar did not change.
Unaffected programs retain their canonical bytes under the existing arena-noise
and reconstruction crucibles.

Canonical V4 content can intentionally change for programs affected by either
correction. A nested-associated Iterate previously could misclassify an
evolving-state callback as a capture-derived Closed callback; R1 reconstructs it
as Open. That removes the false traversal edge, can split the resulting SCC, and
changes completeness to `ContainsOpenIndirect`. Likewise, a capture source that
previously aliased the other numeric namespace now derives from its tagged
authority or remains Unknown/Open. These are semantic authority corrections,
not an encoding-version change.

## Focused crucibles

The callable-materialization suite now has 51 tests. The six R1 additions cover:

- equal lexical/environment ordinals with distinct production flows;
- a 4,096-level iterative candidate tree and structured semantic-depth failure;
- nested-associated Iterate capture-prefix versus evolving-state flow;
- malformed product/sum shape rejection;
- identity work at the limit and one step over;
- a long generated-origin chain and generated-origin cycle rejection.

The pre-existing reconstruction, arena perturbation, canonical ordering,
fingerprint-collision, resource-bound, OptionMap, VectorMap, recursive-SCC, and
Open/Closed crucibles remain green.

## Validation record

All commands used `stable-x86_64-pc-windows-msvc`,
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-release-repair-msvc`, and
`CARGO_BUILD_JOBS=2`.

| Command | Result |
| --- | --- |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::callable_materialization:: -j 2` | 51 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_resolution:: -j 2` | 58 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_scc:: -j 2` | 23 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib -j 2` | 492 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib --all-features -j 2` | 888 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2` | 492 library, 1 binary, 7 characterization, 24 golden, 67 native-JIT, 2 negative-ABI, and 4 storage-legalization tests passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --test lir_golden -j 2 -- --test-threads=1` | 24 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --test native_jit -j 2 -- --test-threads=1` | 67 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc check --all-features -j 2` | passed with the existing warning baseline |
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | passed |
| `cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest` | passed |
| `git diff --check` | passed |
| `git show --check --oneline HEAD` | passed after the conformance commit |

## Explicitly not started

- traversal-kind-aware EA-3B SCC encoding V2 or regenerated authority;
- EffectAudit preparation or topology-bound operational bounds;
- EA-3D, EA-3E, or EA-4;
- cross-helper occurrence-local capture-value binding authority.

W1-CM-T-R1 stops at corrected CallableMaterialization topology V4 authority.
