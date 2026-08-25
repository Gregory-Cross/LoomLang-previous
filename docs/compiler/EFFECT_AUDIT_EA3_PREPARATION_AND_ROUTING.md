# EffectAudit EA-3P: Preparation, Topology-Bound Bounds, and Full-Structure Routing

Status: frozen implementation contract; production implementation not started

Starting authority: `cbfb3350025490afd21f3750637b9cbc84bcd7d7`

Starting freeze tag: `loom-v0.3.2-ea3b-v2`

## 1. Purpose and boundary

EA-3P is the preparation boundary between the implemented EA-1/EA-2/EA-3B V2
authorities and the two honest EA-3 resolution routes:

```text
Traversal/Iterate-free program
    -> fresh EA-3C resolution
    -> Ea3cReadyOperationalProgram

Program containing Traversal or Iterate
    -> Ea3dPreparedOperationalProgram
    -> future atomic EA-3C + EA-3D resolution
```

EA-3P selects one route only after complete preparation. It does not resolve a
traversal, derive an `Iterate` recurrence, prove termination, or publish
EA-3D-ready authority.

EA-3P owns:

- an exact-artifact preparation session;
- the sealed production EA-1 registry selection;
- topology-bound operational-bound construction;
- complete fresh EA-2 construction;
- fresh EA-3B V2 construction and witness validation;
- complete occurrence-sensitive traversal and `Iterate` inventory;
- independent relational validation of that inventory;
- route selection after the complete scan;
- fresh traversal-free EA-3C invocation; and
- atomic publication of exactly one sealed outcome.

EA-3P does not own callback discovery, call-graph discovery, SCC membership,
traversal substitution, `Iterate` recurrence, endpoint facts, pending-check
discharge, EA-3E, EA-4, usage, representation, ownership, LIR, runtime, or
backend facts.

## 2. Production authority is one owning session

The production entry is conceptually:

```rust
pub struct EffectAuditPreparationSession {
    program: CallableMaterializedMonoCatProgram,
    // private registry, coordinate-domain, bound-staging, and transaction state
}

impl EffectAuditPreparationSession {
    pub fn new(
        program: CallableMaterializedMonoCatProgram,
    ) -> Result<Self, EffectAuditPreparationError>;

    pub fn bounds_builder(
        &mut self,
    ) -> TopologyBoundOperationalBoundsBuilder<'_>;

    pub fn resolve(
        self,
    ) -> Result<Ea3ResolutionOutcome, EffectAuditPreparationError>;
}

pub enum Ea3ResolutionOutcome {
    Complete(Ea3cReadyOperationalProgram),
    RequiresControlResolution(Ea3dPreparedOperationalProgram),
}
```

Exact spelling may differ. The authority properties may not.

The session owns the exact `CallableMaterializedMonoCatProgram`. Bound staging
is internal session state; the builder may borrow that state but cannot create a
freely re-pairable production snapshot. `resolve()` consumes the session and
takes no separately supplied topology, EA-2 structure, EA-3B record, bounds
table, or materialized module.

The implementation may enforce the private coordinate domain with a lifetime,
an unforgeable private capability, or an equivalent move-only construction.
That mechanism is nonsemantic. It must reject a snapshot made for artifact A
when offered to artifact B even if A and B have equal canonical topology bytes.
Complete bytes prove content equality; the session proves the snapshot-local
coordinate domain.

The inseparable production source unit is:

```text
exact CallableMaterializedMonoCatProgram instance
+ exact complete W1-CM-T V4 topology bytes
+ fresh EA-2 structure from that instance and the sealed EA-1 registry
+ fresh EA-3B V2 authority whose witness equals those complete bytes
+ bounds sealed inside that preparation session
```

No production constructor accepts a raw `MonoCatModule`, separately supplied
`CallableTopology`, fingerprint-only witness, raw SCC arrays, raw EA-2 program,
raw resolved program, or raw `ProtocolOperationalBounds`. Private fixture
constructors must be `#[cfg(test)]` and visibly named as unchecked fixture
support.

## 3. EA-1 registry authority

