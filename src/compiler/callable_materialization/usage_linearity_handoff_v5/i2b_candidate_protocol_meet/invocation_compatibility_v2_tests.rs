use super::*;

fn authenticated_b(
    module: &MonoCatModule,
    owner_ordinals: &[(DefId, u32)],
) -> (
    ShadowCallableUsageAuthorityV1,
    PrivateCandidateOriginReplayV1,
    PrivateOrdinaryOriginReplayV1,
    PrivateSubjectRequirementDerivationV1,
) {
    let sources = super::super::super::tests::sources(module, owner_ordinals);
    let (shadow, traversal, ordinary, subjects) =
        super::super::super::tests::derive_i2b_b(module, owner_ordinals);
    super::super::super::independently_reconstruct(module, &sources, &shadow).unwrap();
    (shadow, traversal, ordinary, subjects)
}

fn derive_c2(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
) -> PrivateCandidateProtocolMeetDerivationV1 {
    let observer = AuthorityObservationV1::disabled();
    let value = derive_candidate_protocol_meets_selected_observed(
        module, shadow, traversal, ordinary, subjects,
        EntryDerivationModeV1::Baseline, InvocationCompatibilityRule::V2, &observer,
    ).unwrap();
    independently_reconstruct_candidate_protocol_meets_selected_observed(
        module, shadow, traversal, ordinary, subjects, &value,
        EntryDerivationModeV1::Baseline, InvocationCompatibilityRule::V2, &observer,
    ).unwrap();
    value
}

#[test]
fn i2b_c_v2_same_candidate_two_real_origins_keep_exact_profile_and_first_representative() {
    let (module, owner, helper, _) =
        super::super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
    let (shadow, traversal, ordinary, subjects) = authenticated_b(&module, &[(owner, 1)]);
    let derived = derive_c2(&module, &shadow, &traversal, &ordinary, &subjects);
    let ProspectiveUseOutcomeV1::Closed { candidates, .. } =
        &derived.ordinary[0].outcome else { panic!("closed ordinary use") };
    let CandidateDefinitionMeetOutcomeV1::Requirement(candidate) =
        &candidates[0].outcome else { panic!("two-origin candidate must meet") };
    assert_eq!(candidate.contributors.len(), 2);
    let contributors = candidate.contributors.iter().map(|id| {
        subjects.requirements.iter().find(|r|
            r.identity.canonical_bytes() == id.canonical_bytes()).unwrap()
    }).collect::<Vec<_>>();
    assert_eq!(contributors[0].parameter_profile, contributors[1].parameter_profile);
    assert_eq!(candidate.fields.parameter_profile, contributors[0].parameter_profile);
    let own_k = checked_invocation_compatibility_observed(
        &module, &shadow, &shadow.owners[&helper],
        &contributors[0].parameter_profile, &AuthorityObservationV1::disabled(),
    ).unwrap();
    assert_eq!(candidate.fields.compatibility.as_deref(), Some(own_k.as_ref()));
    // Two origins of one helper have identical profiles. Obtain a genuinely
    // different compatible profile from a separately authenticated source;
    // never pretend an identical-value copy is observable corruption.
    let (foreign_module, foreign_owner, foreign_helper, _) = super::super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
    let (foreign_shadow, _, _, _) = authenticated_b(&foreign_module, &[(foreign_owner, 999)]);
    let foreign_profile = &foreign_shadow.definition_usage.iter().find(|value| value.definition == foreign_helper).unwrap().parameter_profile;
    let foreign_k = checked_invocation_compatibility_observed(&foreign_module, &foreign_shadow, &foreign_shadow.owners[&foreign_helper], foreign_profile, &AuthorityObservationV1::disabled()).unwrap();
    assert_eq!(foreign_k, own_k);
    assert_ne!(foreign_profile, &candidate.fields.parameter_profile);
    let mut forged = candidate.clone();
    forged.fields.parameter_profile = foreign_profile.clone();
    let mut session = I1Session::new(I1Limits::default());
    forged.identity = StableCandidateDefinitionRequirementIdentityV1::mint(&mut session, canonical_candidate_requirement_payload(&forged).unwrap()).unwrap();
    forged.canonical_bytes = forged.identity.canonical_bytes().into();
    let mut budget = I2bCandidateMeetBudget::selected(I2bCandidateMeetLimits::default(), InvocationCompatibilityRule::V2, &module, &shadow);
    validate_subject_satisfaction(&forged.fields, &contributors, &mut budget).unwrap();
    assert_eq!(validate_subject_exactness(&forged.fields, &contributors, &mut budget), Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch));

}

