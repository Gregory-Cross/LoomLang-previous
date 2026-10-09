use super::super::super::super::tests::{acyclic_direct_chain_fixture, cyclic_direct_fixture};
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::{
    occurrence_origin_fixture, static_reference_origin_fixture,
};
use crate::pcg::arena::MonoCatGraph;
use serde_json::Value;

fn retained_topology_bytes(source: &SemanticallyTypedMonoCatProgram) -> Option<Vec<u8>> {
    source
        .module()
        .callable_topology
        .as_ref()
        .map(|topology| topology.canonical_bytes().to_vec())
}
fn named(record: &Value, name: &str) -> u64 {
    record["output"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["name"] == name)
        .unwrap_or_else(|| panic!("missing named value {name}"))["value"]
        .as_u64()
        .unwrap()
}

fn assert_v4_extents(record: &Value, expected: &[usize; 16]) {
    for (name, index) in [
        ("protocol_requirements", 0),
        ("definition_identities", 1),
        ("protocol_identities", 2),
        ("constructions", 3),
        ("calls", 4),
        ("iterations", 5),
        ("traversals", 6),
        ("values", 7),
        ("sccs", 8),
        ("captures", 9),
        ("candidate_slots", 10),
        ("scc_members", 11),
        ("index_entries", 12),
        ("structural_path_elements", 13),
    ] {
        assert_eq!(
            record[name].as_u64(),
            Some(expected[index] as u64),
            "{name}"
        );
    }
}

fn fixture(module: MonoCatModule, ordinals: Vec<(DefId, u32)>) -> PrivateI2paConstructionSessionV1 {
    PrivateI2paConstructionSessionV1::fixture(
        semantically_typed_fixture(module),
        ordinals.into_iter().collect(),
        I2paLimitsV1::default(),
        None,
    )
}

