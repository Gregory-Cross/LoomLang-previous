# EffectAudit EA-3D: Traversal and Iterate Control Resolution

Status: contract checkpoint; production implementation not started

Starting authority: `loom-v0.3.2-ea3p` / `83f6152`

Inputs: the sealed `Ea3ResolutionOutcome`, W1-CM V4 callable topology, EA-1
local operational facts, EA-2 structural operational authority, EA-3B V2 SCC
authority, and the single-finalized topology-bound operational-contract
snapshot retained by EA-3P

Output: one internal provisional `Ea3dReadyOperationalProgram`

This document is normative for EA-3D implementation. It does not amend the
frozen EA-3P route-selection contract and does not authorize EA-3E, EA-4, or
publication of `EffectAuditedMonoCatProgram`.

## 1. Source-backed current semantics

The EA-3D contract was reconciled against the source at `83f6152` before the
algorithm was specified. No material contradiction exists among W1-CM, EA-1,
EA-2, and the currently implemented `CatIterate` lowering. Several bounded
implementation gaps remain and are part of the contract rather than being
silently filled in.

### 1.1 Traversal primitive identities

`PrimitiveId::OptionMap` and `PrimitiveId::VectorMap` are privileged semantic
identities with semantic arity two. They are not scalar arithmetic primitives.
The exact callback signature is not hard-coded in `PrimitiveId`.

Current W1 authority requires the traversal node's semantic source to be a
two-field product whose first field is `SemanticObject::Callable(protocol)`.
The retained `CallableEntrySignatureId` is the exact callback domain/codomain
authority. The second product field is the traversal input authority. EA-3D
must consume that exact protocol and must not infer `A -> B` from names,
container layout, or a guessed generic signature.

The controlled fixtures currently exercise `I64 -> I64`. That fixture choice
is not a universal traversal signature.

The ordinary semantic-signature solver deliberately rejects both collection
map identities as scalar primitives, and constant evaluation reports them as
unsupported. The normal SSA `CatPrimitive` path also rejects them. Therefore:

- W1-CM and EA-2 provide current operational-control authority for already
  materialized, explicitly signed traversal nodes;
- the normal source-to-SSA pipeline does not yet provide general OptionMap or
  VectorMap lowering;
- the bounded vector-map and option-fusion pilot modules are implementation
  evidence, not language-level traversal authority; and
- EA-3D resolves operational audit control only. It does not claim source,
  representation, ownership, LIR, interpreter, or native completion.

### 1.2 OptionMap

EA-1 assigns OptionMap no intrinsic semantic effect, recoverable failure, or
resource observation. EA-2 supplies one occurrence-sensitive Option traversal
region with:

```text
None
    callback cardinality = 0

Some
    callback cardinality = exactly 1 at runtime
```

The published EA-2 cardinality is `AtMostOnce` because it covers both arms.
The callback executes only in the Some arm. Closed, open-bound, and
maximal-unknown dispatch retain the same arm correlation. EA-3D must not add an
allocation, rollback, publication, or ownership observation for OptionMap.

Current operational authority does not yet specify a general physical result
layout or allocation strategy. EA-3D records control and callback behavior; it
does not invent data construction semantics.

### 1.3 VectorMap

EA-1 assigns VectorMap an allocation-first intrinsic summary:

```text
effects       = empty
totality      = StatusPartial
known failure = AllocationFailure
resources     = VectorDestinationAllocationAttempt;
                choice(AllocationFailure, no allocation failure)
```

EA-2 refines the successful-allocation branch with an occurrence-sensitive
ordered traversal frame:

```text
allocation attempt
    |
    +-- allocation failure
    |       callback count = 0
    |       no rollback
    |       no result publication
    |
    +-- allocation success
            ordered callback recurrence, zero or more times
                |
                +-- all callbacks succeed
                |       ResultPublication
                |
                +-- recoverable callback failure
                |       InitializedPrefixRollback
                |       no ResultPublication
                |
                +-- callback divergence/nonreturn
                        no success publication
                        no claim of recoverable rollback
```

