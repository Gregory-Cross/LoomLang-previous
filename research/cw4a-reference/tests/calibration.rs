//! Owning controls authored for the later writer. ALL NATIVE TESTS NOT RUN.
//! Constants come from the CW4A supplied paper calibration, not this producer.
use cw4a_reference::*;

const COSTS: [i64; 15] = [2, 2, 1, 3, 3, 2, 3, 1, 3, 3, 3, 1, 2, 2, 2];
const SEED: [usize; 6] = [0, 3, 4, 5, 2, 1];
const BAD_SEED: [usize; 6] = [0, 1, 2, 3, 4, 5];

fn profile() -> NumericProfile {
    NumericProfile {
        max_cities: 1000,
        max_original_cost: i64::MAX,
        max_cuts_per_inequality: 64,
        max_inequalities: 2,
        max_abs_potential: 1_000_000,
    }
}
fn budget() -> KernelBudget {
    KernelBudget {
        work: 10_000_000,
        requested_payload_bytes: 16_000_000,
        proposals: 100,
    }
}
fn meter() -> Meter {
    Meter::new(budget())
}
fn instance<'a>(n: usize, costs: &'a [i64], m: &mut Meter) -> Instance<'a> {
    Instance::new(n, costs, profile(), m).unwrap()
}
fn comb_cuts() -> [Cut<'static>; 4] {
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
fn comb(i: &Instance<'_>, m: &mut Meter) -> PreparedInequality {
    prepare_inequality(
        i,
        SuppliedInequality {
            cuts: &comb_cuts(),
            beta: 10,
        },
        m,
    )
    .unwrap()
}
fn proposed_values(report: &DraftReport) -> Vec<Rational> {
    report
        .bound_trace
        .iter()
        .map(|t| t.proposal.proposed_corrected)
        .collect()
}
fn plan<'a>(
    conventional: &'a [SuppliedInequality<'a>],
    optional: &'a [SuppliedInequality<'a>],
    conventional_ell: &'a [i128],
    optional_ell: &'a [i128],
) -> MatchedPlan<'a> {
    MatchedPlan {
        cities: 6,
        original_costs: &COSTS,
        seed: &SEED,
        numeric: profile(),
        conventional,
        optional,
        policy: Policy {
            tour_starts: &[0, 1, 2, 3, 4, 5],
            two_opt_sweeps: 8,
            root: 0,
            scale: 1,
            baseline_steps: &[1, 1, 0],
            continuation_steps: &[1, 0],
            conventional_multipliers: conventional_ell,
            optional_multipliers: optional_ell,
        },
        budget: budget(),
    }
}

#[test]
fn supplied_tour_costs_are_10_and_14() {
    let mut m = meter();
    let i = instance(6, &COSTS, &mut m);
    let good = produce_tour(&i, &SEED, &[], 0, &mut m).unwrap();
    let bad = produce_tour(&i, &BAD_SEED, &[], 0, &mut m).unwrap();
    assert_eq!((good.proposed_cost, bad.proposed_cost), (10, 14));
}

#[test]
fn common_multistart_two_opt_improves_bad_seed() {
    let mut m = meter();
    let i = instance(6, &COSTS, &mut m);
    let candidate = produce_tour(&i, &BAD_SEED, &[0, 1, 2, 3, 4, 5], 8, &mut m).unwrap();
    assert_eq!(candidate.seed_cost, 14);
    assert_eq!(candidate.proposed_cost, 10);
    let mut order = candidate.order;
    order.sort_unstable();
    assert_eq!(order, vec![0, 1, 2, 3, 4, 5]);
}

#[test]
fn comb_coefficients_match_paper_packed_costs() {
    let mut m = meter();
    let i = instance(6, &COSTS, &mut m);
    let q = comb(&i, &mut m);
    assert_eq!(q.atoms(), 6);
    assert_eq!(
        q.proposed_coefficients(),
        &[2, 2, 1, 3, 3, 2, 3, 1, 3, 3, 3, 1, 2, 2, 2]
    );
}

