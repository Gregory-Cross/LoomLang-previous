# UL-CM-I2-P / I3-CUTOVER Contract Review Input

Status: completed adversarial-review input for the approved and frozen
C2-corrected atomic-cutover umbrella. No Rust implementation is authorized by
this record. Owner direction authorized only the narrower `UL-CM-I2-P-A`
contract checkpoint.

## 1. Review authority

| Item | Identity |
| --- | --- |
| Frozen private I2B-D authority | `e330ae2e28f7c79ee0d11447f7eb4f3ebaae15a7` / `loom-v0.3.2-ul-cm-i2b-d` |
| Frozen R3 source | `153872cfe63d703a75f664dc4e3ba2a022da4b6c` |
| Atomic cutover contract | `docs/compiler/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md` |
| Implementation base | this contract commit's parent, `e330ae2e28f7c79ee0d11447f7eb4f3ebaae15a7` |

## 2. Question for review

Does the proposed contract permit a single honest transition from the current
V4-bound production EffectAudit pipeline to a V5-bound pipeline without:

```text
relabeling V4 authority;
allowing usage/provenance data to redefine operational recursion;
creating a dual selectable production path;
breaking the source-to-EffectAudited chain at an intermediate commit;
or opening UsageLinearity and physical phases prematurely?
```

## 3. Current-source findings

The contract was derived from the committed source at the frozen entry, not from
an older pasted snapshot.

### 3.1 Current callable-materialized typestate

`src/compiler/mono_cat_phase.rs` currently defines one
`CallableMaterializedMonoCatProgram`. Its public read-only
`callable_topology()` accessor retrieves the existing V4 `CallableTopology`
from `MonoCatModule`.

The type has no public raw-parts or mutation authority, and publication is
restricted to `CallableMaterialization::run` through its certificate.

### 3.2 Current V4 topology

`src/pcg/callable_topology.rs` retains:

```text
protocol requirements
callable constructions
direct/recursive/indirect call sites
iterations
Option/Vector traversal invocations
candidate knowledge
recursion SCCs and completeness
structural occurrences
canonical definition/protocol identities
complete canonical bytes and fingerprint
```

This is real current authority, but its call taxonomy and identity grammar are
the historical V4 forms superseded by the frozen private V5 design.

### 3.3 Current EffectAudit predecessor

`src/compiler/effect_scc.rs` explicitly states that EA-3B V2 is inseparably
bound to complete W1-CM V4 source bytes. Its `ExactCallableTopologyWitness`
stores the complete V4 canonical bytes and fingerprint. Construction and
independent validation both consume the V4-bearing materialized program.

The review should reject any proposal that renames this type or reuses its
identity domain as though it witnessed V5.

### 3.4 Current production driver

`EffectAuditPipeline::run` in `src/compiler/pipeline.rs` contains the production
sequence once:

```text
Monomorphized
    -> EvidenceErased
    -> SemanticallyTyped
    -> CallableMaterialized V4
    -> EA preparation and resolution
    -> EA-4 finalization
    -> EffectAuditedCompilation
```

`CompilerPipeline::lower_to_lir` then returns the structured
`UsageLinearityAuditUnavailable` carrying the exact audited result.

### 3.5 Current final identity

EA-4-C is the only constructor of `EffectAuditedMonoCatProgram`. Its current
program identity includes the current EA-3E source binding, completed component
inventory, definition behavior bindings, and evidence manifest. A V5 migration
therefore requires a fresh identity domain/version; changing only an upstream
type name would be unsound.

### 3.6 Frozen private V5 authority

The I2B-D-R3 implementation derives one complete private V5 result, validates
its nineteen semantic families and validation adjuncts, constructs behavior
graph/SCC/condensation authority, and runs a terminal bidirectional V4
correspondence. The production route has no consumer for that result.

## 4. Principal design decision

The contract introduces two witnesses because one identity cannot honestly
serve both predecessor exactness and operational invariance.

```text
ExactCallableTopologyV5SourceWitness
    complete successful V5 semantic source
    final EffectAudit predecessor binding

CallableBehaviorTopologyWitnessV5
    runtime-call occurrences and relations
    graph, SCC records, and condensation
    operational EffectAudit derivation input
```

The full source contains pre-UsageLinearity requirements and provenance. Those
fields are semantically important to the exact predecessor and future usage
audit, but they must not redefine which calls can occur or how EffectAudit
solves recursive operational equations.

The dependency graph is explicitly acyclic:

```text
successful Eligible V5 semantic source
    -> exact source witness ------------------+
                                                +-> source/behavior binding
    -> behavior projection/witness -----------+

successful Eligible V5 semantic source
    + both witnesses
    + source/behavior binding
    -> owning callable-materialized artifact
```

The behavior graph's owner universe is explicit and complete, including
isolated callable definitions. Every nested owner, occurrence, target,
protocol, graph, SCC, and condensation identity must be transitively
behavior-pure; it cannot conceal full-source usage, origin, capture,
eligibility, evidence, or producer provenance.

