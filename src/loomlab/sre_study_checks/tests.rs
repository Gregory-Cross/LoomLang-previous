//! SOURCE: Invented control records and published hash metadata only.
use super::*;

fn context(phase: FailurePhase, failure: Failure) -> FailureContext {
    FailureContext {
        phase,
        failure,
        admitted_inputs_valid: true,
        frozen_raw_valid: true,
        controlled_retirement: true,
    }
}

fn evidence() -> Evidence {
    Evidence {
        collection: CollectionState::Complete,
        locked_n20_planned: 56,
        locked_n20_complete: 56,
        required_scores_complete: true,
        required_tours_complete: true,
        primary_and_ablation_containment_complete: true,
        required_models_available: true,
        tours_feasible_and_independently_recosted: true,
        identities_freeze_custody_valid: true,
        diagnostics_reported: true,
        unexpected_covariance_or_leakage_failure: false,
        global_stop: false,
        optional_groups_missing: false,
        identity_calibration_used: false,
    }
}

fn estimate(point: f64, lower: f64) -> Option<Estimate> {
    Some(Estimate {
        point,
        simultaneous_lower: lower,
    })
}

fn positive() -> Contrasts {
    Contrasts {
        hp: [estimate(0.02, 0.01); 2],
        hr: [estimate(0.01, 0.005); 4],
        hq: [estimate(0.02, 0.01); 8],
        hs: [estimate(0.0, 0.0); 4],
    }
}

#[test]
fn g08_14_every_failure_matrix_row_and_global_precedence() {
    use Failure as F;
    use FailureAction as A;
    use FailurePhase as P;
    let cases = [
        (
            P::CvCandidateFit,
            F::Optimizer(OptimizerFailure::NonConvergence),
            A::ConfigurationUnavailable,
        ),
        (
            P::CvNoEligibleConfig,
            F::NoEligibleConfiguration,
            A::ModelUnavailable,
        ),
        (
            P::FinalRefit,
            F::Optimizer(OptimizerFailure::WallLimit),
            A::ModelUnavailable,
        ),
        (
            P::BaselineFit,
            F::Optimizer(OptimizerFailure::NonFinite),
            A::BaselineProbabilityUnavailable,
        ),
        (P::CalibrationFit, F::OneClass, A::IdentityCalibration),
        (P::FrozenInference, F::FrozenCorruption, A::GlobalStop),
        (
            P::OptionalFeature,
            F::ControlledRefusal(RefusalCause::Timeout),
            A::GroupMissing,
        ),
        (
            P::RawReachedFeature,
            F::ControlledRefusal(RefusalCause::Allocation),
            A::RecordUnavailable,
        ),
        (P::FeatureNumeric, F::FeatureCorruption, A::GlobalStop),
        (P::Other, F::TeacherContradiction, A::GlobalStop),
    ];
    assert_eq!(cases.len(), 10);
    for (phase, failure, expected) in cases {
        let recovery = failure_policy(context(phase, failure)).unwrap();
        assert_eq!(recovery.action(), expected);
        assert_eq!(recovery.quarantine(), expected == A::GlobalStop);
        assert_eq!(
            recovery.descriptive_nn_only(),
            expected == A::ModelUnavailable
        );
    }
    for failure in [
        OptimizerFailure::NonFinite,
        OptimizerFailure::NonConvergence,
        OptimizerFailure::IterationLimit,
        OptimizerFailure::WallLimit,
        OptimizerFailure::ResourceRefusal,
    ] {
        for (phase, expected) in [
            (P::CvCandidateFit, A::ConfigurationUnavailable),
            (P::FinalRefit, A::ModelUnavailable),
            (P::BaselineFit, A::BaselineProbabilityUnavailable),
            (P::CalibrationFit, A::IdentityCalibration),
        ] {
            assert_eq!(
                failure_policy(context(phase, F::Optimizer(failure)))
                    .unwrap()
                    .action(),
                expected
            );
        }
    }
    for cause in [
        RefusalCause::Timeout,
        RefusalCause::Allocation,
        RefusalCause::UnsupportedDomain,
    ] {
        assert!(
            failure_policy(context(P::OptionalFeature, F::ControlledRefusal(cause)))
                .unwrap()
                .whole_group_missing()
        );
    }
    let phases = [
        P::CvCandidateFit,
        P::CvNoEligibleConfig,
        P::FinalRefit,
        P::BaselineFit,
        P::CalibrationFit,
        P::FrozenInference,
        P::OptionalFeature,
        P::RawReachedFeature,
        P::FeatureNumeric,
        P::Other,
    ];
    for phase in phases {
        for failure in [
            F::FrozenCorruption,
            F::FeatureCorruption,
            F::TeacherContradiction,
            F::LabelOrOracleLeakage,
            F::SourceBuildInputDrift,
            F::InvalidCompletedTour,
            F::UncontrolledCapOrCleanup,
        ] {
            assert!(
                failure_policy(context(phase, failure))
                    .unwrap()
                    .quarantine()
            );
        }
        let mut bad = context(phase, F::Optimizer(OptimizerFailure::NonConvergence));
        bad.admitted_inputs_valid = false;
        assert!(failure_policy(bad).unwrap().quarantine());
        bad.admitted_inputs_valid = true;
        bad.controlled_retirement = false;
        assert!(failure_policy(bad).unwrap().quarantine());
    }
    assert_eq!(
        failure_policy(context(P::CvCandidateFit, F::OneClass)),
        Err(CheckError::InvalidFailureCombination)
    );
}