#[test]
fn zero_price_root_tree_proposes_9() {
    let mut m = meter();
    let i = instance(6, &COSTS, &mut m);
    let b = produce_bound(&i, 0, 1, &[0; 6], &[], &[], &mut m).unwrap();
    assert_eq!(b.proposed_minimum, 9);
    assert_eq!(
        b.proposed_corrected,
        Rational {
            numerator: 9,
            denominator: 1
        }
    );
    assert_eq!(b.tree.len(), 6);
    assert_eq!(b.degrees.iter().sum::<usize>(), 12);
    assert_eq!(b.degrees[0], 2);
    assert_eq!(b.tree.iter().filter(|e| e.u == 0 || e.v == 0).count(), 2);
}

#[test]
fn comb_unit_price_proposes_10_without_trusting_it() {
    let mut m = meter();
    let i = instance(6, &COSTS, &mut m);
    let q = comb(&i, &mut m);
    let b = produce_bound(&i, 0, 1, &[0; 6], &[&q], &[1], &mut m).unwrap();
    assert_eq!(b.proposed_minimum, 0);
    assert_eq!(
        b.proposed_corrected,
        Rational {
            numerator: 10,
            denominator: 1
        }
    );
    assert!(b.tree.iter().all(|e| e.proposed_weight == 0));
}

#[test]
fn negative_modified_weights_are_not_zero_sentinels() {
    let mut m = meter();
    let i = instance(6, &COSTS, &mut m);
    let q = comb(&i, &mut m);
    let b = produce_bound(&i, 0, 1, &[0; 6], &[&q], &[2], &mut m).unwrap();
    assert_eq!(b.proposed_minimum, -18);
    assert_eq!(
        b.proposed_corrected,
        Rational {
            numerator: 2,
            denominator: 1
        }
    );
    assert!(b.tree.iter().all(|e| e.proposed_weight < 0));
}

#[test]
fn negative_potentials_keep_degree_correction() {
    let mut m = meter();
    let i = instance(6, &COSTS, &mut m);
    let b = produce_bound(&i, 0, 1, &[-1; 6], &[], &[], &mut m).unwrap();
    assert_eq!(b.proposed_minimum, -3);
    assert_eq!(
        b.proposed_corrected,
        Rational {
            numerator: 9,
            denominator: 1
        }
    );
}

#[test]
fn scale_is_retained_exactly() {
    let mut m = meter();
    let i = instance(6, &COSTS, &mut m);
    let q = comb(&i, &mut m);
    let b = produce_bound(&i, 0, 2, &[0; 6], &[&q], &[2], &mut m).unwrap();
    assert_eq!(b.proposed_minimum, 0);
    assert_eq!(
        b.proposed_corrected,
        Rational {
            numerator: 20,
            denominator: 2
        }
    );
}

#[test]
fn nonintegral_result_is_not_rounded() {
    let mut m = meter();
    let i = instance(4, &[2; 6], &mut m);
    let b = produce_bound(&i, 0, 3, &[0, 1, 0, 0], &[], &[], &mut m).unwrap();
    assert_eq!(b.proposed_minimum, 25);
    assert_eq!(
        b.proposed_corrected,
        Rational {
            numerator: 23,
            denominator: 3
        }
    );
}

#[test]
fn conventional_singleton_inequality_is_available() {
    let cuts = [
        Cut {
            members: &[0],
            alpha: 1,
        },
        Cut {
            members: &[1],
            alpha: 1,
        },
        Cut {
            members: &[2],
            alpha: 1,
        },
        Cut {
            members: &[3],
            alpha: 1,
        },
        Cut {
            members: &[4],
            alpha: 1,
        },
        Cut {
            members: &[5],
            alpha: 1,
        },
    ];
    let mut m = meter();
    let i = instance(6, &COSTS, &mut m);
    let q = prepare_inequality(
        &i,
        SuppliedInequality {
            cuts: &cuts,
            beta: 12,
        },
        &mut m,
    )
    .unwrap();
    assert_eq!(q.proposed_coefficients(), &[2; 15]);
    let b = produce_bound(&i, 0, 1, &[0; 6], &[&q], &[1], &mut m).unwrap();
    assert_eq!(
        b.proposed_corrected,
        Rational {
            numerator: 9,
            denominator: 1
        }
    );
}

