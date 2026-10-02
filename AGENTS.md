# Loom repository guidance

## Scope and authority

New-session recovery: read [COORDINATION_STATE.md](C:/Users/grego/.codex/reviews/COORDINATION_STATE.md), then check current HEAD/status and your lane's latest hash-bound HANDOFF. The state file is operational only; repository authority and HANDOFFs take precedence. Claude A maintains it; send corrections rather than editing it.

Discover the actual worktree, branch, HEAD, index and dirty files first. Preserve
existing changes and the real index; never reset to a previously reported commit.
Owner standing authorization (2026-10-01): create local commits for authorized
work without requesting commit approval again. Verify the exact staged scope and
preserve unrelated changes. This does not waive required reviews or other
authority boundaries. Push, tag, stash, clean, branch switches, destructive/paid/
external actions and compiler phase advancement require applicable owner
authorization.

Act on requests, accepted recommendations and positive reviews that clear an
authorized next task. Existing explicit or standing authorization counts; do not
ask twice. Routine inspection, testing, preservation, external evidence files
and bounded implementation need no separate permission. Make and report reasonable
reversible choices. Ask one concrete question only for a material ambiguity,
authority conflict, missing decision or significant scope/risk change, after
completing independent authorized work.

Preserve exclusions, read-only scope and stop-for-review boundaries. Tests do not
grant independent acceptance, adoption, conformance, freeze or phase authority;
new semantic adoption and unresolved policy/design choices need an owner decision.
Never bypass sandbox, approvals, managed policy, authentication or global settings
to suppress prompts.

Route semantic authority through the installed target specification, roadmap,
compiler contracts, conformance evidence and active lane brief using
`tools/codex/loom_dev.py context` and `loom-architecture`. Filenames, timestamps and
old assistant reports are not authority. A prior review covers its exact snapshot;
changed source requires reassessment. Preserve dirty lane briefs and their stops.

## Verification and evidence

Owner workflow (2026-10-01): use local, source-bound files and direct Codex/Claude
handoffs. Do not create review ZIPs or archive bundles unless the owner explicitly
requests one. Web ChatGPT reviews are no longer part of the workflow; do not
prepare or wait for that handoff. Use an independent local Codex/Claude reviewer
where a review is required; authors do not approve their own work. Preserve
existing archives, evidence and acceptance boundaries. This changes delivery and
review routing, not semantic authority or verification requirements, and overrides
older packaging/web-review defaults in skills and lane instructions.

State scope and verification profile before editing. Use `rust-change-gates` for
edit, review and read-only freeze-check planning. Owner preference (2026-09-29):
**targeted verification is the default, including implementation review checkpoints.**
Skip `cargo test --all-targets` and/or `cargo test --all-features` unless shared
semantics, production reachability, feature interactions, cross-cutting changes or
unexplained results warrant that coverage; state why. Neither suite is automatic.
This instruction overrides older skill, policy and lane default matrices without
repeated permission.

Run relevant owning regressions, meaningful negative/resource controls and
applicable compile, formatting and preservation checks. Enumerate selected tests;
missing or zero selections fail. Mark omissions NOT RUN, retain historical
nonpasses and never transfer old passes to changed source. Compilation is not an
all-features test. Freeze-check validates evidence; it grants no approval.

Searches and inspection inventories identify candidates, not complete closure.
Resolve exact paths, functions, callers, composite fields, types and precharges
before closing findings. Post-BoundGraph phases must not rediscover declarations
by display name. Do not use floating point for foundational exact semantic identity
or substitute physical representation for semantic authority.

Load only task-relevant skills from `.agents/skills/<name>/SKILL.md`:
`loom-architecture` (authority), `rust-change-gates` (verification),
`rust-dependency-source` (exact locked/offline sources; no substitution or fetching),
`loom-adversarial-review` (source/caller/precharge closure), and
`loom-review-package` only for explicitly requested archive delivery. Packaging
grants no approval or freeze.

