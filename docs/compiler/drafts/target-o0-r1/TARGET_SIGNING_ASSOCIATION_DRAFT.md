# W1-TARGET: target-signing association (DRAFT R1)

> Applied draft integration, 2026-10-01. Original reviewed R1 files are preserved
> outside the repository. [README](README.md) records selected decisions, provenance
> and remaining stops. All proposed successor tests remain **NOT RUN**. This file
> grants no installation, production-cutoff reopening or implementation authority.

| Field | Value |
|---|---|
| Status | **APPLIED DRAFT R1; not installed.** PROPOSED contract text. Only the design decisions listed in README.md are selected; this draft installs no compiler contract or phase, and it grants no implementation authority |
| Revision | R1 of `f482bb24…`, answering Claude B's review (`REVIEW.md` `086c681f…`). Changed: header; new S16-S21; rows B1 (Missing column), C2 and C3; the "Not signed" row for optimizer mode; §4; §5 rules 2, 3 and 5; new §5A and §5B; §6; the target-row cell and one added sentence in §7; §8. Per-finding dispositions are in `FINDINGS_DISPOSITION.md`. R1 received the independent delta review `65ca4793…`; this applied draft incorporates the owner decisions and N1–N5 recorded in README.md |
| Work order | `NEXT_INCREMENT_PLAN.md` (SHA-256 `995a6afc…`, equal to its `VERIFICATION.json`), section "Target and checked-O0 contract work", addition (a), L141-163 |
| First consumer | W1-TARGET, after genuine W1-UL and applicable W0-RT0 (work order L152; gate registry TSV L18) |
| Selected decisions applied | R6b/N4 (decision record L238); X-4/N5 (L260-262); X-5 (L263-264); NATIVE-N1 (L268-269); R6a/R7/R8 (L276-279; R6a/R7 select the first *evidence platform* only, see C2). Context only: X-6/X-7/X-8 (L245) |
| Target text relied on | TARGET-PIPE-010 (spec L1549-1555); TARGET-PIPE-011 (L1557-1572); TARGET-MOD-005 (L372-382); TARGET-PIPE-018 (L1649-1664); TARGET-RT-010 (L2136-2152); the runtime and primitive pins of the base contract `CERTIFIED_OPTIMIZER_PHASE_CONTRACT.md` L20-22 |
| Source binding | The cited source files equal HEAD `6e6b22a`, a checkpoint committed during this pass; hashes are in `RELIED_FILES.txt`. Every cited range is byte-identical at `9d0298f` and `6e6b22a`. Between those commits the relied files changed only by appended `pipeline.rs` test lines 1899-2036, one line of `backend_regression/mod.rs`, and the new `guarded_match_tests.rs`. **R1:** every relied file, including the R1 additions, equals its HEAD `6e6b22a` blob and is outside Codex A's dirty C2 paths (R1 `RELIED_FILES.txt`) |
| Labels | SOURCE (file:line), INFERENCE, PROPOSED, OWNER DECISION |

## 1. Current source facts (SOURCE)