#[test]
fn fixed_two_inequality_bundle_is_not_an_optimizer_search() {
    let cuts2 = [
        Cut {
            members: &[0, 1, 3],
            alpha: 1,
        },
        Cut {
            members: &[0, 4],
            alpha: 1,
        },
        Cut {
            members: &[1, 2],
            alpha: 1,
        },
        Cut {
            members: &[3, 5],
            alpha: 1,
        },
    ];
    let mut m = meter();
    let i = instance(6, &COSTS, &mut m);
    let q1 = comb(&i, &mut m);
    let q2 = prepare_inequality(
        &i,
        SuppliedInequality {
            cuts: &cuts2,
            beta: 10,
        },
        &mut m,
    )
    .unwrap();
    let one = produce_bound(&i, 0, 1, &[0; 6], &[&q1, &q2], &[1, 0], &mut m).unwrap();
    let two = produce_bound(&i, 0, 1, &[0; 6], &[&q1, &q2], &[1, 1], &mut m).unwrap();
    assert_eq!(
        one.proposed_corrected,
        Rational {
            numerator: 10,
            denominator: 1
        }
    );
    assert_eq!(two.proposed_minimum, -18);
    assert_eq!(
        two.proposed_corrected,
        Rational {
            numerator: 2,
            denominator: 1
        }
    );
}

#[test]
fn smallest_domain_and_zero_original_costs_are_supported() {
    let mut m = meter();
    let i = instance(3, &[0; 3], &mut m);
    let t = produce_tour(&i, &[0, 1, 2], &[0, 1, 2], 4, &mut m).unwrap();
    let b = produce_bound(&i, 2, 1, &[0; 3], &[], &[], &mut m).unwrap();
    assert_eq!(t.proposed_cost, 0);
    assert_eq!(b.proposed_corrected.numerator, 0);
    assert_eq!(b.tree.len(), 3);
    assert_eq!(b.degrees, vec![2, 2, 2]);
}

#[test]
fn duplicate_and_complement_cuts_preserve_mass() {
    let cuts = [
        Cut {
            members: &[0],
            alpha: 2,
        },
        Cut {
            members: &[0],
            alpha: 3,
        },
        Cut {
            members: &[1, 2],
            alpha: 4,
        },
        Cut {
            members: &[1],
            alpha: 1,
        },
    ];
    let mut m = meter();
    let i = instance(3, &[1; 3], &mut m);
    let q = prepare_inequality(
        &i,
        SuppliedInequality {
            cuts: &cuts,
            beta: 0,
        },
        &mut m,
    )
    .unwrap();
    assert_eq!(q.atoms(), 3);
    assert_eq!(q.proposed_coefficients(), &[10, 9, 1]);
}

#[test]
fn all_zero_signature_city_is_an_atom() {
    let cuts = [
        Cut {
            members: &[0],
            alpha: 1,
        },
        Cut {
            members: &[1],
            alpha: 1,
        },
        Cut {
            members: &[2],
            alpha: 1,
        },
    ];
    let mut m = meter();
    let i = instance(4, &[1; 6], &mut m);
    let q = prepare_inequality(
        &i,
        SuppliedInequality {
            cuts: &cuts,
            beta: 0,
        },
        &mut m,
    )
    .unwrap();
    assert_eq!(q.atoms(), 4);
    assert_eq!(q.proposed_coefficients(), &[2, 2, 1, 2, 1, 1]);
}

#[test]
fn unsupported_atoms_refuse_with_the_spent_prefix() {
    let mut m = meter();
    let i = instance(4, &[1; 6], &mut m);
    let prior = m.counters();
    let q = prepare_inequality(
        &i,
        SuppliedInequality {
            cuts: &[Cut {
                members: &[0, 1],
                alpha: 1,
            }],
            beta: 2,
        },
        &mut m,
    );
    assert!(matches!(q, Err(Failure::UnsupportedProofProfile)));
    assert!(m.counters().work > prior.work);
    assert!(m.counters().requested_payload_bytes > 0);
}

