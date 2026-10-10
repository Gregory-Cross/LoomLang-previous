//! Proposed reference-control integration selections; ALL NATIVE TESTS NOT RUN.
//! Fixed 9 -> 10 comb calibration, never a campaign or Loom receiving witness.
use cw4a_reference::reference_control::{
    ControlFailure, Publication, ReferenceContext, ReferenceControl, ReferenceProfile, Snapshot,
};
use cw4a_reference::*;
use loom_external_tsp_checker::model::{
    AtomCertificate, Contribution, Cut as CheckerCut, Disposition, Inconclusive, ProofFamily,
    Rational as CheckerRational, Rejected,
};

const COSTS: [i64; 15] = [2, 2, 1, 3, 3, 2, 3, 1, 3, 3, 3, 1, 2, 2, 2];
const SEED: [usize; 6] = [0, 3, 4, 5, 2, 1];

fn budget() -> KernelBudget {
    KernelBudget {
        work: 10_000_000,
        requested_payload_bytes: 16_000_000,
        proposals: 100,
    }
}

fn context() -> ReferenceContext {
    ReferenceContext {
        experiment: 1,
        epoch: 2,
        task: 3,
        occurrence: 4,
        attempt: 5,
        program: 6,
        policy: 7,
        state_schema: 8,
        recipient: 9,
        generation: 10,
        transition: 11,
        consumer_map: 12,
    }
}

fn profile() -> ReferenceProfile {
    ReferenceProfile {
        max_cities: 6,
        max_contributions: 2,
        max_cuts_per_inequality: 64,
        adapter: budget(),
        checker_work: 10_000_000,
        checker_scratch_cells: 100_000,
    }
}

fn receiver_with(profile: ReferenceProfile) -> ReferenceControl {
    ReferenceControl::new(
        vec![0, 1, 2, 3, 4, 5],
        COSTS.iter().map(|&cost| i128::from(cost)).collect(),
        context(),
        profile,
    )
    .unwrap()
}

fn receiver() -> ReferenceControl {
    receiver_with(profile())
}

fn producer_instance<'a>(meter: &mut Meter) -> Instance<'a> {
    Instance::new(
        6,
        &COSTS,
        NumericProfile {
            max_cities: 6,
            max_original_cost: i64::MAX,
            max_cuts_per_inequality: 64,
            max_inequalities: 2,
            max_abs_potential: 1_000_000,
        },
        meter,
    )
    .unwrap()
}

fn tour() -> TourProposal {
    let mut meter = Meter::new(budget());
    produce_tour(&producer_instance(&mut meter), &SEED, &[], 0, &mut meter).unwrap()
}

fn cuts() -> [Cut<'static>; 4] {
    [
        Cut {
            members: &[0, 1, 2],
            alpha: 1,
        },
        Cut {
            members: &[0, 3],
            alpha: 1,
        },
        Cut {
            members: &[1, 4],
            alpha: 1,
        },
        Cut {
            members: &[2, 5],
            alpha: 1,
        },
    ]
}

fn proof(beta: i128) -> Contribution {
    Contribution {
        inequality: AtomCertificate {
            cuts: vec![
                CheckerCut {
                    members: vec![0, 1, 2],
                    coefficient: 1,
                },
                CheckerCut {
                    members: vec![0, 3],
                    coefficient: 1,
                },
                CheckerCut {
                    members: vec![1, 4],
                    coefficient: 1,
                },
                CheckerCut {
                    members: vec![2, 5],
                    coefficient: 1,
                },
            ],
            atom_members: vec![vec![0], vec![1], vec![2], vec![3], vec![4], vec![5]],
            city_to_atom: vec![0, 1, 2, 3, 4, 5],
            auxiliary_upper: COSTS.iter().map(|&value| i128::from(value)).collect(),
            threshold: beta,
            family: ProofFamily::Enumeration,
        },
        multiplier: 1,
    }
}

fn bound(beta: Option<i128>) -> (BoundProposal, Vec<Contribution>) {
    let mut meter = Meter::new(budget());
    let original = producer_instance(&mut meter);
    let prepared = beta.map(|beta| {
        prepare_inequality(
            &original,
            SuppliedInequality {
                cuts: &cuts(),
                beta,
            },
            &mut meter,
        )
        .unwrap()
    });
    let inequalities: Vec<_> = prepared.iter().collect();
    let multipliers: &[i128] = if beta.is_some() { &[1] } else { &[] };
    let candidate = produce_bound(
        &original,
        0,
        1,
        &[0; 6],
        &inequalities,
        multipliers,
        &mut meter,
    )
    .unwrap();
    (candidate, beta.map(proof).into_iter().collect())
}

fn publish_tour(control: &mut ReferenceControl) {
    let request = control.request_tour(tour()).unwrap();
    let response = control.check(request).unwrap();
    assert_eq!(control.publish(response), Ok(Publication::ImprovedUpper));
}

