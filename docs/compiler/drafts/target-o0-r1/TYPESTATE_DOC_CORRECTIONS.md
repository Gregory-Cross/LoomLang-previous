# `pipeline-typestate-v1.0.md`: stale production-chain claims (DRAFT R1)

> Applied draft integration, 2026-10-01. Original reviewed R1 files are preserved
> outside the repository. [README](README.md) records selected decisions, provenance
> and remaining stops. All proposed successor tests remain **NOT RUN**. This file
> grants no installation, production-cutoff reopening or implementation authority.

| Field | Value |
|---|---|
| Status | **APPLIED DRAFT R1; not installed.** Correction inventory and PROPOSED wording for the scoped future handoff amendment. The pinned typestate predecessor is not edited |
| Revision | R1 of `3c6fb9f8…`. Claude B's review found T1-T10 accurate and bound to the real callers (`REVIEW.md` §4). R1 changes only the proposed wording of T1 and T10, the §3 note on L46-48, and §4, so that the regression chain's label follows decision D-F1 (F1) and the session note follows D-G2 and D-G7b. Every SOURCE fact is unchanged. R1 received the independent delta review `65ca4793…`; see README.md for this integration |
| Work order | `NEXT_INCREMENT_PLAN.md` L165-169: correct the stale claims, bound to actual callers; unchanged bytes are not accuracy |
| Base | `docs/compiler/pipeline-typestate-v1.0.md`, SHA-256 `5c1c1c00…`, 313 lines. The live file equals HEAD `6e6b22a` and `9d0298f` |
| Application mode | A separately identified successor overlay or version. Three files bind the base hash: `DERIVED_CONTRACT_AMENDMENTS.md:37-38` (DC-02, which adapts base lines 3-17 and 29-42); `GENERIC_ERASURE_OWNER_INVENTORY.json:100-115`; `baseline-source-inventory.json:208`. Any successor must also absorb DC-02 if DC-02 is accepted |
| Prior proposal | P-L5 `PIPELINE_TYPESTATE_SUCCESSOR_PROPOSAL.md` (`c426689a…`), bound to the EI77 snapshot. This file re-binds the stale-claim list to the live tree and to the September 30 selections. It is narrower and does not replace that proposal |

## 1. Stale claims

All cited source facts are SOURCE at HEAD `6e6b22a`; those cited files equal the live copies. The cited
ranges are byte-identical at `9d0298f`. Between the two commits `pipeline.rs` changed
only by the appended test lines 1899-2036.

