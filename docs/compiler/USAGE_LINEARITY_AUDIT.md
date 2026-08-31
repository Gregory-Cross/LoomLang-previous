# UsageLinearityAudit: Source Reconciliation and Implementation Contract

Status: frozen implementation-grade Wave 1 umbrella contract after the final
bounded UL-C2 lineage-binding correction; no Rust implementation is claimed.

Authority order:

1. `docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md`
2. `docs/roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.2.2.md`
3. `docs/compiler/USAGE_LINEARITY_AUDIT_CONTRACT.md`
4. this implementation-grade source reconciliation

If this document conflicts with a higher item, the higher item wins. This
document makes the frozen rules executable enough for implementation planning;
it does not revise the umbrella target or roadmap.

## 1. Exact phase boundary

The only legal production transition is:

```text
EffectAuditedMonoCatProgram
    -> UsageLinearityAudit::run
    -> UsageAuditedMonoCatProgram
```

`UsageLinearityAudit::run` receives the effect-audited artifact through a
pass-private consuming capability. The public `EffectAuditedCompilation`
wrapper may hand the artifact to that capability, but must not expose a public
`into_inner`, raw-parts constructor, mutable module accessor, or assumed proof
constructor.

The output is the final target-independent operational authority. Target
signing, representation classification, physical ownership elaboration, LIR,
and native code remain unreachable until the final UL-C publication checkpoint.
Throughout contract work, UL-A, and UL-B, production lowering continues to
return the structured `UsageLinearityAuditUnavailable` cutoff while retaining
the completed EffectAudit result.

No part of this checkpoint authorizes Rust changes or backend publication.

## 2. Reconciled current source

### 2.1 Existing semantic inputs

Current source already provides:

- immutable `EffectAuditedMonoCatProgram` authority from EA-4;
- behavior-only completed coordinates, complete semantic edges, canonical
  components, definition bindings, endpoint authority, and resource records;
- `CallableTopology` with constructions, logical capture paths, direct,
  recursive, closed-indirect and open-indirect calls, iteration records,
  traversal callback invocations, SCCs, and structural occurrence paths;
- `CallableProtocolRequirement` with invocation multiplicity, environment
  consumption, capture-mode requirements, capture lifetime class, escape
  policy, and two named required-capability flags;
- `CallableEntrySignature` with semantic domain/codomain, parameter/result call
  conventions, and effect identity;
- finite `SemanticObject::{Unit,I64,Bool,Callable,Product,Sum}` structure;
- exact OptionMap, finite-carrier VectorMap, and potentially-unbounded Iterate
  control equations from EffectAudit.

These are inputs, not UsageLinearity conclusions.

The current `OwnershipConvention::{Trivial,Borrowed,Consumed,Produced}` attached
to `CallableEntrySignature` is target-independent, pre-representation
call-convention evidence. Its phase position is not proof of semantic
consume/borrow authority: current producers may derive it from semantic shape,
and downstream representation consumes it for ABI planning.

UsageLinearity must not consume this legacy enum directly as semantic proof.
UL-CM-HANDOFF must census every producer and derive separate, explicit
authorities such as:

```text
SemanticParameterUsageMode =
    Trivial | Borrowed | Consumed

SemanticResultUsageMode =
    Trivial | Produced | BorrowedFrom(SemanticArgumentSource)
```

Each derived mode must bind source, builtin, or versioned compiler-generated
semantic authority. A historical/default convention with insufficient
provenance fails closed. Only the reconciled semantic modes may enter UL.
Later LIR/ABI `ParameterOwnership`, `ResultOwnership`, `BorrowedFrom`,
physical `BorrowRoot`, or cleanup authority never substitute for them.

### 2.2 Concrete CM -> UL interface gap

Rust contains `CallableProtocolRequirement`; it does not contain the target's
`CallableUsageContract` or the contract document's
`AuditedCallableUsageContract`.

`CallableMaterialization` currently creates every declared or resolved protocol
requirement with one uniform record:

```text
invocation_multiplicity = Multiple
environment_consumption = Borrowed
capture_mode_requirements = []
capture_lifetime_class = CapturedEnvironment
escape_policy = MayEscape
required_duplicable = false
required_discardable = false
```

That record is canonical and validated as topology authority, but it is not yet
a complete, source-specific callable usage contract. In particular, the
`required_*` field names express requirements and do not by themselves state
whether a protocol permits, prohibits, or merely does not require the
corresponding capability.

Before UL-A may implement callable capability checking, a bounded CM -> UL
interface checkpoint must freeze:

- the exact meaning of both `required_*` booleans or replace them with an
  unambiguous protocol capability bound;
- how source declarations and primitives select invocation multiplicity,
  environment consumption, capture lifetime, and escape policy;
- how open indirect protocols declare conservative admissibility requirements;
- how closed candidate sets compute their conservative protocol meet;
- which facts are pre-UL protocol requirements and which are post-UL audited
  capture-derived results.

If that checkpoint changes canonical callable-topology or protocol-requirement
bytes, it does not mutate any frozen EffectAudited artifact. It must rebuild and
revalidate affected CallableMaterialization authority, reconstruct downstream
EffectAudit over the amended predecessor, compare semantic results where
equivalence is expected, and mint a fresh EffectAudited identity before UL-A.
This is lineage regeneration, not an EffectAudit redesign.

