# W1-O0: checked OriginalRetained amendment (DRAFT R1)

> Applied draft integration, 2026-10-01. Original reviewed R1 files are preserved
> outside the repository. [README](README.md) records selected decisions, provenance
> and remaining stops. All proposed successor tests remain **NOT RUN**. This file
> grants no installation, production-cutoff reopening or implementation authority.

| Field | Value |
|---|---|
| Status | **APPLIED DRAFT R1; not installed.** PROPOSED replacement and insertion text. Only the design decisions listed in README.md are selected; this draft installs no compiler contract or phase |
| Revision | R1 of `f9b1c2ab…`, answering Claude B's review (`REVIEW.md` `086c681f…`; `FINDINGS_DISPOSITION.md`). Changed: §1 (M2 owner), E4, E6 and E8 cells, the E5 Checker and Refusal paragraphs, the E5 design notes (new D-G7 decision), the §4 topology row and INFERENCE, R-D3, R-D5 and R-D6, and §5 (D09 status). Every clause marked **PENDING G7** stays pending until D-G7a and D-G7b are decided. R1 received the independent delta review `65ca4793…`; see README.md for this integration |
| Work order | `NEXT_INCREMENT_PLAN.md`, addition (b), L153 and L156-163 |
| Decision | NATIVE-N1 (decision record L268-269): "preserve OriginalRetained without speculative optimizer construction; specify the amendment before W1-O0" |
| First consumer | The W1-O0 publisher, after signing; then representation classification |
| Base text | `docs/compiler/CERTIFIED_OPTIMIZER_PHASE_CONTRACT.md`, SHA-256 `5b83dc46…`, 100 lines. The live file equals HEAD `6e6b22a` and `9d0298f`. Rust citations are byte-identical at both commits (see `RELIED_FILES.txt`) |
| Target text relied on | TARGET-PIPE-011 (spec L1557-1572); TARGET-PIPE-018 (L1649-1664); TARGET-OPT-001 (L2158); TARGET-CONF-004 (L2350-2352); anti-pattern row L3150 |
| Predecessor drafts | P-L5 `D09_ORIGINALRETAINED_SUCCESSOR.md` (`4d4b2bce…`) and lane L5 §2.4 (`f08ff9e6…`). This draft supersedes neither file. It narrows them to the selected NATIVE-N1 scope and to the live source |

## 1. Application mode (M1: Codex A choice; M2: OWNER DECISION)

D09 (`LOOM_DERIVED_CONTRACT_DISPOSITIONS_v0.4.0-draft.5.tsv` row 10) and the adoption record
(`LOOM_OWNER_ADOPTION_RECORD_v0.4.0-draft.5.md` L193) require a separately identified
successor version and say that hash-bound predecessor bytes stay identical. The base hash
`5b83dc46…` is bound by:

- disposition rows 9 and 10;
- `LOOM_OWNER_ADOPTION_RECORD_v0.4.0-draft.5.md:390`;
- `LOOM_DERIVED_CONTRACT_IMPACT_v0.4.0-draft.{3,4,5}.md:60`;
- `docs/spec/drafts/specification-suite/baseline-source-inventory.json:176`.

| Mode | What it means |
|---|---|
| **M1 (selected)** | A successor revision file holds the predecessor text with edits E1 to E10 below. The predecessor stays byte-identical, and the successor is routed through the v0.5 applicability crosswalk |
| M2 | An in-place edit. It needs an explicit version or migration decision and re-binding of every dependent listed above. R1: that decision is not Codex A's. Adoption record L193 says "An in-place historical edit requires an explicit version/migration decision and re-binding every dependent authority; no such edit is authorized here." M2 therefore needs a named OWNER DECISION; only M1 is within Codex A's reach |

M1 is selected by the owner-approved integration. M2 is not authorized. This creates a separately identified draft; routing and adoption through the v0.5 applicability crosswalk remain future work. The base contract stays byte-identical.

## 2. Side-by-side edits

Lines refer to the current base file.

