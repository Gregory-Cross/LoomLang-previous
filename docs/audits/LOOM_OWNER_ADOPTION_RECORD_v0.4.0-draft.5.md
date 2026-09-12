# Loom owner adoption record — Draft.5 / Batch A

**Status: PENDING_OWNER_DECISION**  
Preparation date: 2026-09-07  
Proposal revision: `batch-a-r2`  
Delivery revision: `batch-a-r2-final` (owner clarification only; r2 ledgers unchanged)  
No owner identity, approval date, approval reference, or effective boundary has been populated.

## 1. Decision requested, not decision granted

This record prepares the exact proposal for owner review. The reviewer authorized Batch A preparation only. No target adoption, routing installation, contract amendment, compiler conformance, release, R1 completion, I3, V5 publication, UsageLinearity implementation, target/backend reopening, commit, push or tag follows from it.

The recommended decision is to select the accepted Draft.5 destination by reference, approve the bounded contract dispositions and initial triage as planning decisions, and keep implementation/release gates explicit. All 205 assessment rows are `NOT_RUN`; they cover exactly 185 distinct requirements. Zero successor conformance passes and zero accepted evidence transfers are granted here.

Owner decisions still required:

1. Approve, reject or defer the exact coordinated package and ledger snapshots identified below.
2. Select the effective authority scope/boundary for future work, while retaining existing frozen-lane authority.
3. Approve/revise the concrete successor dispositions, including the optimizer and interpreter reconciliations; this is not approval of their implementation.
4. Separately authorize bounded W0-A/W0-B routing installation if desired.

Foundation's exact release subset and thresholds remain a later W1-FND decision before test selection. A0-CAPACITY is separate from A0-ADOPT. R1-CLOSE remains independent. Known missing implementations do not become target-adoption blockers merely because the target requires them eventually.

## 2. Selection, installation and permission remain distinct

| Field | Present value | Meaning |
| --- | --- | --- |
| Owner decision | PENDING_OWNER_DECISION | No adoption approval yet |
| Selected content | Exact proposal inventory below | Candidate for owner selection, not active authority |
| Effective authority scope/boundary | UNSET | Owner must state which future actions the selection governs and when |
| Routing installation | NOT_AUTHORIZED_NOT_INSTALLED | Accepted document checks are not installed consumer routing |
| Implementation authorization | NONE_FROM_THIS_RECORD | Existing separately authorized R1 scope is neither expanded nor revoked |

Proposed adoption-by-reference wording: adoption supersedes documentary proposal-status labels only within the explicitly owner-selected scope. It does not remove frozen-lane restrictions, enable conditional capabilities, or authorize implementation. Between selection and installation, an affected action with missing/conflicting/incomplete routing is blocked; neither silent package mixing nor fallback to another target is permitted. Unaffected frozen lanes retain their exact existing authority.

The owner must choose the effective boundary; this preparation does not preselect immediate operational activation. Reviewed Draft.5 bytes and their historical proposal labels remain unchanged. Any needed mechanical promotion/routing change belongs to a separately authorized W0-B task and exact crosswalk, not Draft.6.

## 3. Fixed proposal payload and acyclic bindings

```json
{
  "schema": "loom.owner-adoption-proposal.v1",
  "proposal_id": "loom-draft5-batch-a",
  "proposal_revision": "batch-a-r2",
  "owner_decision": "PENDING_OWNER_DECISION",
  "owner_identity": null,
  "owner_decision_date": null,
  "owner_decision_reference": null,
  "effective_authority_scope": "UNSET_PENDING_OWNER_DECISION",
  "effective_boundary": null,
  "routing_installation": "NOT_AUTHORIZED_NOT_INSTALLED",
  "implementation_authorization": "NONE_FROM_THIS_RECORD",
  "target": {
    "path": "docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.4.0-draft.5.md",
    "version": "0.4.0-draft.5",
    "sha256": "8edcf5785f056e4a737f7304f11d809e04a130d9194738047f769259265af47b",
    "parser_schema": "loom-requirement-sections-v2"
  },
  "proposal_ledgers": [
    {
      "path": "docs/audits/LOOM_DERIVED_CONTRACT_DISPOSITIONS_v0.4.0-draft.5.tsv",
      "revision": "batch-a-r2",
      "sha256": "3ea616867e5adc80dbcf866a973fc74f864df30f139ff9c3a988a22a42a1aa99"
    },
    {
      "path": "docs/audits/LOOM_CONFORMANCE_ASSESSMENT_v0.4.0-draft.5.tsv",
      "revision": "batch-a-r2",
      "sha256": "8422bb77ac688daf4366436fc8c79df85839076a84c654d3473c202c46aa3b48"
    }
  ],
  "base_archive_sha256": "6932b2da567f6ed474b58309ac167f53b3d8cada0ce2926d117ca84f8fd69c9f",
  "maintenance_delta_sha256": "c366db419f6e1c2834712fde927b6946331bc487fb5cd8b38e12a77a7d8dd41b",
  "reviewed_plan_sha256": "526fb370266420de37b1dd7ce5733018343f11dfbdf262b94ee72e5dfb83df0a",
  "owner_choices_required": [
    "exact coordinated content and scope",
    "contract dispositions and triage only",
    "effective authority boundary",
    "separate routing-installation authorization"
  ],
  "approval_reference_strategy": "Later decision/attestation refers to this fixed proposal digest; ledgers carry no reciprocal record hash."
}
```

