# EA-3P Preparation Contract Review Input

Status: archived EA-3P-C2 review input; bounded EA-3P-A and EA-3P-B implemented; EA-3P-C pending

Initial contract authority: `9421f889e126a1c36f0312b8e0022e04ab27eeb5`

Final contract authority: `8b24722d997c0a88773f07fd90d3524049e04d37`

EA-3P-A implementation: `7f647c1`, `3c3d50c`

EA-3P-A conformance: `4248b52`

EA-3P-B implementation: `e36ca13`, `8a6ca75`

Implemented upstream authority: `cbfb3350025490afd21f3750637b9cbc84bcd7d7`

Freeze tag: `loom-v0.3.2-ea3p-contract-c2`

Normative contract:
`docs/compiler/EFFECT_AUDIT_EA3_PREPARATION_AND_ROUTING.md`

This file preserves the frozen C2 review question and historical preimplementation
source seam below. Current EA-3P-B implementation evidence is recorded in
`docs/audits/EFFECT_AUDIT_EA3P_B.md`; the frozen normative body was not reopened.

## Review question

Does the corrected EA-3P boundary make exact-artifact preparation,
local-plus-canonical protocol authority, provenance-bearing V1 operational
contracts, complete control discovery, and route selection unforgeable without
starting traversal or `Iterate` resolution?

The requested review should look for authority substitution, partial
publication, stale local coordinates, incomplete occurrence scanning, false
bound provenance, and any route that invokes EA-3C before the full control
inventory is known.

## Frozen upstream authority

| Authority | Status | Production source |
| --- | --- | --- |
| Callable-materialized typestate | Implemented/frozen | `src/compiler/mono_cat_phase.rs:188` |
| W1-CM-T V4 complete topology | Implemented/frozen | `src/pcg/callable_topology.rs:245`; `src/compiler/callable_materialization.rs` |
| EA-1 exhaustive primitive and node-local facts | Implemented | `src/compiler/effect_audit.rs:181`, `:188`; `src/compiler/effect_structure.rs:275` |
| EA-2 occurrence structure | Implemented | `src/compiler/effect_structure.rs:153`, `:206`, `:209` |
| EA-3B V2 source-bound SCC authority | Implemented/frozen | `src/compiler/effect_scc.rs:198`, `:204`, `:219`, `:271`, `:294` |
| Corrected traversal-free EA-3C | Implemented, production entry requires repair | `src/compiler/effect_resolution.rs:294`, `:312`, `:543`, `:562` |

EA-3P consumes these authorities. It does not change W1-CM V4 candidate sets,
call edges, SCC membership, topology bytes, or EA-3B V2 records.

## Current source seam

The current implementation exposes this raw bound authority:

```rust
pub struct ProtocolOperationalBound {
    pub protocol: CallableEntrySignatureId,
    pub maximum: OperationalSummary,
}

pub struct ProtocolOperationalBounds { /* local-ID indexes */ }

impl ProtocolOperationalBounds {
    pub fn new() -> Self;
    pub fn insert(
        &mut self,
        bound: ProtocolOperationalBound,
    ) -> Result<ProtocolOperationalBoundId, CallableResolutionError>;
}
```

Source: `src/compiler/effect_resolution.rs:52-100`.

It is keyed by a snapshot-local protocol ID and carries no originating complete
canonical protocol identity or exact-artifact coordinate-domain witness.

The current production resolver is:

```rust
pub fn resolve(
    program: &CallableMaterializedMonoCatProgram,
    bounds: &ProtocolOperationalBounds,
) -> Result<Ea3cReadyOperationalProgram, CallableResolutionError>;
```

Source: `src/compiler/effect_resolution.rs:561-590`.

That entry independently calls `StructuralEffectAudit::build(program)` and
`CanonicalSccOperationalAuthority::build(program)`, then begins resolution.
Traversal and `Iterate` return the first deferred error at
`src/compiler/effect_resolution.rs:1426-1434`. Catching that error therefore
cannot prove a complete control inventory.

The current comparison helper at
`src/compiler/effect_resolution.rs:2266-2303` supplies the bounded V1 evidence:
effect, ordered-failure, and resource expressions accept `UnknownOrdered` or
require exact equality; totality uses the conservative
`ProvenTotal < StatusPartial < GeneralRecursive < Unknown` acceptance order.
C1 freezes that narrow rule and does not infer a richer lattice.

EA-1 local meaning is broader than primitive facts. `EffectAudit::local_facts`
also assigns intrinsic facts and `OperationalComposition` dispositions to
composition, branching, calls, callable construction, ownership bookkeeping,
traversal, `Iterate`, and evidence rejection. EA-2 copies that local authority
at every occurrence and validates it against structural shape. C2 therefore
binds the complete node-rule profile as well as the primitive registry.

