# EA-4 Final Effect-Audit Discharge and Publication

Status: implementation-grade contract; no production EA-4 implementation exists

Frozen input authority: `loom-v0.3.2-ea3e` at
`7d69eea54301f43cd7b71f96f12397ec9f5011c9`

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
`ExactAcyclic` summary, but cannot discharge an equation-dependent explicit
contract by comparing a shallow recursive marker.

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

### 3.1 Current origin/discharge matrix

| Origin kind | Current production source | EA-4 V1 validation | Supported applicable use | V1 result / diagnostic |
| --- | --- | --- | --- | --- |
| `DeclaredProtocolContract` | Caller-supplied summary through `insert_declared_contract`; exact topology/protocol binding only | No source-declaration witness or declaration checker exists | None | `UnsupportedInEa4V1(DeclaredProtocolContract)` |
| `VerifiedCertificate` | Variant tag only; no certificate payload, key, checker contract, or production constructor | No validation algorithm exists | None | `UnsupportedInEa4V1(VerifiedCertificate)` |
| `TrustedPrimitiveContract(p)` | Exact `PrimitiveId` plus the sealed EA-1 primitive registry retained by the bounds authority | Reconstruct EA-1 facts for `p`; collision-check registry bytes; require the V1 claim to contain those facts; bind the result to the exact declaration, protocol, and closed use | Origin validation is supported for closed complete/candidate uses; final V1 discharge additionally requires the completed-profile matrix below | Supported for `ApplicableCompleteMatched`; current equation-dependent candidate uses still fail `UnsupportedCompletedContractProfile`; open use fails `UnsupportedOpenProtocolAdmission` |
| `ImportedVerifiedContract` | Imported snapshot content is reconstructed and byte-checked | Import verifies preservation, not external truth; no importer/checker identity is retained | None | `UnsupportedInEa4V1(ImportedVerifiedContract)` |
| `ExplicitAdmission` | Variant tag only; no admission-policy record or verifier | No validation algorithm exists | None | `UnsupportedInEa4V1(ExplicitAdmission)` |

The trusted-primitive rule proves only that the explicit maximum is a lawful
upper bound for the exact sealed primitive facts. It does not prove that an
open protocol admits only that primitive. It MUST validate all of:

1. the origin kind contains the exact `PrimitiveId`;
2. the retained EA-1 registry equals an independent reconstruction in complete
   bytes as well as fingerprint;
3. the primitive arity and local operational facts reconstruct successfully;
4. `OperationalBoundProfileV1` accepts the declared maximum for those exact
   primitive facts;
5. the origin's related protocol equals both declaration and use protocol in
   local and complete canonical coordinates;
6. the use is closed and its completed candidate behavior independently
   satisfies the same bound;
7. the final proof record binds primitive, declaration, use, candidate behavior,
   profile, schema, registry bytes, and comparison result.

Primitive proof and candidate conformance remain separate checks. Passing one
does not imply the other.

### 3.2 Other possible sources

| Source found in the repository | Classification | EA-4 consequence |
| --- | --- | --- |
| EA-1 primitive registry | Production-verifiable local primitive authority | Used only by the narrow trusted-primitive closed-use rule |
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

The final inventory is a bijection across declarations, explicit uses, EA-3E
decisions, pending obligations, complete matches, inapplicability records,
maximal-unknown observations, and unused declarations. One site cannot be both
explicit and maximal unknown; one explicit use cannot have two dispositions.

Reject missing, extra, duplicate, stale, foreign, or noncanonical records;
occurrence/arm substitution; local/canonical protocol substitution; use-to-
declaration mismatch; a synthetic maximal-unknown obligation; and discovery of
an explicit use solely because a pending record exists.

## 5. Conformance and provenance are independent

### 5.1 Complete matched use

EA-4 reruns the comparison from retained declaration bytes and the exact EA-3E
refined `ExactAcyclic` behavior. It then validates an origin proof under the
matrix above. Both checks must succeed before one `CompleteMatchDischarge` is
created.

