# Derived-contract impact assessment — target v0.4.0-draft.5

Date: 2026-09-07
Status: PROPOSED ADOPTION INPUT — not a contract amendment or conformance certificate
Source checkpoint: `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`, with pre-existing dirty compiler work.
Target SHA-256: `8edcf5785f056e4a737f7304f11d809e04a130d9194738047f769259265af47b`

## 1. Scope and evidence standard

This is a bounded routing/impact assessment of the named contracts and selected source boundaries, not a fresh complete compiler audit. No Rust test matrix was run for this task. Exact file hashes below bind the inspected effective-source inputs, not just HEAD. A recorded historical implementation remains historical implementation evidence; a missing current proof is not evidence that the feature never existed.

The target proposal controls intended meaning only after coordinated adoption. Existing v0.3.2 authority and frozen lane contracts remain unchanged now. No line here authorizes changes to frozen I2B semantics, I2-P-A R1 instrumentation scope, production V4, EffectAudit predecessor types, UsageLinearity availability, or target/backend reachability.

Each row names a disposition to review, not an edit already performed. Even retained requirement text can be affected by new umbrella clauses. The companion conformance migration ledger therefore retains old evidence verbatim while requiring explicit successor review for all 185 requirements.

## 2. Impact routing

Paths in this table are repository-relative under `C:\Users\gregg\Loom-release-repair`.

