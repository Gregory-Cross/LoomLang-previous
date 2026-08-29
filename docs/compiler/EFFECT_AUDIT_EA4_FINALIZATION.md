# EA-4 Final Effect-Audit Discharge and Publication

Status: EA-4-C2-corrected implementation-grade contract; no production EA-4
implementation exists

Frozen input authority: `loom-v0.3.2-ea3e` at
`7d69eea54301f43cd7b71f96f12397ec9f5011c9`

Contract correction parent: `5f4214d26b787dfe219380704e29d65976db2619`

EA-4-C2 is documentation-only. EA-4-A remains the next implementation slice;
no EA-4 or UsageLinearity Rust implementation exists at this checkpoint.
`TARGET-PIPE-008` therefore remains `PARTIAL_CURRENT_IMPLEMENTATION`.

Normative upstream contract:
`docs/compiler/EFFECT_AUDIT_EA3E_ENDPOINT_REFINEMENT.md`

Normative upstream audits:

- `docs/audits/EFFECT_AUDIT_EA3E_A.md`
- `docs/audits/EFFECT_AUDIT_EA3E_B.md`
- `docs/audits/EFFECT_AUDIT_EA3E_C.md`

## 1. Boundary and authority

EA-4 is one target-independent, consuming transition:

```text
Ea3eReadyOperationalProgram
    -> EffectAuditFinalization
EffectAuditedMonoCatProgram
```

EA-4 alone may:

- validate the exact retained EA-3E artifact;
- reconstruct every operational-bound use and final disposition;
- validate claim-origin proof authority;
- discharge applicable operational contracts;
- validate proof-backed inapplicability;
- close callable and control equations into finite canonical components;
- publish completed definition behavior and evidence identities;
- publish `EffectAuditedMonoCatProgram` atomically.

EA-4 does not discover new calls, candidates, declarations, SCCs, control
equations, endpoint witnesses, effects, failures, resources, or uses. It does
not perform usage/linearity, target selection, optimization, representation
classification, ownership elaboration, LIR lowering, or runtime work.

The transition MUST NOT change any retained EA-3E:

```text
refined effect expression
ordered failure expression
resource observation expression
Totality
endpoint fact or outcome
projection completeness
direct dependency
may-failure index
use applicability
```

Any disagreement is an input-authority contradiction, not an invitation to
repair EA-3E inside finalization.

## 2. Frozen source reconciliation

### 2.1 Current claim-origin representation

The frozen source has exactly five `OperationalBoundClaimOriginKind` variants:

```text
DeclaredProtocolContract
VerifiedCertificate
TrustedPrimitiveContract(PrimitiveId)
ImportedVerifiedContract
ExplicitAdmission
```

The origin record binds the kind to a canonical callable-protocol identity.
Its canonical payload contains a schema/version header, one variant tag, and
the primitive tag only for `TrustedPrimitiveContract`. It contains no
certificate, evidence key, admission-policy key, source declaration key, or
external verifier identity.

`TopologyBoundOperationalBoundsBuilder::insert_declared_contract` is the only
named production insertion API. The crate-private generic `insert` accepts any
origin enum value, but the frozen production tree has no non-test caller that
inserts the other four kinds. Stable bytes and a suggestive variant name are
not proof.

Imported bound validation reconstructs topology coordinates, schemas,
canonical summaries, origins, indexes, bytes, and fingerprints. It establishes
content preservation only; it does not validate an external proof.

### 2.2 Current operational profile

`OperationalBoundProfileV1::ExactOrMaximalUnknown` compares the three ordered
operational dimensions independently. `UnknownOrdered` is a conservative
maximum, and `Totality` uses its frozen partial order.

Explicit V1 contracts reject every `RecursiveScc` expression during canonical
construction. V1 has no syntax for a completed callable/control component,
component entry, or equation reference. Therefore V1 can directly compare an
`ExactAcyclic` summary. For equation-dependent completed behavior it can compare
only an existing component-insensitive claim whose effects, ordered failures,
and resources are all `UnknownOrdered`; `Totality` remains independently
constrained by its frozen partial order. V1 cannot express a component-sensitive
equation-dependent contract or discharge one by comparing a shallow recursive
marker.

### 2.3 Current EA-3E publication

EA-3E retains:

```text
endpoint propagation transaction
explicit bound declarations
actual explicit bound uses
endpoint-aware use decisions
applicable pending obligations
proven-inapplicable uses
complete-match use IDs
unused declaration IDs
readiness witness
```

Its final use decisions are provisional. It intentionally publishes no origin
proof, final discharge, completed behavior identity, or `EffectAudited`
typestate.

The production endpoint-witness registry is empty. Positive endpoint witnesses
and the resulting inapplicability cases are fixture-only in the frozen source.
EA-4 preserves the production/fixture profile firewall; it does not promote a
fixture proof.

### 2.4 Current pipeline bypass

The current public `CompilerPipeline::lower_to_lir` runs directly from
`CallableMaterializedMonoCatProgram` to categorical optimization, signing,
classification, and SSA lowering. `CallableMaterializedMonoCatProgram` exposes
a crate-private `open_for_optimization` authority. No current pipeline route
executes EA-1 through EA-3E.

This is a known pre-EA-4 bypass. EA-4-C cannot freeze while that production
route remains capable of publishing a later compiler artifact. No pass-through
or nominal usage-audited typestate may be introduced to preserve it.

## 3. Source-backed proof-authority registry

EA-4-A MUST build one sealed, exhaustive registry keyed by the actual origin
enum. Construction is by exhaustive match without a wildcard. Every future
origin variant must fail compilation until its disposition is added.

Producer reachability is a frozen-source census, never proof authority. EA-4-A
MUST exhaustively check non-test insertion callers and reject producer-census
drift. By the final EA-4 checkpoint, the generic origin insertion helper SHOULD
be module-private or fixture-only; otherwise an architecture guard MUST prove
that no new non-test insertion path exists. A new producer does not become
supported merely because its origin enum variant already exists.