| # | Fact | Citation |
|---|---|---|
| S1 | Production stops after EffectAudit: `lower_to_lir` returns `UsageLinearityAuditUnavailable { effect_audited }`. No `UsageAuditedMonoCatProgram` type exists in `src/` | `pipeline.rs:731-739` (return at 738), `:291-294`; a `src/` search finds `UsageAudited` only as a negative seal string (`…/finalization/tests.rs:809`) |
| S2 | The only signer is `TargetSignedMonoCatProgram::validate(EGraphOptimizedMonoCatProgram)`. It is `pub`, takes the target and the optimizer reports from the optimizer output, and has no session parameter | `representation_classifier.rs:368-378`; `categorical_egraph.rs:468-477` |
| S3 | `EGraphOptimizedMonoCatProgram` has one producer, `complete`. It is called only inside the `#[cfg(test)]` function `optimize_categorical_module_for_target`, so the signer is reachable only from tests and the regression route | `categorical_egraph.rs:451-466`; calls at `:544`, `:562`, `:573` inside `:535-580` |
| S4 | Signing validation checks signatures and structures, then calls `ClosurePlanner::analyze` (its only non-test caller). That call chooses an `EnvironmentStorageClass` (`Static`, `StackCandidate` or `RcHeap`) for every closure site and assigns stack-environment slots. **Signing therefore plans today** | `representation_classifier.rs:418-435` (call at 434); `closure_plan.rs:437-516` (480-488, 503-512); carried as `preliminary_closure_planning` (`representation_classifier.rs:364`), consumed by classification (`:396-415`, finalized at `:923`) |
| S5 | The signer verifies no runtime, primitive, resource or physical policy. Target equality is checked only after lowering (test route), at legalization and at native compilation | `pipeline.rs:766-771`, `:463-475`, `:580-592` |
| S6 | `CompilationSession` holds only `SelectedTarget` and `CategoricalEGraphConfig`. It has no semantic-policy component | `pipeline.rs:35-76` |
| S7 | `ResourceFailureSemantics` and `TraversalExecutionContract` reach the session only as `categorical-egraph-pilot` config fields. The default feature set is empty | `categorical_egraph.rs:23-28`, `:61-65`; `Cargo.toml:10-12` |
| S8 | `MonomorphicFunctionKey.resource_failure_semantics` has test constructors only | `evidence.rs:582-589`; constructors at `:933`, `:950`, `:958`, inside `#[cfg(test)] mod tests` (`:779-780`) |
| S9 | The audits take no session. `audit_effects` ignores `self.session`; `EffectAuditPipeline::run` takes only the program; a source seal forbids `SelectedTarget` in the audit driver | `pipeline.rs:722-729`, `:201-252`, `:1820-1831`; test `effect_audit_pipeline_is_target_independent` `:1497-1521` |
| S10 | `NativeTargetIdentity` encodes data layout, triple, calling convention, runtime ABI and primitive identity. `compact_fingerprint` covers triple, layout and calling convention only. The source calls it a "compact indexing hint" and states "Authorization must compare the collision-checked identities" | `target_layout.rs:69-98`, `:402-435`; `:100-112` (104-106); `:346-348` |
| S11 | An existing test asserts equal compact fingerprints across a runtime-ABI mismatch and a primitive mismatch | `pipeline.rs:1153-1185` (1175) |
| S12 | `PlanningSemanticContextFingerprint` binds `compact_fingerprint()`, the optimizer constants `STATUS_ABI_VERSION = 1`, `PRIMITIVE_SEMANTICS_VERSION = 2` and `REPRESENTATION_POLICY_VERSION = 1`, and pilot policies. It is built only inside pilot search | `optimizer_fingerprint.rs:20-23`, `:132-190` (target at 167); `categorical_egraph.rs:635-643` |
| S13 | The production EA artifact exposes only program-identity and evidence-manifest bytes, plus counts. Its manifest has 6 authorities; the private V5 manifest has 8 | `pipeline.rs:165-199`; `publication.rs:308-351`, `:616-641` (6 at 623); `i3c_publication.rs:96-129`, `:257-262` (8 at 260) |
| S14 | Runtime and primitive identities each have one non-test variant: `NativeJitBaselineV1` with `ThreadConfinedNonAtomicRcV1` and `SynchronousSameThreadDescriptorReentryNoHostReentryV1`; `CheckedDefaultExplicitIntegerFamiliesV2`. Synthetic mismatches are `cfg(test)` only | `runtime_contract.rs:14-37`, `:48-55`, `:95-106`; `primitive_semantics.rs:129-157` |
| S15 | `PrimitiveSemanticsIdentity` occurs only in `primitive_semantics.rs`, `target_layout.rs` and `pipeline.rs` (import 27, accessor 69-71, test 1169). No audit records the profile name | `src/` search, this pass |
| S16 (R1) | The regression route signs and classifies optimizer output at 12 `TargetSignedMonoCatProgram::validate(` and 11 `RepresentationClassifier::classify(` sites, all `cfg(test)`: `pipeline.rs:760`/`762`; `backend_regression/categorical_egraph_benchmark.rs:1370`/`1371`, `characterization.rs:55`/`59`, `lir_golden.rs:262`/`264`, `native_jit.rs:127`/`129` and `363`/`365`; `evidence.rs:1218`/`1223`; `option_fusion.rs:1477`/`1482` (module gated on `traversal-fusion-pilot`); `ssa_lowerer.rs:4703`/`4707` and `4746`/`4750`; `representation_classifier.rs:1659`/`1660`; `categorical_egraph.rs:3215` (`validate` only). The driver is `BackendRegressionPipeline`, with aliases and direct users at `pipeline.rs:908`, `native_jit.rs:12`, `storage_legalization.rs:3`, `ei80_native_jit_tests.rs:7`, `:162`, `:374`, `guarded_match_tests.rs:10`, `:168` and `linker.rs:172` | `git grep` at HEAD. Enclosing `cfg(test)` scopes: `compiler/mod.rs:12-13`; `pipeline.rs:741`; `evidence.rs:779`; `option_fusion.rs:928` (`mod.rs:48-49`); `ssa_lowerer.rs:4618`; `representation_classifier.rs:1534`; `categorical_egraph.rs:2787-2788` (`cfg(all(test, pilot))`); driver `pipeline.rs:806-850` |
| S17 (R1) | `EGraphOptimizationReports` is carried by `TargetSigningInput`, today's `TargetSignedMonoCatProgram` and `LowerableMonoCatModule` (dropped at SSA entry), by the pilot `CertifiedOptimizerCandidate`, and by the four downstream wrappers `LoweredCompilation`, `ValidatedCompilation`, `LegalizedCompilation` and `NativeCompilation`. The production drivers and the regression driver share those four wrappers and their transitions | `representation_classifier.rs:316`, `:365`, `:441`, `:542`; `categorical_egraph.rs:405`; `pipeline.rs:354-357`, `:395-398`, `:481-484`, `:598-601`; field seals `:1709`, `:1727`; drivers `:779-803` and `:822-849` |
| S18 (R1) | `ClosurePlanner::analyze` has one non-test caller (`validate_signing_artifact`), reached from `validate` and from the pilot's `classify_optimizer_candidate`. Its only error is `ClosurePlanError::MissingOwner`. The pilot maps any signing-validation failure to `CandidatePlanningFailure::SignatureValidation` and any classification failure to `RepresentationClassification`; the value is serialized in `CandidatePlanningReport.failure` | `representation_classifier.rs:434`, `:371`, `:666-667`, `:677`; `closure_plan.rs:387`, `:468`; `categorical_egraph.rs:1846-1854`, `:160-177` |
| S19 (R1) | `CategoricalEGraphConfig::default()` sets `enabled: cfg!(feature = "categorical-egraph-pilot")`, and `CompilationSession::for_target` and `host_default` use that default; a pilot test asserts it. Default sessions are used by the external tests in `tests/foundation_source_boundary.rs` (186, 301, 317, 399, 432, 447) and `tools/tests/semantic_boundary/textual_source_probe.rs:75`, by the test-only `Linker::link` and `link_for_target`, and by `layout_translator::translate`. `--all-features` enables the pilot. Pilot unit tests also run the optimizer with a bare default config | `categorical_egraph.rs:50`; `pipeline.rs:53-59`, `:1056-1060`; `linker.rs:149`, `:160`; `layout_translator.rs:15`; `Cargo.toml:12-16`; bare `&CategoricalEGraphConfig::default()` at `categorical_egraph.rs:3108`, `:3226`, `:3233`, `:3284`, `:3307`, `:3328`, `:3589` and `categorical_egraph_benchmark.rs:1267` |
| S20 (R1) | A target-free `OperationalSemanticPolicy { resource_failures, traversal }` already exists, is always compiled, and has no consumer. `PrimitiveSemanticsIdentity` is a target-free `Copy` enum that today travels inside `SelectedTarget` | `operational_semantics.rs:117-121` (`git grep` finds no other use); module ungated at `compiler/mod.rs:45`; `target_layout.rs:110`, `:342-344` |
| S21 (R1) | Two targets that differ only in triple have equal layouts and *different* compact fingerprints, because `fingerprint_target` hashes the triple bytes and integrity re-checks that fingerprint. An existing pilot test asserts exactly this inequality | `target_layout.rs:248`, `:296-297`, `:506-527`; `categorical_egraph.rs:3192-3197` |

