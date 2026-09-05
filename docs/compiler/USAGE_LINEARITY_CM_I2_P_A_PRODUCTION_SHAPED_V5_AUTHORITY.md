# UL-CM-I2-P-A: Private Production-Shaped CallableTopology V5 Authority

Status: C1-corrected contract approved and frozen after two favorable
adversarial reviews. Exactly one bounded private I2-P-A implementation
checkpoint is authorized. Production CallableTopology V5 publication,
EffectAudit migration, UsageLinearity, target, and backend work remain
unauthorized.

## 1. Frozen entry authority

This contract begins at:

```text
26ae53f7f45eaca98d67c76235be7e993d21cb05
Separate aggregate and local EffectAudit identities
```

The owner instruction to proceed with `UL-CM-I2-P-A CONTRACT ONLY` freezes the
C2-corrected umbrella at that source state. Its controlling documents are:

```text
docs/compiler/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md
docs/audits/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER_C2.md
```

The bounded C1 correction and current narrow review questions are recorded in:

```text
docs/audits/USAGE_LINEARITY_CM_I2_P_A_C1.md
```

The semantic predecessor remains the frozen private I2B-D-R3 implementation:

```text
153872cfe63d703a75f664dc4e3ba2a022da4b6c
Harden private CallableTopology V5 reconstruction

e330ae2e28f7c79ee0d11447f7eb4f3ebaae15a7
Freeze private prospective CallableTopology V5 authority

loom-v0.3.2-ul-cm-i2b-d
```

Production remains V4 and stops at `UsageLinearityAuditUnavailable`.

## 2. Goal

Freeze the exact record, canonical-byte, resource, lifecycle, and ownership
contract for one private production-shaped V5 callable-materialized candidate:

```text
one SemanticallyTypedMonoCatProgram
    + one frozen I2B-D derivation
    -> one complete Eligible V5 semantic source
    -> one exact-source witness
    -> one unique behavior-only witness
    -> one source/behavior binding
    -> one private owning candidate
```

The candidate is shaped like the later production artifact but has no
production consumer. It proves that the exact witness pair and ownership
transition can be implemented without changing V4 or entering EffectAudit.

## 3. Explicit non-goals

This checkpoint does not authorize:

```text
replacement of production CallableTopology V4;
publication of CallableMaterializedMonoCatProgram V5;
an EffectAudit V5 predecessor or adapter;
EffectAuditOperationalBehaviorAuthorityV3;
EffectAudit local behavior slices;
V4/V5 EffectAudit operational-equivalence execution;
UsageLinearityAudit;
generic source syntax or generic monomorphization;
open-protocol admission;
adapter execution;
new callable, primitive, effect, or ownership semantics;
target selection, optimization, representation, ownership, LIR, JIT, or AOT;
serialization or persistence.
```

The C2 local-slice grammar remains a later I3-A/I3-B obligation. I2-P-A only
ensures that the behavior witness retains enough exact, source-owned authority
for those slices to be reconstructed later.

## 4. Frozen predecessor reuse

I2-P-A must reuse the exact I2B-D types, domains, and canonical semantics for:

```text
StableProspectiveCallableTopologyIdentityV5
PrivateCallableTopologyV5AssemblyCore
CallableTopologyEligibilityProfileV1
LanguageCallOccurrenceV5
ConcreteDirectCallEdgeV5
ConcreteCandidateCallEdgeV5
OpenCallableDependencyV5
CallableIterationV5
StableLanguageCallGraphIdentityV5
CanonicalCallableSccRecordV5
CondensationAuthorityV5
CallableSccAuthorityV5
PrivateCallableTopologyV5ValidationAdjunctsV1
CallableTopologyReconstructionWitnessV1
V4CorrespondenceReportV1
```

It must not rename, remint, reinterpret, or copy the nineteen-family I2B-D core
into a second semantic grammar. The frozen successful topology identity remains:

```text
domain = b"LOOM\0CALLABLE_TOPOLOGY\0V5"

payload field 1 = length-framed eligibility-profile identity bytes
payload field 2 = length-framed nineteen-family assembly-core identity bytes
```

The assembly-core bytes remain the exact ordered family sequence with tags
`1..=19` defined by I2B-D C4/R3. All I1/I2A/I2B-A/B/C/D nested stable
identities retain their existing domains and bytes.

The owning session may derive either frozen outcome. Only
`NativeProspectiveCallableTopologyV5Outcome::Eligible` may proceed beyond the
source-derivation boundary into witness and candidate construction. `Blocked`
is retained through the sum-eliminated structured failure authority and cannot
be converted, filtered, or retried under weaker policy.

## 5. Private ownership and transition surface

The implementation must use one owning session equivalent to:

```rust
struct PrivateI2paConstructionSessionV1 {
    source: SemanticallyTypedMonoCatProgram,
}

enum PrivateI2paPrepareResultV1 {
    Prepared(PreparedPrivateCallableMaterializedV5CommitV1),
    Rejected(PrivateI2paFailureV1),
}

struct PrivateI2paFailureV1 {
    source: SemanticallyTypedMonoCatProgram,
    stage: I2paFailureStageV1,
    error: I2paErrorV1,
    blocked: Option<SealedBlockedCallableTopologyV5AuthorityV1>,
}

struct PreparedPrivateCallableMaterializedV5CommitV1 {
    source: SemanticallyTypedMonoCatProgram,
    eligible: SealedEligibleCallableTopologyV5AuthorityV1,
    exact_witness: ExactCallableTopologyV5SourceWitnessV1,
    behavior_witness: CallableBehaviorTopologyWitnessV1,
    binding: CallableSourceBehaviorBindingV1,
    adjuncts: PrivateI2paValidationAdjunctsV1,
}
```

Exact public names may differ only to follow Rust module naming conventions;
the ownership states and fields may not be weakened.

The construction session is the sole entry. It consumes one semantically typed
program, performs one authoritative derivation of the frozen A-through-D
private source, and retains the program while validation runs. Independent
reconstruction is a separate validation computation; it cannot publish a
second candidate or replace the authoritative source. The session does not
accept a caller-supplied V5 outcome, witness, canonical byte string, index, or
validation report.

`SealedBlockedCallableTopologyV5AuthorityV1` is a private, sum-eliminating
wrapper over the exact frozen `Blocked` fields, reconstruction report, and V4
correspondence report. It has no new semantic identity and cannot contain or be
constructed from `Eligible`. Keeping the unspecialized
`NativeProspectiveCallableTopologyV5Outcome` in the failure type is forbidden,
because that would make an Eligible authority representable on a rejection
path.

Every recoverable failure returns the original semantically typed program in
the structured failure. All fallible semantic validation, projection,
allocation planning, canonical encoding, collision checking, reconstruction,
and readiness work completes before the prepared token is issued.

The prepared token:

```text
owns the original program and all prepared authority;
is private to callable materialization;
does not implement Clone, Copy, Default, Serialize, or Deserialize;
cannot be inspected or constructed by unrelated modules;
can be committed exactly once or dropped unpublished.
```

`commit(prepared)` is an operationally infallible move that performs no
allocation, validation, hashing, sorting, callback, or recoverable work. It
only moves already owned fields into `PrivateCallableMaterializedV5CandidateV1`.
Allocator exhaustion or hardware failure remains fatal and is not modeled as a
recoverable partial publication.

## 6. Private owning candidate

The committed private artifact owns exactly:

```rust
struct PrivateCallableMaterializedV5CandidateV1 {
    source: SemanticallyTypedMonoCatProgram,
    callable_source: SealedEligibleCallableTopologyV5AuthorityV1,
    exact_witness: ExactCallableTopologyV5SourceWitnessV1,
    behavior_witness: CallableBehaviorTopologyWitnessV1,
    source_behavior_binding: CallableSourceBehaviorBindingV1,
    validation: PrivateI2paValidationAdjunctsV1,
}
```

`SealedEligibleCallableTopologyV5AuthorityV1` owns only the exact typed
successful semantic source:

```text
the I2B-D nineteen-family core;
the eligibility profile;
the successful topology identity.
```

It does not own I2B-D derived indexes, readiness, reconstruction, or V4
correspondence. It is a sum-eliminating private wrapper, not a new semantic
identity.

There is no new semantic identity for the outer candidate. Its semantic
identity surfaces are exactly:

```text
StableProspectiveCallableTopologyIdentityV5;
StableExactCallableTopologyV5SourceWitnessIdentityV1;
StableCallableBehaviorTopologyWitnessIdentityV1;
StableCallableSourceBehaviorBindingIdentityV1.
```

The candidate and sealed source must not implement `Clone`, `Default`,
serialization, deserialization, public raw-parts access, mutable topology
access, or unchecked construction. Read-only inspection is pass-private.

## 7. Canonical encoding primitives

All new payloads use the frozen I1 stable-identity implementation and
collision-checking session. No new digest algorithm is introduced.

Canonical payload primitives are:

```text
u8
    one byte;

u32
    four-byte little-endian integer;

u64
    eight-byte little-endian integer;

bytes(value)
    u64 little-endian byte length, followed by exact bytes;

sequence(values)
    u64 count, followed by each value in semantically significant order;

set(values)
    u64 count, followed by complete record bytes in strict lexicographic order.
```

Lengths are converted with checked `u64::try_from`. Every addition and
multiplication is checked. Sets reject duplicates before encoding. A digest is
an index hint only; equality requires the same typed domain and equal complete
canonical payload bytes.

Every stable identity below uses its listed domain as the domain input to the
existing digest. Domain bytes are not repeated inside the payload.

## 8. Exact-source witness

The only new exact witness identity is:

```text
StableExactCallableTopologyV5SourceWitnessIdentityV1
domain = b"LOOM\0EXACT_CALLABLE_TOPOLOGY_V5_SOURCE_WITNESS\0V1"
```

The typed record is:

```rust
struct ExactCallableTopologyV5SourceWitnessV1 {
    source_identity: StableProspectiveCallableTopologyIdentityV5,
    identity: StableExactCallableTopologyV5SourceWitnessIdentityV1,
}
```

Its identity payload is exactly:

```text
field 1: u32 witness schema version = 1
field 2: u32 source CallableTopology schema version = 5
field 3: u8 successful-source variant = 1 (Eligible)
field 4: bytes(StableProspectiveCallableTopologyIdentityV5 canonical bytes)
```

There is no `Blocked` tag in this witness grammar. Tags `0` and `2..=255`
reject.

The record does not store a second caller-authored copy of `canonical_source_bytes`.
The typed `source_identity` already owns the complete canonical bytes. Deep
validation independently reconstructs those bytes from the retained eligibility
profile and nineteen-family semantic core, then reconstructs the witness.

The witness excludes itself, the behavior witness, source/behavior binding,
outer candidate, derived indexes, readiness, reconstruction witness, I2B-D V4
correspondence report, arena IDs, and display diagnostics.

## 9. Behavior-only witness record

The behavior witness identity is:

```text
StableCallableBehaviorTopologyWitnessIdentityV1
domain = b"LOOM\0CALLABLE_BEHAVIOR_TOPOLOGY_WITNESS\0V1"
```

The typed witness retains stable projections equivalent to:

```rust
struct CallableBehaviorTopologyWitnessV1 {
    owners: Box<[StableCallableOwnerDefinitionIdentityV5]>,
    occurrences: Box<[BehaviorCallOccurrenceV1]>,
    direct_relations: Box<[BehaviorDirectRelationV1]>,
    candidate_relations: Box<[BehaviorCandidateRelationV1]>,
    open_dependencies: Box<[BehaviorOpenDependencyV1]>,
    iterations: Box<[BehaviorIterationV1]>,
    graph: StableLanguageCallGraphIdentityV5,
    scc_records: Box<[CanonicalCallableSccRecordV5]>,
    condensation: CondensationAuthorityV5,
    scc_authority: StableCallableSccAuthorityIdentityV5,
    identity: StableCallableBehaviorTopologyWitnessIdentityV1,
}
```

The stable projections omit `DefId`, `MonoCatId`, local signature IDs, arena
coordinates, pointers, and lookup indexes. They retain the exact semantic
fields and frozen I2B-D identity for each corresponding occurrence, relation,
dependency, or Iterate record.

The witness identity payload begins with:

```text
field 1: u32 behavior-witness schema version = 1
field 2: u32 source CallableTopology schema version = 5
field 3: u8 projection rule = 1 (I2B-D-R3 behavior projection)
```

It then contains these sections in exactly this order:

| Tag | Section | Encoding |
| ---: | --- | --- |
| `0x01` | complete owner universe | set of owner identity bytes |
| `0x02` | call occurrences | set of occurrence identity bytes |
| `0x03` | concrete direct relations | set of direct-edge identity bytes |
| `0x04` | concrete candidate relations | set of candidate-edge identity bytes |
| `0x05` | open dependencies | set of open-dependency identity bytes |
| `0x06` | Iterate records | set of Iterate identity bytes |
| `0x07` | graph authority | one length-framed graph identity |
| `0x08` | canonical SCC records | set of SCC-record identity bytes |
| `0x09` | condensation authority | one length-framed condensation identity |
| `0x0A` | complete SCC authority | one length-framed SCC-authority identity |

Each section tag occurs exactly once. No unknown, missing, duplicate, or
out-of-order section is accepted. Single-value sections have no collection
count; they use `bytes(value)` immediately after their tag.

The repeated detailed and aggregate fields are deliberate coherence
commitments, not independent authorities. Validation reconstructs the graph
from sections `0x01..=0x05`; reconstructs SCC records and condensation from
those relations; reconstructs the complete SCC authority; and requires exact
typed identity and byte equality with sections `0x07..=0x0A`.

## 10. Frozen call and relation tags

The behavior projection reuses the I2B-D language-call tags exactly:

| Tag | Call kind |
| ---: | --- |
| `1` | `ApplyStatic` |
| `2` | `TailCallToDefinition` |
| `3` | `TailSelfRecurrence` |
| `4` | `CurrentClosureInvocation` |
| `5` | `OrdinaryIndirectEval` |
| `6` | `OptionTraversalCallback` |
| `7` | `VectorTraversalCallback` |

No wildcard or unknown call kind exists in V1.

Relation-domain tags are:

| Tag | Relation class | Existing identity domain |
| ---: | --- | --- |
| `1` | concrete direct | `LOOM\0CONCRETE_DIRECT_CALL_EDGE\0V5` |
| `2` | concrete closed-candidate arm | `LOOM\0CONCRETE_CANDIDATE_CALL_EDGE\0V5` |
| `3` | open semantic dependency | `LOOM\0OPEN_CALLABLE_DEPENDENCY\0V5` |

The witness stores the three classes in separate tagged sections. The relation
tag is used by reconstruction/index records and cannot cause cross-domain
decoding.

For call occurrences:

```text
ApplyStatic, TailCallToDefinition, TailSelfRecurrence,
CurrentClosureInvocation, OrdinaryIndirectEval
    -> callback path must be None;

OptionTraversalCallback, VectorTraversalCallback
    -> callback path must be Some(path).
```

I2-P-A adds no nonempty-path rule. An empty callback component path is valid
exactly when the frozen I2B-D occurrence constructor produces and validates
`Some(empty_path)`; absence (`None`) remains invalid for either traversal call
kind.

The occurrence identity remains the exact I2B-D payload:

```text
bytes(source owner)
sequence(u16 structural-path components)
u8 call-kind tag
u8 callback-path presence
[sequence(u16 callback-path components)]
```

Direct, candidate, open, Iterate, SCC-reference, and completeness tags remain
byte-for-byte those of I2B-D-R3.

## 11. Complete behavior owner universe and relation coherence

The owner section is the complete set of stable V5 callable owners retained by
the successful semantic source. It includes definitions with no incoming or
outgoing relation. An empty program and one isolated definition must have
different witness bytes.

All owner, occurrence, target, semantic-protocol, graph, SCC, condensation, and
iteration identities must be transitively behavior-pure. They cannot include:

```text
candidate origins or provenance;
usage guarantees or requirements;
capture contracts or capture provenance;
declaration/rule registries or producers;
eligibility or blockers;
validation adjuncts or evidence;
the exact-source witness or source/behavior binding.
```

Every occurrence belongs to exactly one source owner in the owner universe and
is represented by exactly one of:

```text
one direct relation;
one or more canonical closed-candidate relations with ordinals satisfying
    0 <= ordinal < candidate_count;
one open dependency.
```

The upper bound is exclusive. Every ordinal in that interval occurs exactly
once.

There is no occurrence with zero relations, mixed direct/candidate/open
relations, duplicate target arm, non-dense candidate ordinal, foreign target,
or foreign semantic protocol.

Parallel call occurrences remain distinct. Graph adjacency may deduplicate an
identical source/target pair only for SCC computation. Source-owned call
relations are retained in the SCC record of their source component. Incoming
lookup indexes do not become target-owned semantic content.

Every Iterate record owner must exist. Its occurrence path must resolve to the
exact retained `CatIterate` site and its capture-component count must equal the
frozen I2B-D semantic record.

## 12. Source/behavior binding

The binding identity is:

```text
StableCallableSourceBehaviorBindingIdentityV1
domain = b"LOOM\0CALLABLE_SOURCE_BEHAVIOR_BINDING\0V1"
```

The typed record is:

```rust
struct CallableSourceBehaviorBindingV1 {
    exact_source: StableExactCallableTopologyV5SourceWitnessIdentityV1,
    behavior: StableCallableBehaviorTopologyWitnessIdentityV1,
    identity: StableCallableSourceBehaviorBindingIdentityV1,
}
```

Its payload is exactly:

```text
field 1: u32 binding schema version = 1
field 2: bytes(exact-source witness identity bytes)
field 3: bytes(behavior-witness identity bytes)
```

The binding stores no second source-topology identity. Validation obtains it
through the exact witness and proves that the behavior witness is the unique
projection of the same retained source. A behavior-equivalent source may
legitimately produce the same behavior witness; a behavior mismatch may not be
hidden by recomputing only the binding digest.

## 13. Derived indexes

New I2-P-A indexes are derived validation data with identity:

```text
StablePrivateI2paDerivedIndexesIdentityV1
domain = b"LOOM\0PRIVATE_I2PA_DERIVED_INDEXES\0V1"
```

Its payload begins with `u32 schema version = 1`, followed by exactly these
index sections:

| Tag | Key | Value |
| ---: | --- | --- |
| `0x01` | owner identity | dense owner ordinal |
| `0x02` | occurrence identity | dense occurrence ordinal |
| `0x03` | direct-edge identity | dense direct-relation ordinal |
| `0x04` | candidate-edge identity | dense candidate-relation ordinal |
| `0x05` | open-dependency identity | dense open-dependency ordinal |
| `0x06` | Iterate identity | dense Iterate ordinal |
| `0x07` | SCC-record identity | dense SCC ordinal |
| `0x08` | owner identity | exact SCC-record identity |
| `0x09` | source-owner identity | ordered occurrence-identity set |

Sections occur once in tag order. Keys are strictly ordered by complete key
bytes. Numeric ordinals are `u32` little-endian and are dense over the
corresponding canonical witness section. Multi-values are strictly ordered by
complete identity bytes. Duplicate keys or values reject.