### 3.1 Current origin reachability, verifier, and profile matrix

Producer reachability, origin-proof availability, and completed-profile support
are independent axes. A verifier algorithm is not a current production success
path, and candidate conformance is not origin provenance.

| Origin kind | Frozen production producer reachability | Exact current producer/source | EA-4 V1 origin verifier | Completed-profile/use support | Final V1 disposition | Structured failure |
| --- | --- | --- | --- | --- | --- | --- |
| `DeclaredProtocolContract` | Reachable | The only named non-test insertion API is `insert_declared_contract`; it binds caller-supplied summary to topology/protocol | Unsupported: no source-declaration witness or declaration checker | Irrelevant after origin-verifier failure | Every applicable production use fails closed | `UnsupportedInEa4V1(DeclaredProtocolContract)` |
| `VerifiedCertificate` | Unreachable | Variant encoding and test construction only; no non-test producer | Unsupported: no certificate payload, checker contract, or verifier | Irrelevant | No current production discharge | `UnsupportedInEa4V1(VerifiedCertificate)` |
| `TrustedPrimitiveContract(p)` | Unreachable | Variant encoding and test construction only; no non-test producer | Unsupported: EA-1 can reconstruct primitive facts, but no sealed primitive-to-protocol/declaration origin relation exists | Isolated profile comparison may be meaningful where the corrected V1 matrix permits it, but it cannot repair missing provenance | No origin proof, discharge, or production successor | `UnsupportedInEa4V1(TrustedPrimitiveContract)` |
| `ImportedVerifiedContract` | Unreachable | Import can preserve a pre-existing tag but no frozen production insertion path creates one | Unsupported: import proves byte preservation, not external truth | Irrelevant | No current production discharge | `UnsupportedInEa4V1(ImportedVerifiedContract)` |
| `ExplicitAdmission` | Unreachable | Variant encoding and test construction only; no non-test producer | Unsupported: no admission-policy record or verifier | Open admission unsupported | No current production discharge | Open use: `UnsupportedOpenProtocolAdmission`; closed use: `UnsupportedInEa4V1(ExplicitAdmission)` |

The EA-1 primitive registry is a production-verifiable local-fact authority, not
an origin authority. An isolated primitive-fact checker may reconstruct the
complete registry bytes, primitive arity, and local facts and compare a V1
claim to them. It MUST NOT produce an origin proof, discharge, evidence-manifest
entry, or production successor because the frozen source retains no sealed
relation equivalent to:

```text
primitive
    -> exact primitive-registry identity
    -> exact declaration identity
    -> exact callable protocol declaration
    -> source-backed primitive-to-declaration/protocol relation
```

Protocol byte equality, semantic arity, an origin tag, or a closed candidate
that satisfies the claimed maximum cannot establish that relation. A future
`TrustedPrimitiveContractAuthority` requires a separately reviewed upstream
producer and canonical proof schema.

The exact current production consequence is therefore:

```text
applicable explicit production use
    -> DeclaredProtocolContract
    -> unsupported origin verifier
    -> finalization fails closed

no applicable explicit claim
    -> finite component closure and all other EA-4 gates
    -> eligible for EffectAudited publication

MaximalUnknown
    -> no declaration, proof, or discharge

unused declaration
    -> structural inventory only; no discharge
```

EA-4 V1 has no reachable production explicit-bound discharge path.

### 3.2 Other possible sources

| Source found in the repository | Classification | EA-4 consequence |
| --- | --- | --- |
| EA-1 primitive registry | Production-verifiable local primitive-fact authority | Supports an isolated fact checker only; cannot validate `TrustedPrimitiveContract` origin |
| Callable closed-candidate sets | Production-verifiable topology authority | Enumerates candidates; it is not claim-origin proof |
| Callable protocol requirements | Production-verifiable interface/usage authority | Not an operational-effect proof or open-admission proof |
| Declared operational contract | Structurally valid provenance, not proof | Unsupported for applicable V1 use |
| Imported sealed bounds | Imported content, currently unverifiable as external truth | Unsupported for applicable V1 use |
| Endpoint proof arena | Production-verifiable proof format, but production registry is currently empty | Future production proofs may validate inapplicability; fixture proofs cannot publish |
| MasterGraph/model evidence | Separate semantic subsystem with no EffectAudit origin bridge | Unsupported until a separately reviewed projection/checker exists |
| Optimizer and model certificates | Valid only in their own domains; no origin binding | Cannot discharge EA-4 |
| Dictionary schemas and callable protocol tables | Structural runtime/interface metadata | Cannot prove operational bounds or open admission |
| Test fixture evidence and pretyped fixtures | Fixture-only authority | Never constructs production `EffectAuditedMonoCatProgram` |

No string name, enum tag, digest, `EvidenceId`, `PrimitiveId`, or imported byte
sequence substitutes for the required complete proof record.

## 4. Complete final disposition domain

EA-4 independently reconstructs every executable callable/traversal use from
the retained topology, control manifests, endpoint coordinates, and sealed
bounds. It MUST NOT use the pending-obligation list as the enumeration source.

Every explicit use has exactly one disposition:

```text
ApplicableCompleteMatched
ApplicableKnownCandidateConformance
ApplicableOpenProtocolProvenance
ProvenInapplicable
```

Sites without an explicit declaration are reconstructed separately as:

```text
MaximalUnknownObservation
```

Unused declarations are retained separately as:

```text
UnusedOperationalBoundDeclaration
```

Let `D` be the explicit-declaration set and `U` the occurrence-sensitive
explicit-use set. The cardinality authority is:

```text
use_to_declaration:
    U -> D
    total and single-valued
    neither necessarily injective nor surjective

declaration_to_uses(d):
    the finite preimage of d under use_to_declaration
    zero-to-many

unused_declarations:
    D \ image(use_to_declaration)
```

One declaration may govern several uses. Two occurrences governed by the same
declaration remain two distinct uses and, in a successfully published artifact,
two distinct final records.