## 2. Association table (PROPOSED)

"Check" means validation only (X-5). "Retained owner" is the artifact that holds the
item after a successful `sign`.

| ID | Item | Issuer | Check at signing (validation only) | Retained owner after signing | SOURCE today | Missing |
|---|---|---|---|---|---|---|
| A1 | Audited subject: `UsageAuditedMonoCatProgram` and its `UsageAuditedProgramIdentity` | UL-C publication (ULA L834-847) | The input type admits only a sealed UL output. The identity recomputes from its complete canonical bytes; byte equality decides, and a digest is only an index | The signed artifact, which holds the UL artifact by move: no clone, rebuild or raw-parts access | Absent (S1) | The UL-C type and its identities (W1-UL) |
| A2 | Retained EA report: `EffectAuditedProgramIdentity` and the evidence manifest | EA-4-C finalization: V4 today; the V5 `Finalized` after C10 (X-6 to X-8) | The EA identity bound inside the UL subject (ULA L836) byte-equals the EA owner retained in the chain. Signing never reruns EA | Inside A1, unchanged | `publication.rs:308-351`; `pipeline.rs:171-178` | UL's EA binding; the C10 producer switch |
| A3 | Retained UL reports: usage evidence manifest, obligations, terminal discharge, loop-backedge usage plans, rule-schema and profile versions | UL-C (ULA L834-847) | Present and byte-equal to the identities bound in A1. Signing neither creates nor edits them. `UsageAuditReadinessReport` is a receipt, not identity (ULA L876-881) | Inside A1, carried unchanged to classification and onward under the X-4/N5 W1-NATIVE obligation-report contract | Absent | Everything (W1-UL); the X-4 report contract (W1-NATIVE) |
| B1 | Immutable session semantic policy: primitive semantics, resource-failure semantics, traversal contract, and evidence/rule policy where N4 classifies it as semantic | Selected by `CompilationSession` before any relying audit; every audit read passes through one target-free recording handle (D-G2b I-1); the publication retains that checked record (R6b) | For exactly the components actually consumed by relying audits, the session's complete canonical policy bytes equal the checked audit-time records. The recording handle establishes the complete consumed set; absence of any required record rejects. Signing verifies and **never supplies** (TARGET-PIPE-010 L1553) | Record: inside A1. Binding: a reference in the signing binding | No session component (S6); pilot-only config fields (S7); test-only key constructors (S8); no audit consumes a session (S9) | A session component; the record site (R6b names a ninth-authority binding for unchanged fixed policy; the V5 manifest has 8 authorities, S13; INFERENCE); resource and traversal values, coupled to X-1. R1: a target-free policy input to the audits at both `audit_effects` and `link_effect_audited`, keeping the `pipeline.rs:1820-1831` seal (S9, S20; decision D-G2). Until the record exists, **no `sign` succeeds** (§5B step 7) |
| C1 | Target: `SelectedTarget` and its `NativeTargetIdentity` canonical bytes | `SelectedTarget::new_with_execution_contract`, chosen by the session | `validate_integrity` passes. Every later comparison uses the `NativeTargetIdentity` canonical bytes, never `layout()` equality or `compact_fingerprint()` | The signing binding; inherited unchanged downstream, as today | `target_layout.rs:228-259`, `:291-316`; downstream field `representation_classifier.rs:440` | A signing-time check; a substitution check at the O0 boundary (matrix row 3) |
| C2 | Runtime: `RuntimeAbiIdentity` (`NativeJitBaselineV1`, `ThreadConfinedNonAtomicRcV1`, `SynchronousSameThread…V1`) | `RuntimeAbiIdentity::native_jit_baseline_v1` | Integrity holds, and the identity equals the baseline pinned by the contract (base contract L20-21; TARGET-RT-010 L2150 requires one named threading profile). R1: R6a/R7 (decision record L276-277) select this runtime for the first *evidence platform*; they are context, not the admission rule, and they do not pin the triple (G9) | Inside C1 | `runtime_contract.rs:48-55`, `:95-97` | W0-RT0 revalidation on the current subject; a signing-time check |
| C3 | Primitive: `PrimitiveSemanticsIdentity::CheckedDefaultExplicitIntegerFamiliesV2` | `current_profile()`, stored in `SelectedTarget` | The target's primitive identity equals the baseline pinned by the contract (base contract L22; R1: not an R6a/R7 pin) and, when a relying audit consumed it, the primitive policy recorded by the audits (B1). Baseline admission remains required independently. Signing never introduces it. Order: admission before policy comparison (§5B) | Inside C1 and B1 | `primitive_semantics.rs:141-144`; `target_layout.rs:214-226`; not in EA (S15). The optimizer constant `PRIMITIVE_SEMANTICS_VERSION = 2` (S12) is maintained separately from the enum | A correspondence record from the profile name to the EA-1 registry content (P-L5 E2) |
| D1 | Resource-failure policy: allocation-failure, recursion-limit and stack-limit observability (the "semantic resource-observation policy" of TARGET-MOD-005) | Part of B1 | As B1. Compiler admission budgets and operational limits are admission or provenance data, never signed identity (TARGET-MOD-005 L378, L382) | As B1 | S7, S8. X-1 treats recursion-guard exhaustion as an observation limitation unless an audited quota is selected (decision record L303-304) | As B1 |
| D2 | Applicable physical-policy versions | The compiler's versioned physical policies | Under O0: only the versions that classification and later physical phases apply, because no candidate costing runs. Signing records version identifiers and checks that each is supported. **It computes no plan** | The signing binding; classification verifies that it applies exactly these versions | Only optimizer-side constants exist (`optimizer_fingerprint.rs:21-23`). A search finds `REPRESENTATION_POLICY_VERSION` only there and in the pilot benchmark. The status convention already sits in the `RuntimeAbiIdentity` canonical bytes (`runtime_contract.rs:114-150`; INFERENCE) | A classification-owned version identity and its consumer check |

