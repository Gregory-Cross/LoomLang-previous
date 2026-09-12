# Grounded LoomLab Scope

The feature-gated LoomLab pilot studies how mathematically justified
representations affect observable decisions. It does not modify normal Loom
compilation and does not use entropy, thermodynamic control, compression, or
finite probes as correctness criteria.

## Rust implementation types and Loom semantics

"Rust-typed artifact storage" means that each physical artifact payload is
held in a concrete Rust `PrimaryMap<ArtifactId, Payload>` arena. This is an
implementation-safety mechanism. It does not add a Loom semantic primitive
called `Type`.

Loom compatibility is expressed by value spaces, structures, model evidence,
morphism domains and codomains, semantic schemas, and representation
identities. In particular:

```text
RepresentationSchema = semantic interpretation
ArtifactKind          = Rust payload category
Rust payload type     = implementation-safe storage
```

`SymmetricDistanceMatrix` and `FiniteMetricSpace` may share one
`DistanceMatrixArtifactId`; the latter is a separate semantic view because it
carries checked metric-law evidence.

## Authority boundary

The intended compiler journey continues from SurfaceGraph through MonoCat,
representation, ownership, storage, LIR, and native lowering. This is not a
claim that today's production entry point reaches every stage. Consult the
[pinned implementation baseline](../../spec/drafts/specification-suite/implementation-baseline.md)
and active lane authority for the established stopping point. LoomLab cannot
authorize a production rewrite without the existing proof/evidence boundary.

## CORE9 research connection

The [recovery companion](../recovery/recovery-to-target-design.md) connects this
pilot to structural discovery, constructive reformulation, boundary composition
and learned vocabularies. These are proposed extensions, not a pilot rerun.
Documents 01–05 retain their historical experiment scopes and results; this
editorial increment does not revalidate those results against current source
or advance a gate.
