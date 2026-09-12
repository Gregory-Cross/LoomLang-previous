---
name: loom-delegation-records
description: Record or assess Loom subagent deliveries, check later defect attribution, or analyze delegation observations; primary-owned and subagent-only.
---

# Delegation evidence and judgments

This is the primary's logging procedure, not a worker role or a new grading
system. Read the relevant sections of the
[observations guide](../../../docs/tooling/LOOM_DELEGATION_OBSERVATIONS.md):

- Selection/delivery: **Local evidence log** and **Current subjective assessment**.
- Later bugs, omissions or unsupported claims: **BOLO**; bind the assignment and
  exact delivery before attributing introduced defects, missed checks or claims.
- Analysis/backfill: **Lightweight scorecards and analysis**, plus the
  [metrics workflow](../../../docs/tooling/LOOM_DELEGATION_METRICS.md).

Record all attempts, including failures/blocks/partial results. Apply strict 1–7
judgments critically per dimension, with unknowns null and stronger evidence
needed for 6–7. Retain first-delivery faults, exact delivery identity, append-only
corrections and original rubric scales. Distinguish agent defects, task changes,
environment failures and unknown causes; a useful finding is not reviewer rework.

Keep automatic checks, attributed model judgments and measured cost/time separate.
Record checked denominators and unchecked scope. Do not infer runtime/model
confirmation from requested settings, latency from recording timestamps, or
completeness from a resolvable citation. No primary-agent performance records,
automatic selector, paid judge, or extra model-comparison trials.

Use the guide's external append-only log; if unavailable, preserve exact events
in an allowed external spool and report the pending append. Never escalate solely
for logging. For analysis, retain the selected input bytes with the existing
metrics snapshot command rather than hashing a subsequently growing log.
Technical repair, attribution and grade review remain separate dispositions.
