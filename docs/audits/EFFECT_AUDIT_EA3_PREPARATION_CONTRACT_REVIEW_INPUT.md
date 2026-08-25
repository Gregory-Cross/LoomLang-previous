# EA-3P Preparation Contract Review Input

Status: documentation-only adversarial review package

Repository authority: `cbfb3350025490afd21f3750637b9cbc84bcd7d7`

Freeze tag: `loom-v0.3.2-ea3b-v2`

Normative contract:
`docs/compiler/EFFECT_AUDIT_EA3_PREPARATION_AND_ROUTING.md`

## Review question

Does the proposed EA-3P boundary make exact-artifact preparation,
topology-bound open-protocol bounds, complete control discovery, and route
selection unforgeable without starting traversal or `Iterate` resolution?

The requested review should look for authority substitution, partial
publication, stale local coordinates, incomplete occurrence scanning, false
bound provenance, and any route that invokes EA-3C before the full control
inventory is known.

## Frozen upstream authority

| Authority | Status | Production source |
| --- | --- | --- |
| Callable-materialized typestate | Implemented/frozen | `src/compiler/mono_cat_phase.rs:188` |
| W1-CM-T V4 complete topology | Implemented/frozen | `src/pcg/callable_topology.rs:245`; `src/compiler/callable_materialization.rs` |
| EA-1 exhaustive local facts | Implemented | `src/compiler/effect_audit.rs:181`, `:188` |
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

The exact Rust mechanism for the session-local coordinate domain is open and
nonsemantic. Acceptable mechanisms include a builder lifetime or private
move-only capability. Raw pointers, pointer identity, random values used as
semantic identity, or caller-provided tokens are not acceptable.

## Exact authority pairing model

```text
EffectAuditPreparationSession owns program instance
    |
    +-- reads complete V4 topology bytes
    +-- resolves complete protocol identities during bound insertion
    +-- obtains sealed production EA-1 registry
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

## Bounds-binding model

One insertion is:

```text
(local protocol ID, supplied complete canonical protocol identity, maximum)
    -> resolve local protocol inside owned program
    -> compare complete identity bytes
    -> validate maximum coordinate firewall
    -> reject duplicate/conflict
    -> seal in session
```

Strict duplicate policy:

| Case | Result |
| --- | --- |
| First insertion | accepted |
| Same protocol, equal maximum | `DuplicateOperationalBound` |
| Same protocol, unequal maximum | `ConflictingOperationalBound` |

A missing bound remains an explicit `MaximalUnknown` resolution state and does
not allocate a fake bound ID. This matters because only declared records may
be referenced by later pending checks.

Operational maxima contain semantic effect/failure/resource authority only.
They reject summary, equation, resolved-expression, member, local SCC,
target/layout/ABI, and physical-runtime coordinates.

## Registry model

Current EA-1 is an exhaustive match in `EffectAudit::local_facts`; it is not a
caller-provided table. EA-3P formalizes that production behavior as one sealed,
versioned primitive operational registry authority. A general constructor may
not accept a mutable or partial replacement.

Reviewers should decide whether the cleanest implementation is:

1. a zero-sized production registry capability whose version and full
   completeness are statically fixed; or
2. a sealed deterministic registry value validated once per session.

This choice is nonsemantic if both enforce the same versioned complete facts.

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

`Iterate` validation is separate:

```text
EA-2 Iterate occurrence
    <-> one occurrence expansion of W1-CM CallableIteration site
    <-> exact step coordinate and capture-component count
```

The loop construct itself does not require a fabricated EA-3B edge. Calls and
traversals inside the step already participate in EA-3B authority. Shared loop
nodes expand by structural occurrence and are not deduplicated by node ID.

## Route-selection pseudocode

```rust
fn resolve(session: EffectAuditPreparationSession)
    -> Result<Ea3ResolutionOutcome, EffectAuditPreparationError>
{
    let source = session.validate_owned_source()?;
    let registry = session.seal_production_registry()?;
    let bounds = session.finish_bounds()?;
    let ea2 = build_complete_ea2(&source, &registry)?;
    let ea3b = build_ea3b_v2(&source)?;
    ea3b.validate_source_complete_bytes(&source)?;

    let inventory = scan_all_controls(&ea2)?;
    validate_traversals(&source, &ea2, &ea3b, &inventory.traversals)?;
    validate_iterations(&source, &ea2, &inventory.iterations)?;

    if inventory.is_empty() {
        let ready = resolve_ea3c_from_prepared_authority(
            source, registry, bounds, ea2, ea3b,
        )?;
        Ok(Ea3ResolutionOutcome::Complete(ready))
    } else {
        let prepared = seal_ea3d_prepared(
            source, registry, bounds, ea2, ea3b, inventory,
        )?;
        Ok(Ea3ResolutionOutcome::RequiresControlResolution(prepared))
    }
}
```

The pseudocode is ordering authority, not a demand for those helper names.
Most importantly, EA-3C is called only after the complete inventory validates
and only when that inventory is empty.

## Pending-check rebuild model

Existing `PendingOperationalBoundCheck` records contain current-arena summary,
bound, equation, and member coordinates (`src/compiler/effect_resolution.rs:
255-261`). They are not cross-generation identity.

Fresh Route A records are created after current summaries/equations exist and
resolve relationally to the exact explicit bound and originating occurrence.
Route B creates none. Missing bounds create no synthetic record. EA-4 remains
the only discharge and final proof-provenance authority.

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

The normative document lists the required distinct diagnostic classes and 44
crucibles. Review should especially attack:

- equal canonical bytes with independent local arenas;
- equal digests with unequal bytes;
- same local protocol ID with different canonical identities;
- duplicate bound layering;
- a maximum containing foreign local coordinates;
- closed traversal arms split differently across internal/external records;
- open traversal accompanied by a concrete target;
- shared traversal and loop nodes at multiple paths;
- a late final-definition control occurrence;
- Route B accidentally beginning EA-3C; and
- failure after every private transaction stage.

## Nonsemantic implementation choices

These choices may be settled during implementation without reopening the
contract if all normative properties remain true:

- lifetime-bound builder versus private move-only session capability;
- `Arc<[u8]>` versus owned immutable topology-byte storage;
- dense vector versus ordered map for private inventory construction;
- exact error enum spelling;
- registry zero-sized capability versus sealed deterministic value; and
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
boundary, topology-bound bounds, complete occurrence scan, separate traversal
and `Iterate` relations, Route-B EA-3C non-invocation, and current-artifact
pending policy are all unambiguous.