#[test]
fn g08_14_identity_only_for_valid_frozen_raw_model() {
    for failure in [
        Failure::OneClass,
        Failure::Optimizer(OptimizerFailure::NonFinite),
        Failure::Optimizer(OptimizerFailure::NonConvergence),
        Failure::Optimizer(OptimizerFailure::WallLimit),
    ] {
        let mut c = context(FailurePhase::CalibrationFit, failure);
        assert_eq!(
            failure_policy(c).unwrap().calibration_parameters(),
            Some((1, 0))
        );
        c.frozen_raw_valid = false;
        let result = failure_policy(c).unwrap();
        assert!(result.quarantine());
        assert_eq!(result.calibration_parameters(), None);
    }
    for phase in [FailurePhase::FrozenInference, FailurePhase::FeatureNumeric] {
        assert!(
            failure_policy(context(
                phase,
                Failure::Optimizer(OptimizerFailure::NonFinite)
            ))
            .unwrap()
            .quarantine()
        );
    }
    assert!(
        failure_policy(context(
            FailurePhase::CalibrationFit,
            Failure::FrozenCorruption
        ))
        .unwrap()
        .quarantine()
    );
}

#[test]
fn g08_14_no_runnerup_reduced_population_retry() {
    let id = "FULL|lambda=1|interactions=off";
    let mut fit = SelectedRefit::new(id).unwrap();
    assert_eq!(
        fit.record("FULL|lambda=0.1|interactions=off", true),
        Err(CheckError::ConfigurationMismatch)
    );
    assert_eq!(fit.record(id, false), Ok(RefitState::Unavailable));
    assert_eq!(fit.record(id, true), Err(CheckError::RefitAlreadyAttempted));
    assert_eq!(
        fit.record("RAW|lambda=1|interactions=off", true),
        Err(CheckError::RefitAlreadyAttempted)
    );
    use FoldOutcome as F;
    assert_eq!(configuration_eligible([F::Converged; 4], true), Ok(true));
    assert_eq!(
        configuration_eligible(
            [
                F::BoundedFailure,
                F::NotAttemptedConfigFailed,
                F::NotAttemptedConfigFailed,
                F::NotAttemptedConfigFailed
            ],
            true
        ),
        Ok(false)
    );
    assert_eq!(
        configuration_eligible(
            [
                F::NotAttemptedConfigFailed,
                F::Converged,
                F::Converged,
                F::Converged
            ],
            true
        ),
        Err(CheckError::InvalidFailureCombination)
    );
    assert_eq!(
        configuration_eligible([F::Converged; 4], false),
        Err(CheckError::IncompletePopulation)
    );
    for stage in [
        RequiredPopulation::Training,
        RequiredPopulation::Calibration,
        RequiredPopulation::SolverValidation,
    ] {
        let mut statuses = vec![true; stage.planned()];
        assert_eq!(require_complete_population(stage, &statuses), Ok(()));
        statuses[0] = false;
        assert_eq!(
            require_complete_population(stage, &statuses),
            Err(CheckError::IncompletePopulation)
        );
        statuses.remove(0);
        assert_eq!(
            require_complete_population(stage, &statuses),
            Err(CheckError::IncompletePopulation)
        );
    }
    let valid = RetryRequest {
        cause: RetryCause::Infrastructure,
        identical_input_source_config: true,
        comparative_outcome_inspected: false,
        full_paired_block_rerun: true,
        both_attempts_retained_and_charged: true,
        designated_retry_for_all_arms: true,
        caps_unchanged: true,
    };
    let mut ledger = RetryLedger::default();
    assert_eq!(ledger.authorize(valid), Ok(()));
    assert_eq!(ledger.authorize(valid), Err(CheckError::RetryRefused));
    for cause in [
        RetryCause::Arithmetic,
        RetryCause::Optimization,
        RetryCause::ResourceRefusal,
        RetryCause::Labels,
    ] {
        assert_eq!(
            RetryLedger::default().authorize(RetryRequest { cause, ..valid }),
            Err(CheckError::RetryRefused)
        );
    }
    let mutations: [fn(&mut RetryRequest); 6] = [
        |r| r.identical_input_source_config = false,
        |r| r.comparative_outcome_inspected = true,
        |r| r.full_paired_block_rerun = false,
        |r| r.both_attempts_retained_and_charged = false,
        |r| r.designated_retry_for_all_arms = false,
        |r| r.caps_unchanged = false,
    ];
    for mutate in mutations {
        let mut request = valid;
        mutate(&mut request);
        let mut ledger = RetryLedger::default();
        assert_eq!(ledger.authorize(request), Err(CheckError::RetryRefused));
        assert_eq!(ledger.authorize(valid), Ok(()));
    }
}

