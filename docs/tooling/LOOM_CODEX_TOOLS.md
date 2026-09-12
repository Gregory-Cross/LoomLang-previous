# Loom Codex developer toolkit

`tools/codex/loom_dev.py` is a Python-standard-library entry point for bounded
repository discovery, evidence identities, verification, exact offline
dependency source, review inventories, and complete review packages. It does not
alter compiler authority or grant freeze permission.

## Quick use

Use the exact worktree root and an external, new artifact directory:

```powershell
python tools/codex/loom_dev.py --repo C:\Users\gregg\Loom-release-repair doctor
python tools/codex/loom_dev.py --repo C:\Users\gregg\Loom-release-repair context --lane i2pa-r1 --topic resource-accounting
python tools/codex/loom_dev.py --repo C:\Users\gregg\Loom-release-repair verify plan --lane i2pa-r1 --profile review
python tools/codex/loom_dev.py --repo C:\Users\gregg\Loom-release-repair verify run --lane i2pa-r1 --profile edit --artifact-dir C:\Users\gregg\Loom-codex-artifacts\new-run
python tools/codex/loom_dev.py --repo C:\Users\gregg\Loom-release-repair --json C:\outside\before.json preservation capture --protected src/lib.rs
python tools/codex/loom_dev.py --repo C:\Users\gregg\Loom-release-repair preservation check C:\outside\before.json --authorized-path 'tools/codex/**'
python tools/codex/loom_dev.py --repo C:\Users\gregg\Loom-release-repair dependency serde --version 1.0.228 --file src/lib.rs --symbol Serialize
python tools/codex/loom_dev.py --repo C:\Users\gregg\Loom-release-repair inspection inventory --scope src/compiler/callable_materialization
python tools/codex/loom_dev.py --repo C:\Users\gregg\Loom-release-repair self-test
```

Every command prints a compact state and JSON and can additionally write JSON
with the global `--json <path>` option.

## Evidence behavior

Every reusable JSON record carries a schema version, toolkit version and source
identity, policy version and hash, timestamp, host/runtime identity, exact
worktree identity, and the SHA-256 evidence-hash algorithm. Unknown schemas fail
closed. Worktree identity includes the requested and resolved root, Git directory,
common directory, index path/content identity, ref state, HEAD, and Git object
format. Launching from one Git worktree while targeting another fails as
`WRONG_WORKTREE`.

Evidence schema v2 introduces the separated repository/execution/review-subject
identities and approved-package/clean-commit binding. Schema-v1 decisions,
receipts, and package provenance are rejected rather than reinterpreted. The
unchanged byte/index fields of preservation-baseline v1 remain explicitly readable
so a pre-tooling preservation proof is not invalidated by the evidence upgrade.
The one pre-tooling baseline format used for this task (timestamp/repo/HEAD/index
plus path/hash rows) is also recognized narrowly and reported as legacy; it is not
accepted as a receipt, decision, or package authority.

Snapshots deliberately separate three identities. `repository_state_identity`
binds HEAD/ref, the real index, status, tracked/untracked classification, and all
observed files for provenance and concurrent-change detection.
`execution_input_identity` binds only policy-selected execution bytes and effective
modes, command arguments, nonsecret execution environment, exact Python/Rust/Cargo
runtime where applicable, toolkit source/version, and policy. It does not include
HEAD, branch, index identity, or tracked/untracked status, so committing an excluded
documentation-only change cannot stale an otherwise identical execution receipt.
`review_subject_identity` is built separately from the selected package changes,
paths, modes, deletions, and required evidence hashes; unrelated dirty work is not
part of it. A second inventory detects changes during capture, and command execution
also requires the complete repository-state identity to remain stable while running.

Verification profiles are explicit. Required focused tests are listed with the
same Cargo selection before they run, and an empty/missing selection fails. Each
command receives its own before/after input identity, complete log and hash,
actual exit status, parsed suite counts, warnings, timestamps, and receipt.
Discovery records its argv, complete test names, and source/configuration identity.
Caller/profile timeouts are supported without an aggressive default. Run metadata
is atomically replaced from `IN_PROGRESS`; each run has a unique ID and directory,
and timeout/cancellation cannot yield `PASSED`.

The preservation commands record staged index blobs, unstaged/untracked bytes,
protected paths, and the real index. A later check permits only explicitly
authorized paths and proves pre-existing dirty bytes remain unchanged.

