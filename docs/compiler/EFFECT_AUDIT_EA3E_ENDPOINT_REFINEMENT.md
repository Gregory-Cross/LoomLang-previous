# EA-3E Endpoint Reachability and Nonreturning Refinement

Status: frozen implementation contract; production implementation not started

Authority base: `loom-v0.3.2-ea3d` / `5da7b36ff82179f54d46bf8055b7f70155f7a8ef`

Normative upstream contract: `docs/compiler/EFFECT_AUDIT_EA3D_CONTROL_RESOLUTION.md`

Normative upstream audit: `docs/audits/EFFECT_AUDIT_EA3D_C.md`

## 1. Purpose and boundary

EA-3E is the target-independent semantic pass that may remove operational
regions only after proving that they are unreachable or that an executed
prefix cannot continue. It consumes exactly one `Ea3dReadyOperationalProgram`
and, after the three bounded implementation slices in Section 17, may publish
exactly one crate-private `Ea3eReadyOperationalProgram`.

EA-3E owns:

- a versioned endpoint-semantics profile;
- current-artifact endpoint witnesses;
- occurrence-sensitive reachability and continuation records;
- proof-backed sequence and region refinement;
- endpoint-aware operational projections and may-failure indexes;
- complete reconstruction of explicit operational-bound uses;
- applicability, but not discharge, of pending obligations;
- independent readiness reconstruction and atomic provisional publication.

EA-3E does not introduce a language endpoint, prove termination or divergence,
rebuild callable/control authority, discharge an operational bound, mint final
summary identity, publish `EffectAuditedMonoCatProgram`, or enter a physical
compiler phase.

The words MUST, MUST NOT, REQUIRED, and MAY in this document are normative.

## 2. Reconciled current-source authority

The source at the authority commit has been inspected before this contract was
written. The result is deliberately conservative.

| Mechanism | Current source fact | EA-3E classification |
|---|---|---|
| Semantic value spaces | `SemanticObject` contains `Unit`, `I64`, `Bool`, `Callable`, `Product`, and `Sum`; it has no `Never` or certified empty carrier. | No current semantic endpoint authority. |
| MonoCat operations | `MonoCatNode` has no fatal, trap, unreachable, divergence, or endpoint variant. | No current semantic endpoint authority. |
| Semantic primitives | `PrimitiveId` contains checked/wrapping/saturating integer operations, Boolean operations, `OptionMap`, and `VectorMap`; it has no panic or trap primitive. | No current semantic endpoint authority. |
| Legacy panic/print spellings | Binding and categorical elaboration still recognize `Intrinsic::Panic`/`Print`, but monomorphization requires `PrimitiveId::from_source_name` and rejects those names. | Legacy/unreachable source, not a producer. |
| Static evidence | `CatEvidenceOperation` is rejected or rewritten before semantic signing and callable materialization. No retained proposition/decision object proves branch emptiness at EA-3. | No current witness producer. |
| `Totality` | The authority is `ProvenTotal`, `StatusPartial`, `GeneralRecursive`, or `Unknown`. | Summary information only; none is a positive endpoint witness. |
| Recoverable failures | `OrderedFailureExpr` records recoverable status failures. | Recoverable partiality is not unconditional noncontinuation. |
| Protocol bounds | Bounds constrain operational summaries and can remain open or equation-dependent. | Not endpoint evidence in profile V1. |
| EA-3D expression arena | `ResolvedOperationalExprNode` is `Local`, `Seq`, `Choice`, `Invocation`, `RecursiveMemberInvocation`, or `Control`. | Immutable base topology for refinement; no endpoint node. |
| EA-3D control equations | Current equations are `OptionMap`, `VectorMap`, and `Iterate`. | Immutable base control authority; no endpoint producer. |
| Vector callback nonreturn record | `ResolvedVectorCallbackNonreturn` stores local rollback/publication observations and currently stores `None` for both. | Typed local outcome continuation only; not proof that a callback or traversal necessarily nonreturns. |
| Iterate | Iterate projects `GeneralRecursive` unless the step is `Unknown`; its left result exits and right result recurs. | No divergence or noncontinuation proof. |
| LIR terminals | LIR has `Return`, `Trap`, `AbortInvalidSumTag`, and `Unreachable`; ownership validation assigns physical cleanup/fatal policies. | Downstream physical authority; forbidden as EA-3E evidence. |
| Native/runtime/interpreter failures | Native trap status, runtime corrupted-tag abort evidence, interpreter exhaustion, and backend defensive terminals exist. | Downstream physical/runtime authority; forbidden as EA-3E evidence. |

