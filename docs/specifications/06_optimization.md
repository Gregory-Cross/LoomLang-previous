# Optimization

## Navigation

**Previous:** [Runtime & Primitives](05_runtime_primitives.md)

**Next:** [Standard Library](07_stdlib.md)

**Up:** [Loom Specification](LOOM_SPEC.md)

## Status and boundary

Loom's current categorical optimizer is a bounded, typed pilot. It is disabled
unless the `categorical-egraph-pilot` Cargo feature is enabled. It runs after
static evidence resolution and erasure, and before callable materialization,
representation classification, ownership planning, LIR lowering, and native
emission:

```text
EvidenceErasedModule
    -> bounded typed categorical optimization
    -> EGraphOptimizedMonoCatModule
    -> callable/representation/ownership planning
    -> LIR
```

The optimizer consumes semantically settled `MonoCat` regions. It does not
consume surface syntax, unresolved binders, storage instructions, ownership
instructions, recursive regions, or dynamic evidence construction.

The historical greedoid, matroid, entropy, annealing, and automatic functor
fusion proposals are not part of this optimizer. They carry no implementation
status or correctness claim.

## Eligible regions

A pilot region must be:

- pure;
- total under the finalized primitive semantics;
- allocation-neutral;
- ownership-neutral;
- nonrecursive;
- free of dynamic evidence;
- completely and concretely typed.

Unsupported nodes delimit maximal eligible subgraphs. Failure to convert,
optimize, check, validate, or improve a region leaves that region unchanged.

## Typed e-class invariants

Every e-class has one exact semantic signature and one compatible semantic
summary:

```rust
CatEClassData {
    signature,
    effects,
    totality,
    ownership,
    constant,
    provenance,
}
```

The merge firewall rejects different domains, codomains, callable identities,
effects, trap behavior, ownership behavior, and conflicting constants. Typing
is mandatory and is not optional metadata attached after saturation.

The pilot language is limited to identity, composition, products, coproducts,
unit, constants, and selected total I64 primitive applications. `Curry`,
`Eval`, `Fix`, `Iterate`, runtime dictionaries, allocation-changing operations,
and storage/RC instructions are excluded.

## Rewrite authorization

Structural categorical rewrites are registered with stable `LawId` and
`RewriteRuleId` identities. The initial rules are:

```text
id . f                     -> f
f . id                     -> f
fst . fanout(f, g)         -> f
snd . fanout(f, g)         -> g
fanout(fst, snd)           -> id
case(f, g) . inl           -> f
case(f, g) . inr           -> g
```

Constant folding delegates to the shared primitive semantics evaluator used by
the LIR interpreter. A known failure is not folded until the categorical
language can represent its cleanup and status behavior explicitly.

Algebraic rewrites require the exact `ModelId`, accepted `EvidenceId`, evidence
policy, concrete primitive, and side conditions. The first evidence-authorized
rules are monoid left/right units. Static evidence remains compiler metadata;
it does not reappear as a runtime value or ABI component.

Functor fusion and reassociation are excluded until their operational status,
allocation, evaluation-order, and ownership conditions have explicit evidence.

## Rewrite certificates

Every changed result carries a replayable certificate containing source and
target hashes plus each applied rule, law, source expression, target expression,
and evidence identity.

The certificate checker is independent of saturation, extraction, and the
optimizer's rule dispatcher. It validates:

- source and target signatures and semantic summaries;
- exact rule/law pairing;
- the concrete syntactic law instance;
- exact model/evidence authorization;
- constant results through the shared primitive evaluator;
- final region validity and target hash.

Only a checked candidate may be substituted into the live `MonoCatModule`.

## Transactional fallback

Optimization is clone-before-modify. Candidate materialization is transactional
per region and root rebuilding is transactional per function. A rejected or
resource-limited candidate cannot leave partial nodes, replace a definition
root, or prevent compilation of the original validated program.

Limits include iteration count, node count, node-growth multiplier, elapsed
time, and an estimated memory budget. A limit returns the original region.

