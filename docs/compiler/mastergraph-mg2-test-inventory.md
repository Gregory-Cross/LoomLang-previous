# MasterGraph MG2 Test and Requirement Inventory

Status: implemented at the first direct-Rust `Semigroup` vertical slice.

MG2 adds no Lean parsing, models, evidence, theory extensions, runtime
dictionaries, or physical compiler mappings. Its authority is one immutable,
atomic, first-order algebraic-theory bundle.

| Contract | Implementation | Principal tests |
| --- | --- | --- |
| Owner-relative theory identity | `theory_validation::prepare_theory`, `child_key` | `construction_order_and_alpha_renaming_preserve_semantic_identity`, `operation_arity_argument_order_and_child_ordinal_change_identity` |
| Exact term arity and sort inference | `validate_term`, `validate_proposition` | `malformed_terms_are_rejected_recursively`, `wrong_argument_and_equality_sorts_are_rejected` |
| Closed De Bruijn scope | `validate_proposition`, `validate_term` | `de_bruijn_batch_is_nearest_first_and_names_are_diagnostic_only`, `expression_depth_limit_rejects_before_publication` |
| Direct/closure dependency reconstruction | `reconstruct_typed_edges` | `canonical_semigroup_fixture_commits_queries_and_round_trips`, `direct_and_closure_dependency_tampering_is_rejected` |
| Independent snapshot replay | `validate_theory_storage` | `canonical_semigroup_fixture_commits_queries_and_round_trips`, `tampered_typed_edges_fail_independent_validation` |
| Atomic publication and rollback | `MasterGraphTransaction::stage_theory`, `MasterGraphStore` | `aborting_at_each_prepublication_phase_preserves_every_published_index`, `stale_theory_commit_is_rejected_without_overwrite` |

The controlled fixture contains exactly one universe parameter, one theory
sort, one curried binary multiplication operation, one closed associativity
proposition, and one law whose evidence disposition is explicitly deferred to
the later model/evidence milestone.
