# UL-CM-I2B-C: Private Candidate-Definition and Protocol Meets

Status: frozen private I2B-C implementation contract. Initial contract:
`9b94962`. C1 correction authority:
`0aa29b2ed4ad8e7470781c0ff22466b38b92e609`. Final canonical-exactness
authority: `0e903ea26f3023fb8a290186a07acefea955a3d2`.
Authority base:
`loom-v0.3.2-ul-cm-i2b-b` at
`f581032597afa6e3735ea44eb89cc21244c255d7`.

This freeze authorizes private I2B-C implementation only. It does not itself
claim that I2B-C Rust exists.

## 1. Purpose and boundary

I2B-C privately derives one candidate-definition meet per exact closed
candidate arm and then one protocol-use outcome for the complete closed use.
It consumes only sealed I1, I2A, I2B-A, and I2B-B authority.

This checkpoint does not publish CallableTopology V5, migrate EffectAudit,
mint a new `EffectAuditedProgramIdentity`, implement UsageLinearity, or reopen
target/backend work. Production remains on V4 and stops at:

```text
EffectAuditedCompilation
    -> UsageLinearityAuditUnavailable
```

The future implementation remains private beneath
`usage_linearity_handoff_v5`, preferably in
`i2b_candidate_protocol_meet.rs`. No production module may consume it.

## 2. Frozen predecessor authority

I2B-C may consume only:

```text
I1 stable semantic, protocol, and capture substrate
I2A source/bound/executable identities and V5-safe owner identities
I2B-A occurrence-local traversal origin replay
I2B-B occurrence-local ordinary origin replay
I2B-B per-origin subject requirements
I2B-B ordinary invocation contexts
I2B-B traversal protocol-reference records
```

It must not reconstruct authority from V4 candidate sets, helper `DefId`
equality, local protocol IDs, semantic content alone, construction-table scans,
display names, insertion order, post-UL capability, or physical facts.

All native I2B-C records and the private root seal before V4 is consulted. V4
is a terminal nonauthority compatibility oracle only.

## 3. Arm-free use-site identity

Introduce a private domain-separated identity equivalent to:

```text
StableCallableProtocolUseSiteIdentityV1 {
    owner: StableCallableOwnerDefinitionIdentityV5,
    structural_occurrence: owner-relative path,
    use_kind:
        OrdinaryIndirectCall
        OptionTraversalCallback
        VectorTraversalCallback,
    callback_component_path: exact path when applicable,
    schema: V1,
}
```

The use-site identity excludes:

```text
semantic protocol
artifact-local CallableEntrySignatureId
candidate arm or candidate set
candidate declarations and requirements
meet fields or outcome
V4 authority
CallableTopology V5 identity
EffectAudit or UsageLinearity coordinates
```

One use occurrence has one use-site identity regardless of candidate count.
A shared graph node at two structural paths has two identities. Ordinary,
Option traversal, and Vector traversal sites are domain-distinct.

## 4. Declaration-producer identity and use relation

Declaration creation and requirement production are disjoint stable identity
domains. I2B-C must not add a declaration rule to the frozen exhaustive
compiler-generated requirement-rule enum.

Use a declaration-producer domain equivalent to:

```text
StableCallableProtocolDeclarationProducerIdentityV1 =
    SourceProtocolDeclarationV1
  | BuiltinProtocolDeclarationV1
  | GeneratedDefinitionProtocolDeclarationV1
  | GeneratedConstructionProtocolDeclarationV1
  | GeneratedClosedProtocolUseDeclarationV1 { use_site }
  | ImportedProtocolDeclarationV1
```

The current I2B-C producer is only
`GeneratedClosedProtocolUseDeclarationV1 { use_site }`. Other variants name
the distinct frozen declaration-origin families and do not authorize new
current producers.

The two namespaces remain type-separated:

```text
StableCallableProtocolDeclarationProducerIdentityV1
    -> StableCallableProtocolDeclarationIdentity

StableCallableRequirementProducerIdentityV1
    -> candidate/protocol usage requirement
```

Resolve a closed I2B-B `PendingClosedMeetDeclaration` with an exact generated
declaration equivalent to:

```text
StableCallableProtocolDeclarationIdentity {
    producer = GeneratedClosedProtocolUseDeclarationV1 { use_site }
}
```

