# UL-CM-I2B-D: Private Prospective CallableTopology V5 and SCC Authority

Status: C4-corrected documentation contract and bounded R3 private
implementation approved and frozen after immutable source-package review;
production remains on `CallableTopology` V4 and stops at
`UsageLinearityAuditUnavailable`.

## 1. Frozen entry authority

This contract starts from the clean conformance commit tagged
`loom-v0.3.2-ul-cm-i2b-c`:

```text
tag target / conformance HEAD:
    ea3071dee4727c952273092d25318f64390188b7

I2B-C-R1 source:
    30e5a1a7f02f3841f8524d99e5abd1a611e32030

I2B-C-R1 implementation audit:
    b91c30949ae14521b3e314f214eeb8fd0ca0d538

branch at contract entry:
    codex/w1-cm-t-r2

remote comparison at contract entry:
    ahead 10, behind 0

worktree at contract entry:
    clean

I2B-D-C1 reviewed contract:
    4064e9b2d4496102e1876025a95f33c3a603a417

I2B-D-C2 reviewed contract:
    c3319423afdcac92dbd668e2d053c03b354376c0

I2B-D-C3 reviewed contract:
    ce3722c1535381e6ce8198cd75e4c849b5c34564
```

I2B-D consumes the frozen I2A, I2B-A, I2B-B, and I2B-C-R1 authority. It must
not reinterpret or simplify their candidate/protocol meets.

The central invariant is:

```text
call-graph reachability
    is not erased by requirement incompatibility

but

successful V5 publication
    requires every usage-authority blocker to be discharged
```

## 2. Scope and nonclaims

I2B-D privately derives one complete prospective V5 assembly containing the
language call graph, open dependencies, SCCs, condensation authority, usage
relations, capture relations, and frozen I2B-C outcomes. It then returns either
an eligible or blocked result over the same complete assembly core.

I2B-D does not:

- replace or mutate production `CallableTopology` V4;
- publish `CallableTopology` V5;
- change an EffectAudit predecessor or mint a new EffectAudited identity;
- implement UsageLinearity;
- reopen signing, optimization, target selection, representation, ownership,
  LIR, JIT, AOT, or any backend phase;
- infer semantic authority from ABI, layout, RC actions, LIR use counts, or
  `OwnershipConvention`;
- implement generic syntax or generic monomorphization.

## 3. Exhaustive current language-call census

The current MonoCat call-bearing forms and traversal callback sites freeze this
exhaustive V5 taxonomy:

```text
CallableLanguageCallSiteKindV5 =
    ApplyStatic
  | TailCallToDefinition
  | TailSelfRecurrence
  | CurrentClosureInvocation
  | OrdinaryIndirectEval
  | OptionTraversalCallback
  | VectorTraversalCallback
```

| Current source form | V5 kind | Executable relation | Argument authority |
| --- | --- | --- | --- |
| `CatApplyStatic { callee, args }` | `ApplyStatic` | exact concrete target; closure target rejected | explicit argument expression |
| `CatTailRec { func }`, `func != owner` | `TailCallToDefinition` | exact concrete target | current morphism input |
| `CatTailRec { func }`, `func == owner` | `TailSelfRecurrence` | exact owner/self target | current morphism input |
| `CatEval { closure = CatCurrentClosure, arguments }` | `CurrentClosureInvocation` | exact enclosing recursive helper | explicit argument expression |
| every other `CatEval` | `OrdinaryIndirectEval` | complete closed candidates or one open dependency | explicit argument expression |
| OptionMap callback | `OptionTraversalCallback` | complete closed candidates or one open dependency | traversal callback component |
| VectorMap callback | `VectorTraversalCallback` | complete closed candidates or one open dependency | traversal callback component |

`GlobalInitializer` and generated-helper status classify a target/owner. They
are not additional language call kinds. No name re-resolution or global scan
may manufacture an edge.

Every occurrence binds:

- its exact stable V5 source owner;
- its owner-relative structural path;
- its V5 call-site kind;
- callback component path when applicable;
- the exact semantic protocol content used at the site;
- its concrete target, complete candidates, or open relation, as appropriate.

### 3.1 Direct-call code-target authority

Current V1 supports exactly the callee-owned definition protocol already
issued for each stable V5 owner. This is code-target authority, not callable
value/construction authority:

```text
DirectCallCodeTargetAuthorityV1 {
    target_owner,
    target_definition_protocol_ref: TopologyBoundCallableProtocolRefV5,
    target_declaration_producer:
        StableCallableProtocolDeclarationProducerIdentityV1::
            GeneratedDefinitionProtocolDeclarationV1 { target_owner },
    canonical_bytes,
    identity,
}
```

The declaration-producer identity is in the declaration-creation namespace. It
is not the `GeneratedCallableRuleV1::DirectDefinition` requirement producer,
even when the frozen I1 canonical payload transitively binds that rule identity.
The two domains must not cross-decode or substitute.

The selection chain is exact and owner-relative:

```text
stable target owner
    -> unique generated-definition declaration producer
    -> exact TopologyBoundCallableProtocolRefV5
    -> separate semantic protocol content
```

Current V1 does not define a direct-only interface alternative. A direct call
must never mint `GeneratedClosedProtocolUseDeclarationV1`; that producer
belongs only to the I2B-C closed indirect/traversal-use boundary.

Local `CallableEntrySignatureId`, semantic content equality, canonical-first
lookup, signature-first lookup, and call-site declaration generation are
forbidden selectors. Zero or multiple exact owner-to-definition protocol refs
is malformed predecessor authority and therefore an error.

### 3.2 Direct invocation-subject authority

