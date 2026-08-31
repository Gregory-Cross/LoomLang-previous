# UL-CM-HANDOFF-I1 Review Input

Status: bounded adversarial verification gate complete; UL-CM-I1 is frozen.
UL-CM-I2 remains blocked on production source/user declaration authority.

## Authority and commits

| Role | Commit |
| --- | --- |
| Frozen UL-CM handoff contract | `65a1560f34b93106ca56a8e4fb27f1a08e13da55` |
| Corrected I1/I2/I3 checkpoint | `2c4f6cb86dbe68e4fed8b85d0b413b1035399cec` |
| I1 implementation | `12465c1a51800c276375ff7083368cc17ba182b3` |
| I1 recursive-current verification | `28434fa8a40daa13cf2057df4e181e3a9749c7b8` |

I1 is a private, nonauthoritative shadow derivation. Production still ends at
`EffectAuditedCompilation -> UsageLinearityAuditUnavailable`. I2 publication,
I3 EffectAudit migration, UsageLinearity, target-dependent phases, and backend
work remain unauthorized.

## Exact changed paths

The implementation commit changes only:

```text
src/compiler/callable_materialization.rs
src/compiler/callable_materialization/usage_linearity_handoff_v5.rs
src/compiler/pipeline.rs
```

The first file declares a private child module and a `#[cfg(test)]` bridge used
only by the non-authority crucible. The third file adds only that crucible. The
V5 substrate itself is isolated in the second file and has no production
caller.

The bounded verification commit changes only
`src/compiler/callable_materialization/usage_linearity_handoff_v5.rs`. It adds
no production caller or publication path.

This review record and the conformance-matrix update are a subsequent audit
commit and do not alter the implementation commit above.

## Source evidence and authority boundary

- `callable_materialization.rs` declares
  `mod usage_linearity_handoff_v5;`, never `pub mod`.
- The module begins with `#![allow(dead_code)]` because I1 intentionally has no
  production consumer.
- `pipeline.rs` and `effect_audit.rs` contain no production call to the private
  derivation.
- The only cross-module entry is compiled under `#[cfg(test)]` and accepts an
  already materialized artifact by shared reference.
- The test bridge snapshots and compares production V4 topology canonical
  bytes and fingerprint before and after I1 reconstruction.
- A production-source fixture independently compares the complete public
  EffectAudit projection before and after the shadow exercise:
  program identity bytes, evidence-manifest bytes, completed component count,
  definition-binding count, final-record count, twelve readiness counts, and
  aggregate work.
- The same fixture proves that `lower_to_lir` still returns the exact
  `UsageLinearityAuditUnavailable` boundary carrying the same EffectAudit
  identity and evidence bytes.

There is no separately published `CallableMaterialized` artifact identity in
the current API. Its semantic authority is the immutable materialized artifact
whose relevant published identity is the V4 `CallableTopology`; I1 proves those
bytes, its fingerprint, V2 definition identities, and V4 protocol identities
unchanged.

## Private API and type surface

I1 adds sealed private equivalents of:

```text
StableBoundDeclarationAuthorityV1
StableSemanticObjectIdentityV1
CallableSemanticProtocolIdentity
StableCallableOwnerDefinitionIdentityV5
StableCallableProtocolDeclarationIdentity
StableCallableConstructionIdentityV5
TopologyBoundCallableProtocolRefV5
StableSourceApplicationConventionIdentity
SemanticParameterUsageProfileV1
SemanticResultUsageMode
StableCallableRequirementProducerIdentity
CallableConstructionCaptureContractV1
StableRecursiveCurrentRequirementIdentityV1
OrdinaryGeneratedCallableRuleV1
ShadowCallableUsageAuthorityV1
```

Every stable identity retains complete canonical bytes plus a digest used only
as a collision-checked index. There is no public raw-parts constructor,
`Default`, serialization/deserialization authority, caller-authored byte path,
or V4/V5 production selector.

`TopologyBoundCallableProtocolRefV5` keeps the three required coordinates
distinct:

```text
local CallableEntrySignatureId
stable declaration identity
stable semantic protocol identity
```

One interned local signature can therefore participate in multiple declaration
relations without declaration collapse.

## Canonical grammar

All encodings use explicit domain/version headers, manual tags, fixed-width
little-endian integers, length framing, stable ordered collections, checked
length arithmetic, and retained complete bytes.

The semantic-object grammar is exactly:

```text
Unit
I64
Bool
Product(ordered stable child identities)
Sum(ordered stable child identities)
Callable(stable V5 semantic protocol identity)
```

It excludes raw arena IDs, local protocol IDs, V4 protocol bytes, legacy
ownership convention, source paths, offsets, display names, ABI/layout facts,
and physical copyability. Semantic traversal is iterative, rejects cycles, and
is independently replayed in reverse traversal order.

Source/user owner identity requires sealed bound-declaration authority.
Generated owner identity is derived iteratively from:

```text
exact V5-safe owner identity
+ exact structural occurrence path
+ construction kind
+ compiler-generated owner-rule tag
```

V4 protocol bytes, V2 definition bytes, topology bytes, raw `DefId`, and source
provenance never enter the V5 owner grammar. Ungrounded generated cycles,
missing origins, ambiguous coordinates, and duplicate owner bytes reject.

The source-application grammar preserves all four distinct cases:

```text
zero logical parameters
one logical Unit parameter
one logical product-valued parameter
multiple logical parameters represented through the source convention
```

Hidden closure environments are not logical source parameters.

## Producer matrix

| Relation or mode | I1 status | Exact authority |
| --- | --- | --- |
| Source/user owner | Fixture-only for I1 tests | Sealed bound-declaration bytes supplied out of band; missing authority rejects |
| Imported owner | Unavailable | No frozen path-free imported declaration producer exists yet |
| Builtin owner | Unavailable | No frozen builtin declaration producer exists yet |
| Direct/static definition | Supported as private generated relation | V5 owner plus exact producer/rule identity |
| Curry construction | Supported | Exact construction occurrence and `CurryConstruction` rule |
| Uncurry construction | Supported | Exact construction occurrence and `UncurryConstruction` rule |
| Fix construction | Supported | Exact construction occurrence and recursive lifetime rule |
| CurrentClosure | Supported only with sealed compatible origin set | Inherits enclosing recursive construction; mints no independent authority |
| Parameter `Trivial` | Supported | Unit/I64/Bool and recursively trivial Product/Sum |
| Parameter `Consumed` | Supported | Frozen nontrivial-object rule |
| Parameter `Borrowed` | Grammar only; no producer | Rejected as generated authority |
| Result `Trivial` | Supported | Whole trivial codomain |
| Result `Produced` | Supported | Whole nontrivial codomain |
| Result `BorrowedFrom` | Grammar only; no producer | Never inferred from physical aliasing |
| Capture `ByValue` | Supported | Construction, dense ordinal, source, path, and mode |
| Borrowed capture | No producer | Rejected |
| Pure callable effect | Supported | Extensional semantic protocol content |
| Non-Pure/reserved effect | Unsupported | Fails closed |
| Recursive/opaque/future AVS | Unsupported | No frozen generated rule |

The absence of a production source/import declaration-key producer is
intentional and blocking for I2. I1 does not synthesize authority from
filesystem paths or display names to hide that gap.

## Resource and lifecycle authority

The private session uses checked counters and these frozen ceilings:

| Resource | Limit |
| --- | ---: |
| Protocol declarations | 1,048,576 |
| Protocol references | 1,048,576 |
| Parameter entries | 2,097,152 |
| Capture records | 1,048,576 |
| Canonical identity work | 16,777,216 |
| Aggregate work | 67,108,864 |
| Canonical bytes | 67,108,864 |
| Semantic depth | 256 |

Each charged operation contributes once to its category and once to aggregate
work. The resource crucible exercises exact-limit acceptance and one-over
rejection independently for all five charged categories: protocol declaration,
protocol reference, parameter entry, capture record, and canonical identity.
It separately covers exact and one-under canonical-byte limits, exact and
one-over semantic depth, aggregate-only exhaustion, checked category and
aggregate counter overflow, complete-byte collision rejection, and success plus
late independent-reconstruction failure on a 512 KiB thread stack. Failure
publishes no production or V5 successor.

## Mandatory crucible index

