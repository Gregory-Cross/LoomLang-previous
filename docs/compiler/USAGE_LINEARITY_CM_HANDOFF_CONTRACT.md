# UL-CM-HANDOFF: Callable Protocol Usage Authority

Status: proposed documentation-only Wave 1 handoff contract under bounded
adversarial review. The UsageLinearity umbrella contract is frozen. No Rust
implementation or production publication is authorized by this document.

Authority:

1. `docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md`
2. `docs/roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.2.2.md`
3. `docs/compiler/USAGE_LINEARITY_AUDIT.md`
4. `docs/compiler/USAGE_LINEARITY_AUDIT_CONTRACT.md`
5. current source at `42b14b14402096d4e00c5343ba7dc785dfb4762b`

## 1. Boundary and nonclaims

This checkpoint freezes the pre-UsageLinearity callable authority passed
through:

```text
SemanticSignatureDerivation
    -> CallableMaterialization
    -> EffectAudit
    -> UsageLinearityAudit
```

It specifies:

- semantic callable protocol identity;
- candidate pre-UL usage requirements;
- protocol usage guarantees;
- construction-local capture contracts;
- semantic parameter/result usage modes;
- closed-candidate meet and open-admission authority;
- canonical grammar and identity layering;
- immutable EffectAudit reconstruction after the grammar change.

It does not modify Rust, EffectAudit semantics, the target, the roadmap, or the
production pipeline. Production remains:

```text
EffectAuditedCompilation
    -> UsageLinearityAuditUnavailable
```

Target signing, optimization, representation, ownership elaboration, LIR,
backend, JIT, and AOT publication remain sealed.

## 2. Exact current-source census

The census distinguishes semantic authority from location, naming, and physical
use. Being pre-representation does not make a field semantic proof.

| Surface | Current producer or mutator | Classification | Current disposition |
|---|---|---|---|
| `CallableEntrySignature` | `semantic_signature::build_callable_signatures` and `materialize_semantic_object` | `ProductionSemanticSource` for domain/codomain/effect; `ProductionPlaceholderOrLegacyDefault` for ownership | Retain semantic shape. Do not trust legacy ownership as usage proof. |
| `OwnershipConvention` | `semantic_signature::materialize_semantic_object` | `ProductionPlaceholderOrLegacyDefault` | Shape-derived `Consumed`/`Produced` or `Trivial`; evidence to compare, never a producer of new semantic modes. |
| `CallableSignatureTable::{declare,reserve,declare_reserved,resolve}` | generic table API | mixed raw storage / `PhysicalDownstreamConsumer` | Not proof-minting authority. Production semantic derivation owns pre-CM population; ABI resolution is downstream. |
| `CallableProtocolRequirement` | one loop in `callable_materialization::build_topology_with_capture_budget` | `ProductionPlaceholderOrLegacyDefault` | Every declared/resolved protocol receives the same blanket record. Reject as V1 producer authority. |
| `InvocationMultiplicity` | blanket `Multiple` | `ProductionPlaceholderOrLegacyDefault` | Replace through reviewed producer registry. |
| `EnvironmentConsumption` | blanket `Borrowed` | `ProductionPlaceholderOrLegacyDefault` | Replace through reviewed producer registry. |
| `CaptureLifetimeClass` | blanket `CapturedEnvironment` | `ProductionPlaceholderOrLegacyDefault` | Replace by candidate/construction rule and protocol meet. |
| `CallableEscapePolicy` | blanket `MayEscape` | `ProductionPlaceholderOrLegacyDefault` | Replace through reviewed producer registry. |
| duplicable/discardable fields | blanket `false/false` | `ProductionPlaceholderOrLegacyDefault` | Meaning is “not guaranteed,” but provenance is still insufficient. Reproduce only through a reviewed rule. |
| protocol `capture_mode_requirements` | blanket empty list | `ProductionPlaceholderOrLegacyDefault` | Remove from protocol grammar. Capture modes are construction-local. |
| `LogicalCapturePath` | CM reconstruction from elaboration-issued `CaptureSourceAuthority` | `ProductionCompilerGeneratedSemanticRule` for source/path | Retain owner-relative source and projection authority. |
| construction capture mode | CM assigns `ByValue` to every Curry capture | reviewed below as `ProductionCompilerGeneratedSemanticRule` | V1 accepts only for current Curry semantics; borrowed capture has no production producer. |
| `CallableConstruction` | exhaustive reachable CM scan | `ProductionCompilerGeneratedSemanticRule` | Retain kind, exact construction site, helper, protocol, and ordered logical captures. |
| `CanonicalCallableProtocolIdentity` | CM semantic-shape encoder plus legacy ownership and blanket requirement fields | mixed semantic and placeholder identity | Split semantic protocol from usage requirement. Old bytes cannot be reinterpreted. |
| `CallableTopology` V4 | CM V4 encoder | implemented predecessor authority | Superseded by a new handoff schema after implementation; old artifacts remain immutable. |
| arbitrary callable/signature fixtures | `#[cfg(test)]` modules and private backend regression harness | `TestOnlyFixture` | Cannot enter production or mint handoff authority. |
| representation/SSA/LIR callable use | classifier, lowerer, LIR validator, native regression | `PhysicalDownstreamConsumer` | Cannot define or repair semantic usage authority. |
| recovered historical callable designs | not a current producer | `HistoricalRecoveryEvidence` | May inform later design review only; never production proof. |