| Edit | Current text (lines) | Proposed text |
|---|---|---|
| E1 | L3: "Status: Wave 1 implementation contract derived from Loom target v0.3.2 and roadmap v0.2.2." | Append: "Successor revision r1 (PROPOSED) adds the target-signing association, the checked retained-original alternative and the transition/rejection matrix from TARGET-PIPE-010, -011 and -018 of target v0.5.0-review.2. Clauses not changed here keep their predecessor meaning." |
| E2 | L7-14: `UsageAuditedMonoCatProgram -> TargetSigning` / `TargetSignedMonoCatProgram -> MainCertifiedOptimizer` / `CertifiedOptimizedMonoCatProgram -> RepresentationClassifier` | Insert a checked optimization boundary between signing and classification, with two routes: O0 (`OriginalRetained`, which consumes the signed input with no search) and search (`MainCertifiedOptimizer`, W1-OPT only). `CertifiedOptimizedMonoCatProgram` becomes a sealed disposition with two alternatives. Exact block below the table |
| E3 | L16-25: the "Target signing binds exactly once" list | Replaced by the association section in `TARGET_SIGNING_ASSOCIATION_DRAFT.md` §7. L27-28 are kept |
| E4 | L48-50: "The main bounded optimizer consumes only the exact target-signed audited artifact. Candidate construction is transactional and deterministic under iteration, node, growth, time, and memory budgets." | "The main bounded optimizer runs only when the session selects search. It consumes only the exact target-signed audited artifact. Candidate construction is transactional and deterministic under iteration, node, growth, time, and memory budgets. When the session selects O0, the boundary takes the retained-original alternative and constructs no optimizer state." The budget list is not changed here; D09's split of charged exhaustion from interruption stays W1-OPT work. R1: the retained sentence still names time and memory among the deterministic budgets, which TARGET-OPT-004 L2196 classes as operational. That conflict belongs to the open W1-OPT part of D09 (§5) and is not resolved by r1 |
| E5 | *(new; inserted after L69, that is, after the E6 text)* | The "Retained original (O0)" section, §3 below |
| E6 | L67-69: "Target-bound costing may invoke the real representation/ownership planner on a private candidate clone. Trial artifacts never mint a production phase proof. Only the selected validated candidate becomes `CertifiedOptimizedMonoCatProgram`." | "Target-bound costing may invoke the real representation/ownership planner on a private candidate clone. Trial artifacts never mint a production phase proof. `CertifiedOptimizedMonoCatProgram` is a sealed checked disposition with exactly two alternatives. `Transformed` holds the selected validated candidate together with its valid current reports and preservation evidence (TARGET-PIPE-011); no other candidate becomes `Transformed`. `OriginalRetained` holds the consumed target-signed input itself, as specified under Retained original (O0). No other value becomes `CertifiedOptimizedMonoCatProgram`, including a trial artifact, a test-only regression artifact and a pass-through rebuilt from a phase before signing." R1: the `Transformed` sentence is reworded so that "only" cannot be read as excluding the reports and preservation evidence that TARGET-PIPE-011 L1563 requires (F12b). "A test-only regression artifact" was added for F1 |
| E7 | L73: "Representation classification consumes only certified optimized authority." | "Representation classification consumes only certified optimized authority, of either alternative. It applies identical checks to both, and it never branches on the disposition kind or reason to skip, weaken or cache-bypass a check." |
| E8 | L86-89: "Reject … stale audit reports, incomplete affected-record sets, invalid certificates, branch-refinement escape, and trial proof-state publication." | Keep the sentence and add: "At the optimization boundary, also reject: construction of a retained original outside the boundary or from anything but the consumed signed input; transformation evidence attached to a retained original; an O0 run that initializes search state; a target or semantic policy different from the signing binding; and a search request answered by retention when search is unavailable." `TRANSITION_REJECTION_MATRIX_DRAFT.md` §3 gives the same content as a table. Use one form, not both. R1: the final clause, from "a search request answered by retention", is **PENDING G7** (D-G7a, D-G7b; design notes below) |
| E9 | L91-94: "…equal-layout distinct target rejection, deterministic disabled pass-through, and unchanged interpreter/JIT results…" | Replace "deterministic disabled pass-through" with "checked retained original under O0 (no optimizer state is initialized, and downstream identity does not depend on the retention reason)" |
| E10 | L98-100: "The optimizer runs after all semantic audits and exact target signing; every selected change has current audit authority; classification consumes only that result; and no pre-audit transformation can alter the operational skeleton." | "The optimization boundary runs after all semantic audits and exact target signing. It publishes either the checked retained original of the exact signed input or a transformed candidate in which every selected change has current audit authority. Classification consumes only that result, and no pre-audit transformation can alter the operational skeleton." |

**E2, exact proposed block** (replaces L7-14):

```text
UsageAuditedMonoCatProgram
  -> TargetSigning
TargetSignedMonoCatProgram
  -> checked optimization boundary
       O0:     OriginalRetained (consumes the signed input; no search)
       search: MainCertifiedOptimizer (W1-OPT only)
CertifiedOptimizedMonoCatProgram   (sealed disposition: OriginalRetained | Transformed)
  -> RepresentationClassifier
```

## 3. Inserted section E5 (exact text)

