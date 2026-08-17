# EffectAudit EA-1: Primitive and Local Operational Semantics

Status: implemented Wave-1 checkpoint  
Authority: `EFFECT_AUDIT_CONTRACT.md`

## Boundary

EA-1 defines exhaustive context-free facts for every current `MonoCatNode` and
`PrimitiveId`. It does not traverse children, compose structural occurrences,
analyze calls/SCCs, fingerprint summaries, or publish
`EffectAuditedMonoCatProgram`. Those remain EA-2 through EA-4.

Each local result contains three independent authorities:

```text
SemanticEffectExpr
FailureAndTotalitySummary
ResourceObservationExpr
```

and one `OperationalComposition` disposition telling later checkpoints how to
compose the local facts. Structural and call nodes receive empty intrinsic facts
plus an explicit composition rule; they are never mislabeled as complete pure
summaries.

Recursive expression forms currently carry an `OperationalSccFingerprint`
index hint. EA-3 must derive an authoritative canonical SCC key/byte encoding,
collision-check the fingerprint against those bytes, and never use
snapshot-local SCC or definition IDs as summary identity.

W1-CM now publishes occurrence-specific `CallableTraversalInvocation` records
for the implicit callbacks in `OptionMap` and `VectorMap`. EA-2 consumes those
protocols and candidate sets; it does not reconstruct callback authority from
primitive argument types.

## Primitive facts

- checked add/subtract/multiply/negate are `StatusPartial(IntegerOverflow)`;
- checked division preserves division-by-zero before integer-overflow cases;
- checked remainder has division-by-zero only (`MIN % -1` is zero);
- checked shifts use `InvalidBounds`;
- wrapping, saturating, comparison, and Boolean primitives are proven total,
  effect-free, and resource-observation-free;
- `OptionMap` and `VectorMap` are composite traversal identities, so nested
  callable behavior is deferred to structural/call composition;
- `VectorMap` is `StatusPartial(AllocationFailure)` under the W0-RT0 status
  contract while remaining semantically effect-free;
- its context-free resource facts record the destination-allocation attempt and
  the allocation-failure possibility only;
- initialized-prefix rollback and result publication are traversal control
  structure around nested callback execution, so EA-2 composes them under
  `VectorTraversal` rather than pretending they are peer intrinsic outcomes.

Primitive semantic arity is now owned by `PrimitiveId::semantic_arity` and is
validated before facts are returned.

Mutually exclusive failures of one operation use `PrioritizedCases`; `Seq` is
reserved for failures from distinct operations that execute in order. Thus a
checked division does not falsely claim that both of its failure cases execute.

## Local operation facts

- composition, fanout, branch, call, loop, and traversal nodes declare exact
  composition kinds without flattening child behavior;
- captured Curry construction records logical environment construction without
  selecting stack/heap layout;
- ordinary `RcInc` and `Drop` are ownership bookkeeping, not semantic effects;
- static evidence surviving into the audit fails closed;
- the classifier match is exhaustive and contains no wildcard fallback.

## Current source gap

The older HIR enum still contains `Print` and `Panic`, but the current
post-monomorphic `PrimitiveId` inventory has no stable identity for either.
Monomorphization therefore rejects those names before EA. EA-1 does not infer
I/O or fatal behavior from `CatConstant` strings. A future bounded primitive
identity reconciliation must define their exact status/fatal/effect contract
before they can enter MonoCat and receive local facts.

## Nonsemantic compiler limits

Callable structural-occurrence exhaustion remains a compiler-analysis failure.
It is not represented by any failure, totality, resource, or effect expression
defined here.

## Exit evidence

Focused tests prove exhaustive primitive coverage, exact checked failure order,
total wrapping/saturating behavior, traversal separation, fail-closed arity,
evidence rejection, layout-independent callable construction, RC bookkeeping,
and structural composition dispositions.
