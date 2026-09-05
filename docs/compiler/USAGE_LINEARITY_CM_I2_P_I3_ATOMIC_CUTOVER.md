# UL-CM-I2-P / I3-CUTOVER: Atomic CallableTopology V5 and EffectAudit Migration

Status: C2-corrected documentation-only umbrella contract approved and frozen
by owner direction after adversarial review. No I2-P-A Rust, production V5
publication, EffectAudit migration, UsageLinearity, target, or backend
implementation is authorized by this document.

## 1. Frozen entry authority

This contract begins at the clean freeze commit and annotated tag:

```text
e330ae2e28f7c79ee0d11447f7eb4f3ebaae15a7
Freeze private prospective CallableTopology V5 authority

loom-v0.3.2-ul-cm-i2b-d
```

The implementation source under review was frozen at:

```text
153872cfe63d703a75f664dc4e3ba2a022da4b6c
Harden private CallableTopology V5 reconstruction
```

The following authorities remain frozen and are predecessors, not material to
be redesigned in this checkpoint:

```text
UL-CM-I1 source/declaration authority
UL-CM-I2A executable-specialization identity grammar
UL-CM-I2B-A occurrence-local origin replay
UL-CM-I2B-B subject requirements
UL-CM-I2B-C-R1 candidate/protocol meets
UL-CM-I2B-D-R3 private prospective topology and SCC authority
EffectAudit EA-1 through EA-4 semantic rules
production UsageLinearityAuditUnavailable cutoff
target and backend typestates
```

## 2. Goal

Define the only legal production cutover from:

```text
CallableMaterialization publishes CallableTopology V4
    -> EffectAudit consumes V4-bound authority
```

to:

```text
CallableMaterialization publishes exact successful CallableTopology V5
    -> EffectAudit consumes exact V5 source authority
    -> EffectAudit derives operational equations from V5 behavior only
```

The production switch is atomic. There may be private preparation and review
commits, but there may be no checked-in production state in which the canonical
pipeline cannot reach `EffectAuditedCompilation`.

## 3. Non-goals

This contract does not authorize or specify:

```text
UsageLinearity implementation
generic source syntax or generic monomorphization
adapter execution
new EffectAudit semantic rules
new primitive semantics
open-protocol admission policy
MasterGraph or Lean integration
representation classification
ownership lowering
LIR, JIT, AOT, or backend changes
target selection changes
dual selectable V4/V5 production modes
```

The private V5 derivation may still reject current language forms under its
frozen V1 eligibility policy. This checkpoint does not weaken blockers merely
to make a fixture publishable.

## 4. Current source boundary

The current production source establishes these facts:

1. `CallableMaterializedMonoCatProgram::callable_topology()` returns the V4
   `CallableTopology` retained in `MonoCatModule`.
2. `EffectAuditPipeline::run` consumes a monomorphized program, performs
   evidence erasure and semantic typing, runs callable materialization, and
   passes the V4-bearing artifact into `EffectAuditPreparationSession::begin`.
3. EA-3B V2 retains `ExactCallableTopologyWitness`, whose complete canonical
   bytes and fingerprint are the exact V4 source.
4. EA-3B V2 is not a schema-neutral alias. It must not be relabeled as a V5
   witness.
5. `EffectAuditedMonoCatProgram` is published only by EA-4-C, and the public
   `EffectAuditedCompilation` exposes its stable program/evidence identities
   and bounded census without exposing raw authority.
6. The production pipeline stops with
   `UsageLinearityAuditUnavailable { effect_audited }` before any physical
   phase.
7. The frozen I2B-D-R3 artifact remains private and has no production consumer.

The migration must preserve all seven facts except the explicit replacement of
the V4 predecessor by the reviewed V5 successor.

## 5. Two distinct V5 witnesses

The cutover requires two related but noninterchangeable witnesses.

### 5.1 Exact source witness

Conceptually:

```rust
struct ExactCallableTopologyV5SourceWitness {
    schema_version: CallableTopologySchemaVersion,
    topology_identity: StableProspectiveCallableTopologyIdentityV5,
    canonical_source_bytes: Box<[u8]>,
    fingerprint: CallableTopologyV5Fingerprint,
}
```

The exact witness binds the complete successful V5 semantic source consumed by
EffectAudit. Its canonical bytes include every semantic family required by the
frozen successful V5 identity, including usage/provenance authority that does
not affect operational graph equations.

It excludes validation adjuncts that the frozen I2B-D contract already declares
nonsemantic:

```text
derived lookup indexes
readiness counters and reports
reconstruction work counters
terminal V4 correspondence reports
arena-local identities
allocation order
diagnostic display data
```

Those adjuncts remain inseparable validation material on the published source
artifact, are independently reconstructed, and must fail closed when tampered.
They do not enter the exact semantic source witness twice.

