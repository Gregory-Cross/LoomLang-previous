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
| [loom_coordinator](../../.codex/agents/loom_coordinator.toml) | Carry one authorized bounded phase through assigned work and child integration | Direct Astra/medium-or-higher only; explicit one-level envelope; no gate/adoption authority |

All roles use the [worker protocol](../../.agents/skills/loom-worker/SKILL.md)
for input identity, scope compatibility, stops and handoff. They reference
[source evidence](../../.agents/skills/loom-source-evidence/SKILL.md) when needed;
that skill routes to existing compiler/authority/dependency skills only for their
actual tasks. Do not preload every possible skill or copy their bodies into roles.

The old model-named roles are replaced, not left as discoverable aliases:
`loom_luna_extract` -> `loom_extractor`; `loom_terra_trace` -> `loom_tracer`;
`loom_sol_investigate` -> `loom_investigator`; `loom_astra_review` -> `loom_reviewer`;
`loom_sol_finish` -> `loom_finisher`. Historical logs, hashes and pilot reports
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
primary-owned for every depth. Workers return evidence; a coordinator checks its
children, and the primary verifies decisive evidence and records assessments.

Each task card supplies exact inputs, selected skill/reference paths, allowed
actions, output, checks and a stop condition. Required operations outside the
role/card boundary return to the primary; do not skip a gate and claim completion.
A read-only reviewer cannot adopt a writing skill's permissions. A source mismatch
blocks reliance on that snapshot. A reviewed preimage is not approval of a changed
postimage. Missing dependencies are reported, not silently read outside scope.

## One-level coordinator envelope

The primary may assign `loom_coordinator` to a **direct child** explicitly routed
to `gpt-6-astra` at `medium`, `high`, `xhigh`, `max` or `ultra`. Astra/low, other
models and existing read-only/finisher roles remain leaves. A role name is not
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
  the approved scope. It cannot add heavy matrices, change gates, expand permissions,
  install, escalate, use network/MCP, mutate Git or approve acceptance. A smaller
  local check never substitutes for a mandatory final matrix.
- Return child cards/selection reasons, dispatch outcomes, immutable delivery
  identities and verification evidence to the primary. The primary owns all
  logging and strict assessments; no self-grades or inferred runtime confirmation.
  Delegated source review is not the independent acceptance required by a gate.

Example: an Astra/xhigh coordinator owns a Q2 validation handoff; its investigator
checks a fixed caller census while its finisher prepares assigned probe postimages.
The coordinator then checks those postimages and the primary runs any checks or
installation requiring its authority. The existing completion-review stop remains.

## Choose model and effort separately

Project role TOMLs omit `model` and `model_reasoning_effort`; the existing
[project fallback](../../.codex/config.toml) remains Sol/high. Give each spawn an
explicit supported pair when the task warrants another route. These are task-fit
hypotheses, not measured cost/quality rankings:

- Use tools for exact mechanical facts. Luna/xhigh fits very easy finite extraction
  needing light interpretation; max needs a specific reason, not broader scope.
- Terra/medium fits a focused moderate-depth trace with a known endpoint.
- Sol/high fits bounded nontrivial investigation, implementation/document finishing
  and review. Medium can fit explicit, readily checked transformations. Do not
  classify semantic or authority-bearing documentation as automatically easy.
- Astra/medium fits ambiguity, coupled correctness or costly verification/rework;
  low can fit a clearer, narrower version. Consider these before Sol/max without
  assuming superiority or lower usage. Other supported pairs remain available.
- Increase effort for genuine reasoning difficulty, not length or prestige.
  High/xhigh/max/ultra need a task-specific reason; repair missing inputs/scope
  before escalating. No automatic retry ladder or duplicate comparison trials.

For a bounded development lead spanning implementation, evidence and stop gates,
Astra/xhigh is a reasonable starting point; use ultra when the owner requests it
or coupled semantics/review history justify it. This is not a blanket worker boost:
choose leaf routes independently, and prefer a single lead when no
useful split exists. Medium is an eligibility floor, not a mandate to delegate.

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