Binding direction is: later owner decision/attestation -> exact proposal record -> immutable ledger snapshots and evidence. Ledgers contain no adoption-record hash or containing-commit claim. Their approval-reference cells are empty. A later stable decision identifier may resolve approval without reciprocal content hashes.

Preserve this prepared revision when recording a later decision. Any changed disposition or conformance assessment receives a new identified revision and separately bound bytes. Preserve the owner's adopted triage snapshot; approval of it is not approval of future evidence/conformance conclusions. A future commit/tag attestation binds an already fixed payload digest to an actual containing commit and resolved tag; it is not self-referential and is not created here.

## 4. Exact accepted package and documentary checks

Base ZIP SHA-256: `6932b2da567f6ed474b58309ac167f53b3d8cada0ce2926d117ca84f8fd69c9f`.  
Accepted maintenance-delta ZIP SHA-256: `c366db419f6e1c2834712fde927b6946331bc487fb5cd8b38e12a77a7d8dd41b`.  
Reviewed plan SHA-256: `526fb370266420de37b1dd7ce5733018343f11dfbdf262b94ee72e5dfb83df0a`.

The proposal subject is the base-plus-delta result, not the base alone. The inventory contains ten documents/tables plus two evidence-tool files; normative meaning, routing, historical evidence and verifier implementation remain distinct roles.

| Repository-relative path | Bytes | SHA-256 |
| --- | ---: | --- |
| `docs/audits/LOOM_CONFORMANCE_MIGRATION_v0.4.0-draft.5.tsv` | 139380 | `46343c61bfc0e0d5fe595d14c232c232b656f70c2a406d017e935b370b086bcc` |
| `docs/audits/LOOM_DERIVED_CONTRACT_IMPACT_v0.4.0-draft.5.md` | 22029 | `afd022bd1ed00e5366817f7cf6be943535a0978f8b39dfb5a0405399d424e8aa` |
| `docs/audits/LOOM_REQUIREMENT_CHANGE_MANIFEST_v0.3.2_to_v0.4.0-draft.5.tsv` | 76753 | `89d289e2d97ee52e2eb09bdc12db9cb21a6f4342d0cf46c2f928986d38ba58d7` |
| `docs/audits/LOOM_SUCCESSOR_ADOPTION_PACKAGE_v0.4.0-draft.5.md` | 12715 | `ed1d2c86ad5fba54dc6351feb73d997ccf4be866712f44c8be491680a2d2a5b1` |
| `docs/roadmaps/LOOM_DEVELOPMENT_GATE_REGISTRY_v0.3-draft.3.tsv` | 11293 | `bdfafcd38075f45f58aca7c222dfbd927a78a4e854d876db2e3956841bde8906` |
| `docs/roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.3-draft.3.md` | 31811 | `1946a380fffb065179146578d7f5d0857647539cf4e720346d72bb041f9af3c1` |
| `docs/roadmaps/LOOM_PRIMITIVE_RESTORATION_MATRIX_v0.2-draft.3.md` | 30997 | `017d233b0e5d2865c09b6c6f76191525691bf906f1611472823cb5ce90b7cede` |
| `docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.4.0-draft.5.md` | 234968 | `8edcf5785f056e4a737f7304f11d809e04a130d9194738047f769259265af47b` |
| `docs/spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v0.4.0-draft.5.tsv` | 57678 | `683b201f5a2149bede82615bcc5099006b24fe1ec8de3a00d6860f0e8e884d2f` |
| `docs/spec/LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.3-draft.3.tsv` | 44094 | `4476159b4681171cfdfdcb382fc24abfc85a4ee57fabebdbbf5ad28e9062a1fb` |
| `tools/tests/test_loom_successor_package.py` | 27160 | `130147df265da48a58ddf9dd971edb4a62c69a4654ba5c34bc25d556f39ef4ad` |
| `tools/verify_loom_successor_package.py` | 29103 | `21b08a5a187bf788f101360d2e4341e9b29be8cbee22828930d3fadcc4af3bee` |

