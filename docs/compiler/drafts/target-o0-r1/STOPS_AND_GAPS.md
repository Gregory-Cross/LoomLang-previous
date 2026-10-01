# Stops and gaps: Claude A target/O0 drafts (R1)

> Applied draft integration, 2026-10-01. Original reviewed R1 files are preserved
> outside the repository. [README](README.md) records selected decisions, provenance
> and remaining stops. All proposed successor tests remain **NOT RUN**. This file
> grants no installation, production-cutoff reopening or implementation authority.

R1 of `85644fcc…`, answering Claude B's review (`REVIEW.md` `086c681f…`). Per-finding
dispositions are in `FINDINGS_DISPOSITION.md`. R1 changes G2, G5, G6, G7, G8, G9 and G11,
adds G12 to G14 and a decision register, and updates the stops and the "Not verified" list.

## Stops

- **No hard stop.** Every controlling input is present and hash-checked:
  - the work order `995a6afc…` equals its `VERIFICATION.json` deliverable;
  - the decision record `7a1a74f5…` equals `INPUT_BINDINGS.json`;
  - the contract, the typestate document and the spec are live-equal at both commits.
- **HEAD moved during the original pass.** Another agent committed `6e6b22a` ("Checkpoint
  bounded A0 and N1 repairs") on top of `9d0298f`. Every relied range is byte-identical
  at both commits (`RELIED_FILES.txt`), so the drafts were re-bound rather than stopped.
  This worker made no Git change.
- **R1 binding.** HEAD is still `6e6b22a`. Every relied file, including the R1 additions,
  equals its HEAD blob and is outside Codex A's dirty C2 paths (R1 `RELIED_FILES.txt`).
  The C2 work was neither read as authority nor touched.
- **Consumer stops (unchanged by these drafts).**
  - W1-TARGET cannot be implemented before W1-UL publishes `UsageAuditedMonoCatProgram`
    and the R6b policy record exists. Under R-a this includes the owner-authorized
    C10/I3-E V5 EA producer switch; no positive TARGET/O0 evidence precedes it.
  - W1-O0 cannot be implemented before W1-TARGET.
  - Nothing here opens the `pipeline.rs:738` cutoff.
- **R1 consumer stops (new).**
  - **G2 blocks every successful `sign` (F5).** No positive W1-TARGET or W1-O0 evidence
    can pass before the R6b record and a target-free audit policy input exist. The blocked
    rows are in matrix §1A.
  - **Rule 3, Phase B (F12e).** The seal that names `lower_to_lir` as `sign`'s only
    production caller can be installed only inside the owner-authorized change that moves
    the cutoff. Until then, the existing seal at `pipeline.rs:1833-1855` stays
    byte-identical.
  - **Pending G7 (F4).** The refusal clauses in amendment E5, E8 and R-D6, matrix row 6c
    and matrix §3 are not to be applied as final contract text before D-G7a and D-G7b are
    decided.
- **Review provenance.** Independent delta review `65ca4793…` cleared all 12 original findings with no new Medium-or-higher finding. This applied copy incorporates the approved choices and N1–N5; README.md distinguishes that review from the integration verification. No compiler contract is installed.

## Gaps

| ID | Gap | Effect | Owner |
|---|---|---|---|
| G1 | No `UsageAuditedMonoCatProgram` and no UL identities exist (`pipeline.rs:291-294`, `:738`) | Association rows A1 to A3 are specification only. R1 (F9): W1-UL's byte coverage of the retained EA owner decides whether matrix row 1a is distinct from 4a (association §5B) | W1-UL |
| G2 | No semantic-policy record. R6b selects session selection and a ninth-authority binding for unchanged fixed policy. The record schema and site in code are unspecified. Values for actually consumed components must be selected; unconsumed resource-failure/traversal values are not a signing prerequisite. Any selection of those values remains coupled to X-1. **R1 (F5):** the audits also take no policy input (`EffectAuditPipeline::run(program)`, `pipeline.rs:205-207`; `link_effect_audited` creates no session, `linker.rs:129-133`), and the seal at `pipeline.rs:1820-1831` forbids `SelectedTarget` in the audit driver | `sign` must reject with `SemanticPolicyUnrecorded` and must never fill from the session. R1: **this blocks every successful `sign`, not only rows 2a and 2c.** Blocked: the positive controls of 1a, 2a, 4a and 4b; 2a's negative; 2b, 3a, 5c, 6a, 6c and 6e (matrix §1A). Decision D-G2 below | D-G2a(i) and D-G2b I-1 selected; unspecified values remain owner decisions; record placement remains Codex A work (D-G2c; C10 export scope) |
| G3 | No record ties the primitive profile name to the EA-1 registry content (P-L5 E2). The optimizer constant `PRIMITIVE_SEMANTICS_VERSION = 2` is maintained apart from the enum | Check C3 has no recorded counterpart | Codex A, under R6b |
| G4 | No classification-owned physical-policy version identity exists. The constants in `optimizer_fingerprint.rs:21-23` are optimizer-only | The D2 check has nothing to compare | Codex A (W1-TARGET) |
| G5 | Signing plans today: `ClosurePlanner::analyze` at `representation_classifier.rs:434` | The X-5 move changes the `TargetSignedMonoCatProgram` fields and the pilot trial path. R1 (F2): X-5 now has an enforcement row (matrix 1d). `analyze`'s only error, `MissingOwner` (`closure_plan.rs:468`), moves to classification, and the pilot's attribution of it changes from `SignatureValidation` to `RepresentationClassification` (`categorical_egraph.rs:1846-1854`). Both are decision D-F2 | Codex A (W1-TARGET; the trial path is W1-OPT) |
| G6 | Application mode. D09 and the adoption record (L193) require a separately identified successor; an in-place edit needs a version decision and re-binding of the dependents listed in amendment §1 | M1 selected: separate draft created; crosswalk installation/adoption still pending | R1 (F10c): **M1: selected by Codex A with owner concurrence**. **M2: OWNER DECISION**; L193 says "no such edit is authorized here" |
| G7 | "Search requested but unavailable" silently becomes `DisabledPassThrough` in builds without the pilot (`categorical_egraph.rs:542-550`, `:570-579`). **R1 (F4):** in pilot and `--all-features` builds, `CategoricalEGraphConfig::default()` requests search (`:50`), and `host_default()` and `for_target()` use it (`pipeline.rs:53-59`) | The drafts propose refusal with `SearchUnavailable` (matrix 6c), a fail-closed choice that the spec supports (TARGET-PIPE-011 L1566; L1547). R1: without a decision on availability and defaults, that refusal would refuse every default-session successor compilation in pilot builds until W1-OPT exists. The contract text is marked **PENDING G7**. Decisions D-G7a and D-G7b below | Codex A, with G7 (reversible) |
| G8 | Out of scope but required before W1-OPT: D08 (correspondence **and** audit validity); D09's split of charged exhaustion from interruption; N1-a and N1-b | None for W1-O0, whose only reason is `Disabled`. R1 (F11): r1 addresses only D09's W1-O0 part. **D09 stays open for W1-OPT**, and r1 must not be cited as closing it (amendment §5). That reading is an interpretation awaiting acceptance (D-F11) | W1-OPT; acceptance of the D09 reading: Codex A or owner |
| G9 | R6a selects an evidence platform (Windows x64 GNU), but no pinned-target record exists in `src/` | Whether signing rejects other triples is unresolved. INFERENCE: it is an evidence-scope rule. R1 (F10a): the runtime and primitive pins rest on base contract L20-22 and TARGET-RT-010 L2150, not on R6a/R7, so they do not imply a triple pin | Codex A or owner |
| G10 | The N5 typestate successor must carry the UL obligation report and the O0 record through the LIR rows (Dispatch-1 INTEGRATION §2.7) and absorb DC-02 | Typestate correction T1 names the successor chain only | Codex A (N5) |
| G11 | Reversible design choices: whether the O0 boundary takes `&CompilationSession` or a mode token; identity minting S1 or S2. R1 adds the check orders at `sign` and at O0 (F9) and a dedicated signing module (F2) | Defaults: the session; S1; the orders in association §5B and amendment E5; a dedicated module | Codex A |
| G12 (R1) | Regression-route coexistence (F1). The successor reuses `TargetSignedMonoCatProgram` and `classify` and replaces the wrapper report field. Yet 12 `validate` and 11 `classify` `cfg(test)` sites, and every `BackendRegressionPipeline` user, feed the regression route (association S16, S17) | Without named regression types and seals, the "unrepresentable" claims of rows 1c, 5a and 5b fail in test builds. R1 scopes every such claim to the non-test build under every feature set and names seals R1-S1 to R1-S5. Decision D-F1 | Codex A; owner acceptance if the route is retired |
| G13 (R1) | Test hooks that do not exist yet: a `cfg(test)` corruption hook on `SelectedTarget` (row 3d; F12c); a stored-digest forging hook on the UL identity (row 4a; F12d); splice hooks for the EA owner and retained reports (rows 1a and 4b) | Those rows cannot be written until the hooks exist. Each hook must be in-module and `cfg(test)`, with no public hook | Codex A (W1-TARGET); W1-UL for the UL hooks |
| G14 (R1) | Positive downstream evidence before the cutoff reopens (F12e) | Until the owner-authorized reopening, row 6a's downstream part can run only as a test that composes the successor entries directly, and it must not use any regression-route type or driver | Codex A; owner for the reopening |

## Decision register (R1)

Selected for these drafts: **D-G2a(i)** (actual consumed components), **D-G2b I-1** (one target-free audit-time recording handle), and **M1** (separate successor; M2 unselected). **D-F12e is deferred**, with no cutoff-reopening authorization. R-a remains the planning route with its explicit C10 dependency; an expanded R-b is an unselected alternative. All other PROPOSED defaults below remain proposals. Policy values and implementation details are not adopted by these choices.

| ID | Question | Options (short) | PROPOSED default | Owner | Where specified |
|---|---|---|---|---|---|
| D-F1a | Regression route at W1-TARGET/O0 | (i) coexist under distinct `cfg(test)` types; (ii) retire it (P-L5 Part C) with per-test reclassification | (i) | Codex A; OWNER DECISION if (ii) removes coverage | Association §5A |
| D-F1b | Which type keeps the name `TargetSignedMonoCatProgram` | (i) the successor keeps it and the regression type is renamed; (ii) the successor is renamed | (i) | Codex A | Association §5A |
| D-F1c | Regression classification entry | `cfg(test)` `classify_regression`; a second non-test entry is prohibited | `classify_regression` | Codex A | Association §5A |
| D-F1d | Wrapper split (R-D5) | WS-1 sealed carrier with a `cfg(test)` arm; WS-2 duplicate `cfg(test)` wrappers; WS-3 generic wrappers | WS-1 | Codex A | Association §5A; amendment R-D5 |
| D-F2 | Where `MissingOwner` goes; pilot attribution | Move with `analyze`, or keep a non-planning owner check in signing. Record the pilot attribution change, or map it back to `Signing` | Move it; record the change | Codex A (reversible) | Association §4 |
| D-G2a | Which semantic-policy components signing verifies against an audit record | (i) only components that a relying audit consumed (R6b: "attests exactly what was consumed"); (ii) every semantic component, recorded even if unconsumed | **SELECTED (i)**; values still open | Owner scope decision recorded in README.md; R6b values/X-1 unchanged | This file, G2 |
| D-G2b | The target-free audit policy input | (I-1) a target-free policy value owned by the session. Every audit receives it only through one recording handle that records each component before use, never reconstructing consumption afterwards. `audit_effects` passes it; `EffectAuditPipeline::run` and `Linker::link_effect_audited[_with_source_identity]` take it explicitly, with no implicit default. It can be built from `PrimitiveSemanticsIdentity` and the existing unused `OperationalSemanticPolicy` (association S20), plus evidence/rule policy where N4 classifies it as semantic. The 1820-1831 seal is kept, but public signatures and their external callers change. (I-2) No new input: the audits record one fixed-policy constant through R6b's ninth-authority binding, and signing compares the session with it. Smallest change, but it fits only while each component has one admitted value, and it is in tension with R6b's first sentence (`link_effect_audited` runs with no session at all). (I-3) Pass `&CompilationSession` to the audits. Not proposed: it breaks the `pipeline.rs:1820-1831` target-independence seal | **SELECTED I-1 recording-handle boundary**; schema/accounting still to design | Codex A for placement; the owner if public entry signatures are treated as an owner matter | This file, G2 |
| D-G2c | Where the policy record lives | (R-a) a ninth authority on the V5 manifest (8 today, `i3c_publication.rs:260`), after C10 makes V5 the EA producer; the frozen V4 manifest (6 authorities, `publication.rs:623`) is untouched. (R-b) the UL-C publication records the components UL consumed (ULA L844), with cross-stage substitution rejection in W1-UL | Planning route retained: R-a for EA plus R-b for UL; **C10 required before positive TARGET/O0 evidence**. Alternative, unselected: UL-C binds EA- and UL-consumed components via its retained EA identity (ULA L836/L844), only with authoritative actual-consumption proof, never post-hoc session copying | Codex A (C10 export scope); W1-UL for R-b | This file, G2 |
| D-G7a | What "search available" means | (1) the W1-OPT certified search route consuming `TargetSignedMonoCatProgram` exists in the build, independent of the pilot feature; (2) the pilot feature is on. (2) is not proposed | (1) | Codex A, with G7 | Amendment E5 design notes |
| D-G7b | What a default session requests | (A) default `enabled: false` in all builds; (B) a separate successor mode component, default O0; (C) keep the defaults and refuse in pilot builds; (D) retain under the request. (D) is excluded by the spec | (B) | Codex A, with G7 | Amendment E5 design notes |
| D-F9 | Check order at `sign` and at O0 | Fixed orders, as proposed | Association §5B; amendment E5 Checker | Codex A (reversible); fixed before the tests are written | Association §5B |
| D-F10c | In-place edit of the base contract (M2) | Version/migration decision plus re-binding of every dependent | **M1 SELECTED; M2 not authorized** | Owner-approved separate-file application | Amendment §1 |
| D-F11 | Reading of D09 after r1 | r1 addresses only W1-O0's part; D09 stays open for W1-OPT | As stated | Codex A or owner, to accept | Amendment §5 |
| D-F12e | Rule 3 seal, Phase B | Installed inside the owner-authorized cutoff reopening | **DEFERRED**; current cutoff stays closed | Separate later owner authorization for the concrete reopening | Association §5 rule 3 |

## Integration boundaries

- D-G2a(i) does not infer completeness from the surviving record set. The single
  recording handle establishes the consumed set at audit time, and missing required
  records or bypass reads reject. Matrix §1B specifies the negative; it is NOT RUN.
- Row 2b is explicitly N/A if there is no qualifying verified non-primitive component,
  with reason and reactivation trigger retained. N/A is never a pass or silent zero.
- O0 compares exactly the binding's recorded components. Target integrity and runtime/
  primitive baseline admission remain independent checks. No policy values are selected.
- C2 G3 can prevent row 1d's runtime witness on its checked source path; the source and
  field seals remain required, without claiming raw-module coverage or a runtime pass.
- Build-scope claims apply to a non-test build, under every feature set. These are
  requirements, not evidence that all-feature builds or tests have run.

## Not verified

- **No execution.** No build, test, doctest, compile_fail, `loom_dev.py` or verifier was
  run, in the original pass or in R1. Every test sketch and every R1 seal (R1-S1 to R1-S5,
  the row 1d seal, and the signature and field seals) is NOT RUN. "Unrepresentable" and
  "does not compile" are design intent, not checked facts. R1 also scopes them to the
  non-test build.
- **R1 authority routing.** `tools/codex/loom_dev.py context` (the `loom-architecture`
  route) was not run, because the R1 card forbids `loom_dev`. Authority comes only from the
  bound decision record, work order, spec, base contract, dispositions TSV and adoption
  record, read at HEAD.
- **P-L5 EA-1 registry path.** Only partly re-read: `publication.rs:616-641` was checked;
  the `effect_preparation.rs` and `applicability.rs` citations remain worker-reported.
- **INFERENCE only:**
  - R6b's "ninth authority" means a ninth entry on the 8-authority V5 manifest.
  - `layout_translator::translate` stops at the UL cutoff.
  - Trial isolation comes from scope, not type. R1 now states this as row 5a-ii.
  - The status ABI is already covered by the `RuntimeAbiIdentity` canonical bytes.
  - R1: the X-5 move preserves behaviour for regression callers. This rests on review
    answer 1 and S18; it was not run.
  - R1: whether row 1a is constructible depends on W1-UL's design.
  - R1: X-8's scope is read from the decision record L245 and from how the owner decision
    queue framed X-8. The queue (`2026-09-30-W1FND-PARALLEL-PREP\claude-output\02_OWNER_DECISION_QUEUE.md`
    L77, `1731ebf0…`) asks for "The post-cutover predecessor of the test-only
    backend-regression route". It, its v3 concurrence (`OWNER_DECISION_QUEUE.v3.md` L54,
    `5ac36320…`) and the L4 pre-draft (L197, `5ab4d47a…`) were read as context, not as
    authority. Hashes are in R1 `RELIED_FILES.txt`.
- **Not inspected:**
  - the post-C10 issuer of the EA report (X-6 to X-8) beyond the decision record;
  - the typestate line about "complete node-signature redesign";
  - the other files in the `6e6b22a` commit (`hir_transform`, `source_entry_transport`,
    the `i2p_*` files). They are outside the relied set;
  - R1: the full list of `..CategoricalEGraphConfig::default()` sites that do not set
    `enabled` (relevant only to D-G7b option A);
  - R1: Codex A's dirty C2 work (27 tracked paths plus untracked files), deliberately.
- **Roadmap.** `LOOM_NEAR_TERM_EXECUTION_STATUS.md` changed three times during the original
  pass and is dirty at R1 time. It is used as context only, and R1 did not read it.
