# UL-CM-I2B-D-C2 Contract Review Input

Status: bounded documentation-only C2 reconciliation complete; stop for narrow
adversarial review. No I2B-D Rust is authorized by this package.

## Authority under review

Primary contract:

```text
docs/compiler/USAGE_LINEARITY_CM_I2B_D_PROSPECTIVE_TOPOLOGY_V5.md
```

| Authority | Identity |
| --- | --- |
| Frozen I2B-C conformance/tag target | `ea3071dee4727c952273092d25318f64390188b7` / `loom-v0.3.2-ul-cm-i2b-c` |
| I2B-C-R1 source | `30e5a1a7f02f3841f8524d99e5abd1a611e32030` |
| I2B-C-R1 audit | `b91c30949ae14521b3e314f214eeb8fd0ca0d538` |
| Reviewed I2B-D-C1 | `4064e9b2d4496102e1876025a95f33c3a603a417` |

I2B-C-R1 is frozen and not under review. C2 preserves C1's central design:

```text
call-graph reachability
    is not erased by requirement incompatibility

but

successful V5 publication
    requires every usage-authority blocker to be discharged
```

Production remains V4 through EffectAudit and stops at
`UsageLinearityAuditUnavailable`.

## C2 corrections

### 1. Current V1 direct target interface is now chosen

Source inspection finds an existing I1 `DirectDefinition` producer that mints
one stable protocol declaration per stable V5 definition owner. C2 therefore
chooses only:

```text
DirectCallTargetInterfaceV1 =
    CalleeOwnedProtocol {
        target_owner,
        exact TopologyBoundCallableProtocolRefV5,
        declaration_producer: DirectDefinition,
    }
```

Current V1 does not introduce a speculative direct-only interface identity.
The exact target owner selects its declaration. Local
`CallableEntrySignatureId`, semantic-content equality, canonical-first lookup,
and `GeneratedClosedProtocolUseDeclarationV1` are forbidden selectors.

Zero or multiple exact owner-to-direct-definition references is malformed
authority and returns Error.

Review question: does every current direct target, including generated helper
definitions, possess the sealed definition-owner protocol relation required by
this rule without name or content lookup?

### 2. Stable call-scoped actual/formal authority

The two actual forms remain distinct:

```text
ExplicitArgumentExpression {
    call_occurrence,
    argument_expression_occurrence,
    source_application_convention,
    ordered_logical_actuals: [
        ordinal,
        stable_semantic_value_coordinate,
        semantic_object_identity,
    ],
}

CurrentMorphismInput {
    call_occurrence,
    caller_entry_input_authority,
    caller_application_convention,
    ordered_logical_actuals: [...],
}
```

No `MonoCatId`, raw child ID, product flattening, or physical path enters this
authority. Independent validation compares application convention, logical
arity, dense ordinals, semantic objects, and usage modes to the callee-owned
expected profile. Tail-call actuals belong to the caller while formals belong
to the callee. Current V1 has no implicit convention adapter. Two complete,
individually valid conventions with no registered adapter produce
`DirectCallUsageRuleUnavailable`; a missing or contradictory relation is Error.

One shared argument node at two call paths produces two occurrence-scoped
relations.

### 3. Exhaustive edge and cardinality matrix

```text
ApplyStatic
    -> exactly one direct edge

TailCallToDefinition
    -> exactly one direct edge; target != source

TailSelfRecurrence
    -> exactly one direct edge; target == source

CurrentClosureInvocation
    -> exactly one direct edge; exact enclosing construction

closed ordinary / Option / Vector use
    -> exactly one candidate edge per dense V5 candidate ordinal

open ordinary / Option / Vector use
    -> zero candidate edges
    -> exactly one typed open dependency
```

Concrete/open states are mutually exclusive. Direct and ordinary-indirect sites
have no callback path; Option/Vector sites require their exact callback path.
Open kind equals occurrence kind. Multiple origins for one arm still produce
one executable edge. Every graph fact has exactly one relation of its kind.
Runtime control, drop/cleanup, fatal, RC, target, and backend edges are excluded.
The validator must use an exhaustive no-wildcard match.

### 4. Open dependencies make the graph typed

C2 chooses the reviewers' recommended identity consequence:

```text
LanguageCallGraphIdentityV5 answers:
    who may invoke whom,
    where,
    by which language call form,
    and, for an unresolved open call,
    under which semantic callable protocol.
```

Therefore:

```text
changed open semantic protocol
    -> graph changes
    -> SCC authority changes
    -> full outcome changes

changed declaration/admission evidence only
    -> graph/SCC unchanged
    -> full outcome changes
```

Provenance, requirements, captures, declaration identities, admission, and
blockers remain excluded from graph/SCC bytes.

### 5. SCC and condensation authority are noncircular

The layers are now:

```text
CanonicalCallableSccRecordV5
    completeness
    ordered members
    internal concrete references
    external concrete references
    open references

CondensationAuthorityV5
    canonical SCC dependency pairs
    deterministic callee-first order

CallableSccAuthorityIdentityV5
    language graph identity
    ordered pre-condensation SCC-record identities
    condensation authority
```

Internal references use source/target member ordinals. External references use
source member, occurrence/kind/optional arm, exact target owner, and target
member/entry ordinal; they cannot embed target SCC digest. Open references bind
source member and exact open dependency.

