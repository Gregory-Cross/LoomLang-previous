# UL-CM-HANDOFF: Callable Protocol Usage Authority

Status: frozen documentation-only Wave 1 handoff contract after the final
bounded C1 recursive-current correction. The UsageLinearity umbrella contract
is frozen. No Rust implementation or production publication is authorized by
this document.

Authority:

1. `docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md`
2. `docs/roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.2.2.md`
3. `docs/compiler/USAGE_LINEARITY_AUDIT.md`
4. `docs/compiler/USAGE_LINEARITY_AUDIT_CONTRACT.md`
5. current source at `42b14b14402096d4e00c5343ba7dc785dfb4762b`
6. `docs/audits/USAGE_LINEARITY_CM_HANDOFF_C1.md`
7. `docs/audits/USAGE_LINEARITY_CM_HANDOFF_C1_FINAL.md`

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
StableCallableProtocolDeclarationIdentity
TopologyBoundCallableProtocolRefV5
StableCallableFlowOccurrenceIdentity
CandidateCallableUsageRequirement
ProtocolUsageGuarantee
CallableConstructionCaptureContract
StableSourceApplicationConventionIdentity
SemanticParameterUsageProfileV1
LogicalParameterUsageV1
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
    pub protocol_declaration: StableCallableProtocolDeclarationIdentity,
    pub semantic_protocol: CallableSemanticProtocolIdentity,
    pub invocation: InvocationMultiplicity,
    pub environment: EnvironmentConsumption,
    pub capability: ProtocolCapabilityGuarantee,
    pub capture_lifetime: CaptureLifetimeClass,
    pub escape: CallableEscapePolicy,
    pub parameter_profile: SemanticParameterUsageProfileV1,
    pub result_mode: SemanticResultUsageMode,
    pub producer: StableCallableRequirementProducerIdentity,
    pub canonical_bytes: Box<[u8]>,
    pub fingerprint: CallableRequirementFingerprint,
}