The code definition that executes and the callable value that authorizes its
invocation are separate facts:

```text
DirectCallInvocationSubjectV1 =
    StaticDefinitionApplication {
        exact_definition_authority,
    }
  | TailDefinitionApplication {
        caller_entry_input_authority,
    }
  | TailSelfRecurrence {
        caller_entry_input_authority,
        exact_owner_recurrence_authority,
    }
  | CurrentClosureValue {
        current_closure_occurrence,
        exact_recursive_helper,
        ordered_inherited_recursive_constructions: [
            { construction_authority,
              construction_protocol_ref,
              capture_contract }
        ],
        recursive_current_requirement,
        capture_lifetime_class: CapturedEnvironment,
        capture_lifetime_rule: RecursiveCurrentLifetimeV1,
    }
```

The exhaustive mapping is:

```text
ApplyStatic              -> StaticDefinitionApplication
TailCallToDefinition     -> TailDefinitionApplication
TailSelfRecurrence       -> TailSelfRecurrence
CurrentClosureInvocation -> CurrentClosureValue
```

Every `CurrentClosureValue` retains every compatible inherited Fix/recursive-
Curry origin in complete construction-identity order, the corresponding
construction-origin protocol ref for each origin, the exact recursive helper,
capture contracts, and the complete recursive-current requirement. Each
construction protocol's semantic content must equal the code target's semantic
protocol, but construction declarations remain distinct from the helper's
definition declaration. Helper equality cannot mint, select, or replace any
construction authority.

Dropping or selecting one of multiple inherited origins is an error. Replacing
the construction-bound subject with only the helper definition ref is an error.
These facts enter the full direct application relation, not graph/SCC identity.

A `TailCallToDefinition` targeting a distinct `DefinitionKind::Closure` needs
exact environment-transfer invocation-subject authority. Current V1 has no
such authority, so the occurrence is an Error for missing required environment
authority; the definition protocol alone cannot authorize it. A future direct
zero-capture closure rule requires a separately versioned contract.

### 3.3 Direct-call actual/formal authority

EI77 bounded producer amendment (owner approved 2026-09-30): Structure syntax
records its actual Eval source-argument count before wrapping; counts never come
from the callee. For EntryV1 explicit arguments, an omitted full node signature
may be supplied only by the existing semantic producer's exact owner/root/arity
and reachable-node result record classified from an environment-free **unprojected
solved output**. Projection erasure alone does not establish source-result
authority. Full-signature omission for Environment inputs, indexed-capture
exclusion, and Baseline's missing-signature error remain. Reuse the retained
semantic object and meter body/owner/result lookup work before reading it.
The inline classification is included in source equality and the existing logical
record census. This selects neither a new formal convention nor a curried-self
adapter; actual/formal disagreement still fails closed. See
[EI77](../audits/LOOM_EI77_SOURCE_ARGUMENT_AUTHORITY_AND_INLINE_ACCOUNT.md).

Direct and recursive direct-use records carry a call-scoped tagged argument
relation over stable semantic coordinates:

```text
DirectCallArgumentRelationV1 =
    ExplicitArgumentExpression {
        call_occurrence,
        argument_expression_occurrence,
        source_application_convention,
        ordered_logical_actuals: [
            { ordinal, stable_semantic_value_coordinate,
              semantic_object_identity }
        ],
    }
  | CurrentMorphismInput {
        call_occurrence,
        caller_entry_input_authority,
        caller_application_convention,
        ordered_logical_actuals: [
            { ordinal, stable_semantic_value_coordinate,
              semantic_object_identity }
        ],
    }
```

The occurrence and semantic value coordinates exclude `MonoCatId`, raw child
IDs, physical component paths, and inferred product-tree positions. Reusing one
argument graph node at two call paths produces two call-scoped relations.

`CatApplyStatic` uses `ExplicitArgumentExpression`. Both `CatTailRec` cases use
`CurrentMorphismInput`. Independent validation compares the actual relation to
the callee-owned expected profile for exact application convention, logical
arity, dense ordinals, per-ordinal semantic object identity, and parameter
usage mode. The caller owns a tail call's current input while the callee owns
the expected profile. Equal product shape is not compatibility authority. A
different convention requires an explicitly frozen semantic adapter; current
V1 has no implicit flattening adapter.

```text
ApplicationConventionAdapterRequestV1 {
    source_convention,
    target_convention,
    ordered_source_logical_values,
    ordered_target_logical_parameters,
    exact_semantic_object_correspondence,
    required_adapter_rule_class,
    canonical_bytes,
    identity,
}

ApplicationConventionAdapterRuleClassV1 =
    UnitInsertion
  | UnitElision
  | ProductSpread
  | ProductGather

DirectCallApplicationMatchV1 =
    ExactApplicationMatch
  | AdapterRequired(ApplicationConventionAdapterRequestV1)

DirectCallApplicationAuthorityV1 {
    call_occurrence,
    call_site_kind,
    code_target_authority: DirectCallCodeTargetAuthorityV1,
    invocation_subject_authority: DirectCallInvocationSubjectV1,
    expected_parameter_profile,
    semantic_result_mode,
    actual_argument_relation,
    application_match,
    canonical_bytes,
    identity,
}

DirectCallDerivationEvidenceV1 =
    ExactRule {
        rule_request,
        exact_rule_producer,
        exact_rule_registry_membership,
    }

CompleteProducerClassCensusV1 {
    derivation_profile,
    registry_kind: DirectRule | ApplicationAdapter,
    exact_request,
    requested_class,
    complete_matching_producers,
    matching_semantics_version,
    canonical_bytes,
    identity,
}

DirectCallUsageOutcomeV1 =
    Requirement {
        application: DirectCallApplicationAuthorityV1,
        derivation_profile:
            CallableTopologyDerivationProfileIdentityV1,
        derivation_evidence: DirectCallDerivationEvidenceV1,
        disposition:
            PreUlWellFormed
          | PostUlConformanceRequired
          | UnsupportedInV1,
        canonical_bytes,
        identity,
    }
  | RuleUnavailable {
        application: DirectCallApplicationAuthorityV1,
        derivation_profile:
            CallableTopologyDerivationProfileIdentityV1,
        unavailable_stage: DirectRule | ApplicationAdapter,
        exact_request,
        complete_matching_producer_census:
            CompleteProducerClassCensusV1,
        canonical_bytes,
        identity,
    }
```

