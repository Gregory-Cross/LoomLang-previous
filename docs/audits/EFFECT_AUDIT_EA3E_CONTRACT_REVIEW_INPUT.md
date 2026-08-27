# EA-3E Contract Adversarial Review Input

Checkpoint: EA-3E-C2 finite endpoint-proof normal-form correction

Repository: `C:\Users\gregg\Loom-release-repair`

Authority commit and tag: `5da7b36ff82179f54d46bf8055b7f70155f7a8ef` / `loom-v0.3.2-ea3d`

C1 final / C2 starting commit: `187fedd7535fefd7075ff897d131b81a5c886746`

Production Rust changes in this checkpoint: none

## 1. Review question

Does `docs/compiler/EFFECT_AUDIT_EA3E_ENDPOINT_REFINEMENT.md` define a
fail-closed, target-independent, bounded endpoint-refinement pass without
inventing an endpoint producer, weakening EA-3D, or intruding into EA-4?

The most important current-source conclusion is:

> EA-3E V1 has an empty production positive endpoint-witness set. When the pass
> is implemented, every production semantic projection, completeness record,
> may-failure index, and applicable pending obligation will remain completely
> equal to EA-3D. Positive behavior will be exercised only under a distinct
> visibly unchecked `#[cfg(test)]` fixture profile.

Reviewers should reject the contract if any source excerpt below actually
constitutes a source-reachable target-independent positive endpoint witness,
or if any downstream physical terminal has been imported backward.

## 2. Authority classifications

| Authority kind | Meaning in this package |
|---|---|
| Current source fact | Directly observed at `5da7b36`; implementation exists now. |
| Proposed EA-3E authority | Contract-only design; no production type or pass exists yet. |
| Fixture-only witness/proof | Future `#[cfg(test)]` profile and capability for testing positive refinement; never production authority. |
| Deferred EA-4 authority | Final discharge, proof provenance, completed identity, and `EffectAudited` publication; explicitly excluded. |

## 3. Exact EA-3D input and publication boundary

### 3.1 Current source fact: owning authority

`src/compiler/effect_resolution.rs:393-428`:

```rust
pub struct LegacyEa3cFixtureProgram {
    resolved: RecursivelyResolvedOperationalProgram,
}

pub(crate) struct Ea3cReadyOperationalProgram {
    prepared: Ea3pControlFreePrepared,
    resolved: RecursivelyResolvedOperationalProgram,
}

pub(crate) struct Ea3dReadyOperationalProgram {
    authority: Ea3dResolvedAuthority,
    readiness: Ea3dReadinessWitness,
}

enum Ea3dResolvedAuthority {
    PassThrough(Ea3cReadyOperationalProgram),
    ControlBearing(ControlResolvedOperationalProgram),
}

struct ControlResolvedOperationalProgram {
    resolved: RecursivelyResolvedOperationalProgram,
    control: ControlResolutionTransaction,
}
```

The contract retains this consumed value inseparably. It does not flatten the
two routes into raw pieces.

### 3.2 Current source fact: sole constructor

`src/compiler/effect_resolution.rs:825-934` defines
`resolve_ea3d_outcome`. Complete route A validates its existing EA-3C authority
and stores `Ea3dResolvedAuthority::PassThrough`. Route B retains one owning
control transaction through callable/control resolution, validates combined
readiness, and only then stores `ControlBearing`.

Relevant publication sites are:

```rust
Ok(Ea3dReadyOperationalProgram {
    authority: Ea3dResolvedAuthority::PassThrough(ready),
    readiness: witness,
})
```

and:

```rust
Ok(Ea3dReadyOperationalProgram {
    authority: Ea3dResolvedAuthority::ControlBearing(
        ControlResolvedOperationalProgram { resolved, control },
    ),
    readiness: witness,
})
```

### 3.3 Proposed EA-3E authority

The proposed `Ea3eReadyOperationalProgram` owns the exact EA-3D artifact and an
immutable endpoint overlay. It cannot accept caller-supplied raw arenas or
publish before source identity, coordinate-domain equality, derived indexes,
bound-use decisions, applicability, and readiness have been independently
reconstructed.

## 4. Semantic endpoint-producer reconciliation

### 4.1 Current source fact: no empty semantic carrier

`src/pcg/callable_signature.rs:19-27`:

