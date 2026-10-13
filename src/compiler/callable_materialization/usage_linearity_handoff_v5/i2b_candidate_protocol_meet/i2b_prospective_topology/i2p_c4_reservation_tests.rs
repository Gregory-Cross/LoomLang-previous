//! Independent complete reservation operands, exercising the owning P gates.
use super::*;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::callable_signature::SemanticObject;
use crate::pcg::callable_signature::{
    CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature,
};
use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
use crate::pcg::mono_cat_node::MonoCatNode;

fn source(positive: bool, retained: bool) -> (MonoCatModule, Vec<(DefId, u32)>) {
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let mut ordinals = Vec::new();
    if positive {
        let scalar = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: scalar,
            codomain: scalar,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: module.callable_signatures.pure_effects,
        });
        for ordinal in 0..2 {
            let root = module
                .graph
                .add_node(MonoCatNode::CatIdentity, SourceAnchor::Unknown);
            let def = module.definitions.push(MonoCatDefinition {
                name: format!("scalar_{ordinal}"),
                kind: DefinitionKind::Function,
                user_parameter_count: 1,
                root,
                signature: None,
                provenance: SourceAnchor::Unknown,
            });
            module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
                source: scalar,
                target: scalar,
            });
            module.callable_signatures.by_definition[def] = Some(protocol);
            module.callable_signatures.outputs_by_definition[def] = Some(scalar);
            ordinals.push((def, ordinal));
        }
        // Unreachable allocated Current selects P0; it supplies no call or seed.
        module
            .graph
            .add_node(MonoCatNode::CatCurrentClosure, SourceAnchor::Unknown);
        assert_eq!(module.graph.node_count(), 3);
        assert_eq!(module.definitions.len(), 2);
    }
    if retained {
        // Distinct retained predecessor population, not the fresh two-def view.
        let original = build_topology(&MonoCatModule::new(MonoCatGraph::new())).unwrap();
        if positive {
            let fresh = build_topology(&module).unwrap();
            assert_ne!(
                original.canonical_bytes(),
                fresh.canonical_bytes(),
                "owning controls require a distinct retained predecessor"
            );
        }
        module.callable_topology = Some(original);
    }
    (module, ordinals)
}

/// S4-HMETA-WIRE (090f876) Operation on the early route before the B12
/// authorizer (prepare_early -> query_early_checked -> acquire_metadata),
/// reached past the U03 gate under the card 0067 test permit. Plain 56 and
/// loom_c4_m2_link 60, plus the metadata kernel (PIN_JUSTIFICATIONS.md P1/P2).
fn hmeta_early_operations(positive: bool) -> usize {
    use super::hmeta_wire as w;
    // source_shape_metadata Operation = 29N + 15E + 2V + P + 21 over the
    // fixture's callable_signatures.objects: empty has none; positive is [I64]
    // (N 1, no child positions, P 1).
    let (n, e, v, p): (usize, usize, usize, usize) =
        if positive { (1, 0, 0, 1) } else { (0, 0, 0, 0) };
    let kernel = 29 * n + 15 * e + 2 * v + p + 21;
    w::CONTEXT // "hmeta context" (after_policy_checks)
        + w::A_INPUTS // "hmeta A caller arguments"
        + w::LAYOUT // "hmeta U03 layout hold", paid before the test permit passes
        + w::WINDOW // "hmeta exclusive C-J window"
        + w::R_SETUP // "hmeta A setup"
        + kernel // the metadata kernel itself
        + w::PUBLISH // "hmeta A publication"
        + w::EARLY_DELTA // the whole EarlyInputs transfer is now 65 + EARLY_DELTA
}