`DirectCallUsageRelationV1` exists only for a `Requirement` outcome and binds
that outcome, rule producer, and disposition. `RuleUnavailable` never fabricates
a successful relation.

The actual/formal decision procedure is total:

1. Independently validate actual and formal profiles. Missing, foreign,
   malformed, internally contradictory, non-dense, or noncanonical authority
   is Error.
2. Exact convention, logical arity, ordinals, semantic objects, and usage modes
   produce `ExactApplicationMatch`.
3. Otherwise construct a complete canonical adapter request only when every
   source and target logical coordinate has a total semantic-object
   correspondence and a defined adapter rule class.
4. A valid adapter request with an empty complete matching-producer census
   produces `RuleUnavailable` and `DirectCallUsageRuleUnavailable`.
5. If no total semantic correspondence exists, return Error.

The bounded V1 classification is:

```text
zero parameters <-> one Unit parameter
    -> UnitInsertion or UnitElision request when correspondence is total;
       otherwise Error

one product-valued parameter <-> multiple product-convention parameters
    -> ProductSpread or ProductGather request when exact product-member
       semantic objects correspond densely; otherwise Error

different logical arities
    -> adapter request only for one of the two Unit or two Product classes
       above with total dense correspondence; every other mismatch is Error

different per-ordinal semantic objects
    -> Error

different parameter usage modes
    -> Error
```

For an exact application, derive one exact direct-rule request and enumerate
every producer matching it under the bound matching semantics. Zero matches
produce `RuleUnavailable`; exactly one produces `Requirement` with
`DirectCallDerivationEvidenceV1::ExactRule`; more than one is ambiguous registry
authority and returns Error. Canonical-first selection is forbidden.

Adapter execution remains unavailable in I2B-D V1. A well-formed adapter
request with an empty matching census becomes `RuleUnavailable`. A derivation
profile claiming an accepted matching adapter producer is invalid for this V1
boundary and returns Error; it cannot manufacture `Requirement` without a
separately frozen adapted-application and resulting direct-rule derivation
chain.

Independent validation reconstructs the complete bound registry or exact
class-scoped complete census. Failed lookup alone is not absence authority.
`Requirement` proves its exact producer exists and is the unique accepted match;
`RuleUnavailable` proves the complete matching census is empty.

Code-target, invocation-subject, argument, adapter-request, application,
outcome, and successful usage-relation records each use distinct domains,
complete canonical bytes, identities, and complete-byte collision closure.

### 3.4 Two distinct recursive-current meanings

`TailSelfRecurrence` binds the exact owner, exact tail-call occurrence, current
semantic input, and tail-recurrence rule. It does not require a recursive
construction origin merely because V4 calls the edge `RecursiveCurrent`.

`CurrentClosureInvocation` binds the exact `CatCurrentClosure` occurrence, the
complete `CurrentClosureValue` invocation subject, explicit call arguments, and
the helper code target. Helper equality alone is insufficient. Missing,
foreign, ambiguous, or incomplete inherited construction authority is an
error.

### 3.5 Direct application and outcome cardinality

Every concrete direct edge has exactly:

```text
one DirectCallApplicationAuthorityV1
one DirectCallUsageOutcomeV1
```

A `Requirement` outcome has exactly one `DirectCallUsageRelationV1`. A
`RuleUnavailable` outcome has none. The complete application and outcome remain
in the common semantic core even when publication is blocked.

## 4. Inputs, errors, and outcomes

The private derivation may consume only sealed semantic/source owner authority,
MonoCat structural authority, the complete I2B-A/B/C private records, and
explicit checked resource limits.

Malformed analysis does not produce a respectable blocked topology:

```text
missing, foreign, contradictory, duplicated, or malformed predecessor authority
canonical digest collision with unequal complete bytes
resource exhaustion or checked-arithmetic failure
graph inconsistency or reconstruction mismatch
    -> structured compiler error
    -> no Eligible or Blocked result
```

Complete authority that is valid but unsupported by the current V1 rule
registry produces `Blocked`.

Both outcomes retain the same complete core:

```text
PrivateProspectiveCallableTopologyV5Outcome =
    Eligible {
        core: PrivateCallableTopologyV5AssemblyCore,
        eligibility_profile: CallableTopologyEligibilityProfileIdentityV1,
        prospective_topology_identity,
        readiness,
    }
  | Blocked {
        core: PrivateCallableTopologyV5AssemblyCore,
        eligibility_profile: CallableTopologyEligibilityProfileIdentityV1,
        blockers,
        blocked_assembly_identity,
        readiness,
    }
```

Eligibility must not cause a second, filtered, or differently ordered graph
build.

## 5. Common complete assembly core

`PrivateCallableTopologyV5AssemblyCore` retains, canonically and without silent
gaps:

1. the complete definition inventory and stable V5 owners;
2. semantic protocol content, stable declarations, and topology-bound refs;
3. producer identities and source parameter/result authority;
4. all callable constructions and construction-local capture contracts;
5. the exact `CallableTopologyDerivationProfileIdentityV1`;
6. all direct-call code targets, invocation subjects, application authorities,
   argument relations, usage outcomes, and successful usage relations;
7. all frozen I2B-C ordinary closed/open use records;
8. all OptionMap and VectorMap closed/open callback records;
9. all Iterate sites and occurrence-sensitive calls beneath each step;
10. all candidate origins, requirements, and candidate/protocol outcomes;
11. behavior-only concrete direct and candidate edges;
12. behavior-only open dependencies;
13. `LanguageCallGraphIdentityV5`;
14. complete SCC records and `CallableSccAuthorityIdentityV5`;
15. condensation dependencies and deterministic callee-first order;
16. exact cross-relations from graph facts to provenance/usage authority;
17. complete derived indexes;
18. an independently reconstructible witness and measured resource account.

Blocked assembly retains every incompatible or unsupported candidate edge.
Neither candidate failure nor admission failure may remove runtime-call
possibility from the core.

### 5.1 Assembly-core semantic identity

The common semantic core has its own domain:

```text
LOOM\0CALLABLE_TOPOLOGY_ASSEMBLY_CORE\0V1
```

`PrivateCallableTopologyV5AssemblyCoreIdentityV1` encodes these authoritative
families exactly once and in this order; each family is internally ordered by
complete canonical record bytes:

1. definitions and V5 owner identities;
2. semantic callable protocols;
3. stable declarations and topology-bound references;
4. declaration and requirement producers;
5. construction-local capture contracts;
6. callable constructions;
7. `CallableTopologyDerivationProfileIdentityV1`;
8. direct-call code-target and invocation-subject authority, application
   authorities, argument relations, usage outcomes, and successful usage
   relations;
9. frozen I2B-C ordinary-use records;
10. frozen I2B-C traversal-use records;
11. Iterate records;
12. callable origins and requirements;
13. behavior call occurrences;
14. concrete direct and candidate edges;
15. open dependencies;
16. `LanguageCallGraphIdentityV5`;
17. canonical pre-condensation SCC records;
18. `CondensationAuthorityV5`;
19. graph-to-usage/provenance cross-relations.

Derived lookup indexes, the reconstruction witness, readiness, resource/peak
counts, blocker identities and blocker-membership indexes, V4 correspondence,
failure-injection state, and diagnostic formatting remain inseparably owned and
independently validated but do not enter semantic core identity.

Derivation authority uses a core-semantic domain:

```text
LOOM\0CALLABLE_TOPOLOGY_DERIVATION_PROFILE\0V1

CallableTopologyDerivationProfileIdentityV1 {
    direct_rule_registry_identity,
    application_adapter_registry_identity,
}
```

Each strongly typed registry identity commits to its registry schema/version,
matching-and-selection semantics version, complete ordered producer census,
producer classes, supported request classes, complete canonical bytes, and a
collision-checked fingerprint. Duplicate producer identities, duplicate
entries, and two accepted matches for one V1 request without an explicitly
frozen precedence rule are Error. Current V1 has no precedence rule and never
uses canonical-first selection.

Because direct outcomes are registry-relative, every outcome in one core binds
the one exact derivation profile encoded by that core. Mixed-profile outcomes
reject. A registry/profile change requires complete outcome reconstruction and
changes common-core identity while preserving graph/SCC identity.

Eligibility policy uses a separate outcome-layer domain:

```text
LOOM\0CALLABLE_TOPOLOGY_ELIGIBILITY_PROFILE\0V1

CallableTopologyEligibilityProfileIdentityV1 {
    eligibility_policy_version,
    blocker_classification_profile,
}
```

```text
ProspectiveCallableTopologyIdentityV5 =
    CallableTopologyEligibilityProfileIdentityV1
    + exact PrivateCallableTopologyV5AssemblyCoreIdentityV1

BlockedAssemblyIdentityV5 =
    CallableTopologyEligibilityProfileIdentityV1
    + exact same PrivateCallableTopologyV5AssemblyCoreIdentityV1
    + complete canonical blocker sequence
```

Every valid V1 eligibility profile preserves this hard admissibility floor:

```text
RuleUnavailable                              -> blocking
NoCommonProtocol                             -> blocking
UnsupportedInV1                              -> blocking
OpenUnresolved without universal admission   -> blocking
PostUlConformanceRequired                    -> nonblocking passage to UsageLinearity
```

An eligibility profile attempting to weaken the floor is invalid authority and
returns Error; it never produces Eligible. Changing only one valid eligibility
profile preserves the derivation-bound core and changes both eligible and
blocked root identities.

Eligible and Blocked may not separately rebuild, filter, or re-encode the core.
A tampered derived index leaves the recomputed semantic identity unchanged but
causes independent stored-artifact validation to reject.

## 6. Behavior-only graph authority

Graph and SCC authority form a typed behavior graph and answer only:

```text
who can call whom,
where,
by which language call form,
and, for unresolved open calls, under which semantic callable protocol
```

### 6.1 Occurrences and edges

```text
LanguageCallOccurrenceIdentityV5 {
    source_owner,
    owner_relative_structural_path,
    call_site_kind,
    callback_component_path: Option<...>,
}

ConcreteDirectCallEdgeV5 {
    call_occurrence,
    target_owner,
}

ConcreteCandidateCallEdgeV5 {
    call_occurrence,
    v5_candidate_ordinal,
    target_owner,
}

OpenCallableDependencyV5 {
    call_occurrence,
    semantic_protocol_content,
    open_kind,
}
```