The declaration is a stable compiler-generated creation coordinate. It is
constructed before either meet and excludes semantic protocol content,
candidate facts, contributor requirements, and meet results.

Semantic content remains in a separate relation sum equivalent to:

```text
PrivateCallableProtocolUseRelationV1 =
    Closed {
        local_lookup_coordinate,
        use_site,
        declaration,
        semantic_protocol,
    }
  | OpenUnresolved {
        local_lookup_coordinate,
        use_site,
        semantic_protocol,
        disposition = OpenAdmissionRequired,
    }
  | OpenDeclared {
        local_lookup_coordinate,
        use_site,
        declaration,
        semantic_protocol,
        admission_requirement,
    } // future and unavailable in current production
```

The artifact-local lookup coordinate never enters canonical bytes. Independent
validation proves that it resolves to the stored semantic protocol. Every
variant has an explicit canonical tag. Closed relations require an exact
generated or independently supplied declaration. Current open uses produce
`OpenUnresolved`, which contains no declaration. Constructing `OpenDeclared`
without future declared protocol and admission authority is a structured
unavailable-authority error.

Required identity consequences are:

```text
same use site + changed candidate set
    -> same declaration
    -> different candidate/protocol outcome

same use site + changed semantic protocol
    -> same declaration
    -> different semantic relation and protocol outcome

same semantic protocol at a different use site
    -> different declaration
```

`ClosedCandidateMeet` remains solely in the requirement-producer domain and
cannot retroactively become the declaration's creation coordinate. Its
canonical payload carries a stage tag equivalent to:

```text
ClosedCandidateMeetStageV1 =
    CandidateDefinitionSubjectMeetV1
  | ProtocolCandidateMeetV1
```

The candidate stage binds ordered subject-requirement contributors. The
protocol stage binds ordered candidate-requirement contributors. The stage and
complete contributor list enter the requirement-producer identity.

Candidate-origin declarations remain plural provenance and cannot replace the
singular use declaration. A future independently produced exact declaration
must be validated and retained rather than regenerated. An
`OpenAdmissionRequired` context remains unresolved and receives no generated
closed declaration; it produces only the `OpenUnresolved` relation.

## 5. Candidate-definition meet

For each exact closed candidate arm, collect every occurrence-local I2B-B
subject requirement proven to reach that arm. Construct a stable subject
equivalent to:

```text
CandidateDefinition {
    candidate_owner,
    flow_occurrence,
    v5_candidate_arm,
    ordered_contributing_subject_requirements,
}
```

Contributors are ordered by complete canonical requirement bytes and must be:

```text
nonempty
strictly ordered
duplicate-free
complete for the exact I2B-A/B occurrence and arm
bound to the same candidate definition
bound to the expected semantic protocol
```

Two origins for one candidate produce one meet with two contributors. No
origin may be selected, globally unioned, or omitted.

The candidate meet outcome is explicit:

```text
CandidateDefinitionMeetOutcomeV1 =
    Requirement(CandidateCallableUsageRequirementV1)
  | NoCommonProtocol(CanonicalCandidateNoCommonProtocolV1)
```

The requirement binds the candidate subject, exact use-site declaration,
expected semantic protocol, met fields, `ClosedCandidateMeet` producer with
stage `CandidateDefinitionSubjectMeetV1`, ordered contributor identities,
disposition, complete bytes, and collision-checked fingerprint.

The candidate record also retains independently reconstructible metadata:

```text
ordered candidate_origin_declarations
ordered contributing subject requirements
```

The stored declaration list is never trusted. It must equal the declarations
reconstructed from the complete contributor set. Contributor requirements keep
their origin declarations; the candidate requirement binds the separate
use-site declaration.

Missing, foreign, duplicated, or malformed contributors are structured errors
and publish no candidate outcome. Field incompatibility is
`NoCommonProtocol`, not a derivation error.

## 6. Protocol-level meet and NoCommonProtocol propagation

For each closed use, collect exactly one candidate-definition outcome for every
dense V5 arm in V5 order. Require a nonempty candidate set, no duplicate
candidate definition, complete arm coverage, one use declaration, one semantic
protocol, and exact equality with I2B-A/B candidate authority.

The closed-use result is:

```text
ClosedProtocolUseMeetOutcomeV1 =
    Requirement(CallableProtocolUsageRequirementV1)
  | NoCommonProtocol(CanonicalClosedUseNoCommonProtocolV1)
```

If every arm produced `Requirement`, perform the protocol-level field meet. A
successful requirement binds the exact use-site declaration, semantic
protocol, ordered candidate requirements, met fields,
`ClosedCandidateMeet` with stage `ProtocolCandidateMeetV1`, disposition,
complete bytes, and fingerprint.

If any arm produced candidate-level `NoCommonProtocol`, do not discard or
filter that arm and do not run a successful protocol meet. Produce one
canonical closed-use `NoCommonProtocol` retaining:

```text
exact use site
exact generated or independently supplied use declaration
semantic protocol
every dense candidate arm
every complete candidate-level outcome
exact mismatch authority
```

If all candidate outcomes are requirements but their fields have no common
protocol, produce the same closed-use outcome with a protocol-level mismatch
stage and complete candidate requirements.

`NoCommonProtocol` must never be reinterpreted as `UnsupportedInV1`, malformed
authority, Open, or a smaller compatible candidate set.

### 6.1 Canonical mismatch normal form

No-common outcomes retain all incompatible fields, not the first mismatch
encountered by an implementation. Freeze:

```text
MeetMismatchStageV1 =
    CandidateDefinitionMeet
  | ProtocolCandidateMeet

MeetMismatchFieldV1 =
    EnvironmentConsumption
  | CaptureLifetime
  | LogicalParameterProfile
  | ResultMode

CanonicalMeetMismatchFactV1 {
    stage,
    field,
    ordered_observations: [
        participant identity
        + complete typed observed field value
    ],
}
```

Participant identity is stage-specific and type-tagged. Candidate-stage facts
bind exact subject-requirement identities. Protocol-stage facts bind exact
candidate-requirement identities. When a candidate mismatch is lifted into a
closed-use failure, the observation additionally binds its dense candidate arm
and complete candidate outcome so two candidates cannot exchange mismatch
authority.

Observations are ordered by complete participant bytes. Mismatch facts are
complete, duplicate-free, and ordered by fixed semantic field tag followed by
complete canonical fact bytes. Independent reconstruction recomputes every
mismatching field and rejects an omitted, extra, duplicated, substituted, or
wrong-stage fact.

A `CanonicalCandidateNoCommonProtocolV1` payload binds explicitly:

```text
exact CandidateDefinition subject
exact use-site declaration
exact semantic protocol
CandidateDefinitionMeet stage and requirement-producer identity
complete ordered contributor identities
reconstructed candidate-origin declarations
complete canonical mismatch-fact set
```

A candidate `NoCommonProtocol` therefore retains the same subject/use
coordinates as a successful candidate requirement in addition to its complete
contributor set, origin-declaration provenance, and mismatch facts. A
closed-use `NoCommonProtocol` retains every candidate arm/outcome and either
all lifted candidate-stage facts or all protocol-stage facts. Worklist or
validation order never selects mismatch identity.

## 7. Field-specific meet algebra

Apply the same rules from subject requirements to a candidate requirement and
from candidate requirements to a protocol requirement:

| Field | Meet |
| --- | --- |
| duplicable guarantee | conjunction |
| discardable guarantee | conjunction |
| invocation | `AtMostOnce` if any contributor is `AtMostOnce`, otherwise `Multiple` |
| environment | exact equality or `NoCommonProtocol` |
| capture lifetime | exact equality or `NoCommonProtocol` |
| escape | `CallBound` if any contributor is `CallBound`, otherwise `MayEscape` |
| logical parameter profile | exact complete equality or `NoCommonProtocol` |
| result mode | exact equality or `NoCommonProtocol` |

`false` capability values mean absence of a guarantee, not prohibition.
`Multiple` can satisfy an `AtMostOnce` requirement; `AtMostOnce` cannot satisfy
`Multiple`.

Logical parameter equality includes application-convention identity, logical
arity, dense ordinals, stable semantic objects, usage modes, and profile
rule/version. Domain flattening is forbidden. Construction-local capture paths
and modes do not participate directly in either meet.

### 7.1 Independent meet validation

Successful meets require two independently implemented obligations:

```text
IndependentMeetValidationV1 =
    ContributorSatisfactionValidation
  + CanonicalMeetExactnessValidation
```