#[test]
fn i2b_c_v2_two_real_owners_meet_by_k_but_retain_attributed_first_profile() {
    let (module, owner, [a, z]) =
        super::super::super::tests::opposite_candidate_order_fixture();
    let ordinals = [(a, 2), (z, 1), (owner, 3)];
    let (shadow, traversal, ordinary, subjects) = authenticated_b(&module, &ordinals);
    let derived = derive_c2(&module, &shadow, &traversal, &ordinary, &subjects);
    let ProspectiveUseOutcomeV1::Closed { candidates, outcome, .. } =
        &derived.traversal[0].outcome else { panic!("closed traversal use") };
    assert_eq!(candidates.len(), 2);
    let requirements = candidates.iter().map(|arm| match &arm.outcome {
        CandidateDefinitionMeetOutcomeV1::Requirement(r) => r,
        _ => panic!("each real candidate must meet"),
    }).collect::<Vec<_>>();
    assert_ne!(requirements[0].fields.parameter_profile,
               requirements[1].fields.parameter_profile);
    assert_eq!(requirements[0].fields.compatibility,
               requirements[1].fields.compatibility);
    let ClosedProtocolUseMeetOutcomeV1::Requirement(protocol) = outcome
        else { panic!("distinct attributed owners with equal K must meet") };
    assert_eq!(protocol.fields.parameter_profile,
               requirements[0].fields.parameter_profile);
    assert_eq!(protocol.fields.compatibility,
               requirements[0].fields.compatibility);

    // The selector is independent of Baseline/EntryV1. Baseline V1 retains
    // the old attributed-profile mismatch on this exact same source set.
    let legacy = derive_candidate_protocol_meets_selected_observed(
        &module, &shadow, &traversal, &ordinary, &subjects,
        EntryDerivationModeV1::Baseline, InvocationCompatibilityRule::V1,
        &AuthorityObservationV1::disabled(),
    ).unwrap();
    assert_ne!(legacy.root.canonical_bytes(), derived.root.canonical_bytes());
    let ProspectiveUseOutcomeV1::Closed {
        outcome: ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(negative), ..
    } = &legacy.traversal[0].outcome else { panic!("V1 should retain owner-sensitive profile") };
    assert!(negative.mismatch_facts.iter().any(|f|
        f.field == MeetMismatchFieldV1::LogicalParameterProfile));
}

