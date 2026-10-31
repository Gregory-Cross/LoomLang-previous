//! SOURCE: Invented costs, private clocks and worker faults only. No study labels.
use super::*;
use crate::loomlab::sre_study::variants::{self, Variant};
use std::cell::Cell;
use std::rc::Rc;

struct TestTime {
    value: Duration,
    delays: [Duration; PHASES],
    phase: Rc<Cell<Option<Phase>>>,
    calls: usize,
    expire: Option<(Phase, usize, Duration)>,
}
impl TimeSource for TestTime {
    fn now(&mut self) -> Duration {
        self.calls += 1;
        if let Some((phase, call, value)) = self.expire {
            if self.phase.get() == Some(phase) && self.calls >= call {
                self.value = self.value.max(value);
            }
        }
        self.value
    }
    fn edge(&mut self, phase: Phase, entering: bool) {
        if entering {
            self.phase.set(Some(phase));
            self.calls = 0;
        } else {
            self.value += self.delays[phase as usize];
        }
    }
}
struct Probe {
    binding: SupervisorBinding,
    phase: Rc<Cell<Option<Phase>>>,
    fail: Option<Phase>,
    outstanding: u64,
    settlements: usize,
}
impl Supervisor for Probe {
    fn binding(&self) -> SupervisorBinding {
        self.binding.clone()
    }
    fn elapsed(&mut self) -> Duration {
        Duration::ZERO
    }
    fn checkpoint(&mut self) -> WorkerState {
        if self.fail.is_some() && self.fail == self.phase.get() {
            WorkerState::Uncontrolled
        } else {
            WorkerState::Ready
        }
    }
    fn settle_operations(&mut self) -> Result<u64, WorkerState> {
        self.settlements += 1;
        Ok(self.outstanding)
    }
}
fn fixtures(track: Track) -> (TestTime, Probe) {
    let phase = Rc::new(Cell::new(None));
    let clock = TestTime {
        value: Duration::ZERO,
        delays: [Duration::ZERO; PHASES],
        phase: phase.clone(),
        calls: 0,
        expire: None,
    };
    let probe = Probe {
        binding: SupervisorBinding {
            implementation_sha256: [1; 32],
            source_subject_sha256: [2; 32],
            lineage_identity: [3, 4],
            process_bytes: PROCESS_BYTES,
            aggregate_bytes: PROCESS_BYTES,
            deployment_wall: allowance(track),
            work_limit: (track == Track::Work).then_some(2000),
        },
        phase,
        fail: None,
        outstanding: 0,
        settlements: 0,
    };
    (clock, probe)
}
fn costs(n: usize) -> Vec<Vec<u64>> {
    (0..n)
        .map(|u| (0..n).map(|v| u64::from(u != v)).collect())
        .collect()
}
fn request<'a>(
    rows: &'a [Vec<u64>],
    mapping: &'a [usize],
    method: prediction::Method,
    track: Track,
) -> Request<'a> {
    Request {
        rows,
        mapping,
        base_id: "g13-invented",
        instance_id: "g13-invented-primary",
        stage: cv::DataStage::SolverValidation,
        method,
        track,
        model: if matches!(method, prediction::Method::Learned(_)) {
            ModelAccess::Unavailable(prediction::UnavailableReason::SelectedRefitFailed)
        } else {
            ModelAccess::NotRequired
        },
    }
}
fn check(report: &Report, track: Track) {
    assert_eq!(
        report.work.used,
        report.work.completed + report.work.retired + report.work.currently_reserved
    );
    assert_eq!(report.work.currently_reserved, 0);
    if track == Track::Work {
        assert!(report.work.used <= 2000);
    }
    assert!(report.requires_g10_post_return_retirement);
    assert!(!report.qualification_accepted);
    assert_eq!(report.supervisor_binding.process_bytes, PROCESS_BYTES);
    assert_eq!(report.supervisor_binding.aggregate_bytes, PROCESS_BYTES);
}