Candidate ordinals are dense, use-local coordinates derived from the canonical
target-owner sequence. The target owner remains explicit. Candidate provenance
never defines or replaces the ordinal.

An open ordinary or traversal use creates no target vertex and no fabricated
concrete edge. It creates exactly one typed open dependency and marks the
owner's SCC `ContainsOpenIndirect`.

### 6.2 Exhaustive edge/cardinality and coherence matrix

```text
ApplyStatic
    -> exactly one ConcreteDirectCallEdgeV5

TailCallToDefinition
    -> exactly one ConcreteDirectCallEdgeV5
    -> target_owner != source_owner

TailSelfRecurrence
    -> exactly one ConcreteDirectCallEdgeV5
    -> target_owner == source_owner

CurrentClosureInvocation
    -> exactly one ConcreteDirectCallEdgeV5
    -> exact enclosing recursive construction required

closed OrdinaryIndirectEval
    -> exactly one ConcreteCandidateCallEdgeV5 per dense V5 candidate ordinal

closed OptionTraversalCallback / VectorTraversalCallback
    -> exactly one ConcreteCandidateCallEdgeV5 per dense V5 candidate ordinal

open OrdinaryIndirectEval / OptionTraversalCallback / VectorTraversalCallback
    -> zero concrete candidate edges
    -> exactly one typed OpenCallableDependencyV5
```

One occurrence cannot be both concrete and open. Direct and ordinary-indirect
occurrences require `callback_component_path = None`; Option and Vector
traversal occurrences require the exact domain-appropriate callback path.
`open_kind` must equal the occurrence kind. Multiple origins for one candidate
arm produce one executable edge, not one edge per origin.

Every concrete direct edge has exactly one application authority and one total
usage outcome; only a `Requirement` outcome has one successful usage relation.
Every candidate edge has exactly one occurrence-local
origin/requirement/outcome relation. Every open dependency has exactly one
complete open-use relation. No relation may cover two occurrence identities.
Runtime-control, descriptor drop, cleanup, fatal, RC, target, and backend edges
are outside this graph.

Validation matches every call kind exhaustively without a wildcard/default arm.

### 6.3 Prohibited graph/SCC inputs

Graph, SCC, and condensation canonical bytes exclude:

- `StableCallableCandidateOriginSetIdentityV1`;
- candidate subject requirements and candidate/protocol meet outcomes;
- protocol-use declarations and I2B-C relation identities;
- capture contracts and direct-call usage requirements;
- open admission/declaration authority;
- derivation registries/profile and eligibility policy/profile;
- blocker identities and readiness;
- V4 identities, edges, candidate ordinals, and SCC authority;
- target, ABI, layout, RC, LIR, arena, diagnostic, span, and path strings.

Owner-relative structural ordinal paths are semantic call coordinates and are
included. Filesystem source paths and diagnostic spans are excluded.

### 6.4 Exact cross-relations outside graph identity

The complete core separately retains:

```text
ConcreteCandidateCallEdgeV5
    -> exact occurrence-local origin set
    -> exact candidate requirement and I2B-C outcome

ConcreteDirectCallEdgeV5
    -> exact DirectCallApplicationAuthorityV1
    -> exact DirectCallUsageOutcomeV1
    -> exact DirectCallUsageRelationV1 only for Requirement outcome

OpenCallableDependencyV5
    -> complete I2B-C open relation
```

Blockers are outcome-layer derivations, never encoded core cross-references:

```text
CallableTopologyEligibilityProfileIdentityV1
    + complete semantic fact retained by the common core
    -> canonical blocker when the profile classifies that fact as blocked
```

For example, the common core encodes only
`OpenCallableDependencyV5 -> exact I2B-C open relation`. The outcome layer may
derive `OpenAdmissionAuthorityMissing`. No blocker identity or blocker-membership
index enters common-core bytes. The same rule applies to every blocker kind.

Every graph fact must have the complete relation required by its kind. Every
relation must point back to exactly one behavior occurrence/edge. These indexes
are reconstructed, never caller supplied.

## 7. Identity layers and canonical bytes

Three semantic identity layers remain distinct:

```text
LanguageCallGraphIdentityV5
    definition owners
    + behavior-only call occurrences
    + concrete edges
    + open dependencies

CallableSccAuthorityIdentityV5
    graph identity
    + dense SCC/member authority
    + concrete/open invocation topology
    + completeness
    + condensation authority

ProspectiveCallableTopologyIdentityV5
    CallableTopologyEligibilityProfileIdentityV1
    + exact PrivateCallableTopologyV5AssemblyCoreIdentityV1
```

The successful root domain is:

```text
LOOM\0CALLABLE_TOPOLOGY\0V5
```

Separate domain tags and complete canonical encodings are required for graph,
call occurrence, concrete edge, open dependency, SCC, SCC authority,
condensation, assembly core, derivation profile and registries, eligibility
profile, prospective topology, blocked assembly, blocker, V4 correspondence,
readiness, and reconstruction witness records.

Encodings use fixed variant tags, fixed-width integer fields, explicit lengths,
domain-separated nested records, deterministic complete-byte ordering, and
fail-closed digest collision checks against complete canonical bytes. Identity
dependencies form an acyclic grammar; no root recursively contains itself.

Successful topology identity excludes blocker records, correspondence reports,
readiness, and resource counters. `BlockedAssemblyIdentityV5` binds the same
eligibility profile, exact derivation-bound common-core identity, and canonical
blocker sequence. Blocked identity is not a substitute successful topology
identity.

All V5 identity layers exclude process-local `DefId`, `MonoCatId`, protocol IDs,
callable-entry IDs, SCC/arena IDs, allocation/worklist order, physical source
paths, diagnostic spans, and physical compiler data.