### 5.2 Known candidate conformance

EA-4 resolves every callable/control requirement into the completed component
authority described below. It compares only when V1 lawfully represents the
completed behavior, validates origin proof independently, and creates one
`CandidateConformanceDischarge`.

Under the frozen EA-3E classifier, every current
`ApplicableKnownCandidateConformance` is equation-dependent or conservative
unknown. The V1 matrix below represents neither form, so the origin verifier may
succeed but current finalization still fails with
`UnsupportedCompletedContractProfile`. The record variant is retained as the
complete final schema; no current production candidate obligation can mint it.

### 5.3 Open protocol provenance

An open use requires proof that the admission policy constrains every possible
runtime value to the declared maximum. One known candidate, a protocol shape,
a dictionary schema, or a declaration label is insufficient. The frozen source
has no such admission-policy authority. Therefore every currently applicable
open explicit use fails with `UnsupportedOpenProtocolAdmission`; no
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

## 6. V1 completed-profile matrix

| Completed behavior | Explicit V1 comparison | Publication without an applicable explicit claim |
| --- | --- | --- |
| `ExactAcyclic` | Supported through the frozen V1 comparator | Supported |
| Recursive callable equation entry | Unsupported: V1 contract bytes reject recursive expressions and name no completed component | Supported only after finite component closure, with no explicit discharge |
| Control-equation-dependent behavior | Unsupported: V1 names no control component/entry | Supported only after finite component closure, with no explicit discharge |
| Combined callable/control component | Unsupported for the same reason | Supported only after finite component closure, with no explicit discharge |
| `ConservativeUnknown` | Unsupported for an explicit claim, including an explicitly all-unknown claim | May remain a final conservative result only when no applicable explicit claim exists |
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
    schema_identity,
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

Prohibited inputs include raw arena IDs, pointers, allocation order, hash-map
order, diagnostic display names, target layout, representation, ownership, LIR,
runtime handles, and recursively embedded self-digests.

### 7.4 Completion meaning

Completion closes every callable/control equation reference into an internal
or external completed reference. It does not claim a closed-form solution or
termination. `ConservativeUnknown` and maximal-unknown terminals remain
explicit semantic uncertainty. A successfully completed summary contains no
unresolved local equation ID or pending equation requirement.

## 8. Identity layers

EA-4 defines four domain-separated bytes-first identities:

```text
CompletedOperationalComponentIdentity
    exact canonical bytes of one finite component

CompletedOperationalBehaviorIdentity
    component identity + exact entry ordinal + refined behavior/outcomes

EffectAuditEvidenceManifestIdentity
    proof, provenance, comparison, disposition, and discharge authority

EffectAuditedProgramIdentity
    source/profile/schema authority + ordered behavior identities
    + evidence-manifest identity
```

The first is component-internal authority; the latter three are the public
semantic layers required by EA-4.

Changing only evidence or provenance MUST leave completed behavior identity
unchanged and change the evidence manifest. Changing refined behavior,
endpoint outcomes, direct dependencies, component membership, or entry ordinal
MUST change behavior identity. Canonical definition identity and completed
behavior identity remain distinct.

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

Current V1 can construct `CompleteMatchDischarge` only through the supported
trusted-primitive closed-use rule. `CandidateConformanceDischarge` requires a
lawfully representable completed profile; the frozen EA-3E candidate domain is
equation-dependent or conservative unknown, so no current production instance
qualifies. Current V1 cannot construct an open discharge. Inapplicability is
architecturally supported only for production endpoint proofs; the frozen
production producer set is empty.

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

EA-4-C must remove or seal the current production materialized-to-optimizer
bypass. Because UsageLinearityAudit is not implemented, no fabricated
`UsageAudited` pass-through is permitted. If necessary, the public production
driver must stop at `EffectAuditedMonoCatProgram` until the usage checkpoint;
backend-only tests may use explicitly `#[cfg(test)]` helpers that cannot publish
production phase authority. Preserving the old public bypass is not an option.