| Surface / section | Source or contract observation | Successor impact / proposed disposition | Gate / acceptance evidence |
|---|---|---|---|
| `src/compiler/pipeline.rs`: `audit_effects`, ordinary `lower_to_lir`, regression lowerer | Ordinary lowering runs final EffectAudit and returns `UsageLinearityAuditUnavailable`; backend regression entry is test-only. | PRESERVE sealed boundary. Do not describe lower-level native tests as current ordinary source-to-JIT availability. V5/EA cutover must remain atomic, followed by genuine UL. | W1-CM-V5, W1-UL, W1-NATIVE; future source-bound end-to-end tests and no-bypass guards. |
| `SEMANTIC_SIGNATURE_W1SIG.md` and `semantic_signature.rs` | An implemented signature transition and postcondition contract exist. Internal environment-bearing nodes are not all required to have the same optional semantic side-table entries. | REVALIDATE exact downstream completeness; do not invent full arena coverage or fabricate missing signatures. New declaration/content/authorization layering is a separate identity assessment, not a request to redo W1-SIG. | W1-SIG, W2-ID; reachability and structure-reference tests under the admitted profile. |
| `CALLABLE_MATERIALIZATION_CONTRACT.md`: status and traversal handoff | Header still describes traversal recovery/EA-3D as pending; later traversal contract and current final-EA pipeline are more recent evidence. | STATUS RECONCILIATION REQUIRED. Preserve frozen record grammars; reconcile historical versus current status in a separately reviewed documentation update. New protocol/capture/occurrence requirements need exact authority correspondence. | W1-CM, W1-CM-V5; existing lineage tests plus private-to-production correspondence. |
| `CALLABLE_MATERIALIZATION_W1_CM_T_TRAVERSAL_CANDIDATE_RECOVERY.md` | Dedicated traversal/candidate contract exists separately from the older CM umbrella status. | PRESERVE accepted traversal-kind distinctions and candidate authority. Revalidate stable occurrence/protocol boundaries before production V5; do not substitute display names or physical IDs. | W1-CM-V5; frozen identity/candidate regressions and migration gates. |
| `EFFECT_AUDIT_CONTRACT.md`, `EFFECT_AUDIT_EA4_FINALIZATION.md` | Finite effect authority, endpoint refinement and final audited authority are established contracts. | PRESERVE semantic proof separation. Check new deterministic-budget, provenance/observer and consumer-projection clauses against exact retained bytes and recomputation boundaries. An optimizer candidate must not claim retained audits merely because its output is locally valid. | W1-EA, W1-OPT; complete correspondence plus fresh valid reports where required. |
| `USAGE_LINEARITY_AUDIT_CONTRACT.md`, `USAGE_LINEARITY_AUDIT.md` | Frozen lineage, path-conditioned state and terminal obligations exist, but production reports UL unavailable. | IMPLEMENTATION STILL REQUIRED. Preserve semantic discharge rather than particular RC instructions; establish ultimate borrow roots, noescape/return contracts and capability-sensitive callable usage before physical planning. | W1-UL, W2-VF, W3-BRANCH; positive/negative semantic tests, followed by physical cleanup validation. |
| `USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md`, `USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md` | Frozen private candidate and later atomic migration authority are distinct. | PRESERVE active R1 scope. Capacity diagnosis and storage/certificate experiments must not reinterpret frozen records or accounting categories. New target adoption does not authorize I3. | R1-CLOSE, A0-CAPACITY, W1-CM-V5; exact approved repair evidence, absolute and predecessor-relative capacity bounds, separate cutover authorization. |
| `CERTIFIED_OPTIMIZER_PHASE_CONTRACT.md`: firewall, budgets, preservation | Existing text includes pre-audit obligations, time limits among optimization limits, and certificate-or-rerun wording. | BOUNDED SUCCESSOR AMENDMENT NEEDED before implementation. Pre-audit checks can consume only available predecessor authority. Rerunning audits is not by itself a behavior-preservation proof. Separate deterministic charged exhaustion from wall-clock interruption. Accept checked O0 OriginalRetained without claiming an optimization demonstration. | W1-O0, W1-OPT, W1-OPT-DEMO; firewall and correspondence tests, deterministic outcomes, separately classified interruptions. |
| `LIR_REFERENCE_INTERPRETER_CONTRACT.md`: routing, limits, coverage | Older routing text describes ordinary lowered output; current ordinary source pipeline stops at UL. Logical step and call-depth limits are explicit and deterministic. | RECONCILE routing/status, PRESERVE deterministic interpreter contract. Baseline coverage is scoped, not a proof of all new generic/recursive profiles. Validate symbolic safe discriminants and endpoint-sensitive terminals in their own profile. | W0-E, W1-INTEGRATION, W4-CONF; canonical path tests once prerequisites are satisfied, then cross-tier semantic results. |
| `PRIMITIVE_SEMANTICS_AND_STATUS_SPEC.md`: discrepancy ledger | Historical migration discrepancies and primitive family requirements coexist. | RELABEL/RECONCILE historical versus unresolved findings using current source/tests. Do not infer a current wrapping bug solely from a historical discrepancy paragraph. Preserve partiality, evaluation order and representation-independence requirements. | W0-D, W5-RAT, W4-CONF; exact primitive matrix and profile-specific interpreter/native tests. |
| `RUNTIME_FFI_SPEC.md`: baseline identity and exclusions | NativeJitBaselineV1 explicitly excludes later String/file/general-FFI/shared-runtime surfaces. | PRESERVE bounded ABI. Derive successor contracts for added profiles; do not call the baseline a complete future runtime. Shared JIT/AOT semantic contracts do not require byte-identical artifacts. | W0-RT0, W5-RT, W6-AOT; ABI identity, target and ownership tests per enabled backend. |
| `SEMANTIC_IDENTITY_SUBSTRATE_SPEC.md` | Existing MG integration is documented; later schemas are not automatically implemented. | REVALIDATE, do not repeat integration by default. Separate declaration identity from content equivalence and authorization receipts; compare complete canonical bytes on digest matches. Offline Lean normalization stays a separate importer boundary. | W0-C, W4-MG-BRIDGE, W4-LI1–LI5; exact schema and controlled fixture tests. |
| Existing `LANGUAGE_COMPILER_CONFORMANCE_MATRIX.tsv` | Rows carry old requirement hashes, evidence commits, source/test references and status. | PRESERVE original. New migration ledger carries this evidence but does not automatically certify it under the changed target. Old prose digests and v2-parser comparable digests are separate fields. | A0-IMPACT, W4-CONF; owner-reviewed per-row dispositions and fresh evidence as needed. |
| `verify_loom_authority_package.py` and installed v0.3.2 package | Old verifier pins the old package; it still passes with 165 requirements. | PRESERVE. New verifier checks only proposed document tables, not adoption, compiler correctness or freeze approval. Migration of the canonical verifier is a later explicit authority change. | A0-PACKAGE, A0-ADOPT; both package verifiers stay distinct until adoption. |
| Generic/AVS/VectorFold/Rational/AOT successor subcontracts | Several named future contract files are not established by this bounded inventory. | DERIVE WHEN AUTHORIZED, rather than inventing completion or blindly restoring historical code. In particular keep failed-fold accumulator discharge, arm-entry ownership transfer, recursive specialization knot-tying and individual recursion-scheme scope explicit. | W2-GEN/VF/AVS, W3-ID, W5-RAT, W6-AOT, W7-RECURSION; approved bounded contracts before implementation. |

