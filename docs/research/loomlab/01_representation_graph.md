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

Bounded construction returns a validated partial graph and a structured stop
reason. Adapter outputs are published only after payload and witness
validation.

## Curated integer TSP pilot

The first knowledge source is a closed, hand-authored catalog. Strongly typed
Rust adapter implementations relate a complete TSP problem, symmetric distance
matrix, weighted complete graph, verified finite metric space, rectilinear
point configuration, minimum spanning tree, and tour-permutation space.

Matrix/graph conversion carries a checked round-trip witness. Metric-space
admission requires exact nonnegativity, symmetry, zero diagonal, and triangle
inequality checks. The MST remains a derived view and records that it forgets
degree-two, Hamiltonian closure, and single-cycle constraints. Tour
permutations are a solution-space view, never an instance-data isomorphism.

Adapters execute in stable semantic-ID order. Their scratch payload and
witness are validated before atomic publication; failure or budget exclusion
publishes no artifact, view, or edge.
