# Roles, skills and execution choices

Project convention, implemented 2026-09-10. [AGENTS.md](../../AGENTS.md) retains
standing triggers and boundaries. Roles own responsibilities; skills supply
procedures; the primary owns model/effort policy and the team envelope. This is explicit
instruction composition, not a new plugin, dispatcher or automatic policy engine.

## Choose a responsibility

| Role | Responsibility | Boundary |
|---|---|---|
| [loom_extractor](../../.codex/agents/loom_extractor.toml) | Finite facts, locations and completed-log summaries | Read-only; no semantic/correctness judgment |
| [loom_tracer](../../.codex/agents/loom_tracer.toml) | One caller/type/ownership/precharge chain | Read-only; no global closure or repair design |
| [loom_investigator](../../.codex/agents/loom_investigator.toml) | One substantive question across related sources | Read-only; alternatives are not authority decisions |
| [loom_reviewer](../../.codex/agents/loom_reviewer.toml) | Scrutinize claims, assumptions and counterexamples | Read-only; no approval or repair integration |
| [loom_finisher](../../.codex/agents/loom_finisher.toml) | Finish an assigned document, fixture, helper or patch | Exclusive assigned writes; exact assigned checks only |
| [loom_coordinator](../../.codex/agents/loom_coordinator.toml) | Carry one authorized bounded phase through assigned work and child integration | Direct Astra/high-or-higher only; explicit one-level envelope; no gate/adoption authority |

All roles use the [worker protocol](../../.agents/skills/loom-worker/SKILL.md)
for input identity, scope compatibility, stops and handoff. They reference
[source evidence](../../.agents/skills/loom-source-evidence/SKILL.md) when needed;
that skill routes to existing compiler/authority/dependency skills only for their
actual tasks. Do not preload every possible skill or copy their bodies into roles.

The old model-named roles are replaced by the responsibility-named roles above,
not left as discoverable aliases. Historical logs, hashes and pilot reports
retain their original names. Reissue an old task card with the current role;
do not infer that an already running worker reloads a changed template.

## Compose in either direction

**Skill-first:** the primary follows
[loom-delegate](../../.agents/skills/loom-delegate/SKILL.md), breaks an authorized
workflow into useful steps, and assigns roles. Example: an investigator identifies
document claims; a finisher revises the assigned text; a reviewer checks the actual
postimage. These dependent steps are ordered, not falsely parallelized. A requested
review package then uses the existing package skill under the primary's authority.

**Role-first:** the primary assigns `loom_reviewer` one source-bound report.
The worker loads the common protocol and source-evidence procedure, then uses
architecture or adversarial-review skills only if the question requires them.
It returns findings without acquiring editing or adoption authority.

The same source-evidence procedure can support an investigator, reviewer,
finisher, coordinator or primary. The primary and explicitly authorized
coordinator may use the delegation workflow. The
[records procedure](../../.agents/skills/loom-delegation-records/SKILL.md) remains
primary-owned for every depth, but scoring/logging is paused by owner direction
(2026-09-15). Workers return evidence; a coordinator checks its children, and the
primary verifies decisive evidence without producing performance records.

Each task card supplies exact inputs, selected skill/reference paths, allowed
actions, output, checks and a stop condition. Required operations outside the
role/card boundary return to the primary; do not skip a gate and claim completion.
A read-only reviewer cannot adopt a writing skill's permissions. A source mismatch
blocks reliance on that snapshot. A reviewed preimage is not approval of a changed
postimage. Missing dependencies are reported, not silently read outside scope.

## Cheap leaves from a card

A session directly assigned a card, on any model or effort, may give one-level
leaf work under [loom-delegate](../../.agents/skills/loom-delegate/SKILL.md),
unless its card forbids it. The children are leaves and write only their own
scratch. The coordinator envelope below is the wider grant, for carrying a whole
phase with an exclusive writer slot.

## One-level coordinator envelope