The known frame remains authoritative around an open or unknown callback.
Unknown callback behavior may widen behavior inside the callback region; it
may not erase the allocation prefix or fabricate unconditional rollback or
publication. Callback order is source traversal order. The compiler never
unrolls by vector length.

The existing physical vector-map pilots implement more detailed ownership
transactions for bounded carriers. Those records are not imported into EA-3D.
Only the resource identities already sealed by EA-1 and EA-2 are authoritative
here.

### 1.4 CatIterate

The current categorical and MonoCat nodes, semantic-signature inference, and
SSA lowering agree on:

```text
step : S -> A + S

inl(A) = exit with result A
inr(S) = continue with next state S
```

The actual step input may be a flattened product containing an invariant
capture prefix followed by the evolving state suffix. `capture_components`
selects the prefix. Signature derivation requires at least one evolving-state
component, unifies the step result with `A + S`, and returns `A`. SSA lowering
passes the capture prefix unchanged on every right/continue backedge.

EA-3D therefore treats captures as invariant recurrence inputs and the suffix
as loop-carried semantic state. It must not infer recurrence identity from the
initial state alone.

The current physical lowerer creates one post-loop block parameter from the
first return ABI component and requires a nonempty result ABI. That is a
current physical implementation limitation. EA-3D may model the exact semantic
`A` authority already present in the typed graph, but it must not claim that
multi-component Iterate result lowering is implemented. The generic LIR
interpreter executes the resulting CFG; it has no independent CatIterate
semantics. No dedicated native-JIT Iterate authority exists beyond lowering
through validated LIR.

Absent a sealed termination witness, every Iterate recurrence has
`Totality::GeneralRecursive`. Finite compiler representation, a known initial
state, resource neutrality, or the absence of a visible failure is not a
termination proof.

## 2. Exact phase boundary

EA-3D consumes exactly one sealed value:

```text
Ea3ResolutionOutcome::Complete(Ea3cReadyOperationalProgram)

or

Ea3ResolutionOutcome::RequiresControlResolution(
    Ea3dPreparedOperationalProgram
)
```

It publishes one crate-private provisional type:

```text
Ea3dReadyOperationalProgram
```

EA-3D owns:

- validation and wrapping of the already-complete pass-through route;
- traversal callback substitution from exact W1/EA-3B authority;
- finite OptionMap, VectorMap, and Iterate control authority;
- one combined control-bearing resolution transaction;
- reuse of the EA-3C arena, equation, projection, dependency, may-failure, and
  readiness invariants;
- fresh current-artifact pending operational-bound obligations; and
- atomic publication of the EA-3D-ready provisional artifact.

EA-3D does not own callback/protocol/call-graph/SCC discovery, candidate
enumeration, modification of W1-CM V4 or EA-3B V2, termination proof,
endpoint/nonreturning refinement, obligation discharge, final canonical
operational identities, or any physical compiler phase.

## 3. Output authority

The conceptual output is:

```rust
pub(crate) struct Ea3dReadyOperationalProgram {
    authority: Ea3dResolvedAuthority,
    readiness: Ea3dReadinessWitness,
}

enum Ea3dResolvedAuthority {
    PassThrough(Ea3cReadyOperationalProgram),
    ControlBearing(ControlResolvedOperationalProgram),
}
```

Names are illustrative; the authority boundary is normative. There is no raw
parts constructor, detached snapshot, route selector, mutable table accessor,
`Default`, `Clone`-based proof minting, serialization constructor, or public
unchecked fixture constructor.

The control-bearing authority inseparably retains:

- the exact preparation coordinate domain;
- the owned materialized program and complete W1-CM V4 topology;
- paired EA-1 and complete EA-2 authority;
- the exact sealed contract snapshot;
- fresh EA-3B V2 plus its source witness;
- the complete nonempty control inventory;
- the shared resolved expression/control arenas;
- all definition summaries and callable SCC equation sets;
- all occurrence-specific control equations;
- member entries and direct dependency manifests;
- one may-failure index for every definition;
- all fresh pending obligations; and
- an independently reconstructed readiness witness.