Current production facts:

1. The bootstrap surface and bound graphs contain no callable usage annotation,
   parameter usage mode, result usage mode, or open-admission declaration.
2. Semantic signature derivation explicitly states that the bootstrap language
   has no surface type annotations and derives callable shape from executable
   semantics.
3. The sole production `CallableProtocolRequirement` constructor is the blanket
   CM loop.
4. Current semantic ownership is derived solely from whether the semantic shape
   contains a callable.
5. Curry capture source authority is elaboration-issued and owner-relative, but
   its V1 mode is generated later as `ByValue`.
6. Current canonical protocol bytes include legacy ownership, all blanket
   requirement fields, and the protocol-level capture-mode list.
7. V4 topology bytes separately include exact construction-local capture
   sources, projections, and modes.
8. EffectAudit validates exact CM canonical bytes/fingerprint and embeds the
   predecessor binding identity into its final program identity.
9. No general `CallableAdmissionRecord` or
   `RuntimeCallableAdmissionPolicyAuthority` producer exists.

No source fact contradicts the frozen acyclic interpretation of roadmap
“candidate usage capabilities.” In this contract it means conservative pre-UL
candidate usage requirements produced by reviewed source, builtin, imported, or
compiler-generated semantic rules. It never means capture-derived
`CandidateIntrinsicCapability`.

## 3. Authority domains and dependency graph

These domains remain distinct:

```text
CallableSemanticProtocolIdentity
CandidateCallableUsageRequirement
ProtocolUsageGuarantee
CallableConstructionCaptureContract
SemanticParameterUsageMode
SemanticResultUsageMode
ClosedCandidateProtocolMeet
OpenRuntimeAdmissionAuthority
CandidateIntrinsicCapability              // post-UL only
```

The dependency graph is:

```text
source / builtin / imported / generated semantic authority
    -> candidate pre-UL requirement
    -> closed-set meet or declared open protocol guarantee
    -> callable-materialized authority
    -> EffectAudit
    -> UsageLinearity
    -> audited intrinsic candidate capability
    -> candidate/protocol conformance
```

Post-UL authority cannot define, repair, weaken, or strengthen a predecessor
requirement. Physical representation and ownership never flow backward.

## 4. Versioned V1 records

Exact Rust names are nonnormative. Equivalent sealed records are required:

```rust
pub struct CandidateCallableUsageRequirementV1 {
    pub subject: StableCallableRequirementSubjectIdentity,
    pub invocation: InvocationMultiplicity,
    pub environment: EnvironmentConsumption,
    pub capability: ProtocolCapabilityGuarantee,
    pub capture_lifetime: CaptureLifetimeClass,
    pub escape: CallableEscapePolicy,
    pub parameter_mode: SemanticParameterUsageMode,
    pub result_mode: SemanticResultUsageMode,
    pub producer: StableCallableRequirementProducerIdentity,
    pub canonical_bytes: Box<[u8]>,
    pub fingerprint: CallableRequirementFingerprint,
}

pub struct CallableProtocolUsageRequirementV1 {
    pub semantic_protocol: CallableSemanticProtocolIdentity,
    pub contributing_candidates: Box<[CandidateCallableUsageRequirementIdentity]>,
    pub invocation: InvocationMultiplicity,
    pub environment: EnvironmentConsumption,
    pub capability: ProtocolCapabilityGuarantee,
    pub capture_lifetime: CaptureLifetimeClass,
    pub escape: CallableEscapePolicy,
    pub parameter_mode: SemanticParameterUsageMode,
    pub result_mode: SemanticResultUsageMode,
    pub producer: StableCallableRequirementProducerIdentity,
    pub canonical_bytes: Box<[u8]>,
    pub fingerprint: CallableRequirementFingerprint,
}

pub struct CallableConstructionCaptureContractV1 {
    pub construction: StableCallableConstructionIdentity,
    pub ordered_logical_capture_paths: Box<[CanonicalLogicalCapturePath]>,
    pub ordered_capture_modes: Box<[CaptureModeRequirement]>,
    pub producer: StableCallableRequirementProducerIdentity,
    pub canonical_bytes: Box<[u8]>,
    pub fingerprint: ConstructionCaptureFingerprint,
}
```

`ProtocolCapabilityGuarantee` contains independent
`guarantees_duplicable` and `guarantees_discardable` bits. `false` means the
capability is not promised to clients; it does not prohibit a stronger audited
candidate.

Protocol records contain no capture list, capture count, binder identity,
logical capture path, layout, ABI, RC fact, physical ownership, or post-UL
intrinsic capability.

## 5. Requirement subjects and producer registry

The exhaustive root producer kind is:

```text
SourceDeclaredProtocol
BuiltinCallableProtocol
CompilerGeneratedCallableProtocol(CompilerGeneratedCallableRuleV1)
ImportedVerifiedCallableProtocol
ClosedCandidateMeet
DeclaredOpenProtocol
```

There is no wildcard or caller-defined producer. The compiler-generated rule
enum is exhaustive:

```text
DirectDefinition
StaticDefinitionReference
CurryConstruction
UncurryConstruction
FixConstruction
CurrentClosureReference
TraversalProtocolProjection
```

Requirement subjects are also closed and stable:

```text
DirectDefinition(CanonicalDefinitionIdentity)
Construction(
    CanonicalDefinitionIdentity,
    StableCallableConstructionIdentity,
)
CandidateDefinition(
    CanonicalDefinitionIdentity,
    ordered complete subject requirement identities,
)
```

For an indirect or traversal candidate named by definition, CM expands that
definition to the complete occurrence-sensitive set of reachable direct and
construction origins that can produce it. It first meets those subject
requirements into one candidate-definition requirement, then applies the
protocol meet across candidate definitions. Missing or unresolved construction
origins make the candidate knowledge Open; they never disappear from the meet.

The current local `CallableEntrySignatureId` remains an exact coordinate inside
one topology. Equal canonical semantic protocol bytes do not merge two local
declarations. Local IDs never enter stable identity.

| Producer | Production reachable now? | Authority | Fields authorized | V1 disposition |
|---|---:|---|---|---|
| `SourceDeclaredProtocol` | no | future bound source declaration | all declared fields | unavailable; source syntax does not exist |
| `BuiltinCallableProtocol` | no | future versioned builtin usage registry | registry-declared fields | unavailable; primitive operational registry is not callable-usage authority |
| `CompilerGeneratedCallableProtocol` | blanket implementation exists, conforming implementation absent | frozen rule table below | only fields named by the exact rule | intended first production producer after implementation |
| `ImportedVerifiedCallableProtocol` | no | future validated MasterGraph/import evidence | verified fields | unavailable; Lean/MG import is not a current compiler producer |
| `ClosedCandidateMeet` | topology exists, conforming meet absent | exact candidate requirement identities | field-specific meet result | required after candidate requirements exist |
| `DeclaredOpenProtocol` | no | future declaration plus admission policy | declared conservative requirement | unavailable and fail-closed |

The current blanket CM constructor is not assigned a producer identity and
cannot be grandfathered into this registry.

`StableCallableRequirementProducerIdentity` binds its domain/version and:

```text
source producer   -> stable bound declaration key
builtin producer  -> versioned builtin semantic rule identity
generated producer -> exact CompilerGeneratedCallableRuleV1 tag
imported producer -> verified imported declaration/evidence identity
closed meet       -> ordered complete contributing requirement identities
open producer     -> declared protocol authority identity
```

It contains no source path or local arena ID.

## 6. Reviewed compiler-generated V1 rules

V1 makes the following semantic choices explicitly rather than preserving
defaults by inertia.

### 6.1 Ordinary invocation

All supported ordinary first-class callable invocation is:

```text
invocation = Multiple
environment = Borrowed
escape = MayEscape
capability = { guarantees_duplicable: false,
               guarantees_discardable: false }
```

This is a semantic call protocol rule. `Multiple` does not duplicate the
callable value, and `Borrowed` does not imply a physical pointer or retain.
At-most-once/consumed callable protocols require a future explicit source,
builtin, imported, or generated rule and are unavailable in V1.

### 6.2 Subject-specific lifetime

```text
DirectDefinition / StaticDefinitionReference -> Static
Curry with zero captures                    -> NoCaptures
Curry with one or more captures             -> CapturedEnvironment
UncurryConstruction                         -> NoCaptures
FixConstruction                             -> CapturedEnvironment
CurrentClosureReference                     -> inherits exact enclosing Fix requirement
TraversalProtocolProjection                 -> mints no field; references its callback protocol
```

`CurrentClosureReference` is not an independent source of self-retention,
self-duplication, or escape authority. A protocol receiving incompatible exact
lifetime requirements has no common V1 protocol.

### 6.3 Construction capture mode

For current `CatCurry`, every ordered capture is `ByValue`. This is accepted as
a reviewed compiler-generated semantic rule because current Curry constructs a
closure over the ordered lexical values and no borrowed-capture source operation
exists. The rule binds:

```text
construction kind = Curry
capture ordinal
canonical capture source
projection path
rule schema = CurryCaptureByValueV1
```

`CaptureModeRequirement::Borrowed` has no production producer and is rejected.
Non-Curry construction records have no ordinary logical capture list in V1.

### 6.4 Semantic parameter and result modes

The legacy `OwnershipConvention` does not mint these modes. V1 independently
reconstructs them over the current closed `SemanticObject` grammar:

```text
semantic_trivial(Unit | I64 | Bool) = true
semantic_trivial(Product(fields) | Sum(fields)) = all semantic_trivial(field)
semantic_trivial(Callable(_)) = false

parameter_mode(object) =
    Trivial   if semantic_trivial(object)
    Consumed  otherwise

result_mode(object) =
    Trivial   if semantic_trivial(object)
    Produced  otherwise
```

The rule is domain-separated and versioned. It may compare its result with the
legacy fields for migration diagnostics, but equality does not make the legacy
field authoritative. Recursive/opaque/future AVS objects are unsupported until
their semantic rule exists. `BorrowedFrom(SemanticArgumentSource)` has no
current producer and is unavailable in V1.

## 7. Construction-local capture authority

`CallableConstructionCaptureContractV1` binds one exact construction.
Canonical capture sources are:

```text
LocalLexicalBinder { lexical_ordinal }
CurrentEnvironmentSlot { capture_ordinal }
```

Each capture additionally binds its ordered capture ordinal and projection
path. `BoundId`, `DefId`, and arena allocation are diagnostics only.

The validator requires:

```text
paths.len() == modes.len()
capture ordinal is dense and canonical
source ordinal resolves in the construction's exact lexical/environment input
stored bytes equal independent reconstruction
```

Two constructions implementing the same semantic protocol may have different
capture counts, paths, modes, and semantic objects. Those differences change
construction-capture identity, not semantic protocol identity.

## 8. Closed-candidate requirement construction

Requirements are first derived per canonical candidate/subject and then met for
one semantic protocol use. All reachable subjects of one candidate definition
are met first. Candidate definitions are then ordered by complete canonical
definition identity; their contributing subject identities are ordered by
complete canonical bytes. Duplicate or missing subjects/candidates reject.

The V1 meet is:

```text
Duplicable guarantee: conjunction
Discardable guarantee: conjunction
Invocation: AtMostOnce if any candidate is AtMostOnce, else Multiple
Environment: all equal or NoCommonProtocol
Capture lifetime: all equal or NoCommonProtocol
Escape: CallBound if any candidate is CallBound, else MayEscape
Parameter mode: all equal or NoCommonProtocol
Result mode: all equal or NoCommonProtocol
```

