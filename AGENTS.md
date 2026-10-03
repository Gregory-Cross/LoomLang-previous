# Loom repository guidance

**Question assumptions, question the spec**

Lesson (owner, 2026-10-03): a well-made spec is easy to treat as dogma. The team spent a day
engineering around a 64 MiB limit that nobody had derived. When a rule, number or limit blocks
progress, first ask where it came from, whether it is derived or a placeholder, and what changing
it would cost; take that question to the owner before building around it.

## Scope and authority

New-session recovery: read [COORDINATION_STATE.md](C:/Users/grego/.codex/reviews/COORDINATION_STATE.md), then check current HEAD/status and your lane's latest hash-bound HANDOFF. The state file is operational only; repository authority and HANDOFFs take precedence. Claude A maintains it; send corrections rather than editing it.

Discover the actual worktree (several may exist), branch, HEAD, index and dirty files first. Preserve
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
completing independent authorized work. In owner-facing messages, lead with anything
that needs the owner, keep routine status to a line or two, and explain only decisions.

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

## Deliverables and routing

Deliverables go in fresh dated folders under
`C:\Users\grego\.codex\reviews\YYYY-MM-DD-<AGENT>-<TOPIC>`, each with a HANDOFF.md and
SHA-256 input/output bindings. Never edit a delivered folder; add `-R1`, an addendum
or an erratum. Label claims SOURCE, INFERENCE or PROPOSED, and mark proposed controls
NOT RUN. Reviewers verify with their own finite checks, never by running the author's
scripts. Preserve line endings; do not convert LF/CRLF. Write OUTPUT_BINDINGS.json last.
Stop after delivering unless a pre-approved continuation card names the next task.
A pointer card may name the next card: continue only when the owner has pointed to
or pre-approved it, it is independent of the work just delivered, and no review
gate, owner decision, conflicting finding or source drift intervenes. No polling,
inbox scanning or inferred consent. Claude A may route messages as pointer files in
`C:\Users\grego\.codex\reviews\_relay\outbox\<agent>\` (see its README); act only on
the file the owner points you to. Pointer files are routing, not authority.
Act on a relayed owner decision only after verifying its hash-bound record.
For the next two increments (2026-10-02 pilot), D may prepare receipts only in
A's assigned external prep/ folder; A verifies decisive facts, seals and delivers.

## Verification and evidence

Owner workflow (2026-10-01): local, source-bound files and direct agent handoffs.
No review ZIPs or archives unless the owner asks. Web ChatGPT is used only for
owner-requested ideation; its answers are unreviewed input, never reviews or
authority. Where a review is required, route it to a peer agent with its own context,
not to the author's subagent; authors never approve their own work. If only a subagent
review is possible, use a different model from the author's. Preserve existing archives, evidence and acceptance
boundaries. This changes routing, not authority or verification requirements, and
overrides older packaging and web-review defaults in skills and lane instructions.

State scope and verification profile before editing. Use `rust-change-gates` for
edit, review and read-only freeze-check planning. Owner preference (2026-09-29):
**targeted verification is the default, including implementation review checkpoints.**
Skip `cargo test --all-targets` and/or `cargo test --all-features` unless shared
semantics, production reachability, feature interactions, cross-cutting changes or
unexplained results warrant that coverage; state why. Neither suite is automatic.
This overrides older skill, policy and lane defaults.

Run relevant owning regressions, meaningful negative/resource controls and
applicable compile, formatting and preservation checks. Enumerate selected tests;
missing or zero selections fail. Mark omissions NOT RUN, retain historical
nonpasses and never transfer old passes to changed source. Compilation is not an
all-features test. Freeze-check validates evidence; it grants no approval. Re-check an unchanged
package or archive you have already fully verified by its SHA-256 alone; do not re-hash its members.

Searches and inspection inventories identify candidates, not complete closure.
Resolve exact paths, functions, callers, composite fields, types and precharges
before closing findings. Post-BoundGraph phases must not rediscover declarations
by display name. Do not use floating point for foundational exact semantic identity
or substitute physical representation for semantic authority.

Load only task-relevant skills from `.agents/skills/<name>/SKILL.md`:
`loom-architecture` (authority), `rust-change-gates` (verification),
`rust-dependency-source` (exact locked/offline sources; no substitution or fetching),
`loom-adversarial-review` (source/caller/precharge closure), `loom-source-evidence`
(source support and coverage for a bounded claim), `loom-delegation-records`
(historical delegation analysis only when requested; scoring stays paused), and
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
`docs/tooling/LOOM_MUTATION_BUILD_ISOLATION.md`. Inside relayed Codex sandboxes Git refuses this
repository (ownership guard): work from the verified archive or files the card names, and never
change Git trust settings to get around it.

## Subagents

Delegate useful independent outcomes to subagents; batch related questions and keep trivial
work local. Avoid duplicated exploration, routine shadow reviewers and heavy test
matrices. Use `loom-delegate` for dispatch/integration and `loom-worker` for workers.
Roles in `.codex/agents/` define responsibilities; skills supply methods, never
permissions. Minimal task cards bind exact inputs, allowed actions/paths, output,
verification and stops. Source mismatch stops reliance on the assignment.

Owner model preferences (override older model guidance): use **GPT-6 models only
in Codex**; use the Claude choices below in Claude. Use exact model IDs and select
supported model/effort pairs explicitly.

| Model | Use | Efforts |
|---|---|---|
| `gpt-6-luna` | Grunt work: easy extraction and mechanical tasks | `max` only |
| `gpt-6.1-sol` | Default workhorse: coding, tracing, specs and reviews. Start at `low` for easy tasks too complex for Luna; raise effort with complexity | `low` to `max`, `ultra` |
| `gpt-6-astra` | Hardest reasoning, planning, debugging, architecture and proofs; or when speed matters | `high`, `xhigh`, `max`, `ultra` |
| Claude Fable 5.1 or Opus 5.5 | Coordination and orchestration (Claude A), as the owner selects | As configured |
| Claude Opus 5.5 | Workhorse | `medium` |
| Claude Sonnet | Light tasks | `low` or `medium`; prefer lower-effort Opus over higher-effort Sonnet |

Prefer Sol over Astra at a similar cost tier (for example, Sol `max` over Astra
`high`). Astra is much faster, so use it when others are waiting. A Sol session may
use Astra subagents for very complex reasoning or urgent work.

These are owner preferences. Higher effort cannot fix missing inputs. Never
silently substitute an unavailable model or effort; report unsupported selections.

The primary schedules within host capacity, with **one active repository writer**
across the team and **one native build at a time**. Owner TP-2a (2026-10-03): Claude B
(Opus 5.5) is the standing outside patch writer. A selects each piece and its
independent peer reviewer, then applies, builds and commits. Claude B writes
exact-preimage external proposals only: no repository write, Git mutation or
native build. It remains default reviewer for work it did not write; another
peer reviews its patches and conformance. Reviews A is waiting on take priority
over outside writing. Further repository patches by D need a separate decision;
D's authorized external evaluator work continues.

Owner build-jobs preference (2026-10-03): estimate the highest whole-number count
up to the logical processor count that will complete safely and finish fastest;
record jobs, wall time and physical-memory/commit-headroom minima. Physical
pressure or slowness alone does not lower jobs; low commit headroom, failure or
timeout does. Keep monitoring, one native build and required serial tests;
two jobs or fewer needs a recorded cause, and each retry its own evidence.
Watch current commit headroom and physical pressure.

Only a directly assigned
`loom_coordinator` on Astra `high`+ or Sol `max`+ may delegate one level; its
children and all other roles are leaves. Team size is limited only by host capacity.
Read-only roles stay read-only; writers use exclusive assigned paths/scratch. Do not
delegate Git mutation, installation, network/MCP, global configuration or escalation.
Worker tests require exact parent-assigned commands. The primary verifies decisive
evidence, preservation, gates and owner decisions. A requested model or setting is
not proof it was applied; check the session.

Fast mode stays off; Muse/OpenCode remain disabled. Scoring/performance logging
stays paused (2026-09-15): no grades, attempt/telemetry records, scoring-only audits
or backfills until explicitly resumed. Preserve historical logs; continue ordinary
verification, bug reporting and task provenance without weakening acceptance gates.
Owner TP-4 (2026-10-02) permits Claude A's narrow pilot-provenance table: recorded
times, revisions, verdicts and relay counts only; no grades or guessed backfills.

## Scoped context

With a valid scoped snapshot, use `loom_dev.py context delta`, then `context show`
for exact ranges/hunks; external cache commands are in
`docs/tooling/LOOM_CONTEXT_DELTA.md`. Prefer targeted reads over unnecessary broad
snapshots. An unchanged hash proves byte equality, not a conclusion, dependency
closure or approval. Inspection receipts record content prepared for display only.
Reopen source for dependency, authority, missing-context or adversarial checks;
qualify identically named helpers by exact path. Caches replace no verification,
source review, independent approval or freeze gate.
