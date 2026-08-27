# EA-3E Endpoint Reachability and Nonreturning Refinement

Status: frozen implementation contract; production implementation not started

Contract correction: EA-3E-C2 finite endpoint-proof normal form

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

1. once EA-3E is implemented, every current production program receives an
   exact semantic identity refinement: all EA-3D operational projections,
   completeness requirements, may-failure indexes, and applicable pending
   obligations remain completely equal;
2. the production pass still validates, reconstructs, and publishes its
   endpoint profile and complete endpoint-aware derived views when slice C is
   implemented;
3. positive refinement behavior is tested only under a distinct visibly
   unchecked, `#[cfg(test)]`, sealed fixture profile;
4. a future `Never`, fatal primitive, proposition-backed unreachable arm, or
   other producer requires a reviewed coordinated schema/profile amendment,
   not merely a new endpoint-profile digest.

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

## 4. Endpoint fact algebra

EA-3E is a must-analysis. `ProvenUnreachable` and
`ProvenNoContinuation` are universal conclusions over the exact region or
continuation being refined. Every alternative relevant to an aggregate
positive conclusion MUST be enumerated and covered. A single witnessed branch
never proves a choice when another branch may continue or remains unknown.

Reachability, continuation, and endpoint outcome are separate authority. One
conceptual vocabulary is:

```rust
enum RegionReachability {
    Unknown,
    MayExecute,
    ProvenUnreachable(EndpointProofId),
}

enum ContinuationDisposition {
    Unknown,
    MayContinue,
    ProvenNoContinuation(EndpointProofId),
}

enum EndpointOutcome {
    NormalReturn,
    RecoverableFailure(RecoverableFailureIdentity),
    ProcessFatal {
        fatal: FatalEndpointIdentity,
        proof: EndpointProofId,
    },
    ProvenDivergence(EndpointProofId),
}
```

`MayExecute` means conservative potential execution, not proof that execution
definitely occurs. A region that cannot execute differs from a reachable fatal
region; a reachable fatal endpoint differs from recoverable failure;
recoverable partiality differs from unconditional noncontinuation; possible
nonreturn differs from proven divergence; `GeneralRecursive` differs from
`ProvenDivergence`; and `Unknown` differs from a positive endpoint proof.

### 4.1 Private worklist state and information order

Every internal fact cell begins as private `Unresolved`. It is never
publishable and carries no semantic claim. The finite information order is:

```text
Unresolved < Unknown < MayExecute
Unresolved < Unknown < ProvenUnreachable

Unresolved < Unknown < MayContinue
Unresolved < Unknown < ProvenNoContinuation
```

The two conclusive alternatives in each domain are incomparable:

```text
MayExecute versus ProvenUnreachable
MayContinue versus ProvenNoContinuation
```

Legal transitions are `Unresolved -> Unknown`, `Unresolved -> conclusive`,
`Unknown -> conclusive`, and idempotent retention of the same conclusion.
Deriving incomparable conclusive facts for one exact coordinate is a structured
contradiction. `Unresolved` at finalization is a readiness failure. A second
proof of the same positive conclusion is proof canonicalization, not a semantic
state transition.

Transfer functions MUST inspect their complete predecessor/arm domain before
publishing a conclusive result. Worklist order may schedule recomputation but
cannot determine a fact or selected proof.

### 4.2 Exact predecessor and sequence transfer

The definition entry coordinate is `MayExecute`. For every non-entry
coordinate, combine all exact incoming routes:

```text
any incoming route MayExecute and continuing
    -> MayExecute

else any incoming route Unknown
    -> Unknown

else every incoming route is proven unreachable or proven no-continuing
    -> ProvenUnreachable(aggregate proof)

no incoming route on a non-entry coordinate
    -> structured EA-3D/EA-3E topology contradiction
```

For `prefix ; suffix`:

```text
prefix MayContinue
    -> suffix MayExecute

prefix Unknown
    -> suffix Unknown

prefix ProvenNoContinuation(proof)
    -> suffix ProvenUnreachable(derived proof)
```

Every prefix observation remains. Only the suffix is excluded by the derived
proof.

### 4.3 Exact choice join

Exclude only exact `ProvenUnreachable` arms from the continuation join.

