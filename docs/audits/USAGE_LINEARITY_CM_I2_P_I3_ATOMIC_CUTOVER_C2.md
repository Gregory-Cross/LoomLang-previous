# UL-CM-I2-P / I3-CUTOVER C2 Contract Correction

Status: bounded documentation-only correction approved and frozen by owner
direction after adversarial review. No Rust implementation is authorized.

## 1. Entry authority

```text
e330ae2e28f7c79ee0d11447f7eb4f3ebaae15a7
Freeze private prospective CallableTopology V5 authority

loom-v0.3.2-ul-cm-i2b-d

0aa0e07d6329e3a5180ce59859be578e3df7afe8
Harden the atomic V5 EffectAudit cutover contract
```

The worktree was clean at `0aa0e07` before C2. The protected `src/lib.rs`
SHA-256 remained:

```text
AE719ADF3F05473EFF7D882D9AAC082C89E8ED2BF91AB3AFE94758E45DCA2802
```

## 2. Review disposition received

Two independent reviews of the actual C1 package both returned:

```text
GO WITH BOUNDED CONTRACT CORRECTIONS
```

They agreed that C1 resolved the exact-source/behavior split, typed-source
continuity, consuming transition, shared EffectAudit kernel, version-neutral
equivalence gate, atomic production switch, and narrow next authorization.

They identified one remaining identity-layer contradiction: disconnected local
records cannot remain stable if every local record embeds the aggregate
behavior-authority identity as a canonical parent seed. They also identified a
sentence that accidentally described a forward witness dependency as
forbidden.

## 3. Aggregate envelope and local identities

C2 freezes `EffectAuditOperationalBehaviorAuthorityV3` as an aggregate owning
behavior envelope. At each applicable stage it owns:

```text
complete behavior witness;
frozen operational schema/profile authority;
canonical local behavior slices;
completed local operational records;
dependency and condensation authority.
```

Its aggregate identity is not a canonical parent seed for every local SCC,
equation, control, endpoint, or completed-component identity.

Local identity authority is projected through conceptual local slices:

```text
DefinitionBehaviorSliceV3
CallableSccBehaviorSliceV3
ControlOccurrenceBehaviorSliceV3
EndpointOccurrenceBehaviorSliceV3
```

The exact records remain for I3-A/I3-B contracts. The umbrella now requires
every slice to be a complete, behavior-pure, schema/profile-bound canonical
projection independently reconstructible from the complete behavior witness.
Slices exclude exact-source authority, the complete behavior-witness identity,
the aggregate operational-envelope identity, and final stage/program identities
as canonical parent seeds.

Local operational records derive from their exact local slice, frozen
schema/profile authority, and existing local semantic inputs. Aggregate
operational authority derives from the complete witness, ordered slice
identities, ordered completed local identities, and dependency/condensation
authority. There is no aggregate-to-local identity cycle.

## 4. Affected behavior closure

C2 defines:

```text
AffectedBehaviorClosure(change)
    = every local behavior slice whose canonical content changes
      + every operational record whose frozen identity directly or transitively
        depends on a changed slice
```

A source-body-stable component can still be affected through a semantic
dependency. A disconnected component outside the dependency closure must not
churn merely because the aggregate behavior identity changed.

Concrete and open call relations are owned by their source SCC/component slice.
A non-cycling `A -> B` change that leaves B's SCC membership and semantic
dependency authority unchanged affects A, condensation, and aggregate authority
without changing B only because an incoming index changed. Cycle creation, SCC
partition changes, or genuine dependency changes expand the affected closure.

## 5. Corrected dependency wording

The construction direction is now stated positively:

```text
successful semantic source
    -> exact-source and behavior witnesses
    -> source/behavior binding
    -> owning artifact
```

The semantic source's own canonical bytes exclude all downstream witness,
binding, outer-artifact, readiness, reconstruction, and V4-report identities.
No reverse canonical dependency from downstream authority may enter those
source bytes.

## 6. Added umbrella crucibles

C2 requires future implementation tests for:

1. disconnected SCC stability under a behavior mutation confined to one SCC;
2. exact-source-only mutation with unchanged local slices and operational
   records;
3. source-owned cross-component edges, with distinct non-cycling and SCC-
   partition-changing cases;
4. rejection of a reminted local record contaminated by the complete behavior-
   witness or aggregate operational-authority identity;
5. independent rejection of missing, added, duplicate, or substituted local-
   slice members, occurrences, internal/external relations, open dependencies,
   and control occurrences.

## 7. Nonblocking later-contract watchpoints

The reviews identified three matters for the narrow implementation contracts,
not another umbrella correction:

```text
I3-A
    avoid inconsistent duplicate copies of exact-source witness authority in
    source-binding records;

I2-P-A / I3-A
    freeze consuming failure ownership as validation-before-move or return of
    the original artifact with a structured error;

I3-D
    define final semantic disposition as version-neutral EffectAudit policy/
    applicability semantics, not a manifest or version-specific record ID.
```

## 8. Files in this correction

```text
docs/compiler/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md
docs/audits/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER_REVIEW_INPUT.md
docs/audits/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER_C2.md
docs/compiler/USAGE_LINEARITY_CM_HANDOFF_IMPLEMENTATION.md
docs/audits/LANGUAGE_COMPILER_CONFORMANCE_MATRIX.tsv
```

No Rust source, tests, manifests, typestates, production topology, EffectAudit
semantics, UsageLinearity, target, or backend authority changes in C2.

## 9. Requested final disposition

```text
GO
    freeze the corrected umbrella and authorize I2-P-A contract drafting only

GO WITH BOUNDED CONTRACT CORRECTIONS
    amend documentation only; do not add Rust

STOP
    identify a concrete remaining identity, ownership, equivalence, atomicity,
    resource, or authority contradiction
```

Current authority remains:

```text
UL-CM-I2B-D-R3:                  APPROVED / FROZEN
I2-P / I3-CUTOVER architecture:  APPROVED
I2-P / I3-CUTOVER C2 contract:   APPROVED / FROZEN
Production CallableTopology:     V4
Production EffectAudit:          V4-bound
Next authorized work:            I2-P-A CONTRACT REVIEW
I2-P-A Rust implementation:      NOT AUTHORIZED
Production V5 publication:       NOT AUTHORIZED
EffectAudit V5 migration:        NOT AUTHORIZED
UsageLinearity:                   NOT IMPLEMENTED
Target/backend phases:            SEALED
```
