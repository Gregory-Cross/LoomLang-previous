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
policy. Per-instance quality is represented by exact absolute regret and exact
rational approximation ratios. The best fixed decision minimizes the exact sum
of normalized regrets, then worst regret, deterministic decision work,
allocations, and stable operator identity. Raw tour costs from differently
scaled instances are not summed as the cross-instance objective.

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