fn publish_bound(control: &mut ReferenceControl, beta: Option<i128>) -> Publication {
    let (candidate, contributions) = bound(beta);
    let request = control.request_bound(candidate, contributions).unwrap();
    let response = control.check(request).unwrap();
    control.publish(response).unwrap()
}

fn snapshot(control: &ReferenceControl) -> Snapshot {
    control.checked_result().unwrap().unwrap().snapshot()
}

#[test]
fn positive_supplied_comb_strengthening_checks_before_publication() {
    let mut control = receiver();
    assert!(control.checked_result().unwrap().is_none());
    publish_tour(&mut control);
    assert_eq!(
        publish_bound(&mut control, None),
        Publication::ImprovedLower
    );
    let before = snapshot(&control);
    assert_eq!(
        before.upper,
        Some(CheckerRational {
            numerator: 10,
            denominator: 1
        })
    );
    assert_eq!(
        before.lower,
        Some(CheckerRational {
            numerator: 9,
            denominator: 1
        })
    );
    let (candidate, contributions) = bound(Some(10));
    let request = control.request_bound(candidate, contributions).unwrap();
    assert_eq!(request.context(), context());
    assert_eq!(request.profile(), profile());
    assert_eq!(request.previous_snapshot(), Some(before));
    let response = control.check(request).unwrap();
    assert!(response.outcome().is_ok());
    assert_eq!(snapshot(&control), before); // checker success alone is not publication.
    assert_eq!(control.publish(response), Ok(Publication::ImprovedLower));
    let after = snapshot(&control);
    assert_eq!(
        after.lower,
        Some(CheckerRational {
            numerator: 10,
            denominator: 1
        })
    );
    assert_eq!(after.upper, before.upper);
    assert!(after.published_request > before.published_request);
}

#[test]
fn redundant_checked_strengthening_keeps_original_snapshot() {
    let mut control = receiver();
    publish_tour(&mut control);
    publish_bound(&mut control, Some(10));
    let before = snapshot(&control);
    let spent = control.checker_observation().cumulative_used;
    assert_eq!(
        publish_bound(&mut control, Some(10)),
        Publication::Redundant
    );
    assert_eq!(snapshot(&control), before);
    assert!(control.checker_observation().cumulative_used > spent);
}

#[test]
fn invalid_supplied_beta_keeps_last_checked_state() {
    let mut control = receiver();
    publish_tour(&mut control);
    publish_bound(&mut control, None);
    let before = snapshot(&control);
    let (candidate, contributions) = bound(Some(11));
    let request = control.request_bound(candidate, contributions).unwrap();
    let response = control.check(request).unwrap();
    assert_eq!(
        response.outcome().as_ref().unwrap_err().disposition,
        Disposition::Rejected(Rejected::AtomThresholdFalse)
    );
    assert!(matches!(
        control.publish(response),
        Err(ControlFailure::Checker(_))
    ));
    assert_eq!(snapshot(&control), before);
    assert_eq!(control.pending_id(), None);
}

#[test]
fn stale_response_does_not_clear_the_new_pending_request() {
    let mut control = receiver();
    publish_tour(&mut control);
    publish_bound(&mut control, None);
    let before = snapshot(&control);
    let (candidate, contributions) = bound(Some(10));
    let old_request = control.request_bound(candidate, contributions).unwrap();
    let old_id = old_request.id();
    let old_response = control.check(old_request).unwrap();
    control.cancel_pending().unwrap();
    let (candidate, contributions) = bound(None);
    let new_request = control.request_bound(candidate, contributions).unwrap();
    let new_id = new_request.id();
    assert!(new_id > old_id);
    assert_eq!(
        control.publish(old_response),
        Err(ControlFailure::StaleRequest)
    );
    assert_eq!(control.pending_id(), Some(new_id));
    assert_eq!(snapshot(&control), before);
    let new_response = control.check(new_request).unwrap();
    assert_eq!(control.publish(new_response), Ok(Publication::Redundant));
}

#[test]
fn wrong_receiver_rejects_even_an_equal_serial_and_context() {
    let mut a = receiver();
    let mut b = receiver();
    let request_a = a.request_tour(tour()).unwrap();
    let request_b = b.request_tour(tour()).unwrap();
    assert_eq!(request_a.id(), request_b.id());
    assert_eq!(request_a.context(), request_b.context());
    let response_a = a.check(request_a).unwrap();
    let before = b.adapter_counters().work;
    assert_eq!(b.publish(response_a), Err(ControlFailure::WrongRequest));
    assert!(b.adapter_counters().work > before);
    assert_eq!(b.pending_id(), Some(request_b.id()));
    assert!(b.checked_result().unwrap().is_none());
    let response_b = b.check(request_b).unwrap();
    assert_eq!(b.publish(response_b), Ok(Publication::ImprovedUpper));
}