### 2.1 Frozen V1 conclusion

The EA-3E V1 production positive endpoint-witness set is empty.

Consequently:

1. once EA-3E is implemented, every current production program receives
   conservative no-pruning refinement;
2. the production pass still validates, reconstructs, and publishes its
   endpoint profile and complete endpoint-aware derived views when slice C is
   implemented;
3. positive refinement behavior is tested only by visibly unchecked,
   `#[cfg(test)]`, sealed fixture witnesses;
4. a future `Never`, fatal primitive, proposition-backed unreachable arm, or
   other producer requires a reviewed, versioned upstream amendment and a new
   endpoint profile identity.

EA-3E MUST NOT invent a producer merely to make this pass nontrivial. It MUST
NOT restore `Print`, `Panic`, or legacy effects as part of this milestone.

## 3. Exact artifact boundary

The eventual artifact has an ownership shape equivalent to:

```rust
pub(crate) struct Ea3eReadyOperationalProgram {
    ea3d: Ea3dReadyOperationalProgram,
    endpoint_authority: EndpointRefinementAuthority,
    refined_summaries: RefinedDefinitionSummaries,
    refined_may_failure_indexes: RefinedMayFailureIndexes,
    bound_use_decisions: EndpointAwareBoundUseDecisions,
    refined_pending_obligations: RefinedPendingObligationApplicability,
    readiness: Ea3eReadinessWitness,
}
```

Names and storage layout are nonnormative. These invariants are normative:

- the consumed EA-3D value is retained inseparably and exactly once;
- pass-through and control-bearing EA-3D authority remain distinguishable;
- complete base-content equality and the exact preparation-coordinate domain
  are validated; fingerprint equality alone is insufficient;
- EA-2, EA-3B V2, W1 topology, callable equations, and control equations are
  not rebuilt, renumbered, or rediscovered;
- no caller can supply raw expression, control, witness, or refined-summary
  arenas;
- no detached overlay, raw-parts constructor, `Default`, proof-minting
  `Clone`, deserialization constructor, or mutable witness table exists.

`Ea3eReadyOperationalProgram` remains provisional EffectAudit authority. No
current downstream phase accepts it.

## 4. Three separate semantic concepts

EA-3E MUST represent reachability, continuation, and endpoint outcome as
separate types. One conceptual vocabulary is:

```rust
enum RegionReachability {
    Reachable,
    ProvenUnreachable(EndpointWitnessId),
    Unknown,
}

enum ContinuationDisposition {
    MayContinue,
    ProvenNoContinuation(EndpointWitnessId),
    Unknown,
}

enum EndpointOutcome {
    NormalReturn,
    RecoverableFailure(RecoverableFailureIdentity),
    ProcessFatal(FatalEndpointIdentity),
    ProvenDivergence(DivergenceWitnessIdentity),
}
```

Exact names are nonnormative. The following distinctions are mandatory:

- a region that cannot execute differs from a reachable fatal region;
- a reachable fatal endpoint differs from recoverable failure;
- recoverable partiality differs from unconditional noncontinuation;
- possible nonreturn differs from proven divergence;
- `GeneralRecursive` differs from `ProvenDivergence`;
- `Unknown` differs from `ProvenNoContinuation`.

An endpoint outcome describes what occurs on one reachable path. Continuation
describes whether that path may enter its sequential successor. Reachability
describes whether a region may execute at all. Implementations MUST NOT encode
these as aliases or infer one merely from absence of another.

## 5. Witness authority, provenance, and identity

Every positive refinement MUST be justified by one sealed witness tied to the
exact current artifact. The semantic content is equivalent to:

```rust
struct EndpointWitness {
    kind: EndpointWitnessKind,
    occurrence: OperationalOccurrenceKey,
    evidence_origin: StableEndpointEvidenceOrigin,
    artifact_coordinate: CurrentArtifactEvidenceCoordinate,
    canonical_evidence: Box<[u8]>,
    profile: EndpointSemanticsProfileIdentity,
}
```