**Not signed (with reasons).**

| Item | Why it is not signed |
|---|---|
| Optimizer mode (O0 or search): today `CategoricalEGraphConfig.enabled`; R1: under D-G7b option B, a separate session mode component | Read by the O0 boundary, not by signing (amendment E5). R1: its default and the meaning of "search available" are pending G7 (S19; amendment design notes) |
| Floating-point policy, `PhysicalOptimizationProfile`, reassociation and fusion registries | They authorize transformation or costing, so they are search-only |
| `SaturationLimits`, time, memory, planning-cache mode | Execution provenance (TARGET-MOD-005 L382; TARGET-OPT-004 L2196) |
| `compact_fingerprint`, `PlanningSemanticContextFingerprint` | Index hint (S10) and search-only (S12) |
| `EffectAuditPreparationBudgets`, UL budgets, readiness counters | Admission policy or receipt (ULA L876-881) |

## 2A. Selected policy-recording boundary (D-G2a(i), D-G2b I-1)

The consumed set is captured **at audit time, by construction**. Each relying audit
receives policy only through one target-free recording handle. Before returning a
component value for use, that handle records its complete identity and value against
the audit's input/owner; inability to record refuses before use. Publication seals
that accumulated record. Neither signing nor a later scan reconstructs consumption
from the final artifact, the remaining records, or current session settings.

Completeness is an audit-producer invariant, not an inference from whichever records
survive. Direct policy reads outside the handle are prohibited. A negative control
must attempt such a read without recording it and require rejection at that boundary;
API/source seals cover bypasses, with a test-only corruption control for a missing
required record. An unrelated later rejection is insufficient. These controls are
specified, **NOT RUN**. Handle shape, record schema and accounting remain implementation
work; this selects no previously unspecified policy value.

Signing checks exactly the complete consumed set established by the audits. O0
Checker 2 checks exactly the components recorded in that signing binding. Target
integrity and baseline runtime/primitive admission are separate requirements even
when a component was not consumed by an audit.

Under the retained R-a planning route, EA's record is on the V5 manifest after the
owner-authorized C10/I3-E producer switch. Thus **no positive W1-TARGET or W1-O0 evidence
exists before C10 under R-a**, even with UL implemented. An unselected alternative
extends R-b: UL-C could bind both EA- and UL-consumed components through its retained
EA identity (ULA L836) and own policy record (L844), but only with authoritative proof
of actual EA consumption. Copying session settings afterwards cannot supply that proof.

## 3. Why the existing identities are not the association

| Existing identity | Binds | Does not bind |
|---|---|---|
| `DataLayoutIdentity` (`target_layout.rs:49-67`) | Layout | Triple, runtime, primitive, subject, policy |
| `TargetLayoutFingerprint` (compact; `:37-38`, `:346-348`) | Triple, layout, calling convention | Runtime and primitive (it collides; S11), subject, policy |
| `NativeTargetIdentity` (`:69-98`) | The complete target | Subject, recorded policy, physical versions |
| `PlanningSemanticContextFingerprint` (S12) | Compact target, optimizer constants, pilot policies | Subject. It exists only during search |
| EA program identity and manifest (S13) | The EA subject, target-independent by design | The policy name, the UL subject, the target |

INFERENCE: no existing record joins subject, verified policy, target and physical
versions. W1-TARGET must create that join as one checked binding inside `sign`. The
binding's parts already exist; the association itself does not.

## 4. Signing validates; it never plans (X-5)

