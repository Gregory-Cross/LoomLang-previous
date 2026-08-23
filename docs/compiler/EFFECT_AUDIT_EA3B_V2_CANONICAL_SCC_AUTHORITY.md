# EffectAudit EA-3B V2: Traversal-Kind-Aware Canonical SCC Authority

Status: implemented Wave-1 checkpoint

Starting authority: `1e14265270e06b9f37f05d4ed3d44c3aa08a71f5`
(`loom-v0.3.2-w1-cm-t-r2`)

## Boundary

EA-3B V2 consumes the frozen W1-CM-T-R2 V4 `CallableTopology`. It does not
traverse `MonoCatNode` bodies, discover candidates, infer call adjacency,
repair candidate order, or recompute W1-CM SCC membership. It canonicalizes
the already-published membership and dependencies and emits a deterministic
callee-first condensation authority.

The sealed output is `CanonicalSccOperationalAuthorityV2`. It retains an
`ExactCallableTopologyWitness` containing the complete V4 source bytes and
their collision-checked fingerprint. Pairing the authority with unequal
source bytes fails even when fingerprints or snapshot-local IDs collide.
There is no V1 constructor or V1-to-V2 runtime upgrade path.

## Members and dependencies

W1-CM SCC members are authoritative as a set. EA-3B sorts that set by complete
`CanonicalDefinitionIdentity` bytes and assigns dense `u32` member ordinals.
W1-CM traversal candidates are authoritative as an ordered dispatch sequence;
EA-3B validates dense source ordinals and strict canonical identity order but
never sorts or renumbers the sequence.

Concrete edge kinds are:

```text
Direct
RecursiveCurrent
ClosedIndirectCandidate
ClosedTraversalCandidate { OptionMap | VectorMap }
```

Open kinds are:

```text
IndirectCall
OptionTraversalCallback
VectorTraversalCallback
```

Each invocation identity retains the structural root-to-node path and the
W1-CM callback-component path. Ordinary calls use an empty callback path;
the current traversal profile validates and retains `[0]`.

Closed protocols are validated against the invocation and target definition
but are not duplicated into concrete-edge identity. Open dependencies encode
the complete canonical protocol identity because no concrete target exists.

For a mixed traversal dispatch, arm density is validated over the union of
internal and external arms before publication. The separately stored arrays
retain original arm ordinals; neither array is required to be independently
dense. Parallel language edges remain distinct. Only the condensation graph
deduplicates identical caller-SCC/callee-SCC pairs.

## Exact V2 canonical grammar

All integers are little-endian. Sequence and byte-string lengths are `u64`.
Member ordinals, source members, target members, and candidate arms are `u32`.
Structural and callback path components are `u16`.

```text
domain = "LOOM\0EFFECT_AUDIT\0CANONICAL_OPERATIONAL_SCC\0"
version = u16(2)
completeness = 0x01 Closed | 0x02 ContainsOpenIndirect

members = u64(count), repeated:
    0x10
    u32(member ordinal)
    bytes(canonical definition identity)

internal = u64(count), repeated:
    0x20
    u32(source member)
    path(structural occurrence)
    path(callback component)
    edge-kind
    optional-arm
    u32(target member)

external = u64(count), repeated:
    0x30
    u32(source member)
    path(structural occurrence)
    path(callback component)
    edge-kind
    optional-arm
    bytes(canonical target definition identity)

open = u64(count), repeated:
    0x40
    u32(source member)
    path(structural occurrence)
    path(callback component)
    open-kind
    bytes(canonical callable protocol identity)

path = u64(component count), repeated u16(component)
bytes = u64(byte count), raw bytes
optional-arm = 0x00 | 0x01 followed by u32(arm)
```

Primary concrete edge tags remain:

```text
0x01 Direct
0x02 RecursiveCurrent
0x03 ClosedIndirectCandidate
0x04 ClosedTraversalCandidate
```

Tag `0x04` is immediately followed by exactly one mandatory traversal-kind
byte:

```text
0x01 OptionMap
0x02 VectorMap
```

Non-traversal edge kinds carry no traversal-kind byte. Open-kind tags are
`0x01` indirect, `0x02` OptionMap, and `0x03` VectorMap. Reserved/malformed
tags have no accepted representation. Four complete golden vectors freeze a
direct edge, closed indirect arm, closed OptionMap arm, and open VectorMap
dependency. V1 and V2 are domain/version distinct.

Canonical SCC bytes exclude condensation rank/order, fingerprints, target SCC
fingerprints, arena IDs, and physical compiler facts. They are therefore a
non-circular tie key for independent ready SCCs.

## Condensation and reconstruction

The condensation graph is rebuilt only from concrete external dependencies.
Its iterative Kahn traversal is stack-safe; ready ties use complete canonical
SCC bytes. A distinct-component cycle is a frozen-authority mismatch and is
rejected rather than merged.

Production construction independently reconstructs V2 authority from the
frozen topology and compares the complete source witness, records, indexes,
bytes, fingerprints, condensation pairs, and resolution order. It never
re-reads a stored V2 record as source authority and never inspects MonoCat
bodies. Any mismatch prevents successor publication.

## Budgets and transaction

Checked ceilings cover SCCs, dependency records, canonical bytes,
condensation pairs, and reconstruction work. Exhaustion is a structured
compiler-analysis error. Assembly and reconstruction remain private; no
partial V2 authority is published.

## Deferred work

EA-3B V2 does not implement the EffectAudit coordinator, topology-bound
operational bounds, traversal behavior, Iterate recurrence, control-bearing
EA-3C regeneration, EA-3D, EA-3E, EA-4, or later compiler phases.
