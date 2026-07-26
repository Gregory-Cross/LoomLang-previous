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
