use super::*;
use crate::compiler::effect_audit::{
    FailureAndTotalitySummary, ResourceObservation, SemanticEffectIdentity,
};
use crate::compiler::effect_preparation::{
    EffectAuditPreparationBudgets, EffectAuditPreparationSession,
};
use crate::compiler::effect_resolution::recursive_tests;

fn ea3e_identity() -> Ea3eReadyOperationalProgram {
    super::super::resolve_ea3e(super::super::tests::identity_ready()).unwrap()
}

fn ea3e_open(explicit: bool) -> Ea3eReadyOperationalProgram {
    super::super::resolve_ea3e(super::super::tests::open_ready(explicit)).unwrap()
}

fn ea3e_known() -> Ea3eReadyOperationalProgram {
    super::super::resolve_ea3e(super::super::tests::known_ready()).unwrap()
}

fn ea3e_complete() -> Ea3eReadyOperationalProgram {
    super::super::resolve_ea3e(super::super::tests::complete_ready(None)).unwrap()
}

fn ea3e_unused() -> Ea3eReadyOperationalProgram {
    let source = recursive_tests::materialized_ea3d_identity_program();
    let entry = source.module().entry_point.unwrap();
    let protocol = source.module().callable_signatures.by_definition[entry].unwrap();
    let bound = OperationalSummary::total_and_observation_free();
    let outcome = recursive_tests::prepare_ea3d_outcome_with_bound(source, protocol, Some(&bound));
    super::super::resolve_ea3e(
        crate::compiler::effect_resolution::resolve_ea3d_outcome(outcome).unwrap(),
    )
    .unwrap()
}

fn ea3e_with_bound(bound: &OperationalSummary) -> Ea3eReadyOperationalProgram {
    let (source, protocol, _) =
        recursive_tests::materialized_ea3d_open_traversal_program(PrimitiveId::VectorMap);
    let outcome = recursive_tests::prepare_ea3d_outcome_with_bound(source, protocol, Some(bound));
    super::super::resolve_ea3e(
        crate::compiler::effect_resolution::resolve_ea3d_outcome(outcome).unwrap(),
    )
    .unwrap()
}

fn ea3e_two_declarations_two_uses() -> Ea3eReadyOperationalProgram {
    let (source, first, second) =
        recursive_tests::materialized_ea3d_equal_canonical_protocol_use_program(true);
    let first_canonical = source
        .callable_topology()
        .canonical_protocol_identity(first)
        .unwrap()
        .clone();
    let second_canonical = source
        .callable_topology()
        .canonical_protocol_identity(second)
        .unwrap()
        .clone();
    let mut preparation =
        EffectAuditPreparationSession::begin(source, EffectAuditPreparationBudgets::default())
            .unwrap();
    let bound = OperationalSummary::total_and_observation_free();
    preparation
        .bounds_builder()
        .insert_declared_contract(first, &first_canonical, &bound)
        .unwrap();
    preparation
        .bounds_builder()
        .insert_declared_contract(second, &second_canonical, &bound)
        .unwrap();
    super::super::resolve_ea3e(
        crate::compiler::effect_resolution::resolve_ea3d_outcome(preparation.resolve().unwrap())
            .unwrap(),
    )
    .unwrap()
}

fn component_insensitive(totality: Totality) -> OperationalSummary {
    OperationalSummary {
        effects: SemanticEffectExpr::UnknownOrdered,
        failure: FailureAndTotalitySummary {
            totality,
            ordered_failures: OrderedFailureExpr::UnknownOrdered,
        },
        resources: ResourceObservationExpr::UnknownOrdered,
    }
}

fn session(ea3e: Ea3eReadyOperationalProgram) -> EffectAuditFinalizationSession {
    prepare_ea4a(ea3e, Ea4aBudgets::default(), None).unwrap()
}

fn registry() -> Ea4OriginPolicyRegistry {
    reconstruct_origin_registry(&mut Ea4aMeter::new(Ea4aBudgets::default())).unwrap()
}

