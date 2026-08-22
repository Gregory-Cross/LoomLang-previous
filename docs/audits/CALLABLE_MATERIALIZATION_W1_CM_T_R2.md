# W1-CM-T-R2 Candidate-Flow Lifecycle Final Freeze

Status: implemented, validated, and frozen.

## Authority

- Starting commit: `36fa4bae56e0ad9bc0c1afb44a1e5b27cb0a42f8`
  (`Harden traversal candidate authority`).
- R2 implementation commit: `6e20246cb9f58c736fab4b2fd744a2100ce2e5a1`
  (`Bound candidate-flow lifecycle`).
- Canonical topology encoding remains `LOOM\0CALLABLE_TOPOLOGY\0V4`.
- The starting implementation commit was pushed normally to
  `loom-private/codex/w1-cm-t-r2` before modification.

The prior R1 semantic results are retained: lexical and current-environment
capture namespaces are disjoint, `CatIterate.capture_components` counts
flattened logical components, evolving callable state remains Open without
recurrence authority, and candidate edges precede SCC construction.

## Lifecycle strategy

R2 uses the contract's bounded alternative rather than replacing the private
flow representations with arenas. Production `CandidateFlowTree` and
`SemanticFlowTree` values have a deterministic maximum lifecycle depth of 256.
The boundary is checked before candidate semantic-shape descent, candidate
clone/equality storage and merge boundaries, semantic-flow construction,
left-associated construction, comparison, and structural-product growth.

This makes the remaining derived recursive `Clone`, `PartialEq`, and ordinary
recursive `Drop` safe by construction: no production-owned flow value can have
unbounded depth. Join, callable-leaf opening, flattened Iterate splitting,
semantic construction, and semantic comparison remain iterative. A 512 KiB
thread-stack crucible reaches the exact candidate lifecycle limit, clones,
compares, joins, opens, merges/replaces an occurrence slot, and drops every
value normally. It uses neither `ManuallyDrop` nor `mem::forget`. One-over
candidate construction returns `CandidateFlowDepthExceeded`; partial values on
that error path also drop under the ceiling.

The signature-sparse `infer_flow` execution walk retains its recursive semantic
algorithm but is independently bounded to 64 native call levels and 1,048,576
work steps. The 64-level ceiling was selected by executable bounded-stack
evidence: the adversarial test exposed that the earlier 256-level proposal
could exhaust a 512 KiB thread stack. The final crucible returns
`SemanticFlowInferenceDepthExceeded` without process failure.

## Capture-flow resource policy and errors

Capture semantic-flow convergence now has a checked 1,048,576-step budget.
Construction visits, helper-slot merge attempts, and successful refinements or
first publications each consume work. Overflow or one step over returns
`CaptureFlowWorkBudgetExceeded`; `build_topology` remains transactional and
publishes no partial successor.

`merge_semantic_flows` now returns a structured `Result` and propagates
`SemanticShapeDepthExceeded` and `SemanticShapeWorkBudgetExceeded` unchanged.
It uses `InconsistentCaptureSemanticFlow` only for genuine incompatible flows,
not for resource exhaustion. The focused depth crucible proves this exact
diagnostic distinction.

## Production namespace evidence

The direct namespace helper test remains. R2 adds a complete `build_topology`
fixture with two generated closure levels and elaboration-issued source records:

```text
LocalLexicalBinder(0)       -> Bool
CurrentEnvironmentSlot(0)   -> I64
```

The published construction retains both tagged authorities. Reconstructing the
production capture inputs from that topology yields distinct Bool and I64 flows;
neither equal numeric ordinal can substitute for the other.

Exact occurrence-local callable-value binding across a separate generated
helper is still unavailable. Such unresolved cross-helper callable captures
remain conservative/Open. R2 does not fabricate this authority.

## Canonical compatibility

R2 changes no V4 header, tag, field grammar, canonical ordering rule,
fingerprint rule, candidate-transfer semantics, or SCC construction semantics.
For every program accepted under the new resource ceilings, V4 bytes, candidate
sets, topology completeness, call edges, and SCC membership are unchanged from
R1. Inputs exceeding the new lifecycle, inference, or capture-work limits now
fail before publication with structured analysis diagnostics and therefore have
no accepted topology bytes to compare.

## Focused crucibles

The callable-materialization suite contains 56 tests. R2 adds or separates
executable coverage for:

- normal candidate and semantic lifecycle at bounded depth on a 512 KiB stack;
- one-over lifecycle rejection and normal error-path destruction;
- a separate semantic-shape depth diagnostic;
- capture-flow work at its configured limit and one step over;
- exact semantic-shape error propagation through capture merging;
- checked signature-sparse inference depth; and
- the production `build_topology` equal-ordinal namespace fixture.

## Validation record

All commands used `stable-x86_64-pc-windows-msvc`,
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-release-repair-msvc`, and
`CARGO_BUILD_JOBS=2`.

| Command | Result |
| --- | --- |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::callable_materialization:: -j 2` | 56 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_resolution:: -j 2` | 58 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_scc:: -j 2` | 23 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib -j 2` | 497 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib --all-features -j 2` | 893 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2` | 497 library, 1 binary, 7 characterization, 24 golden, 67 native-JIT, 2 negative-ABI, and 4 storage-legalization tests passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --test lir_golden -j 2 -- --test-threads=1` | 24 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --test native_jit -j 2 -- --test-threads=1` | 67 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc check --all-features -j 2` | passed with the existing warning baseline |
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | passed |
| `cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest` | passed |
| `git diff --check` | passed |
| `git show --check --oneline HEAD` | passed after the conformance commit |

## Stopping boundary

W1-CM-T-R2 is the final W1-CM-T freeze. This checkpoint did not begin:

- traversal-kind-aware EA-3B SCC encoding V2 or regenerated authority;
- EffectAudit preparation/coordinator or topology-bound operational bounds;
- EA-3D, EA-3E, or EA-4;
- usage/linearity, representation, ownership, LIR, runtime, or backend work.

Final verification after the audit was committed produced no output from
`git status --porcelain=v1`: the `codex/w1-cm-t-r2` worktree is clean. The R2
commits remain ordinary descendants of the required `36fa4bae` starting
authority, with no reset, rebase, or forced push.