The extracted candidate must have a strictly lower deterministic integer cost.
Current costs count allocations, indirect calls, branches, primitive work,
nodes, and a stable canonical tiebreak. Exact retain/release costs remain the
responsibility of later physical ownership planning.

## Certified candidate frontier

The feature-gated optimizer retains a bounded local frontier of at most four
semantic candidates per eligible region. Candidate zero is always the original
validated expression. Alternatives have the same exact categorical signature,
carry independently replayed certificates, are deduplicated by stable
structural hash, and are ordered by semantic cost followed by that hash.

The frontier is bounded by the existing iteration, node-growth, time, and
memory limits. It is a deterministic set of certified local alternatives, not
a claim of global completeness or global optimality. Resource exhaustion
returns candidate zero before physical planning begins.

## Exact physical planning and selection

Production translation supplies the concrete `StructureGraph` and
`SelectedTarget` after semantic evidence erasure. Each candidate is
transactionally materialized into a cloned module and passed through the real
downstream pipeline:

```text
effect and callable boundary
    -> representation classification
    -> SSA lowering
    -> ownership validation
    -> storage legalization
    -> backend-legal target validation
```

"Exact" means exact relative to these Loom planning passes. It does not mean a
prediction of CPU runtime. Candidate costs record heap and dictionary
allocations, stack slots and bytes, retains, releases, indirect calls, branches,
backend instructions, managed loads, categorical nodes, and a stable tiebreak.
Native code size and runtime timing remain benchmark telemetry and do not
participate in ordinary selection.

Invalid candidates are recorded and skipped without mutating the live module.
The complete physical cost vector is used for coordinatewise dominance
pruning. The retained physical Pareto frontier is sufficient for monotone
profiles, but is not asserted to be minimal for every possible preference.

Selection uses an explicit deterministic profile. The default `Balanced`
policy compares, in order:

```text
heap allocations
retain + release traffic
indirect calls
backend instructions
branches
stack bytes
categorical nodes
stable tiebreak
```

Other profiles prioritize allocation, RC traffic, dispatch, or code size. This
ordering is compiler policy rather than a mathematical universal. An
alternative is committed only when it is strictly better than candidate zero
under the selected physical-quality profile. The stable hash orders equal-cost
alternatives deterministically; it does not by itself count as a physical
improvement over candidate zero.

Regions are processed in deterministic source/provenance order. The selected
candidate for one region is committed before the next region is planned. This
provides exact local physical selection without taking a Cartesian product
across regions and without claiming whole-function global optimality.

## Candidate transaction boundary

Candidate materialization, signature validation, certificate replay, root
rebuilding, and downstream planning operate on temporary module clones. A
failure at any stage cannot append nodes to the live graph or alter its
definition root. Other candidates continue to be evaluated. If no valid
alternative is strictly better, the original region remains byte-for-byte the
selected semantic program.

## Validation

For representative live regions, conformance requires:

```text
original Cat result = optimized Cat result
original LIR result = optimized LIR result
original JIT result = optimized JIT result
```

The pilot's allocation- and ownership-neutral rules also preserve the exact
ownership-event trace. Optimized regions must reduce actual LIR instruction
counts, remain deterministic, pass all validators, and fail safely under forced
resource limits.

The compiler records per-region node counts, elapsed time, fallback reason,
replacement root, certificate hash and length, and peak e-node/e-class counts.
The native audit records emitted code bytes for each Loom function. The
benchmark corpus combines those measurements with LIR/backend instruction
counts, allocation and RC traffic, indirect calls, branches, compilation time,
and JIT timing. Timing values are telemetry rather than conformance thresholds
until representative baselines establish stable budgets. The feature remains
disabled by default until measured workloads justify promotion.

## Stable optimizer identity

