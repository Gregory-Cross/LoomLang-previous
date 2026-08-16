# Codex Review Disposition — Loom Target v0.3 / Roadmap v0.2

**Date:** 2026-08-15  
**Input reviewed:** Codex architectural review of target v0.2 and the prior roadmap v0.1  
**Result:** The review identified five blocking contradictions and several high-value scope reductions. The accepted corrections are incorporated into target v0.3 and roadmap v0.2.

## 1. Executive disposition

| Finding | Disposition | Result in v0.3 / v0.2 |
|---|---|---|
| Main optimizer precedes complete effect/usage authority | **Accepted — blocking** | Main optimizer moved after semantic signatures, callable topology, all audits, and target signing. Candidates replay or rerun affected audits. |
| Target checked arithmetic conflicts with current wrapping code | **Accepted — blocking** | Added Wave-0 primitive reconciliation and distinct checked/wrapping/saturating primitive identities. |
| Wave 2 lacks stable semantic identity before Wave 4 bridge | **Accepted — blocking** | MG1–MG4 enters the unified workspace in Wave 0; its canonical identity core is reused by program-local AVSs in Wave 2. Global resolution remains Wave 4. |
| Recursive capability derivation incorrectly uses least fixed point | **Accepted — blocking** | Replaced with guarded greatest-fixed-point derivation over a restricted monotone positive fragment. |
| Corrupted internal representation incorrectly uses recoverable status | **Accepted — blocking** | Recoverable statuses and process-fatal invariant terminals are now separate contracts. |

## 2. Wave-1 refinements

| Finding | Disposition | Result |
|---|---|---|
| CallableMaterialization should not unnecessarily recreate existing helpers | **Accepted with refinement** | Existing correct helper creation may remain initially. The pass becomes authoritative for callable topology, protocols, capture paths, call categories, and recursion SCCs. |
| A complete static call graph is impossible for open indirect values | **Accepted** | Call edges are `Direct`, `RecursiveCurrent`, or `Indirect { protocol, optional closed candidates }`. |
| EffectAudit conflates effects, failure, and resources | **Accepted** | Audit publishes three separate records: semantic effects, failure/totality, and resource observations. |
| RC timing should not automatically be observable | **Accepted** | Ordinary retain/release timing is physical bookkeeping; only explicitly observable finalizer/resource behavior enters the resource summary. |
| Wave 1 asked UsageAudit to construct physical loop ownership | **Accepted** | UsageAudit produces `LoopBackedgeUsagePlan`; representation/ownership later derives `LoopBackedgeOwnershipPlan`. |
| Transactional phases cannot always return consumed predecessors | **Accepted** | Normative rule is no partial successor publication and no mutation of shared/published authority; returning predecessor is optional. |

## 3. Scope reductions

| Finding | Disposition | Result |
|---|---|---|
| Fixed-constructor parameters and `Functor1` are unnecessary for preview | **Accepted** | Public profile uses rank-1 value-space parameters and explicitly named operations. Fixed-constructor theories move to Wave 7. |
| Branching recursive destruction is under-specified | **Accepted** | Wave 3 begins with single-recursive-tail AVSs and iterative `List` drop. Branching AVSs wait for a no-fail traversal contract. |
| Interpreter gate was too broad | **Accepted** | Interpreter covers canonical-pipeline LIR; test-only native kernels use separate oracles. |
| Public Vector example showed only direct layout | **Accepted** | Evidence bundle now includes both direct structured and managed-callable element profiles. |
| Fold contract was underspecified | **Accepted** | Initial fold is `fold_left_borrowed<A,S>` with borrowed vector/elements and consumed accumulator. |
| Full String should not block preview output | **Accepted** | Preview-only `print_int`, `print_bool`, and static UTF-8 literal output are explicitly separated from final String. |

## 4. Semantic and representation refinements

| Finding | Disposition | Result |
|---|---|---|
| Evidence identity should not redefine semantic specialization | **Accepted** | Split into `SemanticSpecializationKey`, `CompilationAuthorizationFingerprint`, and `ArtifactFingerprint`. |
| Branch refinements cannot use CFG dominance before SSA exists | **Accepted** | MonoCat uses structural `CaseRegion` / `DecisionRegion`; SSA later proves CFG dominance. |
| Numeric stored tags are not the only possible discriminant | **Accepted** | Added `PhysicalDiscriminant`; first profile supports only `StoredTag`. |
| Fatal termination and unreachable edges need distinct obligation rules | **Accepted** | Recoverable exits, proven unreachable edges, and process-fatal terminals are validated separately. |
| `Never` lacked a real contract | **Accepted, deferred implementation** | Added uninhabited initial-object and CFG semantics; implementation may remain post-preview. |
| New normative docs should not live in `docs/specfications` | **Accepted** | Canonical locations are `docs/spec/` and `docs/roadmaps/`; historical misspelled tree remains archival. |
| Requirements need delivery-profile metadata | **Accepted** | Added generated `LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.1.tsv` covering every target requirement. |

## 5. Deliberate qualifications

### 5.1 Pre-audit normalization

The review correctly moved the main optimizer. Target v0.3 still permits a very small pre-audit canonicalizer for intrinsic structural identities whose complete operational admissibility is independently checkable. It may not use algebraic model evidence, target cost, or heuristic search.

### 5.2 Helper creation

Target v0.3 does not force immediate relocation of all Curry/Uncurry/Fix helper generation. Moving working helper creation purely for phase aesthetics would add risk. CallableMaterialization instead makes topology and protocol identity authoritative first; helper-generation relocation can occur later if it simplifies invariants.

### 5.3 Fixed-constructor semantics

`F<_>`, `Functor1`, and `Foldable1` remain part of the long-term language target. They are not rejected; they are removed from the first preview dependency chain.

### 5.4 Branching recursive AVSs

Stack-safe destruction remains mandatory for every enabled recursive profile. Arbitrary branching structures are not enabled until their destruction strategy has explicit allocation/failure semantics.

## 6. Files produced

```text
LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.md
LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.2.md
LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.1.tsv
CODEX_REVIEW_DISPOSITION_v0.1.md
```

These files supersede the previous draft target v0.2 and roadmap v0.1 for the next read-only Codex review. They do not modify any Loom worktree by themselves.