## 3. Open owner decisions before adoption or widened claims

1. Approve the coordinated target/roadmap/profile map rather than just the target filename.
2. Pin the Foundation exact minimum before selecting passing tests. Foundation, Public Language and Optimizer Demonstration are different claims.
3. Review every migration row for changed applicability, not only the 46 changed old requirements. Twenty new IDs also need evidence plans.
4. Approve per-contract successor amendments where needed. Descriptive status corrections should not silently revise frozen semantic bytes.
5. Pin internal cutover absolute workload bounds and predecessor non-regression, separately from public cold-capacity claims. No capacity waiver follows from a sealed backend.
6. Optional persistence, certificates, reuse, storage, global checkers and refinement experiments remain optional. No universal proof-engine implementation is a prerequisite imposed by this package.
7. Preserve the normal implementation stop/review boundaries. Adoption is not blanket authority to implement Waves 0–7 or resume I3.

The roadmap's 59 gates are planning units; their presence is neither evidence of implementation nor 59 new architecture projects.

## 4. Input fingerprint inventory

These hashes identify files consulted for routing or evidence. They do not imply that every line in each file underwent a new adversarial review.

| Repository-relative input | SHA-256 |
|---|---|
| `docs/audits/LANGUAGE_COMPILER_CONFORMANCE_MATRIX.tsv` | `446b3d8d97652e53d7d78896de231e7fdb239b0418e60006d3b0da9a774e4090` |
| `docs/audits/SEMANTIC_SIGNATURE_W1SIG.md` | `31fa967f1add166e30851f8d36a9b77cfb6a9f21cd4ef5cbade44614092e1779` |
| `docs/compiler/CALLABLE_MATERIALIZATION_CONTRACT.md` | `a67edee3484fb9290ee007ba646485c7864daa857229c5299e1748f856126efb` |
| `docs/compiler/CALLABLE_MATERIALIZATION_W1_CM_T_TRAVERSAL_CANDIDATE_RECOVERY.md` | `2b2bb16c8ea6efd6435c0ca590308d55da09ec4c6124dd5d65e415fe8fcfbe80` |
| `docs/compiler/CERTIFIED_OPTIMIZER_PHASE_CONTRACT.md` | `5b83dc46c7352d26965882a7f26275ec9a3674557c58f54c960c1a63b0ebeeda` |
| `docs/compiler/EFFECT_AUDIT_CONTRACT.md` | `35ce1433824d1de7927e743a548ebe1102258dae13e554d06d2fd9098ec49b37` |
| `docs/compiler/EFFECT_AUDIT_EA4_FINALIZATION.md` | `1750c617cc16d569175a6b65975e03ee542ee99aad93d7d0e00b7ea81c2bdd42` |
| `docs/compiler/LIR_REFERENCE_INTERPRETER_CONTRACT.md` | `0543cb3d0392889a5d9aafe88a3ac605e8c73aa4f1856fc929ee3d94e491a466` |
| `docs/compiler/PRIMITIVE_SEMANTICS_AND_STATUS_SPEC.md` | `c3c0f5c1e55909d9bf22bc1e6d30b34ec59a165c2ca49ee5f98596ae94838f22` |
| `docs/compiler/RUNTIME_FFI_SPEC.md` | `3c97362ad68b3a929645b0442940c8d3c8f559468cd96bd1aff20415173d4907` |
| `docs/compiler/SEMANTIC_IDENTITY_SUBSTRATE_SPEC.md` | `b7894995c3ef863fb2a59de7abe7db42b21748297c421b5aacee08ba0fbb56c1` |
| `docs/compiler/USAGE_LINEARITY_AUDIT_CONTRACT.md` | `11d13cc9dcfeceb7ec2aa15881d548c1f96d5b69550433c34a7e6e5926aaa081` |
| `docs/compiler/USAGE_LINEARITY_AUDIT.md` | `75b37d13c027279a39138b7ecc93b8e71261e7f87426af64219e314c1c28a3ef` |
| `docs/compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md` | `a75405e0f24be026b9ff4b80ec79ee86cf5fb1a41f4888c4074c990c20e4e2a8` |
| `docs/compiler/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md` | `9f7ebe56948124c4bcea5621df8e99248e692210b9ed315db2b5789a1d260c23` |
| `src/compiler/callable_materialization.rs` | `6ae6cca51e53c3004211700f4fb1b857616c7ac485ecd4798f8e05f617f3d22e` |
| `src/compiler/pipeline.rs` | `0e8b4d1add8429a270555e7973fb5397c38224d68cb3b06d4b2ea8c659e078e0` |
| `src/compiler/semantic_signature.rs` | `bcbeef0e4f6c96f566423c7de99765d4d955be58343dbaa2684e146511fa48e1` |
| `tools/verify_loom_authority_package.py` | `013ecacb31de5f144589029dca268a96c661df20c76c6e1d7b86f1be8727edcd` |