```text
if any remaining arm is MayContinue
    -> MayContinue

else if any remaining arm is Unknown
    -> Unknown

else if at least one remaining arm exists
     and every remaining arm is ProvenNoContinuation
    -> ProvenNoContinuation(aggregate proof)

if no arm remains
    -> the region is ProvenUnreachable(aggregate proof)
    -> do not fabricate an independent continuation fact
```

The aggregate proof MUST list every relevant arm in canonical region order.
An omitted continuing/unknown arm invalidates the proof.

### 4.4 Multi-path endpoint outcomes

One definition or region can have several possible outcomes. EA-3E therefore
stores a finite occurrence/region-scoped derived expression, not one
overwriteable enum field:

```rust
enum EndpointOutcomeExpr {
    Empty,
    Outcome(EndpointOutcome),
    Seq(Box<[EndpointOutcomeExpr]>),
    Choice {
        region: ResolvedOperationalRegionIdentity,
        ordered_arms: Box<[EndpointOutcomeExpr]>,
    },
    Repeat(Box<EndpointOutcomeExpr>),
    CallableEquation(OperationalEquationEntry),
    ControlEquation(ResolvedControlEquationId),
    Unknown,
}
```

This is a derived projection keyed to immutable EA-3D authority, not an
independent endpoint graph. Normal-return and recoverable-failure information
may derive only from retained current semantic/control authority.
`ProcessFatal` and `ProvenDivergence` require accepted endpoint proofs.
Outcome arm order and region identity are preserved. Existing `Totality` is
never treated as the complete outcome expression.

## 5. Source witnesses, derived proofs, and profile identity

EA-3E separates accepted evidence producers from derived conclusions:

```text
EndpointWitnessId
    accepted source/evidence producer only

EndpointProofId
    current-artifact derived conclusion only
```

Every positive refinement MUST be rooted in one or more accepted witnesses
tied to the exact current artifact. One conceptual source record is:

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

The minimum derived proof grammar is:

```rust
enum EndpointProof {
    BaseWitness { witness: EndpointWitnessId },
    SequenceSuffixUnreachable {
        barrier: EndpointProofId,
        sequence_occurrence: OperationalOccurrenceKey,
        suffix_occurrence: OperationalOccurrenceKey,
    },
    ChoiceNoContinuation {
        region: ResolvedOperationalRegionIdentity,
        ordered_reachable_arm_proofs: Box<[EndpointProofId]>,
    },
    RegionUnreachable {
        region: ResolvedOperationalRegionIdentity,
        ordered_arm_proofs: Box<[EndpointProofId]>,
    },
    CallPropagation {
        invocation: InvocationRegionIdentity,
        callee: CanonicalDefinitionIdentity,
        callee_proof: EndpointProofId,
    },
    ControlPropagation {
        occurrence: OperationalOccurrenceKey,
        equation: ResolvedControlEquationId,
        outcome: StableControlOutcomeIdentity,
        premise: EndpointProofId,
    },
}
```

Every proof binds its exact conclusion kind and occurrence, derivation-rule
tag, complete ordered premise list, nonempty accepted base-witness root set,
exact profile, and exact EA-3D source-artifact authority. Aggregate proofs MUST
cover every non-unreachable alternative relevant to their universal
conclusion.

### 5.1 Exact conclusion keys

Every proof-bearing semantic fact has a proof-independent complete key
equivalent to:

```rust
enum EndpointFactDomain {
    Reachability,
    Continuation,
    EndpointOutcome,
}

enum EndpointConclusionSubject {
    ProvenUnreachable,
    ProvenNoContinuation,
    ProcessFatal(FatalEndpointIdentity),
    ProvenDivergence,
}

struct EndpointConclusionKey {
    domain: EndpointFactDomain,
    subject: EndpointConclusionSubject,
    occurrence_or_region: StableEndpointCoordinate,
    control_outcome: Option<StableControlOutcomeIdentity>,
}
```

Exact Rust spelling is nonnormative. The subject contains the complete
proof-free semantic content of the conclusion, not merely a variant tag. In
particular, `ProcessFatal` contains the exact `FatalEndpointIdentity`; the
`StableControlOutcomeIdentity` identifies the exact control/outcome coordinate
and does not replace that endpoint payload. Any future payload-bearing
conclusion likewise includes its complete canonical payload identity in the
key. Two conclusions with distinct semantic payloads are distinct even when
their domain, occurrence or region, and control outcome coincide, and a proof
for one payload cannot establish or substitute for another.

