# EffectAudit EA-3B Canonical SCC Authority Audit

> Historical V1 audit. Superseded for W1-CM-T-R2 artifacts by
> `EFFECT_AUDIT_EA3B_V2.md`; historical evidence below is intentionally
> preserved.

## Checkpoint

- Starting authority: `b6fc6ef` (`Add scoped EffectAudit call resolution`)
- Contract: `docs/compiler/EFFECT_AUDIT_CONTRACT.md`
- Detailed boundary:
  `docs/compiler/EFFECT_AUDIT_EA3B_CANONICAL_SCC_AUTHORITY.md`
- Scope: canonical frozen-SCC records and deterministic condensation authority

## Implemented authority

EA-3B adds immutable W1-CM definition/protocol identity queries,
`CanonicalOperationalSccRecord`, occurrence- and candidate-sensitive
internal/external/open dependencies, complete versioned canonical encodings,
collision-checked `OperationalSccFingerprint`s, and a deterministic callee-first
condensation order.

The implementation consumes W1-CM SCC membership and validates it. It does not
scan source nodes to reconstruct a competing call graph. It preserves the
current open traversal limitation and creates no fake unknown target.

## Requirement and crucible inventory

| Contract requirement | Focused evidence |
| --- | --- |
| Closed singleton authority | `acyclic_singleton_has_one_closed_record` |
| Direct self recursion | `direct_self_recursion_uses_member_ordinal` |
| Mutual recursion and canonical member order | `mutual_recursion_has_stable_member_order_and_internal_edges` |
| Definition-arena independence | `definition_arena_reordering_preserves_each_scc_bytes` |
| Closed candidate participates in SCC | `closed_candidate_and_backedge_share_one_scc` |
| Candidate arms remain distinct | `multiple_candidate_arms_remain_distinct_records` |
| Duplicate candidate identity rejection | `duplicate_closed_candidate_identity_fails_closed` |
| Shared target at two occurrences | `shared_call_node_produces_two_distinct_occurrence_edges` |
| Exact external dependency | `external_dependency_builds_one_condensation_edge_and_sink_first_order` |
| External target identity sensitivity | `changing_external_target_identity_changes_caller_bytes` |
| Local node/arena noise independence | `local_node_id_noise_does_not_change_scc_bytes` |
| Equal topology, distinct declaration identity | `equal_topology_with_distinct_definition_identity_stays_distinct` |
| Open indirect authority/no fake SCC | `open_indirect_is_explicit_and_creates_no_condensation_node` |
| Typed Option traversal dependency | `option_traversal_open_dependency_is_typed` |
| Typed Vector traversal dependency | `vector_traversal_open_dependency_is_typed` |
| Parallel edge deterministic condensation | `parallel_external_occurrences_do_not_duplicate_condensation_edges` |
| Occurrence and arm sensitivity | `edge_occurrence_and_candidate_arm_are_canonical_byte_authority` |
| Member ordinal sensitivity | `member_ordinal_mutation_changes_canonical_bytes` |
| Condensation cycle rejection | `condensation_cycle_is_rejected_without_merging` |
| Digest reconstruction | `fingerprint_reconstructs_from_complete_canonical_bytes` |
| Forced collision rejection | `forced_fingerprint_collision_fails_closed_on_unequal_bytes` |
| Independent resource ceilings | `each_resource_budget_is_analysis_only_and_fails_transactionally` |

## Boundary findings

Closed indirect calls require exact candidate summaries, not a protocol
operational bound. When an EffectAudit operational contract is installed,
every closed candidate must conform. The current non-maximal contract profile
is exact expression equality and is therefore an `ExactOperationalContract`,
not yet a general subsumption lattice.

Recursive body equations, external resolved-summary digests, traversal
candidate recovery, Iterate, endpoint reasoning, and final audited publication
remain deferred exactly as specified.

## Validation

All commands use `stable-x86_64-pc-windows-msvc`,
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc`, and at most two
build jobs. Final results are recorded after the complete matrix runs.

| Gate | Result |
| --- | --- |
| Focused EA-3B suite | 22 passed |
| Frozen W1-CM suite | 26 passed |
| Frozen EA-1 suite | 10 passed |
| Frozen EA-2 suite | 15 passed |
| Frozen EA-3A suite | 12 passed |
| Default library suite | 420 passed |
| All-targets suite | passed |
| All-features library suite | passed |
| LIR golden suite | 24 passed |
| Native-JIT suite | 67 passed |
| `cargo check` | passed |
| `cargo fmt --all -- --check` | passed |
| `cargo xtask spec-check manifest` | passed |
| `git diff --check` | passed |

The matrix retains the repository's pre-existing warnings. No LIR snapshot,
physical lowering, runtime, or backend source changed.