Snapshot-local IDs may index a transaction but MUST NOT be stable identity.
Canonical witness bytes MUST include a domain/version tag, witness kind,
stable occurrence authority, stable evidence-origin identity, complete
canonical evidence content, exact source-artifact semantic identity, and
profile identity. Length-prefix every variable field and domain-separate every
record. Canonical ordering is by complete stable bytes, never arena ID or map
iteration order.

`EndpointSemanticsProfileIdentity` MUST be a versioned canonical byte string
plus a collision-checked digest. The V1 bytes MUST state that the production
producer registry is empty and MUST identify the propagation rules in this
contract. A digest match is an index hint only; unequal complete bytes under an
equal digest fail closed.

Positive witnesses MUST be rejected when their artifact, occurrence, kind,
origin, profile, evidence bytes, or stable identity differs. Duplicate stable
witness identity is an error.

Production witness construction from any of the following is forbidden:

- ordinary `Bool` or unsealed condition folding;
- source/display names;
- `Totality::GeneralRecursive` or `Totality::Unknown`;
- callback-nonreturn storage by itself;
- recursive SCC shape, finite equation representation, or absence of Return;
- LIR `Unreachable`, `Trap`, or fatal evidence;
- interpreter step/depth exhaustion;
- target, ABI, layout, representation, ownership, backend, or runtime facts;
- caller-authored arbitrary bytes or digest-only identity.

Fixture witnesses MUST be `#[cfg(test)]`, constructed through a fixture-only
capability, and named/documented as unchecked. That capability MUST be absent
from production entry points and canonical production profile bytes.

## 6. Current-profile restraint

V1 fixes these rules:

- `StatusPartial` may fail or continue and never forms a sequence barrier.
- `GeneralRecursive` states that termination is unproved and never proves
  noncontinuation or divergence.
- `Unknown` permits no pruning.
- callback nonreturn is local to that exact typed outcome branch.
- Iterate recurrence is `GeneralRecursive` or `Unknown`, never proof of
  divergence.
- maximal-unknown calls and traversals receive no endpoint refinement.
- `OpenExplicit` contracts supply no endpoint witness in V1.
- no termination-certificate seam is introduced through EA-3E.

## 7. Endpoint overlay and finite propagation

The endpoint authority is a derived immutable overlay keyed by exact EA-3D
occurrence/equation coordinates. It contains accepted witnesses, reachability
records, continuation records, and endpoint outcomes. It does not modify the
EA-3D arenas.

Construction proceeds transactionally:

1. validate the complete EA-3D input and current preparation-coordinate
   domain;
2. seal the V1 profile;
3. collect and validate current-artifact witnesses;
4. initialize every occurrence conservatively;
5. solve callable and control dependencies with one bounded monotone finite
   calculation;
6. refine sequences and exclusive regions;
7. reconstruct summaries, indexes, bound uses, and obligation applicability;
8. independently reconstruct all derived authority;
9. atomically seal the provisional artifact.

The calculation MUST be iterative and stack-safe. Recursion alone cannot move
a record to a positive state. A positive fixed-point result MUST trace to an
accepted base witness. Irreducible or mutually recursive topology is not a
special source of truth.

### 7.1 Ordered sequence

For `prefix ; suffix`:

- `MayContinue`: retain the suffix;
- `Unknown`: retain the suffix conservatively;
- `ProvenNoContinuation(w)`: retain every prefix effect, recoverable failure,
  resource observation, and endpoint; derive exact
  `ProvenUnreachable(w')` for the suffix; exclude the suffix from refined
  reachable projections and applicable obligations.

The derived suffix witness MUST bind the source barrier witness, the exact
sequence occurrence, and suffix coordinate. A recoverable failure or possible
nonreturn on only one outcome does not prune the continuation outcomes. Prefix
observations MUST NOT be reordered around the barrier.

### 7.2 Exclusive choices and regions

`Case`, `If`, decision, `OptionMap`, `VectorMap`, and future exclusive regions
are analyzed arm by arm. An arm is removed only by exact
`ProvenUnreachable`. Arm identity and order remain unchanged. Witnesses never
leak to a sibling or parent.

A reachable fatal arm stays reachable and fatal. A choice is
`ProvenNoContinuation` only when every reachable arm is proven no-continuing
and no arm remains `Unknown` or `MayContinue`.

### 7.3 Calls and recursion