| # | Line(s) | Stale claim (quoted) | Actual caller fact (SOURCE) | Proposed corrected wording |
|---|---|---|---|---|
| T1 | 3, 5, 7-19 | "## Current implemented chain" / "The canonical implemented compiler boundary is:" `Monomorphized -> EvidenceErased -> SemanticallyTyped -> EGraphOptimized -> TargetSigned -> Lowerable -> LirModule -> OwnershipValidated -> BackendLegal -> Legalized -> Native` | The production chain is `link_effect_audited` (`linker.rs:127-145`), then `EffectAuditPipeline::run`: evidence validation, `semantic_signature::derive`, `CallableMaterialization::run`, EA preparation, EA-3D, EA-3E and EA-4-C finalization (`pipeline.rs:201-252`). It stops at `UsageLinearityAuditUnavailable` (`:731-739`). The segment from `EGraphOptimized` onward is reached only from `#[cfg(test)]` code (`:741-777`; `categorical_egraph.rs:535`). `LoweredCompilation` is constructed only at `pipeline.rs:773`, inside that test function | Split into three labelled chains. **Production (at `<commit>`):** `Monomorphized -> EvidenceErased -> SemanticallyTyped -> CallableMaterialized -> EffectAudited`, then stop with `UsageLinearityAuditUnavailable`. **Successor (W1; not implemented):** `EffectAudited -> UsageAudited -> TargetSigned -> CertifiedOptimized (OriginalRetained \| Transformed) -> Lowerable -> LirModule -> OwnershipValidated -> BackendLegal -> Legalized -> Native`. **Regression route (test-only; lower-level evidence):** `CallableMaterialized -> EGraphOptimized -> <regression signed type> -> Lowerable -> …`. R1: the regression signed type is today's `TargetSigned`. Its name once the successor exists is decision D-F1b (association §5A); the PROPOSED default renames it, for example to `RegressionSigned`, and classifies it through `classify_regression`. The successor's `TargetSigned` never appears in the regression chain |
| T2 | 21-23 | "`CompilerPipeline::lower_to_lir` is the production orchestrator for that chain." | `lower_to_lir` calls `audit_effects` once and returns `UsageLinearityAuditUnavailable { effect_audited }` (`pipeline.rs:731-739`). Its doc comment calls it a "Compatibility shim" (`:731-732`), and a seal requires exactly one call and one stop (`:1833-1855`) | "`CompilerPipeline::lower_to_lir` runs the EffectAudit driver once and returns `UsageLinearityAuditUnavailable` with the completed EffectAudited result. It becomes the orchestrator of the successor chain only once W1-UL, W1-TARGET and W1-O0 exist." |
| T3 | 31 | Table row: `SemanticallyTyped` → "target-bound categorical optimization" → `EGraphOptimized`; "Exact target, optimizer policy, and optimization reports bound" | The only optimizer entry is `#[cfg(test)]` and consumes `CallableMaterializedMonoCatProgram`, not `SemanticallyTyped` (`categorical_egraph.rs:532-541`; `mono_cat_phase.rs:242-248`). Seals: `pipeline.rs:1889-1897`. No production caller exists | Delete from the production table. Regression-route table: "`CallableMaterialized` → test-only categorical optimization → `EGraphOptimized`. Regression route only; not a production phase." Successor: the checked optimization boundary after signing (TARGET-PIPE-011) |
| T4 | 32 | Table row: `EGraphOptimized` → "target signing" → `TargetSigned`; "Definitions and structures are complete enough for classification" | The signer consumes optimizer output (`representation_classifier.rs:368-378`) and is reachable only from tests (S3 in the association draft). It also performs preliminary closure planning: storage class and stack slots (`:418-435`; `closure_plan.rs:480-512`). It binds no audit and no runtime, primitive, resource or physical policy | Regression-route row: "signatures and structures exist; computes preliminary closure storage classes (planning, on the regression route only)." Successor row: "`UsageAudited` → target signing (validation only) → `TargetSigned`: audited subject and reports retained; session semantic policy verified against the audit record; exact target, runtime and primitive identities; applicable physical-policy versions." |
| T5 | 33 | Table row: `TargetSigned` → "representation classification" → `Lowerable`; "…closure, and ownership plans" | Accurate as a transition, but reachable only through the regression route, and it takes its closure planning from signing (`:396-415`, `:641-658`) | Add: "reachable today only through the regression route. In the successor chain the input is `CertifiedOptimizedMonoCatProgram`, and classification computes all closure planning itself (X-5)." |
| T6 | 63-64 | "The target enters at optimization and is inherited by every later transition." | No production transition consumes the target. The audits are target-independent (`pipeline.rs:722-729`; seal `:1820-1831`; test `:1497-1521`). The target enters at optimization only on the regression route (`:753-757`) | "No production transition consumes the target today. In the successor chain the target enters at target signing, after both semantic audits, and every later transition inherits it unchanged. The audits remain target-independent." The first sentence of L63 ("never selects the host implicitly") stays accurate |
| T7 | 68-69 | "The canonical result owns generated `LirModule` and the exact categorical optimization reports from the same transaction." | `LoweredCompilation` has no production producer (constructed only at `pipeline.rs:773`). On that route the reports are a clone taken before signing (`:759`), dropped at SSA entry (`representation_classifier.rs:542`) and re-attached beside the LIR (`pipeline.rs:773-776`) | "`LoweredCompilation` has no production producer yet. On the regression route it pairs the LIR with a clone of the optimizer reports taken before signing. The successor carries the optimization boundary's disposition record, bound to the retained subject." |
| T8 | 120-131, 133-139, 148-149 | "`compile_to_backend_legal` is the canonical convenience composition"; "The final currently implemented production transition is: `LegalizedCompilation -- compile_jit(self) --> NativeCompilation`" | The compositions exist in production code (`pipeline.rs:779-803`), but in production they always fail at `MonoCatToLir` with the UL cutoff (test `:1636-1662`). `validate_lir`, `legalize` and `compile_jit(self)` (`:378-385`, `:426-436`, `:511-525`) need a `LoweredCompilation`, and only the test route constructs one | "These compositions and transitions are implemented and sealed. In production they stop at `MonoCatToLir` with `UsageLinearityAuditUnavailable`. The downstream transitions run only through the regression route until the successor chain publishes LIR." |
| T9 | 151-174 | "## Production entrypoints" lists `Linker::link_compilation` ("link_unclassified + CompilerPipeline::lower_to_lir"), `Linker::link`, `Linker::link_for_target` and `layout_translator::translate` | `link`, `link_for_target` and `link_compilation` are `#[cfg(test)] pub(crate)`, and `link_compilation` uses `BackendRegressionPipeline` (`linker.rs:147-175`; seal `pipeline.rs:1881-1884`). `layout_translator` is `#![cfg(test)]` (`layout_translator.rs:1`); it calls the production `lower_to_lir` (`:16-18`) and so stops at the cutoff (INFERENCE; not run). The actual production entrances are missing from the list: `link_effect_audited[_with_source_identity]` (`linker.rs:127-145`), `link_unclassified[_with_source_identity]` (`:177-189`) and `CompilerPipeline::audit_effects` (`pipeline.rs:722-729`) | Replace with the block in §2 |
| T10 | 180-193 | "## Explicitly absent proof states": callable materialization, effect auditing, usage or duplication auditing, linearity auditing, complete node-signature redesign | CM and EA are implemented typestates on the production driver: `CallableMaterializedMonoCatProgram` (`mono_cat_phase.rs:207-249`) and the crate-private `EffectAuditedMonoCatProgram` (`publication.rs:308-351`), wrapped by `EffectAuditedCompilation` (`pipeline.rs:165-199`) and used at `:220-251`. UsageLinearity is absent (`:291-294`, `:738`). "Complete node-signature redesign" was **not verified** in this pass | "Implemented: `CallableMaterializedMonoCatProgram` and `EffectAuditedMonoCatProgram`. Absent, and not to become typestates until their passes establish and validate their invariants: `UsageAuditedMonoCatProgram`, the successor `TargetSignedMonoCatProgram`, and `CertifiedOptimizedMonoCatProgram`. Today's `TargetSignedMonoCatProgram`, built from optimizer output, is the regression-route type, not the successor." Keep the node-signature line unchanged until it is verified. R1: under D-F1b's PROPOSED default, the last sentence becomes "Today's `TargetSignedMonoCatProgram`, built from optimizer output, is the regression-route type; when the successor lands it is renamed to a `cfg(test)` regression type." The wording follows whichever D-F1b option is selected |