fn assert_preimage(
    declarations: &[ExplicitBoundDeclarationId],
    relation: &[(ExplicitBoundUseId, ExplicitBoundDeclarationId)],
    expected: &[&[u32]],
) {
    let (preimages, _) = reconstruct_declaration_preimages(
        declarations,
        relation,
        &mut Ea4aMeter::new(Ea4aBudgets::default()),
    )
    .unwrap();
    let actual = preimages
        .iter()
        .map(|record| record.uses.iter().map(|id| id.0).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let expected = expected
        .iter()
        .map(|values| values.to_vec())
        .collect::<Vec<_>>();
    assert_eq!(actual, expected);
}

#[test]
fn ea4_a_001_all_five_origin_variants_are_exhaustively_classified() {
    let registry = registry();
    assert_eq!(registry.records.len(), 5);
    assert_eq!(
        registry
            .records
            .iter()
            .map(|record| record.origin)
            .collect::<BTreeSet<_>>(),
        OriginClass::ALL.into_iter().collect()
    );
}

#[test]
fn ea4_a_002_missing_origin_policy_fails() {
    assert_eq!(
        reconstruct_origin_registry_in_order(
            &OriginClass::ALL[..4],
            &mut Ea4aMeter::new(Ea4aBudgets::default()),
        ),
        Err(Ea4aError::OriginRegistryMismatch)
    );
}

#[test]
fn ea4_a_003_duplicate_origin_policy_fails() {
    let duplicate = [
        OriginClass::DeclaredProtocolContract,
        OriginClass::DeclaredProtocolContract,
        OriginClass::TrustedPrimitiveContract,
        OriginClass::ImportedVerifiedContract,
        OriginClass::ExplicitAdmission,
    ];
    assert_eq!(
        reconstruct_origin_registry_in_order(
            &duplicate,
            &mut Ea4aMeter::new(Ea4aBudgets::default()),
        ),
        Err(Ea4aError::OriginRegistryMismatch)
    );
}

#[test]
fn ea4_a_004_origin_dispatch_contains_no_wildcard_fallback() {
    let source = include_str!("../finalization.rs");
    let dispatch = source
        .split("fn from_kind")
        .nth(1)
        .unwrap()
        .split("fn tag")
        .next()
        .unwrap();
    assert!(!dispatch.contains("_ =>"));
    for name in [
        "DeclaredProtocolContract",
        "VerifiedCertificate",
        "TrustedPrimitiveContract",
        "ImportedVerifiedContract",
        "ExplicitAdmission",
    ] {
        assert!(dispatch.contains(name));
    }
}

#[test]
fn ea4_a_005_producer_census_reconstructs_exactly() {
    validate_producer_census(&registry(), &mut Ea4aMeter::new(Ea4aBudgets::default())).unwrap();
}

#[test]
fn ea4_a_006_only_declared_contract_has_named_reachable_producer() {
    let registry = registry();
    let reachable = registry
        .records
        .iter()
        .filter(|record| record.producer == ProducerReachability::ReachableNamedProductionInsertion)
        .map(|record| record.origin)
        .collect::<Vec<_>>();
    assert_eq!(reachable, [OriginClass::DeclaredProtocolContract]);
}

#[test]
fn ea4_a_007_new_non_test_insertion_path_trips_architecture_guard() {
    let source = include_str!("../../../../../effect_preparation.rs");
    let production = source.split("#[cfg(test)]\nmod tests").next().unwrap();
    assert!(!production.contains("pub(crate) fn insert("));
    assert_eq!(production.matches("self.insert(").count(), 1);
    assert_eq!(production.matches("insert_declared_contract").count(), 1);
    assert_eq!(
        production
            .matches("OperationalBoundClaimOriginKind::DeclaredProtocolContract")
            .count(),
        2
    );
    for unsupported in [
        "OperationalBoundClaimOriginKind::VerifiedCertificate",
        "OperationalBoundClaimOriginKind::TrustedPrimitiveContract",
        "OperationalBoundClaimOriginKind::ImportedVerifiedContract",
        "OperationalBoundClaimOriginKind::ExplicitAdmission",
    ] {
        assert_eq!(production.matches(unsupported).count(), 1);
    }
}

#[test]
fn ea4_a_008_origin_registry_bytes_are_insertion_order_independent() {
    let forward = registry();
    let mut reversed = OriginClass::ALL;
    reversed.reverse();
    let reverse = reconstruct_origin_registry_in_order(
        &reversed,
        &mut Ea4aMeter::new(Ea4aBudgets::default()),
    )
    .unwrap();
    assert_eq!(forward.canonical_bytes, reverse.canonical_bytes);
    assert_eq!(forward.fingerprint, reverse.fingerprint);
}

#[test]
fn ea4_a_009_equal_digest_with_unequal_bytes_fails_closed() {
    let left = registry();
    let mut right = left.clone();
    right.canonical_bytes[0] ^= 1;
    assert_eq!(
        ensure_registry_digest_bytes_agree(&left, &right),
        Err(Ea4aError::CanonicalDigestCollision)
    );
}

#[test]
fn ea4_a_010_primitive_registry_reconstructs_complete_facts() {
    let ready = ea3e_identity();
    let ea1 = retained_bounds(&ready.propagation.base.source).ea1();
    for primitive in PrimitiveId::ALL.iter().copied() {
        ea1.derive_local_facts(&MonoCatNode::CatPrimitive {
            primitive,
            arity: primitive.semantic_arity(),
        })
        .unwrap();
    }
    assert!(!ea1.primitive_registry_canonical_bytes().is_empty());
}

#[test]
fn ea4_a_011_primitive_arity_mismatch_fails() {
    let ready = ea3e_identity();
    let ea1 = retained_bounds(&ready.propagation.base.source).ea1();
    assert_eq!(
        check_primitive_claim(
            ea1,
            PrimitiveId::BoolAnd,
            1,
            &OperationalSummary::total_and_observation_free(),
            &mut Ea4aMeter::new(Ea4aBudgets::default()),
            None,
        ),
        Err(Ea4aError::PrimitiveFactAuthorityMismatch)
    );
}

#[test]
fn ea4_a_012_primitive_local_fact_mismatch_fails() {
    let ready = ea3e_identity();
    let ea1 = retained_bounds(&ready.propagation.base.source).ea1();
    assert!(matches!(
        check_primitive_claim(
            ea1,
            PrimitiveId::I64AddChecked,
            2,
            &OperationalSummary::total_and_observation_free(),
            &mut Ea4aMeter::new(Ea4aBudgets::default()),
            None,
        ),
        Err(Ea4aError::PrimitiveFactAuthorityMismatch)
    ));
}

#[test]
fn ea4_a_013_matching_primitive_facts_do_not_create_origin_proof() {
    let ready = ea3e_identity();
    let ea1 = retained_bounds(&ready.propagation.base.source).ea1();
    let check = check_primitive_claim(
        ea1,
        PrimitiveId::BoolAnd,
        2,
        &OperationalSummary::total_and_observation_free(),
        &mut Ea4aMeter::new(Ea4aBudgets::default()),
        None,
    )
    .unwrap();
    assert_eq!(check.primitive, PrimitiveId::BoolAnd);
    assert_eq!(
        policy_for_origin(OriginClass::TrustedPrimitiveContract).1,
        OriginVerifierAvailability::UnsupportedNoPrimitiveToProtocolDeclarationBridge
    );
}

#[test]
fn ea4_a_014_unrelated_protocol_cannot_validate_primitive_origin() {
    let (producer, verifier) = policy_for_origin(OriginClass::TrustedPrimitiveContract);
    assert_eq!(
        producer,
        ProducerReachability::UnreachableInFrozenProduction
    );
    assert_eq!(
        verifier,
        OriginVerifierAvailability::UnsupportedNoPrimitiveToProtocolDeclarationBridge
    );
}

#[test]
fn ea4_a_015_isolated_primitive_checker_cannot_mint_successor() {
    let source = include_str!("../finalization.rs");
    let checker = source
        .split("fn check_primitive_claim")
        .nth(1)
        .unwrap()
        .split("fn reconstruct_readiness")
        .next()
        .unwrap();
    assert!(!checker.contains("OriginProof"));
    assert!(!checker.contains("Discharge"));
    assert!(!checker.contains("EffectAudited"));
}

#[test]
fn ea4_a_016_zero_use_declaration_has_one_unused_record() {
    let session = session(ea3e_unused());
    assert_eq!(session.disposition_inventory.declaration_preimages.len(), 1);
    assert_eq!(session.disposition_inventory.unused_declarations.len(), 1);
}

#[test]
fn ea4_a_017_one_use_declaration_has_no_unused_record() {
    let session = session(ea3e_open(true));
    assert_eq!(session.disposition_inventory.declaration_preimages.len(), 1);
    assert_eq!(
        session.disposition_inventory.declaration_preimages[0]
            .uses
            .len(),
        1
    );
    assert!(session.disposition_inventory.unused_declarations.is_empty());
}

#[test]
fn ea4_a_018_one_declaration_two_occurrences_retain_two_uses() {
    assert_preimage(
        &[ExplicitBoundDeclarationId(0)],
        &[
            (ExplicitBoundUseId(0), ExplicitBoundDeclarationId(0)),
            (ExplicitBoundUseId(1), ExplicitBoundDeclarationId(0)),
        ],
        &[&[0, 1]],
    );
}

#[test]
fn ea4_a_019_two_declarations_three_uses_reconstruct_exact_mapping() {
    assert_preimage(
        &[ExplicitBoundDeclarationId(0), ExplicitBoundDeclarationId(1)],
        &[
            (ExplicitBoundUseId(0), ExplicitBoundDeclarationId(0)),
            (ExplicitBoundUseId(1), ExplicitBoundDeclarationId(1)),
            (ExplicitBoundUseId(2), ExplicitBoundDeclarationId(0)),
        ],
        &[&[0, 2], &[1]],
    );
}

#[test]
fn ea4_a_020_every_use_maps_to_exactly_one_declaration() {
    assert_eq!(
        reconstruct_declaration_preimages(
            &[ExplicitBoundDeclarationId(0), ExplicitBoundDeclarationId(1)],
            &[
                (ExplicitBoundUseId(0), ExplicitBoundDeclarationId(0)),
                (ExplicitBoundUseId(0), ExplicitBoundDeclarationId(1)),
            ],
            &mut Ea4aMeter::new(Ea4aBudgets::default()),
        ),
        Err(Ea4aError::DispositionInventoryMismatch)
    );
}

#[test]
fn ea4_a_021_missing_use_is_rejected() {
    let mut ready = ea3e_open(true);
    ready.bound_uses.records = Box::new([]);
    assert_eq!(
        validate_ea3e(&ready),
        Err(Ea4aError::Ea3eSourceAuthorityMismatch)
    );
}

#[test]
fn ea4_a_022_extra_use_is_rejected() {
    let mut ready = ea3e_open(true);
    let mut records = ready.bound_uses.records.to_vec();
    let mut extra = records[0].clone();
    extra.id = ExplicitBoundUseId(1);
    records.push(extra);
    ready.bound_uses.records = records.into_boxed_slice();
    assert_eq!(
        validate_ea3e(&ready),
        Err(Ea4aError::Ea3eSourceAuthorityMismatch)
    );
}

#[test]
fn ea4_a_023_duplicate_use_is_rejected() {
    let mut ready = ea3e_open(true);
    let mut records = ready.bound_uses.records.to_vec();
    records.push(records[0].clone());
    ready.bound_uses.records = records.into_boxed_slice();
    assert_eq!(
        validate_ea3e(&ready),
        Err(Ea4aError::Ea3eSourceAuthorityMismatch)
    );
}

#[test]
fn ea4_a_024_used_declaration_marked_unused_is_rejected() {
    let mut ready = ea3e_open(true);
    ready.unused_declarations = vec![ExplicitBoundDeclarationId(0)].into_boxed_slice();
    assert_eq!(
        validate_ea3e(&ready),
        Err(Ea4aError::Ea3eSourceAuthorityMismatch)
    );
}

#[test]
fn ea4_a_025_maximal_unknown_is_outside_explicit_use_domain() {
    let session = session(ea3e_open(false));
    assert!(session.ea3e.bound_uses.records.is_empty());
    assert!(!session.disposition_inventory.maximal_unknown.is_empty());
}

#[test]
fn ea4_a_026_declaration_alone_creates_no_use() {
    let session = session(ea3e_unused());
    assert_eq!(session.ea3e.bound_declarations.records.len(), 1);
    assert!(session.ea3e.bound_uses.records.is_empty());
    assert!(session.staged_policy_outcomes.records.is_empty());
}

#[test]
fn ea4_a_027_every_use_has_exactly_one_partition() {
    assert!(matches!(
        ea3e_complete().bound_use_decisions.records[0],
        EndpointAwareBoundUseDecision::ApplicableCompleteMatched { .. }
    ));
    assert!(matches!(
        ea3e_known().bound_use_decisions.records[0],
        EndpointAwareBoundUseDecision::ApplicableEquationDependent { .. }
    ));
    assert!(matches!(
        ea3e_open(true).bound_use_decisions.records[0],
        EndpointAwareBoundUseDecision::ApplicableOpenProtocol { .. }
    ));
    let fixture =
        super::super::finish_fixture(super::super::tests::inapplicable_fixture_transaction())
            .unwrap();
    assert!(matches!(
        fixture.authority.decisions.records[0],
        EndpointAwareBoundUseDecision::ProvenInapplicable { .. }
    ));
}

#[test]
fn ea4_a_028_complete_match_stages_closed_origin_policy() {
    assert!(matches!(
        session(ea3e_complete()).staged_policy_outcomes.records[0].outcome,
        Ea4PolicyOutcomeKind::UnsupportedOrigin {
            completed_profile_check_required: false,
            ..
        }
    ));
}

#[test]
fn ea4_a_029_candidate_use_retains_callable_control_requirements() {
    assert!(matches!(
        session(ea3e_known()).staged_policy_outcomes.records[0].outcome,
        Ea4PolicyOutcomeKind::UnsupportedOrigin {
            completed_profile_check_required: true,
            pending_core_bytes: Some(_),
            ..
        }
    ));
}

#[test]
fn ea4_a_030_open_use_stages_missing_admission_policy() {
    assert!(matches!(
        session(ea3e_open(true)).staged_policy_outcomes.records[0].outcome,
        Ea4PolicyOutcomeKind::AdmissionAuthorityUnavailable { .. }
    ));
}

#[test]
fn ea4_a_031_inapplicable_use_validates_exact_endpoint_proof() {
    let fixture =
        super::super::finish_fixture(super::super::tests::inapplicable_fixture_transaction())
            .unwrap();
    validate_inapplicability(
        &fixture.propagation,
        &fixture.authority.uses.records[0],
        &fixture.authority.inapplicable.records[0],
        &mut Ea4aMeter::new(Ea4aBudgets::default()),
    )
    .unwrap();
}

#[test]
fn ea4_a_032_wrong_endpoint_proof_fails() {
    let fixture =
        super::super::finish_fixture(super::super::tests::inapplicable_fixture_transaction())
            .unwrap();
    let mut record = fixture.authority.inapplicable.records[0].clone();
    record.proof_bytes = vec![0xff].into_boxed_slice();
    assert_eq!(
        validate_inapplicability(
            &fixture.propagation,
            &fixture.authority.uses.records[0],
            &record,
            &mut Ea4aMeter::new(Ea4aBudgets::default()),
        ),
        Err(Ea4aError::InapplicabilityProofMismatch)
    );
}

#[test]
fn ea4_a_033_unsupported_policy_does_not_abort_a() {
    assert_eq!(
        session(ea3e_open(true))
            .staged_policy_outcomes
            .records
            .len(),
        1
    );
}

#[test]
fn ea4_a_034_canonical_use_order_is_reconstruction_order_independent() {
    let left = session(ea3e_two_declarations_two_uses());
    let right = session(ea3e_two_declarations_two_uses());
    assert_eq!(left.staged_policy_outcomes, right.staged_policy_outcomes);
    assert!(
        left.staged_policy_outcomes
            .records
            .windows(2)
            .all(|pair| pair[0].canonical_bytes < pair[1].canonical_bytes)
    );
}

#[test]
fn ea4_a_035_two_failing_uses_retain_deterministic_policy_order_metadata() {
    let session = session(ea3e_two_declarations_two_uses());
    assert_eq!(session.staged_policy_outcomes.records.len(), 2);
    assert_ne!(
        session.staged_policy_outcomes.records[0].canonical_bytes,
        session.staged_policy_outcomes.records[1].canonical_bytes
    );
}

#[test]
fn ea4_a_036_all_unknown_ordered_dimensions_are_component_insensitive() {
    assert_eq!(
        classify_claim(&component_insensitive(Totality::ProvenTotal)),
        V1ClaimShape::ComponentInsensitiveV1Claim
    );
}

#[test]
fn ea4_a_037_nonmaximal_effect_dimension_is_component_sensitive() {
    let mut claim = component_insensitive(Totality::ProvenTotal);
    claim.effects = SemanticEffectExpr::Event(SemanticEffectIdentity::StandardOutputWrite);
    assert_eq!(
        classify_claim(&claim),
        V1ClaimShape::ExactOrPartiallyExactV1Claim
    );
}

#[test]
fn ea4_a_038_nonmaximal_failure_dimension_is_component_sensitive() {
    let mut claim = component_insensitive(Totality::ProvenTotal);
    claim.failure.ordered_failures = OrderedFailureExpr::Empty;
    assert_eq!(
        classify_claim(&claim),
        V1ClaimShape::ExactOrPartiallyExactV1Claim
    );
}

#[test]
fn ea4_a_039_nonmaximal_resource_dimension_is_component_sensitive() {
    let mut claim = component_insensitive(Totality::ProvenTotal);
    claim.resources =
        ResourceObservationExpr::Observe(ResourceObservation::VectorDestinationAllocationAttempt);
    assert_eq!(
        classify_claim(&claim),
        V1ClaimShape::ExactOrPartiallyExactV1Claim
    );
}

#[test]
fn ea4_a_040_totality_is_retained_independently() {
    for totality in [
        Totality::ProvenTotal,
        Totality::StatusPartial,
        Totality::GeneralRecursive,
        Totality::Unknown,
    ] {
        let session = session(ea3e_with_bound(&component_insensitive(totality)));
        assert_eq!(session.claim_classifications.records[0].totality, totality);
        assert_eq!(
            session.claim_classifications.records[0].shape,
            V1ClaimShape::ComponentInsensitiveV1Claim
        );
    }
}

#[test]
fn ea4_a_041_distinct_totality_bounds_retain_distinct_exact_claim_authority() {
    let total = session(ea3e_with_bound(&component_insensitive(
        Totality::ProvenTotal,
    )));
    let partial = session(ea3e_with_bound(&component_insensitive(
        Totality::StatusPartial,
    )));
    assert_ne!(
        total.claim_classifications.records[0].contract_bytes,
        partial.claim_classifications.records[0].contract_bytes
    );
    assert_ne!(
        total.claim_classifications.records[0].canonical_bytes,
        partial.claim_classifications.records[0].canonical_bytes
    );
}

#[test]
fn ea4_a_042_classification_does_not_alter_contract_bytes() {
    let session = session(ea3e_with_bound(&component_insensitive(Totality::Unknown)));
    assert_eq!(
        session.claim_classifications.records[0].contract_bytes,
        session.ea3e.bound_declarations.records[0].contract_bytes
    );
}

#[test]
fn ea4_a_043_fixture_proof_cannot_enter_production_session() {
    let fixture =
        super::super::finish_fixture(super::super::tests::inapplicable_fixture_transaction())
            .unwrap();
    let ready = Ea3eReadyOperationalProgram {
        propagation: fixture.propagation,
        bound_declarations: fixture.authority.declarations,
        bound_uses: fixture.authority.uses,
        bound_use_decisions: fixture.authority.decisions,
        applicable_pending_obligations: fixture.authority.pending,
        inapplicable_uses: fixture.authority.inapplicable,
        complete_matches: fixture.authority.complete_matches,
        unused_declarations: fixture.authority.unused_declarations,
        readiness: fixture.readiness,
    };
    assert!(matches!(
        prepare_ea4a(ready, Ea4aBudgets::default(), None),
        Err(Ea4aError::Ea3eSourceAuthorityMismatch)
    ));
}

#[test]
fn ea4_a_044_imported_bytes_do_not_become_external_truth() {
    let (producer, verifier) = policy_for_origin(OriginClass::ImportedVerifiedContract);
    assert_eq!(producer, ProducerReachability::UnreachableAsNewProducer);
    assert_eq!(
        verifier,
        OriginVerifierAvailability::UnsupportedPreservationIsNotTruth
    );
}

#[test]
fn ea4_a_045_certificate_label_without_payload_is_unsupported() {
    assert_eq!(
        policy_for_origin(OriginClass::VerifiedCertificate).1,
        OriginVerifierAvailability::UnsupportedNoCertificatePayloadOrChecker
    );
}

#[test]
fn ea4_a_046_explicit_admission_has_no_admission_policy() {
    assert_eq!(
        policy_for_origin(OriginClass::ExplicitAdmission).1,
        OriginVerifierAvailability::UnsupportedNoAdmissionPolicy
    );
}

#[test]
fn ea4_a_047_a_exposes_no_effect_audited_or_a_ready_typestate() {
    let source = include_str!("../finalization.rs");
    assert!(!source.contains("struct EffectAuditedMonoCatProgram"));
    assert!(!source.contains("struct Ea4aReadyOperationalProgram"));
    assert!(!source.contains("pub(crate) fn prepare_ea4a"));
}

#[test]
fn ea4_a_048_a_has_no_component_behavior_or_final_discharge_authority() {
    let source = include_str!("../finalization.rs");
    for forbidden in [
        "CompletedOperationalComponentIdentity",
        "CompletedOperationalBehaviorIdentity",
        "FinalDischargeRecord",
        "EffectAuditEvidenceManifestIdentity",
        "EffectAuditedProgramIdentity",
    ] {
        assert!(
            !source.contains(forbidden),
            "unexpected A authority: {forbidden}"
        );
    }
}

#[test]
fn ea4_a_049_no_pipeline_or_downstream_consumer_accepts_a_authority() {
    let pipeline = include_str!("../../../../../pipeline.rs");
    assert!(!pipeline.contains("EffectAuditFinalizationSession"));
    assert!(!pipeline.contains("prepare_ea4a"));
}

#[test]
fn ea4_a_050_dynamic_dictionary_lifecycle_remains_fail_closed() {
    let source = include_str!("../finalization.rs");
    assert!(!source.contains("DynamicDictionary"));
    assert!(!source.contains("dictionary_lifecycle"));
    assert!(!source.contains("UsageAudited"));
}

fn measured_session_for(resource: Ea4aResource) -> EffectAuditFinalizationSession {
    match resource {
        Ea4aResource::MaximalUnknownObservations => session(ea3e_open(false)),
        Ea4aResource::UnusedDeclarationRecords => session(ea3e_unused()),
        _ => session(ea3e_open(true)),
    }
}

#[test]
fn ea4_a_051_every_limit_passes_at_exact_charge_and_fails_one_below() {
    for resource in Ea4aResource::ALL {
        if matches!(
            resource,
            Ea4aResource::InapplicabilityProofWork | Ea4aResource::PrimitiveFactReconstructionWork
        ) {
            continue;
        }
        let measured = measured_session_for(resource);
        let charge = measured.usage.values[&resource];
        assert!(charge > 0, "fixture must exercise {resource:?}");
        let fixture = match resource {
            Ea4aResource::MaximalUnknownObservations => ea3e_open(false),
            Ea4aResource::UnusedDeclarationRecords => ea3e_unused(),
            _ => ea3e_open(true),
        };
        prepare_ea4a(
            fixture,
            Ea4aBudgets::default().with_limit(resource, charge),
            None,
        )
        .unwrap();
        let fixture = match resource {
            Ea4aResource::MaximalUnknownObservations => ea3e_open(false),
            Ea4aResource::UnusedDeclarationRecords => ea3e_unused(),
            _ => ea3e_open(true),
        };
        assert!(matches!(
            prepare_ea4a(
                fixture,
                Ea4aBudgets::default().with_limit(resource, charge - 1),
                None,
            ),
            Err(Ea4aError::BudgetExceeded { resource: found, .. }) if found == resource
        ));
    }

    let fixture =
        super::super::finish_fixture(super::super::tests::inapplicable_fixture_transaction())
            .unwrap();
    let mut exact = Ea4aMeter::new(
        Ea4aBudgets::default().with_limit(Ea4aResource::InapplicabilityProofWork, 1),
    );
    validate_inapplicability(
        &fixture.propagation,
        &fixture.authority.uses.records[0],
        &fixture.authority.inapplicable.records[0],
        &mut exact,
    )
    .unwrap();
    let mut below = Ea4aMeter::new(
        Ea4aBudgets::default().with_limit(Ea4aResource::InapplicabilityProofWork, 0),
    );
    assert!(matches!(
        validate_inapplicability(
            &fixture.propagation,
            &fixture.authority.uses.records[0],
            &fixture.authority.inapplicable.records[0],
            &mut below,
        ),
        Err(Ea4aError::BudgetExceeded {
            resource: Ea4aResource::InapplicabilityProofWork,
            ..
        })
    ));

    let ready = ea3e_identity();
    let ea1 = retained_bounds(&ready.propagation.base.source).ea1();
    check_primitive_claim(
        ea1,
        PrimitiveId::BoolAnd,
        2,
        &OperationalSummary::total_and_observation_free(),
        &mut Ea4aMeter::new(
            Ea4aBudgets::default().with_limit(Ea4aResource::PrimitiveFactReconstructionWork, 1),
        ),
        None,
    )
    .unwrap();
    assert!(matches!(
        check_primitive_claim(
            ea1,
            PrimitiveId::BoolAnd,
            2,
            &OperationalSummary::total_and_observation_free(),
            &mut Ea4aMeter::new(
                Ea4aBudgets::default().with_limit(Ea4aResource::PrimitiveFactReconstructionWork, 0),
            ),
            None,
        ),
        Err(Ea4aError::BudgetExceeded {
            resource: Ea4aResource::PrimitiveFactReconstructionWork,
            ..
        })
    ));
}

#[test]
fn ea4_a_052_every_injected_stage_publishes_no_private_result() {
    for stage in [
        Ea4aFailureStage::Ea3eInputValidation,
        Ea4aFailureStage::OriginRegistryConstruction,
        Ea4aFailureStage::ProducerCensusValidation,
        Ea4aFailureStage::DeclarationInventory,
        Ea4aFailureStage::UseInventory,
        Ea4aFailureStage::DeclarationUseRelation,
        Ea4aFailureStage::ClaimClassification,
        Ea4aFailureStage::FirstStagedOpenPolicy,
        Ea4aFailureStage::ReadinessReconstruction,
        Ea4aFailureStage::IndependentValidation,
        Ea4aFailureStage::PrivateFinalSealing,
    ] {
        assert!(matches!(
            prepare_ea4a(ea3e_open(true), Ea4aBudgets::default(), Some(stage)),
            Err(Ea4aError::InjectedFailure(found)) if found == stage
        ));
    }
    assert!(matches!(
        prepare_ea4a(
            ea3e_complete(),
            Ea4aBudgets::default(),
            Some(Ea4aFailureStage::FirstStagedClosedPolicy),
        ),
        Err(Ea4aError::InjectedFailure(
            Ea4aFailureStage::FirstStagedClosedPolicy
        ))
    ));
    let fixture =
        super::super::finish_fixture(super::super::tests::inapplicable_fixture_transaction())
            .unwrap();
    validate_inapplicability(
        &fixture.propagation,
        &fixture.authority.uses.records[0],
        &fixture.authority.inapplicable.records[0],
        &mut Ea4aMeter::new(Ea4aBudgets::default()),
    )
    .unwrap();
    assert_eq!(
        fail_after(
            Some(Ea4aFailureStage::FirstInapplicabilityValidation),
            Ea4aFailureStage::FirstInapplicabilityValidation,
        ),
        Err(Ea4aError::InjectedFailure(
            Ea4aFailureStage::FirstInapplicabilityValidation
        ))
    );
    let ready = ea3e_identity();
    let ea1 = retained_bounds(&ready.propagation.base.source).ea1();
    assert!(matches!(
        check_primitive_claim(
            ea1,
            PrimitiveId::BoolAnd,
            2,
            &OperationalSummary::total_and_observation_free(),
            &mut Ea4aMeter::new(Ea4aBudgets::default()),
            Some(Ea4aFailureStage::PrimitiveFactReconstruction),
        ),
        Err(Ea4aError::InjectedFailure(
            Ea4aFailureStage::PrimitiveFactReconstruction
        ))
    ));
}

#[test]
fn ea4_a_053_successful_construction_and_drop_fit_512_kib_stack() {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| drop(session(ea3e_known())))
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn ea4_a_054_late_failure_cleanup_fits_512_kib_stack() {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| {
            assert!(
                prepare_ea4a(
                    ea3e_known(),
                    Ea4aBudgets::default(),
                    Some(Ea4aFailureStage::PrivateFinalSealing),
                )
                .is_err()
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn ea4_a_055_ea3e_predecessor_authority_remains_accepted() {
    for ready in [
        ea3e_identity(),
        ea3e_open(true),
        ea3e_open(false),
        ea3e_known(),
        ea3e_complete(),
        ea3e_unused(),
    ] {
        validate_ea3e(&ready).unwrap();
    }
}
