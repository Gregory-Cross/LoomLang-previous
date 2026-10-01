# Findings disposition: Claude B's review of the TARGET/O0 drafts (R1)

| Field | Value |
|---|---|
| Review | `2026-10-01-CLAUDE-B-REVIEW-TARGET-O0\`: `REVIEW.md` `086c681fbf3e89ea7ba185cd427018d9a0c22afc98d0b120711057085c542874`, `HANDOFF.md` `48e4d9655f70d4084a3507875304b995979b29eb627e9a0caa485a17d8bddb88`, `REVIEW_BINDINGS.json` `ee6aed5397eb011e2eb4dc0674e5ca342d34f3725837970826f24110fbd8e39b` (all match the card) |
| Subject | `2026-10-01-CLAUDE-A-TARGET-O0-DRAFTS\`. The six card hashes match; `HANDOFF.md` is `cc9c1b646bfc8e8c45e178616fa4330fdd9783e337bd3979e5f41126b2868f2e` |
| Binding | HEAD `6e6b22a03f81a55b917ad31cb53cef6c8197024c`. Every relied repository file equals its HEAD blob (SHA-256 of `git cat-file blob HEAD:<path>` equals the worktree file), and none is among the dirty paths. The relied-file hashes equal those in `REVIEW_BINDINGS.json`, so the review and R1 read the same bytes |
| Author | A read-only Claude leaf worker for Claude A (Opus 5.5; effort as configured on this host, unconfirmed and not substituted). It authored this file and did not review it. This file grades nothing. Claude A wrote it from the worker's handback, because the harness does not let subagents write report files |
| Labels | SOURCE (file:line at HEAD), INFERENCE, PROPOSED, OWNER DECISION. Every test sketch and seal is NOT RUN |

## Summary

| ID | Severity | Disposition | Main change | New decision |
|---|---|---|---|---|
| F1 | Medium-High | **ACCEPTED-FIXED** | Association §5A (build-scope rule, prohibitions, seals R1-S1 to R1-S5), S16, S17; matrix header and rows 1b, 1c, 5a-i, 5b; amendment E6, R-D5; typestate T1, T10, §4 | D-F1a to D-F1d |
| F2 | Medium | **ACCEPTED-FIXED** | Association §4 (enforcement, `MissingOwner`, pilot attribution) and S18; new matrix row 1d | D-F2; a dedicated signing module (G11) |
| F3 | Medium | **ACCEPTED-FIXED** | Matrix row 3a (the triple variant has a distinct compact fingerprint; runtime and primitive keep both equalities); association S21 | None |
| F4 | Medium | **ACCEPTED-FIXED** | "PENDING G7" on E5, E8, R-D6, matrix 6c and §3; a definition of availability; new row 6e; S19 | D-G7a, D-G7b |
| F5 | Medium | **ACCEPTED-FIXED** | G2 now blocks every successful `sign`; matrix §1A; association B1, §5B, §6, §8; amendment §5 | D-G2a (OWNER), D-G2b, D-G2c |
| F6 | Medium-Low | **ACCEPTED-FIXED** | Signature and field seals replace vacuous doctests (matrix 1b, 1c, 5a-i, 5d; association §6) | None |
| F7 | Medium-Low | **ACCEPTED-FIXED** | Matrix 5a split into 5a-i (type-enforced) and 5a-ii (scope-enforced) | None |
| F8 | Low-Medium | **ACCEPTED-FIXED** | Matrix 1c drops "another compilation's artifact" and states that such an artifact is accepted | None. Binding a compilation identity at O0 would need a consumer |
| F9 | Low-Medium | **ACCEPTED-FIXED** | Check order at `sign` (association §5B, with §6 reordered) and at O0 (amendment E5); every row pins its first error; matrix §2 rule 4 | D-F9 (Codex A, reversible) |
| F10 | Low | **PARTIALLY-ACCEPTED** | (a), (c) and (d) fixed as suggested. (b) re-cited by exact field, because D10's own fields support the "lower-level" label | D-F10c (OWNER DECISION for M2) |
| F11 | Low | **ACCEPTED-FIXED** | Amendment §5 records D09 as open for W1-OPT; E4 note | D-F11 (accept the reading) |
| F12 | Low | **PARTIALLY-ACCEPTED** | (a), (b), (c) and (e) fixed as suggested. (d) reworded, with a seal added; the claim that the case cannot be constructed is disputed for a forged stored digest | D-F12e (owner authorization for the reopening) |

**Counts:** 10 ACCEPTED-FIXED (F1-F9, F11), 2 PARTIALLY-ACCEPTED (F10, F12), 0 DISPUTED. No
finding is disputed as a whole. Two sub-points are partly disputed: F10(b) and F12(d).

## Re-check of the SOURCE claims the review relies on

Each claim below was re-read in this pass at HEAD `6e6b22a`. Worktree reads equal the HEAD
blobs, and no relied file is dirty, so no separate `git show` read was needed.

| Finding | Claim re-checked | Result |
|---|---|---|
| F1 | 12 `TargetSignedMonoCatProgram::validate(` and 11 `RepresentationClassifier::classify(` sites (`git grep` at HEAD; list in association S16) | Holds. All are under `cfg(test)`: `compiler/mod.rs:12-13`, `pipeline.rs:741`, `evidence.rs:779`, `option_fusion.rs:928` (module also gated on `traversal-fusion-pilot`, `mod.rs:48-49`), `ssa_lowerer.rs:4618`, `representation_classifier.rs:1534`, `categorical_egraph.rs:2787` (`cfg(all(test, pilot))`) |
| F1 | Wrappers `pipeline.rs:354-357`, `:395-398`, `:481-484`, `:598-601`; seals `:1708-1709`, `:1726-1727` | Holds. R1 adds that three more types carry `EGraphOptimizationReports`: `LowerableMonoCatModule` (`representation_classifier.rs:441`, dropped at `:542`), `TargetSigningInput` (`:316`) and the pilot `CertifiedOptimizerCandidate` (`categorical_egraph.rs:405`) |
| F1 | X-8 "keeps that route at cutover" | Holds for the C10 cutover. Decision record L245: "V5 as the primary regression route at cutover, with a separately labelled frozen V4 adapter and no production fallback". The owner queue (`02_OWNER_DECISION_QUEUE.md` L77, context only) framed X-8 as "The post-cutover predecessor of the test-only backend-regression route". X-8 decides neither coexistence with the successor types nor retirement at W1-O0 |
| F2 | `ClosurePlanner::analyze`'s only error is `MissingOwner` (`closure_plan.rs:468`, variant `:387`); pilot mapping `categorical_egraph.rs:1846-1854`; X-5 text in decision record L263-264 | Holds. `analyze` has no other `?` or `Err`, and one non-test caller (`representation_classifier.rs:434`). `CandidatePlanningFailure` is `serde::Serialize` and appears in `CandidatePlanningReport.failure` (`categorical_egraph.rs:160-177`) |
| F3 | `target_layout.rs:248` (`fingerprint_target(&triple, &layout, default_calling_convention)`) and `:296-297` (integrity re-check); `pipeline.rs:1128-1151` asserts layout equality only (`:1136`); `:1174-1175` asserts both | Holds. `fingerprint_target` folds the triple bytes into the hash (`target_layout.rs:506-527`). `categorical_egraph.rs:3192-3197` already asserts `assert_ne!` on the compact fingerprints of two targets that differ only in triple |
| F4 | `categorical_egraph.rs:50` sets `enabled: cfg!(feature = "categorical-egraph-pilot")`; `host_default` and `for_target` use the default (`pipeline.rs:53-59`); TARGET-PIPE-011 L1566 (three reasons); L1547 ("unsupported executable requests must fail explicitly") | Holds. A pilot test asserts that the default is enabled (`pipeline.rs:1056-1060`). Default sessions are used by `tests/foundation_source_boundary.rs` (186, 301, 317, 399, 432, 447), `tools/tests/semantic_boundary/textual_source_probe.rs:75`, `linker.rs:149`, `:160` and `layout_translator.rs:15` |
| F5 | `EffectAuditPipeline::run(program)` (`pipeline.rs:205-207`); `link_effect_audited` creates no session (`linker.rs:129-133`); a seal forbids `SelectedTarget` in the audit driver (`pipeline.rs:1820-1831`) | Holds, also for `link_effect_audited_with_source_identity` (`linker.rs:137-145`) |
| F6 | EA4C doctests `pipeline.rs:117-164`; `CertifiedOptimizerCandidate` is `pub(crate)` and pilot-only (`categorical_egraph.rs:401-406`); seal pattern `pipeline.rs:1665-1898` | Holds. `representation_classifier` is a `pub mod` (`compiler/mod.rs:57`), and `TargetSignedMonoCatProgram` (`:361`) and `classify` (`:641`) are `pub`, so a classify doctest can be meaningful. Doctests compile against the library without `cfg(test)`; that is standard rustdoc behaviour, marked INFERENCE because no doctest was run |
| F7 | `categorical_egraph.rs:1840-1870`; `representation_classifier.rs:661-678` | Holds. `plan_candidate` returns only `(PhysicalPlanCost, CandidatePlanningTelemetry)` (`categorical_egraph.rs:1829-1835`). `LowerableMonoCatModule` derives `Clone` (`representation_classifier.rs:437`) |
| F8 | The O0 boundary binds no compilation identity | Holds, from the draft's E5 Checker (target and policy bytes, then mode). `CompilationSession` is `Clone` and serves "one or more independent MonoCat compilations" (`pipeline.rs:35-37`) |
| F9 | ULA L836 ("the exact EffectAudited program identity and complete canonical bytes"), L846-847 | Holds |
| F10 | Decision record L276-277; base contract L20-22; spec L2150; D10 at dispositions TSV file line 11; adoption record L193 | Holds. R6a/R7 name `NativeJitBaselineV1` and `ThreadConfinedNonAtomicRcV1` as the first evidence platform; they do not name the primitive identity |
| F11 | D09 next_action (TSV line 10); base contract L48-50 | Holds |
| F12 | `callable_materialization.rs:402-416`; spec L1563; `target_layout.rs:717-725`, `:236-238`; `pipeline.rs:1847-1855`; spec L1572 | Holds |

## Per-finding dispositions

### F1 (Medium-High): regression-route coexistence. ACCEPTED-FIXED

**Reasons.**
- The successor `TargetSignedMonoCatProgram` holds a `UsageAuditedMonoCatProgram`, which
  optimizer output cannot supply. The original rule 2 ("removed or confined to the regression
  route") therefore had no consistent literal reading.
- The 23 `cfg(test)` sites are real, and all of them feed the regression route.
- The "unrepresentable" claims for rows 1c, 5a and 5b were unscoped, so both of the review's
  failure scenarios, (a) and (b), were possible without a rule.
- A precision R1 adds: X-8 keeps the route past the C10 cutover, but decides neither
  coexistence nor retirement.

**Exact changes.**
- **Association:**
  - new S16 (call sites and driver users) and S17 (every carrier of
    `EGraphOptimizationReports`);
  - §5 rule 2 rewritten;
  - new §5A: a build-scope rule that applies to every draft, two prohibitions, decision D-F1,
    and seals R1-S1 to R1-S5;
  - §8: a D-F1 row.
- **Matrix:**
  - a new "Build scope" header row;
  - rows 1b, 1c, 5a-i and 5b name their test-build seals;
  - §3 gains "Test-only regression artifacts never convert…".
- **Amendment:**
  - the E6 cell adds "a test-only regression artifact";
  - R-D5 adds the wrapper split;
  - R-D3 now cites D-F1a for the route's lifetime.
- **Typestate:** the proposed wording of T1 and T10; the §3 note on L46-48; §4 (D-F1 and the
  X-8 precision).
- **STOPS:** new G12; register rows D-F1a to D-F1d.

**New decisions: regression-route type names and the wrapper split (none selected).**

| ID | Options | PROPOSED default |
|---|---|---|
| D-F1a | (i) Coexist under distinct `cfg(test)` types. (ii) Retire the reversed route at W1-O0 (P-L5 `c426689a…`, Part C, L249-279), reclassifying every regression test as moved, rebuilt at LIR level, or retired and NOT RUN | (i). (ii) needs an OWNER DECISION where it removes coverage |
| D-F1b | (i) The successor keeps `TargetSignedMonoCatProgram`, and the regression type is renamed, for example `RegressionSignedMonoCatProgram` (illustrative). (ii) The successor is renamed, for example `AuditedTargetSignedMonoCatProgram` (illustrative), and today's type stays as a `cfg(test)`, `pub(crate)` type | (i) |
| D-F1c | `#[cfg(test)] pub(crate) fn RepresentationClassifier::classify_regression(RegressionSignedMonoCatProgram)` (illustrative name), sharing the private payload function | As stated. A second non-test entry is prohibited |
| D-F1d | **WS-1:** a private sealed carrier inside the four wrappers, for example `OptimizationRecordCarrier { Successor(<disposition record>), #[cfg(test)] Regression(EGraphOptimizationReports) }` (illustrative), plus a pilot trial arm or a separation for `LowerableMonoCatModule`. **WS-2:** duplicate `cfg(test)` wrappers. **WS-3:** generic wrappers | WS-1 |

### F2 (Medium): X-5 is not enforced. ACCEPTED-FIXED

**Reasons.**
- No row checked that `sign` does not plan; rule 3 sealed only `sign`'s callers.
- `analyze` is fallible, so it could survive inside `sign` as "validation".
- The claim that the pilot "needs no O0 change" ignored a consequence: the shared validation
  moves where `MissingOwner` is reported (S18).

**Exact changes.**
- **Association §4:**
  - the `analyze` row now names the shared payload function;
  - a new `MissingOwner` row;
  - a corrected pilot row;
  - a new regression-signer row;
  - a new Enforcement paragraph (seal tokens and a dedicated signing module).
- **Association, elsewhere:** §5 rule 5 states the stage of `MissingOwner`; new S18; §8 gains
  D-F2 and dedicated-module rows.
- **Matrix:** new row **1d**, a source seal over `sign`'s body, the helpers it calls and its
  module. It forbids `ClosurePlanner`, `PreliminaryClosurePlanning`, `ClosurePlanning`,
  `EnvironmentStorageClass`, `FunctionFramePlan` and `closure_plan::`, and adds a field seal.
- **STOPS:** G5 and D-F2.

**New decision D-F2 (Codex A, reversible; not selected).**
- Where `MissingOwner` goes:
  - (a) move it with `analyze` to classification, as stage `RepresentationClassification`.
    PROPOSED.
  - (b) keep a non-planning owner-completeness check in signing, as `SignatureIncomplete`-class
    validation, which X-5 permits.
- Pilot attribution:
  - (a1) record the change from `SignatureValidation` to `RepresentationClassification`.
    PROPOSED.
  - (a2) map `ClosurePlan(MissingOwner)` back to `Signing` in the trial path.

### F3 (Medium): row 3a's triple variant is unsatisfiable. ACCEPTED-FIXED

**Reasons.**
- The re-check confirms the review. The compact fingerprint folds in the triple, so a
  difference in the triple alone cannot also have an equal compact fingerprint (barring a
  collision, which no test may rely on).
- The original sketch also contradicted the drafts' own S10.
- An existing pilot test (`categorical_egraph.rs:3192-3197`) already asserts the corrected
  precondition.

**Exact changes.**
- **Matrix row 3a:**
  - the case: only the runtime-ABI and primitive variants share the compact fingerprint;
  - the seed: adds `categorical_egraph.rs:3192-3197`;
  - the sketch: the triple variant asserts an equal layout and a **distinct** compact
    fingerprint, while the runtime and primitive variants keep both equalities
    (`pipeline.rs:1174-1175`).
- **Association:** new S21.

### F4 (Medium): G7 in pilot builds. ACCEPTED-FIXED

**Reasons.**
- The re-check confirms the review. Without a definition of availability and defaults, the
  refusal would refuse every default-session successor compilation in pilot or
  `--all-features` builds until W1-OPT exists.
- The refusal itself is supported by the spec. Only availability and the defaults remain open.

**Exact changes.**
- **Amendment:**
  - E5 "Refusal" is marked *(PENDING G7)*, with the definition "search is available only in a
    build that contains the certified search route; the pilot feature alone does not make it
    available";
  - the final clause of the E8 cell is PENDING G7;
  - the design notes gain an F4 bullet and the D-G7 table;
  - R-D6 is PENDING G7.
- **Matrix:**
  - 6c is marked PENDING G7, and its case is redefined;
  - new row **6e**: a default session in a pilot build;
  - the §3 search row is PENDING G7;
  - §2 rule 3 covers 6e.
- **Association:** new S19, and the "Not signed" row for the optimizer mode.
- **STOPS:** G7, the stops list and the register.

**New decisions: G7 defaults and the meaning of "search available" (Codex A, with G7; not
selected).**

| ID | Options | PROPOSED default |
|---|---|---|
| D-G7a | (1) Search is available when the build contains the W1-OPT certified search route over `TargetSignedMonoCatProgram`, independent of `categorical-egraph-pilot`, so no build has it before W1-OPT. (2) Search is available when the pilot feature is on. (2) is not proposed: the pilot consumes pre-audit input and would become a second producer (R-D1, R-D2, E6) | (1) |
| D-G7b | (A) `CategoricalEGraphConfig::default()` sets `enabled: false` in every build until W1-OPT. This changes the pilot and regression tests that rely on the default: the S19 sites, plus `..default()` sites not enumerated. (B) A separate successor optimizer-mode component of `CompilationSession`, defaulting to O0 in every build, while `CategoricalEGraphConfig.enabled` governs only the regression route and the pilot. (C) Keep the defaults; default sessions refuse in pilot and `--all-features` builds until W1-OPT. (D) Retain under an unavailable search request; excluded by TARGET-PIPE-011 L1566 and L1547 and by R-D6 | (B) |

### F5 (Medium): G2 blocks every successful `sign`. ACCEPTED-FIXED

**Reasons.** The re-check confirms the review.
- `sign` rejects any unrecorded component, and nothing records the resource-failure or traversal
  policy today. No `sign` can succeed before G2 closes, so every positive control, and every O0
  row that needs a signed input, is blocked.
- The audits take no policy input at either entry, and the target-independence seal forbids
  passing them the session.

**Exact changes.**
- **Association:**
  - the B1 "Missing" column: a target-free policy input is missing, and no `sign` succeeds;
  - the G2 consequence in §5B;
  - the step-7 row in §6;
  - the B1 row in §8: G2 gates all positive evidence, with a reference to D-G2.
- **Matrix:**
  - new §1A, separating blocked, runnable and seal-only rows;
  - "Blocked by G2" annotations on 1a, 2a, 2b, 3a, 4a, 4b, 5c, 6a, 6c and 6e;
  - 2a's first-consumer column;
  - §2 rule 5.
- **Amendment §5:** the semantic-policy bullet.
- **STOPS:** the stops list, G2, and D-G2a to D-G2c.

**New decisions: the target-free policy input and where the record lives (not selected).**

| ID | Options | PROPOSED default |
|---|---|---|
| D-G2a (OWNER DECISION) | (i) Signing verifies against an audit record only the components that a relying audit consumed (R6b: "publication attests exactly what was consumed"). (ii) Every semantic component is recorded, even when unconsumed | (i) |
| D-G2b (Codex A placement) | **I-1:** a target-free policy value owned by the session, built for example from `PrimitiveSemanticsIdentity`, the existing unused `OperationalSemanticPolicy` (`operational_semantics.rs:117-121`) and the evidence/rule policy that N4 classifies as semantic. `audit_effects` passes it; `EffectAuditPipeline::run` and `link_effect_audited[_with_source_identity]` take it explicitly, with no implicit default. The 1820-1831 seal is kept, but public signatures and their external callers change. **I-2:** no new input. The audits record one fixed-policy constant as R6b's ninth-authority binding, and signing compares the session with it. It is the smallest change, but it fits only while each component has a single admitted value, and it is in tension with R6b's first sentence, because `link_effect_audited` runs with no session. **I-3:** pass `&CompilationSession` to the audits. Not proposed: it breaks the seal | I-1 |
| D-G2c (Codex A; W1-UL) | **R-a:** a ninth authority on the V5 manifest (8 today, `i3c_publication.rs:260`) once C10 makes V5 the producer. The frozen V4 manifest (6 authorities, `publication.rs:623`) is untouched. **R-b:** UL-C records the components UL consumed (ULA L844). Cross-stage substitution rejection lives in W1-UL, per the review's scope note | R-a for EA-consumed components, plus R-b for UL-consumed components |

### F6 (Medium-Low): vacuous compile_fail doctests. ACCEPTED-FIXED

**Reasons.** A doctest that names a `pub(crate)` item fails on privacy for every argument, so it
cannot catch a wrong signature. The EA4C doctests are visibility firewalls by design.

**Exact changes.**
- **Matrix 1b:**
  - (i) a signature seal on `sign` and a field seal on `TargetSignedMonoCatProgram` replace
    `W1T_FIREWALL_SIGN_EFFECT_AUDITED` and `W1T_FIREWALL_SIGN_OPTIMIZER_OUTPUT`;
  - (ii) `W1O0_FIREWALL_CLASSIFY_SIGNED_WITHOUT_BOUNDARY` is kept, because both types and
    `classify` are externally nameable, and it is paired with a positive doctest that compiles;
  - PROPOSED: the successor `CertifiedOptimizedMonoCatProgram` is `pub`.
- **Matrix 1c:** the construction doctest is kept only as a labelled visibility firewall, with a
  positive pair and R1-S2.
- **Matrix 5a-i:** a seal replaces `W1O0_FIREWALL_TRIAL_TO_RETAINED`.
- **Matrix 5d:** a field seal replaces `W1O0_FIREWALL_RETAINED_WITH_CERTIFICATE`.
- **Association §6:** the seed column of the compile-time row.

### F7 (Medium-Low): row 5a overstates. ACCEPTED-FIXED

**Reasons.** The re-check confirms the review. Trial products are production types; only the
trial-to-disposition part is enforced by type and privacy.

**Exact changes.** Matrix 5a is split:
- **5a-i:** trial to disposition, enforced by type and privacy, with R1-S2.
- **5a-ii:** trial products below classification. Enforced by scope only today; type isolation
  is design intent for W1-OPT. A seal covers `plan_candidate`'s exact signature
  (`categorical_egraph.rs:1829-1835`), and the row says explicitly that this is "not evidence of
  type isolation".

§1A lists both rows.

### F8 (Low-Medium): row 1c's "another compilation's artifact". ACCEPTED-FIXED

**Reasons.** The O0 Checker compares target and policy bytes, then the mode. An artifact from
another compilation, presented with a session of equal value, passes, and that is legitimate
custody.

**Exact changes.** Matrix 1c drops the sub-case, states that such an artifact is accepted, and
points to row 5c for cross-compilation pairing.

**Decision.** None new. Binding a compilation identity would need a named consumer (R6b;
association §5 rule 4).

### F9 (Low-Medium): error precedence. ACCEPTED-FIXED

**Reasons.** The re-check confirms the review (ULA L836, L846-847). Where one mutation trips two
checks, the "distinct error" expectations would otherwise depend on implementation order.

**Exact changes.**
- **Association:**
  - new §5B, a nine-step check order at `sign`, with its consequences:
    - 1a depends on W1-UL's byte coverage;
    - a primitive change fails at step 6, not step 8;
    - while G2 is open, every subject stops at step 7;
  - §6 is reordered, with a Step column;
  - §7 gains one sentence: subject checks come before session checks, and admission before
    policy.
- **Amendment E5 Checker:** reordered to target, then policy, then mode. It adds "a primitive
  change is target substitution", plus one design note.
- **Matrix:**
  - the "Error names" header;
  - pinned steps in 1a, 2a, 2b, 2c, 3a, 3c, 3d, 4a and 4b;
  - 2b uses non-primitive components;
  - 3c's alternative is moved to 2a;
  - §2 rule 4.
- **STOPS:** G1, G11 and D-F9.

**New decision D-F9 (Codex A, reversible).**
- The exact orders must be fixed before the tests are written.
- Row 1a stays conditional on G1. INFERENCE: if W1-UL covers the EA owner's complete canonical
  bytes, row 1a merges into 4a.

### F10 (Low): authority attributions. PARTIALLY-ACCEPTED

- **(a) ACCEPTED-FIXED.**
  - The runtime and primitive admission now cites base contract L20-22 and TARGET-RT-010 L2150.
    R6a/R7 do name the runtime baseline, but as an evidence platform, and never name the
    primitive; they stay as context only.
  - Changes: association C2 and C3; §6 step 6; the §7 target-row cell ("the identities named in
    this row") and its note; the §8 triple row; matrix 3c and the §3 target row; STOPS G9.
- **(b) PARTIALLY-ACCEPTED.**
  - Accepted: D10's subject is interpreter routing status (TSV line 11). Citing
    "D09/D10 `LOWER_LEVEL_TEST_ONLY`" as the disposition of the `DisabledPassThrough` label was
    imprecise.
  - Partly disputed: D10's own fields support the lower-level label for regression evidence.
    Its `execution_surface` is `LOWER_LEVEL_TEST_ONLY`, its `source_refs` cover
    `pipeline.rs:724-762`, and its next_action reads "Record the current route and label
    regression evidence lower-level".
  - R1 therefore re-cites D09 and D10 by exact field instead of dropping D10 (amendment R-D3;
    matrix §2 rule 2).
- **(c) ACCEPTED-FIXED.**
  - M2 needs an OWNER DECISION (adoption record L193); only M1 is within Codex A's reach.
  - Changes: the amendment's §1 heading and M2 row; STOPS G6; D-F10c.
- **(d) ACCEPTED-FIXED.**
  - `RuntimeAbiIdentity::synthetic_mismatch` is removed from row 2a's seeds, because it belongs
    to the target (C2). `SyntheticCheckedI64V1` stays, as the *recorded* primitive policy.
  - Change: matrix 2a.

### F11 (Low): D09 is only partly discharged. ACCEPTED-FIXED

**Reasons.** The re-check confirms the review. D09 names both W1-O0 **and** W1-OPT, its
next_action includes the split, and E4 keeps the time and memory budgets.

**Exact changes.**
- Amendment §5: a new bullet, "D09 status after r1". It is an interpretation that Codex A or the
  owner must accept:
  - r1 addresses only the W1-O0 part of D09;
  - D09 stays open for W1-OPT;
  - r1 must not be cited as closing D09.
- Amendment E4 cell: a note on the tension with TARGET-OPT-004 L2196.
- STOPS: G8 and D-F11.

### F12 (Low): precision. PARTIALLY-ACCEPTED

- **(a) ACCEPTED-FIXED.**
  - The topology overwrite is byte-equal by construction (`callable_materialization.rs:402-416`).
  - The decisive differences are now stated as the input phase and the shared certificate.
  - Changes: the topology row in amendment §4, and the INFERENCE.
- **(b) ACCEPTED-FIXED.** E6 now says that `Transformed` holds the selected validated candidate
  "together with its valid current reports and preservation evidence (TARGET-PIPE-011)".
- **(c) ACCEPTED-FIXED.**
  - Row 3d needs a new `cfg(test)` corruption hook on `SelectedTarget`. Today the only
    corruption is inside `target_layout`'s own tests (`:717-725`), and the constructor rejects a
    corrupt runtime ABI (`:236-238`).
  - Changes: matrix 3d (one case per integrity error), association §6 step 5, STOPS G13.
- **(d) PARTIALLY-ACCEPTED.**
  - Accepted: a genuine digest collision cannot be constructed. R1 rewords the row and adds the
    structural seal the review asked for: the decision compares canonical bytes, never digests
    alone.
  - Disputed: that the case "cannot be constructed" at all. `runtime_contract.rs:108-111`
    (`corrupt_canonical_for_test`) already builds an equal stored digest over unequal canonical
    bytes: it flips a canonical byte and keeps `stable_fingerprint`. `validate_integrity`
    (`:95-97`) rejects the result by comparing full values. The same in-module `cfg(test)`
    pattern, applied to the UL identity, builds row 4a's forged-digest case.
  - Changes: matrix 4a, association §6 step 1, STOPS G13.
- **(e) ACCEPTED-FIXED.**
  - Rule 3 now has two phases:
    - **Phase A:** `sign` has no non-test caller, and the seal at `pipeline.rs:1833-1855` stays
      byte-identical;
    - **Phase B:** installed only inside the owner-authorized cutoff reopening (TARGET-PIPE-011
      L1572; the phase-advancement rule in AGENTS.md).
  - Changes: association §5 rule 3 and §8; STOPS (the stops list, G14 and D-F12e).

## Additional corrections made in R1 (not raised by the review)

| ID | Correction | Where |
|---|---|---|
| R1-A1 | The scope of X-8: it keeps the backend-regression route past the C10 cutover, with V5 primary and a frozen V4 adapter. It does not schedule retirement or decide coexistence. The original R-D3 said "until the reversed route retires under X-8" | Association §5 rule 2; amendment R-D3; typestate §4 |
| R1-A2 | `LowerableMonoCatModule`, `TargetSigningInput` and the pilot `CertifiedOptimizerCandidate` also carry `EGraphOptimizationReports`. The pilot trial path builds `LowerableMonoCatModule` in non-test pilot builds, so the wrapper split needs a pilot arm or a separation | Association S17 and §5A D-F1d; amendment R-D5 |
| R1-A3 | An existing pilot test, `categorical_egraph.rs:3192-3197`, already asserts F3's corrected triple precondition | Matrix 3a; association S21 |
| R1-A4 | Under the O0 check order, a primitive change reports `TargetSubstitution`, so row 2b uses non-primitive components | Amendment E5; matrix 2b and 3a |
| R1-A5 | Option A of D-G7b would change the pilot unit tests that pass a bare `&CategoricalEGraphConfig::default()` (association S19) | Amendment D-G7 table |
| R1-A6 | A target-free, unused `OperationalSemanticPolicy` already exists, a candidate building block for option I-1 of D-G2b | Association S20; STOPS D-G2b |
| R1-A7 | Until the cutoff reopens, row 6a's downstream part can run only as a test that composes successor entries, and must not use regression types | Matrix 6a; STOPS G14 |
| R1-A8 | F4's concrete reach includes external integration tests that use default sessions (`tests/foundation_source_boundary.rs`; `tools/tests/semantic_boundary/textual_source_probe.rs`) | Association S19; amendment design note |

## Not changed by R1

- The review's confirmations stand as its conclusions about the original bytes:
  - about 45 SOURCE citations;
  - the X-5 move preserves behaviour;
  - the pass-through is not OriginalRetained;
  - T1-T10 are accurate;
  - the binders are complete.

  R1 changed none of those cited facts, but its text is new and needs its own independent
  review.
- The review's scope note, that cross-stage EA→UL policy-substitution rejection belongs to
  W1-UL, is recorded under option R-b of D-G2c. It is not treated as closed.
