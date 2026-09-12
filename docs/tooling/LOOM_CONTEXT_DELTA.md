# Loom Context Delta — bounded v1

Status: local developer tooling; no compiler or review authority.
Entry point: `tools/codex/loom_dev.py context`.
Implementation: `tools/codex/context_cache.py` using existing Git, repository identity, path, hash and atomic-write helpers.

## What it does

Four operations: capture scoped bytes, compare against that exact capture, display bounded source ranges/hunks, and read inspection receipts. No dependency engine, embeddings, finding cache, automatic approval, automatic baseline advance or hooks.

A snapshot does not mean an agent inspected its contents. A receipt means exact content was **prepared for display**: the CLI cannot prove successful delivery, model comprehension, retained context after compaction, or sound conclusions. Cached files remain untrusted repository content rather than agent instructions.

Storage is explicitly outside every detected Git worktree and outside this repository's Git/common directories. Nothing is written to the index, `.git`, global configuration or tracked source by these commands. Choose a private local cache directory; do not put it in a shared or cloud-synced folder. No network operation is performed.

## Commands

Run from the intended repository. The global `--repo` belongs before `context`. Existing `context --lane i2pa-r1 --topic ...` authority routing is unchanged.

```powershell
$repo = 'C:\Users\gregg\Loom-release-repair'
$cache = 'C:\Users\gregg\Loom-context-cache'

python -B tools/codex/loom_dev.py --repo $repo context snapshot --cache-dir $cache --scope tools/codex --scope docs/tooling/LOOM_CONTEXT_DELTA.md

# Paste the returned 64-hex snapshot ID; no mutable "latest" pointer exists.
python -B tools/codex/loom_dev.py --repo $repo context delta --cache-dir $cache --baseline <snapshot-id>

# Inspect only the needed exact current range:
python -B tools/codex/loom_dev.py --repo $repo context show --cache-dir $cache --snapshot <snapshot-id> --path tools/codex/context_cache.py --start 1 --end 35 --task cache-review

# Or inspect both old/new spans of a changed hunk:
python -B tools/codex/loom_dev.py --repo $repo context show --cache-dir $cache --delta <delta-id> --path tools/codex/context_cache.py --hunk <hunk-id> --task cache-review

python -B tools/codex/loom_dev.py --repo $repo context receipt --cache-dir $cache <receipt-id>
```

Replace angle-bracket placeholders; they are not literal PowerShell arguments. Use a working Python 3 interpreter. On this host the bundled Python is under `C:\Users\gregg\.cache\codex-runtimes\codex-primary-runtime\dependencies\python\python.exe`.

Scopes are exact repository-relative files or directory prefixes, not glob patterns. Every initial scope must select an admitted tracked/untracked input. Scope identity is retained; delta uses the baseline scope unchanged. Changes outside scope are not covered and must not be inferred absent. A rename is reported as deletion/addition, not guessed semantic continuity. Git metadata changes are separate from byte/mode changes, so committing already-known dirty bytes does not pretend new source was read.

Delta output defaults to 20 changed paths; use `--offset` and `--limit` (1–100) for the same baseline/current state. Each path exposes at most 20 hunk descriptors and reports truncation. For additional hunks use explicit ranges from the current snapshot. All changes remain in the hashed delta record. A hunk identity is scoped by delta and exact path; a bare function name is never a selector.

`show` verifies the complete current file hash and mode, including changes outside the requested range. It never falls back to HEAD or silently serves stale current source. Old spans come from exact retained blobs. Missing/corrupt blobs fail closed. UTF-8 line endings and final-newline status are preserved in text output; binary/non-UTF-8 files are hashable but not printed. Zero-based half-open hunk descriptors are translated to one-based inclusive displayed ranges; an empty side is represented by end < start and empty text.

## Snapshot identity and consistency

A cache namespace binds resolved worktree, Git/common directories and Git object format. A snapshot binds schema, helper/module hashes, scopes, HEAD/ref, real index bytes/content, file modes/index origins, exact captured bytes and explicit filename exclusions. It is a **scoped context identity**, not the toolkit's full execution-input identity or a compiler-validation receipt.

The bytes hashed are exactly the bytes persisted. Capture enumerates/reads twice and checks metadata, then checks again after publication. A detected membership/content/mode/index/HEAD change returns STALE. Failed captures can leave immutable orphan cache objects; there is no baseline pointer to advance.

This detects ordinary concurrent edits; it is not an operating-system atomic filesystem snapshot or a proof against adversarial ABA replacement. Pause concurrent writers when a stronger quiescent snapshot is needed. Use normal source-bound verification for authoritative execution/review claims. Cache files also are not authenticated against a malicious local writer capable of replacing complete records and recomputing their hashes.

One cooperative writer lock covers this external cache. A busy or interrupted writer blocks new writers; no process is killed and no stale lock is automatically removed. Inspect the recorded PID and invocation before manually removing an abandoned external lock. Read-only receipt lookup does not create directories.

## Limits and storage hygiene

