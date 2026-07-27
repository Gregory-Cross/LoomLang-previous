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
