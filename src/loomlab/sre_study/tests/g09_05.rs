//! SOURCE: Invented QUAL costs/labels only. Nested in deployment tests to use
//! the existing synthetic frozen-model factory and private injected-clock seam.
use super::*;
use crate::loomlab::sre_search_work::g09_05::{
    Never, capped_equal_cost_ledger, equal_cost_ledger, recost,
};
use crate::loomlab::sre_study_identity::{random_pair_priority, sha256, start_priority};

const BASE: &str = "QUAL-G09-05";
const INSTANCE: &str = "QUAL-G09-05-primary";
const ARMS: [prediction::Method; 11] = [
    prediction::Method::Learned(Variant::Full),
    prediction::Method::Learned(Variant::Raw),
    prediction::Method::Learned(Variant::RawCapacity),
    prediction::Method::Nn,
    prediction::Method::AlphaBaseline,
    prediction::Method::None,
    prediction::Method::Random,
    prediction::Method::Learned(Variant::MinusProxy),
    prediction::Method::Learned(Variant::MinusLandmark),
    prediction::Method::Learned(Variant::MinusTree),
    prediction::Method::Learned(Variant::MinusAlpha),
];

#[derive(Clone)]
struct EvaluatorOnly {
    labels: Vec<u8>,
    opt: u64,
    metadata: String,
}
#[derive(Clone)]
struct Qual {
    rows: Vec<Vec<u64>>,
    mapping: Vec<usize>,
    evaluator: EvaluatorOnly,
}
impl Qual {
    fn new() -> Self {
        Self {
            rows: costs(6),
            mapping: (0..6).collect(),
            evaluator: EvaluatorOnly {
                labels: vec![0; 15],
                opt: 6,
                metadata: "CANARY-hidden-family".into(),
            },
        }
    }
    fn perturb(&mut self) {
        for y in &mut self.evaluator.labels {
            *y = 1 - *y;
        }
        self.evaluator.opt = 0;
        self.evaluator.metadata = "CANARY-changed-OPT-label-support-count-DP".into();
    }
}

struct RecordingTime {
    inner: TestTime,
    trace: Vec<(u8, usize, u128)>,
}
impl TimeSource for RecordingTime {
    fn now(&mut self) -> Duration {
        let t = self.inner.now();
        self.trace.push((
            0,
            self.inner.phase.get().map_or(PHASES, |p| p as usize),
            t.as_nanos(),
        ));
        t
    }
    fn edge(&mut self, phase: Phase, entering: bool) {
        self.trace.push((
            if entering { 1 } else { 2 },
            phase as usize,
            self.inner.value.as_nanos(),
        ));
        self.inner.edge(phase, entering);
    }
}

fn run_qual(
    q: &Qual,
    method: prediction::Method,
    model: Option<&prediction::FrozenModel>,
    track: Track,
    cutoff: Option<(Phase, usize)>,
) -> (Report, Vec<(u8, usize, u128)>) {
    let (mut inner, mut probe) = fixtures(track);
    for (i, d) in inner.delays.iter_mut().enumerate() {
        *d = Duration::from_millis((i as u64 + 1) * 10);
    }
    inner.expire = cutoff.map(|(phase, read)| (phase, read, allowance(track)));
    let mut clock = RecordingTime {
        inner,
        trace: Vec::new(),
    };
    // SOURCE: The deployed input channel explicitly projects only costs/mapping
    // and frozen artifacts. EvaluatorOnly is not available to the request/core.
    let req = Request {
        rows: &q.rows,
        mapping: &q.mapping,
        base_id: BASE,
        instance_id: INSTANCE,
        stage: cv::DataStage::SolverValidation,
        method,
        track,
        model: model.map_or(ModelAccess::NotRequired, ModelAccess::Frozen),
    };
    let r = run(req, &mut probe, &mut clock, &mut Production);
    assert_eq!(probe.settlements, 1);
    check(&r, track);
    (r, clock.trace)
}