```rust
pub enum SemanticObject {
    Unit,
    I64,
    Bool,
    Callable(CallableEntrySignatureId),
    Product(SmallVec<[SemanticObjectId; 4]>),
    Sum(SmallVec<[SemanticObjectId; 4]>),
}
```

There is no `Never` or certified empty value space. `Unit` is inhabited and is
not endpoint evidence. Empty structural collections are not accepted as proof
of semantic emptiness by this contract.

### 4.2 Current source fact: no MonoCat endpoint node

`src/pcg/mono_cat_node.rs:9-90` begins the current exhaustive MonoCat variants:
categorical composition/product/sum combinators, `CatPrimitive`, static
evidence operation, constants, closure helpers, and calls. The remainder adds
iteration/capture/drop/RC/metadata machinery. There is no semantic
`Panic`, `Trap`, `Unreachable`, `Never`, or divergence node.

### 4.3 Current source fact: no semantic endpoint primitive

`src/pcg/primitive.rs:9-41` contains integer, Boolean, `OptionMap`, and
`VectorMap` identities only. Its header explicitly makes `PrimitiveId` the
stable semantic identity used after the Surface/Cat boundary.

### 4.4 Current source fact: legacy spellings are rejected

The older binding layer still maps `loom_panic` to `Intrinsic::Panic`
(`src/pcg/phases/binding.rs:39-46`), and categorical elaboration maps it to the
string primitive `panic` (`src/compiler/categorical_elaboration.rs:980-999`).
However, monomorphization at `src/compiler/monomorphization.rs:190-193`
requires:

```rust
PrimitiveId::from_source_name(name)
    .ok_or_else(|| anyhow!("unknown primitive '{name}'"))?
```

`PrimitiveId` has no `panic` or `print` identity. Therefore these spellings are
legacy/unreachable source, not current semantic authority. EA-3E does not
restore them.

### 4.5 Current source fact: static evidence is erased

`src/compiler/evidence.rs:461-490` validates that no
`CatEvidenceOperation` survives and fails with
`StaticEvidenceReachedCallableMaterialization` otherwise. Current EA-3 has no
retained proposition/decision record that can prove an arm empty. Ordinary
Boolean values and constant folding cannot fill that gap.

### 4.6 Frozen classification

No source-reachable, sealed, target-independent production endpoint witness
exists. The V1 positive registry is empty. This is a deliberate authority
result, not missing implementation hidden by the contract.

## 5. Current operational authority excerpts

### 5.1 Totality and recoverable failure

`src/compiler/effect_audit.rs:48-76`:

```rust
pub enum OrderedFailureExpr {
    Empty,
    Case(RecoverableFailureIdentity),
    PrioritizedCases(Box<[RecoverableFailureIdentity]>),
    Seq(Box<[OrderedFailureExpr]>),
    Choice(Box<[OrderedFailureExpr]>),
    Repeat(Box<OrderedFailureExpr>),
    RecursiveScc { scc: OperationalSccFingerprint, body: Box<OrderedFailureExpr> },
    UnknownOrdered,
}

pub enum Totality {
    ProvenTotal,
    StatusPartial,
    GeneralRecursive,
    Unknown,
}
```

These types record recoverable status behavior and termination knowledge. None
proves unconditional noncontinuation. In particular, `StatusPartial` retains a
success continuation; `GeneralRecursive` says termination is not proven.

### 5.2 Resolved expression authority

`src/compiler/effect_resolution.rs:149-181`:

```rust
pub enum ResolvedOperationalExprNode {
    Local { occurrence: OperationalOccurrenceKey, facts: LocalOperationalFacts },
    Seq(Box<[ResolvedOperationalExprId]>),
    Choice { region: ResolvedOperationalRegionIdentity, arms: Box<[ResolvedOperationalArm]> },
    Invocation { invocation: InvocationRegionIdentity, target: ResolvedInvocationTarget },
    RecursiveMemberInvocation { scc: OperationalSccId, target_member: u32,
                                invocation: InvocationRegionIdentity },
    Control { occurrence: OperationalOccurrenceKey, equation: ResolvedControlEquationId },
}
```

EA-3E overlays this ordered topology. It does not add an endpoint variant to
the frozen arena or mutate it in place.

### 5.3 Control equations

