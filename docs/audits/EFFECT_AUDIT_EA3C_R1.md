# EffectAudit EA-3C-R1 Authority Correction Audit

## Checkpoint

- Frozen authority commit: `c4b85ae1687da9d5bc6b63c95f377fab33258dbd`
  (`Correct EffectAudit recursive authority`)
- Freeze tag: `loom-v0.3.2-ea3c-r1`
- Superseded checkpoint: `0a5d594` (`Resolve finite EffectAudit recursive equations`)
- Authority retained: finite recursive member equations and explicit member-entry coordinates
- Scope: bounded correctness repair only; no traversal recovery, `Iterate`, endpoint authority, EA-3D, or EA-4 publication
- Next checkpoint: W1-CM-T contract review, then traversal candidate recovery
- EA-3D status: blocked until W1-CM-T and regenerated traversal-aware SCC authority

## Corrected authority

EA-3C-R1 publishes `DefinitionMayFailureIndex` for every completed definition.
Acyclic definitions derive their index from the resolved root and require the
already-completed index of every concrete callee. Recursive SCCs retain the
finite monotone least-fixed-point solve. Missing callee index authority is a
structured error; a shallow projected recursive marker is never substituted as
evidence of no recoverable failure.

Every projected summary now carries an explicit completeness classification.
Recursive equation/member requirements propagate through sequences, choices,
definition calls, and arbitrary acyclic wrapper chains. Non-maximal candidate
bounds over those projections are recorded as `PendingOperationalBoundCheck`
records for equation-aware discharge by EA-4. Maximal unknown bounds remain
conservatively admissible, and exact acyclic candidates remain immediately
checkable.

EA-3C reconstructs and compares the full presently available EA-3B dependency
identity for internal, external, and open edges. The comparison includes source
member, occurrence, dispatch arm, edge/open kind, target member or stable target,
and protocol identity. Bound IDs are additionally checked against their exact
protocol identity. Candidate order is consumed exactly as W1-CM authority:
W1-CM encoding, EA-3B, and EA-3C reject noncanonical order rather than sorting
it locally.

The production transition now returns sealed `Ea3cReadyOperationalProgram`.
Construction proves SCC authority, one summary and may-failure index per
definition, valid equation/member entries, and well-formed pending bound
coordinates. The earlier EA-3A artifact remains a distinct base type and cannot
be passed to a future EA-3D API as EA-3C-ready authority.

## Focused crucibles

| Requirement | Evidence |
| --- | --- |
| Failure propagation through three acyclic wrappers into another recursive SCC | `ea3c_may_failure_index_crosses_arbitrary_acyclic_wrappers` |
| Missing target may-failure authority fails closed | `definition_invocation_fails_closed_when_target_may_failure_index_is_missing` |
| Marker-only recursive candidate bound is deferred | `ea3c_recursive_candidate_exact_bound_is_deferred_to_equation_authority` |
| Maximal unknown bound makes no false exactness claim | `ea3c_maximal_unknown_bound_needs_no_recursive_exactness_claim` |
| Public production entry returns ready typestate | `ea3c_public_entry_returns_only_the_ready_typestate` |
| Internal edge-kind tamper rejection | `ea3c_tampered_internal_edge_kind_is_rejected` |
| External edge-kind tamper rejection | `ea3c_tampered_external_edge_kind_is_rejected` |
| Open dependency-kind tamper rejection | `ea3c_tampered_open_dependency_kind_is_rejected` |
| Candidate dispatch-arm tamper rejection | `ea3c_tampered_dispatch_arm_is_rejected` |
| Invocation occurrence-path tamper rejection | `ea3c_tampered_occurrence_path_is_rejected` |
| Internal target-member tamper rejection | `ea3c_tampered_internal_target_member_is_rejected` |
| External target-identity tamper rejection | `ea3c_tampered_external_target_identity_is_rejected` |
| Protocol bound-ID tamper rejection | `ea3c_tampered_protocol_bound_identity_is_rejected` |
| Noncanonical candidate order is rejected, not repaired | `reversed_closed_candidate_identity_order_is_rejected_not_repaired` and `closed_multi_candidate_dispatch_uses_shared_summaries_and_unique_arms` |
| Exact checked-division priority remains ordered authority | `ea3c_recursive_division_preserves_prioritized_failure_cases` |

## Explicit remaining prerequisites

- W1-CM-T must recover exact traversal callback candidates from already-frozen
  callable value flow before EA-3D. This repair does not infer them.
- Current W1-CM can publish only singleton exact closed candidate construction
  authority. A production resolver crucible containing one internal and one
  external candidate in the same closed set is therefore deferred to W1-CM-T.
  EA-3C-R1 tests the singleton internal case and the heterogeneous equation
  representation, but makes no claim that present W1-CM can originate the
  unavailable heterogeneous value-flow fixture.
- Closed traversal edge authority must add a canonical traversal kind when
  W1-CM-T makes those edges constructible.
- EA-4 must provide sealed provenance for non-maximal production protocol bounds
  and discharge all pending recursive candidate checks from equation/member
  authority.
- The source representation of failure-free recursion remains
  `Totality::GeneralRecursive` plus `OrderedFailureExpr::Empty`; no Rust
  `PureTotal` variant exists or is introduced.

## Validation record

All commands use `stable-x86_64-pc-windows-msvc`,
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-release-repair-msvc`, and at most
two build jobs.

| Command | Result |
| --- | --- |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_resolution:: -j 2` | 58 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_scc:: -j 2` | 23 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::callable_materialization:: -j 2` | 26 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib -j 2` | 467 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib --all-features -j 2` | 863 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2` | passed: 467 library, 1 binary, 7 characterization, 24 LIR golden, 67 native-JIT, 2 negative-ABI, and 4 storage-legalization tests |
| `cargo +stable-x86_64-pc-windows-msvc test --test lir_golden -j 2 -- --test-threads=1` | 24 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --test native_jit -j 2 -- --test-threads=1` | 67 passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc check --all-features -j 2` | passed; established warnings only |
| `cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest` | passed |
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | passed |
| `git diff --check` | passed |