#[test]
fn g08_14_all16_headline_cases_solver_only() {
    use Headline as H;
    let expected = [
        H::PartialInconclusive,
        H::PartialInconclusive,
        H::PartialInconclusive,
        H::PartialInconclusive,
        H::PartialInconclusive,
        H::PartialInconclusive,
        H::PartialInconclusive,
        H::PartialInconclusive,
        H::NoAffirmativeSignal,
        H::NoAffirmativeSignal,
        H::NoAffirmativeSignal,
        H::SolverOnly,
        H::PredictionOnly,
        H::PredictionOnly,
        H::PredictionOnly,
        H::PredictionAndSolver,
    ];
    for (mask, wanted) in expected.into_iter().enumerate() {
        let (e, p, q, h) = (mask & 8 != 0, mask & 4 != 0, mask & 2 != 0, mask & 1 != 0);
        assert_eq!(headline(e, p, q, h), wanted);
        let mut facts = evidence();
        facts.global_stop = !e;
        let mut input = positive();
        if !p {
            input.hp[0] = estimate(0.0, 0.0);
        }
        if !q {
            input.hq[0] = estimate(0.0, 0.0);
        }
        if !h {
            input.hs[0] = estimate(0.0, -0.05);
        }
        let result = decide(facts, &input).unwrap();
        assert_eq!((result.e, result.p0, result.q0, result.h0), (e, p, q, h));
        assert_eq!(result.headline, wanted);
        assert_eq!(result.useful_solver_guidance, e && q && h);
        assert_eq!(result.prediction_bank, e && p);
        assert_eq!(result.representation_contribution, [e && p; 4]);
    }
    for state in [CollectionState::Collecting, CollectionState::Stopped] {
        let mut facts = evidence();
        facts.collection = state;
        assert_eq!(
            decide(facts, &positive()).unwrap().headline,
            H::PartialInconclusive
        );
    }
    let mandatory: [fn(&mut Evidence); 11] = [
        |e| e.locked_n20_planned = 55,
        |e| e.locked_n20_complete = 55,
        |e| e.required_scores_complete = false,
        |e| e.required_tours_complete = false,
        |e| e.primary_and_ablation_containment_complete = false,
        |e| e.required_models_available = false,
        |e| e.tours_feasible_and_independently_recosted = false,
        |e| e.identities_freeze_custody_valid = false,
        |e| e.diagnostics_reported = false,
        |e| e.unexpected_covariance_or_leakage_failure = true,
        |e| e.global_stop = true,
    ];
    for mutate in mandatory {
        let mut facts = evidence();
        mutate(&mut facts);
        assert!(!decide(facts, &positive()).unwrap().e);
    }
    let mut allowed = evidence();
    allowed.optional_groups_missing = true;
    allowed.identity_calibration_used = true;
    assert!(decide(allowed, &positive()).unwrap().e);
}

