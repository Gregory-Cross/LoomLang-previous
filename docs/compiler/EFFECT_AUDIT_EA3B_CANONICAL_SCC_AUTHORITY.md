# EffectAudit EA-3B: Canonical SCC Authority

> Historical V1 checkpoint. Superseded for W1-CM-T-R2 artifacts by
> `EFFECT_AUDIT_EA3B_V2_CANONICAL_SCC_AUTHORITY.md`. Preserve this body as the
> V1 implementation record; do not use it as current production authority.

Status: implemented Wave-1 checkpoint

Authority: `EFFECT_AUDIT_CONTRACT.md`

Inputs: frozen W1-CM canonical definition/protocol identities, call topology,
structural occurrences, SCC membership, and SCC completeness

## Boundary

EA-3B validates and canonicalizes W1-CM's recursion components. It does not
discover another call graph, expand recursive bodies, construct recursive
member equations, infer termination, resolve traversal control, or publish an
`EffectAuditedMonoCatProgram`.

The immutable output is `CanonicalSccOperationalAuthority`:

```text
OperationalSccId -> CanonicalOperationalSccRecord
DefId -> OperationalSccId                  (snapshot-local query index)
CallableRecursionSccId -> OperationalSccId (snapshot-local query index)
SCC caller -> SCC callee                    (condensation dependency)
callee-first SCC resolution order           (EA-3C input)
```

The whole authority is built privately and published only after canonical
encoding, fingerprint collision checks, membership/completeness validation,
condensation acyclicity, and budget checks succeed.

## W1-CM identity authority

W1-CM now publishes the exact canonical bytes it already derived for each
definition and callable protocol through immutable topology queries. EA-3B
uses those bytes directly. It does not reconstruct identity from display
names, provenance, `DefId`, or physical callable representations.

`CanonicalDefinitionIdentity` and `CanonicalCallableProtocolIdentity` are
bytes-first values. Their private constructors keep W1-CM as the production
authority. `DefId`, `MonoCatId`, `CallableRecursionSccId`, arena insertion
order, target ABI, layout, and ownership plans never enter EA-3B canonical
records.

## Canonical records

Each frozen SCC has exactly one canonical record containing:

- members sorted by canonical definition identity and assigned dense ordinals;
- frozen `CallTopologyCompleteness`;
- one internal edge per structural occurrence and closed candidate arm;
- one external dependency per structural occurrence and closed candidate arm;
- explicit open indirect or traversal dependencies;
- complete versioned canonical bytes;
- a four-lane `OperationalSccFingerprint` index hint.

Intra-SCC targets use member ordinals. External targets use canonical
definition identity. Open dependencies use canonical protocol identity and a
typed kind:

```text
IndirectCall
OptionTraversalCallback
VectorTraversalCallback
```

No fake unknown definition or SCC is created. The current traversal producer
publishes traversal callbacks as open, and EA-3B preserves that exact limit.

Closed candidate arm ordinals are assigned after candidate definitions are
ordered by canonical definition identity. Distinct structural occurrences and
distinct candidate arms remain distinct operational edge records even when
they target the same definition.

## Canonical byte protocol

The manual protocol begins with a domain/version preamble and uses explicit
tags, fixed-width little-endian integers, and `u64-le` lengths. It encodes, in
order:

```text
completeness
members
internal edges
external dependencies
open dependencies
```

Every edge/dependency list is sorted by the complete typed record before
encoding. Fingerprints are recomputed from the complete bytes. Equal digest
with unequal bytes fails closed as `CanonicalSccIdentityCollision`; digest
equality is never semantic equality.

EA-3B identity is structural. It includes external target and open protocol
identity but deliberately does not recursively absorb external operational
summary content. EA-3C/EA-4 must bind resolved external summary/bound digests
through a separate dependency manifest.

## Condensation authority

Every concrete external dependency contributes a caller-SCC to callee-SCC
edge. Parallel language edges remain present in SCC records but deduplicate to
one condensation dependency. Internal edges do not enter the condensation
graph, and open dependencies create no node.

The condensation graph must be acyclic. A cycle between distinct frozen SCCs
is `CondensationCycleDetected`/W1-CM authority mismatch; EA-3B never merges the
components itself.

The published `sink_first_resolution_order` is deterministic and means:

```text
callee SCC precedes every caller SCC that depends on it
```

Canonical SCC bytes break ties between independent ready components. EA-3C
consumes this order.

## Transaction and budgets

EA-3B has independent compiler-analysis ceilings for SCC count, canonical edge
records, canonical bytes, and condensation dependencies. Exhaustion returns
`OperationalSccAuthorityBudgetExceeded`. It is not a Loom status, recoverable
program failure, or operational summary case.

No partially built record table, identity index, or condensation order escapes
any error.

## Successor checkpoints

- EA-3C (implemented): finite recursive member equations, explicit member
  entries, resolved complete direct dependency manifests, all-definition
  may-failure indexes, projection-completeness authority, and a sealed
  EA-3C-ready typestate;
- W1-CM-T (next): occurrence-sensitive traversal callback recovery before SCC
  construction, followed by a rebuild of this authority with exact closed
  traversal kind in every candidate edge;
- EA-3D: traversal/Iterate control resolution only after W1-CM-T and regenerated
  EA-3B authority;
- EA-3E: complete resolved-program validation and compatibility checks;
- EA-4: final canonical operational summaries and sealed EffectAudit output.
