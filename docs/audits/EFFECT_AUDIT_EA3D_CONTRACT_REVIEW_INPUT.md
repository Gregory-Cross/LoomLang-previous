# EffectAudit EA-3D Contract Review Input

Review target: `docs/compiler/EFFECT_AUDIT_EA3D_CONTROL_RESOLUTION.md`

Source authority: `loom-v0.3.2-ea3p` / `83f6152`

Checkpoint kind: EA-3D-C1 bounded documentation correction; production code
unchanged

Requested decision: approve, request bounded contract correction, or identify
a source contradiction that blocks EA-3D-A. Production EA-3D implementation is
not part of this package.

## 1. Authority classification

| Material | Classification |
| --- | --- |
| `83f6152` source and frozen EA-3P docs | current implementation fact |
| W1-CM V4 topology, EA-1 facts, EA-2 structure, EA-3B V2 | current semantic authority consumed by EA-3D |
| `EFFECT_AUDIT_EA3D_CONTROL_RESOLUTION.md` | proposed normative EA-3D authority |
| vector/option physical pilot modules | bounded implementation evidence, not language primitive authority |
| EA-3E endpoint refinement | deferred |
| EA-4 obligation discharge and audited publication | deferred |

The review must not use pre-EA-3P-C exports as implementation evidence. The
live tagged source and `docs/audits/EFFECT_AUDIT_EA3P_C.md` are authoritative.

## 2. Reconciliation verdict

No material control-semantic contradiction was found.

The current sources agree that OptionMap invokes no callback on None and one
callback on Some; VectorMap attempts destination allocation before an ordered
zero-or-more callback traversal, rolls back the initialized prefix only on a
recoverable callback failure, and publishes only after success; and CatIterate
implements `step: S -> A + S`, with left exit and right continuation.

Three bounded gaps are deliberately recorded:

1. `semantic_signature::infer_primitive` refuses to treat OptionMap or
   VectorMap as scalar primitives. Current traversal tests install exact
   semantic signatures explicitly.
2. the normal SSA primitive lowering has no OptionMap/VectorMap arm. The
   physical vector-map and option-fusion pilots are separate from the normal
   language primitive path;
3. the CatIterate SSA exit block currently creates one parameter from the first
   return ABI component. The semantic recurrence is authoritative, but
   general multi-component result lowering is not currently established.

These are implementation incompleteness, not contradictory operational
meanings. The proposed EA-3D contract does not claim to close them.

The first adversarial review of `8294ec5` approved that source reconciliation
and phase architecture but found four contract ambiguities. C1 freezes one
callback binding per traversal execution, distinguishes finite-carrier from
potentially unbounded recurrence, consumes VectorMap intrinsic facts exactly
once in the correlated control frame, and carries control-equation coordinates
through completeness and pending obligations. It also removes the nonexistent
current Iterate termination-certificate route.

## 3. Current EA-3P publication entry

Source: `src/compiler/effect_preparation.rs:918-1057`

The owning session finalizes bounds, builds EA-2 and EA-3B V2, scans and
validates the complete control inventory, constructs either the private
control-freedom witness or a nonempty prepared control route, then publishes:

```rust
pub(crate) fn resolve(self) -> Result<Ea3ResolutionOutcome, EffectPreparationError> {
    match self.prepare_control_route(Ea3pControlPreparationBudgets::default())? {
        Ea3pPreparedControlRoute::ControlFree(prepared) => {
            let ready = resolve_ea3c_from_prepared(prepared)?;
            Ok(Ea3ResolutionOutcome::Complete(ready))
        }
        Ea3pPreparedControlRoute::RequiresControl(prepared) => {
            Ok(Ea3ResolutionOutcome::RequiresControlResolution(prepared))
        }
    }
}
```

The excerpt is normalized for brevity; the committed implementation preserves
the concrete error conversion.

## 4. Sealed route and inventory schemas

Source: `src/compiler/effect_preparation.rs:178-294`

