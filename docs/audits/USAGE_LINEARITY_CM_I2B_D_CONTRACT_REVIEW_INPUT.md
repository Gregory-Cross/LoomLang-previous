# UL-CM-I2B-D-C3 Contract Review Input

Status: bounded documentation-only C3 reconciliation complete; stop for narrow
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
| Reviewed I2B-D-C2 | `c3319423afdcac92dbd668e2d053c03b354376c0` |

I2B-C-R1 is frozen and not under review. C3 preserves the accepted seven-kind
taxonomy, typed behavior graph, common eligible/blocked core, noncircular SCC
authority, blocker normal form, terminal V4 projection, and atomic future
cutover.

Production remains V4 through EffectAudit and stops at
`UsageLinearityAuditUnavailable`.

## C3 corrections

### 1. Executing code target and invocation subject are distinct

Every direct occurrence retains one definition-owned code interface:

```text
DirectCallCodeTargetAuthorityV1 {
    target_owner,
    target_definition_protocol_ref,
    target_declaration_producer:
        StableCallableProtocolDeclarationProducerIdentityV1::
            GeneratedDefinitionProtocolDeclarationV1 { target_owner },
}
```

This declaration producer lives in the declaration-creation namespace. It is
not the `GeneratedCallableRuleV1::DirectDefinition` requirement producer. The
types and canonical domains cannot cross-decode.

The invoked callable-value subject is separate:

```text
StaticDefinitionApplication
TailDefinitionApplication
TailSelfRecurrence
CurrentClosureValue
```

The call-kind mapping is exact and exhaustive. `CurrentClosureValue` retains:

- exact current-closure occurrence and recursive helper;
- every compatible inherited Fix/recursive-Curry construction in canonical
  order;
- the matching construction-origin protocol ref and capture contract for every
  inherited construction;
- complete recursive-current requirement;
- `CapturedEnvironment` under `RecursiveCurrentLifetimeV1`.

Construction declarations remain distinct from the helper definition
declaration even when semantic protocol content is equal. Helper equality
cannot mint or select construction authority. Dropping one of several inherited
origins or substituting only the helper declaration is Error. These subject
facts remain outside graph/SCC identity.

`TailCallToDefinition` to a distinct closure target requires exact environment-
transfer subject authority. Current V1 supplies none, so it is Error for missing
required environment authority; a definition protocol alone never authorizes
the call.

### 2. Direct application exists before rule selection

C3 introduces a complete pre-rule record:

```text
DirectCallApplicationAuthorityV1 {
    call occurrence and kind,
    code-target authority,
    invocation-subject authority,
    expected parameter profile and result mode,
    actual argument relation,
    exact or adapter-required application match,
    complete bytes and identity,
}
```

and a total result:

```text
DirectCallUsageOutcomeV1 =
    Requirement {
        application,
        exact requirement/rule producer,
        PreUlWellFormed | PostUlConformanceRequired | UnsupportedInV1,
    }
  | RuleUnavailable {
        application,
        missing rule class,
        required rule/adapter identity,
    }
```

Every direct edge owns exactly one application and one outcome. Requirement
owns exactly one successful `DirectCallUsageRelationV1`. RuleUnavailable owns
none and cannot fabricate one. Both remain in the common core.

The blockers bind outcome identities:

```text
DirectCallUsageRuleUnavailable
    -> exact RuleUnavailable outcome

UnsupportedDirectCallRequirement
    -> exact Requirement(UnsupportedInV1) outcome
```

### 3. Actual/formal decision procedure is total

Step 1 validates actual and formal profiles independently. Missing, foreign,
malformed, non-dense, noncanonical, or internally contradictory authority is
Error.

Step 2 returns `ExactApplicationMatch` only for exact convention, arity,
ordinals, semantic objects, and usage modes.

Step 3 may construct a canonical adapter request only for total semantic
correspondence under one of:

```text
UnitInsertion
UnitElision
ProductSpread
ProductGather
```

Step 4 returns RuleUnavailable when a complete adapter request has no producer.
No adapter producer is implemented in I2B-D V1.

Step 5 returns Error if no total correspondence exists.

Consequences:

- zero parameters versus one Unit parameter can form only Unit insertion/
  elision with exact Unit correspondence;
- one product-valued parameter versus several product-convention parameters can
  form only dense exact Product spread/gather;
- other arity mismatch is Error;
- per-ordinal semantic-object mismatch is Error;
- parameter-usage-mode mismatch is Error.

Thus a well-formed unsupported adaptation is no longer conflated with
contradictory application authority.

### 4. Declaration and requirement producer namespaces stay separate

Definition and construction protocol refs bind exact
`StableCallableProtocolDeclarationProducerIdentityV1` variants. Direct usage
rules bind exact `StableCallableRequirementProducerIdentity` values. A bare
`DirectDefinition` tag cannot be accepted in both namespaces.