Indexes do not enter exact-source, behavior, binding, graph, SCC, or outer
semantic identity. Tampering rejects independent validation; reconstruction
does not repair stored indexes.

## 14. Reconstruction and readiness adjuncts

The reconstruction identity is:

```text
StablePrivateI2paReconstructionWitnessIdentityV1
domain = b"LOOM\0PRIVATE_I2PA_RECONSTRUCTION_WITNESS\0V1"
```

Its exact payload is:

```text
field 1: u32 schema version = 1
field 2: bytes(successful topology identity)
field 3: bytes(exact-source witness identity)
field 4: bytes(behavior-witness identity)
field 5: bytes(source/behavior binding identity)
field 6: bytes(I2-P-A derived-index identity)
field 7: bytes(frozen I2B-D reconstruction-witness identity)
field 8: bytes(frozen terminal V4-correspondence identity)
```

Reconstruction work is retained in readiness, not in this identity.

The readiness identity is:

```text
StablePrivateI2paReadinessIdentityV1
domain = b"LOOM\0PRIVATE_I2PA_READINESS\0V1"
```

Its payload is `u32 schema version = 1` followed by these `u64` counters in
exact order:

```text
1. source records visited
2. source canonical bytes visited
3. owners
4. occurrences
5. concrete relations
6. open dependencies
7. Iterate records
8. structural/callback path components
9. SCC records
10. SCC references
11. derived-index entries
12. canonical output bytes
13. canonical ordering work
14. independent reconstruction work
15. aggregate work
16. peak live authority records
```

`PrivateI2paValidationAdjunctsV1` is the sole owner of:

```text
the frozen I2B-D derived indexes;
the frozen I2B-D readiness record;
the frozen I2B-D independent-reconstruction report and witness;
the frozen I2B-D V4-correspondence report;
the new I2-P-A derived indexes;
the new I2-P-A readiness record;
the new I2-P-A reconstruction witness.
```

The sealed semantic-source wrapper owns none of those records. An identity
commitment to a frozen witness or report does not own a second copy of the
underlying record. Every frozen adjunct therefore has exactly one owning field
in the candidate ownership graph. None enters the three new semantic
identities.

After complete frozen-result validation, sum elimination destructures the one
`PrivateProspectiveCallableTopologyV5Outcome`: core, eligibility profile, and
successful identity move into the sealed semantic-source wrapper; native
derived indexes/readiness, the independent-reconstruction report, and the V4
report move into `PrivateI2paValidationAdjunctsV1`. The original native and
outer outcome wrappers then cease to exist. This partition uses moves only; it
must not use `Clone`, `Arc`, raw parts, or duplicate owning fields.

## 15. Exact resource limits

The default I2-P-A limits are:

| Resource | Limit |
| --- | ---: |
| source records visited | `4_194_304` |
| source canonical bytes visited | `134_217_728` |
| owners | `1_048_576` |
| occurrences | `4_194_304` |
| concrete relations, direct plus candidate combined | `1_048_576` |
| open dependencies | `1_048_576` |
| Iterate records | `1_048_576` |
| structural/callback path components | `16_777_216` |
| SCC records | `1_048_576` |
| SCC references | `4_194_304` |
| derived-index entries | `16_777_216` |
| canonical output bytes | `134_217_728` |
| canonical ordering work | `134_217_728` |
| independent reconstruction work | `134_217_728` |
| aggregate work | `536_870_912` |
| peak live authority records | `12_582_912` |

The source itself must also satisfy every frozen I1/I2A/I2B-A/B/C/D limit.
I2-P-A limits cannot admit an invalid predecessor.

Every count and byte write contributes once to its category and once to
aggregate work. A semantic operation is not charged again merely because its
result appears in readiness. Independent reconstruction work is separately
counted and also contributes once to aggregate.

Canonical ordering precharges the deterministic bound:

```text
sort_work(0) = 0
sort_work(1) = 1
sort_work(n) = n * ceil(log2(n)) + n, for n >= 2
```

All arithmetic is checked before allocation or publication. Exact-limit
success, one-over rejection, category-only exhaustion, aggregate-only
exhaustion, conversion overflow, multiplication overflow, addition overflow,
and peak-live exhaustion are mandatory tests.

Counters, limits, and peaks are readiness authority only. They do not enter
source, behavior, binding, graph, SCC, or EffectAudit semantic identities.

### 15.1 Nonrecursive readiness finalization

Readiness uses deterministic precharging. Its fixed V1 canonical payload is:

```text
u32 schema version + 16 * u64 counters = 132 bytes
```

The stable-identity domain is digest input, not part of these canonical payload
bytes. Changing that payload framing or counter count requires a new readiness
schema; an implementation may not silently adjust the fixed size.

After all semantic construction and independent reconstruction except final
readiness sealing have completed, an independently computed terminal plan
precharges exactly:

```text
canonical output bytes:          +132
independent reconstruction work: +133
aggregate work:                  +266
live-authority census:           +1 readiness record
```

The `266` aggregate units are exactly:

```text
1 readiness-record construction, including identity mint/collision action;
132 canonical payload-byte writes;
1 typed-domain comparison plus 132 complete payload-byte comparisons.
```

The last comparison units also constitute the `133` reconstruction units.
After these checked additions and the live-authority census succeed, the meter
snapshot is frozen. Encoding, minting, collision checking, and comparing the
readiness record execute the already precharged plan and must not mutate the
meter again. Any mismatch or stable-digest collision still fails before token
sealing and returns the original source.

Independent reconstruction computes the same terminal snapshot from provisional
authority and the fixed precharge rule. It must not read stored readiness
counters as expected authority. A reminted record whose counters omit, repeat,
or otherwise alter the precharge rejects.

### 15.2 Canonical peak-live authority census

`peak live authority records` is a canonical stage-bound upper bound, not an
observed allocator-dependent runtime peak. One logical authority record counts
once. This includes:

```text
each source definition, executable node, signature, and table entry included by
    the frozen source-record census;
each logical owner, occurrence, direct/candidate/open relation, Iterate record,
    graph record, SCC record, internal/external/open SCC-reference record,
    condensation record, and SCC-authority record;
each witness, binding, derived-index entry, readiness record, reconstruction
    record, and V4-correspondence record;
each owning session, sealed-source wrapper, validation wrapper, prepared token,
    or committed candidate while live;
each independently reconstructed logical record while retained for comparison.
```

An identity embedded in one counted record does not count separately. An
identity-only collection element that is itself the retained projection of a
logical owner or relation counts as that one logical record. Collection
containers, byte buffers, keys and values inside one counted index entry,
borrowed views, scalar counters, diagnostics, and temporary nonowning traversal
frames do not count as authority records.

The normative stage boundaries are:

```text
1. owning session with original source;
2. completed frozen I2B-D derivation;
3. sum-eliminated Eligible source plus sole-owned frozen adjuncts;
4. proposed exact witness;
5. completed behavior projection and proposed behavior witness;
6. proposed source/behavior binding;
7. completed I2-P-A derived indexes;
8. maximum retained independent-reconstruction comparison set;
9. terminal validation-adjunct assembly including readiness precharge;
10. prepared token;
11. committed private candidate.
```

At each boundary, compute the complete census from the logical records owned by
the named states; `peak_live_authority_records` is the maximum of those eleven
censuses. Partially built authoritative or reconstruction collections count at
the next boundary using their complete retained size. If an implementation
retains additional owning records simultaneously, those records must be added
to that boundary rather than hidden as temporaries.

Authoritative and opposite-order reconstruction therefore produce the same
census. Ownership moves do not create records. Replacing the prepared-token
wrapper with the candidate wrapper removes one and adds one in the same
noninterruptible move, so the live count is unchanged.

## 16. Exact failure stages

`I2paFailureStageV1` uses these stable diagnostic tags:

| Tag | Stage |
| ---: | --- |
| `1` | `FrozenSourceDerivation` |
| `2` | `EligibilityValidation` |
| `3` | `SuccessfulSourceValidation` |
| `4` | `ExactWitnessConstruction` |
| `5` | `BehaviorOwnerProjection` |
| `6` | `BehaviorOccurrenceProjection` |
| `7` | `BehaviorRelationProjection` |
| `8` | `BehaviorIterationProjection` |
| `9` | `BehaviorGraphValidation` |
| `10` | `BehaviorSccValidation` |
| `11` | `BehaviorWitnessConstruction` |
| `12` | `SourceBehaviorBinding` |
| `13` | `DerivedIndexConstruction` |
| `14` | `IndependentReconstruction` |
| `15` | `ReadinessSealing` |
| `16` | `PrivateCandidateCommitPreparation` |

Stages are diagnostic and failure-injection coordinates. They do not enter any
semantic identity.

Structured errors distinguish at least:

```text
BlockedSource;
FrozenSourceFailure;
SourceProgramMismatch;
Missing, extra, foreign, or duplicate owner/record/relation;
NonCanonicalOrder;
InvalidDenseCandidateOrdinals;
CallKindOrRelationMismatch;
GraphMismatch;
SccOrCondensationMismatch;
BehaviorPurityViolation;
ExactWitnessMismatch;
BehaviorWitnessMismatch;
SourceBehaviorBindingMismatch;
DerivedIndexMismatch;
ReconstructionMismatch;
ReadinessMismatch;
CanonicalLengthOverflow;
ResourceCounterOverflow;
ResourceLimitExceeded;
StableDigestCollision;
PreparedCommitMismatch;
```

No error is represented only by a string. Diagnostics may include local IDs or
display names, but those values never enter semantic bytes.