## 5. Prior Draft.4 bounded impact delta (historical comparison)

The prior 19 consulted-input hashes above were rechecked unchanged. Their observations are carried forward, not represented as a new complete source audit. All 185 migration rows still require explicit applicability review. Relative to Draft.3, 21 requirement bodies change; relative to v0.3.2, 127 are text-retained, 38 revised and 20 added.

| Clarification | Derived-contract reconciliation needed before an affected implementation/claim |
|---|---|
| AUTH-002 / DIAG-004 input closure | Receipts and publication reporting distinguish all-worktree preservation from the complete relevant execution closure; explicitly account for generated, ignored, environment and dependency inputs. |
| AUTH-005 parser binding | Preserve exact v2 behavior, including its Unicode decimal regex class; this release's 185 IDs remain ASCII. Do not silently change the parser while updating prose. |
| MOD-005 / GEN-004 resource policy role | Audit session/specialization/query/artifact records for semantic versus admission versus operational projections; fuel is not intrinsically execution-only. |
| EFFECT-003 physical failure | Any alternate semantic program needs source correspondence and fresh audits before physical realization. Fresh audit alone cannot excuse new observable failure. |
| FN-002 / EFFECT-009 callable and obligation authority | Map logical dimensions to existing declaration/construction/candidate/fulfillment records; proof witness stays separate from the capability proposition/result. No new monolithic callable record is mandated. |
| LIR-005/006 / CONF-004 | AOT uses its exact validated backend schema. Foundation requires completed canonical interpreter/JIT cases and applicable status/ownership/cleanup agreement; finite tests do not prove universal equivalence. |
| CHECK-003 | Direct validators can use a sealed predecessor without a fabricated producer/certificate. Existing independent producer/checker boundaries keep their actual checks. |
| COST-001/002/003 | Version metric applicability and role; preserve fixed R1 event/ceiling semantics. Distinguish measured zero, unavailable and inapplicable; separate deterministic ceilings from empirical sampling. |
| STORE-001 | Any optional eviction/rematerialization experiment must protect active references and exact authority resolution; no mandatory store redesign. |
| PIPE-018 / CHECK-007 / COST-002 | Normally handled failures retain available work/receipts; catastrophic loss can prevent a receipt, blocking that attempt's completion claim without rewriting prior sealed authority. |
| CORE-004 / CHECK-006 / EVOL-003 | Temporary checkpoint non-authorization moves to target §0.5; optional numerics and capability analysis remain separate profiles. |
| EVOL-003 | Documentary owner-bound adoption payload precedes a commit/tag attestation; this is tooling/governance authority, not another compiler artifact. |

No derived compiler contract or production source is amended by these dispositions.

## 6. Draft.5 adoption delta and owning-contract work

The 19 source/contract input hashes above were checked unchanged again on 2026-09-07. This carries forward their observations; it is not a new complete source audit. Draft.5 revises 15 requirement bodies relative to Draft.4 and 17 profile rows. Against v0.3.2 the generated comparison is 119 retained, 46 revised and 20 added. Every one of the 185 migration rows still requires revalidation. Profile changes are independently recorded even where normative section bytes remain equal.

