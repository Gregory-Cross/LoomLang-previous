# Successor adoption package — target v0.4.0-draft.5

Date: 2026-09-07  
Status: PROPOSED; uncommitted; not adopted execution authority.  
Source checkpoint: `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`, with existing dirty work preserved.

## Start here

The [Draft.5 target](../spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.4.0-draft.5.md) retains Draft.4's architecture and applies the bounded adoption-package corrections plus the explicit owner scope decision. Earlier drafts and installed authority remain unchanged.

Target SHA-256: `8edcf5785f056e4a737f7304f11d809e04a130d9194738047f769259265af47b`

Read it with these exact companions:

1. [Roadmap v0.3-draft.3](../roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.3-draft.3.md).
2. [Gate registry v0.3-draft.3](../roadmaps/LOOM_DEVELOPMENT_GATE_REGISTRY_v0.3-draft.3.tsv).
3. [Requirement profile map v0.3-draft.3](../spec/LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.3-draft.3.tsv).
4. [Requirement digests](../spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v0.4.0-draft.5.tsv).
5. [Comparison and applicability manifest](LOOM_REQUIREMENT_CHANGE_MANIFEST_v0.3.2_to_v0.4.0-draft.5.tsv).
6. [Restoration matrix v0.2-draft.3](../roadmaps/LOOM_PRIMITIVE_RESTORATION_MATRIX_v0.2-draft.3.md).
7. [Derived-contract impact assessment](LOOM_DERIVED_CONTRACT_IMPACT_v0.4.0-draft.5.md).
8. [Conformance migration inventory](LOOM_CONFORMANCE_MIGRATION_v0.4.0-draft.5.tsv).

## Scope decision, not accidental drift

Public Language requires program-local static algebra: admitted first-order theory/model declarations, exact identities, supported evidence checking, deterministic static selection, specialization and erasure. Declaring a law is not evidence for it; missing/incompatible/unsupported evidence rejects.

Runtime-selected dictionaries remain a separately gated **Dynamic Model Capability**, not an unconditional Public Language requirement. Its eventual claim requires complete interface, admission, callable methods, construction/publication, borrow/promotion/escape, failure cleanup and destruction evidence. Disabled executable requests reject explicitly. This is an intentional change from Draft.4's required dynamic source forms, authorized by the owner; it is not final adoption.

Global/imported MasterGraph/Lean authority remains separate. No global dependency is added merely for local static or local dynamic models. Ordinary closures, indirect calls and callbacks are not deferred. Foundation does not automatically acquire the whole local algebra surface. This does not add a ninth top-level delivery profile.

## Inventory

- 185/185 IDs preserved; 15 requirement bodies revised relative to Draft.4.
- Against v0.3.2: 119 retained text, 46 revised text, 20 added. Appendix C's current summary comes from those same generated rows; the duplicate manual 185-row inventory is removed.
- 17 profile rows have routing/applicability changes. The manifest and migration now separately bind the prior Draft.4 profile hash and list changed fields.
- 59 gates: only W2-ALG and W4-DYN added. Relevant generic, global-bridge and Rational prerequisites are reconciled; the wave order stays.
- All 103 restoration row identities/order and historical evidence remain. Local model, Rational and CurrentClosure scope notes are refined.
- All 185 migration rows remain REVALIDATION_REQUIRED. Historical evidence is retained, not automatically transferred.
- Ten new versioned documents/tables; two shared verifier/test files updated. No compiler source or frozen contract is changed.

## Closed/open findings ledger

“Addressed” here means corrected in the proposal and checked locally, not independently approved or adopted.

