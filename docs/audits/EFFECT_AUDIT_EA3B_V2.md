# EffectAudit EA-3B V2 Audit

Status: implementation complete; validation record completed at checkpoint

Starting authority: `1e14265270e06b9f37f05d4ed3d44c3aa08a71f5`

Starting tag: `loom-v0.3.2-w1-cm-t-r2`

Implementation commit: `1d31d26f5516a6a39985dee6b6bf49542f87fbad`

## Result

EA-3B now publishes `CanonicalSccOperationalAuthorityV2`, bound to complete
W1-CM V4 topology bytes. Closed traversal edges retain exact OptionMap or
VectorMap kind and callback-component path. Mixed dispatch arms retain their
global W1-CM ordinals across internal/external partitioning. SCC V2 bytes use
the grammar frozen in
`docs/compiler/EFFECT_AUDIT_EA3B_V2_CANONICAL_SCC_AUTHORITY.md`.

No W1-CM candidate, call edge, SCC membership, completeness, canonical
identity, or topology byte was modified by this checkpoint.

## Controlled dependency counts

| Fixture | Internal traversal | External traversal | Open traversal | Condensation pairs |
| --- | ---: | ---: | ---: | ---: |
| closed external OptionMap | 0 | 1 | 0 | 1 |
| closed external VectorMap | 0 | 1 | 0 | 1 |
| closed internal OptionMap cycle | 1 | 0 | 0 | 0 |
| closed internal VectorMap cycle | 1 | 0 | 0 | 0 |
| open OptionMap | 0 | 0 | 1 | 0 |
| open VectorMap | 0 | 0 | 1 | 0 |

The internal-cycle fixtures also contain one ordinary backedge. The mixed
fixture contains one traversal arm in each concrete partition; the union is
exactly dense over arms `0..2`.

## Adversarial coverage

Focused crucibles cover V2 singleton/direct/mutual/indirect authority,
definition and node-arena perturbation, internal and external Option/Vector
edges, mixed dispatch partitions, open kinds, callback paths, candidate order
and ordinals, false completeness in both directions, source substitution with
colliding fingerprints, independent traversal-kind tampering, parallel
language-edge preservation, condensation deduplication/cycles/order, digest
collisions, every resource budget, four exact byte vectors, and a 16,384-SCC
chain on a 512 KiB stack.

## Validation

Environment:

```text
toolchain = stable-x86_64-pc-windows-msvc
CARGO_TARGET_DIR = C:\Users\gregg\Loom-target-release-repair-msvc
CARGO_BUILD_JOBS = 2
```

| Command | Result |
| --- | --- |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_scc:: -j 2` | 38 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::callable_materialization:: -j 2` | 56 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_resolution:: -j 2` | 58 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib -j 2` | 512 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib --all-features -j 2` | 908 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2` | 512 library, 1 binary, 7 characterization, 24 LIR golden, 67 native-JIT, 2 negative-ABI, and 4 storage-legalization tests passed |
| `cargo +stable-x86_64-pc-windows-msvc test --test lir_golden -j 2 -- --test-threads=1` | 24 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --test native_jit -j 2 -- --test-threads=1` | 67 passed |
| `cargo +stable-x86_64-pc-windows-msvc check --all-features -j 2` | passed |
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | passed |
| `cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest` | passed |
| `git diff --check` | passed |

Existing unrelated compiler warnings are unchanged.

## Explicit deferrals

EffectAudit preparation/coordinator, topology-bound operational bounds,
traversal/Iterate resolution, control-bearing EA-3C regeneration, EA-3D,
EA-3E, and EA-4 were not started.