The primary may assign `loom_coordinator` to a **direct child** explicitly routed
to `gpt-6-astra` at `high`, `xhigh`, `max` or `ultra`. Astra/low or medium, other
models and existing read-only/finisher roles cannot hold this envelope. A role name is not
proof of model settings: bind the explicit requested route, report effective
settings only when exposed, and stop delegation if exposed settings conflict.
Do not infer eligibility from an agent name or inherited conversation alone.

- The task card grants useful independent leaf assignments within the same
  bounded phase, without a fixed child-count cap. They are leaves; no grandchildren of
  the coordinator. Use fewer when work is dependent or trivial. Return broader
  scheduling needs to the primary. Do not create a second coordinator layer.
- The primary coordinates host capacity across root workers, coordinators and
  retained open sessions. There is no repository-imposed team-size cap. Reserve
  available slots before dispatch and respect actual host refusals.
- There is **one active repository writer across the whole team**, including the
  primary. The card names its owner. The coordinator can implement directly while
  it owns the slot, or hand exclusive paths to its finisher after it stops writing;
  it cannot keep editing while that leaf owns the slot. Read-only work may overlap.
  Assign scratch outputs explicitly too; never have two owners for the same bytes.
- The root supplies exact permitted commands and required checks. The coordinator
  may assign a subset, order dependencies and select task-fit leaf models within
  the approved scope and the model/effort policy below. Difficult leaf assignments
  may use Astra/xhigh or ultra. It cannot add heavy matrices, change gates, expand permissions,
  install, escalate, use network/MCP, mutate Git or approve acceptance. Follow the
  owner's targeted-verification preference in AGENTS.md; preserve applicable
  checks and acceptance gates without reinstating superseded broad-suite defaults.
- Return child cards/selection reasons, dispatch outcomes, immutable delivery
  identities and verification evidence to the primary. The primary owns all
  verification; performance logging/assessments remain paused. No self-grades or
  inferred runtime confirmation.
  Delegated source review is not the independent acceptance required by a gate.

Example: an Astra/high coordinator owns a Q2 validation handoff; its investigator
checks a fixed caller census while its finisher prepares assigned probe postimages.
The coordinator then checks those postimages and the primary runs any checks or
installation requiring its authority. The existing completion-review stop remains.

## Choose model and effort separately

Current owner direction: `gpt-6.1-terra` at medium or high for cheap leaves and
bounded mechanical work, GPT-6.1 Sol as the workhorse, and GPT-6 Astra for
difficult reasoning. [AGENTS.md](../../AGENTS.md) owns the selection
table. The [project fallback](../../.codex/config.toml) is `gpt-6.1-sol` / `xhigh`; role TOMLs
omit model/effort pins so assignments can choose supported pairs explicitly.
Older families and external providers are not automatic fallbacks. Muse/OpenCode
remain disabled. Historical role names, logs and pilot reports stay unchanged.

Apply the table by obligation:

- Use tools directly for exact mechanical facts. Start with Terra/medium for an
  independent batch of easy extraction or mechanical cleanup with explicit
  acceptance checks. Choose effort to match any deeper analysis the assignment
  requires; higher effort is not a substitute for missing inputs.
- Choose any of `low`, `medium`, `high`, `xhigh` or `max` for `gpt-6.1-sol`
  according to the task. Medium and high are available for bounded
  implementation, tracing and review; xhigh and
  max are available when complexity warrants them. These are starting points,
  not fixed role restrictions. The project default remains `xhigh` when no
  explicit effort is selected; choose a task-fit effort explicitly.
- Use Astra directly for ambiguous, tightly coupled correctness, authority or
  proof obligations when cheaper attempts would likely create rework. For difficult
  delegated work, including parallel assignments, use xhigh or ultra as ordinary
  task-fit choices; no exceptional-case justification or extra approval is needed.
  Choose high when sufficient; low and medium are excluded by owner preference.
  This applies to leaf workers and coordinators. Only a direct Astra/high-or-higher
  coordinator holds the wider envelope; effort does not expand scope or delegation
  authority.

### Usage and host support

Evaluate the whole assignment: useful parallel work, context size, latency,
verification and likely rework. A smaller model at higher effort is not guaranteed
to finish sooner or use less subscription allowance. API token prices do not
establish ChatGPT subscription usage ratios or measured Loom savings. These are
task-fit starting points, not a calibrated cross-model ranking.

