# UL-CM-I2-P / I3-CUTOVER C1 Contract Correction

Status: documentation-only bounded correction complete and ready for renewed
adversarial review. No Rust implementation is authorized.

## 1. Entry authority

```text
e330ae2e28f7c79ee0d11447f7eb4f3ebaae15a7
Freeze private prospective CallableTopology V5 authority

loom-v0.3.2-ul-cm-i2b-d

153872cfe63d703a75f664dc4e3ba2a022da4b6c
Harden private CallableTopology V5 reconstruction

ed36b9709d72d2fae46ef8f71f625ee64305c3a5
Specify atomic CallableTopology V5 and EffectAudit cutover
```

The working tree was clean at `ed36b97` before this correction. The protected
`src/lib.rs` SHA-256 remained:

```text
AE719ADF3F05473EFF7D882D9AAC082C89E8ED2BF91AB3AFE94758E45DCA2802
```

## 2. Review disposition received

The first adversarial review returned:

```text
GO WITH BOUNDED CONTRACT CORRECTIONS
```

It accepted the central cutover architecture and found no frozen-authority
contradiction or need to reopen I2B-D. It required four documentation-level
corrections before any implementation contract could be drafted.

## 3. Corrections applied

### 3.1 Exact-source envelopes and behavior authority

The umbrella now separates:

```text
EffectAuditV5SourceBindingIdentity
    exact source witness
    source/behavior binding

EffectAuditOperationalBehaviorAuthorityV3
    behavior witness
    frozen EffectAudit operational schemas and profiles
```

Every EA stage owns or inherits both layers. Outer stage and final program
identities may bind the exact source. Operational SCC, equation, control,
endpoint, and completed-behavior identities derive only from the behavior
authority and their pre-existing semantic inputs.

The contract now gives an explicit acyclic construction graph. The successful
Eligible V5 semantic source excludes its witnesses, binding, readiness,
reconstruction, and V4 correspondence. Witnesses and binding are constructed
only after that semantic source seals. The exact witness and behavior witness
are independent projections of the sealed source; neither derives from the
other. Their two identities then construct the source/behavior binding, and the
outer artifact owns the sealed source, both witnesses, and that binding.

### 3.2 Complete typed-source continuity

The callable-materialized artifact, each EA stage, and the final
EffectAudited artifact retain the same complete typed V5 source authority.
Exact witnesses are identity commitments, not a replacement query surface and
not an instruction to reconstruct source tables from canonical bytes.

The V5 adapter is consuming. It moves the sole owning source artifact through a
pass-private transition; internal validation may borrow, but the public phase
does not offer a borrow-or-consume choice. Future UsageLinearity receives the
retained typed source rather than detached witness tables.

### 3.3 Version-neutral operational comparison

The contract now defines
`EffectAuditOperationalEquivalenceProjectionV1`. It normalizes definitions,
call relations, SCC authority, effects, failures, resources, totality,
recursive/control equations, may-failure knowledge, endpoint facts, and final
semantic dispositions.

It excludes versioned source witnesses, stage envelopes, schema wrappers,
evidence/final-program identities, arena and numeric equation identifiers,
resource counters, and the report. Migration success compares complete
canonical projection bytes; it never compares deliberately version-distinct
final EffectAudit identities.

Required crucibles now independently perturb failure, totality, control, and
endpoint semantics, and separately prove source-only invariance and report-
remint independence.

### 3.4 Narrow next authority

The umbrella no longer authorizes I2-P-A implementation. A favorable review
authorizes only:

```text
UL-CM-I2-P-A CONTRACT ONLY
```

That contract must freeze exact domain separators, tags, field/section order,
the complete behavior owner universe, canonical ordering, self-exclusions,
behavior-pure nested identities, source/behavior binding grammar, numeric
budgets, failure boundaries, bounded-stack lifecycle, and the private consuming
transition surface before Rust begins.

## 4. Additional semantic clarifications

The behavior vertex universe includes every callable owner, including isolated
definitions. It is not inferred from edges alone.

Every stable identity embedded in the behavior witness must be transitively
behavior-pure. A nested owner or occurrence identity cannot conceal usage,
origin, capture, declaration/rule producer, eligibility, evidence, or other
exact-source-only authority.

Identity invariance examples now quantify over two complete, valid, successful
Eligible sources. A behavior mutation changes aggregate behavior/operational
authority and every affected component. Disconnected unaffected components may
remain stable.

The migration has one EffectAudit semantic kernel, a private/test V4 regression
adapter, and a V5 production adapter after cutover. Duplicated semantic rule
implementations and a production-selectable generic predecessor are forbidden.

## 5. Files in this correction

```text
docs/compiler/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md
docs/audits/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER_REVIEW_INPUT.md
docs/audits/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER_C1.md
docs/compiler/USAGE_LINEARITY_CM_HANDOFF_IMPLEMENTATION.md
docs/audits/LANGUAGE_COMPILER_CONFORMANCE_MATRIX.tsv
```

No Rust source, test fixture, manifest, production typestate, or canonical
identity implementation changes in C1.

## 6. Requested renewed disposition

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
Production CallableTopology:     V4
Production EffectAudit:          V4-bound
Next authorized work:            I2-P-A CONTRACT ONLY
I2-P-A Rust implementation:      NOT AUTHORIZED
Production V5 publication:       NOT AUTHORIZED
EffectAudit V5 migration:        NOT AUTHORIZED
UsageLinearity:                   NOT IMPLEMENTED
Target/backend phases:            SEALED
```