#[test]
fn g08_14_threshold_exact_strict_bounds() {
    for i in 0..2 {
        let mut c = positive();
        c.hp[i] = estimate(0.01, 1e-12);
        assert!(decide(evidence(), &c).unwrap().p0);
        c.hp[i] = estimate(f64::from_bits(0.01_f64.to_bits() - 1), 1e-12);
        assert!(!decide(evidence(), &c).unwrap().p0);
        c.hp[i] = estimate(0.01, -0.0);
        assert!(!decide(evidence(), &c).unwrap().p0);
    }
    for i in 0..4 {
        let mut c = positive();
        c.hr[i] = estimate(0.0025, 1e-12);
        assert!(decide(evidence(), &c).unwrap().representation_contribution[i]);
        c.hr[i] = estimate(f64::from_bits(0.0025_f64.to_bits() - 1), 1e-12);
        assert!(!decide(evidence(), &c).unwrap().representation_contribution[i]);
        c.hr[i] = estimate(0.0025, 0.0);
        assert!(!decide(evidence(), &c).unwrap().representation_contribution[i]);
    }
    for i in 0..8 {
        let mut c = positive();
        c.hq[i] = estimate(0.005, 1e-12);
        assert!(decide(evidence(), &c).unwrap().q0);
        c.hq[i] = estimate(f64::from_bits(0.005_f64.to_bits() - 1), 1e-12);
        assert!(!decide(evidence(), &c).unwrap().q0);
        c.hq[i] = estimate(0.005, 0.0);
        assert!(!decide(evidence(), &c).unwrap().q0);
    }
    for i in 0..4 {
        let mut c = positive();
        c.hs[i] = estimate(0.0, -0.05);
        assert!(!decide(evidence(), &c).unwrap().h0);
        c.hs[i] = estimate(0.0, f64::from_bits((-0.05_f64).to_bits() - 1));
        assert!(decide(evidence(), &c).unwrap().h0);
    }
    for missing in 0..18 {
        let mut c = positive();
        match missing {
            0..=1 => c.hp[missing] = None,
            2..=5 => c.hr[missing - 2] = None,
            6..=13 => c.hq[missing - 6] = None,
            _ => c.hs[missing - 14] = None,
        }
        assert!(!decide(evidence(), &c).unwrap().e);
    }
    let mut c = positive();
    c.hr[0] = estimate(f64::NAN, 0.0);
    assert!(matches!(decide(evidence(), &c), Err(CheckError::NonFinite)));
    c.hr[0] = estimate(0.1, f64::INFINITY);
    assert!(matches!(decide(evidence(), &c), Err(CheckError::NonFinite)));
}

