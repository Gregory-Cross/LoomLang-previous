# MasterGraph MG3 Test and Requirement Inventory

Status: implemented for the controlled `BoolAndSemigroup` vertical slice.

MG3 adds one Loom-native Boolean value space, one pure total `BoolAnd`
morphism, one complete Semigroup model, and one independently replayed finite
associativity certificate. It adds no Lean import, theory extension, runtime
dictionary, decision procedure, or physical compiler mapping.

| Contract | Implementation | Principal tests |
| --- | --- | --- |
| Complete exact model substitution | `model_validation::prepare_concrete_model_core` | `incomplete_or_incompatible_models_fail_before_publication`, `model_construction_order_source_identity_and_policy_are_separated` |
| Method-specific erased evidence | `evidence`, `evidence_validation::build_evidence` | `evidence_policy_and_certificate_failures_are_structured` |
| Independent eight-row certificate replay | `evidence_validation::verify_bool_associativity_certificate` | `finite_bool_associativity_certificate_replays_all_eight_rows`, `certificate_row_order_result_and_binding_tampering_fail_closed` |
| Atomic certified-model publication | `MasterGraphTransaction::stage_certified_model` | `failed_and_stale_model_transactions_preserve_the_published_snapshot` |
| Independent snapshot and edge replay | `evidence_validation::validate_model_storage` | `bool_and_semigroup_commits_queries_and_round_trips_canonically`, `tampered_model_evidence_and_edges_are_rejected_by_replay` |
| External policy overlays | `overlay` | `resolution_overlay_is_separate_exact_and_fail_closed`, `ambiguous_canonical_models_are_rejected` |

The semantic snapshot root binds the model, substitution, evidence, and
certificate. Compiler-support and model-resolution policy have separate
canonical roots and cannot alter mathematical identity.
