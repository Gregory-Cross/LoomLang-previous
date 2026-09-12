# Successor adoption package — target v0.4.0-draft.3

Date: 2026-09-07
Status: PROPOSED; uncommitted; not adopted execution authority.

## Start here

The new target remains at [the spec path](../spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.4.0-draft.3.md), outside drafts. Its bytes are unchanged by this task. “Final draft for now” does not silently promote it to adopted v0.4.0.

Read these together:

1. [Roadmap v0.3-draft.1](../roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.3-draft.1.md) — sequencing and release claims.
2. [Gate registry](../roadmaps/LOOM_DEVELOPMENT_GATE_REGISTRY_v0.3-draft.1.tsv) — 57 acyclic dependency gates.
3. [Requirement profile map](../spec/LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.3-draft.1.tsv) — all 185 requirements, applicability and evidence checkpoints.
4. [Requirement digests](../spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v0.4.0-draft.3.tsv) — exact target and parser-versioned requirement hashes.
5. [Change manifest](LOOM_REQUIREMENT_CHANGE_MANIFEST_v0.3.2_to_v0.4.0-draft.3.tsv) — 128 retained, 37 revised and 20 added requirements, compared using one explicitly versioned parser.
6. [Restoration matrix v0.2-draft.1](../roadmaps/LOOM_PRIMITIVE_RESTORATION_MATRIX_v0.2-draft.1.md) — all 103 legacy rows retained with updated proposed routing and explicit evidence limits.
7. [Derived-contract impact assessment](LOOM_DERIVED_CONTRACT_IMPACT_v0.4.0-draft.3.md) — preserve, revalidate, reconcile or derive dispositions.
8. [Conformance migration inventory](LOOM_CONFORMANCE_MIGRATION_v0.4.0-draft.3.tsv) — old evidence preserved; every successor row requires review.

A regenerated document inventory means exact requirement/section/digest coverage and version-matched references. It is not another name for a roadmap. This package supplies both. None of its generated tables certifies compiler correctness.

The old v0.3.2 target/digests, v0.2 profile map, v0.2.2 roadmap, v0.1 restoration matrix and current conformance matrix remain unchanged. Historical implementation is not downgraded to mere intent; conversely, old evidence does not automatically prove new-version conformance.

## Repository-helper diagnosis and repair

The repository was a Git worktree. The helper rebuilt the process-level Git configuration and discarded inherited exact-directory trust. Direct Git inherited that configuration; helper Git did not. Git reported dubious ownership, but the helper replaced that diagnostic with “not a Git worktree.”

The bounded repair in `tools/codex/loom_dev.py` preserves validated inherited configuration pairs, then appends process-local disabled-hook/external-diff guards. It is idempotent, rejects malformed configuration, and preserves Git's actual bounded discovery diagnostic. It neither adds a new safe.directory exception nor changes global/repository configuration. Nine focused regressions were added in `tools/codex/tests/test_loom_dev.py`.

The toolkit context command now resolves the repository and its three pinned authority citations. A proposed `spec-draft` verification lane remains unsupported by the existing policy; the policy was not broadened to force a pass. Explicit document/tooling checks are recorded instead. This is distinct from the repaired Git error.

## Verification and reproduction

Run from `C:\Users\gregg\Loom-release-repair`, with a working Python 3 interpreter:

```powershell
python -B -m unittest discover -s tools/codex/tests -v
python -B -m unittest discover -s tools/tests -p test_loom_successor_package.py -v
python -B tools/verify_loom_successor_package.py --repo .
python -B tools/verify_loom_authority_package.py --repo .
git diff --check
```

Recorded execution used the bundled Python at:
`C:\Users\gregg\.cache\codex-runtimes\codex-primary-runtime\dependencies\python\python.exe`.

- Existing toolkit plus repair regressions: 41/41 passed (410.577 seconds).
- New successor verifier regressions: 14/14 passed.
- Proposed package verifier: 185 requirements, 57 gates, 103 restoration rows; exact generated postimages match.
- Original authority verifier: passed, 165 requirements.
- No compiler tests, Cargo builds, native execution, R1 repair, adoption, commits, tags or pushes were performed.
- Earlier scratch full-suite attempts lacked the toolkit fixture hierarchy; the complete real-repository rerun above passed. No fixture or production policy was weakened to bypass that setup issue.

The new verifier is stdlib-only. Its default is read-only. `--emit --proposal-root <directory>` explicitly regenerates only its three declared TSV outputs; it does not revise the target, old authority, or conformance evidence. Tests cover fenced pseudo-headings, level-four subsections, duplicate/unclosed input, same-ID text changes, missing profile/gate mappings, cyclic dependencies, legacy digest separation and incorrect generated postimages.

## Preservation boundary

Entry HEAD: `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`.
Entry branch: `codex/w1-cm-t-r2`.
Entry real-index SHA-256: `f8893fb43c825b863c6007a93b83cb0c0add3ced8449d01f9c689fab98bf72cd`.

The task captured 40 pre-existing file hashes, including dirty Rust, tooling/configuration, old authority, all target drafts and reviewer context. Only the two explicitly scoped helper/test files are intended to differ; the remaining pre-existing bytes are preserved. New files are additions, not overwrites. The 19 impact-input hashes are recorded separately in the impact assessment.

## Next decisions

Review the concrete mapping and impact dispositions, pin the Foundation profile minimum and capacity evidence, then explicitly adopt a coordinated version when ready. Conformance migration is deliberately pending owner review and, where required, fresh tests. Do not begin another speculative umbrella-design cycle or treat the proposed roadmap as authority to resume I3.

The separate Context Delta proposal is not implemented by this package. It belongs to developer tooling, not the compiler target or the adoption verifier.
