# LOOM-CODEX-TOOLS-1 implementation report

Status: deterministic local toolkit implemented and fixture-tested; changes are
deliberately uncommitted.

## Discovered entry state

- Worktree: `C:\Users\gregg\Loom-release-repair`
- Branch: `codex/w1-cm-t-r2`
- HEAD: `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`
- Git object format: SHA-1
- Local `core.autocrlf`: `false` (unchanged)
- Real index SHA-256 before tooling: `f8893fb43c825b863c6007a93b83cb0c0add3ced8449d01f9c689fab98bf72cd`
- Protected `src/lib.rs` SHA-256 before tooling:
  `ae719adf3f05473eff7d882d9aac082c89e8ed2bf91ab3afe94758e45dca2802`
- Pre-existing dirty R1/compiler and reviewer-bootstrap files were recorded in
  `C:\Users\gregg\Loom-codex-artifacts\loom-codex-tools-1-20260906T230842959\PRESERVATION_BEFORE.json`.

There was no root `AGENTS.md`, repository `.codex`/`.serena` configuration, or
existing `.agents/skills` framework. Existing Python authority verification and
Cargo `xtask` tooling were retained. The Codex-bundled Python 3.12.14 runtime was
already available, so no
runtime or dependency manager was added.

## Changed paths

Only task-authorized paths were added:

```text
AGENTS.md
tools/codex/loom_dev.py
tools/codex/policy.json
tools/codex/tests/test_loom_dev.py
docs/tooling/LOOM_CODEX_TOOLS.md
docs/tooling/LOOM_CODEX_TOOLS_1_IMPLEMENTATION_REPORT.md
docs/tooling/SERENA_COMPATIBILITY_PLAN.md
.agents/skills/loom-architecture/SKILL.md
.agents/skills/rust-change-gates/SKILL.md
.agents/skills/rust-dependency-source/SKILL.md
.agents/skills/loom-adversarial-review/SKILL.md
.agents/skills/loom-adversarial-review/agents/openai.yaml
.agents/skills/loom-review-package/SKILL.md
.agents/skills/loom-review-package/agents/openai.yaml
```

No compiler source, Rust test, Cargo file, frozen contract, conformance manifest,
historical report, bootstrap document, Git configuration, index entry, hook,
authentication setting, or global Codex setting was modified.

## Implemented behavior

- Stable repository snapshots separate complete repository state from execution
  input. Execution identity binds actual policy-selected bytes/modes, command,
  environment, runtime/toolchain, toolkit, and policy without binding HEAD, index,
  branch, or tracked/untracked state.
- Edit, review, and read-only freeze-check profiles route exact I2-P-A gates;
  required focused tests are enumerated before execution and receipts preserve
  complete logs, exit codes, counts, warnings, timestamps, and before/after input
  identities.
- Authority routing checks exact document hashes and extracts bounded clauses.
- Dependency retrieval uses `cargo metadata --locked --offline`, exact package
  IDs/version/source, and bounded local source excerpts.
- Inspection candidates retain full paths/functions/hashes/line ranges and stay
  explicitly unresolved until semantic caller/type/precharge review.
- Review packages classify every dirty path, use a temporary index, preserve raw
  pre/postimages and deletion tombstones, include full binary patches, and are
  deterministic for identical inputs.
- Package verification independently checks archive safety, manifest coverage,
  hashes, scope, local base blobs, every postimage, full forward application, full
  reverse recovery, and receipt freshness. It never emits freeze approval.
- Five skills are thin routing layers over the shared toolkit. High-cost review
  and package skills disable implicit invocation in their repository metadata.
- Every authoritative operation now binds the requested root to its exact Git
  worktree, Git/common directories, index path and content, ref state, HEAD, and
  object format. A different launch worktree fails closed.
- Reusable evidence uses versioned JSON envelopes. Metadata finalization is atomic;
  verification runs begin `IN_PROGRESS`, use unique run IDs/directories, and retain
  explicit timeout/abort/incomplete states.
- Evidence schema v2 makes the repository/execution/review-subject split and
  reviewed-commit binding explicit; incompatible schema-v1 evidence fails closed.
- Review packages carry a subject identity over selected path/mode/postimage,
  deletion/preimage, and required-evidence content, excluding unrelated dirty work.
- Freeze-check can validate—but never mint—an independent review decision bound to
  the exact package digest and review-subject identity, then prove that a clean
  descendant commit has the exact tree produced by applying the approved patch to
  the externally anchored base. Extra committed content rejects regardless of scope.
