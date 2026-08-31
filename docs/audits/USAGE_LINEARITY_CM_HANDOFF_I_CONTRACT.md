# UL-CM-HANDOFF Implementation Checkpoint Reconciliation

Status: implementation slicing accepted with bounded corrections; UL-CM-I1 is
authorized, I2/I3 remain review-gated.

Frozen contract authority:

```text
65a1560f34b93106ca56a8e4fb27f1a08e13da55
Freeze the UsageLinearity CM handoff contract
```

The proposed I1/I2/I3 split received:

```text
GO WITH BOUNDED IMPLEMENTATION-CHECKPOINT CORRECTIONS
```

## Required corrections incorporated

1. The current V2 `CanonicalDefinitionIdentity` is conclusively unsuitable for
   V5 owner/declaration authority because its grammar includes source
   provenance and transitive V4 protocol authority. I1 therefore requires a new
   `StableCallableOwnerDefinitionIdentityV5`; reuse is no longer conditional.
2. `StableSemanticObjectIdentityV1` is now an explicit I1 deliverable with a
   closed Unit/I64/Bool/Product/Sum/Callable grammar, new V5 callable semantics,
   independent reconstruction, and no local/V4/legacy inputs.
3. I1 now has a byte-for-byte production non-authority gate covering V4
   topology, definition/protocol identities, CallableMaterialized identity,
   EffectAudited identity/projections, and the UsageLinearity cutoff.
4. I3's equivalence oracle distinguishes semantic/operational equality from
   identity layers whose grammar intentionally changes. Every identity change
   must receive an exact expected/unexpected classification and transitive byte
   explanation.

## Accepted architecture preserved

- contextual local/declaration/semantic protocol references;
- exact source application boundaries and logical parameter profiles;
- construction-local capture authority;
- sealed recursive-current origins, including multiple constructions per
  helper;
- occurrence-local candidate provenance;
- field-specific pre-UL meet and cross-field validation;
- open-admission firewall;
- V5 atomic publication only in I2;
- fresh EA-1 through EA-4 reconstruction only in I3;
- immutable old artifacts and complete-byte collision closure;
- bounded resources and lifecycle;
- production cutoff at `UsageLinearityAuditUnavailable`.

## Authorized next action

Implement UL-CM-I1 only under
`docs/compiler/USAGE_LINEARITY_CM_HANDOFF_IMPLEMENTATION.md`.

Do not implement candidate meets, V5 production topology, EffectAudit migration,
UsageLinearity, pipeline reopening, or backend work. Stop after the I1 review
package and validation matrix.