External documentary input hashes:

- `C:\Users\gregg\Downloads\LOOM_ADOPTION_BATCH_A_REVIEW_HANDOFF.md`: `f05e4ae7d3114483fe16438d7065efadd57d235b7e410325f2ea50645c806040`.
- `C:\Users\gregg\Downloads\LOOM_ADOPTION_PLAN_REVIEW_CHECKS.json`: `9fcfb44ac6dec38f5faa5234c1c1089e810fb5702ae90bfed4264cf322ee08aa`.

The independent review checked documentary identities and gates; it did not inspect this live source or rerun compiler tests. Prior maintenance evidence is 44 distinct tests, not a new Batch A run. Current Batch A checks verify this inventory and the three new outputs; they do not confer independent approval.

## 5. First derived-contract dispositions

[Disposition ledger](LOOM_DERIVED_CONTRACT_DISPOSITIONS_v0.4.0-draft.5.tsv) has 18 proposed rows. Each separates old authority/scope, successor compatibility, and blocked consumer. `PRESERVE_FROZEN_SCOPE` never means successor conformance.

| ID | Subject | Successor disposition | Blocked successor-consumer gates |
| --- | --- | --- | --- |
| D01 | Private R1 and atomic cutover coexistence | `SUCCESSOR_REVALIDATION_REQUIRED` | `W1-CM-V5` |
| D02 | Signature production versus defensive fixture authority | `NO_CONFLICT_FOUND_IN_INSPECTED_SCOPE` | `W1-SIG;W2-ID` |
| D03 | Callable umbrella stale traversal status | `STATUS_DRIFT` | `W1-CM` |
| D04 | Callable traversal/candidate successor correspondence | `SUCCESSOR_REVALIDATION_REQUIRED` | `W1-CM;W1-CM-V5` |
| D05 | EffectAudit finalization stale implementation header | `STATUS_DRIFT` | `W1-EA` |
| D06 | EffectAudit semantic preservation and successor policy roles | `SUCCESSOR_REVALIDATION_REQUIRED` | `W1-EA;W1-OPT` |
| D07 | UsageLinearity remains unavailable | `IMPLEMENTATION_AND_EVIDENCE_REQUIRED` | `W1-UL;W1-TARGET;W1-NATIVE` |
| D08 | Optimizer preservation certificate versus audit rerun | `AMENDMENT_REQUIRED` | `W1-OPT` |
| D09 | Optimizer budgets, pre-audit authority and O0 outcome | `AMENDMENT_REQUIRED` | `W1-O0;W1-OPT` |
| D10 | Interpreter routing status | `STATUS_DRIFT` | `W0-E;W1-INTEGRATION` |
| D11 | Interpreter observation-limit result adaptation | `ADAPTER_OR_CONTRACT_RECONCILIATION_REQUIRED` | `W0-E;W1-NATIVE;W1-FND` |
| D12 | Primitive historical discrepancy wording | `STATUS_DRIFT_WITH_BOUNDED_SOURCE_EVIDENCE` | `W0-D` |
| D13 | Runtime baseline versus wider capabilities | `SUCCESSOR_REVALIDATION_REQUIRED` | `W0-RT0;W1-NATIVE;W5-RT` |
| D14 | MasterGraph isolated substrate and global-resolution distinction | `SUCCESSOR_REVALIDATION_REQUIRED` | `W0-C;W2-ID;W4-MG-BRIDGE` |
| D15 | Dynamic request rejection is not lifecycle completion | `REQUEST_PATH_EVIDENCE_REQUIRED` | `W1-CM;W2-ALG;W4-DYN` |
| D16 | Local static algebra and generic/AVS/VectorFold successors | `IMPLEMENTATION_AND_EVIDENCE_REQUIRED` | `W2-ALG;W2-GEN;W2-AVS;W2-VF` |
| D17 | Deferred dynamic/global/Lean/Rational/AOT capabilities | `OWNING_CONTRACT_REQUIRED` | `W4-DYN;W4-MG-BRIDGE;W4-LI1;W5-RAT;W6-AOT` |
| D18 | Authority, receipts, conformance and future accounting tools | `ROUTING_AND_EVIDENCE_DECISIONS_REQUIRED` | `A0-ADOPT;W0-B;A0-CAPACITY;W4-CONF` |