This is a concrete interface correction, not permission to redesign
CallableMaterialization generally. Domain and codomain never substitute for
the missing contract.

### 2.3 Existing physical mechanisms are not semantic authority

Current code contains mature physical machinery including ownership atoms,
cleanup sets, LIR `BorrowRoot`, retain/release instructions, promotions,
representation plans, vector element ownership plans, ownership joins, cleanup
validation, and backend cleanup emission. Those mechanisms prove that later
realization infrastructure exists.

They must not flow backward into this audit. Specifically:

- an RC handle is not semantic duplication;
- a `Release` is not automatically an authorized discard or relevant use;
- a physical `BorrowRoot` is not a semantic root identity;
- machine copyability is not `Duplicable`;
- available drop glue is not `Discardable`;
- a realizable retain is not proof that semantic promotion is permitted.

The bounded search of the recovered Bertram and historical-recovery corpora
found no exact Rust or Markdown implementation named for UsageLinearity,
`CallableUsageContract`, semantic `Duplicable`/`Discardable`, semantic borrow
roots, or `LoopBackedgeUsagePlan`. Historical physical ownership code may be
useful implementation evidence, but no recovered artifact can be treated as a
lost semantic audit ready for restoration.

## 3. Frozen semantic algebra

### 3.1 Capabilities

```rust
pub struct UsageCapability {
    pub duplicable: bool,
    pub discardable: bool,
}
```

The booleans are independent:

| Duplicable | Discardable | Class | Reachable-path requirement |
|---|---|---|---|
| yes | yes | unrestricted | zero or more authorized uses |
| no | yes | affine | zero or one consumption |
| yes | no | relevant | one or more authorized uses |
| no | no | linear | exactly one authorized consumption |

The audit keeps three domains separate:

1. value capability: `Duplicable x Discardable`;
2. semantic action: consume, borrow, promote, duplicate, or discard;
3. dynamic invocation cardinality: once, zero-or-one, zero-or-many, or
   recurrence-governed.

Repeatedly invoking one callable is not necessarily duplicating that callable
or its captures. For example, VectorMap selects one callback binding and may
invoke it once per element. Admissibility follows the protocol, environment
consumption, capture capabilities, and the EffectAudit callback-cardinality
equation—not the number of loop iterations alone.

### 3.2 Finite structural derivation

UL-A must introduce a sealed, versioned
`BuiltinUsageCapabilityRegistryV1`. No such semantic registry exists in current
Rust. Its first profile has exact canonical semantic rules:

| Semantic object | Duplicable | Discardable | Rule identity |
|---|---|---|---|
| Unit | yes | yes | `loom.usage.builtin-v1.unit` |
| I64 | yes | yes | `loom.usage.builtin-v1.i64` |
| Bool | yes | yes | `loom.usage.builtin-v1.bool` |

These entries are language authority, not conclusions drawn from trivial
machine representation. The target core also names `Ordering`, but current
`SemanticObject` does not contain it; UL-A must report missing enabled scalar
authority rather than silently claim full target-scalar coverage.

For the current finite nonrecursive semantic-object profile:

- Unit, I64, and Bool consult `BuiltinUsageCapabilityRegistryV1`;
- Product is duplicable/discardable iff every component is;
- Sum is duplicable/discardable iff every possible alternative is;
- Callable is an explicit boundary governed by its callable usage contract;
- missing, contradictory, cyclic, or unknown authority fails closed.

An empty product is interpreted through current Unit authority where the
semantic-object construction declares that equivalence. An empty coproduct or
`Never` is not current executable `SemanticObject` authority and fails/defer
unless a separately enabled profile supplies it. Neither case uses scalar
leaf-count heuristics. Arena IDs, physical layouts, pointer widths, and
representation fingerprints do not enter capability identity.

Wave 1 freezes only the recursive capability equation interface:

- equation syntax;
- same-group reference identity;
- guarded/positive occurrence rules;
- variance and opaque/callable boundaries;
- monotonicity validation;
- structured rejection outside the supported fragment.

The actual greatest-fixed-point solver for recursive AVS capability is deferred
to W3-LIST-REP. Wave 1 must not claim recursive capability derivation merely
because recursion equations can be encoded.

## 4. Stable usage authority

### 4.1 Identities

Use four domain-separated identities:

```text
UsageOccurrenceCoordinate
SemanticValueLineageIdentity
UsageCapabilityEvidenceIdentity
UsageObligationIdentity
```

`UsageOccurrenceCoordinate` is derived only from EA-4 behavior coordinates,
owner-relative structural paths, canonical definition identity, and semantic
action role. It excludes source spelling, proof/evidence payload bytes,
whole EA-3E records, machine IDs, allocation order, and physical plans.

`SemanticValueOrigin` has a versioned, closed canonical grammar:

```text
DefinitionParameter(definition, parameter_ordinal)
CallResult(call_occurrence, result_ordinal)
StructuralResult(operation_occurrence, result_role)
Capture(construction_occurrence, capture_ordinal)
ConstructorComponent(constructor_occurrence, component_path)
BranchJoinResult(join_occurrence, result_ordinal)
IterateCapture(iterate_occurrence, capture_ordinal)
IterateState(iterate_occurrence, state_ordinal)
IterateResult(iterate_occurrence, result_ordinal)
DuplicatedFrom(source_value, duplicate_occurrence, result_ordinal)
PromotedFrom(source_borrow, promotion_occurrence, result_ordinal)
StaticDeclaration(stable_declaration_key)
```