| Contract crucible | Exact test evidence |
| ---: | --- |
| 1 | `interned_local_protocol_keeps_distinct_declaration_relations` |
| 2 | `owner_and_declaration_authority_ignore_arena_display_and_provenance` |
| 3 | `semantic_object_and_protocol_bytes_ignore_local_arena_renumbering` |
| 4 | `semantic_protocol_excludes_legacy_ownership_and_declaration_selection` |
| 5 | `owner_and_declaration_authority_ignore_arena_display_and_provenance`; `generated_owner_chain_is_grounded_without_v4_protocol_authority` |
| 6 | `generated_owner_chain_is_grounded_without_v4_protocol_authority`; `ungrounded_generated_owner_cycle_rejects_without_recursion` |
| 7 | `application_convention_preserves_source_parameter_boundaries` |
| 8 | `application_convention_preserves_source_parameter_boundaries` |
| 9 | `recursive_zero_capture_curry_has_exact_lifetime_authority` |
| 10 | `capture_contract_binds_construction_but_not_semantic_protocol` |
| 11 | `full_bytes_close_digest_collisions_and_tamper` covers every new stable-identity domain |
| 12 | `full_bytes_close_digest_collisions_and_tamper`; `bounded_stack_success_and_late_reconstruction_failure` |
| 13 | `limits_accept_exact_reject_one_over_and_check_aggregate_overflow`; `bounded_stack_success_and_late_reconstruction_failure` |
| 14 | `shadow_derivation_preserves_v4_and_has_no_pipeline_or_effectaudit_caller`; `private_v5_usage_shadow_preserves_effect_audit_and_cutoff_authority` |

Additional fail-closed evidence is provided by
`missing_source_authority_and_recursive_semantic_shapes_fail_closed`.

### Bounded multi-origin verification gate

`recursive_current_retains_every_compatible_origin_and_rejects_ambiguity`
constructs one helper reached through both a recursive `Fix` and a recursive
zero-capture `Curry`. It proves:

- both distinct canonical construction origins are retained;
- forward and reverse derivation produce identical authority bytes and ordered
  origin sets;
- perturbed `DefId`, node, definition, and construction allocation order
  produces identical canonical authority;
- retaining only the `Fix` origin rejects independent reconstruction;
- retaining only the `Curry` origin rejects independent reconstruction;
- duplicating an origin in stored authority rejects reconstruction;
- duplicating a construction-origin relation returns
  `DuplicateRecursiveCurrentOrigin`;
- incompatible semantic protocol requirements return
  `IncompatibleRecursiveCurrentOrigins`, never first-origin selection.

The gate also strengthens independent reconstruction to compare every stored
semantic authority section, including complete recursive-origin arrays, against
fresh reverse-order reconstruction. Readiness counters remain diagnostic and
are deliberately excluded from semantic equality.

## Validation record

Environment:

```text
toolchain: stable-x86_64-pc-windows-msvc
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS=2
```

| Gate | Result |
| --- | --- |
| I1 private substrate tests | 15 passed |
| Cross-layer I1 non-authority crucible | 1 passed |
| CallableMaterialization focused tests | 56 passed |
| EffectAudit focused tests | 10 passed |
| Semantic-signature existing fixtures | 11 passed |
| Production cutoff tests | 2 passed |
| Default library matrix | 1,218 passed, 0 failed |
| All-feature library matrix | 1,616 passed, 1 ignored, 0 failed |
| LIR golden regression | 24 passed |
| Native-JIT regression | 67 passed |
| Default compile-fail documentation firewall | 6 passed |
| All-feature compile-fail documentation firewall | 11 passed |
| `cargo xtask spec-check manifest` | passed |
| `cargo fmt --all -- --check` | passed |
| `git diff --check` | passed |

The repository retains the pre-existing warning baseline. No warning cleanup or
unrelated production repair was included in I1.

The historical integration-test commands `--test lir_golden` and
`--test native_jit` no longer name Cargo integration targets in this tree.
Their exact current equivalents are the 24- and 67-test library-module filters
recorded above.

## Unsupported and deferred cases

I1 deliberately does not implement:

- production V5 topology or any V5 publication;
- candidate requirements, candidate meets, flow occurrences, cross-field
  validation, or open-admission logic;
- source/import/builtin production declaration-key producers;
- `Borrowed`, `BorrowedFrom`, or borrowed-capture producers;
- recursive AVS or opaque/future semantic-object rules;
- EffectAudit reconstruction over V5;
- UsageLinearity, target signing, optimization, representation, ownership, LIR,
  JIT, AOT, runtime callable admission, or dictionary admission.

## Stop condition

UL-CM-I1 passed its mandatory adversarial verification gate and is frozen. Do
not begin general UL-CM-I2 work. The first separately reviewed I2 subcheckpoint
must establish production source/user stable owner-declaration authority without
filesystem paths, source spans, display names alone, raw arena IDs, V2 identity,
or insertion order.
