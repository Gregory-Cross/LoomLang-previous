# Categorical Elaboration P1B.1

## Scope and entry state

P1B.1 starts from `ae3e9c2d07a9cc9a8b9fd390b486c9cae4e71f46`
(`Make imported graph remapping exhaustive and atomic`). The only pre-existing
worktree edit was `src/lib.rs`, whose protected SHA-256 remained:

```text
466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C
```

This checkpoint repairs only `BoundGraph` to `CatGraph` elaboration. It does
not change categorical signature storage, dummy signatures, semantic signature
inference, monomorphization, physical capture schemas, effect summaries,
typestates, LIR validation, or a backend.

## BoundNode disposition table

| BoundNode variant | P1B.1 disposition |
| --- | --- |
| `Variable` | Active recursion becomes `CurrentClosure`; an active lexical binder becomes its exact projection; a named top-level lambda remains the existing static constant reference; every other target is `UnresolvedBinder` |
| `Binder` | Rejected as `UnexpectedBoundNode`; a binder is not an executable expression |
| `HIR` | Translated to the corresponding categorical injection or primitive |
| `Structure` | Translated to primitive composition, dynamic evaluation, or tail-recursive state construction according to its head and argument shape |
| `Lambda` | Translated to nested `Curry`; named recursion and tail recursion retain `CurrentClosure`/`Iterate` behavior |
| `Let` | Translated to a curried body evaluated with the value under the explicit extended binder environment |
| `If` | Translated to strict `CatNode::If` |
| `Apply` | Translated to primitive composition, dynamic `Eval`, or tail-recursive state construction |
| `Literal` | Translated to `Constant` |
| `Constructor` | Translated to a constant or an explicitly applied constructor primitive |
| `Metadata` | Rejected as phase-inappropriate `UnexpectedBoundNode`; no honest CatGraph annotation carrier exists in P1B.1 |
| `Drop` | Rejected as phase-inappropriate `UnexpectedBoundNode`; categorical elaboration cannot silently erase ownership operations |
| `RcInc` | Rejected as phase-inappropriate `UnexpectedBoundNode`; categorical elaboration cannot silently erase ownership operations |

Both `BoundNodeKind::of` and `abstract_node_with_tail` match every current
variant explicitly. There is no wildcard translation or conversion of an
unsupported variant to `Identity`.

## Structured error authority

The public boundary now returns `Result<CatGraph, ElaborationError>`. Typed
categories distinguish:

- missing source nodes and provenance;
- unresolved binders;
- invalid let binders and lambda parameters;
- phase-inappropriate bound-node kinds;
- invalid recursive references;
- empty or malformed lexical projection paths;
- missing locally generated categorical nodes;
- unrepresentable parameter counts.

Errors retain the relevant `BoundId` values and source provenance where it is
available. The linker adds `anyhow` context through the standard error chain
instead of formatting away the typed source error. No partial `CatGraph` is
returned.

## Variable resolution

Variable resolution has one ordered authority:

```text
exact active recursive lambda
    -> CurrentClosure

current BinderEnvironment entry
    -> exact Fst/Snd projection path

existing named top-level Lambda root
    -> existing static Constant reference

otherwise
    -> UnresolvedBinder
```

A direct `Binder` expression is rejected. Missing targets, dangling local
binders, nested named lambdas outside the root-definition contract, and other
malformed targets never become `Identity` or invented constants.

## Let environment transformation

For `let x = value in body`, `value` is elaborated under the original
environment. The body environment is constructed independently:

1. clone the outer environment;
2. prefix every outer projection path with `Fst`;
3. insert the exact let-binder `BoundId` at `Snd`;
4. elaborate `body` under that environment;
5. curry the body with only the pre-let outer binders, in lexical order;
6. evaluate that callable with `value`.

This makes the let binder unavailable in its own value, retains outer
projections, preserves nested lets, and makes same-name shadowing depend on
`BoundId` identity rather than text.

## Panic-free lookup policy

Source nodes are checked before provenance so a missing root reports
`MissingBoundNode`. Every source-node and provenance lookup used by elaboration
is checked. Projection traversal rejects empty or inconsistent paths. Generated
Cat nodes are inspected through checked lookup. Right-associated argument and
constructor products are built through iterators rather than unchecked index
access. Malformed graph tests wrap elaboration in `catch_unwind` and observe a
typed `Err`, not a panic.

## Crucible coverage

Focused tests prove:

- the complete current variant inventory and explicit rejection policies;
- panic-free missing-node and missing-provenance errors;
- unresolved and missing binder rejection;
- direct binder rejection;
- preservation of a legitimate named top-level static reference;
- `let x = 41 in x` projects to `Snd` and evaluates to `41` through the public
  compiler/interpreter path;
- let values cannot see their binder;
- outer and inner binders retain distinct projection paths under same-name
  shadowing;
- nested lets inside a tail-recursive body preserve `Iterate` construction;
- malformed let patterns and phase-inappropriate metadata/ownership nodes are
  structured rejections.

## Validation

Validation used the stable MSVC toolchain, `CARGO_BUILD_JOBS=2`, and the
isolated `C:\Users\gregg\Loom-target-compiler-msvc` target directory.

| Command | Result |
| --- | --- |
| Focused categorical elaboration and public let crucibles | 9 passed |
| `cargo test --lib -j 2` | 198 passed |
| `cargo test --test characterization -j 2` | 5 passed |
| `cargo test --test lir_golden -j 2 -- --test-threads=1` | 24 passed |
| `cargo test --all-targets -j 2` | Passed |
| `cargo test --features categorical-egraph-pilot -j 2` | 247 library tests plus integration and documentation tests passed |
| `cargo test --features heap-vector-pilot -j 2` | 431 library tests plus integration and documentation tests passed |
| `cargo test --all-features -j 2` | 591 library tests plus integration and documentation tests passed |

The pre-existing warning set remains. P1B.1 adds no known warning or test
failure.

## P1B.2 follow-up

P1B.2 removes the placeholder `MorphismSignature` table and `dummy_sig()`.
`CatGraph` is now explicitly pre-monomorphic, structural, point-free, and
target-independent. Concrete definition and node signatures are established
only on `MonoCatModule` by `semantic_signature::derive` after
monomorphization. P1B.1's elaboration semantics and physical closure-capture
behavior remain unchanged.