Concrete findings from the bounded inspection:

- CM umbrella status calls W1-CM-T pending while the dedicated contract and current V4 publication source show later implementation. EA-4's header likewise says no implementation, while the ordinary pipeline calls its real finalization transition. These are status/lineage corrections, not requests to change frozen semantics.
- Optimizer certificate-or-audit-rerun wording needs a successor amendment: fresh candidate audits do not independently establish source-to-candidate correspondence. Deterministic charged exhaustion, operational interruption, pre-audit available authority and checked O0 also need exact successor wording before consumption.
- Interpreter caps currently produce deterministic oracle `String` errors. That is not evidence they are Loom failures. Before successor conformance use, inspect the caller/runner and require the separate observation-stop/prefix contract and completed-case rules. No caller-wide bug or full outcome compatibility is claimed.
- Primitive discrepancy prose describes old generic wrapping behavior; current profile/evaluator distinguish explicit checked/wrapping/saturating families. Full name-resolution-to-native reconciliation still needs its owning gate.
- R1, V4 topology, final EffectAudit and isolated MG keep their existing scopes. UL remains unavailable. Isolated semantic fixtures and test-only backend paths are not source-language vertical completion.

## 6. Conformance assessment scope and combined obligations

[Assessment ledger](LOOM_CONFORMANCE_ASSESSMENT_v0.4.0-draft.5.tsv) is a new triage snapshot, not a replacement for the generated migration table. All 185 generated migration statuses remain `REVALIDATION_REQUIRED`. Prior results are referenced through exact hashed migration records, retaining old source/test/commit labels as historical candidate evidence rather than unchecked live-path assertions.

Every row has a version/requirement/digest/profile/variant/claim key, exact original trigger/gate routing, scoped gates, next action and explicit execution surface. Detailed source observations appear only where exact ranges were inspected. Other rows say `NOT_ESTABLISHED`; they do not copy old status into a present conformance conclusion.

Decision-relevant combined clauses are split without an exhaustive future-profile cross-product. In particular:

| Obligation | Triage with dynamic capability disabled |
| --- | --- |
| Local static model resolution/specialization/erasure | APPLICABLE_ON_ADMISSION |
| Explicit rejection of unsupported dynamic requests | APPLICABLE_ON_ADMISSION; rejection trace still requires evidence |
| Successful enabled dictionary lifecycle | CAPABILITY_NOT_ACTIVATED; not a pass |
| Ordinary closures and indirect calls | Still applicable independently of dictionaries |

GEN-004/007, PIPE-004, CHECK-006, STORE-002, COST-002, EVOL-002 and CONF-003/004 also have explicit split scopes for baseline versus extension, frozen instrumentation versus successor API, or different release claims. Residual named obligations remain covered; narrow evidence cannot certify siblings. `APPLICABLE_ON_ADMISSION` is a route, not evidence that the profile is currently executable. Conditional capability rows are not activated by this proposal, not declarations that no corresponding historical code exists.

`INTERRUPTED` and `INCONCLUSIVE` are valid result values, separate from applicability and review progress. No execution occurred in Batch A, so neither is fabricated from old logs; every present result is `NOT_RUN`. No reuse is accepted. Completed conformance gates cannot be satisfied by matching finite prefixes alone.

FN-006 now has two rows with one unchanged requirement digest: DESIGN_TARGET_TRACKING is applicable at A0-IMPACT/A0-ADOPT and binds the accepted matrix rows for cata, ana, hylo, para and apo; ENABLED_LIBRARY_SUBPROFILE stays conditional at W7-RECURSION. The documentary observation is not a compiler pass.

## 7. Finite blockers and next actions

### Owner adoption decision blockers

1. Actual owner decision, identity/date/reference and effective authority boundary are unset.
2. The proposed dispositions and initial triage still require owner acceptance or revision.

No additional language-scope contradiction was established by this bounded inspection. That is not a global proof of contract compatibility. All uninspected current implementations remain visibly unestablished; a concrete adoption-relevant conflict found later must be surfaced rather than concealed as a future task.

### Later consumer and release blockers, not reasons for another umbrella draft

