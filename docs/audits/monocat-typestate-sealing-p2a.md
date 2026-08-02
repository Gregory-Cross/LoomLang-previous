# MonoCat implemented-phase typestate sealing (P2A)

## Scope and entry state

P2A begins at `501ef67f9d428047bbe9f4078f2dbcfcd6ca9a56`
(`Remove fabricated CatGraph signatures`). The pre-existing unstaged edit to
`src/lib.rs` is outside this checkpoint and retains SHA-256
`466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C`.

This checkpoint seals only compiler phases that have an implemented validator
or transformation. It does not invent typestates for callable
materialization, effect/usage auditing, closure planning, or future driver
consolidation.

## Sealed transition sequence

```text
CatGraph + StructureGraph
    -> MonomorphizedMonoCatProgram
    -> EvidenceErasedMonoCatProgram
    -> SemanticallyTypedMonoCatProgram
    -> EGraphOptimizedMonoCatProgram + SelectedTarget
    -> TargetSignedMonoCatProgram
    -> LowerableMonoCatModule
```

| Boundary | Consumes | Establishes |
|---|---|---|
| Monomorphization | structural `CatGraph` and concrete structure authority | one atomic `MonoCatArtifact` containing `MonoCatModule` and `StructureGraph` |
| Evidence-free validation | `MonomorphizedMonoCatProgram` | no reachable or allocated `CatEvidenceOperation` survives |
| Semantic signature derivation | `EvidenceErasedMonoCatProgram` | concrete definition and required node signatures plus semantic callable identities |
| Categorical optimization | `SemanticallyTypedMonoCatProgram` and one `SelectedTarget` | optimized or explicit disabled/pass-through artifact locked to that target, with an optimization report |
| Target signing | `EGraphOptimizedMonoCatProgram` | definition signatures reference existing structures and preliminary closure planning succeeds; target is inherited, not supplied again |
| Representation classification | `TargetSignedMonoCatProgram` | target-specific representations, ABI tables, ownership plans, and closure plans |

All phase wrapper fields are private. Public access is immutable. Destructive
access to the shared artifact is compiler-private and available only to the
consuming implementation boundaries.

## Atomic module and structure authority

`MonoCatArtifact` owns `MonoCatModule` and `StructureGraph` together from the
monomorphization boundary onward. There is no public method that extracts only
one half, mutates either half, reconstructs a later typestate, or signs a raw
module. `MonomorphizedMonoCatProgram::from_parts` is the sole public raw
packaging boundary and establishes no later proof; every later transition must
still execute.

## Evidence-free meaning

`EvidenceErasedMonoCatProgram::validate` proves that static evidence has
already been erased. It does not rewrite evidence. `EvidenceErasure::run`
performs rewriting and returns the same sealed evidence-free typestate.
Surviving `CatEvidenceOperation` values fail closed.

Semantic signature derivation occurs only after that boundary, so static proof
operations cannot be mistaken for executable values by the type solver.

## Existing-signature fixtures

Production source compilation always calls `semantic_signature::derive`.
`semantic_signature::validate_existing` exists only for hand-authored tests
whose intended subject is a later physical or lowering contract. It consumes
an evidence-free artifact and validates rather than fabricates:

- every definition signature and referenced `StructureId`;
- every definition root and reachable child/helper reference;
- all callable definition mappings, semantic objects, and effect identities;
- the concrete and semantic signature entries that current downstream
  consumers require on definition-reachable executable topology.

The validator does not require signatures for unrelated orphan arena entries
and does not manufacture semantic signatures for internal environment-bearing
nodes that the current derivation contract intentionally omits. Missing or
inconsistent fixture data returns a structured
`ExistingSemanticSignatureError`.

## Target locking and optimization reports

The optimization boundary consumes the semantically typed artifact and one
`SelectedTarget`. When optimization is disabled it still returns a target-bound
`EGraphOptimizedMonoCatProgram` with disposition `DisabledPassThrough`.

`TargetSignedMonoCatProgram::validate` accepts no target argument. It inherits
the exact target from the optimized artifact. Representation classification
inherits it again. Optimization reports survive both signing and
classification and remain available on the lowerable artifact; a disabled
phase therefore cannot become an invisible shortcut.

## Public driver sequence

`Linker::link_for_target` now executes the complete implemented order directly:

```text
link_unclassified / monomorphize
evidence-free validation
semantic signature derivation
target-bound optimization (or reported pass-through)
target signing
representation classification
SSA lowering
```

The compatibility `layout_translator::translate` follows the same sequence.
Tests that begin from Loom source use the public linker. Hand-authored
late-phase fixtures cross the evidence and signature validators explicitly.

## Explicitly deferred work

P2A does not claim or add typestates for callable materialization,
post-materialization effect/usage/linearity audit, classified artifact
immutability, final driver consolidation, LIR ownership validation, or backend
emission. Those remain P2B or later milestones.

## Focused invariants

- static evidence survivors are rejected;
- a raw module cannot reach signing without crossing every implemented phase;
- disabled optimization is an explicit target-bound transition;
- signing inherits its target and exposes no target-substitution argument;
- optimization reports survive representation classification;
- incomplete existing-signature fixtures fail closed;
- the module and structure graph cannot be publicly separated between phases.

## Validation

The final command outcomes are recorded after execution:

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | Passed |
| `cargo test --lib` | Passed: 204 tests |
| `cargo test --all-targets` | Library and characterization targets passed; the documented 22 stale `lir_golden` fixtures failed |
| `cargo test --features categorical-egraph-pilot` | Feature library passed: 253 tests; characterization passed: 5 tests; the same 22 `lir_golden` fixtures failed |
| `cargo test --features heap-vector-pilot` | Feature library passed: 437 tests; the same 22 `lir_golden` fixtures failed |
| `cargo test --all-features` | Feature library passed: 597 tests; characterization passed: 5 tests; the same 22 `lir_golden` fixtures failed |
| `cargo xtask spec-check manifest` | Passed |
| `git diff --check` | Passed |

The full commands were executed rather than replaced by check-only builds. The
22 golden failures are the pre-existing snapshot drift recorded by the P0
characterization audit. Some fixtures now fail earlier because the honest
semantic-signature authority rejects unconstrained polymorphic programs; the
remaining fixtures differ in generated structure ordinals. P2A does not update
golden authority or fabricate signatures to force those unrelated snapshots
green.

During the matrix, the new fixture boundary exposed one old optimizer unit test
that deliberately supplied a missing `StructureGraph` to provoke a downstream
candidate failure. The test now asserts structured rejection before the
optimizer and verifies that the original module remains unchanged. The matrix
also exposed a benchmark example still using removed raw phase wrappers; the
example now crosses the same evidence, semantic typing, target optimization,
signing, and classification boundaries and checks under all features.