fn run(positive: bool, retained: bool, early: bool, short: bool) {
    let (module, ordinals) = source(positive, retained);
    let d = if positive { 2 } else { 0 };
    let source_records = if positive { 14 } else { 1 };
    let fresh_resident = if positive { 14 } else { 2 };
    let original_resident = if retained { 2 } else { 0 };
    let r0 = source_records + fresh_resident + original_resident + 16 + d;
    // The independently expanded six complete interval terms, not evaluator output.
    // C4 Slice 3: every root has depth 0, so the scan window 0+2 enters the
    // shadow, A and B peaks; only the frozen peak and validator terms move.
    let terms = if positive {
        [59, 81, 198, 110, 239, 73]
    } else {
        [23, 31, 96, 50, 123, 37]
    };
    let m4 = if positive { 5 * d + 1 } else { 0 };
    // C4 Slice 3: ScanTotals, resident from L4 until reverse F authentication.
    let totals = 1;
    let r_pre = r0 + m4 + totals + terms.into_iter().max().unwrap();
    let q = if positive {
        r0 + (6 * d + 1).max(5 * d + 1).max(11 * d + 2)
    } else {
        r0
    };
    assert_eq!(
        (q, r_pre),
        match (positive, retained) {
            (false, false) => (19, 143),
            (false, true) => (21, 145),
            (true, false) => (70, 297),
            (true, true) => (72, 299),
        }
    );
    let expected = if early { q } else { r_pre };
    let limit = expected - usize::from(short);
    let mut session = PrivateI2paConstructionSessionV1::fixture(
        typed_preserving_original(module),
        ordinals.into_iter().collect(),
        I2paLimitsV1::default(),
        None,
    );
    let before = session.source.clone();
    let topology = before
        .module()
        .callable_topology
        .as_ref()
        .map(|t| t.canonical_bytes().to_vec());
    let options = Options {
        mutation: if early {
            Mutation::C4EarlyLimit { expected, limit }
        } else {
            Mutation::C4FullLimit { expected, limit }
        },
        ..Options::default()
    };
    let trace = Rc::clone(&options.trace);
    let terminal = Rc::new(RefCell::new(None));
    session.terminal = Some(Rc::clone(&terminal));
    session.reservation = Some(options);
    let result = session.prepare();
    let trace = trace.borrow();
    assert_eq!(trace.b12_authorizer_operand, Some(q));
    if short {
        let PrivateI2paPrepareResultV1::Rejected(failure) = result else {
            panic!("one-short gate was bypassed")
        };
        assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
        assert_eq!(
            failure.error,
            I2paErrorV1::ResourceLimitExceeded {
                resource: if early {
                    "C4 Q owning control"
                } else {
                    "C4 R_pre owning control"
                },
                limit
            }
        );
        assert!(semantic_authority_preserved_for_test(
            &before,
            &failure.source
        ));
        assert_eq!(
            failure
                .source
                .module()
                .callable_topology
                .as_ref()
                .map(|t| t.canonical_bytes().to_vec()),
            topology
        );
        assert!(
            !trace.protected_entered && !trace.frozen_inputs_derived && !trace.prospective_derived
        );
        if early {
            assert!(trace.computed.is_none());
            // Original prefixes205/229 plus Allowance1 and expanded input65,
            // plus the H-META early route (plain 77/107, loom_c4_m2_link 81/111).
            let operations = if positive { 295 } else { 271 }
                + usize::from(retained)
                + hmeta_early_operations(positive);
            assert_eq!(terminal.borrow().unwrap().reconstruction_work, operations);
        } else {
            assert!(trace.checked);
            assert_eq!(trace.authorizer_operand, Some(r_pre));
        }
    } else {
        assert!(trace.protected_entered && trace.frozen_inputs_derived);
        assert_eq!(trace.computed, Some(r_pre));
        assert_eq!(trace.authorizer_operand, Some(r_pre));
        match result {
            PrivateI2paPrepareResultV1::Prepared(prepared) => {
                assert!(semantic_authority_preserved_for_test(
                    &before,
                    &prepared.source
                ));
                assert_eq!(
                    prepared
                        .source
                        .module()
                        .callable_topology
                        .as_ref()
                        .map(|t| t.canonical_bytes().to_vec()),
                    topology
                );
            }
            PrivateI2paPrepareResultV1::Rejected(failure) => {
                panic!("exact gate completed but valid subject failed later: {failure:?}")
            }
        }
    }
}

#[test]
fn c4_q_complete_exact_and_one_short_empty_and_positive() {
    for positive in [false, true] {
        for retained in [false, true] {
            for short in [false, true] {
                run(positive, retained, true, short);
            }
        }
    }
}
#[test]
fn c4_r_pre_complete_exact_and_one_short_empty_and_positive() {
    for positive in [false, true] {
        for retained in [false, true] {
            for short in [false, true] {
                run(positive, retained, false, short);
            }
        }
    }
}
#[test]
fn c4_fixed_admission_ceiling_remains_12582912() {
    assert_eq!(I2PA_PREDECESSOR_ADMISSION_RESERVATION_LIMIT, 12_582_912);
    authorize_b12_stage(12_582_912).unwrap();
    assert_eq!(
        authorize_b12_stage(12_582_913),
        Err(I2paErrorV1::ResourceLimitExceeded {
            resource: "B12-S early stage reservation",
            limit: 12_582_912
        })
    );
}

