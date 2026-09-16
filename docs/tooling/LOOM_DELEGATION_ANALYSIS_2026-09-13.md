# September 13 delegation review

Descriptive, subagent-only evidence; no model leaderboard, primary-performance
records, rubric rescaling, autonomous selector or new measurement framework.

The selected corpus is the central log plus 132 original event/spool files.
Exact bytes and exclusions are retained externally in `ei23-heuristics`.
Three multiline-object files named `.jsonl` were rejected by the line-oriented
parser and retained unchanged. The remaining 130-input strict analysis returns
exit 1 with explicit record diagnostics, not a clean validation pass.
The primary independently reran it and obtained the same report SHA-256:
`844e76fe6c3a20e7064538143eb16500e0065455d872cb2e1f3d2ae604e4ac28`.

- 278 attempts: 240 assessed, 37 unassessed, one quarantined; 247 usable deliveries.
- Historical 0–4: 93 deliveries, kept separate from strict 1–7's 154 deliveries.
- Strict first-delivery labels: 147; 32 have explicit defect/mixed grade-limit
  reasons. These are recorded judgments, not an independently measured defect rate.
- All 247 lack usable elapsed-time, token and monetary-cost telemetry.
- Strict v2 occupies 104 route/task-family cells; 82 contain one delivery.
  Task selection is unmatched and confounded. Terra has one v2 delivery, Luna
  none, and Muse one; this cannot establish their relative capability or savings.

Keep Sol/high–xhigh as the substantive-work starting preference; reserve ultra
for a specific remaining reasoning burden. Retain Astra normally at or below
high for coupled authority/proof work and Terra/Luna for easy, readily checked
tasks. Muse remains a bounded scratch-helper option with explicit independent
platform/boundary checks. These are owner preferences and working hypotheses.
No fast mode is authorized by this update.

Separate contract clarity, testability, platform sensitivity and semantic coupling
when selecting a route. A missed case informs the next task's checks; it does not
erase the first-delivery fault or automatically imply a model escalation.
This task-specific, edge-case-oriented approach agrees with
[OpenAI's evaluation guidance](https://developers.openai.com/api/docs/guides/evaluation-best-practices);
no hosted evaluator is installed or used.

The immutable external report is `ei23-heuristics/report.md`, SHA-256
`89230ba9d2512883c907517171fae28ae9778fb62d72def79909fcff66291765`.
It names the exact snapshot manifest, diagnostic exclusions, legacy sensitivity,
verification scope and unverified source claims. The review did not authenticate
every historical delivery or recover absent telemetry. See the
[role guide](LOOM_SUBAGENT_ROLES.md) for the adopted compact refinements.