fn run_case(
    name: &str,
    mut session: PrivateI2paConstructionSessionV1,
    require_prepared: bool,
) -> (Trace, Value) {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    assert_eq!(
        session.limits,
        I2paLimitsV1::default(),
        "all sixteen selected limits stay unchanged"
    );
    let before = session.source.clone();
    let expected_original = retained_topology_bytes(&before);
    // Separate diagnostic invocation. Drop all tables/copies before prepare;
    // serialize no JSON inside its acquisition or protected interval.
    let (exported_numeric_operand, mut oracle): (usize, Value) = {
        let mut module = before.module().clone();
        let original = module.callable_topology.take();
        module.callable_topology = Some(build_topology(&module).unwrap());
        let obs = AuthorityObservationV1::disabled();
        let allowance = Allowance {
            scratch_bytes: Options::default().scratch_bytes,
        };
        let acquired = acquire(
            &module,
            original.as_ref(),
            &session.source_mode,
            &obs,
            allowance,
            &hmeta_profile,
        )
        .unwrap();
        let catalogue = catalogue::read_checked(&acquired, &obs, allowance).unwrap();
        let evaluated = catalogue.evaluate(&obs, allowance).unwrap();
        let json = catalogue.oracle_json(&evaluated).unwrap();
        println!("EI26_ORACLE {json}");
        (
            usize::try_from(catalogue::Catalogue::reservation_value(&evaluated).unwrap()).unwrap(),
            serde_json::from_str(&json).unwrap(),
        )
    };
    let options = Options::default();
    let trace = options.trace.clone();
    let terminal = Rc::new(RefCell::new(None));
    session.terminal = Some(terminal.clone());
    session.reservation_observation = Some(Rc::clone(&trace));
    assert!(session.reservation.is_none());
    let diagnostic = matches!(
        name,
        "occurrence-origins-retained" | "static-reference-origin-retained"
    )
    .then(|| {
        Rc::new(RefCell::new(
            capacity_diagnostic::PrepareDiagnosticV1::default(),
        ))
    });
    session.diagnostic = diagnostic.clone();
    // Same actual selected subject/limits with tracing disabled. This is a
    // separate invocation, not a fresh allowance inside the measured one.
    let plain = diagnostic.as_ref().map(|_| {
        let PrivateI2paSourceModeV1::Fixture(ordinals) = &session.source_mode else {
            panic!("required fixture mode");
        };
        let mut control = PrivateI2paConstructionSessionV1::fixture(
            before.clone(),
            ordinals.clone(),
            session.limits,
            None,
        );
        let options = Options::default();
        let control_trace = Rc::clone(&options.trace);
        let control_terminal = Rc::new(RefCell::new(None));
        control.reservation_observation = Some(Rc::clone(&control_trace));
        assert!(control.reservation.is_none());
        control.terminal = Some(Rc::clone(&control_terminal));
        (control.prepare(), control_trace, control_terminal)
    });
    let result = session.prepare();
    if let Some((control, control_trace, control_terminal)) = &plain {
        match (&result, control) {
            (
                PrivateI2paPrepareResultV1::Prepared(actual),
                PrivateI2paPrepareResultV1::Prepared(control),
            ) => {
                assert_eq!(
                    actual.adjuncts.readiness.counters,
                    control.adjuncts.readiness.counters
                );
                assert_eq!(actual.eligible.core, control.eligible.core);
                assert_eq!(
                    actual.adjuncts.frozen_reconstruction,
                    control.adjuncts.frozen_reconstruction
                );
                assert_eq!(
                    actual.exact_witness.identity,
                    control.exact_witness.identity
                );
                assert_eq!(
                    actual.behavior_witness.identity,
                    control.behavior_witness.identity
                );
                assert_eq!(actual.binding.identity, control.binding.identity);
                assert!(semantic_authority_preserved_for_test(
                    &actual.source,
                    &control.source
                ));
                assert_eq!(retained_topology_bytes(&control.source), expected_original);
            }
            (
                PrivateI2paPrepareResultV1::Rejected(actual),
                PrivateI2paPrepareResultV1::Rejected(control),
            ) => {
                assert_eq!(actual.stage, control.stage);
                assert_eq!(actual.error, control.error);
                assert!(semantic_authority_preserved_for_test(
                    &actual.source,
                    &control.source
                ));
                assert_eq!(retained_topology_bytes(&control.source), expected_original);
            }
            _ => panic!("tracing changed the selected outcome"),
        }
        assert_eq!(*terminal.borrow(), *control_terminal.borrow());
        let a = trace.borrow();
        let b = control_trace.borrow();
        assert_eq!(a.derive_profile, b.derive_profile);
        assert_eq!(a.post_d_operand, b.post_d_operand);
        assert_eq!(
            (
                a.computed,
                a.checked,
                a.authorizer_operand,
                a.protected_entered,
                a.frozen_inputs_derived,
                a.frozen_inputs_validated,
                a.prospective_derived
            ),
            (
                b.computed,
                b.checked,
                b.authorizer_operand,
                b.protected_entered,
                b.frozen_inputs_derived,
                b.frozen_inputs_validated,
                b.prospective_derived
            )
        );
        println!(
            "EI28_TRACE_TRANSPARENCY name={name} counters_stage_error_source_products_and_milestones_equal=true"
        );
    }
    let mut failure_stage = None;
    let outcome = match result {
        PrivateI2paPrepareResultV1::Prepared(prepared) => {
            assert!(semantic_authority_preserved_for_test(
                &before,
                &prepared.source
            ));
            assert!(trace.borrow().protected_entered);
            assert_eq!(
                trace.borrow().derive_profile,
                Some(SelectedProfile::Baseline(Baseline::default()))
            );
            assert_eq!(
                trace.borrow().post_d_operand,
                Some(exported_numeric_operand)
            );
            assert_eq!(retained_topology_bytes(&prepared.source), expected_original);
            "prepared".to_owned()
        }
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            failure_stage = Some(failure.stage);
            assert!(!require_prepared, "{name}: {failure:?}");
            assert!(semantic_authority_preserved_for_test(
                &before,
                &failure.source
            ));
            assert_eq!(retained_topology_bytes(&failure.source), expected_original);
            match failure.error {
                I2paErrorV1::BlockedSource => {
                    assert!(failure.blocked.is_some());
                    assert!(trace.borrow().protected_entered);
                    "existing-blocked".to_owned()
                }
                I2paErrorV1::ResourceLimitExceeded { resource, limit } => {
                    if resource == "I2-P-A predecessor admission reservation" {
                        assert!(!trace.borrow().protected_entered);
                    }
                    format!("resource:{resource}:{limit}")
                }
                other => panic!("{name}: unexpected non-resource failure {other:?}"),
            }
        }
    };
    let trace = trace.borrow();
    assert!(trace.checked, "{name}: catalogue never completed");
    assert_eq!(
        trace.authorizer_operand, trace.computed,
        "actual caller operand"
    );
    assert_eq!(
        trace.authorizer_operand,
        Some(exported_numeric_operand),
        "operand bound to the separately exported oracle subject"
    );
    assert!(trace.computed.is_some());
    println!(
        "EI25_CORPUS name={name} outcome={outcome} trace={trace:?} limits={:?} terminal={:?}",
        I2paLimitsV1::default(),
        *terminal.borrow()
    );
    oracle["prepare_outcome"] = Value::String(outcome.clone());
    oracle["failure_stage"] = Value::String(format!("{failure_stage:?}"));
    if let Some(diagnostic) = diagnostic {
        let first = diagnostic.borrow().first_checked_family_interval();
        assert!(first.bridge_before.is_some());
        assert!(first.dropped_at.is_some());
        capacity_diagnostic::report_prepare_outcome(
            &diagnostic,
            name,
            &outcome,
            failure_stage,
            terminal.borrow().unwrap(),
        );
    }
    (trace.clone(), oracle)
}

