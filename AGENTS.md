# Loom repository guidance

Discover the actual worktree, branch, HEAD, index, and dirty files before acting.
Never reset to a previously reported commit. Preserve pre-existing changes and
the real Git index. Do not commit, push, tag, stash, clean, switch branches, or
advance a compiler phase without applicable user authorization. Existing explicit
or standing authorization counts; do not ask the user to repeat it.

## Continuation without redundant authorization prompts

Owner preference : reduce conversational approval round trips. Treat
requests to act, accepted recommendations, and supplied positive reviews with a
clear next bounded task as instructions to proceed within the applicable scope,
not invitations to ask another "Do you authorize?" or "Shall I proceed?" question.
Verify prerequisites, state the next action briefly, and do the work.

Routine inspection, test selection/execution, preservation checks, external
evidence packaging, and necessary bounded implementation steps within an
authorized task do not need separate conversational permission. Use reasonable,
reversible assumptions for minor implementation choices and report them. When a
review clears the required checkpoint and identifies an unambiguous next task
within the owner's approved development scope, continue without requiring a
second yes merely to convert review acceptance into execution permission.

This preference removes redundant confirmation, not substantive authority gates.
Do not fabricate owner adoption, independent review acceptance, gate completion,
conformance, or permission for a materially different task. Preserve explicit
current exclusions and stop-for-review boundaries until their required evidence
or decision actually exists. A read-only task stays read-only; a pending review
is not accepted merely because tests passed. New semantic adoption or unresolved
policy/design choices still need a real owner decision. Git publication,
destructive actions, paid/external effects, and work outside the authorized scope
still require applicable authorization, but never ask twice for authorization
already given and still valid.

Ask one concise question only when a material ambiguity, conflicting authority,
missing required decision, or significant scope/risk change prevents safe
progress. First finish any independently useful work already authorized. Name
the concrete decision needed rather than issuing a generic permission request.

Do not change or bypass sandbox permissions, tool approval requirements, managed
policy, authentication, or global configuration to suppress prompts. Those are
separate from the conversational confirmations governed by this section.

Current semantic authority is selected from the installed target specification,
roadmap, compiler contracts, conformance evidence, and the active lane brief—not
from filename suffixes, timestamps, or old assistant reports. Use
`tools/codex/loom_dev.py context` and the `loom-architecture` skill for bounded
authority routing. A citation to an exact previous snapshot remains valid for
that snapshot; it does not establish a claim about changed current source
without the necessary reassessment.

Before editing, state the exact task scope and verification profile. Use
`rust-change-gates` for edit, review, and read-only freeze-check planning. A small
diff does not reduce a mandatory final matrix. Missing or zero-selected tests are
failures. Freeze-check is evidence validation only; it never grants approval.

Search results and the inspection inventory are candidate lists, not completeness
proofs. Resolve exact paths, functions, callers, composite fields, types, and
precharges before closing a finding. Post-BoundGraph compiler phases must not
rediscover declarations by display name. Do not introduce floating-point values
as foundational exact semantic identities or silently substitute physical
representation for semantic authority.

Use `rust-dependency-source` for exact locked, offline dependency source. Do not
substitute versions or fetch as a side effect. Use `loom-adversarial-review` for
source/caller/precharge closure work. Use `loom-review-package` explicitly for
review artifacts; packages never confer independent approval or freeze authority.

The active lane brief is repository evidence and may be dirty. Preserve its stop
rules. Put logs, receipts, scratch repositories, and archives outside the source
tree. Do not hide them through `.gitignore`. Keep private source local.
All alternate-source builds use `docs/tooling/LOOM_MUTATION_BUILD_ISOLATION.md`.

Repository-local skills:

- `.agents/skills/loom-architecture/SKILL.md`
- `.agents/skills/rust-change-gates/SKILL.md`
- `.agents/skills/rust-dependency-source/SKILL.md`
- `.agents/skills/loom-adversarial-review/SKILL.md`
- `.agents/skills/loom-review-package/SKILL.md`

## Bounded subagent delegation

Delegate independent work when its expected benefit justifies context and
integration overhead. Keep tiny finishing tasks local; batch related questions
into one bounded assignment. Do not manufacture subtasks or duplicate work.

Use `.agents/skills/loom-delegate/SKILL.md` to plan, dispatch and integrate work.
Roles in `.codex/agents/` define responsibilities; skills define reusable methods;
the task card binds inputs, actions, output, verification and stopping conditions.
Workers use `.agents/skills/loom-worker/SKILL.md`. Read only selected skills and
their relevant dependencies, not every role or procedure. See
`docs/tooling/LOOM_SUBAGENT_ROLES.md` for composition and model/effort heuristics.

Choose model/effort separately from role: start with Sol/high for routine bounded
work, xhigh for harder work, and Terra/Luna for easy, readily checked tasks.
Use Sol/ultra only for a named additional reasoning burden.
Use Astra/low through high when warranted; above high only for exceptionally
difficult work with a specific recorded reason. See the role guide for task-fit
heuristics, not a cross-model ranking. Requested settings do not prove runtime settings.

The primary owns scheduling and may authorize a direct Astra subagent at medium
or higher effort as `loom_coordinator`: one level of delegation; children are
leaves. Choose team size by useful independent work and host capacity, without a
repository count cap. Keep one active repository writer across the team.
Other roles cannot delegate. Use minimal context
and source-bound task cards; identity mismatch stops work. No duplicate heavy
test matrices. Read-only roles stay read-only; writers use only assigned paths
or scratch outputs. Skills cannot expand permissions.
Do not delegate Git mutation, installation, network/MCP use, global configuration
or escalation. Worker tests require exact parent-assigned commands; the primary
verifies decisive evidence, preservation and applicable gates/owner decisions.

Subagent scoring and performance logging are paused by owner direction
(2026-09-15): no new grades, attempt/telemetry records, scoring-only provenance
audits or backlog backfills until explicitly resumed. Preserve existing logs.
Continue ordinary delivery verification, bug reporting and task-relevant
provenance checks; the pause changes no correctness or acceptance gate.

## Scoped context cache

When a valid prior scoped snapshot is available, start a bounded investigation
with `tools/codex/loom_dev.py context delta`, then request exact ranges or hunks
with `context show`. See `docs/tooling/LOOM_CONTEXT_DELTA.md` for the explicit
external cache directory and commands. No automatic baseline or broad snapshot
is required when targeted reads would be cheaper.

An unchanged hash is a byte cache hit, not proof that a conclusion, dependency
closure, or approval remains valid. Inspection receipts record only content
prepared for display. Reopen unchanged source for concrete dependency, authority,
missing-context, or adversarial-review reasons. Preserve exact path qualification
for identically named helpers. Never substitute cache output for mandatory
verification, source-bound review, independent approval, or freeze gates.