| Current step (S4) | Disposition (PROPOSED) |
|---|---|
| Signature completeness and structure existence (`representation_classifier.rs:423-432`) | **Keep** as required validation |
| `ClosurePlanner::analyze`: storage class and stack slots (`:434`; `closure_plan.rs:480-512`) | **Move to classification.** Classification already performs `ClosurePlanner::finalize` (`representation_classifier.rs:923`). The successor `TargetSignedMonoCatProgram` has no `preliminary_closure_planning` field. R1: `analyze` runs inside the shared private payload function (`classify_validated_payload`, `:680-686`), so every classification entry plans exactly once |
| `analyze`'s only error, `MissingOwner` (S18) | R1, PROPOSED default (decision D-F2, Codex A, reversible): **moves with `analyze`.** An orphan closure constructor is then reported by classification as `ClassificationError::ClosurePlan(MissingOwner)` at stage `RepresentationClassification`, no longer at `TargetSigning`. Alternative: keep a separate non-planning owner-completeness check in signing (every `CatCurry`/`CatFix` node has an owning definition; no storage class, no slot), reported as `SignatureIncomplete`-class validation, which X-5 permits as "required validation" (decision record L263-264) |
| Pilot trial path `classify_optimizer_candidate` reuses `validate_signing_artifact` (`:660-678`) | Moves with the planning call, because the validation and the payload function are shared. R1 correction: **the W1-TARGET change therefore also changes `categorical-egraph-pilot` builds.** An orphan-constructor candidate's `CandidatePlanningFailure` changes from `SignatureValidation` to `RepresentationClassification` (S18), and that value is serialized in pilot reports. D-F2 records this change (PROPOSED default) or preserves the old attribution by mapping `ClosurePlan(MissingOwner)` to `CandidateClassificationFailure::Signing` in the trial path. W1-O0 needs no further change; the trial path stays W1-OPT scope |
| Regression-route signer (renamed under §5A, D-F1b) | R1: keeps only the signature and structure validation. INFERENCE: this is behaviour-preserving for every regression caller, because `analyze` is a pure function of a module that nothing mutates between signing and classification (review answer 1; S18). Its stage attribution of `MissingOwner` moves from `TargetSigning` to `RepresentationClassification` (`pipeline.rs:760-763`); no test at HEAD asserts `MissingOwner` at either stage (`git grep`) |

**Enforcement (R1; matrix row 1d).** X-5 permits signing to perform "required validation,
not a competing planner". Because `analyze` is fallible, it could be kept in signing as
"validation" with its result discarded. A source seal therefore covers `sign`'s body,
every private helper it calls, and its module: none names `ClosurePlanner`,
`PreliminaryClosurePlanning`, `ClosurePlanning`, `EnvironmentStorageClass`,
`FunctionFramePlan` or `closure_plan::`. PROPOSED placement (Codex A, reversible):
`sign` and `TargetSigningBinding` live in a dedicated signing module, so a module-wide seal
is meaningful. If `sign` stays in `representation_classifier.rs`, which legitimately plans,
the seal must enumerate `sign`'s body and each helper by exact name instead.

## 5. Typestate signature (PROPOSED)

Names are illustrative. The contract binds the relationships, not the identifiers.

```rust
// PROPOSED, W1-TARGET. No such Rust exists.
impl TargetSignedMonoCatProgram {
    pub(crate) fn sign(
        audited: UsageAuditedMonoCatProgram,
        session: &CompilationSession,
    ) -> Result<TargetSignedMonoCatProgram, TargetSigningFailure>;
}

pub struct TargetSigningFailure {
    error: TargetSigningError,
    retained: UsageAuditedMonoCatProgram, // unchanged predecessor; no successor published
}

pub struct TargetSignedMonoCatProgram {   // sealed: no Clone, raw parts or mutation API
    audited: UsageAuditedMonoCatProgram,  // A1 to A3, moved in and carried unchanged
    binding: TargetSigningBinding,        // C1 to C3, the B1 record reference, D2 versions
    // no PreliminaryClosurePlanning (X-5)
}
```

Rules:

1. Failure publishes nothing and returns the input unchanged, as
   `UsageLinearityAuditUnavailable { effect_audited }` does today (`pipeline.rs:291-294`;
   TARGET-PIPE-018 L1664).
2. Signing optimizer output stops being possible in the successor chain. R1: today's
   `validate(EGraphOptimizedMonoCatProgram)` (`pub`, S2) cannot construct the successor,
   whose field is a `UsageAuditedMonoCatProgram`, so "confined to the regression route"
   cannot mean keeping it as a constructor of the successor type. Its disposition is
   decision D-F1 (§5A): retire the reversed route, or confine it to distinct `cfg(test)`
   types and entries that can never construct a successor type. X-6/X-7/X-8 (decision
   record L245) select V5 as the primary input of the test-only backend-regression route at
   the C10 cutover, with a frozen, labelled V4 adapter and no production fallback. They keep
   that route past C10 but decide neither its retirement nor its coexistence with the
   successor types.
3. Production caller (R1, two phases). `lower_to_lir` can call `sign` only in the
   owner-authorized change that moves the `pipeline.rs:738` cutoff after W1-UL. TARGET-PIPE-011
   L1572 says that the O0 route does not reopen production, and AGENTS.md requires owner
   authorization for phase advancement.
   - **Phase A (until that change):** `sign` has no non-test caller. The existing cutoff seal
     (`pipeline.rs:1833-1855`, whose forbidden list at 1847-1855 names
     `TargetSignedMonoCatProgram`) stays byte-identical. A seal asserts the absence of
     non-test callers.
   - **Phase B (inside the authorized change):** a seal in the pattern of
     `pipeline.rs:1833-1855` asserts exactly one `sign` call, inside `lower_to_lir`, and no
     other non-test caller. The forbidden list at 1847-1855 is revised in the same change.
4. **Identity minting (Codex A choice; reversible).** R6b says not to mint recursively
   embedded policy identities without a consumer.
   - **S1 (default):** mint no new identity. The binding stores the UL identity bytes, the
     target canonical bytes, the policy-record reference and the version identifiers
     flat.
   - **S2:** mint a `TargetSignedProgramIdentity` only when a named consumer needs a stable
     byte key, for example a recipe or selected-result binding (spec L688).