A closed call may use the exact refined definition endpoint summary only after
all callable/control equation requirements needed by that summary are present.
`OpenExplicit` and `MaximalUnknown` prove no endpoint in V1.

Direct recursion, mutual recursion, no visible base case, and finite SCC
equations never create a positive witness. The bounded fixed point propagates
accepted evidence; it does not synthesize evidence.

### 7.4 OptionMap, VectorMap, and Iterate

- A no-continuation Some callback does not eliminate Option None.
- Vector callback nonreturn remains local to the callback outcome. Without
  proof that the vector is nonempty and the selected callback necessarily does
  not continue, the traversal is not globally noncontinuing.
- Vector allocation failure remains recoverable; empty/exhausted success
  remains a continuation route.
- Iterate left (`inl`) remains a normal exit and right (`inr`) remains the
  recurrence. `GeneralRecursive` does not prove divergence. Nested operation
  authority remains under the recurrence coordinate.

### 7.5 Process-fatal outcomes

The V1 production ProcessFatal producer set is empty. Fixture-only tests still
MUST prove these generic rules:

- a reachable fatal endpoint is not unreachable and not recoverable;
- it has no normal continuation;
- ordered prefix observations remain;
- only the exact suffix after the terminal may be pruned;
- no cleanup/finalizer promise is invented;
- physical runtime fatal evidence cannot be imported backward.

## 8. Endpoint-aware operational projections

EA-3E derives from the exact EA-3D ordered expression/control authority plus
the endpoint overlay:

- refined ordered effect expression;
- refined ordered recoverable-failure expression;
- refined resource-observation expression;
- refined totality;
- endpoint-outcome summary;
- refined definition-summary completeness;
- all-definition refined may-failure index.

The EA-3D ordered control authority remains the causal authority. Derived
indexes cannot replace it.

Projection rules:

1. preserve all reachable/unknown observations in original order;
2. remove only observations in an exact proven-unreachable region;
3. retain every observation before an exact no-continuation barrier;
4. remove recoverable failures in a pruned suffix from the refined
   may-failure index;
5. retain recoverable failures before a barrier;
6. never insert a fatal endpoint into the recoverable-failure index;
7. allow may-failure query indexes to deduplicate identities without changing
   ordered authority;
8. do not turn `GeneralRecursive` into `ProvenTotal` merely because a suffix
   disappears;
9. preserve equation requirements for every still-reachable or unknown
   projection;
10. mark completeness exact only when the exact underlying requirements are
    complete after endpoint filtering.

Refined summary equality means equality of complete canonical semantic
content, not equality of arena IDs or hashes.

## 9. Complete explicit-bound use reconstruction

Endpoint refinement changes the candidate summary being compared. EA-3E MUST
therefore reconstruct every explicit-bound use from current authority. It MUST
NOT replay only EA-3D's old pending-obligation list.

The enumeration domain is the complete current-artifact union of:

- callable-topology call-site/candidate manifests;
- resolved invocation records;
- protocol and topology-bound dependencies;
- traversal callback bindings and candidate arms;
- sealed/finalized explicit operational-bound snapshot records;
- exact originating occurrence and arm coordinates.

Every discovered use is canonicalized by stable occurrence/protocol/candidate
identity and checked for duplicates. Snapshot-local numeric coordinates are
never accepted as stable authority.

For each use:

### 9.1 Refined summary complete

Rerun `OperationalBoundProfileV1` against the complete refined summary.

- exact match: record an immediate endpoint-aware match; no pending
  `KnownCandidateConformance` is needed;
- mismatch: reject the EA-3E transaction.

### 9.2 Refined summary equation-dependent

Build a fresh `KnownCandidateConformance` containing the refined current
summary, exact bound, every current callable-member requirement, every current
control-equation requirement, exact originating invocation, occurrence, and
arm. Do not copy the old record merely because its coordinates look equal.

### 9.3 Open and unknown cases

- `OpenExplicit`: retain/rebuild exact occurrence-bound
  `OpenProtocolProvenance`.
- `MaximalUnknown`: create no synthetic ID and no explicit-bound obligation.

### 9.4 Proven-inapplicable use

An explicit-bound use whose originating occurrence is proven unreachable may
be recorded as inapplicable only with the exact witness relation. The record
MUST preserve enough current-artifact identity for EA-4 to reconstruct that
claim. Inapplicability is not discharge, proof satisfaction, or deletion of
history.