#[test]
fn i2b_c_v2_genuine_foreign_representative_satisfies_k_but_fails_exactness() {
    let (module, owner, [a, z]) =
        super::super::super::tests::opposite_candidate_order_fixture();
    let ordinals = [(a, 2), (z, 1), (owner, 3)];
    let (shadow, traversal, ordinary, subjects) = authenticated_b(&module, &ordinals);
    let derived = derive_c2(&module, &shadow, &traversal, &ordinary, &subjects);
    let ProspectiveUseOutcomeV1::Closed { candidates, outcome, .. } =
        &derived.traversal[0].outcome else { panic!("closed traversal use") };
    let a_owner = &shadow.owners[&a];
    let a_candidate = candidates.iter().find_map(|arm| match &arm.outcome {
        CandidateDefinitionMeetOutcomeV1::Requirement(r)
            if r.subject.candidate_owner.canonical_bytes() == a_owner.canonical_bytes()
            => Some(r),
        _ => None,
    }).unwrap();
    let z_profile = subjects.requirements[
        requirement_indices_for_owner(&subjects, &shadow.owners[&z])[0]
    ].parameter_profile.clone();
    let z_k = checked_invocation_compatibility_observed(
        &module, &shadow, &shadow.owners[&z], &z_profile,
        &AuthorityObservationV1::disabled(),
    ).unwrap();
    assert_ne!(a_candidate.fields.parameter_profile, z_profile);
    assert_eq!(a_candidate.fields.compatibility.as_deref(), Some(z_k.as_ref()));

    // The contributors remain untouched and each is checked against its
    // OWN source owner. Only the stored representative is substituted.
    let a_contributors = a_candidate.contributors.iter().map(|id| {
        subjects.requirements.iter().find(|r|
            r.identity.canonical_bytes() == id.canonical_bytes()).unwrap()
    }).collect::<Vec<_>>();
    let mut forged = a_candidate.fields.clone();
    forged.parameter_profile = z_profile;
    let mut budget = I2bCandidateMeetBudget::selected(
        I2bCandidateMeetLimits::default(), InvocationCompatibilityRule::V2,
        &module, &shadow,
    );
    validate_subject_satisfaction(&forged, &a_contributors, &mut budget).unwrap();
    assert_eq!(
        validate_subject_exactness(&forged, &a_contributors, &mut budget),
        Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch),
    );

    let ClosedProtocolUseMeetOutcomeV1::Requirement(protocol) = outcome
        else { panic!("protocol meet") };
    let candidates = candidates.iter().map(|arm| match &arm.outcome {
        CandidateDefinitionMeetOutcomeV1::Requirement(r) => r,
        _ => unreachable!(),
    }).collect::<Vec<_>>();
    assert_eq!(protocol.fields.parameter_profile,
               candidates[0].fields.parameter_profile);
    let mut forged_protocol = protocol.fields.clone();
    forged_protocol.parameter_profile = candidates[1].fields.parameter_profile.clone();
    assert_ne!(forged_protocol.parameter_profile, protocol.fields.parameter_profile);
    let mut budget = I2bCandidateMeetBudget::selected(
        I2bCandidateMeetLimits::default(), InvocationCompatibilityRule::V2,
        &module, &shadow,
    );
    validate_candidate_satisfaction(&forged_protocol, &candidates, &mut budget).unwrap();
    assert_eq!(
        validate_candidate_exactness(&forged_protocol, &candidates, &mut budget),
        Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch),
    );
}

#[test]
fn i2b_c_v2_other_field_negative_retains_field_and_rejects_reminted_rule_corruption() {
    let (module, owner, _, _) =
        super::super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
    let (shadow, traversal, ordinary, mut subjects) =
        authenticated_b(&module, &[(owner, 1)]);
    let OriginAwareCandidateKnowledgeV1::Closed { arms } =
        &ordinary.invocations[0].candidates else { panic!("closed") };
    let indices = requirement_indices_for_arm(&subjects, &arms[0].identity);
    assert_eq!(indices.len(), 2);
    rewrite_requirement(&mut subjects, indices[1], |r| {
        r.capture_lifetime = match r.capture_lifetime {
            CaptureLifetimeClass::Static => CaptureLifetimeClass::CapturedEnvironment,
            _ => CaptureLifetimeClass::Static,
        };
    });
    // This is a C predecessor-record fixture only; a full P admission test
    // must use source-derived B, not this controlled B-field rewrite.
    let derived = derive_c2(&module, &shadow, &traversal, &ordinary, &subjects);
    let ProspectiveUseOutcomeV1::Closed { candidates, .. } =
        &derived.ordinary[0].outcome else { panic!("closed") };
    let CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(negative) =
        &candidates[0].outcome else { panic!("capture mismatch") };
    assert_eq!(negative.mismatch_facts.len(), 1);
    assert_eq!(negative.mismatch_facts[0].field,
               MeetMismatchFieldV1::CaptureLifetime);
    assert!(negative.mismatch_facts[0].observations.iter().all(|o|
        o.rule == InvocationCompatibilityRule::V2 && o.compatibility.is_none()));

    let mut corrupt = negative.clone();
    for observation in corrupt.mismatch_facts[0].observations.iter_mut() { observation.rule = InvocationCompatibilityRule::V1; }
    remint_mismatch_fact(&mut corrupt.mismatch_facts[0]);
    remint_candidate_no_common(&mut corrupt);
    let mut budget = I2bCandidateMeetBudget::selected(
        I2bCandidateMeetLimits::default(), InvocationCompatibilityRule::V2,
        &module, &shadow,
    );
    assert_eq!(
        validate_candidate_no_common_exactness(
            &corrupt, &candidates[0], &subjects, &mut budget,
        ),
        Err(I2bCandidateMeetError::MismatchFactReconstructionMismatch),
    );
}