The use domain is partitioned exactly:

```text
U =
    ApplicableCompleteMatched
  disjoint-union ApplicableKnownCandidateConformance
  disjoint-union ApplicableOpenProtocolProvenance
  disjoint-union ProvenInapplicable
```

Only a successfully published `EffectAuditedMonoCatProgram` has a one-to-one
correspondence between each use partition and its applicable final record
family:

```text
ApplicableCompleteMatched
    <-> CompleteMatchDischarge
ApplicableKnownCandidateConformance
    <-> CandidateConformanceDischarge
ApplicableOpenProtocolProvenance
    <-> OpenProtocolAdmissionDischarge
ProvenInapplicable
    <-> InapplicableUseValidation
```

If any applicable use fails origin, admission, profile, or comparison
validation, finalization returns a structured error and publishes neither an
artifact nor a partial final record. Every declaration with an empty use
preimage receives exactly one `UnusedOperationalBoundDeclaration`; no used
declaration receives one. `MaximalUnknownObservation` is disjoint from
`ExplicitBoundUse` and creates no declaration, use, proof, or discharge.

Reject missing, extra, duplicate, stale, foreign, or noncanonical records;
occurrence/arm substitution; local/canonical protocol substitution; use-to-
declaration mismatch; a synthetic maximal-unknown obligation; and discovery of
an explicit use solely because a pending record exists.

## 5. Conformance and provenance are independent

### 5.1 Complete matched use

EA-4 validates coordinates and origin proof under the matrix above, confirms
completed-profile support, and then reruns the comparison from retained
declaration bytes and the exact EA-3E refined `ExactAcyclic` behavior. Every
gate must succeed before one `CompleteMatchDischarge` is created. In the frozen
production graph the only reachable origin is
`DeclaredProtocolContract`, whose verifier is unsupported, so a current
applicable complete match still fails and publishes no discharge.

### 5.2 Known candidate conformance

EA-4 resolves every callable/control requirement into the completed component
authority described below. It validates origin proof first, then permits
comparison only when V1 lawfully represents the completed behavior, and creates
one `CandidateConformanceDischarge` only after every gate succeeds.

Under the frozen EA-3E classifier, every current
`ApplicableKnownCandidateConformance` is equation-dependent or conservative
unknown. V1 can compare only a component-insensitive claim over such behavior,
and no current origin has a production verifier. Current finalization therefore
fails before publication with the exact applicable diagnostic selected by the
frozen validation order. The record variant is retained as the complete final
schema; no current production candidate obligation can mint it.

### 5.3 Open protocol provenance

An open use requires proof that the admission policy constrains every possible
runtime value to the declared maximum. One known candidate, a protocol shape,
a dictionary schema, or a declaration label is insufficient. Admission-policy
authority is checked before claim-origin proof for an open use. The frozen
source has no such authority. Therefore every currently applicable open
explicit use fails with `UnsupportedOpenProtocolAdmission`; no
`OpenProtocolAdmissionDischarge` can be produced in EA-4 V1 from current source.

### 5.4 Proven inapplicability

An inapplicable use receives `InapplicableUseValidation`, not a discharge. EA-4
must bind the exact use, stable coordinate, `ProvenUnreachable` conclusion,
selected endpoint proof bytes, endpoint profile, source authority, and retained
EA-3E decision. A reachable or unknown use cannot be reclassified as
inapplicable. Claim-origin truth is not asserted for an unexecuted use.

### 5.5 Maximal unknown and unused declarations

Maximal unknown is conservative absence of an explicit claim. It receives no
origin proof and no discharge. An unused declaration receives structural/schema
validation and an unused inventory record only. Neither becomes evidence that
the declaration is true.

### 5.6 Deterministic validation and diagnostic precedence

EA-4 first validates all source-authority and structural invariants, including
the EA-3E source identity, declaration/use reconstruction, the total
use-to-declaration relation, canonical ordering, and component-graph structure
required by the current gate. A malformed authority MUST NOT be hidden behind a
policy error.

Policy and conformance checks process uses in complete canonical
`ExplicitBoundUse` byte order. If several uses fail, the first failing use in
that order supplies the diagnostic. `DefId`, arena ID, map iteration, worklist
discovery, and thread scheduling MUST NOT select the failure.

Within one use, gates are ordered by disposition:

```text
ProvenInapplicable:
    1. validate use/declaration/source structure
    2. validate exact endpoint conclusion and selected proof
    3. construct InapplicableUseValidation
    do not validate origin truth or operational conformance

ApplicableOpenProtocolProvenance:
    1. validate use/declaration/protocol coordinates
    2. validate open-admission authority
       absent -> UnsupportedOpenProtocolAdmission
    3. validate claim-origin proof
    4. validate remaining operational conditions
    5. construct discharge only after all gates succeed

ApplicableCompleteMatched / ApplicableKnownCandidateConformance:
    1. validate use/declaration/candidate coordinates
    2. validate claim-origin proof
       unsupported -> UnsupportedInEa4V1(origin_kind)
    3. validate completed-profile support
       unsupported -> UnsupportedCompletedContractProfile
    4. run OperationalBoundProfileV1 comparison
    5. construct discharge only after all gates succeed
```

Changing worklist, map, or implementation order cannot change the reported
failure.

## 6. V1 completed-profile matrix

`ComponentInsensitiveV1Claim` is a private classification of the existing
`OperationalBoundProfileV1`; it is not a new profile or canonical grammar:

```text
effects          = UnknownOrdered
ordered_failures = UnknownOrdered
resources        = UnknownOrdered
totality         = any ordinary V1 totality bound
```

