# UL-CM-I2B-D-C4 Contract Review Input

Status: bounded documentation-only C4 reconciliation approved and frozen after
narrow adversarial review. Private I2B-D implementation is authorized; no
production V5 publication is authorized.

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
| Reviewed I2B-D-C2 | `c3319423afdcac92dbd668e2d053c03b354376c0` |
| Reviewed I2B-D-C3 | `ce3722c1535381e6ce8198cd75e4c849b5c34564` |

I2B-C-R1 is frozen and not under review. C4 preserves every accepted C3 call,
graph, SCC, direct-application, current-closure, core/firewall, source-census,
and lifecycle rule.

Production remains V4 through EffectAudit and stops at
`UsageLinearityAuditUnavailable`.

## Remaining C3 contradiction closed by C4

C3 stored `Requirement | RuleUnavailable` outcomes in the common core while
placing the rule and adapter registries only in an external evaluation profile.
That was contradictory because producer absence is negative authority relative
to a complete registry and matching semantics.

C4 separates:

```text
derivation authority
    = registries + matching semantics
    -> lives in common core and every direct outcome

eligibility policy
    = blocker classification under a hard admissibility floor
    -> lives outside common core and binds both final roots
```

## 1. Derivation profile and registry authority

```text
LOOM\0CALLABLE_TOPOLOGY_DERIVATION_PROFILE\0V1

CallableTopologyDerivationProfileIdentityV1 {
    direct_rule_registry_identity,
    application_adapter_registry_identity,
}
```

Each strongly typed registry identity commits to:

- registry schema and version;
- matching/selection semantics version;
- complete ordered producer census;
- producer classes and supported request classes;
- strict duplicate/ambiguity rejection;
- complete canonical bytes and collision-checked fingerprint.

Two accepted producers for one V1 request without an explicitly frozen
precedence rule is Error. Current V1 has no precedence rule and never chooses
the canonical-first entry.

The derivation profile is an exact semantic family in the common-core identity
immediately before direct application/outcome families. Every direct outcome in
one core binds this one profile. Mixed-profile outcome sets reject.

Both profiles remain excluded from graph, SCC-record, SCC-authority, and
condensation identities.

## 2. Direct outcomes carry complete positive or negative authority

```text
DirectCallDerivationEvidenceV1::ExactRule {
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
}
```

```text
DirectCallUsageOutcomeV1 =
    Requirement {
        application,
        derivation_profile,
        derivation_evidence,
        disposition,
    }
  | RuleUnavailable {
        application,
        derivation_profile,
        unavailable_stage,
        exact_request,
        complete_matching_producer_census,
    }
```

Independent validation of Requirement proves that the exact producer is
present, matches the exact request, and is the unique accepted producer.
Independent validation of RuleUnavailable reconstructs the complete bound
registry or exact class-scoped census and proves the matching list is empty.
Failed lookup alone is never absence authority.

Changing registry authority requires reminting every affected outcome and the
core. Pairing a stale outcome with a changed profile rejects.

## 3. Adapter execution remains outside V1

C4 adopts the narrower boundary requested by the second review:

```text
valid Unit/Product adapter request
+ complete empty matching adapter census
    -> RuleUnavailable

profile claiming an accepted matching adapter producer
    -> invalid C4/V1 derivation profile or reconstruction Error
    -> never Requirement
```

An adapter-success path would need a separately frozen chain containing the
adapter producer/membership, canonical adapted application, resulting direct-
rule request, and exact direct-rule producer/membership. C4 defines none and
claims none.

RuleUnavailable→Requirement transition crucibles therefore use an exact-match
direct-rule request:

```text
complete empty direct-rule census
    -> RuleUnavailable

exactly one accepted direct-rule producer
    -> Requirement
```

## 4. Eligibility profile remains outside the core

```text
LOOM\0CALLABLE_TOPOLOGY_ELIGIBILITY_PROFILE\0V1

CallableTopologyEligibilityProfileIdentityV1 {
    eligibility_policy_version,
    blocker_classification_profile,
}
```

```text
ProspectiveCallableTopologyIdentityV5 =
    eligibility profile
    + exact derivation-bound common-core identity

BlockedAssemblyIdentityV5 =
    eligibility profile
    + exact same derivation-bound common-core identity
    + canonical blocker sequence
```