// SOURCE: Only the public population-ID/size metadata is reused. Every numeric
// feature and every label below is fabricated qualification data, not a study
// graph, teacher label, observation or final/held-out value. No fit is performed
// by deployment; this constructs a frozen toy baseline before the controller.
fn toy_frozen_baseline() -> prediction::FrozenModel {
    toy_frozen(cv::ModelKind::Nn)
}
fn toy_frozen(kind: cv::ModelKind) -> prediction::FrozenModel {
    use crate::loomlab::sre_model::preprocess::{MaskedDataset, PrimaryBase, TransformBinding};
    use crate::loomlab::sre_model::{EdgeLabel, EdgeRow};
    fn data(
        meta: &[(&str, u32)],
        one_class: bool,
        sre: bool,
    ) -> (MaskedDataset, Vec<EdgeLabel>, Vec<PrimaryBase>) {
        let mut edges = Vec::new();
        let mut values = Vec::new();
        let mut labels = Vec::new();
        let mut manifest = Vec::new();
        for (i, &(base, n)) in meta.iter().enumerate() {
            manifest.push(PrimaryBase {
                base_instance: base.into(),
                instance: base.into(),
                vertices: n,
            });
            for u in 0..n {
                for v in u + 1..n {
                    edges.push(EdgeRow {
                        base_instance: base.into(),
                        instance: base.into(),
                        from: u,
                        to: v,
                    });
                    let mut row = [Some(0.0); 64];
                    if sre {
                        // Invented within-primary variation: every complete n>=6
                        // primary contains u=0 and u=1 in every training fold.
                        // Only SRE data vary; the original Nn fixture stays zero.
                        row[0] = Some(f64::from(u));
                    }
                    values.extend(row);
                    // SRE only: each fold contains three seeds per family/size.
                    // Give one of those three a fabricated positive label for
                    // every edge, independent of its varying feature values.
                    // Nn retains the original per-edge/per-index labels.
                    let positive = if sre {
                        (i / 4) % 3 == 0
                    } else {
                        (u + v + i as u32) % 2 == 0
                    };
                    labels.push(if !one_class && positive {
                        EdgeLabel::Some
                    } else {
                        EdgeLabel::No
                    });
                }
            }
        }
        (
            MaskedDataset::new(variants::feature_columns(), edges, values).unwrap(),
            labels,
            manifest,
        )
    }
    fn binding(fold: &str) -> TransformBinding {
        TransformBinding {
            protocol: "SRE-EVAL-0037-R1".into(),
            protocol_sha256: crate::loomlab::sre_study::registry::PROTOCOL_SHA256.into(),
            registry_sha256: crate::loomlab::sre_study::registry::REGISTRY_SHA256.into(),
            manifest_sha256: "c".repeat(64),
            source_sha256: "d".repeat(64),
            fold: fold.into(),
        }
    }
    let meta = cv::TRAINING
        .iter()
        .map(|p| (p.base_id, p.n))
        .collect::<Vec<_>>();
    let (x, y, m) = data(&meta, false, matches!(kind, cv::ModelKind::Sre(_)));
    let view = cv::TrainingView::new(cv::DataStage::Training, &x, &y, &m).unwrap();
    let bindings = cv::CvBindings::new(
        std::array::from_fn(|i| binding(&format!("cv{i}"))),
        binding("refit"),
    )
    .unwrap();
    let trained = match prediction::train(&view, kind, &bindings).terminal {
        prediction::TrainingTerminal::Trained(value) => value,
        _ => panic!("fabricated constant-input baseline fixture must fit"),
    };
    let (x, y, m) = data(
        &prediction::CALIBRATION,
        true,
        matches!(kind, cv::ModelKind::Sre(_)),
    );
    trained
        .calibrate(
            prediction::CalibrationView::new(cv::DataStage::Calibration, &x, &y, &m).unwrap(),
        )
        .unwrap()
        .frozen
}