| Completed behavior | Explicit V1 comparison | Publication without an applicable explicit claim |
| --- | --- | --- |
| `ExactAcyclic` | Any canonical V1 explicit claim | Supported |
| Recursive callable equation entry | `ComponentInsensitiveV1Claim` only | Supported only after finite component closure, with no explicit discharge |
| Control-equation-dependent behavior | `ComponentInsensitiveV1Claim` only | Supported only after finite component closure, with no explicit discharge |
| Combined callable/control component | `ComponentInsensitiveV1Claim` only | Supported only after finite component closure, with no explicit discharge |
| `ConservativeUnknown` | `ComponentInsensitiveV1Claim` only; observed `Totality::Unknown` still requires a totality claim that accepts `Unknown` | May remain a final conservative result only when no applicable explicit claim exists |
| Maximal unknown / no explicit bound | No comparison and no discharge | Supported conservatively |

The structured error is:

```text
UnsupportedCompletedContractProfile {
    use_coordinate,
    declaration,
    completion_kind,
    profile: ExactOrMaximalUnknownV1,
}
```

Any recursive/control completed behavior paired with a nonmaximal ordered
dimension fails `UnsupportedCompletedContractProfile`. Totality is always
checked independently through the existing partial order. A
component-insensitive declaration remains a real provenance-bearing claim and
cannot create a discharge without valid origin proof. It is never rewritten as
`MaximalUnknown`.

EA-4 MUST NOT erase requirements, flatten an SCC to a shallow
`RecursiveScc` marker, treat a completed behavior fingerprint as an expression,
or weaken equality. A richer bound grammar is a separately versioned and
reviewed profile, not an EA-4 implementation detail.

## 7. Finite completed equation authority

### 7.1 Combined dependency graph

EA-4 builds one derived graph whose vertices are:

```text
CallableDefinition(canonical definition identity)
ControlEquation(stable occurrence, control kind, exact stable context)
```

Edges are reconstructed from resolved operational expressions, callable SCC
equation entries, direct/external callable dependencies, control requirements,
traversal callback arms, `Iterate` step and recurrence authority, and exact
current control manifests. Local arena IDs may locate source records but are
never semantic coordinates.

Every source edge is retained with its exact kind, occurrence/region, dispatch
arm, callback component path, recurrence role, and target coordinate. Open
protocol/maximal-unknown dependencies are terminal semantic references, not
invented graph vertices.

### 7.2 Canonical decomposition

Run a bounded iterative SCC algorithm over the combined graph. Successors are
visited in encoded stable-coordinate order. The result is independent of
`DefId`, `ResolvedControlEquationId`, arena insertion order, and map iteration
order.

Each SCC, including an acyclic singleton, becomes one:

```text
CompletedOperationalComponent
```

Members are sorted by complete stable coordinate bytes, checked for duplicate
coordinates, and assigned dense ordinals `0..member_count`. A component may
contain callable members, control members, or both.

The condensation graph is processed dependency-first. Internal references use
only a dense member ordinal. External references use both the complete external
component identity and its dense entry ordinal; component identity alone is
insufficient for a multi-entry component.

### 7.3 Canonical grammar

The required conceptual grammar is:

```text
CompletedOperationalComponent {
    semantic_schema_identity,
    members: [CompletedOperationalMember],
    direct_external_dependencies: [CompletedExternalDependency],
    canonical_bytes,
    collision_checked_fingerprint,
}

CompletedOperationalMember {
    ordinal,
    stable_coordinate,
    kind: Callable | Control,
    refined_operational_summary,
    endpoint_outcome_view,
    completed_completeness,
    may_failure_index,
    body_references: [CompletedOperationalReference],
    direct_dependency_manifest,
}

CompletedOperationalReference =
    Internal { edge_kind, target_member_ordinal, occurrence }
  | External { edge_kind, component_identity, target_entry_ordinal, occurrence }
  | OpenProtocol { canonical_protocol, disposition, occurrence }
```

Every variable-length field is domain-tagged and length-framed. Canonical bytes
include schema/version identities and exact ordered content. Fingerprints are
index hints and are always compared with complete bytes.

`semantic_schema_identity` is a composite, collision-checked identity over at
least:

```text
completed-component grammar
OperationalSummary schema
endpoint-outcome schema and profile
completed-reference grammar
may-failure schema
direct-dependency-manifest grammar
```

It excludes claim origin, discharge evidence, and admission proof, which belong
to the evidence manifest. A semantic schema-version change MUST change
component and entry-bound behavior identities even when incidental member bytes
are otherwise equal.

Prohibited inputs include raw arena IDs, pointers, allocation order, hash-map
order, diagnostic display names, target layout, representation, ownership, LIR,
runtime handles, and recursively embedded self-digests.

### 7.4 Completion meaning

Completion closes every callable/control equation reference into an internal
or external completed reference. It does not claim a closed-form solution or
termination. `ConservativeUnknown` and maximal-unknown terminals remain
explicit semantic uncertainty. A successfully completed summary contains no
unresolved local equation ID or pending equation requirement.

Every completed component must be reachable from a retained definition binding
or from the exact direct dependency closure of such a component. Independent
reconstruction accounts for every source callable/control vertex and rejects
an extra or omitted component, orphan member, and an unreferenced control
equation staged merely because it existed in an arena.

## 8. Identity layers

EA-4 defines four domain-separated bytes-first identities:

```text
CompletedOperationalComponentIdentity
    exact canonical bytes of one finite component

CompletedOperationalBehaviorIdentity
    entry-bound authority: component identity + exact entry ordinal
    + refined behavior/outcomes

EffectAuditEvidenceManifestIdentity
    proof, provenance, comparison, disposition, and discharge authority

EffectAuditedProgramIdentity
    exact canonical definition-to-behavior binding
    + source/profile/schema authority + evidence-manifest identity
```

The first is component-internal authority; the latter three are the public
semantic layers required by EA-4.

`CompletedOperationalBehaviorIdentity` is definition-entry-bound completed
authority, not a source-independent extensional quotient. Component identity
already includes stable member coordinates, and the behavior identity includes
the exact entry. Two separately declared but extensionally equal definitions
are not required to share it. A future extensional quotient requires a separate
reviewed identity and graph-equivalence contract.

The complete final program payload is equivalent to:

```text
EffectAuditedProgramIdentity {
    domain_and_version,
    exact_source_profile_and_schema_authority,
    ordered_completed_components,
    ordered_definition_bindings: [
        {
            canonical_definition_identity,
            completed_component_identity,
            component_entry_ordinal,
            completed_operational_behavior_identity,
        }
    ],
    evidence_manifest_identity,
}
```

Completed component identities are constructed dependency-first, then the
final `ordered_completed_components` field is sorted by complete component
identity bytes. `ordered_definition_bindings` is sorted by complete canonical
definition identity bytes. Every retained definition appears exactly once and
every binding resolves to the exact component and entry. Raw `DefId`, local
arena identity, behavior-only sorting, and multiset encoding are forbidden.

Reject a missing, extra, duplicate, or foreign definition binding; behavior
substitution between definitions; two definitions accidentally mapped to one
entry; the correct component with the wrong entry ordinal; and an equal
behavior-identity multiset under a different definition assignment.

Changing only evidence or provenance MUST leave completed behavior identity
unchanged and change the evidence manifest. Changing refined behavior,
endpoint outcomes, direct dependencies, component membership, stable member
coordinates, semantic component schema, or entry ordinal MUST change behavior
identity. Canonical definition identity and completed behavior identity remain
distinct.

The evidence manifest contains:

- retained source/topology, EA-1, bound, summary-schema, origin-schema,
  endpoint-profile, and EA-3E readiness authority;
- the complete final use-disposition inventory;
- validated origin-proof records;
- all final conformance discharges;
- all inapplicability validations and endpoint proofs;
- maximal-unknown and unused-declaration inventories;
- explicit proof that no unsupported origin occurs in a successfully published
  applicable use;
- exact profile and canonical-grammar identities.

Digest equality with unequal complete bytes is a structured collision error at
every identity layer.

## 9. Completed definition summaries

EA-4 constructs exactly one `CompletedDefinitionOperationalSummary` for every
definition in the retained callable topology:

```text
CompletedDefinitionOperationalSummary {
    canonical_definition_identity,
    refined_operational_summary,
    refined_endpoint_outcome_identity,
    completed_completeness,
    component_identity,
    component_entry_ordinal,
    direct_completed_dependency_manifest,
    completed_may_failure_index,
    completed_behavior_identity,
}
```

The direct manifest is direct-only. It names every immediate completed
callable/control/open dependency exactly once in canonical order and does not
silently add transitive closure. The completed may-failure index must equal a
fresh ordered reconstruction from the refined failure/outcome authority.

Reject a missing/duplicate definition, wrong component entry, missing/extra
direct dependency, transitive entry in a direct manifest, unresolved equation
reference, altered endpoint outcome, or may-failure disagreement.

## 10. Final proof and discharge records

EA-4 has four final record variants:

```text
CompleteMatchDischarge
CandidateConformanceDischarge
OpenProtocolAdmissionDischarge
InapplicableUseValidation
```

Every record binds complete canonical identities for the exact use,
declaration, protocol, source occurrence/arm, profile/schema, and evidence.
Conformance records additionally bind the completed candidate behavior and
comparison result. Open records bind admission-policy identity and proof.
Inapplicability binds the exact endpoint conclusion and selected proof.

No current production origin can construct `CompleteMatchDischarge` or
`CandidateConformanceDischarge`. `TrustedPrimitiveContract` has no
primitive-to-protocol/declaration origin bridge, while the only reachable
`DeclaredProtocolContract` has no verifier. The frozen candidate domain is also
equation-dependent or conservative unknown. Current V1 cannot construct an
open discharge. Inapplicability is architecturally supported only for
production endpoint proofs; the frozen production producer set is empty.

Reject missing or duplicate records; wrong use, declaration, candidate,
protocol, origin, primitive, behavior identity, admission policy, or endpoint
proof; a discharge for an inapplicable/maximal-unknown/unused item; and an
inapplicability record presented as conformance.

## 11. Sealed publication and pipeline

`EffectAuditFinalization::run` consumes `Ea3eReadyOperationalProgram` and
returns `Result<EffectAuditedMonoCatProgram, EffectAuditFinalizationError>`.
No caller supplies a disposition, proof result, completed identity, or record.

The implementation should live as a private child of the current EA-3E-C
applicability owner so it can consume, not clone or serialize, the private
transaction. Only one crate-private entry function is re-exported.

`EffectAuditedMonoCatProgram` inseparably retains:

```text
exact Ea3eReadyOperationalProgram
completed components
completed definition summaries
completed behavior identities
evidence/discharge manifest
EffectAuditedProgramIdentity
readiness witness and exact resource usage
```

It has private fields, shared read-only accessors where required, and no
`Default`, raw-parts constructor, deserialization constructor, mutable table,
detached manifest, public `Clone`, or fixture publication route. Only the EA-4
success edge constructs it.

The future `UsageLinearityAudit` may consume only
`EffectAuditedMonoCatProgram`, through a pass-private consuming capability. It
must not accept any EA-3A/B/C/D/E artifact or
`CallableMaterializedMonoCatProgram`.

### 11.1 Exact canonical source pipeline after EA-4-C

The sole production semantic driver is frozen as a target-independent sequence
implemented exactly once:

```text
MonomorphizedMonoCatProgram
    -> evidence erasure
    -> semantic signature derivation
    -> CallableMaterialization
    -> EffectAuditPreparationSession::begin
    -> sealed empty explicit-declaration snapshot
    -> EA-2 / EA-3B / EA-3C-or-EA-3D
    -> EA-3E
    -> EA-4
    -> EffectAuditedMonoCatProgram
    -> STOP
```

The initial canonical pipeline supports only the existing source-backed empty
explicit-declaration configuration: begin the current preparation session, add
no caller-authored records, seal its empty bounds snapshot, and continue through
the existing consuming routes. It MUST NOT accept arbitrary caller-authored
proof, bound, origin, disposition, or discharge tables, import a new proof
source, or invent a contract inside pipeline wiring.