`src/compiler/effect_control.rs:91-114` stores exactly:

```rust
enum ResolvedControlEquation {
    OptionMap(ResolvedOptionTraversal),
    VectorMap(ResolvedVectorTraversalRecurrence),
    Iterate(ResolvedIterateRecurrence),
}
```

Iterate explicitly records the left exit authority, right continuation
authority, and recurrence backedge. This is control structure, not a proof that
the recurrence diverges.

### 5.4 Callback nonreturn

`src/compiler/effect_control.rs:150-175` separates callback success,
recoverable failure, and nonreturn continuations. The current Vector equation
construction at lines 1829-1843 creates:

```rust
on_nonreturn: ResolvedVectorCallbackNonreturn {
    rollback: None,
    publication: None,
}
```

This encodes local resource behavior if that outcome occurs. It does not prove
that a callback, a particular dynamic iteration, or the containing traversal
must take that outcome.

### 5.5 Iterate totality

`src/compiler/effect_control.rs:1503-1525` projects Iterate as `Unknown` when
its step is unknown and otherwise as `GeneralRecursive`, while wrapping
effects, recoverable failures, and resources in `Repeat`. Validation at lines
2718-2747 requires that same conservative totality. This is explicit evidence
against treating Iterate as proven divergence.

### 5.6 Current may-failure indexes

`DefinitionMayFailureIndex` at
`src/compiler/effect_resolution.rs:270-274` contains a canonical set of known
recoverable cases plus `contains_unknown`. The current collector at lines
2771-2877 walks every sequence child; its comment explicitly states that
EA-3C has no sealed nonreturning endpoint authority. EA-3E may derive a refined
index, but the ordered expression remains causal authority.

### 5.7 Current pending obligations

`src/compiler/effect_resolution.rs:276-315` distinguishes:

- `PendingOperationalBoundCheck`;
- `KnownCandidateConformance`, containing candidate identity/summary, exact
  explicit bound, callable/control requirements, originating invocation, and
  optional traversal context;
- `OpenProtocolProvenance`, containing protocol, exact bound, claim origin,
  invocation, and optional traversal context.

EA-3E cannot trust this list as the enumeration of all explicit-bound uses,
because a prior exact comparison may have produced no pending record. The
contract therefore requires reconstruction from all current manifests,
invocations, bindings, and the finalized bounds snapshot.

### 5.8 Current bound relation

`src/compiler/effect_resolution.rs:4183-4216` compares complete effects,
failures, totality, and resources. Exact expressions are required unless the
bound is explicitly unknown; totality has its stated partial order. Endpoint
refinement changes the actual summary, so a complete refined use must be
re-compared and an equation-dependent use must get a fresh obligation.

## 6. Rejected downstream-only mechanisms

| Mechanism | Source evidence | Why rejected |
|---|---|---|
| LIR `Trap`, `AbortInvalidSumTag`, `Unreachable` | `src/lir/inst.rs:276-305` | Physical IR terminals exist after semantic phases and cannot prove source semantics backward. |
| Ownership terminal policy | `src/lir/ownership_validator.rs:4920-5030` | Cleanup/status/fatal policy is a physical ownership authority, not EA-3 evidence. |
| Backend-legal terminals | `src/lir/backend_legal.rs:1305-1312` | Backend representation is target/lowering authority. |
| Native trap status | `src/codegen/native_jit/artifact.rs:45-61,1643-1661` | Runtime execution outcome is downstream and target-specific. |
| Corrupted-tag abort evidence | `src/codegen/native_jit/fatal_evidence.rs`, `runtime.rs`, `emitter.rs` | Defensive runtime invariant handling does not establish semantic endpoint reachability. |
| Interpreter trap/exhaustion | `src/lir/interpreter.rs:642-657` and interpreter budgets | Execution-engine behavior cannot mint a semantic witness. |
| Optimizer trap summaries | reassociation/e-graph helper records | Rewrite-safety metadata is not proposition-backed occurrence authority. |

The contract also rejects absence of `Return`, SCC shape, finite equation
representation, source names, and digest-only records.

## 7. Proposed EA-3E authority summary

### Current source fact retained

- exact `Ea3dReadyOperationalProgram` and its route;
- resolved ordered expression/control arenas;
- canonical topology/SCC/bound snapshots and occurrence domain;
- operational summaries, completeness requirements, may-failure indexes, and
  current pending obligations.

