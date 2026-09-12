# Loom successor adoption and conformance plan v0.1

Date: 2026-09-07  
Status: PROPOSED EXECUTION PLAN — not owner adoption, contract amendment, conformance approval, or implementation authorization  
Workspace: `C:\Users\gregg\Loom-release-repair`

## 1. Recommendation and planning boundary

Plan all three tracks now, at different depths:

1. **Owner adoption:** specify the exact decision package, authority boundary, and installation procedure.
2. **Derived contracts:** turn the existing impact assessment into concrete, owner-reviewable dispositions for the first affected contract families.
3. **Conformance:** establish complete requirement triage and a small, source-bound first evidence batch; leave later implementation directives to their owning gates.

Do not produce another language architecture draft, repeat the entire compiler roadmap, or require all 185 requirements to be implemented before adopting the target. Adoption selects the intended destination and migration rules; it does not certify that the compiler has arrived there.

This plan creates no new roadmap gates. The checkpoint labels below are work batches mapped to existing gates. Approval of this plan would not, by itself, execute those gates. Each batch has a bounded deliverable and stop point.

### Current facts versus work still to do

| Item | Current disposition |
| --- | --- |
| Draft.5 architecture and maintenance delta | Independently reviewed; accepted for owner adoption review |
| Owner adoption decision | Not recorded by this task |
| Derived-contract impact | Proposed mappings exist; concrete approved dispositions still needed |
| Successor conformance | All 185 migration rows remain `REVALIDATION_REQUIRED` |
| R1 | Existing frozen authority and instrumentation exception remain in force |
| Ordinary compiler pipeline | EffectAudit completes; ordinary lowering returns `UsageLinearityAuditUnavailable` |
| V5/EffectAudit cutover, UsageLinearity, target/backend reopening | Not authorized by this plan |

The current pipeline observation was checked in `src/compiler/pipeline.rs` while preparing this plan. Broader observations below come from the existing impact assessment, not a new complete source audit or test execution.

## 2. Exact review subject and preserved authority

The adoption subject is the **resulting package**, not the original ZIP alone:

| Evidence | Exact identity |
| --- | --- |
| Base archive: `Loom-v0.4.0-draft.5-adoption-review.zip` | SHA-256 `6932b2da567f6ed474b58309ac167f53b3d8cada0ce2926d117ca84f8fd69c9f` |
| Accepted delta: `Loom-draft5-maintenance-delta-2026-09-07.zip` | SHA-256 `c366db419f6e1c2834712fde927b6946331bc487fb5cd8b38e12a77a7d8dd41b` |
| Resulting target: `LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.4.0-draft.5.md` | SHA-256 `8edcf5785f056e4a737f7304f11d809e04a130d9194738047f769259265af47b` |
| Complete resulting inventory | Twelve exact path/size/hash entries in the delta's `DELTA.json`, field `resulting_adoption_package_inventory` |

The archives currently reside in `C:\Users\gregg\Downloads`. Their locations are conveniences; the hashes and complete inventory identify the reviewed bytes. The twelve entries include ten documents/tables and two verifier/test files; they do not all have the same normative authority.

The twelve current files were checked against that inventory for this plan. The accepted review reports 44 distinct focused tests; its captured rerun is the same 44, not 88. Those are prior verification results, not newly executed compiler tests.

Primary planning inputs:

- [Target Draft.5](../spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.4.0-draft.5.md), especially `TARGET-AUTH-005`, `TARGET-EVOL-003`, and the adoption/migration sections.
- [Development roadmap](LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.3-draft.3.md) and [gate registry](LOOM_DEVELOPMENT_GATE_REGISTRY_v0.3-draft.3.tsv).
- [Adoption package](../audits/LOOM_SUCCESSOR_ADOPTION_PACKAGE_v0.4.0-draft.5.md) and [derived-contract impact](../audits/LOOM_DERIVED_CONTRACT_IMPACT_v0.4.0-draft.5.md).
- [Requirement profile map](../spec/LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.3-draft.3.tsv), [digests](../spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v0.4.0-draft.5.tsv), [change manifest](../audits/LOOM_REQUIREMENT_CHANGE_MANIFEST_v0.3.2_to_v0.4.0-draft.5.tsv), and [migration baseline](../audits/LOOM_CONFORMANCE_MIGRATION_v0.4.0-draft.5.tsv).
- [Primitive restoration matrix](LOOM_PRIMITIVE_RESTORATION_MATRIX_v0.2-draft.3.md).