The production API is equivalent to:

```text
EffectAuditPipeline::run(MonomorphizedMonoCatProgram)
    -> Result<EffectAuditedCompilation, EffectAuditPipelineError>

EffectAuditedCompilation {
    effect_audited: EffectAuditedMonoCatProgram,
}
```

`EffectAuditPipeline::run` is the one implementation of the sequence.
`CompilerPipeline::audit_effects` may be a compatibility delegate, but it MUST
NOT read or retain `CompilationSession` target or optimizer configuration, and
neither may enter `EffectAuditedCompilation` or any EA-4 identity.

UsageLinearityAudit does not exist. Therefore the exact production cutoff is:

```text
CompilerPipeline::lower_to_lir(program)
    -> runs EffectAuditPipeline::run(program)
    -> returns UsageLinearityAuditUnavailable carrying the completed
       EffectAuditedCompilation
    -> publishes no optimization report or LIR

CompilerPipeline::compile_to_backend_legal(program)
CompilerPipeline::compile_jit(program)
    -> delegate to the same canonical route
    -> propagate UsageLinearityAuditUnavailable
    -> publish no backend artifact
```

This retained error artifact makes the completed semantic boundary observable
without pretending the downstream phase exists. These three compatibility
methods remain as fail-closed shims in EA-4-C; none may return LIR.

`Linker::link_effect_audited` becomes the canonical source entry and consumes
`link_unclassified` output through `EffectAuditPipeline::run`. Existing
LIR-producing `Linker::link`, `link_for_target`, and `link_compilation` are
removed from the production surface in the same transaction. The public
`layout_translator::translate` compatibility bypass is removed as well.

No production path may publish categorical optimization, target signing,
representation classification, LIR, backend-legal authority, or JIT before a
real UsageLinearity transition exists. At that future checkpoint the production
optimizer accepts only `UsageAuditedMonoCatProgram`; no nominal or pass-through
typestate may be minted. `CallableMaterializedMonoCatProgram::open_for_optimization`
is unavailable in non-test builds after EA-4-C, and no production optimizer
entry accepts the materialized state.

### 11.2 Exact backend regression-harness migration

Rust integration tests cannot rely on private `#[cfg(test)]` library APIs.
Therefore EA-4-C moves source-to-optimizer/LIR/native cases from
`tests/lir_golden.rs`, `tests/native_jit.rs`, `tests/storage_legalization.rs`,
and `tests/characterization.rs` into in-crate `#[cfg(test)]` modules. The
categorical e-graph example benchmark is moved to an ignored in-crate test
fixture rather than remaining a shipping example that can bypass semantic
phases.

Test-only helpers may directly exercise existing optimizer, lowering,
legalization, and JIT machinery, but they are compiled only under `cfg(test)`,
cannot be used by integration consumers, and cannot construct
`EffectAuditedMonoCatProgram`, a nominal UsageAudited typestate, or any other
production phase artifact. Do not introduce a public feature-gated bypass.

EA-4-C removes or test-gates every materialized-to-optimizer call site,
including `open_for_optimization`. Backend mechanisms remain tested; only their
unaudited production reachability is removed.

## 12. Independent reconstruction and atomicity

Before publication, a fresh validator reconstructs from the retained EA-3E
input and sealed source authorities:

```text
all explicit and maximal-unknown uses
all final dispositions
the exhaustive frozen production-origin producer census
all origin proofs and unsupported-origin absences
all operational comparisons
the combined dependency graph and SCC decomposition
all components, member ordinals, and references
component reachability from definition bindings and their direct dependency closure
all completed definition summaries and behavior identities
the exact ordered definition-to-component-entry-behavior mapping
all discharges and inapplicability validations
the evidence manifest and final program identity
readiness counts and resource usage
```

The validator does not trust stored caches, local indexes, fingerprints,
candidate pending lists, component assignments, or caller-supplied bytes. It
compares complete reconstructed records and canonical bytes.

The component comparison accounts bijectively for all source callable/control
vertices and all completed components. It rejects an orphan control component,
unreachable staged member, extra/omitted component, and a component not reached
from a retained definition binding or its direct dependency closure.

The owning `EffectAuditFinalizationSession` stages private values only. A
failure at any stage drops the session and publishes no proof, identity,
discharge, or typestate. Final sealing is one infallible move after independent
validation.

## 13. Budgets and stack safety

EA-4 uses an independently configurable limit for each resource below. The
frozen V1 defaults are:

| Resource | Default limit |
| --- | ---: |
| Claim-origin proof records | 262,144 |
| Admission-policy proof records | 262,144 |
| Completed components | 262,144 |
| Component members | 1,048,576 |
| Component references | 2,097,152 |
| Component canonical bytes | 128 MiB |
| Completed-summary canonical bytes | 64 MiB |
| Behavior identities | 262,144 |
| Discharge/inapplicability records | 262,144 |
| Evidence-manifest canonical bytes | 128 MiB |
| Final-program identity bytes | 128 MiB |
| Reconstruction work | 8,388,608 |
| Aggregate EA-4 work | 268,435,456 |

Every charge uses checked arithmetic. A resource is charged for every visited
record/edge/byte, including duplicate input that is later rejected. Aggregate
work is charged in addition to the specific resource. Exact-budget success and
one-below failure are required for every resource.

Graph traversal, SCC decomposition, dependency ordering, canonical encoding,
comparison, independent reconstruction, failure cleanup, and destruction MUST
use explicit worklists/frames and succeed on a 512 KiB stack. No recursive hash,
DFS, serializer, or drop path may be introduced.

Budget exhaustion and analysis failure are compiler errors, never `LoomStatus`.

Test-only failure injection is required after:

1. EA-3E input validation;
2. use-disposition reconstruction;
3. origin-proof validation;
4. first complete comparison;
5. first equation-aware comparison;
6. first open-admission validation;
7. component decomposition;
8. component canonicalization;
9. first completed summary;
10. first behavior identity;
11. first discharge record;
12. evidence-manifest construction;
13. program-identity construction;
14. readiness reconstruction;
15. final sealing.