For current-closure invocation, construction refs must prove generated-
construction declaration origin. A generated-definition declaration cannot
substitute even when semantic bytes agree.

### 5. One evaluation profile binds both outcome roots

```text
LOOM\0CALLABLE_TOPOLOGY_EVALUATION_PROFILE\0V1

CallableTopologyEvaluationProfileIdentityV1 {
    rule_registry_identity,
    adapter_registry_identity,
    eligibility_policy_version,
    blocker_classification_profile,
}
```

```text
Eligible identity = evaluation profile + exact core identity
Blocked identity  = evaluation profile + exact same core + blockers
```

Changing only the profile preserves the graph/core and changes either root.
Blocker completeness is therefore explicitly profile-relative.

### 6. Blockers are outside common-core bytes

Core cross-relations stop at complete semantic facts:

```text
OpenCallableDependencyV5
    -> exact I2B-C open relation
```

Outcome classification derives blockers from:

```text
evaluation profile + complete core fact
```

No blocker identity or blocker-membership index enters common-core bytes. This
applies to closed-use, open-admission, construction, and direct-call blockers.

### 7. Final SCC authority is a retained derivation

`CallableSccAuthorityIdentityV5` is deterministically derived from:

```text
LanguageCallGraphIdentityV5
+ ordered pre-condensation CanonicalCallableSccRecordV5 identities
+ CondensationAuthorityV5
```

It is retained and independently validated but is not redundantly encoded as an
additional assembly-core semantic family. The core already contains those
three inputs. Tampering with the stored final identity rejects while the
recomputed semantic core identity remains unchanged.

### 8. Source-verification gate is explicit

Private implementation review must execute a census covering:

```text
source/user function owner
global-initializer owner
generated nonclosure helper
generated closure helper
tail-self owner
tail-call-to-other target
current-closure helper
```

Each direct occurrence must have exactly one definition-owned code interface,
selected by stable owner. Invocation-subject admissibility is proved separately.
A declaration does not imply that a closure environment is available.

## Preserved C2 authority

C3 leaves unchanged:

- seven call kinds and exact V4 projection;
- call-scoped actual-expression/current-input coordinates;
- exhaustive edge/cardinality and callback-path matrix;
- typed open semantic protocol in graph identity;
- provenance/usage/blocker exclusion from graph/SCC identity;
- incompatible candidate retention in blocked graph authority;
- one semantic assembly core shared by Eligible and Blocked;
- pre-condensation SCC records and noncircular Kahn tie key;
- exact semantic assembly-core payload order;
- iterative bounded reconstruction and complete-byte collision closure;
- terminal V4 correspondence;
- private/nonproduction boundary and future atomic V5/EffectAudit cutover.

## Additional C3 crucibles

The 32 prior groups remain. C3 adds:

1. current-closure application retains both helper code interface and complete
   construction-bound subject; helper-only substitution rejects;
2. a helper inherited from two compatible recursive constructions retains both
   origins; selecting/dropping one rejects while graph/SCC stays unchanged;
3. rule-unavailable retains application plus unavailable outcome but no
   successful relation;
4. UnsupportedInV1 retains complete Requirement plus successful relation;
5. tail call to a distinct captured closure cannot use definition protocol as
   environment authority;
6. exact match, valid unimplemented adapter, and contradictory profiles yield
   Requirement, RuleUnavailable, and Error;
7. declaration-producer and rule-producer identities cannot cross-decode;
8. evaluation-profile mutation changes both eligible and blocked identities;
9. blocker injection into a core relation rejects;
10. at least 16,384 singleton SCCs execute iteratively on a 512 KiB stack,
    including bounded late failure after pre-condensation records exist.

## Adversarial questions

Reviewers should attempt to show:

1. a current-closure construction can still be replaced by its helper
   definition declaration;
2. one inherited recursive origin can be lost without rejection;
3. a rule-unavailable edge can lack an outcome or fabricate a relation;
4. one valid profile mismatch can classify as either blocker or Error;
5. declaration and requirement producer bytes can alias;
6. changing evaluation profile can preserve a final outcome identity;
7. any blocker identity can enter core bytes through a cross-relation;
8. final SCC identity can be encoded twice or become circular;
9. a closure target can be invoked merely because it owns a definition
   protocol;
10. the deep SCC fixture requires recursive traversal/unwinding.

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
    -> freeze I2B-D-C3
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
I2B-D-C3 documentation:            READY FOR NARROW REVIEW
I2B-D Rust:                        WAIT
CallableTopology V5 publication:  NO
EffectAudit migration:            NO
UsageLinearity:                    NO
Target/backend phases:             SEALED
```