Preserve v0.3.2, its manifests/verifier, historical evidence, and frozen lane contracts. A larger version number, a reviewer GO, or `DOCUMENT_TABLES_VERIFIED` is not an owner decision. Newer target adoption must not silently reinterpret an already-frozen R1 transaction.

## 3. Recommended sequence and review stops

| Batch | Existing gate alignment | Bounded result | Stop / authority required |
| --- | --- | --- | --- |
| A. Prepare the decision package | A0-PACKAGE; A0-IMPACT | Exact inventory, proposed adoption payload, initial contract dispositions, complete conformance triage | Owner reviews proposed decisions; no authority activation |
| B. Record the owner decision | A0-ADOPT | Approved/rejected/deferred documentary decision bound to exact inputs | Explicit owner decision required; no inferred approval |
| C. Install selected authority routing | W0-A; W0-B | Fresh census and bounded routing installation preserving old authority | Separate installation authorization; no compiler implementation |
| D. Run the first conformance evidence batch | W0-C; W0-RT0; W0-D; W0-E | Source-bound baseline results and reviewed evidence decisions | Exact owning-contract test plan approved before execution |
| E. Revalidate semantic boundaries | W1-SIG; W1-CM; W1-EA | Role-specific signature, V4 callable, and final EffectAudit evidence | Stop before W1-CM-V5, W1-UL, or backend reopening |

Conformance inventory and source inspection can help prepare Batch A before adoption, but cannot grant adopted conformance status. Execute the roadmap's prerequisite graph; this table does not substitute an alternate ordering.

`A0-CAPACITY` is separate diagnosis after `A0-IMPACT`, not an invented prerequisite for owner adoption. Its applicable bounds are required before capacity-sensitive migration. `R1-CLOSE` remains an independent existing lane. Neither is completed by document work.

### Minimal planned artifacts

Prefer three small durable artifacts, with exact version/schema headers:

1. `docs/audits/LOOM_OWNER_ADOPTION_RECORD_v0.4.0-draft.5.md`
2. `docs/audits/LOOM_DERIVED_CONTRACT_DISPOSITIONS_v0.4.0-draft.5.tsv`
3. `docs/audits/LOOM_CONFORMANCE_ASSESSMENT_v0.4.0-draft.5.tsv`

These are proposed future paths, not files created by this plan. Start the owner record as explicitly `PENDING_OWNER_DECISION`. Link existing reports rather than copying the full review history into it. Keep logs, receipts, scratch fixtures, and ZIPs outside the worktree. Add a later publication attestation only if publication is separately authorized.

## 4. Batch A/B — owner adoption record

### 4.1 Decision payload

Prepare a plain documentary record binding:

- Exact target version, full-file digest, `loom-requirement-sections-v2` parser schema, and verifier identity.
- Complete path/size/hash inventory for the coordinated target, roadmap, gate/profile maps, requirement inventories, restoration matrix, and associated evidence tooling.
- Base archive, accepted delta, resulting postimages, and independent review references. Do not treat a reviewer's package-only check as live Git/index verification.
- Exact disposition-ledger and conformance-assessment revisions/digests approved by the owner.
- Authority being superseded for future development, authority deliberately retained for frozen lanes, and the effective boundary of that coexistence.
- Adopted scope choices, unresolved implementation/release gates, and every relevant unresolved owner decision.
- Actual owner decision identity, date, outcome, and any explicit conditions. Leave these unset until the owner decides.