#[test]
fn i2pa_complete_selected_direct_corpus_and_actual_continuation() {
    for (cycle, owners) in [
        (false, 2),
        (true, 2),
        (true, 4),
        (false, 9),
        (false, 10),
        (true, 8),
        (true, 9),
    ] {
        let (module, ordinals) = if cycle {
            cyclic_direct_fixture(owners)
        } else {
            acyclic_direct_chain_fixture(owners)
        };
        run_case(
            &format!("{}-{owners}", if cycle { "cycle" } else { "chain" }),
            fixture(module, ordinals),
            owners == 2,
        );
    }
    run_case(
        "empty",
        fixture(MonoCatModule::new(MonoCatGraph::new()), Vec::new()),
        true,
    );
    let (mut split, ordinals) = cyclic_direct_fixture(4);
    for (owner, definition) in split.definitions.iter() {
        let MonoCatNode::CatApplyStatic { callee, .. } = &mut split.graph.nodes[definition.root]
        else {
            panic!("direct shape")
        };
        *callee = DefId::new(owner.index() ^ 1);
    }
    run_case("two-two-cycles", fixture(split, ordinals), false);
}

#[test]
fn i2pa_complete_required_origin_compositional_validation_prepares_and_restores_source() {
    let (mut module, owner) = occurrence_origin_fixture(0);
    let ordinals: Vec<(DefId, u32)> = module
        .definitions
        .keys()
        .enumerate()
        .map(|(i, d)| (d, i as u32))
        .collect();
    let (mut unrelated, _) = cyclic_direct_fixture(4);
    let original = unrelated.callable_topology.take().unwrap();
    let expected_original_bytes = original.canonical_bytes().to_vec();
    let expected_original_extents = original
        .acquisition_extents(false, &mut |_| Ok::<_, ()>(()), || ())
        .unwrap();
    assert!(
        expected_original_extents[..14]
            .iter()
            .any(|&value| value != 0)
    );
    assert_ne!(
        original.canonical_bytes(),
        module.callable_topology.as_ref().unwrap().canonical_bytes()
    );
    module.callable_topology = Some(original);
    let source = typed_preserving_original(module);
    assert_eq!(
        retained_topology_bytes(&source),
        Some(expected_original_bytes)
    );
    let session = PrivateI2paConstructionSessionV1::fixture(
        source,
        ordinals.into_iter().collect(),
        I2paLimitsV1::default(),
        None,
    );
    let (trace, oracle) = run_case("occurrence-origins-retained", session, true);
    // Current source-bound observation, not a permanent requirement that this
    // workload fail. EI31's compositional wrapper reaches Prepared with the
    // same corpus, original topology, reservation candidate and sixteen limits.
    assert_eq!(oracle["prepare_outcome"], "prepared");
    assert_eq!(oracle["failure_stage"], "None");
    let row = oracle["input"]["definitions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["key"] == owner.index())
        .unwrap();
    assert_eq!(row["fanouts"], 7);
    assert_eq!(row["amplifying_fanouts"], 5);
    assert_eq!(row["origin_catalogue"], 2);
    // Both source construction occurrences supply the same helper. C3 counts
    // them together in that helper's origin-list bound.
    assert_eq!(row["max_origin_list"], 2);
    assert_eq!(row["traversal_active"], true);
    assert_eq!(row["ordinary_active"], true);
    assert_eq!(named(&oracle, "a.traversal.forward.definition[1].G"), 32);
    assert_eq!(named(&oracle, "a.ordinary.forward.definition[1].G"), 32);
    let original_json = &oracle["input"]["original_v4"];
    assert_v4_extents(original_json, &expected_original_extents);
    assert_ne!(original_json, &oracle["input"]["fresh_v4"]);
    let expected_original_resident =
        2 + expected_original_extents[6] + expected_original_extents[..14].iter().sum::<usize>();
    assert_eq!(
        named(&oracle, "resident.original"),
        expected_original_resident as u64
    );
    assert!(trace.computed.unwrap() <= I2PA_PREDECESSOR_ADMISSION_RESERVATION_LIMIT);
    assert_eq!(trace.authorizer_operand, trace.computed);
    assert!(trace.checked && trace.protected_entered);
    assert!(
        trace.frozen_inputs_derived && trace.frozen_inputs_validated && trace.prospective_derived
    );
    assert_eq!(
        oracle["failure_stage"] == "None",
        oracle["prepare_outcome"] == "prepared"
    );
}

#[test]
fn i2pa_complete_small_static_reference_origin_and_distinct_original_continue() {
    let (mut module, owner, helper) = static_reference_origin_fixture();
    let original = cyclic_direct_fixture(4).0.callable_topology.take().unwrap();
    let expected_extents = original
        .acquisition_extents(false, &mut |_| Ok::<_, ()>(()), || ())
        .unwrap();
    assert_ne!(
        original.canonical_bytes(),
        module.callable_topology.as_ref().unwrap().canonical_bytes()
    );
    module.callable_topology = Some(original);
    let session = PrivateI2paConstructionSessionV1::fixture(
        typed_preserving_original(module),
        [(helper, 1), (owner, 2)].into_iter().collect(),
        I2paLimitsV1::default(),
        None,
    );
    let (trace, oracle) = run_case("static-reference-origin-retained", session, true);
    assert_eq!(
        oracle["prepare_outcome"], "prepared",
        "small positive: {oracle}"
    );
    assert_eq!(oracle["failure_stage"], "None");
    let row = oracle["input"]["definitions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["key"] == owner.index())
        .unwrap();
    assert_eq!(row["origin_catalogue"], 1);
    assert_eq!(row["max_origin_list"], 1);
    assert_eq!(row["fanouts"], 1);
    assert_eq!(row["amplifying_fanouts"], 1);
    assert_eq!(row["traversal_active"], true);
    assert_eq!(named(&oracle, "a.traversal.forward.definition[1].G"), 2);
    assert!(trace.computed.unwrap() <= I2PA_PREDECESSOR_ADMISSION_RESERVATION_LIMIT);
    assert!(trace.checked && trace.protected_entered);
    assert!(
        trace.frozen_inputs_derived && trace.frozen_inputs_validated && trace.prospective_derived
    );
    assert_v4_extents(&oracle["input"]["original_v4"], &expected_extents);
    assert_ne!(oracle["input"]["original_v4"], oracle["input"]["fresh_v4"]);
    assert_eq!(
        named(&oracle, "resident.original"),
        (2 + expected_extents[6] + expected_extents[..14].iter().sum::<usize>()) as u64
    );
    assert_eq!(named(&oracle, "resident.original"), 37);
}

#[test]
fn i2pa_complete_checked_family_bridge_denial_restores_original() {
    let (mut module, owner, helper) = static_reference_origin_fixture();
    let original = cyclic_direct_fixture(4).0.callable_topology.take().unwrap();
    assert_ne!(
        original.canonical_bytes(),
        module.callable_topology.as_ref().unwrap().canonical_bytes()
    );
    module.callable_topology = Some(original);
    let source = typed_preserving_original(module);
    let original_bytes = retained_topology_bytes(&source);
    let run = |limits| {
        let diagnostic = Rc::new(RefCell::new(
            capacity_diagnostic::PrepareDiagnosticV1::default(),
        ));
        let terminal = Rc::new(RefCell::new(None));
        let mut session = PrivateI2paConstructionSessionV1::fixture(
            source.clone(),
            [(helper, 1), (owner, 2)].into_iter().collect(),
            limits,
            None,
        );
        session.diagnostic = Some(diagnostic.clone());
        session.terminal = Some(terminal.clone());
        session.reservation = Some(Options::default());
        (session.prepare(), diagnostic, terminal)
    };
    let (positive, observed, _) = run(I2paLimitsV1::default());
    assert!(matches!(positive, PrivateI2paPrepareResultV1::Prepared(_)));
    let first = observed.borrow().first_checked_family_interval();
    let before = first.bridge_before.unwrap();
    assert!(before.reconstruction_work > 0);
    assert!(
        first.bridge_after.is_some()
            && first.encoding_entered.is_some()
            && first.mint_entered.is_some()
    );
    drop(positive);
    drop(observed);
    // Separate exact-limit negative, not a quota change for either selected
    // workload: deny the actual next Operation after its table was checked.
    let limits = I2paLimitsV1 {
        reconstruction_work: before.reconstruction_work,
        ..I2paLimitsV1::default()
    };
    let (rejected, diagnostic, terminal) = run(limits);
    let PrivateI2paPrepareResultV1::Rejected(failure) = rejected else {
        panic!("bridge Operation must be denied");
    };
    assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
    assert_eq!(
        failure.error,
        I2paErrorV1::ResourceLimitExceeded {
            resource: "I2-P-A reconstruction work",
            limit: before.reconstruction_work
        }
    );
    assert!(semantic_authority_preserved_for_test(
        &source,
        &failure.source
    ));
    assert_eq!(retained_topology_bytes(&failure.source), original_bytes);
    assert!(failure.blocked.is_none());
    let denied = diagnostic.borrow().first_checked_family_interval();
    assert_eq!(denied.bridge_before, Some(before));
    assert_eq!(denied.bridge_after, None);
    assert_eq!(denied.encoding_entered, None);
    assert_eq!(denied.mint_entered, None);
    assert_eq!(denied.replay_entered, None);
    assert_eq!(denied.dropped_at, Some(before));
    assert_eq!(
        *terminal.borrow(),
        Some(before),
        "atomic rejection preserves all prior charges"
    );
    capacity_diagnostic::report_prepare_outcome(
        &diagnostic,
        "bridge-denial",
        "resource:I2-P-A reconstruction work",
        Some(failure.stage),
        terminal.borrow().unwrap(),
    );
}

#[test]
fn i2pa_complete_late_check_rejects_before_authorization_and_restores_original() {
    let (module, ordinals) = acyclic_direct_chain_fixture(2);
    let source = typed_preserving_original(module);
    let before = source.clone();
    let expected_original = before
        .module()
        .callable_topology
        .as_ref()
        .unwrap()
        .canonical_bytes()
        .to_vec();
    let mut session = PrivateI2paConstructionSessionV1::fixture(
        source,
        ordinals.into_iter().collect(),
        I2paLimitsV1::default(),
        None,
    );
    let options = Options {
        mutation: Mutation::LateCheck,
        ..Options::default()
    };
    let trace = options.trace.clone();
    let terminal = Rc::new(RefCell::new(None));
    session.reservation = Some(options);
    session.terminal = Some(terminal.clone());
    let PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
        panic!("unchecked dimensions authorized construction")
    };
    assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
    assert_eq!(
        failure.error,
        I2paErrorV1::AcquisitionCandidate(FailureKind::ExtentMismatch)
    );
    assert!(
        trace.borrow().computed.is_some(),
        "late failure must follow numeric evaluation"
    );
    assert!(!trace.borrow().checked);
    assert!(trace.borrow().authorizer_operand.is_none());
    assert!(!trace.borrow().protected_entered);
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
            .unwrap()
            .canonical_bytes(),
        expected_original
    );
    let counters = terminal.borrow().unwrap();
    assert!(counters.reconstruction_work > 0);
    assert!(counters.aggregate_work >= counters.reconstruction_work);
    println!(
        "EI25_LATE_REJECTION trace={:?} terminal={counters:?}",
        *trace.borrow()
    );
}