The coordinate is the complete current-artifact semantic occurrence/region
coordinate; a control-outcome coordinate is present exactly when the
conclusion is outcome-local. The owning proof arena inseparably binds the exact
EA-3D source authority and endpoint profile.

Conclusion-key canonical bytes exclude `EndpointProofId`, arena/allocation
order, worklist order, pointers, digest-only identity, and physical compiler
facts. They include the complete canonical bytes of every semantic payload.
Equal key digest with unequal complete key bytes fails closed.

### 5.2 Finite support and simple proof derivations

Proofs are immutable nodes in an interned DAG with typed IDs and canonical
ordered premises. In addition to ordinary graph acyclicity, a valid proof is
*simple*:

> The same `EndpointConclusionKey` may occur at most once on any root-to-leaf
> premise path.

A derivation-rule instance that would reintroduce an ancestor conclusion key
is a cyclic detour and creates no proof candidate, even when rooted in an
accepted witness. Semantic facts may propagate through a callable/control SCC;
the published justification may not keep circling the SCC.

EA-3E separates fact solving from proof expansion:

1. solve the finite reachability, continuation, and outcome fact system over
   exact occurrence/equation coordinates;
2. construct a finite support hypergraph whose vertices are conclusion keys
   and whose hyperedges are accepted derivation-rule instances;
3. reject/exclude a support traversal that repeats a conclusion key on its
   premise path;
4. extract the minimum finite simple proof under Section 5.3;
5. canonically intern and independently validate the selected rooted DAG.

A support hyperedge records a semantic rule instance such as base witness,
call propagation, control propagation, sequence suffix, choice
no-continuation, or region unreachable. It records its conclusion key and
complete ordered premise-key set; it does not use previously constructed proof
nodes as its primary semantic domain. The support graph is finite because its
keys and rule instances derive only from the bounded current artifact and
accepted witness registry.

Aggregate support edges have the full relevant arm set fixed by the fact
algebra. Proof minimization may choose among valid proofs for each premise, but
the authoritative choice minimizes the complete rooted proof DAG and MUST NOT
omit an arm or other required alternative.

An integrated worklist implementation is permitted only if it independently
proves the same finite support and simple-proof normal form. A proof budget
protects this finite analysis; it MUST NOT be used as the semantic answer to an
infinite contract-authorized candidate family.

### 5.3 Well-founded proof rank and canonical selection

Proof rank is reconstructed exactly:

```text
BaseWitness:
    derivation_height = 0

DerivedProof:
    derivation_height = 1 + max(premise derivation heights)
```

Every premise has strictly smaller height than its consumer. For each exact
conclusion, select the minimum valid simple proof under:

```text
(
    derivation_height,
    canonical_proof_node_count,
    complete_canonical_proof_bytes,
)
```

`canonical_proof_node_count` is the number of distinct complete-content proof
nodes reachable from the root after maximal interning by complete node
content, including the root. Physical duplication, pointer sharing, insertion
order, and arena IDs do not affect it.

This whole-root cost is not necessarily additive across premises. A locally
larger premise proof may share canonical nodes with a sibling premise and
therefore produce a smaller maximally interned rooted DAG. Independently
selecting the locally minimum proof for every premise is not authoritative
unless the algorithm proves that the resulting combination also minimizes the
root's canonical unique-node count.

Canonical proof bytes contain a domain/version tag, conclusion key,
derivation rule, complete ordered premise content commitments, accepted
base-root set, exact profile, exact EA-3D source authority, derivation height,
and canonical node count. Equal digest with unequal complete bytes fails
closed.

Selection considers all finite simple support candidates admitted by the
current support hypergraph and frozen rank. Raw lexicographic bytes break only
finite ties after the two natural-number measures. An implementation MAY use
bounded exhaustive extraction, dynamic programming carrying canonical
reachable-node-content sets, or another exact algorithm. A scalar
shortest-hyperpath algorithm is permitted only if it proves the same global
rooted-DAG minimum; literal enumeration is not required.
Worklist, allocation, interning, and initial subproof-sharing order have no
authority. The selected `EndpointProofId` remains a current-artifact
coordinate; EA-4 owns final completed semantic identity.

### 5.4 Recursive examples

For a two-member SCC `A <-> B` with an accepted base witness for conclusion
`A`:

```text
BaseWitness(A)
    -> valid finite proof for A

CallPropagation(B requires A)
    -> valid finite proof for B

CallPropagation(A requires B)
    -> not a new candidate for A on that premise path
    -> repeated EndpointConclusionKey(A)
```

