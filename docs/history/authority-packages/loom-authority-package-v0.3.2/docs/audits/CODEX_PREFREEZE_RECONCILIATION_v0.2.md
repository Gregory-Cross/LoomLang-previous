# Codex Pre-Freeze Reconciliation Disposition

**Target:** Loom Language and Compiler Target Specification v0.3.2  
**Roadmap:** Loom Language and Compiler Development Roadmap v0.2.2  
**Source review:** Codex review of v0.3.1/v0.2.1  
**Disposition:** Accepted with bounded corrections; wave sequence unchanged

## Executive disposition

The review correctly identified four blockers and several high-priority ambiguities. All are internal contract issues rather than reasons to redesign or resequence Waves 0–5.

The revised authority pair:

- makes requirement text content-addressed and invalidates stale conformance rows;
- moves the baseline runtime ABI into Wave 0;
- removes `StatusResult<S>` as ambiguous language notation;
- makes callable capability protocol-level;
- represents differing-root borrow joins explicitly;
- defines the exact fold call-entry ownership transaction;
- seals unreachability/fatal witnesses;
- strengthens pre-audit normalization with an operational-skeleton proof;
- treats Wave-2 JIT host results as byte-observable boundaries;
- requires total universe substitution;
- splits `List` and branching-tree recursive profiles;
- moves recursive greatest-fixed-point execution to Wave 3.

## Blocking findings

### 1. Authority package installation

**Accepted.**

The generated files alone do not install authority into the Windows Git worktree. The accompanying authority-package ZIP and install manifest provide canonical paths, file hashes, verification tooling, archival disposition, and a required clean-worktree gate. Codex must still perform the actual repository write after the W0-A census.

### 2. Requirement content digests

**Accepted.**

`TARGET-AUTH-005` defines conformance identity as:

```text
(specification_version, requirement_id, normative_text_digest)
```

The package includes:

- `LOOM_TARGET_REQUIREMENT_DIGESTS_v0.3.2.tsv`;
- `LOOM_REQUIREMENT_CHANGE_MANIFEST_v0.3_to_v0.3.1.tsv`;
- `LOOM_REQUIREMENT_CHANGE_MANIFEST_v0.3.1_to_v0.3.2.tsv`.

Any `MODIFIED` requirement is `REVALIDATION_REQUIRED`.

### 3. Baseline runtime ABI timing

**Accepted.**

`TARGET-RT-010` and `W0-RT0` freeze, before target signing:

- native entry/result convention;
- `LoomStatus`;
- allocation/RC/drop entry points;
- fatal-terminal entry;
- host result ownership;
- exact threading/reentrancy profile.

Wave 5 extends this ABI rather than defining it for the first time.

### 4. `StatusResult<S>` ambiguity

**Accepted.**

The canonical fold now has semantic result `S` with an explicit `StatusPartial` failure signature. Its physical ABI is result-area plus `LoomStatus`. A source-level `Result<S,FoldError>` wrapper is a separate optional Loom operation.

## High-priority refinements

### Callable usage capability

**Accepted.**

Capability belongs to `CallableProtocolId` through `CallableUsageContract`. Closed candidate sets use a conservative meet; open protocols declare conservative bounds and reject incompatible candidates.

### Borrow-root joins

**Accepted.**

Nested borrows preserve one ultimate root expression and projection path. Differing-root joins use predecessor-sensitive `Phi`, explicit promotion, retained branch structure, or rejection. One incoming root is never selected arbitrarily.

### Fold call-entry and failure discharge

**Accepted.**

Ownership remains with the driver until an atomic call-entry commit. After entry, the folder owns the accumulator. Folder failure discharge must be infallible; otherwise the canonical status-partial fold is not admissible and a different recovery-state result is required.

### `Unreachable` wording and authority

**Accepted.**

The target now speaks of structurally CFG-reachable but semantically infeasible terminals. Witnesses are sealed products of authorized checkers, not caller-constructible metadata. `TARGET-RT-004` now promises cleanup only on recoverable failure edges.

### Pre-audit operational scope

**Accepted.**

The tiny pre-audit normalizer must preserve an independently computed `OperationalSkeletonFingerprint`, not merely subterm order. The fingerprint includes execution events, branch topology, binding/capture scopes, failure points, cleanup/publication boundaries, usage obligations, relevant lifetimes/resources, and divergence boundaries.

### Host-result nonsemantic bytes

**Accepted.**

Wave 2 now requires typed field-wise host extraction or canonical zero-first result-area marshalling. Raw-buffer equality and wide reads of uninitialized envelopes are prohibited.

### Universe substitution

**Accepted.**

Every declared universe binder receives exactly one closed substitution in canonical order. Runtime erasure does not imply semantic collapse to `Level_0`.

### Smaller corrections

**Accepted.**

- W0-B names v0.3.2 explicitly.
- Support-policy changes alter `SemanticSpecializationKey` when they select a different model/operation.
- Recursive Profile A contains `List`; branching trees belong to Profile B.
- Same-key recursion, polymorphic recursion, and concurrent/re-entrant reservations are distinct.
- Region facts bind immutable values and are invalidated by relevant effects.
- Wave 1 freezes recursive capability interfaces; Wave 3 implements the GFP solver.

## Requirement changes from v0.3.1

Modified requirements (14):

- `TARGET-MOD-005`
- `TARGET-GEN-003`
- `TARGET-GEN-004`
- `TARGET-FN-002`
- `TARGET-EFFECT-005`
- `TARGET-EFFECT-008`
- `TARGET-STDLIB-002`
- `TARGET-STDLIB-003`
- `TARGET-LEAN-005`
- `TARGET-REP-003`
- `TARGET-LIR-007`
- `TARGET-RT-004`
- `TARGET-OPT-001`
- `TARGET-OPT-008`

Added requirements (2):

- `TARGET-AUTH-005`
- `TARGET-RT-010`

Unchanged requirements retain their previous text digest and may carry evidence subject to the ordinary commit/toolchain/profile checks. Modified requirements require explicit evidence revalidation.

## Freeze condition

The target/roadmap pair is suitable as a **freeze candidate**, not yet installed authority. Freeze occurs only after:

1. W0-A confirms the integration worktree;
2. the canonical package is installed at exact paths;
3. the verifier reproduces all 165 requirement IDs and digests;
4. prior drafts receive archival disposition;
5. the conformance matrix marks changed requirements for revalidation;
6. the runtime threading profile is selected in W0-RT0.