The pass-through variant retains the exact `Ea3cReadyOperationalProgram` and a
validated no-control disposition. It does not duplicate the resolved data.

## 4. Complete-route pass-through

For `Complete`, EA-3D consumes the exact ready artifact and validates:

1. the sealed complete control-freedom witness;
2. zero EA-2 traversal and Iterate occurrences;
3. zero W1 traversal and iteration authority;
4. zero EA-3B traversal internal, external, and open records;
5. exact topology bytes and fingerprint;
6. all current-artifact pending obligations; and
7. unchanged preparation coordinates.

It then wraps the artifact. It must not rebuild EA-2 or EA-3B, invoke EA-3C,
reconstruct an expression, summary, equation, dependency manifest, or
may-failure index, renumber an ID, translate an obligation, or create a control
node.

Required equality is complete value/content equality, not matching counts or
fingerprints. The pass-through proves:

```text
EA-3C invocations during EA-3D = 0
resolved arena                  = unchanged
summaries/equations/indexes     = unchanged
pending obligations             = unchanged and revalidated
coordinate domain               = identical
```

## 5. Control-bearing atomic transaction

For `RequiresControlResolution`, one owning session consumes the entire
`Ea3dPreparedOperationalProgram`. The transaction does not first publish a
partial EA-3C artifact. It constructs all current definition roots, summaries,
equations, manifests, indexes, control records, obligations, and readiness
facts together.

The implementation must refactor or parameterize the same EA-3C production
engine rather than maintain a traversal-specific copy. The combined resolver
may accept a sealed control-resolution provider, but it may not call the
control-free-only publication entry and patch its result.

The transaction must not rediscover candidates, protocols, calls, SCCs, the
control inventory, EA-2, EA-3B, or bounds. Old arena IDs, summary IDs,
equation IDs, and pending-obligation records cannot enter the result. Any
failure returns no ready artifact and exposes no partial authority.

## 6. Shared resolved control authority

Traversal and Iterate authority must be expressed in the existing resolved
operational arena or an inseparably paired finite control-equation arena. One
per-artifact coordinate domain indexes both.

A conforming design may extend the existing expression language with a narrow
reference:

```text
ResolvedOperationalExprNode::Control {
    occurrence: OperationalOccurrenceKey,
    equation: ResolvedControlEquationId,
}
```

and retain equations equivalent to:

```text
ResolvedControlEquation::OptionMap(ResolvedOptionTraversal)
ResolvedControlEquation::VectorMap(ResolvedVectorTraversalRecurrence)
ResolvedControlEquation::Iterate(ResolvedIterateRecurrence)
```

This paired form is acceptable only when the ready artifact owns both arenas
inseparably and readiness validates every reference bidirectionally. Effects,
recoverable failures, resources, totality, outcome arms, callback dispatch,
and recurrence are projections of this one authority. Four independent
control graphs are forbidden.

Control identity is occurrence-sensitive and includes owner definition,
complete structural path, control kind, and exact prepared-site coordinate.
One shared MonoCat node reached at two paths yields two control identities.
Arena IDs and fingerprints are index hints, not EA-4 canonical identities.

Candidate behavior is referenced through definition summary IDs or exact
equation/member coordinates. Candidate expression trees are never cloned into
each occurrence.

## 7. Callback substitution

For every prepared closed arm, in exact W1 order:

```text
target in active callable SCC
    -> RecursiveMemberInvocation(
           canonical EA-3B target member,
           occurrence + candidate arm
       )

target outside active callable SCC
    -> Invocation(
           shared current definition summary,
           occurrence + candidate arm
       )
```

A mixed candidate set is one ordered heterogeneous choice. No local sorting,
partitioning, deduplication, or ordinal repair is permitted.

For an open callback:

```text
explicit topology-bound record
    -> one scoped invocation of that exact bound
    -> retain bound ID, protocol, callback path, and claim origin
    -> create fresh OpenProtocolProvenance

no explicit record
    -> one scoped maximal-unknown invocation
    -> retain exact TopologyBoundProtocolRef
    -> no synthetic bound and no explicit-bound obligation
```

EA-3D never enumerates an open callback. Every callback node retains traversal
occurrence, callback component path, traversal kind, protocol, optional arm,
exact source definition/SCC relation, and originating structural region.

## 8. OptionMap control construction

One OptionMap occurrence creates one region with exactly two ordered arms:

```text
OptionNone -> empty callback behavior
OptionSome -> exactly one scoped callback dispatch
```

The node-local EA-1 facts occur once before or at the region according to the
shared resolver's existing local-fact rule. Callback success, failure,
divergence, effects, and resources remain inside `OptionSome`. The None arm
cannot acquire callback behavior through projection or conservative widening.

## 9. VectorMap finite recurrence

One VectorMap occurrence creates one finite control equation, independent of
runtime vector length. Its authoritative shape is:

```text
local allocation prefix;
choice {
    allocation_failure: terminate with known allocation failure;
    allocation_success: vector_loop_entry;
}

vector_loop_entry = choice {
    exhausted: ResultPublication;
    element: callback_dispatch; choice {
        callback_success: vector_loop_entry;
        callback_recoverable_failure:
            InitializedPrefixRollback; no publication;
        callback_nonreturn:
            no publication; no recoverable rollback claim;
    }
}
```

This is a finite symbolic recurrence, not runtime unrolling. The empty vector
selects `exhausted` before any callback. The recurrence retains source order.
Known allocation and resource observations are referenced from EA-1/EA-2; they
are not duplicated as unrelated facts.

Unknown callback behavior is scoped at `callback_dispatch`. It cannot replace
the allocation prefix or turn rollback/publication into unordered events.

## 10. Iterate finite recurrence

One structural Iterate occurrence creates one equation equivalent to:

```text
iterate(captures, state) =
    step(captures, state);
    choice {
        inl(result): exit(result);
        inr(next_state): iterate(captures, next_state);
    }
```

Its identity retains owner definition, exact occurrence path, W1
`CallableIterationId`, exact step coordinate, nonempty relative step path,
flattened capture-component count, capture-prefix authority, and evolving-state
authority. Captures do not become state and state does not alias the captures.

Calls and traversals inside the step are resolved once at their static
occurrences. Runtime repetition creates no new expression, dependency, or
obligation. Calls use existing W1/EA-3B call authority; Iterate itself is not a
fabricated language-call edge or SCC member.

Termination remains `GeneralRecursive` unless the prepared artifact already
contains a sealed, versioned termination authority accepted by this contract.
EA-3D records such authority but does not synthesize it. Accepted authority is
limited to a registered trusted primitive rule, verified semantic evidence,
versioned structural theorem, exact finite static bound, or another sealed
registered certificate.

Effects, failures, and resources reachable before the backedge remain visible
even when no return path is proven.

## 11. Callable SCC and control recurrence interaction

Callable SCC coordinates and control recurrence coordinates are distinct
namespaces. The combined finite system may reference both EA-3B member
ordinals and occurrence-specific control equation IDs, but it never merges
them or recursively unfolds either.

The design must support callable recursion containing traversals, callbacks
calling the traversal owner, Iterate steps calling the owner, traversal inside
Iterate, Iterate inside callable recursion, and mixed controls in one callable
SCC. W1-CM/EA-3B remains the only language-call SCC authority.

## 12. Reuse of EA-3C invariants

After control equations are installed, the combined transaction invokes the
same production logic for:

- one definition summary per definition;
- finite recursive member equations and explicit member entries;
- direct internal, external, and protocol dependency manifests;
- one may-failure index per definition;
- projection-completeness classification;
- candidate order and dependency-identity validation;
- pending-obligation construction and validation; and
- final provisional readiness checks.