An aggregate that genuinely depends on several SCC members MAY contain each
distinct conclusion key once on a path and MUST retain every required premise.
A witness-free SCC still produces no positive fact.

### 5.5 Production and fixture profiles

`ProductionEndpointProfileV1` has canonical producer registry `[]` and a
reconstructible accepted source-witness count of zero. Production entry accepts
only this exact profile.

`FixtureEndpointProfileV1` is a distinct `#[cfg(test)]` identity whose
canonical bytes enumerate its exact fixture producers. Its visibly unchecked
capability, witnesses, proofs, and profile are absent from production APIs;
cannot be deserialized or wrapped into production authority; and are rejected
by production entry. Both profiles MAY use the same propagation engine, but
their identities and accepted authorities never alias.

### 5.6 Canonical witness rules and forbidden producers

Snapshot-local IDs may index a transaction but MUST NOT be stable identity.
Canonical witness bytes include a domain/version tag, witness kind, stable
occurrence and evidence-origin identity, complete evidence content, exact
source-artifact semantic identity, and profile. Variable fields are
length-prefixed and records domain-separated. Ordering is by complete stable
bytes, never arena ID or map iteration.

Positive witnesses are rejected when artifact, occurrence, kind, origin,
profile, evidence bytes, or stable identity differs. Duplicate identity is an
error. Production witness construction from ordinary `Bool`, unsealed folding,
names, `GeneralRecursive`, `Unknown`, callback nonreturn alone, SCC shape,
absence of Return, LIR/runtime/interpreter/backend evidence, physical facts,
arbitrary bytes, or digest-only identity is forbidden.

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
occurrence/equation coordinates. It contains the exact profile, accepted
witnesses, interned proof DAG, reachability records, continuation records, and
endpoint-outcome projections. It does not modify the EA-3D arenas.

Construction proceeds transactionally:

1. validate the complete EA-3D input and current preparation-coordinate
   domain;
2. seal the exact production or fixture profile;
3. collect and validate current-artifact witnesses;
4. initialize private worklist facts as `Unresolved` and seed only exact
   authority;
5. solve predecessor, sequence, choice, callable, and control dependencies with
   the finite fact algebra in Section 4;
6. construct the finite semantic support hypergraph from accepted rule
   instances;
7. extract minimum simple proofs under the well-founded rank;
8. intern and independently validate selected proof DAGs;
9. reconstruct summaries, indexes, bound uses, and obligation applicability;
10. independently reconstruct all derived authority;
11. atomically seal the provisional artifact.

The calculation MUST be iterative and stack-safe. Recursion alone cannot move
a record to a positive state. A positive fixed-point result MUST have complete
alternative coverage and trace through an acyclic proof DAG to at least one
accepted base witness. Irreducible or mutually recursive topology is not a
special source of truth. Semantic fact solving and canonical proof selection
must be independent of worklist discovery, allocation, interning, and physical
subproof-sharing order. Witness-rooted cyclic detours create no support
candidate.

### 7.1 Ordered sequence

The exact transfer table is Section 4.2. `MayContinue` makes the suffix
`MayExecute`; `Unknown` makes it `Unknown`; and
`ProvenNoContinuation(proof)` creates a
`SequenceSuffixUnreachable` proof binding the barrier, exact sequence, and
suffix. Every prefix effect, recoverable failure, resource observation, and
endpoint remains. A recoverable failure or possible nonreturn on only one
outcome does not prune continuing outcomes. Prefix observations MUST NOT be
reordered around a barrier.

### 7.2 Exclusive choices and regions

`Case`, `If`, decision, `OptionMap`, `VectorMap`, and future exclusive regions
are analyzed arm by arm. An arm is removed only by exact
`ProvenUnreachable(proof)`. Arm identity and order remain unchanged. Proofs
never leak to a sibling or parent.

The exact join is Section 4.3. A reachable fatal arm stays `MayExecute` and
fatal. `MayContinue` dominates `Unknown` for choice continuation because one
continuing alternative is sufficient to preserve continuation. A positive
aggregate requires an ordered premise for every relevant arm. If every arm is
proven unreachable, the region receives `RegionUnreachable`; EA-3E does not
fabricate a separate continuation fact.

### 7.3 Calls and recursion

A closed call may use the exact refined definition endpoint summary only after
all callable/control equation requirements needed by that summary are present.
`OpenExplicit` and `MaximalUnknown` prove no endpoint in V1.