#[test]
fn g08_13_cold_phase_timer_includes_features_and_cleanup() {
    let rows = costs(6);
    let mapping = (0..6).collect::<Vec<_>>();
    let (mut clock, mut probe) = fixtures(Track::Wall);
    for (i, value) in clock.delays.iter_mut().enumerate() {
        *value = Duration::from_millis((i as u64 + 1) * 10);
    }
    let report = run(
        request(&rows, &mapping, prediction::Method::Nn, Track::Wall),
        &mut probe,
        &mut clock,
        &mut Production,
    );
    check(&report, Track::Wall);
    assert_eq!(report.elapsed, Duration::from_millis(450));
    assert_eq!(
        report.phases[Phase::Features as usize].elapsed,
        Duration::from_millis(30)
    );
    assert_eq!(
        report.phases[Phase::Cleanup as usize].elapsed,
        Duration::from_millis(80)
    );
    assert_eq!(
        report.phases[Phase::CanonicalFallback as usize].work_before,
        0
    );
    assert_eq!(
        report.phases[Phase::CanonicalFallback as usize].work_after,
        13
    );
    assert_eq!(report.outcome, Outcome::ValidatedIncumbent);
    assert_eq!(probe.settlements, 1);
}

#[test]
#[allow(non_snake_case)]
fn g08_13_WORK2000_vs_WALL_uncapped_same_meter() {
    let rows = costs(20);
    let mapping = (0..20).collect::<Vec<_>>();
    let mut used = Vec::new();
    for track in [Track::Work, Track::Wall] {
        let (mut clock, mut probe) = fixtures(track);
        let report = run(
            request(&rows, &mapping, prediction::Method::None, track),
            &mut probe,
            &mut clock,
            &mut Production,
        );
        check(&report, track);
        assert_eq!(report.outcome, Outcome::ValidatedIncumbent);
        assert_eq!(
            report.receipt_operations.validation_calls,
            report.work.used_by_event[work::Event::TourShape as usize]
        );
        assert_eq!(report.solution.as_ref().unwrap().cost, 20);
        used.push(report.work.used);
    }
    assert!(used[0] <= 2000);
    assert!(used[1] > 2000);
}

#[test]
#[allow(non_snake_case)]
fn g08_13_Vminus1_fallback_unavailable() {
    // SOURCE: A private worker-refusal fixture tests controller routing, not a
    // changed production cap. Exact V-1 native meter ownership stays in G08-11.
    struct InitialAllowance {
        available: u64,
        n: usize,
    }
    impl InitialWorker for InitialAllowance {
        fn initialize(
            &mut self,
            core: &mut SearchCore<'_, '_>,
            clock: &mut impl work::Clock,
        ) -> Result<(), work::Failure> {
            if self.available < work::validation_units(self.n).unwrap() {
                return Err(work::Failure {
                    phase: work::Phase::CanonicalFallback,
                    cause: work::Cause::WorkLimit,
                    action: work::Action::Unavailable,
                });
            }
            core.initialize(clock)
        }
    }
    let rows = costs(6);
    let mapping = (0..6).collect::<Vec<_>>();
    let (mut clock, mut probe) = fixtures(Track::Work);
    let mut worker = InitialAllowance {
        available: 12,
        n: 6,
    };
    let report = run(
        request(&rows, &mapping, prediction::Method::None, Track::Work),
        &mut probe,
        &mut clock,
        &mut worker,
    );
    check(&report, Track::Work);
    assert_eq!(report.outcome, Outcome::Unavailable);
    assert_eq!(report.work.used, 0);
    assert!(report.solution.is_none());
    assert!(report.last_valid_incumbent.is_none());
    assert_eq!(report.phases[Phase::Features as usize].attempts, 0);
    assert!(matches!(
        report.first_status.unwrap().cause,
        Cause::Work(work::Failure {
            cause: work::Cause::WorkLimit,
            ..
        })
    ));
    let (mut clock, mut probe) = fixtures(Track::Work);
    clock.delays[Phase::Inference as usize] = Duration::from_secs(30);
    let report = run(
        request(&rows, &mapping, prediction::Method::None, Track::Work),
        &mut probe,
        &mut clock,
        &mut InitialAllowance {
            available: 13,
            n: 6,
        },
    );
    assert_eq!(report.work.used, 13);
    assert!(report.solution.is_some());
}