Do not bind a proposed record to its own future containing commit. Fix the payload first; a subsequent attestation can bind its digest to an actual commit and a tag resolved to an immutable object. No signing service or new compiler artifact type is needed.

### 4.2 Decisions to put in front of the owner

Present a short decision list rather than asking for blanket approval of every future mechanism:

1. Adopt the exact coordinated Draft.5 package as the successor target, subject to its explicit migration boundaries.
2. Approve the concrete contract dispositions and conformance triage, including known missing implementation rather than disguising it as conformance.
3. Confirm the selected scope: local static algebra belongs to Public Language; complete runtime dictionaries are separately gated; global/Lean authority is separate; ordinary callable obligations remain required.
4. Confirm that Foundation is a narrower owner-pinned claim. Its exact minimum must be fixed before choosing release tests; an incomplete Foundation contract blocks that release claim, not umbrella adoption.
5. Confirm frozen-lane coexistence: R1 remains under its existing authority; I3, V5 publication, UsageLinearity, and backend reachability require separate directives.
6. Select the documentary activation method and authorize only the corresponding bounded routing installation.

An unresolved question affecting the meaning or applicability of the adopted profile is a decision blocker. A deliberately deferred mechanism with a named owning gate is not automatically an adoption blocker. Do not convert every future design question into an umbrella review cycle.

### 4.3 Proposed labels versus effective authority

Recommended minimal-churn approach: adopt the exact reviewed content **by reference in the owner record**, preserving the proposal files and their hashes as evidence. The record must state how their historical `PROPOSED` / `NOT adopted` labels are superseded for the selected scope. Until that explicit decision, those labels remain literally true.

During W0-B, make current routing unambiguous: consumers see the owner selection together with the bound content, not an unexplained draft filename. If installed tooling instead requires promoted files or changed table statuses, propose that exact mechanical promotion separately, regenerate affected inventories, and record an old-to-installed crosswalk. Do not silently rename Draft.5 to a final version or change its bytes during ratification.

Document-table verification should continue to mean document consistency; it must not start emitting adoption approval merely because routing changed. Preserve the old verifier's exact historical subject. No permissive fallback from an unrecognized successor version to the old package is acceptable.

### 4.4 Acceptance and publication boundaries

Batch A is complete when all 185 requirements are accounted for, affected contracts have reviewable dispositions, relevant decision blockers are explicit, and the exact package is reproducible. Batch B is complete only after the owner selects an outcome bound to those bytes.

Git persistence is separate. The working tree already contains unrelated dirty R1 work. Do not obtain a supposedly clean adoption commit by staging everything, stashing, resetting, or moving that work. If the owner later requests a commit/tag, first propose an exact path/index-preservation procedure. A package identity can be reviewed now without claiming a clean source checkpoint.

## 5. Concrete derived-contract dispositions

### 5.1 Ledger contract

For each affected contract or clearly bounded family, record:

`path + current hash; clause/range; successor requirement IDs and digests; controlling clauses; lane/profile; source and test evidence; proposed disposition; reason; owning gate; acceptance evidence; unresolved decision; review/approval reference`.

Recommended disposition vocabulary:

- `PRESERVE_FROZEN_SCOPE`: retain exact current authority; revalidate before a successor consumer relies on it.
- `STATUS_ONLY_RECONCILIATION`: repair descriptive lineage/routing text without changing semantic rules.
- `SUCCESSOR_AMENDMENT_BEFORE_USE`: name the narrow incompatible clause and amendment gate.
- `DERIVE_AT_OWNING_GATE`: no complete current contract; defer detailed design to its authorized checkpoint.
- `BLOCKED_BY_DECISION`: concrete unresolved scope or semantic conflict.
- `DEFERRED_CAPABILITY`: not activated in the selected claim; preserve its future obligations.

These are proposed planning labels, not a new compiler enum or proof state. Keep proposal and owner approval separate. Equal requirement text does not settle compatibility with changed controlling clauses; equal file hashes only establish unchanged bytes.

### 5.2 First disposition batch

