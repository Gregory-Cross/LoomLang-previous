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
primary-owned for every depth, but scoring/logging is paused by owner direction
(2026-09-15). Workers return evidence; a coordinator checks its children, and the
primary verifies decisive evidence without producing performance records.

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
  the approved scope and the model/effort policy below, including the Astra
  above-high exception. It cannot add heavy matrices, change gates, expand permissions,
  install, escalate, use network/MCP, mutate Git or approve acceptance. A smaller
  local check never substitutes for a mandatory final matrix.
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

Project role TOMLs omit `model` and `model_reasoning_effort`; the existing
[project fallback](../../.codex/config.toml) remains Sol/high. Owner direction
(2026-09-13) supersedes the earlier Astra/xhigh development-lead default: use Sol
more often, with Astra normally capped at high. Give assignments explicit supported
pairs rather than inheriting the primary's expensive route. These are practical
selection hypotheses, not measured cost/quality rankings:

| Task shape | Starting choices |
|---|---|
| Exact mechanical facts | Tools; no subagent merely to relay their output |
| Very easy finite extraction or straightforward bounded cleanup with an explicit oracle | Luna/low or medium; Terra/low or medium when light interpretation is needed |
| Focused trace with a known endpoint or readily checked small change | Terra/medium or high; Sol/high if nontrivial reasoning remains |
| Routine substantive implementation, documentation or review with a clear contract | Sol/high; xhigh when several interacting cases need sustained reasoning |
| Demanding but well-bounded investigation, implementation or review needing sustained reasoning | Sol/xhigh or ultra; use ultra for a concrete additional reasoning burden, not by default |
| Ambiguous or tightly coupled correctness, authority or proof obligations | Astra/low for a narrow, clearer case; medium or high as the coupling and rework risk increase |
| Experimental scratch-only helper or prototype with explicit deterministic acceptance checks | Muse/high may be tried narrowly; include critical platform and boundary cases and independently verify the result; one delivery does not establish a route ranking |

Do not classify semantic or authority-bearing documentation as easy merely because
it is prose. Conversely, a compiler-related task is not automatically difficult.
Choose the least expensive plausible route for the actual obligation and verification
cost, without asserting that a cheaper model or lower effort always finishes sooner.
Treat contract clarity, oracle strength, platform sensitivity and semantic coupling
as separate inputs. Increase effort for a named residual reasoning burden, not
to compensate for missing inputs or unspecified acceptance criteria.
An attributable first-delivery defect prompts a task-card/oracle review: include
the missed case in the next relevant check and preserve the original delivery.
It does not by itself justify an automatic model or effort ladder.

The [September 15 log review](LOOM_DELEGATION_ANALYSIS_2026-09-15.md) extends the
[September 13 review](LOOM_DELEGATION_ANALYSIS_2026-09-13.md), without establishing
a model ranking or measured savings. Performance scoring, telemetry collection
and backlog backfills are paused until the owner explicitly resumes them.

### Usage-conscious assignment

- Keep tiny extraction/finishing work local or use deterministic tools. Delegate
  a coherent independent outcome, not one agent per small question. Parallelism
  is useful when there is real work for the primary to do concurrently.
- Supply the smallest sufficient source context and a bounded answer format.
  Reuse an idle agent only when its context and route fit; do not copy the full
  conversation or repeatedly ask different agents to rediscover the same chain.
- For population/accounting, equality or identity work, name the actual consumer,
  included/excluded fields and relevant negative case. For helper writes, include
  failure-path output restrictions and platform cases. These were recurring
  misses even at xhigh/ultra; effort alone does not supply a missing premise.
- A cheap decisive probe or early vertical slice can expose a mistaken premise
  before a large helper or report is built. Use that when it reduces expected
  rework; do not add a universal extra approval gate or duplicate test matrix.
- Escalate for a concrete unresolved reasoning problem after fixing missing
  inputs/scope. Use the appropriate Astra route directly for tightly coupled
  authority/proof work rather than spending multiple cheap attempts first.
  Neither a model title nor a successful prior task proves this task is safe.

Keep model/effort and a brief task-fit reason in the normal task card, not a
separate performance record. No routine shadow reviewers, model comparisons or
score-maintenance agents. Required source-bound reviews remain required.

**Astra above high is exceptional.** Use xhigh/max/ultra only for a genuinely
exceptionally difficult assignment, recording the concrete reason: for example,
novel proof obligations spanning several authority boundaries or conflicting
semantic constraints that cannot be separated safely. A lead/reviewer title, long
input, previous use of ultra, or ordinary correctness risk is insufficient. This
applies to coordinator children too; there is no blanket team boost. Repair missing
inputs or scope first. A later explicit owner override can select another route.

A bounded coordinating lead normally uses Astra/medium or high when delegation is
useful; a leaf implementation lead can use Sol/xhigh or ultra. The existing rule
that only a direct Astra/medium-or-higher coordinator may delegate is unchanged.
Medium is an eligibility floor, not a mandate to delegate or escalate effort.

Cross-model effort comparisons such as "Astra/low beats Sol/high" or "Sol/xhigh
beats Astra/low" are task-dependent hypotheses, not a calibrated ordering. Official
[Astra](https://developers.openai.com/api/docs/models/gpt-6-astra) and
[Sol](https://developers.openai.com/api/docs/models/gpt-5.6-sol) documentation
describes capability and supported API effort levels, but does not establish that
exact interleaving. Use the active host's supported options (including ultra when
exposed); do not silently equate API max with host ultra. Learn from ordinary
source-verified deliveries and attributed escapes, not extra comparison trials,
automatic escalation ladders or pooled incomparable scores.

Reuse relevant context without assuming an existing agent changes model/effort
when these files change. If its route cannot be changed explicitly, use a new
bounded assignment with the selected route. Keep requested and confirmed settings
distinct. Do not request fast mode unless the owner explicitly authorizes it again.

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
