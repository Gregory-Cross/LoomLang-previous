# UL-CM-I2B-D: Private Prospective CallableTopology V5 and SCC Authority

Status: C2-corrected documentation contract. Rust implementation is not yet
authorized. Production remains on `CallableTopology` V4 and stops at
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

### 3.1 Direct-call target-interface authority

Current V1 supports exactly the callee-owned direct protocol form already
issued by the I1 `DirectDefinition` producer:

```text
DirectCallTargetInterfaceV1 =
    CalleeOwnedProtocol {
        target_owner,
        exact_protocol_ref: TopologyBoundCallableProtocolRefV5,
        declaration_producer: DirectDefinition,
    }
```

The selection chain is exact and owner-relative:

```text
stable target owner
    -> unique DirectDefinition declaration payload
    -> exact TopologyBoundCallableProtocolRefV5
    -> separate semantic protocol content
```

Current V1 does not define a `DirectOnlyInterface` alternative. Adding one
requires a separately versioned future contract. A direct call must never mint
`GeneratedClosedProtocolUseDeclarationV1`; that producer belongs only to the
I2B-C closed indirect/traversal-use boundary.

None of these may select a direct target interface:

```text
artifact-local CallableEntrySignatureId
semantic protocol content equality
first declaration in canonical order
first declaration associated with a local signature
call-site-generated closed-use declaration
```

Zero or multiple exact owner-to-`DirectDefinition` protocol references is
malformed predecessor authority and therefore an error.

### 3.2 Direct-call actual/formal authority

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
DirectCallUsageRelationV1 {
    call_occurrence,
    call_site_kind,
    target_owner,
    target_protocol_authority: DirectCallTargetInterfaceV1,
    expected_parameter_profile,
    semantic_result_mode,
    actual_argument_relation,
    direct_call_rule,
    disposition,
}
```

Missing signatures, actual occurrences, formal profiles, or application
relations are errors. A complete, internally consistent convention for which
the V1 registry has no adapter/rule must produce
`Blocked(DirectCallUsageRuleUnavailable)` as specified in Section 9.

### 3.3 Two distinct recursive-current meanings

`TailSelfRecurrence` binds the exact owner, exact tail-call occurrence, current
semantic input, and tail-recurrence rule. It does not require a recursive
construction origin merely because V4 calls the edge `RecursiveCurrent`.

`CurrentClosureInvocation` binds the exact `CatCurrentClosure` occurrence, the
exact enclosing Fix or recursive-Curry construction authority, the exact
recursive helper, explicit call arguments, and `RecursiveCurrentLifetimeV1`.
Helper equality alone is insufficient. Missing, foreign, or ambiguous enclosing
construction authority is an error.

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
        prospective_topology_identity,
        readiness,
    }
  | Blocked {
        core: PrivateCallableTopologyV5AssemblyCore,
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
5. all direct-call usage records and argument relations;
6. all frozen I2B-C ordinary closed/open use records;
7. all OptionMap and VectorMap closed/open callback records;
8. all Iterate sites and occurrence-sensitive calls beneath each step;
9. all candidate origins, requirements, and candidate/protocol outcomes;
10. behavior-only concrete direct and candidate edges;
11. behavior-only open dependencies;
12. `LanguageCallGraphIdentityV5`;
13. complete SCC records and `CallableSccAuthorityIdentityV5`;
14. condensation dependencies and deterministic callee-first order;
15. exact cross-relations from graph facts to provenance/usage authority;
16. complete derived indexes;
17. an independently reconstructible witness and measured resource account.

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
7. direct-call usage relations;
8. frozen I2B-C ordinary-use records;
9. frozen I2B-C traversal-use records;
10. Iterate records;
11. callable origins and requirements;
12. behavior call occurrences;
13. concrete direct and candidate edges;
14. open dependencies;
15. `LanguageCallGraphIdentityV5`;
16. canonical pre-condensation SCC records;
17. `CondensationAuthorityV5`;
18. graph-to-usage/provenance cross-relations.

Derived lookup indexes, the reconstruction witness, readiness, resource/peak
counts, V4 correspondence, failure-injection state, and diagnostic formatting
remain inseparably owned and independently validated but do not enter semantic
core identity.

```text
ProspectiveCallableTopologyIdentityV5 =
    eligible_profile_and_version
    + exact PrivateCallableTopologyV5AssemblyCoreIdentityV1

BlockedAssemblyIdentityV5 =
    exact same PrivateCallableTopologyV5AssemblyCoreIdentityV1
    + complete canonical blocker sequence
```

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

Every concrete direct edge has exactly one direct usage relation. Every
candidate edge has exactly one occurrence-local origin/requirement/outcome
relation. Every open dependency has exactly one complete open-use relation.
No relation may cover two occurrence identities. Runtime-control, descriptor
drop, cleanup, fatal, RC, target, and backend edges are outside this graph.

Validation matches every call kind exhaustively without a wildcard/default arm.

### 6.3 Prohibited graph/SCC inputs

Graph, SCC, and condensation canonical bytes exclude:

- `StableCallableCandidateOriginSetIdentityV1`;
- candidate subject requirements and candidate/protocol meet outcomes;
- protocol-use declarations and I2B-C relation identities;
- capture contracts and direct-call usage requirements;
- open admission/declaration authority;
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
    -> exact DirectCallUsageRelationV1

OpenCallableDependencyV5
    -> complete I2B-C open relation
    -> admission blocker when applicable
```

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
    eligible profile/version
    + exact PrivateCallableTopologyV5AssemblyCoreIdentityV1
