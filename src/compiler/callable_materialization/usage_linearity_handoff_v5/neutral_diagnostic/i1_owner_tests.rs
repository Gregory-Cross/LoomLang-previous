//! Real I1 owning returns under an enabled, roomy native P/AO bridge.
//! The bridge is supplied by A; these controls never select a diagnostic row.
use super::neutral_diagnostic::ea_context as context;
use super::neutral_diagnostic::{Owner, Report};
use super::*;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::callable_signature::OwnershipConvention;
use crate::pcg::module::MonoCatDefinition;

fn values(c: I1Counters) -> [u64; 8] {
    [
        c.protocol_declarations as u64,
        c.protocol_references as u64,
        c.parameter_entries as u64,
        c.capture_records as u64,
        c.canonical_identity_work as u64,
        c.aggregate_work as u64,
        c.canonical_bytes as u64,
        c.peak_semantic_depth as u64,
    ]
}

fn fixture() -> (MonoCatModule, SourceOwnerAuthoritySetV1) {
    let mut graph = MonoCatGraph::new();
    let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
    let mut module = MonoCatModule::new(graph);
    let definition = module.definitions.push(MonoCatDefinition {
        name: "one native declaration".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    });
    let object = module.callable_signatures.objects.push(SemanticObject::I64);
    let protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: object,
        codomain: object,
        parameter_ownership: OwnershipConvention::Borrowed,
        result_ownership: OwnershipConvention::Borrowed,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[definition] = Some(protocol);
    module.callable_signatures.outputs_by_definition[definition] = Some(object);
    module.callable_topology = Some(build_topology(&module).unwrap());
    assert_eq!(module.definitions.len(), 1);
    assert_eq!(
        module
            .callable_topology
            .as_ref()
            .unwrap()
            .constructions()
            .len(),
        0
    );
    let sources =
        SourceOwnerAuthoritySetV1::fixture(&module, &[(definition, 1)].into_iter().collect())
            .unwrap();
    (module, sources)
}

fn assert_window(report: &Report, after: &[u64; 8]) {
    assert_eq!(report.invalid, 0);
    // This driver opens exactly one real I1 owner; no prior or latest row lookup.
    assert_eq!(report.slab.as_ref().unwrap()[2], 1);
    let row = report.window(0).unwrap();
    assert_eq!(row[2], 1);
    assert_eq!(row[5], 2);
    assert_eq!(&row[16..24], &[0; 8]);
    assert_eq!(&row[51..59], after);
}

fn assert_committed(
    report: &Report,
    resource: u64,
    amount: u64,
    limit: usize,
    before: &[u64; 8],
    after: &[u64; 8],
) {
    assert_window(report, after);
    let row = report.window(0).unwrap();
    assert_eq!(report.compiler[0], 2);
    assert_eq!(report.compiler[4], 1);
    assert_eq!(report.compiler[5], row[0]);
    assert_eq!(report.compiler[6], row[8]);
    assert_eq!(
        &report.compiler[7..11],
        &[1, resource, amount, limit as u64]
    );
    assert_eq!(&report.compiler[20..28], before);
    assert_eq!(&report.compiler[55..63], after);
    assert_eq!(&row[121..129], before);
    assert_eq!(&row[156..164], after);
}

#[test]
fn nd16_i1_shadow_owner_exact_one_short_forwards_its_native_epoch() {
    let (module, sources) = fixture();
    // Native relation loop: one direct Function, no construction occurrences.
    // This independently fixes declarations=1; success counters never set limits.
    let exact = 1;
    let (baseline, _) =
        i2b_candidate_protocol_meet::with_nd16_roomy_i1_observer(None, |observer| {
            derive_shadow_with_order_selected_observed(
                &module,
                &sources,
                I1Limits::default(),
                TraversalOrder::Forward,
                EntryDerivationModeV1::Baseline,
                observer,
            )
        });
    let baseline = baseline.unwrap();
    assert_eq!(baseline.readiness.protocol_declarations, exact);
    // Five identities precede the first declaration debit: I64 object,
    // semantic protocol, direct owner, direct producer and declaration.
    // Canonical byte widths come from their fixed grammar, not sink/counters.
    let object_bytes = StableSemanticObjectIdentityV1::DOMAIN.len() + 1;
    let protocol_bytes =
        CallableSemanticProtocolIdentity::DOMAIN.len() + 1 + 2 * (8 + object_bytes);
    let bound_bytes = StableBoundDeclarationAuthorityV1::DOMAIN.len()
        + b"FIXTURE_ONLY_SEALED_BOUND_DECLARATION\0".len()
        + 4
        + 1
        + 2;
    let owner_bytes =
        StableCallableOwnerDefinitionIdentityV5::DOMAIN.len() + 2 + 2 + 8 + bound_bytes;
    let producer_bytes = StableCallableRequirementProducerIdentity::DOMAIN.len() + 2;
    let declaration_bytes = StableCallableProtocolDeclarationIdentity::DOMAIN.len()
        + 1
        + 8
        + owner_bytes
        + 8
        + producer_bytes;
    let prefix_bytes =
        (object_bytes + protocol_bytes + owner_bytes + producer_bytes + declaration_bytes) as u64;
    let before = [0, 0, 0, 0, 5, 5, prefix_bytes, 1];
    let after = [1, 0, 0, 0, 5, 5, prefix_bytes, 1];
    for short in [false, true] {
        let mut limits = I1Limits::default();
        limits.protocol_declarations = exact - usize::from(short);
        let (plain, plain_p) =
            i2b_candidate_protocol_meet::with_nd16_roomy_i1_observer(None, |observer| {
                derive_shadow_with_order_selected_observed(
                    &module,
                    &sources,
                    limits,
                    TraversalOrder::Forward,
                    EntryDerivationModeV1::Baseline,
                    observer,
                )
            });
        let owner = Owner::new().unwrap();
        let handle = owner.handle();
        handle.begin(1, &[0; 16]);
        let route = context::ContextGuard::install(handle.clone());
        let permit = route.prepare_return().unwrap();
        let (observed, observed_p) = i2b_candidate_protocol_meet::with_nd16_roomy_i1_observer(
            Some(handle.clone()),
            |observer| {
                context::call_mapped_erased(0x7310, 0x7311, || {
                    derive_shadow_with_order_selected_observed(
                        &module,
                        &sources,
                        limits,
                        TraversalOrder::Forward,
                        EntryDerivationModeV1::Baseline,
                        observer,
                    )
                })
            },
        );
        assert_eq!(observed, plain);
        assert_eq!(observed_p, plain_p);
        if short {
            assert_eq!(
                observed,
                Err(I1Error::ResourceLimitExceeded {
                    resource: "protocol declarations",
                    limit: 0,
                })
            );
            let cause = permit.cause().expect("actual owner linked its exact token");
            let invocation = permit.context();
            permit.unexpected(0x73f0, 0x7302, Some(cause), invocation);
            assert_committed(&owner.report(), 1, 1, 0, &before, &after);
            assert!(!route.finish_control()); // completed failure is not a full EA footer
        } else {
            assert_eq!(observed.unwrap(), baseline);
            assert!(permit.cause().is_none());
            permit.finish_expected();
            let report = owner.report();
            assert_window(&report, &values(baseline.readiness));
            assert_eq!(report.compiler[0], 0);
            assert!(route.finish_control());
        }
    }
}

