//! Local counters do not select the operational eleven-reserve account.
use loom_external_tsp_checker::{association::*, check_mathematics, meter::Meter, model::*};
fn matrix(n: usize, costs: &[i128]) -> Matrix {
    Matrix::new(
        (0..n as u64).collect(),
        costs.to_vec(),
        &mut Meter::new(10_000, 100),
    )
    .unwrap()
}
fn tour(order: &[usize], n: i128) -> Claim {
    Claim::Tour(TourCertificate {
        closed_order: order.to_vec(),
        claimed: Rational::new(n, 1).unwrap(),
    })
}

// V25
#[test]
fn interruption_preserves_published_fact() {
    let original = matrix(4, &[2, 3, 4, 5, 6, 7]);
    let before = original.clone();
    let claim = tour(&[0, 1, 2, 3, 0], 18);
    let mut meter = Meter::new(100, 4);
    meter.charge(5, "prior-charged-attempt").unwrap();
    meter.interrupt();
    assert_eq!(
        check_mathematics(&original, Scope::GlobalOriginal, &claim, &mut meter)
            .unwrap_err()
            .disposition,
        Disposition::Inconclusive(Inconclusive::Interrupted)
    );
    assert_eq!(meter.used(), 5);
    assert_eq!(meter.live_cells(), 0);
    assert_eq!(original, before);
    assert_eq!(
        require_receiver().unwrap_err().disposition,
        Disposition::Inconclusive(Inconclusive::HeldReceiver)
    );
}

// V30
#[test]
#[ignore = "HELD: eleven operational reserve rates/amounts; body covers the current refusal only"]
fn each_reserve_exact_and_one_short() {
    // Real R/R-1 values for all eleven reserves are deliberately not fabricated.
    assert_eq!(
        require_operational_reserves().unwrap_err().disposition,
        Disposition::Inconclusive(Inconclusive::HeldResourceAccount)
    );
}

// V31
#[test]
fn checked_numeric_and_count_envelopes() {
    // P: the local i128 tour sum exactly reaches the representable maximum.
    let m = matrix(3, &[i128::MAX - 2, 1, 1]);
    let mut exact = Meter::new(1000, 100);
    assert_eq!(
        check_mathematics(
            &m,
            Scope::GlobalOriginal,
            &tour(&[0, 1, 2, 0], i128::MAX),
            &mut exact
        )
        .unwrap(),
        MathematicalValue::TourUpper(Rational::new(i128::MAX, 1).unwrap())
    );
    // D: established invalid original costs/denominator, with enough local funding.
    let bad = Matrix::new(vec![0, 1, 2], vec![-1, 1, 1], &mut Meter::new(1000, 100)).unwrap_err();
    assert_eq!(
        bad.disposition,
        Disposition::Rejected(Rejected::SubjectMismatch)
    );
    let mut malformed = tour(&[0, 1, 2, 0], 3);
    if let Claim::Tour(c) = &mut malformed {
        c.claimed.denominator = 0;
    }
    assert_eq!(
        check_mathematics(
            &matrix(3, &[1; 3]),
            Scope::GlobalOriginal,
            &malformed,
            &mut Meter::new(1000, 100)
        )
        .unwrap_err()
        .disposition,
        Disposition::Rejected(Rejected::Malformed)
    );
    // O: true lower value is 2; a valid intermediate root-pair sum cannot fit.
    let cert = OneTreeCertificate {
        root: 0,
        scale: 1,
        potentials: vec![i128::MAX / 2, i128::MAX / 2, 1],
        contributions: vec![],
        nonroot_edges: vec![(1, 2)],
        root_neighbors: [1, 2],
        claimed: Rational::new(2, 1).unwrap(),
        upper_tour: None,
    };
    let mut operational = Meter::new(1000, 100);
    assert_eq!(
        check_mathematics(
            &matrix(3, &[0, 1, 1]),
            Scope::GlobalOriginal,
            &Claim::OneTree(cert),
            &mut operational
        )
        .unwrap_err()
        .disposition,
        Disposition::Inconclusive(Inconclusive::ArithmeticOverflow)
    );
    assert!(operational.used() > 0);
    assert_eq!(operational.live_cells(), 0);
    // Workspace is separately bounded before initialization; no byte-price claim.
    let mut memory = Meter::new(1000, 2);
    assert_eq!(
        check_mathematics(
            &matrix(3, &[1; 3]),
            Scope::GlobalOriginal,
            &tour(&[0, 1, 2, 0], 3),
            &mut memory
        )
        .unwrap_err()
        .disposition,
        Disposition::Inconclusive(Inconclusive::WorkspaceExhausted)
    );
}