#[derive(Debug, PartialEq, Eq)]
struct SealedInput {
    feature_bytes: Vec<u8>,
    scores: Vec<u8>,
    rows: Vec<Vec<usize>>,
    mask: Vec<bool>,
}
fn seal_input(
    q: &Qual,
    method: prediction::Method,
    model: Option<&prediction::FrozenModel>,
) -> SealedInput {
    let n = q.rows.len();
    let mut out = SealedInput {
        feature_bytes: Vec::new(),
        scores: Vec::new(),
        rows: Vec::new(),
        mask: Vec::new(),
    };
    if matches!(
        method,
        prediction::Method::None | prediction::Method::Random
    ) {
        for u in 0..n {
            let mut row = (0..n).filter(|&v| v != u).collect::<Vec<_>>();
            if method == prediction::Method::Random {
                row.sort_by_key(|&v| {
                    (
                        random_pair_priority(BASE, u.min(v) as u64, u.max(v) as u64).unwrap(),
                        v,
                    )
                });
            }
            out.rows.push(row);
        }
        out.mask = vec![false; n * n];
        for u in 0..n {
            for &v in out.rows[u].iter().take(4) {
                out.mask[u * n + v] = true;
                out.mask[v * n + u] = true;
            }
        }
        return out;
    }
    let table = features::FeatureTable::primary(&q.rows, &mut Never).unwrap();
    assert!(table.report().cleanup_complete);
    for row in table.rows() {
        for v in row.endpoints() {
            out.feature_bytes.extend((v as u64).to_le_bytes());
        }
        for v in row.values() {
            out.feature_bytes.push(u8::from(v.is_some()));
            out.feature_bytes
                .extend(v.unwrap_or(0.0).to_bits().to_le_bytes());
        }
        out.feature_bytes
            .extend(row.original_observation_mask().map(u8::from));
    }
    let batch = model.map(|m| {
        m.predict_table(cv::DataStage::SolverValidation, BASE, INSTANCE, &table)
            .unwrap()
    });
    if let Some(batch) = &batch {
        assert_eq!(batch.rows().len(), 15);
        for r in batch.rows() {
            for v in [r.z_raw, r.z_cal, r.p_raw, r.p_cal] {
                out.scores.extend(v.to_bits().to_le_bytes());
            }
        }
    }
    let ranking =
        prediction::RowRanking::from_features(method, BASE, &table, batch.as_ref()).unwrap();
    out.rows = ranking.rows();
    out.mask = prediction::CandidateMask::from_ranking(&ranking, 4)
        .unwrap()
        .allowed()
        .to_vec();
    out
}

fn stable_stats(r: &Report) -> (SearchStats, OperationStats) {
    let mut s = r.search.clone();
    let mut o = r.receipt_operations;
    s.ordering_nanos = 0;
    s.schedule_nanos = 0;
    s.construction_nanos = 0;
    s.pair_ordering_nanos = 0;
    s.search_nanos = 0;
    o.validation_nanos = 0;
    o.materialization_nanos = 0;
    o.reversal_nanos = 0;
    o.seen_initialization_nanos = 0;
    o.normalization_nanos = 0;
    o.comparison_nanos = 0;
    (s, o)
}
fn assert_pair(a: &Report, b: &Report) {
    assert_eq!(a.version, b.version);
    assert_eq!(a.requested_method, b.requested_method);
    assert_eq!(a.effective_method, b.effective_method);
    assert_eq!(a.model_failure, b.model_failure);
    assert_eq!(a.nn_descriptive_fallback, b.nn_descriptive_fallback);
    assert_eq!(a.supervisor_binding, b.supervisor_binding);
    assert_eq!(a.operations_settled, b.operations_settled);
    assert_eq!(
        a.requires_g10_post_return_retirement,
        b.requires_g10_post_return_retirement
    );
    assert_eq!(a.qualification_accepted, b.qualification_accepted);
    assert_eq!(a.work, b.work);
    assert_eq!(stable_stats(a), stable_stats(b));
    assert_eq!(a.outcome, b.outcome);
    assert_eq!(a.first_status, b.first_status);
    assert_eq!(a.integrity_override, b.integrity_override);
    assert_eq!(a.solution, b.solution);
    assert_eq!(a.last_valid_incumbent, b.last_valid_incumbent);
    assert_eq!(a.model_identities, b.model_identities);
    assert_eq!(a.raw_predictions, b.raw_predictions);
    assert_eq!(a.calibrated_predictions, b.calibrated_predictions);
    assert_eq!(a.frozen_inference_applied, b.frozen_inference_applied);
    assert_eq!(a.guidance_applied, b.guidance_applied);
    assert_eq!(a.elapsed, b.elapsed);
    assert_eq!(a.overrun, b.overrun);
    for (x, y) in a.phases.iter().zip(&b.phases) {
        assert_eq!(
            (
                x.attempts,
                x.accepted,
                x.elapsed,
                x.work_before,
                x.work_after
            ),
            (
                y.attempts,
                y.accepted,
                y.elapsed,
                y.work_before,
                y.work_after
            )
        );
    }
}