#[test]
fn i2b_c_v2_source_parameter_boundaries_and_negative_evidence_are_exact() {
    let (mut module, owner, [a, z]) = super::super::super::tests::opposite_candidate_order_fixture();
    // Same complete semantic input, two legal source conventions: one product
    // parameter versus two parameters. Re-run the actual I1/B producers.
    let local = module.callable_signatures.by_definition[a].unwrap();
    let input = module.callable_signatures.semantic(local).unwrap().domain;
    let left = module.callable_signatures.objects.push(SemanticObject::I64);
    let right = module.callable_signatures.objects.push(SemanticObject::Bool);
    module.callable_signatures.objects[input] = SemanticObject::Product(smallvec::smallvec![left, right]);
    module.definitions[z].user_parameter_count = 2;
    module.callable_topology = Some(crate::compiler::callable_materialization::build_topology(&module).unwrap());
    let (shadow, traversal, ordinary, subjects) = authenticated_b(&module, &[(a,2),(z,1),(owner,3)]);
    let derived = derive_c2(&module, &shadow, &traversal, &ordinary, &subjects);
    let ProspectiveUseOutcomeV1::Closed { candidates, outcome: ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(negative), relation, declaration } = &derived.traversal[0].outcome else { panic!("different source parameter boundaries must reject"); };
    assert_eq!(candidates.len(), 2);
    assert_eq!(negative.mismatch_facts.len(), 1);
    let fact = &negative.mismatch_facts[0];
    assert_eq!(fact.field, MeetMismatchFieldV1::LogicalParameterProfile);
    assert_eq!(fact.observations.len(), 2);
    assert_ne!(fact.observations[0].compatibility, fact.observations[1].compatibility);
    assert_ne!(fact.observations[0].observed_value, fact.observations[1].observed_value);
    for observation in fact.observations.iter() {
        assert_eq!(observation.rule, InvocationCompatibilityRule::V2);
        let contributor = candidates.iter().find_map(|arm| match &arm.outcome {
            CandidateDefinitionMeetOutcomeV1::Requirement(value) if value.identity.canonical_bytes() == observation.participant.as_ref() => Some(value),
            _ => None,
        }).unwrap();
        assert_eq!(observation.observed_value.as_ref(), contributor.fields.parameter_profile.identity.canonical_bytes());
        assert_eq!(observation.compatibility, contributor.fields.compatibility);
    }
    let PrivateCallableProtocolUseRelationV1::Closed { use_site, semantic_protocol, .. } = relation else { unreachable!() };
    for attack in 0..8 {
        let mut forged = negative.clone();
        match attack {
            0 => forged.mismatch_facts[0].observations[0].compatibility.as_mut().unwrap()[0] ^= 1,
            1 => forged.mismatch_facts[0].observations[0].observed_value[0] ^= 1,
            2 => forged.mismatch_facts[0].stage = MeetMismatchStageV1::CandidateDefinitionMeet,
            3 => forged.mismatch_facts[0].observations[0].participant[0] ^= 1,
            4 => { for value in forged.mismatch_facts[0].observations.iter_mut() { value.rule = InvocationCompatibilityRule::V1; value.compatibility = None; } },
            5 => { let extra = forged.mismatch_facts[0].clone(); let mut facts = forged.mismatch_facts.to_vec(); facts.push(extra); forged.mismatch_facts = facts.into(); },
            6 => { forged.mismatch_facts = Box::new([]); },
            7 => { let key = forged.mismatch_facts[0].observations[1].compatibility.clone(); forged.mismatch_facts[0].observations[0].compatibility = key; },
            _ => unreachable!(),
        }
        for fact in forged.mismatch_facts.iter_mut() { remint_mismatch_fact(fact); }
        remint_closed_no_common(&mut forged);
        let mut budget = I2bCandidateMeetBudget::selected(I2bCandidateMeetLimits::default(), InvocationCompatibilityRule::V2, &module, &shadow);
        assert!(validate_closed_use_no_common_exactness(&forged, use_site, &declaration.declaration, semantic_protocol, candidates, &mut budget).is_err(), "reminted attack {attack}");
    }
    let mut missing = negative.mismatch_facts[0].clone();
    missing.observations[0].compatibility = None;
    assert!(canonical_mismatch_fact_payload(missing.stage, missing.field, &missing.observations).is_err());
    // Malformed/foreign own-profile inputs never acquire a compatible K.
    let own = shadow.definition_usage.iter().find(|value| value.definition == z).unwrap();
    for attack in 0..4 {
        let mut bad = own.parameter_profile.clone();
        match attack {
            0 => bad.logical_parameters[0].ordinal += 1,
            1 => bad.logical_parameters[0].mode = SemanticParameterUsageMode::Consumed,
            2 => bad.logical_parameters.swap(0,1),
            3 => bad.logical_parameters[0].semantic_object = bad.logical_parameters[1].semantic_object.clone(),
            _ => unreachable!(),
        }
        assert!(checked_invocation_compatibility_observed(&module, &shadow, &shadow.owners[&z], &bad, &AuthorityObservationV1::disabled()).is_err());
    }
}