Additional local helpers:

- [loom-git-guardrails](.agents/skills/loom-git-guardrails/SKILL.md): inspect the
  Claude Code Git guardrail or perform explicitly authorized hook setup. Tracking
  the skill does not install the hook or authorize settings changes.
- [loom-owner-questionnaire](.agents/skills/loom-owner-questionnaire/SKILL.md):
  present genuine owner-only decisions in plain language and record exact answers.
  Settle factual questions yourself; honor existing authorization and delegation.
- [loom-wait-what](.agents/skills/loom-wait-what/SKILL.md): when the owner asks for
  a clearer explanation, restate the context and decision without changing scope.

Keep private source local. Put logs, receipts, scratch repositories and archives
outside source; do not hide them with `.gitignore`. Alternate-source builds follow
`docs/tooling/LOOM_MUTATION_BUILD_ISOLATION.md`.

## Subagents

Delegate useful independent outcomes; batch related questions and keep trivial
work local. Avoid duplicated exploration, routine shadow reviewers and heavy test
matrices. Use `loom-delegate` for dispatch/integration and `loom-worker` for workers.
Roles in `.codex/agents/` define responsibilities; skills supply methods, never
permissions. Minimal task cards bind exact inputs, allowed actions/paths, output,
verification and stops. Source mismatch stops reliance on the assignment.

Owner model preferences (override older model guidance): use **GPT-6 models only
in Codex**; use the Claude choices below in Claude. Select supported pairs explicitly.

| Model | Task and effort |
|---|---|
| `gpt-6-luna` | Codex grunt work, including easy extraction and mechanical tasks: `max` only. |
| `gpt-6.1-sol` | Grunt worker and workhorse coder: choose any of `low`, `medium`, `high`, `xhigh` or `max` to fit the task. Start with `low` for easy extraction/mechanical work; use more effort as implementation, tracing or review complexity warrants. |
| `gpt-6-astra` | Difficult reasoning, planning, debugging, architecture and proof obligations: `high`, `xhigh`, `max` or `ultra`. Skip `low` and `medium`. |
| Claude Opus 5.5 | Workhorse: `medium`. |
| Claude Sonnet | `low` or `medium` only. Prefer lower-effort Opus over higher-effort Sonnet for usage efficiency. |

These are owner preferences, not benchmark claims. Higher effort cannot fix missing
inputs. Never silently substitute an unavailable model or effort.
Check the current host's supported pairs before dispatch. Report unsupported
selections explicitly; do not guess model aliases or silently lower effort.

The primary schedules within host capacity, with **one active repository writer**
across the team. Only a directly assigned Astra/high-or-higher `loom_coordinator`
may delegate one level; its children and all other roles are leaves. No repository
team-size cap overrides host limits. Read-only roles stay read-only; writers use
exclusive assigned paths/scratch. Do not delegate Git mutation, installation,
network/MCP, global configuration or escalation. Worker tests require exact
parent-assigned commands. The primary verifies decisive evidence, preservation,
gates and owner decisions. Requested settings are not runtime confirmation.

Fast mode stays off; Muse/OpenCode remain disabled. Scoring/performance logging
stays paused (2026-09-15): no grades, attempt/telemetry records, scoring-only audits
or backfills until explicitly resumed. Preserve historical logs; continue ordinary
verification, bug reporting and task provenance without weakening acceptance gates.

## Scoped context

With a valid scoped snapshot, use `loom_dev.py context delta`, then `context show`
for exact ranges/hunks; external cache commands are in
`docs/tooling/LOOM_CONTEXT_DELTA.md`. Prefer targeted reads over unnecessary broad
snapshots. An unchanged hash proves byte equality, not a conclusion, dependency
closure or approval. Inspection receipts record content prepared for display only.
Reopen source for dependency, authority, missing-context or adversarial checks;
qualify identically named helpers by exact path. Caches replace no verification,
source review, independent approval or freeze gate.