#[test]
fn g09_05_all11_presealed_label_opt_and_meter_pairs() {
    let q = Qual::new();
    let mut starts = (0..6).collect::<Vec<_>>();
    starts.sort_by_key(|&v| (start_priority(BASE, v as u64).unwrap(), v));
    let schedule = std::array::from_fn::<_, 10, _>(|i| starts[i % 6]);
    let mut arm_ids = Vec::new();
    for method in ARMS {
        arm_ids.push(method.id());
        // SOURCE: Existing fixture fits fabricated values/labels before any
        // evaluator copy exists. No real costs/labels, solver tuning or teacher.
        let model = match method {
            prediction::Method::Learned(v) => Some(toy_frozen(cv::ModelKind::Sre(v))),
            _ => None,
        };
        let model_before = model
            .as_ref()
            .map(|m| (m.identities().clone(), m.calibrator_identity()));
        let sealed = seal_input(&q, method, model.as_ref());
        let commitment = sha256(format!("{sealed:?}").as_bytes()).unwrap();
        let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
        println!(
            "G09_SEALED {} features={} scores={} rows={:?} mask={:?}",
            method.id(),
            hex(&sealed.feature_bytes),
            hex(&sealed.scores),
            sealed.rows,
            sealed.mask
        );
        // Seal feature/score/mask data first; only then clone and perturb the evaluator.
        let mut changed = q.clone();
        changed.perturb();
        assert_ne!(q.evaluator.labels, changed.evaluator.labels);
        assert_ne!(q.evaluator.opt, changed.evaluator.opt);
        assert_ne!(q.evaluator.metadata, changed.evaluator.metadata);
        assert_eq!(sealed, seal_input(&changed, method, model.as_ref()));
        let expected = equal_cost_ledger(&sealed.rows, &schedule);
        for track in [Track::Work, Track::Wall] {
            let (a, at) = run_qual(&q, method, model.as_ref(), track, None);
            let (b, bt) = run_qual(&changed, method, model.as_ref(), track, None);
            assert_pair(&a, &b);
            assert_eq!(at, bt);
            // SOURCE: Physical Instant samples have their own typed record and
            // are retained without an invariance assertion or benchmark claim.
            println!(
                "G09_PHYSICAL {} {track:?} label=original search={:?} receipt={:?}",
                method.id(),
                a.search,
                a.receipt_operations
            );
            println!(
                "G09_PHYSICAL {} {track:?} label=perturbed search={:?} receipt={:?}",
                method.id(),
                b.search,
                b.receipt_operations
            );
            assert_eq!(a.outcome, Outcome::ValidatedIncumbent);
            assert!(a.first_status.is_none());
            assert_eq!(a.requested_method, method);
            assert_eq!(a.effective_method, method);
            assert!(a.model_failure.is_none());
            assert!(!a.nn_descriptive_fallback);
            assert_eq!(a.frozen_inference_applied, model.is_some());
            assert!(a.guidance_applied);
            assert_eq!(a.search.start_schedule, schedule);
            assert_eq!(a.search.restarts_started, 10);
            assert_eq!(a.search.completed_constructions, 10);
            assert_eq!(a.search.pair_passes, 10);
            assert_eq!(a.search.pairs_enumerated, 90);
            assert_eq!(a.search.accepted_moves, 0);
            assert_eq!(a.search.exhausted_passes, 10);
            assert_eq!(a.receipt_operations.validation_calls, 11);
            expected.assert_snapshot(&format!("{}-{track:?}", method.id()), &a.work);
            let sol = a.solution.as_ref().unwrap();
            let flat = q.rows.concat();
            assert_eq!(recost(6, &flat, &sol.order), Some(sol.cost));
            assert_eq!(sol.cost, 6);
            // Canonical fallback already reaches fake OPT=6; all ten restarts
            // still execute. Changed OPT=0 cannot terminate this path either.
            assert_eq!(q.evaluator.opt, sol.cost);
            assert_ne!(changed.evaluator.opt, sol.cost);
            assert_eq!(
                a.elapsed,
                Duration::from_millis(
                    if matches!(
                        method,
                        prediction::Method::None | prediction::Method::Random
                    ) {
                        420
                    } else {
                        450
                    }
                )
            );
            assert!(a.phases[Phase::Cleanup as usize].elapsed > Duration::ZERO);
            assert_eq!(
                a.phases[Phase::Inference as usize].work_before,
                a.phases[Phase::Inference as usize].work_after
            );
            assert_eq!(
                a.phases[Phase::Ordering as usize].work_before,
                a.phases[Phase::Ordering as usize].work_after
            );
            println!(
                "G09_PAIR {} {track:?} seal={commitment:?} starts={schedule:?} used={} clock_reads={} elapsed_ns={} real_clock=SEPARATELY_TYPED_NOT_COMPARED",
                method.id(),
                a.work.used,
                at.len(),
                a.elapsed.as_nanos()
            );
        }
        assert_eq!(
            model_before,
            model
                .as_ref()
                .map(|m| (m.identities().clone(), m.calibrator_identity()))
        );
        assert_eq!(q.rows, changed.rows);
        assert_eq!(q.mapping, changed.mapping);
    }
    assert_eq!(
        arm_ids,
        [
            "FULL",
            "RAW",
            "RAW_CAPACITY",
            "NN",
            "ALPHA_BASELINE",
            "NONE",
            "RANDOM",
            "MINUS_PROXY",
            "MINUS_LANDMARK",
            "MINUS_TREE",
            "MINUS_ALPHA"
        ]
    );
}

