# UL-CM-I2B-B Declaration-Role Verification

Status: bounded verification gate complete. Code authority: `7439d04`.

## Question closed

An ordinary invocation's protocol-use declaration is singular authority. Its
candidate-origin declarations are plural provenance. I2B-B now represents
these separately:

```text
protocol_use_declaration
candidate_origin_declarations[]
```

A closed ordinary invocation records `PendingClosedMeetDeclaration`. No exact
candidate declaration is selected until the later authorized closed-meet
slice. An open invocation records `OpenAdmissionRequired`.

## Controlled proof

The focused crucible constructs one semantic protocol shared by two exact
Curry construction origins. The declarations and requirements remain distinct
by complete canonical bytes even though their semantic protocol and all other
requirement fields agree. Duplicate, dropped, cross-substituted, and
content-only selection variants reject. Renumbering the local protocol ID does
not change stable V5 replay, requirement, or root bytes.

A second fixture gives V4 and V5 deliberately opposite candidate orders. Each
sequence validates under its own authority. Native V5 records seal before the
terminal V4 adapter runs; changing V4 leaves native V5 bytes unchanged and
only the adapter rejects, while changing V5 fails independent reconstruction.
The adapter bridges by exact definition to sealed I2A-owner authority, never
by ordinal equality.

## Retained boundary

`TraversalProtocolProjection` is a separate reference record and mints no
candidate usage or lifetime fields. A complete unsupported V1 requirement is
retained as `UnsupportedInV1`; missing, malformed, foreign, or contradictory
authority remains a structured error.

This gate does not derive candidate-definition or protocol meets, publish V5,
migrate EffectAudit, implement UsageLinearity, or reopen target/backend work.