Neither validator may call or share the field-combination implementation used
to construct the meet. Both scan the complete predecessor contributor set at
candidate-definition and protocol level and run again during independent
reconstruction.

#### Contributor satisfaction

For every successful candidate meet, each subject requirement must satisfy the
candidate requirement. For every successful protocol meet, each candidate
requirement must satisfy the protocol requirement under:

```text
capability:
    an output guarantee may be true only when every contributor guarantee is true

invocation:
    Multiple satisfies AtMostOnce
    AtMostOnce does not satisfy Multiple

environment:
    exact equality

capture lifetime:
    exact equality

escape:
    MayEscape satisfies CallBound
    CallBound does not satisfy MayEscape

logical parameter profile:
    exact equality

result mode:
    exact equality

disposition:
    output is no less conservative than every contributor and equals the
    canonical maximum
```

Independent reconstruction reruns this satisfaction relation over stored
results after validating their own bytes and fingerprints. An internally
self-consistent but improperly stronger result therefore still rejects.

#### Canonical meet exactness

Satisfaction alone is insufficient because an unnecessarily restrictive value
may still be legal for every contributor. The separate exactness validator
must derive and compare the unique frozen result:

```text
capability:
    stored duplicable
        == conjunction of every contributor duplicable guarantee
    stored discardable
        == conjunction of every contributor discardable guarantee

invocation:
    stored value == AtMostOnce iff any contributor is AtMostOnce
    stored value == Multiple otherwise

environment:
    successful result exists only when every contributor is equal
    stored result == that common value

capture lifetime:
    successful result exists only when every contributor is equal
    stored result == that common value

escape:
    stored value == CallBound iff any contributor is CallBound
    stored value == MayEscape otherwise

logical parameter profile:
    successful result exists only when every complete profile is equal
    stored result == that complete common profile

result mode:
    successful result exists only when every contributor is equal
    stored result == that common value

disposition:
    stored disposition == canonical maximum contributor disposition
```

The exactness implementation must not call a shared `combine_fields`, meet, or
normalization helper used by construction. It independently scans all
contributors, derives each expected field, and compares the complete stored
result. Satisfaction proves legality for every contributor; exactness proves
that the record is precisely the canonical greatest common guarantee frozen by
V1. Neither obligation replaces the other.

## 8. Disposition algebra

Disposition remains distinct from meet failure and malformed authority:

```text
PreUlWellFormed
    < PostUlConformanceRequired
    < UnsupportedInV1
```

For compatible fields, the meet disposition is the maximum contributor
disposition. A complete unsupported contributor therefore yields a retained
`UnsupportedInV1` requirement.

Environment, lifetime, parameter-profile, or result-mode disagreement yields
`NoCommonProtocol`. Missing source authority, foreign declaration, wrong
origin membership, semantic-protocol substitution, orphan CurrentClosure,
invalid canonical bytes, or contradictory predecessor authority yields a
structured derivation error and no record.

## 9. Ordinary, traversal, and open records

Construct domain-separated private prospective records equivalent to:

```text
ProspectiveOrdinaryIndirectProtocolUseV1
ProspectiveTraversalProtocolUseV1
```

Each closed record retains its use site, local lookup coordinate, exact
declaration, `Closed` relation, ordered candidate outcomes, final closed-use
outcome, candidate-origin declaration provenance, use kind, and callback path
when applicable. Prospective closed records retain either a successful
protocol requirement or `NoCommonProtocol`; they do not assume success.

Traversal records additionally bind OptionMap or VectorMap kind and the exact
traversal occurrence. `TraversalProtocolProjection` remains a separate
reference record. It supplies use context but does not inhabit a candidate
requirement, enter the candidate-origin meet, or mint usage/lifetime fields.

For `OpenAdmissionRequired`, publish only a canonical open outcome binding the
use site, declaration-free `OpenUnresolved` relation, open candidate knowledge,
and absent admission authority. Publish no generated closed declaration,
`PendingClosedMeetDeclaration`, candidate meet, or protocol requirement. Do not
select an origin declaration, synthesize a placeholder from semantic bytes, or
encode a zero-candidate closed meet. Open is not closed-empty, currently
observed finite, or maximal-unknown. `OpenDeclared` remains a future unavailable
variant and cannot be manufactured by I2B-C.

