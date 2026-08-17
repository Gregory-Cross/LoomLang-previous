# EffectAudit EA-2: Occurrence-Sensitive Structural Composition

Status: implemented Wave-1 checkpoint

Authority: `EFFECT_AUDIT_CONTRACT.md`

Input authority: frozen W1-CM callable topology and EA-1 local facts

## Boundary

EA-2 constructs one complete structural operational expression for every
MonoCat definition. It is an EffectAudit proof/explanation structure, not a
second program IR. It records exactly where local operations execute while
leaving every language call and traversal callback symbolic for EA-3.

EA-2 does not inspect callee bodies, join indirect candidates, solve call SCCs,
infer recursive totality, derive final effect/failure/resource trees, compute a
stable summary fingerprint, or publish `EffectAuditedMonoCatProgram`.

## Occurrence authority

The semantic unit is:

```text
OperationalOccurrenceKey {
    owner_definition,
    owner-relative structural path,
}
```

The associated `MonoCatId` identifies the shared graph node only. A shared node
executed at two positions produces two operational occurrences. EA-2 validates
every occurrence path against W1-CM's frozen `StructuralOccurrenceIndex` and
uses the same 65,536-occurrence analysis ceiling. Exhaustion is a compiler
diagnostic, never a Loom failure case.

Definition and node IDs remain snapshot-local query coordinates. EA-2 does not
claim a persistent canonical identity; EA-4 will canonicalize the completed
summaries using the W1-CM authority.

## Exact structural rules

The evaluator matches every current `MonoCatNode` explicitly. Generic
`visit_children` traversal is not an execution-order specification.

```text
Compose     = inner, then outer
Fanout      = left, then right; both occurrences execute
Case        = one region-bound left/right arm
If/Select   = condition, then one region-bound true/false arm
ApplyStatic = argument evaluation, then symbolic call
Eval        = closure, arguments in order, then symbolic call
TailRec     = symbolic call
Iterate     = explicit iteration identity plus structural step
RcInc/Drop  = child evaluation, with no added ordinary semantic behavior
```

`Curry`, `Uncurry`, and `Fix` construct callable authority but do not execute
their helper bodies. `CurrentClosure` is likewise a structural leaf; recursive
execution enters only through W1-CM call authority.

Region identities contain the owning structural occurrence and an exact kind:
Case, decision, Option traversal, or Vector traversal. They contain no LIR
block or physical representation identity.

## Symbolic calls and traversals

Direct, indirect, recursive-current, and tail calls retain the exact W1-CM
call-site authority plus the execution occurrence. EA-2 never turns an
unresolved call into `UnknownOrdered`.

`OptionMap` retains a traversal region in which the None outcome performs no
callback and the Some outcome performs its exact W1-CM callback at most once.

`VectorMap` retains one allocation attempt, a zero-or-more callback authority,
and correlated outcome identities. Allocation failure precedes traversal;
initialized-prefix rollback belongs only to callback failure; result
publication belongs only to callback success. The callback remains symbolic
and elements are not unrolled.

## Failure and totality independence

EA-2 composes no recursive totality result. Later checkpoints must preserve
that recoverable failures and termination are independent facts. Under the
current type, `Totality::GeneralRecursive` with nonempty ordered failures is
legal. A future `TerminationSummary` split may make this independence more
explicit, but EA-2 does not assume `StatusPartial` and `GeneralRecursive` are
exclusive.

## Exit evidence

Focused crucibles cover Compose order, Fanout multiplicity, Case, If and nested
regions, direct and indirect calls, shared call occurrences, OptionMap,
VectorMap, Iterate containing a call, closure construction, recursive callable
construction, RC bookkeeping, arena-noise-independent structural paths, and
bounded occurrence expansion.
