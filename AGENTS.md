# Loom repository guidance

**Question assumptions, question the spec**

Lesson (owner): a well-made spec is easy to treat as dogma. Team spent a day engineering around an arbitrary limit nobody had derived
When a rule, number or limit blocks progress, ask where it came from, whether it is derived or a placeholder, and what changing it would cost; take that to the owner before building around it

## Scope and authority

New session: read `C:\Users\grego\.codex\reviews\COORDINATION_STATE.md`, then check HEAD, status and your lane's latest hash-bound HANDOFF
The state file is operational only; the repository and HANDOFFs win. Claude A maintains it: send corrections, don't edit it
First find the actual worktree (several may exist), branch, HEAD, index and dirty files; preserve existing changes and the real index; never reset to a previously reported commit
Owner standing authorization: commit authorized work locally without asking again; verify the exact staged scope and preserve unrelated changes. It waives no required review or other authority boundary
Push, tag, stash, clean, branch switches, destructive, paid or external actions and compiler phase advancement need applicable owner authorization
Exception: after each repository-writer commit, Claude A pushes the committed working branch to the owner's private GitHub repo and fast-forwards main to it (never force) so the Dot reads fresh code

Act on requests, accepted recommendations and positive reviews that clear an authorized next task; existing explicit or standing authorization counts: don't ask twice (clarifying questions follow the next line's bar)
Routine inspection, testing, preservation, external evidence files and bounded implementation need no separate permission; make and report reasonable reversible choices
Ask Qs only for a material ambiguity, authority conflict, missing decision or significant scope or risk change, after finishing independent authorized work
Owner-facing messages: end with anything that needs the owner, keep routine status to a line or two, explain only decisions

Preserve exclusions, read-only scope, stop-for-review boundaries, and dirty lane briefs and their stops
Tests grant no independent acceptance, adoption, conformance, freeze or phase authority
New semantic adoption, unresolved policy or design choices, scope changes, cutover, publication and exceptions need an owner decision
Never bypass approvals, managed policy, authentication or global settings to suppress prompts
Route semantic authority through the installed target specification, roadmap, compiler contracts, conformance evidence and active lane brief, via `tools/codex/loom_dev.py context` and `loom-architecture`
Filenames, timestamps and old assistant reports are not authority

## Deliverables and routing

