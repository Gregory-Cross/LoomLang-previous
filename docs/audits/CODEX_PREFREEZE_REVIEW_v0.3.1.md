## Verdict

v0.3.1/v0.2.1 are materially stronger and accurately incorporate the Bertram reviews. The new ownership, optimization-scope, specialization, universe, and fatal-terminal rules are sound.

I would not freeze them yet. Four blocking contract issues and several smaller ambiguities remain. They can be fixed without changing Waves 0–5.

### Blocking findings

1. **The authority package is not installed as described.**

The disposition says normative files belong in `docs/spec/` and `docs/roadmaps/`, and claims the requirement-profile map was generated ([disposition (line 48)]\(C:/Users/gregg/Loom-release-repair/docs/CODEX\_REVIEW\_DISPOSITION\_v0.1.md:48)). In the reviewed tree:

- the target is still under misspelled `docs/specfications/`;
- the roadmap is at the `docs/` root;
- `LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.1.tsv` does not exist;
- older unversioned v0.1/v0.2 copies remain alongside the new drafts;
- all these files are currently untracked.

This directly contradicts the roadmap’s own canonical-path gate ([roadmap (line 409)]\(C:/Users/gregg/Loom-release-repair/docs/LOOM\_LANGUAGE\_COMPILER\_DEVELOPMENT\_ROADMAP\_v0.2.1.md:409)).

Before freeze: install the canonical files, generate the profile map, and move or clearly mark older drafts as archival.

2. **Stable requirement IDs need versioned content digests.**

Keeping all 163 IDs stable is good for traceability, but it does not preserve prior conformance evidence automatically. Fifteen requirements changed normatively:

```
TARGET-AVS-006
TARGET-EFFECT-005
TARGET-EFFECT-008
TARGET-GEN-003
TARGET-LEAN-001
TARGET-LEAN-005
TARGET-LIR-003
TARGET-LIR-007
TARGET-OPT-001
TARGET-OPT-008
TARGET-REP-003
TARGET-REP-007
TARGET-REP-010
TARGET-RT-008
TARGET-STDLIB-003
```

A conformance row keyed only by `TARGET-OPT-001`, for example, could incorrectly remain green after its meaning changed.

Use:

```
(specification_version, requirement_id, normative_text_digest)
```

and generate a v0.3→v0.3.1 change manifest. The old profile assignments may remain valid, but all affected implementation evidence must be revalidated.

3. **The runtime ABI is defined too late.**

Wave 1 target-signing requires an exact runtime ABI identity ([roadmap (line 711)]\(C:/Users/gregg/Loom-release-repair/docs/LOOM\_LANGUAGE\_COMPILER\_DEVELOPMENT\_ROADMAP\_v0.2.1.md:711)), and Wave 2 depends on managed vectors, closures, allocation, RC, status returns, and host result ownership. Yet the roadmap does not define the runtime ABI version until W5-RT ([roadmap (line 1139)]\(C:/Users/gregg/Loom-release-repair/docs/LOOM\_LANGUAGE\_COMPILER\_DEVELOPMENT\_ROADMAP\_v0.2.1.md:1139)).

Split the work:

```
W0-RT0:
    baseline runtime ABI identity;
    status/result-area convention;
    allocation/free/retain/release;
    descriptor/drop entry points;
    fatal terminal ABI;
    host result ownership;
    threading/reentrancy profile.

W5-RT:
    String, full FFI, files/environment,
    external encodings and expanded runtime surface.
```

The threading profile is especially important: tail rotation, interior borrows, RC, closure environments, and callbacks cannot be finalized without declaring whether the baseline is single-threaded, thread-confined, or atomically shared.

4. **`StatusResult<S>`** **crosses the semantic/ABI boundary ambiguously.**

The fold is written as returning `StatusResult<S>` ([target (line 1138)]\(C:/Users/gregg/Loom-release-repair/docs/specfications/LOOM\_LANGUAGE\_COMPILER\_TARGET\_SPEC\_v0.3.1.md:1138)), while `TARGET-EFFECT-007` says Loom `Result<A,E>` and native `LoomStatus` are distinct.

Choose one contract:

```
Semantic fold:
    (...) -> S
    with StatusPartial(FoldFailure)

Physical ABI:
    result area + LoomStatus
```

or:

```
Source wrapper:
    (...) -> Result<S, FoldError>
```

`StatusResult<S>` should only remain if explicitly declared as specification metanotation, not a Loom source value space.

### High-priority refinements

5. **Callable capability currently lives at the wrong abstraction level.**

The target derives capability from the “concrete callable value” and its captures ([target (line 881)]\(C:/Users/gregg/Loom-release-repair/docs/specfications/LOOM\_LANGUAGE\_COMPILER\_TARGET\_SPEC\_v0.3.1.md:881)). But AVS capability is statically derived from a field’s value space. Two values of `Callable<Int,Int>` may capture radically different resources.

The callable protocol/type identity must expose something like:

```
CallableUsageContract {
    invocation_multiplicity;
    environment_consumption;
    duplicable;
    discardable;
    capture_lifetime_class;
}
```

Open indirect protocols need a declared conservative contract; closed candidate sets use the meet of candidate capabilities. Otherwise a constructor accepting an arbitrary callable cannot be classified soundly.

6. **One ultimate borrow root is insufficient at branch joins.**

Each runtime borrow has one root, but a static value after a branch may borrow from either of two roots:

```
if condition { borrow(a.field) } else { borrow(b.field) }
```

Define either:

```
BorrowRootExpr::Parameter
BorrowRootExpr::Static
BorrowRootExpr::Projection
BorrowRootExpr::Phi(...)
```

