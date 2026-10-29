//! SOURCE: Invented matrices/labels and public population metadata only.
//! PROPOSED: New integration controls; native execution NOT RUN until G08-16.
//! These mock supervisors do not enforce process limits or authenticate receipts.
#![allow(non_snake_case)] // Preserve Q's seven proposed owning selector names.
use super::{cv, deployment, features, prediction, registry, variants};
use crate::loomlab::sre_model::preprocess::{MaskedDataset, PrimaryBase, TransformBinding};
use crate::loomlab::sre_model::{EdgeLabel, EdgeRow};
use crate::loomlab::sre_search_work::{self as work, Clock, StopSignal};
use crate::loomlab::sre_study_checks as checks;
use crate::loomlab::sre_study_identity::{self as identity, Track};
use std::collections::BTreeSet;
use std::time::Duration;

const REVIEWED: &[(&[u8], &str)] = &[
    (
        include_bytes!("../raw.rs"),
        "5d2ee7121a19b64f6a886b82feb090c8838972ac271e13f554ab942cc06f0a8e",
    ),
    (
        include_bytes!("../reached.rs"),
        "57ea97c66f3bdabfda5afd8f845955713161343f736771f72d5b952b6da89cbd",
    ),
    (
        include_bytes!("../proxy.rs"),
        "dab93e63a0fd7ff3ac01841e0fffa106ac0328560f57b869d5806123bbf39453",
    ),
    (
        include_bytes!("../tree.rs"),
        "aa8600d7fbdda7101576454fefc4ec8784f8d2df822f7976ee78e787b098fa11",
    ),
    (
        include_bytes!("../features.rs"),
        "3b6943b36b672f7585443d5e602e426a6d6dc645127e84649f0e8d2a4373e9b2",
    ),
    (
        include_bytes!("../../sre_model/fit_control.rs"),
        "b5ccddef1a1ef4975c80eb81f7f551a2b24f53a871d25557d372089b7ac60634",
    ),
    (
        include_bytes!("../variants.rs"),
        "eac6f11198b8d34a5a339463a2e0a9fa3ff5b1960136b40394954c33b7b7571f",
    ),
    (
        include_bytes!("../cv.rs"),
        "8437fcee858b1b4e5e0a10445b9cb9c2a16400b64e33aaf43ba1abf5abde0783",
    ),
    (
        include_bytes!("../../sre_constrained_fit.rs"),
        "ec0452ddede5c17695529aa65a0bffa761954294ae282ecc42c90632b3ba7227",
    ),
    (
        include_bytes!("../prediction.rs"),
        "ab119212b642832d97c01c83b04e2b4d17a652a954bae132e2736f334bdebef9",
    ),
    (
        include_bytes!("../../sre_search_work.rs"),
        "95f687e3da453c4b119890a9e2791186255ea1546bd55876b9a4df0b9f1cd633",
    ),
    (
        include_bytes!("../../sre_search.rs"),
        "1d7364dda2da46f9237f2249b47832f4581a8f15822d907126f5b3b1591d6671",
    ),
    (
        include_bytes!("../deployment.rs"),
        "383b9bd2d261c05d4da1acc92e4559fa2ada57e5447ca27cadbb211badb94f3a",
    ),
    (
        include_bytes!("../../sre_study_checks.rs"),
        "096f7434c1e2fdf030c9edd797679ae49e43249808ecc8740845a02f2a5f3d40",
    ),
];
const BASELINE: &[(&[u8], &str)] = &[
    (
        include_bytes!("../../tsp/heuristics.rs"),
        "af7609e9ed5b256cf40439ae1e61efa78288ffd58c91af6ffbace12dccc918a0",
    ),
    (
        include_bytes!("../../tsp/heuristics/versioned_tests.rs"),
        "8c22d35f8b61169d912db9c28c15ee3f2c005d68e953cc9499c9868e8561a1a2",
    ),
    (
        include_bytes!("../../tsp/inexact_solver.rs"),
        "78cf5761141cb1e56db4c7c433db40e3d340c32e4c699b27a48b9baa46523464",
    ),
    (
        include_bytes!("../../tsp/inexact_solver/tests.rs"),
        "b8ecb43d0af380d6874765eea9cda90408750cbdc20e3d8cc987341046c1c3fa",
    ),
    (
        include_bytes!("../../experiment/readiness.rs"),
        "31204dcca60ce06efa0fe3353328db3d0b9c787b6392842ca1c95a7e90a87051",
    ),
];
const REPRESENTATIVES: &[(&str, &[u8])] = &[
    ("01", include_bytes!("raw.rs")),
    ("02", include_bytes!("reached.rs")),
    ("03", include_bytes!("views.rs")),
    ("04", include_bytes!("tree.rs")),
    ("05", include_bytes!("features.rs")),
    ("06", include_bytes!("../../sre_model/g08_06_tests.rs")),
    ("07", include_bytes!("variants.rs")),
    ("08", include_bytes!("cv.rs")),
    ("09", include_bytes!("../../sre_constrained_fit/tests.rs")),
    ("10", include_bytes!("prediction.rs")),
    ("11", include_bytes!("../../sre_search_work/tests.rs")),
    ("12", include_bytes!("../../sre_search/tests.rs")),
    ("13", include_bytes!("deployment.rs")),
    ("14", include_bytes!("../../sre_study_checks/tests.rs")),
];
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn freeze(rows: &[(&[u8], &str)]) {
    for (bytes, expected) in rows {
        assert_eq!(&hex(&identity::sha256(bytes).unwrap()), expected);
    }
}
struct OpenClock;
impl Clock for OpenClock {
    fn stop(&mut self) -> Option<StopSignal> {
        None
    }
}
fn costs(n: usize) -> Vec<Vec<u64>> {
    (0..n)
        .map(|u| (0..n).map(|v| u64::from(u != v)).collect())
        .collect()
}
fn data(
    meta: &[(&str, u32)],
    one_class: bool,
) -> (MaskedDataset, Vec<EdgeLabel>, Vec<PrimaryBase>) {
    // SOURCE: These four constant toy matrices are unrelated to study graphs.
    // n varies across the complete training metadata; raw ln(n) stays nonconstant.
    let tables = [6u32, 8, 12, 16].map(|n| {
        (
            n,
            features::FeatureTable::primary(&costs(n as usize), &mut OpenClock).unwrap(),
        )
    });
    let mut rows = Vec::new();
    let mut values = Vec::new();
    let mut labels = Vec::new();
    let mut manifest = Vec::new();
    for (i, &(base, n)) in meta.iter().enumerate() {
        manifest.push(PrimaryBase {
            base_instance: base.into(),
            instance: base.into(),
            vertices: n,
        });
        let table = &tables.iter().find(|p| p.0 == n).unwrap().1;
        for row in table.rows() {
            let [u, v] = row.endpoints();
            rows.push(EdgeRow {
                base_instance: base.into(),
                instance: base.into(),
                from: u as u32,
                to: v as u32,
            });
            assert_eq!(row.values().len(), 64);
            values.extend_from_slice(row.values());
            // SOURCE: One fabricated positive seed and two negative seeds per
            // family/size/fold, independent of feature values and any teacher.
            labels.push(if !one_class && (i / 4) % 3 == 0 {
                EdgeLabel::Some
            } else {
                EdgeLabel::No
            });
        }
    }
    (
        MaskedDataset::new(variants::feature_columns(), rows, values).unwrap(),
        labels,
        manifest,
    )
}
fn transform(fold: &str) -> TransformBinding {
    TransformBinding {
        protocol: "SRE-EVAL-0037-R1".into(),
        protocol_sha256: registry::PROTOCOL_SHA256.into(),
        registry_sha256: registry::REGISTRY_SHA256.into(),
        manifest_sha256: cv::POPULATION_SHA256.into(),
        // SOURCE: Test-only source assertion, not an authenticated source receipt.
        source_sha256: "d".repeat(64),
        fold: fold.into(),
    }
}
fn model() -> prediction::FrozenModel {
    let meta = cv::TRAINING
        .iter()
        .map(|p| (p.base_id, p.n))
        .collect::<Vec<_>>();
    let (x, y, manifest) = data(&meta, false);
    assert_eq!(x.rows().len(), cv::TRAINING_EDGES);
    let view = cv::TrainingView::new(cv::DataStage::Training, &x, &y, &manifest).unwrap();
    let bindings = cv::CvBindings::new(
        std::array::from_fn(|i| transform(&format!("cv{i}"))),
        transform("refit"),
    )
    .unwrap();
    let trained =
        match prediction::train(&view, cv::ModelKind::Sre(variants::Variant::Raw), &bindings)
            .terminal
        {
            prediction::TrainingTerminal::Trained(value) => value,
            _ => panic!("complete synthetic complete64 training fixture must fit"),
        };
    let (x, y, manifest) = data(&prediction::CALIBRATION, true);
    let calibration =
        prediction::CalibrationView::new(cv::DataStage::Calibration, &x, &y, &manifest).unwrap();
    trained.calibrate(calibration).unwrap().frozen
}
struct MockSupervisor {
    binding: deployment::SupervisorBinding,
    settlements: usize,
}
impl MockSupervisor {
    fn ready() -> Self {
        Self {
            binding: deployment::SupervisorBinding {
                implementation_sha256: [1; 32],
                source_subject_sha256: [2; 32],
                lineage_identity: [3, 4],
                process_bytes: deployment::PROCESS_BYTES,
                aggregate_bytes: deployment::PROCESS_BYTES,
                deployment_wall: deployment::allowance(Track::Work),
                work_limit: Some(work::WORK_LIMIT),
            },
            settlements: 0,
        }
    }
}
impl deployment::Supervisor for MockSupervisor {
    fn binding(&self) -> deployment::SupervisorBinding {
        self.binding.clone()
    }
    fn elapsed(&mut self) -> Duration {
        Duration::ZERO
    }
    fn checkpoint(&mut self) -> deployment::WorkerState {
        deployment::WorkerState::Ready
    }
    fn settle_operations(&mut self) -> Result<u64, deployment::WorkerState> {
        self.settlements += 1;
        Ok(0)
    }
}
fn request<'a>(
    rows: &'a [Vec<u64>],
    mapping: &'a [usize],
    method: prediction::Method,
    model: deployment::ModelAccess<'a>,
) -> deployment::Request<'a> {
    deployment::Request {
        rows,
        mapping,
        base_id: "g15-invented",
        instance_id: "g15-invented-primary",
        stage: cv::DataStage::SolverValidation,
        method,
        track: Track::Work,
        model,
    }
}