Direct recursion, mutual recursion, no visible base case, and finite SCC
equations never create a positive witness or proof root. The bounded fixed
point propagates accepted evidence; it does not synthesize evidence. One
witnessed branch plus one unresolved/unknown recursive branch remains
`Unknown` for a universal conclusion.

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

### 8.1 Production V1 exact-identity gate

Because `ProductionEndpointProfileV1` accepts exactly zero positive source
witnesses, its endpoint overlay can justify no pruning or inapplicability.
Every production V1 run MUST establish complete semantic equality:

```text
refined ordered effects             == EA-3D ordered effects
refined ordered recoverable failures == EA-3D ordered failures
refined resources                   == EA-3D resources
refined Totality                    == EA-3D Totality
refined completeness requirements   == EA-3D completeness requirements
refined all-definition may-failure  == EA-3D may-failure indexes
applicable pending obligations      == EA-3D pending obligations
inapplicable explicit uses          == []
```

Equality is complete value/canonical-content equality, not count, digest,
arena-ID, or pointer equality. Pending obligation order and complete semantic
content remain unchanged. EA-3E may add only the production profile identity,
conservative endpoint facts/outcome views, complete reconstructed bound-use
decisions, and readiness authority. Any semantic-content difference without a
positive witness is a structured EA-3D/EA-3E reconstruction contradiction.

## 9. Complete explicit-bound use reconstruction

Endpoint refinement changes the candidate summary being compared. EA-3E MUST
therefore reconstruct every explicit-bound use from current authority. It MUST
NOT replay only EA-3D's old pending-obligation list.

EA-3E distinguishes:

```text
ExplicitBoundDeclarationSet
    every record in the sealed/finalized operational-bound snapshot

ExplicitBoundUseSet
    every actual current occurrence/candidate/open-protocol relation
    that resolves to exactly one explicit declaration
```

Declarations are lookup/provenance authority, not occurrence-free uses. The
use domain is reconstructed from:

- callable-topology call-site/candidate manifests;
- resolved ordinary invocation occurrences;
- exact closed candidate arms;
- open-protocol invocation occurrences;
- traversal callback bindings and candidate arms;
- exact protocol, occurrence, callback-path, candidate, and arm relations.

Every discovered use is canonicalized by stable occurrence/protocol/candidate
identity and checked for duplicates. Snapshot-local numeric coordinates are
never accepted as stable authority. The sealed declaration snapshot validates
lookup and provenance but MUST NOT create a use by itself.

Required declaration/use invariants are:

```text
every actual explicit use
    -> exactly one declaration

every recorded use
    -> exactly one actual current occurrence/arm
    -> exactly one declaration

one declaration used at N occurrences
    -> N occurrence-sensitive uses

unused declaration
    -> accepted
    -> may produce a nonsemantic diagnostic
    -> creates no comparison or obligation

no declaration
    -> MaximalUnknown
    -> no bound ID, explicit use, or bound obligation
```

Missing, extra, duplicate, foreign, occurrence-free, or multiply resolved uses
fail closed.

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
be recorded as inapplicable only with the exact proof relation. The record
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
- every conclusion key and finite derivation-rule support hyperedge;
- every interned proof node, premise edge, base-root set, canonical byte string,
  collision check, cycle/simple-path check, and selected-proof decision;
- exact derivation heights and strictly smaller premise heights;
- maximally interned canonical unique-node counts;
- aggregate-premise coverage and the minimum selected rank over the complete
  maximally interned rooted DAG;
- proof that no globally smaller admissible simple support proof was omitted,
  rather than merely checking locally minimal premise proofs;
- every reachability and continuation record;
- every finite endpoint-outcome projection;
- callable/control fixed-point results;
- refined summaries and completeness requirements;
- all-definition may-failure indexes;
- the explicit declaration set and occurrence-sensitive use set independently;
- the complete explicit-bound use set and decisions;
- pending-obligation applicability;
- production V1 exact equality when the production profile is selected;
- retained EA-3D base-content equality and coordinate-domain equality;
- resource charges and readiness counts.

It rejects missing, extra, duplicate, noncanonical, foreign-artifact, or
inconsistent entries, repeated conclusion keys on a premise path, incorrect
height/count, cyclic-detour authority, incomplete aggregate premises,
nonminimal selection, and order-dependent proof choice. No derived cache is
trusted or repaired during loading.