The digest is only an index hint. Equality requires equal schema, stable
identity, and complete canonical bytes.

The exact witness is a commitment to the successful semantic source, not an
outer artifact encoding. Its canonical bytes must not contain:

```text
the exact witness itself;
the behavior witness;
the source/behavior binding;
the callable-materialized outer artifact identity;
validation adjuncts or the terminal V4 report.
```

### 5.2 Behavior witness

Conceptually:

```rust
struct CallableBehaviorTopologyWitnessV5 {
    schema_version: CallableBehaviorTopologySchemaVersion,
    call_occurrences: Box<[BehaviorCallOccurrenceV5]>,
    concrete_relations: Box<[ConcreteBehaviorCallRelationV5]>,
    open_relations: Box<[OpenBehaviorCallRelationV5]>,
    graph: LanguageCallGraphV5,
    scc_records: Box<[CallableBehaviorSccRecordV5]>,
    condensation: CallableBehaviorCondensationV5,
    canonical_bytes: Box<[u8]>,
    fingerprint: CallableBehaviorTopologyFingerprintV5,
}
```

The behavior witness answers only:

```text
which runtime call occurrence may execute;
which exact callable owner it may reach;
which typed semantic protocol remains open;
which language call form produced the relation;
which behavior vertices form each SCC;
which SCC dependencies and deterministic condensation order exist.
```

Its vertex universe contains every callable owner in the successful V5 source,
including an isolated definition with no incoming or outgoing call relation.
The graph is not defined as an edge set alone. An empty program and one isolated
identity definition therefore have different behavior bytes, graph authority,
and SCC inventories.

It includes the frozen seven-way call-kind distinction and exact stable
owner/occurrence identities needed to avoid collapsing language semantics.
Parallel occurrence relations remain distinct. Only adjacency may deduplicate
identical source/target vertices for SCC computation.

It excludes:

```text
candidate origins and origin provenance
usage guarantees and usage requirements
capture contracts and capture provenance
protocol-meet evidence and mismatch normal forms
declaration-producer and rule-producer registries
eligibility policy and blockers
evidence manifests and final EffectAudit proof records
derived indexes, readiness, and work counters
terminal V4 correspondence
```

The behavior witness is derived from the successful V5 semantic authority, not
from V4 and not from `MonoCatModule` graph discovery. Independent reconstruction
must reproduce it from the exact V5 source and compare complete canonical bytes.

Every stable identity embedded in the behavior witness must itself have a
transitively behavior-only canonical grammar. Owner, occurrence, target,
protocol, graph, SCC, and condensation identities may not conceal origins,
requirements, capture provenance, declaration/rule producers, eligibility, or
evidence inside a nested full-source identity.

The behavior witness must not contain the exact-source witness or the
source/behavior binding.

## 6. Required witness relationships and identity layers

The successful published V5 artifact owns both witnesses and proves:

```text
exact V5 source
    -> exactly one canonical behavior projection

behavior projection
    -> independently reconstructed graph/SCC/condensation authority

exact source witness
    + behavior witness
    -> one source/behavior binding record
```

The complete acyclic dependency graph is:

```text
SuccessfulCallableTopologyV5SemanticAuthority
    = frozen Eligible I2B-D semantic authority
      excluding witnesses, binding, readiness, reconstruction, and V4 report

ExactCallableTopologyV5SourceWitness
    = witness(SuccessfulCallableTopologyV5SemanticAuthority)

CallableBehaviorTopologyWitnessV5
    = behavior_projection(SuccessfulCallableTopologyV5SemanticAuthority)

CallableSourceBehaviorBindingV5
    = bind(
          ExactCallableTopologyV5SourceWitness,
          CallableBehaviorTopologyWitnessV5
      )

CallableMaterializedMonoCatProgramV5
    = owns the semantic authority, both witnesses, their binding,
      and independently validated adjuncts
```

Construction dependencies run only:

```text
successful semantic source
    -> exact-source and behavior witnesses
    -> source/behavior binding
    -> owning artifact
```

The semantic source's own canonical bytes contain no downstream witness,
binding, outer-artifact, readiness, reconstruction, or V4-report identity. No
reverse canonical dependency from downstream authority may enter the semantic-
source identity. Witness and binding construction occur only after the
successful semantic source seals.

The binding record must contain complete identities and canonical bytes for both
sides or domain-separated identities whose validation compares the complete
bytes. Digest equality alone never authorizes a binding.

When two complete, valid, successful, `Eligible`, behavior-equivalent V5 sources
differ only in usage/provenance authority, the change must:

```text
change ExactCallableTopologyV5SourceWitness;
preserve CallableBehaviorTopologyWitnessV5;
preserve operational SCC and equation identities;
change the final V5-bound EffectAuditedProgramIdentity.
```

