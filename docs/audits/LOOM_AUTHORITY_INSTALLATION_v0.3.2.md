# Loom v0.3.2 Authority Installation Record

**Installation date:** 2026-08-15  
**Repository:** `C:\Users\gregg\Loom-release-repair`  
**Entry HEAD:** `69f15d66c64c79bbbef193be605e97e2c1f06fc2`

## Installed authority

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

Before installation, all 11 files in the extracted package reproduced the
SHA-256 and byte counts in `PACKAGE_FILE_HASHES.tsv`.

After installation, the canonical verifier reported:

```text
VERIFIED_LOOM_AUTHORITY_PACKAGE_V0_3_2
requirements=165
target=docs\spec\LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md
roadmap=docs\roadmaps\LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.2.2.md
profile=docs\spec\LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.2.tsv
digests=docs\spec\LOOM_TARGET_REQUIREMENT_DIGESTS_v0.3.2.tsv
```

## Historical disposition

The original extracted package is retained byte-for-byte under:

```text
docs/history/authority-packages/loom-authority-package-v0.3.2/
```

The untracked v0.1/v0.2/v0.2.1/v0.3/v0.3.1 drafts that previously occupied the
`docs/` root or misspelled `docs/specfications/` tree are retained under:

```text
docs/history/pre-v0.3.2-authority/
```

No existing tracked historical specification was moved or rewritten.

## Baseline references

```text
w0-baseline/release-repair-69f15d6
w0-source/mastergraph-mg4-79548b4
```

These local annotated tags preserve the selected compiler and semantic source
heads that existed before installation.

## Remaining W0-B work

Installation and digest/profile verification are complete. The requirement-level
conformance matrix is initialized separately and remains conservative until every
current source/test claim has been reviewed against its exact v0.3.2 digest.

