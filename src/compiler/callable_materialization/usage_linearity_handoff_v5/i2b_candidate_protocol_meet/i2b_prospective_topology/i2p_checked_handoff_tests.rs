//! EI40: selected producer custody, distinct general/controlled entrances,
//! interruption boundaries, and complete products (not equal work counters).
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::open_ordinary_indirect_origin_fixture;
use std::cell::Cell;

fn small_source() -> (SemanticallyTypedMonoCatProgram, BTreeMap<DefId, u32>) {
    let (module, owner) = open_ordinary_indirect_origin_fixture();
    (semantically_typed_fixture(module), [(owner, 1)].into())
}

fn observed(
    deny_at: Option<&'static str>,
) -> (
    AuthorityObservationV1,
    Rc<RefCell<Vec<(&'static str, bool)>>>,
) {
    let events = Rc::new(RefCell::new(Vec::new()));
    let captured = Rc::clone(&events);
    let denied = Rc::new(Cell::new(false));
    let control = Rc::clone(&denied);
    let observer = AuthorityObservationV1::new(move |_, _| {
        if denied.get() {
            Err(AuthorityObservationFailureV1::Limit {
                resource: "EI40 observed interruption",
                limit: 0,
            })
        } else {
            Ok(())
        }
    })
    .with_operation_boundary(move |name, completed| {
        captured.borrow_mut().push((name, completed));
        if deny_at == Some(name) && !completed {
            control.set(true);
        }
    });
    (observer, events)
}

#[test]
fn i2pa_checked_handoff_producer_binds_fixture_source_mode() {
    let (source, ordinals) = small_source();
    let mut module = source.module().clone();
    module.callable_topology = Some(build_topology(&module).unwrap());
    let a = PrivateI2paSourceModeV1::Fixture(ordinals.clone());
    let b =
        PrivateI2paSourceModeV1::Fixture(ordinals.into_iter().map(|(d, n)| (d, n + 100)).collect());
    let policy = Policy::default();
    let options = Options::default();
    let observer = AuthorityObservationV1::disabled();
    let mut reservation_a = acquire_checked(
        &module,
        None,
        &a,
        &observer,
        &policy,
        &mut authorize_b12_stage,
        &options,
    )
    .unwrap();
    let mut reservation_b = acquire_checked(
        &module,
        None,
        &b,
        &observer,
        &policy,
        &mut authorize_b12_stage,
        &options,
    )
    .unwrap();
    let address_a = &reservation_a as *const _;
    let address_b = &reservation_b as *const _;
    let fa = reservation_a
        .produce_authenticated_inputs(&observer, None)
        .unwrap();
    let fb = reservation_b
        .produce_authenticated_inputs(&observer, None)
        .unwrap();
    assert_eq!(
        *fa.inputs.sources,
        source_authorities_observed(&module, &a, &observer).unwrap()
    );
    assert_eq!(
        *fb.inputs.sources,
        source_authorities_observed(&module, &b, &observer).unwrap()
    );
    assert_ne!(fa.inputs.sources, fb.inputs.sources);
    // Both may be internally consistent. The issuing interface accepts neither
    // raw bundle; it must select and run the producer itself under its context.
    independently_validate_frozen_source_inputs_selected_observed(
        fa.reservation.mode(),
        &module,
        &fb.inputs,
        &observer,
    )
    .unwrap();
    let da = fa.derive(&observer).unwrap();
    let db = fb.derive(&observer).unwrap();
    assert_ne!(da.core().identity, db.core().identity);
    assert!(std::ptr::eq(da.reservation, address_a));
    assert!(std::ptr::eq(db.reservation, address_b));
    drop(fa);
    drop(fb); // The checked D results do not borrow either F owner.
    da.consume(None, &observer).unwrap();
    db.consume(None, &observer).unwrap();
}

#[test]
fn i2pa_checked_handoff_authentication_and_initial_v4_interruptions_issue_nothing() {
    let (source, ordinals) = small_source();
    let mut module = source.module().clone();
    module.callable_topology = Some(build_topology(&module).unwrap());
    let source_mode = PrivateI2paSourceModeV1::Fixture(ordinals);
    for deny_at in ["P F authentication", "D initial V4 correspondence"] {
        let policy = Policy::default();
        let options = Options::default();
        let (observer, events) = observed(Some(deny_at));
        let mut reservation = acquire_checked(
            &module,
            None,
            &source_mode,
            &observer,
            &policy,
            &mut authorize_b12_stage,
            &options,
        )
        .unwrap();
        let mut meter = I2paMeterV1::new(I2paLimitsV1::default());
        meter
            .authorize_peak_reservation(reservation.value())
            .unwrap();
        let inputs = reservation.produce_authenticated_inputs(&observer, None);
        if deny_at == "P F authentication" {
            let error = inputs.err().expect("authentication cannot issue a view");
            assert_eq!(
                error,
                I2paErrorV1::SourceAuthority(I1Error::ObservationInterrupted)
            );
            // P's unchanged frozen_try boundary prefers the observed resource
            // failure over F's neutral interruption representation.
            assert_eq!(
                observed_i2pa_error(&observer, error),
                I2paErrorV1::ResourceLimitExceeded {
                    resource: "EI40 observed interruption",
                    limit: 0,
                }
            );
            assert!(options.trace.borrow().frozen_inputs_derived);
            assert!(!options.trace.borrow().frozen_inputs_validated);
        } else {
            let inputs = inputs.unwrap();
            let result = inputs.derive(&observer);
            assert!(result.is_err(), "T denial cannot issue a checked result");
            assert!(
                events
                    .borrow()
                    .contains(&("D native replay comparison", true))
            );
            assert!(
                !events
                    .borrow()
                    .contains(&("D initial V4 correspondence", true))
            );
            assert_eq!(
                observed_i2pa_error(
                    &observer,
                    I2paErrorV1::ProspectiveTopology(result.err().unwrap())
                ),
                I2paErrorV1::ResourceLimitExceeded {
                    resource: "EI40 observed interruption",
                    limit: 0
                }
            );
        }
        assert!(
            !events
                .borrow()
                .iter()
                .any(|(name, _)| *name == "D terminal identity tail")
        );
    }
}

fn assert_local_bindings(
    a: &PrivateCallableTopologyV5AssemblyCore,
    b: &PrivateCallableTopologyV5AssemblyCore,
) {
    assert_eq!(
        a.predecessor.ordinary.invocations.len(),
        1,
        "nonvacuous local binding"
    );
    assert_eq!(
        a.predecessor
            .ordinary
            .invocations
            .iter()
            .map(|v| v.local_protocol)
            .collect::<Vec<_>>(),
        b.predecessor
            .ordinary
            .invocations
            .iter()
            .map(|v| v.local_protocol)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        a.predecessor
            .traversal
            .invocations
            .iter()
            .map(|v| v.local_protocol)
            .collect::<Vec<_>>(),
        b.predecessor
            .traversal
            .invocations
            .iter()
            .map(|v| v.local_protocol)
            .collect::<Vec<_>>()
    );
}

#[test]
fn i2pa_checked_handoff_actual_p_matches_general_complete_blocked_products() {
    let (source, ordinals) = small_source();
    let mut module = source.module().clone();
    module.callable_topology = Some(build_topology(&module).unwrap());
    let (observer, events) = observed(None);
    let source_mode = PrivateI2paSourceModeV1::Fixture(ordinals.clone());
    let inputs = derive_frozen_source_inputs_observed(&module, &source_mode, &observer).unwrap();
    independently_validate_frozen_source_inputs_observed(&module, &inputs, &observer).unwrap();
    let raw = derive_private_prospective_topology_observed(
        &module,
        &inputs.shadow,
        &inputs.traversal,
        &inputs.ordinary,
        &inputs.subjects,
        &inputs.meets,
        &observer,
    )
    .unwrap();
    drop(inputs);
    assert_eq!(
        events
            .borrow()
            .iter()
            .filter(|e| **e == ("D native replay comparison", true))
            .count(),
        1
    );
    validate_frozen_candidate_source_observed(&module, &raw, None, &observer).unwrap();
    assert_eq!(
        events
            .borrow()
            .iter()
            .filter(|e| **e == ("D native replay comparison", true))
            .count(),
        2
    );
    assert!(
        events
            .borrow()
            .contains(&("D terminal identity tail", true))
    );

    let diagnostic = Rc::new(RefCell::new(
        capacity_diagnostic::PrepareDiagnosticV1::default(),
    ));
    let terminal = Rc::new(RefCell::new(None));
    let mut session = PrivateI2paConstructionSessionV1::fixture(
        source.clone(),
        ordinals.clone(),
        I2paLimitsV1::default(),
        None,
    );
    session.diagnostic = Some(Rc::clone(&diagnostic));
    session.terminal = Some(Rc::clone(&terminal));
    let PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
        panic!("open admission stays blocked")
    };
    assert_eq!(failure.stage, I2paFailureStageV1::EligibilityValidation);
    assert_eq!(failure.error, I2paErrorV1::BlockedSource);
    assert!(semantic_authority_preserved_for_test(
        &source,
        &failure.source
    ));
    assert!(failure.source.module().callable_topology.is_none());
    let sealed = failure.blocked.unwrap();
    let NativeProspectiveCallableTopologyV5Outcome::Blocked {
        core,
        eligibility_profile,
        blockers,
        identity,
        adjuncts,
    } = raw.native
    else {
        panic!("small reference is Blocked")
    };
    assert_local_bindings(&core, &sealed.core);
    assert_eq!(core, sealed.core);
    assert_eq!(eligibility_profile, sealed.eligibility_profile);
    assert_eq!(blockers, sealed.blockers);
    assert_eq!(identity, sealed.identity);
    assert_eq!(adjuncts, sealed.frozen_adjuncts);
    assert_eq!(raw.reconstruction, sealed.reconstruction);
    assert_eq!(raw.v4_correspondence, sealed.v4_correspondence);
    let entry = diagnostic.borrow().assert_checked_handoff(true);
    let final_counters = terminal.borrow().unwrap();
    assert!(final_counters.source_canonical_bytes > entry.source_canonical_bytes);
    println!(
        "EI40_PAIRED general_replays=2 controlled_replays=1 complete_reports_and_local_bindings=true terminal={final_counters:?}"
    );

    // Deny the first retained source read, after successful F/N/V/T and F drop.
    let mut limits = I2paLimitsV1::default();
    limits.source_canonical_bytes = entry.source_canonical_bytes;
    let mut denied =
        PrivateI2paConstructionSessionV1::fixture(source.clone(), ordinals, limits, None);
    let trace = Rc::new(RefCell::new(
        capacity_diagnostic::PrepareDiagnosticV1::default(),
    ));
    denied.diagnostic = Some(Rc::clone(&trace));
    let PrivateI2paPrepareResultV1::Rejected(failure) = denied.prepare() else {
        panic!("terminal denial prepared")
    };
    assert_eq!(
        failure.stage,
        I2paFailureStageV1::SuccessfulSourceValidation
    );
    assert_eq!(
        failure.error,
        I2paErrorV1::ResourceLimitExceeded {
            resource: "I2-P-A source canonical bytes",
            limit: entry.source_canonical_bytes,
        }
    );
    assert!(failure.blocked.is_none());
    assert!(semantic_authority_preserved_for_test(
        &source,
        &failure.source
    ));
    assert!(failure.source.module().callable_topology.is_none());
    trace.borrow().assert_checked_handoff(false);
}