Persistent optimizer decisions use versioned, domain-separated semantic
fingerprints. Canonical categorical structure, concrete signatures, target
layout, model/evidence fingerprints, optimization profile, and floating-point
policy contribute to the identity. Candidate-local `ValueId`, `BlockId`,
`RepresentationId`, layout IDs, memory addresses, map iteration order, cache
insertion order, and evaluation order never contribute.

Strict IEEE floating-point behavior is the default compilation policy.
Reassociation is not enabled by this checkpoint. Future reassociation requires
both exact algebraic evidence and operation/representation-specific operational
authorization; the carrier name alone is never sufficient.

## Deterministic physical regression contracts

Release benchmark reports carry a complete configuration fingerprint including
target triple/layout, backend and semantic ABI versions, rule-set identity,
profile, floating-point policy, and Cargo profile. Baselines are selected per
configuration and never compared across targets or backend versions.

Contracts distinguish exact semantic/ownership invariants, target-specific
upper bounds, directional comparisons, and profile-aware selection. Wall-clock
timings remain informational. Baselines may be changed only by an explicit
update command with a review reason; benchmark execution never updates them.

## Context-free physical-planning caches

Candidate planning shares one cache container for a single module optimization
session. Cache entries are canonical immutable values keyed by semantic content
and the relevant target/policy fingerprint. They may describe representation
shapes, callable ABIs, layouts, effect summaries, evidence authorization, and
primitive constant semantics.

Cached plans never contain `RepresentationId`, `AbiSignatureId`, layout IDs,
LIR/function/block/value IDs, or any other candidate-local arena identity. Each
candidate gathers canonical keys, sorts them, and interns the plans into its own
local table. Cold, warm, disabled, and candidate-order permutations therefore
produce identical costs and selection.

Escape results, stack-versus-heap decisions, borrow regions, cleanup sets,
retain/release placement, ownership joins, CFG liveness, legalized storage, and
backend instruction fragments are context-sensitive and must not enter these
caches. The same semantic closure may consequently reuse representation facts
while receiving independent stack or heap storage decisions.

## Operational reassociation authorization

Abstract associativity authorizes a denotational equation but does not by
itself authorize changing an execution tree. Reassociation additionally
requires validated operational evidence tied to the exact model, resolved
operation, carrier representation, target, accepted law evidence, evidence
policy, and floating-point policy. Status, trap, allocation, and ownership
behavior must all be neutral under reassociation.

Strict IEEE behavior is the default. IEEE floating-point addition and
multiplication are not reassociated under that policy even when an abstract
model claims associativity. Fixed-width integer addition and multiplication
are eligible only when every intermediate uses the same exact-width wrapping
semantics. Checked/status-producing arithmetic, widening intermediates,
extensions, and truncations are ineligible.

Validated operational evidence remains compiler metadata. Like static
algebraic evidence, it contributes no runtime value, ownership atom, storage,
or ABI component.

## Post-extraction associative collapse

Associativity is not an equality-saturation rewrite. After the certified
e-graph candidate has been committed, the compiler recognizes maximal trees of
one exact operationally authorized binary operation and preserves their ordered
operands. An internal combine is expanded only when its whole-definition
executable use count is exactly one. Shared intermediates, closure captures,
fanout observations, model boundaries, operation boundaries, and signature
boundaries become fixed leaves.

## Bounded associative scheduling

Each eligible tree produces at most four deterministic candidates: original,
left-associated, right-associated, and left-midpoint-balanced. Stable semantic
fingerprints deduplicate identical schedules. The existing downstream
representation, SSA, ownership, storage, and backend validators plan every
candidate transactionally; candidate zero remains a normal competitor.

## Associative scheduling certificates

An independently replayed certificate binds source and target fingerprints,
the exact model and operation, algebraic and operational evidence, active
floating-point policy, schedule, and the ordered operand fingerprints. Replay
rejects dropped, duplicated, reordered, shared-through, or policy-mismatched
operands without invoking the scheduler.

## Backend unit dependency depth