#[test]
fn g08_14_all24_bootstrap_vectors() {
    let cases: &[(
        usize,
        Split,
        u8,
        u8,
        usize,
        u64,
        &str,
        &str,
        u64,
        usize,
        &str,
    )] = &[
        (
            0,
            Split::SizeTest,
            1,
            20,
            0,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|0|size_test|F1|20|0|0",
            "a75d18b2e4f96409e4c60d1012e6d6a82a9853ffa8e9a8a9539f10d44ee01603",
            12059822533792850953u64,
            1,
            "SRE-EVAL-0035-v1|size_test|F1|20|0001",
        ),
        (
            0,
            Split::SizeTest,
            1,
            20,
            1,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|0|size_test|F1|20|1|0",
            "73b80326752d24a153d7f1e7bff1c1b84319316aeea54351ca28784ee544c426",
            8338418173786006689u64,
            1,
            "SRE-EVAL-0035-v1|size_test|F1|20|0001",
        ),
        (
            0,
            Split::SizeTest,
            1,
            20,
            2,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|0|size_test|F1|20|2|0",
            "cac4f9f39e583235e5d2348f692859fb623fecf366bb56c4b9520d2d047519ba",
            14611077915825680949u64,
            5,
            "SRE-EVAL-0035-v1|size_test|F1|20|0005",
        ),
        (
            0,
            Split::SizeTest,
            1,
            20,
            3,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|0|size_test|F1|20|3|0",
            "93cc0878cc0a2e85035c0bdf4ae14d5b8c13c19ffeedc8cde56afefd9330fadb",
            10649896533736697477u64,
            5,
            "SRE-EVAL-0035-v1|size_test|F1|20|0005",
        ),
        (
            0,
            Split::SizeTest,
            1,
            20,
            4,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|0|size_test|F1|20|4|0",
            "6cdcc1fb00a76a2044f9da629b986098ebc018f7c6b860a59daaf3cadafdde26",
            7844357934764485152u64,
            0,
            "SRE-EVAL-0035-v1|size_test|F1|20|0000",
        ),
        (
            0,
            Split::SizeTest,
            1,
            20,
            5,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|0|size_test|F1|20|5|0",
            "337d184c2abcce62e059fd735e0425131a3b0f0e1d1609ff25a700179855d4eb",
            3710148383436754530u64,
            2,
            "SRE-EVAL-0035-v1|size_test|F1|20|0002",
        ),
        (
            0,
            Split::SizeTest,
            1,
            20,
            6,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|0|size_test|F1|20|6|0",
            "c956f569c3a90fca20dd6479e2827286def501ef3457a40f303802b54e815c47",
            14508053084223639498u64,
            2,
            "SRE-EVAL-0035-v1|size_test|F1|20|0002",
        ),
        (
            0,
            Split::SizeTest,
            1,
            20,
            7,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|0|size_test|F1|20|7|0",
            "f7081e1e89e1bee9cb058454dab999d23b56e7644d317d5e5d1dcc5907ed037e",
            17800510643693010665u64,
            1,
            "SRE-EVAL-0035-v1|size_test|F1|20|0001",
        ),
        (
            1,
            Split::SizeTest,
            1,
            20,
            0,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|1|size_test|F1|20|0|0",
            "f125917a1ee72359a77852970c262907c7172e27460e6b96f70d9e43dce53ac9",
            17376454690969428825u64,
            1,
            "SRE-EVAL-0035-v1|size_test|F1|20|0001",
        ),
        (
            1,
            Split::SizeTest,
            1,
            20,
            1,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|1|size_test|F1|20|1|0",
            "7631c713a94690a273a45a5e1b57098120a8bcacedfebbcd51de9f78485de88d",
            8516807257592598690u64,
            2,
            "SRE-EVAL-0035-v1|size_test|F1|20|0002",
        ),
        (
            1,
            Split::SizeTest,
            1,
            20,
            2,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|1|size_test|F1|20|2|0",
            "2495ad83de7d79550c54927ca128bbfefe8b9a1d5d7eef93bca3f17ed3a6e655",
            2636203938780379477u64,
            5,
            "SRE-EVAL-0035-v1|size_test|F1|20|0005",
        ),
        (
            1,
            Split::SizeTest,
            1,
            20,
            3,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|1|size_test|F1|20|3|0",
            "c7d9a47fb58c89c34e62c81ad444b4da74f12ef03c35f35af1db179f8376355d",
            14400722151907559875u64,
            3,
            "SRE-EVAL-0035-v1|size_test|F1|20|0003",
        ),
        (
            1,
            Split::SizeTest,
            1,
            20,
            4,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|1|size_test|F1|20|4|0",
            "1c85feb18ce72fdca3c41b955befff0cafa1ce86d9b7d8605b1102a5407e9c62",
            2055328843491127260u64,
            4,
            "SRE-EVAL-0035-v1|size_test|F1|20|0004",
        ),
        (
            1,
            Split::SizeTest,
            1,
            20,
            5,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|1|size_test|F1|20|5|0",
            "7488bc73663f12bf8812bfdedf3bb7ec53d5ad9a4c7915387e10124fcf815a1a",
            8397168709054960319u64,
            7,
            "SRE-EVAL-0035-v1|size_test|F1|20|0007",
        ),
        (
            1,
            Split::SizeTest,
            1,
            20,
            6,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|1|size_test|F1|20|6|0",
            "f6c545ab06b1b82b9cba4d85e6b1c8eb389f72bdb4b49ae820df53d58a33977b",
            17781695304596305963u64,
            3,
            "SRE-EVAL-0035-v1|size_test|F1|20|0003",
        ),
        (
            1,
            Split::SizeTest,
            1,
            20,
            7,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|1|size_test|F1|20|7|0",
            "dfea619aa79648d9bad392087623850fe43a17c29d5e761df8d38ad3461e6216",
            16134815931872725209u64,
            1,
            "SRE-EVAL-0035-v1|size_test|F1|20|0001",
        ),
        (
            19999,
            Split::JointTest,
            7,
            20,
            0,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|19999|joint_test|F7|20|0|0",
            "8675d74b7f47e4371aea281e59422bc76cfc02c4a2774eb08ffb77bc2aafe270",
            9688886892615427127u64,
            7,
            "SRE-EVAL-0035-v1|joint_test|F7|20|0007",
        ),
        (
            19999,
            Split::JointTest,
            7,
            20,
            1,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|19999|joint_test|F7|20|1|0",
            "a317dbba572642fe55b8155fbdc3500b1bd0c152ae625ceaeec9357ac8019596",
            11752103346019123966u64,
            6,
            "SRE-EVAL-0035-v1|joint_test|F7|20|0006",
        ),
        (
            19999,
            Split::JointTest,
            7,
            20,
            2,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|19999|joint_test|F7|20|2|0",
            "b354dbc1ab85d11e630ed1a157c5461f0cc13b3ee0f48393e227ab4a5a4306ec",
            12922194855685640478u64,
            6,
            "SRE-EVAL-0035-v1|joint_test|F7|20|0006",
        ),
        (
            19999,
            Split::JointTest,
            7,
            20,
            3,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|19999|joint_test|F7|20|3|0",
            "0c61efc5086b5a3bcce3368519411aeb5955cf6645d54bc9f07e1a0aa3664f85",
            892257830724917819u64,
            3,
            "SRE-EVAL-0035-v1|joint_test|F7|20|0003",
        ),
        (
            19999,
            Split::JointTest,
            7,
            20,
            4,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|19999|joint_test|F7|20|4|0",
            "c8c2ebd9016847c95582195c6ced231e40c03b5a196541416f1fceb25e852276",
            14466384270331496393u64,
            1,
            "SRE-EVAL-0035-v1|joint_test|F7|20|0001",
        ),
        (
            19999,
            Split::JointTest,
            7,
            20,
            5,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|19999|joint_test|F7|20|5|0",
            "c251e3c25da9be6503c702e4f218d7435f3edddd519a7a0affdf9195e9fbb496",
            14002223140406148709u64,
            5,
            "SRE-EVAL-0035-v1|joint_test|F7|20|0005",
        ),
        (
            19999,
            Split::JointTest,
            7,
            20,
            6,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|19999|joint_test|F7|20|6|0",
            "624a66814a735f8757cd47063a35d5fb70aeb96524e5b72a62d8c976d3895427",
            7082586069479415687u64,
            7,
            "SRE-EVAL-0035-v1|joint_test|F7|20|0007",
        ),
        (
            19999,
            Split::JointTest,
            7,
            20,
            7,
            0u64,
            "SRE-EVAL-0035-v1|bootstrap|19999|joint_test|F7|20|7|0",
            "622f25ec082176a9f8513b7a24b48e8c2c4a0e4a3ab85aa4351bf4c99dadacec",
            7074915235301258921u64,
            1,
            "SRE-EVAL-0035-v1|joint_test|F7|20|0001",
        ),
    ];
    assert_eq!(cases.len(), 24);
    for &(rep, split, family, n, draw, attempt, ascii, hex, value, index, base) in cases {
        let cell = CellId::new(split, family, n).unwrap();
        assert_eq!(bootstrap_ascii(cell, rep, draw, attempt).unwrap(), ascii);
        let digest = bootstrap_digest(cell, rep, draw, attempt).unwrap();
        let actual: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(actual, hex);
        assert_eq!(first_u64(digest), value);
        assert_eq!(uniform_index(value, cell.planned()).unwrap(), Some(index));
        assert_eq!(bootstrap_indices(cell, rep).unwrap()[draw], index);
        assert_eq!(cell.base_id(index).unwrap(), base);
    }
}

