---

# 83. Gosper continued-fraction Real: recovery, correction, and broader constructive use

## 83.1 Recovery boundary

The visible `Old TSP(1).md` body contains the exact/anytime TSP program—Branch-and-Cut, branch-local geometric re-analysis, and a governor deciding when more expensive analysis is worth buying—but an exact-text search of that file did not locate a Gosper or continued-fraction construction. Draft 8/9 already recorded that promised Old-TSP Canvas/summary bodies are missing from the available export, so an earlier lazy-CF/TSP design may have lived in one of those unavailable artifacts or another conversation. The historical idea should therefore be recovered as owner recollection plus adjacent surviving evidence, not quoted back as though the missing text had been found.

A separate recovered implementation does exist. It represents `Real` as a lazy continued-fraction stream and sketches Gosper homographic arithmetic, but its binary `apply_biho` is explicitly an MVP that takes 20 convergent terms, computes a rational, and converts back. Its finite-precision `real_compare` also returns equality when the selected convergent difference has numerator zero. Those are historical implementation leads, not a sound final exact-real contract.

The current target already selects the right durable requirements: lazy continued fractions and Gosper-style homographic/bihomographic transforms; productive arithmetic/comparison; explicit approximation requests and termination conditions; interval/error evidence; finite-precision treatment of undecidable equality/order; and resource/status behavior. This increment develops why that design is algorithmically useful beyond being a replacement for IEEE floating point.

The key external correction is Michael J. Collins's arXiv:2412.19929. A straightforward Gosper bihomographic implementation can ingest forever without emitting a next CF digit. The paper's simplest example is `sqrt(2)*sqrt(2)=2`: every finite input prefix can leave the product on either side of the integer boundary, so floor-based digit commitment can remain ambiguous indefinitely. Collins augments the internal/output representation with exact rational intervals. When a digit cannot yet be committed, the algorithm emits a tighter interval; for every requested epsilon it eventually produces a finite approximation with a proof of the requested error. This is a concrete repair of the productive-interface problem, not a proof that arbitrary computable-real equality becomes decidable.

## RC-517 — A Loom Real should be an exact denotation with a monotone refinement protocol, not merely a stream of committed CF digits

**Lineage:** RC-042/043/045, RC-145/146/147; historical `real.loom`; TARGET-CORE-005; Collins arXiv:2412.19929.  
**Disposition:** RECOVER-CONSTRUCTION; RECOVER-INTERFACE; HIGH numeric-design value; not a current preview prerequisite.

**Reassessment.** The attractive part of Gosper arithmetic was always demand-driven exactness: an operation consumes only enough information from its operands to justify more information about its result. A pure stream of integer partial quotients is nevertheless too strong an operational interface. Some exact results cannot commit their next digit after any finite amount of ordinary Gosper ingestion even though arbitrarily tight enclosures are available.

**Reconstruction.** Separate the exact mathematical subject from its observations. One useful observation form is conceptually:

```text
RealObservation {
    committed_prefix: [a0, ..., a(k-1)],
    tail_interval: [l, u),        // exact rational endpoints
    subject: exact Real identity / producer relationship,
    refinement_receipt: work/support metadata
}
```

An explicit CF term is the special case in which the current tail interval proves one integer partial quotient. Successive observations for the same subject must be monotone refinements: they preserve already committed terms and tighten the unresolved tail. Earlier weaker observations can be discarded operationally without changing the denotation.

The public query should be consumer-shaped rather than `take(n)` alone: request absolute/relative error, a sign, a floor, a comparison, or a CF prefix under a declared resource allowance. Comparison may return `Less`, `Greater`, a separately justified `Equal`, or `Undetermined/ObservationStopped`. Failure to separate two intervals at finite work is not evidence of equality.

For rationals, exact algebraic witnesses, or structurally identical expressions, stronger equality evidence can be available without solving general computable-real equality.

**Implementation consequence.** A genuinely unbounded exact profile needs arbitrary-precision integer/rational coefficients or an explicitly bounded failure contract. Gosper matrices, convergents, and Collins interval endpoints can grow beyond `i64`; silently relying on Loom's ordinary `Int` would turn mathematical exactness into accidental overflow. A bounded experimental profile may use checked limits, but it must advertise that restriction.

**Discriminator.** `sqrt(2)*sqrt(2)` must make observable refinement progress rather than wait forever for the first digit. Two unequal but extremely close values must remain `Undetermined` until their enclosures separate; a finite convergent equal to zero must not manufacture numerical equality.

## RC-518 — The useful “lazy tree” is a shared exact-real expression DAG with resumable refiners

**Lineage:** RC-145, RC-365/366, RC-469/503/506, RC-507/508; historical Real stream implementation; exact-geometric-computation precedent.  
**Disposition:** RECOVER-CONSTRUCTION; RECOVER-EXPERIMENT.

**Reconstruction.** Do not make the TSP search tree itself a continued-fraction data structure. Represent numerical expressions as an immutable DAG whose nodes know how to refine their exact denotation:

```text
Rational(p,q)
PeriodicCF(...)
Homographic(M, x)
Bihomographic(T, x, y)
Selected transcendental/algebraic producer(...)
```

A node retains or can reconstruct its current Gosper/Collins transform state and certified enclosure. Consumers share the DAG. Refinement caches are monotone performance state, not semantic identity; discarding a cache may cost time but must not change the represented real.

This is analogous in architecture—not representation—to lazy exact computation in computational geometry, where a DAG keeps approximations and escalates precision only when a predicate cannot yet be decided. Loom's CF realization can go further by making incremental exact-real refinement itself a first-class protocol instead of always falling back to one monolithic exact finite number.

A strict Loom language does not need global call-by-need semantics to support this. `Real` may be an explicit producer/codata/library abstraction with controlled memoization and resource accounting.

**Why a DAG rather than a tree.** TSP edge lengths, geometric predicates, transforms, and subexpressions recur across many branch nodes. Sharing one exact subject lets several consumers reuse already established prefixes/enclosures without copying its proof state. The cache key must bind the exact expression/producer context; an approximation to another syntactically similar expression is not reusable authority.

**Discriminator.** Build two consumers of one shared irrational expression. Refine one just enough to establish a predicate, then show the second can reuse the compatible retained observation. Recompute from an empty cache and require the same semantic result but higher work. Mutate one leaf identity and require reuse to fail even when the retained interval happens to overlap.

## RC-519 — Precision-directed branch-and-bound turns numerical refinement into an explicit search action

**Lineage:** Old-TSP exact/anytime Branch-and-Cut plan; RC-148/149, RC-195, RC-366, RC-420, RC-509; Gosper/Collins refinement.  
**Disposition:** RECOVER-CONSTRUCTION; HIGH-VALUE RESEARCH EXPERIMENT; not a claim about Concorde superiority.

**Reconstruction.** A branch-and-bound node can retain an exact lower-bound expression `L` and the current incumbent can retain exact cost `U`, while the controller initially holds only certified enclosures:

```text
L in [lL, uL]
U in [lU, uU]
```

For minimization, `lL >= uU` is already a certificate that this node cannot improve the incumbent and may be pruned. If the intervals overlap, the solver has a choice: refine `L`, refine `U`, generate a stronger combinatorial bound/cut, or branch. Numerical precision becomes one more information-acquisition action with an explicit cost and possible payoff.

This repairs the remembered “lazy evaluated tree” idea. The branch tree stays a branch tree; its numeric facts are lazy exact subjects. A node need not pay for digits that cannot affect pruning or ordering. Conversely, an exactness-critical prune is forbidden while the relevant enclosures still overlap.

Queue ordering need not force exact comparison. If two node priorities overlap, a deterministic scheduler may pick either without asserting a mathematical order, unless the algorithm's correctness specifically depends on that order. Precision should be purchased only where the consumer requires it.

**TSP scope.** This is most useful when objective/bound quantities are genuinely non-rational—unrounded Euclidean/algebraic distances, Finsler-derived quantities, certified geometric transforms, or other exact-real enrichments. A classic integer-weight TSP gains little by encoding ordinary integer sums as CFs. The CF layer should therefore be a capability selected by the numeric subject, not a mandatory wrapper around every solver cost.

For a candidate cut involving exact-real evaluation, interval separation can certify that a particular state violates the inequality. It does not prove that the inequality is globally valid; cut validity remains a separate mathematical obligation.

**Anytime interpretation.** The solver can publish a feasible incumbent plus justified global/local bound observations before exact search terminates. Improvement in *solution quality* and improvement in *knowledge/certification precision* are separate axes. A controller can spend work on whichever axis has the best expected value for the current decision.

**Discriminator.** On a small branch-and-bound instance with algebraic/irrational edge costs, compare fixed high precision against adaptive refinement. Require identical pruning and optimum certificates. Measure terms/interval refinements requested per node; construct a near-tie family where adaptive refinement is forced to work harder rather than assuming every comparison separates cheaply.

## RC-520 — Gosper input scheduling is a safe micro-domain for decision-directed acquisition policies

**Lineage:** RC-148/149, RC-195, RC-366, RC-429, RC-506; Gosper bihomographic arithmetic and Collins repair.  
**Disposition:** RECOVER-EXPERIMENT; RESEARCH EXTENSION.

**Reconstruction.** Bihomographic arithmetic has its own miniature information-acquisition problem. When an output is ambiguous, the implementation may often choose whether to ingest/refine the left input or the right input. Gosper already suggested heuristics for choosing the input most likely to reach the next output sooner; Collins likewise separates exact correctness from the strategy for obtaining sufficient information.

This is an unusually clean place to test Loom's controller ideas. The mathematical result and verifier stay fixed while only the acquisition policy changes:

```text
state: transform coefficients + certified input intervals
possible actions: refine x | refine y | attempt output
cost: terms/work consumed
reward: narrower result / committed term / completed consumer decision
```

