# EffectAudit EA-4-C Conformance Audit

Status: final EffectAudit publication authority complete after bounded EA-4-C-R1
resource/identity/firewall hardening; production pipeline stops fail-closed
before the unimplemented UsageLinearity audit

Starting authority: `432cd4990ab4b89e88f57485be229b412a5acf49`

Contract authority: `aabca1e01fd58b3ec6577bc5539fd2ae458b8c67`
(`loom-v0.3.2-ea4-contract-c2`)

Frozen EA-3E authority: `7d69eea54301f43cd7b71f96f12397ec9f5011c9`
(`loom-v0.3.2-ea3e`)

Implementation lineage:

- `66e22a8` — Add final effect-audit publication authority
- `e089599` — Publish EffectAudited and seal backend bypasses
- `e6f1022` — Cut off unaudited backend publication
- `42fd1b5` — Route backend fixtures through the private regression driver
- `f7714e5` — Record EA-4-C publication conformance
- `1c0cda9` — Enforce the whole EA-4 publication budget

## Result

EA-4-C is the sole owning production transition from frozen EA-3E authority to
`EffectAuditedMonoCatProgram`. It reconstructs and validates the complete EA-4-A
and EA-4-B transactions, applies the deliberately bounded V1 final policy,
constructs the final evidence manifest, binds every definition to its completed
behavior identity, directly binds the complete sorted component inventory into
the final program identity, independently reconstructs all final authority,
enforces one nonduplicating whole-EA-4 aggregate ceiling, and publishes one
immutable semantic typestate.

The public source pipeline now ends honestly at `EffectAuditedCompilation`.
Requests for LIR, backend-legal LIR, or JIT compilation run the exact audit
pipeline and then return the structured `UsageLinearityAuditUnavailable` error,
retaining the completed EffectAudit result. No production path can classify,
optimize, sign, lower, legalize, or emit an unaudited MonoCat program.

This checkpoint does not claim UsageLinearity, representation classification,
LIR ownership validation, backend legality, JIT authority, AOT, or executable
publication for newly compiled source. The previously implemented physical
mechanisms remain available only to in-crate regression tests through a
`#[cfg(test)]` driver.

## Final publication authority

`EffectAuditFinalization::run` in
`finalization/behavior/publication.rs:415-421` is the only production constructor
for `EffectAuditedMonoCatProgram`. The transition owns an
`Ea3eReadyOperationalProgram`; callers cannot inject an EA-4-A or EA-4-B session,
final records, evidence manifest, definition bindings, readiness record, or
program identity.

The transition performs, in order:

1. independent EA-4-A construction and validation;
2. independent EA-4-B construction and validation;
3. production-profile and fixture-authority rejection;
4. final policy selection and final-record construction;
5. evidence-manifest construction;
6. canonical definition-to-behavior binding;
7. program-identity construction;
8. independent reconstruction and complete-byte comparison;
9. readiness reconstruction, including checked A-only + B-only + C-only work;
10. an independent whole-EA-4 work reconstruction before assembly;
11. private typestate assembly, validation, and atomic publication.

`EffectAuditedMonoCatProgram` (`publication.rs:372-380`) has no `Clone`,
`Default`, serialization, raw-parts constructor, mutable table accessor,
optimizer-opening capability, or downstream physical authority. Public code sees
only the sealed `EffectAuditedCompilation` wrapper and read-only canonical
identity/count accessors.

## Bounded V1 policy

The V1 policy is intentionally narrower than the complete representational
grammar.

- A program with no explicit operational claim publishes.
- Maximal-unknown behavior without an explicit claim publishes; uncertainty is
  retained and is not rewritten into evidence.
- An unused declaration is retained as a declaration and never becomes proof.
- Inapplicable uses require the exact retained endpoint proof.
- Declared known and declared complete contracts fail closed because V1 has no
  production origin verifier for `DeclaredProtocolContract`.
- Explicit open protocols fail closed because V1 has no admission authority.
- Test-fixture proof authority is rejected at the production boundary.

The final-record grammar nevertheless has four distinct, manually tagged
domains: `CompleteMatch`, `CandidateConformance`, `OpenProtocolAdmission`, and
`InapplicableUse`. Unsupported positive paths do not receive fabricated empty
proof bytes or an implicit trusted origin.

## Canonical authority and collision closure

All final identity grammars have explicit domain strings and version 1 tags:

```text
loom.effect-audit.ea4-c.final-record
loom.effect-audit.ea4-c.evidence-manifest
loom.effect-audit.ea4-c.definition-binding
loom.effect-audit.ea4-c.program-identity
loom.effect-audit.ea4-c.readiness
```

Final records bind the exact canonical use, declaration, applicable completed
behavior identity, and proof/admission bytes. Definition bindings are ordered
by canonical definition identity and bind the complete component identity,
exact component entry ordinal, and completed behavior identity. Program identity
binds the retained source/profile/schema authority, the complete
component-identity inventory sorted by full canonical bytes, the complete
canonically ordered definition binding set, and the final evidence-manifest
identity. Each component appears exactly once; compact fingerprints never
substitute for complete component bytes.

Fingerprints are index hints only. Independent reconstruction derives the final
core from the retained completed session a second time, compares full structures
and canonical bytes, explicitly rejects equal digests naming unequal canonical
bytes, reconstructs the readiness census, and validates the assembled published
artifact again.

Canonical identity excludes target identity, ABI/layout data, arena-local IDs,
LIR, runtime pointers, optimizer state, and backend authority. The production
pipeline test runs equal source through sessions carrying distinct target
identities and requires identical EffectAudit program and manifest bytes.

## Resources and transactionality

Eleven resources use checked arithmetic. The first aggregate is the local
EA-4-C stage meter; the second is the frozen whole-EA-4 ceiling:

| Resource | Default limit |
| --- | ---: |
| origin proof records | 262,144 |
| admission proof records | 262,144 |
| final records | 262,144 |
| final-record canonical bytes | 128 MiB |
| evidence-manifest canonical bytes | 128 MiB |
| definition-behavior bindings | 262,144 |
| program-identity canonical bytes | 128 MiB |
| readiness reconstruction work | 8,388,608 |
| independent reconstruction work | 8,388,608 |
| EA-4-C stage-only aggregate work | 256 MiB |
| whole EA-4 aggregate work | 256 MiB |

The retained A, B, and C aggregates are stage-only by construction: A records
only `Ea4aResource` charges, B only `Ea4bResource` charges, and C only
`EffectAuditFinalizationResource` charges. Finalization checked-adds these three
values exactly once and requires the total to be at most `268_435_456`. The
stage values and total are retained in readiness/resource authority, not in
completed semantic behavior identity. The total is checked before final
assembly, during the independent final reconstruction, and again when the
published artifact is independently validated.

Fifteen named failure stages cover source validation, structural completion,
the first policy/origin/profile/comparison/record events, every final identity
family, independent reconstruction, readiness, assembly, and publication. Tests
exercise every reachable stage; no injected failure returns a published
typestate. Exact-resource tests accept the measured limit and reject one below
for every nonzero resource. A late failure over a large controlled input unwinds
on a 512 KiB thread stack.

## Canonical target-independent pipeline

`EffectAuditPipeline::run` (`pipeline.rs:204-259`) contains the implemented
semantic sequence exactly once:

```text
MonomorphizedMonoCatProgram
    -> EvidenceErased
    -> SemanticallyTyped
    -> CallableMaterialized
    -> EA-3 preparation/resolution
    -> EA-3D
    -> EA-3E
    -> EA-4 finalization
    -> EffectAuditedCompilation
```

The driver carries structured stage diagnostics and does not accept a target,
layout, optimizer configuration, or backend capability. `Linker::link_effect_audited`
is the public source entry. `CompilerPipeline::audit_effects` delegates to the
same driver.

The next production transition is deliberately absent. `lower_to_lir` first
performs EffectAudit and then returns `UsageLinearityAuditUnavailable` with the
sealed audit result. Backend legalization and JIT delegation therefore stop at
the same boundary and create no physical artifact.

## Backend regression isolation

Pre-existing golden, native-JIT, storage-legalization, and characterization
fixtures exercise already implemented physical mechanisms but cannot constitute
production proof authority. They now live under
`src/compiler/backend_regression/` and use the in-crate-only,
`#[cfg(test)] BackendRegressionPipeline`.

Legacy raw linker-to-LIR helpers, optimizer candidate entry points, layout
translation, and optimizer-opening capabilities are test-only. Production code
has no raw phase bypass. The regression driver does not exist in non-test builds
and cannot mint `EffectAuditedCompilation` or any production successor.

Six external-crate `compile_fail` witnesses on `EffectAuditedCompilation` prove
the firewall under both default and all-feature builds:

| Marker | Former surface proven inaccessible |
| --- | --- |
| `EA4C_FIREWALL_BACKEND_REGRESSION_PIPELINE` | `BackendRegressionPipeline` |
| `EA4C_FIREWALL_OPEN_FOR_OPTIMIZATION` | `CallableMaterializedMonoCatProgram::open_for_optimization` |
| `EA4C_FIREWALL_OLD_LINKER_LIR_ROUTE` | old `Linker::link_compilation` LIR route |
| `EA4C_FIREWALL_LAYOUT_TRANSLATOR` | `layout_translator::translate` |
| `EA4C_FIREWALL_RAW_OPTIMIZER_ENTRY` | raw `optimize_categorical_module` entry |
| `EA4C_FIREWALL_PRIVATE_BACKEND_FIXTURES` | private physical regression fixtures |

The exact historical-to-private regression mapping is:

| Former integration surface | Private in-crate successor |
| --- | --- |
| `tests/characterization.rs` | `src/compiler/backend_regression/characterization.rs` |
| `tests/lir_golden.rs` | `src/compiler/backend_regression/lir_golden.rs` |
| `tests/native_jit.rs` | `src/compiler/backend_regression/native_jit.rs` |
| `tests/storage_legalization.rs` | `src/compiler/backend_regression/storage_legalization.rs` |
| `examples/categorical_egraph_benchmark.rs` | `src/compiler/backend_regression/categorical_egraph_benchmark.rs` |

## Focused crucible inventory

The EA-4-C module contains 26 focused tests:

| Tests | Contract area |
| --- | --- |
| 001-004 | no-claim, maximal-unknown, unused, and control/iteration publication |
| 005-007 | fail-closed unsupported claims and open admission |
| 008-010 | deterministic identities, canonical bindings, domain separation |
| 011-012 | all resource and reachable transaction boundaries |
| 013 | independent final-core reconstruction |
| 014 | bounded-stack late-failure cleanup |
| 015 | target/backend/local-ID identity exclusion |
| 016 | proof-minting API firewall |
| 017-021 | whole-EA-4 exact/over/overflow/tamper/512-KiB atomic accounting |
| 022-026 | complete component inventory, canonical order, omission/extra/duplicate, and full-byte collision closure |

Pipeline and linker tests separately prove target independence, real source
publication, exact phase order, structured stage reporting, and the
UsageLinearity cutoff across LIR, backend-legal, and JIT requests.

## Validation environment and results

```text
toolchain: stable-x86_64-pc-windows-msvc
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS=2
```

Final gates:

| Command | Result |
| --- | --- |
| `cargo test --lib ea4_a_ -j 2 -- --test-threads=1` | 65 passed |
| `cargo test --lib ea4_b_ -j 2 -- --test-threads=1` | 117 passed |
| `cargo test --lib ea4_c_ -j 2 -- --test-threads=1` | 26 passed |
| `cargo test --doc -j 2` | 6 external EA-4-C compile-fail docs passed |
| `cargo test --doc --all-features -j 2` | 11 compile-fail docs passed, including all 6 EA-4-C firewalls |
| `cargo test --lib -j 2 -- --test-threads=1` | 1,202 passed |
| `cargo test --all-targets -j 2 -- --test-threads=1` | 1,202 library + 1 binary + 2 negative-ABI passed |
| `cargo test --features categorical-egraph-pilot -j 2 -- --test-threads=1` | 1,255 library + 1 binary + 2 negative-ABI + 6 external compile-fail docs passed |
| `cargo test --features heap-vector-pilot -j 2 -- --test-threads=1` | 1,439 passed, 1 intentionally ignored; binary, negative-ABI, and 11 compile-fail docs passed |
| `cargo test --all-features -j 2 -- --test-threads=1` | 1,600 passed, 1 intentionally ignored; binary, negative-ABI, and 11 compile-fail docs passed |
| `cargo check --all-features -j 2` | passed |
| `cargo fmt --all -- --check` | passed |
| `cargo xtask spec-check manifest` | passed |
| `git diff --check` | passed |

The build reports existing unused/dead-code warnings, plus expected dead-code
warnings for physical mechanisms that are no longer production-reachable before
UsageLinearity. No warning was suppressed and no behavior was weakened to make
the matrix pass.

## Final boundary

EA-4 is complete at the EffectAudit boundary. The next compiler milestone is a
real UsageLinearity audit consuming `EffectAuditedCompilation`. Until that pass
exists, production compilation must continue to stop before target signing,
representation classification, LIR construction, backend legalization, JIT,
AOT, or executable publication.
