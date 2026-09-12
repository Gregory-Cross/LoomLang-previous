# Successor adoption package — target v0.4.0-draft.4

Date: 2026-09-07
Status: PROPOSED; uncommitted; not adopted execution authority.
Source checkpoint: `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`, with existing dirty work preserved.

## Start here

The [Draft.4 target](../spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.4.0-draft.4.md) is the bounded reconciliation of the accepted Draft.3 architecture. Draft.3 and all its companions remain unchanged. Target SHA-256:

`d5f21ea38dbf1357453bca465a64bec29198e1cb76ef8f07c9dfdb175867498e`

Read it with these version-matched documents:

1. [Roadmap v0.3-draft.2](../roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.3-draft.2.md).
2. [Gate registry v0.3-draft.2](../roadmaps/LOOM_DEVELOPMENT_GATE_REGISTRY_v0.3-draft.2.tsv).
3. [Requirement profile map v0.3-draft.2](../spec/LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.3-draft.2.tsv).
4. [Requirement digests](../spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v0.4.0-draft.4.tsv).
5. [v0.3.2 comparison manifest](LOOM_REQUIREMENT_CHANGE_MANIFEST_v0.3.2_to_v0.4.0-draft.4.tsv).
6. [Restoration matrix v0.2-draft.2](../roadmaps/LOOM_PRIMITIVE_RESTORATION_MATRIX_v0.2-draft.2.md).
7. [Derived-contract impact assessment](LOOM_DERIVED_CONTRACT_IMPACT_v0.4.0-draft.4.md).
8. [Conformance migration inventory](LOOM_CONFORMANCE_MIGRATION_v0.4.0-draft.4.tsv).

## Scope and inventory

- 185/185 requirement IDs preserved from Draft.3; 21 local requirement bodies clarified.
- Against v0.3.2 using the explicit v2 comparison parser: 127 retained, 38 revised, 20 added.
- 57 gate IDs and every dependency edge preserved; seven exit descriptions clarified.
- 103 restoration rows preserved verbatim from the prior successor matrix, with only document parent/version routing changed.
- Profile applicability and evidence gates remain unchanged apart from the target version.
- All 185 conformance rows remain REVALIDATION_REQUIRED; old evidence is retained, not automatically transferred.
- Ten new versioned document/table files; two shared generator/test files updated.
- No production compiler, frozen contract, Cargo/toolchain, repository configuration, index or existing draft change.

The new tables reproduce exact requirement sections and bind the target/profile hashes. This regenerated document inventory is not a roadmap or a conformance certificate; the roadmap separately supplies execution sequencing. The target's Appendix F and the impact assessment record the bounded corrections.

## Bounded review disposition

A read-only Sol review examined the new identity/resource/direct-validator/receipt/store/adoption clauses and found no other concrete contradiction. It suggested restricting requirement digits to ASCII. The decisive existing parser uses Python Unicode `\d`; changing it while claiming the same v2 grammar would be an unversioned parser change. Draft.4 instead documents v2 exactly, retains this release's ASCII IDs, and adds tests for that existing behavior. This is a bounded disagreement, not a new language identifier feature or a compiler semantic change.

The documentary AdoptionRecord is proposed bookkeeping only: first fix a package/owner-decision payload, then attest its digest to its containing commit/resolved tag. This task creates neither an owner adoption decision nor a compiler authority artifact.

## Verification and reproduction

From `C:\Users\gregg\Loom-release-repair`, using a working Python 3 interpreter:

```powershell
python -B -m unittest discover -s tools/tests -p test_loom_successor_package.py -v
python -B tools/verify_loom_successor_package.py --repo . --version 0.4.0-draft.4
python -B tools/verify_loom_successor_package.py --repo . --version 0.4.0-draft.3
python -B tools/verify_loom_authority_package.py --repo .
git diff --check
```

Executed with bundled Python:
`C:\Users\gregg\.cache\codex-runtimes\codex-primary-runtime\dependencies\python\python.exe`.

- Focused successor-tooling tests: 20/20 passed.
- Draft.4 exact generated tables: verified; 185 requirements, 57 acyclic gates, 103 restoration rows.
- Draft.3 exact generated tables: still verified with its original file hashes.
- Installed v0.3.2 authority package: verified; 165 requirements.
- All 19 carried-forward impact-input hashes checked unchanged.
- The shared verifier's default remains Draft.3 for compatibility; Draft.4 requires explicit `--version`. Unknown versions and mixed-version profiles reject. No filename-based “latest” authority selection is introduced.
- Generator default is read-only; explicit `--emit` writes only three declared new-version TSVs to the selected proposal directory.

The authority router still resolves the active R1 lane. The verification planner correctly reports `unknown lane/profile: successor-docs/edit`; no policy was broadened to make a docs proposal pass. Explicit tooling/document checks are used instead.

Omitted intentionally: Cargo builds/tests, native execution, broad developer-toolkit suite, R1 repair, conformance re-execution, adoption/freeze, commit, push, tag and web research. No external technical claim was added; existing background citations remain historical references, not freshly verified sources.

## Preservation evidence

Entry HEAD: `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`.
Entry real-index SHA-256: `f8893fb43c825b863c6007a93b83cb0c0add3ced8449d01f9c689fab98bf72cd`.

Before writing, 49 pre-existing dirty/untracked file hashes were captured. Only these two explicitly scoped tooling files are changed in this task:

- `tools/verify_loom_successor_package.py`
- `tools/tests/test_loom_successor_package.py`

All other pre-existing captured bytes, including old drafts/companions and dirty Rust/tooling work, must match at handoff. A final external preservation check verifies the HEAD/index and those 47 files. Existing dirty state is preserved; this package does not claim a clean worktree.

The sandbox account's Git ownership check was handled by running scoped read-only Git commands as the owning user. No safe.directory, core.autocrlf, global config, hooks or authentication change was made.

## Next decision

Review the concrete Draft.4 delta and version-matched adoption package. Adoption still requires owner decisions on profile/gate applicability, derived-contract dispositions and evidence transfer. Missing compiler conformance remains missing; this document does not close R1 or authorize I3. No further speculative architecture cycle is proposed.