#[test]
fn g08_15_strict_all_preimages_and_routes() {
    // SOURCE: The paired Python finite route check verifies all full preimages
    // and exact patch replay. This Rust case freezes fourteen compiled bodies.
    assert_eq!(REVIEWED.len(), 14);
    freeze(REVIEWED);
}
#[test]
fn g08_15_one_complete64_to_model_to_solver_fixture() {
    let frozen = model();
    let rows = costs(6);
    let mapping = (0..6).collect::<Vec<_>>();
    let mut supervisor = MockSupervisor::ready();
    let result = deployment::deploy(
        request(
            &rows,
            &mapping,
            prediction::Method::Learned(variants::Variant::Raw),
            deployment::ModelAccess::Frozen(&frozen),
        ),
        &mut supervisor,
    );
    assert_eq!(result.outcome, deployment::Outcome::ValidatedIncumbent);
    assert!(result.frozen_inference_applied && result.guidance_applied);
    let solution = result.solution.as_ref().unwrap();
    assert_eq!(solution.cost, 6);
    assert_eq!(
        solution.order.iter().copied().collect::<BTreeSet<_>>(),
        BTreeSet::from([0, 1, 2, 3, 4, 5])
    );
    assert_eq!(
        result.raw_predictions.unwrap().kind,
        prediction::ArtifactKind::RawScores
    );
    assert_eq!(
        result.calibrated_predictions.unwrap().kind,
        prediction::ArtifactKind::CalibratedScores
    );
    assert!(result.work.used <= work::WORK_LIMIT && result.work.currently_reserved == 0);
    assert!(result.operations_settled && supervisor.settlements == 1);
    assert!(result.requires_g10_post_return_retirement && !result.qualification_accepted);
    println!(
        "SOURCE: synthetic G15 model identities {:?}",
        result.model_identities
    );
}
#[test]
fn g08_15_raw_calibrated_typed_failure_roundtrip() {
    use crate::loomlab::sre_constrained_fit as fit;
    // SOURCE: Keep the actual coordinator result; no change to shared helpers.
    fn calibrate(controlled: bool) -> prediction::CalibrationResult {
        let meta = cv::TRAINING
            .iter()
            .map(|p| (p.base_id, p.n))
            .collect::<Vec<_>>();
        let (x, y, manifest) = data(&meta, false);
        let view = cv::TrainingView::new(cv::DataStage::Training, &x, &y, &manifest).unwrap();
        let bindings = cv::CvBindings::new(
            std::array::from_fn(|i| transform(&format!("cv{i}"))),
            transform("refit"),
        )
        .unwrap();
        let trained =
            match prediction::train(&view, cv::ModelKind::Sre(variants::Variant::Raw), &bindings)
                .terminal
            {
                prediction::TrainingTerminal::Trained(value) => value,
                _ => {
                    panic!("C434-F01 valid synthetic Raw training must precede calibration witness")
                }
            };
        let before = match trained.fitted_model() {
            prediction::FittedModel::Sre(value) => value.model().to_text(),
            _ => panic!("C434-F01 expected trained SRE Raw"),
        };
        let (cx, cy, cm) = data(&prediction::CALIBRATION, !controlled);
        assert_eq!(cx.rows().len(), 4580);
        if controlled {
            assert!(cy.iter().any(|y| *y == EdgeLabel::Some));
            assert!(cy.iter().any(|y| *y == EdgeLabel::No));
        } else {
            assert!(cy.iter().all(|y| *y == EdgeLabel::No));
        }
        let calibration =
            prediction::CalibrationView::new(cv::DataStage::Calibration, &cx, &cy, &cm).unwrap();
        let mut observed = 0;
        let result = if controlled {
            let mut refuse = |_| {
                observed += 1;
                fit::FitSignal::ControlledResourceRefusal
            };
            trained
                .calibrate_with_monitor(
                    calibration,
                    &mut fit::FitMonitor::with_observer(&mut refuse),
                )
                .unwrap()
        } else {
            trained.calibrate(calibration).unwrap()
        };
        if controlled {
            assert!(
                observed > 0,
                "C434-F01 actual calibration observer must be reached"
            );
        }
        let after = match result.frozen.fitted_model() {
            prediction::FittedModel::Sre(value) => value.model().to_text(),
            _ => panic!("C434-F01 calibration must retain the SRE model"),
        };
        assert_eq!(
            after, before,
            "C434-F01 calibration cannot refit trained parameters"
        );
        let expected = if controlled {
            fit::CalibrationStatus::IdentityResourceRefusal
        } else {
            fit::CalibrationStatus::IdentityOneClass
        };
        let opposite = if controlled {
            fit::CalibrationStatus::IdentityOneClass
        } else {
            fit::CalibrationStatus::IdentityResourceRefusal
        };
        let batch = &result.predictions;
        assert_eq!(
            batch.calibration_status(),
            expected,
            "C434-F01 actual coordinator terminal status"
        );
        assert_ne!(batch.calibration_status(), opposite);
        assert_eq!(result.frozen.calibration().status(), expected);
        let parameters = result.frozen.calibration().parameters();
        assert_eq!((parameters.slope, parameters.intercept), (1.0, 0.0));
        assert_eq!(batch.kind(), cv::ModelKind::Sre(variants::Variant::Raw));
        assert_eq!(
            batch.raw_identity().kind,
            prediction::ArtifactKind::RawScores
        );
        assert_eq!(
            batch.calibrated_identity().kind,
            prediction::ArtifactKind::CalibratedScores
        );
        assert_eq!(
            batch.calibrator_identity(),
            result.frozen.calibrator_identity()
        );
        assert_eq!(
            batch.calibrator_identity().kind,
            prediction::ArtifactKind::Calibrator
        );
        assert_eq!(batch.model_identities(), result.frozen.identities());
        let ids = batch.model_identities();
        assert_eq!(ids.model.kind, prediction::ArtifactKind::Model);
        assert_eq!(
            ids.preprocessor.kind,
            prediction::ArtifactKind::Preprocessor
        );
        assert_ne!(ids.model.sha256, [0; 32]);
        assert_ne!(ids.preprocessor.sha256, [0; 32]);
        assert_eq!(ids.source_sha256, "d".repeat(64));
        assert_eq!(
            ids.feature_schema_sha256,
            features::schema_digest().unwrap()
        );
        let mut expected_edges = cx.rows().to_vec();
        expected_edges.sort();
        assert_eq!(batch.rows().len(), expected_edges.len());
        for (row, edge) in batch.rows().iter().zip(&expected_edges) {
            assert_eq!(
                &row.edge, edge,
                "C434-F01 complete actual calibration row relation"
            );
            assert!(row.z_raw.is_finite() && row.z_cal.is_finite());
            assert_eq!(row.z_raw.to_bits(), row.z_cal.to_bits());
            assert!(row.p_raw.is_finite() && (0.0..=1.0).contains(&row.p_raw));
            assert_eq!(row.p_raw.to_bits(), row.p_cal.to_bits());
        }
        // SOURCE: A real frozen inference product reaches its deployment consumer.
        let rows = costs(6);
        let mapping = (0..6).collect::<Vec<_>>();
        let table = features::FeatureTable::primary(&rows, &mut OpenClock).unwrap();
        let inference = result
            .frozen
            .predict_table(
                cv::DataStage::SolverValidation,
                "g15-invented",
                "g15-invented-primary",
                &table,
            )
            .unwrap();
        assert_eq!(inference.rows().len(), 15);
        assert_eq!(inference.calibration_status(), expected);
        assert_eq!(inference.model_identities(), result.frozen.identities());
        assert_eq!(
            inference.calibrator_identity(),
            result.frozen.calibrator_identity()
        );
        assert!(
            inference
                .rows()
                .iter()
                .all(|r| r.z_raw.to_bits() == r.z_cal.to_bits()
                    && r.p_raw.to_bits() == r.p_cal.to_bits())
        );
        let mut supervisor = MockSupervisor::ready();
        let deployed = deployment::deploy(
            request(
                &rows,
                &mapping,
                prediction::Method::Learned(variants::Variant::Raw),
                deployment::ModelAccess::Frozen(&result.frozen),
            ),
            &mut supervisor,
        );
        assert_eq!(deployed.outcome, deployment::Outcome::ValidatedIncumbent);
        assert_eq!(deployed.solution.as_ref().unwrap().cost, 6);
        assert!(deployed.frozen_inference_applied && deployed.guidance_applied);
        assert_eq!(
            deployed.model_identities.as_ref(),
            Some(result.frozen.identities())
        );
        assert_eq!(deployed.raw_predictions, Some(inference.raw_identity()));
        assert_eq!(
            deployed.calibrated_predictions,
            Some(inference.calibrated_identity())
        );
        assert!(deployed.operations_settled && supervisor.settlements == 1);
        assert!(!deployed.qualification_accepted && deployed.requires_g10_post_return_retirement);
        result
    }
    let one_class = calibrate(false);
    let resource = calibrate(true);
    assert_ne!(
        one_class.predictions.calibrator_identity(),
        resource.predictions.calibrator_identity()
    );
    // SOURCE: Preserve the three pure policy assertions as additional controls.
    let context = |phase, failure| checks::FailureContext {
        phase,
        failure,
        admitted_inputs_valid: true,
        frozen_raw_valid: true,
        controlled_retirement: true,
    };
    let identity = checks::failure_policy(context(
        checks::FailurePhase::CalibrationFit,
        checks::Failure::OneClass,
    ))
    .unwrap();
    assert_eq!(identity.calibration_parameters(), Some((1, 0)));
    let local = checks::failure_policy(context(
        checks::FailurePhase::FinalRefit,
        checks::Failure::Optimizer(checks::OptimizerFailure::NonConvergence),
    ))
    .unwrap();
    assert!(local.descriptive_nn_only());
    let stop = checks::failure_policy(context(
        checks::FailurePhase::FrozenInference,
        checks::Failure::Optimizer(checks::OptimizerFailure::NonFinite),
    ))
    .unwrap();
    assert!(stop.quarantine());
}
#[test]
fn g08_15_no_CI_teacher_or_metadata_in_deployment_closure() {
    // SOURCE: This guards the public no-label inference signature and a cold
    // NN caller. It is not a proof of the full process/caller custody closure.
    let _: fn(
        &prediction::FrozenModel,
        cv::DataStage,
        &str,
        &str,
        &features::FeatureTable,
    ) -> Result<prediction::PredictionBatch, prediction::Error> =
        prediction::FrozenModel::predict_table;
    let rows = costs(6);
    let mapping = (0..6).collect::<Vec<_>>();
    let result = deployment::deploy(
        request(
            &rows,
            &mapping,
            prediction::Method::Nn,
            deployment::ModelAccess::NotRequired,
        ),
        &mut MockSupervisor::ready(),
    );
    assert_eq!(result.outcome, deployment::Outcome::ValidatedIncumbent);
    assert!(result.model_identities.is_none() && !result.frozen_inference_applied);
    assert!(!result.qualification_accepted);
}
#[test]
fn g08_15_unchanged_v1_v2_regression_expectations() {
    // SOURCE: Preserve exact committed expectations. Existing owning native
    // regressions, including the inherited nonpass, remain separate run gates.
    freeze(BASELINE);
}
#[test]
fn g08_15_exact_atomic_representation_selection_plan() {
    // SOURCE: Representatives freeze reviewed owner/file metadata. The complete
    // qualified selection union and runtime discovery remain external gates.
    let active = if cfg!(feature = "loomlab-atomic-metric-pilot") {
        "A"
    } else {
        "R"
    };
    let mut owners = BTreeSet::new();
    for line in include_str!("g08_15_owning.tsv").lines() {
        let fields = line.split('|').collect::<Vec<_>>();
        assert_eq!(fields.len(), 4);
        if fields[1] != active {
            continue;
        }
        let bytes = REPRESENTATIVES.iter().find(|p| p.0 == fields[0]).unwrap().1;
        assert_eq!(hex(&identity::sha256(bytes).unwrap()), fields[3]);
        assert!(
            std::str::from_utf8(bytes)
                .unwrap()
                .contains(&format!("fn {}(", fields[2]))
        );
        assert!(owners.insert(fields[0]));
    }
    assert_eq!(owners.len(), 14);
}
#[test]
fn g08_15_drift_and_stale_artifact_refusals() {
    let mut bytes = REVIEWED[0].0.to_vec();
    bytes[0] ^= 1;
    assert_ne!(hex(&identity::sha256(&bytes).unwrap()), REVIEWED[0].1);
    let rows = costs(6);
    let mapping = (0..6).collect::<Vec<_>>();
    let mut bad = MockSupervisor::ready();
    bad.binding.source_subject_sha256 = [0; 32];
    let result = deployment::deploy(
        request(
            &rows,
            &mapping,
            prediction::Method::Nn,
            deployment::ModelAccess::NotRequired,
        ),
        &mut bad,
    );
    assert!(result.solution.is_none());
    assert_eq!(
        result.first_status.unwrap().cause,
        deployment::Cause::SupervisorBinding
    );
    let absent = deployment::deploy(
        request(
            &rows,
            &mapping,
            prediction::Method::Learned(variants::Variant::Raw),
            deployment::ModelAccess::NotRequired,
        ),
        &mut MockSupervisor::ready(),
    );
    assert!(absent.solution.is_none());
    assert_eq!(
        absent.first_status.unwrap().cause,
        deployment::Cause::MissingFrozenArtifact
    );
    // SOURCE: Valid live Raw artifact and matching consumer must succeed first.
    let frozen = model();
    let mut matching = MockSupervisor::ready();
    let positive = deployment::deploy(
        request(
            &rows,
            &mapping,
            prediction::Method::Learned(variants::Variant::Raw),
            deployment::ModelAccess::Frozen(&frozen),
        ),
        &mut matching,
    );
    assert_eq!(
        positive.outcome,
        deployment::Outcome::ValidatedIncumbent,
        "C434-F01 matching supplied Raw artifact must reach the consumer"
    );
    assert_eq!(positive.solution.as_ref().unwrap().cost, 6);
    assert!(positive.frozen_inference_applied && positive.guidance_applied);
    assert_eq!(
        positive.model_identities.as_ref(),
        Some(frozen.identities())
    );
    assert_eq!(
        positive.raw_predictions.unwrap().kind,
        prediction::ArtifactKind::RawScores
    );
    assert_eq!(
        positive.calibrated_predictions.unwrap().kind,
        prediction::ArtifactKind::CalibratedScores
    );
    assert!(positive.operations_settled && matching.settlements == 1);
    // SOURCE: Same object/inputs/stage/track/binding; only requested variant differs.
    let mut incompatible = MockSupervisor::ready();
    let rejected = deployment::deploy(
        request(
            &rows,
            &mapping,
            prediction::Method::Learned(variants::Variant::Full),
            deployment::ModelAccess::Frozen(&frozen),
        ),
        &mut incompatible,
    );
    assert_eq!(
        rejected.outcome,
        deployment::Outcome::GlobalStop,
        "C434-F01 supplied incompatible frozen kind is immutable integrity"
    );
    assert!(matches!(
        rejected.integrity_override.as_ref().unwrap().cause,
        deployment::Cause::FrozenIntegrity(prediction::Error::Input(
            "deployment frozen method identity"
        ))
    ));
    assert!(rejected.solution.is_none() && !rejected.nn_descriptive_fallback);
    assert!(
        rejected.model_identities.is_none()
            && rejected.raw_predictions.is_none()
            && rejected.calibrated_predictions.is_none()
    );
    assert!(!rejected.frozen_inference_applied && !rejected.guidance_applied);
    assert_eq!(rejected.work.used, 0);
    assert!(rejected.operations_settled && incompatible.settlements == 1);
    assert!(!rejected.qualification_accepted && rejected.requires_g10_post_return_retirement);
}