Changing a runtime-call possibility, open semantic protocol, call kind, exact
target, or occurrence identity must change the aggregate behavior witness and
aggregate operational authority. Every record in the affected behavior closure
changes. Records outside that closure remain byte-stable.

### 6.1 Source-bound envelopes versus behavior-derived records

EffectAudit freezes two distinct identity layers:

```text
EffectAuditV5SourceBindingIdentity {
    exact_source_witness,
    source_behavior_binding,
}

EffectAuditOperationalBehaviorAuthorityV3
    = aggregate owning behavior envelope
```

Every EA stage artifact owns or inherits both layers inseparably. Its stage
envelope may bind the exact source identity. The operational behavior authority
owns the complete behavior witness, frozen operational schema/profile
authority, canonical local behavior slices, completed local operational
records, and dependency/condensation authority applicable at that stage.

The aggregate operational authority is an owning reconstruction envelope. Its
identity must not be embedded directly as a canonical parent seed in every
local SCC, equation, control, endpoint, or completed-component identity.

A stage envelope or final program identity may change under a valid
usage/provenance-only source mutation. The behavior-derived semantic records
must remain byte-identical. Exact-source binding may not become an indirect
parent seed for those records merely because both identities are fields of one
owning stage object.

### 6.2 Canonical local behavior slices

Local operational identity is authorized through canonical behavior
projections equivalent to:

```text
DefinitionBehaviorSliceV3
CallableSccBehaviorSliceV3
ControlOccurrenceBehaviorSliceV3
EndpointOccurrenceBehaviorSliceV3
```

The exact type inventory and record grammar belong to the later I3-A/I3-B
contracts. This umbrella freezes the following rules for every local slice:

```text
it is a canonical projection of the complete behavior witness;
it is independently reconstructible from that witness;
it is complete for the local operational record it authorizes;
it is ordered by complete stable semantic bytes;
it is transitively behavior-pure;
it binds the exact frozen operational schema/profile authority;
it excludes exact-source, provenance, usage, capture, eligibility, and evidence
    authority;
it excludes the aggregate behavior-witness identity, aggregate operational-
    envelope identity, exact-source binding identity, and final stage/program
    identity as canonical parent seeds.
```

A callable-SCC slice includes exact SCC members; source-owned internal and
external concrete call relations; source-owned open dependencies; exact
occurrence and call-kind authority; relevant control/iteration coordinates;
and the applicable operational schema/profile identity.

A concrete or open call relation belongs to the local slice of its source SCC
or component. Incoming-edge lookup indexes are derived validation data and do
not by themselves enter the target component's local identity.

Local operational records derive from:

```text
their exact local behavior slice;
frozen operational schema/profile authority;
their existing local semantic inputs.
```

Aggregate operational authority derives from:

```text
the complete behavior witness;
ordered local-slice identities;
ordered completed local operational identities;
dependency and condensation authority.
```

No dependency arrow runs from the aggregate operational identity back into a
local slice or local operational identity.

### 6.3 Affected behavior closure

```text
AffectedBehaviorClosure(change)
    = every local behavior slice whose canonical content changes
      + every operational record whose frozen identity directly or transitively
        depends on one of those changed slices
```

A component is not unaffected merely because its source body did not change; a
semantic dependency on a changed slice places it in the closure. Conversely, a
disconnected component outside the dependency closure must not churn because
the aggregate behavior-witness identity changed.

For a non-cycling source-owned relation `A -> B` whose change does not alter
SCC membership or B's semantic dependency authority, A's slice and the
condensation/aggregate authority change while B's local slice and records may
remain stable. If the change creates a cycle, changes SCC membership, or
changes B's semantic dependency authority, every newly affected SCC/member
record changes.

The normative mutation consequences are:

| Mutation | Exact-source envelope | Aggregate behavior authority | Local operational records |
| --- | --- | --- | --- |
| Usage/provenance-only change between valid `Eligible` sources | changes | unchanged | all unchanged |
| Behavior change inside SCC A | changes | changes | A and its semantic dependency closure change |
| Source-owned outgoing `A -> B` changes without SCC/dependency impact on B | changes | changes | A changes; B remains stable |
| Edge change alters SCC partition | changes | changes | every changed SCC/member identity changes |
| Frozen operational schema/profile changes | may change | changes | every governed record changes |
| Readiness/resource counter only | unchanged | unchanged | unchanged |
| Validation index only | unchanged | unchanged | semantic records unchanged; tampering rejects |

## 7. Production V5 materialization authority

The private I2B-D outcome remains a sum:

```text
Eligible
Blocked
```

Only `Eligible` may become a production callable-materialized artifact. A
blocked result returns a structured callable-materialization failure retaining
its canonical blockers for diagnostics; it cannot enter EffectAudit.

