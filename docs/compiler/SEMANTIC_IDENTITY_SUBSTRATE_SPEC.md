# Semantic Identity Substrate Integration Specification

**Status:** derived Wave 0-C implementation contract

**Normative parents:**

- `docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md`
- `docs/roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.2.2.md`

This document does not revise those authorities. It defines the bounded import
of the already implemented MG1-MG4 substrate into the compiler workspace.

## 1. Source authority

The import source is the contiguous 24-commit range:

```text
bf713f7c533e76a1d02909419cb4b46895b8f5a3
through
79548b4ede942716150e6cfd179c1e352a37a2a2
```

from `C:\Users\gregg\Loom-semantic`.

The semantic branch contains unrelated earlier LoomLab ancestry. The branch is
not merged wholesale. The reviewed semantic range is imported commit by commit
or by an equivalently provenance-preserving port. Conflicts in shared manifests
must be resolved additively; compiler history cannot be replaced by the older
semantic-branch version.

## 2. Workspace boundary

`tools/master_graph_types` is an isolated workspace dependency. It may depend
on serialization and deterministic data-structure libraries, but it must not
depend on:

- compiler target or ABI types;
- LIR, Cranelift, native pointers, or physical layouts;
- source syntax, binding, or compiler resolution overlays;
- runtime dictionaries or host execution state;
- Lean process invocation or Mathlib.

The compiler may continue to depend on legacy placeholder exports already used
by current source. W0-C does not wire new MasterGraph resolution into compiler
passes.

## 3. Imported semantic authority

The following documents are imported as the Schema v1.2 semantic authority:

```text
docs/compiler/semantic-charter-v1.md
docs/compiler/semantic-specification-v1.md
docs/compiler/mastergraph-schema-v1.md
docs/compiler/mastergraph-storage-v1.md
docs/compiler/lean-normalized-declaration-v1.md
docs/compiler/semantic-conformance-v1.md
```

They remain subordinate to the frozen target where the target expressly
supersedes a delivery or integration decision. Historical numbered specs do
not override them.

## 4. Identity-core API

The reviewed identity core consists of the public API necessary to construct,
encode, compare, transact, persist, and independently validate semantic
records, including:

- `StructuredName` and stable source/declaration keys;
- `StableSemanticContentFingerprint` and collision defense;
- `CanonicalWriter`, `CanonicalReader`, domains, limits, and hash identities;
- owner-relative declaration bundles and group-member ordinals;
- recursive declaration-group keys without recursive stable-key dependence;
- `MasterGraphSnapshot`, stable indexes, root reconstruction, and compatibility;
- bounded `MasterGraphTransaction` and compare-and-swap publication;
- first-order theories, models, evidence, extensions, and model reducts.

Snapshot-local IDs and arena allocation order are never stable semantic
identity. Equal digests do not authorize reuse when canonical bytes differ.

## 5. Publication and validation

The imported crate must retain:

- immutable published snapshots;
- atomic declaration/theory/model bundles;
- independent reconstruction of stable identities and derived indexes;
- fail-closed canonical-digest collision handling;
- resource ceilings and stale-base rejection;
- exact round-trip validation;
- derived, not authoritative, extension flattening and model reduct views.

No partial theory, model, evidence bundle, extension, or index may be visible in
a published snapshot.

## 6. Required fixtures

W0-C preserves and executes unchanged:

- stable identity and transaction crucibles from MG1;
- direct Rust Semigroup theory from MG2;
- BoolAndSemigroup model and evidence from MG3;
- controlled Monoid extension, identity evidence, coherence, and reducts from
  MG4.

The baseline is 67 passing `master_graph_types` tests at `79548b4`.

## 7. Integration invariants

The integration passes only when:

1. the 24 semantic commits or their exact reviewed changes are accounted for;
2. shared `Cargo.lock`, requirements, test inventory, and xtask changes preserve
   the newer compiler entries as an additive union;
3. `cargo test -p master_graph_types --offline -j 2` passes from the unified
   workspace without changed fixture semantics;
4. the compiler's complete all-feature matrix remains green;
5. `cargo xtask spec-check manifest` passes;
6. dependency inspection finds no compiler, target, LIR, backend, or runtime
   coupling in `master_graph_types`;
7. no global semantic resolution or Lean importer is enabled.

## 8. Explicit exclusions

W0-C does not implement:

- the compiler/MasterGraph resolution bridge;
- program-local semantic declaration transactions;
- decision procedures or `Decidable` lowering;
- Lean export parsing or import;
- quotients, general inductives, or dependent elimination;
- physical compiler mappings;
- new algebraic ontology beyond MG4.

Concrete contradictions discovered during import are recorded as source
evidence. The frozen target and roadmap are reopened only when code proves that
one of their contracts is impossible or false; ordinary integration detail is
resolved here or in a later derived sub-specification.