- W0-B routing cannot activate until authorized and verified; missing/conflicting routing blocks affected actions.
- D03/D05/D10/D12 need scoped status reconciliation; D08/D09 need optimizer successor amendments; D11 needs interpreter outcome/caller reconciliation before its successor claim.
- W0/W1 baseline consumers require the applicable source-bound evidence. Detailed test commands are selected from their actual owning contracts in a separate execution directive.
- R1 closure, A0-CAPACITY and W1-EA precede separately authorized atomic V5/EffectAudit cutover; UL and backend reopening remain later real gates.
- Foundation release subset/thresholds and all completed source/interpreter/JIT evidence remain missing for that claim. Public Language, dynamic capabilities, imported authority and AOT retain their separate requirements.

Recommended next step: owner reviews this pending payload and its ledger decisions. Do not implement the amendments, activate routing, run compiler matrices or change R1 while awaiting that decision.

### Frozen-byte and independent-review safeguards

All STATUS_ONLY_RECONCILIATION dispositions use separately identified successor status overlays or versioned addenda. Frozen/hash-bound predecessor bytes remain byte-identical. An in-place historical edit requires an explicit version/migration decision and re-binding every dependent authority; no such edit is authorized here. D08/D09/D11 likewise require separately identified successor-compatible versions, not silent rewriting of their old contracts.

The target/adoption-direction decision may proceed if no unresolved semantic meaning/scope conflict exists. Source-dependent disposition observations remain PROPOSED_FOR_OWNER_REVIEW and pending independent source adjudication. The owner may select the target while explicitly leaving those observations pending. Supplying an annex is not independent approval; missing source adjudication is not a demand to re-audit all 185 implementations before selecting the destination.

**Pending source adjudication does not weaken a conservative successor disposition.** The owner may select the target while D08, D09, or D11 source observations remain pending only by retaining their proposed successor migration boundaries as the operative minimum: the named successor consumers remain blocked until the applicable amendment, adapter/contract reconciliation, and required evidence are independently established. Pending source adjudication is not NO_CONFLICT_FOUND, accepted evidence reuse, implementation authorization, or permission to fall back to the older conflicting rule. A later relaxation or replacement requires a new identified ledger revision and review.

## 8. Exact ledger schemas

Both TSVs use UTF-8, one header row, tab delimiters and LF record endings. JSON-valued cells use JSON escaping; empty approval-reference cells are the only permitted missing required values. References include exact current file hashes and optional inclusive inspected line ranges. Test-source presence is not test execution. No row may contain an approval inferred from this preparation.

### Dispositions — loom.derived-contract-disposition.v1

Key: `(revision, disposition_id)`. Requirements and controlling clauses are JSON arrays of ID/digest records. Contract/source/test references are JSON arrays of path/hash/kind/optional-lines records. `blocked_consumer_gates` is the exact semicolon-separated set of successor-consumer gates blocked by this disposition, not every implicated historical gate. D01 blocks W1-CM-V5 only; R1-CLOSE retains its original independent prerequisites. Inspection scope is bounded and not a global acceptance proof.

Columns (exact order):

```text
schema_version
revision
disposition_id
subject
contract_refs_json
old_authority_scope
successor_requirements_json
controlling_requirements_json
proposed_disposition
successor_compatibility
observation
source_refs_json
test_refs_json
execution_surface
inspection_scope
blocked_consumer_gates
blocker_class
next_action
review_state
approval_ref
```

Declared enum values:

```json
{
  "proposed_disposition": [
    "DEFERRED_CAPABILITY",
    "DERIVE_AT_OWNING_GATE",
    "PRESERVE_FROZEN_SCOPE",
    "STATUS_ONLY_RECONCILIATION",
    "SUCCESSOR_AMENDMENT_BEFORE_USE"
  ],
  "successor_compatibility": [
    "ADAPTER_OR_CONTRACT_RECONCILIATION_REQUIRED",
    "AMENDMENT_REQUIRED",
    "IMPLEMENTATION_AND_EVIDENCE_REQUIRED",
    "NO_CONFLICT_FOUND_IN_INSPECTED_SCOPE",
    "OWNING_CONTRACT_REQUIRED",
    "REQUEST_PATH_EVIDENCE_REQUIRED",
    "ROUTING_AND_EVIDENCE_DECISIONS_REQUIRED",
    "STATUS_DRIFT",
    "STATUS_DRIFT_WITH_BOUNDED_SOURCE_EVIDENCE",
    "SUCCESSOR_REVALIDATION_REQUIRED"
  ],
  "execution_surface": [
    "ORDINARY_PRODUCTION",
    "PRIVATE_SHADOW",
    "LOWER_LEVEL_TEST_ONLY",
    "SEMANTIC_ONLY",
    "ABSENT",
    "UNESTABLISHED"
  ],
  "inspection_scope": [
    "BOUNDED_CLAUSE_SOURCE",
    "CONTRACT_ROUTING_ONLY"
  ],
  "blocker_class": [
    "LATER_CONSUMER",
    "OWNER_DECISION"
  ],
  "review_state": [
    "PROPOSED_FOR_OWNER_REVIEW"
  ]
}
```