#[test]
fn i2b_c_v2_distinct_owner_other_field_mismatch_has_no_attribution_mismatch() {
    let (module, owner, [a,z]) = super::super::super::tests::opposite_candidate_order_fixture();
    let (shadow, traversal, ordinary, mut subjects) = authenticated_b(&module, &[(a,2),(z,1),(owner,3)]);
    for index in requirement_indices_for_owner(&subjects, &shadow.owners[&z]) {
        rewrite_requirement(&mut subjects, index, |value| value.environment = EnvironmentConsumption::Consumed);
    }
    // Controlled C predecessor-field test. The genuine owning positive uses
    // unmodified B; this control supplies an actual independent meet mismatch.
    let derived = derive_c2(&module,&shadow,&traversal,&ordinary,&subjects);
    let ProspectiveUseOutcomeV1::Closed { outcome: ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(negative), .. } = &derived.traversal[0].outcome else { panic!("environment mismatch"); };
    assert_eq!(negative.mismatch_facts.iter().map(|value| value.field).collect::<Vec<_>>(), [MeetMismatchFieldV1::EnvironmentConsumption]);
}

#[test]
fn i2b_c_v2_rule_switch_and_owner_only_negative_cannot_be_reminted_as_v2() {
    let (module, owner, [a,z]) = super::super::super::tests::opposite_candidate_order_fixture();
    let (shadow, traversal, ordinary, subjects) = authenticated_b(&module, &[(a,2),(z,1),(owner,3)]);
    let observer = AuthorityObservationV1::disabled();
    let v2 = derive_c2(&module,&shadow,&traversal,&ordinary,&subjects);
    assert!(independently_reconstruct_candidate_protocol_meets_selected_observed(&module,&shadow,&traversal,&ordinary,&subjects,&v2,EntryDerivationModeV1::Baseline,InvocationCompatibilityRule::V1,&observer).is_err());
    let legacy = derive_candidate_protocol_meets(&module,&shadow,&traversal,&ordinary,&subjects).unwrap();
    let ProspectiveUseOutcomeV1::Closed { outcome: ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(old), .. } = &legacy.traversal[0].outcome else { panic!("historical owner mismatch"); };
    let ProspectiveUseOutcomeV1::Closed { candidates, relation, declaration, .. } = &v2.traversal[0].outcome else { unreachable!() };
    let mut forged = old.clone();
    forged.candidate_outcomes = candidates.clone();
    let observations = candidates.iter().map(|arm| {
        let CandidateDefinitionMeetOutcomeV1::Requirement(value) = &arm.outcome else { unreachable!() };
        MeetMismatchObservationV1 { rule: InvocationCompatibilityRule::V2, compatibility: value.fields.compatibility.clone(), participant: value.identity.canonical_bytes().into(), observed_value: value.fields.parameter_profile.identity.canonical_bytes().into(), lifted_candidate: None }
    }).collect::<Vec<_>>();
    forged.mismatch_facts[0].observations = observations.into();
    remint_mismatch_fact(&mut forged.mismatch_facts[0]);
    remint_closed_no_common(&mut forged);
    let PrivateCallableProtocolUseRelationV1::Closed { use_site, semantic_protocol, .. } = relation else { unreachable!() };
    let mut budget = I2bCandidateMeetBudget::selected(I2bCandidateMeetLimits::default(),InvocationCompatibilityRule::V2,&module,&shadow);
    assert!(validate_closed_use_no_common_exactness(&forged,use_site,&declaration.declaration,semantic_protocol,candidates,&mut budget).is_err());
}


