# UsageLinearityAudit: Source Reconciliation and Implementation Contract

Status: frozen Wave 1 contract checkpoint; no Rust implementation is claimed.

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

For the current finite nonrecursive semantic-object profile:

- Unit, I64, and Bool use their registered semantic capability authority;
- Product is duplicable/discardable iff every component is;
- Sum is duplicable/discardable iff every possible alternative is;
- Callable is an explicit boundary governed by its callable usage contract;
- missing, contradictory, cyclic, or unknown authority fails closed.

Empty products and zero-component structural forms use their semantic identity,
not scalar leaf-count heuristics. Arena IDs, physical layouts, pointer widths,
and representation fingerprints do not enter capability identity.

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

Use three domain-separated identities:

```text
UsageOccurrenceCoordinate
UsageCapabilityEvidenceIdentity
UsageObligationIdentity
```

`UsageOccurrenceCoordinate` is derived only from EA-4 behavior coordinates,
owner-relative structural paths, canonical definition identity, and semantic
action ordinal. It excludes source spelling, proof/evidence payload bytes,
whole EA-3E records, machine IDs, allocation order, and physical plans.

`UsageCapabilityEvidenceIdentity` binds the selected semantic model or finite
structural derivation and complete canonical bytes. A digest match is an index
hint; unequal canonical bytes fail closed.

`UsageObligationIdentity` binds the value origin, capability evidence,
behavior-only creation coordinate, and an owner-relative obligation ordinal.
It does not recursively hash snapshot-local IDs.

### 4.2 Obligation record

An implementation equivalent to the following is required:

```rust
pub struct UsageObligation {
    pub identity: UsageObligationIdentity,
    pub value_origin: SemanticValueOrigin,
    pub capability: UsageCapability,
    pub capability_evidence: UsageCapabilityEvidenceIdentity,
    pub creation: UsageOccurrenceCoordinate,
    pub authorized_consumers: Box<[SemanticConsumerKind]>,
    pub state: UsageObligationState,
}
```

Obligation state is path-sensitive. It must distinguish live, transferred,
consumed, promoted, duplicated-under-authority, discarded-under-authority, and
terminally discharged states. A compiler-inserted sink is never a consumer.

All normal and recoverable reachable terminals must discharge relevant and
linear obligations according to their contracts. EffectAudit's exact witnessed
fatal, divergence, or proven-unreachable authority may remove a dynamic path;
`Unknown` and `MayExecute` remain conservative. UsageLinearity never fabricates
unreachability or uses nonreturning behavior as an implicit disposal operation.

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
    semantic_permission;
    required_result_capability;
}
```

This proves only that promotion is semantically permitted and required. After
target signing, representation and ownership planning must independently prove
that the selected representation realizes it. If no retain/copy/promotion
mechanism is legal, physical planning fails. Existing RC support cannot be used
to prove semantic permission.

`SemanticBorrowRootId` and LIR `BorrowRoot` remain distinct domains. The latter
may be derived from the former but never vice versa.

## 6. Calls, callables, captures, and dictionaries

Each callable construction receives an audited result equivalent to:

```rust
pub struct AuditedCallableUsageContract {
    pub protocol: CallableProtocolId,
    pub invocation_cardinality: AuditedInvocationCardinality,
    pub environment_consumption: EnvironmentConsumption,
    pub capture_capabilities: Box<[UsageCapability]>,
    pub effective_capability: UsageCapability,
    pub escape_policy: CallableEscapePolicy,
    pub usage_identity: StableCallableUsageIdentity,
}
```

Capture-derived capability may only restrict the protocol contract. It may not
make a value more permissive. Closed indirect candidate sets use the
conservative meet of exact candidates. Open indirect sites require an explicit
conservative protocol and runtime admission compatibility; missing open
authority fails closed.

Call arguments are validated as one atomic vector. One obligation cannot be
consumed in one slot and borrowed or consumed again in another slot. Multiple
results borrowed from the same source retain the same semantic root and region;
the audit must not synthesize nonaliasing roots.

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

For each Iterate occurrence it freezes one target-independent plan:

```rust
pub struct LoopBackedgeUsagePlan {
    pub occurrence: UsageOccurrenceCoordinate,
    pub current_obligations: Box<[UsageObligationIdentity]>,
    pub next_obligations: Box<[UsageObligationIdentity]>,
    pub borrows: Box<[SemanticBorrowTransition]>,
    pub promotions: Box<[PromotionRequirement]>,
    pub transfers: Box<[SemanticOwnershipTransfer]>,
    pub required_discharges: Box<[UsageObligationIdentity]>,
    pub plan_identity: StableLoopBackedgeUsagePlanIdentity,
}
```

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

UL-A and UL-B publish no `UsageAuditedMonoCatProgram`. A bounded owning session
retains all provisional arenas and indexes. Every stored derived index is
independently reconstructed before publication.

UL-C must bind:

- the exact EffectAudited program identity and complete canonical bytes;
- capability evidence and finite structural derivations;
- callable audited contracts;
- all path-sensitive obligation transitions;
- borrow roots and promotion requirements;
- all loop-backedge usage plans;
- terminal discharge results;
- resource-budget usage;
- one domain-separated UsageAudited program identity.

Digest equality is insufficient when canonical bytes differ. Stable ordering
uses semantic domain, behavior coordinate, owner-relative path, and ordinal—
never arena ID or hash-map iteration.

All failure paths destroy the owning session without changing the previously
published compilation result. No partial usage authority can escape.

## 11. Required structured rejections

At minimum reject:

- unknown or contradictory capability evidence;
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
- capture capability more permissive than protocol;
- incomplete closed candidate set or unadmitted open candidate;
- dynamic dictionary lifecycle reachability without its contract;
- incomplete branch or recoverable-failure obligation state;
- fake terminal sink or fabricated unreachability;
- partial arm-entry ownership transfer;
- incomplete, nonparallel, or identity-unstable loop transfer;
- recursive equation outside the frozen guarded/monotone interface;
- surviving EvidenceOperation, Drop, or RcInc;
- missing local rule for any MonoCat node;
- resource-budget overflow;
- digest collision with unequal canonical bytes.

## 12. Crucibles and exit gates

Positive crucibles cover:

- all four capability classes;
- finite products, coproducts, empty structure, and callable fields;
- captured closures whose captures restrict protocol capability;
- repeated callable invocation without callable duplication;
- closed and explicitly conservative open indirect protocols;
- same-root and differing-root joins;
- transitive nested projections;
- OptionMap none/some paths;
- VectorMap allocation failure, callback failure, and repeated invocation;
- Iterate loop rotation and recoverable preparation failure;
- relevant/linear returns and callee transfers;
- static-root borrows;
- stable identity under arena/allocation-order changes.

Negative crucibles cover every rejection in section 11 plus tampering with
capability, direct dependency, obligation transition, borrow-root, loop-plan,
terminal-discharge, and derived-index authority.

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

## 13. Explicit exclusions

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