A heuristic, learned policy, or value-of-information estimator can be compared against round-robin refinement without being trusted for arithmetic correctness. The checker validates every emitted term/interval. A bad policy costs more work; it does not gain permission to emit an unjustified answer. Fairness/productivity requirements remain explicit so a policy cannot starve the operand whose refinement is eventually needed.

The same acquisition-policy interface can later be reused for robust geometric predicates, root isolation, branch-and-bound numeric comparisons, and selected compile-time constant decisions. Measurement uncertainty is different: more arithmetic precision cannot recover information that the input measurement never contained.

**Discriminator.** Generate paired CF expressions where only one operand controls the next output decision, plus symmetric and adversarial cases. Compare round-robin, Gosper-style heuristic, and a simple expected-contraction policy on consumed terms while requiring byte-for-byte identical certified output observations.

## 83.2 Connections to existing recovery threads

The Gosper lane strengthens several existing ideas rather than creating an isolated numeric subsystem:

- **RC-145** becomes the semantic interface: exact denotation plus refinable certified observations.
- **RC-366 / the opportunity frontier** gains a concrete numeric instance: precision is information that can be bought only when it unlocks a decision.
- **RC-420 merge-height/barrier queries** can use refinable exact costs when their state-cost source is irrational; a barrier claim must still bind the exact move graph.
- **RC-509 boundary-conditioned decomposition** can store exact-real boundary costs lazily; the exterior consumer refines only entries that compete in the final minimum.
- **RC-506 evidence portfolios** suggests keeping different valid numeric evidence routes—e.g. a rational simplification, a CF refinement, or an algebraic certificate—without changing the exact claim they support.
- **Lean correspondence work** can eventually justify selected transform/refinement rules, while runtime Gosper state remains an executable realization rather than imported proof identity.
- **Usage/resource architecture** matters because laziness is not free: retained DAG nodes, memoized intervals, arbitrary-precision integers, and shared producers need explicit ownership and bounded-work behavior.

## 83.3 Alternative realization and non-goals

Continued fractions should not become the semantic identity of every approximate real merely because they are the selected first realization. A durable semantic interface can be `RefinableReal`/constructive-real denotation with Gosper/Collins CF as Loom's preferred standard realization. Exact rationals can stay rational; quadratic irrationals may use periodic structure; a future certified algebraic or ball-arithmetic producer can satisfy the same consumer contract when independently justified.

This separation avoids two opposite mistakes: forcing easy exact values through an expensive CF engine, and quietly replacing the requested Gosper semantics with ordinary floating-point intervals.

The external CGAL `Lazy_exact_nt`/lazy exact kernel is useful precedent for demand-driven exactness and shared expression DAGs, not evidence that its binary-floating filter or finite exact back-end should become Loom's numeric semantics.

## 83.4 Recommended first experiment

Before implementing general `Real`, build a standalone exact-reference experiment with arbitrary-precision integers/rationals:

1. Implement Collins-style interval-enriched homographic and bihomographic refinement for a tiny selected operation set.
2. Include the `sqrt(2)*sqrt(2)=2` nonconvergence discriminator, rational operations, one quadratic irrational and near-equal comparisons.
3. Expose consumer requests (`abs_error`, `sign`, `compare`) rather than only `take_terms(n)`.
4. Put those expressions into a small branch-and-bound toy whose pruning is driven by certified interval separation.
5. Compare fixed eager precision with adaptive decision-directed refinement while checking the same exact optimum/prune certificates.
6. Separately vary the input-refinement policy inside one bihomographic node; correctness must remain independent of that policy.

This experiment would test the distinctive advantage of the Gosper/Collins model: **not merely arbitrary precision, but resumable exact arithmetic whose precision is acquired exactly where a consumer needs more information.**

## 83.5 External references checked for this increment

- Ralph W. Gosper, HAKMEM Item 101B, *Continued Fraction Arithmetic* (1972), including demand-driven term production and homographic/bihomographic transforms.
- Jean Vuillemin, *Exact Real Computer Arithmetic with Continued Fractions* (1988/1990), constructive exact-real arithmetic and the subtlety of comparison/integer division.
- Simon Peyton Jones, *Arbitrary precision arithmetic using continued fractions* (1984), emphasizing lazy evaluation, guaranteed error bounds, and increasing precision without restarting a calculation.
- Michael J. Collins, *Arithmetic on Continued Fractions* / *Transcendental Functions on Continued Fractions*, arXiv:2412.19929 (2024–2025), interval-enriched modification avoiding the straightforward Gosper arithmetic nonconvergence problem and extending the method toward selected transcendental functions.
- CGAL `Lazy_exact_nt` and Pion/Fabri's lazy exact geometric-computation work, as an implementation precedent for approximation-first exact DAG evaluation. Its representation and trust model are not imported into Loom.

No current Loom compiler code, Real implementation, TSP solver, or historical Gosper engine was executed for this increment. The historical `real.loom` sketch is evidence of prior design/implementation intent, not current conformance. The new TSP integration is a reconstruction proposed here, not a claim that the missing Old-TSP Canvas already contained this exact architecture.