EA-3P does not accept caller-authored primitive operational facts. Production
preparation uses exactly one frozen, versioned primitive registry authority:

```text
SealedPrimitiveOperationalRegistry {
    version identity,
    complete deterministic registry authority,
}
```

The existing exhaustive `EffectAudit::local_facts` match may implement this
registry, but EA-3P must bind a declared version and validate that every current
`PrimitiveId` has exactly one entry. EA-2 is built with that same authority.
Tests may inject a private fixture registry; a general production constructor
may not accept a mutable, partial, or caller-selected table.

Changing the production primitive registry version invalidates and rebuilds
EA-2 and every dependent EA artifact. Registry identity contains no target,
layout, ABI, arena, or physical-runtime fact.

## 4. Topology-bound operational bounds

The session exposes a bounded builder for explicit open-protocol maxima. Every
insertion supplies:

```text
snapshot-local CallableEntrySignatureId
caller's originating complete CanonicalCallableProtocolIdentity
OperationalSummary maximum
```

The builder must, before insertion:

1. resolve the local protocol in the session's exact materialized artifact;
2. obtain its complete canonical protocol identity;
3. compare supplied and resolved complete identity bytes;
4. validate the maximum as canonical, finite compiler data;
5. reject foreign local operational coordinates; and
6. store a sealed record only after all checks succeed.

A configuration keyed only by complete canonical identity may be resolved only
when that identity selects exactly one local protocol in the session. A digest
is an index hint and must be collision-checked against complete bytes.

For one local protocol, duplicate behavior is strict:

```text
first insertion                 -> accept
byte-identical second insertion -> DuplicateOperationalBound
different second insertion      -> ConflictingOperationalBound
```

Identical duplicates are not silently coalesced. This exposes accidental
configuration layering and keeps one originating declaration per bound.

Imported records enter only through the same checked insertion path and must
carry their complete originating protocol identity. Deserialization or a raw
table cannot mint topology-bound authority.

### 4.1 Missing bounds remain absence

Missing explicit bounds retain maximal conservative unknown semantics, but do
not synthesize a bound record or `TopologyBoundOperationalBoundId`:

```rust
enum ResolvedOpenProtocolAuthority {
    ExplicitBound(TopologyBoundOperationalBoundId),
    MaximalUnknown {
        protocol: CanonicalCallableProtocolIdentity,
    },
}
```

Pending checks may reference an explicit record only. Maximal unknown retains
the exact protocol identity and occurrence relation without pretending a bound
was declared.

### 4.2 Operational-maximum coordinate firewall

An operational maximum may contain semantic effect, failure/totality, and
resource authority. It may not contain or derive authority from:

- a definition-summary ID;
- an equation-set ID;
- a recursive-member ordinal;
- a resolved-expression ID;
- a local SCC ID or unchecked SCC fingerprint;
- a target, layout, ABI, representation, ownership, LIR, or runtime identity;
- a raw pointer or process-local identity.

If recursive behavior cannot be expressed without foreign coordinates, use
maximal unknown. Topology binding prevents cross-artifact substitution; it is
not EA-4 proof provenance and does not discharge a pending obligation.

The existing `ProtocolOperationalBounds` may remain fixture/legacy data, but
its public `new`/`insert` route is not production authority. It cannot be
wrapped after construction and relabeled topology-bound.

## 5. Fresh subordinate authorities

`resolve()` performs these stages in one private transaction:

1. validate the owned materialized artifact and complete V4 topology;
2. seal the production EA-1 registry version;
3. finalize the session-owned bounds snapshot;
4. build the complete EA-2 `StructuralOperationalProgram`;
5. build EA-3B `CanonicalSccOperationalAuthorityV2` from the same program;
6. compare the EA-3B exact topology witness to complete V4 bytes;
7. scan every reachable EA-2 structural occurrence;
8. reconstruct and validate the complete control inventory;
9. select one route; and
10. publish only after the selected result validates completely.

The coordinator does not accept prebuilt subordinate artifacts. It may reuse
private pure helpers, but it may not trust caller-supplied records or repair
W1-CM/EA-3B authority.

