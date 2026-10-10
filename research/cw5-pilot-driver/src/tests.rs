//! All fixtures here are TEST_ONLY. They neither select pilot limits nor execute D5.
use crate::{
    bindings,
    cases::{self, CaseId},
    digest,
    driver::{self, AttemptId, RunFailure, Status},
    observation::{Host, HostSample, StdHost},
    profile::{EXTRA_FIELDS, InequalitySpec, Profile, ProfileFailure, RunKind, SELECTED_FIELDS},
};
use cw4a_reference::reference_control::{ControlFailure, ReferenceContext, ReferenceControl};
use cw4a_reference::{Arm, Failure, KernelBudget, Meter, Stage};
use loom_external_tsp_checker::{
    check_mathematics,
    meter::Meter as QMeter,
    model::{Claim, Matrix, Scope},
};
use std::collections::{BTreeMap, BTreeSet};
fn text() -> String {
    let mut fields = BTreeMap::new();
    for &k in SELECTED_FIELDS.iter().chain(EXTRA_FIELDS) {
        fields.insert(k, "TEST_ONLY_METADATA".to_string());
    }
    for (k, v) in [
        ("mode", "TEST_ONLY"),
        ("development_calibration_H_seconds", "30"),
        ("outer_wall_cap_seconds", "31"),
        ("checker_timeout_seconds", "1"),
        ("cleanup_max_seconds", "1"),
        (
            "cleanup_reserve",
            "two-fixed-log-cells-plus-isolated-work-v1",
        ),
        ("cleanup_work_reserve", "2"),
        ("outer_cpu_cap_seconds", "30"),
        ("outer_memory_cap_bytes", "100000000"),
        ("outer_transport_cap_bytes", "1000000"),
        ("outer_attempt_cap", "37"),
        ("batch_wall_cap_seconds", "1147"),
        ("kernel_work_cap", "1000000"),
        ("kernel_requested_payload_cap_bytes", "1000000"),
        ("kernel_proposal_cap", "100"),
        ("driver_work_cap", "1000000"),
        ("driver_payload_cap_bytes", "1000000"),
        ("adapter_work_cap", "1000000"),
        ("adapter_payload_cap_bytes", "1000000"),
        ("adapter_proposal_cap", "100"),
        ("checker_work_cap", "100000000"),
        ("checker_scratch_cap_cells", "100000"),
        ("numeric_max_cities", "8"),
        ("numeric_max_original_cost", "8"),
        ("numeric_max_cuts_per_inequality", "8"),
        ("numeric_max_inequalities", "8"),
        ("numeric_max_abs_potential", "10000"),
        ("root", "0"),
        ("scale", "1"),
        ("static_qualification_criterion", "TEST_ONLY_UNQUALIFIED"),
        ("two_opt_sweeps", "0"),
        ("baseline_price_steps", "none"),
        ("continuation_price_steps", "none"),
        ("conventional_population", "none"),
        ("conventional_multipliers", "none"),
        ("optional_population", "CUT-C0-PLUS-ROOT"),
        ("optional_runtime_multipliers", "1"),
        ("tour_multistart_schedule", "none"),
        ("observation_event_cap", "256"),
        ("max_event_rows", "256"),
        ("collection_interval", "every-stage-boundary"),
        ("clock_uncertainty_bound", "0"),
        ("clock_profile", "test-step-v1"),
        ("observer_profile", "NOT_OBSERVED"),
        ("reference_receiver_profile", "typed-process-local-v1"),
        ("operational_encoding_profile", "NOT_APPLICABLE_TYPED_LOCAL"),
        ("trusted_check_channel_profile", "direct-private-handle-v1"),
        ("cold_reset_profile", "fresh-controller-per-arm-v1"),
        ("independent_construction_profile", "packed-vs-dense-v1"),
        ("max_record_bytes", "8192"),
        ("batch_payload_cap_bytes", "100000000"),
        ("batch_driver_work_cap", "1000000"),
        ("source_binding_work_cap", "1000000"),
        ("source_binding_payload_cap_bytes", "0"),
        ("profile_input_cap_bytes", "65536"),
        ("artifact_input_cap_bytes", "100000000"),
        ("measurement_requirement", "trace-only-v1"),
        ("deadline_enforcement", "receive-on-return-v1"),
        ("trace_output_cap_bytes", "100000000"),
        ("trace_export_work_cap", "100000000"),
    ] {
        fields.insert(k, v.into());
    }
    for k in [
        "service_H_seconds",
        "materiality_rule",
        "tour_quality_guards",
        "useful_time_checkpoints",
        "class_weights",
        "failure_and_censoring_rule",
        "reliability_rule",
        "uncertainty_and_multiplicity_rule",
    ] {
        fields.insert(k, "HELD".into());
    }
    for k in [
        "held_case_manifest",
        "held_case_custodian",
        "private_seed",
        "instance_commitment",
    ] {
        fields.insert(k, "NOT_APPLICABLE_EXPOSED_DEVELOPMENT".into());
    }
    fields.insert("build_source_bindings", bindings::SOURCE_BINDING.into());
    fields
        .into_iter()
        .map(|(k, v)| format!("{k}={v}\n"))
        .collect()
}
fn profile() -> Profile {
    Profile::parse(&text(), 65536).expect("explicit TEST_ONLY fixture")
}
fn budget() -> KernelBudget {
    KernelBudget {
        work: 1000000,
        requested_payload_bytes: 1000000,
        proposals: 100,
    }
}
struct Clock {
    t: u64,
    step: u64,
}
impl Clock {
    fn new() -> Self {
        Self { t: 0, step: 1 }
    }
}
impl Host for Clock {
    fn clock_profile(&self) -> &str {
        "test-step-v1"
    }
    fn collector_profile(&self) -> &str {
        "NOT_OBSERVED"
    }
    fn sample(&mut self) -> Result<HostSample, &'static str> {
        self.t = self.t.checked_add(self.step).ok_or("clock")?;
        Ok(HostSample {
            monotonic_ns: self.t,
            uncertainty_ns: Some(0),
            cpu_ns: None,
            process_tree_memory_bytes: None,
            transport_bytes: None,
        })
    }
}
fn id(case: CaseId, arm: Arm) -> AttemptId {
    AttemptId {
        sequence: 2,
        case,
        group: 1,
        position: 1,
        arm,
    }
}
fn context() -> ReferenceContext {
    ReferenceContext {
        experiment: 1,
        epoch: 1,
        task: 1,
        occurrence: 1,
        attempt: 1,
        program: 1,
        policy: 1,
        state_schema: 1,
        recipient: 1,
        generation: 1,
        transition: 1,
        consumer_map: 1,
    }
}
fn receiver() -> ReferenceControl {
    let p = profile();
    let mut m = Meter::new(budget());
    let c = cases::build(CaseId::Line8, &mut m).unwrap();
    ReferenceControl::new(
        (0..8).collect(),
        c.costs().iter().map(|&c| i128::from(c)).collect(),
        context(),
        p.reference,
    )
    .unwrap()
}
fn proof() -> loom_external_tsp_checker::model::AtomCertificate {
    driver::certificate(
        &InequalitySpec {
            cuts: vec![(vec![0, 1, 2, 3], 1), (vec![0], 1)],
            beta: 4,
        },
        8,
        &mut Meter::new(budget()),
    )
    .unwrap()
}
#[test]
fn sha256_known_answers_and_chunked_padding() {
    assert_eq!(
        digest::hex(digest::sha256(b"")),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        digest::hex(digest::sha256(b"abc")),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let bytes = vec![b'a'; 1000];
    let mut s = digest::Sha256::new();
    for chunk in bytes.chunks(7) {
        s.update(chunk);
    }
    assert_eq!(s.finish(), digest::sha256(&bytes));
}
#[test]
fn every_null_selection_requires_explicit_input() {
    let complete = text();
    assert_eq!(profile().kind(), RunKind::TestOnly);
    for &field in SELECTED_FIELDS {
        let shortened = complete
            .lines()
            .filter(|line| !line.starts_with(&format!("{field}=")))
            .map(|line| format!("{line}\n"))
            .collect::<String>();
        assert!(
            matches!(Profile::parse(&shortened,65536),Err(ProfileFailure::Missing(k)) if k==field)
        );
    }
}
#[test]
fn duplicate_unknown_and_d5_values_refuse() {
    let t = text();
    assert!(Profile::parse(&(t.clone() + "mode=TEST_ONLY\n"), 65536).is_err());
    assert!(Profile::parse(&(t.clone() + "unknown=1\n"), 65536).is_err());
    assert!(
        Profile::parse(
            &t.replace("service_H_seconds=HELD", "service_H_seconds=1"),
            65536
        )
        .is_err()
    );
}
#[test]
fn source_binding_exact_and_one_short_preserve_prefix() {
    let count = bindings::MEMBERS
        .iter()
        .map(|m| m.bytes.len() as u64 + 64)
        .sum::<u64>();
    let mut p = profile();
    p.selected
        .insert("source_binding_work_cap".into(), count.to_string());
    let exact = bindings::verify(&p).unwrap();
    assert_eq!(exact.work, count);
    p.selected
        .insert("source_binding_work_cap".into(), (count - 1).to_string());
    let f = bindings::verify(&p).unwrap_err();
    assert_eq!(
        f.cause,
        RunFailure::Kernel(Failure::WorkLimit(Stage::Admission))
    );
    assert_eq!(f.prefix.work, count - 64);
    p.selected
        .insert("build_source_bindings".into(), "foreign".into());
    let f = bindings::verify(&p).unwrap_err();
    assert_eq!(f.cause, RunFailure::Binding);
    assert_eq!(f.prefix.work, 0);
}
#[test]
fn conversion_checks_reject_changed_original_pair() {
    for id in [CaseId::Line8, CaseId::Cycles8, CaseId::Zero3] {
        let mut m = Meter::new(budget());
        let c = cases::build(id, &mut m).unwrap();
        let mut bad = c.costs().to_vec();
        bad[0] += 1;
        assert_eq!(
            cases::validate_conversion(id, &bad, &mut m),
            Err(Failure::Malformed("independent registered conversion"))
        );
    }
}
fn edge(c: &[i64], n: usize, u: usize, v: usize) -> i128 {
    let (u, v) = if u < v { (u, v) } else { (v, u) };
    i128::from(c[u * (2 * n - u - 1) / 2 + v - u - 1])
}
fn optimum(c: &[i64], n: usize) -> (i128, usize) {
    fn visit(
        c: &[i64],
        n: usize,
        order: &mut [usize],
        at: usize,
        best: &mut i128,
        count: &mut usize,
    ) {
        if at == order.len() {
            let mut last = 0;
            let mut cost = 0;
            for &v in order.iter() {
                cost += edge(c, n, last, v);
                last = v;
            }
            cost += edge(c, n, last, 0);
            *best = (*best).min(cost);
            *count += 1;
            return;
        }
        for i in at..order.len() {
            order.swap(i, at);
            visit(c, n, order, at + 1, best, count);
            order.swap(i, at);
        }
    }
    let mut order = (1..n).collect::<Vec<_>>();
    let (mut best, mut count) = (i128::MAX, 0);
    visit(c, n, &mut order, 0, &mut best, &mut count);
    (best, count)
}
#[test]
fn exhaustive_optima_are_test_only() {
    for (id, o, tours) in [
        (CaseId::Line8, 14, 5040),
        (CaseId::Cycles8, 22, 5040),
        (CaseId::Zero3, 0, 2),
    ] {
        let c = cases::build(id, &mut Meter::new(budget())).unwrap();
        assert_eq!(optimum(c.costs(), c.n()), (o, tours));
    }
}
#[test]
fn atom_gate_receives_before_consumer_and_changes_no_bound() {
    let mut c = receiver();
    let request = c.request_inequality(proof()).unwrap();
    let response = c.check(request).unwrap();
    let token = c.receive_inequality(response).unwrap();
    c.validate_inequality(&token).unwrap();
    assert_eq!(token.certificate().unwrap().threshold, 4);
    assert_eq!(c.historical_snapshot(), None);
}
#[test]
fn false_inequality_and_foreign_token_are_named_rejections() {
    let mut a = receiver();
    let mut bad = proof();
    bad.threshold = 5;
    let request = a.request_inequality(bad).unwrap();
    let response = a.check(request).unwrap();
    assert!(matches!(
        a.receive_inequality(response),
        Err(ControlFailure::Checker(_))
    ));
    let request = a.request_inequality(proof()).unwrap();
    let response = a.check(request).unwrap();
    let token = a.receive_inequality(response).unwrap();
    let mut b = receiver();
    assert_eq!(
        b.validate_inequality(&token),
        Err(ControlFailure::WrongRequest)
    );
}
#[test]
fn cancelled_atom_response_cannot_receive_or_publish() {
    let mut c = receiver();
    let request = c.request_inequality(proof()).unwrap();
    let response = c.check(request).unwrap();
    c.cancel_pending().unwrap();
    assert!(matches!(
        c.receive_inequality(response),
        Err(ControlFailure::StaleRequest)
    ));
    assert!(c.checked_result().unwrap().is_none());
}
#[test]
fn masking_retains_acquisition_cost_without_consumer_visibility() {
    let p = profile();
    let u = driver::run_attempt(&p, id(CaseId::Line8, Arm::AcquireUse), &mut Clock::new());
    let m = driver::run_attempt(&p, id(CaseId::Line8, Arm::AcquireMask), &mut Clock::new());
    assert_eq!(u.status, Status::CompleteDevelopment);
    assert_eq!(m.status, Status::CompleteDevelopment);
    let a = u
        .events
        .iter()
        .find(|e| e.kind == "optional-prepared-after-receive")
        .unwrap();
    let b = m
        .events
        .iter()
        .find(|e| e.kind == "optional-prepared-after-receive")
        .unwrap();
    assert_eq!(a.kernel, b.kernel);
    assert_eq!(a.driver, b.driver);
    assert_eq!(a.checker, b.checker);
    assert!(
        !m.events
            .iter()
            .any(|e| e.kind == "optional-visible-to-consumer")
    );
    for e in &m.events {
        if let Some(ev) = &e.evidence {
            if let Claim::OneTree(t) = &ev.claim {
                assert!(t.contributions.is_empty());
            }
        }
    }
    assert_eq!(u.last_snapshot.unwrap().lower.unwrap().numerator, 10);
    assert_eq!(m.last_snapshot.unwrap().lower.unwrap().numerator, 9);
}
#[test]
fn fixed_control_publications_hold_for_both_main_cases() {
    let p = profile();
    for (case, u, l, raised) in [(CaseId::Line8, 14, 9, 10), (CaseId::Cycles8, 22, 15, 16)] {
        for (arm, want) in [
            (Arm::StaticSkip, l),
            (Arm::AcquireUse, raised),
            (Arm::AcquireMask, l),
        ] {
            let r = driver::run_attempt(&p, id(case, arm), &mut Clock::new());
            assert_eq!(r.status, Status::CompleteDevelopment);
            let s = r.last_snapshot.unwrap();
            assert_eq!(s.upper.unwrap().numerator, u);
            assert_eq!(s.lower.unwrap().numerator, want);
            assert_eq!(s.lower.unwrap().denominator, 1);
            assert!(r.last_snapshot_usable);
        }
    }
}
#[test]
fn original_global_replay_accepts_every_retained_request() {
    let mut p = profile();
    p.policy.continuation_steps = vec![1, 0];
    let r = driver::run_attempt(&p, id(CaseId::Cycles8, Arm::AcquireUse), &mut Clock::new());
    assert!(r.first_failure.is_none());
    let mut count = 0;
    for e in &r.events {
        if let Some(ev) = &e.evidence {
            let mut q = QMeter::new(100000000, 100000);
            let matrix = Matrix::new(ev.cities.clone(), ev.original.clone(), &mut q).unwrap();
            assert!(check_mathematics(&matrix, Scope::GlobalOriginal, &ev.claim, &mut q).is_ok());
            count += 1;
        }
    }
    assert!(count >= 6);
}
#[test]
fn failed_observation_keeps_checked_seed_and_paid_drain() {
    let mut p = profile();
    p.max_events = 20;
    p.selected
        .insert("observation_event_cap".into(), "20".into());
    let r = driver::run_attempt(&p, id(CaseId::Line8, Arm::AcquireUse), &mut Clock::new());
    assert_eq!(r.first_failure, Some(RunFailure::EventLimit));
    assert_eq!(r.status, Status::Stopped);
    assert!(r.last_snapshot.unwrap().upper.is_some());
    assert!(r.last_snapshot_usable);
    assert!(r.logical_controller_dropped);
    assert_eq!(r.cleanup.unwrap().work, 2);
    assert_eq!(r.events.len(), 20);
    assert_eq!(r.physical_release, "NOT_OBSERVED");
    // Administrative None does not erase earlier retained evidence for this ID.
    let failure = &r.events[18];
    assert_eq!(failure.kind, "first-failure-or-finish");
    assert!(failure.evidence.is_none());
    let pending = failure.request.expect("failed request ID is retained");
    let frozen = r
        .events
        .iter()
        .filter(|e| e.kind == "request-frozen" && e.request == Some(pending))
        .collect::<Vec<_>>();
    assert_eq!(frozen.len(), 1);
    assert_eq!(frozen[0].evidence.as_ref().unwrap().request, pending);
}
#[test]
fn checker_timeout_cannot_publish_and_keeps_checker_prefix() {
    let p = profile();
    let mut h = Clock {
        t: 0,
        step: 1000000000,
    };
    let r = driver::run_attempt(&p, id(CaseId::Line8, Arm::AcquireUse), &mut h);
    assert_eq!(r.first_failure, Some(RunFailure::CheckTimeout));
    assert!(r.last_snapshot.is_none());
    assert!(r.checker.unwrap().cumulative_used > 0);
    assert!(r.logical_controller_dropped);
    assert_eq!(r.cleanup.unwrap().work, 2);
}
#[test]
fn development_launch_stays_held_without_bound_authority() {
    let mut p = profile();
    p.kind = RunKind::Development;
    p.selected.insert(
        "static_qualification_criterion".into(),
        "reviewed-qualification-required".into(),
    );
    p.selected
        .insert("clock_profile".into(), "std-instant-v1".into());
    let r = driver::run_attempt(&p, id(CaseId::Line8, Arm::AcquireUse), &mut StdHost::new());
    assert_eq!(r.first_failure, Some(RunFailure::LaunchHeld));
    assert!(r.events.is_empty());
    assert_eq!(r.status, Status::NotRun);
}
#[test]
fn every_order_and_all_37_slots_keep_distinct_owned_requests() {
    let p = profile();
    let b = driver::run_batch(&p, &mut Clock::new()).unwrap();
    assert_eq!(b.attempts.len(), 37);
    assert_eq!(b.attempts[0].status, Status::ZeroControl);
    assert_eq!(
        b.attempts[0]
            .last_snapshot
            .unwrap()
            .upper
            .unwrap()
            .numerator,
        0
    );
    let mut contexts = BTreeSet::new();
    for (i, r) in b.attempts.iter().enumerate() {
        assert_eq!(r.id.sequence, i as u64 + 1);
        assert!(r.first_failure.is_none());
        for e in &r.events {
            if let Some(ev) = &e.evidence {
                assert_eq!(ev.context.task, r.id.sequence);
            }
        }
        contexts.insert(r.id.sequence);
    }
    assert_eq!(contexts.len(), 37);
    for offset in [1, 19] {
        for (g, order) in driver::ORDERS.iter().enumerate() {
            for (p, &arm) in order.iter().enumerate() {
                let r = &b.attempts[offset + g * 3 + p];
                assert_eq!(r.id.arm, arm);
                assert_eq!(r.id.group, g + 1);
                assert_eq!(r.id.position, p + 1);
            }
        }
    }
}
#[test]
fn kernel_payload_exact_and_one_short_refuse_before_effect() {
    let mut m = Meter::new(KernelBudget {
        work: 3,
        requested_payload_bytes: 32,
        proposals: 0,
    });
    assert_eq!(m.copy(Stage::Mapping, &[1i128, 2]).unwrap(), [1, 2]);
    assert_eq!(m.counters().work, 3);
    let mut m = Meter::new(KernelBudget {
        work: 3,
        requested_payload_bytes: 31,
        proposals: 0,
    });
    assert_eq!(
        m.copy(Stage::Mapping, &[1i128, 2]),
        Err(Failure::PayloadLimit(Stage::Mapping))
    );
    assert_eq!(m.counters().work, 0);
}
#[test]
fn event_ownership_one_short_refuses_before_attempt() {
    let mut p = profile();
    let required =
        37 * (p.max_events * p.max_record_bytes + std::mem::size_of::<driver::AttemptReport>());
    p.selected
        .insert("batch_payload_cap_bytes".into(), (required - 1).to_string());
    let err = driver::run_batch(&p, &mut Clock::new()).unwrap_err();
    assert_eq!(err.cause, RunFailure::OuterCap("batch retained logs"));
    assert!(err.source_binding.is_some());
    p.selected
        .insert("batch_payload_cap_bytes".into(), required.to_string());
    assert_eq!(
        driver::run_batch(&p, &mut Clock::new())
            .unwrap()
            .attempts
            .len(),
        37
    );
}
#[test]
fn false_conventional_proof_is_preserved_without_replacement() {
    let mut p = profile();
    p.policy.conventional = vec![InequalitySpec {
        cuts: vec![(vec![0], 1), (vec![1], 1), (vec![2], 1)],
        beta: 6,
    }];
    p.policy.conventional_multipliers = vec![0];
    // The supplied conventional proof is checked, not assumed; it may be too small
    // an atom profile (or terminal). Either disposition remains visible, never a
    // selected replacement source. This control verifies refusal custody explicitly.
    let mut bad = p.policy.conventional[0].clone();
    bad.beta = 100;
    p.policy.conventional[0] = bad;
    let r = driver::run_attempt(&p, id(CaseId::Line8, Arm::AcquireUse), &mut Clock::new());
    assert!(matches!(
        r.first_failure,
        Some(RunFailure::Control(ControlFailure::Checker(_)))
    ));
    assert!(
        !r.events
            .iter()
            .any(|e| e.kind == "optional-visible-to-consumer")
    );
    assert!(r.last_snapshot.unwrap().upper.is_some());
}

#[test]
fn independently_checked_terminal_interval_is_a_stop() {
    let p = profile();
    let c = cases::build(CaseId::Line8, &mut Meter::new(budget())).unwrap();
    let mut receiver = receiver();
    let mut meter = Meter::new(budget());
    let instance = cw4a_reference::Instance::new(8, c.costs(), p.numeric, &mut meter).unwrap();
    let t = cw4a_reference::produce_tour(&instance, c.seed(), &[], 0, &mut meter).unwrap();
    let request = receiver.request_tour(t).unwrap();
    let response = receiver.check(request).unwrap();
    receiver.publish(response).unwrap();
    let bound = cw4a_reference::produce_bound(
        &instance,
        0,
        1,
        &[0, 0, -1, -2, -3, -4, -5, -6],
        &[],
        &[],
        &mut meter,
    )
    .unwrap();
    let request = receiver.request_bound(bound, Vec::new()).unwrap();
    let response = receiver.check(request).unwrap();
    receiver.publish(response).unwrap();
    let s = receiver.checked_result().unwrap().unwrap().snapshot();
    assert_eq!(s.lower.unwrap().numerator, 14);
    assert_eq!(s.upper.unwrap().numerator, 14);
    assert!(driver::interval_terminal(s.lower.unwrap(), s.upper.unwrap()).unwrap());
}

#[test]
fn checker_refusal_preserves_an_earlier_checked_publication() {
    let p = profile();
    let c = cases::build(CaseId::Line8, &mut Meter::new(budget())).unwrap();
    let mut r = receiver();
    let mut m = Meter::new(budget());
    let instance = cw4a_reference::Instance::new(8, c.costs(), p.numeric, &mut m).unwrap();
    let proposed = cw4a_reference::produce_tour(&instance, c.seed(), &[], 0, &mut m).unwrap();
    let q = r.request_tour(proposed).unwrap();
    let result = r.check(q).unwrap();
    r.publish(result).unwrap();
    let baseline = r.historical_snapshot();
    let mut false_proof = proof();
    false_proof.threshold = 5;
    let q = r.request_inequality(false_proof).unwrap();
    let result = r.check(q).unwrap();
    assert!(matches!(
        r.receive_inequality(result),
        Err(ControlFailure::Checker(_))
    ));
    assert_eq!(r.historical_snapshot(), baseline);
    assert!(r.checked_result().unwrap().is_some());
    assert!(r.checker_observation().cumulative_used > 0);
}
#[test]
fn request_log_cap_refuses_before_copy_and_check() {
    let mut p = profile();
    p.max_record_bytes = std::mem::size_of::<driver::Event>();
    p.selected
        .insert("max_record_bytes".into(), p.max_record_bytes.to_string());
    let r = driver::run_attempt(&p, id(CaseId::Line8, Arm::AcquireUse), &mut Clock::new());
    assert_eq!(
        r.first_failure,
        Some(RunFailure::OuterCap("request log record"))
    );
    assert!(r.last_snapshot.is_none());
    assert!(!r.events.iter().any(|e| e.kind == "checker-start"));
    assert_eq!(r.cleanup.unwrap().work, 2);
    assert!(r.logical_controller_dropped);
    assert_eq!(r.status, Status::Stopped);
    assert_eq!(r.events.len(), 7);
    let proposed = &r.events[4];
    let failure = &r.events[5];
    assert_eq!(proposed.kind, "tour-proposed");
    assert_eq!(failure.kind, "first-failure-or-finish");
    assert_eq!(failure.request, Some(1));
    assert_eq!(failure.cause, r.first_failure);
    assert!(r.events.iter().all(|e| e.evidence.is_none()));
    assert!(!r.events.iter().any(|e| e.kind == "request-frozen"));
    // Three shape/metadata debits survive; the record cap refuses all copies.
    assert_eq!(failure.driver.work - proposed.driver.work, 3);
    assert_eq!(
        failure.driver.requested_payload_bytes,
        proposed.driver.requested_payload_bytes
    );
    assert_eq!(failure.checker, proposed.checker);
    assert_eq!(r.checker, proposed.checker);
    assert_eq!(
        r.events[6].kind,
        "logical-drain-completed-physical-unobserved"
    );
    assert!(r.events[6].request.is_none());
}

#[test]
fn seven_event_cap_preserves_incomplete_replay_id_refusal_and_paid_copy() {
    let mut p = profile();
    p.max_events = 7;
    p.selected
        .insert("observation_event_cap".into(), "7".into());
    p.selected.insert("max_event_rows".into(), "7".into());
    let r = driver::run_attempt(&p, id(CaseId::Line8, Arm::AcquireUse), &mut Clock::new());
    assert_eq!(r.status, Status::Stopped);
    assert_eq!(r.first_failure, Some(RunFailure::EventLimit));
    assert_eq!(r.events.len(), 7);
    assert_eq!(
        r.events[..5].iter().map(|e| e.kind).collect::<Vec<_>>(),
        [
            "admission-start",
            "independent-conversion-checked",
            "original-domain-admitted",
            "tour-producer-start",
            "tour-proposed",
        ]
    );
    let proposed = &r.events[4];
    let failure = &r.events[5];
    assert_eq!(failure.kind, "first-failure-or-finish");
    assert_eq!(failure.request, Some(1));
    assert_eq!(failure.cause, r.first_failure);
    assert!(r.events.iter().all(|e| e.evidence.is_none()));
    assert!(!r.events.iter().any(|e| matches!(
        e.kind,
        "request-frozen" | "checker-start" | "checker-end" | "tour-published"
    )));
    // Independently enumerated copy: 3 metadata + (1+9) tour + (1+8) cities
    // + (1+28) original pairs = 51 work; no request-frozen event debit occurs.
    assert_eq!(failure.driver.work - proposed.driver.work, 51);
    let copied_bytes = 9 * std::mem::size_of::<usize>() + 8 * 8 + 28 * 16;
    assert_eq!(
        failure.driver.requested_payload_bytes - proposed.driver.requested_payload_bytes,
        u64::try_from(copied_bytes).unwrap()
    );
    assert_eq!(failure.checker, proposed.checker);
    assert_eq!(r.checker, proposed.checker);
    assert!(r.last_snapshot.is_none());
    assert_eq!(r.cleanup.unwrap().work, 2);
    assert!(r.logical_controller_dropped);
    assert_eq!(
        r.events[6].kind,
        "logical-drain-completed-physical-unobserved"
    );
    assert!(r.events[6].request.is_none());
    assert_eq!(r.driver.unwrap(), failure.driver);
    assert_eq!(r.events[6].driver, failure.driver);
}

#[test]
fn trace_only_keeps_missing_physical_quantities_without_zero_claims() {
    let p = profile();
    let r = driver::run_attempt(&p, id(CaseId::Line8, Arm::StaticSkip), &mut Clock::new());
    assert!(r.first_failure.is_none());
    assert!(r.last_snapshot_usable);
    assert_eq!(r.physical_release, "NOT_OBSERVED");
    assert!(
        r.events
            .iter()
            .filter_map(|e| e.host)
            .all(|s| s.cpu_ns.is_none()
                && s.process_tree_memory_bytes.is_none()
                && s.transport_bytes.is_none())
    );
    assert!(
        r.deadline_enforcement
            .contains("physical preemption NOT_OBSERVED")
    );
}
#[test]
fn complete_collection_refuses_missing_metrics_before_controller_creation() {
    let mut p = profile();
    p.selected
        .insert("measurement_requirement".into(), "complete-tree-v1".into());
    let r = driver::run_attempt(&p, id(CaseId::Line8, Arm::StaticSkip), &mut Clock::new());
    assert_eq!(r.first_failure, Some(RunFailure::MissingCollector));
    assert!(r.events.is_empty());
    assert!(!r.logical_controller_dropped);
}
#[test]
fn external_hard_profile_cannot_infer_a_watchdog_from_timestamps() {
    let mut p = profile();
    p.selected
        .insert("deadline_enforcement".into(), "external-hard-v1".into());
    let r = driver::run_attempt(&p, id(CaseId::Line8, Arm::StaticSkip), &mut Clock::new());
    assert_eq!(r.first_failure, Some(RunFailure::MissingCollector));
    assert!(r.events.is_empty());
}
#[test]
fn added_trace_selections_are_required_and_unknown_modes_refuse() {
    let all = text();
    for key in [
        "measurement_requirement",
        "deadline_enforcement",
        "trace_output_cap_bytes",
        "trace_export_work_cap",
    ] {
        let shortened = all
            .lines()
            .filter(|s| !s.starts_with(&format!("{key}=")))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            matches!(Profile::parse(&shortened,65536),Err(ProfileFailure::Missing(k)) if k==key)
        );
    }
    let bad = all.replace(
        "deadline_enforcement=receive-on-return-v1",
        "deadline_enforcement=unregistered",
    );
    assert!(matches!(
        Profile::parse(&bad, 65536),
        Err(ProfileFailure::Unbound(_))
    ));
}
fn small_trace_profile() -> Profile {
    // No run uses this profile. An empty metadata fixture makes the research
    // export byte/work operand independently enumerable in the next controls.
    let mut p = profile();
    p.selected.clear();
    p
}
fn held_failure() -> driver::BatchFailure {
    driver::BatchFailure {
        cause: RunFailure::LaunchHeld,
        source_binding: None,
        storage: None,
    }
}
#[test]
fn trace_golden_bytes_and_independent_exact_work_operand() {
    use crate::trace::{self, Document, TraceBudget};
    let p = small_trace_profile();
    let f = held_failure();
    let mut out = Vec::new();
    let r = trace::write_document(
        &p,
        Document::Failure(&f),
        &mut out,
        TraceBudget {
            max_bytes: 23,
            work: 60,
        },
    )
    .unwrap();
    let expected = b"CW5TRACE\x01\x00\x00\x00\x00\x00\x00\x00\x00\x01\x06\x00\x00\xa5\x5a";
    assert_eq!(out.as_slice(), expected.as_slice());
    // Seven chunks of 9,8,1,1,1,1,2 bytes: 23+7=30 per pass.
    assert_eq!(r.measurement_work, 30);
    assert_eq!(r.ledger.work, 60);
    assert_eq!(r.bytes_written, 23);
    assert_eq!(r.ledger.requested_payload_bytes, 0);
    assert!(r.external_costs.contains("NOT_OBSERVED"));
}
#[test]
fn trace_one_short_write_budget_preserves_measurement_and_emits_nothing() {
    use crate::trace::{self, Document, TraceBudget, TraceCause};
    let p = small_trace_profile();
    let f = held_failure();
    let mut out = Vec::new();
    let e = trace::write_document(
        &p,
        Document::Failure(&f),
        &mut out,
        TraceBudget {
            max_bytes: 23,
            work: 59,
        },
    )
    .unwrap_err();
    assert_eq!(
        e.cause,
        TraceCause::MeterDebit {
            prefix: 30,
            requested: 30,
            limit: 59,
            cause: Failure::WorkLimit(Stage::Observation)
        }
    );
    assert_eq!(e.ledger.work, 30);
    assert_eq!(e.bytes_written, 0);
    assert_eq!(e.expected_bytes, Some(23));
    assert!(out.is_empty());
    assert_eq!(f.cause, RunFailure::LaunchHeld);
}
#[test]
fn trace_one_short_byte_budget_refuses_before_footer_or_sink_effect() {
    use crate::trace::{self, Document, TraceBudget, TraceCause};
    let p = small_trace_profile();
    let f = held_failure();
    let mut out = Vec::new();
    let e = trace::write_document(
        &p,
        Document::Failure(&f),
        &mut out,
        TraceBudget {
            max_bytes: 22,
            work: 60,
        },
    )
    .unwrap_err();
    assert_eq!(
        e.cause,
        TraceCause::ByteLimit {
            prefix: 21,
            requested: 2,
            limit: 22
        }
    );
    assert_eq!(e.ledger.work, 27);
    assert_eq!(e.bytes_written, 0);
    assert!(out.is_empty());
}
struct BrokenSink {
    left: usize,
    bytes: Vec<u8>,
}
impl std::io::Write for BrokenSink {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        if self.left == 0 {
            return Err(std::io::ErrorKind::BrokenPipe.into());
        }
        let n = b.len().min(self.left);
        self.left -= n;
        self.bytes.extend_from_slice(&b[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
#[test]
fn trace_partial_io_failure_preserves_paid_prefix_and_original_report() {
    use crate::trace::{self, Document, TraceBudget, TraceCause};
    let p = small_trace_profile();
    let f = held_failure();
    let mut w = BrokenSink {
        left: 12,
        bytes: Vec::new(),
    };
    let e = trace::write_document(
        &p,
        Document::Failure(&f),
        &mut w,
        TraceBudget {
            max_bytes: 23,
            work: 60,
        },
    )
    .unwrap_err();
    assert_eq!(e.cause, TraceCause::Io(std::io::ErrorKind::BrokenPipe));
    assert_eq!(e.bytes_written, 12);
    assert_eq!(w.bytes.len(), 12);
    assert_eq!(e.expected_bytes, Some(23));
    assert_eq!(e.ledger.work, 60);
    assert_eq!(f.cause, RunFailure::LaunchHeld);
    assert!(!w.bytes.ends_with(trace::FOOTER));
}
#[test]
fn trace_profile_and_exact_original_changes_remain_visible() {
    use crate::trace::{self, Document, TraceBudget};
    let p = profile();
    let mut r = driver::run_attempt(&p, id(CaseId::Line8, Arm::AcquireUse), &mut Clock::new());
    let b = TraceBudget {
        max_bytes: 1000000,
        work: 10000000,
    };
    let mut before = Vec::new();
    trace::write_document(&p, Document::Attempt(&r), &mut before, b).unwrap();
    let ev = r
        .events
        .iter_mut()
        .find_map(|e| e.evidence.as_mut())
        .unwrap();
    ev.original[0] += 1;
    let mut after = Vec::new();
    trace::write_document(&p, Document::Attempt(&r), &mut after, b).unwrap();
    assert_ne!(before, after);
    assert_eq!(before.len(), after.len());
    let mut p2 = profile();
    p2.selected.insert(
        "execution_authority_card".into(),
        "TEST_ONLY_OTHER_CARD".into(),
    );
    let mut different = Vec::new();
    trace::write_document(&p2, Document::Attempt(&r), &mut different, b).unwrap();
    assert_ne!(after, different);
}
#[test]
fn unknown_clock_uncertainty_is_missing_not_a_calibrated_zero() {
    let mut p = profile();
    p.selected
        .insert("clock_profile".into(), "std-instant-v1".into());
    let r = driver::run_attempt(&p, id(CaseId::Zero3, Arm::StaticSkip), &mut StdHost::new());
    assert!(r.first_failure.is_none());
    assert!(
        r.events
            .iter()
            .filter_map(|e| e.host)
            .all(|s| s.uncertainty_ns.is_none())
    );
    assert!(r.in_horizon_snapshot.is_none());
    // No J/score/availability certification is asserted from the real clock.
}

#[test]
fn calibrated_trace_retains_a_conservative_publication_checkpoint() {
    let p = profile();
    let r = driver::run_attempt(&p, id(CaseId::Line8, Arm::AcquireUse), &mut Clock::new());
    assert!(r.first_failure.is_none());
    assert_eq!(r.in_horizon_snapshot, r.last_snapshot);
    assert!(r.in_horizon_snapshot.is_some());
}
#[test]
fn interrupted_sink_is_a_preserved_failure_without_unbounded_retry() {
    use crate::trace::{self, Document, TraceBudget, TraceCause};
    struct Interrupted {
        calls: usize,
    }
    impl std::io::Write for Interrupted {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            self.calls += 1;
            Err(std::io::ErrorKind::Interrupted.into())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let p = small_trace_profile();
    let f = held_failure();
    let mut w = Interrupted { calls: 0 };
    let e = trace::write_document(
        &p,
        Document::Failure(&f),
        &mut w,
        TraceBudget {
            max_bytes: 23,
            work: 60,
        },
    )
    .unwrap_err();
    assert_eq!(e.cause, TraceCause::Io(std::io::ErrorKind::Interrupted));
    assert_eq!(e.ledger.work, 60);
    assert_eq!(e.bytes_written, 0);
    assert_eq!(w.calls, 1);
}

#[test]
fn unknown_origin_uncertainty_cannot_be_repaired_by_later_samples() {
    struct UnknownOrigin {
        calls: u64,
    }
    impl Host for UnknownOrigin {
        fn clock_profile(&self) -> &str {
            "test-step-v1"
        }
        fn collector_profile(&self) -> &str {
            "NOT_OBSERVED"
        }
        fn sample(&mut self) -> Result<HostSample, &'static str> {
            self.calls += 1;
            Ok(HostSample {
                monotonic_ns: self.calls,
                uncertainty_ns: if self.calls == 1 { None } else { Some(0) },
                cpu_ns: None,
                process_tree_memory_bytes: None,
                transport_bytes: None,
            })
        }
    }
    let p = profile();
    let r = driver::run_attempt(
        &p,
        id(CaseId::Line8, Arm::StaticSkip),
        &mut UnknownOrigin { calls: 0 },
    );
    assert!(r.first_failure.is_none());
    assert!(r.last_snapshot_usable);
    assert!(r.in_horizon_snapshot.is_none());
}
#[test]
fn late_publication_preserves_earlier_in_horizon_snapshot() {
    let p = profile();
    let baseline = driver::run_attempt(&p, id(CaseId::Line8, Arm::StaticSkip), &mut Clock::new());
    assert!(baseline.first_failure.is_none());
    assert!(baseline.in_horizon_snapshot.unwrap().lower.is_some());
    struct LatePublication {
        calls: u64,
    }
    impl Host for LatePublication {
        fn clock_profile(&self) -> &str {
            "test-step-v1"
        }
        fn collector_profile(&self) -> &str {
            "NOT_OBSERVED"
        }
        fn sample(&mut self) -> Result<HostSample, &'static str> {
            self.calls += 1;
            // Origin 1; admission events 2..4; two tours each use nine clock
            // samples 5..13 and 14..22; bound uses 23..31. The jump targets
            // the completed bound-publication observation, after Q returns.
            let t = if self.calls < 31 {
                self.calls
            } else {
                30_000_000_010 + self.calls
            };
            Ok(HostSample {
                monotonic_ns: t,
                uncertainty_ns: Some(0),
                cpu_ns: None,
                process_tree_memory_bytes: None,
                transport_bytes: None,
            })
        }
    }
    let r = driver::run_attempt(
        &p,
        id(CaseId::Line8, Arm::StaticSkip),
        &mut LatePublication { calls: 0 },
    );
    assert_eq!(r.first_failure, Some(RunFailure::AfterHorizon));
    assert!(r.last_snapshot.unwrap().lower.is_some()); // raw mathematical history
    let earlier = r.in_horizon_snapshot.unwrap();
    assert!(earlier.upper.is_some());
    assert!(earlier.lower.is_none());
    assert!(
        r.events
            .iter()
            .any(|e| e.kind == "checker-end" && e.request == Some(3))
    );
    assert!(!r.events.iter().any(|e| e.kind == "bound-published"));
}

#[test]
fn primary_timeout_and_exact_cleanup_clock_failure_are_both_retained() {
    let p = profile();
    let baseline = driver::run_attempt(
        &p,
        id(CaseId::Line8, Arm::AcquireUse),
        &mut Clock {
            t: 0,
            step: 1_000_000_000,
        },
    );
    assert_eq!(baseline.first_failure, Some(RunFailure::CheckTimeout));
    struct CleanupLoss {
        calls: u64,
    }
    impl Host for CleanupLoss {
        fn clock_profile(&self) -> &str {
            "test-step-v1"
        }
        fn collector_profile(&self) -> &str {
            "NOT_OBSERVED"
        }
        fn sample(&mut self) -> Result<HostSample, &'static str> {
            self.calls += 1;
            // First Q times out at sample10; the two drain samples are11/12.
            if self.calls == 12 {
                return Err("TEST_ONLY_CLEANUP_CLOCK_LOSS");
            }
            Ok(HostSample {
                monotonic_ns: self.calls * 1_000_000_000,
                uncertainty_ns: Some(0),
                cpu_ns: None,
                process_tree_memory_bytes: None,
                transport_bytes: None,
            })
        }
    }
    let r = driver::run_attempt(
        &p,
        id(CaseId::Line8, Arm::AcquireUse),
        &mut CleanupLoss { calls: 0 },
    );
    assert_eq!(r.first_failure, Some(RunFailure::CheckTimeout));
    assert_eq!(
        r.cleanup_failure,
        Some(RunFailure::Host("TEST_ONLY_CLEANUP_CLOCK_LOSS"))
    );
    assert_eq!(
        r.cleanup_observation_failures,
        [None, Some(RunFailure::Host("TEST_ONLY_CLEANUP_CLOCK_LOSS"))]
    );
    assert_eq!(r.cleanup.unwrap().work, 2);
    assert!(r.logical_controller_dropped);
    assert!(r.checker.unwrap().cumulative_used > 0);
    assert!(r.last_snapshot.is_none());
}