The production artifact must own inseparably:

```text
MonoCatModule
StructureGraph
complete successful CallableTopology V5 semantic authority
ExactCallableTopologyV5SourceWitness
CallableBehaviorTopologyWitnessV5
source/behavior binding
independently reconstructed validation adjuncts
exact derivation and eligibility profiles
```

It must not expose a raw-parts, mutable-topology, unchecked constructor,
serialization, `Default`, or caller-minted proof API. The pass that computes and
validates successful V5 is the sole constructor authority.

The cutover may retain the public typestate name
`CallableMaterializedMonoCatProgram` if changing it would add no proof value,
but after cutover that name must mean V5 exclusively. It may not contain a V4/
V5 enum or configuration-selected topology.

The complete typed V5 semantic source is continuous ownership authority, not a
temporary input discarded after witness construction:

```text
CallableMaterializedMonoCatProgramV5
    is consumed into EffectAudit

every EffectAudit preparation/resolution/finalization stage
    retains the same owning sealed typed V5 source

EffectAuditedMonoCatProgramV5
    owns that typed V5 source plus completed EffectAudit authority

future UsageLinearityAudit
    consumes the retained typed V5 source from EffectAudited
```

The exact source witness proves canonical identity but is not a substitute for
typed semantic query authority. No later phase may reconstruct requirements
from MonoCat, decode canonical identity bytes as an unofficial serialization,
rerun CallableMaterialization, import V4, or attach caller-supplied semantic
tables.

## 8. Private implementation preparation after narrow contract review

This umbrella contract does not authorize those types directly. After this
umbrella freezes, a narrow `UL-CM-I2-P-A` contract must first freeze their exact
canonical grammar, resource budgets, failure stages, and consuming surface.
Only after that separate review may implementation begin behind private types:

```text
PrivateCallableMaterializedV5Candidate
PrivateEffectAuditV5Adapter
PrivateEffectAuditedV5Candidate
V4V5OperationalEquivalenceReport
```

These types must be construction- and inspection-private to their owning
modules. They cannot enter the public pipeline, optimizer, physical phases, or
`EffectAuditedCompilation`.

The V5 derivation must produce one retained successful authority. The migration
must not run a second semantically independent V5 constructor merely to feed
EffectAudit. Independent validators reconstruct expected bytes but do not mint
a competing source artifact.

Private implementation commits are legal only while production remains
completely on V4. Review boundaries may therefore be separate without creating
a broken production pipeline.

## 9. EffectAudit V5 predecessor adapter

The adapter consumes the sole owning sealed private V5 candidate through a
pass-private capability. Validation may borrow fields internally, but the phase
transition moves the authority forward and cannot leave two independently live
authoritative owners. It must validate:

```text
the exact source witness matches the complete successful V5 source;
the behavior witness is the unique independent projection of that source;
the source/behavior binding is exact;
all stable owner, occurrence, target, protocol, SCC, and condensation identities
    resolve within the retained V5 artifact;
the source outcome is Eligible;
all retained validation adjuncts independently reconstruct;
no V4 record was used to construct either witness.
```

It produces one versioned EffectAudit predecessor that retains the complete
typed V5 source, exact source witness, source/behavior binding, and validation
adjuncts while exposing only behavior authority to operational graph/SCC/
equation construction.

No EffectAudit stage may inspect usage requirements, origins, captures,
eligibility, blockers, or meet evidence to decide operational recursion,
reachability, structural composition, or equation identity.

EffectAudit finalization retains the complete typed V5 source and its exact
witness so the final program identity names its complete predecessor artifact
and future UsageLinearity receives typed pre-UL authority.

## 10. EA-1 through EA-4 reconstruction

The V4-bound EffectAudit authorities are historical current-production
authorities. They remain valid for regression and must not be relabeled.

The V5 migration creates versioned successors where source-binding bytes or
types change. It preserves one frozen EffectAudit semantic kernel:

```text
one EffectAudit semantic kernel
    + private/test V4 regression adapter
    + V5 production adapter after cutover
```

During private migration both adapters may feed the same internal semantic
machinery. Do not copy the semantic rules into separate V4 and V5
implementations. After cutover the V4 adapter is regression-only. A public or
production-selectable generic predecessor interface is forbidden.

Each V5 EA stage is an owning source-bound envelope. The envelope advances the
same typed V5 source and `EffectAuditV5SourceBindingIdentity`; the semantic
kernel independently projects canonical local behavior slices from the
complete behavior witness. It derives local operational records only from the
exact applicable slice, frozen operational schema/profile authority, and the
stage's existing local semantic inputs. The aggregate operational authority
then owns those results without becoming their canonical parent seed.

### EA-1 — local operational semantics

