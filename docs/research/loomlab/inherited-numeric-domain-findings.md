# Inherited numeric-domain findings

CORE10 documentary source audit, 2026-09-10. These are findings at the supplied
research helper boundaries, not newly executed Rust reproductions or failures
demonstrated in the selected six-through-ten-city corpus. No source repair,
input-domain restriction, numeric representation or ranking policy is adopted.

Strict metric admission establishes the stated geometric properties. It does
not establish cost representability or every downstream helper's operational
behavior. City-count limits and individually representable edges are insufficient
to bound every sum. The [representation account](01_representation_graph.md) and
[metrics account](03_metrics_and_experiments.md) retain their narrower claims.

## LAB-NUM-01: exhaustive cost overflow reaches an assertion

[`exhaustive_tsp`](../../../src/loomlab/tsp/exact.rs) checks two through eight
cities, but its permutation callback calls `tour_cost(...).expect("bounded
exhaustive cost")`. `tour_cost` uses checked `u64` addition and can return
`CostOverflow`. The message does not enforce an arithmetic input bound.

Let `M = 2^64−1` and `w = floor(M/3)+1 = 6,148,914,691,236,517,206`.
A three-vertex complete graph whose off-diagonal distances are all w is a strict
metric: w is positive, symmetry holds, and `w ≤ 2w` mathematically. Its unique
tour cost up to ordering is `3w = 18,446,744,073,709,551,618 = M+3`.
Every edge fits; the tour sum does not. Source tracing shows checked addition
returns `CostOverflow`, which the exhaustive callback converts to a panic.
The inspected Held–Karp checked-addition paths propagate errors; this narrow
contrast is not a proof of all its numeric-domain behavior.

Disposition: **confirmed by source trace and exact arithmetic; Rust reproduction
not run here**. A separately authorized source task must choose between enforcing
an explicit bounded input contract and supporting broader inputs with suitable
error propagation/representation. Do not silently clamp or wrap finite costs.

## LAB-NUM-02: maximum finite edge is confused with absence

[`minimum_spanning_tree`](../../../src/loomlab/tsp/catalog.rs) initializes its
temporary matrix with `u64::MAX` and rejects a selected edge of that weight as
“graph is disconnected.” For two vertices joined by one edge of weight M, the
mathematical MST is that edge, with representable total M. The helper instead
takes the disconnected branch. This is an absence/weight representation collision,
not arithmetic overflow of the MST result.

Disposition: **confirmed by source trace; Rust reproduction not run here**.
Separate presence from finite weight, or select and enforce a restricted domain
before this helper, under a later explicit repair contract. The current complete-
graph name does not justify treating a finite maximum value as a missing edge.

## Next discriminators and nonclaims

A source repair needs an ordinary successful control, the three-vertex overflow
metric, and the two-vertex maximum-weight MST, exercising these actual helper
boundaries. Verify error/no-panic or domain-rejection behavior under the selected
contract, not just a replacement arithmetic helper. Establish corpus reachability
separately before claiming any stored experiment or ranking is invalid.

These limits supplement the earlier separation/zero-optimum audit; they are not
additional metric axioms or proof that an earlier bounded audit claimed complete
numeric safety. Keep technical disposition separate from any source-bound
delegation attribution. The proposed [extended-cost alternative](../recovery/consumer-relative-abstractions-and-plans.md#8-costs-presence-and-representation)
is design capture, not a decision to replace `u64` or revive a historical engine.