Direct static calls with exact direct authority are not forced through this
closed-indirect meet unless the frozen handoff classifies them as protocol-use
meets. I2B-C does not invent callable-result origin authority.

## 10. Canonical identity grammar

Use private domain-separated identities equivalent to:

```text
LOOM\0CALLABLE_PROTOCOL_USE_SITE\0V1
LOOM\0CALLABLE_PROTOCOL_DECLARATION_PRODUCER\0V1
LOOM\0GENERATED_CLOSED_PROTOCOL_USE_DECLARATION\0V1
LOOM\0CALLABLE_PROTOCOL_USE_RELATION\0V1
LOOM\0CALLABLE_CANDIDATE_DEFINITION_MEET\0V1
LOOM\0CALLABLE_CANDIDATE_NO_COMMON_PROTOCOL\0V1
LOOM\0CALLABLE_CLOSED_USE_NO_COMMON_PROTOCOL\0V1
LOOM\0CALLABLE_MEET_MISMATCH_FACT\0V1
LOOM\0CALLABLE_PROTOCOL_MEET\0V1
LOOM\0PROSPECTIVE_ORDINARY_PROTOCOL_USE\0V1
LOOM\0PROSPECTIVE_TRAVERSAL_PROTOCOL_USE\0V1
LOOM\0CALLABLE_I2B_C_ROOT\0V1
```

Canonical bytes use manual tags, fixed-width little-endian integers, length
framing, complete stable predecessor bytes, canonical complete-byte ordering,
and checked lengths/arithmetic. Digests are indexes only. Equal digest with
unequal complete bytes rejects. The protocol-use relation domain has explicit
`Closed`, `OpenUnresolved`, and reserved `OpenDeclared` tags; a declaration is
encoded only in the variants that semantically own one.

The acyclic dependency order is:

```text
use site
    -> generated use declaration

use site + optional declaration authority + semantic protocol
    -> tagged closed/open semantic relation

I2B-B requirements + semantic relation
    -> candidate-definition outcomes

candidate outcomes + semantic relation
    -> protocol outcome

protocol outcome
    -> prospective use record

all records
    -> private I2B-C root
```

No earlier layer contains a later identity. Semantic bytes and meet-producer
bytes substituted into declaration identity must fail reconstruction.

## 11. Independent reconstruction and V4 nonauthority

Reconstruct from I1/I2A/I2B-A/I2B-B using reverse definition order, reverse
occurrence worklist order, and reverse discovery before canonical sorting.
Compare every site, declaration producer, declaration, tagged semantic
relation, candidate subject, contributor, origin declaration, candidate
outcome, complete mismatch-fact set and stage, protocol outcome, prospective
record, open outcome, satisfaction result, canonical payload, and root.

Successful reconstruction independently checks that every contributor
satisfies its stored meet result. It must not reuse the meet constructor.

Only after the root seals may a terminal adapter compare occurrence shape,
open/closed state, candidate definitions, V4-local candidate order, and local
semantic lookup. It cannot validate declarations, origins, requirements,
meets, dispositions, or V5 order.

Ordinary and traversal fixtures must deliberately use opposite V4/V5 candidate
orders. V4 mutation leaves all sealed I2B-C bytes unchanged and fails only the
adapter. V5 mutation fails native reconstruction. The bridge uses exact
definition/I2A-owner authority, never ordinal equality.

## 12. Resource and transaction contract

Checked counters cover use sites, declaration producers, closed declarations,
closed/open semantic relations, candidate meets, subject/declaration
memberships, candidate and closed-use `NoCommonProtocol` records, mismatch
facts and observations, protocol meets, prospective ordinary/traversal records,
open outcomes, independent satisfaction work, field/disposition work, canonical
bytes, reconstruction work, and aggregate I2B-C work.

Each operation contributes exactly once to aggregate work. Counter values are
readiness data and do not enter semantic identity. Exact limits succeed;
one-over, checked overflow, aggregate overflow, and injected failure reject
without publishing a private result. Construction, reconstruction,
destruction, and late failure must be safe on a 512 KiB stack.

## 13. Mandatory crucibles

At minimum prove:

### Declaration separation

1. Two origin requirements share one local protocol and equal semantic fields
   but retain distinct declarations.