```rust
enum PreparedTraversalKind { OptionMap, VectorMap }

struct PreparedTraversalOccurrence {
    occurrence: Ea2OccurrenceRef,
    traversal_site_ordinal: u32,
    kind: PreparedTraversalKind,
    callback_component_path: Box<[u16]>,
    protocol: TopologyBoundProtocolRef,
    source_scc: OperationalSccId,
    source_member: u32,
    disposition: PreparedTraversalDisposition,
}

struct PreparedIterationOccurrence {
    occurrence: Ea2OccurrenceRef,
    iteration: CallableIterationId,
    step: Ea2OccurrenceRef,
    relative_step_path: Box<[u16]>,
    capture_components: u16,
}

struct CompleteControlInventory {
    traversals: Box<[PreparedTraversalOccurrence]>,
    iterations: Box<[PreparedIterationOccurrence]>,
    retained_path_ordinals: usize,
}

pub(crate) struct Ea3dPreparedOperationalProgram {
    common: Ea3pPreparedCommon,
    inventory: CompleteControlInventory,
}

pub(crate) enum Ea3ResolutionOutcome {
    Complete(Ea3cReadyOperationalProgram),
    RequiresControlResolution(Ea3dPreparedOperationalProgram),
}
```

The fields are private, the route is move-only, and preparation rejects an
empty control-bearing inventory. `PreparedTraversalDisposition` is either an
ordered closed arm list with exact internal/external resolution or one exact
open dependency ordinal.

## 5. Current EA-3C ready authority

Sources:

- `src/compiler/effect_resolution.rs:338-378`
- `src/compiler/effect_resolution.rs:720-778`
- `src/compiler/effect_resolution.rs:1264-1430`

```rust
pub(crate) struct Ea3cReadyOperationalProgram {
    prepared: Ea3pControlFreePrepared,
    resolved: RecursivelyResolvedOperationalProgram,
}
```

The sole production constructor consumes `Ea3pControlFreePrepared`, validates
the control-freedom witness and exact retained authorities, invokes the shared
recursive resolver, checks pending/aggregate/validation budgets, validates the
complete current artifact, and constructs the ready value only at the final
success edge.

`RecursivelyResolvedOperationalProgram` retains the resolved expression arena,
definition summaries, by-definition index, bounds, SCC authority, equation
sets, internal/external/protocol manifests, all-definition may-failure indexes,
and pending checks/obligations.

EA-3D Route A must wrap this exact object. Route B must reuse its production
invariant engine without constructing this control-free-only type and patching
it later.

## 6. Primitive identity and signature evidence

### 6.1 Primitive identity

Source: `src/pcg/primitive.rs:35-40,74-102,105-166`

```rust
OptionMap,
VectorMap,

// Both are semantic arity two.
PrimitiveId::OptionMap | PrimitiveId::VectorMap => 2
```

Both source names are registered. Comments explicitly call OptionMap a
privileged allocation-neutral traversal identity and VectorMap the exact
language-level vector map identity. Neither is emitted as a scalar primitive.

### 6.2 Exact callback protocol authority

Source: `src/compiler/callable_materialization.rs:885-920`

```rust
let callable_object = match objects.get(signature.source) {
    Some(SemanticObject::Product(fields)) if fields.len() == 2 => fields[0],
    _ => return Err(MissingTraversalCallableInput { ... }),
};
let protocol = match objects.get(callable_object) {
    Some(SemanticObject::Callable(protocol)) => *protocol,
    _ => return Err(MissingTraversalCallableInput { ... }),
};
```

The exact callback domain and codomain live in that protocol. EA-3D must not
substitute a hard-coded `A -> B` or derive a protocol from a display name.

### 6.3 Current semantic-signature limitation

Source: `src/compiler/semantic_signature.rs:1230-1251,1347-1349`

```rust
PrimitiveId::OptionMap | PrimitiveId::VectorMap => {
    bail!("collection map is a traversal-evidence identity, not a scalar primitive")
}
```

This is why the EA-2/W1 controlled fixtures install exact traversal signatures.
EA-3D consumes those sealed signatures; it does not broaden signature
derivation.

## 7. W1-CM traversal and Iterate authority

Sources:

- `src/pcg/callable_topology.rs:125-145,245-263`
- `src/compiler/callable_materialization.rs:552-564`
- `src/compiler/callable_materialization.rs:1821-2150`
- `src/compiler/callable_materialization.rs:7426-7480`