The following is the recommended starting set, derived from the existing impact report. Confirm the exact clauses and current hashes before marking any row reviewed. All contract paths below are under `docs/`.

| Contract family / initial evidence | Recommended bounded disposition | Gate and closure evidence |
| --- | --- | --- |
| `compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md`; `compiler/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md` | Preserve frozen R1 scope, accounting exception, and separate private/cutover authority. Record coexistence, not a target-driven repair. | R1-CLOSE; W1-CM-V5. Exact frozen repair gates; later atomic migration authorization. |
| `audits/SEMANTIC_SIGNATURE_W1SIG.md`; `src/compiler/semantic_signature.rs` | Preserve implemented signature authority; revalidate reachable executable roles and actual downstream table requirements. Do not fabricate environment entries or redo W1-SIG. | W1-SIG; W2-ID. Role completeness, valid references, declaration/content identity distinctions. |
| `compiler/CALLABLE_MATERIALIZATION_CONTRACT.md`; `compiler/CALLABLE_MATERIALIZATION_W1_CM_T_TRAVERSAL_CANDIDATE_RECOVERY.md` | Separate stale umbrella status from frozen traversal/candidate semantics. Propose only a status correction now; reserve exact V5 correspondence for its owning gate. | W1-CM; W1-CM-V5. Current lineage, occurrence identity, traversal-kind and production V4 evidence. |
| `compiler/EFFECT_AUDIT_CONTRACT.md`; `compiler/EFFECT_AUDIT_EA4_FINALIZATION.md` | Preserve final semantic authority. Map new policy-role, source/behavior, receipt, and reuse obligations without retroactively changing frozen bytes. | W1-EA; W1-OPT. Exact consumer projection and correspondence evidence; fresh audits alone are not preservation. |
| `compiler/USAGE_LINEARITY_AUDIT_CONTRACT.md`; `compiler/USAGE_LINEARITY_AUDIT.md` | Preserve contracts and explicitly retain unavailable implementation status. Future obligations include transitive roots, callable guarantees, and semantic discharge. | W1-UL. Genuine implementation and rejection tests before physical planning. |
| `compiler/CERTIFIED_OPTIMIZER_PHASE_CONTRACT.md` | Successor amendment before use: distinguish available pre-audit authority, audit validity versus transformation preservation, deterministic ceilings versus wall-clock interruption, and checked OriginalRetained. | W1-O0; W1-OPT; W1-OPT-DEMO. Bounded amendment and implementation directives reviewed separately. |
| `compiler/LIR_REFERENCE_INTERPRETER_CONTRACT.md` | Reconcile ordinary-path status with the UL stop; preserve deterministic logical limits and bounded interpreter coverage. | W0-E; W1-INTEGRATION. Lower-level evidence stays labeled lower-level until canonical source reachability exists. |
| `compiler/RUNTIME_FFI_SPEC.md`; `compiler/PRIMITIVE_SEMANTICS_AND_STATUS_SPEC.md` | Preserve bounded ABI; classify old discrepancy text using actual source/tests. Do not infer complete String/general-FFI/AOT support or present historical bugs as current without evidence. | W0-RT0; W0-D. Exact ABI, result/failure, cleanup and primitive semantics evidence. |
| `compiler/SEMANTIC_IDENTITY_SUBSTRATE_SPEC.md`; integrated MG fixtures | Revalidate integrated substrate; do not remerge MG or equate it with global compiler resolution. | W0-C; W2-ID; W4-MG-BRIDGE. Schema, canonical-byte collision checks and controlled fixture evidence. |
| Future local algebra, generic specialization, AVS and VectorFold contracts | Derive only at owning gates. Identify required contracts now; do not draft their full implementations in this adoption batch. | W2-ALG; W2-GEN; W2-AVS; W2-VF. Preserve local/static versus dynamic/global scope and required failure/ownership contracts. |
| Dynamic dictionaries, borrowed-return extensions, global/Lean import, Rational and AOT | Preserve capability obligations; defer concrete mechanisms to activation. No silent widening of existing noescape/promotion-only profiles. | W4-DYN; relevant profile gate; W4-MG-BRIDGE; W4-LI1; W5-RAT; W6-AOT. Exact contracts before claims. |