EffectAudit then retains two distinct layers:

```text
EffectAuditV5SourceBindingIdentity
    exact source witness + source/behavior binding

EffectAuditOperationalBehaviorAuthorityV3
    aggregate owning behavior envelope
```

Each owning EA stage carries both. Its outer stage identity may bind exact
source authority. The aggregate operational envelope owns the complete behavior
witness, operational schemas/profiles, canonical local behavior slices,
completed local records, and dependency/condensation authority. Its aggregate
identity is not embedded as a canonical parent seed in local operational
records.

The umbrella now freezes local projections equivalent to definition, callable-
SCC, control-occurrence, and endpoint-occurrence behavior slices. Every slice
is complete, independently reconstructible from the behavior witness,
transitively behavior-pure, schema/profile-bound, and ordered by complete stable
semantic bytes. It excludes exact-source authority and both aggregate behavior
identities as local parent seeds.

Local records derive from their exact slice, frozen schema/profile authority,
and existing local semantic inputs. Aggregate operational authority derives
from the complete behavior witness, ordered slice identities, ordered completed
local identities, and dependency/condensation authority. No aggregate identity
feeds back into a local identity.

## 5. Identity consequences to challenge

The review should verify all four cases over complete, valid, successful
`Eligible` sources:

| Mutation | Exact V5 source | Behavior witness | Operational SCC/equations | Final EffectAudited identity |
| --- | --- | --- | --- | --- |
| Usage guarantee only | changes | unchanged | unchanged | changes |
| Candidate-origin provenance only | changes | unchanged | unchanged | changes |
| Exact target or call kind | changes | changes | aggregate changes; affected components change | changes |
| Open semantic protocol | changes | changes | changes | changes |

A fingerprint match never substitutes for complete canonical-byte equality.
Validation adjuncts remain checked but do not enter either semantic identity as
duplicate content.

The affected behavior closure is every changed local slice plus every
operational record whose frozen identity directly or transitively depends on a
changed slice. Records outside that closure remain byte-stable. A component
with a semantic dependency on a changed slice is affected even if its source
body is unchanged.

Concrete and open call relations are owned by the slice of their source SCC or
component. A non-cycling `A -> B` change therefore changes A, condensation, and
aggregate authority without churning B merely because an incoming lookup index
changed. If the edge changes SCC membership or B's semantic dependency
authority, B enters the affected closure.

| Mutation | Exact-source envelope | Aggregate behavior authority | Local operational records |
| --- | --- | --- | --- |
| Usage/provenance only between valid `Eligible` sources | changes | unchanged | all unchanged |
| Behavior inside SCC A | changes | changes | A and its semantic dependency closure change |
| Source-owned outgoing `A -> B` without SCC/dependency impact on B | changes | changes | A changes; B remains stable |
| Edge alters SCC partition | changes | changes | every changed SCC/member identity changes |
| Operational schema/profile changes | may change | changes | every governed record changes |
| Readiness/resource counter only | unchanged | unchanged | unchanged |
| Validation index only | unchanged | unchanged | semantic records unchanged; tampering rejects |

## 6. Atomicity decision

The contract allows multiple private implementation/review checkpoints while
production remains on V4. It allows exactly one production cutover checkpoint.

That checkpoint must simultaneously:

```text
publish successful V5 exclusively;
migrate EffectAudit's predecessor and source witnesses;
select EA-3B V3 in production;
publish a fresh V5-bound EffectAudited identity;
remove V4 from every production constructor/consumer;
retain the UsageLinearity cutoff;
```

The review should reject a feature-flag bridge, V4/V5 enum, fallback, or two
independently selectable production routes.

## 7. EA migration decision

The contract requires fresh reconstruction of EA-1 through EA-4 rather than
assuming only EA-3B changes. This is deliberate:

1. every retained source binding and identity domain must be audited against the
   new predecessor;
2. unchanged semantic rules should reproduce equivalent operational results;
3. the existing V4 authorities remain historically correct and regression-
   useful;
4. only versioned successors may claim V5 source authority.

EA-3B V3 is the explicit seam. Every EA stage and the final
`EffectAuditedMonoCatProgramV5` retain the complete typed V5 source, not merely
its witness or detached tables. The exact witness is an identity commitment,
not a query API. Future UsageLinearity must receive the original typed source
authority directly.

The V5 adapter consumes the sole owning source artifact through a private
capability; it does not offer a borrow-or-consume choice. Internal validation
may borrow while the consuming phase transition remains unique. EA-3B V3
derives SCC and local operational authority only from canonical local slices
independently reconstructed from the behavior witness. Its aggregate identity
owns those records but cannot seed them.

The migration uses one frozen EffectAudit semantic kernel with two adapters:

```text
private/test V4 regression adapter
V5 production adapter after cutover
```

The semantic rules may not be duplicated or selected through a public generic
predecessor interface.

## 8. V4 comparison decision