### Proposed contract-only authority

- distinct collision-checked production and fixture profile identities;
- exact current-artifact witness registry (empty in production V1);
- separate source-witness IDs and derived-proof IDs;
- exact flat must-analysis algebra with private `Unresolved` bottom;
- payload-complete, proof-independent `EndpointConclusionKey` authority;
- finite semantic support hypergraph and simple-proof restriction;
- well-founded `(height, canonical unique-node count, bytes)` proof selection;
- bounded, interned, acyclic, canonical selected-proof DAG;
- separate reachability, continuation, and multi-path endpoint-outcome types;
- immutable occurrence/equation overlay;
- refined ordered projections and all-definition may-failure indexes;
- separate explicit-bound declaration/use sets, complete use decisions, and
  obligation applicability;
- exact production V1 equality with all retained EA-3D semantic content;
- one crate-private provisional ready artifact after slice C.

### Fixture-only authority

- `#[cfg(test)]` fixture profile whose bytes enumerate exact fixture producers;
- sealed fixture witnesses/proofs for unreachable regions, unconditional
  noncontinuation, fatal endpoints, and divergence;
- visibly unchecked profile capability unavailable to production;
- cross-artifact, collision, tampering, scoping, propagation, and lifecycle
  tests.

### Deferred EA-4 authority

- operational-bound obligation discharge;
- claim-origin proof truth;
- final canonical completed-summary bytes/identity;
- `EffectAuditedMonoCatProgram` publication.

## 8. C1 fact and proof authority requiring adversarial review

### 8.1 Exact fact algebra

Internal `Unresolved` is private and unpublishable. Published domains are:

```text
Reachability: Unknown | MayExecute | ProvenUnreachable(EndpointProofId)
Continuation: Unknown | MayContinue | ProvenNoContinuation(EndpointProofId)
```

The order is `Unresolved < Unknown < each conclusive alternative`. The two
conclusive alternatives in each domain are incomparable; deriving both at one
coordinate is a structured contradiction. Transfer functions inspect their
complete predecessor/arm domains before publishing conclusive facts.

Choice continuation excludes exact unreachable arms, chooses `MayContinue` if
any remaining arm may continue, otherwise `Unknown` if any remains unknown,
otherwise aggregate no-continuation when every remaining arm is proven. With
no remaining arm, the region is proven unreachable and no independent
continuation is fabricated.

For a sequence, `MayContinue` makes the suffix `MayExecute`, `Unknown` makes it
`Unknown`, and proven no-continuation derives exact suffix unreachability while
retaining every prefix observation.

### 8.2 Source witnesses versus derived proofs

`EndpointWitnessId` names accepted producer evidence only.
`EndpointProofId` names a current-artifact derived conclusion. The minimum
grammar covers base witness, sequence suffix, choice no-continuation, region
unreachable, call propagation, and control propagation.

Every aggregate positive conclusion covers every relevant non-unreachable
alternative and is rooted in one or more accepted source witnesses.

### 8.3 C2 finite proof normal form

Every proof-bearing fact has a complete proof-independent key:

```text
EndpointConclusionKey {
    Reachability | Continuation | EndpointOutcome,
    ProvenUnreachable
        | ProvenNoContinuation
        | ProcessFatal(exact FatalEndpointIdentity)
        | ProvenDivergence,
    exact stable occurrence/region,
    exact StableControlOutcomeIdentity when applicable,
}
```

The key contains the complete proof-free semantic content of the conclusion,
not merely its variant tag. `StableControlOutcomeIdentity` identifies the
control/outcome coordinate and does not replace `FatalEndpointIdentity`. Any
future payload-bearing conclusion includes its complete canonical payload
identity. Distinct payload identities produce distinct keys even at the same
domain, coordinate, and control outcome; a proof for one payload cannot
substitute for another. Canonical key bytes include complete payload bytes and
equal compact digests with unequal bytes fail closed.

The same key may occur at most once on any root-to-leaf premise path. A
propagation step that reintroduces an ancestor key is a cyclic detour and
creates no candidate, even when witness-rooted.