pub struct CallableProtocolUsageRequirementV1 {
    pub protocol_declaration: StableCallableProtocolDeclarationIdentity,
    pub semantic_protocol: CallableSemanticProtocolIdentity,
    pub contributing_candidates: Box<[CandidateCallableUsageRequirementIdentity]>,
    pub invocation: InvocationMultiplicity,
    pub environment: EnvironmentConsumption,
    pub capability: ProtocolCapabilityGuarantee,
    pub capture_lifetime: CaptureLifetimeClass,
    pub escape: CallableEscapePolicy,
    pub parameter_profile: SemanticParameterUsageProfileV1,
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

pub struct SemanticParameterUsageProfileV1 {
    pub application_convention: StableSourceApplicationConventionIdentity,
    pub logical_parameters: Box<[LogicalParameterUsageV1]>,
    pub canonical_bytes: Box<[u8]>,
    pub fingerprint: SemanticParameterUsageProfileFingerprint,
}

pub struct LogicalParameterUsageV1 {
    pub ordinal: u32,
    pub semantic_object: StableSemanticObjectIdentity,
    pub mode: SemanticParameterUsageMode,
}

pub struct TopologyBoundCallableProtocolRefV5 {
    pub local: CallableEntrySignatureId,
    pub declaration: StableCallableProtocolDeclarationIdentity,
    pub semantic: CallableSemanticProtocolIdentity,
}
```

`ProtocolCapabilityGuarantee` contains independent
`guarantees_duplicable` and `guarantees_discardable` bits. `false` means the
capability is not promised to clients; it does not prohibit a stronger audited
candidate.

Protocol records contain no capture list, capture count, binder identity,
logical capture path, layout, ABI, RC fact, physical ownership, or post-UL
intrinsic capability.

`StableSourceApplicationConventionIdentity` binds the exact logical
source/user parameter boundary. It distinguishes zero logical arguments, one
logical Unit argument, one logical product value, and multiple logical
arguments represented through a product application convention. It is semantic
signature authority, not ABI flattening. A `Product` object cannot by itself
prove how many logical parameters a source application has.

`StableSemanticObjectIdentity` means the complete target-independent canonical
identity of the logical parameter's semantic object. Artifact-local
`SemanticObjectId` may resolve it in memory but never enters stable bytes.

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
    StableCallableFlowOccurrenceIdentity,
    canonical candidate-arm ordinal,
    ordered complete subject requirement identities,
)
```

For one candidate arm at one exact callable-flow occurrence, CM expands the
candidate definition to exactly the complete set of direct and construction
subject origins proven by sealed W1-CM flow authority to reach that candidate at
that occurrence. It first meets those occurrence-local subject requirements
into one candidate-definition requirement, then applies the protocol meet
across candidate definitions. It never globally unions every construction in
the program merely because the helper `DefId` is equal. Missing exact origin
provenance makes the candidate knowledge Open or `UnsupportedInV1`; it never
causes a guessed global union or silent omission.

`StableCallableFlowOccurrenceIdentity` is an acyclic CM seed derived from the
canonical owner-definition identity, the independently reconstructed
owner-relative occurrence path, the exact flow kind, and canonical candidate
arm ordinal. It contains no `DefId` or `MonoCatId` and does not depend on the
eventual V5 topology identity that will contain it. It is not the later
EA-4/UsageLinearity behavior occurrence coordinate.

The current local `CallableEntrySignatureId` remains an exact lookup coordinate
inside one topology. Each local coordinate is paired with both an extensional
`CallableSemanticProtocolIdentity` and a stable identity for the exact protocol
declaration/creation. Equal semantic bytes and equal usage fields do not merge
distinct declarations. Local IDs never enter stable identity.

Stable declaration identity is producer-specific:

```text
source-declared   -> stable bound declaration key
builtin           -> versioned builtin protocol declaration identity
compiler-generated -> exact stable generating definition/construction/
                      protocol-creation coordinate
imported          -> verified imported declaration identity
```

It is never signature-table insertion order. If a producer cannot supply the
exact stable declaration coordinate, it cannot publish V5 protocol authority.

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

The V1 lifetime classes have semantic meanings independent of closure layout:

```text
NoCaptures:
    the callable has no semantic captured-environment lifetime dependency

CapturedEnvironment:
    callable validity depends on construction-local, nonstatic environment
    authority; this includes recursive-construction-owned current-closure
    authority even when the ordinary logical capture list is empty

Static:
    callable/environment lifetime is established by stable static semantic
    authority and does not depend on a dynamic construction lifetime
```

An empty ordinary capture list does not alone prove `NoCaptures`. The sealed
recursive-callable construction/site authority marks every `CatFix` and every
recursive `CatCurry` site authorized by `recursive_callable_sites`. CM accepts
`CatCurrentClosure` only in the corresponding recursive helper. V1 classifies
both construction forms as `CapturedEnvironment` under semantic rule
`RecursiveCurrentLifetimeV1`, not by ordinary capture count, discovered helper
contents, or physical closure planning.

```text
DirectDefinition / StaticDefinitionReference -> Static
recursive Curry, any ordinary capture count -> CapturedEnvironment
nonrecursive Curry with zero captures       -> NoCaptures
nonrecursive Curry with one or more captures -> CapturedEnvironment
UncurryConstruction                         -> NoCaptures
FixConstruction                             -> CapturedEnvironment
CurrentClosureReference                     -> inherits exact enclosing recursive-
                                               construction requirement
TraversalProtocolProjection                 -> mints no field; references its callback protocol
```

`CurrentClosureReference` inherits from the exact enclosing `Fix` or recursive
`Curry` construction. It is not an independent source of lifetime,
self-retention, self-duplication, escape, or static-root authority. Recursion is
selected only by sealed recursive-callable site/helper authority; the presence
of a `CatCurrentClosure` node cannot make a construction recursive. A protocol
receiving incompatible exact lifetime requirements has no common V1 protocol.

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

### 6.4 Semantic parameter profile and result mode

The legacy `OwnershipConvention` does not mint these modes. V1 independently
reconstructs them over the current closed `SemanticObject` grammar and an exact
source application convention:

```text
semantic_trivial(Unit | I64 | Bool) = true
semantic_trivial(Product(fields) | Sum(fields)) = all semantic_trivial(field)
semantic_trivial(Callable(_)) = false

logical_parameter_mode(object) =
    Trivial   if semantic_trivial(object)
    Consumed  otherwise

result_mode(object) =
    Trivial   if semantic_trivial(object)
    Produced  otherwise
```

For every logical source/user parameter independently, V1 records its ordinal,
exact semantic object, and mode. One logical parameter whose value is a product
remains one logical parameter; multiple source parameters retain distinct
entries even when their application convention is represented by a product.
Zero logical arguments and one logical Unit argument remain distinct.

The application convention and profile rules are domain-separated and
versioned. They may compare their result with legacy fields for migration
diagnostics, but equality does not make the legacy field authoritative. They
must not infer logical boundaries by flattening the domain object. If exact
source application-convention authority is unavailable, generation fails with
`MissingCallableUsageAuthority` or `UnsupportedInV1`.

Recursive/opaque/future AVS objects are unsupported until their semantic rule
exists. `SemanticParameterUsageMode::Borrowed` has no current generated producer
and is unavailable in V1. `SemanticResultUsageMode::BorrowedFrom` names an exact
logical parameter source; it also has no current producer and is unavailable in
V1. Result usage remains whole-codomain because a Loom morphism has one semantic
codomain value; it never describes physically flattened results.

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
one exact protocol declaration use. The complete subject-origin set proven to
reach one candidate at one exact callable-flow occurrence is met first. The
candidate-definition subject binds that stable flow occurrence and candidate
arm ordinal so authority from another occurrence cannot be substituted.
Candidate definitions are then ordered by complete canonical definition
identity; their contributing subject identities are ordered by complete
canonical bytes. Duplicate or missing subjects/candidates reject. Origins that
share a helper definition but cannot reach that occurrence do not participate.

The V1 meet is:

```text
Duplicable guarantee: conjunction
Discardable guarantee: conjunction
Invocation: AtMostOnce if any candidate is AtMostOnce, else Multiple
Environment: all equal or NoCommonProtocol
Capture lifetime: all equal or NoCommonProtocol
Escape: CallBound if any candidate is CallBound, else MayEscape
Parameter profile: exact application-convention identity, logical arity,
                   semantic objects, and elementwise modes all equal,
                   otherwise NoCommonProtocol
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
| any Borrowed logical parameter plus consuming call-entry rule for that ordinal | reject |
| `BorrowedFrom` missing/nonlive logical parameter ordinal or mismatched profile | reject |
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
LOOM\0CALLABLE_PROTOCOL_DECLARATION\0V1
LOOM\0CALLABLE_TOPOLOGY_PROTOCOL_REF\0V5
LOOM\0CALLABLE_REQUIREMENT_PRODUCER\0V1
LOOM\0CALLABLE_CANDIDATE_USAGE_REQUIREMENT\0V1
LOOM\0CALLABLE_PROTOCOL_USAGE_REQUIREMENT\0V1
LOOM\0CALLABLE_CONSTRUCTION_CAPTURE\0V1
LOOM\0CALLABLE_FLOW_OCCURRENCE\0V1
LOOM\0SOURCE_APPLICATION_CONVENTION\0V1
LOOM\0SEMANTIC_PARAMETER_USAGE_PROFILE\0V1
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

StableCallableProtocolDeclarationIdentity
    = exact producer-owned declaration/creation coordinate

TopologyBoundCallableProtocolRefV5
    = local lookup coordinate + stable declaration identity
      + semantic protocol identity

StableCallableFlowOccurrenceIdentity
    = canonical owner definition + owner-relative occurrence path
      + exact flow kind + canonical candidate-arm ordinal

SemanticParameterUsageProfileIdentity
    = exact source application convention + ordered dense logical parameters
      including each stable semantic object and V1 usage mode

CandidateCallableUsageRequirementIdentity
    = exact protocol declaration + semantic protocol + subject
      + exact requirement fields + producer + handoff schema

StableProtocolUsageRequirementIdentity
    = exact protocol declaration + semantic protocol
      + ordered candidate requirements
      + exact meet/declared result + producer + handoff schema

StableConstructionCaptureContractIdentity
    = construction + exact ordered captures + capture rule schema

CallableTopologyIdentityV5
    = complete topology + declaration-bound semantic protocol references
      + protocol-usage requirements
      + construction-capture contracts + calls + traversals + SCCs
```

Every call, traversal, open-admission record/policy, candidate requirement, and
topology protocol relation binds the stable declaration identity as well as
semantic content. V5's in-memory local coordinate is excluded from canonical
bytes; independent reconstruction proves its total mapping to the declaration
and semantic identities. Canonical-content-only lookup is permitted only when
exactly one declaration matches. Zero or multiple matches reject. Canonical
tables and reference relations order by complete stable declaration bytes, not
the local coordinate.

Legacy ownership is excluded from the semantic protocol identity. If semantic
effects remain only `Pure`, that exact effect identity is still encoded.

V4 bytes are immutable historical authority and cannot be relabeled V5.

| Change | Identity consequence |
|---|---|
| same signature, different usage guarantee | semantic protocol unchanged; candidate/protocol usage and topology change |
| equal semantic/usage bytes, distinct protocol declarations | semantic protocol equal; declaration, candidate/protocol usage, references, and topology remain distinct |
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
| protocol declaration identities | 1,048,576 |
| topology protocol-reference relations | 1,048,576 |
| logical parameter profile entries | 2,097,152 |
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

The implementation contract requires the original 55 crucibles in
`docs/audits/USAGE_LINEARITY_CM_HANDOFF_REVIEW_INPUT.md`, with the corrected
parameter-profile interpretations and five additional crucibles specified in
`docs/audits/USAGE_LINEARITY_CM_HANDOFF_C1_REVIEW_INPUT.md`: 60 total. In
particular:

- the current blanket producer is rejected;
- producer provenance is exact;
- equal semantic protocol and usage content does not merge declarations;
- logical parameter profiles preserve application boundaries and heterogeneity;
- protocol and construction capture identities are independent;
- false capability bits mean no guarantee, not prohibition;
- field-specific satisfaction and meet rules are tested independently;
- legacy ownership cannot mint semantic modes;
- recursive-construction lifetime follows sealed semantic recursive-current authority;
- candidate origins are exact to one callable-flow occurrence;
- open admission requires universal policy;
- V4 bytes cannot be reinterpreted;
- new predecessor identity forces fresh EffectAudit reconstruction;
- unexpected operational differences block publication.

## 16. Exit and next boundary

This docs checkpoint has exited: source census, producer table, V1 grammar,
identity layering, meet, open-admission disposition, EffectAudit reconstruction,
review package, conformance evidence, narrow review, and docs-only gates passed.

It does not itself authorize implementation. The next checkpoint may separately
specify and review implementation phases for the handoff. Until such authority
is accepted:

```text
no CallableMaterialization Rust changes
no UsageLinearity Rust
no UsageAuditedMonoCatProgram
EffectAudit remains frozen
production remains stopped at UsageLinearityAuditUnavailable
backend remains sealed
```