#[test]
fn g08_13_late_feature_inference_validation_result_discard() {
    let rows = costs(6);
    let mapping = (0..6).collect::<Vec<_>>();
    for phase in [Phase::Features, Phase::Inference] {
        let (mut clock, mut probe) = fixtures(Track::Wall);
        clock.delays[phase as usize] = Duration::from_secs(3);
        let report = run(
            request(&rows, &mapping, prediction::Method::Nn, Track::Wall),
            &mut probe,
            &mut clock,
            &mut Production,
        );
        check(&report, Track::Wall);
        assert_eq!(report.work.used, 13);
        assert_eq!(report.phases[phase as usize].accepted, 0);
        assert!(!report.frozen_inference_applied);
        assert!(report.raw_predictions.is_none());
        assert!(!report.guidance_applied);
        assert_eq!(report.solution.as_ref().unwrap().cost, 6);
    }
    let (mut clock, mut probe) = fixtures(Track::Wall);
    clock.expire = Some((Phase::CanonicalFallback, 4, Duration::from_secs(2)));
    let report = run(
        request(&rows, &mapping, prediction::Method::None, Track::Wall),
        &mut probe,
        &mut clock,
        &mut Production,
    );
    assert_eq!(report.outcome, Outcome::Unavailable);
    assert!(report.solution.is_none());
    assert_eq!(report.work.used, 13);
    assert!(report.work.completed < 13);
    assert!(report.work.retired > 0);
    assert_eq!(report.work.currently_reserved, 0);
    // The same generic phase gate must discard an actual frozen prediction
    // product. Separately, wrong-model integrity must win over simultaneous
    // lateness, so a foreign artifact cannot be hidden as a deadline fallback.
    let frozen = toy_frozen_baseline();
    struct Unlimited;
    impl work::Clock for Unlimited {
        fn stop(&mut self) -> Option<work::StopSignal> {
            None
        }
    }
    let table = features::FeatureTable::primary(&rows, &mut Unlimited).unwrap();
    let (mut clock, mut probe) = fixtures(Track::Wall);
    clock.delays[Phase::Inference as usize] = Duration::from_secs(3);
    let mut runtime = Runtime {
        clock: &mut clock,
        supervisor: &mut probe,
        limit: Duration::from_secs(2),
        local_last: Duration::ZERO,
        outer_last: Duration::ZERO,
        now: Duration::ZERO,
        phase: Phase::Inference,
        records: std::array::from_fn(|_| PhaseRecord::default()),
        global: None,
        controlled: false,
        settling: false,
    };
    let mark = runtime.begin(Phase::Inference, 13).unwrap();
    let product = frozen
        .predict_table(
            cv::DataStage::SolverValidation,
            "g13-invented",
            "g13-invented-primary",
            &table,
        )
        .map_err(Cause::FrozenIntegrity);
    assert!(product.is_ok());
    assert!(matches!(
        runtime.end(mark, 13, product),
        Err(Incident {
            cause: Cause::Deadline,
            ..
        })
    ));
    assert_eq!(runtime.records[Phase::Inference as usize].accepted, 0);
    let (mut clock, mut probe) = fixtures(Track::Wall);
    clock.delays[Phase::Inference as usize] = Duration::from_secs(3);
    let mut wrong = request(
        &rows,
        &mapping,
        prediction::Method::Learned(Variant::Raw),
        Track::Wall,
    );
    wrong.model = ModelAccess::Frozen(&frozen);
    let report = run(wrong, &mut probe, &mut clock, &mut Production);
    assert_eq!(report.outcome, Outcome::GlobalStop);
    assert!(report.solution.is_none());
    assert!(!report.nn_descriptive_fallback);
    assert!(matches!(
        report.integrity_override.unwrap().cause,
        Cause::FrozenIntegrity(_)
    ));
}