5. Stages. `CompilerPipelineStage` currently orders `CategoricalOptimization` before
   `TargetSigning` (`pipeline.rs:261-262`). The successor order is `UsageLinearityAudit`,
   `TargetSigning`, the checked optimization boundary, then `RepresentationClassification`.
   `CompilerPipelineError::TargetSigning` displays "Semantic signature validation failed"
   (`pipeline.rs:299-300`). PROPOSED: "target signing failed", with the
   `TargetSigningFailure` as its source. R1: under the D-F2 default, `MissingOwner` is
   reported at `RepresentationClassification`, not `TargetSigning` (§4).

## 5A. Regression-route coexistence (R1; PROPOSED; decision D-F1)

**SOURCE.** S16 and S17. The successor reuses the name `TargetSignedMonoCatProgram`. Matrix
row 1b makes `RepresentationClassifier::classify` reject it, and R-D5 replaces the report
field of the four shared wrappers. The 23 `cfg(test)` sites in S16, and every
`BackendRegressionPipeline` user, still need a signed and classified artifact built from
optimizer output.

**Build-scope rule (applies to every draft in this set).** Every "does not compile" and
"unrepresentable" claim is a claim about the **non-test build, under every feature set**. In a `cfg(test)` build the
regression route's types exist, and the same claims hold only through the seals named
below. A claim that names no seal is not a test-build claim.

**Prohibited in every build:**

- a `cfg(test)` adapter that constructs, from optimizer output, the successor
  `TargetSignedMonoCatProgram`, `CertifiedOptimizedMonoCatProgram`, the O0 disposition
  record or a successor wrapper payload. It would make the regression route a second
  producer of the successor disposition;
- a second non-test classification entry for the regression type. It would stop
  `W1O0_FIREWALL_CLASSIFY_SIGNED_WITHOUT_BOUNDARY` from failing.

**Decision D-F1.** Codex A owns the design choice. Option (ii) of D-F1a also needs owner
acceptance where it removes existing regression coverage (OWNER DECISION).

