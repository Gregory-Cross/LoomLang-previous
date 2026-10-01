// Test-local reference sizes enumerate OWNED buffers; they do not ask the
// production census or emitted event totals what the expected charge is.
use super::*;
use std::cell::Cell;
use std::rc::Rc;

fn add(values: impl IntoIterator<Item = usize>) -> usize {
    values
        .into_iter()
        .try_fold(0usize, |a, b| a.checked_add(b))
        .unwrap()
}
fn profile_bytes(p: &SemanticParameterUsageProfileV1) -> usize {
    add(std::iter::once(p.identity.canonical_bytes().len())
        .chain(std::iter::once(
            p.application_convention.canonical_bytes().len(),
        ))
        .chain(
            p.logical_parameters
                .iter()
                .map(|r| r.semantic_object.canonical_bytes().len()),
        ))
}
fn fields_bytes(f: &MeetFieldsV1) -> usize {
    add([
        profile_bytes(&f.parameter_profile),
        f.compatibility.as_ref().map_or(0, |k| k.len()),
        f.result_identity.canonical_bytes().len(),
    ])
}
fn facts_bytes(facts: &[CanonicalMeetMismatchFactV1]) -> usize {
    add(facts.iter().map(|fact| {
        add(
            std::iter::once(fact.identity.canonical_bytes().len()).chain(
                fact.observations.iter().map(|o| {
                    add([
                        o.participant.len(),
                        o.observed_value.len(),
                        o.compatibility.as_ref().map_or(0, |k| k.len()),
                        o.lifted_candidate.as_ref().map_or(0, |(_, arm, outcome)| {
                            add([arm.canonical_bytes().len(), outcome.len()])
                        }),
                    ])
                }),
            ),
        )
    }))
}
fn subject_bytes(s: &CandidateDefinitionSubjectV1) -> usize {
    add([
        s.candidate_owner.canonical_bytes().len(),
        s.flow_occurrence.canonical_bytes().len(),
        s.candidate_arm.canonical_bytes().len(),
        s.identity.canonical_bytes().len(),
        add(s.contributors.iter().map(|x| x.canonical_bytes().len())),
    ])
}
fn candidate_bytes(o: &CandidateDefinitionMeetOutcomeV1) -> usize {
    match o {
        CandidateDefinitionMeetOutcomeV1::Requirement(r) => add([
            subject_bytes(&r.subject),
            r.use_declaration.canonical_bytes().len(),
            r.semantic_protocol.canonical_bytes().len(),
            r.producer.canonical_bytes().len(),
            fields_bytes(&r.fields),
            r.canonical_bytes.len(),
            r.identity.canonical_bytes().len(),
            add(r.contributors.iter().map(|x| x.canonical_bytes().len())),
            add(r
                .candidate_origin_declarations
                .iter()
                .map(|x| x.canonical_bytes().len())),
        ]),
        CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(r) => add([
            subject_bytes(&r.subject),
            r.use_declaration.canonical_bytes().len(),
            r.semantic_protocol.canonical_bytes().len(),
            r.producer.canonical_bytes().len(),
            facts_bytes(&r.mismatch_facts),
            r.canonical_bytes.len(),
            r.identity.canonical_bytes().len(),
            add(r.contributors.iter().map(|x| x.canonical_bytes().len())),
            add(r
                .candidate_origin_declarations
                .iter()
                .map(|x| x.canonical_bytes().len())),
        ]),
    }
}
fn arms_bytes(arms: &[CandidateArmOutcomeV1]) -> usize {
    add(arms.iter().map(|arm| {
        add([
            arm.arm.canonical_bytes().len(),
            arm.candidate.canonical_bytes().len(),
            candidate_bytes(&arm.outcome),
        ])
    }))
}
fn relation_bytes(r: &PrivateCallableProtocolUseRelationV1) -> usize {
    match r {
        PrivateCallableProtocolUseRelationV1::Closed {
            use_site,
            declaration,
            semantic_protocol,
            identity,
            ..
        } => add([
            use_site.canonical_bytes().len(),
            declaration.canonical_bytes().len(),
            semantic_protocol.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
        PrivateCallableProtocolUseRelationV1::OpenUnresolved {
            use_site,
            semantic_protocol,
            identity,
            ..
        } => add([
            use_site.canonical_bytes().len(),
            semantic_protocol.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
    }
}
fn closed_bytes(o: &ClosedProtocolUseMeetOutcomeV1) -> usize {
    match o {
        ClosedProtocolUseMeetOutcomeV1::Requirement(r) => add([
            r.use_site.canonical_bytes().len(),
            r.use_declaration.canonical_bytes().len(),
            r.semantic_protocol.canonical_bytes().len(),
            r.producer.canonical_bytes().len(),
            fields_bytes(&r.fields),
            r.canonical_bytes.len(),
            r.identity.canonical_bytes().len(),
            add(r
                .candidate_requirements
                .iter()
                .map(|x| x.canonical_bytes().len())),
        ]),
        ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(r) => add([
            r.use_site.canonical_bytes().len(),
            r.use_declaration.canonical_bytes().len(),
            r.semantic_protocol.canonical_bytes().len(),
            arms_bytes(&r.candidate_outcomes),
            facts_bytes(&r.mismatch_facts),
            r.canonical_bytes.len(),
            r.identity.canonical_bytes().len(),
        ]),
    }
}
fn prospective_bytes(o: &ProspectiveUseOutcomeV1) -> usize {
    match o {
        ProspectiveUseOutcomeV1::Closed {
            declaration,
            relation,
            candidates,
            outcome,
        } => add([
            declaration.producer.canonical_bytes().len(),
            declaration.declaration.canonical_bytes().len(),
            relation_bytes(relation),
            arms_bytes(candidates),
            closed_bytes(outcome),
        ]),
        ProspectiveUseOutcomeV1::Open { relation, outcome } => add([
            relation_bytes(relation),
            outcome.use_site.canonical_bytes().len(),
            outcome.relation.canonical_bytes().len(),
            outcome.semantic_protocol.canonical_bytes().len(),
            outcome.identity.canonical_bytes().len(),
        ]),
    }
}
fn derivation_bytes(d: &PrivateCandidateProtocolMeetDerivationV1) -> usize {
    add([
        d.subject_requirement_root.canonical_bytes().len(),
        d.root.canonical_bytes().len(),
        add(d.ordinary.iter().map(|r| {
            add([
                r.site.owner.canonical_bytes().len(),
                r.site.identity.canonical_bytes().len(),
                prospective_bytes(&r.outcome),
                r.identity.canonical_bytes().len(),
            ])
        })),
        add(d.traversal.iter().map(|r| {
            add([
                r.site.owner.canonical_bytes().len(),
                r.site.identity.canonical_bytes().len(),
                prospective_bytes(&r.outcome),
                r.identity.canonical_bytes().len(),
            ])
        })),
    ])
}

#[derive(Default)]
struct Window {
    starts: Cell<usize>,
    active: Cell<bool>,
    completed: Cell<bool>,
    reads: Cell<usize>,
    writes: Cell<usize>,
}
// occurrence selects a repeated per-contributor boundary. Successful complete
// execution must emit exactly the independently specified read/write units.
// A one-short allowance must interrupt AFTER entering that boundary and BEFORE
// its completion, regardless of total observer traffic elsewhere.
fn expect_window<T>(
    label: &'static str,
    occurrence: usize,
    reads: usize,
    writes: usize,
    semantic_ok: bool,
    run: impl Fn(&AuthorityObservationV1) -> Result<T, I2bCandidateMeetError>,
) {
    let mut cases = vec![(None, false)];
    for (work, expected) in [
        (AuthorityWorkV1::CanonicalByteRead, reads),
        (AuthorityWorkV1::CanonicalByteWrite, writes),
    ] {
        if expected > 0 {
            cases.push((Some((work, expected)), false));
            cases.push((Some((work, expected - 1)), true));
        }
    }
    for (allowance, should_deny) in cases {
        let state = Rc::new(Window::default());
        let charge_state = state.clone();
        let marker_state = state.clone();
        let observer = AuthorityObservationV1::new(move |work, amount| {
            if charge_state.active.get() {
                let slot = match work {
                    AuthorityWorkV1::CanonicalByteRead => Some(&charge_state.reads),
                    AuthorityWorkV1::CanonicalByteWrite => Some(&charge_state.writes),
                    _ => None,
                };
                if let Some(slot) = slot {
                    let next = slot.get().checked_add(amount).unwrap();
                    if let Some((target, limit)) = allowance {
                        if work == target && next > limit {
                            return Err(
                                authority_observation::AuthorityObservationFailureV1::Limit {
                                    resource: "C V2 named operation",
                                    limit,
                                },
                            );
                        }
                    }
                    slot.set(next);
                }
            }
            Ok(())
        })
        .with_operation_boundary(move |name, done| {
            if name != label || marker_state.completed.get() {
                return;
            }
            if !done {
                let started = marker_state.starts.get();
                marker_state.starts.set(started + 1);
                if started == occurrence {
                    marker_state.active.set(true);
                }
            } else if marker_state.active.get() {
                marker_state.active.set(false);
                marker_state.completed.set(true);
            }
        });
        let result = run(&observer);
        assert!(state.starts.get() > occurrence, "missing {label}");
        if should_deny {
            assert!(
                matches!(
                    result,
                    Err(I2bCandidateMeetError::Identity(
                        I1Error::ObservationInterrupted
                    ))
                ) && !state.completed.get(),
                "must stop inside {label} with the observed resource interruption",
            );
            assert!(matches!(
                observer.failure(),
                Some(authority_observation::AuthorityObservationFailureV1::Limit { .. })
            ));
        } else {
            assert_eq!(result.is_ok(), semantic_ok, "semantic result at {label}");
            assert!(state.completed.get(), "unfinished {label}");
            assert_eq!(
                (state.reads.get(), state.writes.get()),
                (reads, writes),
                "{label}"
            );
            assert!(observer.failure().is_none());
        }
    }
}

// The first case is the unlimited pass. Expected amounts come from owned
// buffers above, not from that pass's emitted events.

#[test]
fn i2b_c_v2_accounting_environment_negative_charges_duplicate_participant_equality() {
    let (module, owner, [a, z]) = super::super::super::tests::opposite_candidate_order_fixture();
    let ordinals = [(a, 2), (z, 1), (owner, 3)];
    let sources = super::super::super::tests::sources(&module, &ordinals);
    let (shadow, traversal, ordinary, mut subjects) =
        super::super::super::tests::derive_i2b_b(&module, &ordinals);
    super::super::super::independently_reconstruct(&module, &sources, &shadow).unwrap();
    for index in requirement_indices_for_owner(&subjects, &shadow.owners[&z]) {
        rewrite_requirement(&mut subjects, index, |r| {
            r.environment = EnvironmentConsumption::Consumed
        });
    }
    let observer = AuthorityObservationV1::disabled();
    let derived = derive_candidate_protocol_meets_selected_observed(
        &module,
        &shadow,
        &traversal,
        &ordinary,
        &subjects,
        EntryDerivationModeV1::Baseline,
        InvocationCompatibilityRule::V2,
        &observer,
    )
    .unwrap();
    let ProspectiveUseOutcomeV1::Closed {
        outcome: ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(negative),
        ..
    } = &derived.traversal[0].outcome
    else {
        panic!("environment negative")
    };
    assert_eq!(negative.mismatch_facts.len(), 1);
    let fact = &negative.mismatch_facts[0];
    assert_eq!(fact.field, MeetMismatchFieldV1::EnvironmentConsumption);
    assert_eq!(fact.observations.len(), 2);
    assert!(
        fact.observations
            .iter()
            .all(|o| o.rule == InvocationCompatibilityRule::V2 && o.compatibility.is_none())
    );
    assert!(facts_bytes(&negative.mismatch_facts) > 0);
    let observations = fact.observations.to_vec();
    assert_ne!(observations[0].participant, observations[1].participant);
    assert_eq!(
        observations[0].participant.len(),
        observations[1].participant.len()
    );
    let participant_len = observations[0].participant.len();
    expect_window(
        "C V2 mismatch participant duplicate",
        0,
        participant_len,
        0,
        true,
        |observer| {
            let mut copy = observations.clone();
            canonicalize_mismatch_observations_observed(&mut copy, observer)
        },
    );
}

struct C2Case {
    module: MonoCatModule,
    shadow: ShadowCallableUsageAuthorityV1,
    traversal: PrivateCandidateOriginReplayV1,
    ordinary: PrivateOrdinaryOriginReplayV1,
    subjects: PrivateSubjectRequirementDerivationV1,
    derived: PrivateCandidateProtocolMeetDerivationV1,
}
impl C2Case {
    fn finish(
        module: MonoCatModule,
        ordinals: &[(DefId, u32)],
        edit: impl FnOnce(
            &ShadowCallableUsageAuthorityV1,
            &PrivateOrdinaryOriginReplayV1,
            &mut PrivateSubjectRequirementDerivationV1,
        ),
    ) -> Self {
        let sources = super::super::super::tests::sources(&module, ordinals);
        let (shadow, traversal, ordinary, mut subjects) =
            super::super::super::tests::derive_i2b_b(&module, ordinals);
        super::super::super::independently_reconstruct(&module, &sources, &shadow).unwrap();
        edit(&shadow, &ordinary, &mut subjects);
        let derived = derive_candidate_protocol_meets_selected_observed(
            &module,
            &shadow,
            &traversal,
            &ordinary,
            &subjects,
            EntryDerivationModeV1::Baseline,
            InvocationCompatibilityRule::V2,
            &AuthorityObservationV1::disabled(),
        )
        .unwrap();
        Self {
            module,
            shadow,
            traversal,
            ordinary,
            subjects,
            derived,
        }
    }
    fn positive() -> Self {
        let (module, owner, [a, z]) =
            super::super::super::tests::opposite_candidate_order_fixture();
        Self::finish(module, &[(a, 2), (z, 1), (owner, 3)], |_, _, _| {})
    }
    fn candidate_negative() -> Self {
        let (module, owner, _, _) =
            super::super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
        Self::finish(module, &[(owner, 1)], |_, ordinary, subjects| {
            let OriginAwareCandidateKnowledgeV1::Closed { arms } =
                &ordinary.invocations[0].candidates
            else {
                panic!("closed")
            };
            let indices = requirement_indices_for_arm(subjects, &arms[0].identity);
            assert_eq!(indices.len(), 2);
            rewrite_requirement(subjects, indices[1], |r| {
                r.capture_lifetime = match r.capture_lifetime {
                    CaptureLifetimeClass::Static => CaptureLifetimeClass::CapturedEnvironment,
                    _ => CaptureLifetimeClass::Static,
                };
            });
        })
    }
    fn environment_negative() -> Self {
        let (module, owner, [a, z]) =
            super::super::super::tests::opposite_candidate_order_fixture();
        Self::finish(
            module,
            &[(a, 2), (z, 1), (owner, 3)],
            |shadow, _, subjects| {
                for index in requirement_indices_for_owner(subjects, &shadow.owners[&z]) {
                    rewrite_requirement(subjects, index, |r| {
                        r.environment = EnvironmentConsumption::Consumed
                    });
                }
            },
        )
    }
    fn first_closed(&self) -> (&[CandidateArmOutcomeV1], &ClosedProtocolUseMeetOutcomeV1) {
        self.derived
            .ordinary
            .iter()
            .map(|r| &r.outcome)
            .chain(self.derived.traversal.iter().map(|r| &r.outcome))
            .find_map(|o| match o {
                ProspectiveUseOutcomeV1::Closed {
                    candidates,
                    outcome,
                    ..
                } => Some((candidates.as_ref(), outcome)),
                _ => None,
            })
            .expect("closed case")
    }
    fn derive(
        &self,
        observer: &AuthorityObservationV1,
    ) -> Result<PrivateCandidateProtocolMeetDerivationV1, I2bCandidateMeetError> {
        derive_candidate_protocol_meets_selected_observed(
            &self.module,
            &self.shadow,
            &self.traversal,
            &self.ordinary,
            &self.subjects,
            EntryDerivationModeV1::Baseline,
            InvocationCompatibilityRule::V2,
            observer,
        )
    }
    fn validate(
        &self,
        outcome: &ProspectiveUseOutcomeV1,
        observer: &AuthorityObservationV1,
    ) -> Result<(), I2bCandidateMeetError> {
        let mut budget = I2bCandidateMeetBudget::selected(
            I2bCandidateMeetLimits::default(),
            InvocationCompatibilityRule::V2,
            &self.module,
            &self.shadow,
        );
        validate_outcome_observed(outcome, &self.subjects, &mut budget, observer)
    }
    fn first_outcome(&self) -> &ProspectiveUseOutcomeV1 {
        self.derived
            .ordinary
            .first()
            .map(|r| &r.outcome)
            .or_else(|| self.derived.traversal.first().map(|r| &r.outcome))
            .unwrap()
    }
}

#[test]
fn i2b_c_v2_accounting_owned_clone_and_whole_derivation() {
    for case in [
        C2Case::positive(),
        C2Case::candidate_negative(),
        C2Case::environment_negative(),
    ] {
        let (arms, closed) = case.first_closed();
        let clone_bytes = arms_bytes(arms);
        assert!(
            clone_bytes
                > arms
                    .iter()
                    .map(|a| a.outcome.canonical_bytes().len())
                    .sum::<usize>()
        );
        expect_window("C V2 outcomes clone", 0, 0, clone_bytes, true, |observer| {
            case.derive(observer).map(|_| ())
        });
        if let ClosedProtocolUseMeetOutcomeV1::Requirement(_) = closed {
            let first = match &arms[0].outcome {
                CandidateDefinitionMeetOutcomeV1::Requirement(r) => r,
                _ => panic!("positive arm"),
            };
            expect_window(
                "C V2 contributor identity clone",
                0,
                0,
                first.identity.canonical_bytes().len(),
                true,
                |observer| case.derive(observer).map(|_| ()),
            );
        }
        for native in [false, true] {
            expect_window(
                "C V2 derivation equality",
                0,
                derivation_bytes(&case.derived),
                0,
                true,
                |observer| {
                    if native {
                        independently_reconstruct_native_candidate_protocol_meets_selected_observed(
                            &case.module,
                            &case.shadow,
                            &case.traversal,
                            &case.ordinary,
                            &case.subjects,
                            &case.derived,
                            EntryDerivationModeV1::Baseline,
                            InvocationCompatibilityRule::V2,
                            observer,
                        )
                    } else {
                        independently_reconstruct_candidate_protocol_meets_selected_observed(
                            &case.module,
                            &case.shadow,
                            &case.traversal,
                            &case.ordinary,
                            &case.subjects,
                            &case.derived,
                            EntryDerivationModeV1::Baseline,
                            InvocationCompatibilityRule::V2,
                            observer,
                        )
                    }
                },
            );
        }
    }
}

fn check_identity_validation_branch(
    case: &C2Case,
    outcome: &ProspectiveUseOutcomeV1,
    stored: &'static str,
    assembly: &'static str,
    assembled: &'static str,
    identity_len: usize,
) {
    expect_window(stored, 0, identity_len, 0, true, |observer| {
        case.validate(outcome, observer)
    });
    expect_window(assembly, 0, 0, identity_len, true, |observer| {
        case.validate(outcome, observer)
    });
    expect_window(assembled, 0, identity_len, 0, true, |observer| {
        case.validate(outcome, observer)
    });
}

#[test]
fn i2b_c_v2_accounting_four_validation_branches() {
    let positive = C2Case::positive();
    let pos_outcome = positive.first_outcome();
    let ProspectiveUseOutcomeV1::Closed {
        candidates: pos_arms,
        outcome: ClosedProtocolUseMeetOutcomeV1::Requirement(protocol),
        ..
    } = pos_outcome
    else {
        panic!("positive closed meet")
    };
    let CandidateDefinitionMeetOutcomeV1::Requirement(candidate) = &pos_arms[0].outcome else {
        panic!("positive candidate")
    };
    check_identity_validation_branch(
        &positive,
        pos_outcome,
        "C V2 candidate success stored bytes",
        "C V2 candidate success assembly",
        "C V2 candidate success assembled bytes",
        candidate.identity.canonical_bytes().len(),
    );
    check_identity_validation_branch(
        &positive,
        pos_outcome,
        "C V2 protocol success stored bytes",
        "C V2 protocol success assembly",
        "C V2 protocol success assembled bytes",
        protocol.identity.canonical_bytes().len(),
    );

    let negative = C2Case::candidate_negative();
    let neg_outcome = negative.first_outcome();
    let ProspectiveUseOutcomeV1::Closed {
        candidates: neg_arms,
        outcome: ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(closed),
        ..
    } = neg_outcome
    else {
        panic!("candidate negative closed meet")
    };
    let CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(candidate) = &neg_arms[0].outcome else {
        panic!("candidate negative arm")
    };
    check_identity_validation_branch(
        &negative,
        neg_outcome,
        "C V2 candidate rejection stored bytes",
        "C V2 candidate rejection assembly",
        "C V2 candidate rejection assembled bytes",
        candidate.identity.canonical_bytes().len(),
    );
    check_identity_validation_branch(
        &negative,
        neg_outcome,
        "C V2 closed rejection stored bytes",
        "C V2 closed rejection assembly",
        "C V2 closed rejection assembled bytes",
        closed.identity.canonical_bytes().len(),
    );
}

#[test]
fn i2b_c_v2_accounting_negative_facts_outcomes_and_final_bytes() {
    for case in [C2Case::candidate_negative(), C2Case::environment_negative()] {
        let outcome = case.first_outcome();
        let ProspectiveUseOutcomeV1::Closed {
            candidates,
            outcome: ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(closed),
            ..
        } = outcome
        else {
            panic!("negative closed meet")
        };
        expect_window(
            "C V2 closed candidates",
            0,
            arms_bytes(&closed.candidate_outcomes),
            0,
            true,
            |observer| case.validate(outcome, observer),
        );
        expect_window(
            "C V2 closed facts",
            0,
            facts_bytes(&closed.mismatch_facts),
            0,
            true,
            |observer| case.validate(outcome, observer),
        );
        for label in [
            "C V2 closed rejection canonical exactness",
            "C V2 closed rejection identity exactness",
        ] {
            expect_window(
                label,
                0,
                closed.identity.canonical_bytes().len(),
                0,
                true,
                |observer| case.validate(outcome, observer),
            );
        }
        if let CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(candidate) =
            &candidates[0].outcome
        {
            expect_window(
                "C V2 candidate facts",
                0,
                facts_bytes(&candidate.mismatch_facts),
                0,
                true,
                |observer| case.validate(outcome, observer),
            );
            for label in [
                "C V2 candidate rejection canonical exactness",
                "C V2 candidate rejection identity exactness",
            ] {
                expect_window(
                    label,
                    0,
                    candidate.identity.canonical_bytes().len(),
                    0,
                    true,
                    |observer| case.validate(outcome, observer),
                );
            }
        } else {
            assert!(
                closed
                    .mismatch_facts
                    .iter()
                    .flat_map(|f| f.observations.iter())
                    .all(|o| o.compatibility.is_none())
            );
            assert!(facts_bytes(&closed.mismatch_facts) > 0);
        }
    }
}

#[test]
fn i2b_c_v2_accounting_foreign_representative_exactness() {
    let case = C2Case::positive();
    let (arms, outcome) = case.first_closed();
    assert_eq!(arms.len(), 2);
    let requirements = arms
        .iter()
        .map(|arm| match &arm.outcome {
            CandidateDefinitionMeetOutcomeV1::Requirement(r) => r,
            _ => panic!("positive candidate"),
        })
        .collect::<Vec<_>>();
    let foreign = requirements[1].fields.parameter_profile.clone();
    assert_ne!(foreign, requirements[0].fields.parameter_profile);
    assert_eq!(
        requirements[0].fields.compatibility,
        requirements[1].fields.compatibility
    );
    let subject_contributors = requirements[0]
        .contributors
        .iter()
        .map(|id| {
            case.subjects
                .requirements
                .iter()
                .find(|r| r.identity.canonical_bytes() == id.canonical_bytes())
                .unwrap()
        })
        .collect::<Vec<_>>();
    let mut forged_subject = requirements[0].fields.clone();
    forged_subject.parameter_profile = foreign;
    let mut budget = I2bCandidateMeetBudget::selected(
        I2bCandidateMeetLimits::default(),
        InvocationCompatibilityRule::V2,
        &case.module,
        &case.shadow,
    );
    validate_subject_satisfaction(&forged_subject, &subject_contributors, &mut budget).unwrap();
    let subject_expected = profile_bytes(&forged_subject.parameter_profile)
        .max(profile_bytes(&subject_contributors[0].parameter_profile));
    expect_window(
        "C V2 subject representative",
        0,
        subject_expected,
        0,
        false,
        |observer| {
            let mut budget = I2bCandidateMeetBudget::selected(
                I2bCandidateMeetLimits::default(),
                InvocationCompatibilityRule::V2,
                &case.module,
                &case.shadow,
            );
            validate_subject_exactness_observed(
                &forged_subject,
                &subject_contributors,
                &mut budget,
                observer,
            )
        },
    );
    let ClosedProtocolUseMeetOutcomeV1::Requirement(protocol) = outcome else {
        panic!("positive protocol")
    };
    let mut forged_protocol = protocol.fields.clone();
    forged_protocol.parameter_profile = requirements[1].fields.parameter_profile.clone();
    let mut budget = I2bCandidateMeetBudget::selected(
        I2bCandidateMeetLimits::default(),
        InvocationCompatibilityRule::V2,
        &case.module,
        &case.shadow,
    );
    validate_candidate_satisfaction(&forged_protocol, &requirements, &mut budget).unwrap();
    let protocol_expected = profile_bytes(&forged_protocol.parameter_profile)
        .max(profile_bytes(&requirements[0].fields.parameter_profile));
    expect_window(
        "C V2 protocol representative",
        0,
        protocol_expected,
        0,
        false,
        |observer| {
            let mut budget = I2bCandidateMeetBudget::selected(
                I2bCandidateMeetLimits::default(),
                InvocationCompatibilityRule::V2,
                &case.module,
                &case.shadow,
            );
            validate_candidate_exactness_observed(
                &forged_protocol,
                &requirements,
                &mut budget,
                observer,
            )
        },
    );
}

#[test]
fn i2b_c_v2_accounting_entry_v1_whole_derivation_without_extra_root_debit() {
    let (module, owner, [a, z]) = super::super::super::tests::opposite_candidate_order_fixture();
    let source = super::super::super::tests::sources(&module, &[(a, 2), (z, 1), (owner, 3)]);
    let disabled = AuthorityObservationV1::disabled();
    let shadow = super::super::super::derive_shadow_with_order_selected_observed(
        &module,
        &source,
        I1Limits::default(),
        TraversalOrder::Forward,
        EntryDerivationModeV1::EntryV1,
        &disabled,
    )
    .unwrap();
    super::super::super::independently_reconstruct_selected_observed(
        &module,
        &source,
        &shadow,
        EntryDerivationModeV1::EntryV1,
        &disabled,
    )
    .unwrap();
    let traversal =
        super::super::super::i2b_candidate_origin::derive_origin_replay(&module, &shadow).unwrap();
    let ordinary =
        super::super::super::i2b_candidate_origin::derive_ordinary_origin_replay(&module, &shadow)
            .unwrap();
    let subjects = super::super::super::i2b_subject_requirement::derive_subject_requirements_selected_observed(
        &module, &shadow, &traversal, &ordinary,
        EntryDerivationModeV1::EntryV1, &disabled).unwrap();
    let stored = derive_candidate_protocol_meets_selected_observed(
        &module,
        &shadow,
        &traversal,
        &ordinary,
        &subjects,
        EntryDerivationModeV1::EntryV1,
        InvocationCompatibilityRule::V2,
        &disabled,
    )
    .unwrap();
    assert!(stored.subject_requirement_root.canonical_bytes().len() > 0);
    for native in [false, true] {
        expect_window(
            "C V2 derivation equality",
            0,
            derivation_bytes(&stored),
            0,
            true,
            |observer| {
                if native {
                    independently_reconstruct_native_candidate_protocol_meets_selected_observed(
                        &module,
                        &shadow,
                        &traversal,
                        &ordinary,
                        &subjects,
                        &stored,
                        EntryDerivationModeV1::EntryV1,
                        InvocationCompatibilityRule::V2,
                        observer,
                    )
                } else {
                    independently_reconstruct_candidate_protocol_meets_selected_observed(
                        &module,
                        &shadow,
                        &traversal,
                        &ordinary,
                        &subjects,
                        &stored,
                        EntryDerivationModeV1::EntryV1,
                        InvocationCompatibilityRule::V2,
                        observer,
                    )
                }
            },
        );
    }
}

// The controlled CNEG and ENEG predecessor rewrites are C-level unit inputs;
// the existing endpoint tests separately check source-derived P admission.