## 6. Complete control inventory

The scan visits every reachable definition and every structural occurrence.
It never routes by catching the first `TraversalResolutionDeferred` or
`IterateResolutionDeferred`, by testing a node ID, or by inspecting W1
traversal records alone.

The occurrence-sensitive inventory has two distinct record kinds.

### 6.1 Traversal occurrence

Each traversal entry retains:

- owner definition;
- exact EA-2 structural occurrence path;
- traversal kind (`OptionMap` or `VectorMap`);
- exact stored callback-component path;
- local and complete canonical callable protocol identity;
- W1-CM traversal-site relation;
- candidate knowledge and every dense global arm ordinal; and
- owning/member relation to EA-3B V2 internal, external, or open authority.

The current callback path `[0]` is validated as current-profile authority. The
coordinator consumes it from W1-CM/EA-3B records; it does not invent `[0]` as a
second source of truth.

Closed traversal cardinality is exact. For closed candidates `C`:

```text
internal arms union external arms = exactly C
internal arms intersection external arms = empty
global arm ordinals                = dense 0..|C|
kind/path/protocol/target relation = exact
open dependency count             = 0
```

For an open traversal:

```text
internal traversal-arm count = 0
external traversal-arm count = 0
typed open dependency count  = 1
kind/path/protocol relation   = exact
```

### 6.2 Iterate occurrence

Each `Iterate` entry retains:

- owner definition;
- exact EA-2 structural occurrence path;
- W1-CM `CallableIteration` site;
- exact local loop node and step coordinate;
- exact capture-component count; and
- the complete EA-2 structural step expression.

One shared `CatIterate` node at two structural paths creates two inventory
entries. The entries may share the W1 site and step coordinate but remain
distinct occurrences.

`Iterate` itself does not require a fabricated EA-3B dependency kind. Calls and
traversals inside its step already participate in ordinary EA-3B authority.
The inventory validates the loop occurrence against W1-CM iteration authority,
not against an invented SCC control edge.

### 6.3 Independent relational validation

Before route selection, independently reconstruct and compare:

- all EA-2 traversal occurrences against W1-CM traversal records;
- all EA-2 `Iterate` occurrences against expansions of W1-CM iteration sites;
- each closed traversal's exact internal/external EA-3B arm partition;
- each open traversal's one typed EA-3B open dependency;
- owner, occurrence path, callback path, kind, protocol, arm, target, SCC, and
  member relations; and
- each `Iterate` step coordinate and capture-component count.

Reject missing, extra, duplicate, mismatched, or noncanonical records. An
authority disagreement is an error; EA-3P never edits W1-CM V4 or EA-3B V2.

## 7. Route A: no traversal and no Iterate

Only an empty complete control inventory authorizes Route A. The coordinator
then invokes a private/refactored EA-3C entry using the already built EA-2,
EA-3B V2, exact source domain, sealed EA-1 authority, and exact session-owned
bounds snapshot.

EA-3C rebuilds all definitions, finite equations, summaries, direct dependency
manifests, may-failure indexes, readiness authority, and pending checks. It
does not reuse old EA-3B V1 records, old summaries/equations, old pending
records, or coincidentally equal arena IDs.

The resulting `Ea3cReadyOperationalProgram` must privately retain or be
inseparably wrapped with the exact source coordinate domain and bounds snapshot
needed by later validation. It is published only after all EA-3C-R1 invariants
pass. Its non-control semantics remain equivalent to corrected EA-3C-R1;
canonical bytes may change because EA-3B V2 is new authority.

The current raw production entry
`RecursiveCallableResolution::resolve(program, &ProtocolOperationalBounds)`
must be demoted to a private helper or explicit fixture-only API during EA-3P
implementation.

## 8. Route B: traversal or Iterate present

Any nonempty complete control inventory authorizes only:

```text
Ea3dPreparedOperationalProgram
```

Its private construction binds:

- the owned exact `CallableMaterializedMonoCatProgram` coordinate domain;
- complete W1-CM-T V4 topology bytes;
- sealed EA-1 registry authority;
- complete fresh EA-2 structure;
- complete validated control inventory;
- fresh EA-3B V2 authority and exact topology witness; and
- the same sealed session-owned bounds snapshot.

Route B performs zero EA-3C resolution work. The coordinator completes the
scan before any EA-3C invocation and, when control exists, never invokes EA-3C.
It creates no acyclic summaries, partial SCC equations, preliminary
may-failure index, readiness marker, or stale pending check.

The prepared artifact makes no claim that traversal behavior, `Iterate`
recurrence, termination, endpoint facts, recursive equations, EA-3C readiness,
pending discharge, or EA-3D readiness exists.

## 9. Pending operational-bound checks

Pending records are current-artifact relational obligations, not stable
cross-generation identities.

```text
unchanged artifact/pass-through
    -> retain and revalidate exact records

rebuilt W1-CM/EA authority
    -> reconstruct complete records from current bounds, summaries,
       equation/member authority, and invocation/control occurrences
```

Never copy or translate an old pending record by numeric coordinate. Fresh
EA-3C output creates checks only after every current-artifact referent exists:

```text
candidate summary
+ exact explicit topology-bound record
+ current equation set
+ current entry member
+ originating invocation/control occurrence
```

Maximal unknown has no synthetic bound ID and therefore cannot appear as an
explicit-bound referent. The control-bearing prepared route carries the
authority required for the future combined transaction to create fresh checks;
it carries no partially generated list. EA-4 alone discharges obligations and
owns final proof provenance.

## 10. Transactionality and budgets

Preparation is fail-closed and atomic. Independent checked ceilings cover:

- explicit bound records;
- bound-builder work and canonical identity bytes;
- complete EA-2 occurrences;
- traversal and `Iterate` inventory entries;
- EA-2/W1/EA-3B relational comparison work;
- copied witness/canonical bytes;
- route-selection work; and
- transaction aggregate work.

Every count/addition uses checked arithmetic. Limits are compiler-analysis
limits, not `LoomStatus` or program-visible operational behavior. Sharing
immutable topology bytes rather than cloning them is permitted and
nonsemantic.

On any error, no bounds snapshot, EA-2 structure, EA-3B authority, partial
inventory, partial EA-3C artifact, or EA-3D-prepared artifact escapes. Fault
injection after every stage must demonstrate this property.

## 11. Structured diagnostics

The implementation must distinguish at least:

- `TopologyWitnessMismatch`;
- `PreparationCoordinateDomainMismatch`;
- `PrimitiveRegistryAuthorityMismatch`;
- `TopologyBoundProtocolIdentityMismatch`;
- `MissingTopologyProtocol`;
- `AmbiguousCanonicalProtocolIdentity`;
- `BareProtocolIdNotProductionAuthority`;
- `RawOperationalBoundsNotProductionAuthority`;
- `DuplicateOperationalBound`;
- `ConflictingOperationalBound`;
- `MalformedOperationalMaximum`;
- `ForeignOperationalCoordinate`;
- `Ea2TopologyMismatch`;
- `Ea3bTopologyMismatch`;
- `MissingControlOccurrence` and `ExtraControlOccurrence`;
- `TraversalKindMismatch`;
- `CallbackComponentPathMismatch`;
- `CandidateArmRelationMismatch`;
- `SccMemberRelationMismatch`;
- `TraversalCardinalityMismatch`;
- `MissingIterationAuthority` and `ExtraIterationAuthority`;
- `IterateStepMismatch`;
- `IterateCaptureCountMismatch`;
- `InvalidResolutionRoute`;
- `PreparationBudgetExceeded`; and
- `PartialPreparationPublicationAttempted`.

Exact enum spelling may differ, but these failure classes must remain
programmatically distinguishable.

## 12. Required implementation crucibles

1. Empty program routes to `Complete`.
2. Direct-call-only program routes to `Complete`.
3. Recursive traversal-free program routes to `Complete` with fresh correct
   equations.