## 2. Proposed replacement block for T9 (L153-174)

```text
Linker::link_unclassified[_with_source_identity]
    source/import/binding/elaboration/monomorphization only
Linker::link_effect_audited[_with_source_identity]
    link_unclassified + EffectAuditPipeline::run; stops at EffectAudited
CompilerPipeline::audit_effects
    EffectAuditPipeline::run on a monomorphized program
CompilerPipeline::lower_to_lir / compile_to_backend_legal / compile_jit
    stop with UsageLinearityAuditUnavailable until the successor chain exists

Test-only (cfg(test)); lower-level evidence, never production proof:
Linker::link / link_for_target / link_compilation
    regression route through BackendRegressionPipeline
layout_translator::translate
    calls production lower_to_lir and stops at the same cutoff
```

## 3. Accurate as written (qualifier at most)

| Line(s) | Text | Note |
|---|---|---|
| 46-48 | "`CompilationSession` stores only an exact `SelectedTarget` and one `CategoricalEGraphConfig`." | Accurate (`pipeline.rs:35-76`). R6b will add a semantic-policy component; describe it when it exists. R1: decision D-G2b may add a target-free semantic-policy component, and D-G7b option B a separate optimizer-mode component. Describe each only once it exists |
| 50-61 | `host_default`, `for_target`, `new` | Accurate (`pipeline.rs:43-59`) |
| 176-178 | Candidate costing "must not recurse through the ordinary pipeline" | Accurate (pilot). It does reuse signing validation and builds production typestates privately (`representation_classifier.rs:660-678`; `categorical_egraph.rs:1840-1870`). This belongs to the W1-OPT qualifier |
| 195-313 | Downstream LIR, backend and native proof descriptions | Not re-audited in this pass. Add one qualifier: these artifacts are reached only through the regression route until the successor chain publishes LIR |

## 4. Dependencies of the successor overlay

- **N5:** the typestate successor, which carries the disposition record and the UL
  obligation report through the LIR rows. X-4 requires this, and Dispatch-1 INTEGRATION
  §2.7 notes that the earlier proposal lacked that carrier.
- **DC-02:** the EvidenceErased meaning for base lines 3-17 and 29-42.
- **X-8:** the regression route's post-cutover predecessor status. R1 precision: X-8
  (decision record L245) selects V5 as the primary input of the test-only
  backend-regression route at the C10 cutover, with a frozen, labelled V4 adapter and no
  production fallback. It does not decide the route's coexistence with the successor
  types.
- **R1 — D-F1 (association §5A):** regression-route coexistence. This covers retiring or
  keeping the route, the regression type's name, `classify_regression`, and the wrapper
  split (WS-1, WS-2 or WS-3). The regression-chain labels in T1 and T10, and the wrapper
  rows of the N5 successor, follow it.