## Implemented source authority worth preserving

`CallableTopology` already exposes complete canonical topology bytes and
complete canonical protocol identities:

```text
callable_topology.canonical_bytes()
callable_topology.fingerprint()
callable_topology.canonical_protocol_identity(local_protocol)
callable_topology.traversal_invocations()
callable_topology.iterations()
callable_topology.structural_occurrences()
```

`CanonicalSccOperationalAuthorityV2` already stores an
`ExactCallableTopologyWitness`, compares complete source bytes in
`validate_source`, and independently reconstructs in `validate_against`.

EA-2 already retains occurrence-sensitive paths, symbolic traversal records,
and explicit `Iterate` step expressions. The preparation contract composes and
validates these existing facts; it must not discover replacements.

## Proposed sealed surface

The intended public authority shape is:

```rust
pub struct EffectAuditPreparationSession {
    program: CallableMaterializedMonoCatProgram,
    // all remaining fields private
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

The builder writes only session-owned staging state. There is no public API
that accepts a detached bounds snapshot plus another program. `resolve()`
accepts no raw subordinate artifact.

The session is non-`Clone`, non-`Copy`, and nonserializable as authority. The
builder cannot outlive its session, detach staging, or finalize independently.
Bound IDs are opaque session-local handles accepted only with their owning
snapshot. The private coordinate-domain capability moves into one output and
is excluded from canonical identity.

The exact Rust mechanism for the session-local coordinate domain is open and
nonsemantic. Acceptable mechanisms include a builder lifetime or private
move-only capability. Raw pointers, pointer identity, random values used as
semantic identity, serialized bytes, local integers, or caller-provided tokens
are not acceptable.

## Exact authority pairing model

```text
EffectAuditPreparationSession owns program instance
    |
    +-- reads complete V4 topology bytes
    +-- resolves local + complete protocol identities during bound insertion
    +-- obtains sealed complete EA-1 local-semantics authority
    +-- binds bound profile, summary schema, and claim-origin schema
    +-- builds complete EA-2
    +-- builds EA-3B V2
    +-- checks EA-3B complete source witness
    +-- reconstructs complete control inventory
    +-- validates traversal and Iterate relations separately
    +-- chooses exactly one route
```

Two independent artifacts may have equal canonical topology content while
their local `DefId`, `MonoCatId`, protocol, iteration, and SCC coordinates
belong to different domains. Complete-byte equality is necessary for semantic
content equality; session ownership is necessary for local-coordinate pairing.

## Protocol and contract-binding model

One exact protocol reference is:

```rust
TopologyBoundProtocolRef {
    local: CallableEntrySignatureId,
    canonical: CanonicalCallableProtocolIdentity,
}
```

Both fields remain authoritative. Equal canonical bytes do not merge distinct
local protocol declarations.

One insertion is:

```text
(TopologyBoundProtocolRef, claimed contract, stable claim origin)
    -> resolve local protocol inside owned program
    -> compare complete identity bytes
    -> validate OperationalBoundProfileV1 and summary schema
    -> validate origin presence, version, encoding, and protocol relation
    -> validate claimed-contract coordinate firewall
    -> reject duplicate/conflict
    -> seal in session
```

Strict duplicate policy:

| Case | Result |
| --- | --- |
| First insertion | accepted |
| Same protocol, equal contract | `DuplicateOperationalBound` |
| Same protocol, unequal contract or origin | `ConflictingOperationalBound` |

A missing bound remains an explicit `MaximalUnknown` resolution state and does
not allocate a fake bound ID. It retains the exact local-plus-canonical
protocol reference. This matters because only declared records may be
referenced by later pending obligations.

Claimed contracts contain semantic effect/failure/resource authority only.
They reject summary, equation, resolved-expression, member, local SCC,
target/layout/ABI, and physical-runtime coordinates.

### Frozen comparison profile

`OperationalBoundProfileV1` is `ExactOrMaximalUnknown`:

```text
effects, ordered failures, resources:
    claimed UnknownOrdered accepts any actual expression
    otherwise complete canonical equality is required

totality:
    Unknown accepts all
    ProvenTotal accepts ProvenTotal
    StatusPartial accepts ProvenTotal or StatusPartial
    GeneralRecursive accepts ProvenTotal, StatusPartial, or GeneralRecursive
