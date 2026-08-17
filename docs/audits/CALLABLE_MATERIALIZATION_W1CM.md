# W1-CM Callable Materialization Audit

## Checkpoint

- Starting authority commit: `f523c41` (`Refine Wave 1 phase authority boundaries`)
- Normative requirement: `TARGET-PIPE-007`
- Contract: `docs/compiler/CALLABLE_MATERIALIZATION_CONTRACT.md`
- Scope: authoritative, target-independent callable topology only

W1-SIG remains frozen. W1-CM consumes its sealed
`SemanticallyTypedMonoCatProgram` and atomically publishes
`CallableMaterializedMonoCatProgram`. No optimizer entry accepts the earlier
typestate.

## Published authority

The materialized artifact owns:

- the existing W1-SIG `CallableEntrySignatureId` protocol identities;
- protocol-level conservative interface requirements;
- Curry, Uncurry, Fix, CurrentClosure, and static-reference constructions;
- ordered logical capture paths with canonical lexical source ordinals and
  diagnostic-only `BoundId` values;
- direct, recursive-current, and indirect language-call sites;
- occurrence-specific implicit callback invocations for `OptionMap` and
  `VectorMap`, bound to exact W1-SIG callable protocols;
- explicit categorical Iterate loop sites;
- deterministic language-call SCCs;
- callable-value origins;
- independently reconstructed site and SCC indexes;
- complete canonical topology bytes and a collision-checked index digest.

W1-CM deliberately does not derive capture-dependent duplicability or
discardability. Those facts remain the authority of W1-UL. Ordinary static
definitions that never become first-class callable values need no callable
protocol; any construction that turns a definition into a value requires one.

## Canonical identity

The authoritative records remain snapshot-local and arena-indexed for efficient
queries. Their canonical encoding does not serialize `DefId`, `MonoCatId`,
`BoundId`, semantic-object arena indices, or protocol arena indices.

Canonical records instead use:

- versioned domain-separated bytes;
- semantic protocol structure and definition ownership;
- definition source identity, kind, and declared parameter count;
- definition-local structural child paths for callable and Iterate sites;
- lexical capture-source ordinal, transitive environment lineage, capture mode,
  and logical projection path;
- canonically sorted construction, call, traversal-invocation, value, SCC, and
  protocol records.

The cross-arena crucible changes definition and node IDs and requires identical
canonical bytes and fingerprints. A separate mutation crucible proves that
changing a lexical capture source changes canonical bytes. Digest equality is
never used as a substitute for complete canonical-byte equality.

## Recursion and iteration

`CatCurrentClosure` is accepted only in an active recursive helper targeted by
an elaborator-authorized recursive `CatCurry` or explicit `CatFix`. Its presence
cannot authorize itself. The source compiler's
current non-tail named-recursion lowering uses the former; standalone
`CurrentClosure` remains invalid. Evaluating it becomes
`RecursiveCurrent(helper)`, and its construction has no logical capture,
physical retain, or runtime callback edge. Direct and mutual definition calls
form deterministic SCCs.

For open environment-bearing calls, W1-CM first uses an exact construction or
W1-SIG node protocol. Only when neither exists does it reconstruct the callable
protocol from semantic arguments and the ordered logical-capture chain. Static
initializer references resolve to their exact Curry/Fix helper. Capture types
propagate to nested helpers by a checked monotone refinement that fails closed
if it does not converge; hidden physical
environments are never fabricated as source-visible semantic objects.

`CatIterate.step` is a categorical loop morphism, not a fabricated first-class
callable. W1-CM records it in `CallableIteration` with its owner, structural
site, step, and logical capture-component count. Physical loop ownership remains
deferred.

## Runtime and physical firewall

Callable topology contains no `StructureId`, `RepresentationId`, `LirType`,
pointer, offset, ABI, register, stack, heap, ownership, or descriptor callback
authority. Descriptor drop callbacks, runtime primitives, and fatal boundaries
remain runtime-control edges outside the Loom language call graph.

The current MonoCat source vocabulary contains no dynamic-dictionary lifecycle
operation. Residual static evidence is rejected. Any future source-reachable
dynamic lifecycle variant must be handled exhaustively and fail closed until its
full cross-tier contract exists.

## Optimizer preservation

Both disabled and enabled optimizer transitions independently reconstruct
callable topology. The transition requires exact canonical bytes and digest to
match the W1-CM authority, then replaces arena-local indexes with the
reconstructed post-rewrite view. A topology-changing candidate fails with a
structured optimization error. Representation classification therefore never
rediscovers call targets or capture topology.

## Focused rejection coverage

The W1-CM tests reject:

- dangling helper and direct-call definitions;
- incomplete and duplicate logical captures;
- invalid CurrentClosure contexts;
- missing or mismatched construction protocols;
- dangling or non-callable exact static declaration targets;
- noncanonical or incompatible closed candidates;
- residual static evidence;
- inconsistent reconstructed indexes;
- missing published topology;
- topology changes across the optimizer boundary.

The consolidation crucibles additionally cover exact static declaration
identity, duplicate generated helper names, nested-helper capture scope,
Iterate-step mutual recursion, open-indirect SCC completeness, direct closure
call rejection, lexical capture mutation, and repeated structural execution of
a shared DAG call node.

## Validation

All commands used `stable-x86_64-pc-windows-msvc`,
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc`, and at most two
build jobs.

| Gate | Result |
| --- | --- |
| Focused W1-CM library crucible | 18 passed |
| Default library suite | 353 passed |
| All-features library suite | 749 passed |
| LIR golden suite | 24 passed |
| Native-JIT suite | 69 passed |
| `cargo fmt --all -- --check` | passed |
| `cargo xtask spec-check manifest` | passed |
| `git diff --check` | passed |

The matrix retains pre-existing compiler warnings; W1-CM introduced no accepted
test failure or snapshot update.
