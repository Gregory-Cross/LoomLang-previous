# EffectAudit EA-3C: Finite Recursive Member Equations

Status: implemented Wave-1 checkpoint

Authority: `EFFECT_AUDIT_CONTRACT.md`

Inputs: EA-2 structural operational program, EA-3A resolved-expression
machinery, EA-3B canonical SCC authority, and EffectAudit protocol operational
bounds

## Boundary

EA-3C resolves every non-traversal, non-`Iterate` callable SCC in EA-3B's
published callee-first order. It produces one immutable finite equation set for
each recursive SCC, one definition summary for every member entry, and direct
external/protocol dependency manifests. It does not unfold recursion, prove
termination, canonicalize completed behavior, or publish
`EffectAuditedMonoCatProgram`.

The three identities remain distinct:

```text
EA-3B SCC identity
    members + invocation topology + completeness

EA-3C equation authority
    finite resolved expression roots + member entry coordinates

EA-4 completed operational identity
    canonical completed behavior + dependency content digests
```

An `OperationalSccFingerprint` is a collision-checked structural index hint. It
is never a substitute for an equation-set identity or completed summary.

## Finite equation authority

The shared EA-3 resolved arena adds:

```text
RecursiveMemberInvocation {
    scc,
    target_member,
    invocation,
}
```

Every call to a definition in the active SCC becomes that node. The target is a
dense canonical EA-3B member ordinal; `invocation` retains the exact structural
occurrence path and optional closed-dispatch arm. No target body is copied.

One recursive SCC publishes atomically as:

```text
OperationalSccEquationSet {
    scc,
    members: [
        OperationalMemberEquation {
            member_ordinal,
            canonical definition identity,
            resolved expression root,
        }
    ]
}
```

Member order is the canonical EA-3B order. Arena IDs and allocation order are
not member authority.

Every recursive definition has a thin explicit entry projection:

```text
DefinitionOperationalBody::RecursiveEntry {
    scc,
    equation_set,
    entry_member,
}
```

External callers reference the shared `DefinitionOperationalSummaryId`. They
never select an SCC member manually. An acyclic definition instead retains an
`Acyclic { root }` body.

## Resolution transaction

EA-3C consumes `sink_first_resolution_order` without recomputing or repairing
it. For one SCC it:

1. validates canonical membership and dense ordinals;
2. creates the transaction-local `DefId -> member ordinal` map;
3. resolves each EA-2 member root;
4. emits member references for intra-SCC calls;
5. requires already-completed summaries for concrete external calls;
6. preserves closed candidate dispatch as one ordered heterogeneous choice;
7. applies an exact protocol bound or explicit maximal unknown for open calls;
8. validates the reconstructed direct manifests against EA-3B;
9. projects member behavior and computes failure indexes;
10. publishes the complete equation set and all member entries together.

A caller-before-callee authority fails as `SccResolutionOrderViolation`.
Analysis failure returns no `RecursivelyResolvedOperationalProgram`; therefore
no partial equation set or member entry can escape.

## Call rules

The same resolver handles EA-3A and EA-3C:

```text
target in active SCC
    -> scoped RecursiveMemberInvocation

target outside active SCC
    -> scoped Invocation(shared completed definition summary)

open target with bound
    -> scoped Invocation(exact protocol bound)

open target without bound
    -> scoped Invocation(maximal unknown protocol behavior)
```

Closed candidate arms are sorted only by canonical W1-CM definition identity.
Each arm body is a generic resolved-expression ID, so one choice can contain
internal recursive references and external shared invocations without changing
the dispatch region or candidate order. Exact installed candidate contracts
are checked after all active-SCC member summaries exist.

## Dependency manifests

External dependency records retain:

```text
source SCC and member
exact invocation scope
canonical target definition identity
completed target summary ID
```

Protocol dependency records retain:

```text
source SCC and member
exact invocation scope
canonical protocol identity
optional exact bound ID
```

Both manifests are occurrence-sensitive and direct-only. For `S3 -> S2 -> S1`,
`S3` records only `S2`; EA-4 binds transitive behavior through completed
content digests. Open calls create neither fake definitions nor fake SCC
members.

## Failure, resources, effects, and termination

The resolved equation/control arena plus explicit member entry is the exact
ordered recursive authority. The current `RecursiveScc` markers in projected
effect/failure/resource expressions are explanatory markers keyed by the EA-3B
fingerprint; they are not independently sufficient to select a mutual-recursion
entry. Consumers must retain the associated `DefinitionOperationalBody` and
equation set.

Termination and recoverable failure remain independent:

```text
pure recursion
    GeneralRecursive + no known recoverable failure

checked_add; recurse
    GeneralRecursive + IntegerOverflow

unbounded open call; recurse
    Unknown termination + localized unknown operational authority
```

EA-3C also computes a finite `RecursiveFailureIndex` for each recursive entry.
It contains a canonically ordered may-fail set and an unknown-failure flag. A
monotone least fixed point propagates local, external, bounded-open, and
intra-SCC cases. This index is a conservative query accelerator; it does not
replace ordered equation authority.

Failure reachability follows operational prefixes and recursive edges and does
not require a return path. EA-3C has no sealed nonreturning endpoint authority,
so it performs no post-recursion pruning. Endpoint refinement remains EA-3E.

## Budgets and fail-closed behavior

Independent ceilings cover:

- resolved arena nodes;
- equation members;
- recursive member references;
- external dependency records;
- protocol dependency records.

Exhaustion is `RecursiveOperationalResolutionBudgetExceeded`. It is a compiler
analysis diagnostic, never a Loom failure/status and never partial publication.

Canonical membership mismatches, foreign recursive references, dependency
manifest disagreement, protocol identity disagreement, missing external
completion, and invalid entry selection all fail with structured diagnostics.

## Deferred checkpoints

- EA-3D: `OptionMap`, `VectorMap`, traversal callback control, correlated
  rollback/publication behavior, and `Iterate`;
- EA-3E: complete resolved-program validation, endpoint refinement, and final
  compatibility checks;
- EA-4: canonical completed operational summaries and sealed EffectAudit
  publication.