Reexecute the frozen exhaustive local-node/primitive census. Preserve the same
local effect, failure/totality, resource, and control semantics. Bind the
resulting authority to the V5 predecessor schema without importing topology
usage/provenance fields.

### EA-2 — structural composition

Reconstruct structural regions from `MonoCatModule` and validate their exact
correspondence with V5 behavior occurrences. Preserve ordered composition,
choice isolation, iteration structure, and existing endpoint semantics.

### EA-3A — call resolution

Resolve direct, candidate, recursive-current, traversal, and open dependencies
from the behavior witness. Do not rediscover candidates from signatures or
reuse V4 ordinals. Preserve the seven-way V5 call-kind authority even when
multiple kinds project to one historical V4 category.

### EA-3B V3 — canonical operational SCC authority

Create a versioned successor to EA-3B V2. V3 must retain:

```text
complete sealed typed V5 callable source
EffectAuditV5SourceBindingIdentity
EffectAuditOperationalBehaviorAuthorityV3
canonical operational SCC records
definition/member indexes
condensation dependencies
deterministic sink-first resolution order
```

The source-binding identity proves predecessor identity. Only the complete
behavior witness and its independently reconstructed canonical local slices
define vertices, edges, SCC membership, condensation, and local operational
records. The V3 aggregate authority owns those results; its identity is not a
local-record seed. The V3 outer envelope may change with exact-source-only
authority without reminting its behavior-derived SCC records. V3 must not
accept a V4 `CallableTopologyFingerprint`, `ExactCallableTopologyWitness`, or
V4 arena identifier as authority.

### EA-3C — recursive equations

Rebuild finite recursive equations over V3 SCC authority. Preserve the frozen
least-fixed-point semantics, open-dependency treatment, resource bounds,
iterative traversal, and stack-safety rules.

### EA-3D — control resolution

Reconstruct control summaries and recursive-current authority from V5-bound
equations. Preserve process-fatal versus recoverable-failure distinctions and
all existing control proof limits.

### EA-3E — endpoint refinement

Reconstruct endpoint reachability, nonreturning refinement, propagation, and
applicability against the V5 source/behavior binding. Do not let usage-only V5
authority prune an operational endpoint.

### EA-4 — finalization

Reexecute source reconciliation, final disposition, completed behavior,
evidence-manifest, definition-binding, readiness, and independent reconstruction
gates. Publish a fresh V5-bound `EffectAuditedMonoCatProgram` only after every
predecessor comparison succeeds.

The published result owns the same sealed typed callable source that entered
EffectAudit:

```rust
struct EffectAuditedMonoCatProgramV5 {
    callable_source: SealedCallableMaterializedV5Authority,
    effect_audit: CompletedEffectAuditAuthorityV5,
    identity: EffectAuditedProgramIdentityV5,
}
```

This is a conceptual ownership shape, not the final I2-P-A canonical record.
There is no witness-only or detached-table handoff to future UsageLinearity.

## 11. EffectAudited identity versioning

The V5 migration must mint a new identity domain/version for the final program.
The current V4-bound `EffectAuditedProgramIdentity` bytes remain historical
authority and cannot be decoded as the successor.

The successor identity depends on:

```text
exact V5 source witness identity and complete canonical bytes;
source/behavior binding identity;
V5-bound profile and schema authority;
canonical completed operational components;
definition-to-behavior bindings;
evidence manifest identity;
all other frozen EA-4 semantic identity inputs.
```

It does not depend on:

```text
V4 topology bytes or fingerprint;
V4/V5 equivalence report;
validation counters or resource budgets;
arena IDs or allocation order;
target or physical representation;
LIR or backend artifacts.
```

Operational SCC, equation, control, endpoint, and completed-behavior identities
depend on their exact canonical local behavior slices, frozen operational
schema/profile authority, and existing local semantic inputs. They must not
change when only excluded V5 usage/provenance fields change between two
complete valid `Eligible` sources. Aggregate behavior mutation changes
aggregate operational authority and every record in the affected behavior
closure; records outside that closure remain byte-stable.

## 12. V4/V5 operational equivalence gate

Before production cutover, run the frozen V4 pipeline and the private V5 pipeline
over a controlled corpus that covers every implemented callable form.

Project V5 behavior into the historical V4 comparison domain exactly as frozen
by I2B-D:

```text
ApplyStatic and TailCallToDefinition
    -> V4 Direct

TailSelfRecurrence and CurrentClosureInvocation
    -> V4 RecursiveCurrent

OrdinaryIndirectEval
    -> V4 Indirect

OptionTraversalCallback and VectorTraversalCallback
    -> corresponding V4 traversal occurrence
```

The two versioned results are compared through one migration-only semantic
normal form:

```text
EffectAuditOperationalEquivalenceProjectionV1 {
    canonical definition correspondence;
    normalized call-occurrence and target relations;
    normalized operational SCC membership and dependencies;
    ordered effect expressions;
    ordered recoverable-failure expressions;
    resource expressions;
    totality;
    projection completeness;
    normalized recursive callable equations;
    normalized control equations;
    may-failure known cases and unknown marker;
    endpoint facts and applicability dispositions;
    final semantic disposition per definition and use;
}
```

The projection excludes:

```text
V4 and V5 source-witness identities;
EA source-envelope identities;
V4/V5 schema-version wrappers;
evidence-manifest and final program identities;
arena-local and numeric equation IDs;
resource counters and budgets;
the equivalence report itself.
```

Version-specific coordinates translate through an exact bidirectional
comparison relation:

```text
V4 canonical definition/member/use coordinate
    <-> exact V5 owner/member/occurrence coordinate
```

Recursive and control references normalize to semantic component/member
coordinates, structural occurrence path, equation role, and dependency role.
They are not compared through numeric equation IDs or version-bound equation-
set identities.

The comparison must be bidirectional and cover:

```text
definition universe
call occurrence multiplicity and structural paths
direct targets
closed candidate target sets
open semantic protocol dependencies
call graph edges
Iterate sites
SCC members and completeness
completed EffectAudit summaries and final dispositions
```

Candidate order is normalized in stable V5 owner identity before comparison.
V4 allocation/ordinal order is never V5 authority.

The equivalence report is a migration gate and regression artifact only. It is
not an input to any V5 or EffectAudit semantic identity and cannot repair either
side.

Success proves:

```text
V4 operational projection canonical bytes
    ==
V5 operational projection canonical bytes
```

It never claims equality of the intentionally version-distinct V4 and V5
EffectAudit identities. A reminted report leaves both source artifacts and both
operational projections unchanged.

## 13. Atomic production cutover

All preparatory implementation remains private. The one production cutover
changes these authorities together:

```text
CallableMaterialization publishes successful V5 exclusively;
CallableMaterializedMonoCatProgram exposes V5 exclusively;
EffectAuditPreparationSession accepts the V5-bearing artifact exclusively;
EA-3B V3 replaces V2 in the production path;
EA-1 through EA-4 use V5-bound predecessor identities;
EffectAuditFinalization publishes the fresh V5-bound final identity;
EffectAuditPipeline retains one complete canonical phase sequence;
CompilerPipeline::audit_effects reaches EffectAuditedCompilation;
CompilerPipeline::lower_to_lir still returns UsageLinearityAuditUnavailable;
V4 construction and EffectAudit consumption become regression-only.
```

The cutover must be one reviewable production commit or one atomic merge whose
individual parents never become the canonical production branch.

No feature, environment variable, target property, optimizer configuration, or
runtime option may select V4 versus V5.

## 14. Forbidden intermediate states

No committed production state may have:

```text
CallableMaterialization emitting only V5 while EffectAudit accepts only V4;
CallableMaterialization publishing both V4 and V5 for caller selection;
EffectAudit accepting both predecessors through an enum or generic bypass;
V5 behavior reconstructed from MonoCat while full V5 is merely retained;
EA-3B V2 relabeled as V3 without a new witness grammar;
V4 bytes entering a V5 or V5-bound EffectAudit identity;
eligible behavior-equivalent usage/provenance-only changes reminting operational
    SCC/equation/component identity;
any behavior mutation preserving aggregate operational authority;
an affected SCC/equation/component identity surviving its behavior dependency
    change, except for equal complete semantic content;
EffectAudited publication before exact source and behavior binding validation;
physical phases reachable before UsageLinearity exists.
```

## 15. V4 after cutover

After the atomic switch, V4 may remain only in test-only or private regression
modules needed for controlled equivalence. It must not be:

```text
returned by a production typestate;
accepted by a production EffectAudit constructor;
selected by configuration;
used as fallback when V5 blocks;
used to seed V5 ordering or identity;
used to authorize a production artifact.
```

When the migration corpus and retention period are complete, removing V4 is a
separate housekeeping checkpoint. This contract does not require immediate
deletion if doing so would erase useful regression evidence.

## 16. Atomic failure semantics

Every private and production transition fails closed before publishing its
successor. Required structured failures include:

```text
V5 outcome blocked
exact-source witness mismatch
behavior-witness mismatch
source/behavior binding mismatch
digest equality with unequal canonical bytes
missing, extra, duplicate, or noncanonical behavior occurrence/relation
foreign owner, target, protocol, SCC, or condensation identity
usage/provenance data present in behavior witness
V4 authority entering V5 reconstruction
EA predecessor version mismatch
V4/V5 operational disagreement before cutover
final V5 source binding mismatch
resource budget exhaustion or arithmetic overflow
```