4. `OptionMap` routes to `RequiresControlResolution`.
5. `VectorMap` routes to `RequiresControlResolution`.
6. `Iterate` routes to `RequiresControlResolution`.
7. Traversal plus `Iterate` produces one prepared artifact containing all
   occurrences.
8. A control occurrence in the last reachable definition cannot route early.
9. Two occurrences of one shared traversal node remain distinct.
10. One shared `CatIterate` node at two paths produces two entries.
11. Exact traversal callback path is retained.
12. Exact `Iterate` step and capture-component count are retained.
13. Wrong, missing, or extra traversal record is rejected independently.
14. Wrong, missing, or extra iteration record is rejected independently.
15. Wrong traversal kind or callback path is rejected.
16. Wrong candidate arm, target, SCC, or member relation is rejected.
17. Closed traversal partitions cover all-internal, all-external, and both
    two-arm mixed orders.
18. Open `OptionMap` has zero concrete arms and one typed open dependency.
19. Open `VectorMap` has zero concrete arms and one typed open dependency.
20. `Iterate` with a call-free step needs no fabricated EA-3B control edge.
21. EA-3B authority from artifact A is rejected by artifact B.
22. Equal fingerprints with unequal topology bytes are rejected.
23. Equivalent topology bytes in independent arenas still cannot cross the
    session coordinate domain.
24. A bounds snapshot from artifact A cannot enter artifact B's session.
25. Equal local protocol IDs with unequal canonical identities are rejected.
26. Bare local protocol insertion is rejected at production authority.
27. Raw `ProtocolOperationalBounds` is rejected at production authority.
28. Canonical-identity-only lookup succeeds only for one unique local protocol.
29. Missing bound remains maximal unknown with no synthetic bound ID.
30. Identical duplicate and conflicting duplicate bounds produce distinct
    diagnostics.
31. Imported bound records pass through complete-identity comparison.
32. Foreign summary, equation, member, expression, or SCC coordinates in a
    maximum are rejected.
33. Route A and Route B retain the exact same sealed bounds snapshot that
    selected them.
34. Route B proves EA-3C non-invocation with a test-only counter or failing
    injected entry.
35. Route B retains no partial equations, summaries, may-failure index, or
    pending records.
36. Old pending records are never copied to rebuilt authority.
37. Route A generates fresh pending records relationally.
38. Complete topology bytes, not a fingerprint alone, authorize pairing.
39. Catch-first-error routing is prohibited by an architecture guard.
40. Every resource limit passes at the limit and fails transactionally at one
    over.
41. Fault injection after bounds, EA-2, EA-3B, scan, comparison, EA-3C, and
    prepared sealing exposes no partial result.
42. Arena/local-ID perturbation cannot authorize cross-artifact substitution.
43. The sealed production primitive registry rejects omission, duplication,
    and version mismatch.
44. The dynamic-dictionary lifecycle firewall remains unchanged.

## 13. Profile assumptions and future revisions

The current profile gives each closed candidate definition one authoritative
callable protocol. EA-3B validates invocation protocol compatibility, so its
closed concrete edge identity need not repeat protocol identity. A future
profile allowing multiple entry protocols for one definition must revise the
edge grammar or prove unique derivability explicitly.

## 14. Explicit deferrals

EA-3P does not add:

- traversal operational substitution;
- `OptionMap` callback execution;
- `VectorMap` allocation, rollback, callback execution, or publication;
- `Iterate` recurrence or termination proof;
- endpoint/nonreturning authority;
- `Ea3dReadyOperationalProgram`;
- EA-3E or EA-4;
- UsageLinearityAudit;
- target signing, optimization, representation, ownership, LIR, runtime, or
  backend work.

## 15. Exit gate

The EA-3P implementation may begin only after adversarial review freezes this
contract. Implementation is complete only when it enforces exact session-owned
pairing, sealed EA-1 authority, topology-bound bounds, complete EA-2 scanning,
independent traversal/`Iterate` validation, honest route selection, fresh
control-free EA-3C construction, sealed control-bearing preparation, current-
artifact pending policy, transactional limits, diagnostics, and all required
crucibles.

This document freezes the contract only. It creates no production proof type
and authorizes no downstream phase.