Construction-local capture paths/modes never enter the meet. The requirement
may bind candidate requirement identities, but no post-UL capability evidence.

The roadmap phrase “candidate usage capabilities” is thereby reconciled as
candidate pre-UL requirements. If implementation census uncovers a production
case that cannot satisfy this acyclic interpretation, work stops for one
bounded roadmap clarification; no post-UL fact is imported backward.

## 9. Cross-field validity

The following dispositions are exact:

| Combination | V1 disposition |
|---|---|
| `NoCaptures` plus nonempty construction capture contract | reject |
| capture path/mode length mismatch | reject |
| `Multiple` plus `Consumed` environment | unsupported and reject |
| guaranteed Duplicable plus nonduplicable captured value | `PostUlConformanceRequired`; CM does not decide capture capability |
| `MayEscape` plus borrowed capture | unsupported in current producer; future rule requires post-UL promotion/conformance |
| Borrowed parameter plus consuming call-entry rule | reject |
| `BorrowedFrom` missing/nonlive argument | reject |
| `Static` lifetime plus nonstatic capture | reject |
| `CurrentClosure` implying self-retention/self-duplication | reject |

Every record is classified as `PreUlWellFormed`,
`PostUlConformanceRequired`, or `UnsupportedInV1`. The second is an explicit
future UL obligation, never a guessed pre-UL answer.

## 10. Open protocols and admission

These authorities are distinct:

```text
DeclaredOpenProtocolRequirement
CallableAdmissionRecord
RuntimeCallableAdmissionPolicyAuthority
```

One admission record proves one candidate event. Universal policy proves every
future runtime admission invokes the exact validator for the exact protocol
requirement identity. Current production provides none of these general
producers. Genuinely open runtime callable sites therefore fail closed.

A finite closed candidate set remains closed; it is not open admission with a
list. Dynamic dictionary method admission also remains blocked by the existing
dictionary lifecycle firewall.

## 11. Canonical grammar V1 and topology V5

New canonical domains are:

```text
LOOM\0CALLABLE_SEMANTIC_PROTOCOL\0V1
LOOM\0CALLABLE_REQUIREMENT_PRODUCER\0V1
LOOM\0CALLABLE_CANDIDATE_USAGE_REQUIREMENT\0V1
LOOM\0CALLABLE_PROTOCOL_USAGE_REQUIREMENT\0V1
LOOM\0CALLABLE_CONSTRUCTION_CAPTURE\0V1
LOOM\0SEMANTIC_PARAMETER_USAGE_MODE\0V1
LOOM\0SEMANTIC_RESULT_USAGE_MODE\0V1
LOOM\0CALLABLE_TOPOLOGY\0V5
```

All records use explicit domain separators, manual enum tags, little-endian
fixed-width integers, length framing, complete canonical bytes, and canonical
candidate order. Fingerprints are collision-checked indexes only. Equal digest
with unequal bytes rejects.

No raw `DefId`, `BoundId`, `MonoCatId`, arena index, pointer, source path, or
hash-map order enters identity.

Identity layering is:

```text
CallableSemanticProtocolIdentity
    = semantic domain + codomain + semantic effect identity

CandidateCallableUsageRequirementIdentity
    = subject + exact requirement fields + producer + handoff schema

StableProtocolUsageRequirementIdentity
    = semantic protocol + ordered candidate requirements
      + exact meet/declared result + producer + handoff schema

StableConstructionCaptureContractIdentity
    = construction + exact ordered captures + capture rule schema

CallableTopologyIdentityV5
    = complete topology + semantic protocols + protocol-usage requirements
      + construction-capture contracts + calls + traversals + SCCs
```

Legacy ownership is excluded from the semantic protocol identity. If semantic
effects remain only `Pure`, that exact effect identity is still encoded.

V4 bytes are immutable historical authority and cannot be relabeled V5.

