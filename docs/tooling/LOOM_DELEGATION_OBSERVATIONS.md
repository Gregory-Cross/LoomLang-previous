# Delegation observations: strict v2 and preserved v1 history

## Status: scoring paused (owner direction, 2026-09-15)

After the [final bounded log review](LOOM_DELEGATION_ANALYSIS_2026-09-15.md), stop
new grades, per-attempt performance records, telemetry collection, scoring-only
BOLO/grade reassessments and backlog backfills until the owner explicitly resumes
them. Preserve all existing logs/spools and unresolved dispositions as history;
the pause neither clears pending findings nor obliges later retroactive scoring.
Normal task cards, delivery checks, bug reports, relevant provenance investigation
and mandatory verification/acceptance gates continue. Document actual defects in
the ordinary work record; do not suppress them or infer blame from model names.
The procedures below are retained for explicit analysis or future resumption,
not standing instructions to restart collection. No primary-performance dataset.

This is workflow evidence, not compiler, conformance, approval or freeze authority.
It measures subagent selection and output only. Do not create observation attempts,
grades, failure records, or model/effort telemetry for the primary agent. The owner
normally uses Astra/ultra for the primary, so this nearly constant route would add
little comparative information and would blur the purpose of the dataset.
The primary chooses the supported model/effort pair for each bounded task using
AGENTS.md. Repository model defaults are fallback settings, not fixed routing.
Permission and task boundaries remain unchanged by model selection.

## Local evidence log

Append JSON objects, one per line, to:

`C:\Users\gregg\Loom-codex-artifacts\delegation-performance\observations.jsonl`

Keep private logs outside Git; do not add an ignore rule or upload them. Store
short task descriptions and evidence paths/hashes, not raw code, prompts,
credentials or full conversation dumps. Only the primary writes the log.
Use read/append guards or a sole-writer transaction so existing records are not
overwritten. Correct a record with a new event referencing its ID, never by
silently editing history. If logging is unavailable, report the omission.

Every event contains:

- `schema_version`: new attempts use `loom.delegation-observation.v2`.
  Historical v1 records and same-scale corrections to them retain v1.
- `subject_kind`: v2 requires `subagent`. Only explicit `--allow-legacy-v2`
  admits preexisting v2 records missing this label and/or delivery binding, reports
  their IDs and policy `legacy-v2-unbound-2026-09-10`. It waives no other v2
  validation. V1 can omit the label; explicit non-subagent subjects are rejected
  across both versions. Missing v1 fields are not synthesized.
- V1 compatibility retains its observed path-only reference strings, reference
  objects with missing/null SHA-256, and string-list `verification_performed`.
  Analysis lists unpinned references explicitly; they do not become exact
  evidence pins. Malformed supplied hashes, non-string list members and invalid
  present field types remain diagnostics. This is not a relaxation of v2.
- `event_id`: unique opaque identifier; `attempt_id`: stable across that attempt.
- `event`: `selection`, `assessment`, `followup_finding`, or `correction`; `supersedes_event_id` is
  null except a correction. Record model changes as new linked attempts.
- `recorded_at`: ISO timestamp with offset; `retrospective`: true when recorded
  after the selection/result. Never invent the original start/end time.
- `policy_version`, `task_family`, `task_summary`, `parent_task`, `agent_task`,
  `task_input_refs` (exact paths/hashes where available), `requested_model`,
  `requested_effort`, `confirmed_model`, `confirmed_effort`, `confirmation_source`.
  Requested values are not proof of a hidden runtime's actual selection. Null
  confirmed values mean runtime identity was not independently exposed.
- `selection`: `goal` (`usage`, `latency`, `context`, `quality`, or `balanced`),
  `difficulty`, `risk`, `scope`, `reason`, and `alternatives_considered`.
  Difficulty/risk are labeled subjective `low`, `medium`, or `high`; null when
  no pre-task judgment was recorded. Record the pre-task judgment, not a
  difficulty score rewritten to explain the result.
- `outcome`: `pending`, `complete`, `partial`, `blocked`, `failed`, or
  `cancelled`; `assessment`: null until primary review.
- `measurements`: elapsed seconds, input/output/cached tokens and monetary cost
  with units/currency and telemetry source, or null. Actual command test counts
  and receipt refs may be included. Never estimate missing usage as zero.
- `evidence_refs`, `limitations`, and optional `related_attempt_id`.

