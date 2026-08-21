# EffectAudit EA-3C Finite Recursive Equations Audit

> Superseded as a conformance freeze by EA-3C-R1. The finite-equation
> architecture remains authoritative, but commit `0a5d594` under-approximated
> may-failure reachability through acyclic wrappers and treated shallow
> recursive projections as exact candidate-bound authority. See
> `EFFECT_AUDIT_EA3C_R1.md`.

## Checkpoint

- Starting authority: `bba08b7` (`Add canonical EffectAudit SCC authority`)
- Umbrella contract: `docs/compiler/EFFECT_AUDIT_CONTRACT.md`
- Detailed boundary:
  `docs/compiler/EFFECT_AUDIT_EA3C_RECURSIVE_EQUATIONS.md`
- Scope: finite recursive member equations, explicit entry projections,
  direct dependency manifests, and recursive may-failure indexes

## Implemented authority

EA-3C extends the EA-3A typed immutable expression arena with scoped recursive
member invocations. It consumes EA-3B's exact callee-first order, publishes one
atomic equation set per recursive SCC, and gives each member definition its own
entry projection. External calls retain shared completed summary IDs; open
calls retain exact bound IDs or explicit unknown authority.

The resolver does not unfold recursion or rebuild the call graph. Closed
dispatch arms remain heterogeneous resolved-expression arms in canonical W1-CM
candidate order. Direct manifests are reconstructed and compared against the
EA-3B record before a result can escape.

Recoverable failures remain independent of recursive termination. The exact
equation graph is ordered authority, while `RecursiveFailureIndex` is a finite
least-fixed-point may-fail index with a separate unknown flag.

## Requirement and crucible inventory

| Contract requirement | Focused evidence |
| --- | --- |
| Finite self-recursive equation | `ea3c_direct_self_recursion_is_one_finite_equation` |
| Two-member mutual equations | `ea3c_mutual_recursion_has_two_member_equations` |
| No unfolding/body cloning | `ea3c_recursive_body_is_not_cloned_or_expanded` |
| Arena-independent member order | `ea3c_member_order_is_independent_of_graph_arena_noise` |
| Pure recursive totality/failure split | `ea3c_pure_self_recursion_is_general_recursive_without_failures` |
| Checked failure before recursion | `ea3c_checked_add_before_recursion_preserves_overflow` |
| Ordered division cases | `ea3c_recursive_division_preserves_prioritized_failure_cases` |
| Exact failure equation marker | `ea3c_failure_projection_retains_recursive_equation_authority` |
| Known case plus open unknown | `ea3c_open_unknown_keeps_known_failure_index` |
| Synthetic ordered effect prefix | `ea3c_synthetic_effect_prefix_stays_before_recursion` |
| Callable-environment resource prefix | `ea3c_callable_environment_resource_prefix_stays_visible` |
| Resources do not prove termination | `ea3c_resources_do_not_imply_termination_or_publication` |
| Recursive-current member target | `ea3c_recursive_current_targets_the_reserved_member` |
| Closed internal candidate arm | `ea3c_closed_internal_candidate_is_a_recursive_choice_arm` |
| Shared external summary | `ea3c_external_call_uses_one_shared_completed_summary` |
| Heterogeneous arm representation | `ea3c_heterogeneous_choice_arms_share_one_dispatch_region` |
| Distinct recursive invocation scopes | `ea3c_two_recursive_occurrences_keep_distinct_scopes` |
| Exact direct external manifest | `ea3c_recursive_scc_records_exact_direct_external_dependency` |
| External caller selects member entry | `ea3c_acyclic_caller_enters_exact_recursive_member_summary` |
| External identity sensitivity | `ea3c_external_target_identity_change_changes_manifest_authority` |
| Callee-first order rejection | `ea3c_rejects_non_callee_first_resolution_order` |
| Exact bounded-open dependency | `ea3c_bounded_open_call_records_exact_bound_dependency` |
| Conservative unbounded open call | `ea3c_unbounded_open_call_is_conservative_unknown` |
| No fake open-call member/SCC | `ea3c_open_call_creates_no_fake_member_or_scc` |
| Transaction abort on member failure | `ea3c_member_failure_aborts_without_publishing_a_program` |
| Recursive-reference budget | `ea3c_recursive_reference_budget_fails_analysis_only` |
| Tampered SCC membership rejection | `ea3c_tampered_scc_membership_is_rejected` |
| Exact traversal/Iterate deferrals | `ea3c_traversal_and_iterate_remain_exact_deferrals` |
| Direct-only dependency manifests | `ea3c_direct_dependency_manifest_is_not_transitive` |
| Mutual failure fixed point | `ea3c_mutual_failure_fixed_point_reaches_both_entries` |
| Explicit per-member entry | `ea3c_mutual_entries_select_their_own_canonical_member` |
| SCC/equation identity separation | `ea3c_equation_authority_is_distinct_from_scc_fingerprint` |

## Boundary findings

The current effect/failure/resource `RecursiveScc` variants carry EA-3B
fingerprints and are not standalone mutual-entry authority. EA-3C therefore
keeps the resolved equation arena and `DefinitionOperationalBody` inseparable
from those projections. EA-4 may canonicalize a member-sensitive completed
summary, but it must not treat the structural fingerprint as that identity.

No sealed nonreturning endpoint authority exists at this checkpoint. The
failure index follows all structurally ordered sequence children and records
that limitation; EA-3E owns endpoint-aware pruning.

Traversal and `Iterate` still fail explicitly and transactionally for EA-3D.
No usage/linearity, physical layout, target ABI, LIR, runtime, or backend
authority was added.

## Validation

All commands use `stable-x86_64-pc-windows-msvc`,
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-release-repair-msvc`, and at most
two build jobs.

| Gate | Result |
| --- | --- |
| Focused EA-3C suite | 32 passed |
| Frozen EA-3A suite | 12 passed |
| Frozen EA-3B suite | 22 passed |
| Frozen EA-2 suite | 15 passed |
| Frozen EA-1 suite | 10 passed |
| Frozen W1-CM suite | 26 passed |
| Default library suite | 452 passed |
| All-targets suite | passed |
| All-features library suite | 848 passed |
| LIR golden suite | 24 passed |
| Native-JIT suite | 67 passed |
| `cargo check` | passed |
| `cargo fmt --all -- --check` | passed |
| `cargo xtask spec-check manifest` | passed |
| `git diff --check` | passed |

The matrix retains the repository's pre-existing warnings. No LIR snapshot,
physical lowering, runtime, native backend, MasterGraph, Lean importer, or
LoomLab production source changed.
