# Adversarial Review Input: UL-CM-HANDOFF Contract

Status: superseded full review package retained as audit history. Active review
is the corrected-clause-only package in
`USAGE_LINEARITY_CM_HANDOFF_C1_REVIEW_INPUT.md`.

Review only the documentation contract at the source authority commit recorded
below. Return one leading verdict:

```text
GO — FREEZE UL-CM-HANDOFF CONTRACT
GO WITH BOUNDED CONTRACT CORRECTIONS
NO-GO — SOURCE/AUTHORITY CONTRADICTION
```

## 1. Scope and source authority

Umbrella freeze commit:

```text
42b14b14402096d4e00c5343ba7dc785dfb4762b
Freeze the UsageLinearity umbrella contract
```

Review:

```text
docs/compiler/USAGE_LINEARITY_CM_HANDOFF_CONTRACT.md
```

No Rust change, pipeline change, EffectAudit redesign, UsageLinearity
implementation, backend reopening, target edit, or roadmap edit is proposed.

## 2. Exact current-source excerpts

Line numbers refer to the source authority commit above.

### Callable signature and legacy ownership

`src/pcg/callable_signature.rs:6-36`:

```rust
pub enum OwnershipConvention {
    Trivial,
    Borrowed,
    Consumed,
    Produced,
}

pub struct CallableEntrySignature {
    pub domain: SemanticObjectId,
    pub codomain: SemanticObjectId,
    pub parameter_ownership: OwnershipConvention,
    pub result_ownership: OwnershipConvention,
    pub effects: EffectSignatureId,
}
```

### Shape-derived ownership producer

`src/compiler/semantic_signature.rs:1585-1621`:

```rust
let parameter_ownership = if semantic_contains_callable(table, domain) {
    OwnershipConvention::Consumed
} else {
    OwnershipConvention::Trivial
};
let result_ownership = if semantic_contains_callable(table, codomain) {
    OwnershipConvention::Produced
} else {
    OwnershipConvention::Trivial
};
```

The pass also states at `semantic_signature.rs:426-430` that the bootstrap
language has no surface type annotations. Source/bound syntax has no usage-mode
or callable-contract field.

### Current blanket protocol producer

`src/pcg/callable_topology.rs:41-52` currently defines:

```rust
pub struct CallableProtocolRequirement {
    pub invocation_multiplicity: InvocationMultiplicity,
    pub environment_consumption: EnvironmentConsumption,
    pub capture_mode_requirements: Box<[CaptureModeRequirement]>,
    pub capture_lifetime_class: CaptureLifetimeClass,
    pub escape_policy: CallableEscapePolicy,
    pub required_duplicable: bool,
    pub required_discardable: bool,
}
```

`src/compiler/callable_materialization.rs:315-327`:

```rust
for (protocol, state) in module.callable_signatures.entries.iter() {
    match state {
        CallableSignatureState::Declared { .. } | CallableSignatureState::Resolved { .. } => {
            protocol_requirements[protocol] = Some(CallableProtocolRequirement {
                invocation_multiplicity: InvocationMultiplicity::Multiple,
                environment_consumption: EnvironmentConsumption::Borrowed,
                capture_mode_requirements: Box::new([]),
                capture_lifetime_class: CaptureLifetimeClass::CapturedEnvironment,
                escape_policy: CallableEscapePolicy::MayEscape,
                required_duplicable: false,
                required_discardable: false,
            });
        }
```

No other production `CallableProtocolRequirement` constructor exists.

The exhaustive non-test `OwnershipConvention` census finds only:

- the shape-derived producer in `semantic_signature.rs:1600-1608`;
- the CM canonical encoder in `callable_materialization.rs:3579-3585`;
- representation-classifier reads in
  `representation_classifier.rs:796-817`.

Other explicit signature constructors are under `#[cfg(test)]`, including the
entire private `backend_regression` module. ABI resolution is downstream
physical use, not semantic production.

### Construction-local capture source and mode

`src/compiler/categorical_elaboration.rs:224-253` stores exact
`CaptureSourceAuthority` for each Curry site/binder. The closed source grammar
in `src/pcg/arena.rs:7-14` is:

```rust
pub enum CaptureSourceAuthority {
    LocalLexicalBinder { lexical_ordinal: u32 },
    CurrentEnvironmentSlot { capture_ordinal: u32 },
}
```

`src/compiler/callable_materialization.rs:350-390` reconstructs ordered Curry
captures, keeps that owner-relative source, and currently assigns:

```rust
projections: Box::new([]),
mode: CaptureModeRequirement::ByValue,
```

Other current construction kinds carry empty ordinary capture lists.

### Current protocol identity mixes domains

`src/compiler/callable_materialization.rs:3588-3646` encodes protocol semantic
shape plus legacy parameter/result ownership. Lines `3747-3775` then append all
blanket requirement fields and the protocol-level capture-mode list to the same
canonical protocol key.