The readiness witness MUST record, at minimum, counts for base definitions,
control equations, witnesses, conclusion keys, support hyperedges, proof nodes,
proof edges, reachability records, continuation records, endpoint outcomes,
refined summaries, may-failure indexes, explicit-bound declarations,
explicit-bound uses, applicable pending obligations, inapplicable uses, and
aggregate metered work. Counts are not semantic authority; reconstruction is.

## 11. Transactionality, budgets, and failure injection

EA-3E defines independently checked limits for:

1. source endpoint witnesses;
2. endpoint conclusion keys;
3. support hyperedges;
4. support premise-key edges;
5. support construction work;
6. simple-proof extraction/minimization work;
7. proof nodes;
8. proof premise edges;
9. canonical proof bytes;
10. proof interning work;
11. proof reconstruction work;
12. reachability records;
13. continuation records;
14. endpoint-outcome records;
15. endpoint fixed-point work;
16. sequence-pruning work;
17. choice/region refinement work;
18. callable/control equation references;
19. refined projection work;
20. refined may-failure work;
21. explicit-bound declaration validation;
22. explicit-bound use reconstruction;
23. pending-obligation applicability records;
24. readiness reconstruction;
25. aggregate EA-3E work.

Each operation is charged before allocation or publication. Aggregate work is
checked with overflow-safe arithmetic. Exhaustion is a structured compiler
analysis error, never `LoomStatus`.

All graph traversal, equation propagation, validation, canonicalization, and
destruction MUST be stack-safe at the 512 KiB test boundary. No recursive
unfolding or recursively owned unbounded cleanup path is permitted.

Test-only injection is required after input validation, profile sealing,
witness collection, fact solving, support construction, first proof extraction,
proof interning, proof reconstruction/minimality validation, first barrier,
choice refinement, call propagation, control propagation, summary projection,
may-failure indexing, declaration validation, bound-use reconstruction,
obligation-applicability reconstruction, readiness validation, and final
sealing. Every injected failure leaves the consumed input recoverable by
ordinary ownership rules and publishes no partial overlay, witness, support,
proof, projection, index, obligation set, or ready artifact.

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

### 12.1 Future production endpoint producers

Adding a production `Never`, fatal primitive, proposition-backed unreachable
arm, divergence certificate, or other positive producer requires coordinated
review and versioning of:

- `EndpointSemanticsProfileIdentity`;
- paired EA-1 primitive/node semantics identity;
- `OperationalSummarySchemaIdentity`;
- operational-bound profile identity;
- preparation snapshot interpretation identity;
- EA-4 completed-summary canonical grammar.

A profile-only bump is insufficient whenever the new program-visible endpoint
outcome is absent from current operational-contract dimensions. A new summary
and bound profile version is mandatory in that case. Fixture-only fatal or
divergence outcomes remain outside production comparison and production
profile bytes.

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
28. `MayExecute` fatal arm remains fatal.
29. Sibling witness cannot escape its region.
30. Choice is no-continuation only when every reachable arm is.
31. Arm order and region identity remain unchanged.

### Traversal and Iterate

32. Option Some nonreturn does not eliminate None.
33. Vector callback nonreturn preserves empty-vector route.
34. Vector allocation failure remains recoverable.
35. `MayExecute` Vector publication route remains.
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
52. Proven-unreachable use becomes proof-backed inapplicable.
53. Inapplicability is not discharge.
54. `MayExecute` obligation cannot be removed.
55. All explicit-bound uses are scanned, not only old pending records.
56. Old numeric obligation coordinates cannot enter.

### Fatal distinction

57. `MayExecute` fatal is not recoverable.
58. `MayExecute` fatal is not unreachable.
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

### C1 fact algebra

74. Exhaust every choice-join combination of `MayContinue`, `Unknown`, and
    `ProvenNoContinuation`.
75. Exhaust every predecessor-reachability combination.
76. `MayExecute` plus `ProvenUnreachable` at one coordinate is a structured
    contradiction.
77. `MayContinue` plus `ProvenNoContinuation` at one continuation is a
    structured contradiction.
78. Private `Unresolved` cannot enter a published overlay.

### C1 proof derivation

79. Sequence-suffix proof retains the exact barrier proof, sequence, and
    suffix.
80. Choice-no-continuation proof includes every relevant arm premise.
81. All-arms-unreachable proof includes every arm proof and proves region
    unreachability, not fatality.