After the owner-reported app update on 2026-09-30, the local model catalog
(client 0.159.0) includes `gpt-6.1-sol` with all five owner-selected efforts:
`low`, `medium`, `high`, `xhigh` and `max`. Catalog availability and
configured defaults do not prove that a particular dispatched agent used them.
Always check the current tool's supported pairs, never silently equate API max
with host ultra, and keep requested settings distinct from exposed runtime facts.
Do not assume an existing agent changes models when these files change; reuse it
only if its context and route fit, otherwise dispatch a fresh bounded assignment.

Keep task cards small but sufficient. For accounting/identity questions, name the
consumer, included/excluded fields and negative case; for helper writes, include
platform cases and failure-output constraints. A cheap decisive probe can avoid
large rework. Fix missing premises or weak checks before changing effort. An
attributable delivery defect requires preserving that delivery and strengthening
the next relevant check, not an automatic model ladder.

Put the selection reason in the ordinary task card. No routine shadow reviewers,
comparison trials or score-maintenance agents; required source reviews still
apply. Scoring, telemetry and backlog backfills remain paused; the
[September 15](LOOM_DELEGATION_ANALYSIS_2026-09-15.md) and
[September 13](LOOM_DELEGATION_ANALYSIS_2026-09-13.md) analyses remain historical.
Fast mode requires fresh owner authorization.

### Research basis (checked 2026-09-29)

- [Official GPT-6 guidance](https://developers.openai.com/api/docs/guides/latest-model)
  distinguishes Astra's broad capability and Sol's demanding reasoning.
- [Codex subagents](https://learn.chatgpt.com/docs/agent-configuration/subagents)
  supplies general model/effort guidance; higher effort can increase latency and
  tokens. The current owner table in AGENTS.md overrides these historical
  starting points. API and host choices are distinct; current host support
  governs dispatch.
- [Customization guidance](https://learn.chatgpt.com/docs/customization/overview)
  recommends a small AGENTS.md for standing rules, with workflows in skills.


## Host support and limits

Codex supports project `.codex/agents/` and personal `~/.codex/agents/` TOMLs.
Named-role model/effort pins take precedence over earlier spawn/default choices,
which is why these roles omit them. Parent runtime restrictions still apply.
[Official subagent documentation](https://learn.chatgpt.com/docs/agent-configuration/subagents).

Skill metadata is discoverable before the full instructions are selected and read.
Skills guide an agent's workflow; they do not themselves run as agents or grant
permissions. Referencing a skill is not proof that its body was loaded.
[Official skill documentation](https://learn.chatgpt.com/docs/build-skills).

The collaboration tool exposed during this implementation has no named-role
selector. Use explicit role instructions plus accessible skill paths in the task
card, and supported model/effort arguments. Report this as instruction composition,
not native role loading or proof of TOML sandbox enforcement. If a required host
guarantee is unavailable, return that limitation rather than weaken permissions.

The project leaves `max_concurrent_threads_per_session` unset: Codex selects its
default, and the active host may impose a different limit. This removes the old
project override of three, not platform limits. Do not claim the edit hot-reloads
an existing session. The one-level and write-ownership rules remain separate.
If retained sessions exhaust capacity, reuse relevant agents or continue locally;
do not change global settings or invent unsupported unlimited/depth settings.
Transient model-capacity errors are distinct from exhausted thread slots. The
owner authorizes same-assignment retries with backoff while useful local work
continues; preserve failures, avoid duplicate active work, and keep requested
versus actually exposed model/effort distinct.

Previous [Reddit role examples](https://www.reddit.com/r/codex/comments/1uy2kgo/how_to_make_codex_take_on_different_agent_roles/)
and [context-overhead suggestions](https://www.reddit.com/r/codex/comments/1vdb20n/how_to_use_subagents_without_lighting_your_tokens/)
are practical background, not configuration authority or measured Loom savings.
No catalog patches, global setting changes or permission workarounds are part of
this design. The existing observations/metrics guides remain the detailed source
for grading, attribution and log handling; they are not duplicated here.
