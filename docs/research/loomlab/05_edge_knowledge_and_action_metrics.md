# Certified edge knowledge and atomic action metrics

## Orthogonal edge knowledge

Track B keeps three edge properties independent:

- `EdgeLegality` states whether the B1 transition relation admits an edge in the current partial state.
- `CertifiedEdgeClass` states deployable proof knowledge: required in every compatible optimum, optional across compatible optima, excluded from every compatible optimum, or unresolved.
- `EdgeTendency` is a metric-derived preference with no authority to remove or force an edge.

There is no undifferentiated "optimal edge" class. Required and optional-optimal support are distinct. Certificate payloads and optimal-completion witnesses are opaque; B1.5a adds verifier interfaces but no deployable certificate constructor.

Every proof fact has an explicit `EdgeFactScope`: instance-global, one stable candidate-state fingerprint, or one stable branch-assumption set. Applicability checking never widens a candidate or branch fact to global scope.

Verified requirement and exclusion tokens can be produced only by an `EdgeCertificateVerifier`. Evaluator truth is not accepted as deployable certificate authority. The initial execution mode remains `EdgePruningMode::None`; B1.5a defines no filtering or forcing path.

## Evaluator-only optimal edge support

The B1.5b evaluator computes exact edge support over every optimal tour. For each complete-graph edge it records one evaluation label: required in every optimum, present in some but not every optimum, or absent from every optimum.

The dynamic program carries both the union and intersection of edge sets across tied optimal paths. It also counts rooted directed tour presentations so the audit can distinguish one undirected optimum from multiple undirected optima. The aggregate report accounts for every edge of every discovery instance and records exact oracle work.

These labels are evaluation truth, not deployable certificates. They live outside `loomlab::atomic_metric`; they cannot enter `DecisionContext`, action observations, ranker caches, legality, or transitions. The audit loads only the discovery partition through the existing induction-access boundary. It never constructs an edge requirement or exclusion certificate.

## Exact action metric contracts

Track B action metrics use Rust-typed kernels with Loom-level semantic schema identities. The contract introduces no Loom `TypeId` or conventional type ontology. Every definition records a stable semantic schema, acquisition scope, deployability, fidelity, executable-kernel identity, and evidence identity.

Observations use exact ordered codomains: Boolean, unsigned integer, signed integer, exact unsigned pair, or a tie-preserving rank triple. Each observation records its metric, value, source artifact, stable state, admissible action, and exact work receipt. Floating point, approximate normalization, ratios, coefficients, and scalar mixtures are absent.

Metric acquisition is transactional. `quote()` reads context and cache state without mutation. The executor reserves the complete action-set quote before invoking a kernel. Computation produces an unpublished immutable candidate bundle; actual work must exactly match the quote. Cache insertion and observation publication happen only after complete bundle validation and successful ranking. Budget failure or work-contract failure publishes neither observations nor cache state.

## Exact symmetric-distance metrics

The B2a source is the lossless exact `SymmetricDistanceMatrix`. Five per-action metrics are admitted:

- candidate edge weight;
- tie-preserving weight rank across the complete admissible set;
- exact gap from the minimum admissible weight;
- exact incident-weight rank at the canonical left endpoint; and
- exact incident-weight rank at the canonical right endpoint.

All ranks preserve tied action tiers. Metric computation canonicalizes action order, so permuting the supplied admissible slice does not change observations. Canonical edge order remains solely the executor's final tie-break.

`SingleMetricRanker` exists only under test configuration to validate one kernel at a time. It is not a named TSP procedure, deployable policy, catalog entry, or policy-enumeration mechanism.

## Exact partial-tour state metrics

The B2b source is the exact current `PartialTourForest` and canonical component partition. The action-varying observations are the canonical endpoint-degree pair before transition, total endpoint degree slack after transition, smaller and larger endpoint-component sizes, merged size after transition, component-size imbalance, and exact final-cycle-closure Boolean.

Kernels read but never mutate `PartialTourState`. Endpoint presentation order cannot change an observation. State fingerprints, degrees, components, selected edges, and accumulated cost are revalidated before quoting or execution; a forged fingerprint or inconsistent state fails before a kernel runs.

`component_count_after` is intentionally absent because it is constant across ordinary admissible inter-component actions. Continuation count is also absent: it is a future expensive metric requiring a hypothetical transition and complete admissibility recomputation for every action.