#[test]
fn i2pa_complete_caller_peak_limit_is_not_the_reservation_ceiling() {
    let (module, ordinals) = acyclic_direct_chain_fixture(2);
    let mut session = fixture(module, ordinals);
    session.limits.peak_live_authority_records = 0;
    let before = session.source.clone();
    let options = Options::default();
    let trace = options.trace.clone();
    session.reservation = Some(options);
    let PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
        panic!("caller limit reset")
    };
    assert_eq!(
        failure.error,
        I2paErrorV1::ResourceLimitExceeded {
            resource: "I2-P-A peak live authority records",
            limit: 0
        }
    );
    assert!(trace.borrow().checked && trace.borrow().protected_entered);
    assert_eq!(trace.borrow().computed, trace.borrow().authorizer_operand);
    assert!(trace.borrow().computed.unwrap() <= I2PA_PREDECESSOR_ADMISSION_RESERVATION_LIMIT);
    assert!(semantic_authority_preserved_for_test(
        &before,
        &failure.source
    ));
}

#[test]
fn i2pa_complete_wide_shared_ports_charge_reader_and_checker_work() {
    use crate::pcg::ids::CallableEntrySignatureId;
    fn work(width: usize) -> usize {
        let mut module = MonoCatModule::new(MonoCatGraph::new());
        let leaf = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(CallableEntrySignatureId::new(99)));
        let root = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(
                std::iter::repeat_n(leaf, width).collect(),
            ));
        let meter = Rc::new(RefCell::new(I2paMeterV1::new(I2paLimitsV1::default())));
        let census = Rc::new(RefCell::new(I2paFrozenObservationCensusV1::default()));
        let obs = i2pa_authority_observer(&meter, &census);
        let summary = summarize(
            &module,
            [root].into_iter(),
            &obs,
            Allowance {
                scratch_bytes: 2 * (3 * size_of::<usize>() + size_of::<u8>() + size_of::<Frame>()),
            },
        )
        .unwrap();
        assert_eq!(
            check_summary(&module, [root].into_iter(), &summary, &obs).unwrap(),
            width
        );
        assert_eq!(summary.values.len(), 2);
        let count = meter.borrow().snapshot().reconstruction_work;
        count
    }
    assert!(work(128) >= work(2) + 2 * (128 - 2));
}