Any reachable or unknown use remains applicable. EA-4 alone discharges pending
obligations and validates final proof provenance.

## 10. Independent reconstruction and readiness

Before publication, an independent validator receives the sealed transaction
authority, not caller-supplied derived views, and reconstructs:

- the V1 profile canonical bytes and collision-checked identity;
- the exact witness registry (empty in production V1);
- every reachability and continuation record;
- callable/control fixed-point results;
- refined summaries and completeness requirements;
- all-definition may-failure indexes;
- the complete explicit-bound use set and decisions;
- pending-obligation applicability;
- retained EA-3D base-content equality and coordinate-domain equality;
- resource charges and readiness counts.

It rejects missing, extra, duplicate, noncanonical, foreign-artifact, or
inconsistent entries. No derived cache is trusted or repaired during loading.

The readiness witness MUST record, at minimum, counts for base definitions,
control equations, witnesses, reachability records, continuation records,
refined summaries, may-failure indexes, explicit-bound uses, applicable
pending obligations, inapplicable uses, and aggregate metered work. Counts are
not semantic authority; reconstruction is.

## 11. Transactionality, budgets, and failure injection

EA-3E defines independently checked limits for:

1. endpoint witnesses;
2. reachability records;
3. continuation records;
4. endpoint fixed-point work;
5. sequence-pruning work;
6. choice/region refinement work;
7. callable/control equation references;
8. refined projection work;
9. refined may-failure work;
10. explicit-bound use reconstruction;
11. pending-obligation applicability records;
12. readiness reconstruction;
13. aggregate EA-3E work.

Each operation is charged before allocation or publication. Aggregate work is
checked with overflow-safe arithmetic. Exhaustion is a structured compiler
analysis error, never `LoomStatus`.

All graph traversal, equation propagation, validation, canonicalization, and
destruction MUST be stack-safe at the 512 KiB test boundary. No recursive
unfolding or recursively owned unbounded cleanup path is permitted.

Test-only injection is required after input validation, profile sealing,
witness collection, first barrier, choice refinement, call propagation,
control propagation, summary projection, may-failure indexing, bound-use
reconstruction, obligation-applicability reconstruction, readiness validation,
and final sealing. Every injected failure leaves the consumed input recoverable
by ordinary ownership rules and publishes no partial overlay, witness,
projection, index, obligation set, or ready artifact.

## 12. EA-4 firewall

EA-3E MUST NOT:

- discharge `KnownCandidateConformance` or `OpenProtocolProvenance`;
- prove claim-origin truth;
- assign final completed canonical operational-summary identities;
- serialize snapshot-local expression/equation/witness IDs as stable identity;
- publish `EffectAuditedMonoCatProgram`;
- enter usage, signing, optimization, representation, ownership, LIR, runtime,
  or backend work.

EA-4 owns final obligation discharge, final proof-provenance validation,
completed canonical summary encoding, collision-checked completed-summary
identity, and publication of `EffectAuditedMonoCatProgram`.

## 13. Required crucibles

Every item below is a required executable test before EA-3E can freeze as
implemented.

### Conservative current profile

1. No-witness program passes through with no pruning.
2. `StatusPartial` does not prune its successor.
3. `GeneralRecursive` does not prove no continuation.
4. `Unknown` does not prune.
5. Pure self recursion does not become `ProvenDivergence`.
6. Mutual recursion does not fabricate a barrier.
7. Ordinary Bool does not prove an arm unreachable.
8. Interpreter exhaustion creates no endpoint fact.
9. LIR `Unreachable`/fatal evidence cannot enter EA-3E.
10. Runtime abort evidence cannot enter backward.

### Witness and identity

11. Exact fixture unreachable witness removes only its arm.
12. Exact fixture no-continuation witness prunes only its suffix.
13. Artifact-A witness is rejected by artifact B.
14. Equal digest with unequal bytes is rejected.
15. Wrong occurrence, origin, kind, profile, or evidence is rejected.
16. Missing witness is rejected.
17. Duplicate witness identity is rejected.

### Ordered behavior