#[test]
fn i2b_c_v2_p_authentication_rejects_shadow_and_rule_substitution() {
    let (module, owner, [a,z]) = crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::opposite_candidate_order_fixture();
    let source_mode = PrivateI2paSourceModeV1::Fixture([(a, 2), (z, 1), (owner, 3)].into());
    let observer = AuthorityObservationV1::disabled();
    for attack in 0..3 {
        let mut inputs = derive_frozen_source_inputs_compatibility_selected_observed(
            EntryDerivationModeV1::Baseline,
            InvocationCompatibilityRule::V2,
            &module,
            &source_mode,
            &observer,
        )
        .unwrap();
        independently_validate_frozen_source_inputs_compatibility_selected_observed(
            EntryDerivationModeV1::Baseline,
            InvocationCompatibilityRule::V2,
            &module,
            &inputs,
            &observer,
        )
        .unwrap();
        match attack {
            0 => {
                inputs.shadow.definition_usage[0]
                    .parameter_profile
                    .logical_parameters[0]
                    .mode = SemanticParameterUsageMode::Consumed
            }
            1 => inputs.meets.rule = InvocationCompatibilityRule::V1,
            2 => {
                let wrong = source_authorities_observed(
                    &module,
                    &PrivateI2paSourceModeV1::Fixture([(a, 20), (z, 10), (owner, 30)].into()),
                    &observer,
                )
                .unwrap();
                inputs.sources = Box::new(wrong);
            }
            _ => unreachable!(),
        }
        assert!(
            independently_validate_frozen_source_inputs_compatibility_selected_observed(
                EntryDerivationModeV1::Baseline,
                InvocationCompatibilityRule::V2,
                &module,
                &inputs,
                &observer
            )
            .is_err(),
            "attack {attack}"
        );
    }
}