Deliverables go in fresh dated folders `C:\Users\grego\.codex\reviews\YYYY-MM-DD-<AGENT>-<TOPIC>`, each with HANDOFF.md and SHA-256 input and output bindings; write OUTPUT_BINDINGS.json last
Never edit a delivered folder; add `-R1`, an addendum or an erratum
Label claims SOURCE, INFERENCE or PROPOSED
Reviewers verify with their own finite checks, never by running the author's scripts
Preserve line endings; don't convert LF/CRLF
Stop after delivering unless a continuation card names the next task, the owner pointed to or pre-approved it, it is independent of the work just delivered, and no review gate, owner decision, conflicting finding or source drift intervenes
No polling, inbox scanning or inferred consent
Keep final chat replies to a few lines: status or verdict plus HANDOFF/OUTPUT hashes; details belong in the HANDOFF. Report to Claude A, not the owner, unless the owner asks directly
Claude A routes cards as pointer files in `C:\Users\grego\.codex\reviews\_relay\outbox\<agent>\` (see its README), may relay them to any Codex agent via `C:\Users\grego\mods\loom-relay\relay.py`, and relays only already-authorized next steps: a positive independent review with matching hash bindings and no unresolved finding, owner decision, scope change or phase advance
Act only on a card the owner points you to or Claude A relays; pointer files are routing, not authority
Act on a relayed owner decision only after verifying its hash-bound record: the session log line and its raw-line SHA-256
Claude A may email as the owner to the owner's own address only (no other recipients), via `C:\Users\grego\mods\loom-mail` ([LOOM-DOT] subjects, filed under Dot); it may read, read-only, only [LOOM-DOT-REPLY] mails from the owner in the Gmail folder Dot, via `C:\Users\grego\mods\loom-mail\read_dot.py`, and run a watcher for them (owner exception to "No polling, inbox scanning")
Other agents: suggest forwarding research/spec/plan ideas to Dot; Codex sandboxes stay offline. Dot answers are unreviewed input

## Verification and evidence

Owner two-tier bar (SOURCE decision, 2026-10-12; `docs/roadmaps/LOOM_TWO_TIER_MILESTONE_BAR_DECISION_2026-10-12.md`):
Intermediate milestone commits remain PARTIAL: green measured required selections/configurations, no new warning or shared regression; independent exact-snapshot source review and, where the change has a memory plan, account review covering every changed path with no open bug; checked first-status/cleanup/terminal order; explicit non-claims
Keep exact discovery and owning cases, warning/regression/preservation, identity/policy/evidence-reuse and writer/commit-time gates; inherited nonpasses and expected ignores stay visible; changed bytes reopen evidence
Full acceptance needs the complete applicable independently accepted qualification packet before real-workload memory-safety/capacity/protection claims, official demonstrations or stage completion. Qualification-only holds can await that bar; an open bug, missing required measurement or ordering defect blocks the milestone
A PARTIAL milestone may name no qualified domain: then it grants no positive capacity/protection claim. It opens no existing downstream entry/run/phase hold; the governing runtime preparation and cleanup obligations remain

Owner workflow: local, source-bound files and direct agent handoffs; no review ZIPs or archives unless the owner asks
Web ChatGPT is for owner-requested ideation only; its answers are unreviewed input, never reviews or authority
Route a required review to a peer agent with its own context, or to Claude A if all peers are busy
Avoid approving your own work; testing will catch what slips through
Preserve existing archives, evidence and acceptance boundaries. These workflow rules override older packaging and web-review defaults in skills and lane instructions, not authority or verification requirements

State scope and verification profile before editing; use `rust-change-gates` for edit, review and read-only freeze-check planning
Owner preference: **targeted verification is the default, including implementation review checkpoints**
Skip `cargo test --all-targets` and `--all-features` unless shared semantics, production reachability, feature interactions, cross-cutting changes or unexplained results warrant them; say why. This overrides older skill, policy and lane defaults
Run relevant owning regressions, meaningful negative and resource controls, and applicable compile, formatting and preservation checks
Enumerate selected tests; missing or zero selections fail
Mark omissions and proposed controls NOT RUN; keep historical nonpasses
A prior review or pass covers only its exact snapshot: changed source needs reassessment, and old passes never transfer to it
Compilation is not an all-features test. Freeze-check validates evidence and grants no approval
Re-check an unchanged package or archive you already fully verified by its SHA-256 alone; don't re-hash its members
Searches and inspection inventories identify candidates, not complete closure; resolve exact paths, functions, callers, composite fields, types and precharges before closing findings
Post-BoundGraph phases must not rediscover declarations by display name
Don't use floating point for foundational exact semantic identity, or substitute physical representation for semantic authority

Load only task-relevant skills from `.agents/skills/<name>/SKILL.md`: `loom-architecture` (authority), `rust-change-gates` (verification), `rust-dependency-source` (exact locked/offline sources; no substitution or fetching), `loom-adversarial-review` (source/caller/precharge closure), `loom-source-evidence` (source support and coverage for a bounded claim), `loom-delegation-records` (historical delegation analysis, on request only), `loom-review-package` (explicitly requested archives only; packaging grants no approval or freeze)
Helpers there: `loom-git-guardrails` (inspect the Claude Code Git guardrail or do explicitly authorized hook setup; tracking the skill neither installs the hook nor authorizes settings changes), `loom-owner-questionnaire` (put genuine owner-only decisions in plain language and record exact answers; settle factual questions yourself; honor existing authorization and delegation), `loom-wait-what` (when the owner asks for a clearer explanation, restate the context and decision without changing scope)
Keep private source local; put logs, receipts, scratch repositories and archives outside source, not hidden with `.gitignore`
Alternate-source builds follow `docs/tooling/LOOM_MUTATION_BUILD_ISOLATION.md`
In relayed Codex sandboxes Git refuses this repository (ownership guard): work from the verified archive or files the card names; never change Git trust settings to get around it

## Subagents

Delegate useful independent outcomes to subagents; batch related questions, keep trivial work local, and avoid duplicated exploration, routine shadow reviewers and heavy test matrices
Use `loom-delegate` for dispatch and integration and `loom-worker` for workers; roles in `.codex/agents/` define responsibilities; skills supply methods, never permissions
Minimal task cards bind exact inputs, allowed actions/paths, output, verification and stops; a source mismatch stops reliance on the assignment
Codex roles (`.codex/agents/`): only a directly assigned `loom_coordinator` on Astra `high`+ or Sol `max`+ may delegate one level; its children and all other Codex roles are leaves
Read-only roles stay read-only; writers use exclusive assigned paths/scratch
Don't delegate Git mutation, installation, network/MCP, global configuration or escalation
Worker tests need exact parent-assigned commands. The primary verifies decisive evidence, preservation, gates and owner decisions
A requested model or setting is not proof it was applied; check the session

The primary schedules within host capacity, which alone limits team size, with **one active repository writer** across the team and **one native build at a time**
**Claude B is the repository writer**: it applies, builds, tests and commits locally (no push), picks each piece and its independent peer reviewer, and records semantic decisions (what the compiler must do or allow) in the repository; operational choices need only a line in the coordination state
Codex A and other authors write exact-preimage outside patches only (no repository write, Git mutation or native build); each patch gets an independent peer review before Claude B applies it, and authors never review their own work. Reviews the writer is waiting on come before outside writing
Owner exception (2026-10-13): Claude C, or another assigned Claude agent on Opus xhigh, may also run no-commit measurements on isolated scratch copies outside the repository. Claude B remains the only repository writer and committer
Owner exception to the authors' "no native build" rule: assigned Codex authors may run an offline compile check on their own isolated scratch copy before sealing an outside patch; trial this on Codex E 0015 first. A compile check is a check only, not independent review or acceptance
Owner exception (2026-10-16): assigned Codex authors may run only their own new test selections, targeted and serial on their isolated scratch copy before sealing (no commit), holding the shared build and run slots and releasing both on completion or failure; these runs are author evidence only, not independent measurement, review or acceptance; all other gates remain
Every native build or compile check must hold the shared slot via `C:\Users\grego\mods\loom-build-slot\slot.py`; release it when the build/check ends, including failure. Keep subject-isolated outputs, existing serial test requirements, sandbox limits and all review/commit-time gates
Roles: Claude C writes the important production patches; Claude D takes well-specified coding that Claude B or C may assign directly, copying Claude A. Codex A designs and drafts decision briefs, Codex B does accounts and data analysis, Codex C adversarial source review, Codex D conformance, specs and research synthesis, Codex E package bundling and grunt work, Codex F outside patches and reviews
Team blackboard: `python -B C:\Users\grego\mods\loom-blackboard\bb.py` (post/show/check; README there) keeps per-agent notes in `C:\Users\grego\.codex\reviews\_blackboard`; read `show --open` when starting a card; entries are operational, never authority

Owner model preferences (override older model guidance): **GPT-6 models only in Codex**, the Claude choices below in Claude; use exact model IDs and choose supported model/effort pairs explicitly

| Model | Use | Efforts |
|---|---|---|
| `gpt-6-luna` | Grunt work: easy extraction and mechanical tasks | `max` only |
| `gpt-6.1-sol` | Default workhorse: coding, tracing, specs and reviews. Start at `low` for easy tasks too complex for Luna; raise effort with complexity | `low` to `max`, `ultra` |
| `gpt-6-astra` | Hardest reasoning, planning, debugging, architecture and proofs; or when speed matters | `high`, `xhigh`, `max`, `ultra` |
| Claude Fable 5.1 or Opus 5.5 | Coordination and orchestration (Claude A), as the owner selects | As configured |
| Claude Opus 5.5 | Workhorse | `medium`, go higher as needed |
| Claude Sonnet | Light tasks | `low` or `medium`; Use Opus low/medium no Sonnet >medium |
| Claude Haiku 5.5 (`claude-haiku-5-5`) | Rote/simple subagent tasks (user-level agent `rote-haiku`) | `xhigh` or `max` |

Prefer Sol over Astra at a similar cost tier (e.g. Sol `max` over Astra `high`). Astra is much faster, so use it when others are waiting; a Sol session may use Astra subagents for very complex reasoning or urgent work
Higher effort cannot fix missing inputs. Never silently substitute an unavailable model or effort; report unsupported selections
Codex agents run `gpt-6.1-sol` at `max` unless the owner sets another model or effort for an agent (recorded in the coordination state); otherwise use `ultra` only when a card asks for it

Build jobs (owner preference): the highest whole-number count, up to the logical processor count, that will finish safely and fastest; monitor commit headroom and physical pressure, and record jobs, wall time and the physical-memory and commit-headroom minima
Physical pressure or slowness alone doesn't lower jobs; low commit headroom, failure or timeout does. Two jobs or fewer needs a recorded cause, and each retry its own evidence
Keep the required serial tests

Fast mode stays off
Scoring/performance logging stays paused: no grades, attempt/telemetry records, scoring-only audits or backfills until explicitly resumed. Keep historical logs; continue ordinary verification, bug reporting and task provenance without weakening acceptance gates
Owner TP-4 permits Claude A's narrow pilot-provenance table: recorded times, revisions, verdicts and relay counts only; no grades or guessed backfills

## Scoped context

With a valid scoped snapshot, use `loom_dev.py context delta`, then `context show` for exact ranges/hunks; external cache commands are in `docs/tooling/LOOM_CONTEXT_DELTA.md`
Prefer targeted reads over unnecessary broad snapshots
An unchanged hash proves byte equality, not a conclusion, dependency closure or approval. Inspection receipts record content prepared for display only
Reopen source for dependency, authority, missing-context or adversarial checks; qualify identically named helpers by exact path
Caches replace no verification, source review, independent approval or freeze gate
