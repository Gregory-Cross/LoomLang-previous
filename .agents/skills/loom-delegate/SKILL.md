---
name: loom-delegate
description: Plan, dispatch and integrate bounded Loom subagent work as the primary or an explicitly authorized direct Astra coordinator.
---

# Compose and delegate

Use this workflow when useful independent work can run while the primary works.
Do not manufacture a split for a trivial tool operation or force every task
through every role. Keep tiny tasks local and batch related questions when that
saves context and integration work. The primary owns the team plan and may grant a direct Astra
coordinator the bounded delegation envelope in the role guide. Other workers
return scheduling needs; loading this skill does not grant delegation authority.

## Choose the entry point

- **Skill-first:** start from the requested workflow and its required outputs.
  Assign useful independent steps to suitable roles, and keep dependent steps
  ordered. For example, a documentation handoff may need an investigator's
  evidence before a finisher edits, followed by a reviewer checking that postimage.
- **Role-first:** start from one responsibility, such as reviewing a source-bound
  report. Load that role and only the procedures needed for its specific question.

Select from the [role guide](../../../docs/tooling/LOOM_SUBAGENT_ROLES.md).
Roles define responsibilities and boundaries; skills define methods. Choose a
supported model/effort pair separately using AGENTS and the guide. Named-role
pins can defeat explicit model selection, so the project roles are unpinned.
If the host lacks a named-role selector, read and pass the role instructions
explicitly, with selected skills and task card; do not claim native TOML loading
or sandbox application. Never invent spawn parameters or alter host permissions.

## Bind and dispatch

Give each assignment a unique task-instance ID and a compact task card:

- one concrete outcome and a few proportionate success criteria;
- exact worktree and scoped input hashes or a source-bound inventory;
- role, selected skill paths and the needed instruction/reference dependencies;
- allowed reads, exclusive writes or scratch outputs, and exact permitted commands;
- output/size limit, verification owner/scope, stop condition and material exclusions;
- requested model/effort and a short task-fit reason.

For a coordinator also bind its direct-parent identity, authorized child roles,
reserved team slots, writer-slot owner and transfer protocol, exact child command
allowlist, and the root-owned verification/acceptance boundary. Children receive
their parent task-instance ID and an explicit leaf/no-delegation restriction.

Include selected skill bodies or exact accessible paths; minimal context still
needs all applicable instructions. Do not include the whole conversation or
review archive. Use `fork_turns="none"` or verified minimal history. Reuse an
idle agent only when its existing context is relevant. Choose team size from
useful independent work, coordination cost and available host capacity; there is
no repository count cap. The one active repository writer may be the primary, coordinator or a
leaf, never two at once. Transfer the slot explicitly after the prior owner stops.
Keep heavy compiler matrices singular. Check open retained sessions as well as
active work; a host refusal is not permission to spawn around its cap. For a
transient model-capacity failure, the owner authorizes retrying the same still-useful
assignment with backoff while other work continues. Report material dispatch blockers;
check status before retrying and do not duplicate an active task or switch models
without a fresh selection decision.

Performance scoring/logging is paused by owner direction (2026-09-15). Do not
load the records workflow or create grading/telemetry events for ordinary tasks.
Keep route reasons in the normal task card. A coordinator supplies child cards
and exact results for integration, not grading. Historical analysis or explicit
resumption uses [loom-delegation-records](../loom-delegation-records/SKILL.md).
A source
mismatch stops the assignment; refresh its input authority before resuming.

## Integrate and verify

Read every changed path and decisive evidence. Check required answers, qualifiers,
preserved bytes and the assigned verification; passing tests alone do not establish
quality. Use [loom-source-evidence](../loom-source-evidence/SKILL.md) for material
claim checks and [rust-change-gates](../rust-change-gates/SKILL.md) for an applicable
verification plan. Required operations outside worker permissions stay with the
primary; a delegated report does not replace a mandatory gate.

Bind downstream tasks to the actual returned or integrated bytes. If the primary
changes a reviewed artifact, prior review covers only its earlier subject.
Retain the delivered artifact and relevant defects when repairing it; this is
ordinary engineering evidence, not a requirement for performance records.
Check applicable owner decisions and independent acceptance separately.
Only when a review package is requested or required, explicitly invoke
[loom-review-package](../loom-review-package/SKILL.md); do not package every task.
Finish with the result, checks/omissions and any actual blocker, not an invented
adoption, freeze, production or publication claim.