### Assessment — loom.conformance-assessment.v1

Key: `(specification_version, revision, requirement_id, profile, capability_variant, claim_scope)`. `profile`, `activation_trigger`, `first_gate` and `evidence_gates` reproduce the accepted profile row. `scoped_gates` governs the assessed obligation route without editing the gate graph. For scoped/conditional rows, `next_action` begins `Scoped route: <scoped_gates>. Scoped trigger: <condition/obligation>`. These scoped fields govern the next action. The inherited `activation_trigger`, `first_gate` and `evidence_gates` remain exact parent-profile metadata; they do not delay an earlier scoped obligation or create an extra prerequisite. `historical_evidence_ref_json` resolves to the hashed generated migration row by requirement ID; it does not assert that every historical free-text citation is a live file.

`source_refs_json` may also bind a `DOCUMENT_SOURCE` for the explicit DOCUMENTARY tracking surface; this is not implementation evidence. No source references means no current-source observation was established, not an absent implementation. `NONE_ESTABLISHED_IN_ROUTING_TRIAGE` describes the limits of this preparation, not proof that no adoption issue can exist. Future evidence revisions must define any additional vocabulary explicitly; do not mutate this adopted snapshot in place.

Columns (exact order):

```text
schema_version
revision
specification_version
requirement_id
requirement_sha256
title
profile
capability_variant
claim_scope
obligation
applicability
activation_trigger
execution_surface
current_observation
prior_recorded_status
assessment_progress
evidence_decision
outcome
first_gate
evidence_gates
scoped_gates
controlling_requirements_json
disposition_ids
source_refs_json
test_refs_json
historical_evidence_ref_json
observation_limit
reason
next_action
adoption_blocker
approval_ref
```

Declared enum values:

```json
{
  "applicability": [
    "APPLICABLE_ON_ADMISSION",
    "BLOCKED_BY_RELEASE_SCOPE",
    "CAPABILITY_NOT_ACTIVATED"
  ],
  "execution_surface": [
    "ORDINARY_PRODUCTION",
    "PRIVATE_SHADOW",
    "LOWER_LEVEL_TEST_ONLY",
    "SEMANTIC_ONLY",
    "ABSENT",
    "UNESTABLISHED",
    "DOCUMENTARY"
  ],
  "current_observation": [
    "BOUNDED_IMPLEMENTATION_OBSERVED",
    "NOT_ESTABLISHED",
    "SUCCESSOR_EVIDENCE_NOT_ESTABLISHED",
    "UNAVAILABLE_BOUNDARY_OBSERVED",
    "DOCUMENTARY_TRACKING_OBSERVED"
  ],
  "assessment_progress": [
    "ROUTING_TRIAGED"
  ],
  "evidence_decision": [
    "NEW_EVIDENCE_OR_REUSE_REVIEW_REQUIRED"
  ],
  "outcome": [
    "PASSED",
    "FAILED",
    "BLOCKED",
    "NOT_RUN",
    "INTERRUPTED",
    "INCONCLUSIVE"
  ],
  "adoption_blocker": [
    "NONE_ESTABLISHED_IN_ROUTING_TRIAGE"
  ]
}
```

### Cross-field invariants for this triage revision

- A separately applicable documentary, baseline or disabled-request rejection obligation cannot be marked CAPABILITY_NOT_ACTIVATED because a sibling implementation is unactivated.
- PASSED cannot coexist with ROUTING_TRIAGED-only progress or NEW_EVIDENCE_OR_REUSE_REVIEW_REQUIRED. Batch A permits only NOT_RUN; it defines no narrower conformance meaning of PASSED.
- INTERRUPTED is an operationally stopped attempt, not semantic failure or conformance success. INCONCLUSIVE cannot satisfy a completed-case evidence gate. These are reserved outcome vocabulary for later separately identified evidence revisions, not executions fabricated in this triage.
- A nonempty approval_ref requires a corresponding actual decision in a later identified decision/evidence record. All Batch A approval cells remain empty; never back-fill an immutable adopted triage snapshot.
- BOUNDED_IMPLEMENTATION_OBSERVED requires exact bounded source references and a nonempty explicit observation limit. DOCUMENTARY_TRACKING_OBSERVED requires exact document references on the DOCUMENTARY surface and never grants implementation conformance.
- When scoped_gates differs from inherited evidence_gates, next_action must use the exact scoped route and an explicit scoped trigger. An earlier parent review may be discussed as metadata but cannot silently replace that scoped action.
- CAPABILITY_NOT_ACTIVATED actions use neutral capability/claim language. Source-request rejection language is allowed only for the five explicitly identified dynamic request-capability rows; it is not invented for GFP, storage, sharing, optimizer or reuse mechanisms.
- D01 blocked_consumer_gates is W1-CM-V5. No successor disposition installs a new R1-CLOSE prerequisite.