| Finding | Disposition / evidence |
| --- | --- |
| Stale Appendix C counts and manual inventory | ADDRESSED: generated summary and exact comparison validation; stale and duplicate fixtures reject. |
| Local algebra routed only at global integration | ADDRESSED: W2-ALG before generic consumers; no global ancestor in local static/Public/dynamic gates. |
| Dynamic models ambiguous in Public scope | ADDRESSED by explicit owner decision in target, map, roadmap, restoration and conformance examples; unclaimed dynamic evidence is not required. |
| Gate DAG mistaken for acceptance | ADDRESSED: scheduling-only statement plus claim-scoped necessary-condition fixtures; exit/conformance/capacity/owner evidence remain distinct. |
| Rational missing carrier/model prerequisites | ADDRESSED: W2-AVS and W2-ALG; no String/global requirement for arithmetic. |
| Late MOD-005 / PIPE-004 / GEN-007 and missing Foundation RT-009 evidence | ADDRESSED: early gates and baseline/conditional distinction checked. |
| Verifier/test source missing from review package | ADDRESSED: separate tooling patch/source package and captured-source focused execution receipt/log; not hidden in document patch. |
| A→B→A execution inputs | Target hardened; focused Python run compiles captured immutable source/test bytes. Complete compiler read-closure enforcement remains owning-contract work, not claimed implemented. |
| Recipe/output identity and retry/child aggregate budgets | Target/impact clarified; frozen R1/accounting and compiler records unchanged. |
| Malformed reserved requirement heading silently omitted | ADDRESSED by separate authoring lint; frozen parser-v2 function unchanged. |
| Borrowed return versus promotion-only escape | OPEN owning-profile design question, not a silent broadening of current dictionary/noescape profiles. |
| Narrow runtime-link AOT option | OPEN future bounded contract choice; AOT stays explicit and no backend is changed. |
| Optional CONF-004 profile-index breadth | NONBLOCKING: AOT evidence remains W6-AOT; primary-profile tags are not a complete applicability algorithm. Any future index refinement must preserve per-claim triggers. |
| Final adoption and compiler conformance transfer | OPEN: owner/package/contract/evidence decisions remain required. No freeze or phase advancement occurs here. |

## Verification and reproduction

From the repository or the review archive's standalone reproduction tree:

~~~powershell
python -B -m unittest discover -s tools/tests -p test_loom_successor_package.py -v
python -B tools/verify_loom_successor_package.py --repo . --version 0.4.0-draft.5
python -B tools/verify_loom_successor_package.py --repo . --version 0.4.0-draft.4
python -B tools/verify_loom_successor_package.py --repo . --version 0.4.0-draft.3
python -B tools/verify_loom_authority_package.py --repo .
~~~

Focused results: 44 selected, 44 executed, zero skipped, all passed. Fixtures cover malformed reserved headings, stale/duplicate inventory, missing/wrong prior profiles, unchanged prose with changed applicability, claim-scoped evidence, dynamic/global activation, generic versus concrete recursion, early routing, Rational prerequisites, strict TSV schemas and positive local-algebra ancestry.

Draft.5 verifies 185 requirements, 59 acyclic gates, 103 preserved restoration rows and exact generated TSVs. Draft.4 and Draft.3 remain byte-verifiable; installed v0.3.2 still verifies 165 requirements. All 19 carried-forward impact inputs were rehashed unchanged. Parser-v2 implementation text is unchanged. Default version selection remains Draft.3; explicit versions reject mixed inputs.

The original full archive (preserved unchanged) separates:
- `documents-review.zip`: only the ten new adoption documents/tables and their full Git-base patch;
- `tooling-review.zip`: exact shared verifier/test postimages and their full Git-base patch;
- `evidence/`: captured-source focused execution receipt, log and transparent runner; compatibility/preservation/package-check records;
- `reproduction/`: exact proposed and immutable baseline inputs for offline document/test reproduction;
- `reference/`: supplied review/scope notes, clearly not current authority.

Both inner packages use reviewer-anchored exact scopes and base identity, with manifest/postimage and full forward/reverse patch checks. The two tooling paths already existed as untracked dirty files at entry, so their Git-base patch is an addition; a separate task-entry delta and preimages distinguish this bounded update from earlier work. Same treatment applies to the new versioned documents versus preserved Draft.4 inputs. None of these packages grants approval.