EA-3E first solves finite semantic facts, then constructs a finite support
hypergraph of derivation-rule instances between conclusion keys. Support edges
are rules such as base witness, call/control propagation, sequence suffix, or
an aggregate with its complete fixed arm set. They are not expansions between
previously created proof nodes.

From that finite support authority, EA-3E extracts a simple proof and ranks it:

```text
BaseWitness height = 0
Derived height = 1 + max(premise heights)

selection rank = (
    derivation height,
    canonical unique-node count,
    complete canonical proof bytes,
)
```

Every premise has smaller height. The node count is the number of distinct
complete-content nodes reachable after maximal content interning, independent
of physical duplication/sharing. Bytes break only finite ties. Worklist,
allocation, insertion, interning, and initial sharing order have no authority.

The node-count component is minimized over the complete rooted canonical DAG
and is not necessarily additive across premises. A locally larger premise
alternative may share content with a sibling and yield the smaller whole-root
DAG. Per-conclusion local minimization is authoritative only when the algorithm
proves that it preserves the global rooted-DAG minimum. Bounded exhaustive
extraction, dynamic programming with canonical reachable-node-content sets, or
another exact method is permitted; an ordinary scalar shortest-hyperpath cost
that ignores cross-premise sharing is not.

Independent validation reconstructs key simplicity, exact heights/counts,
accepted roots, full aggregate coverage, canonical ordering, and minimum rank,
including proof that no globally smaller rooted proof DAG was omitted rather
than merely checking that every premise proof was locally minimal.

### 8.4 Production versus fixture profiles

`ProductionEndpointProfileV1` canonically declares an empty producer registry
and reconstructs zero accepted source witnesses. Production entry accepts only
that identity. The distinct `#[cfg(test)]` `FixtureEndpointProfileV1`
enumerates exact fixture producers and is accepted only through its unchecked
fixture capability. Fixture profiles, witnesses, proofs, serialized forms, or
wrapped artifacts are structurally rejected by production entry. The profiles
may share the propagation implementation but cannot share identity or
authority.

### 8.5 Multi-path endpoint outcomes

Endpoint outcomes form an occurrence/region-scoped derived expression with
`Empty`, `Outcome`, `Seq`, ordered `Choice`, `Repeat`, callable/control equation
references, and `Unknown`. It remains a projection of EA-3D, never an
independent graph. Fatal/divergence outcomes require proofs and remain distinct
from recoverable failure and `Totality`.

### 8.6 Exact production identity

The empty production registry requires complete equality for ordered effects,
recoverable failures, resources, `Totality`, completeness, all-definition
may-failure indexes, and applicable pending obligations. Inapplicable uses are
empty. Counts or digest equality are insufficient; any semantic difference is
an EA-3D/EA-3E reconstruction contradiction.

## 9. Complete bound-use reconstruction rule

EA-3E distinguishes all sealed `ExplicitBoundDeclarationSet` records from the
occurrence-sensitive `ExplicitBoundUseSet`. It scans the complete actual-use
domain, not the old pending list. Uses come from resolved ordinary calls,
closed candidate arms, open protocol calls, and traversal bindings/arms. The
finalized snapshot is the lookup/provenance table; a declaration alone is not a
use.

Every actual use resolves to exactly one declaration; every recorded use maps
to exactly one current occurrence/arm; one declaration at N occurrences yields
N uses. Unused declarations are accepted and create no comparison or
obligation. No declaration means `MaximalUnknown`, with no bound ID, explicit
use, or bound obligation.

- complete refined summary: rerun `OperationalBoundProfileV1`; exact match is
  immediate, mismatch rejects EA-3E;
- equation-dependent refined summary: build fresh
  `KnownCandidateConformance` with every current callable/control requirement;
- `OpenExplicit`: rebuild exact occurrence-bound provenance;
- `MaximalUnknown`: no synthetic obligation;
- proven-unreachable use: record proof-backed inapplicability for EA-4;
  never call it discharged.

This is the principal place where replaying only an EA-3D pending list would be
unsound.

## 10. Budgets, lifecycle, and atomicity

The contract requires independent limits for source witnesses, conclusion keys,
support hyperedges/premises/construction, simple-proof minimization, proof
nodes, premise edges, proof bytes, interning/reconstruction work, reachability,
continuation, outcomes, fixed-point work, sequence/choice work, equation
references, projections, may-failure, declaration validation, all actual bound
uses, applicability, readiness, and aggregate work. Charging precedes
allocation/publication and uses checked arithmetic.