## 12. Independent reconstruction and atomicity

Before publication, a fresh validator reconstructs from the retained EA-3E
input and sealed source authorities:

```text
all explicit and maximal-unknown uses
all final dispositions
all origin proofs and unsupported-origin absences
all operational comparisons
the combined dependency graph and SCC decomposition
all components, member ordinals, and references
all completed definition summaries and behavior identities
all discharges and inapplicability validations
the evidence manifest and final program identity
readiness counts and resource usage
```

The validator does not trust stored caches, local indexes, fingerprints,
candidate pending lists, component assignments, or caller-supplied bytes. It
compares complete reconstructed records and canonical bytes.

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
UnsupportedInEa4V1(origin_kind)
TrustedPrimitiveOriginMismatch
FixtureAuthorityInProduction
UnsupportedOpenProtocolAdmission
UnsupportedCompletedContractProfile
CompletedDependencyGraphMismatch
CompletedComponentMismatch
CompletedComponentCycleOrderMismatch
CompletedMemberCoordinateCollision
CompletedReferenceMismatch
UnresolvedEquationRequirement
CompletedDefinitionSummaryMismatch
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
```

Diagnostics may carry local IDs for explanation. Local IDs never enter stable
identity bytes.

## 15. Required crucibles

The implementation must provide at least these 65 executable crucibles.

### Source/discharge reconciliation

1. Every origin kind is classified explicitly.
2. A label without proof authority is rejected.
3. Fixture proof cannot enter production.
4. Imported but unverifiable evidence is rejected.
5. Unsupported origin has a stable structured diagnostic.

### Use dispositions

6. Every applicable complete match gets one final record.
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

13. Complete behavior match plus valid origin succeeds.
14. Complete behavior match plus invalid origin fails.
15. Candidate completed behavior satisfying a lawfully representable bound
    succeeds in an isolated conformance-unit fixture; current production
    equation-dependent candidates remain unsupported.
16. Candidate completed behavior violating bound fails.
17. Shallow recursive marker cannot discharge.
18. Unsupported recursive/control contract profile fails closed.
19. Open protocol with valid admission proof succeeds under an isolated
    nonproduction verifier fixture; current production remains unsupported.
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
37. Behavior change changes behavior identity.
38. Evidence-only change leaves behavior identity unchanged.
39. Evidence-only change changes evidence-manifest identity.
40. Definition identity and behavior identity remain distinct.

### Completed summaries

41. Exactly one completed summary exists per definition.
42. No unresolved equation requirement survives publication.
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

## 16. Bounded implementation sequence

### EA-4-A — provenance and disposition authority

- implement the exhaustive source-backed origin registry;
- reconstruct final use/maximal-unknown/unused inventories;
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
- construct the evidence manifest and final program identity;
- independently reconstruct the complete transaction;
- publish `EffectAuditedMonoCatProgram` atomically;
- seal the materialized-to-optimizer bypass;
- make EffectAudited the sole future UsageLinearityAudit input;
- add publication, pipeline, failure-injection, and full-regression crucibles.

Only EA-4-C may publish `EffectAuditedMonoCatProgram`. Stop each slice for
bounded adversarial review.

## 17. Explicit exclusions and stop conditions

EA-4 does not add a new bound profile, proof producer, imported checker,
MasterGraph bridge, open-admission policy, UsageLinearity implementation,
optimizer change, representation decision, ownership plan, LIR/runtime/backend
behavior, Print/Panic/Never restoration, or dynamic-dictionary lifecycle.

Stop an implementation slice rather than weakening the contract when:

- an applicable origin has no production verifier;
- an open use has no exact admission proof;
- V1 cannot express completed recursive/control behavior;
- combined component closure is incomplete or noncanonical;
- the public pipeline can bypass the required typestate;
- a budget or 512 KiB lifecycle crucible fails;
- independent reconstruction differs from staged authority.

These failures are successful fail-closed behavior. They do not authorize a
new profile or proof source inside EA-4.
