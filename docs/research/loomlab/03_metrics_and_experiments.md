# Metrics and Controlled TSP Experiments

LoomLab observes representations before it attempts to induce a policy.
Deployable metrics are explicitly distinguished from training-only and
oracle-only observations. A policy-facing bundle containing either forbidden
class fails validation.

The integer TSP pilot computes exact city, edge, MST, triangle-slack, and
rectilinear observations. Every observation names the exact admitted
representation that produced it and records deterministic acquisition work.
Timing is optional telemetry and is excluded from semantic experiment hashes.

Held-Karp supplies the exact oracle for two through ten cities. Instances up to
eight cities are independently cross-checked through exhaustive permutation
enumeration. Six deterministic reference heuristics use a fixed start city,
stable city-ID tie breaks, exact tour validation, and deterministic work
counters.

These size limits do not alone form a complete executable numeric-input
contract. The [inherited numeric-domain audit](inherited-numeric-domain-findings.md)
records the exhaustive oracle's checked-sum/assertion path and the MST helper's
maximum-weight/absence collision. Strict metric axioms do not bound tour sums.
Neither source-traced finding is a newly executed Rust failure or demonstrated
failure of the selected corpus; numeric repair remains separately scoped.

Each paired experiment executes every alternative against the same immutable
distance matrix. Outcomes retain tour quality, representation work, metric
work, decision work, allocation count, and peak bytes as separate dimensions.
The initial `QualityFirst` profile compares tour cost, deterministic total
work, allocations, and stable operator identity in that order.

Discovery, adversarial, and sealed-evaluation corpora use disjoint seed
namespaces. The immutable research ledger records dependency provenance; it
does not describe ordinary parent links as causal proof.

## Deterministic corpus boundary

The research baseline contains 100 discovery, 50 adversarial-reserve, and 50
sealed-evaluation instances. Every partition covers all five registered TSP
families at sizes six through ten. Stable identities include the corpus schema,
generator version, partition, family, size, ordinal, seed, and a typed
structural-parameter manifest. The generators vary structural parameters rather
than treating seed variation as the sole source of diversity.

Generator-family labels are research provenance, never deployable metrics.
Induction-facing APIs can load only the discovery partition. Adversarial data is
reserved for later counterexample work, and sealed data requires a future
explicit post-freeze evaluation entry point. Canonical problem hashes must be
disjoint across partitions. Ordinary curated representation expansion ends at
`CatalogFixpointReached`; resource-limit reasons describe deliberately bounded
partial searches.

## Policy-induction readiness audit

Checkpoint 3.5 evaluates the complete discovery corpus without inducing a
policy. For tour cost `C` and exact optimum `OPT`, absolute regret is `C−OPT`,
approximation ratio is `C/OPT`, and normalized regret is `(C−OPT)/OPT`. The last
two require `OPT > 0`. The admitted strict finite metrics in the selected
six-through-ten-city corpus supply that condition; this is not a promise for
arbitrary raw symmetric matrices. The best fixed decision minimizes the exact sum
of normalized regrets, then worst regret, deterministic decision work,
allocations, and stable operator identity. Raw tour costs from differently
scaled instances are not summed as the cross-instance objective.

### Zero optimum and the boundary of current reporting

The source-bound CORE9-R1 inspection found no universal zero-optimum convention.
[`ExactRatio::new` and `ExactRegret::new`](../../../src/loomlab/metrics/observation.rs)
return `None` for optimum zero. Neither defines infinity or assigns a value to
`0/0`; the public fields of `ExactRatio` are not a sealed constructor invariant.
The currently inspected callers treat missing ratios differently:

| Reporting path | Treatment relevant to optimum zero |
|---|---|
| [`run_paired_experiment`](../../../src/loomlab/experiment/runner.rs) | Maps failed ratio construction to `CostOverflow`; its `optimality_gap` is the ratio `C/OPT` |
| [`readiness` audit](../../../src/loomlab/experiment/readiness.rs) | Expects positive optimum; its preceding all-operator execution includes [metric-gated MST double-tree](../../../src/loomlab/tsp/heuristics.rs), which rejects an all-zero nonmetric matrix before those ratio expectations |
| [`audit_metric_trajectory`](../../../src/loomlab/experiment/dynamic_optimal_support.rs) | Rejects a completed trajectory without constructible regret as `TraceMismatch` |
| [`evaluate_policy_run`](../../../src/loomlab/experiment/policy_evaluation.rs) | Can retain completion, cost, optimum and `optimal` while regret is `None`; aggregates filter absent regrets |

Thus absent regret is not in general a synonym for noncompletion. The
[`policy_frontier`](../../../src/loomlab/experiment/policy_frontier.rs) comment
describing it that way must be read against its narrower expected input domain,
not promoted into a universal reporting guarantee. The
[`dynamic_metric_report`](../../../src/loomlab/experiment/dynamic_metric_report.rs)
empty aggregate uses numerator `"0"`, denominator `"0"` and sample count zero;
this is an empty-aggregate encoding, not an individual arithmetic value. Sample
count and missingness must accompany any interpretation of that output.

Carry that distinction through a policy comparison. Run A can complete with
`C = OPT = 0`, absolute regret zero and inapplicable normalized regret. Run B can
fail to complete, returning no tour cost and no normalized regret. Both contribute
no normalized-regret value, but they are different experimental outcomes. The
inspected `aggregate_fold`/`aggregate_results` paths filter absent regrets while
retaining completion and other outcome fields. An empty aggregate is not evidence
that all runs failed or that they all achieved zero regret.

A regret aggregate describes only its contributing observations. Two policies
can have equal sample counts on different instance subsets; count equality alone
does not make their comparison scope equal. Interpret comparisons under the
selected objective, missing-outcome treatment and exact instance coverage. This
does not show that the current ranking is wrong or choose a new penalty policy.
In particular, do not replace every missing observation by zero. A broader
pseudometric reporting profile must separately specify how zero-optimum completion
and noncompletion affect its comparison.

These are inspected source behaviors, not newly executed zero-optimum tests or
an accepted unified policy. Raw [`TspExecutorInstance::new`](../../../src/loomlab/atomic_metric/executor.rs)
accepts correctly sized zero-weight matrices with at least three vertices;
the [exact oracle](../../../src/loomlab/tsp/exact.rs) has its separate two-through-ten
boundary. Those APIs should not be conflated with strict-metric admission.
Dedicated zero-optimum regression coverage was not established by this audit.

For a future pseudometric reporting profile, retaining cost/absolute regret with
an explicitly inapplicable ratio and selecting a named reporting convention are
still alternatives. Neither is adopted here. The approximation inequality
`C ≤ α·OPT` remains meaningful at `OPT = 0` and then requires `C = 0`.
The [restricted quotient proposal](../recovery/recovery-to-target-design.md)
keeps every required source vertex through an explicit expansion; it does not
change historical corpus identities, reporting records or current admission.

Quality, representation work, metric work, decision work, allocations, and
peak memory remain separate dimensions. The report contains both an
unattainable per-instance quality oracle and a named deterministic-work-budget
oracle. No hardware scaling factor converts computational work into TSP edge
cost.

Strict-improvement 2-opt records and independently validates every committed
reversal. Each commit preserves tour validity, agrees with whole-tour cost
recomputation, and strictly reduces exact integer cost. Equality between a base
and refined decision therefore requires zero committed swaps.

Metric acquisition reports charge each source representation once per instance
and record incremental work for every observation. Corpus diagnostics retain
missingness, exact ranges, distinct counts, constant columns, exact duplicate
columns, and exact affine observational relations. Affine relations require
identical observation domains and are facts about this corpus only; they do not
merge semantic metric identities.

The readiness result is fail-closed. It requires repeated strict decision
heterogeneity, quality-oracle headroom, a varying deployable representation or
metric signal, complete acquisition attribution, catalog fixpoints, exact
cross-check coverage, and an intact oracle firewall. Generator-family names
remain research provenance and cannot be expressed as readiness predicates.