The backend audit computes the longest unit-latency def-use chain from
available inputs to returned backend-legal SSA values. Constants and parameters
start at zero; supported scalar primitives add one to the maximum operand
depth. Unknown calls, cyclic dependencies, and unsupported memory dependencies
make the metric unavailable rather than silently assigning zero. This is an
exact structural metric, not a target-cycle or hardware-latency claim.

## Resource failure semantics

Resource failure is an explicit optimization policy, not an incidental backend
event. Allocation failure, recursion limits, and stack limits are classified
independently as ordered-observable, observable without ordering, or outside
contextual equivalence. The production default is ordered-observable for all
three, matching Loom's status ABI, untouched-result guarantees, and cleanup
tests.

The policy contributes to specialization identity, candidate and scheduling
certificates, semantic planning-cache keys, and benchmark baseline identity.
A certificate produced under relaxed resource semantics cannot be replayed
under the exact default. No fusion or allocation-changing rewrite is authorized
merely by defining this policy.

## Traversal execution contracts

A traversal contract records iteration order, eagerness, result publication,
partial-initialization tracking, and failure cleanup. The strict eager contract
is left-to-right, publishes only after complete success, tracks the initialized
prefix, and destroys exactly that prefix on failure. Partial results are not
host-visible and user drop glue cannot observe uninitialized storage.

An allocation-neutral `Option` traversal uses a separate contract with no
partial state. Contract validation rejects tracked prefixes without cleanup and
hidden untracked partial state. These contracts are evidence inputs for future
fusion; this checkpoint does not apply a traversal rewrite.

### Heap traversal publication capabilities

Heap-backed traversal results use an unforgeable construction capability:

```text
successful allocation
→ Raw
→ Initializing(initialized prefix)
→ Published
```

Element initialization is strictly ascending. The next index must equal the
compiler-owned initialized-prefix count, and the count advances only after all
fallible element computation, ownership transfer, and physical component stores
have completed as one atomic semantic step. Publication requires the prefix to
equal capacity. Raw or initializing destinations are neither roots nor user
values and may cross control-flow edges only as explicit capability parameters.

Failure validates the descriptor and prefix before touching payload storage,
destroys exactly the structural range `[0, initialized_prefix)`, frees the raw
destination, and propagates the original status. Uninitialized bytes are never
read. Release builds do not zero-fill raw payloads as a safety mechanism;
optional poison or sanitizer modes exist only to expose illegal reads.

### Consumed-unique traversal reuse

One concrete indexed heap buffer may be traversed in place only after a
validated preflight proves exactly one consumed owner, no retained aliases, no
active borrows, sufficient capacity, identical source and target element
representation (including size, alignment, and stride), and a pure, total,
nontrapping, allocation-neutral, ownership-neutral transform without managed
captures.

Preflight occurs before owner consumption or mutation. The successful protocol
consumes the complete collection atom, establishes a unique mutable traversal
capability, updates elements in deterministic index order, and republishes the
same owner and physical buffer. It contains no allocation instruction and thus
introduces no allocation-failure point. This evidence authorizes one traversal
reuse only; it does not yet authorize fusion of two traversals.

## Operational traversal fusion evidence

Functor composition is a denotational law, not sufficient authorization to
fuse a concrete traversal. A validated traversal-fusion entry binds one exact
functor model, map implementation, operation fingerprint, composition-law
evidence, evidence policy, source and fused traversal contracts, and active
resource-failure semantics.

Authorization additionally requires pure, total, nontrapping element
transformations, preserved cardinality, and exact status, trap, ownership, and
destruction-order equivalence. Under ordered-observable allocation failure, an
entry that removes an intermediate allocation is rejected. Allocation-neutral
`Option`/`Either`-shaped traversals may be authorized without changing OOM
ordering. Validated evidence remains compiler metadata and this checkpoint does
not itself perform fusion.

### Exact heap traversal-fusion protocols

Heap traversal evidence additionally records the ordered allocation points,
publication points, prefix-cleanup protocol, and any exact consumed-buffer
reuse identity for both source and fused forms. Under ordered-observable
allocation failure, ordinary allocating two-pass map and one-pass map are not
equivalent and are rejected.