| Corrected issue | Disposition and owning evidence |
| --- | --- |
| Local static algebra versus global/imported authority | W2-ALG must derive the bounded local declaration/model/evidence/selection/erasure contract before admitted generic consumers. Exact local identities can reuse semantic substrate without global lookup. W4-MG-BRIDGE remains global/imported integration. No new theorem prover is assumed. |
| Intentional Public Language scope decision | Public Language requires local static algebra and its source vertical. Runtime-selected dictionaries are a preserved separately gated Dynamic Model Capability, not an unconditional Public prerequisite. This changes Draft.4 applicability by explicit owner direction; it is neither implementation completion nor final umbrella adoption. |
| Dynamic dictionary lifecycle | W4-DYN must specify interface, admission, callable methods, construction/publication, borrowing, promotion/escape, failure cleanup, destruction and source conformance before the capability is claimed. Disabled executable requests fail explicitly. Ordinary closures, indirect calls and callbacks retain their existing obligations. Global/Lean prerequisites arise only when actually used. |
| Foundation scope | W1-FND stays its owner-declared narrower subset. Local full algebra and dynamic dictionaries are not automatically added. Its advertised console/runtime behavior still requires TARGET-RT-009 evidence. |
| Early authority consumers | TARGET-MOD-005 begins at W0-A; TARGET-PIPE-004 and baseline specialization-identity separation in TARGET-GEN-007 begin at W0-E. Optional sharing cannot defer baseline identity. TARGET-GEN-004 similarly routes baseline identity before generic mechanisms. |
| Gate graph versus acceptance | The registry schedules work. Exits, activated variants and profile/workload/input/policy-bound evidence still apply. Internal capacity cannot satisfy Public evidence. Generic recursion variants need W7-FCON; concrete variants do not inherit that requirement automatically. W3-ID/W7-FCON prerequisite placement retains owner sequence rather than asserting a timeless technical necessity. |
| Pure-Loom Rational carrier | W5-RAT depends on W2-AVS and W2-ALG for its named normalized carrier and local static Eq/Ord support. String is needed for textual APIs, not arithmetic. No privileged intrinsic or global model resolver is substituted. |
| Execution-input integrity | Before/after source hashes alone miss A→B→A substitution. Owning receipt contracts must establish immutable captured inputs, enforcement over the complete relevant read closure, or an equivalent continuous guarantee. The focused Python evidence uses captured source/test bytes and explicitly bounds its trusted host/runtime assumptions. No claim about R1 receipt completion is made. |
| Build recipe versus actual artifact identity | Separate BuildRecipeKey from identity of the actual selected checked result and emitted content/manifest. Equal inputs do not silently imply equal native output. Do not place raw JIT addresses in semantic keys or mandate a universal artifact record. |
| Retry/child budgets | Owning accounting contracts must aggregate retry/fallback/child work and applicable live storage without double-charge or success refunds. This proposal does not alter any frozen R1 event, category, ceiling or byte grammar. |
| Current inventory and authoring lint | Appendix C summary is generated from the same comparison rows. A separate reserved-heading lint rejects malformed authoring without changing loom-requirement-sections-v2 parsing. |
| Borrowed returns versus escaping ownership | Future contracts may admit an exact returned-borrow relation that is distinct from owning escape/promotion. Do not silently widen existing dictionary promotion-only or noescape profiles; require source-root, region, call and return proofs in the owning profile. |
| AOT contract option | A later bounded runtime-link artifact may be preferable to a complete general AOT redesign. Keep AOT explicit, require its actual backend/runtime contract and evidence, and do not narrow or implement its target now. |

No derived compiler contract is amended by this table. The local-static/dynamic/global split requires coordinated approval of the target, map, roadmap and downstream contracts; this package is only the proposal. No new top-level profile framework is created.

## 7. Disposition

Nonsemantic maintenance after the independent Draft.5 GO review: strengthen the
TSV reader with explicit versioned table schemas and require W2-ALG ancestry for
W2-GEN, W2-PREVIEW and W4-DYN. Correct only the stale current roadmap sentence and
Appendix B provenance wording. All 185 normative requirement bodies, profile rows,
gate edges, restoration rows and conformance migration statuses remain unchanged.
The updated focused suite contains 44 tests. The maintenance delta binds the
original reviewed ZIP (`6932b2da567f6ed474b58309ac167f53b3d8cada0ce2926d117ca84f8fd69c9f`)
and refreshed affected postimages; it requests no architecture re-review or adoption.

Ready for bounded adoption review, not automatic adoption. The next useful work is to approve/reject these concrete mappings and then execute the existing bounded lane; there is no request for another speculative compiler-architecture loop.