#[test]
fn g08_13_last_valid_incumbent_and_overrun() {
    let rows = costs(6);
    let mapping = (0..6).collect::<Vec<_>>();
    let (mut clock, mut probe) = fixtures(Track::Work);
    clock.expire = Some((Phase::Search, 4, Duration::from_secs(30)));
    clock.delays[Phase::Cleanup as usize] = Duration::from_secs(1);
    let report = run(
        request(&rows, &mapping, prediction::Method::None, Track::Work),
        &mut probe,
        &mut clock,
        &mut Production,
    );
    check(&report, Track::Work);
    assert_eq!(report.overrun, Duration::from_secs(1));
    assert_eq!(report.solution.as_ref().unwrap().cost, 6);
    assert_eq!(report.work.used, 13);
    assert!(report.first_status.is_some());
    assert!(report.operations_settled);
    // Uncontrolled worker/cleanup faults override a local result, never become NN.
    for fault in [Phase::Search, Phase::Cleanup] {
        let (mut clock, mut probe) = fixtures(Track::Wall);
        if fault == Phase::Cleanup {
            probe.outstanding = 1;
        } else {
            probe.fail = Some(fault);
        }
        let report = run(
            request(&rows, &mapping, prediction::Method::None, Track::Wall),
            &mut probe,
            &mut clock,
            &mut Production,
        );
        assert_eq!(report.outcome, Outcome::GlobalStop);
        assert!(report.solution.is_none());
        assert!(report.integrity_override.is_some());
    }
}

#[test]
#[allow(non_snake_case)]
fn g08_13_zero_WORK_phases_still_timed() {
    let rows = costs(6);
    let mapping = (0..6).collect::<Vec<_>>();
    let (mut clock, mut probe) = fixtures(Track::Wall);
    clock.delays = [Duration::from_millis(1); PHASES];
    let report = run(
        request(&rows, &mapping, prediction::Method::Nn, Track::Wall),
        &mut probe,
        &mut clock,
        &mut Production,
    );
    for phase in [
        Phase::Features,
        Phase::Inference,
        Phase::Ordering,
        Phase::ReceiptExport,
        Phase::Cleanup,
        Phase::Reporting,
    ] {
        let record = &report.phases[phase as usize];
        assert_eq!(record.elapsed, Duration::from_millis(1));
        assert_eq!(record.work_before, record.work_after);
    }
    assert!(report.receipt_operations.seen_initializations > 0);
    assert!(report.search.starts_hashed > 0);
    assert_eq!(
        report.phases[Phase::Cleanup as usize].work_before,
        report.work.used
    );
}

#[test]
fn g08_13_no_cross_arm_cache() {
    let rows = costs(6);
    let mapping = (0..6).collect::<Vec<_>>();
    for late in [false, true] {
        let (mut clock, mut probe) = fixtures(Track::Wall);
        if late {
            clock.delays[Phase::Features as usize] = Duration::from_secs(3);
        }
        let report = run(
            request(&rows, &mapping, prediction::Method::Nn, Track::Wall),
            &mut probe,
            &mut clock,
            &mut Production,
        );
        assert_eq!(report.phases[Phase::Features as usize].attempts, 1);
        assert_eq!(
            report.phases[Phase::CanonicalFallback as usize].work_before,
            0
        );
        assert_eq!(
            report.phases[Phase::Features as usize].accepted,
            u64::from(!late)
        );
        assert_eq!(report.guidance_applied, !late);
    }
}

#[test]
fn g08_13_all_methods_same_core_caps() {
    let rows = costs(6);
    let mapping = (0..6).collect::<Vec<_>>();
    let methods = variants::VARIANTS
        .into_iter()
        .map(prediction::Method::Learned)
        .chain([
            prediction::Method::Nn,
            prediction::Method::AlphaBaseline,
            prediction::Method::None,
            prediction::Method::Random,
        ]);
    for method in methods {
        let (mut clock, mut probe) = fixtures(Track::Work);
        let report = run(
            request(&rows, &mapping, method, Track::Work),
            &mut probe,
            &mut clock,
            &mut Production,
        );
        check(&report, Track::Work);
        assert_eq!(report.outcome, Outcome::ValidatedIncumbent);
        assert_eq!(report.supervisor_binding.work_limit, Some(2000));
        assert_eq!(
            report.supervisor_binding.deployment_wall,
            Duration::from_secs(30)
        );
        let (mut clock, mut probe) = fixtures(Track::Work);
        probe.binding.process_bytes += 1;
        let report = run(
            request(&rows, &mapping, method, Track::Work),
            &mut probe,
            &mut clock,
            &mut Production,
        );
        assert_eq!(report.outcome, Outcome::GlobalStop);
        assert_eq!(report.work.used, 0);
    }
}