// SOURCE: Preserve the plan's exact singleton selection spelling.
#[allow(non_snake_case)]
#[test]
fn g08_14_rejection_boundary_and_ASCII_source_order() {
    let limit = ((1_u128 << 64) / 7 * 7) as u64;
    assert_eq!(uniform_index(limit - 1, 7), Ok(Some(6)));
    assert_eq!(uniform_index(limit, 7), Ok(None));
    assert_eq!(uniform_index(u64::MAX, 8), Ok(Some(7)));
    assert_eq!(uniform_index(u64::MAX, 12), Ok(None));
    assert_eq!(uniform_index(0, 0), Err(CheckError::InvalidIndex));
    let mut seen = Vec::new();
    let selected = sample_index_with(7, |attempt| {
        seen.push(attempt);
        Ok(if attempt == 0 { u64::MAX } else { 7 })
    })
    .unwrap();
    assert_eq!(selected, (0, 1));
    assert_eq!(seen, [0, 1]);
    let cell = CellId::new(Split::SizeTest, 1, 20).unwrap();
    let ids: Vec<_> = (0..8).rev().map(|i| cell.base_id(i).unwrap()).collect();
    let canonical = CanonicalCell::new(cell, &ids).unwrap();
    assert_eq!(
        canonical.source_ids(),
        &(0..8).map(|i| cell.base_id(i).unwrap()).collect::<Vec<_>>()
    );
    let mut bad = ids.clone();
    bad[0] = "SRE-EVAL-0035-v1|size_test|F1|20|caf\u{e9}".to_owned();
    assert!(CanonicalCell::new(cell, &bad).is_err());
    bad[0] = ids[1].clone();
    assert!(CanonicalCell::new(cell, &bad).is_err());
    assert!(CellId::new(Split::Train, 6, 20).is_err());
    assert!(CellId::new(Split::JointTest, 5, 20).is_err());
    assert!(bootstrap_indices(cell, 20000).is_err());
    assert!(bootstrap_ascii(cell, 0, 8, 0).is_err());
}