The core retains RuleUnavailable, NoCommonProtocol, UnsupportedInV1, and open
semantic facts. The eligibility profile classifies them into outcome-layer
blockers. Blocker identities and memberships remain outside common-core bytes.

Every valid V1 eligibility profile preserves this floor:

```text
RuleUnavailable                            -> blocking
NoCommonProtocol                           -> blocking
UnsupportedInV1                            -> blocking
OpenUnresolved without universal admission -> blocking
PostUlConformanceRequired                  -> nonblocking passage to UsageLinearity
```

A profile weakening the floor is invalid authority and returns Error, never
Eligible.

## 5. Correct identity consequences

| Change | Graph/SCC | Common core | Final identity |
| --- | --- | --- | --- |
| Direct-rule registry | unchanged | changed | changed |
| Adapter registry | unchanged | changed | changed |
| Matching/selection semantics | unchanged | changed | changed |
| Exact selected producer | unchanged | changed | changed |
| Derivation profile changed without reminted outcomes | unchanged | reject | no result |
| Eligibility policy version | unchanged | unchanged | changed |
| Blocker-classification profile | unchanged | unchanged | changed |
| Blocker inserted into core | unchanged | reject | no result |

Typed open semantic-protocol changes and the other C3 identity consequences are
unchanged.

## 6. Preserved C3 authority

C4 does not reopen:

- the seven call kinds, edge cardinalities, or V4 projection;
- code target versus callable-value invocation subject;
- complete inherited CurrentClosure construction authority;
- call-scoped actual/formal coordinates and exact/adapter/Error comparison;
- declaration-producer versus requirement-producer namespaces;
- behavior graph versus provenance/usage/eligibility separation;
- retention of incompatible candidates in blocked graph authority;
- one common semantic core for Eligible and Blocked;
- blocker-free core cross-relations;
- typed open-protocol graph identity;
- pre-condensation SCC records and noncircular tie keys;
- retained derived final SCC authority;
- direct-interface source census and 16,384-SCC/512 KiB-stack gates;
- complete-byte collision closure and terminal V4 comparison;
- private/nonproduction boundary and future atomic V5/EffectAudit cutover.

## 7. C4 crucibles

The 42 prior groups remain. C4 adds:

1. exact application plus empty direct-rule census produces RuleUnavailable;
   adding one exact accepted producer produces Requirement; graph/SCC equal,
   core/final unequal;
2. RuleUnavailable paired with a profile containing an accepted matching direct
   producer rejects;
3. Requirement paired with a profile omitting its producer rejects;
4. two accepted producers without frozen precedence is Error;
5. valid ProductSpread plus empty adapter census produces RuleUnavailable;
   claiming a matching adapter producer is invalid under C4/V1 and cannot mint
   Requirement;
6. eligibility-only change preserves graph/SCC/core and changes final identity;
7. an eligibility profile weakening the hard floor is invalid and never
   produces Eligible;
8. digest-equal/full-byte-different registry authority rejects;
9. mixed derivation profiles inside one core reject;
10. RuleUnavailable remains a derivation-bound core fact while its blocker is
    eligibility-derived; injecting the blocker into core rejects.

## 8. Adversarial questions

Reviewers should attempt to show:

1. any direct outcome can be interpreted without its exact derivation profile;
2. negative RuleUnavailable authority can rely on a failed lookup rather than a
   complete census;
3. registry ambiguity can resolve by ordering;
4. adapter producer presence can mint Requirement without an adapted-
   application/direct-rule chain;
5. registry change can preserve stale outcomes or core identity;
6. eligibility-policy change can mutate common-core semantic facts;
7. an eligibility profile can launder incomplete authority into Eligible;
8. blocker identity can reenter core bytes;
9. either profile can alter graph/SCC identity;
10. registry identity collision can avoid complete-byte comparison.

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
    -> freeze I2B-D-C4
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
I2B-D-C4 documentation:            APPROVED / FROZEN
I2B-D Rust:                        AUTHORIZED PRIVATE ONLY
CallableTopology V5 publication:  NO
EffectAudit migration:            NO
UsageLinearity:                    NO
Target/backend phases:             SEALED
```
