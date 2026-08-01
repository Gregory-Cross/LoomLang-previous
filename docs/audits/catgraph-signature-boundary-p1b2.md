# CatGraph Signature Boundary P1B.2

## Scope and entry state

P1B.2 starts from `3e21fda97cbd3f7383d31381b87c3a2c0ad92a9b`
(`Make categorical elaboration fail closed`). The only pre-existing worktree
edit was `src/lib.rs`, whose protected SHA-256 was:

```text
466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C
```

This checkpoint removes fabricated concrete signatures from the
pre-monomorphic categorical graph. It does not change elaboration semantics,
semantic-signature inference rules, representation classification, pipeline
typestates, LIR validation, or a backend.

## Previous mechanism

`CatGraph` previously stored a
`SecondaryMap<CatId, MorphismSignature>`. Categorical elaboration populated
every entry through `dummy_sig()` with `StructureId(0) -> StructureId(0)`.
Monomorphization then unwrapped those entries for Curry, Uncurry, and Fix
helpers and copied the sentinel pair into `MonoCatDefinition.signature`.

Those values were not derived semantic facts. They were arena-construction
placeholders that downstream code could mistake for concrete authority.

## Structural CatGraph contract

`CatGraph` is now pre-monomorphic, structural, point-free, and
target-independent. Its authoritative state contains:

- categorical nodes;
- source provenance;
- roots;
- root names;
- root user-parameter counts.

It has no concrete-signature side table, `get_signature` accessor, or
signature argument on `add_node`. The obsolete `MorphismSignature` type was
removed rather than retained as dead or optional placeholder state.

The graph does not claim to contain a complete parameterized value-space
signature schema. That remains deferred until Loom has an explicit semantic
value-space-expression model.

## Monomorphization boundary

Monomorphization consumes `CatGraph` topology and provenance without reading,
guessing, or unwrapping concrete source/target identities. Root definitions
and generated Curry, Uncurry, and Fix helper definitions start with
`signature: None`. Their topology, helper identity, capture lists, and user
parameter counts are unchanged.

No concrete node signature is installed during monomorphization.

## Concrete signature authority

The production sequence remains:

```text
CatGraph
    -> Monomorphizer
    -> UnclassifiedMonoCatModule
    -> semantic_signature::derive
    -> concrete MonoCat definition and node signatures
    -> evidence erasure / optimization
    -> signing
    -> representation classification
```

`semantic_signature::derive` is the sole current production authority that
populates `MonoCatDefinition.signature`, `MonoCatModule.node_signatures`, and
callable semantic signatures. The public linker invokes it immediately after
monomorphization and before signing or representation classification.

Concrete `ConcreteMorphismSignature` records in MonoCat, evidence, LIR, ABI,
and representation fixtures remain legitimate and were not removed.

## Fail-closed boundary

An unclassified module initially contains absent definition and node
signatures. Semantic derivation must establish exact structures from semantic
constraints. An unconstrained identity remains rejected with `cannot derive
an exact semantic type`; no scalar or zero `StructureId` is invented.

Signing and representation classification retain their existing checks for
missing concrete signatures. The historically characterized public raw-signing
bypass is intentionally deferred to P2 typestate sealing and is not broadened
by this checkpoint.

## Crucible coverage

Focused tests prove:

- identity and primitive structural nodes require no pre-monomorphic
  signature;
- elaboration preserves root names, parameter counts, and provenance;
- Curry, Uncurry, Fix, Eval, Let, and Iterate topology remains covered by the
  P1B.1 and characterization suites;
- monomorphization creates definitions and nodes with absent concrete
  signatures;
- semantic derivation later fills exact definition and executable-node
  signatures for a constrained program;
- an unconstrained identity remains a structured derivation failure;
- public numeric and callable programs continue through the concrete
  signature boundary.

Production-source inventory after the repair contains no `dummy_sig`,
`MorphismSignature::default`, CatGraph `signatures` table, CatGraph
`get_signature`, or CatGraph `StructureId(0)` signature sentinel.

## Deferred work

P1B.2 does not introduce a typed CatGraph, a generic semantic type system, or
a parameterized `CatMorphismSchema`. Exact categorical domains and codomains
remain the long-term normative requirement. P2 will separately seal pipeline
typestates so raw unclassified modules cannot bypass the intended authority
chain.

## Validation

Validation uses the stable MSVC toolchain with `CARGO_BUILD_JOBS=2` and the
isolated `C:\Users\gregg\Loom-target-compiler-msvc` target directory. The
complete matrix passed:

| Command | Result |
| --- | --- |
| Focused structural metadata test | 1 passed |
| Focused monomorphization/signature tests | 4 passed |
| `cargo test --lib -j 2` | 202 passed |
| `cargo test --test characterization -j 2` | 5 passed |
| `cargo test --test lir_golden -j 2 -- --test-threads=1` | 24 passed |
| `cargo test --test native_jit -j 2 -- --test-threads=1` | 64 passed |
| `cargo test --all-targets -j 2` | Library, binary, and all integration targets passed |
| `cargo test --features categorical-egraph-pilot -j 2` | 251 library tests plus integration and documentation tests passed |
| `cargo test --features heap-vector-pilot -j 2` | 435 library tests plus integration and documentation tests passed |
| `cargo test --all-features -j 2` | 595 library tests plus integration and documentation tests passed |
| `cargo xtask spec-check manifest` | Passed |
| `cargo fmt --all -- --check` | Passed |
| `git diff --check` | Passed |

The pre-existing warning set remains; P1B.2 introduces no known warning or
test failure. The protected `src/lib.rs` edit remains byte-for-byte unchanged
and outside the checkpoint.