2. A candidate meet retains both complete contributor identities.
3. Candidate and protocol requirements bind the use declaration, never either
   origin declaration.
4. Replacing the use declaration with an origin declaration rejects.
5. Swapping origin declarations between contributors rejects.
6. Duplicate or dropped declarations reject reconstruction.
7. Content-only declaration lookup rejects ambiguity.
8. Local protocol-ID renumbering preserves every stable byte.

### Use-site and declaration identity

9. Same site and semantic protocol with a changed candidate set preserves the
   declaration and changes the candidate/protocol outcome.
10. Same site with a changed semantic protocol preserves the declaration and
    changes the semantic relation and protocol outcome.
11. The same candidates and semantic protocol at two sites produce distinct
    declarations.
12. Ordinary, Option traversal, and Vector traversal sites are domain-distinct.
13. Candidate-arm identity never enters the arm-free use-site or declaration.
14. Semantic-protocol bytes substituted into declaration identity reject.
15. A declaration reconstructed from candidate requirement bytes rejects.
16. Replacing the generated declaration rule with the `ClosedCandidateMeet`
    requirement producer rejects.

### Candidate-definition meet

17. One candidate with one exact origin produces one candidate requirement.
18. One candidate with two compatible construction origins retains both.
19. One candidate with direct plus construction origins retains both.
20. Two origins with incompatible lifetime produce candidate
    `NoCommonProtocol`.
21. Dropped, extra, duplicated, or globally unioned origin requirements reject.
22. Candidate-definition or arm substitution rejects.
23. Candidate semantic-protocol substitution rejects.
24. Candidate-origin declaration-list tampering rejects.

### Protocol meet and propagation

25. A singleton candidate set produces one protocol requirement.
26. Two candidates with equal fields produce one complete requirement.
27. Duplicable and discardable guarantees conjunct independently.
28. Invocation becomes `AtMostOnce` if any contributor requires it.
29. Environment disagreement produces `NoCommonProtocol`.
30. Lifetime disagreement produces `NoCommonProtocol`.
31. Escape becomes `CallBound` if any contributor is call-bound.
32. Logical parameter-profile disagreement produces `NoCommonProtocol`.
33. Result-mode disagreement produces `NoCommonProtocol`.
34. One candidate-level `NoCommonProtocol` propagates to one closed-use
    `NoCommonProtocol` retaining every arm and complete outcome.
35. Propagation never drops the incompatible arm or reruns the meet over only
    compatible candidates.
36. Empty candidate sets reject as malformed closed authority.
37. Duplicate candidates reject.
38. Candidate discovery-order perturbation preserves the canonical result.
39. Candidate-arm tampering rejects.

### Disposition separation

40. All pre-UL contributors produce `PreUlWellFormed`.
41. One post-UL contributor produces `PostUlConformanceRequired`.
42. One complete unsupported contributor produces `UnsupportedInV1`.
43. Complete unsupported remains a record, not an exception.
44. Missing or contradictory authority remains an error, not unsupported.
45. No-common fields remain `NoCommonProtocol`, not unsupported or error.

### Traversal and open uses

46. Closed OptionMap callback use derives a complete outcome.
47. Closed VectorMap callback use derives a complete outcome.
48. Ordinary and traversal prospective records cannot substitute.
49. `TraversalProtocolProjection` creates no candidate requirement or usage
    field.
50. Open ordinary invocation produces no closed declaration or meet.
51. Open traversal produces no closed declaration or meet.
52. Fabricated finite candidates at an open site reject.

### Canonical authority and reconstruction

53. Ordinary V4 and V5 candidate orders may be deliberately opposite.
54. Traversal V4 and V5 candidate orders may be deliberately opposite.
55. V4 mutation leaves native I2B-C bytes unchanged and fails only the adapter.
56. V5 mutation fails independent native reconstruction.
57. Equal digest with unequal candidate-meet bytes rejects.
58. Equal digest with unequal protocol-outcome bytes rejects.
59. Reverse-order reconstruction produces identical complete bytes.
60. Contributor-list, mismatch-record, prospective-record, and root tampering
    reject.

### Resources and firewalls

61. Every local resource has an exact-limit success and one-over rejection.
62. Aggregate exact-limit/one-over and checked-overflow gates reject atomically.
63. 512 KiB construction, reconstruction, ordinary destruction, and late
    failure are stack-safe.