#[test]
fn malformed_domain_cut_and_seed_are_named_refusals() {
    let mut m = meter();
    assert!(matches!(
        Instance::new(3, &[1, 1], profile(), &mut m),
        Err(Failure::Malformed("complete packed extent"))
    ));
    assert!(matches!(
        Instance::new(3, &[1, -1, 1], profile(), &mut m),
        Err(Failure::Malformed("original cost envelope"))
    ));
    let i = instance(3, &[1; 3], &mut m);
    assert!(matches!(
        prepare_inequality(
            &i,
            SuppliedInequality {
                cuts: &[Cut {
                    members: &[0],
                    alpha: -1
                }],
                beta: 0
            },
            &mut m
        ),
        Err(Failure::Malformed("proper nonnegative cut"))
    ));
    assert!(matches!(
        prepare_inequality(
            &i,
            SuppliedInequality {
                cuts: &[Cut {
                    members: &[0, 0],
                    alpha: 1
                }],
                beta: 0
            },
            &mut m
        ),
        Err(Failure::Malformed("cut city/order/duplicate"))
    ));
    assert!(matches!(
        produce_tour(&i, &[0, 0, 2], &[], 0, &mut m),
        Err(Failure::Malformed("seed tour permutation"))
    ));
}

#[test]
fn arithmetic_overflow_does_not_become_a_bound() {
    let mut m = meter();
    let i = instance(3, &[2; 3], &mut m);
    assert!(matches!(
        produce_bound(&i, 0, i128::MAX, &[0; 3], &[], &[], &mut m),
        Err(Failure::ArithmeticOverflow(Stage::Weights))
    ));
    assert_eq!(m.counters().proposals, 0);
}

#[test]
fn price_envelope_and_negative_multiplier_refuse() {
    let mut m = meter();
    let i = instance(6, &COSTS, &mut m);
    let q = comb(&i, &mut m);
    assert!(matches!(
        produce_bound(&i, 0, 1, &[1_000_001; 6], &[], &[], &mut m),
        Err(Failure::PriceEnvelope)
    ));
    assert!(matches!(
        produce_bound(&i, 0, 1, &[0; 6], &[&q], &[-1], &mut m),
        Err(Failure::Malformed(
            "inequality extent/nonnegative multiplier"
        ))
    ));
}

#[test]
fn valid_input_beyond_a_capacity_is_not_a_false_claim() {
    let mut m = meter();
    let mut limits = profile();
    limits.max_cities = 3;
    assert!(matches!(
        Instance::new(4, &[1; 6], limits, &mut m),
        Err(Failure::CapacityEnvelope("city population"))
    ));
    limits.max_original_cost = 0;
    assert!(matches!(
        Instance::new(3, &[1; 3], limits, &mut m),
        Err(Failure::CapacityEnvelope("original cost magnitude"))
    ));
    assert_eq!(m.counters().proposals, 0);
}

#[test]
fn exact_and_one_short_work_preserve_earlier_debits() {
    // Independent operands: 3 prior units followed by a 5-unit operation.
    let mut exact = Meter::new(KernelBudget {
        work: 8,
        requested_payload_bytes: 0,
        proposals: 0,
    });
    exact.charge(Stage::Seed, 3).unwrap();
    exact.charge(Stage::Tree, 5).unwrap();
    assert_eq!(exact.counters().work, 8);
    let mut short = Meter::new(KernelBudget {
        work: 7,
        requested_payload_bytes: 0,
        proposals: 0,
    });
    short.charge(Stage::Seed, 3).unwrap();
    assert_eq!(
        short.charge(Stage::Tree, 5),
        Err(Failure::WorkLimit(Stage::Tree))
    );
    assert_eq!(short.counters().work, 3);
    assert_eq!(short.counters().work_by_stage[Stage::Tree as usize], 0);
}

