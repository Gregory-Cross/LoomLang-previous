# F-PRE: declared unary tail recursion at production EffectAudit

2026-10-01. **Open, medium, pre-existing Foundation-path defect.** Claude B's
A0 patch review reported the gap; the exact plain-countdown control now confirms
the named refusal without guarded match. A0's no-blocking review remains intact.

```text
fn{main, {}, countdown{2}}
fn{countdown, {n}, if{eq{n, 0}, 0, countdown{sub{n, 1}}}}
```

This source reaches the real `CompilerPipeline::lower_to_lir`, retains one
SaturatedUnaryIterate entry, one Iterate node and one source tail transfer, and
refuses at `EffectAudit / CallableResolution` with
`IterateCaptureStateMismatch`. The paired independently acquired nonrecursive
source reaches `UsageLinearityAuditUnavailable` with EffectAudit evidence retained.
Neither publishes LIR or executes the Loom program. The diagnostic's passing
status means it identified the required boundary, not that recursion compiled.

The guarded-match recursive subject had already reproduced this boundary on
unchanged EI84 production source and its A0 successor. Countdown itself was run
on the N1 subject; no predecessor countdown execution is claimed. The relevant
signature/Iterate producers and consumers are unchanged by A0/N1. Evidence:
`C:/Users/grego/.codex/reviews/2026-10-01-N1-IMPLEMENTATION/`, native run-04 on source inventory
`820177ddbca6e9bc2959ad06251119fc4a0e1335ca45c98f7e740ea7c3990da9`,
including the exact source strings, hashes, command/artifact bindings and F_PRE_SOURCE_TRACE.md in
worker-countdown. Preserve the earlier A0 predecessor reconciliation separately.

Source inspection identifies an authority mismatch: semantic signature
publication omits node inputs/outputs containing hidden Environment markers;
Iterate validation requires complete node signatures for its Iterate and step.
The first lookup in `ControlResolutionTransaction::build_iterate_equation` is
the predicted rejecting site. The native diagnostic records the wrapped error,
not an instrumented inner predicate or numeric operands. Do not infer that every
single-parameter recursive program is rejected.

Before claiming the preview's declared-recursion coverage, select a bounded
producer/consumer authority repair: establish exactly how capture prefix,
evolving state and exit agree for environment-bearing Iterate. Preserve hidden
environment semantics and the existing source entry association; do not insert
ordinary source-visible signatures, erase captures, bypass EffectAudit or treat
the projection side table as interchangeable authority. That repair, its limits
and rejecting controls are separate work from A0/N1. This record neither narrows
the Foundation preview nor closes its recursion obligation.