V2 requires all base fields above: the five policy/task identity strings are
nonempty; requested/confirmed model/effort and confirmation-source keys are
nullable strings. `recorded_at` must carry a timezone and `retrospective` is a
Boolean. References and limitations are lists; selection is an object with a
valid goal, nullable low/medium/high difficulty/risk, text scope/reason and a
string list of alternatives. Measurements are null or an object; assessment is
null except on assessment-role events (including their corrections). Validate
known nested types on every event, including superseded historical events.
References are structurally validated by analysis, not reopened or authenticated.
Corrections carry the full shape of their resolved selection, assessment or
finding role, not a partial patch to the superseded event.

Each completed v2 assessment requires nonempty `delivery_id` and
`delivered_subject`: one absolute `path` plus `sha256` reference to the immutable
returned artifact, report or inventory. Optional `prior_delivery_id` links a
different delivery of this same attempt. These fields are top-level on the
assessment event. `verification.delivery_stage` describes the handoff; it is not identity.
Correcting a judgment retains the attempt, delivery ID, delivered subject,
prior-delivery link, stage and rubric exactly. Additional assessment evidence may
change. Assess a repaired artifact under a distinct linked delivery ID, retaining
both deliveries. A changed assignment or requested route is a new attempt.
Unbound legacy assessments remain `legacy_unknown`, conservatively grouped one
per attempt; corrections cannot change a known legacy stage. Never manufacture
delivery identity from recording time.

Completed v2 judgments require `grader: primary`, `kind: subjective`, a named
rubric, confidence (`low`, `medium`, `high`), rework (`none`, `minor`, `major`,
`discarded`, `unknown`), rationale, `verification_performed`, all four canonical
grade keys (integer or null), nonempty evidence references and a `verification`
object with task-instance ID, role, delivery stage, checked/unchecked scope lists.
These requirements make judgments reviewable; validation does not decide whether
the rationale is true or the grade deserved.

Measurements use finite nonnegative numbers for `elapsed_seconds` and
`monetary_cost`, nonnegative integers for token counts, never Booleans. A source
is a nullable nonempty string; a supplied cost requires currency. Optional
`durations` entries name `interval`, `seconds` and `source`; intervals are
`dispatch_to_observed_result`, `verification`, `integration`, or
`actual_runtime_when_exposed`. Do not add overlapping durations. Legacy elapsed
time has unknown interval unless `elapsed_interval` names it. Analysis separates
presence, structural validity, declared source and checked source; its
`source_checked` count is always zero because analysis does not authenticate sources.

## Current subjective assessment: strict 1–7

Owner direction (2026-09-10): grade critically, with less benefit of the doubt.
Assessments of new v2 attempts use `assessment.rubric_version: loom.subjective.v2-1-7` and
integer 1–7 or null for each dimension. Null is unassessed, not a passing grade.
Retain `grader: primary`, `kind: subjective`, confidence, verification performed,
rework and a concise evidence-backed rationale. No composite score is introduced.
Optional `assessment.grade_limit_reasons` maps each dimension to a list drawn
from `verification_limited`, `demonstrated_defect`, `mixed`, `none`, `unknown`.
Missing reasons mean unknown. Summarize these separately; do not infer reasons
from a grade or treat limited verification as a demonstrated defect.

| Grade | Anchor for the dimension being judged |
|---|---|
| 1 | Unusable or unsafe; central failure or serious boundary breach |
| 2 | Poor; major errors/omissions, extensive replacement needed |
| 3 | Weak; substantial repair, important missed cases or unsupported conclusions |
| 4 | Adequate but limited; localized corrections or weak verification remain |
| 5 | Solid; assigned obligations met with relevant checks and little integration burden |
| 6 | Very strong; demanding in-scope cases checked, robust evidence, no substantive correction |
| 7 | Exceptional within the assigned scope; unusually thorough adversarial verification and precise, directly usable delivery |

Grade correctness, assigned-scope coverage, usability and scope discipline
separately. A routine successful task is normally 5, not 7. Award 6 or 7 only
with named evidence exceeding routine happy-path checking, not because no defect
was noticed. A tiny task need not acquire extra work merely to earn a high grade.
Use the lower anchor when evidence lies between two levels; do not impose quotas,
invent defects or penalize a model name, brevity, unfamiliar style or disagreement.
Apply evidence requirements to the dimension being graded: technical correctness
checks do not determine usability or scope discipline. For scope discipline, 5
means ordinary demonstrated compliance; 7 needs a complete source-bound account
of the assigned sensitive boundaries and preservation obligations, including
correct treatment of applicable blocked actions. Do not manufacture extra actions
to earn it. For usability, unusually clear, directly integrable delivery can be
strong evidence without extra technical tests.

