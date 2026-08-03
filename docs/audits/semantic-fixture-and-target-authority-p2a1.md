# Semantic fixture and optimizer target authority (P2A.1)

## Scope

P2A.1 begins at `21d025797fd96b175748b4838a4d80f2687b65d4`
(`Restore the layered LIR golden baseline`). It strengthens only the validating
boundary for hand-authored semantically typed fixtures and the propagation of
an explicitly selected optimizer target. It does not add proof constructors,
consolidate the driver, alter e-graph rewrites, or change lowering semantics.

The pre-existing unstaged `src/lib.rs` edit remains outside the checkpoint and
retains SHA-256
`466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C`.

## Reachable topology

`semantic_signature::validate_existing` starts from every definition root and
traverses every `MonoCatNode` graph-child edge. It also validates and traverses
helper definitions named by `CatCurry`, `CatUncurry`, `CatFix`, and
`CatTailRec`, plus callees named by `CatApplyStatic`. Separate visited sets make
recursive node and definition graphs cycle-safe. Unreachable arena entries do
not define signature completeness at this boundary.

For reachable topology the validator proves that nodes, children, definitions,
helpers, concrete structures, semantic objects, effects, and required node
signatures exist. Every definition root has a concrete node signature exactly
equal to its `MonoCatDefinition.signature`. Static evidence nodes are forbidden.

## Exhaustive node-signature policy

The policy match is exhaustive over `MonoCatNode`; adding a future variant
requires a compiler-visible policy decision.

| Node variants | Disposition | Current downstream reason |
|---|---|---|
| `CatInl`, `CatInr`, `CatCase` | `ConcreteOrSemantic` | Materialized sum lowering accepts an exact semantic sum identity or an exact concrete sum structure and fails if neither exists. Specialized iterate fixtures declare both for stronger coverage. |
| `CatEvidenceOperation` | `ForbiddenInSemanticallyTypedFixture` | Static evidence must have been erased before semantic typing. |
| `CatIdentity`, `CatCompose`, `CatFanout`, `CatFst`, `CatSnd`, `CatUnit`, `CatSelect`, `CatIf`, `CatPrimitive`, `CatConstant`, `CatCurry`, `CatUncurry`, `CatEval`, `CatApplyStatic`, `CatFix`, `CatCurrentClosure`, `CatTailRec`, `CatIterate`, `CatCaptureAccess`, `Drop`, `RcInc`, `Metadata` | `NoNodeSignatureRequired` | Their current consumers use definition signatures, callable authority, value dataflow, or optional side-table facts. A primitive used as a definition root remains covered by exact root-signature equality. |
| no current variant | `ConcreteOnly` / `SemanticOnly` / `ConcreteAndSemantic` | Reserved explicit dispositions; no current node universally requires exactly one table or both tables. |

Concrete/semantic compatibility is checked where the current semantic model
permits an authoritative comparison. Optional side-table entries on
fixtures are not reinterpreted as a stronger universal type relation; some
later-phase tests deliberately use semantic layout identities independently of
their identity root's physical morphism signature.

## Callable authority

The callable table validates as one system:

- `by_definition` and `outputs_by_definition` cannot name missing definitions;
- all referenced entries, objects, effects, product/sum children, and callable
  objects must exist;
- referenced entries must be declared or resolved, never reserved;
- a definition output mapping must equal its callable codomain;
- definition concrete input/output structures are compared with semantic
  domain/codomain where the current model supports comparison;
- helper-producing nodes require a callable mapping for their helper;
- present Curry/Fix output or Uncurry input callable identities must name the
  helper's exact callable protocol;
- no missing callable fact is inferred from closure geometry.

Each contradiction returns a structured `ExistingSemanticSignatureError`.

## Exact target propagation

`optimize_categorical_module_for_target` now creates primitive evaluation and
all planning semantic context from its inherited `PhysicalPlanningContext`.
The target-bound optimizer no longer substitutes `bootstrap_host` for primitive
evaluation. `interpret_mono_cat_region` also requires an explicit
`SelectedTarget`; it is no longer a target-looking helper with hidden host
selection.

The host-default `optimize_categorical_module` remains a convenience boundary:
it selects the host once and delegates to the exact-target operation. Disabled
optimization still returns a `DisabledPassThrough` artifact bound to the exact
supplied target. Signing accepts no replacement target and inherits that
identity.

A focused test uses two synthetic targets with identical layouts but distinct
target triples. Their optimizer contexts and selected candidate fingerprints
remain distinct, both optimized artifacts report the exact supplied target,
and the signed artifact inherits it. No native JIT is invoked for either
synthetic target.

## Crucibles

Focused tests reject missing definition-root concrete authority, sum nodes
with neither concrete nor semantic authority, root
signature disagreement, missing helper definitions and callable mappings,
callable output/codomain disagreement, reserved entries, unknown callable
objects, missing effects and semantic children, and surviving evidence. The
positive scalar fixture crosses the validating boundary without deriving any
fact. Existing callable, sum, dictionary, recursive/helper, optimizer, and
controlled golden fixtures continue to exercise their established paths.

## Deferred boundary

P2A.2 will restrict generic `from_artifact`/`into_artifact` proof minting and
broad mutable artifact extraction. P2A.1 deliberately does not begin that API
sealing or P2B driver consolidation.

**Later history:** P2A.2 subsequently removed those generic constructors and
extractors and restricted publication of validated states to pass-specific
completion capabilities. This does not change P2A.1's historical validation
result or broaden its node-signature sufficiency claim.

## Validation

The final MSVC matrix used
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc` and
`CARGO_BUILD_JOBS=2`.

| Command | Result |
|---|---|
| `cargo test --lib -j 2` | Passed: 211 tests |
| `cargo test --test characterization -j 2` | Passed: 5 tests |
| `cargo test --test lir_golden -j 2 -- --test-threads=1` | Passed: 24 tests |
| `cargo test --test native_jit -j 2 -- --test-threads=1` | Passed: 64 tests |
| `cargo test --test negative_abi -j 2` | Passed: 2 tests |
| `cargo test --all-targets -j 2` | Passed |
| `cargo test --features categorical-egraph-pilot -j 2` | Passed: library 261, golden 24, native JIT 65, all integration tests and doctests |
| `cargo test --features heap-vector-pilot -j 2` | Passed: library 445, all integration tests and doctests |
| `cargo test --all-features -j 2` | Passed: library 605, golden 24, native JIT 66, all integration tests and doctests |
| `cargo xtask spec-check manifest` | Passed |
| `cargo fmt --all -- --check` | Passed |
| `git diff --check` | Passed |

The matrix migrated only test fixture declarations and explicit test target
arguments exposed by the stronger boundary. No snapshots, rewrite rules,
representation algorithms, lowering semantics, or runtime behavior changed.