## 14. Required structured failures

At minimum EA-4 distinguishes:

```text
Ea3eSourceAuthorityMismatch
UseDispositionMismatch
MissingUse | ExtraUse | DuplicateUse
UseDeclarationMismatch | ProtocolCoordinateMismatch
ProductionOriginReachabilityMismatch
UnsupportedInEa4V1(origin_kind)
TrustedPrimitiveOriginAuthorityUnavailable
FixtureAuthorityInProduction
UnsupportedOpenProtocolAdmission
UnsupportedCompletedContractProfile
CompletedDependencyGraphMismatch
CompletedComponentMismatch
CompletedComponentCycleOrderMismatch
CompletedMemberCoordinateCollision
CompletedReferenceMismatch
CompletedComponentSchemaMismatch
OrphanCompletedComponent | OrphanCompletedMember
UnresolvedEquationRequirement
CompletedDefinitionSummaryMismatch
DefinitionBehaviorBindingMismatch
MayFailureIndexMismatch
OriginProofMismatch
AdmissionProofMismatch
EndpointProofMismatch
MissingDischarge | DuplicateDischarge | InvalidDischargeKind
CanonicalDigestCollision(identity_domain)
BudgetExceeded(resource, limit, attempted)
BudgetArithmeticOverflow(resource)
InjectedFailure(stage)
IndependentReconstructionMismatch
PipelineAuthorityBypass
UsageLinearityAuditUnavailable
```

Diagnostics may carry local IDs for explanation. Local IDs never enter stable
identity bytes.

## 15. Required crucibles

The implementation must provide at least these 90 executable crucibles.

### Source/discharge reconciliation

1. Every origin kind is classified explicitly.
2. A label without proof authority is rejected.
3. Fixture proof cannot enter production.
4. Imported but unverifiable evidence is rejected.
5. Unsupported origin has a stable structured diagnostic.

### Use dispositions

6. An applicable complete match gets exactly one final record only after a
   supported origin proof; every current production origin fails atomically
   with no record.
7. A candidate obligation gets exactly one final record only after both origin
   and completed-profile validation; every current unsupported profile fails
   atomically with no record.
8. An open provenance obligation gets exactly one final record only after valid
   admission proof; every current production open use fails atomically with no
   record.
9. Every inapplicable use gets one validation record.
10. Unused declaration gets no discharge.
11. Maximal unknown gets no discharge.
12. No use has two final dispositions.

### Conformance and provenance

13. A private final-record validator accepts complete behavior plus a valid
    fixture-profile origin proof, but the fixture cannot publish a production
    record or successor.
14. Complete behavior match plus invalid origin fails.
15. Candidate completed behavior satisfying a lawfully representable bound
    passes isolated conformance checking only; without independently valid
    origin proof it cannot produce a discharge.
16. Candidate completed behavior violating bound fails.
17. Shallow recursive marker cannot discharge.
18. Unsupported recursive/control contract profile fails closed.
19. Open protocol with valid admission proof passes an isolated nonproduction
    verifier fixture, but the fixture cannot publish production authority.
20. Open protocol without admission proof fails.
21. One known candidate cannot prove an open protocol contract.

### Inapplicability

22. Exact endpoint proof validates not-applicable status.
23. Wrong endpoint proof is rejected.
24. Inapplicable use is not marked discharged.
25. Reachable use cannot become not-applicable.
26. Base EA-3E history remains retained.

### Canonical components and identities

27. Acyclic summary receives deterministic behavior identity.
28. Self-recursive callable component canonicalizes finitely.
29. Mutual callable SCC canonicalizes finitely.
30. Iterate recurrence canonicalizes without recursive hashing.
31. Callback/control cycle canonicalizes as one finite component.
32. Internal references use local canonical ordinals.
33. External references use completed external identities and entry ordinals.
34. Arena and insertion-order perturbation preserve bytes.
35. Raw local IDs never enter canonical bytes.
36. Equal digest with unequal bytes fails closed.
37. Behavior or completed-component semantic-schema change changes behavior
    identity.
38. Evidence-only change leaves behavior identity unchanged.
39. Evidence-only change changes evidence-manifest identity.
40. Definition identity and behavior identity remain distinct.

### Completed summaries

41. Exactly one completed summary exists per definition.
42. No unresolved equation requirement, orphan component, orphan member, or
    unreferenced staged control equation survives publication.
43. Direct dependency manifest is complete and direct-only.
44. May-failure index matches refined ordered authority.
45. Endpoint outcome identity is retained.
46. Wrong component/member entry is rejected.

### Discharge records

47. Missing discharge is rejected.
48. Duplicate discharge is rejected.
49. Wrong use/declaration/candidate/origin is rejected.
50. Wrong completed behavior identity is rejected.
51. Wrong admission proof is rejected.
52. Discharge for maximal unknown is rejected.
53. Discharge for unused declaration is rejected.
54. Discharge for inapplicable use is rejected.

### Publication and pipeline

55. Only EA-4 can construct `EffectAuditedMonoCatProgram`.
56. No raw-parts constructor exists.
57. `Ea3eReadyOperationalProgram` cannot enter UsageLinearityAudit directly.
58. `EffectAuditedMonoCatProgram` is the sole UsageLinearityAudit input.
59. No target, representation, ownership, or LIR authority enters EA-4 identity.
60. Dynamic-dictionary lifecycle remains fail-closed.

### Budgets and lifecycle

61. Every limit succeeds at exact charge and fails one below.
62. Every injected failure publishes no typestate.
63. Deep recursive/control canonicalization succeeds on a 512 KiB stack.
64. Late failure cleanup succeeds on the same stack.
65. All EA-3E and predecessor suites remain green.

### Production reachability and origin policy

66. The exact frozen production-origin producer census is independently
    reconstructed.