Also map target-wide source-input closure, policy roles, retry/child accounting, and actual-artifact identity to their owning contracts. These are cross-cutting disposition questions, not permission to replace the current R1 meter or add a universal certificate/store framework.

Before adoption, settle how every identified conflict is isolated or scheduled. A successor amendment may remain unimplemented if no newly authorized consumer can use the conflicting old contract under the new claim. Do not blanket-grandfather incompatible behavior as conforming.

## 6. Conformance migration without losing historical evidence

### 6.1 Preserve the generated baseline

The existing successor migration TSV is generated by `tools/verify_loom_successor_package.py`. Its 185 rows currently say `REVALIDATION_REQUIRED` and retain prior evidence. Do **not** hand-edit successful statuses into it: regeneration would replace them, and the current verifier checks exact generated postimages.

Use the proposed assessment ledger for reviewed decisions and evidence. Preserve the old conformance matrix and the generated successor baseline. Later, if an adopted conformance projection or new status schema is needed, approve that small tooling/schema change explicitly, including replay tests and historical preservation. Do not turn today's document verifier into an unreviewed conformance authority.

### 6.2 Separate dimensions instead of one optimistic status

Each assessment should bind at least:

- Requirement version, ID, normative digest, and relevant controlling-clause digests.
- Profile/capability/variant and activation condition; gate and owning contract.
- Implementation observation: current, partial, missing, historically implemented, or uncertain.
- Assessment progress: not assessed, in progress, or reviewed.
- Applicability decision: applicable, capability not activated, justified inapplicable, or blocked.
- Evidence decision: candidate reuse, accepted reuse with exact justification, new execution required, insufficient, or stale.
- Result for the scoped claim: passed, failed, blocked, or not run; exact review reference.
- Source/input closure, test selection and receipt identities, limitations, and next action.

Use an explicit composite row key such as `(version, requirement_id, profile, capability_variant, claim_scope)`. One requirement may need multiple rows; count coverage by distinct requirement ID, not total rows. A passed narrow variant must not erase a failed or untested sibling. Not activated is not passed. Historical implementation is not planned fiction, and is not automatically current conformance.

The existing 119 text-retained, 46 revised, and 20 added comparison rows guide triage only. Retained text can acquire different meaning through controlling clauses or applicability. Do not bulk-transfer its evidence.

### 6.3 Complete triage now, bounded execution later

For Batch A, give all 185 requirements an explicit owner-reviewable route: relevant claim, current evidence pointers, reuse/new-evidence decision proposal, owning contract, and gate. It is acceptable for a known missing feature to remain visibly unimplemented with a concrete owning gate. It is not acceptable to leave an adoption-relevant scope decision disguised as a future implementation task.

For evidence execution, start with the existing foundational gates rather than the most impressive demo:

| Evidence batch | Scope | Required distinction |
| --- | --- | --- |
| Authority and input identity | A0-PACKAGE/A0-IMPACT; W0-A/W0-B | Document validity, owner selection, live source identity, and implementation conformance are separate facts. |
| Runtime / primitives / MG | W0-RT0; W0-D; W0-C | Test the exact admitted ABI, operation semantics, schemas and controlled fixtures; do not claim broader language or global resolution. |
| Interpreter / current route | W0-E | Preserve UL-unavailable behavior; inventory lower-level interpreter/JIT evidence without implying ordinary source-to-native completion. |
| Semantic predecessor replay | W1-SIG; W1-CM; W1-EA | Revalidate current authority and stable bytes under its exact role/profile; do not publish V5 or bypass UL. |

Include early consumers such as `TARGET-MOD-005`, `TARGET-PIPE-004`, baseline identity aspects of `TARGET-GEN-007`, and advertised behavior under `TARGET-RT-009`; do not postpone them simply because later generic or runtime extensions are deferred. Use the full profile/gate map to select remaining rows, not this illustrative list alone.