### V4 topology also encodes construction captures

`src/compiler/callable_materialization.rs:46` declares:

```rust
const CALLABLE_TOPOLOGY_V4_HEADER: &[u8] = b"LOOM\0CALLABLE_TOPOLOGY\0V4";
```

Lines `4245-4298` separately encode construction kind, canonical capture source,
projection path, mode, and ordinal into topology bytes.

### Current open-indirect representation

`src/pcg/callable_topology.rs:107-115,154-163` distinguishes:

```rust
CallableEdge::Indirect {
    protocol: CallableEntrySignatureId,
    closed_candidates: Option<Box<[DefId]>>,
}

CallableCandidateKnowledge::Closed { candidates }
CallableCandidateKnowledge::Open
```

No admission record or universal runtime admission-policy authority accompanies
the Open case.

### EffectAudit binds exact predecessor authority

`src/compiler/effect_scc.rs:271-344` compares stored source topology canonical
bytes and fingerprint against the exact CallableMaterialized topology and
independently reconstructs it.

`src/compiler/effect_resolution/effect_endpoint/propagation/applicability/finalization/behavior/publication.rs:814-887`
constructs `EffectAuditedProgramIdentity` from the exact predecessor source
binding, profile, behavior schema, completed components, definition bindings,
and evidence manifest.

### Production cutoff

`src/compiler/pipeline.rs:201-244` runs evidence validation, semantic signature,
CM, and EffectAudit. Lines `716-733` make production LIR requests return:

```rust
CompilerPipelineError::UsageLinearityAuditUnavailable { effect_audited }
```

The physical regression route is `#[cfg(test)]` only.

## 3. Producer matrix to challenge

| Producer | Reachable now? | Authority source | Fields authorized | Proposed V1 disposition |
|---|---:|---|---|---|
| source-declared | no | no syntax/binding producer | none | unavailable |
| builtin | no | no callable-usage registry | none | unavailable |
| current blanket CM | yes | hard-coded record | none | placeholder; reject |
| reviewed generated rule | not yet implemented | exact construction/signature semantic rule | only rule-declared fields | intended first producer |
| imported verified | no | no compiler import producer | none | unavailable |
| closed meet | topology partially exists | exact candidate requirement identities | meet result | required after candidate authority |
| declared open | no | no declaration/admission policy | none | fail closed |
| tests/backend regression | test only | private fixture | arbitrary test data | cannot enter production |
| physical consumers | later only | layout/ABI/ownership | none semantic | cannot flow backward |

Review whether any current producer has been missed or misclassified.

## 4. Proposed generated rules to challenge

The contract proposes:

```text
ordinary invocation: Multiple + Borrowed environment + MayEscape
capability guarantee: false/false (not guaranteed, not prohibited)

Static definition/reference lifetime: Static
zero-capture Curry/Uncurry lifetime: NoCaptures
capturing Curry/Fix lifetime: CapturedEnvironment
CurrentClosure: inherits enclosing Fix and gains no self authority

Curry captures: ByValue under versioned CurryCaptureByValueV1
borrowed captures: unavailable

parameter/result modes:
    Unit/I64/Bool and recursively trivial Product/Sum -> Trivial
    Callable-bearing structure -> Consumed parameter / Produced result
    BorrowedFrom -> unavailable
```

For indirect/traversal candidates, one canonical definition is expanded to the
complete occurrence-sensitive set of reachable direct/construction origins.
Subject requirements are met into one candidate-definition requirement before
the protocol meet. Missing origins force Open/fail-closed knowledge.

Challenge whether each rule follows from current semantic language behavior
rather than layout, RC, ABI, or the legacy enum. A missing justification must
become a bounded contract correction or structured unavailable authority, not a
default.

## 5. Before/after canonical grammar

Before:

```text
CanonicalCallableProtocolIdentity V4
    semantic domain/codomain
    legacy ownership
    semantic effects
    blanket protocol requirement fields
    protocol-level capture modes

CallableTopology V4
    protocol keys
    construction-local captures
    calls/traversals/SCCs
```

After:

```text
CallableSemanticProtocolIdentity V1
    domain/codomain/effects only

CandidateCallableUsageRequirementIdentity V1
    subject + exact usage fields + producer

StableProtocolUsageRequirementIdentity V1
    semantic protocol + ordered candidate requirements + meet/declared result

StableConstructionCaptureContractIdentity V1
    construction + exact ordered captures + rule

CallableTopology V5
    complete separated authorities + calls/traversals/SCCs
```

Review the prohibition on reinterpreting V4 bytes.

## 6. Expected identity-change matrix