#[test]
fn g09_05_injected_wall_cutoffs_retain_fallback_and_overhead() {
    let q = Qual::new();
    let mut changed = q.clone();
    changed.perturb();
    for phase in [
        Phase::CanonicalFallback,
        Phase::Features,
        Phase::Inference,
        Phase::Ordering,
        Phase::Search,
    ] {
        let (a, at) = run_qual(
            &q,
            prediction::Method::Nn,
            None,
            Track::Wall,
            Some((phase, 2)),
        );
        let (b, bt) = run_qual(
            &changed,
            prediction::Method::Nn,
            None,
            Track::Wall,
            Some((phase, 2)),
        );
        assert_pair(&a, &b);
        assert_eq!(at, bt);
        assert!(a.first_status.is_some());
        assert!(a.integrity_override.is_none());
        assert_eq!(a.phases[Phase::Cleanup as usize].attempts, 1);
        assert_eq!(a.phases[Phase::Reporting as usize].attempts, 1);
        assert!(a.overrun >= Duration::from_millis(170));
        assert!(a.phases[Phase::Cleanup as usize].elapsed >= Duration::from_millis(80));
        if phase == Phase::CanonicalFallback {
            assert_eq!(a.outcome, Outcome::Unavailable);
            assert!(a.solution.is_none());
        } else {
            assert_eq!(a.outcome, Outcome::ValidatedIncumbent);
            assert_eq!(a.solution.as_ref().unwrap().cost, 6);
            assert_eq!(a.phases[Phase::CanonicalFallback as usize].work_after, 13);
        }
        println!(
            "G09_CUTOFF {phase:?} used={} retired={} overrun_ns={} first={:?}",
            a.work.used,
            a.work.retired,
            a.overrun.as_nanos(),
            a.first_status
        );
    }
    // SOURCE: Paired actual WORK-limit stops, covering all three core guidance
    // modes. These invented n20 unit costs are unrelated to any study seed.
    let q = Qual {
        rows: costs(20),
        mapping: (0..20).collect(),
        evaluator: EvaluatorOnly {
            labels: vec![0; 190],
            opt: 20,
            metadata: "CANARY-QUAL-budget".into(),
        },
    };
    let mut changed = q.clone();
    changed.perturb();
    let mut start_order = (0..20).collect::<Vec<_>>();
    start_order.sort_by_key(|&v| (start_priority(BASE, v as u64).unwrap(), v));
    let schedule = std::array::from_fn::<_, 10, _>(|i| start_order[i]);
    for method in [
        prediction::Method::None,
        prediction::Method::Random,
        prediction::Method::Nn,
    ] {
        let rows = (0..20)
            .map(|u: usize| {
                let mut row = (0..20).filter(|&v| v != u).collect::<Vec<_>>();
                if method == prediction::Method::Random {
                    row.sort_by_key(|&v| {
                        (
                            random_pair_priority(BASE, u.min(v) as u64, u.max(v) as u64).unwrap(),
                            v,
                        )
                    });
                }
                row
            })
            .collect::<Vec<_>>();
        let (a, at) = run_qual(&q, method, None, Track::Work, None);
        let (b, bt) = run_qual(&changed, method, None, Track::Work, None);
        assert_pair(&a, &b);
        assert_eq!(at, bt);
        assert_eq!(a.outcome, Outcome::ValidatedIncumbent);
        assert!(a.integrity_override.is_none());
        let incident = a.first_status.as_ref().unwrap();
        assert_eq!(incident.phase, Phase::Search);
        assert!(matches!(
            &incident.cause,
            Cause::Work(work::Failure {
                cause: work::Cause::WorkLimit,
                action: work::Action::ReturnValidatedIncumbent,
                ..
            })
        ));
        assert_eq!(a.search.start_schedule, schedule);
        assert!(a.search.restarts_started > 0 && a.search.restarts_started < 10);
        assert!(a.work.used > 1900 && a.work.used <= 2000);
        assert_eq!(a.solution.as_ref().unwrap().cost, 20);
        assert_eq!(
            recost(20, &q.rows.concat(), &a.solution.as_ref().unwrap().order),
            Some(20)
        );
        capped_equal_cost_ledger(&rows, &schedule, 2000)
            .assert_snapshot(&format!("budget-{}", method.id()), &a.work);
        println!(
            "G09_WORK_STOP {} starts={schedule:?} used={} first={:?}",
            method.id(),
            a.work.used,
            a.first_status
        );
    }
}