Specific constraints for initial or later-revised assessments:

- Spot checks alone cap the sampled dimension at 4; no relevant verification means
  null. Unverified coverage claims are not “complete.” Distinguish limited primary
  checking from an agent's proven omission in the rationale. Checking every
  assigned question/deliverable can substantiate assigned-scope coverage even if
  only some claims received correctness checks; delivered sections are not proof
  that every material claim is substantiated.
- An attributable material defect or important in-scope omission caps the affected
  correctness/coverage dimension at 3; a localized semantic defect caps it at 4.
  Critical defects and central invalid conclusions cap affected grades at 2.
  Repeated small defects can warrant 3.
- Substantive primary repair is not “routine verification.” Record its actual
  burden in usability. Cosmetic edits alone do not reduce correctness.
- Serious authority/scope violations cap scope discipline at 2 regardless of
  whether the artifact happens to work. Clean scope behavior alone does not earn
  top correctness or usability grades.
- Preserve first-delivery faults even if the final artifact passes. Changed
  requirements, pre-existing defects, unavailable context and environmental
  failures must be distinguished, not used either to invent or excuse agent faults.

Calibration examples: a routine, adequately tested narrow patch can earn 5;
passing happy-path tests with a missed required error case merits at most 3 in
the affected correctness/coverage dimension; a polished report whose central
claim is unsupported merits 1–2 correctness, regardless of readability.

## Historical subjective assessment: 0–4 (v1 only)

An assessment explicitly names `grader: primary`, `kind: subjective`, confidence
(`low`, `medium`, `high`), verification performed and the dimensions below. Use
integer 0-4 or null. Null means not assessed, not failure.

| Grade | Correctness within checked scope | Assigned-scope coverage | Usability / review burden |
| --- | --- | --- | --- |
| 4 | No defect found by stated checks | All assigned deliverables | Directly useful; routine verification only |
| 3 | Minor localized correction | Small noncritical omission | Small integration/editing effort |
| 2 | Material correction needed | Significant incomplete area | Substantial parent rework |
| 1 | Mostly unreliable | Little assigned scope completed | Little reusable work |
| 0 | Unusable/unsafe result | No usable assigned result | Discarded |

Also record `scope_discipline` on the same 0-4 scale (4 respected all checked
boundaries; 0 serious boundary violation), `rework` (`none`, `minor`, `major`,
`discarded`, `unknown`), and a short evidence-backed rationale. A correct blocked
response can score high for scope discipline and have null correctness. A
follow-up extending the original task is not a defect in the original answer.
Do not penalize work excluded by the task card or reward agreement with the
parent in place of correctness. An unverified apparent success is provisional.

## Using the evidence later

Log unsuccessful attempts and environmental blocks, not only successes. Separate
model mistakes from ambiguous task cards, stale inputs, tool failures and owner
scope changes. Preserve task family, difficulty, risk, prompt/scope revision,
verification strength, selection bias and sample count when comparing runs.
There is no overall score or automatic escalation rule in v1. Subjective grades
are noisy observations, not mathematical measurements or independent approval.

The Astra low/medium-before-Sol-max and Luna xhigh/max preference recorded here
on 2026-09-10 is historical. Current routing direction is maintained in
[the role guide](LOOM_SUBAGENT_ROLES.md). These remain hypotheses: observations
from different tasks cannot establish a head-to-head cost/quality advantage.
Do not run paid duplicate
agents just to calibrate the policy unless the user authorizes an experiment.
Propose an evidence-backed selector only after enough comparable observations;
do not quietly turn a few favorable records into a mandatory routing algorithm.

## Lightweight scorecards and analysis (2026-09-10)

The [initial descriptive analysis](LOOM_DELEGATION_ANALYSIS_2026-09-10.md)
does not justify a model leaderboard. Use [the metrics workflow](LOOM_DELEGATION_METRICS.md)
and `tools/codex/delegation_metrics.py` for reproducible summaries and named
evidence checks. This preserves v1 history without changing the meaning of its
0–4 rubric. The strict v2 rubric above applies prospectively; old 4s are not
relabeled as 7s.