```

The successful root domain is:

```text
LOOM\0CALLABLE_TOPOLOGY\0V5
```

Separate domain tags and complete canonical encodings are required for graph,
call occurrence, concrete edge, open dependency, SCC, SCC authority,
condensation, assembly core, prospective topology, blocked assembly, blocker,
V4 correspondence, readiness, and reconstruction witness records.

Encodings use fixed variant tags, fixed-width integer fields, explicit lengths,
domain-separated nested records, deterministic complete-byte ordering, and
fail-closed digest collision checks against complete canonical bytes. Identity
dependencies form an acyclic grammar; no root recursively contains itself.

Successful topology identity excludes blocker records, correspondence reports,
readiness, and resource counters. `BlockedAssemblyIdentityV5` binds the exact
common core identity plus the canonical blocker sequence. Blocked identity is
not a substitute successful topology identity.

All V5 identity layers exclude process-local `DefId`, `MonoCatId`, protocol IDs,
callable-entry IDs, SCC/arena IDs, allocation/worklist order, physical source
paths, diagnostic spans, and physical compiler data.

### 7.1 Required identity invariances

| Change | Graph/SCC | Full prospective or blocked identity |
| --- | --- | --- |
| Same caller/target/path, different origin construction | unchanged | changed |
| Same graph, changed capability/usage guarantee | unchanged | changed |
| Same open call shape, changed admission/declaration authority | unchanged | changed |
| Same open occurrence, changed semantic callable protocol | changed | changed |
| Changed target, owner-relative path, callback kind, or V5 call kind | changed | changed |

Because the graph is typed, changing only an open semantic protocol changes
the open dependency, graph identity, SCC authority identity, and full outcome
identity. Changing only the stable declaration or admission evidence while
preserving the open occurrence and semantic protocol leaves graph/SCC authority
unchanged and changes only the full prospective/blocked authority.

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
    complete_signature_and_application_authority,
    unavailable_v1_rule_producer,
}

UnsupportedDirectCallRequirement {
    direct_call_site,
    complete_direct_call_usage_relation,
    unsupported_disposition_or_rule,
}
```

There is exactly one top-level `ClosedUseNoCommonProtocolBlocker` per closed
use. Candidate-level no-common failures remain complete nested evidence inside
the I2B-C closed-use record; they are not duplicated as top-level blockers.

`DirectCallUsageRuleUnavailable` means all source, target-interface, signature,
and application authority is complete but the current V1 registry has no rule
producer for that direct form. `UnsupportedDirectCallRequirement` means a
complete direct-call relation was produced with `UnsupportedInV1`.

Missing semantic signatures, foreign callee owners, missing argument
occurrences, actual/formal arity or semantic-object mismatches, contradictory
application conventions, malformed declarations, wrong recursive-current
origins, absent capture origins, and incomplete predecessor records are errors.
Complete but unsupported direct-use or captured-construction rules are
blockers.

`PostUlConformanceRequired` is complete pre-UL authority and is not an I2B-D
publication blocker. It survives into the future UsageLinearity pass.

## 10. Resource and lifecycle contract

All construction and independent reconstruction use checked counters and
checked aggregate work. Limits cover at least:

- definitions, constructions, captures, and capture memberships;
- direct, ordinary, traversal, Iterate, and recursive occurrences;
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
3. Current-closure invocation requires the exact enclosing Fix/recursive-Curry
   authority and lifetime.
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
    application conventions require an exact adapter or reject; flattening is
    never authority.
28. One argument node reused at two structural call paths produces two
    call-scoped actual-argument relations.
29. Changing only open semantic protocol content changes graph, SCC authority,
    and full identity; changing only declaration/admission evidence preserves
    graph/SCC and changes full outcome authority.
30. Two ready SCCs use pre-condensation SCC-record bytes as the tie key;
    mutating rank/order cannot change those SCC-record bytes.
31. A different or tampered derived index leaves recomputed assembly-core
    identity unchanged and makes independent stored-artifact validation reject.
32. Complete rule-unavailable, complete `UnsupportedInV1`, malformed authority,
    and complete `PostUlConformanceRequired` cases respectively produce the
    two distinct blockers, Error, and Eligible outcomes.

## 13. Future atomic cutover

After I2B-D contract and private implementation review, production must remain
on V4 until CallableMaterialization V5 publication and EffectAudit predecessor
migration can land atomically. No checked-in production state may emit only V5
while EffectAudit accepts only V4.

## 14. Stop rule

This checkpoint changes documentation and conformance bookkeeping only. Stop
for adversarial contract review before adding Rust.

```text
I2B-D-C2 corrected contract:         READY FOR NARROW REVIEW
I2B-D Rust implementation:           WAIT
CallableTopology V5 publication:     NO
EffectAudit migration:               NO
UsageLinearity:                      NO
Target/backend phases:               SEALED
```
