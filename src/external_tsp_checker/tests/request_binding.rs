//! Unencoded logical comparison controls; never authentic receiver coverage.
use loom_external_tsp_checker::{
    association::*, check_mathematics, codec, meter::Meter, model::*, verify_wire,
};
fn meter() -> Meter {
    Meter::new(1_000_000, 10_000)
}
fn fixture() -> LogicalBinding {
    LogicalBinding {
        fields: SEMANTIC_FIELDS
            .iter()
            .map(|f| (*f, Presence::Bytes(vec![*f as u8])))
            .collect(),
        core: b"unencoded core".to_vec(),
        image: b"unencoded image".to_vec(),
        envelope: b"unencoded envelope".to_vec(),
        core_identity: b"opaque core identity".to_vec(),
        image_identity: b"opaque image identity".to_vec(),
        envelope_identity: b"opaque envelope identity".to_vec(),
    }
}
fn changed(binding: &mut LogicalBinding, field: SemanticField) {
    binding
        .fields
        .iter_mut()
        .find(|(f, _)| *f == field)
        .unwrap()
        .1 = Presence::Bytes(b"changed exact subject".to_vec());
}
fn mismatch(expected: &LogicalBinding, actual: &LogicalBinding) {
    assert_eq!(
        compare_logical(expected, actual, &mut meter())
            .unwrap_err()
            .disposition,
        Disposition::Rejected(Rejected::SubjectMismatch)
    );
}
fn matrix() -> Matrix {
    Matrix::new(vec![0, 1, 2, 3], vec![2, 3, 4, 5, 6, 7], &mut meter()).unwrap()
}
fn unsupported() -> Claim {
    Claim::Atom(AtomCertificate {
        cuts: vec![],
        atom_members: vec![vec![0, 1, 2, 3]],
        city_to_atom: vec![0; 4],
        auxiliary_upper: vec![],
        threshold: 0,
        family: ProofFamily::Enumeration,
    })
}

// V03
#[test]
fn original_subject_and_claim_binding() {
    let expected = fixture();
    for field in [
        SemanticField::Original,
        SemanticField::Cities,
        SemanticField::Matrix,
        SemanticField::Objective,
        SemanticField::Units,
    ] {
        let mut actual = expected.clone();
        changed(&mut actual, field);
        mismatch(&expected, &actual);
    }
    let cert = TourCertificate {
        closed_order: vec![0, 1, 2, 3, 0],
        claimed: Rational::new(19, 1).unwrap(),
    };
    assert_eq!(
        check_mathematics(
            &matrix(),
            Scope::GlobalOriginal,
            &Claim::Tour(cert),
            &mut meter()
        )
        .unwrap_err()
        .disposition,
        Disposition::Rejected(Rejected::ClaimValueMismatch)
    );
}

// V06
#[test]
fn scale_price_root_and_correction_binding() {
    let m = matrix();
    let cert = OneTreeCertificate {
        root: 0,
        scale: 2,
        potentials: vec![-4, -6, -8, -10],
        contributions: vec![],
        nonroot_edges: vec![(1, 2), (1, 3)],
        root_neighbors: [1, 2],
        claimed: Rational::new(36, 2).unwrap(),
        upper_tour: None,
    };
    assert_eq!(
        check_mathematics(
            &m,
            Scope::GlobalOriginal,
            &Claim::OneTree(cert),
            &mut meter()
        )
        .unwrap(),
        MathematicalValue::RootOneTreeLower(Rational::new(36, 2).unwrap())
    );
    let expected = fixture();
    let mut actual = expected.clone();
    changed(&mut actual, SemanticField::BoundState);
    mismatch(&expected, &actual);
}

// V14-C
#[test]
fn inadmissible_scope_precedes_profile() {
    assert_eq!(
        check_mathematics(&matrix(), Scope::Routing, &unsupported(), &mut meter())
            .unwrap_err()
            .disposition,
        Disposition::Rejected(Rejected::ScopeMismatch)
    );
}

// V20
#[test]
fn no_wider_consequence() {
    for scope in [
        Scope::Conditional,
        Scope::ExactCompletion,
        Scope::Order,
        Scope::Replace,
        Scope::Exclusion,
        Scope::Routing,
    ] {
        assert_eq!(
            check_mathematics(&matrix(), scope, &unsupported(), &mut meter())
                .unwrap_err()
                .disposition,
            Disposition::Rejected(Rejected::ScopeMismatch)
        );
    }
}

// V21
#[test]
fn stale_or_foreign_request_refused() {
    let expected = fixture();
    for field in [
        SemanticField::Request,
        SemanticField::Experiment,
        SemanticField::Epoch,
        SemanticField::Task,
        SemanticField::Program,
        SemanticField::Policy,
        SemanticField::PendingVersion,
        SemanticField::Generation,
        SemanticField::Recipient,
        SemanticField::Attempt,
    ] {
        let mut actual = expected.clone();
        changed(&mut actual, field);
        mismatch(&expected, &actual);
    }
    assert!(require_receiver().is_err()); // No actual Loom acceptance/refusal tested.
}