#[test]
fn interrupted_check_preserves_snapshot_and_prior_expenditure() {
    let mut control = receiver();
    publish_tour(&mut control);
    publish_bound(&mut control, None);
    let before = snapshot(&control);
    let used = control.checker_observation().cumulative_used;
    let (candidate, contributions) = bound(Some(10));
    let request = control.request_bound(candidate, contributions).unwrap();
    control.interrupt();
    let response = control.check(request).unwrap();
    assert_eq!(response.observation().cumulative_used, used);
    assert_eq!(
        response.outcome().as_ref().unwrap_err().disposition,
        Disposition::Inconclusive(Inconclusive::Interrupted)
    );
    assert!(matches!(
        control.publish(response),
        Err(ControlFailure::Checker(_))
    ));
    assert_eq!(snapshot(&control), before);
}

#[test]
fn cumulative_checker_refusal_keeps_the_domain_prefix() {
    // Independent source operands: one domain header + 6*5/2 city comparisons
    // + all 15 original costs = 31. No work is renewed for the tour's scope step.
    let mut parameters = profile();
    parameters.checker_work = 31;
    let mut control = receiver_with(parameters);
    assert_eq!(control.checker_observation().cumulative_used, 31);
    let request = control.request_tour(tour()).unwrap();
    let response = control.check(request).unwrap();
    assert_eq!(
        response.outcome().as_ref().unwrap_err().disposition,
        Disposition::Inconclusive(Inconclusive::WorkExhausted)
    );
    assert_eq!(response.observation().cumulative_used, 31);
    assert!(matches!(
        control.publish(response),
        Err(ControlFailure::Checker(_))
    ));
    assert!(control.checked_result().unwrap().is_none());
}

#[test]
fn tour_copy_exact_and_one_short_preserve_allocation_boundary() {
    // A full six-city tour plus closing city: seven usize payloads, 56 bytes
    // on the pinned GNU x64 baseline. This expected operand is not a replay.
    assert_eq!(std::mem::size_of::<usize>(), 8);
    let mut exact_parameters = profile();
    exact_parameters.adapter.requested_payload_bytes = 56;
    let mut exact = receiver_with(exact_parameters);
    let request = exact.request_tour(tour()).unwrap();
    assert_eq!(exact.adapter_counters().requested_payload_bytes, 56);
    let response = exact.check(request).unwrap();
    assert_eq!(exact.publish(response), Ok(Publication::ImprovedUpper));

    let mut short_parameters = profile();
    short_parameters.adapter.requested_payload_bytes = 55;
    let mut short = receiver_with(short_parameters);
    assert!(matches!(
        short.request_tour(tour()),
        Err(ControlFailure::Adapter(Failure::PayloadLimit(
            Stage::Observation
        )))
    ));
    assert_eq!(short.adapter_counters().requested_payload_bytes, 0);
    assert_eq!(short.pending_id(), None);
    assert!(short.checked_result().unwrap().is_none());
}

#[test]
fn mutable_producer_cost_cannot_mint_a_checked_upper() {
    let mut control = receiver();
    let mut proposed = tour();
    proposed.proposed_cost = 11;
    let request = control.request_tour(proposed).unwrap();
    let response = control.check(request).unwrap();
    assert_eq!(
        response.outcome().as_ref().unwrap_err().disposition,
        Disposition::Rejected(Rejected::ClaimValueMismatch)
    );
    assert!(matches!(
        control.publish(response),
        Err(ControlFailure::Checker(_))
    ));
    assert!(control.checked_result().unwrap().is_none());
}

#[test]
fn an_unchecked_draft_stays_held_after_type_becomes_inhabitable() {
    let plan = MatchedPlan {
        cities: 6,
        original_costs: &COSTS,
        seed: &SEED,
        numeric: producer_instance(&mut Meter::new(budget())).profile(),
        conventional: &[],
        optional: &[],
        policy: Policy {
            tour_starts: &[],
            two_opt_sweeps: 0,
            root: 0,
            scale: 1,
            baseline_steps: &[],
            continuation_steps: &[],
            conventional_multipliers: &[],
            optional_multipliers: &[],
        },
        budget: budget(),
    };
    let report = prepare_arm(&plan, Arm::StaticSkip);
    assert!(report.first_failure.is_none());
    assert!(report.checked_result().is_err());
}

#[test]
fn failed_admission_returns_both_spent_prefixes() {
    let mut parameters = profile();
    parameters.checker_work = 20;
    let failure = match ReferenceControl::new(
        vec![0, 1, 2, 3, 4, 5],
        COSTS.iter().map(|&cost| i128::from(cost)).collect(),
        context(),
        parameters,
    ) {
        Err(failure) => failure,
        Ok(_) => panic!("twenty units cannot complete the 31-unit domain admission"),
    };
    assert_eq!(failure.adapter.work, 1);
    assert_eq!(failure.checker.cumulative_used, 20);
    assert!(matches!(
        failure.cause,
        ControlFailure::Checker(ref failure)
            if failure.disposition == Disposition::Inconclusive(Inconclusive::WorkExhausted)
    ));
}