The initial exact disposition requires identical protocols. Separately named
dispositions may accept a pre-eliminated intermediate or an allocation proven
infallible under a certified bound, but a nonzero evidence identity is required.
A dummy allocation is never accepted as parity evidence. Two certified
consumed-unique reuse traversals and their fused traversal can share one exact
`ReuseConsumedInput` protocol: same owner, same buffer, no allocation points,
and the same publication/failure behavior.

### Certified consumed-unique heap traversal fusion

The initial heap-backed fusion is deliberately concrete: two indexed I64
traversals over the same consumed unique buffer become one traversal applying
the inner transform before the outer transform. Both source traversals and the
fused traversal carry the same validated `ReuseConsumedInput` protocol, owner,
buffer identity, element representation, planning context, and exact resource
policy. Element transforms are wrapping/bitwise, pure, total, nontrapping,
allocation-neutral, ownership-neutral, and capture-free.

Exactly two certified candidates are produced. The original has two traversal
passes and zero allocation points; the fused form has one pass and zero
allocation points. Independent certificate replay checks transform order,
reuse evidence, allocation protocol, resource policy, and stable hashes before
execution. The source and target return the same owner and physical allocation.

Laminar selection admits these alternatives under one explicit modular scalar,
initially `TraversalPassReduction`. A selection instance rejects mixed metrics;
the complete physical vector remains telemetry and is not folded into an
arbitrary weighted sum.

## Certified allocation-neutral Option fusion

The feature-gated Option fusion pilot consumes only exact, registered
applications of one concrete `Functor<Option>` model and its validated map
operation. It does not recognize model names, primitive strings, ABI shapes,
or structurally similar case expressions. Element functions must be static,
pure, total, nontrapping, allocation-neutral, ownership-neutral, and free of
dynamic evidence or managed captures.

After bounded e-graph optimization and associative scheduling, the pass finds
one nested Option traversal at a time and produces exactly two candidates: the
original `map(f, map(g, x))` and `map(f compose g, x)`. The inactive variant
invokes neither function; the active variant invokes `g` before `f`. Both
candidates use the direct materialized-sum representation with zero heap
allocation and zero RC traffic.

An independent certificate binds source and target hashes, exact model and map
operation, validated fusion evidence, ordered callable identities, traversal
contracts, input identity, and resource-failure semantics. Replay invokes
neither fusion discovery nor scheduling. Exact representation, SSA, ownership,
storage, and backend planning evaluate both candidates; the fused candidate is
committed only when valid and strictly better under the active physical
profile. Every failed evidence, certificate, materialization, or downstream
planning path leaves the original definition unchanged.

## Certified matroid construction and selection

Matroid algorithms are available only for selection problems whose structure
is certified by a supported constructor. The initial feature-gated subsystem
accepts disjoint partition matroids and a single rank truncation. It does not
inspect an arbitrary independence predicate, inherit from the historical
greedoid traits, or claim that general e-graph extraction, dependency closure,
conflict graphs, scheduling, or type inference form matroids.

Construction validation proves that the objective ground set is unique, every
ground element occurs in exactly one partition, partitions are disjoint, part
capacities are valid, and the truncation rank does not exceed the base rank.
The objective is a certified modular map from stable candidate fingerprints to
signed integer benefits. Nonpositive candidates are explicitly skipped; sums
are accumulated with checked `i128` arithmetic.

For this exact construction and objective, candidates are visited by descending
integer benefit with the stable semantic fingerprint as the tie-break. The
independent checker reconstructs that order, replays every capacity and rank
decision, and verifies the total without calling the selector. The permitted
claim is limited to a maximum-weight independent set for a certified truncated
partition matroid with modular weights.

## Partition-matroid optimization budgets

The first compiler consumer is a feature-gated function-level optimization
budget. An eligible ground element is one independently planned whole-function
alternative with a strictly positive exact reduction in backend-legal
instruction count. Elements are partitioned by stable function identity with
capacity one, and rank truncation limits the compilation tier to at most `K`
optimized functions.