or reject differing-root borrow joins in the first profile unless the value is promoted or remains inside a tagged branch. Never silently select one predecessor’s root.

7. **Fold failure needs an exact call-commit boundary.**

The callee-discharge rule is correct, but it must distinguish:

```
failure before callee entry:
    caller still owns S

successful call entry:
    S atomically transfers to callee

callee success:
    one replacement S published

callee recoverable failure:
    old S discharged; no replacement published
```

Also require the failure discharge itself to be infallible, or define how a second cleanup failure composes with the original failure. A relevant/linear cancellation operation that can itself fail cannot be left implicit.

8. **`Unreachable`** **contains contradictory wording.**

The target says a “dynamically reachable `Unreachable`” is valid only with proof that no ordinary execution reaches it ([target (line 1777)]\(C:/Users/gregg/Loom-release-repair/docs/specfications/LOOM\_LANGUAGE\_COMPILER\_TARGET\_SPEC\_v0.3.1.md:1777)).

Use:

> A structurally CFG-reachable but semantically infeasible terminal requires a checked witness.

Witnesses should be sealed capabilities produced only by the exhaustiveness, decision, or CFG checker—not caller-constructible metadata.

Also change `TARGET-RT-004` from “Every failure edge executes cleanup” to “Every recoverable failure edge”; otherwise it contradicts fatal terminals.

9. **The pre-audit firewall needs operational-scope preservation, not only subterm/order preservation.**

The new firewall is a major improvement ([target (line 1892)]\(C:/Users/gregg/Loom-release-repair/docs/specfications/LOOM\_LANGUAGE\_COMPILER\_TARGET\_SPEC\_v0.3.1.md:1892)). However, unchanged subterm order does not necessarily preserve:

- cleanup scope;
- intermediate-value lifetime;
- publication boundaries;
- peak live resources;
- divergence boundaries.

Prefer a deterministic structural normalizer that proves equality of an `OperationalSkeletonFingerprint`, covering ordered execution events, branch topology, binding scopes, failure points, and obligation boundaries. Avoid a general pre-audit e-graph.

10. **Nonsemantic bytes affect host results before Wave 5.**

Opacity is stated correctly ([target (line 1602)]\(C:/Users/gregg/Loom-release-repair/docs/specfications/LOOM\_LANGUAGE\_COMPILER\_TARGET\_SPEC\_v0.3.1.md:1602)), but public AVSs reach JIT host result areas in Wave 2. That is already an external observation boundary.

Wave 2 should require:

- typed host extraction that ignores inactive/padding bytes; or
- canonical result-area marshalling;
- no raw-buffer equality in tests;
- no wide load that unintentionally reads uninitialized padding;
- zero-first, field-wise externalization rather than “read then mask.”

11. **Universe substitution should be total for every declared binder.**

The phrase “wherever the selected semantic identity requires them” ([target (line 1580)]\(C:/Users/gregg/Loom-release-repair/docs/specfications/LOOM\_LANGUAGE\_COMPILER\_TARGET\_SPEC\_v0.3.1.md:1580)) is weaker than the controlling Semantic Kernel, which requires exact substitutions for every declared requirement ([semantic specification (line 173)]\(C:/Users/gregg/Loom-semantic/docs/compiler/semantic-specification-v1.md:173)).

Use:

> Every declared universe parameter receives exactly one closed substitution in canonical binder order.

No omission should be inferred from apparent runtime irrelevance.

### Smaller corrections

- Change the W0-B exit gate from “every v0.3 requirement” to “every v0.3.1 requirement.”
- Qualify “support-policy changes do not change semantic identity”: a policy change that selects a different model or operation must change `SemanticSpecializationKey`.
- `TARGET-STDLIB-002` says the recursive profile includes tree examples, while branching AVSs are deferred. Split that into Profile A (`List`) and Profile B (trees).
- Recursive specialization should distinguish same-key recursion, unsupported polymorphic recursion, and concurrent/reentrant reservation of the same key.
- Region refinements should bind immutable semantic/SSA value identities. Facts about mutable state must be invalidated by relevant effects.
- Consider moving actual greatest-fixed-point implementation from W1 to W3; W1 can freeze the interface and rejection policy, since recursive AVSs are not executable until W3.

## Current-code alignment

The roadmap is honest about the implementation gap. Current production still performs:

```
EvidenceErased
→ SemanticSignature
→ Optimizer
→ TargetSigning
→ Classification
```

in [pipeline.rs (line 491)]\(C:/Users/gregg/Loom-release-repair/src/compiler/pipeline.rs:491), while [CallableMaterialization (line 7)]\(C:/Users/gregg/Loom-release-repair/src/compiler/callable\_materialization.rs:7) and [EffectAudit (line 7)]\(C:/Users/gregg/Loom-release-repair/src/compiler/effect\_audit.rs:7) remain pass-through stubs. That confirms Wave 1 is the correct engineering priority.

## Final recommendation

Do not change the wave sequence. Make one bounded pre-freeze reconciliation:

```
1. Install the canonical authority package and generate the profile map.
2. Add requirement-content digests and invalidate changed conformance rows.
3. Move the baseline runtime ABI contract into Wave 0.
4. Resolve StatusResult versus Loom Result/failure-signature semantics.
5. Make callable capability protocol-level.
6. Specify borrow-root joins and fold call-entry ownership.
7. Apply the smaller wording corrections.
```

After that, v0.3.1/v0.2.1 are strong enough to freeze and derive the Wave 0 sub-specifications. No web search was necessary; the remaining contradictions are internal to the documents and current authoritative source.

No files were modified.