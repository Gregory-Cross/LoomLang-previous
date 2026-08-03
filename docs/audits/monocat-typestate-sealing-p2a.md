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

P2A.1 completes this boundary with an exhaustive per-`MonoCatNode` signature
disposition, exact definition-root agreement, cycle-safe helper/callee
traversal, callable-table cross-checks, and focused structured-error crucibles.
See `docs/audits/semantic-fixture-and-target-authority-p2a1.md`.

## Target locking and optimization reports

The optimization boundary consumes the semantically typed artifact and one
`SelectedTarget`. When optimization is disabled it still returns a target-bound
`EGraphOptimizedMonoCatProgram` with disposition `DisabledPassThrough`.

`TargetSignedMonoCatProgram::validate` accepts no target argument. It inherits
the exact target from the optimized artifact. Representation classification
inherits it again. Optimization reports survive both signing and
classification and remain available on the lowerable artifact; a disabled
phase therefore cannot become an invisible shortcut.

P2A.1 additionally removes the remaining hidden host substitution from
target-bound primitive evaluation and requires the standalone region
interpreter helper to receive an explicit `SelectedTarget`. Synthetic equal-
layout targets with distinct identities now prove that optimization context,
candidate fingerprints, disabled pass-through, and signing all preserve exact
target authority.

P2A.2 seals construction authority for these states. Generic artifact
constructors, mutation, and extraction are removed; pass-specific non-cloneable
capabilities now authorize evidence, semantic, optimization, signing, and
classification transitions. Internal optimizer candidates use a distinct
certified capability instead of impersonating final optimized and signed
programs. See
`docs/audits/monocat-proof-construction-authority-p2a2.md`.

P2B.1 completes the classified-state boundary: `LowerableMonoCatModule` now has
only immutable public inspection, and `SSALowerer::lower` consumes it into a
private transaction before hidden-environment feedback can refine closure and
ownership plans. The classified plan records provisional classifier truth;
`LirModule` records lowering-finalized physical truth. See
`docs/audits/classified-monocat-immutability-p2b1.md`.

P2B.2 completes current implemented-phase driver consolidation from
`MonomorphizedMonoCatProgram` through `LirModule`. `CompilationSession` owns the
exact target and optimizer policy, `CompilerPipeline` is the sole production
MonoCat-to-LIR orchestrator, and `LoweredCompilation` retains the exact
optimization reports. Downstream LIR validation and backend routing remain
deferred. See `docs/audits/canonical-monocat-lir-driver-p2b2.md`.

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

### P2A-R golden reconciliation

P2A changed `tests/lir_golden.rs` from its controlled concrete late-phase
fixture boundary to the public source pipeline. That change conflated two
different contracts. Ten fixtures are intentionally underconstrained at the
current source-language boundary and therefore failed closed during semantic
signature derivation. The other twelve reached lowering but acquired different
`StructureId` ordinals because the controlled fixture's deterministic concrete
structure allocation order had been removed.

P2A-R restores the layered golden boundary without restoring a raw phase
bypass. Each fixture supplies its controlled concrete definition constraints,
then crosses the sealed evidence-free, semantic-typing, target-bound optimizer,
target-signing, representation-classification, and SSA-lowering transitions.
The snapshots and production lowering are unchanged. Separate table-driven
source tests assert that representative identity, constant, projection, and
unused-parameter programs remain fail-closed until parameterized source
specialization exists.

The CRLF/LF comparator defect was already repaired by P0.5. It was not the
cause of the P2A failures.

The final command outcomes are recorded after P2A-R execution:

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | Passed |
| `cargo test --lib` | Passed: 204 tests |
| `cargo test --test characterization` | Passed: 5 tests |
| `cargo test --test lir_golden -- --test-threads=1` | Passed: 24 tests |
| `cargo test --test native_jit -- --test-threads=1` | Passed: 64 tests |
| `cargo test --all-targets` | Passed: library 204, characterization 5, golden 24, native JIT 64, negative ABI 2, smoke 3 |
| `cargo test --features categorical-egraph-pilot` | Passed: library 253, characterization 5, golden 24, native JIT 65, negative ABI 2, smoke 3, doctests 4 |
| `cargo test --features heap-vector-pilot` | Passed: library 437, characterization 5, golden 24, native JIT 65, negative ABI 2, smoke 3, vector map 5, doctests 4 |
| `cargo test --all-features` | Passed: library 597, characterization 5, golden 24, native JIT 66, negative ABI 2, smoke 3, vector map 5, doctests 4 |
| `cargo xtask spec-check manifest` | Passed |
| `git diff --check` | Passed |

The original P2A report incorrectly classified its 22 failures as accepted
pre-existing snapshot drift. P0.5 had already established a green 24-test
golden baseline. P2A-R identifies and repairs the test-layer regression while
preserving the honest fail-closed public source boundary.

The full matrix also exposed two negative-ABI fixtures that P2A had moved onto
the wrong phase contract. An incompatible concrete signature now asserts
rejection at semantic derivation instead of expecting later lowering success.
The deliberately recursive physical structure now enters the classifier
through its public transactional structure-classification boundary and asserts
`RecursiveStructure`; it is not first passed through semantic derivation, whose
contract is unrelated to that physical-cycle fixture. These are test-only
corrections and do not change production compiler behavior.

During the matrix, the new fixture boundary exposed one old optimizer unit test
that deliberately supplied a missing `StructureGraph` to provoke a downstream
candidate failure. The test now asserts structured rejection before the
optimizer and verifies that the original module remains unchanged. The matrix
also exposed a benchmark example still using removed raw phase wrappers; the
example now crosses the same evidence, semantic typing, target optimization,
signing, and classification boundaries and checks under all features.