`CallableIteration` records owner, exact MonoCat occurrence node, exact step,
and capture-component count. `CallableTraversalInvocation` records owner,
primitive node, structural occurrence, callback component path, primitive,
protocol, and Closed/Open candidate knowledge.

Candidate recovery is occurrence-based; a shared traversal node can have
different flows at different structural paths. Candidate arms have canonical
dense W1 order. Calls reachable through Iterate steps participate in the
language-call SCC graph, while Iterate itself remains loop topology rather than
a fabricated invocation.

## 8. EA-1 facts

Source: `src/compiler/effect_audit.rs:427-491`

```rust
OptionMap => (empty(), OperationalComposition::OptionTraversal),

VectorMap => (
    OperationalSummary {
        failure: StatusPartial([AllocationFailure]),
        resources: Seq([
            VectorDestinationAllocationAttempt,
            Choice([AllocationFailure, Empty]),
        ]),
        ..empty()
    },
    OperationalComposition::VectorTraversal,
),
```

The concrete types use `FailureAndTotalitySummary` and
`ResourceObservationExpr`; the excerpt makes the exact order legible without
changing it. Allocation attempt/failure is local primitive authority and must
not be duplicated by EA-3D.

## 9. EA-2 structural authority

Sources:

- `src/compiler/effect_structure.rs:123-171`
- `src/compiler/effect_structure.rs:552-735`
- `src/compiler/effect_structure.rs:922-984`
- `src/compiler/effect_structure.rs:1411-1518`

```rust
TraversalStructure::OptionMap {
    region,
    none_arm,
    some_arm,
    callback,
    callback_cardinality: AtMostOnce,
}

TraversalStructure::VectorMap {
    allocation_failure,
    allocation_success,
    callback_failure,
    callback_success,
    callback,
    callback_cardinality: RepeatZeroOrMore,
    rollback_on_callback_failure: InitializedPrefixRollback,
    publication_on_success: ResultPublication,
}

OperationalStructureExpr::Iterate {
    occurrence,
    iteration,
    step,
}
```

All traversal outcomes share their occurrence-sensitive structural region.
The tests prove None/Some callback cardinality, correlated allocation and
callback outcomes, rollback/publication identities, and retention of symbolic
calls inside Iterate steps without SCC resolution in EA-2.

## 10. CatIterate producer, signature, and lowering

### 10.1 Producer and semantic shape

Sources:

- `src/pcg/cat_node.rs:62-70`
- `src/pcg/mono_cat_node.rs:99-106`
- `src/compiler/categorical_elaboration.rs:442-465`
- `src/compiler/monomorphization.rs` Cat Iterate conversion

Both graph layers state:

```text
step: State -> Result + State
inl(result) terminates
inr(state) iterates
```

Categorical elaboration recognizes a tail-recursive function and constructs an
Iterate node before currying the callable helper.

### 10.2 Semantic signature

Source: `src/compiler/semantic_signature.rs:1230-1251`

```rust
let state = parameter_tuple(flattened_input[capture_count..].to_vec());
solver.unify(step_result, Sum([result, state]))?;
result
```

The implementation rejects an input with no state suffix after the capture
prefix.

### 10.3 SSA and LIR behavior

Sources:

- `src/compiler/ssa_lowerer.rs:3992-4066`
- `src/compiler/ssa_lowerer.rs:4082-4300`
- `src/lir/interpreter.rs:567-694`
- `tests/lir_golden.rs:182-205` and the Iterate fixture goldens

SSA constructs a loop block carrying the complete input, passes the invariant
capture prefix before the right payload on continuation, sends left payload to
the exit block, and validates continuation payload arity/type. Generic sum
lowering switches on the materialized sum tag and treats other tags as a
corrupted runtime invariant.

The post-loop block currently takes the first return ABI component and rejects
an empty result ABI. This is the physical result-shape limitation recorded in
the contract.

The LIR interpreter has generic Jump/Branch/Switch execution. It does not
reinterpret CatIterate. Native execution, where reachable, consumes the same
validated lowered CFG.

## 11. Normal traversal lowering boundary

Sources:

- `src/compiler/primitive_semantics.rs:226`
- `src/compiler/ssa_lowerer.rs:3224-3321`
- `src/codegen/native_jit/vector_map_consumed_kernel.rs`
- `src/codegen/native_jit/managed_vector_map_kernel.rs`
- `src/compiler/option_fusion.rs`

Constant evaluation returns `Unsupported` for OptionMap and VectorMap. The
normal SSA primitive match has no traversal arm and returns
`UnsupportedMorphism`. The native map kernels and option-fusion machinery are
bounded pilots with their own plan types and tests. The EA-3D contract cites
them only to prevent accidental claims that EA-3D provides physical lowering.

## 12. Existing pending obligations

Source: `src/compiler/effect_resolution.rs:271-284,1264-1430`

```rust
enum PendingOperationalBoundObligation {
    KnownCandidateConformance {
        candidate,
        candidate_summary,
        explicit_bound,
        required_equation_entries,
        originating_invocation,
    },
    OpenProtocolProvenance {
        protocol,
        explicit_bound,
        claim_origin,
        originating_invocation,
    },
}
```

Existing readiness validation reconstructs the live candidate, summary,
equation entries, protocol/bound, claim origin, and occurrence. EA-3D extends
the originating coordinate with traversal callback path and arm where
necessary; it does not weaken the relational checks or discharge the records.

C1 requires a canonical duplicate-free union of typed equation requirements:

```text
CallableMember(equation set, member)
Control(resolved control equation)
```

Immediate nonmaximal-bound comparison is legal only for a complete paired
equation-aware summary. Acyclic wrappers inherit nested requirements. A
control-bearing or mixed callable/control candidate creates fresh
KnownCandidateConformance bound to every required coordinate and the exact
occurrence-bound callback binding.

## 13. Existing budget and lifecycle authority

Sources:

- `src/compiler/effect_preparation.rs` `OperationalEncodingLimits`,
  `Ea3pControlPreparationBudgets`, and injected preparation stages
- `src/compiler/effect_resolution.rs:288-337` recursive/prepared resolution
  limits
- `src/compiler/effect_resolution.rs:720-778` aggregate checks and late-failure
  route
- `src/compiler/effect_preparation.rs:4797-4827` bounded-stack lifecycle

Current authority already separates expression, equation member, reference,
dependency, preparation, pending-obligation, validation, and aggregate work.
EA-3D adds independent control-specific limits and retains the 512 KiB
accepted/late-failure lifecycle crucible. Budget exhaustion remains compiler
failure.

## 14. Corrected proposed EA-3D authority

The proposed contract adds one inseparably owned shared control-equation arena
referenced from the existing resolved-expression arena. It does not create
separate effect, failure, resource, or totality graphs.

```text
ResolvedOperationalExprNode::Control(occurrence, equation)

ResolvedControlEquation =
    OptionMap(two correlated arms)
  | VectorMap(allocation prefix + finite callback recurrence)
  | Iterate(capture-invariant finite recurrence)
```

Callback targets reference shared definition summaries, exact recursive member
coordinates, exact topology-bound records, or a scoped maximal unknown. The
control-bearing route builds the current artifact in one combined EA-3C/EA-3D
transaction. The complete route validates and wraps the existing EA-3C result
without invoking EA-3C or creating control authority.

### 14.1 One binding per traversal execution

One `ResolvedTraversalCallbackBinding` retains occurrence, callback path,
protocol, and Closed/OpenExplicit/MaximalUnknown disposition. The binding is
selected once for a runtime traversal invocation. OptionMap invokes it zero or
one time. VectorMap invokes the same selected binding zero or more times; the
candidate arm cannot alternate between elements. Runtime repetition creates no
new selection or obligation.

### 14.2 Recurrence classes and totality

```text
FiniteCarrierTraversal
    OptionMap, VectorMap

PotentiallyUnboundedStateRecurrence
    CatIterate
```

The conservative totality order is:

```text
Unknown > GeneralRecursive > StatusPartial > ProvenTotal
```

OptionMap joins ProvenTotal None with callback-bearing Some. VectorMap joins
its exact-once StatusPartial allocation contribution with callback totality.
The finite carrier equation does not add GeneralRecursive. Iterate contributes
GeneralRecursive and joins it with step/control behavior, so an Unknown step
remains Unknown. Failure cases remain independently visible.