// V33
#[test]
#[ignore = "HELD: cache/pending registry, leases, eviction and concrete account are unbound"]
fn population_capacity_and_eviction() {
    assert_eq!(
        require_cache().unwrap_err().disposition,
        Disposition::Inconclusive(Inconclusive::HeldCache)
    );
    assert_eq!(
        require_operational_reserves().unwrap_err().disposition,
        Disposition::Inconclusive(Inconclusive::HeldResourceAccount)
    );
}

// V35
#[test]
fn partial_proof_never_verified() {
    let m = matrix(3, &[1; 3]);
    let cert = Claim::Atom(AtomCertificate {
        cuts: vec![
            Cut {
                members: vec![0],
                coefficient: 1,
            },
            Cut {
                members: vec![1],
                coefficient: 1,
            },
        ],
        atom_members: vec![vec![0], vec![1], vec![2]],
        city_to_atom: vec![0, 1, 2],
        auxiliary_upper: vec![2, 1, 1],
        threshold: 4,
        family: ProofFamily::Enumeration,
    });
    // Fixed local trace: validation 40, initialize 3, orientation 1, edges 3.
    // Stop before the sole required cycle threshold check; no partial proof.
    let mut partial = Meter::new(47, 3);
    assert_eq!(
        check_mathematics(&m, Scope::GlobalOriginal, &cert, &mut partial)
            .unwrap_err()
            .disposition,
        Disposition::Inconclusive(Inconclusive::WorkExhausted)
    );
    assert_eq!(partial.used(), 47);
    assert_eq!(partial.last_stage(), "atom-cycle-threshold");
    assert_eq!(partial.live_cells(), 0);
    let mut complete = Meter::new(56, 3);
    assert_eq!(
        check_mathematics(&m, Scope::GlobalOriginal, &cert, &mut complete).unwrap(),
        MathematicalValue::AtomInequality(4)
    );
    assert_eq!(complete.used(), 56);

    // C177-1: separately fund the original before the one-tree check-only trace.
    let mut admission = Meter::new(13, 0);
    let original = Matrix::new(vec![0, 1, 2, 3], vec![1; 6], &mut admission).unwrap();
    assert_eq!(admission.used(), 13);
    let before = original.clone();
    let tree = Claim::OneTree(OneTreeCertificate {
        root: 0,
        scale: 1,
        potentials: vec![0; 4],
        contributions: vec![],
        nonroot_edges: vec![(1, 2), (2, 3)],
        root_neighbors: [1, 2],
        claimed: Rational::new(4, 1).unwrap(),
        upper_tour: None,
    });
    let tree_before = tree.clone();
    // Complete (1,2) and (1,3), then deny the final (2,3) exchange comparison.
    let mut unfinished = Meter::new(57, 14);
    assert_eq!(
        check_mathematics(&original, Scope::GlobalOriginal, &tree, &mut unfinished).unwrap_err(),
        Failure::inconclusive(Inconclusive::WorkExhausted)
    );
    assert_eq!(unfinished.used(), 57);
    assert_eq!(unfinished.last_stage(), "tree-complete-exchange");
    assert_eq!(unfinished.peak_cells(), 14);
    assert_eq!(unfinished.live_cells(), 0);
    let mut funded = Meter::new(88, 14);
    assert_eq!(
        check_mathematics(&original, Scope::GlobalOriginal, &tree, &mut funded).unwrap(),
        MathematicalValue::RootOneTreeLower(Rational::new(4, 1).unwrap())
    );
    assert_eq!(funded.used(), 88);
    assert_eq!(funded.peak_cells(), 14);
    assert_eq!(funded.live_cells(), 0);
    assert_eq!(original, before);
    assert_eq!(tree, tree_before);
}