#[test]
fn complete_admission_has_independent_exact_and_one_short_operands() {
    // N=3 has three packed edges: one domain debit plus three cost reads.
    let mut exact = Meter::new(KernelBudget {
        work: 4,
        requested_payload_bytes: 0,
        proposals: 0,
    });
    assert!(Instance::new(3, &[1; 3], profile(), &mut exact).is_ok());
    let mut short = Meter::new(KernelBudget {
        work: 3,
        requested_payload_bytes: 0,
        proposals: 0,
    });
    assert!(matches!(
        Instance::new(3, &[1; 3], profile(), &mut short),
        Err(Failure::WorkLimit(Stage::Admission))
    ));
    assert_eq!(short.counters().work, 3);
    assert_eq!(short.counters().proposals, 0);
}

#[test]
fn every_arm_uses_the_same_seed_tour_and_conventional_prefix() {
    let cuts = comb_cuts();
    let optional = [SuppliedInequality {
        cuts: &cuts,
        beta: 10,
    }];
    let p = plan(&[], &optional, &[], &[1]);
    let static_report = prepare_arm(&p, Arm::StaticSkip);
    let masked = prepare_arm(&p, Arm::AcquireMask);
    let used = prepare_arm(&p, Arm::AcquireUse);
    for report in [&static_report, &masked, &used] {
        assert_eq!(report.first_failure, None);
        assert_eq!(report.tour.as_ref().unwrap().seed_cost, 10);
    }
    assert_eq!(
        static_report.tour.as_ref().unwrap().order,
        masked.tour.as_ref().unwrap().order
    );
    assert_eq!(
        masked.tour.as_ref().unwrap().order,
        used.tour.as_ref().unwrap().order
    );
    let prefix = |r: &DraftReport| {
        r.bound_trace
            .iter()
            .filter(|t| t.phase == TrialPhase::Conventional)
            .map(|t| t.proposal.proposed_corrected)
            .collect::<Vec<_>>()
    };
    assert_eq!(prefix(&static_report), prefix(&masked));
    assert_eq!(prefix(&masked), prefix(&used));
    assert_eq!(proposed_values(&static_report), proposed_values(&masked));
}

#[test]
fn mask_and_use_pay_identical_proposal_acquisition_work() {
    let cuts = comb_cuts();
    let optional = [SuppliedInequality {
        cuts: &cuts,
        beta: 10,
    }];
    let p = plan(&[], &optional, &[], &[1]);
    let mask = prepare_arm(&p, Arm::AcquireMask);
    let used = prepare_arm(&p, Arm::AcquireUse);
    let skip = prepare_arm(&p, Arm::StaticSkip);
    assert_eq!(
        mask.acquisition,
        Acquisition::PreparedUnderHypothesis { count: 1 }
    );
    assert_eq!(mask.acquisition, used.acquisition);
    for stage in [Stage::Acquisition, Stage::Mapping] {
        assert_eq!(
            mask.counters.work_by_stage[stage as usize],
            used.counters.work_by_stage[stage as usize]
        );
    }
    assert!(mask.counters.work > skip.counters.work);
    assert_eq!(skip.acquisition, Acquisition::Skipped);
    assert!(mask.holds().full_cost_and_funding_not_observed);
}

#[test]
fn masked_beta_cannot_enter_continuation_numerics() {
    let cuts = comb_cuts();
    let optional_a = [SuppliedInequality {
        cuts: &cuts,
        beta: 10,
    }];
    let optional_b = [SuppliedInequality {
        cuts: &cuts,
        beta: 999,
    }];
    let p_a = plan(&[], &optional_a, &[], &[1]);
    let p_b = plan(&[], &optional_b, &[], &[1]);
    let a = prepare_arm(&p_a, Arm::AcquireMask);
    let b = prepare_arm(&p_b, Arm::AcquireMask);
    assert_eq!(a.first_failure, None);
    assert_eq!(b.first_failure, None);
    assert_eq!(proposed_values(&a), proposed_values(&b));
    assert_eq!(a.counters, b.counters);
    assert_eq!(
        a.tour.as_ref().unwrap().proposed_cost,
        b.tour.as_ref().unwrap().proposed_cost
    );
}