#[test]
#[allow(non_snake_case)]
fn g08_13_model_failure_NN_descriptive_only() {
    let rows = costs(6);
    let mapping = (0..6).collect::<Vec<_>>();
    let (mut clock, mut probe) = fixtures(Track::Work);
    let report = run(
        request(
            &rows,
            &mapping,
            prediction::Method::Learned(Variant::Full),
            Track::Work,
        ),
        &mut probe,
        &mut clock,
        &mut Production,
    );
    assert_eq!(report.effective_method, prediction::Method::Nn);
    assert!(report.nn_descriptive_fallback);
    assert_eq!(
        report.model_failure,
        Some(prediction::UnavailableReason::SelectedRefitFailed)
    );
    assert!(!report.frozen_inference_applied);
    assert!(report.raw_predictions.is_none());
    assert!(!report.qualification_accepted);
    let (mut clock, mut probe) = fixtures(Track::Work);
    let mut missing = request(
        &rows,
        &mapping,
        prediction::Method::Learned(Variant::Full),
        Track::Work,
    );
    missing.model = ModelAccess::NotRequired;
    let report = run(missing, &mut probe, &mut clock, &mut Production);
    assert_eq!(report.outcome, Outcome::GlobalStop);
    assert!(!report.nn_descriptive_fallback);
}

#[test]
fn g08_13_r1_optional_cutoff_preserves_timely_incumbent() {
    let rows = costs(6);
    let mapping = (0..6).collect::<Vec<_>>();
    for track in [Track::Wall, Track::Work] {
        // Actual required-stage cancellation: no optional receipt was entered.
        let (mut clock, mut probe) = fixtures(track);
        clock.expire = Some((Phase::Features, 4, allowance(track)));
        let report = run(
            request(&rows, &mapping, prediction::Method::Nn, track),
            &mut probe,
            &mut clock,
            &mut Production,
        );
        check(&report, track);
        assert_eq!(report.outcome, Outcome::Unavailable);
        assert!(report.solution.is_none());
        assert_eq!(report.last_valid_incumbent.as_ref().unwrap().cost, 6);
        let feature = report.feature_report.as_ref().expect("required leaf ran");
        assert!(feature.cleanup_complete);
        assert!(feature.groups.iter().all(|g| !g.started
            && matches!(
                g.status,
                features::GroupStatus::Unstarted(features::Cause::RequiredFailure)
            )));
        assert!(matches!(
            report.first_status.unwrap().cause,
            Cause::RequiredFeature(_)
        ));
        assert_eq!(probe.settlements, 1);
        // Present-source clock read22 expires after the first optional product.
        // It is a source-bound qualification trace, never an external ABI.
        for read in [21, 22] {
            let (mut clock, mut probe) = fixtures(track);
            clock.expire = Some((Phase::Features, read, allowance(track)));
            let report = run(
                request(&rows, &mapping, prediction::Method::Nn, track),
                &mut probe,
                &mut clock,
                &mut Production,
            );
            check(&report, track);
            let feature = report.feature_report.as_ref().expect("feature leaf ran");
            assert!(feature.cleanup_complete);
            assert!(feature.groups.iter().any(|g| g.started
                || !matches!(
                    g.status,
                    features::GroupStatus::Unstarted(features::Cause::RequiredFailure)
                )));
            println!(
                "SOURCE J69-R01 optional cutoff read={read}, track={track:?}, outcome={:?}, work={}",
                report.outcome, report.work.used
            );
            assert_eq!(
                report.outcome,
                Outcome::ValidatedIncumbent,
                "J69-R01: optional cutoff must retain the timely receipt"
            );
            assert_eq!(report.solution.as_ref().unwrap().cost, 6);
            assert_eq!(report.work.used, 13);
            assert_eq!(report.phases[Phase::Features as usize].accepted, 0);
            assert!(!report.guidance_applied);
            assert!(!report.frozen_inference_applied);
            assert_eq!(probe.settlements, 1);
        }
    }
}

