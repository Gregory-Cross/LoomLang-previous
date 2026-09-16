# Lightweight delegation metrics

**Collection paused by owner direction (2026-09-15).** Do not create scores,
attempt/telemetry records, automatic analyses or backlog backfills until explicitly
resumed. Keep the existing tools and evidence for requested historical analysis.
The [observations guide](LOOM_DELEGATION_OBSERVATIONS.md#status-scoring-paused-owner-direction-2026-09-15)
defines the pause; ordinary artifact checks and compiler gates are unaffected.
The collection workflow below is dormant, not an instruction to resume it.

Use a small local evidence system, not a single “agent quality” number. Keep the
subagent-only append-only event log and explicit rubric versions. Primary-agent
failures, grades, model/effort and attempts are outside this metrics dataset.
New subjective grades use
the stricter 1–7 rubric in [the observations guide](LOOM_DELEGATION_OBSERVATIONS.md);
historical 0–4 grades retain their original meaning. The
`tools/codex/delegation_metrics.py` performs deterministic analysis and scorecard
checks without model/API calls, command execution, background monitoring or
shared-log writes. No installation beyond Python's standard library is needed.

## Three separate channels

| Channel | Record | Do not infer |
|---|---|---|
| Automatic evidence | Exact artifact hashes, required receipt fields, allowed-path changes within declared snapshots | Semantic correctness or completeness from structural success |
| Attributed judgment | Material claim support, qualifiers, omissions, readability, finding disposition | Human ground truth from an agent's judgment |
| Operational measurement | Named elapsed interval, available tokens/cost, verification time, primary repair effort | Latency from retrospective logging times; savings from model names |

Task-specific criteria and calibrated judgments are preferable to one generic
score. Model judges can assist with explicit criteria, but their bias and
agreement need checking; they do not replace source evidence. This is consistent
with [OpenAI's evaluation guidance](https://developers.openai.com/api/docs/guides/evaluation-best-practices).
This implementation uses no hosted evaluation platform.

## A normal task, not a second project

Before delegation, name roughly three to five meaningful checks, the exact
input/output scope, role, delivery stage and who verifies them. A tiny task need
not acquire a large scorecard. Preserve all mandatory repository gates regardless
of this convenience guidance.

On first delivery, bind the returned artifact, note completed/failed/blocked
checks and the unchecked scope, then record the primary's attributed judgment.
Use a distinct `delivery_id` and exact `delivered_subject` path/SHA256 for each
handoff. A judgment correction retains that subject, delivery ID, prior-delivery
link, stage and rubric. A repaired artifact is another delivery linked with
`prior_delivery_id`; a changed assignment/route is another attempt. Stage labels
alone cannot distinguish repeated repairs. Record revised-final evidence separately.
Distinguish agent defects, changing requirements, environmental interruption and
unknown causes. Do not count incorporation of a good review finding as a defect
in the reviewer. A later linked correction can record an attributable escaped
defect without rewriting the original record.

Use actual runtime telemetry when exposed. Otherwise a parent may measure a
clearly named dispatch-to-observed-result interval, including scheduling/polling
delay; label it as that proxy rather than active model time. Measure checking time
separately. Token/cost fields stay null unless a reliable source exposes them.
No automatic instrumentation hook or access to hidden model telemetry is claimed.
Optional `durations` entries name their interval, seconds and source. Supported
intervals are `dispatch_to_observed_result`, `verification`, `integration` and
`actual_runtime_when_exposed`. Never add overlapping durations. Legacy
`elapsed_seconds` has unknown interval unless `elapsed_interval` specifies it.
Elapsed/cost values must be finite nonnegative numbers, tokens nonnegative
integers; Booleans are invalid. Cost requires currency; source is a nullable
nonempty string. Reporting distinguishes `present`, `structurally_valid`,
`source_declared` and `source_checked`; analysis always reports zero checked
sources because it performs no source authentication.

## What is practical to automate?

**Code and other writes.** Compare declared before/after inventories with the
exact allowed paths, verify preserved inputs, and inspect required test/validator
receipts bound to the delivered artifact. Test selection, baseline failures,
first-pass versus final-pass and regressions matter more than raw test counts.
Agent-authored tests alone cannot certify the agent's change. Actual gate
execution remains in the existing build/test tooling.

**Reading and reporting.** Define the questions to answer and material claims to
verify. Check source identities, resolvable locators and expected structured
answers when a curated reference exists. Then assess whether each claim follows
from its cited source, preserves conditions, handles counterexamples and admits
uncertainty. A reference being present is only a bookkeeping fact. Sampled claim
support must report the sample and unchecked scope; it is not whole-report recall.

**Documentation.** Automate links, schemas, examples, rule-owner uniqueness,
unchanged protected clauses and package/source correspondence. Separately judge
semantic fidelity and whether a reader can follow the explanation. Existing
document renderers/checkers may supply receipts; this tool invents neither a
rendering pass nor a universal readability score.

**Reviews.** Count confirmed/rejected/unresolved/duplicate findings only after
explicit adjudication. More findings are not automatically better. Recall needs
a known reference set (for example curated or seeded defects); without one,
missed-defect recall is unknown. A “no findings” result can be correct.

For occasional model-assisted comparison, use a fixed criterion and source
packet, hide model labels where practical and swap candidate order to check
position bias. It remains an attributed model judgment, calibrated against
actual accepted/rejected examples. Do not launch extra agents solely to create
comparison data or adopt autonomous judging by default.

## Commands

```text
python -B tools/codex/delegation_metrics.py snapshot ABSOLUTE_INPUT_LIST.json --out-dir NEW_EXTERNAL_DIRECTORY
python -B tools/codex/delegation_metrics.py analyze ABSOLUTE_INPUT_LIST.json --out NEW_REPORT.json
python -B tools/codex/delegation_metrics.py analyze ABSOLUTE_INPUT_LIST.json --allow-legacy-v2 --out NEW_LEGACY_REPORT.json
python -B tools/codex/delegation_metrics.py score ABSOLUTE_SCORECARD.json --out NEW_SCORE.json
python -B -m unittest discover -s tools/codex/tests -p "test_delegation*.py" -v
```

Inputs to `analyze` are a JSON array of `{path, sha256, origin}` records. Paths
are absolute. Use origin `shared-log` or `local-spool` where applicable. Event
files can be JSON arrays or JSONL. `snapshot` captures their exact pinned bytes,
manifest and tool copy in an exclusively created new external directory. Its
`SNAPSHOT_CREATED` report returns `input_manifest: {path, sha256}`; pass that
path to `analyze`. The directory retains `snapshot-report.json`, `inputs.json`,
`snapshots/` and the exact `delegation_metrics.py` copy. A hash of the live
append-only path alone cannot recover yesterday's bytes after an append.
Snapshot never writes original logs or overwrites a destination; retained bytes
do not authenticate origin or prove outcomes.

The analyzer pins bytes, deduplicates repeated event IDs (ignoring recording time
only for unbound legacy records), resolves explicit corrections and
reports disagreements. Ambiguous attempts are excluded with diagnostics, not
silently selected by timestamp. It retains requested versus confirmed models,
unknown scores, noncomplete outcomes and exact historical task-family labels.
It cannot detect missing tasks never logged.

Analysis output uses `loom.delegation-analysis.v3`. It replaces ambiguous
`overall` with two explicit summaries, also present under each requested route:

- `attempt_summary`: `recorded_attempts`, `assessed_attempts`,
  `unassessed_attempts`, `quarantined_attempts`, `outcome_unknown_attempts` and
  `outcomes`. Known assignments include unassessed failures and cancellations;
  missing outcomes are `UNKNOWN`, quarantined attempts `QUARANTINED`. A pending
  selection does not override a known completed assessment. Differing nonpending
  delivery outcomes are `MULTIPLE_DELIVERY_OUTCOMES`, not an inferred current state.
- `assessed_summary`: `attempts` counts distinct assessed attempts;
  `assessed_deliveries` counts usable delivery assessments. Grades, rework and
  known/null telemetry use this assessed population, not all recorded attempts.

Grade summaries have separate
`grade_cohorts` for `loom.subjective.v1-0-4` and/or `loom.subjective.v2-1-7`.
The convenience `grades` field is present as a distribution only for a single
cohort; it is null for mixed scales. No pooling, linear conversion or percentile
comparison across rubric versions is performed. V2 assessments must name their
rubric explicitly; absent v1 rubric means the preserved historical 0–4 rubric.
Assessment corrections cannot switch rubric versions. Original reports remain
historical artifacts; corrected effective grades do not erase original events.
Each grade dimension reports its exact nonnull `n` and missing count. Ordinal
centers are `central_grades: {lower, upper}` (null if empty), not an arithmetic
median inventing half-grades. Optional `assessment.grade_limit_reasons` lists
`verification_limited`, `demonstrated_defect`, `mixed`, `none` or `unknown` per
dimension, summarized separately; missing means unknown. Reasons are never
inferred from numeric grades or asserted as true by analysis.

`effective_assessments` exposes attempt, delivery, subject, stage, event identity
and binding status. Reassessment history retains delivery identity and historical
validation status. A repaired delivery and corrected judgment of the original
delivery can coexist; neither erases the first handoff.

Follow-up findings implement the standing BOLO workflow described in the
observations guide. Analysis exposes effective findings, unique finding counts,
attribution-record counts, unresolved suspicions, pending grade reassessments and
original/current assessment corrections. It does not automatically infer blame,
lower grades, poll for bugs or authenticate historical causal evidence. Confirmed
findings and pending follow-ups are visible even if ordinary test receipts pass.
The `handoff_boundary` describes the attributed delivery failure. Optional
`underlying_issue_origin` separately describes the code issue's origin: a
pre-existing bug may still be a missed assigned review obligation when available
evidence supports that claim. Optional `technical_status` is fixed/unresolved/unknown.
Technical closure, attribution and grade review are independent: a repair may
close while attribution is `evidence_unavailable` and grade review pending.
Provenance lookup stays bounded; it does not score or log primary performance.

The analyzer labels its subject scope `SUBAGENT_ONLY`. V2 requires
`subject_kind: subagent` and completed assessments require delivery binding.
`analyze(inputs, *, allow_legacy_v2=False)` is strict by default; CLI
`--allow-legacy-v2` explicitly admits preexisting v2 records missing only subject
labels and/or delivery binding. It reports IDs and policy
`legacy-v2-unbound-2026-09-10`; other metadata/grade rules still apply. Unbound
assessments stay `legacy_unknown`, grouped one per attempt, with no timestamp
identity inference or correction of a known stage. Missing v1 labels and fields
retain their limited historical interpretation without synthesis; explicit
non-subagent subjects are rejected in both schemas. This tool does not build a primary-agent model
comparison—the owner's nearly constant Astra/ultra primary route would not support
a useful comparison anyway.

V1's observed path-only reference strings and missing/null reference hashes are
reported as unpinned under `compatibility.legacy_v1_unpinned_references`, never
upgraded to exact evidence. Its verification description may be a string or
string list. Invalid present hashes/types remain diagnostics; v2 still requires
the stricter documented shape. Old report bytes and grades are not rewritten.

Effective selection and assessment records must agree on nonnull requested model,
effort, family, difficulty and risk. A missing assessment copy inherits the
explicit effective selection value; conflicts quarantine the attempt. Corrections
do not silently override a contradictory copy. Confirmed runtime identity and
result measurements come from the assessment, not the requested selection.

Every event, including superseded originals, receives nested type, enum,
timestamp, attribution, grade and measurement validation before aggregation.
Completed v2 judgments require the documented evidence and verification fields
in the observations guide. Analysis checks reference structure without reopening
the referenced evidence. Malformed metadata with usable event/attempt identity
is quarantined with precise `record_validation_issues` and `issues`; broken or
unidentifiable envelopes produce structured `REJECTED`. Invalid records provide
no grades or telemetry. A valid correction can become effective after an invalid
historical grade only if immutable delivery/rubric identity was valid. Its
original validation defect remains visible, still causes CLI exit 1, and the
invalid original grade is excluded from ordinary same-rubric summaries.
Iterative ancestry resolution handles long histories; cycles, missing targets,
cross-attempt corrections, conflicting event IDs and branches quarantine instead
of silently choosing the latest event.

A scorecard has this shape (placeholder paths/hashes below are not runnable):

```json
{
  "schema": "loom.delegation-scorecard.v1",
  "attempt_id": "unique-attempt-id",
  "role": "documentation",
  "delivery_stage": "first_delivery",
  "scope": "Three named clauses and their example metadata",
  "planned_before_work": true,
  "checks": [
    {
      "id": "delivered-bytes",
      "method": "file_sha256",
      "required": true,
      "artifact": {"path": "ABSOLUTE_OUTPUT_PATH", "sha256": "EXACT_SHA256"}
    },
    {
      "id": "documentary-validator",
      "method": "json_equal",
      "required": true,
      "artifact": {"path": "ABSOLUTE_RECEIPT_PATH", "sha256": "EXACT_SHA256"},
      "query": ["status"],
      "equals": "DOCUMENTARY_CHECK_PASSED"
    }
  ],
  "judgments": [
    {
      "id": "material-claims",
      "criterion": "Each of the three claims follows from its named source, including qualifiers",
      "status": "UNASSESSED",
      "grader_kind": "not_assigned",
      "rationale": null,
      "evidence_refs": []
    }
  ]
}
```

Supported automatic methods:

- `file_sha256`: checks the exact referenced bytes.
- `json_equal`: checks a key/index query in pinned strict JSON against an exact
  expected JSON value. String keys require objects; nonnegative integer indices
  require arrays. Scalars and negative indices are not traversable. This consumes
  a receipt; it does not run its command or
  authenticate who produced it. Bind the receipt's subject/input/output identity
  as well as status when relying on it.
- `snapshot_scope`: takes pinned `before` and `after` references and an exact
  `allowed_paths` list. Each snapshot has matching nonempty `root` and `scope`
  labels plus `files: {relative/path: sha256-or-null}`. Null means absent.
  Added/deleted/changed paths outside the list fail. Capture a complete relevant
  universe with trusted existing tooling; matching labels alone do not prove
  snapshot completeness. No glob expansion or live file mutation occurs.

Checks produce PASS, FAIL or BLOCKED. A missing/stale artifact or unsupported
method is blocked, never a pass. An empty check list is rejected; optional-only
checks produce NOT_ASSESSED for the required-check gate. The gate uses required
automatic checks only. All optional results remain visible.

Judgments have PASS, FAIL or UNASSESSED and explicit grader kind:
`primary_agent`, `other_agent`, `human`, or `not_assigned`. A completed judgment
needs a rationale and pinned evidence references. The tool validates those pins,
not the truth of the judgment. Human attribution must correspond to a real human
review; it is never inferred from a task name. The scorecard's planning-time claim
is likewise not independently authenticated.

The result deliberately has `overall_quality_score: null`. CLI exit 0 means
required automatic checks pass, **not** that all judgments pass or the task is
accepted. Exit 1 denotes an automatic failure/block/not-assessed gate or analysis
diagnostics; exit 2 denotes invalid input or an I/O error. Source and output
hashes bind the result, but it grants no semantic, production or publication
authority. Results identify the input and tool bytes with SHA256. New output
paths use exclusive creation and do not overwrite evidence.

## Logging and policy use

Reference the scorecard/result from the `verification` field described
in [the observations guide](LOOM_DELEGATION_OBSERVATIONS.md). Keep logs and receipts
outside the repo. If shared append fails, use an allowed external spool, preserve
event IDs, report it and include that spool in analysis. Reconcile by ID before
backfill and preserve original `recorded_at` exactly; record ingestion time
separately if needed. Bound delivery copies require exact recording time for
deduplication. No logging-only permission escalation is authorized.

Do not collapse these records into a league table. Show distributions,
denominators, missing fields, role, task scope, stage, verification strength and
environmental failures. A route preference can change only on a defensible
comparison or an explicit user preference—not on a handful of inflated scores.