// V22
#[test]
fn changed_pending_certificate_or_price_refused() {
    let expected = fixture();
    let mut image = expected.clone();
    image.image.push(1);
    mismatch(&expected, &image);
    for field in [
        SemanticField::Certificate,
        SemanticField::BoundState,
        SemanticField::ConsumerMap,
    ] {
        let mut actual = expected.clone();
        changed(&mut actual, field);
        actual.core = b"coherently different unencoded subject".to_vec();
        mismatch(&expected, &actual);
    }
    // Same root-0 value under two different prices is not old-state authority.
    for p in [vec![-2, -3, -4, -5], vec![-1, -2, -3, -4]] {
        let cert = OneTreeCertificate {
            root: 0,
            scale: 1,
            potentials: p,
            contributions: vec![],
            nonroot_edges: vec![(1, 2), (1, 3)],
            root_neighbors: [1, 2],
            claimed: Rational::new(18, 1).unwrap(),
            upper_tour: None,
        };
        assert_eq!(
            check_mathematics(
                &matrix(),
                Scope::GlobalOriginal,
                &Claim::OneTree(cert),
                &mut meter()
            )
            .unwrap(),
            MathematicalValue::RootOneTreeLower(Rational::new(18, 1).unwrap())
        );
    }
}

// V24
#[test]
fn response_has_no_steering_or_defaults() {
    assert_eq!(
        check_response_is_fact(true).unwrap_err().disposition,
        Disposition::Rejected(Rejected::Malformed)
    );
    let mut duplicate = fixture();
    duplicate.fields[1] = duplicate.fields[0].clone();
    assert_eq!(
        compare_logical(&fixture(), &duplicate, &mut meter())
            .unwrap_err()
            .disposition,
        Disposition::Rejected(Rejected::Malformed)
    );
    assert_eq!(
        verify_wire(b"unknown/default/action/recipe")
            .unwrap_err()
            .disposition,
        Disposition::Inconclusive(Inconclusive::HeldEncoding)
    );
}

// V27
#[test]
fn proof_lifetimes_a_b_c() {
    let expected = fixture();
    assert!(compare_logical(&expected, &expected, &mut meter()).is_ok());
    for field in [
        SemanticField::Auxiliary,
        SemanticField::Original,
        SemanticField::Cities,
        SemanticField::BoundState,
    ] {
        let mut actual = expected.clone();
        changed(&mut actual, field);
        mismatch(&expected, &actual);
    }
    assert_eq!(
        require_cache().unwrap_err().disposition,
        Disposition::Inconclusive(Inconclusive::HeldCache)
    );
}

// V36
#[test]
fn supplied_calibration_has_no_discovery_verdict() {
    assert_eq!(
        require_discovery().unwrap_err().disposition,
        Disposition::Inconclusive(Inconclusive::HeldDiscovery)
    );
    let expected = fixture();
    let mut labelled = expected.clone();
    changed(&mut labelled, SemanticField::Discovery);
    mismatch(&expected, &labelled);
}

// V38
#[test]
fn unbound_receiver_is_not_defaulted() {
    assert_eq!(
        require_receiver().unwrap_err().disposition,
        Disposition::Inconclusive(Inconclusive::HeldReceiver)
    );
    let expected = fixture();
    let mut missing = expected.clone();
    missing
        .fields
        .iter_mut()
        .find(|(f, _)| *f == SemanticField::Receiver)
        .unwrap()
        .1 = Presence::Absent;
    mismatch(&expected, &missing);
}

// V39
#[test]
#[ignore = "HELD: concrete acyclic encoders and authentic frozen image are unbound; body checks refusal only"]
fn acyclic_core_image_envelope_positive() {
    let logical = fixture();
    assert!(compare_logical(&logical, &logical, &mut meter()).is_ok());
    assert_eq!(
        codec::verify_core_image_envelope(&logical)
            .unwrap_err()
            .disposition,
        Disposition::Inconclusive(Inconclusive::HeldEncoding)
    );
    assert!(codec::encode(&logical).is_err());
    assert!(codec::decode(b"no selected schema").is_err());
}

// V40
#[test]
fn core_semantic_mutation_refused() {
    let expected = fixture();
    for field in SEMANTIC_FIELDS {
        let mut actual = expected.clone();
        changed(&mut actual, field);
        mismatch(&expected, &actual);
    }
}

// V41
#[test]
fn advertised_core_mutation_refused() {
    let expected = fixture();
    let mut actual = expected.clone();
    actual.core_identity.push(0);
    mismatch(&expected, &actual);
    assert_eq!(
        codec::verify_core_image_envelope(&actual)
            .unwrap_err()
            .disposition,
        Disposition::Inconclusive(Inconclusive::HeldEncoding)
    );
}

// V42
#[test]
fn frozen_image_mutation_refused() {
    let expected = fixture();
    let mut bytes = expected.clone();
    bytes.image.push(0);
    mismatch(&expected, &bytes);
    let mut advertised = expected.clone();
    advertised.image_identity.push(0);
    mismatch(&expected, &advertised);
    assert!(codec::verify_core_image_envelope(&bytes).is_err());
}

// V43
#[test]
fn envelope_mutation_refused() {
    let expected = fixture();
    let mut bytes = expected.clone();
    bytes.envelope.push(0);
    mismatch(&expected, &bytes);
    let mut advertised = expected.clone();
    advertised.envelope_identity.push(0);
    mismatch(&expected, &advertised);
    assert!(codec::verify_core_image_envelope(&bytes).is_err());
}

// V44
#[test]
#[ignore = "HELD: canonical alias/preimage grammar unbound; body checks logical shape/refusal only"]
fn aliases_and_self_references_rejected() {
    let mut alias = fixture();
    alias.fields[0] = alias.fields[1].clone();
    assert_eq!(
        compare_logical(&fixture(), &alias, &mut meter())
            .unwrap_err()
            .disposition,
        Disposition::Rejected(Rejected::Malformed)
    );
    for bytes in [
        b"self/core/digest".as_slice(),
        b"duplicate/alias",
        b"zero-placeholder",
    ] {
        assert_eq!(
            codec::decode(bytes).unwrap_err().disposition,
            Disposition::Inconclusive(Inconclusive::HeldEncoding)
        );
    }
}
