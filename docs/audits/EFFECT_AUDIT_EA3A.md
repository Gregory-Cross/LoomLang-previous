# EffectAudit EA-3A Callable Resolution Audit

## Checkpoint

- Starting authority: `e71e98d` (`Compose EffectAudit structural occurrences`)
- Contract: `docs/compiler/EFFECT_AUDIT_CONTRACT.md`
- Detailed boundary: `docs/compiler/EFFECT_AUDIT_EA3A_CALL_RESOLUTION.md`
- Scope: scoped nonrecursive direct/indirect/open call resolution

## Implemented authority

EA-3A adds a structurally shared resolved-expression arena, one computed
summary per definition, occurrence-derived invocation regions, candidate-arm
dispatch scopes, and a distinct registry of EffectAudit protocol operational
bounds. Calls resolve transactionally from frozen EA-2 and W1-CM authority.

The derived summary projection preserves effect, recoverable-failure, resource,
and termination facts independently while the resolved arena remains the
shared control/correlation authority.

## Upstream verification

W1-CM already includes ordinary closed candidates and any published closed
traversal candidates in SCC adjacency. A new regression proves an ordinary
closed indirect edge plus a direct backedge forms one closed recursive SCC.

The source audit also confirmed that the current traversal producer always
publishes `closed_candidates: None`; exact traversal callback value-flow is not
yet available. EA-3A records this as an EA-3D prerequisite rather than
fabricating a callback target or a passing closed-traversal test.

## Fail-closed boundary

EA-3A rejects recursive SCCs, traversal, and Iterate with explicit deferred
diagnostics. It also rejects missing/mismatched call authority, unresolved
targets, empty or noncanonical candidate sets, candidate protocol mismatch,
candidate operational-bound violations, unknown/duplicate bounds, SCC
inconsistency, and resolution-budget exhaustion.

## Validation

All commands used `stable-x86_64-pc-windows-msvc`,
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc`, and at most two
build jobs.

| Gate | Result |
| --- | --- |
| Focused EA-3A suite | 12 passed |
| Frozen W1-CM regression suite | 26 passed |
| Frozen EA-2 regression suite | 15 passed |
| Frozen EA-1 regression suite | 10 passed |
| Default library suite | 398 passed |
| All-targets suite | passed |
| All-features library suite | 794 passed |
| LIR golden suite | 24 passed |
| Native-JIT suite | 67 passed |
| `cargo check` | passed |
| `cargo fmt --all -- --check` | passed |
| `cargo xtask spec-check manifest` | passed |
| `git diff --check` | passed |

The matrix retains pre-existing warnings. It required no snapshot update or
production change outside the new EA-3A authority and test-only accessors.