#[test]
fn i2pa_complete_same_total_wrong_association_fails_after_numeric_evaluation() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::generated_owner_chain_fixture;
    let source = typed_preserving_original(generated_owner_chain_fixture(true));
    let before = source.clone();
    // Independently state the expected source relationship, before mutation.
    // Diagnostic allocations end here; none overlaps the actual preparation.
    {
        let mut module = before.module().clone();
        let original = module.callable_topology.take();
        module.callable_topology = Some(build_topology(&module).unwrap());
        let mode = PrivateI2paSourceModeV1::Fixture([(DefId::new(0), 1)].into_iter().collect());
        let observer = AuthorityObservationV1::disabled();
        let allowance = Allowance {
            scratch_bytes: Options::default().scratch_bytes,
        };
        let acquired = acquire(
            &module,
            original.as_ref(),
            &mode,
            &observer,
            allowance,
            &hmeta_profile,
        )
        .unwrap();
        let catalogue = catalogue::read_checked(&acquired, &observer, allowance).unwrap();
        let evaluated = catalogue.evaluate(&observer, allowance).unwrap();
        let json = catalogue.oracle_json(&evaluated).unwrap();
        let record: serde_json::Value = serde_json::from_str(&json).unwrap();
        let rows = record["input"]["definitions"].as_array().unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0]["key"], 0);
        assert_eq!(rows[1]["key"], 1);
        assert_eq!(rows[0]["origin_catalogue"], 2);
        assert_eq!(rows[1]["origin_catalogue"], 1);
        assert_eq!(rows[0]["max_origin_list"], 2);
        assert_eq!(rows[1]["max_origin_list"], 1);
        println!("EI25_ORACLE {json}");
    }
    let mut session = PrivateI2paConstructionSessionV1::fixture(
        source,
        [(DefId::new(0), 1)].into_iter().collect(),
        I2paLimitsV1::default(),
        None,
    );
    let options = Options {
        mutation: Mutation::WrongAssociation,
        ..Options::default()
    };
    let trace = options.trace.clone();
    let terminal = Rc::new(RefCell::new(None));
    session.reservation = Some(options);
    session.terminal = Some(terminal.clone());
    let PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
        panic!("same-total wrong association authorized construction")
    };
    assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
    assert_eq!(
        failure.error,
        I2paErrorV1::AcquisitionCandidate(FailureKind::ExtentMismatch)
    );
    assert!(
        trace.borrow().computed.is_some(),
        "mutation must survive per-row arithmetic validation"
    );
    assert!(!trace.borrow().checked);
    assert!(trace.borrow().authorizer_operand.is_none());
    assert!(!trace.borrow().protected_entered);
    assert!(semantic_authority_preserved_for_test(
        &before,
        &failure.source
    ));
    assert_eq!(
        before
            .module()
            .callable_topology
            .as_ref()
            .unwrap()
            .canonical_bytes(),
        failure
            .source
            .module()
            .callable_topology
            .as_ref()
            .unwrap()
            .canonical_bytes()
    );
    assert!(terminal.borrow().unwrap().reconstruction_work > 0);
    println!(
        "EI25_ASSOCIATION_REJECTION trace={:?} terminal={:?}",
        *trace.borrow(),
        *terminal.borrow()
    );
}