The external schema and disposable checker implement these documentary checks only. They do not implement a conformance workflow engine or authorize any future outcome transition.

Validation acceptance: exact columns and widths; no duplicate keys; all required values; exact 185-ID set and matching normative digests; valid original/scoped gates; explicit profile/variant/claim/trigger; valid enums; resolvable exact contract/source/test/historical references; honest empty-source handling; all approval cells blank; all outcomes NOT_RUN; the specific baseline/disabled/enabled splits above; exact ledger hashes in the pending record. A disposable read-only checker is sufficient; no repository verifier/policy is broadened.

## 9. Current source observation inventory and limits

This inventory binds the files referenced by the new ledgers. Only cited ranges were inspected in detail. Whole-file hashes establish observation identity, not complete code review or complete execution-input closure. One read-only subagent checked the interpreter-limit boundary; the primary independently read its decisive contract/source ranges. Additional bounded subagents reviewed the three artifacts and prepared the disposable schema checker. No compiler/native tests, broad caller audit, dependency fetch or web research was performed for Batch A.

| Repository-relative input | SHA-256 |
| --- | --- |
| `docs/audits/LOOM_CONFORMANCE_MIGRATION_v0.4.0-draft.5.tsv` | `46343c61bfc0e0d5fe595d14c232c232b656f70c2a406d017e935b370b086bcc` |
| `docs/audits/LOOM_DERIVED_CONTRACT_IMPACT_v0.4.0-draft.5.md` | `afd022bd1ed00e5366817f7cf6be943535a0978f8b39dfb5a0405399d424e8aa` |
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
| `docs/compiler/USAGE_LINEARITY_AUDIT.md` | `75b37d13c027279a39138b7ecc93b8e71261e7f87426af64219e314c1c28a3ef` |
| `docs/compiler/USAGE_LINEARITY_AUDIT_CONTRACT.md` | `11d13cc9dcfeceb7ec2aa15881d548c1f96d5b69550433c34a7e6e5926aaa081` |
| `docs/compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md` | `a75405e0f24be026b9ff4b80ec79ee86cf5fb1a41f4888c4074c990c20e4e2a8` |
| `docs/compiler/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md` | `9f7ebe56948124c4bcea5621df8e99248e692210b9ed315db2b5789a1d260c23` |
| `docs/roadmaps/LOOM_PRIMITIVE_RESTORATION_MATRIX_v0.2-draft.3.md` | `017d233b0e5d2865c09b6c6f76191525691bf906f1611472823cb5ce90b7cede` |
| `docs/roadmaps/LOOM_SUCCESSOR_ADOPTION_AND_CONFORMANCE_PLAN_v0.1.md` | `526fb370266420de37b1dd7ce5733018343f11dfbdf262b94ee72e5dfb83df0a` |
| `src/compiler/callable_materialization.rs` | `6ae6cca51e53c3004211700f4fb1b857616c7ac485ecd4798f8e05f617f3d22e` |
| `src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_private_candidate.rs` | `24dac3a2fd8ab545ceffc36d2ffda6b12f7faa6c97963bfea6f226d7e13f485d` |
| `src/compiler/effect_resolution/effect_endpoint/propagation/applicability/finalization/behavior/publication.rs` | `bf694321104de485a2ec98fa8506cbbcba081247a07339fadf5aee0b71c58c12` |
| `src/compiler/effect_resolution/effect_endpoint/propagation/applicability/finalization/behavior/publication/tests.rs` | `fce033565d5eed362a549d17984d5ffb36ebef50dd3f0579e61d55120e378de8` |
| `src/compiler/pipeline.rs` | `0e8b4d1add8429a270555e7973fb5397c38224d68cb3b06d4b2ea8c659e078e0` |
| `src/compiler/primitive_semantics.rs` | `7aba1ee60411f8a9d10eb1f2781ecf110ec76a26c197ba7742ce2a3e4e36694a` |
| `src/compiler/runtime_contract.rs` | `354a27438f29d3f4be200c02acfd5a1c32de240778f3b7a98f0edcf5aabfcd5a` |
| `src/compiler/semantic_signature.rs` | `bcbeef0e4f6c96f566423c7de99765d4d955be58343dbaa2684e146511fa48e1` |
| `src/lir/interpreter.rs` | `b113c84cb8ed30ae7b349d97735c2ee36426e9c8cf1d81cadfa2af532fbb7fa2` |
| `tools/master_graph_types/src/bool_monoid_crucible.rs` | `700c7ca924bfd1754401c318534f866a0f20eb883b8bfe981df80677edee3539` |
| `tools/master_graph_types/src/snapshot.rs` | `bb02cda39d56fc8803db122c2c3c73356b92daa4a2b348ac1b823f24fd37605c` |
| `tools/verify_loom_successor_package.py` | `21b08a5a187bf788f101360d2e4341e9b29be8cbee22828930d3fadcc4af3bee` |