#[test]
fn c4_copied_weight_values_exact_and_one_short_keep_allocation_debits() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::AuthorityObservationFailureV1;
    let (mut module, ordinals) = source(true, false);
    module.callable_topology = Some(build_topology(&module).unwrap());
    let mode = PrivateI2paSourceModeV1::Fixture(ordinals.into_iter().collect());
    let allowance = Allowance {
        scratch_bytes: 8 * 1024 * 1024,
    };
    let disabled = AuthorityObservationV1::disabled();
    let mut acquired = acquire_selected(
        &module,
        None,
        &mode,
        &disabled,
        allowance,
        false,
        &hmeta_profile,
    )
    .unwrap();
    acquired.b12 = Some(b12::acquire(&acquired, &disabled, &mut authorize_b12_stage).unwrap());
    let catalogue = catalogue::read_checked(&acquired, &disabled, allowance).unwrap();
    for budget in [4, 3] {
        let events = Rc::new(RefCell::new(Vec::new()));
        let captured = Rc::clone(&events);
        let observer = AuthorityObservationV1::new(move |kind, amount| {
            assert_eq!(kind, AuthorityWorkV1::Operation);
            let mut log = captured.borrow_mut();
            let index = log.len();
            log.push(amount);
            // Named copied-value component: 2 definitions * two u64 values.
            // Extent3 + operand2 + lookups8 + headers4 + disposal4 precede it.
            if index == 5 {
                assert_eq!(amount, 2 * 2);
                if amount > budget {
                    return Err(AuthorityObservationFailureV1::Limit {
                        resource: "C4 weight copy operation",
                        limit: budget,
                    });
                }
            }
            Ok(())
        });
        let result = catalogue.copy_checked_weights(2, true, &observer);
        if budget == 4 {
            let weights = result.unwrap();
            assert_eq!(weights.origin_catalogue, [0, 0]);
            assert_eq!(weights.max_origin_list, [0, 0]);
            assert_eq!(*events.borrow(), [3, 2, 8, 4, 4, 4, 2]);
            let before = events.borrow().clone();
            drop(weights);
            assert_eq!(
                *events.borrow(),
                before,
                "pure release neither debits nor refunds"
            );
        } else {
            assert!(matches!(
                result,
                Err(Error::Observed(I2paErrorV1::ResourceLimitExceeded {
                    resource: "C4 weight copy operation",
                    limit: 3
                }))
            ));
            assert_eq!(*events.borrow(), [3, 2, 8, 4, 4, 4]);
            assert_eq!(events.borrow()[..5].iter().sum::<usize>(), 21);
        }
    }
}

#[test]
fn c4_owned_release_horizons_keep_spent_work_on_success_and_late_error() {
    for late in [false, true] {
        let (module, ordinals) = source(true, true);
        let mut session = PrivateI2paConstructionSessionV1::fixture(
            typed_preserving_original(module),
            ordinals.into_iter().collect(),
            I2paLimitsV1::default(),
            None,
        );
        let before = session.source.clone();
        let options = Options {
            mutation: Mutation::C4Release { late },
            ..Options::default()
        };
        let trace = Rc::clone(&options.trace);
        session.reservation = Some(options);
        let result = session.prepare();
        if late {
            let PrivateI2paPrepareResultV1::Rejected(f) = result else {
                panic!("late checker must refuse")
            };
            assert_eq!(
                f.error,
                I2paErrorV1::AcquisitionCandidate(FailureKind::ExtentMismatch)
            );
            assert!(semantic_authority_preserved_for_test(&before, &f.source));
        } else {
            let PrivateI2paPrepareResultV1::Prepared(p) = result else {
                panic!("release positive must prepare")
            };
            assert!(semantic_authority_preserved_for_test(&before, &p.source));
        }
        let t = trace.borrow();
        for base in [0, 2, 8] {
            assert!(
                t.releases[base].is_some(),
                "missing actual drop horizon {base}"
            );
            assert_eq!(
                t.releases[base],
                t.releases[base + 1],
                "release changed spent counters"
            );
        }
        for base in [4, 6] {
            if late {
                assert!(t.releases[base].is_none() && t.releases[base + 1].is_none());
            } else {
                assert!(t.releases[base].is_some());
                assert_eq!(t.releases[base], t.releases[base + 1]);
            }
        }
        assert_eq!(t.protected_entered, !late);
    }
}