Condensation order/rank and all final authority are excluded from
`CanonicalCallableSccRecordV5`. Kahn ready-set ties use only complete
pre-condensation SCC-record bytes.

Reviewers should specifically seek an identity dependency cycle or an external
reference that can recursively absorb its target SCC.

### 6. Exact common-core semantic identity

C2 introduces:

```text
LOOM\0CALLABLE_TOPOLOGY_ASSEMBLY_CORE\0V1
PrivateCallableTopologyV5AssemblyCoreIdentityV1
```

Its canonical payload order is:

1. definitions/owners;
2. semantic protocols;
3. declarations/topology-bound refs;
4. declaration/requirement producers;
5. capture contracts;
6. constructions;
7. direct-call relations;
8. frozen ordinary-use records;
9. frozen traversal-use records;
10. Iterate records;
11. origins/requirements;
12. behavior occurrences;
13. concrete edges;
14. open dependencies;
15. graph identity;
16. canonical pre-condensation SCC records;
17. condensation authority;
18. graph-to-usage/provenance cross-relations.

Each family is ordered by complete canonical bytes. Derived indexes,
reconstruction witness, readiness, resource/peak counters, V4 correspondence,
failure injection, and diagnostic formatting are excluded from semantic
identity but remain owned and independently validated.

```text
Eligible identity = eligible profile/version + exact core identity
Blocked identity  = exact same core identity + canonical blockers
```

No outcome may rebuild, filter, or re-encode the core.

### 7. Direct-call blocker taxonomy is complete

Two complete unsupported states are distinct:

```text
DirectCallUsageRuleUnavailable
    all semantic authority complete
    no current V1 rule producer

UnsupportedDirectCallRequirement
    complete direct relation produced
    disposition is UnsupportedInV1
```

Missing signature, foreign owner, missing argument occurrence, actual/formal
arity or semantic-object mismatch, contradictory convention, malformed
declaration, or wrong recursive-current origin is Error. Complete
`PostUlConformanceRequired` is Eligible and passes to future UsageLinearity.

## Preserved architecture

C2 does not change:

- the seven call kinds or their V4 terminal projection;
- tail-self/current-closure separation;
- behavior graph versus eligibility separation;
- retention of incompatible candidates in blocked graph authority;
- the identical common-core shape owned by Eligible and Blocked;
- one canonical top-level no-common blocker per closed use;
- iterative bounded SCC construction and callee-first condensation;
- V4's terminal and nonauthoritative role;
- the future atomic V5 publication/EffectAudit migration rule;
- the production V4 and `UsageLinearityAuditUnavailable` cutoff.

## Additional C2 crucibles

The 25 C1 groups remain. C2 adds focused proof that:

1. an exact owner selects one of two equal-content declarations and all
   local/content/canonical-first substitutions reject;
2. no direct call mints a generated closed-use declaration;
3. equal product shape with different application conventions cannot authorize
   a tail call;
4. a shared argument node at two paths yields two actual relations;
5. open semantic protocol mutation changes graph/SCC, while declaration-only
   mutation does not;
6. pre-condensation SCC bytes break ready ties and cannot depend on rank/order;
7. tampered indexes preserve recomputed core identity but fail validation;
8. rule-unavailable, unsupported requirement, malformed authority, and
   post-UL-required cases produce their four distinct outcomes;
9. all edge/cardinality, callback-path, open-kind, and relation-bijection rules
   reject independently.

## Adversarial questions

Reviewers should attempt to show:

1. a direct declaration can still be selected by local/content authority;
2. an actual argument coordinate can still depend on arena or product shape;
3. one occurrence can be both open and concrete or have the wrong cardinality;
4. an open protocol can change without its typed graph identity changing;
5. condensation rank/order can enter the SCC tie key;
6. a redundant derived index can alter semantic core identity;
7. Eligible and Blocked can encode different semantic cores;
8. malformed authority can be laundered into a blocker;
9. I2B-C, V4, EffectAudit, UsageLinearity, or physical facts can seed native D
   identity beyond their explicitly allowed predecessor/terminal roles.

## Changed files

```text
docs/compiler/USAGE_LINEARITY_CM_I2B_D_PROSPECTIVE_TOPOLOGY_V5.md
docs/audits/USAGE_LINEARITY_CM_I2B_D_CONTRACT_REVIEW_INPUT.md
docs/compiler/USAGE_LINEARITY_CM_HANDOFF_IMPLEMENTATION.md
docs/audits/LANGUAGE_COMPILER_CONFORMANCE_MATRIX.tsv
```

No Rust, tests, snapshots, or production pipeline files may change.

## Requested disposition

```text
GO
    -> freeze I2B-D-C2
    -> authorize private I2B-D implementation only

GO WITH BOUNDED CORRECTIONS
    -> amend documentation only
    -> continue to withhold Rust authority

NO-GO
    -> identify the exact semantic contradiction
    -> do not reopen frozen I2B-C without direct source evidence
```

Current state:

```text
I2B-D-C2 documentation:            READY FOR NARROW REVIEW
I2B-D Rust:                        WAIT
CallableTopology V5 publication:  NO
EffectAudit migration:            NO
UsageLinearity:                    NO
Target/backend phases:             SEALED
```