## Selector-headroom anatomy

Before the decision vocabulary changes, the report preserves every discovery
instance on which the quality oracle strictly beats the best fixed decision.
Each case records exact cost gain, research-only generator provenance, admitted
semantic representation schemas, deployable observations, and deterministic
decision traces. Generator family and generator parameters are audit fields;
they are not members of a deployable metric snapshot.

The aggregate headroom audit sums exact rational gains without floating point
and reports decision work separately. It records whether exception winners,
families, sizes, or deployable metric ranges repeat. The best fixed decision has
a dominance audit covering unique wins, tied wins, losses, strict 2-opt changes,
average committed refinements, worst regret, and families where it never loses.
This checkpoint diagnoses whether selector headroom is substantive before any
policy language is introduced.

## Grounded decision-vocabulary expansion

Checkpoint 3.6B holds corpus V1 and all deployable metrics fixed while adding
three structurally distinct deterministic decisions and their independently
validated strict 2-opt refinements. Multi-start nearest neighbor evaluates each
city as a start. MST preorder double-tree consumes the admitted finite-metric
and minimum-spanning-tree views. Multi-fragment shortest-link constructs a
degree-two edge set while rejecting premature subtours.

Every operator has a stable semantic identity, exact required representation
schemas, a reuse-scoped acquisition plan, deterministic work model, Hamiltonian
cycle contract, metric precondition, and optional refinement contract. The MST
operator consumes the SRE-produced artifact; it does not recompute a private
tree. The empirical two-times-optimum check is corpus validation, not a formal
proof of the standard double-tree bound.

The decision-vocabulary audit retains exact quality and separate representation,
metric, decision-work, allocation, and peak-memory dimensions. Pairwise Pareto
dominance never collapses these dimensions into a universal scalar. Fixed and
per-instance oracle results are reported at declared work budgets. The corpus
hash and legacy decision work totals are regression contracts, and sealed data
remains outside the experiment path.

## Versioned structural-extremes corpus

Checkpoint 3.6C is conditional on the expanded V1 decision vocabulary remaining
`NotReady`. It introduces corpus schema V2 without mutating V1 identities,
baselines, generators, or reports. V2 contains 200 discovery, 100 adversarial
reserve, and 100 sealed-evaluation problems. Every partition spans all five
registered families and sizes six through ten, so Held-Karp remains the exact
oracle.

The V2 parameter manifest deliberately covers rectilinear aspect and hull
extremes, clustered separation and imbalance, tree path/hub/skew extremes,
near-tree shortcut regimes, and sparse/dense/degenerate finite metrics. These
parameters describe problem construction only; they neither name nor encode an
expected winning decision. Generator-family labels remain research provenance
and are unavailable to deployable predicates.

Canonical problem content is disjoint within and across all V2 partitions.
Small extreme parameterizations can occasionally collapse distinct seeds to the
same metric, so the generator deterministically re-seeds only a colliding
instance using a versioned collision domain and records the resolved seed in the
parameter manifest. It never admits a duplicate or weakens partition validation.

The V2 readiness audit remains diagnostic. A larger selector headroom does not
authorize policy induction unless every existing readiness gate passes. In
particular, missing repeated strict winners blocks induction even when an oracle
or representation predicate improves aggregate quality. No new deployable
metric is added merely to manufacture separability.

## CORE9 opportunity and cost questions

The proposed Observatory should explain which checked opportunities exist,
which premise is missing, and what acquisition, validation and execution work
each route requires. Missing opportunity is not poor ranking of available
actions. Extend the existing ledger rather than collapsing quality, proof work,
performed work, allocation and peak memory into a universal score. Summary
construction or input acquisition can dominate a cheaper consumer operation.

The [checked-translation probes](../recovery/probes/README.md) are finite
mathematical experiments, not TSP observations, Loom conformance runs, timing
comparisons or a policy-readiness pass. Learned constructions need the same
discovery/evaluation separation and oracle firewall as fixed vocabularies.
Future comparisons bind the same problem, observations and cost model; an
oracle-selected answer is not a deployable capability.