## 17. Transactional failure and publication

At each stage `1..=16`, injected failure must return or preserve the original
semantically typed source and publish no candidate, witness, binding, index,
readiness, reconstruction, EffectAudit, UsageLinearity, or physical typestate.

The structured failure may retain one
`SealedBlockedCallableTopologyV5AuthorityV1` for diagnostics. That wrapper owns
the complete sum-eliminated frozen Blocked result and must not expose an
Eligible authority or a prepared token.

The final preparation stage validates that:

```text
the session still owns the exact original program;
the retained Eligible source was derived from that program;
all three semantic identities validate by complete bytes;
all adjuncts reconstruct independently;
no source field is aliased into a second owning artifact;
the prepared token has not been used.
```

After it succeeds, commit has exactly two semantic states:

```text
before commit
    prepared token owns the program and all V5 authority;
    no private callable-materialized candidate exists;

after commit
    token is consumed;
    exactly one private candidate owns the program and all V5 authority.
```

No state may expose two owning candidates, a witness without its source, a
binding without both witnesses, or a candidate missing validation adjuncts.

## 18. Independent reconstruction

Independent reconstruction borrows an immutable view of session-owned
provisional authority before prepared-token sealing. Its input contains:

```text
the original semantically typed program;
the sealed Eligible semantic source;
the proposed exact witness;
the proposed behavior witness;
the proposed source/behavior binding;
the proposed I2-P-A derived indexes;
the sole-owned frozen I2B-D adjuncts and V4 report.
```

No `PrivateCallableMaterializedV5CandidateV1` exists during this work. The
independent path may share primitive byte writers and stable digest code, but it
may not call the authoritative projection, ordering, index, witness, binding,
or readiness constructors.

It must independently:

```text
validate the frozen I2B-D source and its exact Eligible identity;
enumerate the complete owner universe, including isolated owners;
walk structural occurrences in the opposite deterministic worklist order;
reconstruct all seven call kinds and three relation classes;
reconstruct Iterate records;
reconstruct graph, SCC records, condensation, and SCC authority;
construct expected exact-witness, behavior-witness, and binding bytes;
construct every derived index;
validate the frozen I2B-D reconstruction witness and V4 report;
recompute readiness counters and peak live authority;
compare typed domains and complete canonical bytes before accepting digests.
```

Stored indexes, stored canonical bytes, allocation order, hash-map iteration,
or the V4 topology cannot seed expected V5 authority.

The complete order is normative:

```text
one authoritative frozen derivation;
proposed witness, binding, and index records;
independent reconstruction and expected-terminal-readiness computation;
deterministic readiness precharge, encoding, minting, and comparison;
prepared-token sealing;
operationally infallible commit.
```

No fallible semantic validation, reconstruction, hashing, collision check,
resource check, readiness check, or canonical comparison remains after the
prepared token is issued. A post-commit debug assertion may inspect an already
validated invariant only when it cannot allocate, reject authority, or alter
the ownership or meter state.

## 19. Privacy and production firewall

All I2-P-A records live under the existing private callable-materialization V5
module tree. Narrow `pub(super)` or `pub(crate)` visibility is allowed only when
Rust sibling-module rules require it. Construction and inspection authority
remain private.

Production source must contain no reference to:

```text
PrivateI2paConstructionSessionV1
PreparedPrivateCallableMaterializedV5CommitV1
PrivateCallableMaterializedV5CandidateV1
ExactCallableTopologyV5SourceWitnessV1
CallableBehaviorTopologyWitnessV1
CallableSourceBehaviorBindingV1
```

outside the private validation path and focused tests.

The existing production outputs must remain byte-identical:

```text
CallableTopology V4 canonical bytes and fingerprint;
CallableMaterializedMonoCatProgram identity;
EffectAuditedProgramIdentity;
EffectAudit evidence manifest and readiness;
UsageLinearityAuditUnavailable result.
```

No feature, environment, target, optimizer, or runtime switch may select the
private V5 candidate.

## 20. Required implementation crucibles

The later I2-P-A implementation must include at least:

1. Empty program: zero owners/relations, one exact witness, one empty behavior
   witness, one binding, one private candidate.
2. One isolated callable owner: one owner and one singleton SCC, with behavior
   bytes different from the empty program.
3. All seven call kinds retain distinct exact occurrence tags.
4. Direct, closed-candidate, and open relations retain distinct domains/tags.
5. Parallel call occurrences remain distinct while SCC adjacency deduplicates.
6. Candidate arms are stable-owner ordered and contain every ordinal satisfying
   `0 <= ordinal < candidate_count` exactly once; missing, duplicate, terminal,
   or reordered ordinals reject.
7. Nested calls below Iterate and every Iterate record enter behavior authority.
8. A source-only provenance/usage/capture mutation between two valid Eligible
   sources changes exact witness and binding but preserves behavior bytes.