#[test]
fn c4_owning_both_frame_allowances_exact_and_one_short_recover_source() {
    // Two leaf definitions use a single reusable Pending slot. The unreachable
    // Current node selects the structural branch but is never pushed.
    let frame = std::mem::size_of::<transport::PendingFrame>();
    for checker in [false, true] {
        for short in [false, true] {
            let (module, ordinals) = source(true, true);
            let mut session = PrivateI2paConstructionSessionV1::fixture(
                typed_preserving_original(module),
                ordinals.into_iter().collect(),
                I2paLimitsV1::default(),
                None,
            );
            let before = session.source.clone();
            let original = before
                .module()
                .callable_topology
                .as_ref()
                .unwrap()
                .canonical_bytes()
                .to_vec();
            let bytes = frame - usize::from(short);
            let fault = if checker {
                b12::WalkFault::CheckerFrames(bytes)
            } else {
                b12::WalkFault::ProducerFrames(bytes)
            };
            let options = Options {
                mutation: Mutation::C4Walk(fault),
                ..Options::default()
            };
            let trace = Rc::clone(&options.trace);
            let terminal = Rc::new(RefCell::new(None));
            session.terminal = Some(Rc::clone(&terminal));
            session.reservation = Some(options);
            let result = session.prepare();
            let t = trace.borrow();
            assert_eq!(t.b12_authorizer_operand, Some(72));
            if short {
                let PrivateI2paPrepareResultV1::Rejected(f) = result else {
                    panic!("short frame allowance passed")
                };
                // The legacy ScratchAllowance mapping reports the selected
                // policy. Only the named test walk has its local operand changed.
                assert_eq!(
                    f.error,
                    I2paErrorV1::ResourceLimitExceeded {
                        resource: "EI25 preparatory scalar storage",
                        limit: 8 * 1024 * 1024
                    }
                );
                assert_eq!(f.stage, I2paFailureStageV1::FrozenSourceDerivation);
                assert!(semantic_authority_preserved_for_test(&before, &f.source));
                assert_eq!(
                    f.source
                        .module()
                        .callable_topology
                        .as_ref()
                        .unwrap()
                        .canonical_bytes(),
                    original
                );
                assert!(t.computed.is_none());
                assert!(!t.protected_entered && !t.frozen_inputs_derived && !t.prospective_derived);
                let spent = terminal.borrow().unwrap().reconstruction_work;
                // Q prefix296 + entry6 + elements16 + scalars12 + headers20
                // + seed metadata1 + Pending guard16, plus the H-META early
                // route before the B12 authorizer. No growth/copy follows.
                let producer_refusal = 367 + hmeta_early_operations(true); // plain 474, M2 478
                if !checker {
                    assert_eq!(spent, producer_refusal);
                } else {
                    assert!(
                        spent > producer_refusal,
                        "producer expenditure must survive checker refusal"
                    );
                }
            } else {
                let PrivateI2paPrepareResultV1::Prepared(p) = result else {
                    panic!("exact frame allowance failed")
                };
                assert!(t.checked && t.protected_entered && t.frozen_inputs_derived);
                assert!(semantic_authority_preserved_for_test(&before, &p.source));
                assert_eq!(
                    p.source
                        .module()
                        .callable_topology
                        .as_ref()
                        .unwrap()
                        .canonical_bytes(),
                    original
                );
            }
        }
    }
}

#[test]
fn c4_owning_independent_counter_refusals_preserve_immediate_owner() {
    use crate::compiler::callable_materialization::TopologyLimits;
    let limits = TopologyLimits::default();
    assert_eq!(limits.structural_occurrences, 65_536);
    assert_eq!(limits.structural_path_ordinals, 16_777_216);
    // Synthetic initial counters, installed only after real producer/seed
    // completion. These are guard/custody controls, not large source subjects.
    for paths in [false, true] {
        let (module, ordinals) = source(true, true);
        let mut session = PrivateI2paConstructionSessionV1::fixture(
            typed_preserving_original(module),
            ordinals.into_iter().collect(),
            I2paLimitsV1::default(),
            None,
        );
        let before = session.source.clone();
        let options = Options {
            mutation: Mutation::C4Walk(b12::WalkFault::CheckerCounters {
                occurrences: if paths { 0 } else { 65_536 },
                paths: if paths { 8_388_609 } else { 0 },
            }),
            ..Options::default()
        };
        let trace = Rc::clone(&options.trace);
        let terminal = Rc::new(RefCell::new(None));
        session.terminal = Some(Rc::clone(&terminal));
        session.reservation = Some(options);
        let PrivateI2paPrepareResultV1::Rejected(f) = session.prepare() else {
            panic!("checker guard bypassed")
        };
        assert_eq!(
            f.error,
            I2paErrorV1::ResourceLimitExceeded {
                resource: if paths {
                    "B12-S structural paths"
                } else {
                    "B12-S structural occurrences"
                },
                limit: if paths { 16_777_216 } else { 65_536 },
            }
        );
        assert_eq!(f.stage, I2paFailureStageV1::FrozenSourceDerivation);
        assert!(semantic_authority_preserved_for_test(&before, &f.source));
        assert_eq!(
            f.source
                .module()
                .callable_topology
                .as_ref()
                .unwrap()
                .canonical_bytes(),
            before
                .module()
                .callable_topology
                .as_ref()
                .unwrap()
                .canonical_bytes()
        );
        let t = trace.borrow();
        assert_eq!(t.b12_authorizer_operand, Some(72));
        assert!(t.computed.is_none());
        assert!(!t.protected_entered && !t.frozen_inputs_derived && !t.prospective_derived);
        assert!(terminal.borrow().unwrap().reconstruction_work > 367);
    }
}
