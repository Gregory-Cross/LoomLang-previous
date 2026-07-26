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