For `freeze-check`, a supplied independent review decision binds the immutable
`package_digest` and exact `review_subject_identity`, plus reviewer provenance. A
read-only `reviewed_commit_binding` then proves that a clean current HEAD descends
from the externally declared base and reproduces every approved postimage, deletion,
path, and relevant Git mode. It applies the approved patch to the expected base in
a temporary index and requires exact `HEAD^{tree}` equality, so no additional
in-scope or out-of-scope committed change can ride along. Committing identical
approved bytes does not stale the
approval; any reviewed-byte/path/deletion/mode difference does. Independent approval,
approved package/subject match, clean worktree, reviewed-commit binding, and current
receipts are separate prerequisite states. The toolkit never creates approval, and
a freeze run cannot begin while a non-receipt prerequisite is unavailable.

Dependency lookup starts with locked offline Cargo metadata and resolves package
IDs, versions, sources, and manifests. Ambiguity and a cold cache are reported;
network retrieval and version substitution are not performed.

Inspection is deliberately lexical and path-aware. Its candidates remain
`SOURCE_EVIDENCE_REQUIRED` until callers, types, owned buffers, and precharges are
resolved by review. It is not a Rust coverage analyzer.

## Review packages

Every dirty path must match exactly one task-path allowlist or exclusion rule:

```powershell
python tools/codex/loom_dev.py --repo <root> package build `
  --base <full-commit> --output C:\outside\review.zip `
  --task-path 'tools/codex/**' --task-path 'docs/tooling/**' `
  --exclude 'src/**' `
  --evidence 'frozen-contract=docs/audits/FROZEN_CONTRACT.md'

python tools/codex/loom_dev.py --repo <root> package verify C:\outside\review.zip `
  --expected-base <full-object-id> `
  --expected-task-path 'tools/codex/**' --expected-task-path 'docs/tooling/**'

# Package-only review does not require a repository checkout:
python C:\path\to\loom_dev.py package verify C:\outside\review.zip `
  --expected-base <full-object-id> `
  --without-local-base --expected-task-path 'tools/codex/**' `
  --expected-task-path 'docs/tooling/**'
```

The builder uses a temporary Git index and never touches the real one. It captures
the complete binary patch plus every preimage/postimage, documentation file,
addition, rename, deletion tombstone, mode/hash record, excluded dirty path, and
optional finalized receipt. In-progress, aborted, stale, timeout, and otherwise
incomplete required receipts are rejected. Git filters, working-tree encodings, symlinks, submodules, and
raw/stored postimage disagreement fail explicitly.

`--evidence [ROLE=]REPO_PATH` adds an immutable committed base file under
`evidence/`. Its repository path, semantic role, Git mode, and SHA-256 enter the
review-subject identity. Evidence must be a regular file byte-for-byte and
mode-for-mode equal to the externally anchored base; dirty, untracked, duplicated,
missing, or altered evidence fails closed. Evidence is review authority, not a
task-scope change.

The checker rejects unsafe/duplicate/case-colliding archive paths, manifest gaps,
unexpected files, wrong base blobs, wrong postimages, and partial patches. It
rechecks every changed path against a reviewer-supplied task allowlist, requires
that external scope to equal the embedded declaration, and requires the embedded
base to equal a reviewer-supplied full object ID. Local-base verification also
requires the captured worktree. It independently reconstructs the review-subject
identity from declared changes and evidence hashes, then
reconstructs the preimage tree, applies the full patch, compares every postimage,
then reverses it and requires a clean recovered preimage tree. The archive digest
is a sibling `.sha256`; the manifest explicitly excludes itself. Metadata and the
finished archive use temporary files plus atomic replacement. ZIP entry order,
timestamps, compression, and modes are fixed for reproducible archive bytes.

“Package verified for review” does not mean independently approved, frozen, or
current on a remote.

Archive paths are validated with Windows-neutral rules before any native `Path`
is created: drive/UNC forms, backslashes, alternate-data-stream colons, reserved
device names, controls, and trailing-dot/space aliases reject. Postimage modes
come from the temporary Git index and are checked after indexed patch application;
they are not hardcoded to `100644`. On POSIX, scratch preimage permissions are
materialized to match the declared Git mode before indexed patch application.