#[test]
fn i2pa_complete_same_size_profile_mismatch_rejects_at_real_entry() {
    let (module, ordinals) = acyclic_direct_chain_fixture(2);
    let mut session = fixture(module, ordinals);
    let before = session.source.clone();
    let mut options = Options::default();
    match &mut options.profile {
        SelectedProfile::Baseline(profile) | SelectedProfile::InvocationV2Baseline(profile) => {
            profile.direct[0].stable_seed += 1
        }
        SelectedProfile::EntryV1(_) | SelectedProfile::InvocationV2Entry(_) => {
            panic!("same-size profile mismatch control requires the historical baseline")
        }
    }
    let trace = options.trace.clone();
    let terminal = Rc::new(RefCell::new(None));
    session.reservation = Some(options);
    session.terminal = Some(terminal.clone());
    let PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
        panic!("same-size profile substituted for selected baseline")
    };
    // S4-E4-4 IMPL-01: the exact typed cause at P's actual stage, unblocked.
    assert_eq!(
        failure.error,
        I2paErrorV1::SourceRelationship(C12ErrorV1::RuleProfileMismatch)
    );
    assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
    assert!(failure.blocked.is_none());
    assert!(trace.borrow().computed.is_none());
    assert!(!trace.borrow().checked);
    assert!(trace.borrow().authorizer_operand.is_none());
    assert!(!trace.borrow().protected_entered);
    assert!(semantic_authority_preserved_for_test(
        &before,
        &failure.source
    ));
    assert!(terminal.borrow().unwrap().reconstruction_work > 0);
}