Original batch-a-r1 preparation context: `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`, branch `codex/w1-cm-t-r2` with 70 pre-existing modified/untracked files. Real index SHA-256: `f8893fb43c825b863c6007a93b83cb0c0add3ced8449d01f9c689fab98bf72cd`. Dirty source is identified by the hashes above, not assumed equal to HEAD.

Repository architecture routing was consulted. The verifier planner has no `successor-docs/edit` lane; explicit disposable checks are used without changing verification policy. The accepted package's document-table verifier remains non-adopting. The original r1 preservation checks covered pre-existing dirty files, branch/HEAD and the real index separately from source-observation or execution-completeness claims, except the then-authorized delegation-policy paths described below. The present r2 correction preserves those policy files too.

Batch A creates only the pending record and two TSV ledgers. Verification scripts/receipts stay outside the worktree. No compiler source/test, frozen contract, accepted adoption-package input, manifest/lockfile, toolchain, global configuration, index or production reachability is changed.

Separately during the original batch-a-r1 preparation, the owner requested more routine delegation, adaptive model/effort selection including Astra, and local subjective performance logging. Those authorized changes are confined to `AGENTS.md`, repository-local `.codex/config.toml` and agent TOMLs, and `docs/tooling/LOOM_DELEGATION_OBSERVATIONS.md`; they are not adoption inputs or compiler authority. Official OpenAI documentation was consulted for that configuration-only task. The delegation logs remain outside Git. Preservation evidence distinguishes these explicit policy edits from the untouched pre-existing compiler/R1 work.

## 10. Bounded r2 correction and complete handoff

The pending owner record already existed before this review; its r1 SHA-256 was `48a3c210a5f9a39916517ba5be4f84db9c4f5928d996d49f1abb363222621cfe`. The reviewer received the earlier preparation review instead. This handoff supplies the actual final pending payload, not another copy of that review.

Correction checkpoint: `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`, branch `codex/w1-cm-t-r2`, with 76 existing dirty/untracked paths. Only these three Batch A documents are revised in this checkpoint. Delegation policy/configuration and all other pre-existing work are unchanged; HEAD and the real index remain unchanged. The old r1 document/ledger bytes are preserved in external preimages. No adopted snapshot exists and no approval is created.

External handoff directory: `C:\Users\gregg\Loom-Batch-A-Review-2026-09-07-r2-final\`.

- `schema.json` SHA-256: `25e62e604841c571f2f857ec4abd11f7749ddd6a764a779c4c2e4a088d40bb5e`.
- `SOURCE_EVIDENCE_ANNEX.md` SHA-256: `e32675da9e190364a049f81fa0f69f059c85447377c35a56e6c47102f93e06d3`.
- `evidence_inventory.json` SHA-256: `a3da7941ba456a2afd4a3fc6c2035ea40d92b791df11154fba542c84bf41c51e`.

The handoff supplies bounded cited ranges in the annex and exact complete file copies alongside it for D08/D09/D11 plus the FN-006 matrix. Other observations explicitly remain pending independent source review. Hashes identify supplied bytes, not review completeness. The final external `validation.json` and handoff inventory bind all three final artifact hashes. They are downstream evidence and are deliberately not hashed back into this record, avoiding a record/receipt cycle. The checker source is included so the documentary negative fixtures can be independently rerun. No compiler or native tests are part of this correction.