| Sub-decision | Options | PROPOSED default (not selected) |
|---|---|---|
| D-F1a: the route at W1-TARGET/O0 | (i) **Coexist** under the distinct `cfg(test)` types and entries below. (ii) **Retire** the reversed route when W1-O0 lands (P-L5 proposal `c426689a…`, Part C). Delete `validate(EGraphOptimized…)`, `open_for_optimization` and `optimize_categorical_module_for_target`, and classify every regression test as UL-admitted (move it to the successor chain), physical-only (rebuild it at LIR level as `LOWER_LEVEL_TEST_ONLY`) or a NOT RUN retirement. X-8 neither excludes nor selects (ii) | (i). X-8 keeps the route past C10, and (ii) first needs a complete per-test reclassification |
| D-F1b: which type keeps the name | (i) The successor keeps `TargetSignedMonoCatProgram` (base contract L10; E2), and the regression type is renamed, for example `RegressionSignedMonoCatProgram` (12 `validate` sites, S16). (ii) The successor takes a new name, and today's type keeps its name, made `cfg(test)` and `pub(crate)` | (i). The public name then keeps the contract meaning |
| D-F1c: regression classification entry | `#[cfg(test)] pub(crate) fn classify_regression(RegressionSignedMonoCatProgram)`, sharing the private payload function. `classify` (`pub`) takes only `CertifiedOptimizedMonoCatProgram` (11 `classify` sites, S16) | As stated. The only alternative, a second non-test entry, is prohibited above |
| D-F1d: wrapper split (R-D5) | **WS-1:** the four wrappers keep one set of transitions and hold a private sealed carrier with a successor arm (the boundary's disposition record) and a `#[cfg(test)]` regression arm (`EGraphOptimizationReports`). **WS-2:** separate `cfg(test)` regression wrappers that duplicate `validate_lir`, `legalize` and `compile_jit`. **WS-3:** wrappers generic over a sealed report-carrier trait. In every option `LowerableMonoCatModule.optimization_reports` (S17) is part of the split, and no conversion between the arms exists. The pilot trial path also builds `LowerableMonoCatModule` in non-test pilot builds, with `CandidatePlanning` reports (S17; matrix 5a-ii). The split must therefore give it a pilot-gated trial arm, or keep trial products out of the successor carrier, with no conversion into the successor arm. W1-OPT completes that part | WS-1. A single set of downstream transitions keeps the gates identical for both routes |

**Seals required under D-F1a (i)** (all NOT RUN; patterns `pipeline.rs:1665-1898` and
`mono_cat_phase.rs:308-340`):

- **R1-S1.** The regression type, its `validate`, `classify_regression` and the regression
  carrier arm are each directly preceded by `#[cfg(test)]`.
- **R1-S2.** `CertifiedOptimizedMonoCatProgram` and the disposition record are constructed
  only by the boundary function. This includes the boundary module's own test module,
  because in-module test helpers have private access.
- **R1-S3.** No regression-route file (S16; `backend_regression/*`) names
  `TargetSignedMonoCatProgram::sign`, the boundary function,
  `CertifiedOptimizedMonoCatProgram` or the disposition record.
- **R1-S4.** The exact signature `pub fn classify(input: CertifiedOptimizedMonoCatProgram)
  -> Result<LowerableMonoCatModule, ClassificationError>` occurs once, and no other
  non-test entry classifies a signed type.
- **R1-S5.** The non-test field list of each successor wrapper names only the successor arm.
  This replaces the assertions at `pipeline.rs:1709` and `:1727`.

Under D-F1a (ii) the regression types disappear. R1-S2 and R1-S5 still apply, and R1-S1,
R1-S3 and R1-S4 reduce to "no such item exists".

## 5B. Check order at `sign` (R1; PROPOSED; Codex A, reversible; fixed before the signer tests)

Subject-only checks come first, so nothing inside an unverified subject is trusted. Target
admission precedes policy comparison, so a non-baseline primitive identity is an
execution-contract rejection, never a policy mismatch.

| Step | Check | First error |
|---|---|---|
| 1 | The UL identity recomputes from the subject's complete canonical bytes (A1) | `SubjectIdentityMismatch` |
| 2 | The EA identity bound in the verified subject equals the retained EA owner (A2) | `ForeignEffectAudit` |
| 3 | Retained EA and UL report bytes equal the identities the subject binds (A2, A3) | `StaleAuditReport { report }` |
| 4 | Kept signature and structure validation (§4) | `SignatureIncomplete` |
| 5 | `SelectedTarget::validate_integrity` (C1) | `TargetIntegrity` |
| 6 | Runtime and primitive identities equal the pinned baseline (C2, C3) | `ExecutionContractNotAdmitted` |
| 7 | The sealed audit-time recording handle supplies a complete record for each actually consumed component required by the relying audits (B1); missing required records reject | `SemanticPolicyUnrecorded` |
| 8 | Session policy bytes equal exactly the verified consumed-component record, including primitive semantics when consumed (B1, C3); baseline primitive admission was checked separately at step 6 | `SemanticPolicyMismatch` |
| 9 | Applicable physical-policy versions are supported (D2) | `PhysicalPolicyUnsupported` |

Consequences:

- **Row 1a (INFERENCE).** `ForeignEffectAudit` is reachable only if the retained EA owner lies
  outside the bytes that the UL identity covers. If W1-UL puts the EA owner's complete
  canonical bytes under the UL identity (ULA L836, L846-847), step 1 catches the splice
  first, and 1a merges into 4a. W1-UL decides which (G1); the signer review pins 1a after
  that.
- **Primitive identity.** A non-baseline session primitive identity fails at step 6
  (row 3c). `SemanticPolicyMismatch { primitive }` arises only when the session primitive
  identity is admitted and the record differs. That case is row 2a, with `cfg(test)` audits
  that record `SyntheticCheckedI64V1`.
- **G2.** While G2 is open, step 7 rejects every subject. No `sign` succeeds, and only
  rejections at steps 1-7 are testable (F5; matrix §1A).

The O0 order is in amendment E5: target substitution, then policy substitution, then the
mode check.

## 6. Error taxonomy (PROPOSED)

R1: rows follow the §5B check order; the "Step" column gives each variant's position.

| Step | Variant | Trigger | Row | Matrix row | Existing seed |
|---|---|---|---|---|---|
| — | *(compile time)* wrong phase entry | `sign` receives anything other than `UsageAuditedMonoCatProgram` | A1 | 1b | R1: a source seal on `sign`'s exact signature (pattern `pipeline.rs:1665-1898`). `sign` is `pub(crate)`, so an external compile_fail doctest fails on privacy for any argument. The `EA4C_FIREWALL_*` doctests (`pipeline.rs:117-164`) are visibility firewalls, not type firewalls |
| 1 | `SubjectIdentityMismatch` | The UL identity does not recompute from its canonical bytes. R1: this includes a stored digest equal to the recomputed digest over unequal canonical bytes, forged with an in-module `cfg(test)` hook (pattern `runtime_contract.rs:108-111`, which corrupts canonical bytes and keeps the stored fingerprint); no genuine collision is constructed or claimed | A1 | 4a | New |
| 2 | `ForeignEffectAudit` | The EA identity bound by UL differs from the retained EA owner. Reachable only when the owner lies outside the UL identity's byte coverage (§5B) | A2 | 1a | New |
| 3 | `StaleAuditReport { report }` | Retained EA or UL report bytes differ from the identity the subject binds | A2, A3 | 4b | In-module mutation pattern (`mono_cat_phase.rs:252-306`) |
| 4 | `SignatureIncomplete(ClassificationError)` | Existing `MissingSignature` / `MissingStructure` | Kept validation | — | `representation_classifier.rs:423-432`; `errors.rs:138-142` |
| 5 | `TargetIntegrity(LayoutError)` | `SelectedTarget::validate_integrity` fails | C1 | 3d | `target_layout.rs:291-316`; `runtime_contract.rs:108-111`. R1: needs a new `cfg(test)` corruption hook on `SelectedTarget` (matrix 3d) |
| 6 | `ExecutionContractNotAdmitted { runtime, primitive }` | The runtime ABI or primitive identity is not the baseline pinned by the contract (base contract L20-22; TARGET-RT-010 L2150). R1 re-citation: R6a/R7 are evidence-platform context only | C2, C3 | 3c | `RuntimeAbiIdentity::synthetic_mismatch` (`runtime_contract.rs:99-106`); `SyntheticCheckedI64V1` (`primitive_semantics.rs:137-138`) |
| 7 | `SemanticPolicyUnrecorded { component }` | The subject has no record for a component that signing must verify | B1 | 2c | New. No successor policy-record producer exists today (S7 to S9). Missing a required consumed component rejects; unconsumed resource/traversal components are not made mandatory by this row. G2 still blocks positive successor signing (F5) |
| 8 | `SemanticPolicyMismatch { component }` | Coherent substitution: the session policy differs from the recorded policy. This includes an admitted target primitive identity (step 6 passed) that differs from the recorded primitive policy | B1, C3 | 2a | New |
| 9 | `PhysicalPolicyUnsupported { policy, version }` | An applicable physical-policy version is unknown | D2 | — | New |
| — | Receipt only: `Interrupted` | An operational stop. It is not a semantic rejection (TARGET-PIPE-018) | — | — | — |

## 7. Insertion text for `CERTIFIED_OPTIMIZER_PHASE_CONTRACT.md`

Replaces L16-25. L27-28 ("Layout equality never permits target substitution…") are kept
unchanged. The selected application mode is M1: a separate successor draft, with the predecessor bytes unchanged (`ORIGINAL_RETAINED_AMENDMENT_DRAFT.md` §1).

**Current L16-25**

````text
Target signing binds exactly once:

```text
SelectedTarget identity
NativeJitBaselineV1 RuntimeAbiIdentity
ThreadConfinedNonAtomicRcV1 ThreadingProfile
CheckedDefaultExplicitIntegerFamiliesV2 PrimitiveSemanticsId
resource-failure policy
physical-policy versions required by candidate costing
```
````

**Proposed replacement**

```markdown
## Target-signing association

Target signing consumes exactly one sealed `UsageAuditedMonoCatProgram` and the
compilation's immutable `CompilationSession`. It validates and binds exactly once.
It does not plan, optimize, classify or introduce semantic policy. It publishes one
`TargetSignedMonoCatProgram` or fails without a successor, leaving its input unchanged.

| Association | Issuer | Signing check | Retained owner |
|---|---|---|---|
| Audited subject and `UsageAuditedProgramIdentity` | UsageLinearityAudit | Sealed audit output only; the identity recomputes from complete canonical bytes | Signed artifact, by move |
| Retained EffectAudit identity and evidence manifest | EffectAudit finalization | Byte-equal to the EffectAudit identity bound by the audited subject | Audited subject, unchanged |
| Retained usage evidence manifest and obligation reports | UsageLinearityAudit | Present and byte-equal to the identities bound by the audited subject | Audited subject, unchanged, through classification |
| Semantic policy: primitive semantics, resource-failure semantics, traversal contract and other policy classified as semantic | Selected by the session before the first relying audit; consumed components recorded by one target-free handle at audit time and sealed by publication | Exactly the complete audit-consumed set is checked byte for byte; a missing required record rejects, and consumption is never reconstructed afterwards | Record in the audited subject; reference in the signing binding |
| Target `NativeTargetIdentity`: layout, triple, calling convention, `NativeJitBaselineV1` runtime ABI with `ThreadConfinedNonAtomicRcV1`, `CheckedDefaultExplicitIntegerFamiliesV2` primitives | Session `SelectedTarget` | Integrity and baseline runtime/primitive admission; equality to recorded semantic components where the audit consumed them | Signing binding; inherited unchanged downstream |
| Applicable physical-policy versions | Versioned compiler physical policy | Every version consumed by classification and later physical phases is supported; under search, also every version that candidate costing requires | Signing binding; classification verifies that it applies these versions |

Signing runs no closure, storage or layout planning. Authoritative physical planning
belongs to representation classification. Optimizer settings, budgets, timeouts,
caches, compact fingerprints and readiness counters are not signed identity. Identity
and policy comparisons use complete canonical bytes; equal digests are an index only.
Checks that depend only on the audited subject precede checks against the session, and
target admission precedes policy comparison, so each rejection has one deterministic
first error.
```

R1: the last sentence of the replacement is new (F9). The enumerated order is §5B, a
reversible design choice, not contract text. In the target row, "the selected baseline"
became "the identities named in this row" (F10a). The pins come from this contract's own
L20-22 and TARGET-RT-010, not from the R6a/R7 evidence-platform selection.

## 8. Choices left open

| Item | Owner | Note |
|---|---|---|
| Identity minting, S1 or S2 (§5 rule 4) | Codex A (reversible) | S1 is the default |
| Whether signing rejects a triple other than the R6a evidence platform (Windows x64 GNU) | Codex A or owner | R6a selects an evidence platform. No pinned-target record exists in `src/` (no `windows-gnu` triple outside `codegen/mod.rs:130-134`). INFERENCE: this is an evidence-scope rule, not a signing rule. R1: the runtime and primitive pins rest on base contract L20-22 and TARGET-RT-010, not on R6a/R7, so they do not imply a triple pin |
| B1 record schema/handle completeness and values of actually consumed policy components (G2) | Component scope selected: D-G2a(i); input selected: D-G2b I-1. Unspecified values remain owner decisions; record placement remains Codex A work | `sign` needs the checked complete audit-time record and selected values for every actually consumed component. Unconsumed resource/traversal values are not prerequisites. A missing required record rejects with `SemanticPolicyUnrecorded`; signing must not supply it. R1 (F5): **G2 gates every successful `sign`, and under R-a this includes the C10 producer dependency for all positive W1-TARGET/O0 evidence** (matrix §1A). Decision D-G2 (component scope, target-free audit policy input, record site) is in `STOPS_AND_GAPS.md` |
| D2 classification-owned version identity | Codex A | Do not mint it before its consumer check exists |
| R1: D-F1, regression-route coexistence (§5A) | Codex A; owner acceptance for retirement | PROPOSED default: coexist, rename the regression type, add `classify_regression`, wrapper split WS-1 |
| R1: D-F2, `MissingOwner` destination and pilot attribution (§4) | Codex A (reversible) | PROPOSED default: moves to classification; record the pilot attribution change |
| R1: check order at `sign` (§5B) and at O0 (amendment E5) | Codex A (reversible) | Must be fixed before the signer and O0 tests are written; each matrix row pins its first error under it |
| R1: rule 3 seal phases (§5) | Owner authorization for the cutoff reopening | Phase B is installed only inside the owner-authorized change that moves `pipeline.rs:738` |
| R1: dedicated signing module (§4 enforcement) | Codex A (reversible) | PROPOSED, so that the X-5 seal can be module-wide |
