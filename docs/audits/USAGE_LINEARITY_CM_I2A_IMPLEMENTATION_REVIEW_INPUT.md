# UL-CM-I2A Implementation Review Input

Status: bounded source-declaration-authority implementation and mandatory
specialization-multiplicity verification complete. UL-CM-I2A is frozen;
general UL-CM-I2 remains blocked.

## Authority lineage

| Role | Commit |
| --- | --- |
| Frozen UL-CM handoff contract | `65a1560f34b93106ca56a8e4fb27f1a08e13da55` |
| I2A source-authority contract | `f847a289bedaef546ee1d0845e760d5c33156b18` |
| I2A binding-scope correction | `9463d666261648a6823659573a0f528da1558873` |
| I2A declaration/context correction | `97c5325df9df696ec4de10caf6c9506fdb6bbc5e` |
| I2A implementation | `f2bb6a31acc8ba4961d5752900e6f78477d913d2` |
| I2A specialization verification | `e827317684b0e2130d97ef4947c68897808c3e1c` |

The implementation adds source identity authority only. It does not publish
CallableTopology V5, change EffectAudit, implement UsageLinearity, or reopen
target/backend phases.

## Exact implementation paths

```text
src/pcg/source_identity.rs
src/pcg/mod.rs
src/pcg/arena.rs
src/pcg/module.rs
src/pcg/phases/binding.rs
src/compiler/hir_transform.rs
src/compiler/linker.rs
src/compiler/categorical_elaboration.rs
src/compiler/monomorphization.rs
src/compiler/callable_materialization/usage_linearity_handoff_v5.rs
```

## Implemented authority boundary

The only authority-producing source entry methods are:

```text
Linker::link_unclassified_with_source_identity
Linker::link_effect_audited_with_source_identity
```

Both require an explicit validated `SourceCompilationIdentityContextV1`.
Existing path-only methods preserve their frozen V4 behavior and produce no
I2A records.

The host manifest contains only:

```text
ordered nonempty semantic namespace segments
entry logical-unit coordinate
exact (importing unit, import segments) -> imported unit mappings
```

It rejects empty/path-shaped coordinates, duplicate edges, missing import
mappings, one logical unit associated with multiple parsed paths, and one
parsed path associated with multiple logical units. Resolved paths and source
anchors never enter canonical identity bytes.

## Identity separation

The implemented dependency graph is:

```text
source namespace + logical unit
    -> source compilation unit

source compilation unit + source-issued declaration kind + exact name
    -> source declaration

namespace + entry unit
    -> linked binding scope

source declaration + binding scope + bound kind + parameter boundary
    -> bound declaration authority

explicit MonomorphicNoSubstitutionV1 production form
or sealed identity-only ordered explicit-substitution form
    -> semantic specialization

source declaration + semantic specialization
    -> executable definition

executable + bound authority + exact later DefinitionKind
    -> private V5 callable owner
```

`SourceDeclarationKindV1::NamedRootFunction` is issued from the parsed/bound
source form. It is never reconstructed from `MonoCatDefinition::DefinitionKind`.
A later `Function -> GlobalInitializer` executable reclassification leaves the
source declaration, bound authority source kind, and executable lineage
unchanged; only the separate V5 owner kind field observes the later class.

I2A implements only the current nongeneric no-substitution producer. It does
not claim generic substitution semantics or expose multiple specialization
producers. A `cfg(test)`-only sealed constructor exercises the frozen explicit
substitution identity grammar; production reconstruction rejects that form.

## Preservation and atomicity

Before merge, each parsed named root receives its exact logical-unit source
origin. `plan_merge` validates the source context and complete root-origin set
without mutable target access. `apply_merge` allocates target IDs and publishes
the remapped nodes, roots, provenance, and origins without a recoverable path.
A missing origin fails before target mutation.

HIR transformation preserves origins by old-root/new-root relation. Binding
uses the current single linked namespace, rejects duplicate exact root names,
and issues parameter ordinals without parameter spellings or `BoundId`s.
Categorical elaboration and monomorphization carry the immutable predecessor
records through exact root mappings. No later phase re-resolves by name.

## Canonical and reconstruction firewall

The implementation uses the frozen domains:

```text
LOOM\0SOURCE_COMPILATION_IDENTITY_CONTEXT\0V1
LOOM\0SOURCE_NAMESPACE\0V1
LOOM\0SOURCE_COMPILATION_UNIT\0V1
LOOM\0BINDING_SCOPE\0V1
LOOM\0SOURCE_DECLARATION\0V1
LOOM\0BOUND_DECLARATION_AUTHORITY\0V1
LOOM\0SEMANTIC_SPECIALIZATION\0V1
LOOM\0EXECUTABLE_DEFINITION\0V1
```

All encodings use explicit versions/tags, fixed-width little-endian integers,
length framing, ordered maps/sets, checked arithmetic, and retained complete
bytes. The four-lane stable fingerprint is an index only. Digest equality with
unequal canonical bytes rejects.