Eligible alternatives may originate in the certified categorical e-graph or in
the allocation-neutral Option-fusion pass. The selector consumes a neutral
function-alternative record containing the stable candidate identity, origin,
exact physical cost, modular weight, and transformation certificate. A
traversal-fusion alternative is admitted only when its independent certificate
has replayed successfully and it is the sole function transformation, so
rollback remains an exact transaction. Mixed-stage live alternatives remain
fail-closed until each stage can materialize an independent whole-function
variant.

Eligibility additionally requires an unchanged callable signature and ABI,
valid physical costs for original and selected candidates, no cross-function
ownership obligation, no shared mutable runtime object, and no whole-program
rewrite dependency. Invalid, allocation-sensitive, cross-function, or
otherwise unproved alternatives never enter the ground set. Multiple abstract
alternatives for one function share one partition with capacity one. Every
optimized definition that is not accepted by the certified budget is restored
to its original root.

The independent budget validator binds every objective weight back to the exact
backend-instruction reduction and verifies that the certified partition is the
canonical function partition before replaying the matroid certificate. Rank zero
selects no optimizations; a rank at least the eligible function count reproduces
independent per-function selection. This fast path makes no claim about general
e-graph extraction, whole-program layout, shared thunks, arbitrary conflicts,
or nonmodular objectives.

## Certified site accounting

Site-level matroid selection uses one declared scalar modular metric per
selection instance. The first physical metric is reduction in backend-legal
instruction count, measured before native register allocation. Native code
bytes, spill behavior, and execution time remain telemetry and are not part of
the matroid optimality claim. A site weight binds exact original and replacement
measurements to the semantic planning context, and combined materialization must
reproduce the checked sum of the accepted local weights. A mismatch invalidates
the modularity evidence and rolls back the combined transformation.

Site independence is established from stable semantic footprints rather than
source-span separation. Internal nodes must be disjoint; a value defined by one
site may not be consumed by the other; phi destinations, rewritten control
predicates, ownership atoms, borrow regions, and cleanup obligations may not be
coupled. Shared boundary inputs are permitted only when both sites observe the
same trivial, immortal, or unchanged borrowed value without consuming, moving,
retaining, releasing, or mutating it. Shared managed owned inputs fail closed in
the initial pilot. The independent checker recomputes the certificate from both
footprints instead of trusting optimizer-supplied compatibility flags.

Option fusion also reports semantic variant-dispatch measurements. A nested
Option map observes the Option variant twice and the fused map observes it once.
This count is distinct from whole-function branch edges and from target lowering
to conditional branches, selects, or conditional moves. A selection instance
may use Option dispatch reduction as its scalar modular objective, but it may not
silently combine that objective with instruction, allocation, or RC metrics.

## Certified laminar matroid selection

The laminar fast path accepts only a construction-certified rooted scope tree.
The root contains the complete stable ground set; every non-root scope has one
parent; parent links are acyclic; child members are a subset of parent members;
and siblings are disjoint. Therefore every pair of represented scopes is either
nested or disjoint. Scope capacities may be zero and need not be monotone, but
no capacity may exceed its scope membership. This construction subsumes a
partition matroid and a root rank truncation without inferring matroid structure
from arbitrary dependency or conflict data.

Stable construction identity is derived from canonical semantic scope
fingerprints, parent semantic fingerprints, capacities, and sorted member
fingerprints. Certificate-local dense scope identifiers and arena identities do
not enter it. Validation rejects duplicate semantic scopes, noncanonical member
lists, stale fingerprints, partial overlaps, foreign membership, missing ground
elements, cycles, and invalid parent links.

An extension checks only the precomputed leaf-to-root scope path for its ground
element. For one signed integer modular objective, positive elements are visited
by descending weight and stable semantic fingerprint tie-break. An independent
checker reconstructs the ordering and replays every capacity decision and final
scope count without invoking the selector. The resulting claim is exactly a
maximum-weight independent set for the certified laminar matroid; it is not a
claim about arbitrary compiler constraints or post-register-allocation cost.

