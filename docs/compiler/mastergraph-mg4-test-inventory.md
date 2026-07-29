# MasterGraph MG4 Test and Requirement Inventory

Status: implemented for the controlled `LoomMonoidFixture` and
`BoolAndMonoid` vertical slice.

MG4 adds one explicit Semigroup-to-Monoid inclusion, a derived effective
inherited view, one nullary `BoolTrue` morphism, one complete child model, two
independently replayed finite identity certificates, and one derived parent
model reduct that resolves exactly to the existing `BoolAndSemigroup` model.
It adds no Lean import, runtime dictionary, decision procedure, Group theory,
or physical compiler mapping.

| Contract | Implementation | Principal tests |
| --- | --- | --- |
| Parent-to-child total inclusion | `extension_validation::build_extension_bundles` | `canonical_monoid_extension_is_atomic_queryable_and_round_trips`, `extension_staging_order_and_flattening_do_not_change_identity` |
| Parent-owned inherited identities | `extension::FlattenedTheoryView` | `canonical_monoid_extension_is_atomic_queryable_and_round_trips` |
| Nullary operation typing | `extension_validation::validate_term` | `nullary_one_is_well_sorted_and_rejects_arguments` |
| Pointwise diamond coherence | `compose_theory_mappings`, `validate_diamond_coherence` | `composed_diamond_maps_must_agree_by_stable_identity` |
| Exact derived parent reduct | `reduct::derive_model_reduct` | `exact_reduct_resolves_existing_parent_model_by_bytes`, `reduct_with_different_evidence_is_not_silently_deduplicated` |
| Exact inherited certificate evidence | `reduct::validate_inherited_law_evidence` | `inherited_associativity_evidence_is_exact_and_certificate_checked` |
| Complete identity certificates | `monoid_validation::verify_identity_certificate` | `identity_certificate_tampering_fails_closed`, `identity_rows_must_be_complete_unique_and_ordered` |
| Atomic certified child-model publication | `MasterGraphTransaction::stage_bool_monoid_model` | `failed_and_stale_monoid_transactions_preserve_snapshot` |
| Independent snapshot and edge replay | `monoid_validation::validate_bool_monoid_storage` | `bool_and_monoid_commits_replays_reduces_and_round_trips`, `tampered_monoid_edges_are_rejected` |

The semantic snapshot root binds the authoritative extension graph, local
Monoid declarations, child model, identity evidence, certificates, and reduct
identity. The flattened inherited view and typed edges are reconstructed
derived indexes and cannot repair semantic authority.
