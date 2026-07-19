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
