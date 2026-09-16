# September 15 delegation review and scoring pause

Owner direction: review existing evidence, refine assignment policy, then pause
scoring to save usage. No new subagents, model trials, grades or performance
framework were created for this review. Compiler source and acceptance records
are outside this change.

## Evidence and limits

The bounded analysis continues the [September 13 corpus](LOOM_DELEGATION_ANALYSIS_2026-09-13.md)
with the current shared log and selected EI23–EI33 spools. It captures 158 input
files, deduplicates event IDs and preserves original grades and rubric scales.
Previously designated validated EI25/EI26/EI33 serializations are used instead
of their conflicting unpublished drafts; originals remain preserved. The prior
three syntax-invalid inputs remain excluded, with their old diagnostic account.

The result contains **314 recorded attempts**: 272 assessed, 41 unassessed and
one quarantined; **286 usable assessment deliveries**. Historical 0–4 contains
93 deliveries and strict 1–7 contains 193. The latter's correctness distribution
is 20 at 3, 97 at 4, 74 at 5 and two at 6. A grade capped by sampled verification
does not establish an actual defect; neither an ordinal mean nor model ranking
is warranted.

Relative to the earlier analysis, 36 attempts are newly represented; 32 have
39 assessed deliveries (32 first-delivery labels and seven later deliveries).
Their correctness grades are six at 3, 21 at 4 and 12 at 5. Rework is recorded
as none for 24, minor for ten and major for five. These are attributed model
judgments across unmatched tasks, not measured defect rates. The new deliveries
comprise 18 Sol/ultra, 20 Sol/xhigh and one Astra/high; they add no Terra/Luna
comparison and no evidence for a universal cross-model ordering.

All 286 usable deliveries lack elapsed-time, token and monetary-cost telemetry.
The analyzer retains 17 historical structural validation errors and exits **1**,
not a clean validation pass. It reports 25 attribution records for 23 findings:
19 confirmed, five evidence-unavailable and one not-attributable. These are
recorded dispositions, not newly authenticated causation; pending findings are
not closed by this review or the pause. No log repair or backfill was performed.

## What changes assignments

The new low-grade rationales identify concrete failure patterns:

- EI25 evaluator: direct calls substituted for the complete call population.
- EI25 source reader: declaration/helper identity confusion and a later
  duplicate/omitted-row checker gap.
- EI27 receipt helper: rejected output paths still received failure artifacts,
  and source identity was not connected to applicability.
- EI28 diagnostic: an overly broad accepted-error case and stale census counts;
  the later delivery retained one of these defects.
- EI30 congruence argument: a hand-written equality omitted a field consumed by
  validation, invalidating the claimed transport premise.

These rationales support targeted population, consumer-field, negative-path and
identity checks, not automatically increasing effort. Existing exact delivery
judgments are retained; this pass did not re-prove every historical source claim.

The [role guide](LOOM_SUBAGENT_ROLES.md#usage-conscious-assignment) now keeps
Sol/high as the routine starting point, xhigh for harder bounded work and ultra
for a named additional reasoning burden. Astra remains available for coupled
authority/proof work, normally at low–high. Terra/Luna remain options for easy,
readily verified work, not experimentally validated substitutes. Fast mode stays
off unless newly authorized; the Sol/high project fallback is unchanged.

Keep tiny work local, batch related questions, use compact source context and
reuse relevant agents. Do not add shadow reviewers or evaluation agents by
default. When useful, verify one decisive premise before building a large output.
Official documentation notes that subagents add their own token work and higher
reasoning effort increases token usage; this supports restraint, not a quantified
Loom savings claim. [OpenAI subagent guidance](https://learn.chatgpt.com/docs/agent-configuration/subagents).

## Pause and retained safeguards

New grades, attempt/performance records, telemetry bookkeeping, scoring-driven
BOLO/reassessments and backlog backfills are paused until explicit owner
resumption. There is no automatic catch-up obligation. Existing logs and pending
dispositions remain intact. Ordinary task cards, delivery checks, bug reports,
task-relevant provenance investigation and required gates continue unchanged.
The records skill's early pause guard prevents routine delegation from loading
the dormant grading workflow; this follows the skill-creation guidance to keep
conditional procedures out of routine context.

## Reproducibility

External directory:
`C:\Users\gregg\.codex\visualizations\2026\09\09\01a08789-1ad8-7a33-bd8d-b930ac441eb7\delegation-policy-pause-2026-09-15`.

- `snapshot/inputs.json` SHA-256:
  `1e1cb672cc40731c5d1cdb31cfee921d16e795285c9e72a9ad1fdbca31ea5290`.
- `analysis.json` SHA-256:
  `52487d33f4caa664742470e64179e12e6d1792f904f89bc783fc4928bae3f780`.
- Exact input bytes, analyzer copy, selection scope, command results and
  derived counts are retained there. Missing/unlogged work and semantic truth
  of every historical delivery remain outside this bounded analysis.