#[test]
fn i2pa_complete_entry_profile_mismatches_stop_before_acquisition() {
    let mut k_seed = EntryV1::default();
    k_seed.initializer_producers[0].stable_seed += 1;
    let mut k_content = EntryV1::default();
    k_content.initializer_producers.swap(0, 1);
    let mut b0 = EntryV1::default();
    b0.base.matching += 1;
    let mut eligibility = EntryV1::default();
    eligibility.eligibility.block_unadmitted_open = false;

    // S4-E4-4 IMPL-01: the four field/content cases return C12's typed rule
    // cause; the two valid-profile/wrong-mode cases keep the separate mode
    // failure.
    let rule = || I2paErrorV1::SourceRelationship(C12ErrorV1::RuleProfileMismatch);
    let lane = || I2paErrorV1::AcquisitionCandidate(FailureKind::ProfileMismatch);
    let cases = [
        (
            "same-size-K-seed",
            SelectedProfile::EntryV1(k_seed),
            EntryDerivationModeV1::EntryV1,
            rule(),
        ),
        (
            "same-size-K-content",
            SelectedProfile::EntryV1(k_content),
            EntryDerivationModeV1::EntryV1,
            rule(),
        ),
        (
            "B0-content",
            SelectedProfile::EntryV1(b0),
            EntryDerivationModeV1::EntryV1,
            rule(),
        ),
        (
            "entry-eligibility",
            SelectedProfile::EntryV1(eligibility),
            EntryDerivationModeV1::EntryV1,
            rule(),
        ),
        (
            "entry-profile-baseline-lane",
            SelectedProfile::entry(),
            EntryDerivationModeV1::Baseline,
            lane(),
        ),
        (
            "baseline-profile-entry-lane",
            SelectedProfile::default(),
            EntryDerivationModeV1::EntryV1,
            lane(),
        ),
    ];

    for (name, profile, selected_mode, expected) in cases {
        assert_eq!(profile.limits(), I2bDTopologyLimits::default(), "{name}");
        let options = Options {
            profile,
            ..Options::default()
        };
        assert_eq!(options.scratch_bytes, 8 * 1024 * 1024, "{name}");
        let trace = Rc::clone(&options.trace);
        let policy = Policy::for_test(&options, selected_mode);
        assert_eq!(policy.scratch_bytes, 8 * 1024 * 1024, "{name}");
        assert_eq!(
            policy.profile.limits(),
            I2bDTopologyLimits::default(),
            "{name}"
        );

        // Every case rejects in profile/lane selection, before source
        // acquisition can consult even this empty fixture.
        let module = MonoCatModule::new(MonoCatGraph::new());
        let source_mode = PrivateI2paSourceModeV1::Fixture(std::collections::BTreeMap::new());
        let observer = AuthorityObservationV1::disabled();
        let error = match acquire_checked(
            &module,
            None,
            &source_mode,
            &observer,
            &policy,
            &mut authorize_b12_stage,
            &options,
        ) {
            Ok(_) => panic!("{name}: mismatched Entry selection reached acquisition"),
            Err(error) => error,
        };
        assert_eq!(error, expected, "{name}");
        assert!(
            matches!(
                &*trace.borrow(),
                Trace {
                    computed: None,
                    checked: false,
                    authorizer_operand: None,
                    b12_authorizer_operand: None,
                    protected_entered: false,
                    frozen_inputs_derived: false,
                    frozen_inputs_validated: false,
                    prospective_derived: false,
                    derive_profile: None,
                    post_d_operand: None,
                    ..
                }
            ),
            "{name}"
        );
        assert!(
            trace.borrow().releases.iter().all(Option::is_none),
            "{name}"
        );
        assert!(observer.failure().is_none(), "{name}");
    }
}