```markdown
## Retained original (O0)

`OriginalRetained` is the consuming no-transformation alternative of the
optimization boundary. It is not an optimizer result and claims no rewrite.

**Input and custody.** The boundary consumes exactly one `TargetSignedMonoCatProgram`
and reads the optimizer mode from the compilation's `CompilationSession`. On success it moves
that input, unchanged, into the `OriginalRetained` alternative of
`CertifiedOptimizedMonoCatProgram`. It rebuilds, re-derives and replaces no field:
not the module, the structures, the callable topology, the retained EffectAudit and
UsageLinearity reports, or the signing binding. The audited authority it publishes
is exactly the authority that signing accepted.

**Checker.** Before publishing, the boundary establishes only these facts, in this
order, and reports the first that fails:

1. the session target's `NativeTargetIdentity` canonical bytes equal those in the
   signing binding (equal layouts or equal compact fingerprints are not enough);
2. the session's complete canonical policy bytes equal exactly the consumed components
   recorded in the signing binding; signing already established the completeness of
   that audit-time record. O0 neither adds unconsumed components nor fills omissions
   from session settings;
3. the session selects O0.

A difference in a semantic-policy component that is also part of the target identity
(primitive semantics) is reported as target substitution.

**Prohibited under O0.** The boundary constructs no e-graph or saturation state, no
candidate or clone of the module, no planning cache, no physical costing or costing
profile, no planning-context or candidate fingerprint, no representation, ownership
or lowering trial, and no trial report. It mints no optimization-completion,
candidate-validation, preservation or correspondence certificate. An implementation
that initializes any of these under O0 violates this contract, even when its output
bytes are identical.

**Refusal.** A failed check rejects without a successor and returns the signed input
unchanged. Target substitution and policy substitution are distinct errors.
*(PENDING G7)* A search request that cannot be served is refused; it is never reported
as `Disabled`. Search is available only in a build that contains the certified search
route of this contract; the `categorical-egraph-pilot` feature alone does not make it
available.

**Disposition report.** The deterministic semantic report records the disposition
`OriginalRetained`, its reason, and the signing binding it retained. It has no field
for a candidate, a transformation or preservation certificate, correspondence
evidence, a changed-record set or an optimizer fingerprint. Elapsed time and other run
data belong to the execution receipt. Downstream artifact identity does not depend on
the reason.

**Reasons.** `Disabled` means the session selected O0; it is the only reason W1-O0
publishes. `NoAcceptedImprovement` and `InterruptedWithValidRetainedInput` exist only
on the search route. Search may retain the original only while it still owns the
consumed input safely; no API reconstructs a lost predecessor.

**Same gates.** The retained original passes exactly the same classification,
ownership, SSA, LIR validation, cleanup, legalization and backend gates as a
transformed result. It is never evidence for an applied transformation, for the
search route or for the Certified Optimizer Demonstration.
```

Design notes on E5 (not contract text):

- **Why the boundary takes a session.** The session is where the optimizer mode lives:
  today `CategoricalEGraphConfig.enabled` (`categorical_egraph.rs:12-13`); under D-G7b
  option B, a separate successor mode component. Taking the session also gives target and
  policy substitution one named post-signing boundary. The alternative is to pass only a
  mode token. The target and policy checks (Checker 1 and 2) would then have no stage,
  because classification takes no session (`representation_classifier.rs:641-658`).
  Either works; this draft keeps the session. (Codex A choice; reversible.)
- **Check order (R1; F9; Codex A, reversible).** Binding integrity comes before request
  handling. A session that does not belong to the artifact is reported as a substitution,
  never as an unavailable search, and the pending G7 decision cannot mask a substitution.
  A primitive change alters both the target and the policy bytes and reports target
  substitution, so matrix row 2b uses a verified non-primitive component. If none exists, row 2b is explicitly N/A with that reason and reactivates at the first qualifying component; it never counts as a pass. The signing order is
  association §5B.
- **No re-validation of the subject.** Custody of the sealed signed artifact, moved and
  never cloned, carries the "unchanged audited authority" claim. Recomputing UL
  identities here would repeat work that signing already did. (INFERENCE)
- **The `Disabled` refusal clause** answers a live seam. In a build without the pilot
  feature, a session with `enabled: true` silently yields `DisabledPassThrough`
  (`categorical_egraph.rs:542-550`, `:570-579`; the default is
  `enabled: cfg!(feature = "categorical-egraph-pilot")` at `:50`).