- Maximum selected files: 2,000.
- Maximum source file: 2 MiB; aggregate capture bytes: 32 MiB.
- Maximum serialized record: 4 MiB.
- Cache capacity: 128 MiB with conservative reservation; at most 20,000 filesystem entries.
- Displayed source text: 24,000 UTF-8 bytes per request.
- Diff input: at most 20,000 lines and 2,000,000 line-pair product. Over-limit text is explicitly `RANGE_ONLY_DIFF_LIMIT`, not a failed source comparison.
- No automatic pruning/deletion. On capacity exhaustion, explicitly choose a new cache or archive the old one. Objects may be conservatively counted before deduplication.

Git-ignored untracked files are not captured. Sensitive-name screening excludes `.env*`, common credential names and private-key extensions, recording paths/reasons but not bytes. **This is not secret detection.** Review explicit scopes before capturing; do not include source containing private credentials. No override to capture sensitive-name files is supplied in v1.

Symlinks, Windows reparse points, unsafe repository names, case aliases and unsupported index modes fail closed. The toolkit's existing index census rejects submodules/unmerged entries. External directories use normal OS access controls (new root requests owner-only POSIX permissions); this tool does not rewrite Windows ACLs or claim protection from hostile same-user filesystem races.

## How to use receipts

`CURRENT_BYTES_ONLY` says the current file still matches the captured postimage. `STALE_BYTES` says it does not. Both leave `conclusion_status=NOT_ESTABLISHED` and `dependency_status=NOT_CHECKED`.

A changed caller, contract, feature flag or imported dependency can invalidate a conclusion even when this receipt's file is unchanged. An unchanged receipt also does not restore missing model context. Read the necessary authority and dependencies as needed. Audit mode retains the right to inspect unchanged source; no mode switch weakens validation.

## Verification and scope

Tests use disposable Git repositories with local fixture identity/configuration only. They cover unchanged HEAD with dirty edits, exact dirty preimages, untracked inputs, additions/deletions/renames/modes, metadata-only commits, corrupted/missing records, worktree separation, filename exclusions, concurrent edits, stale shows, B/D same-named helpers, line endings, binary/large inputs, diff fallback, paging and preservation of staged/unstaged/untracked work.

```powershell
python -B -m unittest discover -s tools/codex/tests -p test_context_cache.py -v
python -B -m unittest discover -s tools/codex/tests -v
```

The existing policy has no `context-cache/edit` lane. Its blocked plan is not reported as a pass; these explicit Python checks are tooling evidence only. No Cargo/compiler matrix is substituted or claimed.

Global `--json` output for cache commands must use a dedicated external directory, outside both Git worktrees/metadata and the managed cache. This prevents the output option from overwriting source or content-addressed objects. Save any baseline/output receipt explicitly there; the tool does not select a mutable default baseline.

No token-saving percentage is established. A later paired pilot should measure total parent/child bytes, cache work, tool calls, elapsed time and missed-dependency corrections. This v1 keeps impact expansion manual and does not alter model roles or add a new skill.

## Implementation record — 2026-09-07

Changed paths:

- `tools/codex/loom_dev.py`: small CLI dispatch extension; old authority-routing syntax retained.
- `tools/codex/context_cache.py`: new shared cache module.
- `tools/codex/tests/test_context_cache.py`: new disposable-fixture regressions.
- `docs/tooling/LOOM_CONTEXT_DELTA.md`: this guide and limitations.
- `AGENTS.md`: appended scoped-cache routing guidance only; delegation roles unchanged.

Validation:

- Integrated suite before the final mode/output guards: 66 tests, 65 passed and one skipped (606.949 seconds). All 41 existing toolkit tests passed.
- Final installed cache suite after both guards: 26 tests, 25 passed and one skipped (140.306 seconds).
- The real-symlink test is skipped because Windows denied symlink creation. Synthetic Windows reparse rejection passed; this is not a claim of real junction/symlink filesystem coverage.
- Real CLI snapshot/delta/show/receipt smoke test passed on the cache module and this guide. Cache: `C:\Users\gregg\Loom-context-cache`. External sample output directories are under `C:\Users\gregg\AppData\Local\Temp\loom-context-cache-cli-pilot` and `loom-context-cache-cli-final`.
- Both old-authority and proposed-successor document verifiers passed. Tracked diff checks and untracked-file whitespace checks reported no issues.
- 44 of 46 pre-existing dirty/untracked file hashes remained unchanged; the only intended edits to existing files were `AGENTS.md` and `loom_dev.py`. Real index SHA-256 remained `f8893fb43c825b863c6007a93b83cb0c0add3ced8449d01f9c689fab98bf72cd`; HEAD remained `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`.
- No Rust/compiler tests, Cargo changes, global configuration, authentication, hooks, commits, pushes, tags, compiler phase changes or Context Delta dependency-engine work were performed.

The first focused run caught a display-field overwrite and a case-insensitive Windows fixture collision; both were corrected before the passing runs. One Sol subagent supplied a bounded, hash-pinned read-only safety review. It neither edited files nor granted authority.

Execution logs: `C:\Users\gregg\AppData\Local\Temp\loom-context-cache-full-tests.log` and `C:\Users\gregg\AppData\Local\Temp\loom-context-cache-installed-tests.log`. Logs and cache are local, uncommitted artifacts. No ZIP was generated.
