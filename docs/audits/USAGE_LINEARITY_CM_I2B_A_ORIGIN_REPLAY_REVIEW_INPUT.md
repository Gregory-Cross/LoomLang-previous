# UL-CM-I2B-A Private Origin Replay Review Input

Status: bounded I2B-A verification gate complete and ready to freeze. No
production V5 publication is claimed.

## Authority lineage

| Role | Commit |
| --- | --- |
| Frozen UL-CM handoff contract | `65a1560f34b93106ca56a8e4fb27f1a08e13da55` |
| Frozen I2A implementation | `e28b9d151a86edfe1955d417b3500f139bd0ac9f` |
| I2B-A private replay implementation | `c0e0b964e1447cb7cd91540cdc06c6eeb576df60` |
| I2B-A authority verification gate | `77f4c0d51390796169aebcccfd328debc27714e9` |

## Review question

Does the private replay reconstruct strictly richer occurrence-local candidate
origin authority from sealed MonoCat/CM and I2A/I1 facts, while leaving
production V4 and every downstream phase unchanged?

## Exact source surface

```text
src/compiler/callable_materialization/usage_linearity_handoff_v5.rs
src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_origin.rs
```

The first file declares the private stable identity domains, invokes the replay
from the existing test-only nonauthority validator, and contains the controlled
crucibles. The second owns the complete private replay implementation.

## Review invariants

1. V4 candidate sets are never used as provenance input.
2. Each closed candidate contains its exact direct-definition subject plus
   every sealed construction/recursive-current subject encountered by flow replay.
3. Candidate origins are retained per structural occurrence and candidate arm.
4. Equal helper definitions do not merge distinct constructions.
5. Missing returned-origin authority becomes `Open`, never guessed.
6. Native replay records and root identity seal before V4 is consulted.
7. Erasing origins then exactly reproduces V4 definitions and dense arm ordinals.
8. V4 candidate ordinals and V2 definition bytes never seed V5 identities.
9. Stable bytes exclude local arena IDs and worklist order.
10. Reverse-order independent reconstruction compares complete records and
   canonical bytes.
11. Production V4, EffectAudit, UsageLinearity, and backend authority are
   unchanged.

## Crucible results

| Concern | Executable evidence |
| --- | --- |
| DirectDefinition(D) coexists with C0 at U and C1 at V | `i2b_a_replay_retains_exact_occurrence_local_origins_and_erases_to_v4` |
| W retains the same exact C0/C1 identities | same test compares the full origin identity set |
| removing either mixed origin or retaining definition-only rejects | same test; reverse reconstruction mismatch |
| global helper-origin union at U rejects | same test; reverse reconstruction mismatch |
| missing origin at W rejects | same test; reverse reconstruction mismatch |
| allocation/worklist perturbation is canonical | `i2b_a_replay_is_stable_under_monocat_allocation_perturbation` plus reverse replay |
| V4 ordinal mutation leaves sealed V5 bytes unchanged and fails only projection | `i2b_a_v4_ordinals_are_projection_only_and_never_seed_v5_identity` |
| exact resource limits and aggregate ceiling | `i2b_a_origin_replay_resource_limits_are_exact_and_fail_closed` |
| bounded stack and private boundary | `i2b_a_origin_replay_is_bounded_stack_and_private` |
| open source/result authority stays conservative | existing callable-parameter, invocation-result, and open-join CM tests, all run through the private validator |
| identity digest collision closure | `full_bytes_close_digest_collisions_and_tamper` includes all five I2B-A domains |

## Validation record

Environment:

```text
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS=2
toolchain=stable-x86_64-pc-windows-msvc
```

Executed before documentation commit:

```text
cargo test --lib i2b_a_ -j 2 -- --test-threads=1
    5 passed

cargo test --lib usage_linearity_handoff_v5 -j 2 -- --test-threads=1
    20 passed

cargo test --lib compiler::callable_materialization -j 2 -- --test-threads=1
    76 passed

cargo test --lib -j 2 -- --test-threads=1
    1239 passed

cargo test --all-features --lib -j 2 -- --test-threads=1
    1637 passed; 1 ignored
```

Final documentation/conformance gates:

```text
cargo fmt --all -- --check
    passed

cargo check --all-features -j 2
    passed

cargo xtask spec-check manifest
    passed

cargo test --lib compiler::backend_regression::lir_golden -j 2 -- --test-threads=1
    24 passed

cargo test --lib compiler::backend_regression::native_jit -j 2 -- --test-threads=1
    67 passed

cargo test --doc -j 2
    6 passed

cargo test --all-features --doc -j 2
    11 passed

git diff --check
    passed
```

## Explicit nonclaims

```text
general UL-CM-I2 complete:                 NO
CallableTopology V5 published:            NO
production CandidateKnowledgeState changed: NO
EffectAudit predecessor migrated:         NO
EffectAuditedProgramIdentity reminted:     NO
UsageLinearity implemented:               NO
target/backend phases reopened:           NO
```
