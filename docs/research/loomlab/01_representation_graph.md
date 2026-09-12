# Certified Representation Graph

The `RepresentationGraph` root is a complete optimization problem: instance
data, feasible-solution space, and objective. This distinguishes TSP, MST, and
matching questions over identical weighted data.

Views bind a semantic schema to a Rust-typed artifact reference and explicit
admission evidence. Edges distinguish exact isomorphisms, lossless embeddings,
enrichments, derived views, relaxations, approximate embeddings, and
solution-space views. Each relation carries the witness appropriate to its
claim; there is no generic equivalence flag.

Stable identities include canonical semantic schema identities, artifact
content hashes, adapter identities, relation descriptors, and witness hashes.
Dense arena IDs, addresses, insertion order, elapsed time, and thread
scheduling are excluded.

Here the identities name research representation/evidence instances: a view
binds schema, artifact and admission; an edge additionally binds its adapter,
relation and witness. They do not name only mathematical model content. A second
admissible justification need not change the model described in the
[language volume](../../spec/drafts/specification-suite/language/theories-models-and-interpretations.md),
even when its evidence-sensitive research identity differs. A checking or
admission receipt can additionally identify a particular attempt and policy.
These are different subjects, not a new common identity schema. Preserve existing
witness-sensitive replay identities; do not import them into semantic-model
identity or remove their witness hashes to make the vocabulary uniform.

The current `RepresentationInstance::canonical_hash` and `edge_hash` implementation is in
[`representation/graph.rs`](../../../src/loomlab/representation/graph.rs).
Its admission and witness fields use Rust `Debug` serialization. The research
stability claim therefore does not promise a language-neutral canonical wire
format, and a witness hash does not establish that the witness was validated.

Bounded construction returns a validated partial graph and a structured stop
reason. Adapter outputs are published only after payload and witness
validation.

## Curated integer TSP pilot

The first knowledge source is a closed, hand-authored catalog. Strongly typed
Rust adapter implementations relate a complete TSP problem, symmetric distance
matrix, weighted complete graph, verified finite metric space, rectilinear
point configuration, minimum spanning tree, and tour-permutation space.

Matrix/graph conversion carries a checked round-trip witness. Finite-metric
admission requires nonnegativity, symmetry, zero diagonal, **positive distance
between distinct points**, and triangle inequality. In the current integer
representation, unsigned distances provide nonnegativity; upper-triangle storage
and `matrix_distance` provide symmetry and zero diagonal. `is_finite_metric`
explicitly checks positive off-diagonal distances and triangle inequalities;
`MatrixToFiniteMetricSpace` publishes no metric view when the predicate fails.
See [`tsp/catalog.rs`](../../../src/loomlab/tsp/catalog.rs) and the inspected
`metric_enrichment_rejects_zero_distance_between_distinct_points` regression in
[`tsp/sre.rs`](../../../src/loomlab/tsp/sre.rs). This CORE9-R1 source inspection
corrects the incomplete prose; it is not a fresh test execution or a source repair.

Strict metric admission does not establish cost representability or every
downstream helper's complete operational behavior. The
[inherited numeric-domain findings](inherited-numeric-domain-findings.md)
trace an overflowing strict three-vertex metric through the exhaustive oracle's
assertion and a representable maximum-weight edge through the MST helper's
missing-edge sentinel. These are helper-boundary findings, not demonstrated
failures of the selected corpus or newly executed Rust tests. Numeric admission
and any implementation repair need their own bounded disposition.

A raw symmetric matrix can be weaker than that admitted metric view. The four
conditions without positive separation permit a pseudometric, but the existing
view is not being renamed or weakened. A consumer whose theorem needs only those
weaker properties may eventually use a separately justified route. The
[companion](../recovery/recovery-to-target-design.md) proposes both direct use and
an explicit quotient/expansion construction for a restricted TSP problem; neither
silently merges required vertices or enables a new adapter here.

The MST remains a derived view and records that it forgets
degree-two, Hamiltonian closure, and single-cycle constraints. Tour
permutations are a solution-space view, never an instance-data isomorphism.

Adapters execute in stable semantic-ID order. Their scratch payload and
witness are validated before atomic publication; failure or budget exclusion
publishes no artifact, view, or edge.

## Proposed connection: properties, views and change

CORE9 keeps recognizing a property of an existing representation distinct from
constructing a new representation and checking its correspondence. Both are
useful routes. A sufficient recognizer's decline is not proof of absence; the
reference checks remain independently available. Mathematical views, backing
artifacts, lifetime/state obligations and acceleration indexes have separate
contracts. Proposed editor/optimizer change descriptions can share exact subject
and dependency information, but each consumer checks its own guarantee. See the
[companion](../recovery/recovery-to-target-design.md); no adapter, view family or
incremental executor is enabled.
