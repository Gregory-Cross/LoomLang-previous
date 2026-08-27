# EA-3D-C Bounded Implementation Review Input

Review commit: `1aad40715aa80818e34d76bbb2a008894abe16fb`

Base: `6c8d54646f7d5128df3f96e2bb8f5469c49de2ab`

Normative contract:
`docs/compiler/EFFECT_AUDIT_EA3D_CONTROL_RESOLUTION.md`

This package is intentionally bounded to the final EA-3D implementation. It
does not reopen W1-CM, EA-3B V2, EA-3P, or frozen A/B semantics.

## Production entry and provisional artifact

Source: `src/compiler/effect_preparation.rs:1063-1078` and
`src/compiler/effect_resolution.rs:405-459,829-934`.

```rust
pub(crate) fn resolve_ea3d_outcome(
    outcome: Ea3ResolutionOutcome,
) -> Result<Ea3dReadyOperationalProgram, CallableResolutionError>
```

The ready artifact contains a private authority enum and a readiness witness.
Route A retains the exact `Ea3cReadyOperationalProgram`. Route B retains one
`ControlResolvedOperationalProgram` containing both the resolved program and
the owning control transaction. There is no raw-parts constructor.

## Shared control arena and Iterate record

Source: `src/compiler/effect_control.rs:70-117,300-328,935-988`.

```rust
enum ResolvedControlEquation {
    OptionMap(ResolvedOptionTraversal),
    VectorMap(ResolvedVectorTraversalRecurrence),
    Iterate(ResolvedIterateRecurrence),
}
```

`ResolvedIterateRecurrence` stores the occurrence coordinate, potentially
unbounded recurrence kind, W1 iteration ID, step occurrence and expression,
relative path, flattened capture/state semantic authority, exact result and
left/right payloads, and its occurrence-specific self backedge.

`begin_combined` reserves every control coordinate before any equation is
resolved. `validate_combined_complete` reconstructs every reservation and
typed manifest before the transaction may publish.

## Iterate construction

Source: `src/compiler/effect_control.rs:1329-1570`.

```text
resolve_iterate_occurrence
    -> validate prepared/W1/source relation
    -> resolve and flatten capture/state authority
    -> fill one reserved Iterate equation
    -> derive one paired projection
    -> reconstruct the equation independently
```

`flatten_semantic_product` at `src/compiler/effect_control.rs:2791-2868` is
iterative, cycle-detecting, deterministically ordered, and resource-metered.
The validator rejects an empty state suffix, a wrong right payload, a wrong
left result, capture/state overlap, or a foreign recurrence backedge.

## Combined resolver

Source: `src/compiler/effect_resolution.rs:878-1247,1904-2028`.

The control-bearing entry begins one configured control transaction, obtains
read-only resolution views, and passes the owning transaction into the same
recursive EA-3C engine behind `Option<Box<ControlResolutionTransaction>>`.
That indirection preserves single ownership while keeping Route-A recursive
frames independent of the control transaction's physical size.

The resolver reserves a placeholder callable equation set before member-body
resolution. This is required for a recursive callback encountered while the
current SCC is still under construction: the live provider can name the exact
current equation-set/member coordinate without fabricating a summary.

## Operational/control relation

Source: `src/compiler/effect_resolution.rs:158-205,2942-3120`.

```rust
ResolvedOperationalExprNode::Control {
    occurrence,
    equation,
}
```

Traversal and Iterate arms call dedicated nonrecursive helpers. This keeps
control-only locals out of every structural recursion frame and preserves the
preexisting 512 KiB Route-A bound. Each helper returns one expression node and
records the exact typed control manifest.

## Production callback provider

Source: `src/compiler/effect_resolution.rs:1443-1588`.

```text
closed internal -> current equation set/member projection
closed external -> current definition summary projection
OpenExplicit    -> session-owned bound record and origin
MaximalUnknown  -> occurrence-bound canonical protocol
```

The provider is sealed and receives the exact current traversal context and
arm. It does not accept caller-authored summaries. All coordinate and bound
failures are structured.

## Summary, completeness, and may-failure construction

Source: `src/compiler/effect_resolution.rs:937-1073,2029-2425,3961-4040`.

Every definition receives one current summary and one current may-failure
index. `OperationalProjectionCompleteness::RecursiveEquationBacked` retains
both sorted callable entries and sorted control-equation IDs. Wrapper
projections union both sets without duplicates.

The may-failure index is reconstructed from the authoritative operational
expression/equation system. It is a query view only; ordered causal failure
expressions remain intact.

## Pending obligations

Source: `src/compiler/effect_resolution.rs:275-334,1074-1247,2380-2555`.

Known-candidate obligations retain candidate definition and stable identity,
current summary, exact explicit bound, callable entries, control equations,
originating invocation, and optional traversal context. Open-protocol records
retain protocol, bound, stable claim origin, occurrence, and traversal context.

Independent validation rejects duplicate, missing, misordered, foreign, stale,
wrong-arm, wrong-summary, wrong-member, wrong-control, wrong-bound, and
wrong-origin records.

## Pass-through

Source: `src/compiler/effect_resolution.rs:841-869`.

The Complete arm validates the existing EA-3C artifact and moves it directly
into the ready authority. It does not call `resolve_ea3c_from_prepared`, create
a control arena, or rebuild summaries, equations, indexes, bounds, or pending
obligations.

## Budgets and failure injection

Source: `src/compiler/effect_control.rs:397-618,700-999` and
`src/compiler/effect_resolution.rs:7802-7960`.

Checked meters cover reservation, Iterate construction/projection/
reconstruction, combined equation work, provider summary references,
obligation construction/validation, readiness reconstruction, and aggregate
work. Every C-specific resource is tested at its measured charge and one below.
Every injected stage returns an error before ready-artifact publication.

## Lifecycle and architecture firewalls

Source: `src/compiler/effect_resolution.rs:7932-7980` and
`src/compiler/effect_preparation.rs:4982-5026`.

Both combined success/late failure and the inherited deep Route-A lifecycle run
on 512 KiB stacks. Architecture guards assert that pipeline, representation,
SSA, MonoCat phase, and ownership modules do not consume the provisional type.
The private module publishes no A-ready/B-ready type and names no
`EffectAuditedMonoCatProgram`.

## Review questions

1. Does any path publish before all control reservations, summaries, manifests,
   may-failure indexes, and obligations are complete?
2. Can the production provider obtain authority from outside the current
   transaction or confuse an internal member with an external summary?
3. Can a traversal or call inside Iterate escape the recurring step?
4. Can two structural occurrences share one control-equation identity?
5. Can a nonmaximal contract compare before all callable and control
   requirements are complete?
6. Can stale or caller-authored obligations enter the final artifact?
7. Can Route A rerun EA-3C or rebuild its coordinate domain?
8. Can any downstream phase construct or consume the provisional ready type?

## Explicit deferrals

This review must not infer completion of EA-3E, EA-4,
`EffectAuditedMonoCatProgram`, UsageLinearityAudit, endpoint pruning, ordinary
OptionMap/VectorMap source-to-SSA lowering, general Iterate physical lowering,
ownership planning, runtime, or backend execution.