18. Prefix effects remain before a barrier.
19. Prefix recoverable failures remain.
20. Prefix resource observations remain.
21. Suffix effects disappear only after a proven barrier.
22. Suffix failures disappear from refined may-failure index.
23. Unknown prefix retains suffix.
24. Conditional recoverable failure retains the success suffix.
25. Possible nonreturn does not prune continuing outcomes.

### Regions

26. Proven-unreachable Case arm is excluded.
27. Unknown Case arm remains.
28. Reachable fatal arm remains fatal.
29. Sibling witness cannot escape its region.
30. Choice is no-continuation only when every reachable arm is.
31. Arm order and region identity remain unchanged.

### Traversal and Iterate

32. Option Some nonreturn does not eliminate None.
33. Vector callback nonreturn preserves empty-vector route.
34. Vector allocation failure remains recoverable.
35. Reachable Vector publication route remains.
36. Iterate `GeneralRecursive` does not become divergence.
37. Iterate left normal exit remains reachable.
38. Nested control witness stays inside the recurrence.
39. callback-nonreturn is not a global witness.

### Calls and equations

40. Closed complete callee endpoint authority propagates exactly.
41. `OpenExplicit` proves no endpoint in V1.
42. `MaximalUnknown` proves no endpoint.
43. Acyclic wrappers preserve dependencies.
44. Callable/control equations use one bounded fixed point.
45. No recursive unfolding occurs.

### Bound uses and obligations

46. Endpoint-unchanged complete bound remains accepted.
47. Refined complete summary is re-compared.
48. Refined exact mismatch rejects the transaction.
49. Equation-dependent summary rebuilds exact obligation.
50. Open provenance remains occurrence-bound.
51. `MaximalUnknown` creates no obligation.
52. Proven-unreachable use becomes witness-backed inapplicable.
53. Inapplicability is not discharge.
54. Reachable obligation cannot be removed.
55. All explicit-bound uses are scanned, not only old pending records.
56. Old numeric obligation coordinates cannot enter.

### Fatal distinction

57. Reachable fatal is not recoverable.
58. Reachable fatal is not unreachable.
59. Prefix observations remain before fatal.
60. Exact fatal suffix is unreachable.
61. Fatal carries no invented cleanup promise.

### Publication/firewall

62. EA-3D input remains retained unchanged.
63. No raw-parts ready constructor exists.
64. No downstream phase accepts the provisional artifact.
65. EA-3E discharges no bound obligation.
66. EA-3E publishes no final summary identity.
67. Dynamic-dictionary lifecycle remains fail-closed.
68. Ordinary traversal-lowering limitations remain unchanged.

### Budgets and lifecycle

69. Every limit passes at exact charge and fails one below.
70. Every injected failure publishes no object.
71. Deep accepted refinement and destruction pass on 512 KiB stack.
72. Late-failure cleanup passes on 512 KiB stack.
73. All EA-3D and predecessor suites remain green.

## 14. Implementation slices

### EA-3E-A — profile and conservative authority

- seal source-backed V1 profile and empty production registry;
- define collision-checked canonical profile/witness identity;
- define reachability, continuation, and endpoint outcome records;
- implement conservative production path and fixture-only witness capability;
- validate exact EA-3D retention and base coordinate domain;
- do not publish `Ea3eReadyOperationalProgram`.

### EA-3E-B — propagation and projections

- implement bounded sequence/choice/call/control propagation;
- implement traversal and Iterate rules;
- derive endpoint-aware summaries, completeness, and may-failure indexes;
- independently reconstruct all derived views;
- do not publish `Ea3eReadyOperationalProgram`.

### EA-3E-C — bounds, applicability, and publication

- enumerate all current explicit-bound uses from authority;
- rebuild comparisons, obligations, and witness-backed inapplicability;
- implement all budgets, failure injection, and readiness reconstruction;
- atomically publish the sole crate-private `Ea3eReadyOperationalProgram`.

Only slice C publishes the production provisional typestate. EA-4 remains a
separate reviewed checkpoint.

## 15. Implementation stop conditions

Stop and reopen this contract only if concrete current-source evidence proves
that:

- a source-reachable target-independent endpoint producer already exists;
- endpoint meaning conflicts between current semantic authorities;
- complete bound-use enumeration cannot be reconstructed from retained current
  authority; or
- the proposed overlay would require mutating/renumbering frozen EA-3D data.

Do not reopen the umbrella architecture for an ordinary implementation detail.