- **R1 (F4): the same default has a consequence in pilot builds.** SOURCE: because
  `enabled` defaults to `cfg!(feature = "categorical-egraph-pilot")`,
  `CompilationSession::host_default()` and `for_target()` request search in every pilot or
  `--all-features` build (`pipeline.rs:53-59`; pilot test `:1056-1060`; association S19).
  INFERENCE: under W1-O0 no certified search route exists (that is W1-OPT), so a fail-closed
  refusal would refuse every default-session successor compilation in those builds. The
  external tests `tests/foundation_source_boundary.rs` and
  `tools/tests/semantic_boundary/textual_source_probe.rs` would reach it once production
  publishes LIR. The refusal itself is spec-supported. TARGET-PIPE-011 L1566 lists exactly
  three retention reasons, and L1547 says that "unsupported executable requests must fail
  explicitly". What remains open is availability and defaults, so the refusal clauses in
  E5, E8, R-D6, matrix row 6c and matrix §3 are **PENDING G7** until D-G7a and D-G7b are
  decided.

**Decision D-G7 (R1; owner: Codex A, with G7; not selected here).**

| Sub-decision | Options | PROPOSED default |
|---|---|---|
| D-G7a: what "search available" means | (1) The build contains the W1-OPT certified search route, the `MainCertifiedOptimizer` that consumes `TargetSignedMonoCatProgram`, independent of `categorical-egraph-pilot`. No build has it before W1-OPT, pilot builds included. (2) Available whenever the pilot feature is enabled. Not proposed: the pilot consumes pre-audit `CallableMaterializedMonoCatProgram` input (§4) and would become a second producer, contrary to R-D1, R-D2 and E6 | (1) |
| D-G7b: what a default session requests | (A) `CategoricalEGraphConfig::default()` sets `enabled: false` in every build until W1-OPT. Pilot tests that rely on the default enabling search then set it explicitly: `pipeline.rs:1056-1060`, the bare-default sites in association S19, and every `..CategoricalEGraphConfig::default()` site that does not set `enabled` (not enumerated in R1). This changes regression-route and pilot behavior. (B) The successor boundary reads a separate session optimization-mode component that defaults to O0 in every build, while `CategoricalEGraphConfig.enabled` keeps governing only the test-only regression route and the pilot. Regression and pilot tests are untouched, but the session gains a component (S6; typestate L46-48 note). (C) Keep the defaults. Default sessions refuse with `SearchUnavailable` in pilot and `--all-features` builds until W1-OPT, and callers build an explicit O0 session. Fail-closed, but `host_default()` and `for_target()` become unusable for successor compilation in those builds (S19 users). (D) Retain under an unavailable search request. Excluded: TARGET-PIPE-011 L1566, L1547 and R-D6 | (B), because it decouples successor availability from the flag that the regression route and the pilot unit tests consume |

## 4. Relation to `EGraphOptimizationDisposition`

**SOURCE.** The current pass-through:

| Fact | Citation |
|---|---|
| `EGraphOptimizationDisposition { DisabledPassThrough, Executed, CandidatePlanning }` | `categorical_egraph.rs:317-324` |
| The disabled branch is inside `#[cfg(test)] optimize_categorical_module_for_target` and consumes a `CallableMaterializedMonoCatProgram`. That is before EffectAudit, UsageLinearity and signing | `:532-550`; `mono_cat_phase.rs:242-248` |
| It recomputes and **overwrites** `module.callable_topology`. R1: the overwrite is byte-equal by construction, because `verify_topology_preserved` rejects any fingerprint or canonical-byte change before returning the reconstruction | `categorical_egraph.rs:518-530` (528), called at `:543`; `callable_materialization.rs:402-416` |
| It mints the same `OptimizationCompletionCertificate` that the executed path mints, through `EGraphOptimizedMonoCatProgram::complete`, and then `MonoCatArtifact::after_optimization` | `categorical_egraph.rs:451-466` (461); calls at `:544`, `:562`, `:573`; `mono_cat_phase.rs:28-34` |
| Its report carries a disposition tag and an empty function map, with no subject identity, audit binding or policy binding | `categorical_egraph.rs:504-516`, `:307-315` |
| The pass-through output is then signed (signing after "optimization") | `pipeline.rs:753-761`; `representation_classifier.rs:368-378` |
| Downstream wrappers carry `EGraphOptimizationReports`, and a source seal requires that field | `pipeline.rs:354-357`, `:395-398`, `:481-484`, `:598-601`; seal `:1708-1709`, `:1726-1727` |
| `DisabledPassThrough` is asserted only by regression-route or optimizer-unit tests | `pipeline.rs:1048-1049`, `:1082-1083`, `:1237-1238`, `:1265-1266`; `lir_golden.rs:259-260`; `characterization.rs:51-52`, `:63-64`; `native_jit.rs:739-740`; `categorical_egraph.rs:3211-3212` |
| No `CertifiedOptimized*`, `OriginalRetained` or `CheckedOptimized` symbol exists in `src/` | `src/` search, this pass |