```

Failure expression and totality remain independent. No general subsumption
lattice, set inclusion, heuristic weakening, or cost meaning is claimed.

### Claim provenance and snapshot interpretation

Every explicit production record carries a versioned canonical
`OperationalBoundClaimOrigin` that survives into EA-4. EA-3P validates its
presence, shape, schema, protocol relation, and session binding but does not
prove it. An attempted production insertion with missing or invalid provenance
is a structured error. It stores nothing and never silently becomes maximal
unknown. Maximal unknown arises only when no explicit insertion was attempted.

The stable claim-origin identity excludes artifact-local protocol, definition,
node, SCC/member, session, pointer, and process identities. Session binding is
a separately validated relation to the current `TopologyBoundProtocolRef`.

The sealed snapshot binds the exact coordinate domain, complete paired EA-1
local-semantics identity, V1 profile identity, operational-summary schema
identity, claim-origin schema identity, and explicit records. Imported records
must match every authority by complete bytes where bytes are authoritative.

## Complete EA-1 local-semantics model

Current EA-1 is an exhaustive match in `EffectAudit::local_facts`; it is not a
caller-provided table. EA-3P formalizes that behavior as one paired authority:

```text
SealedEa1LocalOperationalSemanticsAuthority
    = complete PrimitiveId registry identity
    + exhaustive MonoCatNode local-semantics profile identity
```

The node profile binds intrinsic facts, `OperationalComposition`, evidence
rejection, callable construction, `RcInc`/`Drop` bookkeeping, traversal,
`Iterate`, and node-dependent parameter interpretation for every current node
kind. Both identities contain explicit versions, complete canonical bytes, and
collision-checked fingerprints. A version label or digest alone is not enough.

This is fixed compiler meaning, not caller configuration. The implementation
may use a zero-sized production capability or sealed deterministic value; that
choice is nonsemantic if omission, duplication, version mismatch, and complete-
byte collision are rejected.

## Complete inventory model

The coordinator scans the entire EA-2 tree before routing.

Traversal validation is three-way:

```text
EA-2 traversal occurrence
    <-> exactly one W1-CM traversal record
    <-> exact EA-3B V2 internal/external arm partition
        or exactly one typed open dependency
```

For `C` closed arms, the internal and external sets are disjoint and their
union is exactly dense global ordinals `0..|C|`. Open traversal has no concrete
arms and exactly one typed open dependency. Kind, owner, occurrence path,
callback-component path, protocol, target, SCC, and member are exact.
Private records also retain and validate the traversal primitive `MonoCatId`
and exact W1 traversal-site coordinate. These local query IDs never enter
persistent canonical identity.

`Iterate` validation is separate:

```text
EA-2 Iterate occurrence
    <-> one occurrence expansion of W1-CM CallableIteration site
    <-> exact step coordinate and capture-component count
```

The loop construct itself does not require a fabricated EA-3B edge. Calls and
traversals inside the step already participate in EA-3B authority. Shared loop
nodes expand by structural occurrence and are not deduplicated by node ID.
Each private record retains the `Iterate` `MonoCatId`, W1
`CallableIterationId`, step `MonoCatId`, and step occurrence path relative to
the loop occurrence.

## Route-selection pseudocode

```rust
fn resolve(session: EffectAuditPreparationSession)
    -> Result<Ea3ResolutionOutcome, EffectAuditPreparationError>
{
    let source = session.validate_owned_source()?;
    let ea1 = session.seal_complete_ea1_local_semantics()?;
    let bounds = session.finish_bounds()?;
    let ea2 = build_complete_ea2(&source, &ea1)?;
    let ea3b = build_ea3b_v2(&source)?;
    ea3b.validate_source_complete_bytes(&source)?;

    let inventory = scan_all_controls(&ea2)?;
    validate_traversals(&source, &ea2, &ea3b, &inventory.traversals)?;
    validate_iterations(&source, &ea2, &inventory.iterations)?;

    if inventory.is_empty() {
        let ready = resolve_ea3c_from_prepared_authority(
            source, ea1, bounds, ea2, ea3b,
        )?;
        Ok(Ea3ResolutionOutcome::Complete(ready))
    } else {
        let prepared = seal_ea3d_prepared(
            source, ea1, bounds, ea2, ea3b, inventory,
        )?;
        Ok(Ea3ResolutionOutcome::RequiresControlResolution(prepared))
    }
}
```

The pseudocode is ordering authority, not a demand for those helper names.
Most importantly, EA-3C is called only after the complete inventory validates
and only when that inventory is empty.

## Pending-obligation rebuild model

Existing `PendingOperationalBoundCheck` records contain current-arena summary,
bound, equation, and member coordinates (`src/compiler/effect_resolution.rs:
255-261`). They are not cross-generation identity.

Fresh Route A records are created after current summaries/equations exist and
have two forms:

```text
KnownCandidateConformance
    -> current candidate summary
    -> exact explicit bound
    -> current equation/member authority where required
    -> originating occurrence