#[test]
fn i2pa_complete_entry_oracle_modes_and_baseline_bytes() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    let (module, ordinals) = acyclic_direct_chain_fixture(2);
    let source = fixture(module, ordinals);
    let mut module = source.source.module().clone();
    let original = module.callable_topology.take();
    module.callable_topology = Some(build_topology(&module).unwrap());
    let observer = AuthorityObservationV1::disabled();
    let allowance = Allowance {
        scratch_bytes: 8 * 1024 * 1024,
    };
    let acquired = acquire(
        &module,
        original.as_ref(),
        &source.source_mode,
        &observer,
        allowance,
        &hmeta_profile,
    )
    .unwrap();
    let catalogue = catalogue::read_checked(&acquired, &observer, allowance).unwrap();
    let baseline = catalogue.evaluate(&observer, allowance).unwrap();
    let unchanged = catalogue.oracle_json(&baseline).unwrap();
    assert_eq!(
        unchanged,
        catalogue
            .oracle_json_selected(EntryDerivationModeV1::Baseline, &baseline)
            .unwrap()
    );
    let selected = catalogue
        .evaluate_selected(EntryDerivationModeV1::EntryV1, &observer, allowance)
        .unwrap();
    let json = catalogue
        .oracle_json_selected(EntryDerivationModeV1::EntryV1, &selected)
        .unwrap();
    let record: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(record["schema"], "loom.ei35.entry-reservation-oracle.v1");
    assert_eq!(record["profile"], "entry_v1");
    assert_eq!(named(&record, "d.profile.returned"), 13);
    assert_eq!(named(&record, "d.profile.peak"), 16);
    println!("EI35_ENTRY_ORACLE {json}");
    for wrong in [
        EntryDerivationModeV1::Baseline,
        EntryDerivationModeV1::EntryV1,
    ] {
        let evaluation = if wrong == EntryDerivationModeV1::Baseline {
            &selected
        } else {
            &baseline
        };
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                catalogue.oracle_json_selected(wrong, evaluation)
            }))
            .is_err(),
            "an export label must not relabel the actual selected formula"
        );
    }
}

fn duplicate_forward_rejects(module: MonoCatModule, mutation: Mutation) {
    let ordinals = module
        .definitions
        .keys()
        .enumerate()
        .map(|(i, d)| (d, i as u32))
        .collect();
    let mut session = fixture(module, ordinals);
    let before = session.source.clone();
    let options = Options {
        mutation,
        ..Options::default()
    };
    let trace = options.trace.clone();
    session.reservation = Some(options);
    let PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
        panic!("equal-length duplicate/omit catalogue authorized construction")
    };
    assert_eq!(
        failure.error,
        I2paErrorV1::AcquisitionCandidate(FailureKind::ExtentMismatch)
    );
    assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
    assert!(
        trace.borrow().computed.is_some(),
        "must reach late checker after evaluation"
    );
    assert!(!trace.borrow().checked);
    assert!(trace.borrow().authorizer_operand.is_none());
    assert!(!trace.borrow().protected_entered);
    assert!(semantic_authority_preserved_for_test(
        &before,
        &failure.source
    ));
}

#[test]
fn i2pa_complete_duplicate_direct_forward_rejects_before_authorizer() {
    duplicate_forward_rejects(cyclic_direct_fixture(2).0, Mutation::DuplicateDirectForward);
}

#[test]
fn i2pa_complete_duplicate_use_forward_rejects_before_authorizer() {
    duplicate_forward_rejects(
        occurrence_origin_fixture(0).0,
        Mutation::DuplicateUseForward,
    );
}
