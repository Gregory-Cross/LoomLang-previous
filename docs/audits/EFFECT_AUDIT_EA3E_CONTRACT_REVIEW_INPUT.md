# EA-3E Contract Adversarial Review Input

Checkpoint: EA-3E endpoint reachability and nonreturning refinement contract

Repository: `C:\Users\gregg\Loom-release-repair`

Authority commit and tag: `5da7b36ff82179f54d46bf8055b7f70155f7a8ef` / `loom-v0.3.2-ea3d`

Production Rust changes in this checkpoint: none

## 1. Review question

Does `docs/compiler/EFFECT_AUDIT_EA3E_ENDPOINT_REFINEMENT.md` define a
fail-closed, target-independent, bounded endpoint-refinement pass without
inventing an endpoint producer, weakening EA-3D, or intruding into EA-4?

The most important current-source conclusion is:

> EA-3E V1 has an empty production positive endpoint-witness set. When the pass
> is implemented, current production artifacts will pass through
> conservatively. Positive behavior will be exercised only by visibly
> unchecked `#[cfg(test)]` sealed fixtures.

Reviewers should reject the contract if any source excerpt below actually
constitutes a source-reachable target-independent positive endpoint witness,
or if any downstream physical terminal has been imported backward.

## 2. Authority classifications

| Authority kind | Meaning in this package |
|---|---|
| Current source fact | Directly observed at `5da7b36`; implementation exists now. |
| Proposed EA-3E authority | Contract-only design; no production type or pass exists yet. |
| Fixture-only witness | Future `#[cfg(test)]` capability for testing positive refinement; never production authority. |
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

- versioned collision-checked `EndpointSemanticsProfileIdentity`;
- exact current-artifact witness registry (empty in production V1);
- separate reachability, continuation, and endpoint-outcome types;
- immutable occurrence/equation overlay;
- refined ordered projections and all-definition may-failure indexes;
- complete bound-use decisions and obligation applicability;
- one crate-private provisional ready artifact after slice C.

### Fixture-only authority

- `#[cfg(test)]` sealed witnesses for unreachable regions, unconditional
  noncontinuation, fatal endpoints, and divergence;
- visibly unchecked constructor unavailable to production;
- cross-artifact, collision, tampering, scoping, propagation, and lifecycle
  tests.

### Deferred EA-4 authority

- operational-bound obligation discharge;
- claim-origin proof truth;
- final canonical completed-summary bytes/identity;
- `EffectAuditedMonoCatProgram` publication.

## 8. Refinement rules requiring adversarial review

1. A sequence suffix is removed only after an exact
   `ProvenNoContinuation`; all prefix observations remain.
2. A recoverable failure or possible nonreturn on one outcome does not remove
   continuing outcomes.
3. Exclusive arms are independently scoped; a reachable fatal arm is retained
   as fatal, not deleted as unreachable.
4. A choice is no-continuing only when every reachable arm is no-continuing and
   none is unknown/may-continue.
5. Closed-call propagation requires complete callable/control equations and an
   accepted base witness. Fixed points cannot manufacture a witness.
6. `OpenExplicit` and `MaximalUnknown` yield no endpoint evidence in V1.
7. Option None and empty/exhausted Vector routes prevent callback-local
   nonreturn from becoming a global barrier.
8. Iterate left exit remains normal; recurrence is not divergence evidence.
9. Failures in a pruned suffix leave the refined may-failure index; failures
   before a barrier remain.
10. `GeneralRecursive` is not upgraded to `ProvenTotal` solely by pruning.

## 9. Complete bound-use reconstruction rule

EA-3E scans the complete current explicit-bound use domain, not the old pending
list. It reconstructs uses from topology candidate/call manifests, resolved
invocations/dependencies, traversal bindings/arms, and the finalized bound
snapshot.

- complete refined summary: rerun `OperationalBoundProfileV1`; exact match is
  immediate, mismatch rejects EA-3E;
- equation-dependent refined summary: build fresh
  `KnownCandidateConformance` with every current callable/control requirement;
- `OpenExplicit`: rebuild exact occurrence-bound provenance;
- `MaximalUnknown`: no synthetic obligation;
- proven-unreachable use: record witness-backed inapplicability for EA-4;
  never call it discharged.

This is the principal place where replaying only an EA-3D pending list would be
unsound.

## 10. Budgets, lifecycle, and atomicity

The contract requires independent limits for witness count, reachability,
continuation, fixed-point work, sequence/choice work, equation references,
projection, may-failure, all explicit-bound uses, applicability, readiness,
and aggregate work. Charging precedes allocation/publication and uses checked
arithmetic.

All traversal, fixed point, validation, canonicalization, and destruction must
be iterative and pass deep accepted and late-failure cleanup crucibles on a
512 KiB stack. Analysis exhaustion is a compiler error, not `LoomStatus`.

Failure injection covers thirteen boundaries from input validation through
final sealing. No partial authority escapes.

## 11. Current provisional-authority firewall

Current pipeline code at `src/compiler/pipeline.rs:507-530` proceeds from
evidence erasure through semantic signatures, callable materialization,
optimization, target signing, classification, and SSA lowering. It does not
yet route through EA-3 provisional authority. This limitation is preserved.

The new type is crate-private, has no downstream consumer, and is not published
until slice C. EA-4 remains the only route to final EffectAudit authority.

## 12. Implementation sequence and review stops

1. **EA-3E-A:** V1 profile, empty production registry, fixture capability,
   three semantic concepts, conservative overlay. Stop for review.
2. **EA-3E-B:** bounded sequence/choice/call/control propagation and refined
   projections/indexes. Stop for review.
3. **EA-3E-C:** complete bound-use reconstruction, applicability, independent
   readiness, sole provisional publication. Stop for review.

Do not combine EA-3E-C with EA-4.

## 13. Adversarial questions

1. Does any current semantic producer contradict the empty V1 registry?
2. Can a test-only witness become production-reachable through visibility,
   feature, fixture deserialization, or generic constructor leakage?
3. Can callable/control fixed-point propagation generate a positive state
   without a base witness?
4. Does any choice join confuse unreachable with reachable fatal?
5. Can callback-local nonreturn escape its outcome or traversal coordinate?
6. Can exact EA-3D base authority be detached, cloned as proof, or mutated?
7. Does complete bound-use enumeration cover immediate matches that have no old
   pending record?
8. Is witness-backed inapplicability clearly distinct from EA-4 discharge?
9. Are canonical identities independent of arena IDs, allocation order, map
   iteration, target, ABI, representation, and physical pointers?
10. Can a deep/irreducible graph overflow the process stack or bypass a meter?
11. Can failure after a late refinement publish a partial derived index?
12. Does any production pipeline consumer accept the provisional artifact?

## 14. Requested verdict vocabulary

Reviewers should return one of:

- **GO** — the contract is implementable without amendment;
- **GO WITH BOUNDED CONTRACT CORRECTIONS** — list exact edits before EA-3E-A;
- **NO-GO** — identify a source contradiction, unsound authority seam, or
  phase-boundary failure.

No production implementation is authorized by the existence of this review
package alone.