#[test]
fn static_receives_supplied_conventional_strengthening() {
    let cuts = comb_cuts();
    let conventional = [SuppliedInequality {
        cuts: &cuts,
        beta: 10,
    }];
    let p = plan(&conventional, &[], &[1], &[]);
    let report = prepare_arm(&p, Arm::StaticSkip);
    assert_eq!(report.first_failure, None);
    assert_eq!(
        report.bound_trace[0].proposal.proposed_corrected,
        Rational {
            numerator: 10,
            denominator: 1
        }
    );
    assert!(
        report
            .bound_trace
            .iter()
            .all(|t| t.proposal.multipliers == [1])
    );
    assert!(report.holds().static_competence_not_qualified);
}

#[test]
fn bad_optional_proposal_keeps_the_unverified_conventional_prefix() {
    let bad = [SuppliedInequality {
        cuts: &[Cut {
            members: &[0],
            alpha: -1,
        }],
        beta: 0,
    }];
    let p = plan(&[], &bad, &[], &[1]);
    let report = prepare_arm(&p, Arm::AcquireUse);
    assert_eq!(
        report.first_failure,
        Some(Failure::Malformed("proper nonnegative cut"))
    );
    assert_eq!(report.acquisition, Acquisition::Incomplete { completed: 0 });
    assert!(report.tour.is_some());
    assert_eq!(report.bound_trace.len(), 4);
    assert!(
        report
            .bound_trace
            .iter()
            .all(|t| t.phase == TrialPhase::Conventional)
    );
    assert!(report.counters.work_by_stage[Stage::Acquisition as usize] > 0);
    assert!(report.checked_result().is_err());
}

#[test]
fn invalid_threshold_is_never_published_as_checked() {
    // beta=11 is the supplied invalid-threshold mutation. This producer does
    // NOT certify or reject its validity; the independent checker is missing.
    let cuts = comb_cuts();
    let optional = [SuppliedInequality {
        cuts: &cuts,
        beta: 11,
    }];
    let mut p = plan(&[], &optional, &[], &[1]);
    p.policy.baseline_steps = &[];
    p.policy.continuation_steps = &[];
    let report = prepare_arm(&p, Arm::AcquireUse);
    assert_eq!(report.first_failure, None);
    assert_eq!(
        report
            .bound_trace
            .last()
            .unwrap()
            .proposal
            .proposed_corrected,
        Rational {
            numerator: 11,
            denominator: 1
        }
    );
    assert!(report.checked_result().is_err());
    assert!(report.holds().independent_checks_not_observed);
}

#[test]
fn failed_suffix_does_not_refund_work_or_erase_prior_proposals() {
    let cuts = comb_cuts();
    let optional = [SuppliedInequality {
        cuts: &cuts,
        beta: 10,
    }];
    let mut p = plan(&[], &optional, &[], &[1]);
    p.policy.baseline_steps = &[];
    p.budget.proposals = 2; // one tour + one baseline; next proposal is denied.
    let report = prepare_arm(&p, Arm::AcquireUse);
    assert_eq!(report.first_failure, Some(Failure::ProposalLimit));
    assert_eq!(report.bound_trace.len(), 1);
    assert!(report.tour.is_some());
    assert_eq!(report.counters.proposals, 2);
    assert!(report.counters.work_by_stage[Stage::Mapping as usize] > 0);
    assert!(report.checked_result().is_err());
}

#[test]
fn observation_scan_has_its_own_budget() {
    let mut p = plan(&[], &[], &[], &[]);
    p.policy.baseline_steps = &[];
    p.policy.continuation_steps = &[];
    let report = prepare_arm(&p, Arm::StaticSkip);
    assert_eq!(report.bound_trace.len(), 2);
    let prior = report.counters;
    let mut exact = Meter::new(KernelBudget {
        work: 2,
        requested_payload_bytes: 0,
        proposals: 0,
    });
    assert!(report.best_proposed_index(&mut exact).unwrap().is_some());
    let mut short = Meter::new(KernelBudget {
        work: 1,
        requested_payload_bytes: 0,
        proposals: 0,
    });
    assert_eq!(
        report.best_proposed_index(&mut short),
        Err(Failure::WorkLimit(Stage::Observation))
    );
    assert_eq!(short.counters().work, 1);
    assert_eq!(report.counters, prior);
}