// Local B142-3 control; does not discharge the HELD operational V30 family.
#[test]
fn local_tour_work_and_scratch_exact_and_one_short() {
    let mut admission = Meter::new(13, 0);
    let original = Matrix::new(vec![0, 1, 2, 3], vec![2, 3, 4, 5, 6, 7], &mut admission).unwrap();
    assert_eq!(admission.used(), 13);
    let before = original.clone();
    let claim = tour(&[0, 1, 2, 3, 0], 18);
    let claim_before = claim.clone();
    // scope 1 + shape 1 + initialize 4 + city/edge 8 + value 1 = 15.
    let mut exact = Meter::new(15, 4);
    assert_eq!(
        check_mathematics(&original, Scope::GlobalOriginal, &claim, &mut exact).unwrap(),
        MathematicalValue::TourUpper(Rational::new(18, 1).unwrap())
    );
    assert_eq!(exact.used(), 15);
    assert_eq!(exact.last_stage(), "tour-claim");
    assert_eq!(exact.peak_cells(), 4);
    assert_eq!(exact.live_cells(), 0);
    let mut short = Meter::new(14, 4);
    assert_eq!(
        check_mathematics(&original, Scope::GlobalOriginal, &claim, &mut short).unwrap_err(),
        Failure::inconclusive(Inconclusive::WorkExhausted)
    );
    assert_eq!(short.used(), 14);
    assert_eq!(short.last_stage(), "tour-claim");
    assert_eq!(short.peak_cells(), 4);
    assert_eq!(short.live_cells(), 0);
    let mut scratch_short = Meter::new(15, 3);
    assert_eq!(
        check_mathematics(&original, Scope::GlobalOriginal, &claim, &mut scratch_short)
            .unwrap_err(),
        Failure::inconclusive(Inconclusive::WorkspaceExhausted)
    );
    assert_eq!(scratch_short.used(), 2);
    assert_eq!(scratch_short.last_stage(), "tour-visited");
    assert_eq!(scratch_short.peak_cells(), 0);
    assert_eq!(scratch_short.live_cells(), 0);
    assert_eq!(original, before);
    assert_eq!(claim, claim_before);
}

// Local B142-1 control; equality/error reachability does not authenticate inputs.
#[test]
fn local_logical_shape_header_is_precharged() {
    let expected = LogicalBinding {
        fields: SEMANTIC_FIELDS
            .iter()
            .map(|&field| (field, Presence::Absent))
            .collect(),
        core: vec![],
        image: vec![],
        envelope: vec![],
        core_identity: vec![],
        image_identity: vec![],
        envelope_identity: vec![],
    };
    let expected_before = expected.clone();
    let mut malformed = expected.clone();
    malformed.fields.pop();
    let malformed_before = malformed.clone();
    let mut zero = Meter::new(0, 0);
    assert_eq!(
        compare_logical(&malformed, &malformed, &mut zero).unwrap_err(),
        Failure::inconclusive(Inconclusive::WorkExhausted)
    );
    assert_eq!(zero.used(), 0);
    assert_eq!(zero.last_stage(), "logical-binding-shape-header");
    let mut funded_error = Meter::new(1, 0);
    assert_eq!(
        compare_logical(&malformed, &malformed, &mut funded_error).unwrap_err(),
        Failure::reject(Rejected::Malformed)
    );
    assert_eq!(funded_error.used(), 1);
    assert_eq!(funded_error.last_stage(), "logical-binding-shape-header");
    // Header 1 + 36 expected fields leaves the actual header unpaid at work 37.
    let mut short = Meter::new(37, 0);
    assert_eq!(
        compare_logical(&expected, &malformed, &mut short).unwrap_err(),
        Failure::inconclusive(Inconclusive::WorkExhausted)
    );
    assert_eq!(short.used(), 37);
    assert_eq!(short.last_stage(), "logical-binding-shape-header");
    let mut exact_error = Meter::new(38, 0);
    assert_eq!(
        compare_logical(&expected, &malformed, &mut exact_error).unwrap_err(),
        Failure::reject(Rejected::Malformed)
    );
    assert_eq!(exact_error.used(), 38);
    assert_eq!(exact_error.last_stage(), "logical-binding-shape-header");
    let mut interrupted = Meter::new(85, 0);
    interrupted.charge(5, "prior-charged-attempt").unwrap();
    interrupted.interrupt();
    assert_eq!(
        compare_logical(&malformed, &malformed, &mut interrupted).unwrap_err(),
        Failure::inconclusive(Inconclusive::Interrupted)
    );
    assert_eq!(interrupted.used(), 5);
    assert_eq!(interrupted.last_stage(), "logical-binding-shape-header");
    let mut exact = Meter::new(80, 0);
    assert_eq!(compare_logical(&expected, &expected, &mut exact), Ok(()));
    assert_eq!(exact.used(), 80);
    for meter in [
        &zero,
        &funded_error,
        &short,
        &exact_error,
        &interrupted,
        &exact,
    ] {
        assert_eq!(meter.live_cells(), 0);
        assert_eq!(meter.peak_cells(), 0);
    }
    assert_eq!(expected, expected_before);
    assert_eq!(malformed, malformed_before);
}