67. Only `DeclaredProtocolContract` has a named reachable frozen production
    insertion path.
68. The isolated primitive-fact checker reconstructs EA-1 facts and comparison,
    but cannot produce origin proof, discharge, evidence entry, or successor.
    Substituting an unrelated protocol whose contract contains the primitive
    facts and whose closed candidate conforms is still rejected.
69. An applicable production `DeclaredProtocolContract` fails with the exact
    stable unsupported-origin diagnostic.
70. A program with no applicable explicit claim remains eligible for
    `EffectAudited` publication after component, readiness, and all other gates.

### Definition-bound identities

71. Swapping completed behavior assignments between two definitions changes or
    rejects final program identity.
72. The same behavior-identity multiset under a different definition mapping
    produces different canonical program bytes.
73. Two definitions with equal-looking behavior retain two exact
    definition-entry bindings.
74. The correct component with the wrong entry ordinal under a definition is
    rejected.
75. Evidence-only change preserves every definition-bound behavior identity but
    changes evidence-manifest and final program identity.

### Exact pipeline cutoff

76. The canonical source route reaches `EffectAuditedMonoCatProgram` before
    stopping.
77. Production `lower_to_lir` cannot consume or open
    `CallableMaterializedMonoCatProgram` directly.
78. Production backend-legal and JIT routes cannot bypass EffectAudited or
    UsageLinearity authority.
79. `open_for_optimization` is unavailable to production callers at the
    materialized phase.
80. No nominal UsageAudited typestate can be minted.
81. The in-crate nonproduction backend test harness cannot construct a
    production phase artifact or be enabled as a public feature bypass.

### C2 cardinality, profile, and diagnostic corrections

82. One declaration used at two occurrences creates two distinct uses and two
    matching disposition records in a successful artifact, not a false
    bijection failure.
83. Two declarations with three total uses reconstruct the exact many-to-one
    use-to-declaration mapping.
84. A declaration with zero uses gets exactly one unused record; any declaration
    with at least one use gets none.
85. A maximal-unknown site is outside `ExplicitBoundUse` and creates no
    declaration, proof, or discharge.
86. A component-insensitive explicit claim is comparator-valid over a recursive
    completed component, while unsupported origin still prevents production
    publication.
87. Component-insensitive claims check totality independently, including
    rejection when observed `Totality::Unknown` is not accepted.
88. A recursive/control use with any nonmaximal ordered claim fails
    `UnsupportedCompletedContractProfile`.
89. A closed use with both unsupported origin and unsupported completed profile
    reports the frozen origin diagnostic under perturbed use, map, and worklist
    order.
90. An open use without admission proof reports
    `UnsupportedOpenProtocolAdmission`; with another failing use present,
    canonical explicit-use byte order selects the same diagnostic under every
    execution order.

## 16. Bounded implementation sequence

### EA-4-A — provenance and disposition authority

- implement the exhaustive source-backed origin registry;
- reconstruct exact frozen producer reachability separately from verifier and
  profile support;
- exhaustively check non-test origin insertion callers and reject producer-census
  drift;
- reconstruct final use/maximal-unknown/unused inventories;
- classify existing V1 claims, including `ComponentInsensitiveV1Claim`;
- stage policy outcomes in canonical explicit-use byte order;
- publish the supported/unsupported matrix as executable policy;
- add origin, disposition, and proof-source crucibles;
- publish no completed behavior or EffectAudited typestate.

### EA-4-B — completed behavior authority

- construct the combined callable/control dependency graph;
- compute finite canonical components and entry ordinals;
- publish component and completed behavior identities;
- construct completed definition summaries;
- add component, identity, equation, budget, and stack-safety crucibles;
- publish no final discharge or EffectAudited typestate.

### EA-4-C — discharge and publication

- construct final proof/discharge records;
- apply completed-profile support, the V1 comparator, and the frozen diagnostic
  precedence;
- construct the evidence manifest and final program identity;
- independently reconstruct the complete transaction;
- publish `EffectAuditedMonoCatProgram` atomically;
- seal the materialized-to-optimizer bypass;
- make EffectAudited the sole future UsageLinearityAudit input;
- add publication, pipeline, failure-injection, and full-regression crucibles.

Only EA-4-C may publish `EffectAuditedMonoCatProgram`. Stop each slice for
bounded adversarial review.

EA-4-A and EA-4-B are private transaction stages, not production typestates.
They MUST NOT publish `Ea4aReady*`, `Ea4bReady*`, raw component bundles, or any
artifact consumable by another compiler phase. Test inspection is through
borrowed fixture-only views that cannot be sealed or moved into C.

Origin policy, completed behavior, and final publication remain separate
authorities. EA-4-A may detect an unsupported claim, but EA-4-B component
closure must remain independently executable and testable over the same exact
EA-3E source. It MUST NOT assume every caller has a dischargeable claim or
derive component membership from origin success. EA-4-C alone combines the
results and refuses publication when A retained any unsupported applicable use.

## 17. Explicit exclusions and stop conditions

EA-4 does not add a new bound profile, proof producer, imported checker,
MasterGraph bridge, open-admission policy, UsageLinearity implementation,
optimizer change, representation decision, ownership plan, LIR/runtime/backend
behavior, Print/Panic/Never restoration, or dynamic-dictionary lifecycle.

EA-4-C's removal/test-gating of unaudited production entry points changes
reachability only; it does not alter optimizer, LIR, legalization, or JIT
semantics. Regression harness migration preserves those mechanisms under an
explicitly nonproduction boundary.

Stop an implementation slice rather than weakening the contract when:

- an applicable origin has no production verifier;
- an open use has no exact admission proof;
- a recursive/control claim uses any nonmaximal ordered dimension;
- combined component closure is incomplete or noncanonical;
- the public pipeline can bypass the required typestate;
- a budget or 512 KiB lifecycle crucible fails;
- independent reconstruction differs from staged authority.

These failures are successful fail-closed behavior. They do not authorize a
new profile or proof source inside EA-4.