### 7.1 Required identity invariances

| Change | Graph/SCC | Common core | Final identity |
| --- | --- | --- | --- |
| Same caller/target/path, different origin construction | unchanged | changed | changed |
| Same graph, changed capability/usage guarantee | unchanged | changed | changed |
| Same open call shape, changed admission/declaration authority | unchanged | changed | changed |
| Same open occurrence, changed semantic callable protocol | changed | changed | changed |
| Changed target, owner-relative path, callback kind, or V5 call kind | changed | changed | changed |
| Direct-rule registry changes | unchanged | changed | changed |
| Adapter registry changes | unchanged | changed | changed |
| Registry matching/selection semantics changes | unchanged | changed | changed |
| Exact selected producer changes | unchanged | changed | changed |
| Derivation profile changes without reminted outcome bytes | unchanged | reject | no result |
| Eligibility policy version changes | unchanged | unchanged | changed |
| Blocker-classification profile changes | unchanged | unchanged | changed |
| Blocker identity inserted into core | unchanged | reject | no result |

Because the graph is typed, changing only an open semantic protocol changes
the open dependency, graph identity, SCC authority identity, and full outcome
identity. Changing only the stable declaration or admission evidence while
preserving the open occurrence and semantic protocol leaves graph/SCC authority
unchanged while changing core and full authority. Changing only valid
eligibility policy preserves graph/SCC and the complete core while changing the
final prospective/blocked identity.

## 8. SCC and condensation reconstruction

SCC construction is iterative, bounded, deterministic, and independent of
arena numbering. A conforming implementation uses a frozen iterative
decomposition algorithm with:

- vertices ordered by complete stable V5 owner bytes;
- exact occurrence edges preserved independently;
- adjacency deduplicated only for reachability and SCC traversal;
- deterministic successor traversal by complete behavior-edge bytes;
- every definition in exactly one SCC;
- SCC members ordered by complete owner bytes and assigned dense ordinals;
- self edges, parallel edges, traversals, and Iterate-step calls retained;
- open dependencies producing no vertex or concrete edge;
- open dependencies setting `ContainsOpenIndirect` on the owning SCC;
- complete-byte collision closure at every stable identity lookup.

### 8.1 Pre-condensation SCC records

The noncircular per-SCC authority is:

```text
CanonicalCallableSccRecordV5 {
    completeness,
    canonically_ordered_members,
    internal_concrete_references,
    external_concrete_references,
    open_references,
}

InternalCallableReferenceV5 {
    source_member_ordinal,
    exact_call_occurrence,
    call_or_edge_kind,
    optional_v5_candidate_ordinal,
    target_member_ordinal,
}

ExternalCallableReferenceV5 {
    source_member_ordinal,
    exact_call_occurrence,
    call_or_edge_kind,
    optional_v5_candidate_ordinal,
    target_owner,
    target_member_or_entry_ordinal,
}

OpenCallableReferenceV5 {
    source_member_ordinal,
    exact_open_dependency,
}
```

`CanonicalCallableSccRecordV5` excludes condensation rank/order,
`CondensationAuthorityV5`, final SCC authority, prospective/blocked topology,
V4 SCC authority, readiness, and resource counters. External references do not
embed the target SCC digest.

### 8.2 Condensation and final SCC authority

```text
CondensationAuthorityV5 {
    canonical_scc_dependency_pairs,
    deterministic_callee_first_order,
}

CallableSccAuthorityIdentityV5 {
    language_call_graph_identity,
    ordered_canonical_scc_record_identities,
    condensation_authority,
}
```

`CallableSccAuthorityIdentityV5` is retained and independently validated as a
deterministic derived identity. The assembly-core payload already encodes its
three authoritative inputs and therefore does not redundantly encode the final
SCC-authority identity as another semantic family. Stored final identity bytes
must equal independent derivation; tampering rejects without changing the
recomputed core identity.

The condensation graph uses one node per canonical SCC record and canonical
deduplicated SCC dependency pairs. It must be acyclic. A deterministic
Kahn-style callee-first order uses only the complete pre-condensation
`CanonicalCallableSccRecordV5` bytes as its ready-set tie key. Rank/order cannot
feed back into those bytes.

Independent reconstruction repeats vertex, edge, SCC-record, completeness,
condensation, and final authority derivation from sealed predecessor authority
using an intentionally different legal worklist order. It compares complete
records, complete bytes, derived indexes, and identities—not fingerprints
alone.

## 9. Canonical blocker normal form

Top-level blockers are complete, strictly ordered by complete blocker bytes,
duplicate-free, and limited to:

```text
ClosedUseNoCommonProtocolBlocker {
    use_site,
    closed_use_no_common_protocol_identity,
}

UnsupportedClosedUseRequirement {
    use_site,
    final_protocol_requirement,
}

OpenAdmissionAuthorityMissing {
    open_use_site,
    behavior_only_open_dependency,
    i2b_c_open_relation,
}

UnsupportedCallableConstruction {
    construction_site,
    complete_construction_authority,
    unsupported_rule_or_disposition,
}

DirectCallUsageRuleUnavailable {
    direct_call_site,
    rule_unavailable_outcome_identity,
}

UnsupportedDirectCallRequirement {
    direct_call_site,
    complete_requirement_outcome_identity,
}
```

There is exactly one top-level `ClosedUseNoCommonProtocolBlocker` per closed
use. Candidate-level no-common failures remain complete nested evidence inside
the I2B-C closed-use record; they are not duplicated as top-level blockers.

