# Loom Wave 0 Worktree Authority Census

**Census date:** 2026-08-15  
**Selected integration authority:** `C:\Users\gregg\Loom-release-repair`  
**Selected baseline:** `69f15d66c64c79bbbef193be605e97e2c1f06fc2` — Remove obsolete compiler scaffolding

## Decision

`Loom-release-repair` is the writable integration line. It contains the strongest
executable compiler history (`fd4e372`) plus the two bounded release repairs:

```text
ae7dfd9 Harden native host ownership boundaries
69f15d6 Remove obsolete compiler scaffolding
```

The compiler head `fd4e372` is an ancestor of the selected baseline. No tracked
source edit existed in `Loom-release-repair` at selection time. Its untracked files
were the proposed authority drafts and the extracted v0.3.2 package; they have now
received explicit canonical or archival disposition.

The reviewed MG1–MG4 source authority is `Loom-semantic` at `79548b4`. Its 24
semantic commits form the contiguous range `bf713f7^..79548b4`. The branch also
inherits eight LoomLab commits before `bf713f7`; those LoomLab commits are not part
of the semantic import. W0-C must therefore use reviewed semantic-only cherry-picks
or a source-preserving port rather than merging the entire branch.

Local immutable reference points were created before installation:

```text
w0-baseline/release-repair-69f15d6
w0-source/mastergraph-mg4-79548b4
```

## Git repositories and linked worktrees

| Path | Git role | Branch / HEAD | Dirty state at census | Disposition |
|---|---|---|---|---|
| `C:\Users\gregg\Loom` | primary Git directory and LoomLab worktree | `codex/loomlab-atomic-metric-pilot` / `358ad94` | clean | Frozen LoomLab/B3r evidence line; not an integration base. |
| `C:\Users\gregg\Loom-audit` | linked detached worktree | detached / `d3ad541` | two accidental untracked filenames | Preserve for forensic cleanup; do not import. |
| `C:\Users\gregg\Loom-b3r-review` | linked worktree | `codex/b3r-v2-final-review` / `cb8532a` | clean | Frozen B3r review result. |
| `C:\Users\gregg\Loom-compiler` | linked compiler worktree | `codex/compiler-vector-parametric` / `fd4e372` | `src/lib.rs` modified | Compiler source reference. The protected edit changes only the first comment from `src/main.rs` to `src/lib.rs`; SHA-256 `466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C`. Do not modify or stage it. |
| `C:\Users\gregg\Loom-release-repair` | independent clone of compiler worktree; selected integration authority | `codex/rc1-native-host-ownership` / `69f15d6` | no tracked edits; authority drafts/package untracked | Writable Wave 0 integration line. |
| `C:\Users\gregg\Loom-semantic` | linked semantic worktree | `codex/semantic-kernel-v1` / `79548b4` | untracked `tools/master_graph_types/Cargo.lock` | Read-only MG1–MG4 source authority; generated lockfile remains isolated. |
| `C:\Users\gregg\Loom-publication` | linked publication worktree | `codex/publication-readiness` / `cb81c49` | publication reports untracked | Publication evidence only; no implementation authority. |
| `C:\Users\gregg\Loom-public-export` | independent public export | `main` / `953b7c5` | launch/issue drafts untracked | Public snapshot and drafting evidence; not merged. |
| `C:\Users\gregg\Loom-recovery-test` | detached independent worktree | detached / `d3ad541` | clean | Recovery test reference only. |
| `C:\Users\gregg\Loom-historical-recovery` | independent historical repository | `main` / `87c0188` | recovery reports and exact recovered source untracked | Historical evidence quarantine; never merged wholesale. |

## Non-repository evidence and build directories

| Path class | Disposition |
|---|---|
| `C:\Users\gregg\Bertram-R0` | Exact recovered source corpus. Immutable historical evidence. |
| `C:\Users\gregg\Loom-og-spec-recovery` | Specification recovery evidence. Read-only. |
| `C:\Users\gregg\Loom-target-*` | Cargo build outputs/target directories. Generated, non-authoritative, never imported. |

## Ancestry summary

The selected release-repair head is:

- 2 commits ahead of `fd4e372`, with `fd4e372` as its merge base;
- 73 commits unique relative to `79548b4`, while the semantic line has 32 commits
  unique relative to it; their merge base is `e94bfea`;
- 148 commits ahead of the current local `main` head `80d37c0`;
- 13 commits ahead of `publication-prep` `861e873`.

The semantic line's 32 unique commits comprise eight frozen LoomLab/B3r commits
followed by the 24 semantic/MasterGraph commits. This proves that an unrestricted
merge would import unrelated research history.

## W0-A gate result

```text
PASS
```

- one integration HEAD is named;
- every observed dirty/untracked path has an isolation or installation disposition;
- compiler fixes unique to the release-repair line are retained;
- all 24 semantic/MG commits are named by a precise source range;
- recovery, publication, LoomLab, and build-output authority remains isolated.