#[test]
fn i2b_c_v2_projection_guards_and_selected_work_limits_are_precharged() {
    use std::cell::Cell;
    use std::rc::Rc;
    let (module, owner, [a,z]) = super::super::super::tests::opposite_candidate_order_fixture();
    let (shadow,traversal,ordinary,subjects) = authenticated_b(&module,&[(a,2),(z,1),(owner,3)]);
    let value = derive_c2(&module,&shadow,&traversal,&ordinary,&subjects);
    for lane in 0..2 {
        for under in [false,true] {
            let mut limits=I2bCandidateMeetLimits::default();
            if lane==0 { limits.field_disposition_work=value.readiness.field_disposition_work-usize::from(under); }
            else { limits.canonical_bytes=value.readiness.canonical_bytes-usize::from(under); }
            let result=derive_with_order_selected_observed(&module,&shadow,&traversal,&ordinary,&subjects,limits,TraversalOrder::Forward,true,EntryDerivationModeV1::Baseline,InvocationCompatibilityRule::V2,&AuthorityObservationV1::disabled());
            assert_eq!(result.is_ok(), !under, "lane {lane} under {under}");
        }
    }
    // Target the first K byte write after its real encoding boundary. Earlier
    // owner/profile checks must have run, and no completed K can be returned.
    let reached=Rc::new(Cell::new(false));
    let complete=Rc::new(Cell::new(false));
    let armed=Rc::new(Cell::new(false));
    let r=reached.clone(); let c=complete.clone(); let a1=armed.clone(); let a2=armed.clone();
    let observer=AuthorityObservationV1::new(move |work,amount| {
        if a1.get() && work==AuthorityWorkV1::CanonicalByteWrite && amount>0 {
            return Err(authority_observation::AuthorityObservationFailureV1::Limit{resource:"C V2 K first write",limit:amount-1});
        }
        Ok(())
    }).with_operation_boundary(move |name,done| {
        if name=="C V2 compatibility encode" { if done { c.set(true); } else {r.set(true);a2.set(true);} }
    });
    let profile=&shadow.definition_usage.iter().find(|value|value.definition==a).unwrap().parameter_profile;
    assert!(checked_invocation_compatibility_observed(&module,&shadow,&shadow.owners[&a],profile,&observer).is_err());
    assert!(reached.get()); assert!(!complete.get());
    // Authoritative and independently reconstructed products must both be
    // denied at exactly one less than their actual byte-write work.
    for reconstruction in [false,true] {
        let total=Rc::new(Cell::new(0usize));let sink=total.clone();
        let observer=AuthorityObservationV1::new(move |work,amount| { if work==AuthorityWorkV1::CanonicalByteWrite {sink.set(sink.get().checked_add(amount).unwrap());} Ok(()) });
        let run=|observer:&AuthorityObservationV1| {
            if reconstruction {
                independently_reconstruct_candidate_protocol_meets_selected_observed(&module,&shadow,&traversal,&ordinary,&subjects,&value,EntryDerivationModeV1::Baseline,InvocationCompatibilityRule::V2,observer)
            } else {
                derive_candidate_protocol_meets_selected_observed(&module,&shadow,&traversal,&ordinary,&subjects,EntryDerivationModeV1::Baseline,InvocationCompatibilityRule::V2,observer).map(|_|())
            }
        };
        run(&observer).unwrap(); assert!(total.get()>0);
        for under in [false,true] {
            let limit=total.get()-usize::from(under); let used=Rc::new(Cell::new(0usize));let sink=used.clone();
            let observer=AuthorityObservationV1::new(move |work,amount| {
                if work==AuthorityWorkV1::CanonicalByteWrite {
                    let next=sink.get().checked_add(amount).unwrap();
                    if next>limit {return Err(authority_observation::AuthorityObservationFailureV1::Limit{resource:"C V2 bytes",limit});}
                    sink.set(next);
                } Ok(())
            });
            assert_eq!(run(&observer).is_ok(),!under,"reverse {reconstruction} under {under}");
        }
    }
}

