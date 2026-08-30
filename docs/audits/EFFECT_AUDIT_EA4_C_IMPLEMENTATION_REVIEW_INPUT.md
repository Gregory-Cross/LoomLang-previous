# EA-4-C Bounded Implementation Review Input

## Review boundary

```text
starting EA-4-B: 432cd4990ab4b89e88f57485be229b412a5acf49
publication:     66e22a8
pipeline seal:   e6f1022
fixture repair:  42fd1b5
contract:        aabca1e01fd58b3ec6577bc5539fd2ae458b8c67
frozen EA-3E:    7d69eea54301f43cd7b71f96f12397ec9f5011c9
```

Review the final EffectAudit publication boundary, canonical final authority,
target-independent pipeline, UsageLinearity cutoff, production backend
firewall, and test-only regression isolation.

Do not infer as implemented:

```text
UsageLinearityAudit
target signing after EffectAudit
representation classification after EffectAudit
new-source LIR or backend-legal publication
new-source JIT or AOT authority
general runtime dictionary lifecycle admission
origin verifier for declared, certified, trusted primitive, or imported claims
open-protocol admission policy
```

## Exact implementation surface

```text
src/compiler/effect_resolution/effect_endpoint/propagation/applicability/
    finalization/behavior/publication.rs
    finalization/behavior/publication/tests.rs

src/compiler/effect_resolution.rs
src/compiler/effect_resolution/effect_endpoint.rs
src/compiler/effect_resolution/effect_endpoint/propagation.rs
src/compiler/effect_resolution/effect_endpoint/propagation/applicability.rs
src/compiler/effect_resolution/effect_endpoint/propagation/applicability/finalization.rs
src/compiler/effect_resolution/effect_endpoint/propagation/applicability/finalization/behavior.rs

src/compiler/pipeline.rs
src/compiler/linker.rs
src/compiler/layout_translator.rs
src/compiler/categorical_egraph.rs
src/compiler/mono_cat_phase.rs
src/compiler/mod.rs
src/lib.rs
Cargo.toml

src/compiler/backend_regression/mod.rs
src/compiler/backend_regression/characterization.rs
src/compiler/backend_regression/lir_golden.rs
src/compiler/backend_regression/native_jit.rs
src/compiler/backend_regression/storage_legalization.rs
src/compiler/backend_regression/categorical_egraph_benchmark.rs
```

## Source evidence map

| Authority | Source |
| --- | --- |
| domain/version and unsupported origin domain | `publication.rs:9-42` |
| ten checked resources and limits | `publication.rs:44-205` |
| fifteen failure stages and structured errors | `publication.rs:208-268` |
| final-record grammar | `publication.rs:270-310` |
| manifest, binding, program identity, readiness | `publication.rs:312-347` |
| sealed EffectAudited typestate | `publication.rs:350-393` |
| sole owning finalization transition | `publication.rs:395-464` |
| production/fixture authority gate | `publication.rs:466-477` |
| final policy and record construction | `publication.rs:479-649` |
| evidence-manifest construction | `publication.rs:651-740` |
| canonical definition bindings | `publication.rs:742-789` |
| final program identity | `publication.rs:791-839` |
| readiness reconstruction | `publication.rs:842-893` |
| independent published validation | `publication.rs:895-927` |
| digest/full-byte collision closure | `publication.rs:929-956` |
| focused C crucibles | `publication/tests.rs:88-342` |
| public sealed result and target-independent driver | `pipeline.rs:78-210` |
| structured UsageLinearity cutoff | `pipeline.rs:228-296`, `669-684` |
| test-only backend regression driver | `pipeline.rs:684-799` |
| production source entry | `linker.rs:111-116` |
| test-only old physical linker path | `linker.rs:118-145` |
| migrated physical regression modules | `src/compiler/backend_regression/` |

Line numbers identify the reviewed implementation lineage and may move under a
bounded repair; review semantic ownership and construction authority, not line
numbers alone.

## Highest-value review questions

1. Can any code outside `publication.rs` construct an
   `EffectAuditedMonoCatProgram` or inject a completed A/B session?
2. Does finalization validate retained A and B authority before using any policy
   result or behavior identity?
3. Can fixture proof authority enter production publication?
4. Does a no-claim program publish without fabricating proof records?
5. Does maximal unknown remain uncertainty rather than become a positive claim?
6. Do unsupported declared-known, declared-complete, and explicit-open cases fail
   before publication?