#[test]
fn nd16_i1_entry_validator_exact_one_short_forwards_its_nested_owner() {
    let (module, sources) = fixture();
    let (shadow, _) = i2b_candidate_protocol_meet::with_nd16_roomy_i1_observer(None, |observer| {
        derive_shadow_with_order_selected_observed(
            &module,
            &sources,
            I1Limits::default(),
            TraversalOrder::Forward,
            EntryDerivationModeV1::EntryV1,
            observer,
        )
    });
    let shadow = shadow.unwrap();
    // Real EntryV1 owner, with no global initializer entries: derivation G is
    // still minted once by the owning validator. Price from its native identity.
    let entries = shadow.initializer_entries.as_ref().unwrap();
    assert!(entries.entries.is_empty());
    let exact = StableInitializerEntryDerivationIdentityV1::DOMAIN.len()
        + 4
        + b"SEALED_INITIALIZER_UNIT_WHOLE_RESULT_V1".len();
    assert_eq!(entries.derivation.canonical_bytes().len(), exact);
    assert!(exact > 0);
    assert_eq!(
        validate_initializer_entries_observed(
            &module,
            &shadow,
            EntryDerivationModeV1::EntryV1,
            &AuthorityObservationV1::disabled(),
        ),
        Ok(())
    );
    for short in [false, true] {
        let mut limits = I1Limits::default();
        limits.canonical_bytes = exact - usize::from(short);
        let (plain, plain_p) =
            i2b_candidate_protocol_meet::with_nd16_roomy_i1_observer(None, |observer| {
                validate_initializer_entries_with_limits_observed(
                    &module,
                    &shadow,
                    EntryDerivationModeV1::EntryV1,
                    observer,
                    limits,
                )
            });
        let owner = Owner::new().unwrap();
        let handle = owner.handle();
        handle.begin(1, &[0; 16]);
        let route = context::ContextGuard::install(handle.clone());
        let permit = route.prepare_return().unwrap();
        let (observed, observed_p) = i2b_candidate_protocol_meet::with_nd16_roomy_i1_observer(
            Some(handle.clone()),
            |observer| {
                context::call_mapped_erased(0x7312, 0x7313, || {
                    validate_initializer_entries_with_limits_observed(
                        &module,
                        &shadow,
                        EntryDerivationModeV1::EntryV1,
                        observer,
                        limits,
                    )
                })
            },
        );
        assert_eq!(observed, plain);
        assert_eq!(observed_p, plain_p);
        let after = [0, 0, 0, 0, 1, 1, exact as u64, 0];
        if short {
            assert_eq!(
                observed,
                Err(I1Error::ResourceLimitExceeded {
                    resource: "canonical bytes",
                    limit: exact - 1,
                })
            );
            let before = [0, 0, 0, 0, 1, 1, 0, 0];
            let cause = permit.cause().expect("nested owner linked its exact token");
            let invocation = permit.context();
            permit.unexpected(0x73f0, 0x7303, Some(cause), invocation);
            assert_committed(&owner.report(), 7, exact as u64, exact - 1, &before, &after);
            assert!(!route.finish_control());
        } else {
            assert_eq!(observed, Ok(()));
            assert!(permit.cause().is_none());
            permit.finish_expected();
            let report = owner.report();
            assert_window(&report, &after);
            assert_eq!(report.compiler[0], 0);
            assert!(route.finish_control());
        }
    }
}