Every nonstatic variant binds a behavior-only EA-4 coordinate plus typed
owner-relative roles. A semantic action role is never allocated by traversal or
emission order. The V1 role grammar includes at least:

```text
Fanout.Left
Fanout.Right
Call.Argument(i)
Call.Entry
Call.Result(i)
Case.Arm(i)
Constructor.Component(path)
OptionMap.CallbackBinding
OptionMap.CallbackInvocation
VectorMap.CallbackBinding
VectorMap.CallbackInvocation
Iterate.Capture(i)
Iterate.StateTransfer(i)
Iterate.ExitResult(i)
Duplicate.Source
Duplicate.Result(i)
Promotion.SourceBorrow
Promotion.Result(i)
```

Each role has an explicit domain tag and schema version.

`SemanticValueLineageIdentity` binds the exact canonical value origin,
versioned transition/rule role, and predecessor lineage identities. Initial
values have no predecessor. Duplicate results bind the source lineage and
duplicate result role; promotion results bind the source borrow identity,
permission evidence, and promotion result role. Lineage identity contains no
usage obligation, state, transition, or physical ownership identity.

`UsageCapabilityEvidenceIdentity` binds the selected semantic model or finite
structural derivation and complete canonical bytes. A digest match is an index
hint; unequal canonical bytes fail closed.

`UsageObligationIdentity` binds the exact semantic value lineage, capability
evidence, behavior-only creation coordinate, exact authorized-consumer
rule-seed bytes, and an owner-relative obligation ordinal. The lineage commits
to the value origin. Rule seeds contain no obligation, state, transition, or
loop-plan identity. The obligation does not recursively hash snapshot-local
IDs.

### 4.2 Obligation record

An implementation equivalent to the following is required:

```rust
pub struct UsageObligation {
    pub identity: UsageObligationIdentity,
    pub value_lineage: SemanticValueLineageIdentity,
    pub value_origin: SemanticValueOrigin,
    pub capability: UsageCapability,
    pub capability_evidence: UsageCapabilityEvidenceIdentity,
    pub creation: UsageOccurrenceCoordinate,
    pub authorized_consumer_rules: Box<[AuthorizedConsumerRuleSeedIdentity]>,
}

pub struct AuthorizedConsumerRuleSeed {
    pub kind: SemanticConsumerKind,
    pub occurrence: UsageOccurrenceCoordinate,
    pub destination_or_protocol: Option<StableSemanticDestinationIdentity>,
    pub transfer_role: SemanticTransferRole,
    pub rule_schema: UsageRuleSchemaIdentity,
}

pub struct UsageStateRecord {
    pub obligation: UsageObligationIdentity,
    pub region_or_outcome: UsageRegionOrOutcomeIdentity,
    pub state: UsageObligationState,
}

pub struct UsageTransition {
    pub kind: UsageTransitionKind,
    pub event: UsageOccurrenceCoordinate,
    pub source_region: UsageRegionOrOutcomeIdentity,
    pub input_states: Box<[UsageStateRecordIdentity]>,
    pub output_states: Box<[UsageStateRecordIdentity]>,
    pub result_lineages: Box<[SemanticValueLineageIdentity]>,
}
```

The obligation record is immutable authority and contains no path-result state.
Its `value_origin` is redundant readable/reconstructable authority: independent
validation proves that it equals the exact origin committed by
`value_lineage`. Path state is carried by region/outcome-scoped records and
explicit transitions. `UsageObligationState` distinguishes live, transferred,
consumed, discarded-under-authority, and terminally discharged states.
Duplicate and promote are transition kinds, not persistent obligation states.
Branches retain distinct records until an explicit canonical join. No
mutable/path-result state enters `UsageObligationIdentity`.

`UsageTransitionKind` includes at least consume, borrow, duplicate, promote,
transfer, and discard. Duplicate always creates a new semantic value lineage
while retaining the source lineage according to the exact duplication rule.
Promotion always creates a new independently owned semantic value lineage and
records whether its source borrow remains live or ends. Each resulting value
receives a `UsageObligation` exactly when its capability/profile requires one;
an unrestricted duplicated scalar still receives exact value lineage but does
not acquire a fictional linearity obligation. An initial value's obligation
binds its canonical zero-predecessor lineage. A duplicate or promotion result's
obligation binds the exact successor lineage published by that producing
transition.

`UsageStateRecordIdentity` binds the obligation, exact region/outcome,
predecessor-sensitive role, and state. `UsageTransitionIdentity` binds the
typed semantic event plus canonically ordered input/output state identities.
Neither identity uses worklist order or an arena-local record index.

Canonical construction is acyclic:

```text
behavior occurrence + SemanticValueOrigin
    -> SemanticValueLineageIdentity
    -> UsageCapabilityEvidenceIdentity
    -> AuthorizedConsumerRuleSeedIdentity
       (contains no UsageObligationIdentity)
    -> UsageObligationIdentity
    -> UsageStateRecordIdentity
    -> UsageTransitionIdentity
    -> LoopBackedgeUsagePlanIdentity
```

