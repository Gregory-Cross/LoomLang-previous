# UL-CM-I2B-A: Private Origin-Aware Candidate Replay

Status: bounded private prerequisite implemented at
`c0e0b964e1447cb7cd91540cdc06c6eeb576df60` and authority-separated by the
verification gate at `77f4c0d51390796169aebcccfd328debc27714e9`, with occurrence-proven
origin authority corrected at `7c480daac3700415f84df3e6ab336066b81aad21`. This checkpoint does
not authorize general UL-CM-I2, CallableTopology V5 publication, EffectAudit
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
including static-definition references. Each such closed candidate retains
only the exact `Construction` subjects that made it reach the occurrence. The
candidate arm already records its produced definition; that identity does not
also prove a `DirectDefinition` flow origin. A `DirectDefinition` origin may be
present only when an exact direct-definition producer reaches that occurrence.
Initial callable parameters and callable results without an exact
returned-origin contract remain `Open`. No global scan by helper `DefId` is
permitted.

Each closed candidate arm retains a canonical ordered set of origins. Multiple
construction occurrences that produce the same helper remain distinct. A
static definition reference remains its exact construction/reference identity
instead of collapsing to `DirectDefinition`. A recursive-current construction
inherits the complete exact enclosing recursive-construction origin set already
proved by the I1 recursive-current authority and mints no direct origin.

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
+ canonical V5 candidate-arm ordinal derived after ordering candidates by
  stable I2A/V5 owner-definition bytes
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

The complete origin-aware invocation records and replay root are sealed before
V4 candidate knowledge is consulted. Only afterward may origin erasure
reproduce for every traversal occurrence:

```text
candidate definition
+ canonical dense arm ordinal
```

exactly as published by V4. A missing occurrence, open/closed disagreement,
candidate mismatch, order mismatch, or ordinal mismatch rejects with
`V4ProjectionMismatch`. V4 candidate ordinals and V2 canonical definition
bytes are never seeds for V5 occurrence, origin-set, invocation, or root
identity.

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
U / D -> {Construction(C0 -> D)}
V / D -> {Construction(C1 -> D)}
W / D -> {Construction(C0 -> D), Construction(C1 -> D)}
```

The test proves that W contains the same exact C0 and C1 identities observed at
U and V. Substituting the global union at U or removing one origin at W fails
independent reconstruction. Adding a synthetic `DirectDefinition(D)` at the
construction-only U occurrence also fails independent reconstruction even
though the original and tampered sets both erase to the same V4 candidate D.
This proves that V4 erasure cannot validate richer origin completeness.
Perturbing MonoCat allocation with unrelated nodes leaves all complete
invocation records and replay-root bytes unchanged.

An additional origin-kind matrix proves separately:

```text
construction-only   -> exact Construction(C0)
direct-only         -> exact DirectDefinition(D), given an explicit direct proof
mixed               -> both explicitly supplied exact origins
static reference    -> exact StaticDefinitionReference construction identity
CurrentClosure      -> inherited enclosing recursive-construction identities
no exact origin     -> Open
```

The direct-only and mixed cases exercise the private origin grammar using
explicit test-only proof inputs. They do not expose a new production direct
producer or permit candidate-definition identity to mint provenance.

Changing a V4 candidate ordinal leaves the already-sealed native replay
records and root bytes unchanged, then fails only the terminal V4 projection
check. This executable gate proves the dependency direction is V5 replay to
V4 oracle, never V4 ordinal to V5 identity.

## 8. Next authorized boundary

I2B-A supplies only the occurrence-local provenance substrate. General private
I2B still must derive and independently reconstruct candidate usage
requirements, closed-candidate meets, cross-field well-formedness, and complete
prospective V5 records before any publication cutover is considered.

Production must remain on V4 until V5 publication and EffectAudit predecessor
migration can land atomically.