Independent module validation reconstructs the context in reverse import
order and required definitions in reverse stable order. It verifies exact
name, parameter boundary, binding scope, source declaration, specialization,
executable lineage, complete stored bytes, collision closure, and all resource
budgets. It never reconstructs authority from stored V5 output.

## Resource and lifecycle coverage

Checked limits cover:

```text
source units
import edges
declarations
parameter binders
binding-scope records
specialization entries
identity work
canonical bytes
aggregate work
lexical depth
```

Tests cover exact-limit/one-over enforcement, checked counter overflow,
deterministic reverse-order replay, collision closure, and successful
construction/reconstruction on a 512 KiB stack. All temporary authority remains
owned by the failed transaction; no graph or MonoCat successor is published on
late validation failure.

## Crucible index

| Frozen concern | Executable evidence |
| --- | --- |
| arena/`DefId`, relocation, source-anchor, parameter-alpha, and declaration-order independence | `i2a_relocation_and_declaration_reordering_do_not_perturb_existing_identity`; the UnitB standalone/imported test also asserts distinct local `DefId`s |
| independent declaration separation | `source_declaration_excludes_entry_scope_and_diagnostic_data`; relocation test distinguishes `f` and `g` |
| same UnitB declaration across entry contexts | `i2a_same_imported_declaration_retains_source_identity_across_entry_contexts` |
| linked cross-unit duplicate rejection | `i2a_rejects_missing_manifest_edges_duplicate_linked_names_and_anonymous_roots` |
| exact import mapping and no implicit unit scope | same imported-declaration and rejection tests |
| no post-binding name substitution | binding retains exact root relations; full library forward/mutual-reference tests; independent reconstruction verifies exact definition name/origin |
| current explicit monomorphic specialization | `i2a_source_kind_survives_global_initializer_reclassification` checks the specialization domain and executable identity |
| future specialization multiplicity without a production producer | `specialization_multiplicity_is_private_canonical_and_source_preserving` proves ordered substitution separation, source stability, executable separation, monomorphic/explicit nonaliasing, canonical-order rejection, reconstruction, tamper rejection, collision closure, and the production-consumer firewall |
| source kind distinct from executable kind | same global-initializer crucible plus `source_kind_is_distinct_from_executable_kind` |
| generated V5 owner lineage and shared local signatures | the frozen 15-test private I1 suite, now driven from real production authority by the I2A nonauthority crucible |
| missing/path-shaped/anonymous authority rejection | `path_shaped_coordinates_and_missing_edges_fail_closed`; linker rejection and path-only tests |
| atomic merge | `i2a_merge_rejects_missing_root_origin_without_partial_publication` |
| alias rejection | `i2a_logical_unit_and_physical_lookup_relations_are_one_to_one` |
| complete-byte collision closure | `manifest_mapping_order_is_canonical_and_collision_check_uses_complete_bytes` |
| independent reconstruction tamper rejection | `i2a_independent_reconstruction_rejects_removed_origin` |
| exact resources and bounded stack | `resource_boundaries_are_exact_and_small_stack_reconstruction_succeeds`; lexical-depth rejection |
| V4/EffectAudit nonauthority | `i2a_is_non_authoritative_to_v4_effect_audit_and_drives_private_v5_shadow` |
| forbidden downstream consumers | `source_identity_authority_does_not_leak_into_frozen_v4_or_physical_phases` |

## Validation record

Environment:

```text
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS=2
toolchain=stable-x86_64-pc-windows-msvc
```

Results:

```text
cargo test --lib -j 2
    1234 passed

cargo test --all-features --lib -j 2
    1632 passed; 1 ignored

cargo test --lib pcg::source_identity::tests -j 2
    7 passed

cargo test --lib i2a -j 2
    9 passed

cargo test --lib compiler::callable_materialization::usage_linearity_handoff_v5::tests -j 2
    15 passed

cargo test --lib compiler::backend_regression::lir_golden -- --test-threads=1
    24 passed

cargo test --lib compiler::backend_regression::native_jit -- --test-threads=1
    67 passed

cargo test --doc -j 2
    6 passed

cargo test --all-features --doc -j 2
    11 passed

cargo check -j 2
    passed

cargo fmt --all -- --check
    passed

cargo xtask spec-check manifest
    passed

git diff --check
    passed
```

The former `--test lir_golden` and `--test native_jit` commands are obsolete in
this integrated tree: both suites are private library modules under
`src/compiler/backend_regression/`. The current canonical module filters above
were run single-threaded; both suites were also exercised by the complete
library matrices.

## Stop condition

```text
UL-CM-I1:                         FROZEN
UL-CM-I2A implementation:         FROZEN

General UL-CM-I2:                 BLOCKED
CallableTopology V5 publication:  NOT AUTHORIZED
EffectAudit I3 migration:         NOT AUTHORIZED
UsageLinearity:                    NOT IMPLEMENTED
target/backend:                    SEALED
```

Production remains:

```text
EffectAuditedCompilation
    -> UsageLinearityAuditUnavailable
```