82. Call propagation retains exact invocation, callee, and callee proof.
83. Control propagation retains exact occurrence, equation, outcome, and
    premise.
84. Circular proof DAG with no base witness is rejected.
85. One witnessed recursive branch plus one unresolved/unknown branch remains
    unknown.
86. Multiple valid proofs select identical complete-byte-minimal authority
    under different worklist orders.

### C1 fixture profile

87. Fixture witness under the production profile is rejected.
88. Fixture profile cannot enter a production constructor.
89. Production profile independently reconstructs zero accepted source
    witnesses.
90. Test feature, fixture deserialization, or wrapping cannot mint production
    witness/proof authority.

### C1 bound declarations and uses

91. Unused explicit declaration creates zero uses and zero obligations.
92. One declaration used at two occurrences creates two exact uses.
93. One occurrence cannot resolve to two declarations.
94. Snapshot record without an originating operation cannot become a use.
95. Missing declaration remains `MaximalUnknown` with no use or obligation.
96. Proven-unreachable use remains recorded as proof-backed inapplicable.
97. `MayExecute` or unknown use remains applicable.

### C1 production identity

98. Control-free direct-call no-witness refinement has complete EA-3D content
    equality.
99. Self/mutual-recursive no-witness refinement has complete equality.
100. OptionMap no-witness refinement has complete equality.
101. VectorMap no-witness refinement has complete equality.
102. Iterate no-witness refinement has complete equality.
103. `OpenExplicit` no-witness refinement has complete equality.
104. `MaximalUnknown` no-witness refinement has complete equality.
105. Existing `KnownCandidateConformance` remains applicable and byte-equal.
106. Existing `OpenProtocolProvenance` remains applicable and byte-equal.

For crucibles 98-106, semantic projections, completeness, may-failure indexes,
and applicable pending content equal EA-3D completely, and the inapplicable-use
count is zero.

### C1 multi-path outcomes

107. One region retains normal-return and recoverable-failure outcomes
     simultaneously.
108. Fatal and normal arms remain distinct.
109. Outcome arm order and region identity survive reconstruction.
110. Endpoint outcome projection cannot replace or mutate the base control
     graph.

### C2 finite proof normal form

111. A base witness inside a two-member recursive SCC yields a finite proof.
112. One propagation around the SCC establishes the other member; a second
     trip creates no candidate for the original conclusion.
113. A stored proof with a repeated `EndpointConclusionKey` on one premise path
     is rejected.
114. Derivation heights reconstruct exactly and every premise has strictly
     smaller height than its consumer.
115. Different worklist, allocation, insertion, interning, and initially
     duplicated-versus-shared equivalent-subproof arrangements select the same
     minimum `(height, canonical unique-node count, canonical bytes)` proof.
116. A longer witness-rooted cyclic detour cannot displace a direct or shorter
     simple proof even when its raw byte prefix sorts earlier.
117. Two distinct `FatalEndpointIdentity` values at the same occurrence and
     control-outcome coordinate produce distinct `EndpointConclusionKey`
     values; neither proof can substitute for the other.
118. Two equal-height alternatives exist for one premise. The locally larger
     alternative shares canonical nodes with a sibling premise and gives the
     smaller whole-root unique-node count. The globally smaller rooted DAG wins
     under all worklist, allocation, insertion, and initial-sharing orders.

## 14. Implementation slices

### EA-3E-A — profile and conservative authority

- seal source-backed V1 profile and empty production registry;
- define distinct collision-checked production/fixture profiles and witness
  identity;
- define exact fact algebra, reachability/continuation records, and multi-path
  endpoint outcomes;
- implement finite rule-support extraction, well-founded simple-proof
  selection, bounded interned proof DAG, and fixture-only capability;
- implement the exact-identity production path;
- validate exact EA-3D retention and base coordinate domain;
- do not publish `Ea3eReadyOperationalProgram`.

### EA-3E-B — propagation and projections

- implement bounded sequence/choice/call/control propagation;
- implement traversal and Iterate rules;
- derive endpoint-aware summaries, completeness, and may-failure indexes;
- independently reconstruct proof authority and all derived views;
- do not publish `Ea3eReadyOperationalProgram`.

### EA-3E-C — bounds, applicability, and publication

- separate declarations from uses and enumerate all actual current uses;
- rebuild comparisons, obligations, and proof-backed inapplicability;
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
