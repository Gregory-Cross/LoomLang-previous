# EffectAudit EA-3A: Scoped Callable Resolution

Status: implemented Wave-1 checkpoint

Authority: `EFFECT_AUDIT_CONTRACT.md`

Inputs: frozen W1-CM topology, frozen EA-2 structural occurrences, and
EffectAudit-owned protocol operational bounds

## Boundary

EA-3A resolves nonrecursive language calls into one immutable, typed
`ResolvedOperationalArena`. Each definition body is computed once and retained
behind `DefinitionOperationalSummaryId`; invocations refer to that shared
summary rather than cloning a callee expression.

EA-3A handles:

- exact direct calls;
- closed indirect candidate dispatch;
- open indirect calls with an explicit conservative bound;
- open indirect calls without a bound as maximal unknown behavior;
- occurrence-specific invocation scopes;
- independent effect, recoverable-failure, resource, and termination
  projection from the shared resolved control structure.

It does not solve recursive SCCs, traversals, Iterate, endpoint reachability,
legacy purity constraints, canonical SCC identity, or final program-summary
identity. It does not construct `EffectAuditedMonoCatProgram`.

## Shared control authority

Resolved expressions live in a transaction-local arena and use typed IDs:

```text
Local(EA-1 facts)
Seq(child IDs)
Choice(region, arm IDs)
Invocation(invocation region, shared target summary or protocol bound)
```

Definition summaries retain a root expression ID and a derived operational
projection. Branch, dispatch, and invocation correlation remains authoritative
in the resolved arena; the three projected summary dimensions are not treated
as independent control graphs.

No `Arc` recursion or callee-tree cloning is used. Equal bodies are not
hash-consed, and distinct invocation/region identities are never merged.

## Invocation scope

Every resolved invocation records:

```text
caller definition
owner-relative call occurrence path
optional closed-dispatch candidate ordinal
```

Calling one definition at two structural occurrences produces two invocation
regions that reference one shared definition summary. A closed indirect call
retains one `IndirectDispatch` choice arm per canonical W1-CM candidate, with a
distinct arm ordinal and invocation region.

These IDs are intermediate arena coordinates. EA-3B/EA-4 must replace local
definition coordinates with canonical definition and SCC identities before
stable encoding.

## Protocol operational bounds

Operational bounds are EffectAudit authority, separate from W1-CM callable
interface/usage requirements. The current bounded profile supports:

- `UnknownOrdered` as a maximal bound for each ordered dimension;
- exact expression equality for a non-maximal effect, failure, or resource
  bound;
- the frozen termination ordering `Unknown > GeneralRecursive > StatusPartial
  > ProvenTotal`.

A closed indirect call needs exact candidate summaries and does not require a
protocol operational bound. If a bound is installed, every closed candidate
must conform to it. Because the current non-maximal profile uses exact
expression equality, it is intentionally an `ExactOperationalContract`, not a
general operational subsumption lattice.

A closed candidate must conform to an installed bound for its protocol. An
open call with a bound retains the exact bound identity. An open call without a
bound becomes maximal unknown in effects, failures, resources, and termination.
No purity or totality is inferred from domain/codomain structure.

Recoverable failure and termination remain independent. Later recursive
resolution may therefore publish `GeneralRecursive` with nonempty ordered
failures.

## SCC authority

EA-3A consumes W1-CM's SCC membership; it does not build another call graph.
The focused upstream regression proves that a closed indirect candidate edge
and its direct backedge occupy one recursive W1-CM SCC. Encountering such an
SCC returns `RecursiveResolutionDeferred` until EA-3B/EA-3C can publish finite
member equations.

Current W1-CM records traversal callbacks occurrence-by-occurrence and includes
closed traversal candidates in SCC adjacency when present. Its current
producer, however, deliberately emits traversal candidate sets as open because
occurrence-sensitive callback value-flow recovery has not been implemented.
Therefore the proposed closed traversal-cycle fixture cannot yet be constructed
honestly. That recovery and its OptionMap/VectorMap recursion tests are a
mandatory W1-CM prerequisite for EA-3D; EA-3A does not invent targets.

## Endpoint and fatal-control boundary

The current MonoCat/EA-1 vocabulary contains no sealed witnessed-unreachable or
source-reachable fatal endpoint identity. EA-3A therefore invents neither.
Future joins may exclude a witnessed `Never` arm, but a process-fatal arm may be
ignored for totality only when separate sealed authority proves it semantically
unreachable. Fatal and uninhabited are not interchangeable.

## Transaction and limits

Resolution occurs entirely in a private builder. Definition summaries, arena
nodes, indexes, and projections publish together only after every definition
resolves. Any error discards the builder.

The resolved-expression ceiling is 65,536 arena nodes and is distinct from
EA-2's source-occurrence ceiling. Either exhaustion is a compiler-analysis
error, never a Loom failure.

## Deferred checkpoints

- EA-3B: canonical SCC records, condensation dependencies, and collision-checked
  SCC fingerprints;
- EA-3C: finite recursive member equations and recursive operational results;
- EA-3D: OptionMap, VectorMap, and Iterate control resolution;
- EA-3E: completeness, legacy effect compatibility, and resolved-program
  validation;
- EA-4: final canonical summaries and sealed `EffectAuditedMonoCatProgram`.