V4 remains a terminal migration oracle only. The bidirectional comparison
covers definitions, occurrences, call targets/candidates/opens, Iterate, graph,
SCCs, completed summaries, and dispositions.

It cannot:

```text
construct either V5 witness;
seed V5 ordering;
enter V5 or EffectAudit identity bytes;
repair a V5 mismatch;
remain as production fallback after cutover.
```

Comparison is through one version-neutral
`EffectAuditOperationalEquivalenceProjectionV1`. Its canonical bytes contain
normalized definition correspondence; call occurrences and target relations;
operational SCC membership and dependencies; effects, failures, resources, and
totality; recursive and control equations; may-failure facts; endpoint facts;
and final semantic dispositions.

It excludes source witnesses, EA stage envelopes, version wrappers, evidence
manifests, final program identities, arena/numeric equation IDs, resource
counters, and the report itself. The gate compares complete projection bytes,
never final V4/V5 EffectAudit identities. Independent failure, totality,
control, endpoint, source-only, and reminted-report perturbations must prove the
boundary.

The report is a required gate before the atomic switch and a regression artifact
afterward.

## 9. Failure and resource decisions

Every preparatory and production transition is transactional. A blocked V5
result or witness/EA/equivalence failure publishes no partial successor and
never falls back to V4.

The proposed resource contract meters source bytes, behavior records, indexes,
graph/SCC/condensation work, encodings/comparisons, independent reconstruction,
V4/V5 comparison, and aggregate work separately with checked arithmetic.
Adversarial traversal and drop remain bounded on a 512 KiB thread stack.

## 10. Next authorized checkpoint and later implementation sequence

Freezing this umbrella contract authorizes documentation work only:

```text
UL-CM-I2-P-A CONTRACT ONLY
```

That narrow contract must freeze exact tags, section/field order, owner vertex
universe, identity grammar, numeric budgets, failure stages, bounded-stack
lifecycle, and the private consuming transition surface before Rust begins.

Only after that contract passes adversarial review may the implementation
sequence begin:

```text
I2-P-A  private production-shaped V5 artifact and witness pair
I3-A    private V5 EffectAudit adapter and EA-3B V3
I3-B    private EA-1 through EA-3E reconstruction
I3-C    private EA-4 and fresh final identity
I3-D    complete V4/V5 operational-equivalence gate
I3-E    atomic production cutover
```

Only I3-E may change production. Every earlier implementation checkpoint stops
for source review and keeps the canonical V4 route intact.

## 11. Requested adversarial focus

Reviewers should search specifically for:

1. any full-source field omitted from exact predecessor binding;
2. any usage/provenance field accidentally admitted to behavior bytes;
3. behavior fields omitted from operational SCC authority;
4. circular identity dependence between full source, behavior, SCC, and final
   program identity;
5. a private-preparation sequence that still requires two V5 constructors;
6. a way to reach EffectAudit from a blocked V5 outcome;
7. a way for V4 bytes or ordinals to seed V5 authority;
8. an intermediate production commit that breaks `audit_effects`;
9. a dual-path or configuration-selected V4/V5 escape hatch;
10. an identity that changes under local arena/order perturbation;
11. unmetered reconstruction, sorting, encoding, comparison, or destruction;
12. any route from this cutover to UsageLinearity or physical phases;
13. any behavior record whose identity transitively includes exact-source
    authority;
14. an edge-only behavior graph that drops isolated callable owners;
15. an EffectAudit successor that discards the typed V5 source and retains only
    a witness;
16. comparison by versioned final IDs rather than the version-neutral semantic
    projection;
17. any wording that authorizes I2-P-A Rust before its narrow contract freezes.
18. any local record seeded by the complete behavior-witness or aggregate
    operational-authority identity;
19. a local slice missing or duplicating a member, occurrence, internal/external
    relation, open dependency, or control occurrence;
20. target-side ownership of an incoming relation that needlessly churns a
    target component;
21. an affected-component definition that ignores transitive semantic
    dependents;
22. an aggregate mutation that churns a disconnected component outside the
    affected closure;
23. any reverse canonical dependency from a witness, binding, or outer artifact
    into successful semantic-source bytes.

## 12. Review disposition requested

```text
GO
    freeze the umbrella contract and authorize I2-P-A contract drafting only

GO WITH BOUNDED CONTRACT CORRECTIONS
    amend documentation only; do not add Rust

STOP
    identify a concrete identity, atomicity, semantic, resource, or authority
    contradiction
```

Current disposition:

```text
UL-CM-I2B-D-R3:                    APPROVED / FROZEN
I2-P / I3-CUTOVER architecture:    APPROVED
I2-P / I3-CUTOVER C2 contract:     APPROVED / FROZEN
Next authorized work:              I2-P-A CONTRACT REVIEW
I2-P-A Rust implementation:        NOT AUTHORIZED
Production V5 implementation:      NOT AUTHORIZED
EffectAudit migration:             NOT AUTHORIZED
UsageLinearity:                     NOT IMPLEMENTED
Target/backend phases:              SEALED
```