`DirectCallUsageRuleUnavailable` means all source, target-interface, signature,
invocation-subject, and application authority is complete but the current V1
registry has no required rule/adapter producer. It binds the exact
`RuleUnavailable` outcome. `UnsupportedDirectCallRequirement` binds the exact
complete `Requirement` outcome whose disposition is `UnsupportedInV1`.

Missing semantic signatures (and, for the bounded EntryV1 argument case above,
missing genuine owner-bound source-result authority), foreign callee owners, missing argument
occurrences, application profiles that cannot form a total adapter request,
semantic-object or usage-mode mismatches, malformed declarations, wrong
recursive-current origins, absent capture/environment origins, and incomplete
predecessor records are errors. A complete valid adapter request without a
producer and complete unsupported direct-use/captured-construction rules are
blockers.

`PostUlConformanceRequired` is complete pre-UL authority and is not an I2B-D
publication blocker. It survives into the future UsageLinearity pass.

## 10. Resource and lifecycle contract

All construction and independent reconstruction use checked counters and
checked aggregate work. Limits cover at least:

- definitions, constructions, captures, and capture memberships;
- direct, ordinary, traversal, Iterate, and recursive occurrences;
- direct code targets, invocation subjects, inherited construction memberships,
  arguments, application authorities, adapter requests, outcomes, and
  successful relations;
- derivation registries/profiles, producer memberships, complete matching
  censuses, matching work, eligibility profiles, and outcome-policy work;
- candidate records, origin/declaration memberships, and requirements;
- concrete edges, open dependencies, adjacency memberships, and SCC work;
- SCCs, SCC members, condensation edges, and ordering work;
- blocker records and blocker memberships;
- cross-relations and derived indexes;
- canonical records, canonical bytes, comparisons, and reconstruction work;
- retained owner-relative structural-path components;
- aggregate work and peak live lifecycle state.

Records retain sealed upstream occurrence identities when possible. Any record
that embeds an owner-relative ordinal path charges every retained path component
before allocation or publication. Record count alone is not a path-storage
bound.

Every resource has exact-limit acceptance, one-under rejection, arithmetic
overflow rejection, aggregate-work rejection, deterministic late-failure
cleanup, and a bounded 512 KiB stack success/failure crucible. No recursive Rust
walk is permitted on adversarial graph or expression depth.

The SCC/condensation stack crucible includes an explicitly deep acyclic chain
of at least 16,384 singleton SCCs under a 512 KiB thread stack, including a late
failure after the complete pre-condensation record set exists. Success and
failure must use iterative traversal and deterministic destruction.

## 11. Terminal V4 correspondence

All native V5 records, graph/SCC authority, outcome core, and successful or
blocked identity seal before V4 is consulted. V4 is a terminal compatibility
projection only:

```text
V5 ApplyStatic
V5 TailCallToDefinition
    -> V4 Direct

V5 TailSelfRecurrence
V5 CurrentClosureInvocation
    -> V4 RecursiveCurrent

V5 OrdinaryIndirectEval
    -> V4 Indirect

V5 OptionTraversalCallback
V5 VectorTraversalCallback
    -> corresponding V4 traversal records
```

The comparison may verify mapped definition universes,
construction/helper correspondence, projected targets, open/closed shape,
candidate-definition sets, occurrence multiplicity, Iterate sites, call-edge
sets, and SCC member/completeness sets.

V4 cannot validate or seed V5 declarations, requirements, captures, origins,
ordering, blockers, identities, or SCC identity. The correspondence report and
comparison-work counters are readiness/diagnostic authority outside every V5
semantic identity.

## 12. Mandatory crucibles

An implementation review must include at least:

1. `CatApplyStatic` and tail-call-to-other with one target produce distinct V5
   call records and exactly one direct edge each.
2. Tail-self recurrence needs no recursive-construction origin.
3. Current-closure invocation requires every exact enclosing Fix/recursive-
   Curry authority, its construction protocol ref/capture contract, and the
   recursive-current lifetime requirement.
4. Tail-self and current-closure remain distinct although both project to V4
   `RecursiveCurrent`.
5. Explicit-expression and current-input argument relations cannot substitute
   for each other.
6. Same target/path with a different candidate origin preserves graph/SCC bytes
   and changes full topology bytes.
7. A changed usage guarantee preserves graph/SCC bytes and changes full bytes.
8. Changed open admission/declaration authority preserves graph/SCC bytes and
   changes relation/outcome bytes.
9. Changed target, path, callback kind, or call kind changes invocation
   authority.
10. Eligible and blocked versions of one behavior graph have identical graph,
    SCC, and condensation authority.
11. An incompatible candidate remains in the blocked graph with exactly one
    edge per dense candidate ordinal, regardless of origin multiplicity.
12. Removing that edge from a blocked core fails independent reconstruction.
13. A correct blocker paired with a foreign graph core rejects.
14. Complete unsupported direct/capture rules block; missing signature/capture
    authority errors.
15. Nested candidate no-common evidence yields one top-level closed-use blocker.
16. Duplicate blockers reject; distinct blocker kinds survive in canonical
    order.
17. Open ordinary/traversal uses add zero candidate edges, exactly one
    kind-matched open dependency, no fake target, and mark the owner SCC open.
18. Parallel occurrence edges survive while SCC adjacency alone deduplicates.
19. Calls and traversals below Iterate steps enter graph and SCC authority.
20. Member order, SCC order, candidate order, allocation order, and worklist
    perturbations preserve complete canonical identities.
21. Digest collision with unequal graph, SCC, blocker, or topology bytes rejects.
22. Tampered indexes, path coordinates, cross-relations, completeness,
    condensation, readiness, or reconstruction counts reject.