// Local B142-2 control; this U is freshly checked on the same original matrix.
#[test]
fn local_checked_upper_comparison_is_precharged() {
    let mut admission = Meter::new(7, 0);
    let original = Matrix::new(vec![0, 1, 2], vec![1; 3], &mut admission).unwrap();
    assert_eq!(admission.used(), 7);
    let before = original.clone();
    let cert = OneTreeCertificate {
        root: 0,
        scale: 1,
        potentials: vec![0; 3],
        contributions: vec![],
        nonroot_edges: vec![(1, 2)],
        root_neighbors: [1, 2],
        claimed: Rational::new(3, 1).unwrap(),
        upper_tour: Some(TourCertificate {
            closed_order: vec![0, 1, 2, 0],
            claimed: Rational::new(3, 1).unwrap(),
        }),
    };
    let claim = Claim::OneTree(cert.clone());
    let claim_before = claim.clone();
    for (work, stage) in [(52, "checked-upper-compare"), (53, "bound-value-compare")] {
        let mut short = Meter::new(work, 13);
        assert_eq!(
            check_mathematics(&original, Scope::GlobalOriginal, &claim, &mut short).unwrap_err(),
            Failure::inconclusive(Inconclusive::WorkExhausted)
        );
        assert_eq!(short.used(), work);
        assert_eq!(short.last_stage(), stage);
        assert_eq!(short.peak_cells(), 13);
        assert_eq!(short.live_cells(), 0);
    }
    let mut exact = Meter::new(54, 13);
    assert_eq!(
        check_mathematics(&original, Scope::GlobalOriginal, &claim, &mut exact).unwrap(),
        MathematicalValue::RootOneTreeLower(Rational::new(3, 1).unwrap())
    );
    assert_eq!(exact.used(), 54);
    assert_eq!(exact.last_stage(), "bound-value-compare");
    assert_eq!(exact.peak_cells(), 13);
    assert_eq!(exact.live_cells(), 0);
    // Available work is sufficient; early interruption preserves a paid prefix.
    // The public API's next boundary is scope, not an injected in-flight U stop.
    let mut interrupted = Meter::new(59, 13);
    interrupted.charge(5, "prior-charged-attempt").unwrap();
    interrupted.interrupt();
    assert_eq!(
        check_mathematics(&original, Scope::GlobalOriginal, &claim, &mut interrupted).unwrap_err(),
        Failure::inconclusive(Inconclusive::Interrupted)
    );
    assert_eq!(interrupted.used(), 5);
    assert_eq!(interrupted.last_stage(), "scope");
    assert_eq!(interrupted.peak_cells(), 0);
    assert_eq!(interrupted.live_cells(), 0);
    // Fully fund two established errors independently of the denied-work cases.
    let mut bad_upper = cert.clone();
    bad_upper.upper_tour.as_mut().unwrap().claimed = Rational::new(2, 1).unwrap();
    let bad_upper = Claim::OneTree(bad_upper);
    let upper_before = bad_upper.clone();
    let mut upper_error = Meter::new(54, 13);
    assert_eq!(
        check_mathematics(
            &original,
            Scope::GlobalOriginal,
            &bad_upper,
            &mut upper_error
        )
        .unwrap_err(),
        Failure::reject(Rejected::ClaimValueMismatch)
    );
    assert_eq!(upper_error.used(), 52);
    assert_eq!(upper_error.last_stage(), "tour-claim");
    assert_eq!(upper_error.peak_cells(), 13);
    assert_eq!(upper_error.live_cells(), 0);
    let mut bad_bound = cert;
    bad_bound.claimed = Rational::new(2, 1).unwrap();
    let bad_bound = Claim::OneTree(bad_bound);
    let bound_before = bad_bound.clone();
    let mut bound_error = Meter::new(54, 13);
    assert_eq!(
        check_mathematics(
            &original,
            Scope::GlobalOriginal,
            &bad_bound,
            &mut bound_error
        )
        .unwrap_err(),
        Failure::reject(Rejected::ClaimValueMismatch)
    );
    assert_eq!(bound_error.used(), 54);
    assert_eq!(bound_error.last_stage(), "bound-value-compare");
    assert_eq!(bound_error.peak_cells(), 13);
    assert_eq!(bound_error.live_cells(), 0);
    assert_eq!(original, before);
    assert_eq!(claim, claim_before);
    assert_eq!(bad_upper, upper_before);
    assert_eq!(bad_bound, bound_before);
}