Failure preserves the previous artifact and publishes no partial V5 materialized,
EA-stage, EffectAudited, UsageLinearity, or physical typestate.

## 17. Resource and stack-safety contract

Witness projection, independent reconstruction, equivalence comparison, and
every migrated EA stage must have separate checked resource budgets.

At minimum meter:

```text
source bytes visited
behavior occurrences and relations
owner/protocol lookups
graph vertices and adjacency
SCC records and memberships
condensation dependencies
canonical bytes encoded and compared
independent reconstruction work
V4/V5 comparison work
aggregate work
```

Every counter uses checked arithmetic. Exact-limit success, one-under failure,
and arithmetic-overflow rejection are required. Work counters and limits remain
validation authority and never enter semantic identity.

All adversarial graph/expression walks and destruction of large temporary
authority must be iterative or otherwise proved safe on a 512 KiB thread stack.

## 18. Required contract crucibles

Implementation review must include at least:

1. An empty program publishes one exact V5 witness, one empty behavior witness,
   and reaches a V5-bound empty `EffectAuditedCompilation`.
2. One isolated callable definition with no call edge produces one behavior
   vertex and one singleton SCC and cannot equal the empty-program witness.
3. Every frozen V5 call kind enters the behavior witness distinctly.
4. Parallel occurrences remain distinct while SCC adjacency deduplicates.
5. Open dependencies retain exact semantic protocol identity and create no fake
   target.
6. Calls below Iterate enter behavior graph and SCC authority.
7. Two complete valid `Eligible` sources differing only in candidate origin have
   different exact source/final identities and equal behavior, SCC, and equation
   bytes.
8. Two complete valid `Eligible` sources differing only in a behavior-equivalent
   usage guarantee have the same separation.
9. Two complete valid `Eligible` sources differing only in capture provenance
   have the same separation when runtime call behavior is unchanged.
10. Changing a call target changes exact source, behavior, SCC/equation authority
   where applicable, and final program identity.
11. Changing an open semantic protocol changes both witnesses and downstream
    operational authority.
12. Tampered full-source bytes reject even when the digest matches.
13. Tampered behavior bytes reject even when the digest matches.
14. Pairing exact source from one artifact with behavior from another rejects.
15. Missing, extra, duplicated, or noncanonically ordered behavior relations
    reject independently.
16. Inserting usage, origin, capture, eligibility, or evidence bytes into the
    behavior witness rejects its canonical grammar.
17. Every identity nested in the behavior witness independently proves
    behavior-pure transitive content.
18. EA-3B V3 rejects V4 witness bytes, V4 fingerprints, and local V4 IDs.
19. EA-3B V2 remains byte-stable for regression fixtures and cannot enter the V5
    production path.
20. V5 operational SCCs are reconstructed only from canonical local behavior
    slices independently projected from the complete behavior witness.
21. A valid `Eligible` usage-only mutation cannot change operational SCC,
    equation, control, endpoint, or completed-component identity.
22. A behavior mutation changes aggregate operational authority and every
    record in the defined affected behavior closure while preserving records
    outside that closure.
23. Fresh EA-1 through EA-4 reconstruction matches frozen semantics on all
    controlled V4/V5-equivalent fixtures.
24. The V4/V5 comparison covers definitions, occurrences, targets, candidates,
    opens, Iterate, graph, SCCs, completed summaries, and dispositions in both
    directions.
25. Equal operational content under different local IDs and opposite candidate/
    SCC allocation order produces equal equivalence-projection bytes.
26. V4/V5 disagreement blocks the migration gate but cannot change either
    artifact.
27. Independently change one failure case, totality value, control equation, and
    endpoint disposition; each must change the normalized projection.
28. A source/provenance-only V5 change preserves the operational projection.
29. Reminting the equivalence report leaves both source artifacts and projection
    bytes unchanged.
30. The V4/V5 report is absent from every semantic identity encoding.
31. The final V5-bound program identity differs by domain/version from the
    historical V4-bound identity even for equivalent behavior.
32. The final identity binds the exact full V5 source witness and retains the
    same typed source authority for future UsageLinearity.
33. Every migrated stage rejects a predecessor from the wrong source artifact.
34. Every failure-injection point publishes no partial successor.
35. A blocked V5 outcome cannot enter EffectAudit and cannot fall back to V4.
36. Production source contains exactly one callable-materialization-to-
    EffectAudit path after cutover.
37. Production source contains no V4/V5 mode switch or dual constructor.
38. External code cannot construct, mutate, clone proof authority, deserialize,
    or open the V5/EA typestates.
39. `CompilerPipeline::audit_effects` reaches the new
    `EffectAuditedCompilation` through the exact phase chain.