#[test]
fn g08_13_r1_frozen_identity_precedes_all_local_exits() {
    let rows = costs(6);
    let mapping = (0..6).collect::<Vec<_>>();
    let matching = toy_frozen(cv::ModelKind::Sre(Variant::Raw));
    match matching.fitted_model() {
        prediction::FittedModel::Sre(value) => {
            assert_eq!(value.variant().variant(), Variant::Raw);
            assert!(
                !value.model().preprocessing().columns().is_empty(),
                "J70-R01: matching SRE setup must retain a nonempty basis"
            );
        }
        _ => panic!("J70-R01: matching setup must be an SRE Raw artifact"),
    }
    println!("SOURCE J70-R01 matching SRE Raw fixture constructed with retained basis");
    let wrong = toy_frozen_baseline();
    for track in [Track::Wall, Track::Work] {
        for cutoff in [Phase::Features, Phase::Inference, Phase::Admission] {
            for (bad, frozen) in [(false, &matching), (true, &wrong)] {
                let (mut clock, mut probe) = fixtures(track);
                if cutoff == Phase::Features {
                    clock.delays[cutoff as usize] = allowance(track) + Duration::from_secs(1);
                } else {
                    clock.expire = Some((cutoff, 2, allowance(track)));
                }
                let mut req = request(
                    &rows,
                    &mapping,
                    prediction::Method::Learned(Variant::Raw),
                    track,
                );
                req.model = ModelAccess::Frozen(frozen);
                let report = run(req, &mut probe, &mut clock, &mut Production);
                check(&report, track);
                assert_eq!(probe.settlements, 1);
                assert!(!report.nn_descriptive_fallback);
                assert!(!report.frozen_inference_applied);
                if bad {
                    println!(
                        "SOURCE J69-R02 wrong immutable artifact, cutoff={cutoff:?}, track={track:?}, outcome={:?}",
                        report.outcome
                    );
                    assert_eq!(
                        report.outcome,
                        Outcome::GlobalStop,
                        "J69-R02: immutable kind cannot be bypassed by an earlier local cutoff"
                    );
                    assert!(report.solution.is_none());
                    assert!(matches!(
                        report.integrity_override.unwrap().cause,
                        Cause::FrozenIntegrity(_)
                    ));
                    assert_eq!(report.work.used, 0);
                } else {
                    assert!(report.integrity_override.is_none());
                    if cutoff == Phase::Admission {
                        assert_eq!(report.outcome, Outcome::Unavailable);
                    } else {
                        assert_eq!(report.outcome, Outcome::ValidatedIncumbent);
                        assert_eq!(report.solution.as_ref().unwrap().cost, 6);
                    }
                }
            }
        }
    }
}

#[test]
fn g08_13_r1_rejected_phase_entry_is_timed() {
    let rows = costs(6);
    let mapping = (0..6).collect::<Vec<_>>();
    for track in [Track::Wall, Track::Work] {
        for phase in [Phase::Features, Phase::Admission, Phase::Inference] {
            let (mut clock, mut probe) = fixtures(track);
            clock.expire = Some((phase, 2, allowance(track)));
            let report = run(
                request(&rows, &mapping, prediction::Method::Nn, track),
                &mut probe,
                &mut clock,
                &mut Production,
            );
            check(&report, track);
            let row = &report.phases[phase as usize];
            assert_eq!(row.attempts, 1);
            assert_eq!(row.accepted, 0);
            assert_eq!(row.work_before, row.work_after);
            println!(
                "SOURCE J69-R03 rejected {phase:?}, track={track:?}, phase elapsed={:?}, total={:?}",
                row.elapsed, report.elapsed
            );
            assert_eq!(
                row.elapsed,
                allowance(track),
                "J69-R03: rejected entry health time belongs to the attempted phase"
            );
            assert_eq!(report.first_status.as_ref().unwrap().phase, phase);
            assert!(matches!(
                report.first_status.unwrap().cause,
                Cause::Deadline
            ));
            assert_eq!(probe.settlements, 1);
            if phase == Phase::Admission {
                assert_eq!(report.outcome, Outcome::Unavailable);
                assert_eq!(report.work.used, 0);
            } else {
                assert_eq!(report.outcome, Outcome::ValidatedIncumbent);
                assert_eq!(report.work.used, 13);
            }
            if phase == Phase::Features {
                assert!(report.feature_report.is_none());
            }
        }
    }
}

#[path = "g09_05.rs"]
mod g09_05;

#[path = "k50_r01.rs"]
mod k50_r01;
