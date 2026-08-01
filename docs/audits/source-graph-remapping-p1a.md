# Source-Graph Remapping P1A

## Scope and starting point

P1A starts at `fb4eff0` (`Preserve dictionary schema authority through native
lowering`). The worktree contained only the pre-existing unstaged `src/lib.rs`
comment correction, with SHA-256:

```text
466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C
```

This checkpoint repairs only imported `SurfaceGraph` topology. It does not add
binding, symbol resolution, namespaces, selective imports, cache semantics,
diamond-import policy, categorical elaboration changes, or typestate sealing.

## Original behavior

`Linker::merge_pcg` previously allocated source nodes directly into the target
and then ran a partial linker-local variant match. Every missing lookup used the
original `SurfaceId` as a fallback. A malformed imported edge could therefore
survive silently when its numeric source-arena ID happened to identify an
unrelated target node. The target was also mutated before the complete imported
topology had been validated.

## Exhaustive node authority

`SurfaceNode::try_remap_children` is now the sole surface-syntax edge traversal
used by import merging. Its match lists every current variant explicitly. It
remaps individual, optional, and collection-valued children, including pattern,
declaration, metadata, constructor, drop, and retain-cascade edges. Leaf
variants are explicit. There is no wildcard arm or fallback to the original ID.

This keeps the operation independent of the linker, filesystem, module
resolution, and global state. A future `SurfaceNode` variant makes the match
non-exhaustive until its edge policy is supplied.

## Read-only plan and infallible publication

The merge is split into two APIs:

```text
plan_merge(&SurfaceGraph, &SurfaceGraph)
    -> Result<ValidatedMergePlan, SurfaceMergeError>

apply_merge(&mut SurfaceGraph, ValidatedMergePlan)
```

Planning has only immutable access to the target. It visits source nodes in
source-arena order, records deliberately omitted `Import` IDs, clones every
copyable node and its verbatim `SourceAnchor`, validates every child through the
exhaustive remapper, and validates every root. A copied non-import node that
references an omitted import fails exactly like any other missing mapping.
Import roots are explicitly omitted; non-import roots must map to copied nodes.

`ValidatedMergePlan` contains source IDs, cloned nodes, provenance, copied
roots, and omitted import IDs. It contains no target-arena IDs. Publication
allocates placeholders in deterministic source order, constructs the complete
source-to-target mapping, remaps cloned nodes through total lookups, replaces
the placeholders, and appends mapped roots. It has no recoverable error return.
Allocation failure remains a process-level resource failure, not a partially
reported semantic merge error.

## Structured failures

The planning boundary reports:

```text
MissingImportedNodeMapping {
    containing_node,
    referenced_node,
    source_provenance,
}

MissingImportedRootMapping { root }

MissingImportedProvenance { node }
```

Recursive compilation adds importing and imported module paths as `anyhow`
context without discarding the structured source error.

## Proven invariants

Focused tests establish:

- every child-bearing `SurfaceNode` variant is traversed;
- optional children and ordered child collections retain their semantics;
- colliding numeric IDs from independent arenas never authorize identity;
- source allocation order deterministically selects target allocation order;
- existing target nodes and roots remain unchanged;
- copied roots identify newly allocated target nodes;
- every copied node preserves its source provenance verbatim;
- import declarations and import roots are deliberately omitted;
- a copied node referencing an omitted import fails closed;
- missing children, roots, and provenance return structured errors;
- every planning failure leaves target nodes, roots, and provenance unchanged;
- simple, nested-relative, outside-CWD, and cycle-detection import behavior is
  preserved.

## Validation

The checkpoint was validated with the stable MSVC toolchain, two Cargo build
jobs, and the isolated `C:\Users\gregg\Loom-target-compiler-msvc` target
directory:

| Command | Result |
| --- | --- |
| `cargo test --lib` | 189 passed |
| `cargo test --test characterization` | 5 passed |
| `cargo test --all-targets` | Passed, including 189 library, 64 native-JIT, 5 characterization, 2 negative-ABI, and 3 storage-legalization tests |
| `cargo test --features categorical-egraph-pilot` | 238 library tests passed; integration and documentation tests passed |
| `cargo test --features heap-vector-pilot` | 422 library tests passed; integration and documentation tests passed |
| `cargo test --all-features` | 582 library tests passed; integration and documentation tests passed |

The existing compiler warning set remains present. P1A introduces no known
test failure and does not alter warning-producing code outside its scope.

## Deferred work

P1A deliberately leaves the current module-cache empty-graph behavior,
namespaces, export/visibility policy, module identity, duplicate-definition
rules, selective imports, and diamond imports unchanged. Those are later P1C
module/cache/namespace concerns. P1B addresses fail-closed categorical
elaboration next.