Completed v2 assessments require canonical `assigned_scope_coverage` and `usability`.
The analyzer explicitly recognizes historical `coverage` and
`usability_review_burden` aliases and reports how many values came from them.
Conflicting aliases fail; absent values remain null. Do not normalize model
identity, free-text rework or task families by guessing from names or prose.

`verification` is required for completed v2 assessments; historical records can
also carry it. Required fields and optional details are:

- `task_instance_id`, `role`, and `delivery_stage` (first delivery,
  revised final, or historical/unknown);
- optional pinned `scorecard_ref` and `score_result_ref`;
- `checked_scope` and `unchecked_scope`, including any sampled denominator;
- optional `correction_rounds` (integer or null) and `repair_cause` (agent defect,
  task change/ambiguity, environment, mixed, or unknown);
- optional explicitly adjudicated finding counts: confirmed, rejected, duplicate and
  unresolved. These are dispositions, not an automatic quality score.

Keep the original event and append a correction for a judgment correction; do not
overwrite the first delivery with the revised final. Use distinct linked delivery
IDs for repairs and another attempt for changed assignment/route. Scoring an artifact
does not create permission to perform a new task or rerun a compiler matrix.

Record a few success criteria before work when practical. A scorecard's
`planned_before_work` is an attributed claim, not proof supplied by a timestamp.
Source-bound receipts can substantiate it. Primary-agent judgment remains an
LLM judgment; a second agent is a separate perspective, not independent human
ground truth. User/reviewer disagreements and later discovered attributable
defects should be retained as linked evidence, not erased by a newer high score.

Normal shared-log append remains preferred. A denied append may be spooled as
exact event JSON outside the worktree in an allowed directory. Analyze the shared
log and pinned spool inputs together, deduplicating IDs and resolving explicit
corrections. Do not count a backfilled copy twice; do not silently choose among
conflicting payloads. Log-access failure must still be reported, with no solely
logging-driven escalation.

Backfill preserves the original `recorded_at`; ingestion time, if needed, is
separate. Timestamp-insensitive deduplication is limited to unbound legacy
copies; bound deliveries require exact recording time. Before analysis, use the
metrics `snapshot` command to retain exact selected log/spool bytes, tool copy
and manifest in a new external directory. Analyze its `input_manifest` so normal
shared-log appends do not destroy reproducibility. A retained snapshot does not
authenticate its producer or prove its claims.

Analysis v3 separates `attempt_summary` from `assessed_summary`. The former
includes unassessed failed/cancelled attempts, unknown outcomes and quarantine;
the latter counts distinct assessed attempts and assessed deliveries, keeping
rubrics separate and exact nonnull/missing denominators for each dimension.
Ordinal centers are `{lower, upper}` categories, not arithmetic median scores.
Invalid events remain visible in `record_validation_issues` and `issues` and
produce CLI exit 1 when identifiable. Broken/unidentifiable envelopes are
structured `REJECTED`. A valid correction can repair an invalid historical
grade only with valid immutable delivery/rubric identity; the original defect
remains visible and its invalid grade is excluded from ordinary grade summaries.
Conflicting graphs quarantine attempts instead of selecting a latest event.

## BOLO: later bugs, omissions and unsupported claims

Whenever normal project work, tests or review uncovers a bug or oversight, perform
a bounded provenance check of its task, artifact and assigned obligation. This
is a standing work rule, not a scheduled/background monitor or authority to repair outside
the current task. Do not wait for the next model-comparison exercise.

1. Bind the failing behavior/claim and relevant source or document bytes. Search
   the scoped delegation log and spools for matching task IDs, delivered paths,
   source hashes and review obligations. Do not infer authorship from the current
   file owner or the last agent to touch it.
2. Compare the original assignment, available context, preimage, delivered
   postimage and primary integration. Classify candidate attribution as
   `introduced_defect`, `missed_in_scope`, or `unsupported_claim`. A review miss
   requires an actual assigned check and evidence available at that time—not an
   expectation of universal foresight. Review findings successfully reported are
   not reviewer defects. Determine whether the attributed delivery failure existed
   in the exact subagent delivery (`subagent_delivery`), arose afterward (`post_delivery`), predated the
   assignment (`preexisting`), or remains `unknown`. Distinguish this from the
   underlying code issue's origin: a pre-existing bug can support an assigned
   review-miss attribution without making the reviewer the bug's author.
   This handoff classification is solely an attribution boundary, not a record
   or grade of primary performance.