Definitions without control are resolved in the same transaction. A failure
in any EA-3C or EA-3D invariant publishes nothing.

## 13. Pending operational-bound obligations

All control-bearing-route obligations are reconstructed fresh.

For a known candidate:

- a complete exact summary is compared immediately under
  `OperationalBoundProfileV1`; violation rejects the transaction;
- an equation-dependent summary creates `KnownCandidateConformance` retaining
  the exact traversal occurrence, callback path, candidate arm, W1 candidate,
  canonical definition identity, current summary, current equation set/member,
  and exact explicit bound.

For an open callback with an explicit record, EA-3D creates
`OpenProtocolProvenance` retaining the exact traversal occurrence, callback
path, `TopologyBoundProtocolRef`, bound, and stable claim origin. Missing
records remain maximal unknown and create no obligation.

Calls inside Iterate are ordinary occurrence-bound invocation authority. Static
obligations are not duplicated per runtime iteration. EA-3D validates but does
not discharge any obligation; EA-4 is the only discharge authority.

## 14. Endpoint and downstream firewall

EA-3D cannot invent `Never`, unreachable, fatal, or nonreturning witnesses;
prune arms; discharge contracts; publish canonical completed summaries; or
publish `EffectAuditedMonoCatProgram`. Endpoint refinement belongs to EA-3E.
Proof provenance, obligation discharge, completed canonical operational
identity, and audited publication belong to EA-4.

No UsageLinearityAudit, signing, optimizer, classifier, ownership, LIR,
interpreter, runtime, or backend entry accepts `Ea3dReadyOperationalProgram`.

## 15. Transactionality, budgets, and lifecycle

The production implementation must provide checked independent limits at least
equivalent to:

| Resource | Default ceiling |
| --- | ---: |
| resolved control-expression nodes | 65,536 |
| traversal candidate arms | 65,536 |
| traversal recurrence equations | 16,384 |
| Iterate recurrence equations | 16,384 |
| control-equation references | 262,144 |
| candidate-summary references | 262,144 |
| control projection work | 2,097,152 |
| combined equation-construction work | 2,097,152 |
| may-failure fixed-point work | 2,097,152 |
| pending obligations | 65,536 |
| obligation validation work | 262,144 |
| aggregate EA-3D work | 4,194,304 |

Defaults are implementation-profile constants, not language semantics. Every
charge uses checked arithmetic and has a structured resource-specific error.
The aggregate budget is charged in addition to independent budgets and cannot
hide which independent resource failed.

Traversal and recurrence construction, projection, validation, comparison, and
destruction are iterative and stack-safe. Any recursively owned temporary form
must be rejected before construction, cloning, comparison, or destruction when
it exceeds the inherited depth/node lifecycle limits.

Injectable failure points are required after pass-through validation, first
traversal substitution, callback dispatch, VectorMap frame creation, first
Iterate equation, combined equation construction, summary projection,
may-failure indexing, obligation construction, obligation validation, and ready
sealing. No partial object may escape.

Budget exhaustion is compiler analysis failure, never a Loom runtime status.
A fatal hardware fault is not modeled as recoverable transaction rollback.

## 16. Required crucibles

### Pass-through

1. Empty Complete input passes without rebuilding EA-3C.
2. Direct-call Complete input is byte/content unchanged.
3. Recursive Complete input preserves exact equations and entries.
4. Existing obligations remain identical and revalidate.
5. Pass-through creates zero control expressions/equations.
6. Forged residual traversal or Iterate authority is rejected.

### OptionMap

7. None contains no callback.
8. Some contains exactly one callback.
9. Closed internal callback resolves to the exact recursive member.
10. Closed external callback uses one shared external summary.
11. Mixed closed candidates preserve global W1 order.
12. Open explicit callback retains exact bound and provenance.
13. Missing bound remains scoped maximal unknown.
14. One shared node at two paths creates two control regions.
15. Callback failure and divergence remain confined to Some.

### VectorMap

