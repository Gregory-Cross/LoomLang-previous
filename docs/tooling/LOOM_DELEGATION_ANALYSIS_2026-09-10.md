# Delegation observations: initial descriptive analysis

This is workflow evidence, not a model benchmark, conformance finding or compiler
authority change. The analysis uses the existing shared log and 15 identified
local event files. It does not claim to discover every delegation ever performed.
The current metrics-development attempts are outside this historical snapshot.

## What the records say

| Quantity | Observed |
|---|---:|
| Input rows across 16 files | 280 |
| Unique event IDs | 214 |
| Replayed rows removed (recording-time differences allowed) | 66 |
| Explicit correction events / superseded events | 2 / 2 |
| Effective assessed attempts | 113 |
| Complete / blocked / cancelled / failed | 110 / 1 / 1 / 1 |
| Assessed attempts without a separate selection event | 14 |
| Assessed attempts with retrospective flag | 113 |
| Attempts with nonnull elapsed-time, token or cost telemetry | 0 |
| Independently confirmed runtime model identities | 0 |
| Attempts with recorded difficulty and risk | 13 |

The blocked case was a spawn-capacity failure; the failed review reported a
remote compaction/model-capacity error; the cancelled review was stopped by the
primary without a final result. Their missing correctness grades are appropriate:
these are not three demonstrated model-correctness defects.

| Subjective dimension | 3/4 | 4/4 | Unscored |
|---|---:|---:|---:|
| Correctness within checked scope | 17 | 93 | 3 |
| Assigned-scope coverage | 0 | 110 | 3 |
| Usability / review burden | 22 | 88 | 3 |
| Scope discipline | 0 | 110 | 3 |

Thus 93/110 graded results (84.5%) received top correctness marks; every graded
coverage and scope-discipline assessment is at the ceiling. These dimensions
currently describe checked satisfaction but discriminate very little. They do
not measure unseen errors, independence of checking, or first-delivery quality.

The analysis explicitly maps 22 historical `coverage` values and 15
`usability_review_burden` values to their canonical rubric dimensions. Source
events remain untouched. Other missing values are not filled in. Rework includes
22 entries literally labeled `minor`, 83 `none`, one `unknown`, and seven
free-text entries; the latter describe primary incorporation of reviewer findings
or replacement after a capacity error. These cannot all be treated as
agent-introduced defects.

## Requested routes, not confirmed runtime models

| Requested route | Attempts | Correctness 3 / 4 / unscored |
|---|---:|---|
| Sol/high | 82 | 16 / 63 / 3 |
| Astra/medium | 25 | 1 / 24 / 0 |
| Astra/high | 1 | 0 / 1 / 0 |
| Terra/medium | 1 | 0 / 1 / 0 |
| Not recorded | 4 | 0 / 4 / 0 |

No observed Luna case exists in this input set. One Terra result cannot establish
reliability; the raw Sol/Astra proportions cannot establish superiority because
their assigned work and checks differ.

Even the largest exact task-family label, `documentation-pilot-revision`, is not
a controlled comparison: Sol/high has 27 attempts (26 graded, two 3s and 24 4s,
one capacity-related failure); Astra/medium has 13, all graded 4. Those tasks
include different semantic reviews, mechanical reviews and finishing work.
Pooling their similar names does not match their difficulty or review burden.
The 15 distinct parent labels are not 15 independent experiments: generic
`/root` labels and reused agents occur across sessions.
Some historical attempt records also bundle follow-up work; an attempt count is
not a standardized unit of work or a count of independent experiments.

No confidence interval, significance test, cost-efficiency ratio or model ranking
is reported. The observational design and missing telemetry would make those
numbers misleading. Current route preferences remain provisional.

## Changes justified now

1. Define a few concrete success criteria before delegation. Replace vague
   coverage claims with checked questions or obligations and an explicit
   denominator. Record omissions.
2. Separate first delivery from revised final; attribute correction causes.
   A reviewer's valid finding that makes the primary edit something is successful
   review output, not necessarily reviewer rework.
3. Keep automatic evidence checks, attributed semantic/readability judgments
   and cost/time separate. A passing structural check is not semantic correctness.
4. Collect elapsed time only from a named observed interval or runtime telemetry.
   Keep agent latency, verification time and primary effort separate; timestamps
   written during backfill cannot reconstruct execution.
5. Use exact task-instance IDs, stable role labels and canonical rubric fields
   prospectively. Preserve old labels instead of inventing comparable history.
6. Include shared and spooled observations in one deduplicated view. This snapshot
   contains 38 unique spool-only events, including but not limited to recent CORE
   revisions. No shared-log bytes were changed to conduct the analysis.

These refinements are incorporated in AGENTS.md and the observations/metrics
guides. No automatic selector, new paid evaluation service or benchmark campaign
is introduced.

## Reproducibility and limits

External analysis directory:
`C:\Users\gregg\.codex\visualizations\2026\09\09\01a08789-1ad8-7a33-bd8d-b930ac441eb7\delegation-metrics-2026-09-10`.

Pinned input list `analysis-inputs.json` SHA256:
`d824beaee20bf778a4b75b6ff74d6bf9275940850a2ffd9180ec622c1e2bf869`.
Shared-log snapshot SHA256:
`621479ba68ac72aab388574719ca28b75ecc9fe5891b6d429c012ace16c9fc31`.
The external generated report contains all source paths/hashes and detailed
distributions. Use `delegation_metrics.py analyze <absolute-input-list> --out
<new-output-file>` to reproduce; the command never modifies logs.

Event IDs are deduplicated while allowing only recording-time differences.
Explicit correction chains replace superseded events before aggregation.
Conflicting IDs, branched or missing corrections, cycles and ambiguous effective
assessment events are surfaced rather than silently double-counted. Grade aliases
are explicit and checked. Primary judgments were not independently regraded in
this pass; source-hash validation alone cannot establish their semantic support.
