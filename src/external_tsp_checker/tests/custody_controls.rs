//! Named true operational gates are HELD, not fake custody/receiver positives.
//! Ignored bodies document the existing fail-closed entry; they cannot prove
//! filesystem isolation, authenticated delivery, recovery or publication.
use loom_external_tsp_checker::{association::*, model::*, verify_wire};

// V23
#[test]
#[ignore = "HELD: actual protected channel/receiver/ledger and independently funded operational fixture are unbound"]
fn registration_not_self_declared() {
    for declaration in [
        b"checker=Q/hash=self-declared".as_slice(),
        b"JIT:VERIFIED",
        b"registered=true",
    ] {
        assert_eq!(
            require_trusted_delivery(declaration)
                .unwrap_err()
                .disposition,
            Disposition::Inconclusive(Inconclusive::HeldTrustChannel)
        );
        assert!(verify_wire(declaration).is_err());
    }
}

// V26
#[test]
#[ignore = "HELD: actual protected channel/receiver/ledger and independently funded operational fixture are unbound"]
fn duplicate_delivery_has_one_transition() {
    for _ in 0..2 {
        assert_eq!(
            require_receiver().unwrap_err().disposition,
            Disposition::Inconclusive(Inconclusive::HeldReceiver)
        );
    }
    // Neither attempt can apply a transition; this is not an exactly-once test.
}

// V28
#[test]
#[ignore = "HELD: actual protected channel/receiver/ledger and independently funded operational fixture are unbound"]
fn jit_cannot_write_authority() {
    assert_eq!(
        require_trusted_delivery(b"writable JIT output")
            .unwrap_err()
            .disposition,
        Disposition::Inconclusive(Inconclusive::HeldTrustChannel)
    );
    // Actual JIT write prohibition cannot be established by a mock flag.
}

// V29
#[test]
#[ignore = "HELD: actual protected channel/receiver/ledger and independently funded operational fixture are unbound"]
fn lineage_and_lease_change_requires_recheck() {
    assert_eq!(
        require_cache().unwrap_err().disposition,
        Disposition::Inconclusive(Inconclusive::HeldCache)
    );
    assert_eq!(
        require_tool_profile().unwrap_err().disposition,
        Disposition::Inconclusive(Inconclusive::HeldToolProfile)
    );
}

// V32
#[test]
#[ignore = "HELD: actual protected channel/receiver/ledger and independently funded operational fixture are unbound"]
fn inconsistent_u_l_preserves_and_quarantines() {
    assert!(
        Rational::new(5, 1)
            .unwrap()
            .greater_than(Rational::new(4, 1).unwrap())
            .unwrap()
    );
    assert_eq!(
        require_trusted_delivery(b"unverified retained U=4")
            .unwrap_err()
            .disposition,
        Disposition::Inconclusive(Inconclusive::HeldTrustChannel)
    );
    assert_eq!(
        require_receiver().unwrap_err().disposition,
        Disposition::Inconclusive(Inconclusive::HeldReceiver)
    );
    // No fabricated U receipt or in-memory flag counts as quarantine evidence.
}

// V34
#[test]
#[ignore = "HELD: actual protected channel/receiver/ledger and independently funded operational fixture are unbound"]
fn publication_after_accepted_application() {
    assert_eq!(
        require_receiver().unwrap_err().disposition,
        Disposition::Inconclusive(Inconclusive::HeldReceiver)
    );
    assert_eq!(
        require_operational_reserves().unwrap_err().disposition,
        Disposition::Inconclusive(Inconclusive::HeldResourceAccount)
    );
}

// V37
#[test]
#[ignore = "HELD: actual protected channel/receiver/ledger and independently funded operational fixture are unbound"]
fn exposure_ledger_is_external_dependency() {
    assert_eq!(
        require_exposure_ledger().unwrap_err().disposition,
        Disposition::Inconclusive(Inconclusive::HeldExposureLedger)
    );
}