23. Exact resource limits pass; one-under, overflow, aggregate, and late-failure
    cases reject and clean up under a 512 KiB stack.
24. Native V5 authority seals before deliberately opposite or tampered V4
    projection data is examined.
25. Production V4 bytes, EffectAudit identities, and the structured
    `UsageLinearityAuditUnavailable` cutoff remain unchanged.
26. With two equal-content declarations for one local signature, the exact
    target owner selects only its `DirectDefinition` declaration; substituting
    the other, using local/content lookup, or minting a closed-use declaration
    rejects.
27. Equal product-shaped caller/callee domains with different source
    application conventions produce a canonical adapter request only with
    total semantic correspondence; no-producer blocks and contradiction errors.
28. One argument node reused at two structural call paths produces two
    call-scoped actual-argument relations.
29. Changing only open semantic protocol content changes graph, SCC, core, and
    full identity; changing only declaration/admission evidence preserves
    graph/SCC while changing core and full outcome authority.
30. Two ready SCCs use pre-condensation SCC-record bytes as the tie key;
    mutating rank/order cannot change those SCC-record bytes.
31. A different or tampered derived index leaves recomputed assembly-core
    identity unchanged and makes independent stored-artifact validation reject.
32. Complete rule-unavailable, complete `UnsupportedInV1`, malformed authority,
    and complete `PostUlConformanceRequired` cases respectively produce the
    two distinct blockers, Error, and Eligible outcomes.
33. A current-closure invocation retains both the helper definition interface
    and exact construction-bound invocation subject; replacing the latter with
    only the helper declaration rejects.
34. One current-closure helper inherited from two compatible recursive
    constructions retains both ordered origins; dropping/selecting one rejects,
    preserves graph/SCC bytes, and changes full authority.
35. A rule-unavailable direct edge retains one application authority and one
    unavailable outcome but no fabricated successful usage relation.
36. An `UnsupportedInV1` direct call retains its complete Requirement outcome
    and successful relation, distinct from rule-unavailable.
37. A tail call to a distinct captured closure cannot be authorized by its
    definition protocol without exact environment-transfer authority.
38. Exact application match with one accepted rule producer, valid adapter
    request with an empty matching census, and contradictory actual/formal
    authority produce Requirement, RuleUnavailable, and Error respectively.
39. Declaration-producer and direct-rule-producer identities cannot cross-
    decode or substitute.
40. Changing only `CallableTopologyEligibilityProfileIdentityV1` preserves the
    graph/SCC/core and changes both eligible and blocked identities.
41. Injecting a blocker identity or blocker-membership index into a common-core
    cross-relation rejects.
42. An acyclic chain of at least 16,384 singleton SCCs succeeds iteratively on
    a 512 KiB stack; a bounded late failure after SCC-record construction also
    cleans up without recursive unwinding.
43. One exact application with a complete empty matching direct-rule census
    yields RuleUnavailable; adding exactly one accepted rule producer yields
    Requirement. Graph/SCC bytes remain equal while core/final bytes change.
44. Pairing RuleUnavailable with a derivation profile containing an accepted
    matching direct-rule producer rejects independent reconstruction.
45. Pairing Requirement with a derivation profile that omits its exact producer
    rejects independent reconstruction.
46. Two accepted direct-rule producers for one request without a frozen
    precedence rule is ambiguous registry authority and returns Error.
47. A valid ProductSpread request plus a complete empty adapter-class census
    yields RuleUnavailable. A profile claiming a matching adapter producer is
    invalid under V1 and cannot manufacture Requirement.
48. The same derivation profile/core/outcomes under a different valid
    eligibility profile preserves graph/SCC/core and changes final identity.
49. An eligibility profile attempting to classify RuleUnavailable,
    NoCommonProtocol, UnsupportedInV1, or unadmitted OpenUnresolved as
    nonblocking is invalid and never produces Eligible.
50. Digest-equal but complete-byte-different registry identities reject.
51. Two direct outcomes bound to different derivation profiles inside one core
    reject.
52. A derivation-bound RuleUnavailable remains a core fact; its blocker derives
    only from the eligibility profile. Injecting that blocker into core rejects.

## 13. Direct-interface source-verification gate

Before private I2B-D implementation may freeze, an executable census must cover:

```text
source/user function owner
global-initializer owner
generated nonclosure helper
generated closure helper
tail-self owner
tail-call-to-other target
current-closure helper
```

For every direct occurrence, prove exactly one definition-owned code interface
selected by stable target owner. Separately prove whether the invocation subject
is admissible. Possessing a protocol declaration does not prove that a closure
may be invoked without environment authority. Zero/multiple code interfaces or
missing invocation-subject authority fails closed.

## 14. Future atomic cutover

After the frozen I2B-D contract and private implementation, production must remain
on V4 until CallableMaterialization V5 publication and EffectAudit predecessor
migration can land atomically. No checked-in production state may emit only V5
while EffectAudit accepts only V4.

The proposed successor contract is
`docs/compiler/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md`. It distinguishes
the complete V5 source witness from the behavior-only witness used for
operational graph, SCC, and equation derivation. It remains under review and
authorizes no production change.

## 15. Stop rule

The private implementation is frozen. Further work begins with the separately
reviewed documentation-only atomic cutover contract; do not add production V5
or EffectAudit migration Rust before that contract freezes.

```text
I2B-D-C4 corrected contract:         APPROVED / FROZEN
I2B-D-R3 private implementation:     APPROVED / FROZEN
Further I2B-D repair:                NOT WARRANTED
CallableTopology V5 publication:     NO
EffectAudit migration:               NO
UsageLinearity:                      NO
Target/backend phases:               SEALED
```