Actual discharge/transfer records may name the obligation only after obligation
identity construction. No upstream field may embed an obligation, state,
transition, or loop-plan identity. Authorization binds the exact consumer
occurrence, destination/protocol where applicable, transfer role, and rule
schema. A generic `Call`, `Return`, or compiler-inserted sink is not sufficient
consumer authority.

All normal and recoverable reachable terminals must discharge relevant and
linear obligations according to their contracts. Terminal interpretation is
exact:

| Terminal authority | Usage meaning |
|---|---|
| `ProvenUnreachable` | no dynamic execution and no obligation on that edge |
| `ProcessFatal` | executed terminal cut; not a consumer; no recoverable cleanup/discharge promise |
| proven divergence or recurrence | not path elimination and not discharge; every finite transition/backedge remains valid |
| normal return | ordinary exact discharge/transfer rules |
| recoverable failure | ordinary exact failure-path discharge rules |
| `Unknown` / `MayExecute` | conservative reachable analysis |

UsageLinearity consumes only sealed EffectAudit terminal authority. It never
fabricates unreachability, fatality, or divergence, and none of those labels is
an implicit disposal operation for a relevant or linear value.

## 5. Borrow roots and promotion

### 5.1 Semantic borrow record

```text
BorrowRootExpr =
    Concrete(SemanticBorrowRootId)
  | Static(StableDeclarationKey)
  | Phi(ordered predecessor -> BorrowRootExpr)
```

Every semantic borrow records:

- ultimate lifetime-owning root expression;
- exact semantic projection path;
- borrow region identity;
- predecessor alternatives at joins;
- promotion state.

`SemanticBorrowRootId` is a stable domain-separated identity derived from the
root's canonical `SemanticValueOrigin`, root-creation action role, semantic
region, and complete canonical bytes. It is not an arena ID and is never made
stable by hashing a process-local index.

Nested projection extends the path and preserves the ultimate root. It never
substitutes an unboxed intermediate field, tuple, sum payload, or vector element
for the lifetime owner.

A differing-root join must preserve an ordered `Phi`, promote to an independent
owned result, remain branch-scoped, or fail. Selecting one predecessor root is
invalid. The order is the canonical predecessor/arm order already fixed by the
effect-audited structure, not arena or hash-map order.

### 5.2 Two-phase promotion

UsageLinearity may emit:

```text
PromotionRequirement {
    source_borrow;
    escape_site;
    permission_evidence: PromotionPermissionEvidenceIdentity;
    required_result_capability;
}
```

The evidence identity binds the exact semantic rule, source capability
authority, escape rule, and canonical proof bytes. A cached Boolean conclusion
may accompany it but cannot replace it. This record proves only that promotion
is semantically permitted and required. After target signing, representation
and ownership planning must independently prove that the selected
representation realizes it. If no retain/copy/promotion mechanism is legal,
physical planning fails. Existing RC support cannot be used to prove semantic
permission.

`SemanticBorrowRootId` and LIR `BorrowRoot` remain distinct domains. The latter
may be derived from the former but never vice versa.

## 6. Calls, callables, captures, and dictionaries

Each callable construction receives an audited result equivalent to:

```rust
pub struct ProtocolCapabilityGuarantee {
    pub guarantees_duplicable: bool,
    pub guarantees_discardable: bool,
}

pub struct CallableConstructionCaptureContract {
    pub construction: StableCallableConstructionIdentity,
    pub logical_capture_paths: Box<[StableLogicalCapturePathIdentity]>,
    pub capture_modes: Box<[CaptureModeRequirement]>,
    pub contract_identity: StableConstructionCaptureContractIdentity,
}

pub struct AuditedCallableUsageContract {
    pub protocol: CallableProtocolId,
    pub protocol_requirement_identity: StableProtocolUsageRequirementIdentity,
    pub construction_capture_contract: StableConstructionCaptureContractIdentity,
    pub candidate_intrinsic_capability: UsageCapability,
    pub protocol_exposed_capability: ProtocolCapabilityGuarantee,
    pub invocation_multiplicity: InvocationMultiplicity,
    pub environment_consumption: EnvironmentConsumption,
    pub capture_capabilities: Box<[UsageCapability]>,
    pub capture_lifetime_class: CaptureLifetimeClass,
    pub escape_policy: CallableEscapePolicy,
    pub protocol_conformance: CallableProtocolConformanceIdentity,
    pub usage_identity: StableCallableUsageIdentity,
}
```

The three relevant authorities are distinct:

```text
CandidateIntrinsicCapability
    what the exact callable and its captures actually support

ProtocolCapabilityGuarantee
    what every client through the protocol may assume

ProtocolExposedCapability
    exactly the protocol guarantee, never a candidate-only strengthening
```

An audited candidate must satisfy every protocol guarantee. A candidate may be
intrinsically more capable than the protocol, but a value exposed through that
protocol may not advertise or rely on the stronger capability. Thus
`guarantees_duplicable == false` means “not guaranteed to clients,” not
“duplication is prohibited.” The current `required_*` fields must be renamed or
given precisely these guarantee semantics by UL-CM-HANDOFF.

The authority graph is acyclic:

```text
PRE-UL

source / builtin / generated semantic protocol authority
    -> CallableProtocolRequirement

closed candidate protocol set
    -> meet of candidates' PRE-UL requirements/guarantees
    -> ProtocolCapabilityGuarantee

POST-UL

construction-local capture contract + callable behavior
    -> CandidateIntrinsicCapability
    -> candidate-satisfies-protocol proof

optional audited closed-set report
    -> meet of audited intrinsic capabilities
    -> never retroactively defines or strengthens the predecessor protocol
```

The roadmap's pre-UL “candidate usage capabilities” are interpreted as the
candidate protocols' source/builtin/generated conservative guarantees available
at CM, not the capture-derived intrinsic result produced by UL. If that
interpretation cannot be sustained during producer census, UL-CM-HANDOFF must
request a bounded roadmap clarification rather than creating a phase cycle.

V1 freezes field-specific post-UL satisfaction and pre-UL closed-set
combination:

| Field | Audited candidate satisfies protocol when | Pre-UL closed-set protocol meet |
|---|---|---|
| Duplicable | guarantee false, or candidate intrinsic true | conjunction of candidate pre-UL guarantees |
| Discardable | guarantee false, or candidate intrinsic true | conjunction of candidate pre-UL guarantees |
| InvocationMultiplicity | audited candidate maximum is at least protocol maximum under AtMostOnce < Multiple | meet of pre-UL candidate requirements: AtMostOnce if any is AtMostOnce, otherwise Multiple |
| EnvironmentConsumption | exact reconciled semantic-mode equality in V1 | all pre-UL requirements equal, otherwise no common protocol |
| CaptureLifetimeClass | exact audited equality in V1 | all pre-UL requirements equal, otherwise no common protocol |
| CallableEscapePolicy | audited candidate permission is at least protocol permission under CallBound < MayEscape | meet of pre-UL requirements: CallBound if any is CallBound, otherwise MayEscape |

These are semantic orders. No Boolean rule is mechanically reused for another
field. A future relaxation requires a separately evidenced adapter rule.
Candidate ordering uses canonical definition identity.

CM/UL-CM-HANDOFF owns protocol-level guarantees and
invocation/environment/lifetime/escape requirements. UsageLinearity owns actual
capture-derived intrinsic capability and the proof that the candidate satisfies
those guarantees. Exact logical capture paths and capture modes are
construction-local authority; they do not enter protocol compatibility and may
differ in arity between two constructions implementing the same protocol.
UsageLinearity uses them to derive each candidate's intrinsic capability.

UL-CM-HANDOFF must also freeze a cross-field well-formedness table rather than
accept the Cartesian product of individually valid fields. It must resolve at
least no-capture lifetime versus actual captures, logical-capture/mode arity,
multiple invocation with consumed environment, guaranteed duplicability with a
nonduplicable by-value capture, and escape with borrowed captures requiring
promotion.

Open indirect sites additionally require sealed authority equivalent to:

```rust
pub struct CallableAdmissionRecord {
    pub protocol: CallableProtocolId,
    pub requirement: StableProtocolUsageRequirementIdentity,
    pub admitted_callable: StableCallableConstructionIdentity,
    pub audited_usage: StableCallableUsageIdentity,
    pub satisfaction_proof: CallableProtocolConformanceIdentity,
    pub producer: StableAdmissionProducerIdentity,
    pub admission_site: UsageOccurrenceCoordinate,
}

pub struct RuntimeCallableAdmissionPolicyAuthority {
    pub protocol: CallableProtocolId,
    pub exact_requirement: StableProtocolUsageRequirementIdentity,
    pub only_admission_mechanism: StableAdmissionProducerIdentity,
    pub universal_validation_rule: StableAdmissionRuleIdentity,
    pub policy_identity: StableRuntimeAdmissionPolicyIdentity,
}
```

One `CallableAdmissionRecord` proves one concrete event; it does not prove all
future runtime admissions. A genuinely open protocol requires the universal
policy authority proving that the only admission mechanism validates every
candidate. Current production has neither a general record producer nor that
policy authority. Genuinely open runtime callable admission therefore fails
closed in the first UL profile.

Call arguments are validated as one atomic vector. One obligation cannot be
consumed in one slot and borrowed or consumed again in another slot. Multiple
results borrowed from the same source retain the same semantic root and region;
the audit must not synthesize nonaliasing roots.

Call entry is one semantic transaction:

```text
before preflight
    caller-consumed obligations remain live

preflight
    validate all slots, roots, aliases, protocol requirements, and outcomes
    publish no borrow and transfer no obligation

atomic commit
    transfer all consumed obligations together
    publish all borrowed observations together
    expose no partial call-entry state

after commit
    caller cannot reclaim transferred obligations
    callee's exact contract governs discharge on normal and recoverable outcomes
```

Static roots outlive ordinary lexical regions but remain typed semantic
authority. A static designation cannot be inferred from a raw address.

Dictionary method projection is a callable projection and initially borrows its
environment. Escape requires a `PromotionRequirement`. The current dynamic
dictionary reachability firewall remains: source-reachable allocation,
publication, lifecycle, or method escape fails until the full execution
contract is present.

## 7. Branches, pattern transfer, failure, and joins

The audit operates over the ordered control/effect structure already sealed by
EffectAudit. It does not rediscover evaluation order.

Every branch/case arm has a scoped obligation environment. Consuming pattern
elimination performs one arm-entry semantic transaction:

```text
before commit: parent live; no child ownership published
success: parent consumed; complete active child set live
pre-commit failure: parent live; no child ownership published
```

There is no recoverable edge inside the commit. Borrowing elimination leaves
the parent obligation live and creates rooted projections.

At joins, the audit compares capability, obligation state, root alternatives,
promotion requirements, and region scope across every reachable predecessor.
Normal and recoverable failure paths are both authoritative. Missing paths,
partial transfer, implicit discard, and path-order-dependent identity fail
closed.

## 8. OptionMap, VectorMap, and Iterate

UsageLinearity consumes the exact EA-4 behavior authority:

- OptionMap has zero-or-one callback invocation selected by the active arm;
- VectorMap has a finite carrier traversal, one selected callback binding,
  allocation and callback failure paths, and callback cardinality from the
  completed control equation;
- Iterate is a potentially unbounded state recurrence with exact capture,
  state, result, exit, continuation, and recurrence-backedge authority.

The pass must not flatten these into a generic call count.

Traversal callback usage has three independent authorities:

```text
TraversalCallbackArgumentMode
    how the traversal operation acquires the callback value once
    Borrowed | Consumed

EnvironmentConsumption
    how one callback invocation treats its environment

CallbackCardinality
    zero-or-one, finite zero-or-many, or recurrence-governed invocation count
```

`TraversalCallbackArgumentMode` comes from the exact primitive/local usage-rule
registry; it is not inferred from invocation count, representation, or LIR.
On OptionMap None and VectorMap allocation failure, callback invocation count is
zero, but the acquisition rule still determines whether the caller retains the
callback or whether the traversal must dispose/transfer the acquired
obligation. EffectAudit's statement that one selected binding is reused creates
no extra operational selection record; it does not erase UsageLinearity
requirements for repeated invocations.

In V1, a traversal that may invoke one selected binding multiple times is
incompatible with `EnvironmentConsumption::Consumed` unless an explicit
semantic regeneration/duplication rule supplies a fresh valid environment for
each invocation. The default is structured rejection.

For each Iterate occurrence it freezes one target-independent plan:

```rust
pub struct LoopBackedgeUsagePlan {
    pub occurrence: UsageOccurrenceCoordinate,
    pub current_obligations: Box<[UsageObligationIdentity]>,
    pub next_obligations: Box<[UsageObligationIdentity]>,
    pub borrows: Box<[SemanticBorrowTransition]>,
    pub promotions: Box<[PromotionRequirement]>,
    pub transfers: Box<[UsageObligationTransfer]>,
    pub required_discharges: Box<[UsageObligationIdentity]>,
    pub plan_identity: StableLoopBackedgeUsagePlanIdentity,
}
```

`current_obligations` and `next_obligations` are finite static recurrence
slots/schemas. Dynamic iteration count never enters canonical identity and no
new stable obligation ID is minted per runtime iteration. A backedge replaces
the dynamic instance occupying a slot atomically; reusing one static slot
identity never means old and new dynamic owners are simultaneously live. UL-B
must freeze the exact typed current/next slot grammar.

Preparation validates every next argument while current obligations remain
live. Commit is parallel, atomic, and non-fallible. The success state observes
only the next obligations; no old/new double owner and no ownerless managed
value may exist. Recoverable preparation failure retains the current iteration
state and follows its exact cleanup/discharge path.

The plan is not a `LoopBackedgeOwnershipPlan`. It contains no retain, release,
stack slot, heap placement, component offset, ABI, or target identity.

Recursive callable usage equations are a Wave-1 responsibility. They are solved
as finite equations over EA-4 completed components without unfolding the
runtime recursion. Open dependencies remain explicit and conservative.

Without a separately sealed termination/liveness certificate, Wave 1 proves
safety of every finite transition, exact obligations on every normal and
recoverable-failure exit, and a valid recurrence invariant. Divergence is not
discharge, but the finite solver does not claim eventual-consumption liveness
for an uncertified infinite execution.

## 9. Exhaustive local rule registry

The implementation must define an explicit disposition for every current
`MonoCatNode` variant and compile-time fail when a new variant lacks one. No
wildcard or default rule is permitted.

Required categories include:

- structural propagation: Identity, Compose, Fanout, Fst, Snd, Unit, Inl, Inr;
- region-sensitive control: Case, Select, If;
- declared semantic operation: Primitive, Constant;
- callable construction/invocation: Curry, Uncurry, Eval, ApplyStatic, Fix,
  CurrentClosure, TailRec;
- recurrence: Iterate;
- rooted projection: CaptureAccess;
- transparent but checked annotation: Metadata;
- phase error after evidence erasure: EvidenceOperation;
- phase error as physical ownership operations: Drop and RcInc.

The V1 registry freezes at least these high-risk rules:

| Node | Required usage rule |
|---|---|
| Identity | transfer the exact input state to the output without duplication or discharge |
| Compose | apply inner then outer as an ordered state transformation; the intermediate state is explicit |
| Constant / Unit | ignoring an incoming obligation requires exact authorized discard authority |
| Fanout | analyze left and right uses separately; two borrows are not automatically duplication; two consuming uses require Duplicable authority or separate obligations |
| Fst / Snd | structural projection identity only; an exact upstream `EliminationUsageContext` selects borrowing or consuming semantics. Borrowing keeps the parent live. Consuming transfers the selected component and requires authorized disposition of every abandoned sibling. Missing context for managed/nontrivial projection rejects; mode is never inferred from representation or LIR |
| Inl / Inr | transfer only the active constructor content; create no obligation for the inactive alternative |
| Case / Select / If | evaluate the selector according to EffectAudit order, retain branch-local states, and join every reachable predecessor canonically |
| Primitive | consume the exact versioned primitive usage rule; missing primitive authority rejects |
| Curry | apply each topology capture mode exactly: by-value capture transfers an obligation, borrowed capture creates a rooted observation |
| Uncurry | preserve the underlying callable protocol and validate the changed application structure; invent no capability |
| Eval / ApplyStatic | use the atomic call-entry transaction and exact callable/callee contract |
| Fix / TailRec | enter the finite recursive usage equation; do not unfold runtime recursion |
| CurrentClosure | refer to the current callable obligation under its recursive equation; invent no self-retain, self-copy, or static root |
| Iterate | separate invariant captures from evolving state and require the complete backedge usage plan |
| CaptureAccess | produce the exact rooted semantic projection and preserve the ultimate root |
| Metadata | validate and traverse the target transparently; metadata cannot suppress or create a rule |
| EvidenceOperation | reject as phase-inappropriate after evidence erasure |
| Drop / RcInc | reject as downstream physical operations, never semantic proof |

Every remaining structural node has its own named versioned rule-schema
identity. No executable node inherits an implicit unrestricted, borrowed,
consumed, or discardable default.

Metadata may not hide a child. Drop/RcInc may exist in historical or physical
fixtures, but they cannot enter the semantic audit as proof of discharge or
duplication.

## 10. Independent reconstruction and atomic publication

Implementation is split into:

```text
UL-CM-HANDOFF: exact callable protocol requirements and construction
UL-A: capability, callable-interface, and local-rule authority
UL-B: path-sensitive obligations, roots, calls, joins, and loop plans
UL-C: independent reconstruction, canonical publication, and pipeline handoff
```

The frozen docs-only UL-CM-HANDOFF proposal and its bounded review package are:

- `docs/compiler/USAGE_LINEARITY_CM_HANDOFF_CONTRACT.md`;
- `docs/audits/USAGE_LINEARITY_CM_HANDOFF_REVIEW_INPUT.md`.

They do not authorize implementation or change the current production cutoff.

UL-A and UL-B publish no `UsageAuditedMonoCatProgram`. A bounded owning session
retains all provisional arenas and indexes. Every stored derived index is
independently reconstructed before publication.

UL-C must bind:

- the exact EffectAudited program identity and complete canonical bytes;
- capability evidence and finite structural derivations;
- every semantic value lineage and each obligation's exact lineage binding;
- callable audited contracts;
- all path-sensitive obligation transitions;
- borrow roots and promotion requirements;
- all loop-backedge usage plans;
- terminal discharge results;
- exact semantic usage profile and rule-schema versions;
- one domain-separated `UsageAuditEvidenceManifestIdentity`;
- one domain-separated `UsageAuditedProgramIdentity` binding the exact
  EffectAudited behavior authority and exact usage evidence manifest.

The evidence and program identities remain separate:

```text
same EffectAudited behavior
+ different valid usage evidence bytes
    -> unchanged EffectAudit behavior identity
    -> different UsageAuditEvidenceManifestIdentity
    -> different UsageAuditedProgramIdentity
```

The usage manifest may reference the predecessor's stable EffectAudit identities
but must not wholesale serialize EA-3E endpoint coordinates, EA-4 claim origins,
or endpoint proof payloads into usage occurrence identity.

Digest equality is insufficient when canonical bytes differ. Stable ordering
uses semantic domain, behavior coordinate, owner-relative path, and ordinal—
never arena ID or hash-map iteration.

All failure paths destroy the owning session without changing the previously
published compilation result. No partial usage authority can escape.

## 11. Exact resource and lifecycle bounds

Every counter uses checked arithmetic and fails before exceeding its exact
limit. The same limits apply during construction and independent
reconstruction unless a smaller checkpoint-specific bound is stated.

Budget policy/version, actual counters, peak work, and failure-stage accounting
are retained in a `UsageAuditReadinessReport`. They determine whether
compilation succeeds and support independent diagnostics, but they do not enter
`UsageAuditEvidenceManifestIdentity` or `UsageAuditedProgramIdentity`.
Changing an implementation from 17,000 to 12,000 reconstruction steps without
changing semantic evidence leaves every successful semantic identity unchanged.

| Resource | V1 maximum |
|---|---:|
| capability records | 1,048,576 |
| capability canonical bytes | 67,108,864 |
| usage occurrences | 4,194,304 |
| obligations | 4,194,304 |
| path-state records | 16,777,216 |
| usage transitions | 16,777,216 |
| semantic borrow roots | 4,194,304 |
| total Phi alternatives | 16,777,216 |
| total projection-path bytes | 67,108,864 |
| promotion requirements | 4,194,304 |
| callable usage records | 1,048,576 |
| call-argument validation work | 16,777,216 |
| branch/join work | 16,777,216 |
| recursive equation vertices | 1,048,576 |
| recursive equation edges | 8,388,608 |
| recursive equation work | 67,108,864 |
| loop plans | 1,048,576 |
| loop transfers | 16,777,216 |
| total canonical bytes | 268,435,456 |
| independent reconstruction work | 67,108,864 |
| aggregate UL work | 268,435,456 |

