# ADR 001: Specification Traceability and Executable Invariants

## Status

Accepted as a limited pilot.

## Context

Loom's strongest semantic and systems invariants are enforced across typed
phase boundaries, validators, interpreter/native differential tests, and
ownership traces. Prose specifications, implementation sites, tests, and proof
evidence can nevertheless drift independently.

Source paths and section numbers are not durable identities. Rust compiler and
Rustdoc item IDs are also unsuitable: they are opaque and may change between
compiler invocations. Traceability therefore needs Loom-owned stable IDs while
allowing files, headings, and Rust items to move.

## Decision

Every normative pilot requirement receives a stable ID in
`docs/requirements.toml`. Requirement namespaces identify their semantic area:

```text
CAT-*      categorical semantics
REP-*      representation
ABI-*      callable and native ABI
OWN-*      ownership
FIX-*      recursion
SUM-*      materialized sums
EVID-*     static evidence
DICT-*     runtime dictionaries
BACKEND-*  backend legality
OPT-*      optimization authorization and validation
```

The manifest connects each requirement to:

```text
stable specification anchor
Loom-owned implementation marker
executable validator
test or proof evidence
bounded waiver, when necessary
```

Rust items use documentation markers such as:

```rust
/// Implements `impl:EVID-STATIC-ERASURE`.
/// Requirements: `EVID-STATIC-ERASURE-001`.
```

The marker is stable identity; a current Rust path is only resolved metadata.

## Initial tooling

The stable command is:

```bash
cargo xtask spec-check manifest
```

It checks:

- unique and well-formed requirement IDs;
- existing specification files and anchors;
- validators or tests for every critical requirement;
- unique implementation markers and resolvable manifest references;
- no references to deprecated requirements;
- complete waiver ownership, issue, reason, and review dates;
- expired waivers as hard failures;
- test names against the maintained test inventory.

It does not infer behavior or ordering from Rust source order. Ordering
invariants are checked against produced IR or CFG through executable validators.

The future command:

```bash
cargo xtask spec-check resolved
```

may use compiler-produced documentation metadata to map Loom markers to current
compiled items. Compiler-generated item IDs will never be persisted as stable
identity. The resolved mode is not part of this pilot's acceptance gate.

## Enforcement

```text
critical requirement violation → hard failure
duplicate marker               → hard failure
expired waiver                 → hard failure
coverage gap                   → warning during the pilot
```

A waiver is bounded metadata, not an unstructured exception comment. It names
an owner, issue, reason, and review date.

An enforced critical requirement must name both an executable validator and a
test. Missing either is a manifest hard failure. The first enforced set covers
typed optimizer merges, evidence-authorized rewrites, independent certificate
checking, and transactional fallback. Optimizer certificates are checked by a
dispatcher that does not invoke saturation, extraction, or the optimizer's own
rewrite dispatcher.

## Consequences

Traceability becomes refactor-resistant without adding a production compiler
dependency. The manifest indexes existing validators and tests rather than
trying to replace them. A pinned compiler-documentation adapter can be added
later without changing stable requirement or implementation identities.