No Iterate termination authority exists in the prepared artifact. EA-3D V1
accepts none and creates no certificate seam.

### 14.3 Vector intrinsic and causal callback outcomes

The VectorMap equation consumes `VectorDestinationAllocationAttempt`,
`AllocationFailure`, and the local StatusPartial contribution exactly once.
Allocation failure has no callback, rollback, or publication. Only successful
allocation enters the callback recurrence. A typed callback invocation owns
success, recoverable-failure, and nonreturn continuations; rollback is reachable
only from recoverable callback failure, and publication only after exhausted
success. The generic local projection cannot emit a second intrinsic summary.

### 14.4 Equation construction and derived indexes

Typed control IDs are reserved in canonical occurrence order, filled exactly
once, and validated before projection. Direct manifests retain source
definition/member, occurrence, control kind, callback path, arm, disposition,
and exact target. May-failure indexing follows control equations without
unrolling and preserves known cases plus an independent unknown flag.

Static nested controls inside Iterate are represented once, but every backedge
semantically re-executes the step and nested behavior. They are never hoisted
out of the recurrence.

## 15. Adversarial questions

Reviewers should answer at least:

1. Does the paired control arena preserve one authority for effects, failures,
   resources, totality, outcome correlation, callback dispatch, and recurrence?
2. Can any pass-through operation change an EA-3C coordinate or obligation?
3. Can Route B publish or observe a partial EA-3C result before control is
   installed?
4. Can a closed mixed candidate set be sorted or split accidentally?
5. Can unknown callback behavior erase the known Option/Vector frame?
6. Does VectorMap distinguish recoverable failure rollback from divergence?
7. Is runtime vector length absent from arena cardinality?
8. Does Iterate preserve capture/state separation and exact left/right meaning?
9. Can a control recurrence be confused with an EA-3B callable SCC?
10. Can runtime repetition duplicate a static obligation?
11. Are old pending records structurally unable to enter Route B?
12. Do all resource limits have independent checked charges and ordinary
    bounded-stack destruction?
13. Can any downstream phase accept `Ea3dReadyOperationalProgram`?
14. Does any contract wording overclaim normal OptionMap/VectorMap lowering or
    multi-component Iterate result lowering?
15. Can any closed VectorMap trace change callback arm between elements?
16. Can generic local projection duplicate VectorMap allocation authority?
17. Does every incomplete summary carry all callable and control coordinates?
18. Does an Unknown Iterate step remain Unknown rather than GeneralRecursive?
19. Can a callback failure outcome be selected without the typed invocation?
20. Can a nested traversal effect be hoisted out of an Iterate recurrence?
21. Do EA-3D-A or EA-3D-B expose any production-ready partial typestate?

## 16. Deferred work

EA-3D does not decide or implement:

- endpoint/nonreturning and fatal-arm refinement (EA-3E);
- pending-obligation discharge, proof provenance, completed canonical summary
  identity, or `EffectAuditedMonoCatProgram` publication (EA-4);
- UsageLinearityAudit or any later semantic/physical phase;
- general collection semantic-signature derivation;
- normal OptionMap/VectorMap SSA lowering;
- general multi-component Iterate result lowering; or
- integration of bounded native vector pilots into the language primitive.

A future termination profile is also deferred. It requires reviewed upstream
prepared-artifact changes, explicit versioned schema, canonical identity and
provenance, exact-artifact binding, preparation validation, and a new contract
revision.

## 17. Expected review outcome

If C1 is approved, implementation begins with EA-3D-A only: private shared
control authority, occurrence-bound callback binding/substitution, and
OptionMap resolution. It publishes no production-ready typestate. EA-3D-B and
EA-3D-C remain gated by review; only C may publish
`Ea3dReadyOperationalProgram`. Any concrete source evidence contradicting this
package reopens the contract; speculative physical implementation preferences
do not.

The corrected contract contains 93 numbered mandatory crucibles. Items 63-93
are the explicit C1 callback-binding, totality, Vector intrinsic,
equation-completeness, causal-correlation, failure-index, and API-firewall
expansion.