INFERENCE: the pass-through has the wrong input, the wrong order and no audited
authority, and its certificate does not distinguish "disabled" from "executed". It is
therefore not the selected OriginalRetained contract. R1 (F12a): the decisive
differences are the input phase (pre-EffectAudit and pre-UL) and the shared optimizer
certificate. The topology re-derivation is only a custody difference, since its bytes
are equal by construction.

**PROPOSED rules for the relation.**

| Rule | Content |
|---|---|
| R-D1 | `OriginalRetained` is not a value of `EGraphOptimizationDisposition`. Neither `disabled_optimization` nor `optimize_categorical_module_for_target` produces it |
| R-D2 | `OptimizationCompletionCertificate`, or any other capability minted inside the e-graph module, never authorizes a retained original. The retained-original capability is minted only inside the boundary function that consumes a `TargetSignedMonoCatProgram` |
| R-D3 | `DisabledPassThrough` stays a regression-route label for as long as the reversed route exists. R1 re-citation (F10b): D09 (dispositions TSV row 10; `execution_surface` `LOWER_LEVEL_TEST_ONLY`; source `pipeline.rs:741-762`) is the disposition for this route. D10 (row 11) is interpreter routing status; it is cited only for its next_action "label regression evidence lower-level" (source `pipeline.rs:724-762`). The route's lifetime is decision D-F1a (association §5A). X-8 selects its post-C10 predecessor, not its retirement. Tests that assert `DisabledPassThrough` are not W1-O0 evidence and are not renamed into such evidence |
| R-D4 | `CandidatePlanning` never crosses the boundary. `Executed` belongs to the search route (W1-OPT) and still needs D08's correspondence amendment |
| R-D5 | The successor wrappers carry the boundary's disposition record, bound to the retained subject, in place of the detached `EGraphOptimizationReports`. The seal at `pipeline.rs:1708-1709` and `:1726-1727` changes with W1-O0 (N5 typestate successor). R1 (F1): the production and regression drivers share these four wrappers, and `LowerableMonoCatModule` also carries the reports (association S17). How the regression route keeps its reports is decision D-F1d; WS-1, a sealed carrier with a `cfg(test)` regression arm, is the PROPOSED default. In no option does the regression arm convert into the successor arm (seals R1-S2, R1-S5) |
| R-D6 | *(PENDING G7)* "Search requested but unavailable" is refused. It is never mapped to `OriginalRetained(Disabled)`; see the seam in §3. R1: the refusal is spec-supported; its availability definition and defaults are D-G7a and D-G7b |

## 5. What this amendment does not decide

- **D08:** the correspondence and audit-validity rule for `Transformed` (W1-OPT).
- **D09 for search:** the budget split of charged exhaustion versus interruption, and
  whether `NoAcceptedImprovement` records a budget identity (P-L5 N1-a and N1-b). Neither
  is needed for W1-O0, whose only reason is `Disabled`.
- **R1 (F11): D09 status after r1.** This is an interpretation that Codex A or the owner
  must accept; r1 does not establish it. SOURCE: D09 (dispositions TSV row 10) names two
  blocked consumers, W1-O0 and W1-OPT. Its next_action asks to "Separate charged exhaustion
  from interruption, restrict checks to available predecessor authority, and define
  checked OriginalRetained without fictitious transformation evidence". Its review_state
  is `PROPOSED_FOR_OWNER_REVIEW`. PROPOSED reading: r1 addresses only D09's W1-O0 part. It
  defines checked OriginalRetained without fictitious transformation evidence (E5, E6),
  and it restricts the O0 checker to the predecessor authority actually available, the
  signing binding (E5 Checker). The split of charged exhaustion from interruption is not
  done: E4 keeps the time and memory budgets of L48-50. **D09 therefore stays open for
  W1-OPT after r1 lands.** r1 changes neither D09's row nor its review_state, and it must
  not be cited as closing D09.
- **The semantic-policy record and its values** (R6b values; X-1). Checker 2 (policy
  substitution) depends on the record that signing verified. R1 (F5): because signing
  rejects every subject until the record exists (association §5B step 7), no positive W1-TARGET/O0 evidence can pass before G2 closes; under R-a this includes C10 (matrix §1A). D-G2a(i) selects the actual consumed set, recorded at audit time through D-G2b I-1, not unconsumed policy values.
- **The N5 typestate successor**, including how the O0 record is carried through LIR. See
  `TYPESTATE_DOC_CORRECTIONS.md`.