#[test]
fn g08_14_shared_stream_across_metrics() {
    for (split, n, m) in [
        (Split::Train, 6, 12),
        (Split::Calibration, 8, 4),
        (Split::SizeTest, 20, 8),
    ] {
        let cell = CellId::new(split, 1, n).unwrap();
        let ids: Vec<_> = (0..m).map(|i| cell.base_id(i).unwrap()).collect();
        let source = CanonicalCell::new(cell, &ids).unwrap();
        let mut a: Vec<_> = ids
            .iter()
            .enumerate()
            .map(|(i, id)| Observation {
                base_id: id.clone(),
                value: Some(i as f64),
            })
            .collect();
        let b: Vec<_> = a
            .iter()
            .rev()
            .map(|x| Observation {
                base_id: x.base_id.clone(),
                value: x.value.map(|v| v * 2.0),
            })
            .collect();
        let first = source.resample(19999, &a).unwrap();
        let second = source.resample(19999, &b).unwrap();
        assert_eq!(first.source_indices, second.source_indices);
        if let (Availability::Available(x), Availability::Available(y)) = (first.mean, second.mean)
        {
            assert_eq!(y, x * 2.0);
        } else {
            panic!("complete synthetic values");
        }
        a.reverse();
        assert_eq!(source.resample(19999, &a).unwrap().mean, first.mean);
        a[0].base_id = a[1].base_id.clone();
        assert!(source.resample(19999, &a).is_err());
    }
}

