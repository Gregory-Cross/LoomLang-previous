//! Real direct getter, distinct enclosing session, enabled default P observer.
use super::super::i2b_candidate_protocol_meet::with_nd16_roomy_i1_observer;
use super::super::neutral_diagnostic as nd;
use super::*;
use nd::ea_context::{self as context, ContextGuard};

fn run(
    definition: &StableCallableOwnerDefinitionIdentityV5,
    limits: I1Limits,
    observer: &AuthorityObservationV1,
    mapped: bool,
) -> Result<Vec<u8>, I2bOriginError> {
    let mut outer = I1Session::observed(I1Limits::default(), observer);
    outer.charge(ResourceKind::ProtocolReference, 3).unwrap();
    let result = if mapped {
        context::call_mapped_erased(0x74a0, 0x74a1, || {
            direct_declaration_bytes_with_i1_limits_observed(definition, limits, observer)
        })
    } else {
        direct_declaration_bytes_with_i1_limits_observed(definition, limits, observer)
    };
    // This owner cannot supply the inner getter's cause. A real outer-return
    // fallback must leave the already linked inner token intact.
    assert_eq!(outer.counters.protocol_references, 3);
    assert_eq!(outer.counters.aggregate_work, 3);
    neutral_budget::nested_i1_return(&mut outer, &result, 0x74a2);
    assert!(outer.take_neutral_cause().is_none());
    result
}

fn control(one_short: bool) {
    let definition = StableCallableOwnerDefinitionIdentityV5::mint(
        &mut I1Session::new(I1Limits::default()),
        vec![7, 8, 9],
    )
    .unwrap();
    let limits = I1Limits {
        canonical_identity_work: if one_short { 1 } else { 2 },
        ..I1Limits::default()
    };
    let (plain, plain_p) =
        with_nd16_roomy_i1_observer(None, |observer| run(&definition, limits, observer, false));
    let owner = nd::Owner::new().unwrap();
    let h = owner.handle();
    h.begin(1, &[0; 16]);
    let context = ContextGuard::install(h.clone());
    let permit = context.prepare_return().unwrap();
    let (observed, observed_p) = with_nd16_roomy_i1_observer(Some(h.clone()), |observer| {
        run(&definition, limits, observer, true)
    });
    assert_eq!(observed, plain);
    assert_eq!(observed_p, plain_p);
    assert!(observed_p.iter().any(|&value| value != 0));
    println!("nd16 nested I1 native P counters: {:?}", observed_p);
    let producer_bytes = StableCallableRequirementProducerIdentity::DOMAIN.len() + 2;
    let declaration_bytes = StableCallableProtocolDeclarationIdentity::DOMAIN.len()
        + 1
        + 8
        + definition.canonical_bytes().len()
        + 8
        + producer_bytes;
    if one_short {
        assert_eq!(
            observed,
            Err(I2bOriginError::Identity(I1Error::ResourceLimitExceeded {
                resource: "canonical identity work",
                limit: 1,
            }))
        );
        let cause = permit.cause().unwrap();
        let invocation = permit.context();
        // Stage/error are the controlled owning return annotation, not an
        // assertion that production P itself refused an observer charge.
        permit.unexpected(2, 1, Some(cause), invocation);
        let report = owner.report();
        assert_eq!(report.invalid, 0);
        let outer = report.window(0).unwrap();
        let inner = report.window(1).unwrap();
        assert_eq!((outer[3], inner[3]), (1, 1));
        assert_ne!(outer[0], inner[0]);
        assert_eq!((outer[5], inner[5]), (2, 2));
        assert_eq!(&outer[51..59], &[0, 3, 0, 0, 0, 3, 0, 0]);
        let before = [0, 0, 0, 0, 1, 1, producer_bytes as u64, 0];
        let after = [0, 0, 0, 0, 2, 1, producer_bytes as u64, 0];
        assert_eq!(&inner[121..129], &before);
        assert_eq!(&inner[156..164], &after);
        assert_eq!(&inner[51..59], &after);
        assert_eq!(report.compiler[0], 2);
        assert_eq!(report.compiler[5], inner[0]);
        assert_eq!(&report.compiler[7..14], &[1, 5, 1, 1, invocation, 2, 1]);
        assert_eq!(&report.compiler[20..28], &before);
        assert_eq!(&report.compiler[55..63], &after);
        let slab = report.slab.as_ref().unwrap();
        let first_cause = slab.len() - 16 * 96;
        assert_eq!(slab[first_cause + 2], inner[0]);
        assert_eq!(slab[first_cause + 4], 4);
        assert_eq!(slab[first_cause + 91], 0x7401);
        // A committed compiler failure forbids normal continuation. Inspect
        // its valid record above, then prove that the normal footer refuses.
        assert!(!context.finish_control());
    } else {
        assert!(observed.is_ok());
        assert!(permit.cause().is_none());
        permit.finish_expected();
        assert!(context.finish_control());
        let report = owner.report();
        assert_eq!(report.invalid, 0);
        assert_eq!(report.compiler[0], 0);
        // A successful pure getter supplies no Blocked or FT disposition.
        let slab = report.slab.as_ref().unwrap();
        assert_eq!(slab[nd::P_DISPOSITION], 0);
        assert_eq!(slab[nd::EA_DISPOSITION], 0);
        assert_eq!(&slab[nd::FT_COMPLETED..=nd::FT_EXPECTED_ERRORS], &[0, 0, 0]);
        let outer = report.window(0).unwrap();
        let inner = report.window(1).unwrap();
        assert_ne!(outer[0], inner[0]);
        assert_eq!((outer[5], inner[5]), (2, 2));
        assert_eq!(&outer[51..59], &[0, 3, 0, 0, 0, 3, 0, 0]);
        assert_eq!(
            &inner[51..59],
            &[
                0,
                0,
                0,
                0,
                2,
                2,
                (producer_bytes + declaration_bytes) as u64,
                0
            ]
        );
    }
}

#[test]
fn nd16_nested_origin_getter_identity_exact() {
    control(false);
}

#[test]
fn nd16_nested_origin_getter_identity_one_short() {
    control(true);
}
