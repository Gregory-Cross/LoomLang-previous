# LIR reachability and SSA dominance validation (P7B.1)

## Scope and entry state

P7B.1 starts from `178a3e91e81b59e65295b954ae9c581e45ac0cba`,
`Harden LIR instruction ownership and CFG validation`. The protected,
pre-existing `src/lib.rs` edit remains outside this checkpoint with SHA-256:

```text
466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C
```

P7A supplies checked entry, block, instruction, value, representation, and CFG
edge domains. P7B.1 consumes those guarantees to establish function-local SSA
reachability, instruction ordering, and dominance. It does not establish call
or return ownership conventions, ownership compatibility at CFG joins, or a
validated-LIR typestate.

## Definition inventory

Every `ValueDefinition` variant has one explicit definition site:

| Value definition | Definition site | Availability |
|---|---|---|
| `BlockParameter { block, index }` | Beginning of the exact block | Before instruction position zero |
| `InstructionResult { instruction, index }` | Owning block and listed instruction position | After the instruction executes |
| `OwnershipAlias { retain, source }` | Owning block and position of the exact `Retain` result | After `Retain` executes |

The validator does not infer sites from `ValueId` or `InstId` numeric order.
Instruction position comes only from the owning block's instruction list. The
P7A bidirectional checks continue to prove that block parameters and
instruction results agree with their declarations.

## Shared exhaustive operand authority

P7B.1 refactors P7A's exhaustive instruction operand match into one shared
visitor. Checked-ID validation and SSA-use validation consume the same visitor.
A second exhaustive terminator visitor covers:

```text
Return values
Jump arguments
Branch condition and both edge argument lists
Switch discriminant, every arm argument list, and default arguments
AbortInvalidSumTag observed tag
```

Use sites distinguish instruction operands, ordinary terminator operands, and
individual edge arguments. `ValueDefinition` metadata references are not
runtime uses. Neither visitor contains a wildcard arm, so a new instruction or
terminator variant requires an explicit validation disposition.

## Entry-rooted reachability

Every published block must be reachable from the exact entry block. Successor
edges are derived from checked terminators in encoded order. An iterative DFS
computes deterministic postorder, which is reversed for dominance indexing and
diagnostic traversal.

The validator rejects the first arena-ordered unvisited block with
`UnreachableBlock`. It does not remove, mutate, or silently exclude dead
blocks. Dead cycles are rejected. `Terminator::Unreachable` remains legal when
its containing block is entry-reachable.

## Exact edges and canonical predecessor blocks

The private CFG model keeps two distinct views:

```text
exact successor edge list
canonical predecessor-block set
```

Duplicate `Branch` or `Switch` edges remain distinct in the successor list and
continue to receive independent P7A argument checks. Only dominator
intersection canonicalizes repeated predecessor block identities. The
canonical order is derived deterministically from reverse-postorder source
traversal; local `BlockId` numeric ordering is not semantic authority.

Every reachable non-entry block must have a reachable predecessor. Self-edges
and backedges remain ordinary edges, but a dead self-edge cannot establish
entry reachability.

## Dominator algorithm

The validator assigns dense indices in deterministic reverse postorder and
stores dominator sets in reusable `u64` bit vectors. It initializes:

```text
Dom(entry) = {entry}
Dom(other) = all reachable blocks
```

Then it iterates to a fixed point:

```text
Dom(block) = {block} union intersection(Dom(predecessor))
```

The implementation is iterative, does not recurse with CFG depth, and makes no
natural-loop or reducibility assumption. RPO improves deterministic convergence
but is not treated as a complexity or correctness assumption. Small diamond,
duplicate-edge, and nested-loop fixtures cross-check the dense result against
an independent set-based fixed-point implementation.

## Instruction order and cross-block uses

For a use in the same block, an instruction result or ownership alias must be
defined at a strictly earlier listed instruction position. Self-reference and
use by an earlier instruction return `UseBeforeDefinition`. Terminator operands
occur after all listed instructions.

For a use in another block, the definition block must dominate the use block.
Failure returns `DefinitionDoesNotDominateUse` with the value, definition
block, use block, and exact use site.

