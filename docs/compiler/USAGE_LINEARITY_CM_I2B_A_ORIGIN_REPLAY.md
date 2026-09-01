# UL-CM-I2B-A: Private Origin-Aware Candidate Replay

Status: bounded private prerequisite implemented at
`c0e0b964e1447cb7cd91540cdc06c6eeb576df60`. This checkpoint does not
authorize general UL-CM-I2, CallableTopology V5 publication, EffectAudit
migration, or UsageLinearity.

## 1. Purpose

Production CallableTopology V4 deliberately retains only the candidate
definition and dense arm ordinal at a callable-flow occurrence. That is enough
for current EffectAudit, but it cannot distinguish:

```text
direct definition D
construction C0 -> helper D
construction C1 -> helper D
```

I2B-A independently replays candidate flow from sealed MonoCat/CM facts and
the frozen I2A/I1 identities. It retains exact construction provenance at each
structural traversal occurrence before comparing an origin-erased projection
with V4.

## 2. Frozen nonauthority boundary

The implementation is private beneath:

```text
src/compiler/callable_materialization/usage_linearity_handoff_v5.rs
src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_origin.rs
```

It is exercised only by the existing test-only private-shadow validator. It
does not alter:

- production `CandidateKnowledgeState`;
- CallableTopology V4 records, bytes, fingerprints, or publication;
- EffectAudit predecessor types or program identities;
- the production pipeline cutoff at `UsageLinearityAuditUnavailable`;
- target, representation, ownership, LIR, or backend authority.

V4 candidate knowledge is never imported as provenance. It is consulted only
after replay for the nonauthority projection comparison.

## 3. Origin grammar

The private grammar distinguishes:

```text
DirectDefinition {
    stable owner-definition identity
}

Construction {
    stable construction identity
    stable produced owner-definition identity
}
```

Current closed CM flows are introduced by exact construction relations,
including static-definition references. Initial callable parameters and
callable results without an exact returned-origin contract remain `Open`.
No global scan by helper `DefId` is permitted.

Each closed candidate arm retains a canonical ordered set of origins. Multiple
construction occurrences that produce the same helper remain distinct. A
recursive-current construction inherits the complete exact origin set already
proved by the I1 recursive-current authority.

## 4. Stable coordinates and identities

The replay defines separate domain-separated identities for:

- callable-flow occurrences;
- candidate origins;
- occurrence-local candidate-origin sets;
- origin-aware traversal invocations;
- the complete private replay root.

An occurrence-arm identity is derived from:

```text
stable owner identity
+ owner-relative structural occurrence path
+ traversal primitive kind
+ callback component path
+ dense candidate arm ordinal
```

Canonical bytes exclude `MonoCatId`, `DefId`, worklist order, physical target
facts, and any future CallableTopology V5 root. Stable digests are indexes
only; existing full-byte collision checks cover every new domain.

## 5. Replay and projection

The replay uses an explicit occurrence worklist and a structural
`OriginFlowTree`. Branch joins union exact origin sets per candidate. A closed
and open join remains open. Call results with no exact returned-origin
authority remain open instead of borrowing the V4 definition set or guessing
an origin.

After all invocation records are finalized, origin erasure must reproduce for
every traversal occurrence:

```text
candidate definition
+ canonical dense arm ordinal
```

exactly as published by V4. A missing occurrence, open/closed disagreement,
candidate mismatch, order mismatch, or ordinal mismatch rejects with
`V4ProjectionMismatch`.

Independent reconstruction reruns the complete replay with reverse worklist
and definition traversal order. It compares the full invocation records,
complete canonical replay payload, and root identity; fingerprint equality is
insufficient.

## 6. Resource and lifecycle bounds

Checked limits cover:

```text
origin-flow coordinates
origin-flow work
origin memberships
origins per candidate
canonical identity bytes, including domain bytes
aggregate origin-replay work
```

All additions are checked before publication. Exact measured limits succeed;
one-below limits fail closed. Construction, replay, independent
reconstruction, and destruction succeed on a 512 KiB thread stack for the
controlled fixture.

## 7. Required crucible

One helper `D` is constructed exactly twice as `C0` and `C1`, then flowed to
three distinct traversal occurrences:

```text
U / D -> {C0}
V / D -> {C1}
W / D -> {C0, C1}
```

The test proves that W contains the same exact C0 and C1 identities observed
at U and V. Substituting the global union at U, removing one origin at W, or
tampering with the V4 arm ordinal fails independent reconstruction or exact
projection validation. Perturbing MonoCat allocation with unrelated nodes
changes local IDs but leaves the complete replay root bytes unchanged.

## 8. Next authorized boundary

I2B-A supplies only the occurrence-local provenance substrate. General private
I2B still must derive and independently reconstruct candidate usage
requirements, closed-candidate meets, cross-field well-formedness, and complete
prospective V5 records before any publication cutover is considered.

Production must remain on V4 until V5 publication and EffectAudit predecessor
migration can land atomically.