64. No production consumer can name or construct I2B-C output.
65. CallableTopology V4 and EffectAudit identities remain byte-identical; the
    pipeline still returns `UsageLinearityAuditUnavailable`; target/backend
    modules remain sealed.

### Bounded correction gates

66. Declaration-producer and requirement-producer identities cannot substitute
    or decode as one another.
67. Candidate and protocol meet stages have distinct producer bytes; changing
    the stage rejects.
68. Closed and `OpenUnresolved` relations cannot substitute.
69. `OpenUnresolved` contains no declaration, pending declaration, candidate
    declaration, or semantic-content placeholder.
70. Current I2B-C rejects `OpenDeclared` without future declaration and
    admission authority.
71. Simultaneous environment and lifetime disagreement records both mismatch
    facts.
72. Simultaneous parameter-profile and result-mode disagreement records both
    mismatch facts.
73. Omitting either fact from a multi-field mismatch rejects reconstruction.
74. Reordering mismatch discovery preserves canonical bytes after sorting.
75. Changing mismatch stage, field tag, participant, observed value, or dense
    candidate arm rejects.
76. Candidate `NoCommonProtocol` retains every contributor and reconstructed
    candidate-origin declaration.
77. Changing a false output capability guarantee to true rejects independent
    satisfaction validation even after internally rebuilding record bytes and
    fingerprint.
78. Changing an `AtMostOnce` meet result to `Multiple` when one contributor is
    `AtMostOnce` rejects independent satisfaction validation.
79. Changing a `CallBound` meet result to `MayEscape` when one contributor is
    `CallBound` rejects independent satisfaction validation.
80. Changing any exact-equality environment, lifetime, parameter profile, or
    result field rejects independent satisfaction validation.
81. When every contributor guarantees duplicable, changing stored duplicable
    from true to false rejects canonical-exactness validation.
82. When every contributor permits `Multiple`, changing the stored invocation
    to `AtMostOnce` rejects canonical-exactness validation.
83. When every contributor permits `MayEscape`, changing stored escape to
    `CallBound` rejects canonical-exactness validation.
84. When every contributor is `PreUlWellFormed`, changing the stored
    disposition to `PostUlConformanceRequired` or `UnsupportedInV1` rejects
    canonical-exactness validation.

Crucibles 77 through 84 run at both candidate-definition and protocol meet
levels wherever constructible. Each tampered record has its own canonical
bytes and fingerprint rebuilt before validation so rejection is
predecessor-derived, not a stale-byte check.

## 14. Validation and review artifacts

The future implementation must use:

```text
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS=2
toolchain=stable-x86_64-pc-windows-msvc
```

Run:

```powershell
cargo +stable-x86_64-pc-windows-msvc test --lib i2b_c_ -j 2 -- --test-threads=1
cargo +stable-x86_64-pc-windows-msvc test --lib usage_linearity_handoff_v5 -j 2 -- --test-threads=1
cargo +stable-x86_64-pc-windows-msvc test --lib compiler::callable_materialization -j 2 -- --test-threads=1
cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2 -- --test-threads=1
cargo +stable-x86_64-pc-windows-msvc test --all-features --lib -j 2 -- --test-threads=1
cargo +stable-x86_64-pc-windows-msvc test --lib compiler::backend_regression::lir_golden -j 2 -- --test-threads=1
cargo +stable-x86_64-pc-windows-msvc test --lib compiler::backend_regression::native_jit -j 2 -- --test-threads=1
cargo +stable-x86_64-pc-windows-msvc test --doc -j 2
cargo +stable-x86_64-pc-windows-msvc test --all-features --doc -j 2
cargo +stable-x86_64-pc-windows-msvc check --all-features -j 2
cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check
cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest
git diff --check
git show --check --oneline HEAD
git status --porcelain=v1
```

Its implementation review must record exact type/identity inventories,
dependency diagram, declaration derivation, both meet algorithms, field table,
disposition algebra, use/outcome census, canonical grammar, terminal V4
adapter, resources, failure stages, crucibles, validation counts, and explicit
nonclaims.

## 15. Stop condition

Stop after private I2B-C meets and adversarial review. Do not begin full V5
topology/SCC assembly, publication, or EffectAudit migration without separate
authority.