UL-CM-HANDOFF, UL-A, UL-B, and UL-C each define named resource counters and
failure stages for the resources they own. Aggregate accounting is
nonduplicating: one charged operation contributes once to the whole-UL total
even when a stage-local counter also classifies it.

Tests cover zero, one-below, exact limit, and one-over for every dimension;
checked aggregate overflow; injected failure before and after every publication
boundary; and unchanged predecessor authority after failure. Owning sessions,
partially built equations, Phi trees, obligation/state graphs, and canonical
buffers use iterative or otherwise bounded-stack destruction. Each checkpoint
includes a 512 KiB-success fixture and a late-failure fixture of the same scale
to prove bounded-stack cleanup and atomic nonpublication.

## 12. Required structured rejections

At minimum reject:

- unknown or contradictory capability evidence;
- missing enabled builtin scalar capability authority;
- unsupported empty coproduct/Never authority;
- duplicate affine/linear consumption;
- abandoned relevant/linear obligation;
- unauthorized semantic duplicate or discard;
- physical RC action offered as semantic evidence;
- use after consume;
- consume/borrow aliasing in one call;
- borrow escaping its ultimate root;
- wrong or truncated semantic projection path;
- differing-root join without Phi, promotion, scoping, or rejection;
- promotion required but semantically forbidden;
- duplicate or promotion without exact successor value lineage;
- successor obligation with the correct origin but the wrong value lineage;
- duplicate or promotion with the correct result lineage but an obligation
  bound to another lineage;
- lineage substitution under equal capability and origin-shaped data;
- duplicate/promote represented only as a persistent obligation-state label;
- pre-UL protocol guarantee derived from post-UL intrinsic capability;
- protocol guarantee not satisfied by candidate intrinsic capability;
- legacy `OwnershipConvention` accepted without reconciled semantic-mode
  provenance;
- heterogeneous closed candidates without the V1 field-specific common
  protocol;
- construction capture path/mode mismatch;
- construction-local capture modes included in protocol compatibility;
- cross-field callable contract inconsistency;
- incomplete closed candidate set or unadmitted open candidate;
- one concrete admission record offered as universal open-admission policy;
- missing traversal callback acquisition mode;
- repeated consumed-environment callback without explicit regeneration rule;
- managed/nontrivial Fst/Snd without `EliminationUsageContext`;
- dynamic dictionary lifecycle reachability without its contract;
- incomplete branch or recoverable-failure obligation state;
- path state stored in immutable obligation identity;
- fake terminal sink or fabricated unreachability;
- fatality or divergence used as semantic discharge;
- partial arm-entry ownership transfer;
- incomplete, nonparallel, or identity-unstable loop transfer;
- per-runtime-iteration stable identity generation;
- recursive identity dependency through consumer rules, obligations, states,
  transitions, or loop plans;
- actual compiler work counters included in semantic/evidence identity;
- recursive equation outside the frozen guarded/monotone interface;
- surviving EvidenceOperation, Drop, or RcInc;
- missing local rule for any MonoCat node;
- resource-budget overflow;
- digest collision with unequal canonical bytes.

## 13. Crucibles and exit gates

Positive crucibles cover:

- all four capability classes;
- finite products, coproducts, empty structure, and callable fields;
- captured closures whose captures restrict protocol capability;
- repeated callable invocation without callable duplication;
- closed and explicitly conservative open indirect protocols;
- same-root and differing-root joins;
- transitive nested projections;
- OptionMap none/some paths;
- OptionMap none with borrowed and consumed callback acquisition;
- VectorMap allocation failure, callback failure, and repeated invocation;
- VectorMap repeated borrowed-environment invocation and rejection of
  unregenerated consumed-environment invocation;
- Iterate loop rotation and recoverable preparation failure;
- relevant/linear returns and callee transfers;
- static-root borrows;
- stable identity under arena/allocation-order changes.

Negative crucibles cover every rejection in section 12 plus tampering with
capability, direct dependency, obligation lineage, obligation transition,
borrow-root, loop-plan, terminal-discharge, and derived-index authority.

The contract checkpoint exits when:

- this source reconciliation and adversarial review input are complete;
- every current source mechanism is classified as semantic input, future
  semantic output, or downstream physical realization;
- the CM -> UL protocol gap is explicit;
- the conformance matrix distinguishes implemented physical mechanisms from
  the currently unreachable canonical transition;
- documentation validation passes;
- no Rust source changes exist.

The implementation milestone exits only after UL-C publishes a sealed
`UsageAuditedMonoCatProgram`, the production `UsageLinearityAuditUnavailable`
cutoff is replaced by the real consuming transition, later phases consume only
that proof, and the full compiler matrix remains green.

## 14. Explicit exclusions

This contract does not implement or redesign:

- EffectAudit;
- target signing;
- certified optimization;
- representation classification;
- physical ownership planning;
- LIR ownership validation;
- backend cleanup emission;
- recursive AVS representation or the W3 greatest-fixed-point solver;
- dictionary runtime lifecycle;
- new surface syntax;
- MasterGraph or Lean import;
- MAE, SRE, or LoomLab.