7. Is each final record bound to the exact use, declaration, behavior identity,
   and proof/admission payload?
8. Is every definition bound to the exact completed component, entry ordinal,
   and behavior identity?
9. Does the manifest/program identity exclude target, ABI, layout, LIR, runtime,
   optimizer, and arena-local authority?
10. Is every digest comparison closed by equality of complete canonical bytes?
11. Does independent reconstruction recompute all final families rather than
    validate stored digests alone?
12. Are all charged resources checked with exact arithmetic and aggregate work?
13. Can an injected late failure return any published typestate or partial
    authority?
14. Is `EffectAuditPipeline::run` target-independent and the only semantic driver?
15. Does every production LIR/backend/JIT request stop at UsageLinearity while
    retaining the exact audit result?
16. Can any public raw helper, optimizer-opening method, linker route, example,
    or fixture bypass the cutoff?
17. Is `BackendRegressionPipeline` absent from non-test builds and incapable of
    publishing production proof authority?
18. Did migration of old integration fixtures preserve their substantive test
    behavior while removing their separate public-crate access?

## Semantic disposition matrix

| Input disposition | EA-4-C V1 result |
| --- | --- |
| no explicit claim | publish; zero final evidence records |
| maximal unknown without explicit claim | publish conservatively |
| unused declaration | publish; declaration remains non-evidence |
| inapplicable use with exact endpoint proof | final inapplicable record |
| declared known | fail closed: no origin verifier |
| declared complete | fail closed: no origin verifier |
| explicit open protocol | fail closed: no admission authority |
| test fixture proof authority | fail closed at production gate |

The four-kind final record grammar is broader than the currently admitted V1
production subset. Representation does not imply proof availability.

## Canonical authority checklist

Verify that canonical bytes are domain-separated and versioned for:

```text
final record
evidence manifest
definition behavior binding
program identity
final readiness
```

Verify that fingerprints remain non-authoritative index hints and that equal
fingerprints with unequal complete bytes fail closed. Verify canonical ordering
uses stable semantic bytes, never arena allocation order or target-local IDs.

## Pipeline firewall checklist

The expected production boundary is:

```text
source/import/binding/elaboration/monomorphization
    -> EffectAuditPipeline
    -> EffectAuditedCompilation
    -> UsageLinearityAuditUnavailable
```

It must not be:

```text
EffectAuditedCompilation
    -> optimizer/signing/classification/LIR/backend/JIT
```

until UsageLinearity exists. Review non-test builds specifically. The
test-only regression driver may exercise historical physical mechanisms but
must not be exported, serialized, accepted by production drivers, or usable as
a proof-bearing transition.

## Focused tests

```text
001-004  conservative successful publication
005-007  unsupported-origin and admission rejection
008-010  deterministic/canonical/domain-separated identity
011      exact and one-below resource budgets
012      every reachable failure stage
013      independent reconstruction
014      bounded-stack late-failure cleanup
015      target/backend/local identity exclusion
016      proof-minting API firewall
```

Pipeline/linker source and execution tests add exact phase ordering,
target-independence, real-source publication, structured errors, and the
LIR/backend/JIT cutoff.

## Validation evidence

```text
toolchain: stable-x86_64-pc-windows-msvc
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS=2
```

```text
cargo test --lib -j 2 -- --test-threads=1
    1192 passed

cargo test --all-targets -j 2 -- --test-threads=1
    1192 library + 1 binary + 2 negative-ABI passed

cargo test --features categorical-egraph-pilot -j 2 -- --test-threads=1
    1245 library + 1 binary + 2 negative-ABI passed

cargo test --features heap-vector-pilot -j 2 -- --test-threads=1
    1429 passed, 1 intentionally ignored
    binary, negative-ABI, and 5 compile-fail docs passed

cargo test --all-features -j 2 -- --test-threads=1
    1590 passed, 1 intentionally ignored
    binary, negative-ABI, and 5 compile-fail docs passed

cargo check --all-features -j 2
cargo fmt --all -- --check
cargo xtask spec-check manifest
git diff --check
    passed
```

## Requested verdict

Return one of:

```text
GO — freeze EA-4-C and proceed to the UsageLinearity contract checkpoint
GO WITH BOUNDED EA-4-C REPAIR
NO-GO — reopen a named EA-4-C invariant
```

Do not recommend backend publication before a real UsageLinearity transition.