#[test]
fn g08_14_type7_rational_tails_missing_values_no_redraw() {
    let mut values: Vec<_> = (0..20000).map(|x| Some(x as f64)).collect();
    for (tail, numerator, denominator) in [
        (Tail::OrdinaryLower, 1.0, 40.0),
        (Tail::OrdinaryUpper, 39.0, 40.0),
        (Tail::SimultaneousLower, 1.0, 720.0),
        (Tail::SimultaneousUpper, 719.0, 720.0),
    ] {
        if let Availability::Available(value) = type7(&values, tail).unwrap() {
            assert!((value - 19999.0 * numerator / denominator).abs() < 1e-10);
        } else {
            panic!("complete synthetic replicates");
        }
    }
    values[123] = None;
    assert_eq!(
        type7(&values, Tail::SimultaneousLower),
        Ok(Availability::Unavailable {
            planned: 20000,
            observed: 19999
        })
    );
    assert_eq!(
        type7(&values[..19999], Tail::OrdinaryLower),
        Err(CheckError::WrongReplicateCount)
    );
    values[123] = Some(f64::NAN);
    assert_eq!(
        type7(&values, Tail::OrdinaryLower),
        Err(CheckError::NonFinite)
    );
    values[123] = Some(123.0);
    values.swap(0, 1);
    assert_eq!(
        type7(&values, Tail::OrdinaryLower),
        Err(CheckError::Unsorted)
    );
    let cell = CellId::new(Split::SizeTest, 1, 20).unwrap();
    let ids: Vec<_> = (0..8).map(|i| cell.base_id(i).unwrap()).collect();
    let source = CanonicalCell::new(cell, &ids).unwrap();
    let mut records: Vec<_> = ids
        .into_iter()
        .enumerate()
        .map(|(i, base_id)| Observation {
            base_id,
            value: Some(i as f64),
        })
        .collect();
    let before = source.resample(0, &records).unwrap();
    records[0].value = None;
    let after = source.resample(0, &records).unwrap();
    assert_eq!(after.source_indices, before.source_indices);
    assert_eq!(
        after.mean,
        Availability::Unavailable {
            planned: 8,
            observed: 7
        }
    );
    records[1].value = Some(f64::INFINITY);
    assert!(matches!(
        source.resample(0, &records),
        Err(CheckError::NonFinite)
    ));
}
