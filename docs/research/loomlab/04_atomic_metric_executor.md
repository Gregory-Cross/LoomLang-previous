# Atomic metric Track B reference executor

## Branch and dependency boundary

Track A is preserved by the immutable `loomlab-tsp-algorithm-control-v2` tag. Track B is feature-gated by `loomlab-atomic-metric-pilot` and begins with a policy-free reference executor.

The Track B execution module must not import named TSP heuristics, heuristic traces, or exact-oracle decisions. A completed Track B tour may be scored later by evaluator code, but neither the exact oracle nor Track A may influence admissibility, ranking, transitions, or execution traces.

## Certified admissible actions

The executor scans the immutable canonical complete-edge catalog at every state. This reference recomputation remains available even if a later incremental implementation is introduced.

An unselected edge is admissible exactly when both endpoint degrees are below two and either:

- it joins two distinct path components; or
- it is the unique final edge joining the degree-one endpoints of the one spanning path after `n - 1` edges have been selected.

The generator returns an `AdmissibleEdge` with its witness. Rankers receive only these witnessed actions. Admissibility work records edges examined, selected-edge checks, degree checks, component checks, and final-closure checks.

The state validator independently derives degrees, components, and accumulated cost from the selected edge set. It rejects premature cycles, malformed complete cycles, noncanonical edges, inconsistent fingerprints, and inconsistent derived state.

## Atomic decision ranking

For each decision the executor:

1. generates the complete admissible-action set;
2. obtains an exact work quote for ranking the complete set;
3. checks the action-measurement and metric-work budgets atomically;
4. evaluates no metrics and selects no action when reservation fails;
5. requires the ranker to return a complete ordered partition of the action set;
6. selects the canonical first edge only within the best tied tier; and
7. applies exactly one consuming transition.

A ranker that exceeds or under-consumes its quote causes a work-contract invariant failure. A failed decision does not publish an observation bundle, mutate the state, or append a decision-trace entry.

## Single-trajectory state and trace

B1 supports only `SearchMode::SingleTrajectory`: one current state, one ranking, one transition, no retained alternatives, no backtracking, and no frontier wider than one.

Transitions consume a `PartialTourState` and return a new state plus a replayable `StateDelta`. Stable state fingerprints contain the instance, selected edges, degrees, component partition, and accumulated cost. Trace replay regenerates admissible actions, validates each complete preorder, repeats the canonical tie-break and transition, and verifies every resulting fingerprint.

Tie telemetry reports exact integer counts for decisions, unique best tiers, canonical tie-break use, total and maximum top-tier size, and total admissible actions. Tie breadth is diagnostic; it is not a metric policy or a primary quality objective.

Budget exhaustion and dead ends are distinct typed outcomes. The wall-clock timeout is an emergency process safeguard only: it is excluded from semantic fingerprints and any timeout outcome is invalid for experiment ranking, attribution, or baselines.

## B1 non-goals

B1 deliberately contains no deployable metric kernel, metric-expression grammar, edge-pruning fact system, incremental frontier, beam or best-first search, rollback state, named TSP heuristic, or geometry fitting.

The next reviewed metric representations are, in order: the exact symmetric distance matrix, the exact partial-tour forest/component partition, and the minimum-spanning-tree relaxation.

## CORE9 comparison boundary

Boundary-conditioned summaries and dominance pruning are prospective algorithms,
not changes to B1's single-trajectory/no-retained-alternatives contract. First
construct complete reference answers and name the consumer: all solutions,
optimum value or a chosen witness. Safe deletion for minimization does not
preserve every completion, trace or resource observation. Incremental frontiers
must agree with full admissibility recomputation under exact state/policy inputs.
See the [companion](../recovery/recovery-to-target-design.md); this connection
enables no pruning, branching, backtracking or budget-policy change.