OpenProtocolProvenance
    -> exact TopologyBoundProtocolRef
    -> exact explicit bound
    -> stable claim origin
    -> originating open occurrence
```

Complete acyclic candidates are compared immediately. Recursive or equation-
dependent candidates use the first obligation; applicable explicit open
contracts use the second. Route B creates neither, but retains the exact
paired EA-1 authority, bound profile, schemas, records, origins, and controls
needed by the future atomic transaction. Missing bounds create no synthetic
record. EA-4 remains the only discharge and final proof-provenance authority.

## Provisional-authority firewall

`Ea3cReadyOperationalProgram`, `Ea3dPreparedOperationalProgram`, and future
`Ea3dReadyOperationalProgram` are internal EffectAudit authority. No W1-UL,
target, optimization, representation, ownership, LIR, runtime, or backend
production constructor may accept them. Only sealed
`EffectAuditedMonoCatProgram` may cross the complete audit boundary.

## Transaction model

No partial authority escapes failure. The implementation must inject failure
after:

1. bounds finalization;
2. EA-2 construction;
3. EA-3B construction/source comparison;
4. complete scan;
5. inventory comparison;
6. Route A EA-3C invocation; and
7. Route B prepared sealing.

Each failure returns only a structured error. No partially built inventory,
resolved arena, equation set, pending list, or prepared artifact is observable.

## Required source migration during implementation

| Current surface | Required EA-3P disposition |
| --- | --- |
| Public raw `ProtocolOperationalBounds::new/insert` | fixture/legacy only; cannot enter production preparation |
| `CallableResolution::resolve(..., &ProtocolOperationalBounds)` | demote from production authority or make fixture-only |
| `RecursiveCallableResolution::resolve(..., &ProtocolOperationalBounds)` | replace as production entry with session-owned prepared route |
| EA-3C internal resolver | refactor privately to accept fresh EA-2, EA-3B V2, and sealed session bounds |
| First traversal/`Iterate` deferred error | remain internal error behavior if useful; never used as route authority |
| `Ea3cReadyOperationalProgram` source binding | extend or inseparably wrap so current source domain and sealed bounds cannot be substituted |

Production architecture tests should reject raw-entry use outside explicitly
fixture-only modules and should prove that Route B cannot call the EA-3C entry.

## Diagnostics and adversarial focus

The normative document lists the required distinct diagnostic classes and 63
crucibles. Review should especially attack:

- equal canonical bytes with independent local arenas;
- equal digests with unequal bytes;
- same local protocol ID with different canonical identities;
- distinct local protocol IDs with equal canonical identities;
- local/canonical protocol-pair mismatch;
- duplicate bound layering;
- a claimed contract containing foreign local coordinates;
- registry/profile/summary-schema/claim-origin version substitution;
- explicit open contracts with missing or mismatched provenance;
- attempted malformed provenance silently becoming maximal unknown;
- equal primitive registry authority paired with unequal node semantics;
- omitted, duplicate, wrongly versioned, or collision-forced node rules;
- closed traversal arms split differently across internal/external records;
- open traversal accompanied by a concrete target;
- shared traversal and loop nodes at multiple paths;
- a late final-definition control occurrence;
- Route B accidentally beginning EA-3C; and
- downstream consumption of provisional EA-3 authority; and
- failure after every private transaction stage.

## Nonsemantic implementation choices

These choices may be settled during implementation without reopening the
contract if all normative properties remain true:

- lifetime-bound builder versus private move-only session capability;
- `Arc<[u8]>` versus owned immutable topology-byte storage;
- dense vector versus ordered map for private inventory construction;
- exact error enum spelling;
- complete EA-1 zero-sized capability versus sealed deterministic value; and
- private helper names/module placement.

## Explicitly unresolved downstream work

This package does not specify traversal operational substitution, `OptionMap`
execution, `VectorMap` rollback/publication behavior, `Iterate` recurrence,
termination, endpoint facts, EA-3D readiness, EA-3E, EA-4, usage, target,
representation, ownership, LIR, runtime, or backend work.

## Requested verdict

Return one of:

```text
GO
GO WITH BOUNDED CONTRACT CORRECTIONS
NO-GO
```

Do not recommend starting EA-3P implementation unless the owning-session
boundary, local-plus-canonical protocol references, V1 comparison profile,
strict claim-provenance rejection, complete EA-1 local-semantics identity,
interpretation-bound snapshot, complete occurrence scan, separate traversal
and `Iterate` relations, Route-B EA-3C non-invocation, provisional-authority
firewall, and current-artifact obligation policy are all unambiguous.