Edge arguments are validated as uses in the predecessor terminator, not as
uses in the target block. Different incoming values may feed one block
parameter. The target parameter is a new definition at target-block entry. A
loop-carried value therefore crosses a backedge through a header parameter;
the body value cannot be referenced directly by the header.

## Crucibles

Focused tests cover:

```text
valid earlier same-block use
entry parameter use in a descendant
diamond join through a block parameter
loop-carried state through a header parameter
nested loops and backedges
reachable Switch arms/default and Unreachable terminator
Retain alias used after Retain
duplicate-edge preservation plus predecessor canonicalization

same-block use before definition
instruction self-reference
Retain alias used before Retain
sibling-branch and direct-join uses
loop-body value used directly in the header
sibling Jump/Switch edge arguments
non-dominating ordinary terminator operand
block parameter used outside its dominated region
duplicate block parameter
isolated dead block, dead cycle, and dead block with valid instructions
```

Malformed fixtures run through `catch_unwind`, require no panic, and match the
exact structured error. The public characterization suite independently proves
that same-block use before definition now fails through
`LirValidator::validate` while retaining the typed source chain.

## Producer integrity

No producer repair was required. The 24 LIR goldens, iterate/case/closure
fixtures, generated sum and dictionary drop glue, and the complete native-JIT
suite already satisfy the stricter rules. No LIR snapshot changed.

## Deferred authority

P7B.1 deliberately leaves these contracts unchanged:

```text
CallStatic and CallIndirect ownership/ABI conventions
Return ownership discharge
ownership compatibility at block-parameter joins
cleanup and linearity strengthening
validated-LIR construction authority
storage legalization and backend routing
```

`OwnershipValidator` remains a separate forward ownership-dataflow pass. P7B.2
owns call/return and ownership-join hardening. P7C may seal validated LIR only
after both P7B checkpoints are complete.

## Validation

| Command | Result |
|---|---|
| Focused `lir::validator::tests` | Passed: 36 tests |
| `cargo test --lib -j 2` | Passed: 247 tests |
| `cargo test --test characterization -j 2` | Passed: 6 tests |
| `cargo test --test lir_golden -j 2 -- --test-threads=1` | Passed: 24 tests |
| `cargo test --test native_jit -j 2 -- --test-threads=1` | Passed: 64 tests |
| `cargo test --test negative_abi -j 2` | Passed: 2 tests |
| `cargo test --test storage_legalization -j 2` | Passed: 3 tests |
| `cargo test --all-targets -j 2` | Passed: 247 library, 6 characterization, 24 golden, 64 native, 2 negative-ABI, and 3 storage-legalization tests |
| `cargo test --features categorical-egraph-pilot -j 2` | Passed: 298 library, 6 characterization, 24 golden, 65 native, 2 negative-ABI, 3 storage-legalization, and 4 doctests |
| `cargo test --features heap-vector-pilot -j 2` | Passed: 482 library, 6 characterization, 24 golden, 65 native, 2 negative-ABI, 3 storage-legalization, 4 ordinary doctests, and 5 vector compile-fail doctests |
| `cargo test --all-features -j 2` | Passed: 642 library, 6 characterization, 24 golden, 66 native, 2 negative-ABI, 3 storage-legalization, 4 ordinary doctests, and 5 vector compile-fail doctests |
| `cargo xtask spec-check manifest` | Passed |
| `cargo fmt --all -- --check` | Passed |
| `git diff --check` | Passed (only Git's expected LF-to-CRLF working-copy notices) |

## Later history: P7B.2A

P7B.2A builds on the reachability and dominance proof by requiring exact
function-entry, `FunctionRef`, static-call, indirect-call, and return shape.
Arity, `LirType`, and `RepresentationId` must agree slot-for-slot with the
authoritative ABI, and indirect calls require one exact resolved callable
protocol. See `docs/audits/lir-call-return-contracts-p7b2a.md`.

P7B.2B subsequently validates call and return ownership only after this
reachability, ordering, and dominance boundary has established every use site.
It resolves consumed and borrowed arguments by ultimate ownership root and
preserves exact borrowed-result regions. CFG ownership joins remain a separate
later proof. See `docs/audits/lir-call-return-ownership-p7b2b.md`.