| Change | Semantic protocol | Protocol usage | Construction capture | Topology | EffectAudited program |
|---|---|---|---|---|---|
| stronger/weaker usage guarantee | same | changes | same | changes | freshly reconstructed |
| different construction captures | same | same if protocol fields agree | changes | changes | freshly reconstructed |
| same fields, different producer | same | changes | same unless capture producer changed | changes | freshly reconstructed |
| arena/local ID perturbation | same bytes | same bytes | same bytes | same bytes | same bytes if all behavior authority equal |
| V4 to V5 migration | new domain separation | new | new | changes | freshly reconstructed |

Digest equality never substitutes for canonical-byte equality.

## 7. Field and meet questions

Confirm independently:

1. false capability means no guarantee, not prohibition;
2. capture paths/modes are excluded from protocol identity and meet;
3. invocation uses the frozen `AtMostOnce < Multiple` relation;
4. environment, lifetime, parameter mode, and result mode use exact V1 equality;
5. escape uses `CallBound < MayEscape`;
6. meet uses only pre-UL candidate requirements;
7. post-UL intrinsic capability cannot repair predecessor authority;
8. differing exact fields produce `NoCommonProtocol`;
9. cross-field cases are classified before publication.
10. equal canonical protocol bytes never merge distinct local protocol
    declarations.
11. every candidate definition's complete construction-origin set participates
    before the protocol meet.

If the roadmap phrase cannot support this acyclic pre-UL interpretation, return
`NO-GO` with the smallest exact roadmap wording clarification. Do not suggest a
back-edge from UL.

## 8. Open-admission questions

Confirm that one concrete `CallableAdmissionRecord` is not universal admission
policy, current production has neither general producer, genuinely open sites
remain fail-closed, and closed finite sets never acquire open identity.

## 9. EffectAudit reconstruction questions

Confirm that V5 requires fresh CM authority and rerunning/reconstructing EA-1
through EA-4. Old EffectAudited bytes and identities remain immutable.
Unexpected effects, failures/totality, resources, control, or completed behavior
differences block handoff. Expected predecessor identity differences do not
permit copying an old program identity.

## 10. Required implementation crucibles

1. blanket current requirement is insufficient;
2. missing producer rejects;
3. fixture producer cannot enter production;
4. source/builtin/generated producer identities differ;
5. same fields with wrong producer reject;
6. same protocol with different construction capture counts remains compatible
   when protocol fields agree;
7. capture modes do not change protocol identity;
8. capture bytes change construction identity;
9. capture path/mode arity mismatch rejects;
10. local binder renumbering preserves identity;
11. false duplicable is no guarantee;
12. intrinsically duplicable candidate may satisfy false guarantee;
13. nonduplicable candidate cannot satisfy true guarantee;
14. same two cases for discardable;
15. AtMostOnce candidate cannot satisfy Multiple;
16. Multiple candidate may satisfy AtMostOnce;
17. environment mismatch rejects;
18. lifetime mismatch rejects;
19. CallBound candidate cannot satisfy MayEscape;
20. MayEscape candidate may satisfy CallBound;
21. parameter-mode mismatch rejects;
22. result-mode mismatch rejects;
23. meet uses only pre-UL requirements;
24. audited intrinsic input to meet rejects;
25. candidate order perturbation preserves bytes;
26. missing candidate requirement rejects;
27. duplicate candidate rejects;
28. heterogeneous environment has no V1 meet;
29. heterogeneous lifetime has no V1 meet;
30. capability guarantees conjunct exactly;
31. construction captures do not enter meet;
32. legacy ownership cannot mint parameter mode;
33. legacy ownership cannot mint result mode;
34. BorrowedFrom names exact argument;
35. nonexistent BorrowedFrom argument rejects;
36. shape-derived legacy convention alone is insufficient;
37. reviewed generated rule produces an exact mode;
38. Multiple plus Consumed follows the frozen rejection;
39. NoCaptures plus captures rejects;
40. MayEscape plus borrowed capture cannot silently pass;
41. CurrentClosure gains no self authority;
42. one admission is not universal policy;
43. open contract without universal policy rejects;
44. policy for wrong protocol identity rejects;
45. closed set never becomes open;
46. protocol usage changes alter requirement identity;
47. construction capture changes do not alter semantic protocol identity;
48. arena/DefId/BoundId perturbation preserves bytes;
49. digest collision with unequal bytes rejects;
50. V4 bytes cannot be reinterpreted as V5;
51. old EffectAudited artifact remains unchanged;
52. new CM identity forces EffectAudit reconstruction;
53. equivalent operational behavior remains equal at its behavior layer;
54. unexpected operational change blocks handoff;
55. old EffectAuditedProgramIdentity cannot be copied to the new predecessor.

## 11. Review stop conditions

If bounded corrections suffice, cite exact clauses and provide only docs-level
changes. Do not request Rust implementation in this review.

If accepted, authorize only a separately specified implementation checkpoint.
Production must remain stopped at `UsageLinearityAuditUnavailable` until the
actual handoff and UsageLinearity publication chain are implemented and proven.