- Role-tagged immutable `--evidence` files bind unchanged contract/source authority
  by repository path, package path, Git mode, role, and SHA-256.
- Preservation baselines distinguish staged index blobs, unstaged/untracked bytes,
  and protected files. Package provenance carries and revalidates an explicit
  task-path allowlist.

## Tests executed

`python -m unittest -q tools\codex\tests\test_loom_dev.py`:

```text
32 tests passed
```

The public `self-test` command independently runs the same 32 tests.
Disposable fixtures cover staged and unstaged changes, untracked additions,
deletion, rename, Unicode/spaced paths, binary bytes, same-HEAD source staleness,
docs-only unstaged/staged/committed execution-identity stability, source-input
staleness, zero/missing selected tests, nonzero commands, warnings,
ignored/filtered counts, duplicate dependency versions, B/D same-named helpers,
hash-valid Markdown preimage substitution, missing untracked source, wrong
postimages/base blobs, partial patches, extra files, path traversal/case collision,
full forward/reverse recovery, skill metadata, and fixture-index preservation.
The additive safeguards further cover wrong-worktree launch at an identical HEAD,
byte-exact dirty-source preservation, timeout receipt finalization, concurrent run
isolation, stale approval, task-allowlist enforcement, unsupported evidence schemas,
and deterministic archive reproduction.
The bounded completion corrections add no-approval freeze blocking with explicit
prerequisite states, Windows drive/ADS/device/alias path rejection, externally
anchored package scope and base, repository-free package-only verification, and
executable Git-mode preservation/verification. Regressions also cover review-subject
independence from unrelated/tracked state and approved-package to exact-clean-commit
binding with byte/mode/extra-tree staleness. Immutable evidence inclusion,
omission/tamper rejection, dirty-evidence rejection, and POSIX scratch-mode
materialization are also covered. The review-package skill uses `--task-path`.

## Additive safeguard disposition

| Requirement | Status |
| --- | --- |
| Correct worktree binding | VERIFIED |
| Dirty-work preservation | VERIFIED |
| Evidence schema versioning | VERIFIED |
| Atomic/incomplete receipt handling | VERIFIED |
| Concurrent-run isolation | VERIFIED |
| Approved subject / clean-commit binding | VERIFIED |
| Task-path package allowlisting | VERIFIED |
| Deterministic archive production | VERIFIED |
| Timeout/abort receipt behavior | VERIFIED |

Real-worktree smoke results were written under:

```text
C:\Users\gregg\Loom-codex-artifacts\loom-codex-tools-1-20260906T230842959\smoke
```

Observed samples:

```text
doctor: PASSED, HEAD 4fcd3e1, dirty work and index identity reported
context i2pa-r1: PASSED, all three routed authority hashes current
verify plan review: PASSED, 10 exact gates
verify plan freeze-check without approval: BLOCKED, gates listed and prerequisites explicit
dependency serde@1.0.228: PASSED from exact offline registry source
inspection authority_observation.rs: PASSED lexical inventory; unresolved rows remained SOURCE_EVIDENCE_REQUIRED
```

## Intentionally omitted

- No Loom compiler verification profile was executed; the brief requested tooling
  tests and a real review-plan dry run, not another full compiler matrix.
- No freeze-check was executed or interpreted as approval.
- No old R1 receipt was relabeled as a new compiler execution.
- No network dependency retrieval, unpinned install, Context7, Nextest, hook, or
  external service was used.
- Macro/cfg-expanded symbol resolution is reported as a limitation; the serde
  smoke query found four textual `Serialize` matches and did not invent one.
- Codex Desktop skill invocation/discovery was not restarted inside this active
  session; file/schema checks passed, but fresh-session implicit routing remains
  unverified.

## Serena disposition

`BLOCKED_OPTIONAL_PREREQUISITE`. Codex CLI 0.153.0 supports MCP management, but
no Serena MCP entry exists; `serena`, `uv`, and `uvx` are absent; and the
rust-analyzer command is only a rustup shim without an installed binary in either
current toolchain. No installation or configuration was authorized, so no MCP
server was launched and no project configuration was written.

`SERENA_COMPATIBILITY_PLAN.md` records a separately approvable, pinned
`serena-agent 1.7.0` wheel and SHA-256 plus the required project-binding and
rollback gates. Local toolkit delivery remains complete without it.

## Stop condition

The task stops with an external reviewable tooling patch/package. No R1 repair,
freeze, commit, push, tag, I3 work, V5 publication, or production reachability
change is authorized or performed.