All traversal, fixed point, validation, canonicalization, and destruction must
be iterative and pass deep accepted and late-failure cleanup crucibles on a
512 KiB stack. Analysis exhaustion is a compiler error, not `LoomStatus`.

Failure injection covers nineteen boundaries from input validation through
fact solving, support extraction, proof minimization/reconstruction, and final
sealing. No partial authority escapes.

### 10.1 Future producer versioning

A future production positive endpoint producer triggers coordinated review of
the endpoint profile, paired EA-1 semantics identity, operational-summary
schema, operational-bound profile, preparation snapshot interpretation, and
EA-4 completed-summary grammar. A profile-only bump is forbidden when the new
program-visible outcome is absent from current contract dimensions.

### 10.2 Revised crucible inventory

The contract now requires 118 crucibles: the original 73, 37 C1 cases, and eight
C2 cases covering finite recursive support, repeated-key rejection, exact
heights, payload-complete fatal conclusions, global rooted-DAG minimization,
and selection invariance under worklist/allocation/interning/sharing
perturbations.

## 11. Current provisional-authority firewall

Current pipeline code at `src/compiler/pipeline.rs:507-530` proceeds from
evidence erasure through semantic signatures, callable materialization,
optimization, target signing, classification, and SSA lowering. It does not
yet route through EA-3 provisional authority. This limitation is preserved.

The new type is crate-private, has no downstream consumer, and is not published
until slice C. EA-4 remains the only route to final EffectAudit authority.

## 12. Implementation sequence and review stops

1. **EA-3E-A:** distinct profiles, empty production registry, exact fact
   algebra, conclusion keys, finite support extraction, well-founded simple
   proof DAG, fixture capability, multi-path outcomes, and exact production
   identity. Stop for review.
2. **EA-3E-B:** bounded sequence/choice/call/control propagation and refined
   projections/indexes. Stop for review.
3. **EA-3E-C:** complete bound-use reconstruction, applicability, independent
   readiness, sole provisional publication. Stop for review.

Do not combine EA-3E-C with EA-4.

## 13. Adversarial questions

1. Does any current semantic producer contradict the empty V1 registry?
2. Can a test-only witness become production-reachable through visibility,
   feature, fixture deserialization, or generic constructor leakage?
3. Can a fixture profile, witness, or proof be substituted for production?
4. Can callable/control fixed-point propagation generate a positive state
   without a base witness?
5. Is the support domain finite semantic rule instances rather than expanded
   proof candidates?
6. Can any root-to-leaf premise path repeat a conclusion key?
7. Are height, maximally interned unique-node count, and canonical bytes
   reconstructed and minimized in that order?
8. Does physical sharing or worklist/allocation/interning order change the
   selected proof?
9. Can local premise minimization miss the globally minimum maximally interned
   rooted DAG when sibling premises share canonical nodes?
10. Can distinct fatal payload identities collapse into one conclusion key?
11. Does every aggregate proof cover every relevant alternative?
12. Does any choice join confuse unreachable with reachable fatal?
13. Can callback-local nonreturn escape its outcome or traversal coordinate?
14. Can exact EA-3D base authority be detached, cloned as proof, or mutated?
15. Does complete bound-use enumeration cover immediate matches that have no old
   pending record?
16. Can an unused declaration fabricate a use or obligation?
17. Is proof-backed inapplicability clearly distinct from EA-4 discharge?
18. Are canonical identities independent of arena IDs, allocation order, map
   iteration, target, ABI, representation, and physical pointers?
19. Can a support/proof cycle, oversized DAG, or deep graph bypass a meter/stack
    bound?
20. Can failure after a late refinement publish partial authority?
21. Does production V1 preserve complete EA-3D semantic equality?
22. Does any production pipeline consumer accept the provisional artifact?

## 14. Requested verdict vocabulary

Reviewers should return one of:

- **GO** — the contract is implementable without amendment;
- **GO WITH BOUNDED CONTRACT CORRECTIONS** — list exact edits before EA-3E-A;
- **NO-GO** — identify a source contradiction, unsound authority seam, or
  phase-boundary failure.

No production implementation is authorized by the existence of this review
package alone.