| Change | Identity consequence |
|---|---|
| same signature, different usage guarantee | semantic protocol unchanged; candidate/protocol usage and topology change |
| same protocol, different construction captures | semantic protocol and usage requirement unchanged; construction capture and topology change |
| same requirement fields, different producer evidence | semantic protocol unchanged; candidate/protocol usage and topology change |
| arena/ID/allocation perturbation only | all canonical bytes unchanged |
| legacy ownership differs but reconstructed V1 mode is equal | semantic protocol/usage unchanged; migration diagnostic changes only |

The “same usage requirement” row assumes capture changes do not alter a
protocol-level field such as lifetime. A zero-capture to capturing change alters
the candidate lifetime requirement and therefore the protocol usage identity;
different paths/modes within the same lifetime class do not.

## 12. EffectAudit reconstruction

Changing CM canonical authority creates a new predecessor lineage. Existing V4
CallableMaterialized and EffectAudited artifacts remain immutable.

Implementation must perform:

```text
new semantic-signature/call-mode authority as required
    -> new CallableMaterialization V5
    -> fresh CallableMaterialized identity
    -> rerun/reconstruct EffectAudit EA-1 through EA-4
    -> compare expected operational equivalence
    -> mint fresh EffectAuditedProgramIdentity
    -> permit UL-A only after successful comparison
```

The reconstruction comparison report binds:

- old/new semantic definition mapping;
- old/new completed behavior identities;
- effects;
- failure and totality;
- resources;
- control authority;
- expected identity-only differences from CM V5;
- unexpected semantic differences.

Unexpected behavior differences block publication. Old bytes, program identity,
or topology-bound coordinates cannot be patched or copied. Digest equality never
substitutes for complete-byte comparison. This is predecessor reconstruction,
not an EffectAudit redesign.

## 13. Production/test authority firewall

The future implementation exposes no public raw-parts requirement constructor,
protocol-proof constructor, fixture producer, deserializer that mints authority,
caller-authored canonical bytes, or feature-enabled bypass. Test fixtures remain
private `#[cfg(test)]` authority and cannot be accepted by production.

The handoff is an atomic owning transaction. Failure publishes no new CM
authority and leaves old artifacts unchanged.

## 14. Resource contract

All counters use checked arithmetic. One operation contributes once to the
aggregate even when classified by a stage-local counter.

| Resource | V1 maximum |
|---|---:|
| producer records | 1,048,576 |
| candidate requirement records | 1,048,576 |
| protocol requirement records | 1,048,576 |
| protocol requirement canonical bytes | 67,108,864 |
| construction capture records | 1,048,576 |
| construction capture canonical bytes | 67,108,864 |
| semantic call-mode records | 2,097,152 |
| closed candidate memberships | 1,048,576 |
| meet work | 4,194,304 |
| cross-field validation work | 4,194,304 |
| producer-census validation work | 1,048,576 |
| topology reconstruction work | 16,777,216 |
| canonical identity work | 16,777,216 |
| downstream reconstruction comparison work | 16,777,216 |
| aggregate handoff work | 67,108,864 |

Policy/version, actual counters, and peaks enter readiness only, not semantic
identity. Tests cover one-below, exact-limit, one-over, checked aggregate
accounting, 512 KiB success/drop, 512 KiB late failure, and every publication
failure stage.

## 15. Required crucibles

The implementation contract requires all 55 crucibles enumerated in
`docs/audits/USAGE_LINEARITY_CM_HANDOFF_REVIEW_INPUT.md`. In particular:

- the current blanket producer is rejected;
- producer provenance is exact;
- protocol and construction capture identities are independent;
- false capability bits mean no guarantee, not prohibition;
- field-specific satisfaction and meet rules are tested independently;
- legacy ownership cannot mint semantic modes;
- open admission requires universal policy;
- V4 bytes cannot be reinterpreted;
- new predecessor identity forces fresh EffectAudit reconstruction;
- unexpected operational differences block publication.

## 16. Exit and next boundary

This docs checkpoint exits when source census, producer table, V1 grammar,
identity layering, meet, open-admission disposition, EffectAudit reconstruction,
review package, conformance evidence, and docs-only gates pass.

It does not authorize implementation. After bounded adversarial acceptance, the
next checkpoint may specify implementation phases for the handoff. Until then:

```text
no CallableMaterialization Rust changes
no UsageLinearity Rust
no UsageAuditedMonoCatProgram
EffectAudit remains frozen
production remains stopped at UsageLinearityAuditUnavailable
backend remains sealed
```