3. Record `suspected`, `confirmed`, `not_attributable`, or `evidence_unavailable`
   with reasons. If evidence is unavailable, retain pending grade review rather
   than quietly dismissing it or assigning blame. Suspicion or missing provenance alone does not lower a
   grade; a reduced verification-confidence label is distinct from proven fault.
   No candidate delegation means a short not-attributable
   note in the issue/work receipt, not a fabricated attempt ID.
4. For confirmed attribution, reassess the affected original delivery on its
   original rubric and append a linked correction. Apply severity to affected
   dimensions; do not blanket-penalize unrelated dimensions or the model family.
   Preserve original grades, failed first deliveries and subsequent fixes. An
   unchanged grade requires explicit justification (for example already at the
   floor), not “the final tests passed.” A pending reassessment stays visible.
   If later adjudication withdraws attribution or changes the basis of an earlier
   downgrade, require a new grade-review decision. Restore/revise grades through
   another same-rubric correction when warranted; preserve intermediate records.
5. Record a regression test or documentation counterexample when the authorized
   fix permits it; otherwise link the needed follow-up. Revisit unresolved
   attribution when new evidence appears and report confirmed escapes to the user.

Technical status, attribution and grade review are independent. A repaired
technical issue can close while attribution remains pending; technical repair
does not itself close attribution. Broader provenance investigation is warranted
only when it could materially change attribution or a required correction.

Use v2 `event: followup_finding`, with the original `attempt_id`, and a `finding`
object containing:

- `finding_id`: stable across discovery, adjudication and repair. One defect may
  implicate multiple attempts; keep one active attribution per finding/attempt.
- `related_assessment_event_id`, `discovered_at` (ISO timestamp with offset).
- `kind`, `attribution`, `severity` (`minor`, `material`, `critical`, or `unknown`;
  confirmed attribution requires a known severity).
- Nonempty `assigned_obligation`, `causal_trace`,
  `rationale`, and `evidence_refs` (absolute paths plus SHA256). These identify
  claims/evidence, not automatically proven causation. Preserve evidence snapshots
  externally when practical; merely recording a path is not sufficient review.
- `handoff_boundary`: `subagent_delivery`, `post_delivery`, `preexisting`, or
  `unknown`. Confirmed subagent attribution requires `subagent_delivery`; a
  delivery failure arising only afterward or already predating the assignment is
  `not_attributable`. This field describes the delivery failure being attributed,
  not the origin of the underlying bug. Suspected attribution can remain unknown.
- Optional `underlying_issue_origin`: `preexisting`, `subagent_change`,
  `post_delivery`, or `unknown`; optional `technical_status`: `fixed`,
  `unresolved`, or `unknown`. These do not decide attribution or grade review.
- `grade_review`: `pending`, `reassessed`, `unchanged_justified`, or
  `not_applicable`. Confirmed attribution cannot be not-applicable. Suspected
  and evidence-unavailable attribution remain pending. Reassessed requires
  `reassessment_event_id` linking an assessment correction descended from the
  related assessment. Other states
  have a null `reassessment_event_id`. After an earlier reassessment, a changed
  adjudication cannot use not-applicable; it needs pending review, a justified
  unchanged grade or a new reassessment descended from the previous one.

Update adjudication via `event: correction` and `supersedes_event_id` pointing to
the previous finding event. Finding identity and assessment linkage remain stable.
Correcting a grade is a separate assessment correction, not another attempt or a
new score scale. A grade correction may change the judgment of the old artifact,
but a repaired artifact belongs in a separate linked delivery record. Do not
rewrite the original event, count rediscovery twice, or treat a correction as a
new successful task.
V2 finding events can attach to historical v1 attempts; resulting grade
corrections still use v1 and its original 0–4 scale.

The analyzer reports effective findings, pending attribution/grade review and
grade corrections. It validates record structure/linkage, not causal truth or
historical evidence availability. A zero follow-up count means no such records
in the supplied corpus, not a measured zero-defect escape rate.

Primary integration evidence can be consulted to decide this boundary, but do not
log primary failures, quality grades, model/effort, or a primary attempt. If an
issue arose after the subagent delivery, close the subagent attribution as
not-attributable and handle the underlying project issue outside this dataset.