The focused receipt uses `loom.focused-tooling-execution.v1`, **not** a developer-toolkit freeze receipt. It records source/test hashes for immutable bytes actually compiled by the local harness. The runner, Python/stdlib and host are trusted prerequisites; it does not claim hostile-host attestation or the complete compiler input-closure proof. The invocation and exact runner source are supplied for independent rerun.

The authority router continues to identify the active R1 lane. The planner reports `unknown lane/profile: successor-docs/edit`; no policy is broadened. Explicit document/tooling checks are used instead.

Omitted deliberately: Cargo, native execution, broad developer-toolkit suite, R1 repair, conformance re-execution, adoption/freeze, commit/push/tag and fresh web research. No new externally sourced technical claim requires browsing; prior citations remain historical background. One scratch table-generation invocation initially had a Python command-line syntax error; the corrected invocation generated and verified the tables. No failing product test was hidden.

## Nonsemantic maintenance after independent GO

The original Draft.5 review ZIP remains immutable at SHA-256
`6932b2da567f6ed474b58309ac167f53b3d8cada0ce2926d117ca84f8fd69c9f`.
The small maintenance delta is anchored to that archive's exact seven affected
preimages, with checked forward/reverse replay and refreshed source-bound evidence.
It is not a replacement architecture review or final owner decision.

- Positive ancestry is now required for W2-ALG → W2-GEN, W2-PREVIEW and W4-DYN,
  including transitive paths; no other roadmap edge is hard-coded by this change.
- Versioned TSV schemas reject duplicate headers, missing/undeclared columns,
  short/extra rows, absent required cells and invalid declared enums before
  constructing dictionaries. Historical optional evidence cells remain optional;
  historical status prose is not converted into an invented enum.
- A complete synthetic document package reproduces each synchronized
  registry/roadmap mutation and requires rejection. The 44-test total includes
  the original tests, not a claim of 44 additional tests.
- Only the current roadmap's immediate-sequence label and Appendix B background
  provenance sentence are editorially changed. All 185 requirement bodies and
  their individual digests remain byte-identical; only the target file fingerprint
  changes in the generated digest table. Profile/gate/restoration/change/migration
  tables are unchanged.
- Draft.3/4 and installed v0.3.2 compatibility are rechecked. A first new synthetic
  mutation fixture omitted its W0 gate declarations; that fixture was completed
  without weakening the verifier, then all tests passed.

The standalone maintenance brief, exact patch/postimages and execution receipts
accompany the delta. Apply it only to the externally hash-anchored original
review postimages; its resulting inventory is the current owner-review subject.
No Draft.6, compiler edits, R1 work, commit or adoption is introduced.

Maintenance entry contains 69 dirty/untracked files. Seven explicitly scoped
postimages change; the other 62 entry files, HEAD and real index remain unchanged.
The separate maintenance preservation record binds that newer entry state.

## Original Draft.5 preservation (historical task record)

Entry HEAD: `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`.  
Entry real-index SHA-256: `f8893fb43c825b863c6007a93b83cb0c0add3ced8449d01f9c689fab98bf72cd`.

All 59 pre-existing dirty/untracked file hashes were captured. Only the two explicitly scoped tooling files change. The other 57, including prior drafts, compiler Rust, tooling/configuration and installed contracts, are checked unchanged at handoff. Ten new document paths are added; the worktree intentionally remains dirty. HEAD/index are preserved. Archives, receipts, scratch and logs stay outside the worktree. No safe.directory, autocrlf, authentication or global configuration change.

## Next decision

The architecture is ready for owner adoption review. Review only the bounded maintenance delta, not the Draft.4/Draft.5 architecture again. Adoption still requires a version-matched owner decision, contract-impact dispositions and conformance migration. No new speculative compiler architecture loop, R1 repair or I3 work is authorized by this package.
