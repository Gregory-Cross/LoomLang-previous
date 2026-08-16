# Loom Authority Package v0.3.2 Installation Manifest

**Package status:** generated freeze candidate; not yet installed into the user's Windows Git worktree  
**Target:** `LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md`  
**Roadmap:** `LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.2.2.md`

## Canonical destinations

```text
docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md
docs/roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.2.2.md
docs/spec/LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.2.tsv
docs/spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v0.3.2.tsv
docs/audits/LOOM_REQUIREMENT_CHANGE_MANIFEST_v0.3_to_v0.3.1.tsv
docs/audits/LOOM_REQUIREMENT_CHANGE_MANIFEST_v0.3.1_to_v0.3.2.tsv
docs/audits/CODEX_PREFREEZE_REVIEW_v0.3.1.md
docs/audits/CODEX_PREFREEZE_RECONCILIATION_v0.2.md
docs/audits/CODEX_REVIEW_DISPOSITION_v0.1.md
tools/verify_loom_authority_package.py
```

## Required installation procedure

1. Complete `W0-A` and identify one clean writable integration worktree.
2. Record every pre-existing dirty/untracked file. Do not overwrite an unexplained file.
3. Create `docs/spec/`, `docs/roadmaps/`, `docs/audits/`, and `tools/` if absent.
4. Copy the package files to the exact destinations above.
5. Compare each installed file with `PACKAGE_FILE_HASHES.tsv`.
6. Move prior current-goal target/roadmap drafts to a reviewed archival directory such as:

```text
docs/history/pre-v0.3.2-authority/
```

   or add a prominent `SUPERSEDED / HISTORICAL` header. The misspelled `docs/specfications/**` tree remains historical and must not contain an ambiguous current authority file.
7. Generate or update `LANGUAGE_COMPILER_CONFORMANCE_MATRIX.tsv` keyed by:

```text
specification_version
requirement_id
normative_text_digest
```

8. Mark every `MODIFIED` requirement in the change manifests as `REVALIDATION_REQUIRED`.
9. Run:

```powershell
python tools\verify_loom_authority_package.py --repo C:\Users\gregg\Loom-language-compiler-v032
```

10. Run the complete compiler and MG1–MG4 test matrices.
11. Commit the authority installation separately from implementation work.

## Freeze criteria

The package becomes development authority only when:

- the verifier reports `VERIFIED_LOOM_AUTHORITY_PACKAGE_V0_3_2`;
- all 165 requirement IDs reproduce their content digests;
- every profile-map ID exactly matches the target;
- prior drafts have explicit archival disposition;
- the baseline runtime threading profile is selected during W0-RT0;
- changed conformance rows are invalidated pending revalidation;
- the worktree is clean after the installation commit.

## Important limitation

Creating this package does not modify or merge:

```text
Loom-release-repair
Loom-semantic
Loom-compiler
Loom-historical-recovery
```

Codex must perform the actual installation only after the read-only worktree census.