16. Allocation failure precedes traversal and invokes no callback.
17. Zero-length success publishes without callback invocation.
18. Ordered callback success leads to publication.
19. Recoverable callback failure rolls back initialized prefix and does not
    publish.
20. Callback divergence creates neither success publication nor a false
    recoverable rollback claim.
21. Open unknown callback preserves the known outer frame.
22. Internal, external, mixed, open-bound, and maximal-unknown callbacks work.
23. One shared node at two paths creates two recurrences.
24. A callback cycle with its owner remains finite and uses EA-3B members.
25. Vector length is never unrolled into expression nodes.

### Iterate

26. One Iterate creates one finite occurrence-specific recurrence.
27. One shared Iterate at two paths creates two recurrence identities.
28. Captures stay invariant and state is loop-carried.
29. `inl(A)` exits and `inr(S)` continues exactly as current source specifies.
30. Unbounded iteration without proof is GeneralRecursive.
31. Checked failure before a backedge remains visible.
32. Effects/resources before a backedge remain ordered.
33. Known initial state does not prove totality.
34. Call-free Iterate fabricates no language-call SCC edge.
35. Step calls use existing W1/EA-3B authority.
36. Traversal nested in Iterate resolves once structurally.
37. Iterate nested in callable recursion remains finite.

### Combined resolution

38. Traversal plus Iterate publishes one ready artifact.
39. Traversal callback calling its owner remains finite.
40. Mixed control in a mutual callable SCC remains finite.
41. Every definition receives one summary and may-failure index.
42. No recursive body or vector length is unfolded.
43. EA-3B V1 identity never enters the output.
44. Candidate order is never repaired or resorted.

### Bounds and obligations

45. Complete candidate satisfying its bound passes immediately.
46. Complete candidate violating its bound rejects the transaction.
47. Equation-dependent candidate creates exact KnownCandidateConformance.
48. Open explicit traversal creates occurrence-bound OpenProtocolProvenance.
49. Two occurrences create two obligations.
50. MaximalUnknown creates no explicit-bound obligation.
51. Runtime Iterate repetition does not duplicate a static obligation.
52. Candidate, arm, summary, equation, member, occurrence, protocol, bound,
    origin, and callback-path tampering are rejected independently.
53. Old pending records cannot enter the rebuilt control-bearing result.

### Transaction and lifecycle

54. Every limit passes at exact measured charge and fails one below.
55. Failure after every transaction stage publishes no output.
56. Deep accepted Route B resolves and drops on a 512 KiB stack.
57. Late failure after substantial construction cleans up on that stack.
58. Dynamic-dictionary lifecycle remains fail-closed.

### Firewall

59. No candidate or SCC discovery exists in EA-3D.
60. No later phase accepts Ea3dReadyOperationalProgram.
61. EA-3D publishes no endpoint/fatal refinement.
62. EA-3D discharges no operational-bound obligation.

## 17. Implementation sequencing

Implementation is split into reviewable authority boundaries:

```text
EA-3D-A
    shared control-expression/equation authority
    exact callback substitution
    OptionMap resolution

EA-3D-B
    VectorMap finite recurrence
    correlated allocation/failure/rollback/publication projections

EA-3D-C
    Iterate finite recurrence
    combined EA-3C invariant engine
    pass-through and control-bearing Ea3dReady publication
```

Each slice stops for review. A slice may refine private names, but cannot change
the source-backed semantics, phase ownership, atomic transaction, obligation
authority, or downstream firewall without a new reviewed contract correction.
EA-3D is not combined with EA-3E or EA-4.

## 18. Acceptance rule

EA-3D is complete only when all 62 crucibles and inherited EA-3P/EA-3C tests
pass, independent reconstruction rejects every required tamper, all resource
limits are exact, the bounded-stack lifecycle succeeds, and the result remains
unconsumable by later compiler phases.

Until then `TARGET-PIPE-008` remains `PARTIAL_CURRENT_IMPLEMENTATION` and this
document is contract authority only.