### 6.4 Evidence reuse and execution rules

An old test result is a candidate evidence reference. Reuse requires reviewed equivalence of the requirement's interpretation, profile/workload, relevant source and test closure, dependencies, toolchain/target, policies, and execution conditions. HEAD equality or a matching requirement body is insufficient. If that justification is unavailable, rerun the appropriate bounded gate or leave the result unverified.

Before each run, select the exact current owning-contract commands and required tests. Record selected counts; zero selected tests and missing required tests are failures. Preserve distinctions among failed, blocked, interrupted, and not run. Use the established isolated MSVC setup and two build jobs where that lane requires them; do not install toolchains or expand the matrix as a side effect of adoption work.

Bind execution to the complete relevant input closure, including dirty/untracked source, generated or ignored inputs, dependencies, environment and policy inputs. Before/after hashes alone do not exclude A-to-B-to-A substitution: use captured immutable inputs or another justified continuous guarantee for claims requiring it. Record all-worktree preservation separately from execution-input completeness.

No evidence run should require bypassing sealed production gates. Producer repairs, behavioral changes, receipt redesign, and test-harness changes need separate bounded authorization. Expose failures and stop rather than changing snapshots or semantics to obtain a green report.

## 7. Exit criteria and stop conditions

The planning-to-adoption handoff is ready when:

- The exact base-plus-delta result and twelve-file inventory are reproducible.
- Every requirement is triaged, and adoption-relevant scope questions are resolved or explicitly block the decision.
- The first affected contract families have concrete dispositions, with any required amendment isolated from frozen lanes.
- The pending owner payload clearly distinguishes target selection, conformance gaps, release gates, and implementation permissions.
- Installation and evidence batches have exact scope, preservation rules, and review stops.

Stop and ask for direction on an actual frozen-contract contradiction, ambiguous owner scope, source/input mismatch affecting evidence, authority-routing ambiguity, or a required expansion into compiler changes. Do not reopen architecture for a merely unspecified future implementation detail; route it to the named derived contract.

Do not perform any of the following under this plan alone:

- Ratify, commit, push, tag, rename branches, stage existing changes, or claim a clean worktree.
- Repair R1, alter frozen I2B bytes/accounting, start I3, publish production V5, or reopen target/backend phases.
- Mark UsageLinearity implemented or use regression-only lowering as a production escape hatch.
- Rewrite Draft.5, revise all future contracts, create Draft.6, or add new public-preview prerequisites.
- Restore historical architecture solely because source was recovered, or weaken current semantic requirements to match incomplete implementation.

## 8. Immediate next authorized-task proposal

**Prepare Batch A only:** draft the pending owner record, populate the first contract-disposition batch, and triage the 185 requirements into a source-aware assessment ledger. Verify the exact inputs and document schemas; report unresolved decisions. No owner approval fields are populated, no routing is activated, and no compiler tests or repairs are implied.

Then give the owner a compact decision summary and exact payload to approve. After that decision, issue separate W0-A/W0-B installation and first conformance-execution directives. This is enough planning to move forward without another speculative compiler architecture cycle.

## 9. Preparation provenance and verification limits

Planning checkout observed: `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`, branch `codex/w1-cm-t-r2`. This is context, not an assertion that dirty source equals HEAD. The initial worktree contained 69 pre-existing modified/untracked files. The real index SHA-256 was `f8893fb43c825b863c6007a93b83cb0c0add3ced8449d01f9c689fab98bf72cd`.

Repository architecture routing and verification guidance were consulted. The current planner has no successor-docs edit lane; this task uses explicit Markdown/reference, package-table, and file/index preservation checks. That limitation does not authorize a policy edit or substitute for a future owning-contract test plan.

Only this new plan is intended to be added. No adoption companion, frozen contract, source file, test, manifest, lockfile, toolchain, Git index, or global configuration is changed. No web research was needed: the decisions here are grounded in the accepted local package and current repository boundaries. No new compiler or native-execution result is claimed.