## Certified site-level fusion alternatives

A site alternative binds a stable source-region path, exact resolved operation,
stable replacement candidate, origin, exact local physical cost, one certified
scalar weight, semantic transformation certificate, SSA/ownership footprint,
and modularity evidence. Dense module and categorical node identifiers are used
only to inspect the current definition; stable site identity contains the
definition path and operation semantics rather than those arena-local values.

The first producer is allocation-neutral Option fusion. Its site footprint
contains the two canonical traversal interiors, their semantic variant tests,
one unchanged borrowed Option input, the site result, and the unchanged
function ABI. Two sites in one function are admitted together only after the
independent checker establishes disjoint rewritten interiors, no cross-site
produced-value or phi flow, read-only shared inputs, stable control and
recognition roots, and disjoint ownership and cleanup state. A source-span
difference alone is not independence.

Every admitted alternative has either a compositional modularity proof or an
explicit exhaustive small-instance validation. `Unproven` alternatives are not
matroid ground elements. After a selected set is materialized, the downstream
planner must measure exactly the sum of its certified local reductions. Any
nonadditivity invalidates the fast path; native post-register-allocation synergy
may still be reported as telemetry but is not part of the theorem-backed
objective.

## Laminar optimization budgets

The live laminar hierarchy has exactly three initial levels: one compilation
module scope, disjoint function scopes, and disjoint site scopes of capacity
one. A site element follows one path from module to function to site. Module and
function capacities may be zero. Function-specific overrides are keyed by
stable semantic function fingerprints; origin-based cross-function groups are
not admitted because they would not generally remain laminar.

The selector maximizes the certified sum of local backend-legal instruction
reductions under all scope capacities. It retains complete physical cost vectors
for telemetry, but vector costs, native bytes, register-allocation effects, and
execution time are not the matroid objective. Candidate insertion order, cache
state, and arena numbering cannot affect the canonical hierarchy, greedy order,
certificate, or selected set.

Selection does not directly mutate the live definition. For each function, the
compiler clones the working module, rebuilds the original definition root with
all accepted site replacements in stable identity order, replays the admitted
site and laminar certificates, validates the combined categorical graph, and
remeasures the declared scalar metric. The transaction commits only when the
measured combined reduction equals the certified modular sum. Any materializer,
validator, or modularity failure restores the original function root and records
the rollback; other functions and the theorem-backed selection certificate
remain intact.
# Language-level Vector I64 vertical slice

`Vector<A>` is the semantic collection carrier. Ownership uniqueness is a
site-local physical fact and is never part of the carrier identity. The first
executable instantiation is `Vector<I64>` with a collection-tagged managed
representation, strict left-to-right construction, explicit typed bounds
failure, and an artifact-tethered host root. Other element representations
fail closed until their layout and drop profiles are registered.

Construction uses the heap traversal `Raw -> Initializing(prefix) ->
Published` protocol. Host inspection copies a published vector into Rust while
the handle holds its root; no Rust slice into mutable native storage escapes.

Consumed `Vector<I64>` map lowers one exact `Functor<Vector>` operation through
a logical linear traversal capability. The capability is checked across the
loop backedge and erased before Cranelift emission; actual backend load/store
side effects retain their normal semantics. A traversal-specific load is
authorized only by the canonical cursor/length loop, leaving one loop condition
and no redundant per-element bounds checks.

Live vector fusion recognizes only two certified consumed-reuse maps over the
same `Functor<Vector>` model, exact map operation, `Vector<I64>`
representation, and allocation-neutral traversal protocol. It generates the
original two-pass and fused one-pass candidates, independently replays the
operational certificate, and exposes the one-unit traversal-pass reduction to
the certified laminar selector. Both candidates preserve the same owner and
buffer with zero map allocation points.
