# EA-3P Final Implementation Review Input

Status: EA-3P-C implemented; full conformance validation pending

Starting authority: `e65461e802aa22cd133719c1cb5eedf8f8bb9f05`

EA-3P-C implementation: `0a0dbfb`

Normative contract:
`docs/compiler/EFFECT_AUDIT_EA3_PREPARATION_AND_ROUTING.md`

## Review boundary

The final EA-3P transition is crate-private and consuming:

```text
EffectAuditPreparationSession::resolve(self)
    -> prepare_control_route exactly once
    -> ControlFree
         -> resolve_ea3c_from_prepared exactly once
         -> Ea3ResolutionOutcome::Complete
       RequiresControl
         -> zero EA-3C work
         -> Ea3ResolutionOutcome::RequiresControlResolution
```

The outcome is provisional EffectAudit authority. It is not an
`EffectAuditedMonoCatProgram` and no later compiler phase accepts it.

## Authority continuity

Route A consumes the move-only `Ea3pControlFreePrepared` value. The production
resolver accepts no raw program, topology, EA-2 program, EA-3B authority,
bounds table, or route selector. The ready artifact retains the original
prepared value inseparably with the newly derived resolved-expression arena,
definition summaries, finite SCC equations, direct dependency manifests,
may-failure indexes, and current-artifact pending obligations.

The prepared value retains:

- the owned callable-materialized program and complete V4 topology authority;
- paired EA-1 and fresh EA-2 authority;
- fresh source-bound EA-3B V2 authority;
- the same single-finalized topology-bound bounds snapshot; and
- a private complete-scan control-freedom witness covering EA-2, W1-CM, and
  EA-3B traversal authority.

Any residual traversal or `Iterate` authority is a structured contradiction;
it is never used to reroute after Route A has been selected.

## Bound and obligation policy

EA-3C resolves explicit contracts only through the retained
`SealedTopologyBoundOperationalContracts`. A complete definition summary is
compared immediately under `OperationalBoundProfileV1`. A recursive or
equation-dependent summary creates a fresh `KnownCandidateConformance`
obligation. An open invocation with an explicit record creates a fresh
occurrence-bound `OpenProtocolProvenance` obligation. Missing records remain
maximal unknown and create no synthetic bound identity.

Independent ready validation reconstructs the exact W1 occurrence/arm relation
and verifies the candidate identity, current summary, equation/member entries,
protocol, bound record, claim origin, and resolved invocation. Duplicate,
foreign, incomplete, or relationally mismatched obligations fail closed.

## Legacy boundary

`RecursiveCallableResolution` remains only as a compatibility/test-fixture
surface returning `LegacyEa3cFixtureProgram`. It cannot construct
`Ea3cReadyOperationalProgram`. The sole production readiness constructor is
`resolve_ea3c_from_prepared`.

## Resource and lifecycle policy

Prepared resolution retains the existing recursive limits and adds checked
ceilings for pending-obligation count, independent relation-validation work,
and aggregate resolution work. Exact-limit/one-less tests cover each new
resource. The combined Route-A path, ordinary destruction, and an injected
late failure run on a 512 KiB stack at the declared EA-2 lifecycle ceiling.

## Required review questions

1. Does any production path rebuild EA-2, EA-3B, topology, or the bounds
   snapshot after route selection?
2. Can any raw or legacy resolver mint the production ready typestate?
3. Are immediate checks based on completed summaries rather than SCC shape?
4. Does every pending obligation prove the exact current W1 candidate or open
   invocation relation?
5. Does Route B remain completely unresolved with zero EA-3C invocations?
6. Can any phase beyond EffectAudit consume either provisional outcome?

## Explicit deferrals

EA-3D traversal/`Iterate` substitution, EA-3E completeness, EA-4 obligation
discharge and `EffectAuditedMonoCatProgram` publication, UsageLinearityAudit,
target signing, optimization, representation, ownership, LIR, runtime, and
backend work remain unstarted.