9. A call-target, call-kind, occurrence-path, callback-path, or open-protocol
   mutation changes behavior bytes.
10. An exact-source witness containing itself, behavior, binding, outer
    candidate, readiness, reconstruction, or V4 report rejects.
11. A behavior witness containing origin, usage, capture, producer, eligibility,
    blocker, evidence, exact-source, or adjunct bytes rejects.
12. Every nested behavior identity proves transitively behavior-pure content.
13. Missing, extra, duplicate, foreign, substituted, or noncanonical owner,
    occurrence, relation, open dependency, Iterate, SCC, or condensation record
    rejects after reminting.
14. Graph, SCC-record, condensation, or SCC-authority aggregate mismatch rejects.
15. Pairing an exact witness with a nonmatching behavior projection rejects.
16. Binding tamper and digest-equal/full-byte-different collision reject.
17. Derived-index tamper rejects without repair.
18. Frozen I2B-D adjunct or V4-report substitution rejects reconstruction but
    cannot change semantic witness bytes.
19. Readiness-counter tamper rejects without changing semantic witness bytes.
20. Identical source authority under different arena IDs, allocation order,
    hash-map order, and opposite reconstruction traversal produces identical
    semantic bytes.
21. Every resource accepts exact measured limits, rejects one over, rejects
    checked overflow, and proves aggregate-only exhaustion.
22. Empty, large acyclic, and one-large-SCC construction, independent
    reconstruction, late failure, and drop succeed on a 512 KiB thread stack.
23. Every failure stage `1..=16` publishes nothing and returns the original
    semantically typed source on recoverable failure.
24. A Blocked I2B-D result cannot produce witnesses, binding, prepared token, or
    candidate and cannot fall back to V4.
25. The prepared token cannot clone, commit twice, cross sessions, or survive a
    successful commit.
26. Candidate commit performs no allocation, validation, hashing, sorting,
    callback, or recoverable branch.
27. Production architecture guards prove no private V5 consumer, no V4/V5
    selector, and unchanged production phase reachability.
28. Controlled production regression proves byte-identical V4
    CallableMaterialization and EffectAudit authority with and without private
    I2-P-A validation.
29. Source/type architecture guards prove that each frozen I2B-D adjunct occurs
    in exactly one owning field; neither cloning, shared ownership, raw-parts
    access, nor an aliasing workaround creates a second proof owner.
30. Final independent-reconstruction mismatch after witnesses, binding, and
    indexes exist returns the original program and publishes no token,
    candidate, witness, or detached adjunct; cleanup succeeds on a 512 KiB
    stack.
31. Source architecture guards prove commit calls no allocating, validating,
    reconstructing, encoding, hashing, sorting, collision-checking,
    resource-charging, callback, or `Result`-returning helper.
32. The 132-byte readiness precharge yields counters equal to the final meter;
    encoding mutates no meter; one-under canonical-output or aggregate limits
    fail before readiness publication; and an unprecharged remint rejects.
33. Authoritative and opposite-order reconstruction yield the same canonical
    peak census on a large fixture; prepared-to-candidate move leaves the live
    count unchanged; one-under peak limit fails before token sealing; and late
    failure drops all temporary authority on a 512 KiB stack.

## 21. Validation required after implementation

Use:

```powershell
$env:CARGO_TARGET_DIR='C:\Users\gregg\Loom-target-compiler-msvc'
$env:CARGO_BUILD_JOBS='2'

cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check
cargo +stable-x86_64-pc-windows-msvc test --lib <focused-i2-p-a-filter> `
    -j 2 -- --test-threads=1
cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2 `
    -- --test-threads=1
cargo +stable-x86_64-pc-windows-msvc test --all-features -j 2 `
    -- --test-threads=1
cargo +stable-x86_64-pc-windows-msvc check --all-features -j 2
cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest
git diff --check
git show --check --oneline HEAD
git status --porcelain=v1
```

The implementation review record must map every crucible and failure stage to
an exact test name and record exact counts.

## 22. Implementation checkpoint after contract freeze

Only a favorable adversarial review of this exact contract may authorize:

```text
UL-CM-I2-P-A IMPLEMENTATION
Private production-shaped V5 artifact and exact/behavior witness pair
```

That implementation must be one bounded private checkpoint and stop for source
review. It may not begin I3-A.

## 23. Stop rule

This checkpoint changes documentation and conformance bookkeeping only. Stop
for adversarial contract review before adding Rust.

```text
UL-CM-I2-P / I3-CUTOVER umbrella:     APPROVED / FROZEN
UL-CM-I2-P-A contract:                APPROVED / FROZEN
UL-CM-I2-P-A Rust:                    AUTHORIZED PRIVATE ONLY
Production CallableTopology:          V4
Production EffectAudit:               V4-bound
EffectAudit V5 migration:             NOT AUTHORIZED
UsageLinearity:                        NOT IMPLEMENTED
Target/backend phases:                 SEALED
```