40. `lower_to_lir` still stops with the structured
    `UsageLinearityAuditUnavailable` carrying that exact result.
41. Optimizer, target, representation, ownership, LIR, runtime, JIT, and AOT
    remain unreachable from production.
42. All witness/reconstruction/equivalence budgets accept exact measured limits,
    reject one below, and reject checked overflow.
43. A 16,384-vertex acyclic chain and one large SCC succeed on a 512 KiB stack;
    late failure and drop remain stack-safe.
44. Local arena renumbering, allocation order, map iteration order, and query
    order preserve every stable identity and canonical byte string.
45. Equal digests with unequal complete bytes fail closed at every new identity
    boundary.
46. Each EA stage owns the same typed V5 source while behavior-derived records
    exclude the source-envelope identity from their canonical seeds.
47. The V4 regression and V5 production adapters execute one shared semantic
    kernel and cannot select different rule implementations.
48. With disconnected SCCs A and B, mutating one call relation wholly within A
    changes the exact source, aggregate behavior authority, A's local slice, and
    A's affected records while B's slice and local records remain byte-identical.
49. Two complete valid `Eligible` sources differing only in candidate
    provenance, a behavior-equivalent usage guarantee, or capture provenance
    have different exact witnesses, source-bound EA envelopes, and final
    program identities but identical behavior witnesses, local slices, and all
    operational component identities.
50. Changing a non-cycling source-owned `A -> B` relation changes A's slice,
    condensation, and aggregate authority without churning B solely because an
    incoming index changed. A separate edge mutation that changes the SCC
    partition changes every genuinely affected SCC/member authority.
51. A reminted local operational record whose canonical bytes contain the
    complete behavior-witness identity or aggregate operational-authority
    identity rejects independent validation.
52. Removing, adding, duplicating, or substituting one member, occurrence,
    internal relation, external relation, open dependency, or control
    occurrence in a reminted local slice rejects reconstruction from the
    complete behavior witness.

## 19. Development sequence and next authorization

Freezing this umbrella contract authorizes only one narrower documentation
checkpoint:

```text
UL-CM-I2-P-A CONTRACT
Private production-shaped V5 artifact and witness pair
```

That contract must freeze before Rust:

```text
exact domain separators and schema versions;
exact canonical field and section order;
complete behavior owner/vertex universe;
record tags for every call and relation kind;
canonical ordering and duplicate rules;
source-witness self-exclusion and acyclic dependencies;
behavior-pure nested identity grammars;
source/behavior binding grammar;
validation-adjunct identities;
exact numeric limits and aggregate accounting;
failure-injection boundaries;
bounded-stack lifecycle cases;
private consuming transition surface.
```

Only after the narrow I2-P-A contract passes adversarial review may the larger
implementation sequence proceed in these bounded slices:

```text
I2-P-A implementation
    private production-shaped V5 artifact and exact/behavior witnesses

I3-A
    private EffectAudit V5 predecessor adapter and EA-3B V3 source/SCC authority

I3-B
    private fresh EA-1 through EA-3E reconstruction over V5 behavior

I3-C
    private EA-4 finalization and fresh V5-bound EffectAudited identity

I3-D
    complete controlled V4/V5 operational-equivalence gate

I3-E
    one atomic production typestate cutover; V4 becomes regression-only
```

Each private slice stops for review. None may create a production consumer.
`I3-E` is the only slice allowed to change the canonical production predecessor.

## 20. Validation matrix for future implementation

Every implementation slice runs its focused tests plus:

```powershell
$env:CARGO_TARGET_DIR='C:\Users\gregg\Loom-target-compiler-msvc'
$env:CARGO_BUILD_JOBS='2'

cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2 `
    -- --test-threads=1

cargo +stable-x86_64-pc-windows-msvc test --all-features -j 2 `
    -- --test-threads=1

cargo +stable-x86_64-pc-windows-msvc check --all-features -j 2
cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check
cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest
git diff --check
git show --check --oneline HEAD
git status --porcelain=v1
```

The production cutover additionally requires source-level architecture guards
proving single-path authority and the continued UsageLinearity/physical cutoff.

## 21. Stop rule

This checkpoint changes documentation and conformance bookkeeping only. Stop
for adversarial contract review before adding Rust.

```text
UL-CM-I2B-D-R3:                       APPROVED / FROZEN
Private prospective V5 authority:     COMPLETE

UL-CM-I2-P / I3-CUTOVER contract:     APPROVED / FROZEN
Next authorized work:                 I2-P-A CONTRACT REVIEW
I2-P-A Rust implementation:           NOT AUTHORIZED
Production V5 implementation:         NOT AUTHORIZED
EffectAudit V5 migration:             NOT AUTHORIZED
UsageLinearity:                        NOT IMPLEMENTED
Target/backend phases:                 SEALED
```
