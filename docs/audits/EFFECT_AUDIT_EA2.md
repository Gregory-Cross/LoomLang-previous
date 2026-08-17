# EffectAudit EA-2 Structural Composition Audit

## Checkpoint

- Starting authority: `0b2175a` (`Correct VectorMap audit and traversal call authority`)
- Contract: `docs/compiler/EFFECT_AUDIT_CONTRACT.md`
- Detailed boundary: `docs/compiler/EFFECT_AUDIT_EA2_STRUCTURAL_COMPOSITION.md`
- Scope: occurrence-sensitive structural composition only

## Implemented authority

EA-2 consumes EA-1 local facts and frozen W1-CM topology to build one
`StructuralOperationalProgram`. Each definition root expands into exact
owner-relative execution occurrences. The result preserves sequential order,
exclusive branch regions, traversal outcome correlation, explicit Iterate
structure, and symbolic call/callback references.

The implementation deliberately contains no call resolution, candidate join,
SCC solution, recursive totality inference, final canonical summary, or
`EffectAuditedMonoCatProgram` constructor.

## Fail-closed checks

EA-2 rejects missing or mismatched structural occurrence authority, callable
authority, traversal authority, iteration authority, unexpected composition
shapes, missing nodes, residual static evidence through EA-1, and occurrence
budget exhaustion. The semantic evaluator explicitly matches node variants and
does not use generic child visitation to determine execution order.

## Validation

All commands used `stable-x86_64-pc-windows-msvc`,
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc`, and at most two
build jobs.

| Gate | Result |
| --- | --- |
| Focused EA-2 suite | 15 passed |
| Frozen EA-1 regression suite | 10 passed |
| Frozen W1-CM regression suite | 25 passed |
| Default library suite | 385 passed |
| All-targets suite | passed |
| All-features library suite | 781 passed |
| LIR golden suite | 24 passed |
| Native-JIT suite | 67 passed |
| `cargo check` | passed |
| `cargo fmt --all -- --check` | passed |
| `cargo xtask spec-check manifest` | passed |
| `git diff --check` | passed |

The matrix retains pre-existing warnings. It required no snapshot update or
production-semantic repair.
